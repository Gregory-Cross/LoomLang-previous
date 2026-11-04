use super::*;

// These are the host scalar-layout operands used by R16_VISIT.json. This
// compile-time control works even while the shared native run slot is busy.
#[cfg(all(target_arch = "x86_64", target_env = "gnu", target_os = "windows"))]
const _: () = {
    assert!(size_of::<WorkFact>() == 24);
    assert!(size_of::<WorkRule>() == 16);
    assert!(size_of::<WorkUse>() == 24);
    assert!(size_of::<usize>() == 8);
};

fn worklist_blocked_argument() -> PrivateCallableMaterializedV5CandidateV1 {
    let (mut module, ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
    let owner = ordinals[0].0;
    let input = module.definitions[owner].root;
    let signature = module.node_semantic_signatures[input].clone();
    let root = module.graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: owner,
            args: input,
        },
        SourceAnchor::Synthetic,
    );
    module.node_semantic_signatures[root] = signature;
    module.graph.application_argument_counts[root] = Some(1);
    module.definitions[owner].root = root;
    module.callable_topology = None;
    fixture(module, ordinals)
}

fn reset(resolved: &Resolved, overlay: &mut Overlay) {
    for (d, def) in overlay.definitions.iter_mut().enumerate() {
        for (r, row) in def.rows.iter_mut().enumerate() {
            row.fact = Fact {
                may_execute: r == 0,
                may_continue: matches!(
                    resolved.predecessor.definitions[d].records[r].kind,
                    plan::Kind::Leaf
                ) | resolved.product.definitions[d].as_ref().unwrap().rows[r]
                    .as_ref()
                    .unwrap()
                    .control
                    .is_some(),
            };
            if row.invocation.is_some() {
                row.invocation = Some(Fact::default());
            }
        }
    }
}
#[test]
fn i3b_ea3e_worklist_exact_sweep_bytes_controls_cycles_calls() {
    stack512(|| {
        for candidate in [
            worklist_blocked_argument(),
            nested_composition(false),
            nested_composition(true),
            nontrivial_chain(),
            traversal(true, false, false),
            traversal(false, false, true),
            traversal_full(false, false, false, true, false),
            iteration(),
            textual("forward_call"),
            textual("textual_source_scalar"),
        ] {
            let resolved = resolve(candidate);
            for reverse in [false, true] {
                let scope = Scope::new(Limits::default()).unwrap();
                let actual = construct(&scope, &resolved, reverse).unwrap();
                let expected_scope = Scope::new(Limits::default()).unwrap();
                let mut expected = construct(&expected_scope, &resolved, !reverse).unwrap();
                reset(&resolved, &mut expected);
                fixed_point_sweep(
                    &expected_scope,
                    &resolved,
                    &mut expected.definitions,
                    reverse,
                    &mut Meter::new(),
                )
                .unwrap();
                let a = identity(&scope, &resolved, &actual).unwrap();
                let b = identity(&expected_scope, &resolved, &expected).unwrap();
                assert_eq!(a.bytes.as_ref(), b.bytes.as_ref());
                for (ad, bd) in actual.definitions.iter().zip(expected.definitions.iter()) {
                    for (ar, br) in ad.rows.iter().zip(bd.rows.iter()) {
                        assert_eq!(ar.fact, br.fact);
                        assert_eq!(ar.invocation, br.invocation);
                    }
                }
            }
        }
    });
}

#[test]
fn i3b_ea3e_worklist_seeded_conjunction_cycles_and_wide_fanin() {
    // Exhaust seeds and compare both schedules with a deliberately simple
    // repeated rule oracle. Duplicate inputs and parallel uses are intentional.
    for mask in 0usize..16 {
        for reverse in [false, true] {
            let scope = Scope::new(Limits::default()).unwrap();
            let before = scope.snapshot().live;
            let mut work = Worklist::new(&scope);
            let mut expected = [false; 12];
            for (i, bit) in expected.iter_mut().enumerate() {
                *bit = i < 4 && mask & (1 << i) != 0;
                work.fact(&scope, *bit).unwrap();
            }
            let rules: &[(&[usize], usize)] = &[
                (&[0], 4),
                (&[1], 4),
                (&[2], 4),
                (&[3], 4),
                (&[4, 5], 6),
                (&[0, 1], 5),
                (&[6], 7),
                (&[7], 6),
                (&[8], 9),
                (&[9], 8),
                (&[], 10),
                (&[10, 10], 11),
            ];
            let mut meter = Meter::new();
            for &(ins, out) in rules {
                work.rule(&scope, &mut meter, ins, out).unwrap();
            }
            loop {
                let mut changed = false;
                for &(ins, out) in rules {
                    if ins.iter().all(|&i| expected[i]) && !expected[out] {
                        expected[out] = true;
                        changed = true;
                    }
                }
                if !changed {
                    break;
                }
            }
            work.run(&scope, &mut meter, reverse).unwrap();
            assert_eq!(
                work.facts.iter().map(|f| f.value).collect::<Vec<_>>(),
                expected
            );
            assert!(!work.facts[8].value && !work.facts[9].value);
            assert!(meter.counts[R::FixedPointQueueOperations as usize] < 200);
            drop(work);
            assert_eq!(scope.snapshot().live, before);
        }
    }
}

