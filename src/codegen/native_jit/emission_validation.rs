use super::{NativeJitError, NativeJitResult};
use crate::lir::backend_legal::{
    BackendCleanupActionBinding, BackendCleanupBinding, BackendCleanupDisposition,
    BackendCleanupValidationReport, BackendFailureSite, BackendFunctionCleanupValidationReport,
    BackendLegalFunction,
};
use crate::lir::ids::{BackendBlockId, BackendInstId, LirFunctionId};
use crate::lir::status::BackendStatusIdentity;
use cranelift_codegen::ir::{
    Block, Function, Inst, InstructionData, Opcode, Type, Value, ValueDef, types,
};
use cranelift_entity::{EntityRef, SecondaryMap};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeSyntheticBlockOrigin {
    EntryBody,
    SuccessContinuation { instruction: BackendInstId },
    CleanupPad,
    SharedStatusExit,
    RecursionLimit,
    SwitchContinuation { block: BackendBlockId, arm: u16 },
}

#[derive(Clone, Debug)]
pub(super) struct NativeInstructionExpansion {
    pub(super) native_instructions: Box<[Inst]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeFailureStatus {
    Constant(BackendStatusIdentity),
    DynamicCallStatus,
    DynamicP0Status,
    DynamicP0S2Status {
        callee: cranelift_codegen::ir::FuncRef,
        operation: i64,
        context: Value,
        inputs: [Value;3],
        output: Value,
        slot: cranelift_codegen::ir::StackSlot,
        load: Inst,
        success: Block,
    },
}

#[derive(Clone, Debug)]
pub(super) struct NativeFailureExitWitness {
    pub(super) backend_site: BackendFailureSite,
    pub(super) status: NativeFailureStatus,
    pub(super) status_value: Value,
    pub(super) branch: Inst,
    pub(super) failure_block: Block,
    pub(super) cleanup_block: Option<Block>,
}

/// G107-F02: the native value each retained owner of a local sum held where a
/// failure edge entered its cleanup pad, keyed by backend identity: the group's
/// tag and every selected payload owner. The gate orders them by the trusted
/// group, never by the pad's parameter positions.
#[derive(Clone, Debug)]
pub(super) struct NativeLocalSumEdgeWitness {
    pub(super) status_value: Value,
    pub(super) pad: Block,
    pub(super) owners: Box<[(crate::lir::ids::BackendValueId, Value)]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeRuntimeCleanupCall {
    ReleaseOwnedSum,
    ReleaseOwnedEnvironment,
    DestroyRawEnvironment,
    DestroyRawDictionary,
    DestroyStackDictionaryField,
}

#[derive(Clone, Debug)]
pub(super) enum NativeCleanupActionRealization {
    Runtime {
        action_index: u16,
        kind: NativeRuntimeCleanupCall,
        instructions: Box<[Inst]>,
    },
    ProofOnly {
        action_index: u16,
        instructions: Box<[Inst]>,
    },
}

#[derive(Clone, Debug)]
pub(super) struct NativeCleanupPadWitness {
    pub(super) block: Block,
    pub(super) binding: BackendCleanupBinding,
    pub(super) status_parameter: Value,
    pub(super) dynamic_parameter_types: Box<[Type]>,
    pub(super) actions: Box<[NativeCleanupActionRealization]>,
    pub(super) final_jump: Inst,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NativeStatusWriteKind {
    Success,
    RecoverableFailure,
    RecursionLimit,
}

#[derive(Clone, Debug)]
pub(super) struct NativeStatusWriteWitness {
    pub(super) kind: NativeStatusWriteKind,
    pub(super) status: Value,
    pub(super) store: Inst,
}

#[derive(Clone, Debug)]
pub(super) struct NativeFatalExitWitness {
    pub(super) backend_block: BackendBlockId,
    pub(super) block: Block,
    pub(super) abort_call: Inst,
    pub(super) defensive_trap: Inst,
}

#[derive(Clone, Debug)]
pub(super) struct NativeRecursionWitness {
    pub(super) guard_block: Block,
    pub(super) failure_block: Block,
    pub(super) branch: Inst,
    pub(super) status: Value,
    pub(super) entry_cleanup_actions: u16,
    pub(super) failure_cleanup_calls: Box<[Inst]>,
    pub(super) committed_entry: bool,
    pub(super) ordinary_leave_sites: Box<[Inst]>,
    pub(super) shared_failure_leave: Option<Inst>,
}

pub(super) struct NativeEmissionWitness {
    pub(super) function: LirFunctionId,
    pub(super) backend_blocks: SecondaryMap<BackendBlockId, Option<Block>>,
    pub(super) backend_instructions:
        SecondaryMap<BackendInstId, Option<NativeInstructionExpansion>>,
    pub(super) synthetic_blocks: Vec<(Block, NativeSyntheticBlockOrigin)>,
    pub(super) failure_exits: Vec<NativeFailureExitWitness>,
    /// Source instruction caller records scalar mappings in operand order,
    /// before the helper emitter wires the physical call.
    pub(super) s2_operand_values: SecondaryMap<BackendInstId,Option<Box<[Value]>>>,
    pub(super) cleanup_pads: Vec<NativeCleanupPadWitness>,
    pub(super) local_sum_edges: Vec<NativeLocalSumEdgeWitness>,
    pub(super) fatal_exits: Vec<NativeFatalExitWitness>,
    pub(super) result_status_writes: Vec<NativeStatusWriteWitness>,
    pub(super) ordinary_recursion_leaves: Vec<Inst>,
    pub(super) recursion: Option<NativeRecursionWitness>,
}

impl NativeEmissionWitness {
    pub(super) fn new(
        function: LirFunctionId,
        backend_blocks: SecondaryMap<BackendBlockId, Option<Block>>,
    ) -> Self {
        Self {
            function,
            backend_blocks,
            backend_instructions: SecondaryMap::new(),
            synthetic_blocks: Vec::new(),
            failure_exits: Vec::new(),
            s2_operand_values: SecondaryMap::new(),
            cleanup_pads: Vec::new(),
            local_sum_edges: Vec::new(),
            fatal_exits: Vec::new(),
            result_status_writes: Vec::new(),
            ordinary_recursion_leaves: Vec::new(),
            recursion: None,
        }
    }

