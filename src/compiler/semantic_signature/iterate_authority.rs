//! Separate, derivation-only authority for a hidden Iterate capture prefix.
//! No constructor is exposed outside this semantic producer.

use super::{
    DefinitionTypes, SemanticType, closure_body_parameters, contains_environment,
    contains_variable, flatten_product, materialize_semantic_object, parameter_tuple,
};
use crate::pcg::callable_signature::{
    CallableSignatureTable, SemanticMorphismSignature, SemanticObject,
};
use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId, SemanticObjectId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use anyhow::{Result, bail};
use cranelift_entity::SecondaryMap;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IterateCaptureKind {
    SourceProduct,
    HiddenClosureEnvironment,
}

/// The semantic producer proves the type equalities before issuing this record.
/// Consumers borrow its coordinates from the retained, sealed module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IterateSemanticAuthorityV1 {
    owner: DefId,
    iterate: MonoCatId,
    step: MonoCatId,
    kind: IterateCaptureKind,
    capture_prefix: Box<[SemanticObjectId]>,
    state: SemanticObjectId,
    result: SemanticObjectId,
    step_exit: SemanticObjectId,
    step_continue: SemanticObjectId,
}

impl IterateSemanticAuthorityV1 {
    pub(crate) fn owner(&self) -> DefId {
        self.owner
    }

    pub(crate) fn iterate(&self) -> MonoCatId {
        self.iterate
    }

    pub(crate) fn step(&self) -> MonoCatId {
        self.step
    }

    pub(crate) fn kind(&self) -> IterateCaptureKind {
        self.kind
    }

    pub(crate) fn capture_prefix(&self) -> &[SemanticObjectId] {
        &self.capture_prefix
    }

    pub(crate) fn state(&self) -> SemanticObjectId {
        self.state
    }

    pub(crate) fn result(&self) -> SemanticObjectId {
        self.result
    }

    pub(crate) fn step_exit(&self) -> SemanticObjectId {
        self.step_exit
    }

    pub(crate) fn step_continue(&self) -> SemanticObjectId {
        self.step_continue
    }
}

struct SupportedIterate {
    owner: DefId,
    iterate: MonoCatId,
    step: MonoCatId,
    payload: SemanticType,
    state: SemanticType,
    result: SemanticType,
}

fn closure_owners(module: &MonoCatModule) -> HashMap<MonoCatId, Option<DefId>> {
    let mut owners = HashMap::new();
    for (definition, data) in module.definitions.iter() {
        if data.kind == DefinitionKind::Closure {
            owners
                .entry(data.root)
                .and_modify(|owner| *owner = None)
                .or_insert(Some(definition));
        }
    }
    owners
}

/// The single supported predicate is used both for issuance and completeness.
/// Unsupported subjects deliberately get no record and keep their consumer
/// refusal. A structural P1-P3 prefix alone never requires an authority.
fn supported_iterate(
    module: &MonoCatModule,
    iterate: MonoCatId,
    solved: &HashMap<MonoCatId, &DefinitionTypes>,
    owners: &HashMap<MonoCatId, Option<DefId>>,
) -> Option<SupportedIterate> {
    // P1-P2: one exact Closure root with one hidden capture position.
    let MonoCatNode::CatIterate {
        step,
        capture_components: 1,
    } = module.graph.nodes.get(iterate)?
    else {
        return None;
    };
    let owner = owners.get(&iterate).copied().flatten()?;
    let definition = module.definitions.get(owner)?;
    let types = solved.get(&iterate)?;

    // P3-P4: invert the owner's declared packing spine. A product-valued
    // logical parameter stays whole here; flattened leaves never define arity.
    let (payload, _) = closure_body_parameters(
        types.input.clone(),
        usize::from(definition.user_parameter_count),
    )
    .ok()?;
    let input_components = flatten_product(types.input.clone());
    if input_components.len() <= 1 {
        return None;
    }
    let state = parameter_tuple(input_components[1..].to_vec());

    // P5: closed types without any Environment can use the unchanged object
    // materializer. Never project an Environment out of the payload or state.
    let payload = payload.into_inner();
    let result = types.output.clone();
    if [&payload, &state, &result]
        .into_iter()
        .any(|ty| contains_variable(ty) || contains_environment(ty))
    {
        return None;
    }

    // P6: prove all solved equalities before choosing any object identities.
    let step_types = solved.get(step)?;
    if step_types.input != types.input {
        return None;
    }
    let SemanticType::Sum(arms) = &step_types.output else {
        return None;
    };
    if arms.len() != 2 || arms[0] != result || arms[1] != state {
        return None;
    }
    Some(SupportedIterate {
        owner,
        iterate,
        step: *step,
        payload,
        state,
        result,
    })
}

