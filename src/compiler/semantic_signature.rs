use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::callable_signature::{
    CallableEntrySignature, CallableSignatureTable, OwnershipConvention, SemanticMorphismSignature,
    SemanticObject,
};
use crate::pcg::ids::{DefId, MonoCatId, SemanticObjectId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use anyhow::{Result, anyhow, bail};
use cranelift_entity::SecondaryMap;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::convert::Infallible;

mod iterate_authority;
pub use iterate_authority::IterateCaptureKind;
pub(crate) use iterate_authority::IterateSemanticAuthorityV1;
#[cfg(test)]
pub(crate) use iterate_authority::tamper_iterate_authority_for_test;

#[cfg(test)]
#[path = "semantic_entry_review_probes.rs"]
mod entry_review_probes;

#[cfg(test)]
mod cp008_stage3_tests;

#[cfg(test)]
mod cp008_stage4_tests;

#[cfg(test)]
mod cp008_c469_tests;

#[cfg(test)]
mod cp008_c469_equivalence_tests;

/// Constructed only by this semantic producer and retained with the exact
/// sealed/opened module. Projection interpretation and separately classified
/// genuine source results; neither supplies a callable domain or capture slot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ProjectionBodies(BTreeMap<DefId, ProjectionBody>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProjectionBody {
    definition: DefId,
    root: MonoCatId,
    parameters: u16,
    input: SemanticObjectId,
    results: BTreeMap<MonoCatId, ProjectionResult>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProjectionResult {
    object: SemanticObjectId,
    // Issued from the unprojected solved output, never inferred from object shape.
    source_output: bool,
}

impl ProjectionBodies {
    pub(crate) fn roots(&self) -> impl Iterator<Item = SemanticObjectId> + '_ {
        self.0.values().flat_map(|body| {
            std::iter::once(body.input).chain(body.results.values().map(|r| r.object))
        })
    }
    pub(crate) fn records(&self) -> impl DoubleEndedIterator<Item = usize> + '_ {
        self.0.values().map(|body| body.results.len())
    }

    pub(crate) fn lookup_work(&self) -> usize {
        self.0.len().saturating_add(1)
    }

    pub(crate) fn body<'a>(
        &'a self,
        module: &MonoCatModule,
        definition: DefId,
    ) -> Result<Option<&'a ProjectionBody>> {
        let Some(body) = self.0.get(&definition) else {
            return Ok(None);
        };
        let owner = module
            .definitions
            .get(definition)
            .ok_or_else(|| anyhow!("projection body owner is absent"))?;
        if body.definition != definition
            || owner.kind != DefinitionKind::Closure
            || owner.root != body.root
            || owner.user_parameter_count != body.parameters
        {
            bail!("projection body owner/root/convention mismatch");
        }
        Ok(Some(body))
    }
}

impl ProjectionBody {
    pub(crate) fn input(&self) -> SemanticObjectId {
        self.input
    }
    pub(crate) fn root(&self) -> MonoCatId {
        self.root
    }
    pub(crate) fn result_lookup_work(&self) -> usize {
        self.results.len().saturating_add(1)
    }
    pub(crate) fn result(&self, node: MonoCatId) -> Option<SemanticObjectId> {
        self.results.get(&node).map(|result| result.object)
    }
    pub(crate) fn source_result(&self, node: MonoCatId) -> Option<SemanticObjectId> {
        self.results
            .get(&node)
            .filter(|result| result.source_output)
            .map(|result| result.object)
    }
}

#[cfg(test)]
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub(crate) enum ExistingSemanticSignatureError {
    #[error("definition {0:?} lacks a concrete signature")]
    MissingDefinitionSignature(DefId),
    #[error("semantic fixture references missing structure {0:?}")]
    MissingStructure(StructureId),
    #[error("definition {definition:?} references missing root {root:?}")]
    MissingDefinitionRoot { definition: DefId, root: MonoCatId },
    #[error("node {node:?} references missing child {child:?}")]
    MissingNodeChild { node: MonoCatId, child: MonoCatId },
    #[error("semantic fixture references missing graph node {0:?}")]
    MissingGraphNode(MonoCatId),
    #[error("node {node:?} references missing helper definition {definition:?}")]
    MissingHelperDefinition { node: MonoCatId, definition: DefId },
    #[error("sum node {0:?} lacks the semantic or concrete signature required by lowering")]
    MissingSumNodeSignature(MonoCatId),
    #[error("definition {definition:?} references unknown callable signature {signature:?}")]
    MissingCallableSignature {
        definition: DefId,
        signature: crate::pcg::ids::CallableEntrySignatureId,
    },
    #[error("definition {definition:?} references unknown semantic output {object:?}")]
    MissingDefinitionOutput {
        definition: DefId,
        object: crate::pcg::ids::SemanticObjectId,
    },
    #[error("callable signature {signature:?} references an unknown semantic object")]
    MissingCallableObject {
        signature: crate::pcg::ids::CallableEntrySignatureId,
    },
    #[error("callable signature {signature:?} references an unknown effect identity")]
    MissingCallableEffect {
        signature: crate::pcg::ids::CallableEntrySignatureId,
    },
    #[error("semantic object {object:?} references unknown child {child:?}")]
    MissingSemanticObjectChild {
        object: crate::pcg::ids::SemanticObjectId,
        child: crate::pcg::ids::SemanticObjectId,
    },
    #[error("semantic fixture references unknown semantic object {0:?}")]
    MissingSemanticObject(crate::pcg::ids::SemanticObjectId),
    #[error("node {node:?} references an unknown semantic object")]
    MissingNodeSemanticObject { node: MonoCatId },
    #[error("reachable node {0:?} lacks its required concrete signature")]
    MissingNodeConcreteSignature(MonoCatId),
    #[error("reachable node {0:?} lacks its required semantic signature")]
    MissingNodeSemanticSignature(MonoCatId),
    #[error("definition {definition:?} root {root:?} contradicts its concrete signature")]
    DefinitionRootSignatureMismatch { definition: DefId, root: MonoCatId },
    #[error("node {node:?} is forbidden at the semantically typed fixture boundary: {kind}")]
    ForbiddenTypedFixtureNode { node: MonoCatId, kind: &'static str },
    #[error("callable mapping refers to missing definition {0:?}")]
    StaleCallableDefinition(DefId),
    #[error("callable output mapping refers to missing definition {0:?}")]
    StaleCallableOutputDefinition(DefId),
    #[error("callable signature {0:?} is still reserved")]
    ReservedCallableSignature(crate::pcg::ids::CallableEntrySignatureId),
    #[error("callable table pure-effect identity {0:?} is missing")]
    MissingPureEffect(crate::pcg::ids::EffectSignatureId),
    #[error(
        "definition {definition:?} output {output:?} differs from callable codomain {codomain:?}"
    )]
    CallableOutputMismatch {
        definition: DefId,
        output: crate::pcg::ids::SemanticObjectId,
        codomain: crate::pcg::ids::SemanticObjectId,
    },
    #[error("node {node:?} helper definition {definition:?} lacks a callable mapping")]
    MissingHelperCallableMapping { node: MonoCatId, definition: DefId },
    #[error("node {node:?} and helper definition {definition:?} use different callable protocols")]
    HelperCallableProtocolMismatch { node: MonoCatId, definition: DefId },
    #[error("node {node:?} has contradictory concrete and semantic {position} signatures")]
    NodeConcreteSemanticMismatch {
        node: MonoCatId,
        position: &'static str,
    },
    #[error("definition {definition:?} has a contradictory semantic {position} mapping")]
    DefinitionConcreteSemanticMismatch {
        definition: DefId,
        position: &'static str,
    },
    #[error("initializer {0:?} lacks a consistent Unit-to-result semantic entry")]
    InvalidInitializerEntry(DefId),
    #[error("semantic fixture supplied derivation-only Iterate authority")]
    SuppliedIterateSemanticAuthority,
}

#[cfg(test)]
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeSignatureDisposition {
    ConcreteOnly,
    SemanticOnly,
    ConcreteAndSemantic,
    ConcreteOrSemantic,
    NoNodeSignatureRequired,
    ForbiddenInSemanticallyTypedFixture,
}

pub(crate) struct SemanticPassAccess {
    _private: (),
}

impl SemanticPassAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct SemanticDerivationCertificate {
    _private: (),
}

impl SemanticDerivationCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

#[cfg(test)]
pub(crate) struct ExistingSemanticValidationCertificate {
    _private: (),
}

#[cfg(test)]
impl ExistingSemanticValidationCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

/// A local semantic relationship borrowed from one sealed source program.
///
/// This is neither a callable protocol nor permission to execute the initializer.
/// Stable owner/declaration binding belongs to a later, separately checked pass.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ValidatedInitializerEntry<'a> {
    source: &'a SemanticallyTypedMonoCatProgram,
    definition: DefId,
    root: MonoCatId,
    input: SemanticObjectId,
    output: SemanticObjectId,
    source_arity: u16,
}

/// Nonsemantic work classes exposed by the observed local-entry checker.
///
/// The semantic layer deliberately does not depend on the I1 observer. A later
/// private caller maps these events into its own transaction-local accounting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InitializerEntryObservationWorkV1 {
    RecordVisit,
    Comparison,
    WorkspaceMutation,
    WorkspaceReservation,
}

/// Checked local coordinates borrowed from one exact opened module.
///
/// These facts are not a semantic certificate or stable entry identity. The
/// later consumer must still bind them to its independently derived owner.
#[derive(Clone, Copy)]
pub(crate) struct CheckedInitializerEntryFacts<'a> {
    module: &'a MonoCatModule,
    definition: DefId,
    root: MonoCatId,
    input: SemanticObjectId,
    output: SemanticObjectId,
    source_arity: u16,
}

impl<'a> CheckedInitializerEntryFacts<'a> {
    pub(crate) fn module(&self) -> &'a MonoCatModule {
        self.module
    }

    pub(crate) fn definition(&self) -> DefId {
        self.definition
    }

    pub(crate) fn root(&self) -> MonoCatId {
        self.root
    }

    pub(crate) fn input(&self) -> SemanticObjectId {
        self.input
    }

    pub(crate) fn output(&self) -> SemanticObjectId {
        self.output
    }

    pub(crate) fn source_arity(&self) -> u16 {
        self.source_arity
    }
}

impl<'a> ValidatedInitializerEntry<'a> {
    pub(crate) fn source(&self) -> &'a SemanticallyTypedMonoCatProgram {
        self.source
    }

    pub(crate) fn definition(&self) -> DefId {
        self.definition
    }

    pub(crate) fn root(&self) -> MonoCatId {
        self.root
    }

    pub(crate) fn input(&self) -> SemanticObjectId {
        self.input
    }

    pub(crate) fn output(&self) -> SemanticObjectId {
        self.output
    }

    pub(crate) fn source_arity(&self) -> u16 {
        self.source_arity
    }

    pub(crate) fn logical_argument_count(&self) -> usize {
        0
    }
}

pub(crate) fn validated_initializer_entry(
    source: &SemanticallyTypedMonoCatProgram,
    definition: DefId,
) -> Option<ValidatedInitializerEntry<'_>> {
    let (root, input, output, source_arity) = initializer_entry_parts(source.module(), definition)?;
    Some(ValidatedInitializerEntry {
        source,
        definition,
        root,
        input,
        output,
        source_arity,
    })
}

// This raw-module checker returns local facts, never a validated view. Both
// sealing paths use it before issuing their private semantic certificate.
fn initializer_entry_parts(
    module: &MonoCatModule,
    definition: DefId,
) -> Option<(MonoCatId, SemanticObjectId, SemanticObjectId, u16)> {
    match checked_initializer_entry_facts_observed(module, definition, |_, _| {
        Ok::<(), Infallible>(())
    }) {
        Ok(Some(facts)) => Some((
            facts.root(),
            facts.input(),
            facts.output(),
            facts.source_arity(),
        )),
        Ok(None) => None,
        Err(never) => match never {},
    }
}

/// Check one initializer entry against the exact opened module while allowing
/// a private caller to interrupt before any newly observed read or workspace
/// mutation. Invalid local authority remains `Ok(None)`; observer interruption
/// remains `Err(E)` and therefore cannot be mistaken for an absent entry.
pub(crate) fn checked_initializer_entry_facts_observed<'a, E>(
    module: &'a MonoCatModule,
    definition: DefId,
    mut observe: impl FnMut(InitializerEntryObservationWorkV1, usize) -> Result<(), E>,
) -> Result<Option<CheckedInitializerEntryFacts<'a>>, E> {
    use InitializerEntryObservationWorkV1::{Comparison, RecordVisit};

    observe(RecordVisit, 1)?;
    let Some(data) = module.definitions.get(definition) else {
        return Ok(None);
    };
    observe(Comparison, 1)?;
    match data.kind {
        DefinitionKind::Function | DefinitionKind::Closure => return Ok(None),
        DefinitionKind::GlobalInitializer => {}
    }

    observe(RecordVisit, 1)?;
    if module.graph.nodes.get(data.root).is_none() {
        return Ok(None);
    }
    observe(RecordVisit, 1)?;
    let Some(signature) = module
        .node_semantic_signatures
        .get(data.root)
        .and_then(Option::as_ref)
        .copied()
    else {
        return Ok(None);
    };
    let table = &module.callable_signatures;
    observe(RecordVisit, 1)?;
    let Some(input) = table.objects.get(signature.source) else {
        return Ok(None);
    };
    observe(Comparison, 1)?;
    if !matches!(input, SemanticObject::Unit) {
        return Ok(None);
    }
    observe(RecordVisit, 1)?;
    let Some(output) = table
        .outputs_by_definition
        .get(definition)
        .and_then(|output| *output)
    else {
        return Ok(None);
    };
    if !semantic_objects_match_observed(table, signature.target, output, &mut observe)? {
        return Ok(None);
    }
    Ok(Some(CheckedInitializerEntryFacts {
        module,
        definition,
        root: data.root,
        input: signature.source,
        output,
        source_arity: data.user_parameter_count,
    }))
}

/// Compare complete semantic content, resolving every reference even when two
/// local IDs coincide. The producer emits finite objects; a fixture cycle is
/// not evidence of equality. The explicit stack avoids recursive traversal.
fn semantic_objects_match(
    table: &CallableSignatureTable,
    left: SemanticObjectId,
    right: SemanticObjectId,
) -> bool {
    match semantic_objects_match_observed(table, left, right, |_, _| Ok::<(), Infallible>(())) {
        Ok(equal) => equal,
        Err(never) => match never {},
    }
}

