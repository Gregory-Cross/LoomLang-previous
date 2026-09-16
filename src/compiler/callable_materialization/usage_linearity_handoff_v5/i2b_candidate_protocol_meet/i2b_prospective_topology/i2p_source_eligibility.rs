//! Ordinary-source census of the existing transaction-private V5
//! preparation boundary. This is neither a UsageAudit nor an I3 entry point.
//! The corpus was fixed before the first exploratory execution. Its observed
//! outcomes are now explicit current-boundary expectations, including the four
//! global-initializer admission failures. This does not accept that admission
//! gap as future V4/V5 compatibility or change any production authority.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use crate::compiler::pipeline::{EffectAuditPipelineError, EffectAuditPipelineStage};
use crate::compiler::semantic_signature;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::module::DefinitionKind;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, SourceIdentityError,
    independently_validate_module_source_authority,
};
use std::path::PathBuf;

struct SourceCase {
    name: &'static str,
    path: &'static str,
    text: &'static str,
    sha256: &'static str,
}

// The SHA labels describe the exact UTF-8 text below, not an authority digest.
// Comparing the full file bytes pins these inputs without adding a hash library.
const CORPUS: [SourceCase; 8] = [
    SourceCase {
        name: "textual_source_scalar",
        path: "tools/tests/semantic_boundary/textual_source_scalar.loom",
        text: "fn{main, {}, 42}\n",
        sha256: "ca8acd4a5f360dfca0ed287f9f909e665bb6d0d20d4a9915815ab1b77d6d2d9a",
    },
    SourceCase {
        name: "forward_call",
        path: "tests/fixtures/lir/forward_call.loom",
        text: "fn{main, {x},\n    forward_target{x, 2}}\n\nfn{forward_target, {a, b},\n    add{a, b}}\n",
        sha256: "3cd6a773f5e1e3db8a6a24d70b0c835bd8c64625e900b787f8e29b7d91f689eb",
    },
    SourceCase {
        name: "compose_order",
        path: "tests/fixtures/lir/compose_order.loom",
        text: "fn{compose_order, {x}, add{mul{x, 2}, 3}}\n",
        sha256: "a9ce1d1e0c88206c910ebf079a58a4c133561c433014210789c85f32fc285b30",
    },
    SourceCase {
        name: "make_adder",
        path: "tests/fixtures/lir/make_adder.loom",
        text: "fn{main, {x, y}, apply{make_adder{x}, y}}\nfn{apply, {f, arg}, f{arg}}\nfn{make_adder, {x}, fn{inner, {y}, add{x, y}}}\n",
        sha256: "cb011b660a53bbe676553af4aea12583a88a8161875ad5dbb9e4bab10768ff3e",
    },
    SourceCase {
        name: "identity",
        path: "tests/fixtures/lir/identity.loom",
        text: "fn{id, {x}, x}\n",
        sha256: "e9d18430a1a1ed74d0977b4ed9222dea795143302836ec6c27df764a8419df9d",
    },
    SourceCase {
        name: "concrete_identity",
        path: "tests/fixtures/foundation_source_boundary/concrete_identity.loom",
        text: "fn{id, {x}, x}\nid{42}\n",
        sha256: "b2167fc8dc8706b60bb6b3b869cd8d810911b736bb22057682e553d9fe18db30",
    },
    SourceCase {
        name: "compose_reversed",
        path: "tests/fixtures/foundation_source_boundary/compose_reversed.loom",
        text: "fn{compose_order, {x}, mul{add{x, 3}, 2}}\n",
        sha256: "809a2511225506f44e098eef567ed853f1d6f4b6c9e933acc2e82cb0f98294d8",
    },
    SourceCase {
        name: "malformed",
        path: "tests/fixtures/foundation_source_boundary/malformed.loom",
        text: "fn{broken, {x}, x}}\n",
        sha256: "f3c94baab864d135aef42f3367f364f7307788c753a87ce6d064b7455f1a121f",
    },
];

fn context() -> SourceCompilationIdentityContextV1 {
    // This is the existing production-source scalar diagnostic's manifest.
    // Each file is its own compilation, with identical context in both routes.
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}

fn pinned_path(case: &SourceCase) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(case.path);
    assert!(
        std::fs::read(&path).expect("fixed corpus file") == case.text.as_bytes(),
        "{}: fixed corpus bytes changed",
        case.name
    );
    println!(
        "I2PA_SOURCE case={} source={} sha256={} context_namespace=LoomRegression \
         context_entry=Main context_imports=0 context_fingerprint={:?} expectation_basis=first_exploratory_run",
        case.name,
        case.path,
        case.sha256,
        context().fingerprint()
    );
    path
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BeforePreparation {
    Parse,
    SourceIdentityUnsupportedRoot,
    UnconstrainedSemanticIdentity,
}

// No catch-all linker error is treated as a successful negative test. In
// particular, missing files, authority corruption, and unrelated parse errors
// fail, instead of silently shrinking this corpus.
fn source_rejection(case: &SourceCase, path: &str, error: &anyhow::Error) -> BeforePreparation {
    assert!(error.downcast_ref::<EffectAuditPipelineError>().is_none());
    match case.name {
        "malformed" => {
            let canonical = std::fs::canonicalize(path).unwrap();
            assert_eq!(
                error.to_string(),
                format!("Failed to parse {} (1 error(s))", canonical.display())
            );
            BeforePreparation::Parse
        }
        "concrete_identity" => {
            assert!(
                matches!(
                    error.downcast_ref::<SourceIdentityError>(),
                    Some(SourceIdentityError::UnsupportedSourceRoot)
                ),
                "wrong concrete-identity source-authority rejection: {error:#}"
            );
            BeforePreparation::SourceIdentityUnsupportedRoot
        }
        _ => panic!(
            "{}: unexpected pre-typing source failure: {error:#}",
            case.name
        ),
    }
}

fn assert_unconstrained_identity(detail: &str) {
    let variables = detail
        .strip_prefix(concat!(
            "cannot derive an exact semantic type for output of 'id': ",
            "Callable { domain: Variable("
        ))
        .unwrap_or_else(|| panic!("wrong unconstrained identity error: {detail}"));
    let (domain, codomain) = variables.split_once("), codomain: Variable(").unwrap();
    let codomain = codomain.strip_suffix(") }").unwrap();
    assert!(domain.parse::<usize>().is_ok());
    assert_eq!(domain, codomain);
}

