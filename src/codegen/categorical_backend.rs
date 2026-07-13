// src/codegen/categorical_backend.rs
// Phase 8: Categorical Backend
//
// Translates Categorical Combinators (Phase 7.5 output) into Cranelift IR.

use crate::pcg::graph::ProgramCausalGraph;
use crate::pcg::node::{CompilerPhase, NodeId, PCGNode};
use cranelift::prelude::*;
use cranelift_module::{Module, Linkage};
use cranelift_codegen::Context;
use std::collections::HashMap;

pub struct CategoricalBackend<'a, M: Module> {
    pcg: &'a ProgramCausalGraph,
    module: &'a mut M,
    ctx: &'a mut Context,
    builder_context: &'a mut FunctionBuilderContext,
}

impl<'a, M: Module> CategoricalBackend<'a, M> {
    pub fn new(
        pcg: &'a ProgramCausalGraph,
        module: &'a mut M,
        ctx: &'a mut Context,
        builder_context: &'a mut FunctionBuilderContext,
    ) -> Result<Self, String> {
        // Assert we are in the Categorical phase
        pcg.assert_min_phase(CompilerPhase::Categorical)?;

        Ok(Self {
            pcg,
            module,
            ctx,
            builder_context,
        })
    }

    pub fn compile_root(&mut self, root_id: NodeId) -> Result<(), String> {
        // Clear context for a new function
        self.ctx.func.clear();
        self.ctx.func.signature.returns.push(AbiParam::new(types::I64)); // Return i64

        // Scaffolding: Create a dummy function to compile the combinators into
        let mut builder = FunctionBuilder::new(&mut self.ctx.func, self.builder_context);
        let entry_block = builder.create_block();
        builder.append_block_params_for_function_params(entry_block);
        builder.switch_to_block(entry_block);
        builder.seal_block(entry_block);

        let val = self.compile_node(&mut builder, root_id)?;

        builder.ins().return_(&[val]);
        builder.finalize();
        
        Ok(())
    }

    fn compile_node(&mut self, builder: &mut FunctionBuilder, node_id: NodeId) -> Result<Value, String> {
        let node = self.pcg.get_node_ref(node_id).ok_or("Node not found")?;

        match node {
            PCGNode::CatConstant { value, .. } => {
                if let PCGNode::Atom(name, _) = *value {
                    if let Ok(num) = name.parse::<i64>() {
                        Ok(builder.ins().iconst(types::I64, num))
                    } else {
                        Err(format!("Unsupported constant: {}", name))
                    }
                } else {
                    Err("Non-atomic constant".to_string())
                }
            }
            PCGNode::CatIdentity { .. } => {
                // Identity morphism
                // Assuming standard arg passing, we'd return the arg
                // For scaffolding, just return 0
                Ok(builder.ins().iconst(types::I64, 0))
            }
            PCGNode::CatCompose { outer, inner, .. } => {
                let inner_val = self.compile_node(builder, inner)?;
                // Apply outer to inner_val
                // (Scaffolding requires actual function call generation)
                Ok(inner_val) 
            }
            // Add other categorical combinators here...
            _ => Err(format!("Unsupported node type for Categorical Backend: {:?}", node)),
        }
    }
}