fn semantic_objects_match_observed<E>(
    table: &CallableSignatureTable,
    left: SemanticObjectId,
    right: SemanticObjectId,
    mut observe: impl FnMut(InitializerEntryObservationWorkV1, usize) -> Result<(), E>,
) -> Result<bool, E> {
    use InitializerEntryObservationWorkV1::{
        Comparison, RecordVisit, WorkspaceMutation, WorkspaceReservation,
    };

    observe(WorkspaceReservation, 1)?;
    observe(WorkspaceMutation, 1)?;
    let mut pending = vec![(left, right, false)];
    let mut active = HashSet::new();
    let mut complete = HashSet::new();
    loop {
        observe(Comparison, 1)?;
        if pending.is_empty() {
            break;
        }
        observe(WorkspaceMutation, 1)?;
        let (left, right, exiting) = pending.pop().expect("checked nonempty");
        observe(Comparison, 1)?;
        if exiting {
            observe(WorkspaceMutation, 1)?;
            active.remove(&(left, right));
            observe(WorkspaceReservation, 1)?;
            observe(WorkspaceMutation, 1)?;
            complete.insert((left, right));
            continue;
        }
        observe(Comparison, 1)?;
        if complete.contains(&(left, right)) {
            continue;
        }
        observe(Comparison, 1)?;
        if active.contains(&(left, right)) {
            return Ok(false);
        }
        observe(WorkspaceReservation, 1)?;
        observe(WorkspaceMutation, 1)?;
        active.insert((left, right));
        observe(RecordVisit, 2)?;
        let (Some(left_object), Some(right_object)) =
            (table.objects.get(left), table.objects.get(right))
        else {
            return Ok(false);
        };
        observe(WorkspaceReservation, 1)?;
        observe(WorkspaceMutation, 1)?;
        pending.push((left, right, true));
        observe(Comparison, 1)?;
        match (left_object, right_object) {
            (SemanticObject::Unit, SemanticObject::Unit)
            | (SemanticObject::I64, SemanticObject::I64)
            | (SemanticObject::Bool, SemanticObject::Bool) => {}
            (SemanticObject::Product(left), SemanticObject::Product(right))
            | (SemanticObject::Sum(left), SemanticObject::Sum(right)) => {
                observe(Comparison, 1)?;
                if left.len() != right.len() {
                    return Ok(false);
                }
                if !left.is_empty() {
                    observe(RecordVisit, left.len())?;
                    observe(RecordVisit, right.len())?;
                    observe(WorkspaceReservation, left.len())?;
                    observe(WorkspaceMutation, left.len())?;
                    pending.extend(left.iter().zip(right).map(|(l, r)| (*l, *r, false)));
                }
            }
            (SemanticObject::Callable(left), SemanticObject::Callable(right)) => {
                observe(RecordVisit, 2)?;
                let (Ok(left), Ok(right)) = (table.semantic(*left), table.semantic(*right)) else {
                    return Ok(false);
                };
                observe(RecordVisit, 2)?;
                let (Some(left_effect), Some(right_effect)) = (
                    table.effects.get(left.effects),
                    table.effects.get(right.effects),
                ) else {
                    return Ok(false);
                };
                // The two ownership fields and effect content are three
                // distinct comparisons even though V1 currently has one effect.
                observe(Comparison, 3)?;
                if left.parameter_ownership != right.parameter_ownership
                    || left.result_ownership != right.result_ownership
                    || left_effect != right_effect
                {
                    return Ok(false);
                }
                observe(WorkspaceReservation, 2)?;
                observe(WorkspaceMutation, 2)?;
                pending.push((left.domain, right.domain, false));
                pending.push((left.codomain, right.codomain, false));
            }
            _ => return Ok(false),
        }
    }
    Ok(true)
}

#[cfg(test)]
fn node_signature_disposition(node: &MonoCatNode) -> NodeSignatureDisposition {
    use NodeSignatureDisposition::{
        ConcreteOrSemantic, ForbiddenInSemanticallyTypedFixture, NoNodeSignatureRequired,
    };
    match node {
        // Sum fixtures must retain at least one exact signature authority so
        // later representation tests can exercise concrete-only and
        // semantic-only sum layouts independently.
        MonoCatNode::CatInl | MonoCatNode::CatInr | MonoCatNode::CatCase { .. } => {
            ConcreteOrSemantic
        }
        // The separately validated hand-authored fixture path exists to test
        // later defensive boundaries. Production derive() has the stronger
        // all-reachable-node postcondition below.
        MonoCatNode::CatIdentity
        | MonoCatNode::CatCompose { .. }
        | MonoCatNode::CatFanout { .. }
        | MonoCatNode::CatFst
        | MonoCatNode::CatSnd
        | MonoCatNode::CatUnit
        | MonoCatNode::CatSelect { .. }
        | MonoCatNode::CatIf { .. }
        | MonoCatNode::CatConstant(_)
        | MonoCatNode::CatPrimitive { .. }
        | MonoCatNode::CatCurry { .. }
        | MonoCatNode::CatUncurry { .. }
        | MonoCatNode::CatEval { .. }
        | MonoCatNode::CatApplyStatic { .. }
        | MonoCatNode::CatFix { .. }
        | MonoCatNode::CatCurrentClosure
        | MonoCatNode::CatTailRec { .. }
        | MonoCatNode::CatIterate { .. }
        | MonoCatNode::CatCaptureAccess { .. }
        | MonoCatNode::Drop { .. }
        | MonoCatNode::RcInc { .. }
        | MonoCatNode::Metadata { .. } => NoNodeSignatureRequired,
        MonoCatNode::CatEvidenceOperation { .. } => ForbiddenInSemanticallyTypedFixture,
    }
}

fn validate_derived_postconditions(
    module: &MonoCatModule,
    structures: &StructureGraph,
) -> Result<()> {
    let mut reachable = HashSet::new();
    let mut pending = module
        .definitions
        .iter()
        .map(|(definition, data)| {
            let signature = data
                .signature
                .as_ref()
                .ok_or_else(|| anyhow!("definition {definition:?} lacks its derived signature"))?;
            for structure in [signature.source, signature.target] {
                if structures.nodes.get(structure).is_none() {
                    bail!("definition {definition:?} references missing structure {structure:?}");
                }
            }
            Ok(data.root)
        })
        .collect::<Result<Vec<_>>>()?;

    while let Some(node) = pending.pop() {
        if !reachable.insert(node) {
            continue;
        }
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or_else(|| anyhow!("derived topology references missing node {node:?}"))?;
        if matches!(value, MonoCatNode::CatEvidenceOperation { .. }) {
            bail!("static evidence survived semantic signature derivation at {node:?}");
        }
        let signature = module
            .node_signatures
            .get(node)
            .and_then(Option::as_ref)
            .ok_or_else(|| anyhow!("reachable node {node:?} lacks its derived signature"))?;
        for structure in [signature.source, signature.target] {
            if structures.nodes.get(structure).is_none() {
                bail!("node {node:?} references missing structure {structure:?}");
            }
        }
        value.visit_children(|child| pending.push(child));
        let helper = match value {
            MonoCatNode::CatCurry { func, .. }
            | MonoCatNode::CatUncurry { func }
            | MonoCatNode::CatFix { func }
            | MonoCatNode::CatTailRec { func } => Some(*func),
            MonoCatNode::CatApplyStatic { callee, .. } => Some(*callee),
            _ => None,
        };
        if let Some(helper) = helper {
            let definition = module
                .definitions
                .get(helper)
                .ok_or_else(|| anyhow!("node {node:?} references missing helper {helper:?}"))?;
            pending.push(definition.root);
        }
    }

    for (definition, data) in module.definitions.iter() {
        match data.kind {
            DefinitionKind::GlobalInitializer => {
                if initializer_entry_parts(module, definition).is_none() {
                    bail!(
                        "initializer {definition:?} lacks a consistent Unit-to-result semantic entry"
                    );
                }
            }
            DefinitionKind::Function | DefinitionKind::Closure => {
                let callable = module
                    .callable_signatures
                    .by_definition
                    .get(definition)
                    .and_then(|entry| *entry)
                    .ok_or_else(|| {
                        anyhow!("callable definition {definition:?} lacks a protocol")
                    })?;
                if module.callable_signatures.entries.get(callable).is_none() {
                    bail!(
                        "callable definition {definition:?} references missing protocol {callable:?}"
                    );
                }
            }
        }
    }
    iterate_authority::validate_published(module)?;
    Ok(())
}

/// A term's depth follows the source, so clone, equality, hashing, `Debug`
/// and drop all walk it with heap stacks; each keeps the derived behavior.
enum SemanticType {
    Variable(usize),
    Unit,
    I64,
    Bool,
    /// Captured semantic values stored behind one physical EnvironmentRef.
    Environment(SemanticBox),
    /// A callable protocol, independent of implementation and capture layout.
    Callable {
        domain: SemanticBox,
        codomain: SemanticBox,
    },
    Product(SemanticList),
    Sum(SemanticList),
}

/// One owned subterm; dropping it releases the whole subterm iteratively.
struct SemanticBox(Box<SemanticType>);

/// The owned subterms of a product or sum, released iteratively.
struct SemanticList(Vec<SemanticType>);

impl SemanticType {
    fn has_subterms(&self) -> bool {
        match self {
            SemanticType::Environment(_) | SemanticType::Callable { .. } => true,
            SemanticType::Product(fields) | SemanticType::Sum(fields) => !fields.is_empty(),
            SemanticType::Variable(_)
            | SemanticType::Unit
            | SemanticType::I64
            | SemanticType::Bool => false,
        }
    }
}

/// Drops terms with the heap stack `pending`: each composite's subterms move
/// onto it first, so only a hollow shell is dropped in place.
fn release(mut pending: Vec<SemanticType>) {
    while let Some(term) = pending.pop() {
        match term {
            SemanticType::Environment(mut captures) => pending.push(captures.take()),
            SemanticType::Callable {
                mut domain,
                mut codomain,
            } => {
                pending.push(domain.take());
                pending.push(codomain.take());
            }
            SemanticType::Product(mut fields) | SemanticType::Sum(mut fields) => {
                pending.append(&mut fields.0)
            }
            SemanticType::Variable(_)
            | SemanticType::Unit
            | SemanticType::I64
            | SemanticType::Bool => {}
        }
    }
}

impl SemanticBox {
    fn new(term: SemanticType) -> Self {
        Self(Box::new(term))
    }

    fn take(&mut self) -> SemanticType {
        std::mem::replace(&mut *self.0, SemanticType::Unit)
    }

    fn into_inner(mut self) -> SemanticType {
        self.take()
    }
}

impl std::ops::Deref for SemanticBox {
    type Target = SemanticType;

    fn deref(&self) -> &SemanticType {
        &self.0
    }
}

impl Clone for SemanticBox {
    fn clone(&self) -> Self {
        Self::new(SemanticType::clone(&self.0))
    }
}

impl From<SemanticType> for SemanticBox {
    fn from(term: SemanticType) -> Self {
        Self::new(term)
    }
}

impl Drop for SemanticBox {
    fn drop(&mut self) {
        if self.0.has_subterms() {
            release(vec![self.take()]);
        }
    }
}

impl std::ops::Deref for SemanticList {
    type Target = Vec<SemanticType>;

    fn deref(&self) -> &Vec<SemanticType> {
        &self.0
    }
}

impl std::ops::DerefMut for SemanticList {
    fn deref_mut(&mut self) -> &mut Vec<SemanticType> {
        &mut self.0
    }
}

impl Clone for SemanticList {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl From<Vec<SemanticType>> for SemanticList {
    fn from(terms: Vec<SemanticType>) -> Self {
        Self(terms)
    }
}

impl FromIterator<SemanticType> for SemanticList {
    fn from_iter<I: IntoIterator<Item = SemanticType>>(terms: I) -> Self {
        Self(terms.into_iter().collect())
    }
}

impl IntoIterator for SemanticList {
    type Item = SemanticType;
    type IntoIter = std::vec::IntoIter<SemanticType>;

    fn into_iter(mut self) -> Self::IntoIter {
        std::mem::take(&mut self.0).into_iter()
    }
}

impl<'a> IntoIterator for &'a SemanticList {
    type Item = &'a SemanticType;
    type IntoIter = std::slice::Iter<'a, SemanticType>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl Drop for SemanticList {
    fn drop(&mut self) {
        if self.0.iter().any(SemanticType::has_subterms) {
            release(std::mem::take(&mut self.0));
        }
    }
}

impl Clone for SemanticType {
    fn clone(&self) -> Self {
        enum Step<'a> {
            Enter(&'a SemanticType),
            Environment,
            Callable,
            Product(usize),
            Sum(usize),
        }
        let mut steps = vec![Step::Enter(self)];
        let mut done = Vec::new();
        while let Some(step) = steps.pop() {
            match step {
                Step::Enter(SemanticType::Variable(variable)) => {
                    done.push(SemanticType::Variable(*variable))
                }
                Step::Enter(SemanticType::Unit) => done.push(SemanticType::Unit),
                Step::Enter(SemanticType::I64) => done.push(SemanticType::I64),
                Step::Enter(SemanticType::Bool) => done.push(SemanticType::Bool),
                Step::Enter(SemanticType::Environment(captures)) => {
                    steps.push(Step::Environment);
                    steps.push(Step::Enter(&**captures));
                }
                Step::Enter(SemanticType::Callable { domain, codomain }) => {
                    steps.push(Step::Callable);
                    steps.push(Step::Enter(&**codomain));
                    steps.push(Step::Enter(&**domain));
                }
                Step::Enter(SemanticType::Product(fields)) => {
                    steps.push(Step::Product(fields.len()));
                    steps.extend(fields.iter().rev().map(Step::Enter));
                }
                Step::Enter(SemanticType::Sum(variants)) => {
                    steps.push(Step::Sum(variants.len()));
                    steps.extend(variants.iter().rev().map(Step::Enter));
                }
                Step::Environment => {
                    let captures = done.pop().expect("cloned captures");
                    done.push(SemanticType::Environment(SemanticBox::new(captures)));
                }
                Step::Callable => {
                    let codomain = done.pop().expect("cloned codomain");
                    let domain = done.pop().expect("cloned domain");
                    done.push(SemanticType::Callable {
                        domain: SemanticBox::new(domain),
                        codomain: SemanticBox::new(codomain),
                    });
                }
                Step::Product(count) => {
                    let fields = done.split_off(done.len() - count);
                    done.push(SemanticType::Product(fields.into()));
                }
                Step::Sum(count) => {
                    let variants = done.split_off(done.len() - count);
                    done.push(SemanticType::Sum(variants.into()));
                }
            }
        }
        done.pop().expect("cloned term")
    }
}

impl PartialEq for SemanticType {
    fn eq(&self, other: &Self) -> bool {
        let mut pending = vec![(self, other)];
        while let Some(pair) = pending.pop() {
            match pair {
                (SemanticType::Variable(left), SemanticType::Variable(right)) => {
                    if left != right {
                        return false;
                    }
                }
                (SemanticType::Unit, SemanticType::Unit)
                | (SemanticType::I64, SemanticType::I64)
                | (SemanticType::Bool, SemanticType::Bool) => {}
                (SemanticType::Environment(left), SemanticType::Environment(right)) => {
                    pending.push((&**left, &**right));
                }
                (
                    SemanticType::Callable {
                        domain: left_domain,
                        codomain: left_codomain,
                    },
                    SemanticType::Callable {
                        domain: right_domain,
                        codomain: right_codomain,
                    },
                ) => {
                    pending.push((&**left_codomain, &**right_codomain));
                    pending.push((&**left_domain, &**right_domain));
                }
                (SemanticType::Product(left), SemanticType::Product(right))
                | (SemanticType::Sum(left), SemanticType::Sum(right)) => {
                    if left.len() != right.len() {
                        return false;
                    }
                    pending.extend(left.iter().zip(right.iter()).rev());
                }
                _ => return false,
            }
        }
        true
    }
}

impl Eq for SemanticType {}

impl std::hash::Hash for SemanticType {
    /// The derived write sequence in pre-order: each discriminant, then a
    /// variable's index or a list's length prefix before its terms.
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let mut pending = vec![self];
        while let Some(term) = pending.pop() {
            std::mem::discriminant(term).hash(state);
            match term {
                SemanticType::Variable(variable) => variable.hash(state),
                SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => {}
                SemanticType::Environment(captures) => pending.push(captures),
                SemanticType::Callable { domain, codomain } => {
                    pending.push(codomain);
                    pending.push(domain);
                }
                SemanticType::Product(fields) | SemanticType::Sum(fields) => {
                    // A slice of units writes only the slice's length prefix.
                    vec![(); fields.len()].as_slice().hash(state);
                    pending.extend(fields.iter().rev());
                }
            }
        }
    }
}

