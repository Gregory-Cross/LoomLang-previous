use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::{
    DataLayoutIdentity, LayoutError, SelectedTarget, TargetDataLayout, align_up,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{
    AbiSignatureId, ClosureLayoutId, ConstantId, LirFunctionId, MaterializedSumLayoutId,
};
use crate::lir::types::{AbiSignature, LirType};
use cranelift_entity::{EntityRef, PrimaryMap};
use smallvec::SmallVec;

pub struct LirModule {
    /// Owned private source authority; only the private producer can construct it.
    pub(crate) private_p0_s1:
        Option<Box<crate::compiler::private_p0_s1::executable_lir::PrivateExecutableSource>>,
    pub selected_target: SelectedTarget,
    pub closure_planning: crate::compiler::closure_plan::ClosurePlanning,
    pub binder_representations: crate::compiler::closure_plan::BinderRepresentationTable,
    pub hidden_environment_effects:
        crate::compiler::hidden_environment_effect::HiddenEnvironmentEffects,
    pub ownership_planning: crate::compiler::ownership::OwnershipPlanning,
    pub representations: ValidatedRepresentationTable,
    pub constants: PrimaryMap<ConstantId, ConstantData>,
    pub abi_signatures: PrimaryMap<AbiSignatureId, AbiSignature>,
    pub callable_signatures: crate::pcg::callable_signature::CallableSignatureTable,
    pub materialized_sum_layouts: PrimaryMap<
        MaterializedSumLayoutId,
        crate::compiler::representation_classifier::MaterializedSumLayout,
    >,
    pub dictionary_layouts: PrimaryMap<
        crate::pcg::ids::DictionarySchemaId,
        crate::compiler::dictionary::DictionaryLayout,
    >,
    pub static_dictionaries: crate::compiler::dictionary::StaticDictionaryTable,
    pub dictionary_cleanup_plans: crate::compiler::dictionary::StackDictionaryCleanupPlanTable,
    pub dictionary_drop_glue_by_cleanup: cranelift_entity::SecondaryMap<
        crate::lir::ids::DictionaryCleanupPlanId,
        Option<crate::lir::ids::LirFunctionId>,
    >,
    pub sum_layout_by_structure: cranelift_entity::SecondaryMap<
        crate::pcg::ids::StructureId,
        Option<MaterializedSumLayoutId>,
    >,
    pub sum_layout_by_semantic: cranelift_entity::SecondaryMap<
        crate::pcg::ids::SemanticObjectId,
        Option<MaterializedSumLayoutId>,
    >,
    pub functions: PrimaryMap<LirFunctionId, LirFunction>,
    pub drop_glue_by_layout: cranelift_entity::SecondaryMap<ClosureLayoutId, Option<LirFunctionId>>,
    pub sum_drop_glue_by_layout:
        cranelift_entity::SecondaryMap<MaterializedSumLayoutId, Option<LirFunctionId>>,
    pub entry_point: Option<LirFunctionId>,
}

impl LirModule {
    pub fn new() -> Self {
        Self::with_selected_target(SelectedTarget::bootstrap_host())
    }

    pub fn with_target_data_layout(target_data_layout: TargetDataLayout) -> Self {
        Self::with_selected_target(
            SelectedTarget::bootstrap_for_layout(target_data_layout)
                .expect("the target data layout must be valid"),
        )
    }

    pub fn with_selected_target(selected_target: SelectedTarget) -> Self {
        let representations = RepresentationTableBuilder::bootstrap(selected_target.layout())
            .and_then(RepresentationTableBuilder::freeze)
            .expect("the built-in target data layout must be valid");
        Self {
            private_p0_s1: None,
            selected_target,
            closure_planning: crate::compiler::closure_plan::ClosurePlanning::new(),
            binder_representations: crate::compiler::closure_plan::BinderRepresentationTable::new(),
            hidden_environment_effects:
                crate::compiler::hidden_environment_effect::HiddenEnvironmentEffects::default(),
            ownership_planning: crate::compiler::ownership::OwnershipPlanning::new(),
            representations,
            constants: PrimaryMap::new(),
            abi_signatures: PrimaryMap::new(),
            callable_signatures: crate::pcg::callable_signature::CallableSignatureTable::new(),
            materialized_sum_layouts: PrimaryMap::new(),
            dictionary_layouts: PrimaryMap::new(),
            static_dictionaries: crate::compiler::dictionary::StaticDictionaryTable::default(),
            dictionary_cleanup_plans:
                crate::compiler::dictionary::StackDictionaryCleanupPlanTable::default(),
            dictionary_drop_glue_by_cleanup: cranelift_entity::SecondaryMap::new(),
            sum_layout_by_structure: cranelift_entity::SecondaryMap::new(),
            sum_layout_by_semantic: cranelift_entity::SecondaryMap::new(),
            functions: PrimaryMap::new(),
            drop_glue_by_layout: cranelift_entity::SecondaryMap::new(),
            sum_drop_glue_by_layout: cranelift_entity::SecondaryMap::new(),
            entry_point: None,
        }
    }

    pub fn target_data_layout(&self) -> &TargetDataLayout {
        self.selected_target.layout()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnershipClass {
    Trivial,
    Managed,
    BorrowableReference,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnershipShape {
    Trivial,
    ImmortalOnly,
    SingleManagedComponent {
        component: u16,
    },
    Composite {
        managed_components: SmallVec<[u16; 4]>,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct BuiltinRepresentations {
    pub zero_sized: RepresentationId,
    pub machine_i64: RepresentationId,
    pub sum_tag: RepresentationId,
    pub boolean: RepresentationId,
    pub function_ref: RepresentationId,
    pub managed_environment: RepresentationId,
    pub borrowed_environment: RepresentationId,
    pub static_environment: RepresentationId,
    pub dropping_environment: RepresentationId,
}

#[derive(Clone, Debug)]
pub struct RepresentationTable {
    pub entries: PrimaryMap<RepresentationId, Representation>,
    pub builtins: BuiltinRepresentations,
    target_layout: TargetDataLayout,
    target_identity: DataLayoutIdentity,
}

/// Mutable, target-bound representation construction authority.
///
/// The compatibility name `RepresentationTable` remains the concrete builder
/// during this migration so existing construction helpers cannot accidentally
/// receive the immutable post-classification authority.
pub type RepresentationTableBuilder = RepresentationTable;

/// Immutable representation authority published after complete validation.
///
/// Freezing moves the builder's exact arena into this wrapper. It never
/// compacts, reorders, deduplicates, or replaces a `RepresentationId`.
#[derive(Clone, Debug)]
pub struct ValidatedRepresentationTable {
    table: RepresentationTable,
}

impl std::ops::Deref for ValidatedRepresentationTable {
    type Target = RepresentationTable;

    fn deref(&self) -> &Self::Target {
        &self.table
    }
}

impl ValidatedRepresentationTable {
    /// Begin a transactional extension from an immutable snapshot. The
    /// published table remains unchanged until the returned builder freezes
    /// successfully.
    pub fn to_builder(&self) -> RepresentationTableBuilder {
        self.table.clone()
    }
}

#[derive(Clone, Debug)]
pub struct Representation {
    pub kind: RepresentationKind,
    pub components: SmallVec<[LirType; 4]>,
    /// Present for internal products. This retains semantic field identity and
    /// a target-specific flat byte map even when the register form is a flat
    /// list of SSA components.
    pub aggregate: Option<AggregateRepresentation>,
    pub size: u32,
    pub alignment: u32,
    pub passing: PassingMode,
    pub ownership: OwnershipClass,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateRepresentation {
    pub fields: SmallVec<[RepresentationId; 4]>,
    /// S1 whole logical fields, including empty fields and nested scalar pairs.
    /// None retains the ordinary flat-component aggregate contract.
    pub logical_field_ranges: Option<SmallVec<[std::ops::Range<usize>; 4]>>,
    pub memory: Vec<RepresentationMemoryComponent>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepresentationMemoryComponent {
    pub path: SmallVec<[u16; 4]>,
    pub representation: RepresentationId,
    pub ty: LirType,
    pub offset: u32,
    pub alignment: u32,
}

pub fn passing_mode_for_physical_arity(component_count: usize) -> PassingMode {
    match component_count {
        0 => PassingMode::ZeroSized,
        1 => PassingMode::Direct,
        2 => PassingMode::DirectPair,
        _ => PassingMode::Indirect,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RepresentationKind(u32);

impl RepresentationKind {
    const CALLABLE_TAG: u32 = 1 << 31;
    const COLLECTION_TAG: u32 = 1 << 30;
    const DICTIONARY_TAG: u32 = Self::CALLABLE_TAG | Self::COLLECTION_TAG;
    const TAG_MASK: u32 = Self::CALLABLE_TAG | Self::COLLECTION_TAG;
    const ID_MASK: u32 = !Self::TAG_MASK;

    pub const PLAIN: Self = Self(0);
    /// Private P0-S1-v1 marker, disjoint from existing declared protocol tags.
    pub const P0_I64_SEQUENCE: Self = Self(1);
    pub const fn is_p0_i64_sequence(self) -> bool {
        self.0 == 1
    }

    pub fn callable(
        signature: crate::pcg::ids::CallableEntrySignatureId,
    ) -> Result<Self, LayoutError> {
        let raw = signature.as_u32();
        if raw > Self::ID_MASK {
            return Err(LayoutError::TooManyCallableSignatures);
        }
        Ok(Self(Self::CALLABLE_TAG | raw))
    }

    pub fn callable_signature(self) -> Option<crate::pcg::ids::CallableEntrySignatureId> {
        (self.0 & Self::TAG_MASK == Self::CALLABLE_TAG)
            .then(|| crate::pcg::ids::CallableEntrySignatureId::from_u32(self.0 & Self::ID_MASK))
    }

    pub fn collection(carrier: crate::pcg::ids::CollectionCarrierId) -> Result<Self, LayoutError> {
        let raw = carrier.as_u32();
        if raw > Self::ID_MASK {
            return Err(LayoutError::TooManyCallableSignatures);
        }
        Ok(Self(Self::COLLECTION_TAG | raw))
    }

    pub fn collection_carrier(self) -> Option<crate::pcg::ids::CollectionCarrierId> {
        (self.0 & Self::TAG_MASK == Self::COLLECTION_TAG)
            .then(|| crate::pcg::ids::CollectionCarrierId::from_u32(self.0 & Self::ID_MASK))
    }

    pub fn dictionary(schema: crate::pcg::ids::DictionarySchemaId) -> Result<Self, LayoutError> {
        let raw = schema.as_u32();
        if raw > Self::ID_MASK {
            return Err(LayoutError::TooManyDictionarySchemas);
        }
        Ok(Self(Self::DICTIONARY_TAG | raw))
    }

    pub fn dictionary_schema(self) -> Option<crate::pcg::ids::DictionarySchemaId> {
        (self.0 & Self::TAG_MASK == Self::DICTIONARY_TAG)
            .then(|| crate::pcg::ids::DictionarySchemaId::from_u32(self.0 & Self::ID_MASK))
    }

    pub const fn is_plain(self) -> bool {
        self.0 == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct RepresentationKey {
    pub structure: crate::pcg::ids::StructureId,
    pub kind: RepresentationKind,
}

const _: () = assert!(std::mem::size_of::<RepresentationKind>() == 4);
const _: () = assert!(std::mem::size_of::<RepresentationKey>() == 8);

impl Representation {
    pub fn is_zero_sized(&self) -> bool {
        self.size == 0 && self.components.is_empty()
    }
}

impl RepresentationTable {
    pub fn bootstrap(target_layout: &TargetDataLayout) -> Result<Self, LayoutError> {
        let mut entries = PrimaryMap::new();
        let zero_sized = entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: SmallVec::new(),
            aggregate: None,
            size: 0,
            alignment: 1,
            passing: PassingMode::ZeroSized,
            ownership: OwnershipClass::Trivial,
        });
        let machine_i64 = Self::push_scalar(
            &mut entries,
            LirType::I64,
            OwnershipClass::Trivial,
            target_layout,
        )?;
        let boolean = Self::push_scalar(
            &mut entries,
            LirType::Bool,
            OwnershipClass::Trivial,
            target_layout,
        )?;
        let function_ref = Self::push_scalar(
            &mut entries,
            LirType::FunctionRef,
            OwnershipClass::Trivial,
            target_layout,
        )?;
        let managed_environment = Self::push_scalar(
            &mut entries,
            LirType::EnvironmentRef,
            OwnershipClass::Managed,
            target_layout,
        )?;
        let borrowed_environment = Self::push_scalar(
            &mut entries,
            LirType::EnvironmentRef,
            OwnershipClass::BorrowableReference,
            target_layout,
        )?;
        let static_environment = Self::push_scalar(
            &mut entries,
            LirType::EnvironmentRef,
            OwnershipClass::BorrowableReference,
            target_layout,
        )?;
        let dropping_environment = Self::push_scalar(
            &mut entries,
            LirType::DroppingEnvironmentRef,
            OwnershipClass::BorrowableReference,
            target_layout,
        )?;
        // I8 is materialized lazily after semantic callable identities have
        // been declared. Programs without sums therefore preserve the stable
        // representation numbering used by existing serialized LIR.
        let sum_tag = zero_sized;
        Ok(Self {
            entries,
            builtins: BuiltinRepresentations {
                zero_sized,
                machine_i64,
                sum_tag,
                boolean,
                function_ref,
                managed_environment,
                borrowed_environment,
                static_environment,
                dropping_environment,
            },
            target_layout: target_layout.clone(),
            target_identity: DataLayoutIdentity::for_layout(target_layout),
        })
    }

    pub fn target_layout(&self) -> &TargetDataLayout {
        &self.target_layout
    }

    pub fn target_identity(&self) -> &DataLayoutIdentity {
        &self.target_identity
    }

    /// Validate every representation and publish the same arena through an
    /// immutable typestate wrapper.
    pub fn freeze(self) -> Result<ValidatedRepresentationTable, LayoutError> {
        self.validate_all()?;
        Ok(ValidatedRepresentationTable { table: self })
    }

    fn push_scalar(
        entries: &mut PrimaryMap<RepresentationId, Representation>,
        ty: LirType,
        ownership: OwnershipClass,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        let scalar = target.scalar(&ty)?;
        Ok(entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: smallvec::smallvec![ty],
            aggregate: None,
            size: scalar.size,
            alignment: scalar.alignment,
            passing: PassingMode::Direct,
            ownership,
        }))
    }

    pub fn ensure_sum_tag(
        &mut self,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        self.validate_target(target)?;
        if self
            .entries
            .get(self.builtins.sum_tag)
            .is_some_and(|representation| representation.components.as_slice() == [LirType::I8])
        {
            return Ok(self.builtins.sum_tag);
        }
        let tag = Self::push_scalar(
            &mut self.entries,
            LirType::I8,
            OwnershipClass::Trivial,
            &self.target_layout,
        )?;
        self.builtins.sum_tag = tag;
        Ok(tag)
    }

    pub fn get(&self, id: RepresentationId) -> Option<&Representation> {
        self.entries.get(id)
    }

    /// Returns the classifier-owned byte components for one fixed direct
    /// representation. Callable protocol geometry is reconstructed from the
    /// exact scalar representations used when the callable was classified;
    /// collection planners must not carry a second pointer-pair layout table.
    pub fn direct_memory_components(
        &self,
        id: RepresentationId,
    ) -> Result<Vec<RepresentationMemoryComponent>, LayoutError> {
        self.validate_entry(id)?;
        let representation = self.entries.get(id).ok_or_else(|| {
            LayoutError::InvalidAggregateLayout(format!("missing direct representation {id:?}"))
        })?;
        let invalid = |message: &str| {
            LayoutError::InvalidAggregateLayout(format!("representation {id:?}: {message}"))
        };
        match representation.passing {
            PassingMode::Direct | PassingMode::DirectPair => {}
            PassingMode::Indirect | PassingMode::ZeroSized => {
                return Err(invalid("representation is not fixed direct storage"));
            }
        }

        if let Some(aggregate) = &representation.aggregate {
            return Ok(aggregate.memory.clone());
        }
        if representation.kind.callable_signature().is_some() {
            if representation.components.as_slice()
                != [LirType::FunctionRef, LirType::EnvironmentRef]
                || representation.ownership != OwnershipClass::Managed
            {
                return Err(invalid("callable protocol shape is invalid"));
            }
            let function = &self.entries[self.builtins.function_ref];
            let environment = &self.entries[self.builtins.managed_environment];
            let environment_offset = align_up(function.size, environment.alignment)?;
            let alignment = function.alignment.max(environment.alignment);
            let size = align_up(
                environment_offset
                    .checked_add(environment.size)
                    .ok_or(LayoutError::SizeOverflow)?,
                alignment,
            )?;
            if representation.size != size || representation.alignment != alignment {
                return Err(invalid("callable protocol geometry is inconsistent"));
            }
            return Ok(vec![
                RepresentationMemoryComponent {
                    path: smallvec::smallvec![0],
                    representation: self.builtins.function_ref,
                    ty: LirType::FunctionRef,
                    offset: 0,
                    alignment: function.alignment,
                },
                RepresentationMemoryComponent {
                    path: smallvec::smallvec![1],
                    representation: self.builtins.managed_environment,
                    ty: LirType::EnvironmentRef,
                    offset: environment_offset,
                    alignment: environment.alignment,
                },
            ]);
        }
        if representation.components.len() == 1 {
            return Ok(vec![RepresentationMemoryComponent {
                path: smallvec::smallvec![],
                representation: id,
                ty: representation.components[0],
                offset: 0,
                alignment: representation.alignment,
            }]);
        }
        Err(invalid("direct representation has no material memory map"))
    }

    pub fn is_zero_sized(&self, id: RepresentationId) -> bool {
        self.entries
            .get(id)
            .is_some_and(Representation::is_zero_sized)
    }

    /// Classify only the components that carry lifetime obligations. This is
    /// intentionally independent of callable kind: future plain aggregates
    /// and dictionaries may also contain managed references.
    pub fn ownership_shape(&self, id: RepresentationId) -> OwnershipShape {
        let representation = &self.entries[id];
        if representation.ownership == OwnershipClass::Trivial {
            return OwnershipShape::Trivial;
        }
        if id == self.builtins.static_environment {
            return OwnershipShape::ImmortalOnly;
        }

        let managed_components = representation
            .components
            .iter()
            .enumerate()
            .filter_map(|(index, ty)| {
                matches!(
                    ty,
                    LirType::EnvironmentRef | LirType::DroppingEnvironmentRef
                )
                .then_some(index as u16)
            })
            .collect::<SmallVec<[u16; 4]>>();
        match managed_components.as_slice() {
            [] => OwnershipShape::Trivial,
            [component] => OwnershipShape::SingleManagedComponent {
                component: *component,
            },
            _ => OwnershipShape::Composite { managed_components },
        }
    }

    pub fn callable_representation(
        &self,
        signature: crate::pcg::ids::CallableEntrySignatureId,
    ) -> Option<RepresentationId> {
        self.entries.iter().find_map(|(id, representation)| {
            (representation.kind.callable_signature() == Some(signature)
                && representation.ownership == OwnershipClass::Managed)
                .then_some(id)
        })
    }

    pub fn borrowed_callable_representation(
        &self,
        signature: crate::pcg::ids::CallableEntrySignatureId,
    ) -> Option<RepresentationId> {
        self.entries.iter().find_map(|(id, representation)| {
            (representation.kind.callable_signature() == Some(signature)
                && representation.ownership == OwnershipClass::BorrowableReference)
                .then_some(id)
        })
    }

    pub fn dictionary_representation(
        &self,
        schema: crate::pcg::ids::DictionarySchemaId,
        ownership: OwnershipClass,
    ) -> Option<RepresentationId> {
        self.entries.iter().find_map(|(id, representation)| {
            (representation.kind.dictionary_schema() == Some(schema)
                && representation.ownership == ownership)
                .then_some(id)
        })
    }

    /// Recomputes and verifies the target-specific byte contract for one
    /// internal aggregate. Semantic component paths stay in source order even
    /// when their indivisible physical units are sorted for alignment.
    pub fn validate_aggregate(
        &self,
        id: RepresentationId,
        target: &TargetDataLayout,
    ) -> Result<(), LayoutError> {
        self.validate_target(target)?;
        self.validate_aggregate_bound(id)
    }

    fn validate_aggregate_bound(&self, id: RepresentationId) -> Result<(), LayoutError> {
        let target = &self.target_layout;
        let representation = self.entries.get(id).ok_or_else(|| {
            LayoutError::InvalidAggregateLayout(format!("missing representation {id:?}"))
        })?;
        let Some(aggregate) = &representation.aggregate else {
            return Err(LayoutError::InvalidAggregateLayout(format!(
                "representation {id:?} is not an aggregate"
            )));
        };
        let invalid = |message: &str| {
            LayoutError::InvalidAggregateLayout(format!("representation {id:?}: {message}"))
        };
        if let Some(field_ranges) = &aggregate.logical_field_ranges {
            if field_ranges.len() != aggregate.fields.len() {
                return Err(invalid("logical field/range counts differ"));
            }
            let mut cursor = 0usize;
            for (&field, range) in aggregate.fields.iter().zip(field_ranges) {
                let field = self
                    .entries
                    .get(field)
                    .ok_or_else(|| invalid("logical field representation is missing"))?;
                let end = cursor
                    .checked_add(field.components.len())
                    .ok_or(LayoutError::SizeOverflow)?;
                if range.start != cursor
                    || range.end != end
                    || representation.components.get(range.clone())
                        != Some(field.components.as_slice())
                {
                    return Err(invalid(
                        "logical field range differs from its complete components",
                    ));
                }
                cursor = end;
            }
            if cursor != representation.components.len() {
                return Err(invalid(
                    "logical ranges do not cover the complete aggregate",
                ));
            }
        } else if aggregate.fields.len() != representation.components.len() {
            return Err(invalid("invalid field shape, alignment, or tail padding"));
        }
        if representation.alignment == 0
            || !representation.alignment.is_power_of_two()
            || representation.alignment > target.maximum_aggregate_alignment
            || representation.size % representation.alignment != 0
        {
            return Err(invalid("invalid field shape, alignment, or tail padding"));
        }

        let mut paths = std::collections::HashSet::new();
        let mut ranges = Vec::with_capacity(aggregate.memory.len());
        for component in &aggregate.memory {
            let Some(&field) = component.path.first() else {
                return Err(invalid("empty memory path"));
            };
            if field as usize >= aggregate.fields.len() || !paths.insert(component.path.clone()) {
                return Err(invalid("invalid or duplicate memory path"));
            }
            let scalar = self
                .entries
                .get(component.representation)
                .ok_or_else(|| invalid("missing memory-component representation"))?;
            if scalar.aggregate.is_some()
                || scalar.kind.callable_signature().is_some()
                || scalar.components.as_slice() != [component.ty]
                || component.alignment != scalar.alignment
                || component.offset % component.alignment != 0
            {
                return Err(invalid("non-scalar or misaligned memory component"));
            }
            let end = component
                .offset
                .checked_add(scalar.size)
                .ok_or(LayoutError::SizeOverflow)?;
            if end > representation.size {
                return Err(invalid("memory component exceeds aggregate payload"));
            }
            ranges.push((component.offset, end));
        }
        ranges.sort_unstable();
        if ranges.windows(2).any(|pair| pair[0].1 > pair[1].0) {
            return Err(invalid("memory components overlap"));
        }

        #[derive(Clone, Copy)]
        struct Unit {
            ordinal: u16,
            base: u32,
            size: u32,
            alignment: u32,
        }
        let mut units = Vec::with_capacity(aggregate.fields.len());
        for (field_index, field_representation) in aggregate.fields.iter().copied().enumerate() {
            let field = &self.entries[field_representation];
            let mut components = aggregate
                .memory
                .iter()
                .filter(|component| component.path[0] as usize == field_index)
                .collect::<Vec<_>>();
            components.sort_by_key(|component| component.path.clone());
            if field.is_zero_sized() {
                if !components.is_empty() {
                    return Err(invalid("zero-sized field has physical memory components"));
                }
                continue;
            }
            if components.is_empty() {
                return Err(invalid("material field is absent from the memory map"));
            }
            if field.kind.callable_signature().is_some()
                && !(components.len() == 2
                    && components[0].path.as_slice() == [field_index as u16, 0]
                    && components[1].path.as_slice() == [field_index as u16, 1]
                    && components[0].representation == self.builtins.function_ref
                    && components[1].representation == self.builtins.managed_environment
                    && components[0].offset.checked_add(target.pointer_size)
                        == Some(components[1].offset))
            {
                return Err(invalid(
                    "callable field is not contiguous [FunctionRef, EnvironmentRef]",
                ));
            }
            let base = components
                .iter()
                .map(|component| component.offset)
                .min()
                .expect("material aggregate field has components");
            let mut expected_components = self.storage_memory_components(field_representation)?;
            expected_components.sort_by_key(|component| component.path.clone());
            if expected_components.len() != components.len() {
                return Err(invalid(
                    "field memory map does not contain every physical component",
                ));
            }
            for (expected, actual) in expected_components.iter().zip(&components) {
                let mut expected_path = expected.path.clone();
                expected_path.insert(0, field_index as u16);
                if actual.path != expected_path
                    || actual.representation != expected.representation
                    || actual.ty != expected.ty
                    || actual.alignment != expected.alignment
                    || actual.offset
                        != base
                            .checked_add(expected.offset)
                            .ok_or(LayoutError::SizeOverflow)?
                {
                    return Err(invalid(
                        "field memory map differs from its referenced representation",
                    ));
                }
            }
            if components
                .iter()
                .any(|component| component.offset - base >= field.size)
            {
                return Err(invalid("component lies outside its representation unit"));
            }
            units.push(Unit {
                ordinal: field_index as u16,
                base,
                size: align_up(field.size, field.alignment)?,
                alignment: field.alignment,
            });
        }
        units.sort_by(|left, right| {
            right
                .alignment
                .cmp(&left.alignment)
                .then_with(|| right.size.cmp(&left.size))
                .then_with(|| left.ordinal.cmp(&right.ordinal))
        });
        let mut cursor = 0;
        let mut aggregate_alignment = 1;
        for unit in units {
            cursor = align_up(cursor, unit.alignment)?;
            if cursor != unit.base {
                return Err(invalid("physical units are not canonically sorted"));
            }
            cursor = cursor
                .checked_add(unit.size)
                .ok_or(LayoutError::SizeOverflow)?;
            aggregate_alignment = aggregate_alignment.max(unit.alignment);
        }
        if aggregate_alignment != representation.alignment
            || align_up(cursor, aggregate_alignment)? != representation.size
        {
            return Err(invalid("aggregate tail padding is not canonical"));
        }
        Ok(())
    }

    fn storage_memory_components(
        &self,
        id: RepresentationId,
    ) -> Result<Vec<RepresentationMemoryComponent>, LayoutError> {
        let representation = self.entries.get(id).ok_or_else(|| {
            LayoutError::InvalidAggregateLayout(format!("missing representation {id:?}"))
        })?;
        if representation.is_zero_sized() {
            return Ok(Vec::new());
        }
        if let Some(aggregate) = &representation.aggregate {
            return Ok(aggregate.memory.clone());
        }
        if representation.kind.callable_signature().is_some() {
            let function = &self.entries[self.builtins.function_ref];
            let environment = &self.entries[self.builtins.managed_environment];
            return Ok(vec![
                RepresentationMemoryComponent {
                    path: smallvec::smallvec![0],
                    representation: self.builtins.function_ref,
                    ty: LirType::FunctionRef,
                    offset: 0,
                    alignment: function.alignment,
                },
                RepresentationMemoryComponent {
                    path: smallvec::smallvec![1],
                    representation: self.builtins.managed_environment,
                    ty: LirType::EnvironmentRef,
                    offset: align_up(function.size, environment.alignment)?,
                    alignment: environment.alignment,
                },
            ]);
        }
        if representation.components.len() == 1 {
            return Ok(vec![RepresentationMemoryComponent {
                path: smallvec::smallvec![],
                representation: id,
                ty: representation.components[0],
                offset: 0,
                alignment: representation.alignment,
            }]);
        }
        Err(LayoutError::InvalidAggregateLayout(format!(
            "representation {id:?} has no complete storage memory map"
        )))
    }

    pub fn for_lir_type(&self, ty: LirType) -> RepresentationId {
        match ty {
            LirType::I64 => self.builtins.machine_i64,
            LirType::I8 => self.builtins.sum_tag,
            LirType::Bool => self.builtins.boolean,
            LirType::FunctionRef => self.builtins.function_ref,
            LirType::EnvironmentRef => self.builtins.managed_environment,
            _ => self
                .entries
                .iter()
                .find_map(|(id, representation)| {
                    (representation.components.as_slice() == [ty]).then_some(id)
                })
                .unwrap_or_else(|| panic!("no registered representation for {ty:?}")),
        }
    }

    pub fn push_aggregate(
        &mut self,
        components: SmallVec<[LirType; 4]>,
        component_representations: &[RepresentationId],
        expected_ownership: OwnershipClass,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        self.push_aggregate_with_fields(
            components,
            component_representations,
            None,
            expected_ownership,
            target,
        )
    }

    pub(crate) fn push_p0_logical_aggregate(
        &mut self,
        components: SmallVec<[LirType; 4]>,
        fields: &[RepresentationId],
        expected_ownership: OwnershipClass,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        let mut ranges = SmallVec::new();
        let mut cursor = 0usize;
        for &field in fields {
            let representation =
                self.entries
                    .get(field)
                    .ok_or(LayoutError::InvalidAggregateShape(
                        "logical field representation is missing",
                    ))?;
            let end = cursor
                .checked_add(representation.components.len())
                .ok_or(LayoutError::SizeOverflow)?;
            if components.get(cursor..end) != Some(representation.components.as_slice()) {
                return Err(LayoutError::InvalidAggregateShape(
                    "logical field does not match its complete component range",
                ));
            }
            ranges.push(cursor..end);
            cursor = end;
        }
        if cursor != components.len() {
            return Err(LayoutError::InvalidAggregateShape(
                "logical fields do not cover the aggregate",
            ));
        }
        self.push_aggregate_with_fields(
            components,
            fields,
            Some(ranges),
            expected_ownership,
            target,
        )
    }

    fn push_aggregate_with_fields(
        &mut self,
        components: SmallVec<[LirType; 4]>,
        component_representations: &[RepresentationId],
        logical_field_ranges: Option<SmallVec<[std::ops::Range<usize>; 4]>>,
        expected_ownership: OwnershipClass,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        self.validate_target(target)?;
        let target = &self.target_layout;
        if components.is_empty() && logical_field_ranges.is_none() {
            return Ok(self.builtins.zero_sized);
        }
        if logical_field_ranges.is_none() && components.len() != component_representations.len() {
            return Err(LayoutError::InvalidAggregateShape(
                "logical component and representation counts differ",
            ));
        }

        #[derive(Clone)]
        struct PendingUnit {
            ordinal: u16,
            size: u32,
            alignment: u32,
            components: Vec<RepresentationMemoryComponent>,
        }

        let mut units = Vec::with_capacity(component_representations.len());
        for (ordinal, component) in component_representations.iter().copied().enumerate() {
            let representation =
                self.entries
                    .get(component)
                    .ok_or(LayoutError::InvalidAggregateShape(
                        "component representation is missing",
                    ))?;
            if representation.alignment > target.maximum_aggregate_alignment {
                return Err(LayoutError::InvalidAggregateShape(
                    "component alignment exceeds the target aggregate maximum",
                ));
            }
            let ordinal = u16::try_from(ordinal)
                .map_err(|_| LayoutError::InvalidAggregateShape("too many aggregate fields"))?;
            let memory = if representation.is_zero_sized() && logical_field_ranges.is_some() {
                Vec::new()
            } else if representation.kind.callable_signature().is_some() {
                let function = target.scalar(&LirType::FunctionRef)?;
                let environment = target.scalar(&LirType::EnvironmentRef)?;
                let environment_offset = align_up(function.size, environment.alignment)?;
                vec![
                    RepresentationMemoryComponent {
                        path: smallvec::smallvec![ordinal, 0],
                        representation: self.builtins.function_ref,
                        ty: LirType::FunctionRef,
                        offset: 0,
                        alignment: function.alignment,
                    },
                    RepresentationMemoryComponent {
                        path: smallvec::smallvec![ordinal, 1],
                        representation: self.builtins.managed_environment,
                        ty: LirType::EnvironmentRef,
                        offset: environment_offset,
                        alignment: environment.alignment,
                    },
                ]
            } else if let Some(aggregate) = &representation.aggregate {
                aggregate
                    .memory
                    .iter()
                    .cloned()
                    .map(|mut field| {
                        field.path.insert(0, ordinal);
                        field
                    })
                    .collect()
            } else {
                vec![RepresentationMemoryComponent {
                    path: smallvec::smallvec![ordinal],
                    representation: component,
                    ty: if logical_field_ranges.is_some() {
                        *representation.components.first().ok_or(
                            LayoutError::InvalidAggregateShape(
                                "material logical field has no scalar component",
                            ),
                        )?
                    } else {
                        components[ordinal as usize]
                    },
                    offset: 0,
                    alignment: representation.alignment,
                }]
            };
            units.push(PendingUnit {
                ordinal,
                size: align_up(representation.size, representation.alignment)?,
                alignment: representation.alignment,
                components: memory,
            });
        }
        units.sort_by(|left, right| {
            right
                .alignment
                .cmp(&left.alignment)
                .then_with(|| right.size.cmp(&left.size))
                .then_with(|| left.ordinal.cmp(&right.ordinal))
        });
        let mut size = 0u32;
        let mut alignment = 1u32;
        let mut memory = Vec::new();
        for unit in units {
            size = align_up(size, unit.alignment)?;
            let base = size;
            for mut component in unit.components {
                component.offset = base
                    .checked_add(component.offset)
                    .ok_or(LayoutError::SizeOverflow)?;
                memory.push(component);
            }
            size = base
                .checked_add(unit.size)
                .ok_or(LayoutError::SizeOverflow)?;
            alignment = alignment.max(unit.alignment);
        }
        size = align_up(size, alignment)?;
        memory.sort_by_key(|component| component.path.clone());
        let ownership = self.derive_aggregate_ownership(component_representations)?;
        if ownership != expected_ownership {
            return Err(LayoutError::InvalidAggregateShape(
                "caller-supplied aggregate ownership differs from field-derived ownership",
            ));
        }
        let physical_component_count = component_representations
            .iter()
            .try_fold(0usize, |count, component| {
                self.entries
                    .get(*component)
                    .and_then(|representation| count.checked_add(representation.components.len()))
            })
            .ok_or(LayoutError::SizeOverflow)?;
        let id = self.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components,
            aggregate: Some(AggregateRepresentation {
                fields: component_representations.iter().copied().collect(),
                logical_field_ranges,
                memory,
            }),
            size,
            alignment,
            passing: passing_mode_for_physical_arity(physical_component_count),
            ownership,
        });
        self.validate_aggregate_bound(id)?;
        Ok(id)
    }

    pub fn push_callable(
        &mut self,
        entry_signature: crate::pcg::ids::CallableEntrySignatureId,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        self.validate_target(target)?;
        let target = &self.target_layout;
        let function = target.scalar(&LirType::FunctionRef)?;
        let environment = target.scalar(&LirType::EnvironmentRef)?;
        let environment_offset = align_up(function.size, environment.alignment)?;
        let alignment = function.alignment.max(environment.alignment);
        let size = align_up(
            environment_offset
                .checked_add(environment.size)
                .ok_or(LayoutError::SizeOverflow)?,
            alignment,
        )?;
        Ok(self.entries.push(Representation {
            kind: RepresentationKind::callable(entry_signature)?,
            components: smallvec::smallvec![LirType::FunctionRef, LirType::EnvironmentRef],
            aggregate: None,
            size,
            alignment,
            passing: PassingMode::DirectPair,
            ownership: OwnershipClass::Managed,
        }))
    }

    pub fn push_borrowed_callable(
        &mut self,
        entry_signature: crate::pcg::ids::CallableEntrySignatureId,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        self.validate_target(target)?;
        if let Some(existing) = self.borrowed_callable_representation(entry_signature) {
            return Ok(existing);
        }
        let target = &self.target_layout;
        let function = target.scalar(&LirType::FunctionRef)?;
        let environment = target.scalar(&LirType::EnvironmentRef)?;
        let environment_offset = align_up(function.size, environment.alignment)?;
        let alignment = function.alignment.max(environment.alignment);
        let size = align_up(
            environment_offset
                .checked_add(environment.size)
                .ok_or(LayoutError::SizeOverflow)?,
            alignment,
        )?;
        Ok(self.entries.push(Representation {
            kind: RepresentationKind::callable(entry_signature)?,
            components: smallvec::smallvec![LirType::FunctionRef, LirType::EnvironmentRef],
            aggregate: None,
            size,
            alignment,
            passing: PassingMode::DirectPair,
            ownership: OwnershipClass::BorrowableReference,
        }))
    }

    pub fn push_dictionary(
        &mut self,
        schema: crate::pcg::ids::DictionarySchemaId,
        ownership: OwnershipClass,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        self.validate_target(target)?;
        if let Some(existing) = self.dictionary_representation(schema, ownership) {
            return Ok(existing);
        }
        let scalar = self.target_layout.scalar(&LirType::EnvironmentRef)?;
        Ok(self.entries.push(Representation {
            kind: RepresentationKind::dictionary(schema)?,
            components: smallvec::smallvec![LirType::EnvironmentRef],
            aggregate: None,
            size: scalar.size,
            alignment: scalar.alignment,
            passing: PassingMode::Direct,
            ownership,
        }))
    }

    fn derive_aggregate_ownership(
        &self,
        components: &[RepresentationId],
    ) -> Result<OwnershipClass, LayoutError> {
        let mut ownership = OwnershipClass::Trivial;
        for component in components {
            let component =
                self.entries
                    .get(*component)
                    .ok_or(LayoutError::InvalidAggregateShape(
                        "component representation is missing",
                    ))?;
            ownership = match (ownership, component.ownership) {
                (_, OwnershipClass::Managed) => OwnershipClass::Managed,
                (OwnershipClass::Trivial, OwnershipClass::BorrowableReference) => {
                    OwnershipClass::BorrowableReference
                }
                (current, _) => current,
            };
        }
        Ok(ownership)
    }

    fn validate_target(&self, target: &TargetDataLayout) -> Result<(), LayoutError> {
        let supplied = DataLayoutIdentity::for_layout(target);
        if supplied != self.target_identity {
            return Err(LayoutError::CorruptTargetIdentity);
        }
        Ok(())
    }

    fn validate_all(&self) -> Result<(), LayoutError> {
        if self.target_identity != DataLayoutIdentity::for_layout(&self.target_layout) {
            return Err(LayoutError::CorruptTargetIdentity);
        }
        self.validate_builtins()?;
        self.validate_aggregate_graph_is_acyclic()?;
        for (id, _) in self.entries.iter() {
            self.validate_entry(id)?;
        }
        Ok(())
    }

    fn validate_builtins(&self) -> Result<(), LayoutError> {
        let expected = [
            (
                self.builtins.machine_i64,
                LirType::I64,
                OwnershipClass::Trivial,
            ),
            (
                self.builtins.boolean,
                LirType::Bool,
                OwnershipClass::Trivial,
            ),
            (
                self.builtins.function_ref,
                LirType::FunctionRef,
                OwnershipClass::Trivial,
            ),
            (
                self.builtins.managed_environment,
                LirType::EnvironmentRef,
                OwnershipClass::Managed,
            ),
            (
                self.builtins.borrowed_environment,
                LirType::EnvironmentRef,
                OwnershipClass::BorrowableReference,
            ),
            (
                self.builtins.static_environment,
                LirType::EnvironmentRef,
                OwnershipClass::BorrowableReference,
            ),
            (
                self.builtins.dropping_environment,
                LirType::DroppingEnvironmentRef,
                OwnershipClass::BorrowableReference,
            ),
        ];
        let zero = self.entries.get(self.builtins.zero_sized).ok_or_else(|| {
            LayoutError::InvalidAggregateLayout("missing zero-sized builtin".into())
        })?;
        if !zero.is_zero_sized()
            || zero.kind != RepresentationKind::PLAIN
            || zero.ownership != OwnershipClass::Trivial
        {
            return Err(LayoutError::InvalidAggregateLayout(
                "zero-sized builtin is malformed".into(),
            ));
        }
        for (id, ty, ownership) in expected {
            let representation = self.entries.get(id).ok_or_else(|| {
                LayoutError::InvalidAggregateLayout(format!("missing builtin {ty:?}"))
            })?;
            if representation.kind != RepresentationKind::PLAIN
                || representation.components.as_slice() != [ty]
                || representation.aggregate.is_some()
                || representation.passing != PassingMode::Direct
                || representation.ownership != ownership
            {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "builtin {ty:?} is malformed"
                )));
            }
        }
        if self.builtins.sum_tag != self.builtins.zero_sized {
            let tag = self.entries.get(self.builtins.sum_tag).ok_or_else(|| {
                LayoutError::InvalidAggregateLayout("missing sum-tag builtin".into())
            })?;
            if tag.kind != RepresentationKind::PLAIN
                || tag.components.as_slice() != [LirType::I8]
                || tag.aggregate.is_some()
                || tag.passing != PassingMode::Direct
                || tag.ownership != OwnershipClass::Trivial
            {
                return Err(LayoutError::InvalidAggregateLayout(
                    "sum-tag builtin is malformed".into(),
                ));
            }
        }
        Ok(())
    }

    fn validate_aggregate_graph_is_acyclic(&self) -> Result<(), LayoutError> {
        // Depth first on an explicit stack, in the recursive form's order: a
        // representation is checked and marked on entry, each field is checked
        // for presence and then entered left to right, and a representation is
        // finished only after its fields.
        fn visit(
            table: &RepresentationTable,
            id: RepresentationId,
            state: &mut [u8],
        ) -> Result<(), LayoutError> {
            let mut stack = Vec::new();
            enter(table, id, state, &mut stack)?;
            while let Some(&(id, next)) = stack.last() {
                let fields: &[RepresentationId] = match &table.entries[id].aggregate {
                    Some(aggregate) => aggregate.fields.as_slice(),
                    None => &[],
                };
                let Some(&field) = fields.get(next) else {
                    state[id.index()] = 2;
                    stack.pop();
                    continue;
                };
                stack.last_mut().expect("current representation").1 += 1;
                if table.entries.get(field).is_none() {
                    return Err(LayoutError::InvalidAggregateLayout(format!(
                        "aggregate {id:?} references missing field {field:?}"
                    )));
                }
                enter(table, field, state, &mut stack)?;
            }
            Ok(())
        }
        fn enter(
            table: &RepresentationTable,
            id: RepresentationId,
            state: &mut [u8],
            stack: &mut Vec<(RepresentationId, usize)>,
        ) -> Result<(), LayoutError> {
            match state[id.index()] {
                1 => {
                    return Err(LayoutError::InvalidAggregateLayout(format!(
                        "aggregate representation cycle includes {id:?}"
                    )));
                }
                2 => return Ok(()),
                _ => {}
            }
            state[id.index()] = 1;
            table.entries.get(id).ok_or_else(|| {
                LayoutError::InvalidAggregateLayout(format!("missing representation {id:?}"))
            })?;
            stack.push((id, 0));
            Ok(())
        }

        let mut state = vec![0; self.entries.len()];
        for (id, _) in self.entries.iter() {
            visit(self, id, &mut state)?;
        }
        Ok(())
    }

    fn validate_entry(&self, id: RepresentationId) -> Result<(), LayoutError> {
        let representation = self.entries.get(id).ok_or_else(|| {
            LayoutError::InvalidAggregateLayout(format!("missing representation {id:?}"))
        })?;
        if representation.alignment == 0
            || !representation.alignment.is_power_of_two()
            || representation.alignment > self.target_layout.maximum_aggregate_alignment
            || representation.size % representation.alignment != 0
        {
            return Err(LayoutError::InvalidAggregateLayout(format!(
                "representation {id:?}: invalid size or alignment"
            )));
        }
        if representation.is_zero_sized() {
            if representation.passing != PassingMode::ZeroSized
                || representation.ownership != OwnershipClass::Trivial
            {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: malformed zero-sized representation"
                )));
            }
            if let Some(aggregate) = &representation.aggregate {
                if representation.kind != RepresentationKind::PLAIN
                    || aggregate.logical_field_ranges.is_none()
                {
                    return Err(LayoutError::InvalidAggregateLayout(
                        "zero-sized aggregate has no checked logical schema".into(),
                    ));
                }
                return self.validate_aggregate_bound(id);
            }
            return Ok(());
        }
        if representation.kind.is_p0_i64_sequence() {
            let scalar = self.target_layout.scalar(&LirType::EnvironmentRef)?;
            if representation.components.as_slice() != [LirType::EnvironmentRef]
                || representation.aggregate.is_some()
                || representation.passing != PassingMode::Direct
                || !matches!(
                    representation.ownership,
                    OwnershipClass::Managed | OwnershipClass::BorrowableReference
                )
                || representation.size != scalar.size
                || representation.alignment != scalar.alignment
            {
                return Err(LayoutError::InvalidAggregateLayout(
                    "malformed nominal P0-S1 sequence".into(),
                ));
            }
            return Ok(());
        }
        if representation.kind.callable_signature().is_some() {
            if representation.components.as_slice()
                != [LirType::FunctionRef, LirType::EnvironmentRef]
                || representation.aggregate.is_some()
                || representation.passing != PassingMode::DirectPair
                || !matches!(
                    representation.ownership,
                    OwnershipClass::Managed | OwnershipClass::BorrowableReference
                )
            {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: malformed callable representation"
                )));
            }
            let function = self.target_layout.scalar(&LirType::FunctionRef)?;
            let environment = self.target_layout.scalar(&LirType::EnvironmentRef)?;
            let environment_offset = align_up(function.size, environment.alignment)?;
            let alignment = function.alignment.max(environment.alignment);
            let size = align_up(
                environment_offset
                    .checked_add(environment.size)
                    .ok_or(LayoutError::SizeOverflow)?,
                alignment,
            )?;
            if representation.size != size || representation.alignment != alignment {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: callable geometry differs from target"
                )));
            }
            return Ok(());
        }
        if representation.kind.dictionary_schema().is_some() {
            let scalar = self.target_layout.scalar(&LirType::EnvironmentRef)?;
            if representation.components.as_slice() != [LirType::EnvironmentRef]
                || representation.aggregate.is_some()
                || representation.passing != PassingMode::Direct
                || representation.size != scalar.size
                || representation.alignment != scalar.alignment
            {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: malformed dictionary representation"
                )));
            }
            return Ok(());
        }
        if representation.aggregate.is_some() {
            self.validate_aggregate_bound(id)?;
            let aggregate = representation.aggregate.as_ref().expect("checked above");
            if representation.ownership
                != self.derive_aggregate_ownership(aggregate.fields.as_slice())?
            {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: aggregate ownership was not derived from fields"
                )));
            }
            let flattened = aggregate.fields.iter().try_fold(0usize, |count, field| {
                self.entries
                    .get(*field)
                    .and_then(|field| count.checked_add(field.components.len()))
            });
            let expected =
                passing_mode_for_physical_arity(flattened.ok_or(LayoutError::SizeOverflow)?);
            if representation.passing != expected {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: passing mode differs from flattened physical arity"
                )));
            }
            return Ok(());
        }
        if representation.components.len() == 1 {
            let scalar = self.target_layout.scalar(&representation.components[0])?;
            if representation.size != scalar.size
                || representation.alignment != scalar.alignment
                || representation.passing != PassingMode::Direct
            {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: scalar geometry differs from target"
                )));
            }
        } else if representation.components.is_empty() {
            return Err(LayoutError::InvalidAggregateLayout(format!(
                "representation {id:?}: nonzero representation has no components"
            )));
        } else {
            let expected = passing_mode_for_physical_arity(representation.components.len());
            if representation.passing != expected {
                return Err(LayoutError::InvalidAggregateLayout(format!(
                    "representation {id:?}: passing mode differs from physical component arity"
                )));
            }
        }
        Ok(())
    }
}

