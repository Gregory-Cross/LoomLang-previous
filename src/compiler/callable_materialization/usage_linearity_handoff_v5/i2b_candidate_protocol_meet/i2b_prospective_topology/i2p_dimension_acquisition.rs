//! Checked source acquisition for the selected private baseline reservation.
//! A resident subtotal is never used in place of the complete checked expression.

use super::*;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::SemanticObjectId;
use cranelift_entity::EntityRef;
use std::mem::size_of;

#[path = "i2p_b12_census.rs"]
pub(super) mod b12;
#[path = "i2p_c4_admission.rs"]
mod c4;
#[path = "i2p_complete_reservation.rs"]
pub(super) mod complete;
#[path = "i2p_transport_acquisition.rs"]
mod transport;

#[derive(Debug, PartialEq, Eq)]
enum Error {
    MissingObject,
    Cycle,
    SummaryMismatch,
    ExtentMismatch,
    InvalidSourceTransport(&'static str),
    SeedRequeryMismatch,
    Arithmetic,
    ScratchAllowance,
    TransportLimit {
        resource: &'static str,
        limit: usize,
    },
    AllocationInterrupted,
    ProjectionDepth,
    Observed(I2paErrorV1),
}

#[derive(Debug, PartialEq, Eq)]
pub(in super::super) enum FailureKind {
    ProfileMismatch,
    CatalogueMismatch,
    MissingObject,
    ConsultedCycle,
    SummaryMismatch,
    ExtentMismatch,
    InvalidSourceTransport(&'static str),
    SeedRequeryMismatch,
    ArithmeticUnavailable,
    AllocationInterrupted,
    ProjectionDepth,
}

fn add(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_add(b).ok_or(Error::Arithmetic)
}

fn operation(observer: &AuthorityObservationV1, amount: usize) -> Result<(), Error> {
    observer
        .charge(AuthorityWorkV1::Operation, amount)
        .map_err(|e| Error::Observed(observed_i2pa_error(observer, e.into())))
}

/// An explicit candidate-only preparatory storage allowance, not a newly
/// adopted constructor limit. Counts requested scalar storage, not authority
/// records or allocator overhead. Work uses the existing observed interval.
#[derive(Clone, Copy, Debug)]
struct Allowance {
    scratch_bytes: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct Frame {
    object: usize,
    next_port: usize,
    sum: usize,
}

struct Summary {
    values: Vec<usize>,
    rank: Vec<usize>,
    order: Vec<usize>,
}

#[derive(Clone, Copy)]
enum Measure {
    CallableLeaves,
    ProjectionNodes,
    ProjectionDepth,
}

fn combine(measure: Measure, sum: usize, child: usize) -> Result<usize, Error> {
    match measure {
        Measure::ProjectionDepth => Ok(sum.max(child)),
        _ => add(sum, child),
    }
}

fn measured_value(
    measure: Measure,
    object: &SemanticObject,
    children: usize,
) -> Result<usize, Error> {
    match measure {
        Measure::CallableLeaves => Ok(match object {
            SemanticObject::Callable(_) => 1,
            SemanticObject::Product(_) | SemanticObject::Sum(_) => children,
            _ => 0,
        }),
        _ => add(1, children),
    }
}

fn children(object: &SemanticObject) -> &[SemanticObjectId] {
    match object {
        SemanticObject::Product(ports) | SemanticObject::Sum(ports) => ports,
        // Callable's protocol is deliberately NOT a dependency of lambda.
        _ => &[],
    }
}

fn object_at(module: &MonoCatModule, index: usize) -> Result<&SemanticObject, Error> {
    // A forged table order is a usize, not an already validated entity ID.
    // EntityRef::new debug-asserts then truncates to u32; reject before conversion.
    if index >= module.callable_signatures.objects.len() {
        return Err(Error::MissingObject);
    }
    module
        .callable_signatures
        .objects
        .get(SemanticObjectId::new(index))
        .ok_or(Error::MissingObject)
}

fn reserve<T>(len: usize) -> Result<Vec<T>, Error> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(len)
        .map_err(|_| Error::AllocationInterrupted)?;
    Ok(values)
}

fn summarize(
    module: &MonoCatModule,
    roots: impl Iterator<Item = SemanticObjectId>,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
) -> Result<Summary, Error> {
    summarize_measured(module, roots, observer, allowance, Measure::CallableLeaves)
}

/// Test-only (card 0234): the scratch bytes `summarize_measured` needs for `n`
/// objects, from its own width expression, so a sibling control can choose an
/// allowance just below it without restating `Frame`'s size.
#[cfg(test)]
pub(super) fn summary_scratch_bytes_for_test(n: usize) -> usize {
    n * (3 * size_of::<usize>() + size_of::<u8>() + size_of::<Frame>())
}

fn summarize_measured(
    module: &MonoCatModule,
    roots: impl Iterator<Item = SemanticObjectId>,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    measure: Measure,
) -> Result<Summary, Error> {
    operation(observer, 1)?;
    let n = module.callable_signatures.objects.len();
    // Four dense arrays and at most n active frames. Child lists are borrowed;
    // neither repeated ports nor exponential unfolding allocate more entries.
    let width = 3 * size_of::<usize>() + size_of::<u8>() + size_of::<Frame>();
    let bytes = n.checked_mul(width).ok_or(Error::Arithmetic)?;
    #[cfg(test)]
    if let Some(h) = observer.neutral_handle() {
        h.scratch(
            1,
            allowance.scratch_bytes as u64,
            bytes as u64,
            bytes <= allowance.scratch_bytes,
        );
    }
    if bytes > allowance.scratch_bytes {
        return Err(Error::ScratchAllowance);
    }
    // Authorize all dense initialization before the first allocation/write.
    operation(observer, n.checked_mul(4).ok_or(Error::Arithmetic)?)?;
    let mut values = reserve(n)?;
    values.resize(n, 0usize);
    let mut rank = reserve(n)?;
    rank.resize(n, usize::MAX);
    let mut state = reserve(n)?;
    state.resize(n, 0u8);
    let mut order = reserve(n)?;
    let mut stack: Vec<Frame> = reserve(n)?;
    for root in roots {
        operation(observer, 1)?;
        let root = root.index();
        object_at(module, root)?;
        if state[root] == 2 {
            continue;
        }
        state[root] = 1;
        stack.push(Frame {
            object: root,
            ..Frame::default()
        });
        while !stack.is_empty() {
            operation(observer, 1)?;
            let frame = stack.last_mut().ok_or(Error::SummaryMismatch)?;
            let object = object_at(module, frame.object)?;
            let ports = children(object);
            if frame.next_port < ports.len() {
                let child = ports[frame.next_port].index();
                object_at(module, child)?;
                match state[child] {
                    0 => {
                        state[child] = 1;
                        // No active node occurs twice; stack <= stored nodes.
                        stack.push(Frame {
                            object: child,
                            ..Frame::default()
                        });
                    }
                    1 => return Err(Error::Cycle),
                    2 => {
                        frame.sum = combine(measure, frame.sum, values[child])?;
                        frame.next_port += 1;
                    }
                    _ => return Err(Error::SummaryMismatch),
                }
            } else {
                let frame = stack.pop().ok_or(Error::SummaryMismatch)?;
                values[frame.object] = measured_value(measure, object, frame.sum)?;
                state[frame.object] = 2;
                rank[frame.object] = order.len();
                order.push(frame.object);
            }
        }
    }
    Ok(Summary {
        values,
        rank,
        order,
    })
}

/// Checks source constructor, every port, rank uniqueness/well-foundedness and
/// required-root coverage. Numeric recurrence alone would accept X=Product(X,Unit).
fn check_summary(
    module: &MonoCatModule,
    roots: impl Iterator<Item = SemanticObjectId>,
    summary: &Summary,
    observer: &AuthorityObservationV1,
) -> Result<usize, Error> {
    check_summary_measured(module, roots, summary, observer, Measure::CallableLeaves)
}

fn check_summary_measured(
    module: &MonoCatModule,
    roots: impl Iterator<Item = SemanticObjectId>,
    summary: &Summary,
    observer: &AuthorityObservationV1,
    measure: Measure,
) -> Result<usize, Error> {
    operation(observer, 1)?;
    let n = module.callable_signatures.objects.len();
    if summary.values.len() != n || summary.rank.len() != n || summary.order.len() > n {
        return Err(Error::SummaryMismatch);
    }
    for (position, &index) in summary.order.iter().enumerate() {
        operation(observer, 1)?;
        let object = object_at(module, index)?;
        if summary.rank[index] != position {
            return Err(Error::SummaryMismatch);
        }
        let child_value = match object {
            SemanticObject::Callable(_)
            | SemanticObject::Unit
            | SemanticObject::I64
            | SemanticObject::Bool => 0,
            SemanticObject::Product(ports) | SemanticObject::Sum(ports) => {
                let mut sum = 0usize;
                // Independent forward recurrence over actual source ports.
                for port in ports {
                    operation(observer, 1)?;
                    let child = port.index();
                    object_at(module, child)?;
                    let child_rank = summary.rank[child];
                    if child_rank >= position || summary.order.get(child_rank) != Some(&child) {
                        return Err(Error::SummaryMismatch);
                    }
                    // Reconstruct from each actual source port, including
                    // repeated ports; no unique-object count substitutes.
                    sum = match measure {
                        Measure::ProjectionDepth => sum.max(summary.values[child]),
                        _ => sum
                            .checked_add(summary.values[child])
                            .ok_or(Error::Arithmetic)?,
                    };
                }
                sum
            }
        };
        let expected = match measure {
            Measure::CallableLeaves => match object {
                SemanticObject::Callable(_) => 1,
                _ => child_value,
            },
            _ => child_value.checked_add(1).ok_or(Error::Arithmetic)?,
        };
        if summary.values[index] != expected {
            return Err(Error::SummaryMismatch);
        }
    }
    let mut maximum = 0;
    for root in roots {
        operation(observer, 1)?;
        let index = root.index();
        object_at(module, index)?;
        if summary.order.get(summary.rank[index]) != Some(&index) {
            return Err(Error::SummaryMismatch);
        }
        maximum = maximum.max(summary.values[index]);
    }
    Ok(maximum)
}

/// Safe global catalogue maximum for Q, without following callable protocols.
/// This root set is explicit; the leaf helper itself checks only supplied roots.
/// Per-definition construction-origin/occurrence catalogues remain unfinished.
fn roots(module: &MonoCatModule) -> impl Iterator<Item = SemanticObjectId> + '_ {
    module.callable_signatures.objects.keys()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Extents {
    source_records: usize,
    source_context: Option<[usize; 2]>,
    fixture_ordinals: usize,
    old: Option<[usize; 16]>,
    fresh: [usize; 16],
    consulted_leaf_maximum: usize,
    projection_seed_nodes: usize,
    transport: transport::Extents,
}

/// Only the sizing facts known before semantic summaries. The original and
/// installed fresh topology remain borrowed from this exact prepare context.
struct EarlyExtents {
    source_records: usize,
    source_context: Option<[usize; 2]>,
    fixture_ordinals: usize,
    old: Option<[usize; 16]>,
    fresh: [usize; 16],
    transport: transport::Extents,
}

struct EarlyInputs<'a> {
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    allowance: Allowance,
    extents: EarlyExtents,
    meta_context: complete::hmeta_wire::CheckedMetaProfileAnchorV1<'a>,
    meta_association: complete::hmeta_wire::AssociatedMetaV1<'a>,
}

struct Acquired<'a> {
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    allowance: Allowance,
    extents: Extents,
    b12: Option<b12::Census>,
    meta_context: Option<complete::hmeta_wire::CheckedMetaProfileAnchorV1<'a>>,
    meta_association: Option<complete::hmeta_wire::AssociatedMetaV1<'a>>,
}

