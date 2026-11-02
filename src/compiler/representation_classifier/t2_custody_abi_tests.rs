//! SOURCE / PROPOSED: T2's checked custody ABI (R1). Positive and negative
//! controls over classifier-produced ABIs, and over legal BorrowableReference
//! views with regenerated descriptors; no custody is issued, bound or admitted.
use super::managed_sum_p1_capture_tests::{Shape, borrowed_fixture, fixture, sum};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::managed_group_transaction::{
    CheckedCustodyOwnership, CheckedRoots, CustodyAbiCheck, CustodyAbiError, CustodyProfileVersion,
    CustodyRequirement, CustodyRoots, UnsupportedCustody, check_custody_abi,
};
use crate::lir::module::{LirModule, sum_group_descriptors};
use crate::lir::types::{
    AbiCustodyBorrowSource, AbiCustodyGroup, AbiCustodyOwnership, AbiCustodyProfile,
    AbiParameterRole, AbiSignature, BorrowSource, ParameterOwnership, ResultOwnership,
    SumGroupBoundary,
};
use crate::pcg::ids::{CallableEntrySignatureId, SemanticObjectId};

use AbiCustodyBorrowSource::ParameterGroup;
use AbiCustodyOwnership::{BorrowedFrom, Consumed, Produced};
use CustodyRequirement::{Optional, Required};

struct Fixture {
    module: LirModule,
    abi: AbiSignature,
    roots: (SemanticObjectId, SemanticObjectId),
    protocol: CallableEntrySignatureId,
}

// SOURCE: managed_sum_p1_tests::group_module's construction, without
// resolving the callable protocol, so one test can resolve a profiled ABI.
fn setup(value: Shape, hidden: bool, borrowed: bool) -> Fixture {
    let (classified, definition) = if borrowed {
        borrowed_fixture(value).unwrap()
    } else {
        fixture(value, false, hidden).unwrap()
    };
    let mut module = LirModule::with_selected_target(classified.selected_target().clone());
    module.representations = classified.representations().clone();
    module.callable_signatures = classified.module().callable_signatures.clone();
    module.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let protocol = module.callable_signatures.by_definition[definition].unwrap();
    let entry = module.callable_signatures.semantic(protocol).unwrap();
    let roots = (entry.domain, entry.codomain);
    let abi = classified.function_abis()[definition]
        .as_ref()
        .unwrap()
        .clone();
    assert!(abi.custody_profile.is_none());
    assert_eq!(abi.sum_groups.len(), 2);
    assert_eq!(abi.sum_groups[0].boundary, SumGroupBoundary::Parameter);
    assert_eq!(abi.sum_groups[1].boundary, SumGroupBoundary::Result);
    Fixture {
        module,
        abi,
        roots,
        protocol,
    }
}

fn shape(value: Shape) -> Fixture {
    setup(value, false, false)
}

fn f_i64() -> Fixture {
    shape(sum(Shape::F, Shape::I64))
}

/// SOURCE: the same reconstruction `validate_sum_group_roots` performs, so a
/// changed lane representation gets the ordinary descriptors, never a copy.
fn regenerate(f: &mut Fixture) {
    let hidden = usize::from(
        f.abi
            .params
            .first()
            .is_some_and(|p| p.role == AbiParameterRole::HiddenEnvironment),
    );
    let params = f
        .abi
        .params
        .iter()
        .map(|p| (p.ty, p.representation))
        .collect::<Vec<_>>();
    let results = f
        .abi
        .returns
        .iter()
        .map(|r| (r.ty, r.representation))
        .collect::<Vec<_>>();
    let module = &f.module;
    let layout_for = |object| {
        module
            .sum_layout_by_semantic
            .get(object)
            .copied()
            .flatten()
            .and_then(|id| module.materialized_sum_layouts.get(id))
    };
    let mut groups = sum_group_descriptors(
        f.roots.0,
        SumGroupBoundary::Parameter,
        hidden,
        &params,
        &module.callable_signatures,
        &module.representations,
        layout_for,
    )
    .unwrap();
    groups.extend(
        sum_group_descriptors(
            f.roots.1,
            SumGroupBoundary::Result,
            0,
            &results,
            &module.callable_signatures,
            &module.representations,
            layout_for,
        )
        .unwrap(),
    );
    f.abi.sum_groups = groups;
    f.module
        .validate_sum_group_roots(&f.abi, Some(f.roots.0), Some(f.roots.1))
        .unwrap();
}

