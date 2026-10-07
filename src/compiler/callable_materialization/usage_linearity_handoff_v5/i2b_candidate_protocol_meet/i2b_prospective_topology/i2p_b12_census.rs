//! C3 source-only census, captured transport seeds and early storage authority.
//! No A product or V4 candidate rule supplies these populations.

use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::ScanTotals;
use crate::compiler::source_entry_transport::{
    self, TransportError, TransportSeedSink, TransportSeedV1, TransportWork,
};
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;

#[cfg(test)]
#[path = "i2p_b12_census_tests.rs"]
mod tests;

/// Only an independently requeried census crosses acquisition. Its countdowns
/// are consumed at the owning post-A boundary, before B is constructed.
pub(in super::super) struct CheckedWeights {
    pub(in super::super) origin_catalogue: Vec<u64>,
    pub(in super::super) max_origin_list: Vec<u64>,
}

pub(in super::super) struct Retained {
    pub(in super::super) ord: Vec<usize>,
    pub(in super::super) trav: Vec<usize>,
    pub(in super::super) current: Vec<usize>,
    pub(in super::super) total: usize,
    pub(in super::super) seeds: Vec<TransportSeedV1>,
    // The source-authorized request survives shrinking the logical population.
    pub(in super::super) seed_requested: usize,
    pub(in super::super) weights: Option<CheckedWeights>,
}

/// Bounded selectors enter only private diagnostic errors, never identity bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum CensusPart {
    Ordinary,
    Traversal,
    Current,
    Local,
    Helpers,
    Total,
    Occurrences,
    PathElements,
    MaximumDepth,
    DirectCalls,
    Iterations,
    CurrentClosures,
}

#[derive(Default)]
pub(super) struct WalkScalars {
    occurrences: usize,
    path_elements: usize,
    maximum_depth: usize,
    direct_calls: usize,
    iterations: usize,
    current_closures: usize,
}

impl WalkScalars {
    pub(super) fn source_operands(&self) -> [usize; 6] {
        [
            self.occurrences,
            self.path_elements,
            self.maximum_depth,
            self.direct_calls,
            self.iterations,
            self.current_closures,
        ]
    }
}

#[path = "i2p_c4_census_check.rs"]
mod independent;

pub(super) struct Census {
    pub(super) retained: Retained,
    pub(super) local: Vec<usize>,
    pub(super) helpers: Vec<usize>,
    pub(super) scalars: WalkScalars,
}

/// Borrowed sizing view; does not pretend the later semantic summary exists.
struct CensusSource<'a> {
    module: &'a MonoCatModule,
    allowance: Allowance,
    source_records: usize,
    fixture_ordinals: usize,
    old: Option<&'a [usize; 16]>,
    fresh: &'a [usize; 16],
    transport: &'a transport::Extents,
}

impl<'a> CensusSource<'a> {
    fn early(input: &'a EarlyInputs<'_>, observer: &AuthorityObservationV1) -> Result<Self, Error> {
        operation(observer, 8)?; // seven descriptor fields plus optional-old tag
        Ok(Self {
            module: input.module,
            allowance: input.allowance,
            source_records: input.extents.source_records,
            fixture_ordinals: input.extents.fixture_ordinals,
            old: input.extents.old.as_ref(),
            fresh: &input.extents.fresh,
            transport: &input.extents.transport,
        })
    }

    fn acquired(input: &'a Acquired<'_>, observer: &AuthorityObservationV1) -> Result<Self, Error> {
        operation(observer, 8)?;
        Ok(Self {
            module: input.module,
            allowance: input.allowance,
            source_records: input.extents.source_records,
            fixture_ordinals: input.extents.fixture_ordinals,
            old: input.extents.old.as_ref(),
            fresh: &input.extents.fresh,
            transport: &input.extents.transport,
        })
    }
}

