//! PROPOSED: source-bound ordinary acquisition evidence under D31-MS1.
//! No group issuer, zero-width marker, ABI custody profile or activation.
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CanonicalCarrierFrameStatus, CarrierPhysicalFrameCheck, CfgOwnershipFrame, CleanupObligation,
    ConditionalOwnerFramesAnalysis, MixedSumLocation, PlanAuthority, SumGroupAbi,
    SumGroupRenameOrigin, acquire_owned_results, analyze_conditional_owner_frames,
    apply_instruction_ownership_under, call_sum_group_abi, entry_ownership_frame,
    owned_local_value_atom, owned_value_atom, transfer_consumed_call_arguments,
    verified_sum_group_abi,
};
use crate::lir::function::{BlockOrigin, LirFunction, ValueDefinition};
use crate::lir::ids::{BlockId, InstId, LirFunctionId, OwnershipAtomId, OwnershipTokenId, ValueId};
use crate::lir::module::LirModule;
use crate::lir::types::{SumGroupBoundary, SumGroupDescriptor};
use anyhow::{Result, anyhow};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceBirthSite {
    Entry,
    Call { block: BlockId, instruction: InstId },
}

/// A static body declaration key scoped to this bound report, never portable
/// across modules/snapshots or a runtime invocation/loop instance identity.
/// Full descriptor context is retained separately and checked at construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceBirthKey {
    function: LirFunctionId,
    origin: SumGroupRenameOrigin,
}
impl SourceBirthKey {
    pub fn function(&self) -> LirFunctionId {
        self.function
    }
    pub fn origin(&self) -> SumGroupRenameOrigin {
        self.origin
    }
}

pub struct SourceBirthSnapshot {
    site: SourceBirthSite,
    before: CfgOwnershipFrame,
    publication_input: CfgOwnershipFrame,
    after: CfgOwnershipFrame,
    prefix_instructions: usize,
}
impl SourceBirthSnapshot {
    pub fn site(&self) -> SourceBirthSite {
        self.site
    }
    pub fn prefix_instructions(&self) -> usize {
        self.prefix_instructions
    }
    pub fn before_cleanup(&self) -> Vec<crate::lir::provenance::CleanupAction> {
        self.before.cleanup_actions()
    }
    pub fn publication_input_cleanup(&self) -> Vec<crate::lir::provenance::CleanupAction> {
        self.publication_input.cleanup_actions()
    }
    pub fn after_cleanup(&self) -> Vec<crate::lir::provenance::CleanupAction> {
        self.after.cleanup_actions()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceAcquisitionState {
    Unexamined,
    MetadataRejected,
    RealAcquisitionRecorded,
    KnownEmptyMarkerRequired,
}

pub struct SourceAtomAcquisition {
    pub member: usize,
    pub value: ValueId,
    pub atom: Option<OwnershipAtomId>,
    pub token: Option<OwnershipTokenId>,
    pub actual_source_atom: Option<OwnershipAtomId>,
    pub live_at_instruction_input: Option<bool>,
    /// Before publication, after the old consumed-argument transfer on calls.
    pub live_before: Option<bool>,
    pub live_after: Option<bool>,
    pub acquisition_positions: Vec<usize>,
}

pub struct SourceOwnerAcquisition {
    pub birth: usize,
    /// Index in the unchanged ORIGINAL-root Mixed owner-input table.
    pub owner_input: usize,
    pub bundle: Option<usize>,
    pub state: SourceAcquisitionState,
    pub atoms: Vec<SourceAtomAcquisition>,
    pub problems: Vec<String>,
}

pub struct SourceGroupBirth<'a> {
    node: usize,
    origin_index: usize,
    key: Option<SourceBirthKey>,
    descriptor: Option<&'a SumGroupDescriptor>,
    tag: Option<ValueId>,
    site: Option<SourceBirthSite>,
    snapshot: Option<usize>,
    acquisitions: Vec<usize>,
    identity_conflicts: Vec<usize>,
    problems: Vec<String>,
}
impl SourceGroupBirth<'_> {
    pub fn node(&self) -> usize {
        self.node
    }
    pub fn origin_index(&self) -> usize {
        self.origin_index
    }
    pub fn key(&self) -> Option<SourceBirthKey> {
        self.key
    }
    pub fn descriptor(&self) -> Option<&SumGroupDescriptor> {
        self.descriptor
    }
    pub fn tag(&self) -> Option<ValueId> {
        self.tag
    }
    pub fn site(&self) -> Option<SourceBirthSite> {
        self.site
    }
    pub fn snapshot(&self) -> Option<usize> {
        self.snapshot
    }
    pub fn acquisitions(&self) -> &[usize] {
        &self.acquisitions
    }
    pub fn identity_conflicts(&self) -> &[usize] {
        &self.identity_conflicts
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
    /// Local declaration uniqueness never proves dynamic owner exclusivity.
    pub fn conditional_custody_examined(&self) -> bool {
        false
    }
}

pub struct SourceBirthAcquisitionsAnalysis<'a> {
    source: ConditionalOwnerFramesAnalysis<'a>,
    births: Vec<SourceGroupBirth<'a>>,
    snapshots: Vec<SourceBirthSnapshot>,
    acquisitions: Vec<SourceOwnerAcquisition>,
}
impl<'a> SourceBirthAcquisitionsAnalysis<'a> {
    pub fn source(&self) -> &ConditionalOwnerFramesAnalysis<'a> {
        &self.source
    }
    pub fn births(&self) -> &[SourceGroupBirth<'a>] {
        &self.births
    }
    pub fn snapshots(&self) -> &[SourceBirthSnapshot] {
        &self.snapshots
    }
    pub fn acquisitions(&self) -> &[SourceOwnerAcquisition] {
        &self.acquisitions
    }
}

fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B8SourceBirth: {reason}")
}

fn declared_birth<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
    mixed: &super::MixedTagGuardAnalysis<'a>,
    node: usize,
    origin: usize,
) -> Result<(
    SumGroupRenameOrigin,
    &'a SumGroupDescriptor,
    ValueId,
    SourceBirthSite,
)> {
    let group = &mixed.nodes()[node];
    if !group.boundary_roots().contains(&origin) {
        return Err(invalid("renamed node is not an original birth"));
    }
    let identity = mixed
        .source()
        .source()
        .origin(origin)
        .ok_or_else(|| invalid("original identity is absent"))?;
    let context = mixed
        .carrier_context(node)
        .ok_or_else(|| invalid("birth context is absent"))?;
    let (descriptor, values, site, tag, expected_block) = match identity {
        SumGroupRenameOrigin::Entry(id) => {
            let block = function
                .entry_block
                .ok_or_else(|| invalid("entry is absent"))?;
            let abi = verified_sum_group_abi(module, SumGroupAbi::Function(function))
                .ok_or_else(|| invalid("entry ABI is not checked"))?;
            let descriptor = abi
                .sum_groups
                .get(id.descriptor)
                .ok_or_else(|| invalid("entry descriptor is absent"))?;
            (
                descriptor,
                function.blocks[block].params.as_slice(),
                SourceBirthSite::Entry,
                id.tag,
                block,
            )
        }
        SumGroupRenameOrigin::CallResult(id) => {
            let MixedSumLocation::Call { instruction, block } = group.location() else {
                return Err(invalid("call birth location differs"));
            };
            if instruction != id.instruction {
                return Err(invalid("call instruction differs"));
            }
            let authority = call_sum_group_abi(module, function, instruction)
                .ok_or_else(|| invalid("call authority is absent"))?;
            let abi = verified_sum_group_abi(module, authority)
                .ok_or_else(|| invalid("call ABI is not checked"))?;
            let descriptor = abi
                .sum_groups
                .get(id.descriptor)
                .ok_or_else(|| invalid("call descriptor is absent"))?;
            let data = function
                .instructions
                .get(instruction)
                .ok_or_else(|| invalid("call is absent"))?;
            let occurrences = function
                .blocks
                .iter()
                .map(|(_, block)| {
                    block
                        .instructions
                        .iter()
                        .filter(|item| **item == instruction)
                        .count()
                })
                .sum::<usize>();
            if occurrences != 1 {
                return Err(invalid("call definition is not attached exactly once"));
            }
            (
                descriptor,
                data.results.as_slice(),
                SourceBirthSite::Call { block, instruction },
                id.tag,
                block,
            )
        }
    };
    let (semantic_root, semantic_sum) = match identity {
        SumGroupRenameOrigin::Entry(id) => (id.semantic_root, id.semantic_sum),
        SumGroupRenameOrigin::CallResult(id) => (id.semantic_root, id.semantic_sum),
    };
    let boundary = match site {
        SourceBirthSite::Entry => SumGroupBoundary::Parameter,
        SourceBirthSite::Call { .. } => SumGroupBoundary::Result,
    };
    if descriptor.boundary != boundary
        || descriptor.semantic_root != semantic_root
        || descriptor.semantic_sum != semantic_sum
        || !carrier_context_equal(descriptor, context)
        || values.get(descriptor.logical_range.clone()) != Some(group.members())
        || values.get(descriptor.tag_position).copied() != Some(tag)
        || group.members().first().copied() != Some(tag)
    {
        return Err(invalid(
            "complete birth tuple, tag version or semantic context differs",
        ));
    }
    if site == SourceBirthSite::Entry
        && group.location()
            != (MixedSumLocation::Parameters {
                block: expected_block,
                start: descriptor.logical_range.start,
            })
    {
        return Err(invalid("entry birth location differs"));
    }
    for (relative, value) in group.members().iter().enumerate() {
        let absolute = descriptor
            .logical_range
            .start
            .checked_add(relative)
            .ok_or_else(|| invalid("birth ordinal overflows"))?;
        let absolute = u16::try_from(absolute)
            .map_err(|_| invalid("birth ordinal exceeds existing representation"))?;
        let expected = match site {
            SourceBirthSite::Entry => ValueDefinition::BlockParameter {
                block: expected_block,
                index: absolute,
            },
            SourceBirthSite::Call { instruction, .. } => ValueDefinition::InstructionResult {
                instruction,
                index: absolute,
            },
        };
        if function
            .values
            .get(*value)
            .is_none_or(|data| data.definition != expected)
        {
            return Err(invalid("birth SSA definition differs"));
        }
    }
    Ok((identity, descriptor, tag, site))
}

