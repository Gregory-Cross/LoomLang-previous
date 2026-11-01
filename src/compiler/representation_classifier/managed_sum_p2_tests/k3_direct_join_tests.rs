//! SOURCE: real ordinary CallStatic results, direct ConstructSum alternatives,
//! complete raw SSA group edges and an ordinary U phi. Ordinary refusal stays.
use super::p3b2b16c_constructor_raw_controls as raw;
use super::*;
use crate::lir::function::{EnvironmentOrigin, OwnedOrigin};
use crate::lir::ids::{InstId, OwnershipAtomId, ValueBundleId};
use crate::lir::ownership_validator::{
    DirectConstructorJoinDeclaration as Declaration, DirectConstructorJoinIncoming as Incoming,
    analyze_direct_constructor_join as analyze, direct_join_fault_control,
};
use crate::lir::provenance::{
    BorrowRoot, CfgEdgeId, CleanupAction, EdgeOwnershipAction, OwnershipAtomSource,
    OwnershipPhiIncoming, ProvenanceError,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, BorrowSource, ParameterOwnership, ResultOwnership,
};
fn emit(
    b: &mut LirFunctionBuilder<'_>,
    entry: BlockId,
    schema: &MaterializedSumLayout,
    specs: &[(LirType, RepresentationId)],
    layout: MaterializedSumLayoutId,
    variant: SumVariant,
    payload: &[ValueId],
    input_bundle: ValueBundleId,
) -> (InstId, Vec<ValueId>, ValueBundleId) {
    let results = b.append_instruction(
        entry,
        Instruction::ConstructSum {
            layout,
            variant,
            payload: payload.iter().copied().collect(),
        },
        &specs.iter().map(|l| l.1).collect::<Vec<_>>(),
        &specs.iter().map(|l| l.0).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let inst = *b.function().blocks[entry].instructions.last().unwrap();
    let active = &schema.variant_regions[variant.ordinal()];
    let whole = (!active.owned_components.is_empty()).then(|| {
        b.function_mut().ownership_provenance.create_owned_atom(
            schema.representation,
            OwnershipAtomSource::SumConstruction { layout, variant },
        )
    });
    if let Some(atom) = whole {
        b.set_value_ownership(
            results[0],
            ValueOwnership::Owned {
                origin: OwnedOrigin::SumConstruction { layout, variant },
            },
        );
        b.function_mut().values[results[0]].ownership_atom = Some(atom).into();
    }
    for (index, &result) in results.iter().enumerate().skip(1) {
        if active.component_range.contains(&index) {
            let component = index - active.component_range.start;
            let source = payload[component];
            let environment = b.function().values[source].environment_origin;
            b.set_environment_origin(result, environment);
            if active.owned_components.contains(&(component as u16)) {
                let rep = b.function().values[source].representation;
                let atom = b
                    .function_mut()
                    .ownership_provenance
                    .create_projection_borrowed_atom(
                        rep,
                        BorrowRoot::OwnedAtom(whole.unwrap()),
                        None,
                        input_bundle,
                        component as u16,
                    );
                b.set_value_ownership(
                    result,
                    ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                );
                b.function_mut().values[result].ownership_atom = Some(atom).into();
            }
        } else {
            b.set_value_ownership(result, ValueOwnership::Consumed);
        }
    }
    let fields = results
        .iter()
        .map(|&v| b.function().values[v].ownership_atom)
        .collect();
    let bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            results.iter().copied().collect(),
            schema.representation,
            whole,
            fields,
        );
    (inst, results.to_vec(), bundle)
}

