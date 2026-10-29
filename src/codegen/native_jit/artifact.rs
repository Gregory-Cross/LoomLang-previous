use super::declarations::NativeDeclarations;
use super::emission_validation::NativeCleanupEmissionReport;
#[cfg(test)]
use super::fatal_evidence::{FatalEvidenceEventKind, NativeFatalEvidenceSink};
use super::observation::{
    EVENT_CLEANUP_ACTION_STARTED, EVENT_CLEANUP_CALL_COMPLETED, EVENT_CLEANUP_CALL_ENTERED,
    EVENT_PROOF_ONLY_BOUNDARY, NativeCleanupObserverContext, NativeCleanupTrace,
    NativeObservationMode, validate_trace_shape,
};
use super::runtime::{NativeInvocationContext, NativeRuntimeContext, NativeRuntimeState};
use super::{NativeClosureBorrowPosition, NativeJitError, NativeJitResult};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::backend_legal::FlatMemoryPlan;
use crate::lir::backend_legal::{BackendCleanupValidationReport, BackendLegalRetainedAuthority};
use crate::lir::ids::LirFunctionId;
use crate::lir::ownership_validator::OwnershipValidationReport;
use crate::lir::types::{LirType, ParameterOwnership, ResultOwnership};
use crate::pcg::ids::CallableEntrySignatureId;
use cranelift_entity::SecondaryMap;
use cranelift_jit::JITModule;
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeScalar {
    I64(i64),
    Bool(bool),
}

#[derive(Clone, Copy)]
pub enum NativeArgument<'a> {
    Scalar(NativeScalar),
    Closure(&'a NativeClosureHandle),
    /// Explicit host-to-callee ownership transfer. Borrowed handle arguments
    /// cannot silently satisfy a consumed ABI parameter.
    ConsumedClosure(&'a NativeClosureHandle),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeTrapCode {
    IntegerDivisionByZero,
    IntegerOverflow,
    OutOfMemory,
    RecursionLimit,
    Unreachable,
    InvalidBounds,
    InvalidEncodingOrConversion,
    IoFailure,
    ExternalInputDecodingFailure,
    User(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionOutcome {
    Returned(Vec<NativeScalar>),
    Trapped(NativeTrapCode),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeObservedInvocationReport {
    pub(crate) outcome: ExecutionOutcome,
    pub(crate) trace: NativeCleanupTrace,
    pub(crate) before: NativeRuntimeState,
    pub(crate) after: NativeRuntimeState,
}

impl NativeObservedInvocationReport {
    pub(crate) fn canonical_trace_bytes(&self) -> Box<[u8]> {
        self.trace.canonical_bytes()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativeObservedInvocationState {
    Prepared,
    Executed,
    Finalized,
}

/// One synchronous observed invocation. The runtime owns the stable boxed
/// observer only while native frames can call it; finalization reclaims and
/// independently replays the immutable trace.
pub(crate) struct NativeObservedInvocationSession<'artifact> {
    artifact: &'artifact JitArtifact,
    function: LirFunctionId,
    arguments: Box<[NativeScalar]>,
    observer: Option<Box<NativeCleanupObserverContext>>,
    invocation: Option<Box<NativeInvocationContext>>,
    before: Option<NativeRuntimeState>,
    outcome: Option<ExecutionOutcome>,
    state: NativeObservedInvocationState,
}

impl<'artifact> NativeObservedInvocationSession<'artifact> {
    pub(crate) fn prepare(
        artifact: &'artifact JitArtifact,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        invocation_ordinal: u64,
        trace_capacity: usize,
    ) -> NativeJitResult<Self> {
        artifact.validate_invocation_profile(false)?;
        if artifact.inner.observation_mode != NativeObservationMode::CleanupTrace {
            return Err(NativeJitError::CleanupObservation(
                "observed session requires an observed artifact".into(),
            ));
        }
        if artifact
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .is_none()
        {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} has no host export wrapper"
            )));
        }
        let mut observer = NativeCleanupObserverContext::new(invocation_ordinal, trace_capacity)?;
        let invocation = NativeInvocationContext::observed(&artifact.inner.runtime, &mut observer);
        Ok(Self {
            artifact,
            function,
            arguments: arguments.into(),
            observer: Some(observer),
            invocation: Some(invocation),
            before: None,
            outcome: None,
            state: NativeObservedInvocationState::Prepared,
        })
    }

    pub(crate) fn execute(&mut self) -> NativeJitResult<&ExecutionOutcome> {
        if self.state != NativeObservedInvocationState::Prepared {
            return Err(NativeJitError::CleanupObservation(
                "observed invocation may execute exactly once".into(),
            ));
        }
        if self.observer.is_none() {
            return Err(NativeJitError::CleanupObservation(
                "observed invocation has no observer backing".into(),
            ));
        }
        let invocation = self.invocation.as_mut().ok_or_else(|| {
            NativeJitError::CleanupObservation("observed invocation has no context".into())
        })?;
        self.before = Some(self.artifact.runtime_state());
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.artifact
                .invoke_with_context(self.function, &self.arguments, invocation)
        }));
        let outcome = outcome.map_err(|_| {
            NativeJitError::CleanupObservation(
                "host invocation panicked after the non-unwinding native boundary".into(),
            )
        })??;
        self.outcome = Some(outcome);
        self.state = NativeObservedInvocationState::Executed;
        self.outcome.as_ref().ok_or_else(|| {
            NativeJitError::CleanupObservation("executed invocation lost its outcome".into())
        })
    }

    #[cfg(test)]
    pub(crate) fn inject_callback_panic_at(&mut self, sequence: u64) -> NativeJitResult<()> {
        if self.state != NativeObservedInvocationState::Prepared {
            return Err(NativeJitError::CleanupObservation(
                "observer faults may be injected only before native entry".into(),
            ));
        }
        self.observer
            .as_mut()
            .ok_or_else(|| {
                NativeJitError::CleanupObservation(
                    "observed invocation has no observer backing".into(),
                )
            })?
            .inject_callback_panic_at(sequence);
        Ok(())
    }

    pub(crate) fn finalize(&mut self) -> NativeJitResult<NativeObservedInvocationReport> {
        if self.state != NativeObservedInvocationState::Executed {
            return Err(NativeJitError::CleanupObservation(
                "observed invocation must execute once before finalization".into(),
            ));
        }
        let outcome = self.outcome.take().ok_or_else(|| {
            NativeJitError::CleanupObservation("executed invocation has no outcome".into())
        })?;
        let observer = self.observer.take().ok_or_else(|| {
            NativeJitError::CleanupObservation("executed invocation has no observer".into())
        })?;
        self.invocation.take().ok_or_else(|| {
            NativeJitError::CleanupObservation("executed invocation lost its context".into())
        })?;
        let trace = observer.finish()?;
        let status = encode_outcome_status(&outcome)?;
        validate_trace_shape(&trace, status)?;
        replay_cleanup_trace(
            &self.artifact.inner.cleanup_emission_report,
            self.function,
            &trace,
            status,
        )?;
        let before = self.before.take().ok_or_else(|| {
            NativeJitError::CleanupObservation("executed invocation has no initial ledger".into())
        })?;
        let after = self.artifact.runtime_state();
        if after.current_recursion_depth != 0 {
            return Err(NativeJitError::CleanupObservation(
                "native recursion ledger did not return to zero".into(),
            ));
        }
        self.state = NativeObservedInvocationState::Finalized;
        Ok(NativeObservedInvocationReport {
            outcome,
            trace,
            before,
            after,
        })
    }
}

impl Drop for NativeObservedInvocationSession<'_> {
    fn drop(&mut self) {
        if self.state == NativeObservedInvocationState::Executed {
            self.invocation.take();
            self.observer.take();
        } else if self.state == NativeObservedInvocationState::Prepared {
            self.invocation.take();
            self.observer.take();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRootDisposition {
    ImmortalStatic,
    OwnedRcHeap,
}

#[derive(Debug)]
pub enum NativeClosureOutcome {
    Returned(NativeClosureHandle),
    Trapped(NativeTrapCode),
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NativeClosureRepr {
    function: *const u8,
    environment: *mut u8,
}

/// A callable pair whose code and environment remain valid because the JIT
/// artifact is retained for the handle's full lifetime.
pub struct NativeClosureHandle {
    artifact: Arc<JitArtifactInner>,
    representation: NativeClosureRepr,
    entry: LirFunctionId,
    disposition: NativeRootDisposition,
    owns_root: Cell<bool>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl NativeClosureHandle {
    pub fn disposition(&self) -> NativeRootDisposition {
        self.disposition
    }

    pub fn invoke(&self, arguments: &[NativeScalar]) -> NativeJitResult<ExecutionOutcome> {
        self.ensure_usable()?;
        JitArtifact {
            inner: Arc::clone(&self.artifact),
        }
        .invoke_closure(self, arguments)
    }

    pub fn invoke_closure(
        &self,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.ensure_usable()?;
        JitArtifact {
            inner: Arc::clone(&self.artifact),
        }
        .invoke_closure_factory(self, arguments)
    }

    pub fn invoke_closure_with_arguments(
        &self,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.ensure_usable()?;
        JitArtifact {
            inner: Arc::clone(&self.artifact),
        }
        .invoke_closure_factory_with_arguments(self, arguments)
    }

    fn ensure_usable(&self) -> NativeJitResult<()> {
        if self.disposition == NativeRootDisposition::OwnedRcHeap && !self.owns_root.get() {
            return Err(NativeJitError::InvalidInvocation(
                "closure root has already been consumed".into(),
            ));
        }
        Ok(())
    }
}

impl fmt::Debug for NativeClosureHandle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("NativeClosureHandle")
            .field("entry", &self.entry)
            .field("disposition", &self.disposition)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeFunctionAudit {
    pub verified: bool,
    pub native_code_bytes: usize,
    pub block_count: usize,
    pub jump_edges: usize,
    pub branch_edges: usize,
    pub backward_edges: usize,
    pub max_block_parameter_components: usize,
    pub max_edge_argument_components: usize,
    pub static_calls: usize,
    pub indirect_calls: usize,
    pub guarded_divisions: usize,
    pub guarded_remainders: usize,
    pub fixed_environment_slots: usize,
    pub stack_environment_begins: usize,
    pub stack_environment_publications: usize,
    pub stack_environment_ends: usize,
    pub trap_cleanup_ends: usize,
    pub cleanup_landing_pads: usize,
    pub cleanup_releases: usize,
    pub max_cleanup_operands: usize,
    pub cold_cleanup_blocks: usize,
    pub capture_stores: usize,
    pub capture_loads: usize,
    pub heap_allocations: usize,
    pub heap_publications: usize,
    pub retains: usize,
    pub releases: usize,
    pub dictionary_bundle_projections: usize,
    pub dictionary_component_loads: usize,
    pub static_dictionary_references: usize,
    pub fixed_dictionary_slots: usize,
    pub stack_dictionary_begins: usize,
    pub stack_dictionary_publications: usize,
    pub stack_dictionary_destructions: usize,
    pub stack_dictionary_ends: usize,
    pub stack_dictionary_failure_cleanups: usize,
    pub dictionary_field_releases: usize,
    pub dictionary_method_stores: usize,
    pub heap_dictionary_allocations: usize,
    pub heap_dictionary_publications: usize,
}

pub struct JitArtifact {
    inner: Arc<JitArtifactInner>,
}

#[derive(Debug, thiserror::Error)]
pub enum NativeArtifactAuthorityError {
    #[error("retained native target authority is invalid: {0}")]
    InvalidTarget(String),
    #[error(
        "native artifact proof-report function counts disagree: logical {logical}, backend {backend}, native {native}, emitted {emitted}"
    )]
    FunctionCountMismatch {
        logical: usize,
        backend: usize,
        native: usize,
        emitted: usize,
    },
    #[error("native artifact is missing logical ownership authority for function {function:?}")]
    MissingLogicalAuthority { function: LirFunctionId },
    #[error("native artifact is missing backend cleanup authority for function {function:?}")]
    MissingBackendAuthority { function: LirFunctionId },
    #[error("native artifact is missing native emission authority for function {function:?}")]
    MissingNativeAuthority { function: LirFunctionId },
    #[error("native artifact proof reports disagree on function {function:?}")]
    FunctionIdentityMismatch { function: LirFunctionId },
    #[error("native artifact is missing emitted function state for function {function:?}")]
    MissingEmittedFunction { function: LirFunctionId },
    #[error("native export references function {function:?} without complete proof authority")]
    ExportWithoutAuthority { function: LirFunctionId },
    #[error(
        "native {kind} result ownership arity for function {function:?} is {actual}, expected {expected}"
    )]
    ResultOwnershipArityMismatch {
        function: LirFunctionId,
        kind: &'static str,
        expected: usize,
        actual: usize,
    },
    #[error("native {kind} result ownership disagrees with backend ABI for function {function:?}")]
    ResultOwnershipMismatch {
        function: LirFunctionId,
        kind: &'static str,
    },
}

