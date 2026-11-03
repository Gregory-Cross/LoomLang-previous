//! PROPOSED: direct-diamond constructor/edge facts, with ordinary gate OFF.
//! This bounded prefix observation stops at an unused join (Trap); it is not a
//! complete-function ownership report, liveness proof, or executable custody.
use super::super::conditional_cut_relations::assemble_direct_constructor_join;
use super::super::known_empty_constructions::{
    direct_join_empty_shape, direct_join_observed_shapes,
};
use super::super::{CompleteConditionalCutRelation, validate_referenced_cleanup_plans};
use super::*;
use crate::lir::provenance::{CfgEdgeId, EdgeOwnershipAction, ProvenanceError};
use std::collections::HashSet;

/// Untrusted complete declaration. Cuts, frames and owner lists are NOT inputs.
pub struct DirectConstructorJoinDeclaration {
    pub function: LirFunctionId,
    pub destination: BlockId,
    pub members: Vec<ValueId>,
    pub unrelated: ValueId,
    pub incoming: Vec<DirectConstructorJoinIncoming>,
}
pub struct DirectConstructorJoinIncoming {
    pub edge: CfgEdgeId,
    pub bundle: ValueBundleId,
    pub unrelated: ValueId,
}
pub struct DirectConstructorJoinEdge {
    publication: ConstructorPublication,
    edge: CfgEdgeId,
    unrelated: ValueId,
    unrelated_source: OwnershipAtomId,
    unrelated_phi: OwnershipAtomId,
    frame: CfgOwnershipFrame,
    cut: usize,
}
impl DirectConstructorJoinEdge {
    pub fn source(&self) -> &ConstructorPublication {
        &self.publication
    }
    pub fn edge(&self) -> CfgEdgeId {
        self.edge
    }
    pub fn unrelated_value(&self) -> ValueId {
        self.unrelated
    }
    pub fn unrelated_source(&self) -> OwnershipAtomId {
        self.unrelated_source
    }
    pub fn unrelated_phi(&self) -> OwnershipAtomId {
        self.unrelated_phi
    }
    pub fn cut(&self) -> usize {
        self.cut
    }
    pub fn cleanup(&self) -> Vec<CleanupAction> {
        self.frame.cleanup_actions()
    }
    pub fn active_roots_preserved(&self) -> bool {
        self.frame.active_stack_roots == self.publication.after.active_stack_roots
    }
    pub fn known_empty_marker_transported(&self) -> bool {
        self.publication.state == ConstructorPublicationState::RecordedEmptySource
    }
    pub(in crate::lir::ownership_validator) fn frame(&self) -> &CfgOwnershipFrame {
        &self.frame
    }
}
pub struct DirectConstructorJoinAnalysis<'p> {
    module: &'p LirModule,
    declaration: DirectConstructorJoinDeclaration,
    edges: Vec<DirectConstructorJoinEdge>,
    relation: CompleteConditionalCutRelation,
    ordinary_refusal: ValueBundleId,
}
impl DirectConstructorJoinAnalysis<'_> {
    pub fn declaration(&self) -> &DirectConstructorJoinDeclaration {
        &self.declaration
    }
    pub fn edges(&self) -> &[DirectConstructorJoinEdge] {
        &self.edges
    }
    pub fn relation(&self) -> &CompleteConditionalCutRelation {
        &self.relation
    }
    pub fn ordinary_validation_refuses(&self) -> ProvenanceError {
        ProvenanceError::ManagedBundleHasNoAtom(self.ordinary_refusal)
    }
    pub fn source_module(&self) -> &LirModule {
        self.module
    }
    pub fn guard_case_liveness_examined(&self) -> bool {
        false
    }
    pub fn full_function_ownership_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn fail(s: &str) -> anyhow::Error {
    anyhow!("K3DirectJoin: {s}")
}
fn observe_arm(
    module: &LirModule,
    id: LirFunctionId,
    block: BlockId,
) -> Result<(ConstructorPublication, CfgOwnershipFrame)> {
    let f = &module.functions[id];
    let mut frame = entry_ownership_frame(f, f.entry_block.ok_or_else(|| fail("entry missing"))?)?;
    if !frame.acquisition_order.is_empty() || !frame.active_stack_roots.is_empty() {
        return Err(fail(
            "entry-owned obligations require a further branch-transfer proof",
        ));
    }
    let mut row = None;
    let mut memo = LocalSumCleanupMemo::default();
    for &instruction in &f.blocks[block].instructions {
        let data = &f.instructions[instruction];
        if !matches!(
            data.operation,
            Instruction::IConst { .. }
                | Instruction::CallStatic { .. }
                | Instruction::ConstructSum { .. }
        ) {
            return Err(fail(
                "bounded arm supports ordinary scalar/owned calls and one construction only",
            ));
        }
        let before = frame.clone();
        frame = apply_instruction_ownership_under(
            module,
            f,
            block,
            instruction,
            &frame,
            PlanAuthority::of(module),
        )?;
        if let Instruction::ConstructSum {
            layout,
            variant,
            ref payload,
        } = data.operation
        {
            if row.is_some() {
                return Err(fail("one actual construction per alternative required"));
            }
            let mut publication = ConstructorPublication {
                function: id,
                block,
                instruction,
                layout,
                variant,
                tag: *data.results.first().ok_or_else(|| fail("tag missing"))?,
                state: ConstructorPublicationState::Held,
                bundle: None,
                whole: None,
                components: Vec::new(),
                owners: Vec::new(),
                before,
                residual: None,
                after: frame.clone(),
                position: None,
                problems: Vec::new(),
            };
            bind(module, f, payload, &mut publication, &mut memo)?;
            row = Some(publication);
        } else if row
            .as_ref()
            .is_some_and(|r| r.state == ConstructorPublicationState::RecordedEmptySource)
        {
            return Err(fail(
                "empty birth must be last; cut advancement is not implemented",
            ));
        }
    }
    Ok((
        row.ok_or_else(|| fail("actual construction absent"))?,
        frame,
    ))
}
fn check_phi(
    f: &LirFunction,
    declaration: &DirectConstructorJoinDeclaration,
    edges: &[DirectConstructorJoinEdge],
) -> Result<()> {
    let result = owned_local_value_atom_for_phi(f, declaration.unrelated)?;
    let matches: Vec<_> = f
        .ownership_provenance
        .phis
        .iter()
        .filter(|(_, p)| p.result == result)
        .collect();
    if matches.len() != 1 {
        return Err(fail("unrelated owner needs its exact actual phi"));
    }
    let (phi_id, phi) = matches[0];
    if !matches!(f.ownership_provenance.atoms[result].origin, OwnershipAtomOrigin::Owned {source:OwnershipAtomSource::OwnershipPhi(p),..} if p==phi_id)
    {
        return Err(fail("phi result origin differs"));
    }
    owned_token(f, result)?;
    if phi.incoming.len() != edges.len()
        || edges.iter().any(|e| {
            phi.incoming
                .iter()
                .filter(|i| i.edge == e.edge && i.atom == e.unrelated_source)
                .count()
                != 1
        })
    {
        return Err(fail("unrelated phi incoming coverage differs"));
    }
    if f.ownership_provenance.phis.len() != 1
        || f.ownership_provenance.edge_plans.len() != edges.len()
    {
        return Err(fail("unexpected phi/edge plan in bounded diamond"));
    }
    for edge in edges {
        let plans: Vec<_> = f
            .ownership_provenance
            .edge_plans
            .iter()
            .filter(|p| p.edge == edge.edge && p.destination == declaration.destination)
            .collect();
        if plans.len() != 1
            || plans[0].actions.as_slice()
                != [EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: edge.unrelated_source,
                    result_phi: result,
                    destination_parameter: u16::try_from(declaration.members.len())?,
                }]
        {
            return Err(fail(
                "unrelated phi action is not the exact direct edge move",
            ));
        }
    }
    Ok(())
}
fn owned_local_value_atom_for_phi(f: &LirFunction, value: ValueId) -> Result<OwnershipAtomId> {
    // SOURCE: ordinary U has no sum-tag representation exception. Reuse the
    // unchanged legacy checker, including Owned origin and atom/value repr.
    let atom = super::super::owned_value_atom_checked(None, f, value)?
        .ok_or_else(|| fail("unrelated value is not an ordinary owned value with an atom"))?;
    owned_token(f, atom)?;
    Ok(atom)
}
// SOURCE: the selected group edge cannot run the complete legacy CFG check:
// its unused mixed group placeholders are not ordinary admitted phis. Bind U's
// destination with the same canonical-bundle predicate, using the unchanged
// legacy owner/value and bundle-field helpers. No visibility change is needed.
fn checked_phi_destination(
    f: &LirFunction,
    declaration: &DirectConstructorJoinDeclaration,
) -> Result<OwnershipAtomId> {
    let result = owned_local_value_atom_for_phi(f, declaration.unrelated)?;
    let representation = f.values[declaration.unrelated].representation;
    let destination_params = &f.blocks[declaration.destination].params;
    let mut destination_bundles = f.ownership_provenance.bundles.values().filter(|bundle| {
        bundle.ownership_atom.expand() == Some(result)
            && bundle.representation == representation
            && bundle
                .values
                .iter()
                .all(|value| destination_params.contains(value))
            && super::super::bundle_authorizes_value(bundle, declaration.unrelated, result)
    });
    if destination_bundles.next().is_none() || destination_bundles.next().is_some() {
        return Err(fail(
            "unrelated phi needs one authoritative destination bundle",
        ));
    }
    Ok(result)
}
/// SOURCE: local relation only on an ordinary-refused module. This never calls
/// engines, manufactures an accepted-module wrapper, or enables the lowerer.
pub fn analyze_direct_constructor_join(
    module: &LirModule,
    declaration: DirectConstructorJoinDeclaration,
) -> Result<DirectConstructorJoinAnalysis<'_>> {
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
        .get(declaration.function)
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
            if id == declaration.function {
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
        .get(declaration.destination)
        .ok_or_else(|| fail("join absent"))?;
    if [entry, *then_target, *else_target].contains(&declaration.destination)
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
    if declaration.members.is_empty()
        || join.params.len() != declaration.members.len() + 1
        || join.params[..declaration.members.len()] != declaration.members
        || join.params.last() != Some(&declaration.unrelated)
    {
        return Err(fail(
            "complete destination group plus unrelated parameter required",
        ));
    }
    if declaration.members.iter().any(|v| {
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
    if declaration.incoming.len() != 2 {
        return Err(fail("missing incoming edge fact"));
    }
    let mut seen = HashSet::new();
    let mut edges = Vec::new();
    let mut empty = HashSet::new();
    let mut layout = None;
    let phi = checked_phi_destination(f, &declaration)?;
    for incoming in &declaration.incoming {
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
        let (publication, mut frame) =
            observe_arm(module, declaration.function, incoming.edge.source)?;
        if *target != declaration.destination
            || publication.bundle != Some(incoming.bundle)
            || args.len() != join.params.len()
            || args[..declaration.members.len()]
                != f.instructions[publication.instruction].results[..]
            || args.last() != Some(&incoming.unrelated)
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
        if f.values[incoming.unrelated].representation
            != f.values[declaration.unrelated].representation
        {
            return Err(fail("unrelated phi representation differs"));
        }
        // Only U is renamed. S remains its real source parent in the alternative;
        // no unconditional group phi/parent/sentinel atom is fabricated.
        frame.rename(incoming.edge, unrelated_source, phi)?;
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
        verify_edge_frame(&edge)?;
        edges.push(edge);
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
            if id == declaration.function {
                &empty
            } else {
                &no_empty
            },
        )?;
        validate_referenced_cleanup_plans(body)?;
        OwnershipValidator::validate_interprocedural_contracts(module, body)?;
        if id != declaration.function {
            OwnershipValidator::validate_function_after_bundle_shapes(
                module,
                id,
                body,
                PlanAuthority::of(module),
            )?;
        }
    }
    check_phi(f, &declaration, &edges)?;
    let relation =
        assemble_direct_constructor_join(declaration.destination.as_u32() as usize, &edges)?;
    Ok(DirectConstructorJoinAnalysis {
        module,
        declaration,
        edges,
        relation,
        ordinary_refusal: refusal,
    })
}
fn verify_edge_frame(edge: &DirectConstructorJoinEdge) -> Result<()> {
    edge.frame.validate_invariant()?;
    let source = &edge.publication;
    let mut expected = source.after.clone();
    // The suffix has been replayed by observe_arm. In this bounded witness it
    // can add U only; no other obligation/root may be hidden by normalization.
    let owned = source.whole.map(|w| w.0);
    let expected_order: Vec<_> = match owned {
        Some(s) => vec![
            CleanupObligation::OwnedAtom(s),
            CleanupObligation::OwnedAtom(edge.unrelated_phi),
        ],
        None => vec![CleanupObligation::OwnedAtom(edge.unrelated_phi)],
    };
    if edge.cut != source.position.ok_or_else(|| fail("source cut absent"))?
        || edge.frame.acquisition_order != expected_order
        || edge.frame.active_stack_roots != source.after.active_stack_roots
    {
        return Err(fail("actual alternative frame/cut differs"));
    }
    if let Some(s) = owned {
        if edge.cut != 0 || expected.acquisition_order != [CleanupObligation::OwnedAtom(s)] {
            return Err(fail("owned source is not before U"));
        }
    } else {
        expected.rename(edge.edge, edge.unrelated_source, edge.unrelated_phi)?;
        if edge.cut != 1 || expected != edge.frame {
            return Err(fail("empty source cut/frame transport differs"));
        }
    }
    Ok(())
}
// SOURCE: test-only hostile bridge inputs, starting with a fully checked local
// observation. No production constructor exposes cuts, frames, or owner arrays.
#[cfg(test)]
pub(crate) fn direct_join_fault_control(
    mut analysis: DirectConstructorJoinAnalysis<'_>,
    fault: u8,
) -> Result<()> {
    let left = analysis
        .edges
        .iter()
        .position(|e| e.source().whole_owner().is_some())
        .unwrap();
    let right = analysis
        .edges
        .iter()
        .find(|e| e.source().whole_owner().is_none())
        .unwrap()
        .frame
        .clone();
    let edge = &mut analysis.edges[left];
    match fault {
        0 => edge.cut = 1,
        1 => edge.frame.acquisition_order.swap(0, 1),
        2 => edge.frame = right,
        _ => return Err(fail("unknown test fault")),
    }
    verify_edge_frame(edge)?;
    assemble_direct_constructor_join(
        analysis.declaration.destination.as_u32() as usize,
        &analysis.edges,
    )?;
    Ok(())
}

// PROPOSED: optional K3b two-unrelated-owner observation, no ordinary admission.
mod two_unrelated;
#[cfg(test)]
pub(crate) use two_unrelated::two_unrelated_join_fault_control;
pub use two_unrelated::{
    AdditionalConstructorJoinEdge, AdditionalConstructorJoinIncoming,
    TwoUnrelatedConstructorJoinAnalysis, TwoUnrelatedConstructorJoinDeclaration,
    analyze_two_unrelated_constructor_join,
};

// PROPOSED: K4a Case dispatch/read observations; no transfer or custody.
pub use two_unrelated::{
    CaseDispatchEdge, CaseDispatchGuardsAnalysis, CasePayloadRead, analyze_case_dispatch_guards,
};

// PROPOSED: bounded actual Case transitions, observation only.
pub use two_unrelated::{CaseTransition, CaseTransitionsAnalysis, analyze_case_transitions};

pub use two_unrelated::{CaseLivePath, CaseLivenessAnalysis, analyze_case_liveness};

pub use two_unrelated::{CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals};

pub use two_unrelated::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use two_unrelated::{PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports};

#[cfg(test)]
pub(crate) use two_unrelated::analyze_helper_call_source;

#[cfg(test)]
pub(crate) use two_unrelated::{
    DecidedConditionalCallSource, analyze_decided_conditional_call_source,
};

#[cfg(test)]
pub(crate) use two_unrelated::{G3Readings, validate_parameter_case_after_shapes};