#[derive(Debug)]
enum V4Observation {
    Accepted,
    BeforeAudit(BeforePreparation),
    AuditRejected(EffectAuditPipelineStage),
}

fn audit_v4(case: &SourceCase, path: &str) -> V4Observation {
    match Linker::new().link_effect_audited_with_source_identity(path, context()) {
        Ok(audit) => {
            assert!(!audit.program_identity_bytes().is_empty());
            assert!(!audit.evidence_manifest_bytes().is_empty());
            let counts = audit.readiness_counts();
            assert_eq!(counts[4], audit.completed_component_count());
            assert_eq!(counts[5], audit.definition_binding_count());
            assert_eq!(counts[6], audit.definition_binding_count());
            assert_eq!(counts[7], audit.final_record_count());
            assert_eq!(counts[11], audit.aggregate_work());
            println!(
                "I2PA_SOURCE_V4 case={} outcome=Accepted program_bytes={} manifest_bytes={} \
                 components={} definitions={} final_records={} readiness={:?} aggregate_work={}",
                case.name,
                audit.program_identity_bytes().len(),
                audit.evidence_manifest_bytes().len(),
                audit.completed_component_count(),
                audit.definition_binding_count(),
                audit.final_record_count(),
                counts,
                audit.aggregate_work()
            );
            V4Observation::Accepted
        }
        Err(error) => {
            if let Some(audit_error) = error.downcast_ref::<EffectAuditPipelineError>() {
                if case.name == "identity" {
                    assert_eq!(
                        audit_error.stage(),
                        EffectAuditPipelineStage::SemanticSignatureDerivation
                    );
                    let diagnostic = audit_error.to_string();
                    assert_unconstrained_identity(
                        diagnostic
                            .strip_prefix(
                                "effect-audit pipeline failed during SemanticSignatureDerivation: ",
                            )
                            .unwrap(),
                    );
                }
                println!(
                    "I2PA_SOURCE_V4 case={} outcome=AuditRejected stage={:?} detail={audit_error} counters=unavailable",
                    case.name,
                    audit_error.stage()
                );
                V4Observation::AuditRejected(audit_error.stage())
            } else {
                let reason = source_rejection(case, path, &error);
                println!(
                    "I2PA_SOURCE_V4 case={} outcome=BeforeAudit reason={reason:?} counters=not_started",
                    case.name
                );
                V4Observation::BeforeAudit(reason)
            }
        }
    }
}

fn typed_source(
    case: &SourceCase,
    path: &str,
) -> Result<SemanticallyTypedMonoCatProgram, BeforePreparation> {
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path, context())
        .map_err(|error| source_rejection(case, path, &error))?;
    assert_source_context(parsed.module());
    let erased = EvidenceErasedMonoCatProgram::validate(parsed).unwrap_or_else(|error| {
        panic!(
            "{}: unexpected evidence-validation failure: {error}",
            case.name
        )
    });
    let typed = match semantic_signature::derive(erased) {
        Ok(typed) => typed,
        Err(error) => {
            assert_eq!(
                case.name, "identity",
                "unexpected semantic failure: {error:#}"
            );
            assert_unconstrained_identity(&error.to_string());
            return Err(BeforePreparation::UnconstrainedSemanticIdentity);
        }
    };
    assert_source_context(typed.module());
    assert!(typed.module().callable_topology.is_none());
    Ok(typed)
}

fn assert_source_context(module: &MonoCatModule) {
    assert!(module.has_source_declaration_authority());
    // Structural equality, not digest-only comparison or a formatted payload.
    assert!(module.source_identity_context.as_ref() == Some(&context()));
    independently_validate_module_source_authority(module).unwrap();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreparationObservation {
    Before(BeforePreparation),
    Eligible,
    EligibilityBlocked,
    FrozenSourceRejected,
    MissingInitializerDefinitionProtocol {
        definition: DefId,
    },
    ResourceRejected {
        stage: I2paFailureStageV1,
        layer: &'static str,
        resource: &'static str,
        limit: usize,
    },
}

fn assert_missing_initializer_definition_protocol(
    case: &SourceCase,
    module: &MonoCatModule,
    definition: DefId,
) {
    let expected_name = match case.name {
        "compose_order" | "compose_reversed" => "compose_order",
        "forward_call" | "make_adder" => "main",
        _ => panic!(
            "{}: missing definition protocol outside the four fixed cases",
            case.name
        ),
    };
    // DefId is a local diagnostic coordinate, not source identity. Pin both it
    // and the preserved named declaration instead of accepting any def0 error.
    assert_eq!(definition, DefId::from_u32(0));
    let data = module
        .definitions
        .get(definition)
        .expect("reported definition exists");
    assert_eq!(data.name, expected_name);
    assert_eq!(data.kind, DefinitionKind::GlobalInitializer);
    assert!(
        data.signature.is_some(),
        "initializer retains its concrete morphism signature"
    );
    assert!(
        module
            .source_definition_authority_required
            .contains(&definition)
    );
    let origin = module
        .source_definition_origins
        .get(definition)
        .and_then(Option::as_ref)
        .expect("named source/executable origin is preserved");
    assert_eq!(origin.bound().source().exact_name(), expected_name);
    assert!(
        module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|entry| *entry)
            .is_none()
    );

    // Producer/consumer trace: monomorphization marks a Curry root as a global
    // initializer. Semantic typing deliberately gives it a callable *output*,
    // but no definition-entry protocol (only Function/Closure get those).
    // Private I1 protocol relations nevertheless require a definition protocol
    // for every owner before eligibility classification. Do not fill the gap
    // from the output/helper protocol: those are different authority roles.
    let helper = match module.graph.get_node(data.root) {
        Some(MonoCatNode::CatCurry { func, .. }) => *func,
        other => panic!(
            "{}: expected source initializer Curry root, got {other:?}",
            case.name
        ),
    };
    assert_ne!(helper, definition);
    assert_eq!(module.definitions[helper].kind, DefinitionKind::Closure);
    let helper_protocol = module
        .callable_signatures
        .by_definition
        .get(helper)
        .and_then(|entry| *entry)
        .expect("generated closure retains its own entry protocol");
    module
        .callable_signatures
        .semantic(helper_protocol)
        .unwrap();
    let output = module
        .callable_signatures
        .outputs_by_definition
        .get(definition)
        .and_then(|entry| *entry)
        .expect("initializer retains its semantic output");
    assert!(matches!(
        module.callable_signatures.objects.get(output),
        Some(SemanticObject::Callable(protocol)) if *protocol == helper_protocol
    ));
    println!(
        "I2PA_SOURCE_MISSING_PROTOCOL case={} source={} definition={definition:?} name={expected_name} \
         kind=GlobalInitializer definition_protocol=None root={:?} helper={helper:?} \
         helper_protocol={helper_protocol:?} output={output:?} declaration_fingerprint={:?} \
         executable_fingerprint={:?} source_admission_gap=true",
        case.name,
        case.path,
        data.root,
        origin.source_declaration().fingerprint(),
        origin.executable().fingerprint()
    );
}

