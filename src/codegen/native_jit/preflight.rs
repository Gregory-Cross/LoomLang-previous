use super::abi;
use super::{NativeJitError, NativeJitResult};
use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::align_up;
use crate::lir::backend_legal::{
    BackendAbiComponent, BackendInstruction, BackendInstructionData, BackendLegalFunction,
    BackendLegalLirModule, BackendTerminator, BackendValueData, BackendValueDefinition,
    BackendValueKind,
};
use crate::lir::function::{FunctionOrigin, LirCallingConvention};
use crate::lir::ids::{BackendBlockId, BackendInstId, BackendValueId, LirFunctionId};
use crate::lir::module::OwnershipClass;
use crate::lir::types::LirType;
use std::collections::HashSet;

/// Validate the complete native scalar/closure/RC contract before a `JITModule` is allocated.
///
/// This pass verifies every structural, ownership, storage, and physical-ABI
/// assumption made by the Cranelift emitter before executable memory exists.
pub(crate) fn validate(source: &BackendLegalLirModule) -> NativeJitResult<()> {
    source
        .native_s2_plans()
        .map_err(|e| NativeJitError::UnsupportedValueShape(format!("native S2 plan: {e:#}")))?;
    validate_module_scope(source)?;
    validate_representations(source)?;
    validate_abi_component(
        source,
        BackendAbiComponent {
            ty: LirType::FunctionRef,
            representation: source.function_ref_representation,
        },
        "module function-reference representation",
    )?;

    if let Some(entry) = source.entry_point {
        function(source, entry, "module entry point")?;
    }

    for (function_id, function) in source.functions.iter() {
        validate_function(source, function_id, function)?;
    }
    source
        .validate_native_callable_authority()
        .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
    Ok(())
}

fn validate_module_scope(source: &BackendLegalLirModule) -> NativeJitResult<()> {
    for (layout_id, layout) in source.materialized_sum_layouts.iter() {
        layout
            .validate(&source.representations, source.selected_target.layout())
            .map_err(|error| {
                NativeJitError::UnsupportedValueShape(format!(
                    "materialized sum layout {} failed validation: {error}",
                    layout_id.as_u32()
                ))
            })?;
    }
    for (descriptor_id, descriptor) in source.descriptors.iter() {
        let (size, alignment) = match descriptor.payload {
            crate::lir::backend_legal::RcPayloadLayout::Closure(layout) => {
                let layout = source.physical_layouts.get(layout).ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "descriptor {} has no finalized closure layout",
                        descriptor_id.as_u32()
                    ))
                })?;
                (layout.payload_size, layout.payload_alignment)
            }
            crate::lir::backend_legal::RcPayloadLayout::Dictionary(schema) => {
                let layout = source.dictionary_layouts.get(schema).ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "descriptor {} has no finalized dictionary layout",
                        descriptor_id.as_u32()
                    ))
                })?;
                (layout.size, layout.alignment)
            }
        };
        if descriptor.payload_size != size
            || descriptor.payload_alignment != alignment
            || !descriptor.payload_alignment.is_power_of_two()
        {
            return Err(NativeJitError::TargetMismatch(format!(
                "descriptor {} disagrees with its finalized payload layout",
                descriptor_id.as_u32()
            )));
        }
    }
    crate::lir::validator::validate_dictionary_payload_geometry(
        &source.dictionary_layouts,
        source.static_dictionaries.values(),
        source.dictionary_cleanup_plans.entries.values(),
        &source.representations,
        source.selected_target.layout().pointer_size,
    )
    .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
    if source
        .static_environments
        .iter()
        .any(|(_, environment)| environment.payload_size != 0)
    {
        return Err(NativeJitError::UnsupportedValueShape(
            "Sprint 8A static environments must have zero-byte payloads".into(),
        ));
    }
    for (function, frame) in source.frame_plans.iter() {
        let Some(frame) = frame else { continue };
        function_by_id(source, function, "native frame plan")?;
        for (slot, planned) in frame.slots.iter() {
            let Some(planned) = planned else { continue };
            let layout = source.physical_layouts.get(planned.layout).ok_or_else(|| {
                NativeJitError::UnsupportedValueShape(format!(
                    "frame slot {} references missing closure layout {}",
                    slot.as_u32(),
                    planned.layout.as_u32()
                ))
            })?;
            if planned.size != layout.payload_size
                || planned.alignment != layout.payload_alignment
                || !planned.alignment.is_power_of_two()
            {
                return Err(NativeJitError::TargetMismatch(format!(
                    "frame slot {} layout does not match its finalized target layout",
                    slot.as_u32()
                )));
            }
        }
    }
    Ok(())
}

fn validate_representations(source: &BackendLegalLirModule) -> NativeJitResult<()> {
    for (id, representation) in source.representations.iter() {
        let materialized_sum = source
            .materialized_sum_layouts
            .values()
            .find(|layout| layout.representation == id);
        let (expected_size, expected_alignment) = if let Some(layout) = materialized_sum {
            layout
                .validate(&source.representations, source.selected_target.layout())
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
            (layout.size, layout.alignment)
        } else if representation.aggregate.is_some() {
            if representation.alignment == 0
                || !representation.alignment.is_power_of_two()
                || representation.alignment
                    > source.selected_target.layout().maximum_aggregate_alignment
                || representation.size % representation.alignment != 0
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "aggregate representation {} has invalid size/alignment {}/{}",
                    id.as_u32(),
                    representation.size,
                    representation.alignment
                )));
            }
            // Aggregate memory maps include hidden callable code components
            // that are not present in the logical LIR value list. Their size
            // is therefore validated from the finalized map before backend
            // legalization, not reconstructed from `components` here.
            (representation.size, representation.alignment)
        } else if representation.components.is_empty() {
            (0, 1)
        } else if representation.components.len() == 1 {
            let scalar = source
                .selected_target
                .layout()
                .scalar(&representation.components[0])
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
            (scalar.size, scalar.alignment)
        } else {
            let mut size = 0u32;
            let mut alignment = 1u32;
            for ty in &representation.components {
                let scalar = source
                    .selected_target
                    .layout()
                    .scalar(ty)
                    .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
                size = align_up(size, scalar.alignment)
                    .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
                size = size.checked_add(scalar.size).ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "representation {} size overflows",
                        id.as_u32()
                    ))
                })?;
                alignment = alignment.max(scalar.alignment);
            }
            alignment = alignment.min(source.selected_target.layout().maximum_aggregate_alignment);
            size = align_up(size, alignment)
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
            (size, alignment)
        };
        if representation.size != expected_size || representation.alignment != expected_alignment {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "representation {} declares size/alignment {}/{}, expected {}/{} for the selected target",
                id.as_u32(),
                representation.size,
                representation.alignment,
                expected_size,
                expected_alignment
            )));
        }
        validate_representation_kind(source, id, representation, materialized_sum.is_some())?;
    }
    Ok(())
}

