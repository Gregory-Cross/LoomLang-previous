use super::{NativeJitError, NativeJitResult, target};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::VectorElementLayout;
use crate::lir::types::LirType;
use cranelift_codegen::ir::{AbiParam, InstBuilder, MemFlagsData, UserFuncName, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

type NativePairStoreEntry = unsafe extern "C" fn(*mut u8, usize, usize, i64, i64) -> i32;
type NativePairGetEntry = unsafe extern "C" fn(*const u8, usize, usize, *mut i64, *mut i64) -> i32;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeVectorPairI64KernelAudit {
    pub construction_scalar_stores_per_element: u32,
    pub retrieval_scalar_loads_per_element: u32,
    pub padding_loads: u32,
    pub padding_stores: u32,
    pub retains: u32,
    pub releases: u32,
    pub managed_drop_glue_calls: u32,
    pub native_code_bytes: usize,
}

pub struct NativeVectorPairI64Kernel {
    module: Option<JITModule>,
    store: NativePairStoreEntry,
    get: NativePairGetEntry,
    clif: String,
    audit: NativeVectorPairI64KernelAudit,
}

impl NativeVectorPairI64Kernel {
    /// Stores a pair at `index`, returning false when `index >= length`.
    ///
    /// # Safety
    /// When `index < length`, `payload` must be 8-byte aligned and provide a
    /// live, writable allocation of at least `length * 16` bytes, with that
    /// extent fitting in `isize::MAX`. The caller must have exclusive access
    /// to the selected 16-byte element for this call. The kernel must remain
    /// alive. An out-of-bounds index accesses no payload memory.
    ///
    /// ```compile_fail,E0133
    /// use Loom::codegen::native_jit::NativeVectorPairI64Kernel;
    /// fn unchecked(kernel: &NativeVectorPairI64Kernel, payload: *mut u8) {
    ///     kernel.store(payload, 1, 0, 4, 9);
    /// }
    /// ```
    pub unsafe fn store(
        &self,
        payload: *mut u8,
        length: usize,
        index: usize,
        first: i64,
        second: i64,
    ) -> bool {
        unsafe { (self.store)(payload, length, index, first, second) == 0 }
    }

    /// Gets a pair at `index`, returning false without changing the outputs
    /// when `index >= length`.
    ///
    /// # Safety
    /// When `index < length`, `payload` must be 8-byte aligned and point into
    /// one live allocation of at least `length * 16` bytes, with that extent
    /// fitting in `isize::MAX`. The selected element must contain two
    /// initialized I64 values at offsets 0 and 8. It must not be mutated during
    /// this call or overlap either output reference. The kernel must remain
    /// alive. An out-of-bounds index accesses neither payload nor outputs.
    ///
    /// ```compile_fail,E0133
    /// use Loom::codegen::native_jit::NativeVectorPairI64Kernel;
    /// fn unchecked(kernel: &NativeVectorPairI64Kernel, payload: *const u8,
    ///              first: &mut i64, second: &mut i64) {
    ///     kernel.get(payload, 1, 0, first, second);
    /// }
    /// ```
    pub unsafe fn get(
        &self,
        payload: *const u8,
        length: usize,
        index: usize,
        first: &mut i64,
        second: &mut i64,
    ) -> bool {
        unsafe { (self.get)(payload, length, index, first, second) == 0 }
    }

    pub fn clif(&self) -> &str {
        &self.clif
    }

    pub fn audit(&self) -> &NativeVectorPairI64KernelAudit {
        &self.audit
    }
}

impl Drop for NativeVectorPairI64Kernel {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            unsafe { module.free_memory() };
        }
    }
}

