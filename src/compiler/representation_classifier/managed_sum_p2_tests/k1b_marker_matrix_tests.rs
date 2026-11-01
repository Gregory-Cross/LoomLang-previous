//! SOURCE: K1b actual ordinary call/projection fixtures and hostile declarations.
//! No managed sum crosses an ABI. Atomless twins corrupt only recorded bundle
//! declarations; real producer result/root/owner annotations remain intact.
use super::p3b2b16c_constructor_raw_controls::{self as raw, Built};
use super::*;
use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueDefinition};
use crate::lir::ids::{InstId, OwnershipAtomId, ValueBundleId};
use crate::lir::ownership_validator::{
    analyze_constructor_source_publications, analyze_known_empty_constructions as analyze,
};
use crate::lir::provenance::{
    BorrowOrigin, BorrowRoot, CleanupAction, OwnershipAtomOrigin, OwnershipAtomSource,
    ProvenanceError,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, BorrowSource, ParameterOwnership, ResultOwnership,
};

struct Witness {
    b: Built,
    callee: LirFunctionId,
    call: InstId,
    call_input: ValueId,
    call_value: ValueId,
    call_atom: OwnershipAtomId,
    call_bundle: ValueBundleId,
    product_bundle: ValueBundleId,
    projection: InstId,
    projected: ValueId,
    projection_bundle: ValueBundleId,
    join: BlockId,
    forwarded: Vec<ValueId>,
    join_bundles: Vec<ValueBundleId>,
}

fn identity_callee(module: &mut LirModule, representation: RepresentationId) -> LirFunctionId {
    let mut f = LirFunction::new_runtime_shim(
        "k1b.ordinary.owned.identity".into(),
        AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: module.representations.builtins.borrowed_environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation,
                ownership: ResultOwnership::Produced,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut f);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    builder.append_block_parameter(
        entry,
        module.representations.builtins.borrowed_environment,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    builder
        .annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let v = builder.append_block_parameter(
        entry,
        representation,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    builder.set_value_ownership(
        v,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(1),
        },
    );
    builder.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
    let atom = builder
        .function_mut()
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::Parameter(1));
    builder.function_mut().values[v].ownership_atom = Some(atom).into();
    builder.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![v],
        representation,
        Some(atom),
    );
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec::smallvec![v],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    module.functions.push(f)
}

