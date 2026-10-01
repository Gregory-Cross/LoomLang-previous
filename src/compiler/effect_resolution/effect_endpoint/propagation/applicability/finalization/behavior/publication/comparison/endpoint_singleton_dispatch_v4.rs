//! Caller-phase coverage for a complete checked singleton indirect dispatch.
//! Source occurrence paths and resolved access paths have different producers.
//! This rule joins their owners explicitly and never solves endpoint facts.
use super::*;
use crate::compiler::effect_resolution::{
    DefinitionOperationalBody, InvocationRegionIdentity, OperationalMemberEquation,
    OperationalSccEquationSet, ResolvedInvocationTarget, ResolvedOperationalArm,
};
use crate::compiler::effect_structure::SymbolicCallRef;
use crate::pcg::callable_topology::{CallableCallSite, CallableEdge};

impl View<'_> {
    pub(super) fn singleton_dispatch_endpoint_alias(
        &mut self,
        source: &OperationalOccurrenceExpr,
        dispatch: Point,
        phase_owner: &[u8],
        out: &mut f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        m.read::<OperationalOccurrenceExpr>()?;
        let OperationalStructureExpr::EvaluateThenCall { call, .. } = &source.structure else {
            return Err(c::Error::DifferentUniverse("singleton source call"));
        };
        m.read::<SymbolicCallRef>()?;
        let CallableEdge::Indirect {
            protocol,
            closed_candidates: Some(candidates),
        } = &call.edge
        else {
            return Ok(false);
        };
        if !Self::occurrence_equal(&source.occurrence, &call.occurrence, m)? {
            return Err(c::Error::DifferentUniverse("singleton source occurrence"));
        }

        // The source list must be the complete list checked by the owning
        // materialized topology, not a filtered resolved-arm population.
        let materialized =
            retained_materialized(&self.owner.completed.ea4a.ea3e.propagation.base.source);
        let topology = materialized.callable_topology();
        m.charge(c::Resource::Lookups, 1)?;
        #[cfg(test)]
        controls::boundary(
            "source_site",
            m,
            c::Resource::SourceBytes,
            size_of::<CallableCallSite>(),
        )?;
        m.read::<CallableCallSite>()?;
        let site = topology
            .call_sites()
            .get(call.call_site)
            .ok_or(c::Error::Missing("singleton source call site"))?;
        let CallableEdge::Indirect {
            protocol: site_protocol,
            closed_candidates: Some(site_candidates),
        } = &site.edge
        else {
            return Err(c::Error::DifferentUniverse("singleton source call kind"));
        };
        if !fixed_eq(&site.owner_definition, &call.occurrence.owner_definition, m)?
            || !fixed_eq(site_protocol, protocol, m)?
            || !fixed_eq(&site_candidates.len(), &candidates.len(), m)?
        {
            return Err(c::Error::DifferentUniverse("singleton source population"));
        }
        for (candidate, site_candidate) in candidates.iter().zip(site_candidates.iter()) {
            m.read::<DefId>()?;
            m.read::<DefId>()?;
            if !fixed_eq(candidate, site_candidate, m)? {
                return Err(c::Error::DifferentUniverse("singleton source candidate"));
            }
        }
        m.charge(c::Resource::Lookups, 1)?;
        let paths = topology
            .structural_occurrences()
            .at(call.occurrence.owner_definition, site.node)
            .ok_or(c::Error::Missing("singleton source site occurrences"))?;
        let mut occurrences = 0usize;
        for path in paths.iter() {
            m.read::<Box<[u16]>>()?;
            let bytes = path
                .len()
                .checked_add(call.occurrence.structural_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::SourceBytes, bytes)?;
            m.charge(c::Resource::ComparedBytes, bytes)?;
            if path.as_ref() == call.occurrence.structural_path.as_ref() {
                occurrences = occurrences.checked_add(1).ok_or(c::Error::Overflow)?;
            }
        }
        if !fixed_eq(&occurrences, &1usize, m)? || candidates.is_empty() {
            return Err(c::Error::DifferentUniverse(
                "singleton source site association",
            ));
        }
        if !fixed_eq(&candidates.len(), &1usize, m)? {
            return Ok(false); // A genuine multi-candidate call keeps its uncovered roles.
        }
        self.profile_premise(m)?;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<DefId>()?;
        let candidate = candidates[0];
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Option<crate::pcg::ids::CallableEntrySignatureId>>()?;
        if !fixed_eq(
            &materialized
                .module()
                .callable_signatures
                .by_definition
                .get(candidate)
                .copied()
                .flatten(),
            &Some(*protocol),
            m,
        )? {
            return Err(c::Error::DifferentUniverse("singleton candidate protocol"));
        }
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Option<CanonicalDefinitionIdentity>>()?;
        let canonical = topology
            .canonical_definition_identity(candidate)
            .ok_or(c::Error::Missing("singleton canonical candidate"))?;
        let mut candidate_summary = None;
        let mut caller_summary = None;
        for (id, summary) in self.owner.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            if fixed_eq(&summary.definition, &candidate, m)? {
                if candidate_summary.is_some() {
                    return Err(c::Error::Duplicate("singleton candidate summary"));
                }
                m.read::<crate::compiler::effect_resolution::DefinitionOperationalSummaryId>()?;
                candidate_summary = Some((*id, summary));
            }
            if fixed_eq(&summary.definition, &call.occurrence.owner_definition, m)? {
                if caller_summary.is_some() {
                    return Err(c::Error::Duplicate("singleton caller summary"));
                }
                caller_summary = Some(summary);
            }
        }
        let (candidate_id, candidate_summary) =
            candidate_summary.ok_or(c::Error::Missing("singleton candidate summary"))?;
        let caller_summary = caller_summary.ok_or(c::Error::Missing("singleton caller summary"))?;
        if !bytes_eq(
            canonical.canonical_bytes(),
            candidate_summary.identity.canonical_bytes(),
            m,
        )? {
            return Err(c::Error::DifferentUniverse("singleton canonical summary"));
        }
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Option<CanonicalDefinitionIdentity>>()?;
        let canonical_caller = topology
            .canonical_definition_identity(call.occurrence.owner_definition)
            .ok_or(c::Error::Missing("singleton canonical caller"))?;
        if !bytes_eq(
            canonical_caller.canonical_bytes(),
            caller_summary.identity.canonical_bytes(),
            m,
        )? {
            return Err(c::Error::DifferentUniverse("singleton caller identity"));
        }

        let Anchor::Expression {
            expression,
            access_path,
        } = &self.coordinate(dispatch, m)?.local
        else {
            return Err(c::Error::DifferentUniverse("singleton dispatch role"));
        };
        let ResolvedOperationalExprNode::Choice {
            region: ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence),
            arms,
        } = self.node(dispatch, m)?
        else {
            return Err(c::Error::DifferentUniverse("singleton resolved dispatch"));
        };
        if !Self::occurrence_equal(occurrence, &call.occurrence, m)?
            || !fixed_eq(&arms.len(), &1usize, m)?
        {
            return Err(c::Error::DifferentUniverse("singleton resolved population"));
        }
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<ResolvedOperationalArm>()?;
        let arm = &arms[0];
        let ResolvedOperationalArmIdentity::IndirectCandidate {
            ordinal,
            definition,
        } = &arm.identity
        else {
            return Err(c::Error::DifferentUniverse("singleton candidate arm kind"));
        };
        if !fixed_eq(ordinal, &0u32, m)? {
            return Err(c::Error::DifferentUniverse("singleton candidate ordinal"));
        }
        #[cfg(test)]
        controls::boundary(
            "candidate_identity",
            m,
            c::Resource::ComparedBytes,
            definition
                .canonical_bytes()
                .len()
                .checked_add(canonical.canonical_bytes().len())
                .ok_or(c::Error::Overflow)?,
        )?;
        if !bytes_eq(definition.canonical_bytes(), canonical.canonical_bytes(), m)? {
            return Err(c::Error::DifferentUniverse("singleton candidate identity"));
        }
        let mut choice = None;
        for relation in &self.topology().choices {
            m.read::<p::ChoiceRelation>()?;
            if fixed_eq(&relation.expression, &dispatch, m)? {
                if choice.is_some() {
                    return Err(c::Error::Duplicate("singleton choice relation"));
                }
                choice = Some(relation);
            }
        }
        let choice = choice.ok_or(c::Error::Missing("singleton choice relation"))?;
        if !fixed_eq(&choice.ordered_arms.len(), &1usize, m)?
            || !fixed_eq(&choice.ordered_bodies.len(), &1usize, m)?
        {
            return Err(c::Error::DifferentUniverse("singleton endpoint population"));
        }
        m.charge(c::Resource::Lookups, 2)?;
        m.read::<Point>()?;
        m.read::<Point>()?;
        let arm_point = choice.ordered_arms[0];
        let body = choice.ordered_bodies[0];
        self.expression_is(body, arm.body, m)?;
        self.coordinate_payload(
            dispatch,
            p::PropagatedCoordinateKind::ExpressionOccurrence,
            2,
            access_path,
            m,
        )?;

        // The region retains the source occurrence; the candidate body extends
        // the resolved dispatch access path. Neither path is rewritten as the other.
        let mut region_path = f::Encoder::new();
        #[cfg(test)]
        controls::boundary(
            "dispatch_path",
            m,
            c::Resource::Records,
            access_path.len().checked_mul(2).ok_or(c::Error::Overflow)?,
        )?;
        region_path.raw(access_path, m)?;
        region_path.tag(0x41, m)?;
        region_path.tag(2, m)?;
        region_path.bytes(canonical_caller.canonical_bytes(), m)?;
        region_path.path(&call.occurrence.structural_path, m)?;
        if !matches!(&self.coordinate(choice.region, m)?.local,
            Anchor::ChoiceRegion { expression: actual, access_path: path }
                if fixed_eq(actual, expression, m)? && bytes_eq(path, access_path, m)?)
        {
            return Err(c::Error::DifferentUniverse("singleton region path"));
        }
        self.coordinate_payload(
            choice.region,
            p::PropagatedCoordinateKind::ChoiceRegion,
            4,
            region_path.as_slice(),
            m,
        )?;
        let mut arm_identity = f::Encoder::new();
        arm_identity.tag(2, m)?;
        arm_identity.raw(&ordinal.to_le_bytes(), m)?;
        arm_identity.bytes(canonical.canonical_bytes(), m)?;
        let mut arm_path = f::Encoder::new();
        arm_path.raw(region_path.as_slice(), m)?;
        arm_path.tag(0x42, m)?;
        arm_path.raw(&ordinal.to_le_bytes(), m)?;
        arm_path.bytes(arm_identity.as_slice(), m)?;
        if !matches!(&self.coordinate(arm_point, m)?.local,
            Anchor::ChoiceArm { expression: actual, access_path: path, ordinal: actual_ordinal }
                if fixed_eq(actual, expression, m)? && bytes_eq(path, access_path, m)?
                    && fixed_eq(actual_ordinal, ordinal, m)?)
        {
            return Err(c::Error::DifferentUniverse("singleton arm path"));
        }
        self.coordinate_payload(
            arm_point,
            p::PropagatedCoordinateKind::ChoiceArm,
            5,
            arm_path.as_slice(),
            m,
        )?;
        let mut body_path = f::Encoder::new();
        body_path.raw(access_path, m)?;
        body_path.tag(0x20, m)?;
        body_path.count(0, m)?;
        body_path.tag(1, m)?;
        body_path.bytes(arm_identity.as_slice(), m)?;
        if !matches!(&self.coordinate(body, m)?.local,
            Anchor::Expression { access_path: actual, .. } if bytes_eq(actual, body_path.as_slice(), m)?)
        {
            return Err(c::Error::DifferentUniverse("singleton body path"));
        }
        self.coordinate_payload(
            body,
            p::PropagatedCoordinateKind::ExpressionOccurrence,
            2,
            body_path.as_slice(),
            m,
        )?;
        let mut invocation = None;
        for relation in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            if fixed_eq(&relation.expression, &body, m)? {
                if invocation.is_some() {
                    return Err(c::Error::Duplicate("singleton invocation relation"));
                }
                invocation = Some(relation);
            }
        }
        let invocation = invocation.ok_or(c::Error::Missing("singleton invocation relation"))?;
        // This existing checker proves resolved-target -> endpoint-target only.
        self.invocation_target_provenance(invocation, m)?;
        let wrapper = invocation.invocation;
        let (identity, recursive) = match self.node(body, m)? {
            ResolvedOperationalExprNode::Invocation {
                invocation: identity,
                target: ResolvedInvocationTarget::Definition(id),
            } => {
                if !fixed_eq(id, &candidate_id, m)? {
                    return Err(c::Error::DifferentUniverse("singleton source target"));
                }
                let p::InvocationTargetRelation::Definition(target) = invocation.target else {
                    return Err(c::Error::DifferentUniverse(
                        "singleton definition target role",
                    ));
                };
                self.coordinate_payload(
                    target,
                    p::PropagatedCoordinateKind::DefinitionEntry,
                    1,
                    canonical.canonical_bytes(),
                    m,
                )?;
                (identity, None)
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                invocation: identity,
                scc,
                target_member,
            } => {
                let DefinitionOperationalBody::RecursiveEntry {
                    scc: source_scc,
                    equation_set,
                    entry_member,
                } = &candidate_summary.body
                else {
                    return Err(c::Error::DifferentUniverse(
                        "singleton recursive source target",
                    ));
                };
                if !fixed_eq(scc, source_scc, m)? || !fixed_eq(target_member, entry_member, m)? {
                    return Err(c::Error::DifferentUniverse(
                        "singleton recursive source member",
                    ));
                }
                let p::InvocationTargetRelation::RecursiveMember(target) = invocation.target else {
                    return Err(c::Error::DifferentUniverse(
                        "singleton recursive target role",
                    ));
                };
                if !matches!(&self.coordinate(target, m)?.local,
                    Anchor::CallableMember { equation_set: actual_set, member }
                        if fixed_eq(actual_set, equation_set, m)? && fixed_eq(member, target_member, m)?)
                {
                    return Err(c::Error::DifferentUniverse(
                        "singleton recursive target association",
                    ));
                }
                let mut exact_set = None;
                for (id, set) in self.owner.full_snapshot().equation_sets.iter() {
                    m.read::<OperationalSccEquationSet>()?;
                    if fixed_eq(id, equation_set, m)? {
                        if exact_set.is_some() {
                            return Err(c::Error::Duplicate("singleton recursive equation set"));
                        }
                        exact_set = Some(set);
                    }
                }
                let set = exact_set.ok_or(c::Error::Missing("singleton recursive equation set"))?;
                if !fixed_eq(&set.scc, scc, m)? {
                    return Err(c::Error::DifferentUniverse(
                        "singleton recursive equation SCC",
                    ));
                }
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<OperationalMemberEquation>()?;
                let member = set
                    .members
                    .get(*target_member as usize)
                    .ok_or(c::Error::Missing("singleton recursive equation member"))?;
                if !fixed_eq(&member.member_ordinal, target_member, m)?
                    || !bytes_eq(
                        member.definition.canonical_bytes(),
                        canonical.canonical_bytes(),
                        m,
                    )?
                {
                    return Err(c::Error::DifferentUniverse(
                        "singleton recursive candidate member",
                    ));
                }
                let mut exact_scc = None;
                for (id, record) in self.owner.full_snapshot().scc_records.iter() {
                    m.read::<CanonicalOperationalSccRecord>()?;
                    if fixed_eq(id, scc, m)? {
                        if exact_scc.is_some() {
                            return Err(c::Error::Duplicate("singleton recursive SCC"));
                        }
                        exact_scc = Some(record);
                    }
                }
                let record = exact_scc.ok_or(c::Error::Missing("singleton recursive SCC"))?;
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<crate::compiler::effect_scc::CanonicalSccMember>()?;
                let canonical_member = record
                    .members
                    .get(*target_member as usize)
                    .ok_or(c::Error::Missing("singleton canonical member"))?;
                if !fixed_eq(&canonical_member.ordinal, target_member, m)?
                    || !bytes_eq(
                        canonical_member.definition.canonical_bytes(),
                        canonical.canonical_bytes(),
                        m,
                    )?
                {
                    return Err(c::Error::DifferentUniverse(
                        "singleton canonical member association",
                    ));
                }
                let mut payload = f::Encoder::new();
                payload.bytes(&record.canonical_bytes, m)?;
                payload.raw(&target_member.to_le_bytes(), m)?;
                payload.bytes(canonical.canonical_bytes(), m)?;
                self.coordinate_payload(
                    target,
                    p::PropagatedCoordinateKind::CallableMember,
                    9,
                    payload.as_slice(),
                    m,
                )?;
                (
                    identity,
                    Some((record.canonical_bytes.as_ref(), *target_member)),
                )
            }
            _ => {
                return Err(c::Error::DifferentUniverse(
                    "singleton candidate invocation target",
                ));
            }
        };
        m.read::<InvocationRegionIdentity>()?;
        let path_bytes = identity
            .call_occurrence_path
            .len()
            .checked_add(call.occurrence.structural_path.len())
            .and_then(|n| n.checked_mul(size_of::<u16>()))
            .ok_or(c::Error::Overflow)?;
        m.charge(c::Resource::SourceBytes, path_bytes)?;
        m.charge(c::Resource::ComparedBytes, path_bytes)?;
        if identity.call_occurrence_path.as_ref() != call.occurrence.structural_path.as_ref()
            || !fixed_eq(
                &identity.caller_definition,
                &call.occurrence.owner_definition,
                m,
            )?
            || !fixed_eq(&identity.dispatch_arm, &Some(*ordinal), m)?
        {
            return Err(c::Error::DifferentUniverse(
                "singleton invocation occurrence",
            ));
        }
        let mut invocation_identity = f::Encoder::new();
        invocation_identity.bytes(canonical_caller.canonical_bytes(), m)?;
        invocation_identity.path(&call.occurrence.structural_path, m)?;
        invocation_identity.tag(1, m)?;
        invocation_identity.raw(&ordinal.to_le_bytes(), m)?;
        let mut wrapper_path = f::Encoder::new();
        wrapper_path.raw(body_path.as_slice(), m)?;
        let (kind, tag) = if let Some((scc_bytes, member)) = recursive {
            if !matches!(&self.coordinate(wrapper, m)?.local,
                Anchor::RecursiveInvocation { expression: actual, access_path: path }
                    if fixed_eq(actual, &arm.body, m)? && bytes_eq(path, body_path.as_slice(), m)?)
            {
                return Err(c::Error::DifferentUniverse(
                    "singleton recursive wrapper association",
                ));
            }
            wrapper_path.tag(0x52, m)?;
            wrapper_path.bytes(invocation_identity.as_slice(), m)?;
            wrapper_path.bytes(scc_bytes, m)?;
            wrapper_path.raw(&member.to_le_bytes(), m)?;
            (p::PropagatedCoordinateKind::RecursiveInvocation, 7)
        } else {
            if !matches!(&self.coordinate(wrapper, m)?.local,
                Anchor::Invocation { expression: actual, access_path: path }
                    if fixed_eq(actual, &arm.body, m)? && bytes_eq(path, body_path.as_slice(), m)?)
            {
                return Err(c::Error::DifferentUniverse("singleton wrapper association"));
            }
            wrapper_path.tag(0x51, m)?;
            wrapper_path.bytes(invocation_identity.as_slice(), m)?;
            (p::PropagatedCoordinateKind::Invocation, 6)
        };
        self.coordinate_payload(wrapper, kind, tag, wrapper_path.as_slice(), m)?;

        let expected = [
            (dispatch, choice.region, false),
            (choice.region, arm_point, false),
            (arm_point, body, false),
            (body, wrapper, false),
        ];
        let protected = [choice.region, arm_point, body, wrapper];
        m.charge(c::Resource::Records, size_of::<[usize; 4]>())?;
        let mut counts = [0usize; 4];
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
                for point in protected {
                    if fixed_eq(&edge.predecessor, &point, m)?
                        || fixed_eq(&edge.successor, &point, m)?
                    {
                        return Err(c::Error::DifferentUniverse(
                            "singleton unrelated predecessor",
                        ));
                    }
                }
            }
        }
        for count in counts {
            m.read::<usize>()?;
            if !fixed_eq(&count, &1usize, m)? {
                return Err(c::Error::DifferentUniverse("singleton predecessor census"));
            }
        }
        let reject = |other: Point, m: &mut c::Meter| -> c::Result<()> {
            for point in protected {
                if fixed_eq(&other, &point, m)? {
                    return Err(c::Error::DifferentUniverse(
                        "singleton unrelated fact update",
                    ));
                }
            }
            Ok(())
        };
        for relation in &self.topology().sequences {
            m.read::<p::SequenceRelation>()?;
            reject(relation.sequence, m)?;
            for &point in relation
                .ordered_slots
                .iter()
                .chain(relation.ordered_children.iter())
            {
                m.read::<Point>()?;
                reject(point, m)?;
            }
        }
        for relation in &self.topology().choices {
            m.read::<p::ChoiceRelation>()?;
            if !fixed_eq(&relation.expression, &dispatch, m)? {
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
        for relation in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            if !fixed_eq(&relation.expression, &body, m)? {
                reject(relation.expression, m)?;
                reject(relation.invocation, m)?;
            }
            match relation.target {
                p::InvocationTargetRelation::Definition(point)
                | p::InvocationTargetRelation::RecursiveMember(point) => reject(point, m)?,
                _ => (),
            }
        }
        for relation in &self.topology().definitions {
            m.read::<p::DefinitionRelation>()?;
            for point in [relation.entry, relation.root, relation.projection] {
                reject(point, m)?;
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

        // Unknown is supported in either field. The callee's independently
        // seeded execution fact is deliberately not an alias premise.
        let phase_fact = self.fact(dispatch, m)?;
        let mut complete = phase_fact.is_some() && self.outcomes(dispatch, m)?.is_empty();
        for point in protected {
            let fact = self.fact(point, m)?;
            let empty = self.outcomes(point, m)?.is_empty();
            complete &= fixed_eq(&fact, &phase_fact, m)? && empty;
        }
        if !complete {
            return Ok(false);
        }
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Coverage>()?;
        let cell = self
            .ledger
            .get(dispatch.index())
            .ok_or(c::Error::Missing("singleton phase coverage"))?;
        if !fixed_eq(&cell.state, &1u8, m)? {
            return Ok(false);
        }
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<f::Record>()?;
        let Some(emission) = cell.emission.and_then(|index| self.emissions.get(index)) else {
            return Ok(false);
        };
        let mut key = f::coordinate(phase_owner, &call.occurrence.structural_path, 4, m)?;
        key.tag(7, m)?;
        let Some(fact) = phase_fact else {
            return Ok(false);
        };
        let mut value = f::Encoder::new();
        value.bool(fact[0], m)?;
        value.bool(fact[1], m)?;
        if !fixed_eq(&emission.channel, &f::Channel::Endpoints, m)?
            || !bytes_eq(&emission.key, key.as_slice(), m)?
            || !bytes_eq(&emission.value, value.as_slice(), m)?
            || !self.covered(dispatch, out, m)?
        {
            return Ok(false);
        }
        #[cfg(test)]
        controls::boundary(
            "alias_record",
            m,
            c::Resource::Records,
            size_of::<Coverage>(),
        )?;
        for point in [choice.region, arm_point, body] {
            self.alias(point, dispatch, out, m)?;
            if !self.covered(point, out, m)? {
                return Ok(false);
            }
        }
        // The existing final exact-expression wrapper loop covers `wrapper`.
        Ok(true)
    }
}

#[cfg(test)]
#[path = "endpoint_singleton_dispatch_v4/controls.rs"]
mod controls;