fn topology_extents(
    topology: &CallableTopology,
    reverse: bool,
    observer: &AuthorityObservationV1,
) -> Result<[usize; 16], Error> {
    topology.acquisition_extents(reverse, &mut |n| operation(observer, n), || {
        Error::Arithmetic
    })
}

fn resident(extents: &[usize; 16]) -> Result<usize, Error> {
    // EI22 generic field census: 2+q+d+p+k+c+i+2v+w+s+h+a+m+j+z.
    extents[..14]
        .iter()
        .try_fold(add(2, extents[6])?, |sum, value| add(sum, *value))
}

#[cfg(test)]
pub(super) fn fpre_source_record_census_for_test(
    module: &MonoCatModule,
    observer: &AuthorityObservationV1,
) -> std::result::Result<usize, String> {
    query_source(module, &PrivateI2paSourceModeV1::Production, observer)
        .map(|(records, _, _)| records)
        .map_err(|error| format!("{error:?}"))
}

fn query_source(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
) -> Result<(usize, Option<[usize; 2]>, usize), Error> {
    operation(observer, 1)?;
    let mut total = module.definitions.len();
    // Raw source-entry custody includes every nested operand, even when its
    // definition has no ordinary/traversal replay sites. Length reads follow
    // the authorization of the row inspection; nothing is prederived off-meter.
    for _ in &module.source_root_binders {
        operation(observer, 1)?;
        total = add(total, 1)?;
    }
    for entry in module.source_entries.values() {
        operation(observer, 1)?;
        total = add(total, add(1, entry.parameter_binders.len())?)?;
        for stage in &entry.stages {
            operation(observer, 1)?;
            total = add(total, add(1, stage.applied_parameters.len())?)?;
        }
    }
    for _ in &module.source_entry_references {
        operation(observer, 1)?;
        total = add(total, 1)?;
    }
    for application in &module.source_applications {
        operation(observer, 1)?;
        total = add(
            total,
            add(
                1,
                add(application.actuals.len(), application.stage_calls.len())?,
            )?,
        )?;
    }
    for binding in &module.generated_let_bindings {
        operation(observer, 1)?;
        total = add(total, add(1, binding.uses.len())?)?;
    }
    for _ in &module.nested_closure_layers {
        operation(observer, 1)?;
        total = add(total, 1)?;
    }
    for _ in &module.nested_capture_bindings {
        operation(observer, 1)?;
        total = add(total, 1)?;
    }
    for (_, slot) in module.source_definition_origins.iter() {
        operation(observer, 1)?;
        if let Some(origin) = slot.as_ref() {
            operation(observer, 4)?;
            total = add(
                total,
                add(
                    1,
                    origin
                        .bound()
                        .generated_form_census()
                        .lambda_parameters()
                        .len(),
                )?,
            )?;
        }
    }
    for transfer in &module.source_tail_transfers {
        operation(observer, 1)?;
        total = add(total, add(1, transfer.actuals.len())?)?;
    }
    for len in [
        module.graph.nodes.len(),
        module.callable_signatures.objects.len(),
        module.callable_signatures.entries.len(),
        module.callable_signatures.effects.len(),
    ] {
        total = add(total, len)?;
    }
    for (_, slot) in module.node_semantic_signatures.iter() {
        operation(observer, 1)?;
        total = add(total, usize::from(slot.is_some()))?;
    }
    for (_, slot) in module.iterate_semantic_authorities.iter() {
        operation(observer, 1)?;
        if let Some(record) = slot {
            total = add(total, add(9, record.capture_prefix().len())?)?;
        }
    }
    for results in module.projection_bodies.records() {
        operation(observer, 1)?;
        total = add(total, add(1, results)?)?;
    }
    for (_, slot) in module.callable_signatures.by_definition.iter() {
        operation(observer, 1)?;
        total = add(total, usize::from(slot.is_some()))?;
    }
    for (_, slot) in module.callable_signatures.outputs_by_definition.iter() {
        operation(observer, 1)?;
        total = add(total, usize::from(slot.is_some()))?;
    }
    let context = module
        .source_identity_context
        .as_ref()
        .map(|v| v.acquisition_extents());
    let ordinals = match mode {
        PrivateI2paSourceModeV1::Production => 0,
        #[cfg(test)]
        PrivateI2paSourceModeV1::Fixture(map) => map.len(),
    };
    Ok((total, context, ordinals))
}