pub enum ConstantData {
    Integer(i64),
    String(String),
}

#[cfg(test)]
mod cp008_stage8a_tests;

#[cfg(test)]
mod callable_representation_tests {
    use super::*;
    use crate::pcg::ids::{CallableEntrySignatureId, DictionarySchemaId};

    #[test]
    fn physically_equal_dictionary_schemas_have_distinct_compact_representations() {
        let target = TargetDataLayout::bootstrap_64();
        let mut table = RepresentationTable::bootstrap(&target).unwrap();
        let first_schema = DictionarySchemaId::from_u32(0);
        let second_schema = DictionarySchemaId::from_u32(1);
        let first = table
            .push_dictionary(first_schema, OwnershipClass::Managed, &target)
            .unwrap();
        let first_again = table
            .push_dictionary(first_schema, OwnershipClass::Managed, &target)
            .unwrap();
        let second = table
            .push_dictionary(second_schema, OwnershipClass::Managed, &target)
            .unwrap();

        assert_eq!(first, first_again);
        assert_ne!(first, second);
        assert_eq!(
            table.entries[first].components,
            table.entries[second].components
        );
        assert_eq!(table.entries[first].size, table.entries[second].size);
        assert_eq!(
            table.entries[first].kind.dictionary_schema(),
            Some(first_schema)
        );
        assert_eq!(
            table.entries[second].kind.dictionary_schema(),
            Some(second_schema)
        );
        assert_eq!(std::mem::size_of::<RepresentationKind>(), 4);
        assert_eq!(std::mem::size_of::<RepresentationKey>(), 8);
    }

