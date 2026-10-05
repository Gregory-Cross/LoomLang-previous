//! CC1 entrance observations only. No exclusion or compiler semantics are added.
//! A successful diagnostic test means its observations and custody checks ran;
//! it does not mean that every fixture was admitted by every route.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use crate::compiler::pipeline::{
    CompilationSession, CompilerPipeline, CompilerPipelineError, EffectAuditPipelineError,
};
use crate::compiler::semantic_signature;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_signature::{OwnershipConvention, SemanticMorphismSignature};
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use serde_json::{Value, json};
use smallvec::smallvec;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

const F: &str = "fn{counter, {}, fn{count, {n}, if{eq{n, 0}, 0, add{1, count{sub{n, 1}}}}}}\nfn{main, {}, counter{5}}\n";
const T: &str = "fn{loop, {n}, if{eq{n, 0}, 0, add{1, loop{sub{n, 1}}}}}\nfn{main, {}, loop{5}}\n";
const F_PLUS: &str = "fn{factory, {}, fn{inner, {x}, add{x, 1}}}\nfn{main, {}, factory{5}}\n";
const I: &str = "fn{inc, {x}, add{x, 1}}\nfn{main, {}, inc{5}}\n";
const M1: &str = "fn{sum_to, {n, acc}, if{eq{n, 0}, acc, sum_to{sub{n, 1}, add{acc, n}}}}\nfn{main, {}, sum_to{5, 0}}\n";
const M2: &str =
    "fn{tri, {n, k}, if{eq{n, 0}, k, add{n, tri{sub{n, 1}, k}}}}\nfn{main, {}, tri{4, 0}}\n";

#[derive(Clone, Copy)]
struct TextCase {
    id: &'static str,
    text: &'static str,
    context: bool,
}

fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn byte_binding(bytes: &[u8]) -> Value {
    // This existing V5 stable digest is explicitly identified; it is not SHA256.
    json!({"algorithm":"H5.stable_digest(CC1_DIAGNOSTIC_BYTES)",
        "bytes":bytes.len(),
        "digest":format!("{:?}", stable_digest(b"CC1_DIAGNOSTIC_BYTES", bytes))})
}

fn envelope(case: TextCase, route: &str) -> Value {
    json!({"fixture":case.id,"route":route,"source_text":case.text,
        "source_text_binding":byte_binding(case.text.as_bytes()),
        "requested_source_context":case.context,"adoption":"NONE",
        "scope":"entrance observation; no equivalence or UL completion claim"})
}

fn emit(value: Value) {
    println!("CC1_JSON {}", value);
}

// One immutable file belongs to the whole case/context group. Pipeline owners
// remain independently acquired; only the source path and bytes are shared.
struct OwnedText {
    directory: std::path::PathBuf,
    path: std::path::PathBuf,
    canonical_path: std::path::PathBuf,
    case: TextCase,
}

impl OwnedText {
    fn new(case: TextCase) -> Self {
        static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(0);
        let fixture = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let directory = std::env::temp_dir().join(format!(
            "loom_cc1_baseline_{}_{}_{}_{}",
            std::process::id(),
            fixture,
            case.id,
            if case.context { "source" } else { "fixture" },
        ));
        std::fs::create_dir(&directory).expect("CC1 case must own a new directory");
        let path = directory.join("program.loom");
        let mut owned = Self {
            directory,
            path,
            canonical_path: std::path::PathBuf::new(),
            case,
        };
        // Write exactly once. Every acquisition verifies this same immutable file.
        std::fs::write(&owned.path, case.text.as_bytes()).expect("CC1 source write");
        owned.canonical_path = owned.path.canonicalize().unwrap();
        owned.verify();
        owned
    }

    fn verify(&self) {
        assert_eq!(self.path.canonicalize().unwrap(), self.canonical_path);
        assert_eq!(
            std::fs::read(&self.path).unwrap(),
            self.case.text.as_bytes()
        );
    }
}

