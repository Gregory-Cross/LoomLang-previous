//! LATTICE ROUTE (throwaway branch `cloud/lattice-native-route-1`): every
//! repository fixture that reaches the usage audit, sent through the PUBLIC
//! route with the usage-lattice audit in the spike's audit position.
//!
//! Run: `cargo test --locked --test lattice_native_route -- --ignored --nocapture`.
//! Each fixture prints one `ROUTE\t...` line (the TSV in cloud-reports).

use Loom::codegen::native_jit::{ExecutionOutcome, NativeClosureOutcome, NativeScalar};
use Loom::compiler::linker::Linker;
use Loom::compiler::pipeline::{CompilationSession, CompilerPipeline};
use Loom::compiler::usage_lattice::ProtocolGuaranteePolicy;
use Loom::lir::interpreter::{Interpreter, RuntimeValue};
use Loom::pcg::mono_cat_node::MonoCatNode;

const ARGUMENT: i64 = 3;

fn loom_files(root: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            loom_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "loom") {
            found.push(path);
        }
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().chars().take(200).collect::<String>().replace('\t', " ")
}

fn audit_label(pipeline: &CompilerPipeline<'_>, path: &str) -> String {
    let program = Linker::new().link_unclassified(path).unwrap();
    match pipeline.audit_effects(program) {
        Err(_) => "not-effect-audited".into(),
        Ok(effect_audited) => match pipeline.audit_usage(effect_audited) {
            Ok(_) => "accepted".into(),
            Err(refused) => {
                let mut kinds: Vec<&str> = refused.refusal.refusals.iter().map(|r| r.kind()).collect();
                kinds.sort();
                kinds.dedup();
                format!("refused:{}", kinds.join("+"))
            }
        },
    }
}

/// Returns (route outcome, run outcome) for the first policy that accepts.
fn route(path: &str, policy: ProtocolGuaranteePolicy) -> (String, String) {
    let session = CompilationSession::host_default();
    let pipeline = CompilerPipeline::new(&session).with_usage_policy(policy);
    let program = Linker::new().link_unclassified(path).unwrap();
    let module = program.module();
    let Some((main, data)) = module
        .definitions
        .iter()
        .find(|(_, data)| data.name == "main")
        .or_else(|| module.entry_point.map(|id| (id, &module.definitions[id])))
        .or_else(|| module.definitions.iter().next())
    else {
        return ("NO_ENTRY".into(), "-".into());
    };
    let entry_name = data.name.clone();
    let curried = matches!(module.graph.nodes[data.root], MonoCatNode::CatCurry { .. });
    let parameters = usize::from(data.user_parameter_count);
    let effect_audited = match pipeline.audit_effects(program) {
        Ok(value) => value,
        Err(error) => return (format!("STOP\tEffectAudit\t{}", first_line(&format!("{error:?}"))), "-".into()),
    };
    let usage_audited = match pipeline.audit_usage(effect_audited) {
        Ok(value) => value,
        Err(_) => return ("STOP\tUsageLinearityAudit\trefused".into(), "-".into()),
    };
    let lowered = match pipeline.lower_usage_audited(usage_audited) {
        Ok(value) => value,
        Err(error) => {
            return (
                format!("STOP\t{:?}\t{}", error.stage(), first_line(&format!("{error:?}"))),
                "-".into(),
            );
        }
    };
    let Some(entry) = lowered
        .lir()
        .functions
        .iter()
        .find(|(_, function)| function.source_def_id() == Some(main))
        .map(|(id, _)| id)
    else {
        return ("STOP\tEntryLookup\tentry has no LIR function".into(), "-".into());
    };
    let arguments: Vec<NativeScalar> = vec![NativeScalar::I64(ARGUMENT); parameters];

    // Interpreter first, on the published LIR.
    let interpreted: Result<Vec<RuntimeValue>, String> = (|| {
        let mut interpreter = Interpreter::validate(lowered.lir()).map_err(|e| format!("validate: {e}"))?;
        let initial = interpreter.call(entry, &[]).map_err(|e| format!("initializer: {e}"))?;
        if !curried || parameters == 0 {
            return Ok(initial.to_vec());
        }
        let mut environment = match initial.as_slice() {
            [RuntimeValue::Environment(environment)] => *environment,
            other => return Err(format!("initializer returned {other:?}")),
        };
        for stage in 0..parameters {
            let RuntimeValue::Function(code) = interpreter.heap.environments[environment].captures[0] else {
                return Err(format!("stage {stage} closure has no code"));
            };
            let values = interpreter
                .call(code, &[RuntimeValue::Environment(environment), RuntimeValue::I64(ARGUMENT)])
                .map_err(|e| format!("stage {stage}: {e}"))?;
            if stage + 1 == parameters {
                return Ok(values.to_vec());
            }
            environment = match values.as_slice() {
                [RuntimeValue::Environment(next)] => *next,
                other => return Err(format!("stage {stage} returned {other:?}")),
            };
        }
        unreachable!()
    })();

    let validated = match lowered.validate_lir() {
        Ok(value) => value,
        Err(error) => return (format!("STOP\tLirValidation\t{}", first_line(&format!("{error:?}"))), "-".into()),
    };
    let legal = match validated.legalize() {
        Ok(value) => value,
        Err(error) => return (format!("STOP\tStorageLegalization\t{}", first_line(&format!("{error:?}"))), "-".into()),
    };
    let native = match legal.compile_jit() {
        Ok(value) => value,
        Err(error) => return (format!("STOP\tNativeCompilation\t{}", first_line(&format!("{error:?}"))), "-".into()),
    };
    let artifact = native.jit_artifact();
    let outcome: Result<ExecutionOutcome, String> = if !curried || parameters == 0 {
        artifact.invoke(entry, &[]).map_err(|e| format!("invoke: {e:?}"))
    } else {
        (|| {
            let mut closure = match artifact.create_closure(entry, &[]).map_err(|e| format!("{e:?}"))? {
                NativeClosureOutcome::Returned(handle) => handle,
                other => return Err(format!("initializer: {other:?}")),
            };
            for _ in 1..parameters {
                closure = match closure
                    .invoke_closure(&[NativeScalar::I64(ARGUMENT)])
                    .map_err(|e| format!("{e:?}"))?
                {
                    NativeClosureOutcome::Returned(handle) => handle,
                    other => return Err(format!("stage: {other:?}")),
                };
            }
            closure.invoke(&[NativeScalar::I64(ARGUMENT)]).map_err(|e| format!("{e:?}"))
        })()
    };
    let compared = match (&outcome, &interpreted) {
        (Ok(ExecutionOutcome::Returned(values)), Ok(expected)) => {
            let native: Vec<RuntimeValue> = values
                .iter()
                .map(|value| match value {
                    NativeScalar::I64(value) => RuntimeValue::I64(*value),
                    NativeScalar::Bool(value) => RuntimeValue::I64(i64::from(*value)),
                })
                .collect();
            if &native == expected { "EQUAL" } else { "DIFFERENT" }
        }
        (Ok(_), Err(_)) => "BOTH_NON_RETURN_OR_INTERPRETER_ERROR",
        _ => "NOT_COMPARED",
    };
    (
        format!("NATIVE_COMPILED\t-\tentry={entry_name} params={parameters}"),
        format!(
            "{compared}\tnative={}\tinterpreter={}",
            first_line(&format!("{outcome:?}")),
            first_line(&format!("{interpreted:?}"))
        ),
    )
}

