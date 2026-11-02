//! PROPOSED K4f: call-free entry/Branch observations on the actual seven-block witness.
//! The two producer blocks stop before their first real CallStatic; full report held.
use super::*;
use crate::lir::ownership_validator::entry_ownership_frame;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrefixCallBoundary {
    edge: CfgEdgeId,
    block: BlockId,
    instruction: InstId,
}
impl PrefixCallBoundary {
    pub fn entry_edge(&self) -> CfgEdgeId {
        self.edge
    }
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
}
pub struct PrefixEntryReports<'p> {
    source: ConditionalJoinReports<'p>,
    entry: BlockId,
    report: FunctionOwnershipValidationReport,
    boundaries: Vec<PrefixCallBoundary>,
    reported: Vec<BlockId>,
    remaining: Vec<BlockId>,
}
impl PrefixEntryReports<'_> {
    pub fn source(&self) -> &ConditionalJoinReports<'_> {
        &self.source
    }
    pub fn entry(&self) -> BlockId {
        self.entry
    }
    pub fn cleanup_before_branch(&self) -> &[CleanupAction] {
        self.report
            .pre_execution_sites()
            .iter()
            .find(|s| s.site == FailureSite::Terminator { block: self.entry })
            .unwrap()
            .actions
            .as_slice()
    }
    pub fn call_boundaries(&self) -> &[PrefixCallBoundary] {
        &self.boundaries
    }
    pub fn report_covered_blocks(&self) -> &[BlockId] {
        &self.reported
    }
    pub fn remaining_prefix_blocks(&self) -> &[BlockId] {
        &self.remaining
    }
    pub fn entry_failure_site_count(&self) -> usize {
        self.report.failure_sites().len()
    }
    pub fn entry_normal_terminal_count(&self) -> usize {
        self.report.normal_terminals().len()
    }
    pub fn call_effects_examined(&self) -> bool {
        false
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn fail_entry(reason: &str) -> anyhow::Error {
    anyhow!("K4PrefixEntryReports: {reason}")
}
pub fn analyze_prefix_entry_reports(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<PrefixEntryReports<'_>> {
    // SOURCE: one unchanged static parent backing; its producer checks are inherited,
    // not new prefix call/failure observations or permission to cross a call cut.
    let source = analyze_conditional_join_reports(module, declaration)?;
    let backing = &source.source().source.source;
    let function = backing.declaration.direct.function;
    let f = &module.functions[function];
    let entry = f
        .entry_block
        .ok_or_else(|| fail_entry("actual entry absent"))?;
    if !source.remaining_prefix_blocks().contains(&entry) {
        return Err(fail_entry("entry is not an unreported prefix block"));
    }
    let term = &f.blocks[entry]
        .terminator
        .as_ref()
        .ok_or_else(|| fail_entry("entry terminator absent"))?
        .operation;
    let Terminator::Branch {
        condition,
        then_target,
        then_args,
        else_target,
        else_args,
    } = term
    else {
        return Err(fail_entry("actual entry Branch required"));
    };
    if then_target == else_target || !then_args.is_empty() || !else_args.is_empty() {
        return Err(fail_entry(
            "distinct direct parameter-free Branch arms required",
        ));
    }
    let data = &f.values[*condition];
    if data.lir_type != LirType::Bool
        || data.representation != module.representations.builtins.boolean
        || data.ownership != ValueOwnership::Trivial
        || data.ownership_atom.expand().is_some()
        || data.environment_origin.is_some()
    {
        return Err(fail_entry("actual pure boolean Branch condition required"));
    }
    let remaining: Vec<_> = source
        .remaining_prefix_blocks()
        .iter()
        .copied()
        .filter(|b| *b != entry)
        .collect();
    if remaining.len() != 2
        || remaining.iter().copied().collect::<HashSet<_>>()
            != HashSet::from([*then_target, *else_target])
    {
        return Err(fail_entry(
            "actual Branch must reach both remaining producer blocks",
        ));
    }
    // SOURCE: no edge may enter entry. Preserve actual edge ordinals and argument lists.
    for (_, block) in f.blocks.iter() {
        let operation = &block
            .terminator
            .as_ref()
            .ok_or_else(|| fail_entry("actual terminator absent"))?
            .operation;
        if semantic_successor_edges(operation)
            .iter()
            .any(|(target, _)| *target == entry)
        {
            return Err(fail_entry("entry has a predecessor"));
        }
    }
    let mut boundaries = Vec::new();
    for (ordinal, (target, args)) in semantic_successor_edges(term).into_iter().enumerate() {
        if !remaining.contains(&target) || !args.is_empty() || !f.blocks[target].params.is_empty() {
            return Err(fail_entry("actual prefix edge/parameters differ"));
        }
        let instruction = *f.blocks[target]
            .instructions
            .first()
            .ok_or_else(|| fail_entry("producer call boundary absent"))?;
        if !matches!(
            f.instructions[instruction].operation,
            Instruction::CallStatic { .. }
        ) {
            return Err(fail_entry(
                "bounded producer must stop before its actual first CallStatic",
            ));
        }
        boundaries.push(PrefixCallBoundary {
            edge: CfgEdgeId {
                source: entry,
                successor_ordinal: ordinal
                    .try_into()
                    .map_err(|_| fail_entry("edge ordinal overflow"))?,
            },
            block: target,
            instruction,
        });
    }
    if boundaries.len() != 2 {
        return Err(fail_entry("both actual call boundaries required"));
    }
    if !f.blocks[entry].instructions.is_empty() {
        return Err(fail_entry(
            "empty entry required by unchanged direct diamond",
        ));
    }
    let frame = entry_ownership_frame(f, entry)?;
    let mut report = FunctionOwnershipValidationReport::new(function);
    validate_authority_at_terminator(module, f, *condition, &frame)?;
    frame.validate_invariant()?;
    report
        .pre_execution_sites
        .push(ValidatedPreExecutionCleanupSite {
            site: FailureSite::Terminator { block: entry },
            actions: frame.cleanup_actions(),
        });
    push_normal_terminal(&mut report, entry, NormalTerminalKind::ControlFlow)?;
    validate_report_shape(f, &report, &HashSet::from([entry]))?;
    let sites: HashSet<_> = report.pre_execution_sites.iter().map(|s| s.site).collect();
    if sites.len() != 1
        || sites.len() != report.pre_execution_sites.len()
        || !report.failure_sites().is_empty()
    {
        return Err(fail_entry("entry pre-execution coverage missing/duplicate"));
    }
    let covered: HashSet<_> = source
        .report_covered_blocks()
        .iter()
        .copied()
        .chain([entry])
        .collect();
    let reported: Vec<_> = f
        .blocks
        .iter()
        .filter_map(|(b, _)| covered.contains(&b).then_some(b))
        .collect();
    if reported.len() != 5
        || reported.iter().any(|b| remaining.contains(b))
        || reported.len() + remaining.len() != f.blocks.len()
    {
        return Err(fail_entry("five-block report scope differs"));
    }
    Ok(PrefixEntryReports {
        source,
        entry,
        report,
        boundaries,
        reported,
        remaining,
    })
}
