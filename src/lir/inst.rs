use crate::lir::ids::{AggregateConsumeId, BlockId, LirFunctionId, ValueId};
use crate::lir::types::LirType;
use crate::pcg::arena::SourceAnchor;
use smallvec::SmallVec;

pub struct InstructionData {
    pub operation: Instruction,
    pub results: SmallVec<[ValueId; 2]>,
    pub provenance: SourceAnchor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntCondition {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoisonReason {
    InactiveSumPayload { variant: u32, slot: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    Poison {
        ty: LirType,
        reason: PoisonReason,
    },
    IConst {
        value: i64,
    },
    IAdd {
        lhs: ValueId,
        rhs: ValueId,
    },
    ISub {
        lhs: ValueId,
        rhs: ValueId,
    },
    IMul {
        lhs: ValueId,
        rhs: ValueId,
    },
    IDiv {
        lhs: ValueId,
        rhs: ValueId,
    },
    IMod {
        lhs: ValueId,
        rhs: ValueId,
    },
    ICmp {
        cond: IntCondition,
        lhs: ValueId,
        rhs: ValueId,
    },

    Load {
        address: ValueId,
        offset: i32,
        ty: LirType,
    },
    Store {
        address: ValueId,
        offset: i32,
        value: ValueId,
    },

    CallStatic {
        function: LirFunctionId,
        args: SmallVec<[ValueId; 4]>,
    },
    CallIndirect {
        callee: ValueId,
        signature: crate::lir::ids::AbiSignatureId,
        arguments: SmallVec<[ValueId; 4]>,
    },
    FunctionRef {
        function: LirFunctionId,
    },
    MakeEnvironment {
        plan: crate::lir::ids::ClosurePlanId,
        captures: SmallVec<[ValueId; 4]>,
    },
    LoadCapture {
        environment: ValueId,
        capture: u16,
    },
    /// SSA alias created by a managed aggregate projection. It has no runtime
    /// effect; the fresh result exists so borrowed provenance never rewrites
    /// the ownership identity of the parent aggregate's physical value.
    BorrowProjection {
        value: ValueId,
    },
    /// Infallibly decomposes every field of a direct or proven-exclusive
    /// aggregate. The referenced provenance record atomically replaces all
    /// owned source obligations with the result obligations.
    ConsumeAggregate {
        consume: AggregateConsumeId,
        values: SmallVec<[ValueId; 4]>,
    },
    /// Destructively extracts one owned field while an environment is being
    /// exclusively destroyed. Legal only in generated drop glue.
    TakeOwnedCaptureForDrop {
        environment: ValueId,
        field: crate::lir::ids::CaptureFieldId,
    },

    Retain {
        value: ValueId,
    },
    Release {
        value: ValueId,
    },
}

pub struct TerminatorData {
    pub operation: Terminator,
    pub provenance: SourceAnchor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwitchArm {
    pub value: u64,
    pub target: BlockId,
    pub args: SmallVec<[ValueId; 4]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Terminator {
    Return {
        values: SmallVec<[ValueId; 4]>,
    },
    Jump {
        target: BlockId,
        args: SmallVec<[ValueId; 4]>,
    },
    Branch {
        condition: ValueId,
        then_target: BlockId,
        then_args: SmallVec<[ValueId; 4]>,
        else_target: BlockId,
        else_args: SmallVec<[ValueId; 4]>,
    },
    Switch {
        discriminant: ValueId,
        arms: Vec<SwitchArm>,
        default_target: BlockId,
        default_args: SmallVec<[ValueId; 4]>,
    },
    Trap {
        code: u32,
    },
    Unreachable,
}
