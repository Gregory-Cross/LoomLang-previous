use crate::lir::function::{
    BlockOrigin, EnvironmentOrigin, FunctionOrigin, LirFunction, OwnedOrigin, ValueDefinition,
    ValueOwnership,
};
use crate::lir::ids::{
    BlockId, BorrowRegionId, CleanupPlanId, DictionaryCleanupPlanId, InstId, LirFunctionId,
    OwnershipAtomId, OwnershipPhiId, StackDictionarySlot, StackEnvironmentSlot, ValueId,
};
use crate::lir::inst::{Instruction, InstructionData, Terminator};
use crate::lir::module::{LirModule, OwnershipClass, OwnershipShape};
use crate::lir::provenance::{
    BorrowRoot, CfgEdgeId, CleanupAction, EdgeOwnershipAction, OwnershipAtomOrigin,
    OwnershipAtomSource,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, BorrowSource, FieldOwnership, ParameterOwnership,
    ResultOwnership,
};
use anyhow::{Context, Result, anyhow};
use std::collections::{HashMap, HashSet, VecDeque};

pub struct OwnershipValidator;

#[derive(Clone, Copy)]
enum PlanAuthority<'a> {
    Legacy,
    Installed(&'a crate::compiler::private_p0_s1::executable_lir::PrivateExecutableSource),
    #[cfg(test)]
    Detached(&'a crate::compiler::private_p0_s1::executable_lir::PrivateDetachedClosurePlans),
    #[cfg(test)]
    Decided(&'a profiled_whole_sum::DecidedFunctionReadings<'a>),
    #[cfg(test)]
    G3(&'a G3Readings<'a>),
}

impl<'a> PlanAuthority<'a> {
    fn of(module: &'a LirModule) -> Self {
        match module.private_p0_s1.as_ref() {
            Some(source) => Self::Installed(source),
            None => Self::Legacy,
        }
    }

    fn emits_pre_execution_rows(self) -> bool {
        #[cfg(test)]
        if let Self::Decided(readings) = self {
            return readings.baseline_authority().emits_pre_execution_rows();
        }
        #[cfg(test)]
        if let Self::G3(r) = self {
            return r.baseline().emits_pre_execution_rows();
        }
        !matches!(self, Self::Legacy)
    }

    fn private_closure(
        self,
        plan: crate::lir::ids::ClosurePlanId,
        missing: &'static str,
    ) -> Option<
        Result<(
            usize,
            crate::compiler::closure_plan::EnvironmentStorageClass,
        )>,
    > {
        let fact = match self {
            Self::Legacy => return None,
            #[cfg(test)]
            Self::Decided(readings) => {
                return readings.baseline_authority().private_closure(plan, missing);
            }
            #[cfg(test)]
            Self::G3(r) => return r.baseline().private_closure(plan, missing),
            Self::Installed(source) => source
                .closure(plan)
                .map(|closure| (closure.scalar_representations.len(), closure.storage)),
            #[cfg(test)]
            Self::Detached(plans) => plans.closure(plan),
        };
        Some(fact.ok_or_else(|| anyhow!(missing)))
    }
}

/// Test-only copy of task_loop's ordered checks, with exactly one semantic input
/// substitution: checked detached call targets instead of installed source.
/// The root/region algorithms remain the production functions. Keep this mirror
/// bound to task_loop.rs; do not relax its predicates or error order here.
#[cfg(test)]
mod detached_task_validation {
    use super::*;
    use anyhow::ensure;
    use crate::compiler::private_p0_s1::executable_lir::PrivateDetachedClosurePlans;
    use crate::lir::function::ValueDefinition;
    use crate::lir::inst::InstructionData;
    use crate::lir::module::OwnershipClass;
    use crate::lir::task_loop::{exact_root, is_task, physical_region};
    use crate::lir::types::P0S2Operation;

    fn loan_parameters(module: &LirModule, function: &LirFunction) -> Result<Vec<usize>> {
        let mut parameters = Vec::new();
        for (index, contract) in function.abi_signature.params.iter().enumerate() {
            if module.representations.entries.get(contract.representation).is_some_and(|r|
                r.kind.is_p0_i64_sequence() && r.ownership == OwnershipClass::BorrowableReference) {
                ensure!(contract.ownership == ParameterOwnership::Borrowed, "X1 task lane is not borrowed");
                ensure!(contract.ty == crate::lir::types::LirType::EnvironmentRef,
                    "X1 task parameter has the wrong physical carrier");
                parameters.push(index);
            }
        }
        Ok(parameters)
    }

    fn lending_call(module: &LirModule, function: &LirFunction, id: InstId, operation: &Instruction, value: ValueId,
        plans: &PrivateDetachedClosurePlans) -> Result<bool> {
        let (arguments, candidates): (&[ValueId],Vec<&LirFunction>) = match operation {
            Instruction::CallStatic { function, args } => (args.as_slice(), vec![module.functions.get(*function)
                .ok_or_else(|| anyhow!("X1 lending call target is missing"))?]),
            Instruction::CallIndirect { callee, signature, arguments } => {
                let direct = function.values.get(*callee).and_then(|data| {
                    let ValueDefinition::InstructionResult { instruction, index: 0 } = data.definition else { return None; };
                    let producing = function.instructions.get(instruction)?;
                    let Instruction::FunctionRef { function: target } = producing.operation else { return None; };
                    (producing.results.as_slice() == [*callee]).then_some(target)
                });
                let target_ids = if let Some(target) = direct { vec![target] }
                    else if let Some(targets) = plans.task_call_targets(module, function, id)? {
                        targets
                    } else { return Ok(false); };
                let signature = module.abi_signatures.get(*signature)
                    .ok_or_else(|| anyhow!("X1 lending signature is missing"))?;
                let mut targets = Vec::new();
                for target in target_ids {
                    let target = module.functions.get(target)
                        .ok_or_else(|| anyhow!("X1 indirect lending target is missing"))?;
                    if &target.abi_signature != signature { return Ok(false); }
                    targets.push(target);
                }
                (arguments.as_slice(), targets)
            }
            _ => return Ok(false),
        };
        let positions = arguments.iter().enumerate().filter_map(|(i,v)| (*v == value).then_some(i)).collect::<Vec<_>>();
        if positions.len() != 1 || candidates.is_empty() { return Ok(false); }
        for target in candidates {
            if loan_parameters(module,target)? != positions || physical_region(target).is_err() { return Ok(false); }
            if target.abi_signature.returns.iter().any(|r| module.representations.entries[r.representation].ownership
                == OwnershipClass::BorrowableReference && module.representations.entries[r.representation].kind.is_p0_i64_sequence()) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn validate_instruction(module: &LirModule, function: &LirFunction,
        id: InstId, instruction: &InstructionData, plans: &PrivateDetachedClosurePlans) -> Result<()> {
        for value in crate::lir::ownership_validator::instruction_operands(&instruction.operation) {
            if !is_task(module,function,value) { continue; }
            let root = exact_root(function,value)?;
            if matches!(root,BorrowRoot::ExternalParameter { .. }) {
                let parameters = loan_parameters(module,function)?;
                ensure!(parameters.len() == 1, "X1 function has two task lanes");
                let region = physical_region(function)?;
                let blocks = function.blocks.iter().filter_map(|(block,data)| data.instructions.contains(&id).then_some(block))
                    .collect::<Vec<_>>();
                ensure!(blocks.len() == 1 && region.blocks.contains(&blocks[0].as_u32()),
                    "X1 task use lies outside the step region");
            }
            match &instruction.operation {
                Instruction::P0S2 { operation: P0S2Operation::ReadTask, operands } if operands.first() == Some(&value) => {},
                Instruction::P0Project { values, owner, .. } if values.contains(&value) => {
                    let position = values.iter().position(|v| *v == value).unwrap();
                    let result = *instruction.results.get(position).ok_or_else(|| anyhow!("X1 task projection result absent"))?;
                    ensure!(is_task(module,function,result) && exact_root(function,result)? == root,
                        "X1 projection changed its task loan");
                    if let Some(arena) = owner {
                        ensure!(*arena != value
                            && module.representations.entries[function.values[*arena].representation].kind.is_p0_i64_sequence()
                            && module.representations.entries[function.values[*arena].representation].ownership == OwnershipClass::Managed
                            && matches!(function.values[*arena].ownership,ValueOwnership::Owned { .. }),
                            "X1 mixed take does not exclusively take the distinct arena");
                    }
                }
                Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
                    if matches!(root,BorrowRoot::P0TaskImport { .. }) && lending_call(module,function,id,&instruction.operation,value,plans)? => {},
                _ => return Err(anyhow!("X1 task loan escapes through an instruction")),
            }
        }
        Ok(())
    }

    pub(super) fn validate_function(module: &LirModule, function: &LirFunction,
        plans: &PrivateDetachedClosurePlans) -> Result<()> {
        ensure!(module.private_p0_s1.is_none(), "detached task analysis acquired installed authority");
        let parameters = loan_parameters(module,function)?;
        let region = if !parameters.is_empty() {
            ensure!(parameters.len() == 1, "X1 function has two task lanes");
            Some(physical_region(function)?)
        } else { None };
        for (value, _) in function.values.iter() {
            if is_task(module,function,value) { exact_root(function,value)?; }
        }
        for (id,instruction) in function.instructions.iter() { validate_instruction(module,function,id,instruction,plans)?; }
        for (id,block) in function.blocks.iter() {
            if let Some(terminator) = &block.terminator {
                let terminator = &terminator.operation;
                ensure!(!matches!(terminator,Terminator::Return { .. })
                    || !region.as_ref().is_some_and(|r| r.blocks.contains(&id.as_u32())),
                    "X1 normal return bypasses the loop exit join");
                for value in crate::lir::ownership_validator::terminator_operands(terminator) {
                    ensure!(!is_task(module,function,value), "X1 task representation cannot enter an edge or terminator");
                }
                for &value in &block.params {
                    if is_task(module,function,value) {
                        ensure!(parameters.len() == 1 && Some(function.values[value].definition.clone()) ==
                            function.entry_block.map(|entry| ValueDefinition::BlockParameter { block: entry,
                                index: u16::try_from(parameters[0]).unwrap_or(u16::MAX) }),
                            "X1 task loan became a join parameter");
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod x1_task_parameter_class_tests {
    use super::*;
    use crate::compiler::lowering_plan::PassingMode;
    use crate::lir::module::{Representation, RepresentationKind};
    use crate::lir::types::{AbiParameterRole, LirType};

    // R06 reaches the unchanged shared ABI ownership rule itself. It is a
    // parameter-class control, not a hand-built loop execution positive.
    #[test]
    fn x1_r2_borrowed_task_parameter_requires_the_borrowable_class() {
        let target = crate::compiler::target_layout::SelectedTarget::bootstrap_host();
        let mut module = LirModule::with_selected_target(target);
        let mut table = module.representations.to_builder();
        let geometry = module.selected_target.layout().scalar(&LirType::EnvironmentRef).unwrap();
        let owner = table.entries.push(Representation {
            kind: RepresentationKind::P0_I64_SEQUENCE,
            components: smallvec::smallvec![LirType::EnvironmentRef],
            aggregate: None, size: geometry.size, alignment: geometry.alignment,
            passing: PassingMode::Direct, ownership: OwnershipClass::Managed,
        });
        let task = table.entries.push(Representation {
            ownership: OwnershipClass::BorrowableReference,
            ..table.entries[owner].clone()
        });
        module.representations = table.freeze().unwrap();
        let borrowed = AbiParameter {
            ty: LirType::EnvironmentRef, representation: task,
            role: AbiParameterRole::User, ownership: ParameterOwnership::Borrowed,
        };
        OwnershipValidator::validate_abi_ownership(&module, &[borrowed.clone()], &[]).unwrap();
        let wrong = AbiParameter { representation: owner, ..borrowed };
        let error = OwnershipValidator::validate_abi_ownership(&module, &[wrong], &[]).unwrap_err();
        assert!(matches!(error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::InvalidParameterRepresentation {
                index: 0, ownership: ParameterOwnership::Borrowed,
                representation, class: OwnershipClass::Managed,
            }) if *representation == owner));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureAtomicity {
    Infallible,
    BeforeEffects,
    AfterConsumedCallArguments,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum FailureSite {
    Instruction { block: BlockId, instruction: InstId },
    Terminator { block: BlockId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExceptionalTerminalPolicy {
    RecoverableStatus,
    ProcessFatal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExceptionalTerminalKind {
    Trap {
        code: u32,
    },
    AbortInvalidSumTag {
        layout: crate::lir::ids::MaterializedSumLayoutId,
        observed_tag: ValueId,
    },
    Unreachable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NormalTerminalKind {
    Return,
    ControlFlow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ValidatedNormalTerminal {
    block: BlockId,
    kind: NormalTerminalKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ValidatedFailureCleanupSite {
    site: FailureSite,
    atomicity: FailureAtomicity,
    cleanup_plan: Option<CleanupPlanId>,
    actions: Vec<CleanupAction>,
}

#[allow(dead_code)] // consumed by the sealed validated-LIR artifact in P7C
impl ValidatedFailureCleanupSite {
    pub(crate) fn site(&self) -> FailureSite {
        self.site
    }

    pub(crate) fn atomicity(&self) -> FailureAtomicity {
        self.atomicity
    }

    pub(crate) fn cleanup_plan(&self) -> Option<CleanupPlanId> {
        self.cleanup_plan
    }

    pub(crate) fn actions(&self) -> &[CleanupAction] {
        &self.actions
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ValidatedExceptionalTerminal {
    site: FailureSite,
    terminal: ExceptionalTerminalKind,
    policy: ExceptionalTerminalPolicy,
    cleanup_plan: Option<CleanupPlanId>,
    actions: Vec<CleanupAction>,
}

#[allow(dead_code)] // consumed by the sealed validated-LIR artifact in P7C
impl ValidatedExceptionalTerminal {
    pub(crate) fn site(&self) -> FailureSite {
        self.site
    }

    pub(crate) fn terminal(&self) -> ExceptionalTerminalKind {
        self.terminal
    }

    pub(crate) fn policy(&self) -> ExceptionalTerminalPolicy {
        self.policy
    }

    pub(crate) fn cleanup_plan(&self) -> Option<CleanupPlanId> {
        self.cleanup_plan
    }

    pub(crate) fn actions(&self) -> &[CleanupAction] {
        &self.actions
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ValidatedPreExecutionCleanupSite {
    pub(crate) site: FailureSite,
    pub(crate) actions: Vec<CleanupAction>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FunctionOwnershipValidationReport {
    function: LirFunctionId,
    pre_execution_sites: Vec<ValidatedPreExecutionCleanupSite>,
    normal_terminals: Vec<ValidatedNormalTerminal>,
    failure_sites: Vec<ValidatedFailureCleanupSite>,
    exceptional_terminals: Vec<ValidatedExceptionalTerminal>,
}

#[allow(dead_code)] // consumed by the sealed validated-LIR artifact in P7C
impl FunctionOwnershipValidationReport {
    fn new(function: LirFunctionId) -> Self {
        Self {
            function,
            pre_execution_sites: Vec::new(),
            normal_terminals: Vec::new(),
            failure_sites: Vec::new(),
            exceptional_terminals: Vec::new(),
        }
    }

    pub(crate) fn function_id(&self) -> LirFunctionId {
        self.function
    }

    pub(crate) fn normal_terminals(&self) -> &[ValidatedNormalTerminal] {
        &self.normal_terminals
    }

    pub(crate) fn pre_execution_sites(&self) -> &[ValidatedPreExecutionCleanupSite] {
        &self.pre_execution_sites
    }

    pub(crate) fn failure_sites(&self) -> &[ValidatedFailureCleanupSite] {
        &self.failure_sites
    }

    pub(crate) fn exceptional_terminals(&self) -> &[ValidatedExceptionalTerminal] {
        &self.exceptional_terminals
    }
}

#[derive(Clone, Debug)]
pub(crate) struct OwnershipValidationReport {
    functions:
        cranelift_entity::SecondaryMap<LirFunctionId, Option<FunctionOwnershipValidationReport>>,
}

#[allow(dead_code)] // consumed by the sealed validated-LIR artifact in P7C
impl OwnershipValidationReport {
    pub(crate) fn function(
        &self,
        function: LirFunctionId,
    ) -> Option<&FunctionOwnershipValidationReport> {
        self.functions.get(function).and_then(Option::as_ref)
    }

    pub(crate) fn function_count(&self) -> usize {
        self.functions
            .values()
            .filter(|report| report.is_some())
            .count()
    }

    pub(crate) fn validate_module_consistency(&self, module: &LirModule) -> Result<()> {
        for (function, _) in module.functions.iter() {
            let report = self
                .function(function)
                .ok_or(OwnershipReportConsistencyError::MissingFunctionReport { function })?;
            if report.function_id() != function {
                return Err(
                    OwnershipReportConsistencyError::FunctionReportIdentityMismatch {
                        key: function,
                        actual: report.function_id(),
                    }
                    .into(),
                );
            }
        }
        for (function, report) in self.functions.iter() {
            if report.is_some() && module.functions.get(function).is_none() {
                return Err(
                    OwnershipReportConsistencyError::UnexpectedFunctionReport { function }.into(),
                );
            }
        }
        let actual = self.function_count();
        let expected = module.functions.len();
        if actual != expected {
            return Err(OwnershipReportConsistencyError::FunctionCountMismatch {
                expected,
                actual,
            }
            .into());
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub(crate) enum OwnershipReportConsistencyError {
    #[error("ownership report contains {actual} function reports, expected {expected}")]
    FunctionCountMismatch { expected: usize, actual: usize },
    #[error("ownership report is missing function {function:?}")]
    MissingFunctionReport { function: LirFunctionId },
    #[error("ownership report unexpectedly contains function {function:?}")]
    UnexpectedFunctionReport { function: LirFunctionId },
    #[error("ownership report key {key:?} contains report for {actual:?}")]
    FunctionReportIdentityMismatch {
        key: LirFunctionId,
        actual: LirFunctionId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnershipAuthorityRoot {
    Owned(OwnershipAtomId),
    ExternalParameter(u16),
    ImmortalStatic,
    StackEnvironment {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackEnvironmentSlot,
    },
    StackDictionary {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackDictionarySlot,
    },
    P0TaskImport(InstId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ResolvedBorrowAuthority {
    ImmortalStatic,
    Borrowed {
        root: OwnershipAuthorityRoot,
        region: BorrowRegionId,
    },
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LirOwnershipContractError {
    #[error(
        "ABI parameter {index} uses {ownership:?} with incompatible representation {representation:?} ({class:?})"
    )]
    InvalidParameterRepresentation {
        index: usize,
        ownership: ParameterOwnership,
        representation: crate::compiler::lowering_plan::RepresentationId,
        class: OwnershipClass,
    },
    #[error(
        "ABI result {index} uses {ownership:?} with incompatible representation {representation:?} ({class:?})"
    )]
    InvalidResultRepresentation {
        index: usize,
        ownership: ResultOwnership,
        representation: crate::compiler::lowering_plan::RepresentationId,
        class: OwnershipClass,
    },
    #[error("ABI result {index} uses unsupported interprocedural borrow source {borrow_source:?}")]
    UnsupportedBorrowSource {
        index: usize,
        borrow_source: BorrowSource,
    },
    #[error(
        "entry parameter {index} value {value:?} has ownership {actual:?}, expected {expected:?}"
    )]
    EntryParameterOwnershipMismatch {
        index: usize,
        value: ValueId,
        expected: ParameterOwnership,
        actual: ValueOwnership,
    },
    #[error("entry parameter {index} value {value:?} has invalid ownership atom {atom:?}")]
    EntryParameterAtomMismatch {
        index: usize,
        value: ValueId,
        atom: Option<OwnershipAtomId>,
    },
    #[error(
        "entry parameter {index} value {value:?} has borrow root {actual:?}, expected {expected:?}"
    )]
    EntryParameterBorrowSourceMismatch {
        index: usize,
        value: ValueId,
        expected: OwnershipAuthorityRoot,
        actual: OwnershipAuthorityRoot,
    },
    #[error(
        "call {instruction:?} argument {index} value {value:?} has ownership {actual:?}, expected {expected:?}"
    )]
    CallArgumentOwnershipMismatch {
        instruction: InstId,
        index: usize,
        value: ValueId,
        expected: ParameterOwnership,
        actual: ValueOwnership,
    },
    #[error("call {instruction:?} argument {index} value {value:?} has invalid atom {atom:?}")]
    CallArgumentAtomMismatch {
        instruction: InstId,
        index: usize,
        value: ValueId,
        atom: Option<OwnershipAtomId>,
    },
    #[error(
        "call {instruction:?} consumes ownership root {root:?} in argument slots {first_index} and {second_index}"
    )]
    ConsumedCallArgumentAliased {
        instruction: InstId,
        first_index: usize,
        second_index: usize,
        root: OwnershipAuthorityRoot,
    },
    #[error(
        "call {instruction:?} consumes root {root:?} in slot {consumed_index} while borrowing it in slot {borrowed_index}"
    )]
    ConsumedAndBorrowedAliasInSameCall {
        instruction: InstId,
        consumed_index: usize,
        borrowed_index: usize,
        root: OwnershipAuthorityRoot,
    },
    #[error(
        "consumed entry parameters {first_index} and {second_index} alias ownership root {root:?}"
    )]
    ConsumedEntryParametersAliased {
        first_index: usize,
        second_index: usize,
        root: OwnershipAuthorityRoot,
    },
    #[error(
        "call {instruction:?} result {index} value {value:?} has ownership {actual:?}, expected {expected:?}"
    )]
    CallResultOwnershipMismatch {
        instruction: InstId,
        index: usize,
        value: ValueId,
        expected: ResultOwnership,
        actual: ValueOwnership,
    },
    #[error("call {instruction:?} result {index} value {value:?} has invalid atom {atom:?}")]
    CallResultAtomMismatch {
        instruction: InstId,
        index: usize,
        value: ValueId,
        atom: Option<OwnershipAtomId>,
    },
    #[error(
        "call {instruction:?} borrowed result {index} value {value:?} does not preserve immortal-static authority"
    )]
    BorrowedCallResultStaticAuthorityMismatch {
        instruction: InstId,
        index: usize,
        value: ValueId,
    },
    #[error(
        "call {instruction:?} borrowed result {index} has root {actual:?}, expected {expected:?}"
    )]
    BorrowedCallResultRootMismatch {
        instruction: InstId,
        index: usize,
        expected: OwnershipAuthorityRoot,
        actual: OwnershipAuthorityRoot,
    },
    #[error(
        "call {instruction:?} borrowed result {index} has region {actual:?}, expected {expected:?}"
    )]
    BorrowedCallResultRegionMismatch {
        instruction: InstId,
        index: usize,
        expected: BorrowRegionId,
        actual: Option<BorrowRegionId>,
    },
    #[error(
        "call {instruction:?} produced results {first_result} and {second_result} share ownership atom {atom:?} without one authoritative logical bundle"
    )]
    ProducedCallResultsShareOwnership {
        instruction: InstId,
        first_result: usize,
        second_result: usize,
        atom: OwnershipAtomId,
    },
    #[error(
        "return in block {block:?} result {index} value {value:?} has ownership {actual:?}, expected {expected:?}"
    )]
    ReturnOwnershipMismatch {
        block: BlockId,
        index: usize,
        value: ValueId,
        expected: ResultOwnership,
        actual: ValueOwnership,
    },
    #[error("return in block {block:?} result {index} value {value:?} has invalid atom {atom:?}")]
    ReturnAtomMismatch {
        block: BlockId,
        index: usize,
        value: ValueId,
        atom: Option<OwnershipAtomId>,
    },
    #[error(
        "return in block {block:?} borrowed result {index} value {value:?} does not preserve immortal-static authority"
    )]
    BorrowedReturnStaticAuthorityMismatch {
        block: BlockId,
        index: usize,
        value: ValueId,
    },
    #[error(
        "return in block {block:?} borrowed result {index} has root {actual:?}, expected {expected:?}"
    )]
    BorrowedReturnLineageMismatch {
        block: BlockId,
        index: usize,
        expected: OwnershipAuthorityRoot,
        actual: OwnershipAuthorityRoot,
    },
    #[error("borrowed return references missing region {region:?}")]
    BorrowedReturnRegionMissing { region: BorrowRegionId },
    #[error(
        "return in block {block:?} borrowed result {index} has region {returned_region:?}, which is not the source region {source_region:?} or its descendant"
    )]
    BorrowedReturnRegionMismatch {
        block: BlockId,
        index: usize,
        source_region: BorrowRegionId,
        returned_region: BorrowRegionId,
    },
    #[error("borrow-region parent chain from {region:?} contains a cycle")]
    BorrowRegionParentCycle { region: BorrowRegionId },
    #[error(
        "borrow region {region:?} changes root from {expected:?} to {actual:?} along its parent chain"
    )]
    BorrowRegionParentChangesRoot {
        region: BorrowRegionId,
        expected: OwnershipAuthorityRoot,
        actual: OwnershipAuthorityRoot,
    },
    #[error(
        "return in block {block:?} produced results {first_result} and {second_result} share ownership atom {atom:?} without one authoritative logical bundle"
    )]
    ProducedReturnValuesShareOwnership {
        block: BlockId,
        first_result: usize,
        second_result: usize,
        atom: OwnershipAtomId,
    },
    #[error("produced value {value:?} with atom {atom:?} has no authoritative logical bundle")]
    ProducedResultBundleMissing {
        value: ValueId,
        atom: OwnershipAtomId,
    },
    #[error("return in block {block:?} lets stack environment/value {value:?} escape")]
    StackValueEscapesReturn { block: BlockId, value: ValueId },
    #[error(
        "value {value:?} claims static authority with representation {representation:?}, environment origin {environment_origin:?}, and atom origin {atom_origin:?}"
    )]
    StaticMetadataMismatch {
        value: ValueId,
        representation: crate::compiler::lowering_plan::RepresentationId,
        environment_origin: Option<EnvironmentOrigin>,
        atom_origin: Option<OwnershipAtomOrigin>,
    },
    #[error("value {value:?} references missing ownership atom {atom:?}")]
    MissingOwnershipAtom {
        value: ValueId,
        atom: OwnershipAtomId,
    },
    #[error("ownership atom {atom:?} references missing borrow region")]
    MissingBorrowRegion { atom: OwnershipAtomId },
    #[error("call {instruction:?} ownership slot count disagrees with the exact ABI")]
    CallOwnershipArityInvariant { instruction: InstId },
    #[error("entry ownership slot count differs: {values} values for {contracts} ABI parameters")]
    EntryOwnershipArityInvariant { values: usize, contracts: usize },
    #[error(
        "return in block {block:?} ownership slot count differs: {values} values for {contracts} ABI results"
    )]
    ReturnOwnershipArityInvariant {
        block: BlockId,
        values: usize,
        contracts: usize,
    },
    #[error(
        "ownership helper {helper} received {values} values for {contracts} ownership contracts"
    )]
    OwnershipHelperArityInvariant {
        helper: &'static str,
        values: usize,
        contracts: usize,
    },
    #[error("semantic CFG edge {edge:?} requires an ownership edge plan")]
    MissingOwnershipEdgePlan { edge: CfgEdgeId },
    #[error("semantic CFG edge {edge:?} has an unexpected ownership edge plan")]
    UnexpectedOwnershipEdgePlan { edge: CfgEdgeId },
    #[error("semantic CFG edge {edge:?} has duplicate ownership edge plans")]
    DuplicateOwnershipEdgePlan { edge: CfgEdgeId },
    #[error(
        "ownership edge {edge:?} targets {actual:?}, expected semantic destination {expected:?}"
    )]
    OwnershipEdgeDestinationMismatch {
        edge: CfgEdgeId,
        expected: BlockId,
        actual: BlockId,
    },
    #[error("ownership actions for semantic CFG edge {edge:?} do not match the derived actions")]
    OwnershipEdgeActionMismatch { edge: CfgEdgeId },
    #[error("ownership edge plan {edge:?} does not name a semantic CFG edge")]
    OrphanOwnershipEdgePlan { edge: CfgEdgeId },
    #[error("ownership phi {phi:?} has no owned result atom")]
    MissingOwnershipPhi { phi: OwnershipPhiId },
    #[error("ownership phi {phi:?} is not attached to a destination ownership bundle")]
    OrphanOwnershipPhi { phi: OwnershipPhiId },
    #[error("ownership phi {phi:?} result atom does not refer back to the same phi")]
    OwnershipPhiResultMismatch { phi: OwnershipPhiId },
    #[error("ownership phi {phi:?} has no unique semantic destination")]
    OwnershipPhiDestinationAmbiguous { phi: OwnershipPhiId },
    #[error("ownership phi {phi:?} is missing incoming edge {edge:?}")]
    MissingOwnershipPhiIncoming {
        phi: OwnershipPhiId,
        edge: CfgEdgeId,
    },
    #[error("ownership phi {phi:?} has unexpected incoming edge {edge:?}")]
    UnexpectedOwnershipPhiIncoming {
        phi: OwnershipPhiId,
        edge: CfgEdgeId,
    },
    #[error("ownership phi {phi:?} has duplicate incoming edge {edge:?}")]
    DuplicateOwnershipPhiIncoming {
        phi: OwnershipPhiId,
        edge: CfgEdgeId,
    },
    #[error("ownership phi {phi:?} incoming atom disagrees on edge {edge:?}")]
    OwnershipPhiIncomingAtomMismatch {
        phi: OwnershipPhiId,
        edge: CfgEdgeId,
    },
    #[error("ownership phi {phi:?} representation disagrees with its destination")]
    OwnershipPhiRepresentationMismatch { phi: OwnershipPhiId },
    #[error("ownership join on edge {edge:?} has unsupported authority: {reason}")]
    UnsupportedOwnershipJoin {
        edge: CfgEdgeId,
        reason: &'static str,
    },
    #[error(
        "ownership join on edge {edge:?} parameter {parameter} maps {source_ownership:?} to {destination_ownership:?}"
    )]
    OwnershipJoinDispositionMismatch {
        edge: CfgEdgeId,
        parameter: usize,
        source_ownership: ValueOwnership,
        destination_ownership: ValueOwnership,
    },
    #[error(
        "ownership join on edge {edge:?} parameter {parameter} has incompatible physical representations"
    )]
    OwnershipJoinRepresentationMismatch { edge: CfgEdgeId, parameter: usize },
    #[error(
        "borrowed ownership join on edge {edge:?} parameter {parameter} changes region {source_region:?} to {destination_region:?}"
    )]
    BorrowedOwnershipJoinMismatch {
        edge: CfgEdgeId,
        parameter: usize,
        source_region: BorrowRegionId,
        destination_region: BorrowRegionId,
    },
    #[error(
        "owned ownership join on edge {edge:?} parameter {parameter} changes atom {source_atom:?} to {destination_atom:?} without a phi"
    )]
    OwnedOwnershipJoinMismatch {
        edge: CfgEdgeId,
        parameter: usize,
        source_atom: OwnershipAtomId,
        destination_atom: OwnershipAtomId,
    },
    #[error("owned atom {atom:?} is unavailable at instruction {instruction:?} in block {block:?}")]
    OwnedAtomUnavailableAtUse {
        block: BlockId,
        instruction: InstId,
        atom: OwnershipAtomId,
    },
    #[error("owned atom {atom:?} is acquired twice at instruction {instruction:?}")]
    OwnedAtomAcquiredTwice {
        instruction: InstId,
        atom: OwnershipAtomId,
    },
    #[error("owned atom {atom:?} is consumed while unavailable at instruction {instruction:?}")]
    OwnedAtomConsumedTwice {
        instruction: InstId,
        atom: OwnershipAtomId,
    },
    #[error(
        "borrowed value {value:?} used at instruction {instruction:?} has unavailable owned root {root:?}"
    )]
    OwnedBorrowRootUnavailable {
        instruction: InstId,
        value: ValueId,
        root: OwnershipAtomId,
    },
    #[error(
        "borrowed value {value:?} used at instruction {instruction:?} has unavailable stack root {root:?}"
    )]
    StackBorrowRootUnavailable {
        instruction: InstId,
        value: ValueId,
        root: BorrowRoot,
    },
    #[error("borrow region {region:?} contains a parent cycle at instruction {instruction:?}")]
    BorrowRegionCycle {
        instruction: InstId,
        region: BorrowRegionId,
    },
    #[error(
        "borrow region {region:?} changes root from {expected:?} to {actual:?} at instruction {instruction:?}"
    )]
    BorrowRegionRootMismatch {
        instruction: InstId,
        region: BorrowRegionId,
        expected: BorrowRoot,
        actual: BorrowRoot,
    },
    #[error("instruction {instruction:?} in block {block:?} has an invalid ownership transition")]
    InstructionOwnershipTransitionMismatch { block: BlockId, instruction: InstId },
    #[error("semantic edge {edge:?} does not transfer live owned atom {atom:?}")]
    LiveOwnershipNotTransferred {
        edge: CfgEdgeId,
        atom: OwnershipAtomId,
    },
    #[error("semantic edge {edge:?} does not provide destination owned atom {atom:?}")]
    DestinationOwnershipNotProvided {
        edge: CfgEdgeId,
        atom: OwnershipAtomId,
    },
    #[error("semantic edge {edge:?} transfers source owned atom {atom:?} more than once")]
    OwnershipTransferredTwice {
        edge: CfgEdgeId,
        atom: OwnershipAtomId,
    },
    #[error(
        "ownership frames disagree at block {block:?} between edges {first_edge:?} and {second_edge:?}"
    )]
    OwnershipFrameMismatchAtBlock {
        block: BlockId,
        first_edge: CfgEdgeId,
        second_edge: CfgEdgeId,
        first_atoms: Vec<OwnershipAtomId>,
        second_atoms: Vec<OwnershipAtomId>,
    },
    #[error(
        "ownership acquisition order disagrees at block {block:?} between edges {first_edge:?} and {second_edge:?}"
    )]
    OwnershipAcquisitionOrderMismatch {
        block: BlockId,
        first_edge: CfgEdgeId,
        second_edge: CfgEdgeId,
        first_order: Vec<OwnershipAtomId>,
        second_order: Vec<OwnershipAtomId>,
    },
    #[error("ownership loop does not converge at block {block:?} on edge {edge:?}")]
    LoopOwnershipDoesNotConverge { block: BlockId, edge: CfgEdgeId },
    #[error("return in block {block:?} leaves live ownership atoms {atoms:?}")]
    ReturnLeavesLiveOwnership {
        block: BlockId,
        atoms: Vec<OwnershipAtomId>,
    },
    #[error(
        "consumed value {value:?} is not an authorized inactive atom-free sum companion on edge {edge:?}"
    )]
    InvalidConsumedPoisonCompanion { edge: CfgEdgeId, value: ValueId },
    #[error("cleanup plan {plan:?} is missing")]
    MissingCleanupPlan { plan: CleanupPlanId },
    #[error("cleanup plan {plan:?} contains duplicate action {action:?}")]
    DuplicateCleanupAction {
        plan: CleanupPlanId,
        action: CleanupAction,
    },
    #[error("cleanup plans {first:?} and {second:?} contain identical action sequences")]
    DuplicateCleanupPlan {
        first: CleanupPlanId,
        second: CleanupPlanId,
    },
    #[error("cleanup plan {plan:?} is not referenced by a validated program point")]
    OrphanCleanupPlan { plan: CleanupPlanId },
    #[error("cleanup plan {plan:?} uses a non-owned or missing atom {atom:?}")]
    CleanupPlanContainsNonOwnedAtom {
        plan: CleanupPlanId,
        atom: OwnershipAtomId,
    },
    #[error("cleanup plan {plan:?} references a missing or mismatched resource")]
    CleanupActionReferencesMissingResource { plan: CleanupPlanId },
    #[error(
        "cleanup plan {plan:?} is an interned empty plan; empty cleanup is represented by None"
    )]
    NonCanonicalEmptyCleanup { plan: CleanupPlanId },
    #[error("cleanup plan {plan:?} does not match the canonical frame at block {block:?}")]
    StoredCleanupPlanMismatch {
        block: BlockId,
        plan: CleanupPlanId,
        expected: Vec<CleanupAction>,
        actual: Vec<CleanupAction>,
    },
    #[error(
        "cleanup frames disagree at block {block:?} between edges {first_edge:?} and {second_edge:?}"
    )]
    CleanupFrameMismatchAtBlock {
        block: BlockId,
        first_edge: CfgEdgeId,
        second_edge: CfgEdgeId,
        first: Vec<CleanupAction>,
        second: Vec<CleanupAction>,
    },
    #[error("cleanup loop does not converge at block {block:?} on edge {edge:?}")]
    LoopCleanupDoesNotConverge { block: BlockId, edge: CfgEdgeId },
    #[error("cleanup action {action:?} is acquired twice at instruction {instruction:?}")]
    CleanupObligationAcquiredTwice {
        instruction: InstId,
        action: CleanupAction,
    },
    #[error("cleanup action {action:?} is unavailable at instruction {instruction:?}")]
    CleanupObligationUnavailable {
        instruction: InstId,
        action: CleanupAction,
    },
    #[error("return in block {block:?} leaves cleanup actions {actions:?}")]
    ReturnLeavesCleanupObligations {
        block: BlockId,
        actions: Vec<CleanupAction>,
    },
    #[error(
        "failure site in block {block:?} at instruction {instruction:?} was reported more than once"
    )]
    DuplicateFailureSite {
        block: BlockId,
        instruction: Option<InstId>,
    },
    #[error("infallible instruction {instruction:?} in block {block:?} has a failure site")]
    InfallibleInstructionHasFailureSite { block: BlockId, instruction: InstId },
    #[error("failable instruction {instruction:?} in block {block:?} is missing its failure site")]
    MissingFailureSite { block: BlockId, instruction: InstId },
    #[error("failure site for instruction {instruction:?} in block {block:?} has wrong atomicity")]
    FailureAtomicityMismatch { block: BlockId, instruction: InstId },
    #[error("exceptional terminal in block {block:?} is missing its terminal policy")]
    MissingExceptionalTerminalPolicy { block: BlockId },
    #[error("normal terminal in block {block:?} is missing its validated terminal fact")]
    MissingNormalTerminalFact { block: BlockId },
    #[error("terminal in block {block:?} has an inconsistent normal terminal fact")]
    NormalTerminalFactMismatch { block: BlockId },
    #[error("exceptional terminal in block {block:?} has the wrong terminal policy")]
    ExceptionalTerminalPolicyMismatch { block: BlockId },
    #[error("fatal terminal in block {block:?} has recoverable cleanup authority")]
    FatalTerminalHasRecoverableCleanup { block: BlockId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum CleanupObligation {
    OwnedAtom(OwnershipAtomId),
    StackEnvironmentLifetime(StackEnvironmentSlot),
    RawHeapDictionary {
        allocation: InstId,
        cleanup: DictionaryCleanupPlanId,
    },
    StackDictionaryContents {
        slot: StackDictionarySlot,
        cleanup: DictionaryCleanupPlanId,
    },
    StackDictionaryLifetime(StackDictionarySlot),
}

impl CleanupObligation {
    fn action(self) -> CleanupAction {
        match self {
            Self::OwnedAtom(atom) => CleanupAction::ReleaseAtom(atom),
            Self::StackEnvironmentLifetime(slot) => CleanupAction::EndStackLifetime(slot),
            Self::RawHeapDictionary {
                allocation,
                cleanup,
            } => CleanupAction::DestroyRawDictionary {
                allocation,
                cleanup,
            },
            Self::StackDictionaryContents { slot, cleanup } => {
                CleanupAction::DestroyStackDictionary { slot, cleanup }
            }
            Self::StackDictionaryLifetime(slot) => CleanupAction::EndStackDictionaryLifetime(slot),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CfgOwnershipFrame {
    live_owned: HashSet<OwnershipAtomId>,
    acquisition_order: Vec<CleanupObligation>,
    active_stack_roots: HashSet<BorrowRoot>,
}

impl CfgOwnershipFrame {
    fn owned_acquisition_order(&self) -> Vec<OwnershipAtomId> {
        self.acquisition_order
            .iter()
            .filter_map(|obligation| match obligation {
                CleanupObligation::OwnedAtom(atom) => Some(*atom),
                _ => None,
            })
            .collect()
    }

    fn cleanup_actions(&self) -> Vec<CleanupAction> {
        self.acquisition_order
            .iter()
            .rev()
            .copied()
            .map(CleanupObligation::action)
            .collect()
    }

    fn validate_invariant(&self) -> Result<()> {
        let obligations = self
            .acquisition_order
            .iter()
            .copied()
            .collect::<HashSet<_>>();
        if obligations.len() != self.acquisition_order.len() {
            return Err(anyhow!(
                "canonical cleanup frame contains a duplicate obligation"
            ));
        }
        let ordered = self
            .owned_acquisition_order()
            .into_iter()
            .collect::<HashSet<_>>();
        if ordered != self.live_owned {
            return Err(anyhow!(
                "canonical ownership frame set/order invariant failed"
            ));
        }
        Ok(())
    }

    fn acquire(&mut self, instruction: InstId, atom: OwnershipAtomId) -> Result<()> {
        if !self.live_owned.insert(atom) {
            return Err(
                LirOwnershipContractError::OwnedAtomAcquiredTwice { instruction, atom }.into(),
            );
        }
        self.acquisition_order
            .push(CleanupObligation::OwnedAtom(atom));
        self.validate_invariant()
    }

    fn consume(&mut self, instruction: InstId, atom: OwnershipAtomId) -> Result<usize> {
        if !self.live_owned.remove(&atom) {
            return Err(
                LirOwnershipContractError::OwnedAtomConsumedTwice { instruction, atom }.into(),
            );
        }
        let position = self
            .acquisition_order
            .iter()
            .position(|candidate| *candidate == CleanupObligation::OwnedAtom(atom))
            .ok_or_else(|| anyhow!("live ownership atom is absent from acquisition order"))?;
        self.acquisition_order.remove(position);
        self.validate_invariant()?;
        Ok(position)
    }

    fn rename(
        &mut self,
        edge: CfgEdgeId,
        source: OwnershipAtomId,
        destination: OwnershipAtomId,
    ) -> Result<()> {
        if source == destination {
            if !self.live_owned.contains(&source) {
                return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                    edge,
                    atom: source,
                }
                .into());
            }
            return Ok(());
        }
        if !self.live_owned.remove(&source) {
            return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                edge,
                atom: source,
            }
            .into());
        }
        if !self.live_owned.insert(destination) {
            return Err(LirOwnershipContractError::OwnershipTransferredTwice {
                edge,
                atom: destination,
            }
            .into());
        }
        let position = self
            .acquisition_order
            .iter()
            .position(|candidate| *candidate == CleanupObligation::OwnedAtom(source))
            .ok_or_else(|| anyhow!("renamed ownership atom is absent from acquisition order"))?;
        self.acquisition_order[position] = CleanupObligation::OwnedAtom(destination);
        self.validate_invariant()
    }

    fn acquire_obligation(
        &mut self,
        instruction: InstId,
        obligation: CleanupObligation,
    ) -> Result<()> {
        if self.acquisition_order.contains(&obligation) {
            return Err(LirOwnershipContractError::CleanupObligationAcquiredTwice {
                instruction,
                action: obligation.action(),
            }
            .into());
        }
        self.acquisition_order.push(obligation);
        self.validate_invariant()
    }

    fn consume_obligation(
        &mut self,
        instruction: InstId,
        obligation: CleanupObligation,
    ) -> Result<usize> {
        let Some(position) = self
            .acquisition_order
            .iter()
            .position(|candidate| *candidate == obligation)
        else {
            return Err(LirOwnershipContractError::CleanupObligationUnavailable {
                instruction,
                action: obligation.action(),
            }
            .into());
        };
        self.acquisition_order.remove(position);
        self.validate_invariant()?;
        Ok(position)
    }
}

