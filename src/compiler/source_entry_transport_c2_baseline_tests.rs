//! Owning C2 source-census and generated-closure controls.
//! Earlier pre-C2 baseline results remain external historical evidence. Each
//! mutation starts after an independently linked, unchanged Typed acquisition
//! and successful raw reconstruction, then retries the preserved owner.
//! Raw copies are never republished. Native A and full preparation are NOT RUN.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::source_entry::{NestedClosureLayerV1, SourceEntryRealizationV1};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, SourceIdentityError,
    independently_validate_module_source_authority,
};
use std::sync::atomic::{AtomicU64, Ordering};

const S_LET: &str = concat!(
    "fn{main, {}, recur{10, 2}}\n",
    "fn{recur, {a, n}, ",
    "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}}\n",
);
const S_UNSEL: &str = concat!(
    "fn{main, {}, f{1}}\n",
    "fn{f, {x}, let{y, add{x, 1}, add{y, y}}}\n",
);
const S_INACT: &str = concat!(
    "fn{main, {}, recur{10, 2}}\n",
    "fn{recur, {a, n}, ",
    "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}}\n",
    "fn{unused, {x}, let{y, add{x, 1}, y}}\n",
);
const S_LAM: &str = concat!(
    "fn{main, {}, f{1}}\n",
    "fn{f, {x}, fn{_, {y}, add{x, y}}{2}}\n",
);
const S_MAIN: &str = "fn{main, {}, let{y, 1, y}}\n";
// Existing CC1 F+ text; source admission is required by acquire, never inferred
// from its separate production EA or private preparation observations.
const S_FACTORY: &str = "fn{factory, {}, fn{inner, {x}, add{x, 1}}}\nfn{main, {}, factory{5}}\n";
const S_TWO_LAYERS: &str = "fn{factory, {}, fn{inner, {x, y}, add{x, y}}}\nfn{main, {}, 0}\n";
const S_TWO_OWNERS: &str = "fn{factory, {}, fn{inner, {x}, add{x, 1}}}\nfn{other, {}, fn{second, {x}, add{x, 2}}}\nfn{main, {}, factory{5}}\n";
const S_ITERATE: &str = "fn{factory, {}, fn{loop, {n, acc}, if{eq{n, 0}, acc, loop{sub{n, 1}, add{acc, n}}}}}\nfn{main, {}, 0}\n";
const S_ZERO_LAMBDA: &str = "fn{main, {}, fn{_, {}, fn{_, {}, 1}}}\n";
const S_EMPTY: &str = "fn{main, {}, 1}\n";

#[path = "source_entry_transport_c2_o1_tests.rs"]
mod o1_tests;

