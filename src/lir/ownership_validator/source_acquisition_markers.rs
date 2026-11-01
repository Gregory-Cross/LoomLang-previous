//! PROPOSED: ordinary source-block RcHeap acquisitions and direct cut receipts.
//! No physical replay, real-bridge movement, nested layout or group issuer/custody grant.
use super::initial_empty_markers::{
    marker_empty_members, marker_publication_prefix, marker_unchanged_cut,
};
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CarrierPhysicalFrameCheck, CfgOwnershipFrame, CleanupObligation,
    ComparisonEmptyMarkersAnalysis, InitialEmptyMarkersAnalysis, PlanAuthority,
    SemanticCarrierEdgesAnalysis, SourceBirthKey, SourceBirthSite, SourceBirthSnapshot,
    SourcePartitionCandidateState, SumGroupAbi, acquire_owned_results,
    analyze_comparison_empty_markers, apply_instruction_ownership_under, entry_ownership_frame,
    owned_local_value_atom, transfer_consumed_call_arguments, verified_sum_group_abi,
};
use crate::lir::function::{
    BlockOrigin, EnvironmentOrigin, LirFunction, OwnedOrigin, ValueDefinition, ValueOwnership,
};
use crate::lir::ids::{BlockId, InstId, LirFunctionId, OwnershipAtomId, ValueId};
use crate::lir::inst::{Instruction, SumVariant};
use crate::lir::module::LirModule;
use crate::lir::provenance::{
    BorrowOrigin, BorrowRoot, CfgEdgeId, CleanupAction, OwnershipAtomOrigin, OwnershipAtomSource,
};
use crate::lir::types::{AbiParameterRole, BorrowSource, LirType, ParameterOwnership};
use anyhow::{Result, anyhow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceAcquisitionMarkerStepKind {
    Constant,
    WrappingAdd,
    Comparison,
    ZeroArgumentStaticCall,
    FreshScalarStaticCall,
    BorrowProjection,
    Retain,
}
pub struct SourceAcquisitionMarkerStep {
    instruction: InstId,
    before: usize,
    after: usize,
    kind: SourceAcquisitionMarkerStepKind,
    appended_owners: Vec<OwnershipAtomId>,
}
impl SourceAcquisitionMarkerStep {
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn before(&self) -> usize {
        self.before
    }
    pub fn after(&self) -> usize {
        self.after
    }
    pub fn kind(&self) -> SourceAcquisitionMarkerStepKind {
        self.kind
    }
    pub fn appended_owners(&self) -> &[OwnershipAtomId] {
        &self.appended_owners
    }
}
#[derive(Clone, Copy)]
struct ProjectionReceipt {
    value: ValueId,
    root: OwnershipAtomId,
    atom: OwnershipAtomId,
}

pub struct SourceAcquisitionMarkerTrace {
    block: BlockId,
    frames: Vec<CfgOwnershipFrame>,
    steps: Vec<SourceAcquisitionMarkerStep>,
    fresh_scalars: Vec<ValueId>,
    projections: Vec<ProjectionReceipt>,
}
impl SourceAcquisitionMarkerTrace {
    pub fn projection_count(&self) -> usize {
        self.projections.len()
    }
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn fresh_scalars(&self) -> &[ValueId] {
        &self.fresh_scalars
    }
    pub fn steps(&self) -> &[SourceAcquisitionMarkerStep] {
        &self.steps
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn cleanup(&self, index: usize) -> Option<Vec<CleanupAction>> {
        self.frames.get(index).map(|frame| frame.cleanup_actions())
    }
}
pub struct SourceAcquisitionEmptyBirthProof {
    birth: usize,
    prefix: Option<CfgOwnershipFrame>,
    trace: Option<SourceAcquisitionMarkerTrace>,
    problems: Vec<String>,
    prelude: Option<SourceAcquisitionMarkerTrace>,
    prelude_complete: bool,
    seed_problems: Vec<String>,
}
impl SourceAcquisitionEmptyBirthProof {
    pub fn seed_projection_count(&self) -> usize {
        if self.prelude_complete {
            self.prelude.as_ref().map_or(0, |t| t.projections.len())
        } else {
            0
        }
    }
    pub fn prelude(&self) -> Option<&SourceAcquisitionMarkerTrace> {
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
    pub fn trace(&self) -> Option<&SourceAcquisitionMarkerTrace> {
        self.trace.as_ref()
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct SourceAcquisitionIncomingProof {
    edge: usize,
    path: usize,
    trace: SourceAcquisitionMarkerTrace,
}
impl SourceAcquisitionIncomingProof {
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn trace(&self) -> &SourceAcquisitionMarkerTrace {
        &self.trace
    }
}
pub struct SourceAcquisitionEmptyMarker {
    birth: usize,
    key: SourceBirthKey,
    variant: SumVariant,
    edge: usize,
    path: usize,
    original: CfgEdgeId,
    source_tag: ValueId,
    intermediate_tag: Option<ValueId>,
    destination_tag: ValueId,
    incoming: Vec<SourceAcquisitionIncomingProof>,
}
impl SourceAcquisitionEmptyMarker {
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
    pub fn incoming(&self) -> &[SourceAcquisitionIncomingProof] {
        &self.incoming
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceAcquisitionMarkerReference {
    InitialParent(usize),
    StationaryParent(usize),
    ScalarParent(usize),
    PreludeParent(usize),
    ComparisonParent(usize),
    New(usize),
}
pub struct SourceAcquisitionEmptyAttempt {
    birth: usize,
    variant: SumVariant,
    path: usize,
    receipt: Option<SourceAcquisitionMarkerReference>,
    problems: Vec<String>,
}
impl SourceAcquisitionEmptyAttempt {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn receipt(&self) -> Option<SourceAcquisitionMarkerReference> {
        self.receipt
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct SourceAcquisitionEmptyMarkersAnalysis<'a> {
    source: ComparisonEmptyMarkersAnalysis<'a>,
    tracked_members: Vec<ValueId>,
    births: Vec<SourceAcquisitionEmptyBirthProof>,
    attempts: Vec<SourceAcquisitionEmptyAttempt>,
    markers: Vec<SourceAcquisitionEmptyMarker>,
}
impl<'a> SourceAcquisitionEmptyMarkersAnalysis<'a> {
    pub fn source(&self) -> &ComparisonEmptyMarkersAnalysis<'a> {
        &self.source
    }
    pub fn tracked_members(&self) -> &[ValueId] {
        &self.tracked_members
    }
    pub fn births(&self) -> &[SourceAcquisitionEmptyBirthProof] {
        &self.births
    }
    pub fn attempts(&self) -> &[SourceAcquisitionEmptyAttempt] {
        &self.attempts
    }
    /// Newly proved receipts only. Unchanged parent markers are referenced,
    /// never minted a second time; see attempt.receipt().
    pub fn markers(&self) -> &[SourceAcquisitionEmptyMarker] {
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
    anyhow!("P3B2B15SourceAcquisitionEmptyMarker: {reason}")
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

fn rc_heap_value(module: &LirModule, function: &LirFunction, value: ValueId) -> Result<()> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| invalid("environment value missing"))?;
    if data.lir_type != LirType::EnvironmentRef
        || data.representation != module.representations.builtins.managed_environment
        || data.environment_origin != Some(EnvironmentOrigin::RcHeap)
    {
        return Err(invalid(
            "only actual ordinary RcHeap EnvironmentRef values are supported",
        ));
    }
    Ok(())
}

fn projection_step(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    source: ValueId,
    prefix: &CfgOwnershipFrame,
    before: &CfgOwnershipFrame,
    tracked: &[ValueId],
) -> Result<(
    CfgOwnershipFrame,
    SourceAcquisitionMarkerStepKind,
    Vec<OwnershipAtomId>,
)> {
    let data = &function.instructions[instruction];
    if data.results.len() != 1 {
        return Err(invalid("projection must have one actual result"));
    }
    let result = data.results[0];
    if tracked.contains(&source) || tracked.contains(&result) {
        return Err(invalid(
            "tracked group members need a separate issuer proof",
        ));
    }
    rc_heap_value(module, function, source)?;
    rc_heap_value(module, function, result)?;
    if !matches!(
        function.values[source].ownership,
        ValueOwnership::Owned { .. }
    ) {
        return Err(invalid("projection needs an actual ordinary owned source"));
    }
    let root = owned_local_value_atom(module, function, source)?
        .ok_or_else(|| invalid("projection source has no owned atom"))?;
    if !before.live_owned.contains(&root) {
        return Err(invalid(
            "projection source owner is not live at this actual step",
        ));
    }
    if !matches!(
        function.values[result].ownership,
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection
        }
    ) {
        return Err(invalid("projection result is not a projection borrow"));
    }
    let atom = function.values[result]
        .ownership_atom
        .expand()
        .ok_or_else(|| invalid("projection has no actual borrowed atom"))?;
    let borrowed = function
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or_else(|| invalid("projection atom unavailable"))?;
    let OwnershipAtomOrigin::Borrowed { region } = borrowed.origin else {
        return Err(invalid("projection atom is not borrowed"));
    };
    let region = function
        .ownership_provenance
        .regions
        .get(region)
        .ok_or_else(|| invalid("projection region unavailable"))?;
    let BorrowOrigin::Projection {
        source: bundle,
        component,
    } = region.origin
    else {
        return Err(invalid("projection region origin differs"));
    };
    let bundle = function
        .ownership_provenance
        .bundles
        .get(bundle)
        .ok_or_else(|| invalid("projection bundle unavailable"))?;
    if borrowed.representation != Some(function.values[source].representation)
        || region.root != BorrowRoot::OwnedAtom(root)
        || region.parent.expand().is_some()
        || component != 0
        || bundle.values.as_slice() != [source]
        || bundle.representation != function.values[source].representation
        || bundle.ownership_atom.expand() != Some(root)
        || bundle.field_atoms.len() != 1
        || bundle.field_atoms[0].expand() != Some(root)
    {
        return Err(invalid(
            "projection needs the exact single ordinary-owner bundle/root",
        ));
    }
    let after = apply_instruction_ownership_under(
        module,
        function,
        block,
        instruction,
        before,
        PlanAuthority::of(module),
    )?;
    if &after != before {
        return Err(invalid("projection changed the complete actual frame"));
    }
    let appended = check_append(prefix, before, &after)?;
    if !appended.is_empty() {
        return Err(invalid("projection fabricated an acquisition"));
    }
    Ok((
        after,
        SourceAcquisitionMarkerStepKind::BorrowProjection,
        appended,
    ))
}

fn retain_step(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    source: ValueId,
    prefix: &CfgOwnershipFrame,
    before: &CfgOwnershipFrame,
    tracked: &[ValueId],
    projections: &[ProjectionReceipt],
) -> Result<(
    CfgOwnershipFrame,
    SourceAcquisitionMarkerStepKind,
    Vec<OwnershipAtomId>,
)> {
    let data = &function.instructions[instruction];
    if data.results.len() != 1 {
        return Err(invalid("Retain must have one actual alias result"));
    }
    let result = data.results[0];
    if tracked.contains(&source) || tracked.contains(&result) {
        return Err(invalid(
            "tracked group members need a separate issuer proof",
        ));
    }
    rc_heap_value(module, function, source)?;
    rc_heap_value(module, function, result)?;
    let mut matched = None;
    for receipt in projections {
        if receipt.value == source {
            if matched.is_some() {
                return Err(invalid("projection receipt identity duplicated"));
            }
            matched = Some(*receipt);
        }
    }
    let receipt = matched
        .ok_or_else(|| invalid("Retain has no earlier complete source projection receipt"))?;
    if function.values[source].ownership_atom.expand() != Some(receipt.atom)
        || !matches!(
            function.values[source].ownership,
            ValueOwnership::Borrowed {
                source: BorrowSource::Projection
            }
        )
        || !before.live_owned.contains(&receipt.root)
    {
        return Err(invalid(
            "Retain projection/root is not still live and exact",
        ));
    }
    if function.values[result].definition
        != (ValueDefinition::OwnershipAlias {
            retain: instruction,
            source,
        })
        || !matches!(
            function.values[result].ownership,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain
            }
        )
    {
        return Err(invalid("Retain needs the actual owned alias SSA"));
    }
    let atom = owned_local_value_atom(module, function, result)?
        .ok_or_else(|| invalid("Retain result has no actual owned atom"))?;
    let owned = function
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or_else(|| invalid("Retain atom unavailable"))?;
    let OwnershipAtomOrigin::Owned {
        token,
        source: OwnershipAtomSource::Retain,
    } = owned.origin
    else {
        return Err(invalid("Retain result atom source differs"));
    };
    if owned.representation != Some(function.values[result].representation)
        || function
            .ownership_provenance
            .tokens
            .get(token)
            .is_none_or(|t| t.source != OwnershipAtomSource::Retain)
        || before.live_owned.contains(&atom)
    {
        return Err(invalid(
            "Retain needs a fresh exact token and representation",
        ));
    }
    let after = apply_instruction_ownership_under(
        module,
        function,
        block,
        instruction,
        before,
        PlanAuthority::of(module),
    )?;
    let mut expected = before.clone();
    acquire_owned_results(module, function, instruction, &data.results, &mut expected)?;
    if expected != after {
        return Err(invalid(
            "actual Retain transition differs from complete one-result publication",
        ));
    }
    let appended = check_append(prefix, before, &after)?;
    if appended.as_slice() != [atom] {
        return Err(invalid(
            "Retain did not append exactly its actual owned atom",
        ));
    }
    Ok((after, SourceAcquisitionMarkerStepKind::Retain, appended))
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
    projections: &[ProjectionReceipt],
) -> Result<(
    CfgOwnershipFrame,
    SourceAcquisitionMarkerStepKind,
    Vec<OwnershipAtomId>,
)> {
    if function.blocks[block].origin != BlockOrigin::Semantic {
        return Err(invalid(
            "only ordinary source blocks are in this proof domain",
        ));
    }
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
            let expected = match &data.operation {
                Instruction::Retain { value } if index == 0 => ValueDefinition::OwnershipAlias {
                    retain: instruction,
                    source: *value,
                },
                _ => ValueDefinition::InstructionResult { instruction, index },
            };
            value.definition != expected
        }) {
            return Err(invalid("actual result SSA definition differs"));
        }
    }
    if let Instruction::BorrowProjection { value } = data.operation {
        return projection_step(
            module,
            function,
            block,
            instruction,
            value,
            prefix,
            before,
            tracked,
        );
    }
    if let Instruction::Retain { value } = data.operation {
        return retain_step(
            module,
            function,
            block,
            instruction,
            value,
            prefix,
            before,
            tracked,
            projections,
        );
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
            SourceAcquisitionMarkerStepKind::Constant
        }
        Instruction::IAddWrapping { lhs, rhs } => {
            fresh_operand(module, function, *lhs, available, tracked)?;
            fresh_operand(module, function, *rhs, available, tracked)?;
            if data.results.len() != 1 || !ordinary_scalar(module, function, data.results[0])? {
                return Err(invalid(
                    "wrapping addition result is not one ordinary scalar",
                ));
            }
            SourceAcquisitionMarkerStepKind::WrappingAdd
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
            SourceAcquisitionMarkerStepKind::Comparison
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
                SourceAcquisitionMarkerStepKind::ZeroArgumentStaticCall
            } else {
                SourceAcquisitionMarkerStepKind::FreshScalarStaticCall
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
        SourceAcquisitionMarkerStepKind::Constant
            | SourceAcquisitionMarkerStepKind::WrappingAdd
            | SourceAcquisitionMarkerStepKind::Comparison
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
    trace: &mut SourceAcquisitionMarkerTrace,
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
            &trace.projections,
        )?;
        let next = trace.frames.len();
        trace.frames.push(after);
        trace.steps.push(SourceAcquisitionMarkerStep {
            instruction,
            before,
            after: next,
            kind,
            appended_owners,
        });
        if kind == SourceAcquisitionMarkerStepKind::BorrowProjection {
            let data = &function.instructions[instruction];
            let Instruction::BorrowProjection { value } = data.operation else {
                unreachable!()
            };
            let root = owned_local_value_atom(module, function, value)?
                .ok_or_else(|| invalid("projection source owner disappeared"))?;
            let result = data.results[0];
            let atom = function.values[result]
                .ownership_atom
                .expand()
                .ok_or_else(|| invalid("projection receipt atom missing"))?;
            if trace.projections.iter().any(|r| r.value == result) {
                return Err(invalid("duplicate source projection receipt"));
            }
            trace.projections.push(ProjectionReceipt {
                value: result,
                root,
                atom,
            });
        }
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
    out: &mut SourceAcquisitionEmptyBirthProof,
    tracked: &[ValueId],
) -> Result<(Vec<ValueId>, Vec<ProjectionReceipt>)> {
    let initial = entry_ownership_frame(function, entry)?;
    out.prelude = Some(SourceAcquisitionMarkerTrace {
        block: entry,
        frames: vec![initial.clone()],
        steps: Vec::new(),
        fresh_scalars: Vec::new(),
        projections: Vec::new(),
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
    Ok((
        out.prelude.as_ref().unwrap().fresh_scalars.clone(),
        out.prelude.as_ref().unwrap().projections.clone(),
    ))
}

fn birth_proof(
    module: &LirModule,
    function: &LirFunction,
    source: &InitialEmptyMarkersAnalysis<'_>,
    index: usize,
    out: &mut SourceAcquisitionEmptyBirthProof,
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
        SourceBirthSite::Entry => (Vec::new(), Vec::new()),
        SourceBirthSite::Call { .. } => {
            match seed_prelude(module, function, entry, start - 1, snapshot, out, tracked) {
                Ok(seeds) => {
                    out.prelude_complete = true;
                    seeds
                }
                Err(error) => {
                    out.seed_problems.push(format!("{error:#}"));
                    (Vec::new(), Vec::new())
                }
            }
        }
    };
    // PROPOSED: Only a COMPLETE prelude supplies seeds. Failed partial evidence supplies none.
    // PROPOSED: Empty-seed fallback preserves independent suffix and parent proofs.
    out.trace = Some(SourceAcquisitionMarkerTrace {
        block: entry,
        frames: vec![snapshot.after_frame().clone()],
        steps: Vec::new(),
        fresh_scalars: seeds.0,
        projections: seeds.1,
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
    function: &LirFunction,
    source: &InitialEmptyMarkersAnalysis<'_>,
    proofs: &[SourceAcquisitionEmptyBirthProof],
    birth_index: usize,
    path_index: usize,
    variant: SumVariant,
) -> Result<SourceAcquisitionEmptyMarker> {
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
        if item.trampoline.is_some() || p.via_node.is_some() {
            return Err(invalid(
                "real promotion movement needs its own ordered relation; direct-only proof",
            ));
        }
        marker_unchanged_cut(prefix, row.source_frame(), row.destination_frame())?;
        if function
            .ownership_provenance
            .edge_plans
            .iter()
            .any(|plan| plan.edge == item.original && !plan.actions.is_empty())
        {
            return Err(invalid("edge actions still need marker movement proof"));
        }
        if item.trampoline.is_some()
            || p.via_node.is_some()
            || row.physical_check() != CarrierPhysicalFrameCheck::Direct
        {
            return Err(invalid(
                "real promotion movement needs its own ordered relation; direct-only proof",
            ));
        }
        let trace = SourceAcquisitionMarkerTrace {
            block: item.original.source,
            frames: vec![row.destination_frame().clone()],
            steps: Vec::new(),
            fresh_scalars: Vec::new(),
            projections: Vec::new(),
        };
        incoming.push(SourceAcquisitionIncomingProof {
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
    Ok(SourceAcquisitionEmptyMarker {
        birth: birth_index,
        key: birth.key().unwrap(),
        variant,
        edge: path.edge,
        path: path_index,
        original: edge.original,
        source_tag,
        intermediate_tag: None,
        destination_tag: mixed.nodes()[path.destination_node].members()[0],
        incoming,
    })
}

fn parent_marker(
    source: &ComparisonEmptyMarkersAnalysis<'_>,
    marker: &SourceAcquisitionEmptyMarker,
) -> Result<Option<SourceAcquisitionMarkerReference>> {
    let mut found = None;
    // SOURCE: All five ancestor tables hold NEW receipts only, so exactly one match overall.
    for (index, parent) in source
        .source()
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
        found = Some(SourceAcquisitionMarkerReference::InitialParent(index));
    }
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
        found = Some(SourceAcquisitionMarkerReference::StationaryParent(index));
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
        found = Some(SourceAcquisitionMarkerReference::ScalarParent(index));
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
        found = Some(SourceAcquisitionMarkerReference::PreludeParent(index));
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
        found = Some(SourceAcquisitionMarkerReference::ComparisonParent(index));
    }
    Ok(found)
}

pub fn analyze_source_acquisition_markers<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<SourceAcquisitionEmptyMarkersAnalysis<'a>> {
    let parent = analyze_comparison_empty_markers(module, id)?;
    let source = parent.source().source().source().source();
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
        let mut proof = SourceAcquisitionEmptyBirthProof {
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
                let mut attempt = SourceAcquisitionEmptyAttempt {
                    birth,
                    variant,
                    path,
                    receipt: None,
                    problems: Vec::new(),
                };
                let candidate = match verify_path(function, source, &proofs, birth, path, variant) {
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
                attempt.receipt = Some(SourceAcquisitionMarkerReference::New(markers.len()));
                markers.push(marker);
            }
            Err(error) => attempt.problems.push(format!("{error:#}")),
        }
    }
    Ok(SourceAcquisitionEmptyMarkersAnalysis {
        source: parent,
        tracked_members: tracked,
        births: proofs,
        attempts,
        markers,
    })
}
// PROPOSED: sibling B16 consumes only complete source-owned trace evidence.
impl SourceAcquisitionEmptyBirthProof {
    pub(super) fn checked_cut_frames(&self) -> Option<(&CfgOwnershipFrame, &CfgOwnershipFrame)> {
        if !self.problems.is_empty() {
            return None;
        }
        Some((self.prefix.as_ref()?, self.trace.as_ref()?.frames.last()?))
    }
}