pub(super) fn acquire_early(
    early: &EarlyInputs<'_>,
    observer: &AuthorityObservationV1,
    authorize: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
    #[cfg(test)] seed_fault: bool,
    #[cfg(test)] walk_fault: Option<WalkFault>,
    #[cfg(test)] census_tamper: Option<CensusTamper>,
) -> Result<Census, Error> {
    let source = CensusSource::early(early, observer)?;
    acquire_inner(
        &source,
        observer,
        authorize,
        #[cfg(test)]
        seed_fault,
        #[cfg(test)]
        walk_fault,
        #[cfg(test)]
        census_tamper,
    )
}

fn mul(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_mul(b).ok_or(Error::Arithmetic)
}

/// Price operand acquisition separately from the reviewed arithmetic leaf.
/// No authorization or allocation occurs until both charges and Q_L2 succeed.
fn admission_parts(
    acquired: &CensusSource<'_>,
    observer: &AuthorityObservationV1,
) -> Result<super::c4::Parts, Error> {
    // Two resident calls: each 15 scalar reads + 15 checked adds. Other
    // reads: old, fresh, source_records, fixture_ordinals, transport = 5.
    // One old-presence decision and five Operands writes. Maximum = 71.
    // Locals/call/return/fixed-loop control use the leaf's documented rule.
    operation(observer, 2 * (15 + 15) + 5 + 1 + 5)?;
    let old_resident = match acquired.old {
        Some(extents) => Some(super::resident(extents)?),
        None => None,
    };
    let fresh_resident = super::resident(acquired.fresh)?;
    let operands = super::c4::Operands {
        source_records: acquired.source_records,
        old_resident,
        fresh_resident,
        fixture_ordinals: acquired.fixture_ordinals,
        extents: acquired.transport,
    };
    // Exact reviewed leaf: maximum85 under its R/A/M/B/C/W unit rule.
    // Denial prevents invocation; shorter paths/Arithmetic retain the charge.
    operation(observer, 85)?;
    let result = super::c4::q_l2(&operands);
    #[cfg(test)]
    if matches!(&result, Err(Error::Arithmetic)) {
        use neutral_front_window::{Site, predicate_refusal};
        let payload = [
            operands.source_records as u64,
            operands.fresh_resident as u64,
            u64::from(operands.old_resident.is_some()),
            operands.old_resident.unwrap_or(0) as u64,
        ];
        predicate_refusal(Site::B12AdmissionArithmetic, 71, 0, &payload, None, None);
    }
    result
}

fn zeros(n: usize) -> Result<Vec<usize>, Error> {
    let mut values = reserve(n)?;
    values.resize(n, 0);
    Ok(values)
}

fn increment(values: &mut [usize], key: DefId) -> Result<(), Error> {
    let slot = values.get_mut(key.index()).ok_or(Error::ExtentMismatch)?;
    *slot = add(*slot, 1)?;
    Ok(())
}

