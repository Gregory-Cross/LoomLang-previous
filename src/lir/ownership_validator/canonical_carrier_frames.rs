//! PROPOSED: optional existing canonical-frame replay beside carrier paths.
//! This is not conditional Own, a read permit, or an activation decision.
use super::{
    BlockOwnershipEntry, CfgOwnershipFrame, FunctionOwnershipValidationReport, OwnershipValidator,
    PlanAuthority, SemanticCarrierEdgesAnalysis, SemanticOwnershipEdge,
    analyze_semantic_carrier_edges, append_ordinary_trampoline_input_rows,
    apply_instruction_ownership_under, entry_ownership_frame, merge_canonical_entry,
    semantic_ownership_edges, transfer_semantic_ownership_edge,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{LirFunctionId, OwnershipAtomId};
use crate::lir::module::LirModule;
use crate::lir::provenance::{BorrowRoot, CfgEdgeId, CleanupAction};
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanonicalCarrierFrameStatus {
    NoCarrierObservation,
    ExistingOwnershipRejected,
    ReplayRejected,
    ExistingFramesRecorded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierPhysicalFrameCheck {
    Direct,
    ExistingOrdinaryTrampolineCheck,
    NotCheckedByExistingProfile,
}

/// The complete old frame is retained privately, including heterogeneous
/// cleanup obligations and stack roots. No caller can supply or mutate it.
pub struct CanonicalCarrierEdgeFrame {
    carrier_edge: usize,
    original: CfgEdgeId,
    input: CfgOwnershipFrame,
    output: CfgOwnershipFrame,
    physical: CarrierPhysicalFrameCheck,
}

impl CanonicalCarrierEdgeFrame {
    pub fn carrier_edge(&self) -> usize {
        self.carrier_edge
    }
    pub fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub fn physical_check(&self) -> CarrierPhysicalFrameCheck {
        self.physical
    }
    pub fn input_owned_order(&self) -> Vec<OwnershipAtomId> {
        self.input.owned_acquisition_order()
    }
    pub fn output_owned_order(&self) -> Vec<OwnershipAtomId> {
        self.output.owned_acquisition_order()
    }
    pub fn input_cleanup(&self) -> Vec<CleanupAction> {
        self.input.cleanup_actions()
    }
    pub fn output_cleanup(&self) -> Vec<CleanupAction> {
        self.output.cleanup_actions()
    }
    pub fn input_stack_roots(&self) -> &HashSet<BorrowRoot> {
        &self.input.active_stack_roots
    }
    pub fn output_stack_roots(&self) -> &HashSet<BorrowRoot> {
        &self.output.active_stack_roots
    }
    /// Existing unconditional frames never certify conditional group custody.
    pub fn conditional_ownership_examined(&self) -> bool {
        false
    }
}

struct FrameReplay {
    rows: Vec<CanonicalCarrierEdgeFrame>,
    edge_rows: Vec<Option<usize>>,
    physical_report: FunctionOwnershipValidationReport,
}

pub struct CanonicalCarrierFramesAnalysis<'a> {
    source: SemanticCarrierEdgesAnalysis<'a>,
    status: CanonicalCarrierFrameStatus,
    failure: Option<String>,
    existing_report: Option<FunctionOwnershipValidationReport>,
    replay: Option<FrameReplay>,
}

impl<'a> CanonicalCarrierFramesAnalysis<'a> {
    pub fn source(&self) -> &SemanticCarrierEdgesAnalysis<'a> {
        &self.source
    }
    pub fn status(&self) -> CanonicalCarrierFrameStatus {
        self.status
    }
    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }
    pub fn frames(&self) -> &[CanonicalCarrierEdgeFrame] {
        self.replay
            .as_ref()
            .map_or(&[], |replay| replay.rows.as_slice())
    }
    /// None includes a structurally recorded edge whose source is unreachable.
    /// Consult status first; absence is never a vacuous frame proof.
    pub fn frame_for_edge(&self, carrier_edge: usize) -> Option<&CanonicalCarrierEdgeFrame> {
        let replay = self.replay.as_ref()?;
        replay
            .edge_rows
            .get(carrier_edge)
            .copied()
            .flatten()
            .map(|row| &replay.rows[row])
    }
    pub fn existing_report_row_counts(&self) -> Option<[usize; 4]> {
        self.existing_report.as_ref().map(|report| {
            [
                report.pre_execution_sites().len(),
                report.failure_sites().len(),
                report.normal_terminals().len(),
                report.exceptional_terminals().len(),
            ]
        })
    }
    pub fn trampoline_cleanup_rows(&self) -> usize {
        self.replay.as_ref().map_or(0, |replay| {
            replay.physical_report.pre_execution_sites().len()
        })
    }
    #[cfg(test)]
    pub(crate) fn existing_report(&self) -> Option<&FunctionOwnershipValidationReport> {
        self.existing_report.as_ref()
    }
}