#[derive(Clone, Debug)]
struct SemanticOwnershipEdge {
    id: CfgEdgeId,
    physical_target: BlockId,
    source_arguments: Vec<ValueId>,
    destination: BlockId,
    destination_arguments: Vec<ValueId>,
    trampoline: Option<BlockId>,
}

fn semantic_ownership_edges(function: &LirFunction) -> Result<Vec<SemanticOwnershipEdge>> {
    let mut predecessor_counts = HashMap::<BlockId, usize>::new();
    for (_, block) in function.blocks.iter() {
        if let Some(terminator) = &block.terminator {
            for (successor, _) in semantic_successor_edges(&terminator.operation) {
                *predecessor_counts.entry(successor).or_default() += 1;
            }
        }
    }

    let mut edges = Vec::new();
    let mut collapsed_trampolines = HashSet::new();
    for (source, block) in function.blocks.iter() {
        if matches!(block.origin, BlockOrigin::OwnershipTrampoline { .. }) {
            continue;
        }
        let Some(terminator) = &block.terminator else {
            continue;
        };
        for (successor_ordinal, (physical_target, source_arguments)) in
            semantic_successor_edges(&terminator.operation)
                .into_iter()
                .enumerate()
        {
            let successor_ordinal = u16::try_from(successor_ordinal)
                .map_err(|_| anyhow!("CFG successor ordinal exceeds u16"))?;
            let id = CfgEdgeId {
                source,
                successor_ordinal,
            };
            let physical = function.blocks.get(physical_target).ok_or_else(|| {
                anyhow!("semantic ownership edge targets a missing physical block")
            })?;
            let (destination, destination_arguments, trampoline) = match physical.origin {
                BlockOrigin::OwnershipTrampoline {
                    original_edge,
                    destination,
                } => {
                    if original_edge != id
                        || predecessor_counts
                            .get(&physical_target)
                            .copied()
                            .unwrap_or(0)
                            != 1
                        || source_arguments.len() != physical.params.len()
                    {
                        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                            edge: id,
                            reason: "malformed ownership trampoline identity or input shape",
                        }
                        .into());
                    }
                    let trampoline_terminator = physical.terminator.as_ref().ok_or_else(|| {
                        anyhow!("ownership trampoline is missing its forwarding terminator")
                    })?;
                    let trampoline_edges =
                        semantic_successor_edges(&trampoline_terminator.operation);
                    let [(forwarded_destination, forwarded_arguments)] =
                        trampoline_edges.as_slice()
                    else {
                        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                            edge: id,
                            reason: "ownership trampoline is not single-successor",
                        }
                        .into());
                    };
                    if *forwarded_destination != destination
                        || forwarded_arguments.len()
                            != function
                                .blocks
                                .get(destination)
                                .ok_or_else(|| {
                                    anyhow!("ownership trampoline names a missing destination")
                                })?
                                .params
                                .len()
                    {
                        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                            edge: id,
                            reason: "ownership trampoline destination or output shape differs",
                        }
                        .into());
                    }
                    collapsed_trampolines.insert(physical_target);
                    (
                        destination,
                        forwarded_arguments.to_vec(),
                        Some(physical_target),
                    )
                }
                BlockOrigin::Semantic | BlockOrigin::CleanupPad { .. } => {
                    (physical_target, source_arguments.to_vec(), None)
                }
            };
            edges.push(SemanticOwnershipEdge {
                id,
                physical_target,
                source_arguments: source_arguments.to_vec(),
                destination,
                destination_arguments,
                trampoline,
            });
        }
    }

    for (block, data) in function.blocks.iter() {
        if matches!(data.origin, BlockOrigin::OwnershipTrampoline { .. })
            && !collapsed_trampolines.contains(&block)
        {
            return Err(anyhow!(
                "ownership trampoline block {} is not the physical target of its semantic edge",
                block.as_u32()
            ));
        }
    }
    edges.sort_by_key(|edge| edge.id);
    Ok(edges)
}

fn owned_phi_for_atom(function: &LirFunction, atom: OwnershipAtomId) -> Option<OwnershipPhiId> {
    match function.ownership_provenance.atoms.get(atom)?.origin {
        OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::OwnershipPhi(phi),
            ..
        } => Some(phi),
        _ => None,
    }
}

fn exact_source_bundle(
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    parameter: usize,
    atom: OwnershipAtomId,
) -> Result<crate::lir::ids::ValueBundleId> {
    let mut candidates =
        function
            .ownership_provenance
            .bundles
            .iter()
            .filter_map(|(bundle_id, bundle)| {
                (bundle.values.as_slice() == edge.source_arguments.as_slice()
                    && bundle.ownership_atom.expand() == Some(atom)
                    && bundle
                        .field_atoms
                        .get(parameter)
                        .and_then(|field| field.expand())
                        == Some(atom))
                .then_some(bundle_id)
            });
    let Some(candidate) = candidates.next() else {
        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
            edge: edge.id,
            reason: "promotion source has no authoritative exact bundle",
        }
        .into());
    };
    if candidates.next().is_some() {
        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
            edge: edge.id,
            reason: "promotion source has ambiguous bundle authority",
        }
        .into());
    }
    Ok(candidate)
}

fn derive_ownership_edge_actions(
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
) -> Result<Vec<EdgeOwnershipAction>> {
    derive_ownership_edge_actions_under(function, edge, PlanAuthority::Legacy)
}

fn derive_ownership_edge_actions_under(
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    _authority: PlanAuthority<'_>,
) -> Result<Vec<EdgeOwnershipAction>> {
    let destination = function
        .blocks
        .get(edge.destination)
        .ok_or_else(|| anyhow!("semantic ownership edge has a missing destination"))?;
    if edge.destination_arguments.len() != destination.params.len()
        || edge.source_arguments.len()
            != function
                .blocks
                .get(edge.physical_target)
                .ok_or_else(|| anyhow!("semantic ownership edge has a missing physical target"))?
                .params
                .len()
    {
        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
            edge: edge.id,
            reason: "semantic edge argument arity differs from its physical or logical target",
        }
        .into());
    }

    let mut required = Vec::new();
    if let Some(trampoline) = edge.trampoline {
        let forwarding_arguments = &function
            .blocks
            .get(trampoline)
            .ok_or_else(|| anyhow!("semantic ownership edge names a missing trampoline"))?
            .params;
        for (parameter, (&forwarded, &after)) in forwarding_arguments
            .iter()
            .zip(&edge.destination_arguments)
            .enumerate()
        {
            if forwarded == after {
                continue;
            }
            let before = edge.source_arguments[parameter];
            let before_data = function
                .values
                .get(before)
                .ok_or_else(|| anyhow!("ownership edge names a missing source value"))?;
            let after_data = function
                .values
                .get(after)
                .ok_or_else(|| anyhow!("ownership edge names a missing promoted value"))?;
            let source_atom = before_data.ownership_atom.expand().ok_or(
                LirOwnershipContractError::UnsupportedOwnershipJoin {
                    edge: edge.id,
                    reason: "promotion source has no ownership atom",
                },
            )?;
            let result_atom = after_data.ownership_atom.expand().ok_or(
                LirOwnershipContractError::UnsupportedOwnershipJoin {
                    edge: edge.id,
                    reason: "promotion result has no ownership atom",
                },
            )?;
            let source_metadata = function
                .ownership_provenance
                .atoms
                .get(source_atom)
                .ok_or_else(|| anyhow!("promotion source names a missing ownership atom"))?;
            let result_metadata = function
                .ownership_provenance
                .atoms
                .get(result_atom)
                .ok_or_else(|| anyhow!("promotion result names a missing ownership atom"))?;
            let OwnershipAtomOrigin::Borrowed {
                region: source_region,
            } = source_metadata.origin
            else {
                return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                    edge: edge.id,
                    reason: "promotion source atom is not borrowed",
                }
                .into());
            };
            if !matches!(
                result_metadata.origin,
                OwnershipAtomOrigin::Owned {
                    source: OwnershipAtomSource::Retain,
                    ..
                }
            ) || before_data.representation != after_data.representation
            {
                return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                    edge: edge.id,
                    reason: "promotion result is not an exact representation-matched Retain",
                }
                .into());
            }
            required.push(EdgeOwnershipAction::PromoteBorrowToOwned {
                source_bundle: exact_source_bundle(function, edge, parameter, source_atom)?,
                source_atom,
                source_region,
                result_atom,
                destination_parameter: u16::try_from(parameter)
                    .map_err(|_| anyhow!("destination parameter exceeds u16"))?,
            });
        }
        if required.is_empty() {
            return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                edge: edge.id,
                reason: "ownership trampoline contains no derived promotion",
            }
            .into());
        }
    }

    for (parameter, (&argument, &destination_parameter)) in edge
        .destination_arguments
        .iter()
        .zip(&destination.params)
        .enumerate()
    {
        #[cfg(test)]
        if let PlanAuthority::G3(r) = _authority {
            if r.kc_lane(function, edge, parameter)? {
                continue;
            }
        }
        let argument_data = function
            .values
            .get(argument)
            .ok_or_else(|| anyhow!("semantic ownership edge names a missing argument value"))?;
        let destination_data = function
            .values
            .get(destination_parameter)
            .ok_or_else(|| anyhow!("semantic ownership edge names a missing parameter value"))?;
        if argument_data.representation != destination_data.representation
            || argument_data.lir_type != destination_data.lir_type
        {
            return Err(
                LirOwnershipContractError::OwnershipJoinRepresentationMismatch {
                    edge: edge.id,
                    parameter,
                }
                .into(),
            );
        }
        // Logical callable and aggregate bundles can carry ownership on one
        // managed physical component while companion scalars (notably the
        // FunctionRef) retain the bundle's ownership disposition without an
        // independent atom. Inactive materialized-sum scalar fields may also
        // be marked Consumed on the source path before joining a trivial
        // destination slot. Those atom-free, non-environment companions are
        // shape-checked by the bundle validator and must not create a second
        // edge obligation.
        if argument_data.ownership_atom.is_none()
            && destination_data.ownership_atom.is_none()
            && !matches!(
                argument_data.lir_type,
                crate::lir::types::LirType::EnvironmentRef
                    | crate::lir::types::LirType::DroppingEnvironmentRef
            )
            && !matches!(argument_data.ownership, ValueOwnership::Owned { .. })
            && !matches!(
                destination_data.ownership,
                ValueOwnership::Consumed | ValueOwnership::Owned { .. }
            )
        {
            continue;
        }
        match (argument_data.ownership, destination_data.ownership) {
            (ValueOwnership::Trivial, ValueOwnership::Trivial) => {
                if argument_data.ownership_atom.is_some()
                    || destination_data.ownership_atom.is_some()
                {
                    return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "trivial edge component carries an ownership atom",
                    }
                    .into());
                }
            }
            (ValueOwnership::Static, ValueOwnership::Static) => {
                for atom in [
                    argument_data.ownership_atom.expand(),
                    destination_data.ownership_atom.expand(),
                ]
                .into_iter()
                .flatten()
                {
                    let metadata = function
                        .ownership_provenance
                        .atoms
                        .get(atom)
                        .ok_or_else(|| anyhow!("static edge names a missing ownership atom"))?;
                    if !matches!(metadata.origin, OwnershipAtomOrigin::ImmortalStatic) {
                        return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                            edge: edge.id,
                            reason: "static edge component lacks immortal-static atom authority",
                        }
                        .into());
                    }
                }
            }
            (ValueOwnership::Borrowed { .. }, ValueOwnership::Borrowed { .. }) => {
                let source_atom = argument_data.ownership_atom.expand().ok_or(
                    LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "borrowed source component has no atom",
                    },
                )?;
                let destination_atom = destination_data.ownership_atom.expand().ok_or(
                    LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "borrowed destination component has no atom",
                    },
                )?;
                let source_metadata = function
                    .ownership_provenance
                    .atoms
                    .get(source_atom)
                    .ok_or_else(|| anyhow!("borrowed edge names a missing source atom"))?;
                let destination_metadata = function
                    .ownership_provenance
                    .atoms
                    .get(destination_atom)
                    .ok_or_else(|| anyhow!("borrowed edge names a missing destination atom"))?;
                let (
                    OwnershipAtomOrigin::Borrowed {
                        region: source_region,
                    },
                    OwnershipAtomOrigin::Borrowed {
                        region: destination_region,
                    },
                ) = (source_metadata.origin, destination_metadata.origin)
                else {
                    return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "borrowed edge component atom is not backed by a region",
                    }
                    .into());
                };
                let source_root = function
                    .ownership_provenance
                    .regions
                    .get(source_region)
                    .ok_or_else(|| anyhow!("borrowed edge names a missing source region"))?
                    .root;
                let destination_root = function
                    .ownership_provenance
                    .regions
                    .get(destination_region)
                    .ok_or_else(|| anyhow!("borrowed edge names a missing destination region"))?
                    .root;
                if source_region != destination_region || source_root != destination_root {
                    return Err(LirOwnershipContractError::BorrowedOwnershipJoinMismatch {
                        edge: edge.id,
                        parameter,
                        source_region,
                        destination_region,
                    }
                    .into());
                }
            }
            (ValueOwnership::Owned { .. }, ValueOwnership::Owned { .. }) => {
                let source_atom = argument_data.ownership_atom.expand().ok_or(
                    LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "owned source component has no atom",
                    },
                )?;
                let destination_atom = destination_data.ownership_atom.expand().ok_or(
                    LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "owned destination component has no atom",
                    },
                )?;
                let source_metadata = function
                    .ownership_provenance
                    .atoms
                    .get(source_atom)
                    .ok_or_else(|| anyhow!("owned edge names a missing source atom"))?;
                if !matches!(source_metadata.origin, OwnershipAtomOrigin::Owned { .. }) {
                    return Err(LirOwnershipContractError::UnsupportedOwnershipJoin {
                        edge: edge.id,
                        reason: "owned source component atom is not owned",
                    }
                    .into());
                }
                if owned_phi_for_atom(function, destination_atom).is_some() {
                    if source_atom != destination_atom {
                        required.push(EdgeOwnershipAction::MoveOwnedIntoPhi {
                            source_atom,
                            result_phi: destination_atom,
                            destination_parameter: u16::try_from(parameter)
                                .map_err(|_| anyhow!("destination parameter exceeds u16"))?,
                        });
                    }
                } else if source_atom != destination_atom {
                    return Err(LirOwnershipContractError::OwnedOwnershipJoinMismatch {
                        edge: edge.id,
                        parameter,
                        source_atom,
                        destination_atom,
                    }
                    .into());
                }
            }
            _ => {
                return Err(
                    LirOwnershipContractError::OwnershipJoinDispositionMismatch {
                        edge: edge.id,
                        parameter,
                        source_ownership: argument_data.ownership,
                        destination_ownership: destination_data.ownership,
                    }
                    .into(),
                );
            }
        }
    }
    required.sort_by_key(edge_action_key);
    Ok(required)
}

fn validate_exact_ownership_edges_and_phis(function: &LirFunction) -> Result<()> {
    validate_exact_ownership_edges_and_phis_under(function, PlanAuthority::Legacy)
}

fn validate_exact_ownership_edges_and_phis_under(
    function: &LirFunction,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    let semantic_edges = semantic_ownership_edges(function)?;
    let edge_by_id = semantic_edges
        .iter()
        .map(|edge| (edge.id, edge))
        .collect::<HashMap<_, _>>();
    let mut plans = HashMap::new();
    for plan in &function.ownership_provenance.edge_plans {
        if plans.insert(plan.edge, plan).is_some() {
            return Err(
                LirOwnershipContractError::DuplicateOwnershipEdgePlan { edge: plan.edge }.into(),
            );
        }
        if !edge_by_id.contains_key(&plan.edge) {
            return Err(
                LirOwnershipContractError::OrphanOwnershipEdgePlan { edge: plan.edge }.into(),
            );
        }
    }

    for edge in &semantic_edges {
        let required = derive_ownership_edge_actions_dispatch(function, edge, _authority)?;
        match (required.is_empty(), plans.get(&edge.id).copied()) {
            (true, None) => {}
            (true, Some(_)) => {
                return Err(LirOwnershipContractError::UnexpectedOwnershipEdgePlan {
                    edge: edge.id,
                }
                .into());
            }
            (false, None) => {
                return Err(
                    LirOwnershipContractError::MissingOwnershipEdgePlan { edge: edge.id }.into(),
                );
            }
            (false, Some(plan)) => {
                if plan.destination != edge.destination {
                    return Err(
                        LirOwnershipContractError::OwnershipEdgeDestinationMismatch {
                            edge: edge.id,
                            expected: edge.destination,
                            actual: plan.destination,
                        }
                        .into(),
                    );
                }
                if plan.actions != required {
                    return Err(LirOwnershipContractError::OwnershipEdgeActionMismatch {
                        edge: edge.id,
                    }
                    .into());
                }
            }
        }
    }

    let mut phi_result_owners = HashMap::<OwnershipPhiId, Vec<OwnershipAtomId>>::new();
    for (atom, metadata) in function.ownership_provenance.atoms.iter() {
        if let OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::OwnershipPhi(phi),
            ..
        } = metadata.origin
        {
            phi_result_owners.entry(phi).or_default().push(atom);
        }
    }

    for (phi_id, phi) in function.ownership_provenance.phis.iter() {
        if phi_result_owners.get(&phi_id).map(Vec::as_slice) != Some([phi.result].as_slice()) {
            return Err(
                LirOwnershipContractError::OwnershipPhiResultMismatch { phi: phi_id }.into(),
            );
        }
        let Some(result_metadata) = function.ownership_provenance.atoms.get(phi.result) else {
            return Err(LirOwnershipContractError::MissingOwnershipPhi { phi: phi_id }.into());
        };
        let Some(result_representation) = result_metadata.representation else {
            return Err(
                LirOwnershipContractError::OwnershipPhiRepresentationMismatch { phi: phi_id }
                    .into(),
            );
        };
        if !matches!(
            result_metadata.origin,
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::OwnershipPhi(actual),
                ..
            } if actual == phi_id
        ) {
            return Err(
                LirOwnershipContractError::OwnershipPhiResultMismatch { phi: phi_id }.into(),
            );
        }
        if !phi
            .incoming
            .windows(2)
            .all(|pair| pair[0].edge < pair[1].edge)
        {
            let duplicate = phi
                .incoming
                .windows(2)
                .find(|pair| pair[0].edge == pair[1].edge)
                .map(|pair| pair[0].edge);
            if let Some(edge) = duplicate {
                return Err(LirOwnershipContractError::DuplicateOwnershipPhiIncoming {
                    phi: phi_id,
                    edge,
                }
                .into());
            }
            return Err(anyhow!(
                "ownership phi incoming edges are not canonically ordered"
            ));
        }

        let mut destinations = HashSet::new();
        let mut destination_parameters = HashSet::new();
        for plan in &function.ownership_provenance.edge_plans {
            for action in &plan.actions {
                if let EdgeOwnershipAction::MoveOwnedIntoPhi {
                    result_phi,
                    destination_parameter,
                    ..
                } = *action
                    && result_phi == phi.result
                {
                    destinations.insert(plan.destination);
                    destination_parameters.insert(destination_parameter);
                }
            }
        }
        let destinations = destinations.iter().copied().collect::<Vec<_>>();
        let [destination] = destinations.as_slice() else {
            if destinations.is_empty() {
                return Err(LirOwnershipContractError::OrphanOwnershipPhi { phi: phi_id }.into());
            }
            return Err(
                LirOwnershipContractError::OwnershipPhiDestinationAmbiguous { phi: phi_id }.into(),
            );
        };
        let destination_parameters = destination_parameters.iter().copied().collect::<Vec<_>>();
        let [destination_parameter] = destination_parameters.as_slice() else {
            return Err(
                LirOwnershipContractError::OwnershipPhiDestinationAmbiguous { phi: phi_id }.into(),
            );
        };
        let destination = *destination;
        let destination_parameter = usize::from(*destination_parameter);
        let destination_block = function
            .blocks
            .get(destination)
            .ok_or(LirOwnershipContractError::OrphanOwnershipPhi { phi: phi_id })?;
        let parameter_value = *destination_block
            .params
            .get(destination_parameter)
            .ok_or(LirOwnershipContractError::OrphanOwnershipPhi { phi: phi_id })?;
        let parameter_data = function
            .values
            .get(parameter_value)
            .ok_or(LirOwnershipContractError::OrphanOwnershipPhi { phi: phi_id })?;
        if parameter_data.ownership_atom.expand() != Some(phi.result) {
            return Err(
                LirOwnershipContractError::OwnershipPhiRepresentationMismatch { phi: phi_id }
                    .into(),
            );
        }
        let destination_params = &destination_block.params;
        let mut destination_bundles =
            function
                .ownership_provenance
                .bundles
                .values()
                .filter(|bundle| {
                    bundle.ownership_atom.expand() == Some(phi.result)
                        && bundle.representation == result_representation
                        && bundle
                            .values
                            .iter()
                            .all(|value| destination_params.contains(value))
                        && bundle_authorizes_value(bundle, parameter_value, phi.result)
                });
        if destination_bundles.next().is_none() || destination_bundles.next().is_some() {
            return Err(
                LirOwnershipContractError::OwnershipPhiRepresentationMismatch { phi: phi_id }
                    .into(),
            );
        }

        let incoming_by_edge = phi
            .incoming
            .iter()
            .map(|incoming| (incoming.edge, incoming.atom))
            .collect::<HashMap<_, _>>();
        for edge in semantic_edges
            .iter()
            .filter(|edge| edge.destination == destination)
        {
            let Some(source_value) = edge
                .destination_arguments
                .get(destination_parameter)
                .copied()
            else {
                return Err(LirOwnershipContractError::MissingOwnershipPhiIncoming {
                    phi: phi_id,
                    edge: edge.id,
                }
                .into());
            };
            let source_atom = function
                .values
                .get(source_value)
                .ok_or(LirOwnershipContractError::MissingOwnershipPhiIncoming {
                    phi: phi_id,
                    edge: edge.id,
                })?
                .ownership_atom
                .expand()
                .ok_or(LirOwnershipContractError::MissingOwnershipPhiIncoming {
                    phi: phi_id,
                    edge: edge.id,
                })?;
            match incoming_by_edge.get(&edge.id).copied() {
                None => {
                    return Err(LirOwnershipContractError::MissingOwnershipPhiIncoming {
                        phi: phi_id,
                        edge: edge.id,
                    }
                    .into());
                }
                Some(actual) if actual != source_atom => {
                    return Err(
                        LirOwnershipContractError::OwnershipPhiIncomingAtomMismatch {
                            phi: phi_id,
                            edge: edge.id,
                        }
                        .into(),
                    );
                }
                Some(_) => {}
            }
            let source_metadata = function.ownership_provenance.atoms.get(source_atom).ok_or(
                LirOwnershipContractError::OwnershipPhiIncomingAtomMismatch {
                    phi: phi_id,
                    edge: edge.id,
                },
            )?;
            if !matches!(source_metadata.origin, OwnershipAtomOrigin::Owned { .. })
                || source_metadata.representation != Some(result_representation)
            {
                return Err(
                    LirOwnershipContractError::OwnershipPhiRepresentationMismatch { phi: phi_id }
                        .into(),
                );
            }
        }
        for incoming in &phi.incoming {
            let Some(edge) = edge_by_id.get(&incoming.edge) else {
                return Err(LirOwnershipContractError::UnexpectedOwnershipPhiIncoming {
                    phi: phi_id,
                    edge: incoming.edge,
                }
                .into());
            };
            if edge.destination != destination {
                return Err(LirOwnershipContractError::UnexpectedOwnershipPhiIncoming {
                    phi: phi_id,
                    edge: incoming.edge,
                }
                .into());
            }
        }
    }

    for phi in phi_result_owners.keys() {
        if function.ownership_provenance.phis.get(*phi).is_none() {
            return Err(LirOwnershipContractError::MissingOwnershipPhi { phi: *phi }.into());
        }
    }
    Ok(())
}

fn validate_referenced_cleanup_plans(function: &LirFunction) -> Result<()> {
    // Semantic LIR currently persists CleanupPlanId only on cleanup-pad block
    // origins. Backend instruction/terminator bindings are a separate table.
    // Validate every reference exhaustively without claiming that the generic
    // provenance interner's unreferenced history is semantic LIR authority.
    let referenced = function
        .blocks
        .values()
        .filter_map(|block| match block.origin {
            BlockOrigin::CleanupPad { plan } => Some(plan),
            _ => None,
        })
        .collect::<HashSet<_>>();
    let mut canonical = HashMap::<Vec<CleanupAction>, CleanupPlanId>::new();
    for plan_id in referenced {
        let plan = function
            .ownership_provenance
            .cleanup_plans
            .entries
            .get(plan_id)
            .ok_or(LirOwnershipContractError::MissingCleanupPlan { plan: plan_id })?;
        if plan.actions.is_empty() {
            return Err(
                LirOwnershipContractError::NonCanonicalEmptyCleanup { plan: plan_id }.into(),
            );
        }
        let mut actions = HashSet::new();
        for action in plan.actions.iter().copied() {
            if !actions.insert(action) {
                return Err(LirOwnershipContractError::DuplicateCleanupAction {
                    plan: plan_id,
                    action,
                }
                .into());
            }
            if let CleanupAction::ReleaseAtom(atom) = action
                && !function
                    .ownership_provenance
                    .atoms
                    .get(atom)
                    .is_some_and(|metadata| {
                        matches!(metadata.origin, OwnershipAtomOrigin::Owned { .. })
                    })
            {
                return Err(LirOwnershipContractError::CleanupPlanContainsNonOwnedAtom {
                    plan: plan_id,
                    atom,
                }
                .into());
            }
        }
        let vector = plan.actions.iter().copied().collect::<Vec<_>>();
        if let Some(first) = canonical.insert(vector, plan_id) {
            return Err(LirOwnershipContractError::DuplicateCleanupPlan {
                first,
                second: plan_id,
            }
            .into());
        }
    }
    Ok(())
}

impl OwnershipValidator {
    pub fn validate(module: &LirModule) -> Result<()> {
        Self::validate_with_report(module).map(|_| ())
    }

    pub(crate) fn validate_with_report(module: &LirModule) -> Result<OwnershipValidationReport> {
        Self::validate_with_report_under(module, PlanAuthority::of(module))
    }

