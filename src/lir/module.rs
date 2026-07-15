use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::{LayoutError, SelectedTarget, TargetDataLayout, align_up};
use crate::lir::function::LirFunction;
use crate::lir::ids::{AbiSignatureId, ClosureLayoutId, ConstantId, LirFunctionId};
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
    pub functions: PrimaryMap<LirFunctionId, LirFunction>,
    pub drop_glue_by_layout: cranelift_entity::SecondaryMap<ClosureLayoutId, Option<LirFunctionId>>,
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
        let representations = RepresentationTable::bootstrap(&selected_target.layout)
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
            functions: PrimaryMap::new(),
            drop_glue_by_layout: cranelift_entity::SecondaryMap::new(),
            entry_point: None,
        }
    }

    pub fn target_data_layout(&self) -> &TargetDataLayout {
        &self.selected_target.layout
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
    pub size: u32,
    pub alignment: u32,
    pub passing: PassingMode,
    pub ownership: OwnershipClass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct RepresentationKind(u32);

impl RepresentationKind {
    const CALLABLE_TAG: u32 = 1 << 31;
    const ID_MASK: u32 = !Self::CALLABLE_TAG;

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
        (self.0 & Self::CALLABLE_TAG != 0)
            .then(|| crate::pcg::ids::CallableEntrySignatureId::from_u32(self.0 & Self::ID_MASK))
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
        Ok(Self {
            entries,
            builtins: BuiltinRepresentations {
                zero_sized,
                machine_i64,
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
            size: scalar.size,
            alignment: scalar.alignment,
            passing: PassingMode::Direct,
            ownership,
        }))
    }

    pub fn get(&self, id: RepresentationId) -> Option<&Representation> {
        self.entries.get(id)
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

    pub fn for_lir_type(&self, ty: LirType) -> RepresentationId {
        match ty {
            LirType::I64 => self.builtins.machine_i64,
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
        let mut size = 0u32;
        let mut alignment = 1u32;
        for component in component_representations {
            let representation = self
                .entries
                .get(*component)
                .ok_or(LayoutError::SizeOverflow)?;
            size = align_up(size, representation.alignment)?;
            size = size
                .checked_add(representation.size)
                .ok_or(LayoutError::SizeOverflow)?;
            alignment = alignment.max(representation.alignment);
        }
        alignment = alignment.min(target.maximum_aggregate_alignment);
        size = align_up(size, alignment)?;
        Ok(self.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components,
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
        }))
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
}
