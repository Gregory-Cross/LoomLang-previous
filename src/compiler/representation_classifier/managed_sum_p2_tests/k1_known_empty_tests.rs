//! SOURCE: K1 author controls on classifier layouts and lowerer-shaped LIR.
//! Positive frames retain every unrelated owner. Mutation negatives are
//! deliberately malformed metadata controls, never source-program positives.
use super::p3b2b16c_constructor_raw_controls::{self as raw, Built};
use super::*;
use crate::lir::function::ValueDefinition;
use crate::lir::ids::OwnershipAtomId;
use crate::lir::ownership_validator::analyze_known_empty_constructions as analyze;
use crate::lir::provenance::{CleanupAction, ProvenanceError};

fn built() -> Built {
    raw::build_with_empty_layout(true, true)
}
fn gate(b: &Built) -> String {
    let e = crate::lir::validator::LirValidator::validate(&b.g.module).unwrap_err();
    assert!(
        matches!(
            e.downcast_ref::<ProvenanceError>(),
            Some(ProvenanceError::ManagedBundleHasNoAtom(_))
        ),
        "{e:#}"
    );
    format!("{e:#}")
}
fn refused(b: &Built) {
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!("unexpected observation/marker"),
        Err(e) => e,
    };
    assert!(
        matches!(
            e.downcast_ref::<ProvenanceError>(),
            Some(ProvenanceError::ManagedBundleHasNoAtom(_))
        ),
        "{e:#}"
    );
}

