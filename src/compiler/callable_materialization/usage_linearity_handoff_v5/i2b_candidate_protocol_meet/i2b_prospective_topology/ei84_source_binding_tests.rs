//! Source-only S4: complete nested authority, separate format and operation controls.
use super::*;

const OLD: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_SOURCE_BINDING\0V3";
const NEW: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_SOURCE_BINDING\0V4";

fn frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    out.extend_from_slice(bytes);
}

// Separate byte specification; never invokes the production identity encoder.
fn specified(c: &PrivateCallableMaterializedV5CandidateV1) -> Vec<u8> {
    let mut bytes = NEW.to_vec();
    bytes.extend_from_slice(&4u16.to_le_bytes());
    frame(
        &mut bytes,
        c.source_behavior_binding.identity.canonical_bytes(),
    );
    bytes
}

#[test]
fn i3a_ei84_source_v4_contains_one_complete_checked_binding() {
    stack512(|| {
        for c in [
            fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
            textual("textual_source_scalar"),
            textual("forward_call"),
        ] {
            let before = Custody::take(&c);
            let expected = specified(&c);
            let x = c.exact_witness.identity.canonical_bytes().len();
            let old_len = OLD.len()
                + 2
                + 8
                + x
                + 8
                + c.source_behavior_binding.identity.canonical_bytes().len();
            let p = prepare_private_i3a_v3(c, Limits::default()).unwrap();
            before.check(&p.candidate);
            assert_eq!(p.source_binding.domain, NEW);
            assert_eq!(&*p.source_binding.bytes, expected);
            assert_eq!(old_len - p.source_binding.bytes.len(), 8 + x);
            let c = &p.candidate;
            let mode = c.callable_source.core.identity.mode();
            let binding = c.source_behavior_binding.identity.canonical_bytes();
            let start = SourceBehaviorBindingRootV1::domain(mode).len() + 4;
            let n = u64::from_le_bytes(binding[start..start + 8].try_into().unwrap()) as usize;
            assert_eq!(n, x);
            assert_eq!(
                &binding[start + 8..start + 8 + n],
                c.exact_witness.identity.canonical_bytes()
            );
            assert_eq!(
                &p.envelope.bytes[..records::ENVELOPE.len()],
                records::ENVELOPE
            );
            assert_eq!(
                &p.envelope.bytes[records::ENVELOPE.len()..][..2],
                &3u16.to_le_bytes()
            );
            println!(
                "EI84_S4 exact={} binding={} source={} removed={} local_records={}",
                x,
                binding.len(),
                p.source_binding.bytes.len(),
                old_len - p.source_binding.bytes.len(),
                p.operational.records.len()
            );
        }
    });
}

#[test]
fn i3a_ei84_source_v4_rejects_old_mixed_and_coherent_substituted_encodings() {
    stack512(|| {
        let c = textual("textual_source_scalar");
        let scope = Scope::new(Limits::default()).unwrap();
        entry::check(&scope.independent(), &c).unwrap();
        let expected =
            records::source_v4(&scope, c.source_behavior_binding.identity.canonical_bytes())
                .unwrap();
        let other = fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]);
        for mode in 0..6 {
            let (domain, version) = match mode {
                0 => (OLD, 3),
                1 => (OLD, 4),
                2 => (NEW, 3),
                _ => (NEW, 4),
            };
            let altered = records::identity(&scope, domain, |out| {
                out.u16(version)?;
                if mode == 0 || mode == 3 {
                    out.framed(c.exact_witness.identity.canonical_bytes())?;
                }
                out.framed(if mode == 4 {
                    other.source_behavior_binding.identity.canonical_bytes()
                } else {
                    c.source_behavior_binding.identity.canonical_bytes()
                })?;
                if mode == 5 {
                    out.u8(0)?;
                }
                Ok(())
            })
            .unwrap();
            // Both operands have correct full-byte digests. Compare domains and
            // complete encodings, including exact termination, in both directions.
            assert_eq!(
                altered.digest,
                stable_digest(altered.domain, &altered.bytes)
            );
            let error = Error::Malformed(if domain == OLD {
                "V3 domain"
            } else {
                "V3 independent encoding"
            });
            assert_eq!(
                check::check_identity(&scope.independent(), &expected, &altered),
                Err(error)
            );
            assert_eq!(
                check::check_identity(&scope.independent(), &altered, &expected),
                Err(error)
            );
        }
    });
}