    #[cfg(test)]
    pub(crate) fn validate_detached_private_with_report(
        module: &LirModule,
        plans: &crate::compiler::private_p0_s1::executable_lir::PrivateDetachedClosurePlans,
    ) -> Result<OwnershipValidationReport> {
        anyhow::ensure!(module.private_p0_s1.is_none(),
            "detached private ownership validation requires no installed private source");
        anyhow::ensure!(&module.selected_target == plans.target(),
            "detached private closure target differs");
        let occurrences = module.functions.iter().flat_map(|(function, body)| {
            body.instructions.iter().filter_map(move |(instruction, data)| {
                match data.operation {
                    Instruction::MakeEnvironment { plan, .. } => Some((function, instruction, plan)),
                    _ => None,
                }
            })
        }).collect::<std::collections::BTreeSet<_>>();
        anyhow::ensure!(&occurrences == plans.occurrences(),
            "detached private closure occurrence population differs");
        Self::validate_with_report_under(module, PlanAuthority::Detached(plans))
    }

    fn validate_with_report_under(module: &LirModule, authority: PlanAuthority<'_>)
        -> Result<OwnershipValidationReport>
    {
        let mut functions = cranelift_entity::SecondaryMap::new();
        for (function_id, function) in module.functions.iter() {
            let function_report = Self::validate_function(module, function_id, function, authority)
                .with_context(|| format!("Function %{} ownership", function.name))?;
            functions[function_id] = Some(function_report);
        }
        Ok(OwnershipValidationReport { functions })
    }

    fn validate_function(
        module: &LirModule,
        function_id: LirFunctionId,
        function: &LirFunction,
        authority: PlanAuthority<'_>,
    ) -> Result<FunctionOwnershipValidationReport> {
        #[cfg(test)]
        if let PlanAuthority::Detached(plans) = authority {
            detached_task_validation::validate_function(module, function, plans)?;
        } else {
            crate::lir::task_loop::validate_function(module,function)?;
        }
        #[cfg(not(test))]
        crate::lir::task_loop::validate_function(module,function)?;
        function
            .ownership_provenance
            .validate_bundle_shapes(&module.representations, &function.values)?;
        Self::validate_function_after_bundle_shapes(module, function_id, function, authority)
    }

    // SOURCE: shared unchanged checks after bundle shapes. The optional K1
    // observation calls this only after checking its narrowly excepted shapes.
    fn validate_function_after_bundle_shapes(
        module: &LirModule,
        function_id: LirFunctionId,
        function: &LirFunction,
        authority: PlanAuthority<'_>,
    ) -> Result<FunctionOwnershipValidationReport> {
        validate_referenced_cleanup_plans(function)?;
        #[cfg(test)]
        if let PlanAuthority::Decided(readings) = authority {
            readings.contract(module, function_id, function)?;
        } else if let PlanAuthority::G3(_) = authority {
            Self::validate_interprocedural_contracts_under(module, function, authority)?;
        } else {
            Self::validate_interprocedural_contracts(module, function)?;
        }
        #[cfg(not(test))]
        Self::validate_interprocedural_contracts(module, function)?;
        #[cfg(test)]
        if let PlanAuthority::G3(_) = authority {
            Self::validate_edge_plans_under(function, authority)?;
        } else {
            Self::validate_edge_plans(function)?;
        }
        #[cfg(not(test))]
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
                    Instruction::P0Project { owner: Some(value), .. } => {
                        require_owned(function, *value)?;
                        consume(*value, &mut consumed, &mut block_sinks)?;
                    }
                    Instruction::P0S2 { operation: crate::lir::types::P0S2Operation::Write, operands } => {
                        if let Some(value) = operands.first() {
                            require_owned(function, *value)?;
                            consume(*value, &mut consumed, &mut block_sinks)?;
                        }
                    }
                    Instruction::P0S1 { operation, input: value } if matches!(operation, crate::lir::types::P0S1Operation::Drop | crate::lir::types::P0S1Operation::Transfer) => {
                        require_owned(function, *value)?;
                        consume(*value, &mut consumed, &mut block_sinks)?;
                    }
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
                        if let Some(fact) = authority.private_closure(*plan, "private closure acquisition plan missing") {
                            let (scalar_count, _) = fact?;
                            anyhow::ensure!(captures.len() == scalar_count + 1, "private scalar acquisition arity changed");
                        } else {
                        let closure_plan = module.closure_planning.plans.get(*plan)
                            .ok_or_else(|| anyhow!("MakeEnvironment references missing plan {plan:?}"))?;
                        let material_captures = closure_plan.captures.iter()
                            .filter(|capture| !capture.components.is_empty()).count();
                        anyhow::ensure!(captures.len() == material_captures + 1,
                            "MakeEnvironment {plan:?} expects code plus {material_captures} logical captures, found {} operands", captures.len());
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
                        #[cfg(test)]
                        let handled = if let PlanAuthority::G3(r) = authority {
                            r.call_sinks(function, *instruction_id, &mut consumed, &mut block_sinks)?
                        } else {
                            false
                        };
                        #[cfg(not(test))]
                        let handled = false;
                        if !handled {
                            consume_call_arguments(
                                function,
                                args,
                                &abi.params,
                                &mut consumed,
                                &mut block_sinks,
                            )?;
                        }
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
                #[cfg(test)]
                if let PlanAuthority::Decided(readings) = authority {
                    readings.return_sinks(
                        module,
                        function_id,
                        function,
                        values,
                        &mut consumed,
                        &mut block_sinks,
                    )?;
                }
                for (_index, (&value, result)) in values
                    .iter()
                    .zip(&function.abi_signature.returns)
                    .enumerate()
                {
                    if matches!(
                        function.values[value].environment_origin,
                        Some(EnvironmentOrigin::Stack { .. })
                    ) {
                        return Err(anyhow!("stack environments cannot be returned"));
                    }
                    #[cfg(test)]
                    if let PlanAuthority::Decided(readings) = authority {
                        if readings.return_group_lane(_index) {
                            continue;
                        }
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

        // These terminals discharge the live frame in the canonical CFG pass.
        // Keep the legacy sink census for every other one-block terminator.
        if straight_line
            && !function.blocks.values().any(|block| {
                matches!(
                    block
                        .terminator
                        .as_ref()
                        .map(|terminal| &terminal.operation),
                    Some(Terminator::Trap { .. } | Terminator::Unreachable)
                )
            })
        {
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
        let report = Self::validate_cfg_ownership(module, function_id, function, authority)?;
        crate::lir::provenance::validate_same_variant_sum_phis(module, function)?;
        Ok(report)
    }

    fn validate_interprocedural_contracts(
        module: &LirModule,
        function: &LirFunction,
    ) -> Result<()> {
        Self::validate_interprocedural_contracts_under(module, function, PlanAuthority::of(module))
    }

    fn validate_interprocedural_contracts_under(
        module: &LirModule,
        function: &LirFunction,
        _authority: PlanAuthority<'_>,
    ) -> Result<()> {
        Self::validate_abi_ownership(
            module,
            &function.abi_signature.params,
            &function.abi_signature.returns,
        )?;
        let entry = function
            .entry_block
            .ok_or_else(|| anyhow!("function has no entry block"))?;
        let entry_values = function
            .blocks
            .get(entry)
            .ok_or_else(|| anyhow!("function entry block is missing"))?
            .params
            .as_slice();
        if entry_values.len() != function.abi_signature.params.len() {
            return Err(LirOwnershipContractError::EntryOwnershipArityInvariant {
                values: entry_values.len(),
                contracts: function.abi_signature.params.len(),
            }
            .into());
        }

        let mut consumed_entry_roots = HashMap::new();
        for (index, (&value, parameter)) in entry_values
            .iter()
            .zip(function.abi_signature.params.iter())
            .enumerate()
        {
            if parameter.ownership == ParameterOwnership::Consumed {
                let root = ultimate_value_root(module, function, value)?;
                if let Some(first_index) = consumed_entry_roots.insert(root, index) {
                    return Err(LirOwnershipContractError::ConsumedEntryParametersAliased {
                        first_index,
                        second_index: index,
                        root,
                    }
                    .into());
                }
            }
            Self::validate_entry_parameter(module, function, index, value, parameter)?;
        }

        for (block_id, block) in function.blocks.iter() {
            for instruction_id in &block.instructions {
                let instruction = function.instructions.get(*instruction_id).ok_or_else(|| {
                    anyhow!("ownership validation references missing instruction")
                })?;
                #[cfg(test)]
                if let PlanAuthority::G3(r) = _authority {
                    if r.helper_contract(function, *instruction_id)? {
                        continue;
                    }
                }
                match &instruction.operation {
                    Instruction::CallStatic {
                        function: callee,
                        args,
                    } => {
                        let abi = &module
                            .functions
                            .get(*callee)
                            .ok_or_else(|| {
                                anyhow!("ownership validation references missing callee")
                            })?
                            .abi_signature;
                        Self::validate_call_ownership(
                            module,
                            function,
                            *instruction_id,
                            args,
                            &instruction.results,
                            &abi.params,
                            &abi.returns,
                        )?;
                    }
                    Instruction::CallIndirect {
                        signature,
                        arguments,
                        ..
                    } => {
                        let abi = module.abi_signatures.get(*signature).ok_or_else(|| {
                            anyhow!("ownership validation references missing indirect ABI")
                        })?;
                        Self::validate_call_ownership(
                            module,
                            function,
                            *instruction_id,
                            arguments,
                            &instruction.results,
                            &abi.params,
                            &abi.returns,
                        )?;
                    }
                    _ => {}
                }
            }

            if let Some(terminator) = &block.terminator
                && let Terminator::Return { values } = &terminator.operation
            {
                Self::validate_return_ownership(module, function, block_id, entry_values, values)?;
            }
        }
        Ok(())
    }

    fn validate_abi_ownership(
        module: &LirModule,
        parameters: &[AbiParameter],
        results: &[AbiResult],
    ) -> Result<()> {
        for (index, parameter) in parameters.iter().enumerate() {
            let representation = module
                .representations
                .get(parameter.representation)
                .ok_or_else(|| anyhow!("ABI parameter has missing representation"))?;
            let shape = module
                .representations
                .ownership_shape(parameter.representation);
            let valid = match parameter.ownership {
                ParameterOwnership::Trivial => {
                    shape == OwnershipShape::Trivial
                        || representation_permits_static(module, parameter.representation)
                }
                ParameterOwnership::Borrowed => {
                    representation.ownership == OwnershipClass::BorrowableReference
                }
                ParameterOwnership::Consumed => {
                    representation.ownership == OwnershipClass::Managed
                        && !matches!(
                            shape,
                            OwnershipShape::Trivial | OwnershipShape::ImmortalOnly
                        )
                }
            };
            if !valid {
                return Err(LirOwnershipContractError::InvalidParameterRepresentation {
                    index,
                    ownership: parameter.ownership,
                    representation: parameter.representation,
                    class: representation.ownership,
                }
                .into());
            }
        }
        for (index, result) in results.iter().enumerate() {
            let representation = module
                .representations
                .get(result.representation)
                .ok_or_else(|| anyhow!("ABI result has missing representation"))?;
            let shape = module
                .representations
                .ownership_shape(result.representation);
            let valid = match result.ownership {
                ResultOwnership::Trivial => {
                    shape == OwnershipShape::Trivial
                        || representation_permits_static(module, result.representation)
                }
                ResultOwnership::Produced => {
                    representation.ownership == OwnershipClass::Managed
                        && !matches!(
                            shape,
                            OwnershipShape::Trivial | OwnershipShape::ImmortalOnly
                        )
                }
                ResultOwnership::BorrowedFrom(source) => {
                    validate_interprocedural_borrow_source(index, source)?;
                    representation.ownership == OwnershipClass::BorrowableReference
                }
            };
            if !valid {
                return Err(LirOwnershipContractError::InvalidResultRepresentation {
                    index,
                    ownership: result.ownership,
                    representation: result.representation,
                    class: representation.ownership,
                }
                .into());
            }
        }
        Ok(())
    }

    fn validate_entry_parameter(
        module: &LirModule,
        function: &LirFunction,
        index: usize,
        value: ValueId,
        parameter: &AbiParameter,
    ) -> Result<()> {
        let data = function
            .values
            .get(value)
            .ok_or_else(|| anyhow!("entry ownership references missing value"))?;
        match parameter.ownership {
            ParameterOwnership::Trivial => {
                if representation_permits_static(module, parameter.representation) {
                    require_static_value(module, function, value)?;
                } else if data.ownership != ValueOwnership::Trivial || data.ownership_atom.is_some()
                {
                    return Err(LirOwnershipContractError::EntryParameterOwnershipMismatch {
                        index,
                        value,
                        expected: parameter.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
            }
            ParameterOwnership::Borrowed => {
                let expected_source = if parameter.role == AbiParameterRole::HiddenEnvironment {
                    BorrowSource::HiddenEnvironment
                } else {
                    BorrowSource::Parameter(index as u16)
                };
                match data.ownership {
                    ValueOwnership::Static => {
                        require_static_value(module, function, value)?;
                    }
                    ownership
                        if ownership
                            == (ValueOwnership::Borrowed {
                                source: expected_source,
                            }) =>
                    {
                        let expected = OwnershipAuthorityRoot::ExternalParameter(index as u16);
                        let actual = ultimate_value_root(module, function, value)?;
                        if actual != expected {
                            return Err(
                                LirOwnershipContractError::EntryParameterBorrowSourceMismatch {
                                    index,
                                    value,
                                    expected,
                                    actual,
                                }
                                .into(),
                            );
                        }
                    }
                    _ => {
                        return Err(LirOwnershipContractError::EntryParameterOwnershipMismatch {
                            index,
                            value,
                            expected: parameter.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                }
            }
            ParameterOwnership::Consumed => {
                if data.ownership
                    != (ValueOwnership::Owned {
                        origin: OwnedOrigin::Parameter(index as u16),
                    })
                {
                    return Err(LirOwnershipContractError::EntryParameterOwnershipMismatch {
                        index,
                        value,
                        expected: parameter.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
                require_owned_atom_source(
                    function,
                    value,
                    OwnershipAtomSource::Parameter(index as u16),
                )
                .map_err(|_| {
                    LirOwnershipContractError::EntryParameterAtomMismatch {
                        index,
                        value,
                        atom: data.ownership_atom.expand(),
                    }
                })?;
            }
        }
        Ok(())
    }

    fn validate_call_ownership(
        module: &LirModule,
        function: &LirFunction,
        instruction: InstId,
        arguments: &[ValueId],
        results: &[ValueId],
        parameters: &[AbiParameter],
        abi_results: &[AbiResult],
    ) -> Result<()> {
        if arguments.len() != parameters.len() || results.len() != abi_results.len() {
            return Err(
                LirOwnershipContractError::CallOwnershipArityInvariant { instruction }.into(),
            );
        }
        Self::validate_abi_ownership(module, parameters, abi_results)?;

        let mut consumed_roots = HashMap::new();
        let mut borrowed_roots = Vec::new();
        let group_abi = call_sum_group_abi(module, function, instruction);
        for (index, (&value, parameter)) in arguments.iter().zip(parameters).enumerate() {
            let data = function
                .values
                .get(value)
                .ok_or_else(|| anyhow!("call ownership references missing argument"))?;
            match parameter.ownership {
                ParameterOwnership::Trivial => {
                    if data.ownership == ValueOwnership::Static {
                        require_static_value(module, function, value)?;
                    } else if (data.ownership != ValueOwnership::Trivial
                        || data.ownership_atom.is_some())
                        && !group_abi.is_some_and(|authority| {
                            all_trivial_group_lane(
                                module,
                                function,
                                authority,
                                crate::lir::types::SumGroupBoundary::Parameter,
                                arguments,
                                index,
                            )
                        })
                    {
                        return Err(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                            instruction,
                            index,
                            value,
                            expected: parameter.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                }
                ParameterOwnership::Borrowed => match data.ownership {
                    ValueOwnership::Borrowed { .. } => {
                        borrowed_roots.push((index, ultimate_value_root(module, function, value)?));
                    }
                    ValueOwnership::Static => {
                        require_static_value(module, function, value)?;
                        borrowed_roots.push((index, OwnershipAuthorityRoot::ImmortalStatic));
                    }
                    _ => {
                        return Err(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                            instruction,
                            index,
                            value,
                            expected: parameter.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                },
                ParameterOwnership::Consumed => {
                    if !matches!(data.ownership, ValueOwnership::Owned { .. }) {
                        return Err(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                            instruction,
                            index,
                            value,
                            expected: parameter.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                    let root = ultimate_value_root(module, function, value)?;
                    if let Some(first_index) = consumed_roots.insert(root, index) {
                        return Err(LirOwnershipContractError::ConsumedCallArgumentAliased {
                            instruction,
                            first_index,
                            second_index: index,
                            root,
                        }
                        .into());
                    }
                }
            }
        }

        for (borrowed_index, root) in borrowed_roots {
            if root == OwnershipAuthorityRoot::ImmortalStatic {
                continue;
            }
            if let Some(consumed_index) = consumed_roots.get(&root).copied() {
                return Err(
                    LirOwnershipContractError::ConsumedAndBorrowedAliasInSameCall {
                        instruction,
                        consumed_index,
                        borrowed_index,
                        root,
                    }
                    .into(),
                );
            }
        }

        let mut produced_results = Vec::new();
        for (index, (&value, result)) in results.iter().zip(abi_results).enumerate() {
            let data = &function.values[value];
            match result.ownership {
                ResultOwnership::Trivial => {
                    if data.ownership == ValueOwnership::Static {
                        require_static_value(module, function, value)?;
                    } else if data.ownership != ValueOwnership::Trivial
                        || data.ownership_atom.is_some()
                    {
                        return Err(LirOwnershipContractError::CallResultOwnershipMismatch {
                            instruction,
                            index,
                            value,
                            expected: result.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                }
                ResultOwnership::Produced => {
                    if data.ownership
                        != (ValueOwnership::Owned {
                            origin: OwnedOrigin::CallResult,
                        })
                        || require_owned_atom_source(
                            function,
                            value,
                            OwnershipAtomSource::CallResult,
                        )
                        .is_err()
                        || (data.lir_type == crate::lir::types::LirType::EnvironmentRef
                            && !module.representations.entries[data.representation]
                                .kind
                                .is_p0_i64_sequence()
                            && data.environment_origin != Some(EnvironmentOrigin::RcHeap))
                    {
                        return Err(LirOwnershipContractError::CallResultAtomMismatch {
                            instruction,
                            index,
                            value,
                            atom: data.ownership_atom.expand(),
                        }
                        .into());
                    }
                    let atom = data.ownership_atom.expand().ok_or(
                        LirOwnershipContractError::CallResultAtomMismatch {
                            instruction,
                            index,
                            value,
                            atom: None,
                        },
                    )?;
                    require_authoritative_produced_bundle(function, value, atom)?;
                    produced_results.push((index, value, atom));
                }
                ResultOwnership::BorrowedFrom(source) => {
                    let expected = resolve_call_borrow_authority(
                        module,
                        function,
                        instruction,
                        parameters,
                        arguments,
                        source,
                    )?;
                    match expected {
                        ResolvedBorrowAuthority::ImmortalStatic => {
                            if data.ownership != ValueOwnership::Static
                                || require_static_value(module, function, value).is_err()
                            {
                                return Err(LirOwnershipContractError::BorrowedCallResultStaticAuthorityMismatch {
                                    instruction,
                                    index,
                                    value,
                                }
                                .into());
                            }
                        }
                        ResolvedBorrowAuthority::Borrowed { root, region } => {
                            if !matches!(data.ownership, ValueOwnership::Borrowed { .. }) {
                                return Err(
                                    LirOwnershipContractError::CallResultOwnershipMismatch {
                                        instruction,
                                        index,
                                        value,
                                        expected: result.ownership,
                                        actual: data.ownership,
                                    }
                                    .into(),
                                );
                            }
                            let actual = ultimate_value_root(module, function, value)?;
                            if actual != root {
                                return Err(
                                    LirOwnershipContractError::BorrowedCallResultRootMismatch {
                                        instruction,
                                        index,
                                        expected: root,
                                        actual,
                                    }
                                    .into(),
                                );
                            }
                            let actual_region = value_borrow_region(function, value)?;
                            if actual_region != Some(region) {
                                return Err(
                                    LirOwnershipContractError::BorrowedCallResultRegionMismatch {
                                        instruction,
                                        index,
                                        expected: region,
                                        actual: actual_region,
                                    }
                                    .into(),
                                );
                            }
                        }
                    }
                }
            }
        }
        validate_produced_call_result_uniqueness(function, instruction, &produced_results)?;
        Ok(())
    }

    fn validate_return_ownership(
        module: &LirModule,
        function: &LirFunction,
        block: BlockId,
        entry_values: &[ValueId],
        values: &[ValueId],
    ) -> Result<()> {
        if values.len() != function.abi_signature.returns.len() {
            return Err(LirOwnershipContractError::ReturnOwnershipArityInvariant {
                block,
                values: values.len(),
                contracts: function.abi_signature.returns.len(),
            }
            .into());
        }
        let mut produced_results = Vec::new();
        for (index, (&value, result)) in values
            .iter()
            .zip(function.abi_signature.returns.iter())
            .enumerate()
        {
            let data = &function.values[value];
            if matches!(
                data.environment_origin,
                Some(EnvironmentOrigin::Stack { .. })
            ) {
                return Err(
                    LirOwnershipContractError::StackValueEscapesReturn { block, value }.into(),
                );
            }
            match result.ownership {
                ResultOwnership::Trivial => {
                    if data.ownership == ValueOwnership::Static {
                        require_static_value(module, function, value)?;
                    } else if (data.ownership != ValueOwnership::Trivial
                        || data.ownership_atom.is_some())
                        && !all_trivial_group_lane(
                            module,
                            function,
                            SumGroupAbi::Function(function),
                            crate::lir::types::SumGroupBoundary::Result,
                            values,
                            index,
                        )
                    {
                        return Err(LirOwnershipContractError::ReturnOwnershipMismatch {
                            block,
                            index,
                            value,
                            expected: result.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                }
                ResultOwnership::Produced => {
                    if !matches!(data.ownership, ValueOwnership::Owned { .. })
                        || owned_atom_source(function, value).is_err()
                    {
                        return Err(LirOwnershipContractError::ReturnAtomMismatch {
                            block,
                            index,
                            value,
                            atom: data.ownership_atom.expand(),
                        }
                        .into());
                    }
                    if data.lir_type == crate::lir::types::LirType::EnvironmentRef
                        && !module.representations.entries[data.representation]
                            .kind
                            .is_p0_i64_sequence()
                        && data.environment_origin != Some(EnvironmentOrigin::RcHeap)
                    {
                        return Err(LirOwnershipContractError::ReturnOwnershipMismatch {
                            block,
                            index,
                            value,
                            expected: result.ownership,
                            actual: data.ownership,
                        }
                        .into());
                    }
                    let atom = data.ownership_atom.expand().ok_or(
                        LirOwnershipContractError::ReturnAtomMismatch {
                            block,
                            index,
                            value,
                            atom: None,
                        },
                    )?;
                    require_authoritative_produced_bundle(function, value, atom)?;
                    produced_results.push((index, value, atom));
                }
                ResultOwnership::BorrowedFrom(source) => {
                    let expected = resolve_return_borrow_authority(
                        module,
                        function,
                        entry_values,
                        source,
                        index,
                    )?;
                    match expected {
                        ResolvedBorrowAuthority::ImmortalStatic => {
                            if data.ownership != ValueOwnership::Static
                                || require_static_value(module, function, value).is_err()
                            {
                                return Err(LirOwnershipContractError::BorrowedReturnStaticAuthorityMismatch {
                                    block,
                                    index,
                                    value,
                                }
                                .into());
                            }
                        }
                        ResolvedBorrowAuthority::Borrowed {
                            root,
                            region: source_region,
                        } => {
                            if !matches!(data.ownership, ValueOwnership::Borrowed { .. }) {
                                return Err(LirOwnershipContractError::ReturnOwnershipMismatch {
                                    block,
                                    index,
                                    value,
                                    expected: result.ownership,
                                    actual: data.ownership,
                                }
                                .into());
                            }
                            let returned_region = value_borrow_region(function, value)?.ok_or(
                                LirOwnershipContractError::BorrowedReturnRegionMissing {
                                    region: source_region,
                                },
                            )?;
                            if !region_is_same_or_descendant(
                                function,
                                value,
                                returned_region,
                                source_region,
                                root,
                            )? {
                                return Err(
                                    LirOwnershipContractError::BorrowedReturnRegionMismatch {
                                        block,
                                        index,
                                        source_region,
                                        returned_region,
                                    }
                                    .into(),
                                );
                            }
                            let actual = ultimate_value_root(module, function, value)?;
                            if actual != root {
                                return Err(
                                    LirOwnershipContractError::BorrowedReturnLineageMismatch {
                                        block,
                                        index,
                                        expected: root,
                                        actual,
                                    }
                                    .into(),
                                );
                            }
                        }
                    }
                }
            }
        }
        validate_produced_return_uniqueness(function, block, &produced_results)?;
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
        Self::validate_edge_plans_under(function, PlanAuthority::Legacy)
    }

    fn validate_edge_plans_under(
        function: &LirFunction,
        _authority: PlanAuthority<'_>,
    ) -> Result<()> {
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
        validate_exact_ownership_edges_and_phis_dispatch(function, _authority)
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

    fn validate_cfg_ownership(
        module: &LirModule,
        function_id: LirFunctionId,
        function: &LirFunction,
        authority: PlanAuthority<'_>,
    ) -> Result<FunctionOwnershipValidationReport> {
        validate_canonical_cfg_ownership(module, function_id, function, authority)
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

fn representation_permits_static(
    module: &LirModule,
    representation: crate::compiler::lowering_plan::RepresentationId,
) -> bool {
    representation == module.representations.builtins.static_environment
        // A method loaded from an immortal dictionary may retain the ordinary
        // managed environment carrier while carrying no release authority.
        // Static ownership is still accepted only with an ImmortalStatic
        // environment origin and atom below.
        || representation == module.representations.builtins.managed_environment
        // A borrowed environment projection may denote an immortal root. The
        // representation carries no release authority; the complete static
        // conjunction below still requires Static ownership, an immortal
        // environment origin, and an ImmortalStatic atom.
        || representation == module.representations.builtins.borrowed_environment
        || module.representations.entries[representation]
            .kind
            .callable_signature()
            .is_some()
        // Static dictionary references may use either the managed published
        // representation or its borrowable projection. Static authority is
        // still granted only by the complete ownership/origin/atom
        // conjunction checked by the caller.
        || module.representations.entries[representation]
            .kind
            .dictionary_schema()
            .is_some()
        || matches!(
            module.representations.ownership_shape(representation),
            OwnershipShape::ImmortalOnly
        )
}

fn validate_interprocedural_borrow_source(index: usize, source: BorrowSource) -> Result<()> {
    match source {
        BorrowSource::Static | BorrowSource::Parameter(_) | BorrowSource::HiddenEnvironment => {
            Ok(())
        }
        BorrowSource::Projection
        | BorrowSource::StackEnvironment { .. }
        | BorrowSource::StackDictionary { .. } => {
            Err(LirOwnershipContractError::UnsupportedBorrowSource {
                index,
                borrow_source: source,
            }
            .into())
        }
    }
}

fn require_static_value(module: &LirModule, function: &LirFunction, value: ValueId) -> Result<()> {
    let data = &function.values[value];
    let atom_origin = data.ownership_atom.expand().and_then(|atom| {
        function
            .ownership_provenance
            .atoms
            .get(atom)
            .map(|metadata| metadata.origin)
    });
    let static_metadata_mismatch = || LirOwnershipContractError::StaticMetadataMismatch {
        value,
        representation: data.representation,
        environment_origin: data.environment_origin,
        atom_origin,
    };
    if data.ownership != ValueOwnership::Static
        || !representation_permits_static(module, data.representation)
        || (matches!(
            data.lir_type,
            crate::lir::types::LirType::EnvironmentRef
                | crate::lir::types::LirType::DroppingEnvironmentRef
        ) && data.environment_origin != Some(EnvironmentOrigin::ImmortalStatic))
    {
        return Err(static_metadata_mismatch().into());
    }
    if !matches!(
        module.representations.ownership_shape(data.representation),
        OwnershipShape::Trivial
    ) {
        let atom = data
            .ownership_atom
            .expand()
            .ok_or_else(&static_metadata_mismatch)?;
        if !matches!(
            function
                .ownership_provenance
                .atoms
                .get(atom)
                .map(|atom| atom.origin),
            Some(OwnershipAtomOrigin::ImmortalStatic)
        ) {
            return Err(static_metadata_mismatch().into());
        }
    }
    Ok(())
}

fn owned_atom_source(function: &LirFunction, value: ValueId) -> Result<OwnershipAtomSource> {
    let data = &function.values[value];
    let atom = data
        .ownership_atom
        .expand()
        .ok_or_else(|| anyhow!("owned value has no ownership atom"))?;
    let metadata = function
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or(LirOwnershipContractError::MissingOwnershipAtom { value, atom })?;
    if metadata.representation != Some(data.representation) {
        return Err(anyhow!("owned atom representation mismatch"));
    }
    let OwnershipAtomOrigin::Owned { source, .. } = metadata.origin else {
        return Err(anyhow!("owned value has a non-owned atom"));
    };
    Ok(source)
}

fn require_owned_atom_source(
    function: &LirFunction,
    value: ValueId,
    expected: OwnershipAtomSource,
) -> Result<()> {
    let actual = owned_atom_source(function, value)?;
    if actual == expected {
        Ok(())
    } else {
        Err(anyhow!(
            "owned value has atom source {actual:?}, expected {expected:?}"
        ))
    }
}

fn bundle_authorizes_value(
    bundle: &crate::lir::provenance::ValueBundleRecord,
    value: ValueId,
    atom: OwnershipAtomId,
) -> bool {
    bundle
        .values
        .iter()
        .zip(&bundle.field_atoms)
        .any(|(&member, field_atom)| member == value && field_atom.expand() == Some(atom))
}

fn require_authoritative_produced_bundle(
    function: &LirFunction,
    value: ValueId,
    atom: OwnershipAtomId,
) -> Result<()> {
    if function
        .ownership_provenance
        .bundles
        .values()
        .any(|bundle| bundle_authorizes_value(bundle, value, atom))
    {
        Ok(())
    } else {
        Err(LirOwnershipContractError::ProducedResultBundleMissing { value, atom }.into())
    }
}

fn values_share_authoritative_bundle(
    function: &LirFunction,
    first: ValueId,
    second: ValueId,
    atom: OwnershipAtomId,
) -> bool {
    first != second
        && function
            .ownership_provenance
            .bundles
            .values()
            .any(|bundle| {
                bundle_authorizes_value(bundle, first, atom)
                    && bundle_authorizes_value(bundle, second, atom)
            })
}

fn validate_produced_call_result_uniqueness(
    function: &LirFunction,
    instruction: InstId,
    results: &[(usize, ValueId, OwnershipAtomId)],
) -> Result<()> {
    for (position, &(first_result, first_value, atom)) in results.iter().enumerate() {
        for &(second_result, second_value, second_atom) in &results[position + 1..] {
            if atom == second_atom
                && !values_share_authoritative_bundle(function, first_value, second_value, atom)
            {
                return Err(
                    LirOwnershipContractError::ProducedCallResultsShareOwnership {
                        instruction,
                        first_result,
                        second_result,
                        atom,
                    }
                    .into(),
                );
            }
        }
    }
    Ok(())
}

fn validate_produced_return_uniqueness(
    function: &LirFunction,
    block: BlockId,
    results: &[(usize, ValueId, OwnershipAtomId)],
) -> Result<()> {
    for (position, &(first_result, first_value, atom)) in results.iter().enumerate() {
        for &(second_result, second_value, second_atom) in &results[position + 1..] {
            if atom == second_atom
                && !values_share_authoritative_bundle(function, first_value, second_value, atom)
            {
                return Err(
                    LirOwnershipContractError::ProducedReturnValuesShareOwnership {
                        block,
                        first_result,
                        second_result,
                        atom,
                    }
                    .into(),
                );
            }
        }
    }
    Ok(())
}

fn ultimate_value_root(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
) -> Result<OwnershipAuthorityRoot> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("ownership root references missing value"))?;
    match data.ownership {
        ValueOwnership::Static => {
            require_static_value(module, function, value)?;
            Ok(OwnershipAuthorityRoot::ImmortalStatic)
        }
        ValueOwnership::Owned { .. } => {
            owned_atom_source(function, value)?;
            let atom = data
                .ownership_atom
                .expand()
                .ok_or_else(|| anyhow!("owned value has no atom"))?;
            Ok(OwnershipAuthorityRoot::Owned(atom))
        }
        ValueOwnership::Borrowed { .. } => {
            let atom = data
                .ownership_atom
                .expand()
                .ok_or_else(|| anyhow!("borrowed value {value:?} has no atom"))?;
            let atom_data = function
                .ownership_provenance
                .atoms
                .get(atom)
                .ok_or(LirOwnershipContractError::MissingOwnershipAtom { value, atom })?;
            if atom_data.representation != Some(data.representation) {
                return Err(anyhow!("borrowed atom representation mismatch"));
            }
            let OwnershipAtomOrigin::Borrowed { region } = atom_data.origin else {
                return Err(anyhow!("borrowed value has a non-borrowed atom"));
            };
            let region_data = function
                .ownership_provenance
                .regions
                .get(region)
                .ok_or(LirOwnershipContractError::MissingBorrowRegion { atom })?;
            let root = borrow_root_authority(function, value, region_data.root)?;
            let mut parent = region_data.parent.expand();
            let mut seen = HashSet::new();
            seen.insert(region);
            while let Some(parent_region) = parent {
                if !seen.insert(parent_region) {
                    return Err(LirOwnershipContractError::BorrowRegionParentCycle {
                        region: parent_region,
                    }
                    .into());
                }
                let parent_data = function
                    .ownership_provenance
                    .regions
                    .get(parent_region)
                    .ok_or(LirOwnershipContractError::MissingBorrowRegion { atom })?;
                let parent_root = borrow_root_authority(function, value, parent_data.root)?;
                if parent_root != root {
                    return Err(LirOwnershipContractError::BorrowRegionParentChangesRoot {
                        region: parent_region,
                        expected: root,
                        actual: parent_root,
                    }
                    .into());
                }
                parent = parent_data.parent.expand();
            }
            Ok(root)
        }
        ValueOwnership::Trivial | ValueOwnership::Consumed => {
            Err(anyhow!("value has no ownership authority root"))
        }
    }
}

fn borrow_root_authority(
    function: &LirFunction,
    value: ValueId,
    root: BorrowRoot,
) -> Result<OwnershipAuthorityRoot> {
    Ok(match root {
        BorrowRoot::OwnedAtom(root) => {
            let root_data = function
                .ownership_provenance
                .atoms
                .get(root)
                .ok_or(LirOwnershipContractError::MissingOwnershipAtom { value, atom: root })?;
            if !matches!(root_data.origin, OwnershipAtomOrigin::Owned { .. }) {
                return Err(anyhow!("borrow root is not an owned atom"));
            }
            OwnershipAuthorityRoot::Owned(root)
        }
        BorrowRoot::P0TaskImport { instruction } => {
            let Some(data) = function.instructions.get(instruction) else {
                return Err(anyhow!("S2a task borrow names a missing import"));
            };
            if !matches!(data.operation, Instruction::P0S2 { operation: crate::lir::types::P0S2Operation::Import, .. }) {
                return Err(anyhow!("S2a task borrow names a non-import instruction"));
            }
            OwnershipAuthorityRoot::P0TaskImport(instruction)
        }
        BorrowRoot::ImmortalStatic => OwnershipAuthorityRoot::ImmortalStatic,
        BorrowRoot::ExternalParameter { parameter } => {
            OwnershipAuthorityRoot::ExternalParameter(parameter)
        }
        BorrowRoot::StackEnvironment { owner, slot } => {
            OwnershipAuthorityRoot::StackEnvironment { owner, slot }
        }
        BorrowRoot::StackDictionary { owner, slot } => {
            OwnershipAuthorityRoot::StackDictionary { owner, slot }
        }
    })
}

fn value_borrow_region(function: &LirFunction, value: ValueId) -> Result<Option<BorrowRegionId>> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("borrow-region lookup references missing value"))?;
    let Some(atom_id) = data.ownership_atom.expand() else {
        return Ok(None);
    };
    let atom = function.ownership_provenance.atoms.get(atom_id).ok_or(
        LirOwnershipContractError::MissingOwnershipAtom {
            value,
            atom: atom_id,
        },
    )?;
    Ok(match atom.origin {
        OwnershipAtomOrigin::Borrowed { region } => Some(region),
        OwnershipAtomOrigin::Owned { .. } | OwnershipAtomOrigin::ImmortalStatic => None,
    })
}

fn resolved_value_borrow_authority(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
) -> Result<ResolvedBorrowAuthority> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("resolved borrow authority references missing value"))?;
    match data.ownership {
        ValueOwnership::Static => {
            require_static_value(module, function, value)?;
            Ok(ResolvedBorrowAuthority::ImmortalStatic)
        }
        ValueOwnership::Borrowed { .. } => {
            let root = ultimate_value_root(module, function, value)?;
            let region = value_borrow_region(function, value)?
                .ok_or_else(|| anyhow!("borrowed authority has no live region"))?;
            Ok(ResolvedBorrowAuthority::Borrowed { root, region })
        }
        _ => Err(anyhow!(
            "borrowed interprocedural source is neither lexical nor immortal"
        )),
    }
}

fn resolve_call_borrow_authority(
    module: &LirModule,
    function: &LirFunction,
    instruction: InstId,
    parameters: &[AbiParameter],
    arguments: &[ValueId],
    source: BorrowSource,
) -> Result<ResolvedBorrowAuthority> {
    validate_interprocedural_borrow_source(0, source)?;
    match source {
        BorrowSource::Static => Ok(ResolvedBorrowAuthority::ImmortalStatic),
        BorrowSource::Parameter(parameter) => {
            let index = usize::from(parameter);
            let abi = parameters.get(index).ok_or_else(|| {
                anyhow!("call {instruction:?} borrowed result references missing parameter")
            })?;
            if abi.ownership != ParameterOwnership::Borrowed || abi.role != AbiParameterRole::User {
                return Err(anyhow!(
                    "borrowed result parameter source is not an ordinary borrowed parameter"
                ));
            }
            let argument = *arguments.get(index).ok_or_else(|| {
                anyhow!("call {instruction:?} borrowed result references missing argument")
            })?;
            resolved_value_borrow_authority(module, function, argument)
        }
        BorrowSource::HiddenEnvironment => {
            let abi = parameters.first().ok_or_else(|| {
                anyhow!("call {instruction:?} borrowed result has no hidden environment")
            })?;
            if abi.ownership != ParameterOwnership::Borrowed
                || abi.role != AbiParameterRole::HiddenEnvironment
            {
                return Err(anyhow!(
                    "borrowed result has invalid hidden-environment source"
                ));
            }
            let argument = *arguments.first().ok_or_else(|| {
                anyhow!("call {instruction:?} borrowed result has no hidden argument")
            })?;
            resolved_value_borrow_authority(module, function, argument)
        }
        BorrowSource::Projection
        | BorrowSource::StackEnvironment { .. }
        | BorrowSource::StackDictionary { .. } => {
            Err(LirOwnershipContractError::UnsupportedBorrowSource {
                index: 0,
                borrow_source: source,
            }
            .into())
        }
    }
}

fn resolve_return_borrow_authority(
    module: &LirModule,
    function: &LirFunction,
    entry_values: &[ValueId],
    source: BorrowSource,
    result_index: usize,
) -> Result<ResolvedBorrowAuthority> {
    validate_interprocedural_borrow_source(result_index, source)?;
    match source {
        BorrowSource::Static => Ok(ResolvedBorrowAuthority::ImmortalStatic),
        BorrowSource::Parameter(parameter) => {
            let index = usize::from(parameter);
            let abi = function
                .abi_signature
                .params
                .get(index)
                .ok_or_else(|| anyhow!("borrowed return references missing parameter"))?;
            if abi.ownership != ParameterOwnership::Borrowed || abi.role != AbiParameterRole::User {
                return Err(anyhow!(
                    "borrowed return source is not an ordinary borrowed parameter"
                ));
            }
            let entry_value = *entry_values
                .get(index)
                .ok_or_else(|| anyhow!("borrowed return references missing entry value"))?;
            resolved_value_borrow_authority(module, function, entry_value)
        }
        BorrowSource::HiddenEnvironment => {
            let abi = function
                .abi_signature
                .params
                .first()
                .ok_or_else(|| anyhow!("borrowed return has no hidden environment"))?;
            if abi.ownership != ParameterOwnership::Borrowed
                || abi.role != AbiParameterRole::HiddenEnvironment
            {
                return Err(anyhow!(
                    "borrowed return has invalid hidden-environment source"
                ));
            }
            let entry_value = *entry_values
                .first()
                .ok_or_else(|| anyhow!("borrowed return has no hidden entry value"))?;
            resolved_value_borrow_authority(module, function, entry_value)
        }
        BorrowSource::Projection
        | BorrowSource::StackEnvironment { .. }
        | BorrowSource::StackDictionary { .. } => {
            Err(LirOwnershipContractError::UnsupportedBorrowSource {
                index: result_index,
                borrow_source: source,
            }
            .into())
        }
    }
}

fn region_is_same_or_descendant(
    function: &LirFunction,
    value: ValueId,
    returned_region: BorrowRegionId,
    source_region: BorrowRegionId,
    expected_root: OwnershipAuthorityRoot,
) -> Result<bool> {
    let mut current = Some(returned_region);
    let mut seen = HashSet::new();
    while let Some(region) = current {
        if !seen.insert(region) {
            return Err(LirOwnershipContractError::BorrowRegionParentCycle { region }.into());
        }
        let data = function
            .ownership_provenance
            .regions
            .get(region)
            .ok_or(LirOwnershipContractError::BorrowedReturnRegionMissing { region })?;
        let actual_root = borrow_root_authority(function, value, data.root)?;
        if actual_root != expected_root {
            return Err(LirOwnershipContractError::BorrowRegionParentChangesRoot {
                region,
                expected: expected_root,
                actual: actual_root,
            }
            .into());
        }
        if region == source_region {
            return Ok(true);
        }
        current = data.parent.expand();
    }
    Ok(false)
}

#[derive(Clone, Debug)]
struct BlockOwnershipEntry {
    frame: CfgOwnershipFrame,
    first_edge: Option<CfgEdgeId>,
}

fn owned_value_atom(function: &LirFunction, value: ValueId) -> Result<Option<OwnershipAtomId>> {
    owned_value_atom_checked(None, function, value)
}

/// `owned_value_atom` inside a function body, with D30-OST1's one carrier: a
/// locally constructed owned materialized sum's tag lane carries its sum
/// group's whole-sum atom. Entry parameters, call arguments, closure captures,
/// releases and returns keep the strict rule (D29-MS1's boundary stays shut).
fn owned_local_value_atom(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
) -> Result<Option<OwnershipAtomId>> {
    owned_value_atom_checked(Some(module), function, value)
}

fn owned_value_atom_checked(
    module: Option<&LirModule>,
    function: &LirFunction,
    value: ValueId,
) -> Result<Option<OwnershipAtomId>> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("ownership frame references a missing value"))?;
    if !matches!(data.ownership, ValueOwnership::Owned { .. }) {
        return Ok(None);
    }
    let Some(atom) = data.ownership_atom.expand() else {
        // A trivial physical companion of an owned logical bundle carries no
        // independent obligation. Bundle validation proves that the managed
        // component carries the authoritative atom.
        return Ok(None);
    };
    let metadata = function
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or(LirOwnershipContractError::MissingOwnershipAtom { value, atom })?;
    if !matches!(metadata.origin, OwnershipAtomOrigin::Owned { .. })
        || (metadata.representation != Some(data.representation)
            && !module.is_some_and(|module| {
                owned_sum_tag_carrier(module, function, value, data.representation, atom)
            }))
    {
        return Err(anyhow!("owned value has inconsistent atom metadata"));
    }
    Ok(Some(atom))
}

/// D30-OST1: `value` is lane 0 (the tag) of the recorded bundle of a locally
/// constructed owned materialized sum, and `atom` is that bundle's whole-sum
/// atom. Nothing else is admitted.
fn owned_sum_tag_carrier(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
    representation: crate::compiler::lowering_plan::RepresentationId,
    atom: OwnershipAtomId,
) -> bool {
    let Some(metadata) = function.ownership_provenance.atoms.get(atom) else {
        return false;
    };
    let OwnershipAtomOrigin::Owned {
        source: OwnershipAtomSource::SumConstruction { layout, .. },
        ..
    } = metadata.origin
    else {
        return false;
    };
    let Some(layout) = module.materialized_sum_layouts.get(layout) else {
        return false;
    };
    representation == layout.tag.representation
        && metadata.representation == Some(layout.representation)
        && function
            .ownership_provenance
            .bundles
            .values()
            .any(|bundle| {
                bundle.representation == layout.representation
                    && bundle.values.first() == Some(&value)
                    && bundle.field_atoms.first().and_then(|field| field.expand()) == Some(atom)
            })
}

/// Whose ABI a managed-sum P2 group lane is checked against: a function's own
/// (its results at Return; a static callee's parameters) or an indirect call's.
#[derive(Clone, Copy)]
enum SumGroupAbi<'a> {
    Function(&'a LirFunction),
    Signature(crate::lir::ids::AbiSignatureId),
}

/// Managed-sum P2 (CG043-F02 (a), Claude A's card 0091 Q2): the ABI's sum-group
/// descriptors, verified exactly as `LirValidator` verifies them, before any
/// lane is admitted under them; `None` when they do not verify.
fn verified_sum_group_abi<'a>(
    module: &'a LirModule,
    authority: SumGroupAbi<'a>,
) -> Option<&'a crate::lir::types::AbiSignature> {
    use crate::lir::types::SumGroupBoundary;
    use crate::pcg::callable_signature::CallableSignatureState;
    match authority {
        SumGroupAbi::Function(function) => {
            let protocol = function.source_def_id().and_then(|definition| {
                module
                    .callable_signatures
                    .by_definition
                    .get(definition)
                    .copied()
                    .flatten()
            });
            let roots = protocol.and_then(|protocol| {
                module
                    .callable_signatures
                    .semantic(protocol)
                    .ok()
                    .map(|semantic| (semantic.domain, semantic.codomain))
            });
            let output = match function.source_def_id().map(|definition| {
                crate::lir::module::sum_group_result_root(&module.callable_signatures, definition)
            }) {
                Some(Ok(output)) => output,
                Some(Err(_)) => return None,
                None => None,
            };
            module
                .validate_sum_group_roots(&function.abi_signature, roots.map(|r| r.0), output)
                .ok()?;
            if let Some(protocol) = protocol
                && !function.abi_signature.sum_groups.is_empty()
            {
                let id = module.callable_signatures.abi(protocol).ok()?;
                if module.abi_signatures.get(id) != Some(&function.abi_signature) {
                    return None;
                }
            }
            Some(&function.abi_signature)
        }
        SumGroupAbi::Signature(id) => {
            let abi = module.abi_signatures.get(id)?;
            let mut associated = false;
            for (_, state) in module.callable_signatures.entries.iter() {
                if let CallableSignatureState::Resolved {
                    semantic,
                    abi: resolved,
                } = state
                    && *resolved == id
                {
                    associated = true;
                    module
                        .validate_sum_group_signature(
                            abi,
                            Some((semantic.domain, semantic.codomain)),
                        )
                        .ok()?;
                }
            }
            if !associated {
                let root = |boundary: SumGroupBoundary| {
                    abi.sum_groups
                        .iter()
                        .find(|group| group.boundary == boundary)
                        .map(|group| group.semantic_root)
                };
                module
                    .validate_sum_group_roots(
                        abi,
                        root(SumGroupBoundary::Parameter),
                        root(SumGroupBoundary::Result),
                    )
                    .ok()?;
            }
            Some(abi)
        }
    }
}

/// The sum-group authority of a call instruction's arguments.
fn call_sum_group_abi<'a>(
    module: &'a LirModule,
    function: &'a LirFunction,
    instruction: InstId,
) -> Option<SumGroupAbi<'a>> {
    match &function.instructions.get(instruction)?.operation {
        Instruction::CallStatic {
            function: callee, ..
        } => Some(SumGroupAbi::Function(module.functions.get(*callee)?)),
        Instruction::CallIndirect { signature, .. } => Some(SumGroupAbi::Signature(*signature)),
        _ => None,
    }
}

/// Managed-sum P2 (CG043-F02 (a), Claude A's card 0091 Q1): `values[index]` is
/// a Consumed inactive lane of a verified complete group of an all-trivial
/// materialized sum, and nothing else. The slot is a lane position of one
/// verified descriptor whose layout has no managed component in either
/// variant; the values at the group's logical range are exactly one recorded
/// bundle of the layout's representation; every Consumed value there lies in
/// one variant's range (the inactive one); the tag is a Trivial `I8` of the
/// layout's tag representation.
fn all_trivial_group_lane(
    module: &LirModule,
    function: &LirFunction,
    authority: SumGroupAbi<'_>,
    boundary: crate::lir::types::SumGroupBoundary,
    values: &[ValueId],
    index: usize,
) -> bool {
    let consumed = |value: &ValueId| {
        function
            .values
            .get(*value)
            .is_some_and(|data| data.ownership == ValueOwnership::Consumed)
    };
    if !values.get(index).is_some_and(consumed) {
        return false;
    }
    let Some(abi) = verified_sum_group_abi(module, authority) else {
        return false;
    };
    let Some(group) = abi
        .sum_groups
        .iter()
        .find(|group| group.boundary == boundary && group.logical_range.contains(&index))
    else {
        return false;
    };
    if index == group.tag_position
        || !group.layout.ownership.left.managed_components.is_empty()
        || !group.layout.ownership.right.managed_components.is_empty()
    {
        return false;
    }
    let Some(members) = values.get(group.logical_range.clone()) else {
        return false;
    };
    let recorded = function
        .ownership_provenance
        .bundles
        .values()
        .any(|bundle| {
            bundle.representation == group.layout.representation
                && bundle.values.as_slice() == members
        });
    let tag = function.values.get(members[0]).is_some_and(|tag| {
        tag.ownership == ValueOwnership::Trivial
            && tag.ownership_atom.is_none()
            && tag.lir_type == crate::lir::types::LirType::I8
            && tag.representation == group.layout.tag.representation
    });
    let inactive = members
        .iter()
        .enumerate()
        .filter(|(_, value)| consumed(*value))
        .map(|(relative, _)| relative)
        .collect::<Vec<_>>();
    recorded
        && tag
        && group.layout.variant_regions.iter().any(|region| {
            inactive
                .iter()
                .all(|relative| region.component_range.contains(relative))
        })
}

fn entry_ownership_frame(function: &LirFunction, entry: BlockId) -> Result<CfgOwnershipFrame> {
    let block = function
        .blocks
        .get(entry)
        .ok_or_else(|| anyhow!("ownership entry block is missing"))?;
    if block.params.len() != function.abi_signature.params.len() {
        return Err(LirOwnershipContractError::EntryOwnershipArityInvariant {
            values: block.params.len(),
            contracts: function.abi_signature.params.len(),
        }
        .into());
    }
    let mut frame = CfgOwnershipFrame::default();
    for (&value, parameter) in block.params.iter().zip(&function.abi_signature.params) {
        if parameter.ownership != ParameterOwnership::Consumed {
            continue;
        }
        let atom = owned_value_atom(function, value)?.ok_or(
            LirOwnershipContractError::EntryParameterAtomMismatch {
                index: frame.owned_acquisition_order().len(),
                value,
                atom: None,
            },
        )?;
        if !frame.live_owned.insert(atom) {
            return Err(anyhow!("consumed entry atom is duplicated"));
        }
        frame
            .acquisition_order
            .push(CleanupObligation::OwnedAtom(atom));
    }
    frame.validate_invariant()?;
    Ok(frame)
}

fn borrow_region_root_at_use(
    function: &LirFunction,
    instruction: InstId,
    region: BorrowRegionId,
) -> Result<BorrowRoot> {
    let first = function.ownership_provenance.regions.get(region).ok_or(
        LirOwnershipContractError::MissingBorrowRegion {
            atom: function.ownership_provenance.immortal_static(),
        },
    )?;
    let expected = first.root;
    let mut current = Some(region);
    let mut seen = HashSet::new();
    while let Some(candidate) = current {
        if !seen.insert(candidate) {
            return Err(LirOwnershipContractError::BorrowRegionCycle {
                instruction,
                region: candidate,
            }
            .into());
        }
        let data = function.ownership_provenance.regions.get(candidate).ok_or(
            LirOwnershipContractError::BorrowRegionCycle {
                instruction,
                region: candidate,
            },
        )?;
        if data.root != expected {
            return Err(LirOwnershipContractError::BorrowRegionRootMismatch {
                instruction,
                region: candidate,
                expected,
                actual: data.root,
            }
            .into());
        }
        current = data.parent.expand();
    }
    Ok(expected)
}

fn validate_borrow_root_live(
    function: &LirFunction,
    instruction: InstId,
    value: ValueId,
    frame: &CfgOwnershipFrame,
) -> Result<()> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("borrowed operand references a missing value"))?;
    let atom =
        data.ownership_atom
            .expand()
            .ok_or(LirOwnershipContractError::MissingOwnershipAtom {
                value,
                atom: function.ownership_provenance.immortal_static(),
            })?;
    let metadata = function
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or(LirOwnershipContractError::MissingOwnershipAtom { value, atom })?;
    let OwnershipAtomOrigin::Borrowed { region } = metadata.origin else {
        return Err(anyhow!("borrowed value is not backed by a borrow region"));
    };
    match borrow_region_root_at_use(function, instruction, region)? {
        BorrowRoot::OwnedAtom(root) => {
            if !frame.live_owned.contains(&root) {
                return Err(LirOwnershipContractError::OwnedBorrowRootUnavailable {
                    instruction,
                    value,
                    root,
                }
                .into());
            }
        }
        BorrowRoot::P0TaskImport { instruction: import } => {
            let data = function.instructions.get(import)
                .ok_or_else(|| anyhow!("S2a task root is missing its import"))?;
            if !matches!(data.operation, Instruction::P0S2 { operation: crate::lir::types::P0S2Operation::Import, .. })
                || crate::lir::task_loop::exact_root(function,value)? != (BorrowRoot::P0TaskImport { instruction: import }) {
                return Err(anyhow!("S2a task use lost its exact import result"));
            }
            // Operand dominance is checked by the ordinary SSA validator.
        }
        BorrowRoot::ImmortalStatic => {}
        BorrowRoot::ExternalParameter { parameter } => {
            let parameter = usize::from(parameter);
            if !function
                .abi_signature
                .params
                .get(parameter)
                .is_some_and(|contract| contract.ownership == ParameterOwnership::Borrowed)
            {
                return Err(anyhow!(
                    "borrow references an unavailable external parameter"
                ));
            }
        }
        root @ (BorrowRoot::StackEnvironment { .. } | BorrowRoot::StackDictionary { .. }) => {
            if !frame.active_stack_roots.contains(&root) {
                return Err(LirOwnershipContractError::StackBorrowRootUnavailable {
                    instruction,
                    value,
                    root,
                }
                .into());
            }
        }
    }
    Ok(())
}

fn validate_operand_in_frame(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    value: ValueId,
    frame: &CfgOwnershipFrame,
) -> Result<()> {
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("instruction ownership references a missing operand"))?;
    match data.ownership {
        ValueOwnership::Owned { .. } => {
            if let Some(atom) = owned_local_value_atom(module, function, value)?
                && !frame.live_owned.contains(&atom)
            {
                return Err(LirOwnershipContractError::OwnedAtomUnavailableAtUse {
                    block,
                    instruction,
                    atom,
                }
                .into());
            }
        }
        ValueOwnership::Borrowed { .. } => {
            validate_borrow_root_live(function, instruction, value, frame)?;
        }
        ValueOwnership::Static => require_static_value(module, function, value)?,
        ValueOwnership::Trivial => {}
        ValueOwnership::Consumed => {
            // Managed-sum P2 (card 0091 Q3): a call argument only, and only as
            // a verified all-trivial group lane at every position it occupies.
            let arguments = match function
                .instructions
                .get(instruction)
                .map(|data| &data.operation)
            {
                Some(Instruction::CallStatic { args, .. }) => Some(args.as_slice()),
                Some(Instruction::CallIndirect { arguments, .. }) => Some(arguments.as_slice()),
                _ => None,
            };
            let admitted = arguments.is_some_and(|arguments| {
                let positions = arguments
                    .iter()
                    .enumerate()
                    .filter(|(_, argument)| **argument == value)
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>();
                !positions.is_empty()
                    && call_sum_group_abi(module, function, instruction).is_some_and(|authority| {
                        positions.iter().all(|index| {
                            all_trivial_group_lane(
                                module,
                                function,
                                authority,
                                crate::lir::types::SumGroupBoundary::Parameter,
                                arguments,
                                *index,
                            )
                        })
                    })
            });
            if !admitted {
                return Err(
                    LirOwnershipContractError::InstructionOwnershipTransitionMismatch {
                        block,
                        instruction,
                    }
                    .into(),
                );
            }
        }
    }
    Ok(())
}

fn acquire_owned_results(
    module: &LirModule,
    function: &LirFunction,
    instruction: InstId,
    results: &[ValueId],
    frame: &mut CfgOwnershipFrame,
) -> Result<()> {
    acquire_owned_results_under(
        module,
        function,
        instruction,
        results,
        frame,
        PlanAuthority::of(module),
    )
}

fn acquire_owned_results_under(
    module: &LirModule,
    function: &LirFunction,
    instruction: InstId,
    results: &[ValueId],
    frame: &mut CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    let mut acquired_here = HashSet::new();
    for &result in results {
        let Some(atom) = scoped_owned_atom(module, function, result, _authority)? else {
            continue;
        };
        if !acquired_here.insert(atom) {
            continue;
        }
        frame.acquire(instruction, atom)?;
    }
    Ok(())
}

fn distinct_owned_atoms(
    module: &LirModule,
    function: &LirFunction,
    values: &[ValueId],
) -> Result<Vec<OwnershipAtomId>> {
    let mut seen = HashSet::new();
    let mut atoms = Vec::new();
    for &value in values {
        if let Some(atom) = owned_local_value_atom(module, function, value)?
            && seen.insert(atom)
        {
            atoms.push(atom);
        }
    }
    Ok(atoms)
}

fn replace_transferred_atoms(
    instruction: InstId,
    frame: &mut CfgOwnershipFrame,
    replacements: &[(OwnershipAtomId, Vec<OwnershipAtomId>)],
) -> Result<()> {
    let replacement_map = replacements.iter().cloned().collect::<HashMap<_, _>>();
    for source in replacement_map.keys() {
        if !frame.live_owned.contains(source) {
            return Err(LirOwnershipContractError::OwnedAtomConsumedTwice {
                instruction,
                atom: *source,
            }
            .into());
        }
    }
    let mut next_order = Vec::new();
    let mut next_live = HashSet::new();
    for obligation in &frame.acquisition_order {
        match obligation {
            CleanupObligation::OwnedAtom(atom) => {
                if let Some(results) = replacement_map.get(atom) {
                    for result in results {
                        if !next_live.insert(*result) {
                            return Err(LirOwnershipContractError::OwnedAtomAcquiredTwice {
                                instruction,
                                atom: *result,
                            }
                            .into());
                        }
                        next_order.push(CleanupObligation::OwnedAtom(*result));
                    }
                } else {
                    next_live.insert(*atom);
                    next_order.push(*obligation);
                }
            }
            _ => next_order.push(*obligation),
        }
    }
    frame.live_owned = next_live;
    frame.acquisition_order = next_order;
    frame.validate_invariant()
}

fn replace_cleanup_obligations(
    instruction: InstId,
    frame: &mut CfgOwnershipFrame,
    removed: &[CleanupObligation],
    replacements: &[CleanupObligation],
) -> Result<()> {
    let mut next = frame.clone();
    replace_cleanup_obligations_in_place(instruction, &mut next, removed, replacements)?;
    *frame = next;
    Ok(())
}

fn replace_cleanup_obligations_in_place(
    instruction: InstId,
    frame: &mut CfgOwnershipFrame,
    removed: &[CleanupObligation],
    replacements: &[CleanupObligation],
) -> Result<()> {
    let removed = removed.iter().copied().collect::<HashSet<_>>();
    if removed.len() == 0 {
        for replacement in replacements {
            if frame.acquisition_order.contains(replacement) {
                return Err(LirOwnershipContractError::CleanupObligationAcquiredTwice {
                    instruction,
                    action: replacement.action(),
                }
                .into());
            }
            if let CleanupObligation::OwnedAtom(atom) = replacement
                && !frame.live_owned.insert(*atom)
            {
                return Err(LirOwnershipContractError::OwnedAtomAcquiredTwice {
                    instruction,
                    atom: *atom,
                }
                .into());
            }
            frame.acquisition_order.push(*replacement);
        }
        return frame.validate_invariant();
    }
    let mut first_position = None;
    for removed_obligation in &removed {
        let Some(position) = frame
            .acquisition_order
            .iter()
            .position(|candidate| candidate == removed_obligation)
        else {
            return Err(LirOwnershipContractError::CleanupObligationUnavailable {
                instruction,
                action: removed_obligation.action(),
            }
            .into());
        };
        first_position =
            Some(first_position.map_or(position, |current: usize| current.min(position)));
    }
    let replacement_set = replacements.iter().copied().collect::<HashSet<_>>();
    if replacement_set.len() != replacements.len() {
        return Err(anyhow!(
            "cleanup replacement contains duplicate obligations"
        ));
    }
    for replacement in replacements {
        if frame.acquisition_order.contains(replacement) && !removed.contains(replacement) {
            return Err(LirOwnershipContractError::CleanupObligationAcquiredTwice {
                instruction,
                action: replacement.action(),
            }
            .into());
        }
    }

    let position = first_position.expect("nonempty removal set has a first position");
    frame
        .acquisition_order
        .retain(|obligation| !removed.contains(obligation));
    for removed_obligation in &removed {
        if let CleanupObligation::OwnedAtom(atom) = removed_obligation {
            if !frame.live_owned.remove(atom) {
                return Err(LirOwnershipContractError::OwnedAtomConsumedTwice {
                    instruction,
                    atom: *atom,
                }
                .into());
            }
        }
    }
    for replacement in replacements.iter().rev() {
        if let CleanupObligation::OwnedAtom(atom) = replacement
            && !frame.live_owned.insert(*atom)
        {
            return Err(LirOwnershipContractError::OwnedAtomAcquiredTwice {
                instruction,
                atom: *atom,
            }
            .into());
        }
        frame.acquisition_order.insert(position, *replacement);
    }
    frame.validate_invariant()
}

fn stack_roots_for_dictionary_slot(
    function: &LirFunction,
    slot: crate::lir::ids::StackDictionarySlot,
) -> HashSet<BorrowRoot> {
    function
        .ownership_provenance
        .regions
        .values()
        .filter_map(|region| match region.root {
            root @ BorrowRoot::StackDictionary { slot: actual, .. } if actual == slot => Some(root),
            _ => None,
        })
        .collect()
}

fn register_stack_environment_results(
    function: &LirFunction,
    instruction: InstId,
    results: &[ValueId],
    frame: &mut CfgOwnershipFrame,
) -> Result<()> {
    let mut registered_slots = HashSet::new();
    for &result in results {
        let data = function
            .values
            .get(result)
            .ok_or_else(|| anyhow!("stack environment result is missing"))?;
        let Some(EnvironmentOrigin::Stack { slot, .. }) = data.environment_origin else {
            continue;
        };
        if registered_slots.insert(slot) {
            frame.acquire_obligation(
                instruction,
                CleanupObligation::StackEnvironmentLifetime(slot),
            )?;
        }
        let Some(atom) = data.ownership_atom.expand() else {
            continue;
        };
        let Some(metadata) = function.ownership_provenance.atoms.get(atom) else {
            return Err(LirOwnershipContractError::MissingOwnershipAtom {
                value: result,
                atom,
            }
            .into());
        };
        if let OwnershipAtomOrigin::Borrowed { region } = metadata.origin {
            let root = function
                .ownership_provenance
                .regions
                .get(region)
                .ok_or(LirOwnershipContractError::MissingBorrowRegion { atom })?
                .root;
            if matches!(root, BorrowRoot::StackEnvironment { .. }) {
                frame.active_stack_roots.insert(root);
            }
        }
    }
    Ok(())
}

fn instruction_failure_atomicity(operation: &Instruction) -> FailureAtomicity {
    match operation {
        Instruction::P0Project { owner, .. } => {
            if owner.is_some() {
                FailureAtomicity::BeforeEffects
            } else {
                FailureAtomicity::Infallible
            }
        }
        Instruction::P0S2 { .. } => FailureAtomicity::BeforeEffects,
        Instruction::P0S1 { operation, .. } => {
            if *operation == crate::lir::types::P0S1Operation::Drop {
                FailureAtomicity::Infallible
            } else {
                FailureAtomicity::BeforeEffects
            }
        }
        Instruction::IAddChecked { .. }
        | Instruction::ISubChecked { .. }
        | Instruction::IMulChecked { .. }
        | Instruction::INegChecked { .. }
        | Instruction::IDivChecked { .. }
        | Instruction::IModChecked { .. }
        | Instruction::IShiftLeftChecked { .. }
        | Instruction::IShiftRightChecked { .. }
        | Instruction::AllocateHeapDictionary { .. }
        | Instruction::MakeEnvironment { .. } => FailureAtomicity::BeforeEffects,
        Instruction::CallStatic { .. } | Instruction::CallIndirect { .. } => {
            FailureAtomicity::AfterConsumedCallArguments
        }
        Instruction::Poison { .. }
        | Instruction::ConstructSum { .. }
        | Instruction::IConst { .. }
        | Instruction::IAddWrapping { .. }
        | Instruction::IAddSaturating { .. }
        | Instruction::ISubWrapping { .. }
        | Instruction::ISubSaturating { .. }
        | Instruction::IMulWrapping { .. }
        | Instruction::IMulSaturating { .. }
        | Instruction::INegWrapping { .. }
        | Instruction::INegSaturating { .. }
        | Instruction::ICmp { .. }
        | Instruction::Load { .. }
        | Instruction::Store { .. }
        | Instruction::FunctionRef { .. }
        | Instruction::StaticDictionaryRef { .. }
        | Instruction::LoadDictionaryMethod { .. }
        | Instruction::BeginStackDictionary { .. }
        | Instruction::StoreDictionaryMethod { .. }
        | Instruction::PublishStackDictionary { .. }
        | Instruction::PublishHeapDictionary { .. }
        | Instruction::DestroyStackDictionary { .. }
        | Instruction::EndStackDictionaryLifetime { .. }
        | Instruction::EndStackEnvironmentLifetime { .. }
        | Instruction::LoadCapture { .. }
        | Instruction::BorrowProjection { .. }
        | Instruction::ConsumeAggregate { .. }
        | Instruction::ConsumeSumVariant { .. }
        | Instruction::TakeOwnedCaptureForDrop { .. }
        | Instruction::TakeOwnedSumFieldForDrop { .. }
        | Instruction::TakeOwnedDictionaryFieldForDrop { .. }
        | Instruction::Retain { .. }
        | Instruction::Release { .. } => FailureAtomicity::Infallible,
    }
}

fn transfer_consumed_call_arguments(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    operation: &Instruction,
    frame: &mut CfgOwnershipFrame,
) -> Result<()> {
    transfer_consumed_call_arguments_under(
        module,
        function,
        block,
        instruction,
        operation,
        frame,
        PlanAuthority::of(module),
    )
}

fn transfer_consumed_call_arguments_under(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    operation: &Instruction,
    frame: &mut CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    #[cfg(test)]
    if let PlanAuthority::G3(r) = _authority {
        if r.transfer(function, instruction, frame)? {
            return Ok(());
        }
    }

    let (arguments, parameters, helper): (&[ValueId], &[AbiParameter], &'static str) =
        match operation {
            Instruction::CallStatic {
                function: callee,
                args,
            } => (
                args,
                &module
                    .functions
                    .get(*callee)
                    .ok_or_else(|| anyhow!("call ownership references a missing callee"))?
                    .abi_signature
                    .params,
                "canonical static call transfer",
            ),
            Instruction::CallIndirect {
                signature,
                arguments,
                ..
            } => (
                arguments,
                &module
                    .abi_signatures
                    .get(*signature)
                    .ok_or_else(|| anyhow!("indirect call ownership references a missing ABI"))?
                    .params,
                "canonical indirect call transfer",
            ),
            _ => {
                return Err(anyhow!(
                    "consumed-call transfer requested for a non-call instruction"
                ));
            }
        };
    if arguments.len() != parameters.len() {
        return Err(LirOwnershipContractError::OwnershipHelperArityInvariant {
            helper,
            values: arguments.len(),
            contracts: parameters.len(),
        }
        .into());
    }
    for (&argument, parameter) in arguments.iter().zip(parameters) {
        if parameter.ownership == ParameterOwnership::Consumed {
            let atom = owned_value_atom(function, argument)?.ok_or(
                LirOwnershipContractError::InstructionOwnershipTransitionMismatch {
                    block,
                    instruction,
                },
            )?;
            frame.consume(instruction, atom)?;
        }
    }
    Ok(())
}

fn derive_failure_cleanup_site(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    input: &CfgOwnershipFrame,
) -> Result<Option<ValidatedFailureCleanupSite>> {
    derive_failure_cleanup_site_under(
        module,
        function,
        block,
        instruction,
        input,
        PlanAuthority::of(module),
    )
}

fn derive_failure_cleanup_site_under(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    input: &CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<Option<ValidatedFailureCleanupSite>> {
    let data = function
        .instructions
        .get(instruction)
        .ok_or_else(|| anyhow!("failure-site derivation references a missing instruction"))?;
    let mut failure = input.clone();
    match instruction_failure_atomicity(&data.operation) {
        FailureAtomicity::Infallible => return Ok(None),
        FailureAtomicity::BeforeEffects => {}
        FailureAtomicity::AfterConsumedCallArguments => {
            transfer_consumed_call_arguments_dispatch(
                module,
                function,
                block,
                instruction,
                &data.operation,
                &mut failure,
                _authority,
            )?;
        }
    }
    failure.validate_invariant()?;
    Ok(Some(ValidatedFailureCleanupSite {
        site: FailureSite::Instruction { block, instruction },
        atomicity: instruction_failure_atomicity(&data.operation),
        cleanup_plan: None,
        actions: failure.cleanup_actions(),
    }))
}

fn duplicate_failure_site(site: FailureSite) -> LirOwnershipContractError {
    match site {
        FailureSite::Instruction { block, instruction } => {
            LirOwnershipContractError::DuplicateFailureSite {
                block,
                instruction: Some(instruction),
            }
        }
        FailureSite::Terminator { block } => LirOwnershipContractError::DuplicateFailureSite {
            block,
            instruction: None,
        },
    }
}

fn push_failure_site(
    function: &LirFunction,
    report: &mut FunctionOwnershipValidationReport,
    site: ValidatedFailureCleanupSite,
) -> Result<()> {
    let FailureSite::Instruction { block, instruction } = site.site else {
        return Err(anyhow!(
            "instruction failure report contains a terminator site"
        ));
    };
    let operation = &function
        .instructions
        .get(instruction)
        .ok_or_else(|| anyhow!("failure report references a missing instruction"))?
        .operation;
    if instruction_failure_atomicity(operation) == FailureAtomicity::Infallible {
        return Err(
            LirOwnershipContractError::InfallibleInstructionHasFailureSite { block, instruction }
                .into(),
        );
    }
    if report
        .failure_sites
        .iter()
        .any(|entry| entry.site == site.site)
    {
        return Err(duplicate_failure_site(site.site).into());
    }
    report.failure_sites.push(site);
    Ok(())
}

fn validate_report_shape(
    function: &LirFunction,
    report: &FunctionOwnershipValidationReport,
    validated_blocks: &HashSet<BlockId>,
) -> Result<()> {
    for (block_id, block) in function.blocks.iter() {
        if !validated_blocks.contains(&block_id) {
            continue;
        }
        for &instruction in &block.instructions {
            let expected = instruction_failure_atomicity(
                &function
                    .instructions
                    .get(instruction)
                    .ok_or_else(|| anyhow!("report validation references a missing instruction"))?
                    .operation,
            );
            let count = report
                .failure_sites
                .iter()
                .filter(|site| {
                    site.site
                        == FailureSite::Instruction {
                            block: block_id,
                            instruction,
                        }
                })
                .count();
            match (expected, count) {
                (FailureAtomicity::Infallible, 0) => {}
                (FailureAtomicity::Infallible, _) => {
                    return Err(
                        LirOwnershipContractError::InfallibleInstructionHasFailureSite {
                            block: block_id,
                            instruction,
                        }
                        .into(),
                    );
                }
                (_, 0) => {
                    return Err(LirOwnershipContractError::MissingFailureSite {
                        block: block_id,
                        instruction,
                    }
                    .into());
                }
                (expected, 1) => {
                    let Some(actual) = report.failure_sites.iter().find(|site| {
                        site.site
                            == FailureSite::Instruction {
                                block: block_id,
                                instruction,
                            }
                    }) else {
                        return Err(LirOwnershipContractError::MissingFailureSite {
                            block: block_id,
                            instruction,
                        }
                        .into());
                    };
                    if actual.atomicity != expected {
                        return Err(LirOwnershipContractError::FailureAtomicityMismatch {
                            block: block_id,
                            instruction,
                        }
                        .into());
                    }
                }
                (_, _) => {
                    return Err(duplicate_failure_site(FailureSite::Instruction {
                        block: block_id,
                        instruction,
                    })
                    .into());
                }
            }
        }

        let Some(operation) = block.terminator.as_ref().map(|data| &data.operation) else {
            continue;
        };
        let expected = match operation {
            Terminator::Trap { .. } | Terminator::Unreachable => {
                Some(ExceptionalTerminalPolicy::RecoverableStatus)
            }
            Terminator::AbortInvalidSumTag { .. } => Some(ExceptionalTerminalPolicy::ProcessFatal),
            Terminator::Return { .. }
            | Terminator::Jump { .. }
            | Terminator::Branch { .. }
            | Terminator::Switch { .. } => None,
        };
        let actual = report
            .exceptional_terminals
            .iter()
            .filter(|terminal| terminal.site == FailureSite::Terminator { block: block_id })
            .collect::<Vec<_>>();
        match (expected, actual.as_slice()) {
            (None, []) => {}
            (None, _) => {
                return Err(anyhow!(
                    "normal terminator has exceptional cleanup authority"
                ));
            }
            (Some(_), []) => {
                return Err(
                    LirOwnershipContractError::MissingExceptionalTerminalPolicy { block: block_id }
                        .into(),
                );
            }
            (Some(expected), [terminal]) if terminal.policy == expected => {}
            (Some(expected), [terminal]) => {
                return Err(
                    LirOwnershipContractError::ExceptionalTerminalPolicyMismatch {
                        block: block_id,
                    }
                    .into(),
                );
            }
            (Some(_), _) => {
                return Err(
                    duplicate_failure_site(FailureSite::Terminator { block: block_id }).into(),
                );
            }
        }
        let expected_normal = match operation {
            Terminator::Return { .. } => Some(NormalTerminalKind::Return),
            Terminator::Jump { .. } | Terminator::Branch { .. } | Terminator::Switch { .. } => {
                Some(NormalTerminalKind::ControlFlow)
            }
            Terminator::Trap { .. }
            | Terminator::AbortInvalidSumTag { .. }
            | Terminator::Unreachable => None,
        };
        let actual_normal = report
            .normal_terminals
            .iter()
            .filter(|terminal| terminal.block == block_id)
            .collect::<Vec<_>>();
        match (expected_normal, actual_normal.as_slice()) {
            (None, []) => {}
            (Some(_), []) => {
                return Err(LirOwnershipContractError::MissingNormalTerminalFact {
                    block: block_id,
                }
                .into());
            }
            (Some(expected), [actual]) if actual.kind == expected => {}
            _ => {
                return Err(LirOwnershipContractError::NormalTerminalFactMismatch {
                    block: block_id,
                }
                .into());
            }
        }
    }
    Ok(())
}

fn exceptional_terminal(
    block: BlockId,
    operation: &Terminator,
    frame: &CfgOwnershipFrame,
) -> Option<ValidatedExceptionalTerminal> {
    let (terminal, policy, actions) = match operation {
        Terminator::Trap { code } => (
            ExceptionalTerminalKind::Trap { code: *code },
            ExceptionalTerminalPolicy::RecoverableStatus,
            frame.cleanup_actions(),
        ),
        Terminator::Unreachable => (
            ExceptionalTerminalKind::Unreachable,
            ExceptionalTerminalPolicy::RecoverableStatus,
            frame.cleanup_actions(),
        ),
        Terminator::AbortInvalidSumTag {
            layout,
            observed_tag,
        } => (
            ExceptionalTerminalKind::AbortInvalidSumTag {
                layout: *layout,
                observed_tag: *observed_tag,
            },
            ExceptionalTerminalPolicy::ProcessFatal,
            Vec::new(),
        ),
        Terminator::Return { .. }
        | Terminator::Jump { .. }
        | Terminator::Branch { .. }
        | Terminator::Switch { .. } => return None,
    };
    Some(ValidatedExceptionalTerminal {
        site: FailureSite::Terminator { block },
        terminal,
        policy,
        cleanup_plan: None,
        actions,
    })
}

fn push_exceptional_terminal(
    report: &mut FunctionOwnershipValidationReport,
    terminal: ValidatedExceptionalTerminal,
) -> Result<()> {
    if terminal.policy == ExceptionalTerminalPolicy::ProcessFatal
        && (terminal.cleanup_plan.is_some() || !terminal.actions.is_empty())
    {
        let FailureSite::Terminator { block } = terminal.site else {
            return Err(anyhow!(
                "exceptional terminal report contains an instruction site"
            ));
        };
        return Err(LirOwnershipContractError::FatalTerminalHasRecoverableCleanup { block }.into());
    }
    if report
        .exceptional_terminals
        .iter()
        .any(|entry| entry.site == terminal.site)
    {
        return Err(duplicate_failure_site(terminal.site).into());
    }
    report.exceptional_terminals.push(terminal);
    Ok(())
}

fn push_normal_terminal(
    report: &mut FunctionOwnershipValidationReport,
    block: BlockId,
    kind: NormalTerminalKind,
) -> Result<()> {
    if report
        .normal_terminals
        .iter()
        .any(|terminal| terminal.block == block)
    {
        return Err(duplicate_failure_site(FailureSite::Terminator { block }).into());
    }
    report
        .normal_terminals
        .push(ValidatedNormalTerminal { block, kind });
    Ok(())
}

// Preserve the existing predecessor test entrance and test bodies verbatim.
#[cfg(test)]
fn apply_instruction_ownership(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    input: &CfgOwnershipFrame,
) -> Result<CfgOwnershipFrame> {
    apply_instruction_ownership_under(module, function, block, instruction, input, PlanAuthority::of(module))
}

fn apply_instruction_ownership_under(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    input: &CfgOwnershipFrame,
    authority: PlanAuthority<'_>,
) -> Result<CfgOwnershipFrame> {
    let data = function
        .instructions
        .get(instruction)
        .ok_or_else(|| anyhow!("ownership transition references a missing instruction"))?;
    #[cfg(test)]
    if let PlanAuthority::G3(r) = authority {
        r.before_instruction(function, instruction)?;
    }
    let mut output = input.clone();
    for operand in instruction_operands(&data.operation) {
        // Raw dictionary-construction handles are capabilities tracked by the
        // dictionary construction protocol, not ordinary lexical borrows.
        // Their exact cleanup convergence remains bounded to P7B.2C2B.
        if is_raw_dictionary_resource_operand(&data.operation, operand) {
            continue;
        }
        validate_operand_in_frame(module, function, block, instruction, operand, &output)?;
    }

    let publish_results = match &data.operation {
        Instruction::P0Project { owner, .. } => {
            if let Some(value) = owner {
                require_owned(function, *value)?;
                let atom = function.values[*value]
                    .ownership_atom
                    .expand()
                    .ok_or_else(|| anyhow!("P0-S1 selected owner atom missing"))?;
                output.consume(instruction, atom)?;
                // W2-T: the fresh owner sits at the owned leaf's position in
                // the selected field; a loan leaf's result is a borrow and a
                // scalar's is trivial. One whole component keeps results[0].
                let mut owned = data.results.iter().copied().filter(|result| {
                    matches!(function.values[*result].ownership, ValueOwnership::Owned { .. })
                });
                let result = owned.next().unwrap_or(data.results[0]);
                if owned.next().is_some() {
                    return Err(anyhow!("P0-S1 take published more than one owner"));
                }
                require_owned_atom_source(
                    function,
                    result,
                    OwnershipAtomSource::CallResult,
                )?;
            }
            true
        }
        Instruction::P0S2 { operation, operands } => {
            use crate::lir::types::P0S2Operation as P;
            if *operation == P::Write {
                require_owned(function, operands[0])?;
                let atom = function.values[operands[0]].ownership_atom.expand()
                    .ok_or_else(|| anyhow!("S2a WRITE predecessor has no owned atom"))?;
                output.consume(instruction, atom)?;
                require_owned_atom_source(function, data.results[0], OwnershipAtomSource::CallResult)?;
                if function.values[data.results[0]].ownership_atom == function.values[operands[0]].ownership_atom {
                    return Err(anyhow!("S2a WRITE reused the predecessor atom"));
                }
            }
            true
        }
        Instruction::P0S1 {
            operation,
            input: value,
        } => {
            use crate::lir::types::P0S1Operation as P;
            if matches!(operation, P::Drop | P::Transfer) {
                require_owned(function, *value)?;
                let atom = function.values[*value]
                    .ownership_atom
                    .expand()
                    .ok_or_else(|| anyhow!("P0-S1 consuming operand has no owner atom"))?;
                output.consume(instruction, atom)?;
            }
            if matches!(operation, P::NewZero | P::Transfer) {
                let result = data.results[0];
                require_owned_atom_source(function, result, OwnershipAtomSource::CallResult)?;
                if *operation == P::Transfer
                    && function.values[result].ownership_atom
                        == function.values[*value].ownership_atom
                {
                    return Err(anyhow!("P0-S1 transfer reused the dead source owner atom"));
                }
            }
            *operation != P::Drop
        }
        Instruction::Poison { .. }
        | Instruction::IConst { .. }
        | Instruction::IAddChecked { .. }
        | Instruction::IAddWrapping { .. }
        | Instruction::IAddSaturating { .. }
        | Instruction::ISubChecked { .. }
        | Instruction::ISubWrapping { .. }
        | Instruction::ISubSaturating { .. }
        | Instruction::IMulChecked { .. }
        | Instruction::IMulWrapping { .. }
        | Instruction::IMulSaturating { .. }
        | Instruction::INegChecked { .. }
        | Instruction::INegWrapping { .. }
        | Instruction::INegSaturating { .. }
        | Instruction::IDivChecked { .. }
        | Instruction::IModChecked { .. }
        | Instruction::IShiftLeftChecked { .. }
        | Instruction::IShiftRightChecked { .. }
        | Instruction::ICmp { .. }
        | Instruction::Load { .. }
        | Instruction::Store { .. }
        | Instruction::FunctionRef { .. }
        | Instruction::StaticDictionaryRef { .. }
        | Instruction::LoadDictionaryMethod { .. }
        | Instruction::PublishStackDictionary { .. }
        | Instruction::LoadCapture { .. }
        | Instruction::BorrowProjection { .. }
        | Instruction::TakeOwnedCaptureForDrop { .. }
        | Instruction::TakeOwnedSumFieldForDrop { .. }
        | Instruction::TakeOwnedDictionaryFieldForDrop { .. } => true,
        Instruction::BeginStackDictionary { slot, cleanup, .. } => {
            output.acquire_obligation(
                instruction,
                CleanupObligation::StackDictionaryLifetime(*slot),
            )?;
            output.acquire_obligation(
                instruction,
                CleanupObligation::StackDictionaryContents {
                    slot: *slot,
                    cleanup: *cleanup,
                },
            )?;
            output
                .active_stack_roots
                .extend(stack_roots_for_dictionary_slot(function, *slot));
            true
        }
        Instruction::EndStackDictionaryLifetime { slot } => {
            if output.acquisition_order.iter().any(|obligation| {
                matches!(
                    obligation,
                    CleanupObligation::StackDictionaryContents { slot: actual, .. }
                        if actual == slot
                )
            }) {
                return Err(anyhow!(
                    "stack dictionary lifetime ended before content destruction"
                ));
            }
            output.consume_obligation(
                instruction,
                CleanupObligation::StackDictionaryLifetime(*slot),
            )?;
            output.active_stack_roots.retain(|root| {
                !matches!(root, BorrowRoot::StackDictionary { slot: actual, .. } if actual == slot)
            });
            false
        }
        Instruction::EndStackEnvironmentLifetime { slot } => {
            output.consume_obligation(
                instruction,
                CleanupObligation::StackEnvironmentLifetime(*slot),
            )?;
            output.active_stack_roots.retain(|root| {
                !matches!(root, BorrowRoot::StackEnvironment { slot: actual, .. } if actual == slot)
            });
            false
        }
        Instruction::AllocateHeapDictionary { cleanup, .. } => {
            output.acquire_obligation(
                instruction,
                CleanupObligation::RawHeapDictionary {
                    allocation: instruction,
                    cleanup: *cleanup,
                },
            )?;
            true
        }
        Instruction::PublishHeapDictionary { raw } => {
            let raw_data = function.values.get(*raw).ok_or_else(|| {
                anyhow!("heap dictionary publication references a missing raw value")
            })?;
            let ValueDefinition::InstructionResult {
                instruction: allocation,
                ..
            } = raw_data.definition
            else {
                return Err(anyhow!(
                    "heap dictionary raw value has no allocation identity"
                ));
            };
            let Instruction::AllocateHeapDictionary { cleanup, .. } = function
                .instructions
                .get(allocation)
                .ok_or_else(|| anyhow!("heap dictionary allocation instruction is missing"))?
                .operation
            else {
                return Err(anyhow!("heap dictionary raw value was not allocated"));
            };
            let replacements = distinct_owned_atoms(module, function, &data.results)?
                .into_iter()
                .map(CleanupObligation::OwnedAtom)
                .collect::<Vec<_>>();
            replace_cleanup_obligations(
                instruction,
                &mut output,
                &[CleanupObligation::RawHeapDictionary {
                    allocation,
                    cleanup,
                }],
                &replacements,
            )?;
            false
        }
        Instruction::DestroyStackDictionary {
            dictionary,
            cleanup,
        } => {
            let OwnershipAuthorityRoot::StackDictionary { slot, .. } =
                ultimate_value_root(module, function, *dictionary)?
            else {
                return Err(anyhow!("stack dictionary destruction has no stack root"));
            };
            output.consume_obligation(
                instruction,
                CleanupObligation::StackDictionaryContents {
                    slot,
                    cleanup: *cleanup,
                },
            )?;
            true
        }
        Instruction::StoreDictionaryMethod {
            environment,
            ownership,
            ..
        } => {
            if *ownership
                == crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Owned
                && let Some(atom) = owned_value_atom(function, *environment)?
            {
                output.consume(instruction, atom)?;
            }
            false
        }
        Instruction::ConstructSum { payload, .. } => {
            let removed = distinct_owned_atoms(module, function, payload)?
                .into_iter()
                .map(CleanupObligation::OwnedAtom)
                .collect::<Vec<_>>();
            let replacements = distinct_owned_atoms(module, function, &data.results)?
                .into_iter()
                .map(CleanupObligation::OwnedAtom)
                .collect::<Vec<_>>();
            replace_cleanup_obligations(instruction, &mut output, &removed, &replacements)?;
            false
        }
        Instruction::ConsumeAggregate { consume, .. } => {
            let record = function
                .ownership_provenance
                .aggregate_consumes
                .get(*consume)
                .ok_or_else(|| anyhow!("aggregate ownership transition is missing"))?;
            if !matches!(
                record.plan,
                crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy
            ) {
                let mut groups = Vec::<(OwnershipAtomId, Vec<OwnershipAtomId>)>::new();
                for result in &record.results {
                    if let crate::lir::provenance::AggregateResultOwnership::Transferred {
                        source_atom,
                        result_atom,
                    } = result.ownership
                    {
                        if let Some((_, results)) =
                            groups.iter_mut().find(|(source, _)| *source == source_atom)
                        {
                            if !results.contains(&result_atom) {
                                results.push(result_atom);
                            }
                        } else {
                            groups.push((source_atom, vec![result_atom]));
                        }
                    }
                }
                replace_transferred_atoms(instruction, &mut output, &groups)?;
            }
            false
        }
        Instruction::ConsumeSumVariant { consume, .. } => {
            let record = function
                .ownership_provenance
                .sum_consumes
                .get(*consume)
                .ok_or_else(|| anyhow!("sum ownership transition is missing"))?;
            let results = record
                .results
                .iter()
                .filter_map(|result| match result.ownership {
                    crate::lir::provenance::AggregateResultOwnership::Transferred {
                        result_atom,
                        ..
                    } => Some(result_atom),
                    _ => None,
                })
                .collect::<Vec<_>>();
            replace_transferred_atoms(instruction, &mut output, &[(record.parent_atom, results)])?;
            false
        }
        Instruction::Retain { .. } => true,
        Instruction::Release { value } => {
            let atom = owned_value_atom(function, *value)?.ok_or(
                LirOwnershipContractError::InstructionOwnershipTransitionMismatch {
                    block,
                    instruction,
                },
            )?;
            output.consume(instruction, atom)?;
            false
        }
        Instruction::MakeEnvironment { plan, captures } => {
            if let Some(fact) = authority.private_closure(*plan, "private closure lifetime plan missing") {
                let (scalar_count, storage) = fact?;
                anyhow::ensure!(
                    captures.len() == scalar_count + 1
                        && data.results.len() == 1,
                    "private scalar closure acquisition width changed"
                );
                if storage == crate::compiler::closure_plan::EnvironmentStorageClass::Static
                {
                    anyhow::ensure!(
                        function.values[data.results[0]].ownership == ValueOwnership::Static,
                        "private static context acquired a dynamic owner"
                    );
                } else {
                    require_owned_atom_source(
                        function,
                        data.results[0],
                        OwnershipAtomSource::HeapEnvironment(*plan),
                    )?;
                }
                true
            } else {
                let closure = module.closure_planning.plans.get(*plan).ok_or_else(|| {
                    anyhow!("environment ownership transition has no closure plan")
                })?;
                let material_captures = closure.captures.iter()
                    .filter(|capture| !capture.components.is_empty()).count();
                anyhow::ensure!(captures.len() == material_captures + 1,
                    "MakeEnvironment {plan:?} expects code plus {material_captures} logical captures, found {} operands", captures.len());
                let mut moved = Vec::new();
                for (index, capture) in closure
                    .captures
                    .iter()
                    .filter(|capture| !capture.components.is_empty())
                    .enumerate()
                {
                    if capture
                        .components
                        .iter()
                        .any(|component| component.ownership == FieldOwnership::Owned)
                        && let Some(atom) = owned_value_atom(function, captures[index + 1])?
                    {
                        if !moved.contains(&atom) {
                            moved.push(atom);
                        }
                    }
                }
                let replacements = distinct_owned_atoms(module, function, &data.results)?
                    .into_iter()
                    .map(CleanupObligation::OwnedAtom)
                    .collect::<Vec<_>>();
                replace_cleanup_obligations(
                    instruction,
                    &mut output,
                    &moved
                        .into_iter()
                        .map(CleanupObligation::OwnedAtom)
                        .collect::<Vec<_>>(),
                    &replacements,
                )?;
                false
            }
        }
        Instruction::CallStatic { .. } => {
            transfer_consumed_call_arguments_dispatch(
                module,
                function,
                block,
                instruction,
                &data.operation,
                &mut output,
                authority,
            )?;
            true
        }
        Instruction::CallIndirect { .. } => {
            transfer_consumed_call_arguments_dispatch(
                module,
                function,
                block,
                instruction,
                &data.operation,
                &mut output,
                authority,
            )?;
            true
        }
    };

    if publish_results {
        acquire_owned_results_dispatch(
            module,
            function,
            instruction,
            &data.results,
            &mut output,
            authority,
        )?;
    }
    if matches!(data.operation, Instruction::MakeEnvironment { .. }) {
        register_stack_environment_results(function, instruction, &data.results, &mut output)?;
    }
    #[cfg(test)]
    if let PlanAuthority::G3(r) = authority {
        r.committed(instruction)?;
    }
    output.validate_invariant()?;
    Ok(output)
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

fn validate_authority_at_terminator(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
    frame: &CfgOwnershipFrame,
) -> Result<()> {
    validate_authority_at_terminator_under(
        module,
        function,
        value,
        frame,
        PlanAuthority::of(module),
    )
}

fn validate_authority_at_terminator_under(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
    frame: &CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    #[cfg(test)]
    if let PlanAuthority::G3(context) = _authority {
        context.before_terminator(function, value)?;
    }
    if crate::lir::task_loop::is_task(module, function, value) {
        return Err(anyhow!("X1 task representation cannot enter a terminator"));
    }
    let data = function
        .values
        .get(value)
        .ok_or_else(|| anyhow!("terminator ownership references a missing value"))?;
    match data.ownership {
        ValueOwnership::Owned { .. } => {
            if let Some(atom) = scoped_owned_atom(module, function, value, _authority)?
                && !frame.live_owned.contains(&atom)
            {
                return Err(anyhow!("terminator uses unavailable owned atom {atom:?}"));
            }
        }
        ValueOwnership::Borrowed { .. } => match ultimate_value_root(module, function, value)? {
            OwnershipAuthorityRoot::Owned(root) => {
                if !frame.live_owned.contains(&root) {
                    return Err(anyhow!("terminator borrow root is unavailable"));
                }
            }
            OwnershipAuthorityRoot::StackEnvironment { owner, slot } => {
                if !frame
                    .active_stack_roots
                    .contains(&BorrowRoot::StackEnvironment { owner, slot })
                {
                    return Err(anyhow!("terminator stack-environment root is unavailable"));
                }
            }
            OwnershipAuthorityRoot::StackDictionary { owner, slot } => {
                if !frame
                    .active_stack_roots
                    .contains(&BorrowRoot::StackDictionary { owner, slot })
                {
                    return Err(anyhow!("terminator stack-dictionary root is unavailable"));
                }
            }
            OwnershipAuthorityRoot::ExternalParameter(_)
            | OwnershipAuthorityRoot::ImmortalStatic => {}
            OwnershipAuthorityRoot::P0TaskImport(_) => return Err(anyhow!("S2a task loan cannot enter a terminator")),
        },
        ValueOwnership::Static => require_static_value(module, function, value)?,
        ValueOwnership::Trivial => {}
        ValueOwnership::Consumed => {
            return Err(anyhow!("terminator uses consumed semantic poison as data"));
        }
    }
    Ok(())
}

fn is_authorized_consumed_poison_companion(
    module: &LirModule,
    function: &LirFunction,
    edge: CfgEdgeId,
    source: ValueId,
    destination: ValueId,
) -> Result<()> {
    let source_data = function.values.get(source).ok_or(
        LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        },
    )?;
    let destination_data = function.values.get(destination).ok_or(
        LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        },
    )?;
    let valid_shape = source_data.ownership == ValueOwnership::Consumed
        && source_data.ownership_atom.is_none()
        && destination_data.ownership == ValueOwnership::Trivial
        && destination_data.ownership_atom.is_none()
        && !matches!(
            source_data.lir_type,
            crate::lir::types::LirType::EnvironmentRef
                | crate::lir::types::LirType::DroppingEnvironmentRef
        )
        && source_data.representation == destination_data.representation;
    let ValueDefinition::InstructionResult { instruction, index } = source_data.definition else {
        return Err(LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        }
        .into());
    };
    let Some(instruction) = function.instructions.get(instruction) else {
        return Err(LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        }
        .into());
    };
    let Instruction::ConstructSum {
        layout, variant, ..
    } = instruction.operation
    else {
        return Err(LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        }
        .into());
    };
    let Some(layout) = module.materialized_sum_layouts.get(layout) else {
        return Err(LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        }
        .into());
    };
    let result_index = usize::from(index);
    let inactive = result_index != 0
        && !layout.variant_regions[variant.ordinal()]
            .component_range
            .contains(&result_index);
    if !valid_shape || !inactive {
        return Err(LirOwnershipContractError::InvalidConsumedPoisonCompanion {
            edge,
            value: source,
        }
        .into());
    }
    Ok(())
}

fn validate_edge_borrow_root(
    module: &LirModule,
    function: &LirFunction,
    edge: CfgEdgeId,
    value: ValueId,
    frame: &CfgOwnershipFrame,
) -> Result<()> {
    if crate::lir::task_loop::is_task(module,function,value) {
        return Err(anyhow!("X1 task representation cannot cross a CFG edge"));
    }
    match ultimate_value_root(module, function, value)? {
        OwnershipAuthorityRoot::Owned(root) => {
            if !frame.live_owned.contains(&root) {
                return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                    edge,
                    atom: root,
                }
                .into());
            }
        }
        OwnershipAuthorityRoot::StackEnvironment { owner, slot } => {
            if !frame
                .active_stack_roots
                .contains(&BorrowRoot::StackEnvironment { owner, slot })
            {
                return Err(anyhow!("semantic edge uses an inactive stack environment"));
            }
        }
        OwnershipAuthorityRoot::StackDictionary { owner, slot } => {
            if !frame
                .active_stack_roots
                .contains(&BorrowRoot::StackDictionary { owner, slot })
            {
                return Err(anyhow!("semantic edge uses an inactive stack dictionary"));
            }
        }
        OwnershipAuthorityRoot::ExternalParameter(_) | OwnershipAuthorityRoot::ImmortalStatic => {}
        OwnershipAuthorityRoot::P0TaskImport(_) => return Err(anyhow!("S2a task loan cannot cross a CFG edge")),
    }
    Ok(())
}

fn transfer_semantic_ownership_edge(
    module: &LirModule,
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    input: &CfgOwnershipFrame,
) -> Result<CfgOwnershipFrame> {
    transfer_semantic_ownership_edge_under(module, function, edge, input, PlanAuthority::of(module))
}

fn transfer_semantic_ownership_edge_under(
    module: &LirModule,
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    input: &CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<CfgOwnershipFrame> {
    let destination = function
        .blocks
        .get(edge.destination)
        .ok_or_else(|| anyhow!("semantic ownership edge destination is missing"))?;
    if edge.destination_arguments.len() != destination.params.len() {
        return Err(LirOwnershipContractError::OwnershipHelperArityInvariant {
            helper: "canonical semantic edge transfer",
            values: edge.destination_arguments.len(),
            contracts: destination.params.len(),
        }
        .into());
    }
    let mut output = input.clone();
    let plan = function
        .ownership_provenance
        .edge_plans
        .iter()
        .find(|plan| plan.edge == edge.id);
    let actions = plan.map_or(&[][..], |plan| plan.actions.as_slice());
    let mut transferred = HashSet::new();

    for action in actions {
        match *action {
            EdgeOwnershipAction::PromoteBorrowToOwned {
                source_atom,
                source_region,
                result_atom,
                destination_parameter,
                ..
            } => {
                let parameter = usize::from(destination_parameter);
                let source_value = *edge.source_arguments.get(parameter).ok_or(
                    LirOwnershipContractError::OwnershipHelperArityInvariant {
                        helper: "ownership promotion source",
                        values: edge.source_arguments.len(),
                        contracts: parameter + 1,
                    },
                )?;
                let source_metadata = function.ownership_provenance.atoms.get(source_atom).ok_or(
                    LirOwnershipContractError::MissingOwnershipAtom {
                        value: source_value,
                        atom: source_atom,
                    },
                )?;
                if !matches!(
                    source_metadata.origin,
                    OwnershipAtomOrigin::Borrowed { region } if region == source_region
                ) {
                    return Err(LirOwnershipContractError::OwnershipEdgeActionMismatch {
                        edge: edge.id,
                    }
                    .into());
                }
                validate_edge_borrow_root(module, function, edge.id, source_value, &output)?;
                if !output.live_owned.insert(result_atom) {
                    return Err(LirOwnershipContractError::OwnershipTransferredTwice {
                        edge: edge.id,
                        atom: result_atom,
                    }
                    .into());
                }
                output
                    .acquisition_order
                    .push(CleanupObligation::OwnedAtom(result_atom));
            }
            EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom,
                result_phi,
                ..
            } => {
                if !transferred.insert(source_atom) {
                    return Err(LirOwnershipContractError::OwnershipTransferredTwice {
                        edge: edge.id,
                        atom: source_atom,
                    }
                    .into());
                }
                output.rename(edge.id, source_atom, result_phi)?;
            }
        }
    }

    for (_index, (&argument, &parameter)) in edge
        .destination_arguments
        .iter()
        .zip(&destination.params)
        .enumerate()
    {
        #[cfg(test)]
        if let PlanAuthority::G3(r) = _authority {
            if r.kc_lane(function, edge, _index)? {
                continue;
            }
        }

        let argument_data = function
            .values
            .get(argument)
            .ok_or_else(|| anyhow!("semantic edge argument is missing"))?;
        let parameter_data = function
            .values
            .get(parameter)
            .ok_or_else(|| anyhow!("semantic edge parameter is missing"))?;
        match (argument_data.ownership, parameter_data.ownership) {
            (ValueOwnership::Owned { .. }, ValueOwnership::Owned { .. }) => {
                match (
                    scoped_owned_atom(module, function, argument, _authority)?,
                    scoped_owned_atom(module, function, parameter, _authority)?,
                ) {
                    (Some(source), Some(destination)) if source == destination => {
                        if !transferred.insert(source) {
                            return Err(LirOwnershipContractError::OwnershipTransferredTwice {
                                edge: edge.id,
                                atom: source,
                            }
                            .into());
                        }
                        if !output.live_owned.contains(&source) {
                            return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                                edge: edge.id,
                                atom: source,
                            }
                            .into());
                        }
                    }
                    (Some(source), Some(destination)) => {
                        let moved = actions.iter().any(|action| {
                            matches!(
                                action,
                                EdgeOwnershipAction::MoveOwnedIntoPhi {
                                    source_atom,
                                    result_phi,
                                    ..
                                } if *source_atom == source && *result_phi == destination
                            )
                        });
                        if !moved {
                            return Err(
                                LirOwnershipContractError::DestinationOwnershipNotProvided {
                                    edge: edge.id,
                                    atom: destination,
                                }
                                .into(),
                            );
                        }
                    }
                    (None, None) => {}
                    (_, Some(destination)) => {
                        return Err(LirOwnershipContractError::DestinationOwnershipNotProvided {
                            edge: edge.id,
                            atom: destination,
                        }
                        .into());
                    }
                    (Some(source), None) => {
                        return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                            edge: edge.id,
                            atom: source,
                        }
                        .into());
                    }
                }
            }
            (ValueOwnership::Borrowed { .. }, ValueOwnership::Borrowed { .. }) => {
                validate_edge_borrow_root(module, function, edge.id, argument, &output)?;
            }
            (ValueOwnership::Static, ValueOwnership::Static) => {
                require_static_value(module, function, argument)?;
            }
            (ValueOwnership::Trivial, ValueOwnership::Trivial) => {}
            (ValueOwnership::Consumed, ValueOwnership::Trivial) => {
                is_authorized_consumed_poison_companion(
                    module, function, edge.id, argument, parameter,
                )?;
            }
            _ => {
                return Err(
                    LirOwnershipContractError::OwnershipJoinDispositionMismatch {
                        edge: edge.id,
                        parameter: destination
                            .params
                            .iter()
                            .position(|candidate| *candidate == parameter)
                            .unwrap_or_default(),
                        source_ownership: argument_data.ownership,
                        destination_ownership: parameter_data.ownership,
                    }
                    .into(),
                );
            }
        }
    }

    #[cfg(test)]
    if let PlanAuthority::G3(r) = _authority {
        if let Some(owner) = r.retained(edge.id) {
            transferred.insert(owner);
        }
    }
    for atom in &input.live_owned {
        if !transferred.contains(atom) {
            return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                edge: edge.id,
                atom: *atom,
            }
            .into());
        }
    }
    let expected = destination
        .params
        .iter()
        .filter_map(|value| scoped_owned_atom(module, function, *value, _authority).transpose())
        .collect::<Result<HashSet<_>>>()?;
    #[cfg(test)]
    let expected = {
        let mut expected = expected;
        if let PlanAuthority::G3(r) = _authority {
            if let Some(owner) = r.retained(edge.id) {
                expected.insert(owner);
            }
        }
        expected
    };
    if output.live_owned != expected {
        if let Some(atom) = expected.difference(&output.live_owned).next().copied() {
            return Err(LirOwnershipContractError::DestinationOwnershipNotProvided {
                edge: edge.id,
                atom,
            }
            .into());
        }
        if let Some(atom) = output.live_owned.difference(&expected).next().copied() {
            return Err(LirOwnershipContractError::LiveOwnershipNotTransferred {
                edge: edge.id,
                atom,
            }
            .into());
        }
    }
    output.validate_invariant()?;
    Ok(output)
}

// Ordinary execution meters physical promotion blocks before phi renaming.
// Keep the semantic transfer/report families authoritative and snapshot only
// their checked intermediate physical input states for ordinary fuel cleanup.
fn append_ordinary_trampoline_input_rows(
    module: &LirModule,
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    input: &CfgOwnershipFrame,
    outgoing: &CfgOwnershipFrame,
    authority: PlanAuthority<'_>,
    report: &mut FunctionOwnershipValidationReport,
) -> Result<()> {
    let Some(block_id) = edge.trampoline else {
        return Ok(());
    };
    let block = &function.blocks[block_id];
    let mut frame = input.clone();
    for &instruction in &block.instructions {
        report
            .pre_execution_sites
            .push(ValidatedPreExecutionCleanupSite {
                site: FailureSite::Instruction {
                    block: block_id,
                    instruction,
                },
                actions: frame.cleanup_actions(),
            });
        frame = apply_instruction_ownership_under(
            module,
            function,
            block_id,
            instruction,
            &frame,
            authority,
        )?;
    }
    report
        .pre_execution_sites
        .push(ValidatedPreExecutionCleanupSite {
            site: FailureSite::Terminator { block: block_id },
            actions: frame.cleanup_actions(),
        });
    // Only the forwarding edge renames temporary Retain atoms into phis.
    // Check the complete canonical frame, including order and stack owners.
    if let Some(plan) = function
        .ownership_provenance
        .edge_plans
        .iter()
        .find(|plan| plan.edge == edge.id)
    {
        for action in &plan.actions {
            if let EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom,
                result_phi,
                ..
            } = *action
            {
                frame.rename(edge.id, source_atom, result_phi)?;
            }
        }
    }
    if frame != *outgoing {
        return Err(anyhow!(
            "physical trampoline ownership disagrees with canonical edge transfer"
        ));
    }
    Ok(())
}

fn merge_canonical_entry(
    entry_block: BlockId,
    block: BlockId,
    edge: CfgEdgeId,
    incoming: CfgOwnershipFrame,
    entries: &mut cranelift_entity::SecondaryMap<BlockId, Option<BlockOwnershipEntry>>,
    worklist: &mut VecDeque<BlockId>,
) -> Result<()> {
    match entries.get(block).and_then(|entry| entry.as_ref()) {
        Some(existing) if existing.frame.live_owned != incoming.live_owned => {
            let Some(first_edge) = existing.first_edge else {
                return Err(LirOwnershipContractError::LoopOwnershipDoesNotConverge {
                    block: entry_block,
                    edge,
                }
                .into());
            };
            Err(LirOwnershipContractError::OwnershipFrameMismatchAtBlock {
                block,
                first_edge,
                second_edge: edge,
                first_atoms: existing.frame.owned_acquisition_order(),
                second_atoms: incoming.owned_acquisition_order(),
            }
            .into())
        }
        Some(existing)
            if existing.frame.owned_acquisition_order() != incoming.owned_acquisition_order() =>
        {
            let Some(first_edge) = existing.first_edge else {
                return Err(LirOwnershipContractError::LoopOwnershipDoesNotConverge {
                    block: entry_block,
                    edge,
                }
                .into());
            };
            Err(
                LirOwnershipContractError::OwnershipAcquisitionOrderMismatch {
                    block,
                    first_edge,
                    second_edge: edge,
                    first_order: existing.frame.owned_acquisition_order(),
                    second_order: incoming.owned_acquisition_order(),
                }
                .into(),
            )
        }
        Some(existing) if existing.frame.acquisition_order != incoming.acquisition_order => {
            let Some(first_edge) = existing.first_edge else {
                return Err(LirOwnershipContractError::LoopCleanupDoesNotConverge {
                    block: entry_block,
                    edge,
                }
                .into());
            };
            Err(LirOwnershipContractError::CleanupFrameMismatchAtBlock {
                block,
                first_edge,
                second_edge: edge,
                first: existing.frame.cleanup_actions(),
                second: incoming.cleanup_actions(),
            }
            .into())
        }
        Some(existing) if existing.frame.active_stack_roots != incoming.active_stack_roots => {
            let Some(first_edge) = existing.first_edge else {
                return Err(LirOwnershipContractError::LoopOwnershipDoesNotConverge {
                    block: entry_block,
                    edge,
                }
                .into());
            };
            Err(LirOwnershipContractError::OwnershipFrameMismatchAtBlock {
                block,
                first_edge,
                second_edge: edge,
                first_atoms: existing.frame.owned_acquisition_order(),
                second_atoms: incoming.owned_acquisition_order(),
            }
            .into())
        }
        Some(_) => Ok(()),
        None => {
            entries[block] = Some(BlockOwnershipEntry {
                frame: incoming,
                first_edge: Some(edge),
            });
            worklist.push_back(block);
            Ok(())
        }
    }
}

fn discharge_returned_ownership(
    function: &LirFunction,
    block: BlockId,
    values: &[ValueId],
    frame: &CfgOwnershipFrame,
) -> Result<()> {
    let mut terminal = frame.clone();
    let mut discharged = HashSet::new();
    for (&value, result) in values.iter().zip(&function.abi_signature.returns) {
        if result.ownership != ResultOwnership::Produced {
            continue;
        }
        let atom = owned_value_atom(function, value)?.ok_or(
            LirOwnershipContractError::ReturnAtomMismatch {
                block,
                index: discharged.len(),
                value,
                atom: None,
            },
        )?;
        if !discharged.insert(atom) {
            continue;
        }
        if !terminal.live_owned.remove(&atom) {
            return Err(LirOwnershipContractError::ReturnLeavesLiveOwnership {
                block,
                atoms: terminal.owned_acquisition_order(),
            }
            .into());
        }
        let Some(position) = terminal
            .acquisition_order
            .iter()
            .position(|candidate| *candidate == CleanupObligation::OwnedAtom(atom))
        else {
            return Err(anyhow!("returned atom is absent from acquisition order"));
        };
        terminal.acquisition_order.remove(position);
    }
    terminal.validate_invariant()?;
    if !terminal.live_owned.is_empty() {
        return Err(LirOwnershipContractError::ReturnLeavesLiveOwnership {
            block,
            atoms: terminal.owned_acquisition_order(),
        }
        .into());
    }
    let actions = terminal.cleanup_actions();
    if !actions.is_empty() || !terminal.active_stack_roots.is_empty() {
        return Err(
            LirOwnershipContractError::ReturnLeavesCleanupObligations { block, actions }.into(),
        );
    }
    Ok(())
}

fn validate_canonical_cfg_ownership(
    module: &LirModule,
    function_id: LirFunctionId,
    function: &LirFunction,
    authority: PlanAuthority<'_>,
) -> Result<FunctionOwnershipValidationReport> {
    let entry = function
        .entry_block
        .ok_or_else(|| anyhow!("function has no entry block"))?;
    let semantic_edges = semantic_ownership_edges(function)?;
    let mut edges_by_source = HashMap::<BlockId, Vec<&SemanticOwnershipEdge>>::new();
    for edge in &semantic_edges {
        edges_by_source
            .entry(edge.id.source)
            .or_default()
            .push(edge);
    }
    #[cfg(test)]
    let initial_frame = if let PlanAuthority::Decided(readings) = authority {
        readings.entry_frame(module, function_id, function)?
    } else {
        entry_ownership_frame(function, entry)?
    };
    #[cfg(not(test))]
    let initial_frame = entry_ownership_frame(function, entry)?;
    let mut entries = cranelift_entity::SecondaryMap::new();
    entries[entry] = Some(BlockOwnershipEntry {
        frame: initial_frame,
        first_edge: None,
    });
    let mut worklist = VecDeque::from([entry]);
    let mut processed = HashSet::new();
    let mut report = FunctionOwnershipValidationReport::new(function_id);
    // Ordinary fuel stops precede every instruction and terminator. Freeze
    // their exact input ownership, just as installed/private execution does.
    let emits_pre_execution_rows = authority.emits_pre_execution_rows()
        || (module.private_p0_s1.is_none()
            && !module
                .selected_target
                .runtime_abi_identity()
                .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION));

    while let Some(block_id) = worklist.pop_front() {
        if !processed.insert(block_id) {
            continue;
        }
        let block = function
            .blocks
            .get(block_id)
            .ok_or_else(|| anyhow!("ownership fixed point reached a missing block"))?;
        if matches!(block.origin, BlockOrigin::OwnershipTrampoline { .. }) {
            return Err(anyhow!(
                "physical ownership trampoline entered the semantic fixed point"
            ));
        }
        let mut frame = entries
            .get(block_id)
            .and_then(|entry| entry.as_ref())
            .ok_or_else(|| anyhow!("ownership fixed point reached an unavailable block"))?
            .frame
            .clone();
        #[cfg(test)]
        if let PlanAuthority::G3(r) = authority {
            r.at_block(block_id, &frame)?;
        }
        if let BlockOrigin::CleanupPad { plan } = block.origin {
            let stored = function
                .ownership_provenance
                .cleanup_plans
                .entries
                .get(plan)
                .ok_or(LirOwnershipContractError::MissingCleanupPlan { plan })?;
            let expected = frame.cleanup_actions();
            let actual = stored.actions.iter().copied().collect::<Vec<_>>();
            if expected != actual {
                return Err(LirOwnershipContractError::StoredCleanupPlanMismatch {
                    block: block_id,
                    plan,
                    expected,
                    actual,
                }
                .into());
            }
        }
        for &instruction in &block.instructions {
            if emits_pre_execution_rows {
                report
                    .pre_execution_sites
                    .push(ValidatedPreExecutionCleanupSite {
                        site: FailureSite::Instruction {
                            block: block_id,
                            instruction,
                        },
                        actions: frame.cleanup_actions(),
                    });
            }
            if let Some(site) = derive_failure_cleanup_site_dispatch(
                module,
                function,
                block_id,
                instruction,
                &frame,
                authority,
            )? {
                push_failure_site(function, &mut report, site)?;
            }
            frame = apply_instruction_ownership_under(
                module,
                function,
                block_id,
                instruction,
                &frame,
                authority,
            )?;
        }
        let terminator = block
            .terminator
            .as_ref()
            .ok_or_else(|| anyhow!("ownership block has no terminator"))?;
        if emits_pre_execution_rows {
            report
                .pre_execution_sites
                .push(ValidatedPreExecutionCleanupSite {
                    site: FailureSite::Terminator { block: block_id },
                    actions: frame.cleanup_actions(),
                });
        }
        #[cfg(test)]
        if let PlanAuthority::G3(context) = authority {
            context.guard_terminator(function, block_id)?;
        }
        match &terminator.operation {
            Terminator::Return { values } => {
                for (index, &value) in values.iter().enumerate() {
                    // Managed-sum P2 (card 0091): a returned Consumed lane of a
                    // verified all-trivial group is not data at the terminator.
                    if all_trivial_group_lane(
                        module,
                        function,
                        SumGroupAbi::Function(function),
                        crate::lir::types::SumGroupBoundary::Result,
                        values,
                        index,
                    ) {
                        continue;
                    }
                    #[cfg(test)]
                    if let PlanAuthority::Decided(readings) = authority {
                        if readings.tag_at_return(module, function_id, function, value, &frame)? {
                            continue;
                        }
                    }
                    validate_authority_at_terminator_dispatch(
                        module, function, value, &frame, authority,
                    )?;
                }
                #[cfg(test)]
                if let PlanAuthority::Decided(readings) = authority {
                    readings.discharge(module, function_id, function, block_id, &frame)?;
                } else {
                    discharge_returned_ownership(function, block_id, values, &frame)?;
                }
                #[cfg(not(test))]
                discharge_returned_ownership(function, block_id, values, &frame)?;
            }
            Terminator::Jump { .. } => {}
            Terminator::Branch { condition, .. } => {
                validate_authority_at_terminator_dispatch(
                    module, function, *condition, &frame, authority,
                )?;
            }
            Terminator::Switch { discriminant, .. } => {
                validate_authority_at_terminator_dispatch(
                    module,
                    function,
                    *discriminant,
                    &frame,
                    authority,
                )?;
            }
            Terminator::Trap { .. } | Terminator::Unreachable => {}
            Terminator::AbortInvalidSumTag { observed_tag, .. } => {
                validate_authority_at_terminator_dispatch(
                    module,
                    function,
                    *observed_tag,
                    &frame,
                    authority,
                )?;
            }
        }
        if let Some(terminal) = exceptional_terminal(block_id, &terminator.operation, &frame) {
            push_exceptional_terminal(&mut report, terminal)?;
        } else {
            match &terminator.operation {
                Terminator::Return { .. } => {
                    push_normal_terminal(&mut report, block_id, NormalTerminalKind::Return)?;
                }
                Terminator::Jump { .. } | Terminator::Branch { .. } | Terminator::Switch { .. } => {
                    push_normal_terminal(&mut report, block_id, NormalTerminalKind::ControlFlow)?;
                }
                Terminator::Trap { .. }
                | Terminator::AbortInvalidSumTag { .. }
                | Terminator::Unreachable => {
                    return Err(anyhow!(
                        "exceptional terminator was not assigned an explicit policy"
                    ));
                }
            }
        }
        for edge in edges_by_source.get(&block_id).into_iter().flatten() {
            #[cfg(test)]
            if let PlanAuthority::G3(r) = authority {
                if !r.take_edge(edge) {
                    continue;
                }
            }
            let outgoing = transfer_semantic_ownership_edge_dispatch(
                module, function, edge, &frame, authority,
            )?;
            if module.private_p0_s1.is_none()
                && !module
                    .selected_target
                    .runtime_abi_identity()
                    .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
            {
                append_ordinary_trampoline_input_rows(
                    module,
                    function,
                    edge,
                    &frame,
                    &outgoing,
                    authority,
                    &mut report,
                )?;
            }
            merge_canonical_entry(
                entry,
                edge.destination,
                edge.id,
                outgoing,
                &mut entries,
                &mut worklist,
            )?;
        }
    }
    report.failure_sites.sort_by_key(|entry| match entry.site {
        FailureSite::Instruction { block, instruction } => (block.as_u32(), instruction.as_u32()),
        FailureSite::Terminator { block } => (block.as_u32(), u32::MAX),
    });
    report
        .exceptional_terminals
        .sort_by_key(|entry| match entry.site {
            FailureSite::Instruction { block, instruction } => {
                (block.as_u32(), instruction.as_u32())
            }
            FailureSite::Terminator { block } => (block.as_u32(), u32::MAX),
        });
    report
        .normal_terminals
        .sort_by_key(|terminal| terminal.block.as_u32());
    validate_report_shape(function, &report, &processed)?;
    Ok(report)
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
    if arguments.len() != parameters.len() {
        return Err(LirOwnershipContractError::OwnershipHelperArityInvariant {
            helper: "consume_call_arguments",
            values: arguments.len(),
            contracts: parameters.len(),
        }
        .into());
    }
    let mut next_consumed = consumed.clone();
    let mut next_function_sinks = function_sinks.clone();
    for (&argument, parameter) in arguments.iter().zip(parameters) {
        if parameter.ownership == crate::lir::types::ParameterOwnership::Consumed {
            require_owned(function, argument)?;
            consume(argument, &mut next_consumed, &mut next_function_sinks)?;
        }
    }
    *consumed = next_consumed;
    *function_sinks = next_function_sinks;
    Ok(())
}

pub(crate) fn instruction_operands(instruction: &Instruction) -> Vec<ValueId> {
    match instruction {
        Instruction::P0S2 { operands, .. } => operands.iter().copied().collect(),
        Instruction::P0S1 { input, .. } => vec![*input],
        Instruction::P0Project { values, owner, .. } => values
            .iter()
            .copied()
            .chain(owner.iter().copied())
            .collect(),
        Instruction::Poison { .. }
        | Instruction::IConst { .. }
        | Instruction::FunctionRef { .. }
        | Instruction::StaticDictionaryRef { .. }
        | Instruction::BeginStackDictionary { .. }
        | Instruction::AllocateHeapDictionary { .. }
        | Instruction::EndStackDictionaryLifetime { .. }
        | Instruction::EndStackEnvironmentLifetime { .. } => Vec::new(),
        Instruction::ConstructSum { payload, .. } => payload.to_vec(),
        Instruction::IAddChecked { lhs, rhs }
        | Instruction::IAddWrapping { lhs, rhs }
        | Instruction::IAddSaturating { lhs, rhs }
        | Instruction::ISubChecked { lhs, rhs }
        | Instruction::ISubWrapping { lhs, rhs }
        | Instruction::ISubSaturating { lhs, rhs }
        | Instruction::IMulChecked { lhs, rhs }
        | Instruction::IMulWrapping { lhs, rhs }
        | Instruction::IMulSaturating { lhs, rhs }
        | Instruction::IDivChecked { lhs, rhs }
        | Instruction::IModChecked { lhs, rhs }
        | Instruction::ICmp { lhs, rhs, .. } => vec![*lhs, *rhs],
        Instruction::INegChecked { value }
        | Instruction::INegWrapping { value }
        | Instruction::INegSaturating { value } => vec![*value],
        Instruction::IShiftLeftChecked { value, count }
        | Instruction::IShiftRightChecked { value, count } => vec![*value, *count],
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

pub(crate) fn terminator_operands(terminator: &Terminator) -> Vec<ValueId> {
    match terminator {
        Terminator::Return { values } | Terminator::Jump { args: values, .. } => values.to_vec(),
        Terminator::Branch {
            condition,
            then_args,
            else_args,
            ..
        } => std::iter::once(*condition)
            .chain(then_args.iter().copied())
            .chain(else_args.iter().copied())
            .collect(),
        Terminator::Switch {
            discriminant,
            arms,
            default_args,
            ..
        } => std::iter::once(*discriminant)
            .chain(arms.iter().flat_map(|arm| arm.args.iter().copied()))
            .chain(default_args.iter().copied())
            .collect(),
        Terminator::AbortInvalidSumTag { observed_tag, .. } => vec![*observed_tag],
        Terminator::Trap { .. } | Terminator::Unreachable => Vec::new(),
    }
}

fn is_raw_dictionary_resource_operand(instruction: &Instruction, value: ValueId) -> bool {
    match instruction {
        Instruction::StoreDictionaryMethod { raw, .. }
        | Instruction::PublishStackDictionary { raw, .. }
        | Instruction::PublishHeapDictionary { raw } => *raw == value,
        _ => false,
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
            sum_groups: Vec::new(),
            custody_profile: None,
        }
    }

    fn r5_legacy_environment() -> (LirModule, LirFunctionId, BlockId, InstId, ClosurePlanId) {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let function_ref = module.representations.builtins.function_ref;
        let owner = DefId::from_u32(0);
        let plan = single_field_plan(&mut module, owner, managed, FieldOwnership::Owned);
        let mut function = LirFunction::new_declared(owner, "r5_legacy_environment".into(),
            ConcreteMorphismSignature { source: StructureId::from_u32(0), target: StructureId::from_u32(0) },
            empty_signature(smallvec::smallvec![AbiParameter { ty: LirType::EnvironmentRef,
                representation: managed, role: AbiParameterRole::User, ownership: ParameterOwnership::Consumed }]),
            SourceAnchor::default());
        let mut b = LirFunctionBuilder::new(&mut function);
        let block = b.create_block();
        b.set_entry_block(block).unwrap();
        let capture = owned_parameter(&mut b, block, managed);
        let code = b.append_instruction(block, Instruction::FunctionRef { function: LirFunctionId::from_u32(0) },
            &[function_ref], &[LirType::FunctionRef], SourceAnchor::default())[0];
        let environment = b.append_instruction(block, Instruction::MakeEnvironment {
            plan, captures: smallvec::smallvec![code, capture] }, &[managed], &[LirType::EnvironmentRef], SourceAnchor::default())[0];
        b.set_value_ownership(environment, ValueOwnership::Owned { origin: OwnedOrigin::HeapEnvironment(plan) });
        b.set_environment_origin(environment, Some(EnvironmentOrigin::RcHeap));
        let atom = b.function_mut().ownership_provenance.create_owned_atom(managed, OwnershipAtomSource::HeapEnvironment(plan));
        b.function_mut().values[environment].ownership_atom = Some(atom).into();
        b.append_instruction(block, Instruction::Release { value: environment }, &[], &[], SourceAnchor::default());
        b.terminate(block, Terminator::Return { values: smallvec::smallvec![] }, SourceAnchor::default()).unwrap();
        b.finish().unwrap();
        let instruction = function.blocks[block].instructions[1];
        let id = module.functions.push(function);
        OwnershipValidator::validate(&module).unwrap();
        (module, id, block, instruction, plan)
    }

    #[test]
    fn l2_r2r5_o1a_legacy_missing_plan_is_error() {
        let (mut module, id, _, instruction, _) = r5_legacy_environment();
        let missing = ClosurePlanId::from_u32(u32::MAX - 1);
        let Instruction::MakeEnvironment { plan, .. } = &mut module.functions[id].instructions[instruction].operation else { unreachable!() };
        *plan = missing;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| OwnershipValidator::validate(&module)));
        assert_eq!(result.expect("missing plan must not panic").unwrap_err().root_cause().to_string(),
            format!("MakeEnvironment references missing plan {missing:?}"));
    }

