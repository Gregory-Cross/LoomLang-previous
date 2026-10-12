use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::ids::{
    BlockId, ClosureLayoutId, DropPlanId, InstId, MaterializedSumLayoutId, OwnershipAtomId, ValueId,
};
use crate::lir::inst::{InstructionData, TerminatorData};
use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::DefId;
use cranelift_entity::PrimaryMap;
use smallvec::SmallVec;

pub struct LirFunction {
    pub origin: FunctionOrigin,
    pub calling_convention: LirCallingConvention,
    pub name: String,
    pub semantic_signature: Option<ConcreteMorphismSignature>,
    pub abi_signature: AbiSignature,
    pub provenance: SourceAnchor,

    pub blocks: PrimaryMap<BlockId, LirBlock>,
    pub instructions: PrimaryMap<InstId, InstructionData>,
    pub values: PrimaryMap<ValueId, ValueData>,
    pub ownership_provenance: crate::lir::provenance::OwnershipProvenance,

    pub entry_block: Option<BlockId>,
}

impl LirFunction {
    pub fn new_runtime_shim(
        name: String,
        abi_signature: AbiSignature,
        provenance: SourceAnchor,
    ) -> Self {
        Self {
            origin: FunctionOrigin::RuntimeShim,
            calling_convention: LirCallingConvention::ClosureEntry,
            name,
            semantic_signature: None,
            abi_signature,
            provenance,
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            ownership_provenance: crate::lir::provenance::OwnershipProvenance::new(),
            entry_block: None,
        }
    }

    pub fn new_declared(
        def_id: DefId,
        name: String,
        semantic_signature: ConcreteMorphismSignature,
        abi_signature: AbiSignature,
        provenance: SourceAnchor,
    ) -> Self {
        Self {
            origin: FunctionOrigin::Source(def_id),
            calling_convention: LirCallingConvention::LoomInternal,
            name,
            semantic_signature: Some(semantic_signature),
            abi_signature,
            provenance,
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            ownership_provenance: crate::lir::provenance::OwnershipProvenance::new(),
            entry_block: None,
        }
    }

    pub fn mark_closure_helper(&mut self, helper: DefId) {
        self.origin = FunctionOrigin::ClosureHelper { helper };
        self.calling_convention = LirCallingConvention::ClosureEntry;
    }

    pub fn new_drop_glue(
        drop_plan: DropPlanId,
        layout: ClosureLayoutId,
        name: String,
        abi_signature: AbiSignature,
        provenance: SourceAnchor,
    ) -> Self {
        Self {
            origin: FunctionOrigin::DropGlue { drop_plan, layout },
            calling_convention: LirCallingConvention::RuntimeCallback,
            name,
            semantic_signature: None,
            abi_signature,
            provenance,
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            ownership_provenance: crate::lir::provenance::OwnershipProvenance::new(),
            entry_block: None,
        }
    }

    pub fn new_sum_drop_glue(
        layout: MaterializedSumLayoutId,
        name: String,
        abi_signature: AbiSignature,
        provenance: SourceAnchor,
    ) -> Self {
        Self {
            origin: FunctionOrigin::SumDropGlue { layout },
            calling_convention: LirCallingConvention::RuntimeCallback,
            name,
            semantic_signature: None,
            abi_signature,
            provenance,
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            ownership_provenance: crate::lir::provenance::OwnershipProvenance::new(),
            entry_block: None,
        }
    }

    pub fn new_dictionary_drop_glue(
        schema: crate::pcg::ids::DictionarySchemaId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
        name: String,
        abi_signature: AbiSignature,
        provenance: SourceAnchor,
    ) -> Self {
        Self {
            origin: FunctionOrigin::DictionaryDropGlue { schema, cleanup },
            calling_convention: LirCallingConvention::RuntimeCallback,
            name,
            semantic_signature: None,
            abi_signature,
            provenance,
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            ownership_provenance: crate::lir::provenance::OwnershipProvenance::new(),
            entry_block: None,
        }
    }

    /// The private producer preserves its distinct monomorphic definition ID.
    /// It does not issue an ordinary DefId or a physical-signature stand-in.
    pub(crate) fn new_private_p0_s1(
        definition: crate::pcg::private_p0_s1::PrivateP0MonoDefId,
        name: String,
        abi_signature: AbiSignature,
        provenance: SourceAnchor,
        closure_entry: bool,
    ) -> Self {
        Self {
            origin: FunctionOrigin::PrivateP0S1(PrivateP0S1FunctionOrigin { definition }),
            calling_convention: if closure_entry {
                LirCallingConvention::ClosureEntry
            } else {
                LirCallingConvention::LoomInternal
            },
            name,
            semantic_signature: None,
            abi_signature,
            provenance,
            blocks: PrimaryMap::new(),
            instructions: PrimaryMap::new(),
            values: PrimaryMap::new(),
            ownership_provenance: crate::lir::provenance::OwnershipProvenance::new(),
            entry_block: None,
        }
    }

