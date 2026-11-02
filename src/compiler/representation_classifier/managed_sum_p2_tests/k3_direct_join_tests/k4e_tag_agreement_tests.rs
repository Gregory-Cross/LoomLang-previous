//! SOURCE Q59-F01: fresh local L2, genuine owning drop-glue producer, unchanged canonical ABI L1.
use super::*;
use crate::lir::function::{FunctionOrigin, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{LirFunctionId, MaterializedSumLayoutId};
use crate::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};
fn fresh_local(
    order: bool,
    reverse_arms: bool,
) -> (
    TransferWitness,
    MaterializedSumLayoutId,
    MaterializedSumLayoutId,
    LirFunctionId,
) {
    let mut t = report_fixture(order);
    let observation = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    assert!(
        observation
            .paths()
            .iter()
            .all(|p| p.default_unreachable_for_checked_constructor())
    );
    let old = observation.source().source().source().edges()[0]
        .source()
        .layout();
    drop(observation);
    let original = t.c.p.w.module.materialized_sum_layouts[old].clone();
    let fresh =
        t.c.p
            .w
            .module
            .materialized_sum_layouts
            .push(original.clone());
    assert_ne!(fresh, old);
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut t.c.p.w.module).unwrap();
    let glue = t.c.p.w.module.sum_drop_glue_by_layout[fresh].unwrap();
    assert!(
        matches!(t.c.p.w.module.functions[glue].origin,FunctionOrigin::SumDropGlue {layout}if layout==fresh)
    );
    assert!(
        t.c.p.w.module.functions[glue]
            .abi_signature
            .sum_groups
            .is_empty()
    );
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let mut constructors = 0;
    for (_, i) in f.instructions.iter_mut() {
        if let Instruction::ConstructSum { layout, .. } = &mut i.operation {
            if *layout == old {
                *layout = fresh;
                constructors += 1;
            }
        }
    }
    assert_eq!(constructors, 2);
    for (_, v) in f.values.iter_mut() {
        if let ValueOwnership::Owned {
            origin: OwnedOrigin::SumConstruction { layout, .. },
        } = &mut v.ownership
        {
            if *layout == old {
                *layout = fresh;
            }
        }
    }
    for (_, a) in f.ownership_provenance.atoms.iter_mut() {
        if let OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::SumConstruction { layout, .. },
            ..
        } = &mut a.origin
        {
            if *layout == old {
                *layout = fresh;
            }
        }
    }
    for (_, token) in f.ownership_provenance.tokens.iter_mut() {
        if let OwnershipAtomSource::SumConstruction { layout, .. } = &mut token.source {
            if *layout == old {
                *layout = fresh;
            }
        }
    }
    for (_, consume) in f.ownership_provenance.sum_consumes.iter_mut() {
        if consume.layout == old {
            consume.layout = fresh;
        }
    }
    assert!(f.ownership_provenance.same_variant_sum_phis.is_empty());
    for (_, b) in f.blocks.iter_mut() {
        if let Some(term) = &mut b.terminator {
            if let Terminator::AbortInvalidSumTag { layout, .. } = &mut term.operation {
                if *layout == old {
                    *layout = fresh;
                }
            }
        }
    }
    if reverse_arms {
        let Terminator::Switch { arms, .. } = &mut f.blocks[t.c.p.w.declaration.destination]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        else {
            unreachable!()
        };
        arms.reverse();
    }
    assert_eq!(t.c.p.w.module.materialized_sum_layouts[old], original);
    baseline(&t.c.p.w);
    let valid = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    assert_eq!(valid.paths().len(), 2);
    assert!(
        valid
            .paths()
            .iter()
            .all(|p| p.default_unreachable_for_checked_constructor())
    );
    assert!(
        valid
            .source()
            .source()
            .source()
            .edges()
            .iter()
            .all(|e| e.source().layout() == fresh)
    );
    drop(valid);
    (t, old, fresh, glue)
}
fn retagged(order: bool, reverse_arms: bool, tags: (u8, u8), defaults: bool) {
    let (mut t, old, fresh, glue) = fresh_local(order, reverse_arms);
    let old_schema = t.c.p.w.module.materialized_sum_layouts[old].clone();
    t.c.p.w.module.materialized_sum_layouts[fresh].tag.left = tags.0;
    t.c.p.w.module.materialized_sum_layouts[fresh].tag.right = tags.1;
    t.c.p.w.module.materialized_sum_layouts[fresh]
        .validate(
            &t.c.p.w.module.representations.entries,
            t.c.p.w.module.target_data_layout(),
        )
        .unwrap();
    let join = t.c.p.w.declaration.destination;
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let Terminator::Switch { arms, .. } =
        &mut f.blocks[join].terminator.as_mut().unwrap().operation
    else {
        unreachable!()
    };
    for arm in arms {
        arm.value = u64::from(if arm.target == t.c.left {
            tags.0
        } else {
            assert_eq!(arm.target, t.c.right);
            tags.1
        });
    }
    let f = &mut t.c.p.w.module.functions[glue];
    let entry = f.entry_block.unwrap();
    let Terminator::Switch { arms, .. } =
        &mut f.blocks[entry].terminator.as_mut().unwrap().operation
    else {
        unreachable!()
    };
    for arm in arms {
        arm.value = u64::from(if arm.value == u64::from(SumVariant::Left.tag()) {
            tags.0
        } else {
            assert_eq!(arm.value, u64::from(SumVariant::Right.tag()));
            tags.1
        });
    }
    assert_eq!(t.c.p.w.module.materialized_sum_layouts[old], old_schema);
    baseline(&t.c.p.w);
    let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let Terminator::Switch {
        arms,
        default_target,
        ..
    } = &f.blocks[join].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    for variant in [SumVariant::Left, SumVariant::Right] {
        let selected = arms
            .iter()
            .find(|a| a.value == u64::from(variant.tag()))
            .map(|a| a.target)
            .unwrap_or(*default_target);
        if defaults {
            assert_eq!(selected, *default_target);
        } else {
            assert_eq!(
                selected,
                if variant == SumVariant::Left {
                    t.c.right
                } else {
                    t.c.left
                }
            );
        }
    }
    let error = joins(&t.c.p.w.module, pair_declaration(&t.c.p))
        .err()
        .unwrap();
    assert_eq!(
        error.to_string(),
        "K4ConditionalJoinReports: actual ConstructSum emitted tags disagree with local layout"
    );
    println!(
        "SOURCE Q59-F01 tags={tags:?} source_order={order} reverse_arms={reverse_arms}: valid ordinary baseline; exact emitted-tag premise refusal; no correspondence/default-infeasible report issued"
    );
}
#[test]
fn k4e_r1_fresh_canonical_local_layout_keeps_named_edges_and_infeasible_default() {
    for order in [false, true] {
        for arms in [false, true] {
            let (t, _, _, _) = fresh_local(order, arms);
            let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
            assert!(
                a.paths()
                    .iter()
                    .all(|p| p.default_unreachable_for_checked_constructor())
            );
            assert!(!a.full_function_ownership_examined());
            assert!(!a.runtime_custody_issued());
        }
    }
}
#[test]
fn k4e_r1_shifted_local_tags_hold_both_claims_in_both_source_and_arm_orders() {
    for order in [false, true] {
        for arms in [false, true] {
            retagged(order, arms, (2, 3), true);
        }
    }
}
#[test]
fn k4e_r1_swapped_local_tags_hold_both_claims_in_both_source_and_arm_orders() {
    for order in [false, true] {
        for arms in [false, true] {
            retagged(order, arms, (1, 0), false);
        }
    }
}