    #[test]
    fn l2_r2r5_o1b_legacy_capture_arity_is_error() {
        let (mut module, id, _, instruction, plan) = r5_legacy_environment();
        let Instruction::MakeEnvironment { captures, .. } = &mut module.functions[id].instructions[instruction].operation else { unreachable!() };
        captures.pop().unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| OwnershipValidator::validate(&module)));
        assert_eq!(result.expect("short captures must not panic").unwrap_err().root_cause().to_string(),
            format!("MakeEnvironment {plan:?} expects code plus 1 logical captures, found 1 operands"));
    }

    #[test]
    fn l2_r2r5_o1c_direct_legacy_transition_arity_is_error() {
        let (mut module, id, block, instruction, plan) = r5_legacy_environment();
        let input = entry_ownership_frame(&module.functions[id], block).unwrap();
        let before = input.clone();
        apply_instruction_ownership(&module, &module.functions[id], block, instruction, &input).unwrap();
        let Instruction::MakeEnvironment { captures, .. } = &mut module.functions[id].instructions[instruction].operation else { unreachable!() };
        captures.pop().unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(||
            apply_instruction_ownership(&module, &module.functions[id], block, instruction, &input)));
        assert_eq!(result.expect("short transition captures must not panic").unwrap_err().root_cause().to_string(),
            format!("MakeEnvironment {plan:?} expects code plus 1 logical captures, found 1 operands"));
        assert_eq!(input, before);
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
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(representation, OwnershipAtomSource::Parameter(0));
        builder.function_mut().values[value].ownership_atom = Some(atom).into();
        value
    }

    fn borrowed_parameter(
        builder: &mut LirFunctionBuilder<'_>,
        block: crate::lir::ids::BlockId,
        representation: crate::compiler::lowering_plan::RepresentationId,
        lir_type: LirType,
        source: BorrowSource,
        parameter: u16,
    ) -> ValueId {
        let value = builder.append_block_parameter(
            block,
            representation,
            lir_type,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(value, ValueOwnership::Borrowed { source });
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom(
                representation,
                BorrowRoot::ExternalParameter { parameter },
                None,
                crate::lir::provenance::BorrowOrigin::Parameter { parameter },
            );
        builder.function_mut().values[value].ownership_atom = Some(atom).into();
        value
    }

    fn static_parameter(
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
        builder.set_value_ownership(value, ValueOwnership::Static);
        builder.set_environment_origin(value, Some(EnvironmentOrigin::ImmortalStatic));
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_static_atom(representation);
        builder.function_mut().values[value].ownership_atom = Some(atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![value],
            representation,
            Some(atom),
        );
        value
    }

    fn parallel_edge_phi_function() -> (
        LirFunction,
        OwnershipPhiId,
        CfgEdgeId,
        CfgEdgeId,
        OwnershipAtomId,
        OwnershipAtomId,
    ) {
        let module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let boolean = module.representations.builtins.boolean;
        let mut function = LirFunction::new_declared(
            DefId::from_u32(91),
            "parallel_edge_phi".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            empty_signature(smallvec::smallvec![]),
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let source = builder.create_block();
        let destination = builder.create_block();
        builder.set_entry_block(source).unwrap();
        let condition =
            builder.append_block_parameter(source, boolean, LirType::Bool, SourceAnchor::default());
        let first = owned_parameter(&mut builder, source, managed);
        let second = owned_parameter(&mut builder, source, managed);
        let first_atom = builder.function().values[first]
            .ownership_atom
            .expand()
            .unwrap();
        let second_atom = builder.function().values[second]
            .ownership_atom
            .expand()
            .unwrap();
        let edge0 = CfgEdgeId {
            source,
            successor_ordinal: 0,
        };
        let edge1 = CfgEdgeId {
            source,
            successor_ordinal: 1,
        };
        let result_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_phi(
                managed,
                smallvec::smallvec![
                    crate::lir::provenance::OwnershipPhiIncoming {
                        edge: edge0,
                        atom: first_atom,
                    },
                    crate::lir::provenance::OwnershipPhiIncoming {
                        edge: edge1,
                        atom: second_atom,
                    },
                ],
            );
        let phi = owned_phi_for_atom(builder.function(), result_atom).unwrap();
        let result = builder.append_block_parameter(
            destination,
            managed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            result,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            },
        );
        builder.set_environment_origin(result, Some(EnvironmentOrigin::RcHeap));
        builder.function_mut().values[result].ownership_atom = Some(result_atom).into();
        for (value, atom) in [
            (first, first_atom),
            (second, second_atom),
            (result, result_atom),
        ] {
            builder.function_mut().ownership_provenance.record_bundle(
                smallvec::smallvec![value],
                managed,
                Some(atom),
            );
        }
        builder
            .terminate(
                source,
                Terminator::Branch {
                    condition,
                    then_target: destination,
                    then_args: smallvec::smallvec![first],
                    else_target: destination,
                    else_args: smallvec::smallvec![second],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        for (edge, atom) in [(edge0, first_atom), (edge1, second_atom)] {
            builder
                .function_mut()
                .ownership_provenance
                .record_edge_action(
                    edge,
                    destination,
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: atom,
                        result_phi: result_atom,
                        destination_parameter: 0,
                    },
                )
                .unwrap();
        }
        (function, phi, edge0, edge1, first_atom, second_atom)
    }

    #[test]
    fn ownership_phi_preserves_parallel_semantic_edges() {
        let (function, phi, edge0, edge1, first_atom, second_atom) = parallel_edge_phi_function();
        validate_exact_ownership_edges_and_phis(&function).unwrap();
        assert_eq!(
            function.ownership_provenance.phis[phi].incoming.as_slice(),
            &[
                crate::lir::provenance::OwnershipPhiIncoming {
                    edge: edge0,
                    atom: first_atom,
                },
                crate::lir::provenance::OwnershipPhiIncoming {
                    edge: edge1,
                    atom: second_atom,
                },
            ]
        );
    }

    #[test]
    fn ownership_phi_rejects_missing_duplicate_and_mismatched_parallel_inputs() {
        let (mut missing, phi, _, edge1, _, _) = parallel_edge_phi_function();
        missing.ownership_provenance.phis[phi]
            .incoming
            .retain(|incoming| incoming.edge != edge1);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_exact_ownership_edges_and_phis(&missing)
        }));
        let error = outcome.unwrap().unwrap_err();
        assert!(
            matches!(
                error.downcast_ref::<LirOwnershipContractError>(),
                Some(LirOwnershipContractError::MissingOwnershipPhiIncoming { edge, .. })
                    if *edge == edge1
            ),
            "unexpected structured error: {error:#}"
        );

        let (mut duplicate, phi, _, edge1, _, second_atom) = parallel_edge_phi_function();
        duplicate.ownership_provenance.phis[phi].incoming.push(
            crate::lir::provenance::OwnershipPhiIncoming {
                edge: edge1,
                atom: second_atom,
            },
        );
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_exact_ownership_edges_and_phis(&duplicate)
        }));
        let error = outcome.unwrap().unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::DuplicateOwnershipPhiIncoming { edge, .. })
                if *edge == edge1
        ));

        let (mut mismatched, phi, edge0, edge1, first_atom, _) = parallel_edge_phi_function();
        mismatched.ownership_provenance.phis[phi].incoming = smallvec::smallvec![
            crate::lir::provenance::OwnershipPhiIncoming {
                edge: edge0,
                atom: first_atom,
            },
            crate::lir::provenance::OwnershipPhiIncoming {
                edge: edge1,
                atom: first_atom,
            },
        ];
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_exact_ownership_edges_and_phis(&mismatched)
        }));
        let error = outcome.unwrap().unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnershipPhiIncomingAtomMismatch { edge, .. })
                if *edge == edge1
        ));
    }

    #[test]
    fn ownership_edge_plans_are_complete_exact_and_non_orphaned() {
        let (mut missing, _, _, edge1, _, _) = parallel_edge_phi_function();
        missing
            .ownership_provenance
            .edge_plans
            .retain(|plan| plan.edge != edge1);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_exact_ownership_edges_and_phis(&missing)
        }));
        let error = outcome.unwrap().unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::MissingOwnershipEdgePlan { edge })
                if *edge == edge1
        ));

        let (mut mismatched, _, edge0, _, _, second_atom) = parallel_edge_phi_function();
        let plan = mismatched
            .ownership_provenance
            .edge_plans
            .iter_mut()
            .find(|plan| plan.edge == edge0)
            .unwrap();
        let EdgeOwnershipAction::MoveOwnedIntoPhi { source_atom, .. } = &mut plan.actions[0] else {
            unreachable!()
        };
        *source_atom = second_atom;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_exact_ownership_edges_and_phis(&mismatched)
        }));
        let error = outcome.unwrap().unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnershipEdgeActionMismatch { edge })
                if *edge == edge0
        ));

        let (mut orphan, _, _, _, _, _) = parallel_edge_phi_function();
        let mut plan = orphan.ownership_provenance.edge_plans[0].clone();
        plan.edge.successor_ordinal = 9;
        orphan.ownership_provenance.edge_plans.push(plan);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_exact_ownership_edges_and_phis(&orphan)
        }));
        let error = outcome.unwrap().unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OrphanOwnershipEdgePlan { edge })
                if edge.successor_ordinal == 9
        ));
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
        let environment_atom = builder.function().values[environment]
            .ownership_atom
            .expand()
            .unwrap();
        builder.function_mut().values[then_environment].ownership_atom =
            Some(environment_atom).into();
        builder.function_mut().values[else_environment].ownership_atom =
            Some(environment_atom).into();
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
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::LiveOwnershipNotTransferred { .. })
        ));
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
        let source = borrowed_parameter(
            &mut builder,
            entry,
            borrowed,
            LirType::EnvironmentRef,
            BorrowSource::HiddenEnvironment,
            0,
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
        let diagnostic = format!("{error:#}");
        assert!(
            diagnostic.contains("used after its ownership token was consumed"),
            "{error:#}"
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
                    ownership: ResultOwnership::BorrowedFrom(BorrowSource::HiddenEnvironment),
                }]
            } else {
                smallvec::smallvec![]
            },
            sum_groups: Vec::new(),
            custody_profile: None,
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
        let stack = borrowed_parameter(
            &mut builder,
            entry,
            borrowed,
            LirType::EnvironmentRef,
            BorrowSource::HiddenEnvironment,
            0,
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
            assert!(
                format!("{error:#}").contains("stack environment"),
                "{error:#}"
            );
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
            sum_groups: Vec::new(),
            custody_profile: None,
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
        let loop_atom = builder.function().values[entry_environment]
            .ownership_atom
            .expand()
            .unwrap();
        for value in [header_environment, body_environment, exit_environment] {
            builder.function_mut().values[value].ownership_atom = Some(loop_atom).into();
        }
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

    fn consumed_and_borrowed_alias_module() -> LirModule {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let borrowed = module.representations.builtins.borrowed_environment;
        let callee_abi = AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed,
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Borrowed,
                },
            ],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut callee = LirFunction::new_runtime_shim(
            "consume_and_borrow".into(),
            callee_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut callee);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let owner = owned_parameter(&mut builder, entry, managed);
        borrowed_parameter(
            &mut builder,
            entry,
            borrowed,
            LirType::EnvironmentRef,
            BorrowSource::Parameter(1),
            1,
        );
        builder.append_instruction(
            entry,
            Instruction::Release { value: owner },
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
        let callee = module.functions.push(callee);

        let caller_abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: managed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed,
            }],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut caller = LirFunction::new_runtime_shim(
            "aliasing_caller".into(),
            caller_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut caller);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let owner = owned_parameter(&mut builder, entry, managed);
        let owner_atom = builder.function().values[owner]
            .ownership_atom
            .expand()
            .unwrap();
        let projection = builder.append_instruction(
            entry,
            Instruction::BorrowProjection { value: owner },
            &[borrowed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            projection,
            ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            },
        );
        builder.set_environment_origin(projection, Some(EnvironmentOrigin::RcHeap));
        let projection_atom = builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom(
                borrowed,
                BorrowRoot::OwnedAtom(owner_atom),
                None,
                crate::lir::provenance::BorrowOrigin::EnvironmentField {
                    owner_atom,
                    capture: 0,
                    component: 0,
                },
            );
        builder.function_mut().values[projection].ownership_atom = Some(projection_atom).into();
        builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: callee,
                args: smallvec::smallvec![owner, projection],
            },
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
        module.functions.push(caller);
        module
    }

    #[test]
    fn one_call_cannot_consume_and_borrow_the_same_root() {
        let module = consumed_and_borrowed_alias_module();
        for _ in 0..2 {
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                OwnershipValidator::validate(&module)
            }));
            let error = outcome
                .expect("malformed call ownership must not panic")
                .expect_err("consume/borrow aliasing must fail closed");
            assert!(matches!(
                error.downcast_ref::<LirOwnershipContractError>(),
                Some(LirOwnershipContractError::ConsumedAndBorrowedAliasInSameCall { .. })
            ));
        }
    }

    fn borrowed_call_results_module(mismatch_second_region: bool) -> LirModule {
        let mut module = LirModule::new();
        let borrowed = module.representations.builtins.borrowed_environment;
        let borrowed_parameter_abi = AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: borrowed,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Borrowed,
        };
        let borrowed_result = AbiResult {
            ty: LirType::EnvironmentRef,
            representation: borrowed,
            ownership: ResultOwnership::BorrowedFrom(BorrowSource::Parameter(0)),
        };
        let callee_abi = AbiSignature {
            params: smallvec::smallvec![borrowed_parameter_abi.clone()],
            returns: smallvec::smallvec![borrowed_result.clone(), borrowed_result],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut callee = LirFunction::new_runtime_shim(
            "return_two_borrows".into(),
            callee_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut callee);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let parameter = borrowed_parameter(
            &mut builder,
            entry,
            borrowed,
            LirType::EnvironmentRef,
            BorrowSource::Parameter(0),
            0,
        );
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec::smallvec![parameter, parameter],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let callee = module.functions.push(callee);

        let caller_abi = AbiSignature {
            params: smallvec::smallvec![borrowed_parameter_abi],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut caller = LirFunction::new_runtime_shim(
            "borrow_result_caller".into(),
            caller_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut caller);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let argument = borrowed_parameter(
            &mut builder,
            entry,
            borrowed,
            LirType::EnvironmentRef,
            BorrowSource::Parameter(0),
            0,
        );
        let results = builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: callee,
                args: smallvec::smallvec![argument],
            },
            &[borrowed, borrowed],
            &[LirType::EnvironmentRef, LirType::EnvironmentRef],
            SourceAnchor::default(),
        );
        let argument_atom = builder.function().values[argument]
            .ownership_atom
            .expand()
            .unwrap();
        let OwnershipAtomOrigin::Borrowed { region } =
            builder.function().ownership_provenance.atoms[argument_atom].origin
        else {
            unreachable!()
        };
        for (index, result) in results.iter().copied().enumerate() {
            builder.set_value_ownership(
                result,
                ValueOwnership::Borrowed {
                    source: BorrowSource::Projection,
                },
            );
            let atom = if mismatch_second_region && index == 1 {
                builder
                    .function_mut()
                    .ownership_provenance
                    .create_borrowed_atom(
                        borrowed,
                        BorrowRoot::ExternalParameter { parameter: 0 },
                        None,
                        crate::lir::provenance::BorrowOrigin::Parameter { parameter: 99 },
                    )
            } else {
                builder
                    .function_mut()
                    .ownership_provenance
                    .create_borrowed_atom_for_region(borrowed, region)
            };
            builder.function_mut().values[result].ownership_atom = Some(atom).into();
        }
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
        module.functions.push(caller);
        module
    }

    #[test]
    fn borrowed_call_results_preserve_one_source_region() {
        OwnershipValidator::validate(&borrowed_call_results_module(false)).unwrap();
        let error = OwnershipValidator::validate(&borrowed_call_results_module(true)).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::BorrowedCallResultRegionMismatch { index: 1, .. })
        ));
    }

    #[test]
    fn static_actual_authority_flows_through_borrowed_parameter_and_hidden_sources() {
        for (role, source) in [
            (AbiParameterRole::User, BorrowSource::Parameter(0)),
            (
                AbiParameterRole::HiddenEnvironment,
                BorrowSource::HiddenEnvironment,
            ),
        ] {
            let module = LirModule::new();
            let borrowed = module.representations.builtins.borrowed_environment;
            let parameter = AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                role,
                ownership: ParameterOwnership::Borrowed,
            };
            let result = AbiResult {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                ownership: ResultOwnership::BorrowedFrom(source),
            };
            let mut function = LirFunction::new_runtime_shim(
                "static_borrow_authority".into(),
                AbiSignature {
                    params: smallvec::smallvec![parameter.clone()],
                    returns: smallvec::smallvec![],
                    sum_groups: Vec::new(),
                    custody_profile: None,
                },
                SourceAnchor::default(),
            );
            let mut builder = LirFunctionBuilder::new(&mut function);
            let entry = builder.create_block();
            builder.set_entry_block(entry).unwrap();
            let actual = static_parameter(&mut builder, entry, borrowed);
            let returned = builder.append_instruction(
                entry,
                Instruction::BorrowProjection { value: actual },
                &[borrowed],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            builder.set_value_ownership(returned, ValueOwnership::Static);
            builder.set_environment_origin(returned, Some(EnvironmentOrigin::ImmortalStatic));
            let atom = builder
                .function_mut()
                .ownership_provenance
                .create_static_atom(borrowed);
            builder.function_mut().values[returned].ownership_atom = Some(atom).into();
            drop(builder);

            OwnershipValidator::validate_entry_parameter(&module, &function, 0, actual, &parameter)
                .unwrap();
            OwnershipValidator::validate_call_ownership(
                &module,
                &function,
                InstId::from_u32(0),
                &[actual],
                &[returned],
                &[parameter],
                &[result],
            )
            .unwrap();
        }
    }

    #[test]
    fn call_result_authority_rejects_static_lexical_mismatches_without_panicking() {
        for static_actual in [true, false] {
            let module = LirModule::new();
            let borrowed = module.representations.builtins.borrowed_environment;
            let parameter = AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            };
            let result = AbiResult {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                ownership: ResultOwnership::BorrowedFrom(BorrowSource::Parameter(0)),
            };
            let mut function = LirFunction::new_runtime_shim(
                "mismatched_borrow_authority".into(),
                AbiSignature {
                    params: smallvec::smallvec![parameter.clone()],
                    returns: smallvec::smallvec![],
                    sum_groups: Vec::new(),
                    custody_profile: None,
                },
                SourceAnchor::default(),
            );
            let mut builder = LirFunctionBuilder::new(&mut function);
            let entry = builder.create_block();
            builder.set_entry_block(entry).unwrap();
            let actual = if static_actual {
                static_parameter(&mut builder, entry, borrowed)
            } else {
                borrowed_parameter(
                    &mut builder,
                    entry,
                    borrowed,
                    LirType::EnvironmentRef,
                    BorrowSource::Parameter(0),
                    0,
                )
            };
            let returned = builder.append_instruction(
                entry,
                Instruction::BorrowProjection { value: actual },
                &[borrowed],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            if static_actual {
                builder.set_value_ownership(
                    returned,
                    ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                );
                let atom = builder
                    .function_mut()
                    .ownership_provenance
                    .create_borrowed_atom(
                        borrowed,
                        BorrowRoot::ImmortalStatic,
                        None,
                        crate::lir::provenance::BorrowOrigin::Parameter { parameter: 0 },
                    );
                builder.function_mut().values[returned].ownership_atom = Some(atom).into();
            } else {
                builder.set_value_ownership(returned, ValueOwnership::Static);
                builder.set_environment_origin(returned, Some(EnvironmentOrigin::ImmortalStatic));
                let atom = builder
                    .function_mut()
                    .ownership_provenance
                    .create_static_atom(borrowed);
                builder.function_mut().values[returned].ownership_atom = Some(atom).into();
            }
            drop(builder);
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                OwnershipValidator::validate_call_ownership(
                    &module,
                    &function,
                    InstId::from_u32(0),
                    &[actual],
                    &[returned],
                    &[parameter],
                    &[result],
                )
            }));
            let error = outcome
                .expect("authority mismatch must not panic")
                .expect_err("authority mismatch must fail closed");
            if static_actual {
                assert!(matches!(
                    error.downcast_ref::<LirOwnershipContractError>(),
                    Some(
                        LirOwnershipContractError::BorrowedCallResultStaticAuthorityMismatch { .. }
                    )
                ));
            } else {
                assert!(matches!(
                    error.downcast_ref::<LirOwnershipContractError>(),
                    Some(LirOwnershipContractError::CallResultOwnershipMismatch { .. })
                ));
            }
        }
    }

    #[derive(Clone, Copy)]
    enum ReturnRegionFixture {
        Exact,
        Descendant,
        Sibling,
        RootChange,
        Cycle,
    }

    fn borrowed_return_fixture(
        fixture: ReturnRegionFixture,
    ) -> (LirModule, LirFunction, BlockId, ValueId, ValueId) {
        let module = LirModule::new();
        let borrowed = module.representations.builtins.borrowed_environment;
        let mut function = LirFunction::new_runtime_shim(
            "borrowed_return_lineage".into(),
            AbiSignature {
                params: smallvec::smallvec![AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Borrowed,
                }],
                returns: smallvec::smallvec![AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed,
                    ownership: ResultOwnership::BorrowedFrom(BorrowSource::Parameter(0)),
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let source = borrowed_parameter(
            &mut builder,
            entry,
            borrowed,
            LirType::EnvironmentRef,
            BorrowSource::Parameter(0),
            0,
        );
        if matches!(fixture, ReturnRegionFixture::Exact) {
            drop(builder);
            return (module, function, entry, source, source);
        }
        let returned = builder.append_instruction(
            entry,
            Instruction::BorrowProjection { value: source },
            &[borrowed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            returned,
            ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            },
        );
        let source_atom = builder.function().values[source]
            .ownership_atom
            .expand()
            .unwrap();
        let OwnershipAtomOrigin::Borrowed {
            region: source_region,
        } = builder.function().ownership_provenance.atoms[source_atom].origin
        else {
            unreachable!()
        };
        let parent = match fixture {
            ReturnRegionFixture::Descendant => Some(source_region),
            ReturnRegionFixture::RootChange => {
                let other = builder
                    .function_mut()
                    .ownership_provenance
                    .create_borrowed_atom(
                        borrowed,
                        BorrowRoot::ExternalParameter { parameter: 1 },
                        None,
                        crate::lir::provenance::BorrowOrigin::Parameter { parameter: 1 },
                    );
                let OwnershipAtomOrigin::Borrowed { region } =
                    builder.function().ownership_provenance.atoms[other].origin
                else {
                    unreachable!()
                };
                Some(region)
            }
            ReturnRegionFixture::Sibling | ReturnRegionFixture::Cycle => None,
            ReturnRegionFixture::Exact => unreachable!(),
        };
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_borrowed_atom(
                borrowed,
                BorrowRoot::ExternalParameter { parameter: 0 },
                parent,
                crate::lir::provenance::BorrowOrigin::Parameter {
                    parameter: if matches!(
                        fixture,
                        ReturnRegionFixture::Sibling | ReturnRegionFixture::Cycle
                    ) {
                        99
                    } else {
                        0
                    },
                },
            );
        if matches!(fixture, ReturnRegionFixture::Cycle) {
            let OwnershipAtomOrigin::Borrowed { region } =
                builder.function().ownership_provenance.atoms[atom].origin
            else {
                unreachable!()
            };
            builder.function_mut().ownership_provenance.regions[region].parent =
                Some(region).into();
        }
        builder.function_mut().values[returned].ownership_atom = Some(atom).into();
        drop(builder);
        (module, function, entry, source, returned)
    }

    #[test]
    fn borrowed_returns_require_exact_or_descendant_entry_region() {
        for fixture in [ReturnRegionFixture::Exact, ReturnRegionFixture::Descendant] {
            let (module, function, block, source, returned) = borrowed_return_fixture(fixture);
            OwnershipValidator::validate_return_ownership(
                &module,
                &function,
                block,
                &[source],
                &[returned],
            )
            .unwrap();
        }
        let (module, function, block, source, returned) =
            borrowed_return_fixture(ReturnRegionFixture::Sibling);
        let error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            OwnershipValidator::validate_return_ownership(
                &module,
                &function,
                block,
                &[source],
                &[returned],
            )
        }))
        .expect("unrelated sibling region must not panic")
        .expect_err("unrelated sibling region must fail closed");
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::BorrowedReturnRegionMismatch { .. })
        ));
    }

    #[test]
    fn borrowed_return_parent_corruption_is_structured_and_panic_free() {
        for (fixture, cycle) in [
            (ReturnRegionFixture::RootChange, false),
            (ReturnRegionFixture::Cycle, true),
        ] {
            let (module, function, block, source, returned) = borrowed_return_fixture(fixture);
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                OwnershipValidator::validate_return_ownership(
                    &module,
                    &function,
                    block,
                    &[source],
                    &[returned],
                )
            }));
            let error = outcome
                .expect("malformed borrow ancestry must not panic")
                .expect_err("malformed borrow ancestry must fail closed");
            if cycle {
                assert!(matches!(
                    error.downcast_ref::<LirOwnershipContractError>(),
                    Some(LirOwnershipContractError::BorrowRegionParentCycle { .. })
                ));
            } else {
                assert!(matches!(
                    error.downcast_ref::<LirOwnershipContractError>(),
                    Some(LirOwnershipContractError::BorrowRegionParentChangesRoot { .. })
                ));
            }
        }
    }

    fn produced_result_fixture(
        shared_bundle: bool,
    ) -> (LirFunction, BlockId, [(usize, ValueId, OwnershipAtomId); 2]) {
        let module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let mut function = LirFunction::new_runtime_shim(
            "produced_result_bundle".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let first = builder.append_instruction(
            block,
            Instruction::FunctionRef {
                function: LirFunctionId::from_u32(0),
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        let second = builder.append_instruction(
            block,
            Instruction::FunctionRef {
                function: LirFunctionId::from_u32(0),
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(managed, OwnershipAtomSource::CallResult);
        for value in [first, second] {
            builder.set_value_ownership(
                value,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::CallResult,
                },
            );
            builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
            builder.function_mut().values[value].ownership_atom = Some(atom).into();
        }
        if shared_bundle {
            builder.function_mut().ownership_provenance.record_bundle(
                smallvec::smallvec![first, second],
                managed,
                Some(atom),
            );
        } else {
            for value in [first, second] {
                builder.function_mut().ownership_provenance.record_bundle(
                    smallvec::smallvec![value],
                    managed,
                    Some(atom),
                );
            }
        }
        drop(builder);
        (function, block, [(0, first, atom), (1, second, atom)])
    }

    #[test]
    fn produced_result_atom_sharing_requires_one_authoritative_bundle() {
        let (function, block, results) = produced_result_fixture(true);
        validate_produced_call_result_uniqueness(&function, InstId::from_u32(0), &results).unwrap();
        validate_produced_return_uniqueness(&function, block, &results).unwrap();

        let (function, block, results) = produced_result_fixture(false);
        let call_error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_produced_call_result_uniqueness(&function, InstId::from_u32(0), &results)
        }))
        .expect("duplicate produced call ownership must not panic")
        .expect_err("duplicate produced call ownership must fail closed");
        assert!(matches!(
            call_error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::ProducedCallResultsShareOwnership { .. })
        ));
        let return_error = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_produced_return_uniqueness(&function, block, &results)
        }))
        .expect("duplicate produced return ownership must not panic")
        .expect_err("duplicate produced return ownership must fail closed");
        assert!(matches!(
            return_error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::ProducedReturnValuesShareOwnership { .. })
        ));

        let (mut function, _, results) = produced_result_fixture(true);
        function.ownership_provenance.bundles = cranelift_entity::PrimaryMap::new();
        let missing = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            require_authoritative_produced_bundle(&function, results[0].1, results[0].2)
        }))
        .expect("missing produced bundle must not panic")
        .expect_err("missing produced bundle must fail closed");
        assert!(matches!(
            missing.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::ProducedResultBundleMissing { .. })
        ));
    }

    #[test]
    fn ownership_helpers_reject_short_positional_vectors() {
        let module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let parameter = AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: managed,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Consumed,
        };
        let mut function = LirFunction::new_runtime_shim(
            "helper_arity".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    ownership: ResultOwnership::Produced,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        builder.append_block_parameter(
            block,
            managed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        drop(builder);

        let edge = SemanticOwnershipEdge {
            id: CfgEdgeId {
                source: block,
                successor_ordinal: 0,
            },
            physical_target: block,
            source_arguments: Vec::new(),
            destination: block,
            destination_arguments: Vec::new(),
            trampoline: None,
        };
        for outcome in [
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                consume_call_arguments(
                    &function,
                    &[],
                    &[parameter.clone()],
                    &mut HashSet::new(),
                    &mut HashSet::new(),
                )
            })),
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                transfer_semantic_ownership_edge(
                    &module,
                    &function,
                    &edge,
                    &CfgOwnershipFrame::default(),
                )
                .map(|_| ())
            })),
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                entry_ownership_frame(&function, block).map(|_| ())
            })),
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                OwnershipValidator::validate_return_ownership(&module, &function, block, &[], &[])
            })),
        ] {
            let error = outcome
                .expect("ownership helper arity mismatch must not panic")
                .expect_err("ownership helper arity mismatch must fail closed");
            assert!(matches!(
                error.downcast_ref::<LirOwnershipContractError>(),
                Some(
                    LirOwnershipContractError::OwnershipHelperArityInvariant { .. }
                        | LirOwnershipContractError::EntryOwnershipArityInvariant { .. }
                        | LirOwnershipContractError::ReturnOwnershipArityInvariant { .. }
                )
            ));
        }
    }

    #[test]
    fn duplicate_consumed_entry_roots_use_a_dedicated_diagnostic() {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let parameter = AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: managed,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Consumed,
        };
        let mut function = LirFunction::new_runtime_shim(
            "duplicate_entry_roots".into(),
            AbiSignature {
                params: smallvec::smallvec![parameter.clone(), parameter],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let first = owned_parameter(&mut builder, entry, managed);
        let second = builder.append_block_parameter(
            entry,
            managed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            second,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(1),
            },
        );
        builder.set_environment_origin(second, Some(EnvironmentOrigin::RcHeap));
        builder.function_mut().values[second].ownership_atom =
            builder.function().values[first].ownership_atom;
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
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            OwnershipValidator::validate(&module)
        }));
        let error = outcome
            .expect("duplicate entry ownership roots must not panic")
            .expect_err("duplicate entry ownership roots must fail closed");
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::ConsumedEntryParametersAliased { .. })
        ));
    }

    #[test]
    fn contradictory_static_parameter_metadata_fails_with_typed_error() {
        let mut module = LirModule::new();
        let representation = module.representations.builtins.static_environment;
        let abi = AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            }],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut function = LirFunction::new_runtime_shim(
            "contradictory_static".into(),
            abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let value = builder.append_block_parameter(
            entry,
            representation,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(value, ValueOwnership::Static);
        builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_static_atom(representation);
        builder.function_mut().values[value].ownership_atom = Some(atom).into();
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
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::StaticMetadataMismatch { .. })
        ));
    }

    #[test]
    fn cfg_entry_does_not_make_declared_local_atoms_live() {
        let mut function = LirFunction::new_runtime_shim(
            "local_atom_entry".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let entry = function.blocks.push(crate::lir::function::LirBlock::new());
        function.entry_block = Some(entry);
        let declared = function.ownership_provenance.create_owned_atom(
            crate::compiler::lowering_plan::RepresentationId::from_u32(0),
            OwnershipAtomSource::Retain,
        );

        let frame = entry_ownership_frame(&function, entry).unwrap();

        assert!(!frame.live_owned.contains(&declared));
        assert!(frame.acquisition_order.is_empty());
    }

    #[test]
    fn canonical_frame_renames_in_place_and_preserves_acquisition_order() {
        let instruction = InstId::from_u32(0);
        let edge = CfgEdgeId {
            source: BlockId::from_u32(0),
            successor_ordinal: 0,
        };
        let first = OwnershipAtomId::from_u32(1);
        let second = OwnershipAtomId::from_u32(2);
        let renamed = OwnershipAtomId::from_u32(3);
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(instruction, first).unwrap();
        frame.acquire(instruction, second).unwrap();

        frame.rename(edge, first, renamed).unwrap();

        assert_eq!(frame.owned_acquisition_order(), vec![renamed, second]);
        assert_eq!(frame.live_owned, HashSet::from([renamed, second]));
    }

    #[test]
    fn canonical_frame_rejects_double_acquisition_and_consumption() {
        let instruction = InstId::from_u32(0);
        let atom = OwnershipAtomId::from_u32(1);
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(instruction, atom).unwrap();
        let acquired = frame.acquire(instruction, atom).unwrap_err();
        assert!(matches!(
            acquired.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnedAtomAcquiredTwice { .. })
        ));
        frame.consume(instruction, atom).unwrap();
        let consumed = frame.consume(instruction, atom).unwrap_err();
        assert!(matches!(
            consumed.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnedAtomConsumedTwice { .. })
        ));
    }

    #[test]
    fn heterogeneous_cleanup_actions_follow_exact_reverse_acquisition_order() {
        let instruction = InstId::from_u32(0);
        let owner = OwnershipAtomId::from_u32(1);
        let stack_environment = StackEnvironmentSlot::from_u32(2);
        let stack_dictionary = StackDictionarySlot::from_u32(3);
        let dictionary_cleanup = DictionaryCleanupPlanId::from_u32(4);
        let mut frame = CfgOwnershipFrame::default();

        frame.acquire(instruction, owner).unwrap();
        frame
            .acquire_obligation(
                instruction,
                CleanupObligation::StackEnvironmentLifetime(stack_environment),
            )
            .unwrap();
        frame
            .acquire_obligation(
                instruction,
                CleanupObligation::StackDictionaryLifetime(stack_dictionary),
            )
            .unwrap();
        frame
            .acquire_obligation(
                instruction,
                CleanupObligation::StackDictionaryContents {
                    slot: stack_dictionary,
                    cleanup: dictionary_cleanup,
                },
            )
            .unwrap();

        assert_eq!(
            frame.cleanup_actions(),
            vec![
                CleanupAction::DestroyStackDictionary {
                    slot: stack_dictionary,
                    cleanup: dictionary_cleanup,
                },
                CleanupAction::EndStackDictionaryLifetime(stack_dictionary),
                CleanupAction::EndStackLifetime(stack_environment),
                CleanupAction::ReleaseAtom(owner),
            ]
        );
    }

    #[test]
    fn cleanup_replacement_is_atomic_and_preserves_position() {
        let instruction = InstId::from_u32(0);
        let first = OwnershipAtomId::from_u32(1);
        let parent = OwnershipAtomId::from_u32(2);
        let last = OwnershipAtomId::from_u32(3);
        let left_child = OwnershipAtomId::from_u32(4);
        let right_child = OwnershipAtomId::from_u32(5);
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(instruction, first).unwrap();
        frame.acquire(instruction, parent).unwrap();
        frame.acquire(instruction, last).unwrap();

        replace_cleanup_obligations(
            instruction,
            &mut frame,
            &[CleanupObligation::OwnedAtom(parent)],
            &[
                CleanupObligation::OwnedAtom(left_child),
                CleanupObligation::OwnedAtom(right_child),
            ],
        )
        .unwrap();

        assert_eq!(
            frame.owned_acquisition_order(),
            vec![first, left_child, right_child, last]
        );
        assert_eq!(
            frame.cleanup_actions(),
            vec![
                CleanupAction::ReleaseAtom(last),
                CleanupAction::ReleaseAtom(right_child),
                CleanupAction::ReleaseAtom(left_child),
                CleanupAction::ReleaseAtom(first),
            ]
        );
        assert!(!frame.live_owned.contains(&parent));
    }

    #[test]
    fn failed_cleanup_replacement_leaves_the_input_frame_unchanged() {
        let instruction = InstId::from_u32(0);
        let owner = OwnershipAtomId::from_u32(1);
        let missing = OwnershipAtomId::from_u32(2);
        let replacement = OwnershipAtomId::from_u32(3);
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(instruction, owner).unwrap();
        let before = frame.clone();

        let error = replace_cleanup_obligations(
            instruction,
            &mut frame,
            &[CleanupObligation::OwnedAtom(missing)],
            &[CleanupObligation::OwnedAtom(replacement)],
        )
        .unwrap_err();

        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::CleanupObligationUnavailable { .. })
        ));
        assert_eq!(frame, before);
    }

    #[test]
    fn equal_owned_frames_with_different_resource_order_fail_the_join() {
        let block = BlockId::from_u32(1);
        let first_edge = CfgEdgeId {
            source: BlockId::from_u32(2),
            successor_ordinal: 0,
        };
        let second_edge = CfgEdgeId {
            source: BlockId::from_u32(3),
            successor_ordinal: 0,
        };
        let atom = OwnershipAtomId::from_u32(1);
        let first_slot = StackEnvironmentSlot::from_u32(2);
        let second_slot = StackEnvironmentSlot::from_u32(3);
        let mut entries = cranelift_entity::SecondaryMap::new();
        entries[block] = Some(BlockOwnershipEntry {
            frame: CfgOwnershipFrame {
                live_owned: HashSet::from([atom]),
                acquisition_order: vec![
                    CleanupObligation::OwnedAtom(atom),
                    CleanupObligation::StackEnvironmentLifetime(first_slot),
                    CleanupObligation::StackEnvironmentLifetime(second_slot),
                ],
                active_stack_roots: HashSet::new(),
            },
            first_edge: Some(first_edge),
        });
        let incoming = CfgOwnershipFrame {
            live_owned: HashSet::from([atom]),
            acquisition_order: vec![
                CleanupObligation::OwnedAtom(atom),
                CleanupObligation::StackEnvironmentLifetime(second_slot),
                CleanupObligation::StackEnvironmentLifetime(first_slot),
            ],
            active_stack_roots: HashSet::new(),
        };

        let error = merge_canonical_entry(
            BlockId::from_u32(0),
            block,
            second_edge,
            incoming,
            &mut entries,
            &mut VecDeque::new(),
        )
        .unwrap_err();

        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::CleanupFrameMismatchAtBlock { .. })
        ));
    }

    #[test]
    fn return_rejects_a_live_raw_dictionary_cleanup() {
        let function = LirFunction::new_runtime_shim(
            "raw_dictionary_return".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let block = BlockId::from_u32(0);
        let allocation = InstId::from_u32(1);
        let cleanup = DictionaryCleanupPlanId::from_u32(2);
        let frame = CfgOwnershipFrame {
            live_owned: HashSet::new(),
            acquisition_order: vec![CleanupObligation::RawHeapDictionary {
                allocation,
                cleanup,
            }],
            active_stack_roots: HashSet::new(),
        };

        let error = discharge_returned_ownership(&function, block, &[], &frame).unwrap_err();

        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::ReturnLeavesCleanupObligations { actions, .. })
                if actions == &vec![CleanupAction::DestroyRawDictionary {
                    allocation,
                    cleanup,
                }]
        ));
    }

    #[test]
    fn cleanup_plan_references_fail_closed_without_panicking() {
        let mut function = LirFunction::new_runtime_shim(
            "missing_cleanup_plan".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let block = function.blocks.push(crate::lir::function::LirBlock::new());
        let missing = CleanupPlanId::from_u32(17);
        function.blocks[block].origin = BlockOrigin::CleanupPad { plan: missing };

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            validate_referenced_cleanup_plans(&function)
        }));
        let error = outcome
            .expect("missing cleanup-plan reference must not panic")
            .expect_err("missing cleanup-plan reference must fail closed");
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::MissingCleanupPlan { plan }) if *plan == missing
        ));
    }

    #[test]
    fn referenced_duplicate_cleanup_vectors_fail_closed() {
        let mut function = LirFunction::new_runtime_shim(
            "duplicate_cleanup_plans".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let atom = function.ownership_provenance.create_owned_atom(
            crate::compiler::lowering_plan::RepresentationId::from_u32(0),
            OwnershipAtomSource::Retain,
        );
        let actions = smallvec::smallvec![CleanupAction::ReleaseAtom(atom)];
        let first = function.ownership_provenance.cleanup_plans.entries.push(
            crate::lir::provenance::CleanupPlan {
                actions: actions.clone(),
            },
        );
        let second = function
            .ownership_provenance
            .cleanup_plans
            .entries
            .push(crate::lir::provenance::CleanupPlan { actions });
        let first_block = function.blocks.push(crate::lir::function::LirBlock::new());
        let second_block = function.blocks.push(crate::lir::function::LirBlock::new());
        function.blocks[first_block].origin = BlockOrigin::CleanupPad { plan: first };
        function.blocks[second_block].origin = BlockOrigin::CleanupPad { plan: second };

        let error = validate_referenced_cleanup_plans(&function).unwrap_err();

        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::DuplicateCleanupPlan { .. })
        ));
    }

    #[test]
    fn equal_atom_sets_in_different_orders_fail_the_join() {
        let block = BlockId::from_u32(1);
        let first_edge = CfgEdgeId {
            source: BlockId::from_u32(2),
            successor_ordinal: 0,
        };
        let second_edge = CfgEdgeId {
            source: BlockId::from_u32(3),
            successor_ordinal: 0,
        };
        let first = OwnershipAtomId::from_u32(1);
        let second = OwnershipAtomId::from_u32(2);
        let mut entries = cranelift_entity::SecondaryMap::new();
        entries[block] = Some(BlockOwnershipEntry {
            frame: CfgOwnershipFrame {
                live_owned: HashSet::from([first, second]),
                acquisition_order: vec![
                    CleanupObligation::OwnedAtom(first),
                    CleanupObligation::OwnedAtom(second),
                ],
                active_stack_roots: HashSet::new(),
            },
            first_edge: Some(first_edge),
        });
        let incoming = CfgOwnershipFrame {
            live_owned: HashSet::from([first, second]),
            acquisition_order: vec![
                CleanupObligation::OwnedAtom(second),
                CleanupObligation::OwnedAtom(first),
            ],
            active_stack_roots: HashSet::new(),
        };

        let error = merge_canonical_entry(
            BlockId::from_u32(0),
            block,
            second_edge,
            incoming,
            &mut entries,
            &mut VecDeque::new(),
        )
        .unwrap_err();

        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnershipAcquisitionOrderMismatch { .. })
        ));
    }

    #[test]
    fn failed_instruction_transition_does_not_mutate_its_input_frame() {
        let module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let mut function = LirFunction::new_runtime_shim(
            "transactional_transition".into(),
            AbiSignature {
                params: smallvec::smallvec![AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed,
                }],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let value = owned_parameter(&mut builder, block, managed);
        builder.append_instruction(
            block,
            Instruction::Release { value },
            &[],
            &[],
            SourceAnchor::default(),
        );
        drop(builder);
        let instruction = function.blocks[block].instructions[0];
        let input = CfgOwnershipFrame::default();
        let before = input.clone();

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            apply_instruction_ownership(&module, &function, block, instruction, &input)
        }));

        let error = outcome
            .expect("malformed ownership transition must not panic")
            .expect_err("release without entry authority must fail closed");
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::OwnedAtomUnavailableAtUse { .. })
        ));
        assert_eq!(input, before);
    }

    #[test]
    fn failure_atomicity_is_explicit_for_current_fallible_instructions() {
        let value = ValueId::from_u32(0);
        let cleanup = DictionaryCleanupPlanId::from_u32(0);
        let plan = ClosurePlanId::from_u32(0);
        let callee = LirFunctionId::from_u32(0);
        let signature = crate::lir::ids::AbiSignatureId::from_u32(0);

        assert_eq!(
            instruction_failure_atomicity(&Instruction::IDivChecked {
                lhs: value,
                rhs: value,
            }),
            FailureAtomicity::BeforeEffects
        );
        assert_eq!(
            instruction_failure_atomicity(&Instruction::IModChecked {
                lhs: value,
                rhs: value,
            }),
            FailureAtomicity::BeforeEffects
        );
        for instruction in [
            Instruction::IAddChecked {
                lhs: value,
                rhs: value,
            },
            Instruction::ISubChecked {
                lhs: value,
                rhs: value,
            },
            Instruction::IMulChecked {
                lhs: value,
                rhs: value,
            },
            Instruction::INegChecked { value },
            Instruction::IShiftLeftChecked {
                value,
                count: value,
            },
            Instruction::IShiftRightChecked {
                value,
                count: value,
            },
        ] {
            assert_eq!(
                instruction_failure_atomicity(&instruction),
                FailureAtomicity::BeforeEffects
            );
        }
        for instruction in [
            Instruction::IAddWrapping {
                lhs: value,
                rhs: value,
            },
            Instruction::IAddSaturating {
                lhs: value,
                rhs: value,
            },
            Instruction::INegWrapping { value },
            Instruction::INegSaturating { value },
        ] {
            assert_eq!(
                instruction_failure_atomicity(&instruction),
                FailureAtomicity::Infallible
            );
        }
        assert_eq!(
            instruction_failure_atomicity(&Instruction::AllocateHeapDictionary {
                schema: crate::pcg::ids::DictionarySchemaId::from_u32(0),
                cleanup,
            }),
            FailureAtomicity::BeforeEffects
        );
        assert_eq!(
            instruction_failure_atomicity(&Instruction::MakeEnvironment {
                plan,
                captures: smallvec::smallvec![],
            }),
            FailureAtomicity::BeforeEffects
        );
        assert_eq!(
            instruction_failure_atomicity(&Instruction::CallStatic {
                function: callee,
                args: smallvec::smallvec![],
            }),
            FailureAtomicity::AfterConsumedCallArguments
        );
        assert_eq!(
            instruction_failure_atomicity(&Instruction::CallIndirect {
                callee: value,
                signature,
                arguments: smallvec::smallvec![],
            }),
            FailureAtomicity::AfterConsumedCallArguments
        );
        assert_eq!(
            instruction_failure_atomicity(&Instruction::IAddWrapping {
                lhs: value,
                rhs: value,
            }),
            FailureAtomicity::Infallible
        );
    }

    #[test]
    fn before_effects_failure_preserves_the_exact_pre_instruction_frame() {
        let mut function = LirFunction::new_runtime_shim(
            "before_effects".into(),
            empty_signature(smallvec::smallvec![]),
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        let trivial = builder.append_instruction(
            block,
            Instruction::IConst { value: 1 },
            &[crate::compiler::lowering_plan::RepresentationId::from_u32(
                0,
            )],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder.append_instruction(
            block,
            Instruction::IDivChecked {
                lhs: trivial,
                rhs: trivial,
            },
            &[crate::compiler::lowering_plan::RepresentationId::from_u32(
                0,
            )],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        drop(builder);
        let instruction = function.blocks[block].instructions[1];
        let owner = OwnershipAtomId::from_u32(4);
        let raw_allocation = InstId::from_u32(7);
        let raw_cleanup = DictionaryCleanupPlanId::from_u32(8);
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(InstId::from_u32(3), owner).unwrap();
        frame
            .acquire_obligation(
                InstId::from_u32(3),
                CleanupObligation::RawHeapDictionary {
                    allocation: raw_allocation,
                    cleanup: raw_cleanup,
                },
            )
            .unwrap();
        let before = frame.clone();

        let site =
            derive_failure_cleanup_site(&LirModule::new(), &function, block, instruction, &frame)
                .unwrap()
                .unwrap();

        assert_eq!(frame, before);
        assert_eq!(
            site.actions(),
            &[
                CleanupAction::DestroyRawDictionary {
                    allocation: raw_allocation,
                    cleanup: raw_cleanup,
                },
                CleanupAction::ReleaseAtom(owner),
            ]
        );
        assert_eq!(site.cleanup_plan(), None);
    }

    #[test]
    fn failed_call_snapshot_excludes_consumed_arguments_and_unproduced_results() {
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let callee = module.functions.push(LirFunction::new_runtime_shim(
            "callee".into(),
            empty_signature(smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: managed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed,
            }]),
            SourceAnchor::default(),
        ));
        let mut function = LirFunction::new_runtime_shim(
            "caller".into(),
            empty_signature(smallvec::smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: managed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed,
            }]),
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let argument = owned_parameter(&mut builder, block, managed);
        builder.append_instruction(
            block,
            Instruction::CallStatic {
                function: callee,
                args: smallvec::smallvec![argument],
            },
            &[],
            &[],
            SourceAnchor::default(),
        );
        drop(builder);
        let instruction = function.blocks[block].instructions[0];
        let frame = entry_ownership_frame(&function, block).unwrap();
        let before = frame.clone();

        let site = derive_failure_cleanup_site(&module, &function, block, instruction, &frame)
            .unwrap()
            .unwrap();

        assert_eq!(frame, before, "failure derivation must be transactional");
        assert!(site.actions().is_empty());
        assert_eq!(
            site.atomicity(),
            FailureAtomicity::AfterConsumedCallArguments
        );
        assert_eq!(site.site(), FailureSite::Instruction { block, instruction });
    }

    #[test]
    fn foundation_call_failure_frames_distinguish_entry_and_produced_results() {
        // A physical failure-frame discriminator, not semantic UL authority.
        let mut module = LirModule::new();
        let managed = module.representations.builtins.managed_environment;
        let machine_integer = module.representations.builtins.machine_i64;
        let parameter = AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: managed,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Consumed,
        };
        let callee = module.functions.push(LirFunction::new_runtime_shim(
            "produces_owned_result".into(),
            AbiSignature {
                params: smallvec::smallvec![parameter.clone()],
                returns: smallvec::smallvec![AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    ownership: ResultOwnership::Produced,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        ));
        let mut function = LirFunction::new_runtime_shim(
            "caller_with_surviving_owner".into(),
            empty_signature(smallvec::smallvec![parameter.clone(), parameter]),
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let argument = owned_parameter(&mut builder, block, managed);
        let survivor = builder.append_block_parameter(
            block,
            managed,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            survivor,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(1),
            },
        );
        builder.set_environment_origin(survivor, Some(EnvironmentOrigin::RcHeap));
        let survivor_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(managed, OwnershipAtomSource::Parameter(1));
        builder.function_mut().values[survivor].ownership_atom = Some(survivor_atom).into();
        let trivial = builder.append_instruction(
            block,
            Instruction::IConst { value: 1 },
            &[machine_integer],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder.append_instruction(
            block,
            Instruction::IDivChecked {
                lhs: trivial,
                rhs: trivial,
            },
            &[machine_integer],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        let result = builder.append_instruction(
            block,
            Instruction::CallStatic {
                function: callee,
                args: smallvec::smallvec![argument],
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            result,
            ValueOwnership::Owned {
                origin: OwnedOrigin::CallResult,
            },
        );
        builder.set_environment_origin(result, Some(EnvironmentOrigin::RcHeap));
        let result_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(managed, OwnershipAtomSource::CallResult);
        builder.function_mut().values[result].ownership_atom = Some(result_atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![result],
            managed,
            Some(result_atom),
        );
        drop(builder);
        let before_entry = function.blocks[block].instructions[1];
        let call = function.blocks[block].instructions[2];
        let argument_atom = function.values[argument].ownership_atom.expand().unwrap();
        let frame = entry_ownership_frame(&function, block).unwrap();
        let unchanged = frame.clone();
        let abi = &module.functions[callee].abi_signature;
        OwnershipValidator::validate_call_ownership(
            &module,
            &function,
            call,
            &[argument],
            &[result],
            &abi.params,
            &abi.returns,
        )
        .unwrap();

        let pre_entry =
            derive_failure_cleanup_site(&module, &function, block, before_entry, &frame)
                .unwrap()
                .unwrap();
        assert_eq!(pre_entry.atomicity(), FailureAtomicity::BeforeEffects);
        assert_eq!(
            pre_entry.actions(),
            &[
                CleanupAction::ReleaseAtom(survivor_atom),
                CleanupAction::ReleaseAtom(argument_atom),
            ]
        );
        let post_entry = derive_failure_cleanup_site(&module, &function, block, call, &frame)
            .unwrap()
            .unwrap();
        assert_eq!(
            post_entry.atomicity(),
            FailureAtomicity::AfterConsumedCallArguments
        );
        assert_eq!(
            post_entry.actions(),
            &[CleanupAction::ReleaseAtom(survivor_atom)]
        );
        assert_eq!(
            post_entry.site(),
            FailureSite::Instruction {
                block,
                instruction: call
            }
        );

        // The same call's success really acquires its nonzero managed result.
        // Thus failure's omission cannot pass because the fixture has no result.
        let success = apply_instruction_ownership(&module, &function, block, call, &frame).unwrap();
        assert_eq!(
            success.cleanup_actions(),
            vec![
                CleanupAction::ReleaseAtom(result_atom),
                CleanupAction::ReleaseAtom(survivor_atom),
            ]
        );
        assert_eq!(
            frame, unchanged,
            "sibling derivations changed caller authority"
        );
    }

    #[test]
    fn exceptional_terminal_policies_distinguish_recoverable_and_process_fatal() {
        let block = BlockId::from_u32(3);
        let owner = OwnershipAtomId::from_u32(4);
        let mut frame = CfgOwnershipFrame::default();
        frame.acquire(InstId::from_u32(1), owner).unwrap();

        for operation in [Terminator::Trap { code: 17 }, Terminator::Unreachable] {
            let terminal = exceptional_terminal(block, &operation, &frame).unwrap();
            assert_eq!(
                terminal.policy(),
                ExceptionalTerminalPolicy::RecoverableStatus
            );
            assert_eq!(terminal.actions(), &[CleanupAction::ReleaseAtom(owner)]);
        }

        let trap = exceptional_terminal(block, &Terminator::Trap { code: 17 }, &frame).unwrap();
        assert_eq!(trap.terminal(), ExceptionalTerminalKind::Trap { code: 17 });

        let fatal = exceptional_terminal(
            block,
            &Terminator::AbortInvalidSumTag {
                layout: crate::lir::ids::MaterializedSumLayoutId::from_u32(0),
                observed_tag: ValueId::from_u32(0),
            },
            &frame,
        )
        .unwrap();
        assert_eq!(fatal.policy(), ExceptionalTerminalPolicy::ProcessFatal);
        assert!(matches!(
            fatal.terminal(),
            ExceptionalTerminalKind::AbortInvalidSumTag { .. }
        ));
        assert!(fatal.actions().is_empty());
        assert_eq!(fatal.cleanup_plan(), None);
    }

    #[test]
    fn failure_report_rejects_duplicate_and_infallible_sites() {
        let mut function = LirFunction::new_runtime_shim(
            "report_shape".into(),
            empty_signature(smallvec::smallvec![]),
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.append_instruction(
            block,
            Instruction::IConst { value: 0 },
            &[crate::compiler::lowering_plan::RepresentationId::from_u32(
                0,
            )],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        drop(builder);
        let instruction = function.blocks[block].instructions[0];
        let site = ValidatedFailureCleanupSite {
            site: FailureSite::Instruction { block, instruction },
            atomicity: FailureAtomicity::BeforeEffects,
            cleanup_plan: None,
            actions: Vec::new(),
        };
        let error = push_failure_site(
            &function,
            &mut FunctionOwnershipValidationReport::new(LirFunctionId::from_u32(0)),
            site,
        )
        .unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::InfallibleInstructionHasFailureSite { .. })
        ));

        function.instructions[instruction].operation = Instruction::IDivChecked {
            lhs: ValueId::from_u32(0),
            rhs: ValueId::from_u32(0),
        };
        let site = ValidatedFailureCleanupSite {
            site: FailureSite::Instruction { block, instruction },
            atomicity: FailureAtomicity::BeforeEffects,
            cleanup_plan: None,
            actions: Vec::new(),
        };
        let mut report = FunctionOwnershipValidationReport::new(LirFunctionId::from_u32(0));
        push_failure_site(&function, &mut report, site.clone()).unwrap();
        let error = push_failure_site(&function, &mut report, site).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::DuplicateFailureSite { .. })
        ));
    }

    #[test]
    fn fatal_terminal_cannot_carry_recoverable_cleanup_authority() {
        let block = BlockId::from_u32(2);
        let error = push_exceptional_terminal(
            &mut FunctionOwnershipValidationReport::new(LirFunctionId::from_u32(0)),
            ValidatedExceptionalTerminal {
                site: FailureSite::Terminator { block },
                terminal: ExceptionalTerminalKind::AbortInvalidSumTag {
                    layout: crate::lir::ids::MaterializedSumLayoutId::from_u32(0),
                    observed_tag: ValueId::from_u32(0),
                },
                policy: ExceptionalTerminalPolicy::ProcessFatal,
                cleanup_plan: None,
                actions: vec![CleanupAction::ReleaseAtom(OwnershipAtomId::from_u32(1))],
            },
        )
        .unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirOwnershipContractError>(),
            Some(LirOwnershipContractError::FatalTerminalHasRecoverableCleanup { .. })
        ));
    }

    #[test]
    fn validate_with_report_returns_exact_function_local_failure_authority() {
        let mut module = LirModule::new();
        let machine_i64 = module.representations.builtins.machine_i64;
        let mut function = LirFunction::new_runtime_shim(
            "reported_failure".into(),
            empty_signature(smallvec::smallvec![]),
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let value = builder.append_instruction(
            block,
            Instruction::IConst { value: 1 },
            &[machine_i64],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder.append_instruction(
            block,
            Instruction::IDivChecked {
                lhs: value,
                rhs: value,
            },
            &[machine_i64],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        builder
            .terminate(block, Terminator::Trap { code: 9 }, SourceAnchor::default())
            .unwrap();
        drop(builder);
        let division = function.blocks[block].instructions[1];
        let function_id = module.functions.push(function);

        let report = OwnershipValidator::validate_with_report(&module).unwrap();
        let function_report = report.function(function_id).unwrap();

        assert_eq!(function_report.failure_sites().len(), 1);
        assert_eq!(
            function_report.failure_sites()[0].site(),
            FailureSite::Instruction {
                block,
                instruction: division,
            }
        );
        assert_eq!(function_report.exceptional_terminals().len(), 1);
        assert_eq!(
            function_report.exceptional_terminals()[0].terminal(),
            ExceptionalTerminalKind::Trap { code: 9 }
        );
    }

    #[test]
    fn report_consistency_rejects_missing_extra_and_mismatched_function_identity() {
        let mut module = LirModule::new();
        let function = LirFunction::new_runtime_shim(
            "report_consistency".into(),
            empty_signature(smallvec::smallvec![]),
            SourceAnchor::default(),
        );
        let function_id = module.functions.push(function);

        let missing = OwnershipValidationReport {
            functions: cranelift_entity::SecondaryMap::new(),
        };
        let error = missing.validate_module_consistency(&module).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<OwnershipReportConsistencyError>(),
            Some(OwnershipReportConsistencyError::MissingFunctionReport { function })
                if *function == function_id
        ));

        let extra_id = LirFunctionId::from_u32(function_id.as_u32() + 1);
        let mut extra_functions = cranelift_entity::SecondaryMap::new();
        extra_functions[function_id] = Some(FunctionOwnershipValidationReport::new(function_id));
        extra_functions[extra_id] = Some(FunctionOwnershipValidationReport::new(extra_id));
        let extra = OwnershipValidationReport {
            functions: extra_functions,
        };
        let error = extra.validate_module_consistency(&module).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<OwnershipReportConsistencyError>(),
            Some(OwnershipReportConsistencyError::UnexpectedFunctionReport { function })
                if *function == extra_id
        ));

        let mut mismatched_functions = cranelift_entity::SecondaryMap::new();
        mismatched_functions[function_id] = Some(FunctionOwnershipValidationReport::new(extra_id));
        let mismatched = OwnershipValidationReport {
            functions: mismatched_functions,
        };
        let error = mismatched.validate_module_consistency(&module).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<OwnershipReportConsistencyError>(),
            Some(OwnershipReportConsistencyError::FunctionReportIdentityMismatch {
                key,
                actual
            }) if *key == function_id && *actual == extra_id
        ));
    }

    #[test]
    fn canonical_cfg_does_not_initialize_from_the_global_provenance_frame() {
        let source = include_str!("ownership_validator.rs");
        let implementation = source
            .split("#[cfg(test)]")
            .next()
            .expect("ownership validator must contain its test boundary");
        let forbidden = ["OwnershipFrame", "::", "from_provenance"].concat();
        assert!(!implementation.contains(&forbidden));
    }
}

