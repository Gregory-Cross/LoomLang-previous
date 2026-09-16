//! Preparatory source-bound coverage of the current production boundary.
//!
//! These external tests use the ordinary public pipeline. Successful EffectAudit
//! and the exact UsageLinearity stop are the expected outcomes, not execution,
//! W1-FND conformance, or authorization to open a later compiler phase.

use Loom::compiler::linker::Linker;
use Loom::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
use Loom::compiler::pipeline::{
    BackendCompilationPipelineError, BackendPipelineStage, CompilationSession, CompilerPipeline,
    CompilerPipelineError, CompilerPipelineStage, EffectAuditPipelineError,
    EffectAuditPipelineStage, EffectAuditedCompilation, NativeCompilerPipelineError,
    NativeCompilerPipelineStage,
};
use Loom::pcg::module::DefinitionKind;
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::pcg::primitive::PrimitiveId;
use std::path::PathBuf;

const IDENTITY: &str = "lir/identity.loom";
const CONCRETE_IDENTITY: &str = "foundation_source_boundary/concrete_identity.loom";
const FORWARD_CALL: &str = "lir/forward_call.loom";
const COMPOSE_ORDER: &str = "lir/compose_order.loom";
const MAKE_ADDER: &str = "lir/make_adder.loom";
const COMPOSE_REVERSED: &str = "foundation_source_boundary/compose_reversed.loom";
const MALFORMED: &str = "foundation_source_boundary/malformed.loom";

fn fixture_path(fixture: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
}

fn link_fresh(fixture: &str) -> MonomorphizedMonoCatProgram {
    let path = fixture_path(fixture);
    Linker::new()
        .link_unclassified(path.to_str().expect("fixture path must be UTF-8"))
        .unwrap_or_else(|error| panic!("{fixture}: source linking failed before audit: {error:#}"))
}

fn assert_same_audit(
    expected: &EffectAuditedCompilation,
    actual: &EffectAuditedCompilation,
    fixture: &str,
    request: &str,
) {
    // Compare every byte, but avoid dumping potentially large identities on failure.
    assert!(
        expected.program_identity_bytes() == actual.program_identity_bytes(),
        "{fixture}: {request} changed the complete published program identity"
    );
    assert!(
        expected.evidence_manifest_bytes() == actual.evidence_manifest_bytes(),
        "{fixture}: {request} changed the complete published evidence manifest"
    );
    assert_eq!(
        expected.completed_component_count(),
        actual.completed_component_count(),
        "{fixture}: {request} completed-component census"
    );
    assert_eq!(
        expected.definition_binding_count(),
        actual.definition_binding_count(),
        "{fixture}: {request} definition-binding census"
    );
    assert_eq!(
        expected.final_record_count(),
        actual.final_record_count(),
        "{fixture}: {request} final-record census"
    );
    assert_eq!(
        expected.readiness_counts(),
        actual.readiness_counts(),
        "{fixture}: {request} complete readiness census"
    );
    assert_eq!(
        expected.aggregate_work(),
        actual.aggregate_work(),
        "{fixture}: {request} aggregate audit work"
    );
}

fn assert_complete_audit_census(
    audited: &EffectAuditedCompilation,
    fixture: &str,
    expected_definitions: usize,
) {
    assert!(
        !audited.program_identity_bytes().is_empty(),
        "{fixture}: published an empty program identity"
    );
    assert!(
        !audited.evidence_manifest_bytes().is_empty(),
        "{fixture}: published an empty evidence manifest"
    );
    assert!(audited.completed_component_count() > 0);
    assert_eq!(
        audited.definition_binding_count(),
        expected_definitions,
        "{fixture}: every linked definition must retain an audit binding"
    );
    assert_eq!(
        audited.final_record_count(),
        0,
        "{fixture}: unexpected caller-authored operational contract records"
    );
    assert!(audited.aggregate_work() > 0);
    let readiness = audited.readiness_counts();
    assert_eq!(readiness[4], audited.completed_component_count());
    assert_eq!(readiness[5], expected_definitions);
    assert_eq!(readiness[6], expected_definitions);
    assert_eq!(readiness[7], audited.final_record_count());
    assert_eq!(&readiness[8..11], &[0, 0, 0]);
    assert_eq!(readiness[11], audited.aggregate_work());
}

fn audit_source(
    pipeline: &CompilerPipeline<'_>,
    fixture: &str,
    expected_definitions: usize,
) -> EffectAuditedCompilation {
    let program = link_fresh(fixture);
    assert_eq!(
        program.module().definitions.len(),
        expected_definitions,
        "{fixture}: source definitions and generated closure helpers"
    );
    let audited = pipeline
        .audit_effects(program)
        .unwrap_or_else(|error| panic!("{fixture}: public pipeline audit failed: {error:#}"));
    assert_complete_audit_census(&audited, fixture, expected_definitions);
    audited
}