fn acquire<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    profile: &'a complete::SelectedProfile,
) -> Result<Acquired<'a>, Error> {
    let acquired = acquire_selected(module, original, mode, observer, allowance, false, profile)?;
    attach_raw_b12(acquired, observer)
}

fn attach_raw_b12<'a>(
    mut acquired: Acquired<'a>,
    observer: &AuthorityObservationV1,
) -> Result<Acquired<'a>, Error> {
    complete::hmeta_wire::charge(
        observer,
        "hmeta raw B12 attachment and return",
        complete::hmeta_wire::RAW_ATTACH,
    )?;
    acquired.b12 = Some(b12::acquire(&acquired, observer, &mut authorize_b12_stage)?);
    Ok(acquired)
}

fn query_early_checked<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    meta_context: complete::hmeta_wire::CheckedMetaProfileAnchorV1<'a>,
) -> Result<EarlyInputs<'a>, Error> {
    let (source_records, source_context, fixture_ordinals) = query_source(module, mode, observer)?;
    let old = original
        .map(|v| topology_extents(v, false, observer))
        .transpose()?;
    let fresh = topology_extents(
        module
            .callable_topology
            .as_ref()
            .ok_or(Error::ExtentMismatch)?,
        false,
        observer,
    )?;
    let transport = transport::query(module, false, 0, allowance, observer)?;
    complete::hmeta_wire::charge(
        observer,
        "hmeta A caller arguments",
        complete::hmeta_wire::A_INPUTS,
    )?;
    let meta_association = complete::hmeta_wire::acquire_metadata(
        &meta_context,
        &module.callable_signatures.objects,
        allowance.scratch_bytes,
        observer,
    )?;
    // Expanded inline transfer: EarlyExtents60 + outer owner references/allowance5.
    // Optional payload maxima are prepaid even when the option is absent.
    complete::hmeta_wire::charge(
        observer,
        "hmeta whole EarlyInputs transfer",
        65 + complete::hmeta_wire::EARLY_DELTA,
    )?;
    Ok(EarlyInputs {
        module,
        original,
        mode,
        allowance,
        meta_context,
        meta_association,
        extents: EarlyExtents {
            source_records,
            source_context,
            fixture_ordinals,
            old,
            fresh,
            transport,
        },
    })
}
fn query_early<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    profile: &'a complete::SelectedProfile,
) -> Result<EarlyInputs<'a>, Error> {
    let context =
        complete::hmeta_wire::raw_context(profile, EntryDerivationModeV1::Baseline, observer)?;
    query_early_checked(module, original, mode, observer, allowance, context)
}