#[cfg(test)]
mod detached_task_validation_guard {
    const PRODUCTION_PIN:u64=0xac30c1d3329034bf;
    const MIRROR_PIN:u64=0x1184028a69ed4417;
    const NAMES:[&str;4]=["loan_parameters","lending_call","validate_instruction","validate_function"];
    fn fnv(bytes:&[u8])->u64 {bytes.iter().fold(0xcbf29ce484222325,|h,b|(h^u64::from(*b)).wrapping_mul(0x100000001b3))}
    fn tokens(text:&str)->Result<Vec<String>,&'static str> {
        let b=text.as_bytes();let mut i=0;let mut out=Vec::new();
        while i<b.len() {
            if b[i].is_ascii_whitespace() {i+=1;continue;}
            if b[i..].starts_with(b"//") {while i<b.len() && b[i]!=b'\n' {i+=1;}continue;}
            if b[i..].starts_with(b"/*") {
                let mut depth=1;i+=2;
                while i<b.len() && depth>0 {
                    if b[i..].starts_with(b"/*") {depth+=1;i+=2;}
                    else if b[i..].starts_with(b"*/") {depth-=1;i+=2;} else {i+=1;}
                }
                if depth!=0 {return Err("unterminated comment");}continue;
            }
            let start=i;
            if b[i]==b'"' || (b[i]==b'\'' && (b.get(i+2)==Some(&b'\'') || b.get(i+1)==Some(&b'\\'))) {
                let quote=b[i];i+=1;let mut closed=false;
                while i<b.len() {
                    if b[i]==b'\\' {i+=2;continue;}
                    if b[i]==quote {i+=1;closed=true;break;}i+=1;
                }
                if !closed {return Err("unterminated literal");}
            } else if b[i].is_ascii_alphanumeric() || b[i]==b'_' || b[i]==b'\'' {
                i+=1;while i<b.len() && (b[i].is_ascii_alphanumeric() || b[i]==b'_') {i+=1;}
            } else {i+=1;}
            out.push(text.get(start..i).ok_or("non-ASCII token boundary")?.to_owned());
        }
        Ok(out)
    }
    fn close(t:&[String],open:usize)->Result<usize,&'static str> {
        if t.get(open).map(String::as_str)!=Some("{") {return Err("missing opening brace");}
        let mut depth=0;
        for (i,word) in t.iter().enumerate().skip(open) {
            if word=="{" {depth+=1;}if word=="}" {depth-=1;if depth==0 {return Ok(i);}}
        }
        Err("truncated span")
    }
    fn span(t:&[String],name:&str)->Result<Vec<String>,&'static str> {
        let hits=t.windows(3).enumerate().filter(|(_,w)|w[0]=="fn" && w[1]==name && w[2]=="(").map(|(i,_)|i).collect::<Vec<_>>();
        if hits.len()!=1 {return Err("function occurrence count");}
        let i=hits[0];let mut start=i;
        if i>=4 && t[i-4]=="pub" && t[i-3]=="(" && t[i-1]==")" {start=i-4;}
        else if i>=1 && t[i-1]=="pub" {start=i-1;}
        let open=(i..t.len()).find(|j|t[*j]=="{").ok_or("missing body")?;
        Ok(t[start..=close(t,open)?].to_vec())
    }
    fn mirror(text:&str)->Result<Vec<String>,&'static str> {
        let t=tokens(text)?;
        let hits=t.windows(3).enumerate().filter(|(_,w)|w[0]=="mod" && w[1]=="detached_task_validation" && w[2]=="{").map(|(i,_)|i+2).collect::<Vec<_>>();
        if hits.len()!=1 {return Err("mirror module count");}
        Ok(t[hits[0]+1..close(&t,hits[0])?].to_vec())
    }
    fn replace(t:&mut Vec<String>,old:&str,new:&str)->Result<(),&'static str> {
        let old=tokens(old)?;let new=tokens(new)?;
        let hits=t.windows(old.len()).enumerate().filter(|(_,w)|*w==old).map(|(i,_)|i).collect::<Vec<_>>();
        if hits.len()!=1 {return Err("normalization site count");}
        t.splice(hits[0]..hits[0]+old.len(),new);Ok(())
    }
    fn parity(production:&str,copy:&str)->Result<String,&'static str> {
        let p=tokens(production)?;let m=mirror(copy)?;let mut original=Vec::new();
        for (index,name) in NAMES.iter().enumerate() {
            let actual=span(&p,name)?;let mut copied=span(&m,name)?;original.push(copied.join(" "));
            let literals=|t:&[String]| {let mut r=t.iter().filter(|s|s.starts_with('"')).cloned().collect::<Vec<_>>();r.sort();r};
            let mut expected_literals=literals(&actual);
            if index==3 {expected_literals.push("\"detached task analysis acquired installed authority\"".to_owned());expected_literals.sort();}
            if literals(&copied)!=expected_literals {return Err("literal multiset");}
            if index==1 {
                replace(&mut copied,"value: ValueId, plans: &PrivateDetachedClosurePlans) -> Result<bool>","value: ValueId) -> Result<bool>")?;
                replace(&mut copied,"else if let Some(targets) = plans.task_call_targets(module, function, id)? { targets }","else if let Some(source) = &module.private_p0_s1 { source.task_call_targets(module, function, id)? }")?;
            }
            if index==2 {
                replace(&mut copied,"fn validate_instruction(","pub(crate) fn validate_instruction(")?;
                replace(&mut copied,"instruction: &InstructionData, plans: &PrivateDetachedClosurePlans) -> Result<()>","instruction: &InstructionData) -> Result<()>")?;
                replace(&mut copied,"lending_call(module,function,id,&instruction.operation,value,plans)?","lending_call(module,function,id,&instruction.operation,value)?")?;
            }
            if index==3 {
                replace(&mut copied,"pub(super) fn validate_function(","pub(crate) fn validate_function(")?;
                replace(&mut copied,"function: &LirFunction, plans: &PrivateDetachedClosurePlans) -> Result<()>","function: &LirFunction) -> Result<()>")?;
                replace(&mut copied,"ensure!(module.private_p0_s1.is_none(), \"detached task analysis acquired installed authority\");","if let Some(source) = &module.private_p0_s1 { source.validate_scan_preparations(&module.selected_target)?; }")?;
                replace(&mut copied,"validate_instruction(module,function,id,instruction,plans)?","validate_instruction(module,function,id,instruction)?")?;
            }
            if actual!=copied {return Err("function parity");}
        }
        Ok(original.join("\n"))
    }
    #[test]
    fn x1_mirror_matches_task_loop_and_pins() {
        let production=include_str!("task_loop.rs");let copy=include_str!("ownership_validator.rs");
        let normalized=production.replace("\r\n","\n");
        assert_eq!(fnv(normalized.as_bytes()),PRODUCTION_PIN,"whole production fingerprint");
        let original=parity(production,copy).unwrap();assert_eq!(fnv(original.as_bytes()),MIRROR_PIN,"mirror spans fingerprint");
        let predicate="positions.len() != 1";
        assert_eq!(production.matches(predicate).count(),1);
        assert_eq!(parity(&production.replacen(predicate,"positions.len() != 2",1),copy),Err("function parity"),"MG1a");
        assert_eq!(parity(production,&copy.replacen(predicate,"positions.len() != 2",1)),Err("function parity"),"MG1b");
        assert_eq!(parity(production,&copy.replacen("X1 task lane is not borrowed","changed task lane",1)),Err("literal multiset"),"MG1c");
        assert_eq!(parity(production,&copy.replacen("value: ValueId,\n        plans: &PrivateDetachedClosurePlans)","value: ValueId)",1)),Err("normalization site count"),"MG1d");
        assert_eq!(parity(production,&copy.replacen("value: ValueId,\n        plans: &PrivateDetachedClosurePlans)","value: ValueId, plans: &PrivateDetachedClosurePlans) -> Result<bool> value: ValueId, plans: &PrivateDetachedClosurePlans)",1)),Err("normalization site count"),"MG1e");
        let marker="#[cfg(test)]\nmod x1_task_parameter_class_tests";
        let end=copy.find(marker).unwrap();let truncated=&copy[..end-3];
        assert_eq!(parity(production,truncated),Err("truncated span"),"MG1f");
        let altered=normalized.replacen("fn exact_root","fn exact_Root",1);
        assert_ne!(fnv(altered.as_bytes()),PRODUCTION_PIN,"MG1g dependency drift");
        let crlf=normalized.replace('\n',"\r\n");
        assert_eq!(fnv(crlf.replace("\r\n","\n").as_bytes()),PRODUCTION_PIN,"MG1h checkout line endings");
        assert_eq!(parity(&crlf,copy).unwrap(),original);
    }
}

