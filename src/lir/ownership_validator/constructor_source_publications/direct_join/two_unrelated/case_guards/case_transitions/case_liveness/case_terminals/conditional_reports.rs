//! PROPOSED K4e: source-indexed join/default report observations on actual LIR.
//! Four of seven report blocks including inherited Return arms; prefix/global coverage held.
use super::*;
use crate::lir::ownership_validator::{
    ExceptionalTerminalPolicy, exceptional_terminal, push_exceptional_terminal,
};
pub struct ConditionalJoinPath {
    origin: CfgEdgeId,
    case_edge: CfgEdgeId,
    variant: SumVariant,
    whole_owner: Option<OwnershipAtomId>,
    empty_marker: bool,
    join: BlockId,
    default: BlockId,
    header_steps: Vec<InstId>,
    report: FunctionOwnershipValidationReport,
}
impl ConditionalJoinPath {
    pub fn origin(&self) -> CfgEdgeId {
        self.origin
    }
    pub fn case_edge(&self) -> CfgEdgeId {
        self.case_edge
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn whole_owner(&self) -> Option<OwnershipAtomId> {
        self.whole_owner
    }
    pub fn known_empty_marker(&self) -> bool {
        self.empty_marker
    }
    pub fn header_steps(&self) -> &[InstId] {
        &self.header_steps
    }
    pub fn cleanup_before_header(&self, instruction: InstId) -> Option<&[CleanupAction]> {
        self.report
            .pre_execution_sites()
            .iter()
            .find(|s| {
                s.site
                    == FailureSite::Instruction {
                        block: self.join,
                        instruction,
                    }
            })
            .map(|s| s.actions.as_slice())
    }
    pub fn cleanup_before_switch(&self) -> &[CleanupAction] {
        self.report
            .pre_execution_sites()
            .iter()
            .find(|s| s.site == FailureSite::Terminator { block: self.join })
            .unwrap()
            .actions
            .as_slice()
    }
    pub fn cleanup_before_default(&self) -> &[CleanupAction] {
        self.report
            .pre_execution_sites()
            .iter()
            .find(|s| {
                s.site
                    == FailureSite::Terminator {
                        block: self.default,
                    }
            })
            .unwrap()
            .actions
            .as_slice()
    }
    pub fn default_is_process_fatal(&self) -> bool {
        self.report.exceptional_terminals().iter().any(|s| {
            s.site()
                == FailureSite::Terminator {
                    block: self.default,
                }
                && s.policy() == ExceptionalTerminalPolicy::ProcessFatal
                && s.actions().is_empty()
        })
    }
    pub fn default_unreachable_for_checked_constructor(&self) -> bool {
        true
    }
    pub fn failure_site_count(&self) -> usize {
        self.report.failure_sites().len()
    }
    pub fn normal_terminal_count(&self) -> usize {
        self.report.normal_terminals().len()
    }
}
pub struct ConditionalJoinReports<'p> {
    source: CaseTerminalsAnalysis<'p>,
    paths: Vec<ConditionalJoinPath>,
    reported_blocks: Vec<BlockId>,
    prefix_blocks: Vec<BlockId>,
    group: Vec<ValueId>,
}
impl ConditionalJoinReports<'_> {
    pub fn source(&self) -> &CaseTerminalsAnalysis<'_> {
        &self.source
    }
    pub fn paths(&self) -> &[ConditionalJoinPath] {
        &self.paths
    }
    pub fn report_covered_blocks(&self) -> &[BlockId] {
        &self.reported_blocks
    }
    pub fn remaining_prefix_blocks(&self) -> &[BlockId] {
        &self.prefix_blocks
    }
    pub fn complete_group_members(&self) -> &[ValueId] {
        &self.group
    }
    pub fn conditional_join_and_default_examined(&self) -> bool {
        true
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn fail_join_report(reason: &str) -> anyhow::Error {
    anyhow!("K4ConditionalJoinReports: {reason}")
}
pub fn analyze_conditional_join_reports(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<ConditionalJoinReports<'_>> {
    let source = analyze_case_terminals(module, declaration)?;
    let dispatch = &source.source;
    let backing = &dispatch.source;
    let direct = &backing.declaration.direct;
    let f = &module.functions[direct.function];
    let join = direct.destination;
    let tag = direct.members[0];
    let Terminator::Switch {
        discriminant,
        arms,
        default_target,
        default_args,
    } = &f.blocks[join].terminator.as_ref().unwrap().operation
    else {
        return Err(fail_join_report("actual Switch required"));
    };
    if *discriminant != tag || !default_args.is_empty() {
        return Err(fail_join_report("actual complete group Switch differs"));
    }
    let default = *default_target;
    // SOURCE Q59-F01: actual ConstructSum emits SumVariant::tag(), independently of local tags.
    // Establish both variants before any named-Case correspondence or default-infeasible fact.
    for edge in &backing.edges {
        let layout = &module.materialized_sum_layouts[edge.source().layout()];
        if layout.tag.left != SumVariant::Left.tag() || layout.tag.right != SumVariant::Right.tag()
        {
            return Err(fail_join_report(
                "actual ConstructSum emitted tags disagree with local layout",
            ));
        }
    }
    let mut paths = Vec::new();
    let mut origins = HashSet::new();
    let mut variants = HashSet::new();
    for edge in &backing.edges {
        let publication = edge.source();
        let variant = publication.variant();
        let guard = dispatch
            .guards
            .iter()
            .find(|g| g.variant == variant)
            .ok_or_else(|| fail_join_report("named Case guard absent"))?;
        if !origins.insert(edge.edge()) || !variants.insert(variant) {
            return Err(fail_join_report("conditional origin/variant repeated"));
        }
        let origin_term = &f.blocks[edge.edge().source]
            .terminator
            .as_ref()
            .unwrap()
            .operation;
        let targets = semantic_successor_edges(origin_term);
        if targets
            .get(usize::from(edge.edge().successor_ordinal))
            .map(|e| e.0)
            != Some(join)
        {
            return Err(fail_join_report("origin is not the actual incoming edge"));
        }
        let arm = arms
            .get(usize::from(guard.edge.successor_ordinal))
            .ok_or_else(|| fail_join_report("actual Case ordinal absent"))?;
        if arm.target != guard.target || !arm.args.is_empty() || guard.edge.source != join {
            return Err(fail_join_report("actual named edge differs"));
        }
        // SOURCE: the parent checks the entire tuple, both actual owned phis and complete frame.
        // No per-parameter Owned->Trivial cast and no marker-to-owner conversion is issued.
        let whole_owner = publication.whole_owner().map(|p| p.0);
        let empty_marker = edge.known_empty_marker_transported();
        if let Some(atom) = whole_owner {
            if empty_marker || !edge.frame().live_owned.contains(&atom) {
                return Err(fail_join_report(
                    "whole source is not live at conditional entry",
                ));
            }
        } else if !empty_marker
            || publication.state() != ConstructorPublicationState::RecordedEmptySource
        {
            return Err(fail_join_report(
                "empty origin needs its actual positive marker",
            ));
        }
        let mut frame = edge.frame().clone();
        let mut report = FunctionOwnershipValidationReport::new(direct.function);
        let mut header_steps = Vec::new();
        for &instruction in &f.blocks[join].instructions {
            super::super::super::super::checked_inert_case_scalar(module, f, instruction)?;
            if instruction_failure_atomicity(&f.instructions[instruction].operation)
                != FailureAtomicity::Infallible
            {
                return Err(fail_join_report("fallible/call cut held"));
            }
            report
                .pre_execution_sites
                .push(ValidatedPreExecutionCleanupSite {
                    site: FailureSite::Instruction {
                        block: join,
                        instruction,
                    },
                    actions: frame.cleanup_actions(),
                });
            if derive_failure_cleanup_site(module, f, join, instruction, &frame)?.is_some() {
                return Err(fail_join_report("unexpected failure site"));
            }
            let next = apply_instruction_ownership_under(
                module,
                f,
                join,
                instruction,
                &frame,
                PlanAuthority::of(module),
            )?;
            if next != frame {
                return Err(fail_join_report(
                    "join step changed complete conditional frame",
                ));
            }
            frame = next;
            header_steps.push(instruction);
        }
        validate_authority_at_terminator(module, f, tag, &frame)?;
        frame.validate_invariant()?;
        if frame != *edge.frame() {
            return Err(fail_join_report(
                "conditional incoming order/root frame changed",
            ));
        }
        report
            .pre_execution_sites
            .push(ValidatedPreExecutionCleanupSite {
                site: FailureSite::Terminator { block: join },
                actions: frame.cleanup_actions(),
            });
        push_normal_terminal(&mut report, join, NormalTerminalKind::ControlFlow)?;
        // SOURCE: actual ConstructSum fixes this origin's variant; actual named Switch covers it.
        // Hence its default is infeasible under this checked source. Its real fatal policy is
        // still observed, separately indexed by origin, never executable cleanup authority.
        let invalid = &f.blocks[default];
        let default_term = &invalid.terminator.as_ref().unwrap().operation;
        if !invalid.instructions.is_empty()
            || !invalid.params.is_empty()
            || !matches!(default_term,Terminator::AbortInvalidSumTag {layout,observed_tag}if *layout==publication.layout()&&*observed_tag==tag)
        {
            return Err(fail_join_report(
                "default is not the exact actual fatal tag/layout",
            ));
        }
        validate_authority_at_terminator(module, f, tag, &frame)?;
        report
            .pre_execution_sites
            .push(ValidatedPreExecutionCleanupSite {
                site: FailureSite::Terminator { block: default },
                actions: frame.cleanup_actions(),
            });
        let fatal = exceptional_terminal(default, default_term, &frame)
            .ok_or_else(|| fail_join_report("fatal policy absent"))?;
        if fatal.policy() != ExceptionalTerminalPolicy::ProcessFatal || !fatal.actions().is_empty()
        {
            return Err(fail_join_report("fatal terminal policy changed"));
        }
        push_exceptional_terminal(&mut report, fatal)?;
        validate_report_shape(f, &report, &HashSet::from([join, default]))?;
        let sites: HashSet<_> = report.pre_execution_sites.iter().map(|r| r.site).collect();
        if sites.len() != header_steps.len() + 2 || sites.len() != report.pre_execution_sites.len()
        {
            return Err(fail_join_report("pre-execution coverage missing/duplicate"));
        }
        paths.push(ConditionalJoinPath {
            origin: edge.edge(),
            case_edge: guard.edge,
            variant,
            whole_owner,
            empty_marker,
            join,
            default,
            header_steps,
            report,
        });
    }
    if paths.len() != 2 {
        return Err(fail_join_report("both actual constructor origins required"));
    }
    let covered: HashSet<_> = dispatch
        .guards
        .iter()
        .map(|g| g.target)
        .chain([join, default])
        .collect();
    let reported_blocks: Vec<_> = f
        .blocks
        .iter()
        .filter_map(|(b, _)| covered.contains(&b).then_some(b))
        .collect();
    let prefix_blocks: Vec<_> = f
        .blocks
        .iter()
        .filter_map(|(b, _)| (!covered.contains(&b)).then_some(b))
        .collect();
    let expected_prefix: HashSet<_> = backing
        .edges
        .iter()
        .map(|e| e.edge().source)
        .chain([f.entry_block.unwrap()])
        .collect();
    if reported_blocks.len() != 4
        || prefix_blocks.len() != 3
        || prefix_blocks.iter().copied().collect::<HashSet<_>>() != expected_prefix
    {
        return Err(fail_join_report(
            "scope differs from actual seven-block witness",
        ));
    }
    let group = direct.members.clone();
    Ok(ConditionalJoinReports {
        source,
        paths,
        reported_blocks,
        prefix_blocks,
        group,
    })
}
