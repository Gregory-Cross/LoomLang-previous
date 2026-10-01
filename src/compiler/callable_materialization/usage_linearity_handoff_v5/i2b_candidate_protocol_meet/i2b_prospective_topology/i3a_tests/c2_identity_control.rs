//! C2-16: actual native V5 bytes across one coherent census-only raw change.
//! The baseline is the existing genuine forward_call text. The second subject
//! is explicitly a raw/test clone, not a second text or a new source producer.
//! Both subjects must cross the ordinary Production-source EntryV1 P boundary.

use super::*;
use crate::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use crate::pcg::callable_topology::CallableConstructionKind;
use crate::pcg::source_identity::independently_validate_module_source_authority;
use std::collections::{BTreeMap, BTreeSet};

type Bytes = Vec<u8>;

#[derive(Debug, PartialEq, Eq)]
struct OccurrenceBytes {
    path: Vec<u16>,
    kind: CallableLanguageCallSiteKindV5,
    callback: Option<Vec<u16>>,
}

#[derive(Debug, PartialEq, Eq)]
struct ConstructionBytes {
    helper: Bytes,
    path: Vec<u16>,
    kind: CallableConstructionKind,
    declaration: Bytes,
    semantic: Bytes,
}

#[derive(Debug, PartialEq, Eq)]
struct V5Bytes {
    owners: BTreeSet<Bytes>,
    occurrences: BTreeMap<(Bytes, Bytes), OccurrenceBytes>,
    constructions: BTreeMap<(Bytes, Bytes), ConstructionBytes>,
    declared_protocols: BTreeMap<Bytes, Vec<Bytes>>,
    semantic_protocols: BTreeMap<Bytes, usize>,
    initializer_protocols: BTreeMap<Bytes, Vec<Bytes>>,
    initializer_derivation: Option<Bytes>,
    shadow_root: Bytes,
}

fn actual_v5_bytes(candidate: &PrivateCallableMaterializedV5CandidateV1) -> V5Bytes {
    let core = &candidate.callable_source.core;
    let shadow = &core.predecessor.shadow;
    let mut owners = BTreeSet::new();
    for identity in shadow.owners.values() {
        assert!(
            owners.insert(identity.canonical_bytes().to_vec()),
            "each full owner identity must join uniquely"
        );
    }

    let mut occurrences = BTreeMap::new();
    for occurrence in &core.occurrences {
        assert_eq!(
            occurrence.source_owner.canonical_bytes(),
            shadow.owners[&occurrence.source_definition].canonical_bytes()
        );
        let key = (
            occurrence.source_owner.canonical_bytes().to_vec(),
            occurrence.identity.canonical_bytes().to_vec(),
        );
        let value = OccurrenceBytes {
            path: occurrence.structural_path.to_vec(),
            kind: occurrence.kind,
            callback: occurrence
                .callback_component_path
                .as_ref()
                .map(|path| path.to_vec()),
        };
        assert!(
            occurrences.insert(key, value).is_none(),
            "each full owner/occurrence identity must join uniquely"
        );
    }

    let mut constructions = BTreeMap::new();
    for relation in &shadow.relations.constructions {
        let key = (
            shadow.owners[&relation.owner].canonical_bytes().to_vec(),
            relation.construction.canonical_bytes().to_vec(),
        );
        let value = ConstructionBytes {
            helper: shadow.owners[&relation.helper].canonical_bytes().to_vec(),
            path: relation.path.to_vec(),
            kind: relation.kind,
            declaration: relation.protocol_ref.declaration.canonical_bytes().to_vec(),
            semantic: relation.protocol_ref.semantic.canonical_bytes().to_vec(),
        };
        assert!(
            constructions.insert(key, value).is_none(),
            "each full owner/construction identity must join uniquely"
        );
    }

    let mut declared_protocols: BTreeMap<Bytes, Vec<Bytes>> = BTreeMap::new();
    for reference in &shadow.relations.references {
        assert_eq!(
            reference.semantic.canonical_bytes(),
            shadow.semantic.protocols[&reference.local].canonical_bytes()
        );
        declared_protocols
            .entry(reference.declaration.canonical_bytes().to_vec())
            .or_default()
            .push(reference.semantic.canonical_bytes().to_vec());
    }
    // Retain duplicate multiplicity, rather than dropping equal semantic rows.
    for values in declared_protocols.values_mut() {
        values.sort();
    }
    let mut semantic_protocols = BTreeMap::new();
    for protocol in shadow.semantic.protocols.values() {
        *semantic_protocols
            .entry(protocol.canonical_bytes().to_vec())
            .or_insert(0) += 1;
    }

    let mut initializer_protocols = BTreeMap::new();
    if let Some(authority) = &shadow.initializer_entries {
        for entry in &authority.entries {
            let value = vec![
                entry.code_entry.canonical_bytes().to_vec(),
                entry.declaration.canonical_bytes().to_vec(),
                entry.application_convention.canonical_bytes().to_vec(),
                entry.parameter_profile.canonical_bytes().to_vec(),
                entry.result_mode.canonical_bytes().to_vec(),
                shadow.semantic.objects[&entry.input]
                    .canonical_bytes()
                    .to_vec(),
                shadow.semantic.objects[&entry.output]
                    .canonical_bytes()
                    .to_vec(),
                entry.source_arity.to_le_bytes().to_vec(),
            ];
            assert!(
                initializer_protocols
                    .insert(entry.owner.canonical_bytes().to_vec(), value)
                    .is_none(),
                "initializer entries join by full owner identity"
            );
        }
    }
    V5Bytes {
        owners,
        occurrences,
        constructions,
        declared_protocols,
        semantic_protocols,
        initializer_protocols,
        initializer_derivation: shadow
            .initializer_entries
            .as_ref()
            .map(|authority| authority.derivation.canonical_bytes().to_vec()),
        shadow_root: shadow.root.canonical_bytes().to_vec(),
    }
}