#[cfg(test)]
#[path = "ownership_validator/cg043_f01_tests.rs"]
mod cg043_f01_tests;

#[cfg(test)]
#[path = "ownership_validator/ost1_tests.rs"]
mod ost1_tests;

// PROPOSED: staged direct-entry diagnostics; not a validated-LIR capability.
mod entry_tag_guard;
mod operand_uses;
pub use entry_tag_guard::{
    DeferredEntryUse, EntryGroupIdentity, EntryGuardIssue, EntryGuardSite, EntryTagGuardAnalysis,
    EntryTagState, analyze_entry_tag_guards,
};
pub use operand_uses::{
    OperandRole, visit_instruction as for_each_instruction_operand_use,
    visit_terminator as for_each_terminator_operand_use,
};

mod call_result_guard;
pub use call_result_guard::{
    CallResultAlias, CallResultAliasKind, CallResultDeferredReason, CallResultGroupIdentity,
    CallResultGuardIssue, CallResultTagGuardAnalysis, CallResultTagState, DeferredCallResultUse,
    analyze_call_result_tag_guards,
};

mod sum_group_renames;
pub use sum_group_renames::{
    PotentialSumGroup, SumGroupPotentialRenames, SumGroupRenameDefinition, SumGroupRenameEdge,
    SumGroupRenameOccurrence, SumGroupRenameOrigin, UncoveredSumGroupIncoming,
    analyze_sum_group_potential_renames,
};

