//! PROPOSED K4c: two actual straight-line Case paths, checked lexical aliases.
//! No general CFG/loop/epoch/all-alias or engine/terminal custody admission.
use super::*;
use crate::lir::function::ValueDefinition;
use crate::lir::ids::BorrowRegionId;
use crate::lir::provenance::{BorrowOrigin, BorrowRoot};
use crate::lir::types::{BorrowSource, LirType};

pub struct CaseLivePath {
    variant: SumVariant,
    block: BlockId,
    steps: Vec<InstId>,
    projections: Vec<ValueId>,
    required_live: Vec<OwnershipAtomId>,
}
impl CaseLivePath {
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
    pub fn required_live_owners(&self) -> &[OwnershipAtomId] {
        &self.required_live
    }
}
pub struct CaseLivenessAnalysis<'p> {
    source: CaseTransitionsAnalysis<'p>,
    paths: Vec<CaseLivePath>,
}
impl CaseLivenessAnalysis<'_> {
    pub fn source(&self) -> &CaseTransitionsAnalysis<'_> {
        &self.source
    }
    pub fn paths(&self) -> &[CaseLivePath] {
        &self.paths
    }
    pub fn bounded_paths_examined(&self) -> bool {
        true
    }
    pub fn bounded_old_group_reuse_examined(&self) -> bool {
        true
    }
    pub fn child_and_survivors_live_to_boundary(&self) -> bool {
        true
    }
    pub fn one_case_issuance_examined(&self) -> bool {
        true
    }
    pub fn all_aliases_b3_examined(&self) -> bool {
        false
    }
    pub fn full_function_liveness_examined(&self) -> bool {
        false
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn fail_live(reason: &str) -> anyhow::Error {
    anyhow!("K4CaseLiveness: {reason}")
}
fn live_root(
    module: &LirModule,
    f: &LirFunction,
    instruction: InstId,
    value: ValueId,
) -> Result<(OwnershipAtomId, Option<BorrowRegionId>)> {
    match f.values[value].ownership {
        ValueOwnership::Owned { .. } => {
            let atom =
                crate::lir::ownership_validator::owned_value_atom_checked(Some(module), f, value)?
                    .ok_or_else(|| fail_live("projection input has no owned authority"))?;
            owned_token(f, atom)?;
            Ok((atom, None))
        }
        ValueOwnership::Borrowed { .. } => {
            let region = crate::lir::ownership_validator::value_borrow_region(f, value)?
                .ok_or_else(|| fail_live("projection input has no borrow region"))?;
            let root =
                crate::lir::ownership_validator::borrow_region_root_at_use(f, instruction, region)
                    .map_err(|e| e.context("K4CaseLiveness: input borrow lineage invalid"))?;
            let BorrowRoot::OwnedAtom(owner) = root else {
                return Err(fail_live(
                    "external/static/stack projection roots need a later slice",
                ));
            };
            Ok((owner, Some(region)))
        }
        _ => Err(fail_live(
            "projection input is outside live owned/lexical-borrow scope",
        )),
    }
}
fn checked_projection(
    module: &LirModule,
    f: &LirFunction,
    block: BlockId,
    instruction: InstId,
    input: ValueId,
    frame: &CfgOwnershipFrame,
) -> Result<ValueId> {
    let data = &f.instructions[instruction];
    if data.results.len() != 1 {
        return Err(fail_live("projection needs exactly one actual result"));
    }
    let result = data.results[0];
    let before = &f.values[input];
    let output = &f.values[result];
    let input_shape = &module.representations.entries[before.representation];
    let output_shape = &module.representations.entries[output.representation];
    if before.lir_type != LirType::EnvironmentRef
        || output.lir_type != LirType::EnvironmentRef
        || input_shape.kind.callable_signature().is_none()
        || output_shape.kind.callable_signature() != input_shape.kind.callable_signature()
        || output_shape.ownership != crate::lir::module::OwnershipClass::BorrowableReference
        || output.ownership
            != (ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            })
        || output.environment_origin != before.environment_origin
        || output.definition
            != (ValueDefinition::InstructionResult {
                instruction,
                index: 0,
            })
    {
        return Err(fail_live(
            "projection result/type/representation/origin differs from actual producer",
        ));
    }
    let (owner, parent) = live_root(module, f, instruction, input)?;
    let atom = output
        .ownership_atom
        .expand()
        .ok_or_else(|| fail_live("projection result atom absent"))?;
    let metadata = f
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or_else(|| fail_live("projection result atom missing"))?;
    let OwnershipAtomOrigin::Borrowed { region } = metadata.origin else {
        return Err(fail_live("projection result is not a real lexical borrow"));
    };
    if metadata.representation != Some(output.representation) {
        return Err(fail_live("projection atom representation differs"));
    }
    let root = crate::lir::ownership_validator::borrow_region_root_at_use(f, instruction, region)
        .map_err(|e| e.context("K4CaseLiveness: projection borrow lineage invalid"))?;
    if root != BorrowRoot::OwnedAtom(owner) {
        return Err(fail_live("projection root does not match actual input"));
    }
    let region_data = &f.ownership_provenance.regions[region];
    if region_data.parent.expand() != parent {
        return Err(fail_live("projection parent does not follow actual input"));
    }
    let BorrowOrigin::Projection { source, component } = region_data.origin else {
        return Err(fail_live(
            "projection has no actual source-bundle component",
        ));
    };
    let bundle = f
        .ownership_provenance
        .bundles
        .get(source)
        .ok_or_else(|| fail_live("projection source bundle absent"))?;
    let index = usize::from(component);
    if bundle.values.len() != bundle.field_atoms.len()
        || bundle.values.get(index) != Some(&input)
        || bundle.field_atoms.get(index).and_then(|a| a.expand()) != before.ownership_atom.expand()
    {
        return Err(fail_live(
            "projection source bundle does not bind actual input",
        ));
    }
    crate::lir::ownership_validator::validate_operand_in_frame(
        module,
        f,
        block,
        instruction,
        result,
        frame,
    )
    .map_err(|e| e.context("K4CaseLiveness: projected result root is not live"))?;
    Ok(result)
}
fn owner_order(frame: &CfgOwnershipFrame) -> Vec<OwnershipAtomId> {
    frame
        .acquisition_order
        .iter()
        .filter_map(|o| match o {
            CleanupObligation::OwnedAtom(atom) => Some(*atom),
            _ => None,
        })
        .collect()
}
pub fn analyze_case_liveness(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<CaseLivenessAnalysis<'_>> {
    // SOURCE: same real immutable module and exact existing source/guard checks.
    // This private adapter retains guard topology, and delegates all uses below.
    let mut source = liveness_case_guards(module, declaration)?;
    let backing = &source.source;
    let direct = &backing.declaration.direct;
    let f = &module.functions[direct.function];
    for &instruction in &f.blocks[direct.destination].instructions {
        super::super::checked_inert_case_scalar(module, f, instruction)?;
        let mut uses = Vec::new();
        visit_instruction(&f.instructions[instruction].operation, |v, r| {
            uses.push((v, r))
        });
        for (value, _) in uses {
            if direct.members.contains(&value) {
                return Err(fail_live("group use precedes its actual Case guard"));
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
    let mut transitions = Vec::new();
    let mut paths = Vec::new();
    let mut consumes = HashSet::new();
    for guard in &source.guards {
        let edge = backing
            .edges
            .iter()
            .find(|e| e.source().variant() == guard.variant)
            .ok_or_else(|| fail_live("Case origin absent"))?;
        let layout = &module.materialized_sum_layouts[edge.source().layout()];
        let region = &layout.variant_regions[guard.variant.ordinal()];
        let parent = edge.source().whole_owner().map(|p| p.0);
        let empty = parent.is_none();
        if empty
            && (edge.source().state() != ConstructorPublicationState::RecordedEmptySource
                || !edge.known_empty_marker_transported())
        {
            return Err(fail_live("empty path has no authentic source marker"));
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
        for (index, &instruction) in f.blocks[guard.target].instructions.iter().enumerate() {
            let data = &f.instructions[instruction];
            if transferred && matches!(data.operation, Instruction::ConsumeSumVariant { .. }) {
                return Err(fail_live(
                    "second whole-group Case consumption after transfer",
                ));
            }
            if !transferred
                && (index != 0 || !matches!(data.operation, Instruction::ConsumeSumVariant { .. }))
            {
                return Err(fail_live(
                    "owned path must start with its actual Case consume",
                ));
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
                        return Err(fail_live("consumed group tag/tuple/leaf reused after Case"));
                    }
                    if !region.component_range.contains(&member) {
                        return Err(fail_live("payload is outside its actual guarded variant"));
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
                    return Err(fail_live(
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
                .map_err(|e| e.context("K4CaseLiveness: actual operand root is unavailable"))?;
            }
            match &data.operation {
                Instruction::ConsumeSumVariant { consume, .. } if !transferred && index == 0 => {
                    let children =
                        checked_owned_case(module, f, direct, edge, instruction, *consume)?;
                    if !consumes.insert(*consume) {
                        return Err(fail_live("Case consume record reused"));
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
                        return Err(fail_live("actual Case complete frame differs"));
                    }
                    required = owner_order(&after);
                    payload = data.results.to_vec();
                    transferred = true;
                    consume_instruction = Some(instruction);
                }
                Instruction::IConst { .. } | Instruction::IAddWrapping { .. } => {
                    super::super::checked_inert_case_scalar(module, f, instruction)?;
                    let next = apply_instruction_ownership_under(
                        module,
                        f,
                        guard.target,
                        instruction,
                        &after,
                        PlanAuthority::of(module),
                    )?;
                    if next != after {
                        return Err(fail_live("pure step changed complete frame"));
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
                        return Err(fail_live("lexical projection changed complete frame"));
                    }
                    after = next;
                    if !checked_borrows.insert(result) {
                        return Err(fail_live("projection SSA result reused"));
                    }
                    projections.push(result);
                }
                Instruction::Release { .. } => {
                    return Err(fail_live("cleanup cut needs T/E and the private driver"));
                }
                _ => {
                    return Err(fail_live(
                        "call/fallible/publication or unsupported cut needs T/E and the private driver",
                    ));
                }
            }
            if required.iter().any(|a| !after.live_owned.contains(a))
                || parent.is_some_and(|p| after.live_owned.contains(&p))
            {
                return Err(fail_live(
                    "child/survivor liveness or consumed-parent state lost",
                ));
            }
            after.validate_invariant()?;
            steps.push(instruction);
        }
        if !transferred || (!empty && consume_instruction.is_none()) {
            return Err(fail_live("actual Case consume absent"));
        }
        if empty && after != *edge.frame() {
            return Err(fail_live("empty path changed complete survivor frame"));
        }
        paths.push(CaseLivePath {
            variant: guard.variant,
            block: guard.target,
            steps,
            projections,
            required_live: required,
        });
        transitions.push(CaseTransition {
            variant: guard.variant,
            source_edge: edge.edge(),
            case_edge: guard.edge,
            instruction: consume_instruction,
            consumed_parent: parent,
            empty_consumed: empty,
            payload,
            after,
        });
    }
    if f.ownership_provenance.sum_consumes.len() != consumes.len() {
        return Err(fail_live("unbound Case consume records remain"));
    }
    Ok(CaseLivenessAnalysis {
        source: CaseTransitionsAnalysis {
            source,
            transitions,
        },
        paths,
    })
}

fn liveness_case_guards(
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
        if matches!(
            f.blocks[arm.target]
                .terminator
                .as_ref()
                .map(|t| &t.operation),
            Some(Terminator::Return { .. })
        ) {
            return Err(fail_live("return cut needs T/E and the private driver"));
        }
        if !f.blocks[arm.target].params.is_empty()
            || !matches!(
                f.blocks[arm.target]
                    .terminator
                    .as_ref()
                    .map(|t| &t.operation),
                Some(Terminator::Trap { .. })
            )
        {
            return Err(invalid_case(
                "Case observation ends at parameter-free terminal arms",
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

#[path = "case_liveness/case_terminals.rs"]
mod case_terminals;

pub use case_terminals::{CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals};

pub use case_terminals::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use case_terminals::{PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports};
