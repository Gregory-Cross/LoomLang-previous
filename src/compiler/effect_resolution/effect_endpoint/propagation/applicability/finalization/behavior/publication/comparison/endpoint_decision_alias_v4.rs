//! Bounded decision endpoint-fact redundancy, not execution-phase equivalence.
//! The exact condition's retained MayContinue is a selected endpoint premise;
//! it does not assert purity, infallibility, or guaranteed termination.
//! Conditions without that premise remain uncovered after provenance checks.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct DecisionWork<'a> {
    pub source: &'a OperationalOccurrenceExpr,
    pub parent: Point,
    pub condition: Point,
    pub choice: Point,
}

#[cfg(test)]
impl EffectAuditedMonoCatProgram {
    pub(crate) fn i3d67_mutate_decision_condition_for_test(&mut self, mutation: &str) -> Vec<u8> {
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        let snapshot = &propagation.base.source_binding.snapshot;
        let sequence = propagation.topology.sequences.iter().find(|sequence| {
            if sequence.ordered_children.len() != 2 { return false; }
            let point = sequence.ordered_children[1];
            let Anchor::Expression { expression, .. } = &propagation.topology.coordinates[point.index()].local else {
                return false;
            };
            snapshot.resolved_expressions.iter().any(|(id, node)| {
                id == expression && matches!(node, ResolvedOperationalExprNode::Choice {
                    region: ResolvedOperationalRegionIdentity::Structural(region), ..
                } if region.kind == crate::compiler::effect_structure::StructuralRegionKind::Decision)
            })
        }).expect("actual two-child decision sequence");
        let parent = sequence.sequence;
        let condition = sequence.ordered_children[0];
        let choice = sequence.ordered_children[1];
        let slot0 = sequence.ordered_slots[0];
        let slot1 = sequence.ordered_slots[1];
        assert_eq!(
            propagation.facts.records[parent.index()].reachability,
            propagation.facts.records[choice.index()].reachability
        );
        assert_eq!(
            propagation.facts.records[parent.index()].continuation,
            propagation.facts.records[choice.index()].continuation
        );
        assert!(matches!(
            propagation.facts.records[condition.index()].continuation,
            p::PropagatedContinuation::MayContinue
        ));
        let mut meter = c::Meter::new(c::Limits::default());
        let mut key = f::Encoder::new();
        key.bytes_parts(
            &propagation.topology.coordinates[choice.index()]
                .stable
                .canonical_parts(),
            &mut meter,
        )
        .unwrap();
        match mutation {
            "condition_unknown" => {
                // Keep the condition-slot mirror coherent; preserve the equal
                // parent/choice facts so value-only aliasing would still pass.
                propagation.facts.records[condition.index()].continuation =
                    p::PropagatedContinuation::Unknown;
                propagation.facts.records[slot0.index()].continuation =
                    p::PropagatedContinuation::Unknown;
            }
            "condition_edge" => {
                let edge = propagation
                    .topology
                    .predecessors
                    .iter_mut()
                    .find(|edge| edge.predecessor == condition && edge.successor == slot1)
                    .expect("actual condition-to-choice-slot predecessor");
                assert!(edge.requires_continuation);
                edge.requires_continuation = false;
            }
            "choice_path" | "arm_body_path" | "arm_body_path_unknown" => {
                let (left, right) = if mutation == "choice_path" {
                    (condition.index(), choice.index())
                } else {
                    let relation = propagation
                        .topology
                        .choices
                        .iter()
                        .find(|relation| relation.expression == choice)
                        .expect("actual decision choice");
                    assert_eq!(relation.ordered_bodies.len(), 2);
                    (
                        relation.ordered_bodies[0].index(),
                        relation.ordered_bodies[1].index(),
                    )
                };
                assert_eq!(
                    propagation.facts.records[left].reachability,
                    propagation.facts.records[right].reachability
                );
                assert_eq!(
                    propagation.facts.records[left].continuation,
                    propagation.facts.records[right].continuation
                );
                let (left, right) = if left < right {
                    (left, right)
                } else {
                    (right, left)
                };
                let (before, after) = propagation.topology.coordinates.split_at_mut(right);
                let Anchor::Expression {
                    access_path: left_path,
                    ..
                } = &mut before[left].local
                else {
                    panic!("left expression");
                };
                let Anchor::Expression {
                    access_path: right_path,
                    ..
                } = &mut after[0].local
                else {
                    panic!("right expression");
                };
                assert_ne!(left_path, right_path);
                std::mem::swap(left_path, right_path);
                if mutation == "arm_body_path_unknown" {
                    propagation.facts.records[condition.index()].continuation =
                        p::PropagatedContinuation::Unknown;
                    propagation.facts.records[slot0.index()].continuation =
                        p::PropagatedContinuation::Unknown;
                }
            }
            "choice_outcome" => {
                assert!(
                    propagation.outcomes.records[choice.index()]
                        .ordered_outcomes
                        .is_empty()
                );
                propagation.outcomes.records[choice.index()].ordered_outcomes =
                    Box::new([p::PropagatedEndpointOutcome::NormalReturn]);
            }
            _ => panic!("unknown decision mutation"),
        }
        key.into_bytes()
    }

