use crate::compiler::lowering_plan::RepresentationId;
use crate::pcg::ids::StructureId;
use smallvec::SmallVec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
    /// Exclusive destruction capability passed only to generated drop glue.
    DroppingEnvironmentRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AbiParameterRole {
    HiddenEnvironment,
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterOwnership {
    Trivial,
    Borrowed,
    Consumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorrowSource {
    Static,
    Parameter(u16),
    HiddenEnvironment,
    Projection,
    StackEnvironment {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackEnvironmentSlot,
    },
    StackDictionary {
        owner: crate::pcg::ids::DefId,
        slot: crate::lir::ids::StackDictionarySlot,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultOwnership {
    Trivial,
    Produced,
    BorrowedFrom(BorrowSource),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiParameter {
    pub ty: LirType,
    pub representation: RepresentationId,
    pub role: AbiParameterRole,
    pub ownership: ParameterOwnership,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiResult {
    pub ty: LirType,
    pub representation: RepresentationId,
    pub ownership: ResultOwnership,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbiSignature {
    pub params: SmallVec<[AbiParameter; 4]>,
    pub returns: SmallVec<[AbiResult; 2]>,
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
    pub binder: crate::pcg::ids::MonoBinderId,
    pub representation: RepresentationId,
    pub location: CaptureLocation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldOwnership {
    Trivial,
    Borrowed,
    Owned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosureField {
    pub capture: crate::lir::ids::CaptureFieldId,
    pub representation: RepresentationId,
    pub offset: u32,
    pub ownership: FieldOwnership,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhysicalClosureLayout {
    /// Contains environment payload fields only. Callable code is a separate
    /// FunctionRef component of the native callable bundle.
    pub fields: Vec<ClosureField>,
    pub payload_size: u32,
    pub payload_alignment: u32,
}

pub type ClosureLayout = PhysicalClosureLayout;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropAction {
    ReleaseField {
        field: crate::lir::ids::CaptureFieldId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropPlan {
    pub layout: crate::lir::ids::ClosureLayoutId,
    pub actions: Vec<DropAction>,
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
