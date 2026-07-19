use crate::lir::function::{
    BlockOrigin, EnvironmentOrigin, FunctionOrigin, LirFunction, ValueDefinition, ValueOwnership,
};
use crate::lir::ids::{BlockId, ValueId};
use crate::lir::inst::{Instruction, InstructionData, Terminator};
use crate::lir::module::{LirModule, OwnershipClass};
use crate::lir::provenance::{EdgeOwnershipAction, OwnershipAtomOrigin};
use crate::lir::types::{AbiParameterRole, FieldOwnership, ResultOwnership};
use anyhow::{Result, anyhow};
use std::collections::{HashSet, VecDeque};

pub struct OwnershipValidator;

impl OwnershipValidator {
    pub fn validate(module: &LirModule) -> Result<()> {
        for (_, function) in module.functions.iter() {
            Self::validate_function(module, function)
                .map_err(|error| anyhow!("Function %{} ownership: {error}", function.name))?;
        }
        Ok(())
    }

    fn validate_function(module: &LirModule, function: &LirFunction) -> Result<()> {
        function
            .ownership_provenance
            .validate_bundle_shapes(&module.representations, &function.values)?;
        Self::validate_edge_plans(function)?;
        if matches!(function.origin, FunctionOrigin::DropGlue { .. }) {
            Self::validate_drop_glue(module, function)?;
        }
        if matches!(function.origin, FunctionOrigin::SumDropGlue { .. }) {
            Self::validate_sum_drop_glue(module, function)?;
        }
        if matches!(function.origin, FunctionOrigin::DictionaryDropGlue { .. }) {
            Self::validate_dictionary_drop_glue(module, function)?;
        }
        let straight_line = function.blocks.len() == 1;
        let mut function_sinks = HashSet::new();

        for (_, block) in function.blocks.iter() {
            let mut consumed = HashSet::new();
            let mut block_sinks = HashSet::new();
            for instruction_id in &block.instructions {
                let instruction = &function.instructions[*instruction_id];
                for operand in instruction_operands(&instruction.operation) {
                    if consumed.contains(&operand) {
                        return Err(anyhow!(
                            "value {} is used after its ownership token was consumed",
                            operand.as_u32()
                        ));
                    }
                    Self::validate_stack_use(module, function, operand, &instruction.operation)?;
                }

                match &instruction.operation {
                    Instruction::StoreDictionaryMethod {
                        environment,
                        ownership,
                        ..
                    } => match ownership {
                        crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Owned => {
                            require_owned(function, *environment)?;
                            consume(*environment, &mut consumed, &mut block_sinks)?;
                        }
                        crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Borrowed => {
                            if !matches!(
                                function.values[*environment].ownership,
                                ValueOwnership::Borrowed { .. }
                            ) {
                                return Err(anyhow!(
                                    "borrowed dictionary method environment is not borrowed"
                                ));
                            }
                        }
                        crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Immortal => {
                            if !matches!(
                                function.values[*environment].ownership,
                                ValueOwnership::Static
                            ) {
                                return Err(anyhow!(
                                    "immortal dictionary method environment is not static"
                                ));
                            }
                        }
                    },
                    Instruction::ConstructSum {
                        layout,
                        variant,
                        payload,
                    } => {
                        let sum = module
                            .materialized_sum_layouts
                            .get(*layout)
                            .ok_or_else(|| anyhow!("ConstructSum has no finalized layout"))?;
                        let active = &sum.variant_regions[variant.ordinal()];
                        if instruction.results.len() != sum.variant_regions[1].component_range.end
                            || payload.len() != active.component_range.len()
                            || function.values[instruction.results[0]].representation
                                != sum.tag.representation
                        {
                            return Err(anyhow!("ConstructSum shape disagrees with its layout"));
                        }
                        for (payload_index, result_index) in
                            active.component_range.clone().enumerate()
                        {
                            let source = payload[payload_index];
                            let result = instruction.results[result_index];
                            if function.values[source].representation
                                != function.values[result].representation
                            {
                                return Err(anyhow!(
                                    "ConstructSum active payload representation mismatch"
                                ));
                            }
                            if matches!(
                                function.values[source].ownership,
                                ValueOwnership::Owned { .. }
                            ) {
                                consume(source, &mut consumed, &mut block_sinks)?;
                            }
                        }
                        for (index, result) in instruction.results.iter().enumerate().skip(1) {
                            if !active.component_range.contains(&index)
                                && !matches!(
                                    function.values[*result].ownership,
                                    ValueOwnership::Consumed
                                )
                            {
                                return Err(anyhow!(
                                    "inactive materialized-sum result is not semantic poison"
                                ));
                            }
                        }
                    }
                    Instruction::ConsumeAggregate {
                        consume: consume_id,
                        values,
                    } => {
                        let record = function
                            .ownership_provenance
                            .aggregate_consumes
                            .get(*consume_id)
                            .ok_or_else(|| {
                                anyhow!("aggregate consume {consume_id:?} is missing")
                            })?;
                        let source = &function.ownership_provenance.bundles[record.source_bundle];
                        if source.values.as_slice() != values.as_slice()
                            || record.results.len() != instruction.results.len()
                            || values.len() != instruction.results.len()
                        {
                            return Err(anyhow!(
                                "aggregate consume {consume_id:?} has inconsistent source/result arity"
                            ));
                        }
                        if matches!(
                            record.plan,
                            crate::compiler::aggregate_consume::AggregateConsumePlan::SharedHeapRejected { .. }
                        ) {
                            return Err(anyhow!(
                                "shared RC aggregate extraction reached semantic LIR"
                            ));
                        }
                        for (result, result_plan) in
                            instruction.results.iter().zip(record.results.iter())
                        {
                            let data = &function.values[*result];
                            if data.representation != result_plan.representation {
                                return Err(anyhow!(
                                    "aggregate consume result representation mismatch"
                                ));
                            }
                            match result_plan.ownership {
                                crate::lir::provenance::AggregateResultOwnership::Trivial => {
                                    if !matches!(data.ownership, ValueOwnership::Trivial)
                                        || data.ownership_atom.is_some()
                                    {
                                        return Err(anyhow!(
                                            "trivial aggregate field acquired ownership"
                                        ));
                                    }
                                }
                                crate::lir::provenance::AggregateResultOwnership::Immortal {
                                    atom,
                                } => {
                                    if !matches!(data.ownership, ValueOwnership::Static)
                                        || data.ownership_atom.expand() != Some(atom)
                                    {
                                        return Err(anyhow!(
                                            "immortal aggregate field lost static provenance"
                                        ));
                                    }
                                }
                                crate::lir::provenance::AggregateResultOwnership::Borrowed {
                                    atom,
                                    ..
                                } => {
                                    if !matches!(data.ownership, ValueOwnership::Borrowed { .. })
                                        || data.ownership_atom.expand() != Some(atom)
                                    {
                                        return Err(anyhow!(
                                            "borrowed aggregate field changed provenance"
                                        ));
                                    }
                                }
                                crate::lir::provenance::AggregateResultOwnership::Transferred {
                                    result_atom,
                                    ..
                                } => {
                                    if !matches!(data.ownership, ValueOwnership::Owned { .. })
                                        || data.ownership_atom.expand() != Some(result_atom)
                                    {
                                        return Err(anyhow!(
                                            "aggregate transfer result has the wrong ownership atom"
                                        ));
                                    }
                                }
                            }
                        }
                        if !matches!(
                            record.plan,
                            crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy
                        ) {
                            for value in values {
                                consume(*value, &mut consumed, &mut block_sinks)?;
                            }
                        }
                    }
                    Instruction::ConsumeSumVariant { consume, values } => {
                        let record = function
                            .ownership_provenance
                            .sum_consumes
                            .get(*consume)
                            .ok_or_else(|| anyhow!("sum consume record is missing"))?;
                        if record.results.len() != instruction.results.len()
                            || values.len() != instruction.results.len()
                        {
                            return Err(anyhow!("sum consume result arity mismatch"));
                        }
                        for (result, plan) in instruction.results.iter().zip(record.results.iter())
                        {
                            let data = &function.values[*result];
                            if data.representation != plan.representation {
                                return Err(anyhow!("sum consume result representation mismatch"));
                            }
                            match plan.ownership {
                                crate::lir::provenance::AggregateResultOwnership::Trivial => {
                                    if !matches!(data.ownership, ValueOwnership::Trivial) {
                                        return Err(anyhow!(
                                            "trivial sum result acquired ownership"
                                        ));
                                    }
                                }
                                crate::lir::provenance::AggregateResultOwnership::Immortal {
                                    atom,
                                } => {
                                    if !matches!(data.ownership, ValueOwnership::Static)
                                        || data.ownership_atom.expand() != Some(atom)
                                    {
                                        return Err(anyhow!("immortal sum result lost provenance"));
                                    }
                                }
                                crate::lir::provenance::AggregateResultOwnership::Transferred {
                                    result_atom,
                                    ..
                                } => {
                                    if !matches!(data.ownership, ValueOwnership::Owned { .. })
                                        || data.ownership_atom.expand() != Some(result_atom)
                                    {
                                        return Err(anyhow!(
                                            "sum transfer result has wrong ownership"
                                        ));
                                    }
                                }
                                crate::lir::provenance::AggregateResultOwnership::Borrowed {
                                    ..
                                } => {
                                    return Err(anyhow!("consuming Case produced borrowed result"));
                                }
                            }
                        }
                    }
                    Instruction::TakeOwnedCaptureForDrop { environment, field } => {
                        let FunctionOrigin::DropGlue { layout, .. } = function.origin else {
                            return Err(anyhow!(
                                "TakeOwnedCaptureForDrop is legal only in generated drop glue"
                            ));
                        };
                        if function.values[*environment].lir_type
                            != crate::lir::types::LirType::DroppingEnvironmentRef
                        {
                            return Err(anyhow!(
                                "TakeOwnedCaptureForDrop requires DroppingEnvironmentRef"
                            ));
                        }
                        let field_data = module.closure_planning.layouts[layout]
                            .fields
                            .get(field.as_u32() as usize)
                            .ok_or_else(|| anyhow!("drop glue takes a missing field"))?;
                        if field_data.ownership != FieldOwnership::Owned
                            || module.representations.entries[field_data.representation].ownership
                                != OwnershipClass::Managed
                        {
                            return Err(anyhow!("drop glue can take only an owned managed field"));
                        }
                        if instruction.results.len() != 1
                            || !matches!(
                                function.values[instruction.results[0]].ownership,
                                ValueOwnership::Owned { .. }
                            )
                        {
                            return Err(anyhow!(
                                "TakeOwnedCaptureForDrop must produce one owned token"
                            ));
                        }
                    }
                    Instruction::TakeOwnedSumFieldForDrop {
                        environment,
                        layout,
                        variant,
                        component,
                        ..
                    } => {
                        if !matches!(
                            function.origin,
                            FunctionOrigin::SumDropGlue { layout: origin } if origin == *layout
                        ) {
                            return Err(anyhow!(
                                "TakeOwnedSumFieldForDrop is legal only in matching sum drop glue"
                            ));
                        }
                        if function.values[*environment].lir_type
                            != crate::lir::types::LirType::DroppingEnvironmentRef
                        {
                            return Err(anyhow!(
                                "TakeOwnedSumFieldForDrop requires DroppingEnvironmentRef"
                            ));
                        }
                        let region = &module.materialized_sum_layouts[*layout].variant_regions
                            [variant.ordinal()];
                        let memory = region
                            .memory
                            .get(usize::from(*component))
                            .ok_or_else(|| anyhow!("sum drop glue takes a missing field"))?;
                        if memory.ty != crate::lir::types::LirType::EnvironmentRef
                            || module.representations.entries[memory.representation].ownership
                                != OwnershipClass::Managed
                            || instruction.results.len() != 1
                            || !matches!(
                                function.values[instruction.results[0]].ownership,
                                ValueOwnership::Owned { .. }
                            )
                        {
                            return Err(anyhow!(
                                "sum drop glue can take only one active managed environment field"
                            ));
                        }
                    }
                    Instruction::Retain { value } => {
                        if instruction.results.len() != 1 {
                            return Err(anyhow!("Retain must produce exactly one ownership alias"));
                        }
                        let source = &function.values[*value];
                        let capability = module
                            .representations
                            .get(source.representation)
                            .ok_or_else(|| anyhow!("Retain source has missing representation"))?
                            .ownership;
                        if !matches!(
                            capability,
                            OwnershipClass::Managed | OwnershipClass::BorrowableReference
                        ) || matches!(
                            source.ownership,
                            ValueOwnership::Trivial | ValueOwnership::Consumed
                        ) {
                            return Err(anyhow!(
                                "Retain requires a live managed or borrowed managed reference"
                            ));
                        }
                        if matches!(
                            source.environment_origin,
                            Some(EnvironmentOrigin::Stack { .. })
                        ) {
                            return Err(anyhow!("stack environments cannot be retained"));
                        }
                        let result = &function.values[instruction.results[0]];
                        if !matches!(result.ownership, ValueOwnership::Owned { .. }) {
                            return Err(anyhow!("Retain result is not an owned token"));
                        }
                    }
                    Instruction::Release { value } => {
                        require_owned(function, *value)?;
                        consume(*value, &mut consumed, &mut block_sinks)?;
                    }
                    Instruction::MakeEnvironment { plan, captures } => {
                        let closure_plan = &module.closure_planning.plans[*plan];
                        for (index, capture) in closure_plan
                            .captures
                            .iter()
                            .filter(|capture| !capture.components.is_empty())
                            .enumerate()
                        {
                            let value = captures[index + 1];
                            if matches!(
                                function.values[value].environment_origin,
                                Some(EnvironmentOrigin::Stack { .. })
                            ) {
                                return Err(anyhow!(
                                    "stack environment {} is captured by another environment",
                                    value.as_u32()
                                ));
                            }
                            if capture
                                .components
                                .iter()
                                .any(|component| component.ownership == FieldOwnership::Owned)
                            {
                                require_owned(function, value)?;
                                consume(value, &mut consumed, &mut block_sinks)?;
                            }
                        }
                    }
                    Instruction::LoadDictionaryMethod { dictionary, .. } => {
                        Self::validate_dictionary_method_borrow(
                            function,
                            instruction,
                            *dictionary,
                        )?;
                    }
                    Instruction::CallStatic {
                        function: callee,
                        args,
                    } => {
                        let abi = &module.functions[*callee].abi_signature;
                        consume_call_arguments(
                            function,
                            args,
                            &abi.params,
                            &mut consumed,
                            &mut block_sinks,
                        )?;
                    }
                    Instruction::CallIndirect {
                        signature,
                        arguments,
                        ..
                    } => {
                        let abi = &module.abi_signatures[*signature];
                        consume_call_arguments(
                            function,
                            arguments,
                            &abi.params,
                            &mut consumed,
                            &mut block_sinks,
                        )?;
                    }
                    _ => {}
                }
            }

            if let Some(terminator) = &block.terminator
                && let Terminator::Return { values } = &terminator.operation
            {
                for (&value, result) in values.iter().zip(&function.abi_signature.returns) {
                    if matches!(
                        function.values[value].environment_origin,
                        Some(EnvironmentOrigin::Stack { .. })
                    ) {
                        return Err(anyhow!("stack environments cannot be returned"));
                    }
                    match result.ownership {
                        ResultOwnership::Produced => {
                            require_owned(function, value)?;
                            consume(value, &mut consumed, &mut block_sinks)?;
                        }
                        ResultOwnership::Trivial => {
                            if matches!(
                                function.values[value].ownership,
                                ValueOwnership::Owned { .. }
                            ) {
                                return Err(anyhow!(
                                    "owned value {} returned through a trivial ABI result",
                                    value.as_u32()
                                ));
                            }
                        }
                        ResultOwnership::BorrowedFrom(_) => {
                            if !matches!(
                                function.values[value].ownership,
                                ValueOwnership::Borrowed { .. } | ValueOwnership::Static
                            ) {
                                return Err(anyhow!(
                                    "borrowed ABI result {} has no borrow source",
                                    value.as_u32()
                                ));
                            }
                        }
                    }
                }
            }
            if straight_line {
                function_sinks.extend(block_sinks);
            }
        }

        if straight_line {
            for (value, data) in function.values.iter() {
                if matches!(data.ownership, ValueOwnership::Owned { .. })
                    && !function_sinks.contains(&value)
                {
                    return Err(anyhow!(
                        "owned token {} has no ownership sink",
                        value.as_u32()
                    ));
                }
            }
        }
        Self::validate_cfg_ownership(module, function)?;
        Ok(())
    }

