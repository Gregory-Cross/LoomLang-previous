use crate::compiler::closure_plan::{
    BinderRepresentationTable, CaptureSource, ClosurePlanner, ClosurePlanning,
    PreliminaryClosurePlanning,
};
use crate::compiler::errors::ClassificationError;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::ownership::OwnershipPlanning;
use crate::compiler::target_layout::{SelectedTarget, TargetDataLayout};
use crate::lir::module::{
    OwnershipClass, RepresentationKey, RepresentationKind, RepresentationTable,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, ParameterOwnership,
    ResultOwnership,
};
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::{DefId, SemanticObjectId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::HashMap;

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
    selected_target: SelectedTarget,
    preliminary_closure_planning: PreliminaryClosurePlanning,
}

impl UnclassifiedMonoCatModule {
    pub fn into_signed(self) -> Result<SignedMonoCatModule, ClassificationError> {
        self.into_signed_for_target(SelectedTarget::bootstrap_host())
    }

    pub fn into_signed_with_layout(
        self,
        target_data_layout: TargetDataLayout,
    ) -> Result<SignedMonoCatModule, ClassificationError> {
        let selected_target = SelectedTarget::bootstrap_for_layout(target_data_layout)?;
        self.into_signed_for_target(selected_target)
    }

    pub fn into_signed_for_target(
        self,
        selected_target: SelectedTarget,
    ) -> Result<SignedMonoCatModule, ClassificationError> {
        SignedMonoCatModule::try_new_for_target(self.module, self.structures, selected_target)
    }
}

impl SignedMonoCatModule {
    pub fn try_new(
        module: MonoCatModule,
        structures: StructureGraph,
    ) -> Result<Self, ClassificationError> {
        Self::try_new_for_target(module, structures, SelectedTarget::bootstrap_host())
    }

    pub fn try_new_with_layout(
        module: MonoCatModule,
        structures: StructureGraph,
        target_data_layout: TargetDataLayout,
    ) -> Result<Self, ClassificationError> {
        let selected_target = SelectedTarget::bootstrap_for_layout(target_data_layout)?;
        Self::try_new_for_target(module, structures, selected_target)
    }

    pub fn try_new_for_target(
        module: MonoCatModule,
        structures: StructureGraph,
        selected_target: SelectedTarget,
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
        let preliminary_closure_planning = ClosurePlanner::analyze(&module)?;
        Ok(Self {
            module,
            structures,
            selected_target,
            preliminary_closure_planning,
        })
    }

    fn into_parts(
        self,
    ) -> (
        MonoCatModule,
        StructureGraph,
        SelectedTarget,
        PreliminaryClosurePlanning,
    ) {
        (
            self.module,
            self.structures,
            self.selected_target,
            self.preliminary_closure_planning,
        )
    }
}

#[derive(Clone)]
pub struct LowerableMonoCatModule {
    pub module: MonoCatModule,
    pub selected_target: SelectedTarget,
    pub closure_planning: ClosurePlanning,
    pub binder_representations: BinderRepresentationTable,
    pub ownership_planning: OwnershipPlanning,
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
    components: SecondaryMap<StructureId, Option<Vec<(LirType, RepresentationId)>>>,
    representations_by_key: HashMap<RepresentationKey, RepresentationId>,
}

