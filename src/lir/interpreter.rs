use crate::compiler::closure_plan::EnvironmentStorageClass;
use crate::compiler::primitive_semantics::{
    ConstantEvaluation, FloatSemantics, IntegerSemantics, PrimitiveConstant,
    PrimitiveEvaluationContext, PrimitiveFailure, evaluate_primitive_constant,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{
    BlockId, ClosurePlanId, ClosureSiteId, InstId, LirFunctionId, StackEnvironmentSlot, ValueId,
};
use crate::lir::inst::{Instruction, PoisonReason, Terminator};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::{FailureSite, OwnershipValidationReport};
use crate::lir::provenance::CleanupAction;
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;

use cranelift_entity::entity_impl;

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnvironmentHandle(u32);
entity_impl!(EnvironmentHandle, "env");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FrameId(u32);
entity_impl!(FrameId, "frame");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentStorage {
    Static,
    Stack {
        frame: FrameId,
        slot: StackEnvironmentSlot,
    },
    RcHeap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentObject {
    pub site: ClosureSiteId,
    pub layout: crate::lir::ids::ClosureLayoutId,
    pub storage: EnvironmentStorage,
    pub captures: Vec<RuntimeValue>,
    pub strong_count: u32,
    pub alive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnershipEvent {
    StackEnvironmentInitialized {
        site: ClosureSiteId,
        slot: StackEnvironmentSlot,
    },
    StackEnvironmentInvalidated {
        site: ClosureSiteId,
        slot: StackEnvironmentSlot,
    },
    HeapEnvironmentAllocated {
        site: ClosureSiteId,
        object: EnvironmentHandle,
    },
    Retained {
        object: EnvironmentHandle,
    },
    Released {
        object: EnvironmentHandle,
    },
    DropBegin {
        object: EnvironmentHandle,
    },
    ReleaseField {
        parent: EnvironmentHandle,
        field: crate::lir::ids::CaptureFieldId,
        child: EnvironmentHandle,
    },
    CaptureTransferred {
        object: EnvironmentHandle,
        field: crate::lir::ids::CaptureFieldId,
    },
    EnvironmentDestroyed {
        object: EnvironmentHandle,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnershipSummary {
    pub live_heap_objects: usize,
    pub total_allocations: usize,
    pub total_destructions: usize,
    pub live_root_tokens: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FinishError {
    #[error("owned interpreter roots remain live: {0:?}")]
    LiveRootTokens(Vec<EnvironmentHandle>),

    #[error("heap environments remain live: {0:?}")]
    LeakedHeapObjects(Vec<EnvironmentHandle>),

    #[error("stack environment references escaped their frames: {0:?}")]
    DanglingStackReferences(Vec<EnvironmentHandle>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeValue {
    I64(i64),
    Poison(PoisonReason),
    Function(crate::lir::ids::LirFunctionId),
    Environment(EnvironmentHandle),
    P0Sequence(crate::lir::types::P0S1Handle),
    Unit,
    StaticDictionary(crate::lir::ids::StaticDictionaryId),
}

impl RuntimeValue {
    pub fn as_i64(&self) -> Result<i64, String> {
        match self {
            RuntimeValue::I64(v) => Ok(*v),
            RuntimeValue::Poison(r) => Err(format!("PoisonedRead: {:?}", r)),
            _ => Err("Type mismatch: expected I64".to_string()),
        }
    }
}

fn primitive_result_as_runtime(
    evaluation: ConstantEvaluation,
    division_operation: bool,
) -> Result<RuntimeValue, String> {
    match evaluation {
        ConstantEvaluation::Value(PrimitiveConstant::I64(value)) => Ok(RuntimeValue::I64(value)),
        ConstantEvaluation::Value(PrimitiveConstant::Bool(value)) => {
            Ok(RuntimeValue::I64(i64::from(value)))
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerDivisionByZero) => {
            Err(if division_operation {
                "Division by zero"
            } else {
                "Modulo by zero"
            }
            .to_string())
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::SignedDivisionOverflow) => {
            Err("Signed division overflow".to_string())
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow) => {
            Err("Integer overflow".to_string())
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::InvalidShiftCount) => {
            Err("Invalid shift count".to_string())
        }
        ConstantEvaluation::NotConstant | ConstantEvaluation::Unsupported => {
            Err("unsupported primitive interpreter evaluation".to_string())
        }
    }
}

pub struct InterpreterHeap {
    pub environments: cranelift_entity::PrimaryMap<EnvironmentHandle, EnvironmentObject>,
}

impl Default for InterpreterHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl InterpreterHeap {
    pub fn new() -> Self {
        Self {
            environments: cranelift_entity::PrimaryMap::new(),
        }
    }
}

pub struct InterpreterFrame {
    pub id: FrameId,
    pub function: LirFunctionId,
    pub values: SecondaryMap<ValueId, Option<RuntimeValue>>,
    pub stack_environments: SecondaryMap<StackEnvironmentSlot, Option<EnvironmentHandle>>,
    // Exact runtime binding of each logical owned atom, refreshed when its
    // SSA result or block parameter becomes current. Cleanup authority comes
    // only from the validated program-point report, never from this census.
    owned_values: SecondaryMap<crate::lir::ids::OwnershipAtomId, Option<ValueId>>,
}

impl InterpreterFrame {
    pub fn new(id: FrameId, function: LirFunctionId) -> Self {
        Self {
            id,
            function,
            values: SecondaryMap::new(),
            stack_environments: SecondaryMap::new(),
            owned_values: SecondaryMap::new(),
        }
    }
}

fn unary_i64_operand(frame: &InterpreterFrame, value: ValueId) -> Result<i64, String> {
    frame.values[value]
        .clone()
        .ok_or_else(|| "Uninitialized integer operand".to_string())?
        .as_i64()
}

fn binary_i64_operands(
    frame: &InterpreterFrame,
    lhs: ValueId,
    rhs: ValueId,
) -> Result<(i64, i64), String> {
    Ok((
        unary_i64_operand(frame, lhs)?,
        unary_i64_operand(frame, rhs)?,
    ))
}

#[derive(Clone, Copy)]
struct PrivateInterpreterReserve {
    environments: usize,
    capture_values: usize,
}

pub struct Interpreter<'a> {
    module: &'a LirModule,
    ownership_report: OwnershipValidationReport,
    pub heap: InterpreterHeap,
    pub ownership_events: Vec<OwnershipEvent>,
    static_environments: SecondaryMap<ClosurePlanId, Option<EnvironmentHandle>>,
    static_dictionary_environments:
        SecondaryMap<crate::lir::ids::StaticDictionaryId, Option<EnvironmentHandle>>,
    live_root_tokens: Vec<EnvironmentHandle>,
    next_frame: u32,
    call_depth: u32,
    steps: u64,
    limits: InterpreterLimits,
    p0_s1: Option<crate::lir::types::P0S1Store>,
    p0_s1_receipt: Option<crate::lir::types::P0S1Receipt>,
    #[cfg(test)]
    p0_s1_initialization_receipt: Option<crate::lir::types::P0S1Receipt>,
    p0_s1_reserve: Option<PrivateInterpreterReserve>,
    #[cfg(test)]
    p0_s1_allocation_fault: Option<crate::lir::types::P0S1AllocationFault>,
    #[cfg(test)]
    p0_s1_observed_zero_words: u64,
    #[cfg(test)]
    p0_s1_metadata_allocation_trace: crate::lir::types::P0S1MetadataAllocationTrace,
    #[cfg(test)]
    p0_s1_store_allocation_trace: Option<crate::lir::types::P0S1StoreAllocationTrace>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterpreterLimits {
    pub max_call_depth: u32,
    pub max_steps: u64,
}

impl Default for InterpreterLimits {
    fn default() -> Self {
        Self {
            max_call_depth: 1_024,
            max_steps: 1_000_000,
        }
    }
}

impl<'a> Interpreter<'a> {
    /// Constructs the reference interpreter only after complete structural,
    /// SSA, and ownership validation succeeds for the immutable input module.
    pub fn validate(module: &'a LirModule) -> Result<Self, String> {
        Self::validate_with_limits(module, InterpreterLimits::default())
    }

    pub fn validate_with_limits(
        module: &'a LirModule,
        limits: InterpreterLimits,
    ) -> Result<Self, String> {
        let ownership_report = crate::lir::validator::LirValidator::validate_with_report(module)
            .map_err(|error| format!("LIR validation failed before interpretation: {error:#}"))?;
        if limits.max_call_depth == 0 || limits.max_steps == 0 {
            return Err("interpreter limits must be nonzero".into());
        }
        Ok(Self {
            module,
            ownership_report,
            heap: InterpreterHeap::new(),
            ownership_events: Vec::new(),
            static_environments: SecondaryMap::new(),
            static_dictionary_environments: SecondaryMap::new(),
            live_root_tokens: Vec::new(),
            next_frame: 0,
            call_depth: 0,
            steps: 0,
            limits,
            p0_s1: None,
            p0_s1_receipt: None,
            #[cfg(test)]
            p0_s1_initialization_receipt: None,
            p0_s1_reserve: None,
            #[cfg(test)]
            p0_s1_allocation_fault: None,
            #[cfg(test)]
            p0_s1_observed_zero_words: 0,
            #[cfg(test)]
            p0_s1_metadata_allocation_trace: Default::default(),
            #[cfg(test)]
            p0_s1_store_allocation_trace: None,
        })
    }

    pub fn call(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // A private module, including its store-free initializers/helpers, must
        // enter through explicit profile admission. This precedes frame, step,
        // call-depth, event, root-token and environment mutation.
        if self.p0_s1.is_none()
            && (self.module.private_p0_s1.is_some()
                || self
                    .module
                    .selected_target
                    .runtime_abi_identity()
                    .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION))
        {
            return Err("P0-S1 profile was not selected at private module entry".into());
        }
        if self.call_depth >= self.limits.max_call_depth {
            return Err(format!(
                "InterpreterRecursionLimit: maximum call depth {} exceeded",
                self.limits.max_call_depth
            ));
        }
        let is_root_call = self.call_depth == 0;
        self.call_depth = self
            .call_depth
            .checked_add(1)
            .ok_or_else(|| "InterpreterRecursionLimit: call depth overflow".to_string())?;
        let result = self.call_frame(func_id, args);
        self.call_depth -= 1;
        if is_root_call
            && let Ok(values) = &result
            && let Some(function) = self.module.functions.get(func_id)
        {
            for (value, abi_result) in values.iter().zip(&function.abi_signature.returns) {
                if abi_result.ownership == crate::lir::types::ResultOwnership::Produced
                    && let RuntimeValue::Environment(handle) = value
                {
                    self.live_root_tokens.push(*handle);
                }
            }
        }
        result
    }

    fn consume_step(&mut self) -> Result<(), String> {
        if self.steps >= self.limits.max_steps {
            return Err(format!(
                "InterpreterStepLimit: maximum step count {} exceeded",
                self.limits.max_steps
            ));
        }
        self.steps += 1;
        Ok(())
    }

    pub fn execute(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        self.call(func_id, args)
    }

    /// Selects the private P0-S1-v1 profile for one scalar invocation. There are
    /// no imported or exported sequence roots. Its arena is terminal cleanup
    /// authority; the diagnostic owned-values census is never used as authority.
    pub fn execute_with_p0_s1_profile(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        self.check_p0_s1_profile_admission()?;
        let function = self
            .module
            .functions
            .get(func_id)
            .ok_or_else(|| "P0-S1 entry missing".to_string())?;
        use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership, ResultOwnership};
        if args.len() != function.abi_signature.params.len()
            || function.abi_signature.returns.iter().any(|p| {
                !matches!(p.ty, LirType::I64 | LirType::Bool)
                    || p.ownership != ResultOwnership::Trivial
            })
        {
            return Err(
                "P0-S1 invocation requires scalar results and exact parameter arity".into(),
            );
        }
        for (parameter, argument) in function.abi_signature.params.iter().zip(args) {
            if parameter.role == AbiParameterRole::HiddenEnvironment {
                // Existing callable context is borrowed, never a store import.
                // It must belong to this interpreter and name this very helper.
                let RuntimeValue::Environment(handle) = argument else {
                    return Err("P0-S1 helper context missing".into());
                };
                let environment = self
                    .heap
                    .environments
                    .get(*handle)
                    .ok_or_else(|| "P0-S1 helper context is foreign".to_string())?;
                if parameter.ty != LirType::EnvironmentRef
                    || parameter.ownership != ParameterOwnership::Borrowed
                    || !environment.alive
                    || !matches!(environment.captures.first(), Some(RuntimeValue::Function(entry)) if *entry == func_id)
                    || environment
                        .captures
                        .iter()
                        .any(|v| matches!(v, RuntimeValue::P0Sequence(_)))
                {
                    return Err(
                        "P0-S1 helper context is not the exact borrowed callable prefix".into(),
                    );
                }
            } else if !matches!(parameter.ty, LirType::I64 | LirType::Bool)
                || parameter.ownership != ParameterOwnership::Trivial
                || !matches!(argument, RuntimeValue::I64(_))
            {
                return Err("P0-S1 user boundary requires only trivial scalar lanes".into());
            }
        }
        self.run_p0_s1_profile(func_id, args, profile)
    }

    fn check_p0_s1_profile_admission(&self) -> Result<(), String> {
        if !self
            .module
            .selected_target
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
        {
            return Err("P0-S1 profile requires the exact private runtime ABI identity".into());
        }
        if self.module.private_p0_s1.is_none() {
            return Err("P0-S1 profile requires the retained private family".into());
        }
        if self.call_depth != 0 || self.p0_s1.is_some() {
            return Err("P0-S1 profile is already active".into());
        }
        Ok(())
    }

    /// Initializes only a retained private source root, under an explicit setup
    /// profile. The callable context remains an external owner for the later
    /// scalar invocation; no sequence may cross this preparation boundary.
    #[cfg(test)]
    pub(crate) fn initialize_p0_s1_root(
        &mut self,
        func_id: LirFunctionId,
        profile: crate::lir::types::P0S1Profile,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        self.check_p0_s1_profile_admission()?;
        let source = self.module.private_p0_s1.as_ref().unwrap();
        let function = self
            .module
            .functions
            .get(func_id)
            .ok_or_else(|| "P0-S1 source initializer missing".to_string())?;
        use crate::lir::types::LirType;
        if !source.roots().contains(&func_id)
            || !function.abi_signature.params.is_empty()
            || function.abi_signature.returns.len() != 2
            || function.abi_signature.returns[0].ty != LirType::FunctionRef
            || function.abi_signature.returns[1].ty != LirType::EnvironmentRef
        {
            return Err("P0-S1 preparation requires an exact retained callable source root".into());
        }
        let previous = self.p0_s1_receipt;
        let previous_frame = self.next_frame;
        #[cfg(test)]
        let previous_traces = (
            self.p0_s1_observed_zero_words,
            self.p0_s1_metadata_allocation_trace,
            self.p0_s1_store_allocation_trace,
        );
        let result = self.run_p0_s1_profile(func_id, &[], profile);
        if self.next_frame != previous_frame {
            self.p0_s1_initialization_receipt = self.p0_s1_receipt;
        }
        self.p0_s1_receipt = previous;
        #[cfg(test)]
        {
            self.p0_s1_observed_zero_words = previous_traces.0;
            self.p0_s1_metadata_allocation_trace = previous_traces.1;
            self.p0_s1_store_allocation_trace = previous_traces.2;
        }
        result
    }

    /// Explicit caller sizing for this Interpreter and immutable private entry.
    /// This funds requested storage, not allocator usable size or the full
    /// Interpreter baseline/peak. Source-bound analysis scratch is baseline work.
    pub(crate) fn p0_s1_setup_request(
        &self,
        entry: LirFunctionId,
        roots: u32,
    ) -> Result<u64, String> {
        let (_, environments, events, plans, captures) = self.p0_s1_reservation(entry)?;
        fn bytes<T>(count: usize) -> Result<u64, String> {
            let layout = std::alloc::Layout::array::<T>(count)
                .map_err(|_| "P0-S1 checked Interpreter reserve overflow".to_string())?;
            u64::try_from(layout.size())
                .map_err(|_| "P0-S1 checked Interpreter reserve overflow".to_string())
        }
        let mut required =
            crate::lir::types::P0S1Profile::setup_request(roots).map_err(|e| e.to_string())?;
        for amount in [
            bytes::<EnvironmentObject>(environments)?,
            bytes::<OwnershipEvent>(events)?,
            bytes::<Option<EnvironmentHandle>>(plans)?,
            bytes::<RuntimeValue>(captures)?,
            bytes::<EnvironmentHandle>(
                self.live_root_tokens
                    .len()
                    .checked_add(1)
                    .ok_or_else(|| "P0-S1 checked root-token reserve overflow".to_string())?,
            )?,
        ] {
            required = required
                .checked_add(amount)
                .ok_or_else(|| "P0-S1 checked Interpreter setup extent overflow".to_string())?;
        }
        Ok(required)
    }

    fn p0_s1_reservation(
        &self,
        entry: LirFunctionId,
    ) -> Result<(PrivateInterpreterReserve, usize, usize, usize, usize), String> {
        let source = self
            .module
            .private_p0_s1
            .as_ref()
            .ok_or_else(|| "P0-S1 reserve requires the retained private family".to_string())?;
        let bound = source
            .interpreter_bound(entry)
            .map_err(|e| format!("{e:#}"))?;
        let environments = self
            .heap
            .environments
            .len()
            .checked_add(bound.environments)
            .ok_or_else(|| "P0-S1 environment-table reserve overflow".to_string())?;
        u32::try_from(environments)
            .map_err(|_| "P0-S1 environment-handle extent overflow".to_string())?;
        // Private source emits copy-only environments without retain instructions:
        // allocation + release + DropBegin + destruction is four events. Existing
        // external RC owners receive three final-release slots, also before entry.
        let releases = self
            .heap
            .environments
            .values()
            .filter(|environment| {
                environment.alive && environment.storage == EnvironmentStorage::RcHeap
            })
            .count();
        let events = bound
            .environments
            .checked_mul(4)
            .and_then(|n| releases.checked_mul(3).and_then(|r| n.checked_add(r)))
            .and_then(|n| self.ownership_events.len().checked_add(n))
            .ok_or_else(|| "P0-S1 event reserve overflow".to_string())?;
        let plans = source
            .environment_plan_slots()
            .map_err(|e| format!("{e:#}"))?
            .max(4);
        Ok((
            PrivateInterpreterReserve {
                environments: bound.environments,
                capture_values: bound.capture_values,
            },
            environments,
            events,
            plans,
            bound.capture_values,
        ))
    }

    fn reserve_p0_s1_storage(
        &mut self,
        entry: LirFunctionId,
    ) -> Result<PrivateInterpreterReserve, String> {
        let (bound, _, events, plans, _) = self.p0_s1_reservation(entry)?;
        // Precharged whole requested extents include old/new overlap; old tables
        // remain in the separately named external Interpreter baseline. Reserve
        // exact future insertions once, not an amortized growth during cleanup.
        self.heap
            .environments
            .try_reserve_exact(bound.environments)
            .map_err(|_| "P0-S1 environment-table allocation failed".to_string())?;
        self.ownership_events
            .try_reserve_exact(events - self.ownership_events.len())
            .map_err(|_| "P0-S1 event-reserve allocation failed".to_string())?;
        self.live_root_tokens
            .try_reserve_exact(1)
            .map_err(|_| "P0-S1 root-token allocation failed".to_string())?;
        let mut table = SecondaryMap::try_with_capacity(plans)
            .map_err(|_| "P0-S1 static-context allocation failed".to_string())?;
        table.resize(plans);
        for (plan, handle) in self.static_environments.iter() {
            table[plan] = *handle;
        }
        self.static_environments = table;
        Ok(bound)
    }

    fn run_p0_s1_profile(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // Complete profile admission before replacing the last invocation's
        // receipt/traces. Source-bound analysis scratch remains baseline work.
        // Buffer/arena allocation faults describe a new admitted attempt; their
        // full request/peak/diagnostic account remains separately reviewable.
        let required = self.p0_s1_setup_request(func_id, profile.root_records)?;
        if profile.setup_request_bytes < required {
            return Err(crate::lir::types::P0S1Failure::SetupBudget.to_string());
        }
        if profile.terminal_records < profile.root_records {
            return Err(crate::lir::types::P0S1Failure::TerminalBudget.to_string());
        }
        let reserve = self.reserve_p0_s1_storage(func_id)?;
        self.p0_s1_receipt = None;
        #[cfg(test)]
        {
            self.p0_s1_observed_zero_words = 0;
            self.p0_s1_metadata_allocation_trace = Default::default();
            self.p0_s1_store_allocation_trace = None;
        }
        #[cfg(not(test))]
        let store = crate::lir::types::P0S1Store::new(profile).map_err(|e| e.to_string())?;
        #[cfg(test)]
        let store = crate::lir::types::P0S1Store::new_with_allocation_fault_for_test(
            profile,
            self.p0_s1_allocation_fault.take(),
            &mut self.p0_s1_metadata_allocation_trace,
        )
        .map_err(|e| e.to_string())?;
        self.p0_s1_reserve = Some(reserve);
        self.p0_s1 = Some(store);
        let mut result = self.call(func_id, args);
        self.p0_s1_reserve = None;
        let store = self.p0_s1.take().expect("invocation owns its P0-S1 arena");
        if result.is_ok() && store.live_roots() != 0 {
            result = Err("P0-S1 successful invocation retained an undisposed root".into());
        }
        #[cfg(test)]
        let store = {
            let mut store = store;
            // The already owned finite arena discharges first; the diagnostic
            // snapshot is not used to select or reconstruct any release.
            store.discharge_all();
            self.p0_s1_store_allocation_trace = Some(store.allocation_trace_for_test());
            store
        };
        self.p0_s1_receipt = Some(store.finish());
        result
    }

    // Diagnostic reads only: neither helper reserves, funds, publishes nor
    // acquires a private object or execution authority.
    #[cfg(test)]
    pub(crate) fn p0_s1_event_reservation_for_test(
        &self,
        entry: LirFunctionId,
    ) -> Result<usize, String> {
        self.p0_s1_reservation(entry)
            .map(|(_, _, events, _, _)| events)
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_check_event_capacity_for_test(
        &self,
        additional: usize,
    ) -> Result<(), String> {
        Self::ensure_ownership_event_capacity(
            &self.ownership_events,
            self.module.private_p0_s1.is_some(),
            additional,
        )
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_entry_state_for_test(&self) -> (u64, u32, u32, usize, usize, usize) {
        (
            self.steps,
            self.next_frame,
            self.call_depth,
            self.heap.environments.len(),
            self.ownership_events.len(),
            self.live_root_tokens.len(),
        )
    }

    pub fn p0_s1_receipt(&self) -> Option<crate::lir::types::P0S1Receipt> {
        self.p0_s1_receipt
    }

    #[cfg(test)]
    pub(crate) fn execute_with_p0_s1_allocation_fault_for_test(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile,
        fault: crate::lir::types::P0S1AllocationFault,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        if self.p0_s1_allocation_fault.is_some() {
            return Err("P0-S1 allocation fault is already selected".into());
        }
        self.p0_s1_allocation_fault = Some(fault);
        let result = self.execute_with_p0_s1_profile(func_id, args, profile);
        // A refusal before arena construction must not arm a later invocation.
        self.p0_s1_allocation_fault = None;
        result
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_observed_zero_words_for_test(&self) -> u64 {
        self.p0_s1_observed_zero_words
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_metadata_allocation_trace_for_test(
        &self,
    ) -> crate::lir::types::P0S1MetadataAllocationTrace {
        self.p0_s1_metadata_allocation_trace
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_store_allocation_trace_for_test(
        &self,
    ) -> Option<crate::lir::types::P0S1StoreAllocationTrace> {
        self.p0_s1_store_allocation_trace
    }

    fn call_frame(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        let function = self
            .module
            .functions
            .get(func_id)
            .clone()
            .ok_or_else(|| format!("Function {} not found", func_id))?;

        if matches!(
            function.origin,
            crate::lir::function::FunctionOrigin::DropGlue { .. }
                | crate::lir::function::FunctionOrigin::SumDropGlue { .. }
                | crate::lir::function::FunctionOrigin::DictionaryDropGlue { .. }
                | crate::lir::function::FunctionOrigin::RuntimeShim
        ) {
            return Err(format!(
                "InterpreterPhysicalRuntimeFunction: {} is governed by the runtime cleanup oracle",
                function.name
            ));
        }

        if args.len() != function.abi_signature.params.len() {
            return Err(format!(
                "ABI mismatch: expected {} args, got {}",
                function.abi_signature.params.len(),
                args.len()
            ));
        }

        let frame_id = FrameId::from_u32(self.next_frame);
        self.next_frame += 1;
        let mut frame = InterpreterFrame::new(frame_id, func_id);

        let entry_block = function
            .entry_block
            .clone()
            .ok_or_else(|| "Function has no entry block".to_string())?;
        let entry_params = &function.blocks[entry_block].params;

        for (param, arg) in entry_params.iter().zip(args.iter()) {
            frame.values[*param] = Some(arg.clone());
        }

        let result = self.execute_block(function, entry_block, &mut frame);
        // A scalar P0 invocation has no pre-entry sequence disposition to
        // restore. Only the root frame ends this arena on terminal failure;
        // nested exact failure-site cleanups run first. No ordinary fuel is used.
        if result.is_err()
            && self.call_depth == 1
            && let Some(store) = self.p0_s1.as_mut()
        {
            store.discharge_all();
        }
        for (_, handle) in frame.stack_environments.iter() {
            if let Some(handle) = handle {
                self.expire_stack_environment(*handle)?;
            }
        }
        result
    }

    // A private event vector is prepaid before entry. Never let a push grow
    // it, including final host root disposal after the private call returns.
    fn ensure_ownership_event_capacity(
        events: &Vec<OwnershipEvent>,
        private: bool,
        additional: usize,
    ) -> Result<(), String> {
        if private && additional > events.capacity() - events.len() {
            return Err("P0-S1 ownership event reserve exhausted".into());
        }
        Ok(())
    }

    fn push_ownership_event(
        events: &mut Vec<OwnershipEvent>,
        event: OwnershipEvent,
        private: bool,
    ) -> Result<(), String> {
        Self::ensure_ownership_event_capacity(events, private, 1)?;
        events.push(event);
        Ok(())
    }

    fn expire_stack_environment(&mut self, handle: EnvironmentHandle) -> Result<(), String> {
        if let Some(environment) = self.heap.environments.get_mut(handle)
            && matches!(environment.storage, EnvironmentStorage::Stack { .. })
            && environment.alive
        {
            let (site, slot) = match environment.storage {
                EnvironmentStorage::Stack { slot, .. } => (environment.site, slot),
                _ => unreachable!(),
            };
            Self::ensure_ownership_event_capacity(
                &self.ownership_events,
                self.module.private_p0_s1.is_some(),
                1,
            )?;
            environment.alive = false;
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::StackEnvironmentInvalidated { site, slot },
                self.module.private_p0_s1.is_some(),
            )?;
        }
        Ok(())
    }

    pub fn release_root(&mut self, value: &RuntimeValue) -> Result<(), String> {
        let RuntimeValue::Environment(handle) = value else {
            return Err("only managed environment results can be released as roots".into());
        };
        let position = self
            .live_root_tokens
            .iter()
            .position(|candidate| candidate == handle)
            .ok_or_else(|| format!("environment {handle:?} is not a live root token"))?;
        if self.module.private_p0_s1.is_some() {
            // A refused release must retain the caller's root token and RC state.
            self.release_handle(*handle)?;
            self.live_root_tokens.remove(position);
            return Ok(());
        }
        self.live_root_tokens.remove(position);
        self.release_handle(*handle)
    }

    pub fn is_live_root(&self, value: &RuntimeValue) -> bool {
        matches!(value, RuntimeValue::Environment(handle) if self.live_root_tokens.contains(handle))
    }

    pub fn ownership_summary(&self) -> OwnershipSummary {
        let live_heap_objects = self
            .heap
            .environments
            .values()
            .filter(|environment| {
                environment.alive && environment.storage == EnvironmentStorage::RcHeap
            })
            .count();
        OwnershipSummary {
            live_heap_objects,
            total_allocations: self
                .ownership_events
                .iter()
                .filter(|event| matches!(event, OwnershipEvent::HeapEnvironmentAllocated { .. }))
                .count(),
            total_destructions: self
                .ownership_events
                .iter()
                .filter(|event| matches!(event, OwnershipEvent::EnvironmentDestroyed { .. }))
                .count(),
            live_root_tokens: self.live_root_tokens.len(),
        }
    }

    pub fn finish(&self) -> Result<OwnershipSummary, FinishError> {
        if !self.live_root_tokens.is_empty() {
            return Err(FinishError::LiveRootTokens(self.live_root_tokens.clone()));
        }
        let leaked = self
            .heap
            .environments
            .iter()
            .filter_map(|(handle, environment)| {
                (environment.alive && environment.storage == EnvironmentStorage::RcHeap)
                    .then_some(handle)
            })
            .collect::<Vec<_>>();
        if !leaked.is_empty() {
            return Err(FinishError::LeakedHeapObjects(leaked));
        }
        let dangling_stack = self
            .heap
            .environments
            .iter()
            .filter_map(|(handle, environment)| {
                (environment.alive
                    && matches!(environment.storage, EnvironmentStorage::Stack { .. }))
                .then_some(handle)
            })
            .collect::<Vec<_>>();
        if !dangling_stack.is_empty() {
            return Err(FinishError::DanglingStackReferences(dangling_stack));
        }
        Ok(self.ownership_summary())
    }

    fn release_handle(&mut self, handle: EnvironmentHandle) -> Result<(), String> {
        if let Some(source) = &self.module.private_p0_s1 {
            let environment = self
                .heap
                .environments
                .get_mut(handle)
                .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
            match environment.storage {
                EnvironmentStorage::Static => return Ok(()),
                EnvironmentStorage::Stack { .. } => {
                    return Err("borrowed stack environments cannot be released".into());
                }
                EnvironmentStorage::RcHeap => {}
            }
            // The owned source plan, already replayed at validation, authorizes
            // copied scalar/Unit payloads. A physical layout alone does not.
            let closure = source
                .copy_only_rc_layout(environment.layout)
                .ok_or_else(|| {
                    "private RC release has no copy-only source authority".to_string()
                })?;
            if !environment.alive || environment.strong_count == 0 {
                return Err("Environment released after destruction".into());
            }
            if environment.captures.len() != closure.scalar_representations.len() + 1
                || !matches!(environment.captures.first(), Some(RuntimeValue::Function(code)) if *code == closure.function)
                || environment
                    .captures
                    .iter()
                    .skip(1)
                    .any(|v| !matches!(v, RuntimeValue::I64(_)))
            {
                return Err("private RC release payload differs from its source plan".into());
            }
            // Check the complete release event batch before changing RC state.
            Self::ensure_ownership_event_capacity(
                &self.ownership_events,
                true,
                if environment.strong_count == 1 { 3 } else { 1 },
            )?;
            environment.strong_count -= 1;
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::Released { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
            if environment.strong_count == 0 {
                environment.alive = false;
                // Transfer and drop the actual Vec; no cleanup clone or retained
                // capture buffer remains in this destroyed diagnostic record.
                drop(std::mem::take(&mut environment.captures));
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::DropBegin { object: handle },
                    self.module.private_p0_s1.is_some(),
                )?;
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::EnvironmentDestroyed { object: handle },
                    self.module.private_p0_s1.is_some(),
                )?;
            }
            return Ok(());
        }
        let (layout, captures, reached_zero) = {
            let environment = self
                .heap
                .environments
                .get_mut(handle)
                .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
            match environment.storage {
                EnvironmentStorage::Static => return Ok(()),
                EnvironmentStorage::Stack { .. } => {
                    return Err("borrowed stack environments cannot be released".into());
                }
                EnvironmentStorage::RcHeap => {}
            }
            if !environment.alive || environment.strong_count == 0 {
                return Err("Environment released after destruction".to_string());
            }
            environment.strong_count -= 1;
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::Released { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
            let reached_zero = environment.strong_count == 0;
            if reached_zero {
                environment.alive = false;
            }
            (
                environment.layout,
                environment.captures.clone(),
                reached_zero,
            )
        };

        if reached_zero {
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::DropBegin { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
            let actions = self
                .module
                .closure_planning
                .drop_plan(layout)
                .map(|plan| plan.actions.clone())
                .unwrap_or_default();
            for action in actions {
                match action {
                    crate::lir::types::DropAction::ReleaseField { field } => {
                        let runtime_index = self
                            .module
                            .closure_planning
                            .logical_capture_for_field(layout, field)
                            .ok_or_else(|| {
                                format!("drop field {} has no logical capture", field.as_u32())
                            })? as usize;
                        let value = captures.get(runtime_index).ok_or_else(|| {
                            format!(
                                "drop plan field {} is absent from environment {handle:?}",
                                field.as_u32()
                            )
                        })?;
                        let RuntimeValue::Environment(captured) = value else {
                            return Err(format!(
                                "drop plan field {} is not a managed environment",
                                field.as_u32()
                            ));
                        };
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::ReleaseField {
                                parent: handle,
                                field,
                                child: *captured,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        self.release_handle(*captured)?;
                    }
                }
            }
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::EnvironmentDestroyed { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
        }
        Ok(())
    }

    fn bind_owned_values(
        function: &LirFunction,
        values: &[ValueId],
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        for &value in values {
            let metadata = &function.values[value];
            if !matches!(
                metadata.ownership,
                crate::lir::function::ValueOwnership::Owned { .. }
            ) {
                continue;
            }
            let atom = metadata
                .ownership_atom
                .expand()
                .ok_or_else(|| format!("owned runtime value {value:?} has no logical atom"))?;
            if frame.values[value].is_none() {
                return Err(format!("owned runtime value {value:?} is uninitialized"));
            }
            frame.owned_values[atom] = Some(value);
        }
        Ok(())
    }

    fn cleanup_failed_instruction(
        &mut self,
        function: &LirFunction,
        block: BlockId,
        instruction: InstId,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        if self.module.private_p0_s1.is_some() {
            return self.execute_private_cleanup(
                function,
                FailureSite::Instruction { block, instruction },
                false,
                frame,
            );
        }
        let report = self
            .ownership_report
            .function(frame.function)
            .ok_or_else(|| "interpreter function has no validated ownership report".to_string())?;
        let site = FailureSite::Instruction { block, instruction };
        let Some(cleanup) = report
            .failure_sites()
            .iter()
            .find(|cleanup| cleanup.site() == site)
        else {
            // Infallible-instruction errors are interpreter/contract failures;
            // they do not acquire a recoverable cleanup contract here.
            return Ok(());
        };
        let actions = cleanup.actions().to_vec();
        self.execute_validated_cleanup_actions(function, actions, frame)
    }

    fn cleanup_before_execution(
        &mut self,
        function: &LirFunction,
        site: FailureSite,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        self.execute_private_cleanup(function, site, true, frame)
    }

    fn execute_private_cleanup(
        &mut self,
        function: &LirFunction,
        site: FailureSite,
        before_execution: bool,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        // Validate the complete immutable plan before mutating any owner. Copy
        // one scalar action at a time, instead of allocating a terminal Vec.
        let (row_index, count) = {
            let report = self
                .ownership_report
                .function(frame.function)
                .ok_or_else(|| "private cleanup has no ownership report".to_string())?;
            let (index, actions): (usize, &[CleanupAction]) = if before_execution {
                let (index, row) = report
                    .pre_execution_sites()
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.site == site)
                    .ok_or_else(|| {
                        "private budget boundary has no exact pre-execution cleanup".to_string()
                    })?;
                (index, row.actions.as_slice())
            } else {
                let Some((index, row)) = report
                    .failure_sites()
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.site() == site)
                else {
                    // An infallible-instruction contract error has no handled
                    // failure plan, just as in the ordinary interpreter.
                    return Ok(());
                };
                (index, row.actions())
            };
            if actions
                .iter()
                .any(|action| !matches!(action, CleanupAction::ReleaseAtom(_)))
            {
                return Err("private copy-only cleanup contains an unsupported action".into());
            }
            (index, actions.len())
        };
        for index in 0..count {
            let report = self.ownership_report.function(frame.function).unwrap();
            let action = if before_execution {
                report.pre_execution_sites()[row_index].actions[index]
            } else {
                report.failure_sites()[row_index].actions()[index]
            };
            let CleanupAction::ReleaseAtom(atom) = action else {
                unreachable!();
            };
            let value = frame.owned_values[atom]
                .ok_or_else(|| format!("cleanup atom {atom:?} has no exact runtime binding"))?;
            if function.values[value].ownership_atom.expand() != Some(atom)
                || !matches!(
                    function.values[value].ownership,
                    crate::lir::function::ValueOwnership::Owned { .. }
                )
            {
                return Err(format!("cleanup atom {atom:?} disagrees with {value:?}"));
            }
            match frame.values[value].clone() {
                Some(RuntimeValue::Environment(handle)) => self.release_handle(handle)?,
                Some(RuntimeValue::P0Sequence(handle)) => self
                    .p0_s1
                    .as_mut()
                    .ok_or_else(|| "P0-S1 cleanup has no invocation arena".to_string())?
                    .release(handle)
                    .map_err(|e| e.to_string())?,
                _ => {
                    return Err(format!(
                        "cleanup atom {atom:?} has no live typed owner operand"
                    ));
                }
            }
            frame.values[value] = None;
            frame.owned_values[atom] = None;
        }
        Ok(())
    }

    fn execute_validated_cleanup_actions(
        &mut self,
        function: &LirFunction,
        actions: Vec<CleanupAction>,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        // Raw storage and dictionary instructions are not implemented by the
        // logical interpreter. Refuse their cleanup rather than dropping it.
        if let Some(action) = actions.iter().find(|action| {
            !matches!(
                action,
                CleanupAction::ReleaseAtom(_) | CleanupAction::EndStackLifetime(_)
            )
        }) {
            return Err(format!(
                "unsupported logical interpreter cleanup action {action:?}"
            ));
        }
        for action in actions {
            match action {
                CleanupAction::ReleaseAtom(atom) => {
                    let value = frame.owned_values[atom].ok_or_else(|| {
                        format!("cleanup atom {atom:?} has no exact runtime binding")
                    })?;
                    if function.values[value].ownership_atom.expand() != Some(atom)
                        || !matches!(
                            function.values[value].ownership,
                            crate::lir::function::ValueOwnership::Owned { .. }
                        )
                    {
                        return Err(format!("cleanup atom {atom:?} disagrees with {value:?}"));
                    }
                    match frame.values[value].clone() {
                        Some(RuntimeValue::Environment(handle)) => self.release_handle(handle)?,
                        Some(RuntimeValue::P0Sequence(handle)) => self
                            .p0_s1
                            .as_mut()
                            .ok_or_else(|| "P0-S1 cleanup has no invocation arena".to_string())?
                            .release(handle)
                            .map_err(|e| e.to_string())?,
                        _ => {
                            return Err(format!(
                                "cleanup atom {atom:?} has no live typed owner operand"
                            ));
                        }
                    }
                    frame.values[value] = None;
                    frame.owned_values[atom] = None;
                }
                CleanupAction::EndStackLifetime(slot) => {
                    let handle = frame.stack_environments[slot].ok_or_else(|| {
                        format!("cleanup stack slot {slot:?} has no runtime binding")
                    })?;
                    if !self.heap.environments[handle].alive {
                        return Err(format!("cleanup stack slot {slot:?} already expired"));
                    }
                    self.expire_stack_environment(handle)?;
                    frame.stack_environments[slot] = None;
                }
                _ => unreachable!("unsupported cleanup actions refused before execution"),
            }
        }
        Ok(())
    }

    fn execute_block(
        &mut self,
        function: &LirFunction,
        mut current_block: BlockId,
        frame: &mut InterpreterFrame,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        loop {
            let block = function
                .blocks
                .get(current_block)
                .clone()
                .ok_or_else(|| "Block not found".to_string())?;

            Self::bind_owned_values(function, &block.params, frame)?;
            // Execute instructions. A recoverable error unwinds the exact
            // validated failure frame before propagating to the caller.
            for &inst_id in &block.instructions {
                if let Err(error) = self.consume_step() {
                    if self.module.private_p0_s1.is_some() {
                        self.cleanup_before_execution(
                            function,
                            FailureSite::Instruction {
                                block: current_block,
                                instruction: inst_id,
                            },
                            frame,
                        )?;
                    }
                    return Err(error);
                }
                // Depth refusal occurs before the callee accepts consuming
                // arguments. Use the validated caller frame before commitment.
                if self.module.private_p0_s1.is_some()
                    && matches!(
                        function.instructions[inst_id].operation,
                        Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
                    )
                    && self.call_depth >= self.limits.max_call_depth
                {
                    self.cleanup_before_execution(
                        function,
                        FailureSite::Instruction {
                            block: current_block,
                            instruction: inst_id,
                        },
                        frame,
                    )?;
                    return Err(format!(
                        "InterpreterRecursionLimit: maximum call depth {} exceeded",
                        self.limits.max_call_depth
                    ));
                }
                if let Err(error) = self.execute_instruction(function, inst_id, frame) {
                    self.cleanup_failed_instruction(function, current_block, inst_id, frame)
                        .map_err(|cleanup| {
                            format!("{error}; interpreter cleanup failed: {cleanup}")
                        })?;
                    return Err(error);
                }
                Self::bind_owned_values(function, &function.instructions[inst_id].results, frame)?;
            }

            // Execute terminator
            let term_data = function.blocks[current_block]
                .terminator
                .as_ref()
                .clone()
                .ok_or_else(|| "Block has no terminator".to_string())?;

            if let Err(error) = self.consume_step() {
                if self.module.private_p0_s1.is_some() {
                    self.cleanup_before_execution(
                        function,
                        FailureSite::Terminator {
                            block: current_block,
                        },
                        frame,
                    )?;
                }
                return Err(error);
            }
            match &term_data.operation {
                Terminator::Return { values } => {
                    let mut rets = SmallVec::new();
                    for vid in values {
                        rets.push(
                            frame.values[*vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized SSA value returned".to_string())?,
                        );
                    }
                    return Ok(rets);
                }
                Terminator::Jump { target, args } => {
                    let target_params = &function.blocks[*target].params;
                    if args.len() != target_params.len() {
                        return Err("Jump argument count mismatch".to_string());
                    }

                    let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                    for arg_vid in args {
                        resolved_args.push(
                            frame.values[*arg_vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized jump arg".to_string())?,
                        );
                    }

                    for (param, arg) in target_params.iter().zip(resolved_args.into_iter()) {
                        frame.values[*param] = Some(arg);
                    }

                    current_block = *target;
                }
                Terminator::Branch {
                    condition,
                    then_target,
                    then_args,
                    else_target,
                    else_args,
                } => {
                    let cond_val = frame.values[*condition]
                        .clone()
                        .ok_or_else(|| "Uninitialized branch condition".to_string())?;

                    let cond = match cond_val {
                        RuntimeValue::I64(v) => v != 0,
                        RuntimeValue::Poison(r) => {
                            return Err(format!("PoisonedBranchCondition: {:?}", r));
                        }
                        _ => return Err(format!("InvalidBranchCondition: {:?}", cond_val)),
                    };

                    let (target, args) = if cond {
                        (then_target, then_args)
                    } else {
                        (else_target, else_args)
                    };

                    let target_params = &function.blocks[*target].params;
                    let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                    for arg_vid in args {
                        resolved_args.push(
                            frame.values[*arg_vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized branch arg".to_string())?,
                        );
                    }

                    for (param, arg) in target_params.iter().zip(resolved_args.into_iter()) {
                        frame.values[*param] = Some(arg);
                    }

                    current_block = *target;
                }
                Terminator::Trap { code } => {
                    return Err(format!("Trap {}", code));
                }
                Terminator::AbortInvalidSumTag {
                    layout,
                    observed_tag,
                } => {
                    let tag = frame.values[*observed_tag]
                        .clone()
                        .ok_or_else(|| "Uninitialized corrupt sum tag".to_string())?
                        .as_i64()?;
                    return Err(format!(
                        "CorruptedRuntimeInvariant: materialized sum {layout:?} has tag {tag}"
                    ));
                }
                Terminator::Unreachable => {
                    return Err("Reached unreachable code".to_string());
                }
                Terminator::Switch {
                    discriminant,
                    arms,
                    default_target,
                    default_args,
                } => {
                    let tag = frame.values[*discriminant]
                        .clone()
                        .ok_or_else(|| "Uninitialized switch discriminant".to_string())?
                        .as_i64()?;
                    let selected = u64::try_from(tag)
                        .ok()
                        .and_then(|tag| arms.iter().find(|arm| arm.value == tag));
                    let (target, args) = selected
                        .map(|arm| (&arm.target, &arm.args))
                        .unwrap_or((default_target, default_args));
                    let target_params = &function.blocks[*target].params;
                    if args.len() != target_params.len() {
                        return Err("Switch argument count mismatch".to_string());
                    }
                    let resolved = args
                        .iter()
                        .map(|argument| {
                            frame.values[*argument]
                                .clone()
                                .ok_or_else(|| "Uninitialized switch argument".to_string())
                        })
                        .collect::<Result<SmallVec<[RuntimeValue; 4]>, _>>()?;
                    for (parameter, value) in target_params.iter().zip(resolved) {
                        frame.values[*parameter] = Some(value);
                    }
                    current_block = *target;
                }
            }
        }
    }

    fn evaluate_integer_primitive(
        &self,
        primitive: crate::pcg::primitive::PrimitiveId,
        operands: &[i64],
        division_operation: bool,
    ) -> Result<RuntimeValue, String> {
        let operands = operands
            .iter()
            .map(|value| Some(PrimitiveConstant::I64(*value)))
            .collect::<Vec<_>>();
        primitive_result_as_runtime(
            evaluate_primitive_constant(
                primitive,
                &operands,
                &PrimitiveEvaluationContext {
                    target: self.module.selected_target.compact_fingerprint(),
                    integer_semantics: IntegerSemantics::ExactI64,
                    float_semantics: FloatSemantics::Unsupported,
                },
            ),
            division_operation,
        )
    }

    fn execute_instruction(
        &mut self,
        function: &LirFunction,
        inst_id: InstId,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        let inst_data = function
            .instructions
            .get(inst_id)
            .clone()
            .ok_or_else(|| "Instruction not found".to_string())?;

        match &inst_data.operation {
            Instruction::P0Project { values, owner, .. } => {
                if let Some(owner) = owner {
                    let Some(RuntimeValue::P0Sequence(handle)) = frame.values[*owner].clone()
                    else {
                        return Err("P0-S1 taking selection has no runtime owner".into());
                    };
                    self.p0_s1
                        .as_ref()
                        .ok_or_else(|| "P0-S1 profile was not selected".to_string())?
                        .length(handle)
                        .map_err(|e| e.to_string())?;
                }
                for (&input, &result) in values.iter().zip(&inst_data.results) {
                    frame.values[result] = Some(
                        frame.values[input]
                            .clone()
                            .ok_or_else(|| "P0-S1 whole-field operand missing".to_string())?,
                    );
                }
                if let Some(owner) = owner {
                    if let Some(atom) = function.values[*owner].ownership_atom.expand() {
                        frame.owned_values[atom] = None;
                    }
                    frame.values[*owner] = None;
                }
            }
            Instruction::P0S1 { operation, input } => {
                use crate::lir::types::P0S1Operation as P;
                if *operation == P::NewZero {
                    let length = unary_i64_operand(frame, *input)?;
                    // Initialization is charged to this explicitly selected
                    // profile. The ordinary instruction step remains unchanged.
                    let handle = self
                        .p0_s1
                        .as_mut()
                        .ok_or_else(|| "P0-S1 profile was not selected".to_string())?
                        .new_zero(length)
                        .map_err(|e| format!("P0-S1 status {}: {e}", e.status()))?;
                    #[cfg(test)]
                    {
                        // Observe the real backing cells, without allocating a
                        // mirror buffer or adding publication/cleanup authority.
                        let words = self
                            .p0_s1
                            .as_ref()
                            .unwrap()
                            .initialized_words_for_test(handle)
                            .map_err(|e| e.to_string())?;
                        assert!(words.iter().all(|word| *word == 0));
                        self.p0_s1_observed_zero_words += words.len() as u64;
                    }
                    frame.values[inst_data.results[0]] = Some(RuntimeValue::P0Sequence(handle));
                } else {
                    let Some(RuntimeValue::P0Sequence(handle)) = frame.values[*input].clone()
                    else {
                        return Err("P0-S1 runtime carrier mismatch".into());
                    };
                    let store = self
                        .p0_s1
                        .as_mut()
                        .ok_or_else(|| "P0-S1 profile was not selected".to_string())?;
                    match operation {
                        P::Length => {
                            frame.values[inst_data.results[0]] = Some(RuntimeValue::I64(
                                store.length(handle).map_err(|e| e.to_string())?,
                            ))
                        }
                        P::Transfer => {
                            store.length(handle).map_err(|e| e.to_string())?;
                            frame.values[inst_data.results[0]] =
                                Some(RuntimeValue::P0Sequence(handle));
                        }
                        P::Drop => store.release(handle).map_err(|e| e.to_string())?,
                        P::NewZero => unreachable!(),
                    }
                    if matches!(operation, P::Drop | P::Transfer) {
                        if let Some(atom) = function.values[*input].ownership_atom.expand() {
                            frame.owned_values[atom] = None;
                        }
                        frame.values[*input] = None;
                    }
                }
            }
            Instruction::Poison { reason, .. } => {
                let res = inst_data.results[0];
                frame.values[res] = Some(RuntimeValue::Poison(reason.clone()));
            }
            Instruction::ConstructSum {
                layout,
                variant,
                payload,
            } => {
                let layout = self
                    .module
                    .materialized_sum_layouts
                    .get(*layout)
                    .ok_or_else(|| format!("missing materialized sum layout {layout:?}"))?;
                if inst_data.results.len() != layout.variant_regions[1].component_range.end {
                    return Err("ConstructSum result shape mismatch".into());
                }
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::I64(i64::from(variant.tag())));
                let active = &layout.variant_regions[variant.ordinal()];
                if payload.len() != active.component_range.len() {
                    return Err("ConstructSum payload shape mismatch".into());
                }
                for (result_index, result) in inst_data.results.iter().copied().enumerate().skip(1)
                {
                    if active.component_range.contains(&result_index) {
                        let payload_index = result_index - active.component_range.start;
                        frame.values[result] = frame.values[payload[payload_index]].clone();
                    } else {
                        let inactive = 1 - variant.ordinal();
                        let slot = result_index
                            .saturating_sub(layout.variant_regions[inactive].component_range.start);
                        frame.values[result] =
                            Some(RuntimeValue::Poison(PoisonReason::InactiveSumPayload {
                                variant: inactive as u32,
                                slot: slot as u16,
                            }));
                    }
                }
            }
            Instruction::IConst { value } => {
                let res = inst_data.results[0];
                frame.values[res] = Some(RuntimeValue::I64(*value));
            }
            Instruction::IAddChecked { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64AddChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IAddWrapping { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64AddWrapping,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IAddSaturating { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64AddSaturating,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::ISubChecked { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64SubChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::ISubWrapping { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64SubWrapping,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::ISubSaturating { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64SubSaturating,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IMulChecked { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64MulChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IMulWrapping { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64MulWrapping,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IMulSaturating { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64MulSaturating,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::INegChecked { value }
            | Instruction::INegWrapping { value }
            | Instruction::INegSaturating { value } => {
                let operand = unary_i64_operand(frame, *value)?;
                let primitive = match &inst_data.operation {
                    Instruction::INegChecked { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64NegChecked
                    }
                    Instruction::INegWrapping { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64NegWrapping
                    }
                    Instruction::INegSaturating { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64NegSaturating
                    }
                    _ => unreachable!(),
                };
                frame.values[inst_data.results[0]] =
                    Some(self.evaluate_integer_primitive(primitive, &[operand], false)?);
            }
            Instruction::IDivChecked { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64DivChecked,
                    &[left, right],
                    true,
                )?);
            }
            Instruction::IModChecked { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64ModChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IShiftLeftChecked { value, count }
            | Instruction::IShiftRightChecked { value, count } => {
                let (value, count) = binary_i64_operands(frame, *value, *count)?;
                let primitive = match &inst_data.operation {
                    Instruction::IShiftLeftChecked { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64ShiftLeftChecked
                    }
                    Instruction::IShiftRightChecked { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64ShiftRightChecked
                    }
                    _ => unreachable!(),
                };
                frame.values[inst_data.results[0]] =
                    Some(self.evaluate_integer_primitive(primitive, &[value, count], false)?);
            }
            Instruction::ICmp { cond, lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                let primitive = match cond {
                    crate::lir::inst::IntCondition::Eq => crate::pcg::primitive::PrimitiveId::I64Eq,
                    crate::lir::inst::IntCondition::Ne => crate::pcg::primitive::PrimitiveId::I64Ne,
                    crate::lir::inst::IntCondition::Lt => crate::pcg::primitive::PrimitiveId::I64Lt,
                    crate::lir::inst::IntCondition::Le => crate::pcg::primitive::PrimitiveId::I64Le,
                    crate::lir::inst::IntCondition::Gt => crate::pcg::primitive::PrimitiveId::I64Gt,
                    crate::lir::inst::IntCondition::Ge => crate::pcg::primitive::PrimitiveId::I64Ge,
                };
                frame.values[inst_data.results[0]] =
                    Some(self.evaluate_integer_primitive(primitive, &[left, right], false)?);
            }
            Instruction::CallStatic {
                function: callee_id,
                args,
            } => {
                let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                for arg_vid in args {
                    resolved_args.push(
                        frame.values[*arg_vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized call arg".to_string())?,
                    );
                }

                let rets = self.call(*callee_id, &resolved_args)?;

                if rets.len() != inst_data.results.len() {
                    return Err("Call return count mismatch".to_string());
                }

                for (res_vid, ret_val) in inst_data.results.iter().zip(rets.into_iter()) {
                    frame.values[*res_vid] = Some(ret_val);
                }
            }
            Instruction::FunctionRef {
                function: target_fn,
            } => {
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Function(*target_fn));
            }
            Instruction::StaticDictionaryRef { dictionary } => {
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::StaticDictionary(*dictionary));
            }
            Instruction::LoadDictionaryMethod {
                dictionary,
                schema,
                method,
                ..
            } => {
                let RuntimeValue::StaticDictionary(dictionary) = frame.values[*dictionary]
                    .clone()
                    .ok_or_else(|| "Uninitialized dictionary".to_string())?
                else {
                    return Err("Dictionary method load requires a dictionary value".into());
                };
                let layout = self
                    .module
                    .dictionary_layouts
                    .get(*schema)
                    .ok_or_else(|| "Missing dictionary layout".to_string())?;
                let mapping = layout
                    .methods
                    .iter()
                    .find(|mapping| mapping.logical_ordinal == *method)
                    .ok_or_else(|| "Missing dictionary method mapping".to_string())?;
                let dictionary_data = self
                    .module
                    .static_dictionaries
                    .entries
                    .get(dictionary)
                    .ok_or_else(|| "Missing static dictionary data".to_string())?;
                let method = dictionary_data
                    .methods
                    .iter()
                    .find(|method| method.theory_operation == mapping.theory_operation)
                    .ok_or_else(|| "Missing static dictionary method".to_string())?;
                let environment =
                    if let Some(environment) = self.static_dictionary_environments[dictionary] {
                        environment
                    } else {
                        let environment = self.heap.environments.push(EnvironmentObject {
                            site: crate::lir::ids::ClosureSiteId::from_u32(0),
                            layout: crate::lir::ids::ClosureLayoutId::from_u32(0),
                            storage: EnvironmentStorage::Static,
                            captures: Vec::new(),
                            strong_count: u32::MAX,
                            alive: true,
                        });
                        self.static_dictionary_environments[dictionary] = Some(environment);
                        environment
                    };
                if inst_data.results.len() != 2 {
                    return Err("Dictionary method load must produce a callable pair".into());
                }
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Function(method.function));
                frame.values[inst_data.results[1]] = Some(RuntimeValue::Environment(environment));
            }
            Instruction::MakeEnvironment { plan, captures } => {
                let mut env = Vec::new();
                if self.module.private_p0_s1.is_some() {
                    // Allocation plus its three terminal events must fit before
                    // capture allocation or a newly owned environment is published.
                    Self::ensure_ownership_event_capacity(&self.ownership_events, true, 4)?;
                    let reserve = self
                        .p0_s1_reserve
                        .as_mut()
                        .ok_or_else(|| "P0-S1 private environment reserve missing".to_string())?;
                    if reserve.environments == 0 || reserve.capture_values < captures.len() {
                        return Err(
                            "P0-S1 private acquisition exceeds its admitted source bound".into(),
                        );
                    }
                    // Cumulative capture requests are part of the entry setup
                    // debit. No old Vec capacity is assumed free or recycled.
                    reserve.environments -= 1;
                    reserve.capture_values -= captures.len();
                    env.try_reserve_exact(captures.len())
                        .map_err(|_| "P0-S1 capture allocation failed".to_string())?;
                }
                for vid in captures {
                    env.push(
                        frame.values[*vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized capture".to_string())?,
                    );
                }

                if let Some(source) = &self.module.private_p0_s1 {
                    let closure = source
                        .closure(*plan)
                        .ok_or_else(|| "private closure source plan missing".to_string())?;
                    if env.len() != closure.scalar_representations.len() + 1
                        || !matches!(env.first(), Some(RuntimeValue::Function(code)) if *code == closure.function)
                    {
                        return Err("private closure code/capture acquisition differs".into());
                    }
                    let handle = if closure.storage == EnvironmentStorageClass::Static {
                        if let Some(handle) = self
                            .static_environments
                            .get(*plan)
                            .and_then(|handle| *handle)
                        {
                            if self.heap.environments[handle].captures != env {
                                return Err("private static context changed its actual code".into());
                            }
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                site: closure.site,
                                layout: closure.layout,
                                storage: EnvironmentStorage::Static,
                                captures: env,
                                strong_count: u32::MAX,
                                alive: true,
                            });
                            self.static_environments[*plan] = Some(handle);
                            handle
                        }
                    } else {
                        let handle = self.heap.environments.push(EnvironmentObject {
                            site: closure.site,
                            layout: closure.layout,
                            storage: EnvironmentStorage::RcHeap,
                            captures: env,
                            strong_count: 1,
                            alive: true,
                        });
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::HeapEnvironmentAllocated {
                                site: closure.site,
                                object: handle,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        handle
                    };
                    frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
                    return Ok(());
                }
                let closure_plan = self
                    .module
                    .closure_planning
                    .plans
                    .get(*plan)
                    .cloned()
                    .ok_or_else(|| format!("Missing closure plan {}", plan.as_u32()))?;
                if self
                    .module
                    .closure_planning
                    .layouts
                    .get(closure_plan.layout)
                    .is_none()
                {
                    return Err(format!(
                        "Missing closure layout {}",
                        closure_plan.layout.as_u32()
                    ));
                }
                let material_captures = closure_plan
                    .captures
                    .iter()
                    .filter(|capture| !capture.components.is_empty())
                    .count();
                if env.len() != material_captures + 1 {
                    return Err(format!(
                        "Environment plan {} expects code plus {} logical captures, got {} values",
                        plan.as_u32(),
                        material_captures,
                        env.len()
                    ));
                }
                let handle = match closure_plan.storage {
                    EnvironmentStorageClass::Static | EnvironmentStorageClass::None => {
                        if let Some(handle) = self
                            .static_environments
                            .get(*plan)
                            .and_then(|handle| *handle)
                        {
                            if self.heap.environments[handle].captures != env {
                                return Err(format!(
                                    "Static closure plan {} was initialized with different captures",
                                    plan.as_u32()
                                ));
                            }
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                site: closure_plan.site,
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Static,
                                captures: env,
                                strong_count: u32::MAX,
                                alive: true,
                            });
                            self.static_environments[*plan] = Some(handle);
                            handle
                        }
                    }
                    EnvironmentStorageClass::StackCandidate => {
                        let slot = self
                            .module
                            .closure_planning
                            .stack_slot(
                                function.source_def_id().ok_or_else(|| {
                                    "generated function cannot own a stack environment".to_string()
                                })?,
                                closure_plan.site,
                            )
                            .ok_or_else(|| {
                                format!(
                                    "Stack candidate {} has no fixed frame slot in {:?}",
                                    closure_plan.site.as_u32(),
                                    function.source_def_id()
                                )
                            })?;
                        let existing = frame
                            .stack_environments
                            .get(slot)
                            .and_then(|handle| *handle);
                        let handle = if let Some(handle) = existing {
                            if self.heap.environments[handle].alive {
                                return Err(format!(
                                    "Fixed stack environment slot {} reused while live",
                                    slot.as_u32()
                                ));
                            }
                            self.heap.environments[handle] = EnvironmentObject {
                                site: closure_plan.site,
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Stack {
                                    frame: frame.id,
                                    slot,
                                },
                                captures: env,
                                strong_count: 0,
                                alive: true,
                            };
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                site: closure_plan.site,
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Stack {
                                    frame: frame.id,
                                    slot,
                                },
                                captures: env,
                                strong_count: 0,
                                alive: true,
                            });
                            frame.stack_environments[slot] = Some(handle);
                            handle
                        };
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::StackEnvironmentInitialized {
                                site: closure_plan.site,
                                slot,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        handle
                    }
                    EnvironmentStorageClass::RcHeap => {
                        let handle = self.heap.environments.push(EnvironmentObject {
                            site: closure_plan.site,
                            layout: closure_plan.layout,
                            storage: EnvironmentStorage::RcHeap,
                            captures: env,
                            strong_count: 1,
                            alive: true,
                        });
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::HeapEnvironmentAllocated {
                                site: closure_plan.site,
                                object: handle,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        for (capture_index, capture) in closure_plan
                            .captures
                            .iter()
                            .filter(|capture| !capture.components.is_empty())
                            .enumerate()
                        {
                            if let Some(component) = capture.components.iter().find(|component| {
                                component.ownership == crate::lir::types::FieldOwnership::Owned
                            }) {
                                let operand = captures[capture_index + 1];
                                frame.values[operand] = None;
                                Self::push_ownership_event(
                                    &mut self.ownership_events,
                                    OwnershipEvent::CaptureTransferred {
                                        object: handle,
                                        field: component.field,
                                    },
                                    self.module.private_p0_s1.is_some(),
                                )?;
                            }
                        }
                        handle
                    }
                };

                frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
            }
            Instruction::LoadCapture {
                environment,
                capture,
            } => {
                let env_val = frame.values[*environment]
                    .clone()
                    .ok_or_else(|| "Missing environment parameter".to_string())?;
                if let RuntimeValue::Environment(handle) = env_val {
                    let env_obj = self
                        .heap
                        .environments
                        .get(handle)
                        .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                    if !env_obj.alive {
                        return Err("Environment reference outlived its stack frame".to_string());
                    }
                    frame.values[inst_data.results[0]] =
                        Some(env_obj.captures[*capture as usize].clone());
                } else {
                    return Err("Environment is not a RuntimeValue::Environment".to_string());
                }
            }
            Instruction::BorrowProjection { value } => {
                frame.values[inst_data.results[0]] = Some(
                    frame.values[*value]
                        .clone()
                        .ok_or_else(|| "Uninitialized borrow projection".to_string())?,
                );
            }
            Instruction::ConsumeAggregate { consume, values } => {
                let consume = function
                    .ownership_provenance
                    .aggregate_consumes
                    .get(*consume)
                    .ok_or_else(|| "Missing aggregate-consume provenance record".to_string())?;
                if values.len() != inst_data.results.len() {
                    return Err("Aggregate consume result arity mismatch".into());
                }
                let transferred = values
                    .iter()
                    .map(|value| {
                        frame.values[*value]
                            .clone()
                            .ok_or_else(|| "Uninitialized aggregate field".to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                for (&result, value) in inst_data.results.iter().zip(transferred) {
                    frame.values[result] = Some(value);
                }
                if !matches!(
                    consume.plan,
                    crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy
                ) {
                    for value in values {
                        frame.values[*value] = None;
                    }
                }
            }
            Instruction::ConsumeSumVariant { values, .. } => {
                if values.len() != inst_data.results.len() {
                    return Err("Sum consume result arity mismatch".into());
                }
                let transferred = values
                    .iter()
                    .map(|value| {
                        frame.values[*value]
                            .clone()
                            .ok_or_else(|| "Uninitialized active sum field".to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                for (&result, value) in inst_data.results.iter().zip(transferred) {
                    frame.values[result] = Some(value);
                }
                for value in values {
                    frame.values[*value] = None;
                }
            }
            Instruction::TakeOwnedCaptureForDrop { .. }
            | Instruction::TakeOwnedSumFieldForDrop { .. } => {
                return Err(
                    "drop glue is executed by the RC runtime, not the LIR interpreter".into(),
                );
            }
            Instruction::CallIndirect {
                callee,
                signature: _,
                arguments,
            } => {
                let callee_val = frame.values[*callee]
                    .clone()
                    .ok_or_else(|| "Uninitialized callee".to_string())?;
                let function_id = if let RuntimeValue::Function(id) = callee_val {
                    id
                } else {
                    return Err(format!(
                        "Callee is not a function pointer: {:?}",
                        callee_val
                    ));
                };

                let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                for arg_vid in arguments {
                    resolved_args.push(
                        frame.values[*arg_vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized call arg".to_string())?,
                    );
                }

                let rets = self.call(function_id, &resolved_args)?;

                if rets.len() != inst_data.results.len() {
                    return Err("Call return count mismatch".to_string());
                }

                for (res_vid, ret_val) in inst_data.results.iter().zip(rets.into_iter()) {
                    frame.values[*res_vid] = Some(ret_val);
                }
            }
            Instruction::Retain { value } => {
                let RuntimeValue::Environment(handle) = frame.values[*value]
                    .clone()
                    .ok_or_else(|| "Uninitialized retain value".to_string())?
                else {
                    return Err("Retain requires an environment".to_string());
                };
                let environment = self
                    .heap
                    .environments
                    .get_mut(handle)
                    .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                if !environment.alive {
                    return Err("Retain requires a live environment".into());
                }
                if environment.storage == EnvironmentStorage::Static {
                    if inst_data.results.len() != 1 {
                        return Err("Retain must produce exactly one ownership alias".into());
                    }
                    frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
                    return Ok(());
                }
                if environment.storage != EnvironmentStorage::RcHeap {
                    return Err("Retain cannot extend a stack environment lifetime".into());
                }
                Self::ensure_ownership_event_capacity(
                    &self.ownership_events,
                    self.module.private_p0_s1.is_some(),
                    1,
                )?;
                environment.strong_count = environment
                    .strong_count
                    .checked_add(1)
                    .ok_or_else(|| "Environment retain count overflow".to_string())?;
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::Retained { object: handle },
                    self.module.private_p0_s1.is_some(),
                )?;
                if inst_data.results.len() != 1 {
                    return Err("Retain must produce exactly one ownership alias".into());
                }
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
            }
            Instruction::Release { value } => {
                match frame.values[*value]
                    .clone()
                    .ok_or_else(|| "Uninitialized release value".to_string())?
                {
                    RuntimeValue::Environment(handle) => self.release_handle(handle)?,
                    RuntimeValue::P0Sequence(handle) => {
                        self.p0_s1
                            .as_mut()
                            .ok_or_else(|| "P0-S1 discharge has no invocation arena".to_string())?
                            .release(handle)
                            .map_err(|e| e.to_string())?;
                        if let Some(atom) = function.values[*value].ownership_atom.expand() {
                            frame.owned_values[atom] = None;
                        }
                    }
                    _ => return Err("Release requires a typed managed owner".into()),
                }
                frame.values[*value] = None;
            }
            Instruction::EndStackEnvironmentLifetime { slot } => {
                let handle = frame
                    .stack_environments
                    .get(*slot)
                    .and_then(|handle| *handle)
                    .ok_or_else(|| {
                        format!(
                            "stack environment slot {} is not initialized",
                            slot.as_u32()
                        )
                    })?;
                if !self.heap.environments[handle].alive {
                    return Err(format!(
                        "stack environment slot {} ended more than once",
                        slot.as_u32()
                    ));
                }
                self.expire_stack_environment(handle)?;
            }
            _ => return Err(format!("Unsupported instruction {:?}", inst_data.operation)),
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::function::{LirBlock, LirFunction, ValueData, ValueDefinition};
    use crate::lir::ids::{BlockId, LirFunctionId};
    use crate::lir::inst::{Instruction, InstructionData, Terminator, TerminatorData};
    use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};
    use smallvec::smallvec;

    fn nested_managed_environment_module() -> (LirModule, LirFunctionId) {
        use crate::compiler::closure_plan::{
            CallableKind, CaptureMode, CapturePlan, ClosurePlan, EnvironmentSchema,
            EnvironmentSchemaField, EnvironmentStorageClass,
        };
        use crate::compiler::ownership::CaptureOwnershipAction;
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueOwnership};
        use crate::lir::types::{
            AbiResult, DropAction, DropPlan, FieldOwnership, PhysicalClosureLayout, ResultOwnership,
        };
        use crate::pcg::ids::{MonoBinderId, MonoCatId};

        let mut module = LirModule::new();
        let helper_def = DefId::from_u32(0);
        let main_def = DefId::from_u32(1);
        let semantic = ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        };
        let helper_abi = AbiSignature {
            params: smallvec![],
            returns: smallvec![],
        };
        let helper_signature = module.abi_signatures.push(helper_abi.clone());
        let mut helper = LirFunction::new_declared(
            helper_def,
            "nested.helper".into(),
            semantic.clone(),
            helper_abi,
            SourceAnchor::default(),
        );
        let helper_entry = helper.blocks.push(LirBlock::new());
        helper.entry_block = Some(helper_entry);
        helper.blocks[helper_entry].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![],
            },
            provenance: SourceAnchor::default(),
        });
        let helper_id = module.functions.push(helper);
        let outer_helper_def = DefId::from_u32(2);
        let mut outer_helper = LirFunction::new_declared(
            outer_helper_def,
            "nested.outer_helper".into(),
            semantic.clone(),
            module.abi_signatures[helper_signature].clone(),
            SourceAnchor::default(),
        );
        let outer_helper_entry = outer_helper.blocks.push(LirBlock::new());
        outer_helper.entry_block = Some(outer_helper_entry);
        outer_helper.blocks[outer_helper_entry].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![],
            },
            provenance: SourceAnchor::default(),
        });
        let outer_helper_id = module.functions.push(outer_helper);

        let inner_node = MonoCatId::from_u32(0);
        let outer_node = MonoCatId::from_u32(1);
        let inner_site = module.closure_planning.sites.push(inner_node);
        let outer_site = module.closure_planning.sites.push(outer_node);
        let inner_layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields: vec![],
            payload_size: 0,
            payload_alignment: 1,
        });
        let outer_layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields: vec![crate::lir::types::ClosureField {
                capture: crate::lir::ids::CaptureFieldId::from_u32(0),
                representation: module.representations.builtins.managed_environment,
                offset: 0,
                ownership: FieldOwnership::Owned,
            }],
            payload_size: 8,
            payload_alignment: 8,
        });
        let inner_drop = module.closure_planning.drop_plans.push(DropPlan {
            layout: inner_layout,
            actions: vec![],
        });
        module.closure_planning.drop_plan_by_layout[inner_layout] = Some(inner_drop);
        let outer_drop = module.closure_planning.drop_plans.push(DropPlan {
            layout: outer_layout,
            actions: vec![DropAction::ReleaseField {
                field: crate::lir::ids::CaptureFieldId::from_u32(0),
            }],
        });
        module.closure_planning.drop_plan_by_layout[outer_layout] = Some(outer_drop);

        let inner_plan = module.closure_planning.plans.push(ClosurePlan {
            site: inner_site,
            owner: main_def,
            helper: helper_def,
            callable_kind: CallableKind::Closure {
                helper: helper_def,
                entry_signature: Some(helper_signature),
            },
            storage: EnvironmentStorageClass::RcHeap,
            environment_representation: module.representations.builtins.managed_environment,
            layout: inner_layout,
            captures: vec![],
        });
        let outer_plan = module.closure_planning.plans.push(ClosurePlan {
            site: outer_site,
            owner: main_def,
            helper: outer_helper_def,
            callable_kind: CallableKind::Closure {
                helper: outer_helper_def,
                entry_signature: Some(helper_signature),
            },
            storage: EnvironmentStorageClass::RcHeap,
            environment_representation: module.representations.builtins.managed_environment,
            layout: outer_layout,
            captures: vec![CapturePlan {
                binder: MonoBinderId::from_u32(0),
                source_component: 0,
                source_representation: module.representations.builtins.managed_environment,
                stored_representation: module.representations.builtins.managed_environment,
                mode: CaptureMode::Retain,
                location: crate::lir::types::CaptureLocation::EnvironmentField {
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    offset: 0,
                },
                components: vec![crate::compiler::closure_plan::CaptureComponentPlan {
                    source_component: 0,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    offset: 0,
                    representation: module.representations.builtins.managed_environment,
                    ownership: FieldOwnership::Owned,
                }],
            }],
        });
        module.closure_planning.plan_by_node[inner_node] = Some(inner_plan);
        module.closure_planning.plan_by_node[outer_node] = Some(outer_plan);
        let schema_target =
            crate::compiler::target_layout::fingerprint_layout(module.target_data_layout());
        let inner_schema = module
            .closure_planning
            .environment_schemas
            .push(EnvironmentSchema {
                helper: helper_def,
                target: schema_target,
                payload_size: 0,
                payload_alignment: 1,
                fields: vec![],
            });
        module.closure_planning.schema_by_helper[helper_def] = Some(inner_schema);
        module.closure_planning.schema_by_plan[inner_plan] = Some(inner_schema);
        let outer_schema = module
            .closure_planning
            .environment_schemas
            .push(EnvironmentSchema {
                helper: outer_helper_def,
                target: schema_target,
                payload_size: 8,
                payload_alignment: 8,
                fields: vec![EnvironmentSchemaField {
                    logical_capture: 1,
                    binder: MonoBinderId::from_u32(0),
                    source_component: 0,
                    source_representation: module.representations.builtins.managed_environment,
                    stored_representation: module.representations.builtins.managed_environment,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    offset: 0,
                }],
            });
        module.closure_planning.schema_by_helper[outer_helper_def] = Some(outer_schema);
        module.closure_planning.schema_by_plan[outer_plan] = Some(outer_schema);
        module.ownership_planning.captures[inner_plan] = Some(vec![]);
        module.ownership_planning.captures[outer_plan] =
            Some(vec![CaptureOwnershipAction::RetainAndTransfer]);

        let managed = module.representations.builtins.managed_environment;
        let main_abi = AbiSignature {
            params: smallvec![],
            returns: smallvec![
                AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    ownership: ResultOwnership::Produced,
                },
                AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    ownership: ResultOwnership::Produced,
                }
            ],
        };
        let mut main = LirFunction::new_declared(
            main_def,
            "nested.main".into(),
            semantic,
            main_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut main);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let code = builder.append_instruction(
            entry,
            Instruction::FunctionRef {
                function: helper_id,
            },
            &[module.representations.builtins.function_ref],
            &[LirType::FunctionRef],
            SourceAnchor::default(),
        )[0];
        let outer_code = builder.append_instruction(
            entry,
            Instruction::FunctionRef {
                function: outer_helper_id,
            },
            &[module.representations.builtins.function_ref],
            &[LirType::FunctionRef],
            SourceAnchor::default(),
        )[0];
        let inner = builder.append_instruction(
            entry,
            Instruction::MakeEnvironment {
                plan: inner_plan,
                captures: smallvec![code],
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            inner,
            ValueOwnership::Owned {
                origin: OwnedOrigin::HeapEnvironment(inner_plan),
            },
        );
        builder.set_environment_origin(inner, Some(EnvironmentOrigin::RcHeap));
        let inner_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(
                managed,
                crate::lir::provenance::OwnershipAtomSource::HeapEnvironment(inner_plan),
            );
        builder.function_mut().values[inner].ownership_atom = Some(inner_atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec![inner],
            managed,
            Some(inner_atom),
        );
        let alias = builder.append_instruction(
            entry,
            Instruction::Retain { value: inner },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            alias,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            },
        );
        builder.set_environment_origin(alias, Some(EnvironmentOrigin::RcHeap));
        let alias_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(managed, crate::lir::provenance::OwnershipAtomSource::Retain);
        builder.function_mut().values[alias].ownership_atom = Some(alias_atom).into();
        let outer = builder.append_instruction(
            entry,
            Instruction::MakeEnvironment {
                plan: outer_plan,
                captures: smallvec![outer_code, alias],
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            outer,
            ValueOwnership::Owned {
                origin: OwnedOrigin::HeapEnvironment(outer_plan),
            },
        );
        builder.set_environment_origin(outer, Some(EnvironmentOrigin::RcHeap));
        let outer_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(
                managed,
                crate::lir::provenance::OwnershipAtomSource::HeapEnvironment(outer_plan),
            );
        builder.function_mut().values[outer].ownership_atom = Some(outer_atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec![outer],
            managed,
            Some(outer_atom),
        );
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![inner, outer],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let main_id = module.functions.push(main);
        crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
        (module, main_id)
    }

    #[test]
    fn nested_managed_capture_is_destroyed_exactly_once() {
        let (module, main) = nested_managed_environment_module();
        crate::lir::validator::LirValidator::validate(&module).unwrap();
        let drop_glue = module
            .functions
            .iter()
            .find_map(|(function, data)| {
                matches!(
                    data.origin,
                    crate::lir::function::FunctionOrigin::DropGlue { .. }
                )
                .then_some(function)
            })
            .unwrap();
        assert!(
            Interpreter::validate(&module)
                .unwrap()
                .call(drop_glue, &[])
                .unwrap_err()
                .contains("InterpreterPhysicalRuntimeFunction")
        );
        let mut interpreter = Interpreter::validate(&module).unwrap();
        let roots = interpreter.execute(main, &[]).unwrap();
        let RuntimeValue::Environment(inner) = roots[0] else {
            panic!("inner result was not an environment")
        };
        let RuntimeValue::Environment(outer) = roots[1] else {
            panic!("outer result was not an environment")
        };
        assert_eq!(interpreter.heap.environments[inner].strong_count, 2);
        assert_eq!(interpreter.heap.environments[outer].strong_count, 1);
        assert!(matches!(
            interpreter.finish(),
            Err(FinishError::LiveRootTokens(_))
        ));

        interpreter.release_root(&roots[1]).unwrap();
        assert_eq!(interpreter.heap.environments[inner].strong_count, 1);
        interpreter.release_root(&roots[0]).unwrap();
        let summary = interpreter.finish().unwrap();
        assert_eq!(
            summary,
            OwnershipSummary {
                live_heap_objects: 0,
                total_allocations: 2,
                total_destructions: 2,
                live_root_tokens: 0,
            }
        );
        assert_eq!(
            interpreter.ownership_events,
            vec![
                OwnershipEvent::HeapEnvironmentAllocated {
                    site: module.closure_planning.plans
                        [crate::lir::ids::ClosurePlanId::from_u32(0)]
                    .site,
                    object: inner,
                },
                OwnershipEvent::Retained { object: inner },
                OwnershipEvent::HeapEnvironmentAllocated {
                    site: module.closure_planning.plans
                        [crate::lir::ids::ClosurePlanId::from_u32(1)]
                    .site,
                    object: outer,
                },
                OwnershipEvent::CaptureTransferred {
                    object: outer,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                },
                OwnershipEvent::Released { object: outer },
                OwnershipEvent::DropBegin { object: outer },
                OwnershipEvent::ReleaseField {
                    parent: outer,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    child: inner,
                },
                OwnershipEvent::Released { object: inner },
                OwnershipEvent::EnvironmentDestroyed { object: outer },
                OwnershipEvent::Released { object: inner },
                OwnershipEvent::DropBegin { object: inner },
                OwnershipEvent::EnvironmentDestroyed { object: inner },
            ]
        );
    }

    #[test]
    fn test_interpreter_jump_semantics() {
        let mut module = LirModule::new();
        let mut func = LirFunction::new_declared(
            DefId::from_u32(0),
            "test_jump".to_string(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![crate::lir::types::AbiParameter {
                    ty: LirType::I64,
                    representation: cranelift_entity::EntityRef::new(0),
                    role: crate::lir::types::AbiParameterRole::User,
                    ownership: crate::lir::types::ParameterOwnership::Trivial,
                }],
                returns: smallvec![crate::lir::types::AbiResult {
                    ty: LirType::I64,
                    representation: cranelift_entity::EntityRef::new(0),
                    ownership: crate::lir::types::ResultOwnership::Trivial,
                }],
            },
            SourceAnchor::default(),
        );

        // Block 0: entry block
        let mut b0 = LirBlock::new();
        let p0 = func.values.push(ValueData {
            definition: ValueDefinition::BlockParameter {
                block: BlockId::from_u32(0),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        b0.params.push(p0);
        let b0_id = func.blocks.push(b0);
        func.entry_block = Some(b0_id);

        // Instruction in block 0: IConst 10
        let res_v0 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(0),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst0 = InstructionData {
            operation: Instruction::IConst { value: 10 },
            results: smallvec![res_v0],
            provenance: SourceAnchor::default(),
        };
        let inst0_id = func.instructions.push(inst0);
        func.blocks[b0_id].instructions.push(inst0_id);

        // Instruction in block 0: IAddWrapping(p0, 10)
        let res_v1 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(1),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst1 = InstructionData {
            operation: Instruction::IAddWrapping {
                lhs: p0,
                rhs: res_v0,
            },
            results: smallvec![res_v1],
            provenance: SourceAnchor::default(),
        };
        let inst1_id = func.instructions.push(inst1);
        func.blocks[b0_id].instructions.push(inst1_id);

        // Block 1: target block
        let mut b1 = LirBlock::new();
        let p1 = func.values.push(ValueData {
            definition: ValueDefinition::BlockParameter {
                block: BlockId::from_u32(1),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        b1.params.push(p1);
        let b1_id = func.blocks.push(b1);

        // Terminator for b0: Jump to b1 with arg res_v1
        func.blocks[b0_id].terminator = Some(TerminatorData {
            operation: Terminator::Jump {
                target: b1_id,
                args: smallvec![res_v1],
            },
            provenance: SourceAnchor::default(),
        });

        // Instruction in block 1: IConst 5
        let res_v2 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(2),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst2 = InstructionData {
            operation: Instruction::IConst { value: 5 },
            results: smallvec![res_v2],
            provenance: SourceAnchor::default(),
        };
        let inst2_id = func.instructions.push(inst2);
        func.blocks[b1_id].instructions.push(inst2_id);

        // Instruction in block 1: IMulWrapping(p1, 5)
        let res_v3 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(3),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst3 = InstructionData {
            operation: Instruction::IMulWrapping {
                lhs: p1,
                rhs: res_v2,
            },
            results: smallvec![res_v3],
            provenance: SourceAnchor::default(),
        };
        let inst3_id = func.instructions.push(inst3);
        func.blocks[b1_id].instructions.push(inst3_id);

        // Terminator for b1: Return res_v3
        func.blocks[b1_id].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![res_v3],
            },
            provenance: SourceAnchor::default(),
        });

        let func_id = module.functions.push(func);

        let mut interpreter = Interpreter::validate(&module).unwrap();

        // Run with arg 2.
        // b0: p0 = 2. res_v1 = 2 + 10 = 12. Jump b1(12).
        // b1: p1 = 12. res_v3 = 12 * 5 = 60. Return 60.
        let rets = interpreter.call(func_id, &[RuntimeValue::I64(2)]).unwrap();
        assert_eq!(rets[0], RuntimeValue::I64(60));

        let mut limited = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_call_depth: 16,
                max_steps: 2,
            },
        )
        .unwrap();
        assert!(
            limited
                .call(func_id, &[RuntimeValue::I64(2)])
                .unwrap_err()
                .contains("InterpreterStepLimit")
        );

        drop(interpreter);
        module.functions[func_id].blocks[b1_id].terminator = None;
        assert!(Interpreter::validate(&module).is_err());
    }

    #[test]
    fn interpreter_recursion_limit_is_deterministic() {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::types::{AbiResult, ResultOwnership};

        let mut module = LirModule::new();
        let representation = module.representations.builtins.machine_i64;
        let provenance = SourceAnchor::default();
        let recursive = LirFunctionId::from_u32(0);
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "interpreter.recursion_limit".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![crate::lir::types::AbiParameter {
                    ty: LirType::I64,
                    representation,
                    role: crate::lir::types::AbiParameterRole::User,
                    ownership: crate::lir::types::ParameterOwnership::Trivial,
                }],
                returns: smallvec![AbiResult {
                    ty: LirType::I64,
                    representation,
                    ownership: ResultOwnership::Trivial,
                }],
            },
            provenance.clone(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let parameter =
            builder.append_block_parameter(entry, representation, LirType::I64, provenance.clone());
        let result = builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: recursive,
                args: smallvec![parameter],
            },
            &[representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![result],
                },
                provenance,
            )
            .unwrap();
        builder.finish().unwrap();
        assert_eq!(module.functions.push(function), recursive);

        let mut interpreter = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_call_depth: 4,
                max_steps: 100,
            },
        )
        .unwrap();
        assert!(
            interpreter
                .call(recursive, &[RuntimeValue::I64(1)])
                .unwrap_err()
                .contains("InterpreterRecursionLimit")
        );
    }

    fn integer_operation(
        operation: fn(ValueId, ValueId) -> Instruction,
        lhs: i64,
        rhs: i64,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::types::{AbiResult, ResultOwnership};

        let mut module = LirModule::new();
        let representation = module.representations.builtins.machine_i64;
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "integer.exception".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![],
                returns: smallvec![AbiResult {
                    ty: LirType::I64,
                    representation,
                    ownership: ResultOwnership::Trivial,
                }],
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let lhs = builder.append_instruction(
            block,
            Instruction::IConst { value: lhs },
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let rhs = builder.append_instruction(
            block,
            Instruction::IConst { value: rhs },
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let result = builder.append_instruction(
            block,
            operation(lhs, rhs),
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder
            .terminate(
                block,
                Terminator::Return {
                    values: smallvec![result],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let function = module.functions.push(function);
        Interpreter::validate(&module).unwrap().call(function, &[])
    }

    #[test]
    fn integer_division_and_remainder_exceptions_are_explicit() {
        let divide = |lhs, rhs| Instruction::IDivChecked { lhs, rhs };
        let remainder = |lhs, rhs| Instruction::IModChecked { lhs, rhs };

        assert_eq!(
            integer_operation(divide, 1, 0).unwrap_err(),
            "Division by zero"
        );
        assert_eq!(
            integer_operation(remainder, 1, 0).unwrap_err(),
            "Modulo by zero"
        );
        assert_eq!(
            integer_operation(divide, i64::MIN, -1).unwrap_err(),
            "Signed division overflow"
        );
        assert_eq!(
            integer_operation(remainder, i64::MIN, -1)
                .unwrap()
                .as_slice(),
            &[RuntimeValue::I64(0)]
        );
    }

    #[test]
    fn exact_integer_instruction_families_remain_distinct() {
        assert_eq!(
            integer_operation(
                |lhs, rhs| Instruction::IAddChecked { lhs, rhs },
                i64::MAX,
                1
            )
            .unwrap_err(),
            "Integer overflow"
        );
        assert_eq!(
            integer_operation(
                |lhs, rhs| Instruction::IAddWrapping { lhs, rhs },
                i64::MAX,
                1
            )
            .unwrap()
            .as_slice(),
            &[RuntimeValue::I64(i64::MIN)]
        );
        assert_eq!(
            integer_operation(
                |lhs, rhs| Instruction::IAddSaturating { lhs, rhs },
                i64::MAX,
                1
            )
            .unwrap()
            .as_slice(),
            &[RuntimeValue::I64(i64::MAX)]
        );
        assert_eq!(
            integer_operation(
                |value, count| Instruction::IShiftLeftChecked { value, count },
                1,
                64
            )
            .unwrap_err(),
            "Invalid shift count"
        );
    }
}
