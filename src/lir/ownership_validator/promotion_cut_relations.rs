//! PROPOSED: initial all-empty cuts through actual ordinary Retain promotions.
//! Complete old frames are related, never sorted or replaced by owner sets.
//! Mixed/opposite births, conditional custody, loop transport and activation stay held.
use super::initial_empty_markers::marker_unchanged_cut;
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CanonicalCarrierFrameStatus, CarrierPhysicalFrameCheck, CfgOwnershipFrame, PlanAuthority,
    SemanticCarrierEdge, SemanticCarrierPath, SourceAcquisitionEmptyMarkersAnalysis,
    SourceBirthKey, analyze_source_acquisition_markers, apply_instruction_ownership_under,
};
use crate::lir::function::{BlockOrigin, LirFunction};
use crate::lir::ids::{InstId, LirFunctionId, OwnershipAtomId};
use crate::lir::inst::{Instruction, SumVariant};
use crate::lir::module::LirModule;
use crate::lir::provenance::{CfgEdgeId, CleanupAction, EdgeOwnershipAction};
use anyhow::{Result, anyhow};

pub struct PromotionCutStep {
    instruction: InstId,
    atom: OwnershipAtomId,
    before: CfgOwnershipFrame,
    after: CfgOwnershipFrame,
}
impl PromotionCutStep {
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn atom(&self) -> OwnershipAtomId {
        self.atom
    }
    pub fn before_cleanup(&self) -> Vec<CleanupAction> {
        self.before.cleanup_actions()
    }
    pub fn after_cleanup(&self) -> Vec<CleanupAction> {
        self.after.cleanup_actions()
    }
}
pub struct PromotionIncomingCutRelation {
    edge: usize,
    path: usize,
    original: CfgEdgeId,
    source_prefix: CfgOwnershipFrame,
    destination_prefix: CfgOwnershipFrame,
    source_frame: CfgOwnershipFrame,
    destination_frame: CfgOwnershipFrame,
    steps: Vec<PromotionCutStep>,
}
impl PromotionIncomingCutRelation {
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub fn source_cut(&self) -> usize {
        self.source_prefix.acquisition_order.len()
    }
    pub fn destination_cut(&self) -> usize {
        self.destination_prefix.acquisition_order.len()
    }
    pub fn source_prefix_cleanup(&self) -> Vec<CleanupAction> {
        self.source_prefix.cleanup_actions()
    }
    pub fn destination_prefix_cleanup(&self) -> Vec<CleanupAction> {
        self.destination_prefix.cleanup_actions()
    }
    pub fn source_cleanup(&self) -> Vec<CleanupAction> {
        self.source_frame.cleanup_actions()
    }
    pub fn destination_cleanup(&self) -> Vec<CleanupAction> {
        self.destination_frame.cleanup_actions()
    }
    pub fn steps(&self) -> &[PromotionCutStep] {
        &self.steps
    }
}
/// Zero-width proof-channel relation scoped to this immutable analysis.
/// It creates no RC owner, executable cleanup, group issuer or conditional frame.
pub struct PromotionEmptyCutRelation {
    birth: usize,
    key: SourceBirthKey,
    variant: SumVariant,
    path: usize,
    incoming: Vec<PromotionIncomingCutRelation>,
}
impl PromotionEmptyCutRelation {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn key(&self) -> SourceBirthKey {
        self.key
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn incoming(&self) -> &[PromotionIncomingCutRelation] {
        &self.incoming
    }
}
pub struct PromotionCutAttempt {
    birth: usize,
    variant: SumVariant,
    path: usize,
    relation: Option<usize>,
    problems: Vec<String>,
}
impl PromotionCutAttempt {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn relation(&self) -> Option<usize> {
        self.relation
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct PromotionCutRelationsAnalysis<'a> {
    source: SourceAcquisitionEmptyMarkersAnalysis<'a>,
    attempts: Vec<PromotionCutAttempt>,
    relations: Vec<PromotionEmptyCutRelation>,
}
impl<'a> PromotionCutRelationsAnalysis<'a> {
    pub fn source(&self) -> &SourceAcquisitionEmptyMarkersAnalysis<'a> {
        &self.source
    }
    pub fn attempts(&self) -> &[PromotionCutAttempt] {
        &self.attempts
    }
    /// Newly related real-bridge paths only; all earlier receipts remain in source().
    pub fn relations(&self) -> &[PromotionEmptyCutRelation] {
        &self.relations
    }
    pub fn conditional_custody_examined(&self) -> bool {
        false
    }
    pub fn opposite_births_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_examined(&self) -> bool {
        false
    }
    pub fn loop_transport_examined(&self) -> bool {
        false
    }
}
fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B16PromotionCut: {reason}")
}