impl Drop for OwnedText {
    fn drop(&mut self) {
        // The case owns this newly created directory until its whole group ends.
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn source_file(fixture: &OwnedText, route: &str) -> (std::path::PathBuf, u64) {
    static NEXT_ACQUISITION: AtomicU64 = AtomicU64::new(0);
    let acquisition = NEXT_ACQUISITION.fetch_add(1, Ordering::Relaxed);
    fixture.verify();
    let mut receipt = envelope(fixture.case, route);
    receipt["acquisition"] = json!(acquisition);
    receipt["source_path"] = json!(fixture.path.to_string_lossy().as_ref());
    receipt["canonical_source_path"] = json!(fixture.canonical_path.to_string_lossy().as_ref());
    receipt["source_written_once_per_case"] = json!(true);
    receipt["stage"] = json!("source_file");
    receipt["actual"] = json!("verified_immutable_text");
    emit(receipt);
    (fixture.path.clone(), acquisition)
}

fn acquire_unclassified(fixture: &OwnedText, route: &str) -> Option<MonomorphizedMonoCatProgram> {
    let case = fixture.case;
    let (path, acquisition) = source_file(fixture, route);
    let linked = if case.context {
        Linker::new().link_unclassified_with_source_identity(path.to_str().unwrap(), context())
    } else {
        Linker::new().link_unclassified(path.to_str().unwrap())
    };
    fixture.verify();
    match linked {
        Ok(program) => {
            assert_eq!(
                program.module().has_source_declaration_authority(),
                case.context
            );
            let mut receipt = envelope(case, route);
            receipt["acquisition"] = json!(acquisition);
            receipt["stage"] = json!("Linker.link_unclassified");
            receipt["actual"] = json!("Monomorphized");
            receipt["has_source_declaration_authority"] = json!(case.context);
            receipt["source_entries"] = json!(program.module().source_entries.len());
            emit(receipt);
            Some(program)
        }
        Err(error) => {
            let mut receipt = envelope(case, route);
            receipt["acquisition"] = json!(acquisition);
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!("Linker.link_unclassified");
            receipt["error_chain"] = json!(format!("{error:#}"));
            receipt["later_stages"] = json!("NOT RUN: linker rejected the exact text");
            emit(receipt);
            None
        }
    }
}

fn acquire_typed(fixture: &OwnedText, route: &str) -> Option<SemanticallyTypedMonoCatProgram> {
    let case = fixture.case;
    let parsed = acquire_unclassified(fixture, route)?;
    let erased = match EvidenceErasedMonoCatProgram::validate(parsed) {
        Ok(value) => value,
        Err(error) => {
            let mut receipt = envelope(case, route);
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!("EvidenceValidation");
            receipt["error_variant"] = json!(format!("{error:?}"));
            receipt["error_text"] = json!(error.to_string());
            receipt["later_stages"] = json!("NOT RUN: evidence validation rejected");
            emit(receipt);
            return None;
        }
    };
    match semantic_signature::derive(erased) {
        Ok(typed) => {
            assert_eq!(
                typed.module().has_source_declaration_authority(),
                case.context
            );
            assert!(typed.module().callable_topology.is_none());
            let mut receipt = envelope(case, route);
            receipt["stage"] = json!("SemanticSignatureDerivation");
            receipt["actual"] = json!("Typed");
            receipt["has_source_declaration_authority"] = json!(case.context);
            emit(receipt);
            Some(typed)
        }
        Err(error) => {
            let mut receipt = envelope(case, route);
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!("SemanticSignatureDerivation");
            receipt["error_chain"] = json!(format!("{error:#}"));
            receipt["later_stages"] = json!("NOT RUN: semantic derivation rejected");
            emit(receipt);
            None
        }
    }
}

fn source_authority(module: &MonoCatModule) -> Result<SourceOwnerAuthoritySetV1, I1Error> {
    if module.has_source_declaration_authority() {
        SourceOwnerAuthoritySetV1::production(module)
    } else {
        let ordinals = module
            .definitions
            .iter()
            .filter(|(_, data)| data.kind != DefinitionKind::Closure)
            .enumerate()
            .map(|(ordinal, (definition, _))| (definition, u32::try_from(ordinal + 1).unwrap()))
            .collect();
        SourceOwnerAuthoritySetV1::fixture(module, &ordinals)
    }
}

fn counted_observer() -> (Rc<RefCell<[usize; 7]>>, AuthorityObservationV1) {
    let counts = Rc::new(RefCell::new([0usize; 7]));
    let captured = Rc::clone(&counts);
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let index = match work {
            AuthorityWorkV1::RecordVisit => 0,
            AuthorityWorkV1::CanonicalByteRead => 1,
            AuthorityWorkV1::CanonicalByteWrite => 2,
            AuthorityWorkV1::Operation => 3,
            AuthorityWorkV1::Ordering => 4,
            AuthorityWorkV1::PathMember => 5,
            AuthorityWorkV1::RecordReservation => 6,
        };
        let mut values = captured.borrow_mut();
        values[index] = values[index].checked_add(amount).ok_or(
            authority_observation::AuthorityObservationFailureV1::Overflow {
                resource: "CC1 counting observer",
            },
        )?;
        Ok(())
    });
    (counts, observer)
}

