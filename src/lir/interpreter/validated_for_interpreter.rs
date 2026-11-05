//! Validate-once for the reference interpreter (the owner's yes of 2026-11-04;
//! Claude D's safety account, reviewed SOUND WITH NOTES by Claude G, card
//! 0145). A `ValidatedForInterpreter` is a receipt that one immutable module
//! passed today's validation and local-sum cleanup derivation, with today's
//! messages. It borrows the module, so the module cannot change while the
//! receipt or any interpreter built from it lives; and `interpreter` takes no
//! module argument, so no other module can be presented. Every check inside an
//! invocation that runs today still runs (per-call admission, the prepared
//! route's replay, target integrity); validation itself runs once, at
//! `validate` (G150-06).
//! `Interpreter::validate` and `validate_with_limits` are unchanged for every
//! existing caller: both paths share one validation, one limits check, one
//! derivation and one fresh-state literal (`Interpreter::fresh`).
//!
//! Test-build attribution (G150-05): `validate` attributes its derivation to
//! the LocalSumCleanup phase, as `validate_with_limits` does. `interpreter`
//! opens no span, so its limits check and fresh state are counted in the
//! caller's span, where today's construction counts them in the Limits and
//! FreshState phases. Compare those two phases with that difference stated.
use super::*;

/// The receipt. Its fields are private and `validate` is its only constructor.
///
/// The borrow is the freeze (G150-02). The module cannot be changed while a
/// receipt lives (E0502), nor moved or dropped while an interpreter built from
/// it lives (E0505). Each `compile_fail` example has a compiling twin that
/// differs only in where the offending line stands.
///
/// ```no_run
/// use Loom::lir::LirModule;
/// use Loom::lir::interpreter::validated_for_interpreter::ValidatedForInterpreter;
/// let mut module = LirModule::new();
/// let receipt = ValidatedForInterpreter::validate(&module).unwrap();
/// let _ = receipt.module();
/// let changed: &mut LirModule = &mut module;
/// let _ = changed;
/// ```
///
/// ```compile_fail,E0502
/// use Loom::lir::LirModule;
/// use Loom::lir::interpreter::validated_for_interpreter::ValidatedForInterpreter;
/// let mut module = LirModule::new();
/// let receipt = ValidatedForInterpreter::validate(&module).unwrap();
/// let changed: &mut LirModule = &mut module;
/// let _ = changed;
/// let _ = receipt.module();
/// ```
///
/// ```no_run
/// use Loom::lir::LirModule;
/// use Loom::lir::interpreter::InterpreterLimits;
/// use Loom::lir::interpreter::validated_for_interpreter::ValidatedForInterpreter;
/// let module = LirModule::new();
/// let receipt = ValidatedForInterpreter::validate(&module).unwrap();
/// let limits = InterpreterLimits { max_call_depth: 1, max_steps: 1 };
/// let interpreter = receipt.interpreter(limits).unwrap();
/// drop(receipt);
/// drop(interpreter);
/// drop(module);
/// ```
///
/// ```compile_fail,E0505
/// use Loom::lir::LirModule;
/// use Loom::lir::interpreter::InterpreterLimits;
/// use Loom::lir::interpreter::validated_for_interpreter::ValidatedForInterpreter;
/// let module = LirModule::new();
/// let receipt = ValidatedForInterpreter::validate(&module).unwrap();
/// let limits = InterpreterLimits { max_call_depth: 1, max_steps: 1 };
/// let interpreter = receipt.interpreter(limits).unwrap();
/// drop(receipt);
/// drop(module);
/// drop(interpreter);
/// ```
#[must_use]
pub struct ValidatedForInterpreter<'a> {
    module: &'a LirModule,
    ownership_report: OwnershipValidationReport,
    local_sum_cleanups: LocalSumCleanups,
}

