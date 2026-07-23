use crate::pcg::ids::{CollectionCarrierId, StructureId};
use cranelift_entity::{PrimaryMap, SecondaryMap};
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterizedCarrierApplication {
    pub constructor: CollectionCarrierId,
    pub arguments: SmallVec<[StructureId; 2]>,
}

#[derive(Clone)]
pub struct StructureGraph {
    pub nodes: PrimaryMap<StructureId, ConcreteStructure>,
    /// Exact semantic constructor applications. The physical node stored in
    /// `nodes` remains available to existing shape solvers, while this table
    /// prevents a parameterized carrier from being confused with another
    /// pointer-shaped value.
    pub carrier_applications: SecondaryMap<StructureId, Option<ParameterizedCarrierApplication>>,
}

impl StructureGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            carrier_applications: SecondaryMap::new(),
        }
    }

    pub fn register_carrier_application(
        &mut self,
        physical_shape: ConcreteStructure,
        constructor: CollectionCarrierId,
        arguments: SmallVec<[StructureId; 2]>,
    ) -> StructureId {
        let structure = self.nodes.push(physical_shape);
        self.carrier_applications[structure] = Some(ParameterizedCarrierApplication {
            constructor,
            arguments,
        });
        structure
    }
}
