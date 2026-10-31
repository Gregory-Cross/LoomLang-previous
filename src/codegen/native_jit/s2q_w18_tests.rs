//! W18 safe, source-derived owning-validator controls. Mutants are never compiled or executed.
use super::*;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::{InstBuilder, MemFlagsData, UserExternalName};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

type Probe = Box<dyn FnMut(&Fixture<'_>)>;
thread_local! { static PROBE: RefCell<Option<Probe>> = RefCell::new(None); }

struct Fixture<'a> {
    native: &'a Function,
    backend: &'a BackendLegalFunction,
    authority: &'a BackendFunctionCleanupValidationReport,
    witness: &'a NativeEmissionWitness,
    import: Option<cranelift_module::FuncId>,
    pointer: Type,
}

// Called only from the cfg(test) hook. Taking the callback prevents recursion
// during baseline/mutant validation, and isolates parallel test threads.
pub(super) fn observe(
    native: &Function,
    backend: &BackendLegalFunction,
    authority: &BackendFunctionCleanupValidationReport,
    witness: &NativeEmissionWitness,
    import: Option<cranelift_module::FuncId>,
    pointer: Type,
) {
    if let Some(mut probe) = PROBE.with(|slot| slot.borrow_mut().take()) {
        probe(&Fixture {
            native,
            backend,
            authority,
            witness,
            import,
            pointer,
        });
        PROBE.with(|slot| {
            assert!(slot.borrow().is_none());
            *slot.borrow_mut() = Some(probe);
        });
    }
}

fn copy_witness(w: &NativeEmissionWitness) -> NativeEmissionWitness {
    NativeEmissionWitness {
        function: w.function,
        backend_blocks: w.backend_blocks.clone(),
        backend_instructions: w.backend_instructions.clone(),
        synthetic_blocks: w.synthetic_blocks.clone(),
        failure_exits: w.failure_exits.clone(),
        s2_operand_values: w.s2_operand_values.clone(),
        cleanup_pads: w.cleanup_pads.clone(),
        local_sum_edges: w.local_sum_edges.clone(),
        fatal_exits: w.fatal_exits.clone(),
        result_status_writes: w.result_status_writes.clone(),
        ordinary_recursion_leaves: w.ordinary_recursion_leaves.clone(),
        recursion: w.recursion.clone(),
    }
}

fn generic(native: &Function) {
    let flags = cranelift_codegen::settings::Flags::new(cranelift_codegen::settings::builder());
    cranelift_codegen::verify_function(native, &flags).unwrap_or_else(|e| {
        panic!("generic CLIF verification must pass before owning credit: {e}\n{native}")
    });
}

impl Fixture<'_> {
    fn validate(
        &self,
        native: &Function,
        witness: &NativeEmissionWitness,
    ) -> NativeJitResult<NativeFunctionCleanupEmissionReport> {
        validate_function(
            native,
            self.backend,
            self.authority,
            witness,
            self.import,
            self.pointer,
        )
    }

    fn reject(
        &self,
        label: &str,
        expected: &str,
        mutate: impl FnOnce(&mut Function, &mut NativeEmissionWitness),
    ) {
        generic(self.native);
        let baseline = self
            .validate(self.native, self.witness)
            .expect("unmodified source emission must pass owning validator");
        let original = self.native.display().to_string();
        let mut native = self.native.clone();
        let mut witness = copy_witness(self.witness);
        mutate(&mut native, &mut witness);
        generic(&native);
        let before_validation = native.display().to_string();
        match self.validate(&native, &witness) {
            Err(NativeJitError::NativeEmissionValidation(message)) => {
                assert_eq!(message, expected, "{label}: exact first owning rejection")
            }
            result => panic!("{label}: required owning rejection {expected:?}; got {result:?}"),
        }
        assert_eq!(
            native.display().to_string(),
            before_validation,
            "{label}: validation must leave CLIF unchanged"
        );
        assert_eq!(
            self.native.display().to_string(),
            original,
            "{label}: source baseline was preserved"
        );
        // Reversion uses the pristine source image, not an accepted mutated witness.
        generic(self.native);
        assert_eq!(
            self.validate(self.native, self.witness).unwrap(),
            baseline,
            "{label}: reversion must accept with the same report"
        );
        eprintln!("W18 {label}: generic-valid baseline/reject/reversion; owning={expected}");
    }
}