    #[test]
    fn physically_equal_callable_protocols_have_distinct_representations() {
        let target = TargetDataLayout::bootstrap_64();
        let mut table = RepresentationTable::bootstrap(&target).unwrap();
        let first = table
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let second = table
            .push_callable(CallableEntrySignatureId::from_u32(1), &target)
            .unwrap();

        assert_ne!(first, second);
        assert_eq!(
            table.entries[first].components,
            table.entries[second].components
        );
        assert_eq!(table.entries[first].size, table.entries[second].size);
        assert_eq!(std::mem::size_of::<RepresentationKind>(), 4);
        assert_eq!(std::mem::size_of::<RepresentationKey>(), 8);
    }

    #[test]
    fn borrowed_callable_preserves_protocol_geometry_without_ownership_aliasing() {
        let target = TargetDataLayout::bootstrap_64();
        let mut table = RepresentationTable::bootstrap(&target).unwrap();
        let signature = CallableEntrySignatureId::from_u32(7);
        let managed = table.push_callable(signature, &target).unwrap();
        let borrowed = table.push_borrowed_callable(signature, &target).unwrap();

        assert_ne!(managed, borrowed);
        assert_eq!(table.callable_representation(signature), Some(managed));
        assert_eq!(
            table.borrowed_callable_representation(signature),
            Some(borrowed)
        );
        assert_eq!(table.entries[managed].kind, table.entries[borrowed].kind);
        assert_eq!(
            table.entries[managed].components,
            table.entries[borrowed].components
        );
        assert_eq!(table.entries[managed].size, table.entries[borrowed].size);
        assert_eq!(
            table.entries[managed].alignment,
            table.entries[borrowed].alignment
        );
        assert_eq!(
            table.entries[managed].passing,
            table.entries[borrowed].passing
        );
        assert_eq!(table.entries[managed].ownership, OwnershipClass::Managed);
        assert_eq!(
            table.entries[borrowed].ownership,
            OwnershipClass::BorrowableReference
        );
    }