fn assert_usage_stop(
    error: CompilerPipelineError,
    expected: &EffectAuditedCompilation,
    fixture: &str,
    request: &str,
) {
    assert_eq!(
        error.stage(),
        CompilerPipelineStage::UsageLinearityAudit,
        "{fixture}: {request} failed at an earlier or later stage: {error}"
    );
    let retained = error
        .effect_audited()
        .unwrap_or_else(|| panic!("{fixture}: {request} lost the completed audit"));
    assert_same_audit(expected, retained, fixture, request);
    match error {
        CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited } => {
            assert_same_audit(expected, &effect_audited, fixture, request);
        }
        other => panic!("{fixture}: {request} returned the wrong error variant: {other}"),
    }
}

fn assert_current_source_boundary(fixture: &str, expected_definitions: usize) {
    let path = fixture_path(fixture);
    let baseline = Linker::new()
        .link_effect_audited(path.to_str().expect("fixture path must be UTF-8"))
        .unwrap_or_else(|error| panic!("{fixture}: canonical source audit failed: {error:#}"));
    let program = link_fresh(fixture);
    assert_eq!(
        program.module().definitions.len(),
        expected_definitions,
        "{fixture}: source definitions and generated closure helpers"
    );
    assert_eq!(
        baseline.definition_binding_count(),
        expected_definitions,
        "{fixture}: every linked definition must retain an audit binding"
    );
    assert!(baseline.completed_component_count() > 0);
    // These sources contain no caller-authored operational contract declarations.
    assert_eq!(baseline.final_record_count(), 0);
    assert!(baseline.aggregate_work() > 0);
    let readiness = baseline.readiness_counts();
    assert_eq!(readiness[4], baseline.completed_component_count());
    assert_eq!(readiness[5], expected_definitions);
    assert_eq!(readiness[6], expected_definitions);
    assert_eq!(readiness[7], baseline.final_record_count());
    assert_eq!(&readiness[8..11], &[0, 0, 0]);
    assert_eq!(readiness[11], baseline.aggregate_work());

    let session = CompilationSession::host_default();
    let pipeline = CompilerPipeline::new(&session);
    let audited = pipeline
        .audit_effects(program)
        .unwrap_or_else(|error| panic!("{fixture}: public pipeline audit failed: {error:#}"));
    assert_same_audit(&baseline, &audited, fixture, "audit_effects");

    // Each consuming request starts from a newly linked real source program.
    let lir_error = match pipeline.lower_to_lir(link_fresh(fixture)) {
        Ok(_) => panic!("{fixture}: production unexpectedly published LIR"),
        Err(error) => error,
    };
    assert_usage_stop(lir_error, &baseline, fixture, "lower_to_lir");

    let backend_error = match pipeline.compile_to_backend_legal(link_fresh(fixture)) {
        Ok(_) => panic!("{fixture}: production unexpectedly published backend-legal LIR"),
        Err(error) => error,
    };
    assert_eq!(backend_error.stage(), BackendPipelineStage::MonoCatToLir);
    match backend_error {
        BackendCompilationPipelineError::MonoCatToLir(error) => {
            assert_usage_stop(error, &baseline, fixture, "compile_to_backend_legal");
        }
        other => panic!("{fixture}: backend request crossed the semantic stop: {other}"),
    }

    let jit_error = match pipeline.compile_jit(link_fresh(fixture)) {
        Ok(_) => panic!("{fixture}: production unexpectedly published a JIT artifact"),
        Err(error) => error,
    };
    assert_eq!(jit_error.stage(), NativeCompilerPipelineStage::MonoCatToLir);
    match jit_error {
        NativeCompilerPipelineError::BackendLegal(
            BackendCompilationPipelineError::MonoCatToLir(error),
        ) => assert_usage_stop(error, &baseline, fixture, "compile_jit"),
        other => panic!("{fixture}: JIT request crossed the semantic stop: {other}"),
    }
}

#[test]
fn concrete_identity_source_reaches_effect_audited_and_preserves_usage_stop() {
    // The original identity body is retained. Its call with literal 42 grounds
    // both sides of x -> x as I64 through ordinary inference, without a primitive.
    let program = link_fresh(CONCRETE_IDENTITY);
    assert!(
        program
            .module()
            .graph
            .nodes
            .values()
            .any(|node| matches!(node, MonoCatNode::CatEval { .. }))
    );
    assert!(
        program
            .module()
            .graph
            .nodes
            .values()
            .all(|node| !matches!(node, MonoCatNode::CatPrimitive { .. }))
    );
    assert_current_source_boundary(CONCRETE_IDENTITY, 3);
}

