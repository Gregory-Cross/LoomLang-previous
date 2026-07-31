use crate::compiler::evidence::{
    AlgebraicModel, EvidenceError, EvidenceRegistry, ResolvedOperation,
};
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::target_layout::{
    LayoutError, TargetDataLayout, TargetLayoutFingerprint, align_up, fingerprint_layout,
};
use crate::lir::ids::{
    DictionaryCleanupPlanId, LirFunctionId, StackDictionarySlot, StaticDictionaryId,
};
use crate::lir::module::{Representation, RepresentationTable};
use crate::lir::types::{BorrowSource, LirType, ParameterOwnership};
use crate::pcg::dictionary::{DictionarySchema, DictionarySchemaTable};
use crate::pcg::ids::{
    CallableEntrySignatureId, DefId, DictionarySchemaId, EvidenceId, ModelId, StructureId,
};
use crate::pcg::primitive::PrimitiveId;
use cranelift_entity::PrimaryMap;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryMemoryGuarantee {
    ImmortalReadonly,
    FunctionLifetimeReadonly,
    LocallyImmutable,
    Ordinary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DictionaryLoadPolicy {
    pub trusted: bool,
    pub readonly: bool,
    pub can_move: bool,
}

impl DictionaryLoadPolicy {
    /// Implements `impl:DICT-READONLY-VALIDATOR`.
    /// Requirements: `DICT-READONLY-001`.
    pub const fn is_valid(self) -> bool {
        (!self.readonly || self.trusted) && (!self.can_move || self.readonly)
    }
}

impl DictionaryMemoryGuarantee {
    /// Implements `impl:DICT-READONLY-POLICY`.
    /// Requirements: `DICT-READONLY-001`.
    pub const fn load_policy(self) -> DictionaryLoadPolicy {
        match self {
            Self::ImmortalReadonly | Self::FunctionLifetimeReadonly => DictionaryLoadPolicy {
                trusted: true,
                readonly: true,
                // Movement remains a separate proof. Readonly alone does not
                // promise or force LICM.
                can_move: false,
            },
            Self::LocallyImmutable => DictionaryLoadPolicy {
                trusted: true,
                readonly: false,
                can_move: false,
            },
            Self::Ordinary => DictionaryLoadPolicy {
                trusted: false,
                readonly: false,
                can_move: false,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryStorage {
    ImmortalStatic,
    StackCandidate,
    RcHeap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DictionaryMethodEnvironmentOwnership {
    Immortal,
    Borrowed,
    Owned,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionarySiteStoragePlan {
    pub schema: DictionarySchemaId,
    pub storage: DictionaryStorage,
    pub memory_guarantee: DictionaryMemoryGuarantee,
    pub method_environments: Box<[DictionaryMethodEnvironmentOwnership]>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DictionaryDescriptorKey {
    pub schema: DictionarySchemaId,
    pub owned_method_environments: Box<[u16]>,
    pub owned_value_fields: Box<[u16]>,
}

impl DictionarySiteStoragePlan {
    pub fn descriptor_key(&self) -> Option<DictionaryDescriptorKey> {
        (self.storage == DictionaryStorage::RcHeap).then(|| DictionaryDescriptorKey {
            schema: self.schema,
            owned_method_environments: self
                .method_environments
                .iter()
                .enumerate()
                .filter_map(|(index, ownership)| {
                    (*ownership == DictionaryMethodEnvironmentOwnership::Owned)
                        .then(|| u16::try_from(index).expect("dictionary method index exceeds u16"))
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            // Runtime value-field ownership is introduced independently of
            // method environments. Keeping it in descriptor identity now
            // prevents schema-only descriptor reuse when those fields arrive.
            owned_value_fields: Box::new([]),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackDictionaryState {
    Raw,
    Published,
    Destroyed,
    Ended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DictionaryCleanupAction {
    ReleaseOwnedMethodEnvironment {
        method: u16,
        offset: u32,
        representation: RepresentationId,
    },
    ReleaseOwnedValueField {
        field: u16,
        offset: u32,
        representation: RepresentationId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackDictionaryCleanupPlan {
    pub schema: DictionarySchemaId,
    pub actions: Box<[DictionaryCleanupAction]>,
}

#[derive(Debug, Clone, Default)]
pub struct StackDictionaryCleanupPlanTable {
    pub entries: PrimaryMap<DictionaryCleanupPlanId, StackDictionaryCleanupPlan>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackDictionarySlotLayout {
    pub schema: DictionarySchemaId,
    pub size: u32,
    pub alignment: u32,
    pub cleanup: DictionaryCleanupPlanId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackDictionaryCapability {
    pub slot: StackDictionarySlot,
    pub schema: DictionarySchemaId,
    pub state: StackDictionaryState,
}

impl StackDictionaryCleanupPlan {
    /// Implements `impl:DICT-STACK-CLEANUP-PLAN`.
    /// Requirements: `DICT-STACK-CLEANUP-001`, `DICT-DROP-001`.
    pub fn derive(
        layout: &DictionaryLayout,
        site: &DictionarySiteStoragePlan,
        managed_environment_representation: RepresentationId,
    ) -> Result<Self, DictionaryError> {
        if site.schema != layout.schema {
            return Err(DictionaryError::SiteSchemaMismatch {
                site: site.schema,
                layout: layout.schema,
            });
        }
        if site.method_environments.len() != layout.methods.len() {
            return Err(DictionaryError::MethodOwnershipCount {
                expected: layout.methods.len(),
                actual: site.method_environments.len(),
            });
        }
        let actions = layout
            .methods
            .iter()
            .zip(site.method_environments.iter())
            .filter_map(|(method, ownership)| {
                (*ownership == DictionaryMethodEnvironmentOwnership::Owned).then_some(
                    DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                        method: method.logical_ordinal,
                        offset: method.environment_offset,
                        representation: managed_environment_representation,
                    },
                )
            })
            // Destruction is the reverse of deterministic initialization.
            .rev()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let plan = Self {
            schema: layout.schema,
            actions,
        };
        plan.validate(layout, site)?;
        Ok(plan)
    }

    /// Implements `impl:DICT-STACK-CLEANUP-VALIDATOR`.
    /// Requirements: `DICT-STACK-CLEANUP-001`.
    pub fn validate(
        &self,
        layout: &DictionaryLayout,
        site: &DictionarySiteStoragePlan,
    ) -> Result<(), DictionaryError> {
        if self.schema != layout.schema || site.schema != layout.schema {
            return Err(DictionaryError::SiteSchemaMismatch {
                site: site.schema,
                layout: layout.schema,
            });
        }
        if site.method_environments.len() != layout.methods.len() {
            return Err(DictionaryError::MethodOwnershipCount {
                expected: layout.methods.len(),
                actual: site.method_environments.len(),
            });
        }
        let expected = layout
            .methods
            .iter()
            .zip(site.method_environments.iter())
            .filter(|(_, ownership)| **ownership == DictionaryMethodEnvironmentOwnership::Owned)
            .rev();
        if self.actions.len() != expected.clone().count()
            || self
                .actions
                .iter()
                .zip(expected)
                .any(|(action, (method, _))| {
                    !matches!(
                        action,
                        DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                            method: ordinal,
                            offset,
                            ..
                        } if *ordinal == method.logical_ordinal
                            && *offset == method.environment_offset
                    )
                })
        {
            return Err(DictionaryError::MethodOwnershipCount {
                expected: site
                    .method_environments
                    .iter()
                    .filter(|ownership| **ownership == DictionaryMethodEnvironmentOwnership::Owned)
                    .count(),
                actual: self.actions.len(),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryMethodMapping {
    pub theory_operation: u16,
    pub logical_ordinal: u16,
    pub unit_ordinal: u16,
    pub callable_representation: RepresentationId,
    pub unit_offset: u32,
    pub function_offset: u32,
    pub environment_offset: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryValueMapping {
    pub theory_operation: u16,
    pub logical_ordinal: u16,
    pub unit_ordinal: u16,
    pub representation: RepresentationId,
    pub unit_offset: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryLayout {
    pub schema: DictionarySchemaId,
    pub methods: Box<[DictionaryMethodMapping]>,
    pub values: Box<[DictionaryValueMapping]>,
    pub size: u32,
    pub alignment: u32,
    pub target: TargetLayoutFingerprint,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DictionaryError {
    #[error(transparent)]
    Evidence(#[from] EvidenceError),
    #[error(transparent)]
    Layout(#[from] LayoutError),
    #[error("dictionary schema {0:?} is not registered")]
    UnknownSchema(DictionarySchemaId),
    #[error("dictionary field maps unknown theory operation {operation}")]
    UnknownTheoryOperation { operation: u16 },
    #[error("dictionary maps theory operation {operation} more than once")]
    DuplicateTheoryOperation { operation: u16 },
    #[error("dictionary has no field for theory operation {operation}")]
    MissingTheoryOperation { operation: u16 },
    #[error("dictionary method {operation} has no callable representation")]
    MissingCallableRepresentation { operation: u16 },
    #[error("dictionary method {operation} is not an exact callable pair")]
    InvalidCallableRepresentation { operation: u16 },
    #[error("dictionary value {operation} has no physical representation")]
    MissingValueRepresentation { operation: u16 },
    #[error("dictionary site has {actual} method ownership entries; schema requires {expected}")]
    MethodOwnershipCount { expected: usize, actual: usize },
    #[error("model {model:?} does not match dictionary schema {schema:?}")]
    ModelSchemaMismatch {
        model: ModelId,
        schema: DictionarySchemaId,
    },
    #[error("dictionary method refers to unavailable function definition {0:?}")]
    MissingFunction(DefId),
    #[error("intrinsic dictionary thunk has an unsupported ABI or primitive {0:?}")]
    UnsupportedIntrinsicThunk(PrimitiveId),
    #[error("static dictionary method requires an unsupported immortal environment")]
    UnsupportedStaticMethodEnvironment,
    #[error("dictionary thunk target does not match the active compilation target")]
    TargetMismatch,
    #[error("dictionary site schema {site:?} does not match layout schema {layout:?}")]
    SiteSchemaMismatch {
        site: DictionarySchemaId,
        layout: DictionarySchemaId,
    },
}

pub struct DictionarySchemaBuilder;

impl DictionarySchemaBuilder {
    pub fn validate(
        schema: &DictionarySchema,
        registry: &EvidenceRegistry,
    ) -> Result<(), DictionaryError> {
        let theory = registry.theory(schema.theory)?;
        let mut mapped = HashSet::new();
        for operation in schema
            .methods
            .iter()
            .map(|field| field.theory_operation)
            .chain(schema.values.iter().map(|field| field.theory_operation))
        {
            if usize::from(operation) >= theory.operations.len() {
                return Err(DictionaryError::UnknownTheoryOperation { operation });
            }
            if !mapped.insert(operation) {
                return Err(DictionaryError::DuplicateTheoryOperation { operation });
            }
        }
        for operation in 0..theory.operations.len() {
            let operation =
                u16::try_from(operation).map_err(|_| DictionaryError::UnknownTheoryOperation {
                    operation: u16::MAX,
                })?;
            if !mapped.contains(&operation) {
                return Err(DictionaryError::MissingTheoryOperation { operation });
            }
        }
        Ok(())
    }

    pub fn derive_layout(
        schema_id: DictionarySchemaId,
        schemas: &DictionarySchemaTable,
        registry: &EvidenceRegistry,
        representations: &RepresentationTable,
        callable_representations: &HashMap<CallableEntrySignatureId, RepresentationId>,
        value_representations: &HashMap<StructureId, RepresentationId>,
        target: &TargetDataLayout,
    ) -> Result<DictionaryLayout, DictionaryError> {
        let schema = schemas
            .entries
            .get(schema_id)
            .ok_or(DictionaryError::UnknownSchema(schema_id))?;
        Self::validate(schema, registry)?;

        enum FieldKind {
            Method {
                operation: u16,
                callable: RepresentationId,
                function_relative: u32,
                environment_relative: u32,
            },
            Value {
                operation: u16,
                representation: RepresentationId,
            },
        }
        struct Unit {
            logical_ordinal: u16,
            alignment: u32,
            stored_size: u32,
            kind: FieldKind,
        }

        let mut units = Vec::new();
        for method in &schema.methods {
            let callable = *callable_representations
                .get(&method.callable_signature)
                .ok_or(DictionaryError::MissingCallableRepresentation {
                    operation: method.theory_operation,
                })?;
            let representation = &representations.entries[callable];
            let (function_relative, environment_relative) =
                callable_component_offsets(representation, target).ok_or(
                    DictionaryError::InvalidCallableRepresentation {
                        operation: method.theory_operation,
                    },
                )?;
            units.push(Unit {
                logical_ordinal: method.logical_ordinal,
                alignment: representation.alignment,
                stored_size: align_up(representation.size, representation.alignment)?,
                kind: FieldKind::Method {
                    operation: method.theory_operation,
                    callable,
                    function_relative,
                    environment_relative,
                },
            });
        }
        for value in &schema.values {
            let representation = *value_representations.get(&value.structure).ok_or(
                DictionaryError::MissingValueRepresentation {
                    operation: value.theory_operation,
                },
            )?;
            let physical = &representations.entries[representation];
            units.push(Unit {
                logical_ordinal: value.logical_ordinal,
                alignment: physical.alignment,
                stored_size: align_up(physical.size, physical.alignment)?,
                kind: FieldKind::Value {
                    operation: value.theory_operation,
                    representation,
                },
            });
        }
        units.sort_by(|left, right| {
            right
                .alignment
                .cmp(&left.alignment)
                .then_with(|| right.stored_size.cmp(&left.stored_size))
                .then_with(|| left.logical_ordinal.cmp(&right.logical_ordinal))
        });

        let mut offset = 0_u32;
        let mut schema_alignment = 1_u32;
        let mut methods = Vec::new();
        let mut values = Vec::new();
        for (unit_ordinal, unit) in units.into_iter().enumerate() {
            offset = align_up(offset, unit.alignment)?;
            schema_alignment = schema_alignment.max(unit.alignment);
            match unit.kind {
                FieldKind::Method {
                    operation,
                    callable,
                    function_relative,
                    environment_relative,
                } => methods.push(DictionaryMethodMapping {
                    theory_operation: operation,
                    logical_ordinal: unit.logical_ordinal,
                    unit_ordinal: u16::try_from(unit_ordinal)
                        .expect("dictionary layout exceeds u16 units"),
                    callable_representation: callable,
                    unit_offset: offset,
                    function_offset: offset + function_relative,
                    environment_offset: offset + environment_relative,
                }),
                FieldKind::Value {
                    operation,
                    representation,
                } => values.push(DictionaryValueMapping {
                    theory_operation: operation,
                    logical_ordinal: unit.logical_ordinal,
                    unit_ordinal: u16::try_from(unit_ordinal)
                        .expect("dictionary layout exceeds u16 units"),
                    representation,
                    unit_offset: offset,
                }),
            }
            offset = offset
                .checked_add(unit.stored_size)
                .ok_or(LayoutError::SizeOverflow)?;
        }
        methods.sort_by_key(|method| method.logical_ordinal);
        values.sort_by_key(|value| value.logical_ordinal);
        Ok(DictionaryLayout {
            schema: schema_id,
            methods: methods.into_boxed_slice(),
            values: values.into_boxed_slice(),
            size: align_up(offset, schema_alignment)?,
            alignment: schema_alignment,
            target: fingerprint_layout(target),
        })
    }
}

fn callable_component_offsets(
    representation: &Representation,
    target: &TargetDataLayout,
) -> Option<(u32, u32)> {
    if representation.kind.callable_signature().is_none()
        || representation.components.as_slice() != [LirType::FunctionRef, LirType::EnvironmentRef]
    {
        return None;
    }
    let function = target.scalar(&LirType::FunctionRef).ok()?;
    let environment = target.scalar(&LirType::EnvironmentRef).ok()?;
    let environment_offset = align_up(function.size, environment.alignment).ok()?;
    Some((0, environment_offset))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IntrinsicDictionaryThunkKey {
    pub primitive: PrimitiveId,
    pub callable_signature: CallableEntrySignatureId,
    pub target: TargetLayoutFingerprint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticMethodCode {
    ExistingFunction(DefId),
    IntrinsicThunk(IntrinsicDictionaryThunkKey),
}

/// Compiler plan for the actual runtime EnvironmentRef component. This is
/// intentionally not an OwnershipAtomId: atoms never cross into object bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticMethodEnvironment {
    CanonicalEmpty,
    ImmortalDefinitionEnvironment { initializer: DefId },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticDictionaryMethod {
    pub theory_operation: u16,
    pub code: StaticMethodCode,
    pub environment: StaticMethodEnvironment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImmortalStaticDictionaryPlan {
    pub schema: DictionarySchemaId,
    pub model: ModelId,
    pub evidence: EvidenceId,
    pub methods: Box<[StaticDictionaryMethod]>,
    pub values_i64: Box<[(u16, i64)]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaterializedStaticDictionaryMethod {
    pub theory_operation: u16,
    pub function: LirFunctionId,
    pub function_offset: u32,
    pub environment_offset: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaterializedStaticDictionary {
    pub layout: DictionarySchemaId,
    pub methods: Box<[MaterializedStaticDictionaryMethod]>,
    pub values_i64: Box<[(u32, i64)]>,
    pub size: u32,
    pub alignment: u32,
}

#[derive(Debug, Clone, Default)]
pub struct StaticDictionaryTable {
    pub entries: PrimaryMap<StaticDictionaryId, MaterializedStaticDictionary>,
}

#[derive(Debug, Default)]
pub struct IntrinsicDictionaryThunkTable {
    pub functions: HashMap<IntrinsicDictionaryThunkKey, LirFunctionId>,
}

pub fn materialize_immortal_static_dictionary(
    module: &mut crate::lir::module::LirModule,
    plan: &ImmortalStaticDictionaryPlan,
    functions_by_definition: &HashMap<DefId, LirFunctionId>,
    thunks: &mut IntrinsicDictionaryThunkTable,
) -> Result<StaticDictionaryId, DictionaryError> {
    let layout = module
        .dictionary_layouts
        .get(plan.schema)
        .cloned()
        .ok_or(DictionaryError::UnknownSchema(plan.schema))?;
    let mut methods = Vec::with_capacity(plan.methods.len());
    for method in &plan.methods {
        if method.environment != StaticMethodEnvironment::CanonicalEmpty {
            return Err(DictionaryError::UnsupportedStaticMethodEnvironment);
        }
        let function = match method.code {
            StaticMethodCode::ExistingFunction(definition) => *functions_by_definition
                .get(&definition)
                .ok_or(DictionaryError::MissingFunction(definition))?,
            StaticMethodCode::IntrinsicThunk(key) => {
                if let Some(function) = thunks.functions.get(&key) {
                    *function
                } else {
                    let function = materialize_intrinsic_thunk(module, key)?;
                    thunks.functions.insert(key, function);
                    function
                }
            }
        };
        let mapping = layout
            .methods
            .iter()
            .find(|mapping| mapping.theory_operation == method.theory_operation)
            .ok_or(DictionaryError::MissingTheoryOperation {
                operation: method.theory_operation,
            })?;
        methods.push(MaterializedStaticDictionaryMethod {
            theory_operation: method.theory_operation,
            function,
            function_offset: mapping.function_offset,
            environment_offset: mapping.environment_offset,
        });
    }
    let mut values_i64 = Vec::with_capacity(plan.values_i64.len());
    for &(operation, value) in &plan.values_i64 {
        let mapping = layout
            .values
            .iter()
            .find(|mapping| mapping.theory_operation == operation)
            .ok_or(DictionaryError::MissingTheoryOperation { operation })?;
        values_i64.push((mapping.unit_offset, value));
    }
    Ok(module
        .static_dictionaries
        .entries
        .push(MaterializedStaticDictionary {
            layout: plan.schema,
            methods: methods.into_boxed_slice(),
            values_i64: values_i64.into_boxed_slice(),
            size: layout.size,
            alignment: layout.alignment,
        }))
}

fn materialize_intrinsic_thunk(
    module: &mut crate::lir::module::LirModule,
    key: IntrinsicDictionaryThunkKey,
) -> Result<LirFunctionId, DictionaryError> {
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::{LirFunction, NativeEnvironmentOrigin, ValueOwnership};
    use crate::lir::inst::{Instruction, IntCondition, Terminator};
    use crate::pcg::arena::SourceAnchor;

    if key.target != module.selected_target.compact_fingerprint() {
        return Err(DictionaryError::TargetMismatch);
    }
    let abi_id = module
        .callable_signatures
        .abi(key.callable_signature)
        .map_err(|_| DictionaryError::UnsupportedIntrinsicThunk(key.primitive))?;
    let abi = module
        .abi_signatures
        .get(abi_id)
        .cloned()
        .ok_or(DictionaryError::UnsupportedIntrinsicThunk(key.primitive))?;
    let provenance = SourceAnchor::default();
    let mut function = LirFunction::new_runtime_shim(
        format!("__dict_thunk_{}", key.primitive.source_name()),
        abi.clone(),
        provenance.clone(),
    );
    {
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder
            .set_entry_block(entry)
            .map_err(|_| DictionaryError::UnsupportedIntrinsicThunk(key.primitive))?;
        let mut parameters = Vec::with_capacity(abi.params.len());
        for (index, parameter) in abi.params.iter().enumerate() {
            let value = builder.append_block_parameter(
                entry,
                parameter.representation,
                parameter.ty,
                provenance.clone(),
            );
            if parameter.ownership == ParameterOwnership::Borrowed {
                builder.set_value_ownership(
                    value,
                    ValueOwnership::Borrowed {
                        source: if index == 0 {
                            BorrowSource::HiddenEnvironment
                        } else {
                            BorrowSource::Parameter(index as u16)
                        },
                    },
                );
            }
            if index == 0 && parameter.ty == LirType::EnvironmentRef {
                builder
                    .set_environment_origin(value, Some(NativeEnvironmentOrigin::ImmortalStatic));
            }
            parameters.push(value);
        }
        let user = parameters.get(1..).unwrap_or_default();
        let result_spec = abi
            .returns
            .first()
            .ok_or(DictionaryError::UnsupportedIntrinsicThunk(key.primitive))?;
        if abi.returns.len() != 1 {
            return Err(DictionaryError::UnsupportedIntrinsicThunk(key.primitive));
        }
        let result = match key.primitive {
            PrimitiveId::I64Add | PrimitiveId::I64Sub | PrimitiveId::I64Mul => {
                let [lhs, rhs] = user else {
                    return Err(DictionaryError::UnsupportedIntrinsicThunk(key.primitive));
                };
                let operation = match key.primitive {
                    PrimitiveId::I64Add => Instruction::IAdd {
                        lhs: *lhs,
                        rhs: *rhs,
                    },
                    PrimitiveId::I64Sub => Instruction::ISub {
                        lhs: *lhs,
                        rhs: *rhs,
                    },
                    PrimitiveId::I64Mul => Instruction::IMul {
                        lhs: *lhs,
                        rhs: *rhs,
                    },
                    _ => unreachable!(),
                };
                builder.append_instruction(
                    entry,
                    operation,
                    &[result_spec.representation],
                    &[result_spec.ty],
                    provenance.clone(),
                )[0]
            }
            PrimitiveId::I64Neg => {
                let [value] = user else {
                    return Err(DictionaryError::UnsupportedIntrinsicThunk(key.primitive));
                };
                let zero = builder.append_instruction(
                    entry,
                    Instruction::IConst { value: 0 },
                    &[result_spec.representation],
                    &[LirType::I64],
                    provenance.clone(),
                )[0];
                builder.append_instruction(
                    entry,
                    Instruction::ISub {
                        lhs: zero,
                        rhs: *value,
                    },
                    &[result_spec.representation],
                    &[result_spec.ty],
                    provenance.clone(),
                )[0]
            }
            PrimitiveId::I64Eq
            | PrimitiveId::I64Ne
            | PrimitiveId::I64Lt
            | PrimitiveId::I64Le
            | PrimitiveId::I64Gt
            | PrimitiveId::I64Ge => {
                let [lhs, rhs] = user else {
                    return Err(DictionaryError::UnsupportedIntrinsicThunk(key.primitive));
                };
                let cond = match key.primitive {
                    PrimitiveId::I64Eq => IntCondition::Eq,
                    PrimitiveId::I64Ne => IntCondition::Ne,
                    PrimitiveId::I64Lt => IntCondition::Lt,
                    PrimitiveId::I64Le => IntCondition::Le,
                    PrimitiveId::I64Gt => IntCondition::Gt,
                    PrimitiveId::I64Ge => IntCondition::Ge,
                    _ => unreachable!(),
                };
                builder.append_instruction(
                    entry,
                    Instruction::ICmp {
                        cond,
                        lhs: *lhs,
                        rhs: *rhs,
                    },
                    &[result_spec.representation],
                    &[result_spec.ty],
                    provenance.clone(),
                )[0]
            }
            _ => return Err(DictionaryError::UnsupportedIntrinsicThunk(key.primitive)),
        };
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .map_err(|_| DictionaryError::UnsupportedIntrinsicThunk(key.primitive))?;
    }
    Ok(module.functions.push(function))
}

impl ImmortalStaticDictionaryPlan {
    pub fn derive(
        schema_id: DictionarySchemaId,
        schemas: &DictionarySchemaTable,
        registry: &EvidenceRegistry,
        model_id: ModelId,
        target: TargetLayoutFingerprint,
    ) -> Result<Self, DictionaryError> {
        let schema = schemas
            .entries
            .get(schema_id)
            .ok_or(DictionaryError::UnknownSchema(schema_id))?;
        DictionarySchemaBuilder::validate(schema, registry)?;
        let model = registry.model(model_id)?;
        validate_model_schema(model_id, model, schema_id, schema)?;
        let method_signatures = schema
            .methods
            .iter()
            .map(|method| (method.theory_operation, method.callable_signature))
            .collect::<HashMap<_, _>>();
        let mut methods = Vec::new();
        let mut values = Vec::new();
        for (index, operation) in model.operations.iter().enumerate() {
            let ordinal =
                u16::try_from(index).map_err(|_| DictionaryError::UnknownTheoryOperation {
                    operation: u16::MAX,
                })?;
            match operation {
                ResolvedOperation::Intrinsic { primitive, .. } => {
                    let callable_signature = *method_signatures.get(&ordinal).ok_or(
                        DictionaryError::MissingCallableRepresentation { operation: ordinal },
                    )?;
                    methods.push(StaticDictionaryMethod {
                        theory_operation: ordinal,
                        code: StaticMethodCode::IntrinsicThunk(IntrinsicDictionaryThunkKey {
                            primitive: *primitive,
                            callable_signature,
                            target,
                        }),
                        environment: StaticMethodEnvironment::CanonicalEmpty,
                    });
                }
                ResolvedOperation::Function { definition, .. } => {
                    methods.push(StaticDictionaryMethod {
                        theory_operation: ordinal,
                        code: StaticMethodCode::ExistingFunction(*definition),
                        environment: StaticMethodEnvironment::CanonicalEmpty,
                    });
                }
                ResolvedOperation::ConstantI64 { value, .. } => values.push((ordinal, *value)),
            }
        }
        Ok(Self {
            schema: schema_id,
            model: model_id,
            evidence: model.evidence,
            methods: methods.into_boxed_slice(),
            values_i64: values.into_boxed_slice(),
        })
    }
}

fn validate_model_schema(
    model_id: ModelId,
    model: &AlgebraicModel,
    schema_id: DictionarySchemaId,
    schema: &DictionarySchema,
) -> Result<(), DictionaryError> {
    if model.theory != schema.theory || model.sort_mapping != schema.sort_mapping {
        return Err(DictionaryError::ModelSchemaMismatch {
            model: model_id,
            schema: schema_id,
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EvidenceDispatchAudit {
    pub intrinsic_operations: usize,
    pub dictionary_bundle_projections: usize,
    pub dictionary_component_loads: usize,
    pub static_calls: usize,
    pub indirect_calls: usize,
    pub static_dictionary_objects: usize,
    pub stack_dictionary_constructions: usize,
    pub heap_dictionary_allocations: usize,
    pub retains: usize,
    pub releases: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::{EvidenceRegistry, register_initial_i64_models};
    use crate::compiler::target_layout::TargetDataLayout;
    use crate::lir::types::{
        AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ParameterOwnership,
        ResultOwnership,
    };
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::dictionary::{
        DictionaryMethodField, DictionarySchema, DictionarySchemaTable, DictionaryValueField,
    };
    use cranelift_entity::EntityRef;

    struct Fixture {
        registry: EvidenceRegistry,
        models: crate::compiler::evidence::InitialI64Models,
        schemas: DictionarySchemaTable,
        equality_schema: DictionarySchemaId,
        monoid_schema: DictionarySchemaId,
        representations: crate::lir::module::ValidatedRepresentationTable,
        callable_representations: HashMap<CallableEntrySignatureId, RepresentationId>,
        value_representations: HashMap<StructureId, RepresentationId>,
        target: TargetDataLayout,
    }

    fn fixture() -> Fixture {
        let unit = StructureId::new(0);
        let pair_i64_i64 = StructureId::new(1);
        let i64_structure = StructureId::new(2);
        let bool_structure = StructureId::new(3);
        let mut registry = EvidenceRegistry::new();
        let models = register_initial_i64_models(
            &mut registry,
            unit,
            pair_i64_i64,
            i64_structure,
            bool_structure,
        )
        .unwrap();
        let equality_callable = CallableEntrySignatureId::new(0);
        let combine_callable = CallableEntrySignatureId::new(1);
        let mut schemas = DictionarySchemaTable::default();
        let equality_schema = schemas.push(DictionarySchema {
            theory: models.equality_theory,
            sort_mapping: Box::new([i64_structure]),
            methods: Box::new([
                DictionaryMethodField {
                    theory_operation: 0,
                    logical_ordinal: 0,
                    callable_signature: equality_callable,
                },
                DictionaryMethodField {
                    theory_operation: 1,
                    logical_ordinal: 1,
                    callable_signature: equality_callable,
                },
            ]),
            values: Box::new([]),
        });
        let monoid_schema = schemas.push(DictionarySchema {
            theory: models.monoid_theory,
            sort_mapping: Box::new([i64_structure]),
            methods: Box::new([DictionaryMethodField {
                theory_operation: 0,
                logical_ordinal: 0,
                callable_signature: combine_callable,
            }]),
            values: Box::new([DictionaryValueField {
                theory_operation: 1,
                logical_ordinal: 1,
                structure: i64_structure,
            }]),
        });
        let target = TargetDataLayout::bootstrap_64();
        let mut representations = RepresentationTable::bootstrap(&target).unwrap();
        let equality_representation = representations
            .push_callable(equality_callable, &target)
            .unwrap();
        let combine_representation = representations
            .push_callable(combine_callable, &target)
            .unwrap();
        Fixture {
            registry,
            models,
            schemas,
            equality_schema,
            monoid_schema,
            callable_representations: HashMap::from([
                (equality_callable, equality_representation),
                (combine_callable, combine_representation),
            ]),
            value_representations: HashMap::from([(
                i64_structure,
                representations.builtins.machine_i64,
            )]),
            representations: representations.freeze().unwrap(),
            target,
        }
    }

    #[test]
    fn dictionary_layout_sorts_units_without_losing_logical_method_identity() {
        let fixture = fixture();
        let layout = DictionarySchemaBuilder::derive_layout(
            fixture.monoid_schema,
            &fixture.schemas,
            &fixture.registry,
            &fixture.representations,
            &fixture.callable_representations,
            &fixture.value_representations,
            &fixture.target,
        )
        .unwrap();
        assert_eq!(layout.alignment, 8);
        assert_eq!(layout.size, 24);
        assert_eq!(layout.methods[0].theory_operation, 0);
        assert_eq!(layout.methods[0].unit_offset, 0);
        assert_eq!(layout.methods[0].function_offset, 0);
        assert_eq!(layout.methods[0].environment_offset, 8);
        assert_eq!(layout.values[0].theory_operation, 1);
        assert_eq!(layout.values[0].unit_offset, 16);
    }

    #[test]
    fn equality_dictionary_keeps_each_callable_unit_contiguous() {
        let fixture = fixture();
        let layout = DictionarySchemaBuilder::derive_layout(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            &fixture.representations,
            &fixture.callable_representations,
            &fixture.value_representations,
            &fixture.target,
        )
        .unwrap();
        assert_eq!(layout.size, 32);
        for method in &layout.methods {
            assert_eq!(method.environment_offset, method.function_offset + 8);
        }
        assert_ne!(
            layout.methods[0].unit_ordinal,
            layout.methods[1].unit_ordinal
        );
    }

    #[test]
    fn descriptor_identity_includes_owned_method_profile() {
        let fixture = fixture();
        let borrowed = DictionarySiteStoragePlan {
            schema: fixture.equality_schema,
            storage: DictionaryStorage::RcHeap,
            memory_guarantee: DictionaryMemoryGuarantee::LocallyImmutable,
            method_environments: Box::new([
                DictionaryMethodEnvironmentOwnership::Borrowed,
                DictionaryMethodEnvironmentOwnership::Borrowed,
            ]),
        };
        let owned = DictionarySiteStoragePlan {
            method_environments: Box::new([
                DictionaryMethodEnvironmentOwnership::Owned,
                DictionaryMethodEnvironmentOwnership::Borrowed,
            ]),
            ..borrowed.clone()
        };
        assert_ne!(borrowed.descriptor_key(), owned.descriptor_key());
        assert_eq!(
            owned
                .descriptor_key()
                .unwrap()
                .owned_method_environments
                .as_ref(),
            [0]
        );
        assert!(
            owned
                .descriptor_key()
                .unwrap()
                .owned_value_fields
                .is_empty()
        );
    }

    #[test]
    fn stack_cleanup_releases_only_owned_method_environments_in_reverse_order() {
        let fixture = fixture();
        let layout = DictionarySchemaBuilder::derive_layout(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            &fixture.representations,
            &fixture.callable_representations,
            &fixture.value_representations,
            &fixture.target,
        )
        .unwrap();
        let site = DictionarySiteStoragePlan {
            schema: fixture.equality_schema,
            storage: DictionaryStorage::StackCandidate,
            memory_guarantee: DictionaryMemoryGuarantee::LocallyImmutable,
            method_environments: Box::new([
                DictionaryMethodEnvironmentOwnership::Owned,
                DictionaryMethodEnvironmentOwnership::Borrowed,
            ]),
        };
        let plan = StackDictionaryCleanupPlan::derive(
            &layout,
            &site,
            fixture.representations.builtins.managed_environment,
        )
        .unwrap();
        assert_eq!(plan.actions.len(), 1);
        assert!(matches!(
            plan.actions[0],
            DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                method: 0,
                offset,
                ..
            } if offset == layout.methods[0].environment_offset
        ));

        let both_owned = DictionarySiteStoragePlan {
            method_environments: Box::new([
                DictionaryMethodEnvironmentOwnership::Owned,
                DictionaryMethodEnvironmentOwnership::Owned,
            ]),
            ..site
        };
        let plan = StackDictionaryCleanupPlan::derive(
            &layout,
            &both_owned,
            fixture.representations.builtins.managed_environment,
        )
        .unwrap();
        assert_eq!(plan.actions.len(), 2);
        assert!(matches!(
            plan.actions.as_ref(),
            [
                DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { method: 1, .. },
                DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { method: 0, .. }
            ]
        ));
    }

    #[test]
    fn stack_cleanup_rejects_schema_and_ownership_profile_mismatches() {
        let fixture = fixture();
        let layout = DictionarySchemaBuilder::derive_layout(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            &fixture.representations,
            &fixture.callable_representations,
            &fixture.value_representations,
            &fixture.target,
        )
        .unwrap();
        let wrong_schema = DictionarySiteStoragePlan {
            schema: fixture.monoid_schema,
            storage: DictionaryStorage::StackCandidate,
            memory_guarantee: DictionaryMemoryGuarantee::LocallyImmutable,
            method_environments: Box::new([
                DictionaryMethodEnvironmentOwnership::Owned,
                DictionaryMethodEnvironmentOwnership::Owned,
            ]),
        };
        assert!(matches!(
            StackDictionaryCleanupPlan::derive(
                &layout,
                &wrong_schema,
                fixture.representations.builtins.managed_environment,
            ),
            Err(DictionaryError::SiteSchemaMismatch { .. })
        ));
        let short = DictionarySiteStoragePlan {
            schema: fixture.equality_schema,
            method_environments: Box::new([DictionaryMethodEnvironmentOwnership::Owned]),
            ..wrong_schema
        };
        assert!(matches!(
            StackDictionaryCleanupPlan::derive(
                &layout,
                &short,
                fixture.representations.builtins.managed_environment,
            ),
            Err(DictionaryError::MethodOwnershipCount { .. })
        ));
    }

    #[test]
    fn owned_dictionary_profile_materializes_exact_native_drop_operations() {
        let fixture = fixture();
        let layout = DictionarySchemaBuilder::derive_layout(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            &fixture.representations,
            &fixture.callable_representations,
            &fixture.value_representations,
            &fixture.target,
        )
        .unwrap();
        let mut module = crate::lir::module::LirModule::new();
        assert_eq!(
            module.dictionary_layouts.push(layout.clone()),
            fixture.equality_schema
        );
        let cleanup = module
            .dictionary_cleanup_plans
            .entries
            .push(StackDictionaryCleanupPlan {
                schema: fixture.equality_schema,
                actions: Box::new([
                    DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                        method: 0,
                        offset: layout.methods[0].environment_offset,
                        representation: module.representations.builtins.managed_environment,
                    },
                    DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                        method: 1,
                        offset: layout.methods[1].environment_offset,
                        representation: module.representations.builtins.managed_environment,
                    },
                ]),
            });
        crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
        let glue = module.dictionary_drop_glue_by_cleanup[cleanup].unwrap();
        let function = &module.functions[glue];
        assert!(matches!(
            function.origin,
            crate::lir::function::FunctionOrigin::DictionaryDropGlue {
                schema,
                cleanup: origin_cleanup,
            } if schema == fixture.equality_schema && origin_cleanup == cleanup
        ));
        let entry = function.entry_block.unwrap();
        assert_eq!(function.blocks[entry].instructions.len(), 4);
        assert_eq!(
            function.blocks[entry]
                .instructions
                .iter()
                .filter(|instruction| matches!(
                    function.instructions[**instruction].operation,
                    crate::lir::inst::Instruction::TakeOwnedDictionaryFieldForDrop { .. }
                ))
                .count(),
            2
        );
        assert_eq!(
            function.blocks[entry]
                .instructions
                .iter()
                .filter(|instruction| matches!(
                    function.instructions[**instruction].operation,
                    crate::lir::inst::Instruction::Release { .. }
                ))
                .count(),
            2
        );
        assert!(!function.instructions.values().any(|instruction| matches!(
            instruction.operation,
            crate::lir::inst::Instruction::FunctionRef { .. }
        )));
    }

    #[test]
    fn readonly_is_granted_only_for_full_function_lifetime_memory() {
        assert_eq!(
            DictionaryMemoryGuarantee::ImmortalReadonly.load_policy(),
            DictionaryLoadPolicy {
                trusted: true,
                readonly: true,
                can_move: false,
            }
        );
        assert!(
            !DictionaryMemoryGuarantee::LocallyImmutable
                .load_policy()
                .readonly
        );
        assert!(!DictionaryMemoryGuarantee::Ordinary.load_policy().trusted);
    }

    #[test]
    fn static_intrinsics_use_thunks_and_real_empty_environments() {
        let fixture = fixture();
        let plan = ImmortalStaticDictionaryPlan::derive(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            fixture.models.equality,
            fingerprint_layout(&fixture.target),
        )
        .unwrap();
        assert_eq!(plan.methods.len(), 2);
        assert!(
            plan.methods
                .iter()
                .all(|method| matches!(method.code, StaticMethodCode::IntrinsicThunk(_)))
        );
        assert!(
            plan.methods
                .iter()
                .all(|method| { method.environment == StaticMethodEnvironment::CanonicalEmpty })
        );
        assert!(plan.values_i64.is_empty());
    }

    #[test]
    fn static_monoid_shims_embed_the_identity_without_heap_allocation() {
        let fixture = fixture();
        let additive = ImmortalStaticDictionaryPlan::derive(
            fixture.monoid_schema,
            &fixture.schemas,
            &fixture.registry,
            fixture.models.additive_monoid,
            fingerprint_layout(&fixture.target),
        )
        .unwrap();
        let multiplicative = ImmortalStaticDictionaryPlan::derive(
            fixture.monoid_schema,
            &fixture.schemas,
            &fixture.registry,
            fixture.models.multiplicative_monoid,
            fingerprint_layout(&fixture.target),
        )
        .unwrap();
        assert_eq!(additive.values_i64.as_ref(), [(1, 0)]);
        assert_eq!(multiplicative.values_i64.as_ref(), [(1, 1)]);
        assert_ne!(additive.methods[0].code, multiplicative.methods[0].code);
    }

    #[test]
    fn intrinsic_thunks_materialize_once_and_static_dictionaries_reference_real_code() {
        let fixture = fixture();
        let mut module =
            crate::lir::module::LirModule::with_target_data_layout(fixture.target.clone());
        module.representations = fixture.representations.clone();
        let i64 = module.callable_signatures.objects.push(SemanticObject::I64);
        let pair = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![i64, i64]));
        let boolean = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let equality_abi = module.abi_signatures.push(AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: module.representations.builtins.static_environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: module.representations.builtins.machine_i64,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: module.representations.builtins.machine_i64,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::Bool,
                representation: module.representations.builtins.boolean,
                ownership: ResultOwnership::Trivial,
            }],
        });
        let equality_signature = module.callable_signatures.declare(CallableEntrySignature {
            domain: pair,
            codomain: boolean,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        assert_eq!(equality_signature, CallableEntrySignatureId::new(0));
        module
            .callable_signatures
            .resolve(equality_signature, equality_abi)
            .unwrap();
        let layout = DictionarySchemaBuilder::derive_layout(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            &module.representations,
            &fixture.callable_representations,
            &fixture.value_representations,
            &fixture.target,
        )
        .unwrap();
        assert_eq!(
            module.dictionary_layouts.push(layout),
            fixture.equality_schema
        );
        let plan = ImmortalStaticDictionaryPlan::derive(
            fixture.equality_schema,
            &fixture.schemas,
            &fixture.registry,
            fixture.models.equality,
            module.selected_target.compact_fingerprint(),
        )
        .unwrap();
        let mut thunks = IntrinsicDictionaryThunkTable::default();
        let first = materialize_immortal_static_dictionary(
            &mut module,
            &plan,
            &HashMap::new(),
            &mut thunks,
        )
        .unwrap();
        let second = materialize_immortal_static_dictionary(
            &mut module,
            &plan,
            &HashMap::new(),
            &mut thunks,
        )
        .unwrap();
        assert_ne!(first, second);
        assert_eq!(thunks.functions.len(), 2, "eq and neq need one thunk each");
        assert_eq!(module.functions.len(), 2);
        assert!(
            module.functions.values().all(
                |function| function.origin == crate::lir::function::FunctionOrigin::RuntimeShim
            )
        );
        assert_eq!(module.static_dictionaries.entries[first].methods.len(), 2);
    }
}