#[test]
fn i3b_ea3e_worklist_chains_orders_linear_and_refusal_cleanup() {
    for n in [
        1usize, 31, 298, 299, 300, 413, 414, 415, 559, 560, 561, 1024,
    ] {
        for order in 0..3 {
            for reverse in [false, true] {
                let scope = Scope::new(Limits::default()).unwrap();
                let mut work = Worklist::new(&scope);
                for i in 0..n {
                    work.fact(&scope, i == 0).unwrap();
                }
                let mut meter = Meter::new();
                let mut indices: Vec<_> = (1..n).collect();
                if order == 1 {
                    indices.reverse();
                }
                if order == 2 {
                    indices.sort_by_key(|i| i.wrapping_mul(7919) % n);
                }
                for i in indices {
                    work.rule(&scope, &mut meter, &[i - 1], i).unwrap();
                }
                work.run(&scope, &mut meter, reverse).unwrap();
                assert!(work.facts.iter().all(|f| f.value));
                assert_eq!(meter.counts[R::FactRefinements as usize], n - 1);
                assert!(meter.counts[R::FixedPointQueueOperations as usize] <= 9 * n);
            }
        }
    }
    for limit in 0..20 {
        let scope = Scope::new(Limits::default()).unwrap();
        let before = scope.snapshot().live;
        let result = (|| {
            let mut work = Worklist::new(&scope);
            work.fact(&scope, true)?;
            work.fact(&scope, false)?;
            let mut meter = Meter::with_limit(R::FixedPointQueueOperations, limit);
            work.rule(&scope, &mut meter, &[0], 1)?;
            work.run(&scope, &mut meter, false)
        })();
        if let Err(error) = result {
            assert_eq!(
                error,
                Error::EndpointLimit {
                    resource: R::FixedPointQueueOperations,
                    limit
                }
            );
        }
        assert_eq!(scope.snapshot().live, before);
    }
}

#[test]
fn i3b_ea3e_worklist_invocation_mutation_changes_identity() {
    stack512(|| {
        let resolved = resolve(nontrivial_chain());
        let scope = Scope::new(Limits::default()).unwrap();
        let mut overlay = construct(&scope, &resolved, false).unwrap();
        let expected = identity(&scope, &resolved, &overlay).unwrap();
        let (d, r) = overlay
            .definitions
            .iter()
            .enumerate()
            .find_map(|(d, def)| {
                def.rows
                    .iter()
                    .position(|r| r.invocation.is_some())
                    .map(|r| (d, r))
            })
            .unwrap();
        let saved = overlay.definitions[d].rows[r].invocation.unwrap();
        for bit in 0..2 {
            let mut forged = saved;
            if bit == 0 {
                forged.may_execute = !forged.may_execute;
            } else {
                forged.may_continue = !forged.may_continue;
            }
            overlay.definitions[d].rows[r].invocation = Some(forged);
            let actual = identity(&scope, &resolved, &overlay).unwrap();
            assert!(check::check_identity(&scope, &expected, &actual).is_err());
        }
    });
}

