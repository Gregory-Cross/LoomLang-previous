//! PROPOSED K4d: exact local child/survivor disposal and scalar Return.
//! Observation only. Local legacy rows never substitute for a full selected-function report.
use super::*;
use crate::lir::ownership_validator::{
    FailureAtomicity, FailureSite, FunctionOwnershipValidationReport, NormalTerminalKind,
    OwnershipValidator, ValidatedPreExecutionCleanupSite, derive_failure_cleanup_site,
    discharge_returned_ownership, instruction_failure_atomicity, owned_value_atom_checked,
    push_normal_terminal, validate_authority_at_terminator, validate_report_shape,
};
use crate::lir::provenance::CleanupAction;
pub struct CaseTerminalPath {
    variant: SumVariant,
    block: BlockId,
    steps: Vec<InstId>,
    projections: Vec<ValueId>,
    required_owners: Vec<OwnershipAtomId>,
    disposed: Vec<OwnershipAtomId>,
    scalar: ValueId,
    parent: Option<OwnershipAtomId>,
    consume_instruction: Option<InstId>,
    payload: Vec<ValueId>,
}
impl CaseTerminalPath {
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn checked_steps(&self) -> &[InstId] {
        &self.steps
    }
    pub fn lexical_projections(&self) -> &[ValueId] {
        &self.projections
    }
    pub fn required_owners(&self) -> &[OwnershipAtomId] {
        &self.required_owners
    }
    pub fn disposed_owners(&self) -> &[OwnershipAtomId] {
        &self.disposed
    }
    pub fn scalar_result(&self) -> ValueId {
        self.scalar
    }
    pub fn consumed_parent(&self) -> Option<OwnershipAtomId> {
        self.parent
    }
    pub fn consume_instruction(&self) -> Option<InstId> {
        self.consume_instruction
    }
    pub fn payload(&self) -> &[ValueId] {
        &self.payload
    }
}
pub struct CaseTerminalsAnalysis<'p> {
    source: CaseDispatchGuardsAnalysis<'p>,
    paths: Vec<CaseTerminalPath>,
    local_report: FunctionOwnershipValidationReport,
    full_selected_report: Option<FunctionOwnershipValidationReport>,
    full_selected_refusal: Option<String>,
}
impl CaseTerminalsAnalysis<'_> {
    pub fn source(&self) -> &CaseDispatchGuardsAnalysis<'_> {
        &self.source
    }
    pub fn paths(&self) -> &[CaseTerminalPath] {
        &self.paths
    }
    pub fn local_disposal_and_return_examined(&self) -> bool {
        true
    }
    pub fn local_failure_site_count(&self) -> usize {
        self.local_report.failure_sites().len()
    }
    pub fn local_normal_return_count(&self) -> usize {
        self.local_report.normal_terminals().len()
    }
    pub fn cleanup_before(
        &self,
        block: BlockId,
        instruction: Option<InstId>,
    ) -> Option<&[CleanupAction]> {
        let site = match instruction {
            Some(instruction) => FailureSite::Instruction { block, instruction },
            None => FailureSite::Terminator { block },
        };
        self.local_report
            .pre_execution_sites()
            .iter()
            .find(|s| s.site == site)
            .map(|s| s.actions.as_slice())
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        self.full_selected_report.is_some()
    }
    pub fn selected_function_legacy_refusal(&self) -> Option<&str> {
        self.full_selected_refusal.as_deref()
    }
    pub fn all_aliases_b3_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn fail_terminal(reason: &str) -> anyhow::Error {
    anyhow!("K4CaseTerminals: {reason}")
}
pub fn analyze_case_terminals(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<CaseTerminalsAnalysis<'_>> {
    // SOURCE: same real immutable module and exact existing source/guard checks.
    // This private adapter retains guard topology, and delegates all uses below.
    let mut source = terminal_case_guards(module, declaration)?;
    let backing = &source.source;
    let direct = &backing.declaration.direct;
    let f = &module.functions[direct.function];
    for &instruction in &f.blocks[direct.destination].instructions {
        super::super::super::checked_inert_case_scalar(module, f, instruction)?;
        let mut uses = Vec::new();
        visit_instruction(&f.instructions[instruction].operation, |v, r| {
            uses.push((v, r))
        });
        for (value, _) in uses {
            if direct.members.contains(&value) {
                return Err(fail_terminal("group use precedes its actual Case guard"));
            }
            for edge in &backing.edges {
                crate::lir::ownership_validator::validate_operand_in_frame(
                    module,
                    f,
                    direct.destination,
                    instruction,
                    value,
                    edge.frame(),
                )?;
            }
        }
    }
    let mut local_report = FunctionOwnershipValidationReport::new(direct.function);
    let mut validated_blocks = HashSet::new();
    let mut paths = Vec::new();
    let mut consumes = HashSet::new();
    for guard in &source.guards {
        let edge = backing
            .edges
            .iter()
            .find(|e| e.source().variant() == guard.variant)
            .ok_or_else(|| fail_terminal("Case origin absent"))?;
        let layout = &module.materialized_sum_layouts[edge.source().layout()];
        let region = &layout.variant_regions[guard.variant.ordinal()];
        let parent = edge.source().whole_owner().map(|p| p.0);
        let empty = parent.is_none();
        if empty
            && (edge.source().state() != ConstructorPublicationState::RecordedEmptySource
                || !edge.known_empty_marker_transported())
        {
            return Err(fail_terminal("empty path has no authentic source marker"));
        }
        let mut after = edge.frame().clone();
        let mut transferred = empty;
        let mut consume_instruction = None;
        let mut payload = if empty {
            direct.members[region.component_range.clone()].to_vec()
        } else {
            Vec::new()
        };
        let mut required = if empty {
            owner_order(&after)
        } else {
            Vec::new()
        };
        let mut steps = Vec::new();
        let mut projections = Vec::new();
        let mut checked_borrows = HashSet::new();
        let mut disposed = Vec::new();
        let mut disposed_set = HashSet::new();
        for (index, &instruction) in f.blocks[guard.target].instructions.iter().enumerate() {
            let data = &f.instructions[instruction];
            if transferred && matches!(data.operation, Instruction::ConsumeSumVariant { .. }) {
                return Err(fail_terminal(
                    "second whole-group Case consumption after transfer",
                ));
            }
            if !transferred
                && (index != 0 || !matches!(data.operation, Instruction::ConsumeSumVariant { .. }))
            {
                return Err(fail_terminal(
                    "owned path must start with its actual Case consume",
                ));
            }
            if instruction_failure_atomicity(&data.operation) != FailureAtomicity::Infallible {
                return Err(fail_terminal(
                    "fallible/call cut needs T/E and the private driver",
                ));
            }
            local_report
                .pre_execution_sites
                .push(ValidatedPreExecutionCleanupSite {
                    site: FailureSite::Instruction {
                        block: guard.target,
                        instruction,
                    },
                    actions: after.cleanup_actions(),
                });
            if derive_failure_cleanup_site(module, f, guard.target, instruction, &after)?.is_some()
            {
                return Err(fail_terminal("unexpected failure cleanup site"));
            }
            let mut uses = Vec::new();
            visit_instruction(&data.operation, |v, r| uses.push((v, r)));
            for (value, role) in uses {
                if let Some(member) = direct.members.iter().position(|v| *v == value) {
                    let empty_scalar = empty
                        && region.component_range.contains(&member)
                        && matches!(role, OperandRole::ScalarRead)
                        && module
                            .representations
                            .ownership_shape(f.values[value].representation)
                            == crate::lir::module::OwnershipShape::Trivial;
                    if transferred && !empty_scalar {
                        return Err(fail_terminal(
                            "consumed group tag/tuple/leaf reused after Case",
                        ));
                    }
                    if !region.component_range.contains(&member) {
                        return Err(fail_terminal(
                            "payload is outside its actual guarded variant",
                        ));
                    }
                    source.reads.push(CasePayloadRead {
                        block: guard.target,
                        instruction,
                        value,
                        required: guard.variant,
                        role,
                    });
                } else if matches!(f.values[value].ownership, ValueOwnership::Borrowed { .. })
                    && !checked_borrows.contains(&value)
                {
                    // No arbitrary pre-Case/other-path borrowed producer is admitted.
                    crate::lir::ownership_validator::validate_operand_in_frame(
                        module,
                        f,
                        guard.target,
                        instruction,
                        value,
                        &after,
                    )?;
                    return Err(fail_terminal(
                        "borrow producer outside this bounded lexical path",
                    ));
                }
                crate::lir::ownership_validator::validate_operand_in_frame(
                    module,
                    f,
                    guard.target,
                    instruction,
                    value,
                    &after,
                )
                .map_err(|e| e.context("K4CaseTerminals: actual operand root is unavailable"))?;
            }
            match &data.operation {
                Instruction::ConsumeSumVariant { consume, .. } if !transferred && index == 0 => {
                    let children =
                        checked_owned_case(module, f, direct, edge, instruction, *consume)?;
                    if !consumes.insert(*consume) {
                        return Err(fail_terminal("Case consume record reused"));
                    }
                    let before = after.clone();
                    after = apply_instruction_ownership_under(
                        module,
                        f,
                        guard.target,
                        instruction,
                        &after,
                        PlanAuthority::of(module),
                    )?;
                    let mut expected = Vec::new();
                    for entry in &before.acquisition_order {
                        if Some(*entry) == parent.map(CleanupObligation::OwnedAtom) {
                            expected
                                .extend(children.iter().copied().map(CleanupObligation::OwnedAtom));
                        } else {
                            expected.push(*entry);
                        }
                    }
                    if after.acquisition_order != expected
                        || after.active_stack_roots != before.active_stack_roots
                        || parent.is_some_and(|p| after.live_owned.contains(&p))
                    {
                        return Err(fail_terminal("actual Case complete frame differs"));
                    }
                    required = owner_order(&after);
                    payload = data.results.to_vec();
                    transferred = true;
                    consume_instruction = Some(instruction);
                }
                Instruction::IConst { .. } | Instruction::IAddWrapping { .. } => {
                    super::super::super::checked_inert_case_scalar(module, f, instruction)?;
                    let next = apply_instruction_ownership_under(
                        module,
                        f,
                        guard.target,
                        instruction,
                        &after,
                        PlanAuthority::of(module),
                    )?;
                    if next != after {
                        return Err(fail_terminal("pure step changed complete frame"));
                    }
                    after = next;
                }
                Instruction::BorrowProjection { value } => {
                    let result =
                        checked_projection(module, f, guard.target, instruction, *value, &after)?;
                    let next = apply_instruction_ownership_under(
                        module,
                        f,
                        guard.target,
                        instruction,
                        &after,
                        PlanAuthority::of(module),
                    )?;
                    if next != after {
                        return Err(fail_terminal("lexical projection changed complete frame"));
                    }
                    after = next;
                    if !checked_borrows.insert(result) {
                        return Err(fail_terminal("projection SSA result reused"));
                    }
                    projections.push(result);
                }
                Instruction::Release { value } => {
                    if !data.results.is_empty() {
                        return Err(fail_terminal("disposal cannot publish results"));
                    }
                    let atom = owned_value_atom_checked(Some(module), f, *value)?
                        .ok_or_else(|| fail_terminal("disposal requires its actual owned atom"))?;
                    owned_token(f, atom)?;
                    if !required.contains(&atom) || !disposed_set.insert(atom) {
                        return Err(fail_terminal(
                            "disposal is not one live child or survivor exactly once",
                        ));
                    }
                    let mut expected = after.clone();
                    expected.consume(instruction, atom)?;
                    let next = apply_instruction_ownership_under(
                        module,
                        f,
                        guard.target,
                        instruction,
                        &after,
                        PlanAuthority::of(module),
                    )?;
                    if next != expected {
                        return Err(fail_terminal(
                            "disposal changed more than its complete legacy frame transition",
                        ));
                    }
                    after = next;
                    disposed.push(atom);
                }
                _ => {
                    return Err(fail_terminal(
                        "call/fallible/publication or unsupported cut needs T/E and the private driver",
                    ));
                }
            }
            if required
                .iter()
                .any(|a| after.live_owned.contains(a) == disposed_set.contains(a))
                || after.live_owned.len() != required.len() - disposed_set.len()
                || parent.is_some_and(|p| after.live_owned.contains(&p))
            {
                return Err(fail_terminal(
                    "child/survivor liveness or consumed-parent state lost",
                ));
            }
            after.validate_invariant()?;
            steps.push(instruction);
        }
        if !transferred || (!empty && consume_instruction.is_none()) {
            return Err(fail_terminal("actual Case consume absent"));
        }
        let term = &f.blocks[guard.target]
            .terminator
            .as_ref()
            .unwrap()
            .operation;
        let Terminator::Return { values } = term else {
            return Err(fail_terminal("actual Return required"));
        };
        if values.len() != 1 || f.abi_signature.returns.len() != 1 {
            return Err(fail_terminal(
                "exactly one scalar result and ABI return required",
            ));
        }
        let scalar = values[0];
        let value = &f.values[scalar];
        let abi = &f.abi_signature.returns[0];
        if value.lir_type != LirType::I64
            || value.representation != module.representations.builtins.machine_i64
            || value.ownership != ValueOwnership::Trivial
            || value.ownership_atom.is_some()
            || value.environment_origin.is_some()
            || abi.ty != LirType::I64
            || abi.representation != value.representation
            || abi.ownership != crate::lir::types::ResultOwnership::Trivial
        {
            return Err(fail_terminal(
                "Return needs the actual trivial I64 and exact ABI",
            ));
        }
        if let Some(member) = direct.members.iter().position(|v| *v == scalar) {
            if !empty || !region.component_range.contains(&member) {
                return Err(fail_terminal("consumed group reused by Return"));
            }
        }
        validate_authority_at_terminator(module, f, scalar, &after)?;
        let entry = f.entry_block.ok_or_else(|| fail_terminal("entry absent"))?;
        OwnershipValidator::validate_return_ownership(
            module,
            f,
            guard.target,
            &f.blocks[entry].params,
            values,
        )?;
        discharge_returned_ownership(f, guard.target, values, &after)?;
        if after != CfgOwnershipFrame::default() || disposed.len() != required.len() {
            return Err(fail_terminal(
                "Return has remaining ownership/root/order obligations",
            ));
        }
        local_report
            .pre_execution_sites
            .push(ValidatedPreExecutionCleanupSite {
                site: FailureSite::Terminator {
                    block: guard.target,
                },
                actions: after.cleanup_actions(),
            });
        push_normal_terminal(&mut local_report, guard.target, NormalTerminalKind::Return)?;
        validated_blocks.insert(guard.target);
        paths.push(CaseTerminalPath {
            variant: guard.variant,
            block: guard.target,
            steps,
            projections,
            required_owners: required,
            disposed,
            scalar,
            parent,
            consume_instruction,
            payload,
        });
    }
    if f.ownership_provenance.sum_consumes.len() != consumes.len() {
        return Err(fail_terminal("unbound Case consume records remain"));
    }
    validate_report_shape(f, &local_report, &validated_blocks)?;
    // SOURCE: use the exact selected function and unchanged checks, never a projected module.
    // A refusal remains explicit; local two-arm evidence is not a full-function report.
    let full = crate::lir::task_loop::validate_function(module, f).and_then(|()| {
        OwnershipValidator::validate_function_after_bundle_shapes(
            module,
            direct.function,
            f,
            PlanAuthority::of(module),
        )
    });
    let (full_selected_report, full_selected_refusal) = match full {
        Ok(report) => (Some(report), None),
        Err(error) => (None, Some(format!("{error:#}"))),
    };
    Ok(CaseTerminalsAnalysis {
        source,
        paths,
        local_report,
        full_selected_report,
        full_selected_refusal,
    })
}

