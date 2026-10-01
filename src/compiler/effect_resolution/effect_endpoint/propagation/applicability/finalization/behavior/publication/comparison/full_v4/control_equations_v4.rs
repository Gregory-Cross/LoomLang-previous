//! Borrowed V4 retained control equation values for I3-D full comparison.
//! Install as comparison/full_v4/control_equations_v4.rs.
use super::*;
use crate::compiler::effect_audit::ResourceObservation;
use crate::compiler::effect_preparation::effect_control::ComparisonControlBody;
use crate::compiler::effect_preparation::effect_control::ResolvedTraversalSymbolicTarget;
use crate::pcg::callable_signature::{
    CallableEntrySignature, EffectSignature, OwnershipConvention, SemanticObject,
};
use crate::pcg::ids::{CallableEntrySignatureId, SemanticObjectId};
use std::mem::size_of;

#[derive(Clone, Copy)]
enum ProtocolTask {
    Enter(SemanticObjectId),
    Leave(SemanticObjectId),
}

fn resource(value: ResourceObservation, out: &mut f::Encoder, m: &mut c::Meter) -> c::Result<()> {
    m.read::<ResourceObservation>()?;
    match value {
        ResourceObservation::CallableEnvironmentConstruction { capture_count } => {
            out.tag(1, m)?;
            out.u64(u64::from(capture_count), m)
        }
        ResourceObservation::VectorDestinationAllocationAttempt => out.tag(2, m),
        ResourceObservation::AllocationFailure => out.tag(3, m),
        ResourceObservation::ResultPublication => out.tag(4, m),
        ResourceObservation::InitializedPrefixRollback => out.tag(5, m),
    }
}

fn maybe_resource(
    value: Option<ResourceObservation>,
    out: &mut f::Encoder,
    m: &mut c::Meter,
) -> c::Result<()> {
    m.read::<Option<ResourceObservation>>()?;
    out.bool(value.is_some(), m)?;
    if let Some(value) = value {
        resource(value, out, m)?;
    }
    Ok(())
}

impl EffectAuditedMonoCatProgram {
    fn protocol_contains_callable(
        &self,
        source: &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
        root: SemanticObjectId,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        let mut pending = Vec::new();
        let mut active = Vec::new();
        f::push(&mut pending, ProtocolTask::Enter(root), m)?;
        while !pending.is_empty() {
            m.charge(c::Resource::Records, size_of::<ProtocolTask>())?;
            let task = pending
                .pop()
                .ok_or(c::Error::Missing("V4 protocol type work"))?;
            match task {
                ProtocolTask::Leave(id) => {
                    m.charge(c::Resource::Records, size_of::<SemanticObjectId>())?;
                    m.charge(
                        c::Resource::ComparedBytes,
                        2 * size_of::<SemanticObjectId>(),
                    )?;
                    if active.pop() != Some(id) {
                        return Err(c::Error::DifferentUniverse("V4 protocol type stack"));
                    }
                }
                ProtocolTask::Enter(current) => {
                    m.read::<usize>()?;
                    m.charge(
                        c::Resource::ComparedBytes,
                        active
                            .len()
                            .checked_mul(2 * size_of::<SemanticObjectId>())
                            .ok_or(c::Error::Overflow)?,
                    )?;
                    if active.contains(&current) {
                        return Err(c::Error::DifferentUniverse("V4 cyclic protocol type"));
                    }
                    m.charge(c::Resource::Lookups, 1)?;
                    m.read::<SemanticObject>()?;
                    let object = source
                        .module()
                        .callable_signatures
                        .objects
                        .get(current)
                        .ok_or(c::Error::Missing("V4 protocol type"))?;
                    match object {
                        SemanticObject::Callable(_) => return Ok(true),
                        SemanticObject::Product(children) | SemanticObject::Sum(children) => {
                            m.read::<usize>()?;
                            f::push(&mut active, current, m)?;
                            f::push(&mut pending, ProtocolTask::Leave(current), m)?;
                            for child in children.iter().rev() {
                                m.read::<SemanticObjectId>()?;
                                f::push(&mut pending, ProtocolTask::Enter(*child), m)?;
                            }
                        }
                        SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool => {}
                    }
                }
            }
        }
        Ok(false)
    }

