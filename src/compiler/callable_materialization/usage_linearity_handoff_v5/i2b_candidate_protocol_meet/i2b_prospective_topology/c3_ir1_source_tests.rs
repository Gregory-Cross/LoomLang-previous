//! One fixed native storage attempt. A sampled lower bound is not a peak proof.
use super::*;
use cranelift_entity::EntityRef;

#[test]
fn c3_ir1_long_let_raw_retained_attempt() {
    std::thread::Builder::new()
        .name("c3-ir1".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(|| {
            let hmeta_profile = paired_dimension_acquisition::complete::SelectedProfile::entry();
            let mut body = "q{63}".to_owned();
            for i in (0..63).rev() {
                body = format!("add{{q{{{i}}}, {body}}}");
            }
            let text = "fn{main, {}, let{q, plus{10}, ".to_owned()
                + &body + "}}\nfn{plus, {x, y}, add{x, y}}\n";
            assert_eq!(text.len(), 812);
            println!("C3_IR1_SOURCE {}", serde_json::json!({"text": text, "k": 64}));
            let directory = std::env::temp_dir().join(format!("loom_c3_ir1_{}", std::process::id()));
            std::fs::create_dir(&directory).expect("IR1 owns a fresh directory");
            let _owned = OwnedText(directory.clone());
            let path = directory.join("program.loom");
            std::fs::write(&path, text.as_bytes()).unwrap();
            let parsed = Linker::new()
                .link_unclassified_with_source_identity(path.to_str().unwrap(), context())
                .expect("IR1 Source.link");
            assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
            let typed = semantic_signature::derive(
                EvidenceErasedMonoCatProgram::validate(parsed).expect("IR1 evidence erasure")
            ).expect("IR1 semantic derivation");
            assert_source_context(typed.module()).unwrap();
            let mut module = typed.module().clone();
            assert_eq!(module.generated_let_bindings.len(), 1);
            let binding = &module.generated_let_bindings[0];
            assert_eq!(binding.uses.len(), 64);
            for used in binding.uses.iter() {
                assert_eq!(module.source_applications.iter().filter(|row| row.reference == *used).count(), 1);
            }
            println!("C3_IR1_CENSUS {}", serde_json::json!({
                "source_owner": binding.source_owner.index(), "source": binding.source.index(),
                "binder": binding.binder.index(), "construction": binding.construction.index(),
                "uses": binding.uses.len(), "all_source_applications": module.source_applications.len(),
            }));
            assert!(module.callable_topology.is_none());
            module.callable_topology = Some(build_topology(&module).expect("IR1 V4 topology"));
            let sources = SourceOwnerAuthoritySetV1::production(&module).expect("IR1 source owners");
            let shadow = derive_shadow_with_order_selected_observed(
                &module, &sources, I1Limits::default(), TraversalOrder::Forward,
                EntryDerivationModeV1::EntryV1, &AuthorityObservationV1::disabled(),
            ).expect("IR1 I1 shadow");
            let legacy = i2b_candidate_origin::ir1_legacy_weights_for_test(&module).unwrap();
            println!("C3_IR1_LEGACY {}", serde_json::json!(legacy));
            let rows = i2b_candidate_origin::ir1_raw_retained_measurements_for_test(&module, &shadow)
                .expect("IR1 raw replay; a refusal is not a successful resource negative");
            assert_eq!(rows.len(), 4);
            for row in rows {
                if row["mode"] == "ordinary" {
                    assert!(row["invocations"].as_u64().unwrap() >= 64);
                    assert!(row["measurement"]["samples"].as_u64().unwrap() > 0);
                    assert!(row["measurement"]["closed_elements"].as_u64().unwrap() > 0);
                } else {
                    assert_eq!(row["invocations"], 0);
                }
                println!("C3_IR1_MEASUREMENT {row}");
            }
            paired_dimension_acquisition::complete::export_oracle_before_prepare_selected(
                typed.module(), &PrivateI2paSourceModeV1::Production, EntryDerivationModeV1::EntryV1,
                &hmeta_profile,
            );
        }).unwrap().join().unwrap();
}