    /// Implements `impl:DICT-METHOD-BORROW-VALIDATOR`.
    /// Requirements: `DICT-METHOD-BORROW-001`.
    fn validate_dictionary_method_borrow(
        function: &LirFunction,
        instruction: &InstructionData,
        dictionary: ValueId,
    ) -> Result<()> {
        if instruction.results.len() != 2 {
            return Err(anyhow!(
                "dictionary method projection must produce a callable pair"
            ));
        }
        let projected_environment = &function.values[instruction.results[1]];
        match function.values[dictionary].ownership {
            ValueOwnership::Static => {
                if projected_environment.ownership != ValueOwnership::Static {
                    return Err(anyhow!(
                        "static dictionary method environment is not static"
                    ));
                }
            }
            ValueOwnership::Borrowed { .. } | ValueOwnership::Owned { .. } => {
                if !matches!(
                    projected_environment.ownership,
                    ValueOwnership::Borrowed {
                        source: crate::lir::types::BorrowSource::Projection
                    }
                ) {
                    return Err(anyhow!(
                        "runtime dictionary method projection is not borrowed from the dictionary"
                    ));
                }
            }
            ValueOwnership::Trivial | ValueOwnership::Consumed => {
                return Err(anyhow!(
                    "dictionary method projection requires a live dictionary capability"
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn validate_edge_plans(function: &LirFunction) -> Result<()> {
        let mut planned_edges = HashSet::new();
        let mut predecessor_counts = std::collections::HashMap::<BlockId, usize>::new();
        for (_, block) in function.blocks.iter() {
            if let Some(terminator) = &block.terminator {
                for (successor, _) in semantic_successor_edges(&terminator.operation) {
                    *predecessor_counts.entry(successor).or_default() += 1;
                }
            }
        }
        for plan in &function.ownership_provenance.edge_plans {
            if !planned_edges.insert(plan.edge) {
                return Err(anyhow!(
                    "CFG edge {:?} has more than one ownership plan",
                    plan.edge
                ));
            }
            let source = function
                .blocks
                .get(plan.edge.source)
                .ok_or_else(|| anyhow!("ownership edge plan names a missing source block"))?;
            let terminator = source
                .terminator
                .as_ref()
                .ok_or_else(|| anyhow!("ownership edge-plan source is unterminated"))?;
            let source_edges = semantic_successor_edges(&terminator.operation);
            let (physical_target, source_arguments) = source_edges
                .get(usize::from(plan.edge.successor_ordinal))
                .copied()
                .ok_or_else(|| anyhow!("ownership edge plan has an invalid successor ordinal"))?;
            let promotions = plan
                .actions
                .iter()
                .filter(|action| matches!(action, EdgeOwnershipAction::PromoteBorrowToOwned { .. }))
                .count();
            if !plan
                .actions
                .windows(2)
                .all(|pair| edge_action_key(&pair[0]) <= edge_action_key(&pair[1]))
            {
                return Err(anyhow!(
                    "ownership edge actions are not in canonical deterministic order"
                ));
            }
            let (forwarding_parameters, destination_arguments) = if promotions == 0 {
                if physical_target != plan.destination {
                    return Err(anyhow!(
                        "move-only ownership edge plan does not target its destination"
                    ));
                }
                (source_arguments, source_arguments)
            } else {
                let trampoline = function
                    .blocks
                    .get(physical_target)
                    .ok_or_else(|| anyhow!("ownership edge plan targets a missing trampoline"))?;
                if trampoline.origin
                    != (BlockOrigin::OwnershipTrampoline {
                        original_edge: plan.edge,
                        destination: plan.destination,
                    })
                {
                    return Err(anyhow!(
                        "ownership trampoline origin disagrees with its semantic edge plan"
                    ));
                }
                if predecessor_counts
                    .get(&physical_target)
                    .copied()
                    .unwrap_or(0)
                    != 1
                {
                    return Err(anyhow!(
                        "ownership trampoline must have exactly one predecessor"
                    ));
                }
                if trampoline.instructions.iter().any(|instruction| {
                    !matches!(
                        function.instructions[*instruction].operation,
                        Instruction::Retain { .. }
                    )
                }) {
                    return Err(anyhow!(
                        "ownership trampoline contains an unrelated semantic instruction"
                    ));
                }
                let trampoline_terminator = trampoline
                    .terminator
                    .as_ref()
                    .ok_or_else(|| anyhow!("ownership trampoline is unterminated"))?;
                let trampoline_edges = semantic_successor_edges(&trampoline_terminator.operation);
                let [(destination, arguments)] = trampoline_edges.as_slice() else {
                    return Err(anyhow!(
                        "ownership trampoline must have exactly one successor"
                    ));
                };
                if *destination != plan.destination
                    || source_arguments.len() != trampoline.params.len()
                    || arguments.len() != function.blocks[plan.destination].params.len()
                {
                    return Err(anyhow!(
                        "ownership trampoline does not preserve the complete edge argument shape"
                    ));
                }
                (trampoline.params.as_slice(), *arguments)
            };

            let mut promoted_parameters = HashSet::new();
            for action in &plan.actions {
                match *action {
                    EdgeOwnershipAction::PromoteBorrowToOwned {
                        source_bundle,
                        source_atom,
                        source_region,
                        result_atom,
                        destination_parameter,
                    } => {
                        let parameter = usize::from(destination_parameter);
                        if !promoted_parameters.insert(parameter) {
                            return Err(anyhow!(
                                "ownership edge promotes one destination parameter twice"
                            ));
                        }
                        let bundle = function
                            .ownership_provenance
                            .bundles
                            .get(source_bundle)
                            .ok_or_else(|| {
                                anyhow!("edge promotion names a missing source bundle")
                            })?;
                        let source_value =
                            bundle.values.get(parameter).copied().ok_or_else(|| {
                                anyhow!(
                                    "edge promotion has an invalid destination-parameter mapping"
                                )
                            })?;
                        if bundle.ownership_atom.expand() != Some(source_atom)
                            || source_arguments.get(parameter).copied() != Some(source_value)
                            || function.values[source_value].ownership_atom.expand()
                                != Some(source_atom)
                            || !matches!(
                                function.ownership_provenance.atoms[source_atom].origin,
                                OwnershipAtomOrigin::Borrowed { region } if region == source_region
                            )
                        {
                            return Err(anyhow!(
                                "edge promotion source does not match its borrowed bundle"
                            ));
                        }
                        let retained_value = destination_arguments
                            .get(parameter)
                            .copied()
                            .ok_or_else(|| {
                                anyhow!(
                                    "edge promotion has an invalid destination-parameter mapping"
                                )
                            })?;
                        let ValueDefinition::OwnershipAlias { retain, source } =
                            function.values[retained_value].definition
                        else {
                            return Err(anyhow!("edge promotion result is not a Retain alias"));
                        };
                        if forwarding_parameters.get(parameter).copied() != Some(source)
                            || function.values[retained_value].ownership_atom.expand()
                                != Some(result_atom)
                            || !matches!(
                                function.ownership_provenance.atoms[result_atom].origin,
                                OwnershipAtomOrigin::Owned {
                                    source: crate::lir::provenance::OwnershipAtomSource::Retain,
                                    ..
                                }
                            )
                            || !function.blocks[physical_target]
                                .instructions
                                .contains(&retain)
                            || !matches!(
                                function.instructions[retain].operation,
                                Instruction::Retain { value } if value == source
                            )
                        {
                            return Err(anyhow!(
                                "edge promotion Retain does not realize its declared action"
                            ));
                        }
                        let matching_phi = plan.actions.iter().any(|candidate| {
                            matches!(
                                candidate,
                                EdgeOwnershipAction::MoveOwnedIntoPhi {
                                    source_atom: candidate_source,
                                    destination_parameter: candidate_parameter,
                                    ..
                                } if *candidate_source == result_atom
                                    && *candidate_parameter == destination_parameter
                            )
                        });
                        if !matching_phi {
                            return Err(anyhow!(
                                "edge promotion has no matching transfer into an ownership phi"
                            ));
                        }
                    }
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom,
                        result_phi,
                        destination_parameter,
                    } => {
                        let parameter = usize::from(destination_parameter);
                        let source_value = destination_arguments
                            .get(parameter)
                            .copied()
                            .ok_or_else(|| {
                                anyhow!("ownership phi has an invalid destination parameter")
                            })?;
                        let destination_value = function.blocks[plan.destination]
                            .params
                            .get(parameter)
                            .copied()
                            .ok_or_else(|| {
                                anyhow!("ownership phi has an invalid destination parameter")
                            })?;
                        if function.values[source_value].ownership_atom.expand()
                            != Some(source_atom)
                            || function.values[destination_value].ownership_atom.expand()
                                != Some(result_phi)
                        {
                            return Err(anyhow!(
                                "ownership-phi transfer disagrees with its edge payload"
                            ));
                        }
                    }
                }
            }
            if promotions != 0 {
                for (index, (parameter, argument)) in forwarding_parameters
                    .iter()
                    .zip(destination_arguments.iter())
                    .enumerate()
                {
                    if !promoted_parameters.contains(&index) && parameter != argument {
                        return Err(anyhow!(
                            "ownership trampoline changed an unrelated SSA argument"
                        ));
                    }
                }
            }
        }

        for (block, data) in function.blocks.iter() {
            if let BlockOrigin::OwnershipTrampoline { original_edge, .. } = data.origin
                && !function.ownership_provenance.edge_plans.iter().any(|plan| {
                    plan.edge == original_edge
                        && plan.actions.iter().any(|action| {
                            matches!(action, EdgeOwnershipAction::PromoteBorrowToOwned { .. })
                        })
                })
            {
                return Err(anyhow!(
                    "ownership trampoline block {} has no promotion plan",
                    block.as_u32()
                ));
            }
        }
        Ok(())
    }

    fn validate_drop_glue(module: &LirModule, function: &LirFunction) -> Result<()> {
        let FunctionOrigin::DropGlue { drop_plan, layout } = function.origin else {
            unreachable!()
        };
        let entry = function
            .entry_block
            .ok_or_else(|| anyhow!("drop glue has no entry block"))?;
        if function.blocks.len() != 1
            || function.blocks[entry].params.len() != 1
            || function.values[function.blocks[entry].params[0]].lir_type
                != crate::lir::types::LirType::DroppingEnvironmentRef
        {
            return Err(anyhow!(
                "drop glue must be straight-line with one DroppingEnvironmentRef parameter"
            ));
        }
        let environment = function.blocks[entry].params[0];
        let plan = module
            .closure_planning
            .drop_plans
            .get(drop_plan)
            .ok_or_else(|| anyhow!("drop glue references a missing drop plan"))?;
        if plan.layout != layout {
            return Err(anyhow!("drop glue origin and drop plan layout disagree"));
        }

        let expected = module.closure_planning.layouts[layout]
            .fields
            .iter()
            .filter(|field| field.ownership == FieldOwnership::Owned)
            .map(|field| field.capture)
            .collect::<HashSet<_>>();
        let mut taken = HashSet::new();
        let mut produced = HashSet::new();
        let mut released = HashSet::new();
        for instruction_id in &function.blocks[entry].instructions {
            let instruction = &function.instructions[*instruction_id];
            match &instruction.operation {
                Instruction::TakeOwnedCaptureForDrop {
                    environment: used_environment,
                    field,
                } => {
                    if *used_environment != environment || !taken.insert(*field) {
                        return Err(anyhow!(
                            "drop glue must take each field exactly once from its parameter"
                        ));
                    }
                    if let Some(&result) = instruction.results.first() {
                        produced.insert(result);
                    }
                }
                Instruction::Release { value } => {
                    if !produced.contains(value) || !released.insert(*value) {
                        return Err(anyhow!(
                            "drop glue may release only a freshly taken owned field once"
                        ));
                    }
                }
                _ => {
                    return Err(anyhow!(
                        "drop glue contains an operation outside destructive take/release"
                    ));
                }
            }
        }
        if taken != expected || released != produced {
            return Err(anyhow!(
                "drop glue must take and release every owned field exactly once"
            ));
        }
        if !matches!(
            function.blocks[entry]
                .terminator
                .as_ref()
                .map(|terminator| &terminator.operation),
            Some(Terminator::Return { values }) if values.is_empty()
        ) {
            return Err(anyhow!("drop glue must return no values"));
        }
        Ok(())
    }

    fn validate_sum_drop_glue(module: &LirModule, function: &LirFunction) -> Result<()> {
        let FunctionOrigin::SumDropGlue { layout } = function.origin else {
            unreachable!()
        };
        let entry = function
            .entry_block
            .ok_or_else(|| anyhow!("sum drop glue has no entry block"))?;
        if function.blocks.len() != 5
            || function.blocks[entry].params.len() != 1
            || function.values[function.blocks[entry].params[0]].lir_type
                != crate::lir::types::LirType::DroppingEnvironmentRef
        {
            return Err(anyhow!(
                "sum drop glue must have five blocks and one dropping parameter"
            ));
        }
        if module.sum_drop_glue_by_layout[layout]
            != module
                .functions
                .iter()
                .find_map(|(id, candidate)| std::ptr::eq(candidate, function).then_some(id))
        {
            return Err(anyhow!(
                "sum drop glue layout map disagrees with its function"
            ));
        }
        let schema = &module.materialized_sum_layouts[layout];
        let entry_block = &function.blocks[entry];
        if entry_block.instructions.len() != 1 {
            return Err(anyhow!("sum drop glue entry must load exactly one tag"));
        }
        let tag = &function.instructions[entry_block.instructions[0]];
        if !matches!(
            tag.operation,
            Instruction::Load { address, offset, ty: crate::lir::types::LirType::I8 }
                if address == entry_block.params[0] && offset == schema.tag.offset as i32
        ) || tag.results.len() != 1
        {
            return Err(anyhow!("sum drop glue entry has an invalid tag load"));
        }
        let (left, right, corrupted) = match entry_block
            .terminator
            .as_ref()
            .map(|terminator| &terminator.operation)
        {
            Some(Terminator::Switch {
                discriminant,
                arms,
                default_target,
                default_args,
            }) if *discriminant == tag.results[0]
                && arms.len() == 2
                && arms[0].value == u64::from(schema.tag.left)
                && arms[1].value == u64::from(schema.tag.right)
                && arms.iter().all(|arm| arm.args.is_empty())
                && default_args.is_empty() =>
            {
                (arms[0].target, arms[1].target, *default_target)
            }
            _ => return Err(anyhow!("sum drop glue must dispatch exact left/right tags")),
        };
        let environment = entry_block.params[0];
        let mut exit = None;
        for (variant, block_id) in [
            (crate::lir::inst::SumVariant::Left, left),
            (crate::lir::inst::SumVariant::Right, right),
        ] {
            let block = &function.blocks[block_id];
            let expected = module.materialized_sum_layouts[layout].variant_regions
                [variant.ordinal()]
            .memory
            .iter()
            .enumerate()
            .filter(|(_, field)| {
                field.ty == crate::lir::types::LirType::EnvironmentRef
                    && module.representations.entries[field.representation].ownership
                        == OwnershipClass::Managed
            })
            .map(|(index, _)| index as u16)
            .collect::<Vec<_>>();
            let taken = block
                .instructions
                .iter()
                .filter_map(
                    |instruction| match &function.instructions[*instruction].operation {
                        Instruction::TakeOwnedSumFieldForDrop {
                            environment: used,
                            layout: used_layout,
                            variant: used_variant,
                            component,
                            ..
                        } if *used == environment
                            && *used_layout == layout
                            && *used_variant == variant =>
                        {
                            Some(*component)
                        }
                        _ => None,
                    },
                )
                .collect::<Vec<_>>();
            if taken != expected || block.instructions.len() != expected.len() * 2 {
                return Err(anyhow!(
                    "sum drop branch does not take exactly its active managed fields"
                ));
            }
            for pair in block.instructions.chunks_exact(2) {
                let take = &function.instructions[pair[0]];
                let release = &function.instructions[pair[1]];
                if !matches!(
                    release.operation,
                    Instruction::Release { value } if take.results.as_slice() == [value]
                ) {
                    return Err(anyhow!("sum drop field is not released exactly once"));
                }
            }
            let target = match block
                .terminator
                .as_ref()
                .map(|terminator| &terminator.operation)
            {
                Some(Terminator::Jump { target, args }) if args.is_empty() => *target,
                _ => return Err(anyhow!("sum drop variant must jump to a shared exit")),
            };
            if exit
                .replace(target)
                .is_some_and(|previous| previous != target)
            {
                return Err(anyhow!("sum drop variants do not share one exit"));
            }
        }
        if !matches!(
            function.blocks[corrupted]
                .terminator
                .as_ref()
                .map(|terminator| &terminator.operation),
            Some(Terminator::AbortInvalidSumTag { layout: bad_layout, observed_tag })
                if *bad_layout == layout && *observed_tag == tag.results[0]
        ) {
            return Err(anyhow!("sum drop glue has no fatal invalid-tag path"));
        }
        let exit = exit.ok_or_else(|| anyhow!("sum drop glue has no exit"))?;
        if !function.blocks[exit].instructions.is_empty()
            || !matches!(
                function.blocks[exit]
                    .terminator
                    .as_ref()
                    .map(|terminator| &terminator.operation),
                Some(Terminator::Return { values }) if values.is_empty()
            )
        {
            return Err(anyhow!("sum drop glue exit must return without results"));
        }
        Ok(())
    }

    /// Implements `impl:DICT-DROP-VALIDATOR`.
    /// Requirements: `DICT-DROP-001`.
    fn validate_dictionary_drop_glue(module: &LirModule, function: &LirFunction) -> Result<()> {
        let FunctionOrigin::DictionaryDropGlue { schema, cleanup } = function.origin else {
            unreachable!()
        };
        let entry = function
            .entry_block
            .ok_or_else(|| anyhow!("dictionary drop glue has no entry block"))?;
        if function.blocks.len() != 1
            || function.blocks[entry].params.len() != 1
            || function.values[function.blocks[entry].params[0]].lir_type
                != crate::lir::types::LirType::DroppingEnvironmentRef
        {
            return Err(anyhow!(
                "dictionary drop glue must have one block and one dropping parameter"
            ));
        }
        let plan = module
            .dictionary_cleanup_plans
            .entries
            .get(cleanup)
            .ok_or_else(|| anyhow!("dictionary drop glue has no cleanup plan"))?;
        if plan.schema != schema {
            return Err(anyhow!("dictionary drop glue schema/plan mismatch"));
        }
        if module.dictionary_drop_glue_by_cleanup[cleanup]
            != module
                .functions
                .iter()
                .find_map(|(id, candidate)| std::ptr::eq(candidate, function).then_some(id))
        {
            return Err(anyhow!(
                "dictionary drop glue map disagrees with its function"
            ));
        }
        let block = &function.blocks[entry];
        if block.instructions.len() != plan.actions.len() * 2 {
            return Err(anyhow!(
                "dictionary drop glue does not cover every owned field"
            ));
        }
        for (index, pair) in block.instructions.chunks_exact(2).enumerate() {
            let take = &function.instructions[pair[0]];
            let release = &function.instructions[pair[1]];
            if !matches!(
                take.operation,
                Instruction::TakeOwnedDictionaryFieldForDrop {
                    dictionary,
                    cleanup: used_cleanup,
                    action,
                } if dictionary == block.params[0]
                    && used_cleanup == cleanup
                    && usize::from(action) == index
            ) || !matches!(
                release.operation,
                Instruction::Release { value } if take.results.as_slice() == [value]
            ) {
                return Err(anyhow!(
                    "dictionary owned field is not taken and released exactly once"
                ));
            }
        }
        if !matches!(
            block.terminator.as_ref().map(|terminator| &terminator.operation),
            Some(Terminator::Return { values }) if values.is_empty()
        ) {
            return Err(anyhow!("dictionary drop glue must return no values"));
        }
        Ok(())
    }

    fn validate_cfg_ownership(module: &LirModule, function: &LirFunction) -> Result<()> {
        let entry = function
            .entry_block
            .ok_or_else(|| anyhow!("function has no entry block"))?;
        let mut entries = cranelift_entity::SecondaryMap::new();
        let entry_owned = function.blocks[entry]
            .params
            .iter()
            .copied()
            .filter(|value| {
                matches!(
                    function.values[*value].ownership,
                    ValueOwnership::Owned { .. }
                )
            })
            .collect::<HashSet<_>>();
        entries[entry] = Some(entry_owned);
        let mut worklist = VecDeque::from([entry]);

        while let Some(block_id) = worklist.pop_front() {
            let mut live = entries[block_id]
                .clone()
                .ok_or_else(|| anyhow!("ownership dataflow reached an unavailable block"))?;
            let block = &function.blocks[block_id];
            for instruction_id in &block.instructions {
                let instruction = &function.instructions[*instruction_id];
                for operand in instruction_operands(&instruction.operation) {
                    if matches!(
                        function.values[operand].ownership,
                        ValueOwnership::Owned { .. }
                    ) && !live.contains(&operand)
                    {
                        return Err(anyhow!(
                            "owned token {} is unavailable at instruction {}",
                            operand.as_u32(),
                            instruction_id.as_u32()
                        ));
                    }
                }
                match &instruction.operation {
                    Instruction::StoreDictionaryMethod {
                        environment,
                        ownership:
                            crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Owned,
                        ..
                    } => remove_live(&mut live, *environment)?,
                    Instruction::ConstructSum { payload, .. } => {
                        for value in payload {
                            if matches!(
                                function.values[*value].ownership,
                                ValueOwnership::Owned { .. }
                            ) {
                                remove_live(&mut live, *value)?;
                            }
                        }
                    }
                    Instruction::ConsumeAggregate { consume, values } => {
                        let record = &function.ownership_provenance.aggregate_consumes[*consume];
                        if !matches!(
                            record.plan,
                            crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy
                        ) {
                            for value in values {
                                if matches!(
                                    function.values[*value].ownership,
                                    ValueOwnership::Owned { .. }
                                ) {
                                    remove_live(&mut live, *value)?;
                                }
                            }
                        }
                    }
                    Instruction::ConsumeSumVariant { consume, .. } => {
                        let record = &function.ownership_provenance.sum_consumes[*consume];
                        let source = &function.ownership_provenance.bundles[record.source_bundle];
                        let carrier = source.values[0];
                        remove_live(&mut live, carrier)?;
                    }
                    Instruction::Release { value } => remove_live(&mut live, *value)?,
                    Instruction::MakeEnvironment { plan, captures } => {
                        let closure_plan = &module.closure_planning.plans[*plan];
                        for (index, capture) in closure_plan
                            .captures
                            .iter()
                            .filter(|capture| !capture.components.is_empty())
                            .enumerate()
                        {
                            if capture
                                .components
                                .iter()
                                .any(|component| component.ownership == FieldOwnership::Owned)
                            {
                                remove_live(&mut live, captures[index + 1])?;
                            }
                        }
                    }
                    Instruction::CallStatic {
                        function: callee,
                        args,
                    } => {
                        remove_consumed_call_arguments(
                            &mut live,
                            args,
                            &module.functions[*callee].abi_signature.params,
                        )?;
                    }
                    Instruction::CallIndirect {
                        signature,
                        arguments,
                        ..
                    } => {
                        remove_consumed_call_arguments(
                            &mut live,
                            arguments,
                            &module.abi_signatures[*signature].params,
                        )?;
                    }
                    _ => {}
                }
                for result in &instruction.results {
                    if matches!(
                        function.values[*result].ownership,
                        ValueOwnership::Owned { .. }
                    ) {
                        live.insert(*result);
                    }
                }
            }

            let terminator = block
                .terminator
                .as_ref()
                .ok_or_else(|| anyhow!("block has no terminator"))?;
            match &terminator.operation {
                Terminator::Return { values } => {
                    for (&value, result) in values.iter().zip(&function.abi_signature.returns) {
                        if result.ownership == ResultOwnership::Produced {
                            remove_live(&mut live, value)?;
                        }
                    }
                    if !live.is_empty() {
                        return Err(anyhow!(
                            "return leaves owned tokens live: {:?}",
                            sorted_values(&live)
                        ));
                    }
                }
                Terminator::Jump { target, args } => {
                    let outgoing = transfer_edge(function, &live, *target, args)?;
                    merge_entry(*target, outgoing, &mut entries, &mut worklist)?;
                }
                Terminator::Branch {
                    then_target,
                    then_args,
                    else_target,
                    else_args,
                    ..
                } => {
                    let then_state = transfer_edge(function, &live, *then_target, then_args)?;
                    let else_state = transfer_edge(function, &live, *else_target, else_args)?;
                    merge_entry(*then_target, then_state, &mut entries, &mut worklist)?;
                    merge_entry(*else_target, else_state, &mut entries, &mut worklist)?;
                }
                Terminator::Switch {
                    arms,
                    default_target,
                    default_args,
                    ..
                } => {
                    for arm in arms {
                        let state = transfer_edge(function, &live, arm.target, &arm.args)?;
                        merge_entry(arm.target, state, &mut entries, &mut worklist)?;
                    }
                    let state = transfer_edge(function, &live, *default_target, default_args)?;
                    merge_entry(*default_target, state, &mut entries, &mut worklist)?;
                }
                Terminator::AbortInvalidSumTag { .. }
                | Terminator::Trap { .. }
                | Terminator::Unreachable => {}
            }
        }
        Ok(())
    }

    fn validate_stack_use(
        module: &LirModule,
        function: &LirFunction,
        value: ValueId,
        operation: &Instruction,
    ) -> Result<()> {
        if !matches!(
            function.values[value].environment_origin,
            Some(EnvironmentOrigin::Stack { .. })
        ) {
            return Ok(());
        }
        let permitted = match operation {
            Instruction::LoadCapture { environment, .. }
            | Instruction::BorrowProjection { value: environment } => *environment == value,
            Instruction::ConsumeAggregate { consume, values } => matches!(
                function.ownership_provenance.aggregate_consumes[*consume].plan,
                crate::compiler::aggregate_consume::AggregateConsumePlan::ExclusiveStackTransfer { .. }
            ) && values.contains(&value),
            Instruction::CallIndirect {
                signature,
                arguments,
                ..
            } => {
                arguments.first() == Some(&value)
                    && module.abi_signatures[*signature]
                        .params
                        .first()
                        .is_some_and(|parameter| {
                            parameter.role == AbiParameterRole::HiddenEnvironment
                        })
            }
            Instruction::CallStatic {
                function: callee,
                args,
            } => {
                args.first() == Some(&value)
                    && module.functions[*callee]
                        .abi_signature
                        .params
                        .first()
                        .is_some_and(|parameter| {
                            parameter.role == AbiParameterRole::HiddenEnvironment
                        })
            }
            _ => false,
        };
        if permitted {
            Ok(())
        } else {
            Err(anyhow!(
                "stack environment {} has an escaping or ownership-bearing use",
                value.as_u32()
            ))
        }
    }
}

fn remove_live(live: &mut HashSet<ValueId>, value: ValueId) -> Result<()> {
    if live.remove(&value) {
        Ok(())
    } else {
        Err(anyhow!(
            "owned token {} is consumed while unavailable",
            value.as_u32()
        ))
    }
}

fn edge_action_key(action: &EdgeOwnershipAction) -> (u16, u8, u32) {
    match action {
        EdgeOwnershipAction::PromoteBorrowToOwned {
            source_atom,
            destination_parameter,
            ..
        } => (*destination_parameter, 0, source_atom.as_u32()),
        EdgeOwnershipAction::MoveOwnedIntoPhi {
            source_atom,
            destination_parameter,
            ..
        } => (*destination_parameter, 1, source_atom.as_u32()),
    }
}

fn semantic_successor_edges(terminator: &Terminator) -> Vec<(BlockId, &[ValueId])> {
    match terminator {
        Terminator::Jump { target, args } => vec![(*target, args.as_slice())],
        Terminator::Branch {
            then_target,
            then_args,
            else_target,
            else_args,
            ..
        } => vec![
            (*then_target, then_args.as_slice()),
            (*else_target, else_args.as_slice()),
        ],
        Terminator::Switch {
            arms,
            default_target,
            default_args,
            ..
        } => arms
            .iter()
            .map(|arm| (arm.target, arm.args.as_slice()))
            .chain(std::iter::once((*default_target, default_args.as_slice())))
            .collect(),
        Terminator::AbortInvalidSumTag { .. } => Vec::new(),
        Terminator::Return { .. } | Terminator::Trap { .. } | Terminator::Unreachable => Vec::new(),
    }
}

fn remove_consumed_call_arguments(
    live: &mut HashSet<ValueId>,
    arguments: &[ValueId],
    parameters: &[crate::lir::types::AbiParameter],
) -> Result<()> {
    for (&argument, parameter) in arguments.iter().zip(parameters) {
        if parameter.ownership == crate::lir::types::ParameterOwnership::Consumed {
            remove_live(live, argument)?;
        }
    }
    Ok(())
}

fn transfer_edge(
    function: &LirFunction,
    live: &HashSet<ValueId>,
    target: crate::lir::ids::BlockId,
    arguments: &[ValueId],
) -> Result<HashSet<ValueId>> {
    let mut remaining = live.clone();
    let mut outgoing = HashSet::new();
    for (&argument, &parameter) in arguments.iter().zip(&function.blocks[target].params) {
        let argument_owned = matches!(
            function.values[argument].ownership,
            ValueOwnership::Owned { .. }
        );
        let parameter_owned = matches!(
            function.values[parameter].ownership,
            ValueOwnership::Owned { .. }
        );
        if argument_owned != parameter_owned {
            return Err(anyhow!(
                "ownership convention mismatch on edge to block {} parameter {}",
                target.as_u32(),
                parameter.as_u32()
            ));
        }
        if argument_owned {
            remove_live(&mut remaining, argument)?;
            outgoing.insert(parameter);
        }
    }
    if !remaining.is_empty() {
        return Err(anyhow!(
            "edge to block {} fails to transfer live owned tokens {:?}",
            target.as_u32(),
            sorted_values(&remaining)
        ));
    }
    Ok(outgoing)
}

fn merge_entry(
    block: crate::lir::ids::BlockId,
    incoming: HashSet<ValueId>,
    entries: &mut cranelift_entity::SecondaryMap<
        crate::lir::ids::BlockId,
        Option<HashSet<ValueId>>,
    >,
    worklist: &mut VecDeque<crate::lir::ids::BlockId>,
) -> Result<()> {
    match entries.get(block).and_then(|state| state.as_ref()) {
        Some(existing) if existing != &incoming => Err(anyhow!(
            "ownership state conflict at block {}: {:?} versus {:?}",
            block.as_u32(),
            sorted_values(existing),
            sorted_values(&incoming)
        )),
        Some(_) => Ok(()),
        None => {
            entries[block] = Some(incoming);
            worklist.push_back(block);
            Ok(())
        }
    }
}

fn sorted_values(values: &HashSet<ValueId>) -> Vec<u32> {
    let mut values = values
        .iter()
        .map(|value| value.as_u32())
        .collect::<Vec<_>>();
    values.sort_unstable();
    values
}

fn require_owned(function: &LirFunction, value: ValueId) -> Result<()> {
    if matches!(
        function.values[value].ownership,
        ValueOwnership::Owned { .. }
    ) {
        Ok(())
    } else {
        Err(anyhow!("value {} is not an owned token", value.as_u32()))
    }
}

fn consume(
    value: ValueId,
    consumed: &mut HashSet<ValueId>,
    function_sinks: &mut HashSet<ValueId>,
) -> Result<()> {
    if !consumed.insert(value) || !function_sinks.insert(value) {
        return Err(anyhow!(
            "owned token {} is consumed more than once",
            value.as_u32()
        ));
    }
    Ok(())
}

fn consume_call_arguments(
    function: &LirFunction,
    arguments: &[ValueId],
    parameters: &[crate::lir::types::AbiParameter],
    consumed: &mut HashSet<ValueId>,
    function_sinks: &mut HashSet<ValueId>,
) -> Result<()> {
    for (&argument, parameter) in arguments.iter().zip(parameters) {
        if parameter.ownership == crate::lir::types::ParameterOwnership::Consumed {
            require_owned(function, argument)?;
            consume(argument, consumed, function_sinks)?;
        }
    }
    Ok(())
}

fn instruction_operands(instruction: &Instruction) -> Vec<ValueId> {
    match instruction {
        Instruction::Poison { .. }
        | Instruction::IConst { .. }
        | Instruction::FunctionRef { .. }
        | Instruction::StaticDictionaryRef { .. }
        | Instruction::BeginStackDictionary { .. }
        | Instruction::AllocateHeapDictionary { .. }
        | Instruction::EndStackDictionaryLifetime { .. } => Vec::new(),
        Instruction::ConstructSum { payload, .. } => payload.to_vec(),
        Instruction::IAdd { lhs, rhs }
        | Instruction::ISub { lhs, rhs }
        | Instruction::IMul { lhs, rhs }
        | Instruction::IDiv { lhs, rhs }
        | Instruction::IMod { lhs, rhs }
        | Instruction::ICmp { lhs, rhs, .. } => vec![*lhs, *rhs],
        Instruction::Load { address, .. } => vec![*address],
        Instruction::Store { address, value, .. } => vec![*address, *value],
        Instruction::CallStatic { args, .. } => args.to_vec(),
        Instruction::CallIndirect {
            callee, arguments, ..
        } => std::iter::once(*callee)
            .chain(arguments.iter().copied())
            .collect(),
        Instruction::MakeEnvironment { captures, .. } => captures.to_vec(),
        Instruction::LoadCapture { environment, .. }
        | Instruction::LoadDictionaryMethod {
            dictionary: environment,
            ..
        }
        | Instruction::BorrowProjection { value: environment } => vec![*environment],
        Instruction::StoreDictionaryMethod {
            raw,
            function,
            environment,
            ..
        } => vec![*raw, *function, *environment],
        Instruction::PublishStackDictionary { raw, .. }
        | Instruction::PublishHeapDictionary { raw } => vec![*raw],
        Instruction::DestroyStackDictionary { dictionary, .. } => vec![*dictionary],
        Instruction::ConsumeAggregate { values, .. } => values.to_vec(),
        Instruction::ConsumeSumVariant { values, .. } => values.to_vec(),
        Instruction::TakeOwnedCaptureForDrop { environment, .. } => vec![*environment],
        Instruction::TakeOwnedSumFieldForDrop { environment, .. } => vec![*environment],
        Instruction::TakeOwnedDictionaryFieldForDrop { dictionary, .. } => vec![*dictionary],
        Instruction::Retain { value } | Instruction::Release { value } => vec![*value],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::closure_plan::{
        CallableKind, CaptureComponentPlan, CaptureMode, CapturePlan, ClosurePlan,
        EnvironmentStorageClass,
    };
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
    use crate::lir::ids::{CaptureFieldId, ClosurePlanId, LirFunctionId, StackEnvironmentSlot};
    use crate::lir::inst::Instruction;
    use crate::lir::module::LirModule;
    use crate::lir::types::{
        AbiParameter, AbiParameterRole, AbiResult, AbiSignature, BorrowSource, ClosureField,
        ConcreteMorphismSignature, FieldOwnership, LirType, ParameterOwnership,
        PhysicalClosureLayout, ResultOwnership,
    };
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, MonoCatId, StructureId};

    fn single_field_plan(
        module: &mut LirModule,
        owner: DefId,
        representation: crate::compiler::lowering_plan::RepresentationId,
        ownership: FieldOwnership,
    ) -> ClosurePlanId {
        let layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields: vec![ClosureField {
                capture: CaptureFieldId::from_u32(0),
                offset: 0,
                representation,
                ownership: ownership.clone(),
            }],
            payload_size: 8,
            payload_alignment: 8,
        });
        let site = module.closure_planning.sites.push(MonoCatId::from_u32(0));
        module.closure_planning.plans.push(ClosurePlan {
            site,
            owner,
            helper: owner,
            callable_kind: CallableKind::Closure {
                helper: owner,
                entry_signature: None,
            },
            storage: EnvironmentStorageClass::RcHeap,
            environment_representation: module.representations.builtins.managed_environment,
            layout,
            captures: vec![CapturePlan {
                binder: crate::pcg::ids::MonoBinderId::from_u32(0),
                source_component: 0,
                source_representation: representation,
                stored_representation: representation,
                mode: CaptureMode::Move,
                location: crate::lir::types::CaptureLocation::EnvironmentField {
                    field: CaptureFieldId::from_u32(0),
                    offset: 0,
                },
                components: vec![CaptureComponentPlan {
                    source_component: 0,
                    field: CaptureFieldId::from_u32(0),
                    offset: 0,
                    representation,
                    ownership,
                }],
            }],
        })
    }

    fn empty_signature(params: smallvec::SmallVec<[AbiParameter; 4]>) -> AbiSignature {
        AbiSignature {
            params,
            returns: smallvec::smallvec![],
        }
    }

    fn owned_parameter(
        builder: &mut LirFunctionBuilder<'_>,
        block: crate::lir::ids::BlockId,
        representation: crate::compiler::lowering_plan::RepresentationId,
    ) -> ValueId {
        let value = builder.append_block_parameter(
            block,
            representation,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            value,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(0),
            },
        );
        builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
        value
    }

    fn branch_module(release_else: bool) -> LirModule {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let boolean = module.representations.builtins.boolean;
        let abi = AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed,
                },
                AbiParameter {
                    ty: LirType::Bool,
                    representation: boolean,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }
            ],
            returns: smallvec::smallvec![],
        };
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "branch_ownership".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        let then_block = builder.create_block();
        let else_block = builder.create_block();
        let merge = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let environment = owned_parameter(&mut builder, entry, managed);
        let condition =
            builder.append_block_parameter(entry, boolean, LirType::Bool, SourceAnchor::default());
        let then_environment = owned_parameter(&mut builder, then_block, managed);
        let else_environment = owned_parameter(&mut builder, else_block, managed);
        builder
            .terminate(
                entry,
                Terminator::Branch {
                    condition,
                    then_target: then_block,
                    then_args: smallvec::smallvec![environment],
                    else_target: else_block,
                    else_args: smallvec::smallvec![environment],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.append_instruction(
            then_block,
            Instruction::Release {
                value: then_environment,
            },
            &[],
            &[],
            SourceAnchor::default(),
        );
        builder
            .terminate(
                then_block,
                Terminator::Jump {
                    target: merge,
                    args: smallvec::smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        if release_else {
            builder.append_instruction(
                else_block,
                Instruction::Release {
                    value: else_environment,
                },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        builder
            .terminate(
                else_block,
                Terminator::Jump {
                    target: merge,
                    args: smallvec::smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder
            .terminate(
                merge,
                Terminator::Return {
                    values: smallvec::smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        module.functions.push(function);
        module
    }

    #[test]
    fn branch_paths_must_agree_on_consumption() {
        OwnershipValidator::validate(&branch_module(true)).unwrap();
        let error = OwnershipValidator::validate(&branch_module(false)).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("fails to transfer live owned tokens")
        );
    }

    #[test]
    fn environment_transfer_consumes_the_owned_alias() {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let borrowed = module.representations.builtins.borrowed_environment;
        let function_ref = module.representations.builtins.function_ref;
        let owner = DefId::from_u32(0);
        let plan = single_field_plan(&mut module, owner, managed, FieldOwnership::Owned);
        let abi = empty_signature(smallvec::smallvec![AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: borrowed,
            role: AbiParameterRole::HiddenEnvironment,
            ownership: ParameterOwnership::Borrowed,
        }]);
        let mut function = LirFunction::new_declared(
            owner,
            "double_consume_after_environment_transfer".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let source = builder.append_block_parameter(
            entry,
            borrowed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            source,
            ValueOwnership::Borrowed {
                source: BorrowSource::HiddenEnvironment,
            },
        );
        builder.set_environment_origin(source, Some(EnvironmentOrigin::RcHeap));
        let code = builder.append_instruction(
            entry,
            Instruction::FunctionRef {
                function: LirFunctionId::from_u32(0),
            },
            &[function_ref],
            &[LirType::FunctionRef],
            SourceAnchor::default(),
        )[0];
        let alias = builder.append_instruction(
            entry,
            Instruction::Retain { value: source },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        let environment = builder.append_instruction(
            entry,
            Instruction::MakeEnvironment {
                plan,
                captures: smallvec::smallvec![code, alias],
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            environment,
            ValueOwnership::Owned {
                origin: OwnedOrigin::HeapEnvironment(plan),
            },
        );
        builder.set_environment_origin(environment, Some(EnvironmentOrigin::RcHeap));
        builder.append_instruction(
            entry,
            Instruction::Release { value: alias },
            &[],
            &[],
            SourceAnchor::default(),
        );
        builder.append_instruction(
            entry,
            Instruction::Release { value: environment },
            &[],
            &[],
            SourceAnchor::default(),
        );
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec::smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        module.functions.push(function);

        let error = OwnershipValidator::validate(&module).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("used after its ownership token was consumed")
        );
    }

    #[derive(Clone, Copy)]
    enum StackMisuse {
        Retain,
        Return,
        HeapStore,
    }

    fn stack_misuse_module(misuse: StackMisuse) -> LirModule {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let borrowed = module.representations.builtins.borrowed_environment;
        let function_ref = module.representations.builtins.function_ref;
        let owner = DefId::from_u32(0);
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                role: AbiParameterRole::HiddenEnvironment,
                ownership: ParameterOwnership::Borrowed,
            }],
            returns: if matches!(misuse, StackMisuse::Return) {
                smallvec::smallvec![AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed,
                    ownership: ResultOwnership::BorrowedFrom(BorrowSource::Parameter(0)),
                }]
            } else {
                smallvec::smallvec![]
            },
        };
        let plan = matches!(misuse, StackMisuse::HeapStore)
            .then(|| single_field_plan(&mut module, owner, borrowed, FieldOwnership::Borrowed));
        let mut function = LirFunction::new_declared(
            owner,
            "invalid_stack_environment_use".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let stack = builder.append_block_parameter(
            entry,
            borrowed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            stack,
            ValueOwnership::Borrowed {
                source: BorrowSource::HiddenEnvironment,
            },
        );
        builder.set_environment_origin(
            stack,
            Some(EnvironmentOrigin::Stack {
                owner: LirFunctionId::from_u32(owner.as_u32()),
                slot: StackEnvironmentSlot::from_u32(0),
            }),
        );

        match misuse {
            StackMisuse::Retain => {
                let alias = builder.append_instruction(
                    entry,
                    Instruction::Retain { value: stack },
                    &[managed],
                    &[LirType::EnvironmentRef],
                    SourceAnchor::default(),
                )[0];
                builder.append_instruction(
                    entry,
                    Instruction::Release { value: alias },
                    &[],
                    &[],
                    SourceAnchor::default(),
                );
            }
            StackMisuse::Return => {}
            StackMisuse::HeapStore => {
                let code = builder.append_instruction(
                    entry,
                    Instruction::FunctionRef {
                        function: LirFunctionId::from_u32(0),
                    },
                    &[function_ref],
                    &[LirType::FunctionRef],
                    SourceAnchor::default(),
                )[0];
                let plan = plan.unwrap();
                let environment = builder.append_instruction(
                    entry,
                    Instruction::MakeEnvironment {
                        plan,
                        captures: smallvec::smallvec![code, stack],
                    },
                    &[managed],
                    &[LirType::EnvironmentRef],
                    SourceAnchor::default(),
                )[0];
                builder.set_value_ownership(
                    environment,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::HeapEnvironment(plan),
                    },
                );
                builder.set_environment_origin(environment, Some(EnvironmentOrigin::RcHeap));
                builder.append_instruction(
                    entry,
                    Instruction::Release { value: environment },
                    &[],
                    &[],
                    SourceAnchor::default(),
                );
            }
        }
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: if matches!(misuse, StackMisuse::Return) {
                        smallvec::smallvec![stack]
                    } else {
                        smallvec::smallvec![]
                    },
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        module.functions.push(function);
        module
    }

    #[test]
    fn borrowed_stack_environment_cannot_be_retained_returned_or_heap_stored() {
        for misuse in [
            StackMisuse::Retain,
            StackMisuse::Return,
            StackMisuse::HeapStore,
        ] {
            let error = OwnershipValidator::validate(&stack_misuse_module(misuse)).unwrap_err();
            assert!(error.to_string().contains("stack environment"));
        }
    }

    #[test]
    fn loop_carried_owner_must_flow_through_header_parameters() {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let boolean = module.representations.builtins.boolean;
        let abi = AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed,
                },
                AbiParameter {
                    ty: LirType::Bool,
                    representation: boolean,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }
            ],
            returns: smallvec::smallvec![],
        };
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "loop_ownership".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        let header = builder.create_block();
        let body = builder.create_block();
        let exit = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let entry_environment = owned_parameter(&mut builder, entry, managed);
        let entry_condition =
            builder.append_block_parameter(entry, boolean, LirType::Bool, SourceAnchor::default());
        let header_environment = owned_parameter(&mut builder, header, managed);
        let header_condition =
            builder.append_block_parameter(header, boolean, LirType::Bool, SourceAnchor::default());
        let body_environment = owned_parameter(&mut builder, body, managed);
        let body_condition =
            builder.append_block_parameter(body, boolean, LirType::Bool, SourceAnchor::default());
        let exit_environment = owned_parameter(&mut builder, exit, managed);
        builder
            .terminate(
                entry,
                Terminator::Jump {
                    target: header,
                    args: smallvec::smallvec![entry_environment, entry_condition],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder
            .terminate(
                header,
                Terminator::Branch {
                    condition: header_condition,
                    then_target: body,
                    then_args: smallvec::smallvec![header_environment, header_condition],
                    else_target: exit,
                    else_args: smallvec::smallvec![header_environment],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder
            .terminate(
                body,
                Terminator::Jump {
                    target: header,
                    args: smallvec::smallvec![body_environment, body_condition],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.append_instruction(
            exit,
            Instruction::Release {
                value: exit_environment,
            },
            &[],
            &[],
            SourceAnchor::default(),
        );
        builder
            .terminate(
                exit,
                Terminator::Return {
                    values: smallvec::smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        module.functions.push(function);
        OwnershipValidator::validate(&module).unwrap();
    }
}