pub(super) fn publish(
    module: &MonoCatModule,
    node_types: &[(MonoCatId, DefinitionTypes)],
    visible: &SecondaryMap<MonoCatId, Option<SemanticMorphismSignature>>,
    table: &mut CallableSignatureTable,
    callable_interner: &mut HashMap<SemanticType, CallableEntrySignatureId>,
) -> Result<SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>> {
    let solved: HashMap<_, _> = node_types
        .iter()
        .map(|(node, types)| (*node, types))
        .collect();
    let owners = closure_owners(module);
    let mut authorities = SecondaryMap::new();
    for iterate in module.graph.nodes.keys() {
        let Some(supported) = supported_iterate(module, iterate, &solved, &owners) else {
            continue;
        };
        // Each selected root is materialized once. Allocation is recursive:
        // products/sums append their children; callable misses can append
        // protocol domain/codomain objects and anonymous protocol entries.
        let capture = materialize_semantic_object(table, supported.payload, callable_interner)?;
        let state = materialize_semantic_object(table, supported.state, callable_interner)?;
        let result = materialize_semantic_object(table, supported.result, callable_interner)?;
        authorities[iterate] = Some(IterateSemanticAuthorityV1 {
            owner: supported.owner,
            iterate: supported.iterate,
            step: supported.step,
            kind: IterateCaptureKind::HiddenClosureEnvironment,
            capture_prefix: vec![capture].into_boxed_slice(),
            state,
            result,
            // These are identity aliases after the genuine solved-type proof,
            // not independently materialized equal-looking object shapes.
            step_exit: result,
            step_continue: state,
        });
    }
    validate_solved_publication(module, &solved, &owners, visible, table, &authorities)?;
    Ok(authorities)
}

/// Checks object and term pairs on a heap stack in the recursive order;
/// the first mismatch answers false.
fn object_matches_type(
    table: &CallableSignatureTable,
    object: SemanticObjectId,
    ty: &SemanticType,
) -> bool {
    let mut pending = vec![(object, ty)];
    while let Some((object, ty)) = pending.pop() {
        let Some(value) = table.objects.get(object) else {
            return false;
        };
        match (value, ty) {
            (SemanticObject::Unit, SemanticType::Unit)
            | (SemanticObject::I64, SemanticType::I64)
            | (SemanticObject::Bool, SemanticType::Bool) => {}
            (SemanticObject::Product(objects), SemanticType::Product(types))
            | (SemanticObject::Sum(objects), SemanticType::Sum(types)) => {
                if objects.len() != types.len() {
                    return false;
                }
                pending.extend(objects.iter().copied().zip(types.iter()).rev());
            }
            (SemanticObject::Callable(signature), SemanticType::Callable { domain, codomain }) => {
                let Ok(signature) = table.semantic(*signature) else {
                    return false;
                };
                pending.push((signature.codomain, &**codomain));
                pending.push((signature.domain, &**domain));
            }
            _ => return false,
        }
    }
    true
}