pub(crate) struct JitArtifactInner {
    module: Option<JITModule>,
    _declarations: NativeDeclarations,
    exports: SecondaryMap<LirFunctionId, Option<NativeExport>>,
    closure_invokers: SecondaryMap<LirFunctionId, Option<NativeExport>>,
    functions_by_address: HashMap<usize, LirFunctionId>,
    clif: SecondaryMap<LirFunctionId, Option<String>>,
    audits: SecondaryMap<LirFunctionId, Option<NativeFunctionAudit>>,
    backend_authority: BackendLegalRetainedAuthority,
    // Kept inseparable from the artifact for P8A.2B runtime-trace comparison
    // and the canonical native compilation result.
    cleanup_emission_report: NativeCleanupEmissionReport,
    observation_mode: NativeObservationMode,
    runtime: Box<NativeRuntimeContext>,
    _not_send_sync: PhantomData<Rc<()>>,
}

#[derive(Clone)]
pub(crate) struct NativeExport {
    pub address: usize,
    pub parameters: FlatMemoryPlan,
    pub parameter_ownership: Box<[ParameterOwnership]>,
    /// Same-artifact semantic identities, including domain, codomain,
    /// ownership and effects; pointer layout does not authorize compatibility.
    pub parameter_callables: Box<[Option<CallableEntrySignatureId>]>,
    pub results: FlatMemoryPlan,
    pub result_ownership: Box<[ResultOwnership]>,
    /// Present only when the sole logical result was explicitly classified as
    /// a callable. A physical pointer pair alone never grants callability.
    pub callable_result: Option<CallableEntrySignatureId>,
}

/// Fully checked, invocation-local host state. Construction performs every
/// allocation, lookup, shape check, and consumed-root validation. Calling this
/// token transfers all prepared roots and immediately crosses the native ABI;
/// that critical interval has no recoverable Rust operation.
struct PreparedHostInvocation<'a> {
    export: NativeExport,
    input: AlignedBuffer,
    output: AlignedBuffer,
    consumed_roots: Vec<&'a NativeClosureHandle>,
}

struct CompletedHostInvocation {
    export: NativeExport,
    output: AlignedBuffer,
    status: i32,
}

impl PreparedHostInvocation<'_> {
    fn call(mut self, runtime: &NativeRuntimeContext) -> CompletedHostInvocation {
        for closure in &self.consumed_roots {
            // Preparation proved this transition legal for the complete root
            // set. A contradiction here is an internal invariant failure, not
            // a recoverable post-transfer host error.
            if !closure.owns_root.replace(false) {
                std::process::abort();
            }
            closure
                .artifact
                .runtime
                .transfer_root(closure.representation.environment as usize);
        }
        let status = call_export(runtime, &self.export, &mut self.output, &self.input);
        CompletedHostInvocation {
            export: self.export,
            output: self.output,
            status,
        }
    }
}

struct UnadoptedProducedEnvironment<'a> {
    runtime: &'a NativeRuntimeContext,
    environment: usize,
    disposition: NativeRootDisposition,
    armed: bool,
}

impl<'a> UnadoptedProducedEnvironment<'a> {
    fn classify(runtime: &'a NativeRuntimeContext, environment: usize) -> NativeJitResult<Self> {
        let disposition = match runtime.register_root(environment) {
            Some(true) => NativeRootDisposition::OwnedRcHeap,
            Some(false) => {
                return Err(NativeJitError::UnadoptedProducedEnvironment(
                    "produced callable result resolved to an immortal static environment".into(),
                ));
            }
            None => {
                return Err(NativeJitError::UnadoptedProducedEnvironment(
                    "environment is neither a published RC object nor an immortal static".into(),
                ));
            }
        };
        Ok(Self {
            runtime,
            environment,
            disposition,
            armed: disposition == NativeRootDisposition::OwnedRcHeap,
        })
    }

    fn disposition(&self) -> NativeRootDisposition {
        self.disposition
    }

    fn adopt(mut self) {
        self.armed = false;
    }
}

impl Drop for UnadoptedProducedEnvironment<'_> {
    fn drop(&mut self) {
        if self.armed {
            self.runtime.release_root(self.environment);
        }
    }
}

impl JitArtifact {
    pub fn set_debug_recursion_limit(&self, limit: Option<usize>) {
        self.inner.runtime.set_debug_recursion_limit(limit);
    }
    pub(crate) fn from_parts(
        module: JITModule,
        declarations: NativeDeclarations,
        exports: SecondaryMap<LirFunctionId, Option<NativeExport>>,
        closure_invokers: SecondaryMap<LirFunctionId, Option<NativeExport>>,
        functions_by_address: HashMap<usize, LirFunctionId>,
        runtime: Box<NativeRuntimeContext>,
        clif: SecondaryMap<LirFunctionId, Option<String>>,
        audits: SecondaryMap<LirFunctionId, Option<NativeFunctionAudit>>,
        backend_authority: BackendLegalRetainedAuthority,
        cleanup_emission_report: NativeCleanupEmissionReport,
        observation_mode: NativeObservationMode,
    ) -> Result<Self, NativeArtifactAuthorityError> {
        let artifact = Self {
            inner: Arc::new(JitArtifactInner {
                module: Some(module),
                _declarations: declarations,
                exports,
                closure_invokers,
                functions_by_address,
                clif,
                audits,
                backend_authority,
                cleanup_emission_report,
                observation_mode,
                runtime,
                _not_send_sync: PhantomData,
            }),
        };
        artifact.validate_retained_authority()?;
        Ok(artifact)
    }

    pub fn target(&self) -> &SelectedTarget {
        self.inner.backend_authority.selected_target()
    }

    fn p0_s1_program_plan(
        &self,
        function: LirFunctionId,
    ) -> NativeJitResult<super::runtime::NativeP0S1ProgramPlan> {
        let bound = self
            .inner
            .backend_authority
            .private_p0_s1_native_bound(function)
            .map_err(|e| NativeJitError::InvalidInvocation(format!("{e:#}")))?;
        match bound {
            Some((environments, captures)) => self
                .inner
                .runtime
                .p0_s1_program_plan(environments, captures)
                .map_err(|e| NativeJitError::InvalidInvocation(e.to_string())),
            None => Ok(super::runtime::NativeP0S1ProgramPlan::default()),
        }
    }

    /// Sizing only: the caller must still supply an explicit profile. This
    /// diagnostic neither derives test funding nor mints source/entry authority.
    #[cfg(test)]
    pub(crate) fn p0_s1_native_request_for_test(
        &self,
        function: LirFunctionId,
        roots: u32,
    ) -> NativeJitResult<(u64, u64, u32)> {
        self.p0_s1_program_plan(function)?
            .total_request(roots)
            .map_err(|e| NativeJitError::InvalidInvocation(e.to_string()))
    }