/// A legal borrowed F+I64 (classifier `borrowed_fixture`): the managed
/// parameter lane is the classifier's BorrowableReference view. Returns it
/// with that lane's position.
fn borrowed_f_i64() -> (Fixture, usize) {
    let f = setup(sum(Shape::F, Shape::I64), false, true);
    let lanes = f.abi.sum_groups[0]
        .logical_range
        .clone()
        .filter(|&p| f.abi.params[p].ownership == ParameterOwnership::Borrowed)
        .collect::<Vec<_>>();
    assert_eq!(lanes.len(), 1);
    (f, lanes[0])
}

/// Make each Produced result lane a legal borrow: the parameter's exact
/// BorrowableReference view with `source`, then regenerate the descriptors.
fn borrow_results(f: &mut Fixture, view_lane: usize, source: BorrowSource) {
    let view = f.abi.params[view_lane].representation;
    for result in &mut f.abi.returns {
        if result.ownership == ResultOwnership::Produced {
            result.representation = view;
            result.ownership = ResultOwnership::BorrowedFrom(source);
        }
    }
    regenerate(f);
}

/// The reconstructed complete profile: one group per descriptor, in order,
/// consumed at the parameter and produced at the result.
fn profile(f: &Fixture) -> AbiCustodyProfile {
    AbiCustodyProfile {
        version: 1,
        target: f.module.selected_target.native_identity().clone(),
        groups: f
            .abi
            .sum_groups
            .iter()
            .map(|descriptor| AbiCustodyGroup {
                descriptor: descriptor.clone(),
                ownership: match descriptor.boundary {
                    SumGroupBoundary::Parameter => Consumed,
                    SumGroupBoundary::Result => Produced,
                },
            })
            .collect(),
    }
}

fn with(abi: &AbiSignature, profile: AbiCustodyProfile) -> AbiSignature {
    let mut abi = abi.clone();
    abi.custody_profile = Some(Box::new(profile));
    abi
}

fn check<'a>(
    f: &Fixture,
    abi: &'a AbiSignature,
    requirement: CustodyRequirement,
) -> Result<CustodyAbiCheck<'a>, CustodyAbiError> {
    check_custody_abi(
        &f.module,
        abi,
        CustodyRoots::Protocol(f.protocol),
        requirement,
    )
}

fn checked(f: &Fixture, abi: &AbiSignature) -> Vec<CheckedCustodyOwnership> {
    match check(f, abi, Required) {
        Ok(CustodyAbiCheck::Checked(checked)) => {
            assert_eq!(checked.version(), CustodyProfileVersion::V1);
            assert_eq!(checked.roots(), CheckedRoots::Protocol(f.protocol));
            assert_eq!(checked.target(), f.module.selected_target.native_identity());
            assert_eq!(checked.group_count(), abi.sum_groups.len());
            assert!(std::ptr::eq(checked.abi(), abi));
            for (index, group) in checked.groups().enumerate() {
                assert_eq!(group.index(), index);
                assert_eq!(group.descriptor(), &abi.sum_groups[index]);
                assert_eq!(group.boundary(), abi.sum_groups[index].boundary);
                assert_eq!(checked.group(index).unwrap().ownership(), group.ownership());
            }
            assert!(checked.group(abi.sum_groups.len()).is_none());
            checked.groups().map(|g| g.ownership()).collect()
        }
        other => panic!("expected a checked profile, got {other:?}"),
    }
}