#[test]
fn i3a_ei84_coherent_exact_and_p_substitution_keeps_source_refusal_and_custody() {
    stack512(|| {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
        let (m, d) = curry_fixture(false, 1);
        let mut c = fixture(m, vec![(d, 1)]);
        let (m, d) = curry_fixture(false, 2);
        let other = fixture(m, vec![(d, 1)]);
        let scope = Scope::new(Limits::default()).unwrap();
        entry::check(&scope.independent(), &c).unwrap();
        entry::check(&scope.independent(), &other).unwrap();
        assert!(behavior_witness_equal(
            &c.behavior_witness,
            &other.behavior_witness
        ));
        assert_ne!(c.exact_witness.identity, other.exact_witness.identity);
        // Preserve the original source/core/D owner. Substitute the valid exact
        // witness and matching complete P binding together, not stale digests.
        c.exact_witness = other.exact_witness;
        c.source_behavior_binding = other.source_behavior_binding;
        assert_eq!(
            c.source_behavior_binding.exact_source,
            c.exact_witness.identity
        );
        let before = Custody::take(&c);
        let failure = prepare_private_i3a_v3(c, Limits::default()).unwrap_err();
        assert_eq!(failure.stage, Stage::Entry);
        assert_eq!(failure.error, Error::Malformed("exact source link"));
        before.check(&failure.candidate);
        assert_eq!(failure.accounting.live, 0);
    });
}

// Enumerate the four specified append operations and their logical growth.
// The expected cost never reads emitted accounting or the S encoder's output.
fn encoding_account(n: usize) -> ([u64; 7], u64) {
    let (mut len, mut cap, mut moved, mut grows, mut peak) = (0usize, 0usize, 0usize, 0u64, 0usize);
    for width in [NEW.len(), 2, 8, n] {
        if len + width > cap {
            let next = (2 * cap).max(len + width);
            peak = peak.max(cap + next);
            moved += len;
            cap = next;
            grows += 1;
        }
        len += width;
    }
    let mut work = [0; 7];
    work[READ] = (len + moved + NEW.len() + len) as u64;
    work[WRITE] = (len + moved) as u64;
    work[CLEANUP] = grows;
    (work, METER_PAYLOAD + peak as u64)
}

#[test]
fn i3a_ei84_source_v4_exact_one_short_read_write_and_live_boundaries() {
    stack512(|| {
        let c = textual("forward_call");
        let before = Custody::take(&c);
        let binding = c.source_behavior_binding.identity.canonical_bytes();
        assert!(binding.len() > 2 * NEW.len());
        let (work, peak) = encoding_account(binding.len());
        for lane in [Lane::A, Lane::I] {
            for boundary in [READ, WRITE, 8] {
                for short in [false, true] {
                    let mut limits = Limits::default();
                    if boundary == 8 {
                        limits.live = peak - u64::from(short);
                    } else {
                        limits.work[usize::from(lane == Lane::I)][boundary] =
                            work[boundary] - u64::from(short);
                    }
                    let root = Scope::new(limits).unwrap();
                    let scope = if lane == Lane::I {
                        root.independent()
                    } else {
                        root.clone()
                    };
                    let result = records::source_v4(&scope, binding);
                    if short {
                        let encoded = (NEW.len() + 2 + 8 + binding.len()) as u64;
                        let (prior, amount, limit) = match boundary {
                            READ => (work[WRITE], NEW.len() as u64 + encoded, work[READ] - 1),
                            WRITE => (
                                work[WRITE] - binding.len() as u64,
                                binding.len() as u64,
                                work[WRITE] - 1,
                            ),
                            8 => (METER_PAYLOAD + 2 * NEW.len() as u64, encoded, peak - 1),
                            _ => unreachable!(),
                        };
                        assert_eq!(
                            result.unwrap_err(),
                            Error::Limit {
                                lane,
                                resource: boundary,
                                prior,
                                amount,
                                limit,
                            }
                        );
                        assert!(scope.snapshot().work[usize::from(lane == Lane::I)][READ] > 0);
                    } else {
                        let identity = result.unwrap();
                        assert_eq!(&*identity.bytes, specified(&c));
                        let mut expected = work;
                        if lane == Lane::A {
                            expected[VISIT] += 1;
                            expected[CLEANUP] += 1;
                        }
                        assert_eq!(
                            scope.snapshot().work[usize::from(lane == Lane::I)],
                            expected
                        );
                        assert_eq!(scope.snapshot().peak, peak);
                        drop(identity);
                    }
                    assert_eq!(scope.snapshot().live, METER_PAYLOAD);
                    before.check(&c);
                }
            }
        }
    });
}

