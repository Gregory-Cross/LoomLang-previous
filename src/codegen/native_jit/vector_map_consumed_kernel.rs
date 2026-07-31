use super::{NativeJitError, NativeJitResult, target};
use crate::compiler::target_layout::SelectedTarget;
use crate::compiler::vector_map_consumed::{
    ConsumedVectorMapEvent, ConsumedVectorMapPlan, TrivialVectorElementValue,
    TrivialVectorMapMapper, VectorMapAllocationRange, checked_destination_map_allocation,
    validate_disjoint_live_allocations,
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
    pub events: Box<[ConsumedVectorMapEvent]>,
    pub allocations_are_distinct: bool,
    destination_storage: Box<[u64]>,
}

impl NativeConsumedVectorMapReport {
    pub fn destination_storage_bytes(&self) -> usize {
        self.destination_storage.len() * std::mem::size_of::<u64>()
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
        let destination_bytes = payload_bytes(
            source.len(),
            self.plan.destination_element.element_stride,
            "destination",
        )?;
        let allocation = checked_destination_map_allocation(
            source.len() as u64,
            &self.plan.destination_element,
            self.target.layout(),
            u64::MAX,
            u64::MAX,
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        debug_assert_eq!(allocation.payload_bytes, destination_bytes as u64);
        let mut source_words = vec![0_u64; source_bytes.div_ceil(8).max(1)];
        let mut destination_words =
            vec![0_u64; (allocation.allocation_size as usize).div_ceil(8).max(1)];
        let source_base = source_words.as_mut_ptr().cast::<u8>();
        let destination_allocation_base = destination_words.as_mut_ptr().cast::<u8>();
        let destination_base =
            unsafe { destination_allocation_base.add(allocation.payload_offset as usize) };
        encode_values(
            source,
            source_base,
            &self.plan.source_element.components,
            self.plan.source_element.element_stride,
        );
        validate_disjoint_live_allocations(
            VectorMapAllocationRange {
                base: source_base as usize as u64,
                size: source_bytes as u64,
            },
            VectorMapAllocationRange {
                base: destination_allocation_base as usize as u64,
                size: allocation.allocation_size,
            },
            self.target.layout(),
        )
        .map_err(|error| NativeJitError::InvalidInvocation(error.to_string()))?;
        let allocations_are_distinct = source_base != destination_allocation_base;

        unsafe { (self.entry)(source_base, destination_base, source.len()) };
        let values = decode_values(
            source.len(),
            destination_base,
            &self.plan.destination_element.components,
            self.plan.destination_element.element_stride,
        );
        drop(source_words);
        let events = semantic_events(&self.plan, source, &values, allocation.allocation_size);
        Ok(NativeConsumedVectorMapReport {
            values,
            events,
            allocations_are_distinct,
            destination_storage: destination_words.into_boxed_slice(),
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

fn semantic_events(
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