fn validate_representation_kind(
    source: &BackendLegalLirModule,
    id: RepresentationId,
    representation: &crate::lir::module::Representation,
    is_materialized_sum: bool,
) -> NativeJitResult<()> {
    let invalid = |message: &str| {
        NativeJitError::UnsupportedValueShape(format!(
            "representation {} has an invalid declared protocol: {message}",
            id.as_u32()
        ))
    };

    if representation.is_zero_sized() {
        if !representation.kind.is_plain()
            || representation
                .aggregate
                .as_ref()
                .is_some_and(|aggregate| aggregate.logical_field_ranges.is_none())
            || representation.passing != PassingMode::ZeroSized
            || representation.ownership != OwnershipClass::Trivial
        {
            return Err(invalid("malformed zero-sized representation"));
        }
        if representation.aggregate.is_none() {
            return Ok(());
        }
    }

    if representation.kind.is_p0_i64_sequence() {
        let scalar = source
            .selected_target
            .layout()
            .scalar(&LirType::EnvironmentRef)
            .map_err(|e| invalid(&e.to_string()))?;
        if scalar.size != 8
            || representation.components.as_slice() != [LirType::EnvironmentRef]
            || representation.aggregate.is_some()
            || representation.passing != PassingMode::Direct
            || !matches!(
                representation.ownership,
                OwnershipClass::Managed | OwnershipClass::BorrowableReference
            )
            || representation.size != scalar.size
            || representation.alignment != scalar.alignment
        {
            return Err(invalid("malformed private P0-S1-v1 carrier"));
        }
        return Ok(());
    }
    if representation.kind.callable_signature().is_some() {
        if representation.components.as_slice() != [LirType::FunctionRef, LirType::EnvironmentRef]
            || representation.aggregate.is_some()
            || representation.passing != PassingMode::DirectPair
            || !matches!(
                representation.ownership,
                OwnershipClass::Managed | OwnershipClass::BorrowableReference
            )
        {
            return Err(invalid("malformed callable representation"));
        }
        return Ok(());
    }

    if let Some(schema) = representation.kind.dictionary_schema() {
        if source.dictionary_layouts.get(schema).is_none()
            || representation.components.as_slice() != [LirType::EnvironmentRef]
            || representation.aggregate.is_some()
            || representation.passing != PassingMode::Direct
        {
            return Err(invalid("malformed dictionary representation"));
        }
        return Ok(());
    }

    if is_materialized_sum {
        // `MaterializedSumLayout::validate` above owns the complete carrier,
        // region, target, and classifier-declared passing-mode contract.
        return Ok(());
    }

    if let Some(aggregate) = &representation.aggregate {
        if let Some(field_ranges) = &aggregate.logical_field_ranges {
            if field_ranges.len() != aggregate.fields.len() {
                return Err(invalid("aggregate logical field/range counts differ"));
            }
            let mut cursor = 0usize;
            for (&field, range) in aggregate.fields.iter().zip(field_ranges) {
                let field = source
                    .representations
                    .get(field)
                    .ok_or_else(|| invalid("missing logical field"))?;
                let end = cursor
                    .checked_add(field.components.len())
                    .ok_or_else(|| invalid("aggregate logical range overflows"))?;
                if range.start != cursor
                    || range.end != end
                    || representation.components.get(range.clone())
                        != Some(field.components.as_slice())
                {
                    return Err(invalid(
                        "aggregate logical fields disagree with component census",
                    ));
                }
                cursor = end;
            }
            if cursor != representation.components.len() {
                return Err(invalid("aggregate logical ranges do not cover components"));
            }
        } else if aggregate.fields.len() != representation.components.len() {
            // Ordinary aggregate fields describe the legacy logical components;
            // a callable field may itself have two physical components.
            return Err(invalid("aggregate fields disagree with logical components"));
        }
        for field in &aggregate.fields {
            if source.representations.get(*field).is_none() {
                return Err(invalid(
                    "aggregate references a missing field representation",
                ));
            }
        }

        let mut paths = HashSet::new();
        let mut ranges = Vec::with_capacity(aggregate.memory.len());
        for component in &aggregate.memory {
            let Some(field) = component.path.first().copied() else {
                return Err(invalid(
                    "aggregate memory component has an empty semantic path",
                ));
            };
            if field as usize >= aggregate.fields.len() || !paths.insert(component.path.clone()) {
                return Err(invalid("aggregate memory path is invalid or duplicated"));
            }
            let scalar = source
                .representations
                .get(component.representation)
                .ok_or_else(|| invalid("aggregate memory component has no representation"))?;
            if scalar.aggregate.is_some()
                || scalar.kind.callable_signature().is_some()
                || scalar.components.as_slice() != [component.ty]
                || component.alignment == 0
                || component.alignment != scalar.alignment
                || component.offset % component.alignment != 0
            {
                return Err(invalid(
                    "aggregate memory component is non-scalar, unaligned, or ill-typed",
                ));
            }
            let end = component
                .offset
                .checked_add(scalar.size)
                .ok_or_else(|| invalid("aggregate memory component range overflows"))?;
            if end > representation.size {
                return Err(invalid("aggregate memory component exceeds its payload"));
            }
            ranges.push((component.offset, end));
        }
        ranges.sort_unstable();
        if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(invalid("aggregate memory components overlap"));
        }

        match representation.passing {
            PassingMode::ZeroSized
                if aggregate.logical_field_ranges.is_some()
                    && aggregate.memory.is_empty()
                    && representation.components.is_empty()
                    && representation.size == 0
                    && representation.alignment == 1 => {}
            PassingMode::Direct if aggregate.memory.len() == 1 => {}
            PassingMode::DirectPair if aggregate.memory.len() == 2 => {}
            PassingMode::Indirect if !aggregate.memory.is_empty() => {}
            _ => {
                return Err(invalid(
                    "aggregate lacks a memory map for its classifier-declared passing mode",
                ));
            }
        }
        return Ok(());
    }

    if representation.components.len() != 1 || representation.passing != PassingMode::Direct {
        return Err(invalid(
            "plain scalar representation must contain one direct component",
        ));
    }
    Ok(())
}

fn validate_function(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
) -> NativeJitResult<()> {
    validate_function_kind(source, function_id, function)?;
    validate_function_abi(source, function_id, function)?;
    validate_value_representations(source, function_id, function)?;

    let entry_id = function.entry_block.ok_or_else(|| {
        NativeJitError::InvalidControlFlow(format!(
            "function {} ({}) has no entry block",
            function_id.as_u32(),
            function.name
        ))
    })?;
    let entry = block(function, entry_id, "function entry block")?;
    validate_groups(
        source,
        function,
        &entry.params,
        &function
            .physical_abi
            .params
            .iter()
            .map(|parameter| component_types(&parameter.components))
            .collect::<Vec<_>>(),
        &format!("function {} entry ABI", function_id.as_u32()),
    )?;

    validate_definitions(function_id, function)?;

    for (block_id, block) in function.blocks.iter() {
        for instruction_id in &block.instructions {
            let instruction = function.instructions.get(*instruction_id).ok_or_else(|| {
                NativeJitError::InvalidControlFlow(format!(
                    "function {} block {} references missing instruction {}",
                    function_id.as_u32(),
                    block_id.as_u32(),
                    instruction_id.as_u32()
                ))
            })?;
            validate_instruction(source, function_id, function, *instruction_id, instruction)?;
        }
        let terminator = block.terminator.as_ref().ok_or_else(|| {
            NativeJitError::InvalidControlFlow(format!(
                "function {} block {} has no terminator",
                function_id.as_u32(),
                block_id.as_u32()
            ))
        })?;
        validate_terminator(source, function_id, function, block_id, terminator)?;
    }
    Ok(())
}

fn validate_function_kind(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
) -> NativeJitResult<()> {
    if matches!(function.origin, FunctionOrigin::PrivateP0S1(_)) {
        let original = source
            .private_p0_s1_source()
            .and_then(|module| module.functions.get(function_id));
        if original.is_some_and(|original| {
            original.origin == function.origin
                && original.calling_convention == function.calling_convention
                && original.abi_signature == function.abi_signature
        }) {
            return Ok(());
        }
    }
    let supported = matches!(
        (function.origin, function.calling_convention),
        (
            FunctionOrigin::Source(_),
            LirCallingConvention::LoomInternal
        ) | (
            FunctionOrigin::ClosureHelper { .. },
            LirCallingConvention::ClosureEntry
        ) | (
            FunctionOrigin::DropGlue { .. },
            LirCallingConvention::RuntimeCallback
        ) | (
            FunctionOrigin::SumDropGlue { .. },
            LirCallingConvention::RuntimeCallback
        ) | (
            FunctionOrigin::DictionaryDropGlue { .. },
            LirCallingConvention::RuntimeCallback
        )
    );
    if supported {
        return Ok(());
    }
    Err(NativeJitError::UnsupportedInstruction(format!(
        "function {} ({}) has unsupported native origin/convention {:?}/{:?}",
        function_id.as_u32(),
        function.name,
        function.origin,
        function.calling_convention
    )))
}

