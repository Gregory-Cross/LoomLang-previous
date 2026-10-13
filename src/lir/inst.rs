use crate::lir::ids::{
    AggregateConsumeId, BlockId, LirFunctionId, MaterializedSumLayoutId, StaticDictionaryId,
    SumConsumeId, ValueId,
};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SumVariant {
    Left,
    Right,
}

impl SumVariant {
    pub const fn ordinal(self) -> usize {
        match self {
            Self::Left => 0,
            Self::Right => 1,
        }
    }

    pub const fn tag(self) -> u8 {
        self.ordinal() as u8
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Instruction {
    /// Static binary selection with the complete retained logical schema and
    /// whole source bundle. `values` contains only the selected runtime lanes;
    /// the source bundle retains every original field as a schema witness, even
    /// after an unselected owner is consumed. A consuming selection names its
    /// separate original owner; live remainder obligations stay in the frame.
    P0Project {
        source: crate::lir::ids::ValueBundleId,
        schema: crate::compiler::lowering_plan::RepresentationId,
        primitive: crate::pcg::private_p0_s1::PrivateP0S1Operation,
        field: u16,
        values: SmallVec<[ValueId; 4]>,
        owner: Option<ValueId>,
    },
    /// Versioned typed P0-S1-v1 call and exact ownership transition.
    P0S1 {
        operation: crate::lir::types::P0S1Operation,
        input: ValueId,
    },
    Poison {
        ty: LirType,
        reason: PoisonReason,
    },
    /// Constructs a semantic variant-disjoint sum. Results are the tag
    /// followed by both variant regions; inactive typed results are Poison in
    /// semantic execution and are never materialized as backend stores.
    ConstructSum {
        layout: MaterializedSumLayoutId,
        variant: SumVariant,
        payload: SmallVec<[ValueId; 4]>,
    },
    IConst {
        value: i64,
    },
    IAddChecked {
        lhs: ValueId,
        rhs: ValueId,
    },
    IAddWrapping {
        lhs: ValueId,
        rhs: ValueId,
    },
    IAddSaturating {
        lhs: ValueId,
        rhs: ValueId,
    },
    ISubChecked {
        lhs: ValueId,
        rhs: ValueId,
    },
    ISubWrapping {
        lhs: ValueId,
        rhs: ValueId,
    },
    ISubSaturating {
        lhs: ValueId,
        rhs: ValueId,
    },
    IMulChecked {
        lhs: ValueId,
        rhs: ValueId,
    },
    IMulWrapping {
        lhs: ValueId,
        rhs: ValueId,
    },
    IMulSaturating {
        lhs: ValueId,
        rhs: ValueId,
    },
    INegChecked {
        value: ValueId,
    },
    INegWrapping {
        value: ValueId,
    },
    INegSaturating {
        value: ValueId,
    },
    IDivChecked {
        lhs: ValueId,
        rhs: ValueId,
    },
    IModChecked {
        lhs: ValueId,
        rhs: ValueId,
    },
    IShiftLeftChecked {
        value: ValueId,
        count: ValueId,
    },
    IShiftRightChecked {
        value: ValueId,
        count: ValueId,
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
    StaticDictionaryRef {
        dictionary: StaticDictionaryId,
    },
    /// Reconstructs one complete callable pair from a represented dictionary.
    /// Implements `impl:DICT-DYNAMIC-METHOD-PROJECTION` and
    /// `impl:DICT-METHOD-BORROW`.
    /// Requirements: `DICT-DYNAMIC-DISPATCH-001`,
    /// `DICT-METHOD-BORROW-001`.
    ///
    /// The result is borrowed from the dictionary's lifetime region.
    LoadDictionaryMethod {
        dictionary: ValueId,
        schema: crate::pcg::ids::DictionarySchemaId,
        method: u16,
        guarantee: crate::compiler::dictionary::DictionaryMemoryGuarantee,
    },
    BeginStackDictionary {
        slot: crate::lir::ids::StackDictionarySlot,
        schema: crate::pcg::ids::DictionarySchemaId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    AllocateHeapDictionary {
        schema: crate::pcg::ids::DictionarySchemaId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    StoreDictionaryMethod {
        raw: ValueId,
        method: u16,
        function: ValueId,
        environment: ValueId,
        ownership: crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership,
    },
    PublishStackDictionary {
        raw: ValueId,
        slot: crate::lir::ids::StackDictionarySlot,
    },
    PublishHeapDictionary {
        raw: ValueId,
    },
    DestroyStackDictionary {
        dictionary: ValueId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    EndStackDictionaryLifetime {
        slot: crate::lir::ids::StackDictionarySlot,
    },
    /// Ends one semantic stack-environment lifetime after its final use. The
    /// SSA lowerer inserts this explicitly; storage legalization may not infer
    /// or silently shorten the ownership boundary.
    EndStackEnvironmentLifetime {
        slot: crate::lir::ids::StackEnvironmentSlot,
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
    /// Tag-directed total consumption of one active materialized-sum payload.
    /// It is emitted only inside the matching Case branch.
    ConsumeSumVariant {
        consume: SumConsumeId,
        values: SmallVec<[ValueId; 4]>,
    },
    /// Destructively extracts one owned field while an environment is being
    /// exclusively destroyed. Legal only in generated drop glue.
    TakeOwnedCaptureForDrop {
        environment: ValueId,
        field: crate::lir::ids::CaptureFieldId,
    },
    /// Loads one managed EnvironmentRef from the active region of a
    /// materialized sum while generated tag-sensitive drop glue runs.
    TakeOwnedSumFieldForDrop {
        environment: ValueId,
        layout: MaterializedSumLayoutId,
        variant: SumVariant,
        field: crate::lir::ids::CaptureFieldId,
        component: u16,
    },
    TakeOwnedDictionaryFieldForDrop {
        dictionary: ValueId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
        action: u16,
    },

    Retain {
        value: ValueId,
    },
    Release {
        value: ValueId,
    },
    /// S2a typed indexed store family on the same private profile. Operands
    /// are the exact retained argument lanes: IMPORT `[slot]`, READ
    /// `[sequence, index]` (a temporary loan) and WRITE
    /// `[owner, index, value]` (the owner is consumed at the commit and one
    /// successor owner is produced on the same backing). Interpreter only;
    /// native legalization refuses it until S2b.
    P0S2 {
        operation: crate::lir::types::P0S2Operation,
        operands: SmallVec<[ValueId; 4]>,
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
    AbortInvalidSumTag {
        layout: MaterializedSumLayoutId,
        observed_tag: ValueId,
    },
    Unreachable,
}