fn same_edge(a: &SemanticOwnershipEdge, b: &super::SemanticCarrierEdge) -> bool {
    a.id == b.original
        && a.physical_target == b.physical_target
        && a.destination == b.destination
        && a.trampoline == b.trampoline
        && a.source_arguments == b.source_arguments
        && a.destination_arguments == b.destination_arguments
}

fn ordinary_physical_check(module: &LirModule) -> bool {
    module.private_p0_s1.is_none()
        && !module
            .selected_target
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
}

/// Replay only after the complete existing per-function validator succeeds.
/// Reuse its transfer, instruction, merge and strict physical-frame helpers.
/// This second walk records full frames; it does not define a new fixed point.
fn collect_frames(
    module: &LirModule,
    id: LirFunctionId,
    function: &LirFunction,
    source: &SemanticCarrierEdgesAnalysis<'_>,
    authority: PlanAuthority<'_>,
) -> Result<FrameReplay> {
    let entry = function
        .entry_block
        .ok_or_else(|| anyhow!("canonical carrier replay has no entry"))?;
    let canonical = semantic_ownership_edges(function)?;
    if canonical.len() != source.edges().len()
        || !canonical
            .iter()
            .zip(source.edges())
            .all(|(a, b)| same_edge(a, b))
    {
        return Err(anyhow!(
            "canonical carrier replay edge identity or full arguments differ"
        ));
    }
    let mut by_source = HashMap::new();
    for (index, edge) in canonical.iter().enumerate() {
        by_source
            .entry(edge.id.source)
            .or_insert_with(Vec::new)
            .push(index);
    }
    let mut entries = cranelift_entity::SecondaryMap::new();
    entries[entry] = Some(BlockOwnershipEntry {
        frame: entry_ownership_frame(function, entry)?,
        first_edge: None,
    });
    let mut pending = VecDeque::from([entry]);
    let mut processed = HashSet::new();
    let mut replay = FrameReplay {
        rows: Vec::new(),
        edge_rows: vec![None; canonical.len()],
        physical_report: FunctionOwnershipValidationReport::new(id),
    };
    while let Some(block_id) = pending.pop_front() {
        if !processed.insert(block_id) {
            continue;
        }
        let block = function
            .blocks
            .get(block_id)
            .ok_or_else(|| anyhow!("canonical carrier replay block is missing"))?;
        let mut frame = entries
            .get(block_id)
            .and_then(Option::as_ref)
            .ok_or_else(|| anyhow!("canonical carrier replay entry frame is missing"))?
            .frame
            .clone();
        for &instruction in &block.instructions {
            frame = apply_instruction_ownership_under(
                module,
                function,
                block_id,
                instruction,
                &frame,
                authority,
            )?;
        }
        for &index in by_source.get(&block_id).into_iter().flatten() {
            let edge = &canonical[index];
            let outgoing = transfer_semantic_ownership_edge(module, function, edge, &frame)?;
            let physical = if edge.trampoline.is_none() {
                CarrierPhysicalFrameCheck::Direct
            } else if ordinary_physical_check(module) {
                append_ordinary_trampoline_input_rows(
                    module,
                    function,
                    edge,
                    &frame,
                    &outgoing,
                    authority,
                    &mut replay.physical_report,
                )?;
                CarrierPhysicalFrameCheck::ExistingOrdinaryTrampolineCheck
            } else {
                CarrierPhysicalFrameCheck::NotCheckedByExistingProfile
            };
            if replay.edge_rows[index].replace(replay.rows.len()).is_some() {
                return Err(anyhow!(
                    "canonical carrier replay repeated an original edge"
                ));
            }
            replay.rows.push(CanonicalCarrierEdgeFrame {
                carrier_edge: index,
                original: edge.id,
                input: frame.clone(),
                output: outgoing.clone(),
                physical,
            });
            merge_canonical_entry(
                entry,
                edge.destination,
                edge.id,
                outgoing,
                &mut entries,
                &mut pending,
            )?;
        }
    }
    Ok(replay)
}

