//! PROPOSED: actual source-tag/whole-member facts, never mixed custody.
use super::p3b2b16b_source_raw_controls::build;
use super::*;
use crate::lir::ownership_validator::analyze_conditional_cut_relations;
use crate::lir::ownership_validator::variant_source_guards::{
    SourceGuardKind, analyze_guarded_source_relations,
};

#[test]
fn p3b2b16b_source_exact_named_arms_bind_actual_birth_tag_and_ordinal() {
    let f = build(false);
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let attempt = &a.attempts()[0];
    assert_eq!(attempt.incoming().len(), 3);
    let source_tag = f.g.module.functions[f.id].instructions[f.calls[0]].results[0];
    for row in attempt.incoming() {
        let guard = row.guard();
        assert_eq!(guard.key().function(), f.id);
        assert_eq!(guard.source_tag(), source_tag);
        assert_eq!(guard.discriminant(), Some(source_tag));
        match guard.original().successor_ordinal {
            0 => assert_eq!(guard.selected_variant(), Some(SumVariant::Left)),
            1 => assert_eq!(guard.selected_variant(), Some(SumVariant::Right)),
            2 => assert_eq!(guard.selected_variant(), None),
            _ => unreachable!(),
        }
    }
}

#[test]
fn p3b2b16b_source_default_does_not_manufacture_closed_tag_authority() {
    let f = build(false);
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let guard = a.attempts()[0]
        .incoming()
        .iter()
        .find(|r| r.guard().original().successor_ordinal == 2)
        .unwrap()
        .guard();
    assert_eq!(guard.kind(), SourceGuardKind::UnrestrictedDefault);
    assert_eq!(guard.arm_value(), None);
    assert!(guard.allows(SumVariant::Left) && guard.allows(SumVariant::Right));
}

#[test]
fn p3b2b16b_source_refinement_retains_both_complete_alternative_frames() {
    let f = build(false);
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let relation = a.attempts()[0].relation().unwrap();
    assert_eq!(relation.origins().len(), 4);
    assert_eq!(
        a.source().attempts()[0].relation().unwrap().origins().len(),
        6
    );
    for variant in [SumVariant::Left, SumVariant::Right] {
        let frame = relation.alternative(variant);
        assert_eq!(frame.group_position(), Some(2));
        assert!(frame.group_owners().is_empty());
        assert_eq!(frame.residual_cleanup().len(), 3);
    }
    assert!(!relation.custody_examined());
}

#[test]
fn p3b2b16b_source_every_member_has_actual_source_via_destination_binding() {
    let f = build(false);
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let function = &f.g.module.functions[f.id];
    let source = &function.instructions[f.calls[0]].results;
    let destination = &function.blocks[f.destination].params;
    for row in a.attempts()[0].incoming() {
        assert_eq!(row.members().len(), source.len());
        for member in row.members() {
            assert_eq!(member.source(), source[member.member()]);
            assert_eq!(member.destination(), destination[member.member()]);
            assert!(member.intermediate().is_some());
            assert_eq!(member.source_atom(), None);
            assert_eq!(member.destination_atom(), None);
        }
    }
}

#[test]
fn p3b2b16b_source_foreign_actual_call_tag_never_selects_source_variant() {
    let f = build(true);
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    assert_eq!(a.attempts()[0].relation().unwrap().origins().len(), 6);
    for row in a.attempts()[0].incoming() {
        assert_eq!(row.guard().selected_variant(), None);
        assert_ne!(
            row.guard().source_tag(),
            row.guard().discriminant().unwrap()
        );
        assert!(row.guard().allows(SumVariant::Left) && row.guard().allows(SumVariant::Right));
        if row.guard().original().successor_ordinal < 2 {
            assert_eq!(
                row.guard().kind(),
                SourceGuardKind::UnrestrictedDifferentTag
            );
        }
    }
}

#[test]
fn p3b2b16b_source_opposite_origins_keep_actual_cuts_and_uncorrelated_hold() {
    let f = super::p3b2b16b_raw_parent_controls::build(true);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let attempt = &a.attempts()[0];
    assert_eq!(attempt.incoming().len(), 3);
    assert!(attempt.relation().is_none() && !attempt.problems().is_empty());
    let foreign = attempt
        .incoming()
        .iter()
        .find(|r| r.guard().original().successor_ordinal == 1)
        .unwrap()
        .guard();
    assert_eq!(foreign.kind(), SourceGuardKind::UnrestrictedDifferentTag);
    assert_eq!(foreign.selected_variant(), None);
    let cuts = a.source().attempts()[0]
        .incoming()
        .iter()
        .map(|r| r.source().position())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(cuts, [1, 2].into_iter().collect());
}