pub fn compile_vector_pair_i64_kernel(
    target_layout: &SelectedTarget,
    element_layout: &VectorElementLayout,
) -> NativeJitResult<NativeVectorPairI64Kernel> {
    let first = component_for_path(element_layout, &[0])?;
    let second = component_for_path(element_layout, &[1])?;
    if first.ty != LirType::I64
        || second.ty != LirType::I64
        || element_layout.components.len() != 2
        || element_layout.size != 16
        || element_layout.alignment != 8
        || element_layout.stride != 16
    {
        return Err(NativeJitError::UnsupportedValueShape(
            "Pair<I64,I64> requires the classifier-derived 16/8/16 direct layout".into(),
        ));
    }

    let isa = target::host_isa(target_layout)?.into_isa();
    element_layout
        .validate_i64_storage(target_layout, true)
        .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
    let jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    let mut module = JITModule::new(jit_builder);
    let pointer = module.target_config().pointer_type();

    let mut store_context = module.make_context();
    store_context.func.name = UserFuncName::user(0, 0);
    for ty in [pointer, pointer, pointer, types::I64, types::I64] {
        store_context.func.signature.params.push(AbiParam::new(ty));
    }
    store_context
        .func
        .signature
        .returns
        .push(AbiParam::new(types::I32));
    let store_id = module.declare_function(
        "loom_vector_pair_i64_store",
        Linkage::Local,
        &store_context.func.signature,
    )?;
    emit_store(
        &mut store_context.func,
        element_layout.stride,
        first.offset,
        second.offset,
    );
    let store_clif = store_context.func.display().to_string();
    module.define_function(store_id, &mut store_context)?;
    let store_bytes = store_context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or(0);

    let mut get_context = module.make_context();
    get_context.func.name = UserFuncName::user(0, 1);
    for ty in [pointer, pointer, pointer, pointer, pointer] {
        get_context.func.signature.params.push(AbiParam::new(ty));
    }
    get_context
        .func
        .signature
        .returns
        .push(AbiParam::new(types::I32));
    let get_id = module.declare_function(
        "loom_vector_pair_i64_get",
        Linkage::Local,
        &get_context.func.signature,
    )?;
    emit_get(
        &mut get_context.func,
        element_layout.stride,
        first.offset,
        second.offset,
    );
    let get_clif = get_context.func.display().to_string();
    module.define_function(get_id, &mut get_context)?;
    let get_bytes = get_context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or(0);

    module
        .finalize_definitions()
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let store = unsafe { std::mem::transmute(module.get_finalized_function(store_id)) };
    let get = unsafe { std::mem::transmute(module.get_finalized_function(get_id)) };
    Ok(NativeVectorPairI64Kernel {
        module: Some(module),
        store,
        get,
        clif: format!("{store_clif}\n{get_clif}"),
        audit: NativeVectorPairI64KernelAudit {
            construction_scalar_stores_per_element: 2,
            retrieval_scalar_loads_per_element: 2,
            padding_loads: 0,
            padding_stores: 0,
            retains: 0,
            releases: 0,
            managed_drop_glue_calls: 0,
            native_code_bytes: store_bytes + get_bytes,
        },
    })
}

fn component_for_path<'a>(
    layout: &'a VectorElementLayout,
    path: &[u16],
) -> NativeJitResult<&'a crate::lir::module::RepresentationMemoryComponent> {
    layout
        .components
        .iter()
        .find(|component| component.path.as_slice() == path)
        .ok_or_else(|| {
            NativeJitError::UnsupportedValueShape(format!(
                "missing Pair<I64,I64> component path {path:?}"
            ))
        })
}

fn emit_store(
    function: &mut cranelift_codegen::ir::Function,
    stride: u32,
    first_offset: u32,
    second_offset: u32,
) {
    let mut context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(function, &mut context);
    let entry = builder.create_block();
    let in_bounds = builder.create_block();
    let failed = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    let params = builder.block_params(entry).to_vec();
    let condition = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[2],
        params[1],
    );
    builder.ins().brif(condition, in_bounds, &[], failed, &[]);
    builder.seal_block(entry);

    builder.switch_to_block(in_bounds);
    let byte_offset = builder.ins().imul_imm(params[2], i64::from(stride));
    let element_base = builder.ins().iadd(params[0], byte_offset);
    let first_address = builder
        .ins()
        .iadd_imm(element_base, i64::from(first_offset));
    let second_address = builder
        .ins()
        .iadd_imm(element_base, i64::from(second_offset));
    builder
        .ins()
        .store(MemFlagsData::trusted(), params[3], first_address, 0);
    builder
        .ins()
        .store(MemFlagsData::trusted(), params[4], second_address, 0);
    let success = builder.ins().iconst(types::I32, 0);
    builder.ins().return_(&[success]);
    builder.seal_block(in_bounds);

    builder.switch_to_block(failed);
    let failure = builder.ins().iconst(types::I32, 1);
    builder.ins().return_(&[failure]);
    builder.seal_block(failed);
    builder.finalize();
}

fn emit_get(
    function: &mut cranelift_codegen::ir::Function,
    stride: u32,
    first_offset: u32,
    second_offset: u32,
) {
    let mut context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(function, &mut context);
    let entry = builder.create_block();
    let in_bounds = builder.create_block();
    let failed = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    builder.switch_to_block(entry);
    let params = builder.block_params(entry).to_vec();
    let condition = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[2],
        params[1],
    );
    builder.ins().brif(condition, in_bounds, &[], failed, &[]);
    builder.seal_block(entry);

    builder.switch_to_block(in_bounds);
    let byte_offset = builder.ins().imul_imm(params[2], i64::from(stride));
    let element_base = builder.ins().iadd(params[0], byte_offset);
    let first_address = builder
        .ins()
        .iadd_imm(element_base, i64::from(first_offset));
    let second_address = builder
        .ins()
        .iadd_imm(element_base, i64::from(second_offset));
    let first = builder
        .ins()
        .load(types::I64, MemFlagsData::trusted(), first_address, 0);
    let second = builder
        .ins()
        .load(types::I64, MemFlagsData::trusted(), second_address, 0);
    builder
        .ins()
        .store(MemFlagsData::trusted(), first, params[3], 0);
    builder
        .ins()
        .store(MemFlagsData::trusted(), second, params[4], 0);
    let success = builder.ins().iconst(types::I32, 0);
    builder.ins().return_(&[success]);
    builder.seal_block(in_bounds);

    builder.switch_to_block(failed);
    let failure = builder.ins().iconst(types::I32, 1);
    builder.ins().return_(&[failure]);
    builder.seal_block(failed);
    builder.finalize();
}