/// Optional observation, never called by normal validation or lowering.
/// B5/parent issues stay available on an existing-ownership rejection. Even
/// successful replay leaves every B5 path frame_state and conditional Own held.
pub fn analyze_canonical_carrier_frames(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<CanonicalCarrierFramesAnalysis<'_>> {
    let function = module
        .functions
        .get(id)
        .ok_or_else(|| anyhow!("P3B2B6CanonicalCarrierFrames: function is missing"))?;
    let source = analyze_semantic_carrier_edges(module, function)?;
    let mut analysis = CanonicalCarrierFramesAnalysis {
        source,
        status: CanonicalCarrierFrameStatus::NoCarrierObservation,
        failure: None,
        existing_report: None,
        replay: None,
    };
    if analysis.source.source().source().nodes().is_empty() {
        return Ok(analysis);
    }
    let authority = PlanAuthority::of(module);
    match OwnershipValidator::validate_function(module, id, function, authority) {
        Ok(report) => analysis.existing_report = Some(report),
        Err(error) => {
            analysis.status = CanonicalCarrierFrameStatus::ExistingOwnershipRejected;
            analysis.failure = Some(format!(
                "P3B2B6CanonicalCarrierFrames: existing ownership: {error:#}"
            ));
            return Ok(analysis);
        }
    }
    match collect_frames(module, id, function, &analysis.source, authority) {
        Ok(replay) => {
            analysis.replay = Some(replay);
            analysis.status = CanonicalCarrierFrameStatus::ExistingFramesRecorded;
        }
        Err(error) => {
            analysis.status = CanonicalCarrierFrameStatus::ReplayRejected;
            analysis.failure = Some(format!(
                "P3B2B6CanonicalCarrierFrames: frame replay: {error:#}"
            ));
        }
    }
    Ok(analysis)
}

#[cfg(test)]
mod tests {
    use super::super::{CleanupObligation, LirOwnershipContractError};
    use super::*;
    use crate::lir::ids::{BlockId, InstId, StackEnvironmentSlot, ValueId};