fn terminal_case_guards(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<CaseDispatchGuardsAnalysis<'_>> {
    let source = checked_case_prefix(module, declaration)?;
    let direct = &source.declaration.direct;
    let f = &module.functions[direct.function];
    let join = direct.destination;
    let tag = direct.members[0];
    let layout_id = source.edges[0].publication.layout;
    let layout = &module.materialized_sum_layouts[layout_id];
    let term = f.blocks[join]
        .terminator
        .as_ref()
        .ok_or_else(|| invalid_case("Case switch missing"))?;
    let Terminator::Switch {
        discriminant,
        arms,
        default_target,
        default_args,
    } = &term.operation
    else {
        return Err(invalid_case("actual Case switch required"));
    };
    if arms.len() != 2 || !default_args.is_empty() || arms.iter().any(|a| !a.args.is_empty()) {
        return Err(invalid_case(
            "Case needs two named direct arms and no transported arguments",
        ));
    }
    let mut blocks = HashSet::from([join, *default_target]);
    let mut variants = HashSet::new();
    let mut guards = Vec::new();
    for (ordinal, arm) in arms.iter().enumerate() {
        let mask = crate::lir::ownership_validator::sum_carrier_guard::direct_case_edge_mask(
            f,
            EntryGuardSite::Edge {
                block: join,
                successor: ordinal,
            },
            tag,
            u64::from(layout.tag.left),
            u64::from(layout.tag.right),
        ) & 6;
        let variant = match mask {
            2 => SumVariant::Left,
            4 => SumVariant::Right,
            _ => {
                return Err(invalid_case(
                    "Case guard is not the actual joined tag and named variant",
                ));
            }
        };
        if !variants.insert(variant) || !blocks.insert(arm.target) {
            return Err(invalid_case("Case alternatives/targets are not distinct"));
        }
        if !f.blocks[arm.target].params.is_empty()
            || !matches!(
                f.blocks[arm.target]
                    .terminator
                    .as_ref()
                    .map(|t| &t.operation),
                Some(Terminator::Return { .. })
            )
        {
            return Err(fail_terminal(
                "bounded Case arms require actual parameter-free Return",
            ));
        }
        guards.push(CaseDispatchEdge {
            edge: CfgEdgeId {
                source: join,
                successor_ordinal: u16::try_from(ordinal)?,
            },
            target: arm.target,
            variant,
            tag,
        });
    }
    let invalid = &f.blocks[*default_target];
    if !invalid.params.is_empty()
        || !invalid.instructions.is_empty()
        || !matches!(invalid.terminator.as_ref().map(|t|&t.operation),Some(Terminator::AbortInvalidSumTag{layout,observed_tag}) if *layout==layout_id && *observed_tag==tag)
    {
        return Err(invalid_case(
            "default must retain exact fatal invalid-tag layout and tag",
        ));
    }
    // SOURCE: all three Case suffix blocks have the actual join as their ONLY
    // predecessor. No bypass/loop/multi-hop or caller-named dominance fact.
    for (block, b) in f.blocks.iter() {
        let t = b
            .terminator
            .as_ref()
            .ok_or_else(|| invalid_case("terminator missing"))?;
        for (target, _) in semantic_successor_edges(&t.operation) {
            if blocks.contains(&target) && target != join && block != join {
                return Err(invalid_case("Case target has a bypass predecessor"));
            }
        }
    }
    let reads = Vec::new();
    let _ = discriminant;
    Ok(CaseDispatchGuardsAnalysis {
        source,
        guards,
        reads,
    })
}

#[path = "case_terminals/conditional_reports.rs"]
mod conditional_reports;
pub use conditional_reports::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

#[path = "case_terminals/prefix_entry_reports.rs"]
mod prefix_entry_reports;
pub use prefix_entry_reports::{
    PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports,
};
