// SOURCE MS12 immutable original seven-block caller PREFIX/call-boundary proof only.
// Tail Case/ordinary after-shape/cleanup/Return acceptance is NOT IMPLEMENTED.
use super::*;
use crate::lir::ownership_validator::{
    FunctionOwnershipValidationReport, SemanticOwnershipEdge, consume, instruction_operands,
};
struct DecidedConditionalPrefix<'a> {
    module: &'a LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    edges: Vec<DirectConstructorJoinEdge>,
    additions: Vec<AdditionalConstructorJoinEdge>,
    relation: CompleteConditionalCutRelation,
    empty_source: ValueBundleId,
}

fn checked_conditional_prefix_under<'m>(
    module: &'m LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    instruction: InstId,
    case: Option<&crate::lir::ownership_validator::profiled_whole_sum::CheckedCaseTransport<'_>>,
) -> Result<DecidedConditionalPrefix<'m>> {
    let direct = &declaration.direct;
    crate::lir::ownership_validator::profiled_whole_sum::validate_decided_identity_after_shapes(
        module, helper, protocol,
    )?;
    let result = if let Some(case) = case {
        if !std::ptr::eq(case.module(), module)
            || case.caller() != direct.function
            || case.call() != instruction
            || case.join() != direct.destination
        {
            return Err(fail("Case transport source binding differs"));
        }
        case.checked_group(helper, protocol)?
    } else {
        crate::lir::ownership_validator::profiled_whole_sum::check_decided_call_result_group(
            module,
            direct.function,
            instruction,
            helper,
            protocol,
            1,
        )?
    };
    let call_function = &module.functions[direct.function];
    let Instruction::CallStatic { function, args } =
        &call_function.instructions[instruction].operation
    else {
        return Err(fail("actual helper call required"));
    };
    if *function != helper || args.as_slice() != direct.members.as_slice() {
        return Err(fail("actual complete joined call arguments differ"));
    }
    let descriptor = result.descriptor();
    if descriptor.semantic_root != descriptor.semantic_sum
        || !descriptor.path.is_empty()
        || descriptor.logical_range != (0..call_function.instructions[instruction].results.len())
        || module.functions[helper].abi_signature.params.len() != direct.members.len()
    {
        return Err(fail("flat exact identity call required"));
    }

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
    if recognized_empty.len() != 1 {
        return Err(fail("exactly one verified known-empty source required"));
    }
    let empty_source = *recognized_empty.iter().next().unwrap();
    // SOURCE no shadow/filtered module. This proves PREFIX facts only; the
    // pre-shape/whole-module and ordinary post-call passes are NOT claimed.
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
    if [entry, *then_target, *else_target].contains(&direct.destination)
        || join.instructions.as_slice() != [instruction]
    {
        return Err(fail("exact first join helper call required"));
    }
    let Terminator::Switch {
        discriminant,
        arms,
        default_target,
        default_args,
    } = &join
        .terminator
        .as_ref()
        .ok_or_else(|| fail("post-call Switch absent"))?
        .operation
    else {
        return Err(fail("actual post-call Case required"));
    };
    if *discriminant != result.tuple()[0]
        || arms.len() != 2
        || (case.is_none() && !default_args.is_empty())
        || (case.is_none() && arms.iter().any(|a| !a.args.is_empty()))
    {
        return Err(fail("actual result-tag Case binding differs"));
    }
    let left = arms
        .iter()
        .find(|a| a.value == u64::from(descriptor.layout.tag.left))
        .ok_or_else(|| fail("Left arm absent"))?
        .target;
    let right = arms
        .iter()
        .find(|a| a.value == u64::from(descriptor.layout.tag.right))
        .ok_or_else(|| fail("Right arm absent"))?
        .target;
    let mut blocks = HashSet::from([
        entry,
        *then_target,
        *else_target,
        direct.destination,
        left,
        right,
        *default_target,
    ]);
    if blocks.len() != 7
        || f.blocks.keys().any(|b| !blocks.remove(&b))
        || !blocks.is_empty()
        || [left, right].iter().any(|b| {
            !matches!(
                f.blocks[*b].terminator.as_ref().map(|t| &t.operation),
                Some(Terminator::Return { .. })
            )
        })
        || !matches!(f.blocks[*default_target].terminator.as_ref().map(|t|&t.operation),Some(Terminator::AbortInvalidSumTag{layout,observed_tag})if *observed_tag==case.map_or(*discriminant,|c|c.default_tag())&&module.materialized_sum_layouts.get(*layout)==Some(&descriptor.layout))
    {
        return Err(fail("exact seven actual blocks/fatal default required"));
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
    for (id, data) in f.instructions.iter() {
        if id != instruction && matches!(data.operation, Instruction::CallStatic { .. }) {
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
        || !empty.contains(&empty_source)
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
    // SOURCE prefix observe_arm uses unchanged ordinary instruction transfers;
    // no error-keyed G3-01 replacement or caller after-shape bypass is reused.
    // Full caller after-shape processing remains an EXPLICIT later gate.
    validate_referenced_cleanup_plans(f)?;
    check_two_phis(f, direct, &edges, &additions)?;
    let relation = assemble_direct_constructor_join(direct.destination.as_u32() as usize, &edges)?;
    Ok(DecidedConditionalPrefix {
        module,
        declaration,
        edges,
        additions,
        relation,
        empty_source,
    })
}

pub(crate) struct DecidedConditionalCallHistory {
    edge: CfgEdgeId,
    variant: SumVariant,
    before: CfgOwnershipFrame,
    after: CfgOwnershipFrame,
    parent: Option<OwnershipAtomId>,
    marker: bool,
    cut: usize,
}
impl DecidedConditionalCallHistory {
    pub(crate) fn edge(&self) -> CfgEdgeId {
        self.edge
    }
    pub(crate) fn variant(&self) -> SumVariant {
        self.variant
    }
    pub(crate) fn before_cleanup(&self) -> Vec<CleanupAction> {
        self.before.cleanup_actions()
    }
    pub(crate) fn after_argument_cleanup(&self) -> Vec<CleanupAction> {
        self.after.cleanup_actions()
    }
    pub(crate) fn parent(&self) -> Option<OwnershipAtomId> {
        self.parent
    }
    pub(crate) fn marker_transported(&self) -> bool {
        self.marker
    }
    pub(crate) fn source_cut(&self) -> usize {
        self.cut
    }
}
pub(crate) struct DecidedConditionalCallSource<'a> {
    source: DecidedConditionalPrefix<'a>,
    histories: Vec<DecidedConditionalCallHistory>,
}
impl std::fmt::Debug for DecidedConditionalCallSource<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DecidedConditionalCallSource")
            .field("histories", &self.histories.len())
            .finish_non_exhaustive()
    }
}
impl DecidedConditionalCallSource<'_> {
    pub(crate) fn histories(&self) -> &[DecidedConditionalCallHistory] {
        &self.histories
    }
    pub(crate) fn source_module(&self) -> &LirModule {
        self.source.module
    }
    pub(crate) fn relation(&self) -> &CompleteConditionalCutRelation {
        &self.source.relation
    }
    pub(crate) fn empty_source_bundle(&self) -> ValueBundleId {
        self.source.empty_source
    }
    pub(crate) fn post_call_examined(&self) -> bool {
        false
    }
    pub(crate) fn runtime_custody_issued(&self) -> bool {
        false
    }
}
pub(crate) fn analyze_decided_conditional_call_source(
    module: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    instruction: InstId,
) -> Result<DecidedConditionalCallSource<'_>> {
    analyze_conditional_under(module, declaration, helper, protocol, instruction, None)
}
fn analyze_conditional_under<'m>(
    module: &'m LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    instruction: InstId,
    case: Option<&crate::lir::ownership_validator::profiled_whole_sum::CheckedCaseTransport<'_>>,
) -> Result<DecidedConditionalCallSource<'m>> {
    let source =
        checked_conditional_prefix_under(module, declaration, helper, protocol, instruction, case)?;
    let f = &module.functions[source.declaration.direct.function];
    let mut histories = Vec::new();
    for edge in &source.edges {
        let publication = &edge.publication;
        let before = edge.frame.clone();
        let mut after = before.clone();
        let parent = publication.whole_owner().map(|p| p.0);
        let marker = edge.known_empty_marker_transported();
        if let Some(owner) = parent {
            let source_group=crate::lir::ownership_validator::profiled_whole_sum::check_decided_source_argument_bundle(
                module,source.declaration.direct.function,helper,protocol,0,
                publication.bundle.ok_or_else(||fail("actual publication bundle absent"))?)?;
            if source_group.owner() != owner
                || source_group.descriptor().layout
                    != module.materialized_sum_layouts[publication.layout()]
            {
                return Err(fail("actual conditional source/helper group differs"));
            }
            if publication
                .owners()
                .iter()
                .any(|o| before.live_owned.contains(&o.atom()))
            {
                return Err(fail("old source payload remains live"));
            }
            after.consume(instruction, owner)?;
        } else if !marker
            || !direct_join_empty_shape(
                module,
                f,
                publication
                    .bundle
                    .ok_or_else(|| fail("empty source bundle absent"))?,
            )
        {
            return Err(fail(
                "verified known-empty marker was not transported to call",
            ));
        }
        before.validate_invariant()?;
        after.validate_invariant()?;
        let mut expected = before.acquisition_order.clone();
        if let Some(owner) = parent {
            let i = expected
                .iter()
                .position(|o| *o == CleanupObligation::OwnedAtom(owner))
                .ok_or_else(|| fail("tag owner missing from actual order"))?;
            expected.remove(i);
        }
        if after.acquisition_order != expected
            || after.active_stack_roots != before.active_stack_roots
            || !after.live_owned.contains(&edge.unrelated_phi)
            || source
                .additions
                .iter()
                .filter(|a| a.edge == edge.edge)
                .any(|a| !after.live_owned.contains(&a.phi))
        {
            return Err(fail("conditional call changed survivor/root/order"));
        }
        histories.push(DecidedConditionalCallHistory {
            edge: edge.edge,
            variant: publication.variant(),
            before,
            after,
            parent,
            marker,
            cut: edge.cut,
        });
    }
    Ok(DecidedConditionalCallSource { source, histories })
}