// Stable identity fingerprints are log labels only. The blocker checks below
// validate complete identities and reconstruct semantic membership from core.
fn identity_label(identity: &StableCanonicalIdentityV1) -> String {
    format!("{:?}/{}", identity.digest, identity.bytes.len())
}

// Selected root envelopes intentionally hide their leaf representation. This
// byte fingerprint is only a compact diagnostic label; validation remains the
// authority and is performed before every use below.
fn diagnostic_identity_label(identity: &[u8]) -> String {
    let fingerprint = identity.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    format!("diagnostic-fnv1a64={fingerprint:016x}/{}", identity.len())
}

fn blocker_identity_label(identity: &TopologyBlockerIdentityV1) -> String {
    identity
        .validate_observed(&AuthorityObservationV1::disabled())
        .unwrap();
    match identity {
        TopologyBlockerIdentityV1::Invocation(value) => {
            format!("Invocation/{}", identity_label(&value.0))
        }
        TopologyBlockerIdentityV1::Initializer(value) => format!(
            "Initializer/{}",
            diagnostic_identity_label(value.canonical_bytes())
        ),
    }
}

fn report_blocker(case: &SourceCase, index: usize, blocker: &CallableTopologyBlockerV1) {
    macro_rules! fields {
        ($kind:literal, $identity:ident; $($name:ident),+ $(,)?) => {{
            $( $name.validate().unwrap(); )+
            let mut fields = vec![$( (stringify!($name), identity_label(&$name.0)) ),+];
            fields.push(("identity", blocker_identity_label($identity)));
            println!("I2PA_SOURCE_BLOCKER case={} index={index} kind={} fields={fields:?}", case.name, $kind);
        }};
    }
    match blocker {
        CallableTopologyBlockerV1::InitializerUnavailable {
            stage,
            outcome,
            identity,
        } => {
            outcome
                .validate_observed(&AuthorityObservationV1::disabled())
                .unwrap();
            let fields = [
                ("stage", format!("{stage:?}")),
                ("outcome", identity_label(&outcome.0)),
                ("identity", blocker_identity_label(identity)),
            ];
            println!(
                "I2PA_SOURCE_BLOCKER case={} index={index} kind=InitializerUnavailable fields={fields:?}",
                case.name
            );
        }
        CallableTopologyBlockerV1::ClosedUseNoCommonProtocol {
            use_site,
            no_common,
            identity,
        } => fields!("ClosedUseNoCommonProtocol", identity; use_site, no_common),
        CallableTopologyBlockerV1::UnsupportedClosedUseRequirement {
            use_site,
            requirement,
            identity,
        } => fields!(
            "UnsupportedClosedUseRequirement",
            identity;
            use_site,
            requirement
        ),
        CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
            dependency,
            relation,
            identity,
        } => fields!(
            "OpenAdmissionAuthorityMissing",
            identity;
            dependency,
            relation
        ),
        CallableTopologyBlockerV1::UnsupportedCallableConstruction {
            requirement,
            identity,
        } => fields!("UnsupportedCallableConstruction", identity; requirement),
        CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable {
            occurrence,
            outcome,
            identity,
        } => fields!(
            "DirectCallUsageRuleUnavailable",
            identity;
            occurrence,
            outcome
        ),
        CallableTopologyBlockerV1::UnsupportedDirectCallRequirement {
            occurrence,
            outcome,
            identity,
        } => fields!(
            "UnsupportedDirectCallRequirement",
            identity;
            occurrence,
            outcome
        ),
    }
}

fn materialization_resource(error: &CallableMaterializationError) -> Option<(&'static str, usize)> {
    macro_rules! budgets {
        ($($variant:ident),+ $(,)?) => {
            match error {
                $(CallableMaterializationError::$variant { budget } => Some((stringify!($variant), *budget)),)+
                _ => None,
            }
        };
    }
    budgets!(
        CanonicalTopologyBudgetExceeded,
        CallableOccurrenceBudgetExceeded,
        CallableStructuralPathBudgetExceeded,
        CallableTraversalWorkBudgetExceeded,
        CandidateFlowCoordinateBudgetExceeded,
        CandidateFlowWorkBudgetExceeded,
        CandidateFlowDepthExceeded,
        CandidateSetBudgetExceeded,
        CandidateMembershipBudgetExceeded,
        CandidateUnionBudgetExceeded,
        CandidateEdgeBudgetExceeded,
        SccVertexBudgetExceeded,
        SccEdgeBudgetExceeded,
        IdentityDefinitionBudgetExceeded,
        IdentityWorkBudgetExceeded,
        SemanticShapeDepthExceeded,
        SemanticShapeWorkBudgetExceeded,
        CaptureFlowWorkBudgetExceeded,
        SemanticFlowInferenceDepthExceeded,
        SemanticFlowInferenceWorkBudgetExceeded,
    )
}

