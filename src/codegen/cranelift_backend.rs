use cranelift::prelude::*;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, FuncId};
use crate::codegen::{Backend, CodegenError, CodegenConfig};
use crate::codegen::cranelift_codegen_state::CraneliftCodegenState;
use crate::codegen::stdlib_ffi::StdlibFFI;
use crate::lir::module::LirModule;
use crate::pcg::ids::LirId;
use crate::compiler::SemanticNavigator;
use anyhow::Result;

pub struct CraneliftBackend<'a> {
    module: JITModule,
    builder_ctx: FunctionBuilderContext,
    navigator: &'a mut SemanticNavigator<'a>,
    state: CraneliftCodegenState,
    string_counter: usize,
    config: CodegenConfig,
    stdlib_ffi: StdlibFFI,
    allocation_plan: Option<crate::compiler::AllocationPlan>,
}

impl<'a> CraneliftBackend<'a> {
    pub fn new(navigator: &'a mut SemanticNavigator<'a>, config: CodegenConfig) -> Result<Self> {
        let mut flag_builder = settings::builder();
        flag_builder.set("opt_level", "speed")?;
        let isa_builder = cranelift_native::builder()
            .map_err(|msg| anyhow::anyhow!("Host machine is not supported: {}", msg))?;
        let isa = isa_builder.finish(settings::Flags::new(flag_builder))
            .map_err(|msg| anyhow::anyhow!("Failed to finalize ISA settings: {}", msg))?;
        
        let mut builder = JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
        let mut module = JITModule::new(builder);
        
        let stdlib_ffi = StdlibFFI::new(&mut module)?;
        let state = CraneliftCodegenState::new();
        
        Ok(Self {
            module,
            builder_ctx: FunctionBuilderContext::new(),
            navigator,
            state,
            string_counter: 0,
            config,
            stdlib_ffi,
            allocation_plan: None,
        })
    }

    pub fn set_allocation_plan(&mut self, plan: crate::compiler::AllocationPlan) {
        self.state.set_allocation_plan(plan.clone());
        self.allocation_plan = Some(plan);
    }
    
    pub fn compile_with_functions_twopass(
        &mut self,
        _graph: &LirModule,
        _functions: &[LirId],
        _expr_node: LirId,
    ) -> Result<*const u8> {
        // stub
        Err(anyhow::anyhow!("Not yet implemented for LirModule"))
    }
}

impl<'a> Backend for CraneliftBackend<'a> {
    fn name(&self) -> &str {
        "Cranelift JIT"
    }

    fn generate(&mut self, _graph: &LirModule) -> Result<String> {
        // stub
        Err(anyhow::anyhow!("Not yet implemented for LirModule"))
    }
}