    /// Compare the actual artifact authority before invocation preparation,
    /// ownership transfer, observer allocation, or native execution.
    fn validate_invocation_profile(&self, has_profile: bool) -> NativeJitResult<()> {
        if self.inner.backend_authority.has_native_l1_plan() {
            return Err(NativeJitError::InvalidInvocation(
                "native L1 prepared entrance/caller/provider/terminal correspondence is not installed".into()));
        }
        if self.inner.backend_authority.has_native_s2_plan() {
            return Err(NativeJitError::InvalidInvocation(
                "native S2 complete source/caller/provider/U_N admission is not installed".into()));
        }
        let private = self
            .target()
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION);
        match (private, has_profile) {
            (true, false) => Err(NativeJitError::InvalidInvocation(
                "private runtime ABI requires an explicit P0 profile before invocation".into(),
            )),
            (false, true) => Err(NativeJitError::InvalidInvocation(
                "P0 profile requires the exact private runtime ABI identity".into(),
            )),
            _ => Ok(()),
        }
    }

    /// Retain compiled code/authority, but replace the complete mutable domain.
    /// Unique ownership rules out escaped artifact clones and closure handles;
    /// the mutable borrow also excludes an outstanding synchronous invocation.
    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn replace_runtime_for_l1_test(&mut self) {
        let inner = Arc::get_mut(&mut self.inner)
            .expect("fresh L1 case requires unique artifact ownership");
        assert!(inner.backend_authority.has_native_l1_plan());
        inner.runtime = Box::new(inner.runtime.fresh_for_l1_test());
        assert_eq!(inner.runtime.snapshot(), NativeRuntimeState::default());
    }

    pub fn runtime_state(&self) -> NativeRuntimeState {
        self.inner.runtime.snapshot()
    }

    #[cfg(test)]
    pub(crate) fn immortal_environment_addresses_for_test(&self) -> Vec<usize> {
        self.inner.runtime.immortal_environment_addresses_for_test()
    }

    /// Deterministic numeric-domain control; the sentinel is never dereferenced.
    #[cfg(test)]
    pub(crate) fn register_immortal_environment_for_test(&self, address: usize) {
        self.inner.runtime.register_immortal(address);
    }

    #[cfg(test)]
    pub(crate) fn release_immortal_environments_for_test(&self) {
        let mut invocation = NativeInvocationContext::unobserved(&self.inner.runtime);
        for address in self.immortal_environment_addresses_for_test() {
            unsafe { super::runtime::release(&mut *invocation, address as *mut u8) };
        }
    }

    /// Exercise both P0 release entrances and immortal release in one context.
    #[cfg(test)]
    pub(crate) fn p0_s1_mixed_releases_for_test(
        &self,
        profile: crate::lir::types::P0S1Profile,
        p0_first: bool,
    ) -> Result<crate::lir::types::P0S1Receipt, crate::lir::types::P0S1Failure> {
        let addresses = self.immortal_environment_addresses_for_test();
        let mut invocation = NativeInvocationContext::unobserved(&self.inner.runtime);
        invocation.select_p0_s1(profile, self.target().runtime_abi_identity())?;
        let mut word = 0i64;
        let status = unsafe { super::runtime::p0_s1_call(&mut *invocation, 0, 0, &mut word) };
        assert_eq!(status, 0, "funded empty constructor must publish one owner");
        let owner = word as usize as *mut u8;
        if p0_first {
            unsafe { super::runtime::release(&mut *invocation, owner) };
        }
        for address in addresses {
            unsafe { super::runtime::release(&mut *invocation, address as *mut u8) };
        }
        if !p0_first {
            unsafe { super::runtime::p0_s1_drop(&mut *invocation, owner) };
        }
        let receipt = invocation
            .finish_p0_s1(0)
            .expect("mixed discharge must close");
        invocation.finish().expect("mixed invocation must close");
        Ok(receipt)
    }

    pub fn fail_next_allocation(&self) {
        self.inner.runtime.fail_next_allocation();
    }

    /// Test hook: allow `successful_allocations` allocations, then make the
    /// following allocation report `OutOfMemory` through Loom's status ABI.
    pub fn fail_allocation_after(&self, successful_allocations: usize) {
        self.inner
            .runtime
            .fail_allocation_after(successful_allocations);
    }

    pub fn set_debug_drop_depth_limit(&self, limit: Option<usize>) {
        self.inner.runtime.set_debug_drop_depth_limit(limit);
    }

    #[cfg(test)]
    pub(crate) fn make_test_environment(
        &self,
        descriptor: crate::lir::ids::RcAllocationDescriptorId,
        managed_capture: Option<usize>,
    ) -> usize {
        self.inner
            .runtime
            .make_test_environment(descriptor, managed_capture)
    }

    #[cfg(test)]
    pub(crate) fn record_test_invoke(&self, environment: usize) {
        self.inner.runtime.record_test_invoke(environment);
    }

    #[cfg(test)]
    pub(crate) fn release_test_root(&self, environment: usize) {
        self.inner.runtime.release_root(environment);
    }

    pub fn clif(&self, function: LirFunctionId) -> Option<&str> {
        self.inner.clif.get(function).and_then(Option::as_deref)
    }

    pub fn audit(&self, function: LirFunctionId) -> Option<&NativeFunctionAudit> {
        self.inner.audits.get(function).and_then(Option::as_ref)
    }

    pub(crate) fn cleanup_emission_report(&self) -> &NativeCleanupEmissionReport {
        &self.inner.cleanup_emission_report
    }

    pub(crate) fn logical_ownership_report(&self) -> &OwnershipValidationReport {
        self.inner.backend_authority.logical_ownership_report()
    }

    pub(crate) fn backend_cleanup_report(&self) -> &BackendCleanupValidationReport {
        self.inner.backend_authority.cleanup_validation_report()
    }

    pub(crate) fn validate_retained_authority(&self) -> Result<(), NativeArtifactAuthorityError> {
        self.target()
            .validate_integrity()
            .map_err(|error| NativeArtifactAuthorityError::InvalidTarget(error.to_string()))?;
        self.inner
            .backend_authority
            .validate_private_p0_s1_identity()
            .map_err(|error| NativeArtifactAuthorityError::InvalidTarget(error.to_string()))?;
        let runtime_abi = self.target().runtime_abi_identity();
        if !runtime_abi.is_supported_native_jit() {
            return Err(NativeArtifactAuthorityError::InvalidTarget(
                "unsupported runtime ABI identity".into(),
            ));
        }
        let private =
            runtime_abi.supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION);
        if self.inner._declarations.p0_s1_call.is_some() != private
            || self.inner._declarations.p0_s1_drop.is_some() != private
        {
            return Err(NativeArtifactAuthorityError::InvalidTarget(
                "private runtime declarations disagree with retained identity".into(),
            ));
        }

        if self.inner._declarations.p0_s2_call.is_some() !=
            (self.inner.backend_authority.has_native_s2_plan()
                || self.inner.backend_authority.has_native_l1_s2_helpers()) {
            return Err(NativeArtifactAuthorityError::InvalidTarget("native S2 declaration/retained plan differs".into()));
        }
        let logical = self.logical_ownership_report();
        let backend = self.backend_cleanup_report();
        let native = self.cleanup_emission_report();
        let logical_count = logical.function_count();
        let backend_count = backend
            .functions
            .values()
            .filter(|report| report.is_some())
            .count();
        let native_count = native
            .functions
            .values()
            .filter(|report| report.is_some())
            .count();
        let emitted_count = self
            .inner
            .audits
            .values()
            .filter(|audit| audit.is_some())
            .count();
        if logical_count != backend_count
            || logical_count != native_count
            || logical_count != emitted_count
        {
            return Err(NativeArtifactAuthorityError::FunctionCountMismatch {
                logical: logical_count,
                backend: backend_count,
                native: native_count,
                emitted: emitted_count,
            });
        }

        for (function, native_report) in native.functions.iter() {
            let Some(native_report) = native_report.as_ref() else {
                continue;
            };
            let logical_report = logical
                .function(function)
                .ok_or(NativeArtifactAuthorityError::MissingLogicalAuthority { function })?;
            let backend_report = backend
                .functions
                .get(function)
                .and_then(Option::as_ref)
                .ok_or(NativeArtifactAuthorityError::MissingBackendAuthority { function })?;
            if logical_report.function_id() != function
                || backend_report.logical_function != function
                || backend_report.backend_function != function
                || native_report.function != function
            {
                return Err(NativeArtifactAuthorityError::FunctionIdentityMismatch { function });
            }
            if self.inner.audits[function].is_none() || self.inner.clif[function].is_none() {
                return Err(NativeArtifactAuthorityError::MissingEmittedFunction { function });
            }
        }

        for (function, export) in self.inner.exports.iter() {
            if let Some(export) = export {
                self.validate_export_result_ownership(function, "export", export)?;
            }
            if export.is_some()
                && (logical.function(function).is_none()
                    || backend.functions[function].is_none()
                    || native.functions[function].is_none())
            {
                return Err(NativeArtifactAuthorityError::ExportWithoutAuthority { function });
            }
        }
        for (function, export) in self.inner.closure_invokers.iter() {
            if let Some(export) = export {
                self.validate_export_result_ownership(function, "closure invoker", export)?;
            }
        }
        for function in self.inner.functions_by_address.values().copied() {
            if logical.function(function).is_none()
                || backend.functions[function].is_none()
                || native.functions[function].is_none()
            {
                return Err(NativeArtifactAuthorityError::ExportWithoutAuthority { function });
            }
        }
        Ok(())
    }

    fn validate_export_result_ownership(
        &self,
        function: LirFunctionId,
        kind: &'static str,
        export: &NativeExport,
    ) -> Result<(), NativeArtifactAuthorityError> {
        let expected = self
            .inner
            .backend_authority
            .result_ownership(function)
            .ok_or(NativeArtifactAuthorityError::MissingBackendAuthority { function })?;
        validate_export_result_ownership_against(function, kind, export, expected)
    }

    /// Invoke a generated host wrapper. The wrapper has one stable C ABI for
    /// every Loom signature: `(out_ptr, args_ptr) -> status`.
    ///
    pub fn invoke(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<ExecutionOutcome> {
        self.validate_invocation_profile(false)?;
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?;
        let mut output = export
            .results
            .components
            .iter()
            .map(|component| zero_scalar(component.ty))
            .collect::<NativeJitResult<Vec<_>>>()?;
        self.invoke_into(function, arguments, &mut output)
    }

    fn invoke_with_context(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        invocation: &mut NativeInvocationContext,
    ) -> NativeJitResult<ExecutionOutcome> {
        self.validate_invocation_profile(false)?;
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?;
        validate_scalar_components(&export.parameters)?;
        validate_scalar_components(&export.results)?;
        if arguments.len() != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} scalar components, received {}",
                export.parameters.components.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        for (argument, component) in arguments.iter().zip(&export.parameters.components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export_with_context(invocation, export, &mut output, &input);
        invocation
            .finish()
            .map_err(|message| NativeJitError::CleanupObservation(message.into()))?;
        if status != 0 {
            return Ok(ExecutionOutcome::Trapped(decode_status(status)));
        }
        let values = export
            .results
            .components
            .iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        Ok(ExecutionOutcome::Returned(values))
    }

    #[cfg(test)]
    pub(crate) fn invoke_with_fatal_evidence(
        &self,
        function: LirFunctionId,
        observed_tag: u8,
        sink: &mut NativeFatalEvidenceSink,
        expected_layout: u32,
    ) -> NativeJitResult<ExecutionOutcome> {
        self.validate_invocation_profile(false)?;
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation("fatal fixture has no export".into())
            })?;
        if export.parameters.components.len() != 1
            || export.parameters.components[0].ty != LirType::I8
            || !export.results.components.is_empty()
        {
            return Err(NativeJitError::InvalidInvocation(
                "fatal fixture does not have the exact I8 -> Unit ABI".into(),
            ));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        let component = &export.parameters.components[0];
        input.check_access(LirType::I8, component.offset)?;
        unsafe {
            input
                .as_mut_ptr()
                .add(component.offset as usize)
                .write(observed_tag)
        };
        let mut output = AlignedBuffer::new(&export.results)?;
        let mut invocation = NativeInvocationContext::fatal(&self.inner.runtime, sink);
        let status = call_export_with_context(&mut invocation, export, &mut output, &input);
        sink.record(
            FatalEvidenceEventKind::NativeCallReturned,
            expected_layout,
            u32::from(observed_tag),
        );
        invocation
            .finish()
            .map_err(|message| NativeJitError::CleanupObservation(message.into()))?;
        if status == 0 {
            Ok(ExecutionOutcome::Returned(Vec::new()))
        } else {
            Ok(ExecutionOutcome::Trapped(decode_status(status)))
        }
    }

    /// Invoke a host wrapper whose logical parameters may contain callable
    /// pairs. Callable handles are packed into the wrapper's explicit flat
    /// memory plan without exposing their raw pointers to the caller.
    pub fn invoke_with_arguments(
        &self,
        function: LirFunctionId,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<ExecutionOutcome> {
        self.validate_invocation_profile(false)?;
        let _call_lifetime = Arc::clone(&self.inner);
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?
            .clone();
        validate_memory_layout(&export.parameters)?;
        validate_scalar_components(&export.results)?;
        let completed = prepare_host_invocation(&self.inner, export, arguments, None)?
            .call(&self.inner.runtime);
        if completed.status != 0 {
            return Ok(ExecutionOutcome::Trapped(decode_status(completed.status)));
        }
        let values = completed
            .export
            .results
            .components
            .iter()
            .map(|component| completed.output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        Ok(ExecutionOutcome::Returned(values))
    }

    /// Invoke while preserving the caller's output buffer exactly when the
    /// generated function reports a trap status.
    pub fn invoke_into(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        output_values: &mut [NativeScalar],
    ) -> NativeJitResult<ExecutionOutcome> {
        self.invoke_scalar_into(
            function,
            arguments,
            output_values,
            None,
            #[cfg(test)]
            false,
        )
        .map(|(outcome, _)| outcome)
    }

    /// Selects the private P0-S1-v1 profile for one scalar invocation.
    /// Caller outputs publish only after status and terminal discharge checks.
    pub fn invoke_into_with_p0_s1_profile(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        output_values: &mut [NativeScalar],
        profile: crate::lir::types::P0S1Profile,
    ) -> NativeJitResult<(ExecutionOutcome, crate::lir::types::P0S1Receipt)> {
        let (outcome, receipt) = self.invoke_scalar_into(
            function,
            arguments,
            output_values,
            Some(profile),
            #[cfg(test)]
            false,
        )?;
        Ok((
            outcome,
            receipt.expect("explicit profile has a terminal receipt"),
        ))
    }

    #[cfg(test)]
    pub(crate) fn invoke_into_with_p0_s1_allocation_fault(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        output_values: &mut [NativeScalar],
        profile: crate::lir::types::P0S1Profile,
    ) -> NativeJitResult<(ExecutionOutcome, crate::lir::types::P0S1Receipt)> {
        let (outcome, receipt) =
            self.invoke_scalar_into(function, arguments, output_values, Some(profile), true)?;
        Ok((outcome, receipt.unwrap()))
    }

    fn invoke_scalar_into(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        output_values: &mut [NativeScalar],
        profile: Option<crate::lir::types::P0S1Profile>,
        #[cfg(test)] after_allocation_fault: bool,
    ) -> NativeJitResult<(ExecutionOutcome, Option<crate::lir::types::P0S1Receipt>)> {
        self.validate_invocation_profile(profile.is_some())?;
        let _call_lifetime = Arc::clone(&self.inner);
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?;
        validate_scalar_components(&export.parameters)?;
        validate_scalar_components(&export.results)?;
        if arguments.len() != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} scalar components, received {}",
                export.parameters.components.len(),
                arguments.len()
            )));
        }
        if output_values.len() != export.results.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} produces {} scalar components, output has {}",
                export.results.components.len(),
                output_values.len()
            )));
        }

        let mut input = AlignedBuffer::new(&export.parameters)?;
        for (argument, component) in arguments.iter().zip(&export.parameters.components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let (status, receipt) = if let Some(profile) = profile {
            let program = self.p0_s1_program_plan(function)?;
            let mut invocation = NativeInvocationContext::unobserved(&self.inner.runtime);
            invocation
                .select_p0_s1_program(profile, self.target().runtime_abi_identity(), program)
                .map_err(|e| NativeJitError::InvalidInvocation(e.to_string()))?;
            #[cfg(test)]
            if after_allocation_fault {
                invocation.inject_p0_s1_after_allocation_failure();
            }
            let status = call_export_with_context(&mut invocation, export, &mut output, &input);
            let receipt = invocation
                .finish_p0_s1(status)
                .map_err(|e| NativeJitError::InvalidInvocation(e.into()))?;
            invocation
                .finish()
                .map_err(|e| NativeJitError::InvalidInvocation(e.into()))?;
            (status, Some(receipt))
        } else {
            (
                call_export(&self.inner.runtime, export, &mut output, &input),
                None,
            )
        };
        if status != 0 {
            return Ok((ExecutionOutcome::Trapped(decode_status(status)), receipt));
        }
        let values = export
            .results
            .components
            .iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        for (destination, value) in output_values.iter_mut().zip(&values) {
            *destination = *value;
        }
        Ok((ExecutionOutcome::Returned(values), receipt))
    }

    /// Invoke a factory/export whose sole logical result is a callable pair.
    /// Raw pointers never escape this method; the returned handle retains the
    /// artifact and records the static-root disposition used in Phase 8B.5.
    pub fn create_closure(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.validate_invocation_profile(false)?;
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?;
        validate_scalar_components(&export.parameters)?;
        validate_memory_layout(&export.results)?;
        let result_types = export
            .results
            .components
            .iter()
            .map(|component| component.ty)
            .collect::<Vec<_>>();
        if export.callable_result.is_none()
            || result_types != [LirType::FunctionRef, LirType::EnvironmentRef]
        {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} does not return one callable pair: {result_types:?}"
            )));
        }
        if arguments.len() != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} scalar components, received {}",
                export.parameters.components.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        for (argument, component) in arguments.iter().zip(&export.parameters.components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, export, &mut output, &input);
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(export, &output)?,
        ))
    }

    /// Callable-producing counterpart to `invoke_with_arguments`.
    pub fn create_closure_with_arguments(
        &self,
        function: LirFunctionId,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.validate_invocation_profile(false)?;
        let _call_lifetime = Arc::clone(&self.inner);
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?
            .clone();
        validate_memory_layout(&export.parameters)?;
        validate_callable_result(&export, "closure factory")?;
        let completed = prepare_host_invocation(&self.inner, export, arguments, None)?
            .call(&self.inner.runtime);
        if completed.status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(
                completed.status,
            )));
        }
        Ok(NativeClosureOutcome::Returned(self.closure_from_output(
            &completed.export,
            &completed.output,
        )?))
    }

    /// Pass an opaque callable pair back through generated JIT code. The
    /// wrapper reloads code/environment and performs Loom's indirect-call ABI.
    pub fn invoke_closure(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<ExecutionOutcome> {
        self.validate_invocation_profile(false)?;
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?;
        validate_scalar_components(&export.results)?;
        let (export, output, status) = self.call_closure_wrapper(closure, arguments)?;
        if status != 0 {
            return Ok(ExecutionOutcome::Trapped(decode_status(status)));
        }
        let values = export
            .results
            .components
            .iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        Ok(ExecutionOutcome::Returned(values))
    }

    pub fn invoke_closure_factory(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.validate_invocation_profile(false)?;
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?;
        validate_callable_result(export, "closure invocation")?;
        let (export, output, status) = self.call_closure_wrapper(closure, arguments)?;
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(&export, &output)?,
        ))
    }

    pub fn invoke_closure_factory_with_arguments(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.validate_invocation_profile(false)?;
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?;
        validate_callable_result(export, "closure invocation")?;
        let (export, output, status) =
            self.call_closure_wrapper_with_arguments(closure, arguments)?;
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(&export, &output)?,
        ))
    }

    fn call_closure_wrapper_with_arguments(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<(NativeExport, AlignedBuffer, i32)> {
        self.validate_invocation_profile(false)?;
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?
            .clone();
        validate_memory_layout(&export.parameters)?;
        if export.parameters.components.len() < 2
            || export.parameters.components[0].ty != LirType::FunctionRef
            || export.parameters.components[1].ty != LirType::EnvironmentRef
        {
            return Err(NativeJitError::InvalidInvocation(
                "closure invocation wrapper has an invalid callable prefix".into(),
            ));
        }
        if arguments.len() != export.parameter_ownership.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "closure expects {} logical arguments, received {}",
                export.parameter_ownership.len(),
                arguments.len()
            )));
        }
        let completed = prepare_host_invocation(&self.inner, export, arguments, Some(closure))?
            .call(&self.inner.runtime);
        Ok((completed.export, completed.output, completed.status))
    }

    fn call_closure_wrapper(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<(NativeExport, AlignedBuffer, i32)> {
        self.validate_invocation_profile(false)?;
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?
            .clone();
        validate_memory_layout(&export.parameters)?;
        if export.parameters.components.len() < 2
            || export.parameters.components[0].ty != LirType::FunctionRef
            || export.parameters.components[1].ty != LirType::EnvironmentRef
        {
            return Err(NativeJitError::InvalidInvocation(
                "closure invocation wrapper has an invalid callable prefix".into(),
            ));
        }
        let user_components = &export.parameters.components[2..];
        if arguments.len() != user_components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "closure expects {} scalar components, received {}",
                user_components.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        input.write_pointer(
            LirType::FunctionRef,
            export.parameters.components[0].offset,
            closure.representation.function as usize,
        )?;
        input.write_pointer(
            LirType::EnvironmentRef,
            export.parameters.components[1].offset,
            closure.representation.environment as usize,
        )?;
        for (argument, component) in arguments.iter().zip(user_components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, &export, &mut output, &input);
        Ok((export, output, status))
    }

    fn closure_from_output(
        &self,
        export: &NativeExport,
        output: &AlignedBuffer,
    ) -> NativeJitResult<NativeClosureHandle> {
        let ownership = validate_callable_result(export, "closure result")?;
        let function_pointer =
            output.read_pointer(LirType::FunctionRef, export.results.components[0].offset)?;
        let environment =
            output.read_pointer(LirType::EnvironmentRef, export.results.components[1].offset)?;
        let adoption = match ownership {
            ResultOwnership::Produced => Some(UnadoptedProducedEnvironment::classify(
                &self.inner.runtime,
                environment,
            )?),
            ResultOwnership::Trivial => {
                if !self.inner.runtime.is_immortal_environment(environment) {
                    return Err(NativeJitError::TrivialCallableResultRequiresImmortalStatic);
                }
                None
            }
            ResultOwnership::BorrowedFrom(source) => {
                return Err(NativeJitError::UnsupportedBorrowedCallableResult {
                    borrow_source: source,
                });
            }
        };
        let entry = self
            .inner
            .functions_by_address
            .get(&function_pointer)
            .copied()
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(
                    "returned closure code is not owned by this artifact".into(),
                )
            })?;
        if self.inner.closure_invokers[entry].is_none() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "returned function {entry:?} has no closure invocation wrapper"
            )));
        }
        let disposition = adoption
            .as_ref()
            .map(UnadoptedProducedEnvironment::disposition)
            .unwrap_or(NativeRootDisposition::ImmortalStatic);
        let handle = NativeClosureHandle {
            artifact: Arc::clone(&self.inner),
            representation: NativeClosureRepr {
                function: function_pointer as *const u8,
                environment: environment as *mut u8,
            },
            entry,
            disposition,
            owns_root: Cell::new(disposition == NativeRootDisposition::OwnedRcHeap),
            _not_send_sync: PhantomData,
        };
        if let Some(adoption) = adoption {
            adoption.adopt();
        }
        Ok(handle)
    }
}