    pub(super) fn record_instruction_expansion(
        &mut self,
        instruction: BackendInstId,
        first: usize,
        end: usize,
    ) {
        self.backend_instructions[instruction] = Some(NativeInstructionExpansion {
            native_instructions: (first..end).map(Inst::new).collect(),
        });
    }

    pub(super) fn synthetic(&mut self, block: Block, origin: NativeSyntheticBlockOrigin) {
        self.synthetic_blocks.push((block, origin));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeFailureExitReport {
    pub(crate) backend_site: BackendFailureSite,
    pub(crate) status: BackendStatusIdentity,
    pub(crate) cleanup_actions: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeCleanupPadReport {
    pub(crate) actions: Box<[BackendCleanupActionBinding]>,
    pub(crate) dynamic_parameter_types: Box<[String]>,
    pub(crate) runtime_action_count: u16,
    pub(crate) proof_only_action_count: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeFunctionCleanupEmissionReport {
    pub(crate) function: LirFunctionId,
    pub(crate) failure_exits: Box<[NativeFailureExitReport]>,
    pub(crate) cleanup_pads: Box<[NativeCleanupPadReport]>,
    pub(crate) recursion_guarded: bool,
    pub(crate) fatal_exit_count: u16,
    pub(crate) success_status_writes: u16,
    pub(crate) failure_status_writes: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeCleanupEmissionReport {
    pub(crate) functions: SecondaryMap<LirFunctionId, Option<NativeFunctionCleanupEmissionReport>>,
}

impl NativeCleanupEmissionReport {
    pub(super) fn new() -> Self {
        Self {
            functions: SecondaryMap::new(),
        }
    }

    pub(super) fn insert(
        &mut self,
        function: LirFunctionId,
        report: NativeFunctionCleanupEmissionReport,
    ) -> NativeJitResult<()> {
        if self.functions[function].is_some() {
            return Err(NativeJitError::NativeEmissionValidation(format!(
                "duplicate native cleanup report for function {}",
                function.as_u32()
            )));
        }
        self.functions[function] = Some(report);
        Ok(())
    }

    pub(super) fn validate_complete(
        &self,
        source: &crate::lir::backend_legal::BackendLegalLirModule,
    ) -> NativeJitResult<()> {
        for (function, _) in source.functions.iter() {
            if self.functions[function].is_none() {
                return Err(NativeJitError::NativeEmissionValidation(format!(
                    "missing native cleanup report for function {}",
                    function.as_u32()
                )));
            }
        }
        if self
            .functions
            .iter()
            .any(|(function, report)| report.is_some() && source.functions.get(function).is_none())
        {
            return Err(NativeJitError::NativeEmissionValidation(
                "native cleanup report names a nonexistent function".into(),
            ));
        }
        Ok(())
    }
}

pub(super) fn empty_function_report(
    function: LirFunctionId,
) -> NativeFunctionCleanupEmissionReport {
    NativeFunctionCleanupEmissionReport {
        function,
        failure_exits: Box::new([]),
        cleanup_pads: Box::new([]),
        recursion_guarded: false,
        fatal_exit_count: 0,
        success_status_writes: 0,
        failure_status_writes: 0,
    }
}

pub(super) fn function_authority<'a>(
    report: &'a BackendCleanupValidationReport,
    function: LirFunctionId,
) -> NativeJitResult<&'a BackendFunctionCleanupValidationReport> {
    report
        .functions
        .get(function)
        .and_then(Option::as_ref)
        .ok_or_else(|| {
            NativeJitError::NativeEmissionValidation(format!(
                "missing backend cleanup authority for function {}",
                function.as_u32()
            ))
        })
}

#[derive(Clone, Copy)]
pub(super) struct NativeLocalSumImports {
    pub(super) release: cranelift_module::FuncId,
    pub(super) observer: Option<cranelift_module::FuncId>,
}

fn imported_identity(
    native: &Function,
    reference: cranelift_codegen::ir::FuncRef,
    expected: cranelift_module::FuncId,
) -> bool {
    let Some(external) = native.dfg.ext_funcs.get(reference) else {
        return false;
    };
    let cranelift_codegen::ir::ExternalName::User(name) = &external.name else {
        return false;
    };
    native
        .params
        .user_named_funcs()
        .get(*name)
        .is_some_and(|name| name.namespace == 0 && name.index == expected.as_u32())
}

fn sum_iconst(native: &Function, value: Value, ty: Type, expected: i64) -> bool {
    if native.dfg.value_type(value) != ty {
        return false;
    }
    let ValueDef::Result(instruction, 0) = native.dfg.value_def(native.dfg.resolve_aliases(value))
    else {
        return false;
    };
    matches!(native.dfg.insts[instruction], InstructionData::UnaryImm {
        opcode: Opcode::Iconst, imm } if imm.bits() == expected)
}

// This checks IR entities and the trusted group's size/order. It does not infer
// resource identity from pointer bits or from a cleanup-action kind label.
fn validate_local_sum_realization(
    native: &Function,
    instructions: &[Inst],
    parameters: &[Value],
    start: usize,
    group: &crate::lir::backend_legal::NativeLocalSumCleanup,
    imports: NativeLocalSumImports,
    context: Value,
    pointer: Type,
    used_slots: &mut HashSet<cranelift_codegen::ir::StackSlot>,
) -> NativeJitResult<()> {
    let count = group.payload.len();
    let Some(selected) = parameters.get(start..start.saturating_add(count).saturating_add(1))
    else {
        return invalid("local sum realization lacks exact tag/selected parameter schema");
    };
    if native.dfg.value_type(selected[0]) != types::I8
        || selected[1..]
            .iter()
            .any(|value| native.dfg.value_type(*value) != pointer)
    {
        return invalid("local sum realization has wrong tag/selected parameter types");
    }
    let mut calls = Vec::new();
    let mut stores = Vec::new();
    let mut addresses = Vec::new();
    for (position, instruction) in instructions.iter().enumerate() {
        require_inst(native, *instruction, "local sum realization")?;
        match native.dfg.insts[*instruction].opcode() {
            Opcode::Call => {
                let InstructionData::Call { func_ref, .. } = native.dfg.insts[*instruction] else {
                    unreachable!()
                };
                if imported_identity(native, func_ref, imports.release) {
                    calls.push((position, *instruction, func_ref));
                } else if !imports
                    .observer
                    .is_some_and(|observer| imported_identity(native, func_ref, observer))
                {
                    return invalid("local sum realization calls an unapproved helper");
                }
            }
            Opcode::Store => stores.push((position, *instruction)),
            Opcode::StackAddr => addresses.push(*instruction),
            Opcode::Iconst | Opcode::Uextend => {}
            _ => {
                return invalid(
                    "local sum realization contains an extra read/control/effect operation",
                );
            }
        }
    }
    let [(call_position, call, callee)] = calls.as_slice() else {
        return invalid("local sum realization must call its declared helper exactly once");
    };
    let external = &native.dfg.ext_funcs[*callee];
    let signature = &native.dfg.signatures[external.signature];
    let expected = [
        pointer,
        types::I32,
        types::I32,
        types::I32,
        pointer,
        pointer,
    ]
    .map(cranelift_codegen::ir::AbiParam::new);
    if signature.call_conv != native.signature.call_conv
        || signature.params.as_slice() != expected
        || !signature.returns.is_empty()
    {
        return invalid("local sum realization helper signature differs");
    }
    let args = native.dfg.inst_args(*call);
    let same = |a: Value, b: Value| native.dfg.resolve_aliases(a) == native.dfg.resolve_aliases(b);
    if args.len() != 6
        || !same(args[0], context)
        || native.dfg.value_type(context) != pointer
        || !sum_iconst(native, args[2], types::I32, i64::from(group.variant.tag()))
        || !sum_iconst(
            native,
            args[3],
            types::I32,
            i64::from(group.layout.as_u32()),
        )
        || !sum_iconst(native, args[5], pointer, count as i64)
    {
        return invalid("local sum realization context/tag/layout/count arguments differ");
    }
    let ValueDef::Result(tag, 0) = native.dfg.value_def(args[1]) else {
        return invalid("local sum realization tag is not an exact unsigned extension");
    };
    if native.dfg.value_type(args[1]) != types::I32
        || !matches!(native.dfg.insts[tag],InstructionData::Unary { opcode:Opcode::Uextend,arg }
            if same(arg,selected[0]))
    {
        return invalid("local sum realization tag source differs from its parameter");
    }
    let ValueDef::Result(address, 0) = native.dfg.value_def(args[4]) else {
        return invalid("local sum realization array address is not stack-backed");
    };
    let InstructionData::StackLoad {
        opcode: Opcode::StackAddr,
        stack_slot,
        offset,
    } = native.dfg.insts[address]
    else {
        return invalid("local sum realization array is not an exact stack address");
    };
    let bytes = u32::try_from(count.max(1))
        .ok()
        .and_then(|n| n.checked_mul(pointer.bytes()))
        .ok_or_else(|| {
            NativeJitError::NativeEmissionValidation("local sum realization size overflow".into())
        })?;
    let slot = native.sized_stack_slots.get(stack_slot).ok_or_else(|| {
        NativeJitError::NativeEmissionValidation("local sum realization slot is absent".into())
    })?;
    if i32::from(offset) != 0
        || native.dfg.value_type(args[4]) != pointer
        || slot.kind != cranelift_codegen::ir::StackSlotKind::ExplicitSlot
        || slot.size != bytes
        || slot.align_shift != pointer.bytes().trailing_zeros() as u8
        || addresses.as_slice() != [address]
        || !used_slots.insert(stack_slot)
    {
        return invalid("local sum realization scratch shape/identity differs");
    }
    if stores.len() != count {
        return invalid("local sum realization selected store count differs");
    }
    for (index, (position, instruction)) in stores.iter().enumerate() {
        let InstructionData::Store { offset, .. } = native.dfg.insts[*instruction] else {
            unreachable!()
        };
        let operands = native.dfg.inst_args(*instruction);
        let offset_expected = i32::try_from(index * pointer.bytes() as usize).map_err(|_| {
            NativeJitError::NativeEmissionValidation("local sum realization offset overflow".into())
        })?;
        if position >= call_position
            || operands.len() != 2
            || i32::from(offset) != offset_expected
            || !same(operands[0], selected[index + 1])
            || !same(operands[1], args[4])
        {
            return invalid("local sum realization selected store order/value/address differs");
        }
    }
    Ok(())
}

// The pad's dynamic schema in position order, as the pad check counts it:
// `Some(owner)` for a local sum's tag and each selected payload owner, `None`
// for any other dynamic operand.
fn local_sum_edge_schema(
    binding: &BackendCleanupBinding,
    groups: &HashMap<
        crate::lir::ids::BackendValueId,
        crate::lir::backend_legal::NativeLocalSumCleanup,
    >,
    mut position: impl FnMut(Option<crate::lir::ids::BackendValueId>) -> NativeJitResult<()>,
) -> NativeJitResult<()> {
    for action in binding.actions.iter() {
        match &action.physical {
            BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => {
                if let Some(group) = groups.get(operand) {
                    position(Some(group.tag))?;
                    for owner in group.payload.iter() {
                        position(Some(*owner))?;
                    }
                } else {
                    position(None)?;
                }
            }
            BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. }
            | BackendCleanupDisposition::EmittedRawDictionaryDestruction { .. } => position(None)?,
            _ => {}
        }
    }
    Ok(())
}

// G107-F02: a failure edge into a local-sum cleanup pad passes each retained
// owner itself. Its arguments, in the pad's dynamic schema, must be the native
// values the emitter recorded for the trusted group's tag and payload owners.
fn validate_local_sum_failure_edge(
    native: &Function,
    witness: &NativeEmissionWitness,
    exit: &NativeFailureExitWitness,
    binding: &BackendCleanupBinding,
    groups: &HashMap<
        crate::lir::ids::BackendValueId,
        crate::lir::backend_legal::NativeLocalSumCleanup,
    >,
    destination: &cranelift_codegen::ir::BlockCall,
) -> NativeJitResult<()> {
    // G-R01: the schema is streamed against the edge's arguments, so nothing is
    // expanded or retained before the record, pad and argument checks.
    // D0384-F01: as in 0102, the whole edge's arity is checked before any owner.
    let local_sum = |action: &BackendCleanupActionBinding| {
        matches!(
            &action.physical,
            BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. }
                if groups.contains_key(operand)
        )
    };
    if !binding.actions.iter().any(local_sum) {
        return Ok(());
    }
    let mut records = witness
        .local_sum_edges
        .iter()
        .filter(|edge| edge.status_value == exit.status_value && edge.pad == exit.failure_block);
    let (Some(record), None) = (records.next(), records.next()) else {
        return invalid("local sum failure edge lacks exactly one owner witness");
    };
    if !witness
        .cleanup_pads
        .iter()
        .any(|pad| pad.block == exit.failure_block && pad.binding == *binding)
    {
        return invalid("local sum failure edge reaches a pad of another cleanup binding");
    }
    // A count-only pass: one argument per schema position, then none left over.
    let mut count = destination.args(&native.dfg.value_lists).skip(1);
    local_sum_edge_schema(binding, groups, |_| match count.next() {
        Some(_) => Ok(()),
        None => invalid("local sum failure edge has an unaccounted operand"),
    })?;
    if count.next().is_some() {
        return invalid("local sum failure edge has an unaccounted operand");
    }
    // Then each owner position, in order, against the record.
    let mut arguments = destination.args(&native.dfg.value_lists).skip(1);
    local_sum_edge_schema(binding, groups, |owner| {
        let Some(argument) = arguments.next() else {
            return invalid("local sum failure edge has an unaccounted operand");
        };
        let Some(owner) = owner else {
            return Ok(());
        };
        let Some(&(_, value)) = record.owners.iter().find(|(id, _)| *id == owner) else {
            return invalid("local sum failure edge owner witness lacks a retained owner");
        };
        let resolved = native.dfg.resolve_aliases(value);
        if !argument
            .as_value()
            .is_some_and(|argument| native.dfg.resolve_aliases(argument) == resolved)
        {
            return invalid("local sum failure edge passes a value other than its retained owner");
        }
        Ok(())
    })
}

pub(super) fn validate_function(
    native: &Function,
    backend: &BackendLegalFunction,
    authority: &BackendFunctionCleanupValidationReport,
    witness: &NativeEmissionWitness,
    s2_import: Option<cranelift_module::FuncId>,
    pointer: Type,
) -> NativeJitResult<NativeFunctionCleanupEmissionReport> {
    validate_function_with_local_sums(
        native, backend, authority, witness, s2_import, pointer, None, None,
    )
}

pub(super) fn validate_function_with_local_sums(
    native: &Function,
    backend: &BackendLegalFunction,
    authority: &BackendFunctionCleanupValidationReport,
    witness: &NativeEmissionWitness,
    s2_import: Option<cranelift_module::FuncId>,
    pointer: Type,
    local_sums: Option<
        &std::collections::HashMap<
            crate::lir::ids::BackendValueId,
            crate::lir::backend_legal::NativeLocalSumCleanup,
        >,
    >,
    sum_imports: Option<NativeLocalSumImports>,
) -> NativeJitResult<NativeFunctionCleanupEmissionReport> {
    #[cfg(all(test, target_pointer_width = "64"))]
    s2q_w18_tests::observe(native, backend, authority, witness, s2_import, pointer);
    #[cfg(all(test, target_pointer_width = "64"))]
    g107_f02_probe::observe(
        native,
        backend,
        authority,
        witness,
        s2_import,
        pointer,
        local_sums,
        sum_imports,
    );
    if witness.function != authority.backend_function
        || witness.function != authority.logical_function
    {
        return invalid("native witness has the wrong function identity");
    }

    let blocks: HashSet<_> = native.layout.blocks().collect();
    let instruction_count = native.dfg.num_insts();
    for (_, block) in witness.backend_blocks.iter() {
        if block.is_some_and(|block| !blocks.contains(&block)) {
            return invalid("backend block witness names a missing Cranelift block");
        }
    }
    let mut synthetic = HashMap::new();
    for (block, origin) in &witness.synthetic_blocks {
        if !blocks.contains(block) {
            return invalid("synthetic witness names a missing Cranelift block");
        }
        if synthetic.insert(*block, *origin).is_some() {
            return invalid("Cranelift synthetic block has more than one origin");
        }
    }
    for (_, expansion) in witness.backend_instructions.iter() {
        let Some(expansion) = expansion else { continue };
        if expansion.native_instructions.iter().any(|instruction| {
            instruction.index() >= instruction_count
                || native.layout.inst_block(*instruction).is_none()
        }) {
            return invalid("backend instruction expansion names a missing Cranelift instruction");
        }
    }

    let mut expected = Vec::new();
    for binding in &authority.recoverable_instructions {
        for status in &binding.statuses {
            expected.push((binding.backend_site, *status, binding.cleanup.as_ref()));
        }
    }
    for binding in &authority.exceptional_terminals {
        if let Some(status) = binding.status {
            expected.push((binding.backend_site, status, binding.cleanup.as_ref()));
        }
    }
    if witness.failure_exits.len() != expected.len() {
        return invalid(format!(
            "function {} native failure-exit count {} does not match backend authority {}: {:?}; backend instructions: {:?}",
            witness.function.as_u32(),
            witness.failure_exits.len(),
            expected.len(),
            expected
                .iter()
                .map(|(site, status, _)| (*site, *status))
                .collect::<Vec<_>>(),
            backend
                .instructions
                .iter()
                .map(|(instruction, data)| (instruction, &data.operation))
                .collect::<Vec<_>>()
        ));
    }
    let mut reports = Vec::new();
    let mut matched = vec![false; expected.len()];
    let mut s2_scratch_slots=HashSet::new();
    for exit in &witness.failure_exits {
        require_inst(native, exit.branch, "failure branch")?;
        if !matches!(
            native.dfg.insts[exit.branch].opcode(),
            Opcode::Brif | Opcode::Jump
        ) {
            return invalid("native failure exit is not a branch or jump");
        }
        let destinations = native.dfg.insts[exit.branch]
            .branch_destination(&native.dfg.jump_tables, &native.dfg.exception_tables);
        let Some(destination) = destinations
            .iter()
            .find(|destination| destination.block(&native.dfg.value_lists) == exit.failure_block)
        else {
            return invalid("native failure branch does not reach its witnessed failure block");
        };
        if destination
            .args(&native.dfg.value_lists)
            .next()
            .and_then(|argument| argument.as_value())
            != Some(exit.status_value)
        {
            return invalid("native failure branch does not pass its exact status value first");
        }
        if !blocks.contains(&exit.failure_block)
            || exit
                .cleanup_block
                .is_some_and(|block| !blocks.contains(&block))
        {
            return invalid("native failure exit names a missing block");
        }
        if native.dfg.value_type(exit.status_value) != types::I32 {
            return invalid("native failure status is not I32");
        }
        let status = match exit.status {
            NativeFailureStatus::Constant(identity) => {
                validate_constant_status(native, exit.status_value, identity)?;
                identity
            }
            NativeFailureStatus::DynamicP0Status => {
                let ValueDef::Result(instruction, 0) = native.dfg.value_def(exit.status_value)
                else {
                    return invalid("P0-S1 status is not the first call result");
                };
                if native.dfg.insts[instruction].opcode() != Opcode::Call {
                    return invalid("P0-S1 status is not produced by its runtime call");
                }
                BackendStatusIdentity::CallReturnedStatus
            }
            NativeFailureStatus::DynamicP0S2Status { callee, operation, context, inputs,
                output, slot, load, success } => {
                let ValueDef::Result(call,0)=native.dfg.value_def(exit.status_value) else {
                    return invalid("native S2 status is not first helper result");
                };
                let InstructionData::Call { func_ref, .. }=&native.dfg.insts[call] else {
                    return invalid("native S2 status is not a direct helper call");
                };
                if *func_ref!=callee { return invalid("native S2 status helper reference differs"); }
                let external=&native.dfg.ext_funcs[callee];
                let cranelift_codegen::ir::ExternalName::User(name)=&external.name else {
                    return invalid("native S2 helper is not the declared module import");
                };
                let Some(expected_import)=s2_import else {
                    return invalid("native S2 declared import authority is absent");
                };
                let Some(name)=native.params.user_named_funcs().get(*name) else {
                    return invalid("native S2 helper external identity is absent");
                };
                // Locked cranelift-module declare_func_in_func maps FuncId to
                // namespace 0/index. This is typed declaration identity, not a
                // display-name search or a callee copied from the exit witness.
                if name.namespace!=0 || name.index!=expected_import.as_u32() {
                    return invalid("native S2 helper does not match declared import identity");
                }
                let signature=&native.dfg.signatures[external.signature];
                let parameters=[pointer,types::I32,types::I64,types::I64,types::I64,pointer]
                    .map(cranelift_codegen::ir::AbiParam::new);
                if signature.call_conv != native.signature.call_conv
                    || signature.params.as_slice()!=parameters
                    || signature.returns.as_slice()!=[cranelift_codegen::ir::AbiParam::new(types::I32)] {
                    return invalid("native S2 helper signature differs");
                }
                let BackendFailureSite::Instruction { instruction,.. }=exit.backend_site else {
                    return invalid("native S2 status has terminal authority");
                };
                let crate::lir::backend_legal::BackendInstruction::P0S2 { operation: op,operands }
                    =&backend.instructions[instruction].operation else {
                    return invalid("native S2 status has another opcode source");
                };
                let expected=match op { crate::lir::types::P0S2Operation::Import=>0,
                    crate::lir::types::P0S2Operation::ReadTask=>1,crate::lir::types::P0S2Operation::Read=>2,
                    crate::lir::types::P0S2Operation::Write=>3 };
                if operation!=expected { return invalid("native S2 helper opcode differs"); }
                let arguments=native.dfg.inst_args(call);
                if arguments.len()!=6 || native.dfg.value_type(arguments[1])!=types::I32 {
                    return invalid("native S2 physical call arguments differ");
                }
                validate_constant_status_value(native,arguments[1],expected as i32,&mut HashSet::new())?;
                let Some(entry)=backend.entry_block.and_then(|entry|witness.backend_blocks[entry]) else {
                    return invalid("native S2 context entry identity is absent");
                };
                let same_value=|left:Value,right:Value|
                    native.dfg.resolve_aliases(left)==native.dfg.resolve_aliases(right);
                if native.dfg.block_params(entry).get(1).is_none_or(|entry_context|!same_value(*entry_context,context))
                    || !same_value(arguments[0],context) || native.dfg.value_type(context)!=pointer
                    || !arguments[2..5].iter().zip(inputs).all(|(actual,expected)|same_value(*actual,expected))
                    || !same_value(arguments[5],output) {
                    return invalid("native S2 context/operand/scratch call identities differ");
                }
                let mapped=witness.s2_operand_values.get(instruction).and_then(Option::as_ref)
                    .ok_or_else(||NativeJitError::NativeEmissionValidation(
                        "native S2 source scalar mappings are absent".into()))?;
                if mapped.len()!=operands.len() || mapped.len()>inputs.len()
                    || !mapped.iter().zip(&inputs[..mapped.len()]).all(|(actual,expected)|same_value(*actual,*expected)) {
                    return invalid("native S2 scalar operands differ from source-order mapping");
                }
                for value in &inputs[mapped.len()..] {
                    if native.dfg.value_type(*value)!=types::I64 {
                        return invalid("native S2 padded operand is not I64");
                    }
                    let ValueDef::Result(zero,0)=native.dfg.value_def(*value) else {
                        return invalid("native S2 padded operand is not constant zero");
                    };
                    if !matches!(native.dfg.insts[zero],InstructionData::UnaryImm {
                        opcode:Opcode::Iconst,imm } if imm.bits()==0) {
                        return invalid("native S2 padded operand differs from zero");
                    }
                }
                let Some(scratch)=native.sized_stack_slots.get(slot) else {
                    return invalid("native S2 scratch slot is absent");
                };
                if scratch.kind!=cranelift_codegen::ir::StackSlotKind::ExplicitSlot
                    || scratch.size!=8 || scratch.align_shift!=3
                    || !s2_scratch_slots.insert(slot) || native.dfg.value_type(output)!=pointer {
                    return invalid("native S2 scratch is not a dedicated aligned eight-byte slot");
                }
                let ValueDef::Result(address,0)=native.dfg.value_def(output) else {
                    return invalid("native S2 scratch address has another definition");
                };
                if !matches!(native.dfg.insts[address],InstructionData::StackLoad {
                    opcode:Opcode::StackAddr,stack_slot,offset }
                    if stack_slot==slot && i32::from(offset)==0) {
                    return invalid("native S2 scratch does not use its exact stack address");
                }
                require_inst(native,load,"native S2 success scratch load")?;
                if !matches!(native.dfg.insts[load],InstructionData::Load {
                    opcode:Opcode::Load,arg,offset,.. } if same_value(arg,output) && i32::from(offset)==0)
                    || native.dfg.inst_results(load).len()!=1
                    || native.dfg.value_type(native.dfg.inst_results(load)[0])!=types::I64
                    || native.layout.inst_block(load)!=Some(success)
                    || synthetic.get(&success)!=Some(&NativeSyntheticBlockOrigin::SuccessContinuation {instruction})
                    || success==exit.failure_block
                    || !destinations.iter().any(|destination|
                        destination.block(&native.dfg.value_lists)==success) {
                    return invalid("native S2 scratch is not loaded solely in its success continuation");
                }
                // A dedicated scratch address/slot cannot be reused, exposed,
                // read on a failed path, or stored through another instruction.
                for block in native.layout.blocks() {
                    for inst in native.layout.block_insts(block) {
                        if inst!=call && inst!=load && native.dfg.inst_args(inst).iter()
                            .any(|value|same_value(*value,output)) {
                            return invalid("native S2 scratch address has another consumer");
                        }
                        match native.dfg.insts[inst] {
                            InstructionData::StackLoad {stack_slot,..} if stack_slot==slot && inst!=address => {
                                return invalid("native S2 scratch slot has another address or load");
                            }
                            InstructionData::StackStore {stack_slot,..} if stack_slot==slot => {
                                return invalid("native S2 scratch slot has another store");
                            }
                            _=>{}
                        }
                    }
                }
                BackendStatusIdentity::CallReturnedStatus
            }
            NativeFailureStatus::DynamicCallStatus => {
                let ValueDef::Result(instruction, _) = native.dfg.value_def(exit.status_value)
                else {
                    return invalid("dynamic call status is not produced by an instruction");
                };
                if native.dfg.insts[instruction].opcode() != Opcode::Load {
                    return invalid("dynamic call status is not loaded from the result area");
                }
                BackendStatusIdentity::CallReturnedStatus
            }
        };
        let Some((index, (_, _, cleanup))) =
            expected
                .iter()
                .enumerate()
                .find(|(index, (site, expected_status, _))| {
                    !matched[*index] && *site == exit.backend_site && *expected_status == status
                })
        else {
            return invalid("native failure exit has no exact backend authority");
        };
        matched[index] = true;
        let expected_cleanup_block = cleanup.is_some();
        if exit.cleanup_block.is_some() != expected_cleanup_block {
            return invalid("native failure exit cleanup route disagrees with backend authority");
        }
        if let (Some(groups), Some(binding)) = (local_sums, *cleanup) {
            validate_local_sum_failure_edge(native, witness, exit, binding, groups, destination)?;
        }
        reports.push(NativeFailureExitReport {
            backend_site: exit.backend_site,
            status,
            cleanup_actions: cleanup.map_or(0, |binding| binding.actions.len() as u16),
        });
    }
    if matched.iter().any(|matched| !matched) {
        return invalid("backend failure authority lacks a native realization");
    }

    let mut used_sum_slots = HashSet::new();
    let mut cleanup_reports = Vec::new();
    let mut witnessed_bindings = Vec::new();
    for pad in &witness.cleanup_pads {
        if !blocks.contains(&pad.block) {
            return invalid("cleanup pad names a missing block");
        }
        let params = native.dfg.block_params(pad.block);
        if params.first().copied() != Some(pad.status_parameter)
            || native.dfg.value_type(pad.status_parameter) != types::I32
            || params.len() != pad.dynamic_parameter_types.len() + 1
        {
            return invalid("cleanup pad has a malformed status/operand schema");
        }
        for (parameter, expected_type) in params
            .iter()
            .skip(1)
            .zip(pad.dynamic_parameter_types.iter())
        {
            if native.dfg.value_type(*parameter) != *expected_type {
                return invalid("cleanup pad dynamic operand type mismatch");
            }
        }
        if pad.actions.len() != pad.binding.actions.len() {
            return invalid("cleanup pad action count does not match its exact binding");
        }
        let mut dynamic_cursor = 1usize;
        let mut emitted_instructions = Vec::new();
        let mut runtime = 0u16;
        let mut proof = 0u16;
        for (expected_index, realization) in pad.actions.iter().enumerate() {
            let (index, runtime_kind, runtime_instructions) = match realization {
                NativeCleanupActionRealization::Runtime {
                    action_index,
                    kind,
                    instructions,
                } => {
                    runtime += 1;
                    (*action_index, Some(*kind), Some(instructions.as_ref()))
                }
                NativeCleanupActionRealization::ProofOnly {
                    action_index,
                    instructions,
                } => {
                    proof += 1;
                    (*action_index, None, Some(instructions.as_ref()))
                }
            };
            if usize::from(index) != expected_index {
                return invalid("cleanup action witness order differs from backend authority");
            }
            let disposition = &pad.binding.actions[usize::from(index)].physical;
            let expected_kind = match disposition {
                BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => Some(
                    if local_sums.is_some_and(|groups| groups.contains_key(operand)) {
                        NativeRuntimeCleanupCall::ReleaseOwnedSum
                    } else {
                        NativeRuntimeCleanupCall::ReleaseOwnedEnvironment
                    },
                ),
                BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. } => {
                    Some(NativeRuntimeCleanupCall::DestroyRawEnvironment)
                }
                BackendCleanupDisposition::EmittedRawDictionaryDestruction { .. } => {
                    Some(NativeRuntimeCleanupCall::DestroyRawDictionary)
                }
                BackendCleanupDisposition::EmittedStackDictionaryDestruction { .. } => {
                    Some(NativeRuntimeCleanupCall::DestroyStackDictionaryField)
                }
                BackendCleanupDisposition::ValidatedStackEnvironmentLifetimeEnd { .. }
                | BackendCleanupDisposition::ValidatedStackDictionaryLifetimeEnd { .. } => None,
            };
            if runtime_kind != expected_kind {
                return invalid("cleanup action runtime kind disagrees with backend disposition");
            }
            if let BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } = disposition {
                if let Some(group) = local_sums.and_then(|groups| groups.get(operand)) {
                    let imports = sum_imports.ok_or_else(|| {
                        NativeJitError::NativeEmissionValidation(
                            "local sum realization lacks trusted runtime import identity".into(),
                        )
                    })?;
                    let entry = backend
                        .entry_block
                        .and_then(|block| witness.backend_blocks[block])
                        .ok_or_else(|| {
                            NativeJitError::NativeEmissionValidation(
                                "local sum realization has no native entry".into(),
                            )
                        })?;
                    let context = *native.dfg.block_params(entry).get(1).ok_or_else(|| {
                        NativeJitError::NativeEmissionValidation(
                            "local sum realization context is absent".into(),
                        )
                    })?;
                    validate_local_sum_realization(
                        native,
                        runtime_instructions.unwrap_or(&[]),
                        params,
                        dynamic_cursor,
                        group,
                        imports,
                        context,
                        pointer,
                        &mut used_sum_slots,
                    )?;
                    dynamic_cursor += 1 + group.payload.len();
                } else {
                    dynamic_cursor += 1;
                }
            } else if matches!(
                disposition,
                BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. }
                    | BackendCleanupDisposition::EmittedRawDictionaryDestruction { .. }
            ) {
                dynamic_cursor += 1;
            }
            match runtime_instructions {
                None => {}
                Some(instructions) => {
                    if runtime_kind.is_some() && instructions.is_empty() {
                        return invalid("runtime cleanup action emitted no Cranelift instruction");
                    }
                    for instruction in instructions {
                        require_inst(native, *instruction, "cleanup action")?;
                    }
                    emitted_instructions.extend_from_slice(instructions);
                }
            }
        }
        if local_sums.is_some() && dynamic_cursor != params.len() {
            return invalid("local sum cleanup dynamic schema includes an unaccounted operand");
        }
        require_inst(native, pad.final_jump, "cleanup propagation jump")?;
        if native.dfg.insts[pad.final_jump].opcode() != Opcode::Jump {
            return invalid("cleanup pad does not finish with an unconditional status jump");
        }
        emitted_instructions.push(pad.final_jump);
        if native.layout.block_insts(pad.block).collect::<Vec<_>>() != emitted_instructions {
            return invalid("cleanup pad contains an unwitnessed or interleaved instruction");
        }
        let InstructionData::Jump { destination, .. } = &native.dfg.insts[pad.final_jump] else {
            return invalid("cleanup propagation is not structurally a jump");
        };
        let propagated = destination
            .args(&native.dfg.value_lists)
            .next()
            .and_then(|argument| argument.as_value());
        if propagated != Some(pad.status_parameter) {
            return invalid("cleanup pad does not propagate its original status unchanged");
        }
        witnessed_bindings.push(pad.binding.clone());
        cleanup_reports.push(NativeCleanupPadReport {
            actions: pad.binding.actions.clone(),
            dynamic_parameter_types: pad
                .dynamic_parameter_types
                .iter()
                .map(ToString::to_string)
                .collect(),
            runtime_action_count: runtime,
            proof_only_action_count: proof,
        });
    }
    for (_, _, cleanup) in expected {
        if let Some(cleanup) = cleanup
            && !witnessed_bindings.iter().any(|binding| binding == cleanup)
        {
            return invalid("nonempty backend cleanup binding has no native cleanup pad");
        }
    }