impl RepresentationClassifier {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
            components: SecondaryMap::new(),
            representations_by_key: HashMap::new(),
        }
    }

    pub fn classify(
        input: SignedMonoCatModule,
    ) -> Result<LowerableMonoCatModule, ClassificationError> {
        let mut classifier = Self::new();
        let mut function_abis = SecondaryMap::new();
        let mut structure_representations = SecondaryMap::new();
        let mut sums = SecondaryMap::new();
        let (module, structures, selected_target, preliminary_closure_planning) =
            input.into_parts();
        let target_data_layout = &selected_target.layout;
        let mut representations = RepresentationTable::bootstrap(target_data_layout)?;
        let mut source_components: SecondaryMap<DefId, Option<Vec<CaptureSource>>> =
            SecondaryMap::new();

        // Callable values need a protocol representation even when neither the
        // helper's domain nor its codomain is itself callable. Declare every
        // semantic callable carrier before classifying function ABIs so Curry,
        // static references, and recursive/higher-order edges can reuse the
        // exact identity without reconstructing it from pointer components.
        if !module.callable_signatures.entries.is_empty() {
            let closure_structure = structures
                .nodes
                .iter()
                .find_map(|(id, structure)| {
                    matches!(structure, ConcreteStructure::Closure).then_some(id)
                })
                .ok_or(ClassificationError::MissingClosureCarrier)?;
            for (signature, _) in module.callable_signatures.entries.iter() {
                let key = RepresentationKey {
                    structure: closure_structure,
                    kind: RepresentationKind::callable(signature)?,
                };
                let representation =
                    representations.push_callable(signature, target_data_layout)?;
                classifier
                    .representations_by_key
                    .insert(key, representation);
            }
        }

        for (def_id, def) in module.definitions.iter() {
            let signature = def
                .signature
                .as_ref()
                .ok_or(ClassificationError::MissingSignature(def_id))?;
            let mut params = classifier.classify_structure(
                signature.source,
                &structures,
                &mut structure_representations,
                &mut representations,
                target_data_layout,
                &mut sums,
            )?;
            let mut returns = classifier.classify_structure(
                signature.target,
                &structures,
                &mut structure_representations,
                &mut representations,
                target_data_layout,
                &mut sums,
            )?;
            let semantic_parameter_ownership = module.callable_signatures.by_definition[def_id]
                .map(|callable| {
                    module
                        .callable_signatures
                        .semantic(callable)
                        .map(|signature| signature.parameter_ownership)
                })
                .transpose()?;
            if let Some(callable) = module.callable_signatures.by_definition[def_id] {
                let semantic = module.callable_signatures.semantic(callable)?;
                let user_params = classifier.classify_semantic_object(
                    semantic.domain,
                    &module,
                    &structures,
                    &mut representations,
                    target_data_layout,
                )?;
                params = if def.kind == DefinitionKind::Closure {
                    std::iter::once((
                        LirType::EnvironmentRef,
                        representations.builtins.borrowed_environment,
                    ))
                    .chain(user_params)
                    .collect()
                } else {
                    user_params
                };
            }
            if let Some(output) = module.callable_signatures.outputs_by_definition[def_id] {
                returns = classifier.classify_semantic_object(
                    output,
                    &module,
                    &structures,
                    &mut representations,
                    target_data_layout,
                )?;
            }
            let params_abi: smallvec::SmallVec<[AbiParameter; 4]> = params
                .into_iter()
                .enumerate()
                .map(|(index, (ty, mut representation))| {
                    let role = if def.kind == DefinitionKind::Closure && index == 0 {
                        representation = representations.builtins.borrowed_environment;
                        AbiParameterRole::HiddenEnvironment
                    } else {
                        AbiParameterRole::User
                    };
                    let ownership = match role {
                        AbiParameterRole::HiddenEnvironment => ParameterOwnership::Borrowed,
                        AbiParameterRole::User => {
                            match representations.entries[representation].ownership {
                                OwnershipClass::Managed => match semantic_parameter_ownership {
                                    Some(
                                        crate::pcg::callable_signature::OwnershipConvention::Borrowed,
                                    ) => ParameterOwnership::Borrowed,
                                    Some(
                                        crate::pcg::callable_signature::OwnershipConvention::Trivial,
                                    ) => ParameterOwnership::Trivial,
                                    Some(
                                        crate::pcg::callable_signature::OwnershipConvention::Consumed
                                        | crate::pcg::callable_signature::OwnershipConvention::Produced,
                                    )
                                    | None => ParameterOwnership::Consumed,
                                },
                                OwnershipClass::Trivial | OwnershipClass::BorrowableReference => {
                                    ParameterOwnership::Trivial
                                }
                            }
                        }
                    };
                    AbiParameter {
                        ty,
                        representation,
                        role,
                        ownership,
                    }
                })
                .collect();
            source_components[def_id] = Some(
                params_abi
                    .iter()
                    .enumerate()
                    .map(|(index, parameter)| CaptureSource {
                        representation: parameter.representation,
                        input_component: index as u16,
                        ownership: parameter.ownership,
                    })
                    .collect(),
            );
            let returns_abi = returns
                .into_iter()
                .map(|(ty, representation)| AbiResult {
                    ty,
                    representation,
                    ownership: match representations.entries[representation].ownership {
                        OwnershipClass::Managed => ResultOwnership::Produced,
                        OwnershipClass::Trivial | OwnershipClass::BorrowableReference => {
                            ResultOwnership::Trivial
                        }
                    },
                })
                .collect();
            function_abis[def_id] = Some(AbiSignature {
                params: params_abi,
                returns: returns_abi,
            });
        }

        let (closure_planning, binder_representations) = ClosurePlanner::finalize(
            preliminary_closure_planning,
            &source_components,
            &representations,
            target_data_layout,
        )?;
        // A non-capturing root materializes an immortal static callable. Its
        // physical type is still EnvironmentRef, but it produces no ownership
        // obligation for the caller.
        for (definition, data) in module.definitions.iter() {
            if let Some(plan) = closure_planning.plan_by_node[data.root]
                && closure_planning.plans[plan].storage
                    == crate::compiler::closure_plan::EnvironmentStorageClass::Static
                && let Some(abi) = function_abis[definition].as_mut()
            {
                for result in &mut abi.returns {
                    if result.ty == LirType::EnvironmentRef {
                        result.ownership = ResultOwnership::Trivial;
                    }
                }
            }
        }
        let ownership_planning = OwnershipPlanning::analyze(
            &closure_planning,
            &representations,
            &module,
            &function_abis,
        );

        Ok(LowerableMonoCatModule {
            module,
            selected_target,
            closure_planning,
            binder_representations,
            ownership_planning,
            representations,
            function_abis,
            structure_representations,
            sums,
        })
    }

    fn classify_semantic_object(
        &mut self,
        object: SemanticObjectId,
        module: &MonoCatModule,
        structures: &StructureGraph,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<Vec<(LirType, RepresentationId)>, ClassificationError> {
        Ok(match &module.callable_signatures.objects[object] {
            SemanticObject::Unit => Vec::new(),
            SemanticObject::I64 => vec![(LirType::I64, representations.builtins.machine_i64)],
            SemanticObject::Bool => vec![(LirType::Bool, representations.builtins.boolean)],
            SemanticObject::Callable(signature) => {
                let closure_structure = structures
                    .nodes
                    .iter()
                    .find_map(|(id, structure)| {
                        matches!(structure, ConcreteStructure::Closure).then_some(id)
                    })
                    .ok_or(ClassificationError::MissingClosureCarrier)?;
                let key = RepresentationKey {
                    structure: closure_structure,
                    kind: RepresentationKind::callable(*signature)?,
                };
                let representation =
                    if let Some(representation) = self.representations_by_key.get(&key).copied() {
                        representation
                    } else {
                        let representation = representations.push_callable(*signature, target)?;
                        self.representations_by_key.insert(key, representation);
                        representation
                    };
                vec![(LirType::EnvironmentRef, representation)]
            }
            SemanticObject::Product(fields) => {
                let mut components = Vec::new();
                for field in fields {
                    components.extend(self.classify_semantic_object(
                        *field,
                        module,
                        structures,
                        representations,
                        target,
                    )?);
                }
                components
            }
            SemanticObject::Sum(_) => return Err(ClassificationError::UnsupportedSum),
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn classify_structure(
        &mut self,
        id: StructureId,
        structures: &StructureGraph,
        structure_representations: &mut SecondaryMap<StructureId, Option<RepresentationId>>,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
        sums: &mut SecondaryMap<StructureId, Option<SumRepresentation>>,
    ) -> Result<Vec<(LirType, RepresentationId)>, ClassificationError> {
        match self
            .states
            .get(&id)
            .copied()
            .unwrap_or(ClassificationState::Unseen)
        {
            ClassificationState::Visiting => {
                return Err(ClassificationError::RecursiveStructure(id));
            }
            ClassificationState::Complete => {
                return self.components[id]
                    .clone()
                    .ok_or(ClassificationError::MissingStructure(id));
            }
            ClassificationState::Unseen => {}
        }
        self.states.insert(id, ClassificationState::Visiting);

        let node = structures
            .nodes
            .get(id)
            .ok_or(ClassificationError::MissingStructure(id))?;
        let (components, representation) = match node {
            ConcreteStructure::Unit => (Vec::new(), representations.builtins.zero_sized),
            ConcreteStructure::Closure => (
                vec![(
                    LirType::EnvironmentRef,
                    representations.builtins.managed_environment,
                )],
                representations.builtins.managed_environment,
            ),
            ConcreteStructure::Scalar(scalar) => {
                let (ty, representation) = match scalar {
                    ScalarStructure::I64 | ScalarStructure::MachineI64 => {
                        (LirType::I64, representations.builtins.machine_i64)
                    }
                    ScalarStructure::Bool => (LirType::Bool, representations.builtins.boolean),
                    _ => return Err(ClassificationError::UnsupportedScalar),
                };
                (vec![(ty, representation)], representation)
            }
            ConcreteStructure::Product { fields } => {
                let mut components = Vec::new();
                for &field in fields {
                    components.extend(self.classify_structure(
                        field,
                        structures,
                        structure_representations,
                        representations,
                        target,
                        sums,
                    )?);
                }
                let component_representations = components
                    .iter()
                    .map(|(_, representation)| *representation)
                    .collect::<Vec<_>>();
                let ownership = aggregate_ownership(&component_representations, representations);
                let representation = representations.push_aggregate(
                    components.iter().map(|(ty, _)| *ty).collect(),
                    &component_representations,
                    ownership,
                    target,
                )?;
                (components, representation)
            }
            ConcreteStructure::Sum { variants } => {
                let mut variant_layouts = SmallVec::new();
                let mut max_payload_len = 0usize;
                for &variant in variants {
                    let variant_components = self.classify_structure(
                        variant,
                        structures,
                        structure_representations,
                        representations,
                        target,
                        sums,
                    )?;
                    max_payload_len = max_payload_len.max(variant_components.len());
                    variant_layouts.push(
                        variant_components
                            .iter()
                            .map(|(ty, _)| *ty)
                            .collect::<SmallVec<[LirType; 4]>>(),
                    );
                }
                let mut components = vec![(LirType::I64, representations.builtins.machine_i64)];
                components.extend(std::iter::repeat_n(
                    (LirType::I64, representations.builtins.machine_i64),
                    max_payload_len,
                ));
                let component_representations = components
                    .iter()
                    .map(|(_, representation)| *representation)
                    .collect::<Vec<_>>();
                let representation = representations.push_aggregate(
                    components.iter().map(|(ty, _)| *ty).collect(),
                    &component_representations,
                    OwnershipClass::Trivial,
                    target,
                )?;
                sums[id] = Some(SumRepresentation {
                    tag_type: LirType::I64,
                    payload_components: std::iter::repeat_n(LirType::I64, max_payload_len)
                        .collect(),
                    variant_layouts,
                });
                (components, representation)
            }
        };

        structure_representations[id] = Some(representation);
        self.components[id] = Some(components.clone());
        self.states.insert(id, ClassificationState::Complete);
        Ok(components)
    }
}

fn aggregate_ownership(
    components: &[RepresentationId],
    representations: &RepresentationTable,
) -> OwnershipClass {
    if components
        .iter()
        .any(|component| representations.entries[*component].ownership == OwnershipClass::Managed)
    {
        OwnershipClass::Managed
    } else if components.iter().any(|component| {
        representations.entries[*component].ownership == OwnershipClass::BorrowableReference
    }) {
        OwnershipClass::BorrowableReference
    } else {
        OwnershipClass::Trivial
    }
}