fn finish_relation(
    original: CfgEdgeId,
    prefix: &CfgOwnershipFrame,
    source: &CfgOwnershipFrame,
    mut frame: CfgOwnershipFrame,
    actions: &[EdgeOwnershipAction],
    destination: &CfgOwnershipFrame,
) -> Result<CfgOwnershipFrame> {
    let mut destination_prefix = prefix.clone();
    // SOURCE: physical Retains precede the existing checker's phi renames.
    for action in actions {
        if let EdgeOwnershipAction::MoveOwnedIntoPhi {
            source_atom,
            result_phi,
            ..
        } = *action
        {
            frame.rename(original, source_atom, result_phi)?;
            if destination_prefix.live_owned.contains(&source_atom) {
                destination_prefix.rename(original, source_atom, result_phi)?;
            }
        }
    }
    if frame != *destination || source.active_stack_roots != destination.active_stack_roots {
        return Err(invalid(
            "complete ordered destination or active roots differ",
        ));
    }
    marker_unchanged_cut(&destination_prefix, destination, destination)?;
    if destination_prefix.acquisition_order.len() != prefix.acquisition_order.len() {
        return Err(invalid("promotion changed the verified zero-width cut"));
    }
    Ok(destination_prefix)
}

fn relate_edge(
    module: &LirModule,
    function: &LirFunction,
    edge: &SemanticCarrierEdge,
    path: &SemanticCarrierPath,
    prefix: &CfgOwnershipFrame,
    source: &CfgOwnershipFrame,
    destination: &CfgOwnershipFrame,
    physical: CarrierPhysicalFrameCheck,
) -> Result<PromotionIncomingCutRelation> {
    marker_unchanged_cut(prefix, source, source)?;
    let mut frame = source.clone();
    let plans: Vec<_> = function
        .ownership_provenance
        .edge_plans
        .iter()
        .filter(|p| p.edge == edge.original)
        .collect();
    if plans.len() > 1 || plans.iter().any(|p| p.destination != edge.destination) {
        return Err(invalid(
            "original promotion plan is duplicated or misrouted",
        ));
    }
    let actions = plans.first().map_or(&[][..], |p| p.actions.as_slice());
    let mut steps = Vec::new();
    match edge.trampoline {
        None => {
            if path.via_node.is_some()
                || physical != CarrierPhysicalFrameCheck::Direct
                || !actions.is_empty()
            {
                return Err(invalid("direct incoming path has unproved movement"));
            }
        }
        Some(block) => {
            if path.via_node.is_none()
                || physical != CarrierPhysicalFrameCheck::ExistingOrdinaryTrampolineCheck
            {
                return Err(invalid("complete ordinary physical check unavailable"));
            }
            let data = &function.blocks[block];
            if data.origin
                != (BlockOrigin::OwnershipTrampoline {
                    original_edge: edge.original,
                    destination: edge.destination,
                })
                || !matches!(
                    function.blocks[edge.original.source].origin,
                    BlockOrigin::Semantic
                )
            {
                return Err(invalid("actual promotion origin/source differs"));
            }
            let promoted: Vec<_> = actions
                .iter()
                .filter_map(|a| match a {
                    EdgeOwnershipAction::PromoteBorrowToOwned { result_atom, .. } => {
                        Some(*result_atom)
                    }
                    EdgeOwnershipAction::MoveOwnedIntoPhi { .. } => None,
                })
                .collect();
            if promoted.is_empty() || promoted.len() != data.instructions.len() {
                return Err(invalid("bridge needs actual Retain-only promotions"));
            }
            for (&instruction, &atom) in data.instructions.iter().zip(&promoted) {
                let inst = &function.instructions[instruction];
                if !matches!(inst.operation, Instruction::Retain { .. })
                    || inst.results.len() != 1
                    || function.values[inst.results[0]].ownership_atom.expand() != Some(atom)
                {
                    return Err(invalid("actual Retain/action order or result atom differs"));
                }
                let after = apply_instruction_ownership_under(
                    module,
                    function,
                    block,
                    instruction,
                    &frame,
                    PlanAuthority::of(module),
                )?;
                let mut expected = frame.clone();
                expected.acquire(instruction, atom)?;
                if after != expected {
                    return Err(invalid(
                        "Retain is not one exact append with unchanged residual frame",
                    ));
                }
                marker_unchanged_cut(prefix, &after, &after)?;
                steps.push(PromotionCutStep {
                    instruction,
                    atom,
                    before: frame,
                    after: after.clone(),
                });
                frame = after;
            }
        }
    }
    let destination_prefix =
        finish_relation(edge.original, prefix, source, frame, actions, destination)?;
    Ok(PromotionIncomingCutRelation {
        edge: path.edge,
        path: 0,
        original: edge.original,
        source_prefix: prefix.clone(),
        destination_prefix,
        source_frame: source.clone(),
        destination_frame: destination.clone(),
        steps,
    })
}