impl std::fmt::Debug for SemanticType {
    /// The derived text in plain and alternate (`#`) modes. A variable's
    /// index goes through the caller's formatter, so its flags still apply.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        enum Piece<'a> {
            Term(&'a SemanticType, usize),
            List(&'a [SemanticType], usize),
            Index(usize),
            Text(&'static str),
            Indent(usize),
        }
        fn field<'a>(
            f: &mut std::fmt::Formatter<'_>,
            pending: &mut Vec<Piece<'a>>,
            name: &'static str,
            inner: Piece<'a>,
            depth: usize,
        ) -> std::fmt::Result {
            f.write_str(name)?;
            if f.alternate() {
                f.write_str("(\n")?;
                pending.extend([
                    Piece::Text(")"),
                    Piece::Indent(depth),
                    Piece::Text(",\n"),
                    inner,
                    Piece::Indent(depth + 1),
                ]);
            } else {
                f.write_str("(")?;
                pending.extend([Piece::Text(")"), inner]);
            }
            Ok(())
        }
        const SPACES: &str = "                                                                ";
        let pretty = f.alternate();
        let mut pending = vec![Piece::Term(self, 0)];
        while let Some(piece) = pending.pop() {
            match piece {
                Piece::Text(text) => f.write_str(text)?,
                Piece::Index(index) => std::fmt::Debug::fmt(&index, f)?,
                Piece::Indent(depth) => {
                    let mut width = depth * 4;
                    while width > 0 {
                        let chunk = width.min(SPACES.len());
                        f.write_str(&SPACES[..chunk])?;
                        width -= chunk;
                    }
                }
                Piece::Term(SemanticType::Variable(variable), depth) => {
                    field(f, &mut pending, "Variable", Piece::Index(*variable), depth)?
                }
                Piece::Term(SemanticType::Unit, _) => f.write_str("Unit")?,
                Piece::Term(SemanticType::I64, _) => f.write_str("I64")?,
                Piece::Term(SemanticType::Bool, _) => f.write_str("Bool")?,
                Piece::Term(SemanticType::Environment(captures), depth) => field(
                    f,
                    &mut pending,
                    "Environment",
                    Piece::Term(captures, depth + 1),
                    depth,
                )?,
                Piece::Term(SemanticType::Callable { domain, codomain }, depth) => {
                    if pretty {
                        f.write_str("Callable {\n")?;
                        pending.extend([
                            Piece::Text("}"),
                            Piece::Indent(depth),
                            Piece::Text(",\n"),
                            Piece::Term(codomain, depth + 1),
                            Piece::Text("codomain: "),
                            Piece::Indent(depth + 1),
                            Piece::Text(",\n"),
                            Piece::Term(domain, depth + 1),
                            Piece::Text("domain: "),
                            Piece::Indent(depth + 1),
                        ]);
                    } else {
                        f.write_str("Callable { domain: ")?;
                        pending.extend([
                            Piece::Text(" }"),
                            Piece::Term(codomain, depth),
                            Piece::Text(", codomain: "),
                            Piece::Term(domain, depth),
                        ]);
                    }
                }
                Piece::Term(SemanticType::Product(fields), depth) => field(
                    f,
                    &mut pending,
                    "Product",
                    Piece::List(fields, depth + 1),
                    depth,
                )?,
                Piece::Term(SemanticType::Sum(variants), depth) => field(
                    f,
                    &mut pending,
                    "Sum",
                    Piece::List(variants, depth + 1),
                    depth,
                )?,
                Piece::List([], _) => f.write_str("[]")?,
                Piece::List(terms, depth) if pretty => {
                    f.write_str("[\n")?;
                    pending.extend([Piece::Text("]"), Piece::Indent(depth)]);
                    for term in terms.iter().rev() {
                        pending.extend([
                            Piece::Text(",\n"),
                            Piece::Term(term, depth + 1),
                            Piece::Indent(depth + 1),
                        ]);
                    }
                }
                Piece::List(terms, depth) => {
                    f.write_str("[")?;
                    pending.push(Piece::Text("]"));
                    for (index, term) in terms.iter().enumerate().rev() {
                        pending.push(Piece::Term(term, depth));
                        if index > 0 {
                            pending.push(Piece::Text(", "));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct DefinitionTypes {
    input: SemanticType,
    output: SemanticType,
}

#[derive(Default)]
struct TypeSolver {
    bindings: Vec<Option<SemanticType>>,
}

impl TypeSolver {
    fn fresh(&mut self) -> SemanticType {
        let variable = self.bindings.len();
        self.bindings.push(None);
        SemanticType::Variable(variable)
    }

    /// Resolves every bound variable, compressing each binding to its
    /// resolution. An explicit post-order work stack visits subterms in the
    /// recursive order (fields left to right, domain before codomain), so
    /// the same bindings are compressed in the same order.
    fn resolve(&mut self, ty: SemanticType) -> SemanticType {
        enum Step {
            Enter(SemanticType),
            Compress(usize),
            Product(usize),
            Sum(usize),
            Environment,
            Callable,
        }
        let mut steps = vec![Step::Enter(ty)];
        let mut done = Vec::new();
        while let Some(step) = steps.pop() {
            match step {
                Step::Enter(SemanticType::Variable(variable)) => {
                    match self.bindings[variable].clone() {
                        Some(binding) => {
                            steps.push(Step::Compress(variable));
                            steps.push(Step::Enter(binding));
                        }
                        None => done.push(SemanticType::Variable(variable)),
                    }
                }
                Step::Enter(SemanticType::Product(fields)) => {
                    steps.push(Step::Product(fields.len()));
                    steps.extend(fields.into_iter().rev().map(Step::Enter));
                }
                Step::Enter(SemanticType::Sum(variants)) => {
                    steps.push(Step::Sum(variants.len()));
                    steps.extend(variants.into_iter().rev().map(Step::Enter));
                }
                Step::Enter(SemanticType::Environment(captures)) => {
                    steps.push(Step::Environment);
                    steps.push(Step::Enter(captures.into_inner()));
                }
                Step::Enter(SemanticType::Callable { domain, codomain }) => {
                    steps.push(Step::Callable);
                    steps.push(Step::Enter(codomain.into_inner()));
                    steps.push(Step::Enter(domain.into_inner()));
                }
                Step::Enter(concrete) => done.push(concrete),
                Step::Compress(variable) => {
                    let resolved = done.last().expect("resolved binding").clone();
                    self.bindings[variable] = Some(resolved);
                }
                Step::Product(count) => {
                    let fields = done.split_off(done.len() - count);
                    done.push(SemanticType::Product(fields.into()));
                }
                Step::Sum(count) => {
                    let variants = done.split_off(done.len() - count);
                    done.push(SemanticType::Sum(variants.into()));
                }
                Step::Environment => {
                    let captures = done.pop().expect("resolved captures");
                    done.push(SemanticType::Environment(SemanticBox::new(captures)));
                }
                Step::Callable => {
                    let codomain = done.pop().expect("resolved codomain");
                    let domain = done.pop().expect("resolved domain");
                    done.push(SemanticType::Callable {
                        domain: SemanticBox::new(domain),
                        codomain: SemanticBox::new(codomain),
                    });
                }
            }
        }
        done.pop().expect("resolved term")
    }

    /// Unifies depth first, left to right, resolving each pair just before
    /// it is compared, exactly as the recursive form did: a pending pair is
    /// only reached after every pair before it, with all their bindings.
    fn unify(&mut self, left: SemanticType, right: SemanticType) -> Result<()> {
        let mut pending = vec![(left, right)];
        while let Some((left, right)) = pending.pop() {
            let left = self.resolve(left);
            let right = self.resolve(right);
            match (left, right) {
                (SemanticType::Variable(variable), ty) | (ty, SemanticType::Variable(variable)) => {
                    self.bind(variable, ty)?
                }
                (SemanticType::Unit, SemanticType::Unit)
                | (SemanticType::I64, SemanticType::I64)
                | (SemanticType::Bool, SemanticType::Bool) => {}
                (SemanticType::Environment(left), SemanticType::Environment(right)) => {
                    pending.push((left.into_inner(), right.into_inner()));
                }
                (
                    SemanticType::Callable {
                        domain: left_domain,
                        codomain: left_codomain,
                    },
                    SemanticType::Callable {
                        domain: right_domain,
                        codomain: right_codomain,
                    },
                ) => {
                    pending.push((left_codomain.into_inner(), right_codomain.into_inner()));
                    pending.push((left_domain.into_inner(), right_domain.into_inner()));
                }
                (SemanticType::Product(left), SemanticType::Product(right))
                | (SemanticType::Sum(left), SemanticType::Sum(right)) => {
                    if left.len() != right.len() {
                        bail!(
                            "semantic shape mismatch: {} components versus {}",
                            left.len(),
                            right.len()
                        );
                    }
                    pending.extend(left.into_iter().zip(right).rev());
                }
                (left, right) => bail!("incompatible semantic types: {left:?} and {right:?}"),
            }
        }
        Ok(())
    }

    fn bind(&mut self, variable: usize, ty: SemanticType) -> Result<()> {
        if ty == SemanticType::Variable(variable) {
            return Ok(());
        }
        if self.occurs(variable, ty.clone()) {
            bail!("recursive semantic type involving variable {variable}");
        }
        self.bindings[variable] = Some(ty);
        Ok(())
    }

    /// The recursive form resolved each subterm again before inspecting it.
    /// A resolved term holds only unbound variables, and occurs binds none,
    /// so those inner resolutions returned their input and wrote nothing:
    /// one resolution, then a plain walk, gives the same answer and state.
    fn occurs(&mut self, variable: usize, ty: SemanticType) -> bool {
        let resolved = self.resolve(ty);
        let mut pending = vec![&resolved];
        while let Some(ty) = pending.pop() {
            match ty {
                SemanticType::Variable(other) => {
                    if variable == *other {
                        return true;
                    }
                }
                SemanticType::Product(fields) | SemanticType::Sum(fields) => {
                    pending.extend(fields.iter().rev());
                }
                SemanticType::Environment(captures) => pending.push(captures),
                SemanticType::Callable { domain, codomain } => {
                    pending.push(codomain);
                    pending.push(domain);
                }
                SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => {}
            }
        }
        false
    }

    fn concrete(&mut self, ty: SemanticType, context: &str) -> Result<SemanticType> {
        let resolved = self.resolve(ty);
        if contains_variable(&resolved) {
            bail!("cannot derive an exact semantic type for {context}: {resolved:?}");
        }
        Ok(resolved)
    }
}

fn contains_variable(ty: &SemanticType) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            SemanticType::Variable(_) => return true,
            SemanticType::Product(fields) | SemanticType::Sum(fields) => {
                pending.extend(fields.iter().rev());
            }
            SemanticType::Environment(captures) => pending.push(captures),
            SemanticType::Callable { domain, codomain } => {
                pending.push(codomain);
                pending.push(domain);
            }
            SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => {}
        }
    }
    false
}

/// Derive concrete semantic signatures from categorical constraints.
///
/// The bootstrap language has no surface type annotations, so this pass only
/// accepts definitions whose types are established by their actual semantics.
/// It never defaults an unconstrained value to an integer or infers application
/// count from a flattened ABI layout.
pub fn derive(program: EvidenceErasedMonoCatProgram) -> Result<SemanticallyTypedMonoCatProgram> {
    let (mut module, mut structures) = program.open_for_semantic_pass(SemanticPassAccess::new());
    let (signatures, node_types) = {
        let mut derivation = Derivation::new(&module, &structures)?;
        derivation.derive_all()?
    };

    let (
        callable_signatures,
        node_semantic_signatures,
        projection_bodies,
        iterate_semantic_authorities,
    ) = build_callable_signatures(&module, &signatures, &node_types)?;
    module.callable_signatures = callable_signatures;
    module.node_semantic_signatures = node_semantic_signatures;
    // SPIKE: per-node usage verdicts from the full semantic types, closure
    // environments included, before callable materialization changes layout.
    let mut usage_spike_unrestricted_nodes = SecondaryMap::new();
    for (node, types) in &node_types {
        usage_spike_unrestricted_nodes[*node] = Some(
            usage_spike_unrestricted(&types.input)
                .and_then(|()| usage_spike_unrestricted(&types.output)),
        );
    }
    module.usage_spike_unrestricted_nodes = usage_spike_unrestricted_nodes;
    module.projection_bodies = projection_bodies;
    module.iterate_semantic_authorities = iterate_semantic_authorities;
    if !module.callable_signatures.entries.is_empty()
        && !structures
            .nodes
            .values()
            .any(|structure| matches!(structure, ConcreteStructure::Closure))
    {
        structures.nodes.push(ConcreteStructure::Closure);
    }
    for (definition, input, output) in signatures {
        let source = materialize_structure(&mut structures, input);
        let target = materialize_structure(&mut structures, output);
        module.definitions[definition].signature =
            Some(ConcreteMorphismSignature { source, target });
    }
    for (node, types) in node_types {
        let source = materialize_structure(&mut structures, types.input);
        let target = materialize_structure(&mut structures, types.output);
        module.node_signatures[node] = Some(ConcreteMorphismSignature { source, target });
    }
    validate_derived_postconditions(&module, &structures)?;
    crate::compiler::source_entry_transport::reconstruct_local(&module)?;
    Ok(SemanticallyTypedMonoCatProgram::publish_derived(
        module,
        structures,
        SemanticDerivationCertificate::new(),
    ))
}

/// Validates a deliberately hand-authored semantic fixture without deriving or
/// fabricating any missing signature information.
///
/// Production source compilation uses [`derive`]. This boundary exists for
/// representation and lowering fixtures whose purpose is to exercise a later
/// malformed physical contract. It checks the exact tables consumed by those
/// downstream passes and remains a consuming typestate transition.
#[cfg(test)]
pub(crate) fn validate_existing(
    program: EvidenceErasedMonoCatProgram,
) -> Result<SemanticallyTypedMonoCatProgram, ExistingSemanticSignatureError> {
    use crate::pcg::callable_signature::CallableSignatureState;

    let (module, structures) = program.open_for_semantic_pass(SemanticPassAccess::new());

    if iterate_authority::has_supplied_authority(&module.iterate_semantic_authorities) {
        return Err(ExistingSemanticSignatureError::SuppliedIterateSemanticAuthority);
    }

    if module
        .callable_signatures
        .effects
        .get(module.callable_signatures.pure_effects)
        .is_none()
    {
        return Err(ExistingSemanticSignatureError::MissingPureEffect(
            module.callable_signatures.pure_effects,
        ));
    }

    for (definition, data) in module.definitions.iter() {
        let signature = data.signature.as_ref().ok_or(
            ExistingSemanticSignatureError::MissingDefinitionSignature(definition),
        )?;
        for structure in [signature.source, signature.target] {
            if structures.nodes.get(structure).is_none() {
                return Err(ExistingSemanticSignatureError::MissingStructure(structure));
            }
        }
        if module.graph.nodes.get(data.root).is_none() {
            return Err(ExistingSemanticSignatureError::MissingDefinitionRoot {
                definition,
                root: data.root,
            });
        }
        let root_signature = module
            .node_signatures
            .get(data.root)
            .and_then(Option::as_ref)
            .ok_or(ExistingSemanticSignatureError::MissingNodeConcreteSignature(data.root))?;
        if root_signature != signature {
            return Err(
                ExistingSemanticSignatureError::DefinitionRootSignatureMismatch {
                    definition,
                    root: data.root,
                },
            );
        }
    }

    for (definition, signature) in module.callable_signatures.by_definition.iter() {
        if let Some(signature) = signature {
            if module.definitions.get(definition).is_none() {
                return Err(ExistingSemanticSignatureError::StaleCallableDefinition(
                    definition,
                ));
            }
            if module.callable_signatures.entries.get(*signature).is_none() {
                return Err(ExistingSemanticSignatureError::MissingCallableSignature {
                    definition,
                    signature: *signature,
                });
            }
        }
    }
    for (definition, object) in module.callable_signatures.outputs_by_definition.iter() {
        if let Some(object) = object {
            if module.definitions.get(definition).is_none() {
                return Err(
                    ExistingSemanticSignatureError::StaleCallableOutputDefinition(definition),
                );
            }
            if module.callable_signatures.objects.get(*object).is_none() {
                return Err(ExistingSemanticSignatureError::MissingDefinitionOutput {
                    definition,
                    object: *object,
                });
            }
        }
    }
    for (signature, state) in module.callable_signatures.entries.iter() {
        let semantic = match state {
            CallableSignatureState::Reserved { .. } => {
                return Err(ExistingSemanticSignatureError::ReservedCallableSignature(
                    signature,
                ));
            }
            CallableSignatureState::Declared { semantic }
            | CallableSignatureState::Resolved { semantic, .. } => semantic,
        };
        if module
            .callable_signatures
            .objects
            .get(semantic.domain)
            .is_none()
            || module
                .callable_signatures
                .objects
                .get(semantic.codomain)
                .is_none()
        {
            return Err(ExistingSemanticSignatureError::MissingCallableObject { signature });
        }
        if module
            .callable_signatures
            .effects
            .get(semantic.effects)
            .is_none()
        {
            return Err(ExistingSemanticSignatureError::MissingCallableEffect { signature });
        }
    }
    for (object, value) in module.callable_signatures.objects.iter() {
        let children: &[crate::pcg::ids::SemanticObjectId] = match value {
            SemanticObject::Product(children) | SemanticObject::Sum(children) => children,
            SemanticObject::Unit
            | SemanticObject::I64
            | SemanticObject::Bool
            | SemanticObject::Callable(_) => &[],
        };
        for child in children {
            if module.callable_signatures.objects.get(*child).is_none() {
                return Err(ExistingSemanticSignatureError::MissingSemanticObjectChild {
                    object,
                    child: *child,
                });
            }
        }
        if let SemanticObject::Callable(signature) = value {
            if module.callable_signatures.entries.get(*signature).is_none() {
                return Err(ExistingSemanticSignatureError::MissingCallableObject {
                    signature: *signature,
                });
            }
        }
    }

    for (definition, data) in module.definitions.iter() {
        let Some(output) = module
            .callable_signatures
            .outputs_by_definition
            .get(definition)
            .and_then(|value| *value)
        else {
            continue;
        };
        let Some(callable) = module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|value| *value)
        else {
            continue;
        };
        let semantic = callable_semantic(&module.callable_signatures, definition, callable)?;
        if semantic.codomain != output {
            return Err(ExistingSemanticSignatureError::CallableOutputMismatch {
                definition,
                output,
                codomain: semantic.codomain,
            });
        }
        let concrete = data.signature.as_ref().expect("checked above");
        if !structure_matches_semantic_object(
            &structures,
            &module.callable_signatures,
            concrete.target,
            output,
            &mut HashSet::new(),
        )? {
            return Err(
                ExistingSemanticSignatureError::DefinitionConcreteSemanticMismatch {
                    definition,
                    position: "output",
                },
            );
        }
        if matches!(data.kind, DefinitionKind::Function)
            && !structure_matches_semantic_object(
                &structures,
                &module.callable_signatures,
                concrete.source,
                semantic.domain,
                &mut HashSet::new(),
            )?
        {
            return Err(
                ExistingSemanticSignatureError::DefinitionConcreteSemanticMismatch {
                    definition,
                    position: "input",
                },
            );
        }
    }

    let mut reachable = HashSet::new();
    let mut pending = module
        .definitions
        .values()
        .map(|definition| definition.root)
        .collect::<Vec<_>>();
    while let Some(node) = pending.pop() {
        if !reachable.insert(node) {
            continue;
        }
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or(ExistingSemanticSignatureError::MissingGraphNode(node))?;
        let mut children = Vec::new();
        value.visit_children(|child| children.push(child));
        for child in children {
            if module.graph.nodes.get(child).is_none() {
                return Err(ExistingSemanticSignatureError::MissingNodeChild { node, child });
            }
            pending.push(child);
        }
        let helper = match value {
            MonoCatNode::CatCurry { func, .. }
            | MonoCatNode::CatUncurry { func }
            | MonoCatNode::CatFix { func }
            | MonoCatNode::CatTailRec { func } => Some(*func),
            MonoCatNode::CatApplyStatic { callee, .. } => Some(*callee),
            _ => None,
        };
        if let Some(definition) = helper {
            if module.definitions.get(definition).is_none() {
                return Err(ExistingSemanticSignatureError::MissingHelperDefinition {
                    node,
                    definition,
                });
            }
            let helper_callable = module
                .callable_signatures
                .by_definition
                .get(definition)
                .and_then(|value| *value);
            if !matches!(value, MonoCatNode::CatApplyStatic { .. }) && helper_callable.is_none() {
                return Err(
                    ExistingSemanticSignatureError::MissingHelperCallableMapping {
                        node,
                        definition,
                    },
                );
            }
            if let Some(helper_callable) = helper_callable
                && let Some(node_semantic) = module
                    .node_semantic_signatures
                    .get(node)
                    .and_then(Option::as_ref)
            {
                let protocol_object = match value {
                    MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. } => {
                        Some(node_semantic.target)
                    }
                    MonoCatNode::CatUncurry { .. } => Some(node_semantic.source),
                    MonoCatNode::CatTailRec { .. } | MonoCatNode::CatApplyStatic { .. } => None,
                    _ => None,
                };
                if let Some(protocol_object) = protocol_object
                    && !matches!(
                        module.callable_signatures.objects.get(protocol_object),
                        Some(SemanticObject::Callable(signature)) if *signature == helper_callable
                    )
                {
                    return Err(
                        ExistingSemanticSignatureError::HelperCallableProtocolMismatch {
                            node,
                            definition,
                        },
                    );
                }
            }
            pending.push(module.definitions[definition].root);
        }
    }

    for node in reachable {
        let value = &module.graph.nodes[node];
        let concrete = module.node_signatures.get(node).and_then(Option::as_ref);
        let semantic = module
            .node_semantic_signatures
            .get(node)
            .and_then(Option::as_ref);
        let disposition = node_signature_disposition(value);
        match disposition {
            NodeSignatureDisposition::ConcreteOnly if concrete.is_none() => {
                return Err(ExistingSemanticSignatureError::MissingNodeConcreteSignature(node));
            }
            NodeSignatureDisposition::SemanticOnly if semantic.is_none() => {
                return Err(ExistingSemanticSignatureError::MissingNodeSemanticSignature(node));
            }
            NodeSignatureDisposition::ConcreteAndSemantic if concrete.is_none() => {
                return Err(ExistingSemanticSignatureError::MissingNodeConcreteSignature(node));
            }
            NodeSignatureDisposition::ConcreteAndSemantic if semantic.is_none() => {
                return Err(ExistingSemanticSignatureError::MissingNodeSemanticSignature(node));
            }
            NodeSignatureDisposition::ConcreteOrSemantic
                if concrete.is_none() && semantic.is_none() =>
            {
                return Err(ExistingSemanticSignatureError::MissingSumNodeSignature(
                    node,
                ));
            }
            NodeSignatureDisposition::ForbiddenInSemanticallyTypedFixture => {
                return Err(ExistingSemanticSignatureError::ForbiddenTypedFixtureNode {
                    node,
                    kind: "CatEvidenceOperation",
                });
            }
            NodeSignatureDisposition::ConcreteOnly
            | NodeSignatureDisposition::SemanticOnly
            | NodeSignatureDisposition::ConcreteAndSemantic
            | NodeSignatureDisposition::ConcreteOrSemantic
            | NodeSignatureDisposition::NoNodeSignatureRequired => {}
        }
        if let Some(signature) = concrete {
            for structure in [signature.source, signature.target] {
                if structures.nodes.get(structure).is_none() {
                    return Err(ExistingSemanticSignatureError::MissingStructure(structure));
                }
            }
        }
        if let Some(signature) = semantic {
            if module
                .callable_signatures
                .objects
                .get(signature.source)
                .is_none()
                || module
                    .callable_signatures
                    .objects
                    .get(signature.target)
                    .is_none()
            {
                return Err(ExistingSemanticSignatureError::MissingNodeSemanticObject { node });
            }
        }
        if matches!(disposition, NodeSignatureDisposition::ConcreteAndSemantic)
            && let (Some(concrete), Some(semantic)) = (concrete, semantic)
        {
            for (position, structure, object) in [
                ("input", concrete.source, semantic.source),
                ("output", concrete.target, semantic.target),
            ] {
                if !structure_matches_semantic_object(
                    &structures,
                    &module.callable_signatures,
                    structure,
                    object,
                    &mut HashSet::new(),
                )? {
                    return Err(
                        ExistingSemanticSignatureError::NodeConcreteSemanticMismatch {
                            node,
                            position,
                        },
                    );
                }
            }
        }
    }

    // Unlike callable output validation above, this cannot skip an initializer
    // merely because it deliberately has no by_definition invocation entry.
    for (definition, data) in module.definitions.iter() {
        match data.kind {
            DefinitionKind::Function | DefinitionKind::Closure => continue,
            DefinitionKind::GlobalInitializer => {}
        }
        let (_, input, output, _) = initializer_entry_parts(&module, definition).ok_or(
            ExistingSemanticSignatureError::InvalidInitializerEntry(definition),
        )?;
        let concrete = data.signature.as_ref().expect("checked above");
        for (position, structure, object) in [
            ("input", concrete.source, input),
            ("output", concrete.target, output),
        ] {
            if !structure_matches_semantic_object(
                &structures,
                &module.callable_signatures,
                structure,
                object,
                &mut HashSet::new(),
            )? {
                return Err(
                    ExistingSemanticSignatureError::DefinitionConcreteSemanticMismatch {
                        definition,
                        position,
                    },
                );
            }
        }
    }

    Ok(SemanticallyTypedMonoCatProgram::publish_validated(
        module,
        structures,
        ExistingSemanticValidationCertificate::new(),
    ))
}

#[cfg(test)]
fn callable_semantic(
    table: &CallableSignatureTable,
    definition: DefId,
    signature: crate::pcg::ids::CallableEntrySignatureId,
) -> Result<&CallableEntrySignature, ExistingSemanticSignatureError> {
    use crate::pcg::callable_signature::CallableSignatureState;
    match table.entries.get(signature) {
        Some(CallableSignatureState::Declared { semantic })
        | Some(CallableSignatureState::Resolved { semantic, .. }) => Ok(semantic),
        Some(CallableSignatureState::Reserved { .. }) => Err(
            ExistingSemanticSignatureError::ReservedCallableSignature(signature),
        ),
        None => Err(ExistingSemanticSignatureError::MissingCallableSignature {
            definition,
            signature: signature.clone(),
        }),
    }
}

#[cfg(test)]
fn structure_matches_semantic_object(
    structures: &StructureGraph,
    table: &CallableSignatureTable,
    structure: StructureId,
    object: crate::pcg::ids::SemanticObjectId,
    seen: &mut HashSet<(StructureId, crate::pcg::ids::SemanticObjectId)>,
) -> Result<bool, ExistingSemanticSignatureError> {
    if !seen.insert((structure, object)) {
        return Ok(true);
    }
    let concrete = structures
        .nodes
        .get(structure)
        .ok_or(ExistingSemanticSignatureError::MissingStructure(structure))?;
    let semantic =
        table
            .objects
            .get(object)
            .ok_or(ExistingSemanticSignatureError::MissingSemanticObject(
                object,
            ))?;
    let matches = match (concrete, semantic) {
        (ConcreteStructure::Unit, SemanticObject::Unit)
        | (ConcreteStructure::Closure, SemanticObject::Callable(_))
        | (ConcreteStructure::Scalar(ScalarStructure::I64), SemanticObject::I64)
        | (ConcreteStructure::Scalar(ScalarStructure::MachineI64), SemanticObject::I64)
        | (ConcreteStructure::Scalar(ScalarStructure::Bool), SemanticObject::Bool) => true,
        (ConcreteStructure::Product { fields }, SemanticObject::Product(objects))
        | (ConcreteStructure::Sum { variants: fields }, SemanticObject::Sum(objects)) => {
            if fields.len() != objects.len() {
                false
            } else {
                let mut compatible = true;
                for (field, child) in fields.iter().zip(objects.iter()) {
                    compatible &=
                        structure_matches_semantic_object(structures, table, *field, *child, seen)?;
                }
                compatible
            }
        }
        _ => false,
    };
    Ok(matches)
}

/// One step of semantic inference on the explicit work stack that replaces
/// the recursion through definitions, nodes and evaluations (CP008-F01).
enum InferStep {
    /// Derive a definition; leaves its output type.
    Definition(DefId),
    /// After a definition's root: unify its output with the root's result.
    DefinitionExit {
        definition: DefId,
        output: SemanticType,
    },
    /// A node's pre-step; leaves the node's result after its exit step.
    Node {
        node: MonoCatId,
        input: SemanticType,
    },
    /// Leave the cycle set and record or unify the node's types.
    NodeExit {
        node: MonoCatId,
        input: SemanticType,
    },
    ComposeOuter {
        outer: MonoCatId,
    },
    Fanout,
    CaseJoin,
    IfCondition,
    IfJoin,
    CurryFinish {
        func: DefId,
    },
    EvaluationFinish {
        closure: MonoCatId,
        arguments: usize,
    },
    ApplyStaticFinish {
        callee: DefId,
    },
    IterateFinish {
        result: SemanticType,
        input: SemanticType,
        capture_count: usize,
    },
    DiscardAsUnit,
}

/// One definition context of a failed inference, over the next context or,
/// innermost, over the original cause (CP008, C469-F02). Each context is its
/// own `source()` link, so `{}`, `{:#}`, `{:?}`, `chain()` and `root_cause()`
/// read exactly as the anyhow context chain this replaces; callers downcast
/// through the chain: `chain().find_map(|cause| cause.downcast_ref::<T>())`.
/// Dropping and formatting walk the links in loops, so a deep definition chain
/// no longer costs one native frame per context.
struct DefinitionContext {
    context: String,
    source: DefinitionContextSource,
}

enum DefinitionContextSource {
    Context(Box<DefinitionContext>),
    Cause(anyhow::Error),
    /// Left behind only while a drop detaches the links.
    Released,
}

impl DefinitionContext {
    /// Wraps `cause` in `contexts`, innermost first, as one anyhow `context`
    /// call per context did. Without a context the cause is returned as is.
    fn wrap(cause: anyhow::Error, contexts: impl IntoIterator<Item = String>) -> anyhow::Error {
        let mut source = DefinitionContextSource::Cause(cause);
        for context in contexts {
            source =
                DefinitionContextSource::Context(Box::new(DefinitionContext { context, source }));
        }
        match source {
            DefinitionContextSource::Context(outermost) => anyhow::Error::new(*outermost),
            DefinitionContextSource::Cause(cause) => cause,
            DefinitionContextSource::Released => {
                unreachable!("only a dropping context releases its source")
            }
        }
    }

    fn cause(&self) -> Option<&anyhow::Error> {
        let mut context = self;
        loop {
            match &context.source {
                DefinitionContextSource::Context(next) => context = &**next,
                DefinitionContextSource::Cause(cause) => return Some(cause),
                DefinitionContextSource::Released => return None,
            }
        }
    }

    /// The replaced chain's `{:#?}`: anyhow's `ContextError` printed as a
    /// pretty `Error { context, source }`, nested once per context, then the
    /// cause, all through one indenting writer.
    fn fmt_pretty(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        let mut out = DebugIndent {
            out: formatter,
            depth: 0,
            line_start: false,
        };
        let mut context = self;
        loop {
            out.write_str("Error {\n")?;
            out.depth += 1;
            write!(
                out,
                "context: \"{}\",\nsource: ",
                context.context.escape_debug()
            )?;
            match &context.source {
                DefinitionContextSource::Context(next) => context = &**next,
                DefinitionContextSource::Cause(cause) => {
                    write!(out, "{cause:#?}")?;
                    break;
                }
                DefinitionContextSource::Released => break,
            }
        }
        while out.depth > 0 {
            out.write_str(",\n")?;
            out.depth -= 1;
            out.write_str("}")?;
        }
        Ok(())
    }

    /// One replaced `ContextError`'s `{:?}`: `Error { context, source }`, the
    /// next layer printed as anyhow prints an error.
    fn fmt_flat(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "Error {{ context: \"{}\", source: ",
            self.context.escape_debug()
        )?;
        match &self.source {
            DefinitionContextSource::Context(next) => next.fmt_as_error(formatter)?,
            DefinitionContextSource::Cause(cause) => std::fmt::Debug::fmt(cause, formatter)?,
            DefinitionContextSource::Released => {}
        }
        formatter.write_str(" }")
    }

    /// anyhow 1.0.103's `{:?}` of the replaced error whose outermost layer
    /// was this context: its text, the numbered causes, then the cause's
    /// backtrace when one was captured.
    fn fmt_as_error(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write as _;
        write!(formatter, "{}", self.context)?;
        if let Some(cause) = std::error::Error::source(self) {
            write!(formatter, "\n\nCaused by:")?;
            let multiple = cause.source().is_some();
            let mut next = Some(cause);
            let mut number = 0usize;
            while let Some(error) = next {
                writeln!(formatter)?;
                let mut indented = CauseIndent {
                    out: formatter,
                    number: multiple.then_some(number),
                    started: false,
                };
                write!(indented, "{error}")?;
                next = error.source();
                number += 1;
            }
        }
        if let Some(cause) = self.cause() {
            let backtrace = cause.backtrace();
            if let std::backtrace::BacktraceStatus::Captured = backtrace.status() {
                let mut backtrace = backtrace.to_string();
                write!(formatter, "\n\n")?;
                if backtrace.starts_with("stack backtrace:") {
                    backtrace.replace_range(0..1, "S");
                } else {
                    writeln!(formatter, "Stack backtrace:")?;
                }
                backtrace.truncate(backtrace.trim_end().len());
                write!(formatter, "{backtrace}")?;
            }
        }
        Ok(())
    }
}

impl std::fmt::Display for DefinitionContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&self.context, formatter)
    }
}

