//! CP011-F01: a nested lambda that captures an enclosing non-root recursive
//! lambda passes the I2A census, completes the production effect audit, and
//! gets the path-only route's test-only back-end outcome. These admission and
//! refusal controls compile on the parent; the row controls are separate.

use super::*;
use crate::codegen::native_jit::{self, ExecutionOutcome, NativeScalar};
use crate::compiler::categorical_egraph::CategoricalEGraphConfig;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::pipeline::{
    BackendRegressionPipeline, CompilationSession, CompilerPipeline, CompilerPipelineError,
    CompilerPipelineStage,
};
use crate::compiler::semantic_signature;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::sync::atomic::{AtomicU64, Ordering};

// The G094-F01 fixtures (categorical_elaboration/g094_f01_tests.rs), byte for byte.
pub(super) const NAMED: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{k, fn{inner, {y}, loop{y}}, k{sub{x, 1}}}}}, f{n}}}";
pub(super) const ANONYMOUS: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{k, fn{_, {y}, loop{y}}, k{sub{x, 1}}}}}, f{n}}}";
pub(super) const ALIAS: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{saved, loop, let{k, fn{inner, {y}, saved{y}}, k{sub{x, 1}}}}}}, f{n}}}";
// NAMED with a counting body, so the executed result depends on every level.
pub(super) const COUNTING: &str = "fn{main, {n}, let{f, fn{loop, {x}, if{eq{x, 0}, 0, let{k, fn{inner, {y}, add{1, loop{y}}}, k{sub{x, 1}}}}}, f{n}}}";

pub(super) fn on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("cp011-f01".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("CP011-F01 test thread")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}

/// Links one owned copy of `text`, with the I2A context or path-only.
pub(super) fn link(text: &str, with_context: bool) -> MonomorphizedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "loom_cp011_f01_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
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
    let linker = Linker::new();
    let program = if with_context {
        linker.link_unclassified_with_source_identity(path.to_str().unwrap(), context())
    } else {
        linker.link_unclassified(path.to_str().unwrap())
    }
    .unwrap_or_else(|error| panic!("link: {error:#}"));
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    program
}

/// The I2A route through semantic derivation, whose local reconstruction runs
/// the census.
pub(super) fn typed(text: &str) -> SemanticallyTypedMonoCatProgram {
    let program = link(text, true);
    assert_eq!(
        program.module().source_identity_context.as_ref(),
        Some(&context())
    );
    let erased = EvidenceErasedMonoCatProgram::validate(program)
        .unwrap_or_else(|error| panic!("evidence erasure: {error:?}"));
    let typed = semantic_signature::derive(erased)
        .unwrap_or_else(|error| panic!("semantic derivation: {error:#}"));
    independently_validate_module_source_authority(typed.module()).unwrap();
    typed
}

pub(super) fn census(module: &MonoCatModule) -> Result<CheckedSourceTransports, TransportError> {
    reconstruct(module, &mut |_, _| Ok(()))
}

/// Applies one raw change to a clone of the accepted NAMED module and requires
/// the exact first refusal, keeping the original's acceptance.
pub(super) fn refuses(
    label: &str,
    expected: &'static str,
    change: impl FnOnce(&mut MonoCatModule),
) {
    let typed = typed(NAMED);
    let original = typed.module();
    let mut raw = original.clone();
    change(&mut raw);
    assert_eq!(
        census(&raw).err(),
        Some(TransportError::Invalid(expected)),
        "{label}"
    );
    census(original).expect("the original stays accepted");
}