    for status_write in &witness.result_status_writes {
        require_inst(native, status_write.store, "result status store")?;
        if native.dfg.insts[status_write.store].opcode() != Opcode::Store
            || native.dfg.value_type(status_write.status) != types::I32
        {
            return invalid("result status write is not one exact I32 store");
        }
        if status_write.kind == NativeStatusWriteKind::Success {
            validate_constant_status(native, status_write.status, BackendStatusIdentity::Success)?;
        }
    }

    for fatal in &witness.fatal_exits {
        if !authority.exceptional_terminals.iter().any(|binding| {
            binding.process_fatal
                && binding.status.is_none()
                && binding.cleanup.is_none()
                && matches!(
                    binding.backend_site,
                    BackendFailureSite::Terminal { block }
                        if block == fatal.backend_block
                )
        }) {
            return invalid("fatal invalid-sum exit lacks exact backend authority");
        }
        require_inst(native, fatal.abort_call, "fatal abort call")?;
        require_inst(native, fatal.defensive_trap, "fatal defensive trap")?;
        if native.dfg.insts[fatal.abort_call].opcode() != Opcode::Call
            || native.dfg.insts[fatal.defensive_trap].opcode() != Opcode::Trap
            || native.layout.inst_block(fatal.abort_call) != Some(fatal.block)
            || native.layout.inst_block(fatal.defensive_trap) != Some(fatal.block)
            || native.layout.next_inst(fatal.abort_call) != Some(fatal.defensive_trap)
        {
            return invalid("fatal invalid-sum exit is not call followed by defensive trap");
        }
    }
    if witness.fatal_exits.len()
        != authority
            .exceptional_terminals
            .iter()
            .filter(|binding| binding.process_fatal)
            .count()
    {
        return invalid("native fatal-exit count disagrees with backend authority");
    }