/// Require exactly `expected` under both requirements: an invalid present
/// profile never becomes Absent, and the check mutates nothing.
fn refused(f: &Fixture, bad: &AbiSignature, expected: &CustodyAbiError) {
    let snapshot = bad.clone();
    assert_eq!(&check(f, bad, Required).unwrap_err(), expected);
    assert_eq!(&check(f, bad, Optional).unwrap_err(), expected);
    assert_eq!(*bad, snapshot);
}

/// Start from the valid, descriptor-checked positive, apply the change, and
/// require exactly `expected`.
fn refuse(f: &Fixture, change: impl FnOnce(&mut AbiCustodyProfile), expected: CustodyAbiError) {
    f.module
        .validate_sum_group_roots(&f.abi, Some(f.roots.0), Some(f.roots.1))
        .unwrap();
    let valid = with(&f.abi, profile(f));
    checked(f, &valid);
    let mut bad = valid;
    change(bad.custody_profile.as_mut().unwrap());
    refused(f, &bad, &expected);
}

fn illegal(index: usize, reason: &'static str) -> CustodyAbiError {
    CustodyAbiError::IllegalOwnership { index, reason }
}

// ---- positive controls ----

#[test]
fn t2_f_i64_reconstructed_parameter_and_result_profile_checks() {
    let f = f_i64();
    assert!(
        f.abi
            .params
            .iter()
            .any(|p| p.ownership == ParameterOwnership::Consumed)
    );
    assert!(
        f.abi
            .returns
            .iter()
            .any(|r| r.ownership == ResultOwnership::Produced)
    );
    let abi = with(&f.abi, profile(&f));
    assert_eq!(
        checked(&f, &abi),
        [
            CheckedCustodyOwnership::Consumed,
            CheckedCustodyOwnership::Produced
        ]
    );
    let checked = match check(&f, &abi, Optional).unwrap() {
        CustodyAbiCheck::Checked(checked) => checked,
        other => panic!("a present valid profile is Checked, got {other:?}"),
    };
    assert!(checked.groups().all(|g| !g.is_borrowed_form()));
}

#[test]
fn t2_f_unit_and_f_f_descriptor_companions_check() {
    for value in [sum(Shape::F, Shape::Unit), sum(Shape::F, Shape::F)] {
        let f = shape(value);
        let abi = with(&f.abi, profile(&f));
        assert_eq!(
            checked(&f, &abi),
            [
                CheckedCustodyOwnership::Consumed,
                CheckedCustodyOwnership::Produced
            ]
        );
    }
}

#[test]
fn t2_hidden_environment_stays_outside_the_checked_groups() {
    let f = setup(sum(Shape::F, Shape::I64), true, false);
    assert_eq!(f.abi.sum_groups[0].logical_range.start, 1);
    let abi = with(&f.abi, profile(&f));
    checked(&f, &abi);
}

#[test]
fn t2_same_profile_through_callable_and_indirect_identities() {
    let mut f = f_i64();
    let profiled = with(&f.abi, profile(&f));
    let id = f.module.abi_signatures.push(profiled.clone());
    f.module
        .callable_signatures
        .resolve(f.protocol, id)
        .unwrap();
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&f.module).unwrap();
    // SOURCE: callable resolution and indirect selection compare complete
    // ABIs, so the interned copy is the same contract and the legacy ABI is not.
    let interned = f.module.abi_signatures[id].clone();
    assert_eq!(interned, profiled);
    assert_ne!(interned, f.abi);
    let (Ok(CustodyAbiCheck::Checked(left)), Ok(CustodyAbiCheck::Checked(right))) = (
        check(&f, &profiled, Required),
        check(&f, &interned, Required),
    ) else {
        panic!("both copies check");
    };
    assert!(left.same_contract(&right));
    assert!(matches!(
        check(&f, &f.abi, Optional),
        Ok(CustodyAbiCheck::Absent)
    ));
}