    fn typed_protocol(
        &self,
        source: &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
        local: CallableEntrySignatureId,
        out: &mut f::Encoder,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<CallableEntrySignature>()?;
        let signature = source
            .module()
            .callable_signatures
            .semantic(local)
            .map_err(|_| c::Error::Missing("V4 local protocol signature"))?;
        if self.protocol_contains_callable(source, signature.domain, m)?
            || self.protocol_contains_callable(source, signature.codomain, m)?
        {
            return Ok(false);
        }
        for id in [signature.domain, signature.codomain] {
            let mut tree = f::Encoder::new();
            self.semantic_object(source, id, &mut tree, m)?;
            out.bytes(tree.as_slice(), m)?;
        }
        let ownership = |value: OwnershipConvention| match value {
            OwnershipConvention::Trivial => 1,
            OwnershipConvention::Borrowed => 2,
            OwnershipConvention::Consumed => 3,
            OwnershipConvention::Produced => 4,
        };
        m.read::<OwnershipConvention>()?;
        out.tag(ownership(signature.parameter_ownership), m)?;
        m.read::<OwnershipConvention>()?;
        out.tag(ownership(signature.result_ownership), m)?;
        m.charge(c::Resource::Lookups, 1)?;
        m.read::<EffectSignature>()?;
        match source
            .module()
            .callable_signatures
            .effects
            .get(signature.effects)
            .ok_or(c::Error::Missing("V4 protocol effect"))?
        {
            EffectSignature::Pure => out.tag(1, m)?,
        }
        Ok(true)
    }

