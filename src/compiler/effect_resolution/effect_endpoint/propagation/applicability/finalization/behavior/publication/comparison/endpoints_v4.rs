//! Borrowed endpoint projection with a source-wide per-coordinate coverage ledger.
//! Structural matching reads retained EA-2/EA-3D topology; no facts are solved here.
use super::*;
use crate::compiler::effect_audit::LocalOperationalFacts;
use crate::compiler::effect_resolution::effect_endpoint as ep;
use crate::compiler::effect_resolution::{
    ResolvedOperationalArmIdentity, ResolvedOperationalExprId, ResolvedOperationalRegionIdentity,
};
use crate::compiler::effect_structure::{
    OperationalArm, OperationalOccurrenceExpr, OperationalOccurrenceKey, OperationalStructureExpr,
};
use ep::propagation as p;
use p::{PropagatedCoordinateId as Point, PropagatedLocalAnchor as Anchor};
#[path = "endpoint_correspondence_v4.rs"]
mod correspondence;
use correspondence::Coverage;
#[path = "endpoint_contexts_v4.rs"]
mod contexts;
#[path = "endpoint_decision_alias_v4.rs"]
mod decision_alias;
use decision_alias::DecisionWork;
#[path = "endpoint_singleton_dispatch_v4.rs"]
mod singleton_dispatch;

// Only fixed-size Copy operands are passed here (IDs, tags, arities, and
// finite optional facts). No owned/string/path equality hides behind this debit.
fn fixed_eq<T: Copy + Eq>(left: &T, right: &T, m: &mut c::Meter) -> c::Result<bool> {
    let bytes = size_of::<T>().checked_mul(2).ok_or(c::Error::Overflow)?;
    m.charge(c::Resource::SourceBytes, bytes)?;
    m.charge(c::Resource::ComparedBytes, bytes)?;
    Ok(left == right)
}

fn bytes_eq(left: &[u8], right: &[u8], m: &mut c::Meter) -> c::Result<bool> {
    m.charge(
        c::Resource::SourceBytes,
        left.len()
            .checked_add(right.len())
            .ok_or(c::Error::Overflow)?,
    )?;
    m.bytes_equal(left, right)
}

/// `bytes_eq` of two coordinates' canonical bytes: the same charges in the same
/// order, compared in place without a temporary copy.
fn coordinate_eq(
    left: &ep::StableEndpointCoordinate,
    right: &ep::StableEndpointCoordinate,
    m: &mut c::Meter,
) -> c::Result<bool> {
    let compared = left
        .canonical_len()
        .checked_add(right.canonical_len())
        .ok_or(c::Error::Overflow)?;
    m.charge(c::Resource::SourceBytes, compared)?;
    m.charge(c::Resource::ComparedBytes, compared)?;
    Ok(left == right)
}

/// `bytes_eq` of a coordinate's canonical bytes with `right`, without a copy.
fn coordinate_bytes_eq(
    left: &ep::StableEndpointCoordinate,
    right: &[u8],
    m: &mut c::Meter,
) -> c::Result<bool> {
    let compared = left
        .canonical_len()
        .checked_add(right.len())
        .ok_or(c::Error::Overflow)?;
    m.charge(c::Resource::SourceBytes, compared)?;
    m.charge(c::Resource::ComparedBytes, compared)?;
    Ok(left.canonical_bytes_eq(right))
}

#[derive(Clone, Copy)]
struct Work<'a> {
    source: &'a OperationalOccurrenceExpr,
    point: Point,
}