    #[test]
    fn callable_products_preserve_field_identity_and_flat_memory_paths() {
        let target = TargetDataLayout::bootstrap_64();
        let mut table = RepresentationTable::bootstrap(&target).unwrap();
        let callable = table
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let product = table
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::I64],
                &[callable, table.builtins.machine_i64],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        let representation = &table.entries[product];
        let aggregate = representation.aggregate.as_ref().unwrap();
        assert_eq!(
            aggregate.fields.as_slice(),
            [callable, table.builtins.machine_i64]
        );
        assert_eq!(representation.size, 24);
        assert_eq!(representation.alignment, 8);
        assert_eq!(representation.passing, PassingMode::Indirect);
        assert_eq!(
            aggregate
                .memory
                .iter()
                .map(|component| (component.path.clone(), component.ty, component.offset))
                .collect::<Vec<_>>(),
            [
                (smallvec::smallvec![0, 0], LirType::FunctionRef, 0),
                (smallvec::smallvec![0, 1], LirType::EnvironmentRef, 8),
                (smallvec::smallvec![1], LirType::I64, 16),
            ]
        );
    }

    #[test]
    fn small_scalar_before_callable_is_physically_sorted_without_changing_paths() {
        let target = TargetDataLayout::bootstrap_64();
        let mut table = RepresentationTable::bootstrap(&target).unwrap();
        let i8_layout = target.scalar(&LirType::I8).unwrap();
        let i8_representation = table.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: smallvec::smallvec![LirType::I8],
            aggregate: None,
            size: i8_layout.size,
            alignment: i8_layout.alignment,
            passing: PassingMode::Direct,
            ownership: OwnershipClass::Trivial,
        });
        let callable = table
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let product = table
            .push_aggregate(
                smallvec::smallvec![LirType::I8, LirType::EnvironmentRef],
                &[i8_representation, callable],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        let aggregate = table.entries[product].aggregate.as_ref().unwrap();
        assert_eq!(
            aggregate
                .memory
                .iter()
                .map(|component| (component.path.clone(), component.offset))
                .collect::<Vec<_>>(),
            [
                (smallvec::smallvec![0], 16),
                (smallvec::smallvec![1, 0], 0),
                (smallvec::smallvec![1, 1], 8),
            ]
        );
        assert_eq!(table.entries[product].size, 24);
    }

    #[test]
    fn product_fields_keep_distinct_callable_protocols() {
        let target = TargetDataLayout::bootstrap_64();
        let mut table = RepresentationTable::bootstrap(&target).unwrap();
        let first = table
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let second = table
            .push_callable(CallableEntrySignatureId::from_u32(1), &target)
            .unwrap();
        let product = table
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
                &[first, second],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        assert_eq!(
            table.entries[product]
                .aggregate
                .as_ref()
                .unwrap()
                .fields
                .as_slice(),
            [first, second]
        );
        assert_eq!(table.entries[product].size, 32);
        assert_eq!(table.entries[product].passing, PassingMode::Indirect);
    }

    #[test]
    fn freezing_preserves_every_representation_id_and_builtin() {
        let target = TargetDataLayout::bootstrap_64();
        let mut builder = RepresentationTableBuilder::bootstrap(&target).unwrap();
        let callable = builder
            .push_callable(CallableEntrySignatureId::from_u32(7), &target)
            .unwrap();
        let pair = builder
            .push_aggregate(
                smallvec::smallvec![LirType::I64, LirType::I64],
                &[builder.builtins.machine_i64, builder.builtins.machine_i64],
                OwnershipClass::Trivial,
                &target,
            )
            .unwrap();
        let ids_before = builder.entries.iter().map(|(id, _)| id).collect::<Vec<_>>();
        let builtins_before = builder.builtins;

        let frozen = builder.freeze().unwrap();
        let ids_after = frozen.entries.iter().map(|(id, _)| id).collect::<Vec<_>>();

        assert_eq!(ids_before, ids_after);
        assert_eq!(builtins_before.zero_sized, frozen.builtins.zero_sized);
        assert_eq!(builtins_before.machine_i64, frozen.builtins.machine_i64);
        assert_eq!(frozen.entries[callable].passing, PassingMode::DirectPair);
        assert_eq!(frozen.entries[pair].passing, PassingMode::DirectPair);
    }

    #[test]
    fn target_bound_builder_rejects_mixed_target_append() {
        let target = TargetDataLayout::bootstrap_64();
        let mut other = target.clone();
        other.boolean.alignment = 2;
        let mut builder = RepresentationTableBuilder::bootstrap(&target).unwrap();

        assert_eq!(
            builder.push_callable(CallableEntrySignatureId::from_u32(0), &other),
            Err(LayoutError::CorruptTargetIdentity)
        );
    }

    #[test]
    fn aggregate_ownership_is_derived_and_mismatches_fail_before_insertion() {
        let target = TargetDataLayout::bootstrap_64();
        let mut builder = RepresentationTableBuilder::bootstrap(&target).unwrap();
        let callable = builder
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let count_before = builder.entries.len();

        assert_eq!(
            builder.push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef],
                &[callable],
                OwnershipClass::Trivial,
                &target,
            ),
            Err(LayoutError::InvalidAggregateShape(
                "caller-supplied aggregate ownership differs from field-derived ownership"
            ))
        );
        assert_eq!(builder.entries.len(), count_before);

        assert_eq!(
            builder.push_aggregate(
                smallvec::smallvec![LirType::I64],
                &[builder.builtins.machine_i64],
                OwnershipClass::Managed,
                &target,
            ),
            Err(LayoutError::InvalidAggregateShape(
                "caller-supplied aggregate ownership differs from field-derived ownership"
            ))
        );
        assert_eq!(builder.entries.len(), count_before);
    }

    #[test]
    fn passing_mode_uses_flattened_physical_ssa_arity() {
        let target = TargetDataLayout::bootstrap_64();
        let mut builder = RepresentationTableBuilder::bootstrap(&target).unwrap();
        let callable = builder
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let single_i64 = builder
            .push_aggregate(
                smallvec::smallvec![LirType::I64],
                &[builder.builtins.machine_i64],
                OwnershipClass::Trivial,
                &target,
            )
            .unwrap();
        let i64_pair = builder
            .push_aggregate(
                smallvec::smallvec![LirType::I64, LirType::I64],
                &[builder.builtins.machine_i64, builder.builtins.machine_i64],
                OwnershipClass::Trivial,
                &target,
            )
            .unwrap();
        let callable_field = builder
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef],
                &[callable],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        let callable_and_i64 = builder
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::I64],
                &[callable, builder.builtins.machine_i64],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        let callable_pair = builder
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
                &[callable, callable],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();

        assert_eq!(builder.entries[single_i64].passing, PassingMode::Direct);
        assert_eq!(builder.entries[i64_pair].passing, PassingMode::DirectPair);
        assert_eq!(
            builder.entries[callable_field].passing,
            PassingMode::DirectPair
        );
        assert_eq!(
            builder.entries[callable_and_i64].passing,
            PassingMode::Indirect
        );
        assert_eq!(
            builder.entries[callable_pair].passing,
            PassingMode::Indirect
        );
    }

    #[test]
    fn invalid_builder_cannot_publish_a_validated_table() {
        let target = TargetDataLayout::bootstrap_64();
        let mut builder = RepresentationTableBuilder::bootstrap(&target).unwrap();
        builder.entries[builder.builtins.machine_i64].size = 4;

        assert!(builder.freeze().is_err());
    }

    #[test]
    fn freeze_rejects_incomplete_memory_maps_and_aggregate_cycles() {
        let target = TargetDataLayout::bootstrap_64();
        let mut incomplete = RepresentationTableBuilder::bootstrap(&target).unwrap();
        let pair = incomplete
            .push_aggregate(
                smallvec::smallvec![LirType::I64, LirType::I64],
                &[
                    incomplete.builtins.machine_i64,
                    incomplete.builtins.machine_i64,
                ],
                OwnershipClass::Trivial,
                &target,
            )
            .unwrap();
        incomplete.entries[pair]
            .aggregate
            .as_mut()
            .unwrap()
            .memory
            .pop();
        assert!(incomplete.freeze().is_err());

        let mut cyclic = RepresentationTableBuilder::bootstrap(&target).unwrap();
        let aggregate = cyclic
            .push_aggregate(
                smallvec::smallvec![LirType::I64],
                &[cyclic.builtins.machine_i64],
                OwnershipClass::Trivial,
                &target,
            )
            .unwrap();
        cyclic.entries[aggregate].aggregate.as_mut().unwrap().fields[0] = aggregate;
        assert!(cyclic.freeze().is_err());
    }
}

