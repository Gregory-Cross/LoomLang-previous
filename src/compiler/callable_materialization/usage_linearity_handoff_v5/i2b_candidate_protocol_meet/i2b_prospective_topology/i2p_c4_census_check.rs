//! C4 independently reconstructed source census. Unapplied integration draft.
//!
//! This module is a child of b12. It owns its expected arrays and reconstructs
//! from source in reverse definition order. It never calls structural_census
//! or reads producer array values while constructing the expected result.

use super::*;

/// Own all six independently reconstructed arrays until comparison returns.
/// The recursive mask is an input to the expected current-closure column;
/// it is retained scratch, not an additional semantic comparison column.
pub(super) struct Reconstruction {
    pub(super) census: Census,
    _recursive_members: Vec<usize>,
}

pub(super) fn reconstruct(
    module: &MonoCatModule,
    structural: bool,
    allowance: Allowance,
    observer: &AuthorityObservationV1,
    #[cfg(test)] walk_fault: Option<WalkFault>,
) -> Result<Reconstruction, Error> {
    operation(observer, 2)?; // selected definition length
    let definitions = if structural {
        module.definitions.len()
    } else {
        0
    };
    transport::visit(observer, mul(2, definitions)?)?;
    operation(observer, mul(8, definitions)?)?;
    // Six scalar initializations and their prepaid disposal on every exit.
    operation(observer, 12)?;
    operation(observer, 20)?; // six header/request/resize lifetimes, seed header, weight tag
    operation(observer, 1)?; // requested-seed metadata initialization
    let mut expected = Census {
        retained: Retained {
            ord: zeros(definitions)?,
            trav: zeros(definitions)?,
            current: zeros(definitions)?,
            total: 0,
            seeds: Vec::new(),
            seed_requested: 0,
            weights: None,
        },
        local: zeros(definitions)?,
        helpers: zeros(definitions)?,
        scalars: WalkScalars::default(),
    };
    let mut recursive_members = zeros(definitions)?;
    if !structural {
        operation(observer, 2)?; // two owning result-field moves
        return Ok(Reconstruction {
            census: expected,
            _recursive_members: recursive_members,
        });
    }

    #[cfg(test)]
    let allowance = match walk_fault {
        Some(WalkFault::CheckerFrames(bytes)) => Allowance {
            scratch_bytes: bytes,
        },
        _ => allowance,
    };
    #[cfg(test)]
    if let Some(WalkFault::CheckerCounters { occurrences, paths }) = walk_fault {
        expected.scalars.occurrences = occurrences;
        expected.scalars.path_elements = paths;
    }
    let limits = crate::compiler::callable_materialization::TopologyLimits::default();
    let mut frontier = transport::Pending::default();
    #[cfg(test)]
    let window = neutral_front_window::Guard::open(
        7,
        neutral_front_window::Site::B12IndependentCensus,
        neutral_front_window::key(&expected.scalars.occurrences),
        &[
            expected.scalars.occurrences as u64,
            expected.scalars.path_elements as u64,
        ],
        &[
            limits.structural_occurrences as u64,
            limits.structural_path_ordinals as u64,
        ],
    );
    // Close the window before propagating any error, including work or frame
    // refusal. Diagnostic capacity can never select the native result.
    let walk: Result<(), Error> = (|| {
        for (owner, definition) in module.definitions.iter().rev() {
            frontier.ensure(1, 0, allowance, observer)?;
            frontier.frames.push(transport::PendingFrame {
                node: definition.root,
                depth: 0,
            });
            while let Some(frame) = frontier.frames.last().copied() {
                transport::visit(observer, 1)?;
                operation(observer, 32)?;
                // The max comparison and assignment are additional to C3's walk.
                operation(observer, 2)?;
                frontier.frames.pop();

                #[cfg(test)]
                neutral_front_window::mapped_error(
                    neutral_front_window::Site::B12IndependentCensusCall,
                    neutral_front_window::Site::B12IndependentCensusReturn,
                    || {
                        independent_census_step(
                            &mut expected.scalars.occurrences,
                            &mut expected.scalars.path_elements,
                            frame.depth,
                            &limits,
                            &window,
                        )
                    },
                )?;
                #[cfg(not(test))]
                independent_census_step(
                    &mut expected.scalars.occurrences,
                    &mut expected.scalars.path_elements,
                    frame.depth,
                    &limits,
                )?;
                expected.scalars.maximum_depth = expected.scalars.maximum_depth.max(frame.depth);
                let value = module
                    .graph
                    .nodes
                    .get(frame.node)
                    .ok_or(Error::MissingObject)?;

                // Classify the source occurrence afresh. A current-closure read is
                // counted before its later recursive-membership mask is applied.
                match value {
                    MonoCatNode::CatApplyStatic { .. } | MonoCatNode::CatTailRec { .. } => {
                        operation(observer, 2)?;
                        expected.scalars.direct_calls = add(expected.scalars.direct_calls, 1)?;
                    }
                    MonoCatNode::CatIterate { .. } => {
                        operation(observer, 2)?;
                        expected.scalars.iterations = add(expected.scalars.iterations, 1)?;
                    }
                    MonoCatNode::CatCurrentClosure => {
                        operation(observer, 2)?;
                        expected.scalars.current_closures =
                            add(expected.scalars.current_closures, 1)?;
                        let count = expected
                            .retained
                            .current
                            .get_mut(owner.index())
                            .ok_or(Error::ExtentMismatch)?;
                        *count = add(*count, 1)?;
                    }
                    MonoCatNode::CatEval { closure, .. } => {
                        if matches!(
                            module.graph.nodes.get(*closure),
                            Some(MonoCatNode::CatCurrentClosure)
                        ) {
                            operation(observer, 2)?;
                            expected.scalars.direct_calls = add(expected.scalars.direct_calls, 1)?;
                        } else {
                            let count = expected
                                .retained
                                .ord
                                .get_mut(owner.index())
                                .ok_or(Error::ExtentMismatch)?;
                            *count = add(*count, 1)?;
                            expected.retained.total = add(expected.retained.total, 1)?;
                        }
                    }
                    MonoCatNode::CatPrimitive {
                        primitive: PrimitiveId::OptionMap | PrimitiveId::VectorMap,
                        ..
                    } => {
                        let count = expected
                            .retained
                            .trav
                            .get_mut(owner.index())
                            .ok_or(Error::ExtentMismatch)?;
                        *count = add(*count, 1)?;
                        expected.retained.total = add(expected.retained.total, 1)?;
                    }
                    _ => {}
                }

                // Resolve a construction target independently of the producer's
                // local/helpers arrays, including the static initializer adapter.
                let target = match value {
                    MonoCatNode::CatFix { func } => {
                        *recursive_members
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
                            *recursive_members
                                .get_mut(func.index())
                                .ok_or(Error::ExtentMismatch)? = 1;
                        }
                        Some(*func)
                    }
                    MonoCatNode::CatUncurry { func } => Some(*func),
                    MonoCatNode::CatConstant(_) => {
                        operation(observer, 4)?;
                        match module
                            .static_definition_targets
                            .get(frame.node)
                            .and_then(|x| *x)
                        {
                            Some(declaration) => Some(
                                crate::compiler::callable_materialization::static_callable_target(
                                    module,
                                    declaration,
                                )
                                .map_err(|_| Error::ExtentMismatch)?,
                            ),
                            None => None,
                        }
                    }
                    _ => None,
                };
                if let Some(helper) = target {
                    let local = expected
                        .local
                        .get_mut(owner.index())
                        .ok_or(Error::ExtentMismatch)?;
                    *local = add(*local, 1)?;
                    let produced = expected
                        .helpers
                        .get_mut(helper.index())
                        .ok_or(Error::ExtentMismatch)?;
                    *produced = add(*produced, 1)?;
                }

                let children = transport::child_count(value)?;
                if children > usize::from(u16::MAX) + 1 {
                    return Err(Error::ExtentMismatch);
                }
                if children != 0 {
                    let next_depth = add(frame.depth, 1)?;
                    let needed = add(frontier.frames.len(), children)?;
                    frontier.ensure(needed, 0, allowance, observer)?;
                    transport::visit(observer, mul(2, children)?)?;
                    operation(observer, mul(4, children)?)?;
                    let mut written = 0usize;
                    let mut overrun = false;
                    value.visit_children(|node| {
                        if written == children {
                            overrun = true;
                        } else {
                            frontier.frames.push(transport::PendingFrame {
                                node,
                                depth: next_depth,
                            });
                            written += 1;
                        }
                    });
                    if overrun || written != children {
                        return Err(Error::ExtentMismatch);
                    }
                }
            }
        }
        Ok(())
    })();
    #[cfg(test)]
    window.finish(&[
        expected.scalars.occurrences as u64,
        expected.scalars.path_elements as u64,
    ]);
    walk?;
    // This independent side retains the six arrays through reconstruction.
    // Cleanup/mask work was prepaid with the initialization allowance.
    for (member, current) in recursive_members.iter().zip(&mut expected.retained.current) {
        if *member == 0 {
            *current = 0;
        }
    }
    operation(observer, 2)?; // two owning result-field moves
    Ok(Reconstruction {
        census: expected,
        _recursive_members: recursive_members,
    })
}