mod renamed_group_guard;
pub use renamed_group_guard::{
    CheckedRenameCandidate, DeferredRenamedUse, RenameAliasStep, RenameCoordinate,
    RenameIncomingEdge, RenameIncomingMap, RenameLineageBlocker, RenameMappingProblem,
    RenameOperandSource, RenamedTagGuardAnalysis, RenamedTagGuardIssue, RenamedUseDeferredReason,
    analyze_renamed_tag_guards,
};

mod mixed_origin_guard;
pub use mixed_origin_guard::{
    ConditionalOwnerAlternative, DeferredMixedUse, MixedAlternativeProblem, MixedDeferredReason,
    MixedSumAlternative, MixedSumBlocker, MixedSumLocation, MixedSumNode, MixedTagGuardAnalysis,
    MixedTagGuardIssue, OwnerAlternativeStatus, OwnerBundleInput, OwnerInputProblem,
    RecordedOwnerInput, RootVariantOwnerInputs, analyze_mixed_tag_guards,
};

mod sum_carrier_guard;
pub use sum_carrier_guard::{
    CarrierGuardMode, CarrierPending, CarrierViewStatus, CarrierViewStep, SumCarrierCheck,
    SumCarrierGuardAnalysis, SumCarrierGuardIssue, SumCarrierKind, SumCarrierOperation,
    analyze_sum_carrier_guards,
};