fn validate_function_abi(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
) -> NativeJitResult<()> {
    if matches!(
        function.origin,
        FunctionOrigin::DropGlue { .. }
            | FunctionOrigin::SumDropGlue { .. }
            | FunctionOrigin::DictionaryDropGlue { .. }
    ) {
        let valid = function.physical_abi.params.len() == 1
            && function.physical_abi.params[0].components.len() == 1
            && function.physical_abi.params[0].components[0].ty == LirType::DroppingEnvironmentRef
            && function.physical_abi.returns.is_empty();
        if !valid {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "drop glue {} does not have exactly one DroppingEnvironmentRef and no results",
                function_id.as_u32()
            )));
        }
    }
    if function.calling_convention == LirCallingConvention::ClosureEntry
        && function.physical_abi.params.iter().any(|parameter| {
            parameter.role == crate::lir::types::AbiParameterRole::HiddenEnvironment
                && parameter.ownership != crate::lir::types::ParameterOwnership::Borrowed
        })
    {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "function {} has a non-borrowed hidden environment and is not stack-safe",
            function_id.as_u32()
        )));
    }
    for (index, parameter) in function.physical_abi.params.iter().enumerate() {
        if parameter.components.is_empty() {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "function {} physical parameter {} has no direct components",
                function_id.as_u32(),
                index
            )));
        }
        for component in &parameter.components {
            validate_abi_component(
                source,
                *component,
                &format!("function {} parameter {}", function_id.as_u32(), index),
            )?;
        }
    }
    for (index, result) in function.physical_abi.returns.iter().enumerate() {
        if result.components.is_empty() {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "function {} physical result {} has no direct components",
                function_id.as_u32(),
                index
            )));
        }
        for component in &result.components {
            validate_abi_component(
                source,
                *component,
                &format!("function {} result {}", function_id.as_u32(), index),
            )?;
        }
    }
    let host_parameters = function
        .physical_abi
        .params
        .iter()
        .filter(|parameter| parameter.role == crate::lir::types::AbiParameterRole::User)
        .flat_map(|parameter| parameter.components.iter().copied())
        .collect::<Vec<_>>();
    let results = function
        .physical_abi
        .returns
        .iter()
        .flat_map(|result| result.components.iter().copied())
        .collect::<Vec<_>>();
    let mut closure_parameters = vec![BackendAbiComponent {
        ty: LirType::FunctionRef,
        representation: source.function_ref_representation,
    }];
    closure_parameters.extend(
        function
            .physical_abi
            .params
            .iter()
            .flat_map(|parameter| parameter.components.iter().copied()),
    );
    validate_flat_memory_plan(
        source,
        &function.physical_abi.host_parameters,
        &host_parameters,
        &format!("function {} host parameters", function_id.as_u32()),
    )?;
    validate_flat_memory_plan(
        source,
        &function.physical_abi.host_results,
        &results,
        &format!("function {} host results", function_id.as_u32()),
    )?;
    validate_flat_memory_plan(
        source,
        &function.physical_abi.closure_invocation_parameters,
        &closure_parameters,
        &format!("function {} closure invocation", function_id.as_u32()),
    )?;
    Ok(())
}

fn validate_flat_memory_plan(
    source: &BackendLegalLirModule,
    plan: &crate::lir::backend_legal::FlatMemoryPlan,
    expected: &[BackendAbiComponent],
    context: &str,
) -> NativeJitResult<()> {
    if plan.target != source.target_fingerprint() {
        return Err(NativeJitError::TargetMismatch(format!(
            "{context} plan was finalized for a different target"
        )));
    }
    if plan.components.len() != expected.len() || !plan.payload_alignment.is_power_of_two() {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "{context} has an invalid flat component count or alignment"
        )));
    }
    let mut previous_end = 0_u32;
    for (index, (component, expected)) in plan.components.iter().zip(expected).enumerate() {
        let scalar = source
            .selected_target
            .layout()
            .scalar(&expected.ty)
            .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
        let expected_ownership =
            match representation(source, expected.representation, context)?.ownership {
                crate::lir::module::OwnershipClass::Trivial => {
                    crate::lir::backend_legal::MemoryComponentOwnership::Trivial
                }
                crate::lir::module::OwnershipClass::BorrowableReference => {
                    crate::lir::backend_legal::MemoryComponentOwnership::Borrowed
                }
                crate::lir::module::OwnershipClass::Managed => {
                    crate::lir::backend_legal::MemoryComponentOwnership::OwnedTransfer
                }
            };
        let end = component.offset.checked_add(scalar.size).ok_or_else(|| {
            NativeJitError::UnsupportedValueShape(format!("{context} component overflow"))
        })?;
        if component.component as usize != index
            || component.ty != expected.ty
            || component.alignment != scalar.alignment
            || component.offset % scalar.alignment != 0
            || component.offset < previous_end
            || end > plan.payload_size
            || component.path.as_slice() != [index as u16]
            || component.ownership != expected_ownership
        {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "{context} component {index} violates its finalized flat memory plan"
            )));
        }
        previous_end = end;
    }
    Ok(())
}

fn validate_abi_component(
    source: &BackendLegalLirModule,
    component: BackendAbiComponent,
    context: &str,
) -> NativeJitResult<()> {
    let representation = representation(source, component.representation, context)?;
    if representation.passing != PassingMode::Direct
        || representation.components.as_slice() != [component.ty]
    {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "{context} component {:?} uses non-scalar representation {} ({:?}, {:?})",
            component.ty,
            component.representation.as_u32(),
            representation.passing,
            representation.components
        )));
    }
    Ok(())
}

fn validate_value_representations(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
) -> NativeJitResult<()> {
    for (value_id, value) in function.values.iter() {
        let context = format!(
            "function {} value {}",
            function_id.as_u32(),
            value_id.as_u32()
        );
        let representation = representation(source, value.representation, &context)?;
        if representation.passing == PassingMode::Indirect {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "{context} requires indirect representation {}",
                value.representation.as_u32()
            )));
        }
        if representation.passing == PassingMode::ZeroSized {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "{context} materializes a zero-sized representation as an SSA value"
            )));
        }

        let callable = matches!(value.kind, BackendValueKind::Callable { .. });
        let expected_logical = match value.kind {
            BackendValueKind::Scalar(ty) => ty,
            BackendValueKind::FunctionRef => LirType::FunctionRef,
            BackendValueKind::Callable { .. }
            | BackendValueKind::PublishedEnvironment { .. }
            | BackendValueKind::RawStackDictionary { .. }
            | BackendValueKind::RawHeapDictionary { .. }
            | BackendValueKind::PublishedDictionary { .. }
            | BackendValueKind::DictionaryRef { .. } => LirType::EnvironmentRef,
            BackendValueKind::RawStackEnvironment { .. }
            | BackendValueKind::RawHeapEnvironment { .. } => LirType::EnvironmentRef,
            BackendValueKind::DroppingEnvironment { .. }
            | BackendValueKind::SumDroppingEnvironment { .. }
            | BackendValueKind::DictionaryDroppingEnvironment { .. } => {
                LirType::DroppingEnvironmentRef
            }
        };
        let representation_matches = if callable {
            representation.passing == PassingMode::DirectPair
                && representation.components.as_slice()
                    == [LirType::FunctionRef, LirType::EnvironmentRef]
                && representation.kind.callable_signature().is_some()
        } else {
            representation.passing == PassingMode::Direct
                && representation.components.as_slice() == [expected_logical]
        };
        if !representation_matches {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "{context} kind {:?} disagrees with representation {} ({:?}, {:?})",
                value.kind,
                value.representation.as_u32(),
                representation.passing,
                representation.components
            )));
        }
        let value_schema = match value.kind {
            BackendValueKind::DictionaryRef { schema }
            | BackendValueKind::RawStackDictionary { schema, .. }
            | BackendValueKind::RawHeapDictionary { schema, .. }
            | BackendValueKind::PublishedDictionary { schema, .. } => Some(schema),
            _ => None,
        };
        if value_schema != representation.kind.dictionary_schema() {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "{context} dictionary kind/representation schema mismatch"
            )));
        }
    }
    Ok(())
}

