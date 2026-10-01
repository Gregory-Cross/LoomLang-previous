//! Exact retained transport-root encoding and custody controls at private I3-A entry.
use super::*;

fn append_frame(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&u64::try_from(bytes.len()).unwrap().to_le_bytes());
    out.extend_from_slice(bytes);
}

// Independent byte specification, without calling P's exact payload writer or
// I3-A's expected-encoding closure. The positive candidate comes from real P.
fn specified_exact_bytes(c: &PrivateCallableMaterializedV5CandidateV1) -> Vec<u8> {
    let mode = c.callable_source.core.identity.mode();
    let schema: u32 = match mode {
        EntryDerivationModeV1::Baseline => 1,
        EntryDerivationModeV1::EntryV1 => 2,
    };
    let mut bytes = ExactSourceWitnessRootV1::domain(mode).to_vec();
    bytes.extend_from_slice(&schema.to_le_bytes());
    bytes.extend_from_slice(&5u32.to_le_bytes());
    let transport = c.exact_witness.source_transport.as_deref();
    let forms = c.exact_witness.generated_forms.as_deref();
    bytes.push(match (transport, forms) {
        (None, None) => 1,
        (Some(_), None) => 2,
        (None, Some(_)) => 3,
        (Some(_), Some(_)) => 4,
    });
    append_frame(&mut bytes, c.callable_source.identity.canonical_bytes());
    if let Some(transport) = transport {
        append_frame(&mut bytes, transport);
    }
    if let Some(forms) = forms {
        append_frame(&mut bytes, forms);
    }
    bytes
}

fn exact_payload(c: &PrivateCallableMaterializedV5CandidateV1) -> Vec<u8> {
    let mode = c.callable_source.core.identity.mode();
    c.exact_witness.identity.canonical_bytes()[ExactSourceWitnessRootV1::domain(mode).len()..]
        .to_vec()
}

// Deliberately malformed internal test root with a valid envelope seal: this
// makes the retained encoding comparison, not a stale-digest check, reject it.
// No repaired candidate is published or passed back into production.
fn replace_test_exact_payload(c: &mut PrivateCallableMaterializedV5CandidateV1, payload: Vec<u8>) {
    let mode = c.callable_source.core.identity.mode();
    c.exact_witness.identity =
        ExactSourceWitnessRootV1::mint_selected(&mut i2pa_identity_session(), payload, mode)
            .unwrap();
    c.exact_witness.identity.validate_for(mode).unwrap();
}

fn assert_exact_encoding_refusal(c: &PrivateCallableMaterializedV5CandidateV1, label: &str) {
    let before = Custody::take(c);
    let transport = c.exact_witness.source_transport.clone();
    let forms = c.exact_witness.generated_forms.clone();
    let scope = Scope::new(Limits::default()).unwrap();
    assert_eq!(
        entry::check(&scope.independent(), c),
        Err(Error::Malformed("retained root encoding")),
        "{label} must reach the exact retained encoding check",
    );
    before.check(c);
    assert_eq!(c.exact_witness.source_transport, transport);
    assert_eq!(c.exact_witness.generated_forms, forms);
    assert_eq!(scope.snapshot().live, METER_PAYLOAD);
}

#[test]
fn i3a_ei80_exact_transport_absent_and_present_reach_owning_gate() {
    stack512(|| {
        for (label, c, present, forms_present) in [
            (
                "baseline_absent",
                fixture(MonoCatModule::new(MonoCatGraph::new()), vec![]),
                false,
                false,
            ),
            (
                "entry_absent",
                textual("textual_source_scalar"),
                false,
                true,
            ),
            ("entry_present", textual("forward_call"), true, true),
        ] {
            assert_eq!(
                c.exact_witness.source_transport.is_some(),
                present,
                "{label}"
            );
            assert_eq!(
                c.exact_witness.generated_forms.is_some(),
                forms_present,
                "{label}"
            );
            if let Some(forms) = c.exact_witness.generated_forms.as_deref() {
                assert!(!forms.is_empty(), "{label}: genuine source forms component");
            }
            if let Some(transport) = c.exact_witness.source_transport.as_deref() {
                assert!(
                    !transport.is_empty(),
                    "positive field must contain the genuine projection"
                );
            }
            assert_eq!(
                c.exact_witness.identity.canonical_bytes(),
                specified_exact_bytes(&c)
            );
            let before = Custody::take(&c);
            let transport = c.exact_witness.source_transport.clone();
            let forms = c.exact_witness.generated_forms.clone();
            let prepared = prepare_private_i3a_v3(c, Limits::default()).unwrap_or_else(|failure| {
                panic!("{label}: {:?} {:?}", failure.stage, failure.error)
            });
            before.check(&prepared.candidate);
            assert_eq!(prepared.candidate.exact_witness.source_transport, transport);
            assert_eq!(prepared.candidate.exact_witness.generated_forms, forms);
        }
    });
}