impl std::fmt::Debug for DefinitionContext {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if formatter.alternate() {
            self.fmt_pretty(formatter)
        } else {
            self.fmt_flat(formatter)
        }
    }
}

impl std::error::Error for DefinitionContext {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.source {
            DefinitionContextSource::Context(next) => Some(&**next),
            DefinitionContextSource::Cause(cause) => Some(&**cause),
            DefinitionContextSource::Released => None,
        }
    }
}

impl Drop for DefinitionContext {
    /// Detaches each next context before it drops, so it drops one level only.
    fn drop(&mut self) {
        let mut source = std::mem::replace(&mut self.source, DefinitionContextSource::Released);
        while let DefinitionContextSource::Context(mut next) =
            std::mem::replace(&mut source, DefinitionContextSource::Released)
        {
            source = std::mem::replace(&mut next.source, DefinitionContextSource::Released);
        }
    }
}

/// The indentation std's pretty `Debug` adds per nesting level, kept as one
/// depth instead of one nested adapter per level.
struct DebugIndent<'a, 'b> {
    out: &'a mut std::fmt::Formatter<'b>,
    depth: usize,
    line_start: bool,
}

impl std::fmt::Write for DebugIndent<'_, '_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        for line in text.split_inclusive('\n') {
            if self.line_start {
                for _ in 0..self.depth {
                    self.out.write_str("    ")?;
                }
            }
            self.line_start = line.ends_with('\n');
            self.out.write_str(line)?;
        }
        Ok(())
    }
}