fn topology_inventory(
    module: &MonoCatModule,
    shadow: Option<&ShadowCallableUsageAuthorityV1>,
) -> Value {
    let topology = module.callable_topology.as_ref().unwrap();
    let current: BTreeSet<_> = topology
        .constructions()
        .values()
        .filter(|value| value.kind == CallableConstructionKind::CurrentClosure)
        .map(|value| value.helper_definition)
        .collect();
    let helpers: BTreeSet<_> = topology
        .constructions()
        .values()
        .map(|value| value.helper_definition)
        .collect();
    let definitions: Vec<_> = module.definitions.iter().map(|(id, definition)| json!({
        "definition":format!("{id:?}"),"display_name":definition.name,
        "kind":format!("{:?}",definition.kind),"user_parameter_count":definition.user_parameter_count,
        "root":format!("{:?}",definition.root),
    })).collect();
    let helper_rows: Vec<_> = helpers
        .iter()
        .map(|helper| {
            let definition = &module.definitions[*helper];
            let constructing_nodes: BTreeSet<_> = topology
                .constructions()
                .values()
                .filter(|value| {
                    value.helper_definition == *helper
                        && matches!(
                            value.kind,
                            CallableConstructionKind::Curry
                                | CallableConstructionKind::Fix
                                | CallableConstructionKind::Uncurry
                        )
                })
                .map(|value| (value.owner_definition, value.value_node))
                .collect();
            let recursive =
                shadow.and_then(|s| s.recursive_current.iter().find(|r| r.helper == *helper));
            json!({"helper":format!("{helper:?}"),"kind":format!("{:?}",definition.kind),
            "user_parameter_count":definition.user_parameter_count,
            "contains_CurrentClosure":current.contains(helper),
            "recursive_current_presence":shadow.map(|_| recursive.is_some()),
            "nonstatic_constructing_node_count":constructing_nodes.len(),
            "recursive_origin_count":recursive.map(|r| r.origins.len()),
            "recursive_origin_bytes":recursive.map(|r| r.origins.iter()
                .map(|o| hex(o.canonical_bytes())).collect::<Vec<_>>())})
        })
        .collect();
    let constructions: Vec<_> = topology.constructions().values().map(|value| {
        let paths = topology.structural_occurrences().at(value.owner_definition, value.value_node).unwrap();
        let relations: Vec<_> = shadow.into_iter().flat_map(|s| s.relations.constructions.iter())
            .filter(|r| r.owner == value.owner_definition && r.node == value.value_node)
            .map(|r| {
                let contract = shadow.unwrap().capture_contracts.iter().find(|c| c.construction == r.construction);
                json!({"construction_bytes":hex(r.construction.canonical_bytes()),
                    "capture_lifetime":contract.map(|c| format!("{:?}",c.lifetime)),
                    "producer_rule":format!("{:?}",rule_for_construction(r.kind))})
            }).collect();
        json!({"owner":format!("{:?}",value.owner_definition),"node":format!("{:?}",value.value_node),
            "helper":format!("{:?}",value.helper_definition),"kind":format!("{:?}",value.kind),
            "paths":paths.iter().map(|path| path.to_vec()).collect::<Vec<_>>(),
            "path_binding":byte_binding(format!("{paths:?}").as_bytes()),
            "recursive_flag":module.recursive_callable_sites.get(value.value_node).copied().unwrap_or(false),
            "static_reference_into_CurrentClosure_helper":value.kind == CallableConstructionKind::StaticDefinitionReference
                && current.contains(&value.helper_definition),
            "I1_relations":relations})
    }).collect();
    json!({"definitions":definitions,"helpers":helper_rows,"constructions":constructions,
        "V4_topology":byte_binding(topology.canonical_bytes()),
        "recursive_current_status":if shadow.is_some() {"DERIVED"} else {"NOT RUN / unavailable after first I1 error"}})
}

