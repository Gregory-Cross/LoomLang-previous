use super::{NativeJitError, NativeJitResult, target};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::VectorElementLayout;
use crate::lir::types::LirType;
use cranelift_codegen::ir::{AbiParam, BlockArg, InstBuilder, MemFlagsData, UserFuncName, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NativeVectorI64Transform {
    WrappingAdd(i64),
    WrappingMultiply(i64),
    BitXor(i64),
    Composed {
        inner: NativeVectorI64PrimitiveTransform,
        outer: NativeVectorI64PrimitiveTransform,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NativeVectorI64PrimitiveTransform {
    WrappingAdd(i64),
    WrappingMultiply(i64),
    BitXor(i64),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeVectorI64KernelAudit {
    pub loop_condition_checks: u32,
    pub traversal_element_loads: u32,
    pub traversal_element_stores: u32,
    pub traversal_element_bounds_checks: u32,
    pub heap_allocations: u32,
    pub retains: u32,
    pub releases: u32,
    pub loop_backedges: u32,
    pub native_code_bytes: usize,
}

type NativeKernelEntry = unsafe extern "C" fn(*mut i64, usize);

pub struct NativeVectorI64Kernel {
    module: Option<JITModule>,
    entry: NativeKernelEntry,
    clif: String,
    audit: NativeVectorI64KernelAudit,
}

impl NativeVectorI64Kernel {
    /// Applies the compiled transform to a contiguous I64 payload.
    ///
    /// # Safety
    /// For nonzero `length`, `payload` must be aligned for I64 and point to
    /// `length` initialized I64 values in one live allocation. Its byte extent
    /// must fit in `isize::MAX`. The caller must have exclusive access to those
    /// values for the whole call; no alias may read or write them concurrently.
    /// For zero length no memory is accessed. The kernel must remain alive.
    ///
    /// ```compile_fail,E0133
    /// use Loom::codegen::native_jit::NativeVectorI64Kernel;
    /// fn unchecked(kernel: &NativeVectorI64Kernel, payload: *mut i64) {
    ///     kernel.run(payload, 1);
    /// }
    /// ```
    pub unsafe fn run(&self, payload: *mut i64, length: usize) {
        unsafe { (self.entry)(payload, length) };
    }

    pub fn clif(&self) -> &str {
        &self.clif
    }

    pub fn audit(&self) -> &NativeVectorI64KernelAudit {
        &self.audit
    }
}

impl Drop for NativeVectorI64Kernel {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            // JITModule deliberately requires explicit finalized-code release.
            unsafe { module.free_memory() };
        }
    }
}

/// Emits one canonical capability-validated vector traversal loop. The
/// capability itself is erased here; real Cranelift load/store side effects
/// provide the backend memory semantics.
pub fn compile_vector_i64_kernel(
    target_layout: &SelectedTarget,
    element_layout: &VectorElementLayout,
    transform: NativeVectorI64Transform,
) -> NativeJitResult<NativeVectorI64Kernel> {
    let [component] = element_layout.components.as_ref() else {
        return Err(NativeJitError::UnsupportedValueShape(
            "Vector<I64> requires exactly one physical component".into(),
        ));
    };
    if component.ty != LirType::I64
        || element_layout.size != 8
        || element_layout.alignment != 8
        || element_layout.stride < element_layout.size
    {
        return Err(NativeJitError::UnsupportedValueShape(
            "Vector<I64> element layout does not match the I64 machine contract".into(),
        ));
    }
    let stride = i64::from(element_layout.stride);
    let component_offset = i64::from(component.offset);
    let isa = target::host_isa(target_layout)?.into_isa();
    element_layout
        .validate_i64_storage(target_layout, false)
        .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
    let jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    let mut module = JITModule::new(jit_builder);
    let pointer = module.target_config().pointer_type();
    let mut context = module.make_context();
    context.func.name = UserFuncName::user(0, 0);
    context.func.signature.params.push(AbiParam::new(pointer));
    context.func.signature.params.push(AbiParam::new(pointer));

    let function = module.declare_function(
        "loom_vector_i64_map_kernel",
        Linkage::Local,
        &context.func.signature,
    )?;
    let mut builder_context = FunctionBuilderContext::new();
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let entry = builder.create_block();
        let header = builder.create_block();
        let body = builder.create_block();
        let exit = builder.create_block();
        builder.append_block_params_for_function_params(entry);
        for _ in 0..3 {
            builder.append_block_param(header, pointer);
            builder.append_block_param(body, pointer);
        }
        builder.append_block_param(exit, pointer);

        builder.switch_to_block(entry);
        let payload = builder.block_params(entry)[0];
        let length = builder.block_params(entry)[1];
        let zero = builder.ins().iconst(pointer, 0);
        builder.ins().jump(
            header,
            &[
                BlockArg::Value(payload),
                BlockArg::Value(length),
                BlockArg::Value(zero),
            ],
        );
        builder.seal_block(entry);

        builder.switch_to_block(header);
        let params = builder.block_params(header).to_vec();
        let condition = builder.ins().icmp(
            cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
            params[2],
            params[1],
        );
        builder.ins().brif(
            condition,
            body,
            &[
                BlockArg::Value(params[0]),
                BlockArg::Value(params[1]),
                BlockArg::Value(params[2]),
            ],
            exit,
            &[BlockArg::Value(params[0])],
        );

        builder.switch_to_block(body);
        let params = builder.block_params(body).to_vec();
        let byte_offset = builder.ins().imul_imm(params[2], stride);
        let element_base = builder.ins().iadd(params[0], byte_offset);
        let address = builder.ins().iadd_imm(element_base, component_offset);
        let value = builder
            .ins()
            .load(types::I64, MemFlagsData::trusted(), address, 0);
        let emit_primitive =
            |builder: &mut FunctionBuilder<'_>,
             value,
             primitive: NativeVectorI64PrimitiveTransform| {
                match primitive {
                    NativeVectorI64PrimitiveTransform::WrappingAdd(addend) => {
                        builder.ins().iadd_imm(value, addend)
                    }
                    NativeVectorI64PrimitiveTransform::WrappingMultiply(factor) => {
                        builder.ins().imul_imm(value, factor)
                    }
                    NativeVectorI64PrimitiveTransform::BitXor(mask) => {
                        builder.ins().bxor_imm(value, mask)
                    }
                }
            };
        let transformed = match transform {
            NativeVectorI64Transform::WrappingAdd(addend) => builder.ins().iadd_imm(value, addend),
            NativeVectorI64Transform::WrappingMultiply(factor) => {
                builder.ins().imul_imm(value, factor)
            }
            NativeVectorI64Transform::BitXor(mask) => builder.ins().bxor_imm(value, mask),
            NativeVectorI64Transform::Composed { inner, outer } => {
                let intermediate = emit_primitive(&mut builder, value, inner);
                emit_primitive(&mut builder, intermediate, outer)
            }
        };
        builder
            .ins()
            .store(MemFlagsData::trusted(), transformed, address, 0);
        let next = builder.ins().iadd_imm(params[2], 1);
        builder.ins().jump(
            header,
            &[
                BlockArg::Value(params[0]),
                BlockArg::Value(params[1]),
                BlockArg::Value(next),
            ],
        );

        builder.switch_to_block(exit);
        builder.ins().return_(&[]);
        builder.seal_block(body);
        builder.seal_block(header);
        builder.seal_block(exit);
        builder.finalize();
    }
    let clif = context.func.display().to_string();
    module.define_function(function, &mut context)?;
    let native_code_bytes = context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or(0);
    module
        .finalize_definitions()
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let entry = module.get_finalized_function(function);
    let entry: NativeKernelEntry = unsafe { std::mem::transmute(entry) };
    Ok(NativeVectorI64Kernel {
        module: Some(module),
        entry,
        clif,
        audit: NativeVectorI64KernelAudit {
            loop_condition_checks: 1,
            traversal_element_loads: 1,
            traversal_element_stores: 1,
            traversal_element_bounds_checks: 0,
            heap_allocations: 0,
            retains: 0,
            releases: 0,
            loop_backedges: 1,
            native_code_bytes,
        },
    })
}