/// Consume the already-bound sizing entrance. No second raw source tuple can
/// be substituted, and unknown summary values never appear as placeholder 0s.
fn complete_early<'a>(
    early: EarlyInputs<'a>,
    observer: &AuthorityObservationV1,
    projection_enabled: bool,
) -> Result<Acquired<'a>, Error> {
    complete::hmeta_wire::charge(
        observer,
        "hmeta EarlyInputs extraction",
        6 + complete::hmeta_wire::EXTRACT_DELTA,
    )?; // owners5 and the one owned extent-product extraction
    let EarlyInputs {
        module,
        original,
        mode,
        allowance,
        extents,
        meta_context,
        meta_association,
    } = early;
    let summary = summarize_measured(
        module,
        roots(module),
        observer,
        allowance,
        Measure::CallableLeaves,
    )?;
    let consulted_leaf_maximum = check_summary(module, roots(module), &summary, observer)?;
    drop(summary); // no summary table crosses into protected construction
    // Sequential summaries reuse the same fixed scratch policy. Only actual
    // new projection roots require scaffold/depth expansion; no old unrelated
    // root acquires a new depth obligation.
    let mut projection_seed_nodes = 0;
    if projection_enabled && module.projection_bodies.roots().next().is_some() {
        for measure in [Measure::ProjectionNodes, Measure::ProjectionDepth] {
            let summary = summarize_measured(
                module,
                module.projection_bodies.roots(),
                observer,
                allowance,
                measure,
            )?;
            let value = check_summary_measured(
                module,
                module.projection_bodies.roots(),
                &summary,
                observer,
                measure,
            )?;
            match measure {
                Measure::ProjectionNodes => projection_seed_nodes = value,
                Measure::ProjectionDepth => {
                    // Flow materialization numbers the root at depth zero.
                    if value > MAX_FLOW_TREE_LIFECYCLE_DEPTH + 1 {
                        return Err(Error::ProjectionDepth);
                    }
                }
                Measure::CallableLeaves => unreachable!(),
            }
        }
    }
    // Same expanded transfer65 + two summary scalars + absent-census selector.
    complete::hmeta_wire::charge(
        observer,
        "hmeta whole Acquired transfer",
        68 + complete::hmeta_wire::ACQUIRED_DELTA,
    )?;
    Ok(Acquired {
        module,
        original,
        mode,
        allowance,
        extents: Extents {
            source_records: extents.source_records,
            source_context: extents.source_context,
            fixture_ordinals: extents.fixture_ordinals,
            old: extents.old,
            fresh: extents.fresh,
            consulted_leaf_maximum,
            projection_seed_nodes,
            transport: extents.transport,
        },
        b12: None,
        meta_context: Some(meta_context),
        meta_association: Some(meta_association),
    })
}

// Existing non-issuing probes still construct their own raw acquisition. The
// mandatory private route consumes CheckedEarlyCensus instead.
fn acquire_selected<'a>(
    module: &'a MonoCatModule,
    original: Option<&'a CallableTopology>,
    mode: &'a PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    allowance: Allowance,
    projection_enabled: bool,
    profile: &'a complete::SelectedProfile,
) -> Result<Acquired<'a>, Error> {
    let expected = if projection_enabled {
        EntryDerivationModeV1::EntryV1
    } else {
        EntryDerivationModeV1::Baseline
    };
    let context = complete::hmeta_wire::raw_context(profile, expected, observer)?;
    complete_early(
        query_early_checked(module, original, mode, observer, allowance, context)?,
        observer,
        projection_enabled,
    )
}

impl Acquired<'_> {
    fn check_extents(
        &self,
        observer: &AuthorityObservationV1,
        retained: usize,
    ) -> Result<(), Error> {
        self.check_extents_inner(observer, retained, None)
    }
    fn check_extents_with_prefix(
        &self,
        observer: &AuthorityObservationV1,
        prefix: &complete::hmeta_wire::RetainedMetaPrefixV1,
    ) -> Result<(), Error> {
        complete::hmeta_wire::charge(observer, "hmeta retained prefix access", 1)?;
        self.check_extents_inner(observer, prefix.bytes(), Some(prefix))
    }

    fn check_extents_inner(
        &self,
        observer: &AuthorityObservationV1,
        retained: usize,
        prefix: Option<&complete::hmeta_wire::RetainedMetaPrefixV1>,
    ) -> Result<(), Error> {
        let (s, c, f) = query_source(self.module, self.mode, observer)?;
        let old = self
            .original
            .map(|v| topology_extents(v, true, observer))
            .transpose()?;
        let fresh = topology_extents(
            self.module
                .callable_topology
                .as_ref()
                .ok_or(Error::ExtentMismatch)?,
            true,
            observer,
        )?;
        let transport = transport::query(self.module, true, retained, self.allowance, observer)?;
        // N1/C2's nineteen scalar fields plus the three C3 node-kind counts.
        // Authorize the complete transport comparison before reading its result.
        let transport_equal =
            compare_transport_extents(&transport, &self.extents.transport, observer)?;
        if (s, c, f)
            != (
                self.extents.source_records,
                self.extents.source_context,
                self.extents.fixture_ordinals,
            )
            || old != self.extents.old
            || fresh != self.extents.fresh
            || !transport_equal
        {
            return Err(Error::ExtentMismatch);
        }
        complete::hmeta_wire::charge(
            observer,
            "hmeta R caller arguments and custody",
            complete::hmeta_wire::R_INPUTS,
        )?;
        let context = self
            .meta_context
            .as_ref()
            .ok_or_else(|| complete::hmeta_wire::custody_error(observer, 0x4d))?;
        let association = self
            .meta_association
            .as_ref()
            .ok_or_else(|| complete::hmeta_wire::custody_error(observer, 0x4e))?;
        complete::hmeta_wire::requery(
            context,
            association,
            &self.module.callable_signatures.objects,
            self.allowance.scratch_bytes,
            prefix,
            retained,
            observer,
        )
    }

    #[cfg(test)]
    fn resident_base(&self) -> Result<usize, Error> {
        let old = self
            .extents
            .old
            .as_ref()
            .map(resident)
            .transpose()?
            .unwrap_or(0);
        [
            old,
            resident(&self.extents.fresh)?,
            16,
            self.extents.fixture_ordinals,
        ]
        .into_iter()
        .try_fold(self.extents.source_records, add)
    }
}