fn validate_export_result_ownership_against(
    function: LirFunctionId,
    kind: &'static str,
    export: &NativeExport,
    expected: &[ResultOwnership],
) -> Result<(), NativeArtifactAuthorityError> {
    if export.result_ownership.len() != export.results.components.len() {
        return Err(NativeArtifactAuthorityError::ResultOwnershipArityMismatch {
            function,
            kind,
            expected: export.results.components.len(),
            actual: export.result_ownership.len(),
        });
    }
    if export.result_ownership.as_ref() != expected {
        return Err(NativeArtifactAuthorityError::ResultOwnershipMismatch { function, kind });
    }
    Ok(())
}

fn validate_closure_argument_ownership(
    export: &NativeExport,
    argument_index: usize,
    argument: NativeArgument<'_>,
    closure: &NativeClosureHandle,
) -> NativeJitResult<()> {
    closure.ensure_usable()?;
    let ownership = export
        .parameter_ownership
        .get(argument_index)
        .ok_or_else(|| {
            NativeJitError::InvalidInvocation("too many logical host arguments".into())
        })?;
    if *ownership == ParameterOwnership::Consumed
        && !matches!(argument, NativeArgument::ConsumedClosure(_))
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "logical argument {argument_index} must explicitly transfer its closure root"
        )));
    }
    if *ownership != ParameterOwnership::Consumed
        && matches!(argument, NativeArgument::ConsumedClosure(_))
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "logical argument {argument_index} does not consume its closure root"
        )));
    }
    if *ownership == ParameterOwnership::Trivial
        && closure.disposition() != NativeRootDisposition::ImmortalStatic
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "logical argument {argument_index} requires an immortal callable"
        )));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HostClosureIdentity(NonNull<NativeClosureHandle>);

