use crate::compiler::closure_plan::{ClosurePlanner, ClosurePlanning};
use crate::compiler::errors::ClassificationError;
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::types::{AbiSignature, LirType};
use crate::pcg::ids::{DefId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct RepresentationTable {
    // Maps RepresentationId to Sum storage or other info eventually
}

#[derive(Debug, Clone)]
pub struct SumRepresentation {
    pub tag_type: LirType,
    pub payload_components: SmallVec<[LirType; 4]>,
    pub variant_layouts: SmallVec<[SmallVec<[LirType; 4]>; 2]>,
}

pub struct UnclassifiedMonoCatModule {
    pub module: MonoCatModule,
    pub structures: StructureGraph,
}

pub struct SignedMonoCatModule {
    module: MonoCatModule,
    structures: StructureGraph,
    closure_planning: ClosurePlanning,
}

impl UnclassifiedMonoCatModule {
    pub fn into_signed(self) -> Result<SignedMonoCatModule, ClassificationError> {
        SignedMonoCatModule::try_new(self.module, self.structures)
    }
}

impl SignedMonoCatModule {
    pub fn try_new(
        module: MonoCatModule,
        structures: StructureGraph,
    ) -> Result<Self, ClassificationError> {
        for (definition_id, definition) in module.definitions.iter() {
            let signature = definition
                .signature
                .as_ref()
                .ok_or(ClassificationError::MissingSignature(definition_id))?;
            for structure in [signature.source, signature.target] {
                if structures.nodes.get(structure).is_none() {
                    return Err(ClassificationError::MissingStructure(structure));
                }
            }
        }
        let closure_planning = ClosurePlanner::analyze(&module);
        Ok(Self {
            module,
            structures,
            closure_planning,
        })
    }

    fn into_parts(self) -> (MonoCatModule, StructureGraph, ClosurePlanning) {
        (self.module, self.structures, self.closure_planning)
    }
}

pub struct LowerableMonoCatModule {
    pub module: MonoCatModule,
    pub closure_planning: ClosurePlanning,
    pub representations: RepresentationTable,
    pub function_abis: SecondaryMap<DefId, Option<AbiSignature>>,
    pub structure_representations: SecondaryMap<StructureId, Option<RepresentationId>>,
    pub sums: SecondaryMap<StructureId, Option<SumRepresentation>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassificationState {
    Unseen,
    Visiting,
    Complete,
}

pub struct RepresentationClassifier {
    states: HashMap<StructureId, ClassificationState>,
}

impl RepresentationClassifier {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
        }
    }

    pub fn classify(
        input: SignedMonoCatModule,
    ) -> Result<LowerableMonoCatModule, ClassificationError> {
        let mut classifier = Self::new();
        let mut function_abis = SecondaryMap::new();
        let structure_representations = SecondaryMap::new();
        let representations = RepresentationTable {};

        let mut sums = SecondaryMap::new();

        let (module, structures, closure_planning) = input.into_parts();

        for (def_id, def) in module.definitions.iter() {
            let signature = def
                .signature
                .as_ref()
                .ok_or_else(|| ClassificationError::MissingSignature(def_id))?;
            let params = classifier.flatten_structure(signature.source, &structures, &mut sums)?;
            let returns = classifier.flatten_structure(signature.target, &structures, &mut sums)?;

            let params_abi = params
                .into_iter()
                .enumerate()
                .map(|(index, ty)| crate::lir::types::AbiParameter {
                    ty,
                    representation: RepresentationId::from_u32(1), // TODO: Map real representations
                    role: if def.kind == DefinitionKind::Closure && index == 0 {
                        crate::lir::types::AbiParameterRole::HiddenEnvironment
                    } else {
                        crate::lir::types::AbiParameterRole::User
                    },
                })
                .collect();

            function_abis[def_id] = Some(AbiSignature {
                params: params_abi,
                returns: returns.into_iter().collect(),
            });
        }

        Ok(LowerableMonoCatModule {
            module,
            closure_planning,
            representations,
            function_abis,
            structure_representations,
            sums,
        })
    }

    fn flatten_structure(
        &mut self,
        id: StructureId,
        structures: &StructureGraph,
        sums: &mut SecondaryMap<StructureId, Option<SumRepresentation>>,
    ) -> Result<Vec<LirType>, ClassificationError> {
        let state = self
            .states
            .get(&id)
            .copied()
            .unwrap_or(ClassificationState::Unseen);
        if state == ClassificationState::Visiting {
            return Err(ClassificationError::RecursiveStructure(id));
        }

        self.states.insert(id, ClassificationState::Visiting);

        let mut result = Vec::new();
        if let Some(node) = structures.nodes.get(id) {
            match node {
                ConcreteStructure::Unit => {}
                ConcreteStructure::Closure => result.push(LirType::EnvironmentRef),
                ConcreteStructure::Scalar(t) => {
                    let lir_type = match t {
                        ScalarStructure::I64 | ScalarStructure::MachineI64 => LirType::I64,
                        ScalarStructure::Bool => LirType::Bool,
                        _ => return Err(ClassificationError::UnsupportedScalar),
                    };
                    result.push(lir_type);
                }
                ConcreteStructure::Product { fields } => {
                    for &f in fields {
                        result.extend(self.flatten_structure(f, structures, sums)?);
                    }
                }
                ConcreteStructure::Sum { variants } => {
                    result.push(LirType::I64); // Discriminant tag
                    let mut variant_layouts = smallvec::SmallVec::new();
                    let mut max_payload_len = 0;

                    for &v in variants {
                        let variant_layout = self.flatten_structure(v, structures, sums)?;
                        if variant_layout.len() > max_payload_len {
                            max_payload_len = variant_layout.len();
                        }
                        variant_layouts.push(variant_layout.into_iter().collect());
                    }

                    // For the bootstrap compiler, we'll just use I64 for all payload slots
                    let mut payload_components: smallvec::SmallVec<[LirType; 4]> =
                        smallvec::SmallVec::new();
                    for _ in 0..max_payload_len {
                        payload_components.push(LirType::I64);
                    }

                    for comp in payload_components.iter() {
                        result.push(comp.clone());
                    }

                    let sum_rep = SumRepresentation {
                        tag_type: LirType::I64,
                        payload_components,
                        variant_layouts,
                    };
                    sums[id] = Some(sum_rep);
                }
            }
        } else {
            return Err(ClassificationError::MissingStructure(id));
        }

        self.states.insert(id, ClassificationState::Complete);
        Ok(result)
    }
}