#[test]
#[ignore = "census over all fixtures; run explicitly"]
fn lattice_public_route_census() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for directory in [
        "tests/fixtures",
        "tools/tests/semantic_boundary",
        "src/compiler/categorical_elaboration/fixtures",
        "src/pcg/phases/binding/fixtures",
        "src/compiler/backend_regression/fixtures",
        "src/compiler/g080_f02_tests",
    ] {
        loom_files(&root.join(directory), &mut files);
    }
    std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(move || {
            println!("ROUTE\tfixture\taudit_default\taudit_counterfactual\troute_policy\troute\tstage\tdetail\tcomparison\tnative\tinterpreter");
            for file in &files {
                let relative = file.strip_prefix(root).unwrap().display().to_string();
                let path = file.to_str().unwrap().to_string();
                if Linker::new().link_unclassified(&path).is_err() {
                    continue;
                }
                let line = std::panic::catch_unwind(|| {
                    let session = CompilationSession::host_default();
                    let default = audit_label(&CompilerPipeline::new(&session), &path);
                    if default == "not-effect-audited" {
                        return None;
                    }
                    let counterfactual = audit_label(
                        &CompilerPipeline::new(&session)
                            .with_usage_policy(ProtocolGuaranteePolicy::CounterfactualUnrestricted),
                        &path,
                    );
                    let (policy, label) = if default == "accepted" {
                        (ProtocolGuaranteePolicy::RequiredFlags, "default")
                    } else {
                        (ProtocolGuaranteePolicy::CounterfactualUnrestricted, "counterfactual")
                    };
                    let (routed, run) = route(&path, policy);
                    let routed = if routed.starts_with("NATIVE_COMPILED") {
                        routed
                    } else {
                        routed
                    };
                    let fields: Vec<&str> = routed.splitn(3, '\t').collect();
                    let run_fields = if run == "-" { "-\t-\t-".to_string() } else { run };
                    Some(format!(
                        "{relative}\t{default}\t{counterfactual}\t{label}\t{}\t{}\t{}\t{run_fields}",
                        fields.first().copied().unwrap_or("-"),
                        fields.get(1).copied().unwrap_or("-"),
                        fields.get(2).copied().unwrap_or("-"),
                    ))
                });
                match line {
                    Ok(Some(line)) => println!("ROUTE\t{line}"),
                    Ok(None) => {}
                    Err(_) => println!("ROUTE\t{relative}\t-\t-\t-\tPANICKED\t-\t-\t-\t-\t-"),
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