/// anyhow's indentation of one cause in `{:?}`'s numbered "Caused by" list.
struct CauseIndent<'a, 'b> {
    out: &'a mut std::fmt::Formatter<'b>,
    number: Option<usize>,
    started: bool,
}

impl std::fmt::Write for CauseIndent<'_, '_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        for (index, line) in text.split('\n').enumerate() {
            if !self.started {
                self.started = true;
                match self.number {
                    Some(number) => write!(self.out, "{number: >5}: ")?,
                    None => self.out.write_str("    ")?,
                }
            } else if index > 0 {
                self.out.write_str("\n")?;
                if self.number.is_some() {
                    self.out.write_str("       ")?;
                } else {
                    self.out.write_str("    ")?;
                }
            }
            self.out.write_str(line)?;
        }
        Ok(())
    }
}

struct Derivation<'a> {
    module: &'a MonoCatModule,
    solver: TypeSolver,
    definitions: SecondaryMap<DefId, Option<DefinitionTypes>>,
    nodes: SecondaryMap<MonoCatId, Option<DefinitionTypes>>,
    visiting_definitions: HashSet<DefId>,
}

impl<'a> Derivation<'a> {
    fn new(module: &'a MonoCatModule, structures: &StructureGraph) -> Result<Self> {
        let mut derivation = Self {
            module,
            solver: TypeSolver::default(),
            definitions: SecondaryMap::new(),
            nodes: SecondaryMap::new(),
            visiting_definitions: HashSet::new(),
        };

        for (definition, data) in module.definitions.iter() {
            let input = match data.kind {
                DefinitionKind::GlobalInitializer => SemanticType::Unit,
                DefinitionKind::Function => {
                    let parameters = (0..data.user_parameter_count)
                        .map(|_| derivation.solver.fresh())
                        .collect::<Vec<_>>();
                    parameter_tuple(parameters)
                }
                DefinitionKind::Closure => {
                    let mut parameters =
                        Vec::with_capacity(usize::from(data.user_parameter_count) + 1);
                    parameters.push(SemanticType::Environment(SemanticBox::new(
                        derivation.solver.fresh(),
                    )));
                    parameters
                        .extend((0..data.user_parameter_count).map(|_| derivation.solver.fresh()));
                    parameter_tuple(parameters)
                }
            };
            let output = derivation.solver.fresh();
            derivation.definitions[definition] = Some(DefinitionTypes { input, output });
        }

        // Hand-authored bootstrap fixtures may supply concrete scalar/product
        // signatures to ground otherwise-polymorphic categorical terms. These
        // are only shape constraints: ConcreteStructure::Closure is an erased
        // physical carrier and must never manufacture callable identity.
        for (definition, data) in module.definitions.iter() {
            let Some(signature) = data.signature.as_ref() else {
                continue;
            };
            let types = derivation.definition_types(definition)?;
            derivation.constrain_from_structure(types.input, signature.source, structures)?;
            derivation.constrain_from_structure(types.output, signature.target, structures)?;
        }

        Ok(derivation)
    }

    /// Applies one signature hint with an explicit heap worklist in place of
    /// one native frame per nested product or sum (CP008, C469-F01). A pair is
    /// resolved and checked when it is popped and its children are pushed in
    /// reverse, so every check and binding happens in the recursive order and
    /// the first error leaves the same partial bindings.
    ///
    /// Each pair also carries the number of one-field products directly above
    /// it. On an acyclic structure graph such a run visits distinct nodes, so
    /// a run longer than the graph has nodes is a cycle of one-field products.
    /// No finite semantic value matches one; the recursion overflowed on it
    /// and a worklist alone would never finish, so it is rejected.
    fn constrain_from_structure(
        &mut self,
        semantic: SemanticType,
        structure: StructureId,
        structures: &StructureGraph,
    ) -> Result<()> {
        let mut pending = vec![(semantic, structure, 0usize)];
        while let Some((semantic, structure, unary_run)) = pending.pop() {
            let Some(concrete) = structures.nodes.get(structure) else {
                // Earlier front-end phases may still carry provisional structure
                // IDs from a graph that has not been materialized yet. Such IDs
                // are not semantic annotations and therefore provide no hint.
                continue;
            };
            match concrete {
                ConcreteStructure::Unit => self.solver.unify(semantic, SemanticType::Unit)?,
                ConcreteStructure::Scalar(ScalarStructure::I64 | ScalarStructure::MachineI64) => {
                    self.solver.unify(semantic, SemanticType::I64)?
                }
                ConcreteStructure::Scalar(ScalarStructure::Bool) => {
                    self.solver.unify(semantic, SemanticType::Bool)?
                }
                ConcreteStructure::Product { fields } => {
                    let semantic_fields = flatten_product(self.solver.resolve(semantic));
                    if semantic_fields.len() != fields.len() {
                        bail!(
                            "signature shape mismatch: semantic value has {} fields but concrete structure has {}",
                            semantic_fields.len(),
                            fields.len()
                        );
                    }
                    let unary_run = if fields.len() == 1 { unary_run + 1 } else { 0 };
                    if unary_run > structures.nodes.len() {
                        bail!(
                            "cyclic signature hint: one-field product {structure:?} lies on a cycle of one-field products"
                        );
                    }
                    pending.extend(
                        semantic_fields
                            .into_iter()
                            .zip(fields.iter().copied())
                            .rev()
                            .map(|(semantic, structure)| (semantic, structure, unary_run)),
                    );
                }
                ConcreteStructure::Sum { variants } => {
                    let semantic = self.solver.resolve(semantic);
                    let SemanticType::Sum(semantic_variants) = semantic else {
                        bail!("signature shape mismatch: expected semantic sum, got {semantic:?}");
                    };
                    if semantic_variants.len() != variants.len() {
                        bail!(
                            "signature shape mismatch: semantic sum has {} variants but concrete structure has {}",
                            semantic_variants.len(),
                            variants.len()
                        );
                    }
                    pending.extend(
                        semantic_variants
                            .into_iter()
                            .zip(variants.iter().copied())
                            .rev()
                            .map(|(semantic, structure)| (semantic, structure, 0)),
                    );
                }
                ConcreteStructure::Closure => {}
                ConcreteStructure::Scalar(other) => {
                    bail!("unsupported scalar signature hint {other:?}")
                }
            }
        }
        Ok(())
    }