// A diagnostic decomposition of the exact Baseline calls made by
// derive_shadow_observed. It calls the real helpers, records the first helper
// that refuses, and compares the complete result to the real entry on success.
fn staged_i1(
    module: &MonoCatModule,
    sources: &SourceOwnerAuthoritySetV1,
    observer: &AuthorityObservationV1,
) -> Result<ShadowCallableUsageAuthorityV1, (&'static str, I1Error)> {
    macro_rules! step {
        ($stage:literal, $expression:expr) => {
            $expression.map_err(|error| ($stage, error))?
        };
    }
    step!(
        "I1.derive_shadow_observed.entry",
        observer.charge(AuthorityWorkV1::Operation, 1)
    );
    step!(
        "I1.derive_shadow_selected.entry",
        observer.charge(AuthorityWorkV1::Operation, 1)
    );
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(("I1.topology", I1Error::MissingConstructionOccurrence))?;
    let order = TraversalOrder::Forward;
    let mode = EntryDerivationModeV1::Baseline;
    let mut session = I1Session::observed(I1Limits::default(), observer);
    let semantic = step!(
        "I1.derive_semantic_identities_observed",
        derive_semantic_identities_observed(module, &mut session, order, observer)
    );
    let owners = step!(
        "I1.derive_owner_identities_observed",
        derive_owner_identities_observed(module, topology, sources, &mut session, order, observer)
    );
    let relations = step!(
        "I1.derive_protocol_relations_selected_observed",
        derive_protocol_relations_selected_observed(
            module,
            topology,
            &semantic,
            &owners,
            &mut session,
            order,
            mode,
            observer
        )
    );
    let definition_usage = step!(
        "I1.derive_definition_usage_selected_observed",
        derive_definition_usage_selected_observed(
            module,
            &semantic,
            &owners,
            &mut session,
            order,
            mode,
            observer
        )
    );
    let (capture_contracts, recursive_current) = step!(
        "I1.derive_capture_and_recursive_authority_observed",
        derive_capture_and_recursive_authority_observed(module, &relations, &mut session, observer)
    );
    let ordinary_rule = OrdinaryGeneratedCallableRuleV1::frozen();
    step!(
        "I1.ordinary_rule.identity",
        ordinary_rule.identity_observed(&mut session, observer)
    );
    let payload = step!(
        "I1.canonical_shadow_payload_selected_observed",
        canonical_shadow_payload_selected_observed(
            &semantic,
            &owners,
            &relations,
            &definition_usage,
            &capture_contracts,
            &recursive_current,
            None,
            observer
        )
    );
    let root = step!(
        "I1.ShadowAuthorityRootV1.mint_selected",
        ShadowAuthorityRootV1::mint_selected(&mut session, payload, mode)
    );
    Ok(ShadowCallableUsageAuthorityV1 {
        semantic,
        owners,
        relations,
        definition_usage,
        capture_contracts,
        recursive_current,
        ordinary_rule,
        initializer_entries: None,
        root,
        readiness: session.counters,
    })
}

fn post_i1_observations(module: &MonoCatModule, shadow: &ShadowCallableUsageAuthorityV1) -> Value {
    let traversal = match i2b_candidate_origin::derive_origin_replay(module, shadow) {
        Ok(value) => value,
        Err(error) => {
            return json!({"actual":"Rejected","first_error_stage":"A.derive_origin_replay","error_variant":format!("{error:?}")});
        }
    };
    let ordinary = match i2b_candidate_origin::derive_ordinary_origin_replay(module, shadow) {
        Ok(value) => value,
        Err(error) => {
            return json!({"actual":"Rejected","first_error_stage":"A.derive_ordinary_origin_replay","error_variant":format!("{error:?}")});
        }
    };
    let traversal_invocations: Vec<_> = traversal.invocations.iter().map(|value| json!({
        "owner":format!("{:?}",value.owner_definition),"path":value.structural_occurrence.as_ref(),
        "callback_path":value.callback_component_path.as_ref(),"primitive":format!("{:?}",value.primitive),
        "candidate_origins":format!("{:?}",value.candidates),
    })).collect();
    let ordinary_invocations: Vec<_> = ordinary.invocations.iter().map(|value| json!({
        "owner":format!("{:?}",value.owner_definition),"path":value.structural_occurrence.as_ref(),
        "candidate_origins":format!("{:?}",value.candidates),
    })).collect();
    match i2b_subject_requirement::derive_subject_requirements(
        module, shadow, &traversal, &ordinary,
    ) {
        Ok(subjects) => {
            let requirements: Vec<_> = subjects.requirements.iter().map(|requirement| json!({
                "subject":format!("{:?}",requirement.subject),"rule":format!("{:?}",requirement.rule),
                "lifetime":format!("{:?}",requirement.capture_lifetime),"recursive":requirement.recursive_current.is_some(),
                "identity":byte_binding(requirement.identity.canonical_bytes()),
            })).collect();
            json!({"actual":"SR_Derived","traversal_invocations":traversal_invocations,
                "ordinary_invocations":ordinary_invocations,"SR_requirements":requirements,
                "B12_Kd_Kprime":"NOT RUN: no reservation sufficiency claim"})
        }
        Err(error) => {
            json!({"actual":"Rejected","first_error_stage":"SR.derive_subject_requirements",
            "error_variant":format!("{error:?}"),"traversal_invocations":traversal_invocations,
            "ordinary_invocations":ordinary_invocations})
        }
    }
}