fn on_stack(run: impl FnOnce() + Send + 'static) {
    // Serial within this module even if the parent accidentally omits
    // --test-threads=1. This does not serialize unrelated test modules.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _serial = SERIAL.lock().unwrap_or_else(|poison| poison.into_inner());
    let result = std::thread::Builder::new()
        .name("c2-baseline".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("C2 baseline test thread")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn acquisition_failure(label: &str, stage: &str, error: &str) -> ! {
    emit(serde_json::json!({"case":label,"acquisition_failure":stage,
        "first_boundary":stage,"error":error,"mutation":"NOTRUN"}));
    panic!("{label}: acquisition failure at {stage}: {error}");
}

fn emit(value: serde_json::Value) {
    println!("C2_BASELINE_JSON {value}");
}

fn source_hash(subject: &str) -> &'static str {
    match subject {
        "S-LET" => "8aa03b2f8533c084c6098d31ca1536153d58649ae491d394c1517a22aa05f5c0",
        "S-UNSEL" => "e025f259ffa3c64021c2e0e82039d2f460c771861ae08c016198e253179f58b4",
        "S-INACT" => "704ea5767818b001809204d81f7ff5e2f1ff13c8cbc812d910f42821604ed771",
        "S-LAM" => "18c636e91fd8dfc0761a976eadc538e15bdb00f2a4a0ecd6fd00f880dc0884da",
        "S-MAIN" => "87f45885df834e685ad7e77837982e7fd8d2e3d720be6a028336955e7bc955f0",
        "S-TWO-LAYERS" => "df447711071066798938ec20ed794802b962e8345e88d512f57809024f09ba29",
        "S-FACTORY" => "80c18aa479cf31ff99a7ae75257a869afb969cf9d6d047ad8ea5d9bf640fdc2c",
        "S-EMPTY" => "1d6019108596bd2b31977954de8beefc3f13bdb5d7f0e1b55c9fed23e29e51f6",
        "S-TWO-OWNERS" => "0bbd700bba35a4b77044ad455a84b05065440289feeae6da0657901dc8561fb2",
        "S-ITERATE" => "975e2054a7b7ac95d729acf7d7507b142656b1808a4558e0efcabdc6ac3f7a71",
        "S-ZERO-LAMBDA" => "0d4ff9586c3702fe79ece33f16be5250f0a538a8c9b4cd0b8cf75c9c118d65f5",
        "MA-CF5" => "cb011b660a53bbe676553af4aea12583a88a8161875ad5dbb9e4bab10768ff3e",
        _ => panic!("unknown exact fixture {subject}"),
    }
}

fn acquire(
    text: &str,
    subject: &str,
    label: &str,
    with_context: bool,
) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_c2_baseline_{}_{}",
        std::process::id(),
        serial,
    ));
    std::fs::create_dir(&directory).expect("fixture owns a fresh directory");
    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).expect("fixture source write");
    emit(
        serde_json::json!({"case":label,"subject":subject,"source_text":text,
        "acquisition":serial,"acquisitions":1,"stage":"TextWritten",
        "context":with_context,"source_sha256":source_hash(subject)}),
    );
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let linked = if with_context {
        Linker::new()
            .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
    } else {
        Linker::new().link_unclassified(path.to_str().unwrap())
    }
    .unwrap_or_else(|error| {
        acquisition_failure(label, "LinkerUnclassified", &format!("{error:#}"))
    });
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    emit(serde_json::json!({"case":label,"stage":"Monomorphized",
        "table_shape":table_shape(linked.module())}));
    let erased = EvidenceErasedMonoCatProgram::validate(linked).unwrap_or_else(|error| {
        acquisition_failure(label, "EvidenceErasure", &format!("{error:?}"))
    });
    emit(serde_json::json!({"case":label,"stage":"EvidenceErased",
        "table_shape":table_shape(erased.module())}));
    let typed = semantic_signature::derive(erased).unwrap_or_else(|error| {
        acquisition_failure(label, "SemanticDerivation", &format!("{error:#}"))
    });
    if with_context {
        assert_eq!(
            typed.module().source_identity_context.as_ref(),
            Some(&context)
        );
        independently_validate_module_source_authority(typed.module()).unwrap_or_else(|error| {
            acquisition_failure(label, "IndependentSourceAuthority", &format!("{error:?}"))
        });
    } else {
        assert!(typed.module().source_identity_context.is_none());
        assert!(!typed.module().has_source_declaration_authority());
    }
    assert!(typed.module().callable_topology.is_none());
    emit(
        serde_json::json!({"case":label,"stage":"Typed","native_A":"NOTRUN",
        "full_preparation":"NOTRUN"}),
    );
    let baseline = observed(typed.module(), label, "baseline");
    if let Err(error) = baseline {
        acquisition_failure(label, "UnmutatedTypedTransport", &format!("{error:?}"));
    }
    typed
}

fn named(module: &MonoCatModule, name: &str) -> DefId {
    let found: Vec<_> = module
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == name).then_some(id))
        .collect();
    assert_eq!(found.len(), 1, "fixture declaration {name}");
    found[0]
}

fn table_shape(m: &MonoCatModule) -> [usize; 14] {
    [
        m.source_root_binders.len(),
        m.source_entries.len(),
        m.source_entry_references.len(),
        m.source_applications.len(),
        m.generated_let_bindings.len(),
        m.source_tail_transfers.len(),
        m.source_entries
            .values()
            .map(|e| e.parameter_binders.len())
            .sum(),
        m.source_entries.values().map(|e| e.stages.len()).sum(),
        m.source_entries
            .values()
            .flat_map(|e| e.stages.iter())
            .map(|s| s.applied_parameters.len())
            .sum(),
        m.source_applications.iter().map(|a| a.actuals.len()).sum(),
        m.source_applications
            .iter()
            .map(|a| a.stage_calls.len())
            .sum(),
        m.generated_let_bindings.iter().map(|b| b.uses.len()).sum(),
        m.source_tail_transfers
            .iter()
            .map(|t| t.actuals.len())
            .sum(),
        m.nested_closure_layers.len(),
    ]
}

fn source_censuses(module: &MonoCatModule) -> serde_json::Value {
    serde_json::Value::Array(module.source_definition_origins.iter()
        .filter_map(|(definition, origin)| origin.as_ref().map(|origin| {
            let census = origin.bound().generated_form_census();
            serde_json::json!({
                "definition":format!("{definition:?}"),
                "source_owner":module.source_root_binders.get(&definition).map(|id| format!("{id:?}")),
                "let_count":census.let_count(),
                "lambda_parameters":census.lambda_parameters(),
                "canonical_bytes":census.canonical_bytes(),
            })
        })).collect())
}

