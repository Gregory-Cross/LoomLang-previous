//! G107-F02 probe: on the first local-sum failure edge of an emitted function,
//! validate the unchanged image, then copies whose edge passes another value in
//! the selected owner's or the tag's place. Mutants are validated, never defined
//! or executed. `run` arms the probe around one compile on this thread.
use super::*;
use crate::lir::backend_legal::NativeLocalSumCleanup;
use crate::lir::ids::BackendValueId;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::InstBuilder;
use std::cell::RefCell;

type Rows = Vec<(&'static str, Result<(), String>)>;

thread_local! { static ROWS: RefCell<Option<Rows>> = const { RefCell::new(None) }; }

/// Runs `compile` with the probe armed and returns its rows: `baseline`, then
/// `payload_to_context`, `tag_to_constant` and `compound_extra_argument`. Empty
/// if no edge was observed.
pub(crate) fn run(compile: impl FnOnce()) -> Rows {
    struct Disarm;
    impl Drop for Disarm {
        fn drop(&mut self) {
            ROWS.with(|slot| {
                slot.borrow_mut().take();
            });
        }
    }
    ROWS.with(|slot| {
        assert!(slot.borrow().is_none());
        *slot.borrow_mut() = Some(Vec::new());
    });
    let disarm = Disarm;
    compile();
    let rows = ROWS
        .with(|slot| slot.borrow_mut().take())
        .unwrap_or_default();
    drop(disarm);
    rows
}

#[allow(clippy::too_many_arguments)]
pub(super) fn observe(
    native: &Function,
    backend: &BackendLegalFunction,
    authority: &BackendFunctionCleanupValidationReport,
    witness: &NativeEmissionWitness,
    s2_import: Option<cranelift_module::FuncId>,
    pointer: Type,
    local_sums: Option<&HashMap<BackendValueId, NativeLocalSumCleanup>>,
    sum_imports: Option<NativeLocalSumImports>,
) {
    // Taking the rows disarms the probe while it validates, so the nested
    // validations below do not observe themselves.
    let Some(mut rows) = ROWS.with(|slot| slot.borrow_mut().take()) else {
        return;
    };
    if rows.is_empty()
        && let Some(groups) = local_sums
        && let Some((branch, pad, tag, payload)) = local_sum_edge(native, witness, groups)
    {
        let validate = |native: &Function| {
            validate_function_with_local_sums(
                native,
                backend,
                authority,
                witness,
                s2_import,
                pointer,
                local_sums,
                sum_imports,
            )
            .map(|_| ())
            .map_err(|error| match error {
                NativeJitError::NativeEmissionValidation(message) => message,
                other => format!("{other}"),
            })
        };
        rows.push(("baseline", validate(native)));
        let context = backend
            .entry_block
            .and_then(|block| witness.backend_blocks[block])
            .map(|entry| native.dfg.block_params(entry)[1])
            .expect("the native entry has a runtime context");
        let mut mutant = native.clone();
        mutant.dfg.map_inst_values(
            branch,
            |value| if value == payload { context } else { value },
        );
        generic(&mutant);
        rows.push(("payload_to_context", validate(&mutant)));
        let mut mutant = native.clone();
        let wrong = FuncCursor::new(&mut mutant)
            .at_inst(branch)
            .ins()
            .iconst(types::I8, 1);
        mutant
            .dfg
            .map_inst_values(branch, |value| if value == tag { wrong } else { value });
        generic(&mutant);
        rows.push(("tag_to_constant", validate(&mutant)));
        // D0384-F01: the payload replaced and one extra argument appended, on
        // every edge into the pad, with a matching extra pad parameter so the
        // image stays generic-valid. The arity refusal must come first.
        let mut mutant = native.clone();
        mutant.dfg.map_inst_values(
            branch,
            |value| if value == payload { context } else { value },
        );
        mutant.dfg.append_block_param(pad, pointer);
        let branches = mutant
            .layout
            .blocks()
            .flat_map(|block| mutant.layout.block_insts(block))
            .collect::<Vec<_>>();
        for inst in branches {
            let dfg = &mut mutant.dfg;
            for call in dfg.insts[inst]
                .branch_destination_mut(&mut dfg.jump_tables, &mut dfg.exception_tables)
            {
                if call.block(&dfg.value_lists) == pad {
                    call.append_argument(context, &mut dfg.value_lists);
                }
            }
        }
        generic(&mutant);
        rows.push(("compound_extra_argument", validate(&mutant)));
    }
    ROWS.with(|slot| *slot.borrow_mut() = Some(rows));
}

fn generic(native: &Function) {
    let flags = cranelift_codegen::settings::Flags::new(cranelift_codegen::settings::builder());
    cranelift_codegen::verify_function(native, &flags)
        .unwrap_or_else(|error| panic!("a G107-F02 mutant must stay generic-valid: {error}"));
}

/// The first failure edge into a pad whose binding releases a one-field local
/// sum: its branch and the tag and payload values it passes.
fn local_sum_edge(
    native: &Function,
    witness: &NativeEmissionWitness,
    groups: &HashMap<BackendValueId, NativeLocalSumCleanup>,
) -> Option<(Inst, Block, Value, Value)> {
    for exit in &witness.failure_exits {
        let Some(block) = exit.cleanup_block else {
            continue;
        };
        let Some(pad) = witness.cleanup_pads.iter().find(|pad| pad.block == block) else {
            continue;
        };
        // The pad's dynamic schema, as the emission gate counts it.
        let mut cursor = 1usize;
        let mut found = None;
        for action in pad.binding.actions.iter() {
            match &action.physical {
                BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => {
                    if let Some(group) = groups.get(operand) {
                        if found.is_none() && group.payload.len() == 1 {
                            found = Some((cursor, cursor + 1));
                        }
                        cursor += 1 + group.payload.len();
                    } else {
                        cursor += 1;
                    }
                }
                BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. }
                | BackendCleanupDisposition::EmittedRawDictionaryDestruction { .. } => cursor += 1,
                _ => {}
            }
        }
        let Some((tag, payload)) = found else {
            continue;
        };
        let destinations = native.dfg.insts[exit.branch]
            .branch_destination(&native.dfg.jump_tables, &native.dfg.exception_tables);
        let destination = destinations
            .iter()
            .find(|destination| destination.block(&native.dfg.value_lists) == block)?;
        let arguments = destination
            .args(&native.dfg.value_lists)
            .map(|argument| argument.as_value())
            .collect::<Vec<_>>();
        return Some((
            exit.branch,
            block,
            arguments.get(tag).copied().flatten()?,
            arguments.get(payload).copied().flatten()?,
        ));
    }
    None
}