impl HostClosureIdentity {
    fn of(closure: &NativeClosureHandle) -> Self {
        Self(NonNull::from(closure))
    }
}

#[derive(Clone, Copy)]
struct ConsumedHostClosure<K> {
    argument: usize,
    identity: K,
}

#[derive(Clone, Copy)]
struct BorrowedHostClosure<K> {
    position: NativeClosureBorrowPosition,
    identity: K,
}

fn validate_host_closure_aliases<K: Copy + Eq>(
    consumed: &[ConsumedHostClosure<K>],
    borrowed: &[BorrowedHostClosure<K>],
) -> NativeJitResult<()> {
    for (index, current) in consumed.iter().enumerate() {
        if let Some(previous) = consumed[..index]
            .iter()
            .find(|previous| previous.identity == current.identity)
        {
            return Err(NativeJitError::RepeatedConsumedClosureAlias {
                first_argument: previous.argument,
                second_argument: current.argument,
            });
        }
        if let Some(conflict) = borrowed
            .iter()
            .find(|borrowed| borrowed.identity == current.identity)
        {
            return Err(NativeJitError::ConsumedBorrowedClosureAlias {
                consumed_argument: current.argument,
                borrowed_position: conflict.position,
            });
        }
    }
    Ok(())
}

fn prepare_host_invocation<'a>(
    artifact: &Arc<JitArtifactInner>,
    export: NativeExport,
    arguments: &[NativeArgument<'a>],
    callable_prefix: Option<&'a NativeClosureHandle>,
) -> NativeJitResult<PreparedHostInvocation<'a>> {
    validate_memory_layout(&export.parameters)?;
    if arguments.len() != export.parameter_ownership.len() {
        return Err(NativeJitError::InvalidInvocation(format!(
            "native wrapper expects {} logical arguments, received {}",
            export.parameter_ownership.len(),
            arguments.len()
        )));
    }

    let mut component_index = 0usize;
    let mut borrowed = Vec::new();
    let mut consumed = Vec::new();
    if let Some(closure) = callable_prefix {
        closure.ensure_usable()?;
        if !Arc::ptr_eq(artifact, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let components = export.parameters.components.get(..2).ok_or_else(|| {
            NativeJitError::InvalidInvocation(
                "closure invocation wrapper has no callable prefix".into(),
            )
        })?;
        if components[0].ty != LirType::FunctionRef || components[1].ty != LirType::EnvironmentRef {
            return Err(NativeJitError::InvalidInvocation(
                "closure invocation wrapper has an invalid callable prefix".into(),
            ));
        }
        borrowed.push(BorrowedHostClosure {
            position: NativeClosureBorrowPosition::CallablePrefix,
            identity: HostClosureIdentity::of(closure),
        });
        component_index = 2;
    }

    for (argument_index, argument) in arguments.iter().copied().enumerate() {
        match argument {
            NativeArgument::Scalar(_) => {
                export
                    .parameters
                    .components
                    .get(component_index)
                    .ok_or_else(|| {
                        NativeJitError::InvalidInvocation("too many logical host arguments".into())
                    })?;
                component_index = component_index.checked_add(1).ok_or_else(|| {
                    NativeJitError::InvalidInvocation(
                        "host argument component index overflow".into(),
                    )
                })?;
            }
            NativeArgument::Closure(closure) | NativeArgument::ConsumedClosure(closure) => {
                validate_closure_argument_ownership(&export, argument_index, argument, closure)?;
                if !Arc::ptr_eq(artifact, &closure.artifact) {
                    return Err(NativeJitError::InvalidInvocation(
                        "closure argument belongs to a different JIT artifact".into(),
                    ));
                }
                let end = component_index.checked_add(2).ok_or_else(|| {
                    NativeJitError::InvalidInvocation("callable component index overflow".into())
                })?;
                let components = export
                    .parameters
                    .components
                    .get(component_index..end)
                    .ok_or_else(|| {
                        NativeJitError::InvalidInvocation(
                            "callable argument exceeds the host parameter layout".into(),
                        )
                    })?;
                if components[0].ty != LirType::FunctionRef
                    || components[1].ty != LirType::EnvironmentRef
                {
                    return Err(NativeJitError::InvalidInvocation(
                        "closure argument does not align with a callable pair".into(),
                    ));
                }
                component_index = end;

                if matches!(argument, NativeArgument::ConsumedClosure(_)) {
                    consumed.push(ConsumedHostClosure {
                        argument: argument_index,
                        identity: HostClosureIdentity::of(closure),
                    });
                } else {
                    borrowed.push(BorrowedHostClosure {
                        position: NativeClosureBorrowPosition::UserArgument(argument_index),
                        identity: HostClosureIdentity::of(closure),
                    });
                }
            }
        }
    }
    if component_index != export.parameters.components.len() {
        return Err(NativeJitError::InvalidInvocation(format!(
            "native wrapper expects {} physical components, received {component_index}",
            export.parameters.components.len()
        )));
    }
    validate_host_closure_aliases(&consumed, &borrowed)?;

    // Preserve the existing alias diagnostics, then check the exact semantic
    // identity before buffers, consumed-root transfer, or native entry.
    for (argument_index, argument) in arguments.iter().copied().enumerate() {
        let (NativeArgument::Closure(closure) | NativeArgument::ConsumedClosure(closure)) =
            argument
        else {
            continue;
        };
        let expected = export
            .parameter_callables
            .get(argument_index)
            .copied()
            .flatten();
        let actual = artifact.backend_authority.callable_entry(closure.entry);
        if expected.is_none() || actual != expected {
            return Err(NativeJitError::InvalidInvocation(format!(
                "logical argument {argument_index} callable contract mismatch: expected {expected:?}, actual {actual:?}"
            )));
        }
    }

    let mut input = AlignedBuffer::new(&export.parameters)?;
    let mut component_index = 0usize;
    if let Some(closure) = callable_prefix {
        input.write_pointer(
            LirType::FunctionRef,
            export.parameters.components[0].offset,
            closure.representation.function as usize,
        )?;
        input.write_pointer(
            LirType::EnvironmentRef,
            export.parameters.components[1].offset,
            closure.representation.environment as usize,
        )?;
        component_index = 2;
    }
    let mut consumed_roots: Vec<&'a NativeClosureHandle> = Vec::new();
    for argument in arguments.iter().copied() {
        match argument {
            NativeArgument::Scalar(value) => {
                let component = &export.parameters.components[component_index];
                input.write(component.ty, component.offset, value)?;
                component_index += 1;
            }
            NativeArgument::Closure(closure) | NativeArgument::ConsumedClosure(closure) => {
                let components =
                    &export.parameters.components[component_index..component_index + 2];
                input.write_pointer(
                    LirType::FunctionRef,
                    components[0].offset,
                    closure.representation.function as usize,
                )?;
                input.write_pointer(
                    LirType::EnvironmentRef,
                    components[1].offset,
                    closure.representation.environment as usize,
                )?;
                component_index += 2;
                if matches!(argument, NativeArgument::ConsumedClosure(_))
                    && closure.disposition == NativeRootDisposition::OwnedRcHeap
                {
                    consumed_roots.push(closure);
                }
            }
        }
    }

    // Allocate the result area only after all argument validation succeeds, but
    // still before any consumed root changes ownership.
    let output = AlignedBuffer::new(&export.results)?;
    Ok(PreparedHostInvocation {
        export,
        input,
        output,
        consumed_roots,
    })
}

