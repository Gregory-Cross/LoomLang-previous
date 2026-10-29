//! CP006-F01 and CP006-F02 regressions for the heap-vector pilot.
//!
//! F01: a prepared drop or promotion installs a successor cloned at
//! preparation, so execution must refuse it when the frame changed since.
//! F02: a commit record or borrowed projection is re-derived, not trusted.

use super::*;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::{VectorElementEvidence, derive_vector_element_layout};
use crate::lir::ids::ValueId;
use crate::lir::provenance::OwnershipAtomSource;
use crate::pcg::ids::CallableEntrySignatureId;
use crate::structure_graph::{ConcreteStructure, StructureGraph};
use smallvec::smallvec;

struct Callable {
    target: SelectedTarget,
    representations: RepresentationTable,
    representation: RepresentationId,
    layout: VectorElementLayout,
    plan: VectorElementOwnershipPlan,
}

fn callable() -> Callable {
    let target = SelectedTarget::bootstrap_host();
    let mut structures = StructureGraph::new();
    let semantic_structure = structures.nodes.push(ConcreteStructure::Closure);
    let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
    let representation = representations
        .push_callable(CallableEntrySignatureId::from_u32(0), target.layout())
        .unwrap();
    let layout = derive_vector_element_layout(
        semantic_structure,
        representation,
        &structures,
        &representations,
        &target,
        VectorElementEvidence::Static,
    )
    .unwrap();
    let plan = derive_vector_element_ownership_plan(&layout, &representations).unwrap();
    Callable {
        target,
        representations,
        representation,
        layout,
        plan,
    }
}

/// One owned callable source per element, bound to its own value bundle.
fn element_sources(
    c: &Callable,
    provenance: &mut OwnershipProvenance,
    destination: u32,
    length: u32,
    first_value: u32,
) -> (Vec<PrepareVectorElementCommit>, Vec<OwnershipAtomId>) {
    let mut requests = Vec::new();
    let mut atoms = Vec::new();
    for index in 0..length {
        let atom = provenance.create_owned_atom(
            c.representation,
            OwnershipAtomSource::Parameter((destination * 8 + index) as u16),
        );
        let bundle = provenance.record_bundle_with_field_atoms(
            smallvec![
                ValueId::from_u32(first_value + index * 2),
                ValueId::from_u32(first_value + index * 2 + 1)
            ],
            c.representation,
            Some(atom),
            smallvec![None.into(), Some(atom).into()],
        );
        atoms.push(atom);
        requests.push(PrepareVectorElementCommit {
            destination: RawTraversalDestinationId(destination),
            expected_index: index,
            source_bundle: bundle,
            source_atoms: Box::new([atom]),
            source_layout: c.layout.stable_fingerprint,
        });
    }
    (requests, atoms)
}

fn allocate_construction(
    c: &Callable,
    destination: u32,
    descriptor: u32,
    length: u32,
) -> ManagedVectorConstruction {
    ManagedVectorConstruction::allocate(
        TraversalDescriptor {
            id: TraversalDescriptorId(descriptor),
            physical_component_count: c.layout.components.len() as u16,
            permits_borrowed_elements: false,
        },
        RawTraversalDestinationId(destination),
        u64::from(length),
        true,
        u64::MAX,
        RawInitializationDebugPolicy::Uninitialized,
        &c.layout,
        &c.plan,
        c.target.layout(),
    )
    .unwrap()
}

/// Commits every element through the prepared token and publishes the vector.
fn construct_and_publish(
    c: &Callable,
    provenance: &mut OwnershipProvenance,
    frame: &mut OwnershipFrame,
    destination: u32,
    descriptor: u32,
    requests: &[PrepareVectorElementCommit],
) -> ManagedVectorConstruction {
    let mut construction = allocate_construction(c, destination, descriptor, requests.len() as u32);
    for request in requests {
        let prepared = construction
            .prepare_element(request.clone(), &c.layout, &c.plan, provenance, frame)
            .unwrap();
        construction
            .commit_element(prepared.commit(), &c.layout, &c.plan, provenance, frame)
            .unwrap();
    }
    let proof = construction
        .prepare_publication(TraversalDescriptorId(descriptor), &c.layout, &c.plan)
        .unwrap();
    construction.publish(proof).unwrap();
    construction
}