    if let Some(recursion) = &witness.recursion {
        if !blocks.contains(&recursion.guard_block) || !blocks.contains(&recursion.failure_block) {
            return invalid("recursion witness names a missing guard or failure block");
        }
        require_inst(native, recursion.branch, "recursion guard branch")?;
        if native.layout.inst_block(recursion.branch) != Some(recursion.guard_block)
            || native.dfg.insts[recursion.branch].opcode() != Opcode::Brif
        {
            return invalid("recursion guard is not one branch in its witnessed block");
        }
        validate_constant_status(
            native,
            recursion.status,
            BackendStatusIdentity::RecursionLimit,
        )?;
        if recursion.failure_cleanup_calls.len() != usize::from(recursion.entry_cleanup_actions) {
            return invalid("recursion failure cleanup does not match entry authority");
        }
        if !recursion.committed_entry && !recursion.ordinary_leave_sites.is_empty() {
            return invalid("recursion leave exists without a committed guard entry");
        }
        for instruction in recursion
            .failure_cleanup_calls
            .iter()
            .chain(recursion.ordinary_leave_sites.iter())
            .chain(recursion.shared_failure_leave.iter())
        {
            require_inst(native, *instruction, "recursion balance instruction")?;
        }
    }

    let success_status_writes = witness
        .result_status_writes
        .iter()
        .filter(|write| write.kind == NativeStatusWriteKind::Success)
        .count() as u16;
    let failure_status_writes = witness
        .result_status_writes
        .iter()
        .filter(|write| write.kind != NativeStatusWriteKind::Success)
        .count() as u16;
    Ok(NativeFunctionCleanupEmissionReport {
        function: witness.function,
        failure_exits: reports.into_boxed_slice(),
        cleanup_pads: cleanup_reports.into_boxed_slice(),
        recursion_guarded: witness.recursion.is_some(),
        fatal_exit_count: witness.fatal_exits.len() as u16,
        success_status_writes,
        failure_status_writes,
    })
}

fn validate_constant_status(
    function: &Function,
    value: Value,
    identity: BackendStatusIdentity,
) -> NativeJitResult<()> {
    let expected = identity
        .encode()
        .map_err(|error| NativeJitError::NativeEmissionValidation(error.to_string()))?;
    validate_constant_status_value(function, value, expected, &mut HashSet::new())
}

fn validate_constant_status_value(
    function: &Function,
    value: Value,
    expected: i32,
    visited: &mut HashSet<Value>,
) -> NativeJitResult<()> {
    if !visited.insert(value) {
        return invalid("constant status value has a cyclic Cranelift union");
    }
    let instruction = match function.dfg.value_def(value) {
        ValueDef::Result(instruction, 0) => instruction,
        ValueDef::Union(left, right) => {
            let mut left_path = visited.clone();
            let mut right_path = visited.clone();
            validate_constant_status_value(function, left, expected, &mut left_path)?;
            return validate_constant_status_value(function, right, expected, &mut right_path);
        }
        _ => return invalid("constant status is not an instruction result or exact union"),
    };
    let InstructionData::UnaryImm {
        opcode: Opcode::Iconst,
        imm,
    } = function.dfg.insts[instruction]
    else {
        return invalid("constant status is not produced by iconst");
    };
    if imm.bits() != i64::from(expected) {
        return invalid("constant status encoding disagrees with centralized identity");
    }
    Ok(())
}

fn require_inst(function: &Function, instruction: Inst, role: &str) -> NativeJitResult<()> {
    if instruction.index() >= function.dfg.num_insts()
        || function.layout.inst_block(instruction).is_none()
    {
        return invalid(format!("{role} names a missing Cranelift instruction"));
    }
    Ok(())
}

fn invalid<T>(message: impl Into<String>) -> NativeJitResult<T> {
    Err(NativeJitError::NativeEmissionValidation(message.into()))
}

#[cfg(test)]
mod cg047_r1_tests;

#[cfg(all(test, target_pointer_width = "64"))]
pub(crate) mod g107_f02_probe;

#[cfg(test)]
mod tests {
    use super::*;