#[test]
fn t2_checked_value_records_its_roots() {
    let f = f_i64();
    let abi = with(&f.abi, profile(&f));
    let self_described = CustodyRoots::SelfDescribed {
        domain: Some(f.roots.0),
        codomain: Some(f.roots.1),
    };
    let Ok(CustodyAbiCheck::Checked(structural)) =
        check_custody_abi(&f.module, &abi, self_described, Required)
    else {
        panic!("checks against self-described roots");
    };
    assert_eq!(structural.roots(), CheckedRoots::SelfDescribed);
    let Ok(CustodyAbiCheck::Checked(protocol)) = check(&f, &abi, Required) else {
        panic!("checks against the protocol's roots");
    };
    assert_eq!(protocol.roots(), CheckedRoots::Protocol(f.protocol));
    let unknown = CallableEntrySignatureId::from_u32(9_999);
    assert_eq!(
        check_custody_abi(&f.module, &abi, CustodyRoots::Protocol(unknown), Required).unwrap_err(),
        CustodyAbiError::UnknownProtocol
    );
}

#[test]
fn t2_legacy_absent_identity_diagnostics_and_output_unchanged() {
    for value in [
        sum(Shape::F, Shape::I64),
        sum(Shape::F, Shape::Unit),
        sum(Shape::F, Shape::F),
    ] {
        let f = shape(value);
        let before = f.abi.clone();
        let debug = format!("{:?}", f.abi);
        assert!(!debug.contains("custody_profile"));
        assert!(matches!(
            check(&f, &f.abi, Optional),
            Ok(CustodyAbiCheck::Absent)
        ));
        f.module
            .validate_sum_group_roots(&f.abi, Some(f.roots.0), Some(f.roots.1))
            .unwrap();
        assert_eq!(f.abi, before);
        assert_eq!(format!("{:?}", f.abi), debug);
    }
}

#[test]
fn t2_legal_borrowed_parameter_group_checks() {
    // Choice 2 on the classifier's legal borrowed fixture.
    let (f, _) = borrowed_f_i64();
    let mut p = profile(&f);
    p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    let abi = with(&f.abi, p);
    assert_eq!(
        checked(&f, &abi),
        [
            CheckedCustodyOwnership::BorrowedParameter,
            CheckedCustodyOwnership::Produced
        ]
    );
    let Ok(CustodyAbiCheck::Checked(checked)) = check(&f, &abi, Required) else {
        panic!("checks");
    };
    assert!(checked.group(0).unwrap().is_borrowed_form());
    assert!(!checked.group(1).unwrap().is_borrowed_form());
}

#[test]
fn t2_legal_borrowed_result_from_the_borrowed_parameter_group_checks() {
    // Choice 3 on a legal BorrowableReference result view.
    let (mut f, lane) = borrowed_f_i64();
    borrow_results(
        &mut f,
        lane,
        BorrowSource::Parameter(u16::try_from(lane).unwrap()),
    );
    let mut p = profile(&f);
    p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    let abi = with(&f.abi, p);
    assert_eq!(
        checked(&f, &abi),
        [
            CheckedCustodyOwnership::BorrowedParameter,
            CheckedCustodyOwnership::BorrowedFromParameterGroup { index: 0 }
        ]
    );
}

#[test]
fn t2_legal_static_borrowed_result_checks() {
    let (mut f, lane) = borrowed_f_i64();
    borrow_results(&mut f, lane, BorrowSource::Static);
    let mut p = profile(&f);
    p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    p.groups[1].ownership = BorrowedFrom(AbiCustodyBorrowSource::Static);
    let abi = with(&f.abi, p);
    assert_eq!(
        checked(&f, &abi),
        [
            CheckedCustodyOwnership::BorrowedParameter,
            CheckedCustodyOwnership::BorrowedFromStatic
        ]
    );
}

