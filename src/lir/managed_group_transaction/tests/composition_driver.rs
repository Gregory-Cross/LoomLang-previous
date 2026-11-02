// PROPOSED D0: private, test-only data observations on one immutable original.
// SOURCE: registered beneath the existing legal K4f fixture, with no visibility change.
use super::*;
use crate::compiler::representation_classifier::managed_sum_p1_capture_tests::{
    Shape, fixture as classified_fixture, sum,
};
use crate::lir::managed_group_transaction::{
    CheckedRoots, CustodyAbiCheck, CustodyRequirement, CustodyRoots, check_custody_abi,
};
use crate::lir::ownership_validator::{
    TwoUnrelatedConstructorJoinDeclaration, analyze_case_liveness, analyze_case_transitions,
};
use crate::lir::types::{AbiCustodyGroup, AbiCustodyOwnership, AbiCustodyProfile};
use crate::pcg::ids::CallableEntrySignatureId;

#[derive(Debug, PartialEq, Eq)]
enum Missing {
    T3HelperSource,
    T4Receipt,
    InterpreterBinding,
    NativeBinding,
}
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    WrongBacking,
    ProtocolRootsRequired,
    CompleteAbiMismatch,
    Custody(String),
    Source(String),
    CallerChosenCut,
    FabricatedMarker,
    AuthorityExport,
}
#[derive(Debug, PartialEq, Eq)]
enum ProfileObservation {
    Absent,
    Checked { groups: usize },
    Unsupported(String),
}
// SOURCE: all returned fields are owned descriptive data. No borrowed source,
// checked ABI, private report, runtime token, callable or backend object escapes.
#[derive(Debug, PartialEq, Eq)]
struct Observation {
    trace: Vec<String>,
    ordinary_refusal: String,
    bounded_scope_refusals: Vec<String>,
    profile: ProfileObservation,
    covered: usize,
    total: usize,
    missing: Vec<Missing>,
}
fn observe_t(
    original: &LirModule,
    backing: &LirModule,
    abi: &AbiSignature,
    roots: CustodyRoots,
) -> Result<ProfileObservation, Refusal> {
    if !std::ptr::eq(original, backing) {
        return Err(Refusal::WrongBacking);
    }
    let CustodyRoots::Protocol(protocol) = roots else {
        return Err(Refusal::ProtocolRootsRequired);
    };
    let id = original
        .callable_signatures
        .abi(protocol)
        .map_err(|_| Refusal::CompleteAbiMismatch)?;
    if original.abi_signatures.get(id) != Some(abi) {
        return Err(Refusal::CompleteAbiMismatch);
    }
    match check_custody_abi(original, abi, roots, CustodyRequirement::Optional)
        .map_err(|e| Refusal::Custody(e.to_string()))?
    {
        CustodyAbiCheck::Absent => Ok(ProfileObservation::Absent),
        CustodyAbiCheck::Unsupported(reason) => {
            Ok(ProfileObservation::Unsupported(format!("{reason:?}")))
        }
        CustodyAbiCheck::Checked(checked) => {
            if checked.roots() != CheckedRoots::Protocol(protocol) {
                return Err(Refusal::ProtocolRootsRequired);
            }
            Ok(ProfileObservation::Checked {
                groups: checked.group_count(),
            })
        }
    }
}
fn observe_k(
    original: &LirModule,
    backing: &LirModule,
    declaration: TwoUnrelatedConstructorJoinDeclaration,
) -> Result<Observation, Refusal> {
    if !std::ptr::eq(original, backing) {
        return Err(Refusal::WrongBacking);
    }
    let fid = declaration.direct.function;
    let reports = prefix(original, declaration).map_err(|e| Refusal::Source(e.to_string()))?;
    let conditional = reports.source();
    let terminals = conditional.source();
    let guards = terminals.source();
    let sources = guards.source();
    assert!(std::ptr::eq(sources.source_module(), original));
    let mut trace = Vec::new();
    for edge in sources.edges() {
        let source = edge.source();
        trace.push(format!(
            "SOURCE K1/K2/K3/K3b original={:?} layout={:?} variant={:?} marker={} cut={} tuple={} cleanup={:?}",
            edge.edge(), source.layout(), source.variant(),
            edge.known_empty_marker_transported(), edge.cut(),
            source.components().len(), edge.cleanup(),
        ));
    }
    for guard in guards.guards() {
        trace.push(format!(
            "SOURCE K4a {:?} {:?}",
            guard.edge(),
            guard.variant()
        ));
    }
    for path in terminals.paths() {
        trace.push(format!(
            "SOURCE K4d {:?} consume={:?} disposed={:?} Return={:?}",
            path.variant(),
            path.consume_instruction(),
            path.disposed_owners(),
            path.scalar_result(),
        ));
    }
    for path in conditional.paths() {
        trace.push(format!(
            "SOURCE K4e origin={:?} Case={:?} marker={} default_infeasible={}",
            path.origin(),
            path.case_edge(),
            path.known_empty_marker(),
            path.default_unreachable_for_checked_constructor(),
        ));
    }
    for cut in reports.call_boundaries() {
        trace.push(format!(
            "SOURCE K4f stop before actual call {:?}/{:?}/{:?}",
            cut.entry_edge(),
            cut.block(),
            cut.instruction(),
        ));
    }
    // SOURCE: these older entry points have their own narrower terminal shape.
    // Invoke them on this SAME original, report actual refusal, and never project IR.
    fn copy_declaration(
        d: &TwoUnrelatedConstructorJoinDeclaration,
    ) -> TwoUnrelatedConstructorJoinDeclaration {
        TwoUnrelatedConstructorJoinDeclaration {
            direct: clone_decl(&d.direct),
            additional: d.additional,
            incoming: d
                .incoming
                .iter()
                .map(|i| ExtraIncoming {
                    edge: i.edge,
                    unrelated: i.unrelated,
                })
                .collect(),
        }
    }
    let d = sources.declaration();
    let mut bounded_scope_refusals = Vec::new();
    for (name, result) in [
        (
            "K4b",
            analyze_case_transitions(original, copy_declaration(d)).map(|_| ()),
        ),
        (
            "K4c",
            analyze_case_liveness(original, copy_declaration(d)).map(|_| ()),
        ),
    ] {
        match result {
            Ok(()) => trace.push(format!("SOURCE {name} checked its bounded shape")),
            Err(error) => bounded_scope_refusals.push(format!("{name}: {error}")),
        }
    }
    // SOURCE: the ordinary witness ABI has None. No protocol is asserted for
    // its RuntimeShim. This absence probe returns before root processing in T2;
    // the protocol is taken from an ACTUAL callable source representation.
    // Present profiles must instead use observe_t's complete ABI binding.
    let source = sources
        .edges()
        .iter()
        .find_map(|e| {
            e.source().components().iter().find_map(|c| {
                original.representations.entries[c.representation()]
                    .kind
                    .callable_signature()
            })
        })
        .expect("actual callable source protocol");
    let abi = &original.functions[fid].abi_signature;
    assert!(abi.custody_profile.is_none());
    let ProfileObservation::Absent = (match check_custody_abi(
        original,
        abi,
        CustodyRoots::Protocol(source),
        CustodyRequirement::Optional,
    )
    .map_err(|e| Refusal::Custody(e.to_string()))?
    {
        CustodyAbiCheck::Absent => ProfileObservation::Absent,
        _ => return Err(Refusal::CompleteAbiMismatch),
    }) else {
        unreachable!()
    };
    assert!(!reports.full_function_ownership_examined());
    assert!(!reports.call_effects_examined());
    assert!(!reports.runtime_custody_issued());
    let ordinary_refusal = terminals
        .selected_function_legacy_refusal()
        .expect("separate actual whole-function refusal")
        .to_owned();
    Ok(Observation {
        trace,
        ordinary_refusal,
        bounded_scope_refusals,
        profile: ProfileObservation::Absent,
        covered: reports.report_covered_blocks().len(),
        total: original.functions[fid].blocks.len(),
        missing: vec![
            Missing::T3HelperSource,
            Missing::T4Receipt,
            Missing::InterpreterBinding,
            Missing::NativeBinding,
        ],
    })
}
// PROPOSED: no constructor accepts a caller's cut or marker as authority.
// These requests always fail, even if their numeric claim matches an observation.
#[derive(Clone, Copy)]
enum AuthorityRequest {
    Cut(usize),
    EmptyMarker,
    Token,
    Callable,
    Backend,
}
fn request_authority(request: AuthorityRequest) -> Result<(), Refusal> {
    Err(match request {
        AuthorityRequest::Cut(cut) => {
            let _ = cut;
            Refusal::CallerChosenCut
        }
        AuthorityRequest::EmptyMarker => Refusal::FabricatedMarker,
        AuthorityRequest::Token | AuthorityRequest::Callable | AuthorityRequest::Backend => {
            Refusal::AuthorityExport
        }
    })
}
struct TFixture {
    module: LirModule,
    abi: AbiSignature,
    protocol: CallableEntrySignatureId,
}
fn t_fixture(present: bool) -> TFixture {
    let (classified, definition) =
        classified_fixture(sum(Shape::F, Shape::I64), false, false).unwrap();
    let mut module = LirModule::with_selected_target(classified.selected_target().clone());
    module.representations = classified.representations().clone();
    module.callable_signatures = classified.module().callable_signatures.clone();
    module.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let protocol = module.callable_signatures.by_definition[definition].unwrap();
    let mut abi = classified.function_abis()[definition]
        .as_ref()
        .unwrap()
        .clone();
    assert!(abi.custody_profile.is_none());
    if present {
        abi.custody_profile = Some(Box::new(AbiCustodyProfile {
            version: 1,
            target: module.selected_target.native_identity().clone(),
            groups: abi
                .sum_groups
                .iter()
                .map(|descriptor| AbiCustodyGroup {
                    descriptor: descriptor.clone(),
                    ownership: match descriptor.boundary {
                        SumGroupBoundary::Parameter => AbiCustodyOwnership::Consumed,
                        SumGroupBoundary::Result => AbiCustodyOwnership::Produced,
                    },
                })
                .collect(),
        }));
    }
    let id = module.abi_signatures.push(abi.clone());
    module.callable_signatures.resolve(protocol, id).unwrap();
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    TFixture {
        module,
        abi,
        protocol,
    }
}
fn observe_fixture(t: &TransferWitness) -> Result<Observation, Refusal> {
    observe_k(&t.c.p.w.module, &t.c.p.w.module, pair_declaration(&t.c.p))
}
#[test]
fn d0_legal_original_observation_keeps_ordinary_refusal_and_all_missing_dependencies() {
    for order in [false, true] {
        let t = prefix_fixture(order);
        let a = observe_fixture(&t).unwrap();
        assert_eq!((a.covered, a.total), (5, 7));
        assert_eq!(a.profile, ProfileObservation::Absent);
        assert_eq!(
            a.missing,
            [
                Missing::T3HelperSource,
                Missing::T4Receipt,
                Missing::InterpreterBinding,
                Missing::NativeBinding
            ]
        );
        assert!(a.ordinary_refusal.contains("maps Owned"));
        assert!(a.ordinary_refusal.contains("to Trivial"));
        assert_eq!(a.trace.iter().filter(|s| s.contains("K4f stop")).count(), 2);
        for line in &a.trace {
            println!("{line}");
        }
        for line in &a.bounded_scope_refusals {
            println!("SOURCE bounded shape {line}");
        }
        println!("SOURCE ordinary refusal: {}", a.ordinary_refusal);
    }
}
#[test]
fn d0_repeated_observations_are_equal_owned_data_after_all_backing_drops() {
    let a = {
        let t = prefix_fixture(false);
        let a = observe_fixture(&t).unwrap();
        for _ in 0..3 {
            assert_eq!(observe_fixture(&t).unwrap(), a);
        }
        a
    };
    assert_eq!(a.covered, 5);
    assert_eq!(a.missing.len(), 4);
}
#[test]
fn d0_t2_present_profile_is_inside_exact_protocol_abi_and_none_stays_absent() {
    for present in [false, true] {
        let f = t_fixture(present);
        let a = observe_t(
            &f.module,
            &f.module,
            &f.abi,
            CustodyRoots::Protocol(f.protocol),
        )
        .unwrap();
        assert_eq!(
            a,
            if present {
                ProfileObservation::Checked { groups: 2 }
            } else {
                ProfileObservation::Absent
            }
        );
        assert_eq!(
            observe_t(
                &f.module,
                &f.module,
                &f.abi,
                CustodyRoots::Protocol(f.protocol)
            )
            .unwrap(),
            a
        );
    }
}
#[test]
fn d0_wrong_source_backing_and_transplanted_module_identity_are_refused() {
    let a = prefix_fixture(false);
    let b = prefix_fixture(false);
    observe_fixture(&a).unwrap();
    observe_fixture(&b).unwrap();
    assert_eq!(
        observe_k(&a.c.p.w.module, &b.c.p.w.module, pair_declaration(&b.c.p)),
        Err(Refusal::WrongBacking)
    );
    let a = t_fixture(true);
    let b = t_fixture(true);
    observe_t(
        &a.module,
        &a.module,
        &a.abi,
        CustodyRoots::Protocol(a.protocol),
    )
    .unwrap();
    observe_t(
        &b.module,
        &b.module,
        &b.abi,
        CustodyRoots::Protocol(b.protocol),
    )
    .unwrap();
    assert_eq!(
        observe_t(
            &a.module,
            &b.module,
            &b.abi,
            CustodyRoots::Protocol(b.protocol)
        ),
        Err(Refusal::WrongBacking)
    );
}
#[test]
fn d0_self_described_roots_and_abi_with_same_roots_but_different_contract_are_refused() {
    let f = t_fixture(true);
    observe_t(
        &f.module,
        &f.module,
        &f.abi,
        CustodyRoots::Protocol(f.protocol),
    )
    .unwrap();
    let roots = f.module.callable_signatures.semantic(f.protocol).unwrap();
    let roots = CustodyRoots::SelfDescribed {
        domain: Some(roots.domain),
        codomain: Some(roots.codomain),
    };
    assert!(matches!(
        check_custody_abi(&f.module, &f.abi, roots, CustodyRequirement::Required),
        Ok(CustodyAbiCheck::Checked(_))
    ));
    assert_eq!(
        observe_t(&f.module, &f.module, &f.abi, roots),
        Err(Refusal::ProtocolRootsRequired)
    );
    let mut legacy = f.abi.clone();
    legacy.custody_profile = None;
    assert!(matches!(
        check_custody_abi(
            &f.module,
            &legacy,
            CustodyRoots::Protocol(f.protocol),
            CustodyRequirement::Optional
        ),
        Ok(CustodyAbiCheck::Absent)
    ));
    assert_eq!(
        observe_t(
            &f.module,
            &f.module,
            &legacy,
            CustodyRoots::Protocol(f.protocol)
        ),
        Err(Refusal::CompleteAbiMismatch)
    );
}
#[test]
fn d0_missing_tuple_member_and_wrong_actual_bundle_reach_checked_source_refusals() {
    for order in [false, true] {
        let t = prefix_fixture(order);
        observe_fixture(&t).unwrap();
        let mut d = pair_declaration(&t.c.p);
        d.direct.members.pop();
        let e = observe_k(&t.c.p.w.module, &t.c.p.w.module, d).unwrap_err();
        assert!(matches!(e, Refusal::Source(_)));
        println!("SOURCE missing tuple {e:?}");
        let mut d = pair_declaration(&t.c.p);
        // SOURCE: identify the actual empty publication by checked source,
        // then try to describe its edge with the actual nonempty bundle.
        let checked = prefix(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let edges = checked.source().source().source().source().edges();
        let empty = edges
            .iter()
            .find(|e| e.known_empty_marker_transported())
            .unwrap();
        let nonempty = edges
            .iter()
            .find(|e| !e.known_empty_marker_transported())
            .unwrap();
        let incoming = d
            .direct
            .incoming
            .iter_mut()
            .find(|i| i.edge == empty.edge())
            .unwrap();
        incoming.bundle = nonempty.source().bundle().unwrap();
        let e = observe_k(&t.c.p.w.module, &t.c.p.w.module, d).unwrap_err();
        assert!(matches!(e, Refusal::Source(_)));
        println!("SOURCE wrong actual bundle {e:?}");
    }
}
#[test]
fn d0_malformed_actual_source_annotation_reaches_existing_guard() {
    for order in [false, true] {
        let mut t = prefix_fixture(order);
        observe_fixture(&t).unwrap();
        let id = t.c.p.w.declaration.function;
        let owned = t.c.p.w.module.functions[id]
            .values
            .iter()
            .find(|(_, v)| matches!(v.ownership, ValueOwnership::Owned { .. }))
            .unwrap()
            .0;
        t.c.p.w.module.functions[id].values[owned].ownership_atom = None.into();
        let e = observe_fixture(&t).unwrap_err();
        assert!(matches!(e, Refusal::Source(_)));
        println!("SOURCE malformed source annotation {e:?}");
    }
}
#[test]
fn d0_caller_cut_fabricated_marker_and_authority_exports_are_unavailable() {
    let t = prefix_fixture(false);
    let a = observe_fixture(&t).unwrap();
    assert_eq!(
        request_authority(AuthorityRequest::Cut(0)),
        Err(Refusal::CallerChosenCut)
    );
    assert_eq!(
        request_authority(AuthorityRequest::EmptyMarker),
        Err(Refusal::FabricatedMarker)
    );
    for request in [
        AuthorityRequest::Token,
        AuthorityRequest::Callable,
        AuthorityRequest::Backend,
    ] {
        assert_eq!(request_authority(request), Err(Refusal::AuthorityExport));
    }
    assert_eq!(observe_fixture(&t).unwrap(), a);
    // SOURCE: also exercise the existing checked frame/cut constructor guard
    // on ITS own unchanged four-block legal shape. No projection of t occurs.
    for order in [false, true] {
        let p = valid_pair(order);
        let checked = observe_two(&p.w.module, pair_declaration(&p)).unwrap();
        let error = two_unrelated_join_fault_control(checked, 0).unwrap_err();
        assert_eq!(
            error.to_string(),
            "K3DirectJoin: two unrelated actual frame/order/cut differs"
        );
        println!("SOURCE actual caller-cut refusal order={order}: {error}");
    }
}