#[test]
fn k1_direct_empty_construction_binds_exact_birth_bundle_layout_variant_tuple() {
    let b = built();
    gate(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.marker_count(), 1);
    assert!(matches!(
        a.ordinary_validation_refuses(),
        Some(ProvenanceError::ManagedBundleHasNoAtom(_))
    ));
    let m = a.marker(0).unwrap();
    assert_eq!(m.function(), b.function);
    assert_eq!(m.block(), b.entry);
    assert_eq!(m.instruction(), b.constructors[0]);
    assert_eq!(m.bundle(), b.bundles[0]);
    assert_eq!(m.layout(), b.layout);
    assert_eq!(m.variant(), SumVariant::Right);
    assert_eq!(m.values(), b.values[0]);
    assert!(a.marker(1).is_none());
}
#[test]
fn k1_cut_is_actual_position_after_both_unrelated_entry_owners() {
    let b = built();
    let a = analyze(&b.g.module, b.function).unwrap();
    let m = a.marker(0).unwrap();
    assert_eq!(m.position(), 2);
    assert_eq!(
        m.before_cleanup(),
        vec![
            CleanupAction::ReleaseAtom(b.other_atom),
            CleanupAction::ReleaseAtom(b.input_atom)
        ]
    );
}
#[test]
fn k1_cut_after_real_retain_is_three_without_commuting_owners() {
    let b = raw::build_with_empty_layout(false, true);
    gate(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    let m = a.marker(0).unwrap();
    assert_eq!(m.instruction(), b.constructors[1]);
    assert_eq!(m.position(), 3);
    assert_eq!(
        m.before_cleanup().first(),
        Some(&CleanupAction::ReleaseAtom(b.retained_atom))
    );
}
#[test]
fn k1_empty_marker_adds_no_owner_token_atom_or_cleanup_and_preserves_roots() {
    let b = built();
    let f = &b.g.module.functions[b.function];
    let counts = (
        f.ownership_provenance.atoms.len(),
        f.ownership_provenance.tokens.len(),
    );
    let a = analyze(&b.g.module, b.function).unwrap();
    let m = a.marker(0).unwrap();
    assert_eq!(m.before_cleanup(), m.after_cleanup());
    assert!(m.active_roots_preserved());
    assert_eq!(
        counts,
        (
            f.ownership_provenance.atoms.len(),
            f.ownership_provenance.tokens.len()
        )
    );
    assert!(!a.transport_examined());
    assert!(!a.runtime_custody_issued());
}
#[test]
fn k1_ordinary_ownership_lir_interpreter_and_storage_admission_keep_first_gate() {
    let b = built();
    let before = gate(&b);
    let old = OwnershipValidator::validate(&b.g.module).unwrap_err();
    assert_eq!(format!("{old:#}"), before);
    let _ = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(gate(&b), before);
    let e = match crate::lir::interpreter::Interpreter::validate(&b.g.module) {
        Ok(_) => panic!("ordinary interpreter admitted empty group"),
        Err(e) => e,
    };
    assert_eq!(
        e,
        format!("LIR validation failed before interpretation: {before}")
    );
    // The consuming validated wrapper is the only public storage input.
    let e = crate::lir::validated::OwnershipValidatedLirModule::validate(b.g.module).unwrap_err();
    assert_eq!(format!("{e:#}"), before);
}
#[test]
fn k1_trivial_layout_empty_construction_never_gets_managed_marker() {
    let b = raw::build(true);
    raw::valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.marker_count(), 0);
    assert!(a.ordinary_validation_refuses().is_none());
}
#[test]
fn k1_managed_active_constructions_never_get_empty_marker() {
    let b = raw::build_two_owned();
    raw::valid(&b);
    let a = analyze(&b.g.module, b.function).unwrap();
    assert_eq!(a.marker_count(), 0);
}
#[test]
fn k1_reordered_recorded_bundle_is_not_constructor_tuple() {
    let mut b = built();
    b.g.module.functions[b.function]
        .ownership_provenance
        .bundles[b.bundles[0]]
        .values
        .swap(1, 2);
    refused(&b);
}
#[test]
fn k1_stale_recorded_bundle_has_no_marker() {
    let mut b = built();
    let x = &mut b.g.module.functions[b.function]
        .ownership_provenance
        .bundles[b.bundles[0]];
    x.values.clear();
    x.field_atoms.clear();
    refused(&b);
}
#[test]
fn k1_duplicate_recorded_bundle_cannot_issue_two_markers() {
    let mut b = built();
    let f = &mut b.g.module.functions[b.function];
    let duplicate = f.ownership_provenance.bundles[b.bundles[0]].clone();
    f.ownership_provenance.bundles.push(duplicate);
    refused(&b);
}
#[test]
fn k1_active_payload_atom_disqualifies_empty_birth() {
    let mut b = built();
    let f = &mut b.g.module.functions[b.function];
    let Instruction::ConstructSum { payload, .. } = &f.instructions[b.constructors[0]].operation
    else {
        panic!()
    };
    let v = payload[0];
    f.values[v].ownership_atom = Some(b.other_atom).into();
    refused(&b);
}
#[test]
fn k1_active_result_atom_disqualifies_empty_birth() {
    let mut b = built();
    let v = *b.values[0].last().unwrap();
    b.g.module.functions[b.function].values[v].ownership_atom = Some(b.other_atom).into();
    refused(&b);
}
#[test]
fn k1_inactive_result_must_be_consumed_not_trivial() {
    let mut b = built();
    b.g.module.functions[b.function].values[b.values[0][1]].ownership = ValueOwnership::Trivial;
    refused(&b);
}
#[test]
fn k1_present_field_atom_keeps_upstream_missing_parent_gate() {
    let mut b = built();
    b.g.module.functions[b.function]
        .ownership_provenance
        .bundles[b.bundles[0]]
        .field_atoms[1] = Some(b.other_atom).into();
    refused(&b);
}
#[test]
fn k1_unknown_field_atom_error_still_precedes_missing_parent() {
    let mut b = built();
    b.g.module.functions[b.function]
        .ownership_provenance
        .bundles[b.bundles[0]]
        .field_atoms[1] = Some(OwnershipAtomId::from_u32(999999)).into();
    let old = crate::lir::validator::LirValidator::validate(&b.g.module).unwrap_err();
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!(),
        Err(e) => e,
    };
    assert!(matches!(
        e.downcast_ref::<ProvenanceError>(),
        Some(ProvenanceError::UnknownBundleFieldAtom { .. })
    ));
    assert_eq!(format!("{e:#}"), format!("{old:#}"));
}
#[test]
fn k1_field_arity_error_still_precedes_missing_parent() {
    let mut b = built();
    b.g.module.functions[b.function]
        .ownership_provenance
        .bundles[b.bundles[0]]
        .field_atoms
        .pop();
    let old = crate::lir::validator::LirValidator::validate(&b.g.module).unwrap_err();
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!(),
        Err(e) => e,
    };
    assert!(matches!(
        e.downcast_ref::<ProvenanceError>(),
        Some(ProvenanceError::BundleFieldAtomArityMismatch { .. })
    ));
    assert_eq!(format!("{e:#}"), format!("{old:#}"));
}
#[test]
fn k1_other_bundle_shape_checks_run_after_recognized_empty() {
    let mut b = built();
    let rep = b.g.module.representations.builtins.machine_i64;
    let f = &mut b.g.module.functions[b.function];
    let v = f.blocks[b.entry].params[1];
    let bad = f
        .ownership_provenance
        .record_bundle(smallvec::smallvec![v], rep, Some(b.other_atom));
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!(),
        Err(e) => e,
    };
    assert!(
        matches!(e.downcast_ref::<ProvenanceError>(),Some(ProvenanceError::TrivialBundleHasAtom(x))if *x==bad)
    );
}
#[test]
fn k1_label_or_forged_definition_cannot_name_a_cut() {
    let mut b = built();
    b.g.module.functions[b.function].values[b.values[0][0]].definition =
        ValueDefinition::BlockParameter {
            block: b.entry,
            index: 0,
        };
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!("forged SSA birth admitted"),
        Err(e) => e,
    };
    let old = crate::lir::validator::LirValidator::validate(&b.g.module).unwrap_err();
    assert_eq!(format!("{e:#}"), format!("{old:#}"));
}

