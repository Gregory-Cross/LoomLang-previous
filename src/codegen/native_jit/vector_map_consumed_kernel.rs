use super::aligned_buffer::AlignedNativeBuffer;
use super::{NativeJitError, NativeJitResult, target};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_element_layout::PublishedVectorAllocationProof;
use crate::compiler::vector_map_consumed::{
    ConsumedVectorMapEvent, ConsumedVectorMapPlan, TrivialVectorElementValue,
    TrivialVectorMapMapper, checked_destination_map_allocation,
    validate_disjoint_live_allocation_proofs,
};
use cranelift_codegen::ir::{AbiParam, BlockArg, InstBuilder, MemFlagsData, UserFuncName, types};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};

type NativeConsumedMapEntry = unsafe extern "C" fn(*const u8, *mut u8, usize);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeConsumedVectorMapKernelAudit {
    pub source_scalar_loads_per_element: u32,
    pub mapper_evaluations_per_element: u32,
    pub destination_scalar_stores_per_element: u32,
    pub destination_allocations: u32,
    pub source_frees: u32,
    pub destination_publications: u32,
    pub retains: u32,
    pub releases: u32,
    pub padding_loads: u32,
    pub padding_stores: u32,
    pub native_code_bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeConsumedVectorMapReport {
    pub values: Box<[TrivialVectorElementValue]>,
    /// Expected semantic events reconstructed from validated inputs and
    /// observed result values. These are not callback-observed JIT events.
    pub expected_semantic_events: Box<[ConsumedVectorMapEvent]>,
    /// Static facts derived from the finalized native artifact.
    pub derived_static_audit: NativeConsumedVectorMapKernelAudit,
    pub allocations_are_distinct: bool,
    destination_storage_bytes: usize,
}

impl NativeConsumedVectorMapReport {
    pub fn destination_storage_bytes(&self) -> usize {
        self.destination_storage_bytes
    }
}

pub struct NativeConsumedVectorMapKernel {
    module: Option<JITModule>,
    entry: NativeConsumedMapEntry,
    plan: ConsumedVectorMapPlan,
    target: SelectedTarget,
    clif: String,
    audit: NativeConsumedVectorMapKernelAudit,
}

impl NativeConsumedVectorMapKernel {
    pub fn run(
        &self,
        source: &[TrivialVectorElementValue],
    ) -> NativeJitResult<NativeConsumedVectorMapReport> {
        validate_values(source, self.plan.source_element.components.len(), "source")?;
        let source_bytes = payload_bytes(
            source.len(),
            self.plan.source_element.element_stride,
            "source",
        )?;
        let source_allocation = checked_destination_map_allocation(
            source.len() as u64,
            &self.plan.source_element,
            self.target.layout(),
            u64::MAX,
            u64::MAX,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let destination_allocation = checked_destination_map_allocation(
            source.len() as u64,
            &self.plan.destination_element,
            self.target.layout(),
            u64::MAX,
            u64::MAX,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        debug_assert_eq!(source_allocation.payload_bytes, source_bytes as u64);
        let mut source_storage = AlignedNativeBuffer::new(
            source_allocation.allocation_size,
            source_allocation.allocation_alignment as u32,
        )?;
        let mut destination_storage = AlignedNativeBuffer::new(
            destination_allocation.allocation_size,
            destination_allocation.allocation_alignment as u32,
        )?;
        let source_allocation_base = source_storage.as_mut_ptr();
        let destination_allocation_base = destination_storage.as_mut_ptr();
        // SAFETY: both payload offsets were checked against their complete
        // allocation sizes by the allocation planners above.
        let source_base =
            unsafe { source_allocation_base.add(source_allocation.payload_offset as usize) };
        let destination_base = unsafe {
            destination_allocation_base.add(destination_allocation.payload_offset as usize)
        };
        let source_proof = PublishedVectorAllocationProof::new(
            source_allocation_base as usize as u64,
            source.len() as u64,
            self.plan.source_element.element_size,
            self.plan.source_element.element_stride,
            self.plan.source_element.element_alignment,
            &self.target,
            source_storage.logical_size() as u64,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let destination_proof = PublishedVectorAllocationProof::new(
            destination_allocation_base as usize as u64,
            source.len() as u64,
            self.plan.destination_element.element_size,
            self.plan.destination_element.element_stride,
            self.plan.destination_element.element_alignment,
            &self.target,
            destination_storage.logical_size() as u64,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        validate_trivial_component_domains(&source_proof, &self.plan.source_element, source.len())?;
        validate_trivial_component_domains(
            &destination_proof,
            &self.plan.destination_element,
            source.len(),
        )?;
        encode_values(
            source,
            source_base,
            &self.plan.source_element.components,
            self.plan.source_element.element_stride,
        );
        validate_disjoint_live_allocation_proofs(&source_proof, &destination_proof, &self.target)
            .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let allocations_are_distinct = source_allocation_base != destination_allocation_base;

        unsafe { (self.entry)(source_base, destination_base, source.len()) };
        let values = decode_values(
            source.len(),
            destination_base,
            &self.plan.destination_element.components,
            self.plan.destination_element.element_stride,
        );
        drop(source_storage);
        let expected_semantic_events = expected_semantic_events_from_values(
            &self.plan,
            source,
            &values,
            destination_allocation.allocation_size,
        );
        Ok(NativeConsumedVectorMapReport {
            values,
            expected_semantic_events,
            derived_static_audit: self.audit.clone(),
            allocations_are_distinct,
            destination_storage_bytes: destination_storage.logical_size(),
        })
    }

    pub fn clif(&self) -> &str {
        &self.clif
    }

    pub fn audit(&self) -> &NativeConsumedVectorMapKernelAudit {
        &self.audit
    }
}

impl Drop for NativeConsumedVectorMapKernel {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            unsafe { module.free_memory() };
        }
    }
}

/// Implements `impl:COLL-VECTOR-CONSUMED-MAP-NATIVE`.
/// Validates `impl:COLL-VECTOR-CONSUMED-MAP-NATIVE-VALIDATOR`.
pub fn compile_consumed_vector_map_kernel(
    target_layout: &SelectedTarget,
    plan: &ConsumedVectorMapPlan,
) -> NativeJitResult<NativeConsumedVectorMapKernel> {
    if plan
        .source_element
        .components
        .iter()
        .chain(plan.destination_element.components.iter())
        .any(|component| component.machine_type != crate::lir::types::LirType::I64)
    {
        return Err(NativeJitError::UnsupportedValueShape(
            "V2.4A native maps accept only direct I64 scalar components".into(),
        ));
    }
    let isa = target::host_isa(target_layout)?.into_isa();
    let jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    let mut module = JITModule::new(jit_builder);
    let pointer = module.target_config().pointer_type();
    let mut context = module.make_context();
    context.func.name = UserFuncName::user(0, 0);
    context.func.signature.params.push(AbiParam::new(pointer));
    context.func.signature.params.push(AbiParam::new(pointer));
    context.func.signature.params.push(AbiParam::new(pointer));
    let function = module.declare_function(
        "loom_consumed_vector_map_direct_trivial",
        Linkage::Local,
        &context.func.signature,
    )?;
    emit_kernel(&mut context.func, pointer, plan);
    let clif = context.func.display().to_string();
    module.define_function(function, &mut context)?;
    let native_code_bytes = context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or(0);
    module
        .finalize_definitions()
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let entry = unsafe { std::mem::transmute(module.get_finalized_function(function)) };
    Ok(NativeConsumedVectorMapKernel {
        module: Some(module),
        entry,
        plan: plan.clone(),
        target: target_layout.clone(),
        clif,
        audit: NativeConsumedVectorMapKernelAudit {
            source_scalar_loads_per_element: plan.source_element.components.len() as u32,
            mapper_evaluations_per_element: 1,
            destination_scalar_stores_per_element: plan.destination_element.components.len() as u32,
            destination_allocations: 1,
            source_frees: 1,
            destination_publications: 1,
            retains: 0,
            releases: 0,
            padding_loads: 0,
            padding_stores: 0,
            native_code_bytes,
        },
    })
}

fn emit_kernel(
    function: &mut cranelift_codegen::ir::Function,
    pointer: cranelift_codegen::ir::Type,
    plan: &ConsumedVectorMapPlan,
) {
    let mut context = FunctionBuilderContext::new();
    let mut builder = FunctionBuilder::new(function, &mut context);
    let entry = builder.create_block();
    let header = builder.create_block();
    let body = builder.create_block();
    let exit = builder.create_block();
    builder.append_block_params_for_function_params(entry);
    for _ in 0..4 {
        builder.append_block_param(header, pointer);
        builder.append_block_param(body, pointer);
    }
    builder.switch_to_block(entry);
    let params = builder.block_params(entry).to_vec();
    let zero = builder.ins().iconst(pointer, 0);
    builder.ins().jump(
        header,
        &[
            BlockArg::Value(params[0]),
            BlockArg::Value(params[1]),
            BlockArg::Value(params[2]),
            BlockArg::Value(zero),
        ],
    );
    builder.seal_block(entry);

    builder.switch_to_block(header);
    let params = builder.block_params(header).to_vec();
    let in_range = builder.ins().icmp(
        cranelift_codegen::ir::condcodes::IntCC::UnsignedLessThan,
        params[3],
        params[2],
    );
    builder.ins().brif(
        in_range,
        body,
        &params
            .iter()
            .copied()
            .map(BlockArg::Value)
            .collect::<Vec<_>>(),
        exit,
        &[],
    );

    builder.switch_to_block(body);
    let params = builder.block_params(body).to_vec();
    let source_element_offset = builder
        .ins()
        .imul_imm(params[3], i64::from(plan.source_element.element_stride));
    let source_element = builder.ins().iadd(params[0], source_element_offset);
    let mut inputs = Vec::new();
    for component in plan.source_element.components.iter() {
        let address = builder
            .ins()
            .iadd_imm(source_element, i64::from(component.physical_offset));
        inputs.push(
            builder
                .ins()
                .load(types::I64, MemFlagsData::trusted(), address, 0),
        );
    }
    let outputs = match plan.mapper {
        TrivialVectorMapMapper::I64IncrementOne => {
            vec![builder.ins().iadd_imm(inputs[0], 1)]
        }
        TrivialVectorMapMapper::PairI64Sum => {
            vec![builder.ins().iadd(inputs[0], inputs[1])]
        }
        TrivialVectorMapMapper::I64DuplicateIncrement => {
            vec![inputs[0], builder.ins().iadd_imm(inputs[0], 1)]
        }
        TrivialVectorMapMapper::PairI64Swap => vec![inputs[1], inputs[0]],
    };
    let destination_element_offset = builder.ins().imul_imm(
        params[3],
        i64::from(plan.destination_element.element_stride),
    );
    let destination_element = builder.ins().iadd(params[1], destination_element_offset);
    for (component, value) in plan.destination_element.components.iter().zip(outputs) {
        let address = builder
            .ins()
            .iadd_imm(destination_element, i64::from(component.physical_offset));
        builder
            .ins()
            .store(MemFlagsData::trusted(), value, address, 0);
    }
    let next = builder.ins().iadd_imm(params[3], 1);
    builder.ins().jump(
        header,
        &[
            BlockArg::Value(params[0]),
            BlockArg::Value(params[1]),
            BlockArg::Value(params[2]),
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

fn payload_bytes(length: usize, stride: u32, label: &str) -> NativeJitResult<usize> {
    length
        .checked_mul(stride as usize)
        .ok_or_else(|| NativeJitError::InvalidInvocation(format!("{label} payload overflow")))
}

fn validate_trivial_component_domains(
    proof: &PublishedVectorAllocationProof,
    element: &crate::compiler::vector_map_consumed::TrivialVectorMapElementPlan,
    length: usize,
) -> NativeJitResult<()> {
    if length == 0 {
        return Ok(());
    }
    let last = u64::try_from(length - 1).map_err(|_| {
        NativeJitError::InvalidInvocation(
            "native trivial-map length is not representable by its allocation proof".into(),
        )
    })?;
    for index in [0, last] {
        for component in element.components.iter() {
            proof
                .checked_native_relative_offset(
                    index,
                    component.physical_offset,
                    component.component_size,
                    component.required_alignment,
                )
                .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        }
    }
    Ok(())
}

fn validate_values(
    values: &[TrivialVectorElementValue],
    components: usize,
    label: &str,
) -> NativeJitResult<()> {
    if values
        .iter()
        .any(|value| value.components.len() != components)
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "{label} element shape mismatch"
        )));
    }
    Ok(())
}

fn encode_values(
    values: &[TrivialVectorElementValue],
    payload: *mut u8,
    components: &[crate::compiler::vector_map_consumed::TrivialVectorMapComponentPlan],
    stride: u32,
) {
    for (index, element) in values.iter().enumerate() {
        for (component, value) in components.iter().zip(element.components.iter().copied()) {
            let offset = index * stride as usize + component.physical_offset as usize;
            unsafe { payload.add(offset).cast::<i64>().write(value) };
        }
    }
}

fn decode_values(
    length: usize,
    payload: *const u8,
    components: &[crate::compiler::vector_map_consumed::TrivialVectorMapComponentPlan],
    stride: u32,
) -> Box<[TrivialVectorElementValue]> {
    (0..length)
        .map(|index| TrivialVectorElementValue {
            components: components
                .iter()
                .map(|component| {
                    let offset = index * stride as usize + component.physical_offset as usize;
                    unsafe { payload.add(offset).cast::<i64>().read() }
                })
                .collect(),
        })
        .collect()
}

fn expected_semantic_events_from_values(
    plan: &ConsumedVectorMapPlan,
    source: &[TrivialVectorElementValue],
    destination: &[TrivialVectorElementValue],
    destination_bytes: u64,
) -> Box<[ConsumedVectorMapEvent]> {
    let mut events = vec![ConsumedVectorMapEvent::DestinationAllocated {
        bytes: destination_bytes,
    }];
    for (index, (input, output)) in source.iter().zip(destination).enumerate() {
        let index = index as u64;
        for (component_ordinal, value) in input.components.iter().copied().enumerate() {
            events.push(ConsumedVectorMapEvent::SourceComponentLoaded {
                index,
                component_ordinal: component_ordinal as u32,
                value,
            });
        }
        events.push(ConsumedVectorMapEvent::MapperEvaluated {
            index,
            input: input.components.clone(),
            output: output.components.clone(),
        });
        for (component_ordinal, value) in output.components.iter().copied().enumerate() {
            events.push(ConsumedVectorMapEvent::DestinationComponentStored {
                index,
                component_ordinal: component_ordinal as u32,
                value,
            });
        }
        let prefix = index + 1;
        events.push(ConsumedVectorMapEvent::DualPrefixAdvanced {
            source_consumed_prefix: prefix,
            destination_initialized_prefix: prefix,
        });
    }
    debug_assert_eq!(
        plan.destination_element.components.len(),
        destination
            .first()
            .map_or(plan.destination_element.components.len(), |value| value
                .components
                .len())
    );
    events.push(ConsumedVectorMapEvent::SourceAllocationFreed);
    events.push(ConsumedVectorMapEvent::DestinationPublished);
    events.into_boxed_slice()
}