fn call_input_frame(
    function: &LirFunction,
    frames: &super::CanonicalCarrierFramesAnalysis<'_>,
    block: BlockId,
) -> Result<CfgOwnershipFrame> {
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry is absent"))?;
    let data = function
        .blocks
        .get(block)
        .ok_or_else(|| invalid("call block is absent"))?;
    if matches!(data.origin, BlockOrigin::OwnershipTrampoline { .. }) {
        let mut selected = None;
        for (index, _) in frames
            .source()
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, edge)| edge.trampoline == Some(block))
        {
            let row = frames
                .frame_for_edge(index)
                .ok_or_else(|| invalid("trampoline source is unreachable or has no frame"))?;
            if row.physical_check() != CarrierPhysicalFrameCheck::ExistingOrdinaryTrampolineCheck {
                return Err(invalid(
                    "physical trampoline frame prerequisite is unexamined",
                ));
            }
            if selected.replace(row.source_frame()).is_some() {
                return Err(invalid("trampoline has multiple canonical inputs"));
            }
        }
        return selected
            .cloned()
            .ok_or_else(|| invalid("trampoline has no canonical input"));
    }
    let mut selected = if block == entry {
        Some(entry_ownership_frame(function, entry)?)
    } else {
        None
    };
    for (index, _) in frames
        .source()
        .edges()
        .iter()
        .enumerate()
        .filter(|(_, edge)| edge.destination == block)
    {
        let Some(row) = frames.frame_for_edge(index) else {
            continue;
        };
        if let Some(existing) = &selected {
            if existing != row.destination_frame() {
                return Err(invalid("all incoming complete frames do not agree"));
            }
        } else {
            selected = Some(row.destination_frame().clone());
        }
    }
    selected.ok_or_else(|| invalid("birth block is unreachable or has no canonical frame"))
}

