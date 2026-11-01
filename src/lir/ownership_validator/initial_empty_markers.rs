//! PROPOSED: verified zero-width cuts for initial, unchanged-residual transport.
//! No loop marker, mixed/managed join, LIVE group or custody activation.
use super::mixed_origin_guard::carrier_context_equal;
use super::{
    CarrierPhysicalFrameCheck, CfgOwnershipFrame, CleanupObligation, SemanticCarrierEdgesAnalysis,
    SourceBirthKey, SourceBirthSite, SourceBirthSnapshot, SourceGroupBirth,
    SourceOwnerPartitionsAnalysis, SourcePartitionCandidateState, acquire_owned_results,
    analyze_source_owner_partitions, owned_local_value_atom, owned_value_atom,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{LirFunctionId, ValueId};
use crate::lir::inst::SumVariant;
use crate::lir::module::LirModule;
use crate::lir::provenance::{CfgEdgeId, CleanupAction};
use crate::lir::types::ParameterOwnership;
use anyhow::{Result, anyhow};

pub struct InitialEmptyBirthCut {
    birth: usize,
    prefix: Option<CfgOwnershipFrame>,
    problems: Vec<String>,
}
impl InitialEmptyBirthCut {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
    /// Informational derived position; no public constructor accepts a cut.
    pub fn position(&self) -> Option<usize> {
        self.prefix
            .as_ref()
            .map(|frame| frame.acquisition_order.len())
    }
    pub fn prefix_cleanup(&self) -> Option<Vec<CleanupAction>> {
        self.prefix.as_ref().map(|frame| frame.cleanup_actions())
    }
}

/// Private construction binds the full retained semantic declaration/path,
/// actual source and fresh tag versions, original edge, and independently
/// replayed publication prefix. A local ID/integer alone is never a witness.
pub struct InitialEmptyTransportMarker {
    birth: usize,
    key: SourceBirthKey,
    cut: usize,
    path: usize,
    edge: usize,
    original: CfgEdgeId,
    variant: SumVariant,
    source_tag: ValueId,
    intermediate_tag: Option<ValueId>,
    destination_tag: ValueId,
}
impl InitialEmptyTransportMarker {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn key(&self) -> SourceBirthKey {
        self.key
    }
    pub fn cut(&self) -> usize {
        self.cut
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn edge(&self) -> usize {
        self.edge
    }
    pub fn original(&self) -> CfgEdgeId {
        self.original
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn source_tag(&self) -> ValueId {
        self.source_tag
    }
    pub fn intermediate_tag(&self) -> Option<ValueId> {
        self.intermediate_tag
    }
    pub fn destination_tag(&self) -> ValueId {
        self.destination_tag
    }
    pub fn runtime_custody_examined(&self) -> bool {
        false
    }
}
pub struct InitialEmptyMarkerAttempt {
    birth: usize,
    variant: SumVariant,
    path: usize,
    marker: Option<usize>,
    problems: Vec<String>,
}
impl InitialEmptyMarkerAttempt {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn path(&self) -> usize {
        self.path
    }
    pub fn marker(&self) -> Option<usize> {
        self.marker
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}
pub struct InitialEmptyMarkersAnalysis<'a> {
    source: SourceOwnerPartitionsAnalysis<'a>,
    cuts: Vec<InitialEmptyBirthCut>,
    attempts: Vec<InitialEmptyMarkerAttempt>,
    markers: Vec<InitialEmptyTransportMarker>,
}
impl<'a> InitialEmptyMarkersAnalysis<'a> {
    pub fn source(&self) -> &SourceOwnerPartitionsAnalysis<'a> {
        &self.source
    }
    pub fn cuts(&self) -> &[InitialEmptyBirthCut] {
        &self.cuts
    }
    pub fn attempts(&self) -> &[InitialEmptyMarkerAttempt] {
        &self.attempts
    }
    pub fn markers(&self) -> &[InitialEmptyTransportMarker] {
        &self.markers
    }
    pub fn conditional_custody_examined(&self) -> bool {
        false
    }
    pub fn loop_transport_examined(&self) -> bool {
        false
    }
}
fn invalid(reason: &str) -> anyhow::Error {
    anyhow!("P3B2B10InitialEmptyMarker: {reason}")
}

/// Compare the COMPLETE unchanged residual, including every heterogeneous
/// obligation and stack root. The cut must be an actual publication prefix.
fn check_cut(
    prefix: &CfgOwnershipFrame,
    source: &CfgOwnershipFrame,
    destination: &CfgOwnershipFrame,
) -> Result<()> {
    prefix.validate_invariant()?;
    source.validate_invariant()?;
    destination.validate_invariant()?;
    if source != destination {
        return Err(invalid("complete residual frame changed"));
    }
    if prefix.active_stack_roots != source.active_stack_roots
        || !prefix.live_owned.is_subset(&source.live_owned)
        || !source
            .acquisition_order
            .starts_with(&prefix.acquisition_order)
    {
        return Err(invalid(
            "publication prefix is not this unchanged residual cut",
        ));
    }
    Ok(())
}

fn publication_prefix(
    module: &LirModule,
    function: &LirFunction,
    birth: &SourceGroupBirth<'_>,
    snapshot: &SourceBirthSnapshot,
) -> Result<CfgOwnershipFrame> {
    let descriptor = birth
        .descriptor()
        .ok_or_else(|| invalid("source descriptor unavailable"))?;
    let end = descriptor.logical_range.end;
    match birth
        .site()
        .ok_or_else(|| invalid("source site unavailable"))?
    {
        SourceBirthSite::Entry => {
            let entry = function
                .entry_block
                .ok_or_else(|| invalid("entry unavailable"))?;
            let params = &function.blocks[entry].params;
            if params.len() != function.abi_signature.params.len() || end > params.len() {
                return Err(invalid("entry publication prefix arity differs"));
            }
            let mut prefix = CfgOwnershipFrame::default();
            // Exactly the old entry binding rule on the actual parameter prefix.
            for (&value, parameter) in params[..end]
                .iter()
                .zip(&function.abi_signature.params[..end])
            {
                if parameter.ownership != ParameterOwnership::Consumed {
                    continue;
                }
                let atom = owned_value_atom(function, value)?
                    .ok_or_else(|| invalid("entry owner unavailable"))?;
                if !prefix.live_owned.insert(atom) {
                    return Err(invalid("entry owner duplicated"));
                }
                prefix
                    .acquisition_order
                    .push(CleanupObligation::OwnedAtom(atom));
            }
            check_cut(&prefix, snapshot.after_frame(), snapshot.after_frame())?;
            Ok(prefix)
        }
        SourceBirthSite::Call { instruction, .. } => call_prefix(
            module,
            function,
            instruction,
            end,
            snapshot.publication_input_frame(),
            snapshot.after_frame(),
        ),
    }
}

fn call_prefix(
    module: &LirModule,
    function: &LirFunction,
    instruction: crate::lir::ids::InstId,
    end: usize,
    publication_input: &CfgOwnershipFrame,
    after: &CfgOwnershipFrame,
) -> Result<CfgOwnershipFrame> {
    let results = &function.instructions[instruction].results;
    if end > results.len() {
        return Err(invalid("call publication prefix arity differs"));
    }
    let mut prefix = publication_input.clone();
    // Real old result issuer on the bound physical prefix AFTER consumed args.
    // The public analysis obtains end only from the checked birth descriptor.
    acquire_owned_results(module, function, instruction, &results[..end], &mut prefix)?;
    check_cut(&prefix, after, after)?;
    Ok(prefix)
}

fn empty_members(
    module: &LirModule,
    function: &LirFunction,
    site: SourceBirthSite,
    members: &[ValueId],
) -> Result<()> {
    for &value in members {
        let atom = match site {
            SourceBirthSite::Entry => owned_value_atom(function, value)?,
            SourceBirthSite::Call { .. } => owned_local_value_atom(module, function, value)?,
        };
        if atom.is_some() {
            return Err(invalid("empty metadata still has an ordinary source owner"));
        }
    }
    Ok(())
}

fn prepare_cut(
    module: &LirModule,
    function: &LirFunction,
    source: &SourceOwnerPartitionsAnalysis<'_>,
    index: usize,
) -> Result<CfgOwnershipFrame> {
    let births = source.source();
    let birth = &births.births()[index];
    let group = &source.groups()[index];
    // Do not use B9's marker-before-unknown summary as a completeness proof.
    for variant in [SumVariant::Left, SumVariant::Right] {
        let mut count = 0;
        for &candidate in group.candidates() {
            let row = &source.candidates()[candidate];
            if row.variant() != variant {
                continue;
            }
            if !row.declaration_bound()
                || row.state() != SourcePartitionCandidateState::EmptyMarkerRequired
                || !row.owners().is_empty()
            {
                return Err(invalid(
                    "every source variant must have complete empty evidence",
                ));
            }
            count += 1;
        }
        if count != 1 {
            return Err(invalid("source variant is missing or duplicated"));
        }
    }
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry unavailable"))?;
    let frames = births.source().source();
    let semantic = frames.source();
    if semantic
        .edges()
        .iter()
        .any(|edge| edge.destination == entry)
    {
        return Err(invalid(
            "entry has incoming edges; loop/version proof required",
        ));
    }
    match birth
        .site()
        .ok_or_else(|| invalid("source site unavailable"))?
    {
        SourceBirthSite::Entry => {
            if !function.blocks[entry].instructions.is_empty() {
                return Err(invalid("entry marker would cross instructions"));
            }
        }
        SourceBirthSite::Call { block, instruction } => {
            if block != entry
                || function.blocks[block].instructions.last().copied() != Some(instruction)
            {
                return Err(invalid(
                    "birth is not the final instruction of initial entry",
                ));
            }
        }
    }
    let snapshot = birth
        .snapshot()
        .and_then(|i| births.snapshots().get(i))
        .ok_or_else(|| invalid("source publication unavailable"))?;
    if snapshot.site() != birth.site().unwrap() {
        return Err(invalid("source snapshot site differs"));
    }
    empty_members(
        module,
        function,
        snapshot.site(),
        semantic.source().source().nodes()[birth.node()].members(),
    )?;
    publication_prefix(module, function, birth, snapshot)
}

/// Every semantic predecessor must transport this SAME complete source tuple
/// into the SAME destination tuple. No first predecessor/origin is selected.
fn check_incoming(
    semantic: &SemanticCarrierEdgesAnalysis<'_>,
    destination_node: usize,
    source_node: usize,
    entry: crate::lir::ids::BlockId,
) -> Result<()> {
    let mixed = semantic.source().source();
    let super::MixedSumLocation::Parameters { block, .. } =
        mixed.nodes()[destination_node].location()
    else {
        return Err(invalid("destination is not a parameter group"));
    };
    let mut incoming = 0;
    for (index, edge) in semantic.edges().iter().enumerate() {
        if edge.destination != block {
            continue;
        }
        incoming += 1;
        if edge.original.source != entry {
            return Err(invalid(
                "destination has a later incoming edge; loop/version proof required",
            ));
        }
        let mut matches = 0;
        for path in semantic.paths() {
            if path.edge == index && path.destination_node == destination_node {
                if path.source_node != source_node {
                    return Err(invalid("destination has a different real source origin"));
                }
                if edge.source_arguments.get(path.source_operands.clone())
                    != Some(mixed.nodes()[source_node].members())
                    || edge
                        .destination_arguments
                        .get(path.destination_operands.clone())
                        != path
                            .via_node
                            .map(|node| mixed.nodes()[node].members())
                            .or(Some(mixed.nodes()[source_node].members()))
                {
                    return Err(invalid("incoming source/forward tuple differs"));
                }
                matches += 1;
            }
        }
        if matches != 1 {
            return Err(invalid(
                "incoming complete carrier path is missing or duplicated",
            ));
        }
    }
    if incoming == 0 {
        return Err(invalid("destination has no original incoming edge"));
    }
    Ok(())
}

fn verify_path(
    function: &LirFunction,
    source: &SourceOwnerPartitionsAnalysis<'_>,
    cuts: &[InitialEmptyBirthCut],
    birth_index: usize,
    path_index: usize,
    variant: SumVariant,
) -> Result<InitialEmptyTransportMarker> {
    let births = source.source();
    let birth = &births.births()[birth_index];
    let frames = births.source().source();
    let semantic = frames.source();
    let mixed = semantic.source().source();
    let path = &semantic.paths()[path_index];
    let edge = &semantic.edges()[path.edge];
    let prefix = cuts[birth_index]
        .prefix
        .as_ref()
        .ok_or_else(|| invalid("source cut is blocked"))?;
    let key = birth
        .key()
        .ok_or_else(|| invalid("source birth key unavailable"))?;
    let descriptor = birth
        .descriptor()
        .ok_or_else(|| invalid("source descriptor unavailable"))?;
    let source_members = mixed.nodes()[birth.node()].members();
    let destination_members = mixed.nodes()[path.destination_node].members();
    if path.source_node != birth.node()
        || edge.original.source != function.entry_block.unwrap()
        || edge.source_arguments.get(path.source_operands.clone()) != Some(source_members)
    {
        return Err(invalid("original edge is not this exact birth tuple"));
    }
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
            .is_some_and(|context| carrier_context_equal(descriptor, context))
        {
            return Err(invalid("complete semantic group/path context differs"));
        }
    }
    if edge
        .destination_arguments
        .get(path.destination_operands.clone())
        != path
            .via_node
            .map(|node| mixed.nodes()[node].members())
            .or(Some(source_members))
    {
        return Err(invalid("complete forward tuple differs"));
    }
    check_incoming(
        semantic,
        path.destination_node,
        birth.node(),
        function.entry_block.unwrap(),
    )?;
    let row = frames
        .frame_for_edge(path.edge)
        .ok_or_else(|| invalid("canonical edge frame unavailable"))?;
    if row.original() != edge.original {
        return Err(invalid("canonical original edge differs"));
    }
    match edge.trampoline {
        None => {
            if row.physical_check() != CarrierPhysicalFrameCheck::Direct || path.via_node.is_some()
            {
                return Err(invalid("direct physical binding differs"));
            }
        }
        Some(block) => {
            if row.physical_check() != CarrierPhysicalFrameCheck::ExistingOrdinaryTrampolineCheck
                || path.via_node.is_none()
                || !function.blocks[block].instructions.is_empty()
            {
                return Err(invalid(
                    "trampoline needs an unchanged strict empty-instruction cut",
                ));
            }
        }
    }
    let snapshot = &births.snapshots()[birth.snapshot().unwrap()];
    if snapshot.after_frame() != row.source_frame() {
        return Err(invalid("source publication is not the complete edge input"));
    }
    check_cut(prefix, row.source_frame(), row.destination_frame())?;
    // All predecessors need this same real cut and stationary physical bridge;
    // one good ordinal never supplies a marker for a bad or later predecessor.
    for (index, incoming) in semantic.edges().iter().enumerate() {
        if incoming.destination != edge.destination {
            continue;
        }
        let frame = frames
            .frame_for_edge(index)
            .ok_or_else(|| invalid("incoming canonical frame unavailable"))?;
        if snapshot.after_frame() != frame.source_frame() {
            return Err(invalid("incoming source publication differs"));
        }
        check_cut(prefix, frame.source_frame(), frame.destination_frame())?;
        let physical_ok = match incoming.trampoline {
            None => frame.physical_check() == CarrierPhysicalFrameCheck::Direct,
            Some(block) => {
                frame.physical_check() == CarrierPhysicalFrameCheck::ExistingOrdinaryTrampolineCheck
                    && function.blocks[block].instructions.is_empty()
            }
        };
        if !physical_ok {
            return Err(invalid("incoming physical bridge would move the cut"));
        }
        if function.ownership_provenance.edge_plans.iter().any(|plan| {
            (plan.edge == incoming.original || incoming.trampoline == Some(plan.edge.source))
                && !plan.actions.is_empty()
        }) {
            return Err(invalid(
                "ownership edge actions need a separate marker movement proof",
            ));
        }
    }
    let source_tag = birth
        .tag()
        .ok_or_else(|| invalid("source tag unavailable"))?;
    if source_members.first().copied() != Some(source_tag) {
        return Err(invalid("source tag version differs"));
    }
    let destination_tag = *destination_members
        .first()
        .ok_or_else(|| invalid("destination tag unavailable"))?;
    let intermediate_tag = path.via_node.map(|node| mixed.nodes()[node].members()[0]);
    Ok(InitialEmptyTransportMarker {
        birth: birth_index,
        key,
        cut: birth_index,
        path: path_index,
        edge: path.edge,
        original: edge.original,
        variant,
        source_tag,
        intermediate_tag,
        destination_tag,
    })
}

fn same_marker_identity(
    a: (usize, SumVariant, CfgEdgeId),
    b: (usize, SumVariant, CfgEdgeId),
) -> bool {
    a == b
}

/// Issues only initial all-empty-group marker receipts through complete
/// unchanged residual edges. All other forms retain named dependent holds.
/// Existing validators, parent states and RC-owner frames are never changed.
pub fn analyze_initial_empty_markers<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<InitialEmptyMarkersAnalysis<'a>> {
    let source = analyze_source_owner_partitions(module, id)?;
    let function = &module.functions[id];
    let mut cuts = Vec::new();
    for birth in 0..source.source().births().len() {
        let mut row = InitialEmptyBirthCut {
            birth,
            prefix: None,
            problems: Vec::new(),
        };
        match prepare_cut(module, function, &source, birth) {
            Ok(prefix) => row.prefix = Some(prefix),
            Err(error) => row.problems.push(format!("{error:#}")),
        }
        cuts.push(row);
    }
    let semantic = source.source().source().source().source();
    let mut attempts = Vec::new();
    let mut pending = Vec::new();
    for (birth, group) in source.source().births().iter().enumerate() {
        for (path, carrier) in semantic.paths().iter().enumerate() {
            if carrier.source_node != group.node() {
                continue;
            }
            for variant in [SumVariant::Left, SumVariant::Right] {
                let mut row = InitialEmptyMarkerAttempt {
                    birth,
                    variant,
                    path,
                    marker: None,
                    problems: Vec::new(),
                };
                let marker = match verify_path(function, &source, &cuts, birth, path, variant) {
                    Ok(marker) => Some(marker),
                    Err(error) => {
                        row.problems.push(format!("{error:#}"));
                        None
                    }
                };
                attempts.push(row);
                pending.push(marker);
            }
        }
    }
    // Duplicated marker identities invalidate BOTH alternatives, never first wins.
    for a in 0..pending.len() {
        for b in 0..a {
            let first = (
                attempts[a].birth,
                attempts[a].variant,
                semantic.edges()[semantic.paths()[attempts[a].path].edge].original,
            );
            let second = (
                attempts[b].birth,
                attempts[b].variant,
                semantic.edges()[semantic.paths()[attempts[b].path].edge].original,
            );
            if same_marker_identity(first, second) {
                attempts[a]
                    .problems
                    .push("duplicate marker identity on this original edge".into());
                attempts[b]
                    .problems
                    .push("duplicate marker identity on this original edge".into());
            }
        }
    }
    let mut markers = Vec::new();
    for (attempt, marker) in attempts.iter_mut().zip(pending) {
        if !attempt.problems.is_empty() {
            continue;
        }
        if let Some(marker) = marker {
            attempt.marker = Some(markers.len());
            markers.push(marker);
        }
    }
    Ok(InitialEmptyMarkersAnalysis {
        source,
        cuts,
        attempts,
        markers,
    })
}

