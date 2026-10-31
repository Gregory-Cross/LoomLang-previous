//! PROPOSED: source-local conditional ordinary owner reference partitions.
//! These symbolic alternatives never issue live group identity or custody.
use super::{
    RootVariantOwnerInputs, SourceAcquisitionState, SourceBirthAcquisitionsAnalysis,
    SourceBirthSite, SourceGroupBirth, SourceOwnerAcquisition, analyze_source_birth_acquisitions,
};
use crate::lir::ids::{LirFunctionId, OwnershipAtomId, OwnershipTokenId, ValueId};
use crate::lir::inst::SumVariant;
use crate::lir::module::LirModule;
use anyhow::{Result, anyhow};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourcePartitionCandidateState {
    Unexamined,
    MetadataRejected,
    OrdinaryOwnersRecorded,
    EmptyMarkerRequired,
}

/// A projection of a real ordinary publication record, not an issuer token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourcePartitionOwner {
    member: usize,
    value: ValueId,
    atom: OwnershipAtomId,
    token: OwnershipTokenId,
    position: usize,
}
impl SourcePartitionOwner {
    pub fn member(&self) -> usize {
        self.member
    }
    pub fn value(&self) -> ValueId {
        self.value
    }
    pub fn atom(&self) -> OwnershipAtomId {
        self.atom
    }
    pub fn token(&self) -> OwnershipTokenId {
        self.token
    }
    pub fn position(&self) -> usize {
        self.position
    }
}