fn structural_census(
    acquired: &CensusSource<'_>,
    observer: &AuthorityObservationV1,
) -> Result<Census, Error> {
    operation(observer, 6)?; // module, kind comparisons3, selected extent and length
    let module = acquired.module;
    let structural = acquired.transport.b12_kinds != [0; 3];
    let d = if structural {
        module.definitions.len()
    } else {
        0
    };
    // Per-definition initialization, disposal and the final current mask are
    // paid before the six arrays are materialized, including later refusals.
    transport::visit(observer, mul(2, d)?)?;
    operation(observer, mul(8, d)?)?;
    // Six scalar initializations and six prepaid disposal actions.
    operation(observer, 12)?;
    // Six vector-header lifetimes, six requests, six resize headers, the empty
    // seed header and absent-weight tag. Existing8d covers selected element work.
    operation(observer, 20)?;
    operation(observer, 1)?; // requested-seed metadata initialization
    let mut out = Census {
        retained: Retained {
            ord: zeros(d)?,
            trav: zeros(d)?,
            current: zeros(d)?,
            total: 0,
            seeds: Vec::new(),
            seed_requested: 0,
            weights: None,
        },
        local: zeros(d)?,
        helpers: zeros(d)?,
        scalars: WalkScalars::default(),
    };
    let mut candidates = zeros(d)?;
    // Slice 2 measures the six source scalars even when d=0. The complete
    // all-arena kind census excludes every per-definition array-write branch.
    let limits = crate::compiler::callable_materialization::TopologyLimits::default();
    let mut pending = transport::Pending::default();
    let mut occurrences = 0usize;
    let mut paths = 0usize;
    #[cfg(test)]
    let census_window = neutral_front_window::Guard::open(
        7,
        neutral_front_window::Site::B12StructuralCensus,
        neutral_front_window::key(&occurrences),
        &[occurrences as u64, paths as u64],
        &[
            limits.structural_occurrences as u64,
            limits.structural_path_ordinals as u64,
        ],
    );
    let census_result = (|| {
        for (owner, definition) in module.definitions.iter() {
            pending.ensure(1, 0, acquired.allowance, observer)?;
            pending.frames.push(transport::PendingFrame {
                node: definition.root,
                depth: 0,
            });
            while let Some(frame) = pending.frames.last().copied() {
                transport::visit(observer, 1)?;
                operation(observer, 32)?;
                operation(observer, 2)?; // max-depth comparison and assignment
                pending.frames.pop();
                #[cfg(test)]
                neutral_front_window::mapped_error(
                    neutral_front_window::Site::B12CensusCall,
                    neutral_front_window::Site::B12CensusReturn,
                    || {
                        census_step(
                            &mut occurrences,
                            &mut paths,
                            frame.depth,
                            &limits,
                            &census_window,
                        )
                    },
                )?;
                #[cfg(not(test))]
                census_step(&mut occurrences, &mut paths, frame.depth, &limits)?;
                out.scalars.maximum_depth = out.scalars.maximum_depth.max(frame.depth);
                let node = module
                    .graph
                    .nodes
                    .get(frame.node)
                    .ok_or(Error::MissingObject)?;
                let helper = match node {
                    MonoCatNode::CatEval { closure, .. } => {
                        if !matches!(
                            module.graph.nodes.get(*closure),
                            Some(MonoCatNode::CatCurrentClosure)
                        ) {
                            increment(&mut out.retained.ord, owner)?;
                            out.retained.total = add(out.retained.total, 1)?;
                        } else {
                            operation(observer, 2)?; // checked addition, assignment
                            out.scalars.direct_calls = add(out.scalars.direct_calls, 1)?;
                        }
                        None
                    }
                    MonoCatNode::CatPrimitive {
                        primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                        ..
                    } => {
                        increment(&mut out.retained.trav, owner)?;
                        out.retained.total = add(out.retained.total, 1)?;
                        None
                    }
                    MonoCatNode::CatApplyStatic { .. } | MonoCatNode::CatTailRec { .. } => {
                        operation(observer, 2)?;
                        out.scalars.direct_calls = add(out.scalars.direct_calls, 1)?;
                        None
                    }
                    MonoCatNode::CatIterate { .. } => {
                        operation(observer, 2)?;
                        out.scalars.iterations = add(out.scalars.iterations, 1)?;
                        None
                    }
                    MonoCatNode::CatCurrentClosure => {
                        operation(observer, 2)?;
                        out.scalars.current_closures = add(out.scalars.current_closures, 1)?;
                        increment(&mut out.retained.current, owner)?;
                        None
                    }
                    MonoCatNode::CatFix { func } => {
                        *candidates
                            .get_mut(func.index())
                            .ok_or(Error::ExtentMismatch)? = 1;
                        Some(*func)
                    }
                    MonoCatNode::CatCurry { func, .. } => {
                        operation(observer, 1)?;
                        if module
                            .recursive_callable_sites
                            .get(frame.node)
                            .copied()
                            .unwrap_or(false)
                        {
                            *candidates
                                .get_mut(func.index())
                                .ok_or(Error::ExtentMismatch)? = 1;
                        }
                        Some(*func)
                    }
                    MonoCatNode::CatUncurry { func } => Some(*func),
                    MonoCatNode::CatConstant(_) => {
                        operation(observer, 4)?;
                        module
                            .static_definition_targets
                            .get(frame.node)
                            .and_then(|target| *target)
                            .map(|declaration| {
                                crate::compiler::callable_materialization::static_callable_target(
                                    module,
                                    declaration,
                                )
                                .map_err(|_| Error::ExtentMismatch)
                            })
                            .transpose()?
                    }
                    _ => None,
                };
                if let Some(helper) = helper {
                    increment(&mut out.local, owner)?;
                    increment(&mut out.helpers, helper)?;
                }
                let children = transport::child_count(node)?;
                if children > usize::from(u16::MAX) + 1 {
                    return Err(Error::ExtentMismatch);
                }
                if children == 0 {
                    continue;
                }
                let depth = add(frame.depth, 1)?;
                let start = pending.frames.len();
                pending.ensure(add(start, children)?, 0, acquired.allowance, observer)?;
                transport::visit(observer, mul(2, children)?)?;
                operation(observer, mul(4, children)?)?;
                let mut actual = 0usize;
                let mut mismatch = false;
                node.visit_children(|child| {
                    if actual >= children {
                        mismatch = true;
                        return;
                    }
                    pending
                        .frames
                        .push(transport::PendingFrame { node: child, depth });
                    actual += 1;
                });
                if mismatch || actual != children {
                    return Err(Error::ExtentMismatch);
                }
            }
        }
        for (current, candidate) in out.retained.current.iter_mut().zip(candidates) {
            if candidate == 0 {
                *current = 0;
            }
        }
        Ok(())
    })();
    #[cfg(test)]
    census_window.finish(&[occurrences as u64, paths as u64]);
    census_result?;
    operation(observer, 2)?; // retain the two already-computed window scalars
    out.scalars.occurrences = occurrences;
    out.scalars.path_elements = paths;
    Ok(out)
}

