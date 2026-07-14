use crate::pcg::ids::StructureId;
use cranelift_entity::PrimaryMap;
use smallvec::SmallVec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScalarStructure {
    I8,
    I16,
    I32,
    I64,
    I128,
    F32,
    F64,
    Bool,
    Pointer,
    MachineI64, // Used for tests and default mappings currently
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConcreteStructure {
    Unit,
    Closure,
    Scalar(ScalarStructure),
    Product {
        fields: SmallVec<[StructureId; 4]>,
    },
    Sum {
        variants: SmallVec<[StructureId; 4]>,
    },
}

#[derive(Clone)]
pub struct StructureGraph {
    pub nodes: PrimaryMap<StructureId, ConcreteStructure>,
}

impl StructureGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
        }
    }
}