#[test]
fn t2_group_with_no_non_trivial_lane_is_unsupported() {
    // Choice 7: neither Absent nor Checked nor invalid.
    for value in [sum(Shape::I64, Shape::I64), sum(Shape::I64, Shape::Unit)] {
        let f = shape(value);
        let abi = with(&f.abi, profile(&f));
        for requirement in [Required, Optional] {
            assert!(matches!(
                check(&f, &abi, requirement),
                Ok(CustodyAbiCheck::Unsupported(
                    UnsupportedCustody::NoNonTrivialLane { group: 0 }
                ))
            ));
        }
        // A role it can never hold is still invalid.
        let mut bad = with(&f.abi, profile(&f));
        bad.custody_profile.as_mut().unwrap().groups[0].ownership = Produced;
        refused(
            &f,
            &bad,
            &illegal(0, "a parameter group cannot be produced"),
        );
    }
}

// ---- negative controls ----

#[test]
fn t2_relabelled_managed_lanes_reach_the_lane_class_refusal() {
    // G-01: R0's borrowed and static positives relabelled Managed lanes.
    let f = f_i64();
    let parameter = f.abi.sum_groups[0]
        .logical_range
        .clone()
        .find(|&p| f.abi.params[p].ownership == ParameterOwnership::Consumed)
        .unwrap();
    let result = f.abi.sum_groups[1]
        .logical_range
        .clone()
        .find(|&r| f.abi.returns[r].ownership == ResultOwnership::Produced)
        .unwrap();
    let source = u16::try_from(parameter).unwrap();
    let mut borrowed = f.abi.clone();
    borrowed.params[parameter].ownership = ParameterOwnership::Borrowed;
    borrowed.returns[result].ownership =
        ResultOwnership::BorrowedFrom(BorrowSource::Parameter(source));
    let mut p = profile(&f);
    p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    refused(
        &f,
        &with(&borrowed, p),
        &CustodyAbiError::LaneClass {
            index: 0,
            lane: parameter,
        },
    );
    let mut relabelled = f.abi.clone();
    relabelled.returns[result].ownership = ResultOwnership::BorrowedFrom(BorrowSource::Static);
    let mut p = profile(&f);
    p.groups[1].ownership = BorrowedFrom(AbiCustodyBorrowSource::Static);
    refused(
        &f,
        &with(&relabelled, p),
        &CustodyAbiError::LaneClass {
            index: 1,
            lane: result,
        },
    );
    // The lane-class refusal does not depend on the declared ownership.
    refused(
        &f,
        &with(&relabelled, profile(&f)),
        &CustodyAbiError::LaneClass {
            index: 1,
            lane: result,
        },
    );
}

#[test]
fn t2_missing_required_profile_is_refused() {
    let f = f_i64();
    assert_eq!(
        check(&f, &f.abi, Required).unwrap_err(),
        CustodyAbiError::MissingRequiredProfile
    );
}

#[test]
fn t2_unsupported_versions_are_refused() {
    let f = f_i64();
    for version in [0, 2, u16::MAX] {
        refuse(
            &f,
            |p| p.version = version,
            CustodyAbiError::UnsupportedVersion { version },
        );
    }
}

#[test]
fn t2_present_empty_profile_is_invalid_not_absent() {
    let f = f_i64();
    refuse(&f, |p| p.groups.clear(), CustodyAbiError::EmptyProfile);
}

#[test]
fn t2_stale_descriptor_is_refused() {
    let f = f_i64();
    refuse(
        &f,
        |p| p.groups[0].descriptor.version = 2,
        CustodyAbiError::StaleGroup { index: 0 },
    );
}

#[test]
fn t2_omitted_and_out_of_order_groups_are_refused() {
    let f = f_i64();
    refuse(
        &f,
        |p| {
            p.groups.pop();
        },
        CustodyAbiError::OmittedGroup { index: 1 },
    );
    refuse(
        &f,
        |p| {
            p.groups.remove(0);
        },
        CustodyAbiError::OmittedGroup { index: 0 },
    );
    refuse(
        &f,
        |p| p.groups.swap(0, 1),
        CustodyAbiError::OutOfOrderGroup {
            index: 0,
            abi_index: 1,
        },
    );
}