fn observe_i1(case: TextCase, route: &str, module: &MonoCatModule) -> bool {
    let before = module
        .callable_topology
        .as_ref()
        .unwrap()
        .canonical_bytes()
        .to_vec();
    let (counts, observer) = counted_observer();
    let mut receipt = envelope(case, route);
    receipt["has_source_declaration_authority"] = json!(module.has_source_declaration_authority());
    receipt["authority_mode"] = json!(if module.has_source_declaration_authority() {
        "production"
    } else {
        "fixture"
    });
    receipt["entry_mode"] = json!("Baseline (same as T1 wrapper)");
    let staged = source_authority(module)
        .map_err(|error| ("I1.SourceOwnerAuthoritySetV1", error))
        .and_then(|sources| staged_i1(module, &sources, &observer));
    // Slice 3 retires the V4-fed I-4b gate on the native source entrance.
    // Keep the old decomposition as a separately labelled observation; only
    // the actual source-fed result determines native continuation below.
    receipt["staged_v4_i1"] = match &staged {
        Ok(shadow) => json!({"actual":"I1_Derived",
            "I1_readiness":format!("{:?}",shadow.readiness)}),
        Err((stage, error)) => json!({"actual":"Rejected",
            "first_error_stage":stage,"error_variant":format!("{error:?}")}),
    };
    let (native_counts, native_observer) = counted_observer();
    let result = source_authority(module)
        .map_err(|error| ("I1.SourceOwnerAuthoritySetV1", error))
        .and_then(|sources| {
            derive_shadow_observed(module, &sources, &native_observer)
                .map_err(|error| ("I1.source_fed", error))
        });
    match (&staged, &result) {
        (Ok(old), Ok(real)) => {
            assert_eq!(old.root, real.root);
            assert_eq!(old.relations, real.relations);
            assert_eq!(old.recursive_current, real.recursive_current);
        }
        (Err((_, old)), Err((_, real))) => assert_eq!(old, real),
        (Err((_, I1Error::MissingRecursiveCurrentOrigin)), Ok(_)) => {
            receipt["retired_staged_gate"] =
                json!("I-4b; native source result independently executed");
        }
        _ => panic!("unselected staged/native I1 divergence: {staged:?} / {result:?}"),
    }
    let admitted = match result {
        Ok(shadow) => {
            receipt["actual"] = json!("I1_Derived");
            receipt["first_error_stage"] = Value::Null;
            receipt["inventory"] = topology_inventory(module, Some(&shadow));
            receipt["I1_readiness"] = json!(format!("{:?}", shadow.readiness));
            receipt["post_I1"] = post_i1_observations(module, &shadow);
            true
        }
        Err((stage, error)) => {
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!(stage);
            receipt["error_variant"] = json!(format!("{error:?}"));
            receipt["error_text"] = json!(error.to_string());
            receipt["named_check"] = json!(if error == I1Error::MissingRecursiveCurrentOrigin {
                "MissingRecursiveCurrentOrigin"
            } else {
                "other existing I1 error; CC1a/S2R are not implemented"
            });
            receipt["inventory"] = topology_inventory(module, None);
            receipt["later_stages"] =
                json!("NOT RUN: first I1 error prevented recursive authority/replay/SR");
            false
        }
    };
    receipt["counting_observer_fields"] = json!([
        "record_visit",
        "canonical_read",
        "canonical_write",
        "operation",
        "ordering",
        "path_member",
        "record_reservation"
    ]);
    receipt["counting_observer_totals"] = json!(*counts.borrow());
    receipt["counting_observer_route"] = json!("staged_v4_i1");
    receipt["native_counting_observer_totals"] = json!(*native_counts.borrow());
    receipt["observer_failed"] = json!(format!("{:?}", observer.failure()));
    receipt["native_observer_failed"] = json!(format!("{:?}", native_observer.failure()));
    assert!(observer.failure().is_none());
    assert!(native_observer.failure().is_none());
    assert_eq!(
        module.callable_topology.as_ref().unwrap().canonical_bytes(),
        before
    );
    receipt["V4_preserved"] = json!(true);
    emit(receipt);
    admitted
}