fn compare_transport_extents(
    fresh: &transport::Extents,
    retained: &transport::Extents,
    observer: &AuthorityObservationV1,
) -> Result<bool, Error> {
    operation(observer, 22)?;
    Ok(fresh == retained)
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(super) struct Probe {
    pub(super) scratch_bytes: usize,
    pub(super) output: Rc<RefCell<Option<usize>>>,
}

#[cfg(test)]
pub(super) fn run_probe(
    module: &MonoCatModule,
    original: Option<&CallableTopology>,
    mode: &PrivateI2paSourceModeV1,
    observer: &AuthorityObservationV1,
    probe: &Probe,
    profile: &complete::SelectedProfile,
) -> Result<(), I2paErrorV1> {
    let result = (|| {
        let acquired = acquire(
            module,
            original,
            mode,
            observer,
            Allowance {
                scratch_bytes: probe.scratch_bytes,
            },
            profile,
        )?;
        acquired.check_extents(observer, 0)?;
        *probe.output.borrow_mut() = Some(acquired.resident_base()?);
        Ok(())
    })();
    match result {
        // Stop before the OLD reservation/constructor. This probe does not
        // pretend that a resident subtotal is a complete candidate reservation.
        Ok(()) => Err(I2paErrorV1::InjectedFailure(
            I2paFailureStageV1::FrozenSourceDerivation,
        )),
        Err(Error::Observed(error)) => Err(error),
        Err(Error::Arithmetic) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ArithmeticUnavailable,
        )),
        Err(Error::AllocationInterrupted) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::AllocationInterrupted,
        )),
        Err(Error::ProjectionDepth) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ProjectionDepth,
        )),
        Err(Error::ScratchAllowance) => Err(I2paErrorV1::ResourceLimitExceeded {
            resource: "EI24 preparatory scalar storage",
            limit: probe.scratch_bytes,
        }),
        Err(Error::TransportLimit { resource, limit }) => {
            Err(I2paErrorV1::ResourceLimitExceeded { resource, limit })
        }
        Err(Error::MissingObject) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::MissingObject,
        )),
        Err(Error::Cycle) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ConsultedCycle,
        )),
        Err(Error::SummaryMismatch) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::SummaryMismatch,
        )),
        Err(Error::ExtentMismatch) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ExtentMismatch,
        )),
        Err(Error::InvalidSourceTransport(reason)) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::InvalidSourceTransport(reason),
        )),
        Err(Error::SeedRequeryMismatch) => Err(I2paErrorV1::AcquisitionCandidate(
            FailureKind::SeedRequeryMismatch,
        )),
    }
}

#[test]
fn i2pa_projection_scaffold_counts_repeated_ports_and_zero_callable_products() {
    use crate::pcg::arena::MonoCatGraph;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let unit = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let protocol = module.callable_signatures.reserve_anonymous();
    module
        .callable_signatures
        .declare_reserved(
            protocol,
            crate::pcg::callable_signature::CallableEntrySignature {
                domain: unit,
                codomain: unit,
                parameter_ownership: crate::pcg::callable_signature::OwnershipConvention::Trivial,
                result_ownership: crate::pcg::callable_signature::OwnershipConvention::Trivial,
                effects: module.callable_signatures.pure_effects,
            },
        )
        .unwrap();
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(protocol));
    let pair = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            callable, callable
        ]));
    let triple = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![pair, callable]));
    let scalars = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![unit, unit]));
    let observer = AuthorityObservationV1::disabled();
    let allowance = Allowance {
        scratch_bytes: 4096,
    };
    for (root, leaves, nodes, depth) in [(triple, 3, 5, 3), (scalars, 0, 3, 2)] {
        for (measure, expected) in [
            (Measure::CallableLeaves, leaves),
            (Measure::ProjectionNodes, nodes),
            (Measure::ProjectionDepth, depth),
        ] {
            let mut summary =
                summarize_measured(&module, [root].into_iter(), &observer, allowance, measure)
                    .unwrap();
            assert_eq!(
                check_summary_measured(&module, [root].into_iter(), &summary, &observer, measure)
                    .unwrap(),
                expected
            );
            summary.values[root.index()] = expected - usize::from(expected > 0);
            if expected > 0 {
                assert_eq!(
                    check_summary_measured(
                        &module,
                        [root].into_iter(),
                        &summary,
                        &observer,
                        measure
                    ),
                    Err(Error::SummaryMismatch)
                );
            }
        }
    }
}

#[test]
fn n1_acquired_transport_requery_rejects_each_cached_scalar() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use super::super::tests::acyclic_direct_chain_fixture;
    let (module, ordinals) = acyclic_direct_chain_fixture(2);
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    let observer = AuthorityObservationV1::disabled();
    for field in 0..22 {
        let mut acquired = acquire(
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
        acquired.check_extents(&observer, 0).unwrap();
        let t = &mut acquired.extents.transport;
        match field {
            0 => t.selected = !t.selected,
            1 => t.graph_nodes += 1,
            2 => t.occurrences += 1,
            3 => t.child_edges += 1,
            4 => t.roots += 1,
            5 => t.stages += 1,
            6 => t.parameters += 1,
            7 => t.references += 1,
            8 => t.application_calls += 1,
            9 => t.bindings += 1,
            10 => t.binding_uses += 1,
            11 => t.definitions += 1,
            12 => t.source_authority = !t.source_authority,
            13 => t.origin_slots += 1,
            14 => t.origins += 1,
            15 => t.census_lets += 1,
            16 => t.census_lambdas += 1,
            17 => t.census_lambda_layers += 1,
            18 => t.layers += 1,
            19..=21 => t.b12_kinds[field - 19] += 1,
            _ => unreachable!(),
        }
        assert_eq!(
            acquired.check_extents(&observer, 0),
            Err(Error::ExtentMismatch),
            "field {field}"
        );
    }
}

