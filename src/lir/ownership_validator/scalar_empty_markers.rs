//! PROPOSED: initial all-empty cuts with source-bound fresh scalar operands.
//! Source-group use/transfer, loop versions, edge actions and custody stay held.
use super::initial_empty_markers::{
    marker_empty_members, marker_publication_prefix, marker_unchanged_cut,
};
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CarrierPhysicalFrameCheck, CfgOwnershipFrame, CleanupObligation, InitialEmptyMarkersAnalysis,
    PlanAuthority, SemanticCarrierEdgesAnalysis, SourceBirthKey, SourceBirthSite,
    SourcePartitionCandidateState, StationaryEmptyMarkersAnalysis, SumGroupAbi,
    acquire_owned_results, analyze_stationary_empty_markers, apply_instruction_ownership_under,
    owned_local_value_atom, transfer_consumed_call_arguments, verified_sum_group_abi,
};
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BlockId, InstId, LirFunctionId, OwnershipAtomId, ValueId};
use crate::lir::inst::{Instruction, SumVariant};
use crate::lir::module::LirModule;
use crate::lir::provenance::{CfgEdgeId, CleanupAction};
use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership};
use anyhow::{Result, anyhow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarMarkerStepKind {
    Constant,
    WrappingAdd,
    ZeroArgumentStaticCall,
    FreshScalarStaticCall,
}
pub struct ScalarMarkerStep {
    instruction: InstId,
    before: usize,
    after: usize,
    kind: ScalarMarkerStepKind,
    appended_owners: Vec<OwnershipAtomId>,
}
impl ScalarMarkerStep {
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn before(&self) -> usize {
        self.before
    }
    pub fn after(&self) -> usize {
        self.after
    }
    pub fn kind(&self) -> ScalarMarkerStepKind {
        self.kind
    }
    pub fn appended_owners(&self) -> &[OwnershipAtomId] {
        &self.appended_owners
    }
}
pub struct ScalarMarkerTrace {
    block: BlockId,
    frames: Vec<CfgOwnershipFrame>,
    steps: Vec<ScalarMarkerStep>,
    fresh_scalars: Vec<ValueId>,
}
impl ScalarMarkerTrace {
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn fresh_scalars(&self) -> &[ValueId] {
        &self.fresh_scalars
    }
    pub fn steps(&self) -> &[ScalarMarkerStep] {
        &self.steps
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn cleanup(&self, index: usize) -> Option<Vec<CleanupAction>> {
        self.frames.get(index).map(|frame| frame.cleanup_actions())
    }
}
pub struct ScalarEmptyBirthProof {
    birth: usize,
    prefix: Option<CfgOwnershipFrame>,
    trace: Option<ScalarMarkerTrace>,
    problems: Vec<String>,
}
impl ScalarEmptyBirthProof {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn position(&self) -> Option<usize> {
        self.prefix
            .as_ref()
            .map(|frame| frame.acquisition_order.len())
    }
    pub fn trace(&self) -> Option<&ScalarMarkerTrace> {
        self.trace.as_ref()
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct ScalarIncomingProof {
    edge: usize,
    path: usize,
    trace: ScalarMarkerTrace,
}
impl ScalarIncomingProof {
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn trace(&self) -> &ScalarMarkerTrace {
        &self.trace
    }
}
pub struct ScalarEmptyMarker {
    birth: usize,
    key: SourceBirthKey,
    variant: SumVariant,
    edge: usize,
    path: usize,
    original: CfgEdgeId,
    source_tag: ValueId,
    intermediate_tag: Option<ValueId>,
    destination_tag: ValueId,
    incoming: Vec<ScalarIncomingProof>,
}
impl ScalarEmptyMarker {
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
    pub fn incoming(&self) -> &[ScalarIncomingProof] {
        &self.incoming
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarMarkerReference {
    InitialParent(usize),
    StationaryParent(usize),
    New(usize),
}
pub struct ScalarEmptyAttempt {
    birth: usize,
    variant: SumVariant,
    path: usize,
    receipt: Option<ScalarMarkerReference>,
    problems: Vec<String>,
}
impl ScalarEmptyAttempt {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn receipt(&self) -> Option<ScalarMarkerReference> {
        self.receipt
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct ScalarEmptyMarkersAnalysis<'a> {
    source: StationaryEmptyMarkersAnalysis<'a>,
    tracked_members: Vec<ValueId>,
    births: Vec<ScalarEmptyBirthProof>,
    attempts: Vec<ScalarEmptyAttempt>,
    markers: Vec<ScalarEmptyMarker>,
}
impl<'a> ScalarEmptyMarkersAnalysis<'a> {
    pub fn source(&self) -> &StationaryEmptyMarkersAnalysis<'a> {
        &self.source
    }
    pub fn tracked_members(&self) -> &[ValueId] {
        &self.tracked_members
    }
    pub fn births(&self) -> &[ScalarEmptyBirthProof] {
        &self.births
    }
    pub fn attempts(&self) -> &[ScalarEmptyAttempt] {
        &self.attempts
    }
    /// Newly proved receipts only. Unchanged parent markers are referenced,
    /// never minted a second time; see attempt.receipt().
    pub fn markers(&self) -> &[ScalarEmptyMarker] {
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
    anyhow!("P3B2B12ScalarEmptyMarker: {reason}")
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
    ScalarMarkerStepKind,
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
            ScalarMarkerStepKind::Constant
        }
        Instruction::IAddWrapping { lhs, rhs } => {
            fresh_operand(module, function, *lhs, available, tracked)?;
            fresh_operand(module, function, *rhs, available, tracked)?;
            if data.results.len() != 1 || !ordinary_scalar(module, function, data.results[0])? {
                return Err(invalid(
                    "wrapping addition result is not one ordinary scalar",
                ));
            }
            ScalarMarkerStepKind::WrappingAdd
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
                ScalarMarkerStepKind::ZeroArgumentStaticCall
            } else {
                ScalarMarkerStepKind::FreshScalarStaticCall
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
        ScalarMarkerStepKind::Constant | ScalarMarkerStepKind::WrappingAdd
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
    trace: &mut ScalarMarkerTrace,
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
        trace.steps.push(ScalarMarkerStep {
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

fn birth_proof(
    module: &LirModule,
    function: &LirFunction,
    source: &InitialEmptyMarkersAnalysis<'_>,
    index: usize,
    out: &mut ScalarEmptyBirthProof,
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
    out.trace = Some(ScalarMarkerTrace {
        block: entry,
        frames: vec![snapshot.after_frame().clone()],
        steps: Vec::new(),
        fresh_scalars: Vec::new(),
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
    proofs: &[ScalarEmptyBirthProof],
    birth_index: usize,
    path_index: usize,
    variant: SumVariant,
    tracked: &[ValueId],
) -> Result<ScalarEmptyMarker> {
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
        let mut trace = ScalarMarkerTrace {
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
        incoming.push(ScalarIncomingProof {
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
    Ok(ScalarEmptyMarker {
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
    source: &StationaryEmptyMarkersAnalysis<'_>,
    marker: &ScalarEmptyMarker,
) -> Result<Option<ScalarMarkerReference>> {
    let mut found = None;
    // SOURCE: Both ancestor tables hold NEW receipts only, so exactly one match overall.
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
        found = Some(ScalarMarkerReference::InitialParent(index));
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
        found = Some(ScalarMarkerReference::StationaryParent(index));
    }
    Ok(found)
}

pub fn analyze_scalar_empty_markers<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<ScalarEmptyMarkersAnalysis<'a>> {
    let parent = analyze_stationary_empty_markers(module, id)?;
    let source = parent.source();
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
        let mut proof = ScalarEmptyBirthProof {
            birth,
            prefix: None,
            trace: None,
            problems: Vec::new(),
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
                let mut attempt = ScalarEmptyAttempt {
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
                attempt.receipt = Some(ScalarMarkerReference::New(markers.len()));
                markers.push(marker);
            }
            Err(error) => attempt.problems.push(format!("{error:#}")),
        }
    }
    Ok(ScalarEmptyMarkersAnalysis {
        source: parent,
        tracked_members: tracked,
        births: proofs,
        attempts,
        markers,
    })
}

#[cfg(test)]
mod tests {
    // PROPOSED / NOT RUN: ordinary prerequisites and synthetic frame/lineage checks.
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::ids::StackEnvironmentSlot;
    use crate::lir::inst::Terminator;
    use crate::lir::types::{AbiParameter, AbiResult, AbiSignature, ResultOwnership};
    use crate::pcg::arena::SourceAnchor;
    fn ordinary() -> (LirModule, LirFunctionId, BlockId) {
        let mut module = LirModule::new();
        let rep = module.representations.builtins.machine_i64;
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::I64,
                representation: rep,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial
            }],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: rep,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
        };
        let mut target = LirFunction::new_runtime_shim(
            "scalar.identity".into(),
            abi.clone(),
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut target);
        let entry = b.create_block();
        b.set_entry_block(entry).unwrap();
        let value = b.append_block_parameter(entry, rep, LirType::I64, SourceAnchor::default());
        b.terminate(
            entry,
            Terminator::Return {
                values: smallvec::smallvec![value],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let target = module.functions.push(target);
        let mut caller_abi = abi;
        caller_abi.params.clear();
        let mut caller = LirFunction::new_runtime_shim(
            "scalar.caller".into(),
            caller_abi,
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut caller);
        let entry = b.create_block();
        b.set_entry_block(entry).unwrap();
        let x = b.append_instruction(
            entry,
            Instruction::IConst { value: 2 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let y = b.append_instruction(
            entry,
            Instruction::IConst { value: 3 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let z = b.append_instruction(
            entry,
            Instruction::IAddWrapping { lhs: x, rhs: y },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let result = b.append_instruction(
            entry,
            Instruction::CallStatic {
                function: target,
                args: smallvec::smallvec![z],
            },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        b.terminate(
            entry,
            Terminator::Return {
                values: smallvec::smallvec![result],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let id = module.functions.push(caller);
        super::super::OwnershipValidator::validate(&module).unwrap();
        (module, id, entry)
    }
    fn trace(block: BlockId, frame: CfgOwnershipFrame) -> ScalarMarkerTrace {
        ScalarMarkerTrace {
            block,
            frames: vec![frame],
            steps: Vec::new(),
            fresh_scalars: Vec::new(),
        }
    }
    #[test]
    fn p3b2b12_real_ordinary_scalar_trace_records_only_successful_results() {
        let (module, id, block) = ordinary();
        let f = &module.functions[id];
        let prefix = CfgOwnershipFrame::default();
        let mut t = trace(block, prefix.clone());
        replay(
            &module,
            f,
            &prefix,
            &mut t,
            &f.blocks[block].instructions,
            &[],
        )
        .unwrap();
        assert_eq!(t.steps.len(), 4);
        assert_eq!(t.fresh_scalars.len(), 4);
        assert_eq!(t.frames.len(), 5);
        assert_eq!(t.steps[2].kind(), ScalarMarkerStepKind::WrappingAdd);
        assert_eq!(
            t.steps[3].kind(),
            ScalarMarkerStepKind::FreshScalarStaticCall
        );
        assert!(t.frames.iter().all(|frame| frame == &prefix));
    }
    #[test]
    fn p3b2b12_synthetic_heterogeneous_prefix_survives_actual_scalar_operations() {
        let (module, id, block) = ordinary();
        let f = &module.functions[id];
        let mut prefix = CfgOwnershipFrame::default();
        let inst = f.blocks[block].instructions[0];
        prefix.acquire(inst, OwnershipAtomId::from_u32(10)).unwrap();
        prefix
            .acquire_obligation(
                inst,
                CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(11)),
            )
            .unwrap();
        let mut t = trace(block, prefix.clone());
        replay(
            &module,
            f,
            &prefix,
            &mut t,
            &f.blocks[block].instructions,
            &[],
        )
        .unwrap();
        assert!(t.frames.iter().all(|frame| frame == &prefix));
        assert!(t.steps.iter().all(|step| step.appended_owners().is_empty()));
    }
    #[test]
    fn p3b2b12_trace_cannot_use_future_result_or_unproved_parameter() {
        let (module, id, block) = ordinary();
        let f = &module.functions[id];
        let prefix = CfgOwnershipFrame::default();
        let mut t = trace(block, prefix.clone());
        let error = replay(
            &module,
            f,
            &prefix,
            &mut t,
            &f.blocks[block].instructions[2..],
            &[],
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("no earlier fresh scalar receipt")
        );
        assert!(t.steps.is_empty() && t.fresh_scalars.is_empty());
    }
    #[test]
    fn p3b2b12_tracked_member_is_never_registered_as_fresh_scalar() {
        let (module, id, block) = ordinary();
        let f = &module.functions[id];
        let instructions = &f.blocks[block].instructions;
        let tracked = f.instructions[instructions[0]].results[0];
        let prefix = CfgOwnershipFrame::default();
        let mut t = trace(block, prefix.clone());
        let error = replay(&module, f, &prefix, &mut t, instructions, &[tracked]).unwrap_err();
        assert!(error.to_string().contains("tracked group member"));
        assert_eq!(t.steps.len(), 2);
        assert_eq!(t.fresh_scalars.len(), 1);
        assert!(!t.fresh_scalars.contains(&tracked));
    }
    #[test]
    fn p3b2b12_new_trace_does_not_inherit_earlier_block_scalar_receipts() {
        let (module, id, block) = ordinary();
        let f = &module.functions[id];
        let prefix = CfgOwnershipFrame::default();
        let mut first = trace(block, prefix.clone());
        replay(
            &module,
            f,
            &prefix,
            &mut first,
            &f.blocks[block].instructions[..3],
            &[],
        )
        .unwrap();
        let mut second = trace(block, prefix.clone());
        let error = replay(
            &module,
            f,
            &prefix,
            &mut second,
            &f.blocks[block].instructions[3..],
            &[],
        )
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("no earlier fresh scalar receipt")
        );
        assert_eq!(first.fresh_scalars.len(), 3);
        assert!(second.fresh_scalars.is_empty());
    }
    #[test]
    fn p3b2b12_nontrivial_parameter_mutation_is_specific_component_hold() {
        let (mut module, id, block) = ordinary();
        let instructions = module.functions[id].blocks[block].instructions.clone();
        let call = instructions[3];
        let Instruction::CallStatic {
            function: target, ..
        } = module.functions[id].instructions[call].operation
        else {
            unreachable!()
        };
        module.functions[target].abi_signature.params[0].ownership = ParameterOwnership::Consumed;
        let f = &module.functions[id];
        let prefix = CfgOwnershipFrame::default();
        let mut t = trace(block, prefix.clone());
        let error = replay(&module, f, &prefix, &mut t, &instructions, &[]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("not ordinary trivial user machine-I64")
        );
        assert_eq!(t.steps.len(), 3);
        assert_eq!(t.fresh_scalars.len(), 3);
    }
}