fn verify(
    module: &LirModule,
    function: &LirFunction,
    parent: &SourceAcquisitionEmptyMarkersAnalysis<'_>,
    birth_index: usize,
    path_index: usize,
    variant: SumVariant,
) -> Result<PromotionEmptyCutRelation> {
    let initial = parent.source().source().source().source().source();
    let births = initial.source().source();
    let frames = births.source().source();
    if frames.status() != CanonicalCarrierFrameStatus::ExistingFramesRecorded {
        return Err(invalid("complete canonical frames unavailable"));
    }
    let semantic = frames.source();
    let mixed = semantic.source().source();
    let birth = &births.births()[birth_index];
    let (prefix, final_source) = parent.births()[birth_index]
        .checked_cut_frames()
        .ok_or_else(|| invalid("complete initial all-empty source cut/trace unavailable"))?;
    let descriptor = birth
        .descriptor()
        .ok_or_else(|| invalid("descriptor unavailable"))?;
    let key = birth
        .key()
        .ok_or_else(|| invalid("birth key unavailable"))?;
    let path = &semantic.paths()[path_index];
    let edge = &semantic.edges()[path.edge];
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry unavailable"))?;
    if path.source_node != birth.node()
        || edge.original.source != entry
        || edge.trampoline.is_none()
    {
        return Err(invalid(
            "relation needs this initial birth and a real promotion bridge",
        ));
    }
    let mut incoming: Vec<PromotionIncomingCutRelation> = Vec::new();
    for (edge_index, item) in semantic.edges().iter().enumerate() {
        if item.destination != edge.destination {
            continue;
        }
        if item.original.source != entry {
            return Err(invalid(
                "other origin/cut or loop needs complete conditional relation",
            ));
        }
        let matches: Vec<_> = semantic
            .paths()
            .iter()
            .enumerate()
            .filter(|(_, p)| p.edge == edge_index && p.destination_node == path.destination_node)
            .collect();
        if matches.len() != 1 || matches[0].1.source_node != birth.node() {
            return Err(invalid(
                "incoming birth/path missing, different or duplicated",
            ));
        }
        let (incoming_index, p) = matches[0];
        if item.source_arguments.get(p.source_operands.clone())
            != Some(mixed.nodes()[birth.node()].members())
            || item
                .destination_arguments
                .get(p.destination_operands.clone())
                != p.via_node
                    .map(|n| mixed.nodes()[n].members())
                    .or(Some(mixed.nodes()[birth.node()].members()))
        {
            return Err(invalid("complete source/forward tuple differs"));
        }
        for node in [Some(p.source_node), p.via_node, Some(p.destination_node)]
            .into_iter()
            .flatten()
        {
            if !mixed
                .carrier_context(node)
                .is_some_and(|c| carrier_context_equal(descriptor, c))
            {
                return Err(invalid("complete semantic context differs"));
            }
        }
        let row = frames
            .frame_for_edge(edge_index)
            .ok_or_else(|| invalid("incoming frame unavailable"))?;
        if row.original() != item.original || row.source_frame() != final_source {
            return Err(invalid(
                "complete actual source frame/original edge differs",
            ));
        }
        let mut relation = relate_edge(
            module,
            function,
            item,
            p,
            prefix,
            row.source_frame(),
            row.destination_frame(),
            row.physical_check(),
        )?;
        relation.path = incoming_index;
        if incoming.iter().any(|r| r.original == relation.original) {
            return Err(invalid("duplicate original edge identity"));
        }
        if incoming.first().is_some_and(|r| {
            r.destination_frame != relation.destination_frame
                || r.destination_prefix != relation.destination_prefix
        }) {
            return Err(invalid("complete incoming destinations/cuts disagree"));
        }
        incoming.push(relation);
    }
    if incoming.is_empty()
        || !incoming
            .iter()
            .any(|r| r.path == path_index && !r.steps.is_empty())
    {
        return Err(invalid(
            "requested real bridge has no complete incoming relation",
        ));
    }
    Ok(PromotionEmptyCutRelation {
        birth: birth_index,
        key,
        variant,
        path: path_index,
        incoming,
    })
}

