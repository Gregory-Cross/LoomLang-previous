//! Exact retained resolved expression trees for the I3-D migration view.
//! Install as comparison/full_v4/equations_v4.rs.
use super::*;
use crate::compiler::effect_audit::{LocalOperationalFacts, OperationalComposition};
use crate::compiler::effect_resolution::{
    DefinitionOperationalBody, ResolvedOperationalArm, ResolvedOperationalArmIdentity,
    ResolvedOperationalExprId, ResolvedOperationalRegionIdentity,
};
use crate::compiler::effect_structure::{
    OperationalArmIdentity, OperationalOccurrenceExpr, OperationalStructureExpr,
    StructuralRegionKind,
};
use crate::pcg::callable_topology::CallableEdge;
use std::mem::size_of;

enum Work<'a> {
    Expr(ResolvedOperationalExprId),
    Arm(&'a ResolvedOperationalArm),
}

fn composition_tag(value: OperationalComposition) -> u8 {
    match value {
        OperationalComposition::Leaf => 1,
        OperationalComposition::InnerThenOuter => 2,
        OperationalComposition::LeftThenRight => 3,
        OperationalComposition::SelectedBranch => 4,
        OperationalComposition::ConditionThenSelectedBranch => 5,
        OperationalComposition::TransparentChild => 6,
        OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall => 7,
        OperationalComposition::EvaluateArgumentsThenDirectCall => 8,
        OperationalComposition::CallableConstruction => 9,
        OperationalComposition::RecursiveCallableConstruction => 10,
        OperationalComposition::TailCall => 11,
        OperationalComposition::RepeatStep => 12,
        OperationalComposition::OptionTraversal => 13,
        OperationalComposition::VectorTraversal => 14,
        OperationalComposition::OwnershipBookkeeping => 15,
    }
}
fn arm_tag(value: OperationalArmIdentity) -> u8 {
    match value {
        OperationalArmIdentity::CaseLeft => 1,
        OperationalArmIdentity::CaseRight => 2,
        OperationalArmIdentity::DecisionTrue => 3,
        OperationalArmIdentity::DecisionFalse => 4,
        OperationalArmIdentity::OptionNone => 5,
        OperationalArmIdentity::OptionSome => 6,
    }
}
fn region_tag(value: StructuralRegionKind) -> u8 {
    match value {
        StructuralRegionKind::Case => 1,
        StructuralRegionKind::Decision => 2,
        StructuralRegionKind::OptionTraversal => 3,
        StructuralRegionKind::VectorTraversal => 4,
    }
}