// SOURCE: RC2's dependency control uses the actual operational builder and
// independent reconstruction. Raw excluded-field mutants below are deliberately
// NOT offered as a second valid Eligible source or as the deferred X8 positive.
type Rc2OperationalBytes = (Vec<u8>, Vec<u8>, Vec<(Vec<u8>, Vec<u8>)>);

fn rc2_operational(c: &PrivateCallableMaterializedV5CandidateV1) -> Rc2OperationalBytes {
    let s = Scope::new(Limits::default()).unwrap();
    let retained = view::View::retained(&s, &c.behavior_witness).unwrap();
    let bound = view::bind(&s, &retained).unwrap();
    let graph = graph::make_graph(&s, retained.owners.len(), &bound.pairs).unwrap();
    let partition = graph::components_a(&s, &graph).unwrap();
    let p = records::build(
        &s,
        &retained,
        &bound,
        &partition,
        c.behavior_witness.identity.canonical_bytes(),
    )
    .unwrap();
    let core = &c.callable_source.core;
    let i = s.independent();
    let projected = check::project(
        &i,
        view::CoreBehavior {
            owners: &core.predecessor.shadow.owners,
            occurrences: &core.occurrences,
            direct: &core.direct_edges,
            candidates: &core.candidate_edges,
            open: &core.open_dependencies,
            iterations: &core.iterations,
        },
    )
    .unwrap();
    view::equal(&i, projected.view(), &retained).unwrap();
    let checked = projected.finish(&i).unwrap();
    let old = legacy::reconstruct(
        &i,
        checked.view(),
        checked.bound(),
        checked.partition(),
        &c.behavior_witness,
    )
    .unwrap();
    check::verify(&i, &checked, &old.behavior.bytes, &p).unwrap();
    (
        p.profile.bytes.to_vec(),
        p.authority.bytes.to_vec(),
        p.records
            .iter()
            .map(|r| (r.slice.bytes.to_vec(), r.record.bytes.to_vec()))
            .collect(),
    )
}

fn rc2_capture_candidate(count: usize, entry: bool) -> PrivateCallableMaterializedV5CandidateV1 {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
    let (module, owner) = curry_fixture(false, count);
    if !entry {
        return fixture(module, vec![(owner, 1)]);
    }
    let mut p = PrivateI2paConstructionSessionV1::fixture(
        super::super::super::dimension_acquisition::typed_preserving_original(module),
        [(owner, 1)].into_iter().collect(),
        I2paLimitsV1::default(),
        None,
    );
    p.derivation_profile =
        dimension_acquisition::complete::SelectedProfile::entry().with_invocation_v2();
    commit(p)
}