fn resource(error: &I2paErrorV1) -> Option<(&'static str, &'static str, usize)> {
    match error {
        I2paErrorV1::ResourceLimitExceeded { resource, limit } => Some(("I2PA", resource, *limit)),
        I2paErrorV1::SourceAuthority(I1Error::ResourceLimitExceeded { resource, limit }) => {
            Some(("I1", resource, *limit))
        }
        I2paErrorV1::SourceAuthority(I1Error::SemanticDepthExceeded(limit)) => {
            Some(("I1", "SemanticDepthExceeded", *limit))
        }
        I2paErrorV1::ProspectiveTopology(I2bDTopologyError::ResourceLimitExceeded {
            resource,
            limit,
        }) => Some(("I2B-D", resource, *limit)),
        I2paErrorV1::ProspectiveTopology(I2bDTopologyError::Identity(
            I1Error::ResourceLimitExceeded { resource, limit },
        )) => Some(("I2B-D/I1", resource, *limit)),
        I2paErrorV1::ProspectiveTopology(I2bDTopologyError::Identity(
            I1Error::SemanticDepthExceeded(limit),
        )) => Some(("I2B-D/I1", "SemanticDepthExceeded", *limit)),
        I2paErrorV1::CallableMaterialization(error) => materialization_resource(error)
            .map(|(resource, limit)| ("CallableMaterialization", resource, limit)),
        _ => None,
    }
}

fn inspect_preparation(
    case: &SourceCase,
    source: SemanticallyTypedMonoCatProgram,
    deny_source_records: bool,
) -> PreparationObservation {
    inspect_preparation_selected(case, source, deny_source_records, false)
}

fn inspect_preparation_selected(
    case: &SourceCase,
    source: SemanticallyTypedMonoCatProgram,
    deny_source_records: bool,
    observe_reservation: bool,
) -> PreparationObservation {
    // A clone is solely an immutable preservation oracle, never replacement
    // source authority. The ordinary linked/typed source is consumed by new().
    let before = source.clone();
    let terminal = Rc::new(RefCell::new(None));
    let mut session = PrivateI2paConstructionSessionV1::new(source);
    assert!(matches!(
        session.source_mode,
        PrivateI2paSourceModeV1::Production
    ));
    assert!(session.injected_failure.is_none());
    if deny_source_records {
        session.limits.source_records = 0;
    }
    let limits = session.limits;
    session.terminal = Some(Rc::clone(&terminal));
    let options = dimension_acquisition::complete::Options::default();
    let trace = Rc::clone(&options.trace);
    let expected_reservation = observe_reservation.then(|| {
        dimension_acquisition::complete::export_oracle_before_prepare(
            session.source.module(),
            &session.source_mode,
        )
    });
    if observe_reservation {
        session.reservation_observation = Some(Rc::clone(&trace));
    }
    // Observation is not an opt-in route. The ordinary new() session has no
    // reservation override, yet must consume the checked default policy.
    assert!(session.reservation.is_none());
    let result = session.prepare();
    let snapshot = *terminal.borrow();
    if observe_reservation {
        let trace = trace.borrow();
        println!(
            "EI25_SOURCE case={} trace={trace:?} limits={limits:?} terminal={snapshot:?}",
            case.name
        );
        assert!(
            trace.checked,
            "{}: candidate acquisition incomplete",
            case.name
        );
        assert_eq!(trace.authorizer_operand, trace.computed);
        assert_eq!(trace.authorizer_operand, expected_reservation);
        assert!(
            trace.protected_entered,
            "{}: protected source construction not reached",
            case.name
        );
    }
    println!(
        "I2PA_SOURCE_COUNTERS case={} denial_control={deny_source_records} limits={limits:?} terminal={snapshot:?}",
        case.name
    );
    match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            if observe_reservation {
                let trace = trace.borrow();
                assert_eq!(
                    trace.derive_profile,
                    Some(dimension_acquisition::complete::SelectedProfile::Baseline(
                        dimension_acquisition::complete::Baseline::default()
                    ))
                );
                assert_eq!(trace.post_d_operand, expected_reservation);
                assert!(
                    trace.frozen_inputs_derived
                        && trace.frozen_inputs_validated
                        && trace.prospective_derived
                );
                if case.name == "textual_source_scalar" {
                    assert_eq!(trace.authorizer_operand, Some(231));
                }
            }
            assert!(
                !deny_source_records,
                "zero source-record admission published preparation"
            );
            assert!(semantic_authority_preserved_for_test(
                &before,
                &prepared.source
            ));
            assert_source_context(prepared.source.module());
            assert!(prepared.source.module().callable_topology.is_none());
            prepared.eligible.identity.validate().unwrap();
            prepared
                .eligible
                .eligibility_profile
                .identity
                .validate()
                .unwrap();
            assert!(prepared.exact_witness.source_identity == prepared.eligible.identity);
            assert!(prepared.binding.exact_source == prepared.exact_witness.identity);
            assert!(prepared.binding.behavior == prepared.behavior_witness.identity);
            let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
            independently_validate_blocker_semantics(&prepared.eligible.core, None, &mut budget)
                .unwrap();
            let readiness = prepared.adjuncts.readiness.counters;
            assert!(readiness.source_records > 0);
            assert!(readiness.aggregate_work > 0);
            assert_eq!(snapshot, Some(readiness));
            println!(
                "I2PA_SOURCE_PREPARE case={} outcome=Eligible readiness={readiness:?} source_preserved=true topology_published=false committed=false identity={}",
                case.name,
                diagnostic_identity_label(prepared.eligible.identity.canonical_bytes())
            );
            // Drop the transaction-private preparation without calling commit.
            PreparationObservation::Eligible
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            assert!(semantic_authority_preserved_for_test(
                &before,
                &failure.source
            ));
            assert_source_context(failure.source.module());
            assert!(failure.source.module().callable_topology.is_none());
            println!(
                "I2PA_SOURCE_REJECTION case={} stage={:?} error={:?} source_preserved=true topology_published=false committed=false",
                case.name, failure.stage, failure.error
            );
            if let Some((layer, resource, limit)) = resource(&failure.error) {
                assert!(
                    failure.blocked.is_none(),
                    "resource denial acquired a blocked authority"
                );
                if deny_source_records {
                    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
                    assert_eq!(
                        (layer, resource, limit),
                        ("I2PA", "I2-P-A source records", 0)
                    );
                    assert_eq!(snapshot.expect("denial meter snapshot").source_records, 0);
                }
                return PreparationObservation::ResourceRejected {
                    stage: failure.stage,
                    layer,
                    resource,
                    limit,
                };
            }
            assert!(
                !deny_source_records,
                "denial control was not resource rejection"
            );
            match (&failure.error, failure.blocked.as_ref()) {
                (
                    I2paErrorV1::SourceAuthority(I1Error::MissingDefinitionProtocol(definition)),
                    None,
                ) => {
                    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
                    assert!(snapshot.is_some());
                    assert_missing_initializer_definition_protocol(
                        case,
                        failure.source.module(),
                        *definition,
                    );
                    println!(
                        "I2PA_SOURCE_PREPARE case={} outcome=MissingInitializerDefinitionProtocol \
                         stage={:?} error=SourceAuthority(MissingDefinitionProtocol({definition:?})) \
                         eligibility_reached=false resource_rejection=false blocked_authority=false",
                        case.name, failure.stage
                    );
                    PreparationObservation::MissingInitializerDefinitionProtocol {
                        definition: *definition,
                    }
                }
                (I2paErrorV1::BlockedSource, Some(blocked)) => {
                    assert_eq!(failure.stage, I2paFailureStageV1::EligibilityValidation);
                    assert!(!blocked.blockers.is_empty());
                    assert!(snapshot.is_some());
                    blocked.identity.validate().unwrap();
                    blocked.eligibility_profile.identity.validate().unwrap();
                    assert!(
                        blocked
                            .blockers
                            .windows(2)
                            .all(|pair| pair[0].identity().canonical_bytes()
                                < pair[1].identity().canonical_bytes())
                    );
                    let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
                    independently_validate_blocker_semantics(
                        &blocked.core,
                        Some(&blocked.blockers),
                        &mut budget,
                    )
                    .unwrap();
                    for (index, blocker) in blocked.blockers.iter().enumerate() {
                        report_blocker(case, index, blocker);
                    }
                    let profile = &blocked.eligibility_profile;
                    println!(
                        "I2PA_SOURCE_PREPARE case={} outcome=EligibilityBlocked blockers={} policy_version={} blocker_profile_version={} policy_flags={:?} blocked_identity={} profile_identity={}",
                        case.name,
                        blocked.blockers.len(),
                        profile.policy_version,
                        profile.blocker_profile_version,
                        [
                            profile.block_rule_unavailable,
                            profile.block_no_common,
                            profile.block_unsupported,
                            profile.block_unadmitted_open
                        ],
                        diagnostic_identity_label(blocked.identity.canonical_bytes()),
                        identity_label(&profile.identity.0)
                    );
                    PreparationObservation::EligibilityBlocked
                }
                // These are explicit existing source-boundary error variants,
                // not eligibility. Invariant/corruption/counter-overflow errors
                // deliberately fall through to a failing test.
                (I2paErrorV1::FrozenSourceFailure, None)
                | (I2paErrorV1::SourceAuthority(I1Error::InvalidProductionSourceAuthority), None)
                | (I2paErrorV1::SourceAuthority(I1Error::MissingSourceOwnerAuthority(_)), None)
                | (I2paErrorV1::SourceAuthority(I1Error::MissingGeneratedOwnerOrigin(_)), None)
                | (I2paErrorV1::SourceAuthority(I1Error::UnsupportedSemanticEffect), None)
                | (I2paErrorV1::SourceAuthority(I1Error::UnsupportedCaptureMode), None)
                | (
                    I2paErrorV1::ProspectiveTopology(
                        I2bDTopologyError::IncompleteCurrentClosureAuthority,
                    ),
                    None,
                )
                | (
                    I2paErrorV1::ProspectiveTopology(
                        I2bDTopologyError::UnsupportedMatchingSemanticsVersion(_),
                    ),
                    None,
                ) => {
                    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
                    assert!(snapshot.is_some());
                    PreparationObservation::FrozenSourceRejected
                }
                _ => panic!(
                    "{}: unexpected private preparation invariant failure at {:?}: {:?}",
                    case.name, failure.stage, failure.error
                ),
            }
        }
    }
}

