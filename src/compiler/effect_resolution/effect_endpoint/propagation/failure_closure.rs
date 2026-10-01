//! Complete finite may-failure membership from source equations and endpoint facts.
//!
//! Ordered projections keep their recursive markers. Membership instead solves
//! the checked dependency equations over four cases and one unknown bit; it
//! never reads a retained definition/vertex may-failure index or unfolds an SCC.
use super::*;
use crate::compiler::effect_resolution::DefinitionMayFailureIndex;

mod coordinate_index;
pub(super) mod seed_acquisition;
pub(super) use coordinate_index::CoordinateIndex;

#[derive(Debug)]
pub(super) enum Error<E> {
    Source(EndpointPropagationError),
    Work(E),
    ArithmeticOverflow,
}
impl<E> From<EndpointPropagationError> for Error<E> {
    fn from(error: EndpointPropagationError) -> Self {
        Self::Source(error)
    }
}

const CASES: [RecoverableFailureIdentity; 4] = [
    RecoverableFailureIdentity::IntegerOverflow,
    RecoverableFailureIdentity::IntegerDivisionByZero,
    RecoverableFailureIdentity::InvalidBounds,
    RecoverableFailureIdentity::AllocationFailure,
];
const UNKNOWN: u8 = 1 << 4;

fn case_bit(case: RecoverableFailureIdentity) -> u8 {
    match case {
        RecoverableFailureIdentity::IntegerOverflow => 1,
        RecoverableFailureIdentity::IntegerDivisionByZero => 2,
        RecoverableFailureIdentity::InvalidBounds => 4,
        RecoverableFailureIdentity::AllocationFailure => 8,
    }
}

// Work units are finite source/graph operations, using the existing V4 logical
// meters. In particular, every union authorizes both inspections and the write
// together, before any of them takes place. There is no new quota or identity.
const UNION_WORK: usize = 3;
fn union<E>(
    values: &mut [u8],
    source: usize,
    target: usize,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, Error<E>> {
    charge(UNION_WORK).map_err(Error::Work)?;
    let next = values[source] | values[target];
    let changed = next != values[source];
    values[source] = next;
    Ok(changed)
}

fn seed<E>(
    expression: &OrderedFailureExpr,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<u8, Error<E>> {
    charge(1).map_err(Error::Work)?;
    let mut pending = vec![expression];
    let mut bits = 0;
    while let Some(current) = pending.pop() {
        charge(1).map_err(Error::Work)?;
        match current {
            OrderedFailureExpr::Empty => {}
            OrderedFailureExpr::Case(case) => bits |= case_bit(*case),
            OrderedFailureExpr::PrioritizedCases(cases) => {
                for case in cases.iter() {
                    charge(1).map_err(Error::Work)?;
                    bits |= case_bit(*case);
                }
            }
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                charge(children.len()).map_err(Error::Work)?;
                pending.extend(children.iter().rev());
            }
            OrderedFailureExpr::Repeat(child)
            | OrderedFailureExpr::RecursiveScc { body: child, .. } => {
                charge(1).map_err(Error::Work)?;
                pending.push(child);
            }
            OrderedFailureExpr::UnknownOrdered => bits |= UNKNOWN,
        }
    }
    Ok(bits)
}

// The original source entrance retains its historical logical ledger. Only
// the additional completed-control entrance uses the checked coordinate index.
enum Index<'a> {
    Historical(BTreeMap<&'a PropagatedLocalAnchor, usize>),
    Completed(CoordinateIndex<'a>),
}
impl Index<'_> {
    fn get<E>(
        &self,
        anchor: &PropagatedLocalAnchor,
        charge: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<usize, Error<E>> {
        match self {
            Self::Historical(map) => map
                .get(anchor)
                .copied()
                .ok_or_else(|| EndpointPropagationError::IncompleteCoordinateInventory.into()),
            Self::Completed(index) => index.get(anchor, charge),
        }
    }
}

pub(super) struct Closure<'a> {
    by_anchor: Index<'a>,
    values: Vec<u8>,
}
impl Closure<'_> {
    pub(super) fn index<E>(
        &self,
        anchor: &PropagatedLocalAnchor,
        charge: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<DefinitionMayFailureIndex, Error<E>> {
        // Preserve the source entrance's single fixed debit. The completed
        // entrance charges its scalar bucket/candidate/path lookup explicitly.
        let fixed = match &self.by_anchor {
            Index::Historical(_) => 1 + CASES.len(),
            Index::Completed(_) => CASES.len(),
        };
        charge(fixed).map_err(Error::Work)?;
        let index = self.by_anchor.get(anchor, charge)?;
        let bits = self.values[index];
        let mut known_cases = CASES
            .iter()
            .copied()
            .filter(|case| bits & case_bit(*case) != 0)
            .collect::<Vec<_>>();
        // Preserve the existing DefinitionMayFailureIndex enum ordering.
        known_cases.sort();
        Ok(DefinitionMayFailureIndex {
            known_cases: known_cases.into_boxed_slice(),
            contains_unknown: bits & UNKNOWN != 0,
        })
    }
}

pub(super) fn reconstruct<'a, E>(
    base: &EndpointRefinementTransaction,
    topology: &'a PropagationTopology,
    facts: &PropagatedFactTable,
    reverse: bool,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Closure<'a>, Error<E>> {
    reconstruct_impl(base, topology, facts, None, &[], reverse, charge)
}