#[test]
fn rc2_c9_excluded_candidate_fields_do_not_feed_operational_reconstruction() {
    stack512(|| {
        let names = [
            "exact witness",
            "source behavior binding",
            "parameter and result usage",
            "capture contracts and provenance",
            "invocation guarantee",
            "environment guarantee",
            "escape guarantee",
            "duplicable guarantee",
            "discardable guarantee",
            "subject requirements",
            "eligibility policy",
            "P validation indexes",
            "I1 work counters",
            "reconstruction report work",
            "terminal V4 correspondence work",
            "subject readiness",
            "declaration registry",
            "construction producer records",
            "rule producer identity",
            "ordinary origin provenance root",
            "traversal origin provenance root",
            "protocol meet subject evidence",
        ];
        for (case, name) in names.iter().enumerate() {
            let mut c = rc2_capture_candidate(1, false);
            let other = rc2_capture_candidate(2, false);
            entry::check(&Scope::new(Limits::default()).unwrap(), &c).unwrap();
            let before = rc2_operational(&c);
            let predecessor = &mut c.callable_source.core.predecessor;
            match case {
                0 => {
                    assert_ne!(c.exact_witness.identity, other.exact_witness.identity);
                    c.exact_witness = other.exact_witness;
                }
                1 => {
                    assert_ne!(
                        c.source_behavior_binding.identity,
                        other.source_behavior_binding.identity
                    );
                    c.source_behavior_binding = other.source_behavior_binding;
                }
                2 => {
                    assert!(!predecessor.shadow.definition_usage.is_empty());
                    predecessor.shadow.definition_usage = Box::new([]);
                }
                3 => {
                    assert!(!predecessor.shadow.capture_contracts.is_empty());
                    predecessor.shadow.capture_contracts = Box::new([]);
                }
                4 => predecessor.shadow.ordinary_rule.invocation_multiple ^= true,
                5 => predecessor.shadow.ordinary_rule.environment_borrowed ^= true,
                6 => predecessor.shadow.ordinary_rule.may_escape ^= true,
                7 => predecessor.shadow.ordinary_rule.guarantees_duplicable ^= true,
                8 => predecessor.shadow.ordinary_rule.guarantees_discardable ^= true,
                9 => {
                    assert!(!predecessor.subjects.requirements.is_empty());
                    predecessor.subjects.requirements = Box::new([]);
                }
                10 => c.callable_source.eligibility_profile.block_rule_unavailable ^= true,
                11 => {
                    assert!(!c.validation.derived_indexes.entries.is_empty());
                    c.validation.derived_indexes.entries = Box::new([]);
                }
                12 => predecessor.shadow.readiness.aggregate_work += 1,
                13 => c.validation.frozen_reconstruction.work += 1,
                14 => c.validation.frozen_v4_correspondence.comparison_work += 1,
                15 => predecessor.subjects.readiness.requirements += 1,
                16 => {
                    assert!(!predecessor.shadow.relations.references.is_empty());
                    predecessor.shadow.relations.references = Box::new([]);
                }
                17 => {
                    assert!(!predecessor.shadow.relations.constructions.is_empty());
                    predecessor.shadow.relations.constructions = Box::new([]);
                }
                18 => {
                    let requirement = &mut predecessor.subjects.requirements[0];
                    let original = requirement.producer.clone();
                    requirement.producer = StableCallableRequirementProducerIdentity::mint(
                        &mut i2pa_identity_session(),
                        vec![0xff, 0x52],
                    )
                    .unwrap();
                    assert_ne!(original, requirement.producer);
                }
                19 => {
                    let old = predecessor.ordinary.root.clone();
                    predecessor.ordinary.root = crate::compiler::callable_materialization::usage_linearity_handoff_v5::StableOrdinaryOriginReplayIdentityV1::mint(
                        &mut i2pa_identity_session(), vec![0xff, 0x53],
                    ).unwrap();
                    assert_ne!(old, predecessor.ordinary.root);
                }
                20 => {
                    let old = predecessor.traversal.root.clone();
                    predecessor.traversal.root = crate::compiler::callable_materialization::usage_linearity_handoff_v5::StableCandidateOriginReplayIdentityV1::mint(
                        &mut i2pa_identity_session(), vec![0xff, 0x54],
                    ).unwrap();
                    assert_ne!(old, predecessor.traversal.root);
                }
                21 => {
                    let old = predecessor.meets.subject_requirement_root.clone();
                    predecessor.meets.subject_requirement_root =
                        other.callable_source.core.predecessor.subjects.root.clone();
                    assert_ne!(old, predecessor.meets.subject_requirement_root);
                }
                _ => unreachable!(),
            }
            let custody = Custody::take(&c);
            assert_eq!(before, rc2_operational(&c), "excluded field {name}");
            custody.check(&c);
            println!(
                "RC2_EXCLUDED case={case} field={name} operational=equal scope=kernel_dependency_only"
            );
        }
    });
}

