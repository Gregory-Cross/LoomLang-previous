use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::{LayoutError, SelectedTarget, TargetDataLayout, align_up};
use crate::lir::function::LirFunction;
use crate::lir::ids::{
    AbiSignatureId, ClosureLayoutId, ConstantId, LirFunctionId, MaterializedSumLayoutId,
};
use crate::lir::types::{AbiSignature, LirType};
use cranelift_entity::PrimaryMap;
use smallvec::SmallVec;

pub struct LirModule {
    pub selected_target: SelectedTarget,
    pub closure_planning: crate::compiler::closure_plan::ClosurePlanning,
    pub binder_representations: crate::compiler::closure_plan::BinderRepresentationTable,
    pub hidden_environment_effects:
        crate::compiler::hidden_environment_effect::HiddenEnvironmentEffects,
    pub ownership_planning: crate::compiler::ownership::OwnershipPlanning,
    pub representations: RepresentationTable,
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
        let representations = RepresentationTable::bootstrap(selected_target.layout())
            .expect("the built-in target data layout must be valid");
        Self {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RepresentationKind(u32);

impl RepresentationKind {
    const CALLABLE_TAG: u32 = 1 << 31;
    const COLLECTION_TAG: u32 = 1 << 30;
    const TAG_MASK: u32 = Self::CALLABLE_TAG | Self::COLLECTION_TAG;
    const ID_MASK: u32 = !Self::TAG_MASK;

    pub const PLAIN: Self = Self(0);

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
    pub fn bootstrap(target: &TargetDataLayout) -> Result<Self, LayoutError> {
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
        let machine_i64 =
            Self::push_scalar(&mut entries, LirType::I64, OwnershipClass::Trivial, target)?;
        let boolean =
            Self::push_scalar(&mut entries, LirType::Bool, OwnershipClass::Trivial, target)?;
        let function_ref = Self::push_scalar(
            &mut entries,
            LirType::FunctionRef,
            OwnershipClass::Trivial,
            target,
        )?;
        let managed_environment = Self::push_scalar(
            &mut entries,
            LirType::EnvironmentRef,
            OwnershipClass::Managed,
            target,
        )?;
        let borrowed_environment = Self::push_scalar(
            &mut entries,
            LirType::EnvironmentRef,
            OwnershipClass::BorrowableReference,
            target,
        )?;
        let static_environment = Self::push_scalar(
            &mut entries,
            LirType::EnvironmentRef,
            OwnershipClass::BorrowableReference,
            target,
        )?;
        let dropping_environment = Self::push_scalar(
            &mut entries,
            LirType::DroppingEnvironmentRef,
            OwnershipClass::BorrowableReference,
            target,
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
        })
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
            target,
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
            (representation.kind.callable_signature() == Some(signature)).then_some(id)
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
        if aggregate.fields.len() != representation.components.len()
            || representation.alignment == 0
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
        ownership: OwnershipClass,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
        if components.is_empty() {
            return Ok(self.builtins.zero_sized);
        }
        if components.len() != component_representations.len() {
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
            let memory = if representation.kind.callable_signature().is_some() {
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
                    ty: components[ordinal as usize],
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
        let id = self.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components,
            aggregate: Some(AggregateRepresentation {
                fields: component_representations.iter().copied().collect(),
                memory,
            }),
            size,
            alignment,
            passing: if component_representations.len() == 2 {
                PassingMode::DirectPair
            } else if component_representations.len() == 1 {
                PassingMode::Direct
            } else {
                PassingMode::Indirect
            },
            ownership,
        });
        self.validate_aggregate(id, target)?;
        Ok(id)
    }

    pub fn push_callable(
        &mut self,
        entry_signature: crate::pcg::ids::CallableEntrySignatureId,
        target: &TargetDataLayout,
    ) -> Result<RepresentationId, LayoutError> {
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
}

pub enum ConstantData {
    Integer(i64),
    String(String),
}

#[cfg(test)]
mod callable_representation_tests {
    use super::*;
    use crate::pcg::ids::CallableEntrySignatureId;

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
    }
}
