// src/codegen/translate_node_iterative_gemini.rs
// Gemini's Iterative translate_node Implementation
// This file contains the backup of Gemini's solution before integration

use cranelift::prelude::*;
use cranelift_module::Module;
use crate::codegen::CodegenError;
use crate::pcg::{ProgramCausalGraph, NodeId, PCGNode};
use std::collections::HashMap;
use anyhow::Result;

/// Task types for iterative codegen work stack
#[derive(Debug, Clone)]
enum CodegenTask {
    /// Evaluate a node and push its Value onto value_stack
    Eval(NodeId),

    /// Link operation: Pop child Values from value_stack, combine them, push result
    Link(NodeId),

    /// Bind a let variable after its value is computed
    LetBind { name_node: NodeId, value_node_id: NodeId },

    /// Create blocks for if{} before evaluating branches
    IfCreateBlocks {
        cond_node: NodeId,
        then_node: NodeId,
        else_node: NodeId,
        merge_block: Block
    },

    /// Evaluate else branch after then branch completes
    IfEvalElse { else_node: NodeId, merge_block: Block },

    /// Merge if{} branches after both evaluated
    IfMerge { merge_block: Block },

    /// Start match{} case evaluation
    MatchStartCases {
        scrutinee_val: Value,
        cases: Vec<NodeId>,
        merge_block: Block
    },

    /// Continue to next match case
    MatchNextCase {
        scrutinee_val: Value,
        cases: Vec<NodeId>,
        case_index: usize,
        merge_block: Block
    },

    /// Evaluate case guard (if present)
    CaseEvalGuard {
        bindings: Vec<(String, Value)>,
        guard_node: Option<NodeId>,
        body_node: NodeId,
        next_case_block: Block,
        merge_block: Block
    },

    /// Evaluate case body after guard passes
    CaseEvalBody {
        bindings: Vec<(String, Value)>,
        body_node: NodeId,
        next_case_block: Block,
        merge_block: Block
    },

    /// Cleanup after case completes
    CaseMerge {
        bindings: Vec<(String, Value)>,
        merge_block: Block
    },

    /// Evaluate right operand of 'and' (short-circuit)
    AndEvalB { b_node: NodeId, merge_block: Block },

    /// Evaluate right operand of 'or' (short-circuit)
    OrEvalB { b_node: NodeId, merge_block: Block },
}

// NOTE: The full iterative implementation would replace the existing translate_node
// method in CraneliftCodegenState. Here's the skeleton:

impl CraneliftCodegenState {
    pub fn translate_node_iterative<M: Module>(
        &mut self,
        builder: &mut FunctionBuilder,
        pcg: &ProgramCausalGraph,
        start_node_id: NodeId,
        module: &mut M,
    ) -> Result<Value> {
        let mut work_stack: Vec<CodegenTask> = vec![CodegenTask::Eval(start_node_id)];
        let mut value_stack: Vec<Value> = Vec::new();
        let mut processed: HashMap<NodeId, Value> = HashMap::new();

        while let Some(task) = work_stack.pop() {
            match task {
                CodegenTask::Eval(node_id) => {
                    // Check if already processed (DAG caching)
                    if let Some(&val) = processed.get(&node_id) {
                        value_stack.push(val);
                        continue;
                    }

                    let node = pcg.get_node_ref(node_id)
                        .ok_or_else(|| CodegenError::InvalidStructure(
                            format!("Node {} not found", node_id)
                        ))?;

                    match node {
                        PCGNode::Atom(name, _) => {
                            // Base case: translate atom directly
                            let val = self.translate_atom_iterative(builder, pcg, node_id, name, module)?;
                            value_stack.push(val);
                            processed.insert(node_id, val);
                        }

                        PCGNode::Structure { head, body, .. } => {
                            let head_name = self.get_atom_name(pcg, *head)?;

                            match head_name.as_str() {
                                "let" => {
                                    // let{name, value, body}
                                    // Order: Link (after all children) <- Eval(body) <- LetBind <- Eval(value)
                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::Eval(body[2])); // body
                                    work_stack.push(CodegenTask::LetBind {
                                        name_node: body[0],
                                        value_node_id: body[1],
                                    });
                                    work_stack.push(CodegenTask::Eval(body[1])); // value
                                }

                                "add" | "sub" | "mul" | "div" => {
                                    // Binary ops: Link <- Eval(right) <- Eval(left)
                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::Eval(body[1])); // right
                                    work_stack.push(CodegenTask::Eval(body[0])); // left
                                }

                                "if" => {
                                    // if{cond, then, else}
                                    let merge_block = builder.create_block();
                                    builder.append_block_param(merge_block, types::I64);

                                    work_stack.push(CodegenTask::IfMerge { merge_block });
                                    work_stack.push(CodegenTask::IfCreateBlocks {
                                        cond_node: body[0],
                                        then_node: body[1],
                                        else_node: body[2],
                                        merge_block,
                                    });
                                    work_stack.push(CodegenTask::Eval(body[0])); // cond
                                }

                                "and" => {
                                    // and{a, b} with short-circuit
                                    let merge_block = builder.create_block();
                                    builder.append_block_param(merge_block, types::I64);

                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::AndEvalB {
                                        b_node: body[1],
                                        merge_block,
                                    });
                                    work_stack.push(CodegenTask::Eval(body[0])); // a
                                }

                                "or" => {
                                    // or{a, b} with short-circuit
                                    let merge_block = builder.create_block();
                                    builder.append_block_param(merge_block, types::I64);

                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::OrEvalB {
                                        b_node: body[1],
                                        merge_block,
                                    });
                                    work_stack.push(CodegenTask::Eval(body[0])); // a
                                }

                                // Comparison operators
                                "=" | "!=" | "<" | ">" | "<=" | ">=" => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::Eval(body[1]));
                                    work_stack.push(CodegenTask::Eval(body[0]));
                                }

                                // Unary not
                                "not" => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::Eval(body[0]));
                                }

                                // CompTime unwrapping
                                "CompTime" => {
                                    if body.is_empty() {
                                        return Err(CodegenError::InvalidStructure(
                                            "CompTime block has empty body".to_string()
                                        ).into());
                                    }
                                    work_stack.push(CodegenTask::Eval(body[0]));
                                }

                                // Projections (fst, snd)
                                "π₁" | "fst" | "π₂" | "snd" => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::Eval(body[0]));
                                }

                                // Stdlib operations
                                "range" | "map" | "sum" => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    // Push children in reverse order
                                    for &child in body.iter().rev() {
                                        work_stack.push(CodegenTask::Eval(child));
                                    }
                                }

                                // Shared operations
                                "Shared.new" | "Shared.get" => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    work_stack.push(CodegenTask::Eval(body[0]));
                                }

                                // Tuple operations
                                "tuple_get_tag" | "tuple_get_field" => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    for &child in body.iter().rev() {
                                        work_stack.push(CodegenTask::Eval(child));
                                    }
                                }

                                // Default: function application
                                _ => {
                                    work_stack.push(CodegenTask::Link(node_id));
                                    // Push head and all body children
                                    for &child in body.iter().rev() {
                                        work_stack.push(CodegenTask::Eval(child));
                                    }
                                    work_stack.push(CodegenTask::Eval(*head));
                                }
                            }
                        }

                        PCGNode::Lambda { captures, .. } => {
                            // Generate closure object for FullEscape lambdas
                            use crate::pcg::node::EscapeAnalysis;

                            if matches!(node.escape_info(), Some(EscapeAnalysis::FullEscape)) && !captures.is_empty() {
                                let val = self.generate_closure_object(
                                    builder, pcg, node_id,
                                    node.params().unwrap(),
                                    *node.body().unwrap(),
                                    captures,
                                    module,
                                    None
                                )?;
                                value_stack.push(val);
                                processed.insert(node_id, val);
                            } else {
                                return Err(CodegenError::UnsupportedNode(
                                    "Lambda used as value but not FullEscape with captures".to_string()
                                ).into());
                            }
                        }

                        PCGNode::Match { scrutinee, cases, .. } => {
                            // Match: evaluate scrutinee first, then start cases
                            let merge_block = builder.create_block();
                            builder.append_block_param(merge_block, types::I64);

                            work_stack.push(CodegenTask::MatchStartCases {
                                scrutinee_val: Value::with_number(0).unwrap(), // Placeholder
                                cases: cases.clone(),
                                merge_block,
                            });
                            work_stack.push(CodegenTask::Eval(*scrutinee));
                        }

                        PCGNode::Constructor { tag, args, .. } => {
                            work_stack.push(CodegenTask::Link(node_id));
                            // Evaluate all constructor arguments
                            for &arg in args.iter().rev() {
                                work_stack.push(CodegenTask::Eval(arg));
                            }
                        }

                        PCGNode::ConcreteConstructor { fields, .. } => {
                            work_stack.push(CodegenTask::Link(node_id));
                            for field in fields.iter().rev() {
                                work_stack.push(CodegenTask::Eval(field.node));
                            }
                        }

                        PCGNode::Drop { value, .. } => {
                            work_stack.push(CodegenTask::Link(node_id));
                            work_stack.push(CodegenTask::Eval(*value));
                        }

                        PCGNode::RcInc { value, .. } => {
                            work_stack.push(CodegenTask::Link(node_id));
                            work_stack.push(CodegenTask::Eval(*value));
                        }

                        _ => {
                            return Err(CodegenError::UnsupportedNode(
                                format!("Node type not supported in iterative codegen: {:?}", node)
                            ).into());
                        }
                    }
                }

                CodegenTask::Link(node_id) => {
                    // Pop child values and build instruction
                    let node = pcg.get_node_ref(node_id).unwrap();

                    let val = match node {
                        PCGNode::Structure { head, body, .. } => {
                            let head_name = self.get_atom_name(pcg, *head)?;

                            match head_name.as_str() {
                                "let" => {
                                    // Result is the body value (top of stack)
                                    value_stack.last().copied().unwrap()
                                }

                                "add" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    builder.ins().iadd(left, right)
                                }

                                "sub" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    builder.ins().isub(left, right)
                                }

                                "mul" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    builder.ins().imul(left, right)
                                }

                                "div" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    builder.ins().sdiv(left, right)
                                }

                                "=" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    let cmp = builder.ins().icmp(IntCC::Equal, left, right);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                "!=" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    let cmp = builder.ins().icmp(IntCC::NotEqual, left, right);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                "<" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    let cmp = builder.ins().icmp(IntCC::SignedLessThan, left, right);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                ">" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    let cmp = builder.ins().icmp(IntCC::SignedGreaterThan, left, right);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                "<=" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    let cmp = builder.ins().icmp(IntCC::SignedLessThanOrEqual, left, right);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                ">=" => {
                                    let right = value_stack.pop().unwrap();
                                    let left = value_stack.pop().unwrap();
                                    let cmp = builder.ins().icmp(IntCC::SignedGreaterThanOrEqual, left, right);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                "not" => {
                                    let operand = value_stack.pop().unwrap();
                                    let zero = builder.ins().iconst(types::I64, 0);
                                    let cmp = builder.ins().icmp(IntCC::Equal, operand, zero);
                                    builder.ins().bint(types::I64, cmp)
                                }

                                "fst" | "π₁" => {
                                    let tuple = value_stack.pop().unwrap();
                                    builder.ins().load(types::I64, MemFlags::trusted(), tuple, 8)
                                }

                                "snd" | "π₂" => {
                                    let tuple = value_stack.pop().unwrap();
                                    builder.ins().load(types::I64, MemFlags::trusted(), tuple, 16)
                                }

                                // For all other operations, delegate to existing methods
                                _ => {
                                    // Collect children values
                                    let num_children = body.len();
                                    let mut child_vals = Vec::with_capacity(num_children);
                                    for _ in 0..num_children {
                                        child_vals.push(value_stack.pop().unwrap());
                                    }
                                    child_vals.reverse(); // Restore correct order

                                    // Delegate to appropriate helper
                                    match head_name.as_str() {
                                        "range" => self.translate_range_with_values(builder, &child_vals, module)?,
                                        "map" => self.translate_map_with_values(builder, pcg, &child_vals, module)?,
                                        "sum" => self.translate_sum_with_values(builder, &child_vals, module)?,
                                        "Shared.new" => self.translate_shared_new_with_value(builder, child_vals[0], module)?,
                                        "Shared.get" => self.translate_shared_get_with_value(builder, child_vals[0], module)?,
                                        _ => {
                                            // Function application
                                            let head_val = value_stack.pop().unwrap();
                                            self.translate_application_with_values(builder, pcg, head_val, &child_vals, module)?
                                        }
                                    }
                                }
                            }
                        }

                        PCGNode::Constructor { tag, args, .. } => {
                            let num_args = args.len();
                            let mut arg_vals = Vec::with_capacity(num_args);
                            for _ in 0..num_args {
                                arg_vals.push(value_stack.pop().unwrap());
                            }
                            arg_vals.reverse();

                            self.translate_constructor_with_values(builder, node_id, *tag, &arg_vals, module)?
                        }

                        PCGNode::Drop { .. } => {
                            let val = value_stack.pop().unwrap();
                            self.translate_drop_with_value(builder, val, module)?
                        }

                        PCGNode::RcInc { .. } => {
                            let val = value_stack.pop().unwrap();
                            self.translate_rc_inc_with_value(builder, val, module)?
                        }

                        _ => {
                            return Err(CodegenError::InvalidStructure(
                                format!("Cannot link node type: {:?}", node)
                            ).into());
                        }
                    };

                    value_stack.push(val);
                    processed.insert(node_id, val);
                }

                CodegenTask::LetBind { name_node, value_node_id } => {
                    // Value was just computed and is in processed map
                    let value = *processed.get(&value_node_id)
                        .ok_or_else(|| CodegenError::MissingBinding(
                            format!("Let value node {} not yet computed", value_node_id)
                        ))?;

                    // Bind it in node_to_value
                    self.node_to_value.insert(name_node, value);
                }

                CodegenTask::IfCreateBlocks { cond_node, then_node, else_node, merge_block } => {
                    // Condition value is on value_stack
                    let cond_val = value_stack.pop().unwrap();

                    let then_block = builder.create_block();
                    let else_block = builder.create_block();

                    // Branch based on condition
                    builder.ins().brif(cond_val, then_block, &[], else_block, &[]);

                    // Evaluate then branch
                    builder.switch_to_block(then_block);
                    work_stack.push(CodegenTask::IfEvalElse { else_node, merge_block });
                    work_stack.push(CodegenTask::Eval(then_node));
                }

                CodegenTask::IfEvalElse { else_node, merge_block } => {
                    // Then value is on value_stack
                    let then_val = value_stack.pop().unwrap();
                    builder.ins().jump(merge_block, &[cranelift::codegen::ir::BlockArg::Value(then_val)]);

                    // Switch to else block
                    let else_block = builder.create_block();
                    builder.switch_to_block(else_block);

                    work_stack.push(CodegenTask::Eval(else_node));
                    // After else completes, value will be on stack for IfMerge
                }

                CodegenTask::IfMerge { merge_block } => {
                    // Else value is on value_stack
                    let else_val = value_stack.pop().unwrap();
                    builder.ins().jump(merge_block, &[cranelift::codegen::ir::BlockArg::Value(else_val)]);

                    // Switch to merge block and get merged value
                    builder.seal_block(merge_block);
                    builder.switch_to_block(merge_block);
                    let merged_val = builder.block_params(merge_block)[0];

                    value_stack.push(merged_val);
                }

                CodegenTask::AndEvalB { b_node, merge_block } => {
                    // A value is on value_stack
                    let a_val = value_stack.pop().unwrap();

                    let b_block = builder.create_block();
                    let short_circuit_block = builder.create_block();

                    // If a is false (0), short-circuit to merge with 0
                    let zero = builder.ins().iconst(types::I64, 0);
                    builder.ins().brif(a_val, b_block, &[], short_circuit_block, &[]);

                    // Short circuit path: jump to merge with 0
                    builder.switch_to_block(short_circuit_block);
                    builder.ins().jump(merge_block, &[cranelift::codegen::ir::BlockArg::Value(zero)]);

                    // Evaluate B path
                    builder.switch_to_block(b_block);
                    work_stack.push(CodegenTask::Eval(b_node));
                    // After B evaluates, value goes to merge
                }

                CodegenTask::OrEvalB { b_node, merge_block } => {
                    // A value is on value_stack
                    let a_val = value_stack.pop().unwrap();

                    let b_block = builder.create_block();
                    let short_circuit_block = builder.create_block();

                    // If a is true (non-zero), short-circuit to merge with 1
                    let one = builder.ins().iconst(types::I64, 1);
                    let zero = builder.ins().iconst(types::I64, 0);
                    let a_is_true = builder.ins().icmp(IntCC::NotEqual, a_val, zero);
                    builder.ins().brif(a_is_true, short_circuit_block, &[], b_block, &[]);

                    // Short circuit path: jump to merge with 1
                    builder.switch_to_block(short_circuit_block);
                    builder.ins().jump(merge_block, &[cranelift::codegen::ir::BlockArg::Value(one)]);

                    // Evaluate B path
                    builder.switch_to_block(b_block);
                    work_stack.push(CodegenTask::Eval(b_node));
                }

                // Match and case tasks would be implemented here
                // (Complex control flow - delegate to existing translate_match for now)
                _ => {
                    return Err(CodegenError::UnsupportedNode(
                        format!("CodegenTask not yet implemented: {:?}", task)
                    ).into());
                }
            }
        }

        // Final result should be on value_stack
        value_stack.pop()
            .ok_or_else(|| CodegenError::InvalidStructure(
                "No value produced by translation".to_string()
            ).into())
    }

    // Helper methods needed for iterative translation
    fn translate_atom_iterative<M: Module>(
        &mut self,
        builder: &mut FunctionBuilder,
        pcg: &ProgramCausalGraph,
        node_id: NodeId,
        name: &str,
        module: &mut M,
    ) -> Result<Value> {
        // Same logic as the Atom case in original translate_node
        // (boolean literals, numeric literals, variable resolution)
        // ... (implementation from original)
        unimplemented!("translate_atom_iterative - extract from original translate_node")
    }
}