#[test]
fn rc2_c9_complete_binding_rejects_coherent_cross_source_substitution_in_both_modes() {
    stack512(|| {
        for entry_mode in [false, true] {
            for swap in 0..3 {
                let mut c = rc2_capture_candidate(1, entry_mode);
                let other = rc2_capture_candidate(2, entry_mode);
                entry::check(&Scope::new(Limits::default()).unwrap(), &c).unwrap();
                entry::check(&Scope::new(Limits::default()).unwrap(), &other).unwrap();
                assert!(behavior_witness_equal(
                    &c.behavior_witness,
                    &other.behavior_witness
                ));
                assert_ne!(c.exact_witness.identity, other.exact_witness.identity);
                let expected = match swap {
                    0 => {
                        c.exact_witness = other.exact_witness;
                        "exact source link"
                    }
                    1 => {
                        c.source_behavior_binding = other.source_behavior_binding;
                        "binding exact"
                    }
                    2 => {
                        c.exact_witness = other.exact_witness;
                        c.source_behavior_binding = other.source_behavior_binding;
                        assert_eq!(
                            c.source_behavior_binding.exact_source,
                            c.exact_witness.identity
                        );
                        "exact source link"
                    }
                    _ => unreachable!(),
                };
                let custody = Custody::take(&c);
                let f = prepare_private_i3a_v3(c, Limits::default()).unwrap_err();
                assert_eq!(f.stage, Stage::Entry);
                assert_eq!(f.error, Error::Malformed(expected));
                assert_eq!(f.accounting.live, 0);
                custody.check(&f.candidate);
                println!("RC2_BINDING entry={entry_mode} swap={swap} refusal={expected} live=0");
            }
        }
    });
}

#[test]
fn rc2_c9_source_envelope_changes_without_reseeding_local_records_in_both_modes() {
    stack512(|| {
        for entry_mode in [false, true] {
            let one = rc2_capture_candidate(1, entry_mode);
            let two = rc2_capture_candidate(2, entry_mode);
            let one = prepare_private_i3a_v3(one, Limits::default()).unwrap();
            let two = prepare_private_i3a_v3(two, Limits::default()).unwrap();
            assert_eq!(
                rc2_operational(&one.candidate),
                rc2_operational(&two.candidate)
            );
            assert_ne!(
                one.source_binding.bytes.as_ref(),
                two.source_binding.bytes.as_ref()
            );
            assert_ne!(one.envelope.bytes.as_ref(), two.envelope.bytes.as_ref());
            for p in [&one, &two] {
                let binding = p
                    .candidate
                    .source_behavior_binding
                    .identity
                    .canonical_bytes();
                assert_eq!(p.source_binding.bytes.as_ref(), specified(&p.candidate));
                assert!(
                    p.source_binding
                        .bytes
                        .windows(binding.len())
                        .any(|w| w == binding)
                );
                let x = p.candidate.exact_witness.identity.canonical_bytes();
                assert!(binding.windows(x.len()).any(|w| w == x));
            }
        }
    });
}
