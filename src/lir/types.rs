use crate::compiler::lowering_plan::RepresentationId;
use crate::pcg::ids::StructureId;
use smallvec::SmallVec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LirType {
    I64,
    F64,
    Ptr,
    I32,
    I16,
    I8,
    Bool,
    FunctionRef,
    EnvironmentRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiParameterRole {
    HiddenEnvironment,
    User,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiParameter {
    pub ty: LirType,
    pub representation: RepresentationId,
    pub role: AbiParameterRole,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiSignature {
    pub params: SmallVec<[AbiParameter; 4]>,
    pub returns: SmallVec<[LirType; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureLocation {
    Elided,
    DirectComponent {
        index: u16,
    },
    EnvironmentField {
        field: crate::lir::ids::CaptureFieldId,
        offset: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureLayoutEntry {
    pub binder: crate::pcg::ids::BoundId,
    pub representation: RepresentationId,
    pub location: CaptureLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureLayout {
    pub captures: Vec<CaptureLayoutEntry>,
    pub environment_representation: RepresentationId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureRepresentation {
    pub code_type: LirType,
    pub environment_type: LirType,
    pub entry_signature: crate::lir::ids::AbiSignatureId,
    pub environment_layout: crate::lir::ids::ClosureLayoutId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallableRepresentation {
    Static {
        function: crate::lir::ids::LirFunctionId,
    },
    Closure {
        code: crate::lir::ids::ValueId,
        environment: crate::lir::ids::ValueId,
        signature: crate::lir::ids::AbiSignatureId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PassBy {
    Register(SmallVec<[LirType; 6]>),
    StackAggregate(u32), // LayoutId
    HeapPointer(u32),    // LayoutId
    ZeroSized,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConcreteMorphismSignature {
    pub source: StructureId,
    pub target: StructureId,
}