/// Optional proof-channel analysis. The old validator and B15 report are untouched.
pub fn analyze_promotion_cut_relations(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<PromotionCutRelationsAnalysis<'_>> {
    let parent = analyze_source_acquisition_markers(module, id)?;
    let function = &module.functions[id];
    let initial = parent.source().source().source().source().source();
    let births = initial.source().source();
    let semantic = births.source().source().source();
    let mut attempts = Vec::new();
    let mut pending = Vec::new();
    for (birth, group) in births.births().iter().enumerate() {
        for (path, item) in semantic.paths().iter().enumerate() {
            if item.source_node != group.node() || semantic.edges()[item.edge].trampoline.is_none()
            {
                continue;
            }
            for variant in [SumVariant::Left, SumVariant::Right] {
                let mut attempt = PromotionCutAttempt {
                    birth,
                    variant,
                    path,
                    relation: None,
                    problems: Vec::new(),
                };
                let candidate = match verify(module, function, &parent, birth, path, variant) {
                    Ok(relation) => Some(relation),
                    Err(error) => {
                        attempt.problems.push(format!("{error:#}"));
                        None
                    }
                };
                attempts.push(attempt);
                pending.push(candidate);
            }
        }
    }
    for a in 0..attempts.len() {
        for b in 0..a {
            if attempts[a].birth == attempts[b].birth
                && attempts[a].variant == attempts[b].variant
                && semantic.edges()[semantic.paths()[attempts[a].path].edge].original
                    == semantic.edges()[semantic.paths()[attempts[b].path].edge].original
            {
                attempts[a]
                    .problems
                    .push("duplicate promotion cut identity".into());
                attempts[b]
                    .problems
                    .push("duplicate promotion cut identity".into());
            }
        }
    }
    let mut relations = Vec::new();
    for (attempt, candidate) in attempts.iter_mut().zip(pending) {
        if attempt.problems.is_empty() {
            if let Some(relation) = candidate {
                attempt.relation = Some(relations.len());
                relations.push(relation);
            }
        }
    }
    Ok(PromotionCutRelationsAnalysis {
        source: parent,
        attempts,
        relations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::ids::{BlockId, StackEnvironmentSlot};
    use crate::lir::ownership_validator::CleanupObligation;
    use crate::lir::provenance::BorrowRoot;
    fn atom(n: u32) -> OwnershipAtomId {
        OwnershipAtomId::from_u32(n)
    }
    fn edge() -> CfgEdgeId {
        CfgEdgeId {
            source: BlockId::from_u32(0),
            successor_ordinal: 1,
        }
    }
    fn frame() -> CfgOwnershipFrame {
        let mut f = CfgOwnershipFrame::default();
        f.acquire(InstId::from_u32(0), atom(7)).unwrap();
        f.acquire_obligation(
            InstId::from_u32(0),
            CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(2)),
        )
        .unwrap();
        f.active_stack_roots.insert(BorrowRoot::StackEnvironment {
            owner: crate::pcg::ids::DefId::from_u32(3),
            slot: StackEnvironmentSlot::from_u32(2),
        });
        f
    }
    fn rename(source: u32, destination: u32) -> EdgeOwnershipAction {
        EdgeOwnershipAction::MoveOwnedIntoPhi {
            source_atom: atom(source),
            result_phi: atom(destination),
            destination_parameter: 0,
        }
    }
    #[test]
    fn p3b2b16_complete_heterogeneous_prefix_survives_append() {
        let f = frame();
        let mut after = f.clone();
        after.acquire(InstId::from_u32(1), atom(9)).unwrap();
        let p = finish_relation(edge(), &f, &f, after.clone(), &[], &after).unwrap();
        assert_eq!(p, f);
        assert_eq!(p.acquisition_order.len(), 2);
        assert_eq!(after.acquisition_order.len(), 3);
    }
    #[test]
    fn p3b2b16_prefix_phi_rename_preserves_actual_position() {
        let f = frame();
        let mut after = f.clone();
        after.acquire(InstId::from_u32(1), atom(9)).unwrap();
        let mut destination = after.clone();
        destination.rename(edge(), atom(7), atom(4)).unwrap();
        destination.rename(edge(), atom(9), atom(5)).unwrap();
        let p = finish_relation(
            edge(),
            &f,
            &f,
            after,
            &[rename(7, 4), rename(9, 5)],
            &destination,
        )
        .unwrap();
        assert_eq!(
            p.acquisition_order,
            vec![
                CleanupObligation::OwnedAtom(atom(4)),
                CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(2))
            ]
        );
        assert_eq!(p.active_stack_roots, f.active_stack_roots);
    }
    #[test]
    fn p3b2b16_equal_owner_set_with_reordered_obligations_refuses() {
        let f = frame();
        let mut destination = f.clone();
        destination.acquisition_order.swap(0, 1);
        assert!(finish_relation(edge(), &f, &f, f.clone(), &[], &destination).is_err());
    }
    #[test]
    fn p3b2b16_changed_stack_root_refuses_complete_relation() {
        let f = frame();
        let mut destination = f.clone();
        destination.active_stack_roots.clear();
        assert!(finish_relation(edge(), &f, &f, destination.clone(), &[], &destination).is_err());
    }
    #[test]
    fn p3b2b16_missing_real_owner_refuses_complete_relation() {
        let f = frame();
        let mut destination = f.clone();
        destination.consume(InstId::from_u32(1), atom(7)).unwrap();
        assert!(finish_relation(edge(), &f, &f, f.clone(), &[], &destination).is_err());
    }
    #[test]
    fn p3b2b16_unplanned_destination_rename_refuses() {
        let f = frame();
        let mut destination = f.clone();
        destination.rename(edge(), atom(7), atom(4)).unwrap();
        assert!(finish_relation(edge(), &f, &f, f.clone(), &[], &destination).is_err());
    }
    #[test]
    fn p3b2b16_phi_collision_does_not_publish_a_cut() {
        let f = frame();
        let mut after = f.clone();
        after.acquire(InstId::from_u32(1), atom(9)).unwrap();
        assert!(finish_relation(edge(), &f, &f, after.clone(), &[rename(7, 9)], &after).is_err());
    }
    #[test]
    fn p3b2b16_caller_integer_cannot_replace_the_actual_prefix() {
        let f = frame();
        let mut wrong = f.clone();
        wrong.acquisition_order.reverse();
        assert!(finish_relation(edge(), &wrong, &f, f.clone(), &[], &f).is_err());
    }
}
// PROPOSED: sibling conditional analysis consumes the same checked transport;
// no public frame/position constructor and no relaxation of its old checks.
impl PromotionIncomingCutRelation {
    pub(super) fn bound_destination_frames(&self) -> (&CfgOwnershipFrame, &CfgOwnershipFrame) {
        (&self.destination_prefix, &self.destination_frame)
    }
}
pub(super) fn transport_bound_empty_cut(
    module: &LirModule,
    function: &LirFunction,
    edge: &SemanticCarrierEdge,
    path: &SemanticCarrierPath,
    path_index: usize,
    prefix: &CfgOwnershipFrame,
    source: &CfgOwnershipFrame,
    destination: &CfgOwnershipFrame,
    physical: CarrierPhysicalFrameCheck,
) -> Result<PromotionIncomingCutRelation> {
    let mut relation = relate_edge(
        module,
        function,
        edge,
        path,
        prefix,
        source,
        destination,
        physical,
    )?;
    relation.path = path_index;
    Ok(relation)
}
