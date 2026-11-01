//! PROPOSED: variant-specific metadata/frame observations, never live Own.
use super::{
    CallResultTagState, CanonicalCarrierFramesAnalysis, CfgOwnershipFrame, CleanupObligation,
    OwnerBundleInput, RecordedOwnerInput, RootVariantOwnerInputs, analyze_canonical_carrier_frames,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{LirFunctionId, OwnershipAtomId};
use crate::lir::inst::SumVariant;
use crate::lir::module::LirModule;
use anyhow::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerFrameSide {
    Source,
    Destination,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerFrameProblem {
    FrameUnavailable,
    MissingBundle,
    /// Index in the selected projected input/bundle problem list, not the
    /// original-only Mixed report's root table.
    ParentMetadata {
        problem: usize,
    },
    MemberArray,
    MemberBinding {
        input: usize,
    },
    MissingAtom {
        input: usize,
    },
    MissingToken {
        input: usize,
    },
    RepeatedAtom {
        first: usize,
        second: usize,
    },
    RepeatedToken {
        first: usize,
        second: usize,
    },
    AtomNotLive {
        input: usize,
    },
    AcquisitionMissing {
        input: usize,
    },
    AcquisitionRepeated {
        input: usize,
    },
}

pub struct OwnerAtomFrameObservation {
    pub recorded: RecordedOwnerInput,
    pub value_atom: Option<OwnershipAtomId>,
    pub live: Option<bool>,
    /// Exact positions in the heterogeneous frame, never sorted or compacted.
    pub acquisition_positions: Vec<usize>,
}

pub struct OwnerCandidateFrameObservation {
    pub path: usize,
    pub side: OwnerFrameSide,
    /// Index in ConditionalOwnerFramesAnalysis::owner_inputs().
    pub owner_input: usize,
    pub bundle: Option<usize>,
    pub known_empty: bool,
    pub atoms: Vec<OwnerAtomFrameObservation>,
    pub problems: Vec<OwnerFrameProblem>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerSlotRelation {
    Unexamined,
    EmptyOwnersNoCut,
    EqualPositions,
    DifferentPositions,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnerResidualRelation {
    Unexamined,
    Equal,
    Different,
}

pub struct ConditionalOwnerFramePair {
    pub path: usize,
    pub variant: SumVariant,
    pub source_candidate: usize,
    pub destination_candidate: usize,
    pub same_origin: bool,
    pub slots: OwnerSlotRelation,
    pub residual: OwnerResidualRelation,
}

impl ConditionalOwnerFramePair {
    /// Even exact local membership/order/residual facts do not bind a live
    /// conditional group, issuer, acquisition cut, loan or custody transfer.
    pub fn custody_examined(&self) -> bool {
        false
    }
}

pub struct ConditionalOwnerFramePath {
    pub path: usize,
    pub source_observed: CallResultTagState,
    pub forward_observed: Option<CallResultTagState>,
    pub intermediate_owner_frame_unexamined: bool,
    pub source_candidates: Vec<usize>,
    pub destination_candidates: Vec<usize>,
    pub pairs: Vec<usize>,
    pub missing_source_inputs: Vec<SumVariant>,
    pub missing_destination_inputs: Vec<SumVariant>,
}

pub struct ConditionalOwnerFramesAnalysis<'a> {
    source: CanonicalCarrierFramesAnalysis<'a>,
    owner_inputs: Vec<RootVariantOwnerInputs>,
    paths: Vec<ConditionalOwnerFramePath>,
    candidates: Vec<OwnerCandidateFrameObservation>,
    pairs: Vec<ConditionalOwnerFramePair>,
}

impl<'a> ConditionalOwnerFramesAnalysis<'a> {
    pub fn source(&self) -> &CanonicalCarrierFramesAnalysis<'a> {
        &self.source
    }
    /// Local metadata projections for actual source/destination nodes. These
    /// do not extend the parent's original-root or issuer declarations.
    pub fn owner_inputs(&self) -> &[RootVariantOwnerInputs] {
        &self.owner_inputs
    }
    pub fn paths(&self) -> &[ConditionalOwnerFramePath] {
        &self.paths
    }
    pub fn candidates(&self) -> &[OwnerCandidateFrameObservation] {
        &self.candidates
    }
    pub fn pairs(&self) -> &[ConditionalOwnerFramePair] {
        &self.pairs
    }
}

fn project(
    function: &LirFunction,
    members: &[crate::lir::ids::ValueId],
    root: &RootVariantOwnerInputs,
    bundle: Option<&OwnerBundleInput>,
    frame: Option<&CfgOwnershipFrame>,
    path: usize,
    side: OwnerFrameSide,
    owner_input: usize,
    bundle_index: Option<usize>,
) -> OwnerCandidateFrameObservation {
    let mut row = OwnerCandidateFrameObservation {
        path,
        side,
        owner_input,
        bundle: bundle_index,
        known_empty: root.known_empty,
        atoms: Vec::new(),
        problems: Vec::new(),
    };
    if frame.is_none() {
        row.problems.push(OwnerFrameProblem::FrameUnavailable);
    }
    if !root.known_empty && root.managed_members.is_empty() {
        row.problems.push(OwnerFrameProblem::MemberArray);
    }
    let Some(bundle) = bundle else {
        if !root.known_empty {
            row.problems.push(OwnerFrameProblem::MissingBundle);
        }
        if !root.managed_members.is_empty() && root.known_empty {
            row.problems.push(OwnerFrameProblem::MemberArray);
        }
        return row;
    };
    for problem in 0..bundle.problems.len() {
        row.problems
            .push(OwnerFrameProblem::ParentMetadata { problem });
    }
    if root.known_empty
        || bundle
            .inputs
            .iter()
            .map(|input| input.member)
            .ne(root.managed_members.iter().copied())
    {
        row.problems.push(OwnerFrameProblem::MemberArray);
    }
    for (index, input) in bundle.inputs.iter().enumerate() {
        if members.get(input.member).copied() != Some(input.value) {
            row.problems
                .push(OwnerFrameProblem::MemberBinding { input: index });
        }
        if input.atom.is_none() {
            row.problems
                .push(OwnerFrameProblem::MissingAtom { input: index });
        }
        if input.token.is_none() {
            row.problems
                .push(OwnerFrameProblem::MissingToken { input: index });
        }
        for (first, prior) in bundle.inputs[..index].iter().enumerate() {
            if input.atom.is_some() && input.atom == prior.atom {
                row.problems.push(OwnerFrameProblem::RepeatedAtom {
                    first,
                    second: index,
                });
            }
            if input.token.is_some() && input.token == prior.token {
                row.problems.push(OwnerFrameProblem::RepeatedToken {
                    first,
                    second: index,
                });
            }
        }
        let live = frame
            .zip(input.atom)
            .map(|(frame, atom)| frame.live_owned.contains(&atom));
        let positions = match (frame, input.atom) {
            (Some(frame), Some(atom)) => frame
                .acquisition_order
                .iter()
                .enumerate()
                .filter_map(|(position, obligation)| {
                    (*obligation == CleanupObligation::OwnedAtom(atom)).then_some(position)
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        if live == Some(false) {
            row.problems
                .push(OwnerFrameProblem::AtomNotLive { input: index });
        }
        if frame.is_some() && input.atom.is_some() {
            if positions.is_empty() {
                row.problems
                    .push(OwnerFrameProblem::AcquisitionMissing { input: index });
            }
            if positions.len() > 1 {
                row.problems
                    .push(OwnerFrameProblem::AcquisitionRepeated { input: index });
            }
        }
        row.atoms.push(OwnerAtomFrameObservation {
            recorded: *input,
            value_atom: function
                .values
                .get(input.value)
                .and_then(|value| value.ownership_atom.expand()),
            live,
            acquisition_positions: positions,
        });
    }
    row
}

fn selected(row: &OwnerCandidateFrameObservation, atom: OwnershipAtomId) -> bool {
    row.atoms
        .iter()
        .any(|input| input.recorded.atom == Some(atom))
}

fn residual_equal(
    a: &CfgOwnershipFrame,
    b: &CfgOwnershipFrame,
    source: &OwnerCandidateFrameObservation,
    destination: &OwnerCandidateFrameObservation,
) -> bool {
    let keep_a = |obligation: &&CleanupObligation| !matches!(**obligation, CleanupObligation::OwnedAtom(atom) if selected(source, atom));
    let keep_b = |obligation: &&CleanupObligation| !matches!(**obligation, CleanupObligation::OwnedAtom(atom) if selected(destination, atom));
    a.acquisition_order
        .iter()
        .filter(keep_a)
        .eq(b.acquisition_order.iter().filter(keep_b))
        && a.active_stack_roots == b.active_stack_roots
        && a.live_owned
            .iter()
            .filter(|atom| !selected(source, **atom))
            .all(|atom| b.live_owned.contains(atom) && !selected(destination, *atom))
        && b.live_owned
            .iter()
            .filter(|atom| !selected(destination, **atom))
            .all(|atom| a.live_owned.contains(atom) && !selected(source, *atom))
}

fn pair(
    path: usize,
    variant: SumVariant,
    source_index: usize,
    destination_index: usize,
    candidates: &[OwnerCandidateFrameObservation],
    roots: &[RootVariantOwnerInputs],
    frames: Option<(&CfgOwnershipFrame, &CfgOwnershipFrame)>,
) -> ConditionalOwnerFramePair {
    let source = &candidates[source_index];
    let destination = &candidates[destination_index];
    let same_origin = roots[source.owner_input].origin == roots[destination.owner_input].origin;
    let mut row = ConditionalOwnerFramePair {
        path,
        variant,
        source_candidate: source_index,
        destination_candidate: destination_index,
        same_origin,
        slots: OwnerSlotRelation::Unexamined,
        residual: OwnerResidualRelation::Unexamined,
    };
    let Some((input_frame, output_frame)) = frames else {
        return row;
    };
    if !same_origin || !source.problems.is_empty() || !destination.problems.is_empty() {
        return row;
    }
    if roots[source.owner_input].managed_members != roots[destination.owner_input].managed_members {
        return row;
    }
    row.slots = if source.known_empty && destination.known_empty {
        OwnerSlotRelation::EmptyOwnersNoCut
    } else if source
        .atoms
        .iter()
        .map(|atom| &atom.acquisition_positions)
        .eq(destination
            .atoms
            .iter()
            .map(|atom| &atom.acquisition_positions))
    {
        OwnerSlotRelation::EqualPositions
    } else {
        OwnerSlotRelation::DifferentPositions
    };
    row.residual = if residual_equal(input_frame, output_frame, source, destination) {
        OwnerResidualRelation::Equal
    } else {
        OwnerResidualRelation::Different
    };
    row
}

/// Correlates every root/bundle alternative with the already recorded old
/// input/output frames. Both variants remain separate observations, never
/// simultaneous acquisitions. Fresh forward tags keep their own observations.
pub fn analyze_conditional_owner_frames(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<ConditionalOwnerFramesAnalysis<'_>> {
    let source = analyze_canonical_carrier_frames(module, id)?;
    let function = &module.functions[id];
    let semantic = source.source();
    let carrier = semantic.source();
    let mixed = carrier.source();
    let mut roots = Vec::new();
    let mut paths = Vec::new();
    let mut candidates = Vec::new();
    let mut pairs = Vec::new();
    for (path_index, path) in semantic.paths().iter().enumerate() {
        let frame = source.frame_for_edge(path.edge);
        let mut row = ConditionalOwnerFramePath {
            path: path_index,
            source_observed: carrier.checks()[path.first_check].observed,
            forward_observed: path
                .forward_check
                .map(|check| carrier.checks()[check].observed),
            intermediate_owner_frame_unexamined: path.via_node.is_some(),
            source_candidates: Vec::new(),
            destination_candidates: Vec::new(),
            pairs: Vec::new(),
            missing_source_inputs: Vec::new(),
            missing_destination_inputs: Vec::new(),
        };
        for (side, node) in [
            (OwnerFrameSide::Source, path.source_node),
            (OwnerFrameSide::Destination, path.destination_node),
        ] {
            let start = roots.len();
            roots.extend(mixed.node_owner_inputs(function, node)?);
            for (relative, root) in roots[start..].iter().enumerate() {
                let owner_input = start + relative;
                let members = mixed.nodes()[node].members();
                let mut add = |bundle: Option<usize>| {
                    let selected = bundle.map(|index| &root.bundles[index]);
                    let input_frame = frame.map(|frame| match side {
                        OwnerFrameSide::Source => frame.source_frame(),
                        OwnerFrameSide::Destination => frame.destination_frame(),
                    });
                    let index = candidates.len();
                    candidates.push(project(
                        function,
                        members,
                        root,
                        selected,
                        input_frame,
                        path_index,
                        side,
                        owner_input,
                        bundle,
                    ));
                    match side {
                        OwnerFrameSide::Source => row.source_candidates.push(index),
                        OwnerFrameSide::Destination => row.destination_candidates.push(index),
                    }
                };
                if root.bundles.is_empty() {
                    add(None);
                } else {
                    for index in 0..root.bundles.len() {
                        add(Some(index));
                    }
                }
            }
        }
        for variant in [SumVariant::Left, SumVariant::Right] {
            if !row
                .source_candidates
                .iter()
                .any(|index| roots[candidates[*index].owner_input].variant == variant)
            {
                row.missing_source_inputs.push(variant);
            }
            if !row
                .destination_candidates
                .iter()
                .any(|index| roots[candidates[*index].owner_input].variant == variant)
            {
                row.missing_destination_inputs.push(variant);
            }
        }
        for source_index in &row.source_candidates {
            for destination_index in &row.destination_candidates {
                let variant = roots[candidates[*source_index].owner_input].variant;
                if roots[candidates[*destination_index].owner_input].variant != variant {
                    continue;
                }
                row.pairs.push(pairs.len());
                pairs.push(pair(
                    path_index,
                    variant,
                    *source_index,
                    *destination_index,
                    &candidates,
                    &roots,
                    frame.map(|frame| (frame.source_frame(), frame.destination_frame())),
                ));
            }
        }
        paths.push(row);
    }
    Ok(ConditionalOwnerFramesAnalysis {
        source,
        owner_inputs: roots,
        paths,
        candidates,
        pairs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::ids::{InstId, OwnershipTokenId, StackEnvironmentSlot, ValueId};
    use crate::lir::provenance::BorrowRoot;
    use crate::lir::types::AbiSignature;
    use crate::pcg::arena::SourceAnchor;
    fn atom(n: u32) -> OwnershipAtomId {
        OwnershipAtomId::from_u32(n)
    }
    fn function() -> LirFunction {
        LirFunction::new_runtime_shim(
            "abstract_owner_projection".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        )
    }
    fn root(empty: bool) -> RootVariantOwnerInputs {
        RootVariantOwnerInputs {
            node: 0,
            origin: 0,
            variant: SumVariant::Left,
            managed_members: if empty { Vec::new() } else { vec![1, 2] },
            known_empty: empty,
            bundles: Vec::new(),
        }
    }
    fn bundle() -> OwnerBundleInput {
        OwnerBundleInput {
            bundle: crate::lir::ids::ValueBundleId::from_u32(0),
            problems: Vec::new(),
            inputs: vec![
                RecordedOwnerInput {
                    member: 1,
                    value: ValueId::from_u32(11),
                    atom: Some(atom(1)),
                    token: Some(OwnershipTokenId::from_u32(1)),
                },
                RecordedOwnerInput {
                    member: 2,
                    value: ValueId::from_u32(12),
                    atom: Some(atom(2)),
                    token: Some(OwnershipTokenId::from_u32(2)),
                },
            ],
        }
    }
    fn members() -> Vec<ValueId> {
        vec![
            ValueId::from_u32(10),
            ValueId::from_u32(11),
            ValueId::from_u32(12),
        ]
    }
    fn frame() -> CfgOwnershipFrame {
        let mut f = CfgOwnershipFrame::default();
        let inst = InstId::from_u32(0);
        f.acquire(inst, atom(1)).unwrap();
        f.acquire_obligation(
            inst,
            CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(7)),
        )
        .unwrap();
        f.acquire(inst, atom(2)).unwrap();
        f.acquire(inst, atom(9)).unwrap();
        f.active_stack_roots.insert(BorrowRoot::StackEnvironment {
            owner: crate::pcg::ids::DefId::from_u32(90),
            slot: StackEnvironmentSlot::from_u32(7),
        });
        f
    }
    fn projected(
        r: &RootVariantOwnerInputs,
        b: Option<&OwnerBundleInput>,
        f: Option<&CfgOwnershipFrame>,
    ) -> OwnerCandidateFrameObservation {
        project(
            &function(),
            &members(),
            r,
            b,
            f,
            0,
            OwnerFrameSide::Source,
            0,
            b.map(|_| 0),
        )
    }

    #[test]
    fn p3b2b7_projection_keeps_real_noncontiguous_heterogeneous_positions() {
        let r = projected(&root(false), Some(&bundle()), Some(&frame()));
        assert!(r.problems.is_empty());
        assert_eq!(r.atoms[0].acquisition_positions, vec![0]);
        assert_eq!(r.atoms[1].acquisition_positions, vec![2]);
        assert!(r.atoms.iter().all(|a| a.live == Some(true)));
        assert_eq!(r.atoms[0].recorded.atom, Some(atom(1)));
    }
    #[test]
    fn p3b2b7_logical_order_is_never_replaced_by_sorted_frame_positions() {
        let mut f = frame();
        f.acquisition_order.swap(0, 2);
        let r = projected(&root(false), Some(&bundle()), Some(&f));
        assert!(r.problems.is_empty());
        assert_eq!(
            r.atoms
                .iter()
                .map(|a| a.acquisition_positions[0])
                .collect::<Vec<_>>(),
            vec![2, 0]
        );
    }
    #[test]
    fn p3b2b7_repeated_token_with_distinct_atoms_is_not_hidden_by_atom_uniqueness() {
        let mut b = bundle();
        b.inputs[1].token = b.inputs[0].token;
        let r = projected(&root(false), Some(&b), Some(&frame()));
        assert!(r.problems.contains(&OwnerFrameProblem::RepeatedToken {
            first: 0,
            second: 1
        }));
        assert!(
            !r.problems
                .iter()
                .any(|p| matches!(p, OwnerFrameProblem::RepeatedAtom { .. }))
        );
    }
    #[test]
    fn p3b2b7_repeated_atom_and_missing_token_remain_explicit() {
        let mut b = bundle();
        b.inputs[1].atom = b.inputs[0].atom;
        b.inputs[1].token = None;
        let r = projected(&root(false), Some(&b), Some(&frame()));
        assert!(r.problems.contains(&OwnerFrameProblem::RepeatedAtom {
            first: 0,
            second: 1
        }));
        assert!(
            r.problems
                .contains(&OwnerFrameProblem::MissingToken { input: 1 })
        );
        assert_eq!(r.atoms.len(), 2);
    }
    #[test]
    fn p3b2b7_live_set_membership_does_not_erase_missing_acquisition_position() {
        let mut f = frame();
        f.acquisition_order
            .retain(|o| *o != CleanupObligation::OwnedAtom(atom(1)));
        let r = projected(&root(false), Some(&bundle()), Some(&f));
        assert_eq!(r.atoms[0].live, Some(true));
        assert!(
            r.problems
                .contains(&OwnerFrameProblem::AcquisitionMissing { input: 0 })
        );
    }
    #[test]
    fn p3b2b7_acquisition_position_does_not_erase_dead_or_repeated_atom() {
        let mut f = frame();
        f.live_owned.remove(&atom(1));
        f.acquisition_order
            .push(CleanupObligation::OwnedAtom(atom(2)));
        let r = projected(&root(false), Some(&bundle()), Some(&f));
        assert!(
            r.problems
                .contains(&OwnerFrameProblem::AtomNotLive { input: 0 })
        );
        assert!(
            r.problems
                .contains(&OwnerFrameProblem::AcquisitionRepeated { input: 1 })
        );
    }
    #[test]
    fn p3b2b7_parent_metadata_and_exact_member_binding_problems_are_preserved() {
        let mut b = bundle();
        b.problems
            .push(super::super::OwnerInputProblem::OriginMismatch);
        b.inputs[0].value = ValueId::from_u32(99);
        let r = projected(&root(false), Some(&b), Some(&frame()));
        assert!(
            r.problems
                .contains(&OwnerFrameProblem::ParentMetadata { problem: 0 })
        );
        assert!(
            r.problems
                .contains(&OwnerFrameProblem::MemberBinding { input: 0 })
        );
    }
    #[test]
    fn p3b2b7_no_frame_is_unknown_and_missing_bundle_is_not_known_empty() {
        let r = projected(&root(false), None, None);
        assert!(!r.known_empty);
        assert!(r.problems.contains(&OwnerFrameProblem::FrameUnavailable));
        assert!(r.problems.contains(&OwnerFrameProblem::MissingBundle));
        let b = bundle();
        let r = projected(&root(false), Some(&b), None);
        assert!(r.atoms.iter().all(|a| a.live.is_none()));
    }
    #[test]
    fn p3b2b7_empty_alternative_records_no_cut_but_retains_full_residual() {
        let root = root(true);
        let f = frame();
        let c = vec![
            projected(&root, None, Some(&f)),
            projected(&root, None, Some(&f)),
        ];
        let p = pair(0, SumVariant::Left, 0, 1, &c, &[root], Some((&f, &f)));
        assert_eq!(p.slots, OwnerSlotRelation::EmptyOwnersNoCut);
        assert_eq!(p.residual, OwnerResidualRelation::Equal);
        assert!(!p.custody_examined());
        assert!(c.iter().all(|c| c.atoms.is_empty()));
    }
    #[test]
    fn p3b2b7_frame_residual_includes_unselected_owners_and_stack_roots() {
        let r = root(false);
        let f = frame();
        let c = vec![
            projected(&r, Some(&bundle()), Some(&f)),
            projected(&r, Some(&bundle()), Some(&f)),
        ];
        let mut other = f.clone();
        other.live_owned.remove(&atom(9));
        other
            .acquisition_order
            .retain(|o| *o != CleanupObligation::OwnedAtom(atom(9)));
        assert!(!residual_equal(&f, &other, &c[0], &c[1]));
        let mut other = f.clone();
        other.active_stack_roots.clear();
        assert!(!residual_equal(&f, &other, &c[0], &c[1]));
    }
    #[test]
    fn p3b2b7_residual_order_is_not_just_owned_set_or_sorted_obligations() {
        let r = root(false);
        let f = frame();
        let c = projected(&r, Some(&bundle()), Some(&f));
        let mut other = f.clone();
        other.acquisition_order.swap(1, 3);
        assert!(!residual_equal(&f, &other, &c, &c));
        assert_eq!(f.live_owned, other.live_owned);
    }
    #[test]
    fn p3b2b7_different_root_origins_remain_pairs_with_unexamined_relations() {
        let r = root(true);
        let f = frame();
        let mut c = vec![projected(&r, None, Some(&f)), projected(&r, None, Some(&f))];
        let mut other = root(true);
        other.origin = 1;
        c[1].owner_input = 1;
        let p = pair(0, SumVariant::Left, 0, 1, &c, &[r, other], Some((&f, &f)));
        assert!(!p.same_origin);
        assert_eq!(p.slots, OwnerSlotRelation::Unexamined);
        assert_eq!(p.residual, OwnerResidualRelation::Unexamined);
    }
    #[test]
    fn p3b2b7_actual_value_atom_is_recorded_without_replacing_field_atom() {
        let mut function = function();
        let mut b = crate::lir::builder::LirFunctionBuilder::new(&mut function);
        let block = b.create_block();
        let value = b.append_instruction(
            block,
            crate::lir::inst::Instruction::IConst { value: 0 },
            &[crate::compiler::lowering_plan::RepresentationId::from_u32(
                0,
            )],
            &[crate::lir::types::LirType::I64],
            SourceAnchor::default(),
        )[0];
        b.function_mut().values[value].ownership_atom = Some(atom(99)).into();
        b.finish().unwrap();
        let mut inputs = bundle();
        inputs.inputs[0].value = value;
        let mut members = members();
        members[1] = value;
        let row = project(
            &function,
            &members,
            &root(false),
            Some(&inputs),
            Some(&frame()),
            0,
            OwnerFrameSide::Source,
            0,
            Some(0),
        );
        assert_eq!(row.atoms[0].value_atom, Some(atom(99)));
        assert_eq!(row.atoms[0].recorded.atom, Some(atom(1)));
        assert_eq!(row.atoms[0].live, Some(true));
    }
    #[test]
    fn p3b2b7_nonempty_renamed_slots_and_residuals_are_facts_without_custody() {
        let root = root(false);
        let input = frame();
        let mut output = input.clone();
        let edge = crate::lir::provenance::CfgEdgeId {
            source: crate::lir::ids::BlockId::from_u32(0),
            successor_ordinal: 0,
        };
        output.rename(edge, atom(1), atom(3)).unwrap();
        output.rename(edge, atom(2), atom(4)).unwrap();
        let mut destination = bundle();
        for (i, record) in destination.inputs.iter_mut().enumerate() {
            record.atom = Some(atom(i as u32 + 3));
            record.token = Some(OwnershipTokenId::from_u32(i as u32 + 3));
        }
        let candidates = vec![
            projected(&root, Some(&bundle()), Some(&input)),
            projected(&root, Some(&destination), Some(&output)),
        ];
        let p = pair(
            0,
            SumVariant::Left,
            0,
            1,
            &candidates,
            &[root],
            Some((&input, &output)),
        );
        assert_eq!(p.slots, OwnerSlotRelation::EqualPositions);
        assert_eq!(p.residual, OwnerResidualRelation::Equal);
        assert!(!p.custody_examined());
        output.acquisition_order.swap(0, 2);
        let root = super::tests::root(false);
        let candidates = vec![
            projected(&root, Some(&bundle()), Some(&input)),
            projected(&root, Some(&destination), Some(&output)),
        ];
        let p = pair(
            0,
            SumVariant::Left,
            0,
            1,
            &candidates,
            &[root],
            Some((&input, &output)),
        );
        assert_eq!(p.slots, OwnerSlotRelation::DifferentPositions);
        assert_eq!(p.residual, OwnerResidualRelation::Equal);
        assert!(!p.custody_examined());
    }
}