// Byte-identical NO_LOOP literal at backend_regression/native_jit.rs:11155-11163.
const NO_LOOP: &str = concat!(
    "fn{main,{n},let{b,",
    "p0_write{p0_zero{n},p0_task_read{p0_import{1},1},p0_task_read{p0_import{1},3}},",
    "p0_field{{",
    "add{p0_task_read{p0_import{0},p0_task_read{p0_import{1},0}},",
    "add{mul{p0_read{b,p0_task_read{p0_import{1},1}},100},",
    "mul{p0_read{b,p0_task_read{p0_import{1},2}},10000}}},",
    "p0_drop{b}},0}}}"
);

struct SourceFile(std::path::PathBuf);
impl Drop for SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
struct ResetProbe;
impl Drop for ResetProbe {
    fn drop(&mut self) {
        PROBE.with(|slot| {
            slot.borrow_mut().take();
        });
    }
}

fn with_site(operation: i64, run: impl FnOnce(&Fixture<'_>, usize) + 'static) {
    use crate::compiler::{linker::Linker, target_layout::SelectedTarget};
    use crate::lir::validated::OwnershipValidatedLirModule;
    use std::io::Write;
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nonce = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let source = SourceFile(std::env::temp_dir().join(format!(
        "loom-w18-{}-{stamp}-{nonce}.loom",
        std::process::id()
    )));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&source.0)
        .unwrap();
    file.write_all(NO_LOOP.as_bytes()).unwrap();
    drop(file);
    let target = SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap();
    let identity = crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "s1b".into(), "native-r0".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let lir = Linker::new()
        .link_p0_s1_executable_lir_for_target(
            source.0.to_str().unwrap(),
            identity,
            target,
            crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 4096,
                steps: 100_000,
            },
        )
        .expect("source-derived private lowering");
    let target = lir.selected_target.clone();
    let validated = OwnershipValidatedLirModule::validate(lir).unwrap();
    let backend =
        crate::compiler::storage_legalizer::legalize_private_p0_s1_storage(validated, &target)
            .unwrap();
    let observed = Rc::new(Cell::new(0));
    let count = observed.clone();
    let mut run = Some(run);
    PROBE.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = Some(Box::new(move |fixture| {
            if run.is_none() { return; }
            if let Some(index) = fixture.witness.failure_exits.iter().position(|exit|
                matches!(exit.status, NativeFailureStatus::DynamicP0S2Status { operation: actual, .. } if actual == operation)) {
                run.take().unwrap()(fixture, index);
                count.set(count.get() + 1);
            }
        }));
    });
    let reset = ResetProbe;
    // Only the unchanged source image reaches define_function. No entry is invoked.
    let artifact = super::super::compile(backend).expect("unmodified source must compile");
    drop(reset);
    assert_eq!(
        observed.get(),
        1,
        "one source-derived owning fixture is mandatory"
    );
    drop(artifact);
}

fn site(
    w: &NativeEmissionWitness,
    index: usize,
) -> (
    Inst,
    Value,
    Value,
    cranelift_codegen::ir::StackSlot,
    Inst,
    Block,
) {
    let exit = &w.failure_exits[index];
    let NativeFailureStatus::DynamicP0S2Status {
        output,
        slot,
        load,
        success,
        ..
    } = exit.status
    else {
        panic!("S2 site");
    };
    (exit.branch, exit.status_value, output, slot, load, success)
}
fn call(native: &Function, status: Value) -> Inst {
    let ValueDef::Result(inst, 0) = native.dfg.value_def(status) else {
        panic!("first helper result");
    };
    assert_eq!(native.dfg.insts[inst].opcode(), Opcode::Call);
    inst
}

#[test]
fn wm05_rejects_scratch_load_outside_success() {
    with_site(0, |f, i| {
        f.reject(
            "WM05/helper-block-load",
            "native S2 scratch is not loaded solely in its success continuation",
            |n, w| {
                let (branch, status, _, _, load, _) = site(w, i);
                let helper = call(n, status);
                n.layout.remove_inst(load);
                n.layout.insert_inst(load, branch);
                assert_eq!(n.layout.inst_block(helper), n.layout.inst_block(load));
                assert_eq!(n.layout.next_inst(load), Some(branch));
            },
        )
    });
}