// SOURCE: real complete CFG tuple transport, both physical sum tuples plus
// U and its retained copy. The payload source consumed by the owned sum is
// not forwarded as another owner. No live owner is silently dropped.
fn forwarded(two_edges: bool) -> (Built, crate::lir::ids::ValueBundleId) {
    let mut b = built();
    let bool_rep = b.g.module.representations.builtins.boolean;
    let f = &mut b.g.module.functions[b.function];
    let other = f.blocks[b.entry].params[3];
    let retained = f
        .values
        .iter()
        .find_map(|(v, d)| (d.ownership_atom.expand() == Some(b.retained_atom)).then_some(v))
        .unwrap();
    let args = b
        .values
        .iter()
        .flatten()
        .copied()
        .chain([other, retained])
        .collect::<Vec<_>>();
    f.blocks[b.entry].terminator = None;
    let mut builder = LirFunctionBuilder::new(f);
    let join = builder.create_block();
    let mut values = Vec::new();
    for &source in &args {
        let d = &builder.function().values[source];
        let (representation, ty, ownership, atom, environment) = (
            d.representation,
            d.lir_type,
            d.ownership,
            d.ownership_atom,
            d.environment_origin,
        );
        let v = builder.append_block_parameter(join, representation, ty, SourceAnchor::default());
        let out = &mut builder.function_mut().values[v];
        out.ownership = ownership;
        out.ownership_atom = atom;
        out.environment_origin = environment;
        values.push(v);
    }
    let operation = if two_edges {
        let x = builder.function().blocks[b.entry].params[1];
        let cond = builder.append_instruction(
            b.entry,
            Instruction::ICmp {
                cond: crate::lir::inst::IntCondition::Eq,
                lhs: x,
                rhs: x,
            },
            &[bool_rep],
            &[LirType::Bool],
            SourceAnchor::default(),
        )[0];
        Terminator::Branch {
            condition: cond,
            then_target: join,
            then_args: args.iter().copied().collect(),
            else_target: join,
            else_args: args.iter().copied().collect(),
        }
    } else {
        Terminator::Jump {
            target: join,
            args: args.iter().copied().collect(),
        }
    };
    builder
        .terminate(b.entry, operation, SourceAnchor::default())
        .unwrap();
    builder
        .terminate(join, Terminator::Trap { code: 1 }, SourceAnchor::default())
        .unwrap();
    let count = b.values[0].len();
    let rep = builder.function().ownership_provenance.bundles[b.bundles[0]].representation;
    let bundle = builder
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            values[..count].iter().copied().collect(),
            rep,
            None,
            values[..count].iter().map(|_| None.into()).collect(),
        );
    builder.finish().unwrap();
    (b, bundle)
}
#[test]
fn k1_real_block_parameters_do_not_inherit_a_marker() {
    let (b, bundle) = forwarded(false);
    gate(&b);
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!(),
        Err(e) => e,
    };
    assert!(
        matches!(e.downcast_ref::<ProvenanceError>(),Some(ProvenanceError::ManagedBundleHasNoAtom(x))if *x==bundle),
        "{e:#}"
    );
}
#[test]
fn k1_real_two_ordinal_phi_does_not_inherit_a_marker() {
    let (b, bundle) = forwarded(true);
    gate(&b);
    let e = match analyze(&b.g.module, b.function) {
        Ok(_) => panic!(),
        Err(e) => e,
    };
    assert!(
        matches!(e.downcast_ref::<ProvenanceError>(),Some(ProvenanceError::ManagedBundleHasNoAtom(x))if *x==bundle),
        "{e:#}"
    );
}