struct SeedBuffers {
    captured: Vec<TransportSeedV1>,
    requeried: Vec<TransportSeedV1>,
    bound: usize,
}

impl TransportSeedSink for SeedBuffers {
    fn capture(&mut self, seed: TransportSeedV1) -> Result<(), TransportError> {
        if self.captured.len() >= self.bound {
            return Err(TransportError::Limit);
        }
        self.captured.push(seed);
        Ok(())
    }
    fn requery(&mut self, seed: TransportSeedV1) -> Result<(), TransportError> {
        if self.requeried.len() >= self.bound {
            return Err(TransportError::Limit);
        }
        self.requeried.push(seed);
        Ok(())
    }
}

fn finalize_seeds(
    mut buffers: SeedBuffers,
    expected: usize,
    observer: &AuthorityObservationV1,
) -> Result<Vec<TransportSeedV1>, Error> {
    operation(observer, 4)?;
    if buffers.captured.len() != expected || buffers.requeried.len() != expected {
        return Err(Error::SeedRequeryMismatch);
    }
    observer
        .charge(AuthorityWorkV1::Ordering, expected)
        .map_err(|e| Error::Observed(observed_i2pa_error(observer, e.into())))?;
    buffers
        .captured
        .sort_unstable_by_key(|seed| (seed.key_kind, seed.key));
    for (captured, requeried) in buffers.captured.iter().zip(&buffers.requeried) {
        operation(observer, 10)?;
        if captured != requeried {
            return Err(Error::SeedRequeryMismatch);
        }
    }
    observer
        .charge(AuthorityWorkV1::Ordering, expected)
        .map_err(|e| Error::Observed(observed_i2pa_error(observer, e.into())))?;
    buffers.captured.sort_unstable_by_key(|s| {
        (
            s.dest_owner,
            s.helper,
            s.origin_owner,
            s.origin_node,
            s.key_kind,
            s.key,
        )
    });
    Ok(buffers.captured)
}

pub(super) fn acquire(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    authorize: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
) -> Result<Census, Error> {
    let source = CensusSource::acquired(acquired, observer)?;
    acquire_inner(
        &source,
        observer,
        authorize,
        #[cfg(test)]
        false,
        #[cfg(test)]
        None,
        #[cfg(test)]
        None,
    )
}