#[test]
fn i3a_ei80_exact_transport_rejects_missing_misframed_and_trailing_bytes() {
    stack512(|| {
        for mutation in 0..10 {
            let mut c = textual("forward_call");
            let transport = c
                .exact_witness
                .source_transport
                .as_deref()
                .expect("genuine forward call must carry source transport")
                .to_vec();
            assert!(!transport.is_empty());
            let mut payload = exact_payload(&c);
            let start = 4 + 4 + 1 + 8 + c.callable_source.identity.canonical_bytes().len();
            assert_eq!(payload[8], 4);
            assert_eq!(
                &payload[start..start + 8],
                &(transport.len() as u64).to_le_bytes()
            );
            let transport_end = start + 8 + transport.len();
            assert_eq!(&payload[start + 8..transport_end], transport.as_slice());
            // All transport-specific edits below preserve the separately
            // committed forms tail; popping the whole payload would edit forms.
            let forms_tail = payload[transport_end..].to_vec();
            assert!(!forms_tail.is_empty());
            let label = match mutation {
                0 => {
                    drop(payload.drain(start..transport_end));
                    "missing_transport_frame"
                }
                1 => {
                    drop(payload.drain(start + 7..transport_end));
                    "truncated_transport_length"
                }
                2 => {
                    payload.remove(transport_end - 1);
                    "truncated_transport_content"
                }
                3 => {
                    payload[start..start + 8]
                        .copy_from_slice(&((transport.len() - 1) as u64).to_le_bytes());
                    "short_advertised_transport_length"
                }
                4 => {
                    payload[start..start + 8]
                        .copy_from_slice(&((transport.len() + 1) as u64).to_le_bytes());
                    "long_advertised_transport_length"
                }
                5 => {
                    payload.push(0);
                    "trailing_byte"
                }
                6 => {
                    let duplicate = payload[start..transport_end].to_vec();
                    drop(payload.splice(transport_end..transport_end, duplicate));
                    "duplicate_transport_frame"
                }
                7 => {
                    payload[8] = 3; // forms present, transport advertised absent
                    "absent_tag_with_present_frame"
                }
                8 => {
                    payload[8] = 5;
                    "unknown_transport_tag"
                }
                9 => {
                    payload[transport_end - 1] ^= 1;
                    "same_length_altered_transport_content"
                }
                _ => unreachable!(),
            };
            if mutation != 5 {
                assert!(
                    payload.ends_with(&forms_tail),
                    "{label}: forms tail custody"
                );
            }
            replace_test_exact_payload(&mut c, payload);
            assert_exact_encoding_refusal(&c, label);
        }
    });
}

#[test]
fn i3a_ei80_exact_transport_rejects_retained_field_omission_and_substitution() {
    stack512(|| {
        for remove in [false, true] {
            let mut c = textual("forward_call");
            if remove {
                assert!(c.exact_witness.source_transport.take().is_some());
            } else {
                let transport = c.exact_witness.source_transport.as_mut().unwrap();
                assert!(!transport.is_empty());
                transport[0] ^= 1;
            }
            // Keep the original, valid X seal: its committed field must still
            // equal the complete separately retained field.
            c.exact_witness
                .identity
                .validate_for(c.callable_source.core.identity.mode())
                .unwrap();
            assert_exact_encoding_refusal(
                &c,
                if remove {
                    "retained_field_omitted"
                } else {
                    "retained_field_changed"
                },
            );
        }
        let mut absent = textual("textual_source_scalar");
        assert!(absent.exact_witness.source_transport.is_none());
        let mut payload = exact_payload(&absent);
        append_frame(&mut payload, b"unrequested transport");
        replace_test_exact_payload(&mut absent, payload);
        assert_exact_encoding_refusal(&absent, "trailing_frame_after_absent_tag");
    });
}

