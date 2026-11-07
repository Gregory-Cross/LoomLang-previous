use crate::compiler::closure_plan::EnvironmentStorageClass;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::backend_legal::{
    BackendBlock, BackendCleanupAction, BackendCleanupActionBinding, BackendCleanupBinding,
    BackendCleanupDisposition, BackendCleanupPlan, BackendCleanupValidationReport,
    BackendExceptionalBinding, BackendFailureBinding, BackendFailureSite, BackendFramePlan,
    BackendFunctionCleanupValidationReport, BackendFunctionOriginMap, BackendInstruction,
    BackendInstructionData, BackendInstructionExpansion, BackendLegalFunction,
    BackendLegalLirModule, BackendOriginMap, BackendOwnershipBinding, BackendOwnershipFrame,
    BackendSwitchArm, BackendTerminalOrigin, BackendTerminator, BackendValueData,
    BackendValueDefinition, BackendValueKind, CleanupBinding, RcAllocationDescriptor,
    StackEnvironmentSlotLayout, StaticEnvironment,
};
use crate::lir::function::{
    BlockOrigin, FunctionOrigin, NativeEnvironmentOrigin, ValueDefinition, ValueOwnership,
};
use crate::lir::ids::{
    AbiSignatureId, BackendBlockId, BackendInstId, BackendValueId, BlockId, InstId, LirFunctionId,
    OwnershipAtomId, OwnershipFrameId, StaticEnvironmentId, ValueId,
};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::{
    ExceptionalTerminalKind, ExceptionalTerminalPolicy, FailureSite, OwnershipValidationReport,
};
use crate::lir::provenance::CleanupAction;
use crate::lir::status::BackendStatusIdentity;
use crate::lir::types::{AbiParameterRole, FieldOwnership, LirType};
use crate::lir::validated::OwnershipValidatedLirModule;
use cranelift_entity::{PrimaryMap, SecondaryMap};
use smallvec::SmallVec;
use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};

mod chased_frame;

#[derive(Debug, thiserror::Error)]
pub enum LegalizationError {
    #[error("classified target fingerprint does not match the selected emission target")]
    TargetMismatch,
    #[error("backend legalization cannot resolve LIR value {0:?}")]
    MissingValue(ValueId),
    #[error("helper {0:?} has no finalized physical environment schema")]
    MissingHelperSchema(crate::pcg::ids::DefId),
    #[error("logical capture {capture} is absent from helper {helper:?}'s physical schema")]
    MissingLogicalCapture {
        helper: crate::pcg::ids::DefId,
        capture: u16,
    },
    #[error(
        "ChasedFrameSchemaMismatch: helper {helper:?}, frame {frame_helper:?}, capture {capture}"
    )]
    ChasedFrameSchemaMismatch {
        helper: crate::pcg::ids::DefId,
        frame_helper: Option<crate::pcg::ids::DefId>,
        capture: u16,
    },
    #[error("stack environment lifetime crosses a block or terminator")]
    InvalidStackLifetime,
    #[error("storage legalization invariant failed: {0}")]
    Internal(String),
    #[error("ownership dataflow mismatch at backend block {block:?}: {detail}")]
    OwnershipDataflowMismatch {
        block: BackendBlockId,
        detail: String,
    },
    #[error(
        "retain {retain:?} in backend block {block:?} has no explicit block-wide or edge-promotion classification"
    )]
    UnclassifiedRetainPlacement {
        block: BackendBlockId,
        retain: BackendInstId,
    },
    #[error(transparent)]
    Validation(#[from] anyhow::Error),
}

pub(crate) struct StorageLegalizationAccess {
    _private: (),
}

pub(crate) struct StorageLegalizationInput {
    module: LirModule,
    ownership_report: OwnershipValidationReport,
}

impl StorageLegalizationInput {
    pub(crate) fn from_validated_parts(
        _access: StorageLegalizationAccess,
        module: LirModule,
        ownership_report: OwnershipValidationReport,
    ) -> Self {
        Self {
            module,
            ownership_report,
        }
    }
}

#[cfg(test)]
pub(crate) fn c0504_check_chased_frames(module: &LirModule) -> Result<(), LegalizationError> {
    chased_frame::check_module(module)
}

pub fn legalize_storage(
    validated: OwnershipValidatedLirModule,
    target: &SelectedTarget,
) -> Result<BackendLegalLirModule, LegalizationError> {
    if validated.module().selected_target != *target
        || validated
            .module()
            .selected_target
            .validate_integrity()
            .is_err()
        || target.validate_integrity().is_err()
    {
        return Err(LegalizationError::TargetMismatch);
    }
    if validated.module().private_p0_s1.is_some() {
        return Err(LegalizationError::Internal(
            "private executable LIR has no S1b backend storage authority".into(),
        ));
    }
    legalize_storage_inner(validated, target)
}

/// Explicit private prototype route. The ordinary storage entry stays closed.
/// The retained replay chain and full selected target are admission authority.
#[cfg(test)]
pub(crate) fn legalize_private_p0_s1_storage(
    validated: OwnershipValidatedLirModule,
    target: &SelectedTarget,
) -> Result<BackendLegalLirModule, LegalizationError> {
    let module = validated.module();
    if module.selected_target != *target
        || module.selected_target.validate_integrity().is_err()
        || target.validate_integrity().is_err()
        || !target
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
    {
        return Err(LegalizationError::TargetMismatch);
    }
    let private = module.private_p0_s1.as_ref().ok_or_else(|| {
        LegalizationError::Internal("private native route lacks retained source".into())
    })?;
    private.validate_module(module)?;
    legalize_storage_inner(validated, target)
}

fn legalize_storage_inner(
    validated: OwnershipValidatedLirModule,
    target: &SelectedTarget,
) -> Result<BackendLegalLirModule, LegalizationError> {
    let input = validated.open_for_storage_legalization(StorageLegalizationAccess { _private: () });
    let StorageLegalizationInput {
        module: source,
        ownership_report,
    } = input;
    if source.private_p0_s1.is_none() {
        chased_frame::check_module(&source)?;
    }
    let mut output = BackendLegalLirModule::new(
        target.clone(),
        source.representations.builtins.function_ref,
        source.representations.builtins.managed_environment,
        source.representations.builtins.borrowed_environment,
        ownership_report,
    );
    output.entry_point = source.entry_point;
    for (expected, layout) in source.materialized_sum_layouts.iter() {
        let actual = output.materialized_sum_layouts.push(layout.clone());
        debug_assert_eq!(actual, expected);
    }
    for (expected, layout) in source.dictionary_layouts.iter() {
        let actual = output.dictionary_layouts.push(layout.clone());
        debug_assert_eq!(actual, expected);
    }
    for (expected, dictionary) in source.static_dictionaries.entries.iter() {
        let actual = output.static_dictionaries.push(dictionary.clone());
        debug_assert_eq!(actual, expected);
    }
    output.dictionary_cleanup_plans = source.dictionary_cleanup_plans.clone();
    for (expected, signature) in source.abi_signatures.iter() {
        let actual = output.abi_signatures.push(signature.clone());
        debug_assert_eq!(actual, expected);
        let actual_physical = output.physical_abi_signatures.push(
            crate::lir::backend_legal::BackendAbiSignature::from_logical(
                signature,
                source.representations.builtins.function_ref,
                source.representations.builtins.managed_environment,
                &source.representations.entries,
                target,
            )?,
        );
        debug_assert_eq!(actual_physical, expected);
    }
    for (expected, layout) in source.closure_planning.layouts.iter() {
        let actual = output.physical_layouts.push(layout.clone());
        debug_assert_eq!(actual, expected);
    }
    for (expected, representation) in source.representations.entries.iter() {
        let actual = output.representations.push(representation.clone());
        debug_assert_eq!(actual, expected);
    }
    let static_environment = output
        .static_environments
        .push(StaticEnvironment { payload_size: 0 });

    materialize_descriptors(&source, &mut output);
    materialize_frame_plans(&source, &mut output)?;

    for (expected, function) in source.functions.iter() {
        let actual = output.functions.push(BackendLegalFunction::new_from(
            function,
            source.representations.builtins.function_ref,
            source.representations.builtins.managed_environment,
            &output.representations,
            target,
        )?);
        debug_assert_eq!(actual, expected);
    }
    let mut origin_map = BackendOriginMap {
        functions: SecondaryMap::new(),
    };
    for (function_id, function) in source.functions.iter() {
        let (lowered, function_origin) =
            lower_function(&source, function_id, function, &output, static_environment).map_err(
                |error| {
                    LegalizationError::Internal(format!("function %{}: {error}", function.name))
                },
            )?;
        output.functions[function_id] = lowered;
        origin_map.functions[function_id] = Some(function_origin);
    }
    legalize_backend_ownership_cfg(&mut output)?;
    let cleanup_report = validate_backend_cleanup_bindings(&source, &output, origin_map)?;
    output.publish_cleanup_validation_report(cleanup_report);
    output.retain_native_callable_authority(&source, StorageLegalizationAccess { _private: () })?;
    if source.private_p0_s1.is_some() {
        output.retain_private_p0_s1_source(source, StorageLegalizationAccess { _private: () })?;
    }
    output.validate_for_target(target)?;
    Ok(output)
}

pub fn legalize_backend_ownership_cfg(
    module: &mut BackendLegalLirModule,
) -> Result<(), LegalizationError> {
    refresh_backend_provenance(module)?;
    validate_backend_ownership_cfg(module)
}

fn validate_backend_cleanup_bindings(
    source: &LirModule,
    backend: &BackendLegalLirModule,
    origin_map: BackendOriginMap,
) -> Result<BackendCleanupValidationReport, LegalizationError> {
    backend
        .logical_ownership_report()
        .validate_module_consistency(source)
        .map_err(LegalizationError::Validation)?;
    let mut functions = SecondaryMap::new();

    for (function_id, logical_function) in source.functions.iter() {
        let logical_report = backend
            .logical_ownership_report()
            .function(function_id)
            .ok_or_else(|| cleanup_error(function_id, "missing logical ownership report"))?;
        let backend_function = backend
            .functions
            .get(function_id)
            .ok_or_else(|| cleanup_error(function_id, "missing backend function"))?;
        let origin = origin_map
            .functions
            .get(function_id)
            .and_then(Option::as_ref)
            .ok_or_else(|| cleanup_error(function_id, "missing backend function origin map"))?
            .clone();

        let mut recoverable_instructions = Vec::new();
        let mut authorized_backend_sites = HashSet::new();
        for site in logical_report.failure_sites() {
            let FailureSite::Instruction { block, instruction } = site.site() else {
                return Err(cleanup_error(
                    function_id,
                    "instruction failure report names a terminator",
                ));
            };
            let backend_block = origin.blocks[block]
                .ok_or_else(|| cleanup_error(function_id, "failure block has no backend origin"))?;
            let expansion = origin.instructions[instruction].as_ref().ok_or_else(|| {
                cleanup_error(function_id, "failure instruction has no backend expansion")
            })?;
            let backend_instruction = expansion.recoverable_instruction.ok_or_else(|| {
                cleanup_error(
                    function_id,
                    "failure expansion has no recoverable backend site",
                )
            })?;
            if !expansion.emitted.contains(&backend_instruction) {
                return Err(cleanup_error(
                    function_id,
                    "recoverable backend site is outside its recorded expansion",
                ));
            }
            if !authorized_backend_sites.insert(backend_instruction) {
                return Err(cleanup_error(
                    function_id,
                    "duplicate backend recoverable instruction binding",
                ));
            }
            let logical_instruction = logical_function
                .instructions
                .get(instruction)
                .ok_or_else(|| cleanup_error(function_id, "failure instruction is missing"))?;
            let physical_cleanup = backend_function
                .provenance_dataflow
                .instruction_cleanup
                .get(backend_instruction)
                .and_then(Option::as_ref);
            let backend_operation = &backend_function.instructions[backend_instruction].operation;
            let Some(statuses) = backend_instruction_statuses(backend_operation) else {
                if matches!(
                    logical_instruction.operation,
                    Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
                ) {
                    return Err(cleanup_error(
                        function_id,
                        format!(
                            "logical call maps recoverable authority to infallible backend operation {backend_operation:?}"
                        ),
                    ));
                }
                if physical_cleanup.is_some() {
                    return Err(cleanup_error(
                        function_id,
                        "infallible backend instruction retains a cleanup binding",
                    ));
                }
                continue;
            };
            let cleanup = bind_cleanup_actions(
                backend,
                function_id,
                backend_function,
                &origin,
                site.actions(),
                physical_cleanup,
            )
            .map_err(|error| {
                cleanup_error(
                    function_id,
                    format!(
                        "logical site {block:?}/{instruction:?} ({:?}): {error}",
                        logical_instruction.operation
                    ),
                )
            })?;
            recoverable_instructions.push(BackendFailureBinding {
                logical_site: site.site(),
                backend_site: BackendFailureSite::Instruction {
                    block: backend_block,
                    instruction: backend_instruction,
                },
                atomicity: site.atomicity(),
                statuses,
                cleanup,
            });
        }

        for (instruction, cleanup) in backend_function
            .provenance_dataflow
            .instruction_cleanup
            .iter()
        {
            if cleanup.is_some() && !authorized_backend_sites.contains(&instruction) {
                return Err(cleanup_error(
                    function_id,
                    "backend cleanup binding has no logical failure authority",
                ));
            }
        }

        let mut exceptional_terminals = Vec::new();
        for terminal in logical_report.exceptional_terminals() {
            let FailureSite::Terminator { block } = terminal.site() else {
                return Err(cleanup_error(
                    function_id,
                    "exceptional terminal report names an instruction",
                ));
            };
            let terminal_origin = origin.terminals[block].ok_or_else(|| {
                cleanup_error(function_id, "exceptional terminal has no backend origin")
            })?;
            let backend_terminal = backend_function.blocks[terminal_origin.backend_block]
                .terminator
                .as_ref()
                .ok_or_else(|| cleanup_error(function_id, "backend terminal is missing"))?;
            let (status, process_fatal) = match (terminal.terminal(), backend_terminal) {
                (
                    ExceptionalTerminalKind::Trap { code },
                    BackendTerminator::Trap { code: actual },
                ) if code == *actual => {
                    let identity = BackendStatusIdentity::UserTrap(code);
                    identity
                        .encode()
                        .map_err(|error| cleanup_error(function_id, error.to_string()))?;
                    (Some(identity), false)
                }
                (ExceptionalTerminalKind::Unreachable, BackendTerminator::Unreachable) => {
                    (Some(BackendStatusIdentity::Unreachable), false)
                }
                (
                    ExceptionalTerminalKind::AbortInvalidSumTag {
                        layout,
                        observed_tag,
                    },
                    BackendTerminator::AbortInvalidSumTag {
                        layout: actual_layout,
                        observed_tag: actual_tag,
                    },
                ) if layout == *actual_layout
                    && origin_value_matches(&origin, observed_tag, *actual_tag) =>
                {
                    (None, true)
                }
                _ => {
                    return Err(cleanup_error(
                        function_id,
                        "exceptional terminal kind or identity changed during legalization",
                    ));
                }
            };
            let expected_fatal = terminal.policy() == ExceptionalTerminalPolicy::ProcessFatal;
            if expected_fatal != process_fatal {
                return Err(cleanup_error(
                    function_id,
                    "recoverable/fatal terminal policy changed during legalization",
                ));
            }
            let physical_cleanup = backend_function
                .provenance_dataflow
                .terminator_cleanup
                .get(terminal_origin.backend_block)
                .and_then(Option::as_ref);
            if process_fatal && physical_cleanup.is_some() {
                return Err(cleanup_error(
                    function_id,
                    "fatal terminal carries a recoverable cleanup binding",
                ));
            }
            let cleanup = bind_cleanup_actions(
                backend,
                function_id,
                backend_function,
                &origin,
                terminal.actions(),
                physical_cleanup,
            )?;
            exceptional_terminals.push(BackendExceptionalBinding {
                logical_site: terminal.site(),
                backend_site: BackendFailureSite::Terminal {
                    block: terminal_origin.backend_block,
                },
                terminal: terminal.terminal(),
                status,
                cleanup,
                process_fatal,
            });
        }

        functions[function_id] = Some(BackendFunctionCleanupValidationReport {
            logical_function: function_id,
            backend_function: function_id,
            origin,
            recoverable_instructions: recoverable_instructions.into_boxed_slice(),
            exceptional_terminals: exceptional_terminals.into_boxed_slice(),
        });
    }

    Ok(BackendCleanupValidationReport {
        origin_map,
        functions,
    })
}