fn assert_unconstrained_identity_error(error: &EffectAuditPipelineError) {
    assert_eq!(
        error.stage(),
        EffectAuditPipelineStage::SemanticSignatureDerivation
    );
    let diagnostic = error.to_string();
    let variables = diagnostic
        .strip_prefix(concat!(
            "effect-audit pipeline failed during SemanticSignatureDerivation: ",
            "cannot derive an exact semantic type for output of 'id': ",
            "Callable { domain: Variable("
        ))
        .unwrap_or_else(|| panic!("wrong unconstrained-identity rejection: {diagnostic}"));
    let (domain, codomain) = variables
        .split_once("), codomain: Variable(")
        .expect("identity must retain an unresolved callable domain and codomain");
    let codomain = codomain
        .strip_suffix(") }")
        .expect("unexpected unresolved callable shape");
    // Solver-local variable ordinals may change; their equality expresses x -> x.
    assert!(domain.parse::<usize>().is_ok());
    assert_eq!(domain, codomain);
}

fn assert_unconstrained_compiler_rejection(error: CompilerPipelineError, request: &str) {
    assert_eq!(
        error.stage(),
        CompilerPipelineStage::EffectAudit,
        "{request}: rejection moved away from EffectAudit"
    );
    assert!(
        error.effect_audited().is_none(),
        "{request}: rejected input published EffectAudited authority"
    );
    match error {
        CompilerPipelineError::EffectAudit(error) => assert_unconstrained_identity_error(&error),
        other => panic!("{request}: unconstrained identity returned the wrong stage: {other}"),
    }
}

#[test]
fn unconstrained_identity_is_rejected_at_semantic_signature_derivation() {
    let path = fixture_path(IDENTITY);
    let source_error = Linker::new()
        .link_effect_audited(path.to_str().expect("fixture path must be UTF-8"))
        .expect_err("unconstrained identity must not publish an audit");
    assert_unconstrained_identity_error(
        source_error
            .downcast_ref::<EffectAuditPipelineError>()
            .expect("canonical linking must fail specifically within the audit pipeline"),
    );

    let session = CompilationSession::host_default();
    let pipeline = CompilerPipeline::new(&session);
    let audit_error = pipeline
        .audit_effects(link_fresh(IDENTITY))
        .expect_err("unconstrained identity must fail semantic derivation");
    let lir_error = match pipeline.lower_to_lir(link_fresh(IDENTITY)) {
        Ok(_) => panic!("unconstrained identity unexpectedly published LIR"),
        Err(error) => error,
    };
    for (request, error) in [("audit_effects", audit_error), ("lower_to_lir", lir_error)] {
        assert_unconstrained_compiler_rejection(error, request);
    }
}

#[test]
fn reused_pipeline_drops_authority_and_recovers_after_rejected_input() {
    let session = CompilationSession::host_default();
    let pipeline = CompilerPipeline::new(&session);

    let first = audit_source(&pipeline, COMPOSE_ORDER, 2);
    assert_eq!(
        scalar_primitive_order(COMPOSE_ORDER),
        [PrimitiveId::I64MulChecked, PrimitiveId::I64AddChecked]
    );
    let first_identity = first.program_identity_bytes().to_vec();
    let first_manifest = first.evidence_manifest_bytes().to_vec();
    drop(first);

    let rejection = pipeline
        .audit_effects(link_fresh(IDENTITY))
        .expect_err("rejected input between successes must not publish an audit");
    assert_unconstrained_compiler_rejection(rejection, "reused audit_effects");

    let second = audit_source(&pipeline, MAKE_ADDER, 9);
    assert_ne!(
        first_identity.as_slice(),
        second.program_identity_bytes(),
        "distinct source programs reused stale program identity"
    );
    assert_ne!(
        first_manifest.as_slice(),
        second.evidence_manifest_bytes(),
        "distinct definition censuses reused stale evidence"
    );

    let lir_error = match pipeline.lower_to_lir(link_fresh(MAKE_ADDER)) {
        Ok(_) => panic!("production unexpectedly published LIR after repeated use"),
        Err(error) => error,
    };
    assert_usage_stop(lir_error, &second, MAKE_ADDER, "reused lower_to_lir");
}

