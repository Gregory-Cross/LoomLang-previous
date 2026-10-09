//! Bounded source-derived reservation catalogue with a separate V4 terminal join.
//!
//! Native rows come from the source and checked B12 seeds; V4 remains an
//! independent comparison input. I1 and I2B A/B/C/D products are not inputs.

use super::super::super::{
    AuthorityObservationV1, AuthorityWorkV1, EntryDerivationModeV1, PrivateI2paSourceModeV1,
};
use super::super::{Acquired, Allowance, Error, add, operation, reserve};
use super::reservation_interval::{
    self, AInputs, DInput, DefinitionInput, DirectInput, Evaluation, IndexInput, InputError,
    LookupInput, ProtocolArmInput, ProtocolUseInput, ReservationInput, SourceInput, SourceMode,
    TerminalInput, TransportInput, V4ResidentFields,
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

#[path = "i2p_c4_source_catalogue.rs"]
mod source_catalogue;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DirectKind {
    ApplyStatic,
    TailDefinition,
    TailSelf,
    CurrentClosure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct DirectKey {
    owner: DefId,
    node: MonoCatId,
    path_ordinal: usize,
    kind: DirectKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    Potential {
        key: UseKey,
        owner: DefId,
        node: MonoCatId,
        path_ordinal: usize,
    },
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
            Self::Open { key } | Self::Closed { key, .. } | Self::Potential { key, .. } => *key,
        }
    }

    fn input<'a>(&'a self, catalogue: &'a Catalogue) -> Result<ProtocolUseInput<'a>, Error> {
        Ok(match self {
            Self::Open { .. } => ProtocolUseInput::Open,
            Self::Closed { arms, .. } => ProtocolUseInput::Closed { arms },
            Self::Potential { owner, .. } => {
                let start = *catalogue
                    .potential_offsets
                    .get(owner.index())
                    .ok_or(Error::ExtentMismatch)?;
                let end = *catalogue
                    .potential_offsets
                    .get(add(owner.index(), 1)?)
                    .ok_or(Error::ExtentMismatch)?;
                let arms = catalogue
                    .potential_arms
                    .get(start..end)
                    .ok_or(Error::ExtentMismatch)?;
                ProtocolUseInput::Potential {
                    owner: u64_from(owner.index())?,
                    arms,
                }
            }
        })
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

/// Exact stored row and arm populations measured before catalogue allocation.
/// Ordinary counts are weighted by structural occurrence; traversal counts are
/// per stored invocation. The work fields are bounds derived from those actual
/// populations, not target capacities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Population {
    direct: usize,
    ordinary_open: usize,
    ordinary_closed: usize,
    ordinary_arms: usize,
    traversal_open: usize,
    traversal_closed: usize,
    traversal_arms: usize,
    arm_validation_work: usize,
    traversal_correspondence_work: usize,
}

impl Population {
    fn uses(self) -> Result<usize, Error> {
        add_many([
            self.ordinary_open,
            self.ordinary_closed,
            self.traversal_open,
            self.traversal_closed,
        ])
    }

    fn arms(self) -> Result<usize, Error> {
        add(self.ordinary_arms, self.traversal_arms)
    }

    fn counts(self) -> PopulationCounts {
        PopulationCounts {
            direct: self.direct,
            ordinary_open: self.ordinary_open,
            ordinary_closed: self.ordinary_closed,
            ordinary_arms: self.ordinary_arms,
            traversal_open: self.traversal_open,
            traversal_closed: self.traversal_closed,
            traversal_arms: self.traversal_arms,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PopulationCounts {
    direct: usize,
    ordinary_open: usize,
    ordinary_closed: usize,
    ordinary_arms: usize,
    traversal_open: usize,
    traversal_closed: usize,
    traversal_arms: usize,
}

impl PopulationCounts {
    fn add_bounded(slot: &mut usize, amount: usize, expected: usize) -> Result<(), Error> {
        let next = add(*slot, amount)?;
        if next > expected {
            return Err(Error::ExtentMismatch);
        }
        *slot = next;
        Ok(())
    }

    fn direct(&mut self, expected: Population) -> Result<(), Error> {
        Self::add_bounded(&mut self.direct, 1, expected.direct)
    }

    fn ordinary(&mut self, expected: Population, closed_arms: Option<usize>) -> Result<(), Error> {
        match closed_arms {
            None => Self::add_bounded(&mut self.ordinary_open, 1, expected.ordinary_open),
            Some(arms) => {
                Self::add_bounded(&mut self.ordinary_closed, 1, expected.ordinary_closed)?;
                Self::add_bounded(&mut self.ordinary_arms, arms, expected.ordinary_arms)
            }
        }
    }

    fn traversal(&mut self, expected: Population, closed_arms: Option<usize>) -> Result<(), Error> {
        match closed_arms {
            None => Self::add_bounded(&mut self.traversal_open, 1, expected.traversal_open),
            Some(arms) => {
                Self::add_bounded(&mut self.traversal_closed, 1, expected.traversal_closed)?;
                Self::add_bounded(&mut self.traversal_arms, arms, expected.traversal_arms)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Catalogue {
    source_bounds: Option<source_catalogue::Bounds>,
    source_constructions: Vec<source_catalogue::Construction>,
    potential_offsets: Vec<usize>,
    potential_arms: Vec<ProtocolArmInput>,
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
    population: Population,
    /// Conservative payload bound that remains live while the evaluator runs.
    // Existing catalogue byte scope. Census arrays and checked weights have
    // separate logical-record admission; they do not narrow this allowance.
    retained_scratch_bytes: usize,
    meta_prefix: Option<super::hmeta_wire::RetainedMetaPrefixV1>,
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
        InputError::AmplifyingFanoutsExceedExtent(_) | InputError::InvalidPotential(_) => {
            Error::ExtentMismatch
        }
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

/// Work needed to read all top-level stored population descriptors. This is
/// charged before classification, so malformed prefixes cannot consume
/// unbounded unaccounted measurement work. Candidate/path payloads are not
/// traversed here: their stored lengths are read before validity is assumed.
fn measurement_work_bound(acquired: &Acquired<'_>) -> Result<usize, Error> {
    let topology = acquired
        .module
        .callable_topology
        .as_ref()
        .ok_or(Error::ExtentMismatch)?;
    add_many([
        16,
        mul(8, topology.call_sites().len())?,
        mul(4, topology.traversal_invocations().len())?,
    ])
}

fn measure_ordinary_population(
    measured: &mut Population,
    occurrences: usize,
    closed_candidates: Option<usize>,
) -> Result<(), Error> {
    match closed_candidates {
        None => measured.ordinary_open = add(measured.ordinary_open, occurrences)?,
        Some(candidates) => {
            // The stored extent is weighted before checked_arms assumes the
            // list is nonempty, in range or unique.
            measured.ordinary_closed = add(measured.ordinary_closed, occurrences)?;
            measured.ordinary_arms = add(measured.ordinary_arms, mul(occurrences, candidates)?)?;
            measured.arm_validation_work = add(
                measured.arm_validation_work,
                mul(occurrences, mul(candidates, candidates)?)?,
            )?;
        }
    }
    Ok(())
}

fn measure_population(acquired: &Acquired<'_>) -> Result<Population, Error> {
    let module = acquired.module;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(Error::ExtentMismatch)?;
    let mut measured = Population::default();
    for call in topology.call_sites().values() {
        let paths = topology
            .structural_occurrences()
            .at(call.owner_definition, call.node)
            .filter(|paths| !paths.is_empty())
            .ok_or(Error::ExtentMismatch)?;
        let occurrences = paths.len();
        if classify_direct(module, call.owner_definition, call.node, &call.edge)?.is_some() {
            measured.direct = add(measured.direct, occurrences)?;
            continue;
        }
        let CallableEdge::Indirect {
            closed_candidates, ..
        } = &call.edge
        else {
            return Err(Error::ExtentMismatch);
        };
        measure_ordinary_population(
            &mut measured,
            occurrences,
            closed_candidates
                .as_ref()
                .map(|candidates| candidates.len()),
        )?;
    }
    for invocation in topology.traversal_invocations() {
        match &invocation.candidates {
            CallableCandidateKnowledge::Open => {
                measured.traversal_open = add(measured.traversal_open, 1)?
            }
            CallableCandidateKnowledge::Closed { candidates } => {
                // As above, stored length precedes ordinal/key validation.
                measured.traversal_closed = add(measured.traversal_closed, 1)?;
                measured.traversal_arms = add(measured.traversal_arms, candidates.len())?;
                measured.arm_validation_work = add(
                    measured.arm_validation_work,
                    mul(candidates.len(), candidates.len())?,
                )?;
            }
        }
    }
    measured.traversal_correspondence_work = mul(
        topology.traversal_invocations().len(),
        add(acquired.extents.fresh[14], acquired.extents.fresh[13])?,
    )?;
    Ok(measured)
}

fn measured_population(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
) -> Result<Population, Error> {
    // Even a missing topology is an observed attempted measurement.
    operation(observer, 1)?;
    operation(observer, measurement_work_bound(acquired)?)?;
    measure_population(acquired)
}

/// Conservative payload retained by one catalogue scan, parameterized by the
/// actual measured populations. Overflow is rejection, never saturation.
fn scan_storage_bound(acquired: &Acquired<'_>, population: Population) -> Result<usize, Error> {
    let o = acquired.module.definitions.len();
    add_many([
        size_of::<Catalogue>(),
        mul(o, size_of::<DefinitionInput>())?,
        mul(o, size_of::<u64>())?, // recursive-origin counts by DefId
        // C3's borrowed non-current construction view reserves at most one
        // entry per stored construction; CurrentClosure entries are omitted.
        mul(
            acquired.extents.fresh[3],
            size_of::<WeightedConstruction<'_>>(),
        )?,
        mul(population.direct, size_of::<DirectKey>())?,
        mul(population.direct, size_of::<DirectInput>())?,
        mul(population.uses()?, size_of::<OwnedUse>())?,
        mul(population.arms()?, size_of::<ProtocolArmInput>())?,
    ])
}

fn scan_work_bound(acquired: &Acquired<'_>, population: Population) -> Result<usize, Error> {
    let o = acquired.module.definitions.len();
    let n = acquired.extents.fresh[14];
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
    // Measurement preserves each stored list length, including invalid lists,
    // and weights ordinary lists by actual structural occurrence multiplicity.
    let arm_validation = population.arm_validation_work;
    let traversal_correspondence = population.traversal_correspondence_work;
    add_many([
        32,
        64, // C2/N1 tuple reads, checked usize/u64 conversions and field writes
        // Row initialization, recursive-count initialization, K<=c validation,
        // recursive fold, both active-universe folds and user-parameter fold.
        mul(7, o)?,
        objects,
        protocols,
        topology_sites,
        mul(2, n)?,
        population.direct,
        population.uses()?,
        population.arms()?,
        mul(32, n)?, // bounded zero-output witness queries, <=32 per fanout key
        arm_validation,
        traversal_correspondence,
    ])
}

fn comparison_work_bound(definition_count: usize, population: Population) -> Result<usize, Error> {
    let uses = population.uses()?;
    let direct_index = mul(
        2,
        reservation_interval::index_sort_work_bound(population.direct, 4).ok_or_else(arithmetic)?,
    )?;
    let use_index = mul(
        2,
        reservation_interval::index_sort_work_bound(uses, 4).ok_or_else(arithmetic)?,
    )?;
    add_many([
        // Source(14), A(4), D(13), terminal(9), optional original(1+14),
        // fresh(14), fixture(1), population(9): 79 scalar fields, plus
        // aggregate/slice-length/discriminant checks. Do not treat an entire
        // aggregate equality as one scalar operation.
        128,
        22,                         // C2/N1 tuple and all three B12 kind scalars
        mul(18, definition_count)?, // complete row equality, including both T fields
        direct_index,
        use_index,
        // Outside heapsort: construct both indexes, check uniqueness on both,
        // merge keys, and compare each complete matched value. These constants
        // count worst-case scalar key/value fields plus iterator bookkeeping.
        mul(64, population.direct)?,
        mul(64, uses)?,
        mul(2, population.arms()?)?, // ordered matched-arm equality
    ])
}

#[test]
fn i2pa_complete_reader_work_names_both_construction_passes() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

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
        &hmeta_profile,
    )
    .unwrap();
    let population = measure_population(&acquired).unwrap();
    let before = scan_work_bound(&acquired, population).unwrap();
    // This is an arithmetic-dependence control, not a valid changed topology.
    // The mutated extents never reach scan(), checking or authorization.
    acquired.extents.fresh[3] += 1;
    assert_eq!(scan_work_bound(&acquired, population).unwrap(), before + 2);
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

#[derive(Clone, Copy)]
struct WeightedConstruction<'a> {
    construction: &'a CallableConstruction,
    paths: u64,
}

fn scan_construction_pass<'a>(
    module: &MonoCatModule,
    topology: &CallableTopology,
    rows: &mut [DefinitionInput],
    recursive_origins: &mut [u64],
    weighted: &mut Vec<WeightedConstruction<'a>>,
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

        // Reuse this pass's validated occurrence count. C3's merge performs
        // no additional occurrence-map lookup or path walk.
        weighted.push(WeightedConstruction {
            construction,
            paths: count,
        });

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

/// C3 work is separate from the unchanged V4 scan allowance. All lengths
/// below are stored descriptors: no census, seed or construction walk occurs
/// while obtaining this bound. Both scan orders receive the same precharge.
fn c3_scan_work_bound(acquired: &Acquired<'_>) -> Result<usize, Error> {
    let census = acquired.b12.as_ref().ok_or(Error::ExtentMismatch)?;
    let constructions = acquired.extents.fresh[3];
    add_many([
        64, // route/length checks and the three extra source scalar conversions
        mul(64, acquired.module.definitions.len())?, // shadows, K reset and folds
        mul(128, constructions)?, // borrowed weighted view and merge; no new lookup
        mul(128, census.retained.seeds.len())?, // ordering checks and T reductions
        // Explicit heapsort's scalar comparisons/sift/swap steps are charged
        // as operations too; Ordering below separately prices canonical order.
        reservation_interval::index_sort_work_bound(constructions, 2).ok_or_else(arithmetic)?,
    ])
}

fn precharge_c3_scan(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    operation(observer, c3_scan_work_bound(acquired)?)?;
    // The observer interprets Ordering's amount as a collection length. Pass
    // the stored construction upper bound, never an already normalized cost.
    observer
        .charge(AuthorityWorkV1::Ordering, acquired.extents.fresh[3])
        .map_err(|error| Error::Observed(super::super::observed_i2pa_error(observer, error.into())))
}

fn shadow_local_marginals(
    acquired: &Acquired<'_>,
    definitions: &[DefinitionInput],
) -> Result<(), Error> {
    let census = acquired.b12.as_ref().ok_or(Error::ExtentMismatch)?;
    let structural = acquired.extents.transport.b12_kinds != [0, 0, 0];
    let expected = if structural { definitions.len() } else { 0 };
    if census.local.len() != expected
        || census.helpers.len() != expected
        || census.retained.current.len() != expected
        || census.retained.ord.len() != expected
        || census.retained.trav.len() != expected
    {
        return Err(Error::ExtentMismatch);
    }
    for (owner, value) in definitions.iter().enumerate() {
        let (local, helpers, current) = if structural {
            (
                census.local[owner],
                census.helpers[owner],
                census.retained.current[owner],
            )
        } else {
            (0, 0, 0)
        };
        // This runs before add_current_origin_universes, so origin_catalogue
        // is exactly L, without CurrentClosure or transported contributions.
        if value.origin_catalogue != u64_from(local)?
            || value.noncurrent_constructions != u64_from(helpers)?
            || value.current_closures != u64_from(current)?
        {
            return Err(Error::ExtentMismatch);
        }
    }
    Ok(())
}

fn construction_group(value: &CallableConstruction) -> (DefId, DefId) {
    (value.owner_definition, value.helper_definition)
}

fn seed_group(value: &crate::compiler::source_entry_transport::TransportSeedV1) -> (DefId, DefId) {
    (value.dest_owner, value.helper)
}

fn seed_origin(
    value: &crate::compiler::source_entry_transport::TransportSeedV1,
) -> (DefId, MonoCatId) {
    (value.origin_owner, value.origin_node)
}

fn finish_weight_cell(
    definitions: &mut [DefinitionInput],
    owner: DefId,
    helper: DefId,
    local: u64,
    distinct: u64,
    seeds: u64,
) -> Result<(), Error> {
    row(definitions, helper)?;
    let target = row_mut(definitions, owner)?;
    let current = if owner == helper && target.current_closures != 0 {
        target.noncurrent_constructions
    } else {
        0
    };
    // A-2 is a producer-closure diagnostic, not a new transport policy.
    if current != 0 && distinct != 0 {
        return Err(Error::ExtentMismatch);
    }
    target.origin_catalogue = target
        .origin_catalogue
        .checked_add(distinct)
        .ok_or_else(arithmetic)?;
    target.transported_distinct = target
        .transported_distinct
        .checked_add(distinct)
        .ok_or_else(arithmetic)?;
    target.transported_seeds = target
        .transported_seeds
        .checked_add(seeds)
        .ok_or_else(arithmetic)?;
    let cell = local
        .checked_add(current)
        .and_then(|value| value.checked_add(distinct))
        .ok_or_else(arithmetic)?;
    target.max_origin_list = target.max_origin_list.max(cell);
    Ok(())
}

/// Ascending merge: each cursor advances once per stored item. Equal residual
/// origins within one destination/helper group contribute once to T_dist.
fn merge_weights_forward(
    definitions: &mut [DefinitionInput],
    local: &[WeightedConstruction<'_>],
    seeds: &[crate::compiler::source_entry_transport::TransportSeedV1],
) -> Result<(), Error> {
    let (mut left, mut right) = (0usize, 0usize);
    while left < local.len() || right < seeds.len() {
        let group = match (local.get(left), seeds.get(right)) {
            (Some(value), Some(seed)) => {
                construction_group(value.construction).min(seed_group(seed))
            }
            (Some(value), None) => construction_group(value.construction),
            (None, Some(seed)) => seed_group(seed),
            (None, None) => unreachable!(),
        };
        let mut local_weight = 0u64;
        while left < local.len() && construction_group(local[left].construction) == group {
            local_weight = local_weight
                .checked_add(local[left].paths)
                .ok_or_else(arithmetic)?;
            left += 1;
        }
        let (mut distinct, mut seed_count) = (0u64, 0u64);
        let mut previous = None;
        while right < seeds.len() && seed_group(&seeds[right]) == group {
            let seed = &seeds[right];
            // A-1: the checked residual's owner differs from its destination.
            if seed.origin_owner == seed.dest_owner {
                return Err(Error::ExtentMismatch);
            }
            let origin = seed_origin(seed);
            if previous != Some(origin) {
                distinct = distinct.checked_add(1).ok_or_else(arithmetic)?;
                previous = Some(origin);
            }
            seed_count = seed_count.checked_add(1).ok_or_else(arithmetic)?;
            right += 1;
        }
        finish_weight_cell(
            definitions,
            group.0,
            group.1,
            local_weight,
            distinct,
            seed_count,
        )?;
    }
    Ok(())
}

/// Independently written descending merge: remaining lengths are exclusive
/// upper cursors and subtraction precedes every access. No forward reduction,
/// grouped result or catalogue weight is reused by the reverse scan.
fn merge_weights_reverse(
    definitions: &mut [DefinitionInput],
    local: &[WeightedConstruction<'_>],
    seeds: &[crate::compiler::source_entry_transport::TransportSeedV1],
) -> Result<(), Error> {
    let mut local_end = local.len();
    let mut seed_end = seeds.len();
    while local_end != 0 || seed_end != 0 {
        let group = if local_end == 0 {
            seed_group(&seeds[seed_end - 1])
        } else if seed_end == 0 {
            construction_group(local[local_end - 1].construction)
        } else {
            construction_group(local[local_end - 1].construction)
                .max(seed_group(&seeds[seed_end - 1]))
        };
        let mut local_weight = 0u64;
        while local_end != 0 && construction_group(local[local_end - 1].construction) == group {
            local_end -= 1;
            let weight = local[local_end].paths;
            local_weight = local_weight.checked_add(weight).ok_or_else(arithmetic)?;
        }
        let mut distinct = 0u64;
        let mut count = 0u64;
        let mut later_origin = None;
        while seed_end != 0 && seed_group(&seeds[seed_end - 1]) == group {
            seed_end -= 1;
            let seed = &seeds[seed_end];
            if seed.dest_owner == seed.origin_owner {
                return Err(Error::ExtentMismatch);
            }
            let origin = (seed.origin_owner, seed.origin_node);
            if later_origin != Some(origin) {
                distinct = distinct.checked_add(1).ok_or_else(arithmetic)?;
                later_origin = Some(origin);
            }
            count = count.checked_add(1).ok_or_else(arithmetic)?;
        }
        finish_weight_cell(definitions, group.0, group.1, local_weight, distinct, count)?;
    }
    Ok(())
}

fn apply_c3_weights(
    acquired: &Acquired<'_>,
    definitions: &mut [DefinitionInput],
    local: &mut [WeightedConstruction<'_>],
    reverse: bool,
) -> Result<(), Error> {
    let census = acquired.b12.as_ref().ok_or(Error::ExtentMismatch)?;
    let seeds = &census.retained.seeds;
    // P4 establishes complete seed tuples; this cheap prefix-order check keeps
    // the catalogue's grouped reductions fail-closed on a corrupted census.
    if seeds.windows(2).any(|pair| {
        (seed_group(&pair[0]), seed_origin(&pair[0]))
            > (seed_group(&pair[1]), seed_origin(&pair[1]))
    }) {
        return Err(Error::ExtentMismatch);
    }
    for value in definitions.iter_mut() {
        // Seed-only or current-only owners still receive the C(d,d) cell.
        value.max_origin_list = if value.current_closures != 0 {
            value.noncurrent_constructions
        } else {
            0
        };
    }
    reservation_interval::sort_index_by_key(local, |value| construction_group(value.construction));
    if reverse {
        merge_weights_reverse(definitions, local, seeds)?;
    } else {
        merge_weights_forward(definitions, local, seeds)?;
    }
    // A-3 is checked after both local and transported cells have been merged.
    if definitions
        .iter()
        .any(|value| value.max_origin_list > value.origin_catalogue)
    {
        return Err(Error::ExtentMismatch);
    }
    Ok(())
}

fn shadow_use_census(
    acquired: &Acquired<'_>,
    definitions: &[DefinitionInput],
    a: AInputs,
) -> Result<(), Error> {
    let census = acquired.b12.as_ref().ok_or(Error::ExtentMismatch)?;
    let structural = acquired.extents.transport.b12_kinds != [0, 0, 0];
    let (mut ordinary, mut traversal) = (0usize, 0usize);
    for (owner, value) in definitions.iter().enumerate() {
        let (ord, trav) = if structural {
            (census.retained.ord[owner], census.retained.trav[owner])
        } else {
            (0, 0)
        };
        if value.traversal_active != (trav != 0) || value.ordinary_active != (ord != 0 || trav != 0)
        {
            return Err(Error::ExtentMismatch);
        }
        ordinary = add(ordinary, ord)?;
        traversal = add(traversal, trav)?;
    }
    if a.ordinary_invocations != u64_from(ordinary)?
        || a.traversal_invocations != u64_from(traversal)?
        || census.retained.total != add(ordinary, traversal)?
    {
        return Err(Error::ExtentMismatch);
    }
    Ok(())
}

#[cfg(test)]
fn c3_weight_test_rows(local: u64, current: u64) -> Vec<DefinitionInput> {
    (0..3)
        .map(|key| DefinitionInput {
            key,
            structural_occurrences: 0,
            fanouts: 0,
            amplifying_fanouts: 0,
            injections: 0,
            callable_leaf_max: 1,
            origin_catalogue: if key == 0 { local + current } else { 0 },
            max_origin_list: if key == 0 { current } else { 0 },
            transported_distinct: 0,
            transported_seeds: 0,
            profile_arity: 0,
            noncurrent_constructions: if key == 0 { current } else { 0 },
            current_closures: u64::from(key == 0 && current != 0),
            traversal_active: false,
            ordinary_active: false,
        })
        .collect()
}

#[cfg(test)]
fn c3_weight_test_construction(node: usize) -> CallableConstruction {
    CallableConstruction {
        owner_definition: DefId::new(0),
        value_node: MonoCatId::new(node),
        helper_definition: DefId::new(0),
        protocol: crate::pcg::ids::CallableEntrySignatureId::new(0),
        kind: CallableConstructionKind::Curry,
        ordered_logical_captures: Box::new([]),
    }
}

#[cfg(test)]
fn c3_weight_test_seed(
    key: usize,
    origin_node: usize,
) -> crate::compiler::source_entry_transport::TransportSeedV1 {
    use crate::compiler::source_entry_transport::{TransportSeedKind, TransportSeedV1};
    TransportSeedV1 {
        dest_owner: DefId::new(0),
        key: MonoCatId::new(key),
        key_kind: TransportSeedKind::Result,
        origin_owner: DefId::new(1),
        origin_node: MonoCatId::new(origin_node),
        helper: DefId::new(0),
        protocol: crate::pcg::ids::CallableEntrySignatureId::new(0),
        entry: DefId::new(0),
        stage: 0,
    }
}

#[test]
fn i2pa_c3_same_helper_paths_and_current_are_added_in_both_orders() {
    let constructions = [
        c3_weight_test_construction(2),
        c3_weight_test_construction(3),
    ];
    let local = [
        WeightedConstruction {
            construction: &constructions[0],
            paths: 2,
        },
        WeightedConstruction {
            construction: &constructions[1],
            paths: 3,
        },
    ];
    let mut forward = c3_weight_test_rows(5, 7);
    let mut reverse = forward.clone();
    merge_weights_forward(&mut forward, &local, &[]).unwrap();
    merge_weights_reverse(&mut reverse, &local, &[]).unwrap();
    assert_eq!(forward, reverse);
    assert_eq!(forward[0].origin_catalogue, 12);
    assert_eq!(forward[0].max_origin_list, 12);
}

#[test]
fn i2pa_c3_distinct_transport_origins_deduplicate_keys_per_helper() {
    let construction = c3_weight_test_construction(2);
    let local = [WeightedConstruction {
        construction: &construction,
        paths: 3,
    }];
    let mut other_helper = c3_weight_test_seed(8, 9);
    other_helper.helper = DefId::new(2);
    let seeds = [
        c3_weight_test_seed(4, 6),
        c3_weight_test_seed(5, 6), // Same origin, another key: one distinct term.
        c3_weight_test_seed(7, 7),
        other_helper, // Another helper contributes to a separate T(d,h) cell.
    ];
    let mut forward = c3_weight_test_rows(3, 0);
    let mut reverse = forward.clone();
    merge_weights_forward(&mut forward, &local, &seeds).unwrap();
    merge_weights_reverse(&mut reverse, &local, &seeds).unwrap();
    assert_eq!(forward, reverse);
    assert_eq!(forward[0].origin_catalogue, 6);
    assert_eq!(forward[0].max_origin_list, 5);
    assert_eq!(forward[0].transported_distinct, 3);
    assert_eq!(forward[0].transported_seeds, 4);
}

#[test]
fn i2pa_c3_origin_owner_and_current_transport_diagnostics_refuse_both_orders() {
    let mut same_owner = c3_weight_test_seed(1, 2);
    same_owner.origin_owner = same_owner.dest_owner;
    let mut forward = c3_weight_test_rows(0, 0);
    let mut reverse = forward.clone();
    assert_eq!(
        merge_weights_forward(&mut forward, &[], &[same_owner]),
        Err(Error::ExtentMismatch)
    );
    assert_eq!(
        merge_weights_reverse(&mut reverse, &[], &[same_owner]),
        Err(Error::ExtentMismatch)
    );
    let seed = c3_weight_test_seed(1, 2);
    let mut forward = c3_weight_test_rows(0, 1);
    let mut reverse = forward.clone();
    assert_eq!(
        merge_weights_forward(&mut forward, &[], &[seed]),
        Err(Error::ExtentMismatch)
    );
    assert_eq!(
        merge_weights_reverse(&mut reverse, &[], &[seed]),
        Err(Error::ExtentMismatch)
    );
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
    population: Population,
    materialized: &mut PopulationCounts,
    key: UseKey,
    closed: &Option<Box<[DefId]>>,
) -> Result<u64, Error> {
    match closed {
        None => {
            materialized.ordinary(population, None)?;
            uses.push(OwnedUse::Open { key });
            Ok(0)
        }
        Some(candidates) => {
            // Reject an underestimated population before growing either the
            // arm allocation or the owning use vector.
            materialized.ordinary(population, Some(candidates.len()))?;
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
    population: Population,
    materialized: &mut PopulationCounts,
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
                materialized.direct(population)?;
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
            let added = push_ordinary_use(
                definitions,
                uses,
                population,
                materialized,
                key,
                closed_candidates,
            )?;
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
    population: Population,
    materialized: &mut PopulationCounts,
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
                materialized.traversal(population, None)?;
                uses.push(OwnedUse::Open { key });
                open = open.checked_add(1).ok_or_else(arithmetic)?;
            }
            CallableCandidateKnowledge::Closed { candidates: values } => {
                materialized.traversal(population, Some(values.len()))?;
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

#[cfg(test)]
fn scan(
    acquired: &Acquired<'_>,
    reverse: bool,
    population: Population,
) -> Result<Catalogue, Error> {
    let module = acquired.module;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(Error::ExtentMismatch)?;
    let definition_count = module.definitions.len();
    let n = acquired.extents.fresh[14];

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
            transported_distinct: 0,
            transported_seeds: 0,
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
    // The full stored upper bound was authorized before scan. Refuse an
    // underestimated extent before constructing a view that could grow.
    if topology.constructions().len() != acquired.extents.fresh[3] {
        return Err(Error::ExtentMismatch);
    }
    let mut weighted_constructions = reserve(acquired.extents.fresh[3])?;
    let (noncurrent_paths, weighted_captures) = if reverse {
        scan_construction_pass(
            module,
            topology,
            &mut definitions,
            &mut recursive_origins,
            &mut weighted_constructions,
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
            &mut weighted_constructions,
            (0..topology.constructions().len())
                .map(|index| &topology.constructions()[CallableConstructionId::new(index)]),
        )?
    };
    shadow_local_marginals(acquired, &definitions)?;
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
    apply_c3_weights(
        acquired,
        &mut definitions,
        &mut weighted_constructions,
        reverse,
    )?;
    drop(weighted_constructions);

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

    let mut uses = reserve(population.uses()?)?;
    let mut direct_keys = reserve(population.direct)?;
    let mut direct = reserve(population.direct)?;
    let mut materialized = PopulationCounts::default();
    let (direct_edges, ordinary_candidates, ordinary_open, call_paths, ordinary_max) = if reverse {
        scan_calls(
            module,
            topology,
            &mut definitions,
            &recursive_origins,
            u64_from(max_product_width)?,
            population,
            &mut materialized,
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
            population,
            &mut materialized,
            &mut uses,
            &mut direct_keys,
            &mut direct,
            (0..topology.call_sites().len())
                .map(|index| &topology.call_sites()[CallableCallSiteId::new(index)]),
            false,
        )?
    };
    let (traversal_candidates, traversal_open) = scan_traversals(
        &definitions,
        topology,
        population,
        &mut materialized,
        &mut uses,
        reverse,
    )?;
    if materialized != population.counts()
        || uses.len() != population.uses()?
        || direct.len() != population.direct
        || direct_keys.len() != population.direct
    {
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
    // C4 Slice 3: the census-checked maximum occurrence depth (test-only V4 scan).
    let scan_max_depth = u64_from(
        acquired
            .b12
            .as_ref()
            .ok_or(Error::ExtentMismatch)?
            .scalars
            .source_operands()[2],
    )?;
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
        projection_seed_nodes: u64_from(acquired.extents.projection_seed_nodes)?,
        scan_max_depth,
        transport: TransportInput {
            selected: acquired.extents.transport.selected,
            source_authority: acquired.extents.transport.source_authority,
            definitions: u64_from(acquired.extents.transport.definitions)?,
            origin_slots: u64_from(acquired.extents.transport.origin_slots)?,
            origins: u64_from(acquired.extents.transport.origins)?,
            census_lets: u64_from(acquired.extents.transport.census_lets)?,
            census_lambdas: u64_from(acquired.extents.transport.census_lambdas)?,
            census_lambda_layers: u64_from(acquired.extents.transport.census_lambda_layers)?,
            layers: u64_from(acquired.extents.transport.layers)?,
            graph_nodes: u64_from(acquired.extents.transport.graph_nodes)?,
            occurrences: u64_from(acquired.extents.transport.occurrences)?,
            child_edges: u64_from(acquired.extents.transport.child_edges)?,
            roots: u64_from(acquired.extents.transport.roots)?,
            stages: u64_from(acquired.extents.transport.stages)?,
            parameters: u64_from(acquired.extents.transport.parameters)?,
            references: u64_from(acquired.extents.transport.references)?,
            application_calls: u64_from(acquired.extents.transport.application_calls)?,
            bindings: u64_from(acquired.extents.transport.bindings)?,
            binding_uses: u64_from(acquired.extents.transport.binding_uses)?,
            b12_kinds: [
                u64_from(acquired.extents.transport.b12_kinds[0])?,
                u64_from(acquired.extents.transport.b12_kinds[1])?,
                u64_from(acquired.extents.transport.b12_kinds[2])?,
            ],
        },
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
    shadow_use_census(acquired, &definitions, a)?;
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
        source_bounds: None,
        source_constructions: Vec::new(),
        potential_offsets: Vec::new(),
        potential_arms: Vec::new(),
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
        population,
        retained_scratch_bytes: 0,
        meta_prefix: None,
    })
}

fn scan_source(
    acquired: &Acquired<'_>,
    reverse: bool,
    bounds: source_catalogue::Bounds,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    retained: usize,
) -> Result<Catalogue, Error> {
    let module = acquired.module;
    let definition_count = module.definitions.len();
    operation(
        observer,
        add_many([
            96,
            mul(24, definition_count)?,
            module.callable_signatures.objects.len(),
            module.callable_signatures.entries.len(),
        ])?,
    )?;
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

    let parts = source_catalogue::scan(
        acquired,
        reverse,
        bounds,
        u64_from(max_product_width)?,
        observer,
        allowance,
        retained,
    )?;
    let terminal = source_catalogue::terminal(
        acquired,
        &parts,
        reverse,
        observer,
        allowance,
        add(retained, bounds.storage()?)?,
    )?;
    let source_catalogue::Parts {
        definitions,
        recursive: recursive_origins,
        constructions: source_constructions,
        direct_keys,
        direct,
        uses,
        offsets: potential_offsets,
        arms: potential_arms,
        noncurrent: noncurrent_paths,
        captures: unique_captures,
        weighted_captures,
        candidate_edges,
        iterations: iteration_paths,
    } = parts;
    operation(observer, add(16, mul(16, uses.len())?)?)?;
    let mut population = Population {
        direct: direct.len(),
        ..Population::default()
    };
    for value in &uses {
        let OwnedUse::Potential { key, owner, .. } = value else {
            return Err(Error::ExtentMismatch);
        };
        let arms = potential_offsets[owner.index() + 1] - potential_offsets[owner.index()];
        match key {
            UseKey::Ordinary { .. } => {
                population.ordinary_closed = add(population.ordinary_closed, 1)?;
                population.ordinary_arms = add(population.ordinary_arms, arms)?;
            }
            UseKey::Traversal { .. } => {
                population.traversal_closed = add(population.traversal_closed, 1)?;
                population.traversal_arms = add(population.traversal_arms, arms)?;
            }
        }
    }
    let direct_edges = u64_from(direct.len())?;
    let open_dependencies = u64_from(uses.len())?; // every Potential also prices an Open outcome
    let prospective_uses = u64_from(uses.len())?;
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
    // C4 Slice 3: the census-checked maximum occurrence depth, an L2 operand
    // read at L3 for the evaluator's scanner window. Charged before the read.
    operation(observer, 2)?;
    let scan_max_depth = u64_from(
        acquired
            .b12
            .as_ref()
            .ok_or(Error::ExtentMismatch)?
            .scalars
            .source_operands()[2],
    )?;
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
        topology_constructions: u64_from(source_constructions.len())?,
        topology_capture_paths: unique_captures,
        noncurrent_occurrence_paths: noncurrent_paths,
        occurrence_weighted_capture_paths: weighted_captures,
        projection_seed_nodes: u64_from(acquired.extents.projection_seed_nodes)?,
        scan_max_depth,
        transport: TransportInput {
            selected: acquired.extents.transport.selected,
            source_authority: acquired.extents.transport.source_authority,
            definitions: u64_from(acquired.extents.transport.definitions)?,
            origin_slots: u64_from(acquired.extents.transport.origin_slots)?,
            origins: u64_from(acquired.extents.transport.origins)?,
            census_lets: u64_from(acquired.extents.transport.census_lets)?,
            census_lambdas: u64_from(acquired.extents.transport.census_lambdas)?,
            census_lambda_layers: u64_from(acquired.extents.transport.census_lambda_layers)?,
            layers: u64_from(acquired.extents.transport.layers)?,
            graph_nodes: u64_from(acquired.extents.transport.graph_nodes)?,
            occurrences: u64_from(acquired.extents.transport.occurrences)?,
            child_edges: u64_from(acquired.extents.transport.child_edges)?,
            roots: u64_from(acquired.extents.transport.roots)?,
            stages: u64_from(acquired.extents.transport.stages)?,
            parameters: u64_from(acquired.extents.transport.parameters)?,
            references: u64_from(acquired.extents.transport.references)?,
            application_calls: u64_from(acquired.extents.transport.application_calls)?,
            bindings: u64_from(acquired.extents.transport.bindings)?,
            binding_uses: u64_from(acquired.extents.transport.binding_uses)?,
            b12_kinds: [
                u64_from(acquired.extents.transport.b12_kinds[0])?,
                u64_from(acquired.extents.transport.b12_kinds[1])?,
                u64_from(acquired.extents.transport.b12_kinds[2])?,
            ],
        },
    };
    let a = AInputs {
        traversal_invocations: u64_from(population.traversal_closed)?,
        traversal_catalogue_union,
        ordinary_invocations: u64_from(
            uses.iter()
                .filter(|value| matches!(value.key(), UseKey::Ordinary { .. }))
                .count(),
        )?,
        ordinary_catalogue_union,
    };
    shadow_use_census(acquired, &definitions, a)?;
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
    Ok(Catalogue {
        source_bounds: Some(bounds),
        source_constructions,
        potential_offsets,
        potential_arms,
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
        population,
        retained_scratch_bytes: 0,
        meta_prefix: None,
    })
}

#[derive(Clone, Copy)]
struct KeyedIndex<K> {
    key: K,
    row: usize,
}

fn comparison_storage_bound(population: Population) -> Result<usize, Error> {
    let direct = mul(population.direct, size_of::<KeyedIndex<DirectKey>>())?;
    let uses = mul(population.uses()?, size_of::<KeyedIndex<UseKey>>())?;
    // Direct indexes are dropped before use indexes are built.
    mul(2, direct.max(uses))
}

fn checked_key_index<K: Copy + Ord>(
    keys: impl ExactSizeIterator<Item = K>,
) -> Result<Vec<KeyedIndex<K>>, Error> {
    let mut index = reserve(keys.len())?;
    index.extend(keys.enumerate().map(|(row, key)| KeyedIndex { key, row }));
    reservation_interval::sort_index_by_key(&mut index, |entry| entry.key);
    if index.windows(2).any(|pair| pair[0].key == pair[1].key) {
        return Err(Error::ExtentMismatch);
    }
    Ok(index)
}

fn keyed_equal_by<K: Copy + Ord>(
    left_keys: impl ExactSizeIterator<Item = K>,
    right_keys: impl ExactSizeIterator<Item = K>,
    values_equal: impl Fn(usize, usize) -> bool,
) -> Result<bool, Error> {
    if left_keys.len() != right_keys.len() {
        return Ok(false);
    }
    let left = checked_key_index(left_keys)?;
    let right = checked_key_index(right_keys)?;
    Ok(left
        .iter()
        .zip(&right)
        .all(|(left, right)| left.key == right.key && values_equal(left.row, right.row)))
}

fn keyed_equal<T: Copy + Ord>(
    left_keys: &[T],
    left_values: &[DirectInput],
    right_keys: &[T],
    right_values: &[DirectInput],
) -> Result<bool, Error> {
    if left_keys.len() != left_values.len() || right_keys.len() != right_values.len() {
        return Ok(false);
    }
    keyed_equal_by(
        left_keys.iter().copied(),
        right_keys.iter().copied(),
        |left, right| left_values[left] == right_values[right],
    )
}

fn check_reverse_requery(forward: &Catalogue, reverse: &Catalogue) -> Result<(), Error> {
    let scalar_equal = forward.source == reverse.source
        && forward.source_bounds == reverse.source_bounds
        && forward.source_constructions == reverse.source_constructions
        && forward.potential_offsets == reverse.potential_offsets
        && forward.potential_arms == reverse.potential_arms
        && forward.definitions == reverse.definitions
        && forward.a == reverse.a
        && forward.d == reverse.d
        && forward.terminal == reverse.terminal
        && forward.original_v4 == reverse.original_v4
        && forward.fresh_v4 == reverse.fresh_v4
        && forward.fixture_ordinals == reverse.fixture_ordinals
        && forward.population == reverse.population;
    let direct_equal = keyed_equal(
        &forward.direct_keys,
        &forward.direct,
        &reverse.direct_keys,
        &reverse.direct,
    )?;
    let uses_equal = keyed_equal_by(
        forward.uses.iter().map(OwnedUse::key),
        reverse.uses.iter().map(OwnedUse::key),
        |left, right| forward.uses[left] == reverse.uses[right],
    )?;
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
    assert!(keyed_equal(&[0, 1], &[low, high], &[1, 0], &[high, low]).unwrap());
    assert!(keyed_equal(&[0, 0], &[low, low], &[0, 1], &[low, high]).is_err());
    assert!(keyed_equal(&[0, 1], &[low, high], &[0, 0], &[low, low]).is_err());
    assert!(keyed_equal(&[0, 0], &[low, low], &[0, 0], &[low, low]).is_err());
    assert!(!keyed_equal(&[0, 1], &[low, high], &[0, 1], &[low, low]).unwrap());
    assert!(!keyed_equal(&[0, 1], &[low], &[0, 1], &[low, high]).unwrap());
    assert!(keyed_equal::<u8>(&[], &[], &[], &[]).unwrap());
    // The omitted row matters numerically; unchanged list length can lower D.
    let bundle =
        |v: DirectInput| 14 + 3 * v.profile_arity + 3 * v.arguments + 2 * v.inherited_current;
    assert_eq!(bundle(low) + bundle(high), 52);
    assert_eq!(2 * bundle(low), 40);

    let ordered = OwnedUse::Closed {
        key: UseKey::Traversal {
            invocation_ordinal: 0,
        },
        arms: Box::new([
            ProtocolArmInput { definition_key: 1 },
            ProtocolArmInput { definition_key: 2 },
        ]),
    };
    let reordered = OwnedUse::Closed {
        key: ordered.key(),
        arms: Box::new([
            ProtocolArmInput { definition_key: 2 },
            ProtocolArmInput { definition_key: 1 },
        ]),
    };
    assert!(
        !keyed_equal_by(
            [ordered.key()].into_iter(),
            [reordered.key()].into_iter(),
            |_, _| ordered == reordered,
        )
        .unwrap()
    );
}

#[test]
fn i2pa_complete_requery_work_includes_forward_uniqueness() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    assert_eq!(
        comparison_work_bound(0, Population::default()).unwrap(),
        128 + 22
    );
    assert_eq!(
        comparison_work_bound(3, Population::default()).unwrap(),
        128 + 22 + 3 * 18
    );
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
        &hmeta_profile,
    )
    .unwrap();
    let population = measure_population(&acquired).unwrap();
    assert_eq!(population.ordinary_arms + population.traversal_arms, 0);
    assert!(
        comparison_work_bound(module.definitions.len(), population).unwrap()
            >= 2 * reservation_interval::index_sort_work_bound(population.direct, 4).unwrap()
    );
}

#[test]
fn i2pa_population_measurement_guards_growth_and_requires_exact_completion() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use super::super::super::super::tests::acyclic_direct_chain_fixture;
    let (module, ordinals) = acyclic_direct_chain_fixture(3);
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    let observer = AuthorityObservationV1::disabled();
    let acquired = super::super::acquire(
        &module,
        None,
        &mode,
        &observer,
        Allowance {
            scratch_bytes: 8 * 1024 * 1024,
        },
        &hmeta_profile,
    )
    .unwrap();
    let measured = measure_population(&acquired).unwrap();
    assert_eq!(measured.direct, 2);
    assert_eq!(
        scan(&acquired, false, measured).unwrap().population,
        measured
    );

    let mut under = measured;
    under.direct -= 1;
    assert_eq!(scan(&acquired, false, under), Err(Error::ExtentMismatch));

    let mut over = measured;
    over.direct += 1;
    assert_eq!(scan(&acquired, false, over), Err(Error::ExtentMismatch));
}

#[test]
fn i2pa_weighted_closed_population_guards_use_and_arm_growth() {
    let mut measured = Population::default();
    measure_ordinary_population(&mut measured, 3, Some(2)).unwrap();
    assert_eq!(measured.ordinary_closed, 3);
    assert_eq!(measured.ordinary_arms, 6);
    assert_eq!(measured.arm_validation_work, 12);

    let mut materialized = PopulationCounts::default();
    for _ in 0..3 {
        materialized.ordinary(measured, Some(2)).unwrap();
    }
    assert_eq!(materialized, measured.counts());

    let mut arm_under = measured;
    arm_under.ordinary_arms -= 1;
    let mut materialized = PopulationCounts::default();
    materialized.ordinary(arm_under, Some(2)).unwrap();
    materialized.ordinary(arm_under, Some(2)).unwrap();
    assert_eq!(
        materialized.ordinary(arm_under, Some(2)),
        Err(Error::ExtentMismatch)
    );

    let mut use_under = measured;
    use_under.ordinary_closed -= 1;
    let mut materialized = PopulationCounts::default();
    materialized.ordinary(use_under, Some(2)).unwrap();
    materialized.ordinary(use_under, Some(2)).unwrap();
    assert_eq!(
        materialized.ordinary(use_under, Some(2)),
        Err(Error::ExtentMismatch)
    );
}

#[test]
fn i2pa_repeated_traversal_occurrences_measure_each_closed_arm_list() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::occurrence_origin_fixture;
    let (module, _) = occurrence_origin_fixture(0);
    let mode = PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(ordinal, definition)| (definition, ordinal as u32))
            .collect(),
    );
    let observer = AuthorityObservationV1::disabled();
    let acquired = super::super::acquire(
        &module,
        None,
        &mode,
        &observer,
        Allowance {
            scratch_bytes: 8 * 1024 * 1024,
        },
        &hmeta_profile,
    )
    .unwrap();
    let measured = measure_population(&acquired).unwrap();
    let topology = module.callable_topology.as_ref().unwrap();
    let expected_arms = topology
        .traversal_invocations()
        .iter()
        .map(|invocation| match &invocation.candidates {
            CallableCandidateKnowledge::Open => 0,
            CallableCandidateKnowledge::Closed { candidates } => candidates.len(),
        })
        .sum::<usize>();
    assert!(measured.traversal_closed > 1);
    assert_eq!(measured.traversal_arms, expected_arms);
    assert_eq!(
        measured.traversal_open + measured.traversal_closed,
        topology.traversal_invocations().len()
    );
}

#[test]
fn i2pa_malformed_closed_candidate_lists_remain_rejections() {
    let row = |key| DefinitionInput {
        key,
        structural_occurrences: 0,
        fanouts: 0,
        amplifying_fanouts: 0,
        injections: 0,
        callable_leaf_max: 1,
        origin_catalogue: 0,
        max_origin_list: 0,
        transported_distinct: 0,
        transported_seeds: 0,
        profile_arity: 0,
        noncurrent_constructions: 0,
        current_closures: 0,
        traversal_active: false,
        ordinary_active: false,
    };
    let definitions = [row(0), row(1)];
    assert_eq!(
        checked_arms(&definitions, &[DefId::new(0), DefId::new(0)]),
        Err(Error::ExtentMismatch)
    );
    assert_eq!(
        checked_arms(&definitions, &[DefId::new(2)]),
        Err(Error::ExtentMismatch)
    );
    assert_eq!(
        checked_arms(&definitions, &[DefId::new(0), DefId::new(1), DefId::new(0)]),
        Err(Error::ExtentMismatch)
    );
}

/// Read the bounded forward catalogue. `check` can later requery the same
/// source relationships in reverse scan order before this feeds the evaluator.
pub(super) fn read_unchecked(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
) -> Result<Catalogue, Error> {
    let bounds = source_catalogue::Bounds::query(acquired, observer)?;
    operation(observer, 32)?; // all checked storage-bound products/sums
    let retained_scratch_bytes = bounds.storage()?;
    if retained_scratch_bytes > allowance.scratch_bytes {
        return Err(Error::ScratchAllowance);
    }
    let meta_prefix = super::hmeta_wire::RetainedMetaPrefixV1::from_catalogue_guard(
        retained_scratch_bytes,
        observer,
    )?;
    let mut forward = scan_source(acquired, false, bounds, observer, allowance, 0)?;
    forward.retained_scratch_bytes = retained_scratch_bytes;
    forward.meta_prefix = Some(meta_prefix);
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
    super::hmeta_wire::charge(observer, "hmeta CAT prefix custody", 1 + 2)?;
    let prefix = catalogue
        .meta_prefix
        .as_ref()
        .ok_or_else(|| super::hmeta_wire::custody_error(observer, 0x4f))?;
    acquired.check_extents_with_prefix(observer, prefix)?;
    let bounds = source_catalogue::Bounds::query(acquired, observer)?;
    if catalogue.source_bounds != Some(bounds) {
        return Err(Error::ExtentMismatch);
    }
    authorize_comparison_storage(catalogue, bounds, observer, allowance)?;
    let reverse = scan_source(
        acquired,
        true,
        bounds,
        observer,
        allowance,
        catalogue.retained_scratch_bytes,
    )?;
    compare_catalogues(
        catalogue,
        &reverse,
        acquired.module.definitions.len(),
        observer,
    )?;
    drop(reverse);
    Ok(())
}

// The advance storage guard precedes the reverse producer. Kept separately so
// the exact comparison coexistence can also be exercised after ample scans.
fn authorize_comparison_storage(
    catalogue: &Catalogue,
    bounds: source_catalogue::Bounds,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
) -> Result<(), Error> {
    operation(observer, 48)?;
    let overlap = add_many([
        catalogue.retained_scratch_bytes,
        bounds.storage()?,
        comparison_storage_bound(catalogue.population)?,
    ])?;
    if overlap > allowance.scratch_bytes {
        return Err(Error::ScratchAllowance);
    }
    Ok(())
}

fn compare_catalogues(
    catalogue: &Catalogue,
    reverse: &Catalogue,
    definition_count: usize,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    #[cfg(test)]
    observer.operation_boundary("c4 complete comparison", false);
    // Full source rows/CSR equality in addition to the existing keyed comparisons.
    operation(
        observer,
        add_many([
            comparison_work_bound(definition_count, catalogue.population)?,
            mul(16, catalogue.source_constructions.len())?,
            catalogue.potential_offsets.len(),
            catalogue.potential_arms.len(),
            32,
        ])?,
    )?;
    check_reverse_requery(catalogue, reverse)?;
    #[cfg(test)]
    observer.operation_boundary("c4 complete comparison", true);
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
        for value in &self.uses {
            result.push(value.input(self)?);
        }
        Ok(result)
    }

    fn checked_use_inputs(
        &self,
        observer: &AuthorityObservationV1,
        allowance: Allowance,
    ) -> Result<(Vec<ProtocolUseInput<'_>>, usize), Error> {
        operation(observer, 8)?; // checked layout arithmetic, before the first query
        let view_bytes = self
            .uses
            .len()
            .checked_mul(size_of::<ProtocolUseInput<'_>>())
            .ok_or_else(arithmetic)?;
        let view_overlap = add(self.retained_scratch_bytes, view_bytes)?;
        #[cfg(test)]
        if let Some(h) = observer.neutral_handle() {
            h.scratch(
                4,
                allowance.scratch_bytes as u64,
                view_overlap as u64,
                view_overlap <= allowance.scratch_bytes,
            );
        }
        if view_overlap > allowance.scratch_bytes {
            return Err(Error::ScratchAllowance);
        }
        // Each Potential view: variant/owner reads, two checked offset reads,
        // checked range, owner conversion, borrowed descriptor write, loop and
        // prepaid disposal. This precedes use_inputs; evaluator work is later.
        operation(observer, mul(24, self.uses.len())?)?;
        Ok((self.use_inputs()?, view_bytes))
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
        let (use_inputs, view_bytes) = self.checked_use_inputs(observer, allowance)?;
        operation(observer, 22)?; // C2/N1 tuple and all three B12 kind scalars
        let input = self.input(&use_inputs);
        // The compact evaluator publishes its retained index scratch and work
        // bounds. Check their coexistence with this catalogue and its borrowed
        // use-view before the first evaluator allocation or loop. Full named
        // diagnostics are a separate test-only invocation after protection.
        let bound_query_work = usize::try_from(
            reservation_interval::bound_query_work(&input).map_err(evaluator_error)?,
        )
        .map_err(|_| Error::Arithmetic)?;
        operation(observer, bound_query_work)?;
        let evaluator_scratch = usize::try_from(
            reservation_interval::scratch_bytes_bound(&input).map_err(evaluator_error)?,
        )
        .map_err(|_| Error::Arithmetic)?;
        let combined = add(
            add(self.retained_scratch_bytes, view_bytes)?,
            evaluator_scratch,
        )?;
        #[cfg(test)]
        if let Some(h) = observer.neutral_handle() {
            h.scratch(
                5,
                allowance.scratch_bytes as u64,
                combined as u64,
                combined <= allowance.scratch_bytes,
            );
        }
        if combined > allowance.scratch_bytes {
            return Err(Error::ScratchAllowance);
        }
        let evaluator_work = usize::try_from(
            reservation_interval::selected_evaluation_work_bound(&input, profile)
                .map_err(evaluator_error)?,
        )
        .map_err(|_| Error::Arithmetic)?;
        #[cfg(test)]
        observer.operation_boundary("c4 compact evaluator", false);
        operation(observer, evaluator_work)?;
        let result =
            reservation_interval::evaluate_selected(&input, profile).map_err(evaluator_error)?;
        #[cfg(test)]
        observer.operation_boundary("c4 compact evaluator", true);
        Ok(result)
    }

    /// Diagnostic only: call after the protected interval. Its JSON allocation
    /// is deliberately outside the observed reservation.
    #[cfg(test)]
    pub(super) fn oracle_json(&self, evaluation: &Evaluation) -> Result<String, Error> {
        let use_inputs = self.use_inputs()?;
        let input = self.input(&use_inputs);
        let diagnostic = reservation_interval::diagnostic_for_evaluation(
            &input,
            reservation_interval::DerivationProfile::Baseline,
            evaluation,
        )
        .map_err(evaluator_error)?;
        Ok(reservation_interval::oracle_json(&input, &diagnostic))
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
        let input = self.input(&use_inputs);
        let diagnostic =
            reservation_interval::diagnostic_for_evaluation(&input, profile, evaluation)
                .map_err(evaluator_error)?;
        Ok(reservation_interval::oracle_json_selected(
            &input,
            &diagnostic,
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
                || self.uses[0].input(self) != self.uses[1].input(self)
            {
                return false;
            }
            // Equal payloads allow a zero-allocation duplicate/omit mutation.
            let duplicate = self.uses[0].key();
            match &mut self.uses[1] {
                OwnedUse::Open { key }
                | OwnedUse::Closed { key, .. }
                | OwnedUse::Potential { key, .. } => *key = duplicate,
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
        // Keep the deliberately misassociated (c, K) pair arithmetically
        // coherent. C3 can make K equal c; swapping c alone would now fail
        // K <= c before the independent association check is exercised.
        std::mem::swap(&mut low_row.max_origin_list, &mut high_row.max_origin_list);
        true
    }
}

#[cfg(test)]
#[path = "c3_weighting_textual_tests.rs"]
mod c3_weighting_textual_tests;

impl Catalogue {
    /// Called immediately after the independent complete catalogue check and
    /// before dropping this forward owner. Preserve its exact u64 operands.
    pub(super) fn copy_checked_weights(
        &self,
        definitions: usize,
        structural: bool,
        observer: &AuthorityObservationV1,
    ) -> Result<super::super::b12::CheckedWeights, Error> {
        operation(observer, 3)?; // source/row extent comparison and d selection
        if self.definitions.len() != definitions {
            return Err(Error::ExtentMismatch);
        }
        let d = if structural { definitions } else { 0 };
        operation(observer, 2)?; // the two debit-operand multiplications
        let lookup_work = d.checked_mul(4).ok_or_else(arithmetic)?;
        let elements = d.checked_mul(2).ok_or_else(arithmetic)?;
        // Each key: ordinal conversion, indexed access, key read, equality.
        // No second owner lookup is hidden in the later copying traversal.
        operation(observer, lookup_work)?;
        for index in 0..d {
            let key = u64_from(index)?;
            let row = self.definitions.get(index).ok_or(Error::ExtentMismatch)?;
            if row.key != key {
                return Err(Error::ExtentMismatch);
            }
        }
        // The requested 2d values are authorized by Q/M4 logical records.
        // Their coexistence with the catalogue is a storage-account horizon,
        // not an extension of the pre-existing catalogue byte cap.
        // Two vector headers + two allocation requests. Disposal of all
        // requested elements is prepaid, including copy refusals.
        operation(observer, 4)?;
        operation(observer, elements)?;
        let mut c = reserve(d)?;
        let mut k = reserve(d)?;
        operation(observer, elements)?; // selected 2d copied-value component
        for row in self.definitions.iter().take(d) {
            c.push(row.origin_catalogue);
            k.push(row.max_origin_list);
        }
        operation(observer, 2)?; // move two owned vector descriptors
        Ok(super::super::b12::CheckedWeights {
            origin_catalogue: c,
            max_origin_list: k,
        })
    }
}

#[cfg(all(test, loom_c4_m2_link))]
pub(super) fn hmeta_test_prefix(catalogue: &Catalogue) -> usize {
    catalogue
        .meta_prefix
        .as_ref()
        .expect("guarded CAT prefix")
        .bytes()
}
#[cfg(all(test, loom_c4_m2_link))]
pub(super) fn hmeta_test_zero_old_scalar(catalogue: &mut Catalogue) -> usize {
    let prefix = hmeta_test_prefix(catalogue);
    catalogue.retained_scratch_bytes = 0;
    assert_eq!(hmeta_test_prefix(catalogue), prefix);
    prefix
}