fn fixture() -> Witness {
    // SOURCE: ordinary-accepted raw constructor baseline, no managed empty birth.
    let mut b = raw::build(false);
    raw::valid(&b);
    let leaf = b.values[0][2];
    let representation = b.g.module.functions[b.function].values[leaf].representation;
    let callee = identity_callee(&mut b.g.module, representation);
    let product_representation =
        b.g.module.materialized_sum_layouts[b.layout].variant_regions[0].representation;
    let f = &mut b.g.module.functions[b.function];
    let hidden_environment = f.blocks[b.entry].params[0];
    let integer = f.blocks[b.entry].params[1];
    let other = f.blocks[b.entry].params[3];
    let retained_other = f
        .values
        .iter()
        .find_map(|(v, d)| (d.ownership_atom.expand() == Some(b.retained_atom)).then_some(v))
        .unwrap();
    let mut builder = LirFunctionBuilder::new(f);
    // SOURCE: an explicit authorized ordinary Retain supplies the consumed
    // call argument. The borrowed constructor leaf is not a second owner.
    let call_input = builder.append_instruction(
        b.entry,
        Instruction::Retain { value: leaf },
        &[representation],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let input_atom = builder
        .function_mut()
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::Retain);
    builder.function_mut().values[call_input].ownership_atom = Some(input_atom).into();
    builder.set_environment_origin(call_input, Some(EnvironmentOrigin::RcHeap));
    builder.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![call_input],
        representation,
        Some(input_atom),
    );
    let call_value = builder.append_instruction(
        b.entry,
        Instruction::CallStatic {
            function: callee,
            args: smallvec::smallvec![hidden_environment, call_input],
        },
        &[representation],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let call = *builder.function().blocks[b.entry]
        .instructions
        .last()
        .unwrap();
    // SOURCE: annotate_results' Produced convention, with the actual new atom.
    builder.set_value_ownership(
        call_value,
        ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult,
        },
    );
    builder.set_environment_origin(call_value, Some(EnvironmentOrigin::RcHeap));
    let call_atom = builder
        .function_mut()
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::CallResult);
    builder.function_mut().values[call_value].ownership_atom = Some(call_atom).into();
    let call_bundle = builder.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![call_value],
        representation,
        Some(call_atom),
    );
    // SOURCE: the ordinary flattened product (I64,F), followed by its actual
    // managed field projection. No sum identity or ABI custody is inferred.
    let product_bundle = builder
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            smallvec::smallvec![integer, call_value],
            product_representation,
            Some(call_atom),
            smallvec::smallvec![None.into(), Some(call_atom).into()],
        );
    let projected = builder.append_instruction(
        b.entry,
        Instruction::BorrowProjection { value: call_value },
        &[representation],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let projection = *builder.function().blocks[b.entry]
        .instructions
        .last()
        .unwrap();
    let projection_atom = builder
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(
            representation,
            BorrowRoot::OwnedAtom(call_atom),
            None,
            product_bundle,
            1,
        );
    builder.set_value_ownership(
        projected,
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    builder.set_environment_origin(projected, Some(EnvironmentOrigin::RcHeap));
    builder.function_mut().values[projected].ownership_atom = Some(projection_atom).into();
    let projection_bundle = builder.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![projected],
        representation,
        Some(projection_atom),
    );
    // SOURCE: every live owner and active lane crosses this real edge.
    // Inactive Consumed lanes remain their exact dominating SSA values in
    // the complete group declaration, as S0's retained-lane form requires.
    // Neither a consumed source nor inactive poison is passed as a new owner.
    let forwarded = b
        .values
        .iter()
        .flatten()
        .copied()
        .filter(|v| builder.function().values[*v].ownership != ValueOwnership::Consumed)
        .chain([other, retained_other, call_value, projected])
        .collect::<Vec<_>>();
    let join = builder.create_block();
    let mut params = Vec::new();
    for &source in &forwarded {
        let d = &builder.function().values[source];
        let (rep, ty, ownership, atom, environment) = (
            d.representation,
            d.lir_type,
            d.ownership,
            d.ownership_atom,
            d.environment_origin,
        );
        let v = builder.append_block_parameter(join, rep, ty, SourceAnchor::default());
        let d = &mut builder.function_mut().values[v];
        d.ownership = ownership;
        d.ownership_atom = atom;
        d.environment_origin = environment;
        params.push(v);
    }
    let mut join_bundles = Vec::new();
    for (index, values) in b.values.iter().enumerate() {
        let old = builder.function().ownership_provenance.bundles[b.bundles[index]].clone();
        let complete = values
            .iter()
            .map(|value| {
                if let Some(position) = forwarded.iter().position(|v| v == value) {
                    params[position]
                } else {
                    assert_eq!(
                        builder.function().values[*value].ownership,
                        ValueOwnership::Consumed
                    );
                    *value
                }
            })
            .collect::<Vec<_>>();
        let fields = complete
            .iter()
            .map(|v| builder.function().values[*v].ownership_atom)
            .collect();
        let bundle = builder
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                complete.iter().copied().collect(),
                old.representation,
                old.ownership_atom.expand(),
                fields,
            );
        join_bundles.push(bundle);
    }
    builder.function_mut().blocks[b.entry].terminator = None;
    builder
        .terminate(
            b.entry,
            Terminator::Jump {
                target: join,
                args: forwarded.iter().copied().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder
        .terminate(join, Terminator::Trap { code: 1 }, SourceAnchor::default())
        .unwrap();
    builder.finish().unwrap();
    Witness {
        b,
        callee,
        call,
        call_input,
        call_value,
        call_atom,
        call_bundle,
        product_bundle,
        projection,
        projected,
        projection_bundle,
        join,
        forwarded,
        join_bundles,
    }
}

fn baseline(w: &Witness) {
    OwnershipValidator::validate(&w.b.g.module).unwrap();
    crate::lir::validator::LirValidator::validate(&w.b.g.module).unwrap();
    let a = analyze(&w.b.g.module, w.b.function).unwrap();
    assert_eq!(a.marker_count(), 0);
    assert!(a.ordinary_validation_refuses().is_none());
    let f = &w.b.g.module.functions[w.b.function];
    let Terminator::Jump { target, args } =
        &f.blocks[w.b.entry].terminator.as_ref().unwrap().operation
    else {
        panic!()
    };
    assert_eq!(*target, w.join);
    assert_eq!(args.as_slice(), w.forwarded);
    assert_eq!(f.blocks[w.join].params.len(), w.forwarded.len());
    assert_eq!(w.join_bundles.len(), w.b.values.len());
    for (group, original) in w.join_bundles.iter().zip(&w.b.values) {
        let expected = original
            .iter()
            .map(|v| {
                if let Some(i) = w.forwarded.iter().position(|x| x == v) {
                    f.blocks[w.join].params[i]
                } else {
                    assert_eq!(f.values[*v].ownership, ValueOwnership::Consumed);
                    *v
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(
            f.ownership_provenance.bundles[*group].values.as_slice(),
            expected
        );
    }
    assert!(
        w.forwarded
            .iter()
            .all(|v| f.values[*v].ownership != ValueOwnership::Consumed)
    );
    let sources = analyze_constructor_source_publications(&w.b.g.module, w.b.function).unwrap();
    let parent = f.ownership_provenance.bundles[w.b.bundles[0]]
        .ownership_atom
        .expand()
        .unwrap();
    assert_eq!(
        sources.final_cleanup().unwrap(),
        vec![
            CleanupAction::ReleaseAtom(w.call_atom),
            CleanupAction::ReleaseAtom(w.b.retained_atom),
            CleanupAction::ReleaseAtom(w.b.other_atom),
            CleanupAction::ReleaseAtom(parent)
        ]
    );
}

fn erase_declaration_atoms(w: &mut Witness, bundle: ValueBundleId) {
    let b = &mut w.b.g.module.functions[w.b.function]
        .ownership_provenance
        .bundles[bundle];
    b.ownership_atom = None.into();
    for a in &mut b.field_atoms {
        *a = None.into();
    }
}
fn no_marker_at_upstream_gate(w: &Witness, bundle: ValueBundleId) -> String {
    let old = crate::lir::validator::LirValidator::validate(&w.b.g.module).unwrap_err();
    assert!(
        matches!(old.downcast_ref::<ProvenanceError>(),Some(ProvenanceError::ManagedBundleHasNoAtom(x))if *x==bundle),
        "{old:#}"
    );
    let e = match analyze(&w.b.g.module, w.b.function) {
        Ok(_) => panic!("nonconstructor acquired marker"),
        Err(e) => e,
    };
    assert_eq!(format!("{e:#}"), format!("{old:#}"));
    format!("{e:#}")
}

#[test]
fn k1b_actual_owned_call_result_and_complete_owner_edge_are_valid_no_marker() {
    let w = fixture();
    baseline(&w);
    let f = &w.b.g.module.functions[w.b.function];
    assert!(
        matches!(&f.instructions[w.call].operation,Instruction::CallStatic{function,args}if *function==w.callee && args.as_slice()==[f.blocks[w.b.entry].params[0],w.call_input])
    );
    assert_eq!(f.instructions[w.call].results.as_slice(), [w.call_value]);
    assert!(
        matches!(f.values[w.call_value].definition,ValueDefinition::InstructionResult{instruction,index:0}if instruction==w.call)
    );
    assert!(matches!(
        f.ownership_provenance.atoms[w.call_atom].origin,
        OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::CallResult,
            ..
        }
    ));
    assert!(
        w.b.g.module.functions[w.callee]
            .abi_signature
            .sum_groups
            .is_empty()
    );
    println!(
        "SOURCE actual CallStatic/Produced result; no ConstructSum birth; no marker; every live owner forwarded"
    );
}
#[test]
fn k1b_atomless_actual_call_result_declaration_keeps_exact_missing_atom_reason() {
    let mut w = fixture();
    baseline(&w);
    let bundle = w.call_bundle;
    let actual = w.call_atom;
    erase_declaration_atoms(&mut w, bundle);
    assert_eq!(
        w.b.g.module.functions[w.b.function].values[w.call_value]
            .ownership_atom
            .expand(),
        Some(actual)
    );
    println!(
        "SOURCE actual call result, only bundle declaration corrupted: {}",
        no_marker_at_upstream_gate(&w, bundle)
    );
}
#[test]
fn k1b_actual_product_borrow_projection_and_root_survive_complete_edge_no_marker() {
    let w = fixture();
    baseline(&w);
    let f = &w.b.g.module.functions[w.b.function];
    assert!(
        matches!(f.instructions[w.projection].operation,Instruction::BorrowProjection{value}if value==w.call_value)
    );
    assert_eq!(
        f.instructions[w.projection].results.as_slice(),
        [w.projected]
    );
    let atom = f.values[w.projected].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Borrowed { region } = f.ownership_provenance.atoms[atom].origin else {
        panic!()
    };
    let data = &f.ownership_provenance.regions[region];
    assert_eq!(data.root, BorrowRoot::OwnedAtom(w.call_atom));
    assert!(
        matches!(data.origin,BorrowOrigin::Projection{source,component:1}if source==w.product_bundle)
    );
    println!(
        "SOURCE actual BorrowProjection; exact product field/root; no construction birth; no marker"
    );
}
#[test]
fn k1b_atomless_actual_projection_declaration_keeps_exact_missing_atom_reason() {
    let mut w = fixture();
    baseline(&w);
    let bundle = w.projection_bundle;
    let atom = w.b.g.module.functions[w.b.function].values[w.projected].ownership_atom;
    erase_declaration_atoms(&mut w, bundle);
    assert_eq!(
        w.b.g.module.functions[w.b.function].values[w.projected].ownership_atom,
        atom
    );
    println!(
        "SOURCE actual projection, only bundle declaration corrupted: {}",
        no_marker_at_upstream_gate(&w, bundle)
    );
}
#[test]
fn k1b_call_and_projection_refusals_keep_interpreter_and_storage_first_error() {
    for projection in [false, true] {
        let mut w = fixture();
        baseline(&w);
        let bundle = if projection {
            w.projection_bundle
        } else {
            w.call_bundle
        };
        erase_declaration_atoms(&mut w, bundle);
        let old = no_marker_at_upstream_gate(&w, bundle);
        let error = match crate::lir::interpreter::Interpreter::validate(&w.b.g.module) {
            Ok(_) => panic!("ordinary admission"),
            Err(e) => e,
        };
        assert_eq!(
            error,
            format!("LIR validation failed before interpretation: {old}")
        );
        let e =
            crate::lir::validated::OwnershipValidatedLirModule::validate(w.b.g.module).unwrap_err();
        assert_eq!(format!("{e:#}"), old);
    }
}
#[test]
fn k1b_mismatched_variant_parent_lineage_from_valid_constructor_has_no_marker() {
    let mut w = fixture();
    baseline(&w);
    let f = &mut w.b.g.module.functions[w.b.function];
    let parent = f.ownership_provenance.bundles[w.b.bundles[0]]
        .ownership_atom
        .expand()
        .unwrap();
    let OwnershipAtomOrigin::Owned {
        token,
        source:
            OwnershipAtomSource::SumConstruction {
                layout,
                variant: SumVariant::Left,
            },
    } = f.ownership_provenance.atoms[parent].origin
    else {
        panic!()
    };
    assert!(matches!(
        f.instructions[w.b.constructors[0]].operation,
        Instruction::ConstructSum {
            variant: SumVariant::Left,
            ..
        }
    ));
    let source = OwnershipAtomSource::SumConstruction {
        layout,
        variant: SumVariant::Right,
    };
    f.ownership_provenance.atoms[parent].origin = OwnershipAtomOrigin::Owned { token, source };
    f.ownership_provenance.tokens[token].source = source;
    // SOURCE: legacy ownership/structural validation accepts this hostile
    // metadata. The optional constructor issuer must hold its source proof.
    crate::lir::validator::LirValidator::validate(&w.b.g.module).unwrap();
    let sources = analyze_constructor_source_publications(&w.b.g.module, w.b.function).unwrap();
    let publication = sources
        .publications()
        .iter()
        .find(|p| p.instruction() == w.b.constructors[0])
        .unwrap();
    assert_eq!(
        publication.state(),
        crate::lir::ownership_validator::ConstructorPublicationState::Held
    );
    assert_eq!(
        publication.problems(),
        ["P3ConstructorSource: actual construction whole owner/token/origin differs".to_string()]
    );
    assert!(publication.position().is_none());
    assert!(publication.whole_owner().is_none());
    let a = analyze(&w.b.g.module, w.b.function).unwrap();
    assert_eq!(a.marker_count(), 0);
    assert!(a.marker(0).is_none());
    assert!(a.ordinary_validation_refuses().is_none());
    println!(
        "SOURCE mismatched ConstructSum/parent variant; legacy validation unchanged; constructor source HELD: {}",
        publication.problems()[0]
    );
}
#[test]
fn k1b_real_present_parent_construction_is_not_a_zero_width_marker() {
    let w = fixture();
    baseline(&w);
    let f = &w.b.g.module.functions[w.b.function];
    let b = &f.ownership_provenance.bundles[w.b.bundles[0]];
    let parent = b.ownership_atom.expand().unwrap();
    assert_eq!(f.values[b.values[0]].ownership_atom.expand(), Some(parent));
    assert!(f.ownership_provenance.atoms.get(parent).is_some());
    assert_eq!(
        analyze(&w.b.g.module, w.b.function).unwrap().marker_count(),
        0
    );
    println!("SOURCE actual owned parent retained in physical frame; zero-width marker not issued");
}
#[test]
fn k1b_present_parent_in_empty_declaration_borrows_real_atom_but_issues_no_marker() {
    // SOURCE: valid K1observation baseline; ordinary validation intentionally
    // refuses this direct managed empty until activation (MS4/MS5).
    let mut b = raw::build_with_empty_layout(false, true);
    let before = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(before.marker_count(), 1);
    assert!(matches!(
        before.ordinary_validation_refuses(),
        Some(ProvenanceError::ManagedBundleHasNoAtom(_))
    ));
    drop(before);
    let f = &mut b.g.module.functions[b.function];
    let counts = (
        f.ownership_provenance.atoms.len(),
        f.ownership_provenance.tokens.len(),
    );
    let real_parent = f.ownership_provenance.bundles[b.bundles[0]]
        .ownership_atom
        .expand()
        .unwrap();
    assert!(
        f.ownership_provenance.bundles[b.bundles[1]]
            .ownership_atom
            .is_none()
    );
    f.ownership_provenance.bundles[b.bundles[1]].ownership_atom = Some(real_parent).into();
    // This hostile declaration aliases a real OTHER birth. It allocates no
    // sentinel/empty owner and gives the empty tag no physical obligation.
    assert_eq!(
        counts,
        (
            f.ownership_provenance.atoms.len(),
            f.ownership_provenance.tokens.len()
        )
    );
    assert!(f.values[b.values[1][0]].ownership_atom.is_none());
    crate::lir::validator::LirValidator::validate(&b.g.module).unwrap();
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.marker_count(), 0);
    assert!(a.ordinary_validation_refuses().is_none());
    println!(
        "SOURCE hostile present-parent declaration aliases actual nonempty birth; legacy metadata acceptance unchanged; no marker"
    );
}