#[test]
fn t2_duplicate_and_extra_groups_are_refused() {
    let f = f_i64();
    refuse(
        &f,
        |p| p.groups[1] = p.groups[0].clone(),
        CustodyAbiError::DuplicateGroup { index: 1, first: 0 },
    );
    refuse(
        &f,
        |p| {
            let mut extra = p.groups[1].clone();
            extra.descriptor.version = 2;
            p.groups.push(extra);
        },
        CustodyAbiError::ExtraGroup { index: 2 },
    );
}

#[test]
fn t2_wrong_root_path_and_boundary_are_refused() {
    let f = f_i64();
    let other = f
        .module
        .callable_signatures
        .objects
        .keys()
        .find(|object| *object != f.abi.sum_groups[0].semantic_root)
        .unwrap();
    refuse(
        &f,
        |p| p.groups[0].descriptor.semantic_root = other,
        CustodyAbiError::WrongRoot { index: 0 },
    );
    refuse(
        &f,
        |p| p.groups[0].descriptor.path = vec![7].into_boxed_slice(),
        CustodyAbiError::WrongPath { index: 0 },
    );
    // SOURCE: the fixture is value -> value, so the two descriptors differ only
    // in their boundary. Flipping one boundary alone duplicates the other group.
    let mut flipped = f.abi.sum_groups[0].clone();
    flipped.boundary = SumGroupBoundary::Result;
    assert_eq!(flipped, f.abi.sum_groups[1]);
    refuse(
        &f,
        |p| p.groups[1].descriptor.boundary = SumGroupBoundary::Parameter,
        CustodyAbiError::DuplicateGroup { index: 1, first: 0 },
    );
    // With a second stale field it duplicates nothing, and the boundary is
    // the first field the classification names.
    refuse(
        &f,
        |p| {
            p.groups[0].descriptor.boundary = SumGroupBoundary::Result;
            p.groups[0].descriptor.version = 2;
        },
        CustodyAbiError::WrongBoundary { index: 0 },
    );
}

#[test]
fn t2_boundary_only_flip_on_the_hidden_environment_fixture_is_refused() {
    // G-05: the parameter range starts at 1 and the result range at 0, so a
    // boundary-only flip duplicates nothing.
    let f = setup(sum(Shape::F, Shape::I64), true, false);
    let mut flipped = f.abi.sum_groups[0].clone();
    flipped.boundary = SumGroupBoundary::Result;
    assert_ne!(flipped, f.abi.sum_groups[1]);
    refuse(
        &f,
        |p| p.groups[0].descriptor.boundary = SumGroupBoundary::Result,
        CustodyAbiError::WrongBoundary { index: 0 },
    );
}

#[test]
fn t2_wrong_target_with_the_same_layout_is_refused() {
    let f = f_i64();
    let other = SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap()
        .native_identity()
        .clone();
    let own = f.module.selected_target.native_identity();
    // SOURCE: equal data layout; the runtime ABI identity differs.
    assert_eq!(other.data_layout(), own.data_layout());
    assert_ne!(&other, own);
    refuse(&f, |p| p.target = other, CustodyAbiError::WrongTarget);
}

#[test]
fn t2_two_fault_controls_fix_the_first_status_order() {
    // G-06.
    let f = f_i64();
    let other = SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap()
        .native_identity()
        .clone();
    let wrong_target = other.clone();
    refuse(
        &f,
        move |p| {
            p.version = 2;
            p.target = wrong_target;
        },
        CustodyAbiError::UnsupportedVersion { version: 2 },
    );
    refuse(
        &f,
        move |p| {
            p.target = other;
            p.groups.clear();
        },
        CustodyAbiError::WrongTarget,
    );
    refuse(
        &f,
        |p| {
            p.groups[0].descriptor.version = 2;
            p.groups[0].ownership = Produced;
        },
        CustodyAbiError::StaleGroup { index: 0 },
    );
}