fn validate_callable_result(
    export: &NativeExport,
    context: &str,
) -> NativeJitResult<ResultOwnership> {
    validate_memory_layout(&export.results)?;
    let result_types = export
        .results
        .components
        .iter()
        .map(|component| component.ty)
        .collect::<Vec<_>>();
    if export.callable_result.is_none()
        || result_types != [LirType::FunctionRef, LirType::EnvironmentRef]
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "{context} is not one callable pair: {result_types:?}"
        )));
    }
    let ownership = match export.result_ownership.as_ref() {
        [function, environment] if function == environment => *function,
        ownership => {
            return Err(NativeJitError::InvalidInvocation(format!(
                "{context} has {} result-ownership entries for one callable pair",
                ownership.len()
            )));
        }
    };
    match ownership {
        ResultOwnership::Produced | ResultOwnership::Trivial => Ok(ownership),
        ResultOwnership::BorrowedFrom(source) => {
            Err(NativeJitError::UnsupportedBorrowedCallableResult {
                borrow_source: source,
            })
        }
    }
}

fn call_export(
    runtime: &NativeRuntimeContext,
    export: &NativeExport,
    output: &mut AlignedBuffer,
    input: &AlignedBuffer,
) -> i32 {
    let mut invocation = NativeInvocationContext::unobserved(runtime);
    let status = call_export_with_context(&mut invocation, export, output, input);
    invocation
        .finish()
        .unwrap_or_else(|_| std::process::abort());
    status
}

fn call_export_with_context(
    invocation: &mut NativeInvocationContext,
    export: &NativeExport,
    output: &mut AlignedBuffer,
    input: &AlignedBuffer,
) -> i32 {
    type ExportFunction =
        unsafe extern "C" fn(*mut NativeInvocationContext, *mut u8, *const u8) -> i32;
    let callable: ExportFunction = unsafe { std::mem::transmute(export.address) };
    unsafe {
        callable(
            invocation as *mut NativeInvocationContext,
            output.as_mut_ptr(),
            input.as_ptr(),
        )
    }
}

fn zero_scalar(ty: LirType) -> NativeJitResult<NativeScalar> {
    match ty {
        LirType::I64 => Ok(NativeScalar::I64(0)),
        LirType::Bool => Ok(NativeScalar::Bool(false)),
        _ => Err(NativeJitError::InvalidInvocation(format!(
            "safe Sprint 8A invocation does not expose {ty:?}"
        ))),
    }
}

fn decode_status(status: i32) -> NativeTrapCode {
    match status {
        super::abi::STATUS_INTEGER_DIVISION_BY_ZERO => NativeTrapCode::IntegerDivisionByZero,
        super::abi::STATUS_INTEGER_OVERFLOW => NativeTrapCode::IntegerOverflow,
        super::abi::STATUS_OUT_OF_MEMORY => NativeTrapCode::OutOfMemory,
        super::abi::STATUS_RECURSION_LIMIT => NativeTrapCode::RecursionLimit,
        crate::lir::status::STATUS_UNREACHABLE => NativeTrapCode::Unreachable,
        crate::lir::status::STATUS_INVALID_BOUNDS => NativeTrapCode::InvalidBounds,
        crate::lir::status::STATUS_INVALID_ENCODING_OR_CONVERSION => {
            NativeTrapCode::InvalidEncodingOrConversion
        }
        crate::lir::status::STATUS_IO_FAILURE => NativeTrapCode::IoFailure,
        crate::lir::status::STATUS_EXTERNAL_INPUT_DECODING_FAILURE => {
            NativeTrapCode::ExternalInputDecodingFailure
        }
        status if status >= crate::lir::status::STATUS_USER_BASE => {
            NativeTrapCode::User((status - crate::lir::status::STATUS_USER_BASE) as u32)
        }
        status => NativeTrapCode::User(status as u32),
    }
}

fn encode_outcome_status(outcome: &ExecutionOutcome) -> NativeJitResult<i32> {
    match outcome {
        ExecutionOutcome::Returned(_) => Ok(super::abi::STATUS_OK),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero) => {
            Ok(super::abi::STATUS_INTEGER_DIVISION_BY_ZERO)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow) => {
            Ok(super::abi::STATUS_INTEGER_OVERFLOW)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::OutOfMemory) => {
            Ok(super::abi::STATUS_OUT_OF_MEMORY)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::RecursionLimit) => {
            Ok(super::abi::STATUS_RECURSION_LIMIT)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::Unreachable) => {
            Ok(crate::lir::status::STATUS_UNREACHABLE)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::InvalidBounds) => {
            Ok(crate::lir::status::STATUS_INVALID_BOUNDS)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::InvalidEncodingOrConversion) => {
            Ok(crate::lir::status::STATUS_INVALID_ENCODING_OR_CONVERSION)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::IoFailure) => {
            Ok(crate::lir::status::STATUS_IO_FAILURE)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::ExternalInputDecodingFailure) => {
            Ok(crate::lir::status::STATUS_EXTERNAL_INPUT_DECODING_FAILURE)
        }
        ExecutionOutcome::Trapped(NativeTrapCode::User(code)) => {
            let code = i32::try_from(*code).map_err(|_| {
                NativeJitError::CleanupObservation("user trap code exceeds i32".into())
            })?;
            crate::lir::status::STATUS_USER_BASE
                .checked_add(code)
                .ok_or_else(|| {
                    NativeJitError::CleanupObservation("user trap status overflow".into())
                })
        }
    }
}

fn replay_cleanup_trace(
    report: &NativeCleanupEmissionReport,
    root_function: LirFunctionId,
    trace: &NativeCleanupTrace,
    status: i32,
) -> NativeJitResult<()> {
    use crate::lir::backend_legal::BackendCleanupDisposition;
    use crate::lir::status::BackendStatusIdentity;
    use cranelift_entity::EntityRef;

    let root = report
        .functions
        .get(root_function)
        .and_then(Option::as_ref)
        .ok_or_else(|| {
            NativeJitError::CleanupObservation("root function has no sealed emission report".into())
        })?;
    if status != 0
        && !root.failure_exits.iter().any(|exit| {
            exit.status == BackendStatusIdentity::CallReturnedStatus
                || exit.status.encode().ok() == Some(status)
        })
    {
        return Err(NativeJitError::CleanupObservation(
            "runtime failure status has no sealed native failure exit".into(),
        ));
    }

    let mut index = 0usize;
    let mut observed_cleanup = 0usize;
    while index < trace.events.len() {
        let event = trace.events[index];
        if event.tag != EVENT_CLEANUP_ACTION_STARTED {
            index += 1;
            continue;
        }
        if status == 0 {
            return Err(NativeJitError::CleanupObservation(format!(
                "success trace executes cleanup at event {index}"
            )));
        }
        let function = LirFunctionId::new(event.function as usize);
        let function_report = report
            .functions
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::CleanupObservation(format!(
                    "cleanup event {index} names missing function {}",
                    event.function
                ))
            })?;
        let pad = function_report
            .cleanup_pads
            .get(event.first as usize)
            .ok_or_else(|| {
                NativeJitError::CleanupObservation(format!(
                    "cleanup event {index} names missing pad {}",
                    event.first
                ))
            })?;
        let action = pad.actions.get(event.second as usize).ok_or_else(|| {
            NativeJitError::CleanupObservation(format!(
                "cleanup event {index} names missing action {}",
                event.second
            ))
        })?;
        let runtime_kind = match action.physical {
            BackendCleanupDisposition::EmittedRuntimeRelease { .. } => Some(1),
            BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. } => Some(2),
            BackendCleanupDisposition::EmittedRawDictionaryDestruction { .. } => Some(3),
            BackendCleanupDisposition::EmittedStackDictionaryDestruction { .. } => Some(4),
            BackendCleanupDisposition::ValidatedStackEnvironmentLifetimeEnd { .. }
            | BackendCleanupDisposition::ValidatedStackDictionaryLifetimeEnd { .. } => None,
        };
        if let Some(runtime_kind) = runtime_kind {
            let entered = trace.events.get(index + 1);
            let completed = trace.events.get(index + 2);
            if entered.is_none_or(|next| {
                next.tag != EVENT_CLEANUP_CALL_ENTERED
                    || next.function != event.function
                    || next.first != event.first
                    || next.second != event.second
                    || next.third != runtime_kind
            }) || completed.is_none_or(|next| {
                next.tag != EVENT_CLEANUP_CALL_COMPLETED
                    || next.function != event.function
                    || next.first != event.first
                    || next.second != event.second
                    || next.third != runtime_kind
            }) {
                return Err(NativeJitError::CleanupObservation(format!(
                    "runtime cleanup action at event {index} lacks exact enter/completion events"
                )));
            }
            index += 3;
        } else {
            let boundary = trace.events.get(index + 1);
            if boundary.is_none_or(|next| {
                next.tag != EVENT_PROOF_ONLY_BOUNDARY
                    || next.function != event.function
                    || next.first != event.first
                    || next.second != event.second
                    || next.third != 0
            }) {
                return Err(NativeJitError::CleanupObservation(format!(
                    "proof-only cleanup action at event {index} lacks its boundary"
                )));
            }
            index += 2;
        }
        observed_cleanup += 1;
    }
    if status != 0
        && root
            .failure_exits
            .iter()
            .all(|exit| exit.cleanup_actions == 0)
    {
        if observed_cleanup != 0 {
            return Err(NativeJitError::CleanupObservation(
                "empty-cleanup failure emitted cleanup actions".into(),
            ));
        }
    }
    Ok(())
}

impl Clone for JitArtifact {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl Drop for NativeClosureHandle {
    fn drop(&mut self) {
        if self.disposition == NativeRootDisposition::OwnedRcHeap && self.owns_root.get() {
            self.artifact
                .runtime
                .release_root(self.representation.environment as usize);
        }
    }
}

impl Drop for JitArtifactInner {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            // This is the last artifact/root reference, so no exported pointer
            // can be called after the module's code and data are released.
            unsafe { module.free_memory() };
        }
    }
}

