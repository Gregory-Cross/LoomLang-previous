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

#[cfg(test)]
pub(super) fn raw_forward_call_for_c2()
-> crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram {
    let case = CORPUS
        .iter()
        .find(|case| case.name == "forward_call")
        .unwrap();
    let path = pinned_path(case);
    let raw = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context())
        .expect("fixed C2 forward_call source acquisition");
    assert_source_context(raw.module());
    raw
}

pub(super) fn typed_positive_for_i3a(name: &str) -> SemanticallyTypedMonoCatProgram {
    assert!(matches!(
        name,
        "textual_source_scalar" | "compose_order" | "forward_call"
    ));
    let case = CORPUS
        .iter()
        .find(|case| case.name == name)
        .expect("fixed I3-A case");
    let path = pinned_path(case);
    typed_source(case, path.to_str().unwrap()).expect("selected typed positive")
}

/// C9 K1c: the same typed-source boundary for a scratch file whose exact bytes
/// the caller binds before and after. Not a corpus case; no name exception.
pub(super) fn typed_source_for_c9(path: &std::path::Path) -> SemanticallyTypedMonoCatProgram {
    let case = SourceCase {
        name: "c9_k1c_source_order",
        path: "<C9 K1c scratch>",
        text: "",
        sha256: "",
    };
    typed_source(&case, path.to_str().unwrap())
        .unwrap_or_else(|_| panic!("NOT_REACHED: C9 K1c typed source {}", path.display()))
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
        CallableTopologyBlockerV1::UnsupportedClosedMultiplicity {
            use_site,
            arms,
            identity,
        } => {
            use_site.validate().unwrap();
            let mut fields = vec![("use_site", identity_label(&use_site.0))];
            for (candidate, arm) in arms.iter() {
                fields.push((
                    "candidate",
                    diagnostic_identity_label(candidate.canonical_bytes()),
                ));
                fields.push(("arm", diagnostic_identity_label(arm.canonical_bytes())));
            }
            fields.push(("identity", blocker_identity_label(identity)));
            println!(
                "I2PA_SOURCE_BLOCKER case={} index={index} kind=UnsupportedClosedMultiplicity fields={fields:?}",
                case.name
            );
        }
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
        CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
            invocation,
            parameters,
            identity,
        } => {
            let mut fields = vec![("invocation", diagnostic_identity_label(invocation))];
            for parameter in parameters.iter() {
                fields.push((
                    "owner",
                    diagnostic_identity_label(parameter.owner.canonical_bytes()),
                ));
                fields.push(("leaf_path", format!("{:?}", parameter.leaf_path)));
            }
            fields.push(("identity", blocker_identity_label(identity)));
            println!(
                "I2PA_SOURCE_BLOCKER case={} index={index} kind=UnsupportedCallableParameterInvocation fields={fields:?}",
                case.name
            );
        }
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
                    // Resident source/root/origin census 15 + fresh V4 9 + fixed 16
                    // + one ScanTotals. This literal root has depth 0 (Delta=2):
                    // A's peak 27->29 and predecessor peak 28->30 remain below
                    // the dominant D windows. The max stage stays 59+134=193.
                    assert_eq!(trace.authorizer_operand, Some(234));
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
    let objects = source.module().callable_signatures.objects.len();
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
    // Card 0234, under Claude A's 2026-11-05 ruling, Option A: with one zero allowance funding both meters, the
    // H-META metadata window refuses first, with its own carrier, before the
    // EI25 summary storage is reached. Its first request is the forward memo of
    // one u64 per semantic object.
    assert_eq!(
        format!("{:?}", failure.error),
        format!(
            "SourceRelationship(Metadata(Storage {{ requested: {}, live: 0, limit: 0 }}))",
            objects * std::mem::size_of::<u64>()
        ),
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

/// Card 0234 sibling control (Option A): the same ordinary route with an
/// allowance one byte below the summary width keeps EI25's own refusal
/// reachable, at that limit. Card 0235 (Claude G's G151-01): the allowance
/// funds the metadata window, but on this complete route B12's early census
/// meters pending frames against the same allowance after the window and
/// before the summary, and maps its refusal to the same EI25 resource and
/// limit. So the refuser is a preparatory consumer after the metadata window,
/// B12's census or the summary; this control does not say which.
#[test]
fn i2pa_complete_ordinary_entry_sub_summary_scratch_returns_ei25() {
    let case = &CORPUS[0];
    let path = pinned_path(case);
    let source = typed_source(case, path.to_str().unwrap()).unwrap();
    let scratch = dimension_acquisition::summary_scratch_bytes_for_test(
        source.module().callable_signatures.objects.len(),
    ) - 1;
    let before = source.clone();
    let mut session = PrivateI2paConstructionSessionV1::new(source);
    session.reservation = Some(dimension_acquisition::complete::Options {
        scratch_bytes: scratch,
        ..Default::default()
    });
    let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
        panic!("an allowance below the summary width published preparation");
    };
    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(
        failure.error,
        I2paErrorV1::ResourceLimitExceeded {
            resource: "EI25 preparatory scalar storage",
            limit: scratch,
        }
    );
    assert!(failure.blocked.is_none());
    assert!(semantic_authority_preserved_for_test(
        &before,
        &failure.source
    ));
    assert!(failure.source.module().callable_topology.is_none());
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

fn assert_make_adder_blocked_chain(
    source: &SemanticallyTypedMonoCatProgram,
    blocked: &SealedBlockedCallableTopologyV5AuthorityV1,
) {
    // Separate, source-derived expectation after the measured transaction. No
    // stored post-D diagnostic or observed blocker list supplies this oracle.
    let mode = EntryDerivationModeV1::EntryV1;
    let observer = AuthorityObservationV1::disabled();
    let mut module = source.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let inputs = derive_frozen_source_inputs_selected_observed(
        mode,
        &module,
        &PrivateI2paSourceModeV1::Production,
        &observer,
    )
    .unwrap();
    independently_validate_frozen_source_inputs_selected_observed(
        mode, &module, &inputs, &observer,
    )
    .unwrap();
    // main invokes make_adder and apply through known constructions; apply's
    // invocation of its callable parameter is the one Open use. Card 0234: a
    // call to a selected top-level function is staged as one Eval per argument
    // (categorical_elaboration.rs `source_application`), so `apply{make_adder{x},
    // y}` is two invocations of apply plus one of make_adder, and apply's
    // `f{arg}` is the fourth.
    assert_eq!(inputs.ordinary.invocations.len(), 4);
    assert!(inputs.traversal.invocations.is_empty());
    assert_eq!(
        inputs.meets.ordinary.len(),
        inputs.ordinary.invocations.len()
    );
    assert!(inputs.meets.traversal.is_empty());
    let open_invocations = inputs
        .ordinary
        .invocations
        .iter()
        .filter(|v| {
            matches!(
                v.candidates,
                i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(open_invocations.len(), 1);
    let invocation = open_invocations[0];
    assert_eq!(
        invocation.protocol_use_declaration,
        i2b_candidate_origin::OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
    );
    assert!(matches!(
        invocation.candidates,
        i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open
    ));
    // AR-1: f is apply's own parameter, so the Open callee names it.
    assert_eq!(invocation.open_parameters.len(), 1);
    assert_eq!(
        invocation.open_parameters[0].owner,
        inputs.shadow.owners[&invocation.owner_definition]
    );
    assert!(
        inputs
            .ordinary
            .invocations
            .iter()
            .filter(|v| !std::ptr::eq(*v, invocation))
            .all(|v| v.open_parameters.is_empty()),
        "the closed calls name no parameter"
    );
    let open_uses = inputs
        .meets
        .ordinary
        .iter()
        .filter(|v| matches!(v.outcome, ProspectiveUseOutcomeV1::Open { .. }))
        .collect::<Vec<_>>();
    assert_eq!(open_uses.len(), 1);
    let expected_use = open_uses[0];
    assert_eq!(
        expected_use.site.owner,
        inputs.shadow.owners[&invocation.owner_definition]
    );
    assert_eq!(
        expected_use.site.structural_occurrence,
        invocation.structural_occurrence
    );
    let ProspectiveUseOutcomeV1::Open { relation, .. } = &expected_use.outcome else {
        panic!("source requires Open")
    };
    let PrivateCallableProtocolUseRelationV1::OpenUnresolved {
        local_lookup_coordinate,
        use_site,
        semantic_protocol,
        identity: relation_identity,
    } = relation
    else {
        panic!("no closed admission is manufactured")
    };
    assert_eq!(*local_lookup_coordinate, invocation.local_protocol);
    assert_eq!(semantic_protocol, &invocation.semantic_protocol);
    assert_eq!(use_site, &expected_use.site.identity);
    let core = &blocked.core;
    assert_eq!(core.predecessor.ordinary, *inputs.ordinary);
    for (stored, expected) in core
        .predecessor
        .ordinary
        .invocations
        .iter()
        .zip(inputs.ordinary.invocations.iter())
    {
        assert_eq!(stored.local_protocol, expected.local_protocol);
    }
    assert_eq!(core.predecessor.meets, *inputs.meets);
    let occurrences = core
        .occurrences
        .iter()
        .filter(|v| v.kind == CallableLanguageCallSiteKindV5::OrdinaryIndirectEval)
        .collect::<Vec<_>>();
    assert_eq!(occurrences.len(), inputs.ordinary.invocations.len());
    let open_occurrences = occurrences
        .into_iter()
        .filter(|v| {
            v.source_definition == invocation.owner_definition
                && v.structural_path == invocation.structural_occurrence
        })
        .collect::<Vec<_>>();
    assert_eq!(open_occurrences.len(), 1);
    let occurrence = open_occurrences[0];
    assert_eq!(occurrence.source_definition, invocation.owner_definition);
    assert_eq!(occurrence.source_owner, expected_use.site.owner);
    assert_eq!(occurrence.structural_path, invocation.structural_occurrence);
    assert!(occurrence.callback_component_path.is_none());
    occurrence.identity.validate().unwrap();
    assert_eq!(core.open_dependencies.len(), 1);
    let dependency = &core.open_dependencies[0];
    assert_eq!(dependency.occurrence, occurrence.identity);
    assert_eq!(dependency.source_owner, occurrence.source_owner);
    assert_eq!(dependency.kind, occurrence.kind);
    assert_eq!(dependency.semantic_protocol, invocation.semantic_protocol);
    dependency.identity.validate().unwrap();
    let cross = core
        .cross_relations
        .iter()
        .filter_map(|v| match v {
            BehaviorCrossRelationV1::Open {
                dependency,
                relation,
                identity,
            } => Some((dependency, relation, identity)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(cross.len(), 1);
    assert_eq!(cross[0].0, &dependency.identity);
    assert_eq!(cross[0].1, relation_identity);
    cross[0].2.validate_observed(&observer).unwrap();
    let scc_open = core
        .scc_authority
        .records
        .iter()
        .flat_map(|scc| scc.open_references.iter().map(move |r| (scc, r)))
        .collect::<Vec<_>>();
    assert_eq!(scc_open.len(), 1);
    assert_eq!(scc_open[0].1.dependency, dependency.identity);
    assert_eq!(
        scc_open[0].0.members[scc_open[0].1.source_member as usize],
        occurrence.source_owner
    );
    scc_open[0].0.identity.validate().unwrap();
    assert_eq!(
        blocked.blockers.len(),
        2,
        "complete multiplicity, not a kind set"
    );
    let CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
        dependency: b_dependency,
        relation: b_relation,
        identity: b_identity,
    } = &blocked.blockers[0]
    else {
        panic!("wrong blocker")
    };
    let CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
        invocation: p_invocation,
        parameters: p_parameters,
        identity: p_identity,
    } = &blocked.blockers[1]
    else {
        panic!("AR-1: apply's parameter invocation blocker")
    };
    assert_eq!(p_invocation.as_ref(), invocation.identity.canonical_bytes());
    assert_eq!(p_parameters, &invocation.open_parameters);
    assert_eq!(b_dependency, &dependency.identity);
    assert_eq!(b_relation, relation_identity);
    fn frame(bytes: &mut Vec<u8>, child: &[u8]) {
        bytes.extend_from_slice(&(child.len() as u64).to_le_bytes());
        bytes.extend_from_slice(child);
    }
    // Independently spell the complete blocker grammar instead of calling its
    // producer or copying a previously observed blocker as the expected value.
    let mut expected_blocker = TopologyBlockerIdentityV1::DOMAIN.to_vec();
    expected_blocker.push(3);
    frame(&mut expected_blocker, dependency.identity.canonical_bytes());
    frame(&mut expected_blocker, relation_identity.canonical_bytes());
    assert_eq!(b_identity.canonical_bytes(), expected_blocker);
    b_identity.validate_observed(&observer).unwrap();
    let mut expected_parameter_blocker = TopologyBlockerIdentityV1::DOMAIN.to_vec();
    expected_parameter_blocker.push(9);
    frame(
        &mut expected_parameter_blocker,
        invocation.identity.canonical_bytes(),
    );
    frame(&mut expected_parameter_blocker, &1u32.to_le_bytes());
    frame(
        &mut expected_parameter_blocker,
        invocation.open_parameters[0].owner.canonical_bytes(),
    );
    let path = invocation.open_parameters[0]
        .leaf_path
        .iter()
        .flat_map(|step| step.to_le_bytes())
        .collect::<Vec<_>>();
    frame(&mut expected_parameter_blocker, &path);
    assert_eq!(p_identity.canonical_bytes(), expected_parameter_blocker);
    p_identity.validate_observed(&observer).unwrap();
    blocked
        .identity
        .validate_for_observed(mode, &observer)
        .unwrap();
    let witness = &blocked.reconstruction.witness;
    assert_eq!(witness.predecessor, core.predecessor.identity);
    assert_eq!(witness.core, core.identity);
    assert_eq!(witness.graph, core.graph_identity);
    assert_eq!(witness.scc, core.scc_authority.identity);
    assert_eq!(
        witness.derived_indexes,
        blocked.frozen_adjuncts.derived_indexes.identity
    );
    assert_eq!(
        witness.blocker_identities.as_ref(),
        [b_identity.clone(), p_identity.clone()].as_slice()
    );
    assert_eq!(witness.family_payloads.len(), 19);
    for (i, family) in witness.family_payloads.iter().enumerate() {
        assert_eq!(family[0], (i + 1) as u8);
    }
    assert_eq!(blocked.reconstruction.work, witness.work);
    assert!(witness.work > 0);
    let mut witness_payload = vec![2];
    for bytes in [
        witness.predecessor.canonical_bytes(),
        witness.core.canonical_bytes(),
        witness.derived_indexes.canonical_bytes(),
        witness.graph.canonical_bytes(),
        witness.scc.canonical_bytes(),
    ] {
        frame(&mut witness_payload, bytes);
    }
    witness_payload.extend_from_slice(&19u64.to_le_bytes());
    for family in witness.family_payloads.iter() {
        frame(&mut witness_payload, family);
    }
    witness_payload.extend_from_slice(&2u64.to_le_bytes());
    frame(&mut witness_payload, &expected_blocker);
    frame(&mut witness_payload, &expected_parameter_blocker);
    witness_payload.extend_from_slice(&(witness.work as u64).to_le_bytes());
    assert_eq!(witness.canonical_bytes.as_ref(), witness_payload);
    let mut witness_identity = ReconstructionWitnessRootV1::domain(mode).to_vec();
    witness_identity.extend_from_slice(&witness_payload);
    assert_eq!(witness.identity.canonical_bytes(), witness_identity);
    witness
        .identity
        .validate_for_observed(mode, &observer)
        .unwrap();
    blocked
        .frozen_adjuncts
        .derived_indexes
        .identity
        .validate_for_observed(mode, &observer)
        .unwrap();
    blocked
        .frozen_adjuncts
        .readiness
        .identity
        .validate()
        .unwrap();
    // Source-side V4 projection, not a second whole native validation route.
    let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
    let projection =
        project_v4_executable_topology_observed(&module, &inputs.shadow, &mut budget, &observer)
            .unwrap();
    let projection_bytes = encode_projection_observed(&projection, &mut budget, &observer).unwrap();
    let mut v4_identity = V4CorrespondenceRootV1::domain(mode).to_vec();
    v4_identity.push(2);
    frame(&mut v4_identity, blocked.identity.canonical_bytes());
    frame(&mut v4_identity, &projection_bytes);
    frame(
        &mut v4_identity,
        module.callable_topology.as_ref().unwrap().canonical_bytes(),
    );
    assert_eq!(
        blocked.v4_correspondence.identity.canonical_bytes(),
        v4_identity
    );
    blocked
        .v4_correspondence
        .identity
        .validate_for_observed(mode, &observer)
        .unwrap();
    assert!(blocked.v4_correspondence.comparison_work > 0);
    println!(
        "EI40_BLOCKED_ORACLE ordinary={} open_ordinary=1 dependencies=1 cross_relations=1 scc_open=1 blockers=1 reconstruction_work={} v4_comparison_work={} complete_blocker_bytes={}",
        inputs.ordinary.invocations.len(),
        blocked.reconstruction.work,
        blocked.v4_correspondence.comparison_work,
        expected_blocker.len()
    );
}

#[test]
fn i2pa_entry_make_adder_checked_handoff_returns_complete_blocked() {
    let case = &CORPUS[3];
    assert_eq!(case.name, "make_adder");
    let path = pinned_path(case);
    let source = typed_source(case, path.to_str().unwrap()).unwrap();
    let mut counters = Vec::new();
    println!(
        "EI37_PROJECTION_POPULATION objects={} result_records={}",
        source.module().callable_signatures.objects.len(),
        source.module().projection_bodies.records().sum::<usize>()
    );
    for traced in [false, true] {
        let mut session = PrivateI2paConstructionSessionV1::entry(source.clone());
        assert_eq!(session.limits, I2paLimitsV1::default());
        assert!(session.reservation.is_none());
        let terminal = Rc::new(RefCell::new(None));
        session.terminal = Some(Rc::clone(&terminal));
        let diagnostic = Rc::new(RefCell::new(
            capacity_diagnostic::PrepareDiagnosticV1::default(),
        ));
        if traced {
            session.diagnostic = Some(Rc::clone(&diagnostic));
        }
        let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("unchanged make_adder must not obtain admission");
        };
        assert!(semantic_authority_preserved_for_test(
            &source,
            &failure.source
        ));
        assert_source_context(failure.source.module());
        assert!(failure.source.module().callable_topology.is_none());
        assert_eq!(failure.stage, I2paFailureStageV1::EligibilityValidation);
        assert_eq!(failure.error, I2paErrorV1::BlockedSource);
        assert_make_adder_blocked_chain(
            &source,
            failure.blocked.as_ref().expect("complete sealed result"),
        );
        let terminal = terminal.borrow().expect("terminal meter");
        counters.push(terminal);
        if traced {
            diagnostic.borrow().assert_make_adder_native_blocker();
            let entry = diagnostic.borrow().assert_checked_handoff(true);
            assert_eq!(
                entry.source_canonical_bytes, 105_615_241,
                "EI49 checked declaration-lookup prefix; unchanged D construction"
            );
        }
        assert!(
            terminal.source_canonical_bytes <= 129_233_074,
            "EI39 conservative bound"
        );
        assert!(terminal.aggregate_work <= 267_587_679);
        println!(
            "EI40_SOURCE_BLOCKED traced={traced} restored=true sealed_blocked=true terminal={terminal:?}"
        );
    }
    assert_eq!(
        counters[0], counters[1],
        "tracing preserves the full terminal vector"
    );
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
// capacity acceptance. EI40's checked handoff returns the complete make_adder
// Blocked result; Open admission, limits and the source inputs are unchanged.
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
    assert_eq!(
        observations,
        vec![
            ("compose_order", EntrySourceLaterObservation::Prepared),
            ("forward_call", EntrySourceLaterObservation::Prepared),
            (
                "make_adder",
                EntrySourceLaterObservation::Rejected {
                    stage: I2paFailureStageV1::EligibilityValidation,
                    error: "BlockedSource".into(),
                    blocked: true,
                }
            ),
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
fn i2pa_entry_source_projection_body_handoff_preserves_invocation_input() {
    use crate::compiler::callable_materialization::{CandidateFlowTree, candidate_source_flow};
    use crate::structure_graph::ConcreteStructure;

    // Bind the actual generated parameter consumer, without assuming that
    // unrelated source elaboration leaves arena allocation numbers unchanged.
    for (case_index, declaration) in [(1usize, "main"), (3, "apply")] {
        let case = &CORPUS[case_index];
        let path = pinned_path(case);
        let source = typed_source(case, path.to_str().unwrap()).unwrap();
        let mut module = source.module().clone();
        assert_source_context(&module);
        assert!(module.callable_topology.is_none());

        let roots: Vec<_> = module
            .definitions
            .iter()
            .filter_map(|(id, data)| (data.name == declaration).then_some(id))
            .collect();
        assert_eq!(roots.len(), 1);
        let entry = &module.source_entries[&roots[0]];
        let owner = entry.stages.last().unwrap().helper;
        let body = module
            .definitions
            .get(owner)
            .expect("pinned generated owner");
        assert_eq!(body.kind, DefinitionKind::Closure);
        assert_eq!(body.user_parameter_count, 1);
        let snd = if case_index == 1 {
            let applications: Vec<_> = module
                .source_applications
                .iter()
                .filter(|a| a.source_owner == entry.source_binder)
                .collect();
            assert_eq!(applications.len(), 1);
            assert_eq!(applications[0].actuals.len(), 2);
            applications[0].actuals[0]
        } else {
            let Some(MonoCatNode::CatEval { arguments, .. }) = module.graph.get_node(body.root)
            else {
                panic!("apply's final helper must invoke its actual callable input");
            };
            assert_eq!(arguments.len(), 1);
            arguments[0]
        };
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
        // The production V4 helper deliberately still sees its legacy
        // invocation fallback. The private Entry A path uses the body fact.
        let body_fact = module
            .projection_bodies
            .body(&module, owner)
            .unwrap()
            .unwrap();
        assert!(matches!(
            CandidateFlowTree::from_object_open(&module, body_fact.input()).unwrap(),
            CandidateFlowTree::Product(_)
        ));
        let open_leaves = i2b_candidate_origin::projection_open_protocols_for_test(&module);
        if case.name == "make_adder" {
            assert!(open_leaves > 0);
        }
        // Compare exact authority parts, not merely catalogue cardinalities.
        let mut missing_module = source.module().clone();
        missing_module.projection_bodies = Default::default();
        assert!(!semantic_authority_parts_preserved_for_test(
            source.module(),
            source.structures(),
            &missing_module,
            source.structures()
        ));

        module.callable_topology = Some(build_topology(&module).unwrap());
        let occurrences = module
            .callable_topology
            .as_ref()
            .unwrap()
            .structural_occurrences()
            .at(owner, snd)
            .expect("pinned Snd occurrence");
        let expected_path: &[u16] = if case_index == 1 { &[0, 1] } else { &[1] };
        assert!(
            occurrences
                .iter()
                .any(|path| path.as_ref() == expected_path),
            "{}: exact issued application parameter occurrence",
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
        // I1 Entry and both A modes complete. Ordinary activation now uses
        // the producer's body shape rather than the invocation fallback.
        i2b_candidate_origin::derive_origin_replay_observed(&module, &shadow, &observer).unwrap();
        let mut missing = module.clone();
        missing.projection_bodies = Default::default();
        assert!(matches!(
            i2b_candidate_origin::derive_ordinary_origin_replay_observed(
                &missing, &shadow, &observer,
            ),
            Err(i2b_candidate_origin::I2bOriginError::UnsupportedProjectionBody)
        ));
        let ordinary = i2b_candidate_origin::derive_ordinary_origin_replay_observed(
            &module, &shadow, &observer,
        );
        assert!(
            ordinary.is_ok(),
            "{}: exact A continuation: {:?}",
            case.name,
            ordinary.as_ref().err()
        );
        println!(
            "EI36_PROJECTION_CONTINUATION case={} ordinary_replay=complete open_callable_shape_leaves={open_leaves}",
            case.name
        );
        assert!(source.module().callable_topology.is_none());
        assert_source_context(source.module());
    }
}

#[test]
fn i2pa_projection_source_component_oracle() {
    for index in [1usize, 3] {
        let case = &CORPUS[index];
        let path = pinned_path(case);
        let source = typed_source(case, path.to_str().unwrap()).unwrap();
        let before = source.clone();
        if index == 1 {
            // Same new source facts, but baseline must not acquire or consume
            // the new scaffold/depth dimensions.
            let baseline_profile = dimension_acquisition::complete::SelectedProfile::default();
            dimension_acquisition::complete::export_oracle_before_prepare_selected(
                source.module(),
                &PrivateI2paSourceModeV1::Production,
                EntryDerivationModeV1::Baseline,
                &baseline_profile,
            );
        }
        let entry_profile = dimension_acquisition::complete::SelectedProfile::entry();
        let reservation = dimension_acquisition::complete::export_oracle_before_prepare_selected(
            source.module(),
            &PrivateI2paSourceModeV1::Production,
            EntryDerivationModeV1::EntryV1,
            &entry_profile,
        );
        assert!(reservation > 0);
        assert!(semantic_authority_preserved_for_test(&before, &source));
        println!(
            "EI36_PROJECTION_RESERVATION case={} value={reservation}",
            case.name
        );
    }
}

// Borrowed-record controls only: this source still returns sealed Blocked at P.
pub(super) fn typed_open_for_i3c_record_test() -> SemanticallyTypedMonoCatProgram {
    let case = &CORPUS[3];
    assert_eq!(case.name, "make_adder");
    let path = pinned_path(case);
    typed_source(case, path.to_str().unwrap()).unwrap()
}

// AR-1 controls. Each scratch source is written to its own fresh directory and
// typed through the same boundary as the corpus; the expected parameter owner
// is the invoking definition itself (a closure's captures are its root input).
const AR1_DIRECT: &str =
    "fn{main, {x}, apply{inc, x}}\nfn{apply, {f, a}, f{a}}\nfn{inc, {y}, add{y, 1}}\n";
const AR1_CAPTURED: &str = "fn{main, {x}, twice{inc, x}}\nfn{twice, {f, a}, let{g, fn{step, {b}, f{b}}, g{a}}}\nfn{inc, {y}, add{y, 1}}\n";
const AR1_ALIASED: &str =
    "fn{main, {x}, apply{inc, x}}\nfn{apply, {f, a}, let{h, f, h{a}}}\nfn{inc, {y}, add{y, 1}}\n";
// R5: a let-bound lambda is Open on this main line (its let helper reads it
// from its own input), so the non-parameter control is W1's let-bound
// partial application, which source transport keeps Closed.
const AR1_LOCAL: &str = "fn{main, {}, let{q, recur{10}, add{q{2}, q{3}}}}\nfn{recur, {a, n}, if{eq{n, 0}, a, recur{add{a, 1}, sub{n, 1}}}}\n";

fn ar1_on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("ar1-control".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("AR-1 control worker")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn ar1_typed(name: &'static str, text: &str) -> SemanticallyTypedMonoCatProgram {
    let directory = std::env::temp_dir().join(format!("loom_ar1_{}_{name}", std::process::id()));
    std::fs::create_dir(&directory).expect("AR-1 owns a fresh directory");
    struct OwnedDirectory(PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
    let case = SourceCase {
        name,
        path: "<AR-1 scratch>",
        text: "",
        sha256: "",
    };
    let typed = typed_source(&case, path.to_str().unwrap())
        .unwrap_or_else(|stage| panic!("{name}: AR-1 source stopped before typing: {stage:?}"));
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    typed
}

/// Every origin-aware invocation as (owner definition, Open?, parameters), and
/// whether each parameter's owner is the invoking definition itself.
fn ar1_invocations(source: &SemanticallyTypedMonoCatProgram) -> Vec<(DefId, bool, usize, bool)> {
    let mode = EntryDerivationModeV1::EntryV1;
    let observer = AuthorityObservationV1::disabled();
    let mut module = source.module().clone();
    module.callable_topology = Some(build_topology(&module).unwrap());
    let inputs = derive_frozen_source_inputs_selected_observed(
        mode,
        &module,
        &PrivateI2paSourceModeV1::Production,
        &observer,
    )
    .unwrap();
    independently_validate_frozen_source_inputs_selected_observed(
        mode, &module, &inputs, &observer,
    )
    .unwrap();
    let open = |candidates: &i2b_candidate_origin::OriginAwareCandidateKnowledgeV1| {
        matches!(
            candidates,
            i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open
        )
    };
    let own = |owner: DefId, parameters: &[i2b_candidate_origin::OpenParameterOriginV1]| {
        parameters
            .iter()
            .all(|parameter| parameter.owner == inputs.shadow.owners[&owner])
    };
    inputs
        .traversal
        .invocations
        .iter()
        .map(|v| {
            let own = own(v.owner_definition, &v.open_parameters);
            (
                v.owner_definition,
                open(&v.candidates),
                v.open_parameters.len(),
                own,
            )
        })
        .chain(inputs.ordinary.invocations.iter().map(|v| {
            let own = own(v.owner_definition, &v.open_parameters);
            (
                v.owner_definition,
                open(&v.candidates),
                v.open_parameters.len(),
                own,
            )
        }))
        .collect()
}

/// The production entry session's blocker kinds, or `None` when Prepared.
fn ar1_blockers(name: &str, source: &SemanticallyTypedMonoCatProgram) -> Option<Vec<u8>> {
    let session = PrivateI2paConstructionSessionV1::entry(source.clone());
    match session.prepare() {
        PrivateI2paPrepareResultV1::Prepared(_) => {
            println!("AR1_CONTROL case={name} disposition=Prepared");
            None
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            let blocked = failure.blocked.as_ref().unwrap_or_else(|| {
                panic!(
                    "{name}: rejected without a sealed result: {:?}",
                    failure.error
                )
            });
            let kinds = blocked
                .blockers
                .iter()
                .map(|blocker| match blocker {
                    CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing { .. } => 3,
                    CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { .. } => 8,
                    CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
                        ..
                    } => 9,
                    _ => 0,
                })
                .collect::<Vec<u8>>();
            println!("AR1_CONTROL case={name} disposition=Blocked kinds={kinds:?}");
            Some(kinds)
        }
    }
}

fn ar1_parameter_case(name: &'static str, text: &'static str) {
    ar1_on_stack(move || {
        let source = ar1_typed(name, text);
        let invocations = ar1_invocations(&source);
        println!("AR1_CONTROL case={name} invocations={invocations:?}");
        let named = invocations
            .iter()
            .filter(|(_, _, parameters, _)| *parameters > 0)
            .collect::<Vec<_>>();
        assert!(!named.is_empty(), "{name}: a callable-parameter invocation");
        for (_, open, parameters, own) in &named {
            assert!(*open, "{name}: a parameter reason only on an Open use");
            assert_eq!(*parameters, 1, "{name}: one parameter leaf");
            assert!(*own, "{name}: the invoking definition's own input");
        }
        let kinds = ar1_blockers(name, &source).expect("a parameter invocation is never admitted");
        let tag9 = kinds.iter().filter(|kind| **kind == 9).count();
        assert_eq!(
            tag9,
            named.len(),
            "{name}: one tag-9 blocker per named invocation"
        );
        assert!(
            kinds.iter().filter(|kind| **kind == 3).count() >= tag9,
            "{name}: beside, never instead of, the Open admission blocker"
        );
    });
}

#[test]
fn ar1_direct_parameter_invocation_is_blocked() {
    ar1_parameter_case("ar1_direct", AR1_DIRECT);
}

#[test]
fn ar1_captured_parameter_invocation_is_blocked() {
    ar1_parameter_case("ar1_captured", AR1_CAPTURED);
}

#[test]
fn ar1_let_aliased_parameter_invocation_is_blocked() {
    ar1_parameter_case("ar1_aliased", AR1_ALIASED);
}

#[test]
fn ar1_local_non_parameter_callable_stays_admitted() {
    ar1_on_stack(|| {
        let source = ar1_typed("ar1_local", AR1_LOCAL);
        let invocations = ar1_invocations(&source);
        println!("AR1_CONTROL case=ar1_local invocations={invocations:?}");
        assert!(
            invocations
                .iter()
                .all(|(_, open, parameters, _)| !open && *parameters == 0),
            "a let-bound partial application is Closed and names no parameter"
        );
        // W1 prepares at the entry under invocation V2 (C's E45 row); any
        // sealed refusal must carry neither an Open nor a parameter blocker.
        let mut session = PrivateI2paConstructionSessionV1::entry(source);
        session.derivation_profile =
            dimension_acquisition::complete::SelectedProfile::entry().with_invocation_v2();
        match session.prepare() {
            PrivateI2paPrepareResultV1::Prepared(_) => {
                println!("AR1_CONTROL case=ar1_local disposition=Prepared");
            }
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                let blocked = failure.blocked.as_ref().unwrap_or_else(|| {
                    panic!(
                        "ar1_local: refused without a sealed result: {:?}",
                        failure.error
                    )
                });
                assert!(!blocked.blockers.iter().any(|blocker| matches!(
                    blocker,
                    CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing { .. }
                        | CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation { .. }
                )));
            }
        }
    });
}

#[test]
fn ar1_stored_parameter_blocker_cannot_drift_from_its_core() {
    ar1_on_stack(|| {
        let case = &CORPUS[3];
        assert_eq!(case.name, "make_adder");
        let path = pinned_path(case);
        let source = typed_source(case, path.to_str().unwrap()).unwrap();
        let session = PrivateI2paConstructionSessionV1::entry(source);
        let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("make_adder is not admitted")
        };
        let blocked = failure.blocked.as_ref().expect("complete sealed result");
        let validate = |stored: &[CallableTopologyBlockerV1]| {
            let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
            independently_validate_blocker_semantics(&blocked.core, Some(stored), &mut budget)
        };
        validate(&blocked.blockers).unwrap();
        let index = blocked
            .blockers
            .iter()
            .position(|blocker| {
                matches!(
                    blocker,
                    CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation { .. }
                )
            })
            .expect("make_adder carries the tag-9 blocker");
        let mut dropped = blocked.blockers.to_vec();
        dropped.remove(index);
        assert!(matches!(
            validate(&dropped),
            Err(I2bDTopologyError::ReconstructionMismatch)
        ));
        let mut moved = blocked.blockers.to_vec();
        let CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
            parameters, ..
        } = &mut moved[index]
        else {
            unreachable!()
        };
        let mut leaves = parameters.to_vec();
        let mut path = leaves[0].leaf_path.to_vec();
        path.push(0);
        leaves[0].leaf_path = path.into_boxed_slice();
        *parameters = leaves.into_boxed_slice();
        assert!(matches!(
            validate(&moved),
            Err(I2bDTopologyError::ReconstructionMismatch)
        ));
    });
}

#[test]
fn ar1_parameter_invocation_is_blocked_beyond_open_admission() {
    ar1_on_stack(|| {
        let source = ar1_typed("ar1_direct_count", AR1_DIRECT);
        let session = PrivateI2paConstructionSessionV1::entry(source);
        let PrivateI2paPrepareResultV1::Rejected(failure) = session.prepare() else {
            panic!("a parameter invocation is never admitted")
        };
        let blocked = failure.blocked.as_ref().expect("complete sealed result");
        let open = blocked
            .blockers
            .iter()
            .filter(|blocker| {
                matches!(
                    blocker,
                    CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing { .. }
                )
            })
            .count();
        assert_eq!(open, 1, "one Open admission blocker");
        assert_eq!(
            blocked.blockers.len(),
            2,
            "AR-1 records the parameter invocation beside the Open admission blocker"
        );
    });
}