#[test]
fn c3_transport_extent_comparison_exact_and_one_short() {
    use std::cell::Cell;
    use std::rc::Rc;
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
    // Independently enumerate the retained primitive fields: nineteen old
    // scalars and three new node-kind counts. This is not an event replay.
    let required = 19 + 3;
    for limit in [required, required - 1] {
        for mismatch in [false, true] {
            let spent = Rc::new(Cell::new(0usize));
            let debit = spent.clone();
            let observer = AuthorityObservationV1::new(move |work, amount| {
                assert_eq!(work, AuthorityWorkV1::Operation);
                if debit.get() + amount > limit {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "C3 extent comparison",
                        limit,
                    });
                }
                debit.set(debit.get() + amount);
                Ok(())
            });
            let fresh = transport::Extents::default();
            let mut retained = fresh;
            retained.b12_kinds[2] = usize::from(mismatch);
            let result = compare_transport_extents(&fresh, &retained, &observer);
            if limit == required {
                assert_eq!(result, Ok(!mismatch));
                assert_eq!(spent.get(), required);
            } else {
                assert!(matches!(result, Err(Error::Observed(_))));
                assert!(observer.failure().is_some());
                assert_eq!(spent.get(), 0);
            }
        }
    }
}

#[test]
fn i2pa_projection_scaffold_depth_and_expansion_overflow_are_distinct() {
    use crate::pcg::arena::MonoCatGraph;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let unit = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let mut shared = unit;
    for _ in 0..usize::BITS {
        shared = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![shared, shared]));
    }
    let observer = AuthorityObservationV1::disabled();
    let allowance = Allowance {
        scratch_bytes: 65536,
    };
    let leaves = summarize(&module, [shared].into_iter(), &observer, allowance).unwrap();
    assert_eq!(
        check_summary(&module, [shared].into_iter(), &leaves, &observer).unwrap(),
        0
    );
    assert!(matches!(
        summarize_measured(
            &module,
            [shared].into_iter(),
            &observer,
            allowance,
            Measure::ProjectionNodes
        ),
        Err(Error::Arithmetic)
    ));
    let mut deep = unit;
    for _ in 0..=MAX_FLOW_TREE_LIFECYCLE_DEPTH {
        deep = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![deep]));
    }
    let depth = summarize_measured(
        &module,
        [deep].into_iter(),
        &observer,
        allowance,
        Measure::ProjectionDepth,
    )
    .unwrap();
    assert_eq!(
        check_summary_measured(
            &module,
            [deep].into_iter(),
            &depth,
            &observer,
            Measure::ProjectionDepth
        )
        .unwrap(),
        MAX_FLOW_TREE_LIFECYCLE_DEPTH + 2
    );
}

#[test]
fn i2pa_acquisition_shared_ports_and_unconsulted_cycle() {
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::ids::CallableEntrySignatureId;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(CallableEntrySignatureId::new(
            9999,
        )));
    let product = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            callable, callable
        ]));
    let unused_cycle = module.callable_signatures.objects.next_key();
    module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![unused_cycle]));
    let observer = AuthorityObservationV1::disabled();
    let summary = summarize(
        &module,
        [product].into_iter(),
        &observer,
        Allowance {
            scratch_bytes: 4096,
        },
    )
    .unwrap();
    assert_eq!(summary.order.len(), 2);
    assert_eq!(
        check_summary(&module, [product].into_iter(), &summary, &observer),
        Ok(2)
    );
    assert_eq!(summary.rank[unused_cycle.index()], usize::MAX);
}

#[test]
fn i2pa_acquisition_rejects_fabricated_zero_cycle_and_bad_order() {
    use crate::pcg::arena::MonoCatGraph;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let unit = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let cycle = module.callable_signatures.objects.next_key();
    module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![cycle, unit]));
    let obs = AuthorityObservationV1::disabled();
    assert!(matches!(
        summarize(
            &module,
            [cycle].into_iter(),
            &obs,
            Allowance {
                scratch_bytes: 4096
            }
        ),
        Err(Error::Cycle)
    ));
    let forged = Summary {
        values: vec![0, 0],
        rank: vec![0, 1],
        order: vec![0, 1],
    };
    assert_eq!(
        check_summary(&module, [cycle].into_iter(), &forged, &obs),
        Err(Error::SummaryMismatch)
    );
    let missing = SemanticObjectId::new(9999);
    assert!(matches!(
        summarize(
            &module,
            [missing].into_iter(),
            &obs,
            Allowance {
                scratch_bytes: 4096
            }
        ),
        Err(Error::MissingObject)
    ));
    assert_eq!(
        check_summary(&module, [missing].into_iter(), &forged, &obs),
        Err(Error::SummaryMismatch)
    );
}

#[test]
fn i2pa_acquisition_source_bound_topologies_and_omission_control() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (mut module, ordinals) = super::super::tests::acyclic_direct_chain_fixture(2);
    let original = module.callable_topology.take().unwrap();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    let obs = AuthorityObservationV1::disabled();
    let mut acquired = acquire(
        &module,
        Some(&original),
        &mode,
        &obs,
        Allowance {
            scratch_bytes: 4096,
        },
        &hmeta_profile,
    )
    .unwrap();
    assert_eq!(acquired.extents.source_records, 15);
    assert_eq!(resident(acquired.extents.old.as_ref().unwrap()), Ok(18));
    assert_eq!(resident(&acquired.extents.fresh), Ok(18));
    assert_eq!(acquired.resident_base(), Ok(69));
    acquired.check_extents(&obs, 0).unwrap();
    acquired.extents.old = None; // both formula evaluations would agree on 51
    assert_eq!(acquired.resident_base(), Ok(51));
    assert_eq!(acquired.check_extents(&obs, 0), Err(Error::ExtentMismatch));
}