mod semantic_carrier_edges;
pub use semantic_carrier_edges::{
    PhysicalCarrierLeg, SemanticCarrierEdge, SemanticCarrierEdgesAnalysis,
    SemanticCarrierFrameState, SemanticCarrierGap, SemanticCarrierLegRole, SemanticCarrierPath,
    analyze_semantic_carrier_edges,
};

mod canonical_carrier_frames;
pub use canonical_carrier_frames::{
    CanonicalCarrierEdgeFrame, CanonicalCarrierFrameStatus, CanonicalCarrierFramesAnalysis,
    CarrierPhysicalFrameCheck, analyze_canonical_carrier_frames,
};

mod conditional_owner_frames;
pub use conditional_owner_frames::{
    ConditionalOwnerFramePair, ConditionalOwnerFramePath, ConditionalOwnerFramesAnalysis,
    OwnerAtomFrameObservation, OwnerCandidateFrameObservation, OwnerFrameProblem, OwnerFrameSide,
    OwnerResidualRelation, OwnerSlotRelation, analyze_conditional_owner_frames,
};

mod source_birth_acquisitions;
pub use source_birth_acquisitions::{
    SourceAcquisitionState, SourceAtomAcquisition, SourceBirthAcquisitionsAnalysis, SourceBirthKey,
    SourceBirthSite, SourceBirthSnapshot, SourceGroupBirth, SourceOwnerAcquisition,
    analyze_source_birth_acquisitions,
};

mod source_owner_partitions;
pub use source_owner_partitions::{
    SourceGroupPartition, SourceGroupPartitionState, SourceOwnerPartitionsAnalysis,
    SourceOwnerRelation, SourcePartitionCandidate, SourcePartitionCandidateState,
    SourcePartitionComparison, SourcePartitionOwner, SourcePublicationPartition,
    SourcePublicationPartitionState, SourceSelectionRelation, SourceSharedReference,
    analyze_source_owner_partitions,
};

mod initial_empty_markers;
pub use initial_empty_markers::{
    InitialEmptyBirthCut, InitialEmptyMarkerAttempt, InitialEmptyMarkersAnalysis,
    InitialEmptyTransportMarker, analyze_initial_empty_markers,
};

mod stationary_empty_markers;
pub use stationary_empty_markers::{
    StationaryEmptyAttempt, StationaryEmptyBirthProof, StationaryEmptyMarker,
    StationaryEmptyMarkersAnalysis, StationaryIncomingProof, StationaryMarkerReference,
    StationaryMarkerStep, StationaryMarkerStepKind, StationaryMarkerTrace,
    analyze_stationary_empty_markers,
};

mod scalar_empty_markers;
pub use scalar_empty_markers::{
    ScalarEmptyAttempt, ScalarEmptyBirthProof, ScalarEmptyMarker, ScalarEmptyMarkersAnalysis,
    ScalarIncomingProof, ScalarMarkerReference, ScalarMarkerStep, ScalarMarkerStepKind,
    ScalarMarkerTrace, analyze_scalar_empty_markers,
};

mod prelude_empty_markers;
pub use prelude_empty_markers::{
    PreludeEmptyAttempt, PreludeEmptyBirthProof, PreludeEmptyMarker, PreludeEmptyMarkersAnalysis,
    PreludeIncomingProof, PreludeMarkerReference, PreludeMarkerStep, PreludeMarkerStepKind,
    PreludeMarkerTrace, analyze_prelude_empty_markers,
};
mod comparison_empty_markers;
pub use comparison_empty_markers::{
    ComparisonEmptyAttempt, ComparisonEmptyBirthProof, ComparisonEmptyMarker,
    ComparisonEmptyMarkersAnalysis, ComparisonIncomingProof, ComparisonMarkerReference,
    ComparisonMarkerStep, ComparisonMarkerStepKind, ComparisonMarkerTrace,
    analyze_comparison_empty_markers,
};
mod source_acquisition_markers;
pub use source_acquisition_markers::{
    SourceAcquisitionEmptyAttempt, SourceAcquisitionEmptyBirthProof, SourceAcquisitionEmptyMarker,
    SourceAcquisitionEmptyMarkersAnalysis, SourceAcquisitionIncomingProof,
    SourceAcquisitionMarkerReference, SourceAcquisitionMarkerStep, SourceAcquisitionMarkerStepKind,
    SourceAcquisitionMarkerTrace, analyze_source_acquisition_markers,
};
mod promotion_cut_relations;
pub use promotion_cut_relations::{
    PromotionCutAttempt, PromotionCutRelationsAnalysis, PromotionCutStep,
    PromotionEmptyCutRelation, PromotionIncomingCutRelation, analyze_promotion_cut_relations,
};
mod conditional_cut_relations;
pub use conditional_cut_relations::{
    CompleteAlternativeFrame, CompleteConditionalCutRelation, ConditionalAlternativeOrigin,
    ConditionalCutAttempt, ConditionalCutIncoming, ConditionalCutRelationsAnalysis,
    ConditionalSourceCut, analyze_conditional_cut_relations,
};

// PROPOSED: optional exact source-tag guards and complete carrier-member facts.
pub use conditional_cut_relations::variant_source_guards;

// PROPOSED: observe actual local constructor sources without activation.
mod constructor_source_publications;
pub use constructor_source_publications::{
    ConstructorComponent, ConstructorComponentRole, ConstructorPublication,
    ConstructorPublicationState, ConstructorSourceOwner, ConstructorSourcePublicationsAnalysis,
    analyze_constructor_source_publications,
};

// PROPOSED: optional observation only; no ordinary caller or transport.
mod known_empty_constructions;
pub use known_empty_constructions::{
    KnownEmptyConstructionMarker, KnownEmptyConstructionsAnalysis,
    analyze_known_empty_constructions,
};

// PROPOSED: optional same-layout local source origins only; no join/activation.
pub use known_empty_constructions::{
    MixedConstructorOriginsAnalysis, MixedConstructorOriginsPair, MixedConstructorSourceOrder,
    analyze_mixed_constructor_origins,
};

// PROPOSED: K3 optional source/edge observation, never an ordinary validator.
#[cfg(test)]
pub(crate) use constructor_source_publications::direct_join_fault_control;
pub use constructor_source_publications::{
    DirectConstructorJoinAnalysis, DirectConstructorJoinDeclaration, DirectConstructorJoinEdge,
    DirectConstructorJoinIncoming, analyze_direct_constructor_join,
};

// PROPOSED: optional K3b two-unrelated-owner observation, no ordinary admission.
#[cfg(test)]
pub(crate) use constructor_source_publications::two_unrelated_join_fault_control;
pub use constructor_source_publications::{
    AdditionalConstructorJoinEdge, AdditionalConstructorJoinIncoming,
    TwoUnrelatedConstructorJoinAnalysis, TwoUnrelatedConstructorJoinDeclaration,
    analyze_two_unrelated_constructor_join,
};

// PROPOSED: K4a Case dispatch/read observations; no transfer or custody.
pub use constructor_source_publications::{
    CaseDispatchEdge, CaseDispatchGuardsAnalysis, CasePayloadRead, analyze_case_dispatch_guards,
};

// PROPOSED: bounded actual Case transitions, observation only.
pub use constructor_source_publications::{
    CaseTransition, CaseTransitionsAnalysis, analyze_case_transitions,
};

pub use constructor_source_publications::{
    CaseLivePath, CaseLivenessAnalysis, analyze_case_liveness,
};

pub use constructor_source_publications::{
    CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals,
};

pub use constructor_source_publications::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use constructor_source_publications::{
    PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports,
};

#[cfg(test)]
pub(crate) use constructor_source_publications::analyze_helper_call_source;

#[cfg(test)]
pub(crate) mod profiled_whole_sum;

#[cfg(test)]
pub(crate) use constructor_source_publications::{
    DecidedConditionalCallSource, analyze_decided_conditional_call_source,
};

// SOURCE card0132 actual parameter-witness preflight, no accepted walk/report.
#[cfg(test)]
pub(crate) fn case_transport_bundle_replay_probe(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<usize> {
    let f = &module.functions[id];
    let empty: HashSet<_> = f
        .ownership_provenance
        .bundles
        .iter()
        .filter_map(|(b, _)| {
            known_empty_constructions::direct_join_empty_shape(module, f, b).then_some(b)
        })
        .collect();
    let none = HashSet::new();
    for (fid, body) in module.functions.iter() {
        known_empty_constructions::direct_join_observed_shapes(
            module,
            body,
            if fid == id { &empty } else { &none },
        )?;
    }
    Ok(empty.len())
}
#[cfg(test)]
pub(crate) fn case_transport_ordinary_edge_disposition_probe(
    module: &LirModule,
    id: LirFunctionId,
    join: BlockId,
) -> Result<()> {
    let f = &module.functions[id];
    for edge in semantic_ownership_edges(f)?
        .iter()
        .filter(|e| e.id.source == join)
    {
        let actions = derive_ownership_edge_actions(f, edge)?;
        anyhow::ensure!(
            actions.is_empty(),
            "same-atom Case unexpectedly requires an ownership action"
        );
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn case_transport_checked_map_probe(
    module: &LirModule,
    id: LirFunctionId,
    call: InstId,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
) -> Result<usize> {
    let map = profiled_whole_sum::CheckedCaseTransport::check(module, id, call, helper, protocol)?;
    for (_, block) in module.functions[id].blocks.iter() {
        for &instruction in &block.instructions {
            map.guard(instruction)?;
        }
    }
    Ok(map.target_count())
}

#[cfg(test)]
pub(crate) use constructor_source_publications::{
    G3Readings, validate_parameter_case_after_shapes,
};

fn scoped_owned_atom(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
    _authority: PlanAuthority<'_>,
) -> Result<Option<OwnershipAtomId>> {
    #[cfg(test)]
    if let PlanAuthority::G3(r) = _authority {
        if let Some(h) = r.carrier(module, function, value)? {
            return Ok(Some(h));
        }
    }
    owned_local_value_atom(module, function, value)
}

fn derive_ownership_edge_actions_dispatch(
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    _authority: PlanAuthority<'_>,
) -> Result<Vec<EdgeOwnershipAction>> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return derive_ownership_edge_actions_under(function, edge, _authority);
    }
    derive_ownership_edge_actions(function, edge)
}

fn validate_exact_ownership_edges_and_phis_dispatch(
    function: &LirFunction,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return validate_exact_ownership_edges_and_phis_under(function, _authority);
    }
    validate_exact_ownership_edges_and_phis(function)
}

fn acquire_owned_results_dispatch(
    module: &LirModule,
    function: &LirFunction,
    instruction: InstId,
    results: &[ValueId],
    frame: &mut CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return acquire_owned_results_under(
            module,
            function,
            instruction,
            results,
            frame,
            _authority,
        );
    }
    acquire_owned_results(module, function, instruction, results, frame)
}

fn transfer_consumed_call_arguments_dispatch(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    operation: &Instruction,
    frame: &mut CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return transfer_consumed_call_arguments_under(
            module,
            function,
            block,
            instruction,
            operation,
            frame,
            _authority,
        );
    }
    transfer_consumed_call_arguments(module, function, block, instruction, operation, frame)
}

fn derive_failure_cleanup_site_dispatch(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    instruction: InstId,
    input: &CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<Option<ValidatedFailureCleanupSite>> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return derive_failure_cleanup_site_under(
            module,
            function,
            block,
            instruction,
            input,
            _authority,
        );
    }
    derive_failure_cleanup_site(module, function, block, instruction, input)
}

fn transfer_semantic_ownership_edge_dispatch(
    module: &LirModule,
    function: &LirFunction,
    edge: &SemanticOwnershipEdge,
    input: &CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<CfgOwnershipFrame> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return transfer_semantic_ownership_edge_under(module, function, edge, input, _authority);
    }
    transfer_semantic_ownership_edge(module, function, edge, input)
}

fn validate_authority_at_terminator_dispatch(
    module: &LirModule,
    function: &LirFunction,
    value: ValueId,
    frame: &CfgOwnershipFrame,
    _authority: PlanAuthority<'_>,
) -> Result<()> {
    #[cfg(test)]
    if let PlanAuthority::G3(_) = _authority {
        return validate_authority_at_terminator_under(module, function, value, frame, _authority);
    }
    validate_authority_at_terminator(module, function, value, frame)
}