#[test]
fn wm06_rejects_extra_or_shared_scratch_uses() {
    with_site(0, |f, i| {
        for kind in 0..5 {
            let expected = match kind {
                0 | 1 => "native S2 scratch address has another consumer",
                2 | 3 => "native S2 scratch slot has another address or load",
                4 => "native S2 scratch slot has another store",
                _ => unreachable!(),
            };
            f.reject(&format!("WM06/extra-{kind}"), expected, |n, w| {
                let (_, _, output, slot, load, _) = site(w, i);
                let pointer = f.pointer;
                let mut cursor = FuncCursor::new(n).at_inst(load);
                match kind {
                    0 => {
                        cursor
                            .ins()
                            .load(types::I64, MemFlagsData::trusted(), output, 0);
                    }
                    1 => {
                        let zero = cursor.ins().iconst(types::I64, 0);
                        cursor.ins().store(MemFlagsData::trusted(), zero, output, 0);
                    }
                    2 => {
                        cursor.ins().stack_addr(pointer, slot, 0);
                    }
                    3 => {
                        cursor.ins().stack_load(types::I64, slot, 0);
                    }
                    4 => {
                        let zero = cursor.ins().iconst(types::I64, 0);
                        cursor.ins().stack_store(zero, slot, 0);
                    }
                    _ => unreachable!(),
                }
            });
        }
        f.reject(
            "WM06/DFG-alias-consumer",
            "native S2 scratch address has another consumer",
            |n, w| {
                let (_, _, output, _, load, _) = site(w, i);
                let mut cursor = FuncCursor::new(n).at_inst(load);
                let alias = cursor.ins().iconst(f.pointer, 0);
                let alias_inst = cursor.func.dfg.value_def(alias).unwrap_inst();
                cursor.func.dfg.detach_inst_results(alias_inst);
                cursor.func.layout.remove_inst(alias_inst);
                cursor.func.dfg.change_to_alias(alias, output);
                cursor
                    .ins()
                    .load(types::I64, MemFlagsData::trusted(), alias, 0);
            },
        );
        // Two real sites in the same function, with the second call/load/witness
        // coherently using the first slot. The first global scan rejects first.
        let (_, _, _, _, _, _) = site(f.witness, i);
        let second = f
            .witness
            .failure_exits
            .iter()
            .enumerate()
            .skip(i + 1)
            .find(|(_, e)| matches!(e.status, NativeFailureStatus::DynamicP0S2Status { .. }))
            .map(|(j, _)| j)
            .expect("NO_LOOP must retain two S2 sites in this function");
        f.reject(
            "WM06/shared-slot",
            "native S2 scratch address has another consumer",
            |n, w| {
                let (_, _, output, slot, _, _) = site(w, i);
                let (_, status2, _, _, load2, _) = site(w, second);
                let helper2 = call(n, status2);
                n.dfg.inst_args_mut(helper2)[5] = output;
                let InstructionData::Load { arg, .. } = &mut n.dfg.insts[load2] else {
                    panic!("load");
                };
                *arg = output;
                let NativeFailureStatus::DynamicP0S2Status {
                    output: out2,
                    slot: slot2,
                    ..
                } = &mut w.failure_exits[second].status
                else {
                    panic!("S2");
                };
                *out2 = output;
                *slot2 = slot;
            },
        );
        // Witness-only retag: unchanged CLIF leaves the earlier site's global
        // consumer scan valid, so the later site's duplicate-slot guard wins.
        f.reject(
            "WM06/duplicate-witness-slot",
            "native S2 scratch is not a dedicated aligned eight-byte slot",
            |_, w| {
                let (_, _, _, first_slot, _, _) = site(w, i);
                let (_, _, _, second_slot, _, _) = site(w, second);
                assert_ne!(first_slot, second_slot, "baseline slots are dedicated");
                let NativeFailureStatus::DynamicP0S2Status { slot, .. } =
                    &mut w.failure_exits[second].status
                else {
                    panic!("S2");
                };
                *slot = first_slot;
            },
        );
    });
}