#[test]
fn t2_wrong_logical_and_physical_maps_are_refused() {
    let f = f_i64();
    let callable = f.abi.sum_groups[0]
        .logical
        .iter()
        .find(|lane| lane.physical_range.len() == 2)
        .unwrap()
        .physical_range
        .clone();
    refuse(
        &f,
        |p| {
            let physical = &mut p.groups[0].descriptor.physical;
            physical[callable.start + 1].subcomponent = 0;
        },
        CustodyAbiError::WrongPhysicalMap { index: 0 },
    );
    refuse(
        &f,
        |p| {
            p.groups[0]
                .descriptor
                .physical
                .swap(callable.start, callable.start + 1)
        },
        CustodyAbiError::WrongPhysicalMap { index: 0 },
    );
    refuse(
        &f,
        |p| p.groups[0].descriptor.logical_range.end += 1,
        CustodyAbiError::WrongLogicalMap { index: 0 },
    );
}

#[test]
fn t2_invalid_parameter_group_source_index_and_role_are_refused() {
    let f = f_i64();
    refuse(
        &f,
        |p| p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 9 }),
        CustodyAbiError::BorrowSourceIndex {
            index: 1,
            source_index: 9,
        },
    );
    refuse(
        &f,
        |p| p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 1 }),
        CustodyAbiError::BorrowSourceRole {
            index: 1,
            source_index: 1,
        },
    );
    refuse(
        &f,
        |p| p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 1 }),
        CustodyAbiError::BorrowSourceRole {
            index: 0,
            source_index: 1,
        },
    );
}

#[test]
fn t2_illegal_ownership_correspondences_are_refused() {
    let f = f_i64();
    refuse(
        &f,
        |p| p.groups[0].ownership = Produced,
        illegal(0, "a parameter group cannot be produced"),
    );
    refuse(
        &f,
        |p| p.groups[1].ownership = Consumed,
        illegal(1, "a result group cannot be consumed"),
    );
    refuse(
        &f,
        |p| p.groups[0].ownership = BorrowedFrom(AbiCustodyBorrowSource::Static),
        illegal(0, "a parameter group borrows only as its own loan root"),
    );
    // A borrowed declaration over consumed lanes, and the reverse.
    refuse(
        &f,
        |p| p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 }),
        illegal(0, "a lane's ownership differs from the group's"),
    );
    refuse(
        &f,
        |p| p.groups[1].ownership = BorrowedFrom(AbiCustodyBorrowSource::Static),
        illegal(1, "a lane's ownership differs from the group's"),
    );
    // A result borrowed from a consumed parameter group.
    refuse(
        &f,
        |p| p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 0 }),
        illegal(1, "the source parameter group is not borrowed"),
    );
    refuse(
        &f,
        |p| p.groups[1].ownership = BorrowedFrom(AbiCustodyBorrowSource::HiddenEnvironment),
        illegal(1, "the ABI has no hidden environment"),
    );
}

#[test]
fn t2_borrowed_result_from_a_trivial_source_lane_is_refused() {
    // Choice 3 (G-03): the source must be a non-trivial Borrowed lane.
    let (mut f, lane) = borrowed_f_i64();
    let tag = f.abi.sum_groups[0].tag_position;
    assert_eq!(f.abi.params[tag].ownership, ParameterOwnership::Trivial);
    borrow_results(
        &mut f,
        lane,
        BorrowSource::Parameter(u16::try_from(tag).unwrap()),
    );
    let mut p = profile(&f);
    p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    refused(
        &f,
        &with(&f.abi, p),
        &illegal(1, "the source lane is not a Borrowed lane"),
    );
}