struct View<'a> {
    owner: &'a EffectAuditedMonoCatProgram,
    // 0 uncovered; 1 emitted; 2 checked alias; 3 explicit gap; 4 construction. Every coordinate
    // ends in exactly one category, though a transparent structural wrapper can
    // expose the same retained point under more than one source occurrence.
    ledger: Vec<Coverage>,
    emissions: Vec<f::Record>,
}
impl<'a> View<'a> {
    fn topology(&self) -> &'a p::PropagationTopology {
        &self.owner.completed.ea4a.ea3e.propagation.topology
    }
    fn coordinate(&self, point: Point, m: &mut c::Meter) -> c::Result<&'a p::PropagatedCoordinate> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<p::PropagatedCoordinate>()?;
        self.topology()
            .coordinates
            .get(point.index())
            .ok_or(c::Error::Missing("endpoint coordinate"))
    }
    fn outcomes(
        &self,
        point: Point,
        m: &mut c::Meter,
    ) -> c::Result<&'a [p::PropagatedEndpointOutcome]> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<p::PropagatedOutcomeRecord>()?;
        let row = self
            .owner
            .completed
            .ea4a
            .ea3e
            .propagation
            .outcomes
            .records
            .get(point.index())
            .ok_or(c::Error::Missing("endpoint outcome row"))?;
        let coordinate = self.coordinate(point, m)?;
        if !coordinate_eq(&row.coordinate, &coordinate.stable, m)? {
            return Err(c::Error::DifferentUniverse("endpoint outcome coordinate"));
        }
        Ok(&row.ordered_outcomes)
    }
    fn fact(&self, point: Point, m: &mut c::Meter) -> c::Result<Option<[bool; 2]>> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<p::PropagatedFactRecord>()?;
        let row = self
            .owner
            .completed
            .ea4a
            .ea3e
            .propagation
            .facts
            .records
            .get(point.index())
            .ok_or(c::Error::Missing("endpoint fact row"))?;
        let coordinate = self.coordinate(point, m)?;
        if !coordinate_eq(&row.coordinate, &coordinate.stable, m)? {
            return Err(c::Error::DifferentUniverse("endpoint fact coordinate"));
        }
        let execute = match &row.reachability {
            p::PropagatedReachability::Unknown => false,
            p::PropagatedReachability::MayExecute => true,
            p::PropagatedReachability::ProvenUnreachable(_) => return Ok(None),
        };
        let continue_ = match &row.continuation {
            p::PropagatedContinuation::Unknown => false,
            p::PropagatedContinuation::MayContinue => true,
            p::PropagatedContinuation::ProvenNoContinuation(_) => return Ok(None),
        };
        Ok(Some([execute, continue_]))
    }
    fn mark(&mut self, point: Point, state: u8, m: &mut c::Meter) -> c::Result<()> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Coverage>()?;
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<u8>())?;
        m.charge(c::Resource::Records, size_of::<Coverage>())?;
        let cell = self
            .ledger
            .get_mut(point.index())
            .ok_or(c::Error::Missing("endpoint coverage cell"))?;
        if cell.state == 0 || state == 1 {
            cell.state = state;
        }
        Ok(())
    }
    fn gap(
        &mut self,
        point: Point,
        reason: &'static str,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut key = f::Encoder::new();
        // Diagnostic identity only: versioned source bytes never enter a matched record.
        key.bytes_parts(&self.coordinate(point, m)?.stable.canonical_parts(), m)?;
        out.gap(f::Channel::Endpoints, reason, key, m)?;
        self.mark(point, 3, m)
    }
    fn emit_fact(
        &mut self,
        point: Point,
        owner: &[u8],
        path: &[u16],
        tag: u8,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let Some(value) = self.fact(point, m)? else {
            return self.gap(
                point,
                "positive V4 endpoint fact has no production-V5 witness counterpart",
                out,
                m,
            );
        };
        let mut key = f::coordinate(owner, path, 4, m)?;
        key.tag(tag, m)?;
        let mut bytes = f::Encoder::new();
        bytes.bool(value[0], m)?;
        bytes.bool(value[1], m)?;
        out.add(f::Channel::Endpoints, key, bytes, m)?;
        self.cover_emission(point, out, m)
    }
    fn alias(
        &mut self,
        extra: Point,
        represented: Point,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        // Callers first establish the exact owning relation and its operands.
        // Equal fact bytes alone never establish provenance or merge coordinates.
        let left = self.fact(extra, m)?;
        let right = self.fact(represented, m)?;
        let empty_left = self.outcomes(extra, m)?.is_empty();
        let empty_right = self.outcomes(represented, m)?.is_empty();
        if left.is_some() && fixed_eq(&left, &right, m)? && empty_left && empty_right {
            self.mark(extra, 2, m)?;
            m.charge(c::Resource::Records, size_of::<Option<Point>>())?;
            m.charge(c::Resource::Lookups, 1)?;
            self.ledger
                .get_mut(extra.index())
                .ok_or(c::Error::Missing("alias coverage"))?
                .representative = Some(represented);
            Ok(())
        } else {
            self.gap(
                extra,
                "endpoint alias provenance exists but complete retained operands differ",
                out,
                m,
            )
        }
    }
    fn node(&self, point: Point, m: &mut c::Meter) -> c::Result<&'a ResolvedOperationalExprNode> {
        let Anchor::Expression { expression, .. } = &self.coordinate(point, m)?.local else {
            return Err(c::Error::DifferentUniverse(
                "structural endpoint is not expression",
            ));
        };
        let mut found = None;
        for (id, value) in self.owner.full_snapshot().resolved_expressions.iter() {
            m.read::<ResolvedOperationalExprNode>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(id, expression, m)? {
                if found.is_some() {
                    return Err(c::Error::Duplicate("endpoint expression"));
                }
                found = Some(value);
            }
        }
        found.ok_or(c::Error::Missing("endpoint expression"))
    }
    fn expression_is(
        &self,
        point: Point,
        expected: ResolvedOperationalExprId,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        if !matches!(&self.coordinate(point, m)?.local, Anchor::Expression { expression, .. } if fixed_eq(expression, &expected, m)?)
        {
            return Err(c::Error::DifferentUniverse("endpoint relation body"));
        }
        Ok(())
    }
    fn sequence(
        &mut self,
        point: Point,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<&'a [Point]> {
        let ResolvedOperationalExprNode::Seq(nodes) = self.node(point, m)? else {
            return Err(c::Error::DifferentUniverse(
                "endpoint expected resolved sequence",
            ));
        };
        let mut found = None;
        for relation in self.topology().sequences.iter() {
            m.read::<p::SequenceRelation>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(&relation.sequence, &point, m)? {
                if found.is_some() {
                    return Err(c::Error::Duplicate("endpoint sequence relation"));
                }
                found = Some(relation);
            }
        }
        let relation = found.ok_or(c::Error::Missing("endpoint sequence relation"))?;
        if !fixed_eq(&nodes.len(), &relation.ordered_children.len(), m)?
            || !fixed_eq(&nodes.len(), &relation.ordered_slots.len(), m)?
        {
            return Err(c::Error::DifferentUniverse("endpoint sequence population"));
        }
        for (ordinal, (borrowed_node, borrowed_child)) in nodes
            .iter()
            .zip(relation.ordered_children.iter())
            .enumerate()
        {
            m.read::<ResolvedOperationalExprId>()?;
            m.read::<Point>()?;
            let (node, child) = (*borrowed_node, *borrowed_child);
            self.expression_is(child, node, m)?;
            let Anchor::Expression {
                access_path: parent_path,
                ..
            } = &self.coordinate(point, m)?.local
            else {
                unreachable!()
            };
            let mut expected_path = f::Encoder::new();
            expected_path.raw(parent_path, m)?;
            expected_path.tag(0x10, m)?;
            expected_path.count(ordinal, m)?;
            expected_path.tag(0, m)?;
            if !matches!(&self.coordinate(child, m)?.local, Anchor::Expression { access_path, .. }
                if bytes_eq(access_path, expected_path.as_slice(), m)?)
            {
                return Err(c::Error::DifferentUniverse("endpoint sequence child path"));
            }
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Point>()?;
            let slot = relation.ordered_slots[ordinal];
            match &self.coordinate(slot, m)?.local {
                Anchor::SequenceChild {
                    ordinal: actual,
                    expression,
                    access_path,
                } => {
                    let Anchor::Expression {
                        expression: parent,
                        access_path: parent_path,
                    } = &self.coordinate(point, m)?.local
                    else {
                        unreachable!()
                    };
                    if !fixed_eq(&(*actual as usize), &ordinal, m)?
                        || !fixed_eq(expression, parent, m)?
                        || !bytes_eq(access_path, parent_path, m)?
                    {
                        return Err(c::Error::DifferentUniverse(
                            "endpoint sequence slot provenance",
                        ));
                    }
                }
                _ => return Err(c::Error::DifferentUniverse("endpoint sequence slot kind")),
            }
            self.alias(slot, child, out, m)?;
        }
        Ok(&relation.ordered_children)
    }
    fn occurrence_equal(
        a: &OperationalOccurrenceKey,
        b: &OperationalOccurrenceKey,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let same_owner = fixed_eq(&a.owner_definition, &b.owner_definition, m)?;
        let bytes = a
            .structural_path
            .len()
            .checked_add(b.structural_path.len())
            .and_then(|n| n.checked_mul(2))
            .ok_or(c::Error::Overflow)?;
        m.charge(c::Resource::SourceBytes, bytes)?;
        m.charge(c::Resource::ComparedBytes, bytes)?;
        Ok(same_owner && a.structural_path == b.structural_path)
    }
    fn local_equal(
        &self,
        a: &LocalOperationalFacts,
        b: &LocalOperationalFacts,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let encode = |value: &LocalOperationalFacts, m: &mut c::Meter| -> c::Result<f::Encoder> {
            m.read::<LocalOperationalFacts>()?;
            let mut bytes = f::Encoder::new();
            f::effects(&value.intrinsic.effects, &mut bytes, m, |s, e, m| {
                self.owner.encode_scc_ref(s, map, e, m)
            })?;
            f::failures(
                &value.intrinsic.failure.ordered_failures,
                &mut bytes,
                m,
                |s, e, m| self.owner.encode_scc_ref(s, map, e, m),
            )?;
            f::resources(&value.intrinsic.resources, &mut bytes, m, |s, e, m| {
                self.owner.encode_scc_ref(s, map, e, m)
            })?;
            f::totality(value.intrinsic.failure.totality, &mut bytes, m)?;
            Ok(bytes)
        };
        let left = encode(a, m)?;
        let right = encode(b, m)?;
        Ok(fixed_eq(&a.composition, &b.composition, m)?
            && bytes_eq(left.as_slice(), right.as_slice(), m)?)
    }
    fn local(
        &self,
        source: &OperationalOccurrenceExpr,
        point: Point,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let ResolvedOperationalExprNode::Local { occurrence, facts } = self.node(point, m)? else {
            return Err(c::Error::DifferentUniverse("endpoint expected local"));
        };
        if !Self::occurrence_equal(occurrence, &source.occurrence, m)?
            || !self.local_equal(facts, &source.local, map, m)?
        {
            return Err(c::Error::DifferentUniverse("endpoint local provenance"));
        }
        Ok(())
    }
    fn parts(
        &mut self,
        source: &OperationalOccurrenceExpr,
        point: Point,
        count: usize,
        map: &f::Correspondence<'_>,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<Vec<Point>> {
        m.read::<LocalOperationalFacts>()?;
        // Exact constructor test used by prepend_local_if_needed, not summary solving.
        let summary = &source.local.intrinsic;
        let prefix = !(matches!(
            summary.effects,
            crate::compiler::effect_audit::SemanticEffectExpr::Empty
        ) && matches!(
            summary.failure.ordered_failures,
            crate::compiler::effect_audit::OrderedFailureExpr::Empty
        ) && matches!(
            summary.resources,
            crate::compiler::effect_audit::ResourceObservationExpr::Empty
        ) && fixed_eq(
            &summary.failure.totality,
            &crate::compiler::effect_audit::Totality::ProvenTotal,
            m,
        )?);
        let total = count
            .checked_add(usize::from(prefix))
            .ok_or(c::Error::Overflow)?;
        let mut parts = Vec::new();
        if fixed_eq(&total, &1usize, m)? {
            f::push(&mut parts, point, m)?;
        } else {
            for child in self.sequence(point, out, m)? {
                m.read::<Point>()?;
                f::push(&mut parts, *child, m)?;
            }
        }
        if !fixed_eq(&parts.len(), &total, m)? {
            return Err(c::Error::DifferentUniverse(
                "endpoint resolved structural arity",
            ));
        }
        if prefix {
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Point>()?;
            let local = parts[0];
            self.local(source, local, map, m)?;
            self.gap(
                local,
                "intrinsic-prefix endpoint phase has no retained V5 row fact",
                out,
                m,
            )?;
            m.charge(
                c::Resource::Records,
                parts
                    .len()
                    .checked_mul(size_of::<Point>())
                    .ok_or(c::Error::Overflow)?,
            )?;
            parts.remove(0);
        }
        Ok(parts)
    }
    fn choice(
        &mut self,
        source: &OperationalOccurrenceExpr,
        point: Point,
        source_arms: &'a [OperationalArm],
        pending: &mut Vec<Work<'a>>,
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let ResolvedOperationalExprNode::Choice {
            region: ResolvedOperationalRegionIdentity::Structural(region),
            arms,
        } = self.node(point, m)?
        else {
            return Err(c::Error::DifferentUniverse("endpoint structural choice"));
        };
        let source_region = match &source.structure {
            OperationalStructureExpr::Choice { region, .. }
            | OperationalStructureExpr::ConditionThenChoice { region, .. } => region,
            _ => return Err(c::Error::DifferentUniverse("endpoint source choice")),
        };
        if !fixed_eq(&region.kind, &source_region.kind, m)?
            || !Self::occurrence_equal(&region.occurrence, &source_region.occurrence, m)?
        {
            return Err(c::Error::DifferentUniverse(
                "endpoint choice region provenance",
            ));
        }
        let mut found = None;
        for relation in self.topology().choices.iter() {
            m.read::<p::ChoiceRelation>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(&relation.expression, &point, m)? {
                if found.is_some() {
                    return Err(c::Error::Duplicate("endpoint choice relation"));
                }
                found = Some(relation);
            }
        }
        let relation = found.ok_or(c::Error::Missing("endpoint choice relation"))?;
        if !fixed_eq(&arms.len(), &source_arms.len(), m)?
            || !fixed_eq(&arms.len(), &relation.ordered_arms.len(), m)?
            || !fixed_eq(&arms.len(), &relation.ordered_bodies.len(), m)?
        {
            return Err(c::Error::DifferentUniverse("endpoint choice arity"));
        }
        self.alias(relation.region, point, out, m)?;
        for (ordinal, (arm, source_arm)) in arms.iter().zip(source_arms).enumerate() {
            m.read::<crate::compiler::effect_resolution::ResolvedOperationalArm>()?;
            m.read::<OperationalArm>()?;
            if !matches!(&arm.identity, ResolvedOperationalArmIdentity::Structural(identity) if fixed_eq(identity, &source_arm.identity, m)?)
            {
                return Err(c::Error::DifferentUniverse(
                    "endpoint structural arm identity",
                ));
            }
            m.charge(c::Resource::Lookups, 2)?;
            m.read::<Point>()?;
            m.read::<Point>()?;
            let body = relation.ordered_bodies[ordinal];
            self.expression_is(body, arm.body, m)?;
            self.alias(relation.ordered_arms[ordinal], body, out, m)?;
            f::push(
                pending,
                Work {
                    source: &source_arm.body,
                    point: body,
                },
                m,
            )?;
        }
        Ok(())
    }
    fn control(
        &mut self,
        source: &OperationalOccurrenceExpr,
        point: Point,
        owner: &[u8],
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId>
    {
        let ResolvedOperationalExprNode::Control {
            occurrence,
            equation,
        } = self.node(point, m)?
        else {
            return Err(c::Error::DifferentUniverse("endpoint expected control"));
        };
        if !Self::occurrence_equal(occurrence, &source.occurrence, m)? {
            return Err(c::Error::DifferentUniverse("endpoint control occurrence"));
        }
        let mut found = None;
        for relation in self.topology().controls.iter() {
            m.read::<p::ControlRelation>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(&relation.expression, &Some(point), m)? {
                if found.is_some() {
                    return Err(c::Error::Duplicate("endpoint control relation"));
                }
                found = Some(relation);
            }
        }
        let relation = found.ok_or(c::Error::Missing("endpoint control relation"))?;
        if !matches!(&self.coordinate(relation.equation,m)?.local, Anchor::ControlEquation(actual) if fixed_eq(actual, equation, m)?)
        {
            return Err(c::Error::DifferentUniverse(
                "endpoint control equation provenance",
            ));
        }
        self.alias(relation.equation, point, out, m)?;
        let tags = ep::rules::control_outcomes(relation.kind);
        if !fixed_eq(&tags.len(), &relation.ordered_outcomes.len(), m)? {
            return Err(c::Error::DifferentUniverse(
                "endpoint control outcome count",
            ));
        }
        for (ordinal, borrowed_outcome) in relation.ordered_outcomes.iter().enumerate() {
            m.read::<Point>()?;
            let outcome = *borrowed_outcome;
            let Anchor::ControlOutcome {
                equation: actual,
                outcome: kind,
            } = &self.coordinate(outcome, m)?.local
            else {
                return Err(c::Error::DifferentUniverse(
                    "endpoint control outcome anchor",
                ));
            };
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<u8>()?;
            if !fixed_eq(actual, equation, m)? || !fixed_eq(&kind.tag(), &tags[ordinal], m)? {
                return Err(c::Error::DifferentUniverse("endpoint control outcome tag"));
            }
            let Some(fact) = self.fact(outcome, m)? else {
                self.gap(
                    outcome,
                    "positive control-outcome fact has no production-V5 counterpart",
                    out,
                    m,
                )?;
                continue;
            };
            let payload = self.outcomes(outcome, m)?;
            if !fixed_eq(&payload.len(), &1usize, m)? {
                self.gap(outcome,"control endpoint outcome expression is not one retained normal/unknown outcome",out,m)?;
                continue;
            }
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<p::PropagatedEndpointOutcome>()?;
            let normal = match &payload[0] {
                p::PropagatedEndpointOutcome::NormalReturn => true,
                p::PropagatedEndpointOutcome::Unknown => false,
                _ => {
                    self.gap(
                        outcome,
                        "control endpoint outcome has unsupported retained payload",
                        out,
                        m,
                    )?;
                    continue;
                }
            };
            let mut key = f::coordinate(owner, &source.occurrence.structural_path, 4, m)?;
            key.tag(2, m)?;
            key.count(ordinal, m)?;
            let mut value = f::Encoder::new();
            value.tag(kind.tag(), m)?;
            value.bool(fact[0], m)?;
            value.bool(fact[1], m)?;
            value.bool(normal, m)?;
            out.add(f::Channel::Endpoints, key, value, m)?;
            self.cover_emission(outcome, out, m)?;
        }
        Ok(*equation)
    }
    fn iterate_step(
        &self,
        equation: crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId,
        step: &OperationalOccurrenceExpr,
        m: &mut c::Meter,
    ) -> c::Result<Point> {
        let mut manifest = None;
        for current in self.owner.full_snapshot().control_dependencies.iter() {
            m.read::<CurrentControlManifest>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if let CurrentControlManifest::Iterate(value) = current {
                if fixed_eq(&value.equation, &equation, m)? {
                    if manifest.is_some() {
                        return Err(c::Error::Duplicate("endpoint Iterate manifest"));
                    }
                    manifest = Some(value);
                }
            }
        }
        let manifest = manifest.ok_or(c::Error::Missing("endpoint Iterate manifest"))?;
        if !Self::occurrence_equal(&manifest.step_occurrence, &step.occurrence, m)? {
            return Err(c::Error::DifferentUniverse(
                "endpoint Iterate step occurrence",
            ));
        }
        let mut historical = None;
        for (_, definition) in self.owner.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(
                &definition.definition,
                &manifest.occurrence.owner_definition,
                m,
            )? {
                if historical.is_some() {
                    return Err(c::Error::Duplicate("endpoint Iterate owner"));
                }
                historical = Some(definition.identity.canonical_bytes());
            }
        }
        // Match the exact retained iterate_root_path encoding, with metered
        // allocation; no original semantic constructor is called.
        let mut path = f::Encoder::new();
        path.bytes(ep::EXPRESSION_ACCESS_DOMAIN, m)?;
        path.raw(&ep::IDENTITY_VERSION.to_le_bytes(), m)?;
        path.tag(3, m)?;
        path.bytes(
            historical.ok_or(c::Error::Missing("endpoint Iterate owner"))?,
            m,
        )?;
        path.path(&manifest.occurrence.structural_path, m)?;
        path.path(&manifest.relative_step_path, m)?;
        let mut found = None;
        for (i, coordinate) in self.topology().coordinates.iter().enumerate() {
            m.read::<p::PropagatedCoordinate>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if let Anchor::Expression {
                expression,
                access_path,
            } = &coordinate.local
            {
                if fixed_eq(expression, &manifest.step_expression, m)?
                    && bytes_eq(access_path, path.as_slice(), m)?
                {
                    if found.is_some() {
                        return Err(c::Error::Duplicate("endpoint Iterate root"));
                    }
                    found = Some(Point::new(i).map_err(|_| c::Error::Overflow)?);
                }
            }
        }
        found.ok_or(c::Error::Missing("endpoint Iterate detached root"))
    }
}

