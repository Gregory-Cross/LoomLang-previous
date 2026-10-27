use super::super::super::super::super::super::super::super::super::tests::{
    Custody, fixture, stack512, textual,
};
use super::super::super::super::super::tests::nontrivial_chain;
use super::super::tests::{
    checked_cycle_with_caller, ready, recover, selected_traversal,
    traversal_with_wrapping_callbacks,
};
use super::*;

fn completed(candidate: PrivateCallableMaterializedV5CandidateV1) -> super::Session {
    ready(candidate).complete_behavior().unwrap()
}

fn scope_of(b: &super::Session) -> Scope {
    b.predecessor
        .predecessor
        .predecessor
        .predecessor
        .resolution_scope
        .as_ref()
        .unwrap()
        .clone()
}

#[test]
fn i3c_ea4c_owning_finite_routes_keep_b_and_publish_private_identity() {
    stack512(|| {
        let mut failures = Vec::new();
        for (case, candidate) in [
            fixture(
                MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                vec![],
            ),
            textual("textual_source_scalar"),
            textual("forward_call"),
            nontrivial_chain(),
            selected_traversal(true, false),
            selected_traversal(false, false),
            selected_traversal(true, true),
            traversal_with_wrapping_callbacks(false),
            checked_cycle_with_caller(true),
        ]
        .into_iter()
        .enumerate()
        {
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let scope = scope_of(&b);
            let live = scope.snapshot().live;
            let a_identity = b.predecessor.identity.bytes.to_vec();
            let b_schema = b.completed.schema.to_vec();
            let expected_definitions = b.completed.definitions.len();
            eprintln!(
                "C census case={case} manifest={} program={} a_identity={}",
                manifest_grammar_size(&b),
                program_grammar_size(&b),
                b.predecessor.identity.bytes.len()
            );
            let finalized = match b.finalize() {
                Ok(value) => value,
                Err(failure) => {
                    failures.push((case, failure.error));
                    assert_eq!(scope.snapshot().live, live);
                    custody.check(&recover(failure.predecessor.into_finalization()));
                    continue;
                }
            };
            eprintln!(
                "C success case={case} program={} work={:?} independent={} entry={:?}",
                finalized.program_identity().len(),
                finalized.readiness.work,
                finalized
                    .predecessor
                    .publication_budget
                    .as_ref()
                    .unwrap()
                    .work[1],
                finalized
                    .predecessor
                    .publication_budget
                    .as_ref()
                    .unwrap()
                    .entry_work
            );
            assert!(!finalized.program_identity().is_empty());
            assert!(!finalized.evidence_manifest().is_empty());
            assert_eq!(finalized.core.final_records.len(), 0);
            assert_eq!(finalized.core.bindings.len(), expected_definitions);
            assert_eq!(
                finalized.predecessor.predecessor.identity.bytes.as_ref(),
                a_identity
            );
            assert_eq!(finalized.predecessor.completed.schema.as_ref(), b_schema);
            let b = finalized.into_behavior();
            assert_eq!(scope.snapshot().live, live);
            custody.check(&recover(b.into_finalization()));
        }
        assert!(failures.is_empty(), "C route failures: {failures:?}");
    });
}