fn mismatch(array: CensusPart, owner: Option<DefId>, expected: usize, actual: usize) -> Error {
    #[cfg(test)]
    {
        use neutral_front_window::{Site, predicate_refusal};
        let selector = match array {
            CensusPart::Ordinary => 1,
            CensusPart::Traversal => 2,
            CensusPart::Current => 3,
            CensusPart::Local => 4,
            CensusPart::Helpers => 5,
            CensusPart::Total => 6,
            CensusPart::Occurrences => 7,
            CensusPart::PathElements => 8,
            CensusPart::MaximumDepth => 9,
            CensusPart::DirectCalls => 10,
            CensusPart::Iterations => 11,
            CensusPart::CurrentClosures => 12,
        };
        let payload = [
            selector,
            u64::from(owner.is_some()),
            owner.map(|id| id.index() as u64).unwrap_or(0),
            expected as u64,
            actual as u64,
        ];
        predicate_refusal(
            Site::B12CensusMismatch,
            72,
            selector,
            &payload,
            Some(expected as u64),
            Some(actual as u64),
        );
    }
    Error::Observed(I2paErrorV1::B12CensusMismatch {
        array,
        owner,
        expected,
        actual,
    })
}

/// Complete extents first, then all five arrays and all seven scalar values.
/// The caller owns the two reconstructed products until this returns. No zip
/// can turn a short side into equality; a refusal performs no normalization.
pub(super) fn compare(
    retained: &Census,
    reconstructed: &Reconstruction,
    definitions: usize,
    observer: &AuthorityObservationV1,
) -> Result<(), Error> {
    // One expected-census field borrow; ten length checks; one bounded mismatch's four fields plus its DefId
    // conversion; multiply/add for the comparison component; five stack view
    // triples (tag + two two-word slices); seven scalar triples. This is a
    // literal upper account, prepaid even if the first mismatch returns.
    const HEADER: usize = 1 + 10 + 5 + 2;
    const COLUMN_VIEW_FIELDS: usize = 5 * (1 + 2 + 2);
    const SCALAR_VIEW_FIELDS: usize = 7 * 3;
    operation(observer, HEADER + COLUMN_VIEW_FIELDS + SCALAR_VIEW_FIELDS)?;
    let expected = &reconstructed.census;
    let columns = [
        (
            CensusPart::Ordinary,
            retained.retained.ord.as_slice(),
            expected.retained.ord.as_slice(),
        ),
        (
            CensusPart::Traversal,
            retained.retained.trav.as_slice(),
            expected.retained.trav.as_slice(),
        ),
        (
            CensusPart::Current,
            retained.retained.current.as_slice(),
            expected.retained.current.as_slice(),
        ),
        (
            CensusPart::Local,
            retained.local.as_slice(),
            expected.local.as_slice(),
        ),
        (
            CensusPart::Helpers,
            retained.helpers.as_slice(),
            expected.helpers.as_slice(),
        ),
    ];
    for (part, actual, wanted) in &columns {
        if actual.len() != definitions {
            return Err(mismatch(*part, None, definitions, actual.len()));
        }
        if wanted.len() != definitions {
            return Err(mismatch(*part, None, definitions, wanted.len()));
        }
    }
    let comparisons = add(mul(5, definitions)?, 7)?;
    operation(observer, comparisons)?;
    for (part, actual, wanted) in columns {
        for index in 0..definitions {
            if actual[index] != wanted[index] {
                return Err(mismatch(
                    part,
                    Some(DefId::new(index)),
                    wanted[index],
                    actual[index],
                ));
            }
        }
    }
    for (part, actual, wanted) in [
        (
            CensusPart::Total,
            retained.retained.total,
            expected.retained.total,
        ),
        (
            CensusPart::Occurrences,
            retained.scalars.occurrences,
            expected.scalars.occurrences,
        ),
        (
            CensusPart::PathElements,
            retained.scalars.path_elements,
            expected.scalars.path_elements,
        ),
        (
            CensusPart::MaximumDepth,
            retained.scalars.maximum_depth,
            expected.scalars.maximum_depth,
        ),
        (
            CensusPart::DirectCalls,
            retained.scalars.direct_calls,
            expected.scalars.direct_calls,
        ),
        (
            CensusPart::Iterations,
            retained.scalars.iterations,
            expected.scalars.iterations,
        ),
        (
            CensusPart::CurrentClosures,
            retained.scalars.current_closures,
            expected.scalars.current_closures,
        ),
    ] {
        if actual != wanted {
            return Err(mismatch(part, None, wanted, actual));
        }
    }
    Ok(())
}