fn validate_solved_publication(
    module: &MonoCatModule,
    solved: &HashMap<MonoCatId, &DefinitionTypes>,
    owners: &HashMap<MonoCatId, Option<DefId>>,
    visible: &SecondaryMap<MonoCatId, Option<SemanticMorphismSignature>>,
    table: &CallableSignatureTable,
    authorities: &SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>,
) -> Result<()> {
    validate_records(module, visible, table, authorities)?;
    for iterate in module.graph.nodes.keys() {
        let expected = supported_iterate(module, iterate, solved, owners);
        let issued = authorities.get(iterate).and_then(Option::as_ref);
        match (expected, issued) {
            (None, None) => {}
            (Some(expected), Some(record)) => {
                if record.owner != expected.owner
                    || record.step != expected.step
                    || !object_matches_type(table, record.capture_prefix[0], &expected.payload)
                    || !object_matches_type(table, record.state, &expected.state)
                    || !object_matches_type(table, record.result, &expected.result)
                {
                    bail!("Iterate authority disagrees with solved types at {iterate:?}");
                }
            }
            (Some(_), None) => bail!("eligible Iterate {iterate:?} lacks its derived authority"),
            (None, Some(_)) => bail!("unsupported Iterate {iterate:?} has derived authority"),
        }
    }
    Ok(())
}

fn validate_records(
    module: &MonoCatModule,
    visible: &SecondaryMap<MonoCatId, Option<SemanticMorphismSignature>>,
    table: &CallableSignatureTable,
    authorities: &SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>,
) -> Result<()> {
    // A hidden fallback record would authorize every unstored key. Producer
    // tables always have None as their SecondaryMap default.
    if authorities.default_value().is_some() {
        bail!("Iterate authority table has a hidden default record");
    }
    let owners = closure_owners(module);
    for (key, record) in authorities.iter() {
        let Some(record) = record else {
            continue;
        };
        let Some(MonoCatNode::CatIterate {
            step,
            capture_components,
        }) = module.graph.nodes.get(key)
        else {
            bail!("Iterate authority key {key:?} is not an Iterate node");
        };
        if record.iterate != key
            || owners.get(&key).copied().flatten() != Some(record.owner)
            || record.step != *step
            || module.graph.nodes.get(*step).is_none()
            || record.kind != IterateCaptureKind::HiddenClosureEnvironment
            || *capture_components != 1
            || record.capture_prefix.len() != usize::from(*capture_components)
            || record.step_exit != record.result
            || record.step_continue != record.state
        {
            bail!("Iterate authority owner/root/step/count mismatch at {key:?}");
        }
        if visible[key].is_some() || visible[*step].is_some() {
            bail!("Iterate authority competes with a visible signature at {key:?}");
        }
        for object in record.capture_prefix.iter().copied().chain([
            record.state,
            record.result,
            record.step_exit,
            record.step_continue,
        ]) {
            if table.objects.get(object).is_none() {
                bail!("Iterate authority references missing object {object:?}");
            }
        }
    }
    Ok(())
}

pub(super) fn validate_published(module: &MonoCatModule) -> Result<()> {
    validate_records(
        module,
        &module.node_semantic_signatures,
        &module.callable_signatures,
        &module.iterate_semantic_authorities,
    )
}

#[cfg(test)]
pub(super) fn has_supplied_authority(
    authorities: &SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>,
) -> bool {
    authorities.default_value().is_some() || authorities.values().any(Option::is_some)
}