fn classify(index: usize) {
    let case = &CORPUS[index];
    let path = pinned_path(case);
    let path = path.to_str().unwrap();
    // Neither result gates execution of the other route.
    let v4 = audit_v4(case, path);
    let v5 = match typed_source(case, path) {
        Ok(source) => inspect_preparation(case, source, false),
        Err(reason) => {
            println!(
                "I2PA_SOURCE_PREPARE case={} outcome=BeforePreparation reason={reason:?} counters=not_started committed=false",
                case.name
            );
            PreparationObservation::Before(reason)
        }
    };
    match case.name {
        "textual_source_scalar" => {
            assert!(matches!(v4, V4Observation::Accepted));
            assert_eq!(v5, PreparationObservation::Eligible);
        }
        "compose_order" | "compose_reversed" | "forward_call" | "make_adder" => {
            assert!(matches!(v4, V4Observation::Accepted));
            assert_eq!(
                v5,
                PreparationObservation::MissingInitializerDefinitionProtocol {
                    definition: DefId::from_u32(0),
                }
            );
        }
        "identity" => {
            assert!(matches!(
                v4,
                V4Observation::AuditRejected(EffectAuditPipelineStage::SemanticSignatureDerivation)
            ));
            assert_eq!(
                v5,
                PreparationObservation::Before(BeforePreparation::UnconstrainedSemanticIdentity)
            );
        }
        "concrete_identity" | "malformed" => {
            let expected = if case.name == "malformed" {
                BeforePreparation::Parse
            } else {
                BeforePreparation::SourceIdentityUnsupportedRoot
            };
            assert!(matches!(v4, V4Observation::BeforeAudit(reason) if reason == expected));
            assert_eq!(v5, PreparationObservation::Before(expected));
        }
        _ => panic!("unexpected corpus member: {}", case.name),
    }
    println!(
        "I2PA_SOURCE_COMPARISON case={} v4={v4:?} private_v5={v5:?} \
         current_outcome_asserted=true expectation_basis=first_exploratory_run usage_audit_proven=false",
        case.name
    );
}

