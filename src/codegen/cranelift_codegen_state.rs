use cranelift::prelude::*;
use cranelift_module::{Module, FuncId};
use crate::lir::module::LirModule;
use crate::pcg::ids::LirId;
use std::collections::HashMap;

pub struct CraneliftCodegenState {
    pub func_name_to_id: HashMap<String, FuncId>,
    pub node_to_value: HashMap<LirId, Value>,
    pub name_to_value: HashMap<String, Value>,
}

impl CraneliftCodegenState {
    pub fn new() -> Self {
        Self {
            func_name_to_id: HashMap::new(),
            node_to_value: HashMap::new(),
            name_to_value: HashMap::new(),
        }
    }

    pub fn set_allocation_plan(&mut self, _plan: crate::compiler::AllocationPlan) {
        // stub
    }

    pub fn translate_node(
        &mut self,
        _builder: &mut FunctionBuilder,
        _graph: &LirModule,
        _node_id: LirId,
        _module: &mut impl Module,
    ) -> anyhow::Result<Value> {
        // stub
        Err(anyhow::anyhow!("CraneliftCodegenState::translate_node not yet implemented for LirModule"))
    }
}