    fn derive_all(
        &mut self,
    ) -> Result<(
        Vec<(DefId, SemanticType, SemanticType)>,
        Vec<(MonoCatId, DefinitionTypes)>,
    )> {
        let definitions = self.module.definitions.keys().collect::<Vec<_>>();
        for definition in &definitions {
            self.infer_definition(*definition)?;
        }

        let definitions = definitions
            .into_iter()
            .map(|definition| {
                let types = self.definition_types(definition)?;
                let name = &self.module.definitions[definition].name;
                let input = self
                    .solver
                    .concrete(types.input, &format!("input of '{name}'"))?;
                let output = self
                    .solver
                    .concrete(types.output, &format!("output of '{name}'"))?;
                Ok((definition, input, output))
            })
            .collect::<Result<Vec<_>>>()?;
        let nodes = self
            .nodes
            .iter()
            .filter_map(|(node, types)| types.clone().map(|types| (node, types)))
            .map(|(node, types)| {
                Ok((
                    node,
                    DefinitionTypes {
                        input: self
                            .solver
                            .concrete(types.input, &format!("input of node {node:?}"))?,
                        output: self
                            .solver
                            .concrete(types.output, &format!("output of node {node:?}"))?,
                    },
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok((definitions, nodes))
    }

    fn definition_types(&self, definition: DefId) -> Result<DefinitionTypes> {
        self.definitions
            .get(definition)
            .and_then(Clone::clone)
            .ok_or_else(|| anyhow!("missing semantic variables for definition {definition:?}"))
    }

    /// Derives one definition with an explicit heap work stack in place of
    /// the recursion through `infer_definition`, `infer_node` and
    /// `infer_evaluation`. Each node's pre-step runs when its step is popped
    /// and each continuation after its children, in the recursive order, so
    /// every fresh variable and unification happens in the same sequence.
    fn infer_definition(&mut self, definition: DefId) -> Result<SemanticType> {
        let mut steps = vec![InferStep::Definition(definition)];
        let mut values = Vec::new();
        // One cycle set per definition being derived; the recursive form
        // passed a fresh set to each definition's root.
        let mut cycles = Vec::new();
        while let Some(step) = steps.pop() {
            if let Err(error) = self.infer_step(step, &mut steps, &mut values, &mut cycles) {
                return Err(self.unwind_inference(error, steps));
            }
        }
        Ok(values.pop().expect("definition result"))
    }

    /// Every definition still being derived leaves its visiting set and
    /// wraps the error in its context, innermost first, as the recursive
    /// `?` chain did. A definition's own exit step is already popped, so an
    /// error from its final unification carries only the outer contexts.
    /// The contexts are `DefinitionContext` links, not one anyhow layer
    /// each, so the error is formatted and dropped in loops (C469-F02).
    fn unwind_inference(&mut self, error: anyhow::Error, steps: Vec<InferStep>) -> anyhow::Error {
        let contexts = steps.into_iter().rev().filter_map(|step| match step {
            InferStep::DefinitionExit { definition, .. } => {
                self.visiting_definitions.remove(&definition);
                Some(format!(
                    "while deriving definition '{}'",
                    self.module.definitions[definition].name
                ))
            }
            _ => None,
        });
        DefinitionContext::wrap(error, contexts)
    }

    fn infer_step(
        &mut self,
        step: InferStep,
        steps: &mut Vec<InferStep>,
        values: &mut Vec<SemanticType>,
        cycles: &mut Vec<HashSet<MonoCatId>>,
    ) -> Result<()> {
        match step {
            InferStep::Definition(definition) => {
                let types = self.definition_types(definition)?;
                if !self.visiting_definitions.insert(definition) {
                    values.push(types.output);
                    return Ok(());
                }
                let root = self.module.definitions[definition].root;
                cycles.push(HashSet::new());
                steps.push(InferStep::DefinitionExit {
                    definition,
                    output: types.output,
                });
                steps.push(InferStep::Node {
                    node: root,
                    input: types.input,
                });
            }
            InferStep::DefinitionExit { definition, output } => {
                let result = values.pop().expect("definition root result");
                cycles.pop();
                self.visiting_definitions.remove(&definition);
                self.solver.unify(output.clone(), result)?;
                values.push(output);
            }
            InferStep::Node { node, input } => {
                let stack = cycles.last_mut().expect("definition cycle set");
                self.infer_node(node, input, steps, values, stack)?;
            }
            InferStep::NodeExit { node, input } => {
                let result = values.pop().expect("node result");
                cycles
                    .last_mut()
                    .expect("definition cycle set")
                    .remove(&node);
                if let Some(existing) = self.nodes[node].clone() {
                    self.solver.unify(existing.input, input.clone())?;
                    self.solver.unify(existing.output, result.clone())?;
                } else {
                    self.nodes[node] = Some(DefinitionTypes {
                        input,
                        output: result.clone(),
                    });
                }
                values.push(result);
            }
            InferStep::ComposeOuter { outer } => {
                let intermediate = values.pop().expect("compose inner result");
                steps.push(InferStep::Node {
                    node: outer,
                    input: intermediate,
                });
            }
            InferStep::Fanout => {
                let right = values.pop().expect("fanout right result");
                let left = values.pop().expect("fanout left result");
                values.push(SemanticType::Product(vec![left, right].into()));
            }
            InferStep::CaseJoin => {
                let right_result = values.pop().expect("case right result");
                let left_result = values.pop().expect("case left result");
                self.solver.unify(left_result.clone(), right_result)?;
                values.push(left_result);
            }
            InferStep::IfCondition => {
                let condition = values.pop().expect("condition result");
                self.solver.unify(condition, SemanticType::Bool)?;
            }
            InferStep::IfJoin => {
                let else_result = values.pop().expect("else result");
                let then_result = values.pop().expect("then result");
                self.solver.unify(then_result.clone(), else_result)?;
                values.push(then_result);
            }
            InferStep::CurryFinish { func } => {
                values.pop().expect("closure definition result");
                values.push(self.callable_type(func)?);
            }
            InferStep::EvaluationFinish { closure, arguments } => {
                let argument_types = values.split_off(values.len() - arguments);
                let closure_type = values.pop().expect("evaluated closure result");
                if let Some(callable) = resolve_callable_definition(self.module, closure)?
                    && self.module.definitions[callable].kind == DefinitionKind::Function
                {
                    self.solver
                        .unify(closure_type, self.callable_type(callable)?)?;
                    self.constrain_call(callable, argument_types)?;
                    steps.push(InferStep::Definition(callable));
                    return Ok(());
                }

                let mut current = closure_type;
                for argument in argument_types {
                    let result = self.solver.fresh();
                    self.solver.unify(
                        current,
                        SemanticType::Callable {
                            domain: SemanticBox::new(argument),
                            codomain: SemanticBox::new(result.clone()),
                        },
                    )?;
                    current = result;
                }
                values.push(current);
            }
            InferStep::ApplyStaticFinish { callee } => {
                let argument = values.pop().expect("static application argument");
                let callee_types = self.definition_types(callee)?;
                self.solver.unify(callee_types.input, argument)?;
                steps.push(InferStep::Definition(callee));
            }
            InferStep::IterateFinish {
                result,
                input,
                capture_count,
            } => {
                let step_result = values.pop().expect("iterate step result");
                let flattened_input = flatten_product(input);
                if flattened_input.len() <= capture_count {
                    bail!(
                        "iterate input has {} components but reserves {} captures",
                        flattened_input.len(),
                        capture_count
                    );
                }
                let state = parameter_tuple(flattened_input[capture_count..].to_vec());
                self.solver.unify(
                    step_result,
                    SemanticType::Sum(vec![result.clone(), state].into()),
                )?;
                values.push(result);
            }
            InferStep::DiscardAsUnit => {
                values.pop().expect("dropped value result");
                values.push(SemanticType::Unit);
            }
        }
        Ok(())
    }

    /// One node's pre-step: the cycle check, the node lookup and its arm's
    /// work up to its first child. Children and continuations are pushed in
    /// reverse, so the first child runs first. A leaf pushes its result.
    fn infer_node(
        &mut self,
        node_id: MonoCatId,
        input: SemanticType,
        steps: &mut Vec<InferStep>,
        values: &mut Vec<SemanticType>,
        stack: &mut HashSet<MonoCatId>,
    ) -> Result<()> {
        if !stack.insert(node_id) {
            bail!("cyclic categorical graph at {node_id:?}");
        }
        let node_input = input.clone();
        let node = self
            .module
            .graph
            .get_node(node_id)
            .cloned()
            .ok_or_else(|| anyhow!("missing categorical node {node_id:?}"))?;
        steps.push(InferStep::NodeExit {
            node: node_id,
            input: node_input,
        });

        let result = match node {
            MonoCatNode::CatIdentity => input,
            MonoCatNode::CatCurrentClosure => {
                let exposed = self.expose_environment(input);
                let environment = self.solver.fresh();
                let argument = self.solver.fresh();
                self.solver.unify(
                    exposed,
                    SemanticType::Product(vec![environment, argument.clone()].into()),
                )?;
                SemanticType::Callable {
                    domain: SemanticBox::new(argument),
                    codomain: SemanticBox::new(self.solver.fresh()),
                }
            }
            MonoCatNode::CatCompose { outer, inner } => {
                steps.push(InferStep::ComposeOuter { outer });
                steps.push(InferStep::Node { node: inner, input });
                return Ok(());
            }
            MonoCatNode::CatFanout { left, right } => {
                steps.push(InferStep::Fanout);
                steps.push(InferStep::Node {
                    node: right,
                    input: input.clone(),
                });
                steps.push(InferStep::Node { node: left, input });
                return Ok(());
            }
            MonoCatNode::CatFst => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Product(vec![left.clone(), right].into()),
                )?;
                left
            }
            MonoCatNode::CatSnd => {
                let input = self.expose_environment(input);
                let left = self.solver.fresh();
                let right = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Product(vec![left, right.clone()].into()),
                )?;
                right
            }
            MonoCatNode::CatUnit => SemanticType::Unit,
            MonoCatNode::CatInl => SemanticType::Sum(vec![input, self.solver.fresh()].into()),
            MonoCatNode::CatInr => SemanticType::Sum(vec![self.solver.fresh(), input].into()),
            MonoCatNode::CatCase { left, right } => {
                let left_input = self.solver.fresh();
                let right_input = self.solver.fresh();
                self.solver.unify(
                    input,
                    SemanticType::Sum(vec![left_input.clone(), right_input.clone()].into()),
                )?;
                steps.push(InferStep::CaseJoin);
                steps.push(InferStep::Node {
                    node: right,
                    input: right_input,
                });
                steps.push(InferStep::Node {
                    node: left,
                    input: left_input,
                });
                return Ok(());
            }
            MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                steps.push(InferStep::IfJoin);
                steps.push(InferStep::Node {
                    node: else_branch,
                    input: input.clone(),
                });
                steps.push(InferStep::Node {
                    node: then_branch,
                    input: input.clone(),
                });
                steps.push(InferStep::IfCondition);
                steps.push(InferStep::Node { node: cond, input });
                return Ok(());
            }
            MonoCatNode::CatPrimitive { primitive, arity } => {
                self.infer_primitive(primitive, arity, input)?
            }
            MonoCatNode::CatEvidenceOperation { .. } => anyhow::bail!(
                "static evidence operation reached semantic signature inference before erasure"
            ),
            MonoCatNode::CatConstant(value) => {
                if let Some((definition, kind)) = checked_static_definition(self.module, node_id)? {
                    if kind == DefinitionKind::GlobalInitializer {
                        steps.push(InferStep::Definition(definition));
                        return Ok(());
                    }
                    self.callable_type(definition)?
                } else if value.parse::<i64>().is_ok() {
                    SemanticType::I64
                } else {
                    bail!("unsupported non-numeric constant '{value}'")
                }
            }
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => {
                let capture_type = self.closure_capture_type(func)?;
                self.solver.unify(capture_type, input.clone())?;
                steps.push(InferStep::CurryFinish { func });
                steps.push(InferStep::Definition(func));
                return Ok(());
            }
            MonoCatNode::CatUncurry { .. } => {
                bail!("uncurry lacks a concrete semantic rule in the bootstrap language")
            }
            MonoCatNode::CatEval { closure, arguments } => {
                steps.push(InferStep::EvaluationFinish {
                    closure,
                    arguments: arguments.len(),
                });
                for argument in arguments.iter().rev() {
                    steps.push(InferStep::Node {
                        node: *argument,
                        input: input.clone(),
                    });
                }
                steps.push(InferStep::Node {
                    node: closure,
                    input,
                });
                return Ok(());
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                steps.push(InferStep::ApplyStaticFinish { callee });
                steps.push(InferStep::Node { node: args, input });
                return Ok(());
            }
            MonoCatNode::CatTailRec { func } => {
                steps.push(InferStep::Definition(func));
                return Ok(());
            }
            MonoCatNode::CatIterate {
                step,
                capture_components,
            } => {
                let result = self.solver.fresh();
                steps.push(InferStep::IterateFinish {
                    result,
                    input: input.clone(),
                    capture_count: usize::from(capture_components),
                });
                steps.push(InferStep::Node { node: step, input });
                return Ok(());
            }
            MonoCatNode::CatCaptureAccess { .. } => self.solver.fresh(),
            MonoCatNode::Drop { value, .. } => {
                steps.push(InferStep::DiscardAsUnit);
                steps.push(InferStep::Node { node: value, input });
                return Ok(());
            }
            MonoCatNode::RcInc { value, .. } => {
                steps.push(InferStep::Node { node: value, input });
                return Ok(());
            }
            MonoCatNode::Metadata { target, .. } => {
                steps.push(InferStep::Node {
                    node: target,
                    input,
                });
                return Ok(());
            }
        };
        values.push(result);
        Ok(())
    }

    fn expose_environment(&mut self, input: SemanticType) -> SemanticType {
        match self.solver.resolve(input) {
            SemanticType::Environment(captures) => captures.into_inner(),
            other => other,
        }
    }

    fn closure_capture_type(&self, definition: DefId) -> Result<SemanticType> {
        let input = self.definition_types(definition)?.input;
        let (captures, _) = closure_body_parameters(
            input,
            usize::from(self.module.definitions[definition].user_parameter_count),
        )?;
        Ok(captures.into_inner())
    }

    fn callable_type(&self, definition: DefId) -> Result<SemanticType> {
        let data = &self.module.definitions[definition];
        let types = self.definition_types(definition)?;
        let domain = if data.kind == DefinitionKind::Closure {
            let (_, parameters) =
                closure_body_parameters(types.input, usize::from(data.user_parameter_count))?;
            parameter_tuple(parameters)
        } else {
            types.input
        };
        Ok(SemanticType::Callable {
            domain: SemanticBox::new(domain),
            codomain: SemanticBox::new(types.output),
        })
    }

    fn infer_primitive(
        &mut self,
        primitive: crate::pcg::primitive::PrimitiveId,
        arity: usize,
        input: SemanticType,
    ) -> Result<SemanticType> {
        use crate::pcg::primitive::PrimitiveId;
        let (parameter, result) = match primitive {
            PrimitiveId::I64AddChecked
            | PrimitiveId::I64AddWrapping
            | PrimitiveId::I64AddSaturating
            | PrimitiveId::I64SubChecked
            | PrimitiveId::I64SubWrapping
            | PrimitiveId::I64SubSaturating
            | PrimitiveId::I64MulChecked
            | PrimitiveId::I64MulWrapping
            | PrimitiveId::I64MulSaturating
            | PrimitiveId::I64NegChecked
            | PrimitiveId::I64NegWrapping
            | PrimitiveId::I64NegSaturating
            | PrimitiveId::I64DivChecked
            | PrimitiveId::I64ModChecked
            | PrimitiveId::I64ShiftLeftChecked
            | PrimitiveId::I64ShiftRightChecked => (SemanticType::I64, SemanticType::I64),
            PrimitiveId::I64Eq
            | PrimitiveId::I64Ne
            | PrimitiveId::I64Lt
            | PrimitiveId::I64Le
            | PrimitiveId::I64Gt
            | PrimitiveId::I64Ge => (SemanticType::I64, SemanticType::Bool),
            PrimitiveId::BoolAnd | PrimitiveId::BoolOr | PrimitiveId::BoolNot => {
                (SemanticType::Bool, SemanticType::Bool)
            }
            PrimitiveId::OptionMap | PrimitiveId::VectorMap => {
                bail!("collection map is a traversal-evidence identity, not a scalar primitive")
            }
        };
        let expected = right_associated_tuple(vec![parameter; arity]);
        self.solver.unify(input, expected)?;
        Ok(result)
    }

    fn constrain_call(&mut self, callable: DefId, arguments: Vec<SemanticType>) -> Result<()> {
        let data = &self.module.definitions[callable];
        let expected_count = usize::from(data.user_parameter_count);
        if expected_count != arguments.len() {
            bail!(
                "semantic application of '{}' has {} arguments, expected {}",
                data.name,
                arguments.len(),
                expected_count
            );
        }

        let expected = self.definition_types(callable)?.input;
        let actual_input = match data.kind {
            DefinitionKind::GlobalInitializer => SemanticType::Unit,
            DefinitionKind::Function => parameter_tuple(arguments),
            DefinitionKind::Closure => {
                let (captures, _) = closure_body_parameters(expected.clone(), expected_count)?;
                let environment = SemanticType::Environment(captures);
                parameter_tuple(std::iter::once(environment).chain(arguments).collect())
            }
        };
        self.solver.unify(expected, actual_input)
    }
}

/// Packs parameters left-associated, `((p0, p1), p2)`: one fold step per
/// parameter instead of one native frame.
fn parameter_tuple(parameters: Vec<SemanticType>) -> SemanticType {
    let mut parameters = parameters.into_iter();
    let Some(mut tuple) = parameters.next() else {
        return SemanticType::Unit;
    };
    for parameter in parameters {
        tuple = SemanticType::Product(vec![tuple, parameter].into());
    }
    tuple
}

/// Invert only the declaration's left-associated parameter-packing spine.
/// A product inside one logical parameter is an opaque semantic value here.
fn closure_body_parameters(
    input: SemanticType,
    user_parameter_count: usize,
) -> Result<(SemanticBox, Vec<SemanticType>)> {
    let mut head = input;
    let mut parameters = Vec::new();
    for _ in 0..user_parameter_count {
        let SemanticType::Product(mut fields) = head else {
            bail!("closure input lacks its declared parameter-packing spine");
        };
        if fields.len() != 2 {
            bail!("closure parameter-packing spine must contain binary products");
        }
        parameters.push(fields.pop().unwrap());
        head = fields.pop().unwrap();
    }
    let SemanticType::Environment(captures) = head else {
        bail!("closure input has a non-environment hidden parameter");
    };
    parameters.reverse();
    Ok((captures, parameters))
}

/// Packs `[p0, p1, p2]` as `(p0, (p1, p2))`, folding from the right.
fn right_associated_tuple(parameters: Vec<SemanticType>) -> SemanticType {
    let mut parameters = parameters.into_iter().rev();
    let Some(mut tuple) = parameters.next() else {
        return SemanticType::Unit;
    };
    for parameter in parameters {
        tuple = SemanticType::Product(vec![parameter, tuple].into());
    }
    tuple
}

fn flatten_product(semantic: SemanticType) -> Vec<SemanticType> {
    let mut flattened = Vec::new();
    let mut pending = vec![semantic];
    while let Some(semantic) = pending.pop() {
        match semantic {
            SemanticType::Product(fields) => pending.extend(fields.into_iter().rev()),
            other => flattened.push(other),
        }
    }
    flattened
}