fn call_snapshot(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    before: CfgOwnershipFrame,
    prefix: usize,
) -> Result<SourceBirthSnapshot> {
    let after = apply_instruction_ownership_under(
        module,
        function,
        block,
        instruction,
        &before,
        PlanAuthority::of(module),
    )?;
    let data = &function.instructions[instruction];
    let mut publication_input = before.clone();
    transfer_consumed_call_arguments(
        module,
        function,
        block,
        instruction,
        &data.operation,
        &mut publication_input,
    )?;
    let mut expected = publication_input.clone();
    acquire_owned_results(module, function, instruction, &data.results, &mut expected)?;
    if expected != after {
        return Err(invalid(
            "complete call publication disagrees with old instruction transfer",
        ));
    }
    Ok(SourceBirthSnapshot {
        site: SourceBirthSite::Call { block, instruction },
        before,
        publication_input,
        after,
        prefix_instructions: prefix,
    })
}

fn snapshot(
    module: &LirModule,
    function: &LirFunction,
    frames: &super::CanonicalCarrierFramesAnalysis<'_>,
    site: SourceBirthSite,
) -> Result<SourceBirthSnapshot> {
    if frames.status() != CanonicalCarrierFrameStatus::ExistingFramesRecorded {
        return Err(invalid(
            "existing canonical validation/replay is not recorded",
        ));
    }
    match site {
        SourceBirthSite::Entry => {
            let entry = function
                .entry_block
                .ok_or_else(|| invalid("entry is absent"))?;
            Ok(SourceBirthSnapshot {
                site,
                before: CfgOwnershipFrame::default(),
                publication_input: CfgOwnershipFrame::default(),
                after: entry_ownership_frame(function, entry)?,
                prefix_instructions: 0,
            })
        }
        SourceBirthSite::Call { block, instruction } => {
            let mut frame = call_input_frame(function, frames, block)?;
            let authority = PlanAuthority::of(module);
            let mut prefix = 0;
            for &current in &function.blocks[block].instructions {
                if current == instruction {
                    return call_snapshot(module, function, block, current, frame, prefix);
                }
                frame = apply_instruction_ownership_under(
                    module, function, block, current, &frame, authority,
                )?;
                prefix += 1;
            }
            Err(invalid("call birth is not attached to its bound block"))
        }
    }
}