// EI25 reuses the selected source bytes and typed ingress, without making a
// second V4 audit part of reservation cost or resolving initializer authority.
fn classify_successor(index: usize) {
    let case = &CORPUS[index];
    let path = pinned_path(case);
    let result = match typed_source(case, path.to_str().unwrap()) {
        Ok(source) => inspect_preparation_selected(case, source, false, true),
        Err(reason) => PreparationObservation::Before(reason),
    };
    let expected = match case.name {
        "textual_source_scalar" => PreparationObservation::Eligible,
        "compose_order" | "compose_reversed" | "forward_call" | "make_adder" => {
            PreparationObservation::MissingInitializerDefinitionProtocol {
                definition: DefId::from_u32(0),
            }
        }
        "identity" => {
            PreparationObservation::Before(BeforePreparation::UnconstrainedSemanticIdentity)
        }
        "concrete_identity" => {
            PreparationObservation::Before(BeforePreparation::SourceIdentityUnsupportedRoot)
        }
        "malformed" => PreparationObservation::Before(BeforePreparation::Parse),
        _ => panic!("unselected source"),
    };
    assert_eq!(result, expected, "{}", case.name);
    println!(
        "EI25_SOURCE_OUTCOME case={} result={result:?} unresolved_cases_preserved=true",
        case.name
    );
}

macro_rules! successor_corpus_test {
    ($name:ident, $index:expr) => {
        #[test]
        fn $name() {
            classify_successor($index);
        }
    };
}
successor_corpus_test!(i2pa_complete_source_scalar, 0);
successor_corpus_test!(i2pa_complete_source_forward_call, 1);
successor_corpus_test!(i2pa_complete_source_compose_order, 2);
successor_corpus_test!(i2pa_complete_source_make_adder, 3);
successor_corpus_test!(i2pa_complete_source_identity, 4);
successor_corpus_test!(i2pa_complete_source_concrete_identity, 5);
successor_corpus_test!(i2pa_complete_source_compose_reversed, 6);
successor_corpus_test!(i2pa_complete_source_malformed, 7);

#[test]
fn i2pa_complete_ordinary_entry_zero_scratch_stops_before_authorization() {
    let case = &CORPUS[0];
    let path = pinned_path(case);
    let source = typed_source(case, path.to_str().unwrap()).unwrap();
    let before = source.clone();
    let mut session = PrivateI2paConstructionSessionV1::new(source);
    assert!(matches!(
        session.source_mode,
        PrivateI2paSourceModeV1::Production
    ));
    assert!(session.reservation.is_none());
    let options = dimension_acquisition::complete::Options {
        scratch_bytes: 0,
        ..Default::default()
    };
    let trace = Rc::clone(&options.trace);
    let terminal = Rc::new(RefCell::new(None));
    session.terminal = Some(Rc::clone(&terminal));
    // Only the allowance changes. This control decorates the same ordinary
    // acquisition; it does not select an experimental or legacy branch.
    session.reservation = Some(options);
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("zero preparatory payload allowance published preparation");
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "EI25 preparatory scalar storage",
            limit: 0,
        }
    );
    assert!(failure.blocked.is_none());
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert_source_context(failure.source.module());
    assert!(failure.source.module().callable_topology.is_none());
    let counters = terminal
        .borrow()
        .expect("same transaction retains prior charges");
    assert!(counters.reconstruction_work > 0);
    assert!(counters.aggregate_work > 0);
    let trace = trace.borrow();
    assert_eq!(trace.computed, None);
    assert!(!trace.checked);
    assert_eq!(trace.authorizer_operand, None);
    assert!(!trace.protected_entered);
    assert!(
        !trace.frozen_inputs_derived
            && !trace.frozen_inputs_validated
            && !trace.prospective_derived
    );
    assert_eq!(trace.derive_profile, None);
    assert_eq!(trace.post_d_operand, None);
    println!(
        "EI33_ZERO_SCRATCH same_default_route=true trace={trace:?} retained_counters={counters:?} source_and_topology_restored=true"
    );
}

// Separate test names ensure that an invariant failure in one member cannot
// prevent the test runner from inspecting the other preselected members.
macro_rules! corpus_test {
    ($name:ident, $index:expr) => {
        #[test]
        fn $name() {
            classify($index);
        }
    };
}
corpus_test!(i2pa_source_eligibility_textual_source_scalar, 0);
corpus_test!(i2pa_source_eligibility_forward_call, 1);
corpus_test!(i2pa_source_eligibility_compose_order, 2);
corpus_test!(i2pa_source_eligibility_make_adder, 3);
corpus_test!(i2pa_source_eligibility_unconstrained_identity, 4);
corpus_test!(i2pa_source_eligibility_concrete_identity, 5);
corpus_test!(i2pa_source_eligibility_compose_reversed, 6);
corpus_test!(i2pa_source_eligibility_malformed, 7);

#[derive(Debug, PartialEq, Eq)]
enum EntrySourceLaterObservation {
    Prepared,
    Rejected {
        stage: I2paFailureStageV1,
        error: String,
        blocked: bool,
    },
}