fn callable_return_target(module: &MonoCatModule, definition: DefId) -> Option<DefId> {
    match module
        .graph
        .get_node(module.definitions.get(definition)?.root)?
    {
        MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(*func),
        _ => None,
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
#[error("node {node:?} references missing static definition {definition:?}")]
struct MissingStaticDefinitionTarget {
    node: MonoCatId,
    definition: DefId,
}

fn checked_static_definition(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Result<Option<(DefId, DefinitionKind)>> {
    let Some(definition) = module
        .static_definition_targets
        .get(node)
        .and_then(|id| *id)
    else {
        return Ok(None);
    };
    let data = module
        .definitions
        .get(definition)
        .ok_or(MissingStaticDefinitionTarget { node, definition })?;
    Ok(Some((definition, data.kind)))
}

/// Walks each compose's outer and each evaluation's closure down to the
/// callable leaf, the only place an error can arise. Every evaluation then
/// applied one return step per argument, all the same function, so their
/// count is the whole stack.
fn resolve_callable_definition(
    module: &MonoCatModule,
    morphism: MonoCatId,
) -> Result<Option<DefId>> {
    let mut morphism = morphism;
    let mut returns = 0usize;
    let mut callable = loop {
        let Some(node) = module.graph.get_node(morphism) else {
            break None;
        };
        match node {
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => break Some(*func),
            MonoCatNode::CatConstant(_) => {
                break checked_static_definition(module, morphism)?.and_then(
                    |(definition, kind)| match kind {
                        DefinitionKind::GlobalInitializer => {
                            callable_return_target(module, definition)
                        }
                        DefinitionKind::Function | DefinitionKind::Closure => Some(definition),
                    },
                );
            }
            MonoCatNode::CatCompose { outer, .. } => morphism = *outer,
            MonoCatNode::CatEval { closure, arguments } => {
                returns += arguments.len();
                morphism = *closure;
            }
            _ => break None,
        }
    };
    for _ in 0..returns {
        callable = callable.and_then(|definition| callable_return_target(module, definition));
    }
    Ok(callable)
}

fn build_callable_signatures(
    module: &MonoCatModule,
    signatures: &[(DefId, SemanticType, SemanticType)],
    node_types: &[(MonoCatId, DefinitionTypes)],
) -> Result<(
    CallableSignatureTable,
    SecondaryMap<MonoCatId, Option<SemanticMorphismSignature>>,
    ProjectionBodies,
    SecondaryMap<MonoCatId, Option<IterateSemanticAuthorityV1>>,
)> {
    let mut table = CallableSignatureTable::new();
    let mut callable_interner = HashMap::new();

    for (definition, _, output) in signatures {
        table.outputs_by_definition[*definition] = Some(materialize_semantic_object(
            &mut table,
            output.clone(),
            &mut callable_interner,
        )?);
    }

    for (definition, input, output) in signatures {
        let kind = module.definitions[*definition].kind;
        if !matches!(kind, DefinitionKind::Function | DefinitionKind::Closure) {
            continue;
        }
        let domain_type = if kind == DefinitionKind::Closure {
            let (_, parameters) = closure_body_parameters(
                input.clone(),
                usize::from(module.definitions[*definition].user_parameter_count),
            )?;
            parameter_tuple(parameters)
        } else {
            input.clone()
        };
        let callable = SemanticType::Callable {
            domain: SemanticBox::new(domain_type),
            codomain: SemanticBox::new(output.clone()),
        };
        let object = materialize_semantic_object(&mut table, callable, &mut callable_interner)?;
        let SemanticObject::Callable(signature) = table.objects[object] else {
            unreachable!("callable semantic type produced a non-callable object")
        };
        table.by_definition[*definition] = Some(signature);
    }
    let mut node_signatures = SecondaryMap::new();
    for (node, types) in node_types {
        if contains_environment(&types.input) || contains_environment(&types.output) {
            continue;
        }
        let source =
            materialize_semantic_object(&mut table, types.input.clone(), &mut callable_interner)?;
        let target =
            materialize_semantic_object(&mut table, types.output.clone(), &mut callable_interner)?;
        node_signatures[*node] = Some(SemanticMorphismSignature { source, target });
    }
    // Append after legacy publication so existing protocol coordinates and
    // source-visible signatures retain their meaning. Reuse its interner.
    let solved: HashMap<_, _> = node_types.iter().map(|(id, types)| (*id, types)).collect();
    let mut bodies = ProjectionBodies::default();
    for (definition, input, _) in signatures {
        let owner = &module.definitions[*definition];
        if owner.kind != DefinitionKind::Closure {
            continue;
        }
        // Recheck the declared spine, preserving each whole argument.
        closure_body_parameters(input.clone(), usize::from(owner.user_parameter_count))?;
        let mut reachable = std::collections::BTreeSet::new();
        let mut pending = vec![owner.root];
        let mut indexed_capture = false;
        while let Some(node) = pending.pop() {
            if !reachable.insert(node) {
                continue;
            }
            let value = module
                .graph
                .get_node(node)
                .ok_or_else(|| anyhow!("missing projection-body node {node:?}"))?;
            indexed_capture |= matches!(value, MonoCatNode::CatCaptureAccess { .. });
            value.visit_children(|child| pending.push(child));
        }
        // A fresh capture-access inference variable is not checked selection
        // authority. Such a body retains its existing unsupported boundary.
        if indexed_capture {
            continue;
        }
        let input = materialize_semantic_object(
            &mut table,
            projection_type(input.clone()),
            &mut callable_interner,
        )?;
        let mut results = BTreeMap::new();
        for node in reachable {
            let types = solved
                .get(&node)
                .ok_or_else(|| anyhow!("unsolved projection-body node {node:?}"))?;
            // Reuse exact published results. Definition inference has already
            // unified the root result with the definition output. Only the
            // omitted intermediate results need new projection objects.
            let published = if node == owner.root {
                table.outputs_by_definition[*definition]
            } else {
                node_signatures
                    .get(node)
                    .and_then(Option::as_ref)
                    .map(|s| s.target)
            };
            let target = match published {
                Some(object) => object,
                None => materialize_semantic_object(
                    &mut table,
                    projection_type(types.output.clone()),
                    &mut callable_interner,
                )?,
            };
            results.insert(
                node,
                ProjectionResult {
                    object: target,
                    source_output: !contains_environment(&types.output),
                },
            );
        }
        bodies.0.insert(
            *definition,
            ProjectionBody {
                definition: *definition,
                root: owner.root,
                parameters: owner.user_parameter_count,
                input,
                results,
            },
        );
    }
    // Hidden Iterate authority is a separate producer output. Its object roots
    // append only after all legacy and projection objects have been published.
    let iterate_authorities = iterate_authority::publish(
        module,
        node_types,
        &node_signatures,
        &mut table,
        &mut callable_interner,
    )?;
    Ok((table, node_signatures, bodies, iterate_authorities))
}

/// Replaces every environment outside a callable by its payload, building
/// bottom-up on a heap stack.
fn projection_type(semantic: SemanticType) -> SemanticType {
    enum Step {
        Enter(SemanticType),
        Product(usize),
        Sum(usize),
    }
    let mut steps = vec![Step::Enter(semantic)];
    let mut done = Vec::new();
    while let Some(step) = steps.pop() {
        match step {
            Step::Enter(SemanticType::Environment(payload)) => {
                steps.push(Step::Enter(payload.into_inner()))
            }
            Step::Enter(SemanticType::Product(fields)) => {
                steps.push(Step::Product(fields.len()));
                steps.extend(fields.into_iter().rev().map(Step::Enter));
            }
            Step::Enter(SemanticType::Sum(fields)) => {
                steps.push(Step::Sum(fields.len()));
                steps.extend(fields.into_iter().rev().map(Step::Enter));
            }
            // Never erase an environment inside a callable's invocation protocol.
            Step::Enter(other) => done.push(other),
            Step::Product(count) => {
                let fields = done.split_off(done.len() - count);
                done.push(SemanticType::Product(fields.into()));
            }
            Step::Sum(count) => {
                let fields = done.split_off(done.len() - count);
                done.push(SemanticType::Sum(fields.into()));
            }
        }
    }
    done.pop().expect("projected term")
}

/// SPIKE (throwaway branch cloud/first-native-run-spike-1): whether one
/// semantic type is unrestricted under the UsageLinearity rules
/// (`docs/compiler/USAGE_LINEARITY_AUDIT.md` sections 3.2 and 6). Callables are
/// accepted here only because the spike audit separately requires every
/// callable construction to capture an unrestricted environment by value.
fn usage_spike_unrestricted(semantic: &SemanticType) -> std::result::Result<(), &'static str> {
    let mut pending = vec![semantic];
    while let Some(semantic) = pending.pop() {
        match semantic {
            // Builtin-v1 language authority (section 3.2), not layout.
            SemanticType::Unit | SemanticType::I64 | SemanticType::Bool => {}
            SemanticType::Product(fields) => {
                if fields.is_empty() {
                    return Err("empty product without declared Unit equivalence");
                }
                pending.extend(fields.iter());
            }
            SemanticType::Sum(alternatives) => {
                if alternatives.is_empty() {
                    return Err("empty sum (Never) is not executable authority");
                }
                pending.extend(alternatives.iter());
            }
            // An environment's capability is the meet of its captured values
            // (section 6); with no captures the meet is unrestricted.
            SemanticType::Environment(captures) => match &**captures {
                SemanticType::Product(fields) => pending.extend(fields.iter()),
                other => pending.push(other),
            },
            // Unrestricted only under the spike's by-value, unrestricted
            // construction check, enforced by the caller.
            SemanticType::Callable { .. } => {}
            SemanticType::Variable(_) => return Err("unsolved semantic variable"),
        }
    }
    Ok(())
}

fn contains_environment(semantic: &SemanticType) -> bool {
    let mut pending = vec![semantic];
    while let Some(semantic) = pending.pop() {
        match semantic {
            SemanticType::Environment(_) => return true,
            SemanticType::Callable { domain, codomain } => {
                pending.push(codomain);
                pending.push(domain);
            }
            SemanticType::Product(fields) | SemanticType::Sum(fields) => {
                pending.extend(fields.iter().rev());
            }
            SemanticType::Variable(_)
            | SemanticType::Unit
            | SemanticType::I64
            | SemanticType::Bool => {}
        }
    }
    false
}

/// A heap stack in the recursive form's order: a callable reserves its
/// identity on entry and is declared after its domain and codomain, every
/// object is pushed after its children, and the first error stops the walk.
fn materialize_semantic_object(
    table: &mut CallableSignatureTable,
    semantic: SemanticType,
    callable_interner: &mut HashMap<SemanticType, crate::pcg::ids::CallableEntrySignatureId>,
) -> Result<crate::pcg::ids::SemanticObjectId> {
    enum Step {
        Enter(SemanticType),
        Callable(crate::pcg::ids::CallableEntrySignatureId),
        Product(usize),
        Sum(usize),
    }
    let mut steps = vec![Step::Enter(semantic)];
    let mut done = Vec::new();
    while let Some(step) = steps.pop() {
        let object = match step {
            Step::Enter(SemanticType::Variable(variable)) => {
                bail!("unresolved semantic variable {variable} entered callable identity")
            }
            Step::Enter(SemanticType::Unit) => SemanticObject::Unit,
            Step::Enter(SemanticType::I64) => SemanticObject::I64,
            Step::Enter(SemanticType::Bool) => SemanticObject::Bool,
            Step::Enter(SemanticType::Environment(_)) => {
                bail!("hidden environment entered a source-visible callable object")
            }
            Step::Enter(SemanticType::Callable { domain, codomain }) => {
                let callable = SemanticType::Callable {
                    domain: domain.clone(),
                    codomain: codomain.clone(),
                };
                if let Some(signature) = callable_interner.get(&callable).copied() {
                    SemanticObject::Callable(signature)
                } else {
                    // Reserve the identity before descending into higher-order domain
                    // and codomain objects. Recursive protocols can therefore refer to
                    // this stable ID once recursive semantic types are admitted.
                    let signature = table.reserve_anonymous();
                    callable_interner.insert(callable, signature);
                    steps.push(Step::Callable(signature));
                    steps.push(Step::Enter(codomain.into_inner()));
                    steps.push(Step::Enter(domain.into_inner()));
                    continue;
                }
            }
            Step::Enter(SemanticType::Product(fields)) => {
                steps.push(Step::Product(fields.len()));
                steps.extend(fields.into_iter().rev().map(Step::Enter));
                continue;
            }
            Step::Enter(SemanticType::Sum(variants)) => {
                steps.push(Step::Sum(variants.len()));
                steps.extend(variants.into_iter().rev().map(Step::Enter));
                continue;
            }
            Step::Callable(signature) => {
                let codomain = done.pop().expect("materialized codomain");
                let domain = done.pop().expect("materialized domain");
                let parameter_ownership = if semantic_contains_callable(table, domain) {
                    OwnershipConvention::Consumed
                } else {
                    OwnershipConvention::Trivial
                };
                let result_ownership = if semantic_contains_callable(table, codomain) {
                    OwnershipConvention::Produced
                } else {
                    OwnershipConvention::Trivial
                };
                let effects = table.pure_effects;
                table.declare_reserved(
                    signature,
                    CallableEntrySignature {
                        domain,
                        codomain,
                        parameter_ownership,
                        result_ownership,
                        effects,
                    },
                )?;
                SemanticObject::Callable(signature)
            }
            Step::Product(count) => {
                SemanticObject::Product(done.drain(done.len() - count..).collect())
            }
            Step::Sum(count) => SemanticObject::Sum(done.drain(done.len() - count..).collect()),
        };
        done.push(table.objects.push(object));
    }
    Ok(done.pop().expect("materialized object"))
}

fn semantic_contains_callable(
    table: &CallableSignatureTable,
    object: crate::pcg::ids::SemanticObjectId,
) -> bool {
    let mut pending = vec![object];
    while let Some(object) = pending.pop() {
        match &table.objects[object] {
            SemanticObject::Callable(_) => return true,
            SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                pending.extend(fields.iter().rev().copied());
            }
            SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => {}
        }
    }
    false
}

/// Children are pushed left to right before their product or sum, as the
/// recursive form did, with a heap stack in place of native frames.
fn materialize_structure(structures: &mut StructureGraph, semantic: SemanticType) -> StructureId {
    enum Step {
        Enter(SemanticType),
        Product(usize),
        Sum(usize),
    }
    let mut steps = vec![Step::Enter(semantic)];
    let mut done = Vec::new();
    while let Some(step) = steps.pop() {
        let structure = match step {
            Step::Enter(SemanticType::Variable(variable)) => {
                unreachable!("unresolved semantic variable {variable} passed validation")
            }
            Step::Enter(SemanticType::Unit) => ConcreteStructure::Unit,
            Step::Enter(SemanticType::I64) => ConcreteStructure::Scalar(ScalarStructure::I64),
            Step::Enter(SemanticType::Bool) => ConcreteStructure::Scalar(ScalarStructure::Bool),
            Step::Enter(SemanticType::Environment(_) | SemanticType::Callable { .. }) => {
                ConcreteStructure::Closure
            }
            Step::Enter(SemanticType::Product(fields)) => {
                steps.push(Step::Product(fields.len()));
                steps.extend(fields.into_iter().rev().map(Step::Enter));
                continue;
            }
            Step::Enter(SemanticType::Sum(variants)) => {
                steps.push(Step::Sum(variants.len()));
                steps.extend(variants.into_iter().rev().map(Step::Enter));
                continue;
            }
            Step::Product(count) => ConcreteStructure::Product {
                fields: done.drain(done.len() - count..).collect(),
            },
            Step::Sum(count) => ConcreteStructure::Sum {
                variants: done.drain(done.len() - count..).collect(),
            },
        };
        let id = if matches!(structure, ConcreteStructure::Closure)
            && let Some(existing) = structures
                .nodes
                .iter()
                .find_map(|(id, node)| matches!(node, ConcreteStructure::Closure).then_some(id))
        {
            existing
        } else {
            structures.nodes.push(structure)
        };
        done.push(id);
    }
    done.pop().expect("materialized structure")
}

#[cfg(test)]
mod static_reference_tests {
    use super::{MissingStaticDefinitionTarget, derive, resolve_callable_definition};
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram, SemanticallyTypedMonoCatProgram,
    };
    use crate::compiler::pipeline::{EffectAuditPipeline, EffectAuditPipelineStage};
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::SemanticObject;
    use crate::pcg::ids::{DefId, MonoCatId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    fn definition(root: MonoCatId, kind: DefinitionKind, parameters: u16) -> MonoCatDefinition {
        MonoCatDefinition {
            // Deliberately not a lookup key: all references use exact table associations.
            name: "same_display_name".into(),
            kind,
            user_parameter_count: parameters,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        }
    }

    fn erased(module: MonoCatModule) -> EvidenceErasedMonoCatProgram {
        EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
            module,
            StructureGraph::new(),
        ))
        .unwrap()
    }

    fn dangling(index: u32, evaluation: bool, composed: bool) -> (MonoCatModule, MonoCatId) {
        let mut graph = MonoCatGraph::new();
        let reference = graph.add_node(
            MonoCatNode::CatConstant(if evaluation { "42" } else { "missing" }.into()),
            SourceAnchor::Synthetic,
        );
        let root = if evaluation {
            let closure = if composed {
                let inner = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
                graph.add_node(
                    MonoCatNode::CatCompose {
                        outer: reference,
                        inner,
                    },
                    SourceAnchor::Synthetic,
                )
            } else {
                reference
            };
            let argument = graph.add_node(
                MonoCatNode::CatConstant("7".into()),
                SourceAnchor::Synthetic,
            );
            graph.add_node(
                MonoCatNode::CatEval {
                    closure,
                    arguments: vec![argument].into(),
                },
                SourceAnchor::Synthetic,
            )
        } else {
            reference
        };
        let mut module = MonoCatModule::new(graph);
        module
            .definitions
            .push(definition(root, DefinitionKind::GlobalInitializer, 0));
        module.static_definition_targets[reference] = Some(DefId::from_u32(index));
        (module, reference)
    }

    fn assert_dangling(index: u32, evaluation: bool, composed: bool) {
        let (module, node) = dangling(index, evaluation, composed);
        let result = catch_unwind(AssertUnwindSafe(|| derive(erased(module))));
        let error = result
            .expect("malformed static reference must not unwind")
            .unwrap_err();
        // The definition contexts are chain links (C469-F02): downcast
        // through the chain, not through anyhow's own context layers.
        assert_eq!(
            error
                .chain()
                .find_map(|cause| cause.downcast_ref::<MissingStaticDefinitionTarget>()),
            Some(&MissingStaticDefinitionTarget {
                node,
                definition: DefId::from_u32(index)
            }),
        );
        let diagnostic = format!("{error:#}");
        assert!(diagnostic.contains(&format!("{node:?}")));
        assert!(diagnostic.contains(&format!("{:?}", DefId::from_u32(index))));
    }

    #[test]
    fn derive_rejects_dangling_static_constant_without_unwind() {
        for index in [1, 9999] {
            assert_dangling(index, false, false);
        }
    }

    #[test]
    fn derive_rejects_dangling_numeric_eval_target_without_unwind() {
        for index in [1, 9999] {
            assert_dangling(index, true, false);
        }
    }

    #[test]
    fn derive_propagates_dangling_target_through_composed_callable() {
        for index in [1, 9999] {
            assert_dangling(index, true, true);
        }
    }

    #[test]
    fn effect_pipeline_reports_static_target_error_at_semantic_stage() {
        for index in [1, 9999] {
            for evaluation in [false, true] {
                let (module, _) = dangling(index, evaluation, false);
                let result = catch_unwind(AssertUnwindSafe(|| {
                    EffectAuditPipeline::run(MonomorphizedMonoCatProgram::from_parts(
                        module,
                        StructureGraph::new(),
                    ))
                }));
                let error = result.expect("pipeline must not unwind").unwrap_err();
                assert_eq!(
                    error.stage(),
                    EffectAuditPipelineStage::SemanticSignatureDerivation
                );
            }
        }
    }

    fn assert_unit_i64(typed: &SemanticallyTypedMonoCatProgram, id: DefId) {
        let signature = typed.module().definitions[id].signature.as_ref().unwrap();
        assert_eq!(
            typed.structures().nodes[signature.source],
            ConcreteStructure::Unit
        );
        assert_eq!(
            typed.structures().nodes[signature.target],
            ConcreteStructure::Scalar(ScalarStructure::I64)
        );
    }

    #[test]
    fn derive_preserves_exact_static_global_initializer_reference() {
        let mut graph = MonoCatGraph::new();
        let reference = graph.add_node(
            MonoCatNode::CatConstant("not_a_name_lookup".into()),
            SourceAnchor::Synthetic,
        );
        let literal = graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::Synthetic,
        );
        let decoy = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let main =
            module
                .definitions
                .push(definition(reference, DefinitionKind::GlobalInitializer, 0));
        let target =
            module
                .definitions
                .push(definition(literal, DefinitionKind::GlobalInitializer, 0));
        module
            .definitions
            .push(definition(decoy, DefinitionKind::GlobalInitializer, 0));
        module.static_definition_targets[reference] = Some(target);
        let typed = derive(erased(module)).unwrap();
        assert_unit_i64(&typed, main);
        assert_unit_i64(&typed, target);
        assert_eq!(
            typed.module().static_definition_targets[reference],
            Some(target)
        );
    }

    fn applied_function(indirect: bool) -> (MonoCatModule, DefId, DefId, MonoCatId) {
        let mut graph = MonoCatGraph::new();
        let reference = graph.add_node(
            MonoCatNode::CatConstant("not_a_name_lookup".into()),
            SourceAnchor::Synthetic,
        );
        let closure = if indirect {
            let identity = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            graph.add_node(
                MonoCatNode::CatCompose {
                    inner: reference,
                    outer: identity,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            reference
        };
        let argument = graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: vec![argument].into(),
            },
            SourceAnchor::Synthetic,
        );
        let body = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let main = module
            .definitions
            .push(definition(root, DefinitionKind::GlobalInitializer, 0));
        let function = module
            .definitions
            .push(definition(body, DefinitionKind::Function, 1));
        module.static_definition_targets[reference] = Some(function);
        (module, main, function, closure)
    }

    fn assert_function_application(indirect: bool) {
        let (module, main, function, closure) = applied_function(indirect);
        assert_eq!(
            resolve_callable_definition(&module, closure).unwrap(),
            if indirect { None } else { Some(function) }
        );
        let typed = derive(erased(module)).unwrap();
        assert_unit_i64(&typed, main);
        let table = &typed.module().callable_signatures;
        let protocol = table
            .semantic(table.by_definition[function].unwrap())
            .unwrap();
        assert_eq!(table.objects[protocol.domain], SemanticObject::I64);
        assert_eq!(table.objects[protocol.codomain], SemanticObject::I64);
        let node = typed.module().node_semantic_signatures[closure].unwrap();
        assert!(matches!(
            table.objects[node.target],
            SemanticObject::Callable(_)
        ));
    }

    #[test]
    fn derive_preserves_static_function_reference_and_application() {
        assert_function_application(false);
    }

    #[test]
    fn derive_preserves_genuine_indirect_callable_without_static_resolution() {
        assert_function_application(true);
    }
}