impl<'a> ValidatedForInterpreter<'a> {
    /// Today's validation, then today's cleanup derivation, with their messages.
    pub fn validate(module: &'a LirModule) -> Result<Self, String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_validation = G126Span::family(G126Family::Validation, G126Phase::Validation);
        // G126-END optional attribution
        let ownership_report = Interpreter::validation_report(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_pass = G126Span::enter(G126Phase::LocalSumCleanup);
        // G126-END optional attribution
        let local_sum_cleanups = Interpreter::derive_local_sum_cleanups(module, &ownership_report)?;
        Ok(Self {
            module,
            ownership_report,
            local_sum_cleanups,
        })
    }

    /// The module this receipt validated.
    pub fn module(&self) -> &'a LirModule {
        self.module
    }

    /// A fresh interpreter for this receipt's module: today's nonzero-limits
    /// check, a copy of the report and cleanup map, and today's fresh state.
    pub fn interpreter(&self, limits: InterpreterLimits) -> Result<Interpreter<'a>, String> {
        Interpreter::check_limits(limits)?;
        Ok(Interpreter::fresh(
            self.module,
            self.ownership_report.clone(),
            self.local_sum_cleanups.clone(),
            limits,
        ))
    }
}

/// T14 (G145-02): a compile-time guard that `LirModule` holds no `Cell`,
/// `RefCell`, `OnceCell` or `UnsafeCell`, which a shared borrow would not
/// freeze. `Mutex`, `RwLock`, atomics and `OnceLock` are `RefUnwindSafe`, so
/// they stay a closure-review item.
const _: fn() = || {
    fn assert_ref_unwind_safe<T: ?Sized + std::panic::RefUnwindSafe>() {}
    assert_ref_unwind_safe::<LirModule>();
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::types::{
        AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature,
        LirType, ParameterOwnership, ResultOwnership,
    };
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    fn normalize(source: &str) -> String {
        source.replace("\r\n", "\n")
    }
    fn limits() -> InterpreterLimits {
        InterpreterLimits {
            max_call_depth: 64,
            max_steps: 10_000,
        }
    }
    /// The interpreter tests' ordinary host identity (interpreter.rs tests,
    /// `ordinary_scalar_identity`), one I64 function.
    fn identity_module() -> (LirModule, LirFunctionId) {
        let mut module = LirModule::new();
        let function = push_identity(&mut module, 0, "ordinary.host_identity");
        (module, function)
    }
    /// G150-04: four identity functions, so the per-function report has
    /// several entries.
    fn several_functions_module() -> LirModule {
        let mut module = LirModule::new();
        for k in 0..4_u32 {
            push_identity(&mut module, k, &format!("ordinary.host_identity_{k}"));
        }
        module
    }
    fn push_identity(module: &mut LirModule, definition: u32, name: &str) -> LirFunctionId {
        let ty = LirType::I64;
        let representation = module.representations.for_lir_type(ty);
        let mut function = LirFunction::new_declared(
            DefId::from_u32(definition),
            name.into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![AbiParameter {
                    ty,
                    representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }],
                returns: smallvec![AbiResult {
                    ty,
                    representation,
                    ownership: ResultOwnership::Trivial,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let parameter =
            builder.append_block_parameter(entry, representation, ty, SourceAnchor::default());
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![parameter],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        module.functions.push(function)
    }
    /// validated.rs's malformed shim (a runtime shim with an empty signature).
    fn push_malformed_shim(module: &mut LirModule) {
        module.functions.push(LirFunction::new_runtime_shim(
            "malformed_after_validation".into(),
            AbiSignature {
                params: smallvec![],
                returns: smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::Synthetic,
        ));
    }
    fn malformed_module() -> LirModule {
        let (mut module, _) = identity_module();
        push_malformed_shim(&mut module);
        module
    }
    /// G145-04: the report has no `PartialEq`, so compare it per function, and
    /// the cleanup map as a sorted list.
    fn same_validation(
        module: &LirModule,
        a: (&OwnershipValidationReport, &LocalSumCleanups),
        b: (&OwnershipValidationReport, &LocalSumCleanups),
    ) -> bool {
        module
            .functions
            .keys()
            .all(|id| a.0.function(id) == b.0.function(id))
            && sorted(a.1) == sorted(b.1)
    }
    fn sorted(map: &LocalSumCleanups) -> Vec<String> {
        let mut rows: Vec<_> = map.iter().collect();
        rows.sort_by_key(|((f, v), _)| (f.index(), v.index()));
        rows.into_iter().map(|row| format!("{row:?}")).collect()
    }
    fn digest_line(module: &LirModule) -> String {
        match ValidatedForInterpreter::validate(module) {
            Ok(receipt) => {
                let functions: Vec<String> = module
                    .functions
                    .keys()
                    .map(|id| format!("{:?}", receipt.ownership_report.function(id)))
                    .collect();
                format!(
                    "OK {:?} {:?}",
                    functions,
                    sorted(&receipt.local_sum_cleanups)
                )
            }
            Err(error) => format!("ERR {error}"),
        }
    }

    // ---------------------------------------- T1, T2, T6b, T11: architecture

    /// T1: only validation makes a receipt: private fields, `validate` the only
    /// constructor, no mutable or consuming accessor, no `Clone`.
    #[test]
    fn t1_only_validation_makes_a_receipt() {
        let source = normalize(include_str!("validated_for_interpreter.rs"));
        let production = source.split_once("#[cfg(test)]\nmod tests {").unwrap().0;
        let fields = production
            .split_once("pub struct ValidatedForInterpreter<'a> {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(!fields.contains("pub"), "{fields}");
        let implementation = production
            .split_once("impl<'a> ValidatedForInterpreter<'a> {")
            .unwrap()
            .1
            .split_once("\n}\n")
            .unwrap()
            .0;
        let fns: Vec<&str> = implementation
            .match_indices("pub fn ")
            .map(|(i, _)| implementation[i + 7..].split('(').next().unwrap())
            .collect();
        assert_eq!(fns, ["validate", "module", "interpreter"]);
        assert_eq!(implementation.matches("fn ").count(), 3);
        assert_eq!(implementation.matches("-> Result<Self, String>").count(), 1);
        for banned in ["_mut", "fn into_", "&mut self", "impl Clone", "derive("] {
            assert!(!production.contains(banned), "{banned}");
        }
        let validate = implementation.split_once("pub fn module").unwrap().0;
        // G150-03: exactly one impl header names the receipt type (a trait impl
        // such as Default or From would add one), and exactly one struct literal
        // builds it, inside `validate`.
        let mut headers = Vec::new();
        let mut offset = 0;
        for line in production.split_inclusive('\n') {
            let trimmed = line.trim_start();
            if trimmed.starts_with("impl") {
                let start = offset + (line.len() - trimmed.len());
                let header = production[start..].split('{').next().unwrap();
                if header.contains("ValidatedForInterpreter") {
                    headers.push(header.trim_end());
                }
            }
            offset += line.len();
        }
        assert_eq!(headers, ["impl<'a> ValidatedForInterpreter<'a>"]);
        assert_eq!(production.matches("Self {").count(), 1);
        assert_eq!(production.matches("ValidatedForInterpreter {").count(), 0);
        assert!(validate.contains("Ok(Self {"));
        assert!(validate.contains("Interpreter::validation_report(module)?"));
        assert!(
            validate.contains("Interpreter::derive_local_sum_cleanups(module, &ownership_report)?")
        );
    }
    /// T2: no other module can be presented: `interpreter` has no module parameter.
    #[test]
    fn t2_interpreter_takes_no_module() {
        let source = normalize(include_str!("validated_for_interpreter.rs"));
        assert!(source.contains(
            "pub fn interpreter(&self, limits: InterpreterLimits) -> Result<Interpreter<'a>, String> {"
        ));
        assert!(source.contains("Interpreter::fresh(\n            self.module,"));
    }
    /// T11: one fresh-state literal, shared by `validate_with_limits`, the
    /// receipt and E1's token; T6b: R-ORDER's documented corner, by source:
    /// `validate_with_limits` checks limits before the derivation, the receipt
    /// derives at `validate` (no limits) and checks limits per `interpreter`.
    #[test]
    fn t11_one_fresh_literal_and_t6b_order() {
        let interpreter = normalize(include_str!("../interpreter.rs"));
        let production = interpreter
            .split_once("\n#[cfg(test)]\nmod tests {")
            .unwrap()
            .0;
        assert_eq!(
            production.matches("heap: InterpreterHeap::new(),").count(),
            1
        );
        let whole = normalize(include_str!("validated_for_interpreter.rs"));
        let receipt = whole.split_once("#[cfg(test)]\nmod tests {").unwrap().0;
        let token = normalize(include_str!("validate_once_for_test.rs"));
        assert_eq!(receipt.matches("InterpreterHeap::new()").count(), 0);
        assert_eq!(token.matches("InterpreterHeap::new()").count(), 0);
        assert!(
            token.contains(
                "Interpreter::fresh(module, ownership_report, local_sum_cleanups, limits)"
            )
        );
        let vwl = production
            .split_once("pub fn validate_with_limits(")
            .unwrap()
            .1
            .split_once("\n    }\n")
            .unwrap()
            .0;
        let at = |s: &str| vwl.find(s).unwrap_or_else(|| panic!("{s}"));
        assert!(at("Self::validation_report(module)?") < at("Self::check_limits(limits)?"));
        assert!(
            at("Self::check_limits(limits)?")
                < at("Self::derive_local_sum_cleanups(module, &ownership_report)?")
        );
        assert!(
            at("Self::derive_local_sum_cleanups(") < at("Ok(Self::fresh(\n            module,")
        );
        let validate = receipt
            .split_once("pub fn validate(")
            .unwrap()
            .1
            .split_once("pub fn module")
            .unwrap()
            .0;
        assert!(!validate.contains("check_limits"));
        let per_use = receipt.split_once("pub fn interpreter(").unwrap().1;
        assert!(
            per_use.find("check_limits(limits)?").unwrap()
                < per_use.find("Interpreter::fresh(").unwrap()
        );
    }

    // ---------------------------------------- T3 to T7: behaviour (cheap)

    /// T3: a changed program gets the full check (validated.rs's pattern).
    #[test]
    fn t3_changed_program_gets_the_full_check() {
        let (mut module, _) = identity_module();
        {
            let receipt = ValidatedForInterpreter::validate(&module).unwrap();
            assert!(std::ptr::eq(receipt.module(), &module));
        }
        push_malformed_shim(&mut module);
        let receipt = ValidatedForInterpreter::validate(&module).err();
        let today = Interpreter::validate(&module).err();
        assert!(receipt.is_some());
        assert_eq!(receipt, today);
        assert!(
            receipt
                .unwrap()
                .starts_with("LIR validation failed before interpretation: ")
        );
    }
    /// T4: the receipt's interpreter behaves as today's, call for call, on the
    /// identity module: equal results, steps, entry state and fault messages,
    /// and equal construction state.
    #[test]
    fn t4_same_behaviour_as_today() {
        let (module, function) = identity_module();
        let receipt = ValidatedForInterpreter::validate(&module).unwrap();
        for k in 0..8_i64 {
            let mut a = Interpreter::validate_with_limits(&module, limits()).unwrap();
            let mut b = receipt.interpreter(limits()).unwrap();
            assert!(same_validation(
                &module,
                (&a.ownership_report, &a.local_sum_cleanups),
                (&b.ownership_report, &b.local_sum_cleanups)
            ));
            assert_eq!(a.limits, b.limits);
            assert_eq!(
                a.p0_s1_entry_state_for_test(),
                b.p0_s1_entry_state_for_test()
            );
            let wrong = [RuntimeValue::Unit];
            assert_eq!(a.call(function, &wrong), b.call(function, &wrong));
            let right = [RuntimeValue::I64(k - 3)];
            assert_eq!(a.call(function, &right), b.call(function, &right));
            assert_eq!(
                a.p0_s1_entry_state_for_test(),
                b.p0_s1_entry_state_for_test()
            );
            assert_eq!(a.steps, b.steps);
            assert_eq!(a.ownership_events.len(), b.ownership_events.len());
            assert_eq!(format!("{:?}", a.finish()), format!("{:?}", b.finish()));
        }
    }
    /// T5: limits parity, and the receipt survives a refusal.
    #[test]
    fn t5_limits_parity() {
        let (module, function) = identity_module();
        let receipt = ValidatedForInterpreter::validate(&module).unwrap();
        for zero in [
            InterpreterLimits {
                max_call_depth: 0,
                max_steps: 1,
            },
            InterpreterLimits {
                max_call_depth: 1,
                max_steps: 0,
            },
        ] {
            let today = Interpreter::validate_with_limits(&module, zero).err();
            assert_eq!(today.as_deref(), Some("interpreter limits must be nonzero"));
            assert_eq!(receipt.interpreter(zero).err(), today);
        }
        let mut again = receipt.interpreter(limits()).unwrap();
        assert_eq!(
            again
                .call(function, &[RuntimeValue::I64(17)])
                .unwrap()
                .as_slice(),
            &[RuntimeValue::I64(17)]
        );
    }
    /// T6: validation-failure parity, repeated in one process (G145-04: any
    /// difference is reported, never retried).
    #[test]
    fn t6_validation_failure_parity() {
        let module = malformed_module();
        let first = Interpreter::validate(&module).err().unwrap();
        for _ in 0..16 {
            assert_eq!(
                ValidatedForInterpreter::validate(&module).err().as_deref(),
                Some(first.as_str())
            );
            assert_eq!(
                Interpreter::validate(&module).err().as_deref(),
                Some(first.as_str())
            );
        }
    }
    /// T7 (in process): the verdict, the report per function and the cleanup
    /// map (sorted) do not depend on the hash seeds: every new map gets new
    /// RandomState keys, and 16 validations of each module agree.
    #[test]
    fn t7_seed_independence_in_process() {
        let (module, _) = identity_module();
        let malformed = malformed_module();
        let several = several_functions_module();
        let (good, bad) = (digest_line(&module), digest_line(&malformed));
        assert!(good.starts_with("OK ") && bad.starts_with("ERR "));
        let many = digest_line(&several);
        assert!(many.starts_with("OK "), "{many}");
        let first = ValidatedForInterpreter::validate(&module).unwrap();
        for _ in 0..16 {
            assert_eq!(digest_line(&module), good);
            assert_eq!(digest_line(&malformed), bad);
            assert_eq!(digest_line(&several), many);
            let again = ValidatedForInterpreter::validate(&module).unwrap();
            assert!(same_validation(
                &module,
                (&first.ownership_report, &first.local_sum_cleanups),
                (&again.ownership_report, &again.local_sum_cleanups)
            ));
        }
    }
    /// T7's child (an ignored helper): prints the digests when spawned by T7's
    /// cross-process check.
    #[test]
    #[ignore = "a helper for t7_seed_independence_across_processes; prints only when spawned by it"]
    fn t7_child_prints_digests() {
        if std::env::var("LOOM_VFI_T7_CHILD").as_deref() != Ok("1") {
            return;
        }
        let (module, _) = identity_module();
        println!("VFI_T7_DIGEST {}", digest_line(&module));
        println!("VFI_T7_DIGEST {}", digest_line(&malformed_module()));
        println!("VFI_T7_DIGEST {}", digest_line(&several_functions_module()));
    }
    /// T7 (across processes): three fresh processes of this test binary print
    /// the same digests as this one.
    #[test]
    #[ignore = "spawns three child processes of the test binary; the measurer runs it"]
    fn t7_seed_independence_across_processes() {
        let (module, _) = identity_module();
        let want = vec![
            digest_line(&module),
            digest_line(&malformed_module()),
            digest_line(&several_functions_module()),
        ];
        let exe = std::env::current_exe().unwrap();
        let name = "lir::interpreter::validated_for_interpreter::tests::t7_child_prints_digests";
        for _ in 0..3 {
            let out = std::process::Command::new(&exe)
                .args([
                    name,
                    "--exact",
                    "--ignored",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env("LOOM_VFI_T7_CHILD", "1")
                .output()
                .unwrap();
            assert!(out.status.success());
            let text = String::from_utf8(out.stdout).unwrap();
            let got: Vec<String> = text
                .lines()
                .filter_map(|l| l.split_once("VFI_T7_DIGEST ").map(|(_, d)| d.to_string()))
                .collect();
            assert_eq!(
                got, want,
                "a difference across processes is reported, not retried"
            );
        }
    }
    /// T10 (cheap): invocations do not change the module: after them a new
    /// receipt equals the first, per function and as a sorted map.
    #[test]
    fn t10_invocations_do_not_change_the_module() {
        let (module, function) = identity_module();
        let first = ValidatedForInterpreter::validate(&module).unwrap();
        for k in 0..8 {
            let mut i = first.interpreter(limits()).unwrap();
            i.call(function, &[RuntimeValue::I64(k)]).unwrap();
        }
        let again = ValidatedForInterpreter::validate(&module).unwrap();
        assert!(same_validation(
            &module,
            (&first.ownership_report, &first.local_sum_cleanups),
            (&again.ownership_report, &again.local_sum_cleanups)
        ));
    }

    // ---------------------------------------- T8, T9, T10, T12 on the pilot receiver (ignored)

    const RECEIVER: &str =
        include_str!("../../../tests/fixtures/loomlab/LL_PDP1_ATTRIBUTION_RECEIVER.loom");
    fn receiver() -> LirModule {
        use std::io::Write;
        struct File(std::path::PathBuf);
        impl Drop for File {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.0);
            }
        }
        let path = std::env::temp_dir().join(format!(
            "loom_vfi_receiver_{}_{}.loom",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(RECEIVER.as_bytes()).unwrap();
        drop(file);
        let file = File(path);
        crate::compiler::linker::Linker::new()
            .link_p0_s1_executable_lir_for_target(
                file.0.to_str().unwrap(),
                crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
                    vec!["claude".into(), "s".into(), "ll_pdp1_receiver".into()],
                    vec!["main".into()],
                    vec![],
                )
                .unwrap(),
                crate::compiler::target_layout::SelectedTarget::bootstrap_host()
                    .with_private_p0_s1_runtime()
                    .unwrap(),
                crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                    path_states: 512,
                    steps: 2_097_152,
                },
            )
            .unwrap()
    }
    fn receiver_limits() -> InterpreterLimits {
        InterpreterLimits {
            max_call_depth: 1_024,
            max_steps: 2_000_000,
        }
    }
    /// G's driver's lifecycle, steps 3 to 8 (R2 section 8), mode 0 only (the
    /// baseline; no certified call): outputs, cleanup results and steps.
    fn run_receiver(mut i: Interpreter<'_>, module: &LirModule) -> String {
        let table: Vec<i64> = (0..25)
            .map(|k| if k / 5 == k % 5 { 0 } else { 1 })
            .collect();
        let task1 = [0_i64, 3, 1_000];
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
        let initialized = i.initialize_p0_s1_root(
            initializer,
            crate::lir::types::P0S1Profile {
                root_records: 1,
                setup_request_bytes: 1024,
                payload_request_bytes: 0,
                initialization_words: 0,
                terminal_records: 1,
            },
        );
        let (entry, environment) = match initialized.as_deref() {
            Ok(
                [
                    RuntimeValue::Function(entry),
                    environment @ RuntimeValue::Environment(_),
                ],
            ) => (*entry, environment.clone()),
            other => return format!("initialize: {other:?}"),
        };
        let setup = match i.p0_s1_setup_request(entry, 3) {
            Ok(setup) => setup,
            Err(e) => return format!("setup: {e}"),
        };
        let profile = crate::lir::types::P0S1Profile {
            root_records: 3,
            setup_request_bytes: setup + 8 + 14 * 16,
            payload_request_bytes: (8 * (25 + 3 + 1)).try_into().unwrap(),
            initialization_words: (2 * 25 + 2 * 3 + 1).try_into().unwrap(),
            terminal_records: 3,
        };
        let executed = i.execute_with_p0_s2_tasks(
            entry,
            &[environment.clone(), RuntimeValue::I64(1)],
            profile,
            &[table.as_slice(), task1.as_slice()],
        );
        let receipt = i
            .p0_s1_receipt()
            .map(|r| (r.published_roots, r.released_roots, r.live_roots));
        let release = i.release_root(&environment);
        let finish = format!("{:?}", i.finish());
        format!(
            "{executed:?} {receipt:?} {release:?} {finish} steps {}",
            i.p0_s1_entry_state_for_test().0
        )
    }
    fn entered(report: &Option<crate::lir::attribution::Report>, family: usize) -> u64 {
        report.as_ref().unwrap().buckets[family]
            [crate::lir::attribution::Phase::PrivateCorrespondence as usize]
            .entered
    }
    /// T8 (G145-05's wording): the replay still runs, once per prepared-route
    /// invocation, equal to today's prepared-route (Execution-family) count; a
    /// receipt adds one validation-time replay per receipt, not per invocation.
    /// G145-03: a receipt minted while E1's B2 guard is active still runs
    /// validation's replay (the guard satisfies only the prepared route's).
    /// T9: a changed receiver is refused at the receipt with today's message.
    /// T10: after the invocations a new receipt equals the first.
    #[test]
    #[ignore = "links the pilot receiver and validates it about five times (about 2 minutes); the measurer runs it alone"]
    fn t8_t9_t10_receiver_replay_and_refusal() {
        use crate::lir::attribution::capture;
        let module = receiver();
        let (a, ra) = capture(|| {
            run_receiver(
                Interpreter::validate_with_limits(&module, receiver_limits()).unwrap(),
                &module,
            )
        });
        assert_eq!(
            (entered(&ra, 1), entered(&ra, 2)),
            (1, 1),
            "today: one validation and one route replay"
        );
        let (receipt, rm) = capture(|| ValidatedForInterpreter::validate(&module).unwrap());
        assert_eq!(
            (entered(&rm, 1), entered(&rm, 2)),
            (1, 0),
            "a receipt: one validation-time replay"
        );
        for _ in 0..3 {
            let (b, rb) =
                capture(|| run_receiver(receipt.interpreter(receiver_limits()).unwrap(), &module));
            assert_eq!(b, a);
            assert_eq!(
                (entered(&rb, 1), entered(&rb, 2)),
                (0, 1),
                "per invocation: the route replay only"
            );
        }
        // G145-03: E1's B2 guard satisfies only the prepared route's replay.
        let token = crate::lir::interpreter::validate_once_for_test::ValidatedModuleForTest::mint(
            &module,
            receiver_limits(),
        )
        .unwrap();
        {
            let guard = token.b2_replay_guard(&module).unwrap();
            let (minted, rg) = capture(|| ValidatedForInterpreter::validate(&module).unwrap());
            assert_eq!(
                entered(&rg, 1),
                1,
                "validation's replay ran under the guard"
            );
            assert_eq!(guard.satisfied(), 0);
            let (b2, r2) =
                capture(|| run_receiver(minted.interpreter(receiver_limits()).unwrap(), &module));
            assert_eq!(b2, a);
            assert_eq!(entered(&r2, 2), 0);
            assert_eq!(guard.satisfied(), 1);
        }
        // T10: a new receipt after the invocations equals the first.
        let again = ValidatedForInterpreter::validate(&module).unwrap();
        assert!(same_validation(
            &module,
            (&receipt.ownership_report, &receipt.local_sum_cleanups),
            (&again.ownership_report, &again.local_sum_cleanups)
        ));
        drop((receipt, again, token));
        // T9: a changed receiver is refused at the receipt, as today.
        let mut changed = module;
        push_malformed_shim(&mut changed);
        let refused = ValidatedForInterpreter::validate(&changed).err();
        assert!(refused.is_some());
        assert_eq!(
            refused,
            Interpreter::validate_with_limits(&changed, receiver_limits()).err()
        );
    }
    /// G150-04: T7 across processes on the pilot receiver, at the receiver's
    /// cost: its many functions and its cleanup map (sorted), as a length and a
    /// fixed-key hash of the digest. It prints the receiver's function and
    /// cleanup counts, so the measurer can say whether the cleanup map had
    /// several entries.
    #[test]
    #[ignore = "a helper for t7_receiver_seed_independence_across_processes; prints only when spawned by it"]
    fn t7_receiver_child_prints_digest() {
        if std::env::var("LOOM_VFI_T7R_CHILD").as_deref() != Ok("1") {
            return;
        }
        println!("VFI_T7R_DIGEST {}", hashed(&digest_line(&receiver())));
    }
    fn hashed(digest: &str) -> String {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::hash::DefaultHasher::new();
        digest.hash(&mut hasher);
        format!("{} {:016x}", digest.len(), hasher.finish())
    }
    #[test]
    #[ignore = "links the pilot receiver here and in three child processes (several minutes); the measurer runs it alone"]
    fn t7_receiver_seed_independence_across_processes() {
        let module = receiver();
        let digest = digest_line(&module);
        assert!(digest.starts_with("OK "), "{}", hashed(&digest));
        let want = vec![hashed(&digest)];
        let cleanups = ValidatedForInterpreter::validate(&module)
            .unwrap()
            .local_sum_cleanups
            .len();
        println!(
            "VFI_T7R functions={} cleanups={cleanups}",
            module.functions.len()
        );
        let exe = std::env::current_exe().unwrap();
        let name =
            "lir::interpreter::validated_for_interpreter::tests::t7_receiver_child_prints_digest";
        for _ in 0..3 {
            let out = std::process::Command::new(&exe)
                .args([
                    name,
                    "--exact",
                    "--ignored",
                    "--nocapture",
                    "--test-threads=1",
                ])
                .env("LOOM_VFI_T7R_CHILD", "1")
                .output()
                .unwrap();
            assert!(out.status.success());
            let text = String::from_utf8(out.stdout).unwrap();
            let got: Vec<String> = text
                .lines()
                .filter_map(|l| l.split_once("VFI_T7R_DIGEST ").map(|(_, d)| d.to_string()))
                .collect();
            assert_eq!(
                got, want,
                "a difference across processes is reported, not retried"
            );
        }
    }
    /// T12 (diagnostic only, not a safety test): today's construction against
    /// the receipt's on the pilot receiver; prints both.
    #[test]
    #[ignore = "a timing diagnostic for the measurer (about 1 minute); not a safety test"]
    fn t12_construction_timing_diagnostic() {
        let module = receiver();
        let t = std::time::Instant::now();
        let _today = Interpreter::validate_with_limits(&module, receiver_limits()).unwrap();
        let today_ns = t.elapsed().as_nanos();
        let t = std::time::Instant::now();
        let receipt = ValidatedForInterpreter::validate(&module).unwrap();
        let mint_ns = t.elapsed().as_nanos();
        let t = std::time::Instant::now();
        for _ in 0..16 {
            let _ = receipt.interpreter(receiver_limits()).unwrap();
        }
        let per_use_ns = t.elapsed().as_nanos() / 16;
        println!(
            "VFI_T12 today_construction_ns={today_ns} receipt_mint_ns={mint_ns} receipt_per_use_ns={per_use_ns}"
        );
    }
}