#[test]
fn i2pa_acquisition_common_restoration_after_preparatory_denial() {
    let (module, ordinals) = super::super::tests::acyclic_direct_chain_fixture(2);
    let objects = module.callable_signatures.objects.len();
    let original = module.callable_topology.clone().unwrap();
    let source = typed_preserving_original(module);
    let before = source.clone();
    let output = Rc::new(RefCell::new(None));
    let terminal = Rc::new(RefCell::new(None));
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    session.terminal = Some(Rc::clone(&terminal));
    session.acquisition = Some(Probe {
        scratch_bytes: 0,
        output: Rc::clone(&output),
    });
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("must reject");
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    // Card 0234, under Claude A's 2026-11-05 ruling, Option A: with one zero allowance funding both meters, the
    // H-META metadata window refuses first, with its own carrier, before the
    // EI24 summary storage is reached. Its first request is the forward memo of
    // one u64 per semantic object.
    assert_eq!(
        format!("{:?}", failure.error),
        format!(
            "SourceRelationship(Metadata(Storage {{ requested: {}, live: 0, limit: 0 }}))",
            objects * std::mem::size_of::<u64>()
        ),
    );
    assert_eq!(
        failure
            .source
            .module()
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_bytes(),
        original.canonical_bytes()
    );
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert!(output.borrow().is_none());
    assert!(terminal.borrow().as_ref().unwrap().reconstruction_work > 0);
}

/// Card 0234 sibling control (Option A): an allowance that funds the metadata
/// window but not the summary keeps EI24's own refusal reachable, at that limit.
#[test]
fn i2pa_acquisition_sub_summary_allowance_returns_ei24_and_restores() {
    let (module, ordinals) = super::super::tests::acyclic_direct_chain_fixture(2);
    let scratch = summary_scratch_bytes_for_test(module.callable_signatures.objects.len()) - 1;
    let original = module.callable_topology.clone().unwrap();
    let source = typed_preserving_original(module);
    let before = source.clone();
    let output = Rc::new(RefCell::new(None));
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    session.acquisition = Some(Probe {
        scratch_bytes: scratch,
        output: Rc::clone(&output),
    });
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("must reject below the summary width");
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "EI24 preparatory scalar storage",
            limit: scratch,
        }
    );
    assert_eq!(
        failure
            .source
            .module()
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_bytes(),
        original.canonical_bytes()
    );
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert!(output.borrow().is_none());
}

// Reuse the existing test-only original-source restoration path. This neither
// validates a topology by type nor substitutes it for fresh CM construction.
#[cfg(test)]
pub(super) fn typed_preserving_original(module: MonoCatModule) -> SemanticallyTypedMonoCatProgram {
    let original = module.callable_topology.clone();
    let source = semantically_typed_fixture(module);
    let (mut raw, structures) = source.open_for_callable_materialization(
        crate::compiler::callable_materialization::CallableMaterializationAccess::new(),
    );
    raw.callable_topology = original;
    SemanticallyTypedMonoCatProgram::restore_after_private_i2pa(
        raw,
        structures,
        crate::compiler::callable_materialization::PrivateI2paSourceReturnCertificate::new(),
    )
}

#[test]
fn i2pa_acquisition_actual_selected_direct_shapes() {
    for (cycle, owners) in [
        (false, 2),
        (true, 2),
        (true, 4),
        (false, 9),
        (false, 10),
        (true, 8),
        (true, 9),
    ] {
        let (module, ordinals) = if cycle {
            super::super::tests::cyclic_direct_fixture(owners)
        } else {
            super::super::tests::acyclic_direct_chain_fixture(owners)
        };
        let source = semantically_typed_fixture(module);
        let before = source.clone();
        let output = Rc::new(RefCell::new(None));
        let terminal = Rc::new(RefCell::new(None));
        let mut session = PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.into_iter().collect(),
            I2paLimitsV1::default(),
            None,
        );
        session.terminal = Some(Rc::clone(&terminal));
        session.acquisition = Some(Probe {
            scratch_bytes: 4096,
            output: Rc::clone(&output),
        });
        let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("probe must stop before old estimator")
        };
        assert_eq!(
            failure.error,
            I2paErrorV1::InjectedFailure(I2paFailureStageV1::FrozenSourceDerivation)
        );
        assert!(semantic_authority_preserved_for_test(
            &before,
            &failure.source
        ));
        let n = if cycle { owners } else { owners - 1 };
        let nodes = owners + n;
        let scc = if cycle { 1 } else { owners };
        let source_records = if cycle {
            7 * owners + 3
        } else {
            7 * owners + 1
        };
        assert_eq!(
            *output.borrow(),
            Some(source_records + 16 + owners + 4 + 3 * owners + 3 * n + nodes + scc)
        );
        println!(
            "EI24_ACQUISITION cycle={cycle} owners={owners} resident_base={} work={}",
            output.borrow().unwrap(),
            terminal.borrow().as_ref().unwrap().reconstruction_work
        );
    }
}

#[test]
fn i2pa_acquisition_different_original_and_projection_tamper() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (mut module, ordinals) = super::super::tests::acyclic_direct_chain_fixture(2);
    let (mut other, _) = super::super::tests::cyclic_direct_fixture(4);
    let original = other.callable_topology.take().unwrap();
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect());
    module.callable_topology = Some(build_topology(&module).unwrap());
    let obs = AuthorityObservationV1::disabled();
    let mut acquired = acquire(
        &module,
        Some(&original),
        &mode,
        &obs,
        Allowance {
            scratch_bytes: 4096,
        },
        &hmeta_profile,
    )
    .unwrap();
    assert_eq!(acquired.resident_base(), Ok(88));
    acquired.check_extents(&obs, 0).unwrap();
    acquired.extents.fresh[11] -= 1; // omit one SCC member projection
    assert_eq!(acquired.check_extents(&obs, 0), Err(Error::ExtentMismatch));
}

