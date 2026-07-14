use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::lir::function::LirFunction;
use crate::lir::ids::{AbiSignatureId, ConstantId, LirFunctionId};
use crate::lir::types::{AbiSignature, LirType};
use cranelift_entity::PrimaryMap;
use smallvec::SmallVec;

pub struct LirModule {
    pub closure_planning: crate::compiler::closure_plan::ClosurePlanning,
    pub representations: RepresentationTable,
    pub constants: PrimaryMap<ConstantId, ConstantData>,
    pub abi_signatures: PrimaryMap<AbiSignatureId, AbiSignature>,
    pub functions: PrimaryMap<LirFunctionId, LirFunction>,
    pub entry_point: Option<LirFunctionId>,
}

impl LirModule {
    pub fn new() -> Self {
        Self {
            closure_planning: crate::compiler::closure_plan::ClosurePlanning::new(),
            representations: RepresentationTable {
                entries: PrimaryMap::new(),
            },
            constants: PrimaryMap::new(),
            abi_signatures: PrimaryMap::new(),
            functions: PrimaryMap::new(),
            entry_point: None,
        }
    }
}

pub struct RepresentationTable {
    pub entries: PrimaryMap<RepresentationId, Representation>,
}

pub struct Representation {
    pub components: SmallVec<[LirType; 4]>,
    pub layout: Option<u32>, // LayoutId placeholder
    pub passing: PassingMode,
}

pub enum ConstantData {
    Integer(i64),
    String(String),
}