#[test]
fn reused_pipeline_retains_live_first_audit_across_rejection_and_distinct_success() {
    let first_path = fixture_path(COMPOSE_ORDER);
    let expected_first = Linker::new()
        .link_effect_audited(
            first_path
                .to_str()
                .expect("first fixture path must be UTF-8"),
        )
        .unwrap_or_else(|error| {
            panic!("{COMPOSE_ORDER}: canonical source audit failed: {error:#}")
        });
    assert_complete_audit_census(&expected_first, COMPOSE_ORDER, 2);

    let third_path = fixture_path(COMPOSE_REVERSED);
    let expected_third = Linker::new()
        .link_effect_audited(
            third_path
                .to_str()
                .expect("third fixture path must be UTF-8"),
        )
        .unwrap_or_else(|error| {
            panic!("{COMPOSE_REVERSED}: canonical source audit failed: {error:#}")
        });
    assert_complete_audit_census(&expected_third, COMPOSE_REVERSED, 2);
    assert_eq!(
        &expected_first.readiness_counts()[..11],
        &expected_third.readiness_counts()[..11],
        "equal-shape sources must exercise the same structural readiness census"
    );
    // Aggregate work (slot 11) can differ with the exact source/identity bytes.
    // The later per-subject comparisons still require every slot and all bytes.
    assert_ne!(
        expected_first.program_identity_bytes(),
        expected_third.program_identity_bytes(),
        "opposite compositions must retain distinct published identities"
    );
    assert_eq!(
        scalar_primitive_order(COMPOSE_ORDER),
        [PrimitiveId::I64MulChecked, PrimitiveId::I64AddChecked]
    );
    assert_eq!(
        scalar_primitive_order(COMPOSE_REVERSED),
        [PrimitiveId::I64AddChecked, PrimitiveId::I64MulChecked]
    );

    let session = CompilationSession::host_default();
    let pipeline = CompilerPipeline::new(&session);
    let first = audit_source(&pipeline, COMPOSE_ORDER, 2);
    assert_same_audit(
        &expected_first,
        &first,
        COMPOSE_ORDER,
        "initial retained audit",
    );

    let rejection = pipeline
        .audit_effects(link_fresh(IDENTITY))
        .expect_err("rejected input between live successes must not publish an audit");
    assert_unconstrained_compiler_rejection(rejection, "live retained audit_effects");

    let third = audit_source(&pipeline, COMPOSE_REVERSED, 2);
    assert_same_audit(
        &expected_first,
        &first,
        COMPOSE_ORDER,
        "retained across rejection and later success",
    );
    assert_same_audit(
        &expected_third,
        &third,
        COMPOSE_REVERSED,
        "independent later success",
    );
}

#[test]
fn fresh_pipeline_after_drop_and_rejection_preserves_backend_stops() {
    let (first_identity, first_manifest) = {
        let session = CompilationSession::host_default();
        let pipeline = CompilerPipeline::new(&session);
        let first = audit_source(&pipeline, CONCRETE_IDENTITY, 3);
        let identity = first.program_identity_bytes().to_vec();
        let manifest = first.evidence_manifest_bytes().to_vec();
        drop(first);

        let rejection = match pipeline.lower_to_lir(link_fresh(IDENTITY)) {
            Ok(_) => panic!("rejected input between successes unexpectedly published LIR"),
            Err(error) => error,
        };
        assert_unconstrained_compiler_rejection(rejection, "pre-fresh lower_to_lir");
        (identity, manifest)
    };

    let fresh_session = CompilationSession::host_default();
    let fresh_pipeline = CompilerPipeline::new(&fresh_session);
    let second = audit_source(&fresh_pipeline, COMPOSE_REVERSED, 2);
    assert_eq!(
        scalar_primitive_order(COMPOSE_REVERSED),
        [PrimitiveId::I64AddChecked, PrimitiveId::I64MulChecked]
    );
    assert_ne!(
        first_identity.as_slice(),
        second.program_identity_bytes(),
        "fresh context reused the dropped program identity"
    );
    assert_ne!(
        first_manifest.as_slice(),
        second.evidence_manifest_bytes(),
        "fresh context reused the dropped evidence manifest"
    );

    let backend_error = fresh_pipeline
        .compile_to_backend_legal(link_fresh(COMPOSE_REVERSED))
        .expect_err("production unexpectedly published backend-legal LIR after repeated use");
    assert_eq!(backend_error.stage(), BackendPipelineStage::MonoCatToLir);
    match backend_error {
        BackendCompilationPipelineError::MonoCatToLir(error) => assert_usage_stop(
            error,
            &second,
            COMPOSE_REVERSED,
            "fresh compile_to_backend_legal",
        ),
        other => panic!("fresh backend request crossed the semantic stop: {other}"),
    }

    let jit_error = fresh_pipeline
        .compile_jit(link_fresh(COMPOSE_REVERSED))
        .expect_err("production unexpectedly published a JIT artifact after repeated use");
    assert_eq!(jit_error.stage(), NativeCompilerPipelineStage::MonoCatToLir);
    match jit_error {
        NativeCompilerPipelineError::BackendLegal(
            BackendCompilationPipelineError::MonoCatToLir(error),
        ) => assert_usage_stop(error, &second, COMPOSE_REVERSED, "fresh compile_jit"),
        other => panic!("fresh JIT request crossed the semantic stop: {other}"),
    }
}