fn validate_definitions(
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
) -> NativeJitResult<()> {
    let mut scheduled_instructions = HashSet::new();
    let mut listed_values = HashSet::new();

    for (block_id, block) in function.blocks.iter() {
        for (index, value_id) in block.params.iter().copied().enumerate() {
            let value = value(function, value_id, "block parameter")?;
            let expected_index = u16::try_from(index).map_err(|_| {
                NativeJitError::InvalidControlFlow(format!(
                    "function {} block {} has too many parameters",
                    function_id.as_u32(),
                    block_id.as_u32()
                ))
            })?;
            if value.definition
                != (BackendValueDefinition::BlockParameter {
                    block: block_id,
                    index: expected_index,
                })
            {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "function {} value {} block-parameter definition disagrees with block {} position {}",
                    function_id.as_u32(),
                    value_id.as_u32(),
                    block_id.as_u32(),
                    index
                )));
            }
            if !listed_values.insert(value_id) {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "function {} value {} is defined more than once",
                    function_id.as_u32(),
                    value_id.as_u32()
                )));
            }
        }

        for instruction_id in &block.instructions {
            if function.instructions.get(*instruction_id).is_none() {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "function {} block {} references missing instruction {}",
                    function_id.as_u32(),
                    block_id.as_u32(),
                    instruction_id.as_u32()
                )));
            }
            if !scheduled_instructions.insert(*instruction_id) {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "function {} instruction {} is scheduled more than once",
                    function_id.as_u32(),
                    instruction_id.as_u32()
                )));
            }
            let instruction = &function.instructions[*instruction_id];
            for (index, value_id) in instruction.results.iter().copied().enumerate() {
                let value = value(function, value_id, "instruction result")?;
                let expected_index = u16::try_from(index).map_err(|_| {
                    NativeJitError::InvalidControlFlow(format!(
                        "function {} instruction {} has too many results",
                        function_id.as_u32(),
                        instruction_id.as_u32()
                    ))
                })?;
                if value.definition
                    != (BackendValueDefinition::InstructionResult {
                        instruction: *instruction_id,
                        index: expected_index,
                    })
                {
                    return Err(NativeJitError::InvalidControlFlow(format!(
                        "function {} value {} result definition disagrees with instruction {} position {}",
                        function_id.as_u32(),
                        value_id.as_u32(),
                        instruction_id.as_u32(),
                        index
                    )));
                }
                if !listed_values.insert(value_id) {
                    return Err(NativeJitError::InvalidControlFlow(format!(
                        "function {} value {} is defined more than once",
                        function_id.as_u32(),
                        value_id.as_u32()
                    )));
                }
            }
        }
    }

    for (instruction_id, _) in function.instructions.iter() {
        if !scheduled_instructions.contains(&instruction_id) {
            return Err(NativeJitError::InvalidControlFlow(format!(
                "function {} instruction {} is not scheduled in a block",
                function_id.as_u32(),
                instruction_id.as_u32()
            )));
        }
    }
    for (value_id, _) in function.values.iter() {
        if !listed_values.contains(&value_id) {
            return Err(NativeJitError::InvalidControlFlow(format!(
                "function {} value {} is not listed at its definition",
                function_id.as_u32(),
                value_id.as_u32()
            )));
        }
    }
    Ok(())
}

// The helper's shared managed storage carrier does not acquire ownership.
// Keep this exact conversion separate from callable and dictionary protocols.
fn permits_borrowed_storage_carrier(
    representations: &cranelift_entity::PrimaryMap<
        RepresentationId,
        crate::lir::module::Representation,
    >,
    borrowed_environment: RepresentationId,
    managed_environment: RepresentationId,
    input: &BackendValueData,
    result: &BackendValueData,
) -> bool {
    let Some(input_representation) = representations.get(input.representation) else {
        return false;
    };
    let Some(result_representation) = representations.get(result.representation) else {
        return false;
    };
    input.representation == borrowed_environment
        && result.representation == managed_environment
        && input.kind == result.kind
        && matches!(input.kind, BackendValueKind::PublishedEnvironment { .. })
        && input_representation.ownership == OwnershipClass::BorrowableReference
        && result_representation.ownership == OwnershipClass::Managed
        && input_representation.components.as_slice() == [LirType::EnvironmentRef]
        && input_representation.components == result_representation.components
        && input_representation.size == result_representation.size
        && input_representation.alignment == result_representation.alignment
        && input_representation.passing == result_representation.passing
        && input.ownership_atom.expand().is_some()
        && result.ownership_atom.expand().is_some()
        && matches!(
            (input.ownership, result.ownership),
            (
                crate::lir::function::ValueOwnership::Borrowed { .. },
                crate::lir::function::ValueOwnership::Borrowed {
                    source: crate::lir::types::BorrowSource::Projection,
                }
            ) | (
                crate::lir::function::ValueOwnership::Static,
                crate::lir::function::ValueOwnership::Static
            )
        )
}