pub(crate) struct ParameterCaseReports<'a> {
    source: DecidedConditionalCallSource<'a>,
    reports: Vec<FunctionOwnershipValidationReport>,
}
impl ParameterCaseReports<'_> {
    pub(crate) fn reports(&self) -> &[FunctionOwnershipValidationReport] {
        &self.reports
    }
    pub(crate) fn histories(&self) -> &[DecidedConditionalCallHistory] {
        self.source.histories()
    }
}
pub(crate) struct G3Readings<'a> {
    module: &'a LirModule,
    id: LirFunctionId,
    call: InstId,
    source: &'a DecidedConditionalCallSource<'a>,
    history: &'a DecidedConditionalCallHistory,
    case: &'a crate::lir::ownership_validator::profiled_whole_sum::CheckedCaseTransport<'a>,
    spent: std::cell::Cell<bool>,
    lanes: HashSet<ValueId>,
}
impl G3Readings<'_> {
    pub(in crate::lir::ownership_validator) fn baseline(&self) -> PlanAuthority<'_> {
        PlanAuthority::of(self.module)
    }
    fn original(&self, f: &LirFunction) -> Result<()> {
        anyhow::ensure!(
            std::ptr::eq(f, &self.module.functions[self.id]),
            "G3 readings belong to another actual function"
        );
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn helper_contract(
        &self,
        f: &LirFunction,
        instruction: InstId,
    ) -> Result<bool> {
        self.original(f)?;
        if instruction != self.call {
            return Ok(false);
        }
        anyhow::ensure!(
            f.instructions[instruction].results.as_slice() == self.case.original_group().tuple(),
            "actual G3 result differs"
        );
        Ok(true)
    }
    pub(in crate::lir::ownership_validator) fn call_sinks(
        &self,
        f: &LirFunction,
        instruction: InstId,
        consumed: &mut HashSet<ValueId>,
        sinks: &mut HashSet<ValueId>,
    ) -> Result<bool> {
        if !self.helper_contract(f, instruction)? {
            return Ok(false);
        }
        for &v in &self.source.source.declaration.direct.members {
            consume(v, consumed, sinks)?;
        }
        Ok(true)
    }
    pub(in crate::lir::ownership_validator) fn kc_lane(
        &self,
        f: &LirFunction,
        edge: &SemanticOwnershipEdge,
        index: usize,
    ) -> Result<bool> {
        self.original(f)?;
        let d = &self.source.source.declaration.direct;
        Ok(d.incoming.iter().any(|i| i.edge == edge.id)
            && edge.destination == d.destination
            && index < d.members.len())
    }
    pub(in crate::lir::ownership_validator) fn retained(
        &self,
        edge: CfgEdgeId,
    ) -> Option<OwnershipAtomId> {
        self.source
            .histories
            .iter()
            .find(|h| h.edge == edge)
            .and_then(|h| h.parent)
    }
    pub(in crate::lir::ownership_validator) fn take_edge(
        &self,
        edge: &SemanticOwnershipEdge,
    ) -> bool {
        let entry = self.module.functions[self.id].entry_block.unwrap();
        edge.id.source != entry || edge.destination == self.history.edge.source
    }
    pub(in crate::lir::ownership_validator) fn at_block(
        &self,
        block: BlockId,
        frame: &CfgOwnershipFrame,
    ) -> Result<()> {
        if block == self.source.source.declaration.direct.destination {
            anyhow::ensure!(
                frame == &self.history.before,
                "ordinary join frame differs from COMPLETE K-c frame"
            );
        }
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn transfer(
        &self,
        f: &LirFunction,
        instruction: InstId,
        frame: &mut CfgOwnershipFrame,
    ) -> Result<bool> {
        if !self.helper_contract(f, instruction)? {
            return Ok(false);
        }
        anyhow::ensure!(
            frame == &self.history.before,
            "actual call frame differs from K-c frame"
        );
        if let Some(owner) = self.history.parent {
            frame.consume(instruction, owner)?;
        } else {
            anyhow::ensure!(self.history.marker, "actual transported marker required");
        }
        anyhow::ensure!(
            frame == &self.history.after,
            "ordinary argument transfer differs from full argument-cut frame"
        );
        Ok(true)
    }
    pub(in crate::lir::ownership_validator) fn committed(&self, instruction: InstId) -> Result<()> {
        if instruction == self.call {
            anyhow::ensure!(!self.spent.replace(true), "G3 group/marker consumed twice");
        }
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn before_instruction(
        &self,
        f: &LirFunction,
        instruction: InstId,
    ) -> Result<()> {
        self.original(f)?;
        self.case.guard(instruction)?;
        if self.spent.get() {
            for v in instruction_operands(&f.instructions[instruction].operation) {
                if self.lanes.contains(&v) {
                    if self.history.marker {
                        return Err(anyhow!("G3 stale known-empty marker"));
                    }
                    return Err(anyhow!(
                        "value {} is used after its ownership token was consumed",
                        v.as_u32()
                    ));
                }
            }
        }
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn guard_terminator(
        &self,
        f: &LirFunction,
        block: BlockId,
    ) -> Result<()> {
        self.original(f)?;
        let terminator = f.blocks[block]
            .terminator
            .as_ref()
            .ok_or_else(|| anyhow!("G3 terminator absent"))?;
        let mut spent = Ok(());
        crate::lir::ownership_validator::operand_uses::visit_terminator(
            &terminator.operation,
            |value, _| {
                if spent.is_ok() {
                    spent = self.before_terminator(f, value);
                }
            },
        );
        spent?;
        self.case.guard_terminator(block)
    }
    pub(in crate::lir::ownership_validator) fn before_terminator(
        &self,
        f: &LirFunction,
        value: ValueId,
    ) -> Result<()> {
        self.original(f)?;
        if self.spent.get() && self.lanes.contains(&value) {
            if self.history.marker {
                return Err(anyhow!("G3 stale known-empty marker"));
            }
            return Err(anyhow!(
                "value {} is used after its ownership token was consumed",
                value.as_u32()
            ));
        }
        Ok(())
    }
    pub(in crate::lir::ownership_validator) fn carrier(
        &self,
        module: &LirModule,
        f: &LirFunction,
        value: ValueId,
    ) -> Result<Option<OwnershipAtomId>> {
        self.case.carrier(module, f, value)
    }
}
pub(crate) fn validate_parameter_case_after_shapes<'a>(
    module: &'a LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    instruction: InstId,
) -> Result<ParameterCaseReports<'a>> {
    let id = declaration.direct.function;
    let gate = match crate::lir::validator::LirValidator::validate(module) {
        Ok(()) => return Err(anyhow!("ordinary pre-shape gate expected")),
        Err(error) => error,
    };
    let empty = module.functions[id]
        .ownership_provenance
        .bundles
        .iter()
        .filter_map(|(b, _)| direct_join_empty_shape(module, &module.functions[id], b).then_some(b))
        .collect::<HashSet<_>>();
    anyhow::ensure!(gate.chain().any(|e|matches!(e.downcast_ref::<ProvenanceError>(),Some(ProvenanceError::ManagedBundleHasNoAtom(b))if empty.contains(b))),"ordinary pre-shape gate differed: {gate:#}");
    let none = HashSet::new();
    for (fid, f) in module.functions.iter() {
        crate::lir::task_loop::validate_function(module, f)?;
        direct_join_observed_shapes(module, f, if fid == id { &empty } else { &none })?;
    }
    let case = crate::lir::ownership_validator::profiled_whole_sum::CheckedCaseTransport::check(
        module,
        id,
        instruction,
        helper,
        protocol,
    )?;
    let source = analyze_conditional_under(
        module,
        declaration,
        helper,
        protocol,
        instruction,
        Some(&case),
    )?;
    for (fid, f) in module.functions.iter() {
        if fid != id && fid != helper {
            OwnershipValidator::validate_function_after_bundle_shapes(
                module,
                fid,
                f,
                PlanAuthority::of(module),
            )?;
        }
    }
    let mut lanes = source
        .source
        .declaration
        .direct
        .members
        .iter()
        .copied()
        .collect::<HashSet<_>>();
    for incoming in &source.source.declaration.direct.incoming {
        lanes.extend(
            module.functions[id].ownership_provenance.bundles[incoming.bundle]
                .values
                .iter()
                .copied(),
        );
    }
    let mut reports = Vec::new();
    for history in &source.histories {
        let readings = G3Readings {
            module,
            id,
            call: instruction,
            source: &source,
            history,
            case: &case,
            spent: std::cell::Cell::new(false),
            lanes: lanes.clone(),
        };
        let report = OwnershipValidator::validate_function_after_bundle_shapes(
            module,
            id,
            &module.functions[id],
            PlanAuthority::G3(&readings),
        )?;
        anyhow::ensure!(readings.spent.get(), "actual helper call was not walked");
        reports.push(report);
    }
    Ok(ParameterCaseReports { source, reports })
}