#[cfg(test)]
pub(super) fn acquire_with_seed_fault(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    authorize: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
) -> Result<Census, Error> {
    let source = CensusSource::acquired(acquired, observer)?;
    acquire_inner(&source, observer, authorize, true, None, None)
}

fn acquire_inner(
    acquired: &CensusSource<'_>,
    observer: &AuthorityObservationV1,
    authorize: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
    #[cfg(test)] seed_fault: bool,
    #[cfg(test)] walk_fault: Option<WalkFault>,
    #[cfg(test)] census_tamper: Option<CensusTamper>,
) -> Result<Census, Error> {
    let bound = {
        let parts = admission_parts(acquired, observer)?;
        // Two result-field reads, admission comparison and two bounded error
        // fields; the existing authorizer supplies the unchanged hard limit.
        operation(observer, 5)?;
        authorize(parts.total).map_err(Error::Observed)?;
        parts.sb
    };
    #[cfg(test)]
    let source_for_walk = CensusSource {
        allowance: match walk_fault {
            Some(WalkFault::ProducerFrames(bytes)) => Allowance {
                scratch_bytes: bytes,
            },
            _ => acquired.allowance,
        },
        ..*acquired
    };
    #[cfg(test)]
    let mut out = structural_census(&source_for_walk, observer)?;
    #[cfg(not(test))]
    let mut out = structural_census(acquired, observer)?;
    // Array and seed populations use Q_L2 logical-record admission.
    // Both seed requests coexist; the separate byte allowance covers frames.
    // Two headers, two requests, bound field and retained requested-capacity move.
    operation(observer, 6)?;
    out.retained.seed_requested = bound;
    let mut buffers = SeedBuffers {
        captured: reserve(bound)?,
        requeried: reserve(bound)?,
        bound,
    };
    let mut observed = None;
    #[allow(unused_mut)]
    let mut native = || {
        #[allow(unused_mut)]
        let mut native_transport = || {
            source_entry_transport::reconstruct_with_seeds(
                acquired.module,
                &mut |work, amount| {
                    let work = match work {
                        TransportWork::Visit => AuthorityWorkV1::RecordVisit,
                        TransportWork::Operation => AuthorityWorkV1::Operation,
                        TransportWork::Reserve => AuthorityWorkV1::RecordReservation,
                    };
                    observer.charge(work, amount).map_err(|e| {
                        observed = Some(observed_i2pa_error(observer, e.into()));
                    })
                },
                &mut buffers,
            )
        };
        #[cfg(test)]
        let result = neutral_front_window::transport_child(
            neutral_front_window::Site::TransportCaller,
            native_transport,
        );
        #[cfg(not(test))]
        let result = native_transport();
        result.map_err(|error| match error {
            TransportError::Invalid(reason) => Error::InvalidSourceTransport(reason),
            // A meter denial names its own meter and limit. The generic `Limit`
            // (checked arithmetic, an allocation request, the seed sink's bound)
            // is not a meter denial and is not reported as one.
            TransportError::QuotaExceeded(quota) => Error::TransportLimit {
                resource: match quota {
                    source_entry_transport::TransportQuota::Work => "B12-S source transport work",
                    source_entry_transport::TransportQuota::Reserve => {
                        "B12-S source transport reserve"
                    }
                },
                limit: quota.limit(),
            },
            TransportError::Limit => Error::Arithmetic,
            TransportError::ObservationInterrupted => Error::Observed(observed.unwrap_or(
                I2paErrorV1::AcquisitionCandidate(FailureKind::ExtentMismatch),
            )),
        })
    };
    #[cfg(test)]
    let checked = neutral_front_window::mapped_error(
        neutral_front_window::Site::B12TransportCall,
        neutral_front_window::Site::B12TransportReturn,
        native,
    )?;
    #[cfg(not(test))]
    let checked = native()?;
    operation(observer, 1)?;
    let expected = add(checked.results.len(), checked.uses.len())?;
    drop(checked);
    #[cfg(test)]
    if seed_fault {
        let seed = buffers.captured.first_mut().ok_or(Error::ExtentMismatch)?;
        seed.stage = seed.stage.checked_add(1).ok_or(Error::Arithmetic)?;
    }
    out.retained.seeds = finalize_seeds(buffers, expected, observer)?;
    operation(observer, 3)?; // repeated complete kind predicate
    let structural = acquired.transport.b12_kinds != [0; 3];
    // Cleared CB-WRITE-05 R1: after complete seeds, before fresh expected data.
    #[cfg(test)]
    if let Some(tamper) = census_tamper {
        tamper_census(&mut out, tamper)?;
    }
    let expected = independent::reconstruct(
        acquired.module,
        structural,
        acquired.allowance,
        observer,
        #[cfg(test)]
        walk_fault,
    )?;
    #[cfg(test)]
    let expected = release_owner(expected, observer, "c4 checker release");
    operation(observer, 2)?; // comparison extent selection and definition length
    #[allow(unused_mut)]
    let mut compare = || {
        independent::compare(
            &out,
            &expected,
            if structural {
                acquired.module.definitions.len()
            } else {
                0
            },
            observer,
        )
    };
    #[cfg(test)]
    neutral_front_window::mapped_error(
        neutral_front_window::Site::B12CensusCompareCall,
        neutral_front_window::Site::B12CensusCompareReturn,
        compare,
    )?;
    #[cfg(not(test))]
    compare()?;
    Ok(out)
}