fn census_for(module: &MonoCatModule, name: &str) -> (usize, Vec<u16>) {
    let origin = module.source_definition_origins[named(module, name)]
        .as_ref()
        .unwrap();
    let census = origin.bound().generated_form_census();
    (census.let_count(), census.lambda_parameters().to_vec())
}

fn remint(module: &mut MonoCatModule, name: &str, lets: usize, lambdas: &[u16]) {
    let definition = named(module, name);
    module.source_definition_origins[definition]
        .as_mut()
        .unwrap()
        .test_remint_generated_forms(lets, lambdas)
        .unwrap();
}

fn counts(checked: &CheckedSourceTransports) -> [usize; 5] {
    [
        checked.declared_references.len(),
        checked.calls.len(),
        checked.results.len(),
        checked.inputs.len(),
        checked.uses.len(),
    ]
}

fn observed(
    module: &MonoCatModule,
    label: &str,
    phase: &str,
) -> Result<CheckedSourceTransports, TransportError> {
    let mut totals = [0usize; 3];
    let mut charges = 0usize;
    let result = reconstruct(module, &mut |work, amount| {
        let index = match work {
            TransportWork::Visit => 0,
            TransportWork::Operation => 1,
            TransportWork::Reserve => 2,
        };
        totals[index] = totals[index]
            .checked_add(amount)
            .expect("meter total overflow");
        charges += 1;
        Ok(())
    });
    let outcome = match &result {
        Ok(checked) => serde_json::json!({"result":"Accepted",
            "checked_refs_calls_results_inputs_uses":counts(checked),
            "calls":checked.calls.len(),"uses":checked.uses.len(),"results":checked.results.len()}),
        Err(error) => serde_json::json!({"result":"Refused","first_refusal":format!("{error:?}")}),
    };
    emit(
        serde_json::json!({"case":label,"phase":phase,"outcome":outcome,
        "table_shape":table_shape(module),"nodes":module.graph.nodes.len(),
        "definitions":module.definitions.len(),"meter_visit_operation_reserve":totals,
        "charges":charges,"observer_first_denied":null,"census":source_censuses(module),
        "closure_classes":"transaction_local_not_retained","stage":"RawTransportOnly"}),
    );
    result
}