#[test]
fn t2_mixed_lane_ownership_inside_one_group_is_refused() {
    // SOURCE: borrowed F+F has two managed result lanes; one becomes a legal
    // static borrow over the parameter's BorrowableReference view.
    let mut f = setup(sum(Shape::F, Shape::F), false, true);
    let view = f.abi.sum_groups[0]
        .logical_range
        .clone()
        .find(|&p| f.abi.params[p].ownership == ParameterOwnership::Borrowed)
        .unwrap();
    let produced = f.abi.sum_groups[1]
        .logical_range
        .clone()
        .filter(|&r| f.abi.returns[r].ownership == ResultOwnership::Produced)
        .collect::<Vec<_>>();
    assert_eq!(produced.len(), 2);
    f.abi.returns[produced[1]].representation = f.abi.params[view].representation;
    f.abi.returns[produced[1]].ownership = ResultOwnership::BorrowedFrom(BorrowSource::Static);
    regenerate(&mut f);
    for ownership in [Produced, BorrowedFrom(AbiCustodyBorrowSource::Static)] {
        let mut p = profile(&f);
        p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
        p.groups[1].ownership = ownership;
        refused(
            &f,
            &with(&f.abi, p),
            &illegal(1, "a lane's ownership differs from the group's"),
        );
    }
}

#[test]
fn t2_descriptor_reconstruction_runs_before_the_profile_is_trusted() {
    let f = f_i64();
    let mut abi = with(&f.abi, profile(&f));
    abi.sum_groups[0].version = 2;
    abi.custody_profile.as_mut().unwrap().groups[0]
        .descriptor
        .version = 2;
    assert!(matches!(
        check(&f, &abi, Required),
        Err(CustodyAbiError::Descriptors(_))
    ));
}

/// R2: make the first Consumed parameter lane of group 0 Trivial. Its
/// representation is the classifier's managed callable, which the ordinary
/// contract's static alternative accepts for a Trivial lane.
fn static_trivial_parameter(f: &mut Fixture) -> usize {
    let lane = f.abi.sum_groups[0]
        .logical_range
        .clone()
        .find(|&p| f.abi.params[p].ownership == ParameterOwnership::Consumed)
        .unwrap();
    let representation = f.abi.params[lane].representation;
    assert!(
        f.module.representations.entries[representation]
            .kind
            .callable_signature()
            .is_some()
    );
    f.abi.params[lane].ownership = ParameterOwnership::Trivial;
    lane
}

#[test]
fn t2_static_trivial_group_lane_is_unsupported_not_invalid() {
    // G1-01 (Claude A's addendum): its own Unsupported reason, under both
    // requirements, whether or not the group keeps another non-trivial lane.
    for value in [sum(Shape::F, Shape::F), sum(Shape::F, Shape::I64)] {
        let mut f = shape(value);
        let lane = static_trivial_parameter(&mut f);
        let abi = with(&f.abi, profile(&f));
        for requirement in [Required, Optional] {
            let status = check(&f, &abi, requirement).unwrap();
            assert!(
                matches!(
                    status,
                    CustodyAbiCheck::Unsupported(UnsupportedCustody::StaticTrivialLane { group: 0, lane: l })
                        if l == lane
                ),
                "{status:?}"
            );
        }
    }
}

#[test]
fn t2_invalidity_elsewhere_precedes_the_static_trivial_status() {
    let mut f = shape(sum(Shape::F, Shape::F));
    static_trivial_parameter(&mut f);
    let mut p = profile(&f);
    p.groups[1].ownership = Consumed;
    refused(
        &f,
        &with(&f.abi, p),
        &illegal(1, "a result group cannot be consumed"),
    );
}

#[test]
fn t2_borrowed_result_from_a_lane_outside_the_source_group_is_refused() {
    // G1-03.
    let (mut f, lane) = borrowed_f_i64();
    let outside = u16::try_from(f.abi.params.len()).unwrap();
    borrow_results(&mut f, lane, BorrowSource::Parameter(outside));
    let mut p = profile(&f);
    p.groups[0].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    p.groups[1].ownership = BorrowedFrom(ParameterGroup { index: 0 });
    refused(
        &f,
        &with(&f.abi, p),
        &illegal(1, "the source lane is outside the source group"),
    );
}