    fn production_source() -> &'static str {
        include_str!("emission_validation.rs")
            .split_once("#[cfg(test)]")
            .expect("test module must remain separated from production validation")
            .0
    }

    #[test]
    fn report_has_no_default_or_deserialize_construction_surface() {
        let source = production_source();
        assert!(!source.contains("impl Default for NativeCleanupEmissionReport"));
        assert!(!source.contains("Deserialize"));
        assert!(!source.contains("pub fn from_parts"));
    }

    #[test]
    fn validation_is_entity_based_and_never_parses_cranelift_text() {
        let source = production_source();
        assert!(!source.contains("display().to_string"));
        assert!(!source.contains("parse::<"));
        assert!(source.contains("native.layout.blocks()"));
        assert!(source.contains("native.dfg.insts"));
    }

    #[test]
    fn native_architecture_consumes_exact_authority_before_definition() {
        let emitter = include_str!("emitter.rs");
        let validation = include_str!("emission_validation.rs");
        let artifact = include_str!("artifact.rs");
        assert!(emitter.contains("source.cleanup_validation_report()"));
        assert!(!emitter.contains("dictionary_cleanup_failure_target"));
        assert!(emitter.contains("validate_function("));
        assert!(
            emitter.find("validate_function(").unwrap()
                < emitter.find("module.define_function(declared").unwrap()
        );
        assert!(validation.contains("BackendCleanupValidationReport"));
        assert!(artifact.contains("cleanup_emission_report: NativeCleanupEmissionReport"));
        assert!(artifact.contains("cleanup_emission_report,"));
    }