fn validate_memory_layout(layout: &FlatMemoryPlan) -> NativeJitResult<()> {
    if layout.target != SelectedTarget::bootstrap_host().compact_fingerprint() {
        return Err(NativeJitError::InvalidInvocation(
            "host buffer plan target does not match the current host".into(),
        ));
    }
    for component in &layout.components {
        let width = host_scalar_width(component.ty)?;
        let end = component.offset.checked_add(width).ok_or_else(|| {
            NativeJitError::InvalidInvocation("host buffer offset overflow".into())
        })?;
        if end > layout.payload_size {
            return Err(NativeJitError::InvalidInvocation(format!(
                "component {:?} at {}..{} exceeds host buffer size {}",
                component.ty, component.offset, end, layout.payload_size
            )));
        }
    }
    Ok(())
}

fn validate_scalar_components(layout: &FlatMemoryPlan) -> NativeJitResult<()> {
    validate_memory_layout(layout)?;
    for component in &layout.components {
        if !matches!(component.ty, LirType::I64 | LirType::Bool) {
            return Err(NativeJitError::InvalidInvocation(format!(
                "safe scalar invocation does not expose {:?}",
                component.ty
            )));
        }
    }
    Ok(())
}

fn host_scalar_width(ty: LirType) -> NativeJitResult<u32> {
    match ty {
        LirType::I64 => Ok(std::mem::size_of::<i64>() as u32),
        LirType::I8 | LirType::Bool => Ok(std::mem::size_of::<u8>() as u32),
        LirType::Ptr
        | LirType::FunctionRef
        | LirType::EnvironmentRef
        | LirType::DroppingEnvironmentRef => Ok(std::mem::size_of::<usize>() as u32),
        _ => Err(NativeJitError::InvalidInvocation(format!(
            "safe Sprint 8A invocation does not expose {ty:?}"
        ))),
    }
}

struct AlignedBuffer {
    words: Vec<u64>,
    len: usize,
}

impl AlignedBuffer {
    fn new(layout: &FlatMemoryPlan) -> NativeJitResult<Self> {
        if layout.payload_alignment > std::mem::align_of::<u64>() as u32 {
            return Err(NativeJitError::InvalidInvocation(format!(
                "host buffer requires unsupported alignment {}",
                layout.payload_alignment
            )));
        }
        let len = usize::try_from(layout.payload_size).map_err(|_| {
            NativeJitError::InvalidInvocation("host buffer size does not fit usize".into())
        })?;
        let words = len.div_ceil(std::mem::size_of::<u64>()).max(1);
        Ok(Self {
            words: vec![0; words],
            len,
        })
    }

    fn as_ptr(&self) -> *const u8 {
        self.words.as_ptr().cast()
    }

    fn as_mut_ptr(&mut self) -> *mut u8 {
        self.words.as_mut_ptr().cast()
    }

