//! Fresh Cranelift JIT backend for backend-legal LIR.
//!
//! This module deliberately has no dependency on PCG, semantic navigation, or
//! abstract LIR. Storage legalization and ownership validation must already be
//! complete before native emission begins.

mod abi;
#[cfg(feature = "heap-vector-pilot")]
mod aligned_buffer;
mod artifact;
mod declarations;
mod emission_validation;
mod emitter;
mod fatal_evidence;
#[cfg(feature = "heap-vector-pilot")]
mod managed_vector_map_kernel;
#[cfg(feature = "heap-vector-pilot")]
mod managed_vector_trace_kernel;
mod observation;
mod preflight;
mod runtime;
#[cfg(all(test, target_pointer_width="64"))]
pub(crate) use runtime::l1_control::{NativeL1Control, NativeL1Cuts, WordMutation};
#[cfg(all(test, target_pointer_width="64"))]
pub(crate) use artifact::native_l1_entry::NativeL1RunEvidence;
mod target;
#[cfg(feature = "heap-vector-pilot")]
mod vector_kernel;
#[cfg(feature = "heap-vector-pilot")]
mod vector_map_consumed_kernel;
#[cfg(feature = "heap-vector-pilot")]
mod vector_pair_kernel;

pub use artifact::{
    ExecutionOutcome, JitArtifact, NativeArgument, NativeArtifactAuthorityError,
    NativeClosureHandle, NativeClosureOutcome, NativeFunctionAudit, NativeRootDisposition,
    NativeScalar, NativeTrapCode,
};
pub(crate) use emission_validation::NativeCleanupEmissionReport;
#[cfg(all(test, target_pointer_width = "64"))]
pub(crate) use emission_validation::g107_f02_probe;
#[cfg(feature = "heap-vector-pilot")]
pub use managed_vector_map_kernel::{
    FactoryEnvironmentLowering, LogicalFunctionIdentity, NativeManagedMapCallable,
    NativeManagedMapContract, NativeManagedMapFinalLifecycleReport, NativeManagedMapInput,
    NativeManagedMapInvocationSession, NativeManagedMapKernel, NativeManagedMapKernelAudit,
    NativeManagedMapKernelPlan, NativeManagedMapReport, NativeManagedMapSemanticEvent,
    NativeManagedMapTransactionReport, NativeManagedMapValues, NativePostMapLifecycleState,
    canonical_managed_map_trace, canonical_retained_output_map_trace,
    compile_native_managed_map_kernel, derive_native_managed_map_kernel_plan,
    verify_native_managed_map_report,
};
#[cfg(feature = "heap-vector-pilot")]
pub use managed_vector_trace_kernel::{
    NativeManagedVectorTraceKernel, NativeManagedVectorTraceKernelAudit,
    NativeManagedVectorTraceReport, compile_managed_vector_trace_kernel,
};
pub use runtime::{NativeRcDescriptor, NativeRuntimeState, NormalizedOwnershipEvent};
#[cfg(feature = "heap-vector-pilot")]
pub use vector_kernel::{
    NativeVectorI64Kernel, NativeVectorI64KernelAudit, NativeVectorI64PrimitiveTransform,
    NativeVectorI64Transform, compile_vector_i64_kernel,
};
#[cfg(feature = "heap-vector-pilot")]
pub use vector_map_consumed_kernel::{
    NativeConsumedVectorMapKernel, NativeConsumedVectorMapKernelAudit,
    NativeConsumedVectorMapReport, compile_consumed_vector_map_kernel,
};
#[cfg(feature = "heap-vector-pilot")]
pub use vector_pair_kernel::{
    NativeVectorPairI64Kernel, NativeVectorPairI64KernelAudit, compile_vector_pair_i64_kernel,
};

use crate::lir::backend_legal::BackendLegalLirModule;
use crate::lir::types::BorrowSource;

/// Immutable authority proving that backend-legal validation and native
/// preflight both succeeded for the enclosed module. No mutable view of the
/// validated IR is exposed.
pub struct ValidatedBackendLegalLirModule {
    module: BackendLegalLirModule,
}

impl ValidatedBackendLegalLirModule {
    fn validate(module: BackendLegalLirModule) -> NativeJitResult<Self> {
        module
            .selected_target
            .validate_integrity()
            .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
        preflight::validate(&module)?;
        module
            .validate_for_target(&module.selected_target)
            .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
        Ok(Self { module })
    }