fn acquisition(
    module: &LirModule,
    function: &LirFunction,
    root: &super::RootVariantOwnerInputs,
    bundle: Option<usize>,
    birth: usize,
    owner_input: usize,
    transition: Option<&SourceBirthSnapshot>,
) -> SourceOwnerAcquisition {
    let mut row = SourceOwnerAcquisition {
        birth,
        owner_input,
        bundle,
        state: SourceAcquisitionState::Unexamined,
        atoms: Vec::new(),
        problems: Vec::new(),
    };
    if root.known_empty {
        row.state = SourceAcquisitionState::KnownEmptyMarkerRequired;
        row.problems
            .push("D31-MS1 Q1: verified zero-width marker not issued by this analysis".into());
        return row;
    }
    let Some(bundle) = bundle.map(|index| &root.bundles[index]) else {
        row.problems
            .push("nonempty source has no complete bundle candidate".into());
        return row;
    };
    for problem in &bundle.problems {
        row.problems.push(format!("source metadata: {problem:?}"));
    }
    if root.managed_members.is_empty()
        || bundle
            .inputs
            .iter()
            .map(|input| input.member)
            .ne(root.managed_members.iter().copied())
    {
        row.problems
            .push("complete active member order differs".into());
    }
    for (index, input) in bundle.inputs.iter().enumerate() {
        let actual = match transition.map(|transition| transition.site) {
            Some(SourceBirthSite::Entry) => owned_value_atom(function, input.value),
            Some(SourceBirthSite::Call { .. }) => {
                owned_local_value_atom(module, function, input.value)
            }
            None => Ok(None),
        };
        let actual = match actual {
            Ok(atom) => atom,
            Err(error) => {
                row.problems.push(format!("source owner lookup: {error:#}"));
                None
            }
        };
        if input.atom.is_none() || input.token.is_none() {
            row.problems
                .push(format!("source member {index} lacks a real atom/token"));
        }
        for prior in &bundle.inputs[..index] {
            if input.atom.is_some() && input.atom == prior.atom {
                row.problems
                    .push(format!("source member {index} repeats an atom"));
            }
            if input.token.is_some() && input.token == prior.token {
                row.problems
                    .push(format!("source member {index} repeats a token"));
            }
        }
        let instruction_input = transition
            .zip(input.atom)
            .map(|(transition, atom)| transition.before.live_owned.contains(&atom));
        let before = transition
            .zip(input.atom)
            .map(|(transition, atom)| transition.publication_input.live_owned.contains(&atom));
        let after = transition
            .zip(input.atom)
            .map(|(transition, atom)| transition.after.live_owned.contains(&atom));
        let positions = match (transition, input.atom) {
            (Some(transition), Some(atom)) => transition
                .after
                .acquisition_order
                .iter()
                .enumerate()
                .filter_map(|(position, obligation)| {
                    (*obligation == CleanupObligation::OwnedAtom(atom)).then_some(position)
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        if transition.is_some()
            && (actual != input.atom
                || before != Some(false)
                || after != Some(true)
                || positions.len() != 1)
        {
            row.problems.push(format!(
                "source member {index} is not one newly acquired ordinary source owner"
            ));
        }
        row.atoms.push(SourceAtomAcquisition {
            member: input.member,
            value: input.value,
            atom: input.atom,
            token: input.token,
            actual_source_atom: actual,
            live_at_instruction_input: instruction_input,
            live_before: before,
            live_after: after,
            acquisition_positions: positions,
        });
    }
    row.state = if !row.problems.is_empty() {
        SourceAcquisitionState::MetadataRejected
    } else if transition.is_some() {
        SourceAcquisitionState::RealAcquisitionRecorded
    } else {
        SourceAcquisitionState::Unexamined
    };
    row
}

/// Replays actual old entry/call transitions and binds only original source
/// declarations. Static identity and ordinary acquisition are not live group
/// custody, runtime instance identity, a zero-width marker or an ABI profile.
pub fn analyze_source_birth_acquisitions<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<SourceBirthAcquisitionsAnalysis<'a>> {
    let source = analyze_conditional_owner_frames(module, id)?;
    let function = &module.functions[id];
    let frames = source.source();
    let mixed = frames.source().source().source();
    let inputs = mixed.root_owner_inputs();
    let mut births: Vec<SourceGroupBirth<'a>> = Vec::new();
    let mut snapshots = Vec::new();
    let mut acquisitions = Vec::new();
    let mut cache = HashMap::new();
    for (node, group) in mixed.nodes().iter().enumerate() {
        for &origin in group.boundary_roots() {
            let mut birth = SourceGroupBirth {
                node,
                origin_index: origin,
                key: None,
                descriptor: None,
                tag: None,
                site: None,
                snapshot: None,
                acquisitions: Vec::new(),
                identity_conflicts: Vec::new(),
                problems: Vec::new(),
            };
            match declared_birth(module, function, mixed, node, origin) {
                Ok((identity, descriptor, tag, site)) => {
                    birth.key = Some(SourceBirthKey {
                        function: id,
                        origin: identity,
                    });
                    birth.descriptor = Some(descriptor);
                    birth.tag = Some(tag);
                    birth.site = Some(site);
                    if let Some(index) = cache.get(&site).copied() {
                        birth.snapshot = Some(index);
                    } else {
                        match snapshot(module, function, frames, site) {
                            Ok(transition) => {
                                let index = snapshots.len();
                                snapshots.push(transition);
                                cache.insert(site, index);
                                birth.snapshot = Some(index);
                            }
                            Err(error) => birth
                                .problems
                                .push(format!("source transition unavailable: {error:#}")),
                        }
                    }
                }
                Err(error) => birth
                    .problems
                    .push(format!("source declaration: {error:#}")),
            }
            let birth_index = births.len();
            for (owner_input, root) in inputs
                .iter()
                .enumerate()
                .filter(|(_, root)| root.node == node && root.origin == origin)
            {
                let transition = birth.snapshot.map(|index| &snapshots[index]);
                let mut add = |bundle| {
                    birth.acquisitions.push(acquisitions.len());
                    acquisitions.push(acquisition(
                        module,
                        function,
                        root,
                        bundle,
                        birth_index,
                        owner_input,
                        transition,
                    ));
                };
                if root.bundles.is_empty() {
                    add(None);
                } else {
                    for index in 0..root.bundles.len() {
                        add(Some(index));
                    }
                }
            }
            births.push(birth);
        }
    }
    mark_identity_conflicts(&mut births);
    Ok(SourceBirthAcquisitionsAnalysis {
        source,
        births,
        snapshots,
        acquisitions,
    })
}

fn mark_identity_conflicts(births: &mut [SourceGroupBirth<'_>]) {
    for a in 0..births.len() {
        for b in 0..a {
            if births[a].tag.is_some() && births[a].tag == births[b].tag {
                births[a].identity_conflicts.push(b);
                births[b].identity_conflicts.push(a);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    // PROPOSED / NOT RUN: ordinary per-slot prerequisites plus synthetic group
    // metadata; these do not qualify a managed-sum issuer or custody profile.
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::{OwnedOrigin, ValueOwnership};
    use crate::lir::inst::{Instruction, SumVariant, Terminator};
    use crate::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};
    use crate::lir::types::{
        AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, ParameterOwnership,
        ResultOwnership,
    };
    use crate::pcg::arena::SourceAnchor;

    fn own(
        function: &mut LirFunction,
        value: ValueId,
        source: OwnershipAtomSource,
        origin: OwnedOrigin,
    ) -> OwnershipAtomId {
        let atom = function
            .ownership_provenance
            .create_owned_atom(function.values[value].representation, source);
        function.values[value].ownership = ValueOwnership::Owned { origin };
        // SOURCE: ssa_lowerer marks managed EnvironmentRef inputs/results RcHeap.
        if function.values[value].lir_type == LirType::EnvironmentRef {
            function.values[value].environment_origin =
                Some(crate::lir::function::EnvironmentOrigin::RcHeap);
        }
        function.values[value].ownership_atom = Some(atom).into();
        function
            .ownership_provenance
            .record_bundle_with_field_atoms(
                smallvec::smallvec![value],
                function.values[value].representation,
                Some(atom),
                smallvec::smallvec![Some(atom).into()],
            );
        atom
    }
    fn sample() -> (LirModule, LirFunctionId, InstId, ValueId, ValueId) {
        let mut module = LirModule::new();
        let rep = module.representations.builtins.managed_environment;
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: rep,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed
            }],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation: rep,
                ownership: ResultOwnership::Produced
            }],
            sum_groups: Vec::new(),
        };
        let mut callee = LirFunction::new_runtime_shim(
            "source_acquisition_identity".into(),
            abi.clone(),
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut callee);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let value =
            b.append_block_parameter(block, rep, LirType::EnvironmentRef, SourceAnchor::default());
        own(
            b.function_mut(),
            value,
            OwnershipAtomSource::Parameter(0),
            OwnedOrigin::Parameter(0),
        );
        b.terminate(
            block,
            Terminator::Return {
                values: smallvec::smallvec![value],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let target = module.functions.push(callee);
        let mut caller = LirFunction::new_runtime_shim(
            "source_acquisition_caller".into(),
            abi,
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut caller);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let input =
            b.append_block_parameter(block, rep, LirType::EnvironmentRef, SourceAnchor::default());
        own(
            b.function_mut(),
            input,
            OwnershipAtomSource::Parameter(0),
            OwnedOrigin::Parameter(0),
        );
        let output = b.append_instruction(
            block,
            Instruction::CallStatic {
                function: target,
                args: smallvec::smallvec![input],
            },
            &[rep],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        own(
            b.function_mut(),
            output,
            OwnershipAtomSource::CallResult,
            OwnedOrigin::CallResult,
        );
        let instruction = *b.function().blocks[block].instructions.last().unwrap();
        b.terminate(
            block,
            Terminator::Return {
                values: smallvec::smallvec![output],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let id = module.functions.push(caller);
        super::super::OwnershipValidator::validate(&module).unwrap();
        (module, id, instruction, input, output)
    }
    fn root(function: &LirFunction, value: ValueId) -> super::super::RootVariantOwnerInputs {
        let atom = function.values[value].ownership_atom.expand().unwrap();
        let OwnershipAtomOrigin::Owned { token, .. } =
            function.ownership_provenance.atoms[atom].origin
        else {
            unreachable!()
        };
        let bundle = function
            .ownership_provenance
            .bundles
            .iter()
            .find(|(_, bundle)| bundle.values.as_slice() == [value])
            .unwrap()
            .0;
        super::super::RootVariantOwnerInputs {
            node: 0,
            origin: 0,
            variant: SumVariant::Left,
            managed_members: vec![1],
            known_empty: false,
            bundles: vec![super::super::OwnerBundleInput {
                bundle,
                problems: Vec::new(),
                inputs: vec![super::super::RecordedOwnerInput {
                    member: 1,
                    value,
                    atom: Some(atom),
                    token: Some(token),
                }],
            }],
        }
    }
    fn transition(
        module: &LirModule,
        id: LirFunctionId,
        instruction: InstId,
    ) -> SourceBirthSnapshot {
        let function = &module.functions[id];
        let block = function.entry_block.unwrap();
        call_snapshot(
            module,
            function,
            block,
            instruction,
            entry_ownership_frame(function, block).unwrap(),
            0,
        )
        .unwrap()
    }
    #[test]
    fn p3b2b8_real_ordinary_call_publication_is_checked_after_argument_transfer() {
        let (module, id, instruction, input, output) = sample();
        let function = &module.functions[id];
        let t = transition(&module, id, instruction);
        let old = function.values[input].ownership_atom.expand().unwrap();
        let new = function.values[output].ownership_atom.expand().unwrap();
        assert!(t.before.live_owned.contains(&old));
        assert!(t.publication_input.live_owned.is_empty());
        assert!(t.after.live_owned.contains(&new));
        let row = acquisition(
            &module,
            function,
            &root(function, output),
            Some(0),
            0,
            0,
            Some(&t),
        );
        assert_eq!(row.state, SourceAcquisitionState::RealAcquisitionRecorded);
        assert!(row.problems.is_empty());
        assert_eq!(row.atoms[0].live_before, Some(false));
        assert_eq!(row.atoms[0].live_after, Some(true));
        assert_eq!(row.atoms[0].acquisition_positions, vec![0]);
    }
    #[test]
    fn p3b2b8_real_ordinary_entry_acquisition_has_function_invocation_scope() {
        let (module, id, _, input, _) = sample();
        let function = &module.functions[id];
        let t = SourceBirthSnapshot {
            site: SourceBirthSite::Entry,
            before: CfgOwnershipFrame::default(),
            publication_input: CfgOwnershipFrame::default(),
            after: entry_ownership_frame(function, function.entry_block.unwrap()).unwrap(),
            prefix_instructions: 0,
        };
        let row = acquisition(
            &module,
            function,
            &root(function, input),
            Some(0),
            0,
            0,
            Some(&t),
        );
        assert_eq!(row.state, SourceAcquisitionState::RealAcquisitionRecorded);
    }
    #[test]
    fn p3b2b8_preexisting_publication_owner_is_not_a_fresh_source_acquisition() {
        let (module, id, instruction, _, output) = sample();
        let function = &module.functions[id];
        let mut t = transition(&module, id, instruction);
        t.publication_input = t.after.clone();
        let row = acquisition(
            &module,
            function,
            &root(function, output),
            Some(0),
            0,
            0,
            Some(&t),
        );
        assert_eq!(row.state, SourceAcquisitionState::MetadataRejected);
        assert!(!row.problems.is_empty());
    }
    #[test]
    fn p3b2b8_recorded_field_atom_cannot_replace_the_actual_published_value_atom() {
        let (module, id, instruction, input, output) = sample();
        let function = &module.functions[id];
        let t = transition(&module, id, instruction);
        let mut root = root(function, output);
        root.bundles[0].inputs[0].atom = function.values[input].ownership_atom.expand();
        let row = acquisition(&module, function, &root, Some(0), 0, 0, Some(&t));
        assert_eq!(row.state, SourceAcquisitionState::MetadataRejected);
    }
    #[test]
    fn p3b2b8_repeated_atom_and_token_stay_visible_with_real_source_snapshot() {
        let (module, id, instruction, _, output) = sample();
        let function = &module.functions[id];
        let t = transition(&module, id, instruction);
        let mut root = root(function, output);
        root.managed_members.push(2);
        let mut second = root.bundles[0].inputs[0];
        second.member = 2;
        root.bundles[0].inputs.push(second);
        let row = acquisition(&module, function, &root, Some(0), 0, 0, Some(&t));
        assert_eq!(row.state, SourceAcquisitionState::MetadataRejected);
        assert!(row.problems.iter().any(|p| p.contains("repeats a token")));
    }
    #[test]
    fn p3b2b8_missing_atom_and_token_are_not_filled_from_value_metadata() {
        let (module, id, instruction, _, output) = sample();
        let function = &module.functions[id];
        let t = transition(&module, id, instruction);
        let mut root = root(function, output);
        root.bundles[0].inputs[0].atom = None;
        root.bundles[0].inputs[0].token = None;
        let row = acquisition(&module, function, &root, Some(0), 0, 0, Some(&t));
        assert_eq!(row.state, SourceAcquisitionState::MetadataRejected);
        assert!(row.atoms[0].actual_source_atom.is_some());
        assert!(row.atoms[0].atom.is_none());
    }
    #[test]
    fn p3b2b8_empty_owners_need_marker_even_with_a_real_empty_publication_cut() {
        let (module, id, instruction, _, output) = sample();
        let function = &module.functions[id];
        let t = transition(&module, id, instruction);
        let mut root = root(function, output);
        root.known_empty = true;
        root.managed_members.clear();
        root.bundles.clear();
        let row = acquisition(&module, function, &root, None, 0, 0, Some(&t));
        assert_eq!(row.state, SourceAcquisitionState::KnownEmptyMarkerRequired);
        assert!(row.atoms.is_empty());
        assert!(row.problems[0].contains("zero-width marker"));
    }
    #[test]
    fn p3b2b8_missing_source_snapshot_keeps_metadata_separate_from_acquisition() {
        let (module, id, _, _, output) = sample();
        let function = &module.functions[id];
        let row = acquisition(
            &module,
            function,
            &root(function, output),
            Some(0),
            0,
            0,
            None,
        );
        assert_eq!(row.state, SourceAcquisitionState::Unexamined);
        assert!(row.atoms[0].live_before.is_none());
    }
}

impl SourceBirthSnapshot {
    pub(super) fn publication_input_frame(&self) -> &CfgOwnershipFrame {
        &self.publication_input
    }
    pub(super) fn after_frame(&self) -> &CfgOwnershipFrame {
        &self.after
    }
}