    #[test]
    fn native_status_authority_is_centralized_and_backend_neutral() {
        let emitter = include_str!("emitter.rs");
        let abi = include_str!("abi.rs");
        let runtime = include_str!("runtime.rs");
        let backend = include_str!("../../lir/backend_legal.rs")
            .split_once("#[cfg(test)]")
            .expect("backend architecture tests must remain separated from production")
            .0;
        assert!(emitter.contains("BackendStatusIdentity"));
        assert!(abi.contains("pub(crate) use crate::lir::status::"));
        assert!(!emitter.contains("const STATUS_"));
        assert!(!runtime.contains("const STATUS_"));
        assert!(!backend.contains("cranelift_codegen::"));
        assert!(!backend.contains("cranelift_jit::"));
    }

    #[test]
    fn native_report_rejects_duplicate_function_publication() {
        let function = LirFunctionId::new(0);
        let mut report = NativeCleanupEmissionReport::new();
        report
            .insert(function, empty_function_report(function))
            .unwrap();
        let error = report
            .insert(function, empty_function_report(function))
            .unwrap_err();
        assert!(matches!(error, NativeJitError::NativeEmissionValidation(_)));
    }
}

#[cfg(all(test, target_pointer_width = "64"))]
#[path = "s2q_w18_tests.rs"]
mod s2q_w18_tests;
