//! Actual finalized-owner controls, entered directly at the singleton helper.
//! Context mutations are test-only premises, not additional textual results.
use super::*;

#[derive(Clone)]
struct Selected {
    source: OperationalOccurrenceExpr,
    dispatch: Point,
    region: Point,
    arm: Point,
    body: Point,
    wrapper: Point,
    expression: ResolvedOperationalExprId,
    body_expression: ResolvedOperationalExprId,
}

fn select(
    owner: &EffectAuditedMonoCatProgram,
    expected_owner: crate::pcg::ids::DefId,
    expected_path: &[u16],
) -> Selected {
    let propagation = &owner.completed.ea4a.ea3e.propagation;
    let snapshot = &propagation.base.source_binding.snapshot;
    let mut selected = None;
    for choice in propagation.topology.choices.iter() {
        let Anchor::Expression { expression, .. } =
            propagation.topology.coordinates[choice.expression.index()].local
        else {
            continue;
        };
        let Some((
            _,
            ResolvedOperationalExprNode::Choice {
                region: ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence),
                arms,
            },
        )) = snapshot
            .resolved_expressions
            .iter()
            .find(|(id, _)| *id == expression)
        else {
            continue;
        };
        if occurrence.owner_definition != expected_owner
            || occurrence.structural_path.as_ref() != expected_path
        {
            continue;
        }
        // Preserve uniqueness for this complete source occurrence. EI80's
        // staged applications can have several entered dispatches in one owner.
        assert!(
            selected.is_none(),
            "one entered dispatch for exact source occurrence"
        );
        let mut pending = snapshot
            .structural_definitions
            .iter()
            .map(|(_, x)| x)
            .collect::<Vec<_>>();
        let mut source = None;
        while let Some(next) = pending.pop() {
            if next.occurrence == *occurrence {
                assert!(source.replace(next.clone()).is_none());
            }
            match &next.structure {
                OperationalStructureExpr::Seq(children) => pending.extend(children.iter()),
                OperationalStructureExpr::Choice { arms, .. } => {
                    pending.extend(arms.iter().map(|arm| arm.body.as_ref()))
                }
                OperationalStructureExpr::ConditionThenChoice {
                    condition, arms, ..
                } => {
                    pending.push(condition);
                    pending.extend(arms.iter().map(|arm| arm.body.as_ref()));
                }
                OperationalStructureExpr::EvaluateThenCall { evaluated, .. } => {
                    pending.extend(evaluated.iter())
                }
                OperationalStructureExpr::Iterate { step, .. } => pending.push(step),
                _ => (),
            }
        }
        let body = choice.ordered_bodies[0];
        let invocation = propagation
            .topology
            .invocations
            .iter()
            .find(|relation| relation.expression == body)
            .expect("entered candidate wrapper");
        selected = Some(Selected {
            source: source.expect("actual source occurrence"),
            dispatch: choice.expression,
            region: choice.region,
            arm: choice.ordered_arms[0],
            body,
            wrapper: invocation.invocation,
            expression,
            body_expression: arms[0].body,
        });
    }
    selected.expect("actual entered indirect dispatch")
}

fn phase_view<'a>(
    owner: &'a EffectAuditedMonoCatProgram,
    selected: &Selected,
    map: &f::Correspondence<'_>,
    meter: &mut c::Meter,
) -> c::Result<(View<'a>, f::Projection)> {
    let count = owner
        .completed
        .ea4a
        .ea3e
        .propagation
        .topology
        .coordinates
        .len();
    let mut view = View {
        owner,
        ledger: vec![Coverage::default(); count],
        emissions: Vec::new(),
    };
    let mut out = f::Projection::new();
    let mapped =
        owner.mapped_definition(selected.source.occurrence.owner_definition, map, meter)?;
    view.emit_fact(
        selected.dispatch,
        mapped,
        &selected.source.occurrence.structural_path,
        7,
        &mut out,
        meter,
    )?;
    assert_eq!(out.records.len(), 1, "the actual complete phase emission");
    Ok((view, out))
}

fn run_helper(
    owner: &EffectAuditedMonoCatProgram,
    selected: &Selected,
    map: &f::Correspondence<'_>,
    meter: &mut c::Meter,
) -> c::Result<[bool; 5]> {
    let (mut view, mut out) = phase_view(owner, selected, map, meter)?;
    let mapped =
        owner.mapped_definition(selected.source.occurrence.owner_definition, map, meter)?;
    let admitted = view.singleton_dispatch_endpoint_alias(
        &selected.source,
        selected.dispatch,
        mapped,
        &mut out,
        meter,
    )?;
    // The existing wrapper loop uses exactly this expression representative.
    if view.ledger[selected.body.index()].state != 0 {
        view.alias(selected.wrapper, selected.body, &mut out, meter)?;
    }
    Ok([
        admitted,
        view.covered(selected.region, &out, meter)?,
        view.covered(selected.arm, &out, meter)?,
        view.covered(selected.body, &out, meter)?,
        view.covered(selected.wrapper, &out, meter)?,
    ])
}

