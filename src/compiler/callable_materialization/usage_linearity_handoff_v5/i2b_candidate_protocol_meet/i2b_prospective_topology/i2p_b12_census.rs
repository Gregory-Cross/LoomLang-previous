//! C3 source-only census, captured transport seeds and early storage authority.
//! No A product or V4 candidate rule supplies these populations.

use super::*;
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
pub(in super::super) struct Retained {
    pub(in super::super) ord: Vec<usize>,
    pub(in super::super) trav: Vec<usize>,
    pub(in super::super) current: Vec<usize>,
    pub(in super::super) total: usize,
    pub(in super::super) seeds: Vec<TransportSeedV1>,
}

pub(super) struct Census {
    pub(super) retained: Retained,
    pub(super) local: Vec<usize>,
    pub(super) helpers: Vec<usize>,
}

fn mul(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_mul(b).ok_or(Error::Arithmetic)
}

fn sum(values: impl IntoIterator<Item = usize>) -> Result<usize, Error> {
    values.into_iter().try_fold(0, add)
}

/// Exact checked arithmetic; a saturated reservation is never permission to
/// allocate. This is separate from the later whole-predecessor authorizer.
fn storage_bound(acquired: &Acquired<'_>) -> Result<usize, Error> {
    let x = acquired.extents.transport;
    let structural = x.b12_kinds != [0; 3];
    let resident = sum([
        acquired.extents.source_records,
        acquired
            .extents
            .old
            .as_ref()
            .map(super::resident)
            .transpose()?
            .unwrap_or(0),
        super::resident(&acquired.extents.fresh)?,
        16,
        acquired.extents.fixture_ordinals,
    ])?;
    let walk = add(
        resident,
        if structural {
            add(mul(6, x.definitions)?, 1)?
        } else {
            0
        },
    )?;
    let checker = if x.selected {
        sum([
            mul(4, x.graph_nodes)?,
            x.child_edges,
            1,
            x.roots,
            x.origins,
            x.census_lets,
            x.census_lambdas,
            x.census_lambda_layers,
            mul(3, x.definitions)?,
            x.stages,
            x.parameters,
            mul(2, x.references)?,
            mul(3, x.application_calls)?,
            mul(4, x.bindings)?,
            mul(3, x.binding_uses)?,
        ])?
    } else {
        x.roots
    };
    let checking = sum([
        resident,
        if structural {
            add(mul(5, x.definitions)?, 1)?
        } else {
            0
        },
        checker,
        mul(2, seed_bound(x)?)?,
    ])?;
    Ok(walk.max(checking))
}

fn seed_bound(x: transport::Extents) -> Result<usize, Error> {
    if x.selected {
        add(x.application_calls, x.binding_uses)
    } else {
        Ok(0)
    }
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
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
) -> Result<Census, Error> {
    let module = acquired.module;
    let structural = acquired.extents.transport.b12_kinds != [0; 3];
    let d = if structural {
        module.definitions.len()
    } else {
        0
    };
    // Per-definition initialization, disposal and the final current mask are
    // paid before the six arrays are materialized, including later refusals.
    transport::visit(observer, mul(2, d)?)?;
    operation(observer, mul(8, d)?)?;
    let mut out = Census {
        retained: Retained {
            ord: zeros(d)?,
            trav: zeros(d)?,
            current: zeros(d)?,
            total: 0,
            seeds: Vec::new(),
        },
        local: zeros(d)?,
        helpers: zeros(d)?,
    };
    let mut candidates = zeros(d)?;
    if !structural {
        return Ok(out);
    }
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
                    MonoCatNode::CatCurrentClosure => {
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
    acquire_inner(
        acquired,
        observer,
        authorize,
        #[cfg(test)]
        false,
    )
}

#[cfg(test)]
pub(super) fn acquire_with_seed_fault(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    authorize: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
) -> Result<Census, Error> {
    acquire_inner(acquired, observer, authorize, true)
}

fn acquire_inner(
    acquired: &Acquired<'_>,
    observer: &AuthorityObservationV1,
    authorize: &mut dyn FnMut(usize) -> Result<(), I2paErrorV1>,
    #[cfg(test)] seed_fault: bool,
) -> Result<Census, Error> {
    // Constant checked arithmetic covers both peak branches and every source
    // scalar conversion before the first new allocation.
    operation(observer, 96)?;
    authorize(storage_bound(acquired)?).map_err(Error::Observed)?;
    let mut out = structural_census(acquired, observer)?;
    let bound = seed_bound(acquired.extents.transport)?;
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
            TransportError::Limit => Error::TransportLimit {
                resource: "B12-S source transport",
                limit: 1_048_576,
            },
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
    Ok(out)
}

impl Census {
    /// R2: L/k/t stay alive until the independent reverse catalogue finishes.
    /// Reuse t's allocation for the retained bit mask; do not build a new one.
    pub(super) fn finish(mut self, observer: &AuthorityObservationV1) -> Result<Retained, Error> {
        operation(observer, self.retained.current.len())?;
        for current in &mut self.retained.current {
            *current = usize::from(*current != 0);
        }
        Ok(self.retained)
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

#[cfg(test)]
#[path = "i2p_b12_census_window_tests.rs"]
mod census_window_tests;