#[test]
fn wm07_rejects_foreign_helper_abi_and_context() {
    with_site(0, |f, i| {
        for coherent in [false, true] {
            f.reject(
                if coherent {
                    "WM07/independent-import"
                } else {
                    "WM07/call-reference"
                },
                if coherent {
                    "native S2 helper does not match declared import identity"
                } else {
                    "native S2 status helper reference differs"
                },
                |n, w| {
                    let (_, status, _, _, _, _) = site(w, i);
                    let helper = call(n, status);
                    let NativeFailureStatus::DynamicP0S2Status { callee, .. } =
                        w.failure_exits[i].status
                    else {
                        panic!("S2");
                    };
                    let mut external = n.dfg.ext_funcs[callee].clone();
                    let expected = f.import.expect("independent import authority").as_u32();
                    let foreign_index = if expected == u32::MAX {
                        expected - 1
                    } else {
                        expected + 1
                    };
                    let name = n.declare_imported_user_function(UserExternalName {
                        namespace: 0,
                        index: foreign_index,
                    });
                    external.name = cranelift_codegen::ir::ExternalName::User(name);
                    let foreign = n.dfg.ext_funcs.push(external);
                    let InstructionData::Call { func_ref, .. } = &mut n.dfg.insts[helper] else {
                        panic!("call");
                    };
                    *func_ref = foreign;
                    if coherent {
                        let NativeFailureStatus::DynamicP0S2Status { callee, .. } =
                            &mut w.failure_exits[i].status
                        else {
                            panic!("S2");
                        };
                        *callee = foreign;
                    }
                },
            );
        }
        f.reject(
            "WM07/calling-convention",
            "native S2 helper signature differs",
            |n, w| {
                let NativeFailureStatus::DynamicP0S2Status { callee, .. } =
                    w.failure_exits[i].status
                else {
                    panic!("S2");
                };
                let mut signature = n.dfg.signatures[n.dfg.ext_funcs[callee].signature].clone();
                signature.call_conv =
                    if signature.call_conv == cranelift_codegen::isa::CallConv::SystemV {
                        cranelift_codegen::isa::CallConv::WindowsFastcall
                    } else {
                        cranelift_codegen::isa::CallConv::SystemV
                    };
                n.dfg.ext_funcs[callee].signature = n.import_signature(signature);
            },
        );
        f.reject(
            "WM07/entry-context",
            "native S2 context/operand/scratch call identities differ",
            |n, w| {
                let (_, status, _, _, _, _) = site(w, i);
                let helper = call(n, status);
                let foreign = FuncCursor::new(n)
                    .at_inst(helper)
                    .ins()
                    .iconst(f.pointer, 0);
                n.dfg.inst_args_mut(helper)[0] = foreign;
                let NativeFailureStatus::DynamicP0S2Status { context, .. } =
                    &mut w.failure_exits[i].status
                else {
                    panic!("S2");
                };
                *context = foreign;
            },
        );
    });
}

#[test]
fn wm08_rejects_opcode_operand_order_and_padding() {
    with_site(3, |f, i| {
        f.reject(
            "WM08/witness-opcode",
            "native S2 helper opcode differs",
            |_, w| {
                let NativeFailureStatus::DynamicP0S2Status { operation, .. } =
                    &mut w.failure_exits[i].status
                else {
                    panic!("S2");
                };
                assert_eq!(*operation, 3);
                *operation = 2;
            },
        );
        f.reject(
            "WM08/call-opcode",
            "constant status encoding disagrees with centralized identity",
            |n, w| {
                let (_, status, _, _, _, _) = site(w, i);
                let helper = call(n, status);
                let wrong = FuncCursor::new(n)
                    .at_inst(helper)
                    .ins()
                    .iconst(types::I32, 2);
                n.dfg.inst_args_mut(helper)[1] = wrong;
            },
        );
        f.reject(
            "WM08/source-operand-order",
            "native S2 scalar operands differ from source-order mapping",
            |n, w| {
                let (_, status, _, _, _, _) = site(w, i);
                let helper = call(n, status);
                let args = n.dfg.inst_args_mut(helper);
                assert_ne!(
                    args[3], args[4],
                    "distinct write index and payload SSA values"
                );
                args.swap(3, 4);
                let NativeFailureStatus::DynamicP0S2Status { inputs, .. } =
                    &mut w.failure_exits[i].status
                else {
                    panic!("S2");
                };
                inputs.swap(1, 2);
                // s2_operand_values and backend source operands stay fixed.
            },
        );
    });
    with_site(0, |f, i| {
        f.reject(
            "WM08/padding-one",
            "native S2 padded operand differs from zero",
            |n, w| {
                let (_, status, _, _, _, _) = site(w, i);
                let helper = call(n, status);
                let one = FuncCursor::new(n)
                    .at_inst(helper)
                    .ins()
                    .iconst(types::I64, 1);
                let BackendFailureSite::Instruction { instruction, .. } =
                    w.failure_exits[i].backend_site
                else {
                    panic!("instruction");
                };
                assert_eq!(w.s2_operand_values[instruction].as_ref().unwrap().len(), 1);
                n.dfg.inst_args_mut(helper)[3] = one;
                let NativeFailureStatus::DynamicP0S2Status { inputs, .. } =
                    &mut w.failure_exits[i].status
                else {
                    panic!("S2");
                };
                inputs[1] = one;
            },
        )
    });
}

