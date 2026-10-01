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
                let view = View {
                    scope: &s,
                    a: &b.predecessor,
                    projection: &b.projection,
                    completed: &b.completed,
                };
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