impl EffectAuditedMonoCatProgram {
    /// Inventory entered dispatch occurrences; callers check the complete
    /// expected population and select by owner/path rather than row position.
    pub(crate) fn i3d69_dispatch_occurrences_for_test(
        &self,
    ) -> Vec<(crate::pcg::ids::DefId, Box<[u16]>)> {
        let propagation = &self.completed.ea4a.ea3e.propagation;
        let snapshot = &propagation.base.source_binding.snapshot;
        let mut result = Vec::new();
        for choice in propagation.topology.choices.iter() {
            let Anchor::Expression { expression, .. } =
                propagation.topology.coordinates[choice.expression.index()].local
            else {
                continue;
            };
            if let Some((
                _,
                ResolvedOperationalExprNode::Choice {
                    region: ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence),
                    ..
                },
            )) = snapshot
                .resolved_expressions
                .iter()
                .find(|(id, _)| *id == expression)
            {
                result.push((
                    occurrence.owner_definition,
                    occurrence.structural_path.clone(),
                ));
            }
        }
        result
    }

    /// Observe the real recursive singleton branch without changing the owner.
    /// The expected raw identities prevent an unrelated dispatch from satisfying
    /// this coverage test merely because it happens to be the first choice.
    pub(crate) fn i3d71_recursive_singleton_for_test(
        &self,
        map: &f::Correspondence<'_>,
        expected_owner: crate::pcg::ids::DefId,
        expected_candidate: crate::pcg::ids::DefId,
        expected_path: &[u16],
        meter: &mut c::Meter,
    ) -> c::Result<serde_json::Value> {
        let selected = select(self, expected_owner, expected_path);
        let OperationalStructureExpr::EvaluateThenCall { call, .. } = &selected.source.structure
        else {
            return Err(c::Error::DifferentUniverse("i3d71 source call"));
        };
        if call.occurrence.owner_definition != expected_owner
            || call.occurrence.structural_path.as_ref() != expected_path
        {
            return Err(c::Error::DifferentUniverse("i3d71 source occurrence"));
        }
        let crate::pcg::callable_topology::CallableEdge::Indirect {
            protocol,
            closed_candidates: Some(candidates),
        } = &call.edge
        else {
            return Err(c::Error::DifferentUniverse("i3d71 closed indirect"));
        };
        if candidates.as_ref() != &[expected_candidate] {
            return Err(c::Error::DifferentUniverse("i3d71 source candidate"));
        }
        let materialized = retained_materialized(&self.completed.ea4a.ea3e.propagation.base.source);
        let source_topology = materialized.callable_topology();
        let site = &source_topology.call_sites()[call.call_site];
        if site.owner_definition != expected_owner || site.edge != call.edge {
            return Err(c::Error::DifferentUniverse("i3d71 source call site"));
        }
        let canonical_protocol = source_topology
            .canonical_protocol_identity(*protocol)
            .expect("exact source protocol identity");
        let summary = &self
            .full_snapshot()
            .definition_summaries
            .iter()
            .find(|(_, summary)| summary.definition == expected_candidate)
            .expect("exact recursive candidate summary")
            .1;
        let DefinitionOperationalBody::RecursiveEntry {
            scc,
            equation_set,
            entry_member,
        } = &summary.body
        else {
            return Err(c::Error::DifferentUniverse("i3d71 recursive candidate"));
        };
        let (
            _,
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                invocation,
                scc: resolved_scc,
                target_member,
            },
        ) = self
            .full_snapshot()
            .resolved_expressions
            .iter()
            .find(|(id, _)| *id == selected.body_expression)
            .expect("selected resolved candidate body")
        else {
            return Err(c::Error::DifferentUniverse(
                "i3d71 resolved recursive member",
            ));
        };
        if resolved_scc != scc
            || target_member != entry_member
            || invocation.caller_definition != expected_owner
            || invocation.call_occurrence_path.as_ref() != expected_path
            || invocation.dispatch_arm != Some(0)
        {
            return Err(c::Error::DifferentUniverse("i3d71 resolved invocation"));
        }
        let set = &self
            .full_snapshot()
            .equation_sets
            .iter()
            .find(|(id, _)| id == equation_set)
            .expect("exact recursive equation set")
            .1;
        if &set.scc != scc {
            return Err(c::Error::DifferentUniverse("i3d71 equation SCC"));
        }
        let member = &set.members[*entry_member as usize];
        if member.member_ordinal != *entry_member
            || member.definition.canonical_bytes() != summary.identity.canonical_bytes()
        {
            return Err(c::Error::DifferentUniverse("i3d71 equation member"));
        }
        let scc_record = &self
            .full_snapshot()
            .scc_records
            .iter()
            .find(|(id, _)| id == scc)
            .expect("exact recursive SCC")
            .1;
        let canonical_member = &scc_record.members[*entry_member as usize];
        if canonical_member.ordinal != *entry_member
            || canonical_member.definition.canonical_bytes() != summary.identity.canonical_bytes()
        {
            return Err(c::Error::DifferentUniverse("i3d71 canonical member"));
        }
        let topology = &self.completed.ea4a.ea3e.propagation.topology;
        let relation = topology
            .invocations
            .iter()
            .find(|relation| relation.expression == selected.body)
            .expect("selected recursive endpoint invocation");
        let p::InvocationTargetRelation::RecursiveMember(target) = relation.target else {
            return Err(c::Error::DifferentUniverse("i3d71 endpoint member role"));
        };
        let Anchor::CallableMember {
            equation_set: endpoint_set,
            member: endpoint_member,
        } = &topology.coordinates[target.index()].local
        else {
            return Err(c::Error::DifferentUniverse(
                "i3d71 endpoint member coordinate",
            ));
        };
        if endpoint_set != equation_set || endpoint_member != entry_member {
            return Err(c::Error::DifferentUniverse("i3d71 endpoint member"));
        }
        let coverage = run_helper(self, &selected, map, meter)?;
        Ok(serde_json::json!({
            "source_owner": format!("{expected_owner:?}"),
            "source_path": expected_path,
            "source_call_site": format!("{:?}", call.call_site),
            "source_node": format!("{:?}", site.node),
            "source_topology_bytes": source_topology.canonical_bytes(),
            "source_protocol": format!("{protocol:?}"),
            "source_protocol_bytes": canonical_protocol.canonical_bytes(),
            "source_candidate": format!("{expected_candidate:?}"),
            "candidate_identity_bytes": summary.identity.canonical_bytes(),
            "invocation_caller": format!("{:?}", invocation.caller_definition),
            "invocation_path": invocation.call_occurrence_path.as_ref(),
            "invocation_arm": invocation.dispatch_arm,
            "resolved_scc": format!("{resolved_scc:?}"),
            "equation_set": format!("{equation_set:?}"),
            "entry_member": entry_member,
            "equation_member_identity_bytes": member.definition.canonical_bytes(),
            "scc_identity_bytes": &scc_record.canonical_bytes[..],
            "canonical_member_identity_bytes": canonical_member.definition.canonical_bytes(),
            "endpoint_target": format!("{target:?}"),
            "endpoint_equation_set": format!("{endpoint_set:?}"),
            "endpoint_member": endpoint_member,
            "coverage": coverage,
        }))
    }

    pub(crate) fn i3d69_singleton_control_for_test(
        &mut self,
        map: &f::Correspondence<'_>,
        expected_owner: crate::pcg::ids::DefId,
        expected_path: &[u16],
        mutation: &str,
        meter: &mut c::Meter,
    ) -> c::Result<[bool; 5]> {
        let selected = select(self, expected_owner, expected_path);
        assert_eq!(
            run_helper(self, &selected, map, meter)?,
            [true; 5],
            "unchanged owner must reach the new helper and terminal boundary"
        );
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        let roles = [
            selected.dispatch,
            selected.region,
            selected.arm,
            selected.body,
            selected.wrapper,
        ];
        let before_facts = roles.map(|point| {
            let fact = &propagation.facts.records[point.index()];
            (fact.reachability.clone(), fact.continuation.clone())
        });
        assert!(before_facts.iter().all(|fact| *fact == before_facts[0]));
        match mutation {
            "none" => (),
            "foreign_owner" | "source_path" | "invocation_ordinal" => {
                let foreign = propagation
                    .base
                    .source_binding
                    .snapshot
                    .definition_summaries
                    .iter()
                    .map(|(_, summary)| summary.definition)
                    .find(|definition| *definition != selected.source.occurrence.owner_definition)
                    .unwrap();
                let (_, node) = propagation
                    .base
                    .source_binding
                    .snapshot
                    .resolved_expressions
                    .iter_mut()
                    .find(|(id, _)| *id == selected.body_expression)
                    .unwrap();
                let ResolvedOperationalExprNode::Invocation { invocation, .. } = node else {
                    panic!("acyclic forward target")
                };
                match mutation {
                    "foreign_owner" => invocation.caller_definition = foreign,
                    "source_path" => invocation.call_occurrence_path = Box::new([u16::MAX]),
                    _ => invocation.dispatch_arm = Some(1),
                }
            }
            "arm_ordinal" => {
                let (_, node) = propagation
                    .base
                    .source_binding
                    .snapshot
                    .resolved_expressions
                    .iter_mut()
                    .find(|(id, _)| *id == selected.expression)
                    .unwrap();
                let ResolvedOperationalExprNode::Choice { arms, .. } = node else {
                    unreachable!()
                };
                let ResolvedOperationalArmIdentity::IndirectCandidate { ordinal, .. } =
                    &mut arms[0].identity
                else {
                    unreachable!()
                };
                *ordinal = 1;
            }
            "body" => {
                // Substitute an actual different expression with the same facts.
                let foreign = propagation.topology.coordinates.iter().enumerate()
                    .find(|(i, row)| *i != selected.body.index()
                        && matches!(row.local, Anchor::Expression { expression, .. } if expression != selected.body_expression)
                        && propagation.facts.records[*i].reachability == before_facts[0].0
                        && propagation.facts.records[*i].continuation == before_facts[0].1)
                    .map(|(i, _)| Point::new(i).unwrap()).unwrap();
                propagation
                    .topology
                    .choices
                    .iter_mut()
                    .find(|row| row.expression == selected.dispatch)
                    .unwrap()
                    .ordered_bodies[0] = foreign;
            }
            "body_path" => {
                let foreign_path = propagation
                    .topology
                    .coordinates
                    .iter()
                    .find_map(|row| match &row.local {
                        Anchor::Expression {
                            expression,
                            access_path,
                        } if *expression == selected.body_expression
                            && access_path
                                != match &propagation.topology.coordinates[selected.body.index()]
                                    .local
                                {
                                    Anchor::Expression { access_path, .. } => access_path,
                                    _ => unreachable!(),
                                } =>
                        {
                            Some(access_path.clone())
                        }
                        _ => None,
                    })
                    .expect("actual detached copy of same invocation expression");
                let Anchor::Expression { access_path, .. } =
                    &mut propagation.topology.coordinates[selected.body.index()].local
                else {
                    unreachable!()
                };
                *access_path = foreign_path;
            }
            "predecessor" => {
                let edge = propagation
                    .topology
                    .predecessors
                    .iter_mut()
                    .find(|edge| {
                        edge.predecessor == selected.arm && edge.successor == selected.body
                    })
                    .unwrap();
                assert!(!edge.requires_continuation);
                edge.requires_continuation = true;
            }
            "extra_candidate" => {
                let (_, node) = propagation
                    .base
                    .source_binding
                    .snapshot
                    .resolved_expressions
                    .iter_mut()
                    .find(|(id, _)| *id == selected.expression)
                    .unwrap();
                let ResolvedOperationalExprNode::Choice { arms, .. } = node else {
                    unreachable!()
                };
                assert_eq!(arms.len(), 1);
                let mut extra = arms[0].clone();
                let ResolvedOperationalArmIdentity::IndirectCandidate { ordinal, .. } =
                    &mut extra.identity
                else {
                    unreachable!()
                };
                *ordinal = 1;
                *arms = vec![arms[0].clone(), extra].into_boxed_slice();
            }
            "region_outcome" | "arm_outcome" | "body_outcome" | "wrapper_outcome" => {
                let point = match mutation {
                    "region_outcome" => selected.region,
                    "arm_outcome" => selected.arm,
                    "body_outcome" => selected.body,
                    _ => selected.wrapper,
                };
                assert!(
                    propagation.outcomes.records[point.index()]
                        .ordered_outcomes
                        .is_empty()
                );
                propagation.outcomes.records[point.index()].ordered_outcomes =
                    Box::new([p::PropagatedEndpointOutcome::NormalReturn]);
            }
            "unknown_continuation_context" | "blocked_input_context" => {
                // Explicit context-only controls: no producer or termination claim.
                let target = match propagation
                    .topology
                    .invocations
                    .iter()
                    .find(|relation| relation.expression == selected.body)
                    .unwrap()
                    .target
                {
                    p::InvocationTargetRelation::Definition(target) => target,
                    _ => unreachable!(),
                };
                for point in roles {
                    let fact = &mut propagation.facts.records[point.index()];
                    if mutation == "unknown_continuation_context" {
                        fact.reachability = p::PropagatedReachability::MayExecute;
                        fact.continuation = p::PropagatedContinuation::Unknown;
                    } else {
                        fact.reachability = p::PropagatedReachability::Unknown;
                        fact.continuation = p::PropagatedContinuation::MayContinue;
                    }
                }
                let target_fact = &mut propagation.facts.records[target.index()];
                if mutation == "unknown_continuation_context" {
                    target_fact.reachability = p::PropagatedReachability::Unknown;
                    target_fact.continuation = p::PropagatedContinuation::Unknown;
                } else {
                    assert_eq!(
                        target_fact.reachability,
                        p::PropagatedReachability::MayExecute
                    );
                    assert_eq!(
                        target_fact.continuation,
                        p::PropagatedContinuation::MayContinue
                    );
                    let sequence = propagation
                        .topology
                        .sequences
                        .iter()
                        .find(|row| row.ordered_children.last() == Some(&selected.dispatch))
                        .unwrap();
                    let last = sequence.ordered_children.len() - 1;
                    assert!(last > 0, "actual evaluated inputs precede dispatch");
                    assert_eq!(
                        propagation.facts.records[sequence.sequence.index()].reachability,
                        p::PropagatedReachability::MayExecute,
                        "whole-call entry remains entered"
                    );
                    propagation.facts.records[sequence.ordered_children[last - 1].index()]
                        .continuation = p::PropagatedContinuation::Unknown;
                    propagation.facts.records[sequence.ordered_slots[last - 1].index()]
                        .continuation = p::PropagatedContinuation::Unknown;
                    propagation.facts.records[sequence.ordered_slots[last].index()].reachability =
                        p::PropagatedReachability::Unknown;
                }
                let phase = &propagation.facts.records[selected.dispatch.index()];
                let target = &propagation.facts.records[target.index()];
                assert_ne!(phase.reachability, target.reachability);
                assert_eq!(phase.continuation, target.continuation);
            }
            "coherent_target_redirect" => self.i3d69_redirect_selected(&selected, true),
            "body_target_only_redirect" => self.i3d69_redirect_selected(&selected, false),
            _ => panic!("unknown singleton control: {mutation}"),
        }
        if !mutation.ends_with("_context") {
            let propagation = &self.completed.ea4a.ea3e.propagation;
            for (point, original) in roles.into_iter().zip(before_facts) {
                let actual = &propagation.facts.records[point.index()];
                assert_eq!(
                    (actual.reachability.clone(), actual.continuation.clone()),
                    original,
                    "equal facts cannot hide provenance or outcome mutation"
                );
            }
        }
        run_helper(self, &selected, map, meter)
    }

    fn i3d69_redirect_selected(&mut self, selected: &Selected, redirect_arm: bool) {
        use crate::compiler::effect_resolution::ResolvedInvocationTarget;
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        let snapshot = &mut propagation.base.source_binding.snapshot;
        let original_target = snapshot
            .resolved_expressions
            .iter()
            .find_map(|(id, node)| {
                if *id != selected.body_expression {
                    return None;
                }
                let ResolvedOperationalExprNode::Invocation {
                    target: ResolvedInvocationTarget::Definition(target),
                    ..
                } = node
                else {
                    unreachable!()
                };
                Some(*target)
            })
            .unwrap();
        let (target_id, target) = snapshot
            .definition_summaries
            .iter()
            .find(|(id, _)| *id != original_target)
            .unwrap();
        let (target_id, target_definition, target_identity) =
            (*target_id, target.definition, target.identity.clone());
        let target_point = propagation
            .topology
            .coordinates
            .iter()
            .position(|row| matches!(row.local, Anchor::Definition(id) if id == target_definition))
            .unwrap();
        let original_point = match propagation
            .topology
            .invocations
            .iter()
            .find(|row| row.expression == selected.body)
            .unwrap()
            .target
        {
            p::InvocationTargetRelation::Definition(point) => point,
            _ => unreachable!(),
        };
        let a = &propagation.facts.records[original_point.index()];
        let b = &propagation.facts.records[target_point];
        assert_eq!(
            (&a.reachability, &a.continuation),
            (&b.reachability, &b.continuation)
        );
        if !redirect_arm {
            // EI70 isolates the later source-to-body association. Neither the
            // source selection, canonical arm nor any occurrence/coordinate
            // encoding is changed. Only two mutually consistent target fields
            // are redirected to an independently checked equal-fact definition.
            let (_, body) = snapshot
                .resolved_expressions
                .iter_mut()
                .find(|(id, _)| *id == selected.body_expression)
                .unwrap();
            let ResolvedOperationalExprNode::Invocation { target, .. } = body else {
                unreachable!()
            };
            *target = ResolvedInvocationTarget::Definition(target_id);
            propagation
                .topology
                .invocations
                .iter_mut()
                .find(|row| row.expression == selected.body)
                .unwrap()
                .target =
                p::InvocationTargetRelation::Definition(Point::new(target_point).unwrap());
            let view = View {
                owner: self,
                ledger: Vec::new(),
                emissions: Vec::new(),
            };
            let relation = view
                .topology()
                .invocations
                .iter()
                .find(|row| row.expression == selected.body)
                .unwrap();
            view.invocation_target_provenance(relation, &mut c::Meter::new(c::Limits::default()))
                .unwrap();
            return;
        }
        let (_, dispatch) = snapshot
            .resolved_expressions
            .iter_mut()
            .find(|(id, _)| *id == selected.expression)
            .unwrap();
        let ResolvedOperationalExprNode::Choice { region, arms } = dispatch else {
            unreachable!()
        };
        let ResolvedOperationalArmIdentity::IndirectCandidate { definition, .. } =
            &mut arms[0].identity
        else {
            unreachable!()
        };
        assert_ne!(*definition, target_identity);
        *definition = target_identity;
        let arm_identity = arms[0].identity.clone();
        let region = region.clone();
        let (_, body) = snapshot
            .resolved_expressions
            .iter_mut()
            .find(|(id, _)| *id == selected.body_expression)
            .unwrap();
        let ResolvedOperationalExprNode::Invocation { invocation, target } = body else {
            unreachable!()
        };
        *target = ResolvedInvocationTarget::Definition(target_id);
        let invocation = invocation.clone();
        propagation
            .topology
            .invocations
            .iter_mut()
            .find(|row| row.expression == selected.body)
            .unwrap()
            .target = p::InvocationTargetRelation::Definition(Point::new(target_point).unwrap());
        // Re-encode every entered path whose bytes include the changed arm.
        let definitions = ep::stable_definition_identities(snapshot).unwrap();
        let Anchor::Expression {
            access_path: dispatch_path,
            ..
        } = &propagation.topology.coordinates[selected.dispatch.index()].local
        else {
            unreachable!()
        };
        let dispatch_path = dispatch_path.clone();
        let arm_bytes = ep::encode_resolved_arm_identity(&arm_identity).unwrap();
        let body_path =
            ep::extend_expression_path(&dispatch_path, 0x20, 0, Some(&arm_bytes)).unwrap();
        let mut region_payload = dispatch_path.to_vec();
        region_payload.push(0x41);
        p::encode_region_identity(&mut region_payload, &region, &definitions).unwrap();
        let mut arm_payload = region_payload;
        arm_payload.push(0x42);
        arm_payload.extend_from_slice(&0u32.to_le_bytes());
        ep::put_bytes(&mut arm_payload, &arm_bytes).unwrap();
        let mut wrapper_payload = body_path.to_vec();
        wrapper_payload.push(0x51);
        ep::put_bytes(
            &mut wrapper_payload,
            &p::encode_invocation_identity(&invocation, &definitions).unwrap(),
        )
        .unwrap();
        for (point, payload) in [
            (selected.arm, arm_payload),
            (selected.body, body_path.to_vec()),
            (selected.wrapper, wrapper_payload),
        ] {
            let row = &mut propagation.topology.coordinates[point.index()];
            if point == selected.body || point == selected.wrapper {
                match &mut row.local {
                    Anchor::Expression { access_path, .. }
                    | Anchor::Invocation { access_path, .. } => *access_path = body_path.clone(),
                    _ => unreachable!(),
                }
            }
            row.stable =
                p::propagated_coordinate(&propagation.base.source_binding, row.kind, &payload)
                    .unwrap();
            propagation.facts.records[point.index()].coordinate = row.stable.clone();
            propagation.outcomes.records[point.index()].coordinate = row.stable.clone();
        }
        // The source candidate set is deliberately untouched. The old generic
        // target check accepts these mutually coherent resolved records.
        let view = View {
            owner: self,
            ledger: Vec::new(),
            emissions: Vec::new(),
        };
        let relation = view
            .topology()
            .invocations
            .iter()
            .find(|row| row.expression == selected.body)
            .unwrap();
        view.invocation_target_provenance(relation, &mut c::Meter::new(c::Limits::default()))
            .unwrap();
    }

    pub(crate) fn i3d69_singleton_terminal_for_test(
        &self,
        map: &f::Correspondence<'_>,
        expected_owner: crate::pcg::ids::DefId,
        expected_path: &[u16],
        mutation: &str,
        meter: &mut c::Meter,
    ) -> c::Result<()> {
        let selected = select(self, expected_owner, expected_path);
        let (mut view, mut out) = phase_view(self, &selected, map, meter)?;
        let mapped =
            self.mapped_definition(selected.source.occurrence.owner_definition, map, meter)?;
        assert!(view.singleton_dispatch_endpoint_alias(
            &selected.source,
            selected.dispatch,
            mapped,
            &mut out,
            meter
        )?);
        for point in [selected.region, selected.arm, selected.body] {
            assert!(view.covered(point, &out, meter)?);
        }
        match mutation {
            "missing" => out.records.clear(),
            "value" => out.records[0].value[0] ^= 1,
            "channel" => out.records[0].channel = f::Channel::Effects,
            "duplicate" => out.records.push(f::Record {
                channel: out.records[0].channel,
                key: out.records[0].key.clone(),
                value: out.records[0].value.clone(),
            }),
            _ => panic!("unknown phase mutation"),
        }
        for point in [
            selected.dispatch,
            selected.region,
            selected.arm,
            selected.body,
        ] {
            assert!(
                !view.covered(point, &out, meter)?,
                "complete unique phase terminal required"
            );
        }
        Ok(())
    }

    /// The two-Curry recipe produces an open ordinary source call today. This
    /// owning control checks that supported refusal; it is not a fabricated
    /// closed population or evidence of two-candidate dispatch production.
    pub(crate) fn i3d69_open_population_for_test(&self, meter: &mut c::Meter) -> c::Result<()> {
        let propagation = &self.completed.ea4a.ea3e.propagation;
        let snapshot = &propagation.base.source_binding.snapshot;
        let sources = snapshot
            .structural_definitions
            .iter()
            .filter_map(|(_, source)| {
                matches!(
                    &source.structure,
                    OperationalStructureExpr::EvaluateThenCall {
                        call: SymbolicCallRef {
                            edge: CallableEdge::Indirect {
                                closed_candidates: None,
                                ..
                            },
                            ..
                        },
                        ..
                    }
                )
                .then_some(source)
            })
            .collect::<Vec<_>>();
        assert_eq!(sources.len(), 1, "one actual open source call root");
        let source = sources[0];
        assert!(source.occurrence.structural_path.is_empty());
        let OperationalStructureExpr::EvaluateThenCall { call, .. } = &source.structure else {
            unreachable!()
        };
        assert_eq!(source.occurrence, call.occurrence);
        let native = retained_materialized(&propagation.base.source).callable_topology();
        let site = native
            .call_sites()
            .get(call.call_site)
            .expect("actual native call site");
        assert_eq!(site.owner_definition, source.occurrence.owner_definition);
        assert_eq!(
            site.edge, call.edge,
            "complete native/source open population association"
        );
        assert!(
            native
                .structural_occurrences()
                .at(site.owner_definition, site.node)
                .unwrap()
                .contains(&call.occurrence.structural_path)
        );
        let topology = &propagation.topology;
        let definitions = topology
            .definitions
            .iter()
            .filter(|relation| {
                matches!(&topology.coordinates[relation.entry.index()].local,
                Anchor::Definition(id) if *id == source.occurrence.owner_definition)
            })
            .collect::<Vec<_>>();
        assert_eq!(definitions.len(), 1, "actual entered definition root");
        let root = definitions[0].root;
        let mut view = View {
            owner: self,
            ledger: vec![Coverage::default(); topology.coordinates.len()],
            emissions: Vec::new(),
        };
        // EvaluateThenCall resolution appends the invocation after all inputs.
        // Read its actual final part; no source child or fixed ordinal is invented.
        let phase = match view.node(root, meter)? {
            ResolvedOperationalExprNode::Seq(children) => {
                let sequences = topology
                    .sequences
                    .iter()
                    .filter(|relation| relation.sequence == root)
                    .collect::<Vec<_>>();
                assert_eq!(sequences.len(), 1);
                let sequence = sequences[0];
                assert_eq!(sequence.ordered_children.len(), children.len());
                let phase = *sequence.ordered_children.last().expect("post-input phase");
                view.expression_is(phase, *children.last().unwrap(), meter)?;
                phase
            }
            ResolvedOperationalExprNode::Invocation { .. } => root,
            _ => panic!("actual open-call root sequence or invocation"),
        };
        let ResolvedOperationalExprNode::Invocation { invocation, target } =
            view.node(phase, meter)?
        else {
            panic!("actual ordinary open invocation phase")
        };
        assert_eq!(
            invocation.caller_definition,
            source.occurrence.owner_definition
        );
        assert_eq!(
            invocation.call_occurrence_path,
            call.occurrence.structural_path
        );
        assert_eq!(invocation.dispatch_arm, None);
        assert!(!matches!(target, ResolvedInvocationTarget::Definition(_)));
        let caller = native
            .canonical_definition_identity(source.occurrence.owner_definition)
            .expect("actual source caller");
        let mapped = caller.canonical_bytes();
        let mut out = f::Projection::new();
        view.emit_fact(
            phase,
            mapped,
            &call.occurrence.structural_path,
            7,
            &mut out,
            meter,
        )?;
        assert!(view.covered(phase, &out, meter)?);
        assert_eq!(out.records.len(), 1);
        let before_record = (
            out.records[0].channel,
            out.records[0].key.clone(),
            out.records[0].value.clone(),
        );
        let before_ledger = view
            .ledger
            .iter()
            .map(|cell| (cell.state, cell.representative, cell.emission))
            .collect::<Vec<_>>();
        assert!(!view.singleton_dispatch_endpoint_alias(source, phase, mapped, &mut out, meter)?);
        assert_eq!(
            view.ledger
                .iter()
                .map(|cell| (cell.state, cell.representative, cell.emission))
                .collect::<Vec<_>>(),
            before_ledger
        );
        assert!(
            view.ledger.iter().all(|cell| cell.state != 2),
            "open call installs no singleton aliases"
        );
        assert_eq!(out.records.len(), 1);
        assert_eq!(
            (
                out.records[0].channel,
                out.records[0].key.clone(),
                out.records[0].value.clone()
            ),
            before_record
        );
        assert!(
            view.covered(phase, &out, meter)?,
            "original complete phase survives decline"
        );
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Refusal {
    name: &'static str,
    resource: c::Resource,
    amount: usize,
    before: Option<([u64; 4], u64)>,
}
thread_local! {
    static REFUSAL: std::cell::RefCell<Option<Refusal>> = const { std::cell::RefCell::new(None) };
}

/// Called at named production operations only in cfg(test) builds. The requested
/// amount is checked against a separate operand census below, not measured by a
/// successful replay. The normal charge performs the refusal before its effect.
pub(super) fn boundary(
    name: &'static str,
    meter: &mut c::Meter,
    resource: c::Resource,
    amount: usize,
) -> c::Result<()> {
    REFUSAL.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(request) = slot.as_mut() else { return };
        if request.name != name || request.before.is_some() {
            return;
        }
        assert_eq!((resource, amount), (request.resource, request.amount));
        assert!(amount > 0);
        request.before = Some((meter.used, meter.aggregate));
        let mut limits = c::Limits::default();
        limits.channels[resource as usize] = meter.used[resource as usize] + amount as u64 - 1;
        let mut denied = c::Meter::new(limits);
        denied.used = meter.used;
        denied.aggregate = meter.aggregate;
        *meter = denied;
    });
    Ok(())
}