/// Mutates an existing derivation-issued record after publication for consumer
/// negative controls. This seam never constructs or admits a hidden authority.
#[cfg(test)]
pub(crate) fn tamper_iterate_authority_for_test(
    module: &mut MonoCatModule,
    node: MonoCatId,
    mutation: &str,
) {
    let record = module.iterate_semantic_authorities[node]
        .as_mut()
        .expect("test mutation requires an existing derived Iterate authority");
    match mutation {
        "duplicate_prefix" => {
            let mut prefix = record.capture_prefix.to_vec();
            prefix.push(prefix[0]);
            record.capture_prefix = prefix.into_boxed_slice();
        }
        "wrong_owner" => {
            record.owner = module
                .definitions
                .keys()
                .find(|owner| *owner != record.owner)
                .expect("wrong_owner requires another valid definition identity");
        }
        "wrong_step" => {
            assert_ne!(
                record.step, record.iterate,
                "wrong_step must change the record"
            );
            record.step = record.iterate;
        }
        "wrong_exit" => {
            assert_ne!(
                record.step_exit, record.state,
                "wrong_exit must change the record"
            );
            record.step_exit = record.state;
        }
        "wrong_continue" => {
            assert_ne!(
                record.step_continue, record.result,
                "wrong_continue must change the record"
            );
            record.step_continue = record.result;
        }
        _ => panic!("unknown Iterate authority test mutation: {mutation}"),
    }
}

