use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;

pub struct LirPrinter;

impl LirPrinter {
    pub fn print(module: &LirModule) -> String {
        let mut out = String::new();
        out.push_str("; LIR Module\n\n");
        out.push_str(&format!(
            "; target: pointer(size={}, align={}), endian={:?}\n\n",
            module.selected_target.layout().pointer_size,
            module.selected_target.layout().pointer_alignment,
            module.selected_target.layout().endianness
        ));

        for (func_id, func) in module.functions.iter() {
            if let Some(definition) = func.source_def_id() {
                out.push_str(&format!("def: def{}\n", definition.as_u32()));
            } else {
                out.push_str(&format!("origin: {:?}\n", func.origin));
            }
            out.push_str(&format!("function: lir_func{}\n", func_id.as_u32()));
            out.push_str("linkage: internal\n"); // Hardcoded for now
            if let Some(semantic) = &func.semantic_signature {
                out.push_str(&format!(
                    "semantic: {:?} -> {:?}\n",
                    semantic.source, semantic.target
                ));
            } else {
                out.push_str("semantic: generated\n");
            }

            let params_abi = func
                .abi_signature
                .params
                .iter()
                .map(|t| format!("{:?}", t))
                .collect::<Vec<_>>()
                .join(", ");
            let returns_abi = func
                .abi_signature
                .returns
                .iter()
                .map(|t| format!("{:?}", t))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!("abi: ({}) -> ({})\n", params_abi, returns_abi));

            out.push_str(&format!(
                "function %{}({}) -> ({}) {{\n",
                func.name, params_abi, returns_abi
            ));

            for (block_id, block) in func.blocks.iter() {
                let params_str = block
                    .params
                    .iter()
                    .map(|v| format!("%val{}", v.as_u32())) // TODO: Lookup representation/type for printing
                    .collect::<Vec<_>>()
                    .join(", ");

                out.push_str(&format!("block{}({}):\n", block_id.as_u32(), params_str));

                for inst_id in &block.instructions {
                    if let Some(inst_data) = func.instructions.get(*inst_id) {
                        let res_str = inst_data
                            .results
                            .iter()
                            .map(|v| format!("%val{}", v.as_u32()))
                            .collect::<Vec<_>>()
                            .join(", ");

                        let assign = if res_str.is_empty() {
                            String::new()
                        } else {
                            format!("{} = ", res_str)
                        };

                        let op_str = match &inst_data.operation {
                            Instruction::P0S2 { operation, operands } => {
                                format!("p0_s2.{operation:?} {operands:?}")
                            }
                            Instruction::P0S1 { operation, input } => {
                                format!("p0_s1.{operation:?} %val{}", input.as_u32())
                            }
                            Instruction::P0Project {
                                source,
                                schema,
                                primitive,
                                field,
                                values,
                                owner,
                            } => format!(
                                "p0_s1.{primitive:?} bundle{} schema{} field{} values{:?} owner{:?}",
                                source.as_u32(),
                                schema.as_u32(),
                                field,
                                values,
                                owner
                            ),
                            Instruction::Poison { ty, reason } => match reason {
                                crate::lir::inst::PoisonReason::InactiveSumPayload {
                                    variant,
                                    slot,
                                } => {
                                    format!(
                                        "poison.{:?} inactive_sum_payload(v={}, s={})",
                                        ty, variant, slot
                                    )
                                }
                            },
                            Instruction::ConstructSum {
                                layout,
                                variant,
                                payload,
                            } => format!(
                                "construct_sum {:?} sum_layout{} ({})",
                                variant,
                                layout.as_u32(),
                                payload
                                    .iter()
                                    .map(|value| format!("%val{}", value.as_u32()))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                            Instruction::IConst { value } => format!("iconst {}", value),
                            Instruction::IAddChecked { lhs, rhs } => {
                                format!("iadd.checked %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::IAddWrapping { lhs, rhs } => {
                                format!("iadd.wrapping %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::IAddSaturating { lhs, rhs } => format!(
                                "iadd.saturating %val{}, %val{}",
                                lhs.as_u32(),
                                rhs.as_u32()
                            ),
                            Instruction::ISubChecked { lhs, rhs } => {
                                format!("isub.checked %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::ISubWrapping { lhs, rhs } => {
                                format!("isub.wrapping %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::ISubSaturating { lhs, rhs } => format!(
                                "isub.saturating %val{}, %val{}",
                                lhs.as_u32(),
                                rhs.as_u32()
                            ),
                            Instruction::IMulChecked { lhs, rhs } => {
                                format!("imul.checked %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::IMulWrapping { lhs, rhs } => {
                                format!("imul.wrapping %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::IMulSaturating { lhs, rhs } => format!(
                                "imul.saturating %val{}, %val{}",
                                lhs.as_u32(),
                                rhs.as_u32()
                            ),
                            Instruction::INegChecked { value } => {
                                format!("ineg.checked %val{}", value.as_u32())
                            }
                            Instruction::INegWrapping { value } => {
                                format!("ineg.wrapping %val{}", value.as_u32())
                            }
                            Instruction::INegSaturating { value } => {
                                format!("ineg.saturating %val{}", value.as_u32())
                            }
                            Instruction::IDivChecked { lhs, rhs } => {
                                format!("idiv.checked %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::IModChecked { lhs, rhs } => {
                                format!("imod.checked %val{}, %val{}", lhs.as_u32(), rhs.as_u32())
                            }
                            Instruction::IShiftLeftChecked { value, count } => format!(
                                "ishl.checked %val{}, %val{}",
                                value.as_u32(),
                                count.as_u32()
                            ),
                            Instruction::IShiftRightChecked { value, count } => format!(
                                "ishr.checked %val{}, %val{}",
                                value.as_u32(),
                                count.as_u32()
                            ),

                            Instruction::ICmp { cond, lhs, rhs } => format!(
                                "icmp {:?} %val{}, %val{}",
                                cond,
                                lhs.as_u32(),
                                rhs.as_u32()
                            ),
                            Instruction::Load {
                                address, offset, ..
                            } => format!("load %val{} + {}", address.as_u32(), offset),
                            Instruction::Store {
                                address,
                                offset,
                                value,
                            } => format!(
                                "store %val{} into %val{} + {}",
                                value.as_u32(),
                                address.as_u32(),
                                offset
                            ),
                            Instruction::CallStatic { function, args } => {
                                let args_str = args
                                    .iter()
                                    .map(|a| format!("%val{}", a.as_u32()))
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                format!("call %func{}({})", function.as_u32(), args_str)
                            }
                            Instruction::Retain { value } => {
                                format!("retain %val{}", value.as_u32())
                            }
                            Instruction::CallIndirect {
                                callee,
                                signature,
                                arguments,
                            } => {
                                let mut arg_strs = Vec::new();
                                for arg in arguments {
                                    arg_strs.push(format!("%val{}", arg.as_u32()));
                                }
                                format!(
                                    "call_indirect %val{} sig({}) args({})",
                                    callee.as_u32(),
                                    signature.as_u32(),
                                    arg_strs.join(", ")
                                )
                            }
                            Instruction::FunctionRef { function } => {
                                format!("function_ref {}", function.as_u32())
                            }
                            Instruction::StaticDictionaryRef { dictionary } => {
                                format!("static_dictionary {}", dictionary.as_u32())
                            }
                            Instruction::LoadDictionaryMethod {
                                dictionary,
                                schema,
                                method,
                                guarantee,
                            } => format!(
                                "load_dictionary_method %val{}, schema{}, method{}, {:?}",
                                dictionary.as_u32(),
                                schema.as_u32(),
                                method,
                                guarantee
                            ),
                            Instruction::BeginStackDictionary {
                                slot,
                                schema,
                                cleanup,
                            } => format!(
                                "begin_stack_dictionary slot{} schema{} cleanup{}",
                                slot.as_u32(),
                                schema.as_u32(),
                                cleanup.as_u32()
                            ),
                            Instruction::AllocateHeapDictionary { schema, cleanup } => format!(
                                "allocate_heap_dictionary schema{} cleanup{}",
                                schema.as_u32(),
                                cleanup.as_u32()
                            ),
                            Instruction::StoreDictionaryMethod {
                                raw,
                                method,
                                function,
                                environment,
                                ownership,
                            } => format!(
                                "store_dictionary_method %val{}, method{}, %val{}, %val{}, {:?}",
                                raw.as_u32(),
                                method,
                                function.as_u32(),
                                environment.as_u32(),
                                ownership
                            ),
                            Instruction::PublishStackDictionary { raw, slot } => format!(
                                "publish_stack_dictionary %val{}, slot{}",
                                raw.as_u32(),
                                slot.as_u32()
                            ),
                            Instruction::PublishHeapDictionary { raw } => {
                                format!("publish_heap_dictionary %val{}", raw.as_u32())
                            }
                            Instruction::DestroyStackDictionary {
                                dictionary,
                                cleanup,
                            } => format!(
                                "destroy_stack_dictionary %val{}, cleanup{}",
                                dictionary.as_u32(),
                                cleanup.as_u32()
                            ),
                            Instruction::EndStackDictionaryLifetime { slot } => {
                                format!("end_stack_dictionary_lifetime slot{}", slot.as_u32())
                            }
                            Instruction::EndStackEnvironmentLifetime { slot } => {
                                format!("end_stack_environment_lifetime slot{}", slot.as_u32())
                            }
                            Instruction::MakeEnvironment { plan, captures } => {
                                let mut cap_strs = Vec::new();
                                for cap in captures {
                                    cap_strs.push(format!("%val{}", cap.as_u32()));
                                }
                                let closure_plan = &module.closure_planning.plans[*plan];
                                let layout = &module.closure_planning.layouts[closure_plan.layout];
                                let fields = layout
                                    .fields
                                    .iter()
                                    .map(|field| {
                                        format!(
                                            "field{}@{}:{:?}",
                                            field.capture.as_u32(),
                                            field.offset,
                                            field.ownership
                                        )
                                    })
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                format!(
                                    "make_environment plan({}) layout({}; size={}, align={}, fields=[{}]) storage({:?}) captures({})",
                                    plan.as_u32(),
                                    closure_plan.layout.as_u32(),
                                    layout.payload_size,
                                    layout.payload_alignment,
                                    fields,
                                    closure_plan.storage,
                                    cap_strs.join(", ")
                                )
                            }
                            Instruction::LoadCapture {
                                environment,
                                capture,
                            } => {
                                format!("load_capture %val{}, {}", environment.as_u32(), capture)
                            }
                            Instruction::BorrowProjection { value } => {
                                format!("borrow_projection %val{}", value.as_u32())
                            }
                            Instruction::ConsumeAggregate { consume, values } => format!(
                                "consume_aggregate {:?} ({})",
                                consume,
                                values
                                    .iter()
                                    .map(|value| format!("%val{}", value.as_u32()))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                            Instruction::ConsumeSumVariant { consume, values } => format!(
                                "consume_sum_variant {:?} ({})",
                                consume,
                                values
                                    .iter()
                                    .map(|value| format!("%val{}", value.as_u32()))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            ),
                            Instruction::TakeOwnedCaptureForDrop { environment, field } => {
                                format!(
                                    "take_owned_capture_for_drop %val{}, field{}",
                                    environment.as_u32(),
                                    field.as_u32()
                                )
                            }
                            Instruction::TakeOwnedSumFieldForDrop {
                                environment,
                                layout,
                                variant,
                                field,
                                component,
                            } => format!(
                                "take_owned_sum_field_for_drop %val{}, sum_layout{}, {:?}, field{}, component{}",
                                environment.as_u32(),
                                layout.as_u32(),
                                variant,
                                field.as_u32(),
                                component
                            ),
                            Instruction::TakeOwnedDictionaryFieldForDrop {
                                dictionary,
                                cleanup,
                                action,
                            } => format!(
                                "take_owned_dictionary_field_for_drop %val{}, cleanup{}, action{}",
                                dictionary.as_u32(),
                                cleanup.as_u32(),
                                action
                            ),
                            Instruction::Release { value } => {
                                format!("release %val{}", value.as_u32())
                            }
                        };

                        out.push_str(&format!("    {}{}\n", assign, op_str));
                    }
                }

                if let Some(term_data) = &block.terminator {
                    match &term_data.operation {
                        Terminator::Return { values } => {
                            let vals = values
                                .iter()
                                .map(|v| format!("%val{}", v.as_u32()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            if vals.is_empty() {
                                out.push_str("    return\n");
                            } else {
                                out.push_str(&format!("    return {}\n", vals));
                            }
                        }
                        Terminator::Jump { target, args } => {
                            let args_str = args
                                .iter()
                                .map(|v| format!("%val{}", v.as_u32()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            out.push_str(&format!(
                                "    jump block{}({})\n",
                                target.as_u32(),
                                args_str
                            ));
                        }
                        Terminator::Branch {
                            condition,
                            then_target,
                            then_args,
                            else_target,
                            else_args,
                        } => {
                            let then_args_str = then_args
                                .iter()
                                .map(|v| format!("%val{}", v.as_u32()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            let else_args_str = else_args
                                .iter()
                                .map(|v| format!("%val{}", v.as_u32()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            out.push_str(&format!(
                                "    branch %val{}, block{}({}), block{}({})\n",
                                condition.as_u32(),
                                then_target.as_u32(),
                                then_args_str,
                                else_target.as_u32(),
                                else_args_str
                            ));
                        }
                        Terminator::Switch {
                            discriminant,
                            arms,
                            default_target,
                            default_args,
                        } => {
                            out.push_str(&format!("    switch %val{} {{\n", discriminant.as_u32()));
                            for arm in arms {
                                let args_str = arm
                                    .args
                                    .iter()
                                    .map(|v| format!("%val{}", v.as_u32()))
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                out.push_str(&format!(
                                    "        {} => block{}({})\n",
                                    arm.value,
                                    arm.target.as_u32(),
                                    args_str
                                ));
                            }
                            let dargs_str = default_args
                                .iter()
                                .map(|v| format!("%val{}", v.as_u32()))
                                .collect::<Vec<_>>()
                                .join(", ");
                            out.push_str(&format!(
                                "        _ => block{}({})\n    }}\n",
                                default_target.as_u32(),
                                dargs_str
                            ));
                        }
                        Terminator::Trap { code } => {
                            out.push_str(&format!("    trap {}\n", code));
                        }
                        Terminator::AbortInvalidSumTag {
                            layout,
                            observed_tag,
                        } => out.push_str(&format!(
                            "    abort_invalid_sum_tag sum_layout{}, %val{}\n",
                            layout.as_u32(),
                            observed_tag.as_u32()
                        )),
                        Terminator::Unreachable => {
                            out.push_str("    unreachable\n");
                        }
                    }
                } else {
                    out.push_str("    <missing terminator>\n");
                }

                out.push_str("\n");
            }
            out.push_str("}\n\n");
        }

        out
    }
}