fn session() -> CompilationSession {
    CompilationSession::new(
        SelectedTarget::bootstrap_host(),
        CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
}

/// The production entry stops after the completed effect audit.
fn production_stop(text: &str) {
    let session = session();
    let error = match CompilerPipeline::new(&session).lower_to_lir(link(text, true)) {
        Ok(_) => panic!("production must not publish LIR before UsageLinearity"),
        Err(error) => error,
    };
    assert_eq!(
        error.stage(),
        CompilerPipelineStage::UsageLinearityAudit,
        "the I2A route must complete the effect audit: {error:?}"
    );
    assert!(matches!(
        &error,
        CompilerPipelineError::UsageLinearityAuditUnavailable { .. }
    ));
}

/// P's PC-F01-1: the test-only back end gives the I2A route exactly the
/// path-only route's outcome, and an executed result is the expected one.
fn same_back_end(text: &str, argument: i64, expected: i64) {
    let i2a = execute(text, true, argument, expected);
    let path_only = execute(text, false, argument, expected);
    println!("CP011_F01_BACKEND argument={argument} i2a={i2a:?} path_only={path_only:?}");
    assert_eq!(i2a, path_only);
}

/// The test-only back end: LIR on the interpreter, then the native JIT. A
/// lowering refusal is returned with its stage, for the route comparison.
fn execute(text: &str, with_context: bool, argument: i64, expected: i64) -> Result<i64, String> {
    let program = link(text, with_context);
    let mains: Vec<_> = program
        .module()
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == "main").then_some(id))
        .collect();
    assert_eq!(mains.len(), 1);
    let main = mains[0];
    let session = session();
    let module = match BackendRegressionPipeline::new(&session).lower_to_lir(program) {
        Ok(lowered) => lowered.into_lir(),
        Err(error) => return Err(format!("{:?}: {error:?}", error.stage())),
    };
    let entries: Vec<_> = module
        .functions
        .iter()
        .filter_map(|(id, function)| (function.source_def_id() == Some(main)).then_some(id))
        .collect();
    assert_eq!(entries.len(), 1);
    let entry = entries[0];
    {
        let mut interpreter = Interpreter::validate(&module)
            .unwrap_or_else(|error| panic!("interpreter validation: {error:?}"));
        let result = interpreter
            .call(entry, &[RuntimeValue::I64(argument)])
            .unwrap_or_else(|error| panic!("interpreter execution: {error}"));
        assert_eq!(result.as_slice(), &[RuntimeValue::I64(expected)]);
        interpreter
            .finish()
            .expect("execution must release all owned environments");
    }
    let target = module.selected_target.clone();
    let ownership = OwnershipValidatedLirModule::validate(module)
        .unwrap_or_else(|error| panic!("ownership validation: {error:?}"));
    let legal = legalize_storage(ownership, &target)
        .unwrap_or_else(|error| panic!("storage legalization: {error:?}"));
    let artifact =
        native_jit::compile(legal).unwrap_or_else(|error| panic!("native compilation: {error:?}"));
    let native = artifact
        .invoke(entry, &[NativeScalar::I64(argument)])
        .unwrap_or_else(|error| panic!("native invocation: {error:?}"));
    assert_eq!(
        native,
        ExecutionOutcome::Returned(vec![NativeScalar::I64(expected)])
    );
    Ok(expected)
}

#[test]
fn cp011_f01_named_and_anonymous_pass_the_census_and_reach_the_back_end() {
    on_stack(|| {
        for text in [NAMED, ANONYMOUS, COUNTING] {
            let typed = typed(text);
            census(typed.module()).expect("the census claims the capture binding");
            production_stop(text);
        }
        for (text, argument, expected) in [(NAMED, 4, 0), (ANONYMOUS, 4, 0), (COUNTING, 5, 5)] {
            same_back_end(text, argument, expected);
        }
    });
}

#[test]
fn cp011_f01_alias_is_unchanged() {
    on_stack(|| {
        let typed = typed(ALIAS);
        census(typed.module()).expect("the alias needs no capture binding");
        production_stop(ALIAS);
        same_back_end(ALIAS, 4, 0);
    });
}

#[test]
fn cp011_f01_closure_without_source_claim_still_refuses() {
    on_stack(|| {
        refuses("orphan helper", "unclassified closure definition", |m| {
            // As C2-13: an unreferenced Closure helper with its own body.
            let body = m
                .graph
                .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let added = m.definitions.push(MonoCatDefinition {
                name: "cp011_f01_unreferenced_fix".into(),
                kind: DefinitionKind::Closure,
                user_parameter_count: 1,
                root: body,
                signature: None,
                provenance: SourceAnchor::Synthetic,
            });
            m.graph
                .add_node(MonoCatNode::CatFix { func: added }, SourceAnchor::Synthetic);
        });
    });
}
