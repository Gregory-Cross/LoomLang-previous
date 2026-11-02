//! PROPOSED K4a: actual Case dispatch and before-use guard observations only.
//! No Case transfer, post-Case liveness, Transferred-state/read or engine token.
use super::*;
use crate::lir::ownership_validator::operand_uses::{
    OperandRole, visit_instruction, visit_terminator,
};
use crate::lir::ownership_validator::{EntryGuardSite, semantic_successor_edges};

pub struct CaseDispatchEdge {
    edge: CfgEdgeId,
    target: BlockId,
    variant: SumVariant,
    tag: ValueId,
}
impl CaseDispatchEdge {
    pub fn edge(&self) -> CfgEdgeId {
        self.edge
    }
    pub fn target(&self) -> BlockId {
        self.target
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn tag(&self) -> ValueId {
        self.tag
    }
}
pub struct CasePayloadRead {
    block: BlockId,
    instruction: InstId,
    value: ValueId,
    required: SumVariant,
    role: OperandRole,
}
impl CasePayloadRead {
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn value(&self) -> ValueId {
        self.value
    }
    pub fn required(&self) -> SumVariant {
        self.required
    }
    pub fn role(&self) -> OperandRole {
        self.role
    }
}
pub struct CaseDispatchGuardsAnalysis<'p> {
    source: TwoUnrelatedConstructorJoinAnalysis<'p>,
    guards: Vec<CaseDispatchEdge>,
    reads: Vec<CasePayloadRead>,
}
impl CaseDispatchGuardsAnalysis<'_> {
    pub fn source(&self) -> &TwoUnrelatedConstructorJoinAnalysis<'_> {
        &self.source
    }
    pub fn guards(&self) -> &[CaseDispatchEdge] {
        &self.guards
    }
    pub fn payload_reads(&self) -> &[CasePayloadRead] {
        &self.reads
    }
    pub fn case_dispatch_examined(&self) -> bool {
        true
    }
    pub fn case_consumption_examined(&self) -> bool {
        false
    }
    pub fn post_case_liveness_examined(&self) -> bool {
        false
    }
    pub fn transferred_reuse_examined(&self) -> bool {
        false
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn read_capability_issued(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
// SOURCE: extend only the actual prefix shape to a Case suffix. Shared helpers
// prove every source/cut/frame/phi fact; no projected/copied LIR is checked.
fn checked_case_prefix(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<TwoUnrelatedConstructorJoinAnalysis<'_>> {
    let direct = &declaration.direct;
    let refusal = match crate::lir::validator::LirValidator::validate(module) {
        Err(e) => match e.downcast_ref::<ProvenanceError>() {
            Some(ProvenanceError::ManagedBundleHasNoAtom(b)) => *b,
            _ => return Err(e),
        },
        Ok(()) => {
            return Err(fail(
                "this bounded witness requires its unchanged ordinary empty gate",
            ));
        }
    };
    let f = module
        .functions
        .get(direct.function)
        .ok_or_else(|| fail("function absent"))?;
    // SOURCE: recognize the complete source table BEFORE replay. Every other
    // atomless managed bundle retains the exact upstream shape diagnostic.
    let recognized_empty: HashSet<_> = f
        .ownership_provenance
        .bundles
        .iter()
        .filter_map(|(b, _)| direct_join_empty_shape(module, f, b).then_some(b))
        .collect();
    let no_empty_shapes = HashSet::new();
    for (id, body) in module.functions.iter() {
        direct_join_observed_shapes(
            module,
            body,
            if id == direct.function {
                &recognized_empty
            } else {
                &no_empty_shapes
            },
        )
        .map_err(|e| e.context(format!("Function %{} ownership", body.name)))?;
    }
    let entry = f.entry_block.ok_or_else(|| fail("entry absent"))?;
    let entry_block = &f.blocks[entry];
    if f.blocks.len() != 7
        || f.blocks
            .iter()
            .any(|(_, b)| b.origin != BlockOrigin::Semantic)
        || !entry_block.instructions.is_empty()
    {
        return Err(fail("one initial semantic direct diamond required"));
    }
    let Terminator::Branch {
        condition,
        then_target,
        then_args,
        else_target,
        else_args,
    } = &entry_block
        .terminator
        .as_ref()
        .ok_or_else(|| fail("branch absent"))?
        .operation
    else {
        return Err(fail("runtime branch required"));
    };
    if then_target == else_target
        || *then_target == entry
        || *else_target == entry
        || !then_args.is_empty()
        || !else_args.is_empty()
        || !entry_block.params.contains(condition)
    {
        return Err(fail(
            "distinct direct alternatives and runtime entry predicate required",
        ));
    }
    let join = f
        .blocks
        .get(direct.destination)
        .ok_or_else(|| fail("join absent"))?;
    if [entry, *then_target, *else_target].contains(&direct.destination) {
        return Err(fail("Case join aliases a source block"));
    }
    if direct.members.is_empty()
        || join.params.len() != direct.members.len() + 2
        || join.params[..direct.members.len()] != direct.members
        || join.params.get(direct.members.len()) != Some(&direct.unrelated)
        || join.params.last() != Some(&declaration.additional)
    {
        return Err(fail(
            "complete destination group plus unrelated parameter required",
        ));
    }
    if direct.members.iter().any(|v| {
        f.values[*v].ownership != ValueOwnership::Trivial || f.values[*v].ownership_atom.is_some()
    }) {
        return Err(fail(
            "joined lanes must carry no unconditional owner or borrow authority",
        ));
    }
    // This narrow adapter binds actual fresh ordinary call births, rather than
    // trusting repeated numeric tokens across the two disjoint alternatives.
    let mut call_atoms = HashSet::new();
    let mut call_tokens = HashSet::new();
    for (_, data) in f.instructions.iter() {
        if matches!(data.operation, Instruction::CallStatic { .. }) {
            if data.results.len() != 1 {
                return Err(fail("one ordinary owned result per source call required"));
            }
            let atom = owned_local_value_atom_for_phi(f, data.results[0])?;
            if !matches!(
                f.ownership_provenance.atoms[atom].origin,
                OwnershipAtomOrigin::Owned {
                    source: OwnershipAtomSource::CallResult,
                    ..
                }
            ) || !call_atoms.insert(atom)
                || !call_tokens.insert(owned_token(f, atom)?)
            {
                return Err(fail("ordinary call source/token repeated or mismatched"));
            }
        }
    }
    if direct.incoming.len() != 2 {
        return Err(fail("missing incoming edge fact"));
    }
    if declaration.additional == direct.unrelated
        || declaration.incoming.len() != 2
        || direct.incoming.iter().any(|edge| {
            declaration
                .incoming
                .iter()
                .filter(|v| v.edge == edge.edge)
                .count()
                != 1
        })
    {
        return Err(fail("two unrelated destination/edge coverage differs"));
    }
    let additional_destination = DirectConstructorJoinDeclaration {
        function: direct.function,
        destination: direct.destination,
        members: Vec::new(),
        unrelated: declaration.additional,
        incoming: Vec::new(),
    };
    let additional_phi = checked_phi_destination(f, &additional_destination)?;
    let mut additions = Vec::new();
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    let mut empty = HashSet::new();
    let mut layout = None;
    let phi = checked_phi_destination(f, direct)?;
    if phi == additional_phi || owned_token(f, phi)? == owned_token(f, additional_phi)? {
        return Err(fail("two unrelated destinations alias an owner/token"));
    }
    for incoming in &direct.incoming {
        let additional_incoming = declaration
            .incoming
            .iter()
            .find(|v| v.edge == incoming.edge)
            .ok_or_else(|| fail("additional incoming absent"))?;
        if incoming.edge.successor_ordinal != 0
            || ![*then_target, *else_target].contains(&incoming.edge.source)
            || !seen.insert(incoming.edge)
        {
            return Err(fail("incoming edge identity/coverage differs"));
        }
        let block = &f.blocks[incoming.edge.source];
        if !block.params.is_empty() {
            return Err(fail("arm parameters require an earlier edge proof"));
        }
        let Terminator::Jump { target, args } = &block
            .terminator
            .as_ref()
            .ok_or_else(|| fail("direct jump absent"))?
            .operation
        else {
            return Err(fail("promotion and parallel ordinals remain held"));
        };
        let (publication, mut frame) = observe_arm(module, direct.function, incoming.edge.source)?;
        if *target != direct.destination
            || publication.bundle != Some(incoming.bundle)
            || args.len() != join.params.len()
            || args[..direct.members.len()] != f.instructions[publication.instruction].results[..]
            || args.get(direct.members.len()) != Some(&incoming.unrelated)
            || args.last() != Some(&additional_incoming.unrelated)
        {
            return Err(fail(
                "complete tuple/birth/unrelated direct binding differs",
            ));
        }
        if layout.is_some_and(|l| l != publication.layout) {
            return Err(fail("incoming layouts differ"));
        }
        layout = Some(publication.layout);
        if publication.state == ConstructorPublicationState::RecordedEmptySource {
            if !direct_join_empty_shape(module, f, incoming.bundle) {
                return Err(fail("K1 seven-condition direct empty recognition failed"));
            }
            empty.insert(incoming.bundle);
        } else if publication.state != ConstructorPublicationState::RecordedOwnedSource {
            return Err(fail("owned source unavailable"));
        }
        let unrelated_source = owned_local_value_atom_for_phi(f, incoming.unrelated)?;
        if f.values[incoming.unrelated].representation != f.values[direct.unrelated].representation
        {
            return Err(fail("unrelated phi representation differs"));
        }
        let additional_source = owned_local_value_atom_for_phi(f, additional_incoming.unrelated)?;
        if additional_source == unrelated_source
            || f.values[additional_incoming.unrelated].representation
                != f.values[declaration.additional].representation
        {
            return Err(fail("additional unrelated source/representation differs"));
        }
        let source_exit = frame.clone();
        // SOURCE: rename both actual owners IN PLACE. Their acquisition order
        // may differ across alternatives; no sorting/commutation is performed.
        frame.rename(incoming.edge, unrelated_source, phi)?;
        frame.rename(incoming.edge, additional_source, additional_phi)?;
        let cut = publication
            .position
            .ok_or_else(|| fail("source cut missing"))?;
        let edge = DirectConstructorJoinEdge {
            publication,
            edge: incoming.edge,
            unrelated: incoming.unrelated,
            unrelated_source,
            unrelated_phi: phi,
            frame,
            cut,
        };
        let additional = AdditionalConstructorJoinEdge {
            edge: incoming.edge,
            value: additional_incoming.unrelated,
            source: additional_source,
            phi: additional_phi,
            source_exit,
        };
        verify_two_edge(&edge, &additional)?;
        edges.push(edge);
        additions.push(additional);
    }
    if empty != recognized_empty
        || empty.len() != 1
        || !empty.contains(&refusal)
        || edges
            .iter()
            .filter(|e| e.source().state() == ConstructorPublicationState::RecordedOwnedSource)
            .count()
            != 1
        || edges[0].source().variant() == edges[1].source().variant()
    {
        return Err(fail(
            "one owned and one known-empty opposite alternative required",
        ));
    }
    let no_empty = HashSet::new();
    for (id, body) in module.functions.iter() {
        direct_join_observed_shapes(
            module,
            body,
            if id == direct.function {
                &empty
            } else {
                &no_empty
            },
        )?;
        validate_referenced_cleanup_plans(body)?;
        OwnershipValidator::validate_interprocedural_contracts(module, body)?;
        if id != direct.function {
            OwnershipValidator::validate_function_after_bundle_shapes(
                module,
                id,
                body,
                PlanAuthority::of(module),
            )?;
        }
    }
    check_two_phis(f, direct, &edges, &additions)?;
    let relation = assemble_direct_constructor_join(direct.destination.as_u32() as usize, &edges)?;
    Ok(TwoUnrelatedConstructorJoinAnalysis {
        module,
        declaration,
        edges,
        additions,
        relation,
        ordinary_refusal: refusal,
    })
}

fn invalid_case(reason: &str) -> anyhow::Error {
    anyhow!("K4CaseGuard: {reason}")
}
// SOURCE Q53-F01: only these exact scalar steps can retain the complete
// prefix frames. The legacy scalar transition only publishes owned results;
// these checked operands/results carry neither ownership nor stack-root state.
pub(super) fn checked_inert_case_scalar(
    module: &LirModule,
    function: &LirFunction,
    instruction: InstId,
) -> Result<()> {
    let data = &function.instructions[instruction];
    match &data.operation {
        Instruction::IConst { .. } | Instruction::IAddWrapping { .. } => {}
        _ => {
            return Err(invalid_case(
                "operation requires separate Case transfer or failure proof",
            ));
        }
    }
    if data.results.len() != 1 {
        return Err(invalid_case("scalar suffix needs exactly one result"));
    }
    let scalar = |value: ValueId, result: bool| -> Result<()> {
        let value = &function.values[value];
        let representation = module.representations.builtins.machine_i64;
        let shape = &module.representations.entries[representation];
        if value.lir_type != crate::lir::types::LirType::I64
            || value.representation != representation
            || value.ownership != ValueOwnership::Trivial
            || value.ownership_atom.is_some()
            || value.environment_origin.is_some()
            || shape.ownership != crate::lir::module::OwnershipClass::Trivial
            || shape.components.as_slice() != [crate::lir::types::LirType::I64]
        {
            return Err(invalid_case(if result {
                "scalar suffix result metadata is not inert machine I64"
            } else {
                "scalar suffix operand metadata is not inert machine I64"
            }));
        }
        Ok(())
    };
    let result = data.results[0];
    scalar(result, true)?;
    if function.values[result].definition
        != (crate::lir::function::ValueDefinition::InstructionResult {
            instruction,
            index: 0,
        })
    {
        return Err(invalid_case("scalar suffix result definition mismatch"));
    }
    // SOURCE: reuse the exact legacy publication query, on the same module.
    if crate::lir::ownership_validator::owned_value_atom_checked(Some(module), function, result)?
        .is_some()
    {
        return Err(invalid_case(
            "scalar suffix unexpectedly publishes ownership",
        ));
    }
    match &data.operation {
        Instruction::IConst { .. } => {} // Enum form has exactly zero operands.
        Instruction::IAddWrapping { lhs, rhs } => {
            // Exactly two; repeats count.
            scalar(*lhs, false)?;
            scalar(*rhs, false)?;
        }
        _ => unreachable!(),
    }
    Ok(())
}
pub fn analyze_case_dispatch_guards(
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
            checked_inert_case_scalar(module, f, instruction)?;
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
    // SOURCE: header/arms are pure and infallible here; saved full join frames
    // still describe S/U/V immediately before Case, never terminal cleanup.
    let _ = discriminant;
    Ok(CaseDispatchGuardsAnalysis {
        source,
        guards,
        reads,
    })
}

// PROPOSED: bounded actual Case transitions, observation only.
mod case_transitions;
pub use case_transitions::{CaseTransition, CaseTransitionsAnalysis, analyze_case_transitions};

pub use case_transitions::{CaseLivePath, CaseLivenessAnalysis, analyze_case_liveness};

pub use case_transitions::{CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals};

pub use case_transitions::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use case_transitions::{PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports};