#[test]
fn i3c_ea4c_cycle_bindings_preserve_exact_b_coordinates() {
    stack512(|| {
        for with_caller in [false, true] {
            let candidate = checked_cycle_with_caller(with_caller);
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let before: Vec<_> = b
                .completed
                .definitions
                .iter()
                .map(|d| {
                    (
                        d.source_vertex,
                        d.entry.component,
                        d.entry.ordinal,
                        d.behavior_identity.to_vec(),
                    )
                })
                .collect();
            let finalized = b.finalize().unwrap();
            assert_eq!(finalized.core.bindings.len(), before.len());
            for binding in finalized.core.bindings.iter() {
                let (_, component, ordinal, identity) = before
                    .iter()
                    .find(|(vertex, _, _, _)| {
                        usize::try_from(*vertex).unwrap() == binding.source_vertex
                    })
                    .unwrap();
                assert_eq!(binding.component, *component);
                assert_eq!(binding.ordinal, *ordinal);
                let def = finalized
                    .predecessor
                    .completed
                    .definitions
                    .iter()
                    .find(|d| usize::try_from(d.source_vertex).unwrap() == binding.source_vertex)
                    .unwrap();
                assert_eq!(def.behavior_identity.as_ref(), identity.as_slice());
                let member = &finalized.predecessor.completed.components[*component as usize]
                    .members[*ordinal as usize];
                assert_eq!(
                    usize::try_from(member.source_vertex).unwrap(),
                    binding.source_vertex
                );
                assert!(!binding.identity.bytes.is_empty());
            }
            let after: Vec<_> = finalized
                .predecessor
                .completed
                .definitions
                .iter()
                .map(|d| {
                    (
                        d.source_vertex,
                        d.entry.component,
                        d.entry.ordinal,
                        d.behavior_identity.to_vec(),
                    )
                })
                .collect();
            assert_eq!(after, before);
            custody.check(&recover(finalized.into_behavior().into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_each_failure_stage_returns_exact_b_owner_and_spent_work() {
    stack512(|| {
        for stage in 0..=9 {
            let candidate = nontrivial_chain();
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let scope = scope_of(&b);
            let before = scope.snapshot();
            let a_identity = b.predecessor.identity.bytes.to_vec();
            let b_schema = b.completed.schema.to_vec();
            let a_work = b
                .predecessor
                .predecessor
                .finalization_budget
                .as_ref()
                .unwrap()
                .work;
            let b_work = b.predecessor.behavior_budget.as_ref().unwrap().work;
            let failure = b
                .finalize_checked(
                    CBudgets::default(),
                    |at| {
                        if at == stage {
                            Err(Error::Malformed("injected EA-4-C"))
                        } else {
                            Ok(())
                        }
                    },
                    |_| Ok(()),
                )
                .unwrap_err();
            assert_eq!(
                failure.error,
                Error::Malformed("injected EA-4-C"),
                "stage {stage}"
            );
            let b = failure.predecessor;
            assert_eq!(b.predecessor.identity.bytes.as_ref(), a_identity);
            assert_eq!(b.completed.schema.as_ref(), b_schema);
            assert_eq!(
                b.predecessor
                    .predecessor
                    .finalization_budget
                    .as_ref()
                    .unwrap()
                    .work,
                a_work
            );
            assert_eq!(b.predecessor.behavior_budget.as_ref().unwrap().work, b_work);
            assert_eq!(scope.snapshot().live, before.live);
            let c_work = b.publication_budget.as_ref().unwrap().work[0];
            assert!(c_work > 0, "stage {stage}");
            assert_eq!(
                scope.snapshot().combined - before.combined,
                c_work,
                "stage {stage}"
            );
            custody.check(&recover(b.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_rejects_retained_a_or_b_mutation_at_entrance() {
    stack512(|| {
        for corrupt_a in [true, false] {
            let candidate = textual("textual_source_scalar");
            let custody = Custody::take(&candidate);
            let mut b = completed(candidate);
            if corrupt_a {
                b.predecessor.core.registry.bytes[0] ^= 1;
            } else {
                b.completed.schema[0] ^= 1;
            }
            let mut reached = Vec::new();
            let failure = b
                .finalize_checked(
                    CBudgets::default(),
                    |at| {
                        reached.push(at);
                        Ok(())
                    },
                    |_| panic!("C core must not start"),
                )
                .unwrap_err();
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "{:?}",
                failure.error
            );
            assert!(!reached.contains(&1));
            if corrupt_a {
                assert!(!reached.contains(&0));
            }
            custody.check(&recover(failure.predecessor.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_rejects_swapped_missing_foreign_and_duplicate_bindings() {
    stack512(|| {
        for mode in 0..4 {
            let candidate = checked_cycle_with_caller(true);
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let before = scope_of(&b).snapshot();
            let mut passed_inspection = false;
            let failure = b
                .finalize_checked(
                    CBudgets::default(),
                    |at| {
                        passed_inspection |= at == 6;
                        Ok(())
                    },
                    |core| {
                        assert!(core.bindings.len() >= 2);
                        match mode {
                            0 => core.bindings.swap(0, 1),
                            1 => core.bindings.truncate(core.bindings.len() - 1),
                            2 => core.bindings[0].source_vertex = usize::MAX,
                            _ => core.bindings[1].source_vertex = core.bindings[0].source_vertex,
                        }
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(passed_inspection, "mode {mode}");
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "mode {mode}: {:?}",
                failure.error
            );
            assert_eq!(scope_of(&failure.predecessor).snapshot().live, before.live);
            custody.check(&recover(failure.predecessor.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_rejects_manifest_and_program_byte_or_digest_tampering() {
    stack512(|| {
        for mode in 0..4 {
            let candidate = textual("textual_source_scalar");
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let mut passed_inspection = false;
            let failure = b
                .finalize_checked(
                    CBudgets::default(),
                    |at| {
                        passed_inspection |= at == 6;
                        Ok(())
                    },
                    |core| {
                        match mode {
                            0 => core.evidence.bytes[0] ^= 1,
                            1 => core.evidence.digest.0[0] ^= 1,
                            2 => core.program.bytes[0] ^= 1,
                            _ => core.program.digest.0[0] ^= 1,
                        }
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(passed_inspection, "mode {mode}");
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "mode {mode}: {:?}",
                failure.error
            );
            custody.check(&recover(failure.predecessor.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_b_entry_retry_and_c_retry_keep_true_stage_totals() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let a = ready(candidate);
        let b_failure = a
            .complete_behavior_checked(
                super::super::Budgets::default(),
                |at| {
                    if at == 0 {
                        Err(Error::Malformed("B entry retry"))
                    } else {
                        Ok(())
                    }
                },
                |_, _| Ok(()),
            )
            .unwrap_err();
        let b_prefix = b_failure.predecessor.behavior_budget.as_ref().unwrap();
        assert_eq!(b_prefix.entry_work, b_prefix.work[0]);
        assert!(b_prefix.work[0] > 0);
        assert_eq!(b_prefix.counts, [[0; 17]; 2]);
        let b_prefix_work = b_prefix.work[0];
        let b = b_failure.predecessor.complete_behavior().unwrap();
        let a_work = b
            .predecessor
            .predecessor
            .finalization_budget
            .as_ref()
            .unwrap()
            .work[0];
        let b_work = b.predecessor.behavior_budget.as_ref().unwrap().work[0];
        assert!(b_work > b_prefix_work);
        let c_failure = b
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    if at == 0 {
                        Err(Error::Malformed("C entry retry"))
                    } else {
                        Ok(())
                    }
                },
                |_| Ok(()),
            )
            .unwrap_err();
        let c_prefix = c_failure
            .predecessor
            .publication_budget
            .as_ref()
            .unwrap()
            .work[0];
        assert!(c_prefix > 0);
        let finalized = c_failure.predecessor.finalize().unwrap();
        let [a, b, c, whole] = finalized.readiness.work;
        assert_eq!(a, a_work);
        assert_eq!(b, b_work);
        assert!(c > c_prefix);
        assert_eq!(whole, a.checked_add(b).unwrap().checked_add(c).unwrap());
        assert_eq!(finalized.readiness.counts[11], whole as usize);
        custody.check(&recover(finalized.into_behavior().into_finalization()));
    });
}

#[test]
fn i3c_ea4c_work_budgets_exact_and_one_short_use_actual_work() {
    stack512(|| {
        // Calibrate only the completed prefix. The targeted inline seal is censused
        // independently from its two work arrays and count fields;
        // no emitted readiness total or successful reservation is replayed.
        let b = completed(textual("textual_source_scalar"));
        let scope = scope_of(&b);
        let start = scope.snapshot().combined;
        let a_work = b
            .predecessor
            .predecessor
            .finalization_budget
            .as_ref()
            .unwrap()
            .work[0];
        let b_work = b.predecessor.behavior_budget.as_ref().unwrap().work[0];
        let prefix = b
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    if at == 8 {
                        Err(Error::Malformed("before readiness seal"))
                    } else {
                        Ok(())
                    }
                },
                |_| Ok(()),
            )
            .unwrap_err();
        assert_eq!(prefix.error, Error::Malformed("before readiness seal"));
        let completed_prefix = scope.snapshot().combined - start;
        assert_eq!(
            prefix.predecessor.publication_budget.as_ref().unwrap().work[0],
            completed_prefix
        );
        let array = 2 * 4 * size_of::<u64>();

        let final_total_inputs = 3 * size_of::<u64>() + size_of::<usize>();
        let reads = final_total_inputs + array + 2 * size_of::<u64>();
        let writes = array + 2 * size_of::<usize>();
        let comparisons = array + 2 * size_of::<usize>();
        let seal = u64::try_from(reads + writes + comparisons).unwrap();
        let exact = usize::try_from(a_work + b_work + completed_prefix + seal).unwrap();
        let independent_prefix = prefix.predecessor.publication_budget.as_ref().unwrap().work[1];
        drop(prefix);
        for (resource, allowance) in [
            (CResource::WholeEa4AggregateWork, exact),
            (
                CResource::AggregateWork,
                usize::try_from(completed_prefix + seal).unwrap(),
            ),
            (
                CResource::IndependentReconstructionWork,
                usize::try_from(independent_prefix + seal).unwrap(),
            ),
        ] {
            for short in [false, true] {
                let candidate = textual("textual_source_scalar");
                let custody = Custody::take(&candidate);
                let b = completed(candidate);
                let scope = scope_of(&b);
                let before = scope.snapshot();
                let mut limits = CBudgets::default();
                limits.limits[resource.index()] = allowance - usize::from(short);
                let mut reached = Vec::new();
                let result = b.finalize_checked(
                    limits,
                    |at| {
                        reached.push(at);
                        Ok(())
                    },
                    |_| Ok(()),
                );
                assert!(reached.contains(&8));
                if short {
                    let failure = result.unwrap_err();
                    assert!(!reached.contains(&9));
                    assert!(
                        matches!(
                            failure.error,
                            Error::PublicationLimit {
                                resource: denied, .. } if denied == resource
                        ),
                        "{:?}",
                        failure.error
                    );
                    assert_eq!(
                        scope.snapshot().combined - before.combined,
                        completed_prefix
                    );
                    assert_eq!(scope.snapshot().live, before.live);
                    custody.check(&recover(failure.predecessor.into_finalization()));
                } else {
                    let finalized = result.unwrap();
                    assert!(reached.contains(&9));
                    let actual_c = scope.snapshot().combined - before.combined;
                    assert_eq!(actual_c, completed_prefix + seal);
                    assert_eq!(
                        finalized.readiness.work,
                        [a_work, b_work, actual_c, exact as u64]
                    );
                    custody.check(&recover(finalized.into_behavior().into_finalization()));
                }
            }
        }
    });
}

#[test]
fn i3c_ea4c_publication_window_refusal_is_atomic() {
    let s = Scope::new(Limits::default()).unwrap();
    let all = WorkResource::Publication(CResource::AggregateWork);
    let independent = WorkResource::Publication(CResource::IndependentReconstructionWork);
    let window = s.publication_window([3, 1], [all, independent]).unwrap();
    s.charge(READ, 2).unwrap();
    let before = s.snapshot();
    assert!(matches!(
        s.charge(WRITE, 2),
        Err(Error::PublicationLimit {
            resource: CResource::AggregateWork,
            ..
        })
    ));
    assert_eq!(s.snapshot(), before);
    assert_eq!(window.finish(), [2, 0]);
    let window = s.publication_window([10, 1], [all, independent]).unwrap();
    let before = s.snapshot();
    assert!(matches!(
        s.independent().charge(READ, 2),
        Err(Error::PublicationLimit {
            resource: CResource::IndependentReconstructionWork,
            ..
        })
    ));
    assert_eq!(s.snapshot(), before);
    assert_eq!(window.finish(), [0, 0]);
}

#[test]
fn i3c_ea4c_retry_work_does_not_change_semantic_program_identity() {
    stack512(|| {
        let direct = completed(textual("textual_source_scalar"))
            .finalize()
            .unwrap();
        let expected_program = direct.program_identity().to_vec();
        let expected_manifest = direct.evidence_manifest().to_vec();
        let failure = completed(textual("textual_source_scalar"))
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    if at == 0 {
                        Err(Error::Malformed("C accounting retry"))
                    } else {
                        Ok(())
                    }
                },
                |_| Ok(()),
            )
            .unwrap_err();
        let retained = failure
            .predecessor
            .publication_budget
            .as_ref()
            .unwrap()
            .work[0];
        let retried = failure.predecessor.finalize().unwrap();
        assert!(retried.readiness.work[2] > direct.readiness.work[2]);
        assert!(retained > 0);
        assert_eq!(retried.program_identity(), expected_program);
        assert_eq!(retried.evidence_manifest(), expected_manifest);
    });
}

#[test]
fn i3c_ea4c_retry_preserves_named_counts_and_work() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let b = completed(candidate);
        let failure = b
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    if at == 5 {
                        Err(Error::Malformed("late C retry"))
                    } else {
                        Ok(())
                    }
                },
                |_| Ok(()),
            )
            .unwrap_err();
        let prior = failure.predecessor.publication_budget.as_ref().unwrap();
        let evidence = prior.counts[0][CResource::EvidenceManifestCanonicalBytes.index()];
        let bindings = prior.counts[0][CResource::DefinitionBehaviorBindings.index()];
        let work = prior.work[0];
        assert!(evidence > 0);
        assert!(bindings > 0);
        assert!(work > 0);
        let finalized = failure.predecessor.finalize().unwrap();
        let after = finalized.predecessor.publication_budget.as_ref().unwrap();
        assert!(after.counts[0][CResource::EvidenceManifestCanonicalBytes.index()] > evidence);
        assert!(after.counts[0][CResource::DefinitionBehaviorBindings.index()] > bindings);
        assert!(after.work[0] > work);
        custody.check(&recover(finalized.into_behavior().into_finalization()));
    });
}

// Append inside i3c_publication::tests. These helpers count source fields and
// the frozen grammar directly; they do not read C's emitted identities or usage.
fn frame_size(n: usize) -> usize {
    8usize.checked_add(n).unwrap()
}

fn source_binding_size(b: &super::Session) -> usize {
    b.predecessor
        .predecessor
        .predecessor
        .predecessor
        .preparation
        .inputs
        .predecessor
        .source_binding
        .bytes
        .len()
}

fn bounds_size(b: &super::Session) -> usize {
    b.predecessor
        .predecessor
        .predecessor
        .predecessor
        .preparation
        .bounds
        .bytes
        .len()
}

fn manifest_grammar_size(b: &super::Session) -> usize {
    let a = &b.predecessor;
    let endpoint = &a.predecessor;
    let authorities = [
        source_binding_size(b),
        endpoint.overlay.profile.len(),
        endpoint.identity.bytes.len(),
        bounds_size(b),
        a.core.registry.bytes.len(),
        b.completed.schema.len(),
        a.core.inventory.bytes.len(),
        a.identity.domain.len(),
    ];
    let mut size = MANIFEST.len() + 2 + 6 * 8 + 4 * 8;
    for n in authorities {
        size += frame_size(n);
    }
    // Disposition, final-record and unused-declaration sections are empty for
    // this no-claim V5 route. Every nonempty item has one 8-byte frame length.
    for record in a.core.maximal_unknown.iter() {
        size += frame_size(record.bytes.len());
    }
    for component in b.completed.components.iter() {
        size += frame_size(component.identity.len());
    }
    for definition in b.completed.definitions.iter() {
        size += frame_size(definition.behavior_identity.len());
    }
    size
}

fn binding_grammar_size(b: &super::Session, definition: &kernel::Definition<Store>) -> usize {
    let vertex = b
        .projection
        .vertex(usize::try_from(definition.source_vertex).unwrap());
    let definition_bytes = vertex.definition.unwrap();
    let component = &b.completed.components[definition.entry.component as usize];
    BINDING.len()
        + 2
        + frame_size(definition_bytes.len())
        + frame_size(component.identity.len())
        + 4
        + frame_size(definition.behavior_identity.len())
}

fn program_grammar_size(b: &super::Session) -> usize {
    let endpoint = &b.predecessor.predecessor;
    let mut size = PROGRAM.len()
        + 2
        + frame_size(source_binding_size(b))
        + frame_size(endpoint.overlay.profile.len())
        + frame_size(b.completed.schema.len())
        + 8
        + 8;
    for component in b.completed.components.iter() {
        size += frame_size(component.identity.len());
    }
    for definition in b.completed.definitions.iter() {
        size += frame_size(binding_grammar_size(b, definition));
    }
    size + frame_size(manifest_grammar_size(b))
}

fn named_c_quota_census(b: &super::Session, resource: CResource) -> usize {
    match resource {
        CResource::EvidenceManifestCanonicalBytes => manifest_grammar_size(b),
        CResource::ProgramIdentityCanonicalBytes => program_grammar_size(b),
        CResource::DefinitionBehaviorBindings => b.completed.definitions.len(),
        CResource::ReadinessReconstructionWork => b.completed.definitions.len() + 12,
        _ => panic!("not a selected named C quota"),
    }
}

#[test]
fn i3c_ea4c_named_quotas_use_independent_exact_and_one_short_census() {
    stack512(|| {
        for resource in [
            CResource::EvidenceManifestCanonicalBytes,
            CResource::ProgramIdentityCanonicalBytes,
            CResource::DefinitionBehaviorBindings,
            CResource::ReadinessReconstructionWork,
        ] {
            for short in [false, true] {
                let candidate = textual("textual_source_scalar");
                let custody = Custody::take(&candidate);
                let b = completed(candidate);
                let required = named_c_quota_census(&b, resource);
                assert!(required > 0);
                let live = scope_of(&b).snapshot().live;
                let mut limits = CBudgets::default();
                limits.limits[resource.index()] = required - usize::from(short);
                let mut stages = Vec::new();
                let result = b.finalize_checked(
                    limits,
                    |at| {
                        stages.push(at);
                        Ok(())
                    },
                    |_| Ok(()),
                );
                if short {
                    let failure = result.unwrap_err();
                    assert_eq!(
                        failure.error,
                        Error::PublicationLimit {
                            resource,
                            limit: required - 1,
                        }
                    );
                    let (preceding, denied_successor) = match resource {
                        CResource::EvidenceManifestCanonicalBytes => (2, 3),
                        CResource::ProgramIdentityCanonicalBytes => (4, 5),
                        CResource::DefinitionBehaviorBindings => (3, 4),
                        CResource::ReadinessReconstructionWork => (7, 8),
                        _ => unreachable!(),
                    };
                    assert!(stages.contains(&preceding), "{resource:?}: {stages:?}");
                    assert!(
                        !stages.contains(&denied_successor),
                        "{resource:?}: {stages:?}"
                    );
                    assert_eq!(scope_of(&failure.predecessor).snapshot().live, live);
                    custody.check(&recover(failure.predecessor.into_finalization()));
                } else {
                    let finalized = result.unwrap();
                    assert!(stages.contains(&9));
                    custody.check(&recover(finalized.into_behavior().into_finalization()));
                }
            }
        }
    });
}

// Offset readers follow the fixed raw domain/u16 plus length-prefixed grammar
// in publication_rules.rs. These edits keep field lengths and all populations.
fn take_u64(bytes: &[u8], cursor: &mut usize) -> usize {
    let end = *cursor + 8;
    let value = u64::from_le_bytes(bytes[*cursor..end].try_into().unwrap());
    *cursor = end;
    usize::try_from(value).unwrap()
}
fn take_frame(bytes: &[u8], cursor: &mut usize) -> (usize, usize) {
    let len = take_u64(bytes, cursor);
    let start = *cursor;
    *cursor += len;
    assert!(*cursor <= bytes.len());
    (start, len)
}
fn binding_fields(bytes: &[u8]) -> (usize, (usize, usize)) {
    let mut cursor = BINDING.len() + 2;
    take_frame(bytes, &mut cursor); // definition
    take_frame(bytes, &mut cursor); // component
    let entry = cursor;
    cursor += 4;
    let behavior = take_frame(bytes, &mut cursor);
    assert_eq!(cursor, bytes.len());
    (entry, behavior)
}
fn program_binding_fields(bytes: &[u8]) -> Vec<(usize, usize)> {
    let mut cursor = PROGRAM.len() + 2;
    for _ in 0..3 {
        take_frame(bytes, &mut cursor);
    }
    let components = take_u64(bytes, &mut cursor);
    for _ in 0..components {
        take_frame(bytes, &mut cursor);
    }
    let bindings = take_u64(bytes, &mut cursor);
    let positions = (0..bindings)
        .map(|_| take_frame(bytes, &mut cursor))
        .collect();
    take_frame(bytes, &mut cursor); // evidence
    assert_eq!(cursor, bytes.len());
    positions
}

fn coherently_swap_binding_field(core: &mut Core, behavior: bool) {
    let pair = (0..core.bindings.len())
        .flat_map(|i| ((i + 1)..core.bindings.len()).map(move |j| (i, j)))
        .find(|(i, j)| {
            core.bindings[*i].component == core.bindings[*j].component
                && core.bindings[*i].ordinal != core.bindings[*j].ordinal
                && (!behavior || {
                    let (_, x) = binding_fields(&core.bindings[*i].identity.bytes);
                    let (_, y) = binding_fields(&core.bindings[*j].identity.bytes);
                    x.1 == y.1
                })
        })
        .expect("cycle has two equal-length members in one component");
    let (i, j) = pair;
    let (entry_i, behavior_i) = binding_fields(&core.bindings[i].identity.bytes);
    let (entry_j, behavior_j) = binding_fields(&core.bindings[j].identity.bytes);
    if behavior {
        let old_i =
            core.bindings[i].identity.bytes[behavior_i.0..behavior_i.0 + behavior_i.1].to_vec();
        let old_j =
            core.bindings[j].identity.bytes[behavior_j.0..behavior_j.0 + behavior_j.1].to_vec();
        assert_ne!(old_i, old_j);
        core.bindings[i].identity.bytes[behavior_i.0..behavior_i.0 + behavior_i.1]
            .copy_from_slice(&old_j);
        core.bindings[j].identity.bytes[behavior_j.0..behavior_j.0 + behavior_j.1]
            .copy_from_slice(&old_i);
    } else {
        let old_i = core.bindings[i].identity.bytes[entry_i..entry_i + 4].to_vec();
        let old_j = core.bindings[j].identity.bytes[entry_j..entry_j + 4].to_vec();
        core.bindings[i].identity.bytes[entry_i..entry_i + 4].copy_from_slice(&old_j);
        core.bindings[j].identity.bytes[entry_j..entry_j + 4].copy_from_slice(&old_i);
        let old = core.bindings[i].ordinal;
        core.bindings[i].ordinal = core.bindings[j].ordinal;
        core.bindings[j].ordinal = old;
    }
    for k in [i, j] {
        let digest = stable_digest(BINDING, &core.bindings[k].identity.bytes);
        core.bindings[k].identity.digest = digest;
    }
    let program_fields = program_binding_fields(&core.program.bytes);
    assert_eq!(program_fields.len(), core.bindings.len());
    for k in [i, j] {
        let (start, len) = program_fields[k];
        assert_eq!(len, core.bindings[k].identity.bytes.len());
        core.program.bytes[start..start + len].copy_from_slice(&core.bindings[k].identity.bytes);
    }
    let digest = stable_digest(PROGRAM, &core.program.bytes);
    core.program.digest = digest;
}

#[test]
fn i3c_ea4c_coherent_wrong_entry_or_behavior_fails_fresh_association() {
    stack512(|| {
        for behavior in [false, true] {
            let candidate = checked_cycle_with_caller(true);
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let source_entries: Vec<_> = b
                .completed
                .definitions
                .iter()
                .map(|d| {
                    (
                        d.source_vertex,
                        d.entry.component,
                        d.entry.ordinal,
                        d.behavior_identity.to_vec(),
                    )
                })
                .collect();
            let before = scope_of(&b).snapshot();
            let mut passed_inspection = false;
            let failure = b
                .finalize_checked(
                    CBudgets::default(),
                    |at| {
                        passed_inspection |= at == 6;
                        Ok(())
                    },
                    |core| {
                        coherently_swap_binding_field(core, behavior);
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(passed_inspection);
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "{:?}",
                failure.error
            );
            let b = failure.predecessor;
            let retained_entries: Vec<_> = b
                .completed
                .definitions
                .iter()
                .map(|d| {
                    (
                        d.source_vertex,
                        d.entry.component,
                        d.entry.ordinal,
                        d.behavior_identity.to_vec(),
                    )
                })
                .collect();
            assert_eq!(retained_entries, source_entries);
            assert_eq!(scope_of(&b).snapshot().live, before.live);
            custody.check(&recover(b.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_byte_population_is_not_a_record_visit() {
    for lane in [Lane::A, Lane::I] {
        let mut limits = Limits::default();
        limits.work[0][VISIT] = 1; // creation of the shared Scope
        limits.work[1][VISIT] = 0;
        let scope = Scope::new(limits).unwrap();
        let s = if lane == Lane::I {
            scope.independent()
        } else {
            scope.clone()
        };
        let mut budget = Budget::new(CBudgets::default()).unwrap();
        for resource in [
            CResource::FinalRecordCanonicalBytes,
            CResource::EvidenceManifestCanonicalBytes,
            CResource::ProgramIdentityCanonicalBytes,
        ] {
            let identity = encode(&s, &mut budget, b"unit-census", resource, true, |out| {
                out.raw(&[7u8; 32])
            })
            .unwrap();
            assert_eq!(identity.bytes.as_ref(), [7u8; 32]);
            assert_eq!(
                budget.counts[usize::from(lane == Lane::I)][resource.index()],
                32
            );
        }
        let snapshot = scope.snapshot();
        let i = usize::from(lane == Lane::I);
        assert_eq!(snapshot.work[i][VISIT], u64::from(lane == Lane::A));
        assert_eq!(snapshot.work[i][WRITE], 3 * 32);
        assert!(snapshot.work[i][READ] >= 3 * (32 + 32 + b"unit-census".len()) as u64);
        assert!(matches!(
            budget.charge(&s, CResource::FinalRecords, 1),
            Err(Error::Limit {
                resource: VISIT,
                ..
            })
        ));
    }
}

#[test]
fn i3c_ea4c_rejects_order_domain_and_exact_stream_end_mutations() {
    stack512(|| {
        for mode in 0..9 {
            let candidate = checked_cycle_with_caller(true);
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let scope = scope_of(&b);
            let before = scope.snapshot();
            let mut reached = false;
            let failure = b
                .finalize_checked(
                    CBudgets::default(),
                    |at| {
                        reached |= at == 6;
                        Ok(())
                    },
                    |core| {
                        assert!(core.component_order.len() >= 2);
                        match mode {
                            0 => core.component_order.swap(0, 1),
                            1 => core
                                .component_order
                                .truncate(core.component_order.len() - 1),
                            2 => core.component_order[1] = core.component_order[0],
                            3 => core.bindings[0].identity.domain = b"forged-binding-domain",
                            4 => core.evidence.domain = b"forged-evidence-domain",
                            5 => core.program.domain = b"forged-program-domain",
                            6 => {
                                core.program.bytes.truncate(core.program.bytes.len() - 1);
                                core.program.digest = stable_digest(PROGRAM, &core.program.bytes);
                            }
                            7 => {
                                core.program.bytes.append(&[0])?;
                                core.program.digest = stable_digest(PROGRAM, &core.program.bytes);
                            }
                            _ => {
                                core.evidence.bytes.append(&[0])?;
                                core.evidence.digest =
                                    stable_digest(MANIFEST, &core.evidence.bytes);
                            }
                        }
                        Ok(())
                    },
                )
                .unwrap_err();
            assert!(reached, "mode {mode}: {:?}", failure.error);
            assert!(
                matches!(failure.error, Error::Malformed(_)),
                "mode {mode}: {:?}",
                failure.error
            );
            assert_eq!(scope.snapshot().live, before.live);
            custody.check(&recover(failure.predecessor.into_finalization()));
        }
    });
}

#[test]
fn i3c_ea4c_zero_record_caps_keep_checked_absences() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let b = completed(candidate);
        let mut limits = CBudgets::default();
        for resource in [
            CResource::OriginProofRecords,
            CResource::AdmissionProofRecords,
            CResource::FinalRecords,
            CResource::FinalRecordCanonicalBytes,
        ] {
            limits.limits[resource.index()] = 0;
        }
        let result = b.finalize_checked(limits, |_| Ok(()), |_| Ok(())).unwrap();
        assert!(result.core.final_records.is_empty());
        assert!(!result.evidence_manifest().is_empty());
        assert!(!result.program_identity().is_empty());
        custody.check(&recover(result.into_behavior().into_finalization()));
    });
}

#[test]
fn i3c_ea4c_inline_readiness_initialization_exact_and_one_short() {
    stack512(|| {
        let candidate = textual("textual_source_scalar");
        let custody = Custody::take(&candidate);
        let b = completed(candidate);
        for lane in [Lane::A, Lane::I] {
            for short in [false, true] {
                let mut limits = Limits::default();
                let i = usize::from(lane == Lane::I);
                // Exactly the twelve retained counts and four initial work
                // fields; this census is independent of an emitted work total.
                let fields = 12 * size_of::<usize>() + 4 * size_of::<u64>();
                limits.work[i][WRITE] = (fields - usize::from(short)) as u64;
                let scope = Scope::new(limits).unwrap();
                let s = if lane == Lane::I {
                    scope.independent()
                } else {
                    scope.clone()
                };
                let view = View::new(&s, &b.predecessor, &b.projection, &b.completed);
                let mut budget = Budget::new(CBudgets::default()).unwrap();
                let before = scope.snapshot();
                let result = readiness(&s, &view, 0, &mut budget);
                assert!(budget.counts[i][CResource::ReadinessReconstructionWork.index()] > 0);
                assert!(scope.snapshot().work[i][READ] > before.work[i][READ]);
                if short {
                    assert!(matches!(
                        result,
                        Err(Error::Limit {
                            resource: WRITE,
                            ..
                        })
                    ));
                    assert_eq!(scope.snapshot().work[i][WRITE], before.work[i][WRITE]);
                } else {
                    let ready = result.unwrap();
                    assert_eq!(ready.counts[5], b.completed.definitions.len());
                    assert_eq!(ready.work, [0; 4]);
                    assert_eq!(
                        scope.snapshot().work[i][WRITE] - before.work[i][WRITE],
                        fields as u64
                    );
                }
                assert_eq!(scope.snapshot().live, before.live);
            }
        }
        custody.check(&recover(b.into_finalization()));
    });
}

// I3-D entry diagnostic only. These are the real downstream transition functions,
// starting from the same synthetic typed recipe used by the accepted V5 controls.
// This does not establish a production V5 source entrance or equivalence projection.
fn i3d_actual_v4_route(
    module: MonoCatModule,
) -> std::result::Result<
    crate::compiler::effect_resolution::EffectAuditedMonoCatProgram,
    (&'static str, String),
> {
    use crate::compiler::callable_materialization::CallableMaterialization;
    use crate::compiler::effect_preparation::{
        EffectAuditPreparationBudgets, EffectAuditPreparationSession,
    };
    use crate::compiler::effect_resolution::{
        EffectAuditFinalization, resolve_ea3d_outcome, resolve_ea3e,
    };
    let typed = super::super::super::super::super::super::super::super::super::super::dimension_acquisition::typed_preserving_original(module);
    let materialized = CallableMaterialization::run(typed)
        .map_err(|error| ("CallableMaterialization", format!("{error:?}")))?;
    let preparation = EffectAuditPreparationSession::begin(
        materialized,
        EffectAuditPreparationBudgets::default(),
    )
    .map_err(|error| ("EffectPreparation.begin", format!("{error:?}")))?;
    let outcome = preparation
        .resolve()
        .map_err(|error| ("EffectPreparation.resolve", format!("{error:?}")))?;
    let ea3d = resolve_ea3d_outcome(outcome).map_err(|error| ("EA-3D", format!("{error:?}")))?;
    let ea3e = resolve_ea3e(ea3d).map_err(|error| ("EA-3E", format!("{error:?}")))?;
    EffectAuditFinalization::run(ea3e).map_err(|error| ("EA-4", format!("{error:?}")))
}

#[test]
fn i3d_paired_entry_probe_records_route_outcomes_and_preserves_v5_owner() {
    use super::super::tests::checked_cycle_source;
    use crate::compiler::effect_resolution::completed_behavior::Source as _;

    stack512(|| {
        let mut rejections = Vec::new();
        for (case, with_caller) in [
            ("empty", None),
            ("checked_cycle", Some(false)),
            ("checked_cycle_with_caller", Some(true)),
        ] {
            // Clone only the unproved input module. Both independent routes use
            // this one recipe; neither finalized owner supplies the other route.
            let (module, ordinals) = match with_caller {
                None => (
                    MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                    vec![],
                ),
                Some(caller) => checked_cycle_source(caller),
            };
            let expected_definitions = ordinals.len();
            let candidate = fixture(module.clone(), ordinals);
            let custody = Custody::take(&candidate);
            let b = completed(candidate);
            let scope = scope_of(&b);
            let live_before_c = scope.snapshot().live;
            let v5 = b.finalize().unwrap();
            assert_eq!(v5.core.bindings.len(), expected_definitions);
            if with_caller.is_some() {
                for def in v5.predecessor.completed.definitions.iter() {
                    let projected = v5.predecessor.projection.vertex(def.source_vertex as usize);
                    assert_eq!(projected.may_failure.known_cases, &[1]);
                    assert!(!projected.may_failure.contains_unknown);
                }
            }
            let retained_program = v5.program_identity().to_vec();
            let retained_manifest = v5.evidence_manifest().to_vec();
            let retained_work = v5.readiness.work;
            println!(
                "I3D_ROUTE case={case} route=V5 state=finalized definitions={expected_definitions} source_mode=fixture"
            );

            let v4 = i3d_actual_v4_route(module);
            match &v4 {
                Ok(owner) => {
                    assert_eq!(owner.definition_binding_count(), expected_definitions);
                    assert!(!owner.evidence_manifest_bytes().is_empty());
                    assert!(!owner.program_identity_bytes().is_empty());
                    // Versioned identities are intentionally distinct and are
                    // never used here as the operational equivalence relation.
                    assert_ne!(owner.program_identity_bytes(), v5.program_identity());
                    println!("I3D_ROUTE case={case} route=V4 state=finalized comparison=NOT_RUN");
                }
                Err((stage, error)) => {
                    println!(
                        "I3D_ROUTE case={case} route=V4 state=rejected stage={stage} error={error:?}"
                    );
                    rejections.push((case, *stage, error.clone()));
                }
            }
            assert!(
                v4.is_ok(),
                "EI63 owning V4 correction must finalize every selected pair: {case}: {v4:?}"
            );
            assert_eq!(v5.program_identity(), retained_program);
            assert_eq!(v5.evidence_manifest(), retained_manifest);
            assert_eq!(v5.readiness.work, retained_work);
            // Keep both successful final owners alive until observations and
            // preservation checks finish; recovery below is cleanup, not input.
            drop(v4);
            let b = v5.into_behavior();
            assert_eq!(scope.snapshot().live, live_before_c);
            custody.check(&recover(b.into_finalization()));
        }
        // Probe completion proves observation/custody controls only. Any route
        // rejection is a migration discrepancy; no completed comparator exists.
        println!(
            "I3D_PROBE paired_cases=3 rejected_v4_routes={} operational_comparison=NOT_RUN",
            rejections.len()
        );
    });
}

// C9 first slice K4-U1 (R0 CONTROLS K4, R1-8, R2-5; C9-IMPL-5, D59-F2), K1c
// and K5a-S finalized receipts (C9-IMPL-7, D59-N2). The decoder follows
// publication_rules.rs's installed raw domain, u16 version, u64 lengths and
// exact termination; it never reads a ProgramView, FreshProgramView or
// publication View. Every expected value is fixed from the intended retained
// owners before finalization starts.
use super::super::super::super::super::super::super::super::super::tests::c9_forward_call_order_pair;

fn c9_take<'b>(bytes: &'b [u8], cursor: &mut usize) -> &'b [u8] {
    let (start, len) = take_frame(bytes, cursor);
    &bytes[start..start + len]
}
fn c9_header(bytes: &[u8], domain: &[u8]) -> usize {
    assert!(bytes.starts_with(domain), "raw domain");
    let at = domain.len();
    assert_eq!(
        u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()),
        1,
        "version"
    );
    at + 2
}
fn c9_frames(bytes: &[u8], cursor: &mut usize, count: usize) -> Vec<Vec<u8>> {
    (0..count)
        .map(|_| c9_take(bytes, cursor).to_vec())
        .collect()
}
/// Program: three authorities, components, bindings, then the evidence frame.
fn c9_program(bytes: &[u8]) -> [Vec<Vec<u8>>; 4] {
    let mut cursor = c9_header(bytes, PROGRAM);
    let authorities = c9_frames(bytes, &mut cursor, 3);
    let count = take_u64(bytes, &mut cursor);
    let components = c9_frames(bytes, &mut cursor, count);
    let count = take_u64(bytes, &mut cursor);
    let bindings = c9_frames(bytes, &mut cursor, count);
    let evidence = c9_frames(bytes, &mut cursor, 1);
    assert_eq!(cursor, bytes.len(), "program exact termination");
    [authorities, components, bindings, evidence]
}
/// Manifest: eight authorities, six counted sections and four proof counts.
fn c9_manifest(bytes: &[u8]) -> (Vec<Vec<u8>>, Vec<Vec<Vec<u8>>>, Vec<usize>) {
    let mut cursor = c9_header(bytes, MANIFEST);
    let authorities = c9_frames(bytes, &mut cursor, 8);
    let mut sections = Vec::new();
    for _ in 0..6 {
        let count = take_u64(bytes, &mut cursor);
        sections.push(c9_frames(bytes, &mut cursor, count));
    }
    let proofs = (0..4).map(|_| take_u64(bytes, &mut cursor)).collect();
    assert_eq!(cursor, bytes.len(), "manifest exact termination");
    (authorities, sections, proofs)
}
fn c9_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn c9_frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(bytes);
}
/// Two-way population closure: equal as multisets, in any emitted order.
fn c9_population(mut actual: Vec<Vec<u8>>, mut expected: Vec<Vec<u8>>) -> bool {
    actual.sort();
    expected.sort();
    actual == expected
}
/// The intended I3-A Prepared, reached through the retained owner.
fn c9_intended(b: &super::Session) -> &Prepared {
    &b.predecessor
        .predecessor
        .predecessor
        .predecessor
        .preparation
        .inputs
        .predecessor
}

/// Every expected publication value, from the intended retained owners.
struct C9Expected {
    s4: Vec<u8>,
    program_authorities: [Vec<u8>; 3],
    manifest_authorities: [Vec<u8>; 8],
    maximal_unknown: Vec<Vec<u8>>,
    components: Vec<Vec<u8>>,
    behaviors: Vec<Vec<u8>>,
    bindings: Vec<Vec<u8>>,
}
fn c9_expected(b: &super::Session) -> C9Expected {
    let intended = &c9_intended(b).source_binding;
    assert_eq!(intended.domain, records::SOURCE, "S4 domain");
    assert_eq!(
        intended.digest,
        stable_digest(records::SOURCE, &intended.bytes),
        "S4 digest"
    );
    let s4 = intended.bytes.to_vec();
    let a = &b.predecessor;
    let endpoint = &a.predecessor;
    let profile = endpoint.overlay.profile.to_vec();
    let schema = b.completed.schema.to_vec();
    let bounds = endpoint
        .predecessor
        .predecessor
        .preparation
        .bounds
        .bytes
        .to_vec();
    let components: Vec<Vec<u8>> = b
        .completed
        .components
        .iter()
        .map(|component| component.identity.to_vec())
        .collect();
    let behaviors: Vec<Vec<u8>> = b
        .completed
        .definitions
        .iter()
        .map(|definition| definition.behavior_identity.to_vec())
        .collect();
    // Binding grammar: raw BINDING, u16 1, framed definition and component,
    // u32 entry ordinal, framed behavior (publication_rules.rs:168-182).
    let bindings = b
        .completed
        .definitions
        .iter()
        .map(|definition| {
            let vertex = b
                .projection
                .vertex(usize::try_from(definition.source_vertex).unwrap());
            let mut bytes = BINDING.to_vec();
            bytes.extend_from_slice(&1u16.to_le_bytes());
            c9_frame(&mut bytes, &vertex.definition.unwrap()[..]);
            c9_frame(
                &mut bytes,
                &b.completed.components[definition.entry.component as usize].identity,
            );
            bytes.extend_from_slice(&definition.entry.ordinal.to_le_bytes());
            c9_frame(&mut bytes, &definition.behavior_identity);
            bytes
        })
        .collect();
    C9Expected {
        program_authorities: [s4.clone(), profile.clone(), schema.clone()],
        manifest_authorities: [
            s4.clone(),
            profile,
            endpoint.identity.bytes.to_vec(),
            bounds,
            a.core.registry.bytes.to_vec(),
            schema,
            a.core.inventory.bytes.to_vec(),
            a.identity.domain.to_vec(),
        ],
        maximal_unknown: a
            .core
            .maximal_unknown
            .iter()
            .map(|record| record.bytes.to_vec())
            .collect(),
        s4,
        components,
        behaviors,
        bindings,
    }
}
/// The complete independent U1 oracle. It returns every mismatch it finds,
/// so a calibration can require exactly the ones it caused.
fn c9_u1_oracle(e: &C9Expected, finalized: &Finalized) -> Vec<String> {
    let mut wrong = Vec::new();
    let program = finalized.program_identity();
    let manifest = finalized.evidence_manifest();
    if finalized.core.program.digest != stable_digest(PROGRAM, program) {
        wrong.push("program digest".to_string());
    }
    if finalized.core.evidence.digest != stable_digest(MANIFEST, manifest) {
        wrong.push("manifest digest".to_string());
    }
    let [authorities, components, bindings, evidence] = c9_program(program);
    for (i, frame) in authorities.iter().enumerate() {
        if *frame != e.program_authorities[i] {
            wrong.push(format!("program authority {i}"));
        }
    }
    if !c9_population(components, e.components.clone()) {
        wrong.push("program components".to_string());
    }
    for binding in &bindings {
        assert_eq!(
            c9_header(binding, BINDING),
            BINDING.len() + 2,
            "binding header"
        );
        binding_fields(binding);
    }
    if !c9_population(bindings, e.bindings.clone()) {
        wrong.push("program bindings".to_string());
    }
    if evidence[0] != manifest {
        wrong.push("program evidence".to_string());
    }
    let (authorities, sections, proofs) = c9_manifest(manifest);
    for (i, frame) in authorities.iter().enumerate() {
        if *frame != e.manifest_authorities[i] {
            wrong.push(format!("manifest authority {i}"));
        }
    }
    // Dispositions, final records and unused declarations are empty on this
    // no-claim route; maximal unknown, components and behaviors in index order.
    let expected_sections = [
        Vec::new(),
        Vec::new(),
        e.maximal_unknown.clone(),
        Vec::new(),
        e.components.clone(),
        e.behaviors.clone(),
    ];
    for (i, section) in sections.iter().enumerate() {
        if *section != expected_sections[i] {
            wrong.push(format!("manifest section {i}"));
        }
    }
    if proofs != [0, 0, 0, 0] {
        wrong.push("manifest proof counts".to_string());
    }
    wrong
}
/// K5a-S receipt for a reached subject: the intended Prepared's accounting and
/// every identity, then the finalized S4, program and manifest.
fn c9_receipt_prepared(label: &str, b: &super::Session) {
    let p = c9_intended(b);
    println!(
        "C9_K5A_PREPARED subject={label} accounting={:?}",
        p.accounting
    );
    let mut items = vec![
        ("profile".to_string(), &p.operational.profile),
        ("authority".to_string(), &p.operational.authority),
        ("source_binding".to_string(), &p.source_binding),
        ("envelope".to_string(), &p.envelope),
    ];
    for (i, record) in p.operational.records.iter().enumerate() {
        items.push((format!("slice{i}"), &record.slice));
        items.push((format!("record{i}"), &record.record));
    }
    for (name, identity) in items {
        println!(
            "C9_K5A_PREPARED subject={label} {name} domain={} digest={:?} hex={}",
            c9_hex(identity.domain),
            identity.digest,
            c9_hex(&identity.bytes)
        );
    }
}
fn c9_receipt_finalized(label: &str, e: &C9Expected, finalized: &Finalized) {
    println!(
        "C9_K5A_FINALIZED subject={label} s4={} program={} manifest={}",
        c9_hex(&e.s4),
        c9_hex(finalized.program_identity()),
        c9_hex(finalized.evidence_manifest())
    );
}
/// One reached subject: expectations fixed, Prepared receipt, finalization,
/// the complete oracle, the Finalized receipt and custody.
fn c9_publish_and_check(label: &str, candidate: PrivateCallableMaterializedV5CandidateV1) {
    let custody = Custody::take(&candidate);
    let b = completed(candidate);
    let expected = c9_expected(&b);
    c9_receipt_prepared(label, &b);
    let finalized = b
        .finalize()
        .unwrap_or_else(|failure| panic!("NOT_REACHED {label}: {:?}", failure.error));
    let wrong = c9_u1_oracle(&expected, &finalized);
    assert!(wrong.is_empty(), "{label}: U1 oracle {wrong:?}");
    c9_receipt_finalized(label, &expected, &finalized);
    custody.check(&recover(finalized.into_behavior().into_finalization()));
}

/// U1 publication half on the finite owning routes, with the K5a-S receipts.
#[test]
fn c9_k4_u1_complete_oracle_and_k5a_finalized_receipts() {
    stack512(|| {
        for (case, candidate) in [
            fixture(
                MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
                vec![],
            ),
            textual("textual_source_scalar"),
            textual("forward_call"),
            nontrivial_chain(),
            selected_traversal(true, false),
            selected_traversal(false, false),
            selected_traversal(true, true),
            traversal_with_wrapping_callbacks(false),
            checked_cycle_with_caller(true),
        ]
        .into_iter()
        .enumerate()
        {
            c9_publish_and_check(&format!("case{case}"), candidate);
        }
    });
}

/// K5a-S for the K1a fixture subjects that the route list above does not
/// hold (C9-IMPL-7). A subject that does not reach Finalized is NOT_REACHED
/// and needs the writer's S10 disposition.
#[test]
fn c9_k5a_finalized_receipts_for_k1a_fixture_subjects() {
    stack512(|| {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
        let (module, ordinals) =
            super::super::super::super::super::super::super::super::super::super::super::tests::acyclic_direct_chain_fixture(2);
        c9_publish_and_check("chain2", fixture(module, ordinals));
        for captures in [1, 2] {
            let (module, owner) = curry_fixture(false, captures);
            c9_publish_and_check(
                &format!("curry{captures}"),
                fixture(module, vec![(owner, 1)]),
            );
        }
    });
}

/// K1c as an A-unbound declaration-order candidate (D62-F1, narrowed). Only
/// complete B equality is bound before outputs; the independently specified A
/// and OperationalPolicy are NOT bound, so the U1 local half stays OPEN and the
/// local comparison is an observation, not an invariance claim. Changed-X
/// sensitivity of S4, PREPARATION, TRANSACTION, program and manifest is
/// asserted only when X actually changed; otherwise none is claimed.
#[test]
fn c9_k1c_declaration_order_candidate_a_unbound() {
    stack512(|| {
        let [(_, declared), (_, reversed)] = c9_forward_call_order_pair();
        let (bd, br) = (&declared.behavior_witness, &reversed.behavior_witness);
        let populations = |w: &CallableBehaviorTopologyWitnessV1| {
            [
                w.owners.len(),
                w.occurrences.len(),
                w.direct_relations.len(),
                w.candidate_relations.len(),
                w.open_dependencies.len(),
                w.iterations.len(),
            ]
        };
        assert!(
            behavior_witness_equal(bd, br) && bd.identity == br.identity,
            "PREMISE_FAILED: complete B differs under declaration order: {:?} vs {:?}",
            populations(bd),
            populations(br)
        );
        let x_changed = declared.exact_witness.identity != reversed.exact_witness.identity;
        let one = completed(declared);
        let two = completed(reversed);
        let locals = |b: &super::Session| {
            let p = c9_intended(b);
            let mut bytes = vec![
                p.operational.profile.bytes.to_vec(),
                p.operational.authority.bytes.to_vec(),
            ];
            for record in p.operational.records.iter() {
                bytes.push(record.slice.bytes.to_vec());
                bytes.push(record.record.bytes.to_vec());
            }
            bytes
        };
        // Observation only: with A unbound, equality is not an invariance claim.
        let locals_equal = locals(&one) == locals(&two);
        let sensitive = |b: &super::Session| {
            let p = c9_intended(b);
            [
                p.source_binding.bytes.to_vec(),
                b.predecessor
                    .predecessor
                    .predecessor
                    .predecessor
                    .preparation
                    .envelope
                    .bytes
                    .to_vec(),
                b.predecessor.identity.bytes.to_vec(),
            ]
        };
        let (s1, s2) = (sensitive(&one), sensitive(&two));
        if x_changed {
            for (i, name) in ["S4", "PREPARATION", "TRANSACTION"].iter().enumerate() {
                assert_ne!(s1[i], s2[i], "{name} changes with X");
            }
        }
        let (e1, e2) = (c9_expected(&one), c9_expected(&two));
        let one = one
            .finalize()
            .unwrap_or_else(|failure| panic!("NOT_REACHED declared: {:?}", failure.error));
        let two = two
            .finalize()
            .unwrap_or_else(|failure| panic!("NOT_REACHED reversed: {:?}", failure.error));
        assert!(c9_u1_oracle(&e1, &one).is_empty());
        assert!(c9_u1_oracle(&e2, &two).is_empty());
        if x_changed {
            assert_ne!(one.program_identity(), two.program_identity(), "program");
            assert_ne!(one.evidence_manifest(), two.evidence_manifest(), "manifest");
        }
        println!(
            "C9_K1C x_changed={x_changed} locals_equal={locals_equal} a_premise=UNBOUND u1_local_half=OPEN{}",
            if x_changed {
                ""
            } else {
                " changed_x_sensitivity=NOT_CLAIMED"
            }
        );
    });
}

/// Narrower than the U1 local half (D59-F1): curry fixtures with one and two
/// captures have equal complete B but different capture counts, so the
/// independently specified A differs and the local half is PREMISE_FAILED for
/// this pair. What it does show: with B fixed, the local slices, records and
/// aggregate stay equal while S4, PREPARATION, TRANSACTION, manifest and
/// program all change.
#[test]
fn c9_u1_capture_sensitivity_with_complete_b_fixed() {
    stack512(|| {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
        let captures = |module: &MonoCatModule| -> usize {
            module
                .graph
                .nodes
                .iter()
                .filter_map(|(_, node)| match node {
                    MonoCatNode::CatCurry { captures: list, .. } => Some(list.len()),
                    _ => None,
                })
                .sum()
        };
        let (one, owner) = curry_fixture(false, 1);
        let (two, owner_two) = curry_fixture(false, 2);
        assert_eq!(
            (captures(&one), captures(&two)),
            (1, 2),
            "the local-half A premise fails for this pair"
        );
        let one = fixture(one, vec![(owner, 1)]);
        let two = fixture(two, vec![(owner_two, 1)]);
        assert!(
            behavior_witness_equal(&one.behavior_witness, &two.behavior_witness),
            "PREMISE_FAILED: complete B"
        );
        assert_eq!(
            one.behavior_witness.identity, two.behavior_witness.identity,
            "PREMISE_FAILED: complete B identity"
        );
        let [one, two] = [one, two].map(completed);
        let view = |b: &super::Session| {
            let p = c9_intended(b);
            let mut locals = vec![p.operational.authority.bytes.to_vec()];
            for record in p.operational.records.iter() {
                locals.push(record.slice.bytes.to_vec());
                locals.push(record.record.bytes.to_vec());
            }
            let preparation = b
                .predecessor
                .predecessor
                .predecessor
                .predecessor
                .preparation
                .envelope
                .bytes
                .to_vec();
            (
                locals,
                p.source_binding.bytes.to_vec(),
                preparation,
                b.predecessor.identity.bytes.to_vec(),
            )
        };
        let (l1, s1, p1, t1) = view(&one);
        let (l2, s2, p2, t2) = view(&two);
        assert_eq!(l1, l2, "local slices, records and aggregate");
        assert_ne!(s1, s2, "S4");
        assert_ne!(p1, p2, "PREPARATION");
        assert_ne!(t1, t2, "TRANSACTION");
        let one = one
            .finalize()
            .unwrap_or_else(|failure| panic!("NOT_REACHED one: {:?}", failure.error));
        let two = two
            .finalize()
            .unwrap_or_else(|failure| panic!("NOT_REACHED two: {:?}", failure.error));
        assert_ne!(one.evidence_manifest(), two.evidence_manifest(), "manifest");
        assert_ne!(one.program_identity(), two.program_identity(), "program");
    });
}

/// K4-U2 (R2-5; C9-IMPL-3): coordinated foreign S4. The intended and foreign
/// sessions are both kept alive; the intended expectations, including its S4,
/// are fixed before either View exists, and the complete S4 inequality is
/// shown first (equal bytes would be NONDISCRIMINATING). The whole
/// finalize_checked path then runs with both Views taking only the foreign
/// session's S4 at the private seam. Its own checks agree with each other; the
/// independent oracle must report exactly the two frame-0 mismatches.
#[test]
fn c9_k4_u2_coordinated_foreign_source_binding_is_caught_by_the_oracle() {
    stack512(|| {
        let intended = completed(textual("textual_source_scalar"));
        let foreign = completed(textual("forward_call"));
        let expected = c9_expected(&intended);
        let foreign_s4 = &c9_intended(&foreign).source_binding;
        assert_eq!(foreign_s4.domain, records::SOURCE, "foreign S4 domain");
        assert_eq!(
            foreign_s4.digest,
            stable_digest(records::SOURCE, &foreign_s4.bytes),
            "foreign S4 digest"
        );
        assert_ne!(
            &*foreign_s4.bytes,
            expected.s4.as_slice(),
            "NONDISCRIMINATING: equal S4 bytes"
        );
        let foreign_bytes = foreign_s4.bytes.to_vec();
        let finalized = intended
            .finalize_core(
                CBudgets::default(),
                |_| Ok(()),
                |_| Ok(()),
                Some(&foreign.predecessor),
            )
            .unwrap_or_else(|failure| panic!("NOT_REACHED: {:?}", failure.error));
        let [authorities, ..] = c9_program(finalized.program_identity());
        let (manifest, _, _) = c9_manifest(finalized.evidence_manifest());
        assert_eq!(authorities[0], foreign_bytes, "emitted program frame 0");
        assert_eq!(manifest[0], foreign_bytes, "emitted manifest frame 0");
        assert_eq!(
            c9_u1_oracle(&expected, &finalized),
            vec![
                "program authority 0".to_string(),
                "manifest authority 0".to_string()
            ],
            "the oracle catches exactly the coordinated substitution"
        );
        drop(foreign);
    });
}

// G2 indexed scheduler, C119-3 option (a): private typed readiness under the
// frozen predecessor scheduler and the indexed scheduler, each built entirely on
// this worker thread with its selector in force. The subject has one component,
// asserted below. One kernel call's scheduler then costs 6 physical units before
// (two reservation fees; VISIT for the done push, the round, the candidate and
// the output append) and 37 after (the C = 1, D = 0 account: VISIT 23 events plus
// 7 pushes, CLEANUP 5, GRAPH 2), so 31 more per call. B calls the kernel twice
// (owner and independent) and C once more for its fresh reconstruction: B's
// stage work moves by 62, C's by 31 and the whole total by 93. A's stage work and
// counts 0..10 do not move.
#[test]
fn i3c_ea4c_indexed_scheduler_moves_only_b_c_and_whole_readiness_work() {
    use crate::compiler::effect_resolution::completed_behavior::scheduler_tests::with_predecessor_scheduler;
    stack512(|| {
        let build = || {
            let candidate = textual("textual_source_scalar");
            let custody = Custody::take(&candidate);
            let finalized = completed(candidate).finalize().unwrap();
            (custody, finalized)
        };
        let (old_custody, old) = with_predecessor_scheduler(build);
        let (new_custody, new) = build();
        assert_eq!(old.predecessor.completed.components.len(), 1);
        assert_eq!(new.predecessor.completed.components.len(), 1);

        let s = scope_of(&new.predecessor).independent();
        same_source(&s, &old.predecessor.projection, &new.predecessor.projection).unwrap();
        same_completion(&s, &old.predecessor.completed, &new.predecessor.completed).unwrap();
        assert_eq!(
            old.predecessor.predecessor.identity.bytes.as_ref(),
            new.predecessor.predecessor.identity.bytes.as_ref()
        );
        assert_eq!(old.program_identity(), new.program_identity());
        assert_eq!(old.evidence_manifest(), new.evidence_manifest());

        assert_eq!(new.readiness.counts[..11], old.readiness.counts[..11]);
        let [a, b, c, whole] = old.readiness.work;
        assert_eq!(new.readiness.work, [a, b + 62, c + 31, whole + 93]);
        let [a, b, c, whole] = new.readiness.work;
        assert_eq!(whole, a + b + c);
        assert_eq!(new.readiness.counts[11] as u64, whole);

        old_custody.check(&recover(old.into_behavior().into_finalization()));
        new_custody.check(&recover(new.into_behavior().into_finalization()));
    });
}
// T31: characterize the existing private Fixture/Baseline/V2 owner chain.
// These assertions neither mint an owner nor change a quota or an entry rule.
#[test]
fn i3c_t31_owning_success_recovery_and_drop_512k() {
    stack512(|| {
        for recover_owner in [true, false] {
            let candidate = selected_traversal(true, false);
            let custody = Custody::take(&candidate);
            let a = ready(candidate);
            let a_live = a.predecessor.accounting().live;
            let a_identity = a.identity.bytes.to_vec();
            let b = a.complete_behavior().unwrap();
            let scope = scope_of(&b);
            let b_live = scope.snapshot().live;
            let finalized = b.finalize().unwrap();
            assert_eq!(
                finalized.predecessor.predecessor.identity.bytes.as_ref(),
                a_identity
            );
            let work = finalized.readiness.work;
            assert_eq!(work[3], work[0] + work[1] + work[2]);
            let spent = scope.snapshot().combined;
            if recover_owner {
                let b = finalized.into_behavior();
                assert_eq!(scope.snapshot().live, b_live);
                assert_eq!(scope.snapshot().combined, spent);
                let a = b.into_finalization();
                assert_eq!(scope.snapshot().live, a_live);
                assert_eq!(scope.snapshot().combined, spent);
                let candidate = recover(a);
                custody.check(&candidate);
                assert_eq!(scope.snapshot().live, METER_PAYLOAD);
                assert_eq!(scope.snapshot().combined, spent);
                drop(candidate);
            } else {
                drop(finalized);
                assert_eq!(scope.snapshot().live, METER_PAYLOAD);
                assert_eq!(scope.snapshot().combined, spent);
            }
            eprintln!(
                "SOURCE T31 L0 recover={recover_owner} work={work:?} spent={spent} live_after={}",
                scope.snapshot().live
            );
        }
    });
}

#[test]
fn i3c_t31_finite_immediate_b_and_c_retries_retain_accounts_512k() {
    stack512(|| {
        let candidate = selected_traversal(true, false);
        let custody = Custody::take(&candidate);
        let a = ready(candidate);
        let a_identity = a.identity.bytes.to_vec();
        let a_counts = a.predecessor.finalization_budget.as_ref().unwrap().counts;
        let a_work = a.predecessor.finalization_budget.as_ref().unwrap().work;
        let before_b = a.predecessor.accounting();
        let mut b_failed_checkpoints = Vec::new();
        let failure = a
            .complete_behavior_checked(
                super::super::Budgets::default(),
                |at| {
                    b_failed_checkpoints.push(at);
                    assert_eq!(at, 0, "B suffix is NOT REACHED");
                    Err(Error::Malformed("T31 B entry"))
                },
                |_, _| panic!("B inspection is NOT REACHED"),
            )
            .unwrap_err();
        assert_eq!(failure.error, Error::Malformed("T31 B entry"));
        assert_eq!(b_failed_checkpoints, [0]);
        let a = failure.predecessor;
        assert_eq!(a.identity.bytes.as_ref(), a_identity);
        assert_eq!(
            a.predecessor.finalization_budget.as_ref().unwrap().counts,
            a_counts
        );
        assert_eq!(
            a.predecessor.finalization_budget.as_ref().unwrap().work,
            a_work
        );
        assert_eq!(a.predecessor.accounting().live, before_b.live);
        let prefix = a.behavior_budget.as_ref().unwrap();
        assert_eq!(prefix.counts, [[0; 17]; 2]);
        assert_eq!(prefix.work, [prefix.entry_work, 0]);
        assert!(prefix.entry_work > 0);
        let b_prefix = prefix.work[0];
        assert_eq!(
            a.predecessor.accounting().combined - before_b.combined,
            b_prefix
        );
        let mut b_checkpoints = Vec::new();
        let b = a
            .complete_behavior_checked(
                super::super::Budgets::default(),
                |at| {
                    b_checkpoints.push(at);
                    Ok(())
                },
                |_, _| Ok(()),
            )
            .unwrap();
        assert_eq!(b_checkpoints.first(), Some(&0));
        assert_eq!(b_checkpoints.last(), Some(&4));
        assert!(b.publication_budget.is_none());
        let b_work = b.predecessor.behavior_budget.as_ref().unwrap().work;
        let b_counts = b.predecessor.behavior_budget.as_ref().unwrap().counts;
        assert!(b_work[0] > b_prefix);
        assert_eq!(
            b.predecessor
                .predecessor
                .finalization_budget
                .as_ref()
                .unwrap()
                .counts,
            a_counts
        );
        assert_eq!(
            b.predecessor
                .predecessor
                .finalization_budget
                .as_ref()
                .unwrap()
                .work,
            a_work
        );
        let scope = scope_of(&b);
        assert_eq!(scope.snapshot().combined - before_b.combined, b_work[0]);
        let before_c = scope.snapshot();
        let mut c_failed_checkpoints = Vec::new();
        let failure = b
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    c_failed_checkpoints.push(at);
                    assert_eq!(at, 0, "C suffix is NOT REACHED");
                    Err(Error::Malformed("T31 C entry"))
                },
                |_| panic!("C inspection is NOT REACHED"),
            )
            .unwrap_err();
        assert_eq!(failure.error, Error::Malformed("T31 C entry"));
        assert_eq!(c_failed_checkpoints, [0]);
        let b = failure.predecessor;
        assert_eq!(scope.snapshot().live, before_c.live);
        assert_eq!(
            b.predecessor.behavior_budget.as_ref().unwrap().counts,
            b_counts
        );
        assert_eq!(b.predecessor.behavior_budget.as_ref().unwrap().work, b_work);
        let c_prefix = b.publication_budget.as_ref().unwrap();
        assert_eq!(c_prefix.counts, [[0; 11]; 2]);
        assert_eq!(c_prefix.work, [c_prefix.entry_work[0], 0]);
        assert_eq!(c_prefix.entry_work[1], 0);
        assert!(c_prefix.work[0] > 0);
        let c_prefix_work = c_prefix.work[0];
        assert_eq!(scope.snapshot().combined - before_c.combined, c_prefix_work);
        let mut c_checkpoints = Vec::new();
        let finalized = b
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    c_checkpoints.push(at);
                    Ok(())
                },
                |_| Ok(()),
            )
            .unwrap();
        assert_eq!(c_checkpoints, (0..=9).collect::<Vec<_>>());
        let [aw, bw, cw, whole] = finalized.readiness.work;
        assert_eq!(aw, a_work[0]);
        assert_eq!(bw, b_work[0]);
        assert!(cw > c_prefix_work);
        assert_eq!(whole, aw + bw + cw);
        assert_eq!(scope.snapshot().combined - before_c.combined, cw);
        assert_eq!(
            finalized
                .predecessor
                .predecessor
                .behavior_budget
                .as_ref()
                .unwrap()
                .counts,
            b_counts
        );
        eprintln!(
            "SOURCE T31 L1/L2 b_failed={b_failed_checkpoints:?} b_retry={b_checkpoints:?} c_failed={c_failed_checkpoints:?} c_retry={c_checkpoints:?} a_work={a_work:?} b_work={b_work:?} c_work={cw} whole={whole}"
        );
        let candidate = recover(finalized.into_behavior().into_finalization());
        custody.check(&candidate);
        assert_eq!(scope.snapshot().live, METER_PAYLOAD);
    });
}

#[test]
fn i3c_t31_b_failure_backward_endpoint_attempt_keeps_a_guard_512k() {
    stack512(|| {
        let candidate = selected_traversal(true, false);
        let custody = Custody::take(&candidate);
        let a = ready(candidate);
        let endpoint_identity = a.predecessor.identity.bytes.to_vec();
        let a_counts = a.predecessor.finalization_budget.as_ref().unwrap().counts;
        let a_work = a.predecessor.finalization_budget.as_ref().unwrap().work;
        let mut checkpoints = Vec::new();
        let failure = a
            .complete_behavior_checked(
                super::super::Budgets::default(),
                |at| {
                    checkpoints.push(at);
                    if at == 4 {
                        Err(Error::Malformed("T31 late B"))
                    } else {
                        Ok(())
                    }
                },
                |_, _| Ok(()),
            )
            .unwrap_err();
        assert_eq!(failure.error, Error::Malformed("T31 late B"));
        assert_eq!(checkpoints.last(), Some(&4));
        let a = failure.predecessor;
        let b_spent = a.behavior_budget.as_ref().unwrap().work;
        assert!(b_spent[0] > 0 && b_spent[1] > 0);
        assert_eq!(
            a.predecessor.finalization_budget.as_ref().unwrap().counts,
            a_counts
        );
        assert_eq!(
            a.predecessor.finalization_budget.as_ref().unwrap().work,
            a_work
        );
        let before_back = a.predecessor.accounting();
        let endpoint = a.into_endpoint();
        let after_back = endpoint.accounting();
        assert!(after_back.live < before_back.live);
        assert_eq!(after_back.combined, before_back.combined);
        assert_eq!(endpoint.identity.bytes.as_ref(), endpoint_identity);
        assert_eq!(
            endpoint.finalization_budget.as_ref().unwrap().counts,
            a_counts
        );
        assert_eq!(endpoint.finalization_budget.as_ref().unwrap().work, a_work);
        // The registry census is the independent OriginClass table, not a
        // successful second A sampled to choose a cap. Keep the actual cap.
        let demand = OriginClass::ALL.len();
        let limit = Ea4aBudgets::default().limit(Resource::OriginPolicyRecords);
        assert_eq!(demand, 5);
        for lane in a_counts {
            assert_eq!(lane[Resource::OriginPolicyRecords.index()], demand);
            assert!(lane[Resource::OriginPolicyRecords.index()] + demand > limit);
        }
        let mut retry_checkpoints = Vec::new();
        let failure = endpoint
            .begin_finalization_checked(
                Ea4aBudgets::default(),
                |at| {
                    retry_checkpoints.push(at);
                    Ok(())
                },
                |_| panic!("new A core inspection is NOT REACHED"),
            )
            .unwrap_err();
        assert_eq!(
            failure.error,
            Error::FinalizationLimit {
                resource: Resource::OriginPolicyRecords,
                limit
            }
        );
        assert_eq!(retry_checkpoints, [0]);
        let endpoint = failure.predecessor;
        let budget = endpoint.finalization_budget.as_ref().unwrap();
        assert_eq!(budget.counts, a_counts);
        assert!(budget.work[0] > a_work[0]);
        assert_eq!(endpoint.accounting().live, after_back.live);
        assert!(endpoint.accounting().combined > after_back.combined);
        eprintln!(
            "SOURCE T31 L3 B={checkpoints:?} A_retry={retry_checkpoints:?} first_refusal={:?} origin_prefix=5 origin_demand={demand} cap={limit} discarded_b_work={b_spent:?} B_after_new_A=NOT_REACHED",
            failure.error
        );
        let candidate = endpoint
            .into_resolved()
            .into_ea2()
            .into_preparation()
            .into_inputs()
            .into_predecessor()
            .candidate;
        custody.check(&candidate);
    });
}

#[test]
fn i3c_t31_c_failure_backward_a_attempt_keeps_b_guard_512k() {
    stack512(|| {
        let candidate = selected_traversal(true, false);
        let custody = Custody::take(&candidate);
        let a = ready(candidate);
        let a_live = a.predecessor.accounting().live;
        let b = a.complete_behavior().unwrap();
        let scope = scope_of(&b);
        let a_counts = b
            .predecessor
            .predecessor
            .finalization_budget
            .as_ref()
            .unwrap()
            .counts;
        let a_work = b
            .predecessor
            .predecessor
            .finalization_budget
            .as_ref()
            .unwrap()
            .work;
        let b_counts = b.predecessor.behavior_budget.as_ref().unwrap().counts;
        let b_work = b.predecessor.behavior_budget.as_ref().unwrap().work;
        let b_entry = b.predecessor.behavior_budget.as_ref().unwrap().entry_work;
        let mut checkpoints = Vec::new();
        let failure = b
            .finalize_checked(
                CBudgets::default(),
                |at| {
                    checkpoints.push(at);
                    if at == 8 {
                        Err(Error::Malformed("T31 late C"))
                    } else {
                        Ok(())
                    }
                },
                |_| Ok(()),
            )
            .unwrap_err();
        assert_eq!(failure.error, Error::Malformed("T31 late C"));
        assert_eq!(checkpoints, (0..=8).collect::<Vec<_>>());
        let b = failure.predecessor;
        let old_c = b.publication_budget.as_ref().unwrap().work;
        assert!(old_c[0] > 0 && old_c[1] > 0);
        let spent = scope.snapshot().combined;
        let a = b.into_finalization();
        assert_eq!(scope.snapshot().live, a_live);
        assert_eq!(scope.snapshot().combined, spent);
        assert_eq!(
            a.predecessor.finalization_budget.as_ref().unwrap().counts,
            a_counts
        );
        assert_eq!(
            a.predecessor.finalization_budget.as_ref().unwrap().work,
            a_work
        );
        let retained_b = a.behavior_budget.as_ref().unwrap();
        assert_eq!(retained_b.counts, b_counts);
        assert_eq!(retained_b.work, b_work);
        assert_eq!(retained_b.entry_work, b_entry);
        let mut rebuilt_checkpoints = Vec::new();
        let b = a
            .complete_behavior_checked(
                super::super::Budgets::default(),
                |at| {
                    rebuilt_checkpoints.push(at);
                    Ok(())
                },
                |_, _| Ok(()),
            )
            .unwrap();
        assert_eq!(rebuilt_checkpoints.last(), Some(&4));
        assert!(b.publication_budget.is_none());
        let rebuilt_b = b.predecessor.behavior_budget.as_ref().unwrap();
        assert!(rebuilt_b.work[0] > b_work[0]);
        for (old_lane, new_lane) in b_counts.iter().zip(rebuilt_b.counts.iter()) {
            assert!(old_lane.iter().zip(new_lane).all(|(old, new)| new >= old));
        }
        let rebuilt_b_work = rebuilt_b.work;
        let finalized = b.finalize().unwrap();
        assert_eq!(finalized.readiness.work[0], a_work[0]);
        assert_eq!(finalized.readiness.work[1], rebuilt_b_work[0]);
        assert!(scope.snapshot().combined > spent);
        eprintln!(
            "SOURCE T31 L4 C_failed={checkpoints:?} C_checkpoint9=NOT_REACHED old_c_discarded={old_c:?} B_rebuilt={rebuilt_checkpoints:?} b_before={b_work:?} b_after={rebuilt_b_work:?} new_C=SUCCESS scope_spent={}",
            scope.snapshot().combined
        );
        let candidate = recover(finalized.into_behavior().into_finalization());
        custody.check(&candidate);
        assert_eq!(scope.snapshot().live, METER_PAYLOAD);
    });
}