fn validate_instruction(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    instruction_id: BackendInstId,
    instruction: &BackendInstructionData,
) -> NativeJitResult<()> {
    let context = format!(
        "function {} instruction {}",
        function_id.as_u32(),
        instruction_id.as_u32()
    );
    match &instruction.operation {
        BackendInstruction::P0S1 { .. }
        | BackendInstruction::P0S2 { .. }
        | BackendInstruction::P0Project { .. } => {
            crate::lir::backend_legal::validate_p0_backend_instruction(
                source,
                function,
                instruction,
            )
            .map_err(|e| NativeJitError::UnsupportedValueShape(format!("{context}: {e}")))?;
        }
        BackendInstruction::BorrowProjection { value } => {
            let expected = value_types(source, function, *value)?;
            validate_single_result(source, function, instruction, &expected, &context)?;
            let input = &function.values[*value];
            let result = &function.values[instruction.results[0]];
            let exact_environment_borrow = result.representation
                == source.borrowed_environment_representation
                && matches!(
                    input.kind,
                    crate::lir::backend_legal::BackendValueKind::PublishedEnvironment { .. }
                )
                && matches!(
                    result.kind,
                    crate::lir::backend_legal::BackendValueKind::PublishedEnvironment { .. }
                );
            let input_representation = &source.representations[input.representation];
            let result_representation = &source.representations[result.representation];
            if (input_representation.kind.is_p0_i64_sequence()
                || result_representation.kind.is_p0_i64_sequence())
                && input.representation != result.representation
            {
                return Err(NativeJitError::UnsupportedValueShape(
                    "P0-S1 nominal carrier cannot be erased by a backend alias".into(),
                ));
            }
            let exact_borrowed_storage_carrier = permits_borrowed_storage_carrier(
                &source.representations,
                source.borrowed_environment_representation,
                source.managed_environment_representation,
                input,
                result,
            );
            let exact_dictionary_borrow = input_representation.kind.dictionary_schema().is_some()
                && input_representation.kind.dictionary_schema()
                    == result_representation.kind.dictionary_schema()
                && input_representation.ownership == OwnershipClass::Managed
                && result_representation.ownership == OwnershipClass::BorrowableReference
                && input_representation.components == result_representation.components
                && input_representation.size == result_representation.size
                && input_representation.alignment == result_representation.alignment
                && input_representation.passing == result_representation.passing;
            if input.representation != result.representation
                && !exact_environment_borrow
                && !exact_borrowed_storage_carrier
                && !exact_dictionary_borrow
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} changes representation across a borrow projection"
                )));
            }
        }
        BackendInstruction::ConsumeAggregate { values, .. } => {
            if instruction.results.len() != values.len() {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} must preserve one result per aggregate field"
                )));
            }
            for (&source_value, &result_value) in values.iter().zip(&instruction.results) {
                let expected = value_types(source, function, source_value)?;
                let found = value_types(source, function, result_value)?;
                if expected != found
                    || function.values[source_value].representation
                        != function.values[result_value].representation
                {
                    return Err(NativeJitError::UnsupportedValueShape(format!(
                        "{context} changes an aggregate field's physical representation"
                    )));
                }
            }
        }
        BackendInstruction::ConsumeSumVariant { values, .. } => {
            if instruction.results.len() != values.len() {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} must preserve one result per active sum field"
                )));
            }
            for (&source_value, &result_value) in values.iter().zip(&instruction.results) {
                if value_types(source, function, source_value)?
                    != value_types(source, function, result_value)?
                    || function.values[source_value].representation
                        != function.values[result_value].representation
                {
                    return Err(NativeJitError::UnsupportedValueShape(format!(
                        "{context} changes an active sum field representation"
                    )));
                }
            }
        }
        BackendInstruction::ConstructSum {
            layout,
            variant,
            payload,
        } => {
            let layout = source
                .materialized_sum_layouts
                .get(*layout)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "{context} references a missing materialized sum layout"
                    ))
                })?;
            let active = &layout.variant_regions[variant.ordinal()];
            if instruction.results.len() != layout.variant_regions[1].component_range.end
                || payload.len() != active.component_range.len()
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} has an invalid materialized sum arity"
                )));
            }
            expect_value_types(
                source,
                function,
                instruction.results[0],
                &[LirType::I8],
                &context,
            )?;
            for (payload_index, result_index) in active.component_range.clone().enumerate() {
                if value_types(source, function, payload[payload_index])?
                    != value_types(source, function, instruction.results[result_index])?
                {
                    return Err(NativeJitError::UnsupportedValueShape(format!(
                        "{context} active store plan changes field type"
                    )));
                }
            }
            for (index, result) in instruction.results.iter().copied().enumerate().skip(1) {
                if !active.component_range.contains(&index)
                    && !matches!(
                        function.values[result].ownership,
                        crate::lir::function::ValueOwnership::Consumed
                    )
                {
                    return Err(NativeJitError::UnsupportedValueShape(format!(
                        "{context} exposes an inactive sum field"
                    )));
                }
            }
        }
        BackendInstruction::IConst { .. } => {
            validate_single_result(source, function, instruction, &[LirType::I64], &context)?;
        }
        BackendInstruction::IAddChecked { lhs, rhs }
        | BackendInstruction::IAddWrapping { lhs, rhs }
        | BackendInstruction::IAddSaturating { lhs, rhs }
        | BackendInstruction::ISubChecked { lhs, rhs }
        | BackendInstruction::ISubWrapping { lhs, rhs }
        | BackendInstruction::ISubSaturating { lhs, rhs }
        | BackendInstruction::IMulChecked { lhs, rhs }
        | BackendInstruction::IMulWrapping { lhs, rhs }
        | BackendInstruction::IMulSaturating { lhs, rhs }
        | BackendInstruction::IDivChecked { lhs, rhs }
        | BackendInstruction::IModChecked { lhs, rhs } => {
            expect_value_types(source, function, *lhs, &[LirType::I64], &context)?;
            expect_value_types(source, function, *rhs, &[LirType::I64], &context)?;
            validate_single_result(source, function, instruction, &[LirType::I64], &context)?;
        }
        BackendInstruction::INegChecked { value }
        | BackendInstruction::INegWrapping { value }
        | BackendInstruction::INegSaturating { value } => {
            expect_value_types(source, function, *value, &[LirType::I64], &context)?;
            validate_single_result(source, function, instruction, &[LirType::I64], &context)?;
        }
        BackendInstruction::IShiftLeftChecked { value, count }
        | BackendInstruction::IShiftRightChecked { value, count } => {
            expect_value_types(source, function, *value, &[LirType::I64], &context)?;
            expect_value_types(source, function, *count, &[LirType::I64], &context)?;
            validate_single_result(source, function, instruction, &[LirType::I64], &context)?;
        }
        BackendInstruction::ICmp { lhs, rhs, .. } => {
            expect_value_types(source, function, *lhs, &[LirType::I64], &context)?;
            expect_value_types(source, function, *rhs, &[LirType::I64], &context)?;
            validate_single_result(source, function, instruction, &[LirType::Bool], &context)?;
        }
        BackendInstruction::CallStatic {
            function: callee,
            args,
        } => {
            let callee_function = function_by_id(source, *callee, &context)?;
            let expected_arguments = callee_function
                .physical_abi
                .params
                .iter()
                .map(|parameter| component_types(&parameter.components))
                .collect::<Vec<_>>();
            validate_groups(
                source,
                function,
                args,
                &expected_arguments,
                &format!("{context} arguments"),
            )?;
            let expected_results = callee_function
                .physical_abi
                .returns
                .iter()
                .map(|result| component_types(&result.components))
                .collect::<Vec<_>>();
            validate_groups(
                source,
                function,
                &instruction.results,
                &expected_results,
                &format!("{context} results"),
            )?;
        }
        BackendInstruction::CallIndirect {
            callee,
            signature,
            arguments,
        } => {
            expect_value_types(source, function, *callee, &[LirType::FunctionRef], &context)?;
            source.abi_signatures.get(*signature).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} references indirect signature {}",
                    signature.as_u32()
                ))
            })?;
            let physical = source
                .physical_abi_signatures
                .get(*signature)
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "{context} has no target-legal ABI for signature {}",
                        signature.as_u32()
                    ))
                })?;
            let expected_arguments = physical
                .params
                .iter()
                .map(|parameter| component_types(&parameter.components))
                .collect::<Vec<_>>();
            validate_groups(
                source,
                function,
                arguments,
                &expected_arguments,
                &format!("{context} arguments"),
            )?;
            let expected_results = physical
                .returns
                .iter()
                .map(|result| component_types(&result.components))
                .collect::<Vec<_>>();
            validate_groups(
                source,
                function,
                &instruction.results,
                &expected_results,
                &format!("{context} results"),
            )?;
        }
        BackendInstruction::FunctionRef { function: target } => {
            function_by_id(source, *target, &context)?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::FunctionRef],
                &context,
            )?;
        }
        BackendInstruction::StaticDictionaryRef { dictionary } => {
            let dictionary = source.static_dictionaries.get(*dictionary).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} references static dictionary {}",
                    dictionary.as_u32()
                ))
            })?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            let result = instruction.results[0];
            let schema = dictionary.layout;
            if function.values[result].kind != (BackendValueKind::DictionaryRef { schema })
                || source.representations[function.values[result].representation]
                    .kind
                    .dictionary_schema()
                    != Some(schema)
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} static dictionary result has the wrong schema authority"
                )));
            }
        }
        BackendInstruction::LoadDictionaryMethod {
            dictionary,
            schema,
            method,
            function_offset,
            environment_offset,
            load_policy,
        } => {
            expect_value_types(
                source,
                function,
                *dictionary,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            let value_schema = match function.values[*dictionary].kind {
                BackendValueKind::DictionaryRef { schema }
                | BackendValueKind::PublishedDictionary { schema, .. } => schema,
                _ => {
                    return Err(NativeJitError::UnsupportedValueShape(format!(
                        "{context} dictionary value lacks schema authority"
                    )));
                }
            };
            let representation_schema = source.representations
                [function.values[*dictionary].representation]
                .kind
                .dictionary_schema();
            if value_schema != *schema || representation_schema != Some(*schema) {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} dictionary value/schema mismatch"
                )));
            }
            let layout = source.dictionary_layouts.get(*schema).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} has no authoritative dictionary layout"
                ))
            })?;
            let mapping = layout
                .methods
                .iter()
                .find(|mapping| mapping.logical_ordinal == *method)
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "{context} names a method absent from its dictionary schema"
                    ))
                })?;
            if mapping.function_offset != *function_offset
                || mapping.environment_offset != *environment_offset
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} method offsets do not belong to the named semantic method"
                )));
            }
            if instruction.results.len() != 2 {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} must produce one callable pointer pair"
                )));
            }
            expect_value_types(
                source,
                function,
                instruction.results[0],
                &[LirType::FunctionRef],
                &context,
            )?;
            expect_value_types(
                source,
                function,
                instruction.results[1],
                &[LirType::EnvironmentRef],
                &context,
            )?;
            let pointer = source.selected_target.layout().pointer_size;
            if function_offset % pointer != 0
                || environment_offset % pointer != 0
                || function_offset == environment_offset
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} has invalid callable component offsets"
                )));
            }
            if !load_policy.is_valid() {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} has an unproved dictionary load policy"
                )));
            }
        }
        BackendInstruction::BeginStackDictionary { slot, schema } => {
            source.dictionary_layouts.get(*schema).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!("{context} has no dictionary layout"))
            })?;
            let frame = source.frame_plans[function_id].as_ref().ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!("{context} has no frame plan"))
            })?;
            let planned = frame.dictionary_slots[*slot].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!("{context} has no dictionary slot"))
            })?;
            if planned.schema != *schema {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} dictionary slot/schema mismatch"
                )));
            }
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::AllocateHeapDictionary { descriptor, schema } => {
            let descriptor = source.descriptors.get(*descriptor).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} has no dictionary descriptor"
                ))
            })?;
            if descriptor.payload != crate::lir::backend_legal::RcPayloadLayout::Dictionary(*schema)
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} dictionary descriptor/schema mismatch"
                )));
            }
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::StoreDictionaryMethod {
            raw,
            schema,
            method,
            function_offset,
            environment_offset,
            function: code,
            environment,
            ..
        } => {
            expect_value_types(source, function, *raw, &[LirType::EnvironmentRef], &context)?;
            expect_value_types(source, function, *code, &[LirType::FunctionRef], &context)?;
            expect_value_types(
                source,
                function,
                *environment,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            let raw_schema = match function.values[*raw].kind {
                BackendValueKind::RawStackDictionary {
                    schema: value_schema,
                    ..
                }
                | BackendValueKind::RawHeapDictionary {
                    schema: value_schema,
                    ..
                } => value_schema,
                _ => {
                    return Err(NativeJitError::UnsupportedValueShape(format!(
                        "{context} dictionary store lacks raw schema authority"
                    )));
                }
            };
            if raw_schema != *schema {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} dictionary store/schema mismatch"
                )));
            }
            let layout = source.dictionary_layouts.get(*schema).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} has no authoritative dictionary layout"
                ))
            })?;
            let mapping = layout
                .methods
                .iter()
                .find(|mapping| mapping.logical_ordinal == *method)
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "{context} names a method absent from its dictionary schema"
                    ))
                })?;
            if mapping.function_offset != *function_offset
                || mapping.environment_offset != *environment_offset
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} store offsets do not belong to the named semantic method"
                )));
            }
            validate_no_results(instruction, &context)?;
        }
        BackendInstruction::PublishStackDictionary { raw, .. }
        | BackendInstruction::PublishHeapDictionary { raw, .. } => {
            expect_value_types(source, function, *raw, &[LirType::EnvironmentRef], &context)?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::DestroyStackDictionary {
            dictionary,
            cleanup,
        } => {
            expect_value_types(
                source,
                function,
                *dictionary,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            source
                .dictionary_cleanup_plans
                .entries
                .get(*cleanup)
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "{context} has no dictionary cleanup plan"
                    ))
                })?;
            validate_no_results(instruction, &context)?;
        }
        BackendInstruction::EndStackDictionaryLifetime { .. } => {
            validate_no_results(instruction, &context)?;
        }
        BackendInstruction::ImmortalStaticEnvironment { static_environment } => {
            source
                .static_environments
                .get(*static_environment)
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "{context} references static environment {}",
                        static_environment.as_u32()
                    ))
                })?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::BeginStackEnvironment { slot, layout } => {
            let frame = source.frame_plans[function_id].as_ref().ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!("{context} has no frame plan"))
            })?;
            let planned = frame.slots[*slot].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} references unplanned stack slot {}",
                    slot.as_u32()
                ))
            })?;
            if planned.layout != *layout {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} stack slot/layout mismatch"
                )));
            }
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::AllocateEnvironment { descriptor } => {
            source.descriptors.get(*descriptor).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} references descriptor {}",
                    descriptor.as_u32()
                ))
            })?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::StoreOwnedCapture {
            raw,
            representation: stored_representation,
            value,
            ..
        }
        | BackendInstruction::StoreBorrowedCapture {
            raw,
            representation: stored_representation,
            value,
            ..
        }
        | BackendInstruction::StoreTrivialCapture {
            raw,
            representation: stored_representation,
            value,
            ..
        } => {
            expect_value_types(source, function, *raw, &[LirType::EnvironmentRef], &context)?;
            let expected = representation(source, *stored_representation, &context)?
                .components
                .clone();
            expect_value_types(source, function, *value, &expected, &context)?;
            validate_no_results(instruction, &context)?;
        }
        BackendInstruction::PublishStackEnvironment { raw, .. } => {
            expect_value_types(source, function, *raw, &[LirType::EnvironmentRef], &context)?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::PublishHeapEnvironment { raw, descriptor } => {
            source.descriptors.get(*descriptor).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "{context} references descriptor {}",
                    descriptor.as_u32()
                ))
            })?;
            expect_value_types(source, function, *raw, &[LirType::EnvironmentRef], &context)?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::EndStackEnvironment { .. } => {
            validate_no_results(instruction, &context)?;
        }
        BackendInstruction::AssembleCallable {
            function: code,
            environment,
        } => {
            expect_value_types(source, function, *code, &[LirType::FunctionRef], &context)?;
            expect_value_types(
                source,
                function,
                *environment,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::FunctionRef, LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::CallableCode { callable } => {
            expect_value_types(
                source,
                function,
                *callable,
                &[LirType::FunctionRef, LirType::EnvironmentRef],
                &context,
            )?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::FunctionRef],
                &context,
            )?;
        }
        BackendInstruction::CallableEnvironment { callable } => {
            expect_value_types(
                source,
                function,
                *callable,
                &[LirType::FunctionRef, LirType::EnvironmentRef],
                &context,
            )?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::LoadEnvironmentField {
            environment,
            representation: loaded_representation,
            ..
        } => {
            expect_value_types(
                source,
                function,
                *environment,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            let expected = representation(source, *loaded_representation, &context)?
                .components
                .clone();
            validate_single_result(source, function, instruction, &expected, &context)?;
        }
        BackendInstruction::Load {
            address,
            ty: LirType::I8,
            ..
        } if matches!(function.origin, FunctionOrigin::SumDropGlue { .. }) => {
            expect_value_types(
                source,
                function,
                *address,
                &[LirType::DroppingEnvironmentRef],
                &context,
            )?;
            validate_single_result(source, function, instruction, &[LirType::I8], &context)?;
        }
        BackendInstruction::Retain { value: input } => {
            let input_value = value(function, *input, &context)?;
            let input_representation =
                representation(source, input_value.representation, &context)?;
            if input_representation.kind.is_p0_i64_sequence() {
                return Err(NativeJitError::UnsupportedValueShape(
                    "P0-S1 owner cannot be retained".into(),
                ));
            }
            expect_value_types(
                source,
                function,
                *input,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::TakeOwnedCaptureForDrop {
            environment,
            representation,
            ..
        } => {
            if !matches!(function.origin, FunctionOrigin::DropGlue { .. }) {
                return Err(NativeJitError::UnsupportedInstruction(format!(
                    "{context} takes an owned field outside drop glue"
                )));
            }
            expect_value_types(
                source,
                function,
                *environment,
                &[LirType::DroppingEnvironmentRef],
                &context,
            )?;
            let components = source
                .representations
                .get(*representation)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "{context} references a missing representation"
                    ))
                })?
                .components
                .as_slice();
            if components != [LirType::EnvironmentRef] {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} drop field is not one managed environment pointer"
                )));
            }
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::TakeOwnedSumFieldForDrop {
            environment,
            layout,
            variant,
            offset,
            representation,
            ..
        } => {
            if !matches!(
                function.origin,
                FunctionOrigin::SumDropGlue { layout: origin } if origin == *layout
            ) {
                return Err(NativeJitError::UnsupportedInstruction(format!(
                    "{context} takes a sum field outside matching drop glue"
                )));
            }
            expect_value_types(
                source,
                function,
                *environment,
                &[LirType::DroppingEnvironmentRef],
                &context,
            )?;
            let components = source
                .representations
                .get(*representation)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "{context} references a missing representation"
                    ))
                })?
                .components
                .as_slice();
            if components != [LirType::EnvironmentRef]
                || !source.materialized_sum_layouts[*layout].variant_regions[variant.ordinal()]
                    .memory
                    .iter()
                    .any(|field| {
                        field.offset == *offset
                            && field.representation == *representation
                            && field.ty == LirType::EnvironmentRef
                    })
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "{context} sum drop field is outside the active managed region"
                )));
            }
            validate_single_result(
                source,
                function,
                instruction,
                &[LirType::EnvironmentRef],
                &context,
            )?;
        }
        BackendInstruction::TakeOwnedDictionaryFieldForDrop {
            dictionary,
            representation: field_representation,
            ..
        } => {
            if !matches!(function.origin, FunctionOrigin::DictionaryDropGlue { .. }) {
                return Err(NativeJitError::UnsupportedInstruction(format!(
                    "{context} appears outside dictionary drop glue"
                )));
            }
            expect_value_types(
                source,
                function,
                *dictionary,
                &[LirType::DroppingEnvironmentRef],
                &context,
            )?;
            let expected = representation(source, *field_representation, &context)?
                .components
                .clone();
            validate_single_result(source, function, instruction, &expected, &context)?;
        }
        BackendInstruction::Release { value } => {
            expect_value_types(
                source,
                function,
                *value,
                &[LirType::EnvironmentRef],
                &context,
            )?;
            validate_no_results(instruction, &context)?;
        }
        unsupported => {
            return Err(NativeJitError::UnsupportedInstruction(format!(
                "{context}: {unsupported:?}"
            )));
        }
    }
    Ok(())
}