impl EffectAuditedMonoCatProgram {
    pub(super) fn emit_endpoint_projection(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let propagation = &self.completed.ea4a.ea3e.propagation;
        m.read::<usize>()?;
        m.read::<usize>()?;
        m.read::<usize>()?;
        let count = propagation.topology.coordinates.len();
        if !fixed_eq(&propagation.facts.records.len(), &count, m)?
            || !fixed_eq(&propagation.outcomes.records.len(), &count, m)?
        {
            return Err(c::Error::DifferentUniverse("endpoint source-wide census"));
        }
        let mut ledger = Vec::new();
        for _ in 0..count {
            f::push(&mut ledger, Coverage::default(), m)?;
        }
        let mut view = View {
            owner: self,
            emissions: Vec::new(),
            ledger,
        };
        view.profile_premise(m)?;
        let mut pending = Vec::new();
        let mut decisions = Vec::new();
        for (definition, source) in self.full_snapshot().structural_definitions.iter() {
            m.read::<OperationalOccurrenceExpr>()?;
            let owner = self.mapped_definition(*definition, map, m)?;
            let mut relation = None;
            for candidate in view.topology().definitions.iter() {
                m.read::<p::DefinitionRelation>()?;
                m.charge(c::Resource::Lookups, 1)?;
                if matches!(&view.coordinate(candidate.entry,m)?.local,Anchor::Definition(actual) if fixed_eq(actual, definition, m)?)
                {
                    if relation.is_some() {
                        return Err(c::Error::Duplicate("endpoint definition root"));
                    }
                    relation = Some(candidate);
                }
            }
            let relation = relation.ok_or(c::Error::Missing("endpoint definition root"))?;
            if !fixed_eq(&source.occurrence.owner_definition, definition, m)?
                || !source.occurrence.structural_path.is_empty()
            {
                return Err(c::Error::DifferentUniverse(
                    "endpoint source root occurrence",
                ));
            }
            view.alias(relation.entry, relation.root, out, m)?;
            // Definition outcomes were emitted by emit_definition_outcomes. Its
            // fact remains a separate, uncovered projection-role operand below.
            let _ = owner;
            f::push(
                &mut pending,
                Work {
                    source,
                    point: relation.root,
                },
                m,
            )?;
        }
        while !pending.is_empty() {
            m.charge(c::Resource::Records, size_of::<Work<'_>>())?;
            let Work { source, point } = pending
                .pop()
                .ok_or(c::Error::Missing("endpoint work item"))?;
            m.read::<OperationalOccurrenceExpr>()?;
            let owner = self.mapped_definition(source.occurrence.owner_definition, map, m)?;
            view.emit_fact(point, owner, &source.occurrence.structural_path, 1, out, m)?;
            match &source.structure {
                OperationalStructureExpr::Leaf => view.local(source, point, map, m)?,
                OperationalStructureExpr::Seq(children) => {
                    let parts = view.parts(source, point, children.len(), map, out, m)?;
                    for (source, point) in children.iter().zip(parts.iter()) {
                        m.read::<Point>()?;
                        f::push(
                            &mut pending,
                            Work {
                                source,
                                point: *point,
                            },
                            m,
                        )?;
                    }
                }
                OperationalStructureExpr::Choice { arms, .. } => {
                    let parts = view.parts(source, point, 1, map, out, m)?;
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<Point>()?;
                    view.choice(source, parts[0], arms, &mut pending, out, m)?;
                }
                OperationalStructureExpr::ConditionThenChoice {
                    condition, arms, ..
                } => {
                    let parts = view.parts(source, point, 2, map, out, m)?;
                    m.charge(c::Resource::Lookups, 2)?;
                    m.read::<Point>()?;
                    m.read::<Point>()?;
                    f::push(
                        &mut pending,
                        Work {
                            source: condition,
                            point: parts[0],
                        },
                        m,
                    )?;
                    view.choice(source, parts[1], arms, &mut pending, out, m)?;
                    m.charge(c::Resource::Lookups, 2)?;
                    m.read::<Point>()?;
                    m.read::<Point>()?;
                    f::push(
                        &mut decisions,
                        DecisionWork {
                            source,
                            parent: point,
                            condition: parts[0],
                            choice: parts[1],
                        },
                        m,
                    )?;
                }
                OperationalStructureExpr::EvaluateThenCall { evaluated, call } => {
                    let parts = view.parts(
                        source,
                        point,
                        evaluated.len().checked_add(1).ok_or(c::Error::Overflow)?,
                        map,
                        out,
                        m,
                    )?;
                    for (source, point) in evaluated.iter().zip(parts.iter()) {
                        m.read::<Point>()?;
                        f::push(
                            &mut pending,
                            Work {
                                source,
                                point: *point,
                            },
                            m,
                        )?;
                    }
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<Point>()?;
                    let invocation = *parts
                        .last()
                        .ok_or(c::Error::Missing("endpoint invocation phase"))?;
                    match view.node(invocation, m)? {
                        ResolvedOperationalExprNode::Invocation {
                            invocation: identity,
                            ..
                        }
                        | ResolvedOperationalExprNode::RecursiveMemberInvocation {
                            invocation: identity,
                            ..
                        } => {
                            m.charge(
                                c::Resource::ComparedBytes,
                                identity
                                    .call_occurrence_path
                                    .len()
                                    .checked_add(call.occurrence.structural_path.len())
                                    .and_then(|n| n.checked_mul(2))
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            m.charge(
                                c::Resource::SourceBytes,
                                identity
                                    .call_occurrence_path
                                    .len()
                                    .checked_add(call.occurrence.structural_path.len())
                                    .and_then(|n| n.checked_mul(2))
                                    .ok_or(c::Error::Overflow)?,
                            )?;
                            if !fixed_eq(
                                &identity.caller_definition,
                                &call.occurrence.owner_definition,
                                m,
                            )? || identity.call_occurrence_path
                                != call.occurrence.structural_path
                            {
                                return Err(c::Error::DifferentUniverse(
                                    "endpoint invocation occurrence",
                                ));
                            }
                        }
                        ResolvedOperationalExprNode::Choice {
                            region: ResolvedOperationalRegionIdentity::IndirectDispatch(actual),
                            ..
                        } if View::occurrence_equal(actual, &call.occurrence, m)? => {}
                        _ => {
                            return Err(c::Error::DifferentUniverse(
                                "endpoint call phase provenance",
                            ));
                        }
                    }
                    view.emit_fact(
                        invocation,
                        owner,
                        &call.occurrence.structural_path,
                        7,
                        out,
                        m,
                    )?;
                    view.singleton_dispatch_endpoint_alias(source, invocation, owner, out, m)?;
                }
                OperationalStructureExpr::Traversal(_) => {
                    view.control(source, point, owner, out, m)?;
                }
                OperationalStructureExpr::Iterate { step, .. } => {
                    let equation = view.control(source, point, owner, out, m)?;
                    let root = view.iterate_step(equation, step, m)?;
                    view.emit_fact(root, owner, &step.occurrence.structural_path, 6, out, m)?;
                    let mut entered_edges = 0usize;
                    for edge in view.topology().predecessors.iter() {
                        m.read::<p::PredecessorRelation>()?;
                        if fixed_eq(&edge.predecessor, &point, m)?
                            && fixed_eq(&edge.successor, &root, m)?
                        {
                            if edge.requires_continuation {
                                return Err(c::Error::DifferentUniverse(
                                    "Iterate step entry must precede exit",
                                ));
                            }
                            entered_edges =
                                entered_edges.checked_add(1).ok_or(c::Error::Overflow)?;
                        }
                    }
                    if entered_edges != 1 {
                        return Err(c::Error::Missing("exact Iterate step entry edge"));
                    }
                    f::push(
                        &mut pending,
                        Work {
                            source: step,
                            point: root,
                        },
                        m,
                    )?;
                }
            }
        }
        // Complete the named fact correspondence after source records emit.
        while !decisions.is_empty() {
            m.charge(c::Resource::Records, size_of::<DecisionWork<'_>>())?;
            m.read::<DecisionWork<'_>>()?;
            let decision = decisions.pop().ok_or(c::Error::Missing("decision work"))?;
            view.decision_endpoint_alias(decision, out, m)?;
        }
        for relation in view.topology().invocations.iter() {
            m.read::<p::InvocationRelation>()?;
            view.invocation_target_provenance(relation, m)?;
        }
        for i in 0..count {
            let point = Point::new(i).map_err(|_| c::Error::Overflow)?;
            view.member_context(point, out, m)?;
        }
        for i in 0..count {
            let point = Point::new(i).map_err(|_| c::Error::Overflow)?;
            view.detached_invocation_context(point, out, map, m)?;
        }
        // Invocation wrappers are aliases only of their exact expression copy,
        // never of another copy that happens to have the same call occurrence.
        for relation in view.topology().invocations.iter() {
            m.read::<p::InvocationRelation>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Coverage>()?;
            if !fixed_eq(&view.ledger[relation.expression.index()].state, &0u8, m)? {
                view.alias(relation.invocation, relation.expression, out, m)?;
            }
        }
        for i in 0..count {
            let point = Point::new(i).map_err(|_| c::Error::Overflow)?;
            view.auxiliary(point, m)?;
        }
        for i in 0..count {
            let point = Point::new(i).map_err(|_| c::Error::Overflow)?;
            m.read::<Coverage>()?;
            if view.ledger[i].state == 2 && !view.covered(point, out, m)? {
                view.gap(
                    point,
                    "endpoint alias lacks an emitted or construction-checked terminal",
                    out,
                    m,
                )?;
            }
            // Bind every fact/outcome row, including diagnostic-only populations.
            let _ = view.fact(point, m)?;
            let outcomes = view.outcomes(point, m)?;
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<Coverage>()?;
            if fixed_eq(&view.ledger[i].state, &0u8, m)? {
                let reason = match &view.coordinate(point, m)?.local {
                    Anchor::Definition(_) => "unmapped definition-entry endpoint role",
                    Anchor::Expression { .. } => {
                        "unmapped detached or intermediate expression endpoint scope"
                    }
                    Anchor::SequenceChild { .. } => "unmapped sequence-slot endpoint scope",
                    Anchor::ChoiceRegion { .. } => "unmapped choice-region endpoint scope",
                    Anchor::ChoiceArm { .. } => "unmapped choice-arm endpoint scope",
                    Anchor::Invocation { .. } | Anchor::RecursiveInvocation { .. } => {
                        "unmapped invocation-phase endpoint scope"
                    }
                    Anchor::CallableScc(_) => "V4 SCC endpoint fact has no retained V5 role",
                    Anchor::CallableMember { .. } => {
                        "V4 member endpoint fact is not definition-entry reachability"
                    }
                    Anchor::ControlEquation(_) => "unmapped control-equation endpoint scope",
                    Anchor::ControlOutcome { .. } => "unmapped control-outcome endpoint scope",
                    Anchor::EndpointOutcomeProjection(_) => {
                        "V4 projection-coordinate fact has no retained V5 role; ordered definition outcomes compared separately"
                    }
                };
                view.gap(point, reason, out, m)?;
            }
            if !outcomes.is_empty()
                && !matches!(
                    &view.coordinate(point, m)?.local,
                    Anchor::ControlOutcome { .. } | Anchor::EndpointOutcomeProjection(_)
                )
            {
                view.gap(point,"additional retained endpoint-outcome payload has no structural-row counterpart",out,m)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod metering_tests {
    use super::*;
    use crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId;
    use crate::compiler::effect_structure::{OperationalArmIdentity, StructuralRegionKind};
    use crate::pcg::ids::DefId;
    use cranelift_entity::EntityRef;
    use std::cell::Cell;

    fn limits(bytes: usize) -> c::Limits {
        let bytes = u64::try_from(bytes).unwrap();
        c::Limits {
            channels: [bytes, 0, 0, bytes],
            aggregate: bytes.checked_mul(2).unwrap(),
        }
    }

    // G2 (card claude-c/0016): the in-place coordinate comparisons and the
    // part-wise encoder write must match the pre-change materialized route on
    // result and on every meter channel, at the exact budget and one short of
    // it on each charged channel and on the aggregate. They allocate nothing.
    #[test]
    fn g2_opt1_in_place_coordinate_work_charges_as_materialized_bytes() {
        let shared: std::sync::Arc<[u8]> = std::sync::Arc::from(b"binding identity".to_vec());
        let coordinate = |suffix: &[u8]| {
            ep::StableEndpointCoordinate::from_shared_payload(ep::SharedCoordinatePayload {
                prefix: b"prefix".to_vec(),
                shared: std::sync::Arc::clone(&shared),
                suffix: suffix.to_vec(),
            })
            .unwrap()
        };
        let left = coordinate(b"a");
        for right in [coordinate(b"a"), coordinate(b"bb")] {
            let (left_bytes, right_bytes) = (left.to_canonical_bytes(), right.to_canonical_bytes());
            let both = u64::try_from(left_bytes.len() + right_bytes.len()).unwrap();
            let mut budgets = vec![limits(left_bytes.len() + right_bytes.len())];
            for short in 0..3 {
                let mut budget = limits(left_bytes.len() + right_bytes.len());
                match short {
                    0 => budget.channels[0] = both - 1,
                    1 => budget.channels[3] = both - 1,
                    _ => budget.aggregate = 2 * both - 1,
                }
                budgets.push(budget);
            }
            for budget in budgets {
                let (mut in_place, mut materialized) = (
                    c::Meter::new(c::Limits { ..budget }),
                    c::Meter::new(c::Limits { ..budget }),
                );
                assert_eq!(
                    coordinate_eq(&left, &right, &mut in_place),
                    bytes_eq(&left_bytes, &right_bytes, &mut materialized)
                );
                assert_eq!(in_place.used, materialized.used);
                assert_eq!(in_place.aggregate, materialized.aggregate);
                let (mut in_place, mut materialized) = (
                    c::Meter::new(c::Limits { ..budget }),
                    c::Meter::new(c::Limits { ..budget }),
                );
                assert_eq!(
                    coordinate_bytes_eq(&left, &right_bytes, &mut in_place),
                    bytes_eq(&left_bytes, &right_bytes, &mut materialized)
                );
                assert_eq!(in_place.used, materialized.used);
                assert_eq!(in_place.aggregate, materialized.aggregate);
            }
            let mut reference = c::Meter::new(c::Limits::default());
            let mut expected = f::Encoder::new();
            expected.bytes(&right_bytes, &mut reference).unwrap();
            let mut budgets = vec![(reference.used, reference.aggregate)];
            for channel in 0..4 {
                if reference.used[channel] > 0 {
                    let mut channels = reference.used;
                    channels[channel] -= 1;
                    budgets.push((channels, reference.aggregate));
                }
            }
            budgets.push((reference.used, reference.aggregate - 1));
            for (channels, aggregate) in budgets {
                let budget = || c::Limits {
                    channels,
                    aggregate,
                };
                let (mut in_place, mut materialized) =
                    (c::Meter::new(budget()), c::Meter::new(budget()));
                let (mut parts, mut whole) = (f::Encoder::new(), f::Encoder::new());
                assert_eq!(
                    parts.bytes_parts(&right.canonical_parts(), &mut in_place),
                    whole.bytes(&right_bytes, &mut materialized)
                );
                assert_eq!(parts.as_slice(), whole.as_slice());
                assert_eq!(in_place.used, materialized.used);
                assert_eq!(in_place.aggregate, materialized.aggregate);
            }
            assert_eq!(expected.as_slice().len(), 8 + right_bytes.len());
        }
    }

    // Each call describes one actual owning-helper equality operation: two
    // fixed operands are read once and compared once. Expected work is supplied
    // by the named operand type, never discovered by replaying a successful run.
    fn boundary<T: Copy + Eq>(left: T, right: T, expected: bool, operand_bytes: usize) {
        let bytes = operand_bytes.checked_mul(2).unwrap();
        let mut exact = c::Meter::new(limits(bytes));
        assert_eq!(fixed_eq(&left, &right, &mut exact), Ok(expected));
        assert_eq!(exact.used, [bytes as u64, 0, 0, bytes as u64]);

        let mut source_short = limits(bytes);
        source_short.channels[0] -= 1;
        let mut denied = c::Meter::new(source_short);
        assert_eq!(
            fixed_eq(&left, &right, &mut denied),
            Err(c::Error::Interrupted(c::Resource::SourceBytes))
        );
        assert_eq!(denied.used, [0; 4]);
        assert_eq!(denied.aggregate, 0);

        let mut compare_short = limits(bytes);
        compare_short.channels[3] -= 1;
        let mut denied = c::Meter::new(compare_short);
        assert_eq!(
            fixed_eq(&left, &right, &mut denied),
            Err(c::Error::Interrupted(c::Resource::ComparedBytes))
        );
        assert_eq!(denied.used, [bytes as u64, 0, 0, 0]);
        assert_eq!(denied.aggregate, bytes as u64);

        let mut aggregate_short = limits(bytes);
        aggregate_short.aggregate -= 1;
        let mut denied = c::Meter::new(aggregate_short);
        assert_eq!(
            fixed_eq(&left, &right, &mut denied),
            Err(c::Error::AggregateInterrupted)
        );
        assert_eq!(denied.used, [bytes as u64, 0, 0, 0]);
        assert_eq!(denied.aggregate, bytes as u64);
    }

    #[test]
    fn i3d66_endpoint_comparison_exact_and_short_per_fixed_role() {
        let a = Point::new(2).unwrap();
        let b = Point::new(9).unwrap();
        // Sequence/choice relation keys, and optional control relation keys.
        boundary(a, a, true, size_of::<Point>());
        boundary(a, b, false, size_of::<Point>());
        boundary(Some(a), Some(a), true, size_of::<Option<Point>>());
        boundary(None, Some(a), false, size_of::<Option<Point>>());
        // Resolved expression, Iterate manifest equation, and canonical owner joins.
        boundary(
            ResolvedOperationalExprId::new(3),
            ResolvedOperationalExprId::new(3),
            true,
            size_of::<ResolvedOperationalExprId>(),
        );
        boundary(
            ResolvedControlEquationId::new(4),
            ResolvedControlEquationId::new(5),
            false,
            size_of::<ResolvedControlEquationId>(),
        );
        boundary(DefId::new(1), DefId::new(1), true, size_of::<DefId>());
        // Arity, converted slot ordinal, outcome tag, region, structural arm.
        boundary(3usize, 3usize, true, size_of::<usize>());
        boundary(7usize, 8usize, false, size_of::<usize>());
        boundary(9u8, 10u8, false, size_of::<u8>());
        boundary(
            StructuralRegionKind::Decision,
            StructuralRegionKind::Decision,
            true,
            size_of::<StructuralRegionKind>(),
        );
        boundary(
            OperationalArmIdentity::CaseLeft,
            OperationalArmIdentity::CaseRight,
            false,
            size_of::<OperationalArmIdentity>(),
        );
        // Alias equality includes the optional-fact discriminator, not merely two booleans.
        boundary(
            Some([false, true]),
            Some([false, true]),
            true,
            size_of::<Option<[bool; 2]>>(),
        );
        boundary(
            None,
            Some([false, false]),
            false,
            size_of::<Option<[bool; 2]>>(),
        );
    }

    #[test]
    fn i3d66_endpoint_comparison_denial_precedes_equality_effect() {
        #[derive(Clone, Copy)]
        struct Probe<'a> {
            value: u32,
            visits: &'a Cell<usize>,
        }
        impl PartialEq for Probe<'_> {
            fn eq(&self, other: &Self) -> bool {
                self.visits.set(self.visits.get() + 1);
                self.value == other.value
            }
        }
        impl Eq for Probe<'_> {}
        let visits = Cell::new(0);
        let left = Probe {
            value: 17,
            visits: &visits,
        };
        let right = Probe {
            value: 17,
            visits: &visits,
        };
        let bytes = 2 * size_of::<Probe<'_>>();
        let mut budget = limits(bytes);
        budget.channels[3] -= 1;
        let mut denied = c::Meter::new(budget);
        assert_eq!(
            fixed_eq(&left, &right, &mut denied),
            Err(c::Error::Interrupted(c::Resource::ComparedBytes))
        );
        assert_eq!(
            visits.get(),
            0,
            "the denied comparison must never invoke Eq"
        );
        assert_eq!(
            denied.aggregate, bytes as u64,
            "only the preceding read debit remains spent"
        );
        let mut exact = c::Meter::new(limits(bytes));
        assert_eq!(fixed_eq(&left, &right, &mut exact), Ok(true));
        assert_eq!(visits.get(), 1);
    }

    #[test]
    fn i3d66_endpoint_occurrence_join_debits_owner_and_complete_paths() {
        let left = OperationalOccurrenceKey {
            owner_definition: DefId::new(7),
            structural_path: Box::new([1, 0, 2]),
        };
        let same = OperationalOccurrenceKey {
            owner_definition: DefId::new(7),
            structural_path: Box::new([1, 0, 2]),
        };
        let tail = OperationalOccurrenceKey {
            owner_definition: DefId::new(7),
            structural_path: Box::new([1, 0, 3]),
        };
        // Independent census: two DefIds plus six u16 path elements, for each
        // resource. Both equal and near-tail unequal cases admit full operands.
        let owners = 2 * size_of::<DefId>();
        let bytes = owners + 6 * size_of::<u16>();
        for (right, expected) in [(&same, true), (&tail, false)] {
            let mut exact = c::Meter::new(limits(bytes));
            assert_eq!(
                View::occurrence_equal(&left, right, &mut exact),
                Ok(expected)
            );
            assert_eq!(exact.used, [bytes as u64, 0, 0, bytes as u64]);

            let mut budget = limits(bytes);
            budget.channels[0] -= 1;
            let mut denied = c::Meter::new(budget);
            assert_eq!(
                View::occurrence_equal(&left, right, &mut denied),
                Err(c::Error::Interrupted(c::Resource::SourceBytes))
            );
            assert_eq!(denied.used, [owners as u64, 0, 0, owners as u64]);

            let mut budget = limits(bytes);
            budget.channels[3] -= 1;
            let mut denied = c::Meter::new(budget);
            assert_eq!(
                View::occurrence_equal(&left, right, &mut denied),
                Err(c::Error::Interrupted(c::Resource::ComparedBytes))
            );
            assert_eq!(denied.used, [bytes as u64, 0, 0, owners as u64]);
        }
        assert_eq!(left.structural_path.as_ref(), &[1, 0, 2]);
        assert_eq!(tail.structural_path.as_ref(), &[1, 0, 3]);
    }
}

#[cfg(test)]
#[path = "endpoint_provenance_hooks.rs"]
mod provenance_hooks;

#[path = "endpoint_invocation_v4.rs"]
mod invocation_provenance;

#[cfg(test)]
#[path = "endpoint_provenance_extension_hooks.rs"]
mod provenance_extension_hooks;