fn observe_entry_source_after_typing(
    case: &SourceCase,
    source: SemanticallyTypedMonoCatProgram,
    injected_failure: Option<I2paFailureStageV1>,
) -> EntrySourceLaterObservation {
    let before = source.clone();
    let mut session = PrivateI2paConstructionSessionV1::entry(source);
    assert!(matches!(
        session.source_mode,
        PrivateI2paSourceModeV1::Production
    ));
    assert_eq!(
        session.derivation_profile,
        dimension_acquisition::complete::SelectedProfile::entry()
    );
    assert_eq!(session.limits, I2paLimitsV1::default());
    assert!(session.reservation.is_none());
    assert_eq!(
        dimension_acquisition::complete::Options::default().scratch_bytes,
        8 * 1024 * 1024
    );

    let trace = Rc::new(RefCell::new(
        dimension_acquisition::complete::Trace::default(),
    ));
    let terminal = Rc::new(RefCell::new(None));
    session.reservation_observation = Some(Rc::clone(&trace));
    session.terminal = Some(Rc::clone(&terminal));
    session.injected_failure = injected_failure;
    println!(
        "EI35_ENTRY_SOURCE_STAGE case={} stage=selected profile={:?} limits={:?} scratch_bytes={} override=false",
        case.name,
        session.derivation_profile,
        session.limits,
        8 * 1024 * 1024
    );

    let result = session.prepare();
    let observation = match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            assert!(semantic_authority_preserved_for_test(
                &before,
                &prepared.source
            ));
            assert_source_context(prepared.source.module());
            assert!(prepared.source.module().callable_topology.is_none());
            for mode in [
                prepared.eligible.core.identity.mode(),
                prepared.eligible.identity.mode(),
                prepared.exact_witness.source_identity.mode(),
                prepared.exact_witness.identity.mode(),
                prepared.binding.identity.mode(),
                prepared.adjuncts.reconstruction.source.mode(),
                prepared.adjuncts.reconstruction.exact.mode(),
                prepared.adjuncts.reconstruction.binding.mode(),
                prepared
                    .adjuncts
                    .reconstruction
                    .frozen_reconstruction
                    .mode(),
                prepared.adjuncts.reconstruction.frozen_v4.mode(),
                prepared.adjuncts.reconstruction.identity.mode(),
            ] {
                assert_eq!(mode, EntryDerivationModeV1::EntryV1);
            }
            assert_eq!(
                prepared
                    .eligible
                    .eligibility_profile
                    .blocker_profile_version,
                2
            );
            println!(
                "EI35_ENTRY_SOURCE_STAGE case={} stage=prepared readiness={:?} entry_modes_valid=true source_restored=true",
                case.name, prepared.adjuncts.readiness.counters
            );
            EntrySourceLaterObservation::Prepared
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            assert!(semantic_authority_preserved_for_test(
                &before,
                &failure.source
            ));
            assert_source_context(failure.source.module());
            assert!(failure.source.module().callable_topology.is_none());
            if let Some(blocked) = &failure.blocked {
                assert_eq!(blocked.core.identity.mode(), EntryDerivationModeV1::EntryV1);
                assert_eq!(blocked.identity.mode(), EntryDerivationModeV1::EntryV1);
                assert_eq!(
                    blocked.reconstruction.witness.identity.mode(),
                    EntryDerivationModeV1::EntryV1
                );
                assert_eq!(
                    blocked.v4_correspondence.identity.mode(),
                    EntryDerivationModeV1::EntryV1
                );
                assert_eq!(blocked.eligibility_profile.blocker_profile_version, 2);
            }
            let observation = EntrySourceLaterObservation::Rejected {
                stage: failure.stage,
                error: format!("{:?}", failure.error),
                blocked: failure.blocked.is_some(),
            };
            println!(
                "EI35_ENTRY_SOURCE_STAGE case={} stage=rejected observation={observation:?} source_restored=true",
                case.name
            );
            observation
        }
    };
    let trace = trace.borrow();
    if let Some(profile) = &trace.derive_profile {
        assert_eq!(
            profile,
            &dimension_acquisition::complete::SelectedProfile::entry()
        );
    }
    println!(
        "EI35_ENTRY_SOURCE_STAGE case={} stage=terminal trace={trace:?} terminal={:?} observation={observation:?}",
        case.name,
        *terminal.borrow()
    );
    observation
}

// These are observed private-entry boundaries, not eligibility waivers or a
// capacity acceptance. The two ordinary-origin failures are independently
// localized by the closure-body flow regression below.
#[test]
fn i2pa_entry_source_fixed_corpus_review_control() {
    const REVIEW_ORDER: [usize; 8] = [2, 1, 3, 6, 0, 4, 5, 7];
    assert_eq!(
        REVIEW_ORDER.map(|index| CORPUS[index].name),
        [
            "compose_order",
            "forward_call",
            "make_adder",
            "compose_reversed",
            "textual_source_scalar",
            "identity",
            "concrete_identity",
            "malformed",
        ]
    );

    let mut observations = Vec::new();
    for index in REVIEW_ORDER {
        let case = &CORPUS[index];
        let path = pinned_path(case);
        let path = path.to_str().unwrap();
        match (case.name, typed_source(case, path)) {
            ("identity", Err(reason)) => {
                assert_eq!(reason, BeforePreparation::UnconstrainedSemanticIdentity)
            }
            ("concrete_identity", Err(reason)) => {
                assert_eq!(reason, BeforePreparation::SourceIdentityUnsupportedRoot)
            }
            ("malformed", Err(reason)) => {
                assert_eq!(reason, BeforePreparation::Parse)
            }
            ("identity" | "concrete_identity" | "malformed", Ok(_)) => {
                panic!(
                    "{} unexpectedly crossed its exact pretyping boundary",
                    case.name
                )
            }
            (_, Err(reason)) => panic!(
                "{} unexpectedly failed before Entry preparation: {reason:?}",
                case.name
            ),
            (_, Ok(source)) => {
                println!(
                    "EI35_ENTRY_SOURCE_STAGE case={} stage=pretyping outcome=Accepted",
                    case.name
                );
                observations.push((
                    case.name,
                    observe_entry_source_after_typing(case, source, None),
                ));
            }
        }
    }
    let ordinary_origin_failure = || EntrySourceLaterObservation::Rejected {
        stage: I2paFailureStageV1::FrozenSourceDerivation,
        error: "FrozenSourceFailure".into(),
        blocked: false,
    };
    assert_eq!(
        observations,
        vec![
            ("compose_order", EntrySourceLaterObservation::Prepared),
            ("forward_call", ordinary_origin_failure()),
            ("make_adder", ordinary_origin_failure()),
            ("compose_reversed", EntrySourceLaterObservation::Prepared),
            (
                "textual_source_scalar",
                EntrySourceLaterObservation::Prepared
            ),
        ]
    );
}

