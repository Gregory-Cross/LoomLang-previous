//! EI25 test-only bounded source/fresh-V4 catalogue reader.
//!
//! It reads only the frozen source module and its freshly rebuilt V4 topology. I1 and
//! I2B A/B/C/D products are not inputs.

use super::super::super::{AuthorityObservationV1, EntryDerivationModeV1, PrivateI2paSourceModeV1};
use super::super::{Acquired, Allowance, Error, add, operation, reserve};
use super::reservation_interval::{
    self, AInputs, DInput, DefinitionInput, DirectInput, Evaluation, IndexInput, InputError,
    LookupInput, ProtocolArmInput, ProtocolUseInput, ReservationInput, SourceInput, SourceMode,
    TerminalInput, V4ResidentFields,
};
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::callable_topology::{
    CallableCandidateKnowledge, CallableConstruction, CallableConstructionKind, CallableEdge,
    CallableTopology, StructuralOccurrenceSet,
};
use crate::pcg::ids::{
    CallableCallSiteId, CallableConstructionId, CallableIterationId, DefId, MonoCatId,
};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::EntityRef;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DirectKind {
    ApplyStatic,
    TailDefinition,
    TailSelf,
    CurrentClosure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DirectKey {
    owner: DefId,
    node: MonoCatId,
    path_ordinal: usize,
    kind: DirectKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UseKey {
    Ordinary {
        owner: DefId,
        node: MonoCatId,
        path_ordinal: usize,
    },
    Traversal {
        invocation_ordinal: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum OwnedUse {
    Open {
        key: UseKey,
    },
    Closed {
        key: UseKey,
        arms: Box<[ProtocolArmInput]>,
    },
}

impl OwnedUse {
    fn key(&self) -> UseKey {
        match self {
            Self::Open { key } | Self::Closed { key, .. } => *key,
        }
    }

    fn input(&self) -> ProtocolUseInput<'_> {
        match self {
            Self::Open { .. } => ProtocolUseInput::Open,
            Self::Closed { arms, .. } => ProtocolUseInput::Closed { arms },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DScalars {
    topology_owners: u64,
    concrete_edges: u64,
    open_dependencies: u64,
    iterations: u64,
    sccs: u64,
    has_protocol_uses: bool,
    lookup: LookupInput,
    prospective_uses: u64,
    index: IndexInput,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Catalogue {
    source: SourceInput,
    definitions: Vec<DefinitionInput>,
    a: AInputs,
    uses: Vec<OwnedUse>,
    direct_keys: Vec<DirectKey>,
    direct: Vec<DirectInput>,
    d: DScalars,
    terminal: TerminalInput,
    original_v4: Option<V4ResidentFields>,
    fresh_v4: V4ResidentFields,
    fixture_ordinals: u64,
    /// Conservative payload bound that remains live while the evaluator runs.
    retained_scratch_bytes: usize,
}

fn arithmetic() -> Error {
    Error::Arithmetic
}

fn evaluator_error(value: InputError) -> Error {
    match value {
        InputError::LengthDoesNotFitU64 | InputError::ResourceBoundOverflow(_) => Error::Arithmetic,
        InputError::AllocationInterrupted => Error::AllocationInterrupted,
        InputError::DuplicateDefinitionKey(_)
        | InputError::MissingDefinitionKey(_)
        | InputError::ActiveDefinitionHasZeroLeafBound(_)
        | InputError::OriginListExceedsCatalogue(_) => Error::ExtentMismatch,
        InputError::AmplifyingFanoutsExceedExtent(_) => Error::ExtentMismatch,
    }
}

fn mul(left: usize, right: usize) -> Result<usize, Error> {
    left.checked_mul(right).ok_or_else(arithmetic)
}

fn add_many(values: impl IntoIterator<Item = usize>) -> Result<usize, Error> {
    values.into_iter().try_fold(0usize, add)
}

fn u64_from(value: usize) -> Result<u64, Error> {
    u64::try_from(value).map_err(|_| arithmetic())
}

fn add_u64(value: &mut u64, increment: usize) -> Result<(), Error> {
    *value = value
        .checked_add(u64_from(increment)?)
        .ok_or_else(arithmetic)?;
    Ok(())
}

fn row(rows: &[DefinitionInput], definition: DefId) -> Result<&DefinitionInput, Error> {
    let expected = u64_from(definition.index())?;
    rows.get(definition.index())
        .filter(|candidate| candidate.key == expected)
        .ok_or(Error::ExtentMismatch)
}

fn row_mut(rows: &mut [DefinitionInput], definition: DefId) -> Result<&mut DefinitionInput, Error> {
    let expected = u64_from(definition.index())?;
    rows.get_mut(definition.index())
        .filter(|candidate| candidate.key == expected)
        .ok_or(Error::ExtentMismatch)
}

fn definition_arity(kind: DefinitionKind, stored: u16) -> u64 {
    match kind {
        DefinitionKind::GlobalInitializer => 0,
        DefinitionKind::Function | DefinitionKind::Closure => u64::from(stored),
    }
}

fn resident_fields(extents: &[usize; 16]) -> Result<V4ResidentFields, Error> {
    Ok(V4ResidentFields {
        protocol_requirements: u64_from(extents[0])?,
        definition_identities: u64_from(extents[1])?,
        protocol_identities: u64_from(extents[2])?,
        constructions: u64_from(extents[3])?,
        calls: u64_from(extents[4])?,
        iterations: u64_from(extents[5])?,
        traversals: u64_from(extents[6])?,
        values: u64_from(extents[7])?,
        sccs: u64_from(extents[8])?,
        captures: u64_from(extents[9])?,
        candidate_slots: u64_from(extents[10])?,
        scc_members: u64_from(extents[11])?,
        index_entries: u64_from(extents[12])?,
        structural_path_elements: u64_from(extents[13])?,
    })
}

/// Conservative payload retained by one catalogue scan. These are uncapped
/// source cardinalities; overflow is rejection, never saturation.
fn scan_storage_bound(acquired: &Acquired<'_>) -> Result<usize, Error> {
    let o = acquired.module.definitions.len();
    let n = acquired.extents.fresh[14];
    let use_upper = mul(2, n)?;
    let arm_upper = mul(use_upper, o)?;
    add_many([
        size_of::<Catalogue>(),
        mul(o, size_of::<DefinitionInput>())?,
        mul(o, size_of::<u64>())?, // recursive-origin counts by DefId
        mul(n, size_of::<DirectKey>())?,
        mul(n, size_of::<DirectInput>())?,
        mul(use_upper, size_of::<OwnedUse>())?,
        mul(arm_upper, size_of::<ProtocolArmInput>())?,
    ])
}

fn scan_work_bound(acquired: &Acquired<'_>) -> Result<usize, Error> {
    let o = acquired.module.definitions.len();
    let n = acquired.extents.fresh[14];
    let z = acquired.extents.fresh[13];
    let objects = acquired.module.callable_signatures.objects.len();
    let protocols = acquired.module.callable_signatures.entries.len();
    let topology_sites = add_many([
        // Both loops inspect every construction, including non-current ones:
        // scan_construction_pass and add_current_origin_universes.
        mul(2, acquired.extents.fresh[3])?,
        acquired.extents.fresh[4],
        acquired.extents.fresh[5],
        acquired.extents.fresh[6],
        acquired.extents.fresh[15],
    ])?;
    let use_upper = mul(2, n)?;
    let arm_upper = mul(use_upper, o)?;
    // Duplicate-arm validation is quadratic in the largest (<=O) fresh arm
    // list. Traversal/source-path correspondence may inspect every stored path
    // and component for every traversal occurrence.
    let arm_validation = mul(arm_upper, o)?;
    let traversal_correspondence = mul(n, add(n, z)?)?;
    add_many([
        32,
        // Row initialization, recursive-count initialization, K<=c validation,
        // recursive fold, both active-universe folds and user-parameter fold.
        mul(7, o)?,
        objects,
        protocols,
        topology_sites,
        mul(4, n)?,  // call paths (<=N), ordinary-use fold (<=2N), spare N
        mul(32, n)?, // bounded zero-output witness queries, <=32 per fanout key
        arm_validation,
        traversal_correspondence,
    ])
}

fn comparison_work_bound(acquired: &Acquired<'_>) -> Result<usize, Error> {
    let o = acquired.module.definitions.len();
    let n = acquired.extents.fresh[14];
    let uses = mul(2, n)?;
    add_many([
        o,
        // Each forward prefix uniqueness scan is <= its full square;
        // the reverse-key matching scan needs another full square.
        mul(2, mul(n, n)?)?,
        mul(2, mul(uses, uses)?)?,
        mul(uses, o)?, // matched use-value arm comparisons
    ])
}

#[test]
fn i2pa_complete_reader_work_names_both_construction_passes() {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::generated_owner_chain_fixture;
    let module = generated_owner_chain_fixture(true);
    let mode = PrivateI2paSourceModeV1::Fixture([(DefId::new(0), 1)].into_iter().collect());
    let observer = AuthorityObservationV1::disabled();
    let mut acquired = super::super::acquire(
        &module,
        None,
        &mode,
        &observer,
        Allowance {
            scratch_bytes: 8 * 1024 * 1024,
        },
    )
    .unwrap();
    let before = scan_work_bound(&acquired).unwrap();
    // This is an arithmetic-dependence control, not a valid changed topology.
    // The mutated extents never reach scan(), checking or authorization.
    acquired.extents.fresh[3] += 1;
    assert_eq!(scan_work_bound(&acquired).unwrap(), before + 2);
}

fn construction_matches_source(module: &MonoCatModule, value: &CallableConstruction) -> bool {
    match module.graph.nodes.get(value.value_node) {
        Some(MonoCatNode::CatCurry { func, .. }) => {
            value.kind == CallableConstructionKind::Curry && *func == value.helper_definition
        }
        Some(MonoCatNode::CatUncurry { func }) => {
            value.kind == CallableConstructionKind::Uncurry && *func == value.helper_definition
        }
        Some(MonoCatNode::CatFix { func }) => {
            value.kind == CallableConstructionKind::Fix && *func == value.helper_definition
        }
        Some(MonoCatNode::CatCurrentClosure) => {
            value.kind == CallableConstructionKind::CurrentClosure
                && value.owner_definition == value.helper_definition
        }
        Some(MonoCatNode::CatConstant(_)) => {
            value.kind == CallableConstructionKind::StaticDefinitionReference
                && module
                    .static_definition_targets
                    .get(value.value_node)
                    .and_then(|target| *target)
                    // The side table binds a declaration, whereas the fresh
                    // construction binds its produced callable helper. Keep
                    // the exact existing declaration-to-helper resolution.
                    .and_then(|declaration| {
                        crate::compiler::callable_materialization::static_callable_target(
                            module,
                            declaration,
                        )
                        .ok()
                    })
                    == Some(value.helper_definition)
        }
        _ => false,
    }
}

/// A's traversal arm constructs its output with open_target_shape_observed;
/// a Compose output is its outer output. Neither fact assumes A/V4 agreement.
/// Only immediate scalar targets are recognized: unknown, missing, Product,
/// Sum and even Open Callable remain conservative here.
fn scalar_traversal_result(module: &MonoCatModule, node: MonoCatId) -> bool {
    let node = match module.graph.nodes.get(node) {
        Some(MonoCatNode::CatCompose { outer, .. }) => *outer,
        _ => node,
    };
    matches!(
        module.graph.nodes.get(node),
        Some(MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
            ..
        })
    ) && module
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
        .and_then(|signature| module.callable_signatures.objects.get(signature.target))
        .is_some_and(|target| {
            matches!(
                target,
                SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool
            )
        })
}

/// A bounded recognizer, not recursive flow analysis: at most one intervening
/// fanout of two scalar traversal results. Each child costs <=13 table queries;
/// both children of a tested fanout cost <=26, precharged as 32 per occurrence.
/// A fanout's own declared target is deliberately not used.
fn zero_leaf_branch(module: &MonoCatModule, node: MonoCatId) -> bool {
    if scalar_traversal_result(module, node) {
        return true;
    }
    match module.graph.nodes.get(node) {
        Some(MonoCatNode::CatFanout { left, right }) => {
            scalar_traversal_result(module, *left) && scalar_traversal_result(module, *right)
        }
        _ => false,
    }
}

#[test]
fn i2pa_complete_zero_output_witness_uses_replay_not_fanout_signature() {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::occurrence_origin_fixture;
    let (mut module, _) = occurrence_origin_fixture(0);
    let excluded = |module: &MonoCatModule| {
        module
            .graph
            .nodes
            .values()
            .filter(|node| match node {
                MonoCatNode::CatFanout { left, right } => {
                    zero_leaf_branch(module, *left) && zero_leaf_branch(module, *right)
                }
                _ => false,
            })
            .count()
    };
    assert_eq!(excluded(&module), 2);
    let traversal = module
        .graph
        .nodes
        .iter()
        .find_map(|(id, node)| {
            matches!(
                node,
                MonoCatNode::CatPrimitive {
                    primitive: PrimitiveId::VectorMap,
                    ..
                }
            )
            .then_some(id)
        })
        .unwrap();
    let scalar_signature = module.node_semantic_signatures[traversal].unwrap();
    // A ignores these fanout targets when forming its output: even a falsely
    // scalar fanout annotation must not hide callable-producing children.
    for (id, node) in module.graph.nodes.iter() {
        if matches!(node, MonoCatNode::CatFanout { .. }) {
            module.node_semantic_signatures[id] = Some(scalar_signature);
        }
    }
    assert_eq!(excluded(&module), 2);
    let callable = module
        .callable_signatures
        .objects
        .iter()
        .find_map(|(id, object)| matches!(object, SemanticObject::Callable(_)).then_some(id))
        .unwrap();
    module.node_semantic_signatures[traversal]
        .as_mut()
        .unwrap()
        .target = callable;
    assert_eq!(
        excluded(&module),
        0,
        "Open Callable still has one callable leaf"
    );
    module.node_semantic_signatures[traversal] = None;
    assert_eq!(
        excluded(&module),
        0,
        "missing evidence remains conservative"
    );
}

fn scan_occurrence_rows<'a>(
    module: &MonoCatModule,
    rows: &mut [DefinitionInput],
    iter: impl Iterator<Item = (&'a (DefId, MonoCatId), &'a StructuralOccurrenceSet)>,
) -> Result<(usize, usize), Error> {
    let mut key_count = 0usize;
    let mut occurrence_count = 0usize;
    for (&(owner, node), paths) in iter {
        module.definitions.get(owner).ok_or(Error::ExtentMismatch)?;
        let value = module.graph.nodes.get(node).ok_or(Error::ExtentMismatch)?;
        if paths.is_empty() {
            return Err(Error::ExtentMismatch);
        }
        key_count = key_count.checked_add(1).ok_or_else(arithmetic)?;
        occurrence_count = occurrence_count
            .checked_add(paths.len())
            .ok_or_else(arithmetic)?;
        let target = row_mut(rows, owner)?;
        add_u64(&mut target.structural_occurrences, paths.len())?;
        match value {
            MonoCatNode::CatFanout { left, right } => {
                add_u64(&mut target.fanouts, paths.len())?;
                if !(zero_leaf_branch(module, *left) && zero_leaf_branch(module, *right)) {
                    add_u64(&mut target.amplifying_fanouts, paths.len())?;
                }
            }
            MonoCatNode::CatInl | MonoCatNode::CatInr => {
                add_u64(&mut target.injections, paths.len())?
            }
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                ..
            } => {
                target.traversal_active = true;
                target.ordinary_active = true;
            }
            _ => {}
        }
    }
    Ok((key_count, occurrence_count))
}

fn scan_construction_pass<'a>(
    module: &MonoCatModule,
    topology: &CallableTopology,
    rows: &mut [DefinitionInput],
    recursive_origins: &mut [u64],
    iter: impl Iterator<Item = &'a CallableConstruction>,
) -> Result<(u64, u64), Error> {
    let mut noncurrent = 0u64;
    let mut weighted_captures = 0u64;
    for construction in iter {
        if !construction_matches_source(module, construction) {
            return Err(Error::ExtentMismatch);
        }
        let paths = topology
            .structural_occurrences()
            .at(construction.owner_definition, construction.value_node)
            .filter(|paths| !paths.is_empty())
            .ok_or(Error::ExtentMismatch)?;
        let count = u64_from(paths.len())?;
        if construction.kind == CallableConstructionKind::CurrentClosure {
            let helper = row_mut(rows, construction.helper_definition)?;
            helper.current_closures = helper
                .current_closures
                .checked_add(count)
                .ok_or_else(arithmetic)?;
            continue;
        }

        noncurrent = noncurrent.checked_add(count).ok_or_else(arithmetic)?;
        weighted_captures = weighted_captures
            .checked_add(
                count
                    .checked_mul(u64_from(construction.ordered_logical_captures.len())?)
                    .ok_or_else(arithmetic)?,
            )
            .ok_or_else(arithmetic)?;
        let owner = row_mut(rows, construction.owner_definition)?;
        owner.origin_catalogue = owner
            .origin_catalogue
            .checked_add(count)
            .ok_or_else(arithmetic)?;
        owner.max_origin_list = owner.max_origin_list.max(1);
        let helper = row_mut(rows, construction.helper_definition)?;
        helper.noncurrent_constructions = helper
            .noncurrent_constructions
            .checked_add(count)
            .ok_or_else(arithmetic)?;

        let recursive = construction.kind == CallableConstructionKind::Fix
            || (construction.kind == CallableConstructionKind::Curry
                && module
                    .recursive_callable_sites
                    .get(construction.value_node)
                    .copied()
                    .unwrap_or(false));
        if recursive {
            let slot = recursive_origins
                .get_mut(construction.helper_definition.index())
                .ok_or(Error::ExtentMismatch)?;
            *slot = slot.checked_add(count).ok_or_else(arithmetic)?;
        }
    }
    Ok((noncurrent, weighted_captures))
}

fn add_current_origin_universes<'a>(
    topology: &CallableTopology,
    rows: &mut [DefinitionInput],
    iter: impl Iterator<Item = &'a CallableConstruction>,
) -> Result<(), Error> {
    // Adding once per CurrentClosure site (rather than distinct helper) may
    // overcount overlaps, but cannot omit a catalogue subject.  K remains the
    // maximum same-helper list.  This avoids an allocating helper-set.
    for construction in iter {
        if construction.kind != CallableConstructionKind::CurrentClosure {
            continue;
        }
        topology
            .structural_occurrences()
            .at(construction.owner_definition, construction.value_node)
            .filter(|paths| !paths.is_empty())
            .ok_or(Error::ExtentMismatch)?;
        let inherited = row(rows, construction.helper_definition)?.noncurrent_constructions;
        let owner = row_mut(rows, construction.owner_definition)?;
        owner.origin_catalogue = owner
            .origin_catalogue
            .checked_add(inherited)
            .ok_or_else(arithmetic)?;
        owner.max_origin_list = owner.max_origin_list.max(inherited);
    }
    Ok(())
}

fn checked_arms(
    definitions: &[DefinitionInput],
    candidates: &[DefId],
) -> Result<Box<[ProtocolArmInput]>, Error> {
    if candidates.is_empty() || candidates.len() > definitions.len() {
        return Err(Error::ExtentMismatch);
    }
    let mut arms = reserve(candidates.len())?;
    for (position, candidate) in candidates.iter().copied().enumerate() {
        row(definitions, candidate)?;
        if candidates[..position].contains(&candidate) {
            return Err(Error::ExtentMismatch);
        }
        arms.push(ProtocolArmInput {
            definition_key: u64_from(candidate.index())?,
        });
    }
    Ok(arms.into_boxed_slice())
}

fn checked_traversal_arms(
    definitions: &[DefinitionInput],
    candidates: &[crate::pcg::callable_topology::TraversalCandidateArm],
) -> Result<Box<[ProtocolArmInput]>, Error> {
    if candidates.is_empty() || candidates.len() > definitions.len() {
        return Err(Error::ExtentMismatch);
    }
    let mut arms = reserve(candidates.len())?;
    for (position, candidate) in candidates.iter().enumerate() {
        if usize::try_from(candidate.ordinal).ok() != Some(position) {
            return Err(Error::ExtentMismatch);
        }
        row(definitions, candidate.definition)?;
        let key = u64_from(candidate.definition.index())?;
        if arms
            .iter()
            .any(|earlier: &ProtocolArmInput| earlier.definition_key == key)
        {
            return Err(Error::ExtentMismatch);
        }
        arms.push(ProtocolArmInput {
            definition_key: key,
        });
    }
    Ok(arms.into_boxed_slice())
}

fn push_ordinary_use(
    definitions: &[DefinitionInput],
    uses: &mut Vec<OwnedUse>,
    key: UseKey,
    closed: &Option<Box<[DefId]>>,
) -> Result<u64, Error> {
    match closed {
        None => {
            uses.push(OwnedUse::Open { key });
            Ok(0)
        }
        Some(candidates) => {
            let arms = checked_arms(definitions, candidates)?;
            let count = u64_from(arms.len())?;
            uses.push(OwnedUse::Closed { key, arms });
            Ok(count)
        }
    }
}

fn classify_direct(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,
    edge: &CallableEdge,
) -> Result<Option<(DirectKind, DefId, u64)>, Error> {
    let value = module.graph.nodes.get(node).ok_or(Error::ExtentMismatch)?;
    match (value, edge) {
        (MonoCatNode::CatApplyStatic { callee, .. }, CallableEdge::Direct(target))
            if callee == target =>
        {
            let count = module
                .graph
                .application_argument_counts
                .get(node)
                .and_then(|value| *value)
                .ok_or(Error::ExtentMismatch)?;
            Ok(Some((DirectKind::ApplyStatic, *target, u64_from(count)?)))
        }
        (MonoCatNode::CatTailRec { func }, CallableEdge::Direct(target))
            if func == target && *target != owner =>
        {
            let source = module.definitions.get(owner).ok_or(Error::ExtentMismatch)?;
            Ok(Some((
                DirectKind::TailDefinition,
                *target,
                definition_arity(source.kind, source.user_parameter_count),
            )))
        }
        (MonoCatNode::CatTailRec { func }, CallableEdge::RecursiveCurrent(target))
            if *func == owner && *target == owner =>
        {
            let source = module.definitions.get(owner).ok_or(Error::ExtentMismatch)?;
            Ok(Some((
                DirectKind::TailSelf,
                *target,
                definition_arity(source.kind, source.user_parameter_count),
            )))
        }
        (MonoCatNode::CatEval { closure, .. }, CallableEdge::RecursiveCurrent(target))
            if *target == owner
                && matches!(
                    module.graph.nodes.get(*closure),
                    Some(MonoCatNode::CatCurrentClosure)
                ) =>
        {
            let count = module
                .graph
                .application_argument_counts
                .get(node)
                .and_then(|value| *value)
                .ok_or(Error::ExtentMismatch)?;
            Ok(Some((
                DirectKind::CurrentClosure,
                *target,
                u64_from(count)?,
            )))
        }
        (MonoCatNode::CatEval { closure, .. }, CallableEdge::Indirect { .. })
            if !matches!(
                module.graph.nodes.get(*closure),
                Some(MonoCatNode::CatCurrentClosure)
            ) =>
        {
            Ok(None)
        }
        _ => Err(Error::ExtentMismatch),
    }
}

fn scan_calls<'a>(
    module: &MonoCatModule,
    topology: &CallableTopology,
    definitions: &mut [DefinitionInput],
    recursive_origins: &[u64],
    max_product_width: u64,
    uses: &mut Vec<OwnedUse>,
    direct_keys: &mut Vec<DirectKey>,
    direct: &mut Vec<DirectInput>,
    iter: impl Iterator<Item = &'a crate::pcg::callable_topology::CallableCallSite>,
    reverse_paths: bool,
) -> Result<(u64, u64, u64, u64, u64), Error> {
    let mut direct_edges = 0u64;
    let mut candidate_edges = 0u64;
    let mut open_uses = 0u64;
    let mut call_paths = 0u64;
    let mut ordinary_max = 0u64;
    for call in iter {
        let paths = topology
            .structural_occurrences()
            .at(call.owner_definition, call.node)
            .filter(|paths| !paths.is_empty())
            .ok_or(Error::ExtentMismatch)?;
        call_paths = call_paths
            .checked_add(u64_from(paths.len())?)
            .ok_or_else(arithmetic)?;
        let mut visit_path = |path_ordinal: usize| -> Result<(), Error> {
            if let Some((kind, target, arguments)) =
                classify_direct(module, call.owner_definition, call.node, &call.edge)?
            {
                let target_row = row(definitions, target)?;
                let inherited_current = if kind == DirectKind::CurrentClosure {
                    *recursive_origins
                        .get(target.index())
                        .ok_or(Error::ExtentMismatch)?
                } else {
                    0
                };
                direct_keys.push(DirectKey {
                    owner: call.owner_definition,
                    node: call.node,
                    path_ordinal,
                    kind,
                });
                direct.push(DirectInput {
                    profile_arity: target_row.profile_arity,
                    arguments,
                    inherited_current,
                    max_product_width,
                });
                direct_edges = direct_edges.checked_add(1).ok_or_else(arithmetic)?;
                return Ok(());
            }
            let CallableEdge::Indirect {
                closed_candidates, ..
            } = &call.edge
            else {
                return Err(Error::ExtentMismatch);
            };
            row_mut(definitions, call.owner_definition)?.ordinary_active = true;
            let key = UseKey::Ordinary {
                owner: call.owner_definition,
                node: call.node,
                path_ordinal,
            };
            let added = push_ordinary_use(definitions, uses, key, closed_candidates)?;
            if closed_candidates.is_none() {
                open_uses = open_uses.checked_add(1).ok_or_else(arithmetic)?;
            } else {
                ordinary_max = ordinary_max.max(added);
                candidate_edges = candidate_edges.checked_add(added).ok_or_else(arithmetic)?;
            }
            Ok(())
        };
        if reverse_paths {
            for path_ordinal in (0..paths.len()).rev() {
                visit_path(path_ordinal)?;
            }
        } else {
            for path_ordinal in 0..paths.len() {
                visit_path(path_ordinal)?;
            }
        }
    }
    Ok((
        direct_edges,
        candidate_edges,
        open_uses,
        call_paths,
        ordinary_max,
    ))
}

fn scan_traversals(
    definitions: &[DefinitionInput],
    topology: &CallableTopology,
    uses: &mut Vec<OwnedUse>,
    reverse: bool,
) -> Result<(u64, u64), Error> {
    let values = topology.traversal_invocations();
    let mut candidates = 0u64;
    let mut open = 0u64;
    let mut visit = |invocation_ordinal: usize| -> Result<(), Error> {
        let invocation = &values[invocation_ordinal];
        row(definitions, invocation.owner_definition)?;
        let stored_paths = topology
            .structural_occurrences()
            .at(invocation.owner_definition, invocation.primitive_node)
            .ok_or(Error::ExtentMismatch)?;
        if !stored_paths
            .iter()
            .any(|path| path.as_ref() == invocation.structural_occurrence.as_ref())
        {
            return Err(Error::ExtentMismatch);
        }
        let key = UseKey::Traversal { invocation_ordinal };
        match &invocation.candidates {
            CallableCandidateKnowledge::Open => {
                uses.push(OwnedUse::Open { key });
                open = open.checked_add(1).ok_or_else(arithmetic)?;
            }
            CallableCandidateKnowledge::Closed { candidates: values } => {
                let arms = checked_traversal_arms(definitions, values)?;
                candidates = candidates
                    .checked_add(u64_from(arms.len())?)
                    .ok_or_else(arithmetic)?;
                uses.push(OwnedUse::Closed { key, arms });
            }
        }
        Ok(())
    };
    if reverse {
        for invocation_ordinal in (0..values.len()).rev() {
            visit(invocation_ordinal)?;
        }
    } else {
        for invocation_ordinal in 0..values.len() {
            visit(invocation_ordinal)?;
        }
    }
    Ok((candidates, open))
}

fn scan(acquired: &Acquired<'_>, reverse: bool) -> Result<Catalogue, Error> {
    let module = acquired.module;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(Error::ExtentMismatch)?;
    let definition_count = module.definitions.len();
    let n = acquired.extents.fresh[14];
    let use_upper = mul(2, n)?;

    let mut definitions = reserve(definition_count)?;
    for (definition, value) in module.definitions.iter() {
        if definition.index() != definitions.len() {
            return Err(Error::ExtentMismatch);
        }
        definitions.push(DefinitionInput {
            key: u64_from(definition.index())?,
            structural_occurrences: 0,
            fanouts: 0,
            amplifying_fanouts: 0,
            injections: 0,
            callable_leaf_max: u64_from(acquired.extents.consulted_leaf_maximum.max(1))?,
            origin_catalogue: 0,
            max_origin_list: 0,
            profile_arity: definition_arity(value.kind, value.user_parameter_count),
            noncurrent_constructions: 0,
            current_closures: 0,
            traversal_active: false,
            ordinary_active: false,
        });
    }

    let occurrence_iter = topology.structural_occurrences().acquisition_rows();
    let (by_node_keys, occurrence_count) = if reverse {
        scan_occurrence_rows(module, &mut definitions, occurrence_iter.rev())?
    } else {
        scan_occurrence_rows(module, &mut definitions, occurrence_iter)?
    };
    if by_node_keys != acquired.extents.fresh[15] || occurrence_count != n {
        return Err(Error::ExtentMismatch);
    }

    let mut recursive_origins = reserve(definition_count)?;
    recursive_origins.resize(definition_count, 0u64);
    let (noncurrent_paths, weighted_captures) = if reverse {
        scan_construction_pass(
            module,
            topology,
            &mut definitions,
            &mut recursive_origins,
            (0..topology.constructions().len())
                .rev()
                .map(|index| &topology.constructions()[CallableConstructionId::new(index)]),
        )?
    } else {
        scan_construction_pass(
            module,
            topology,
            &mut definitions,
            &mut recursive_origins,
            (0..topology.constructions().len())
                .map(|index| &topology.constructions()[CallableConstructionId::new(index)]),
        )?
    };
    if reverse {
        add_current_origin_universes(
            topology,
            &mut definitions,
            (0..topology.constructions().len())
                .rev()
                .map(|index| &topology.constructions()[CallableConstructionId::new(index)]),
        )?;
    } else {
        add_current_origin_universes(
            topology,
            &mut definitions,
            (0..topology.constructions().len())
                .map(|index| &topology.constructions()[CallableConstructionId::new(index)]),
        )?;
    }
    if definitions
        .iter()
        .any(|value| value.max_origin_list > value.origin_catalogue)
    {
        return Err(Error::ExtentMismatch);
    }

    let mut semantic_links = module
        .callable_signatures
        .entries
        .len()
        .checked_mul(2)
        .ok_or_else(arithmetic)?;
    let mut max_product_width = 0usize;
    for value in module.callable_signatures.objects.values() {
        match value {
            crate::pcg::callable_signature::SemanticObject::Product(fields) => {
                semantic_links = semantic_links
                    .checked_add(fields.len())
                    .ok_or_else(arithmetic)?;
                max_product_width = max_product_width.max(fields.len());
            }
            crate::pcg::callable_signature::SemanticObject::Sum(fields) => {
                semantic_links = semantic_links
                    .checked_add(fields.len())
                    .ok_or_else(arithmetic)?;
            }
            crate::pcg::callable_signature::SemanticObject::Callable(_) => {
                semantic_links = semantic_links.checked_add(1).ok_or_else(arithmetic)?;
            }
            _ => {}
        }
    }

    let mut uses = reserve(use_upper)?;
    let mut direct_keys = reserve(n)?;
    let mut direct = reserve(n)?;
    let (direct_edges, ordinary_candidates, ordinary_open, call_paths, ordinary_max) = if reverse {
        scan_calls(
            module,
            topology,
            &mut definitions,
            &recursive_origins,
            u64_from(max_product_width)?,
            &mut uses,
            &mut direct_keys,
            &mut direct,
            (0..topology.call_sites().len())
                .rev()
                .map(|index| &topology.call_sites()[CallableCallSiteId::new(index)]),
            true,
        )?
    } else {
        scan_calls(
            module,
            topology,
            &mut definitions,
            &recursive_origins,
            u64_from(max_product_width)?,
            &mut uses,
            &mut direct_keys,
            &mut direct,
            (0..topology.call_sites().len())
                .map(|index| &topology.call_sites()[CallableCallSiteId::new(index)]),
            false,
        )?
    };
    let (traversal_candidates, traversal_open) =
        scan_traversals(&definitions, topology, &mut uses, reverse)?;
    if uses.len() > use_upper || direct.len() > n {
        return Err(Error::ExtentMismatch);
    }
    let candidate_edges = ordinary_candidates
        .checked_add(traversal_candidates)
        .ok_or_else(arithmetic)?;
    let open_dependencies = ordinary_open
        .checked_add(traversal_open)
        .ok_or_else(arithmetic)?;
    let prospective_uses = u64_from(uses.len())?;

    let mut iteration_paths = 0u64;
    let mut visit_iteration = |index: usize| -> Result<(), Error> {
        let iteration = &topology.iterations()[CallableIterationId::new(index)];
        if !matches!(
            module.graph.nodes.get(iteration.node),
            Some(MonoCatNode::CatIterate {
                step,
                capture_components,
            }) if *step == iteration.step && *capture_components == iteration.capture_components
        ) {
            return Err(Error::ExtentMismatch);
        }
        let paths = topology
            .structural_occurrences()
            .at(iteration.owner_definition, iteration.node)
            .filter(|paths| !paths.is_empty())
            .ok_or(Error::ExtentMismatch)?;
        iteration_paths = iteration_paths
            .checked_add(u64_from(paths.len())?)
            .ok_or_else(arithmetic)?;
        Ok(())
    };
    if reverse {
        for index in (0..topology.iterations().len()).rev() {
            visit_iteration(index)?;
        }
    } else {
        for index in 0..topology.iterations().len() {
            visit_iteration(index)?;
        }
    }
    let recursive_authorities = u64_from(
        recursive_origins
            .iter()
            .filter(|&&count| count != 0)
            .count(),
    )?;
    let owners = u64_from(definition_count)?;
    let concrete_edges = direct_edges
        .checked_add(candidate_edges)
        .ok_or_else(arithmetic)?;
    let cross_relations = concrete_edges
        .checked_add(open_dependencies)
        .ok_or_else(arithmetic)?;

    let traversal_catalogue_union = definitions
        .iter()
        .filter(|row| row.traversal_active)
        .try_fold(0u64, |sum, row| {
            sum.checked_add(row.origin_catalogue).ok_or_else(arithmetic)
        })?;
    let ordinary_catalogue_union = definitions
        .iter()
        .filter(|row| row.ordinary_active)
        .try_fold(0u64, |sum, row| {
            sum.checked_add(row.origin_catalogue).ok_or_else(arithmetic)
        })?;

    let user_parameters = module.definitions.values().try_fold(0u64, |sum, value| {
        sum.checked_add(definition_arity(value.kind, value.user_parameter_count))
            .ok_or_else(arithmetic)
    })?;
    let [imports, units] = acquired.extents.source_context.unwrap_or([0, 0]);
    let source = SourceInput {
        mode: match acquired.mode {
            #[cfg(test)]
            PrivateI2paSourceModeV1::Fixture(_) => SourceMode::Fixture,
            PrivateI2paSourceModeV1::Production => SourceMode::Production,
        },
        source_records: u64_from(acquired.extents.source_records)?,
        imports: u64_from(imports)?,
        units: u64_from(units)?,
        required_definitions: u64_from(module.source_definition_authority_required.len())?,
        semantic_objects: u64_from(module.callable_signatures.objects.len())?,
        protocol_entries: u64_from(module.callable_signatures.entries.len())?,
        semantic_links: u64_from(semantic_links)?,
        user_parameters,
        topology_constructions: u64_from(acquired.extents.fresh[3])?,
        topology_capture_paths: u64_from(acquired.extents.fresh[9])?,
        noncurrent_occurrence_paths: noncurrent_paths,
        occurrence_weighted_capture_paths: weighted_captures,
    };
    let a = AInputs {
        traversal_invocations: u64_from(topology.traversal_invocations().len())?,
        traversal_catalogue_union,
        ordinary_invocations: u64_from(
            uses.iter()
                .filter(|value| matches!(value.key(), UseKey::Ordinary { .. }))
                .count(),
        )?,
        ordinary_catalogue_union,
    };
    let lookup = LookupInput {
        construction_relations: noncurrent_paths,
        recursive_authorities,
    };
    let index = IndexInput {
        direct_edges,
        candidate_edges,
        open_edges: open_dependencies,
        cross_relations,
    };
    let d = DScalars {
        topology_owners: owners,
        concrete_edges,
        open_dependencies,
        iterations: iteration_paths,
        sccs: owners, // s<=O; source-only conservative choice.
        has_protocol_uses: prospective_uses != 0,
        lookup,
        prospective_uses,
        index,
    };
    let v4_calls_and_traversals = call_paths
        .checked_add(u64_from(topology.traversal_invocations().len())?)
        .ok_or_else(arithmetic)?;
    let terminal = TerminalInput {
        native_direct_edges: direct_edges,
        native_candidate_edges: candidate_edges,
        v4_call_paths_and_traversals: v4_calls_and_traversals,
        v4_candidate_slots: candidate_edges,
        v4_iteration_paths: iteration_paths,
        v4_construction_paths: noncurrent_paths,
        v4_sccs: u64_from(acquired.extents.fresh[8])?,
        v4_scc_members: u64_from(acquired.extents.fresh[11])?,
        v4_max_ordinary_candidates: ordinary_max,
    };
    Ok(Catalogue {
        source,
        definitions,
        a,
        uses,
        direct_keys,
        direct,
        d,
        terminal,
        original_v4: acquired
            .extents
            .old
            .as_ref()
            .map(resident_fields)
            .transpose()?,
        fresh_v4: resident_fields(&acquired.extents.fresh)?,
        fixture_ordinals: u64_from(acquired.extents.fixture_ordinals)?,
        retained_scratch_bytes: 0,
    })
}

fn keyed_equal<T: PartialEq>(
    left_keys: &[T],
    left_values: &[DirectInput],
    right_keys: &[T],
    right_values: &[DirectInput],
) -> bool {
    left_keys.len() == left_values.len()
        && right_keys.len() == right_values.len()
        && left_keys.len() == right_keys.len()
        && left_keys.iter().enumerate().all(|(index, key)| {
            // Equal lengths and unique reverse matches do not by themselves
            // prevent two forward rows from reusing the same reverse row.
            if left_keys[..index].contains(key) {
                return false;
            }
            let mut matches = right_keys
                .iter()
                .enumerate()
                .filter(|(_, candidate)| *candidate == key);
            matches.next().is_some_and(|(right, _)| {
                matches.next().is_none() && left_values[index] == right_values[right]
            })
        })
}

fn check_reverse_requery(forward: &Catalogue, reverse: &Catalogue) -> Result<(), Error> {
    let scalar_equal = forward.source == reverse.source
        && forward.definitions == reverse.definitions
        && forward.a == reverse.a
        && forward.d == reverse.d
        && forward.terminal == reverse.terminal
        && forward.original_v4 == reverse.original_v4
        && forward.fresh_v4 == reverse.fresh_v4
        && forward.fixture_ordinals == reverse.fixture_ordinals;
    let direct_equal = keyed_equal(
        &forward.direct_keys,
        &forward.direct,
        &reverse.direct_keys,
        &reverse.direct,
    );
    let uses_equal = forward.uses.len() == reverse.uses.len()
        && forward.uses.iter().enumerate().all(|(index, value)| {
            if forward.uses[..index]
                .iter()
                .any(|prior| prior.key() == value.key())
            {
                return false;
            }
            let mut matches = reverse
                .uses
                .iter()
                .filter(|candidate| candidate.key() == value.key());
            matches
                .next()
                .is_some_and(|candidate| matches.next().is_none() && candidate == value)
        });
    if scalar_equal && direct_equal && uses_equal {
        Ok(())
    } else {
        Err(Error::ExtentMismatch)
    }
}

#[test]
fn i2pa_complete_direct_requery_requires_bijection_not_equal_lengths() {
    let low = DirectInput {
        profile_arity: 1,
        arguments: 1,
        inherited_current: 0,
        max_product_width: 2,
    };
    let high = DirectInput {
        profile_arity: 3,
        arguments: 3,
        ..low
    };
    assert!(keyed_equal(&[0, 1], &[low, high], &[1, 0], &[high, low]));
    assert!(!keyed_equal(&[0, 0], &[low, low], &[0, 1], &[low, high]));
    assert!(!keyed_equal(&[0, 1], &[low, high], &[0, 0], &[low, low]));
    assert!(!keyed_equal(&[0, 0], &[low, low], &[0, 0], &[low, low]));
    assert!(!keyed_equal(&[0, 1], &[low, high], &[0, 1], &[low, low]));
    assert!(!keyed_equal(&[0, 1], &[low], &[0, 1], &[low, high]));
    assert!(keyed_equal::<u8>(&[], &[], &[], &[]));
    // The omitted row matters numerically; unchanged list length can lower D.
    let bundle =
        |v: DirectInput| 14 + 3 * v.profile_arity + 3 * v.arguments + 2 * v.inherited_current;
    assert_eq!(bundle(low) + bundle(high), 52);
    assert_eq!(2 * bundle(low), 40);
}

#[test]
fn i2pa_complete_requery_work_includes_forward_uniqueness() {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::generated_owner_chain_fixture;
    let module = generated_owner_chain_fixture(true);
    let mode = PrivateI2paSourceModeV1::Fixture([(DefId::new(0), 1)].into_iter().collect());
    let observer = AuthorityObservationV1::disabled();
    let acquired = super::super::acquire(
        &module,
        None,
        &mode,
        &observer,
        Allowance {
            scratch_bytes: 8 * 1024 * 1024,
        },
    )
    .unwrap();
    let n = acquired.extents.fresh[14];
    let o = module.definitions.len();
    let uses = 2 * n;
    assert_eq!(
        comparison_work_bound(&acquired).unwrap(),
        o + 2 * n * n + 2 * uses * uses + uses * o
    );
}

/// Read the bounded forward catalogue. `check` can later requery the same
/// source relationships in reverse scan order before this feeds the evaluator.
pub(super) fn read_unchecked(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
) -> Result<Catalogue, Error> {
    let retained_scratch_bytes = scan_storage_bound(acquired)?;
    if retained_scratch_bytes > allowance.scratch_bytes {
        return Err(Error::ScratchAllowance);
    }
    operation(observer, scan_work_bound(acquired)?)?;
    let mut forward = scan(acquired, false)?;
    forward.retained_scratch_bytes = retained_scratch_bytes;
    Ok(forward)
}

/// Late source/extents and reverse-ordered relationship requery. The caller
/// may deliberately mutate the unchecked catalogue in a negative test.
pub(super) fn check(
    catalogue: &Catalogue,
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
) -> Result<(), Error> {
    acquired.check_extents(observer)?;
    let reverse_bytes = scan_storage_bound(acquired)?;
    if add(catalogue.retained_scratch_bytes, reverse_bytes)? > allowance.scratch_bytes {
        return Err(Error::ScratchAllowance);
    }
    operation(
        observer,
        add(scan_work_bound(acquired)?, comparison_work_bound(acquired)?)?,
    )?;
    let reverse = scan(acquired, true)?;
    check_reverse_requery(catalogue, &reverse)?;
    drop(reverse);
    Ok(())
}

#[cfg(test)]
pub(super) fn read_checked(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
) -> Result<Catalogue, Error> {
    let catalogue = read_unchecked(acquired, observer, allowance)?;
    check(&catalogue, acquired, observer, allowance)?;
    Ok(catalogue)
}

impl Catalogue {
    fn use_inputs(&self) -> Result<Vec<ProtocolUseInput<'_>>, Error> {
        let mut result = reserve(self.uses.len())?;
        result.extend(self.uses.iter().map(OwnedUse::input));
        Ok(result)
    }

    fn input<'a>(&'a self, use_inputs: &'a [ProtocolUseInput<'a>]) -> ReservationInput<'a> {
        let d = DInput {
            topology_owners: self.d.topology_owners,
            concrete_edges: self.d.concrete_edges,
            open_dependencies: self.d.open_dependencies,
            iterations: self.d.iterations,
            sccs: self.d.sccs,
            has_protocol_uses: self.d.has_protocol_uses,
            direct: &self.direct,
            lookup: self.d.lookup,
            prospective_uses: self.d.prospective_uses,
            index: self.d.index,
        };
        ReservationInput {
            source: self.source,
            definitions: &self.definitions,
            a: self.a,
            c_uses: use_inputs,
            d,
            terminal: self.terminal,
            original_v4: self.original_v4,
            fresh_v4: self.fresh_v4,
            fixture_ordinals: self.fixture_ordinals,
        }
    }

    /// Build the evaluator's borrowed C-use view only after any reverse scan has
    /// been dropped. Its capacity is checked before allocation.
    pub(super) fn evaluate(
        &self,
        observer: &AuthorityObservationV1,
        allowance: Allowance,
    ) -> Result<Evaluation, Error> {
        self.evaluate_selected(EntryDerivationModeV1::Baseline, observer, allowance)
    }

    pub(super) fn evaluate_selected(
        &self,
        mode: EntryDerivationModeV1,
        observer: &AuthorityObservationV1,
        allowance: Allowance,
    ) -> Result<Evaluation, Error> {
        let profile = match mode {
            EntryDerivationModeV1::Baseline => reservation_interval::DerivationProfile::Baseline,
            EntryDerivationModeV1::EntryV1 => reservation_interval::DerivationProfile::EntryV1,
        };
        let view_bytes = self
            .uses
            .len()
            .checked_mul(size_of::<ProtocolUseInput<'_>>())
            .ok_or_else(arithmetic)?;
        if add(self.retained_scratch_bytes, view_bytes)? > allowance.scratch_bytes {
            return Err(Error::ScratchAllowance);
        }
        operation(observer, add(self.uses.len(), 1)?)?;
        let use_inputs = self.use_inputs()?;
        let input = self.input(&use_inputs);
        // The evaluator publishes its complete retained-output/scratch and work
        // bounds.  Check their coexistence with this catalogue and its borrowed
        // use-view before the first evaluator allocation or loop.
        let o = self.definitions.len();
        let n = self
            .direct
            .len()
            .checked_add(self.uses.len())
            .ok_or_else(arithmetic)?;
        let bound_query_work = add_many([
            16,
            mul(o, o)?,
            mul(n, o)?,
            mul(8, self.uses.len())?, // evaluator shape-count passes
        ])?;
        operation(observer, bound_query_work)?;
        let _named_values =
            reservation_interval::named_value_count(&input).map_err(evaluator_error)?;
        let evaluator_scratch = usize::try_from(
            reservation_interval::scratch_bytes_bound(&input).map_err(evaluator_error)?,
        )
        .map_err(|_| Error::Arithmetic)?;
        let combined = add(
            add(self.retained_scratch_bytes, view_bytes)?,
            evaluator_scratch,
        )?;
        if combined > allowance.scratch_bytes {
            return Err(Error::ScratchAllowance);
        }
        let evaluator_work = usize::try_from(
            reservation_interval::selected_evaluation_work_bound(&input, profile)
                .map_err(evaluator_error)?,
        )
        .map_err(|_| Error::Arithmetic)?;
        operation(observer, evaluator_work)?;
        reservation_interval::evaluate_selected(&input, profile).map_err(evaluator_error)
    }

    /// Diagnostic only: call after the protected interval. Its JSON allocation
    /// is deliberately outside the observed reservation.
    #[cfg(test)]
    pub(super) fn oracle_json(&self, evaluation: &Evaluation) -> Result<String, Error> {
        let use_inputs = self.use_inputs()?;
        Ok(reservation_interval::oracle_json(
            &self.input(&use_inputs),
            evaluation,
        ))
    }

    /// Diagnostic export paired with an explicitly selected evaluator profile.
    /// The caller must pass the same mode used by `evaluate_selected`.
    #[cfg(test)]
    pub(super) fn oracle_json_selected(
        &self,
        mode: EntryDerivationModeV1,
        evaluation: &Evaluation,
    ) -> Result<String, Error> {
        let profile = match mode {
            EntryDerivationModeV1::Baseline => reservation_interval::DerivationProfile::Baseline,
            EntryDerivationModeV1::EntryV1 => reservation_interval::DerivationProfile::EntryV1,
        };
        let use_inputs = self.use_inputs()?;
        Ok(reservation_interval::oracle_json_selected(
            &self.input(&use_inputs),
            evaluation,
            profile,
        ))
    }

    pub(super) fn reservation_value(evaluation: &Evaluation) -> Result<u64, Error> {
        Ok(evaluation.interval)
    }

    #[cfg(test)]
    pub(super) fn duplicate_forward_row_for_test(&mut self, direct: bool) -> bool {
        if direct {
            if self.direct_keys.len() < 2
                || self.direct.len() < 2
                || self.direct_keys[0] == self.direct_keys[1]
            {
                return false;
            }
            self.direct_keys[1] = self.direct_keys[0];
            self.direct[1] = self.direct[0];
        } else {
            if self.uses.len() < 2
                || self.uses[0].key() == self.uses[1].key()
                || self.uses[0].input() != self.uses[1].input()
            {
                return false;
            }
            // Equal payloads allow a zero-allocation duplicate/omit mutation.
            let duplicate = self.uses[0].key();
            match &mut self.uses[1] {
                OwnedUse::Open { key } | OwnedUse::Closed { key, .. } => *key = duplicate,
            }
        }
        true
    }

    #[cfg(test)]
    pub(super) fn swap_origin_catalogues_for_test(&mut self, left: DefId, right: DefId) -> bool {
        if left == right
            || left.index() >= self.definitions.len()
            || right.index() >= self.definitions.len()
        {
            return false;
        }
        let (low, high) = if left.index() < right.index() {
            (left.index(), right.index())
        } else {
            (right.index(), left.index())
        };
        let (prefix, suffix) = self.definitions.split_at_mut(high);
        let low_row = &mut prefix[low];
        let high_row = &mut suffix[0];
        if u64::try_from(low).ok() != Some(low_row.key)
            || u64::try_from(high).ok() != Some(high_row.key)
            || low_row.origin_catalogue == 0
            || high_row.origin_catalogue == 0
            || low_row.origin_catalogue == high_row.origin_catalogue
        {
            return false;
        }
        std::mem::swap(
            &mut low_row.origin_catalogue,
            &mut high_row.origin_catalogue,
        );
        true
    }
}