impl Census {
    /// R2: L/k/t stay alive until the independent reverse catalogue finishes.
    /// Reuse t's allocation for the retained bit mask; do not build a new one.
    pub(super) fn finish(
        mut self,
        weights: CheckedWeights,
        observer: &AuthorityObservationV1,
    ) -> Result<Retained, Error> {
        operation(observer, 3)?; // two extent checks and one owning move
        if weights.origin_catalogue.len() != self.retained.ord.len()
            || weights.max_origin_list.len() != self.retained.ord.len()
        {
            return Err(Error::ExtentMismatch);
        }
        self.retained.weights = Some(weights);
        operation(observer, self.retained.current.len())?;
        for current in &mut self.retained.current {
            *current = usize::from(*current != 0);
        }
        let Self {
            retained,
            local,
            helpers,
            scalars,
        } = self;
        #[cfg(test)]
        observer.operation_boundary("c4 local release", false);
        drop((local, helpers, scalars));
        #[cfg(test)]
        observer.operation_boundary("c4 local release", true);
        Ok(retained)
    }

    /// C4 Slice 3: `finish`, plus the checked scan totals. Before the current
    /// counts become a bit mask, W_cc sums the candidate-masked counts
    /// (Operation d). The six checked walk scalars and W_cc then move into one
    /// owned `ScanTotals` (Operation 7), which never enters the Retained census.
    pub(super) fn finish_with_totals(
        mut self,
        weights: CheckedWeights,
        observer: &AuthorityObservationV1,
    ) -> Result<(Retained, ScanTotals), Error> {
        operation(observer, 3)?; // two extent checks and one owning move
        if weights.origin_catalogue.len() != self.retained.ord.len()
            || weights.max_origin_list.len() != self.retained.ord.len()
        {
            return Err(Error::ExtentMismatch);
        }
        self.retained.weights = Some(weights);
        operation(observer, self.retained.current.len())?;
        let mut current_closure_work = 0usize;
        for current in &self.retained.current {
            current_closure_work = add(current_closure_work, *current)?;
        }
        operation(observer, self.retained.current.len())?;
        for current in &mut self.retained.current {
            *current = usize::from(*current != 0);
        }
        let Self {
            retained,
            local,
            helpers,
            scalars,
        } = self;
        operation(observer, 7)?; // six walk scalars and W_cc
        let totals = ScanTotals {
            occurrences: scalars.occurrences,
            path_elements: scalars.path_elements,
            maximum_depth: scalars.maximum_depth,
            direct_calls: scalars.direct_calls,
            iterations: scalars.iterations,
            current_closures: scalars.current_closures,
            current_closure_work,
        };
        #[cfg(test)]
        observer.operation_boundary("c4 local release", false);
        drop((local, helpers, scalars));
        #[cfg(test)]
        observer.operation_boundary("c4 local release", true);
        Ok((retained, totals))
    }
}