#[test]
fn i2pa_acquisition_checked_leaf_overflow_and_work_denial() {
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::ids::CallableEntrySignatureId;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let mut previous = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(CallableEntrySignatureId::new(99)));
    for _ in 0..usize::BITS {
        previous = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                previous, previous
            ]));
    }
    let obs = AuthorityObservationV1::disabled();
    assert!(matches!(
        summarize(
            &module,
            [previous].into_iter(),
            &obs,
            Allowance {
                scratch_bytes: 16384
            }
        ),
        Err(Error::Arithmetic)
    ));
    let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1 {
        reconstruction_work: 1,
        ..I2paLimitsV1::default()
    })));
    let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
    let observed = i2pa_authority_observer(&meter, &census);
    assert!(matches!(
        summarize(
            &module,
            [previous].into_iter(),
            &observed,
            Allowance {
                scratch_bytes: 16384
            }
        ),
        Err(Error::Observed(_))
    ));
    assert_eq!(meter.borrow().snapshot().reconstruction_work, 1);
    assert_eq!(meter.borrow().snapshot().aggregate_work, 1);
    assert!(census.borrow().matches(meter.borrow().snapshot()));
    // A denied precharge is atomic; retrying in the same interval cannot reset
    // or erase the one earlier successful charge.
    assert!(matches!(
        summarize(
            &module,
            [previous].into_iter(),
            &observed,
            Allowance {
                scratch_bytes: 16384
            }
        ),
        Err(Error::Observed(_))
    ));
    assert_eq!(meter.borrow().snapshot().reconstruction_work, 1);
    assert_eq!(meter.borrow().snapshot().aggregate_work, 1);
    assert!(census.borrow().matches(meter.borrow().snapshot()));
}

#[test]
fn i2pa_acquisition_rejects_omitted_roots_duplicate_order_and_changed_summary() {
    use crate::pcg::arena::MonoCatGraph;
    use crate::pcg::ids::CallableEntrySignatureId;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let leaf = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(CallableEntrySignatureId::new(
            9999,
        )));
    let product = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![leaf, leaf]));
    let sum = module
        .callable_signatures
        .objects
        .push(SemanticObject::Sum(smallvec::smallvec![product, leaf]));
    let obs = AuthorityObservationV1::disabled();
    let mut summary = summarize(
        &module,
        roots(&module),
        &obs,
        Allowance {
            scratch_bytes: 4096,
        },
    )
    .unwrap();
    assert_eq!(
        check_summary(&module, roots(&module), &summary, &obs),
        Ok(3)
    );
    summary.values[sum.index()] = 2;
    assert_eq!(
        check_summary(&module, roots(&module), &summary, &obs),
        Err(Error::SummaryMismatch)
    );
    summary.values[sum.index()] = 3;
    summary.order[sum.index()] = leaf.index();
    assert_eq!(
        check_summary(&module, roots(&module), &summary, &obs),
        Err(Error::SummaryMismatch)
    );
    summary.order[sum.index()] = usize::MAX;
    assert_eq!(
        check_summary(&module, roots(&module), &summary, &obs),
        Err(Error::MissingObject)
    );
    let incomplete = summarize(
        &module,
        [leaf].into_iter(),
        &obs,
        Allowance {
            scratch_bytes: 4096,
        },
    )
    .unwrap();
    assert_eq!(
        check_summary(&module, roots(&module), &incomplete, &obs),
        Err(Error::SummaryMismatch)
    );
    assert_eq!(
        check_summary(
            &module,
            [SemanticObjectId::new(9999)].into_iter(),
            &incomplete,
            &obs
        ),
        Err(Error::MissingObject)
    );
}

#[test]
fn i2pa_acquisition_actual_empty_split_cycle_and_production_context() {
    use crate::pcg::arena::MonoCatGraph;
    // Empty is a real selected source, not a skipped or guessed zero case.
    let empty = semantically_typed_fixture(MonoCatModule::new(MonoCatGraph::new()));
    let mut sessions = vec![PrivateI2paConstructionSessionV1::fixture(
        empty,
        BTreeMap::new(),
        I2paLimitsV1::default(),
        None,
    )];
    let (mut split, ordinals) = super::super::tests::cyclic_direct_fixture(4);
    for (owner, definition) in split.definitions.iter() {
        let MonoCatNode::CatApplyStatic { callee, .. } = &mut split.graph.nodes[definition.root]
        else {
            panic!("direct shape")
        };
        *callee = DefId::new(owner.index() ^ 1);
    }
    sessions.push(PrivateI2paConstructionSessionV1::fixture(
        semantically_typed_fixture(split),
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    ));
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/tests/semantic_boundary/textual_source_scalar.loom");
    let context = crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let parsed = crate::compiler::linker::Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
        .unwrap();
    let typed = crate::compiler::semantic_signature::derive(
        crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(parsed).unwrap(),
    )
    .unwrap();
    assert!(typed.module().has_source_declaration_authority());
    let obs = AuthorityObservationV1::disabled();
    let (_, context, ordinals) =
        query_source(typed.module(), &PrivateI2paSourceModeV1::Production, &obs).unwrap();
    assert_eq!(context, Some([0, 1]));
    assert_eq!(ordinals, 0);
    sessions.push(PrivateI2paConstructionSessionV1::new(typed));
    for (name, mut session) in ["empty", "two-two-cycles", "production-scalar"]
        .into_iter()
        .zip(sessions)
    {
        let before = session.source.clone();
        let output = Rc::new(RefCell::new(None));
        session.acquisition = Some(Probe {
            scratch_bytes: 16384,
            output: Rc::clone(&output),
        });
        let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("probe must not authorize construction")
        };
        assert_eq!(
            failure.error,
            I2paErrorV1::InjectedFailure(I2paFailureStageV1::FrozenSourceDerivation),
            "{name}"
        );
        assert!(
            semantic_authority_preserved_for_test(&before, &failure.source),
            "{name}"
        );
        let resident_base = output.borrow().unwrap();
        assert!(resident_base >= 16, "{name}");
        println!("EI24_ACQUISITION shape={name} resident_base={resident_base}");
    }
}