    /// Exercise the rule on the actual selected native roles, then remove its
    /// actual emitted destination while leaving every native fact untouched.
    pub(crate) fn i3d67_decision_missing_destination_for_test(
        &self,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut pending = self
            .full_snapshot()
            .structural_definitions
            .iter()
            .map(|(_, source)| source)
            .collect::<Vec<_>>();
        let mut selected = None;
        while let Some(source) = pending.pop() {
            match &source.structure {
                OperationalStructureExpr::ConditionThenChoice { .. } => {
                    assert!(selected.is_none(), "one selected decision");
                    selected = Some(source);
                }
                OperationalStructureExpr::Seq(children) => pending.extend(children.iter()),
                OperationalStructureExpr::Choice { arms, .. } => {
                    pending.extend(arms.iter().map(|arm| arm.body.as_ref()))
                }
                OperationalStructureExpr::EvaluateThenCall { evaluated, .. } => {
                    pending.extend(evaluated.iter())
                }
                OperationalStructureExpr::Iterate { step, .. } => pending.push(step.as_ref()),
                _ => (),
            }
        }
        let source = selected.expect("actual source decision");
        let OperationalStructureExpr::ConditionThenChoice {
            condition: source_condition,
            arms,
            region,
        } = &source.structure
        else {
            unreachable!()
        };
        let propagation = &self.completed.ea4a.ea3e.propagation;
        let sequence = propagation.topology.sequences.iter().find(|sequence| {
            if sequence.ordered_children.len() != 2 { return false; }
            let Anchor::Expression { expression, .. } = &propagation.topology.coordinates[sequence.ordered_children[1].index()].local else { return false; };
            self.full_snapshot().resolved_expressions.iter().any(|(id, node)| id == expression && matches!(node,
                ResolvedOperationalExprNode::Choice { region: ResolvedOperationalRegionIdentity::Structural(actual), .. } if actual == region))
        }).expect("actual selected decision sequence");
        let work = DecisionWork {
            source,
            parent: sequence.sequence,
            condition: sequence.ordered_children[0],
            choice: sequence.ordered_children[1],
        };
        let choice = propagation
            .topology
            .choices
            .iter()
            .find(|choice| choice.expression == work.choice)
            .unwrap();
        let mut view = View {
            owner: self,
            ledger: vec![Coverage::default(); propagation.topology.coordinates.len()],
            emissions: Vec::new(),
        };
        let mut out = f::Projection::new();
        let owner = self.mapped_definition(source.occurrence.owner_definition, map, m)?;
        view.emit_fact(
            work.parent,
            owner,
            &source.occurrence.structural_path,
            1,
            &mut out,
            m,
        )?;
        view.emit_fact(
            work.condition,
            owner,
            &source_condition.occurrence.structural_path,
            1,
            &mut out,
            m,
        )?;
        for (arm, &body) in arms.iter().zip(choice.ordered_bodies.iter()) {
            view.emit_fact(
                body,
                owner,
                &arm.body.occurrence.structural_path,
                1,
                &mut out,
                m,
            )?;
        }
        assert!(view.decision_endpoint_alias(work, &mut out, m)?);
        let mut destination = f::coordinate(owner, &source.occurrence.structural_path, 4, m)?;
        destination.tag(1, m)?;
        let before = out.records.len();
        out.records.retain(|record| {
            !(record.channel == f::Channel::Endpoints
                && record.key.as_slice() == destination.as_slice())
        });
        assert_eq!(out.records.len() + 1, before);
        assert!(!view.decision_endpoint_alias(work, &mut out, m)?);
        assert!(!view.covered(work.choice, &out, m)?);
        Ok(())
    }
}

