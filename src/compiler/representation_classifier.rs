#[cfg(feature = "categorical-egraph-pilot")]
use crate::compiler::categorical_egraph::CertifiedOptimizerCandidate;
use crate::compiler::categorical_egraph::{
    EGraphOptimizationReports, EGraphOptimizedMonoCatProgram,
};
use crate::compiler::closure_plan::{
    BinderRepresentationTable, CaptureSource, ClosurePlanner, ClosurePlanning,
    PreliminaryClosurePlanning,
};
use crate::compiler::errors::ClassificationError;
use crate::compiler::lowering_plan::PassingMode;
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::mono_cat_phase::MonoCatArtifact;
use crate::compiler::ownership::OwnershipPlanning;
use crate::compiler::target_layout::{
    DataLayoutIdentity, LayoutError, SelectedTarget, TargetDataLayout, TargetLayoutFingerprint,
    align_up, fingerprint_layout,
};
use crate::lir::module::{
    OwnershipClass, Representation, RepresentationKey, RepresentationKind,
    RepresentationMemoryComponent, RepresentationTable, RepresentationTableBuilder,
    ValidatedRepresentationTable, passing_mode_for_physical_arity,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, ParameterOwnership,
    ResultOwnership,
};
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::{DefId, SemanticObjectId, StructureId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::structure_graph::{ConcreteStructure, MachineScalar, ScalarStructure, StructureGraph};
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializedSumLayout {
    pub representation: RepresentationId,
    pub tag: SumTagLayout,
    /// Private materialized sums use variant-disjoint byte regions. Control-
    /// oriented cases may bypass this storage entirely and pass only the
    /// selected payload through CFG edges.
    pub variant_regions: SmallVec<[VariantRegionLayout; 2]>,
    pub ownership: SumOwnershipProfile,
    pub size: u32,
    pub alignment: u32,
    pub target: TargetLayoutFingerprint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumOwnershipProfile {
    pub left: VariantOwnershipProfile,
    pub right: VariantOwnershipProfile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantOwnershipProfile {
    /// Logical components that carry managed obligations when this variant is
    /// active. Inactive variant components never enter cleanup or drop plans.
    pub managed_components: Box<[u16]>,
}

impl MaterializedSumLayout {
    pub fn validate(
        &self,
        representations: &cranelift_entity::PrimaryMap<RepresentationId, Representation>,
        target: &TargetDataLayout,
    ) -> Result<(), crate::compiler::target_layout::LayoutError> {
        use crate::compiler::target_layout::LayoutError;
        let invalid = |message: &str| LayoutError::InvalidAggregateLayout(message.into());
        if self.target != fingerprint_layout(target)
            || self.tag.ty != LirType::I8
            || self.tag.offset != 0
            || self.tag.left == self.tag.right
            || self.variant_regions.len() != 2
            || self.alignment == 0
            || !self.alignment.is_power_of_two()
            || self.size % self.alignment != 0
        {
            return Err(invalid("invalid materialized-sum header or target"));
        }
        let carrier = representations
            .get(self.representation)
            .ok_or_else(|| invalid("missing materialized-sum carrier representation"))?;
        if carrier.aggregate.is_some()
            || carrier.kind.callable_signature().is_some()
            || carrier.size != self.size
            || carrier.alignment != self.alignment
            || carrier.components.first() != Some(&LirType::I8)
            || carrier.passing != passing_mode_for_physical_arity(carrier.components.len())
        {
            return Err(invalid(
                "materialized-sum carrier disagrees with its layout",
            ));
        }
        let tag = representations
            .get(self.tag.representation)
            .ok_or_else(|| invalid("missing sum-tag representation"))?;
        let target_tag = target.scalar(&LirType::I8)?;
        if tag.components.as_slice() != [LirType::I8]
            || tag.size != target_tag.size
            || tag.alignment != target_tag.alignment
            || tag.ownership != OwnershipClass::Trivial
        {
            return Err(invalid("sum tag is not represented as I8"));
        }
        let mut previous_end = target.scalar(&LirType::I8)?.size;
        let mut expected_component = 1usize;
        for (variant, region) in self.variant_regions.iter().enumerate() {
            if region.alignment == 0
                || !region.alignment.is_power_of_two()
                || region.base_offset % region.alignment != 0
                || region.base_offset < previous_end
                || region.component_range.start != expected_component
                || region.component_range.end > carrier.components.len()
            {
                return Err(invalid("sum variant region is overlapping or misaligned"));
            }
            let variant_representation = representations
                .get(region.representation)
                .ok_or_else(|| invalid("missing sum variant representation"))?;
            if region.alignment != variant_representation.alignment
                || region.size
                    != align_up(
                        variant_representation.size,
                        variant_representation.alignment,
                    )?
            {
                return Err(invalid(
                    "sum variant geometry differs from its representation",
                ));
            }
            let end = region
                .base_offset
                .checked_add(region.size)
                .ok_or(LayoutError::SizeOverflow)?;
            if end > self.size {
                return Err(invalid("sum variant region exceeds its schema"));
            }
            let mut paths = std::collections::HashSet::new();
            let mut ranges = Vec::with_capacity(region.memory.len());
            for field in &region.memory {
                let field_representation = representations
                    .get(field.representation)
                    .ok_or_else(|| invalid("missing sum field representation"))?;
                let field_end = field
                    .offset
                    .checked_add(field_representation.size)
                    .ok_or(LayoutError::SizeOverflow)?;
                if field.path.first().copied() != Some(variant as u16)
                    || !paths.insert(field.path.clone())
                    || field.offset < region.base_offset
                    || field_end > end
                    || field.alignment != field_representation.alignment
                    || field.offset % field.alignment != 0
                    || field_representation.aggregate.is_some()
                    || field_representation.kind.callable_signature().is_some()
                    || field_representation.components.as_slice() != [field.ty]
                {
                    return Err(invalid(
                        "sum field is missing, non-scalar, duplicated, or misaligned",
                    ));
                }
                ranges.push((field.offset, field_end));
            }
            ranges.sort_unstable();
            if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
                return Err(invalid("sum fields overlap"));
            }
            let mut expected_memory = if let Some(aggregate) = &variant_representation.aggregate {
                aggregate.memory.clone()
            } else if variant_representation.kind.callable_signature().is_some() {
                let function = target.scalar(&LirType::FunctionRef)?;
                let environment = target.scalar(&LirType::EnvironmentRef)?;
                vec![
                    RepresentationMemoryComponent {
                        path: smallvec::smallvec![0],
                        representation: region
                            .memory
                            .iter()
                            .find(|field| field.ty == LirType::FunctionRef)
                            .map(|field| field.representation)
                            .ok_or_else(|| invalid("callable sum variant lacks function"))?,
                        ty: LirType::FunctionRef,
                        offset: 0,
                        alignment: function.alignment,
                    },
                    RepresentationMemoryComponent {
                        path: smallvec::smallvec![1],
                        representation: region
                            .memory
                            .iter()
                            .find(|field| field.ty == LirType::EnvironmentRef)
                            .map(|field| field.representation)
                            .ok_or_else(|| invalid("callable sum variant lacks environment"))?,
                        ty: LirType::EnvironmentRef,
                        offset: align_up(function.size, environment.alignment)?,
                        alignment: environment.alignment,
                    },
                ]
            } else if variant_representation.is_zero_sized() {
                Vec::new()
            } else if variant_representation.components.len() == 1 {
                vec![RepresentationMemoryComponent {
                    path: smallvec::smallvec![0],
                    representation: region.representation,
                    ty: variant_representation.components[0],
                    offset: 0,
                    alignment: variant_representation.alignment,
                }]
            } else {
                return Err(invalid(
                    "sum variant has no authoritative physical memory map",
                ));
            };
            for field in &mut expected_memory {
                field.path.insert(0, variant as u16);
                field.offset = field
                    .offset
                    .checked_add(region.base_offset)
                    .ok_or(LayoutError::SizeOverflow)?;
            }
            expected_memory.sort_by_key(|field| field.path.clone());
            let mut actual_memory = region.memory.clone();
            actual_memory.sort_by_key(|field| field.path.clone());
            if actual_memory != expected_memory {
                return Err(invalid(
                    "sum variant memory differs from its complete representation map",
                ));
            }
            let logical_representations = if let Some(aggregate) = &variant_representation.aggregate
            {
                aggregate.fields.to_vec()
            } else if variant_representation.is_zero_sized() {
                Vec::new()
            } else {
                vec![region.representation]
            };
            if logical_representations.len() != region.component_range.len() {
                return Err(invalid(
                    "sum component range differs from variant logical components",
                ));
            }
            let expected_owned = logical_representations
                .iter()
                .enumerate()
                .filter_map(|(index, representation)| {
                    (representations
                        .get(*representation)
                        .is_some_and(|representation| {
                            representation.ownership == OwnershipClass::Managed
                        }))
                    .then_some(index as u16)
                })
                .collect::<Vec<_>>();
            if region.owned_components.as_ref() != expected_owned.as_slice() {
                return Err(invalid(
                    "sum ownership profile differs from managed variant components",
                ));
            }
            previous_end = end;
            expected_component = region.component_range.end;
        }
        if self.ownership.left.managed_components != self.variant_regions[0].owned_components
            || self.ownership.right.managed_components != self.variant_regions[1].owned_components
        {
            return Err(invalid("sum ownership profile disagrees with its regions"));
        }
        if expected_component != carrier.components.len() {
            return Err(invalid(
                "sum variant component ranges do not cover the carrier",
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SumTagLayout {
    pub ty: LirType,
    pub representation: RepresentationId,
    pub offset: u32,
    pub left: u8,
    pub right: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantRegionLayout {
    pub representation: RepresentationId,
    pub base_offset: u32,
    pub size: u32,
    pub alignment: u32,
    /// Typed fields only. Padding has no path or poison identity.
    pub memory: Vec<RepresentationMemoryComponent>,
    /// Logical flattened components belonging to this variant in the direct
    /// SSA carrier. Inactive components are semantic poison and never stores.
    pub component_range: std::ops::Range<usize>,
    pub owned_components: Box<[u16]>,
}

pub type SumRepresentation = MaterializedSumLayout;

pub(crate) struct TargetSigningAccess {
    _private: (),
}

impl TargetSigningAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct TargetSigningInput {
    artifact: MonoCatArtifact,
    selected_target: SelectedTarget,
    optimization_reports: EGraphOptimizationReports,
}

impl TargetSigningInput {
    pub(crate) fn accept(
        artifact: MonoCatArtifact,
        selected_target: SelectedTarget,
        optimization_reports: EGraphOptimizationReports,
    ) -> Self {
        Self {
            artifact,
            selected_target,
            optimization_reports,
        }
    }
}

pub(crate) struct ClassificationPayloadAccess {
    _private: (),
}

impl ClassificationPayloadAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
pub(crate) struct CandidateClassificationAccess {
    _private: (),
}

#[cfg(feature = "categorical-egraph-pilot")]
impl CandidateClassificationAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

#[cfg(feature = "categorical-egraph-pilot")]
pub(crate) enum CandidateClassificationFailure {
    Signing,
    Representation,
}

pub struct TargetSignedMonoCatProgram {
    artifact: MonoCatArtifact,
    selected_target: SelectedTarget,
    preliminary_closure_planning: PreliminaryClosurePlanning,
    optimization_reports: EGraphOptimizationReports,
}

impl TargetSignedMonoCatProgram {
    pub fn validate(input: EGraphOptimizedMonoCatProgram) -> Result<Self, ClassificationError> {
        let input = input.begin_target_signing(TargetSigningAccess::new());
        let preliminary_closure_planning =
            validate_signing_artifact(&input.artifact, &input.selected_target)?;
        Ok(Self {
            artifact: input.artifact,
            selected_target: input.selected_target,
            preliminary_closure_planning,
            optimization_reports: input.optimization_reports,
        })
    }

    pub fn module(&self) -> &MonoCatModule {
        self.artifact.module()
    }

    pub fn structures(&self) -> &StructureGraph {
        self.artifact.structures()
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        &self.selected_target
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    fn take_for_classification(
        self,
    ) -> (
        MonoCatModule,
        StructureGraph,
        SelectedTarget,
        PreliminaryClosurePlanning,
        EGraphOptimizationReports,
    ) {
        let (module, structures) = self
            .artifact
            .open_for_classification(ClassificationPayloadAccess::new());
        (
            module,
            structures,
            self.selected_target,
            self.preliminary_closure_planning,
            self.optimization_reports,
        )
    }
}

fn validate_signing_artifact(
    artifact: &MonoCatArtifact,
    selected_target: &SelectedTarget,
) -> Result<PreliminaryClosurePlanning, ClassificationError> {
    let module = artifact.module();
    let structures = artifact.structures();
    // The meaning/representation binding: every realization record must name
    // a value space it can store, laid out by the selected target.
    structures.validate_realizations(selected_target.layout())?;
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
    Ok(ClosurePlanner::analyze(module)?)
}

#[derive(Clone)]
pub struct LowerableMonoCatModule {
    module: MonoCatModule,
    selected_target: SelectedTarget,
    optimization_reports: EGraphOptimizationReports,
    closure_planning: ClosurePlanning,
    binder_representations: BinderRepresentationTable,
    ownership_planning: OwnershipPlanning,
    representations: ValidatedRepresentationTable,
    function_abis: SecondaryMap<DefId, Option<AbiSignature>>,
    structure_representations: SecondaryMap<StructureId, Option<RepresentationId>>,
    sums: SecondaryMap<StructureId, Option<MaterializedSumLayout>>,
    semantic_representations: SecondaryMap<SemanticObjectId, Option<RepresentationId>>,
    semantic_sums: SecondaryMap<SemanticObjectId, Option<MaterializedSumLayout>>,
    materialized_sum_layouts: cranelift_entity::PrimaryMap<
        crate::lir::ids::MaterializedSumLayoutId,
        MaterializedSumLayout,
    >,
    sum_layout_by_structure:
        SecondaryMap<StructureId, Option<crate::lir::ids::MaterializedSumLayoutId>>,
    sum_layout_by_semantic:
        SecondaryMap<SemanticObjectId, Option<crate::lir::ids::MaterializedSumLayoutId>>,
}

impl LowerableMonoCatModule {
    pub fn module(&self) -> &MonoCatModule {
        &self.module
    }

    pub fn selected_target(&self) -> &SelectedTarget {
        &self.selected_target
    }

    pub fn optimization_reports(&self) -> &EGraphOptimizationReports {
        &self.optimization_reports
    }

    pub fn closure_planning(&self) -> &ClosurePlanning {
        &self.closure_planning
    }

    pub fn binder_representations(&self) -> &BinderRepresentationTable {
        &self.binder_representations
    }

    pub fn ownership_planning(&self) -> &OwnershipPlanning {
        &self.ownership_planning
    }

    pub fn representations(&self) -> &ValidatedRepresentationTable {
        &self.representations
    }

    pub fn function_abis(&self) -> &SecondaryMap<DefId, Option<AbiSignature>> {
        &self.function_abis
    }

    pub fn structure_representations(
        &self,
    ) -> &SecondaryMap<StructureId, Option<RepresentationId>> {
        &self.structure_representations
    }

    pub fn sums(&self) -> &SecondaryMap<StructureId, Option<MaterializedSumLayout>> {
        &self.sums
    }

    pub fn semantic_representations(
        &self,
    ) -> &SecondaryMap<SemanticObjectId, Option<RepresentationId>> {
        &self.semantic_representations
    }

    pub fn semantic_sums(&self) -> &SecondaryMap<SemanticObjectId, Option<MaterializedSumLayout>> {
        &self.semantic_sums
    }

    pub fn materialized_sum_layouts(
        &self,
    ) -> &cranelift_entity::PrimaryMap<
        crate::lir::ids::MaterializedSumLayoutId,
        MaterializedSumLayout,
    > {
        &self.materialized_sum_layouts
    }

    pub fn sum_layout_by_structure(
        &self,
    ) -> &SecondaryMap<StructureId, Option<crate::lir::ids::MaterializedSumLayoutId>> {
        &self.sum_layout_by_structure
    }

    pub fn sum_layout_by_semantic(
        &self,
    ) -> &SecondaryMap<SemanticObjectId, Option<crate::lir::ids::MaterializedSumLayoutId>> {
        &self.sum_layout_by_semantic
    }

    pub(crate) fn open_for_ssa_lowering(
        self,
        access: crate::compiler::ssa_lowerer::SsaLoweringAccess,
    ) -> crate::compiler::ssa_lowerer::SsaLoweringInput {
        let Self {
            module,
            selected_target,
            optimization_reports: _,
            closure_planning,
            binder_representations,
            ownership_planning,
            representations,
            function_abis,
            structure_representations,
            sums,
            semantic_representations,
            semantic_sums,
            materialized_sum_layouts,
            sum_layout_by_structure,
            sum_layout_by_semantic,
        } = self;
        crate::compiler::ssa_lowerer::SsaLoweringInput::accept_parts(
            module,
            selected_target,
            closure_planning,
            binder_representations,
            ownership_planning,
            representations,
            function_abis,
            structure_representations,
            sums,
            semantic_representations,
            semantic_sums,
            materialized_sum_layouts,
            sum_layout_by_structure,
            sum_layout_by_semantic,
            access,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ClassificationState {
    Unseen,
    Visiting,
    Complete,
}

pub struct RepresentationClassifier {
    p0_logical_products: std::collections::HashSet<SemanticObjectId>,
    states: HashMap<StructureId, ClassificationState>,
    components: SecondaryMap<StructureId, Option<Vec<(LirType, RepresentationId)>>>,
    representations_by_key: HashMap<RepresentationKey, RepresentationId>,
    semantic_components: SecondaryMap<SemanticObjectId, Option<Vec<(LirType, RepresentationId)>>>,
    semantic_representations: SecondaryMap<SemanticObjectId, Option<RepresentationId>>,
    semantic_sums: SecondaryMap<SemanticObjectId, Option<MaterializedSumLayout>>,
    semantic_sum_by_variants: HashMap<(RepresentationId, RepresentationId), MaterializedSumLayout>,
}

impl RepresentationClassifier {
    pub fn new() -> Self {
        Self {
            p0_logical_products: std::collections::HashSet::new(),
            states: HashMap::new(),
            components: SecondaryMap::new(),
            representations_by_key: HashMap::new(),
            semantic_components: SecondaryMap::new(),
            semantic_representations: SecondaryMap::new(),
            semantic_sums: SecondaryMap::new(),
            semantic_sum_by_variants: HashMap::new(),
        }
    }

    /// Classifies one concrete element representation transactionally for a
    /// representation-parametric collection carrier.
    ///
    /// The main module classifier and collection carriers share this entry
    /// point so collection layout never grows a second scalar/product table.
    /// A failure leaves the caller's representation table unchanged.
    pub fn classify_vector_element(
        structure: StructureId,
        structures: &StructureGraph,
        representations: &mut RepresentationTableBuilder,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, ClassificationError> {
        if !structures.validate_p0_i64_sequence_materializations() {
            return Err(LayoutError::InvalidAggregateShape(
                "P0 nominal materialization differs from its retained concrete occurrence",
            )
            .into());
        }
        if DataLayoutIdentity::for_layout(target) != *representations.target_identity() {
            return Err(ClassificationError::Layout(
                LayoutError::CorruptTargetIdentity,
            ));
        }
        structures.validate_realizations(target)?;
        let mut staged_representations = representations.clone();
        let mut classifier = Self::new();
        let mut structure_representations = SecondaryMap::new();
        let mut sums = SecondaryMap::new();
        classifier.classify_structure(
            structure,
            structures,
            &mut structure_representations,
            &mut staged_representations,
            target,
            &mut sums,
        )?;
        let representation = structure_representations[structure]
            .ok_or(ClassificationError::MissingStructure(structure))?;
        *representations = staged_representations;
        Ok(representation)
    }

    pub fn classify(
        input: TargetSignedMonoCatProgram,
    ) -> Result<LowerableMonoCatModule, ClassificationError> {
        let (
            module,
            structures,
            selected_target,
            preliminary_closure_planning,
            optimization_reports,
        ) = input.take_for_classification();
        Self::classify_validated_payload(
            module,
            structures,
            selected_target,
            preliminary_closure_planning,
            optimization_reports,
        )
    }

    #[cfg(feature = "categorical-egraph-pilot")]
    pub(crate) fn classify_optimizer_candidate(
        candidate: CertifiedOptimizerCandidate,
    ) -> Result<LowerableMonoCatModule, CandidateClassificationFailure> {
        let (artifact, selected_target, planning_reports) =
            candidate.open_for_candidate_classification(CandidateClassificationAccess::new());
        let preliminary_closure_planning = validate_signing_artifact(&artifact, &selected_target)
            .map_err(|_| CandidateClassificationFailure::Signing)?;
        let (module, structures) =
            artifact.open_for_classification(ClassificationPayloadAccess::new());
        Self::classify_validated_payload(
            module,
            structures,
            selected_target,
            preliminary_closure_planning,
            planning_reports,
        )
        .map_err(|_| CandidateClassificationFailure::Representation)
    }

    fn classify_validated_payload(
        module: MonoCatModule,
        structures: StructureGraph,
        selected_target: SelectedTarget,
        preliminary_closure_planning: PreliminaryClosurePlanning,
        optimization_reports: EGraphOptimizationReports,
    ) -> Result<LowerableMonoCatModule, ClassificationError> {
        if !structures.validate_p0_i64_sequence_materializations() {
            return Err(LayoutError::InvalidAggregateShape(
                "P0 nominal materialization differs from its retained concrete occurrence",
            )
            .into());
        }
        let mut classifier = Self::new();
        // Production semantic classification contains only the six core objects.
        // Private signature/whole-field classification is a separate pending adapter.

        let mut function_abis = SecondaryMap::new();
        let mut structure_representations = SecondaryMap::new();
        let mut sums = SecondaryMap::new();
        let target_data_layout = selected_target.layout();
        let mut representations = RepresentationTableBuilder::bootstrap(target_data_layout)?;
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
                .map(|(index, (ty, mut representation))| -> Result<_, ClassificationError> {
                    let role = if def.kind == DefinitionKind::Closure && index == 0 {
                        representation = representations.builtins.borrowed_environment;
                        AbiParameterRole::HiddenEnvironment
                    } else {
                        AbiParameterRole::User
                    };
                    let mut ownership = match role {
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
                    if role == AbiParameterRole::User
                        && ty == LirType::EnvironmentRef
                        && semantic_parameter_ownership
                            == Some(
                                crate::pcg::callable_signature::OwnershipConvention::Borrowed,
                            )
                    {
                        // Preserve callable protocol identity while removing
                        // transfer authority. A generic borrowed environment
                        // would erase the exact indirect-call contract.
                        representation = if let Some(signature) = representations.entries
                            [representation]
                            .kind
                            .callable_signature()
                        {
                            representations.push_borrowed_callable(
                                signature,
                                target_data_layout,
                            )?
                        } else {
                            representations.builtins.borrowed_environment
                        };
                        ownership = ParameterOwnership::Borrowed;
                    }
                    Ok(AbiParameter {
                        ty,
                        representation,
                        role,
                        ownership,
                    })
                })
                .collect::<Result<_, _>>()?;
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
                sum_groups: Vec::new(),
                custody_profile: None,
            });
        }

        // Internal sum parameters/results carry checked group metadata. This
        // metadata alone does not admit group custody across a boundary; P1
        // preserves the existing ownership refusals. Local node objects still
        // need their exact callable-preserving layouts.
        for (_, signature) in module.node_semantic_signatures.iter() {
            let Some(signature) = signature else {
                continue;
            };
            classifier.classify_semantic_object(
                signature.source,
                &module,
                &structures,
                &mut representations,
                target_data_layout,
            )?;
            classifier.classify_semantic_object(
                signature.target,
                &module,
                &structures,
                &mut representations,
                target_data_layout,
            )?;
        }
        // Exact concrete signatures remain authoritative for optimizer-
        // generated internal regions. Such a region can materialize a sum
        // without exposing that carrier at the surrounding function ABI, so
        // classify every concrete node boundary as well.
        for (_, signature) in module.node_signatures.iter() {
            let Some(signature) = signature else {
                continue;
            };
            classifier.classify_structure(
                signature.source,
                &structures,
                &mut structure_representations,
                &mut representations,
                target_data_layout,
                &mut sums,
            )?;
            classifier.classify_structure(
                signature.target,
                &structures,
                &mut structure_representations,
                &mut representations,
                target_data_layout,
                &mut sums,
            )?;
        }

        // All flat ABIs are complete before metadata can classify an additional
        // semantic root. Descriptor emission observes these lanes and never
        // normalizes a legacy concrete result into a different callable ABI.
        for (def_id, _) in module.definitions.iter() {
            use crate::lir::types::SumGroupBoundary;
            let domain = module.callable_signatures.by_definition[def_id]
                .map(|protocol| {
                    module
                        .callable_signatures
                        .semantic(protocol)
                        .map(|entry| entry.domain)
                })
                .transpose()?;
            let codomain =
                crate::lir::module::sum_group_result_root(&module.callable_signatures, def_id)?;
            if let Some(root) = codomain
                && classifier.semantic_components[root].is_none()
            {
                let mut pending = vec![root];
                let mut visited = std::collections::HashSet::new();
                let mut contains_sum = false;
                while let Some(object) = pending.pop() {
                    if !visited.insert(object) {
                        continue;
                    }
                    match module.callable_signatures.objects.get(object) {
                        Some(SemanticObject::Sum(_)) => {
                            contains_sum = true;
                            break;
                        }
                        Some(SemanticObject::Product(fields)) => {
                            pending.extend(fields.iter().copied())
                        }
                        _ => {}
                    }
                }
                if contains_sum {
                    classifier.classify_semantic_object(
                        root,
                        &module,
                        &structures,
                        &mut representations,
                        target_data_layout,
                    )?;
                }
            }
            let abi = function_abis[def_id]
                .as_mut()
                .ok_or(ClassificationError::MissingSignature(def_id))?;
            let parameter_slots = abi
                .params
                .iter()
                .map(|p| (p.ty, p.representation))
                .collect::<Vec<_>>();
            let result_slots = abi
                .returns
                .iter()
                .map(|p| (p.ty, p.representation))
                .collect::<Vec<_>>();
            let hidden = usize::from(
                abi.params
                    .first()
                    .is_some_and(|p| p.role == AbiParameterRole::HiddenEnvironment),
            );
            for (root, boundary, offset, slots) in [
                (
                    domain,
                    SumGroupBoundary::Parameter,
                    hidden,
                    &parameter_slots,
                ),
                (codomain, SumGroupBoundary::Result, 0, &result_slots),
            ] {
                if let Some(root) = root {
                    abi.sum_groups
                        .extend(crate::lir::module::sum_group_descriptors(
                            root,
                            boundary,
                            offset,
                            slots,
                            &module.callable_signatures,
                            &representations,
                            |object| {
                                classifier
                                    .semantic_sums
                                    .get(object)
                                    .and_then(Option::as_ref)
                            },
                        )?);
                }
            }
        }

        ClosurePlanner::validate_sum_capture_hold(
            &module,
            &preliminary_closure_planning,
            &structures,
            &sums,
            &classifier.semantic_sums,
        )?;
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

        let mut materialized_sum_layouts = cranelift_entity::PrimaryMap::new();
        let mut sum_layout_by_structure = SecondaryMap::new();
        for (structure, layout) in sums.iter() {
            if let Some(layout) = layout {
                sum_layout_by_structure[structure] =
                    Some(materialized_sum_layouts.push(layout.clone()));
            }
        }
        let mut sum_layout_by_semantic = SecondaryMap::new();
        for (semantic, layout) in classifier.semantic_sums.iter() {
            if let Some(layout) = layout {
                sum_layout_by_semantic[semantic] =
                    Some(materialized_sum_layouts.push(layout.clone()));
            }
        }
        // Revalidate every materialized sum against the complete mutable
        // representation arena immediately before the arena is frozen. The
        // frozen table and every sum layout are therefore published from one
        // validation point.
        for (_, layout) in materialized_sum_layouts.iter() {
            layout.validate(&representations.entries, target_data_layout)?;
        }
        let representations = representations.freeze()?;

        Ok(LowerableMonoCatModule {
            module,
            selected_target,
            optimization_reports,
            closure_planning,
            binder_representations,
            ownership_planning,
            representations,
            function_abis,
            structure_representations,
            sums,
            semantic_representations: classifier.semantic_representations,
            semantic_sums: classifier.semantic_sums,
            materialized_sum_layouts,
            sum_layout_by_structure,
            sum_layout_by_semantic,
        })
    }

    /// Classifies with an explicit frame stack in the recursive form's order:
    /// a memo hit returns at once, a sum checks its tag and arity on entry,
    /// fields and variants are classified left to right (each variant's
    /// representation read just after it), and every object is recorded only
    /// after its children, so representations are pushed in the same order.
    fn classify_semantic_object(
        &mut self,
        object: SemanticObjectId,
        module: &MonoCatModule,
        structures: &StructureGraph,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<Vec<(LirType, RepresentationId)>, ClassificationError> {
        enum Frame {
            Product {
                object: SemanticObjectId,
                next: usize,
                components: Vec<(LirType, RepresentationId)>,
            },
            Sum {
                object: SemanticObjectId,
                next: usize,
                components: SmallVec<[Vec<(LirType, RepresentationId)>; 2]>,
                representations: SmallVec<[RepresentationId; 2]>,
            },
        }
        let mut frames = Vec::new();
        let mut enter = Some(object);
        let mut returned = None;
        loop {
            if let Some(object) = enter.take() {
                if let Some(components) = self.semantic_components[object].clone() {
                    returned = Some(components);
                } else {
                    match &module.callable_signatures.objects[object] {
                        SemanticObject::Product(_) => frames.push(Frame::Product {
                            object,
                            next: 0,
                            components: Vec::new(),
                        }),
                        SemanticObject::Sum(variants) => {
                            representations.ensure_sum_tag(target)?;
                            if variants.len() != 2 {
                                return Err(ClassificationError::UnsupportedSumArity(
                                    variants.len(),
                                ));
                            }
                            frames.push(Frame::Sum {
                                object,
                                next: 0,
                                components: SmallVec::new(),
                                representations: SmallVec::new(),
                            });
                        }
                        leaf => {
                            let (components, representation) = self.classify_semantic_leaf(
                                leaf,
                                structures,
                                representations,
                                target,
                            )?;
                            returned = Some(self.record_semantic_object(
                                object,
                                components,
                                representation,
                                None,
                            ));
                        }
                    }
                }
            }
            let Some(frame) = frames.last_mut() else {
                return Ok(returned.expect("classified semantic object"));
            };
            match frame {
                Frame::Product {
                    object,
                    next,
                    components,
                } => {
                    let SemanticObject::Product(fields) =
                        &module.callable_signatures.objects[*object]
                    else {
                        unreachable!("product frame over a non-product object")
                    };
                    if let Some(field) = returned.take() {
                        components.extend(field);
                        *next += 1;
                    }
                    if let Some(field) = fields.get(*next) {
                        enter = Some(*field);
                        continue;
                    }
                    let object = *object;
                    let components = std::mem::take(components);
                    frames.pop();
                    let representation = self.semantic_product_representation(
                        object,
                        fields,
                        &components,
                        representations,
                        target,
                    )?;
                    returned =
                        Some(self.record_semantic_object(object, components, representation, None));
                }
                Frame::Sum {
                    object,
                    next,
                    components,
                    representations: variant_representations,
                } => {
                    let SemanticObject::Sum(variants) =
                        &module.callable_signatures.objects[*object]
                    else {
                        unreachable!("sum frame over a non-sum object")
                    };
                    if let Some(variant) = returned.take() {
                        components.push(variant);
                        let id = variants[*next];
                        variant_representations.push(
                            self.semantic_representations[id]
                                .ok_or(ClassificationError::MissingSemanticObject(id))?,
                        );
                        *next += 1;
                    }
                    if let Some(variant) = variants.get(*next) {
                        enter = Some(*variant);
                        continue;
                    }
                    let object = *object;
                    let variant_components = std::mem::take(components);
                    let variant_representations = std::mem::take(variant_representations);
                    frames.pop();
                    let mut pending = variants.to_vec();
                    let mut visited = std::collections::HashSet::new();
                    while let Some(object) = pending.pop() {
                        if !visited.insert(object) {
                            continue;
                        }
                        match &module.callable_signatures.objects[object] {
                            SemanticObject::Sum(_) => {
                                let layout = self.semantic_sums[object]
                                    .as_ref()
                                    .ok_or(ClassificationError::MissingSemanticObject(object))?;
                                if !layout.ownership.left.managed_components.is_empty()
                                    || !layout.ownership.right.managed_components.is_empty()
                                {
                                    return Err(LayoutError::InvalidAggregateLayout(
                                        "P1UnsupportedNestedMaterializedSum".into(),
                                    )
                                    .into());
                                }
                            }
                            SemanticObject::Product(fields) => {
                                pending.extend(fields.iter().copied())
                            }
                            _ => {}
                        }
                    }
                    let key = (variant_representations[0], variant_representations[1]);
                    let (components, representation, layout) =
                        if let Some(layout) = self.semantic_sum_by_variants.get(&key).cloned() {
                            let mut components = vec![(LirType::I8, layout.tag.representation)];
                            for variant in &variant_components {
                                components.extend(variant.iter().copied());
                            }
                            (components, layout.representation, layout)
                        } else {
                            let result = push_materialized_sum_layout(
                                representations,
                                target,
                                &variant_components,
                                &variant_representations,
                            )?;
                            self.semantic_sum_by_variants.insert(key, result.2.clone());
                            result
                        };
                    returned = Some(self.record_semantic_object(
                        object,
                        components,
                        representation,
                        Some(layout),
                    ));
                }
            }
        }
    }

    fn record_semantic_object(
        &mut self,
        object: SemanticObjectId,
        components: Vec<(LirType, RepresentationId)>,
        representation: RepresentationId,
        sum: Option<MaterializedSumLayout>,
    ) -> Vec<(LirType, RepresentationId)> {
        self.semantic_components[object] = Some(components.clone());
        self.semantic_representations[object] = Some(representation);
        self.semantic_sums[object] = sum;
        components
    }

    fn classify_semantic_leaf(
        &mut self,
        leaf: &SemanticObject,
        structures: &StructureGraph,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<(Vec<(LirType, RepresentationId)>, RepresentationId), ClassificationError> {
        Ok(match leaf {
            SemanticObject::Unit => (Vec::new(), representations.builtins.zero_sized),
            SemanticObject::I64 => (
                vec![(LirType::I64, representations.builtins.machine_i64)],
                representations.builtins.machine_i64,
            ),

            SemanticObject::Bool => (
                vec![(LirType::Bool, representations.builtins.boolean)],
                representations.builtins.boolean,
            ),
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
                (
                    vec![(LirType::EnvironmentRef, representation)],
                    representation,
                )
            }
            SemanticObject::Product(_) | SemanticObject::Sum(_) => {
                unreachable!("composite semantic objects are classified by frames")
            }
        })
    }

    fn semantic_product_representation(
        &mut self,
        object: SemanticObjectId,
        fields: &[SemanticObjectId],
        components: &[(LirType, RepresentationId)],
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, ClassificationError> {
        let logical_fields = self.p0_logical_products.contains(&object);
        let component_representations = if logical_fields {
            fields
                .iter()
                .map(|field| {
                    self.semantic_representations[*field]
                        .ok_or(ClassificationError::MissingSemanticObject(*field))
                })
                .collect::<Result<Vec<_>, _>>()?
        } else {
            components
                .iter()
                .map(|(_, representation)| *representation)
                .collect::<Vec<_>>()
        };
        Ok(if component_representations.is_empty() {
            representations.builtins.zero_sized
        } else if let Some(existing) =
            representations
                .entries
                .iter()
                .find_map(|(id, representation)| {
                    representation
                        .aggregate
                        .as_ref()
                        .is_some_and(|aggregate| {
                            aggregate.fields.as_slice() == component_representations.as_slice()
                                && aggregate.logical_field_ranges.is_some() == logical_fields
                        })
                        .then_some(id)
                })
        {
            existing
        } else {
            let ownership = aggregate_ownership(&component_representations, representations);
            if logical_fields {
                representations.push_p0_logical_aggregate(
                    components.iter().map(|(ty, _)| *ty).collect(),
                    &component_representations,
                    ownership,
                    target,
                )?
            } else {
                representations.push_aggregate(
                    components.iter().map(|(ty, _)| *ty).collect(),
                    &component_representations,
                    ownership,
                    target,
                )?
            }
        })
    }

    /// Classifies with an explicit frame stack in the recursive form's order:
    /// the state check and the Visiting mark happen on entry, a sum checks its
    /// tag and arity on entry, fields and variants are classified left to right
    /// (each variant's representation read just after it), and every structure
    /// is completed and recorded only after its children, so representations,
    /// sums and errors occur in the same order.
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
        enum Frame {
            Product {
                id: StructureId,
                next: usize,
                components: Vec<(LirType, RepresentationId)>,
            },
            Sum {
                id: StructureId,
                next: usize,
                classified_variants: SmallVec<[Vec<(LirType, RepresentationId)>; 2]>,
                variant_representations: SmallVec<[RepresentationId; 2]>,
            },
        }
        let mut frames = Vec::new();
        let mut enter = Some(id);
        let mut returned = None;
        loop {
            if let Some(id) = enter.take() {
                match self.classify_structure_enter(
                    id,
                    structures,
                    structure_representations,
                    representations,
                    target,
                )? {
                    StructureEntry::Done(components) => returned = Some(components),
                    StructureEntry::Product => frames.push(Frame::Product {
                        id,
                        next: 0,
                        components: Vec::new(),
                    }),
                    StructureEntry::Sum => frames.push(Frame::Sum {
                        id,
                        next: 0,
                        classified_variants: SmallVec::new(),
                        variant_representations: SmallVec::new(),
                    }),
                }
            }
            let Some(frame) = frames.last_mut() else {
                return Ok(returned.expect("classified structure"));
            };
            match frame {
                Frame::Product {
                    id,
                    next,
                    components,
                } => {
                    let ConcreteStructure::Product { fields } = &structures.nodes[*id] else {
                        unreachable!("product frame over a non-product structure")
                    };
                    if let Some(field) = returned.take() {
                        components.extend(field);
                        *next += 1;
                    }
                    if let Some(field) = fields.get(*next) {
                        enter = Some(*field);
                        continue;
                    }
                    let id = *id;
                    let components = std::mem::take(components);
                    frames.pop();
                    let representation = Self::structure_product_representation(
                        &components,
                        representations,
                        target,
                    )?;
                    returned = Some(self.record_structure(
                        id,
                        components,
                        representation,
                        structure_representations,
                    ));
                }
                Frame::Sum {
                    id,
                    next,
                    classified_variants,
                    variant_representations,
                } => {
                    let ConcreteStructure::Sum { variants } = &structures.nodes[*id] else {
                        unreachable!("sum frame over a non-sum structure")
                    };
                    if let Some(variant_components) = returned.take() {
                        let variant = variants[*next];
                        variant_representations.push(
                            structure_representations[variant]
                                .ok_or(ClassificationError::MissingStructure(variant))?,
                        );
                        classified_variants.push(variant_components);
                        *next += 1;
                    }
                    if let Some(variant) = variants.get(*next) {
                        enter = Some(*variant);
                        continue;
                    }
                    let id = *id;
                    let classified_variants = std::mem::take(classified_variants);
                    let variant_representations = std::mem::take(variant_representations);
                    frames.pop();
                    let (components, representation) = Self::structure_sum_layout(
                        id,
                        structures,
                        classified_variants,
                        variant_representations,
                        representations,
                        target,
                        sums,
                    )?;
                    returned = Some(self.record_structure(
                        id,
                        components,
                        representation,
                        structure_representations,
                    ));
                }
            }
        }
    }

    /// The recursive form's entry: its state check, the Visiting mark, the node
    /// lookup, a leaf's classification and record, or a sum's tag and arity.
    fn classify_structure_enter(
        &mut self,
        id: StructureId,
        structures: &StructureGraph,
        structure_representations: &mut SecondaryMap<StructureId, Option<RepresentationId>>,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<StructureEntry, ClassificationError> {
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
                    .ok_or(ClassificationError::MissingStructure(id))
                    .map(StructureEntry::Done);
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
            // A scalar or carrier value space is classified through its
            // realization, which target signing has checked; the value space
            // only decides which realizations are valid.
            ConcreteStructure::Scalar(_) | ConcreteStructure::Carrier => {
                let (ty, representation) = match (node, structures.realization(id)) {
                    (
                        ConcreteStructure::Scalar(ScalarStructure::I64),
                        Some(MachineScalar::I64 | MachineScalar::MachineI64),
                    ) => (LirType::I64, representations.builtins.machine_i64),
                    (ConcreteStructure::Scalar(ScalarStructure::Bool), Some(MachineScalar::Bool)) => {
                        (LirType::Bool, representations.builtins.boolean)
                    }
                    (ConcreteStructure::Carrier, Some(MachineScalar::Pointer))
                        if structures.is_p0_i64_sequence_materialization(id) =>
                    {
                        let scalar = target.scalar(&LirType::EnvironmentRef)?;
                        let existing = representations
                            .entries
                            .iter()
                            .find_map(|(id, r)| {
                                (r.kind.is_p0_i64_sequence()
                                    && r.ownership == OwnershipClass::Managed)
                                    .then_some(id)
                            });
                        let representation = existing.unwrap_or_else(|| {
                            representations.entries.push(Representation {
                                kind: RepresentationKind::P0_I64_SEQUENCE,
                                components: smallvec::smallvec![LirType::EnvironmentRef],
                                aggregate: None,
                                size: scalar.size,
                                alignment: scalar.alignment,
                                passing: PassingMode::Direct,
                                ownership: OwnershipClass::Managed,
                            })
                        });
                        (LirType::EnvironmentRef, representation)
                    }
                    _ => return Err(ClassificationError::UnsupportedScalar),
                };
                (vec![(ty, representation)], representation)
            }
            ConcreteStructure::Product { .. } => return Ok(StructureEntry::Product),
            ConcreteStructure::Sum { variants } => {
                representations.ensure_sum_tag(target)?;
                if variants.len() != 2 {
                    return Err(ClassificationError::UnsupportedSumArity(variants.len()));
                }
                return Ok(StructureEntry::Sum);
            }
        };
        Ok(StructureEntry::Done(self.record_structure(
            id,
            components,
            representation,
            structure_representations,
        )))
    }

    /// The recursive form's tail: the representation, the components memo and
    /// the Complete mark, in that order.
    fn record_structure(
        &mut self,
        id: StructureId,
        components: Vec<(LirType, RepresentationId)>,
        representation: RepresentationId,
        structure_representations: &mut SecondaryMap<StructureId, Option<RepresentationId>>,
    ) -> Vec<(LirType, RepresentationId)> {
        structure_representations[id] = Some(representation);
        self.components[id] = Some(components.clone());
        self.states.insert(id, ClassificationState::Complete);
        components
    }

    /// A product's aggregate over its flattened components, after its fields.
    fn structure_product_representation(
        components: &[(LirType, RepresentationId)],
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, ClassificationError> {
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
        Ok(representation)
    }

    /// A sum's materialized layout over its classified variants, after them.
    fn structure_sum_layout(
        id: StructureId,
        structures: &StructureGraph,
        classified_variants: SmallVec<[Vec<(LirType, RepresentationId)>; 2]>,
        variant_representations: SmallVec<[RepresentationId; 2]>,
        representations: &mut RepresentationTable,
        target: &TargetDataLayout,
        sums: &mut SecondaryMap<StructureId, Option<SumRepresentation>>,
    ) -> Result<(Vec<(LirType, RepresentationId)>, RepresentationId), ClassificationError> {
        let ConcreteStructure::Sum { variants } = &structures.nodes[id] else {
            unreachable!("sum layout over a non-sum structure")
        };
        let mut pending = variants.to_vec();
        let mut visited = std::collections::HashSet::new();
        while let Some(structure) = pending.pop() {
            if !visited.insert(structure) {
                continue;
            }
            match &structures.nodes[structure] {
                ConcreteStructure::Sum { .. } => {
                    let layout = sums[structure]
                        .as_ref()
                        .ok_or(ClassificationError::MissingStructure(structure))?;
                    if !layout.ownership.left.managed_components.is_empty()
                        || !layout.ownership.right.managed_components.is_empty()
                    {
                        return Err(LayoutError::InvalidAggregateLayout(
                            "P1UnsupportedNestedMaterializedSum".into(),
                        )
                        .into());
                    }
                }
                ConcreteStructure::Product { fields } => pending.extend(fields.iter().copied()),
                _ => {}
            }
        }
        let mut components = vec![(LirType::I8, representations.builtins.sum_tag)];
        let mut component_ranges = SmallVec::<[std::ops::Range<usize>; 2]>::new();
        for variant in &classified_variants {
            let start = components.len();
            components.extend(variant.iter().copied());
            component_ranges.push(start..components.len());
        }

        let tag = target.scalar(&LirType::I8)?;
        let mut cursor = tag.size;
        let mut sum_alignment = tag.alignment;
        let mut variant_regions = SmallVec::new();
        for (variant_ordinal, variant) in variant_representations.into_iter().enumerate() {
            let variant_index = variant_ordinal;
            let variant_layout = &representations.entries[variant];
            cursor = align_up(cursor, variant_layout.alignment)?;
            let base = cursor;
            let size = align_up(variant_layout.size, variant_layout.alignment)?;
            let mut memory = if let Some(aggregate) = &variant_layout.aggregate {
                aggregate.memory.clone()
            } else if variant_layout.kind.callable_signature().is_some() {
                vec![
                    RepresentationMemoryComponent {
                        path: smallvec::smallvec![0],
                        representation: representations.builtins.function_ref,
                        ty: LirType::FunctionRef,
                        offset: 0,
                        alignment: target.pointer_alignment,
                    },
                    RepresentationMemoryComponent {
                        path: smallvec::smallvec![1],
                        representation: representations.builtins.managed_environment,
                        ty: LirType::EnvironmentRef,
                        offset: target.pointer_size,
                        alignment: target.pointer_alignment,
                    },
                ]
            } else if variant_layout.is_zero_sized() {
                Vec::new()
            } else {
                vec![RepresentationMemoryComponent {
                    path: smallvec::smallvec![0],
                    representation: variant,
                    ty: variant_layout.components[0],
                    offset: 0,
                    alignment: variant_layout.alignment,
                }]
            };
            let variant_ordinal = u16::try_from(variant_ordinal).map_err(|_| {
                crate::compiler::target_layout::LayoutError::InvalidAggregateShape(
                    "too many sum variants",
                )
            })?;
            for field in &mut memory {
                field.path.insert(0, variant_ordinal);
                field.offset = field
                    .offset
                    .checked_add(base)
                    .ok_or(crate::compiler::target_layout::LayoutError::SizeOverflow)?;
            }
            let owned_components = classified_variants[variant_index]
                .iter()
                .enumerate()
                .filter_map(|(component, (_, representation))| {
                    (representations.entries[*representation].ownership == OwnershipClass::Managed)
                        .then_some(component as u16)
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            variant_regions.push(VariantRegionLayout {
                representation: variant,
                base_offset: base,
                size,
                alignment: variant_layout.alignment,
                memory,
                component_range: component_ranges[variant_index].clone(),
                owned_components,
            });
            cursor = cursor
                .checked_add(size)
                .ok_or(crate::compiler::target_layout::LayoutError::SizeOverflow)?;
            sum_alignment = sum_alignment.max(variant_layout.alignment);
        }
        let size = align_up(cursor, sum_alignment)?;
        let ownership = aggregate_ownership(
            &components
                .iter()
                .skip(1)
                .map(|(_, representation)| *representation)
                .collect::<Vec<_>>(),
            representations,
        );
        let representation = representations.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: components.iter().map(|(ty, _)| *ty).collect(),
            aggregate: None,
            size,
            alignment: sum_alignment,
            passing: match components.len() {
                0 => PassingMode::ZeroSized,
                1 => PassingMode::Direct,
                2 => PassingMode::DirectPair,
                _ => PassingMode::Indirect,
            },
            ownership,
        });
        let sum_ownership = sum_ownership_profile(&variant_regions);
        let layout = MaterializedSumLayout {
            representation,
            tag: SumTagLayout {
                ty: LirType::I8,
                representation: representations.builtins.sum_tag,
                offset: 0,
                left: 0,
                right: 1,
            },
            variant_regions,
            ownership: sum_ownership,
            size,
            alignment: sum_alignment,
            target: fingerprint_layout(target),
        };
        layout.validate(&representations.entries, target)?;
        sums[id] = Some(layout);
        Ok((components, representation))
    }
}

/// What entering one structure produced: a finished (memoized or leaf)
/// classification, or a composite whose children come next.
enum StructureEntry {
    Done(Vec<(LirType, RepresentationId)>),
    Product,
    Sum,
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

fn push_materialized_sum_layout(
    representations: &mut RepresentationTable,
    target: &TargetDataLayout,
    variants: &[Vec<(LirType, RepresentationId)>],
    variant_representations: &[RepresentationId],
) -> Result<
    (
        Vec<(LirType, RepresentationId)>,
        RepresentationId,
        MaterializedSumLayout,
    ),
    ClassificationError,
> {
    if variants.len() != 2 || variant_representations.len() != 2 {
        return Err(ClassificationError::UnsupportedSumArity(variants.len()));
    }
    let mut components = vec![(LirType::I8, representations.builtins.sum_tag)];
    let mut ranges = SmallVec::<[std::ops::Range<usize>; 2]>::new();
    for variant in variants {
        let start = components.len();
        components.extend(variant.iter().copied());
        ranges.push(start..components.len());
    }

    let tag = target.scalar(&LirType::I8)?;
    let mut cursor = tag.size;
    let mut alignment = tag.alignment;
    let mut regions = SmallVec::<[VariantRegionLayout; 2]>::new();
    for (variant_ordinal, variant) in variant_representations.iter().copied().enumerate() {
        let metadata = &representations.entries[variant];
        cursor = align_up(cursor, metadata.alignment)?;
        let base_offset = cursor;
        let size = align_up(metadata.size, metadata.alignment)?;
        let mut memory = if let Some(aggregate) = &metadata.aggregate {
            aggregate.memory.clone()
        } else if metadata.kind.callable_signature().is_some() {
            vec![
                RepresentationMemoryComponent {
                    path: smallvec::smallvec![0],
                    representation: representations.builtins.function_ref,
                    ty: LirType::FunctionRef,
                    offset: 0,
                    alignment: target.pointer_alignment,
                },
                RepresentationMemoryComponent {
                    path: smallvec::smallvec![1],
                    representation: representations.builtins.managed_environment,
                    ty: LirType::EnvironmentRef,
                    offset: target.pointer_size,
                    alignment: target.pointer_alignment,
                },
            ]
        } else if metadata.is_zero_sized() {
            Vec::new()
        } else {
            vec![RepresentationMemoryComponent {
                path: smallvec::smallvec![0],
                representation: variant,
                ty: metadata.components[0],
                offset: 0,
                alignment: metadata.alignment,
            }]
        };
        let ordinal = u16::try_from(variant_ordinal)
            .map_err(|_| ClassificationError::UnsupportedSumArity(variants.len()))?;
        for field in &mut memory {
            field.path.insert(0, ordinal);
            field.offset = field
                .offset
                .checked_add(base_offset)
                .ok_or(crate::compiler::target_layout::LayoutError::SizeOverflow)?;
        }
        let owned_components = variants[variant_ordinal]
            .iter()
            .enumerate()
            .filter_map(|(component, (_, representation))| {
                (representations.entries[*representation].ownership == OwnershipClass::Managed)
                    .then_some(component as u16)
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        regions.push(VariantRegionLayout {
            representation: variant,
            base_offset,
            size,
            alignment: metadata.alignment,
            memory,
            component_range: ranges[variant_ordinal].clone(),
            owned_components,
        });
        cursor = cursor
            .checked_add(size)
            .ok_or(crate::compiler::target_layout::LayoutError::SizeOverflow)?;
        alignment = alignment.max(metadata.alignment);
    }
    let size = align_up(cursor, alignment)?;
    let ownership = aggregate_ownership(
        &components
            .iter()
            .skip(1)
            .map(|(_, representation)| *representation)
            .collect::<Vec<_>>(),
        representations,
    );
    let representation = representations.entries.push(Representation {
        kind: RepresentationKind::PLAIN,
        components: components.iter().map(|(ty, _)| *ty).collect(),
        aggregate: None,
        size,
        alignment,
        passing: passing_mode_for_physical_arity(components.len()),
        ownership,
    });
    let sum_ownership = sum_ownership_profile(&regions);
    let layout = MaterializedSumLayout {
        representation,
        tag: SumTagLayout {
            ty: LirType::I8,
            representation: representations.builtins.sum_tag,
            offset: 0,
            left: 0,
            right: 1,
        },
        variant_regions: regions,
        ownership: sum_ownership,
        size,
        alignment,
        target: fingerprint_layout(target),
    };
    layout.validate(&representations.entries, target)?;
    Ok((components, representation, layout))
}

fn sum_ownership_profile(regions: &[VariantRegionLayout]) -> SumOwnershipProfile {
    SumOwnershipProfile {
        left: VariantOwnershipProfile {
            managed_components: regions[0].owned_components.clone(),
        },
        right: VariantOwnershipProfile {
            managed_components: regions[1].owned_components.clone(),
        },
    }
}

#[cfg(test)]
mod cp008_stage5_tests;

#[cfg(test)]
mod cp008_stage8a_tests;

#[cfg(test)]
mod sum_layout_tests {
    use super::*;
    use crate::lir::inst::SumVariant;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;

    #[test]
    fn classified_artifact_source_exposes_only_immutable_authority() {
        let classifier_source = include_str!("representation_classifier.rs");
        let declaration = classifier_source
            .split_once("pub struct LowerableMonoCatModule {")
            .expect("classified artifact declaration")
            .1
            .split_once("\n}")
            .expect("classified artifact body")
            .0;
        assert!(
            declaration
                .lines()
                .all(|line| !line.trim_start().starts_with("pub ")),
            "classified artifact fields must remain private"
        );
        assert_eq!(
            classifier_source
                .matches(concat!("Ok(Lowerable", "MonoCatModule {"))
                .count(),
            1,
            "only representation classification may publish the artifact"
        );
        assert!(!classifier_source.contains(concat!("pub fn new(", "LowerableMonoCatModule")));
        for forbidden in [
            concat!("fn module_", "mut"),
            concat!("fn parts_", "mut"),
            concat!("fn into_", "parts"),
            concat!("fn ", "unpack"),
            concat!("fn ", "split"),
            concat!("fn ", "decompose"),
        ] {
            assert!(
                !classifier_source.contains(forbidden),
                "classified artifact reintroduced mutable or generic extraction API {forbidden}"
            );
        }

        let lowerer_source = include_str!("ssa_lowerer.rs");
        assert!(lowerer_source.contains(concat!("pub(crate) struct Ssa", "LoweringAccess")));
        assert!(lowerer_source.contains(concat!("pub(crate) struct Ssa", "LoweringInput")));
        assert!(
            lowerer_source.contains(concat!("pub fn lower(source: ", "LowerableMonoCatModule)"))
        );
        assert!(
            !lowerer_source.contains(concat!("pub fn new(source: ", "LowerableMonoCatModule)"))
        );
        assert!(!lowerer_source.contains(concat!("pub source: ", "LowerableMonoCatModule")));
        let lower_transition = lowerer_source
            .split_once("pub fn lower(source: LowerableMonoCatModule)")
            .expect("public classified-to-LIR transition")
            .1
            .split_once("fn lower_once")
            .expect("private lowering implementation")
            .0;
        assert!(lower_transition.contains("source.open_for_ssa_lowering"));
        assert!(lower_transition.contains("if unsafe_stack_plans.is_empty()"));
        assert_eq!(
            lower_transition
                .matches("OwnershipPlanning::analyze(")
                .count(),
            1,
            "feedback promotion must have exactly one ownership reanalysis site"
        );

        let input_source = include_str!("ssa_lowerer.rs");
        assert!(input_source.contains("pub(crate) fn accept_parts("));
        for forbidden_clone in [
            concat!("source.module()", ".clone()"),
            concat!("source.closure_planning()", ".clone()"),
            concat!("source.representations()", ".clone()"),
        ] {
            assert!(
                !input_source.contains(forbidden_clone),
                "consuming SSA boundary reintroduced full classified clone {forbidden_clone}"
            );
        }
    }

    fn classify_fixture(
        mut module: MonoCatModule,
        structures: StructureGraph,
    ) -> LowerableMonoCatModule {
        for definition in module.definitions.values() {
            if module
                .node_signatures
                .get(definition.root)
                .and_then(Option::as_ref)
                .is_none()
            {
                module.node_signatures[definition.root] = definition.signature.clone();
            }
        }
        let monomorphized =
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module, structures,
            );
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        let optimized =
            crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                materialized,
                SelectedTarget::bootstrap_for_layout(TargetDataLayout::bootstrap_64()).unwrap(),
                &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                    enabled: false,
                    ..Default::default()
                },
            )
            .unwrap();
        let signed = TargetSignedMonoCatProgram::validate(optimized).unwrap();
        RepresentationClassifier::classify(signed).unwrap()
    }

    /// The meaning phases accept the program, whatever its realization
    /// records say; target signing alone checks the binding.
    fn sign_fixture(
        mut module: MonoCatModule,
        structures: StructureGraph,
    ) -> Result<TargetSignedMonoCatProgram, ClassificationError> {
        for definition in module.definitions.values() {
            module.node_signatures[definition.root] = definition.signature.clone();
        }
        let monomorphized =
            crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                module, structures,
            );
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        let optimized =
            crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                materialized,
                SelectedTarget::bootstrap_for_layout(TargetDataLayout::bootstrap_64()).unwrap(),
                &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                    enabled: false,
                    ..Default::default()
                },
            )
            .unwrap();
        TargetSignedMonoCatProgram::validate(optimized)
    }

    #[test]
    fn target_signing_checks_the_meaning_representation_binding() {
        use crate::structure_graph::RealizationError;
        let identity_over = |realization: Option<MachineScalar>| {
            let mut structures = StructureGraph::new();
            let integer = structures
                .nodes
                .push(ConcreteStructure::Scalar(ScalarStructure::I64));
            if let Some(realization) = realization {
                structures.realize(integer, realization);
            }
            let mut graph = MonoCatGraph::new();
            let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
            let mut module = MonoCatModule::new(graph);
            module.definitions.push(MonoCatDefinition {
                name: "identity_i64".into(),
                kind: DefinitionKind::Function,
                user_parameter_count: 1,
                root,
                signature: Some(ConcreteMorphismSignature {
                    source: integer,
                    target: integer,
                }),
                provenance: SourceAnchor::default(),
            });
            (module, structures, integer)
        };

        // The canonical and the machine-integer realizations both sign and
        // classify as the same 64-bit LIR scalar.
        for realization in [None, Some(MachineScalar::I64), Some(MachineScalar::MachineI64)] {
            let (module, structures, integer) = identity_over(realization);
            let signed = sign_fixture(module, structures).unwrap();
            let classified = RepresentationClassifier::classify(signed).unwrap();
            let representation = classified.structure_representations()[integer].unwrap();
            assert_eq!(
                classified.representations().entries[representation].components.as_slice(),
                [LirType::I64]
            );
        }

        // A machine scalar that cannot store the value space passes every
        // meaning phase and is refused at the signing boundary.
        for machine in [MachineScalar::Bool, MachineScalar::Pointer, MachineScalar::I32] {
            let (module, structures, integer) = identity_over(Some(machine));
            assert!(matches!(
                sign_fixture(module, structures),
                Err(ClassificationError::Realization(RealizationError::Incompatible {
                    structure,
                    machine: refused,
                })) if structure == integer && refused == machine
            ));
        }
    }

    #[test]
    fn materialized_sum_regions_are_independently_aligned_and_tail_padded() {
        let mut structures = StructureGraph::new();
        let boolean = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
        let integer = structures.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            crate::structure_graph::MachineScalar::MachineI64,
        );
        let sum = structures.nodes.push(ConcreteStructure::Sum {
            variants: smallvec::smallvec![boolean, integer],
        });
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "sum_layout".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: Some(ConcreteMorphismSignature {
                source: sum,
                target: sum,
            }),
            provenance: SourceAnchor::default(),
        });

        let classified = classify_fixture(module, structures);
        let layout = classified.sums()[sum].as_ref().unwrap();
        assert_eq!(layout.alignment, 8);
        assert_eq!(layout.size, 16);
        assert_eq!(layout.variant_regions[0].base_offset, 1);
        assert_eq!(layout.variant_regions[0].size, 1);
        assert_eq!(layout.variant_regions[0].memory[0].offset, 1);
        assert_eq!(layout.variant_regions[0].memory[0].path.as_slice(), [0, 0]);
        assert_eq!(layout.variant_regions[1].base_offset, 8);
        assert_eq!(layout.variant_regions[1].size, 8);
        assert_eq!(layout.variant_regions[1].memory[0].offset, 8);
        assert_eq!(layout.variant_regions[1].memory[0].path.as_slice(), [1, 0]);

        let mut missing_field = layout.clone();
        missing_field.variant_regions[0].memory.clear();
        assert!(
            missing_field
                .validate(
                    &classified.representations().entries,
                    classified.selected_target().layout()
                )
                .is_err()
        );

        let mut dangling_field = layout.clone();
        dangling_field.variant_regions[0].memory[0].representation =
            RepresentationId::from_u32(10_000);
        assert!(
            dangling_field
                .validate(
                    &classified.representations().entries,
                    classified.selected_target().layout()
                )
                .is_err()
        );

        let mut incorrect_ownership = layout.clone();
        incorrect_ownership.variant_regions[0].owned_components = Box::new([0]);
        assert!(
            incorrect_ownership
                .validate(
                    &classified.representations().entries,
                    classified.selected_target().layout()
                )
                .is_err()
        );
    }

    #[test]
    fn callable_and_scalar_sum_keeps_disjoint_aligned_regions() {
        let mut structures = StructureGraph::new();
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let i64_structure = structures.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            crate::structure_graph::MachineScalar::MachineI64,
        );
        let sum_structure = structures.nodes.push(ConcreteStructure::Sum {
            variants: smallvec::smallvec![closure, i64_structure],
        });
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let mut module = MonoCatModule::new(graph);
        module.definitions.push(MonoCatDefinition {
            name: "callable_sum_layout".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: Some(ConcreteMorphismSignature {
                source: sum_structure,
                target: sum_structure,
            }),
            provenance: SourceAnchor::default(),
        });
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callable = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callable));
        let sum_object =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    callable_object,
                    i64_object
                ]));
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: sum_object,
            target: sum_object,
        });

        let classified = classify_fixture(module, structures);
        let layout = classified.semantic_sums()[sum_object].as_ref().unwrap();
        let left = &layout.variant_regions[SumVariant::Left.ordinal()];
        let right = &layout.variant_regions[SumVariant::Right.ordinal()];
        assert_eq!(layout.tag.offset, 0);
        assert_eq!(left.base_offset, 8);
        assert_eq!(left.memory[0].offset, 8);
        assert_eq!(left.memory[0].ty, LirType::FunctionRef);
        assert_eq!(left.memory[1].offset, 16);
        assert_eq!(left.memory[1].ty, LirType::EnvironmentRef);
        assert_eq!(right.base_offset, 24);
        assert_eq!(right.memory[0].offset, 24);
        assert_eq!(layout.size, 32);
        assert_eq!(layout.alignment, 8);
        assert_eq!(layout.ownership.left.managed_components.as_ref(), [0]);
        assert!(layout.ownership.right.managed_components.is_empty());
    }
}

#[cfg(test)]
#[path = "representation_classifier/managed_sum_p1_tests.rs"]
mod managed_sum_p1_tests;

#[cfg(test)]
#[path = "representation_classifier/managed_sum_p1_capture_tests.rs"]
mod managed_sum_p1_capture_tests;

#[cfg(test)]
#[path = "representation_classifier/managed_sum_p1_refusal_tests.rs"]
mod managed_sum_p1_refusal_tests;

#[cfg(test)]
#[path = "representation_classifier/managed_sum_p2_tests.rs"]
mod managed_sum_p2_tests;

#[cfg(test)]
#[path = "representation_classifier/managed_sum_h0137_f01_tests.rs"]
mod managed_sum_h0137_f01_tests;

#[cfg(test)]
#[path = "representation_classifier/t1_custody_profile_tests.rs"]
mod t1_custody_profile_tests;

#[cfg(test)]
#[path = "representation_classifier/t2_custody_abi_tests.rs"]
mod t2_custody_abi_tests;

// PROPOSED T3 first split: source-bound unknown-tag identity body shape.
#[cfg(test)]
#[path = "representation_classifier/t3_identity_body_tests.rs"]
mod t3_identity_body_tests;