    pub fn module(&self) -> &BackendLegalLirModule {
        &self.module
    }

    fn into_inner(self) -> BackendLegalLirModule {
        self.module
    }
}

#[derive(Debug, thiserror::Error)]
pub enum NativeJitError {
    #[error("native target does not match backend-legal LIR: {0}")]
    TargetMismatch(String),
    #[error("unsupported backend-legal instruction in the native backend: {0}")]
    UnsupportedInstruction(String),
    #[error("unsupported native value shape: {0}")]
    UnsupportedValueShape(String),
    #[error("missing native declaration: {0}")]
    MissingDeclaration(String),
    #[error("missing native SSA value: {0}")]
    MissingValue(String),
    #[error("invalid backend-legal control flow: {0}")]
    InvalidControlFlow(String),
    #[error("generated Cranelift cleanup/status validation failed: {0}")]
    NativeEmissionValidation(String),
    #[error("native recoverable-cleanup observation failed: {0}")]
    CleanupObservation(String),
    #[error("invalid native invocation: {0}")]
    InvalidInvocation(String),
    #[error(
        "closure handle consumed at logical argument {consumed_argument} is also borrowed by {borrowed_position:?}"
    )]
    ConsumedBorrowedClosureAlias {
        consumed_argument: usize,
        borrowed_position: NativeClosureBorrowPosition,
    },
    #[error(
        "closure handle is consumed more than once at logical arguments {first_argument} and {second_argument}"
    )]
    RepeatedConsumedClosureAlias {
        first_argument: usize,
        second_argument: usize,
    },
    #[error(
        "borrowed callable result {borrow_source:?} cannot be published as an owning host handle"
    )]
    UnsupportedBorrowedCallableResult { borrow_source: BorrowSource },
    #[error("trivial callable result is not backed by an immortal static environment")]
    TrivialCallableResultRequiresImmortalStatic,
    #[error("produced managed environment could not be adopted safely: {0}")]
    UnadoptedProducedEnvironment(String),
    #[error("native managed-vector trace observer failed closed: {0}")]
    ManagedVectorTraceObserver(String),
    #[error("Cranelift setup failed: {0}")]
    Cranelift(String),
    #[error(transparent)]
    Module(#[from] cranelift_module::ModuleError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeClosureBorrowPosition {
    CallablePrefix,
    UserArgument(usize),
}

pub type NativeJitResult<T> = Result<T, NativeJitError>;

/// Compile a fully ownership-validated, storage-legal artifact for the current
/// host. The selected target embedded in the artifact is checked against the
/// actual Cranelift ISA before any declaration is emitted.
pub fn compile(module: BackendLegalLirModule) -> NativeJitResult<JitArtifact> {
    emitter::compile(
        ValidatedBackendLegalLirModule::validate(module)?,
        observation::NativeObservationMode::Disabled,
    )
}

#[cfg(test)]
pub(crate) fn compile_observed(module: BackendLegalLirModule) -> NativeJitResult<JitArtifact> {
    emitter::compile(
        ValidatedBackendLegalLirModule::validate(module)?,
        observation::NativeObservationMode::CleanupTrace,
    )
}

#[cfg(all(test, target_pointer_width = "64"))] // public S2 native admission is HELD; reached only from tests
pub(crate) use runtime::prepared_s2::{NativePreparedS2, native_s2_call};

#[cfg(test)]
pub(crate) use runtime::p0_s2_context_call;

#[cfg(all(test,target_pointer_width="64"))]
pub(crate) use runtime::native_s2_context_cleanup_for_test;

#[cfg(all(test,target_pointer_width="64"))]
pub(crate) use runtime::NativeS2CaptureDescriptor;

#[cfg(all(test,target_pointer_width="64"))]
pub(crate) use runtime::prepared_rc_activation_for_test;

#[cfg(all(test, target_pointer_width = "64"))]
pub(crate) use preflight::validate;

// R0 preparation component only; the generated-native loop entrance remains held.
#[cfg(all(test, target_pointer_width = "64"))]
mod native_l1_frames;

// R1: actual prepared task/arena/ticket operations composed with the word
// component. This is still a test component, not generated-source admission.
#[cfg(all(test, target_pointer_width = "64"))]
mod native_l1_prepared;