impl View<'_> {
    pub(super) fn decision_endpoint_alias(
        &mut self,
        work: DecisionWork<'_>,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let DecisionWork {
            source,
            parent,
            condition,
            choice,
        } = work;
        m.read::<OperationalOccurrenceExpr>()?;
        let OperationalStructureExpr::ConditionThenChoice {
            region: source_region,
            arms: source_arms,
            ..
        } = &source.structure
        else {
            return Err(c::Error::DifferentUniverse("decision alias source"));
        };
        m.read::<LocalOperationalFacts>()?;
        let local = &source.local.intrinsic;
        if !(matches!(
            local.effects,
            crate::compiler::effect_audit::SemanticEffectExpr::Empty
        ) && matches!(
            local.failure.ordered_failures,
            crate::compiler::effect_audit::OrderedFailureExpr::Empty
        ) && matches!(
            local.resources,
            crate::compiler::effect_audit::ResourceObservationExpr::Empty
        ) && fixed_eq(
            &local.failure.totality,
            &crate::compiler::effect_audit::Totality::ProvenTotal,
            m,
        )?) {
            return Ok(false); // parent's intrinsic prefix only; no condition-purity premise
        }
        self.profile_premise(m)?;
        let Anchor::Expression {
            expression,
            access_path,
        } = &self.coordinate(parent, m)?.local
        else {
            return Err(c::Error::DifferentUniverse("decision parent role"));
        };
        let ResolvedOperationalExprNode::Seq(children) = self.node(parent, m)? else {
            return Err(c::Error::DifferentUniverse("decision parent sequence"));
        };
        if !fixed_eq(&children.len(), &2usize, m)? {
            return Err(c::Error::DifferentUniverse("decision parent arity"));
        }
        let mut sequence = None;
        for relation in &self.topology().sequences {
            m.read::<p::SequenceRelation>()?;
            if fixed_eq(&relation.sequence, &parent, m)? {
                if sequence.is_some() {
                    return Err(c::Error::Duplicate("decision sequence"));
                }
                sequence = Some(relation);
            }
        }
        let sequence = sequence.ok_or(c::Error::Missing("decision sequence"))?;
        if !fixed_eq(&sequence.ordered_children.len(), &2usize, m)?
            || !fixed_eq(&sequence.ordered_slots.len(), &2usize, m)?
        {
            return Err(c::Error::DifferentUniverse("decision sequence arity"));
        }
        for (ordinal, expected) in [condition, choice].into_iter().enumerate() {
            m.charge(c::Resource::Lookups, 3)?;
            m.read::<Point>()?;
            m.read::<Point>()?;
            m.read::<ResolvedOperationalExprId>()?;
            if !fixed_eq(&sequence.ordered_children[ordinal], &expected, m)? {
                return Err(c::Error::DifferentUniverse("decision child binding"));
            }
            self.expression_is(expected, children[ordinal], m)?;
            let mut child_path = f::Encoder::new();
            child_path.raw(access_path, m)?;
            child_path.tag(0x10, m)?;
            child_path.count(ordinal, m)?;
            child_path.tag(0, m)?;
            if !matches!(&self.coordinate(expected, m)?.local,
                Anchor::Expression { access_path: actual, .. }
                    if bytes_eq(actual, child_path.as_slice(), m)?)
            {
                return Err(c::Error::DifferentUniverse("decision child path"));
            }
            self.coordinate_payload(
                expected,
                p::PropagatedCoordinateKind::ExpressionOccurrence,
                2,
                child_path.as_slice(),
                m,
            )?;
            let ordinal_u32 = u32::try_from(ordinal).map_err(|_| c::Error::Overflow)?;
            let slot = sequence.ordered_slots[ordinal];
            if !matches!(&self.coordinate(slot, m)?.local,
                Anchor::SequenceChild { expression: actual, access_path: actual_path, ordinal: actual_ordinal }
                    if fixed_eq(actual, expression, m)? && bytes_eq(actual_path, access_path, m)?
                        && fixed_eq(actual_ordinal, &ordinal_u32, m)?)
            {
                return Err(c::Error::DifferentUniverse("decision slot path"));
            }
            let mut slot_path = f::Encoder::new();
            slot_path.raw(access_path, m)?;
            slot_path.tag(0x31, m)?;
            slot_path.raw(&ordinal_u32.to_le_bytes(), m)?;
            self.coordinate_payload(
                slot,
                p::PropagatedCoordinateKind::SequenceChild,
                3,
                slot_path.as_slice(),
                m,
            )?;
        }
        m.charge(c::Resource::Lookups, 2)?;
        m.read::<Point>()?;
        m.read::<Point>()?;
        let slots = [sequence.ordered_slots[0], sequence.ordered_slots[1]];
        let mut own_choice = None;
        for relation in &self.topology().choices {
            m.read::<p::ChoiceRelation>()?;
            if fixed_eq(&relation.expression, &choice, m)? {
                if own_choice.is_some() {
                    return Err(c::Error::Duplicate("decision choice"));
                }
                own_choice = Some(relation);
            }
        }
        let own_choice = own_choice.ok_or(c::Error::Missing("decision choice"))?;
        let Anchor::Expression {
            expression: choice_expression,
            access_path: choice_path,
        } = &self.coordinate(choice, m)?.local
        else {
            return Err(c::Error::DifferentUniverse("decision choice role"));
        };
        let ResolvedOperationalExprNode::Choice {
            region: ResolvedOperationalRegionIdentity::Structural(region),
            arms,
        } = self.node(choice, m)?
        else {
            return Err(c::Error::DifferentUniverse("decision choice structure"));
        };
        if !fixed_eq(&region.kind, &source_region.kind, m)?
            || !Self::occurrence_equal(&region.occurrence, &source_region.occurrence, m)?
            || !Self::occurrence_equal(&region.occurrence, &source.occurrence, m)?
            || !fixed_eq(&arms.len(), &source_arms.len(), m)?
            || !fixed_eq(&arms.len(), &own_choice.ordered_arms.len(), m)?
            || !fixed_eq(&arms.len(), &own_choice.ordered_bodies.len(), m)?
        {
            return Err(c::Error::DifferentUniverse(
                "decision region or arm association",
            ));
        }
        let mut historical_owner = None;
        for (_, summary) in self.owner.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            if fixed_eq(&summary.definition, &source.occurrence.owner_definition, m)? {
                if historical_owner.is_some() {
                    return Err(c::Error::Duplicate("decision region owner"));
                }
                historical_owner = Some(summary.identity.canonical_bytes());
            }
        }
        let owner = historical_owner.ok_or(c::Error::Missing("decision region owner"))?;
        let mut region_path = f::Encoder::new();
        region_path.raw(choice_path, m)?;
        region_path.tag(0x41, m)?;
        region_path.tag(1, m)?; // structural region identity
        region_path.bytes(owner, m)?;
        region_path.path(&source_region.occurrence.structural_path, m)?;
        use crate::compiler::effect_structure::{
            OperationalArmIdentity as Arm, StructuralRegionKind as Region,
        };
        region_path.tag(
            match source_region.kind {
                Region::Case => 1,
                Region::Decision => 2,
                Region::OptionTraversal => 3,
                Region::VectorTraversal => 4,
            },
            m,
        )?;
        if !matches!(&self.coordinate(own_choice.region, m)?.local,
            Anchor::ChoiceRegion { expression: actual, access_path: actual_path }
                if fixed_eq(actual, choice_expression, m)? && bytes_eq(actual_path, choice_path, m)?)
        {
            return Err(c::Error::DifferentUniverse("decision region path"));
        }
        self.coordinate_payload(
            own_choice.region,
            p::PropagatedCoordinateKind::ChoiceRegion,
            4,
            region_path.as_slice(),
            m,
        )?;
        for (ordinal, (arm, source_arm)) in arms.iter().zip(source_arms.iter()).enumerate() {
            m.read::<crate::compiler::effect_resolution::ResolvedOperationalArm>()?;
            m.read::<OperationalArm>()?;
            if !matches!(&arm.identity, ResolvedOperationalArmIdentity::Structural(identity)
                if fixed_eq(identity, &source_arm.identity, m)?)
            {
                return Err(c::Error::DifferentUniverse("decision arm identity"));
            }
            m.charge(c::Resource::Lookups, 2)?;
            m.read::<Point>()?;
            m.read::<Point>()?;
            let arm_point = own_choice.ordered_arms[ordinal];
            let body = own_choice.ordered_bodies[ordinal];
            let ordinal_u32 = u32::try_from(ordinal).map_err(|_| c::Error::Overflow)?;
            let identity = [
                1u8,
                match source_arm.identity {
                    Arm::CaseLeft => 1,
                    Arm::CaseRight => 2,
                    Arm::DecisionTrue => 3,
                    Arm::DecisionFalse => 4,
                    Arm::OptionNone => 5,
                    Arm::OptionSome => 6,
                },
            ];
            let mut arm_path = f::Encoder::new();
            arm_path.raw(region_path.as_slice(), m)?;
            arm_path.tag(0x42, m)?;
            arm_path.raw(&ordinal_u32.to_le_bytes(), m)?;
            arm_path.bytes(&identity, m)?;
            if !matches!(&self.coordinate(arm_point, m)?.local,
                Anchor::ChoiceArm { expression: actual, access_path: actual_path, ordinal: actual_ordinal }
                    if fixed_eq(actual, choice_expression, m)? && bytes_eq(actual_path, choice_path, m)?
                        && fixed_eq(actual_ordinal, &ordinal_u32, m)?)
            {
                return Err(c::Error::DifferentUniverse("decision arm path"));
            }
            self.coordinate_payload(
                arm_point,
                p::PropagatedCoordinateKind::ChoiceArm,
                5,
                arm_path.as_slice(),
                m,
            )?;
            let mut body_path = f::Encoder::new();
            body_path.raw(choice_path, m)?;
            body_path.tag(0x20, m)?;
            body_path.count(ordinal, m)?;
            body_path.tag(1, m)?;
            body_path.bytes(&identity, m)?;
            self.expression_is(body, arm.body, m)?;
            if !matches!(&self.coordinate(body, m)?.local,
                Anchor::Expression { access_path: actual, .. } if bytes_eq(actual, body_path.as_slice(), m)?)
            {
                return Err(c::Error::DifferentUniverse("decision arm body path"));
            }
            self.coordinate_payload(
                body,
                p::PropagatedCoordinateKind::ExpressionOccurrence,
                2,
                body_path.as_slice(),
                m,
            )?;
        }
        let mut expected = Vec::new();
        for edge in [
            (parent, slots[0], false),
            (slots[0], condition, false),
            (condition, slots[1], true),
            (slots[1], choice, false),
            (choice, own_choice.region, false),
        ] {
            f::push(&mut expected, edge, m)?;
        }
        for (&arm, &body) in own_choice
            .ordered_arms
            .iter()
            .zip(own_choice.ordered_bodies.iter())
        {
            m.read::<Point>()?;
            m.read::<Point>()?;
            f::push(&mut expected, (own_choice.region, arm, false), m)?;
            f::push(&mut expected, (arm, body, false), m)?;
        }
        let mut counts = Vec::new();
        for _ in 0..expected.len() {
            f::push(&mut counts, 0usize, m)?;
        }
        for edge in &self.topology().predecessors {
            m.read::<p::PredecessorRelation>()?;
            let mut checked = false;
            for (index, triple) in expected.iter().enumerate() {
                m.read::<(Point, Point, bool)>()?;
                if fixed_eq(
                    &(edge.predecessor, edge.successor, edge.requires_continuation),
                    triple,
                    m,
                )? {
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<usize>()?;
                    m.charge(c::Resource::Records, size_of::<usize>())?;
                    counts[index] = counts[index].checked_add(1).ok_or(c::Error::Overflow)?;
                    checked = true;
                }
            }
            if !checked {
                // No extra incoming entry for either child, either slot, or the
                // region; no extra outgoing rule from a slot or choice phase.
                for point in [condition, choice, slots[0], slots[1], own_choice.region] {
                    if fixed_eq(&edge.successor, &point, m)? {
                        return Err(c::Error::DifferentUniverse(
                            "decision unrelated predecessor",
                        ));
                    }
                }
                for point in [choice, slots[0], slots[1]] {
                    if fixed_eq(&edge.predecessor, &point, m)? {
                        return Err(c::Error::DifferentUniverse("decision unrelated successor"));
                    }
                }
                if fixed_eq(&edge.predecessor, &own_choice.region, m)? {
                    return Err(c::Error::DifferentUniverse(
                        "decision unrelated region successor",
                    ));
                }
                for (&arm, &body) in own_choice
                    .ordered_arms
                    .iter()
                    .zip(own_choice.ordered_bodies.iter())
                {
                    m.read::<Point>()?;
                    m.read::<Point>()?;
                    if fixed_eq(&edge.successor, &arm, m)?
                        || fixed_eq(&edge.successor, &body, m)?
                        || fixed_eq(&edge.predecessor, &arm, m)?
                    {
                        return Err(c::Error::DifferentUniverse("decision unrelated arm edge"));
                    }
                }
            }
        }
        for count in counts {
            m.read::<usize>()?;
            if !fixed_eq(&count, &1usize, m)? {
                return Err(c::Error::DifferentUniverse("decision predecessor census"));
            }
        }
        // Only the exact sequence/choice families may mention these synthetic
        // roles. The condition itself can be an arbitrary source expression.
        let reject = |other: Point, m: &mut c::Meter| -> c::Result<()> {
            for point in [choice, slots[0], slots[1], own_choice.region] {
                if fixed_eq(&other, &point, m)? {
                    return Err(c::Error::DifferentUniverse("decision unrelated update"));
                }
            }
            for &point in &own_choice.ordered_arms {
                m.read::<Point>()?;
                if fixed_eq(&other, &point, m)? {
                    return Err(c::Error::DifferentUniverse("decision unrelated arm update"));
                }
            }
            Ok(())
        };
        for relation in &self.topology().sequences {
            m.read::<p::SequenceRelation>()?;
            reject(relation.sequence, m)?;
            if !fixed_eq(&relation.sequence, &parent, m)? {
                for &point in relation
                    .ordered_slots
                    .iter()
                    .chain(relation.ordered_children.iter())
                {
                    m.read::<Point>()?;
                    reject(point, m)?;
                }
            }
        }
        for relation in &self.topology().choices {
            m.read::<p::ChoiceRelation>()?;
            if !fixed_eq(&relation.expression, &choice, m)? {
                reject(relation.expression, m)?;
                reject(relation.region, m)?;
                for &point in relation
                    .ordered_arms
                    .iter()
                    .chain(relation.ordered_bodies.iter())
                {
                    m.read::<Point>()?;
                    reject(point, m)?;
                }
            }
        }
        for relation in &self.topology().definitions {
            m.read::<p::DefinitionRelation>()?;
            for point in [relation.entry, relation.root, relation.projection] {
                reject(point, m)?;
            }
        }
        for relation in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            reject(relation.expression, m)?;
            reject(relation.invocation, m)?;
            match relation.target {
                p::InvocationTargetRelation::Definition(point)
                | p::InvocationTargetRelation::RecursiveMember(point) => reject(point, m)?,
                _ => (),
            }
        }
        for relation in &self.topology().controls {
            m.read::<p::ControlRelation>()?;
            if let Some(point) = relation.expression {
                reject(point, m)?;
            }
            reject(relation.equation, m)?;
            for &point in &relation.ordered_outcomes {
                m.read::<Point>()?;
                reject(point, m)?;
            }
        }
        // All structural/provenance checks precede a declined continuation or
        // destination premise. Malformed retained associations never become gaps.
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Coverage>()?;
        let parent_cell = self
            .ledger
            .get(parent.index())
            .ok_or(c::Error::Missing("decision parent coverage"))?;
        if !fixed_eq(&parent_cell.state, &1u8, m)?
            || !self.covered(parent, out, m)?
            || !self.covered(condition, out, m)?
        {
            return Ok(false);
        }
        for &body in &own_choice.ordered_bodies {
            m.read::<Point>()?;
            if !self.covered(body, out, m)? {
                return Ok(false);
            }
        }
        let parent_fact = self.fact(parent, m)?;
        let condition_fact = self.fact(condition, m)?;
        let (Some(parent_fact), Some(condition_fact)) = (parent_fact, condition_fact) else {
            return Ok(false);
        };
        if !condition_fact[1] {
            return Ok(false);
        }
        if !fixed_eq(&condition_fact[0], &parent_fact[0], m)? {
            return Err(c::Error::DifferentUniverse("decision condition entry"));
        }
        // Complete native pair equality and empty outcomes; destination is an
        // actually emitted whole Decision record, never a construction flag.
        self.alias(choice, parent, out, m)?;
        self.covered(choice, out, m)
    }
}