#[test]
fn wm09_rejects_scratch_identity_and_layout_changes() {
    with_site(0, |f, i| {
        for alignment in [false, true] {
            f.reject(
                if alignment {
                    "WM09/alignment"
                } else {
                    "WM09/size"
                },
                "native S2 scratch is not a dedicated aligned eight-byte slot",
                |n, w| {
                    let (_, _, _, slot, _, _) = site(w, i);
                    if alignment {
                        n.sized_stack_slots[slot].align_shift = 4;
                    } else {
                        n.sized_stack_slots[slot].size = 16;
                    }
                },
            );
        }
        f.reject(
            "WM09/nonzero-offset",
            "native S2 scratch does not use its exact stack address",
            |n, w| {
                let (_, _, output, _, _, _) = site(w, i);
                let address = n.dfg.value_def(output).unwrap_inst();
                let InstructionData::StackLoad { offset, .. } = &mut n.dfg.insts[address] else {
                    panic!("stack address");
                };
                *offset = 1.into();
            },
        );
        f.reject(
            "WM09/call-output-association",
            "native S2 context/operand/scratch call identities differ",
            |n, w| {
                let (_, status, _, slot, _, _) = site(w, i);
                let helper = call(n, status);
                let other = FuncCursor::new(n)
                    .at_inst(helper)
                    .ins()
                    .stack_addr(f.pointer, slot, 0);
                n.dfg.inst_args_mut(helper)[5] = other;
            },
        );
        f.reject(
            "WM09/witnessed-load-type",
            "native S2 scratch is not loaded solely in its success continuation",
            |n, w| {
                let (_, _, output, _, load, _) = site(w, i);
                let narrow = FuncCursor::new(n).at_inst(load).ins().load(
                    types::I32,
                    MemFlagsData::trusted(),
                    output,
                    0,
                );
                let narrow = n.dfg.value_def(narrow).unwrap_inst();
                let NativeFailureStatus::DynamicP0S2Status { load, .. } =
                    &mut w.failure_exits[i].status
                else {
                    panic!("S2");
                };
                *load = narrow;
            },
        );
    });
}

#[test]
fn wm11_rejects_status_and_cleanup_site_misassociation() {
    with_site(0, |f, i| {
        f.reject(
            "WM11/wrong-status-argument",
            "native failure branch does not pass its exact status value first",
            |n, w| {
                let (branch, status, _, _, _, _) = site(w, i);
                let wrong = FuncCursor::new(n)
                    .at_inst(branch)
                    .ins()
                    .iconst(types::I32, -37);
                // Brif's instruction args contain only its icmp condition.
                // The status is the failure block call's first argument.
                let condition = n.dfg.inst_args(branch).to_vec();
                assert!(!condition.contains(&status));
                assert_eq!(
                    n.dfg.inst_values(branch).filter(|v| *v == status).count(),
                    1
                );
                n.dfg
                    .map_inst_values(branch, |v| if v == status { wrong } else { v });
                assert_eq!(n.dfg.inst_args(branch), condition.as_slice());
                assert_eq!(n.dfg.inst_values(branch).filter(|v| *v == wrong).count(), 1);
                assert!(!n.dfg.inst_values(branch).any(|v| v == status));
            },
        );
        f.reject(
            "WM11/wrong-witnessed-destination",
            "native failure branch does not reach its witnessed failure block",
            |n, w| {
                let (branch, _, _, _, _, _) = site(w, i);
                let destinations = n.dfg.insts[branch]
                    .branch_destination(&n.dfg.jump_tables, &n.dfg.exception_tables);
                let unrelated = n
                    .layout
                    .blocks()
                    .find(|b| {
                        !destinations
                            .iter()
                            .any(|d| d.block(&n.dfg.value_lists) == *b)
                    })
                    .unwrap();
                w.failure_exits[i].failure_block = unrelated;
            },
        );
        f.reject(
            "WM11/cleanup-presence",
            "native failure exit cleanup route disagrees with backend authority",
            |_, w| {
                let exit = &mut w.failure_exits[i];
                exit.cleanup_block = if exit.cleanup_block.is_some() {
                    None
                } else {
                    Some(exit.failure_block)
                };
            },
        );
        // Distinct-binding A/B association remains OPEN; these three existing
        // guards do not establish that stronger theorem or reject lawful sharing.
    });
}