impl EffectAuditedMonoCatProgram {
    /// Exact admission plus one-short controls for operations used at the new
    /// helper boundaries. Integrated refusal above proves their caller reach.
    pub(crate) fn i3d69_singleton_exact_operations_for_test(
        &self,
        map: &f::Correspondence<'_>,
        expected_owner: crate::pcg::ids::DefId,
        expected_path: &[u16],
    ) -> c::Result<()> {
        let selected = select(self, expected_owner, expected_path);
        let propagation = &self.completed.ea4a.ea3e.propagation;
        let Anchor::Expression { access_path, .. } =
            &propagation.topology.coordinates[selected.dispatch.index()].local
        else {
            unreachable!()
        };
        let (_, ResolvedOperationalExprNode::Choice { arms, .. }) = self
            .full_snapshot()
            .resolved_expressions
            .iter()
            .find(|(id, _)| *id == selected.expression)
            .unwrap()
        else {
            unreachable!()
        };
        let ResolvedOperationalArmIdentity::IndirectCandidate { definition, .. } =
            &arms[0].identity
        else {
            unreachable!()
        };
        let identity = definition.canonical_bytes();
        let seed = [13u64, 11, 7, 5];
        let budget = |resource: c::Resource, amount: usize, short: bool| {
            let mut limits = c::Limits::default();
            limits.channels[resource as usize] =
                seed[resource as usize] + amount as u64 - u64::from(short);
            let mut meter = c::Meter::new(limits);
            for (resource, amount) in [
                c::Resource::SourceBytes,
                c::Resource::Records,
                c::Resource::Lookups,
                c::Resource::ComparedBytes,
            ]
            .into_iter()
            .zip(seed)
            {
                meter.charge(resource, amount as usize).unwrap();
            }
            meter
        };
        for short in [false, true] {
            let bytes = size_of::<crate::pcg::callable_topology::CallableCallSite>();
            let mut meter = budget(c::Resource::SourceBytes, bytes, short);
            let result = meter.read::<crate::pcg::callable_topology::CallableCallSite>();
            assert_eq!(
                result,
                if short {
                    Err(c::Error::Interrupted(c::Resource::SourceBytes))
                } else {
                    Ok(())
                }
            );
            assert_eq!(
                meter.used[0],
                seed[0] + if short { 0 } else { bytes as u64 }
            );
            assert_eq!(meter.used[1..], seed[1..]);

            let bytes = identity.len() * 2;
            let mut meter = budget(c::Resource::ComparedBytes, bytes, short);
            assert_eq!(
                bytes_eq(identity, identity, &mut meter),
                if short {
                    Err(c::Error::Interrupted(c::Resource::ComparedBytes))
                } else {
                    Ok(true)
                }
            );
            assert_eq!(
                meter.used,
                [
                    seed[0] + bytes as u64,
                    seed[1],
                    seed[2],
                    seed[3] + if short { 0 } else { bytes as u64 }
                ]
            );

            // Full fresh encoding has independent allocation/release + copy
            // operands (2*n + n). A denied copy retains the allocation charge.
            let bytes = access_path.len();
            let mut meter = budget(c::Resource::Records, 3 * bytes, short);
            let mut encoded = f::Encoder::new();
            let result = encoded.raw(access_path, &mut meter);
            assert_eq!(
                result,
                if short {
                    Err(c::Error::Interrupted(c::Resource::Records))
                } else {
                    Ok(())
                }
            );
            assert_eq!(meter.used[0], seed[0] + bytes as u64);
            assert_eq!(
                meter.used[1],
                seed[1]
                    + if short {
                        2 * bytes as u64
                    } else {
                        3 * bytes as u64
                    }
            );
            if short {
                assert!(encoded.as_slice().is_empty());
            } else {
                assert_eq!(encoded.as_slice(), access_path.as_ref());
            }

            let mut setup = c::Meter::new(c::Limits::default());
            let (mut view, _) = phase_view(self, &selected, map, &mut setup)?;
            let mut meter = budget(c::Resource::Records, size_of::<Coverage>(), short);
            let result = view.mark(selected.region, 2, &mut meter);
            assert_eq!(
                result,
                if short {
                    Err(c::Error::Interrupted(c::Resource::Records))
                } else {
                    Ok(())
                }
            );
            assert_eq!(
                view.ledger[selected.region.index()].state,
                if short { 0 } else { 2 }
            );
            assert_eq!(
                meter.used,
                [
                    seed[0] + size_of::<Coverage>() as u64,
                    seed[1]
                        + if short {
                            0
                        } else {
                            size_of::<Coverage>() as u64
                        },
                    seed[2] + 1,
                    seed[3] + 2 * size_of::<u8>() as u64
                ]
            );
        }
        Ok(())
    }