#[test]
fn i2pa_entry_source_rejection_then_fresh_success_restores_authority() {
    let case = &CORPUS[2];
    let path = pinned_path(case);
    let source = typed_source(case, path.to_str().unwrap()).unwrap();
    assert_eq!(
        observe_entry_source_after_typing(case, source.clone(), None),
        EntrySourceLaterObservation::Prepared
    );
    for stage in [
        I2paFailureStageV1::ExactWitnessConstruction,
        I2paFailureStageV1::IndependentReconstruction,
        I2paFailureStageV1::PrivateCandidateCommitPreparation,
    ] {
        assert_eq!(
            observe_entry_source_after_typing(case, source.clone(), Some(stage)),
            EntrySourceLaterObservation::Rejected {
                stage,
                error: format!(
                    "{:?}",
                    if stage == I2paFailureStageV1::IndependentReconstruction {
                        // This hook corrupts an otherwise valid reconstruction
                        // identity; the real validator supplies the rejection.
                        I2paErrorV1::ReconstructionMismatch
                    } else {
                        I2paErrorV1::InjectedFailure(stage)
                    }
                ),
                blocked: false,
            }
        );
        // A new invocation reconstructs authority. This does not promise
        // same-transaction refunds or reuse a previously prepared artifact.
        assert_eq!(
            observe_entry_source_after_typing(case, source.clone(), None),
            EntrySourceLaterObservation::Prepared
        );
    }
}

#[test]
fn i2pa_source_eligibility_resource_denial_is_not_an_eligibility_blocker() {
    let case = &CORPUS[0];
    let path = pinned_path(case);
    let path = path.to_str().unwrap();
    assert!(matches!(audit_v4(case, path), V4Observation::Accepted));
    let baseline = inspect_preparation(case, typed_source(case, path).unwrap(), false);
    assert_eq!(baseline, PreparationObservation::Eligible);
    let denied = inspect_preparation(case, typed_source(case, path).unwrap(), true);
    assert_eq!(
        denied,
        PreparationObservation::ResourceRejected {
            stage: I2paFailureStageV1::FrozenSourceDerivation,
            layer: "I2PA",
            resource: "I2-P-A source records",
            limit: 0,
        }
    );
    println!(
        "I2PA_SOURCE_DENIAL_CONTROL baseline={baseline:?} denied={denied:?} limits_changed=source_records_only"
    );
}

#[test]
fn i2pa_entry_source_ordinary_closure_body_fallback_is_not_invocation_input() {
    use crate::compiler::callable_materialization::{CandidateFlowTree, candidate_source_flow};
    use crate::structure_graph::ConcreteStructure;

    // These are local coordinates in the pinned real sources, not stable
    // owner identities. Both were independently observed at the first Snd
    // boundary; keeping both makes the closure-body cause explicit.
    for (case_index, expected_owner, expected_snd) in [(1usize, 4u32, 12u32), (3, 6, 14)] {
        let case = &CORPUS[case_index];
        let path = pinned_path(case);
        let source = typed_source(case, path.to_str().unwrap()).unwrap();
        let mut module = source.module().clone();
        assert_source_context(&module);
        assert!(module.callable_topology.is_none());

        let owner = DefId::from_u32(expected_owner);
        let body = module
            .definitions
            .get(owner)
            .expect("pinned generated owner");
        assert_eq!(body.kind, DefinitionKind::Closure);
        assert_eq!(body.user_parameter_count, 1);
        let snd = MonoCatId::from_u32(expected_snd);
        assert!(matches!(
            module.graph.get_node(snd),
            Some(MonoCatNode::CatSnd)
        ));
        // Snd requires a second product member. Check its actual structural
        // occurrence below; path [1] does not imply a CatCompose root.
        // This concrete layout assertion is diagnostic corroboration only:
        // it is never converted to callable identity or candidate authority.
        let body_signature = body.signature.as_ref().expect("real typed body signature");
        let Some(ConcreteStructure::Product { fields }) =
            source.structures().nodes.get(body_signature.source)
        else {
            panic!(
                "{}: closure body has environment/argument product",
                case.name
            );
        };
        assert_eq!(fields.len(), 2);
        assert!(matches!(
            source.structures().nodes.get(fields[0]),
            Some(ConcreteStructure::Closure)
        ));

        // The semantic producer intentionally omits environment-containing
        // node facts, while its by_definition protocol is invocation-only.
        assert!(
            module
                .node_semantic_signatures
                .get(body.root)
                .and_then(Option::as_ref)
                .is_none()
        );
        let protocol = module
            .callable_signatures
            .by_definition
            .get(owner)
            .and_then(|entry| *entry)
            .expect("helper invocation protocol");
        let domain = module
            .callable_signatures
            .semantic(protocol)
            .unwrap()
            .domain;
        assert!(matches!(
            module.callable_signatures.objects.get(domain),
            Some(SemanticObject::I64)
        ));
        let fallback = candidate_source_flow(&module, owner, body.root).unwrap();
        assert!(matches!(fallback, CandidateFlowTree::NonCallable));
        // A's identical fallback cannot supply the product required by Snd.
        // This is not permission to fabricate an environment or close Open.

        module.callable_topology = Some(build_topology(&module).unwrap());
        let occurrences = module
            .callable_topology
            .as_ref()
            .unwrap()
            .structural_occurrences()
            .at(owner, snd)
            .expect("pinned Snd occurrence");
        assert!(
            occurrences.iter().any(|path| path.as_ref() == &[1u16]),
            "{}: independently observed Snd path [1]",
            case.name
        );
        let observer = AuthorityObservationV1::disabled();
        let owners =
            source_authorities_observed(&module, &PrivateI2paSourceModeV1::Production, &observer)
                .unwrap();
        let shadow = derive_shadow_with_order_selected_observed(
            &module,
            &owners,
            I1Limits::default(),
            TraversalOrder::Forward,
            EntryDerivationModeV1::EntryV1,
            &observer,
        )
        .unwrap();
        assert_eq!(shadow.root.mode(), EntryDerivationModeV1::EntryV1);
        assert!(shadow.initializer_entries.is_some());
        // I1 Entry and A traversal succeed; only ordinary activation enters
        // the helper-body flow whose input shape is unavailable to A.
        i2b_candidate_origin::derive_origin_replay_observed(&module, &shadow, &observer).unwrap();
        assert!(
            matches!(
                i2b_candidate_origin::derive_ordinary_origin_replay_observed(
                    &module, &shadow, &observer,
                ),
                Err(i2b_candidate_origin::I2bOriginError::CandidateFlowShapeMismatch)
            ),
            "{}: preserve the exact later A boundary",
            case.name
        );
        assert!(source.module().callable_topology.is_none());
        assert_source_context(source.module());
    }
}