// Checker-owned native guard. This shares the primitive checked arithmetic
// convention, never the producer walker, arrays or reconstructed result.
pub(super) fn independent_census_step(
    occurrences: &mut usize,
    paths: &mut usize,
    depth: usize,
    limits: &crate::compiler::callable_materialization::TopologyLimits,
    #[cfg(test)] window: &neutral_front_window::Guard,
) -> Result<(), Error> {
    #[cfg(test)]
    let before = [*occurrences as u64, *paths as u64];
    #[cfg(test)]
    let mut site = neutral_front_window::Site::B12IndependentCensusOccurrenceAdd;
    #[cfg(test)]
    let mut operand_state = 0;
    #[cfg(test)]
    let mut operand = None;
    let result = (|| {
        *occurrences = add(*occurrences, 1)?;
        #[cfg(test)]
        {
            site = neutral_front_window::Site::B12IndependentCensusPathAdd;
        }
        *paths = add(*paths, depth)?;
        #[cfg(test)]
        {
            site = neutral_front_window::Site::B12IndependentCensusOccurrenceLimit;
        }
        if *occurrences > limits.structural_occurrences {
            return Err(Error::TransportLimit {
                resource: "B12-S structural occurrences",
                limit: limits.structural_occurrences,
            });
        }
        #[cfg(test)]
        {
            site = neutral_front_window::Site::B12IndependentCensusPathMultiply;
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
            site = neutral_front_window::Site::B12IndependentCensusPathLimit;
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
                Site::B12IndependentCensusOccurrenceAdd => Some((71, 1, None, Some(1))),
                Site::B12IndependentCensusPathAdd => Some((71, 2, None, Some(depth))),
                Site::B12IndependentCensusOccurrenceLimit => Some((
                    70,
                    1,
                    Some(limits.structural_occurrences),
                    Some(*occurrences),
                )),
                Site::B12IndependentCensusPathMultiply => Some((71, 3, None, None)),
                Site::B12IndependentCensusPathLimit => {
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
                        Site::B12IndependentCensus,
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
                neutral_front_window::Site::B12IndependentCensusSuccess,
                &before,
                &after,
            );
        }
    }
    result
}

#[cfg(test)]
#[path = "i2p_c4_census_window_tests.rs"]
mod window_tests;