    pub(crate) fn i3d69_singleton_refusal_for_test(
        &self,
        map: &f::Correspondence<'_>,
        expected_owner: crate::pcg::ids::DefId,
        expected_path: &[u16],
        name: &'static str,
    ) -> c::Result<()> {
        let selected = select(self, expected_owner, expected_path);
        let mut meter = c::Meter::new(c::Limits::default());
        let (mut view, mut out) = phase_view(self, &selected, map, &mut meter)?;
        let mapped =
            self.mapped_definition(selected.source.occurrence.owner_definition, map, &mut meter)?;
        let (resource, amount) = match name {
            "source_site" => (
                c::Resource::SourceBytes,
                size_of::<crate::pcg::callable_topology::CallableCallSite>(),
            ),
            "dispatch_path" => {
                let Anchor::Expression { access_path, .. } =
                    &view.topology().coordinates[selected.dispatch.index()].local
                else {
                    unreachable!()
                };
                (c::Resource::Records, 2 * access_path.len())
            }
            "candidate_identity" => {
                let OperationalStructureExpr::EvaluateThenCall { call, .. } =
                    &selected.source.structure
                else {
                    unreachable!()
                };
                let crate::pcg::callable_topology::CallableEdge::Indirect {
                    closed_candidates: Some(candidates),
                    ..
                } = &call.edge
                else {
                    unreachable!()
                };
                assert_eq!(candidates.len(), 1);
                let candidate = self
                    .full_snapshot()
                    .definition_summaries
                    .iter()
                    .find(|(_, summary)| summary.definition == candidates[0])
                    .unwrap()
                    .1
                    .identity
                    .canonical_bytes();
                let (_, ResolvedOperationalExprNode::Choice { arms, .. }) = self
                    .full_snapshot()
                    .resolved_expressions
                    .iter()
                    .find(|(id, _)| *id == selected.expression)
                    .unwrap()
                else {
                    unreachable!()
                };
                let ResolvedOperationalArmIdentity::IndirectCandidate { definition, .. } =
                    &arms[0].identity
                else {
                    unreachable!()
                };
                (
                    c::Resource::ComparedBytes,
                    definition.canonical_bytes().len() + candidate.len(),
                )
            }
            "alias_record" => (c::Resource::Records, size_of::<Coverage>()),
            _ => panic!("unknown named refusal"),
        };
        REFUSAL.with(|slot| {
            assert!(slot.borrow().is_none());
            *slot.borrow_mut() = Some(Refusal {
                name,
                resource,
                amount,
                before: None,
            });
        });
        let result = view.singleton_dispatch_endpoint_alias(
            &selected.source,
            selected.dispatch,
            mapped,
            &mut out,
            &mut meter,
        );
        let refusal = REFUSAL.with(|slot| slot.borrow_mut().take().unwrap());
        let (before, aggregate) = refusal
            .before
            .expect("the named helper boundary must be reached");
        assert_eq!(result, Err(c::Error::Interrupted(resource)));
        assert_eq!(
            meter.used[resource as usize], before[resource as usize],
            "refused operation spends nothing"
        );
        for (after, before) in meter.used.iter().zip(before) {
            assert!(*after >= before);
        }
        assert!(
            aggregate > 0 && meter.aggregate >= aggregate,
            "earlier work survives refusal"
        );
        assert_eq!(
            view.ledger[selected.region.index()].state,
            0,
            "refused helper cannot install alias"
        );
        assert_eq!(
            out.records.len(),
            1,
            "existing emitted phase survives refusal"
        );
        println!(
            "I3D69_REFUSAL name={name} resource={resource:?} operand_charge={amount} before={before:?} after={:?} aggregate={}",
            meter.used, meter.aggregate
        );
        Ok(())
    }
}