fn t1(fixture: &OwnedText) {
    let case = fixture.case;
    let route = "T1";
    let Some(typed) = acquire_typed(fixture, route) else {
        return;
    };
    let materialized = match CallableMaterialization::run(typed) {
        Ok(value) => value,
        Err(error) => {
            let mut receipt = envelope(case, route);
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!("CallableMaterialization");
            receipt["error_variant"] = json!(format!("{error:?}"));
            receipt["error_text"] = json!(error.to_string());
            receipt["later_stages"] = json!("NOT RUN: CM rejected; I1 not reached");
            emit(receipt);
            return;
        }
    };
    let module = materialized.module();
    assert_eq!(module.has_source_declaration_authority(), case.context);
    if case.id == "CC-1b-F" {
        let declared: Vec<_> = module
            .definitions
            .iter()
            .filter(|(_, d)| d.name == "counter")
            .collect();
        assert_eq!(
            declared.len(),
            1,
            "factory fixture must identify its genuine root declaration"
        );
        assert_eq!(declared[0].1.kind, DefinitionKind::GlobalInitializer);
        assert_eq!(declared[0].1.user_parameter_count, 0);
        let target = static_callable_target(module, declared[0].0).unwrap();
        assert_eq!(module.definitions[target].kind, DefinitionKind::Closure);
        assert_eq!(module.definitions[target].user_parameter_count, 1);
        assert!(
            materialized
                .callable_topology()
                .constructions()
                .values()
                .any(|c| c.kind == CallableConstructionKind::CurrentClosure
                    && c.helper_definition == target)
        );
        assert!(
            materialized
                .callable_topology()
                .constructions()
                .values()
                .any(
                    |c| c.kind == CallableConstructionKind::StaticDefinitionReference
                        && c.helper_definition == target
                )
        );
    }
    observe_i1(case, "T1.I1_observed", module);
    let before = materialized.callable_topology().canonical_bytes().to_vec();
    let actual = validate_materialized_shadow_non_authority(&materialized);
    assert_eq!(materialized.callable_topology().canonical_bytes(), before);
    let mut receipt = envelope(case, "T1.full_existing_wrapper");
    receipt["actual"] = json!(if actual.is_ok() { "Ok" } else { "Rejected" });
    receipt["error_text"] = json!(actual.err());
    receipt["stage_attribution"] = json!(
        "I1 separately attributed above; later wrapper stage is not inferred from its formatted error"
    );
    receipt["V4_preserved"] = json!(true);
    emit(receipt);
}

fn t2(fixture: &OwnedText) {
    let case = fixture.case;
    let Some(source) = acquire_typed(fixture, "T2") else {
        return;
    };
    let mut receipt = envelope(case, "T2.direct_production_prepare");
    receipt["entry_family"] = json!("Baseline");
    receipt["prepare"] =
        i2b_candidate_protocol_meet::cc1_production_prepare_receipt_for_test(source);
    emit(receipt);
}

fn production_effect(fixture: &OwnedText, tag: &str) -> Option<Vec<u8>> {
    let case = fixture.case;
    let (path, acquisition) = source_file(fixture, tag);
    let outcome = if case.context {
        Linker::new().link_effect_audited_with_source_identity(path.to_str().unwrap(), context())
    } else {
        Linker::new().link_effect_audited(path.to_str().unwrap())
    };
    fixture.verify();
    let mut receipt = envelope(case, tag);
    receipt["acquisition"] = json!(acquisition);
    match outcome {
        Ok(audited) => {
            let identity = audited.program_identity_bytes().to_vec();
            receipt["actual"] = json!("EffectAudited");
            receipt["EA_program_identity"] = byte_binding(&identity);
            receipt["EA_manifest"] = byte_binding(audited.evidence_manifest_bytes());
            emit(receipt);
            Some(identity)
        }
        Err(error) => {
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!(
                error
                    .downcast_ref::<EffectAuditPipelineError>()
                    .map(|e| format!("{:?}", e.stage()))
                    .unwrap_or_else(|| "Linker.link_unclassified".into())
            );
            receipt["error_chain"] = json!(format!("{error:#}"));
            emit(receipt);
            None
        }
    }
}

fn production_pair(case: TextCase, route: &str) {
    let fixture = OwnedText::new(case);
    let before = production_effect(&fixture, &format!("{route}.before"));
    t1(&fixture);
    t2(&fixture);
    let after = production_effect(&fixture, &format!("{route}.after"));
    let mut receipt = envelope(case, &format!("{route}.comparison"));
    let equal = before.as_ref().zip(after.as_ref()).map(|(a, b)| a == b);
    if let Some(equal) = equal {
        assert!(equal, "private observations changed public EA identity");
    }
    receipt["EA_identity_equal"] = json!(equal);
    receipt["actual"] = json!(if equal.is_some() {
        "both_admitted_and_compared"
    } else {
        "public admission not assumed; see actual errors"
    });
    receipt["V4_preservation_receipt"] = json!(
        "same borrowed T1 materialized program before/after I1 and full wrapper, if CM admitted"
    );
    emit(receipt);
}