    pub fn source_def_id(&self) -> Option<DefId> {
        match self.origin {
            FunctionOrigin::Source(definition) => Some(definition),
            FunctionOrigin::ClosureHelper { helper } => Some(helper),
            FunctionOrigin::DropGlue { .. }
            | FunctionOrigin::SumDropGlue { .. }
            | FunctionOrigin::DictionaryDropGlue { .. }
            | FunctionOrigin::RuntimeShim
            | FunctionOrigin::PrivateP0S1(_) => None,
        }
    }
}

/// Opaque custody of the actual private source definition. Public LIR can carry
/// and compare the origin, but cannot construct it from an ordinal or mint an
/// ordinary DefId. The private producer remains the sole constructor above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrivateP0S1FunctionOrigin {
    definition: crate::pcg::private_p0_s1::PrivateP0MonoDefId,
}

impl PrivateP0S1FunctionOrigin {
    pub(crate) fn definition(self) -> crate::pcg::private_p0_s1::PrivateP0MonoDefId {
        self.definition
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionOrigin {
    PrivateP0S1(PrivateP0S1FunctionOrigin),
    Source(DefId),
    ClosureHelper {
        helper: DefId,
    },
    DropGlue {
        drop_plan: DropPlanId,
        layout: ClosureLayoutId,
    },
    SumDropGlue {
        layout: MaterializedSumLayoutId,
    },
    DictionaryDropGlue {
        schema: crate::pcg::ids::DictionarySchemaId,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    RuntimeShim,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LirCallingConvention {
    LoomInternal,
    ClosureEntry,
    RuntimeCallback,
    RuntimeImport,
}

pub struct LirBlock {
    pub origin: BlockOrigin,
    pub params: SmallVec<[ValueId; 4]>,
    pub instructions: Vec<InstId>,
    pub terminator: Option<TerminatorData>,
}

impl LirBlock {
    pub fn new() -> Self {
        Self {
            origin: BlockOrigin::Semantic,
            params: SmallVec::new(),
            instructions: Vec::new(),
            terminator: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockOrigin {
    Semantic,
    OwnershipTrampoline {
        original_edge: crate::lir::provenance::CfgEdgeId,
        destination: BlockId,
    },
    CleanupPad {
        plan: crate::lir::ids::CleanupPlanId,
    },
}

pub struct ValueData {
    pub representation: RepresentationId,
    /// Physical scalar type carried by this SSA value. Keeping it on the value
    /// makes ABI and CFG-edge checks exact instead of reconstructing types from
    /// whichever instruction happened to define the value.
    pub lir_type: LirType,
    pub ownership: ValueOwnership,
    /// Stable logical ownership identity. The native values may alias another
    /// bundle's registers, so pointer identity is never used as provenance.
    pub ownership_atom: cranelift_entity::packed_option::PackedOption<OwnershipAtomId>,
    pub environment_origin: Option<NativeEnvironmentOrigin>,
    pub definition: ValueDefinition,
    pub provenance: SourceAnchor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnedOrigin {
    HeapEnvironment(crate::lir::ids::ClosurePlanId),
    Retain,
    CallResult,
    Parameter(u16),
    DropField {
        layout: ClosureLayoutId,
        field: crate::lir::ids::CaptureFieldId,
    },
    SumDropField {
        layout: MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
        field: crate::lir::ids::CaptureFieldId,
    },
    DictionaryDropField {
        schema: crate::pcg::ids::DictionarySchemaId,
        field: u16,
    },
    AggregateDestructure {
        source: OwnershipAtomId,
        field: u16,
    },
    SumConstruction {
        layout: crate::lir::ids::MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
    },
    SumCase {
        source: OwnershipAtomId,
        variant: crate::lir::inst::SumVariant,
        field: u16,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueOwnership {
    Trivial,
    Static,
    Borrowed {
        source: crate::lir::types::BorrowSource,
    },
    Owned {
        origin: OwnedOrigin,
    },
    Consumed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeEnvironmentOrigin {
    ImmortalStatic,
    Stack {
        owner: crate::lir::ids::LirFunctionId,
        slot: crate::lir::ids::StackEnvironmentSlot,
    },
    RcHeap,
}

pub type EnvironmentOrigin = NativeEnvironmentOrigin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueDefinition {
    BlockParameter { block: BlockId, index: u16 },
    InstructionResult { instruction: InstId, index: u16 },
    OwnershipAlias { retain: InstId, source: ValueId },
}
