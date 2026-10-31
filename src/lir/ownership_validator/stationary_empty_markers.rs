//! PROPOSED: stationary empty cuts through checked constants and zero-arg calls.
//! Source-group use/transfer, loop versions, edge actions and custody stay held.
use super::initial_empty_markers::{
    marker_empty_members, marker_publication_prefix, marker_unchanged_cut,
};
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CarrierPhysicalFrameCheck, CfgOwnershipFrame, CleanupObligation, InitialEmptyMarkersAnalysis,
    PlanAuthority, SemanticCarrierEdgesAnalysis, SourceBirthKey, SourceBirthSite,
    SourcePartitionCandidateState, SumGroupAbi, acquire_owned_results,
    analyze_initial_empty_markers, apply_instruction_ownership_under, owned_local_value_atom,
    transfer_consumed_call_arguments, verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BlockId, InstId, LirFunctionId, OwnershipAtomId, ValueId};
use crate::lir::inst::{Instruction, SumVariant};
use crate::lir::module::LirModule;
use crate::lir::provenance::{CfgEdgeId, CleanupAction};
use crate::lir::types::LirType;
use anyhow::{Result, anyhow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationaryMarkerStepKind {
    Constant,
    ZeroArgumentStaticCall,
}
pub struct StationaryMarkerStep {
    instruction: InstId,
    before: usize,
    after: usize,
    kind: StationaryMarkerStepKind,
    appended_owners: Vec<OwnershipAtomId>,
}
impl StationaryMarkerStep {
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn before(&self) -> usize {
        self.before
    }
    pub fn after(&self) -> usize {
        self.after
    }
    pub fn kind(&self) -> StationaryMarkerStepKind {
        self.kind
    }
    pub fn appended_owners(&self) -> &[OwnershipAtomId] {
        &self.appended_owners
    }
}
pub struct StationaryMarkerTrace {
    block: BlockId,
    frames: Vec<CfgOwnershipFrame>,
    steps: Vec<StationaryMarkerStep>,
}
impl StationaryMarkerTrace {
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn steps(&self) -> &[StationaryMarkerStep] {
        &self.steps
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn cleanup(&self, index: usize) -> Option<Vec<CleanupAction>> {
        self.frames.get(index).map(|frame| frame.cleanup_actions())
    }
}
pub struct StationaryEmptyBirthProof {
    birth: usize,
    prefix: Option<CfgOwnershipFrame>,
    trace: Option<StationaryMarkerTrace>,
    problems: Vec<String>,
}
impl StationaryEmptyBirthProof {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn position(&self) -> Option<usize> {
        self.prefix
            .as_ref()
            .map(|frame| frame.acquisition_order.len())
    }
    pub fn trace(&self) -> Option<&StationaryMarkerTrace> {
        self.trace.as_ref()
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct StationaryIncomingProof {
    edge: usize,
    path: usize,
    trace: StationaryMarkerTrace,
}
impl StationaryIncomingProof {
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn trace(&self) -> &StationaryMarkerTrace {
        &self.trace
    }
}
pub struct StationaryEmptyMarker {
    birth: usize,
    key: SourceBirthKey,
    variant: SumVariant,
    edge: usize,
    path: usize,
    original: CfgEdgeId,
    source_tag: ValueId,
    intermediate_tag: Option<ValueId>,
    destination_tag: ValueId,
    incoming: Vec<StationaryIncomingProof>,
}
impl StationaryEmptyMarker {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn key(&self) -> SourceBirthKey {
        self.key
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub fn source_tag(&self) -> ValueId {
        self.source_tag
    }
    pub fn intermediate_tag(&self) -> Option<ValueId> {
        self.intermediate_tag
    }
    pub fn destination_tag(&self) -> ValueId {
        self.destination_tag
    }
    pub fn incoming(&self) -> &[StationaryIncomingProof] {
        &self.incoming
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationaryMarkerReference {
    Parent(usize),
    New(usize),
}
pub struct StationaryEmptyAttempt {
    birth: usize,
    variant: SumVariant,
    path: usize,
    receipt: Option<StationaryMarkerReference>,
    problems: Vec<String>,
}
impl StationaryEmptyAttempt {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn receipt(&self) -> Option<StationaryMarkerReference> {
        self.receipt
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct StationaryEmptyMarkersAnalysis<'a> {
    source: InitialEmptyMarkersAnalysis<'a>,
    births: Vec<StationaryEmptyBirthProof>,
    attempts: Vec<StationaryEmptyAttempt>,
    markers: Vec<StationaryEmptyMarker>,
}
impl<'a> StationaryEmptyMarkersAnalysis<'a> {
    pub fn source(&self) -> &InitialEmptyMarkersAnalysis<'a> {
        &self.source
    }
    pub fn births(&self) -> &[StationaryEmptyBirthProof] {
        &self.births
    }
    pub fn attempts(&self) -> &[StationaryEmptyAttempt] {
        &self.attempts
    }
    /// Newly proved receipts only. Unchanged parent markers are referenced,
    /// never minted a second time; see attempt.receipt().
    pub fn markers(&self) -> &[StationaryEmptyMarker] {
        &self.markers
    }
    pub fn runtime_custody_examined(&self) -> bool {
        false
    }
    pub fn loop_transport_examined(&self) -> bool {
        false
    }
}
fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B11StationaryEmptyMarker: {reason}")
}

fn check_append(
    prefix: &CfgOwnershipFrame,
    before: &CfgOwnershipFrame,
    after: &CfgOwnershipFrame,
) -> Result<Vec<OwnershipAtomId>> {
    marker_unchanged_cut(prefix, before, before)?;
    marker_unchanged_cut(prefix, after, after)?;
    if before.active_stack_roots != after.active_stack_roots
        || !before.live_owned.is_subset(&after.live_owned)
        || !after
            .acquisition_order
            .starts_with(&before.acquisition_order)
    {
        return Err(invalid(
            "instruction would remove, rename or commute a residual obligation",
        ));
    }
    let mut appended = Vec::new();
    for obligation in &after.acquisition_order[before.acquisition_order.len()..] {
        let CleanupObligation::OwnedAtom(atom) = *obligation else {
            return Err(invalid("new non-owner obligation needs a cut proof"));
        };
        appended.push(atom);
    }
    Ok(appended)
}

fn advance(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    prefix: &CfgOwnershipFrame,
    before: &CfgOwnershipFrame,
) -> Result<(
    CfgOwnershipFrame,
    StationaryMarkerStepKind,
    Vec<OwnershipAtomId>,
)> {
    let data = function
        .instructions
        .get(instruction)
        .ok_or_else(|| invalid("instruction unavailable"))?;
    let occurrences = function
        .blocks
        .iter()
        .map(|(_, b)| b.instructions.iter().filter(|i| **i == instruction).count())
        .sum::<usize>();
    if occurrences != 1 {
        return Err(invalid("instruction is not attached exactly once"));
    }
    for (index, value) in data.results.iter().enumerate() {
        let index = u16::try_from(index)
            .map_err(|_| invalid("result exceeds existing SSA ordinal representation"))?;
        if function.values.get(*value).is_none_or(|value| {
            value.definition != (ValueDefinition::InstructionResult { instruction, index })
        }) {
            return Err(invalid("actual result SSA definition differs"));
        }
    }
    let kind = match &data.operation {
        Instruction::IConst { .. } => {
            if data.results.len() != 1 {
                return Err(invalid("constant result arity differs"));
            }
            let value = &function.values[data.results[0]];
            if value.lir_type != LirType::I64
                || value.representation != module.representations.builtins.machine_i64
                || !matches!(value.ownership, ValueOwnership::Trivial)
                || owned_local_value_atom(module, function, data.results[0])?.is_some()
            {
                return Err(invalid("constant is not an ordinary non-owner scalar"));
            }
            StationaryMarkerStepKind::Constant
        }
        Instruction::CallStatic {
            function: target,
            args,
        } => {
            if !args.is_empty() {
                return Err(invalid("call arguments need a group-use/transfer proof"));
            }
            let target = module
                .functions
                .get(*target)
                .ok_or_else(|| invalid("static target unavailable"))?;
            let abi = verified_sum_group_abi(module, SumGroupAbi::Function(target))
                .ok_or_else(|| invalid("static ABI is not checked"))?;
            if !abi.params.is_empty()
                || !abi.sum_groups.is_empty()
                || data.results.len() != abi.returns.len()
            {
                return Err(invalid("call is not a complete zero-argument nongroup ABI"));
            }
            for (&value, result) in data.results.iter().zip(&abi.returns) {
                if function.values[value].representation != result.representation
                    || function.values[value].lir_type != result.ty
                {
                    return Err(invalid(
                        "complete actual call result type/representation differs",
                    ));
                }
            }
            StationaryMarkerStepKind::ZeroArgumentStaticCall
        }
        _ => {
            return Err(invalid(
                "instruction needs a separate marker movement proof",
            ));
        }
    };
    let after = apply_instruction_ownership_under(
        module,
        function,
        block,
        instruction,
        before,
        PlanAuthority::of(module),
    )?;
    if kind == StationaryMarkerStepKind::Constant {
        if before != &after {
            return Err(invalid("constant changed the complete residual frame"));
        }
    } else {
        let mut expected = before.clone();
        transfer_consumed_call_arguments(
            module,
            function,
            block,
            instruction,
            &data.operation,
            &mut expected,
        )?;
        if &expected != before {
            return Err(invalid(
                "zero-argument call changed the pre-publication input",
            ));
        }
        acquire_owned_results(module, function, instruction, &data.results, &mut expected)?;
        if expected != after {
            return Err(invalid(
                "complete call publication disagrees with old transfer",
            ));
        }
    }
    let appended = check_append(prefix, before, &after)?;
    Ok((after, kind, appended))
}

fn replay(
    module: &LirModule,
    function: &LirFunction,
    prefix: &CfgOwnershipFrame,
    trace: &mut StationaryMarkerTrace,
    instructions: &[InstId],
) -> Result<()> {
    for &instruction in instructions {
        let before = trace.frames.len() - 1;
        let (after, kind, appended_owners) = advance(
            module,
            function,
            trace.block,
            instruction,
            prefix,
            &trace.frames[before],
        )?;
        let next = trace.frames.len();
        trace.frames.push(after);
        trace.steps.push(StationaryMarkerStep {
            instruction,
            before,
            after: next,
            kind,
            appended_owners,
        });
    }
    Ok(())
}

fn birth_proof(
    module: &LirModule,
    function: &LirFunction,
    source: &InitialEmptyMarkersAnalysis<'_>,
    index: usize,
    out: &mut StationaryEmptyBirthProof,
) -> Result<()> {
    let partitions = source.source();
    let births = partitions.source();
    let birth = &births.births()[index];
    for variant in [SumVariant::Left, SumVariant::Right] {
        let mut count = 0;
        for &c in partitions.groups()[index].candidates() {
            let c = &partitions.candidates()[c];
            if c.variant() != variant {
                continue;
            }
            if !c.declaration_bound()
                || c.state() != SourcePartitionCandidateState::EmptyMarkerRequired
                || !c.owners().is_empty()
            {
                return Err(invalid(
                    "every source variant needs complete empty evidence",
                ));
            }
            count += 1;
        }
        if count != 1 {
            return Err(invalid("source variant missing or duplicated"));
        }
    }
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry unavailable"))?;
    let semantic = births.source().source().source();
    if semantic
        .edges()
        .iter()
        .any(|edge| edge.destination == entry)
    {
        return Err(invalid("entry incoming edge needs loop/version proof"));
    }
    let snapshot = birth
        .snapshot()
        .and_then(|i| births.snapshots().get(i))
        .ok_or_else(|| invalid("source publication unavailable"))?;
    let site = birth
        .site()
        .ok_or_else(|| invalid("source site unavailable"))?;
    if snapshot.site() != site {
        return Err(invalid("source snapshot site differs"));
    }
    let start = match site {
        SourceBirthSite::Entry => 0,
        SourceBirthSite::Call { block, instruction } => {
            if block != entry {
                return Err(invalid("source is not initial entry"));
            }
            function.blocks[entry]
                .instructions
                .iter()
                .position(|i| *i == instruction)
                .ok_or_else(|| invalid("source attachment unavailable"))?
                + 1
        }
    };
    marker_empty_members(
        module,
        function,
        site,
        semantic.source().source().nodes()[birth.node()].members(),
    )?;
    out.prefix = Some(marker_publication_prefix(
        module, function, birth, snapshot,
    )?);
    out.trace = Some(StationaryMarkerTrace {
        block: entry,
        frames: vec![snapshot.after_frame().clone()],
        steps: Vec::new(),
    });
    replay(
        module,
        function,
        out.prefix.as_ref().unwrap(),
        out.trace.as_mut().unwrap(),
        &function.blocks[entry].instructions[start..],
    )
}

fn incoming_paths(
    semantic: &SemanticCarrierEdgesAnalysis<'_>,
    edge_index: usize,
    source_node: usize,
    destination_node: usize,
) -> Result<usize> {
    let edge = &semantic.edges()[edge_index];
    let mixed = semantic.source().source();
    let mut found = None;
    for (index, path) in semantic.paths().iter().enumerate() {
        if path.edge != edge_index || path.destination_node != destination_node {
            continue;
        }
        if path.source_node != source_node || found.is_some() {
            return Err(invalid("incoming origin/path is different or duplicated"));
        }
        if edge.source_arguments.get(path.source_operands.clone())
            != Some(mixed.nodes()[source_node].members())
            || edge
                .destination_arguments
                .get(path.destination_operands.clone())
                != path
                    .via_node
                    .map(|n| mixed.nodes()[n].members())
                    .or(Some(mixed.nodes()[source_node].members()))
        {
            return Err(invalid("whole incoming source/forward tuple differs"));
        }
        found = Some(index);
    }
    found.ok_or_else(|| invalid("complete incoming path missing"))
}

fn verify_path(
    module: &LirModule,
    function: &LirFunction,
    source: &InitialEmptyMarkersAnalysis<'_>,
    proofs: &[StationaryEmptyBirthProof],
    birth_index: usize,
    path_index: usize,
    variant: SumVariant,
) -> Result<StationaryEmptyMarker> {
    let proof = &proofs[birth_index];
    if !proof.problems.is_empty() {
        return Err(invalid("source trace is blocked"));
    }
    let prefix = proof
        .prefix
        .as_ref()
        .ok_or_else(|| invalid("source cut unavailable"))?;
    let final_source = proof
        .trace
        .as_ref()
        .and_then(|trace| trace.frames.last())
        .ok_or_else(|| invalid("source trace unavailable"))?;
    let births = source.source().source();
    let birth = &births.births()[birth_index];
    let frames = births.source().source();
    let semantic = frames.source();
    let mixed = semantic.source().source();
    let path = &semantic.paths()[path_index];
    let edge = &semantic.edges()[path.edge];
    let entry = function.entry_block.unwrap();
    if path.source_node != birth.node() || edge.original.source != entry {
        return Err(invalid("edge is not this initial source"));
    }
    let descriptor = birth
        .descriptor()
        .ok_or_else(|| invalid("complete descriptor unavailable"))?;
    let mut incoming = Vec::new();
    for (index, item) in semantic.edges().iter().enumerate() {
        if item.destination != edge.destination {
            continue;
        }
        if item.original.source != entry {
            return Err(invalid("later incoming edge needs loop/version proof"));
        }
        let incoming_path = incoming_paths(semantic, index, birth.node(), path.destination_node)?;
        let p = &semantic.paths()[incoming_path];
        for node in [Some(p.source_node), p.via_node, Some(p.destination_node)]
            .into_iter()
            .flatten()
        {
            if !mixed
                .carrier_context(node)
                .is_some_and(|context| carrier_context_equal(descriptor, context))
            {
                return Err(invalid("complete semantic context differs"));
            }
        }
        let row = frames
            .frame_for_edge(index)
            .ok_or_else(|| invalid("incoming canonical frame unavailable"))?;
        if row.original() != item.original || row.source_frame() != final_source {
            return Err(invalid("complete final source frame/original edge differs"));
        }
        marker_unchanged_cut(prefix, row.source_frame(), row.destination_frame())?;
        if function.ownership_provenance.edge_plans.iter().any(|plan| {
            (plan.edge == item.original || item.trampoline == Some(plan.edge.source))
                && !plan.actions.is_empty()
        }) {
            return Err(invalid("edge actions still need marker movement proof"));
        }
        let block = item.trampoline.unwrap_or(item.original.source);
        let mut trace = StationaryMarkerTrace {
            block,
            frames: vec![row.source_frame().clone()],
            steps: Vec::new(),
        };
        match item.trampoline {
            None => {
                if row.physical_check() != CarrierPhysicalFrameCheck::Direct || p.via_node.is_some()
                {
                    return Err(invalid("direct physical binding differs"));
                }
            }
            Some(block) => {
                if row.physical_check()
                    != CarrierPhysicalFrameCheck::ExistingOrdinaryTrampolineCheck
                    || p.via_node.is_none()
                {
                    return Err(invalid("strict ordinary physical proof unavailable"));
                }
                replay(
                    module,
                    function,
                    prefix,
                    &mut trace,
                    &function.blocks[block].instructions,
                )?;
            }
        }
        if trace.frames.last() != Some(row.destination_frame()) {
            return Err(invalid("complete physical output differs"));
        }
        incoming.push(StationaryIncomingProof {
            edge: index,
            path: incoming_path,
            trace,
        });
    }
    if incoming.is_empty() {
        return Err(invalid("no incoming proof"));
    }
    let source_tag = birth
        .tag()
        .ok_or_else(|| invalid("source tag unavailable"))?;
    if mixed.nodes()[birth.node()].members().first().copied() != Some(source_tag) {
        return Err(invalid("source tag differs"));
    }
    Ok(StationaryEmptyMarker {
        birth: birth_index,
        key: birth.key().unwrap(),
        variant,
        edge: path.edge,
        path: path_index,
        original: edge.original,
        source_tag,
        intermediate_tag: path.via_node.map(|n| mixed.nodes()[n].members()[0]),
        destination_tag: mixed.nodes()[path.destination_node].members()[0],
        incoming,
    })
}

fn parent_marker(
    source: &InitialEmptyMarkersAnalysis<'_>,
    marker: &StationaryEmptyMarker,
) -> Result<Option<usize>> {
    let mut found = None;
    for (index, parent) in source.markers().iter().enumerate() {
        if parent.birth() != marker.birth
            || parent.variant() != marker.variant
            || parent.original() != marker.original
        {
            continue;
        }
        if found.is_some()
            || parent.key() != marker.key
            || parent.path() != marker.path
            || parent.edge() != marker.edge
            || parent.source_tag() != marker.source_tag
            || parent.intermediate_tag() != marker.intermediate_tag
            || parent.destination_tag() != marker.destination_tag
        {
            return Err(invalid("parent marker identity/binding ambiguous"));
        }
        found = Some(index);
    }
    Ok(found)
}

pub fn analyze_stationary_empty_markers<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<StationaryEmptyMarkersAnalysis<'a>> {
    let source = analyze_initial_empty_markers(module, id)?;
    let function = &module.functions[id];
    let mut proofs = Vec::new();
    for birth in 0..source.source().source().births().len() {
        let mut proof = StationaryEmptyBirthProof {
            birth,
            prefix: None,
            trace: None,
            problems: Vec::new(),
        };
        if let Err(error) = birth_proof(module, function, &source, birth, &mut proof) {
            proof.problems.push(format!("{error:#}"));
        }
        proofs.push(proof);
    }
    let semantic = source.source().source().source().source().source();
    let mut attempts = Vec::new();
    let mut pending = Vec::new();
    for (birth, group) in source.source().source().births().iter().enumerate() {
        for (path, item) in semantic.paths().iter().enumerate() {
            if item.source_node != group.node() {
                continue;
            }
            for variant in [SumVariant::Left, SumVariant::Right] {
                let mut attempt = StationaryEmptyAttempt {
                    birth,
                    variant,
                    path,
                    receipt: None,
                    problems: Vec::new(),
                };
                let candidate =
                    match verify_path(module, function, &source, &proofs, birth, path, variant) {
                        Ok(marker) => Some(marker),
                        Err(error) => {
                            attempt.problems.push(format!("{error:#}"));
                            None
                        }
                    };
                attempts.push(attempt);
                pending.push(candidate);
            }
        }
    }
    for a in 0..attempts.len() {
        for b in 0..a {
            if attempts[a].birth == attempts[b].birth
                && attempts[a].variant == attempts[b].variant
                && semantic.edges()[semantic.paths()[attempts[a].path].edge].original
                    == semantic.edges()[semantic.paths()[attempts[b].path].edge].original
            {
                attempts[a]
                    .problems
                    .push("duplicate stationary marker identity".into());
                attempts[b]
                    .problems
                    .push("duplicate stationary marker identity".into());
            }
        }
    }
    let mut markers = Vec::new();
    for (attempt, candidate) in attempts.iter_mut().zip(pending) {
        if !attempt.problems.is_empty() {
            continue;
        }
        let Some(marker) = candidate else {
            continue;
        };
        match parent_marker(&source, &marker) {
            Ok(Some(index)) => attempt.receipt = Some(StationaryMarkerReference::Parent(index)),
            Ok(None) => {
                attempt.receipt = Some(StationaryMarkerReference::New(markers.len()));
                markers.push(marker);
            }
            Err(error) => attempt.problems.push(format!("{error:#}")),
        }
    }
    Ok(StationaryEmptyMarkersAnalysis {
        source,
        births: proofs,
        attempts,
        markers,
    })
}

#[cfg(test)]
mod tests {
    // PROPOSED / NOT RUN: frame equations and ordinary nongroup prerequisites,
    // not full valid-LIR managed/owning marker or runtime qualification.
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::ids::StackEnvironmentSlot;
    use crate::lir::inst::Terminator;
    use crate::lir::types::{AbiResult, AbiSignature, ResultOwnership};
    use crate::pcg::arena::SourceAnchor;
    fn full() -> CfgOwnershipFrame {
        let mut frame = CfgOwnershipFrame::default();
        let inst = InstId::from_u32(0);
        frame.acquire(inst, OwnershipAtomId::from_u32(1)).unwrap();
        frame
            .acquire_obligation(
                inst,
                CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(2)),
            )
            .unwrap();
        frame
    }
    #[test]
    fn p3b2b11_append_keeps_earlier_empty_cut_before_new_ordinary_owner() {
        let before = full();
        let prefix = before.clone();
        let mut after = before.clone();
        after
            .acquire(InstId::from_u32(0), OwnershipAtomId::from_u32(3))
            .unwrap();
        assert_eq!(
            check_append(&prefix, &before, &after).unwrap(),
            vec![OwnershipAtomId::from_u32(3)]
        );
        assert_eq!(prefix.acquisition_order.len(), 2);
    }
    #[test]
    fn p3b2b11_same_owner_set_reordered_is_not_stationary_transport() {
        let before = full();
        let mut after = before.clone();
        after.acquisition_order.swap(0, 1);
        assert!(
            check_append(&CfgOwnershipFrame::default(), &before, &after)
                .unwrap_err()
                .to_string()
                .contains("remove, rename or commute")
        );
    }
    #[test]
    fn p3b2b11_consume_and_reacquire_same_local_atom_cannot_impersonate_append() {
        let before = full();
        let mut after = before.clone();
        after
            .consume(InstId::from_u32(0), OwnershipAtomId::from_u32(1))
            .unwrap();
        after
            .acquire(InstId::from_u32(0), OwnershipAtomId::from_u32(1))
            .unwrap();
        assert!(
            check_append(&CfgOwnershipFrame::default(), &before, &after)
                .unwrap_err()
                .to_string()
                .contains("remove, rename or commute")
        );
    }
    #[test]
    fn p3b2b11_new_stack_obligation_needs_its_own_cut_proof() {
        let before = full();
        let mut after = before.clone();
        after
            .acquire_obligation(
                InstId::from_u32(0),
                CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(3)),
            )
            .unwrap();
        assert!(
            check_append(&CfgOwnershipFrame::default(), &before, &after)
                .unwrap_err()
                .to_string()
                .contains("new non-owner obligation")
        );
    }
    fn ordinary() -> (
        LirModule,
        LirFunctionId,
        BlockId,
        InstId,
        LirFunctionId,
        InstId,
    ) {
        // Real nonsum module; old validator prerequisite, no group capability.
        let mut module = LirModule::new();
        let rep = module.representations.builtins.machine_i64;
        let abi = AbiSignature {
            params: smallvec::smallvec![],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: rep,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
        };
        let mut target = LirFunction::new_runtime_shim(
            "stationary_scalar".into(),
            abi.clone(),
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut target);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let value = b.append_instruction(
            block,
            Instruction::IConst { value: 17 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let constant = b.function().blocks[block].instructions[0];
        b.terminate(
            block,
            Terminator::Return {
                values: smallvec::smallvec![value],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let target = module.functions.push(target);
        let mut caller =
            LirFunction::new_runtime_shim("stationary_caller".into(), abi, SourceAnchor::default());
        let mut b = LirFunctionBuilder::new(&mut caller);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let value = b.append_instruction(
            block,
            Instruction::CallStatic {
                function: target,
                args: smallvec::smallvec![],
            },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let call = b.function().blocks[block].instructions[0];
        b.terminate(
            block,
            Terminator::Return {
                values: smallvec::smallvec![value],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let id = module.functions.push(caller);
        super::super::OwnershipValidator::validate(&module).unwrap();
        (module, id, block, call, target, constant)
    }
    #[test]
    fn p3b2b11_real_zeroarg_nongroup_call_replays_complete_old_publication() {
        let (module, id, block, call, _, _) = ordinary();
        let frame = CfgOwnershipFrame::default();
        let (after, kind, appended) =
            advance(&module, &module.functions[id], block, call, &frame, &frame).unwrap();
        assert!(after == frame);
        assert_eq!(kind, StationaryMarkerStepKind::ZeroArgumentStaticCall);
        assert!(appended.is_empty());
    }
    #[test]
    fn p3b2b11_real_ordinary_constant_replays_without_touching_frame() {
        let (module, _, _, _, target, constant) = ordinary();
        let function = &module.functions[target];
        let frame = CfgOwnershipFrame::default();
        let (after, kind, appended) = advance(
            &module,
            function,
            function.entry_block.unwrap(),
            constant,
            &frame,
            &frame,
        )
        .unwrap();
        assert!(after == frame);
        assert_eq!(kind, StationaryMarkerStepKind::Constant);
        assert!(appended.is_empty());
    }
    #[test]
    fn p3b2b11_duplicate_instruction_attachment_is_specific_component_hold() {
        let (mut module, id, block, call, _, _) = ordinary();
        module.functions[id].blocks[block].instructions.push(call);
        let frame = CfgOwnershipFrame::default();
        let error = advance(&module, &module.functions[id], block, call, &frame, &frame)
            .err()
            .unwrap();
        assert!(error.to_string().contains("not attached exactly once"));
    }
    #[test]
    fn p3b2b11_stale_result_definition_is_not_a_publication_step() {
        let (mut module, id, block, call, _, _) = ordinary();
        let result = module.functions[id].instructions[call].results[0];
        module.functions[id].values[result].definition =
            ValueDefinition::BlockParameter { block, index: 0 };
        let frame = CfgOwnershipFrame::default();
        let error = advance(&module, &module.functions[id], block, call, &frame, &frame)
            .err()
            .unwrap();
        assert!(
            error
                .to_string()
                .contains("actual result SSA definition differs")
        );
    }
    #[test]
    fn p3b2b11_call_arguments_are_blocked_before_group_use_can_be_inferred() {
        let (mut module, id, block, call, _, _) = ordinary();
        let value = module.functions[id].instructions[call].results[0];
        let Instruction::CallStatic { args, .. } =
            &mut module.functions[id].instructions[call].operation
        else {
            unreachable!()
        };
        args.push(value);
        let frame = CfgOwnershipFrame::default();
        let error = advance(&module, &module.functions[id], block, call, &frame, &frame)
            .err()
            .unwrap();
        assert!(error.to_string().contains("group-use/transfer proof"));
    }
}