#[cfg(test)]
mod tests {
    // PROPOSED / NOT RUN: full heterogeneous-frame equations, not marker issuance.
    use super::*;
    use crate::lir::ids::{InstId, OwnershipAtomId, StackEnvironmentSlot};
    fn frame() -> CfgOwnershipFrame {
        let mut frame = CfgOwnershipFrame::default();
        let inst = InstId::from_u32(0);
        frame.acquire(inst, OwnershipAtomId::from_u32(1)).unwrap();
        frame
            .acquire_obligation(
                inst,
                CleanupObligation::StackEnvironmentLifetime(StackEnvironmentSlot::from_u32(2)),
            )
            .unwrap();
        frame.acquire(inst, OwnershipAtomId::from_u32(3)).unwrap();
        frame
    }
    #[test]
    fn p3b2b10_zero_width_cut_preserves_heterogeneous_prefix_and_full_residual() {
        let full = frame();
        let mut prefix = full.clone();
        prefix.acquisition_order.pop();
        prefix.live_owned.remove(&OwnershipAtomId::from_u32(3));
        check_cut(&prefix, &full, &full).unwrap();
        assert_eq!(prefix.acquisition_order.len(), 2);
        assert_eq!(full.acquisition_order.len(), 3);
    }
    #[test]
    fn p3b2b10_changed_residual_order_cannot_move_empty_marker() {
        let full = frame();
        let mut destination = full.clone();
        destination.acquisition_order.swap(0, 2);
        assert!(
            check_cut(&CfgOwnershipFrame::default(), &full, &destination)
                .unwrap_err()
                .to_string()
                .contains("complete residual frame changed")
        );
    }
    #[test]
    fn p3b2b10_nonprefix_owner_bag_is_not_a_cut() {
        let full = frame();
        let mut prefix = CfgOwnershipFrame::default();
        prefix
            .acquire(InstId::from_u32(0), OwnershipAtomId::from_u32(3))
            .unwrap();
        assert!(
            check_cut(&prefix, &full, &full)
                .unwrap_err()
                .to_string()
                .contains("publication prefix")
        );
    }
    #[test]
    fn p3b2b10_stack_root_change_blocks_cut_even_with_equal_owner_order() {
        let full = frame();
        let mut destination = full.clone();
        destination.active_stack_roots.insert(
            crate::lir::provenance::BorrowRoot::StackEnvironment {
                owner: crate::pcg::ids::DefId::from_u32(8),
                slot: StackEnvironmentSlot::from_u32(8),
            },
        );
        assert!(
            check_cut(&full, &full, &destination)
                .unwrap_err()
                .to_string()
                .contains("complete residual frame changed")
        );
    }
    #[test]
    fn p3b2b10_prefix_cannot_drop_stack_roots() {
        let mut full = frame();
        full.active_stack_roots
            .insert(crate::lir::provenance::BorrowRoot::StackEnvironment {
                owner: crate::pcg::ids::DefId::from_u32(8),
                slot: StackEnvironmentSlot::from_u32(8),
            });
        assert!(
            check_cut(&CfgOwnershipFrame::default(), &full, &full)
                .unwrap_err()
                .to_string()
                .contains("publication prefix")
        );
    }
    #[test]
    fn p3b2b10_parallel_ordinals_birth_and_variant_are_distinct_marker_identities() {
        let edge = CfgEdgeId {
            source: crate::lir::ids::BlockId::from_u32(0),
            successor_ordinal: 0,
        };
        let parallel = CfgEdgeId {
            source: edge.source,
            successor_ordinal: 1,
        };
        assert!(same_marker_identity(
            (0, SumVariant::Left, edge),
            (0, SumVariant::Left, edge)
        ));
        assert!(!same_marker_identity(
            (0, SumVariant::Left, edge),
            (0, SumVariant::Left, parallel)
        ));
        assert!(!same_marker_identity(
            (0, SumVariant::Left, edge),
            (1, SumVariant::Left, edge)
        ));
        assert!(!same_marker_identity(
            (0, SumVariant::Left, edge),
            (0, SumVariant::Right, edge)
        ));
    }
    fn ordinary_call() -> (LirModule, LirFunctionId, InstId) {
        // PROPOSED / NOT RUN: old validator on real nonsum per-slot ownership.
        // Prefix ordinal controls below are synthetic, not group issuers.
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::function::{OwnedOrigin, ValueOwnership};
        use crate::lir::inst::{Instruction, Terminator};
        use crate::lir::provenance::OwnershipAtomSource;
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, ResultOwnership,
        };
        use crate::pcg::arena::SourceAnchor;
        fn own(
            function: &mut LirFunction,
            value: ValueId,
            source: OwnershipAtomSource,
            origin: OwnedOrigin,
        ) {
            let rep = function.values[value].representation;
            let atom = function.ownership_provenance.create_owned_atom(rep, source);
            function.values[value].ownership = ValueOwnership::Owned { origin };
            // SOURCE: ssa_lowerer marks managed EnvironmentRef inputs/results RcHeap.
            if function.values[value].lir_type == LirType::EnvironmentRef {
                function.values[value].environment_origin =
                    Some(crate::lir::function::EnvironmentOrigin::RcHeap);
            }
            function.values[value].ownership_atom = Some(atom).into();
            function
                .ownership_provenance
                .record_bundle_with_field_atoms(
                    smallvec::smallvec![value],
                    rep,
                    Some(atom),
                    smallvec::smallvec![Some(atom).into()],
                );
        }
        let mut module = LirModule::new();
        let env = module.representations.builtins.managed_environment;
        let int = module.representations.builtins.machine_i64;
        let reps = [env, int, env];
        let types = [
            LirType::EnvironmentRef,
            LirType::I64,
            LirType::EnvironmentRef,
        ];
        let abi = AbiSignature {
            params: (0..3)
                .map(|i| AbiParameter {
                    ty: types[i],
                    representation: reps[i],
                    role: AbiParameterRole::User,
                    ownership: if i == 1 {
                        ParameterOwnership::Trivial
                    } else {
                        ParameterOwnership::Consumed
                    },
                })
                .collect(),
            returns: (0..3)
                .map(|i| AbiResult {
                    ty: types[i],
                    representation: reps[i],
                    ownership: if i == 1 {
                        ResultOwnership::Trivial
                    } else {
                        ResultOwnership::Produced
                    },
                })
                .collect(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut callee = LirFunction::new_runtime_shim(
            "empty_cut_ordinary_identity".into(),
            abi.clone(),
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut callee);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let args = (0..3)
            .map(|i| b.append_block_parameter(block, reps[i], types[i], SourceAnchor::default()))
            .collect::<Vec<_>>();
        for i in [0, 2] {
            own(
                b.function_mut(),
                args[i],
                OwnershipAtomSource::Parameter(i as u16),
                OwnedOrigin::Parameter(i as u16),
            );
        }
        b.terminate(
            block,
            Terminator::Return {
                values: args.iter().copied().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let target = module.functions.push(callee);
        let mut caller = LirFunction::new_runtime_shim(
            "empty_cut_ordinary_caller".into(),
            abi,
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut caller);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let args = (0..3)
            .map(|i| b.append_block_parameter(block, reps[i], types[i], SourceAnchor::default()))
            .collect::<Vec<_>>();
        for i in [0, 2] {
            own(
                b.function_mut(),
                args[i],
                OwnershipAtomSource::Parameter(i as u16),
                OwnedOrigin::Parameter(i as u16),
            );
        }
        let results = b
            .append_instruction(
                block,
                Instruction::CallStatic {
                    function: target,
                    args: args.into_iter().collect(),
                },
                &reps,
                &types,
                SourceAnchor::default(),
            )
            .to_vec();
        for i in [0, 2] {
            own(
                b.function_mut(),
                results[i],
                OwnershipAtomSource::CallResult,
                OwnedOrigin::CallResult,
            );
        }
        let instruction = *b.function().blocks[block].instructions.last().unwrap();
        b.terminate(
            block,
            Terminator::Return {
                values: results.into_iter().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let id = module.functions.push(caller);
        super::super::OwnershipValidator::validate(&module).unwrap();
        (module, id, instruction)
    }
    fn ordinary_transition(
        module: &LirModule,
        id: LirFunctionId,
        instruction: InstId,
    ) -> (CfgOwnershipFrame, CfgOwnershipFrame) {
        let function = &module.functions[id];
        let block = function.entry_block.unwrap();
        let mut publication_input = super::super::entry_ownership_frame(function, block).unwrap();
        let after = super::super::apply_instruction_ownership_under(
            module,
            function,
            block,
            instruction,
            &publication_input,
            super::super::PlanAuthority::of(module),
        )
        .unwrap();
        super::super::transfer_consumed_call_arguments(
            module,
            function,
            block,
            instruction,
            &function.instructions[instruction].operation,
            &mut publication_input,
        )
        .unwrap();
        (publication_input, after)
    }
    #[test]
    fn p3b2b10_real_ordinary_publication_prefix_locates_unrelated_owners_without_commuting() {
        let (module, id, instruction) = ordinary_call();
        let (input, after) = ordinary_transition(&module, id, instruction);
        assert!(input.live_owned.is_empty());
        assert_eq!(after.acquisition_order.len(), 2);
        let prefix = call_prefix(
            &module,
            &module.functions[id],
            instruction,
            2,
            &input,
            &after,
        )
        .unwrap();
        assert_eq!(prefix.acquisition_order.len(), 1);
        assert_eq!(prefix.acquisition_order, after.acquisition_order[..1]);
    }
    #[test]
    fn p3b2b10_actual_result_prefix_end_is_checked_and_full_prefix_preserved() {
        let (module, id, instruction) = ordinary_call();
        let (input, after) = ordinary_transition(&module, id, instruction);
        let full = call_prefix(
            &module,
            &module.functions[id],
            instruction,
            3,
            &input,
            &after,
        )
        .unwrap();
        assert!(full == after);
        assert!(
            call_prefix(
                &module,
                &module.functions[id],
                instruction,
                4,
                &input,
                &after
            )
            .unwrap_err()
            .to_string()
            .contains("prefix arity")
        );
    }
    #[test]
    fn p3b2b10_actual_ordinary_source_owner_blocks_empty_tuple_receipt() {
        let (module, id, instruction) = ordinary_call();
        let function = &module.functions[id];
        let site = SourceBirthSite::Call {
            block: function.entry_block.unwrap(),
            instruction,
        };
        let results = &function.instructions[instruction].results;
        empty_members(&module, function, site, &results[1..2]).unwrap();
        assert!(
            empty_members(&module, function, site, results)
                .unwrap_err()
                .to_string()
                .contains("ordinary source owner")
        );
    }
}

pub(super) fn marker_publication_prefix(
    module: &LirModule,
    function: &LirFunction,
    birth: &SourceGroupBirth<'_>,
    snapshot: &SourceBirthSnapshot,
) -> Result<CfgOwnershipFrame> {
    publication_prefix(module, function, birth, snapshot)
}
pub(super) fn marker_empty_members(
    module: &LirModule,
    function: &LirFunction,
    site: SourceBirthSite,
    members: &[ValueId],
) -> Result<()> {
    empty_members(module, function, site, members)
}
pub(super) fn marker_unchanged_cut(
    prefix: &CfgOwnershipFrame,
    source: &CfgOwnershipFrame,
    destination: &CfgOwnershipFrame,
) -> Result<()> {
    check_cut(prefix, source, destination)
}
