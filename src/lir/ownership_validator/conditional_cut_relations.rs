//! PROPOSED: full per-alternative frame relation, with source-bound empty origins.
//! Mixed issuers remain missing; private mixed kernel models grant no custody.
use super::initial_empty_markers::{
    marker_empty_members, marker_publication_prefix, marker_unchanged_cut,
};
use super::mixed_origin_guard::carrier_context_equal;
use super::promotion_cut_relations::transport_bound_empty_cut;
use super::{
    CanonicalCarrierFrameStatus, CfgOwnershipFrame, CleanupObligation, PlanAuthority,
    PromotionCutRelationsAnalysis, PromotionIncomingCutRelation, SourceBirthKey, SourceBirthSite,
    SourcePartitionCandidateState, analyze_promotion_cut_relations,
    apply_instruction_ownership_under,
};
use crate::lir::function::{BlockOrigin, LirFunction};
use crate::lir::ids::{InstId, LirFunctionId, OwnershipAtomId};
use crate::lir::inst::SumVariant;
use crate::lir::module::LirModule;
use crate::lir::provenance::{BorrowRoot, CfgEdgeId, CleanupAction};
use anyhow::{Result, anyhow};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq)]
enum ConditionalEntry {
    Residual(CleanupObligation),
    Group {
        destination: usize,
        owners: Vec<OwnershipAtomId>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompleteAlternativeFrame {
    entries: Vec<ConditionalEntry>,
    roots: HashSet<BorrowRoot>,
}
impl CompleteAlternativeFrame {
    pub fn logical_entries(&self) -> usize {
        self.entries.len()
    }
    pub fn group_position(&self) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| matches!(e, ConditionalEntry::Group { .. }))
    }
    pub fn group_owners(&self) -> &[OwnershipAtomId] {
        self.entries
            .iter()
            .find_map(|e| match e {
                ConditionalEntry::Group { owners, .. } => Some(owners.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }
    pub fn residual_cleanup(&self) -> Vec<CleanupAction> {
        self.entries
            .iter()
            .rev()
            .filter_map(|e| match e {
                ConditionalEntry::Residual(o) => Some(o.action()),
                _ => None,
            })
            .collect()
    }
}
/// Both alternatives are present. Their acquisition order need not coincide.
/// This logical proof product is not executable cleanup or an ownership issuer.
pub struct CompleteConditionalCutRelation {
    destination: usize,
    alternatives: [CompleteAlternativeFrame; 2],
    origins: Vec<ConditionalAlternativeOrigin>,
}
pub struct ConditionalAlternativeOrigin {
    birth: usize,
    original: CfgEdgeId,
    variant: SumVariant,
    cut: usize,
}
impl ConditionalAlternativeOrigin {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn cut(&self) -> usize {
        self.cut
    }
}
impl CompleteConditionalCutRelation {
    pub fn destination(&self) -> usize {
        self.destination
    }
    pub fn alternative(&self, variant: SumVariant) -> &CompleteAlternativeFrame {
        &self.alternatives[variant.ordinal()]
    }
    pub fn custody_examined(&self) -> bool {
        false
    }
    pub fn origins(&self) -> &[ConditionalAlternativeOrigin] {
        &self.origins
    }
}
pub struct ConditionalSourceCut {
    birth: usize,
    key: SourceBirthKey,
    source_prefix: CfgOwnershipFrame,
    frames: Vec<CfgOwnershipFrame>,
    instructions: Vec<InstId>,
}
impl ConditionalSourceCut {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn key(&self) -> SourceBirthKey {
        self.key
    }
    pub fn position(&self) -> usize {
        self.source_prefix.acquisition_order.len()
    }
    pub fn instructions(&self) -> &[InstId] {
        &self.instructions
    }
    pub fn cleanup(&self, index: usize) -> Option<Vec<CleanupAction>> {
        self.frames.get(index).map(|f| f.cleanup_actions())
    }
}
pub struct ConditionalCutIncoming {
    path: usize,
    source: ConditionalSourceCut,
    transport: PromotionIncomingCutRelation,
}
impl ConditionalCutIncoming {
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn source(&self) -> &ConditionalSourceCut {
        &self.source
    }
    pub fn transport(&self) -> &PromotionIncomingCutRelation {
        &self.transport
    }
}
pub struct ConditionalCutAttempt {
    destination: usize,
    incoming: Vec<ConditionalCutIncoming>,
    relation: Option<CompleteConditionalCutRelation>,
    problems: Vec<String>,
}
impl ConditionalCutAttempt {
    pub fn destination(&self) -> usize {
        self.destination
    }
    pub fn incoming(&self) -> &[ConditionalCutIncoming] {
        &self.incoming
    }
    pub fn relation(&self) -> Option<&CompleteConditionalCutRelation> {
        self.relation.as_ref()
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct ConditionalCutRelationsAnalysis<'a> {
    source: PromotionCutRelationsAnalysis<'a>,
    attempts: Vec<ConditionalCutAttempt>,
}
impl<'a> ConditionalCutRelationsAnalysis<'a> {
    pub fn source(&self) -> &PromotionCutRelationsAnalysis<'a> {
        &self.source
    }
    pub fn attempts(&self) -> &[ConditionalCutAttempt] {
        &self.attempts
    }
    pub fn mixed_issuers_examined(&self) -> bool {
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
    anyhow!("P3B2B16BConditionalCut: {reason}")
}

// PROPOSED: a private complete kernel. Active/universe/cut inputs must be issued
// from checked source facts; the public adapter currently issues EMPTY only.
fn normalize(
    frame: &CfgOwnershipFrame,
    destination: usize,
    universe: &[OwnershipAtomId],
    active: &[OwnershipAtomId],
    cut: usize,
) -> Result<CompleteAlternativeFrame> {
    frame.validate_invariant()?;
    let all: HashSet<_> = universe.iter().copied().collect();
    let selected: HashSet<_> = active.iter().copied().collect();
    if all.len() != universe.len() || selected.len() != active.len() || !selected.is_subset(&all) {
        return Err(invalid("duplicate/foreign group owner"));
    }
    if all
        .iter()
        .any(|a| !selected.contains(a) && frame.live_owned.contains(a))
    {
        return Err(invalid("inactive group owner is still live"));
    }
    let end = cut
        .checked_add(active.len())
        .ok_or_else(|| invalid("group cut overflow"))?;
    if end > frame.acquisition_order.len()
        || frame.acquisition_order[cut..end]
            .iter()
            .copied()
            .ne(active.iter().copied().map(CleanupObligation::OwnedAtom))
    {
        return Err(invalid(
            "active group owners are not this exact ordered segment",
        ));
    }
    let mut entries = Vec::new();
    entries.extend(
        frame.acquisition_order[..cut]
            .iter()
            .copied()
            .map(ConditionalEntry::Residual),
    );
    entries.push(ConditionalEntry::Group {
        destination,
        owners: active.to_vec(),
    });
    entries.extend(
        frame.acquisition_order[end..]
            .iter()
            .copied()
            .map(ConditionalEntry::Residual),
    );
    Ok(CompleteAlternativeFrame {
        entries,
        roots: frame.active_stack_roots.clone(),
    })
}
fn assemble(
    destination: usize,
    inputs: &[(ConditionalAlternativeOrigin, CompleteAlternativeFrame)],
) -> Result<CompleteConditionalCutRelation> {
    let mut cases: [Option<CompleteAlternativeFrame>; 2] = [None, None];
    let mut origins = Vec::new();
    let mut seen = HashSet::new();
    for (origin, frame) in inputs {
        if !seen.insert((origin.birth, origin.original, origin.variant)) {
            return Err(invalid("duplicate origin/edge/variant"));
        }
        if frame.group_position() != Some(origin.cut)
            || frame
                .entries
                .iter()
                .filter(|e| matches!(e, ConditionalEntry::Group { .. }))
                .count()
                != 1
            || !frame
                .entries
                .iter()
                .any(|e| matches!(e,ConditionalEntry::Group {destination:d,..}if *d==destination))
        {
            return Err(invalid("canonical group/cut binding differs"));
        }
        if let Some(prior) = &cases[origin.variant.ordinal()] {
            if prior != frame {
                return Err(invalid(
                    "complete alternative frame or actual cut differs across origins",
                ));
            }
        } else {
            cases[origin.variant.ordinal()] = Some(frame.clone());
        }
        origins.push(ConditionalAlternativeOrigin {
            birth: origin.birth,
            original: origin.original,
            variant: origin.variant,
            cut: origin.cut,
        });
    }
    let [left, right] = cases;
    Ok(CompleteConditionalCutRelation {
        destination,
        alternatives: [
            left.ok_or_else(|| invalid("left alternative missing"))?,
            right.ok_or_else(|| invalid("right alternative missing"))?,
        ],
        origins,
    })
}

fn source_cut(
    module: &LirModule,
    function: &LirFunction,
    parent: &PromotionCutRelationsAnalysis<'_>,
    index: usize,
) -> Result<ConditionalSourceCut> {
    let initial = parent.source().source().source().source().source().source();
    let partitions = initial.source();
    let births = partitions.source();
    let birth = &births.births()[index];
    for variant in [SumVariant::Left, SumVariant::Right] {
        let candidates: Vec<_> = partitions.groups()[index]
            .candidates()
            .iter()
            .map(|i| &partitions.candidates()[*i])
            .filter(|c| c.variant() == variant)
            .collect();
        if candidates.len() != 1
            || !candidates[0].declaration_bound()
            || candidates[0].state() != SourcePartitionCandidateState::EmptyMarkerRequired
            || !candidates[0].owners().is_empty()
        {
            return Err(invalid(
                "complete mixed owner/source issuer remains required; empty-only source adapter",
            ));
        }
    }
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry unavailable"))?;
    let semantic = births.source().source().source();
    if semantic.edges().iter().any(|e| e.destination == entry)
        || function.blocks[entry].origin != BlockOrigin::Semantic
    {
        return Err(invalid(
            "ordinary initial source/no-entry-cycle prerequisite missing",
        ));
    }
    let site = birth
        .site()
        .ok_or_else(|| invalid("actual source site missing"))?;
    let snapshot = birth
        .snapshot()
        .and_then(|i| births.snapshots().get(i))
        .ok_or_else(|| invalid("actual source snapshot missing"))?;
    if snapshot.site() != site {
        return Err(invalid("source snapshot identity differs"));
    }
    let start = match site {
        SourceBirthSite::Entry => 0,
        SourceBirthSite::Call { block, instruction } => {
            if block != entry {
                return Err(invalid("cross-block birth needs source issuer"));
            }
            function.blocks[entry]
                .instructions
                .iter()
                .position(|i| *i == instruction)
                .ok_or_else(|| invalid("actual call attachment missing"))?
                + 1
        }
    };
    marker_empty_members(
        module,
        function,
        site,
        semantic.source().source().nodes()[birth.node()].members(),
    )?;
    let prefix = marker_publication_prefix(module, function, birth, snapshot)?;
    let mut frame = snapshot.after_frame().clone();
    marker_unchanged_cut(&prefix, &frame, &frame)?;
    let mut frames = vec![frame.clone()];
    let mut instructions = Vec::new();
    // SOURCE: complete ordinary legacy transition replay, including other group
    // births; after EACH instruction the actual original prefix must persist.
    for &instruction in &function.blocks[entry].instructions[start..] {
        frame = apply_instruction_ownership_under(
            module,
            function,
            entry,
            instruction,
            &frame,
            PlanAuthority::of(module),
        )?;
        marker_unchanged_cut(&prefix, &frame, &frame)?;
        frames.push(frame.clone());
        instructions.push(instruction);
    }
    Ok(ConditionalSourceCut {
        birth: index,
        key: birth.key().ok_or_else(|| invalid("birth key missing"))?,
        source_prefix: prefix,
        frames,
        instructions,
    })
}

fn gather(
    module: &LirModule,
    function: &LirFunction,
    parent: &PromotionCutRelationsAnalysis<'_>,
    out: &mut ConditionalCutAttempt,
) -> Result<()> {
    let initial = parent.source().source().source().source().source().source();
    let births = initial.source().source();
    let frames = births.source().source();
    if frames.status() != CanonicalCarrierFrameStatus::ExistingFramesRecorded {
        return Err(invalid(
            "complete existing canonical/physical frames unavailable",
        ));
    }
    let semantic = frames.source();
    let mixed = semantic.source().source();
    let destination = mixed.nodes()[out.destination].location();
    let super::MixedSumLocation::Parameters { block, .. } = destination else {
        return Err(invalid("destination parameter group missing"));
    };
    let mut originals = HashSet::new();
    for (edge_index, edge) in semantic.edges().iter().enumerate() {
        if edge.destination != block {
            continue;
        }
        if !originals.insert(edge.original) {
            return Err(invalid("duplicate original edge"));
        }
        let paths: Vec<_> = semantic
            .paths()
            .iter()
            .enumerate()
            .filter(|(_, p)| p.edge == edge_index && p.destination_node == out.destination)
            .collect();
        if paths.len() != 1 {
            return Err(invalid(
                "every incoming edge needs exactly one complete group path",
            ));
        }
        let (path_index, path) = paths[0];
        let candidates: Vec<_> = births
            .births()
            .iter()
            .enumerate()
            .filter(|(_, b)| b.node() == path.source_node)
            .collect();
        if candidates.len() != 1 {
            return Err(invalid(
                "actual origin missing/duplicated; no guessed source cut",
            ));
        }
        let (birth_index, birth) = candidates[0];
        let descriptor = birth
            .descriptor()
            .ok_or_else(|| invalid("source descriptor unavailable"))?;
        for node in [
            Some(path.source_node),
            path.via_node,
            Some(path.destination_node),
        ]
        .into_iter()
        .flatten()
        {
            if !mixed
                .carrier_context(node)
                .is_some_and(|c| carrier_context_equal(descriptor, c))
            {
                return Err(invalid("whole semantic context differs"));
            }
        }
        if edge.source_arguments.get(path.source_operands.clone())
            != Some(mixed.nodes()[path.source_node].members())
            || edge
                .destination_arguments
                .get(path.destination_operands.clone())
                != path
                    .via_node
                    .map(|n| mixed.nodes()[n].members())
                    .or(Some(mixed.nodes()[path.source_node].members()))
        {
            return Err(invalid("whole source/forward tuple differs"));
        }
        let cut = source_cut(module, function, parent, birth_index)?;
        if edge.original.source != function.entry_block.unwrap() {
            return Err(invalid("actual source block differs"));
        }
        let row = frames
            .frame_for_edge(edge_index)
            .ok_or_else(|| invalid("incoming frame missing"))?;
        if row.original() != edge.original || cut.frames.last() != Some(row.source_frame()) {
            return Err(invalid(
                "complete actual final source/original edge differs",
            ));
        }
        let transport = transport_bound_empty_cut(
            module,
            function,
            edge,
            path,
            path_index,
            &cut.source_prefix,
            row.source_frame(),
            row.destination_frame(),
            row.physical_check(),
        )?;
        out.incoming.push(ConditionalCutIncoming {
            path: path_index,
            source: cut,
            transport,
        });
    }
    if out.incoming.is_empty() {
        return Err(invalid("no actual incoming origins"));
    }
    Ok(())
}
/// Optional full-alternative comparison. Source-issued population is currently
/// all-empty only; mixed/private kernel tests do not issue a public certificate.
pub fn analyze_conditional_cut_relations(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<ConditionalCutRelationsAnalysis<'_>> {
    let parent = analyze_promotion_cut_relations(module, id)?;
    let function = &module.functions[id];
    let semantic = parent
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source()
        .source();
    let mut destinations = Vec::new();
    for p in semantic.paths() {
        if !destinations.contains(&p.destination_node) {
            destinations.push(p.destination_node);
        }
    }
    let mut attempts = Vec::new();
    for destination in destinations {
        let mut out = ConditionalCutAttempt {
            destination,
            incoming: Vec::new(),
            relation: None,
            problems: Vec::new(),
        };
        if let Err(e) = gather(module, function, &parent, &mut out) {
            out.problems.push(format!("{e:#}"));
        }
        if out.problems.is_empty() {
            let mut cases = Vec::new();
            for incoming in &out.incoming {
                let (prefix, frame) = incoming.transport.bound_destination_frames();
                for variant in [SumVariant::Left, SumVariant::Right] {
                    match normalize(frame, destination, &[], &[], prefix.acquisition_order.len()) {
                        Ok(f) => cases.push((
                            ConditionalAlternativeOrigin {
                                birth: incoming.source.birth,
                                original: incoming.transport.original(),
                                variant,
                                cut: prefix.acquisition_order.len(),
                            },
                            f,
                        )),
                        Err(e) => out.problems.push(format!("{e:#}")),
                    }
                }
            }
            if out.problems.is_empty() {
                match assemble(destination, &cases) {
                    Ok(r) => out.relation = Some(r),
                    Err(e) => out.problems.push(format!("{e:#}")),
                }
            }
        }
        attempts.push(out);
    }
    Ok(ConditionalCutRelationsAnalysis {
        source: parent,
        attempts,
    })
}
#[cfg(test)]
mod kernel_tests {
    use super::*;
    use crate::lir::ids::{BlockId, StackEnvironmentSlot};
    fn atom(i: u32) -> OwnershipAtomId {
        OwnershipAtomId::from_u32(i)
    }
    fn frame(ids: &[u32]) -> CfgOwnershipFrame {
        let mut f = CfgOwnershipFrame::default();
        for i in ids {
            f.acquire(InstId::from_u32(0), atom(*i)).unwrap();
        }
        f
    }
    fn case(
        variant: SumVariant,
        origin: usize,
        frame: CompleteAlternativeFrame,
    ) -> (ConditionalAlternativeOrigin, CompleteAlternativeFrame) {
        (
            ConditionalAlternativeOrigin {
                birth: origin,
                original: CfgEdgeId {
                    source: BlockId::from_u32(origin as u32),
                    successor_ordinal: 0,
                },
                variant,
                cut: frame.group_position().unwrap(),
            },
            frame,
        )
    }
    fn empty(f: &CfgOwnershipFrame, cut: usize) -> CompleteAlternativeFrame {
        normalize(f, 7, &[], &[], cut).unwrap()
    }
    #[test]
    fn p3b2b16b_mixed_opposite_birth_positions_are_kept_per_alternative() {
        let l = empty(&frame(&[2]), 0);
        let r = normalize(&frame(&[2, 9]), 7, &[atom(9)], &[atom(9)], 1).unwrap();
        let a = assemble(
            7,
            &[case(SumVariant::Left, 0, l), case(SumVariant::Right, 1, r)],
        )
        .unwrap();
        assert_eq!(a.alternative(SumVariant::Left).group_position(), Some(0));
        assert_eq!(a.alternative(SumVariant::Right).group_position(), Some(1));
        assert_eq!(a.origins().len(), 2);
        assert_eq!(a.alternative(SumVariant::Left).group_owners(), &[]);
        assert_eq!(a.alternative(SumVariant::Right).group_owners(), &[atom(9)]);
        assert!(!a.custody_examined());
    }
    #[test]
    fn p3b2b16b_swapping_case_lookup_never_reorders_cleanup() {
        let f = frame(&[2, 3]);
        let l = empty(&f, 0);
        let r = empty(&f, 2);
        let a = assemble(
            7,
            &[case(SumVariant::Right, 1, r), case(SumVariant::Left, 0, l)],
        )
        .unwrap();
        assert_eq!(
            a.alternative(SumVariant::Left).residual_cleanup(),
            f.cleanup_actions()
        );
        assert_eq!(
            a.alternative(SumVariant::Right).residual_cleanup(),
            f.cleanup_actions()
        );
    }
    #[test]
    fn p3b2b16b_equal_physical_frames_do_not_erase_opposite_empty_cuts() {
        let f = frame(&[2, 3]);
        assert!(
            assemble(
                7,
                &[
                    case(SumVariant::Left, 0, empty(&f, 0)),
                    case(SumVariant::Left, 1, empty(&f, 2)),
                    case(SumVariant::Right, 2, empty(&f, 0))
                ]
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_equal_owner_sets_with_different_residual_order_refuse() {
        assert!(
            assemble(
                7,
                &[
                    case(SumVariant::Left, 0, empty(&frame(&[2, 3]), 0)),
                    case(SumVariant::Left, 1, empty(&frame(&[3, 2]), 0)),
                    case(SumVariant::Right, 2, empty(&frame(&[2, 3]), 0))
                ]
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_complete_active_stack_roots_participate_in_relation() {
        let f = frame(&[2]);
        let mut g = f.clone();
        g.active_stack_roots.insert(BorrowRoot::StackEnvironment {
            owner: crate::pcg::ids::DefId::from_u32(1),
            slot: StackEnvironmentSlot::from_u32(3),
        });
        assert!(
            assemble(
                7,
                &[
                    case(SumVariant::Left, 0, empty(&f, 0)),
                    case(SumVariant::Left, 1, empty(&g, 0)),
                    case(SumVariant::Right, 2, empty(&f, 0))
                ]
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_inactive_owned_leaf_cannot_be_hidden_in_residual() {
        assert!(normalize(&frame(&[2, 9]), 7, &[atom(9)], &[], 0).is_err());
    }
    #[test]
    fn p3b2b16b_foreign_active_owner_cannot_be_issued() {
        assert!(normalize(&frame(&[9]), 7, &[], &[atom(9)], 0).is_err());
    }
    #[test]
    fn p3b2b16b_duplicate_active_owner_cannot_be_compacted() {
        assert!(normalize(&frame(&[9]), 7, &[atom(9)], &[atom(9), atom(9)], 0).is_err());
    }
    #[test]
    fn p3b2b16b_noncontiguous_group_leaves_cannot_cross_an_obligation() {
        assert!(
            normalize(
                &frame(&[8, 2, 9]),
                7,
                &[atom(8), atom(9)],
                &[atom(8), atom(9)],
                0
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_ordered_group_leaves_are_not_sorted() {
        assert!(
            normalize(
                &frame(&[8, 9]),
                7,
                &[atom(8), atom(9)],
                &[atom(9), atom(8)],
                0
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_missing_alternative_is_not_vacuous_completion() {
        assert!(assemble(7, &[case(SumVariant::Left, 0, empty(&frame(&[2]), 0))]).is_err());
    }
    #[test]
    fn p3b2b16b_duplicate_origin_edge_variant_refuses() {
        let f = frame(&[2]);
        assert!(
            assemble(
                7,
                &[
                    case(SumVariant::Left, 0, empty(&f, 0)),
                    case(SumVariant::Left, 0, empty(&f, 0)),
                    case(SumVariant::Right, 1, empty(&f, 0))
                ]
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_foreign_canonical_group_label_refuses() {
        let f = frame(&[2]);
        let g = normalize(&f, 8, &[], &[], 0).unwrap();
        assert!(
            assemble(
                7,
                &[
                    case(SumVariant::Left, 0, g),
                    case(SumVariant::Right, 1, empty(&f, 0))
                ]
            )
            .is_err()
        );
    }
    #[test]
    fn p3b2b16b_distinct_active_owner_identities_do_not_merge() {
        assert!(
            assemble(
                7,
                &[
                    case(
                        SumVariant::Left,
                        0,
                        normalize(&frame(&[8]), 7, &[atom(8)], &[atom(8)], 0).unwrap()
                    ),
                    case(
                        SumVariant::Left,
                        1,
                        normalize(&frame(&[9]), 7, &[atom(9)], &[atom(9)], 0).unwrap()
                    ),
                    case(SumVariant::Right, 2, empty(&frame(&[]), 0))
                ]
            )
            .is_err()
        );
    }
}

// PROPOSED: source-tag guard facts do not issue mixed owners or custody.
pub mod variant_source_guards;

// PROPOSED: K3 adapter consumes checked direct-edge source records only. The
// complete kernel above is unchanged; there is no raw public cut/owner API.
pub(super) fn assemble_direct_constructor_join(
    destination: usize,
    edges: &[super::DirectConstructorJoinEdge],
) -> Result<CompleteConditionalCutRelation> {
    let universe: Vec<_> = edges
        .iter()
        .filter_map(|e| e.source().whole_owner().map(|w| w.0))
        .collect();
    let mut inputs = Vec::new();
    for edge in edges {
        let active: Vec<_> = edge
            .source()
            .whole_owner()
            .map(|w| w.0)
            .into_iter()
            .collect();
        let frame = normalize(edge.frame(), destination, &universe, &active, edge.cut())?;
        inputs.push((
            ConditionalAlternativeOrigin {
                birth: edge.source().instruction().as_u32() as usize,
                original: edge.edge(),
                variant: edge.source().variant(),
                cut: edge.cut(),
            },
            frame,
        ));
    }
    assemble(destination, &inputs)
}