    fn edge() -> CfgEdgeId {
        CfgEdgeId {
            source: BlockId::from_u32(1),
            successor_ordinal: 2,
        }
    }
    fn atom(n: u32) -> OwnershipAtomId {
        OwnershipAtomId::from_u32(n)
    }
    fn frame() -> CfgOwnershipFrame {
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(InstId::from_u32(0), atom(9)).unwrap();
        frame
            .acquire_obligation(
                InstId::from_u32(0),
                CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(3)),
            )
            .unwrap();
        frame.acquire(InstId::from_u32(0), atom(2)).unwrap();
        frame
            .active_stack_roots
            .insert(BorrowRoot::StackEnvironment {
                owner: crate::pcg::ids::DefId::from_u32(8),
                slot: StackEnvironmentSlot::from_u32(3),
            });
        frame
    }
    fn row(input: CfgOwnershipFrame, output: CfgOwnershipFrame) -> CanonicalCarrierEdgeFrame {
        CanonicalCarrierEdgeFrame {
            carrier_edge: 4,
            original: edge(),
            input,
            output,
            physical: CarrierPhysicalFrameCheck::Direct,
        }
    }
    fn join_error(a: CfgOwnershipFrame, b: CfgOwnershipFrame) -> anyhow::Error {
        let block = BlockId::from_u32(3);
        let mut entries = cranelift_entity::SecondaryMap::new();
        entries[block] = Some(BlockOwnershipEntry {
            frame: a,
            first_edge: Some(edge()),
        });
        merge_canonical_entry(
            BlockId::from_u32(0),
            block,
            CfgEdgeId {
                source: BlockId::from_u32(2),
                successor_ordinal: 0,
            },
            b,
            &mut entries,
            &mut VecDeque::new(),
        )
        .unwrap_err()
    }

    #[test]
    fn p3b2b6_snapshot_keeps_all_residual_atoms_and_heterogeneous_order() {
        let a = frame();
        let r = row(a.clone(), a);
        assert_eq!(r.input_owned_order(), vec![atom(9), atom(2)]);
        assert_eq!(
            r.output_cleanup(),
            vec![
                CleanupAction::ReleaseAtom(atom(2)),
                CleanupAction::EndStackLifetime(StackEnvironmentSlot::from_u32(3)),
                CleanupAction::ReleaseAtom(atom(9))
            ]
        );
        assert_eq!(r.input_stack_roots(), r.output_stack_roots());
        assert_eq!(r.input_stack_roots().len(), 1);
        assert_eq!(r.carrier_edge(), 4);
        assert!(!r.conditional_ownership_examined());
    }

    #[test]
    fn p3b2b6_snapshot_rename_preserves_acquisition_position_and_stack_roots() {
        let a = frame();
        let mut b = a.clone();
        b.rename(edge(), atom(9), atom(5)).unwrap();
        let r = row(a, b);
        assert_eq!(r.input_owned_order(), vec![atom(9), atom(2)]);
        assert_eq!(r.output_owned_order(), vec![atom(5), atom(2)]);
        assert_eq!(r.input_stack_roots(), r.output_stack_roots());
    }

    #[test]
    fn p3b2b6_snapshot_is_independent_of_later_local_frame_mutation() {
        let mut a = frame();
        let r = row(a.clone(), a.clone());
        a.consume(InstId::from_u32(0), atom(9)).unwrap();
        a.active_stack_roots.clear();
        assert_eq!(r.input_owned_order(), vec![atom(9), atom(2)]);
        assert_eq!(r.output_stack_roots().len(), 1);
    }

    #[test]
    fn p3b2b6_join_does_not_sort_equal_atom_sets() {
        let a = frame();
        let mut b = a.clone();
        b.acquisition_order.swap(0, 2);
        let error = join_error(a, b);
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnershipAcquisitionOrderMismatch { .. })
        ));
    }

    #[test]
    fn p3b2b6_join_keeps_stack_roots_beside_identical_cleanup_actions() {
        let a = frame();
        let mut b = a.clone();
        b.active_stack_roots.clear();
        let error = join_error(a, b);
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnershipFrameMismatchAtBlock { .. })
        ));
    }

    #[test]
    fn p3b2b6_join_keeps_nonowned_resource_positions() {
        let a = frame();
        let mut b = a.clone();
        b.acquisition_order.swap(0, 1);
        let error = join_error(a, b);
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::CleanupFrameMismatchAtBlock { .. })
        ));
    }

    #[test]
    fn p3b2b6_full_edge_join_checks_both_arrays_and_every_identity_field() {
        let a = SemanticOwnershipEdge {
            id: edge(),
            physical_target: BlockId::from_u32(3),
            source_arguments: vec![ValueId::from_u32(1)],
            destination: BlockId::from_u32(4),
            destination_arguments: vec![ValueId::from_u32(2)],
            trampoline: Some(BlockId::from_u32(3)),
        };
        let make = || super::super::SemanticCarrierEdge {
            original: a.id,
            physical_target: a.physical_target,
            destination: a.destination,
            trampoline: a.trampoline,
            source_arguments: a.source_arguments.clone(),
            destination_arguments: a.destination_arguments.clone(),
            first_leg: 0,
            forward_leg: Some(1),
            paths: Vec::new(),
            gaps: Vec::new(),
        };
        assert!(same_edge(&a, &make()));
        for mutation in 0..7 {
            let mut b = make();
            match mutation {
                0 => b.original.source = BlockId::from_u32(99),
                1 => b.original.successor_ordinal = 99,
                2 => b.physical_target = BlockId::from_u32(99),
                3 => b.destination = BlockId::from_u32(99),
                4 => b.trampoline = None,
                5 => b.source_arguments.push(ValueId::from_u32(99)),
                _ => b.destination_arguments[0] = ValueId::from_u32(99),
            }
            assert!(!same_edge(&a, &b));
        }
    }
}

// PROPOSED: immutable internal access to the already retained complete frames.
// No new frame, mutation, acquisition or conditional custody authority.
impl CanonicalCarrierEdgeFrame {
    pub(super) fn source_frame(&self) -> &CfgOwnershipFrame {
        &self.input
    }
    pub(super) fn destination_frame(&self) -> &CfgOwnershipFrame {
        &self.output
    }
}