/// Select only the semantic identity recorded in result-group metadata.
/// The callable contract is authoritative when present; a non-callable body
/// can use its published output. This does not select or rewrite flat returns.
pub(crate) fn sum_group_result_root(
    signatures: &crate::pcg::callable_signature::CallableSignatureTable,
    definition: crate::pcg::ids::DefId,
) -> Result<
    Option<crate::pcg::ids::SemanticObjectId>,
    crate::pcg::callable_signature::CallableSignatureError,
> {
    if let Some(protocol) = signatures.by_definition.get(definition).copied().flatten() {
        return Ok(Some(signatures.semantic(protocol)?.codomain));
    }
    Ok(signatures
        .outputs_by_definition
        .get(definition)
        .copied()
        .flatten())
}

/// Reconstruct descriptors from semantic identity and classifier-owned layouts.
/// The supplied slots are observed, never rewritten, and grant no ownership.
pub(crate) fn sum_group_descriptors<'a>(
    root: crate::pcg::ids::SemanticObjectId,
    boundary: crate::lir::types::SumGroupBoundary,
    start: usize,
    slots: &[(LirType, RepresentationId)],
    signatures: &crate::pcg::callable_signature::CallableSignatureTable,
    representations: &RepresentationTable,
    layout_for: impl Fn(
        crate::pcg::ids::SemanticObjectId,
    )
        -> Option<&'a crate::compiler::representation_classifier::MaterializedSumLayout>,
) -> Result<Vec<crate::lir::types::SumGroupDescriptor>, LayoutError> {
    use crate::lir::types::{
        SumGroupDescriptor, SumGroupLogicalComponent, SumGroupPhysicalComponent,
    };
    use crate::pcg::callable_signature::SemanticObject;
    use crate::pcg::ids::SemanticObjectId;
    use std::collections::{HashMap, HashSet};

    fn invalid(message: &str) -> LayoutError {
        LayoutError::InvalidAggregateLayout(format!("P1SumGroupDescriptor: {message}"))
    }
    fn width(
        root: SemanticObjectId,
        signatures: &crate::pcg::callable_signature::CallableSignatureTable,
        cache: &mut HashMap<SemanticObjectId, usize>,
        active: &mut HashSet<SemanticObjectId>,
    ) -> Result<usize, LayoutError> {
        let mut events = vec![(root, false)];
        while let Some((object, expanded)) = events.pop() {
            if cache.contains_key(&object) {
                continue;
            }
            let value = signatures
                .objects
                .get(object)
                .ok_or_else(|| invalid("missing semantic boundary"))?;
            if !expanded {
                if !active.insert(object) {
                    return Err(invalid("cyclic semantic boundary"));
                }
                events.push((object, true));
                if let SemanticObject::Product(fields) | SemanticObject::Sum(fields) = value {
                    events.extend(fields.iter().rev().map(|field| (*field, false)));
                }
            } else {
                let count = match value {
                    SemanticObject::Unit => 0,
                    SemanticObject::I64 | SemanticObject::Bool | SemanticObject::Callable(_) => 1,
                    SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                        let mut count = usize::from(matches!(value, SemanticObject::Sum(_)));
                        for field in fields {
                            count = count
                                .checked_add(
                                    *cache
                                        .get(field)
                                        .ok_or_else(|| invalid("cyclic semantic boundary"))?,
                                )
                                .ok_or(LayoutError::SizeOverflow)?;
                        }
                        count
                    }
                };
                active.remove(&object);
                cache.insert(object, count);
            }
        }
        Ok(cache[&root])
    }

    fn variant_types(
        root: SemanticObjectId,
        signatures: &crate::pcg::callable_signature::CallableSignatureTable,
        widths: &HashMap<SemanticObjectId, usize>,
    ) -> Result<Vec<(LirType, Option<crate::pcg::ids::CallableEntrySignatureId>)>, LayoutError>
    {
        let mut pending = vec![root];
        let mut result = Vec::new();
        while let Some(object) = pending.pop() {
            if widths[&object] == 0 {
                continue;
            }
            match signatures
                .objects
                .get(object)
                .ok_or_else(|| invalid("missing semantic variant"))?
            {
                SemanticObject::Unit => {}
                SemanticObject::I64 => result.push((LirType::I64, None)),
                SemanticObject::Bool => result.push((LirType::Bool, None)),
                SemanticObject::Callable(protocol) => {
                    result.push((LirType::EnvironmentRef, Some(*protocol)))
                }
                SemanticObject::Product(fields) => pending.extend(fields.iter().rev().copied()),
                SemanticObject::Sum(_) => {
                    return Err(invalid("P1UnsupportedNestedMaterializedSum"));
                }
            }
        }
        Ok(result)
    }

    let mut widths = HashMap::new();
    let total_width = width(root, signatures, &mut widths, &mut HashSet::new())?;
    if !widths
        .keys()
        .any(|object| matches!(signatures.objects[*object], SemanticObject::Sum(_)))
    {
        return Ok(Vec::new());
    }
    // Refuse a malformed boundary before expanding semantic occurrences. A
    // small DAG can describe an exponentially wider product than its ABI.
    if start
        .checked_add(total_width)
        .ok_or(LayoutError::SizeOverflow)?
        != slots.len()
    {
        return Err(invalid("group boundary has missing or extra logical lanes"));
    }
    let mut pending = vec![(root, Vec::<usize>::new(), start)];
    let mut groups = Vec::new();
    while let Some((object, path, position)) = pending.pop() {
        // Unit-only DAGs have no slots or groups; do not unfold their paths.
        if widths[&object] == 0 {
            continue;
        }
        match &signatures.objects[object] {
            SemanticObject::Product(fields) => {
                let mut offset = position;
                let mut children = Vec::new();
                for (ordinal, field) in fields.iter().enumerate() {
                    let mut child_path = path.clone();
                    child_path.push(ordinal);
                    children.push((*field, child_path, offset));
                    offset = offset
                        .checked_add(widths[field])
                        .ok_or(LayoutError::SizeOverflow)?;
                }
                pending.extend(children.into_iter().rev());
            }
            SemanticObject::Sum(variants) => {
                let layout =
                    layout_for(object).ok_or_else(|| invalid("missing exact sum layout"))?;
                layout.validate(&representations.entries, &representations.target_layout)?;
                if layout.tag.representation != representations.builtins.sum_tag {
                    return Err(invalid(
                        "sum tag is not the classifier's exact tag representation",
                    ));
                }
                let end = position
                    .checked_add(widths[&object])
                    .ok_or(LayoutError::SizeOverflow)?;
                let lane_slots = slots
                    .get(position..end)
                    .ok_or_else(|| invalid("partial group"))?;
                let carrier = &representations.entries[layout.representation];
                if lane_slots.len() != carrier.components.len() {
                    return Err(invalid("semantic and layout group widths differ"));
                }
                if variants.len() != layout.variant_regions.len()
                    || layout.tag.left != 0
                    || layout.tag.right != 1
                {
                    return Err(invalid(
                        "variant arity or tag values differ from classifier convention",
                    ));
                }
                for (variant, region) in variants.iter().zip(&layout.variant_regions) {
                    let expected = variant_types(*variant, signatures, &widths)?;
                    let actual = lane_slots
                        .get(region.component_range.clone())
                        .ok_or_else(|| invalid("invalid variant range"))?;
                    if expected.len() != actual.len() {
                        return Err(invalid("semantic variant width differs"));
                    }
                    for ((ty, protocol), (actual_ty, representation)) in expected.iter().zip(actual)
                    {
                        let metadata = representations
                            .get(*representation)
                            .ok_or_else(|| invalid("missing logical representation"))?;
                        if ty != actual_ty || metadata.kind.callable_signature() != *protocol {
                            return Err(invalid(
                                "semantic variant type or callable protocol differs",
                            ));
                        }
                    }
                }
                let mut logical = Vec::new();
                let mut physical = Vec::new();
                let tag_memory = RepresentationMemoryComponent {
                    path: SmallVec::new(),
                    representation: layout.tag.representation,
                    ty: layout.tag.ty,
                    offset: layout.tag.offset,
                    alignment: representations.entries[layout.tag.representation].alignment,
                };
                let mut lane_memory = vec![vec![tag_memory]];
                let mut lane_representations = vec![layout.tag.representation];
                for region in &layout.variant_regions {
                    let metadata = &representations.entries[region.representation];
                    let components = if let Some(aggregate) = &metadata.aggregate {
                        aggregate.fields.to_vec()
                    } else if metadata.is_zero_sized() {
                        Vec::new()
                    } else {
                        vec![region.representation]
                    };
                    if components.len() != region.component_range.len() {
                        return Err(invalid("P1UnsupportedNestedMaterializedSum"));
                    }
                    let mut expected_managed = Vec::new();
                    for (index, representation) in components.iter().enumerate() {
                        if representations.entries[*representation].ownership
                            == OwnershipClass::Managed
                        {
                            expected_managed.push(u16::try_from(index).map_err(|_| {
                                invalid("managed index exceeds layout representation")
                            })?);
                        }
                    }
                    if expected_managed.as_slice() != region.owned_components.as_ref() {
                        return Err(invalid("incomplete variant managed set"));
                    }
                    let mut memory = region.memory.clone();
                    memory.sort_by_key(|field| field.path.clone());
                    let mut fields = memory.into_iter();
                    for representation in components {
                        let mut component_memory = Vec::new();
                        for ty in &representations.entries[representation].components {
                            let field = fields
                                .next()
                                .ok_or_else(|| invalid("missing physical field"))?;
                            let scalar = representations
                                .get(field.representation)
                                .ok_or_else(|| invalid("missing physical field representation"))?;
                            if scalar.components.as_slice() != [field.ty]
                                || scalar.aggregate.is_some()
                                || !scalar.kind.is_plain()
                            {
                                return Err(invalid(
                                    "physical field representation differs from its type",
                                ));
                            }
                            if representations.entries[representation]
                                .kind
                                .callable_signature()
                                .is_some()
                                && field.representation
                                    != match field.ty {
                                        LirType::FunctionRef => {
                                            representations.builtins.function_ref
                                        }
                                        LirType::EnvironmentRef => {
                                            representations.builtins.managed_environment
                                        }
                                        _ => {
                                            return Err(invalid(
                                                "invalid physical callable component",
                                            ));
                                        }
                                    }
                            {
                                return Err(invalid(
                                    "physical callable field is not the classifier's exact scalar",
                                ));
                            }
                            if field.ty != *ty {
                                return Err(invalid("physical field type or order differs"));
                            }
                            component_memory.push(field);
                        }
                        lane_memory.push(component_memory);
                        lane_representations.push(representation);
                    }
                    if fields.next().is_some() {
                        return Err(invalid("extra physical field"));
                    }
                }
                if lane_memory.len() != lane_slots.len() {
                    return Err(invalid("incomplete logical component map"));
                }
                for (relative, ((ty, representation), memory)) in
                    lane_slots.iter().zip(lane_memory).enumerate()
                {
                    let storage = &representations.entries[lane_representations[relative]];
                    let actual = representations
                        .get(*representation)
                        .ok_or_else(|| invalid("missing logical lane representation"))?;
                    let exact_borrowed_view = *ty == LirType::EnvironmentRef
                        && actual.ownership == OwnershipClass::BorrowableReference
                        && storage.ownership == OwnershipClass::Managed
                        && storage.kind.callable_signature().is_some()
                        && storage.kind.callable_signature() == actual.kind.callable_signature()
                        && storage.components == actual.components
                        && storage.size == actual.size
                        && storage.alignment == actual.alignment;
                    if *ty != carrier.components[relative]
                        || (*representation != lane_representations[relative]
                            && !exact_borrowed_view)
                    {
                        return Err(invalid("logical lane does not match the exact layout"));
                    }
                    let physical_start = physical.len();
                    for (subcomponent, memory) in memory.into_iter().enumerate() {
                        physical.push(SumGroupPhysicalComponent {
                            logical_position: position + relative,
                            subcomponent,
                            memory,
                        });
                    }
                    logical.push(SumGroupLogicalComponent {
                        position: position + relative,
                        ty: *ty,
                        representation: *representation,
                        physical_range: physical_start..physical.len(),
                    });
                }
                groups.push(SumGroupDescriptor {
                    version: SumGroupDescriptor::VERSION,
                    boundary,
                    semantic_root: root,
                    semantic_sum: object,
                    path: path.into_boxed_slice(),
                    tag_position: position,
                    logical_range: position..end,
                    logical,
                    physical,
                    layout: layout.clone(),
                });
            }
            _ => {}
        }
    }
    Ok(groups)
}