// The completed entrance consumes its already checked index. Its topology
// comes from that exact immutable borrow, never a separately supplied peer of
// the same length. Independent checking constructs a fresh index and closure.
pub(super) fn reconstruct_with_dependencies<'a, E>(
    base: &EndpointRefinementTransaction,
    index: CoordinateIndex<'a>,
    facts: &PropagatedFactTable,
    completed_dependencies: &[(usize, usize)],
    reverse: bool,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Closure<'a>, Error<E>> {
    let topology = index.topology();
    reconstruct_impl(
        base,
        topology,
        facts,
        Some(index),
        completed_dependencies,
        reverse,
        charge,
    )
}

fn reconstruct_impl<'a, E>(
    base: &EndpointRefinementTransaction,
    topology: &'a PropagationTopology,
    facts: &PropagatedFactTable,
    completed_index: Option<CoordinateIndex<'a>>,
    completed_dependencies: &[(usize, usize)],
    reverse: bool,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Closure<'a>, Error<E>> {
    let snapshot = &base.source_binding.snapshot;
    charge(topology.coordinates.len()).map_err(Error::Work)?;
    let mut values = vec![0; topology.coordinates.len()];
    let by_anchor = match completed_index {
        Some(index) => Index::Completed(index),
        None => {
            // Historical source-entry construction and charge placement are
            // unchanged. This branch is not used by completed reconstruction.
            let mut map = BTreeMap::new();
            for (index, coordinate) in topology.coordinates.iter().enumerate() {
                charge(1).map_err(Error::Work)?;
                if map.insert(&coordinate.local, index).is_some() {
                    return Err(EndpointPropagationError::DuplicateCoordinate.into());
                }
            }
            Index::Historical(map)
        }
    };
    let mut expressions = BTreeMap::new();
    for (id, node) in snapshot.resolved_expressions.iter() {
        charge(1).map_err(Error::Work)?;
        expressions.insert(*id, node);
    }
    let reachable = |index: usize| -> Result<bool, EndpointPropagationError> {
        let coordinate = topology
            .coordinates
            .get(index)
            .ok_or(EndpointPropagationError::IncompleteCoordinateInventory)?;
        let fact = facts
            .records
            .get(index)
            .ok_or(EndpointPropagationError::IncompleteCoordinateInventory)?;
        // Match project_occurrence: a false/nonpositive fact is not a proof of
        // absence. Only an expression with sealed unreachable authority is empty.
        Ok(
            !matches!(coordinate.local, PropagatedLocalAnchor::Expression { .. })
                || !matches!(
                    fact.reachability,
                    PropagatedReachability::ProvenUnreachable(_)
                ),
        )
    };
    let mut edges = Vec::new();
    let mut edge =
        |source: usize, target: usize, charge: &mut dyn FnMut(usize) -> Result<(), E>| {
            charge(1).map_err(Error::Work)?;
            if reachable(source)? {
                // Validate both ends before the fixed-point loop indexes its cells.
                reachable(target)?;
                edges.push((source, target));
            }
            Ok::<_, Error<E>>(())
        };
    for (index, coordinate) in topology.coordinates.iter().enumerate() {
        charge(1).map_err(Error::Work)?;
        if !reachable(index)? {
            continue;
        }
        let PropagatedLocalAnchor::Expression { expression, .. } = &coordinate.local else {
            continue;
        };
        let node = expressions
            .get(expression)
            .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
        let bits = match node {
            super::super::super::ResolvedOperationalExprNode::Local { facts, .. } => {
                seed(&facts.intrinsic.failure.ordered_failures, charge)?
            }
            super::super::super::ResolvedOperationalExprNode::Invocation { target, .. } => {
                match target {
                    super::super::super::ResolvedInvocationTarget::ProtocolBound(bound) => {
                        let mut found = None;
                        for (id, record) in snapshot.protocol_bounds.iter() {
                            charge(1).map_err(Error::Work)?;
                            if id == bound {
                                found = Some(record);
                                break;
                            }
                        }
                        let record =
                            found.ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
                        seed(&record.maximum.failure.ordered_failures, charge)?
                    }
                    super::super::super::ResolvedInvocationTarget::TopologyBound(bound) => {
                        match &by_anchor {
                            Index::Historical(_) => {
                                charge(1).map_err(Error::Work)?;
                                let summary = topology_bound_summary(base, *bound)?;
                                seed(&summary.failure.ordered_failures, charge)?
                            }
                            Index::Completed(_) => {
                                let expression =
                                    seed_acquisition::topology_bound(base, *bound, charge)?;
                                seed(expression, charge)?
                            }
                        }
                    }
                    super::super::super::ResolvedInvocationTarget::UnknownOpenProtocol(_) => {
                        UNKNOWN
                    }
                    super::super::super::ResolvedInvocationTarget::Definition(_) => 0,
                }
            }
            super::super::super::ResolvedOperationalExprNode::Seq(_)
            | super::super::super::ResolvedOperationalExprNode::Choice { .. }
            | super::super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                ..
            }
            | super::super::super::ResolvedOperationalExprNode::Control { .. } => 0,
        };
        charge(1).map_err(Error::Work)?;
        values[index] = bits;
    }
    for definition in topology.definitions.iter() {
        edge(definition.entry.index(), definition.root.index(), charge)?;
    }
    // Only member-to-root predecessor links are equation dependencies. Ordinary
    // execution predecessors (e.g. a sequence's previous sibling) are not.
    for relation in topology.predecessors.iter() {
        charge(1).map_err(Error::Work)?;
        if matches!(
            topology.coordinates[relation.predecessor.index()].local,
            PropagatedLocalAnchor::CallableMember { .. }
        ) {
            edge(
                relation.predecessor.index(),
                relation.successor.index(),
                charge,
            )?;
        }
    }
    for sequence in topology.sequences.iter() {
        for child in sequence.ordered_children.iter() {
            edge(sequence.sequence.index(), child.index(), charge)?;
        }
    }
    for choice in topology.choices.iter() {
        for child in choice.ordered_bodies.iter() {
            edge(choice.expression.index(), child.index(), charge)?;
        }
    }
    for invocation in topology.invocations.iter() {
        charge(1).map_err(Error::Work)?;
        match invocation.target {
            InvocationTargetRelation::Definition(target)
            | InvocationTargetRelation::RecursiveMember(target) => {
                edge(invocation.expression.index(), target.index(), charge)?;
            }
            InvocationTargetRelation::OpenExplicit | InvocationTargetRelation::MaximalUnknown => {}
        }
    }
    for control in topology.controls.iter() {
        let expression = control
            .expression
            .ok_or(EndpointPropagationError::IncompleteCoordinateInventory)?;
        edge(expression.index(), control.equation.index(), charge)?;
    }
    // Preserve the resolver's frozen control policy: Control contributes the
    // current control projection, not every callable mentioned in completeness.
    // Adding control requirement edges here would reinterpret EA-3D authority.
    for manifest in snapshot.control_dependencies.iter() {
        charge(1).map_err(Error::Work)?;
        let equation = manifest.equation();
        let source = by_anchor.get(&PropagatedLocalAnchor::ControlEquation(equation), charge)?;
        let bits = match &by_anchor {
            Index::Historical(_) => {
                let projection = control_projection(base, equation)?;
                seed(&projection.summary.failure.ordered_failures, charge)?
            }
            Index::Completed(_) => {
                let expression = seed_acquisition::control(base, equation, charge)?;
                seed(expression, charge)?
            }
        };
        charge(1).map_err(Error::Work)?;
        values[source] = bits;
    }
    for ordinal in 0..completed_dependencies.len() {
        charge(1).map_err(Error::Work)?;
        let (source, target) = completed_dependencies[ordinal];
        edge(source, target, charge)?;
    }
    loop {
        let mut changed = false;
        for ordinal in 0..edges.len() {
            let index = if reverse {
                edges.len() - 1 - ordinal
            } else {
                ordinal
            };
            // Charge the retained dependency lookup separately, before reading it.
            charge(1).map_err(Error::Work)?;
            let (source, target) = edges[index];
            changed |= union(&mut values, source, target, charge)?;
        }
        if !changed {
            break;
        }
    }
    Ok(Closure { by_anchor, values })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit;
    use crate::compiler::effect_resolution::recursive_tests;
    use crate::pcg::primitive::PrimitiveId;

    fn cycle() -> EndpointPropagationTransaction {
        let (module, _, _) =
            recursive_tests::mutual_recursive(Some(PrimitiveId::I64NegChecked), None, 0);
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        let ea3d = recursive_tests::resolve_ea3d_fixture(source).unwrap();
        EndpointPropagationTransaction::production(
            ea3d,
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap()
    }

    #[test]
    fn ei63_callable_closure_is_complete_and_does_not_rewrite_ordered_source() {
        let p = cycle();
        let source = &p.base.source_binding.snapshot;
        assert_eq!(p.refined.definitions.len(), 2);
        for refined in p.refined.definitions.iter() {
            assert_eq!(
                refined.may_failure.known_cases.as_ref(),
                &[RecoverableFailureIdentity::IntegerOverflow]
            );
            assert!(!refined.may_failure.contains_unknown);
            let original = source
                .definition_summaries
                .iter()
                .find(|(_, summary)| summary.definition == refined.definition)
                .unwrap();
            assert_eq!(refined.operational, original.1.operational);
        }
        // The member without the checked operation has a local empty marker,
        // but membership must still include the other member's checked failure.
        assert!(p.refined.definitions.iter().any(|v| {
            seed::<()>(&v.operational.failure.ordered_failures, &mut |_| Ok(())).unwrap() == 0
        }));
        p.validate_private(true).unwrap();
    }

    #[test]
    fn ei63_distinct_member_cases_are_unioned_without_recursive_unfolding() {
        let (module, _, _) = recursive_tests::mutual_recursive(
            Some(PrimitiveId::I64DivChecked),
            Some(PrimitiveId::I64NegChecked),
            0,
        );
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        let p = EndpointPropagationTransaction::production(
            recursive_tests::resolve_ea3d_fixture(source).unwrap(),
            EndpointAnalysisBudgets::default(),
            PropagationBudgets::default(),
        )
        .unwrap();
        for value in p.refined.definitions.iter() {
            assert_eq!(
                value.may_failure.known_cases.as_ref(),
                &[
                    RecoverableFailureIdentity::IntegerOverflow,
                    RecoverableFailureIdentity::IntegerDivisionByZero,
                ]
            );
            assert!(!value.may_failure.contains_unknown);
        }
    }

    #[test]
    fn ei63_only_proven_unreachable_expression_cuts_a_callable_dependency() {
        let p = cycle();
        let no_local = p
            .refined
            .definitions
            .iter()
            .find(|v| {
                seed::<()>(&v.operational.failure.ordered_failures, &mut |_| Ok(())).unwrap() == 0
            })
            .unwrap()
            .definition;
        let entry = p
            .topology
            .coordinates
            .iter()
            .position(|v| v.local == PropagatedLocalAnchor::Definition(no_local))
            .unwrap();
        let root = p
            .topology
            .definitions
            .iter()
            .find(|v| v.entry.index() == entry)
            .unwrap()
            .root;
        // Borrowed source-level control: do not publish a transaction containing
        // this altered fact. This isolates the closure's reachability operand.
        for unreachable in [false, true] {
            let mut facts = p.facts.clone();
            facts.records[root.index()].reachability = if unreachable {
                PropagatedReachability::ProvenUnreachable(unreachable_key(
                    &p.topology.coordinates[root.index()].stable,
                ))
            } else {
                PropagatedReachability::Unknown
            };
            let closure =
                reconstruct::<()>(&p.base, &p.topology, &facts, true, &mut |_| Ok(())).unwrap();
            let index = closure
                .index::<()>(
                    &PropagatedLocalAnchor::Definition(no_local),
                    &mut |_| Ok(()),
                )
                .unwrap();
            assert_eq!(index.known_cases.is_empty(), unreachable);
            assert!(!index.contains_unknown);
        }
    }

    #[test]
    fn ei63_failure_union_exact_one_short_and_overflow_are_pre_effect() {
        // Independent operation census: inspect two cells, then write one cell.
        let required = 2 + 1;
        assert_eq!(required, UNION_WORK);
        for (spent, limit, expected_error) in [
            (0, required, false),
            (0, required - 1, true),
            (usize::MAX - 1, usize::MAX, true),
        ] {
            let mut meter = PropagationBudgetMeter::new(
                PropagationBudgets::default()
                    .with_resource_limit(PropagationResource::MayFailureProjection, limit)
                    .with_resource_limit(PropagationResource::AggregateWork, usize::MAX),
            );
            meter
                .usage
                .insert(PropagationResource::MayFailureProjection, spent);
            let mut values = [
                0,
                case_bit(RecoverableFailureIdentity::IntegerOverflow) | UNKNOWN,
            ];
            let result = union(&mut values, 0, 1, &mut |amount| {
                meter.charge(PropagationResource::MayFailureProjection, amount)
            });
            assert_eq!(result.is_err(), expected_error);
            if expected_error {
                assert_eq!(values[0], 0);
                assert_eq!(
                    meter.usage[&PropagationResource::MayFailureProjection],
                    spent
                );
                assert!(matches!(
                    result,
                    Err(Error::Work(
                        EndpointPropagationError::BudgetExceeded {
                            resource: PropagationResource::MayFailureProjection,
                            ..
                        } | EndpointPropagationError::BudgetArithmeticOverflow(
                            PropagationResource::MayFailureProjection
                        )
                    ))
                ));
            } else {
                assert!(result.unwrap());
                assert_eq!(values[0], values[1]);
            }
        }
    }
}