fn lower_control(fixture: &OwnedText, expected_effect_identity: Option<Vec<u8>>) {
    let case = fixture.case;
    let Some(parsed) = acquire_unclassified(fixture, "P4.lower_to_lir") else {
        return;
    };
    let session = CompilationSession::host_default();
    let mut receipt = envelope(case, "P4.lower_to_lir");
    match CompilerPipeline::new(&session).lower_to_lir(parsed) {
        Err(CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited }) => {
            receipt["actual"] = json!("UsageLinearityAuditUnavailable");
            receipt["first_error_stage"] = json!("UsageLinearityAudit");
            receipt["EA_program_identity"] = byte_binding(effect_audited.program_identity_bytes());
            let equal = expected_effect_identity
                .as_ref()
                .map(|expected| expected.as_slice() == effect_audited.program_identity_bytes());
            if let Some(equal) = equal {
                assert!(equal);
            }
            receipt["P1_EA_identity_equal"] = json!(equal);
        }
        Err(error) => {
            receipt["actual"] = json!("Rejected");
            receipt["first_error_stage"] = json!(format!("{:?}", error.stage()));
            receipt["error_variant"] = json!(format!("{error:?}"));
        }
        Ok(_) => {
            receipt["actual"] = json!("LoweredUnexpectedly");
            emit(receipt);
            panic!("CC1 public control must preserve the existing UsageLinearity cutoff");
        }
    }
    emit(receipt);
}

fn worker(action: fn()) {
    std::thread::Builder::new()
        .name("cc1-serial-entrance-baselines".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(action)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn cc1_factory_source_context_first() {
    worker(|| {
        // The primary explicitly selects this exact test before every other baseline.
        production_pair(
            TextCase {
                id: "CC-1b-F",
                text: F,
                context: true,
            },
            "P3",
        );
        production_pair(
            TextCase {
                id: "CC-1b-F",
                text: F,
                context: false,
            },
            "P1.factory_no_context",
        );
    });
}

#[test]
fn cc1_textual_entrance_baselines() {
    worker(|| {
        let non_source = TextCase {
            id: "CC-1b-T",
            text: T,
            context: false,
        };
        let fixture = OwnedText::new(non_source);
        let p1 = production_effect(&fixture, "P1");
        t1(&fixture);
        t2(&fixture);
        lower_control(&fixture, p1);
        drop(fixture);
        for case in [
            TextCase {
                id: "CC-1b-S",
                text: T,
                context: true,
            },
            TextCase {
                id: "CC-1b-F+",
                text: F_PLUS,
                context: true,
            },
            TextCase {
                id: "CC-1b-F+",
                text: F_PLUS,
                context: false,
            },
            TextCase {
                id: "CC-1b-I",
                text: I,
                context: false,
            },
            TextCase {
                id: "CC-1b-I",
                text: I,
                context: true,
            },
            TextCase {
                id: "M1",
                text: M1,
                context: true,
            },
            TextCase {
                id: "M1",
                text: M1,
                context: false,
            },
            TextCase {
                id: "M2-record-only",
                text: M2,
                context: true,
            },
            TextCase {
                id: "M2-record-only",
                text: M2,
                context: false,
            },
        ] {
            let fixture = OwnedText::new(case);
            t1(&fixture);
            t2(&fixture);
        }
    });
}

// Exact raw helpers are ordinary cfg(test) fixture construction only. Neither
// these definitions nor any signature table is installed into a sealed source.
fn add_definition(
    module: &mut MonoCatModule,
    name: &str,
    kind: DefinitionKind,
    parameters: u16,
    root: MonoCatId,
) -> DefId {
    module.definitions.push(MonoCatDefinition {
        name: name.into(),
        kind,
        user_parameter_count: parameters,
        root,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    })
}

fn raw_current_fixture() -> (MonoCatModule, DefId, DefId) {
    // Existing H5 test-only builder is exposed to this sibling by the hook patch.
    super::tests::recursive_current_origin_fixture()
}

fn raw_double_curry(second: Option<bool>) -> (MonoCatModule, DefId, DefId) {
    let (mut module, owner, helper) = raw_current_fixture();
    let first = module.definitions[owner].root;
    module.graph.nodes[first] = MonoCatNode::CatCurry {
        func: helper,
        captures: smallvec![],
    };
    module.recursive_callable_sites[first] = true;
    if let Some(flag) = second {
        let second = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        module.node_semantic_signatures[second] = module.node_semantic_signatures[first];
        module.recursive_callable_sites[second] = flag;
        let root = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: first,
                right: second,
            },
            SourceAnchor::Synthetic,
        );
        let callable = module.callable_signatures.outputs_by_definition[owner].unwrap();
        let product = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![callable, callable]));
        let old_protocol = module.callable_signatures.by_definition[owner].unwrap();
        let old_signature = module
            .callable_signatures
            .semantic(old_protocol)
            .unwrap()
            .clone();
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: old_signature.domain,
            codomain: product,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(product);
        module.definitions[owner].root = root;
    }
    module.callable_topology = Some(build_topology(&module).unwrap());
    (module, owner, helper)
}