impl LirModule {
    pub(crate) fn validate_sum_group_signature(
        &self,
        abi: &AbiSignature,
        roots: Option<(
            crate::pcg::ids::SemanticObjectId,
            crate::pcg::ids::SemanticObjectId,
        )>,
    ) -> Result<(), LayoutError> {
        self.validate_sum_group_roots(abi, roots.map(|r| r.0), roots.map(|r| r.1))
    }

    pub(crate) fn validate_sum_group_roots(
        &self,
        abi: &AbiSignature,
        domain: Option<crate::pcg::ids::SemanticObjectId>,
        codomain: Option<crate::pcg::ids::SemanticObjectId>,
    ) -> Result<(), LayoutError> {
        use crate::lir::types::{AbiParameterRole, SumGroupBoundary};
        if abi.sum_groups.is_empty() {
            let mut pending = domain.into_iter().chain(codomain).collect::<Vec<_>>();
            let mut visited = std::collections::HashSet::new();
            let mut contains_sum = false;
            while let Some(object) = pending.pop() {
                if !visited.insert(object) {
                    continue;
                }
                match self.callable_signatures.objects.get(object) {
                    Some(crate::pcg::callable_signature::SemanticObject::Sum(_)) => {
                        contains_sum = true;
                        break;
                    }
                    Some(crate::pcg::callable_signature::SemanticObject::Product(fields)) => {
                        pending.extend(fields.iter().copied())
                    }
                    _ => {}
                }
            }
            // This pass adds no new diagnostic for an ABI without sums. Existing
            // non-sum protocol and ownership guards keep their first sites.
            if !contains_sum {
                return Ok(());
            }
        }
        self.representations
            .validate_target(self.target_data_layout())?;
        let mut expected = Vec::new();
        if domain.is_some() || codomain.is_some() {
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
                let Some(root) = root else {
                    continue;
                };
                expected.extend(sum_group_descriptors(
                    root,
                    boundary,
                    offset,
                    slots,
                    &self.callable_signatures,
                    &self.representations,
                    |object| {
                        self.sum_layout_by_semantic
                            .get(object)
                            .copied()
                            .flatten()
                            .and_then(|id| self.materialized_sum_layouts.get(id))
                    },
                )?);
            }
        }
        if abi.sum_groups != expected {
            return Err(LayoutError::InvalidAggregateLayout(
                "P1SumGroupDescriptor: incomplete, overlapping, stale, or foreign signature group"
                    .into(),
            ));
        }
        Ok(())
    }
}