// Same native mutation/check order as the original loop body. Diagnostics do
// not supply an error, a limit, or the checked multiplication operand.
fn census_step(
    occurrences: &mut usize,
    paths: &mut usize,
    depth: usize,
    limits: &crate::compiler::callable_materialization::TopologyLimits,
    #[cfg(test)] window: &neutral_front_window::Guard,
) -> Result<(), Error> {
    #[cfg(test)]
    let before = [*occurrences as u64, *paths as u64];
    #[cfg(test)]
    let mut site = neutral_front_window::Site::B12CensusOccurrenceAdd;
    #[cfg(test)]
    let mut operand_state = 0;
    #[cfg(test)]
    let mut operand = None;
    let result = (|| {
        *occurrences = add(*occurrences, 1)?;
        #[cfg(test)]
        {
            site = neutral_front_window::Site::B12CensusPathAdd;
        }
        *paths = add(*paths, depth)?;
        #[cfg(test)]
        {
            site = neutral_front_window::Site::B12CensusOccurrenceLimit;
        }
        if *occurrences > limits.structural_occurrences {
            return Err(Error::TransportLimit {
                resource: "B12-S structural occurrences",
                limit: limits.structural_occurrences,
            });
        }
        #[cfg(test)]
        {
            site = neutral_front_window::Site::B12CensusPathMultiply;
        }
        let doubled = match mul(2, *paths) {
            Ok(value) => value,
            Err(error) => {
                #[cfg(test)]
                {
                    operand_state = 2;
                }
                return Err(error);
            }
        };
        #[cfg(test)]
        {
            operand_state = 1;
            operand = Some(doubled);
            site = neutral_front_window::Site::B12CensusPathLimit;
        }
        if doubled > limits.structural_path_ordinals {
            return Err(Error::TransportLimit {
                resource: "B12-S structural paths",
                limit: limits.structural_path_ordinals,
            });
        }
        Ok(())
    })();
    #[cfg(test)]
    {
        window.census_operand(operand_state, operand);
        let after = [*occurrences as u64, *paths as u64];
        if result.is_err() {
            use neutral_front_window::Site;
            let info = match site {
                Site::B12CensusOccurrenceAdd => Some((71, 1, None, Some(1))),
                Site::B12CensusPathAdd => Some((71, 2, None, Some(depth))),
                Site::B12CensusOccurrenceLimit => Some((
                    70,
                    1,
                    Some(limits.structural_occurrences),
                    Some(*occurrences),
                )),
                Site::B12CensusPathMultiply => Some((71, 3, None, None)),
                Site::B12CensusPathLimit => {
                    Some((70, 3, Some(limits.structural_path_ordinals), operand))
                }
                _ => None,
            };
            if let Some((code, resource, limit, amount)) = info {
                window.refusal(
                    site,
                    &before,
                    &after,
                    neutral_front_window::census_info(
                        Site::B12StructuralCensus,
                        code,
                        resource,
                        limit,
                        amount,
                    ),
                );
            } else {
                window.invalidate();
            }
        } else {
            window.observe(
                neutral_front_window::Site::B12CensusSuccess,
                &before,
                &after,
            );
        }
    }
    result
}

/// CB-WRITE-05 test-only producer-census change, applied once after seeds and
/// before the independent checker. It never touches the checker, its inputs
/// or any limit. `owner` is a dense definition index from fixture authority.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum CensusTamper {
    /// Add one to one array cell, the total or one scalar.
    Increment { part: CensusPart, owner: usize },
    /// Remove an array's last cell, or append one zero cell.
    Length { part: CensusPart, longer: bool },
    /// C4-B2: ord[owner] and total together.
    OrdinaryWithTotal { owner: usize },
    /// C4-B2: local[owner] and helpers[helper] together.
    LocalWithHelpers { owner: usize, helper: usize },
}