    fn write(&mut self, ty: LirType, offset: u32, value: NativeScalar) -> NativeJitResult<()> {
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_mut_ptr().add(offset as usize) };
        match (ty, value) {
            (LirType::I64, NativeScalar::I64(value)) => unsafe {
                pointer.cast::<i64>().write_unaligned(value)
            },
            (LirType::Bool, NativeScalar::Bool(value)) => unsafe { pointer.write(u8::from(value)) },
            _ => {
                return Err(NativeJitError::InvalidInvocation(format!(
                    "argument {value:?} does not match {ty:?}"
                )));
            }
        }
        Ok(())
    }

    fn read(&self, ty: LirType, offset: u32) -> NativeJitResult<NativeScalar> {
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_ptr().add(offset as usize) };
        match ty {
            LirType::I64 => Ok(NativeScalar::I64(unsafe {
                pointer.cast::<i64>().read_unaligned()
            })),
            LirType::Bool => Ok(NativeScalar::Bool(unsafe { pointer.read() != 0 })),
            _ => Err(NativeJitError::InvalidInvocation(format!(
                "result type {ty:?} is not a safe Sprint 8A scalar"
            ))),
        }
    }

    fn write_pointer(&mut self, ty: LirType, offset: u32, value: usize) -> NativeJitResult<()> {
        if !matches!(
            ty,
            LirType::Ptr
                | LirType::FunctionRef
                | LirType::EnvironmentRef
                | LirType::DroppingEnvironmentRef
        ) {
            return Err(NativeJitError::InvalidInvocation(format!(
                "{ty:?} is not a pointer component"
            )));
        }
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_mut_ptr().add(offset as usize) };
        unsafe { pointer.cast::<usize>().write_unaligned(value) };
        Ok(())
    }

    fn read_pointer(&self, ty: LirType, offset: u32) -> NativeJitResult<usize> {
        if !matches!(
            ty,
            LirType::Ptr
                | LirType::FunctionRef
                | LirType::EnvironmentRef
                | LirType::DroppingEnvironmentRef
        ) {
            return Err(NativeJitError::InvalidInvocation(format!(
                "{ty:?} is not a pointer component"
            )));
        }
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_ptr().add(offset as usize) };
        Ok(unsafe { pointer.cast::<usize>().read_unaligned() })
    }

    fn check_access(&self, ty: LirType, offset: u32) -> NativeJitResult<()> {
        let width = usize::try_from(host_scalar_width(ty)?).map_err(|_| {
            NativeJitError::InvalidInvocation("host scalar width does not fit usize".into())
        })?;
        let offset = usize::try_from(offset).map_err(|_| {
            NativeJitError::InvalidInvocation("host buffer offset does not fit usize".into())
        })?;
        let end = offset.checked_add(width).ok_or_else(|| {
            NativeJitError::InvalidInvocation("host buffer access overflow".into())
        })?;
        if end > self.len {
            return Err(NativeJitError::InvalidInvocation(format!(
                "host buffer access {offset}..{end} exceeds {} bytes",
                self.len
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::lowering_plan::RepresentationId;
    use crate::lir::backend_legal::{
        BackendCleanupActionBinding, BackendCleanupDisposition, BackendFailureSite,
        FlatMemoryComponent, FlatMemoryPlan, MemoryComponentOwnership,
    };
    use crate::lir::ids::{BackendBlockId, BackendValueId, OwnershipAtomId};
    use crate::lir::provenance::CleanupAction;

    #[test]
    fn native_observation_has_no_global_or_fabricated_thread_authority() {
        let runtime = include_str!("runtime.rs");
        let artifact = include_str!("artifact.rs");
        for forbidden in [
            concat!("thread_", "local!"),
            concat!("static ", "mut"),
            concat!("unsafe impl ", "Send"),
            concat!("unsafe impl ", "Sync"),
            concat!("Atomic", "U64"),
            concat!("Atomic", "Usize"),
            concat!("Mutex<", "NativeCleanupObserverContext"),
        ] {
            assert!(!runtime.contains(forbidden), "runtime contains {forbidden}");
            assert!(
                !artifact.contains(forbidden),
                "artifact contains {forbidden}"
            );
        }
        assert!(!runtime.contains(concat!("observer: UnsafeCell", "<Option<Box<")));
        assert!(runtime.contains(concat!("struct Native", "InvocationContext")));
        assert!(runtime.contains(concat!(
            "observer: Option<NonNull<",
            "NativeCleanupObserverContext>>"
        )));
        assert!(artifact.contains(concat!("_not_send_sync: PhantomData<", "Rc<()>>")));
    }

    #[test]
    fn host_layout_rejects_components_that_cross_the_logical_buffer() {
        let layout = FlatMemoryPlan {
            target: SelectedTarget::bootstrap_host().compact_fingerprint(),
            components: vec![FlatMemoryComponent {
                component: 0,
                ty: LirType::I64,
                offset: 1,
                alignment: 1,
                path: smallvec::smallvec![0],
                ownership: MemoryComponentOwnership::Trivial,
            }],
            payload_size: 8,
            payload_alignment: 1,
        };
        assert!(validate_scalar_components(&layout).is_err());
    }

    #[test]
    fn cleanup_replay_requires_exact_runtime_action_kind_and_order() {
        use super::super::emission_validation::{
            NativeCleanupPadReport, NativeFailureExitReport, NativeFunctionCleanupEmissionReport,
        };
        use super::super::observation::{
            EVENT_CLEANUP_ACTION_STARTED, EVENT_CLEANUP_CALL_COMPLETED, EVENT_CLEANUP_CALL_ENTERED,
            EVENT_FAILURE_PROPAGATED, EVENT_FAILURE_SELECTED, EVENT_FUNCTION_ENTERED,
            EVENT_RECURSION_ENTERED, EVENT_RECURSION_LEFT, NativeCleanupRuntimeEvent,
        };
        use crate::lir::status::BackendStatusIdentity;

        let function = LirFunctionId::from_u32(0);
        let mut report = NativeCleanupEmissionReport::new();
        report
            .insert(
                function,
                NativeFunctionCleanupEmissionReport {
                    function,
                    failure_exits: Box::new([NativeFailureExitReport {
                        backend_site: BackendFailureSite::Terminal {
                            block: BackendBlockId::from_u32(0),
                        },
                        status: BackendStatusIdentity::IntegerDivisionByZero,
                        cleanup_actions: 1,
                    }]),
                    cleanup_pads: Box::new([NativeCleanupPadReport {
                        actions: Box::new([BackendCleanupActionBinding {
                            logical_action: CleanupAction::ReleaseAtom(OwnershipAtomId::from_u32(
                                0,
                            )),
                            physical: BackendCleanupDisposition::EmittedRuntimeRelease {
                                atom: OwnershipAtomId::from_u32(0),
                                operand: BackendValueId::from_u32(0),
                                representation: RepresentationId::from_u32(0),
                            },
                        }]),
                        dynamic_parameter_types: Box::new(["i64".into()]),
                        runtime_action_count: 1,
                        proof_only_action_count: 0,
                    }]),
                    recursion_guarded: true,
                    fatal_exit_count: 0,
                    success_status_writes: 1,
                    failure_status_writes: 1,
                },
            )
            .unwrap();
        let event = |tag, first, second, third| NativeCleanupRuntimeEvent {
            tag,
            function: function.as_u32(),
            first,
            second,
            third,
        };
        let mut trace = NativeCleanupTrace {
            invocation_ordinal: 0,
            events: Box::new([
                event(EVENT_FUNCTION_ENTERED, 0, 0, 0),
                event(EVENT_RECURSION_ENTERED, 0, 0, 0),
                event(
                    EVENT_FAILURE_SELECTED,
                    super::super::abi::STATUS_INTEGER_DIVISION_BY_ZERO as u32,
                    0,
                    0,
                ),
                event(EVENT_CLEANUP_ACTION_STARTED, 0, 0, 0),
                event(EVENT_CLEANUP_CALL_ENTERED, 0, 0, 1),
                event(EVENT_CLEANUP_CALL_COMPLETED, 0, 0, 1),
                event(EVENT_RECURSION_LEFT, 0, 0, 0),
                event(
                    EVENT_FAILURE_PROPAGATED,
                    super::super::abi::STATUS_INTEGER_DIVISION_BY_ZERO as u32,
                    0,
                    0,
                ),
            ]),
        };
        replay_cleanup_trace(
            &report,
            function,
            &trace,
            super::super::abi::STATUS_INTEGER_DIVISION_BY_ZERO,
        )
        .unwrap();
        trace.events[4].third = 2;
        assert!(
            replay_cleanup_trace(
                &report,
                function,
                &trace,
                super::super::abi::STATUS_INTEGER_DIVISION_BY_ZERO,
            )
            .is_err()
        );
    }

    #[test]
    fn aligned_buffer_checks_bounds_before_pointer_arithmetic() {
        let layout = FlatMemoryPlan {
            target: SelectedTarget::bootstrap_host().compact_fingerprint(),
            components: Vec::new(),
            payload_size: 1,
            payload_alignment: 1,
        };
        let mut buffer = AlignedBuffer::new(&layout).unwrap();
        assert!(buffer.write(LirType::I64, 0, NativeScalar::I64(1)).is_err());
    }

    #[test]
    fn pointer_pair_requires_explicit_callable_result_identity() {
        let component = |index, ty, offset| FlatMemoryComponent {
            component: index,
            ty,
            offset,
            alignment: 8,
            path: smallvec::smallvec![index],
            ownership: MemoryComponentOwnership::Trivial,
        };
        let layout = FlatMemoryPlan {
            target: SelectedTarget::bootstrap_host().compact_fingerprint(),
            components: vec![
                component(0, LirType::FunctionRef, 0),
                component(1, LirType::EnvironmentRef, 8),
            ],
            payload_size: 16,
            payload_alignment: 8,
        };

        let export = |callable_result, result_ownership| NativeExport {
            address: 0,
            parameters: FlatMemoryPlan {
                target: SelectedTarget::bootstrap_host().compact_fingerprint(),
                components: Vec::new(),
                payload_size: 0,
                payload_alignment: 1,
            },
            parameter_ownership: Box::new([]),
            parameter_callables: Box::new([]),
            results: layout.clone(),
            result_ownership,
            callable_result,
        };

        assert!(
            validate_callable_result(
                &export(None, Box::new([ResultOwnership::Produced; 2])),
                "test result"
            )
            .is_err()
        );
        assert_eq!(
            validate_callable_result(
                &export(
                    Some(CallableEntrySignatureId::from_u32(0)),
                    Box::new([ResultOwnership::Produced; 2]),
                ),
                "test result"
            )
            .unwrap(),
            ResultOwnership::Produced
        );
        assert!(
            validate_callable_result(
                &export(
                    Some(CallableEntrySignatureId::from_u32(0)),
                    Box::new([ResultOwnership::Produced]),
                ),
                "test result"
            )
            .is_err()
        );
        assert!(matches!(
            validate_callable_result(
                &export(
                    Some(CallableEntrySignatureId::from_u32(0)),
                    Box::new(
                        [ResultOwnership::BorrowedFrom(crate::lir::types::BorrowSource::Parameter(
                            0
                        )); 2]
                    ),
                ),
                "test result"
            ),
            Err(NativeJitError::UnsupportedBorrowedCallableResult {
                borrow_source: crate::lir::types::BorrowSource::Parameter(0)
            })
        ));
        assert!(matches!(
            validate_callable_result(
                &export(
                    Some(CallableEntrySignatureId::from_u32(0)),
                    Box::new(
                        [ResultOwnership::BorrowedFrom(
                            crate::lir::types::BorrowSource::HiddenEnvironment,
                        ); 2]
                    ),
                ),
                "test result"
            ),
            Err(NativeJitError::UnsupportedBorrowedCallableResult {
                borrow_source: crate::lir::types::BorrowSource::HiddenEnvironment
            })
        ));
    }

    #[test]
    fn whole_call_alias_preflight_rejects_intersections_and_repeated_consumption() {
        let consumed = [ConsumedHostClosure {
            argument: 0,
            identity: 7_u8,
        }];
        let borrowed_argument = [BorrowedHostClosure {
            position: NativeClosureBorrowPosition::UserArgument(1),
            identity: 7_u8,
        }];
        assert!(matches!(
            validate_host_closure_aliases(&consumed, &borrowed_argument),
            Err(NativeJitError::ConsumedBorrowedClosureAlias {
                consumed_argument: 0,
                borrowed_position: NativeClosureBorrowPosition::UserArgument(1),
            })
        ));

        let borrowed_prefix = [BorrowedHostClosure {
            position: NativeClosureBorrowPosition::CallablePrefix,
            identity: 7_u8,
        }];
        assert!(matches!(
            validate_host_closure_aliases(&consumed, &borrowed_prefix),
            Err(NativeJitError::ConsumedBorrowedClosureAlias {
                consumed_argument: 0,
                borrowed_position: NativeClosureBorrowPosition::CallablePrefix,
            })
        ));

        let repeated = [
            ConsumedHostClosure {
                argument: 0,
                identity: 7_u8,
            },
            ConsumedHostClosure {
                argument: 2,
                identity: 7_u8,
            },
        ];
        assert!(matches!(
            validate_host_closure_aliases(&repeated, &[]),
            Err(NativeJitError::RepeatedConsumedClosureAlias {
                first_argument: 0,
                second_argument: 2,
            })
        ));

        let distinct = [ConsumedHostClosure {
            argument: 0,
            identity: 11_u8,
        }];
        let distinct_borrow = [BorrowedHostClosure {
            position: NativeClosureBorrowPosition::UserArgument(1),
            identity: 12_u8,
        }];
        validate_host_closure_aliases(&distinct, &distinct_borrow).unwrap();
    }

    #[test]
    fn native_export_result_ownership_must_match_flat_backend_authority() {
        let component = |index, ty, offset| FlatMemoryComponent {
            component: index,
            ty,
            offset,
            alignment: 8,
            path: smallvec::smallvec![index],
            ownership: MemoryComponentOwnership::Trivial,
        };
        let export = |result_ownership| NativeExport {
            address: 0,
            parameters: FlatMemoryPlan {
                target: SelectedTarget::bootstrap_host().compact_fingerprint(),
                components: Vec::new(),
                payload_size: 0,
                payload_alignment: 1,
            },
            parameter_ownership: Box::new([]),
            parameter_callables: Box::new([]),
            results: FlatMemoryPlan {
                target: SelectedTarget::bootstrap_host().compact_fingerprint(),
                components: vec![
                    component(0, LirType::FunctionRef, 0),
                    component(1, LirType::EnvironmentRef, 8),
                ],
                payload_size: 16,
                payload_alignment: 8,
            },
            result_ownership,
            callable_result: Some(CallableEntrySignatureId::from_u32(0)),
        };
        let function = LirFunctionId::from_u32(0);
        let expected = [ResultOwnership::Produced; 2];
        validate_export_result_ownership_against(
            function,
            "test export",
            &export(Box::new(expected)),
            &expected,
        )
        .unwrap();
        assert!(matches!(
            validate_export_result_ownership_against(
                function,
                "test export",
                &export(Box::new([])),
                &expected,
            ),
            Err(NativeArtifactAuthorityError::ResultOwnershipArityMismatch {
                expected: 2,
                actual: 0,
                ..
            })
        ));
        assert!(matches!(
            validate_export_result_ownership_against(
                function,
                "test export",
                &export(Box::new([ResultOwnership::Trivial; 2])),
                &expected,
            ),
            Err(NativeArtifactAuthorityError::ResultOwnershipMismatch { .. })
        ));
    }

    #[test]
    fn native_host_ownership_authority_is_architecturally_explicit() {
        let artifact = include_str!("artifact.rs");
        let emitter = include_str!("emitter.rs");
        let backend = include_str!("../../lir/backend_legal.rs");
        assert!(artifact.contains("pub result_ownership: Box<[ResultOwnership]>,"));
        assert!(emitter.contains("result_ownership: flattened_result_ownership"));
        assert!(backend.contains("result_ownership: SecondaryMap<LirFunctionId"));
        assert!(artifact.contains("HostClosureIdentity(NonNull<NativeClosureHandle>)"));
        assert!(artifact.contains("NativeClosureBorrowPosition::CallablePrefix"));
        assert!(artifact.contains("validate_host_closure_aliases(&consumed, &borrowed)?;"));
        assert!(artifact.contains("ResultOwnership::BorrowedFrom(source)"));
        assert!(artifact.contains("UnsupportedBorrowedCallableResult"));

        let preflight = artifact
            .split_once("fn prepare_host_invocation")
            .unwrap()
            .1
            .split_once("fn validate_callable_result")
            .unwrap()
            .0;
        assert!(
            preflight.find("validate_host_closure_aliases").unwrap()
                < preflight
                    .find("let mut input = AlignedBuffer::new")
                    .unwrap()
        );
        let alias_validator = artifact
            .split_once("fn validate_host_closure_aliases")
            .unwrap()
            .1
            .split_once("fn prepare_host_invocation")
            .unwrap()
            .0;
        assert!(!alias_validator.contains("representation.function"));
        assert!(!alias_validator.contains("representation.environment"));
    }

    #[test]
    fn unreachable_and_user_trap_one_decode_to_distinct_identities() {
        assert_eq!(
            decode_status(crate::lir::status::STATUS_UNREACHABLE),
            NativeTrapCode::Unreachable
        );
        assert_eq!(
            decode_status(crate::lir::status::STATUS_USER_BASE + 1),
            NativeTrapCode::User(1)
        );
    }
}

impl JitArtifact {
    #[cfg(test)]
    pub(crate) fn native_s2_plan_for_test(&self, entry: LirFunctionId)
        -> Option<&crate::lir::backend_legal::native_s2_plan::NativeS2SourcePlan> {
        self.inner.backend_authority.native_s2_plan(entry)
    }
}

impl JitArtifact {
    #[cfg(test)]
    pub(crate) fn native_l1_plan_for_test(&self, entry: LirFunctionId)
        -> Option<&crate::lir::backend_legal::native_l1_plan::NativeL1SourcePlan> {
        self.inner.backend_authority.native_l1_plan(entry)
    }
}

#[cfg(all(test, target_pointer_width="64"))]
#[path="native_l1_entry.rs"]
pub(crate) mod native_l1_entry;

#[cfg(test)]
#[path = "cp001_f01_f04_tests.rs"]
mod cp001_f01_f04_tests;