#[test]
fn p3b2b16b_source_unnamed_arm_retains_both_variants() {
    let mut f = build(false);
    let Terminator::Switch { arms, .. } = &mut f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    arms[0].value = u64::MAX;
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let guard = a.attempts()[0]
        .incoming()
        .iter()
        .find(|r| r.guard().original().successor_ordinal == 0)
        .unwrap()
        .guard();
    assert_eq!(guard.kind(), SourceGuardKind::UnrestrictedUnnamedArm);
    assert_eq!(guard.selected_variant(), None);
    assert!(guard.allows(SumVariant::Left) && guard.allows(SumVariant::Right));
    assert_eq!(a.attempts()[0].relation().unwrap().origins().len(), 5);
}

#[test]
fn p3b2b16b_source_duplicate_arm_labels_do_not_issue_unique_guard() {
    let mut f = build(false);
    let Terminator::Switch { arms, .. } = &mut f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    arms[1].value = arms[0].value;
    OwnershipValidator::validate(&f.g.module).unwrap();
    // SOURCE: duplicate alternatives fail in the unchanged upstream checker.
    // This is parent refusal preservation, not new guard-layer coverage.
    let old = analyze_conditional_cut_relations(&f.g.module, f.id)
        .err()
        .unwrap();
    let actual = analyze_guarded_source_relations(&f.g.module, f.id)
        .err()
        .unwrap();
    assert!(format!("{old:#}").contains("P3B2CallResultTagGuard: duplicate Switch alternatives"));
    assert_eq!(format!("{actual:#}"), format!("{old:#}"));
}

#[test]
fn p3b2b16b_source_ordinary_constant_tag_is_not_the_source_tag_version() {
    let mut f = build(false);
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let value = b.append_instruction(
        f.entry,
        Instruction::IConst { value: 0 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.finish().unwrap();
    let Terminator::Switch { discriminant, .. } = &mut f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    *discriminant = value;
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    for row in a.attempts()[0].incoming() {
        assert_eq!(row.guard().selected_variant(), None);
        assert_eq!(row.guard().discriminant(), Some(value));
    }
}

#[test]
fn p3b2b16b_source_optional_analysis_keeps_old_parent_relation_exact() {
    let f = build(false);
    let old = analyze_conditional_cut_relations(&f.g.module, f.id).unwrap();
    let new = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    assert_eq!(old.attempts().len(), new.source().attempts().len());
    for (a, b) in old.attempts().iter().zip(new.source().attempts()) {
        assert_eq!(a.problems(), b.problems());
        assert_eq!(a.incoming().len(), b.incoming().len());
        assert_eq!(
            a.relation().unwrap().origins().len(),
            b.relation().unwrap().origins().len()
        );
        for variant in [SumVariant::Left, SumVariant::Right] {
            assert_eq!(
                a.relation().unwrap().alternative(variant),
                b.relation().unwrap().alternative(variant)
            );
        }
    }
}

#[test]
fn p3b2b16b_source_nongroup_remains_no_vacuous_certificate() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_guarded_source_relations(&g.module, id).unwrap();
    assert!(a.attempts().is_empty());
    assert!(a.source_tag_guards_examined());
    assert!(
        !a.mixed_issuers_examined()
            && !a.runtime_custody_examined()
            && !a.loop_transport_examined()
    );
}

#[test]
fn p3b2b16b_source_unknown_function_keeps_specific_parent_error() {
    let g = group(sum(Shape::I64, Shape::I64));
    let id = LirFunctionId::from_u32(100000);
    let old = analyze_conditional_cut_relations(&g.module, id)
        .err()
        .unwrap();
    let new = analyze_guarded_source_relations(&g.module, id)
        .err()
        .unwrap();
    assert_eq!(format!("{old:#}"), format!("{new:#}"));
}

#[test]
fn p3b2b16b_source_direct_edge_keeps_both_cases_and_no_intermediate_members() {
    let f = super::p3b2b15_raw_parent_controls::after();
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_guarded_source_relations(&f.g.module, f.id).unwrap();
    let attempt = a
        .attempts()
        .iter()
        .find(|x| x.relation().is_some())
        .unwrap();
    assert_eq!(attempt.incoming().len(), 1);
    let incoming = &attempt.incoming()[0];
    assert_eq!(
        incoming.guard().kind(),
        SourceGuardKind::UnrestrictedNonSwitch
    );
    assert_eq!(incoming.guard().discriminant(), None);
    assert_eq!(incoming.guard().selected_variant(), None);
    assert!(
        incoming.guard().allows(SumVariant::Left) && incoming.guard().allows(SumVariant::Right)
    );
    assert!(
        incoming
            .members()
            .iter()
            .all(|m| m.intermediate().is_none())
    );
    assert_eq!(attempt.relation().unwrap().origins().len(), 2);
}