impl EffectAuditedMonoCatProgram {
    pub(super) fn emit_source_calls(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        // The resolved arena also contains detached callback invocations.
        // The structural source supplies exactly the owning call occurrences;
        // traversal callback candidates come from the retained manifest below.
        m.read::<usize>()?;
        for (definition, root) in self.full_snapshot().structural_definitions.iter() {
            m.read::<(crate::pcg::ids::DefId, OperationalOccurrenceExpr)>()?;
            let owner = self.mapped_definition(*definition, map, m)?;
            let mut pending = Vec::new();
            f::push(&mut pending, root, m)?;
            while !pending.is_empty() {
                m.charge(
                    c::Resource::Records,
                    size_of::<&OperationalOccurrenceExpr>(),
                )?;
                let current = pending
                    .pop()
                    .ok_or(c::Error::Missing("V4 structural work item"))?;
                m.read::<OperationalOccurrenceExpr>()?;
                let actual = self.mapped_definition(current.occurrence.owner_definition, map, m)?;
                if !m.bytes_equal(actual, owner)? {
                    return Err(c::Error::DifferentUniverse("V4 structural call owner"));
                }
                match &current.structure {
                    OperationalStructureExpr::Leaf => {}
                    OperationalStructureExpr::Seq(children) => {
                        m.read::<usize>()?;
                        for child in children.iter().rev() {
                            f::push(&mut pending, child, m)?;
                        }
                    }
                    OperationalStructureExpr::Choice { arms, .. } => {
                        m.read::<usize>()?;
                        for arm in arms.iter().rev() {
                            m.read::<crate::compiler::effect_structure::OperationalArm>()?;
                            f::push(&mut pending, arm.body.as_ref(), m)?;
                        }
                    }
                    OperationalStructureExpr::ConditionThenChoice {
                        condition, arms, ..
                    } => {
                        m.read::<usize>()?;
                        for arm in arms.iter().rev() {
                            m.read::<crate::compiler::effect_structure::OperationalArm>()?;
                            f::push(&mut pending, arm.body.as_ref(), m)?;
                        }
                        f::push(&mut pending, condition.as_ref(), m)?;
                    }
                    OperationalStructureExpr::EvaluateThenCall { evaluated, call } => {
                        m.read::<CallableEdge>()?;
                        match &call.edge {
                            CallableEdge::Direct(target) => {
                                self.emit_call(
                                    out,
                                    owner,
                                    &call.occurrence.structural_path,
                                    1,
                                    &[],
                                    self.mapped_definition(*target, map, m)?,
                                    false,
                                    m,
                                )?;
                            }
                            CallableEdge::RecursiveCurrent(target) => {
                                self.emit_call(
                                    out,
                                    owner,
                                    &call.occurrence.structural_path,
                                    2,
                                    &[],
                                    self.mapped_definition(*target, map, m)?,
                                    false,
                                    m,
                                )?;
                            }
                            CallableEdge::Indirect {
                                closed_candidates: Some(candidates),
                                ..
                            } => {
                                m.read::<usize>()?;
                                if candidates.is_empty() {
                                    return Err(c::Error::Missing("V4 closed candidate set"));
                                }
                                for &target in candidates.iter() {
                                    m.read::<crate::pcg::ids::DefId>()?;
                                    self.emit_call(
                                        out,
                                        owner,
                                        &call.occurrence.structural_path,
                                        3,
                                        &[],
                                        self.mapped_definition(target, map, m)?,
                                        true,
                                        m,
                                    )?;
                                }
                            }
                            CallableEdge::Indirect {
                                closed_candidates: None,
                                ..
                            } => {
                                out.gap(
                                    f::Channel::Calls,
                                    "V4 open structural invocation",
                                    f::coordinate(owner, &call.occurrence.structural_path, 4, m)?,
                                    m,
                                )?;
                            }
                        }
                        m.read::<usize>()?;
                        for child in evaluated.iter().rev() {
                            f::push(&mut pending, child, m)?;
                        }
                    }
                    OperationalStructureExpr::Traversal(_) => {}
                    OperationalStructureExpr::Iterate { step, .. } => {
                        f::push(&mut pending, step.as_ref(), m)?;
                    }
                }
            }
        }
        m.read::<usize>()?;
        for manifest in self.full_snapshot().control_dependencies.iter() {
            m.read::<CurrentControlManifest>()?;
            let CurrentControlManifest::Traversal(traversal) = manifest else {
                continue;
            };
            let context = &traversal.context;
            let caller = self.mapped_definition(context.occurrence.owner_definition, map, m)?;
            let kind = match context.kind {
                ResolvedControlKind::OptionMap => 4,
                ResolvedControlKind::VectorMap => 5,
                ResolvedControlKind::Iterate => {
                    return Err(c::Error::Missing("iterate callback kind"));
                }
            };
            match &traversal.disposition {
                CurrentTraversalDisposition::Closed(arms) => {
                    m.read::<usize>()?;
                    for arm in arms.iter() {
                        m.read::<crate::compiler::effect_preparation::effect_control::ResolvedTraversalCandidateArm>()?;
                        let target = map.owner(arm.canonical_definition.canonical_bytes(), m)?;
                        self.emit_call(
                            out,
                            caller,
                            &context.occurrence.structural_path,
                            kind,
                            &context.callback_component_path,
                            target,
                            true,
                            m,
                        )?;
                    }
                }
                CurrentTraversalDisposition::OpenExplicit { .. }
                | CurrentTraversalDisposition::MaximalUnknown => {
                    out.gap(
                        f::Channel::Calls,
                        "V4 open traversal callback",
                        f::coordinate(caller, &context.occurrence.structural_path, 4, m)?,
                        m,
                    )?;
                }
            }
        }
        Ok(())
    }
    fn equation_node(
        &self,
        id: ResolvedOperationalExprId,
        m: &mut c::Meter,
    ) -> c::Result<&ResolvedOperationalExprNode> {
        let mut found = None;
        for (candidate, node) in self.full_snapshot().resolved_expressions.iter() {
            m.read::<ResolvedOperationalExprNode>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<ResolvedOperationalExprId>(),
            )?;
            if *candidate == id {
                if found.is_some() {
                    return Err(c::Error::Duplicate("V4 resolved expression id"));
                }
                found = Some(node);
            }
        }
        found.ok_or(c::Error::Missing("V4 resolved expression"))
    }

    fn equation_root(
        &self,
        definition: &DefinitionOperationalSummary,
        m: &mut c::Meter,
    ) -> c::Result<ResolvedOperationalExprId> {
        m.read::<DefinitionOperationalBody>()?;
        match &definition.body {
            DefinitionOperationalBody::Acyclic { root } => Ok(*root),
            DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => {
                let mut found = None;
                for (id, set) in self.full_snapshot().equation_sets.iter() {
                    m.read::<crate::compiler::effect_resolution::OperationalSccEquationSet>()?;
                    m.charge(c::Resource::Lookups, 1)?;
                    m.charge(
                        c::Resource::ComparedBytes,
                        2 * size_of::<
                            crate::compiler::effect_resolution::OperationalSccEquationSetId,
                        >(),
                    )?;
                    if id != equation_set {
                        continue;
                    }
                    for member in set.members.iter() {
                        m.read::<crate::compiler::effect_resolution::OperationalMemberEquation>()?;
                        m.charge(c::Resource::ComparedBytes, 2 * size_of::<u32>())?;
                        if member.member_ordinal == *entry_member {
                            if !m.bytes_equal(
                                member.definition.canonical_bytes(),
                                definition.identity.canonical_bytes(),
                            )? {
                                return Err(c::Error::DifferentUniverse(
                                    "V4 recursive entry member",
                                ));
                            }
                            if found.is_some() {
                                return Err(c::Error::Duplicate("V4 recursive entry"));
                            }
                            found = Some(member.root);
                        }
                    }
                }
                found.ok_or(c::Error::Missing("V4 recursive entry root"))
            }
        }
    }

    pub(super) fn recursive_target<'a>(
        &self,
        scc: crate::compiler::effect_scc::OperationalSccId,
        member_ordinal: u32,
        map: &f::Correspondence<'a>,
        m: &mut c::Meter,
    ) -> c::Result<&'a [u8]> {
        let mut found = None;
        for (id, record) in self.full_snapshot().scc_records.iter() {
            m.read::<CanonicalOperationalSccRecord>()?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::ComparedBytes,
                2 * size_of::<crate::compiler::effect_scc::OperationalSccId>(),
            )?;
            if *id != scc {
                continue;
            }
            for member in record.members.iter() {
                m.read::<crate::compiler::effect_scc::CanonicalSccMember>()?;
                m.charge(c::Resource::ComparedBytes, 2 * size_of::<u32>())?;
                if member.ordinal == member_ordinal {
                    if found.is_some() {
                        return Err(c::Error::Duplicate("V4 recursive target member"));
                    }
                    found = Some(member.definition.canonical_bytes());
                }
            }
        }
        map.owner(
            found.ok_or(c::Error::Missing("V4 recursive target member"))?,
            m,
        )
    }

    fn equation_target<'a>(
        &self,
        id: ResolvedOperationalExprId,
        map: &f::Correspondence<'a>,
        m: &mut c::Meter,
    ) -> c::Result<Option<&'a [u8]>> {
        match self.equation_node(id, m)? {
            ResolvedOperationalExprNode::Invocation {
                target: ResolvedInvocationTarget::Definition(summary),
                ..
            } => {
                let mut found = None;
                for (id, definition) in self.full_snapshot().definition_summaries.iter() {
                    m.read::<DefinitionOperationalSummary>()?;
                    m.charge(c::Resource::Lookups, 1)?;
                    m.charge(
                        c::Resource::ComparedBytes,
                        2 * size_of::<
                            crate::compiler::effect_resolution::DefinitionOperationalSummaryId,
                        >(),
                    )?;
                    if id == summary {
                        if found.is_some() {
                            return Err(c::Error::Duplicate("V4 equation target summary"));
                        }
                        found = Some(definition.identity.canonical_bytes());
                    }
                }
                Ok(Some(map.owner(
                    found.ok_or(c::Error::Missing("V4 equation target summary"))?,
                    m,
                )?))
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc, target_member, ..
            } => Ok(Some(self.recursive_target(*scc, *target_member, map, m)?)),
            ResolvedOperationalExprNode::Invocation { .. } => Ok(None),
            _ => Err(c::Error::Missing("V4 candidate arm body is not invocation")),
        }
    }

    fn encode_local(
        &self,
        facts: &LocalOperationalFacts,
        map: &f::Correspondence<'_>,
        out: &mut f::Encoder,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<LocalOperationalFacts>()?;
        out.tag(0, m)?;
        out.tag(composition_tag(facts.composition), m)?;
        f::effects(&facts.intrinsic.effects, out, m, |s, e, meter| {
            self.encode_scc_ref(s, map, e, meter)
        })?;
        f::failures(
            &facts.intrinsic.failure.ordered_failures,
            out,
            m,
            |s, e, meter| self.encode_scc_ref(s, map, e, meter),
        )?;
        f::resources(&facts.intrinsic.resources, out, m, |s, e, meter| {
            self.encode_scc_ref(s, map, e, meter)
        })?;
        f::totality(facts.intrinsic.failure.totality, out, m)
    }

    pub(super) fn encode_equation(
        &self,
        root: ResolvedOperationalExprId,
        owner: &[u8],
        map: &f::Correspondence<'_>,
        projection: &mut f::Projection,
        out: &mut f::Encoder,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut pending = Vec::new();
        f::push(&mut pending, Work::Expr(root), m)?;
        while !pending.is_empty() {
            m.charge(c::Resource::Records, size_of::<Work<'_>>())?;
            let work = pending
                .pop()
                .ok_or(c::Error::Missing("V4 equation work item"))?;
            match work {
                Work::Expr(id) => match self.equation_node(id, m)? {
                    ResolvedOperationalExprNode::Local { occurrence, facts } => {
                        let mapped = self.mapped_definition(occurrence.owner_definition, map, m)?;
                        if !m.bytes_equal(mapped, owner)? {
                            return Err(c::Error::DifferentUniverse("V4 local equation owner"));
                        }
                        self.encode_local(facts, map, out, m)?;
                    }
                    ResolvedOperationalExprNode::Seq(children) => {
                        m.read::<usize>()?;
                        out.tag(1, m)?;
                        out.count(children.len(), m)?;
                        for &child in children.iter().rev() {
                            m.read::<ResolvedOperationalExprId>()?;
                            f::push(&mut pending, Work::Expr(child), m)?;
                        }
                    }
                    ResolvedOperationalExprNode::Choice { region, arms } => {
                        out.tag(2, m)?;
                        match region {
                            ResolvedOperationalRegionIdentity::Structural(region) => {
                                out.tag(region_tag(region.kind), m)?;
                                out.path(&region.occurrence.structural_path, m)?;
                                m.read::<usize>()?;
                                out.count(arms.len(), m)?;
                                for arm in arms.iter().rev() {
                                    m.read::<ResolvedOperationalArm>()?;
                                    if !matches!(
                                        &arm.identity,
                                        ResolvedOperationalArmIdentity::Structural(_)
                                    ) {
                                        return Err(c::Error::DifferentUniverse(
                                            "V4 structural choice arm",
                                        ));
                                    }
                                    f::push(&mut pending, Work::Arm(arm), m)?;
                                }
                            }
                            ResolvedOperationalRegionIdentity::IndirectDispatch(occurrence) => {
                                out.tag(5, m)?;
                                out.path(&occurrence.structural_path, m)?;
                                m.read::<usize>()?;
                                out.count(arms.len(), m)?;
                                let mut ordered = Vec::new();
                                for arm in arms.iter() {
                                    m.read::<ResolvedOperationalArm>()?;
                                    let ResolvedOperationalArmIdentity::IndirectCandidate {
                                        definition,
                                        ..
                                    } = &arm.identity
                                    else {
                                        return Err(c::Error::DifferentUniverse(
                                            "V4 indirect choice arm",
                                        ));
                                    };
                                    let mapped = map.owner(definition.canonical_bytes(), m)?;
                                    let target = self
                                        .equation_target(arm.body, map, m)?
                                        .ok_or(c::Error::Missing("V4 candidate target"))?;
                                    if !m.bytes_equal(target, mapped)? {
                                        return Err(c::Error::DifferentUniverse(
                                            "V4 candidate arm target",
                                        ));
                                    }
                                    f::push(&mut ordered, (mapped, arm), m)?;
                                }
                                for i in 1..ordered.len() {
                                    let mut j = i;
                                    while j > 0
                                        && f::cmp(ordered[j - 1].0, ordered[j].0, m)?.is_gt()
                                    {
                                        m.charge(
                                            c::Resource::Records,
                                            2 * size_of::<(&[u8], &ResolvedOperationalArm)>(),
                                        )?;
                                        ordered.swap(j - 1, j);
                                        j -= 1;
                                    }
                                }
                                for pair in ordered.windows(2) {
                                    if f::cmp(pair[0].0, pair[1].0, m)?.is_eq() {
                                        return Err(c::Error::Duplicate("V4 candidate owner"));
                                    }
                                }
                                for (_, arm) in ordered.into_iter().rev() {
                                    f::push(&mut pending, Work::Arm(arm), m)?;
                                }
                            }
                        }
                    }
                    ResolvedOperationalExprNode::Invocation { invocation, .. } => {
                        out.tag(3, m)?;
                        out.path(&invocation.call_occurrence_path, m)?;
                        match self.equation_target(id, map, m)? {
                            Some(target) => out.bytes(target, m)?,
                            None => {
                                out.bytes(&[], m)?;
                                projection.gap(
                                    f::Channel::CallableEquations,
                                    "V4 open invocation equation target",
                                    f::coordinate(owner, &invocation.call_occurrence_path, 4, m)?,
                                    m,
                                )?;
                            }
                        }
                    }
                    ResolvedOperationalExprNode::RecursiveMemberInvocation {
                        scc,
                        target_member,
                        invocation,
                    } => {
                        out.tag(4, m)?;
                        out.path(&invocation.call_occurrence_path, m)?;
                        let mut match_record = None;
                        for (id, record) in self.full_snapshot().scc_records.iter() {
                            m.read::<CanonicalOperationalSccRecord>()?;
                            m.charge(c::Resource::Lookups, 1)?;
                            m.charge(
                                c::Resource::ComparedBytes,
                                2 * size_of::<crate::compiler::effect_scc::OperationalSccId>(),
                            )?;
                            if id == scc {
                                if match_record.is_some() {
                                    return Err(c::Error::Duplicate("V4 recursive SCC id"));
                                }
                                match_record = Some(record);
                            }
                        }
                        let members = self.mapped_scc_members(
                            match_record.ok_or(c::Error::Missing("V4 recursive SCC"))?,
                            map,
                            m,
                        )?;
                        out.count(members.len(), m)?;
                        for member in members {
                            out.bytes(member, m)?;
                        }
                        out.bytes(self.recursive_target(*scc, *target_member, map, m)?, m)?;
                    }
                    ResolvedOperationalExprNode::Control {
                        occurrence,
                        equation,
                    } => {
                        out.tag(5, m)?;
                        out.path(&occurrence.structural_path, m)?;
                        let vertex = self.control_vertex(*equation, m)?;
                        let (historical, path, role) = vertex_identity(vertex)?;
                        let stable = map.owner(historical, m)?;
                        let path_bytes = path
                            .len()
                            .checked_add(occurrence.structural_path.len())
                            .and_then(|n| n.checked_mul(size_of::<u16>()))
                            .ok_or(c::Error::Overflow)?;
                        m.charge(c::Resource::ComparedBytes, path_bytes)?;
                        if !m.bytes_equal(stable, owner)?
                            || path != occurrence.structural_path.as_ref()
                        {
                            return Err(c::Error::DifferentUniverse(
                                "V4 control equation coordinate",
                            ));
                        }
                        out.tag(role, m)?;
                    }
                },
                Work::Arm(arm) => {
                    match &arm.identity {
                        ResolvedOperationalArmIdentity::Structural(value) => {
                            out.tag(arm_tag(*value), m)?
                        }
                        ResolvedOperationalArmIdentity::IndirectCandidate {
                            definition, ..
                        } => {
                            out.tag(7, m)?;
                            out.bytes(map.owner(definition.canonical_bytes(), m)?, m)?;
                        }
                    }
                    f::push(&mut pending, Work::Expr(arm.body), m)?;
                }
            }
        }
        Ok(())
    }

    pub(super) fn emit_callable_equations(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<usize>()?;
        for (_, definition) in self.full_snapshot().definition_summaries.iter() {
            m.read::<DefinitionOperationalSummary>()?;
            let owner = map.owner(definition.identity.canonical_bytes(), m)?;
            let root = self.equation_root(definition, m)?;
            let mut value = f::Encoder::new();
            self.encode_equation(root, owner, map, out, &mut value, m)?;
            out.add(
                f::Channel::CallableEquations,
                f::coordinate(owner, &[], 0, m)?,
                value,
                m,
            )?;
        }
        Ok(())
    }
}