#[test]
fn forward_call_source_reaches_effect_audited_and_preserves_usage_stop() {
    assert_current_source_boundary(FORWARD_CALL, 5);
}

#[test]
fn compose_order_source_reaches_effect_audited_and_preserves_usage_stop() {
    assert_current_source_boundary(COMPOSE_ORDER, 2);
}

#[test]
fn make_adder_source_reaches_effect_audited_and_preserves_usage_stop() {
    assert_current_source_boundary(MAKE_ADDER, 9);
}

// Finite inspection of the two scalar composition fixtures, not an interpreter.
// Follow composition inner-first and fanout left-first; unsupported shapes fail.
fn scalar_primitive_order(fixture: &str) -> Vec<PrimitiveId> {
    let program = link_fresh(fixture);
    let module = program.module();
    let mut closures = module
        .definitions
        .iter()
        .filter(|(_, definition)| definition.kind == DefinitionKind::Closure);
    let root = closures
        .next()
        .expect("scalar fixture must have its generated closure")
        .1
        .root;
    assert!(closures.next().is_none(), "scalar fixture has one closure");
    let mut pending = vec![root];
    let mut order = Vec::new();
    let mut visited_occurrences = 0;
    while let Some(node) = pending.pop() {
        visited_occurrences += 1;
        assert!(
            visited_occurrences <= 128,
            "scalar fixture exceeded its finite inspection bound"
        );
        match module.graph.get_node(node).expect("linked node must exist") {
            MonoCatNode::CatCompose { outer, inner } => {
                pending.push(*outer);
                pending.push(*inner);
            }
            MonoCatNode::CatFanout { left, right } => {
                pending.push(*right);
                pending.push(*left);
            }
            MonoCatNode::CatPrimitive { primitive, arity } => {
                assert_eq!(*arity, 2);
                order.push(*primitive);
            }
            MonoCatNode::CatIdentity
            | MonoCatNode::CatFst
            | MonoCatNode::CatSnd
            | MonoCatNode::CatUnit
            | MonoCatNode::CatConstant(_) => {}
            other => panic!("{fixture}: unsupported scalar inspection shape: {other:?}"),
        }
    }
    order
}

#[test]
fn asymmetric_compositions_retain_linked_order_at_the_current_audit_boundary() {
    assert_eq!(
        scalar_primitive_order(COMPOSE_ORDER),
        [PrimitiveId::I64MulChecked, PrimitiveId::I64AddChecked]
    );
    assert_eq!(
        scalar_primitive_order(COMPOSE_REVERSED),
        [PrimitiveId::I64AddChecked, PrimitiveId::I64MulChecked]
    );
    // The original fixture's full route is covered above; the reverse is a
    // second positive source with the same definition/helper census.
    assert_current_source_boundary(COMPOSE_REVERSED, 2);
    // No cross-file identity inequality is used as an order oracle: current
    // V4 canonical source identities also retain physical source provenance.
}

#[test]
fn malformed_real_source_is_rejected_before_effect_audit_or_usage_stop() {
    let path = fixture_path(MALFORMED);
    let source = path.to_str().expect("fixture path must be UTF-8");
    let linked_error = Linker::new()
        .link_unclassified(source)
        .expect_err("malformed source must not produce a monomorphized program");
    let audited_error = Linker::new()
        .link_effect_audited(source)
        .expect_err("malformed source must not publish an audit");
    for error in [linked_error, audited_error] {
        let message = error.to_string();
        assert!(
            message.starts_with("Failed to parse "),
            "wrong rejection: {error:#}"
        );
        assert!(
            message.contains("malformed.loom"),
            "wrong source: {error:#}"
        );
        assert!(
            message.ends_with("(1 error(s))"),
            "wrong parse failure: {error:#}"
        );
        assert!(error.downcast_ref::<EffectAuditPipelineError>().is_none());
        assert!(error.downcast_ref::<CompilerPipelineError>().is_none());
    }
}