fn validate_terminator(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    block_id: BackendBlockId,
    terminator: &BackendTerminator,
) -> NativeJitResult<()> {
    let context = format!(
        "function {} block {} terminator",
        function_id.as_u32(),
        block_id.as_u32()
    );
    match terminator {
        BackendTerminator::Return { values } => {
            let expected = function
                .physical_abi
                .returns
                .iter()
                .map(|result| component_types(&result.components))
                .collect::<Vec<_>>();
            validate_groups(source, function, values, &expected, &context)?;
        }
        BackendTerminator::Jump { target, args } => {
            validate_edge(source, function, *target, args, &context)?;
        }
        BackendTerminator::Branch {
            condition,
            then_target,
            then_args,
            else_target,
            else_args,
        } => {
            expect_value_types(source, function, *condition, &[LirType::Bool], &context)?;
            validate_edge(
                source,
                function,
                *then_target,
                then_args,
                &format!("{context} then"),
            )?;
            validate_edge(
                source,
                function,
                *else_target,
                else_args,
                &format!("{context} else"),
            )?;
        }
        BackendTerminator::Trap { code } => {
            if crate::lir::status::BackendStatusIdentity::UserTrap(*code)
                .encode()
                .is_err()
            {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "{context} contains invalid user trap code {code}"
                )));
            }
        }
        BackendTerminator::AbortInvalidSumTag {
            layout,
            observed_tag,
        } => {
            if source.materialized_sum_layouts.get(*layout).is_none() {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "{context} references a missing materialized sum layout"
                )));
            }
            expect_value_types(source, function, *observed_tag, &[LirType::I8], &context)?;
        }
        BackendTerminator::Unreachable => {}
        BackendTerminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } => {
            let ty = value_types(source, function, *discriminant)?;
            let maximum_tag = match ty.as_slice() {
                [LirType::I8] => u64::from(u8::MAX),
                [LirType::I32] => u64::from(u32::MAX),
                [LirType::I64] => i64::MAX as u64,
                _ => {
                    return Err(NativeJitError::InvalidControlFlow(format!(
                        "{context} has a non-integer discriminant"
                    )));
                }
            };
            let mut values = std::collections::HashSet::new();
            for arm in arms {
                if arm.value > i64::MAX as u64 {
                    return Err(NativeJitError::InvalidControlFlow(
                        "switch tag exceeds i64".into(),
                    ));
                }
                if arm.value > maximum_tag {
                    return Err(NativeJitError::InvalidControlFlow(format!(
                        "{context} switch tag {} is outside the unsigned {:?} domain 0..={maximum_tag}",
                        arm.value, ty[0]
                    )));
                }
                if !values.insert(arm.value) {
                    return Err(NativeJitError::InvalidControlFlow(format!(
                        "{context} has duplicate switch tag {}",
                        arm.value
                    )));
                }
                validate_edge(source, function, arm.target, &arm.args, &context)?;
            }
            validate_edge(source, function, *default_target, default_args, &context)?;
        }
    }
    Ok(())
}

