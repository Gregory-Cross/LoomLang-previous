//! External normal-library source-to-V4-CM/audit/production-stop discriminator.
//! Run with an actual .loom file and either `scalar` or `capturing`.
use Loom::compiler::callable_materialization::CallableMaterialization;
use Loom::compiler::linker::Linker;
use Loom::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use Loom::compiler::pipeline::{
    CompilationSession, CompilerPipeline, CompilerPipelineError, CompilerPipelineStage,
};
use Loom::compiler::semantic_signature;
use Loom::pcg::callable_topology::CallableEdge;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 3 || !matches!(args[2].as_str(), "scalar" | "capturing") {
        return Err("expected textual_source_probe FILE.loom scalar|capturing".into());
    }
    let path = &args[1];
    let mode = &args[2];
    // This is the ordinary textual frontend, not a constructed MonoCat fixture.
    let parsed = Linker::new().link_unclassified(path)?;
    let typed = semantic_signature::derive(EvidenceErasedMonoCatProgram::validate(parsed)?)?;
    let materialized = CallableMaterialization::run(typed)?;
    let topology = materialized.callable_topology();
    assert!(
        topology
            .canonical_bytes()
            .starts_with(b"LOOM\0CALLABLE_TOPOLOGY\0V4")
    );
    assert!(!materialized.module().definitions.is_empty());
    let mut protocol_count = 0;
    for (definition, _) in &materialized.module().definitions {
        assert!(topology.canonical_definition_identity(definition).is_some());
        assert!(topology.scc_for_definition(definition).is_some());
        // Ordinary static definitions need no first-class callable protocol.
        if let Some(protocol) = materialized.module().callable_signatures.by_definition[definition]
        {
            assert!(topology.canonical_protocol_identity(protocol).is_some());
            protocol_count += 1;
        }
    }
    assert!(
        protocol_count > 0,
        "these fixtures must exercise a real protocol"
    );
    let capturing = topology
        .constructions()
        .values()
        .any(|construction| !construction.ordered_logical_captures.is_empty());
    let indirect = topology
        .call_sites()
        .values()
        .any(|site| matches!(site.edge, CallableEdge::Indirect { .. }));
    if mode == "capturing" {
        assert!(
            capturing,
            "capturing case must publish actual logical captures"
        );
        assert!(
            indirect,
            "capturing case must publish an indirect language call"
        );
    }
    // Independently exercise the public source-to-final-audit entry point.
    let audited = Linker::new().link_effect_audited(path)?;
    assert!(!audited.program_identity_bytes().is_empty());
    assert!(!audited.evidence_manifest_bytes().is_empty());
    assert!(audited.definition_binding_count() > 0);
    assert!(audited.completed_component_count() > 0);
    // A constant program legitimately has no final effect records. Nonempty
    // source bindings/components and exact identities establish non-vacuity.
    if mode == "scalar" {
        assert_eq!(audited.final_record_count(), 0);
    }

    let session = CompilationSession::host_default();
    let error = match CompilerPipeline::new(&session)
        .lower_to_lir(Linker::new().link_unclassified(path)?)
    {
        Err(error) => error,
        Ok(_) => panic!("normal production must not publish LIR before UsageLinearity"),
    };
    assert_eq!(error.stage(), CompilerPipelineStage::UsageLinearityAudit);
    match error {
        CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited } => {
            assert_eq!(
                audited.final_record_count(),
                effect_audited.final_record_count()
            );
            assert_eq!(
                audited.program_identity_bytes(),
                effect_audited.program_identity_bytes()
            );
            assert_eq!(
                audited.evidence_manifest_bytes(),
                effect_audited.evidence_manifest_bytes()
            );
        }
        other => return Err(format!("wrong production stop: {other:?}").into()),
    }
    println!(
        "TEXTUAL_SOURCE_V4_AUDITED mode={mode} canonical_definitions=true canonical_protocols=true scc_membership=true effect_audit=true stop=UsageLinearityAuditUnavailable capturing={capturing} indirect={indirect}"
    );
    Ok(())
}