#[cfg(test)]
fn tamper_census(census: &mut Census, tamper: CensusTamper) -> Result<(), Error> {
    fn one_more(value: &mut usize) -> Result<(), Error> {
        *value = add(*value, 1)?;
        Ok(())
    }
    fn cell(values: &mut [usize], index: usize) -> Result<&mut usize, Error> {
        values.get_mut(index).ok_or(Error::ExtentMismatch)
    }
    fn column(census: &mut Census, part: CensusPart) -> Result<&mut Vec<usize>, Error> {
        Ok(match part {
            CensusPart::Ordinary => &mut census.retained.ord,
            CensusPart::Traversal => &mut census.retained.trav,
            CensusPart::Current => &mut census.retained.current,
            CensusPart::Local => &mut census.local,
            CensusPart::Helpers => &mut census.helpers,
            _ => return Err(Error::ExtentMismatch),
        })
    }
    match tamper {
        CensusTamper::Increment { part, owner } => match part {
            CensusPart::Ordinary
            | CensusPart::Traversal
            | CensusPart::Current
            | CensusPart::Local
            | CensusPart::Helpers => one_more(cell(column(census, part)?, owner)?),
            CensusPart::Total => one_more(&mut census.retained.total),
            CensusPart::Occurrences => one_more(&mut census.scalars.occurrences),
            CensusPart::PathElements => one_more(&mut census.scalars.path_elements),
            CensusPart::MaximumDepth => one_more(&mut census.scalars.maximum_depth),
            CensusPart::DirectCalls => one_more(&mut census.scalars.direct_calls),
            CensusPart::Iterations => one_more(&mut census.scalars.iterations),
            CensusPart::CurrentClosures => one_more(&mut census.scalars.current_closures),
        },
        CensusTamper::Length { part, longer } => {
            let values = column(census, part)?;
            if longer {
                values.push(0);
            } else {
                values.pop().ok_or(Error::ExtentMismatch)?;
            }
            Ok(())
        }
        CensusTamper::OrdinaryWithTotal { owner } => {
            one_more(cell(&mut census.retained.ord, owner)?)?;
            one_more(&mut census.retained.total)
        }
        CensusTamper::LocalWithHelpers { owner, helper } => {
            one_more(cell(&mut census.local, owner)?)?;
            one_more(cell(&mut census.helpers, helper)?)
        }
    }
}

#[cfg(test)]
#[path = "i2p_b12_census_window_tests.rs"]
mod census_window_tests;

#[cfg(test)]
#[path = "i2p_c4_component_tests.rs"]
mod c4_component_tests;

/// Test-only boundary controls; never selected from program data.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum WalkFault {
    ProducerFrames(usize),
    CheckerFrames(usize),
    CheckerCounters { occurrences: usize, paths: usize },
}

/// Field drop order brackets actual owned storage destruction on success/error.
/// Test-only observer plumbing; no native work, reservation or authority change.
#[cfg(test)]
pub(in super::super) struct ReleaseOwner<T> {
    before: ReleaseMark,
    value: T,
    after: ReleaseMark,
}
#[cfg(test)]
struct ReleaseMark {
    observer: AuthorityObservationV1,
    name: &'static str,
    after: bool,
}
#[cfg(test)]
impl Drop for ReleaseMark {
    fn drop(&mut self) {
        self.observer.operation_boundary(self.name, self.after);
    }
}
#[cfg(test)]
impl<T> std::ops::Deref for ReleaseOwner<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
#[cfg(test)]
impl<T> std::ops::DerefMut for ReleaseOwner<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}
#[cfg(test)]
pub(in super::super) fn release_owner<T>(
    value: T,
    observer: &AuthorityObservationV1,
    name: &'static str,
) -> ReleaseOwner<T> {
    ReleaseOwner {
        before: ReleaseMark {
            observer: observer.clone(),
            name,
            after: false,
        },
        value,
        after: ReleaseMark {
            observer: observer.clone(),
            name,
            after: true,
        },
    }
}
