//! SOURCE: classifier logical descriptors and existing producer helpers from
//! R2; five actual ordinary calls, two actual phis, full frames with U/V order
//! differing by alternative. No annotation shortcuts or runtime activation.
use super::*;
use crate::lir::ownership_validator::{
    AdditionalConstructorJoinIncoming as ExtraIncoming,
    TwoUnrelatedConstructorJoinDeclaration as PairDeclaration,
    analyze_two_unrelated_constructor_join as observe_two, two_unrelated_join_fault_control,
};
struct PairWitness {
    w: Witness,
    v: ValueId,
    v_left: ValueId,
    v_right: ValueId,
    vl: OwnershipAtomId,
    vr: OwnershipAtomId,
    vphi: OwnershipAtomId,
}
fn pair_declaration(p: &PairWitness) -> PairDeclaration {
    PairDeclaration {
        direct: clone_decl(&p.w.declaration),
        additional: p.v,
        incoming: p
            .w
            .declaration
            .incoming
            .iter()
            .map(|i| ExtraIncoming {
                edge: i.edge,
                unrelated: if i.edge.source == p.w.left {
                    p.v_left
                } else {
                    p.v_right
                },
            })
            .collect(),
    }
}
fn valid_pair(order: bool) -> PairWitness {
    let p = pair_fixture(order);
    baseline(&p.w);
    let a = observe_two(&p.w.module, pair_declaration(&p)).unwrap();
    assert_eq!(a.edges().len(), 2);
    assert!(!a.full_function_ownership_examined());
    assert!(!a.guard_case_liveness_examined());
    assert!(!a.runtime_custody_issued());
    p
}
fn pair_fixture(reverse_declaration: bool) -> PairWitness {
    let base = raw::build(false);
    raw::valid(&base);
    // SOURCE: the classifier's logical tuple is authoritative. Physical callable
    // components include code/environment slots and are not logical sum lanes.
    let specs = descriptor(&base.g.abi, SumGroupBoundary::Result)
        .logical
        .iter()
        .map(|l| (l.ty, l.representation))
        .collect::<Vec<_>>();
    let layout = base.layout;
    let mut module = base.g.module;
    let schema = module.materialized_sum_layouts[layout].clone();
    let int = module.representations.builtins.machine_i64;
    let boolean = module.representations.builtins.boolean;
    let rep = module.functions[base.function].values[base.values[0][2]].representation;
    // SOURCE: ordinary Borrowed ABI slots use the existing borrowed callable
    // factory for this same protocol; actual owned results keep managed rep.
    let protocol = module.representations.entries[rep]
        .kind
        .callable_signature()
        .unwrap();
    let mut representations = module.representations.to_builder();
    let borrowed_rep = representations
        .push_borrowed_callable(protocol, module.selected_target.layout())
        .unwrap();
    module.representations = representations.freeze().unwrap();
    let callee = maker(&mut module, rep, borrowed_rep);
    let hidden_rep = module.representations.builtins.borrowed_environment;
    let mut f = LirFunction::new_runtime_shim(
        "k3.direct.diamond".into(),
        AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: hidden_rep,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed
                },
                AbiParameter {
                    ty: LirType::Bool,
                    representation: boolean,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: int,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed_rep,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Borrowed
                }
            ],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    let left = b.create_block();
    let right = b.create_block();
    let join = b.create_block();
    b.set_entry_block(entry).unwrap();
    let hidden = b.append_block_parameter(
        entry,
        hidden_rep,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let c = b.append_block_parameter(entry, boolean, LirType::Bool, SourceAnchor::default());
    let n = b.append_block_parameter(entry, int, LirType::I64, SourceAnchor::default());
    let borrowed = b.append_block_parameter(
        entry,
        borrowed_rep,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.annotate_declared_borrowed_entry_parameter(entry, 3)
        .unwrap();
    b.set_environment_origin(borrowed, Some(EnvironmentOrigin::RcHeap));
    b.terminate(
        entry,
        Terminator::Branch {
            condition: c,
            then_target: left,
            then_args: smallvec::smallvec![],
            else_target: right,
            else_args: smallvec::smallvec![],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    let (fv, leaf) = call(&mut b, left, callee, hidden, borrowed, rep);
    let payload = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            smallvec::smallvec![n, fv],
            schema.variant_regions[0].representation,
            Some(leaf),
            smallvec::smallvec![None.into(), Some(leaf).into()],
        );
    let (_, lv, lb) = emit(
        &mut b,
        left,
        &schema,
        &specs,
        layout,
        SumVariant::Left,
        &[n, fv],
        payload,
    );
    let whole = b.function().values[lv[0]].ownership_atom.expand().unwrap();
    let (uvl, ul) = call(&mut b, left, callee, hidden, borrowed, rep);
    let (vvl, vl) = call(&mut b, left, callee, hidden, borrowed, rep);
    let (vvr, vr) = call(&mut b, right, callee, hidden, borrowed, rep);
    let (uvr, ur) = call(&mut b, right, callee, hidden, borrowed, rep);
    let (_, rv, rb) = emit(
        &mut b,
        right,
        &schema,
        &specs,
        layout,
        SumVariant::Right,
        &[n],
        payload,
    );
    let members: Vec<_> = specs
        .iter()
        .map(|&(ty, r)| b.append_block_parameter(join, r, ty, SourceAnchor::default()))
        .collect();
    // SOURCE: group lanes have no fabricated unconditional atom. This typed
    // optional declaration binds them conditionally; none is used at this cut.
    let u = b.append_block_parameter(join, rep, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        u,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Retain,
        },
    );
    b.set_environment_origin(u, Some(EnvironmentOrigin::RcHeap));
    let v = b.append_block_parameter(join, rep, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        v,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Retain,
        },
    );
    b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
    let le = CfgEdgeId {
        source: left,
        successor_ordinal: 0,
    };
    let re = CfgEdgeId {
        source: right,
        successor_ordinal: 0,
    };
    let phi = b.function_mut().ownership_provenance.create_owned_phi(
        rep,
        smallvec::smallvec![
            OwnershipPhiIncoming { edge: le, atom: ul },
            OwnershipPhiIncoming { edge: re, atom: ur }
        ],
    );
    b.function_mut().values[u].ownership_atom = Some(phi).into();
    b.function_mut()
        .ownership_provenance
        .record_bundle(smallvec::smallvec![u], rep, Some(phi));
    for (edge, atom) in [(le, ul), (re, ur)] {
        b.function_mut()
            .ownership_provenance
            .record_edge_action(
                edge,
                join,
                EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: atom,
                    result_phi: phi,
                    destination_parameter: members.len() as u16,
                },
            )
            .unwrap();
    }
    let vphi = b.function_mut().ownership_provenance.create_owned_phi(
        rep,
        smallvec::smallvec![
            OwnershipPhiIncoming { edge: le, atom: vl },
            OwnershipPhiIncoming { edge: re, atom: vr }
        ],
    );
    b.function_mut().values[v].ownership_atom = Some(vphi).into();
    b.function_mut()
        .ownership_provenance
        .record_bundle(smallvec::smallvec![v], rep, Some(vphi));
    for (edge, atom) in [(le, vl), (re, vr)] {
        b.function_mut()
            .ownership_provenance
            .record_edge_action(
                edge,
                join,
                EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: atom,
                    result_phi: vphi,
                    destination_parameter: (members.len() + 1) as u16,
                },
            )
            .unwrap();
    }
    let mut la = lv;
    la.push(uvl);
    la.push(vvl);
    let mut ra = rv;
    ra.push(uvr);
    ra.push(vvr);
    b.terminate(
        left,
        Terminator::Jump {
            target: join,
            args: la.into_iter().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        right,
        Terminator::Jump {
            target: join,
            args: ra.into_iter().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        join,
        Terminator::Trap { code: 709 },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let function = module.functions.push(f);
    let mut incoming = vec![
        Incoming {
            edge: le,
            bundle: lb,
            unrelated: uvl,
        },
        Incoming {
            edge: re,
            bundle: rb,
            unrelated: uvr,
        },
    ];
    if reverse_declaration {
        incoming.reverse();
    }
    let w = Witness {
        module,
        declaration: Declaration {
            function,
            destination: join,
            members,
            unrelated: u,
            incoming,
        },
        left,
        right,
        whole,
        leaf,
        ul,
        ur,
        phi,
        empty: rb,
    };
    PairWitness {
        w,
        v,
        v_left: vvl,
        v_right: vvr,
        vl,
        vr,
        vphi,
    }
}

#[test]
fn k3b_two_owners_keep_opposite_residual_orders_and_actual_cuts() {
    for order in [false, true] {
        let p = valid_pair(order);
        let a = observe_two(&p.w.module, pair_declaration(&p)).unwrap();
        let l = a.relation().alternative(SumVariant::Left);
        let r = a.relation().alternative(SumVariant::Right);
        assert_eq!(l.logical_entries(), 3);
        assert_eq!(r.logical_entries(), 3);
        assert_eq!(l.group_position(), Some(0));
        assert_eq!(r.group_position(), Some(2));
        assert_eq!(l.group_owners(), &[p.w.whole]);
        assert!(r.group_owners().is_empty());
        assert_eq!(
            l.residual_cleanup(),
            vec![
                CleanupAction::ReleaseAtom(p.vphi),
                CleanupAction::ReleaseAtom(p.w.phi)
            ]
        );
        assert_eq!(
            r.residual_cleanup(),
            vec![
                CleanupAction::ReleaseAtom(p.w.phi),
                CleanupAction::ReleaseAtom(p.vphi)
            ]
        );
        assert_eq!(
            a.ordinary_validation_refuses(),
            ProvenanceError::ManagedBundleHasNoAtom(p.w.empty)
        );
    }
}
#[test]
fn k3b_both_actual_source_frames_and_two_phi_renames_are_bound() {
    let p = valid_pair(false);
    let a = observe_two(&p.w.module, pair_declaration(&p)).unwrap();
    for (e, v) in a.edges().iter().zip(a.additional_edges()) {
        assert_eq!(e.edge(), v.edge());
        assert_eq!(v.phi(), p.vphi);
        assert_eq!(e.cut(), e.source().position().unwrap());
        assert!(e.active_roots_preserved());
        if e.edge().source == p.w.left {
            assert_eq!(v.source(), p.vl);
            assert_eq!(v.value(), p.v_left);
            assert_eq!(
                v.source_cleanup(),
                vec![
                    CleanupAction::ReleaseAtom(p.vl),
                    CleanupAction::ReleaseAtom(p.w.ul),
                    CleanupAction::ReleaseAtom(p.w.whole)
                ]
            );
            assert_eq!(
                e.cleanup(),
                vec![
                    CleanupAction::ReleaseAtom(p.vphi),
                    CleanupAction::ReleaseAtom(p.w.phi),
                    CleanupAction::ReleaseAtom(p.w.whole)
                ]
            );
        } else {
            assert_eq!(v.source(), p.vr);
            assert_eq!(v.value(), p.v_right);
            assert_eq!(
                v.source_cleanup(),
                vec![
                    CleanupAction::ReleaseAtom(p.w.ur),
                    CleanupAction::ReleaseAtom(p.vr)
                ]
            );
            assert_eq!(
                e.cleanup(),
                vec![
                    CleanupAction::ReleaseAtom(p.w.phi),
                    CleanupAction::ReleaseAtom(p.vphi)
                ]
            );
            assert!(e.known_empty_marker_transported());
            assert!(e.source().whole_owner().is_none());
            assert_eq!(e.source().before_cleanup(), e.source().after_cleanup());
        }
    }
}
#[test]
fn k3b_original_single_owner_api_retains_its_bounded_refusal() {
    let p = valid_pair(false);
    let e = analyze(&p.w.module, clone_decl(&p.w.declaration))
        .err()
        .unwrap();
    assert!(
        e.to_string()
            .contains("complete destination group plus unrelated parameter required")
    );
}
#[test]
fn k3b_missing_additional_incoming_refuses() {
    let p = valid_pair(false);
    let mut d = pair_declaration(&p);
    d.incoming.pop();
    assert!(
        observe_two(&p.w.module, d)
            .err()
            .unwrap()
            .to_string()
            .contains("two unrelated destination/edge coverage differs")
    );
}
#[test]
fn k3b_duplicate_additional_edge_refuses() {
    let p = valid_pair(false);
    let mut d = pair_declaration(&p);
    d.incoming[1].edge = d.incoming[0].edge;
    assert!(
        observe_two(&p.w.module, d)
            .err()
            .unwrap()
            .to_string()
            .contains("two unrelated destination/edge coverage differs")
    );
}
#[test]
fn k3b_wrong_additional_actual_value_refuses() {
    let p = valid_pair(false);
    let mut d = pair_declaration(&p);
    d.incoming[0].unrelated = d.direct.incoming[0].unrelated;
    assert!(
        observe_two(&p.w.module, d)
            .err()
            .unwrap()
            .to_string()
            .contains("complete tuple/birth/unrelated direct binding differs")
    );
}
#[test]
fn k3b_additional_destination_alias_refuses() {
    let p = valid_pair(false);
    let mut d = pair_declaration(&p);
    d.additional = d.direct.unrelated;
    assert!(
        observe_two(&p.w.module, d)
            .err()
            .unwrap()
            .to_string()
            .contains("complete destination group plus unrelated parameter required")
    );
}
#[test]
fn k3b_wrong_additional_phi_incoming_refuses() {
    let mut p = valid_pair(false);
    let f = &mut p.w.module.functions[p.w.declaration.function];
    let (_, phi) = f
        .ownership_provenance
        .phis
        .iter_mut()
        .find(|(_, q)| q.result == p.vphi)
        .unwrap();
    phi.incoming[0].atom = p.w.ul;
    assert!(
        observe_two(&p.w.module, pair_declaration(&p))
            .err()
            .unwrap()
            .to_string()
            .contains("two unrelated phi incoming coverage differs")
    );
}
#[test]
fn k3b_missing_additional_phi_action_refuses() {
    let mut p = valid_pair(false);
    let f = &mut p.w.module.functions[p.w.declaration.function];
    f.ownership_provenance.edge_plans[0].actions.pop();
    assert!(
        observe_two(&p.w.module, pair_declaration(&p))
            .err()
            .unwrap()
            .to_string()
            .contains("two unrelated exact direct edge actions differ")
    );
}
#[test]
fn k3b_wrong_additional_action_parameter_refuses() {
    let mut p = valid_pair(false);
    let f = &mut p.w.module.functions[p.w.declaration.function];
    let action = &mut f.ownership_provenance.edge_plans[0].actions[1];
    if let EdgeOwnershipAction::MoveOwnedIntoPhi {
        destination_parameter,
        ..
    } = action
    {
        *destination_parameter -= 1;
    } else {
        panic!("expected real phi action");
    }
    assert!(
        observe_two(&p.w.module, pair_declaration(&p))
            .err()
            .unwrap()
            .to_string()
            .contains("two unrelated exact direct edge actions differ")
    );
}
fn additional_destination_metadata_control(mode: u8) {
    for order in [false, true] {
        let mut p = valid_pair(order);
        let trivial = p.w.module.representations.builtins.machine_i64;
        let f = &mut p.w.module.functions[p.w.declaration.function];
        if mode == 3 {
            let rep = f.values[p.v].representation;
            f.ownership_provenance
                .record_bundle(smallvec::smallvec![p.v], rep, Some(p.vphi));
        } else {
            let mut n = 0;
            for (_, bundle) in f.ownership_provenance.bundles.iter_mut() {
                if bundle.ownership_atom.expand() == Some(p.vphi) {
                    bundle.values.clear();
                    bundle.field_atoms.clear();
                    bundle.ownership_atom = None.into();
                    bundle.representation = trivial;
                    n += 1;
                }
            }
            assert_eq!(n, 1);
            if mode == 1 {
                f.ownership_provenance.atoms[p.vphi].representation = Some(trivial);
            }
            if mode == 2 {
                f.ownership_provenance.atoms[p.vphi].representation = None;
            }
        }
        baseline(&p.w);
        let error = observe_two(&p.w.module, pair_declaration(&p))
            .err()
            .unwrap();
        assert_eq!(
            error.to_string(),
            if mode == 0 || mode == 3 {
                "K3DirectJoin: unrelated phi needs one authoritative destination bundle"
            } else {
                "owned value has inconsistent atom metadata"
            }
        );
    }
}
#[test]
fn k3b_additional_summary_elided_correct_atom_refuses() {
    additional_destination_metadata_control(0);
}
#[test]
fn k3b_additional_summary_elided_wrong_atom_representation_refuses() {
    additional_destination_metadata_control(1);
}
#[test]
fn k3b_additional_summary_elided_none_representation_refuses() {
    additional_destination_metadata_control(2);
}
#[test]
fn k3b_additional_duplicate_authoritative_summary_refuses() {
    additional_destination_metadata_control(3);
}
fn frame_fault_control(fault: u8) {
    let p = valid_pair(false);
    let a = observe_two(&p.w.module, pair_declaration(&p)).unwrap();
    assert!(
        two_unrelated_join_fault_control(a, fault)
            .unwrap_err()
            .to_string()
            .contains("two unrelated actual frame/order/cut differs")
    );
}
#[test]
fn k3b_wrong_empty_cut_refuses_before_kernel() {
    frame_fault_control(0);
}
#[test]
fn k3b_unrelated_order_commutation_refuses_before_kernel() {
    frame_fault_control(1);
}
#[test]
fn k3b_other_alternative_frame_refuses_before_kernel() {
    frame_fault_control(2);
}

// SOURCE: K4a actual Case dispatch/read controls.
#[path = "k4_case_guard_tests.rs"]
mod k4_case_guard_tests;

#[cfg(test)]
#[path = "t3b_call_tests.rs"]
mod t3b_call_tests;