/// Indices and local IDs are scoped to this immutable report and its complete
/// B8 declarations/descriptors. Never a portable key, ABI profile or runtime ID.
pub struct SourcePartitionCandidate {
    acquisition: usize,
    birth: usize,
    variant: SumVariant,
    site: Option<SourceBirthSite>,
    snapshot: Option<usize>,
    declaration_bound: bool,
    state: SourcePartitionCandidateState,
    owners: Vec<SourcePartitionOwner>,
    problems: Vec<String>,
}
impl SourcePartitionCandidate {
    pub fn acquisition(&self) -> usize {
        self.acquisition
    }
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn snapshot(&self) -> Option<usize> {
        self.snapshot
    }
    pub fn declaration_bound(&self) -> bool {
        self.declaration_bound
    }
    pub fn state(&self) -> SourcePartitionCandidateState {
        self.state
    }
    pub fn owners(&self) -> &[SourcePartitionOwner] {
        &self.owners
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
}

/// Symbolic tag predicates, never a claim about which tag is currently active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceSelectionRelation {
    Unexamined,
    SameSelection,
    MutuallyExclusiveVariants,
    DistinctGroupsSamePublication,
    DifferentPublications,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceOwnerRelation {
    Unexamined,
    EmptyMarkerRequired,
    EquivalentEvidence,
    ConflictingEvidence,
    AlternativeOwners,
    DisjointReferences,
    SharedReferences,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceSharedReference {
    first_owner: usize,
    second_owner: usize,
    same_atom: bool,
    same_token: bool,
}
impl SourceSharedReference {
    pub fn first_owner(&self) -> usize {
        self.first_owner
    }
    pub fn second_owner(&self) -> usize {
        self.second_owner
    }
    pub fn same_atom(&self) -> bool {
        self.same_atom
    }
    pub fn same_token(&self) -> bool {
        self.same_token
    }
}
pub struct SourcePartitionComparison {
    first: usize,
    second: usize,
    selection: SourceSelectionRelation,
    owners: SourceOwnerRelation,
    shared: Vec<SourceSharedReference>,
}
impl SourcePartitionComparison {
    pub fn first(&self) -> usize {
        self.first
    }
    pub fn second(&self) -> usize {
        self.second
    }
    pub fn selection(&self) -> SourceSelectionRelation {
        self.selection
    }
    pub fn owners(&self) -> SourceOwnerRelation {
        self.owners
    }
    pub fn shared(&self) -> &[SourceSharedReference] {
        &self.shared
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceGroupPartitionState {
    Unexamined,
    ConflictingEvidence,
    EmptyMarkerRequired,
    OrdinaryAlternativesRecorded,
}
pub struct SourceGroupPartition {
    birth: usize,
    candidates: Vec<usize>,
    state: SourceGroupPartitionState,
}
impl SourceGroupPartition {
    pub fn birth(&self) -> usize {
        self.birth
    }
    pub fn candidates(&self) -> &[usize] {
        &self.candidates
    }
    pub fn state(&self) -> SourceGroupPartitionState {
        self.state
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourcePublicationPartitionState {
    Unexamined,
    ConflictingEvidence,
    EmptyMarkerRequired,
    OrdinaryDisjointAlternativesRecorded,
}
pub struct SourcePublicationPartition {
    snapshot: usize,
    groups: Vec<usize>,
    comparisons: Vec<usize>,
    state: SourcePublicationPartitionState,
}
impl SourcePublicationPartition {
    pub fn snapshot(&self) -> usize {
        self.snapshot
    }
    pub fn groups(&self) -> &[usize] {
        &self.groups
    }
    pub fn comparisons(&self) -> &[usize] {
        &self.comparisons
    }
    pub fn state(&self) -> SourcePublicationPartitionState {
        self.state
    }
}
pub struct SourceOwnerPartitionsAnalysis<'a> {
    source: SourceBirthAcquisitionsAnalysis<'a>,
    candidates: Vec<SourcePartitionCandidate>,
    comparisons: Vec<SourcePartitionComparison>,
    groups: Vec<SourceGroupPartition>,
    publications: Vec<SourcePublicationPartition>,
}
impl<'a> SourceOwnerPartitionsAnalysis<'a> {
    pub fn source(&self) -> &SourceBirthAcquisitionsAnalysis<'a> {
        &self.source
    }
    pub fn candidates(&self) -> &[SourcePartitionCandidate] {
        &self.candidates
    }
    pub fn comparisons(&self) -> &[SourcePartitionComparison] {
        &self.comparisons
    }
    pub fn groups(&self) -> &[SourceGroupPartition] {
        &self.groups
    }
    pub fn publications(&self) -> &[SourcePublicationPartition] {
        &self.publications
    }
    pub fn conditional_custody_examined(&self) -> bool {
        false
    }
    pub fn runtime_instances_examined(&self) -> bool {
        false
    }
}

fn candidate(
    acquisition: usize,
    birth_index: usize,
    birth: &SourceGroupBirth<'_>,
    row: &SourceOwnerAcquisition,
    root: &RootVariantOwnerInputs,
) -> SourcePartitionCandidate {
    let bound = birth.key().is_some()
        && birth.descriptor().is_some()
        && birth.tag().is_some()
        && birth.site().is_some()
        && birth.snapshot().is_some()
        && birth.problems().is_empty()
        && birth.identity_conflicts().is_empty();
    let mut out = SourcePartitionCandidate {
        acquisition,
        birth: birth_index,
        variant: root.variant,
        site: birth.site(),
        snapshot: birth.snapshot(),
        declaration_bound: bound,
        state: SourcePartitionCandidateState::Unexamined,
        owners: Vec::new(),
        problems: Vec::new(),
    };
    if row.birth != birth_index || root.node != birth.node() || root.origin != birth.origin_index()
    {
        out.problems
            .push("source candidate is not bound to this complete declaration".into());
        out.declaration_bound = false;
        return out;
    }
    if !bound {
        out.problems
            .push("complete source declaration/publication is unavailable or conflicted".into());
        return out;
    }
    if row.state == SourceAcquisitionState::KnownEmptyMarkerRequired {
        if root.known_empty && root.managed_members.is_empty() && row.atoms.is_empty() {
            out.state = SourcePartitionCandidateState::EmptyMarkerRequired;
        } else {
            out.state = SourcePartitionCandidateState::MetadataRejected;
            out.problems.push("empty metadata is inconsistent".into());
        }
        return out;
    }
    if row.state != SourceAcquisitionState::RealAcquisitionRecorded {
        if row.state == SourceAcquisitionState::MetadataRejected {
            out.state = SourcePartitionCandidateState::MetadataRejected;
        }
        return out;
    }
    record_ordinary(&mut out, row, root);
    out
}

fn record_ordinary(
    out: &mut SourcePartitionCandidate,
    row: &SourceOwnerAcquisition,
    root: &RootVariantOwnerInputs,
) {
    if root.known_empty
        || !row.problems.is_empty()
        || root.managed_members.is_empty()
        || row
            .atoms
            .iter()
            .map(|a| a.member)
            .ne(root.managed_members.iter().copied())
    {
        out.problems
            .push("complete ordinary source member evidence differs".into());
    }
    for atom in &row.atoms {
        let (Some(id), Some(token)) = (atom.atom, atom.token) else {
            out.problems
                .push("ordinary source lacks an atom/token".into());
            continue;
        };
        if atom.actual_source_atom != Some(id)
            || atom.live_before != Some(false)
            || atom.live_after != Some(true)
            || atom.acquisition_positions.len() != 1
        {
            out.problems
                .push("ordinary source publication observation is incomplete".into());
            continue;
        }
        let position = atom.acquisition_positions[0];
        for prior in &out.owners {
            if prior.atom == id || prior.token == token || prior.position == position {
                out.problems
                    .push("ordinary source repeats an atom/token/position".into());
            }
        }
        out.owners.push(SourcePartitionOwner {
            member: atom.member,
            value: atom.value,
            atom: id,
            token,
            position,
        });
    }
    out.state = if out.problems.is_empty() {
        SourcePartitionCandidateState::OrdinaryOwnersRecorded
    } else {
        SourcePartitionCandidateState::MetadataRejected
    };
}

fn comparison(
    first: usize,
    second: usize,
    a: &SourcePartitionCandidate,
    b: &SourcePartitionCandidate,
) -> SourcePartitionComparison {
    let mut out = SourcePartitionComparison {
        first,
        second,
        selection: SourceSelectionRelation::Unexamined,
        owners: SourceOwnerRelation::Unexamined,
        shared: Vec::new(),
    };
    if !a.declaration_bound || !b.declaration_bound {
        return out;
    }
    let same_publication =
        a.snapshot.is_some() && a.snapshot == b.snapshot && a.site.is_some() && a.site == b.site;
    if a.birth == b.birth {
        if !same_publication {
            return out;
        }
        out.selection = if a.variant == b.variant {
            SourceSelectionRelation::SameSelection
        } else {
            SourceSelectionRelation::MutuallyExclusiveVariants
        };
    } else {
        out.selection = if same_publication {
            SourceSelectionRelation::DistinctGroupsSamePublication
        } else {
            SourceSelectionRelation::DifferentPublications
        };
    }
    if a.state == SourcePartitionCandidateState::EmptyMarkerRequired
        || b.state == SourcePartitionCandidateState::EmptyMarkerRequired
    {
        out.owners = SourceOwnerRelation::EmptyMarkerRequired;
        return out;
    }
    if a.state != SourcePartitionCandidateState::OrdinaryOwnersRecorded
        || b.state != SourcePartitionCandidateState::OrdinaryOwnersRecorded
        || out.selection == SourceSelectionRelation::DifferentPublications
    {
        return out;
    }
    for (first_owner, x) in a.owners.iter().enumerate() {
        for (second_owner, y) in b.owners.iter().enumerate() {
            let same_atom = x.atom == y.atom;
            let same_token = x.token == y.token;
            if same_atom || same_token {
                out.shared.push(SourceSharedReference {
                    first_owner,
                    second_owner,
                    same_atom,
                    same_token,
                });
            }
        }
    }
    out.owners = match out.selection {
        SourceSelectionRelation::SameSelection => {
            if a.owners == b.owners {
                SourceOwnerRelation::EquivalentEvidence
            } else {
                SourceOwnerRelation::ConflictingEvidence
            }
        }
        SourceSelectionRelation::MutuallyExclusiveVariants => {
            SourceOwnerRelation::AlternativeOwners
        }
        SourceSelectionRelation::DistinctGroupsSamePublication => {
            if out.shared.is_empty() {
                SourceOwnerRelation::DisjointReferences
            } else {
                SourceOwnerRelation::SharedReferences
            }
        }
        _ => SourceOwnerRelation::Unexamined,
    };
    out
}

fn group_state(
    group: &SourceGroupPartition,
    candidates: &[SourcePartitionCandidate],
    comparisons: &[SourcePartitionComparison],
) -> SourceGroupPartitionState {
    if group.candidates.is_empty()
        || group
            .candidates
            .iter()
            .any(|&c| !candidates[c].declaration_bound)
    {
        return SourceGroupPartitionState::Unexamined;
    }
    if group
        .candidates
        .iter()
        .any(|&c| candidates[c].state == SourcePartitionCandidateState::MetadataRejected)
    {
        return SourceGroupPartitionState::ConflictingEvidence;
    }
    for variant in [SumVariant::Left, SumVariant::Right] {
        if !group
            .candidates
            .iter()
            .any(|&c| candidates[c].variant == variant)
        {
            return SourceGroupPartitionState::Unexamined;
        }
    }
    if group
        .candidates
        .iter()
        .any(|&c| candidates[c].state == SourcePartitionCandidateState::EmptyMarkerRequired)
    {
        return SourceGroupPartitionState::EmptyMarkerRequired;
    }
    if group
        .candidates
        .iter()
        .any(|&c| candidates[c].state != SourcePartitionCandidateState::OrdinaryOwnersRecorded)
    {
        return SourceGroupPartitionState::Unexamined;
    }
    for row in comparisons {
        if candidates[row.first].birth == group.birth
            && candidates[row.second].birth == group.birth
            && !matches!(
                row.owners,
                SourceOwnerRelation::EquivalentEvidence | SourceOwnerRelation::AlternativeOwners
            )
        {
            return SourceGroupPartitionState::ConflictingEvidence;
        }
    }
    SourceGroupPartitionState::OrdinaryAlternativesRecorded
}

fn publication_state(
    publication: &SourcePublicationPartition,
    groups: &[SourceGroupPartition],
    candidates: &[SourcePartitionCandidate],
    comparisons: &[SourcePartitionComparison],
) -> SourcePublicationPartitionState {
    if publication.groups.is_empty() {
        return SourcePublicationPartitionState::Unexamined;
    }
    if publication
        .groups
        .iter()
        .any(|&g| groups[g].state == SourceGroupPartitionState::ConflictingEvidence)
    {
        return SourcePublicationPartitionState::ConflictingEvidence;
    }
    if publication
        .groups
        .iter()
        .any(|&g| groups[g].state == SourceGroupPartitionState::Unexamined)
    {
        return SourcePublicationPartitionState::Unexamined;
    }
    if publication
        .groups
        .iter()
        .any(|&g| groups[g].state == SourceGroupPartitionState::EmptyMarkerRequired)
    {
        return SourcePublicationPartitionState::EmptyMarkerRequired;
    }
    for &index in &publication.comparisons {
        let row = &comparisons[index];
        if candidates[row.first].birth != candidates[row.second].birth
            && row.owners != SourceOwnerRelation::DisjointReferences
        {
            return SourcePublicationPartitionState::ConflictingEvidence;
        }
    }
    SourcePublicationPartitionState::OrdinaryDisjointAlternativesRecorded
}

/// Records source-local conditional reference equations only. Both variants
/// and every bundle candidate participate; no first candidate grants authority.
/// Empty markers, runtime/loop instances and source-to-edge custody stay held.
pub fn analyze_source_owner_partitions<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
) -> Result<SourceOwnerPartitionsAnalysis<'a>> {
    let source = analyze_source_birth_acquisitions(module, id)?;
    let roots = source
        .source()
        .source()
        .source()
        .source()
        .source()
        .root_owner_inputs();
    let mut candidates = Vec::new();
    let mut groups = Vec::new();
    let mut assigned = vec![false; source.acquisitions().len()];
    for (birth_index, birth) in source.births().iter().enumerate() {
        let mut group = SourceGroupPartition {
            birth: birth_index,
            candidates: Vec::new(),
            state: SourceGroupPartitionState::Unexamined,
        };
        for &index in birth.acquisitions() {
            let row = source
                .acquisitions()
                .get(index)
                .ok_or_else(|| anyhow!("P3B2B9: acquisition index is absent"))?;
            if assigned[index] {
                return Err(anyhow!("P3B2B9: acquisition is attached more than once"));
            }
            assigned[index] = true;
            let root = roots
                .get(row.owner_input)
                .ok_or_else(|| anyhow!("P3B2B9: original owner input is absent"))?;
            group.candidates.push(candidates.len());
            candidates.push(candidate(index, birth_index, birth, row, root));
        }
        groups.push(group);
    }
    if assigned.iter().any(|item| !item) {
        return Err(anyhow!("P3B2B9: unattached acquisition remains"));
    }
    let mut comparisons = Vec::new();
    for first in 0..candidates.len() {
        for second in first + 1..candidates.len() {
            comparisons.push(comparison(
                first,
                second,
                &candidates[first],
                &candidates[second],
            ));
        }
    }
    for group in &mut groups {
        group.state = group_state(group, &candidates, &comparisons);
    }
    let mut publications = Vec::new();
    for snapshot in 0..source.snapshots().len() {
        let members = source
            .births()
            .iter()
            .enumerate()
            .filter_map(|(i, birth)| (birth.snapshot() == Some(snapshot)).then_some(i))
            .collect();
        let rows = comparisons
            .iter()
            .enumerate()
            .filter_map(|(i, row)| {
                (candidates[row.first].snapshot == Some(snapshot)
                    && candidates[row.second].snapshot == Some(snapshot))
                .then_some(i)
            })
            .collect();
        let mut publication = SourcePublicationPartition {
            snapshot,
            groups: members,
            comparisons: rows,
            state: SourcePublicationPartitionState::Unexamined,
        };
        publication.state = publication_state(&publication, &groups, &candidates, &comparisons);
        publications.push(publication);
    }
    Ok(SourceOwnerPartitionsAnalysis {
        source,
        candidates,
        comparisons,
        groups,
        publications,
    })
}

#[cfg(test)]
mod tests {
    // PROPOSED / NOT RUN: synthetic projected-reference equations only;
    // no module, ordinary validator, source issuer or runtime qualification.
    use super::*;
    use crate::lir::ids::{BlockId, InstId};
    fn owner(n: u32) -> SourcePartitionOwner {
        SourcePartitionOwner {
            member: n as usize + 1,
            value: ValueId::from_u32(n),
            atom: OwnershipAtomId::from_u32(n),
            token: OwnershipTokenId::from_u32(n),
            position: n as usize,
        }
    }
    fn row(
        birth: usize,
        variant: SumVariant,
        owners: Vec<SourcePartitionOwner>,
    ) -> SourcePartitionCandidate {
        SourcePartitionCandidate {
            acquisition: 0,
            birth,
            variant,
            site: Some(SourceBirthSite::Entry),
            snapshot: Some(0),
            declaration_bound: true,
            state: SourcePartitionCandidateState::OrdinaryOwnersRecorded,
            owners,
            problems: Vec::new(),
        }
    }
    fn pairs(rows: &[SourcePartitionCandidate]) -> Vec<SourcePartitionComparison> {
        let mut out = Vec::new();
        for a in 0..rows.len() {
            for b in a + 1..rows.len() {
                out.push(comparison(a, b, &rows[a], &rows[b]));
            }
        }
        out
    }
    fn ordinary() -> (SourceOwnerAcquisition, RootVariantOwnerInputs) {
        let o = owner(1);
        (
            SourceOwnerAcquisition {
                birth: 0,
                owner_input: 0,
                bundle: Some(0),
                state: SourceAcquisitionState::RealAcquisitionRecorded,
                atoms: vec![super::super::SourceAtomAcquisition {
                    member: o.member,
                    value: o.value,
                    atom: Some(o.atom),
                    token: Some(o.token),
                    actual_source_atom: Some(o.atom),
                    live_at_instruction_input: Some(true),
                    live_before: Some(false),
                    live_after: Some(true),
                    acquisition_positions: vec![o.position],
                }],
                problems: Vec::new(),
            },
            RootVariantOwnerInputs {
                node: 0,
                origin: 0,
                variant: SumVariant::Left,
                managed_members: vec![o.member],
                known_empty: false,
                bundles: Vec::new(),
            },
        )
    }
    #[test]
    fn p3b2b9_projection_preserves_actual_ordinary_order_and_post_consumption_seam() {
        let (source, root) = ordinary();
        let mut out = row(0, SumVariant::Left, Vec::new());
        record_ordinary(&mut out, &source, &root);
        assert_eq!(
            out.state,
            SourcePartitionCandidateState::OrdinaryOwnersRecorded
        );
        assert_eq!(out.owners, vec![owner(1)]);
    }
    #[test]
    fn p3b2b9_projection_never_fills_missing_metadata_from_actual_atom() {
        let (mut source, root) = ordinary();
        source.atoms[0].atom = None;
        let mut out = row(0, SumVariant::Left, Vec::new());
        record_ordinary(&mut out, &source, &root);
        assert_eq!(out.state, SourcePartitionCandidateState::MetadataRejected);
        assert!(out.owners.is_empty());
    }
    #[test]
    fn p3b2b9_projection_rejects_preexisting_and_ambiguous_position_evidence() {
        let (mut source, root) = ordinary();
        source.atoms[0].live_before = Some(true);
        let mut out = row(0, SumVariant::Left, Vec::new());
        record_ordinary(&mut out, &source, &root);
        assert_eq!(out.state, SourcePartitionCandidateState::MetadataRejected);
        source.atoms[0].live_before = Some(false);
        source.atoms[0].acquisition_positions.push(7);
        let mut out = row(0, SumVariant::Left, Vec::new());
        record_ordinary(&mut out, &source, &root);
        assert_eq!(out.state, SourcePartitionCandidateState::MetadataRejected);
    }
    #[test]
    fn p3b2b9_projection_records_all_repeated_reference_problems() {
        let (mut source, mut root) = ordinary();
        root.managed_members.push(3);
        source.atoms.push(super::super::SourceAtomAcquisition {
            member: 3,
            value: ValueId::from_u32(3),
            atom: source.atoms[0].atom,
            token: source.atoms[0].token,
            actual_source_atom: source.atoms[0].actual_source_atom,
            live_at_instruction_input: Some(false),
            live_before: Some(false),
            live_after: Some(true),
            acquisition_positions: vec![1],
        });
        let mut out = row(0, SumVariant::Left, Vec::new());
        record_ordinary(&mut out, &source, &root);
        assert_eq!(out.state, SourcePartitionCandidateState::MetadataRejected);
        assert_eq!(out.owners.len(), 2);
        assert!(!out.problems.is_empty());
    }
    #[test]
    fn p3b2b9_same_group_opposite_variants_are_symbolic_alternatives_even_with_shared_refs() {
        let a = row(0, SumVariant::Left, vec![owner(1)]);
        let b = row(0, SumVariant::Right, vec![owner(1)]);
        let c = comparison(0, 1, &a, &b);
        assert_eq!(
            c.selection,
            SourceSelectionRelation::MutuallyExclusiveVariants
        );
        assert_eq!(c.owners, SourceOwnerRelation::AlternativeOwners);
        assert_eq!(c.shared.len(), 1);
    }
    #[test]
    fn p3b2b9_duplicate_same_selection_requires_exact_ordered_evidence() {
        let a = row(0, SumVariant::Left, vec![owner(1), owner(2)]);
        let mut b = row(0, SumVariant::Left, a.owners.clone());
        assert_eq!(
            comparison(0, 1, &a, &b).owners,
            SourceOwnerRelation::EquivalentEvidence
        );
        b.owners.reverse();
        assert_eq!(
            comparison(0, 1, &a, &b).owners,
            SourceOwnerRelation::ConflictingEvidence
        );
    }
    #[test]
    fn p3b2b9_distinct_groups_do_not_gain_exclusion_from_different_variants() {
        let a = row(0, SumVariant::Left, vec![owner(1)]);
        let b = row(1, SumVariant::Right, vec![owner(1)]);
        let c = comparison(0, 1, &a, &b);
        assert_eq!(
            c.selection,
            SourceSelectionRelation::DistinctGroupsSamePublication
        );
        assert_eq!(c.owners, SourceOwnerRelation::SharedReferences);
    }
    #[test]
    fn p3b2b9_atom_and_token_overlap_are_retained_separately() {
        let a = row(0, SumVariant::Left, vec![owner(1)]);
        let mut b = row(1, SumVariant::Left, vec![owner(2)]);
        b.owners[0].token = a.owners[0].token;
        let c = comparison(0, 1, &a, &b);
        assert!(!c.shared[0].same_atom);
        assert!(c.shared[0].same_token);
        b.owners[0] = owner(2);
        b.owners[0].atom = a.owners[0].atom;
        let c = comparison(0, 1, &a, &b);
        assert!(c.shared[0].same_atom);
        assert!(!c.shared[0].same_token);
    }
    #[test]
    fn p3b2b9_distinct_source_publications_are_never_simultaneity_proofs() {
        let a = row(0, SumVariant::Left, vec![owner(1)]);
        let mut b = row(1, SumVariant::Left, vec![owner(1)]);
        b.snapshot = Some(1);
        b.site = Some(SourceBirthSite::Call {
            block: BlockId::from_u32(0),
            instruction: InstId::from_u32(0),
        });
        let c = comparison(0, 1, &a, &b);
        assert_eq!(c.selection, SourceSelectionRelation::DifferentPublications);
        assert_eq!(c.owners, SourceOwnerRelation::Unexamined);
        assert!(c.shared.is_empty());
    }
    #[test]
    fn p3b2b9_unbound_source_cannot_grant_symbolic_or_owner_relation() {
        let mut a = row(0, SumVariant::Left, vec![owner(1)]);
        let b = row(0, SumVariant::Right, vec![owner(1)]);
        a.declaration_bound = false;
        let c = comparison(0, 1, &a, &b);
        assert_eq!(c.selection, SourceSelectionRelation::Unexamined);
        assert_eq!(c.owners, SourceOwnerRelation::Unexamined);
    }
    #[test]
    fn p3b2b9_empty_selection_needs_marker_even_at_same_publication() {
        let mut a = row(0, SumVariant::Left, Vec::new());
        a.state = SourcePartitionCandidateState::EmptyMarkerRequired;
        let b = row(0, SumVariant::Right, vec![owner(1)]);
        assert_eq!(
            comparison(0, 1, &a, &b).owners,
            SourceOwnerRelation::EmptyMarkerRequired
        );
    }
    #[test]
    fn p3b2b9_one_variant_cannot_complete_group_partition() {
        let rows = vec![row(0, SumVariant::Left, vec![owner(1)])];
        let group = SourceGroupPartition {
            birth: 0,
            candidates: vec![0],
            state: SourceGroupPartitionState::Unexamined,
        };
        assert_eq!(
            group_state(&group, &rows, &pairs(&rows)),
            SourceGroupPartitionState::Unexamined
        );
    }
    #[test]
    fn p3b2b9_every_duplicate_candidate_participates_without_first_wins() {
        let rows = vec![
            row(0, SumVariant::Left, vec![owner(1)]),
            row(0, SumVariant::Right, vec![owner(2)]),
            row(0, SumVariant::Left, vec![owner(3)]),
        ];
        let group = SourceGroupPartition {
            birth: 0,
            candidates: vec![0, 1, 2],
            state: SourceGroupPartitionState::Unexamined,
        };
        assert_eq!(
            group_state(&group, &rows, &pairs(&rows)),
            SourceGroupPartitionState::ConflictingEvidence
        );
    }
    #[test]
    fn p3b2b9_publication_checks_all_independent_group_variant_pairs() {
        let mut rows = vec![
            row(0, SumVariant::Left, vec![owner(1)]),
            row(0, SumVariant::Right, vec![owner(2)]),
            row(1, SumVariant::Left, vec![owner(3)]),
            row(1, SumVariant::Right, vec![owner(4)]),
        ];
        let groups = vec![
            SourceGroupPartition {
                birth: 0,
                candidates: vec![0, 1],
                state: SourceGroupPartitionState::OrdinaryAlternativesRecorded,
            },
            SourceGroupPartition {
                birth: 1,
                candidates: vec![2, 3],
                state: SourceGroupPartitionState::OrdinaryAlternativesRecorded,
            },
        ];
        let p = SourcePublicationPartition {
            snapshot: 0,
            groups: vec![0, 1],
            comparisons: vec![0, 1, 2, 3, 4, 5],
            state: SourcePublicationPartitionState::Unexamined,
        };
        assert_eq!(
            publication_state(&p, &groups, &rows, &pairs(&rows)),
            SourcePublicationPartitionState::OrdinaryDisjointAlternativesRecorded
        );
        rows[3].owners[0] = owner(1);
        assert_eq!(
            publication_state(&p, &groups, &rows, &pairs(&rows)),
            SourcePublicationPartitionState::ConflictingEvidence
        );
    }
    #[test]
    fn p3b2b9_no_group_is_not_a_vacuous_publication_certificate() {
        let p = SourcePublicationPartition {
            snapshot: 0,
            groups: Vec::new(),
            comparisons: Vec::new(),
            state: SourcePublicationPartitionState::Unexamined,
        };
        assert_eq!(
            publication_state(&p, &[], &[], &[]),
            SourcePublicationPartitionState::Unexamined
        );
    }
}