#[derive(Debug)]
enum Expected {
    Accepted,
    Refused(&'static str),
}

fn raw_control(
    text: &'static str,
    subject: &'static str,
    label: &'static str,
    mutation: &'static str,
    expected: Expected,
    change: impl FnOnce(&mut MonoCatModule),
) -> [usize; 5] {
    let typed = acquire(text, subject, label, true);
    let mut raw = typed.module().clone();
    let before = table_shape(&raw);
    let original = format!("{:?}", typed.module());
    change(&mut raw);
    emit(
        serde_json::json!({"case":label,"raw_mutation":mutation,"shape_before":before,
        "shape_after":table_shape(&raw),"stage":"RawTransportOnly",
        "expectation":format!("{expected:?}")}),
    );
    let result = observed(&raw, label, "mutation");
    // Check original custody before asserting the intended mutation outcome,
    // so an unexpected refusal still leaves a separate preservation receipt.
    assert_eq!(format!("{:?}", typed.module()), original);
    assert_eq!(table_shape(typed.module()), before);
    assert!(observed(typed.module(), label, "original_custody").is_ok());
    emit(
        serde_json::json!({"case":label,"original_custody":"preserved",
        "check":"full diagnostic Debug equality plus successful transport retry",
        "raw_republished":false}),
    );
    let result_counts = match (expected, result) {
        (Expected::Refused(expected), Err(error)) => {
            assert_eq!(
                error,
                TransportError::Invalid(expected),
                "{label}: exact first refusal"
            );
            [0; 5]
        }
        (Expected::Accepted, Ok(checked)) => counts(&checked),
        (Expected::Refused(expected), Ok(_)) => panic!("{label}: expected {expected}, accepted"),
        (Expected::Accepted, Err(error)) => {
            panic!("{label}: expected current acceptance, got {error:?}")
        }
    };
    result_counts
}

fn remove_selected_let(module: &mut MonoCatModule, coherent: bool) {
    assert_eq!(module.generated_let_bindings.len(), 1);
    let binding = module.generated_let_bindings.remove(0);
    assert_eq!(binding.uses.len(), 1);
    if coherent {
        let before = module.source_applications.len();
        module
            .source_applications
            .retain(|a| !binding.uses.contains(&a.reference));
        assert_eq!(
            module.source_applications.len() + 1,
            before,
            "exactly the application on the deleted binding use is removed"
        );
    }
}

#[test]
fn c2_baseline_01_coherent_selected_let_omission() {
    on_stack(|| {
        raw_control(
            S_LET,
            "S-LET",
            "C2-1",
            "delete selected let row and all applications on its uses",
            Expected::Refused("missing generated binding"),
            |m| remove_selected_let(m, true),
        );
    });
}

#[test]
fn c2_baseline_02_selected_let_row_only_refusal() {
    on_stack(|| {
        raw_control(
            S_LET,
            "S-LET",
            "C2-2",
            "delete selected let row only",
            Expected::Refused("missing generated binding"),
            |m| remove_selected_let(m, false),
        );
    });
}

#[test]
fn c2_baseline_03_inactive_binding_owner_refusal() {
    on_stack(|| {
        raw_control(
            S_INACT,
            "S-INACT",
            "C2-3",
            "change unused let source_owner to recur binder",
            Expected::Refused("duplicate generated binding occurrence"),
            |m| {
                let owner = m.source_root_binders[&named(m, "unused")];
                let wrong = m.source_root_binders[&named(m, "recur")];
                assert_ne!(owner, wrong);
                let matches: Vec<_> = m
                    .generated_let_bindings
                    .iter()
                    .enumerate()
                    .filter_map(|(i, b)| (b.source_owner == owner).then_some(i))
                    .collect();
                assert_eq!(matches.len(), 1);
                let before = table_shape(m);
                m.generated_let_bindings[matches[0]].source_owner = wrong;
                assert_eq!(table_shape(m), before);
            },
        );
    });
}

#[test]
fn c2_baseline_04_coherent_omission_preannotation() {
    on_stack(|| {
        // Classification remains transaction-local, so no retained annotation
        // is available to erase together with this coherent row omission.
        raw_control(
            S_LET,
            "S-LET",
            "C2-4",
            "delete selected let and use applications; retain honest sealed census",
            Expected::Refused("missing generated binding"),
            |m| remove_selected_let(m, true),
        );
    });
}

#[test]
fn c2_baseline_08_inactive_let_row_omission() {
    on_stack(|| {
        raw_control(
            S_INACT,
            "S-INACT",
            "C2-8",
            "delete unused owner let row only",
            Expected::Refused("missing generated binding"),
            |m| {
                let owner = m.source_root_binders[&named(m, "unused")];
                let before = m.generated_let_bindings.len();
                m.generated_let_bindings.retain(|b| b.source_owner != owner);
                assert_eq!(m.generated_let_bindings.len() + 1, before);
            },
        );
    });
}

#[test]
fn c2_baseline_09_unselected_scalar_let_omission() {
    on_stack(|| {
        raw_control(
            S_UNSEL,
            "S-UNSEL",
            "C2-9",
            "delete unselected scalar let row only",
            Expected::Refused("missing generated binding"),
            |m| {
                assert_eq!(m.generated_let_bindings.len(), 1);
                let owner = m.source_root_binders[&named(m, "f")];
                assert_eq!(m.generated_let_bindings[0].source_owner, owner);
                m.generated_let_bindings.clear();
            },
        );
    });
}

#[test]
fn c2_baseline_10_lambda_fixture_source_entry_refusal() {
    on_stack(|| {
        // Preserve the exact invalid S-LAM subject from source-01/run-02.
        // This control records source admission; the forged-row mutation is
        // still NOTRUN until a separate valid textual subject is selected.
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let acquisition = NEXT.fetch_add(1, Ordering::Relaxed);
        let directory = std::env::temp_dir().join(format!(
            "loom_c2_lambda_fixture_refusal_{}_{}",
            std::process::id(),
            acquisition,
        ));
        std::fs::create_dir(&directory).expect("fixture owns a fresh directory");
        struct OwnedDirectory(std::path::PathBuf);
        impl Drop for OwnedDirectory {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _owned = OwnedDirectory(directory.clone());
        let path = directory.join("program.loom");
        std::fs::write(&path, S_LAM.as_bytes()).expect("fixture source write");
        emit(serde_json::json!({
            "case":"C2-10", "control":"fixture_source_entry_refusal",
            "subject":"S-LAM", "source_text":S_LAM,
            "source_sha256":source_hash("S-LAM"),
            "acquisition":acquisition, "acquisitions":1,
            "context":true, "stage":"TextWritten", "mutation":"NOTRUN",
        }));
        let context = SourceCompilationIdentityContextV1::new(
            vec!["LoomRegression".into()],
            vec!["Main".into()],
            Vec::new(),
        )
        .unwrap();
        let error = Linker::new()
            .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
            .expect_err("exact original S-LAM must refuse at source entry");
        assert_eq!(std::fs::read(&path).unwrap(), S_LAM.as_bytes());
        assert_eq!(
            error.downcast_ref::<SourceIdentityError>(),
            Some(&SourceIdentityError::UnsupportedSourceRoot),
            "require the named source-entry refusal, not an unrelated failure",
        );
        emit(serde_json::json!({
            "case":"C2-10", "control":"fixture_source_entry_refusal",
            "subject":"S-LAM", "source_sha256":source_hash("S-LAM"),
            "actual":"Refused", "first_boundary":"LinkerUnclassified",
            "error_variant":"SourceIdentityError::UnsupportedSourceRoot",
            "error":format!("{error:#}"), "source_bytes_preserved":true,
            "mutation":"NOTRUN", "typed_acquisition":"NOTRUN",
            "raw_transport":"NOTRUN", "native_A":"NOTRUN",
            "full_preparation":"NOTRUN",
            "interpretation":"invalid original fixture; forged-let mutation requires a separately selected valid subject",
        }));
    });
}

#[test]
fn c2_baseline_12_zero_parameter_main_empty_fast_path() {
    on_stack(|| {
        raw_control(
            S_MAIN,
            "S-MAIN",
            "C2-12",
            "delete zero-parameter main let row",
            Expected::Refused("missing generated binding"),
            |m| {
                assert!(m.source_entries.is_empty());
                assert_eq!(m.generated_let_bindings.len(), 1);
                m.generated_let_bindings.clear();
            },
        );
    });
}

#[test]
fn c2_baseline_13_unreferenced_fix_helper() {
    on_stack(|| {
        raw_control(
            S_LET,
            "S-LET",
            "C2-13",
            "add unreferenced Closure helper definition and CatFix node, plus its own Identity body",
            Expected::Refused("unclassified closure definition"),
            |m| {
                let definitions = m.definitions.len();
                let nodes = m.graph.nodes.len();
                // Give the raw orphan its own harmless body. Reusing a selected
                // helper's body would change existing occurrence multiplicities
                // and test an unrelated failure before closure classification.
                let body = m
                    .graph
                    .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
                let helper = MonoCatDefinition {
                    name: "c2_baseline_unreferenced_fix".into(),
                    kind: DefinitionKind::Closure,
                    user_parameter_count: 1,
                    root: body,
                    signature: None,
                    provenance: SourceAnchor::Synthetic,
                };
                let added = m.definitions.push(helper);
                let fix = m
                    .graph
                    .add_node(MonoCatNode::CatFix { func: added }, SourceAnchor::Synthetic);
                assert_eq!(m.definitions.len(), definitions + 1);
                assert_eq!(m.graph.nodes.len(), nodes + 2);
                assert!(!m.graph.roots.contains(&fix));
                assert!(
                    m.source_definition_origins
                        .get(added)
                        .and_then(Option::as_ref)
                        .is_none()
                );
            },
        );
    });
}

#[test]
fn c2_baseline_15_path_only_v4_boundary() {
    on_stack(|| {
        let typed = acquire(S_LET, "S-LET", "C2-15", false);
        assert_eq!(
            table_shape(typed.module()),
            [0; 14],
            "V4 has no source transport rows"
        );
        let checked = observed(typed.module(), "C2-15", "unchanged").unwrap();
        assert_eq!(counts(&checked), [0; 5]);
    });
}

// C2-14 predecessor/A0 comparison remains NOT RUN; this module does not
// substitute a parse-only predecessor or advance A0 authority.
// Exact sibling-independence and observation resource refusal controls are
// owned by source_identity.rs and the parent accounting integration.

#[test]
fn c2_baseline_00_unchanged_generated_form_acquisitions() {
    on_stack(|| {
        // Each acquire has a fresh Linker and requires unchanged raw admission.
        let let_source = acquire(S_LET, "S-LET", "C2-unchanged-let", true);
        assert_eq!(census_for(let_source.module(), "recur"), (1, vec![]));
        assert_eq!(census_for(let_source.module(), "main"), (0, vec![]));
        assert_eq!(let_source.module().generated_let_bindings.len(), 1);
        assert_eq!(let_source.module().generated_let_bindings[0].occurrence, 0);
        assert!(let_source.module().nested_closure_layers.is_empty());

        let factory = acquire(S_FACTORY, "S-FACTORY", "C2-unchanged-factory", true);
        assert_eq!(census_for(factory.module(), "factory"), (0, vec![1]));
        assert_eq!(census_for(factory.module(), "main"), (0, vec![]));
        assert_eq!(factory.module().nested_closure_layers.len(), 1);
        let layer = &factory.module().nested_closure_layers[0];
        assert_eq!(
            layer.source_owner,
            factory.module().source_root_binders[&named(factory.module(), "factory")]
        );
        assert_eq!((layer.lambda_ordinal, layer.layer_ordinal), (0, 0));
        assert_eq!(layer.realization, SourceEntryRealizationV1::CurriedStages);
        assert!(
            matches!(factory.module().graph.get_node(layer.construction),
            Some(MonoCatNode::CatCurry { func, .. }) if *func == layer.helper)
        );
        assert_eq!(
            factory.module().definitions[layer.helper].user_parameter_count,
            1
        );
        // The outer zero-parameter source declaration is not a nested lambda.
        assert_eq!(
            factory.module().source_definition_origins[named(factory.module(), "factory")]
                .as_ref()
                .unwrap()
                .bound()
                .logical_parameter_count(),
            0
        );
    });
}

#[test]
fn c2_baseline_05_coherent_zero_let_census_leaves_unclassified_helper() {
    on_stack(|| {
        raw_control(
            S_LET,
            "S-LET",
            "C2-5",
            "delete let/applications and coherently re-mint L=0",
            Expected::Refused("unclassified closure definition"),
            |m| {
                assert_eq!(census_for(m, "recur"), (1, vec![]));
                remove_selected_let(m, true);
                remint(m, "recur", 0, &[]);
                assert!(m.generated_let_bindings.is_empty());
                assert_eq!(census_for(m, "recur"), (0, vec![]));
                independently_validate_module_source_authority(m).unwrap();
            },
        );
    });
}

#[test]
fn c2_baseline_06_stale_census_seal_refuses_before_row_checks() {
    on_stack(|| {
        raw_control(
            S_LET,
            "S-LET",
            "C2-6",
            "set census L=0 while retaining its seal and let row",
            Expected::Refused("generated form census integrity"),
            |m| {
                assert_eq!(census_for(m, "recur"), (1, vec![]));
                let definition = named(m, "recur");
                m.source_definition_origins[definition]
                    .as_mut()
                    .unwrap()
                    .test_mutate_generated_forms_counts(0, &[])
                    .unwrap();
                assert_eq!(m.generated_let_bindings.len(), 1);
                assert_eq!(
                    independently_validate_module_source_authority(m),
                    Err(SourceIdentityError::ReconstructionMismatch)
                );
            },
        );
    });
}

#[test]
fn c2_baseline_07_coherent_relabel_is_internal_trust_boundary() {
    on_stack(|| {
        let checked = raw_control(
            S_LET,
            "S-LET",
            "C2-7",
            "coherently re-mint L=0 Lambda=[1] and claim let helper as nested lambda",
            Expected::Accepted,
            |m| {
                assert_eq!(m.generated_let_bindings.len(), 1);
                let binding = m.generated_let_bindings[0].clone();
                let Some(MonoCatNode::CatCurry { func: helper, .. }) =
                    m.graph.get_node(binding.construction)
                else {
                    panic!("honest let must provide its actual Curry helper")
                };
                let helper = *helper;
                remove_selected_let(m, true);
                remint(m, "recur", 0, &[1]);
                assert!(m.nested_closure_layers.is_empty());
                m.nested_closure_layers.push(NestedClosureLayerV1 {
                    source_owner: binding.source_owner,
                    source: binding.source,
                    lambda_ordinal: 0,
                    layer_ordinal: 0,
                    realization: SourceEntryRealizationV1::CurriedStages,
                    construction: binding.construction,
                    helper,
                });
                assert_eq!(census_for(m, "recur"), (0, vec![1]));
                independently_validate_module_source_authority(m).unwrap();
                emit(serde_json::json!({
                    "case":"C2-7",
                    "interpretation":"internally coherent false source claim; independent exact-source sibling comparison is owned by source_identity tests",
                    "raw_republished":false, "source_census_after":source_censuses(m),
                }));
            },
        );
        assert_eq!((checked[1], checked[2], checked[4]), (3, 2, 0));
    });
}

#[test]
fn c2_baseline_11_missing_nested_layer_before_empty_path() {
    on_stack(|| {
        raw_control(
            S_FACTORY,
            "S-FACTORY",
            "C2-11",
            "delete the only nested layer, retaining honest nonzero lambda census",
            Expected::Refused("missing nested closure layer"),
            |m| {
                assert_eq!(census_for(m, "factory"), (0, vec![1]));
                assert!(m.source_entries.is_empty());
                assert!(m.generated_let_bindings.is_empty());
                assert_eq!(m.nested_closure_layers.len(), 1);
                m.nested_closure_layers.clear();
            },
        );
    });
}

#[test]
fn c2_baseline_let_ordinal_and_duplicate_controls() {
    on_stack(|| {
        for (label, duplicate, error) in [
            (
                "C2-let-out-of-range",
                false,
                "generated binding census ordinal",
            ),
            (
                "C2-let-duplicate",
                true,
                "duplicate generated binding occurrence",
            ),
        ] {
            raw_control(
                S_LET,
                "S-LET",
                label,
                "change exact occurrence ordinal or duplicate its row",
                Expected::Refused(error),
                |m| {
                    assert_eq!(census_for(m, "recur"), (1, vec![]));
                    assert_eq!(m.generated_let_bindings.len(), 1);
                    assert_eq!(m.generated_let_bindings[0].occurrence, 0);
                    if duplicate {
                        m.generated_let_bindings
                            .push(m.generated_let_bindings[0].clone());
                    } else {
                        m.generated_let_bindings[0].occurrence = 1;
                    }
                },
            );
        }
    });
}

#[test]
fn c2_baseline_nested_layer_negative_controls() {
    on_stack(|| {
        for (label, mutation, error) in [
            ("C2-layer-duplicate", 0, "duplicate nested closure layer"),
            ("C2-layer-out-of-range", 1, "nested closure layer census"),
            ("C2-lambda-out-of-range", 2, "nested closure layer census"),
            ("C2-layer-false-iterate", 3, "nested Iterate realization"),
            (
                "C2-zero-arity-relabel-has-layer",
                4,
                "nested closure layer census",
            ),
        ] {
            raw_control(
                S_FACTORY,
                "S-FACTORY",
                label,
                "corrupt exactly one nested layer association or coherent arity census",
                Expected::Refused(error),
                |m| {
                    assert_eq!(census_for(m, "factory"), (0, vec![1]));
                    assert_eq!(m.nested_closure_layers.len(), 1);
                    match mutation {
                        0 => m
                            .nested_closure_layers
                            .push(m.nested_closure_layers[0].clone()),
                        1 => m.nested_closure_layers[0].layer_ordinal = 1,
                        2 => m.nested_closure_layers[0].lambda_ordinal = 1,
                        3 => {
                            let helper = m.nested_closure_layers[0].helper;
                            assert!(!matches!(
                                m.graph.get_node(m.definitions[helper].root),
                                Some(MonoCatNode::CatIterate { .. })
                            ));
                            m.nested_closure_layers[0].realization =
                                SourceEntryRealizationV1::SaturatedUnaryIterate;
                        }
                        4 => remint(m, "factory", 0, &[0]),
                        _ => unreachable!(),
                    }
                },
            );
        }
    });
}

#[test]
fn c2_baseline_curried_layers_keep_application_order_and_exact_helpers() {
    on_stack(|| {
        let typed = acquire(S_TWO_LAYERS, "S-TWO-LAYERS", "C2-two-layers", true);
        let m = typed.module();
        assert_eq!(census_for(m, "factory"), (0, vec![2]));
        assert_eq!(m.nested_closure_layers.len(), 2);
        let outer = &m.nested_closure_layers[0];
        let inner = &m.nested_closure_layers[1];
        assert_eq!((outer.lambda_ordinal, inner.lambda_ordinal), (0, 0));
        assert_eq!((outer.layer_ordinal, inner.layer_ordinal), (0, 1));
        assert_eq!(outer.source_owner, inner.source_owner);
        assert_eq!(outer.source, inner.source);
        assert_eq!(outer.construction, m.definitions[named(m, "factory")].root);
        assert_eq!(m.definitions[outer.helper].root, inner.construction);
        for layer in [outer, inner] {
            assert_eq!(layer.realization, SourceEntryRealizationV1::CurriedStages);
            assert_eq!(m.definitions[layer.helper].user_parameter_count, 1);
            assert!(matches!(m.graph.get_node(layer.construction),
                Some(MonoCatNode::CatCurry { func, .. }) if *func == layer.helper));
        }
    });
}

#[test]
fn c2_baseline_curried_spine_and_association_refusals() {
    on_stack(|| {
        for (label, mutation, error) in [
            ("C2-spine-swapped-labels", 0, "nested closure layer spine"),
            (
                "C2-spine-mixed-source",
                1,
                "nested closure layer association",
            ),
            (
                "C2-spine-mixed-realization",
                2,
                "nested closure layer association",
            ),
        ] {
            raw_control(
                S_TWO_LAYERS,
                "S-TWO-LAYERS",
                label,
                "same-extent corruption of a two-layer Curry spine",
                Expected::Refused(error),
                |m| {
                    assert_eq!(m.nested_closure_layers.len(), 2);
                    assert_eq!(
                        (
                            m.nested_closure_layers[0].layer_ordinal,
                            m.nested_closure_layers[1].layer_ordinal
                        ),
                        (0, 1)
                    );
                    match mutation {
                        0 => {
                            m.nested_closure_layers[0].layer_ordinal = 1;
                            m.nested_closure_layers[1].layer_ordinal = 0;
                        }
                        1 => {
                            let source_owner = m.nested_closure_layers[0].source_owner;
                            assert_ne!(m.nested_closure_layers[1].source, source_owner);
                            m.nested_closure_layers[1].source = source_owner;
                        }
                        2 => {
                            m.nested_closure_layers[0].realization =
                                SourceEntryRealizationV1::SaturatedUnaryIterate
                        }
                        _ => unreachable!(),
                    }
                },
            );
        }
    });
}

#[test]
fn c2_baseline_nested_owner_swap_refuses_after_bijective_census() {
    on_stack(|| {
        raw_control(
            S_TWO_OWNERS,
            "S-TWO-OWNERS",
            "C2-layer-owner-swap",
            "swap owners between two complete unary lambda censuses",
            Expected::Refused("closure classification source owner"),
            |m| {
                assert_eq!(census_for(m, "factory"), (0, vec![1]));
                assert_eq!(census_for(m, "other"), (0, vec![1]));
                assert_eq!(m.nested_closure_layers.len(), 2);
                let first = m.nested_closure_layers[0].source_owner;
                let second = m.nested_closure_layers[1].source_owner;
                assert_ne!(first, second);
                m.nested_closure_layers[0].source_owner = second;
                m.nested_closure_layers[1].source_owner = first;
            },
        );
    });
}

#[test]
fn c2_baseline_nested_iterate_keeps_real_user_parameter_count() {
    on_stack(|| {
        let typed = acquire(S_ITERATE, "S-ITERATE", "C2-nested-Iterate", true);
        let m = typed.module();
        assert_eq!(census_for(m, "factory"), (0, vec![2]));
        assert_eq!(m.nested_closure_layers.len(), 1);
        let layer = &m.nested_closure_layers[0];
        assert_eq!((layer.lambda_ordinal, layer.layer_ordinal), (0, 0));
        assert_eq!(
            layer.realization,
            SourceEntryRealizationV1::SaturatedUnaryIterate
        );
        assert_eq!(m.definitions[layer.helper].user_parameter_count, 2);
        assert!(matches!(
            m.graph.get_node(m.definitions[layer.helper].root),
            Some(MonoCatNode::CatIterate { .. })
        ));
        assert!(matches!(m.graph.get_node(layer.construction),
            Some(MonoCatNode::CatCurry { func, .. }) if *func == layer.helper));
    });
}

#[test]
fn c2_baseline_nested_iterate_wrong_helper_arity_refuses() {
    on_stack(|| {
        raw_control(
            S_ITERATE,
            "S-ITERATE",
            "C2-Iterate-wrong-arity",
            "change actual Iterate helper user_parameter_count from 2 to 1",
            Expected::Refused("nested Iterate realization"),
            |m| {
                assert_eq!(census_for(m, "factory"), (0, vec![2]));
                assert_eq!(m.nested_closure_layers.len(), 1);
                let layer = &m.nested_closure_layers[0];
                assert_eq!(
                    layer.realization,
                    SourceEntryRealizationV1::SaturatedUnaryIterate
                );
                let helper = layer.helper;
                assert_eq!(m.definitions[helper].user_parameter_count, 2);
                m.definitions[helper].user_parameter_count = 1;
            },
        );
    });
}

#[test]
fn c2_baseline_zero_arity_nested_lambdas_count_without_layers() {
    on_stack(|| {
        let typed = acquire(S_ZERO_LAMBDA, "S-ZERO-LAMBDA", "C2-zero-lambdas", true);
        let m = typed.module();
        assert_eq!(census_for(m, "main"), (0, vec![0, 0]));
        assert!(m.nested_closure_layers.is_empty());
        assert!(m.generated_let_bindings.is_empty());
        assert!(m.source_entries.is_empty());
        assert_eq!(
            m.definitions
                .values()
                .filter(|data| data.kind == DefinitionKind::Closure)
                .count(),
            0
        );
        assert_eq!(
            counts(&observed(m, "C2-zero-lambdas", "unchanged_retry").unwrap()),
            [0; 5]
        );
    });
}

#[test]
fn c2_baseline_g0_populated_origin_integrity_before_empty_fast_path() {
    on_stack(|| {
        raw_control(
            S_EMPTY,
            "S-EMPTY",
            "C2-G0-before-empty",
            "remove required-origin membership and corrupt the still-populated all-zero census",
            Expected::Refused("generated form census integrity"),
            |m| {
                assert_eq!(table_shape(m), [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
                assert_eq!(census_for(m, "main"), (0, vec![]));
                assert_eq!(
                    m.definitions
                        .values()
                        .filter(|data| data.kind == DefinitionKind::Closure)
                        .count(),
                    0
                );
                m.source_definition_authority_required.clear();
                let definition = named(m, "main");
                m.source_definition_origins[definition]
                    .as_mut()
                    .unwrap()
                    .test_mutate_generated_forms_counts(1, &[])
                    .unwrap();
                assert!(
                    m.source_entries.is_empty()
                        && m.generated_let_bindings.is_empty()
                        && m.nested_closure_layers.is_empty()
                );
            },
        );
    });
}