struct Witness {
    module: LirModule,
    declaration: Declaration,
    left: BlockId,
    right: BlockId,
    whole: OwnershipAtomId,
    leaf: OwnershipAtomId,
    ul: OwnershipAtomId,
    ur: OwnershipAtomId,
    phi: OwnershipAtomId,
    empty: ValueBundleId,
}
fn maker(
    module: &mut LirModule,
    rep: RepresentationId,
    borrowed_rep: RepresentationId,
) -> LirFunctionId {
    let mut f = LirFunction::new_runtime_shim(
        "k3.ordinary.retain.maker".into(),
        AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: module.representations.builtins.borrowed_environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed_rep,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Borrowed
                }
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation: rep,
                ownership: ResultOwnership::Produced
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    for (i, r) in [
        module.representations.builtins.borrowed_environment,
        borrowed_rep,
    ]
    .into_iter()
    .enumerate()
    {
        let v =
            b.append_block_parameter(entry, r, LirType::EnvironmentRef, SourceAnchor::default());
        b.annotate_declared_borrowed_entry_parameter(entry, i)
            .unwrap();
        b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
    }
    let source = b.function().blocks[entry].params[1];
    let v = b.append_instruction(
        entry,
        Instruction::Retain { value: source },
        &[rep],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let a = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(rep, OwnershipAtomSource::Retain);
    b.function_mut().values[v].ownership_atom = Some(a).into();
    b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
    b.function_mut()
        .ownership_provenance
        .record_bundle(smallvec::smallvec![v], rep, Some(a));
    b.terminate(
        entry,
        Terminator::Return {
            values: smallvec::smallvec![v],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    module.functions.push(f)
}
fn call(
    b: &mut LirFunctionBuilder<'_>,
    block: BlockId,
    callee: LirFunctionId,
    hidden: ValueId,
    borrowed: ValueId,
    rep: RepresentationId,
) -> (ValueId, OwnershipAtomId) {
    let v = b.append_instruction(
        block,
        Instruction::CallStatic {
            function: callee,
            args: smallvec::smallvec![hidden, borrowed],
        },
        &[rep],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    b.set_value_ownership(
        v,
        ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult,
        },
    );
    b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
    let a = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(rep, OwnershipAtomSource::CallResult);
    b.function_mut().values[v].ownership_atom = Some(a).into();
    b.function_mut()
        .ownership_provenance
        .record_bundle(smallvec::smallvec![v], rep, Some(a));
    (v, a)
}
fn fixture(reverse_declaration: bool) -> Witness {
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
    let mut la = lv;
    la.push(uvl);
    let mut ra = rv;
    ra.push(uvr);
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
    Witness {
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
    }
}
fn baseline(w: &Witness) {
    let error = crate::lir::validator::LirValidator::validate(&w.module).unwrap_err();
    assert_eq!(
        error.downcast_ref::<ProvenanceError>(),
        Some(&ProvenanceError::ManagedBundleHasNoAtom(w.empty)),
        "SOURCE K3 baseline actual first error: {error:#}; debug kind: {error:?}"
    );
}
#[test]
fn k3_direct_diamond_keeps_both_complete_frames_and_distinct_cuts() {
    let w = fixture(false);
    baseline(&w);
    let s = w.whole;
    let u = w.phi;
    let a = analyze(&w.module, w.declaration).unwrap();
    let left = a.relation().alternative(SumVariant::Left);
    let right = a.relation().alternative(SumVariant::Right);
    assert_eq!(left.logical_entries(), 2);
    assert_eq!(right.logical_entries(), 2);
    assert_eq!(left.group_position(), Some(0));
    assert_eq!(right.group_position(), Some(1));
    assert_eq!(left.group_owners(), &[s]);
    assert!(right.group_owners().is_empty());
    assert_eq!(left.residual_cleanup(), vec![CleanupAction::ReleaseAtom(u)]);
    assert_eq!(
        right.residual_cleanup(),
        vec![CleanupAction::ReleaseAtom(u)]
    );
    assert!(!a.runtime_custody_issued());
    assert!(!a.guard_case_liveness_examined());
    assert!(!a.full_function_ownership_examined());
}
#[test]
fn k3_complete_tuples_real_births_leaf_recipe_and_original_edge_bound() {
    let w = fixture(false);
    baseline(&w);
    let leaf = w.leaf;
    let left = w.left;
    let right = w.right;
    let ul = w.ul;
    let ur = w.ur;
    let a = analyze(&w.module, w.declaration).unwrap();
    assert_eq!(a.edges().len(), 2);
    for e in a.edges() {
        assert_eq!(e.edge().successor_ordinal, 0);
        assert_eq!(e.source().block(), e.edge().source);
        assert_eq!(e.source().components().len(), 4);
        assert_eq!(e.cut(), e.source().position().unwrap());
        assert!(e.active_roots_preserved());
        assert!(e.source().problems().is_empty());
        if e.edge().source == left {
            assert_eq!(e.source().owners()[0].atom(), leaf);
            assert_eq!(e.unrelated_source(), ul);
            assert!(!e.known_empty_marker_transported());
        } else {
            assert_eq!(e.edge().source, right);
            assert_eq!(e.unrelated_source(), ur);
            assert!(e.source().whole_owner().is_none());
            assert!(e.known_empty_marker_transported());
            assert_eq!(e.source().before_cleanup(), e.source().after_cleanup());
        }
    }
}
#[test]
fn k3_declaration_order_never_selects_a_cut_or_changes_a_frame() {
    for order in [false, true] {
        let w = fixture(order);
        baseline(&w);
        let a = analyze(&w.module, w.declaration).unwrap();
        assert_eq!(
            a.relation().alternative(SumVariant::Left).group_position(),
            Some(0)
        );
        assert_eq!(
            a.relation().alternative(SumVariant::Right).group_position(),
            Some(1)
        );
        assert_eq!(a.relation().origins().len(), 2);
    }
}
#[test]
fn k3_missing_incoming_fact_is_refused_from_valid_baseline() {
    let w = fixture(false);
    baseline(&w);
    let mut d = w.declaration;
    let good = analyze(&w.module, clone_decl(&d)).unwrap();
    assert_eq!(good.edges().len(), 2);
    d.incoming.pop();
    let e = analyze(&w.module, d).err().unwrap();
    assert!(e.to_string().contains("missing incoming edge fact"));
}
fn clone_decl(d: &Declaration) -> Declaration {
    Declaration {
        function: d.function,
        destination: d.destination,
        members: d.members.clone(),
        unrelated: d.unrelated,
        incoming: d
            .incoming
            .iter()
            .map(|i| Incoming {
                edge: i.edge,
                bundle: i.bundle,
                unrelated: i.unrelated,
            })
            .collect(),
    }
}
#[test]
fn k3_mismatched_cut_is_refused_by_actual_frame_guard() {
    let w = fixture(false);
    baseline(&w);
    let a = analyze(&w.module, w.declaration).unwrap();
    assert!(
        direct_join_fault_control(a, 0)
            .unwrap_err()
            .to_string()
            .contains("actual alternative frame/cut differs")
    );
}
#[test]
fn k3_wrong_owner_position_is_refused_by_actual_frame_guard() {
    let w = fixture(false);
    baseline(&w);
    let a = analyze(&w.module, w.declaration).unwrap();
    assert!(
        direct_join_fault_control(a, 1)
            .unwrap_err()
            .to_string()
            .contains("actual alternative frame/cut differs")
    );
}
#[test]
fn k3_wrong_alternative_frame_is_refused_by_actual_frame_guard() {
    let w = fixture(false);
    baseline(&w);
    let a = analyze(&w.module, w.declaration).unwrap();
    assert!(
        direct_join_fault_control(a, 2)
            .unwrap_err()
            .to_string()
            .contains("actual alternative frame/cut differs")
    );
}
#[test]
fn k3_wrong_tuple_bundle_is_refused_before_normalization() {
    let w = fixture(false);
    baseline(&w);
    let mut d = w.declaration;
    assert!(analyze(&w.module, clone_decl(&d)).is_ok());
    d.incoming[0].bundle = d.incoming[1].bundle;
    assert!(
        analyze(&w.module, d)
            .err()
            .unwrap()
            .to_string()
            .contains("complete tuple/birth/unrelated direct binding differs")
    );
}
#[test]
fn k3_wrong_unrelated_phi_source_is_refused() {
    let mut w = fixture(false);
    baseline(&w);
    assert!(analyze(&w.module, clone_decl(&w.declaration)).is_ok());
    let f = &mut w.module.functions[w.declaration.function];
    let p = f.ownership_provenance.phis.values_mut().next().unwrap();
    p.incoming[0].atom = w.ur;
    let e = analyze(&w.module, w.declaration).err().unwrap();
    assert!(
        e.to_string()
            .contains("unrelated phi incoming coverage differs")
    );
}
#[test]
fn k3_duplicate_edge_fact_is_refused() {
    let w = fixture(false);
    baseline(&w);
    let mut d = w.declaration;
    assert!(analyze(&w.module, clone_decl(&d)).is_ok());
    d.incoming[1].edge = d.incoming[0].edge;
    assert!(
        analyze(&w.module, d)
            .err()
            .unwrap()
            .to_string()
            .contains("incoming edge identity/coverage differs")
    );
}
#[test]
fn k3_ordinary_paths_keep_exact_first_empty_error() {
    let w = fixture(false);
    baseline(&w);
    let expected = ProvenanceError::ManagedBundleHasNoAtom(w.empty);
    let old = crate::lir::validator::LirValidator::validate(&w.module).unwrap_err();
    let old = format!("{old:#}");
    let a = analyze(&w.module, clone_decl(&w.declaration)).unwrap();
    assert_eq!(a.ordinary_validation_refuses(), expected);
    drop(a);
    for e in [
        crate::lir::ownership_validator::OwnershipValidator::validate(&w.module).unwrap_err(),
        crate::lir::validator::LirValidator::validate(&w.module).unwrap_err(),
    ] {
        assert_eq!(e.downcast_ref::<ProvenanceError>(), Some(&expected));
        assert_eq!(format!("{e:#}"), old);
    }
    assert_eq!(
        crate::lir::interpreter::Interpreter::validate(&w.module)
            .err()
            .unwrap(),
        format!("LIR validation failed before interpretation: {old}")
    );
    let e = crate::lir::validated::OwnershipValidatedLirModule::validate(w.module).unwrap_err();
    assert_eq!(format!("{e:#}"), old);
}

#[test]
fn k3_malformed_empty_inactive_lane_keeps_exact_upstream_shape_error() {
    let mut w = fixture(false);
    baseline(&w);
    assert!(analyze(&w.module, clone_decl(&w.declaration)).is_ok());
    let f = &mut w.module.functions[w.declaration.function];
    let bundle = w
        .declaration
        .incoming
        .iter()
        .find(|i| i.bundle == w.empty)
        .unwrap()
        .bundle;
    let inactive = f.ownership_provenance.bundles[bundle].values[1];
    f.values[inactive].ownership = ValueOwnership::Trivial;
    let upstream = crate::lir::validator::LirValidator::validate(&w.module).unwrap_err();
    assert_eq!(
        upstream.downcast_ref::<ProvenanceError>(),
        Some(&ProvenanceError::ManagedBundleHasNoAtom(w.empty))
    );
    let observed = analyze(&w.module, w.declaration).err().unwrap();
    assert_eq!(format!("{observed:#}"), format!("{upstream:#}"));
}

// SOURCE: Q49-F01 controls preserve a successful R1 observation and the exact
// ordinary empty gate, then alter only the destination U summary/atom metadata.
fn q49_destination_control(elide_summary: bool, atom_representation: u8) {
    for order in [false, true] {
        let mut w = fixture(order);
        baseline(&w);
        assert!(analyze(&w.module, clone_decl(&w.declaration)).is_ok());
        let trivial = w.module.representations.builtins.machine_i64;
        let f = &mut w.module.functions[w.declaration.function];
        if elide_summary {
            let mut elided = 0;
            for (_, bundle) in f.ownership_provenance.bundles.iter_mut() {
                if bundle.ownership_atom.expand() == Some(w.phi) {
                    bundle.values.clear();
                    bundle.field_atoms.clear();
                    bundle.ownership_atom = None.into();
                    bundle.representation = trivial;
                    elided += 1;
                }
            }
            assert_eq!(elided, 1);
        } else {
            let u = w.declaration.unrelated;
            let representation = f.values[u].representation;
            f.ownership_provenance.record_bundle(
                smallvec::smallvec![u],
                representation,
                Some(w.phi),
            );
        }
        match atom_representation {
            0 => {}
            1 => f.ownership_provenance.atoms[w.phi].representation = Some(trivial),
            2 => f.ownership_provenance.atoms[w.phi].representation = None,
            _ => unreachable!(),
        }
        // SOURCE: no different ordinary first error supplies the rejection.
        baseline(&w);
        let error = analyze(&w.module, w.declaration).err().unwrap();
        assert_eq!(
            error.to_string(),
            if atom_representation == 0 {
                "K3DirectJoin: unrelated phi needs one authoritative destination bundle"
            } else {
                "owned value has inconsistent atom metadata"
            }
        );
    }
}
#[test]
fn k3_u_phi_elided_summary_correct_atom_representation_refuses_before_normalization() {
    q49_destination_control(true, 0);
}
#[test]
fn k3_u_phi_elided_summary_wrong_atom_representation_refuses_before_normalization() {
    q49_destination_control(true, 1);
}
#[test]
fn k3_u_phi_elided_summary_none_atom_representation_refuses_before_normalization() {
    q49_destination_control(true, 2);
}
#[test]
fn k3_u_phi_duplicate_authoritative_destination_bundle_refuses_before_normalization() {
    q49_destination_control(false, 0);
}

// SOURCE: K3b optional two-unrelated-owner controls.
#[path = "k3_direct_join_tests/k3b_two_unrelated_tests.rs"]
mod k3b_two_unrelated_tests;