#[test]
fn i3b_ea3e_worklist_empty_seq_decision_skip_and_unreachable_rows() {
    stack512(|| {
        for case in 0..3 {
            let mut resolved = resolve(nested_composition(true));
            let scope = Scope::new(Limits::default()).unwrap();
            let mut actual = construct(&scope, &resolved, false).unwrap();
            let mut expected = construct(&scope, &resolved, true).unwrap();
            // Transfer-level seams, below producer validation: preserve the row
            // universe while changing only the rule being exercised.
            let plan::Kind::Choice { region, arms } =
                resolved.predecessor.definitions[0].records[0].kind
            else {
                panic!()
            };
            let c0 = resolved.predecessor.definitions[0].records[0].children[0].record;
            let c1 = resolved.predecessor.definitions[0].records[0].children[1].record;
            if case == 0 {
                resolved.predecessor.definitions[0].records[0].kind = plan::Kind::Seq;
                resolved.predecessor.definitions[0].records[0]
                    .children
                    .truncate(0);
            } else {
                resolved.predecessor.definitions[0].records[0].kind =
                    plan::Kind::Decision { region, arms };
                for child in [c0, c1] {
                    resolved.predecessor.definitions[0].records[child]
                        .children
                        .truncate(0);
                }
                let (leaf, blocked) = if case == 1 { (c0, c1) } else { (c1, c0) };
                resolved.predecessor.definitions[0].records[leaf].kind = plan::Kind::Leaf;
                resolved.predecessor.definitions[0].records[blocked].kind =
                    plan::Kind::Choice { region, arms };
            }
            reset(&resolved, &mut actual);
            reset(&resolved, &mut expected);
            fixed_point(
                &scope,
                &resolved,
                &mut actual.definitions,
                false,
                &mut Meter::new(),
            )
            .unwrap();
            fixed_point_sweep(
                &scope,
                &resolved,
                &mut expected.definitions,
                true,
                &mut Meter::new(),
            )
            .unwrap();
            for (a, b) in actual.definitions[0]
                .rows
                .iter()
                .zip(expected.definitions[0].rows.iter())
            {
                assert_eq!(a.fact, b.fact);
                assert_eq!(a.invocation, b.invocation);
            }
            if case == 0 {
                assert!(actual.definitions[0].rows[0].fact.may_continue);
                assert!(
                    actual.definitions[0]
                        .rows
                        .iter()
                        .skip(1)
                        .all(|r| !r.fact.may_execute)
                );
            } else if case == 1 {
                // A continuing selector cannot itself make the Decision continue.
                assert!(!actual.definitions[0].rows[0].fact.may_continue);
                assert!(actual.definitions[0].rows[c1].fact.may_execute);
            } else {
                // Arm continuation alone cannot bypass an unknown selector prefix.
                assert!(actual.definitions[0].rows[0].fact.may_continue);
                assert!(!actual.definitions[0].rows[c1].fact.may_execute);
            }
        }
    });
}

#[test]
fn i3b_ea3e_worklist_wide_fanin_uses_each_arc_once() {
    for reverse in [false, true] {
        let scope = Scope::new(Limits::default()).unwrap();
        let mut work = Worklist::new(&scope);
        let n = 2048;
        for i in 0..n + 2 {
            work.fact(&scope, i < n).unwrap();
        }
        let mut meter = Meter::new();
        for i in 0..n {
            work.rule(&scope, &mut meter, &[i], n).unwrap();
        }
        work.rule(&scope, &mut meter, &[n, n], n + 1).unwrap();
        work.run(&scope, &mut meter, reverse).unwrap();
        assert!(work.facts.iter().all(|f| f.value));
        assert!(work.rules.iter().all(|r| r.remaining == 0));
        assert_eq!(meter.counts[R::FactRefinements as usize], 2);
        assert!(meter.counts[R::FixedPointQueueOperations as usize] <= 10 * n);
    }
}

#[test]
fn i3b_ea3e_worklist_checked_inputs_and_scalar_footprint() {
    let scope = Scope::new(Limits::default()).unwrap();
    let before = scope.snapshot().live;
    {
        let mut work = Worklist::new(&scope);
        work.fact(&scope, true).unwrap();
        assert_eq!(
            work.rule(&scope, &mut Meter::new(), &[0, 0, 0], 0),
            Err(Error::Malformed("EA-3E worklist rule"))
        );
        assert_eq!(
            work.rule(&scope, &mut Meter::new(), &[1], 0),
            Err(Error::Malformed("EA-3E worklist input"))
        );
        assert!(worklist_coordinate(&scope, &[0usize, 1], 0, 1).is_err());
        assert!(worklist_coordinate(&scope, &[0usize, 1], 1, 0).is_err());
    }
    assert_eq!(scope.snapshot().live, before);
    println!(
        "R4 sizes: WorkFact={} WorkRule={} WorkUse={} usize={}",
        size_of::<WorkFact>(),
        size_of::<WorkRule>(),
        size_of::<WorkUse>(),
        size_of::<usize>()
    );
}