fn cleanup_error(function: LirFunctionId, detail: impl Into<String>) -> LegalizationError {
    LegalizationError::Internal(format!(
        "backend cleanup validation for function {} failed: {}",
        function.as_u32(),
        detail.into()
    ))
}

fn backend_instruction_statuses(
    operation: &BackendInstruction,
) -> Option<Box<[BackendStatusIdentity]>> {
    backend_instruction_status_slice(operation).map(|statuses| statuses.to_vec().into_boxed_slice())
}

// Status authority and physical cleanup planning must cover the same operations.
// The planner only borrows this list; the existing report API still owns its copy.
fn backend_instruction_status_slice(
    operation: &BackendInstruction,
) -> Option<&'static [BackendStatusIdentity]> {
    let statuses: &'static [BackendStatusIdentity] = match operation {
        BackendInstruction::P0Project { owner: Some(_), .. } => {
            &[BackendStatusIdentity::CallReturnedStatus]
        }
        BackendInstruction::P0S1 { operation, .. }
            if *operation != crate::lir::types::P0S1Operation::Drop =>
        {
            &[BackendStatusIdentity::CallReturnedStatus]
        }
        BackendInstruction::P0S2 { .. } => &[BackendStatusIdentity::CallReturnedStatus],
        BackendInstruction::IAddChecked { .. }
        | BackendInstruction::ISubChecked { .. }
        | BackendInstruction::IMulChecked { .. }
        | BackendInstruction::INegChecked { .. } => &[BackendStatusIdentity::IntegerOverflow],
        BackendInstruction::IDivChecked { .. } => &[
            BackendStatusIdentity::IntegerDivisionByZero,
            BackendStatusIdentity::IntegerOverflow,
        ],
        // Loom's exact signed remainder contract defines MIN % -1 as zero.
        // Native lowering guards the hardware operation and materializes that
        // value without publishing a recoverable overflow exit.
        BackendInstruction::IModChecked { .. } => &[BackendStatusIdentity::IntegerDivisionByZero],
        BackendInstruction::IShiftLeftChecked { .. }
        | BackendInstruction::IShiftRightChecked { .. } => &[BackendStatusIdentity::InvalidBounds],
        BackendInstruction::CallStatic { .. } | BackendInstruction::CallIndirect { .. } => {
            &[BackendStatusIdentity::CallReturnedStatus]
        }
        BackendInstruction::AllocateEnvironment { .. }
        | BackendInstruction::AllocateHeapDictionary { .. } => {
            &[BackendStatusIdentity::OutOfMemory]
        }
        _ => return None,
    };
    Some(statuses)
}

fn origin_value_matches(
    origin: &BackendFunctionOriginMap,
    logical_value: ValueId,
    backend_value: BackendValueId,
) -> bool {
    origin.values[logical_value] == Some(backend_value)
}

fn bind_cleanup_actions(
    backend: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    origin: &BackendFunctionOriginMap,
    actions: &[CleanupAction],
    physical: Option<&CleanupBinding>,
) -> Result<Option<BackendCleanupBinding>, LegalizationError> {
    if actions.is_empty() {
        if physical.is_some() {
            return Err(cleanup_error(
                function_id,
                "empty logical cleanup has a physical cleanup binding",
            ));
        }
        return Ok(None);
    }
    let physical_operands = physical.map_or(&[][..], |binding| binding.operands.as_ref());
    let mut release_operands = physical_operands.iter().copied();
    let mut dynamic_operands = Vec::new();
    let mut bound = Vec::with_capacity(actions.len());
    for action in actions.iter().copied() {
        let disposition = match action {
            CleanupAction::ReleaseAtom(atom) => {
                let operand = release_operands.next().ok_or_else(|| {
                    cleanup_error(
                        function_id,
                        format!(
                            "release action for atom {} has no exact backend operand ({} physical operands; entry ownership {:?})",
                            atom.as_u32(),
                            physical_operands.len(),
                            function.entry_ownership.parameters
                        ),
                    )
                })?;
                let value = function.values.get(operand).ok_or_else(|| {
                    cleanup_error(function_id, "cleanup operand references a missing value")
                })?;
                if value.ownership_atom.expand() != Some(atom) {
                    return Err(cleanup_error(
                        function_id,
                        "release action is bound to the wrong ownership atom",
                    ));
                }
                dynamic_operands.push(operand);
                BackendCleanupDisposition::EmittedRuntimeRelease {
                    atom,
                    operand,
                    representation: value.representation,
                }
            }
            CleanupAction::DestroyRawEnvironment(resource) => {
                BackendCleanupDisposition::EmittedRawEnvironmentDestruction { resource }
            }
            CleanupAction::EndStackLifetime(slot) => {
                let planned = backend.frame_plans[function_id]
                    .as_ref()
                    .and_then(|frame| frame.slots.get(slot))
                    .and_then(|slot| slot.as_ref());
                if planned.is_none() {
                    return Err(cleanup_error(
                        function_id,
                        "stack lifetime cleanup references an unplanned slot",
                    ));
                }
                BackendCleanupDisposition::ValidatedStackEnvironmentLifetimeEnd { slot }
            }
            CleanupAction::DestroyRawDictionary {
                allocation,
                cleanup,
            } => {
                if backend
                    .dictionary_cleanup_plans
                    .entries
                    .get(cleanup)
                    .is_none()
                {
                    return Err(cleanup_error(
                        function_id,
                        "raw dictionary cleanup references an unknown descriptor",
                    ));
                }
                let backend_allocation = origin.instructions[allocation]
                    .as_ref()
                    .and_then(|expansion| expansion.recoverable_instruction)
                    .ok_or_else(|| {
                        cleanup_error(
                            function_id,
                            "raw dictionary cleanup has no allocation origin",
                        )
                    })?;
                BackendCleanupDisposition::EmittedRawDictionaryDestruction {
                    allocation,
                    backend_allocation,
                    cleanup,
                }
            }
            CleanupAction::DestroyStackDictionary { slot, cleanup } => {
                let planned = backend.frame_plans[function_id]
                    .as_ref()
                    .and_then(|frame| frame.dictionary_slots.get(slot))
                    .and_then(|slot| slot.as_ref());
                if planned.is_none()
                    || backend
                        .dictionary_cleanup_plans
                        .entries
                        .get(cleanup)
                        .is_none()
                {
                    return Err(cleanup_error(
                        function_id,
                        "stack dictionary cleanup references an unplanned resource",
                    ));
                }
                BackendCleanupDisposition::EmittedStackDictionaryDestruction { slot, cleanup }
            }
            CleanupAction::EndStackDictionaryLifetime(slot) => {
                let planned = backend.frame_plans[function_id]
                    .as_ref()
                    .and_then(|frame| frame.dictionary_slots.get(slot))
                    .and_then(|slot| slot.as_ref());
                if planned.is_none() {
                    return Err(cleanup_error(
                        function_id,
                        "stack dictionary lifetime references an unplanned slot",
                    ));
                }
                BackendCleanupDisposition::ValidatedStackDictionaryLifetimeEnd { slot }
            }
        };
        bound.push(BackendCleanupActionBinding {
            logical_action: action,
            physical: disposition,
        });
    }
    if release_operands.next().is_some() {
        return Err(cleanup_error(
            function_id,
            "physical cleanup binding contains an extra operand",
        ));
    }
    Ok(Some(BackendCleanupBinding {
        actions: bound.into_boxed_slice(),
        dynamic_operands: dynamic_operands.into_boxed_slice(),
    }))
}

pub fn validate_backend_ownership_cfg(
    module: &BackendLegalLirModule,
) -> Result<(), LegalizationError> {
    for (_, function) in module.functions.iter() {
        validate_declared_edge_plans(function)?;
        validate_existing_retain_placement(function)?;
    }
    Ok(())
}

fn validate_declared_edge_plans(function: &BackendLegalFunction) -> Result<(), LegalizationError> {
    use crate::lir::backend_legal::{BackendBlockOrigin, BackendDeclaredEdgeAction};

    let mut predecessor_counts = HashMap::<BackendBlockId, usize>::new();
    for (_, block) in function.blocks.iter() {
        if let Some(terminator) = &block.terminator {
            for (successor, _) in backend_successor_edges(terminator) {
                *predecessor_counts.entry(successor).or_default() += 1;
            }
        }
    }

    let mut planned_edges = HashSet::new();
    for plan in &function.declared_edge_plans {
        if !planned_edges.insert((plan.original_source, plan.successor_ordinal)) {
            return Err(LegalizationError::Internal(
                "one original CFG edge has more than one declared ownership plan".into(),
            ));
        }
        let promotions = plan
            .actions
            .iter()
            .filter_map(|action| match action {
                BackendDeclaredEdgeAction::PromoteBorrowToOwned { .. } => Some(action),
                BackendDeclaredEdgeAction::MoveOwnedIntoPhi { .. } => None,
            })
            .collect::<Vec<_>>();
        if promotions.is_empty() {
            if plan.trampoline.is_some() {
                return Err(LegalizationError::Internal(
                    "move-only edge plan unexpectedly owns a trampoline".into(),
                ));
            }
            let source_terminator = function.blocks[plan.original_source]
                .terminator
                .as_ref()
                .ok_or_else(|| {
                    LegalizationError::Internal("edge-plan source is unterminated".into())
                })?;
            let source_edges = backend_successor_edges(source_terminator);
            let (target, arguments) = source_edges
                .get(usize::from(plan.successor_ordinal))
                .copied()
                .ok_or_else(|| {
                    LegalizationError::Internal("edge plan has an invalid successor ordinal".into())
                })?;
            if target != plan.destination
                || arguments.len() != function.blocks[plan.destination].params.len()
            {
                return Err(LegalizationError::Internal(
                    "move-only edge plan does not match its destination payload".into(),
                ));
            }
            for action in plan.actions.iter() {
                let BackendDeclaredEdgeAction::MoveOwnedIntoPhi {
                    source_atom,
                    result_phi,
                    destination_parameter,
                } = *action
                else {
                    unreachable!()
                };
                let parameter = usize::from(destination_parameter);
                let source = arguments.get(parameter).copied().ok_or_else(|| {
                    LegalizationError::Internal(
                        "ownership phi has an invalid destination parameter".into(),
                    )
                })?;
                let destination = function.blocks[plan.destination]
                    .params
                    .get(parameter)
                    .copied()
                    .ok_or_else(|| {
                        LegalizationError::Internal(
                            "ownership phi has an invalid destination parameter".into(),
                        )
                    })?;
                if function.values[source].ownership_atom.expand() != Some(source_atom)
                    || function.values[destination].ownership_atom.expand() != Some(result_phi)
                {
                    return Err(LegalizationError::Internal(
                        "move-only ownership phi disagrees with its edge payload".into(),
                    ));
                }
            }
            continue;
        }
        let trampoline = plan.trampoline.ok_or_else(|| {
            LegalizationError::Internal("borrow-promotion edge plan has no trampoline".into())
        })?;
        if function.blocks[trampoline].origin
            != (BackendBlockOrigin::OwnershipTrampoline {
                original_source: plan.original_source,
                successor_ordinal: plan.successor_ordinal,
                destination: plan.destination,
            })
        {
            return Err(LegalizationError::Internal(
                "ownership trampoline origin disagrees with its edge plan".into(),
            ));
        }
        if predecessor_counts.get(&trampoline).copied().unwrap_or(0) != 1 {
            return Err(LegalizationError::Internal(
                "ownership trampoline must have exactly one predecessor".into(),
            ));
        }
        let source_terminator = function.blocks[plan.original_source]
            .terminator
            .as_ref()
            .ok_or_else(|| {
                LegalizationError::Internal("edge-plan source is unterminated".into())
            })?;
        let source_edges = backend_successor_edges(source_terminator);
        let (source_target, source_arguments) = source_edges
            .get(usize::from(plan.successor_ordinal))
            .copied()
            .ok_or_else(|| {
                LegalizationError::Internal("edge plan has an invalid successor ordinal".into())
            })?;
        if source_target != trampoline {
            return Err(LegalizationError::Internal(
                "planned source edge does not target its ownership trampoline".into(),
            ));
        }
        let trampoline_terminator =
            function.blocks[trampoline]
                .terminator
                .as_ref()
                .ok_or_else(|| {
                    LegalizationError::Internal("ownership trampoline is unterminated".into())
                })?;
        let trampoline_edges = backend_successor_edges(trampoline_terminator);
        let [(destination, destination_arguments)] = trampoline_edges.as_slice() else {
            return Err(LegalizationError::Internal(
                "ownership trampoline must have exactly one successor".into(),
            ));
        };
        if *destination != plan.destination
            || destination_arguments.len() != function.blocks[plan.destination].params.len()
            || source_arguments.len() != function.blocks[trampoline].params.len()
        {
            return Err(LegalizationError::Internal(
                "ownership trampoline does not preserve the complete edge argument shape".into(),
            ));
        }

        let mut promoted_parameters = HashSet::new();
        for promotion in promotions {
            let BackendDeclaredEdgeAction::PromoteBorrowToOwned {
                source_value,
                source_atom,
                retained_value,
                result_atom,
                destination_parameter,
                ..
            } = *promotion
            else {
                unreachable!()
            };
            let parameter = usize::from(destination_parameter);
            if !promoted_parameters.insert(parameter)
                || source_arguments.get(parameter).copied() != Some(source_value)
                || function.values[source_value].ownership_atom.expand() != Some(source_atom)
                || destination_arguments.get(parameter).copied() != Some(retained_value)
                || function.values[retained_value].ownership_atom.expand() != Some(result_atom)
            {
                return Err(LegalizationError::Internal(
                    "edge promotion does not replace exactly its planned destination parameter"
                        .into(),
                ));
            }
            let instruction = match function.values[retained_value].definition {
                BackendValueDefinition::InstructionResult { instruction, .. } => instruction,
                BackendValueDefinition::BlockParameter { .. } => {
                    return Err(LegalizationError::Internal(
                        "edge retain result is not an instruction result".into(),
                    ));
                }
            };
            let trampoline_parameter = function.blocks[trampoline].params[parameter];
            let retained_from_parameter = match function.instructions[instruction].operation {
                BackendInstruction::Retain { value } => value == trampoline_parameter,
                BackendInstruction::AssembleCallable { environment, .. } => {
                    let BackendValueDefinition::InstructionResult {
                        instruction: retain,
                        ..
                    } = function.values[environment].definition
                    else {
                        return Err(LegalizationError::Internal(
                            "promoted callable environment is not an instruction result".into(),
                        ));
                    };
                    let BackendInstruction::Retain { value: extracted } =
                        function.instructions[retain].operation
                    else {
                        return Err(LegalizationError::Internal(
                            "promoted callable environment is not retained".into(),
                        ));
                    };
                    let BackendValueDefinition::InstructionResult {
                        instruction: extraction,
                        ..
                    } = function.values[extracted].definition
                    else {
                        return Err(LegalizationError::Internal(
                            "promoted callable environment source is not extracted".into(),
                        ));
                    };
                    matches!(
                        function.instructions[extraction].operation,
                        BackendInstruction::CallableEnvironment { callable }
                            if callable == trampoline_parameter
                    )
                }
                _ => false,
            };
            if !function.blocks[trampoline]
                .instructions
                .contains(&instruction)
                || !retained_from_parameter
            {
                return Err(LegalizationError::Internal(
                    "planned edge retain is not materialized in its trampoline".into(),
                ));
            }
            let phi = plan.actions.iter().find_map(|action| match action {
                BackendDeclaredEdgeAction::MoveOwnedIntoPhi {
                    source_atom,
                    result_phi,
                    destination_parameter: phi_parameter,
                } if *source_atom == result_atom && *phi_parameter == destination_parameter => {
                    Some(*result_phi)
                }
                _ => None,
            });
            let phi = phi.ok_or_else(|| {
                LegalizationError::Internal(
                    "edge retain has no matching transfer into an ownership phi".into(),
                )
            })?;
            let destination_value = function.blocks[plan.destination].params[parameter];
            if function.values[destination_value].ownership_atom.expand() != Some(phi) {
                return Err(LegalizationError::Internal(
                    "join parameter does not own the planned ownership-phi atom".into(),
                ));
            }
            let entry =
                function.provenance_dataflow.block_entries[plan.destination].ok_or_else(|| {
                    LegalizationError::Internal(
                        "ownership-phi destination has no entry provenance frame".into(),
                    )
                })?;
            let active = &function.provenance_dataflow.frames[entry].active;
            if active.iter().any(|binding| binding.atom == result_atom) {
                return Err(LegalizationError::Internal(
                    "temporary edge-owned atom remains live beside its ownership phi".into(),
                ));
            }
            if active.iter().filter(|binding| binding.atom == phi).count() != 1 {
                return Err(LegalizationError::Internal(
                    "ownership-phi destination does not contain exactly one live phi atom".into(),
                ));
            }
        }

        for (index, (parameter, argument)) in function.blocks[trampoline]
            .params
            .iter()
            .zip(destination_arguments.iter())
            .enumerate()
        {
            if !promoted_parameters.contains(&index) && parameter != argument {
                return Err(LegalizationError::Internal(
                    "ownership trampoline changed an unrelated SSA argument".into(),
                ));
            }
        }
    }

    for (block, data) in function.blocks.iter() {
        if matches!(data.origin, BackendBlockOrigin::OwnershipTrampoline { .. })
            && !function
                .declared_edge_plans
                .iter()
                .any(|plan| plan.trampoline == Some(block))
        {
            return Err(LegalizationError::Internal(
                "ownership trampoline has no explicit edge-promotion plan".into(),
            ));
        }
    }
    Ok(())
}

