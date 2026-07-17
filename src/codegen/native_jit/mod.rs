//! Fresh Cranelift JIT backend for backend-legal LIR.
//!
//! This module deliberately has no dependency on PCG, semantic navigation, or
//! abstract LIR. Storage legalization and ownership validation must already be
//! complete before native emission begins.

mod abi;
mod artifact;
mod declarations;
mod emitter;
mod preflight;
mod runtime;
mod target;

pub use artifact::{
    ExecutionOutcome, JitArtifact, NativeArgument, NativeClosureHandle, NativeClosureOutcome,
    NativeFunctionAudit, NativeRootDisposition, NativeScalar, NativeTrapCode,
};
pub use runtime::{NativeRcDescriptor, NativeRuntimeState, NormalizedOwnershipEvent};

use crate::lir::backend_legal::BackendLegalLirModule;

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
    #[error("invalid native invocation: {0}")]
    InvalidInvocation(String),
    #[error("Cranelift setup failed: {0}")]
    Cranelift(String),
    #[error(transparent)]
    Module(#[from] cranelift_module::ModuleError),
}

pub type NativeJitResult<T> = Result<T, NativeJitError>;

/// Compile a fully ownership-validated, storage-legal artifact for the current
/// host. The selected target embedded in the artifact is checked against the
/// actual Cranelift ISA before any declaration is emitted.
pub fn compile(module: BackendLegalLirModule) -> NativeJitResult<JitArtifact> {
    emitter::compile(module)
}