#[test]
fn c2_i3a_exact_generated_forms_retained_omission_and_substitution() {
    stack512(|| {
        for case in ["textual_source_scalar", "forward_call"] {
            for remove in [false, true] {
                let mut c = textual(case);
                let transport = c.exact_witness.source_transport.clone();
                if remove {
                    assert!(c.exact_witness.generated_forms.take().is_some());
                } else {
                    let forms = c.exact_witness.generated_forms.as_mut().unwrap();
                    assert!(!forms.is_empty());
                    forms[0] ^= 1;
                }
                // The genuine original X seal remains valid: the separately
                // retained forms field must reproduce its committed bytes.
                c.exact_witness
                    .identity
                    .validate_for(c.callable_source.core.identity.mode())
                    .unwrap();
                assert_exact_encoding_refusal(
                    &c,
                    if remove {
                        "retained_generated_forms_omitted"
                    } else {
                        "retained_generated_forms_changed"
                    },
                );
                assert_eq!(c.exact_witness.source_transport, transport);
            }
        }
    });
}

#[test]
fn c2_i3a_exact_zero_census_component_reaches_owning_gate() {
    stack512(|| {
        let c = textual("textual_source_scalar");
        assert!(c.exact_witness.source_transport.is_none());
        let forms = c
            .exact_witness
            .generated_forms
            .as_deref()
            .expect("the exact scalar source must retain its all-zero census");
        // Independent byte specification of this single-root, no-Let,
        // no-nested-Lambda subject. It does not call either projection writer.
        fn number(bytes: &[u8], at: &mut usize) -> usize {
            let word: [u8; 8] = bytes[*at..*at + 8].try_into().unwrap();
            *at += 8;
            usize::try_from(u64::from_le_bytes(word)).unwrap()
        }
        let header = b"LOOM\0GENERATED_FORM_SOURCE_PROJECTION\0V1";
        assert!(forms.starts_with(header));
        let mut at = header.len();
        assert_eq!(number(forms, &mut at), 1);
        let executable_len = number(forms, &mut at);
        at += executable_len;
        let census_len = number(forms, &mut at);
        let census = &forms[at..at + census_len];
        at += census_len;
        assert_eq!(at, forms.len());
        let census_header = b"LOOM\0SOURCE_GENERATED_FORM_CENSUS\0V1";
        assert!(census.starts_with(census_header));
        let mut position = census_header.len();
        assert_eq!(census[position], 1);
        position += 1;
        let bound_len = number(census, &mut position);
        position += bound_len;
        assert_eq!(&census[position..position + 4], &0u32.to_le_bytes());
        position += 4;
        assert_eq!(&census[position..position + 4], &0u32.to_le_bytes());
        position += 4;
        assert_eq!(position, census.len());
        let payload = exact_payload(&c);
        assert_eq!(payload[8], 3); // forms present, transport absent
        assert_eq!(
            c.exact_witness.identity.canonical_bytes(),
            specified_exact_bytes(&c)
        );
        let custody = Custody::take(&c);
        let saved_forms = c.exact_witness.generated_forms.clone();
        let prepared = prepare_private_i3a_v3(c, Limits::default()).unwrap_or_else(|failure| {
            panic!(
                "zero-census scalar: {:?} {:?}",
                failure.stage, failure.error
            )
        });
        custody.check(&prepared.candidate);
        assert_eq!(
            prepared.candidate.exact_witness.generated_forms,
            saved_forms
        );
        assert!(prepared.candidate.exact_witness.source_transport.is_none());
    });
}
