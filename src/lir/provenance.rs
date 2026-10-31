use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::ids::{
    AggregateConsumeId, BlockId, BorrowRegionId, CleanupPlanId, InstId, OwnershipAtomId,
    OwnershipPhiId, OwnershipTokenId, RawEnvironmentId, StackEnvironmentSlot, SumConsumeId,
    ValueBundleId, ValueId,
};
use cranelift_entity::packed_option::PackedOption;
use cranelift_entity::{PrimaryMap, SecondaryMap};
use smallvec::SmallVec;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueBundleRecord {
    pub values: SmallVec<[ValueId; 4]>,
    pub representation: RepresentationId,
    pub ownership_atom: PackedOption<OwnershipAtomId>,
    /// Exact ownership identity of each logical SSA component. Aggregates may
    /// carry independently borrowed fields even when `ownership_atom` records
    /// a convenient whole-bundle summary.
    pub field_atoms: SmallVec<[PackedOption<OwnershipAtomId>; 4]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnershipAtomSource {
    Parameter(u16),
    HeapEnvironment(crate::lir::ids::ClosurePlanId),
    Retain,
    CallResult,
    DropField {
        layout: crate::lir::ids::ClosureLayoutId,
        field: crate::lir::ids::CaptureFieldId,
    },
    SumDropField {
        layout: crate::lir::ids::MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
        field: crate::lir::ids::CaptureFieldId,
    },
    DictionaryDropField {
        schema: crate::pcg::ids::DictionarySchemaId,
        field: u16,
    },
    OwnershipPhi(OwnershipPhiId),
    AggregateDestructure {
        source: OwnershipAtomId,
        field: u16,
    },
    SumConstruction {
        layout: crate::lir::ids::MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
    },
    SumCase {
        source: OwnershipAtomId,
        variant: crate::lir::inst::SumVariant,
        field: u16,
    },
}

/// Immutable metadata for one logical ownership obligation. Liveness is kept
/// in `OwnershipFrame`, never mutated here while lowering sibling CFG paths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnershipAtom {
    /// Owned and borrowed atoms are representation-specific. The canonical
    /// immortal atom is deliberately representation-neutral so every static
    /// environment-bearing value can share one provenance identity without
    /// merging callable ABI identity (which remains on the value bundle).
    pub representation: Option<RepresentationId>,
    pub origin: OwnershipAtomOrigin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnershipAtomOrigin {
    Owned {
        token: OwnershipTokenId,
        source: OwnershipAtomSource,
    },
    Borrowed {
        region: BorrowRegionId,
    },
    ImmortalStatic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnershipToken {
    pub source: OwnershipAtomSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnershipUseSite {
    Instruction(InstId),
    Terminator(BlockId),
    TransferField {
        plan: crate::lir::ids::ClosurePlanId,
        capture: u16,
    },
    Cleanup(CleanupPlanId),
    AggregateDestructure(AggregateConsumeId),
    SumCase(SumConsumeId),
    VectorElementCommit {
        destination: crate::compiler::heap_traversal::RawTraversalDestinationId,
        index: u32,
    },
    PublishedVectorDrop {
        destination: crate::compiler::heap_traversal::RawTraversalDestinationId,
    },
    PromotedVectorCallableRelease {
        destination: crate::compiler::heap_traversal::RawTraversalDestinationId,
        element_index: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AggregateResultOwnership {
    Trivial,
    Immortal {
        atom: OwnershipAtomId,
    },
    Borrowed {
        atom: OwnershipAtomId,
        region: BorrowRegionId,
    },
    Transferred {
        source_atom: OwnershipAtomId,
        result_atom: OwnershipAtomId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateResultPlan {
    pub field: u16,
    pub representation: RepresentationId,
    pub ownership: AggregateResultOwnership,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateConsumeRecord {
    pub source_bundle: ValueBundleId,
    pub plan: crate::compiler::aggregate_consume::AggregateConsumePlan,
    pub results: Box<[AggregateResultPlan]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumConsumeRecord {
    pub source_bundle: ValueBundleId,
    pub layout: crate::lir::ids::MaterializedSumLayoutId,
    pub variant: crate::lir::inst::SumVariant,
    pub parent_atom: OwnershipAtomId,
    pub results: Box<[AggregateResultPlan]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnershipAtomState {
    Owned { token: OwnershipTokenId },
    Borrowed { region: BorrowRegionId },
    ImmortalStatic,
    Consumed { site: OwnershipUseSite },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BorrowRoot {
    OwnedAtom(OwnershipAtomId),
    ImmortalStatic,
    /// A borrow whose owner lives in the caller. It is valid only within the
    /// current call unless explicitly retained into a new owned atom.
    ExternalParameter {
        parameter: u16,
    },
    /// Function-local semantic stack authority. Storage legalization proves
    /// the narrower physical slot interval; this root is active only in the
    /// function provenance that registered it and can never cross an ABI.
    StackEnvironment {
        owner: crate::pcg::ids::DefId,
        slot: StackEnvironmentSlot,
    },
    StackDictionary {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackDictionarySlot,
    },
    /// Host-owned task backing lives for the selected interpreter invocation.
    /// The exact producing import is checked; this is not immortal authority.
    P0TaskImport { instruction: crate::lir::ids::InstId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorrowOrigin {
    Parameter {
        parameter: u16,
    },
    EnvironmentField {
        owner_atom: OwnershipAtomId,
        capture: u16,
        component: u16,
    },
    Projection {
        source: ValueBundleId,
        component: u16,
    },
    VectorElement {
        owner_atom: OwnershipAtomId,
        element_index: u32,
        component: u16,
    },
    P0TaskImport { instruction: crate::lir::ids::InstId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BorrowRegion {
    pub root: BorrowRoot,
    pub parent: PackedOption<BorrowRegionId>,
    pub origin: BorrowOrigin,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipPhi {
    pub result: OwnershipAtomId,
    pub incoming: SmallVec<[OwnershipPhiIncoming; 2]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CfgEdgeId {
    pub source: BlockId,
    pub successor_ordinal: u16,
}

/// A staged, explicit map for an existing S0 same-variant group transport.
/// It grants no payload-read authority, custody transfer or cleanup admission.
/// No lowerer emits these declarations; the ownership validator checks any
/// supplied declaration after its existing frame and edge validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SameVariantSumPhi {
    pub bundle: ValueBundleId,
    pub incoming: Box<[SameVariantSumPhiIncoming]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SameVariantSumPhiIncoming {
    pub edge: CfgEdgeId,
    pub bundle: ValueBundleId,
    pub variant: crate::lir::inst::SumVariant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OwnershipPhiIncoming {
    /// The original semantic edge. If physical lowering inserts an ownership
    /// trampoline, this remains the source terminator's edge rather than the
    /// trampoline-to-destination transport edge.
    pub edge: CfgEdgeId,
    pub atom: OwnershipAtomId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeOwnershipAction {
    PromoteBorrowToOwned {
        source_bundle: ValueBundleId,
        source_atom: OwnershipAtomId,
        source_region: BorrowRegionId,
        result_atom: OwnershipAtomId,
        destination_parameter: u16,
    },
    MoveOwnedIntoPhi {
        source_atom: OwnershipAtomId,
        result_phi: OwnershipAtomId,
        destination_parameter: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenanceEdgePlan {
    pub edge: CfgEdgeId,
    pub destination: BlockId,
    pub actions: Vec<EdgeOwnershipAction>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CleanupAction {
    ReleaseAtom(OwnershipAtomId),
    DestroyRawEnvironment(RawEnvironmentId),
    EndStackLifetime(StackEnvironmentSlot),
    DestroyRawDictionary {
        allocation: InstId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    DestroyStackDictionary {
        slot: crate::lir::ids::StackDictionarySlot,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    EndStackDictionaryLifetime(crate::lir::ids::StackDictionarySlot),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupPlan {
    /// Actions are already in execution order, normally reverse acquisition
    /// order. Plans with different order are deliberately not equivalent.
    pub actions: SmallVec<[CleanupAction; 8]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CleanupPlanTable {
    pub entries: PrimaryMap<CleanupPlanId, CleanupPlan>,
    interner: HashMap<Vec<CleanupAction>, CleanupPlanId>,
}

impl CleanupPlanTable {
    pub fn intern(&mut self, actions: impl IntoIterator<Item = CleanupAction>) -> CleanupPlanId {
        let actions = actions.into_iter().collect::<Vec<_>>();
        if let Some(plan) = self.interner.get(&actions) {
            return *plan;
        }
        let plan = self.entries.push(CleanupPlan {
            actions: actions.iter().copied().collect(),
        });
        self.interner.insert(actions, plan);
        plan
    }
}

#[derive(Clone, Debug)]
pub struct OwnershipFrame {
    pub states: SecondaryMap<OwnershipAtomId, Option<OwnershipAtomState>>,
    pub active_cleanup: PackedOption<CleanupPlanId>,
    active_local_borrow_roots: std::collections::HashSet<BorrowRoot>,
}

impl OwnershipFrame {
    pub fn from_provenance(provenance: &OwnershipProvenance) -> Self {
        let mut states = SecondaryMap::new();
        for (atom, data) in provenance.atoms.iter() {
            states[atom] = Some(match data.origin {
                OwnershipAtomOrigin::Owned { token, .. } => OwnershipAtomState::Owned { token },
                OwnershipAtomOrigin::Borrowed { region } => OwnershipAtomState::Borrowed { region },
                OwnershipAtomOrigin::ImmortalStatic => OwnershipAtomState::ImmortalStatic,
            });
        }
        Self {
            states,
            active_cleanup: PackedOption::default(),
            active_local_borrow_roots: provenance.local_borrow_roots.clone(),
        }
    }

    pub fn state(&self, atom: OwnershipAtomId) -> Result<OwnershipAtomState, ProvenanceError> {
        self.states
            .get(atom)
            .and_then(|state| *state)
            .ok_or(ProvenanceError::UnknownAtom(atom))
    }

    pub fn consume(
        &mut self,
        atom: OwnershipAtomId,
        site: OwnershipUseSite,
    ) -> Result<(), ProvenanceError> {
        match self.state(atom)? {
            OwnershipAtomState::Owned { .. } => {
                self.states[atom] = Some(OwnershipAtomState::Consumed { site });
                Ok(())
            }
            OwnershipAtomState::Consumed { .. } => Err(ProvenanceError::AlreadyConsumed(atom)),
            OwnershipAtomState::Borrowed { .. } | OwnershipAtomState::ImmortalStatic => {
                Err(ProvenanceError::NotOwned(atom))
            }
        }
    }

    pub fn retain(
        &mut self,
        provenance: &mut OwnershipProvenance,
        source: OwnershipAtomId,
        representation: RepresentationId,
    ) -> Result<OwnershipAtomId, ProvenanceError> {
        match self.state(source)? {
            OwnershipAtomState::Owned { .. }
            | OwnershipAtomState::Borrowed { .. }
            | OwnershipAtomState::ImmortalStatic => {}
            OwnershipAtomState::Consumed { .. } => {
                return Err(ProvenanceError::AlreadyConsumed(source));
            }
        }
        let result = provenance.create_owned_atom(representation, OwnershipAtomSource::Retain);
        let token = match provenance.atoms[result].origin {
            OwnershipAtomOrigin::Owned { token, .. } => token,
            _ => unreachable!(),
        };
        self.states[result] = Some(OwnershipAtomState::Owned { token });
        Ok(result)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnershipProvenance {
    pub bundles: PrimaryMap<ValueBundleId, ValueBundleRecord>,
    pub atoms: PrimaryMap<OwnershipAtomId, OwnershipAtom>,
    pub tokens: PrimaryMap<OwnershipTokenId, OwnershipToken>,
    pub regions: PrimaryMap<BorrowRegionId, BorrowRegion>,
    pub phis: PrimaryMap<OwnershipPhiId, OwnershipPhi>,
    pub same_variant_sum_phis: Vec<SameVariantSumPhi>,
    pub aggregate_consumes: PrimaryMap<AggregateConsumeId, AggregateConsumeRecord>,
    pub sum_consumes: PrimaryMap<SumConsumeId, SumConsumeRecord>,
    pub edge_plans: Vec<ProvenanceEdgePlan>,
    pub cleanup_plans: CleanupPlanTable,
    immortal_static: OwnershipAtomId,
    local_borrow_roots: std::collections::HashSet<BorrowRoot>,
}

impl OwnershipProvenance {
    pub fn new() -> Self {
        let mut atoms = PrimaryMap::new();
        let immortal_static = atoms.push(OwnershipAtom {
            representation: None,
            origin: OwnershipAtomOrigin::ImmortalStatic,
        });
        Self {
            bundles: PrimaryMap::new(),
            atoms,
            tokens: PrimaryMap::new(),
            regions: PrimaryMap::new(),
            phis: PrimaryMap::new(),
            same_variant_sum_phis: Vec::new(),
            aggregate_consumes: PrimaryMap::new(),
            sum_consumes: PrimaryMap::new(),
            edge_plans: Vec::new(),
            cleanup_plans: CleanupPlanTable::default(),
            immortal_static,
            local_borrow_roots: std::collections::HashSet::new(),
        }
    }

    pub fn immortal_static(&self) -> OwnershipAtomId {
        self.immortal_static
    }

    pub fn record_bundle(
        &mut self,
        values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
        ownership_atom: Option<OwnershipAtomId>,
    ) -> ValueBundleId {
        let field_atoms = std::iter::repeat_n(ownership_atom.into(), values.len()).collect();
        self.record_bundle_with_field_atoms(values, representation, ownership_atom, field_atoms)
    }

    pub fn record_bundle_with_field_atoms(
        &mut self,
        values: SmallVec<[ValueId; 4]>,
        representation: RepresentationId,
        ownership_atom: Option<OwnershipAtomId>,
        field_atoms: SmallVec<[PackedOption<OwnershipAtomId>; 4]>,
    ) -> ValueBundleId {
        debug_assert_eq!(values.len(), field_atoms.len());
        self.bundles.push(ValueBundleRecord {
            values,
            representation,
            ownership_atom: ownership_atom.into(),
            field_atoms,
        })
    }

    pub fn create_owned_atom(
        &mut self,
        representation: RepresentationId,
        source: OwnershipAtomSource,
    ) -> OwnershipAtomId {
        let token = self.tokens.push(OwnershipToken { source });
        self.atoms.push(OwnershipAtom {
            representation: Some(representation),
            origin: OwnershipAtomOrigin::Owned { token, source },
        })
    }

    pub fn create_borrowed_atom(
        &mut self,
        representation: RepresentationId,
        root: BorrowRoot,
        parent: Option<BorrowRegionId>,
        origin: BorrowOrigin,
    ) -> OwnershipAtomId {
        if matches!(
            root,
            BorrowRoot::StackEnvironment { .. } | BorrowRoot::StackDictionary { .. }
        ) {
            self.local_borrow_roots.insert(root);
        }
        let requested = BorrowRegion {
            root,
            parent: parent.into(),
            origin,
        };
        let region = self
            .regions
            .iter()
            .find_map(|(region, existing)| (*existing == requested).then_some(region))
            .unwrap_or_else(|| self.regions.push(requested));
        self.atoms.push(OwnershipAtom {
            representation: Some(representation),
            origin: OwnershipAtomOrigin::Borrowed { region },
        })
    }

    pub fn create_borrowed_atom_for_region(
        &mut self,
        representation: RepresentationId,
        region: BorrowRegionId,
    ) -> OwnershipAtomId {
        debug_assert!(self.regions.get(region).is_some());
        self.atoms.push(OwnershipAtom {
            representation: Some(representation),
            origin: OwnershipAtomOrigin::Borrowed { region },
        })
    }

    /// Creates a projection borrow while canonicalizing repeated projections
    /// of the same component from bundles governed by the same parent atom.
    /// `ValueBundleId` remains diagnostic provenance; it does not split one
    /// semantic borrow region merely because the same expression was lowered
    /// on two sibling paths.
    pub fn create_projection_borrowed_atom(
        &mut self,
        representation: RepresentationId,
        root: BorrowRoot,
        parent: Option<BorrowRegionId>,
        source: ValueBundleId,
        component: u16,
    ) -> OwnershipAtomId {
        let region = self
            .regions
            .iter()
            .find_map(|(region, existing)| {
                let BorrowOrigin::Projection {
                    source: _,
                    component: existing_component,
                } = existing.origin
                else {
                    return None;
                };
                (existing.root == root
                    && existing.parent.expand() == parent
                    && existing_component == component)
                    .then_some(region)
            })
            .unwrap_or_else(|| {
                self.regions.push(BorrowRegion {
                    root,
                    parent: parent.into(),
                    origin: BorrowOrigin::Projection { source, component },
                })
            });
        self.create_borrowed_atom_for_region(representation, region)
    }

    /// Creates an immutable vector-element projection borrow. Region identity
    /// follows the semantic vector root plus element/component coordinates;
    /// payload pointer bits and allocation addresses never participate.
    pub fn create_vector_element_borrowed_atom(
        &mut self,
        representation: RepresentationId,
        owner_atom: OwnershipAtomId,
        element_index: u32,
        component: u16,
    ) -> OwnershipAtomId {
        let root = BorrowRoot::OwnedAtom(owner_atom);
        let region = self
            .regions
            .iter()
            .find_map(|(region, existing)| {
                let BorrowOrigin::VectorElement {
                    owner_atom: existing_owner,
                    element_index: existing_index,
                    component: existing_component,
                } = existing.origin
                else {
                    return None;
                };
                (existing.root == root
                    && existing.parent.is_none()
                    && existing_owner == owner_atom
                    && existing_index == element_index
                    && existing_component == component)
                    .then_some(region)
            })
            .unwrap_or_else(|| {
                self.regions.push(BorrowRegion {
                    root,
                    parent: PackedOption::default(),
                    origin: BorrowOrigin::VectorElement {
                        owner_atom,
                        element_index,
                        component,
                    },
                })
            });
        self.create_borrowed_atom_for_region(representation, region)
    }

    /// Canonicalizes repeated loads of the same environment field. The owner
    /// atom embedded in `BorrowOrigin` is diagnostic; region identity follows
    /// the stable root/parent chain plus the logical capture path.
    pub fn create_environment_field_borrowed_atom(
        &mut self,
        representation: RepresentationId,
        root: BorrowRoot,
        parent: Option<BorrowRegionId>,
        owner_atom: OwnershipAtomId,
        capture: u16,
        component: u16,
    ) -> OwnershipAtomId {
        let region = self
            .regions
            .iter()
            .find_map(|(region, existing)| {
                let BorrowOrigin::EnvironmentField {
                    capture: existing_capture,
                    component: existing_component,
                    ..
                } = existing.origin
                else {
                    return None;
                };
                (existing.root == root
                    && existing.parent.expand() == parent
                    && existing_capture == capture
                    && existing_component == component)
                    .then_some(region)
            })
            .unwrap_or_else(|| {
                self.regions.push(BorrowRegion {
                    root,
                    parent: parent.into(),
                    origin: BorrowOrigin::EnvironmentField {
                        owner_atom,
                        capture,
                        component,
                    },
                })
            });
        self.create_borrowed_atom_for_region(representation, region)
    }

    pub fn create_static_atom(&mut self, _representation: RepresentationId) -> OwnershipAtomId {
        self.immortal_static
    }

    /// Declares the complete ownership replacement performed by a total
    /// aggregate destructure. This validates every logical field before any
    /// path-local ownership frame is changed.
    pub fn declare_aggregate_consume(
        &mut self,
        source_bundle: ValueBundleId,
        plan: crate::compiler::aggregate_consume::AggregateConsumePlan,
        representations: &crate::lir::module::RepresentationTable,
    ) -> Result<AggregateConsumeId, ProvenanceError> {
        if matches!(
            plan,
            crate::compiler::aggregate_consume::AggregateConsumePlan::SharedHeapRejected { .. }
        ) {
            return Err(ProvenanceError::DestructiveExtractionFromSharedHeap {
                aggregate: source_bundle,
            });
        }
        let source = self
            .bundles
            .get(source_bundle)
            .ok_or(ProvenanceError::UnknownBundle(source_bundle))?
            .clone();
        let representation = representations.get(source.representation).ok_or(
            ProvenanceError::MissingRepresentation(source.representation),
        )?;
        let aggregate = representation
            .aggregate
            .as_ref()
            .ok_or(ProvenanceError::ExpectedAggregate(source.representation))?;
        if aggregate.fields.len() != source.values.len()
            || source.field_atoms.len() != source.values.len()
        {
            return Err(ProvenanceError::AggregateFieldArityMismatch {
                aggregate: source_bundle,
                fields: aggregate.fields.len(),
                values: source.values.len(),
            });
        }

        let mut owned_sources = std::collections::HashSet::new();
        let mut results = Vec::with_capacity(aggregate.fields.len());
        for (field, field_representation) in aggregate.fields.iter().copied().enumerate() {
            let field = u16::try_from(field)
                .map_err(|_| ProvenanceError::TooManyAggregateFields(source_bundle))?;
            let shape = representations.ownership_shape(field_representation);
            let atom = source.field_atoms[field as usize].expand();
            let ownership = match shape {
                crate::lir::module::OwnershipShape::Trivial => {
                    if atom.is_some() {
                        return Err(ProvenanceError::TrivialAggregateFieldHasAtom {
                            aggregate: source_bundle,
                            field,
                        });
                    }
                    AggregateResultOwnership::Trivial
                }
                _ => {
                    let atom = atom.ok_or(ProvenanceError::ManagedAggregateFieldHasNoAtom {
                        aggregate: source_bundle,
                        field,
                    })?;
                    let origin = self
                        .atoms
                        .get(atom)
                        .ok_or(ProvenanceError::UnknownAtom(atom))?
                        .origin;
                    match (plan, origin) {
                        (
                            crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy,
                            OwnershipAtomOrigin::ImmortalStatic,
                        ) => AggregateResultOwnership::Immortal { atom },
                        (
                            crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy,
                            _,
                        ) => {
                            return Err(ProvenanceError::NonImmortalFieldInImmortalAggregate {
                                aggregate: source_bundle,
                                field,
                            });
                        }
                        (_, OwnershipAtomOrigin::ImmortalStatic) => {
                            AggregateResultOwnership::Immortal { atom }
                        }
                        (_, OwnershipAtomOrigin::Borrowed { region }) => {
                            AggregateResultOwnership::Borrowed { atom, region }
                        }
                        (_, OwnershipAtomOrigin::Owned { .. }) => {
                            if !owned_sources.insert(atom) {
                                return Err(ProvenanceError::DuplicateOwnedAggregateField {
                                    aggregate: source_bundle,
                                    atom,
                                });
                            }
                            let result_atom = self.create_owned_atom(
                                field_representation,
                                OwnershipAtomSource::AggregateDestructure {
                                    source: atom,
                                    field,
                                },
                            );
                            AggregateResultOwnership::Transferred {
                                source_atom: atom,
                                result_atom,
                            }
                        }
                    }
                }
            };
            results.push(AggregateResultPlan {
                field,
                representation: field_representation,
                ownership,
            });
        }
        Ok(self.aggregate_consumes.push(AggregateConsumeRecord {
            source_bundle,
            plan,
            results: results.into_boxed_slice(),
        }))
    }

    /// Applies a declared destructure as one path-local state transition.
    /// Validation and cleanup-plan construction finish before `frame` is
    /// replaced, so no observable compiler state owns parent and children at
    /// the same time.
    pub fn apply_aggregate_consume(
        &mut self,
        frame: &mut OwnershipFrame,
        consume: AggregateConsumeId,
    ) -> Result<(), ProvenanceError> {
        let record = self
            .aggregate_consumes
            .get(consume)
            .ok_or(ProvenanceError::UnknownAggregateConsume(consume))?
            .clone();
        let transfers = record
            .results
            .iter()
            .filter_map(|result| match result.ownership {
                AggregateResultOwnership::Transferred {
                    source_atom,
                    result_atom,
                } => Some((source_atom, result_atom)),
                _ => None,
            })
            .collect::<Vec<_>>();
        for (source, _) in &transfers {
            if !matches!(frame.state(*source)?, OwnershipAtomState::Owned { .. }) {
                return Err(ProvenanceError::NotOwned(*source));
            }
        }
        for (_, result) in &transfers {
            if frame.states.get(*result).and_then(|state| *state).is_some() {
                return Err(ProvenanceError::AggregateChildAlreadyLive {
                    aggregate: record.source_bundle,
                    atom: *result,
                });
            }
        }

        let mut replacement = frame.clone();
        for (source, result) in &transfers {
            replacement.consume(*source, OwnershipUseSite::AggregateDestructure(consume))?;
            let token = match self.atoms[*result].origin {
                OwnershipAtomOrigin::Owned { token, .. } => token,
                _ => unreachable!("aggregate transfer results are owned"),
            };
            replacement.states[*result] = Some(OwnershipAtomState::Owned { token });
        }

        if let Some(cleanup) = frame.active_cleanup.expand() {
            let old = self
                .cleanup_plans
                .entries
                .get(cleanup)
                .ok_or(ProvenanceError::UnknownCleanupPlan(cleanup))?;
            let mut replaced = std::collections::HashSet::new();
            let mut actions = Vec::with_capacity(old.actions.len());
            if transfers
                .iter()
                .any(|(_, child)| old.actions.contains(&CleanupAction::ReleaseAtom(*child)))
            {
                let child = transfers
                    .iter()
                    .find_map(|(_, child)| {
                        old.actions
                            .contains(&CleanupAction::ReleaseAtom(*child))
                            .then_some(*child)
                    })
                    .expect("a duplicate child cleanup was found");
                return Err(ProvenanceError::AggregateChildAlreadyLive {
                    aggregate: record.source_bundle,
                    atom: child,
                });
            }
            for action in old.actions.iter().copied() {
                match action {
                    CleanupAction::ReleaseAtom(atom) => {
                        if let Some((_, child)) =
                            transfers.iter().find(|(source, _)| *source == atom)
                        {
                            actions.push(CleanupAction::ReleaseAtom(*child));
                            replaced.insert(atom);
                        } else {
                            actions.push(action);
                        }
                    }
                    CleanupAction::EndStackLifetime(slot)
                        if matches!(
                            record.plan,
                            crate::compiler::aggregate_consume::AggregateConsumePlan::ExclusiveStackTransfer {
                                slot: consumed_slot
                            } if slot == consumed_slot
                        ) =>
                    {
                        // Total extraction ends the exclusive stack carrier.
                    }
                    _ => actions.push(action),
                }
            }
            for (source, _) in &transfers {
                if !replaced.contains(source) {
                    return Err(ProvenanceError::AggregateSourceMissingCleanup {
                        aggregate: record.source_bundle,
                        atom: *source,
                    });
                }
            }
            replacement.active_cleanup = Some(self.cleanup_plans.intern(actions)).into();
        }
        *frame = replacement;
        Ok(())
    }

    pub fn declare_sum_consume(
        &mut self,
        source_bundle: ValueBundleId,
        layout: crate::lir::ids::MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
        parent_atom: OwnershipAtomId,
        result_representations: &[RepresentationId],
        representations: &crate::lir::module::RepresentationTable,
    ) -> Result<SumConsumeId, ProvenanceError> {
        let source = self
            .bundles
            .get(source_bundle)
            .ok_or(ProvenanceError::UnknownBundle(source_bundle))?;
        if source.ownership_atom.expand() != Some(parent_atom) {
            return Err(ProvenanceError::SumParentMismatch {
                sum: source_bundle,
                parent: parent_atom,
            });
        }
        if !matches!(
            self.atoms[parent_atom].origin,
            OwnershipAtomOrigin::Owned { .. }
        ) {
            return Err(ProvenanceError::NotOwned(parent_atom));
        }
        let mut results = Vec::with_capacity(result_representations.len());
        for (field, representation) in result_representations.iter().copied().enumerate() {
            let ownership = match representations.ownership_shape(representation) {
                crate::lir::module::OwnershipShape::Trivial => AggregateResultOwnership::Trivial,
                crate::lir::module::OwnershipShape::ImmortalOnly => {
                    AggregateResultOwnership::Immortal {
                        atom: self.immortal_static,
                    }
                }
                _ => {
                    let field = u16::try_from(field)
                        .map_err(|_| ProvenanceError::TooManyAggregateFields(source_bundle))?;
                    let result_atom = self.create_owned_atom(
                        representation,
                        OwnershipAtomSource::SumCase {
                            source: parent_atom,
                            variant,
                            field,
                        },
                    );
                    AggregateResultOwnership::Transferred {
                        source_atom: parent_atom,
                        result_atom,
                    }
                }
            };
            results.push(AggregateResultPlan {
                field: field as u16,
                representation,
                ownership,
            });
        }
        Ok(self.sum_consumes.push(SumConsumeRecord {
            source_bundle,
            layout,
            variant,
            parent_atom,
            results: results.into_boxed_slice(),
        }))
    }

    pub fn apply_sum_consume(
        &mut self,
        frame: &mut OwnershipFrame,
        consume: SumConsumeId,
    ) -> Result<(), ProvenanceError> {
        let record = self
            .sum_consumes
            .get(consume)
            .ok_or(ProvenanceError::UnknownSumConsume(consume))?
            .clone();
        if !matches!(
            frame.state(record.parent_atom)?,
            OwnershipAtomState::Owned { .. }
        ) {
            return Err(ProvenanceError::NotOwned(record.parent_atom));
        }
        let children = record
            .results
            .iter()
            .filter_map(|result| match result.ownership {
                AggregateResultOwnership::Transferred { result_atom, .. } => Some(result_atom),
                _ => None,
            })
            .collect::<Vec<_>>();
        let mut replacement = frame.clone();
        replacement.consume(record.parent_atom, OwnershipUseSite::SumCase(consume))?;
        for child in &children {
            if replacement
                .states
                .get(*child)
                .and_then(|state| *state)
                .is_some()
            {
                return Err(ProvenanceError::SumChildAlreadyLive {
                    sum: record.source_bundle,
                    atom: *child,
                });
            }
            let OwnershipAtomOrigin::Owned { token, .. } = self.atoms[*child].origin else {
                unreachable!("sum case child is owned")
            };
            replacement.states[*child] = Some(OwnershipAtomState::Owned { token });
        }
        if let Some(cleanup) = frame.active_cleanup.expand() {
            let old = &self.cleanup_plans.entries[cleanup];
            let mut replaced = false;
            let mut actions = Vec::new();
            for action in old.actions.iter().copied() {
                if action == CleanupAction::ReleaseAtom(record.parent_atom) {
                    replaced = true;
                    actions.extend(
                        children
                            .iter()
                            .rev()
                            .copied()
                            .map(CleanupAction::ReleaseAtom),
                    );
                } else {
                    actions.push(action);
                }
            }
            if !replaced {
                return Err(ProvenanceError::SumParentMissingCleanup {
                    sum: record.source_bundle,
                    atom: record.parent_atom,
                });
            }
            replacement.active_cleanup = Some(self.cleanup_plans.intern(actions)).into();
        }
        *frame = replacement;
        Ok(())
    }

    pub fn create_owned_phi(
        &mut self,
        representation: RepresentationId,
        mut incoming: SmallVec<[OwnershipPhiIncoming; 2]>,
    ) -> OwnershipAtomId {
        incoming.sort_by_key(|entry| entry.edge);
        let phi = OwnershipPhiId::from_u32(self.phis.len() as u32);
        let result = self.create_owned_atom(representation, OwnershipAtomSource::OwnershipPhi(phi));
        let actual = self.phis.push(OwnershipPhi { result, incoming });
        debug_assert_eq!(actual, phi);
        result
    }

    pub fn record_edge_action(
        &mut self,
        edge: CfgEdgeId,
        destination: BlockId,
        action: EdgeOwnershipAction,
    ) -> Result<(), ProvenanceError> {
        if let Some(existing) = self
            .edge_plans
            .iter()
            .find(|plan| plan.edge == edge && plan.destination != destination)
        {
            return Err(ProvenanceError::ConflictingEdgeDestination {
                edge,
                existing: existing.destination,
                requested: destination,
            });
        }
        let plan = self
            .edge_plans
            .iter_mut()
            .find(|plan| plan.edge == edge && plan.destination == destination);
        if let Some(plan) = plan {
            if !plan.actions.contains(&action) {
                plan.actions.push(action);
            }
            Self::sort_edge_actions(&mut plan.actions);
        } else {
            let mut actions = vec![action];
            Self::sort_edge_actions(&mut actions);
            self.edge_plans.push(ProvenanceEdgePlan {
                edge,
                destination,
                actions,
            });
            self.edge_plans
                .sort_by_key(|plan| (plan.edge, plan.destination.as_u32()));
        }
        Ok(())
    }

    fn sort_edge_actions(actions: &mut [EdgeOwnershipAction]) {
        actions.sort_by_key(|action| match action {
            EdgeOwnershipAction::PromoteBorrowToOwned {
                source_atom,
                destination_parameter,
                ..
            } => (*destination_parameter, 0_u8, source_atom.as_u32()),
            EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom,
                destination_parameter,
                ..
            } => (*destination_parameter, 1_u8, source_atom.as_u32()),
        });
    }

    pub fn validate_borrow_live(
        &self,
        region: BorrowRegionId,
        frame: &OwnershipFrame,
    ) -> Result<(), ProvenanceError> {
        let data = self
            .regions
            .get(region)
            .ok_or(ProvenanceError::UnknownRegion(region))?;
        if let Some(parent) = data.parent.expand() {
            self.validate_borrow_live(parent, frame)?;
        }
        match data.root {
            BorrowRoot::OwnedAtom(root) => match frame.state(root)? {
                OwnershipAtomState::Owned { .. } | OwnershipAtomState::ImmortalStatic => Ok(()),
                OwnershipAtomState::Consumed { .. } => {
                    Err(ProvenanceError::DeadBorrow { region, root })
                }
                OwnershipAtomState::Borrowed { .. } => {
                    Err(ProvenanceError::InvalidBorrowRoot(root))
                }
            },
            // As with an external parameter, the surrounding function checker
            // proves the exact producer and invocation-lifetime root. This
            // primitive frame helper has no instruction table to reconstruct it.
            BorrowRoot::P0TaskImport { .. } => Ok(()),
            BorrowRoot::ImmortalStatic | BorrowRoot::ExternalParameter { .. } => Ok(()),
            root @ (BorrowRoot::StackEnvironment { .. } | BorrowRoot::StackDictionary { .. }) => {
                if frame.active_local_borrow_roots.contains(&root) {
                    Ok(())
                } else {
                    Err(ProvenanceError::InactiveLocalBorrowRoot(root))
                }
            }
        }
    }

    pub fn validate_bundle_shapes(
        &self,
        representations: &crate::lir::module::RepresentationTable,
        values: &PrimaryMap<ValueId, crate::lir::function::ValueData>,
    ) -> Result<(), ProvenanceError> {
        for (bundle, data) in self.bundles.iter() {
            if data.field_atoms.len() != data.values.len() {
                return Err(ProvenanceError::BundleFieldAtomArityMismatch {
                    bundle,
                    values: data.values.len(),
                    field_atoms: data.field_atoms.len(),
                });
            }
            for atom in data.field_atoms.iter().filter_map(|atom| atom.expand()) {
                if self.atoms.get(atom).is_none() {
                    return Err(ProvenanceError::UnknownBundleFieldAtom { bundle, atom });
                }
            }
            let atom = data.ownership_atom.expand();
            match representations.ownership_shape(data.representation) {
                crate::lir::module::OwnershipShape::Trivial if atom.is_some() => {
                    return Err(ProvenanceError::TrivialBundleHasAtom(bundle));
                }
                crate::lir::module::OwnershipShape::Trivial => {}
                _ => {
                    let atom = atom.ok_or(ProvenanceError::ManagedBundleHasNoAtom(bundle))?;
                    let atom_representation = self.atoms[atom].representation;
                    let component_matches = data.field_atoms.iter().zip(data.values.iter()).any(
                        |(field_atom, value)| {
                            field_atom.expand() == Some(atom)
                                && values.get(*value).is_some_and(|value| {
                                    Some(value.representation) == atom_representation
                                })
                        },
                    );
                    if !matches!(self.atoms[atom].origin, OwnershipAtomOrigin::ImmortalStatic)
                        && atom_representation != Some(data.representation)
                        && !component_matches
                    {
                        return Err(ProvenanceError::BundleAtomRepresentationMismatch {
                            bundle,
                            atom,
                        });
                    }
                }
            }
        }
        Ok(())
    }
}

impl Default for OwnershipProvenance {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ProvenanceError {
    #[error("unknown ownership atom {0:?}")]
    UnknownAtom(OwnershipAtomId),
    #[error("unknown logical value bundle {0:?}")]
    UnknownBundle(ValueBundleId),
    #[error("unknown aggregate-consume operation {0:?}")]
    UnknownAggregateConsume(AggregateConsumeId),
    #[error("unknown sum-consume operation {0:?}")]
    UnknownSumConsume(SumConsumeId),
    #[error("sum bundle {sum:?} does not carry parent atom {parent:?}")]
    SumParentMismatch {
        sum: ValueBundleId,
        parent: OwnershipAtomId,
    },
    #[error("sum bundle {sum:?} parent atom {atom:?} is absent from active cleanup")]
    SumParentMissingCleanup {
        sum: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error("sum bundle {sum:?} child atom {atom:?} is already live")]
    SumChildAlreadyLive {
        sum: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error("unknown cleanup plan {0:?}")]
    UnknownCleanupPlan(CleanupPlanId),
    #[error("representation {0:?} is missing")]
    MissingRepresentation(RepresentationId),
    #[error("representation {0:?} is not an aggregate")]
    ExpectedAggregate(RepresentationId),
    #[error("aggregate bundle {aggregate:?} has {fields} fields but {values} SSA values")]
    AggregateFieldArityMismatch {
        aggregate: ValueBundleId,
        fields: usize,
        values: usize,
    },
    #[error("aggregate bundle {0:?} exceeds the supported field ordinal range")]
    TooManyAggregateFields(ValueBundleId),
    #[error("trivial field {field} of aggregate {aggregate:?} carries an ownership atom")]
    TrivialAggregateFieldHasAtom {
        aggregate: ValueBundleId,
        field: u16,
    },
    #[error("managed field {field} of aggregate {aggregate:?} has no ownership atom")]
    ManagedAggregateFieldHasNoAtom {
        aggregate: ValueBundleId,
        field: u16,
    },
    #[error("immortal aggregate {aggregate:?} contains non-immortal field {field}")]
    NonImmortalFieldInImmortalAggregate {
        aggregate: ValueBundleId,
        field: u16,
    },
    #[error("aggregate {aggregate:?} contains duplicate owned atom {atom:?}")]
    DuplicateOwnedAggregateField {
        aggregate: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error("destructive extraction from shared heap aggregate {aggregate:?} is forbidden")]
    DestructiveExtractionFromSharedHeap { aggregate: ValueBundleId },
    #[error("aggregate {aggregate:?} source atom {atom:?} is absent from active cleanup")]
    AggregateSourceMissingCleanup {
        aggregate: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error("aggregate {aggregate:?} child atom {atom:?} is already live before destructure")]
    AggregateChildAlreadyLive {
        aggregate: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error("ownership atom {0:?} is not owned")]
    NotOwned(OwnershipAtomId),
    #[error("ownership atom {0:?} has already been consumed")]
    AlreadyConsumed(OwnershipAtomId),
    #[error("unknown borrow region {0:?}")]
    UnknownRegion(BorrowRegionId),
    #[error("borrow region {region:?} is invalid because root {root:?} was consumed")]
    DeadBorrow {
        region: BorrowRegionId,
        root: OwnershipAtomId,
    },
    #[error("borrow root {0:?} is not an owned or immortal atom")]
    InvalidBorrowRoot(OwnershipAtomId),
    #[error("function-local borrow root {0:?} is not active in this ownership frame")]
    InactiveLocalBorrowRoot(BorrowRoot),
    #[error("trivial value bundle {0:?} has an ownership atom")]
    TrivialBundleHasAtom(ValueBundleId),
    #[error("managed value bundle {0:?} has no ownership atom")]
    ManagedBundleHasNoAtom(ValueBundleId),
    #[error("value bundle {bundle:?} records {field_atoms} field atoms for {values} SSA values")]
    BundleFieldAtomArityMismatch {
        bundle: ValueBundleId,
        values: usize,
        field_atoms: usize,
    },
    #[error("value bundle {bundle:?} references unknown field ownership atom {atom:?}")]
    UnknownBundleFieldAtom {
        bundle: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error("value bundle {bundle:?} and ownership atom {atom:?} disagree on representation")]
    BundleAtomRepresentationMismatch {
        bundle: ValueBundleId,
        atom: OwnershipAtomId,
    },
    #[error(
        "CFG edge {edge:?} already targets {existing:?}, not requested destination {requested:?}"
    )]
    ConflictingEdgeDestination {
        edge: CfgEdgeId,
        existing: BlockId,
        requested: BlockId,
    },
}

const _: () = assert!(std::mem::size_of::<PackedOption<OwnershipAtomId>>() == 4);
const _: () = assert!(std::mem::size_of::<PackedOption<BorrowRegionId>>() == 4);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::aggregate_consume::AggregateConsumePlan;
    use crate::compiler::target_layout::TargetDataLayout;
    use crate::lir::module::{OwnershipClass, RepresentationTable};
    use crate::lir::types::LirType;
    use crate::pcg::ids::CallableEntrySignatureId;

    fn representation() -> RepresentationId {
        RepresentationId::from_u32(9)
    }

    fn aggregate_representations() -> (RepresentationTable, RepresentationId, RepresentationId) {
        let target = TargetDataLayout::bootstrap_64();
        let mut representations = RepresentationTable::bootstrap(&target).unwrap();
        let callable = representations
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let pair = representations
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
                &[callable, callable],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        (representations, callable, pair)
    }

    #[test]
    fn aggregate_consume_atomically_replaces_cleanup_obligations() {
        let (representations, callable, pair) = aggregate_representations();
        let mut provenance = OwnershipProvenance::new();
        let left = provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(0));
        let right = provenance.create_owned_atom(callable, OwnershipAtomSource::Retain);
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(left),
            smallvec::smallvec![Some(left).into(), Some(right).into()],
        );
        let cleanup = provenance.cleanup_plans.intern([
            CleanupAction::ReleaseAtom(left),
            CleanupAction::ReleaseAtom(right),
        ]);
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        frame.active_cleanup = Some(cleanup).into();

        let consume = provenance
            .declare_aggregate_consume(
                bundle,
                AggregateConsumePlan::DirectTransfer,
                &representations,
            )
            .unwrap();
        let children = provenance.aggregate_consumes[consume]
            .results
            .iter()
            .map(|result| match result.ownership {
                AggregateResultOwnership::Transferred { result_atom, .. } => result_atom,
                _ => panic!("owned callable field must transfer"),
            })
            .collect::<Vec<_>>();
        assert_ne!(children[0], children[1]);
        provenance
            .apply_aggregate_consume(&mut frame, consume)
            .unwrap();

        assert!(matches!(
            frame.state(left).unwrap(),
            OwnershipAtomState::Consumed {
                site: OwnershipUseSite::AggregateDestructure(id)
            } if id == consume
        ));
        assert!(matches!(
            frame.state(right).unwrap(),
            OwnershipAtomState::Consumed { .. }
        ));
        assert!(children.iter().all(|child| matches!(
            frame.state(*child).unwrap(),
            OwnershipAtomState::Owned { .. }
        )));
        assert_eq!(
            provenance.cleanup_plans.entries[frame.active_cleanup.unwrap()]
                .actions
                .as_slice(),
            &[
                CleanupAction::ReleaseAtom(children[0]),
                CleanupAction::ReleaseAtom(children[1]),
            ]
        );
    }

    #[test]
    fn aggregate_consume_rejects_one_owned_obligation_in_two_fields() {
        let (representations, callable, pair) = aggregate_representations();
        let mut provenance = OwnershipProvenance::new();
        let alias_without_retain =
            provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(0));
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(alias_without_retain),
            smallvec::smallvec![
                Some(alias_without_retain).into(),
                Some(alias_without_retain).into(),
            ],
        );
        assert_eq!(
            provenance.declare_aggregate_consume(
                bundle,
                AggregateConsumePlan::DirectTransfer,
                &representations,
            ),
            Err(ProvenanceError::DuplicateOwnedAggregateField {
                aggregate: bundle,
                atom: alias_without_retain,
            })
        );
    }

    #[test]
    fn immortal_aggregate_copy_preserves_the_source() {
        let (representations, _, pair) = aggregate_representations();
        let mut provenance = OwnershipProvenance::new();
        let immortal = provenance.immortal_static();
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(immortal),
            smallvec::smallvec![Some(immortal).into(), Some(immortal).into()],
        );
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        let consume = provenance
            .declare_aggregate_consume(bundle, AggregateConsumePlan::ImmortalCopy, &representations)
            .unwrap();
        provenance
            .apply_aggregate_consume(&mut frame, consume)
            .unwrap();
        assert_eq!(
            frame.state(immortal).unwrap(),
            OwnershipAtomState::ImmortalStatic
        );
        assert!(
            provenance.aggregate_consumes[consume]
                .results
                .iter()
                .all(|result| matches!(
                    result.ownership,
                    AggregateResultOwnership::Immortal { atom } if atom == immortal
                ))
        );
    }

    #[test]
    fn aggregate_consume_leaves_trivial_fields_atom_free() {
        let target = TargetDataLayout::bootstrap_64();
        let mut representations = RepresentationTable::bootstrap(&target).unwrap();
        let callable = representations
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let pair = representations
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::I64],
                &[callable, representations.builtins.machine_i64],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        let mut provenance = OwnershipProvenance::new();
        let owner = provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(0));
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(owner),
            smallvec::smallvec![Some(owner).into(), None.into()],
        );
        let consume = provenance
            .declare_aggregate_consume(
                bundle,
                AggregateConsumePlan::DirectTransfer,
                &representations,
            )
            .unwrap();
        assert!(matches!(
            provenance.aggregate_consumes[consume].results[0].ownership,
            AggregateResultOwnership::Transferred { .. }
        ));
        assert_eq!(
            provenance.aggregate_consumes[consume].results[1].ownership,
            AggregateResultOwnership::Trivial
        );
    }

    #[test]
    fn exclusive_stack_consume_ends_carrier_lifetime_in_the_same_transition() {
        let (representations, callable, pair) = aggregate_representations();
        let mut provenance = OwnershipProvenance::new();
        let left = provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(0));
        let right = provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(1));
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(left),
            smallvec::smallvec![Some(left).into(), Some(right).into()],
        );
        let slot = StackEnvironmentSlot::from_u32(3);
        let cleanup = provenance.cleanup_plans.intern([
            CleanupAction::ReleaseAtom(left),
            CleanupAction::ReleaseAtom(right),
            CleanupAction::EndStackLifetime(slot),
        ]);
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        frame.active_cleanup = Some(cleanup).into();
        let consume = provenance
            .declare_aggregate_consume(
                bundle,
                AggregateConsumePlan::ExclusiveStackTransfer { slot },
                &representations,
            )
            .unwrap();
        provenance
            .apply_aggregate_consume(&mut frame, consume)
            .unwrap();
        assert!(
            !provenance.cleanup_plans.entries[frame.active_cleanup.unwrap()]
                .actions
                .contains(&CleanupAction::EndStackLifetime(slot))
        );
    }

    #[test]
    fn aggregate_consume_rejects_parent_and_child_cleanup_overlap() {
        let (representations, callable, pair) = aggregate_representations();
        let mut provenance = OwnershipProvenance::new();
        let left = provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(0));
        let right = provenance.create_owned_atom(callable, OwnershipAtomSource::Parameter(1));
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(left),
            smallvec::smallvec![Some(left).into(), Some(right).into()],
        );
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        let consume = provenance
            .declare_aggregate_consume(
                bundle,
                AggregateConsumePlan::DirectTransfer,
                &representations,
            )
            .unwrap();
        let child = match provenance.aggregate_consumes[consume].results[0].ownership {
            AggregateResultOwnership::Transferred { result_atom, .. } => result_atom,
            _ => unreachable!(),
        };
        frame.active_cleanup = Some(provenance.cleanup_plans.intern([
            CleanupAction::ReleaseAtom(left),
            CleanupAction::ReleaseAtom(right),
            CleanupAction::ReleaseAtom(child),
        ]))
        .into();
        assert_eq!(
            provenance.apply_aggregate_consume(&mut frame, consume),
            Err(ProvenanceError::AggregateChildAlreadyLive {
                aggregate: bundle,
                atom: child,
            })
        );
        assert!(matches!(
            frame.state(left).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
    }

    #[test]
    fn consuming_sum_case_atomically_replaces_only_the_active_obligation() {
        let (representations, callable, pair) = aggregate_representations();
        let mut provenance = OwnershipProvenance::new();
        let parent = provenance.create_owned_atom(pair, OwnershipAtomSource::Parameter(0));
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![ValueId::from_u32(0), ValueId::from_u32(1)],
            pair,
            Some(parent),
            smallvec::smallvec![Some(parent).into(), None.into()],
        );
        let cleanup = provenance
            .cleanup_plans
            .intern([CleanupAction::ReleaseAtom(parent)]);
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        frame.active_cleanup = Some(cleanup).into();
        let consume = provenance
            .declare_sum_consume(
                bundle,
                crate::lir::ids::MaterializedSumLayoutId::from_u32(0),
                crate::lir::inst::SumVariant::Left,
                parent,
                &[callable],
                &representations,
            )
            .unwrap();
        let child = match provenance.sum_consumes[consume].results[0].ownership {
            AggregateResultOwnership::Transferred { result_atom, .. } => result_atom,
            _ => panic!("active callable payload must transfer"),
        };

        provenance.apply_sum_consume(&mut frame, consume).unwrap();

        assert!(matches!(
            frame.state(parent).unwrap(),
            OwnershipAtomState::Consumed {
                site: OwnershipUseSite::SumCase(id)
            } if id == consume
        ));
        assert!(matches!(
            frame.state(child).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
        assert_eq!(
            provenance.cleanup_plans.entries[frame.active_cleanup.unwrap()]
                .actions
                .as_slice(),
            &[CleanupAction::ReleaseAtom(child)]
        );
    }

    #[test]
    fn branch_frames_do_not_mutate_global_atom_state() {
        let mut provenance = OwnershipProvenance::new();
        let atom =
            provenance.create_owned_atom(representation(), OwnershipAtomSource::Parameter(0));
        let frame = OwnershipFrame::from_provenance(&provenance);
        let mut moved_path = frame.clone();
        moved_path
            .consume(atom, OwnershipUseSite::Terminator(BlockId::from_u32(1)))
            .unwrap();

        assert!(matches!(
            moved_path.state(atom).unwrap(),
            OwnershipAtomState::Consumed { .. }
        ));
        assert!(matches!(
            frame.state(atom).unwrap(),
            OwnershipAtomState::Owned { .. }
        ));
        assert!(matches!(
            provenance.atoms[atom].origin,
            OwnershipAtomOrigin::Owned { .. }
        ));
    }

    #[test]
    fn immortal_static_atom_is_canonical_but_representation_neutral() {
        let mut provenance = OwnershipProvenance::new();
        let first = provenance.create_static_atom(representation());
        let second = provenance.create_static_atom(RepresentationId::from_u32(17));

        assert_eq!(first, provenance.immortal_static());
        assert_eq!(first, second);
        assert_eq!(provenance.atoms[first].representation, None);
        assert_eq!(
            provenance.atoms[first].origin,
            OwnershipAtomOrigin::ImmortalStatic
        );
    }

    #[test]
    fn retain_creates_a_distinct_logical_owner_for_the_same_values() {
        let mut provenance = OwnershipProvenance::new();
        let source =
            provenance.create_owned_atom(representation(), OwnershipAtomSource::Parameter(0));
        let values = smallvec::smallvec![ValueId::from_u32(3)];
        let source_bundle =
            provenance.record_bundle(values.clone(), representation(), Some(source));
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        let retained = frame
            .retain(&mut provenance, source, representation())
            .unwrap();
        let retained_bundle = provenance.record_bundle(values, representation(), Some(retained));

        assert_ne!(source, retained);
        assert_eq!(
            provenance.bundles[source_bundle].values,
            provenance.bundles[retained_bundle].values
        );
        assert_ne!(
            provenance.bundles[source_bundle].ownership_atom,
            provenance.bundles[retained_bundle].ownership_atom
        );
    }

    #[test]
    fn consuming_a_root_invalidates_its_borrow_region() {
        let mut provenance = OwnershipProvenance::new();
        let root =
            provenance.create_owned_atom(representation(), OwnershipAtomSource::Parameter(0));
        let borrowed = provenance.create_borrowed_atom(
            representation(),
            BorrowRoot::OwnedAtom(root),
            None,
            BorrowOrigin::EnvironmentField {
                owner_atom: root,
                capture: 1,
                component: 1,
            },
        );
        let OwnershipAtomOrigin::Borrowed { region } = provenance.atoms[borrowed].origin else {
            unreachable!()
        };
        let mut frame = OwnershipFrame::from_provenance(&provenance);
        provenance.validate_borrow_live(region, &frame).unwrap();
        frame
            .consume(root, OwnershipUseSite::Terminator(BlockId::from_u32(2)))
            .unwrap();
        assert_eq!(
            provenance.validate_borrow_live(region, &frame),
            Err(ProvenanceError::DeadBorrow { region, root })
        );
    }

    #[test]
    fn cleanup_plan_identity_includes_action_order() {
        let mut plans = CleanupPlanTable::default();
        let atom0 = OwnershipAtomId::from_u32(0);
        let atom1 = OwnershipAtomId::from_u32(1);
        let first = plans.intern([
            CleanupAction::ReleaseAtom(atom1),
            CleanupAction::ReleaseAtom(atom0),
        ]);
        let same = plans.intern([
            CleanupAction::ReleaseAtom(atom1),
            CleanupAction::ReleaseAtom(atom0),
        ]);
        let reversed = plans.intern([
            CleanupAction::ReleaseAtom(atom0),
            CleanupAction::ReleaseAtom(atom1),
        ]);
        assert_eq!(first, same);
        assert_ne!(first, reversed);
    }

    #[test]
    fn edge_actions_group_deterministically_and_deduplicate() {
        let mut provenance = OwnershipProvenance::new();
        let edge = CfgEdgeId {
            source: BlockId::from_u32(4),
            successor_ordinal: 1,
        };
        let destination = BlockId::from_u32(9);
        let first = EdgeOwnershipAction::PromoteBorrowToOwned {
            source_bundle: ValueBundleId::from_u32(2),
            source_atom: OwnershipAtomId::from_u32(7),
            source_region: BorrowRegionId::from_u32(3),
            result_atom: OwnershipAtomId::from_u32(8),
            destination_parameter: 3,
        };
        let second = EdgeOwnershipAction::MoveOwnedIntoPhi {
            source_atom: OwnershipAtomId::from_u32(8),
            result_phi: OwnershipAtomId::from_u32(12),
            destination_parameter: 3,
        };
        let earlier = EdgeOwnershipAction::MoveOwnedIntoPhi {
            source_atom: OwnershipAtomId::from_u32(5),
            result_phi: OwnershipAtomId::from_u32(11),
            destination_parameter: 1,
        };
        let later_promotion = EdgeOwnershipAction::PromoteBorrowToOwned {
            source_bundle: ValueBundleId::from_u32(6),
            source_atom: OwnershipAtomId::from_u32(13),
            source_region: BorrowRegionId::from_u32(5),
            result_atom: OwnershipAtomId::from_u32(14),
            destination_parameter: 5,
        };

        provenance
            .record_edge_action(edge, destination, second)
            .unwrap();
        provenance
            .record_edge_action(edge, destination, earlier)
            .unwrap();
        provenance
            .record_edge_action(edge, destination, first)
            .unwrap();
        provenance
            .record_edge_action(edge, destination, later_promotion)
            .unwrap();
        provenance
            .record_edge_action(edge, destination, first)
            .unwrap();

        assert_eq!(provenance.edge_plans.len(), 1);
        assert_eq!(
            provenance.edge_plans[0].actions,
            vec![earlier, first, second, later_promotion]
        );
    }

    #[test]
    fn one_semantic_edge_cannot_name_two_destinations() {
        let mut provenance = OwnershipProvenance::new();
        let edge = CfgEdgeId {
            source: BlockId::from_u32(2),
            successor_ordinal: 0,
        };
        let action = EdgeOwnershipAction::MoveOwnedIntoPhi {
            source_atom: OwnershipAtomId::from_u32(3),
            result_phi: OwnershipAtomId::from_u32(4),
            destination_parameter: 1,
        };
        provenance
            .record_edge_action(edge, BlockId::from_u32(5), action)
            .unwrap();

        assert!(matches!(
            provenance.record_edge_action(edge, BlockId::from_u32(6), action),
            Err(ProvenanceError::ConflictingEdgeDestination {
                edge: found,
                existing,
                requested,
            }) if found == edge
                && existing == BlockId::from_u32(5)
                && requested == BlockId::from_u32(6)
        ));
    }
}

type LocalSumBundleIds = std::rc::Rc<[ValueBundleId]>;
type LocalSumPredecessorEdges = std::rc::Rc<[(CfgEdgeId, Box<[ValueId]>)]>;

type LocalSumLineage = Option<(
    crate::lir::ids::MaterializedSumLayoutId,
    crate::lir::inst::SumVariant,
)>;
type LocalSumGroup = Result<
    Option<(
        ValueBundleId,
        crate::lir::ids::MaterializedSumLayoutId,
        crate::lir::inst::SumVariant,
    )>,
    String,
>;

#[derive(Clone, Copy)]
enum LocalSumLineageState {
    /// On the current proof path; reaching it again closes a cycle.
    Active,
    Done(LocalSumLineage),
}

/// One function's proof memo for `local_sum_cleanup_in`. Each atom's lineage
/// and each (tag, atom) group is proved once, and bundles and predecessor
/// edges are indexed once. Active group membership uses dense tag-indexed
/// cells: a same-atom chain proves one atom through distinct tags. Candidate,
/// tuple, selected-component and map costs remain separate from this lookup.
/// A memo serves exactly one immutable function epoch.
#[derive(Default)]
pub(crate) struct LocalSumCleanupMemo {
    function: Option<*const crate::lir::function::LirFunction>,
    lineage: std::collections::HashMap<OwnershipAtomId, LocalSumLineageState>,
    groups: std::collections::HashMap<(ValueId, OwnershipAtomId), LocalSumGroup>,
    bundles: Option<std::collections::HashMap<(OwnershipAtomId, ValueId), LocalSumBundleIds>>,
    /// Each block's incoming edges with their arguments, copied once.
    predecessors: Option<std::collections::HashMap<BlockId, LocalSumPredecessorEdges>>,
    // One byte per value, allocated once in this function's immutable epoch.
    // The header is moved out during recursion and restored without cloning.
    group_active: Vec<std::cell::Cell<bool>>,
    /// Atom expansions, phi and predecessor edges, group proofs and bundles
    /// examined.
    visits: u64,
    #[cfg(test)]
    group_membership_work: u64,
}

impl LocalSumCleanupMemo {
    fn visit(&mut self, count: usize) {
        self.visits = self.visits.saturating_add(count as u64);
    }

    #[cfg(test)]
    pub(crate) fn visits(&self) -> u64 {
        self.visits
    }

    fn bundles_for(
        &mut self,
        p: &OwnershipProvenance,
        atom: OwnershipAtomId,
        tag: ValueId,
    ) -> LocalSumBundleIds {
        if self.bundles.is_none() {
            let mut index = std::collections::HashMap::<_, Vec<_>>::new();
            for (id, bundle) in p.bundles.iter() {
                if let (Some(owner), Some(first)) = (
                    bundle.ownership_atom.expand(),
                    bundle.values.first().copied(),
                ) {
                    index.entry((owner, first)).or_default().push(id);
                }
            }
            self.visit(p.bundles.len());
            self.bundles = Some(
                index
                    .into_iter()
                    .map(|(key, bundles)| (key, LocalSumBundleIds::from(bundles)))
                    .collect(),
            );
        }
        self.bundles
            .as_ref()
            .and_then(|index| index.get(&(atom, tag)))
            .cloned()
            .unwrap_or_default()
    }

    /// Every CFG edge into `block` with its arguments, from one index built per
    /// function: each terminator's successors are enumerated once, and each
    /// edge's arguments are copied once.
    fn predecessors_of(
        &mut self,
        f: &crate::lir::function::LirFunction,
        block: BlockId,
    ) -> LocalSumPredecessorEdges {
        if self.predecessors.is_none() {
            let mut index = std::collections::HashMap::<_, Vec<_>>::new();
            let (mut edges, mut arguments) = (0, 0);
            for (source, data) in f.blocks.iter() {
                let Some(terminator) = &data.terminator else {
                    continue;
                };
                for (ordinal, (target, args)) in local_sum_successors(&terminator.operation)
                    .into_iter()
                    .enumerate()
                {
                    let successor_ordinal =
                        u16::try_from(ordinal).expect("CFG successor ordinal fits u16");
                    let edge = CfgEdgeId {
                        source,
                        successor_ordinal,
                    };
                    index
                        .entry(target)
                        .or_default()
                        .push((edge, Box::<[ValueId]>::from(args)));
                    edges += 1;
                    arguments += args.len();
                }
            }
            self.visit(f.blocks.len() + edges + arguments);
            self.predecessors = Some(
                index
                    .into_iter()
                    .map(|(block, edges)| (block, LocalSumPredecessorEdges::from(edges)))
                    .collect(),
            );
        }
        self.predecessors
            .as_ref()
            .and_then(|index| index.get(&block))
            .cloned()
            .unwrap_or_default()
    }
}

/// Each successor edge's destination and arguments, in successor-ordinal
/// order. Exhaustive: a new terminator must state its edges here.
fn local_sum_successors(terminator: &crate::lir::inst::Terminator) -> Vec<(BlockId, &[ValueId])> {
    use crate::lir::inst::Terminator;
    match terminator {
        Terminator::Jump { target, args } => vec![(*target, args.as_slice())],
        Terminator::Branch {
            then_target,
            then_args,
            else_target,
            else_args,
            ..
        } => vec![
            (*then_target, then_args.as_slice()),
            (*else_target, else_args.as_slice()),
        ],
        Terminator::Switch {
            arms,
            default_target,
            default_args,
            ..
        } => arms
            .iter()
            .map(|arm| (arm.target, arm.args.as_slice()))
            .chain(std::iter::once((*default_target, default_args.as_slice())))
            .collect(),
        Terminator::Return { .. }
        | Terminator::Trap { .. }
        | Terminator::AbortInvalidSumTag { .. }
        | Terminator::Unreachable => Vec::new(),
    }
}

/// The construction lineage of one atom, memoized within one function. An
/// atom met again on the current path is a cycle, refused as before.
pub(crate) fn local_sum_lineage(
    p: &OwnershipProvenance,
    atom: OwnershipAtomId,
    memo: &mut LocalSumCleanupMemo,
) -> LocalSumLineage {
    fn expand(
        p: &OwnershipProvenance,
        atom: OwnershipAtomId,
        memo: &mut LocalSumCleanupMemo,
    ) -> LocalSumLineage {
        match p.atoms.get(atom)?.origin {
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::SumConstruction { layout, variant },
                ..
            } => Some((layout, variant)),
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::OwnershipPhi(phi),
                ..
            } => {
                let incoming = &p.phis.get(phi)?.incoming;
                memo.visit(incoming.len());
                let first = local_sum_lineage(p, incoming.first()?.atom, memo)?;
                incoming
                    .iter()
                    .skip(1)
                    .all(|edge| local_sum_lineage(p, edge.atom, memo) == Some(first))
                    .then_some(first)
            }
            _ => None,
        }
    }
    match memo.lineage.get(&atom) {
        Some(LocalSumLineageState::Done(answer)) => return *answer,
        Some(LocalSumLineageState::Active) => return None,
        None => {}
    }
    memo.visit(1);
    memo.lineage.insert(atom, LocalSumLineageState::Active);
    let answer = expand(p, atom, memo);
    memo.lineage
        .insert(atom, LocalSumLineageState::Done(answer));
    answer
}

/// Resolve a local sum parent's complete SSA group with a fresh memo.
#[cfg(test)]
pub(crate) fn local_sum_cleanup(
    module: &crate::lir::module::LirModule,
    function: &crate::lir::function::LirFunction,
    tag: ValueId,
    atom: OwnershipAtomId,
) -> LocalSumGroup {
    local_sum_cleanup_in(
        module,
        function,
        tag,
        atom,
        &mut LocalSumCleanupMemo::default(),
    )
}

/// Resolve a local sum parent's complete SSA group. Only construction lineage
/// and correlated same-variant phis supply this authority, never tag shape.
/// Callers share one memo across every tag of one function.
pub(crate) fn local_sum_cleanup_in(
    module: &crate::lir::module::LirModule,
    function: &crate::lir::function::LirFunction,
    tag: ValueId,
    atom: OwnershipAtomId,
    memo: &mut LocalSumCleanupMemo,
) -> LocalSumGroup {
    use crate::lir::function::ValueDefinition;
    use crate::lir::inst::{Instruction, Terminator};
    // G107-F01: `group` and `prove` run on an explicit heap stack, not by native
    // recursion, so the depth of a chain of predecessor groups no longer grows
    // the host stack; `local_sum_lineage`'s owned-phi recursion is unchanged. A
    // proof frame suspends exactly where the recursive form called `group` for a
    // predecessor, and resumes with that group's answer: every result, memo
    // insert and error is the recursive form's, in its order, and so are the
    // diagnostic `visits` and `group_membership_work` counts, which fund nothing.
    struct Frame {
        tag: ValueId,
        atom: OwnershipAtomId,
        id: ValueBundleId,
        layout: crate::lir::ids::MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
        edges: Edges,
        /// The predecessor edge being proved, and its group components.
        next: usize,
        values: Vec<ValueId>,
    }
    /// The predecessor edges one proof walks, in the recursive form's order.
    enum Edges {
        /// D30-OST1's same-atom branch: each bundle value's lane in the block,
        /// and every incoming edge's arguments.
        SameAtom {
            lanes: Vec<Option<usize>>,
            edges: LocalSumPredecessorEdges,
        },
        /// An owned phi's incoming edges, at the group's parameter indices.
        Phi {
            block: BlockId,
            phi: OwnershipPhiId,
            indices: Vec<usize>,
        },
    }
    enum Step {
        /// The proof is complete.
        Done(
            Option<(
                ValueBundleId,
                crate::lir::ids::MaterializedSumLayoutId,
                crate::lir::inst::SumVariant,
            )>,
        ),
        /// Prove this `(tag, atom)` group, then resume the frame with it.
        Call(Frame, (ValueId, OwnershipAtomId)),
    }
    struct ActiveEntry<'a>(&'a std::cell::Cell<bool>);
    impl Drop for ActiveEntry<'_> {
        fn drop(&mut self) {
            self.0.set(false);
        }
    }
    fn outside(f: &crate::lir::function::LirFunction, value: ValueId) -> &'static str {
        if matches!(
            f.values[value].definition,
            ValueDefinition::BlockParameter { .. }
        ) {
            "same-atom sum group crosses blocks"
        } else {
            "same-atom sum payload is not a block parameter"
        }
    }
    fn group(
        module: &crate::lir::module::LirModule,
        f: &crate::lir::function::LirFunction,
        tag: ValueId,
        atom: OwnershipAtomId,
        active: &[std::cell::Cell<bool>],
        memo: &mut LocalSumCleanupMemo,
    ) -> LocalSumGroup {
        let mut stack = Vec::<Frame>::new();
        let mut call = (tag, atom);
        'call: loop {
            let mut answer = if let Some(known) = memo.groups.get(&call) {
                known.clone()
            } else {
                memo.visit(1);
                let answer = match start(module, f, call.0, call.1, active, memo) {
                    Ok(Step::Call(frame, next)) => {
                        stack.push(frame);
                        call = next;
                        continue 'call;
                    }
                    Ok(Step::Done(proved)) => Ok(proved),
                    Err(error) => Err(error),
                };
                memo.groups.insert(call, answer.clone());
                answer
            };
            // Deliver the answer to the suspended proofs until one calls again.
            while let Some(frame) = stack.pop() {
                let key = (frame.tag, frame.atom);
                let cell = &active[frame.tag.as_u32() as usize];
                answer = match advance(f, frame, Some(answer)) {
                    Ok(Step::Call(frame, next)) => {
                        stack.push(frame);
                        call = next;
                        continue 'call;
                    }
                    Ok(Step::Done(proved)) => Ok(proved),
                    Err(error) => Err(error),
                };
                cell.set(false);
                memo.groups.insert(key, answer.clone());
            }
            return answer;
        }
    }
    /// The recursive `prove` up to its first predecessor `group` call.
    fn start(
        module: &crate::lir::module::LirModule,
        f: &crate::lir::function::LirFunction,
        tag: ValueId,
        atom: OwnershipAtomId,
        active: &[std::cell::Cell<bool>],
        memo: &mut LocalSumCleanupMemo,
    ) -> Result<Step, String> {
        let p = &f.ownership_provenance;
        let Some((layout, variant)) = local_sum_lineage(p, atom, memo) else {
            return Err("CG047UnsupportedLocalSumLineage: missing, cyclic, mixed-variant or non-construction ownership lineage".into());
        };
        let cell = active
            .get(tag.as_u32() as usize)
            .ok_or("local sum cleanup tag is absent")?;
        #[cfg(test)]
        {
            memo.group_membership_work += 1;
        }
        if cell.get() {
            return Err("cyclic local sum cleanup group".into());
        }
        cell.set(true);
        let active_entry = ActiveEntry(cell);
        let schema = module
            .materialized_sum_layouts
            .get(layout)
            .ok_or("local sum cleanup layout missing")?;
        let candidates = memo.bundles_for(p, atom, tag);
        memo.visit(candidates.len());
        let mut matches = candidates
            .iter()
            .map(|id| (*id, &p.bundles[*id]))
            .filter(|(_, b)| b.values.first() == Some(&tag));
        let (id, bundle) = matches
            .next()
            .ok_or("local sum cleanup lacks exact complete bundle")?;
        if bundle.representation != schema.representation
            || matches.any(|(_, b)| b != bundle)
            || bundle.values.len() != schema.variant_regions[1].component_range.end
        {
            return Err("local sum cleanup bundle/schema ambiguity".into());
        }
        if p.atoms[atom].representation != Some(schema.representation)
            || f.values[tag].ownership_atom.expand() != Some(atom)
            || !matches!(
                f.values[tag].ownership,
                crate::lir::function::ValueOwnership::Owned { .. }
            )
        {
            return Err("CG047LocalSumIdentity: tag/atom/representation differ".into());
        }
        // This local release admits ordinary environment leaves only. Private
        // sequence/task owners and physical dictionary/capture profiles retain
        // their separate admission/precharge gates; they cannot fall back to a
        // generic release of the scalar tag.
        let region = &schema.variant_regions[variant.ordinal()];
        let mut selected = Vec::new();
        for component in &region.owned_components {
            if selected.contains(component) {
                return Err("CG047LocalSumIdentity: duplicate selected component identity".into());
            }
            selected.push(*component);
            let index = region
                .component_range
                .start
                .checked_add(usize::from(*component))
                .ok_or("CG047LocalSumIdentity: selected component overflow")?;
            let value = bundle
                .values
                .get(index)
                .and_then(|value| f.values.get(*value))
                .ok_or("CG047LocalSumIdentity: selected component absent")?;
            let representation = module
                .representations
                .entries
                .get(value.representation)
                .ok_or("CG047LocalSumIdentity: selected representation absent")?;
            if value.lir_type != crate::lir::types::LirType::EnvironmentRef
                || representation.kind.is_p0_i64_sequence()
                || module.private_p0_s1.is_some()
            {
                return Err("CG047UnsupportedLocalSumManagedKind: only ordinary environment leaves are supported".into());
            }
        }
        let edges = match p.atoms[atom].origin {
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::SumConstruction { .. },
                ..
            } => {
                // D30-OST1's same-atom edge: a lane-0 block parameter carries
                // the construction atom only when every predecessor edge
                // passes, at the group's indices, a group proved for that same
                // atom, layout, variant and tuple. One atom, one custody group.
                // A block with several such predecessors (a same-atom diamond)
                // is the decided shape too: same-atom transfer on each edge,
                // not an owned-phi join. Joins of different atoms stay refused.
                // N1 (i-A)'s Case targets pass the tag and their arm's lanes
                // as parameters and keep every other lane as the predecessor's
                // own value: such a lane must be that same value in every
                // predecessor's group, and no edge into the block may pass it.
                if let ValueDefinition::BlockParameter { block, .. } = f.values[tag].definition {
                    // An entry parameter receives the caller's value, not a
                    // CFG edge, whatever edges also reach the entry block.
                    if f.entry_block == Some(block) {
                        return Err("same-atom sum tag is an entry parameter".into());
                    }
                    let lanes = bundle
                        .values
                        .iter()
                        .map(|value| match f.values[*value].definition {
                            ValueDefinition::BlockParameter {
                                block: candidate,
                                index,
                            } if candidate == block => Some(usize::from(index)),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    let edges = memo.predecessors_of(f, block);
                    if edges.is_empty() {
                        return Err("same-atom sum tag has no predecessor".into());
                    }
                    memo.visit(
                        edges.len() + edges.iter().map(|(_, args)| args.len()).sum::<usize>(),
                    );
                    Edges::SameAtom { lanes, edges }
                } else {
                    let ValueDefinition::InstructionResult {
                        instruction,
                        index: 0,
                    } = f.values[tag].definition
                    else {
                        return Err(
                            "local sum construction tag lacks exact instruction origin".into()
                        );
                    };
                    let data = &f.instructions[instruction];
                    if data.operation
                        != (Instruction::ConstructSum {
                            layout,
                            variant,
                            payload: match &data.operation {
                                Instruction::ConstructSum { payload, .. } => payload.clone(),
                                _ => return Err("local sum origin is not ConstructSum".into()),
                            },
                        })
                        || data.results.as_slice() != bundle.values.as_slice()
                    {
                        return Err("local sum construction group differs from origin".into());
                    }
                    return Ok(Step::Done(Some((id, layout, variant))));
                }
            }
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::OwnershipPhi(phi),
                ..
            } => {
                let ValueDefinition::BlockParameter { block, .. } = f.values[tag].definition else {
                    return Err("sum phi tag is not a block parameter".into());
                };
                let mut indices = Vec::new();
                for value in &bundle.values {
                    let ValueDefinition::BlockParameter {
                        block: candidate,
                        index,
                    } = f.values[*value].definition
                    else {
                        return Err("sum phi payload is not a block parameter".into());
                    };
                    if candidate != block {
                        return Err("sum phi group crosses blocks".into());
                    }
                    indices.push(usize::from(index));
                }
                Edges::Phi {
                    block,
                    phi,
                    indices,
                }
            }
            _ => unreachable!(),
        };
        let frame = Frame {
            tag,
            atom,
            id,
            layout,
            variant,
            edges,
            next: 0,
            values: Vec::new(),
        };
        let step = advance(f, frame, None)?;
        if matches!(step, Step::Call(..)) {
            // The suspended frame keeps its group active until it resumes.
            std::mem::forget(active_entry);
        }
        Ok(step)
    }
    /// Check a resumed edge's predecessor `group` answer as the recursive form
    /// did, then ask for the next edge's predecessor group, or finish.
    fn advance(
        f: &crate::lir::function::LirFunction,
        mut frame: Frame,
        answer: Option<LocalSumGroup>,
    ) -> Result<Step, String> {
        let p = &f.ownership_provenance;
        if let Some(answer) = answer {
            let same_atom = matches!(frame.edges, Edges::SameAtom { .. });
            let Some((other, other_layout, other_variant)) = answer? else {
                return Err(if same_atom {
                    "same-atom sum predecessor lacks local construction lineage"
                } else {
                    "sum phi predecessor lacks local construction lineage"
                }
                .into());
            };
            match &frame.edges {
                Edges::SameAtom { lanes, .. } => {
                    let expected = &p.bundles[other].values;
                    if other_layout != frame.layout
                        || other_variant != frame.variant
                        || expected.len() != frame.values.len()
                    {
                        return Err("same-atom sum tag/payload correlation differs".into());
                    }
                    for ((value, lane), wanted) in frame.values.iter().zip(lanes).zip(expected) {
                        if value != wanted {
                            return Err(match lane {
                                Some(_) => "same-atom sum tag/payload correlation differs",
                                None => outside(f, *value),
                            }
                            .into());
                        }
                    }
                }
                Edges::Phi { .. } => {
                    if other_layout != frame.layout
                        || other_variant != frame.variant
                        || p.bundles[other].values.as_slice() != frame.values.as_slice()
                    {
                        return Err("sum phi tag/payload correlation differs".into());
                    }
                }
            }
            frame.next += 1;
        }
        let done = Step::Done(Some((frame.id, frame.layout, frame.variant)));
        let (values, atom) = match &frame.edges {
            Edges::SameAtom { lanes, edges } => {
                let Some((_, args)) = edges.get(frame.next) else {
                    return Ok(done);
                };
                let values = p.bundles[frame.id]
                    .values
                    .iter()
                    .zip(lanes)
                    .map(|(value, lane)| match lane {
                        Some(i) => args
                            .get(*i)
                            .copied()
                            .ok_or("same-atom sum edge lacks a group component"),
                        None if args.contains(value) => Err(outside(f, *value)),
                        None => Ok(*value),
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                (values, frame.atom)
            }
            Edges::Phi {
                block,
                phi,
                indices,
            } => {
                let Some(incoming) = p.phis[*phi].incoming.get(frame.next) else {
                    return Ok(done);
                };
                let terminal = &f.blocks[incoming.edge.source]
                    .terminator
                    .as_ref()
                    .ok_or("sum phi predecessor missing terminal")?
                    .operation;
                let (target, args) = match terminal {
                    Terminator::Jump { target, args } if incoming.edge.successor_ordinal == 0 => {
                        (*target, args.as_slice())
                    }
                    Terminator::Branch {
                        then_target,
                        then_args,
                        ..
                    } if incoming.edge.successor_ordinal == 0 => {
                        (*then_target, then_args.as_slice())
                    }
                    Terminator::Branch {
                        else_target,
                        else_args,
                        ..
                    } if incoming.edge.successor_ordinal == 1 => {
                        (*else_target, else_args.as_slice())
                    }
                    Terminator::Switch {
                        arms,
                        default_target,
                        default_args,
                        ..
                    } => {
                        if let Some(arm) = arms.get(usize::from(incoming.edge.successor_ordinal)) {
                            (arm.target, arm.args.as_slice())
                        } else if usize::from(incoming.edge.successor_ordinal) == arms.len() {
                            (*default_target, default_args.as_slice())
                        } else {
                            return Err("sum phi successor ordinal invalid".into());
                        }
                    }
                    _ => return Err("sum phi edge is not an exact successor".into()),
                };
                if target != *block {
                    return Err("sum phi edge has wrong destination".into());
                }
                let values = indices
                    .iter()
                    .map(|i| {
                        args.get(*i)
                            .copied()
                            .ok_or("sum phi edge lacks a group component")
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                (values, incoming.atom)
            }
        };
        let call = (values[0], atom);
        frame.values = values;
        Ok(Step::Call(frame, call))
    }
    let owner = function as *const crate::lir::function::LirFunction;
    if *memo.function.get_or_insert(owner) != owner {
        return Err("local sum cleanup memo serves exactly one function".into());
    }
    let mut active = std::mem::take(&mut memo.group_active);
    active.resize_with(function.values.len(), || std::cell::Cell::new(false));
    let answer = group(module, function, tag, atom, &active, memo);
    memo.group_active = active;
    answer
}

mod same_variant_sum_phi;
pub(crate) use same_variant_sum_phi::validate_same_variant_sum_phis;

#[cfg(test)]
mod cg047_r1_tests;

#[cfg(test)]
mod cg058_r2_tests;

#[cfg(test)]
#[path = "provenance/cg044_f02_order_tests.rs"]
mod cg044_f02_order_tests;

#[cfg(test)]
mod cg047_r3_tests;
