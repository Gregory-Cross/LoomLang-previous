//! PROPOSED: two ordinary unrelated owners on the bounded direct diamond.
//! Full actual per-alternative order is retained; no complete CFG/custody proof.
use super::*;

pub struct AdditionalConstructorJoinIncoming {
    pub edge: CfgEdgeId,
    pub unrelated: ValueId,
}
pub struct TwoUnrelatedConstructorJoinDeclaration {
    pub direct: DirectConstructorJoinDeclaration,
    pub additional: ValueId,
    pub incoming: Vec<AdditionalConstructorJoinIncoming>,
}
pub struct AdditionalConstructorJoinEdge {
    edge: CfgEdgeId,
    value: ValueId,
    source: OwnershipAtomId,
    phi: OwnershipAtomId,
    source_exit: CfgOwnershipFrame,
}
impl AdditionalConstructorJoinEdge {
    pub fn edge(&self) -> CfgEdgeId {
        self.edge
    }
    pub fn value(&self) -> ValueId {
        self.value
    }
    pub fn source(&self) -> OwnershipAtomId {
        self.source
    }
    pub fn phi(&self) -> OwnershipAtomId {
        self.phi
    }
    pub fn source_cleanup(&self) -> Vec<CleanupAction> {
        self.source_exit.cleanup_actions()
    }
}
pub struct TwoUnrelatedConstructorJoinAnalysis<'p> {
    module: &'p LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
    edges: Vec<DirectConstructorJoinEdge>,
    additions: Vec<AdditionalConstructorJoinEdge>,
    relation: CompleteConditionalCutRelation,
    ordinary_refusal: ValueBundleId,
}
impl TwoUnrelatedConstructorJoinAnalysis<'_> {
    pub fn source_module(&self) -> &LirModule {
        self.module
    }
    pub fn declaration(&self) -> &TwoUnrelatedConstructorJoinDeclaration {
        &self.declaration
    }
    pub fn edges(&self) -> &[DirectConstructorJoinEdge] {
        &self.edges
    }
    pub fn additional_edges(&self) -> &[AdditionalConstructorJoinEdge] {
        &self.additions
    }
    pub fn relation(&self) -> &CompleteConditionalCutRelation {
        &self.relation
    }
    pub fn ordinary_validation_refuses(&self) -> ProvenanceError {
        ProvenanceError::ManagedBundleHasNoAtom(self.ordinary_refusal)
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn guard_case_liveness_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
pub fn analyze_two_unrelated_constructor_join(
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
        || !join.instructions.is_empty()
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

fn verify_two_edge(
    edge: &DirectConstructorJoinEdge,
    additional: &AdditionalConstructorJoinEdge,
) -> Result<()> {
    edge.frame.validate_invariant()?;
    additional.source_exit.validate_invariant()?;
    let publication = &edge.publication;
    let actual = &additional.source_exit;
    let mut expected = actual.clone();
    expected.rename(edge.edge, edge.unrelated_source, edge.unrelated_phi)?;
    expected.rename(edge.edge, additional.source, additional.phi)?;
    let mut owners = HashSet::from([edge.unrelated_source, additional.source]);
    if let Some((whole, _)) = publication.whole {
        owners.insert(whole);
    }
    if additional.edge != edge.edge
        || edge.unrelated_source == additional.source
        || edge.unrelated_phi == additional.phi
        || actual.live_owned != owners
        || actual.acquisition_order.len() != owners.len()
        || !actual
            .acquisition_order
            .starts_with(&publication.after.acquisition_order)
        || actual.active_stack_roots != publication.after.active_stack_roots
        || edge.frame != expected
        || edge.cut
            != publication
                .position
                .ok_or_else(|| fail("source cut missing"))?
    {
        return Err(fail("two unrelated actual frame/order/cut differs"));
    }
    if let Some((whole, _)) = publication.whole {
        if actual.acquisition_order.get(edge.cut) != Some(&CleanupObligation::OwnedAtom(whole)) {
            return Err(fail("two unrelated owned source cut moved"));
        }
    } else if *actual != publication.after || edge.cut != actual.acquisition_order.len() {
        return Err(fail("two unrelated empty source cut moved"));
    }
    Ok(())
}
fn check_two_phis(
    f: &LirFunction,
    declaration: &DirectConstructorJoinDeclaration,
    edges: &[DirectConstructorJoinEdge],
    additions: &[AdditionalConstructorJoinEdge],
) -> Result<()> {
    if f.ownership_provenance.phis.len() != 2
        || f.ownership_provenance.edge_plans.len() != edges.len()
        || additions.len() != edges.len()
    {
        return Err(fail("two unrelated phi/plan count differs"));
    }
    for additional_owner in [false, true] {
        let result = if additional_owner {
            additions[0].phi
        } else {
            edges[0].unrelated_phi
        };
        let matches: Vec<_> = f
            .ownership_provenance
            .phis
            .iter()
            .filter(|(_, p)| p.result == result)
            .collect();
        if matches.len() != 1 {
            return Err(fail("two unrelated exact actual phi absent"));
        }
        let (phi_id, phi) = matches[0];
        if !matches!(f.ownership_provenance.atoms[result].origin, OwnershipAtomOrigin::Owned {source:OwnershipAtomSource::OwnershipPhi(p),..} if p==phi_id)
        {
            return Err(fail("two unrelated phi result origin differs"));
        }
        owned_token(f, result)?;
        if phi.incoming.len() != edges.len()
            || !phi
                .incoming
                .windows(2)
                .all(|pair| pair[0].edge < pair[1].edge)
            || edges.iter().zip(additions).any(|(e, a)| {
                let source = if additional_owner {
                    a.source
                } else {
                    e.unrelated_source
                };
                phi.incoming
                    .iter()
                    .filter(|i| i.edge == e.edge && i.atom == source)
                    .count()
                    != 1
            })
        {
            return Err(fail("two unrelated phi incoming coverage differs"));
        }
    }
    for (edge, additional) in edges.iter().zip(additions) {
        let plans: Vec<_> = f
            .ownership_provenance
            .edge_plans
            .iter()
            .filter(|p| p.edge == edge.edge && p.destination == declaration.destination)
            .collect();
        let first = u16::try_from(declaration.members.len())?;
        let second = first
            .checked_add(1)
            .ok_or_else(|| fail("additional parameter index overflow"))?;
        if plans.len() != 1
            || plans[0].actions.as_slice()
                != [
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: edge.unrelated_source,
                        result_phi: edge.unrelated_phi,
                        destination_parameter: first,
                    },
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: additional.source,
                        result_phi: additional.phi,
                        destination_parameter: second,
                    },
                ]
        {
            return Err(fail("two unrelated exact direct edge actions differ"));
        }
    }
    Ok(())
}
#[cfg(test)]
pub(crate) fn two_unrelated_join_fault_control(
    mut analysis: TwoUnrelatedConstructorJoinAnalysis<'_>,
    fault: u8,
) -> Result<()> {
    let left = analysis
        .edges
        .iter()
        .position(|e| e.publication.whole.is_some())
        .unwrap();
    let right = analysis
        .edges
        .iter()
        .position(|e| e.publication.whole.is_none())
        .unwrap();
    match fault {
        0 => analysis.edges[right].cut = 1,
        1 => analysis.edges[right].frame.acquisition_order.swap(0, 1),
        2 => analysis.edges[left].frame = analysis.edges[right].frame.clone(),
        _ => return Err(fail("unknown two unrelated test fault")),
    }
    for (e, a) in analysis.edges.iter().zip(&analysis.additions) {
        verify_two_edge(e, a)?;
    }
    assemble_direct_constructor_join(
        analysis.declaration.direct.destination.as_u32() as usize,
        &analysis.edges,
    )?;
    Ok(())
}

// PROPOSED: K4a Case dispatch/read observations; no transfer or custody.
mod case_guards;
pub use case_guards::{
    CaseDispatchEdge, CaseDispatchGuardsAnalysis, CasePayloadRead, analyze_case_dispatch_guards,
};

// PROPOSED: bounded actual Case transitions, observation only.
pub use case_guards::{CaseTransition, CaseTransitionsAnalysis, analyze_case_transitions};

pub use case_guards::{CaseLivePath, CaseLivenessAnalysis, analyze_case_liveness};

pub use case_guards::{CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals};

pub use case_guards::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use case_guards::{PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports};

#[cfg(test)]
mod helper_call_source;
#[cfg(test)]
pub(crate) use helper_call_source::analyze_helper_call_source;

#[cfg(test)]
mod decided_call_source;
#[cfg(test)]
pub(crate) use decided_call_source::{
    DecidedConditionalCallSource, analyze_decided_conditional_call_source,
};

#[cfg(test)]
pub(crate) use decided_call_source::{G3Readings, validate_parameter_case_after_shapes};