#[cfg(test)]
mod existing_fixture_tests {
    use super::{
        ExistingSemanticSignatureError, NodeSignatureDisposition, node_signature_disposition,
        validate_existing,
    };
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
    };
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::ids::{CallableEntrySignatureId, EffectSignatureId, SemanticObjectId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::{ConcreteStructure, StructureGraph};
    fn fixture(signature: Option<ConcreteMorphismSignature>) -> (MonoCatModule, StructureGraph) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "fixture".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: signature.clone(),
            provenance: SourceAnchor::Synthetic,
        });
        if let Some(signature) = signature {
            module.node_signatures[root] = Some(signature);
        }
        let mut structures = StructureGraph::new();
        structures.nodes.push(ConcreteStructure::Unit);
        (module, structures)
    }

    fn erased(module: MonoCatModule, structures: StructureGraph) -> EvidenceErasedMonoCatProgram {
        EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
            module, structures,
        ))
        .unwrap()
    }

    #[test]
    fn existing_fixture_rejects_missing_definition_signature() {
        let (module, structures) = fixture(None);
        assert!(matches!(
            validate_existing(erased(module, structures)),
            Err(ExistingSemanticSignatureError::MissingDefinitionSignature(
                _
            ))
        ));
    }

    #[test]
    fn existing_fixture_rejects_unknown_callable_mapping() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut module, structures) = fixture(Some(signature));
        let definition = module.definitions.keys().next().unwrap();
        let unknown = CallableEntrySignatureId::from_u32(9);
        module.callable_signatures.by_definition[definition] = Some(unknown);
        assert!(matches!(
            validate_existing(erased(module, structures)),
            Err(ExistingSemanticSignatureError::MissingCallableSignature {
                signature,
                ..
            }) if signature == unknown
        ));
    }

    #[test]
    fn production_derivation_signs_every_reachable_node() {
        let mut structures = StructureGraph::new();
        let i64_structure = structures.nodes.push(ConcreteStructure::Scalar(
            crate::structure_graph::ScalarStructure::MachineI64,
        ));
        let mut graph = MonoCatGraph::new();
        let inner = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let outer = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatCompose { outer, inner },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "derived_pair".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: Some(ConcreteMorphismSignature {
                source: i64_structure,
                target: i64_structure,
            }),
            provenance: SourceAnchor::Synthetic,
        });

        let typed = super::derive(erased(module, structures)).unwrap();
        for node in [inner, outer, root] {
            assert!(
                typed
                    .module()
                    .node_signatures
                    .get(node)
                    .and_then(Option::as_ref)
                    .is_some(),
                "production derivation omitted reachable node {node:?}"
            );
        }
    }

    #[test]
    fn classifier_and_lowerer_do_not_fill_semantic_signatures() {
        for source in [
            include_str!("representation_classifier.rs"),
            include_str!("ssa_lowerer.rs"),
        ] {
            let production = source.split("#[cfg(test)]").next().unwrap_or(source);
            for line in production.lines() {
                assert!(
                    !(line.contains("node_signatures[") && line.contains("] =")),
                    "downstream production phase writes semantic signatures: {line}"
                );
            }
            assert!(!production.contains("definition.signature ="));
        }
    }

    #[test]
    fn existing_numeric_fixture_validates_without_deriving_facts() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (module, structures) = fixture(Some(signature));
        assert!(validate_existing(erased(module, structures)).is_ok());
    }

    #[test]
    fn existing_fixture_rejects_missing_and_mismatched_root_signatures() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut missing, structures) = fixture(Some(signature.clone()));
        let root = missing.definitions.values().next().unwrap().root;
        missing.node_signatures[root] = None;
        assert!(matches!(
            validate_existing(erased(missing, structures.clone())),
            Err(ExistingSemanticSignatureError::MissingNodeConcreteSignature(id)) if id == root
        ));

        let (mut mismatched, mut structures) = fixture(Some(signature));
        let other = structures.nodes.push(ConcreteStructure::Unit);
        mismatched.node_signatures[root] = Some(ConcreteMorphismSignature {
            source: other,
            target: other,
        });
        assert!(matches!(
            validate_existing(erased(mismatched, structures)),
            Err(ExistingSemanticSignatureError::DefinitionRootSignatureMismatch { root: id, .. })
                if id == root
        ));
    }

    #[test]
    fn existing_fixture_rejects_sum_node_with_neither_signature_authority() {
        let mut graph = MonoCatGraph::new();
        let sum_node = graph.add_node(MonoCatNode::CatInl, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::Metadata {
                target: sum_node,
                key: "fixture".into(),
                value: "missing-sum-signature".into(),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let signature = ConcreteMorphismSignature {
            source: unit,
            target: unit,
        };
        module.node_signatures[root] = Some(signature.clone());
        module.definitions.push(MonoCatDefinition {
            name: "missing_sum_semantics".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: Some(signature),
            provenance: SourceAnchor::Synthetic,
        });
        assert!(matches!(
            validate_existing(erased(module, structures)),
            Err(ExistingSemanticSignatureError::MissingSumNodeSignature(id)) if id == sum_node
        ));
    }

    #[test]
    fn existing_fixture_rejects_missing_helper_and_helper_callable_mapping() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut missing, structures) = fixture(Some(signature.clone()));
        let root = missing.definitions.values().next().unwrap().root;
        missing.graph.nodes[root] = MonoCatNode::CatCurry {
            func: crate::pcg::ids::DefId::from_u32(99),
            captures: smallvec::smallvec![],
        };
        assert!(matches!(
            validate_existing(erased(missing, structures.clone())),
            Err(ExistingSemanticSignatureError::MissingHelperDefinition { node, .. })
                if node == root
        ));

        let (mut no_mapping, structures) = fixture(Some(signature.clone()));
        let root = no_mapping.definitions.values().next().unwrap().root;
        let helper_root = no_mapping
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper = no_mapping.definitions.push(MonoCatDefinition {
            name: "helper".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 0,
            root: helper_root,
            signature: Some(signature.clone()),
            provenance: SourceAnchor::Synthetic,
        });
        no_mapping.node_signatures[helper_root] = Some(signature);
        no_mapping.graph.nodes[root] = MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![],
        };
        assert!(matches!(
            validate_existing(erased(no_mapping, structures)),
            Err(ExistingSemanticSignatureError::MissingHelperCallableMapping {
                node,
                definition,
            }) if node == root && definition == helper
        ));
    }

    #[test]
    fn existing_fixture_rejects_callable_table_contradictions() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut module, structures) = fixture(Some(signature));
        let definition = module.definitions.keys().next().unwrap();
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callable = module.callable_signatures.declare(CallableEntrySignature {
            domain: unit,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(callable);
        module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        assert!(matches!(
            validate_existing(erased(module, structures)),
            Err(ExistingSemanticSignatureError::CallableOutputMismatch { .. })
        ));
    }

    #[test]
    fn existing_fixture_rejects_reserved_unknown_effect_and_missing_children() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut reserved, structures) = fixture(Some(signature.clone()));
        reserved.callable_signatures.reserve_anonymous();
        assert!(matches!(
            validate_existing(erased(reserved, structures.clone())),
            Err(ExistingSemanticSignatureError::ReservedCallableSignature(_))
        ));

        let (mut effect, structures) = fixture(Some(signature.clone()));
        let unit = effect
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        effect.callable_signatures.declare(CallableEntrySignature {
            domain: unit,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: EffectSignatureId::from_u32(99),
        });
        assert!(matches!(
            validate_existing(erased(effect, structures.clone())),
            Err(ExistingSemanticSignatureError::MissingCallableEffect { .. })
        ));

        let (mut child, structures) = fixture(Some(signature));
        child
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                SemanticObjectId::from_u32(99)
            ]));
        assert!(matches!(
            validate_existing(erased(child, structures)),
            Err(ExistingSemanticSignatureError::MissingSemanticObjectChild { .. })
        ));
    }

    #[test]
    fn existing_fixture_rejects_unknown_callable_object_and_forbids_surviving_evidence() {
        let signature = ConcreteMorphismSignature {
            source: crate::pcg::ids::StructureId::from_u32(0),
            target: crate::pcg::ids::StructureId::from_u32(0),
        };
        let (mut unknown, structures) = fixture(Some(signature.clone()));
        unknown
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(
                CallableEntrySignatureId::from_u32(99),
            ));
        assert!(matches!(
            validate_existing(erased(unknown, structures.clone())),
            Err(ExistingSemanticSignatureError::MissingCallableObject { .. })
        ));

        let evidence = MonoCatNode::CatEvidenceOperation {
            evidence: crate::pcg::ids::EvidenceId::from_u32(0),
            operation: 0,
        };
        assert_eq!(
            node_signature_disposition(&evidence),
            NodeSignatureDisposition::ForbiddenInSemanticallyTypedFixture
        );
    }
}