fn validate_edge(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    target: BackendBlockId,
    args: &[BackendValueId],
    context: &str,
) -> NativeJitResult<()> {
    let target_block = block(function, target, context)?;
    let expected = target_block
        .params
        .iter()
        .map(|value_id| value_types(source, function, *value_id))
        .collect::<NativeJitResult<Vec<_>>>()?;
    validate_groups(source, function, args, &expected, context)
}

fn validate_single_result(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    instruction: &BackendInstructionData,
    expected: &[LirType],
    context: &str,
) -> NativeJitResult<()> {
    if instruction.results.len() != 1 {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "{context} produces {} logical results; expected one",
            instruction.results.len()
        )));
    }
    expect_value_types(source, function, instruction.results[0], expected, context)
}

fn validate_no_results(instruction: &BackendInstructionData, context: &str) -> NativeJitResult<()> {
    if instruction.results.is_empty() {
        Ok(())
    } else {
        Err(NativeJitError::UnsupportedValueShape(format!(
            "{context} unexpectedly produces {} results",
            instruction.results.len()
        )))
    }
}

fn validate_groups(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    actual: &[BackendValueId],
    expected: &[Vec<LirType>],
    context: &str,
) -> NativeJitResult<()> {
    if actual.len() != expected.len() {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "{context} has {} logical values; expected {}",
            actual.len(),
            expected.len()
        )));
    }
    for (index, (value_id, expected_types)) in actual.iter().zip(expected).enumerate() {
        expect_value_types(
            source,
            function,
            *value_id,
            expected_types,
            &format!("{context} value {index}"),
        )?;
    }
    Ok(())
}

