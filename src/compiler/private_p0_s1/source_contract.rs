//! Private declaration and generated-helper contracts reconstructed by exact
//! source associations. Display names and physical paths never select a target.
use super::monomorphic_graph::PrivateDefinitionKind;
use super::semantic::{PrivateMorphismSignature, PrivateSolvedProgram, SemanticType};
use crate::pcg::ids::BoundId;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId, PrivateP0MonoNode as Node};
use crate::pcg::source_entry::SourceEntryRealizationV1;
use anyhow::{Result, anyhow, ensure};
use cranelift_entity::SecondaryMap;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateDefinitionRole {
    Declaration,
    SourceStage {
        ordinal: u32,
    },
    GeneratedLet {
        occurrence: u32,
        parameter_ordinal: u16,
    },
    NestedLambda {
        occurrence: u32,
        layer: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateDefinitionContract {
    pub(crate) role: PrivateDefinitionRole,
    pub(crate) kind: PrivateDefinitionKind,
    pub(crate) user_parameter_count: u16,
    pub(crate) source_declaration: Box<[u8]>,
    pub(crate) concrete_semantics: PrivateMorphismSignature,
    /// Actual source arguments for declarations; empty for generated helpers.
    /// A zero-argument declaration and a one-Unit declaration stay distinct.
    pub(crate) source_parameters: Option<Box<[SemanticType]>>,
    pub(crate) source_result: Option<SemanticType>,
    pub(crate) canonical: Box<[u8]>,
}

pub(crate) fn reconstruct(
    program: &PrivateSolvedProgram,
) -> Result<SecondaryMap<DefId, Option<PrivateDefinitionContract>>> {
    let module = program.module();
    let mut records = SecondaryMap::new();
    let mut identities = BTreeSet::new();
    let root_declaration = |bound: BoundId| -> Result<Vec<u8>> {
        let authority = program
            .source()
            .categorical()
            .source()
            .bound()
            .source_root_authorities
            .get(&bound)
            .ok_or_else(|| {
                anyhow!("private definition requires exact logical source declaration authority")
            })?;
        Ok(authority
            .source()
            .declaration_identity()
            .canonical_bytes()
            .to_vec())
    };
    let source_root = |bound: BoundId| -> Result<DefId> {
        let mut found = module
            .source_root_binders
            .iter()
            .filter_map(|(definition, binder)| (*binder == bound).then_some(*definition));
        let definition = found
            .next()
            .ok_or_else(|| anyhow!("private generated helper has no source owner"))?;
        ensure!(
            found.next().is_none(),
            "private generated helper has ambiguous source owner"
        );
        Ok(definition)
    };

    for (definition, origin) in module.source_definition_origins.iter() {
        let Some(origin) = origin else {
            continue;
        };
        let binder = *module
            .source_root_binders
            .get(&definition)
            .ok_or_else(|| anyhow!("private declaration binder missing"))?;
        let declaration = root_declaration(binder)?;
        ensure!(
            origin.source_declaration().canonical_bytes() == declaration.as_slice(),
            "private declaration lineage disagrees with Bound origin"
        );
        let entry = module.source_entries.get(&definition);
        let (parameters, result) = if let Some(entry) = entry {
            ensure!(
                entry.source_binder == binder,
                "private declaration binder changed"
            );
            source_signature(program, definition)?
        } else {
            let bound = program.source().categorical().source().bound();
            ensure!(
                matches!(bound.nodes.get(binder), Some(crate::pcg::bound_node::BoundNode::Lambda { params, .. }) if params.is_empty()),
                "private nonzero declaration lacks source stage record"
            );
            ensure!(
                origin.bound().logical_parameter_count() == 0,
                "private zero-argument source authority mismatch"
            );
            let signature = program
                .definition_signature(definition)
                .ok_or_else(|| anyhow!("private zero-argument signature missing"))?;
            ensure!(
                signature.input == SemanticType::Unit,
                "private zero-argument definition input is not Unit"
            );
            (Vec::new(), signature.output.clone())
        };
        let signature = program
            .definition_signature(definition)
            .ok_or_else(|| anyhow!("private definition signature missing"))?
            .clone();
        insert(
            program,
            &mut records,
            &mut identities,
            definition,
            PrivateDefinitionRole::Declaration,
            declaration,
            signature,
            Some(parameters.into_boxed_slice()),
            Some(result),
            Some(origin.executable().canonical_bytes()),
        )?;
        let Some(entry) = entry else {
            continue;
        };
        for (ordinal, stage) in entry.stages.iter().enumerate() {
            ensure!(
                matches!(module.graph.nodes.get(stage.construction), Some(Node::Curry { func, .. }) if *func == stage.helper),
                "private source stage construction/helper mismatch"
            );
            let ordinal = u32::try_from(ordinal)
                .map_err(|_| anyhow!("private source stage ordinal overflow"))?;
            let signature = program
                .definition_signature(stage.helper)
                .ok_or_else(|| anyhow!("private source stage signature missing"))?
                .clone();
            insert(
                program,
                &mut records,
                &mut identities,
                stage.helper,
                PrivateDefinitionRole::SourceStage { ordinal },
                root_declaration(entry.source_binder)?,
                signature,
                None,
                None,
                None,
            )?;
        }
    }

    for binding in &module.generated_let_bindings {
        source_root(binding.source_owner)?;
        let Node::Curry { func, .. } = module
            .graph
            .nodes
            .get(binding.construction)
            .ok_or_else(|| anyhow!("private let construction missing"))?
        else {
            return Err(anyhow!("private let construction is not Curry"));
        };
        let signature = program
            .definition_signature(*func)
            .ok_or_else(|| anyhow!("private let helper signature missing"))?
            .clone();
        insert(
            program,
            &mut records,
            &mut identities,
            *func,
            PrivateDefinitionRole::GeneratedLet {
                occurrence: binding.occurrence,
                parameter_ordinal: binding.parameter_ordinal,
            },
            root_declaration(binding.source_owner)?,
            signature,
            None,
            None,
            None,
        )?;
    }
    for layer in &module.nested_closure_layers {
        source_root(layer.source_owner)?;
        ensure!(
            matches!(module.graph.nodes.get(layer.construction), Some(Node::Curry { func, .. }) if *func == layer.helper),
            "private nested layer construction/helper mismatch"
        );
        let signature = program
            .definition_signature(layer.helper)
            .ok_or_else(|| anyhow!("private nested helper signature missing"))?
            .clone();
        insert(
            program,
            &mut records,
            &mut identities,
            layer.helper,
            PrivateDefinitionRole::NestedLambda {
                occurrence: layer.lambda_ordinal,
                layer: layer.layer_ordinal,
            },
            root_declaration(layer.source_owner)?,
            signature,
            None,
            None,
            None,
        )?;
    }
    for (definition, _) in module.definitions.iter() {
        ensure!(
            records.get(definition).and_then(Option::as_ref).is_some(),
            "private definition has no declaration/generated-source contract"
        );
    }
    Ok(records)
}

fn source_signature(
    program: &PrivateSolvedProgram,
    definition: DefId,
) -> Result<(Vec<SemanticType>, SemanticType)> {
    let module = program.module();
    let entry = module
        .source_entries
        .get(&definition)
        .ok_or_else(|| anyhow!("private source entry missing"))?;
    let mut parameters = Vec::new();
    let mut output = program
        .definition_signature(definition)
        .ok_or_else(|| anyhow!("private declaration semantic signature missing"))?
        .output
        .clone();
    for (index, stage) in entry.stages.iter().enumerate() {
        let data = module
            .definitions
            .get(stage.helper)
            .ok_or_else(|| anyhow!("private stage definition missing"))?;
        ensure!(
            data.kind == PrivateDefinitionKind::Closure,
            "private source stage must name a closure helper"
        );
        let signature = program
            .definition_signature(stage.helper)
            .ok_or_else(|| anyhow!("private stage semantic signature missing"))?;
        let (_, arguments) = super::semantic::closure_body_parameters(
            signature.input.clone(),
            usize::from(data.user_parameter_count),
        )?;
        match entry.realization {
            SourceEntryRealizationV1::CurriedStages => {
                ensure!(
                    arguments.len() == 1,
                    "private curried stage must retain one source parameter"
                );
                ensure!(
                    stage.applied_parameters.as_ref() == &entry.parameter_binders[..index],
                    "private curried stage changed earlier parameter custody"
                );
                let SemanticType::Callable { domain, codomain } = output else {
                    return Err(anyhow!("private declared source stage is not callable"));
                };
                ensure!(
                    *domain == arguments[0] && *codomain == signature.output,
                    "private source stage signature does not match its callable protocol"
                );
            }
            SourceEntryRealizationV1::SaturatedUnaryIterate => {
                ensure!(
                    entry.stages.len() == 1 && arguments.len() == entry.parameter_binders.len(),
                    "private Iterate source parameter spine differs from declaration"
                );
            }
        }
        parameters.extend(arguments);
        output = signature.output.clone();
    }
    ensure!(
        parameters.len() == entry.parameter_binders.len(),
        "private source signature lost zero/Unit or curried argument count"
    );
    Ok((parameters, output))
}

#[allow(clippy::too_many_arguments)]
fn insert(
    program: &PrivateSolvedProgram,
    records: &mut SecondaryMap<DefId, Option<PrivateDefinitionContract>>,
    identities: &mut BTreeSet<Vec<u8>>,
    definition: DefId,
    role: PrivateDefinitionRole,
    source_declaration: Vec<u8>,
    signature: PrivateMorphismSignature,
    parameters: Option<Box<[SemanticType]>>,
    result: Option<SemanticType>,
    executable: Option<&[u8]>,
) -> Result<()> {
    let mut identity = b"LOOM_PRIVATE_P0_S1_DEFINITION_COORDINATE_V1".to_vec();
    bytes(&mut identity, &source_declaration)?;
    match role {
        PrivateDefinitionRole::Declaration => identity.push(0),
        PrivateDefinitionRole::SourceStage { ordinal } => {
            identity.push(1);
            identity.extend_from_slice(&ordinal.to_le_bytes());
        }
        PrivateDefinitionRole::GeneratedLet {
            occurrence,
            parameter_ordinal,
        } => {
            identity.push(2);
            identity.extend_from_slice(&occurrence.to_le_bytes());
            identity.extend_from_slice(&parameter_ordinal.to_le_bytes());
        }
        PrivateDefinitionRole::NestedLambda { occurrence, layer } => {
            identity.push(3);
            identity.extend_from_slice(&occurrence.to_le_bytes());
            identity.extend_from_slice(&layer.to_le_bytes());
        }
    }
    let data = program
        .module()
        .definitions
        .get(definition)
        .ok_or_else(|| anyhow!("private definition contract refers to missing definition"))?;
    let mut canonical = b"LOOM_PRIVATE_P0_S1_DEFINITION_CONTRACT_V1".to_vec();
    bytes(&mut canonical, &identity)?;
    canonical.push(match data.kind {
        PrivateDefinitionKind::Function => 0,
        PrivateDefinitionKind::Closure => 1,
        PrivateDefinitionKind::GlobalInitializer => 2,
    });
    canonical.extend_from_slice(&data.user_parameter_count.to_le_bytes());
    bytes(&mut canonical, executable.unwrap_or(&[]))?;
    bytes(&mut canonical, &signature.canonical_bytes()?)?;
    if let Some(parameters) = &parameters {
        canonical.push(1);
        count(&mut canonical, parameters.len())?;
        for parameter in parameters.iter() {
            bytes(&mut canonical, &parameter.canonical_bytes()?)?;
        }
        bytes(
            &mut canonical,
            &result
                .as_ref()
                .ok_or_else(|| anyhow!("private source result missing"))?
                .canonical_bytes()?,
        )?;
    } else {
        ensure!(
            result.is_none(),
            "private generated contract supplied unmatched source result"
        );
        canonical.push(0);
    }
    let record = PrivateDefinitionContract {
        role,
        kind: data.kind,
        user_parameter_count: data.user_parameter_count,
        source_declaration: source_declaration.into_boxed_slice(),
        concrete_semantics: signature,
        source_parameters: parameters,
        source_result: result,
        canonical: canonical.into_boxed_slice(),
    };
    if let Some(existing) = records.get(definition).and_then(Option::as_ref) {
        ensure!(
            *existing == record,
            "private definition has contradictory generated/source contracts"
        );
    } else {
        ensure!(
            identities.insert(identity),
            "distinct private definitions share one source coordinate"
        );
        records[definition] = Some(record);
    }
    Ok(())
}
fn count(destination: &mut Vec<u8>, value: usize) -> Result<()> {
    destination.extend_from_slice(
        &u32::try_from(value)
            .map_err(|_| anyhow!("private source contract count overflow"))?
            .to_le_bytes(),
    );
    Ok(())
}
fn bytes(destination: &mut Vec<u8>, value: &[u8]) -> Result<()> {
    count(destination, value.len())?;
    destination.extend_from_slice(value);
    Ok(())
}
