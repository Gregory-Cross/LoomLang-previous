//! PROPOSED K4b bounded actual Case transfer and complete prefix frames.
//! No all-alias/full-function B3, terminal/engine custody or activation.
use super::*;
use crate::lir::function::OwnedOrigin;
use crate::lir::ids::SumConsumeId;
use crate::lir::provenance::AggregateResultOwnership;

pub struct CaseTransition {
    variant: SumVariant,
    source_edge: CfgEdgeId,
    case_edge: CfgEdgeId,
    instruction: Option<InstId>,
    consumed_parent: Option<OwnershipAtomId>,
    empty_consumed: bool,
    payload: Vec<ValueId>,
    after: CfgOwnershipFrame,
}
impl CaseTransition {
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn source_edge(&self) -> CfgEdgeId {
        self.source_edge
    }
    pub fn case_edge(&self) -> CfgEdgeId {
        self.case_edge
    }
    pub fn instruction(&self) -> Option<InstId> {
        self.instruction
    }
    pub fn consumed_parent(&self) -> Option<OwnershipAtomId> {
        self.consumed_parent
    }
    pub fn empty_marker_consumed(&self) -> bool {
        self.empty_consumed
    }
    pub fn payload(&self) -> &[ValueId] {
        &self.payload
    }
    pub fn cleanup_after(&self) -> Vec<CleanupAction> {
        self.after.cleanup_actions()
    }
    pub fn logical_group_still_live(&self) -> bool {
        false
    }
}
pub struct CaseTransitionsAnalysis<'p> {
    source: CaseDispatchGuardsAnalysis<'p>,
    transitions: Vec<CaseTransition>,
}
impl CaseTransitionsAnalysis<'_> {
    pub fn source(&self) -> &CaseDispatchGuardsAnalysis<'_> {
        &self.source
    }
    pub fn transitions(&self) -> &[CaseTransition] {
        &self.transitions
    }
    pub fn case_transition_examined(&self) -> bool {
        true
    }
    pub fn bounded_case_prefix_frames_examined(&self) -> bool {
        true
    }
    pub fn bounded_direct_member_reuse_examined(&self) -> bool {
        true
    }
    pub fn full_function_liveness_examined(&self) -> bool {
        false
    }
    pub fn all_aliases_b3_examined(&self) -> bool {
        false
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn bad(reason: &str) -> anyhow::Error {
    anyhow!("K4CaseTransition: {reason}")
}
fn checked_owned_case(
    module: &LirModule,
    f: &LirFunction,
    direct: &DirectConstructorJoinDeclaration,
    edge: &DirectConstructorJoinEdge,
    instruction: InstId,
    consume: SumConsumeId,
) -> Result<Vec<OwnershipAtomId>> {
    let p = edge.source();
    let (parent, _) = p
        .whole_owner()
        .ok_or_else(|| bad("owned Case has no actual parent"))?;
    let data = &f.instructions[instruction];
    let Instruction::ConsumeSumVariant {
        consume: actual,
        values,
    } = &data.operation
    else {
        return Err(bad("actual Case consume missing"));
    };
    let record = f
        .ownership_provenance
        .sum_consumes
        .get(consume)
        .ok_or_else(|| bad("Case consume record missing"))?;
    let layout = &module.materialized_sum_layouts[p.layout()];
    let region = &layout.variant_regions[p.variant().ordinal()];
    if *actual != consume
        || record.source_bundle != p.bundle().ok_or_else(|| bad("source bundle missing"))?
        || record.parent_atom != parent
        || record.layout != p.layout()
        || record.variant != p.variant()
        || values.as_slice() != &direct.members[region.component_range.clone()]
        || record.results.len() != region.component_range.len()
        || data.results.len() != record.results.len()
    {
        return Err(bad("Case record/source/complete active payload differs"));
    }
    // SOURCE: source parent/bundle/leaf authority came from the unchanged binder.
    // Validate real child SSA/metadata with unchanged strict owner/token helpers.
    let mut children = Vec::new();
    let mut fields = Vec::new();
    for (field, (&result, plan)) in data.results.iter().zip(record.results.iter()).enumerate() {
        let source_index = region.component_range.start + field;
        let input = &f.values[direct.members[source_index]];
        let output = &f.values[result];
        if usize::from(plan.field) != field
            || plan.representation != input.representation
            || output.representation != input.representation
            || output.lir_type != input.lir_type
        {
            return Err(bad("Case result logical type/representation/field differs"));
        }
        match module.representations.ownership_shape(input.representation) {
            crate::lir::module::OwnershipShape::Trivial => {
                if !matches!(plan.ownership, AggregateResultOwnership::Trivial)
                    || output.ownership != ValueOwnership::Trivial
                    || output.ownership_atom.is_some()
                {
                    return Err(bad("trivial Case child acquired ownership"));
                }
                fields.push(None);
            }
            _ => {
                if output.lir_type != crate::lir::types::LirType::EnvironmentRef
                    || module.representations.entries[input.representation]
                        .kind
                        .callable_signature()
                        .is_none()
                {
                    return Err(bad(
                        "only ordinary owned callable children in this bounded Case",
                    ));
                }
                let AggregateResultOwnership::Transferred {
                    source_atom,
                    result_atom,
                } = plan.ownership
                else {
                    return Err(bad("Case managed child is not a real transfer"));
                };
                if source_atom != parent
                    || crate::lir::ownership_validator::owned_value_atom_checked(None, f, result)?
                        != Some(result_atom)
                    || !matches!(output.ownership,ValueOwnership::Owned {origin:OwnedOrigin::SumCase{source,variant,field:actual_field}} if source==parent && variant==p.variant() && usize::from(actual_field)==field)
                    || !matches!(f.ownership_provenance.atoms[result_atom].origin,OwnershipAtomOrigin::Owned {source:OwnershipAtomSource::SumCase {source,variant,field:actual_field},..} if source==parent && variant==p.variant() && usize::from(actual_field)==field)
                    || children.contains(&result_atom)
                {
                    return Err(bad("Case child atom/origin/source differs"));
                }
                let original = p.components()[source_index]
                    .source()
                    .ok_or_else(|| bad("actual Case payload source absent"))?;
                if output.environment_origin != f.values[original].environment_origin {
                    return Err(bad(
                        "Case child environment origin differs from actual payload",
                    ));
                }
                owned_token(f, result_atom)?;
                children.push(result_atom);
                fields.push(Some(result_atom));
            }
        }
    }
    if children.len() != 1 {
        return Err(bad("one actual managed Case child in this bounded witness"));
    }
    let mut bundles = f.ownership_provenance.bundles.values().filter(|b| {
        b.values.as_slice() == data.results.as_slice()
            && b.representation == region.representation
            && b.ownership_atom.expand() == Some(children[0])
            && b.field_atoms.len() == fields.len()
            && b.field_atoms
                .iter()
                .zip(&fields)
                .all(|(a, b)| a.expand() == *b)
            && data.results.iter().zip(&fields).all(|(&value, atom)| {
                atom.is_none_or(|atom| {
                    crate::lir::ownership_validator::bundle_authorizes_value(b, value, atom)
                })
            })
    });
    if bundles.next().is_none() || bundles.next().is_some() {
        return Err(bad("Case results need one canonical payload bundle"));
    }
    Ok(children)
}
pub fn analyze_case_transitions(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<CaseTransitionsAnalysis<'_>> {
    let source = consuming_case_guards(module, declaration)?;
    let backing = &source.source;
    let direct = &backing.declaration.direct;
    let f = &module.functions[direct.function];
    for &instruction in &f.blocks[direct.destination].instructions {
        let data = &f.instructions[instruction];
        if !matches!(
            data.operation,
            Instruction::IConst { .. } | Instruction::IAddWrapping { .. }
        ) || data.results.iter().any(|r| {
            f.values[*r].ownership != ValueOwnership::Trivial
                || f.values[*r].ownership_atom.is_some()
        }) {
            return Err(bad("join header must be pure and ownership-free"));
        }
    }
    let mut transitions = Vec::new();
    let mut consumes = HashSet::new();
    for guard in &source.guards {
        let edge = backing
            .edges
            .iter()
            .find(|e| e.source().variant() == guard.variant)
            .ok_or_else(|| bad("actual Case origin missing"))?;
        let layout = &module.materialized_sum_layouts[edge.source().layout()];
        let region = &layout.variant_regions[guard.variant.ordinal()];
        let parent = edge.source().whole_owner().map(|p| p.0);
        let empty = parent.is_none();
        let mut after = edge.frame().clone();
        let mut transferred = empty;
        let mut consume_instruction = None;
        let mut payload = if empty {
            direct.members[region.component_range.clone()].to_vec()
        } else {
            Vec::new()
        };
        if empty
            && (edge.source().state() != ConstructorPublicationState::RecordedEmptySource
                || !edge.known_empty_marker_transported())
        {
            return Err(bad("Right Case requires its real zero-width marker"));
        }
        for (index, &instruction) in f.blocks[guard.target].instructions.iter().enumerate() {
            let data = &f.instructions[instruction];
            let mut stale = false;
            visit_instruction(&data.operation, |value, role| {
                if let Some(member) = direct.members.iter().position(|v| *v == value) {
                    let empty_payload = empty
                        && region.component_range.contains(&member)
                        && matches!(role, OperandRole::ScalarRead)
                        && module
                            .representations
                            .ownership_shape(f.values[value].representation)
                            == crate::lir::module::OwnershipShape::Trivial;
                    if transferred && !empty_payload {
                        stale = true;
                    }
                }
            });
            if stale {
                return Err(bad("joined member reused after Case transfer"));
            }
            match &data.operation {
                Instruction::ConsumeSumVariant { consume, .. }
                    if !empty && index == 0 && !transferred =>
                {
                    let children =
                        checked_owned_case(module, f, direct, edge, instruction, *consume)?;
                    if !consumes.insert(*consume) {
                        return Err(bad("Case record reused"));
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
                        return Err(bad("Case complete result/survivor frame differs"));
                    }
                    payload = data.results.to_vec();
                    transferred = true;
                    consume_instruction = Some(instruction);
                }
                Instruction::IConst { .. } | Instruction::IAddWrapping { .. } => {
                    if parent.is_some() && !transferred {
                        return Err(bad("owned Case must consume its actual parent first"));
                    }
                    if data.results.iter().any(|r| {
                        f.values[*r].ownership != ValueOwnership::Trivial
                            || f.values[*r].ownership_atom.is_some()
                    }) {
                        return Err(bad("pure Case result has ownership metadata"));
                    }
                    after = apply_instruction_ownership_under(
                        module,
                        f,
                        guard.target,
                        instruction,
                        &after,
                        PlanAuthority::of(module),
                    )?;
                }
                _ => return Err(bad("operation needs a later Case/liveness/failure proof")),
            }
        }
        if !transferred || (!empty && consume_instruction.is_none()) {
            return Err(bad("actual owned Case consume required"));
        }
        if empty && after != *edge.frame() {
            return Err(bad("empty Case changed the unrelated owner frame"));
        }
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
        return Err(bad("unbound or repeated Case records remain"));
    }
    Ok(CaseTransitionsAnalysis {
        source,
        transitions,
    })
}

fn consuming_case_guards(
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
    let mut reads = Vec::new();
    for block in [join, guards[0].target, guards[1].target, *default_target] {
        for &instruction in &f.blocks[block].instructions {
            let operation = &f.instructions[instruction].operation;
            if !matches!(
                operation,
                Instruction::IConst { .. }
                    | Instruction::IAddWrapping { .. }
                    | Instruction::ConsumeSumVariant { .. }
                    | Instruction::Release { .. }
                    | Instruction::BorrowProjection { .. }
            ) {
                return Err(invalid_case(
                    "operation requires separate Case transfer or failure proof",
                ));
            }
            let mut error = None;
            visit_instruction(operation, |value, role| {
                let Some(index) = direct.members.iter().position(|v| *v == value) else {
                    return;
                };
                if index == 0 {
                    error = Some(invalid_case("tag used as a payload"));
                    return;
                }
                let required = if layout.variant_regions[0].component_range.contains(&index) {
                    SumVariant::Left
                } else if layout.variant_regions[1].component_range.contains(&index) {
                    SumVariant::Right
                } else {
                    error = Some(invalid_case("payload index outside exact layout"));
                    return;
                };
                let observed = guards.iter().find(|g| g.target == block).map(|g| g.variant);
                if observed != Some(required) {
                    error = Some(invalid_case(
                        "payload use is not preceded by its actual Case guard",
                    ));
                    return;
                }
                reads.push(CasePayloadRead {
                    block,
                    instruction,
                    value,
                    required,
                    role,
                });
            });
            if let Some(error) = error {
                return Err(error);
            }
        }
        let mut invalid_use = false;
        visit_terminator(
            &f.blocks[block].terminator.as_ref().unwrap().operation,
            |value, role| {
                if direct.members.contains(&value)
                    && !(value == tag && matches!(role, OperandRole::SumTag))
                {
                    invalid_use = true;
                }
            },
        );
        if invalid_use {
            return Err(invalid_case("unguarded payload terminator use"));
        }
    }
    // SOURCE: this is guard backing only. Actual ownership transitions are
    // checked separately; no terminal cleanup or custody is issued here.
    let _ = discriminant;
    Ok(CaseDispatchGuardsAnalysis {
        source,
        guards,
        reads,
    })
}

#[path = "case_transitions/case_liveness.rs"]
mod case_liveness;
pub use case_liveness::{CaseLivePath, CaseLivenessAnalysis, analyze_case_liveness};

pub use case_liveness::{CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals};

pub use case_liveness::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use case_liveness::{PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports};