fn expect_value_types(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    value_id: BackendValueId,
    expected: &[LirType],
    context: &str,
) -> NativeJitResult<()> {
    let actual = value_types(source, function, value_id)?;
    if actual != expected {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "{context} value {} has native components {:?}; expected {:?}",
            value_id.as_u32(),
            actual,
            expected
        )));
    }
    Ok(())
}

fn value_types(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    value_id: BackendValueId,
) -> NativeJitResult<Vec<LirType>> {
    let value = value(function, value_id, "native component lookup")?;
    Ok(abi::value_component_types(source, value)?
        .into_iter()
        .collect())
}

fn component_types(components: &[BackendAbiComponent]) -> Vec<LirType> {
    components.iter().map(|component| component.ty).collect()
}

fn representation<'a>(
    source: &'a BackendLegalLirModule,
    id: RepresentationId,
    context: &str,
) -> NativeJitResult<&'a crate::lir::module::Representation> {
    source.representations.get(id).ok_or_else(|| {
        NativeJitError::UnsupportedValueShape(format!(
            "{context} references missing representation {}",
            id.as_u32()
        ))
    })
}

fn function_by_id<'a>(
    source: &'a BackendLegalLirModule,
    id: LirFunctionId,
    context: &str,
) -> NativeJitResult<&'a BackendLegalFunction> {
    source.functions.get(id).ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("{context} references function {}", id.as_u32()))
    })
}

fn function(
    source: &BackendLegalLirModule,
    id: LirFunctionId,
    context: &str,
) -> NativeJitResult<()> {
    function_by_id(source, id, context).map(|_| ())
}

fn block<'a>(
    function: &'a BackendLegalFunction,
    id: BackendBlockId,
    context: &str,
) -> NativeJitResult<&'a crate::lir::backend_legal::BackendBlock> {
    function.blocks.get(id).ok_or_else(|| {
        NativeJitError::InvalidControlFlow(format!(
            "{context} references missing block {}",
            id.as_u32()
        ))
    })
}

fn value<'a>(
    function: &'a BackendLegalFunction,
    id: BackendValueId,
    context: &str,
) -> NativeJitResult<&'a BackendValueData> {
    function.values.get(id).ok_or_else(|| {
        NativeJitError::MissingValue(format!("{context} references value {}", id.as_u32()))
    })
}

#[cfg(test)]
mod ei80_borrowed_storage_carrier_tests {
    use super::*;
    use crate::compiler::target_layout::SelectedTarget;
    use crate::lir::function::{NativeEnvironmentOrigin, OwnedOrigin, ValueOwnership};
    use crate::lir::ids::OwnershipAtomId;
    use crate::lir::module::RepresentationTable;
    use crate::lir::types::BorrowSource;
    use crate::pcg::arena::SourceAnchor;

    // These metadata controls exercise the exact gate called by preflight;
    // they do not construct, seal, or publish executable backend authority.
    fn fixture() -> (RepresentationTable, BackendValueData, BackendValueData) {
        let target = SelectedTarget::bootstrap_host();
        let table = RepresentationTable::bootstrap(target.layout()).unwrap();
        let value = |representation, source, atom| BackendValueData {
            representation,
            kind: BackendValueKind::PublishedEnvironment {
                origin: Some(NativeEnvironmentOrigin::RcHeap),
            },
            ownership: ValueOwnership::Borrowed { source },
            ownership_atom: Some(OwnershipAtomId::from_u32(atom)).into(),
            definition: BackendValueDefinition::InstructionResult {
                instruction: BackendInstId::from_u32(atom),
                index: 0,
            },
            provenance: SourceAnchor::default(),
        };
        let input = value(
            table.builtins.borrowed_environment,
            BorrowSource::HiddenEnvironment,
            0,
        );
        let result = value(
            table.builtins.managed_environment,
            BorrowSource::Projection,
            1,
        );
        (table, input, result)
    }

    fn permits(
        table: &RepresentationTable,
        input: &BackendValueData,
        result: &BackendValueData,
    ) -> bool {
        permits_borrowed_storage_carrier(
            &table.entries,
            table.builtins.borrowed_environment,
            table.builtins.managed_environment,
            input,
            result,
        )
    }

    #[test]
    fn accepts_exact_borrowed_or_static_environment_storage_carrier() {
        let (table, mut input, mut result) = fixture();
        assert!(permits(&table, &input, &result));
        input.ownership = ValueOwnership::Static;
        result.ownership = ValueOwnership::Static;
        input.kind = BackendValueKind::PublishedEnvironment {
            origin: Some(NativeEnvironmentOrigin::ImmortalStatic),
        };
        result.kind = input.kind;
        assert!(permits(&table, &input, &result));
    }

    #[test]
    fn rejects_changed_storage_layout() {
        for mutation in 0..4 {
            let (mut table, input, result) = fixture();
            let managed = table.builtins.managed_environment;
            let storage = &mut table.entries[managed];
            match mutation {
                0 => storage.size += 1,
                1 => storage.alignment *= 2,
                2 => storage.passing = PassingMode::Indirect,
                3 => storage.components = smallvec::smallvec![LirType::Ptr],
                _ => unreachable!(),
            }
            assert!(
                !permits(&table, &input, &result),
                "layout mutation {mutation}"
            );
        }
    }

    #[test]
    fn rejects_owned_result_or_lost_borrow_authority() {
        let (table, input, mut result) = fixture();
        result.ownership = ValueOwnership::Owned {
            origin: OwnedOrigin::Retain,
        };
        assert!(!permits(&table, &input, &result));
        result.ownership = ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        };
        result.ownership_atom = None.into();
        assert!(!permits(&table, &input, &result));
    }

    #[test]
    fn rejects_changed_origin_or_non_environment_kind() {
        let (table, mut input, mut result) = fixture();
        result.kind = BackendValueKind::PublishedEnvironment {
            origin: Some(NativeEnvironmentOrigin::ImmortalStatic),
        };
        assert!(!permits(&table, &input, &result));
        result.kind = BackendValueKind::Scalar(LirType::EnvironmentRef);
        assert!(!permits(&table, &input, &result));
        // Equal callable kinds still cannot masquerade as environment carriers.
        input.kind = BackendValueKind::Callable {
            origin: Some(NativeEnvironmentOrigin::RcHeap),
        };
        result.kind = input.kind;
        assert!(!permits(&table, &input, &result));
    }
}

#[cfg(test)]
#[path = "s0001_f02_tests.rs"]
mod s0001_f02_tests;

#[cfg(test)]
#[path = "cp002_f01_preflight_tests.rs"]
mod cp002_f01_preflight_tests;
