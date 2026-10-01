//! The new hidden I3-B dynamic prefix read/copy, through its owning loop.
use super::*;
use std::mem::size_of;

#[test]
fn fpre_i3b_hidden_prefix_read_and_owned_storage_exact_one_short() {
    on_route_stack(|| {
        let input = CountdownSource::new();
        let original = input.typed();
        let candidate = match selected_entry(original.clone(), None).prepare() {
            PrivateI2paPrepareResultV1::Prepared(prepared) => commit_private_candidate(prepared),
            PrivateI2paPrepareResultV1::Rejected(failure) => panic!(
                "genuine hidden source must reach I3-B: {:?}: {:?}",
                failure.stage, failure.error
            ),
        };
        // Same genuine owning entrance used in i3b_resolution_tests. No fixture
        // re-entry, supplied hidden record, changed default limit, or injection.
        let inputs = Inputs::begin(
            prepare_private_i3a_v3(candidate, Limits::default()).unwrap(),
            Limits::default(),
        )
        .unwrap();
        let stage = Preparation::begin(inputs, BoundRequest::NoExplicitClaims, Limits::default())
            .unwrap()
            .build()
            .unwrap();
        let module = stage
            .preparation
            .inputs
            .predecessor
            .candidate
            .source
            .module();
        let (node, record) = sole_hidden(module);
        assert_eq!(record.capture_prefix().len(), 1);
        assert_eq!(record.kind(), IterateCaptureKind::HiddenClosureEnvironment);
        assert!(matches!(
            module.callable_signatures.objects[record.capture_prefix()[0]],
            SemanticObject::Unit
        ));
        let coordinate = stage
            .definitions
            .iter()
            .enumerate()
            .find_map(|(definition, def)| {
                def.records
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.node == node)
                    .map(|(row, _)| control::Coordinate { definition, row })
            })
            .expect("actual hidden Iterate record in owning EA-2 stage");

        // First prove the exact production build admits this owner/root/step and
        // calls the extracted loop. Subsequent controls exercise that same loop.
        let normal = Scope::new(Limits::default()).unwrap();
        let equation = control::build(&normal, &stage, coordinate, &mut control::Meter::default())
            .unwrap()
            .expect("owning hidden Iterate equation");
        assert!(matches!(
            &equation,
            control::Equation::Iterate {
                capture_kind: IterateCaptureKind::HiddenClosureEnvironment,
                capture_count: 1, components, ..
            } if components.len() == 2 && components[0] == record.capture_prefix()[0]
        ));
        drop(equation);
        assert_eq!(normal.snapshot().live, METER_PAYLOAD);

        // Independent operands from the production loop and Owned<Id>::push.
        // All quotas below are reduced from default, never relaxed.
        let prior_read = 7u64;
        let id_bytes = u64::try_from(size_of::<crate::pcg::ids::SemanticObjectId>()).unwrap();
        let object_bytes = u64::try_from(size_of::<SemanticObject>()).unwrap();
        let prefix_reads = id_bytes.checked_add(object_bytes).unwrap();
        for (resource, exact) in [(READ, true), (READ, false), (8usize, true), (8usize, false)] {
            let mut limits = Limits::default();
            if resource == READ {
                limits.work[0][READ] = prior_read + prefix_reads - u64::from(!exact);
            } else {
                limits.live = METER_PAYLOAD + id_bytes - u64::from(!exact);
            }
            let scope = Scope::new(limits).unwrap();
            scope
                .charge(READ, usize::try_from(prior_read).unwrap())
                .unwrap();
            let before = scope.snapshot();
            let mut components = Owned::new(&scope);
            let mut meter = control::Meter::default();
            let outcome =
                control::append_hidden_prefix(&scope, module, record, &mut components, &mut meter);

            let copied = exact;
            let added_read = if resource == READ && !exact {
                id_bytes
            } else {
                prefix_reads
            };
            // read<T> atomically reserves READ, LOOKUP 1 and VISIT 1.
            // A denied object read commits none of its three debits.
            let read_count = if resource == READ && !exact {
                1u64
            } else {
                2u64
            };
            let mut expected = before;
            expected.work[0][READ] += added_read;
            expected.work[0][VISIT] += read_count;
            expected.work[0][LOOKUP] += read_count + 1;
            if copied {
                expected.work[0][VISIT] += 1;
                expected.work[0][CLEANUP] += 1;
                expected.live += id_bytes;
                expected.peak = expected.peak.max(expected.live);
            }
            expected.combined += added_read + 2 * read_count + 1 + if copied { 2 } else { 0 };
            if exact {
                outcome.unwrap();
                assert_eq!(components.as_ref(), record.capture_prefix());
            } else {
                let expected_error = if resource == READ {
                    Error::Limit {
                        lane: Lane::A,
                        resource: READ,
                        prior: prior_read + id_bytes,
                        amount: object_bytes,
                        limit: prior_read + prefix_reads - 1,
                    }
                } else {
                    Error::Limit {
                        lane: Lane::A,
                        resource: 8,
                        prior: METER_PAYLOAD,
                        amount: id_bytes,
                        limit: METER_PAYLOAD + id_bytes - 1,
                    }
                };
                assert_eq!(outcome, Err(expected_error));
                assert!(
                    components.is_empty(),
                    "no prefix publication after denied read/allocation"
                );
            }
            assert_eq!(
                scope.snapshot(),
                expected,
                "accepted charges persist; denied atomic debit does not commit"
            );
            assert_eq!(scope.snapshot().work[0][WRITE], before.work[0][WRITE]);
            assert!(semantic_authority_parts_preserved_for_test(
                original.module(),
                original.structures(),
                module,
                stage
                    .preparation
                    .inputs
                    .predecessor
                    .candidate
                    .source
                    .structures(),
            ));
            println!(
                "F_PRE_HIDDEN_PREFIX_ACCOUNT resource={resource} exact={exact} before={before:?} after={:?} copied={}",
                scope.snapshot(),
                components.len()
            );
            drop(components);
            expected.live = before.live;
            assert_eq!(
                scope.snapshot(),
                expected,
                "cleanup releases storage and retains spent work"
            );
        }
        // Return the complete owning predecessor after every control; source
        // custody is structural, including SecondaryMap defaults/stored shape.
        let returned = stage.into_preparation().into_inputs().into_predecessor();
        assert!(semantic_authority_parts_preserved_for_test(
            original.module(),
            original.structures(),
            returned.candidate.source.module(),
            returned.candidate.source.structures(),
        ));
    });
}