fn real_entry(source: SemanticallyTypedMonoCatProgram) -> PrivateCallableMaterializedV5CandidateV1 {
    let session = PrivateI2paConstructionSessionV1::entry(source);
    assert!(matches!(
        &session.source_mode,
        PrivateI2paSourceModeV1::Production
    ));
    assert_eq!(
        session.derivation_profile.mode(),
        EntryDerivationModeV1::EntryV1
    );
    // The existing helper panics with the actual stage/error on any rejection.
    // An unrelated early refusal cannot satisfy this positive boundary control.
    commit(session)
}

#[test]
fn c2_native_v5_census_only_owner_occurrence_construction_protocol_bytes() {
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _serial = SERIAL.lock().unwrap_or_else(|poison| poison.into_inner());
    let run = std::thread::Builder::new()
        .name("c2-native-v5-identity".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let untyped = super::super::super::source_eligibility::raw_forward_call_for_c2();
            let original = crate::compiler::semantic_signature::derive(
                EvidenceErasedMonoCatProgram::validate(untyped.clone())
                    .expect("original source evidence validation"),
            )
            .expect("original source semantic derivation");
            let baseline = real_entry(original.clone());
            assert!(semantic_authority_parts_preserved_for_test(
                original.module(),
                original.structures(),
                baseline.source.module(),
                baseline.source.structures(),
            ));

            let mut raw = untyped.module().clone();
            // This is fixture selection only. Every V5 comparison below joins
            // by full canonical owner/occurrence/construction identities.
            let roots: Vec<_> = raw
                .source_root_binders
                .keys()
                .copied()
                .filter(|definition| raw.definitions[*definition].name == "main")
                .collect();
            assert_eq!(roots.len(), 1, "fixed forward_call source root");
            let definition = roots[0];
            let origin = raw.source_definition_origins[definition].as_mut().unwrap();
            assert_eq!(origin.bound().generated_form_census().let_count(), 0);
            assert!(
                origin
                    .bound()
                    .generated_form_census()
                    .lambda_parameters()
                    .is_empty()
            );
            origin.test_remint_generated_forms(0, &[0]).unwrap();
            assert_eq!(
                origin.bound().generated_form_census().lambda_parameters(),
                &[0]
            );
            let reminted_origins = raw.source_definition_origins.clone();
            assert!(
                raw.nested_closure_layers.is_empty(),
                "the added zero-arity census element requires no helper or layer"
            );

            // Require complete graph, structure and semantic custody apart from
            // the separately checked origin change. No producer is replaced.
            let mut restored = raw.clone();
            restored.source_definition_origins = untyped.module().source_definition_origins.clone();
            assert!(semantic_authority_parts_preserved_for_test(
                untyped.module(),
                untyped.structures(),
                &restored,
                untyped.structures(),
            ));
            independently_validate_module_source_authority(&raw).unwrap();
            let erased = EvidenceErasedMonoCatProgram::validate(
                MonomorphizedMonoCatProgram::from_parts(raw, untyped.structures().clone()),
            )
            .expect("raw/test clone must satisfy real evidence erasure");
            // Derive each raw variant once through the production boundary.
            // validate_existing is for hand-authored semantic fixtures, whose
            // exact structure-ID requirements differ from derived programs.
            let raw_typed = crate::compiler::semantic_signature::derive(erased)
                .expect("raw/test clone must satisfy real semantic derivation");
            assert!(
                crate::compiler::source_entry_transport::reconstruct(
                    raw_typed.module(),
                    &mut |_, _| Ok(()),
                )
                .is_ok(),
                "coherent zero-arity census element must satisfy actual SET"
            );

            let changed = real_entry(raw_typed);
            assert!(secondary_map_preserved_for_test(
                &reminted_origins,
                &changed.source.module().source_definition_origins,
            ));
            let mut changed_restored = changed.source.module().clone();
            changed_restored.source_definition_origins =
                original.module().source_definition_origins.clone();
            assert!(semantic_authority_parts_preserved_for_test(
                original.module(),
                original.structures(),
                &changed_restored,
                changed.source.structures(),
            ));

            let first = actual_v5_bytes(&baseline);
            let second = actual_v5_bytes(&changed);
            assert!(!first.owners.is_empty());
            assert!(!first.occurrences.is_empty());
            assert!(!first.constructions.is_empty());
            assert!(!first.declared_protocols.is_empty());
            assert!(!first.semantic_protocols.is_empty());
            assert!(!first.initializer_protocols.is_empty());
            assert_eq!(
                first, second,
                "complete native V5 identities must exclude the sibling census"
            );
            assert_eq!(
                baseline.callable_source.core.identity.canonical_bytes(),
                changed.callable_source.core.identity.canonical_bytes()
            );
            assert_eq!(
                baseline.callable_source.identity.canonical_bytes(),
                changed.callable_source.identity.canonical_bytes()
            );
            assert_eq!(
                baseline.behavior_witness.identity.canonical_bytes(),
                changed.behavior_witness.identity.canonical_bytes()
            );
            assert_eq!(
                baseline.exact_witness.source_transport,
                changed.exact_witness.source_transport
            );
            assert_ne!(
                baseline.exact_witness.generated_forms,
                changed.exact_witness.generated_forms
            );
            assert!(baseline.exact_witness.generated_forms.is_some());
            assert!(changed.exact_witness.generated_forms.is_some());
            assert_ne!(
                baseline.exact_witness.identity.canonical_bytes(),
                changed.exact_witness.identity.canonical_bytes()
            );
            assert_ne!(
                baseline.source_behavior_binding.identity.canonical_bytes(),
                changed.source_behavior_binding.identity.canonical_bytes()
            );

            // Use the existing independent typed I3A entry encoder as well.
            // This borrowed check preserves both actual candidates and their
            // source custodians; it is not final EA or SCC/local processing.
            for candidate in [&baseline, &changed] {
                let custody = Custody::take(candidate);
                let scope = Scope::new(Limits::default()).unwrap();
                entry::check(&scope.independent(), candidate).unwrap();
                custody.check(candidate);
            }
            println!(
                "C2_IDENTITY_JSON {}",
                serde_json::json!({
                    "case":"C2-16", "fixture":"forward_call",
                    "baseline_acquisition":"genuine existing textual source",
                    "changed_acquisition":"raw/test clone; coherent census-only remint",
                    "entry_family":"EntryV1", "source_authority_mode":"Production",
                    "prepared":2, "comparison":"complete canonical identity keys and bytes",
                    "owners":first.owners.len(), "occurrences":first.occurrences.len(),
                    "constructions":first.constructions.len(),
                    "declared_protocols":first.declared_protocols.len(),
                    "semantic_protocols":first.semantic_protocols.len(),
                    "initializer_protocols":first.initializer_protocols.len(),
                    "native_v5_bytes":"unchanged", "generated_form_component":"changed",
                    "exact_source_X":"changed", "behavior":"unchanged",
                    "independent_I3A_entry":"checked", "source_custody":"preserved",
                    "final_EA":"NOTRUN", "I3A_SCC_local_processing":"NOTRUN",
                })
            );
        })
        .unwrap()
        .join();
    if let Err(payload) = run {
        std::panic::resume_unwind(payload);
    }
}