pub(super) fn raw_reference_fixture(twin: u8) -> (MonoCatModule, DefId, DefId, Option<DefId>) {
    let (mut module, initializer, helper) = raw_current_fixture();
    module.definitions[initializer].kind = DefinitionKind::GlobalInitializer;
    module.definitions[initializer].user_parameter_count = 0;
    module.callable_signatures.by_definition[initializer] = None;
    let callable = module.callable_signatures.outputs_by_definition[initializer].unwrap();
    let helper_protocol = module.callable_signatures.by_definition[helper].unwrap();
    let i64_object = module
        .callable_signatures
        .semantic(helper_protocol)
        .unwrap()
        .codomain;
    let owner = if twin == 1 {
        None
    } else {
        let target = if twin == 2 {
            let root = module
                .graph
                .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let target = add_definition(
                &mut module,
                "cc1.raw.plain",
                DefinitionKind::Function,
                1,
                root,
            );
            let protocol = module.callable_signatures.declare(CallableEntrySignature {
                domain: i64_object,
                codomain: i64_object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: module.callable_signatures.pure_effects,
            });
            module.callable_signatures.by_definition[target] = Some(protocol);
            module.callable_signatures.outputs_by_definition[target] = Some(i64_object);
            target
        } else {
            initializer
        };
        let reference = module.graph.add_node(
            MonoCatNode::CatConstant("cc1.raw.reference".into()),
            SourceAnchor::Synthetic,
        );
        let argument = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let fanout = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: reference,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: fanout,
            },
            SourceAnchor::Synthetic,
        );
        let owner = add_definition(
            &mut module,
            "cc1.raw.reference_owner",
            DefinitionKind::Function,
            1,
            root,
        );
        let target_callable = if twin == 2 {
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Callable(
                    module.callable_signatures.by_definition[target].unwrap(),
                ))
        } else {
            callable
        };
        module.static_definition_targets[reference] = Some(target);
        module.node_semantic_signatures[reference] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: target_callable,
        });
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                target_callable,
                i64_object
            ]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: i64_object,
        });
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        Some(owner)
    };
    module.callable_topology = Some(build_topology(&module).unwrap());
    assert_eq!(
        static_callable_target(&module, initializer).unwrap(),
        helper
    );
    (module, initializer, helper, owner)
}

#[test]
fn cc1_raw_construction_and_reference_baselines() {
    worker(|| {
        for (id, second) in [
            ("CC-1a-a", Some(false)),
            ("CC-1a-b", Some(true)),
            ("CC-1a-c", None),
        ] {
            let (module, _, helper) = raw_double_curry(second);
            let topology = module.callable_topology.as_ref().unwrap();
            assert!(
                !topology
                    .constructions()
                    .values()
                    .any(|c| c.kind == CallableConstructionKind::StaticDefinitionReference)
            );
            assert_eq!(
                topology
                    .constructions()
                    .values()
                    .filter(|c| c.helper_definition == helper
                        && c.kind == CallableConstructionKind::Curry)
                    .count(),
                if second.is_some() { 2 } else { 1 }
            );
            observe_i1(
                TextCase {
                    id,
                    text: "raw-builder:CC1-double-curry-v1",
                    context: false,
                },
                "T4.raw_publish_v4",
                &module,
            );
        }
        for (id, twin) in [
            ("CC-1b-R", 0),
            ("CC-1b-R-remove-reference", 1),
            ("CC-1b-R-retarget-plain", 2),
        ] {
            let (module, _, helper, _) = raw_reference_fixture(twin);
            let residual = module
                .callable_topology
                .as_ref()
                .unwrap()
                .constructions()
                .values()
                .filter(|c| {
                    c.kind == CallableConstructionKind::StaticDefinitionReference
                        && c.helper_definition == helper
                })
                .count();
            assert_eq!(residual, if twin == 0 { 1 } else { 0 });
            observe_i1(
                TextCase {
                    id,
                    text: "raw-builder:CC1-reference-v1",
                    context: false,
                },
                "T4.raw_publish_v4",
                &module,
            );
        }
    });
}
