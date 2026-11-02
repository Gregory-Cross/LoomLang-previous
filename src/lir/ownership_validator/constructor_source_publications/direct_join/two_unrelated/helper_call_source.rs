// PROPOSED T3b: original four-block caller through one real identity-helper call.
// Source transport observations only; no physical handoff, accepted module or engine.
use super::*;
use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueDefinition};
use crate::lir::managed_group_transaction::source_boundary::{
    CheckedIdentityBodyShape, check_unknown_tag_identity_body,
};
use crate::lir::ownership_validator::LirOwnershipContractError;
use crate::lir::types::{ParameterOwnership, ResultOwnership};
use crate::pcg::ids::CallableEntrySignatureId;

struct CheckedCallShape<'a> {
    helper: CheckedIdentityBodyShape<'a>,
    instruction: InstId,
    arguments: &'a [ValueId],
    results: &'a [ValueId],
}
#[derive(Debug)]
pub(crate) struct LocalCallEpoch {
    caller: LirFunctionId,
    call: InstId,
    helper: LirFunctionId,
}
pub(crate) struct HelperCallHistory {
    original: CfgEdgeId,
    variant: SumVariant,
    before: CfgOwnershipFrame,
    survivors: CfgOwnershipFrame,
    published: CfgOwnershipFrame,
    parent: Option<OwnershipAtomId>,
    old_leaf: Vec<OwnershipAtomId>,
    source_cut: usize,
    publication_cut: usize,
}
impl HelperCallHistory {
    pub(crate) fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub(crate) fn variant(&self) -> SumVariant {
        self.variant
    }
    pub(crate) fn whole_parent(&self) -> Option<OwnershipAtomId> {
        self.parent
    }
    pub(crate) fn source_leaf_atoms(&self) -> &[OwnershipAtomId] {
        &self.old_leaf
    }
    pub(crate) fn source_cut(&self) -> usize {
        self.source_cut
    }
    pub(crate) fn publication_cut(&self) -> usize {
        self.publication_cut
    }
    pub(crate) fn before_cleanup(&self) -> Vec<CleanupAction> {
        self.before.cleanup_actions()
    }
    pub(crate) fn survivors_cleanup(&self) -> Vec<CleanupAction> {
        self.survivors.cleanup_actions()
    }
    pub(crate) fn published_cleanup(&self) -> Vec<CleanupAction> {
        self.published.cleanup_actions()
    }
}
pub(crate) struct HelperCallSource<'a> {
    source: TwoUnrelatedConstructorJoinAnalysis<'a>,
    call: CheckedCallShape<'a>,
    epoch: Box<LocalCallEpoch>,
    histories: Vec<HelperCallHistory>,
}
impl std::fmt::Debug for HelperCallSource<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HelperCallSource")
            .field("call", &self.call.instruction)
            .finish_non_exhaustive()
    }
}
impl HelperCallSource<'_> {
    pub(crate) fn source(&self) -> &TwoUnrelatedConstructorJoinAnalysis<'_> {
        &self.source
    }
    pub(crate) fn helper(&self) -> &CheckedIdentityBodyShape<'_> {
        &self.call.helper
    }
    pub(crate) fn arguments(&self) -> &[ValueId] {
        self.call.arguments
    }
    pub(crate) fn result_tuple(&self) -> &[ValueId] {
        self.call.results
    }
    pub(crate) fn histories(&self) -> &[HelperCallHistory] {
        &self.histories
    }
    pub(crate) fn epoch(&self) -> &LocalCallEpoch {
        &self.epoch
    }
    pub(crate) fn require_same_epoch(&self, other: &LocalCallEpoch) -> Result<()> {
        if !std::ptr::eq(&*self.epoch, other) {
            return Err(anyhow!("T3b: stale local source-observation epoch"));
        }
        if other.caller != self.source.declaration().direct.function
            || other.call != self.call.instruction
            || other.helper != self.call.helper.function()
        {
            return Err(anyhow!("T3b: epoch source site differs"));
        }
        Ok(())
    }
    pub(crate) fn physical_handoff_available(&self) -> bool {
        false
    }
}
fn check_call_shape<'a>(
    module: &'a LirModule,
    declaration: &TwoUnrelatedConstructorJoinDeclaration,
    helper: LirFunctionId,
    protocol: CallableEntrySignatureId,
    instruction: InstId,
) -> Result<CheckedCallShape<'a>> {
    let checked = check_unknown_tag_identity_body(module, helper, protocol)
        .map_err(|e| anyhow!("T3b helper body unavailable: {e:?}"))?;
    let f = module
        .functions
        .get(declaration.direct.function)
        .ok_or_else(|| anyhow!("T3b caller absent"))?;
    let join = f
        .blocks
        .get(declaration.direct.destination)
        .ok_or_else(|| anyhow!("T3b join absent"))?;
    let data = f
        .instructions
        .get(instruction)
        .ok_or_else(|| anyhow!("T3b call absent"))?;
    if f.blocks.iter().last().map(|(id, _)| id) != Some(declaration.direct.destination)
        || f.instructions.iter().last().map(|(id, _)| id) != Some(instruction)
        || join.instructions.as_slice() != [instruction]
        || !matches!(
            join.terminator.as_ref().map(|t| &t.operation),
            Some(Terminator::Trap { .. })
        )
    {
        return Err(anyhow!(
            "T3b unavailable: one final CallStatic followed by original Trap required"
        ));
    }
    let Instruction::CallStatic { function, args } = &data.operation else {
        return Err(anyhow!(
            "T3b unavailable: indirect source adapter not supplied"
        ));
    };
    if *function != helper
        || args.as_slice() != declaration.direct.members.as_slice()
        || args.len() != checked.complete_return_lineage().len()
        || data.results.len() != args.len()
    {
        return Err(anyhow!(
            "T3b complete call/parameter/Return/result tuple differs"
        ));
    }
    let abi = checked.checked_abi().abi();
    for (lane, ((&argument, &result), parameter)) in
        args.iter().zip(&data.results).zip(&abi.params).enumerate()
    {
        let a = f
            .values
            .get(argument)
            .ok_or_else(|| anyhow!("T3b argument absent"))?;
        let r = f
            .values
            .get(result)
            .ok_or_else(|| anyhow!("T3b result absent"))?;
        if a.representation != parameter.representation
            || a.lir_type != parameter.ty
            || a.ownership != ValueOwnership::Trivial
            || a.ownership_atom.is_some()
            || r.definition
                != (ValueDefinition::InstructionResult {
                    instruction,
                    index: u16::try_from(lane)?,
                })
            || r.representation != abi.returns[lane].representation
            || r.lir_type != abi.returns[lane].ty
        {
            return Err(anyhow!("T3b actual tuple metadata differs at lane {lane}"));
        }
        let atom = match abi.returns[lane].ownership {
            ResultOwnership::Trivial => {
                if r.ownership != ValueOwnership::Trivial
                    || r.ownership_atom.is_some()
                    || r.environment_origin.is_some()
                {
                    return Err(anyhow!("T3b trivial result differs"));
                }
                None
            }
            ResultOwnership::Produced => {
                if r.ownership
                    != (ValueOwnership::Owned {
                        origin: OwnedOrigin::CallResult,
                    })
                    || r.environment_origin != Some(EnvironmentOrigin::RcHeap)
                {
                    return Err(anyhow!("T3b Produced result metadata differs"));
                }
                let atom = r
                    .ownership_atom
                    .expand()
                    .ok_or_else(|| anyhow!("T3b result atom absent"))?;
                let token = owned_token(f, atom)?;
                if f.ownership_provenance.atoms[atom].representation != Some(r.representation)
                    || !matches!(
                        f.ownership_provenance.atoms[atom].origin,
                        OwnershipAtomOrigin::Owned {
                            source: OwnershipAtomSource::CallResult,
                            ..
                        }
                    )
                    || f.values
                        .iter()
                        .any(|(id, v)| id != result && v.ownership_atom.expand() == Some(atom))
                    || f.ownership_provenance.atoms.iter().any(|(id, a)| {
                        id != atom
                            && matches!(a.origin,
                        OwnershipAtomOrigin::Owned{token:other,..}if other==token)
                    })
                {
                    return Err(anyhow!("T3b result atom/token aliases old source"));
                }
                Some(atom)
            }
            _ => return Err(anyhow!("T3b unavailable: non-produced result mode")),
        };
        if f.ownership_provenance
            .bundles
            .values()
            .filter(|b| {
                b.values.as_slice() == [result]
                    && b.representation == r.representation
                    && b.ownership_atom.expand() == atom
                    && b.field_atoms.len() == 1
                    && b.field_atoms[0].expand() == atom
            })
            .count()
            != 1
        {
            return Err(anyhow!("T3b result canonical bundle differs"));
        }
    }
    Ok(CheckedCallShape {
        helper: checked,
        instruction,
        arguments: args,
        results: &data.results,
    })
}
fn checked_call_prefix<'a>(
    module: &'a LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    call: &CheckedCallShape<'a>,
) -> Result<TwoUnrelatedConstructorJoinAnalysis<'a>> {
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
    if f.blocks.len() != 4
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
    if [entry, *then_target, *else_target].contains(&direct.destination)
        || join.instructions.as_slice() != [call.instruction]
        || !matches!(
            join.terminator.as_ref().map(|t| &t.operation),
            Some(Terminator::Trap { .. })
        )
    {
        return Err(fail(
            "observation stops at unused join Trap; Case/liveness remain held",
        ));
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
    for (instruction, data) in f.instructions.iter() {
        if instruction != call.instruction
            && matches!(data.operation, Instruction::CallStatic { .. })
        {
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
        if let Err(error) = OwnershipValidator::validate_interprocedural_contracts(module, body) {
            // SOURCE: no earlier check is bypassed. The one final call's WHOLE
            // group argument/result contract is checked by CheckedCallShape plus
            // the actual producer/frame/phi proof above. No later instruction or
            // caller Return remains unchecked in this strict Call+Trap scope.
            let replacement = id == direct.function
                && matches!(
                    error.downcast_ref::<LirOwnershipContractError>(),
                    Some(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                        instruction, index, value, expected: ParameterOwnership::Consumed,
                        actual: ValueOwnership::Trivial,
                    }) if *instruction == call.instruction
                        && call.arguments.get(*index) == Some(value)
                        && call.helper.checked_abi().abi().params[*index].ownership == ParameterOwnership::Consumed
                );
            if !replacement {
                return Err(error);
            }
        }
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

pub(crate) fn analyze_helper_call_source(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    helper: LirFunctionId,
    protocol: CallableEntrySignatureId,
    instruction: InstId,
) -> Result<HelperCallSource<'_>> {
    let caller = declaration.direct.function;
    let call = check_call_shape(module, &declaration, helper, protocol, instruction)?;
    let source = checked_call_prefix(module, declaration, &call)?;
    let mut histories = Vec::new();
    for edge in source.edges() {
        let publication = edge.source();
        let layout = &module.materialized_sum_layouts[publication.layout()];
        let group = call.helper.parameter_group();
        let mut roots = module
            .sum_layout_by_semantic
            .iter()
            .filter(|(_, id)| **id == Some(publication.layout()))
            .map(|(id, _)| id);
        if roots.next() != Some(group.semantic_sum)
            || roots.next().is_some()
            || group.semantic_root != group.semantic_sum
            || !group.path.is_empty()
        {
            return Err(anyhow!(
                "T3b unavailable: constructor semantic root is absent or ambiguous"
            ));
        }

        if layout != &call.helper.parameter_group().layout
            || layout.tag.left != SumVariant::Left.tag()
            || layout.tag.right != SumVariant::Right.tag()
        {
            return Err(anyhow!(
                "T3b actual constructor/helper layout or emitted tags differ"
            ));
        }
        let parent = publication.whole_owner().map(|p| p.0);
        let old_leaf = publication
            .owners()
            .iter()
            .map(|o| o.atom())
            .collect::<Vec<_>>();
        if old_leaf.iter().any(|a| edge.frame.live_owned.contains(a)) {
            return Err(anyhow!(
                "T3b borrowed source leaf was treated as independent owner"
            ));
        }
        let before = edge.frame.clone();
        let mut survivors = before.clone();
        if let Some(parent) = parent {
            survivors.consume(instruction, parent)?;
        } else if !edge.known_empty_marker_transported() {
            return Err(anyhow!("T3b actual empty source marker absent"));
        }
        let publication_cut = survivors.acquisition_order.len();
        // SOURCE: this is a LOGICAL whole-parent transport recipe. Retain the
        // SAME whole parent; never acquire a borrowed payload leaf or the raw
        // per-slot result atom as independent group authority. Physical/ABI
        // integration and runtime custody remain separate prerequisites.
        let mut published = survivors.clone();
        if let Some(parent) = parent {
            published.acquire(instruction, parent)?;
        }
        if !survivors.live_owned.contains(&edge.unrelated_phi())
            || !source
                .additional_edges()
                .iter()
                .filter(|a| a.edge() == edge.edge())
                .all(|a| survivors.live_owned.contains(&a.phi()))
            || before.active_stack_roots != published.active_stack_roots
        {
            return Err(anyhow!("T3b unrelated owner/root disappeared"));
        }
        before.validate_invariant()?;
        survivors.validate_invariant()?;
        published.validate_invariant()?;
        histories.push(HelperCallHistory {
            original: edge.edge(),
            variant: publication.variant(),
            before,
            survivors,
            published,
            parent,
            old_leaf,
            source_cut: edge.cut(),
            publication_cut,
        });
    }
    let epoch = Box::new(LocalCallEpoch {
        caller,
        call: instruction,
        helper,
    });
    Ok(HelperCallSource {
        source,
        call,
        epoch,
        histories,
    })
}