#[cfg(test)]
mod tests {
    use super::super::SemanticBox;
    use super::*;
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
    };
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::module::MonoCatDefinition;
    use crate::structure_graph::StructureGraph;

    fn definition(root: MonoCatId, kind: DefinitionKind, parameters: u16) -> MonoCatDefinition {
        MonoCatDefinition {
            name: "iterate_authority_control".into(),
            kind,
            user_parameter_count: parameters,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        }
    }

    // A completed-solver probe of the real producer, without textual admission
    // claims. Declared packing and flattened recurrence state are both explicit.
    fn solved_fixture(
        payload: SemanticType,
        parameters: Vec<SemanticType>,
        result: SemanticType,
    ) -> (
        MonoCatModule,
        DefId,
        MonoCatId,
        MonoCatId,
        Vec<(MonoCatId, DefinitionTypes)>,
    ) {
        let mut graph = MonoCatGraph::new();
        let step = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 1,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = module.definitions.push(definition(
            iterate,
            DefinitionKind::Closure,
            parameters.len().try_into().unwrap(),
        ));
        let input = parameter_tuple(
            std::iter::once(SemanticType::Environment(SemanticBox::new(payload)))
                .chain(parameters)
                .collect(),
        );
        let components = flatten_product(input.clone());
        let state = parameter_tuple(components[1..].to_vec());
        let nodes = vec![
            (
                iterate,
                DefinitionTypes {
                    input: input.clone(),
                    output: result.clone(),
                },
            ),
            (
                step,
                DefinitionTypes {
                    input,
                    output: SemanticType::Sum(vec![result, state].into()),
                },
            ),
        ];
        (module, owner, iterate, step, nodes)
    }

    fn issue(
        module: &MonoCatModule,
        nodes: &[(MonoCatId, DefinitionTypes)],
    ) -> (
        CallableSignatureTable,
        SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>,
    ) {
        let mut table = CallableSignatureTable::new();
        let authorities = publish(
            module,
            nodes,
            &SecondaryMap::new(),
            &mut table,
            &mut HashMap::new(),
        )
        .unwrap();
        (table, authorities)
    }

    fn validate_solved(
        module: &MonoCatModule,
        nodes: &[(MonoCatId, DefinitionTypes)],
        table: &CallableSignatureTable,
        authorities: &SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>,
    ) -> Result<()> {
        validate_solved_publication(
            module,
            &nodes.iter().map(|(node, types)| (*node, types)).collect(),
            &closure_owners(module),
            &SecondaryMap::new(),
            table,
            authorities,
        )
    }

    #[test]
    fn derive_issues_unit_capture_and_keeps_iterate_signatures_hidden() {
        let mut graph = MonoCatGraph::new();
        let state = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let exit = graph.add_node(MonoCatNode::CatInl, SourceAnchor::Synthetic);
        let step = graph.add_node(
            MonoCatNode::CatCompose {
                inner: state,
                outer: exit,
            },
            SourceAnchor::Synthetic,
        );
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 1,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = module
            .definitions
            .push(definition(iterate, DefinitionKind::Closure, 1));
        let closure = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: owner,
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = module.graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::Synthetic,
        );
        let main = module.graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: vec![argument].into(),
            },
            SourceAnchor::Synthetic,
        );
        module
            .definitions
            .push(definition(main, DefinitionKind::GlobalInitializer, 0));
        let erased = EvidenceErasedMonoCatProgram::validate(
            MonomorphizedMonoCatProgram::from_parts(module, StructureGraph::new()),
        )
        .unwrap();
        let typed = super::super::derive(erased).unwrap();
        let module = typed.module();
        let record = module.iterate_semantic_authorities[iterate]
            .as_ref()
            .unwrap();
        assert_eq!(record.owner(), owner);
        assert_eq!(record.iterate(), iterate);
        assert_eq!(record.step(), step);
        assert_eq!(record.kind(), IterateCaptureKind::HiddenClosureEnvironment);
        assert_eq!(record.capture_prefix().len(), 1);
        assert_eq!(
            module.callable_signatures.objects[record.capture_prefix()[0]],
            SemanticObject::Unit
        );
        assert_eq!(
            module.callable_signatures.objects[record.state()],
            SemanticObject::I64
        );
        assert_eq!(
            module.callable_signatures.objects[record.result()],
            SemanticObject::I64
        );
        assert_eq!(record.step_exit(), record.result());
        assert_eq!(record.step_continue(), record.state());
        assert!(
            module
                .node_semantic_signatures
                .get(iterate)
                .and_then(Option::as_ref)
                .is_none()
        );
        assert!(
            module
                .node_semantic_signatures
                .get(step)
                .and_then(Option::as_ref)
                .is_none()
        );
        assert_eq!(
            module
                .iterate_semantic_authorities
                .values()
                .filter(|record| record.is_some())
                .count(),
            1
        );
    }

    #[test]
    fn declared_product_parameter_stays_one_logical_parameter() {
        let parameter = SemanticType::Product(vec![SemanticType::I64, SemanticType::Bool].into());
        let (module, owner, iterate, _, nodes) = solved_fixture(
            SemanticType::Unit,
            vec![parameter.clone()],
            SemanticType::I64,
        );
        let (payload, parameters) = closure_body_parameters(
            nodes[0].1.input.clone(),
            usize::from(module.definitions[owner].user_parameter_count),
        )
        .unwrap();
        assert_eq!(*payload, SemanticType::Unit);
        assert_eq!(parameters, vec![parameter.clone()]);
        assert_eq!(flatten_product(nodes[0].1.input.clone()).len(), 3);
        let (table, authorities) = issue(&module, &nodes);
        let record = authorities[iterate].as_ref().unwrap();
        assert!(object_matches_type(&table, record.state(), &parameter));
        let mut wrong_count = module.clone();
        wrong_count.definitions[owner].user_parameter_count = 2;
        let (_, authorities) = issue(&wrong_count, &nodes);
        assert!(!has_supplied_authority(&authorities));
    }

    #[test]
    fn materialization_reuses_equal_arm_ids_and_counts_recursive_roots() {
        let payload = SemanticType::Product(vec![SemanticType::I64, SemanticType::Bool].into());
        let result = SemanticType::Sum(vec![SemanticType::Unit, SemanticType::I64].into());
        let (module, _, iterate, _, nodes) =
            solved_fixture(payload.clone(), vec![SemanticType::I64], result.clone());
        let mut table = CallableSignatureTable::new();
        let existing = table.objects.push(SemanticObject::Bool);
        let objects_before = table.objects.len();
        let entries_before = table.entries.len();
        let authorities = publish(
            &module,
            &nodes,
            &SecondaryMap::new(),
            &mut table,
            &mut HashMap::new(),
        )
        .unwrap();
        let record = authorities[iterate].as_ref().unwrap();
        assert_eq!(table.objects[existing], SemanticObject::Bool);
        // Product payload: 3; scalar state: 1; sum result: 3. Exit/continue
        // reuse those roots and allocate no extra objects.
        assert_eq!(table.objects.len() - objects_before, 7);
        assert_eq!(table.entries.len() - entries_before, 0);
        assert!(object_matches_type(
            &table,
            record.capture_prefix()[0],
            &payload
        ));
        assert!(object_matches_type(&table, record.result(), &result));
        assert_eq!(record.step_exit(), record.result());
        assert_eq!(record.step_continue(), record.state());
        let (scalar_module, _, _, _, scalar_nodes) = solved_fixture(
            SemanticType::Unit,
            vec![SemanticType::I64],
            SemanticType::I64,
        );
        let (scalar_table, _) = issue(&scalar_module, &scalar_nodes);
        assert_eq!(scalar_table.objects.len(), 3);
        assert_eq!(scalar_table.entries.len(), 0);
    }

    #[test]
    fn callable_payload_allocation_accounts_for_interner_miss_and_hit() {
        let callable = SemanticType::Callable {
            domain: SemanticBox::new(SemanticType::I64),
            codomain: SemanticBox::new(SemanticType::Bool),
        };
        let (module, _, _, _, nodes) =
            solved_fixture(callable.clone(), vec![SemanticType::I64], SemanticType::I64);
        let mut table = CallableSignatureTable::new();
        let mut interner = HashMap::new();
        publish(
            &module,
            &nodes,
            &SecondaryMap::new(),
            &mut table,
            &mut interner,
        )
        .unwrap();
        assert_eq!(table.objects.len(), 5);
        assert_eq!(table.entries.len(), 1);
        let objects_before = table.objects.len();
        let entries_before = table.entries.len();
        publish(
            &module,
            &nodes,
            &SecondaryMap::new(),
            &mut table,
            &mut interner,
        )
        .unwrap();
        assert_eq!(table.objects.len() - objects_before, 3);
        assert_eq!(table.entries.len() - entries_before, 0);
    }

    #[test]
    fn producer_appends_after_legacy_and_projection_publication() {
        for (payload, result, delta) in [
            (SemanticType::Unit, SemanticType::I64, 3),
            (
                SemanticType::Product(vec![SemanticType::I64, SemanticType::Bool].into()),
                SemanticType::Sum(vec![SemanticType::Unit, SemanticType::I64].into()),
                7,
            ),
        ] {
            let (module, owner, iterate, step, nodes) =
                solved_fixture(payload, vec![SemanticType::I64], result.clone());
            let definitions = [(owner, nodes[0].1.input.clone(), result)];
            let mut unsupported = module.clone();
            unsupported.graph.nodes[iterate] = MonoCatNode::CatIterate {
                step,
                capture_components: 2,
            };
            // Only eligibility differs; the graph walk and solved inputs to
            // legacy/projection publication are byte-for-byte the same probe.
            let (before, before_visible, before_bodies, before_authorities) =
                super::super::build_callable_signatures(&unsupported, &definitions, &nodes)
                    .unwrap();
            let (after, after_visible, after_bodies, authorities) =
                super::super::build_callable_signatures(&module, &definitions, &nodes).unwrap();
            assert!(!has_supplied_authority(&before_authorities));
            assert!(authorities[iterate].is_some());
            assert_eq!(after.objects.len() - before.objects.len(), delta);
            assert!(
                before
                    .objects
                    .iter()
                    .eq(after.objects.iter().take(before.objects.len()))
            );
            assert!(before.entries.iter().eq(after.entries.iter()));
            assert!(before.by_definition.iter().eq(after.by_definition.iter()));
            assert!(
                before
                    .outputs_by_definition
                    .iter()
                    .eq(after.outputs_by_definition.iter())
            );
            assert_eq!(before_visible, after_visible);
            assert_eq!(before_bodies, after_bodies);
        }
    }

    #[test]
    fn unsupported_solved_shapes_issue_no_records() {
        let (module, _, _, _, nodes) = solved_fixture(
            SemanticType::Unit,
            vec![SemanticType::I64],
            SemanticType::I64,
        );
        let mut variants = Vec::new();
        let mut wrong_input = nodes.clone();
        wrong_input[1].1.input = SemanticType::I64;
        variants.push(wrong_input);
        let mut wrong_exit = nodes.clone();
        wrong_exit[1].1.output =
            SemanticType::Sum(vec![SemanticType::Bool, SemanticType::I64].into());
        variants.push(wrong_exit);
        let mut wrong_continue = nodes.clone();
        wrong_continue[1].1.output =
            SemanticType::Sum(vec![SemanticType::I64, SemanticType::Bool].into());
        variants.push(wrong_continue);
        let mut wrong_arms = nodes.clone();
        wrong_arms[1].1.output = SemanticType::Sum(vec![SemanticType::I64].into());
        variants.push(wrong_arms);
        for malformed in variants {
            let (table, authorities) = issue(&module, &malformed);
            assert!(!has_supplied_authority(&authorities));
            assert!(table.objects.is_empty());
        }
        for rejected in [
            SemanticType::Environment(SemanticBox::new(SemanticType::Unit)),
            SemanticType::Variable(0),
        ] {
            for (payload, parameter, result) in [
                (rejected.clone(), SemanticType::I64, SemanticType::I64),
                (SemanticType::Unit, rejected.clone(), SemanticType::I64),
                (SemanticType::Unit, SemanticType::I64, rejected.clone()),
            ] {
                let (module, _, _, _, nodes) = solved_fixture(payload, vec![parameter], result);
                let (table, authorities) = issue(&module, &nodes);
                assert!(!has_supplied_authority(&authorities));
                assert!(table.objects.is_empty());
            }
        }
    }

    #[test]
    fn structural_prefix_alone_does_not_require_hidden_authority() {
        let (module, owner, iterate, step, nodes) = solved_fixture(
            SemanticType::Unit,
            vec![SemanticType::I64],
            SemanticType::I64,
        );
        let mut unsupported = Vec::new();
        let mut function_owner = module.clone();
        function_owner.definitions[owner].kind = DefinitionKind::Function;
        unsupported.push(function_owner);
        let mut different_root = module.clone();
        different_root.definitions[owner].root = step;
        unsupported.push(different_root);
        let mut duplicate_owner = module.clone();
        duplicate_owner
            .definitions
            .push(definition(iterate, DefinitionKind::Closure, 1));
        unsupported.push(duplicate_owner);
        let mut wrong_capture_count = module.clone();
        wrong_capture_count.graph.nodes[iterate] = MonoCatNode::CatIterate {
            step,
            capture_components: 2,
        };
        unsupported.push(wrong_capture_count);
        for module in unsupported {
            let (table, authorities) = issue(&module, &nodes);
            assert!(!has_supplied_authority(&authorities));
            assert!(validate_solved(&module, &nodes, &table, &authorities).is_ok());
        }
        let (empty_module, _, _, _, empty_nodes) =
            solved_fixture(SemanticType::Unit, vec![], SemanticType::I64);
        let (_, authorities) = issue(&empty_module, &empty_nodes);
        assert!(!has_supplied_authority(&authorities));
    }

    #[test]
    fn solved_completeness_rejects_missing_extra_and_miskeyed_records() {
        let (mut module, _, iterate, step, nodes) = solved_fixture(
            SemanticType::Unit,
            vec![SemanticType::I64],
            SemanticType::I64,
        );
        let (table, valid) = issue(&module, &nodes);
        assert!(validate_solved(&module, &nodes, &table, &valid).is_ok());
        let mut missing = valid.clone();
        missing[iterate] = None;
        assert!(validate_solved(&module, &nodes, &table, &missing).is_err());
        let mut extra = valid.clone();
        extra[step] = valid[iterate].clone();
        assert!(validate_solved(&module, &nodes, &table, &extra).is_err());
        let mut miskeyed = valid.clone();
        miskeyed[iterate] = None;
        miskeyed[MonoCatId::from_u32(99)] = valid[iterate].clone();
        assert!(validate_solved(&module, &nodes, &table, &miskeyed).is_err());
        module
            .definitions
            .values_mut()
            .next()
            .unwrap()
            .user_parameter_count = 2;
        assert!(validate_solved(&module, &nodes, &table, &valid).is_err());
        assert!(validate_solved(&module, &nodes, &table, &SecondaryMap::new()).is_ok());
    }

    #[test]
    fn published_postcondition_rejects_record_and_owner_forgeries() {
        let (mut module, _, iterate, step, nodes) = solved_fixture(
            SemanticType::Unit,
            vec![SemanticType::I64],
            SemanticType::I64,
        );
        let (table, authorities) = issue(&module, &nodes);
        module.callable_signatures = table;
        module.iterate_semantic_authorities = authorities;
        module
            .definitions
            .push(definition(step, DefinitionKind::Function, 1));
        assert!(validate_published(&module).is_ok());
        for mutation in [
            "duplicate_prefix",
            "wrong_owner",
            "wrong_step",
            "wrong_exit",
            "wrong_continue",
        ] {
            let mut forged = module.clone();
            tamper_iterate_authority_for_test(&mut forged, iterate, mutation);
            assert!(validate_published(&forged).is_err(), "accepted {mutation}");
        }
        let mut wrong_kind = module.clone();
        wrong_kind.iterate_semantic_authorities[iterate]
            .as_mut()
            .unwrap()
            .kind = IterateCaptureKind::SourceProduct;
        assert!(validate_published(&wrong_kind).is_err());
        let mut wrong_iterate = module.clone();
        wrong_iterate.iterate_semantic_authorities[iterate]
            .as_mut()
            .unwrap()
            .iterate = step;
        assert!(validate_published(&wrong_iterate).is_err());
        let mut missing_object = module.clone();
        missing_object.iterate_semantic_authorities[iterate]
            .as_mut()
            .unwrap()
            .capture_prefix[0] = SemanticObjectId::from_u32(99);
        assert!(validate_published(&missing_object).is_err());
        let mut duplicate_owner = module.clone();
        duplicate_owner
            .definitions
            .push(definition(iterate, DefinitionKind::Closure, 1));
        assert!(validate_published(&duplicate_owner).is_err());
        for visible_node in [iterate, step] {
            let mut mixed = module.clone();
            let record = mixed.iterate_semantic_authorities[iterate]
                .as_ref()
                .unwrap();
            mixed.node_semantic_signatures[visible_node] = Some(SemanticMorphismSignature {
                source: record.state(),
                target: record.result(),
            });
            assert!(validate_published(&mixed).is_err());
        }
        let mut fallback = module.clone();
        fallback.iterate_semantic_authorities =
            SecondaryMap::with_default(module.iterate_semantic_authorities[iterate].clone());
        assert!(validate_published(&fallback).is_err());
    }

    #[test]
    fn existing_validator_rejects_stored_and_default_hidden_authority_distinctly() {
        let (mut module, _, iterate, _, nodes) = solved_fixture(
            SemanticType::Unit,
            vec![SemanticType::I64],
            SemanticType::I64,
        );
        let (table, authorities) = issue(&module, &nodes);
        module.callable_signatures = table;
        module.iterate_semantic_authorities = authorities;
        for supplied in [
            module.iterate_semantic_authorities.clone(),
            SecondaryMap::with_default(module.iterate_semantic_authorities[iterate].clone()),
        ] {
            let mut fixture = module.clone();
            fixture.iterate_semantic_authorities = supplied;
            let erased = EvidenceErasedMonoCatProgram::validate(
                MonomorphizedMonoCatProgram::from_parts(fixture, StructureGraph::new()),
            )
            .unwrap();
            assert!(matches!(
                super::super::validate_existing(erased),
                Err(super::super::ExistingSemanticSignatureError::SuppliedIterateSemanticAuthority),
            ));
        }
    }
}