fn owned_root(
    c: &Callable,
    provenance: &mut OwnershipProvenance,
    frame: &mut OwnershipFrame,
) -> OwnershipAtomId {
    let owner = provenance.create_owned_atom(c.representation, OwnershipAtomSource::CallResult);
    let OwnershipAtomOrigin::Owned { token, .. } = provenance.atoms[owner].origin else {
        unreachable!()
    };
    frame.states[owner] = Some(OwnershipAtomState::Owned { token });
    owner
}

struct TwoVectors {
    c: Callable,
    provenance: OwnershipProvenance,
    frame: OwnershipFrame,
    v: PublishedManagedVector,
    w: PublishedManagedVector,
}

/// Two published one-element vectors V and W sharing one provenance and frame.
fn two_vectors() -> TwoVectors {
    let c = callable();
    let mut provenance = OwnershipProvenance::new();
    let (v_requests, v_atoms) = element_sources(&c, &mut provenance, 17, 1, 0);
    let (w_requests, w_atoms) = element_sources(&c, &mut provenance, 18, 1, 100);
    let mut frame = OwnershipFrame::from_provenance(&provenance);
    frame.active_cleanup = Some(
        provenance.cleanup_plans.intern(
            v_atoms
                .iter()
                .chain(&w_atoms)
                .copied()
                .map(CleanupAction::ReleaseAtom),
        ),
    )
    .into();
    let v_construction =
        construct_and_publish(&c, &mut provenance, &mut frame, 17, 41, &v_requests);
    let w_construction =
        construct_and_publish(&c, &mut provenance, &mut frame, 18, 42, &w_requests);
    let v_owner = owned_root(&c, &mut provenance, &mut frame);
    let w_owner = owned_root(&c, &mut provenance, &mut frame);
    frame.active_cleanup = Some(provenance.cleanup_plans.intern([
        CleanupAction::ReleaseAtom(v_owner),
        CleanupAction::ReleaseAtom(w_owner),
    ]))
    .into();
    let v = v_construction
        .into_published_managed_vector(
            v_owner,
            Box::new([0x1000]),
            Box::new([0x2000]),
            &c.layout,
            &c.plan,
            c.target.layout(),
        )
        .unwrap();
    let w = w_construction
        .into_published_managed_vector(
            w_owner,
            Box::new([0x3000]),
            Box::new([0x4000]),
            &c.layout,
            &c.plan,
            c.target.layout(),
        )
        .unwrap();
    TwoVectors {
        c,
        provenance,
        frame,
        v,
        w,
    }
}

fn borrow(
    c: &Callable,
    vector: &mut PublishedManagedVector,
    provenance: &mut OwnershipProvenance,
    frame: &mut OwnershipFrame,
) -> BorrowedVectorElementProjection {
    vector
        .borrow_callable_element(
            0,
            &c.layout,
            &c.plan,
            &c.representations,
            c.target.layout(),
            provenance,
            frame,
        )
        .unwrap()
}

fn prepare_drop(
    c: &Callable,
    vector: &mut PublishedManagedVector,
    provenance: &mut OwnershipProvenance,
    frame: &OwnershipFrame,
) -> Result<PreparedPublishedVectorDrop, PublishedVectorDropError> {
    vector.prepare_drop(
        VectorRootAccess::UniqueOwned,
        &c.layout,
        &c.plan,
        c.target.layout(),
        provenance,
        frame,
    )
}

fn drop_now(
    c: &Callable,
    vector: &mut PublishedManagedVector,
    provenance: &mut OwnershipProvenance,
    frame: &mut OwnershipFrame,
) {
    let prepared = prepare_drop(c, vector, provenance, frame).unwrap();
    vector.execute_drop(prepared, provenance, frame).unwrap();
    vector.validate_destroyed_state(provenance, frame).unwrap();
}