    fn check_control_occurrence(
        &self,
        occurrence: &crate::compiler::effect_structure::OperationalOccurrenceKey,
        owner: &[u8],
        path: &[u16],
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        m.read::<crate::compiler::effect_structure::OperationalOccurrenceKey>()?;
        let resolved = self.mapped_definition(occurrence.owner_definition, map, m)?;
        if !m.bytes_equal(resolved, owner)? {
            return Err(c::Error::DifferentUniverse("V4 control equation owner"));
        }
        m.read::<usize>()?;
        m.read::<usize>()?;
        m.charge(
            c::Resource::ComparedBytes,
            occurrence
                .structural_path
                .len()
                .checked_add(path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(c::Error::Overflow)?,
        )?;
        if occurrence.structural_path.as_ref() != path {
            return Err(c::Error::DifferentUniverse("V4 control equation path"));
        }
        Ok(())
    }

    fn control_owner_scc(
        &self,
        owner: &[u8],
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<crate::compiler::effect_scc::OperationalSccId> {
        let mut found = None;
        for (id, record) in self.full_snapshot().scc_records.iter() {
            m.read::<crate::compiler::effect_scc::OperationalSccId>()?;
            m.read::<CanonicalOperationalSccRecord>()?;
            for member in record.members.iter() {
                m.read::<crate::compiler::effect_scc::CanonicalSccMember>()?;
                let stable = map.owner(member.definition.canonical_bytes(), m)?;
                if m.bytes_equal(stable, owner)? {
                    if found.is_some() {
                        return Err(c::Error::Duplicate("V4 control owner SCC"));
                    }
                    found = Some(*id);
                }
            }
        }
        found.ok_or(c::Error::Missing("V4 control owner SCC"))
    }

    fn semantic_object(
        &self,
        source: &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
        object: SemanticObjectId,
        out: &mut f::Encoder,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let mut pending = Vec::new();
        f::push(&mut pending, object, m)?;
        while !pending.is_empty() {
            m.charge(c::Resource::Records, size_of::<SemanticObjectId>())?;
            let current = pending
                .pop()
                .ok_or(c::Error::Missing("V4 semantic object work"))?;
            m.read::<SemanticObject>()?;
            m.charge(c::Resource::Lookups, 1)?;
            let value = source
                .module()
                .callable_signatures
                .objects
                .get(current)
                .ok_or(c::Error::Missing("V4 semantic object"))?;
            match value {
                SemanticObject::Unit => out.tag(1, m)?,
                SemanticObject::I64 => out.tag(2, m)?,
                SemanticObject::Bool => out.tag(3, m)?,
                SemanticObject::Callable(protocol) => {
                    out.tag(4, m)?;
                    m.charge(c::Resource::Lookups, 1)?;
                    let canonical = source
                        .callable_topology()
                        .canonical_protocol_identity(*protocol)
                        .ok_or(c::Error::Missing("V4 semantic callable protocol"))?;
                    out.bytes(canonical.canonical_bytes(), m)?;
                }
                SemanticObject::Product(children) | SemanticObject::Sum(children) => {
                    out.tag(
                        if matches!(value, SemanticObject::Product(_)) {
                            5
                        } else {
                            6
                        },
                        m,
                    )?;
                    m.read::<usize>()?;
                    out.count(children.len(), m)?;
                    for child in children.iter().rev() {
                        m.read::<SemanticObjectId>()?;
                        f::push(&mut pending, *child, m)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn traversal_binding(
        &self,
        binding: crate::compiler::effect_preparation::effect_control::ComparisonTraversalBinding<
            '_,
        >,
        source: &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
        source_owner: &[u8],
        map: &f::Correspondence<'_>,
        out: &mut f::Encoder,
        m: &mut c::Meter,
    ) -> c::Result<bool> {
        out.tag(1, m)?; // PerDynamicTraversalEntry, checked by borrowed accessor.
        out.path(binding.callback_component_path, m)?;
        m.charge(c::Resource::Lookups, 1)?;
        let checked = source
            .callable_topology()
            .canonical_protocol_identity(binding.protocol.local())
            .ok_or(c::Error::Missing("V4 traversal source protocol"))?;
        let checked_bytes = checked.canonical_bytes();
        let bound_bytes = binding.protocol.canonical().canonical_bytes();
        m.charge(
            c::Resource::SourceBytes,
            checked_bytes
                .len()
                .checked_add(bound_bytes.len())
                .ok_or(c::Error::Overflow)?,
        )?;
        if !m.bytes_equal(checked_bytes, bound_bytes)? {
            return Err(c::Error::DifferentUniverse("V4 traversal protocol binding"));
        }
        let mut typed = f::Encoder::new();
        let mapped = self.typed_protocol(source, binding.protocol.local(), &mut typed, m)?;
        if mapped {
            out.bytes(typed.as_slice(), m)?;
        }
        let Some(arms) = binding.candidates else {
            out.count(0, m)?;
            return Ok(false);
        };
        let source_scc = self.control_owner_scc(source_owner, map, m)?;
        let mut owners = Vec::new();
        for arm in arms.iter() {
            m.read::<crate::compiler::effect_preparation::effect_control::ResolvedTraversalCandidateArm>()?;
            let from_identity = map.owner(arm.canonical_definition.canonical_bytes(), m)?;
            let from_local = self.mapped_definition(arm.candidate_definition, map, m)?;
            if !m.bytes_equal(from_identity, from_local)? {
                return Err(c::Error::DifferentUniverse("V4 control candidate owner"));
            }
            match &arm.target {
                ResolvedTraversalSymbolicTarget::RecursiveMember {
                    source_scc: declared_source,
                    target_scc,
                    target_member,
                } => {
                    m.charge(
                        c::Resource::ComparedBytes,
                        4 * size_of::<crate::compiler::effect_scc::OperationalSccId>(),
                    )?;
                    if *declared_source != source_scc || *target_scc != source_scc {
                        return Err(c::Error::DifferentUniverse("V4 recursive callback SCC"));
                    }
                    let resolved = self.recursive_target(*target_scc, *target_member, map, m)?;
                    if !m.bytes_equal(resolved, from_identity)? {
                        return Err(c::Error::DifferentUniverse("V4 recursive callback member"));
                    }
                }
                ResolvedTraversalSymbolicTarget::ExternalDefinition { target_scc, target } => {
                    let mapped_target = map.owner(target.canonical_bytes(), m)?;
                    if !m.bytes_equal(mapped_target, from_identity)? {
                        return Err(c::Error::DifferentUniverse("V4 external callback target"));
                    }
                    let resolved_scc = self.control_owner_scc(from_identity, map, m)?;
                    m.charge(
                        c::Resource::ComparedBytes,
                        4 * size_of::<crate::compiler::effect_scc::OperationalSccId>(),
                    )?;
                    if *target_scc != resolved_scc || resolved_scc == source_scc {
                        return Err(c::Error::DifferentUniverse("V4 external callback SCC"));
                    }
                }
            }
            f::push(&mut owners, from_identity, m)?;
        }
        for i in 1..owners.len() {
            let mut j = i;
            while j > 0 && f::cmp(owners[j - 1], owners[j], m)?.is_gt() {
                m.charge(c::Resource::Records, 2 * size_of::<&[u8]>())?;
                owners.swap(j - 1, j);
                j -= 1;
            }
        }
        for pair in owners.windows(2) {
            if f::cmp(pair[0], pair[1], m)?.is_eq() {
                return Err(c::Error::Duplicate("V4 control callback candidate"));
            }
        }
        out.count(owners.len(), m)?;
        for owner in owners {
            out.bytes(owner, m)?;
        }
        Ok(mapped)
    }

    pub(super) fn emit_control_equations(
        &self,
        out: &mut f::Projection,
        map: &f::Correspondence<'_>,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        let ready = match &self.completed.ea4a.ea3e.propagation.base.source.authority {
            crate::compiler::effect_resolution::Ea3dResolvedAuthority::ControlBearing(ready) => {
                ready
            }
            crate::compiler::effect_resolution::Ea3dResolvedAuthority::PassThrough(_) => {
                for vertex in self.completed.graph.vertices.iter() {
                    m.read::<BehaviorVertex>()?;
                    if matches!(vertex.local, BehaviorLocalAnchor::Control(_)) {
                        return Err(c::Error::DifferentUniverse(
                            "V4 pass-through control vertex",
                        ));
                    }
                }
                return Ok(());
            }
        };
        let mut seen = 0usize;
        for vertex in self.completed.graph.vertices.iter() {
            m.read::<BehaviorVertex>()?;
            let BehaviorLocalAnchor::Control(equation) = vertex.local else {
                continue;
            };
            seen = seen.checked_add(1).ok_or(c::Error::Overflow)?;
            let (historical, path, role) = vertex_identity(vertex)?;
            let owner = map.owner(historical, m)?;
            // PrimaryMap::get is bounded by one entry, but debit a complete
            // retained entry before crossing the private accessor boundary.
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::SourceBytes,
                ready.control.comparison_equation_entry_bytes(),
            )?;
            m.charge(c::Resource::Lookups, 1)?;
            m.charge(
                c::Resource::SourceBytes,
                ready.control.comparison_binding_entry_bytes(),
            )?;
            let body = ready
                .control
                .comparison_control_body_borrowed(equation, m)?;
            let key = f::coordinate(owner, path, role, m)?;
            let mut value = f::Encoder::new();
            match body {
                ComparisonControlBody::Option {
                    occurrence,
                    binding,
                    some_invocations,
                } => {
                    self.check_control_occurrence(occurrence, owner, path, map, m)?;
                    m.charge(c::Resource::ComparedBytes, 2 * size_of::<u8>())?;
                    if role != 1 {
                        return Err(c::Error::DifferentUniverse("V4 Option role"));
                    }
                    value.tag(1, m)?;
                    let closed = self.traversal_binding(
                        binding,
                        ready.control.source(),
                        owner,
                        map,
                        &mut value,
                        m,
                    )?;
                    value.tag(some_invocations, m)?;
                    if !closed {
                        out.gap(
                            f::Channel::ControlEquations,
                            "V4 open or nested callable traversal protocol",
                            key,
                            m,
                        )?;
                        continue;
                    }
                }
                ComparisonControlBody::Vector {
                    occurrence,
                    binding,
                    rule,
                } => {
                    self.check_control_occurrence(occurrence, owner, path, map, m)?;
                    m.charge(c::Resource::ComparedBytes, 2 * size_of::<u8>())?;
                    if role != 2 {
                        return Err(c::Error::DifferentUniverse("V4 Vector role"));
                    }
                    value.tag(2, m)?;
                    let closed = self.traversal_binding(
                        binding,
                        ready.control.source(),
                        owner,
                        map,
                        &mut value,
                        m,
                    )?;
                    value.tag(rule.allocation_attempts, m)?;
                    value.tag(rule.allocation_failure_cases, m)?;
                    value.tag(rule.status_partial_contributions, m)?;
                    resource(rule.exhausted_publication, &mut value, m)?;
                    resource(rule.recoverable_rollback, &mut value, m)?;
                    maybe_resource(rule.recoverable_publication, &mut value, m)?;
                    maybe_resource(rule.nonreturn_rollback, &mut value, m)?;
                    maybe_resource(rule.nonreturn_publication, &mut value, m)?;
                    if !closed {
                        out.gap(
                            f::Channel::ControlEquations,
                            "V4 open or nested callable traversal protocol",
                            key,
                            m,
                        )?;
                        continue;
                    }
                }
                ComparisonControlBody::Iterate {
                    occurrence,
                    step_occurrence,
                    relative_step_path,
                    step_expression,
                    capture_components,
                    capture_kind,
                    capture_authority,
                    state_components,
                    state_authority,
                    result_authority,
                } => {
                    self.check_control_occurrence(occurrence, owner, path, map, m)?;
                    m.charge(c::Resource::ComparedBytes, 2 * size_of::<u8>())?;
                    if role != 3 {
                        return Err(c::Error::DifferentUniverse("V4 Iterate role"));
                    }
                    let step_owner =
                        self.mapped_definition(step_occurrence.owner_definition, map, m)?;
                    if !m.bytes_equal(step_owner, owner)? {
                        return Err(c::Error::DifferentUniverse("V4 Iterate step owner"));
                    }
                    let terminal = [result_authority, state_authority];
                    let mut nested_callable = false;
                    for object in capture_authority
                        .iter()
                        .chain(state_components.iter())
                        .chain(terminal.iter())
                    {
                        m.read::<SemanticObjectId>()?;
                        if self.protocol_contains_callable(ready.control.source(), *object, m)? {
                            nested_callable = true;
                        }
                    }
                    if nested_callable {
                        out.gap(
                            f::Channel::ControlEquations,
                            "V4 nested callable Iterate semantic object lacks common encoding",
                            key,
                            m,
                        )?;
                        continue;
                    }
                    value.tag(match capture_kind {
                        crate::compiler::semantic_signature::IterateCaptureKind::SourceProduct => 3,
                        crate::compiler::semantic_signature::IterateCaptureKind::HiddenClosureEnvironment => 4,
                    }, m)?;
                    value.path(&step_occurrence.structural_path, m)?;
                    value.path(relative_step_path, m)?;
                    value.u64(u64::from(capture_components), m)?;
                    value.count(capture_authority.len(), m)?;
                    for component in capture_authority.iter() {
                        m.read::<SemanticObjectId>()?;
                        let mut tree = f::Encoder::new();
                        self.semantic_object(ready.control.source(), *component, &mut tree, m)?;
                        value.bytes(tree.as_slice(), m)?;
                    }
                    value.count(state_components.len(), m)?;
                    for component in state_components.iter() {
                        m.read::<SemanticObjectId>()?;
                        let mut tree = f::Encoder::new();
                        self.semantic_object(ready.control.source(), *component, &mut tree, m)?;
                        value.bytes(tree.as_slice(), m)?;
                    }
                    let mut result_tree = f::Encoder::new();
                    self.semantic_object(
                        ready.control.source(),
                        result_authority,
                        &mut result_tree,
                        m,
                    )?;
                    value.bytes(result_tree.as_slice(), m)?;
                    let mut state_tree = f::Encoder::new();
                    self.semantic_object(
                        ready.control.source(),
                        state_authority,
                        &mut state_tree,
                        m,
                    )?;
                    value.bytes(state_tree.as_slice(), m)?;
                    // The detached step expression is also retained by V4. Its
                    // exact join to V5 plan routing is checked by CallableEquations;
                    // this accessor must at least prove the referenced node exists.
                    let mut found = false;
                    for (id, _) in self.full_snapshot().resolved_expressions.iter() {
                        m.read::<(
                            crate::compiler::effect_resolution::ResolvedOperationalExprId,
                            crate::compiler::effect_resolution::ResolvedOperationalExprNode,
                        )>()?;
                        m.charge(c::Resource::Lookups, 1)?;
                        m.charge(
                            c::Resource::ComparedBytes,
                            2 * size_of::<
                                crate::compiler::effect_resolution::ResolvedOperationalExprId,
                            >(),
                        )?;
                        if *id == step_expression {
                            if found {
                                return Err(c::Error::Duplicate("V4 Iterate step expression"));
                            }
                            found = true;
                        }
                    }
                    if !found {
                        return Err(c::Error::Missing("V4 Iterate retained step expression"));
                    }
                    let mut step_key = f::coordinate(owner, path, role, m)?;
                    step_key.tag(1, m)?;
                    let mut step_value = f::Encoder::new();
                    self.encode_equation(step_expression, owner, map, out, &mut step_value, m)?;
                    out.add(f::Channel::ControlEquations, step_key, step_value, m)?;
                }
            }
            out.add(f::Channel::ControlEquations, key, value, m)?;
        }
        m.read::<usize>()?;
        m.charge(c::Resource::ComparedBytes, 2 * size_of::<usize>())?;
        if seen != ready.control.control_count() {
            return Err(c::Error::DifferentUniverse("V4 control equation census"));
        }
        Ok(())
    }
}
