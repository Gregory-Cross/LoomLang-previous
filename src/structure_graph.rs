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
    /// Only semantic derivation can publish this occurrence-specific nominal
    /// authority. An unmarked Pointer remains an unsupported physical scalar.
    pub(crate) p0_i64_sequence_materializations: P0NominalMaterializations,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct P0NominalMaterializations {
    entries: std::collections::BTreeSet<StructureId>,
}

impl StructureGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            carrier_applications: SecondaryMap::new(),
            p0_i64_sequence_materializations: Default::default(),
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

    pub(crate) fn retain_p0_i64_sequence_materialization(
        &mut self,
        structure: StructureId,
        _access: crate::compiler::private_p0_s1::PrivateP0NominalMaterializationAccess,
    ) {
        assert_eq!(
            self.nodes.get(structure),
            Some(&ConcreteStructure::Scalar(ScalarStructure::Pointer))
        );
        self.p0_i64_sequence_materializations
            .entries
            .insert(structure);
    }

    pub(crate) fn is_p0_i64_sequence_materialization(&self, structure: StructureId) -> bool {
        self.p0_i64_sequence_materializations
            .entries
            .contains(&structure)
    }

    pub(crate) fn validate_p0_i64_sequence_materializations(&self) -> bool {
        self.p0_i64_sequence_materializations
            .entries
            .iter()
            .all(|structure| {
                self.nodes.get(*structure)
                    == Some(&ConcreteStructure::Scalar(ScalarStructure::Pointer))
                    && self.carrier_applications[*structure].is_none()
            })
    }
}