#[test]
fn cp006_f01_drop_refused_after_interleaved_borrow_end() {
    let mut f = two_vectors();
    let b = borrow(&f.c, &mut f.w, &mut f.provenance, &mut f.frame);
    let prepared = prepare_drop(&f.c, &mut f.v, &mut f.provenance, &f.frame).unwrap();
    f.w.end_borrowed_callable(&b, &f.provenance, &mut f.frame)
        .unwrap();
    assert_eq!(
        f.v.execute_drop(prepared, &f.provenance, &mut f.frame),
        Err(PublishedVectorDropError::StalePreparedDrop),
        "the prepared drop must not reinstall the frame from before W's borrow ended"
    );
    assert_eq!(f.v.state(), PublishedVectorDropState::Published);
    assert!(
        f.w.use_borrowed_callable(&b, &f.provenance, &f.frame)
            .is_err()
    );
    drop_now(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
    drop_now(&f.c, &mut f.w, &mut f.provenance, &mut f.frame);
}

#[test]
fn cp006_f01_drop_refused_after_interleaved_borrow_start() {
    let mut f = two_vectors();
    let prepared = prepare_drop(&f.c, &mut f.v, &mut f.provenance, &f.frame).unwrap();
    let b2 = borrow(&f.c, &mut f.w, &mut f.provenance, &mut f.frame);
    assert_eq!(
        f.v.execute_drop(prepared, &f.provenance, &mut f.frame),
        Err(PublishedVectorDropError::StalePreparedDrop),
        "the prepared drop must not erase W's borrow that started after preparation"
    );
    assert_eq!(f.v.state(), PublishedVectorDropState::Published);
    assert!(matches!(
        prepare_drop(&f.c, &mut f.w, &mut f.provenance, &f.frame),
        Err(PublishedVectorDropError::LiveInteriorBorrow)
    ));
    f.w.end_borrowed_callable(&b2, &f.provenance, &mut f.frame)
        .unwrap();
    drop_now(&f.c, &mut f.w, &mut f.provenance, &mut f.frame);
    drop_now(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
}

#[test]
fn cp006_f01_promotion_refused_after_interleaved_borrow_end() {
    let mut f = two_vectors();
    let b = borrow(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
    let other = borrow(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
    let prepared =
        f.v.prepare_borrowed_callable_promotion(&b, &f.c.layout, &f.provenance, &f.frame)
            .unwrap();
    f.v.end_borrowed_callable(&other, &f.provenance, &mut f.frame)
        .unwrap();
    assert_eq!(
        f.v.promote_borrowed_callable(prepared, &mut f.provenance, &mut f.frame),
        Err(BorrowedCallablePromotionError::StalePromotionToken),
        "the prepared promotion must not reinstall the frame from before the other borrow ended"
    );
    assert!(
        f.v.use_borrowed_callable(&other, &f.provenance, &f.frame)
            .is_err()
    );
    let prepared =
        f.v.prepare_borrowed_callable_promotion(&b, &f.c.layout, &f.provenance, &f.frame)
            .unwrap();
    assert!(
        f.v.promote_borrowed_callable(prepared, &mut f.provenance, &mut f.frame)
            .is_ok()
    );
}

#[test]
fn cp006_f01_uninterleaved_drop_and_promotion_still_succeed() {
    let mut f = two_vectors();
    let b = borrow(&f.c, &mut f.w, &mut f.provenance, &mut f.frame);
    let prepared =
        f.w.prepare_borrowed_callable_promotion(&b, &f.c.layout, &f.provenance, &f.frame)
            .unwrap();
    let promoted =
        f.w.promote_borrowed_callable(prepared, &mut f.provenance, &mut f.frame)
            .unwrap();
    // Field access keeps this control compiling on the parent tree as well.
    assert!(matches!(
        f.frame.state(promoted.owned_environment_atom),
        Ok(OwnershipAtomState::Owned { .. })
    ));
    drop_now(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
    assert!(
        f.w.use_borrowed_callable(&b, &f.provenance, &f.frame)
            .is_ok()
    );
    assert_eq!(f.w.state(), PublishedVectorDropState::Published);
}

fn one_construction_with_extra_atom() -> (
    Callable,
    OwnershipProvenance,
    OwnershipFrame,
    ManagedVectorConstruction,
    PrepareVectorElementCommit,
    OwnershipAtomId,
    OwnershipAtomId,
) {
    let c = callable();
    let mut provenance = OwnershipProvenance::new();
    let (requests, atoms) = element_sources(&c, &mut provenance, 17, 1, 0);
    let unrelated =
        provenance.create_owned_atom(c.representation, OwnershipAtomSource::Parameter(99));
    let mut frame = OwnershipFrame::from_provenance(&provenance);
    frame.active_cleanup = Some(provenance.cleanup_plans.intern([
        CleanupAction::ReleaseAtom(atoms[0]),
        CleanupAction::ReleaseAtom(unrelated),
    ]))
    .into();
    let construction = allocate_construction(&c, 17, 41, 1);
    let request = requests[0].clone();
    (
        c,
        provenance,
        frame,
        construction,
        request,
        atoms[0],
        unrelated,
    )
}

#[test]
fn cp006_f02_commit_with_retargeted_source_atom_is_refused() {
    let (c, mut provenance, mut frame, mut construction, request, source, unrelated) =
        one_construction_with_extra_atom();
    let prepared = construction
        .prepare_element(request, &c.layout, &c.plan, &provenance, &frame)
        .unwrap();
    let mut commit = prepared.commit();
    commit.source_atoms = Box::new([unrelated]);
    let states_before = frame.states.clone();
    let cleanup_before = frame.active_cleanup;
    assert_eq!(
        construction.commit_element(commit, &c.layout, &c.plan, &mut provenance, &mut frame),
        Err(ManagedVectorConstructionError::Preparation(
            PrepareVectorElementCommitError::SourceOwnershipShapeMismatch
        )),
        "a commit naming another owned atom must not consume it"
    );
    assert_eq!(frame.states, states_before);
    assert_eq!(frame.active_cleanup, cleanup_before);
    assert!(matches!(
        frame.state(source),
        Ok(OwnershipAtomState::Owned { .. })
    ));
    assert!(matches!(
        frame.state(unrelated),
        Ok(OwnershipAtomState::Owned { .. })
    ));
    assert_eq!(construction.initialized_prefix(), 0);
}

#[test]
fn cp006_f02_commit_with_retargeted_store_value_is_refused() {
    let (c, mut provenance, mut frame, mut construction, request, source, _) =
        one_construction_with_extra_atom();
    let prepared = construction
        .prepare_element(request, &c.layout, &c.plan, &provenance, &frame)
        .unwrap();
    let mut commit = prepared.commit();
    let ManagedVectorCommitStep::Store(store) = &mut commit.region.steps[0] else {
        unreachable!()
    };
    store.source_value = ValueId::from_u32(777);
    assert_eq!(
        construction.commit_element(commit, &c.layout, &c.plan, &mut provenance, &mut frame),
        Err(ManagedVectorConstructionError::Preparation(
            PrepareVectorElementCommitError::SourceRepresentationMismatch
        )),
        "a commit storing another bundle's value must be refused"
    );
    assert!(matches!(
        frame.state(source),
        Ok(OwnershipAtomState::Owned { .. })
    ));
    assert_eq!(construction.initialized_prefix(), 0);
}

#[test]
fn cp006_f02_projection_retargeted_at_another_vector_is_refused() {
    let mut f = two_vectors();
    let on_v = borrow(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
    let on_w = borrow(&f.c, &mut f.w, &mut f.provenance, &mut f.frame);
    let mut forged = on_v.clone();
    forged.borrowed_environment_atom = on_w.borrowed_environment_atom;
    forged.borrow_region = on_w.borrow_region;
    assert_eq!(
        f.v.end_borrowed_callable(&forged, &f.provenance, &mut f.frame),
        Err(ManagedVectorGetError::StaleBorrowedVectorProjection),
        "V must not end W's live borrow through a forged projection"
    );
    assert!(
        f.w.use_borrowed_callable(&on_w, &f.provenance, &f.frame)
            .is_ok()
    );
    assert!(matches!(
        prepare_drop(&f.c, &mut f.w, &mut f.provenance, &f.frame),
        Err(PublishedVectorDropError::LiveInteriorBorrow)
    ));
}

#[test]
fn cp006_f02_projection_with_altered_bits_is_refused() {
    let mut f = two_vectors();
    let on_v = borrow(&f.c, &mut f.v, &mut f.provenance, &mut f.frame);
    let mut forged = on_v.clone();
    forged.environment_ref_bits ^= 0x10;
    assert_eq!(
        f.v.use_borrowed_callable(&forged, &f.provenance, &f.frame),
        Err(ManagedVectorGetError::StaleBorrowedVectorProjection),
        "a projection must carry the element's stored bits"
    );
    assert_eq!(
        f.v.use_borrowed_callable(&on_v, &f.provenance, &f.frame),
        Ok((0x1000, 0x2000))
    );
}
