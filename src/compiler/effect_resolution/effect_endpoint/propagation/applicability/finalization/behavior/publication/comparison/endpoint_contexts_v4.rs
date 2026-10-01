//! Checked ProductionV1 discharges for schema-created callable and invocation scopes.
//! The retained solver has no independent entry event for either scope.
use super::*;
use crate::compiler::effect_resolution::{
    DefinitionOperationalBody, InvocationRegionIdentity, OperationalSccEquationSet,
    ResolvedInvocationTarget,
};
use crate::pcg::callable_topology::CallableEdge;

impl View<'_> {
    fn context_cell(&self, point: Point, m: &mut c::Meter) -> c::Result<u8> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<Coverage>()?;
        Ok(self
            .ledger
            .get(point.index())
            .ok_or(c::Error::Missing("context coverage"))?
            .state)
    }

    fn context_fact(&self, point: Point, continuation: bool, m: &mut c::Meter) -> c::Result<()> {
        if !fixed_eq(&self.fact(point, m)?, &Some([false, continuation]), m)?
            || !self.outcomes(point, m)?.is_empty()
        {
            return Err(c::Error::DifferentUniverse(
                "constructed context fact or outcome",
            ));
        }
        Ok(())
    }

    fn context_root(
        &self,
        definition: crate::pcg::ids::DefId,
        m: &mut c::Meter,
    ) -> c::Result<Point> {
        let mut found = None;
        for relation in &self.topology().definitions {
            m.read::<p::DefinitionRelation>()?;
            if matches!(&self.coordinate(relation.entry, m)?.local,
                Anchor::Definition(actual) if fixed_eq(actual, &definition, m)?)
            {
                if found.is_some() {
                    return Err(c::Error::Duplicate("context definition"));
                }
                found = Some(relation.root);
            }
        }
        found.ok_or(c::Error::Missing("context definition root"))
    }

    fn context_target_root(&self, target: Point, m: &mut c::Meter) -> c::Result<Point> {
        match &self.coordinate(target, m)?.local {
            Anchor::Definition(definition) => self.context_root(*definition, m),
            Anchor::CallableMember {
                equation_set,
                member,
            } => {
                let mut set = None;
                for (id, candidate) in self.owner.full_snapshot().equation_sets.iter() {
                    m.read::<OperationalSccEquationSet>()?;
                    if fixed_eq(id, equation_set, m)? {
                        if set.is_some() {
                            return Err(c::Error::Duplicate("context equation set"));
                        }
                        set = Some(candidate);
                    }
                }
                let set = set.ok_or(c::Error::Missing("context equation set"))?;
                m.charge(c::Resource::Lookups, 1)?;
                m.read::<crate::compiler::effect_resolution::OperationalMemberEquation>()?;
                let entry = set
                    .members
                    .get(*member as usize)
                    .ok_or(c::Error::Missing("context member"))?;
                if !fixed_eq(&entry.member_ordinal, member, m)? {
                    return Err(c::Error::DifferentUniverse("context member ordinal"));
                }
                let mut root = None;
                for relation in &self.topology().predecessors {
                    m.read::<p::PredecessorRelation>()?;
                    if fixed_eq(&relation.predecessor, &target, m)? {
                        if root.is_some() || relation.requires_continuation {
                            return Err(c::Error::DifferentUniverse("context member root edge"));
                        }
                        root = Some(relation.successor);
                    }
                }
                let root = root.ok_or(c::Error::Missing("context member root edge"))?;
                self.expression_is(root, entry.root, m)?;
                Ok(root)
            }
            _ => Err(c::Error::DifferentUniverse(
                "context invocation target role",
            )),
        }
    }

    // A member is only the source member -> exact body-root transfer and an
    // invocation target. It cannot acquire a separate incoming entry update.
    pub(super) fn member_context(
        &mut self,
        point: Point,
        out: &f::Projection,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let Anchor::CallableMember {
            equation_set,
            member,
        } = &self.coordinate(point, m)?.local
        else {
            return Ok(false);
        };
        if !fixed_eq(&self.context_cell(point, m)?, &0u8, m)? {
            return Ok(true);
        }
        self.profile_premise(m)?;
        let mut set = None;
        for (id, candidate) in self.owner.full_snapshot().equation_sets.iter() {
            m.read::<OperationalSccEquationSet>()?;
            if fixed_eq(id, equation_set, m)? {
                if set.is_some() {
                    return Err(c::Error::Duplicate("member equation set"));
                }
                set = Some(candidate);
            }
        }
        let set = set.ok_or(c::Error::Missing("member equation set"))?;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<crate::compiler::effect_resolution::OperationalMemberEquation>()?;
        let entry = set
            .members
            .get(*member as usize)
            .ok_or(c::Error::Missing("member ordinal"))?;
        if !fixed_eq(&entry.member_ordinal, member, m)? {
            return Err(c::Error::DifferentUniverse("member ordinal"));
        }
        let mut scc = None;
        for (id, record) in self.owner.full_snapshot().scc_records.iter() {
            m.read::<CanonicalOperationalSccRecord>()?;
            if fixed_eq(id, &set.scc, m)? {
                if scc.is_some() {
                    return Err(c::Error::Duplicate("member SCC"));
                }
                scc = Some(record);
            }
        }
        let scc = scc.ok_or(c::Error::Missing("member SCC"))?;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<crate::compiler::effect_scc::CanonicalSccMember>()?;
        let canonical_member = scc
            .members
            .get(*member as usize)
            .ok_or(c::Error::Missing("member canonical ordinal"))?;
        if !fixed_eq(&canonical_member.ordinal, member, m)?
            || !bytes_eq(
                canonical_member.definition.canonical_bytes(),
                entry.definition.canonical_bytes(),
                m,
            )?
        {
            return Err(c::Error::DifferentUniverse("member canonical association"));
        }
        let mut payload = f::Encoder::new();
        payload.bytes(&scc.canonical_bytes, m)?;
        payload.raw(&member.to_le_bytes(), m)?;
        payload.bytes(entry.definition.canonical_bytes(), m)?;
        self.coordinate_payload(
            point,
            p::PropagatedCoordinateKind::CallableMember,
            9,
            payload.as_slice(),
            m,
        )?;
        let mut summary = None;
        for (_, candidate) in self.owner.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            if bytes_eq(
                candidate.identity.canonical_bytes(),
                entry.definition.canonical_bytes(),
                m,
            )? {
                if summary.is_some() {
                    return Err(c::Error::Duplicate("member definition"));
                }
                summary = Some(candidate);
            }
        }
        let summary = summary.ok_or(c::Error::Missing("member definition"))?;
        if !matches!(&summary.body, DefinitionOperationalBody::RecursiveEntry {
            scc, equation_set: actual_set, entry_member,
        } if fixed_eq(scc, &set.scc, m)? && fixed_eq(actual_set, equation_set, m)?
            && fixed_eq(entry_member, member, m)?)
        {
            return Err(c::Error::DifferentUniverse("member definition body"));
        }
        let root = self.context_root(summary.definition, m)?;
        self.expression_is(root, entry.root, m)?;
        let mut root_path = f::Encoder::new();
        root_path.bytes(p::EXPRESSION_ACCESS_DOMAIN, m)?;
        root_path.raw(&ep::IDENTITY_VERSION.to_le_bytes(), m)?;
        root_path.bytes(summary.identity.canonical_bytes(), m)?;
        if !matches!(&self.coordinate(root, m)?.local, Anchor::Expression { access_path, .. }
            if bytes_eq(access_path, root_path.as_slice(), m)?)
        {
            return Err(c::Error::DifferentUniverse("member exact body root"));
        }
        let mut outgoing = 0usize;
        for edge in &self.topology().predecessors {
            m.read::<p::PredecessorRelation>()?;
            if fixed_eq(&edge.successor, &point, m)? {
                return Err(c::Error::DifferentUniverse("member incoming entry"));
            }
            if fixed_eq(&edge.predecessor, &point, m)? {
                outgoing = outgoing.checked_add(1).ok_or(c::Error::Overflow)?;
                if !fixed_eq(&edge.successor, &root, m)? || edge.requires_continuation {
                    return Err(c::Error::DifferentUniverse("member root transfer"));
                }
            }
        }
        if !fixed_eq(&outgoing, &1usize, m)? {
            return Err(c::Error::DifferentUniverse("member root transfer count"));
        }
        self.context_unused(point, true, m)?;
        let root_fact = self
            .fact(root, m)?
            .ok_or(c::Error::DifferentUniverse("member root proof"))?;
        if !fixed_eq(&self.context_cell(root, m)?, &1u8, m)? || !self.covered(root, out, m)? {
            return Ok(false);
        }
        self.context_fact(point, root_fact[1], m)?;
        self.mark(point, 4, m)?;
        Ok(true)
    }

    // Scan every other update family. Invocation target use is allowed for a
    // member, while the detached expression/wrapper is reserved for its one
    // exact invocation relation. No unrelated source can update either role.
    fn context_unused(&self, point: Point, member: bool, m: &mut c::Meter) -> c::Result<()> {
        let reject = |other: Point, m: &mut c::Meter| -> c::Result<()> {
            if fixed_eq(&point, &other, m)? {
                Err(c::Error::DifferentUniverse(
                    "context unexpected topology update",
                ))
            } else {
                Ok(())
            }
        };
        for relation in &self.topology().sequences {
            m.read::<p::SequenceRelation>()?;
            reject(relation.sequence, m)?;
            for &other in relation
                .ordered_slots
                .iter()
                .chain(relation.ordered_children.iter())
            {
                m.read::<Point>()?;
                reject(other, m)?;
            }
        }
        for relation in &self.topology().choices {
            m.read::<p::ChoiceRelation>()?;
            reject(relation.expression, m)?;
            reject(relation.region, m)?;
            for &other in relation
                .ordered_arms
                .iter()
                .chain(relation.ordered_bodies.iter())
            {
                m.read::<Point>()?;
                reject(other, m)?;
            }
        }
        for relation in &self.topology().controls {
            m.read::<p::ControlRelation>()?;
            if let Some(other) = relation.expression {
                reject(other, m)?;
            }
            reject(relation.equation, m)?;
            for &other in &relation.ordered_outcomes {
                m.read::<Point>()?;
                reject(other, m)?;
            }
        }
        for relation in &self.topology().definitions {
            m.read::<p::DefinitionRelation>()?;
            reject(relation.entry, m)?;
            reject(relation.root, m)?;
            reject(relation.projection, m)?;
        }
        for relation in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            if member {
                reject(relation.expression, m)?;
                reject(relation.invocation, m)?;
            } else {
                match relation.target {
                    p::InvocationTargetRelation::Definition(target)
                    | p::InvocationTargetRelation::RecursiveMember(target) => reject(target, m)?,
                    _ => (),
                }
            }
        }
        Ok(())
    }

    fn context_record(
        &self,
        out: &f::Projection,
        expected: &f::Record,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let mut count = 0usize;
        for actual in &out.records {
            m.read::<f::Record>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(&actual.channel, &expected.channel, m)?
                && bytes_eq(&actual.key, &expected.key, m)?
                && bytes_eq(&actual.value, &expected.value, m)?
            {
                count = count.checked_add(1).ok_or(c::Error::Overflow)?;
            }
        }
        if count > 1 {
            return Err(c::Error::Duplicate("context record"));
        }
        Ok(count == 1)
    }

    fn context_call(
        &self,
        out: &f::Projection,
        caller: &[u8],
        path: &[u16],
        kind: u8,
        callback: &[u16],
        target: &[u8],
        candidate: bool,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let mut one = f::Projection::new();
        self.owner
            .emit_call(&mut one, caller, path, kind, callback, target, candidate, m)?;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<f::Record>()?;
        self.context_record(
            out,
            one.records
                .first()
                .ok_or(c::Error::Missing("context call"))?,
            m,
        )
    }

    fn context_phase(
        &self,
        out: &f::Projection,
        caller: &[u8],
        path: &[u16],
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let mut key = f::coordinate(caller, path, 4, m)?;
        key.tag(7, m)?;
        let mut count = 0usize;
        for record in &out.records {
            m.read::<f::Record>()?;
            m.charge(c::Resource::Lookups, 1)?;
            if fixed_eq(&record.channel, &f::Channel::Endpoints, m)?
                && bytes_eq(&record.key, key.as_slice(), m)?
            {
                count = count.checked_add(1).ok_or(c::Error::Overflow)?;
            }
        }
        if count > 1 {
            return Err(c::Error::Duplicate("context invocation phase"));
        }
        Ok(count == 1)
    }

    fn context_invocation_identity(
        &self,
        identity: &InvocationRegionIdentity,
        owner: &[u8],
        m: &mut c::Meter,
    ) -> c::Result<f::Encoder> {
        let mut bytes = f::Encoder::new();
        bytes.bytes(owner, m)?;
        bytes.path(&identity.call_occurrence_path, m)?;
        match identity.dispatch_arm {
            None => bytes.tag(0, m)?,
            Some(arm) => {
                bytes.tag(1, m)?;
                bytes.raw(&arm.to_le_bytes(), m)?;
            }
        }
        Ok(bytes)
    }

    fn context_structural_call(
        &self,
        identity: &InvocationRegionIdentity,
        target_definition: crate::pcg::ids::DefId,
        m: &mut c::Meter,
    ) -> c::Result<Option<u8>> {
        let mut matches = 0usize;
        let mut source_kind = None;
        for (definition, root) in self.owner.full_snapshot().structural_definitions.iter() {
            m.read::<(crate::pcg::ids::DefId, OperationalOccurrenceExpr)>()?;
            if !fixed_eq(definition, &identity.caller_definition, m)? {
                continue;
            }
            let mut pending = Vec::new();
            f::push(&mut pending, root, m)?;
            while let Some(source) = pending.pop() {
                m.charge(
                    c::Resource::Records,
                    size_of::<&OperationalOccurrenceExpr>(),
                )?;
                m.read::<OperationalOccurrenceExpr>()?;
                match &source.structure {
                    OperationalStructureExpr::Leaf | OperationalStructureExpr::Traversal(_) => (),
                    OperationalStructureExpr::Seq(children) => {
                        for child in children.iter() {
                            f::push(&mut pending, child, m)?;
                        }
                    }
                    OperationalStructureExpr::Choice { arms, .. } => {
                        for arm in arms.iter() {
                            m.read::<OperationalArm>()?;
                            f::push(&mut pending, arm.body.as_ref(), m)?;
                        }
                    }
                    OperationalStructureExpr::ConditionThenChoice {
                        condition, arms, ..
                    } => {
                        f::push(&mut pending, condition.as_ref(), m)?;
                        for arm in arms.iter() {
                            m.read::<OperationalArm>()?;
                            f::push(&mut pending, arm.body.as_ref(), m)?;
                        }
                    }
                    OperationalStructureExpr::Iterate { step, .. } => {
                        f::push(&mut pending, step.as_ref(), m)?;
                    }
                    OperationalStructureExpr::EvaluateThenCall { evaluated, call } => {
                        for child in evaluated.iter() {
                            f::push(&mut pending, child, m)?;
                        }
                        m.read::<crate::compiler::effect_structure::SymbolicCallRef>()?;
                        if !fixed_eq(
                            &call.occurrence.owner_definition,
                            &identity.caller_definition,
                            m,
                        )? {
                            continue;
                        }
                        let path_bytes = call
                            .occurrence
                            .structural_path
                            .len()
                            .checked_add(identity.call_occurrence_path.len())
                            .and_then(|n| n.checked_mul(size_of::<u16>()))
                            .ok_or(c::Error::Overflow)?;
                        m.charge(c::Resource::SourceBytes, path_bytes)?;
                        m.charge(c::Resource::ComparedBytes, path_bytes)?;
                        if call.occurrence.structural_path.as_ref()
                            != identity.call_occurrence_path.as_ref()
                        {
                            continue;
                        }
                        matches = matches.checked_add(1).ok_or(c::Error::Overflow)?;
                        // Source call form and resolved target role are independent:
                        // a Direct edge within an SCC resolves to a recursive member.
                        let (kind, associated) = match &call.edge {
                            CallableEdge::Direct(target) => (
                                1,
                                fixed_eq(&identity.dispatch_arm, &None, m)?
                                    && fixed_eq(target, &target_definition, m)?,
                            ),
                            CallableEdge::RecursiveCurrent(target) => (
                                2,
                                fixed_eq(&identity.dispatch_arm, &None, m)?
                                    && fixed_eq(target, &target_definition, m)?,
                            ),
                            CallableEdge::Indirect {
                                closed_candidates: Some(candidates),
                                ..
                            } => {
                                let Some(arm) = identity.dispatch_arm else {
                                    return Err(c::Error::DifferentUniverse(
                                        "structural call dispatch association",
                                    ));
                                };
                                m.charge(c::Resource::Lookups, 1)?;
                                m.read::<crate::pcg::ids::DefId>()?;
                                (
                                    3,
                                    matches!(candidates.get(arm as usize), Some(candidate)
                                    if fixed_eq(candidate, &target_definition, m)?),
                                )
                            }
                            CallableEdge::Indirect {
                                closed_candidates: None,
                                ..
                            } => (3, false),
                        };
                        source_kind = Some(kind);
                        if !associated {
                            return Err(c::Error::DifferentUniverse(
                                "structural call dispatch association",
                            ));
                        }
                    }
                }
            }
        }
        if matches > 1 {
            return Err(c::Error::Duplicate("structural call occurrence"));
        }
        Ok(source_kind)
    }

    pub(super) fn detached_invocation_context(
        &mut self,
        point: Point,
        out: &f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let Anchor::Expression {
            expression,
            access_path,
        } = &self.coordinate(point, m)?.local
        else {
            return Ok(false);
        };
        let (identity, resolved_target, recursive) = match self.node(point, m)? {
            ResolvedOperationalExprNode::Invocation { invocation, target } => {
                (invocation, Some(target), None)
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc,
                target_member,
                invocation,
            } => (invocation, None, Some((*scc, *target_member))),
            _ => return Ok(false),
        };
        let mut caller = None;
        for (_, summary) in self.owner.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            if fixed_eq(&summary.definition, &identity.caller_definition, m)? {
                if caller.is_some() {
                    return Err(c::Error::Duplicate("context caller"));
                }
                caller = Some(summary);
            }
        }
        let caller = caller.ok_or(c::Error::Missing("context caller"))?;
        let invocation_bytes =
            self.context_invocation_identity(identity, caller.identity.canonical_bytes(), m)?;
        let mut path = f::Encoder::new();
        path.bytes(p::EXPRESSION_ACCESS_DOMAIN, m)?;
        path.raw(&ep::IDENTITY_VERSION.to_le_bytes(), m)?;
        path.tag(2, m)?;
        path.raw(invocation_bytes.as_slice(), m)?;
        if !bytes_eq(access_path, path.as_slice(), m)? {
            return Ok(false);
        }
        if !fixed_eq(&self.context_cell(point, m)?, &0u8, m)? {
            return Ok(true);
        }
        self.profile_premise(m)?;
        self.coordinate_payload(
            point,
            p::PropagatedCoordinateKind::ExpressionOccurrence,
            2,
            path.as_slice(),
            m,
        )?;
        let mut relation = None;
        for candidate in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            if fixed_eq(&candidate.expression, &point, m)? {
                if relation.is_some() {
                    return Err(c::Error::Duplicate("detached invocation relation"));
                }
                relation = Some(candidate);
            }
        }
        let relation = relation.ok_or(c::Error::Missing("detached invocation relation"))?;
        let wrapper = relation.invocation;
        let mut wrapper_relations = 0usize;
        for candidate in &self.topology().invocations {
            m.read::<p::InvocationRelation>()?;
            if fixed_eq(&candidate.invocation, &wrapper, m)? {
                wrapper_relations = wrapper_relations.checked_add(1).ok_or(c::Error::Overflow)?;
                if !fixed_eq(&candidate.expression, &point, m)? {
                    return Err(c::Error::DifferentUniverse("detached wrapper relation"));
                }
            }
            if fixed_eq(&candidate.invocation, &point, m)?
                || fixed_eq(&candidate.expression, &wrapper, m)?
            {
                return Err(c::Error::DifferentUniverse("detached inverted relation"));
            }
        }
        if !fixed_eq(&wrapper_relations, &1usize, m)? {
            return Err(c::Error::DifferentUniverse(
                "detached wrapper relation count",
            ));
        }
        let mut wrapper_payload = f::Encoder::new();
        wrapper_payload.raw(path.as_slice(), m)?;
        let expected_target = if let Some((scc_id, target_member)) = recursive {
            wrapper_payload.tag(0x52, m)?;
            wrapper_payload.bytes(invocation_bytes.as_slice(), m)?;
            let mut scc = None;
            for (id, record) in self.owner.full_snapshot().scc_records.iter() {
                m.read::<CanonicalOperationalSccRecord>()?;
                if fixed_eq(id, &scc_id, m)? {
                    if scc.is_some() {
                        return Err(c::Error::Duplicate("detached target SCC"));
                    }
                    scc = Some(record);
                }
            }
            let scc = scc.ok_or(c::Error::Missing("detached target SCC"))?;
            wrapper_payload.bytes(&scc.canonical_bytes, m)?;
            wrapper_payload.raw(&target_member.to_le_bytes(), m)?;
            let p::InvocationTargetRelation::RecursiveMember(target) = &relation.target else {
                return Err(c::Error::DifferentUniverse("detached recursive target"));
            };
            let Anchor::CallableMember {
                equation_set,
                member,
            } = &self.coordinate(*target, m)?.local
            else {
                return Err(c::Error::DifferentUniverse(
                    "detached recursive member role",
                ));
            };
            if !fixed_eq(member, &target_member, m)? {
                return Err(c::Error::DifferentUniverse("detached recursive member"));
            }
            let mut exact_set = None;
            for (id, set) in self.owner.full_snapshot().equation_sets.iter() {
                m.read::<OperationalSccEquationSet>()?;
                if fixed_eq(id, equation_set, m)? {
                    if exact_set.is_some() {
                        return Err(c::Error::Duplicate("detached recursive equation set"));
                    }
                    exact_set = Some(set);
                }
            }
            let exact_set =
                exact_set.ok_or(c::Error::Missing("detached recursive equation set"))?;
            if !fixed_eq(&exact_set.scc, &scc_id, m)? {
                return Err(c::Error::DifferentUniverse("detached recursive target SCC"));
            }
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<crate::compiler::effect_resolution::OperationalMemberEquation>()?;
            let exact_member = exact_set
                .members
                .get(target_member as usize)
                .ok_or(c::Error::Missing("detached recursive target member"))?;
            if !fixed_eq(&exact_member.member_ordinal, &target_member, m)? {
                return Err(c::Error::DifferentUniverse(
                    "detached recursive target ordinal",
                ));
            }
            m.charge(c::Resource::Lookups, 1)?;
            m.read::<crate::compiler::effect_scc::CanonicalSccMember>()?;
            let canonical_member = scc
                .members
                .get(target_member as usize)
                .ok_or(c::Error::Missing("detached canonical target member"))?;
            if !fixed_eq(&canonical_member.ordinal, &target_member, m)?
                || !bytes_eq(
                    canonical_member.definition.canonical_bytes(),
                    exact_member.definition.canonical_bytes(),
                    m,
                )?
            {
                return Err(c::Error::DifferentUniverse(
                    "detached canonical target member",
                ));
            }
            self.coordinate_payload(
                wrapper,
                p::PropagatedCoordinateKind::RecursiveInvocation,
                7,
                wrapper_payload.as_slice(),
                m,
            )?;
            *target
        } else {
            wrapper_payload.tag(0x51, m)?;
            wrapper_payload.bytes(invocation_bytes.as_slice(), m)?;
            self.coordinate_payload(
                wrapper,
                p::PropagatedCoordinateKind::Invocation,
                6,
                wrapper_payload.as_slice(),
                m,
            )?;
            let Some(ResolvedInvocationTarget::Definition(summary_id)) = resolved_target else {
                return Ok(false); // open target has no covered concrete continuation
            };
            let mut summary = None;
            for (id, candidate) in self.owner.full_snapshot().definition_summaries.iter() {
                m.read::<DefinitionOperationalSummary>()?;
                if fixed_eq(id, summary_id, m)? {
                    if summary.is_some() {
                        return Err(c::Error::Duplicate("detached target summary"));
                    }
                    summary = Some(candidate);
                }
            }
            let summary = summary.ok_or(c::Error::Missing("detached target summary"))?;
            let p::InvocationTargetRelation::Definition(target) = &relation.target else {
                return Err(c::Error::DifferentUniverse("detached definition target"));
            };
            if !matches!(&self.coordinate(*target, m)?.local,
                Anchor::Definition(definition) if fixed_eq(definition, &summary.definition, m)?)
            {
                return Err(c::Error::DifferentUniverse("detached definition identity"));
            }
            *target
        };
        if !matches!(&self.coordinate(wrapper, m)?.local,
            Anchor::Invocation { expression: actual, access_path: actual_path }
            | Anchor::RecursiveInvocation { expression: actual, access_path: actual_path }
                if fixed_eq(actual, expression, m)? && bytes_eq(actual_path, path.as_slice(), m)?)
        {
            return Err(c::Error::DifferentUniverse("detached wrapper association"));
        }
        let mut edges = 0usize;
        let mut wrapper_inputs = 0usize;
        for edge in &self.topology().predecessors {
            m.read::<p::PredecessorRelation>()?;
            if fixed_eq(&edge.successor, &point, m)? || fixed_eq(&edge.predecessor, &wrapper, m)? {
                return Err(c::Error::DifferentUniverse(
                    "detached incoming or wrapper edge",
                ));
            }
            if fixed_eq(&edge.successor, &wrapper, m)? {
                wrapper_inputs = wrapper_inputs.checked_add(1).ok_or(c::Error::Overflow)?;
                if !fixed_eq(&edge.predecessor, &point, m)? || edge.requires_continuation {
                    return Err(c::Error::DifferentUniverse(
                        "detached unrelated wrapper input",
                    ));
                }
            }
            if fixed_eq(&edge.predecessor, &point, m)? {
                edges = edges.checked_add(1).ok_or(c::Error::Overflow)?;
                if !fixed_eq(&edge.successor, &wrapper, m)? || edge.requires_continuation {
                    return Err(c::Error::DifferentUniverse("detached wrapper edge"));
                }
            }
        }
        if !fixed_eq(&edges, &1usize, m)? || !fixed_eq(&wrapper_inputs, &1usize, m)? {
            return Err(c::Error::DifferentUniverse("detached wrapper edge count"));
        }
        self.context_unused(point, false, m)?;
        self.context_unused(wrapper, false, m)?;
        let target_root = self.context_target_root(expected_target, m)?;
        if !self.covered(target_root, out, m)? {
            return Ok(false);
        }
        let target_fact = self
            .fact(expected_target, m)?
            .ok_or(c::Error::DifferentUniverse("detached target proof"))?;
        let body_fact = self
            .fact(target_root, m)?
            .ok_or(c::Error::DifferentUniverse("detached body proof"))?;
        if !fixed_eq(&target_fact[1], &body_fact[1], m)? {
            return Err(c::Error::DifferentUniverse(
                "detached target body continuation",
            ));
        }
        self.context_fact(point, target_fact[1], m)?;
        self.context_fact(wrapper, target_fact[1], m)?;
        let stable_caller = self
            .owner
            .mapped_definition(identity.caller_definition, map, m)?;
        let target_definition = match &self.coordinate(expected_target, m)?.local {
            Anchor::Definition(definition) => *definition,
            Anchor::CallableMember { .. } => {
                let mut found = None;
                for (_, summary) in self.owner.full_snapshot().definition_summaries.iter() {
                    m.read::<DefinitionOperationalSummary>()?;
                    if fixed_eq(&self.context_root(summary.definition, m)?, &target_root, m)? {
                        if found.is_some() {
                            return Err(c::Error::Duplicate("detached member owner"));
                        }
                        found = Some(summary.definition);
                    }
                }
                found.ok_or(c::Error::Missing("detached member owner"))?
            }
            _ => unreachable!(),
        };
        let stable_target = self.owner.mapped_definition(target_definition, map, m)?;
        let mut callback = 0usize;
        let mut callback_context = 0usize;
        for manifest in self.owner.full_snapshot().control_dependencies.iter() {
            m.read::<CurrentControlManifest>()?;
            let CurrentControlManifest::Traversal(traversal) = manifest else {
                continue;
            };
            if !fixed_eq(
                &traversal.context.occurrence.owner_definition,
                &identity.caller_definition,
                m,
            )? {
                continue;
            }
            let path_bytes = traversal
                .context
                .occurrence
                .structural_path
                .len()
                .checked_add(identity.call_occurrence_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::SourceBytes, path_bytes)?;
            m.charge(c::Resource::ComparedBytes, path_bytes)?;
            if traversal.context.occurrence.structural_path.as_ref()
                != identity.call_occurrence_path.as_ref()
            {
                continue;
            }
            let CurrentTraversalDisposition::Closed(arms) = &traversal.disposition else {
                continue;
            };
            let Some(arm_ordinal) = identity.dispatch_arm else {
                continue;
            };
            callback_context = callback_context.checked_add(1).ok_or(c::Error::Overflow)?;
            m.charge(c::Resource::Lookups, 1)?;
            let Some(arm) = arms.get(arm_ordinal as usize) else {
                continue;
            };
            m.read::<crate::compiler::effect_preparation::effect_control::ResolvedTraversalCandidateArm>()?;
            if !fixed_eq(&arm.ordinal, &arm_ordinal, m)?
                || !fixed_eq(&arm.candidate_definition, &target_definition, m)?
                || !bytes_eq(
                    map.owner(arm.canonical_definition.canonical_bytes(), m)?,
                    stable_target,
                    m,
                )?
            {
                return Err(c::Error::DifferentUniverse("callback target association"));
            }
            let target_shape = match (recursive, &arm.target) {
                (Some((scc, member)),
                    crate::compiler::effect_preparation::effect_control::ResolvedTraversalSymbolicTarget::RecursiveMember {
                        target_scc, target_member, ..
                    }) => fixed_eq(&scc, target_scc, m)? && fixed_eq(&member, target_member, m)?,
                (None,
                    crate::compiler::effect_preparation::effect_control::ResolvedTraversalSymbolicTarget::ExternalDefinition {
                        target, ..
                    }) => bytes_eq(map.owner(target.canonical_bytes(), m)?, stable_target, m)?,
                _ => false,
            };
            if !target_shape {
                return Err(c::Error::DifferentUniverse("callback target shape"));
            }
            let kind = match traversal.context.kind {
                crate::compiler::effect_preparation::effect_control::ResolvedControlKind::OptionMap => 4,
                crate::compiler::effect_preparation::effect_control::ResolvedControlKind::VectorMap => 5,
                _ => return Err(c::Error::DifferentUniverse("callback kind")),
            };
            if self.context_call(
                out,
                stable_caller,
                &identity.call_occurrence_path,
                kind,
                &traversal.context.callback_component_path,
                stable_target,
                true,
                m,
            )? {
                callback = callback.checked_add(1).ok_or(c::Error::Overflow)?;
            }
        }
        if callback_context > 1 || callback > 1 {
            return Err(c::Error::Duplicate("detached callback association"));
        }
        if callback_context == 1 && callback != 1 {
            return Ok(false);
        }
        let structural = if callback_context == 0 {
            let Some(kind) = self.context_structural_call(identity, target_definition, m)? else {
                return Ok(false);
            };
            self.context_call(
                out,
                stable_caller,
                &identity.call_occurrence_path,
                kind,
                &[],
                stable_target,
                identity.dispatch_arm.is_some(),
                m,
            )? && self.context_phase(out, stable_caller, &identity.call_occurrence_path, m)?
        } else {
            false
        };
        if callback_context == 0 && !structural {
            return Ok(false);
        }
        if !self.covered(expected_target, out, m)? {
            return Ok(false);
        }
        self.mark(point, 4, m)?;
        self.mark(wrapper, 4, m)?;
        Ok(true)
    }
}