fn validate_existing_retain_placement(
    function: &BackendLegalFunction,
) -> Result<(), LegalizationError> {
    for (block_id, block) in function.blocks.iter() {
        let Some(terminator) = &block.terminator else {
            continue;
        };
        let edges = backend_successor_edges(terminator);
        if edges.is_empty() {
            continue;
        }
        for instruction_id in block.instructions.iter().copied() {
            let instruction = &function.instructions[instruction_id];
            if !matches!(instruction.operation, BackendInstruction::Retain { .. }) {
                continue;
            }
            let Some(result) = instruction.results.first().copied() else {
                continue;
            };
            let result_atom = function.values[result].ownership_atom.expand();
            let destination_edges = edges
                .iter()
                .filter(|(_, arguments)| arguments.contains(&result))
                .count();
            let local_use = block
                .instructions
                .iter()
                .copied()
                .filter(|candidate| *candidate != instruction_id)
                .any(|candidate| {
                    crate::lir::backend_legal::backend_operands(
                        &function.instructions[candidate].operation,
                    )
                    .contains(&result)
                });
            let cleanup_use = block
                .instructions
                .iter()
                .copied()
                .skip_while(|candidate| *candidate != instruction_id)
                .skip(1)
                .filter_map(|candidate| {
                    function.provenance_dataflow.instruction_cleanup[candidate].as_ref()
                })
                .chain(function.provenance_dataflow.terminator_cleanup[block_id].as_ref())
                .any(|binding| binding.operands.contains(&result));
            let planned_edge_promotion = edges.len() == 1
                && result_atom.is_some_and(|result_atom| {
                    function.declared_edge_plans.iter().any(|plan| {
                        plan.trampoline == Some(block_id)
                            && plan.actions.iter().any(|action| {
                                matches!(
                                    action,
                                    crate::lir::backend_legal::BackendDeclaredEdgeAction::PromoteBorrowToOwned {
                                        retained_value,
                                        result_atom: planned_atom,
                                        ..
                                    } if *retained_value == result && *planned_atom == result_atom
                                )
                            })
                    })
                });
            let placement = if planned_edge_promotion {
                RetainPlacement::MaterializedFromEdgePlan
            } else if edges.len() == 1
                || local_use
                || cleanup_use
                || destination_edges == edges.len()
            {
                RetainPlacement::BlockWide
            } else {
                RetainPlacement::InvalidAmbiguousPlacement
            };
            if placement == RetainPlacement::InvalidAmbiguousPlacement {
                return Err(LegalizationError::UnclassifiedRetainPlacement {
                    block: block_id,
                    retain: instruction_id,
                });
            }
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RetainPlacement {
    BlockWide,
    /// Reserved for retains synthesized from explicit edge-promotion plans.
    /// Existing instructions are never assigned this classification by
    /// reverse-engineering their users.
    MaterializedFromEdgePlan,
    InvalidAmbiguousPlacement,
}

fn materialize_descriptors(source: &LirModule, output: &mut BackendLegalLirModule) {
    if let Some(private) = source.private_p0_s1.as_ref() {
        for closure in private.closures() {
            if private.copy_only_rc_layout(closure.layout).is_none()
                || output.descriptor_by_layout[closure.layout].is_some()
            {
                continue;
            }
            let layout = &source.closure_planning.layouts[closure.layout];
            let descriptor = output.descriptors.push(RcAllocationDescriptor {
                payload: crate::lir::backend_legal::RcPayloadLayout::Closure(closure.layout),
                payload_size: layout.payload_size,
                payload_alignment: layout.payload_alignment,
                // The retained copy-only schema selects the typed native callback.
                drop_glue: None,
            });
            output.descriptor_by_layout[closure.layout] = Some(descriptor);
        }
    }
    for (_, plan) in source.closure_planning.plans.iter() {
        if plan.storage != EnvironmentStorageClass::RcHeap
            || output.descriptor_by_layout[plan.layout].is_some()
        {
            continue;
        }
        let layout = &source.closure_planning.layouts[plan.layout];
        let descriptor = output.descriptors.push(RcAllocationDescriptor {
            payload: crate::lir::backend_legal::RcPayloadLayout::Closure(plan.layout),
            payload_size: layout.payload_size,
            payload_alignment: layout.payload_alignment,
            drop_glue: source.drop_glue_by_layout[plan.layout],
        });
        output.descriptor_by_layout[plan.layout] = Some(descriptor);
    }
    for (cleanup, plan) in source.dictionary_cleanup_plans.entries.iter() {
        let Some(drop_glue) = source.dictionary_drop_glue_by_cleanup[cleanup] else {
            continue;
        };
        let Some(layout) = source.dictionary_layouts.get(plan.schema) else {
            continue;
        };
        let key = crate::compiler::dictionary::DictionaryDescriptorKey {
            schema: plan.schema,
            owned_method_environments: plan
                .actions
                .iter()
                .filter_map(|action| match action {
                    crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { method, .. } => Some(*method),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            owned_value_fields: plan
                .actions
                .iter()
                .filter_map(|action| match action {
                    crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField { field, .. } => Some(*field),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        };
        if output.dictionary_descriptors.contains_key(&key) {
            continue;
        }
        let descriptor = output.descriptors.push(RcAllocationDescriptor {
            payload: crate::lir::backend_legal::RcPayloadLayout::Dictionary(plan.schema),
            payload_size: layout.size,
            payload_alignment: layout.alignment,
            drop_glue: Some(drop_glue),
        });
        output.dictionary_descriptors.insert(key, descriptor);
    }
}

fn materialize_frame_plans(
    source: &LirModule,
    output: &mut BackendLegalLirModule,
) -> Result<(), LegalizationError> {
    let functions_by_definition = source
        .functions
        .iter()
        .filter_map(|(function, data)| {
            data.source_def_id()
                .map(|definition| (definition, function))
        })
        .collect::<HashMap<_, _>>();
    for (_, plan) in source.closure_planning.plans.iter() {
        if plan.storage != EnvironmentStorageClass::StackCandidate {
            continue;
        }
        let owner = functions_by_definition
            .get(&plan.owner)
            .copied()
            .ok_or_else(|| {
                LegalizationError::Internal("stack plan owner has no LIR function".into())
            })?;
        let slot = source
            .closure_planning
            .stack_slot(plan.owner, plan.site)
            .ok_or_else(|| {
                LegalizationError::Internal("stack plan has no fixed frame slot".into())
            })?;
        if output.frame_plans[owner].is_none() {
            output.frame_plans[owner] = Some(BackendFramePlan::new());
        }
        let layout = &source.closure_planning.layouts[plan.layout];
        output.frame_plans[owner]
            .as_mut()
            .expect("frame plan exists")
            .slots[slot] = Some(StackEnvironmentSlotLayout {
            layout: plan.layout,
            size: layout.payload_size,
            alignment: layout.payload_alignment,
        });
    }
    for (owner, function) in source.functions.iter() {
        for (_, instruction) in function.instructions.iter() {
            let Instruction::BeginStackDictionary {
                slot,
                schema,
                cleanup,
            } = instruction.operation
            else {
                continue;
            };
            let layout = source.dictionary_layouts.get(schema).ok_or_else(|| {
                LegalizationError::Internal("stack dictionary has no finalized layout".into())
            })?;
            if source
                .dictionary_cleanup_plans
                .entries
                .get(cleanup)
                .is_none()
            {
                return Err(LegalizationError::Internal(
                    "stack dictionary has no cleanup plan".into(),
                ));
            }
            if output.frame_plans[owner].is_none() {
                output.frame_plans[owner] = Some(BackendFramePlan::new());
            }
            output.frame_plans[owner]
                .as_mut()
                .expect("frame plan exists")
                .dictionary_slots[slot] =
                Some(crate::compiler::dictionary::StackDictionarySlotLayout {
                    schema,
                    size: layout.size,
                    alignment: layout.alignment,
                    cleanup,
                });
        }
    }
    Ok(())
}

struct FunctionMaps {
    blocks: SecondaryMap<BlockId, Option<BackendBlockId>>,
    instructions: SecondaryMap<InstId, Option<BackendInstId>>,
    values: SecondaryMap<ValueId, Option<BackendValueId>>,
}

fn lower_function(
    module: &LirModule,
    function_id: LirFunctionId,
    source: &crate::lir::function::LirFunction,
    declarations: &BackendLegalLirModule,
    static_environment: StaticEnvironmentId,
) -> Result<(BackendLegalFunction, BackendFunctionOriginMap), LegalizationError> {
    let mut output = BackendLegalFunction::new_from(
        source,
        module.representations.builtins.function_ref,
        module.representations.builtins.managed_environment,
        &declarations.representations,
        &declarations.selected_target,
    )?;
    let mut maps = FunctionMaps {
        blocks: SecondaryMap::new(),
        instructions: SecondaryMap::new(),
        values: SecondaryMap::new(),
    };
    let mut origin = BackendFunctionOriginMap {
        logical_function: function_id,
        backend_function: function_id,
        blocks: SecondaryMap::new(),
        instructions: SecondaryMap::new(),
        values: SecondaryMap::new(),
        terminals: SecondaryMap::new(),
    };
    for (old_block, _) in source.blocks.iter() {
        let backend_block = output.blocks.push(BackendBlock::new());
        maps.blocks[old_block] = Some(backend_block);
        origin.blocks[old_block] = Some(backend_block);
    }
    for (old_block, block) in source.blocks.iter() {
        let new_block = maps.blocks[old_block].expect("all blocks are declared");
        output.blocks[new_block].origin = match block.origin {
            BlockOrigin::Semantic => crate::lir::backend_legal::BackendBlockOrigin::Semantic,
            BlockOrigin::OwnershipTrampoline {
                original_edge,
                destination,
            } => crate::lir::backend_legal::BackendBlockOrigin::OwnershipTrampoline {
                original_source: maps.blocks[original_edge.source]
                    .expect("trampoline source block is declared"),
                successor_ordinal: original_edge.successor_ordinal,
                destination: maps.blocks[destination]
                    .expect("trampoline destination block is declared"),
            },
            BlockOrigin::CleanupPad { plan } => {
                crate::lir::backend_legal::BackendBlockOrigin::CleanupPad { plan }
            }
        };
    }
    output.entry_block = source.entry_block.and_then(|entry| maps.blocks[entry]);

    for (old_block, block) in source.blocks.iter() {
        let new_block = maps.blocks[old_block].expect("all blocks are declared");
        for (index, old_value) in block.params.iter().copied().enumerate() {
            let role = (source.entry_block == Some(old_block))
                .then(|| {
                    source
                        .abi_signature
                        .params
                        .get(index)
                        .map(|parameter| &parameter.role)
                })
                .flatten();
            let value = append_parameter(module, &mut output, new_block, source, old_value, role)?;
            maps.values[old_value] = Some(value);
        }
    }

    // Parameters and block IDs are already declared. Instruction results must
    // instead follow CFG dominance, which is independent of arena numbering.
    for old_block in storage_block_order(source)? {
        let block = &source.blocks[old_block];
        let new_block = maps.blocks[old_block].expect("all blocks are declared");
        for old_instruction in block.instructions.iter().copied() {
            let emitted_start = output.blocks[new_block].instructions.len();
            translate_instruction(
                module,
                function_id,
                source,
                old_instruction,
                &mut output,
                new_block,
                &mut maps,
                declarations,
                static_environment,
            )?;
            let emitted = output.blocks[new_block].instructions[emitted_start..]
                .to_vec()
                .into_boxed_slice();
            let recoverable_instruction = match &source.instructions[old_instruction].operation {
                // Environment construction expands to raw storage, stores,
                // publication, and callable assembly. Any recoverable storage
                // failure is at the first emitted storage operation, never at
                // the final assembly instruction retained by the legacy map.
                Instruction::MakeEnvironment { .. } => emitted.first().copied(),
                _ => maps.instructions[old_instruction],
            };
            origin.instructions[old_instruction] = Some(BackendInstructionExpansion {
                emitted,
                recoverable_instruction,
            });
        }
        output.blocks[new_block].terminator = block
            .terminator
            .as_ref()
            .map(|terminator| translate_terminator(&terminator.operation, &maps))
            .transpose()?;
        if block.terminator.is_some() {
            origin.terminals[old_block] = Some(BackendTerminalOrigin {
                logical_block: old_block,
                backend_block: new_block,
            });
        }
    }
    materialize_declared_edge_plans(source, &maps, &mut output)?;
    if source.instructions.values().any(|i| matches!(i.operation, Instruction::P0S2 { .. })) {
        for (source_value, backend_value) in maps.values.iter() {
            if let Some(value)=backend_value {
                output.retain_p0_s1_source_value(source_value,*value)
                    .map_err(|e| LegalizationError::Internal(e.to_string()))?;
            }
        }
    }
    origin.values = maps.values.clone();
    Ok((output, origin))
}

// Reverse postorder places every strict dominator before its uses, including
// in loops. Keep the validator's all-blocks-reachable policy: do not silently
// discard an unreachable arena member. Traversal is iterative to bound stack use.
fn storage_block_order(
    source: &crate::lir::function::LirFunction,
) -> Result<Vec<BlockId>, LegalizationError> {
    let entry = source.entry_block.ok_or_else(|| {
        LegalizationError::Internal("validated function has no entry block".into())
    })?;
    let mut discovered = HashSet::new();
    let mut postorder = Vec::new();
    let mut stack = vec![(entry, false)];
    while let Some((block_id, completed)) = stack.pop() {
        if completed {
            postorder.push(block_id);
            continue;
        }
        if !discovered.insert(block_id) {
            continue;
        }
        let block = source.blocks.get(block_id).ok_or_else(|| {
            LegalizationError::Internal("validated CFG names a missing block".into())
        })?;
        let terminator = block.terminator.as_ref().ok_or_else(|| {
            LegalizationError::Internal("validated block has no terminator".into())
        })?;
        stack.push((block_id, true));
        match &terminator.operation {
            Terminator::Jump { target, .. } => stack.push((*target, false)),
            Terminator::Branch {
                then_target,
                else_target,
                ..
            } => {
                stack.push((*else_target, false));
                stack.push((*then_target, false));
            }
            Terminator::Switch {
                arms,
                default_target,
                ..
            } => {
                stack.push((*default_target, false));
                for arm in arms.iter().rev() {
                    stack.push((arm.target, false));
                }
            }
            Terminator::Return { .. }
            | Terminator::AbortInvalidSumTag { .. }
            | Terminator::Trap { .. }
            | Terminator::Unreachable => {}
        }
    }
    if postorder.len() != source.blocks.len() {
        return Err(LegalizationError::Internal(
            "validated function contains an unreachable block".into(),
        ));
    }
    postorder.reverse();
    Ok(postorder)
}

fn materialize_declared_edge_plans(
    source: &crate::lir::function::LirFunction,
    maps: &FunctionMaps,
    output: &mut BackendLegalFunction,
) -> Result<(), LegalizationError> {
    use crate::lir::provenance::EdgeOwnershipAction;

    for plan in &source.ownership_provenance.edge_plans {
        let original_source = maps.blocks[plan.edge.source].ok_or_else(|| {
            LegalizationError::Internal("edge plan source block was not lowered".into())
        })?;
        let destination = maps.blocks[plan.destination].ok_or_else(|| {
            LegalizationError::Internal("edge plan destination block was not lowered".into())
        })?;
        let trampoline = output.blocks.iter().find_map(|(block, data)| {
            matches!(
                data.origin,
                crate::lir::backend_legal::BackendBlockOrigin::OwnershipTrampoline {
                    original_source: source,
                    successor_ordinal,
                    destination: target,
                } if source == original_source
                    && successor_ordinal == plan.edge.successor_ordinal
                    && target == destination
            )
            .then_some(block)
        });
        let actions = plan
            .actions
            .iter()
            .map(|action| match *action {
                EdgeOwnershipAction::PromoteBorrowToOwned {
                    source_bundle,
                    source_atom,
                    source_region,
                    result_atom,
                    destination_parameter,
                } => {
                    let source_value = source.ownership_provenance.bundles[source_bundle]
                        .values
                        .get(usize::from(destination_parameter))
                        .and_then(|value| maps.values[*value])
                        .ok_or_else(|| {
                            LegalizationError::Internal(
                                "edge promotion source component was not lowered".into(),
                            )
                        })?;
                    let trampoline = trampoline.ok_or_else(|| {
                        LegalizationError::Internal(
                            "edge promotion has no generated ownership trampoline".into(),
                        )
                    })?;
                    let retained_values = output.blocks[trampoline]
                        .instructions
                        .iter()
                        .flat_map(|instruction| output.instructions[*instruction].results.iter())
                        .copied()
                        .filter(|value| {
                            output.values[*value].ownership_atom.expand() == Some(result_atom)
                                && source.ownership_provenance.atoms[result_atom]
                                    .representation
                                    .is_some_and(|representation| {
                                        output.values[*value].representation == representation
                                    })
                        })
                        .collect::<Vec<_>>();
                    let [retained_value] = retained_values.as_slice() else {
                        return Err(LegalizationError::Internal(
                            "edge promotion must materialize exactly one retained value".into(),
                        ));
                    };
                    Ok(
                        crate::lir::backend_legal::BackendDeclaredEdgeAction::PromoteBorrowToOwned {
                            source_value,
                            source_atom,
                            source_region,
                            retained_value: *retained_value,
                            result_atom,
                            destination_parameter,
                        },
                    )
                }
                EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom,
                    result_phi,
                    destination_parameter,
                } => Ok(
                    crate::lir::backend_legal::BackendDeclaredEdgeAction::MoveOwnedIntoPhi {
                        source_atom,
                        result_phi,
                        destination_parameter,
                    },
                ),
            })
            .collect::<Result<Vec<_>, LegalizationError>>()?;
        output
            .declared_edge_plans
            .push(crate::lir::backend_legal::BackendDeclaredEdgePlan {
                original_source,
                successor_ordinal: plan.edge.successor_ordinal,
                trampoline,
                destination,
                actions: actions.into_boxed_slice(),
            });
    }
    output.declared_edge_plans.sort_by_key(|plan| {
        (
            plan.original_source.as_u32(),
            plan.successor_ordinal,
            plan.destination.as_u32(),
        )
    });
    Ok(())
}

pub fn refresh_backend_provenance(
    module: &mut BackendLegalLirModule,
) -> Result<(), LegalizationError> {
    let function_parameters = module
        .functions
        .iter()
        .map(|(expected, function)| (expected, function.physical_abi.params.clone()))
        .fold(PrimaryMap::new(), |mut parameters, (expected, data)| {
            let actual = parameters.push(data);
            debug_assert_eq!(actual, expected);
            parameters
        });
    let indirect_abis = module.physical_abi_signatures.clone();
    for (_, function) in module.functions.iter_mut() {
        function.provenance_dataflow = Default::default();
        function.entry_ownership = Default::default();
        if !matches!(
            function.origin,
            FunctionOrigin::DropGlue { .. } | FunctionOrigin::SumDropGlue { .. }
        ) {
            if let Err(error) =
                finalize_backend_provenance(function, &function_parameters, &indirect_abis)
            {
                return Err(LegalizationError::Internal(format!(
                    "function %{}: {error}",
                    function.name
                )));
            }
        }
    }
    Ok(())
}

fn finalize_backend_provenance(
    function: &mut BackendLegalFunction,
    function_parameters: &PrimaryMap<
        LirFunctionId,
        Vec<crate::lir::backend_legal::BackendAbiParameter>,
    >,
    indirect_abis: &PrimaryMap<AbiSignatureId, crate::lir::backend_legal::BackendAbiSignature>,
) -> Result<(), LegalizationError> {
    let Some(entry) = function.entry_block else {
        return Ok(());
    };

    let mut entry_frame = BackendOwnershipFrame::default();
    for value in function.blocks[entry].params.iter().copied() {
        register_owned_value(function, &mut entry_frame, value)?;
    }
    let mut entry_parameters = Vec::new();
    for (parameter_index, (&value, parameter)) in function.blocks[entry]
        .params
        .iter()
        .zip(function.physical_abi.params.iter())
        .enumerate()
    {
        if parameter.ownership != crate::lir::types::ParameterOwnership::Consumed {
            continue;
        }
        let Some(atom) = function.values[value].ownership_atom.expand() else {
            continue;
        };
        let component = match function.values[value].kind {
            crate::lir::backend_legal::BackendValueKind::Callable { .. } => 1,
            crate::lir::backend_legal::BackendValueKind::PublishedEnvironment { .. } => 0,
            _ => continue,
        };
        entry_parameters.push(crate::lir::backend_legal::EntryOwnershipBinding {
            parameter: u16::try_from(parameter_index).map_err(|_| {
                LegalizationError::Internal("entry parameter ordinal exceeds u16".into())
            })?,
            component,
            atom,
            convention: parameter.ownership,
            value,
        });
    }
    let initial_cleanup = cleanup_binding_for_frame(function, &entry_frame);
    function.entry_ownership = crate::lir::backend_legal::FunctionEntryOwnershipPlan {
        parameters: entry_parameters.into_boxed_slice(),
        initial_cleanup,
    };
    let entry_frame_id = push_backend_frame(function, entry_frame);
    function.provenance_dataflow.block_entries[entry] = Some(entry_frame_id);

    let mut worklist = VecDeque::from([entry]);
    while let Some(block_id) = worklist.pop_front() {
        let entry_id = function.provenance_dataflow.block_entries[block_id].ok_or_else(|| {
            LegalizationError::OwnershipDataflowMismatch {
                block: block_id,
                detail: "reachable block has no entry ownership frame".into(),
            }
        })?;
        let mut frame = function.provenance_dataflow.frames[entry_id].clone();
        let instruction_ids = function.blocks[block_id].instructions.clone();

        for instruction_id in instruction_ids {
            let operation = function.instructions[instruction_id].operation.clone();
            transfer_consumed_backend_call_arguments(
                function_parameters,
                indirect_abis,
                function,
                &operation,
                &mut frame,
            )?;

            if backend_instruction_can_fail_for_report(&operation) {
                function.provenance_dataflow.instruction_cleanup[instruction_id] =
                    cleanup_binding_for_frame(function, &frame);
            }

            match operation {
                BackendInstruction::P0S2 { operation: crate::lir::types::P0S2Operation::Write, operands } => {
                    let owner=operands.first().copied().ok_or_else(|| LegalizationError::Internal("native S2 WRITE owner absent".into()))?;
                    consume_backend_value(function,&mut frame,owner)?;
                }
                BackendInstruction::P0S1 {
                    operation:
                        crate::lir::types::P0S1Operation::Drop
                        | crate::lir::types::P0S1Operation::Transfer,
                    input: value,
                }
                | BackendInstruction::P0Project {
                    owner: Some(value), ..
                } => {
                    consume_backend_value(function, &mut frame, value)?;
                }
                BackendInstruction::StoreOwnedCapture { value, .. }
                | BackendInstruction::Release { value } => {
                    consume_backend_value(function, &mut frame, value)?;
                }
                BackendInstruction::StoreDictionaryMethod {
                    environment,
                    ownership:
                        crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Owned,
                    ..
                } => {
                    consume_backend_value(function, &mut frame, environment)?;
                }
                BackendInstruction::ConsumeAggregate { consumed_atoms, .. } => {
                    for atom in consumed_atoms.iter().copied() {
                        consume_backend_atom(function, &mut frame, atom)?;
                    }
                }
                BackendInstruction::ConstructSum { payload, .. } => {
                    for value in payload {
                        if matches!(
                            function.values[value].ownership,
                            ValueOwnership::Owned { .. }
                        ) {
                            consume_backend_value(function, &mut frame, value)?;
                        }
                    }
                }
                BackendInstruction::ConsumeSumVariant { parent_atom, .. } => {
                    consume_backend_atom(function, &mut frame, parent_atom)?;
                }
                _ => {}
            }

            let results = function.instructions[instruction_id].results.clone();
            for result in results {
                register_owned_value(function, &mut frame, result)?;
            }
        }

        let exit_id = push_backend_frame(function, frame.clone());
        function.provenance_dataflow.block_exits[block_id] = Some(exit_id);
        let terminator = function.blocks[block_id]
            .terminator
            .clone()
            .ok_or_else(|| LegalizationError::OwnershipDataflowMismatch {
                block: block_id,
                detail: "block has no terminator".into(),
            })?;

        if matches!(
            terminator,
            BackendTerminator::Trap { .. } | BackendTerminator::Unreachable
        ) {
            function.provenance_dataflow.terminator_cleanup[block_id] =
                cleanup_binding_for_frame(function, &frame);
        }

        for (successor_ordinal, (successor, arguments)) in
            backend_successor_edges(&terminator).into_iter().enumerate()
        {
            let (edge_frame, actions) =
                normalize_backend_edge(function, block_id, successor, arguments, &frame)?;
            let edge_id = push_backend_frame(function, edge_frame.clone());
            function.provenance_dataflow.edge_plans.push(
                crate::lir::backend_legal::BackendProvenanceEdgePlan {
                    predecessor: block_id,
                    successor_ordinal: successor_ordinal as u16,
                    successor,
                    actions: actions.into_boxed_slice(),
                    outgoing_frame: edge_id,
                },
            );

            match function.provenance_dataflow.block_entries[successor] {
                None => {
                    let entry_id = push_backend_frame(function, edge_frame);
                    function.provenance_dataflow.block_entries[successor] = Some(entry_id);
                    worklist.push_back(successor);
                }
                Some(existing) => {
                    let expected = &function.provenance_dataflow.frames[existing];
                    if expected != &edge_frame {
                        return Err(LegalizationError::OwnershipDataflowMismatch {
                            block: successor,
                            detail: format!(
                                "incoming frame from {:?} is {:?}, expected {:?}",
                                block_id, edge_frame.active, expected.active
                            ),
                        });
                    }
                }
            }
        }
    }
    function
        .provenance_dataflow
        .edge_plans
        .sort_by_key(|plan| (plan.predecessor.as_u32(), plan.successor_ordinal));
    Ok(())
}

fn push_backend_frame(
    function: &mut BackendLegalFunction,
    frame: BackendOwnershipFrame,
) -> OwnershipFrameId {
    function.provenance_dataflow.frames.push(frame)
}

fn register_owned_value(
    function: &BackendLegalFunction,
    frame: &mut BackendOwnershipFrame,
    value: BackendValueId,
) -> Result<(), LegalizationError> {
    if !matches!(
        function.values[value].ownership,
        ValueOwnership::Owned { .. }
    ) {
        return Ok(());
    }
    let atom = function.values[value]
        .ownership_atom
        .expand()
        .ok_or_else(|| {
            let operation = match function.values[value].definition {
                BackendValueDefinition::InstructionResult { instruction, .. } => {
                    Some(&function.instructions[instruction].operation)
                }
                BackendValueDefinition::BlockParameter { .. } => None,
            };
            LegalizationError::Internal(format!(
                "owned backend value {:?} has no ownership atom: kind={:?}, definition={:?}, operation={:?}",
                value,
                function.values[value].kind,
                function.values[value].definition,
                operation
            ))
        })?;
    if let Some(binding) = frame.active.iter_mut().find(|binding| binding.atom == atom) {
        binding.value = value;
    } else {
        frame.active.push(BackendOwnershipBinding { atom, value });
    }
    Ok(())
}

fn consume_backend_value(
    function: &BackendLegalFunction,
    frame: &mut BackendOwnershipFrame,
    value: BackendValueId,
) -> Result<(), LegalizationError> {
    let Some(atom) = function.values[value].ownership_atom.expand() else {
        return Ok(());
    };
    if let Some(position) = frame
        .active
        .iter()
        .rposition(|binding| binding.atom == atom)
    {
        frame.active.remove(position);
    }
    Ok(())
}

fn consume_backend_atom(
    function: &BackendLegalFunction,
    frame: &mut BackendOwnershipFrame,
    atom: OwnershipAtomId,
) -> Result<(), LegalizationError> {
    let position = frame
        .active
        .iter()
        .rposition(|binding| binding.atom == atom)
        .ok_or_else(|| {
            LegalizationError::Internal(format!(
                "aggregate destructure consumes inactive ownership atom {atom:?} in function %{}",
                function.name
            ))
        })?;
    frame.active.remove(position);
    Ok(())
}

fn transfer_consumed_backend_call_arguments(
    function_parameters: &PrimaryMap<
        LirFunctionId,
        Vec<crate::lir::backend_legal::BackendAbiParameter>,
    >,
    indirect_abis: &PrimaryMap<AbiSignatureId, crate::lir::backend_legal::BackendAbiSignature>,
    function: &BackendLegalFunction,
    operation: &BackendInstruction,
    frame: &mut BackendOwnershipFrame,
) -> Result<(), LegalizationError> {
    let (arguments, parameters) = match operation {
        BackendInstruction::CallStatic {
            function: callee,
            args,
        } => (args.as_slice(), function_parameters[*callee].as_slice()),
        BackendInstruction::CallIndirect {
            signature,
            arguments,
            ..
        } => (
            arguments.as_slice(),
            indirect_abis[*signature].params.as_slice(),
        ),
        _ => return Ok(()),
    };
    for (argument, parameter) in arguments.iter().zip(parameters) {
        if parameter.ownership == crate::lir::types::ParameterOwnership::Consumed {
            consume_backend_value(function, frame, *argument)?;
        }
    }
    Ok(())
}

pub(crate) fn backend_instruction_can_fail_for_report(operation: &BackendInstruction) -> bool {
    backend_instruction_status_slice(operation).is_some()
}

fn cleanup_binding_for_frame(
    function: &mut BackendLegalFunction,
    frame: &BackendOwnershipFrame,
) -> Option<CleanupBinding> {
    if frame.active.is_empty() {
        return None;
    }
    let actions = vec![BackendCleanupAction::ReleaseOwnedEnvironment; frame.active.len()];
    let plan = function
        .provenance_dataflow
        .cleanup_plans
        .iter()
        .find_map(|(id, plan)| (plan.actions.as_ref() == actions.as_slice()).then_some(id))
        .unwrap_or_else(|| {
            function
                .provenance_dataflow
                .cleanup_plans
                .push(BackendCleanupPlan {
                    actions: actions.into_boxed_slice(),
                })
        });
    Some(CleanupBinding {
        plan,
        operands: frame
            .active
            .iter()
            .rev()
            .map(|binding| binding.value)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    })
}

fn backend_successor_edges(
    terminator: &BackendTerminator,
) -> Vec<(BackendBlockId, &[BackendValueId])> {
    match terminator {
        BackendTerminator::Jump { target, args } => vec![(*target, args.as_slice())],
        BackendTerminator::Branch {
            then_target,
            then_args,
            else_target,
            else_args,
            ..
        } => vec![
            (*then_target, then_args.as_slice()),
            (*else_target, else_args.as_slice()),
        ],
        BackendTerminator::Switch {
            arms,
            default_target,
            default_args,
            ..
        } => arms
            .iter()
            .map(|arm| (arm.target, arm.args.as_slice()))
            .chain(std::iter::once((*default_target, default_args.as_slice())))
            .collect(),
        BackendTerminator::Return { .. }
        | BackendTerminator::AbortInvalidSumTag { .. }
        | BackendTerminator::Trap { .. }
        | BackendTerminator::Unreachable => Vec::new(),
    }
}

fn normalize_backend_edge(
    function: &BackendLegalFunction,
    predecessor: BackendBlockId,
    successor: BackendBlockId,
    arguments: &[BackendValueId],
    source: &BackendOwnershipFrame,
) -> Result<
    (
        BackendOwnershipFrame,
        Vec<crate::lir::backend_legal::BackendEdgeOwnershipAction>,
    ),
    LegalizationError,
> {
    let parameters = &function.blocks[successor].params;
    if arguments.len() != parameters.len() {
        return Err(LegalizationError::OwnershipDataflowMismatch {
            block: successor,
            detail: format!(
                "edge from {:?} has {} arguments for {} parameters",
                predecessor,
                arguments.len(),
                parameters.len()
            ),
        });
    }
    // Resolve every source position against the immutable incoming frame.
    // Forwarding renames a binding; it is not a new acquisition. Deferring
    // compaction also prevents earlier arguments from shifting later positions.
    let mut active = source.active.iter().copied().map(Some).collect::<Vec<_>>();
    let mut actions = Vec::new();
    for (&argument, &parameter) in arguments.iter().zip(parameters) {
        let source_atom = function.values[argument].ownership_atom.expand();
        let target_atom = function.values[parameter].ownership_atom.expand();
        let position = source_atom.and_then(|atom| {
            source
                .active
                .iter()
                .rposition(|binding| binding.atom == atom)
        });
        if let Some(position) = position {
            active[position] = None;
        }
        if matches!(
            function.values[parameter].ownership,
            ValueOwnership::Owned { .. }
        ) {
            let target_atom = target_atom.ok_or_else(|| {
                LegalizationError::Internal(format!(
                    "owned block parameter {:?} has no ownership atom",
                    parameter
                ))
            })?;
            if let Some(source_atom) = source_atom
                && source_atom != target_atom
            {
                actions.push(
                    crate::lir::backend_legal::BackendEdgeOwnershipAction::MoveIntoPhi {
                        source: source_atom,
                        result: target_atom,
                    },
                );
            }
            let binding = BackendOwnershipBinding {
                atom: target_atom,
                value: parameter,
            };
            if let Some(position) = position {
                active[position] = Some(binding);
            } else if !active
                .iter()
                .flatten()
                .any(|binding| binding.atom == target_atom)
            {
                active.push(Some(binding));
            }
        }
    }
    let result = BackendOwnershipFrame {
        active: active.into_iter().flatten().collect(),
    };
    Ok((result, actions))
}

fn append_parameter(
    module: &LirModule,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    source: &crate::lir::function::LirFunction,
    old_value: ValueId,
    role: Option<&AbiParameterRole>,
) -> Result<BackendValueId, LegalizationError> {
    let index = output.blocks[block].params.len() as u16;
    let data = &source.values[old_value];
    let kind = value_kind(module, source, old_value, role)?;
    let value = output.values.push(BackendValueData {
        representation: data.representation,
        kind,
        ownership: data.ownership,
        ownership_atom: data.ownership_atom,
        definition: BackendValueDefinition::BlockParameter { block, index },
        provenance: data.provenance.clone(),
    });
    output.blocks[block].params.push(value);
    Ok(value)
}

fn append_instruction(
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    operation: BackendInstruction,
    results: &[(
        crate::compiler::lowering_plan::RepresentationId,
        BackendValueKind,
    )],
    provenance: crate::pcg::arena::SourceAnchor,
) -> SmallVec<[BackendValueId; 2]> {
    let instruction = output.instructions.push(BackendInstructionData {
        operation,
        results: SmallVec::new(),
        provenance: provenance.clone(),
    });
    let values = results
        .iter()
        .enumerate()
        .map(|(index, (representation, kind))| {
            output.values.push(BackendValueData {
                representation: *representation,
                kind: *kind,
                ownership: ValueOwnership::Trivial,
                ownership_atom: Default::default(),
                definition: BackendValueDefinition::InstructionResult {
                    instruction,
                    index: index as u16,
                },
                provenance: provenance.clone(),
            })
        })
        .collect::<SmallVec<_>>();
    output.instructions[instruction].results = values.clone();
    output.blocks[block].instructions.push(instruction);
    values
}

#[allow(clippy::too_many_arguments)]
fn translate_instruction(
    module: &LirModule,
    function_id: LirFunctionId,
    source: &crate::lir::function::LirFunction,
    old_instruction: InstId,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    maps: &mut FunctionMaps,
    declarations: &BackendLegalLirModule,
    static_environment: StaticEnvironmentId,
) -> Result<(), LegalizationError> {
    let data = &source.instructions[old_instruction];
    let p = data.provenance.clone();
    let get = |value: ValueId, maps: &FunctionMaps| {
        maps.values[value].ok_or(LegalizationError::MissingValue(value))
    };
    let direct = |operation: BackendInstruction,
                  output: &mut BackendLegalFunction,
                  maps: &mut FunctionMaps|
     -> Result<(), LegalizationError> {
        let specs = data
            .results
            .iter()
            .map(|value| {
                Ok((
                    source.values[*value].representation,
                    value_kind(module, source, *value, None)?,
                ))
            })
            .collect::<Result<Vec<_>, LegalizationError>>()?;
        let results = append_instruction(output, block, operation, &specs, p.clone());
        map_results(source, data, &results, output, maps)?;
        Ok(())
    };

    match &data.operation {
        Instruction::P0S2 { operation, operands } => direct(
            BackendInstruction::P0S2 { operation: *operation,
                operands: operands.iter().map(|v| get(*v,maps))
                    .collect::<Result<SmallVec<[_;4]>,_>>()? }, output, maps,
        )?,
        Instruction::P0S1 { operation, input } => direct(
            BackendInstruction::P0S1 {
                operation: *operation,
                input: get(*input, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::P0Project {
            source: bundle,
            schema,
            primitive,
            field,
            values,
            owner,
        } => {
            let witness = source
                .ownership_provenance
                .bundles
                .get(*bundle)
                .ok_or_else(|| {
                    LegalizationError::Internal("P0-S1 complete source bundle missing".into())
                })?;
            let whole_values = witness
                .values
                .iter()
                .map(|v| get(*v, maps))
                .collect::<Result<SmallVec<[_; 4]>, _>>()?;
            for (&source_value, &backend_value) in witness.values.iter().zip(&whole_values) {
                output
                    .retain_p0_s1_source_value(source_value, backend_value)
                    .map_err(|e| LegalizationError::Internal(e.to_string()))?;
            }
            direct(
                BackendInstruction::P0Project {
                    source: *bundle,
                    schema: *schema,
                    primitive: *primitive,
                    field: *field,
                    whole_values,
                    values: values
                        .iter()
                        .map(|v| get(*v, maps))
                        .collect::<Result<SmallVec<_>, _>>()?,
                    owner: owner.map(|v| get(v, maps)).transpose()?,
                },
                output,
                maps,
            )?;
        }
        Instruction::Poison { ty, reason } => direct(
            BackendInstruction::Poison {
                ty: *ty,
                reason: *reason,
            },
            output,
            maps,
        )?,
        Instruction::ConstructSum {
            layout,
            variant,
            payload,
        } => direct(
            BackendInstruction::ConstructSum {
                layout: *layout,
                variant: *variant,
                payload: payload
                    .iter()
                    .map(|value| get(*value, maps))
                    .collect::<Result<SmallVec<_>, _>>()?,
            },
            output,
            maps,
        )?,
        Instruction::IConst { value } => {
            direct(BackendInstruction::IConst { value: *value }, output, maps)?
        }
        Instruction::IAddChecked { lhs, rhs } => direct(
            BackendInstruction::IAddChecked {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IAddWrapping { lhs, rhs } => direct(
            BackendInstruction::IAddWrapping {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IAddSaturating { lhs, rhs } => direct(
            BackendInstruction::IAddSaturating {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::ISubChecked { lhs, rhs } => direct(
            BackendInstruction::ISubChecked {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::ISubWrapping { lhs, rhs } => direct(
            BackendInstruction::ISubWrapping {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::ISubSaturating { lhs, rhs } => direct(
            BackendInstruction::ISubSaturating {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IMulChecked { lhs, rhs } => direct(
            BackendInstruction::IMulChecked {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IMulWrapping { lhs, rhs } => direct(
            BackendInstruction::IMulWrapping {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IMulSaturating { lhs, rhs } => direct(
            BackendInstruction::IMulSaturating {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::INegChecked { value } => direct(
            BackendInstruction::INegChecked {
                value: get(*value, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::INegWrapping { value } => direct(
            BackendInstruction::INegWrapping {
                value: get(*value, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::INegSaturating { value } => direct(
            BackendInstruction::INegSaturating {
                value: get(*value, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IDivChecked { lhs, rhs } => direct(
            BackendInstruction::IDivChecked {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IModChecked { lhs, rhs } => direct(
            BackendInstruction::IModChecked {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IShiftLeftChecked { value, count } => direct(
            BackendInstruction::IShiftLeftChecked {
                value: get(*value, maps)?,
                count: get(*count, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IShiftRightChecked { value, count } => direct(
            BackendInstruction::IShiftRightChecked {
                value: get(*value, maps)?,
                count: get(*count, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::ICmp { cond, lhs, rhs } => direct(
            BackendInstruction::ICmp {
                cond: cond.clone(),
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::Load {
            address,
            offset,
            ty,
        } => direct(
            BackendInstruction::Load {
                address: get(*address, maps)?,
                offset: *offset,
                ty: *ty,
            },
            output,
            maps,
        )?,
        Instruction::Store {
            address,
            offset,
            value,
        } => direct(
            BackendInstruction::Store {
                address: get(*address, maps)?,
                offset: *offset,
                value: get(*value, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::FunctionRef { function } => direct(
            BackendInstruction::FunctionRef {
                function: *function,
            },
            output,
            maps,
        )?,
        Instruction::StaticDictionaryRef { dictionary } => {
            let static_dictionary = module
                .static_dictionaries
                .entries
                .get(*dictionary)
                .ok_or_else(|| {
                    LegalizationError::Internal("static dictionary reference is undeclared".into())
                })?;
            let result_representation = source.values[data.results[0]].representation;
            require_dictionary_representation(
                module,
                result_representation,
                static_dictionary.layout,
                "static dictionary reference",
            )?;
            direct(
                BackendInstruction::StaticDictionaryRef {
                    dictionary: *dictionary,
                },
                output,
                maps,
            )?;
        }
        Instruction::LoadDictionaryMethod {
            dictionary,
            schema,
            method,
            guarantee,
        } => {
            let dictionary_representation = source.values[*dictionary].representation;
            require_dictionary_representation(
                module,
                dictionary_representation,
                *schema,
                "dictionary method load",
            )?;
            let layout = module.dictionary_layouts.get(*schema).ok_or_else(|| {
                LegalizationError::Internal(format!(
                    "missing dictionary layout {}",
                    schema.as_u32()
                ))
            })?;
            let mapping = layout
                .methods
                .iter()
                .find(|mapping| mapping.logical_ordinal == *method)
                .ok_or_else(|| {
                    LegalizationError::Internal(format!(
                        "dictionary method {} is absent from schema {}",
                        method,
                        schema.as_u32()
                    ))
                })?;
            direct(
                BackendInstruction::LoadDictionaryMethod {
                    dictionary: get(*dictionary, maps)?,
                    schema: *schema,
                    method: *method,
                    function_offset: mapping.function_offset,
                    environment_offset: mapping.environment_offset,
                    load_policy: guarantee.load_policy(),
                },
                output,
                maps,
            )?;
        }
        Instruction::BeginStackDictionary { slot, schema, .. } => {
            let representation = source.values[data.results[0]].representation;
            require_dictionary_representation(
                module,
                representation,
                *schema,
                "raw stack dictionary",
            )?;
            let results = append_instruction(
                output,
                block,
                BackendInstruction::BeginStackDictionary {
                    slot: *slot,
                    schema: *schema,
                },
                &[(
                    representation,
                    BackendValueKind::RawStackDictionary {
                        slot: *slot,
                        schema: *schema,
                    },
                )],
                p.clone(),
            );
            map_results(source, data, &results, output, maps)?;
        }
        Instruction::AllocateHeapDictionary { schema, cleanup } => {
            let representation = source.values[data.results[0]].representation;
            require_dictionary_representation(
                module,
                representation,
                *schema,
                "raw heap dictionary",
            )?;
            let plan = module
                .dictionary_cleanup_plans
                .entries
                .get(*cleanup)
                .ok_or_else(|| {
                    LegalizationError::Internal("heap dictionary cleanup plan is missing".into())
                })?;
            let key = crate::compiler::dictionary::DictionaryDescriptorKey {
                schema: *schema,
                owned_method_environments: plan
                    .actions
                    .iter()
                    .filter_map(|action| match action {
                        crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { method, .. } => Some(*method),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                owned_value_fields: plan
                    .actions
                    .iter()
                    .filter_map(|action| match action {
                        crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField { field, .. } => Some(*field),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            };
            let descriptor = declarations
                .dictionary_descriptors
                .get(&key)
                .copied()
                .ok_or_else(|| {
                    LegalizationError::Internal(
                        "heap dictionary has no descriptor/drop glue".into(),
                    )
                })?;
            let results = append_instruction(
                output,
                block,
                BackendInstruction::AllocateHeapDictionary {
                    descriptor,
                    schema: *schema,
                },
                &[(
                    representation,
                    BackendValueKind::RawHeapDictionary {
                        descriptor,
                        schema: *schema,
                    },
                )],
                p.clone(),
            );
            map_results(source, data, &results, output, maps)?;
        }
        Instruction::StoreDictionaryMethod {
            raw,
            method,
            function,
            environment,
            ownership,
        } => {
            let raw_value = get(*raw, maps)?;
            let schema = match output.values[raw_value].kind {
                BackendValueKind::RawStackDictionary { schema, .. }
                | BackendValueKind::RawHeapDictionary { schema, .. } => schema,
                _ => {
                    return Err(LegalizationError::Internal(
                        "dictionary store requires a raw dictionary".into(),
                    ));
                }
            };
            let layout = module.dictionary_layouts.get(schema).ok_or_else(|| {
                LegalizationError::Internal("dictionary store has no layout".into())
            })?;
            let mapping = layout
                .methods
                .iter()
                .find(|mapping| mapping.logical_ordinal == *method)
                .ok_or_else(|| {
                    LegalizationError::Internal("dictionary store names an absent method".into())
                })?;
            direct(
                BackendInstruction::StoreDictionaryMethod {
                    raw: raw_value,
                    schema,
                    method: *method,
                    function_offset: mapping.function_offset,
                    environment_offset: mapping.environment_offset,
                    function: get(*function, maps)?,
                    environment: get(*environment, maps)?,
                    ownership: *ownership,
                },
                output,
                maps,
            )?;
        }
        Instruction::PublishStackDictionary { raw, slot } => {
            let raw_value = get(*raw, maps)?;
            let schema = match output.values[raw_value].kind {
                BackendValueKind::RawStackDictionary { schema, .. } => schema,
                _ => {
                    return Err(LegalizationError::Internal(
                        "stack dictionary publication requires a raw stack dictionary".into(),
                    ));
                }
            };
            let representation = source.values[data.results[0]].representation;
            require_dictionary_representation(
                module,
                representation,
                schema,
                "published stack dictionary",
            )?;
            let results = append_instruction(
                output,
                block,
                BackendInstruction::PublishStackDictionary {
                    raw: raw_value,
                    slot: *slot,
                },
                &[(
                    representation,
                    BackendValueKind::PublishedDictionary {
                        storage: crate::compiler::dictionary::DictionaryStorage::StackCandidate,
                        slot: Some(*slot),
                        schema,
                    },
                )],
                p.clone(),
            );
            map_results(source, data, &results, output, maps)?;
        }
        Instruction::PublishHeapDictionary { raw } => {
            let raw_value = get(*raw, maps)?;
            let (descriptor, schema) = match output.values[raw_value].kind {
                BackendValueKind::RawHeapDictionary { descriptor, schema } => (descriptor, schema),
                _ => {
                    return Err(LegalizationError::Internal(
                        "heap dictionary publication requires a raw heap dictionary".into(),
                    ));
                }
            };
            let representation = source.values[data.results[0]].representation;
            require_dictionary_representation(
                module,
                representation,
                schema,
                "published heap dictionary",
            )?;
            let results = append_instruction(
                output,
                block,
                BackendInstruction::PublishHeapDictionary {
                    raw: raw_value,
                    descriptor,
                },
                &[(
                    representation,
                    BackendValueKind::PublishedDictionary {
                        storage: crate::compiler::dictionary::DictionaryStorage::RcHeap,
                        slot: None,
                        schema,
                    },
                )],
                p.clone(),
            );
            map_results(source, data, &results, output, maps)?;
        }
        Instruction::DestroyStackDictionary {
            dictionary,
            cleanup,
        } => direct(
            BackendInstruction::DestroyStackDictionary {
                dictionary: get(*dictionary, maps)?,
                cleanup: *cleanup,
            },
            output,
            maps,
        )?,
        Instruction::EndStackDictionaryLifetime { slot } => direct(
            BackendInstruction::EndStackDictionaryLifetime { slot: *slot },
            output,
            maps,
        )?,
        Instruction::EndStackEnvironmentLifetime { slot } => direct(
            BackendInstruction::EndStackEnvironment { slot: *slot },
            output,
            maps,
        )?,
        Instruction::CallStatic { function, args } => {
            let abi = &module.functions[*function].abi_signature;
            let args = lower_call_arguments(
                module,
                source,
                output,
                block,
                args,
                &abi.params,
                maps,
                p.clone(),
            )?;
            direct(
                BackendInstruction::CallStatic {
                    function: *function,
                    args,
                },
                output,
                maps,
            )?;
        }
        Instruction::CallIndirect {
            callee,
            signature,
            arguments,
        } => {
            let params = &module.abi_signatures[*signature].params;
            let arguments = lower_call_arguments(
                module,
                source,
                output,
                block,
                arguments,
                params,
                maps,
                p.clone(),
            )?;
            direct(
                BackendInstruction::CallIndirect {
                    callee: get(*callee, maps)?,
                    signature: *signature,
                    arguments,
                },
                output,
                maps,
            )?;
        }
        Instruction::MakeEnvironment { plan, captures } if module.private_p0_s1.is_some() => {
            let private = module.private_p0_s1.as_ref().ok_or_else(|| {
                LegalizationError::Internal("private closure source is absent".into())
            })?;
            let closure = private.closure(*plan).ok_or_else(|| {
                LegalizationError::Internal("private closure construction is absent".into())
            })?;
            if captures.len() != closure.scalar_representations.len() + 1
                || !matches!(
                    source.values[captures[0]].definition,
                    ValueDefinition::InstructionResult { instruction, .. }
                        if matches!(source.instructions[instruction].operation,
                            Instruction::FunctionRef { function } if function == closure.function)
                )
            {
                return Err(LegalizationError::Internal(
                    "private closure code/capture association differs".into(),
                ));
            }
            let representation = source.values[data.results[0]].representation;
            let environment = match closure.storage {
                EnvironmentStorageClass::Static if captures.len() == 1 => append_instruction(
                    output,
                    block,
                    BackendInstruction::ImmortalStaticEnvironment { static_environment },
                    &[(
                        representation,
                        BackendValueKind::PublishedEnvironment {
                            origin: Some(NativeEnvironmentOrigin::ImmortalStatic),
                        },
                    )],
                    p.clone(),
                )[0],
                EnvironmentStorageClass::RcHeap => {
                    if private.copy_only_rc_layout(closure.layout).is_none() {
                        return Err(LegalizationError::Internal(
                            "private native closure is outside the copy-only family".into(),
                        ));
                    }
                    let descriptor =
                        declarations.descriptor_by_layout[closure.layout].ok_or_else(|| {
                            LegalizationError::Internal("private heap descriptor is absent".into())
                        })?;
                    let raw = append_instruction(
                        output,
                        block,
                        BackendInstruction::AllocateEnvironment { descriptor },
                        &[(
                            representation,
                            BackendValueKind::RawHeapEnvironment {
                                descriptor,
                                layout: closure.layout,
                            },
                        )],
                        p.clone(),
                    )[0];
                    let layout = &module.closure_planning.layouts[closure.layout];
                    for (field, capture) in layout.fields.iter().zip(captures.iter().skip(1)) {
                        if field.ownership != FieldOwnership::Trivial
                            || source.values[*capture].representation != field.representation
                        {
                            return Err(LegalizationError::Internal(
                                "private native capture is not its retained trivial scalar".into(),
                            ));
                        }
                        let value = get(*capture, maps)?;
                        append_instruction(
                            output,
                            block,
                            BackendInstruction::StoreTrivialCapture {
                                raw,
                                field: field.capture,
                                offset: field.offset,
                                representation: field.representation,
                                value,
                            },
                            &[],
                            p.clone(),
                        );
                    }
                    append_instruction(
                        output,
                        block,
                        BackendInstruction::PublishHeapEnvironment { raw, descriptor },
                        &[(
                            representation,
                            BackendValueKind::PublishedEnvironment {
                                origin: Some(NativeEnvironmentOrigin::RcHeap),
                            },
                        )],
                        p.clone(),
                    )[0]
                }
                _ => {
                    return Err(LegalizationError::Internal(
                        "private native closure has unsupported storage".into(),
                    ));
                }
            };
            map_results(source, data, &[environment], output, maps)?;
        }
        Instruction::MakeEnvironment { plan, captures } => {
            let plan_data = &module.closure_planning.plans[*plan];
            let code = get(captures[0], maps)?;
            let origin = match plan_data.storage {
                EnvironmentStorageClass::Static => NativeEnvironmentOrigin::ImmortalStatic,
                EnvironmentStorageClass::StackCandidate => {
                    let slot = module
                        .closure_planning
                        .stack_slot(plan_data.owner, plan_data.site)
                        .ok_or_else(|| {
                            LegalizationError::Internal("stack site has no frame slot".into())
                        })?;
                    NativeEnvironmentOrigin::Stack {
                        owner: function_id,
                        slot,
                    }
                }
                EnvironmentStorageClass::RcHeap => NativeEnvironmentOrigin::RcHeap,
                EnvironmentStorageClass::None => {
                    return Err(LegalizationError::Internal(
                        "closure has no environment storage class".into(),
                    ));
                }
            };
            let environment = match plan_data.storage {
                EnvironmentStorageClass::Static => {
                    if captures.len() != 1 {
                        return Err(LegalizationError::Internal(
                            "static environment has material captures".into(),
                        ));
                    }
                    append_instruction(
                        output,
                        block,
                        BackendInstruction::ImmortalStaticEnvironment { static_environment },
                        &[(
                            module.representations.builtins.static_environment,
                            BackendValueKind::PublishedEnvironment {
                                origin: Some(origin),
                            },
                        )],
                        p.clone(),
                    )[0]
                }
                EnvironmentStorageClass::StackCandidate | EnvironmentStorageClass::RcHeap => {
                    let layout = &module.closure_planning.layouts[plan_data.layout];
                    let (raw, publish) = if plan_data.storage
                        == EnvironmentStorageClass::StackCandidate
                    {
                        let slot = module
                            .closure_planning
                            .stack_slot(plan_data.owner, plan_data.site)
                            .ok_or_else(|| {
                                LegalizationError::Internal("stack site has no frame slot".into())
                            })?;
                        let raw = append_instruction(
                            output,
                            block,
                            BackendInstruction::BeginStackEnvironment {
                                slot,
                                layout: plan_data.layout,
                            },
                            &[(
                                plan_data.environment_representation,
                                BackendValueKind::RawStackEnvironment {
                                    slot,
                                    layout: plan_data.layout,
                                },
                            )],
                            p.clone(),
                        )[0];
                        (
                            raw,
                            BackendInstruction::PublishStackEnvironment { raw, slot },
                        )
                    } else {
                        let descriptor = declarations.descriptor_by_layout[plan_data.layout]
                            .ok_or_else(|| {
                                LegalizationError::Internal("heap layout has no descriptor".into())
                            })?;
                        let raw = append_instruction(
                            output,
                            block,
                            BackendInstruction::AllocateEnvironment { descriptor },
                            &[(
                                plan_data.environment_representation,
                                BackendValueKind::RawHeapEnvironment {
                                    descriptor,
                                    layout: plan_data.layout,
                                },
                            )],
                            p.clone(),
                        )[0];
                        (
                            raw,
                            BackendInstruction::PublishHeapEnvironment { raw, descriptor },
                        )
                    };
                    for (capture_index, capture_plan) in plan_data.captures.iter().enumerate() {
                        if capture_plan.components.is_empty() {
                            continue;
                        }
                        let old_capture = captures[capture_index + 1];
                        let mapped = get(old_capture, maps)?;
                        let callable = matches!(
                            output.values[mapped].kind,
                            BackendValueKind::Callable { .. }
                        );
                        for component in &capture_plan.components {
                            let field = &layout.fields[component.field.as_u32() as usize];
                            let value = match (callable, component.source_component) {
                                (true, 0) => code_operand(
                                    module,
                                    source,
                                    output,
                                    block,
                                    old_capture,
                                    maps,
                                    p.clone(),
                                )?,
                                (true, 1) => environment_operand(
                                    module,
                                    source,
                                    output,
                                    block,
                                    old_capture,
                                    maps,
                                    p.clone(),
                                )?,
                                (true, component) => {
                                    return Err(LegalizationError::Internal(format!(
                                        "callable capture has unsupported component {component}"
                                    )));
                                }
                                (false, 0) => mapped,
                                (false, component) => {
                                    return Err(LegalizationError::Internal(format!(
                                        "scalar capture has unsupported component {component}"
                                    )));
                                }
                            };
                            let operation = match field.ownership {
                                FieldOwnership::Owned => BackendInstruction::StoreOwnedCapture {
                                    raw,
                                    field: field.capture,
                                    offset: field.offset,
                                    representation: field.representation,
                                    value,
                                },
                                FieldOwnership::Borrowed => {
                                    BackendInstruction::StoreBorrowedCapture {
                                        raw,
                                        field: field.capture,
                                        offset: field.offset,
                                        representation: field.representation,
                                        value,
                                    }
                                }
                                FieldOwnership::Trivial => {
                                    BackendInstruction::StoreTrivialCapture {
                                        raw,
                                        field: field.capture,
                                        offset: field.offset,
                                        representation: field.representation,
                                        value,
                                    }
                                }
                            };
                            append_instruction(output, block, operation, &[], p.clone());
                        }
                    }
                    append_instruction(
                        output,
                        block,
                        publish,
                        &[(
                            plan_data.environment_representation,
                            BackendValueKind::PublishedEnvironment {
                                origin: Some(origin),
                            },
                        )],
                        p.clone(),
                    )[0]
                }
                EnvironmentStorageClass::None => unreachable!(),
            };
            output.values[environment].ownership = source.values[data.results[0]].ownership;
            output.values[environment].ownership_atom =
                source.values[data.results[0]].ownership_atom;
            let callable = append_instruction(
                output,
                block,
                BackendInstruction::AssembleCallable {
                    function: code,
                    environment,
                },
                &[(
                    source.values[data.results[0]].representation,
                    BackendValueKind::Callable {
                        origin: Some(origin),
                    },
                )],
                p.clone(),
            )[0];
            output.values[callable].ownership = source.values[data.results[0]].ownership;
            output.values[callable].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(callable);
        }
        Instruction::LoadCapture {
            environment,
            capture,
        } if matches!(source.origin, FunctionOrigin::PrivateP0S1(_)) => {
            let private = module.private_p0_s1.as_ref().ok_or_else(|| {
                LegalizationError::Internal("private capture lacks retained source".into())
            })?;
            let closure = private.closure_for_function(function_id).ok_or_else(|| {
                LegalizationError::Internal("private capture helper is absent".into())
            })?;
            let index = usize::from(*capture).checked_sub(1).ok_or_else(|| {
                LegalizationError::Internal("private code is a separate function reference".into())
            })?;
            let field = module.closure_planning.layouts[closure.layout]
                .fields
                .get(index)
                .ok_or_else(|| {
                    LegalizationError::Internal("private capture field is absent".into())
                })?;
            if field.ownership != FieldOwnership::Trivial
                || source.values[data.results[0]].representation != field.representation
            {
                return Err(LegalizationError::Internal(
                    "private capture differs from its scalar field".into(),
                ));
            }
            let environment =
                environment_operand(module, source, output, block, *environment, maps, p.clone())?;
            let value = append_instruction(
                output,
                block,
                BackendInstruction::LoadEnvironmentField {
                    environment,
                    layout: closure.layout,
                    field: field.capture,
                    offset: field.offset,
                    representation: field.representation,
                },
                &[(
                    field.representation,
                    value_kind(module, source, data.results[0], None)?,
                )],
                p.clone(),
            )[0];
            map_results(source, data, &[value], output, maps)?;
        }
        Instruction::LoadCapture {
            environment,
            capture: 0,
        } => {
            let callable = get(*environment, maps)?;
            if !matches!(
                output.values[callable].kind,
                BackendValueKind::Callable { .. }
            ) {
                return Err(LegalizationError::Internal(
                    "logical code capture is not a callable".into(),
                ));
            }
            let value = append_instruction(
                output,
                block,
                BackendInstruction::CallableCode { callable },
                &[(
                    module.representations.builtins.function_ref,
                    BackendValueKind::FunctionRef,
                )],
                p.clone(),
            )[0];
            output.values[value].ownership = source.values[data.results[0]].ownership;
            output.values[value].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(value);
        }
        Instruction::BorrowProjection { value } => {
            let value = get(*value, maps)?;
            let result_representation = source.values[data.results[0]].representation;
            let (operation, result_kind) = match output.values[value].kind {
                BackendValueKind::Callable { origin }
                    if result_representation
                        == module.representations.builtins.borrowed_environment =>
                {
                    (
                        BackendInstruction::CallableEnvironment { callable: value },
                        BackendValueKind::PublishedEnvironment { origin },
                    )
                }
                kind => (BackendInstruction::BorrowProjection { value }, kind),
            };
            let result = append_instruction(
                output,
                block,
                operation,
                &[(result_representation, result_kind)],
                p.clone(),
            )[0];
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
        Instruction::ConsumeAggregate { consume, values } => {
            let record = source
                .ownership_provenance
                .aggregate_consumes
                .get(*consume)
                .ok_or_else(|| {
                    LegalizationError::Internal(format!(
                        "aggregate consume {consume:?} is missing its provenance record"
                    ))
                })?;
            let consumed_atoms = record
                .results
                .iter()
                .filter_map(|result| match result.ownership {
                    crate::lir::provenance::AggregateResultOwnership::Transferred {
                        source_atom,
                        ..
                    } => Some(source_atom),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let values = values
                .iter()
                .map(|value| get(*value, maps))
                .collect::<Result<SmallVec<[_; 4]>, _>>()?;
            direct(
                BackendInstruction::ConsumeAggregate {
                    values,
                    consumed_atoms,
                },
                output,
                maps,
            )?;
        }
        Instruction::ConsumeSumVariant { consume, values } => {
            let record = source
                .ownership_provenance
                .sum_consumes
                .get(*consume)
                .ok_or_else(|| {
                    LegalizationError::Internal(format!(
                        "sum consume {consume:?} is missing its provenance record"
                    ))
                })?;
            let values = values
                .iter()
                .map(|value| get(*value, maps))
                .collect::<Result<SmallVec<[_; 4]>, _>>()?;
            direct(
                BackendInstruction::ConsumeSumVariant {
                    values,
                    parent_atom: record.parent_atom,
                },
                output,
                maps,
            )?;
        }
        Instruction::LoadCapture {
            environment,
            capture,
        } => {
            let helper = match source.origin {
                FunctionOrigin::ClosureHelper { helper } => helper,
                _ => {
                    return Err(LegalizationError::Internal(
                        "logical data capture outside closure helper".into(),
                    ));
                }
            };
            module
                .closure_planning
                .helper_schema(helper)
                .ok_or(LegalizationError::MissingHelperSchema(helper))?;
            let schema_fields = module
                .closure_planning
                .resolve_helper_capture_components(helper, *capture);
            if schema_fields.is_empty() {
                return Err(LegalizationError::MissingLogicalCapture {
                    helper,
                    capture: *capture,
                });
            }
            let plan = module
                .closure_planning
                .plans
                .iter()
                .find(|(_, plan)| plan.helper == helper)
                .map(|(_, plan)| plan)
                .ok_or(LegalizationError::MissingHelperSchema(helper))?;
            let environment =
                environment_operand(module, source, output, block, *environment, maps, p.clone())?;
            let mut loaded = SmallVec::<[BackendValueId; 2]>::new();
            for schema_field in schema_fields {
                let representation =
                    &module.representations.entries[schema_field.stored_representation];
                let [ty] = representation.components.as_slice() else {
                    return Err(LegalizationError::Internal(
                        "capture component is not one direct scalar".into(),
                    ));
                };
                let kind = match ty {
                    LirType::FunctionRef => BackendValueKind::FunctionRef,
                    LirType::EnvironmentRef => {
                        let field = &module.closure_planning.layouts[plan.layout].fields
                            [schema_field.field.as_u32() as usize];
                        BackendValueKind::PublishedEnvironment {
                            origin: (field.ownership == FieldOwnership::Owned)
                                .then_some(crate::lir::function::NativeEnvironmentOrigin::RcHeap),
                        }
                    }
                    ty => BackendValueKind::Scalar(*ty),
                };
                let loaded_component = append_instruction(
                    output,
                    block,
                    BackendInstruction::LoadEnvironmentField {
                        environment,
                        layout: plan.layout,
                        field: schema_field.field,
                        offset: schema_field.offset,
                        representation: schema_field.stored_representation,
                    },
                    &[(schema_field.stored_representation, kind)],
                    p.clone(),
                )[0];
                if *ty == LirType::EnvironmentRef {
                    output.values[loaded_component].ownership =
                        source.values[data.results[0]].ownership;
                    output.values[loaded_component].ownership_atom =
                        source.values[data.results[0]].ownership_atom;
                }
                loaded.push(loaded_component);
            }
            let value = match loaded.as_slice() {
                [value] => *value,
                [function, environment] => {
                    let environment_field = module.closure_planning.layouts[plan.layout]
                        .fields
                        .get(last_capture_layout_field_index(module, helper, *capture)?)
                        .ok_or_else(|| {
                            LegalizationError::Internal(
                                "callable environment field is absent from its layout".into(),
                            )
                        })?;
                    let origin = (environment_field.ownership == FieldOwnership::Owned)
                        .then_some(crate::lir::function::NativeEnvironmentOrigin::RcHeap);
                    append_instruction(
                        output,
                        block,
                        BackendInstruction::AssembleCallable {
                            function: *function,
                            environment: *environment,
                        },
                        &[(
                            source.values[data.results[0]].representation,
                            BackendValueKind::Callable { origin },
                        )],
                        p.clone(),
                    )[0]
                }
                _ => {
                    return Err(LegalizationError::Internal(
                        "capture reconstructs an unsupported component bundle".into(),
                    ));
                }
            };
            output.values[value].ownership = source.values[data.results[0]].ownership;
            output.values[value].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(value);
        }
        Instruction::Retain { value } => {
            let mapped = get(*value, maps)?;
            let was_callable = matches!(
                output.values[mapped].kind,
                BackendValueKind::Callable { .. }
            );
            let code = was_callable
                .then(|| code_operand(module, source, output, block, *value, maps, p.clone()))
                .transpose()?;
            let environment =
                environment_operand(module, source, output, block, *value, maps, p.clone())?;
            let retained_origin = match output.values[environment].kind {
                BackendValueKind::PublishedEnvironment { origin } => origin,
                _ => unreachable!("environment_operand returns a published environment"),
            };
            let retained = append_instruction(
                output,
                block,
                BackendInstruction::Retain { value: environment },
                &[(
                    module.representations.builtins.managed_environment,
                    BackendValueKind::PublishedEnvironment {
                        origin: retained_origin,
                    },
                )],
                p.clone(),
            )[0];
            output.values[retained].ownership = source.values[data.results[0]].ownership;
            output.values[retained].ownership_atom = source.values[data.results[0]].ownership_atom;
            let result = if let Some(code) = code {
                append_instruction(
                    output,
                    block,
                    BackendInstruction::AssembleCallable {
                        function: code,
                        environment: retained,
                    },
                    &[(
                        source.values[data.results[0]].representation,
                        BackendValueKind::Callable {
                            origin: retained_origin,
                        },
                    )],
                    p.clone(),
                )[0]
            } else {
                retained
            };
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
        Instruction::Release { value } => {
            let environment =
                environment_operand(module, source, output, block, *value, maps, p.clone())?;
            append_instruction(
                output,
                block,
                BackendInstruction::Release { value: environment },
                &[],
                p.clone(),
            );
        }
        Instruction::TakeOwnedCaptureForDrop { environment, field } => {
            let FunctionOrigin::DropGlue { layout, .. } = source.origin else {
                return Err(LegalizationError::Internal(
                    "destructive take outside drop glue".into(),
                ));
            };
            let field_data =
                &module.closure_planning.layouts[layout].fields[field.as_u32() as usize];
            let environment = get(*environment, maps)?;
            let result_kind = if module.representations.entries[field_data.representation]
                .components
                .as_slice()
                == [LirType::EnvironmentRef]
            {
                BackendValueKind::PublishedEnvironment { origin: None }
            } else {
                value_kind(module, source, data.results[0], None)?
            };
            let result = append_instruction(
                output,
                block,
                BackendInstruction::TakeOwnedCaptureForDrop {
                    environment,
                    layout,
                    field: *field,
                    offset: field_data.offset,
                    representation: field_data.representation,
                },
                &[(source.values[data.results[0]].representation, result_kind)],
                p.clone(),
            )[0];
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
        Instruction::TakeOwnedSumFieldForDrop {
            environment,
            layout,
            variant,
            field,
            component,
        } => {
            let sum = module
                .materialized_sum_layouts
                .get(*layout)
                .ok_or_else(|| {
                    LegalizationError::Internal("sum drop glue references missing layout".into())
                })?;
            let memory = sum.variant_regions[variant.ordinal()]
                .memory
                .get(usize::from(*component))
                .ok_or_else(|| {
                    LegalizationError::Internal("sum drop field is outside its variant".into())
                })?;
            if memory.ty != LirType::EnvironmentRef {
                return Err(LegalizationError::Internal(
                    "sum drop field is not a managed environment".into(),
                ));
            }
            let result = append_instruction(
                output,
                block,
                BackendInstruction::TakeOwnedSumFieldForDrop {
                    environment: get(*environment, maps)?,
                    layout: *layout,
                    variant: *variant,
                    field: *field,
                    offset: memory.offset,
                    representation: memory.representation,
                },
                &[((
                    source.values[data.results[0]].representation,
                    BackendValueKind::PublishedEnvironment {
                        origin: Some(crate::lir::function::NativeEnvironmentOrigin::RcHeap),
                    },
                ))],
                p.clone(),
            )[0];
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
        Instruction::TakeOwnedDictionaryFieldForDrop {
            dictionary,
            cleanup,
            action,
        } => {
            let plan = module
                .dictionary_cleanup_plans
                .entries
                .get(*cleanup)
                .ok_or_else(|| {
                    LegalizationError::Internal("dictionary drop glue has no cleanup plan".into())
                })?;
            let action = plan.actions.get(usize::from(*action)).ok_or_else(|| {
                LegalizationError::Internal("dictionary drop action is absent".into())
            })?;
            let (field, offset, representation) = match action {
                crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { method, offset, representation } =>
                    (crate::lir::ids::CaptureFieldId::from_u32(u32::from(*method)), *offset, *representation),
                crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField { field, offset, representation } =>
                    (crate::lir::ids::CaptureFieldId::from_u32(u32::from(*field)), *offset, *representation),
            };
            let result = append_instruction(
                output,
                block,
                BackendInstruction::TakeOwnedDictionaryFieldForDrop {
                    dictionary: get(*dictionary, maps)?,
                    field,
                    offset,
                    representation,
                },
                &[(
                    source.values[data.results[0]].representation,
                    BackendValueKind::PublishedEnvironment {
                        origin: Some(crate::lir::function::NativeEnvironmentOrigin::RcHeap),
                    },
                )],
                p.clone(),
            )[0];
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
    }
    maps.instructions[old_instruction] = output.blocks[block].instructions.last().copied();
    Ok(())
}

fn last_capture_layout_field_index(
    module: &LirModule,
    helper: crate::pcg::ids::DefId,
    logical_capture: u16,
) -> Result<usize, LegalizationError> {
    let fields = module
        .closure_planning
        .resolve_helper_capture_components(helper, logical_capture);
    let field = fields
        .last()
        .ok_or(LegalizationError::MissingLogicalCapture {
            helper,
            capture: logical_capture,
        })?;
    Ok(field.field.as_u32() as usize)
}

fn map_results(
    function: &crate::lir::function::LirFunction,
    source: &crate::lir::inst::InstructionData,
    results: &[BackendValueId],
    output: &mut BackendLegalFunction,
    maps: &mut FunctionMaps,
) -> Result<(), LegalizationError> {
    if source.results.len() != results.len() {
        return Err(LegalizationError::Internal(
            "instruction result arity changed unexpectedly".into(),
        ));
    }
    for (&old, &new) in source.results.iter().zip(results) {
        output.values[new].ownership = function.values[old].ownership;
        output.values[new].ownership_atom = function.values[old].ownership_atom;
        maps.values[old] = Some(new);
    }
    Ok(())
}

fn require_dictionary_representation(
    module: &LirModule,
    representation: crate::compiler::lowering_plan::RepresentationId,
    schema: crate::pcg::ids::DictionarySchemaId,
    context: &str,
) -> Result<(), LegalizationError> {
    let actual = module
        .representations
        .entries
        .get(representation)
        .and_then(|representation| representation.kind.dictionary_schema());
    if actual != Some(schema) {
        return Err(LegalizationError::Internal(format!(
            "{context} representation has dictionary schema {actual:?}, expected {schema:?}"
        )));
    }
    Ok(())
}

fn value_kind(
    module: &LirModule,
    function: &crate::lir::function::LirFunction,
    value: ValueId,
    role: Option<&AbiParameterRole>,
) -> Result<BackendValueKind, LegalizationError> {
    let data = &function.values[value];
    if module.representations.entries[data.representation]
        .kind
        .is_p0_i64_sequence()
    {
        if data.lir_type != LirType::EnvironmentRef {
            return Err(LegalizationError::Internal(
                "P0-S1 transport is not EnvironmentRef".into(),
            ));
        }
        return Ok(BackendValueKind::PublishedEnvironment { origin: None });
    }
    if data.lir_type == LirType::EnvironmentRef
        && matches!(function.origin, FunctionOrigin::PrivateP0S1(_))
        && module.private_p0_s1.is_some()
    {
        return Ok(BackendValueKind::PublishedEnvironment {
            origin: data.environment_origin,
        });
    }
    if let Some(schema) = module.representations.entries[data.representation]
        .kind
        .dictionary_schema()
    {
        if data.lir_type != LirType::EnvironmentRef {
            return Err(LegalizationError::Internal(
                "dictionary representation is attached to a non-environment value".into(),
            ));
        }
        return Ok(BackendValueKind::DictionaryRef { schema });
    }
    Ok(match data.lir_type {
        LirType::FunctionRef => BackendValueKind::FunctionRef,
        LirType::EnvironmentRef => {
            if matches!(
                data.definition,
                ValueDefinition::InstructionResult {
                    instruction,
                    index: 1,
                } if matches!(
                    function.instructions[instruction].operation,
                    Instruction::LoadDictionaryMethod { .. }
                )
            ) {
                BackendValueKind::PublishedEnvironment {
                    origin: data.environment_origin,
                }
            } else if module.representations.entries[data.representation]
                .kind
                .callable_signature()
                .is_some()
            {
                BackendValueKind::Callable {
                    origin: data.environment_origin,
                }
            } else if role == Some(&AbiParameterRole::HiddenEnvironment)
                || matches!(
                    data.ownership,
                    ValueOwnership::Borrowed {
                        source: crate::lir::types::BorrowSource::HiddenEnvironment
                    }
                )
                || matches!(data.definition, ValueDefinition::InstructionResult { instruction, .. } if matches!(function.instructions[instruction].operation, Instruction::LoadCapture { capture, .. } if capture > 0))
            {
                BackendValueKind::PublishedEnvironment {
                    origin: data.environment_origin,
                }
            } else {
                BackendValueKind::Callable {
                    origin: data.environment_origin,
                }
            }
        }
        LirType::DroppingEnvironmentRef => match function.origin {
            FunctionOrigin::DropGlue { layout, .. } => {
                BackendValueKind::DroppingEnvironment { layout }
            }
            FunctionOrigin::SumDropGlue { layout } => {
                BackendValueKind::SumDroppingEnvironment { layout }
            }
            FunctionOrigin::DictionaryDropGlue { schema, cleanup } => {
                BackendValueKind::DictionaryDroppingEnvironment { schema, cleanup }
            }
            _ => {
                return Err(LegalizationError::Internal(
                    "dropping capability outside drop glue".into(),
                ));
            }
        },
        ty => BackendValueKind::Scalar(ty),
    })
}

fn environment_operand(
    module: &LirModule,
    _source: &crate::lir::function::LirFunction,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    old: ValueId,
    maps: &FunctionMaps,
    provenance: crate::pcg::arena::SourceAnchor,
) -> Result<BackendValueId, LegalizationError> {
    let value = maps.values[old].ok_or(LegalizationError::MissingValue(old))?;
    match output.values[value].kind {
        BackendValueKind::PublishedEnvironment { .. }
        | BackendValueKind::PublishedDictionary { .. }
        | BackendValueKind::DroppingEnvironment { .. }
        | BackendValueKind::SumDroppingEnvironment { .. }
        | BackendValueKind::DictionaryDroppingEnvironment { .. } => Ok(value),
        BackendValueKind::Callable { origin } => {
            let environment = append_instruction(
                output,
                block,
                BackendInstruction::CallableEnvironment { callable: value },
                &[(
                    module.representations.builtins.managed_environment,
                    BackendValueKind::PublishedEnvironment { origin },
                )],
                provenance,
            )[0];
            output.values[environment].ownership = output.values[value].ownership;
            output.values[environment].ownership_atom = output.values[value].ownership_atom;
            Ok(environment)
        }
        _ => Err(LegalizationError::Internal(format!(
            "value {old:?} is not an environment or callable"
        ))),
    }
}

fn code_operand(
    module: &LirModule,
    _source: &crate::lir::function::LirFunction,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    old: ValueId,
    maps: &FunctionMaps,
    provenance: crate::pcg::arena::SourceAnchor,
) -> Result<BackendValueId, LegalizationError> {
    let value = maps.values[old].ok_or(LegalizationError::MissingValue(old))?;
    if !matches!(output.values[value].kind, BackendValueKind::Callable { .. }) {
        return Err(LegalizationError::Internal(
            "callable code requested from an environment".into(),
        ));
    }
    Ok(append_instruction(
        output,
        block,
        BackendInstruction::CallableCode { callable: value },
        &[(
            module.representations.builtins.function_ref,
            BackendValueKind::FunctionRef,
        )],
        provenance,
    )[0])
}

fn lower_call_arguments(
    module: &LirModule,
    source: &crate::lir::function::LirFunction,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    arguments: &[ValueId],
    parameters: &[crate::lir::types::AbiParameter],
    maps: &FunctionMaps,
    provenance: crate::pcg::arena::SourceAnchor,
) -> Result<SmallVec<[BackendValueId; 4]>, LegalizationError> {
    arguments
        .iter()
        .zip(parameters)
        .map(|(&argument, parameter)| {
            if parameter.role == AbiParameterRole::HiddenEnvironment {
                environment_operand(
                    module,
                    source,
                    output,
                    block,
                    argument,
                    maps,
                    provenance.clone(),
                )
            } else {
                maps.values[argument].ok_or(LegalizationError::MissingValue(argument))
            }
        })
        .collect()
}

fn translate_terminator(
    terminator: &Terminator,
    maps: &FunctionMaps,
) -> Result<BackendTerminator, LegalizationError> {
    let value = |old: ValueId| maps.values[old].ok_or(LegalizationError::MissingValue(old));
    let values = |old: &[ValueId]| {
        old.iter()
            .copied()
            .map(value)
            .collect::<Result<SmallVec<_>, _>>()
    };
    Ok(match terminator {
        Terminator::Return { values: returned } => BackendTerminator::Return {
            values: values(returned)?,
        },
        Terminator::Jump { target, args } => BackendTerminator::Jump {
            target: maps.blocks[*target].expect("all blocks declared"),
            args: values(args)?,
        },
        Terminator::Branch {
            condition,
            then_target,
            then_args,
            else_target,
            else_args,
        } => BackendTerminator::Branch {
            condition: value(*condition)?,
            then_target: maps.blocks[*then_target].expect("all blocks declared"),
            then_args: values(then_args)?,
            else_target: maps.blocks[*else_target].expect("all blocks declared"),
            else_args: values(else_args)?,
        },
        Terminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } => BackendTerminator::Switch {
            discriminant: value(*discriminant)?,
            arms: arms
                .iter()
                .map(|arm| {
                    Ok(BackendSwitchArm {
                        value: arm.value,
                        target: maps.blocks[arm.target].expect("all blocks declared"),
                        args: values(&arm.args)?,
                    })
                })
                .collect::<Result<Vec<_>, LegalizationError>>()?,
            default_target: maps.blocks[*default_target].expect("all blocks declared"),
            default_args: values(default_args)?,
        },
        Terminator::Trap { code } => BackendTerminator::Trap { code: *code },
        Terminator::AbortInvalidSumTag {
            layout,
            observed_tag,
        } => BackendTerminator::AbortInvalidSumTag {
            layout: *layout,
            observed_tag: value(*observed_tag)?,
        },
        Terminator::Unreachable => BackendTerminator::Unreachable,
    })
}

#[cfg(test)]
mod p8a2a_status_tests {
    use super::*;
    use cranelift_entity::EntityRef;

    fn value(index: usize) -> BackendValueId {
        BackendValueId::new(index)
    }

    #[test]
    fn checked_shifts_authorize_only_invalid_bounds_status_six() {
        for operation in [
            BackendInstruction::IShiftLeftChecked {
                value: value(0),
                count: value(1),
            },
            BackendInstruction::IShiftRightChecked {
                value: value(0),
                count: value(1),
            },
        ] {
            let statuses = backend_instruction_statuses(&operation).unwrap();
            assert_eq!(statuses.as_ref(), [BackendStatusIdentity::InvalidBounds]);
            assert_eq!(statuses[0].encode().unwrap(), 6);
        }
    }

    #[test]
    fn checked_arithmetic_cleanup_census_matches_exact_status_authority() {
        // A live result of an earlier curried stage must be cleaned up if
        // evaluating a later scalar argument takes any recoverable exit.
        for (operation, expected_statuses) in [
            (
                BackendInstruction::IAddChecked {
                    lhs: value(0),
                    rhs: value(1),
                },
                vec![BackendStatusIdentity::IntegerOverflow],
            ),
            (
                BackendInstruction::ISubChecked {
                    lhs: value(0),
                    rhs: value(1),
                },
                vec![BackendStatusIdentity::IntegerOverflow],
            ),
            (
                BackendInstruction::IMulChecked {
                    lhs: value(0),
                    rhs: value(1),
                },
                vec![BackendStatusIdentity::IntegerOverflow],
            ),
            (
                BackendInstruction::INegChecked { value: value(0) },
                vec![BackendStatusIdentity::IntegerOverflow],
            ),
            (
                BackendInstruction::IDivChecked {
                    lhs: value(0),
                    rhs: value(1),
                },
                vec![
                    BackendStatusIdentity::IntegerDivisionByZero,
                    BackendStatusIdentity::IntegerOverflow,
                ],
            ),
            (
                BackendInstruction::IModChecked {
                    lhs: value(0),
                    rhs: value(1),
                },
                vec![BackendStatusIdentity::IntegerDivisionByZero],
            ),
            (
                BackendInstruction::IShiftLeftChecked {
                    value: value(0),
                    count: value(1),
                },
                vec![BackendStatusIdentity::InvalidBounds],
            ),
            (
                BackendInstruction::IShiftRightChecked {
                    value: value(0),
                    count: value(1),
                },
                vec![BackendStatusIdentity::InvalidBounds],
            ),
        ] {
            assert_eq!(
                backend_instruction_statuses(&operation).unwrap().as_ref(),
                expected_statuses.as_slice()
            );
            assert!(backend_instruction_can_fail_for_report(&operation));
        }
    }

    #[test]
    fn remainder_reports_only_division_by_zero() {
        let statuses = backend_instruction_statuses(&BackendInstruction::IModChecked {
            lhs: value(0),
            rhs: value(1),
        })
        .expect("signed remainder is fallible on a zero divisor");

        assert_eq!(
            statuses.as_ref(),
            [BackendStatusIdentity::IntegerDivisionByZero]
        );
    }

    #[test]
    fn static_environment_construction_has_no_oom_exit() {
        let operation = BackendInstruction::ImmortalStaticEnvironment {
            static_environment: StaticEnvironmentId::new(0),
        };

        assert!(backend_instruction_statuses(&operation).is_none());
        assert!(!backend_instruction_can_fail_for_report(&operation));
    }

    #[test]
    fn heap_environment_allocation_reports_oom() {
        let operation = BackendInstruction::AllocateEnvironment {
            descriptor: crate::lir::ids::RcAllocationDescriptorId::new(0),
        };

        assert_eq!(
            backend_instruction_statuses(&operation)
                .expect("heap environment allocation must report OOM")
                .as_ref(),
            [BackendStatusIdentity::OutOfMemory]
        );
        assert!(backend_instruction_can_fail_for_report(&operation));
    }
}

#[cfg(test)]
#[path = "storage_legalizer/g086_f02_f03_tests.rs"]
mod g086_f02_f03_tests;
