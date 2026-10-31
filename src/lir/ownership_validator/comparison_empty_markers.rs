//! PROPOSED: initial all-empty cuts through checked ordinary-I64 comparisons.
//! Bool results grant no scalar/refinement receipt; group use/transport/custody stay held.
use super::initial_empty_markers::{
    marker_empty_members, marker_publication_prefix, marker_unchanged_cut,
};
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CarrierPhysicalFrameCheck, CfgOwnershipFrame, CleanupObligation, InitialEmptyMarkersAnalysis,
    PlanAuthority, PreludeEmptyMarkersAnalysis, SemanticCarrierEdgesAnalysis, SourceBirthKey,
    SourceBirthSite, SourceBirthSnapshot, SourcePartitionCandidateState, SumGroupAbi,
    acquire_owned_results, analyze_prelude_empty_markers, apply_instruction_ownership_under,
    entry_ownership_frame, owned_local_value_atom, transfer_consumed_call_arguments,
    verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BlockId, InstId, LirFunctionId, OwnershipAtomId, ValueId};
use crate::lir::inst::{Instruction, SumVariant};
use crate::lir::module::LirModule;
use crate::lir::provenance::{CfgEdgeId, CleanupAction};
use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership};
use anyhow::{Result, anyhow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonMarkerStepKind {
    Constant,
    WrappingAdd,
    Comparison,
    ZeroArgumentStaticCall,
    FreshScalarStaticCall,
}
pub struct ComparisonMarkerStep {
    instruction: InstId,
    before: usize,
    after: usize,
    kind: ComparisonMarkerStepKind,
    appended_owners: Vec<OwnershipAtomId>,
}
impl ComparisonMarkerStep {
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn before(&self) -> usize {
        self.before
    }
    pub fn after(&self) -> usize {
        self.after
    }
    pub fn kind(&self) -> ComparisonMarkerStepKind {
        self.kind
    }
    pub fn appended_owners(&self) -> &[OwnershipAtomId] {
        &self.appended_owners
    }
}
pub struct ComparisonMarkerTrace {
    block: BlockId,
    frames: Vec<CfgOwnershipFrame>,
    steps: Vec<ComparisonMarkerStep>,
    fresh_scalars: Vec<ValueId>,
}
impl ComparisonMarkerTrace {
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn fresh_scalars(&self) -> &[ValueId] {
        &self.fresh_scalars
    }
    pub fn steps(&self) -> &[ComparisonMarkerStep] {
        &self.steps
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn cleanup(&self, index: usize) -> Option<Vec<CleanupAction>> {
        self.frames.get(index).map(|frame| frame.cleanup_actions())
    }
}
pub struct ComparisonEmptyBirthProof {
    birth: usize,
    prefix: Option<CfgOwnershipFrame>,
    trace: Option<ComparisonMarkerTrace>,
    problems: Vec<String>,
    prelude: Option<ComparisonMarkerTrace>,
    prelude_complete: bool,
    seed_problems: Vec<String>,
}
impl ComparisonEmptyBirthProof {
    pub fn prelude(&self) -> Option<&ComparisonMarkerTrace> {
        self.prelude.as_ref()
    }
    pub fn prelude_complete(&self) -> bool {
        self.prelude_complete
    }
    pub fn seed_problems(&self) -> &[String] {
        &self.seed_problems
    }
    pub fn seed_count(&self) -> usize {
        if self.prelude_complete {
            self.prelude.as_ref().map_or(0, |t| t.fresh_scalars.len())
        } else {
            0
        }
    }
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn position(&self) -> Option<usize> {
        self.prefix
            .as_ref()
            .map(|frame| frame.acquisition_order.len())
    }
    pub fn trace(&self) -> Option<&ComparisonMarkerTrace> {
        self.trace.as_ref()
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct ComparisonIncomingProof {
    edge: usize,
    path: usize,
    trace: ComparisonMarkerTrace,
}
impl ComparisonIncomingProof {
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn trace(&self) -> &ComparisonMarkerTrace {
        &self.trace
    }
}
pub struct ComparisonEmptyMarker {
    birth: usize,
    key: SourceBirthKey,
    variant: SumVariant,
    edge: usize,
    path: usize,
    original: CfgEdgeId,
    source_tag: ValueId,
    intermediate_tag: Option<ValueId>,
    destination_tag: ValueId,
    incoming: Vec<ComparisonIncomingProof>,
}
impl ComparisonEmptyMarker {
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
    pub fn incoming(&self) -> &[ComparisonIncomingProof] {
        &self.incoming
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonMarkerReference {
    InitialParent(usize),
    StationaryParent(usize),
    ScalarParent(usize),
    PreludeParent(usize),
    New(usize),
}
pub struct ComparisonEmptyAttempt {
    birth: usize,
    variant: SumVariant,
    path: usize,
    receipt: Option<ComparisonMarkerReference>,
    problems: Vec<String>,
}
impl ComparisonEmptyAttempt {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn receipt(&self) -> Option<ComparisonMarkerReference> {
        self.receipt
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct ComparisonEmptyMarkersAnalysis<'a> {
    source: PreludeEmptyMarkersAnalysis<'a>,
    tracked_members: Vec<ValueId>,
    births: Vec<ComparisonEmptyBirthProof>,
    attempts: Vec<ComparisonEmptyAttempt>,
    markers: Vec<ComparisonEmptyMarker>,
}
impl<'a> ComparisonEmptyMarkersAnalysis<'a> {
    pub fn source(&self) -> &PreludeEmptyMarkersAnalysis<'a> {
        &self.source
    }
    pub fn tracked_members(&self) -> &[ValueId] {
        &self.tracked_members
    }
    pub fn births(&self) -> &[ComparisonEmptyBirthProof] {
        &self.births
    }
    pub fn attempts(&self) -> &[ComparisonEmptyAttempt] {
        &self.attempts
    }
    /// Newly proved receipts only. Unchanged parent markers are referenced,
    /// never minted a second time; see attempt.receipt().
    pub fn markers(&self) -> &[ComparisonEmptyMarker] {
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
    anyhow!("P3B2B14ComparisonEmptyMarker: {reason}")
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

fn ordinary_scalar(module: &LirModule, function: &LirFunction, value: ValueId) -> Result<bool> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| invalid("scalar value unavailable"))?;
    Ok(data.lir_type == LirType::I64
        && data.representation == module.representations.builtins.machine_i64
        && matches!(data.ownership, ValueOwnership::Trivial)
        && owned_local_value_atom(module, function, value)?.is_none())
}
fn fresh_operand(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
    available: &[ValueId],
    tracked: &[ValueId],
) -> Result<()> {
    if tracked.contains(&value) {
        return Err(invalid(
            "tracked group member is not a scalar operand witness",
        ));
    }
    if !available.contains(&value) {
        return Err(invalid(
            "operand has no earlier fresh scalar receipt in this trace",
        ));
    }
    if !ordinary_scalar(module, function, value)? {
        return Err(invalid(
            "operand is not an ordinary trivial machine-I64 scalar",
        ));
    }
    Ok(())
}

fn advance(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    prefix: &CfgOwnershipFrame,
    before: &CfgOwnershipFrame,
    available: &[ValueId],
    tracked: &[ValueId],
) -> Result<(
    CfgOwnershipFrame,
    ComparisonMarkerStepKind,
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
            ComparisonMarkerStepKind::Constant
        }
        Instruction::IAddWrapping { lhs, rhs } => {
            fresh_operand(module, function, *lhs, available, tracked)?;
            fresh_operand(module, function, *rhs, available, tracked)?;
            if data.results.len() != 1 || !ordinary_scalar(module, function, data.results[0])? {
                return Err(invalid(
                    "wrapping addition result is not one ordinary scalar",
                ));
            }
            ComparisonMarkerStepKind::WrappingAdd
        }
        Instruction::ICmp { lhs, rhs, .. } => {
            // SOURCE: native preflight accepts I64 operands and Bool result;
            // only earlier private ordinary-scalar receipts can supply them.
            fresh_operand(module, function, *lhs, available, tracked)?;
            fresh_operand(module, function, *rhs, available, tracked)?;
            if data.results.len() != 1 {
                return Err(invalid("comparison result arity differs"));
            }
            let result = data.results[0];
            let value = &function.values[result];
            if tracked.contains(&result)
                || value.lir_type != LirType::Bool
                || value.representation != module.representations.builtins.boolean
                || !matches!(value.ownership, ValueOwnership::Trivial)
                || owned_local_value_atom(module, function, result)?.is_some()
            {
                return Err(invalid(
                    "comparison result is not one ordinary non-owner Bool",
                ));
            }
            ComparisonMarkerStepKind::Comparison
        }
        Instruction::CallStatic {
            function: target,
            args,
        } => {
            let target = module
                .functions
                .get(*target)
                .ok_or_else(|| invalid("static target unavailable"))?;
            let abi = verified_sum_group_abi(module, SumGroupAbi::Function(target))
                .ok_or_else(|| invalid("static ABI is not checked"))?;
            if args.len() != abi.params.len()
                || !abi.sum_groups.is_empty()
                || data.results.len() != abi.returns.len()
            {
                return Err(invalid("call is not a complete nongroup ABI"));
            }
            for (&value, parameter) in args.iter().zip(&abi.params) {
                fresh_operand(module, function, value, available, tracked)?;
                if parameter.ty != LirType::I64
                    || parameter.representation != module.representations.builtins.machine_i64
                    || parameter.role != AbiParameterRole::User
                    || parameter.ownership != ParameterOwnership::Trivial
                {
                    return Err(invalid(
                        "call parameter is not ordinary trivial user machine-I64",
                    ));
                }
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
            if args.is_empty() {
                ComparisonMarkerStepKind::ZeroArgumentStaticCall
            } else {
                ComparisonMarkerStepKind::FreshScalarStaticCall
            }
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
    if matches!(
        kind,
        ComparisonMarkerStepKind::Constant
            | ComparisonMarkerStepKind::WrappingAdd
            | ComparisonMarkerStepKind::Comparison
    ) {
        if before != &after {
            return Err(invalid(
                "scalar computation changed the complete residual frame",
            ));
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
            return Err(invalid("scalar call changed the pre-publication input"));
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
    trace: &mut ComparisonMarkerTrace,
    instructions: &[InstId],
    tracked: &[ValueId],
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
            &trace.fresh_scalars,
            tracked,
        )?;
        let next = trace.frames.len();
        trace.frames.push(after);
        trace.steps.push(ComparisonMarkerStep {
            instruction,
            before,
            after: next,
            kind,
            appended_owners,
        });
        // PROPOSED: Only successful actual steps publish private scalar operand receipts.
        for &value in &function.instructions[instruction].results {
            if !tracked.contains(&value) && ordinary_scalar(module, function, value)? {
                if trace.fresh_scalars.contains(&value) {
                    return Err(invalid("duplicate fresh scalar result identity"));
                }
                trace.fresh_scalars.push(value);
            }
        }
    }
    Ok(())
}

fn seed_prelude(
    module: &LirModule,
    function: &LirFunction,
    entry: BlockId,
    source_index: usize,
    snapshot: &SourceBirthSnapshot,
    out: &mut ComparisonEmptyBirthProof,
    tracked: &[ValueId],
) -> Result<Vec<ValueId>> {
    let initial = entry_ownership_frame(function, entry)?;
    out.prelude = Some(ComparisonMarkerTrace {
        block: entry,
        frames: vec![initial.clone()],
        steps: Vec::new(),
        fresh_scalars: Vec::new(),
    });
    replay(
        module,
        function,
        &initial,
        out.prelude.as_mut().unwrap(),
        &function.blocks[entry].instructions[..source_index],
        tracked,
    )?;
    let before = out.prelude.as_ref().unwrap().frames.last().unwrap();
    let instruction = function.blocks[entry].instructions[source_index];
    let data = &function.instructions[instruction];
    let occurrences = function
        .blocks
        .iter()
        .map(|(_, b)| b.instructions.iter().filter(|i| **i == instruction).count())
        .sum::<usize>();
    if occurrences != 1 {
        return Err(invalid("source call attachment is not unique"));
    }
    for (index, value) in data.results.iter().enumerate() {
        let index = u16::try_from(index)
            .map_err(|_| invalid("source result exceeds existing SSA ordinal representation"))?;
        if function.values.get(*value).is_none_or(|v| {
            v.definition != (ValueDefinition::InstructionResult { instruction, index })
        }) {
            return Err(invalid("source call result SSA differs"));
        }
    }
    let after = apply_instruction_ownership_under(
        module,
        function,
        entry,
        instruction,
        before,
        PlanAuthority::of(module),
    )?;
    if &after != snapshot.after_frame() {
        return Err(invalid(
            "prelude does not reach actual source publication frame",
        ));
    }
    let mut input = before.clone();
    transfer_consumed_call_arguments(
        module,
        function,
        entry,
        instruction,
        &data.operation,
        &mut input,
    )?;
    if &input != snapshot.publication_input_frame() {
        return Err(invalid("actual source consumption input differs"));
    }
    acquire_owned_results(module, function, instruction, &data.results, &mut input)?;
    if input != after {
        return Err(invalid("actual source all-result publication differs"));
    }
    Ok(out.prelude.as_ref().unwrap().fresh_scalars.clone())
}

fn birth_proof(
    module: &LirModule,
    function: &LirFunction,
    source: &InitialEmptyMarkersAnalysis<'_>,
    index: usize,
    out: &mut ComparisonEmptyBirthProof,
    tracked: &[ValueId],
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
    let seeds = match site {
        SourceBirthSite::Entry => Vec::new(),
        SourceBirthSite::Call { .. } => {
            match seed_prelude(module, function, entry, start - 1, snapshot, out, tracked) {
                Ok(seeds) => {
                    out.prelude_complete = true;
                    seeds
                }
                Err(error) => {
                    out.seed_problems.push(format!("{error:#}"));
                    Vec::new()
                }
            }
        }
    };
    // PROPOSED: Only a COMPLETE prelude supplies seeds. Failed partial evidence supplies none.
    // PROPOSED: Empty-seed fallback preserves independent suffix and parent proofs.
    out.trace = Some(ComparisonMarkerTrace {
        block: entry,
        frames: vec![snapshot.after_frame().clone()],
        steps: Vec::new(),
        fresh_scalars: seeds,
    });
    replay(
        module,
        function,
        out.prefix.as_ref().unwrap(),
        out.trace.as_mut().unwrap(),
        &function.blocks[entry].instructions[start..],
        tracked,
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
    proofs: &[ComparisonEmptyBirthProof],
    birth_index: usize,
    path_index: usize,
    variant: SumVariant,
    tracked: &[ValueId],
) -> Result<ComparisonEmptyMarker> {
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
        let mut trace = ComparisonMarkerTrace {
            block,
            frames: vec![row.source_frame().clone()],
            steps: Vec::new(),
            fresh_scalars: Vec::new(),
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
                    tracked,
                )?;
            }
        }
        if trace.frames.last() != Some(row.destination_frame()) {
            return Err(invalid("complete physical output differs"));
        }
        incoming.push(ComparisonIncomingProof {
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
    Ok(ComparisonEmptyMarker {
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
    source: &PreludeEmptyMarkersAnalysis<'_>,
    marker: &ComparisonEmptyMarker,
) -> Result<Option<ComparisonMarkerReference>> {
    let mut found = None;
    // SOURCE: All four ancestor tables hold NEW receipts only, so exactly one match overall.
    for (index, parent) in source
        .source()
        .source()
        .source()
        .markers()
        .iter()
        .enumerate()
    {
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
            return Err(invalid("ancestor marker identity/binding ambiguous"));
        }
        found = Some(ComparisonMarkerReference::InitialParent(index));
    }
    for (index, parent) in source.source().source().markers().iter().enumerate() {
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
            return Err(invalid("ancestor marker identity/binding ambiguous"));
        }
        found = Some(ComparisonMarkerReference::StationaryParent(index));
    }
    for (index, parent) in source.source().markers().iter().enumerate() {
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
            return Err(invalid("ancestor marker identity/binding ambiguous"));
        }
        found = Some(ComparisonMarkerReference::ScalarParent(index));
    }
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
            return Err(invalid("ancestor marker identity/binding ambiguous"));
        }
        found = Some(ComparisonMarkerReference::PreludeParent(index));
    }
    Ok(found)
}

pub fn analyze_comparison_empty_markers<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<ComparisonEmptyMarkersAnalysis<'a>> {
    let parent = analyze_prelude_empty_markers(module, id)?;
    let source = parent.source().source().source();
    let function = &module.functions[id];
    let mut proofs = Vec::new();
    let mut tracked = Vec::new();
    for node in source
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .nodes()
    {
        tracked.extend_from_slice(node.members());
    }
    for birth in 0..source.source().source().births().len() {
        let mut proof = ComparisonEmptyBirthProof {
            birth,
            prefix: None,
            trace: None,
            problems: Vec::new(),
            prelude: None,
            prelude_complete: false,
            seed_problems: Vec::new(),
        };
        if let Err(error) = birth_proof(module, function, source, birth, &mut proof, &tracked) {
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
                let mut attempt = ComparisonEmptyAttempt {
                    birth,
                    variant,
                    path,
                    receipt: None,
                    problems: Vec::new(),
                };
                let candidate = match verify_path(
                    module, function, source, &proofs, birth, path, variant, &tracked,
                ) {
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
                    .push("duplicate scalar marker identity".into());
                attempts[b]
                    .problems
                    .push("duplicate scalar marker identity".into());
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
        match parent_marker(&parent, &marker) {
            Ok(Some(reference)) => attempt.receipt = Some(reference),
            Ok(None) => {
                attempt.receipt = Some(ComparisonMarkerReference::New(markers.len()));
                markers.push(marker);
            }
            Err(error) => attempt.problems.push(format!("{error:#}")),
        }
    }
    Ok(ComparisonEmptyMarkersAnalysis {
        source: parent,
        tracked_members: tracked,
        births: proofs,
        attempts,
        markers,
    })
}
