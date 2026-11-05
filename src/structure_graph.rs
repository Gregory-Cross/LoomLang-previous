//! The structure table that travels with every MonoCat program.
//!
//! It keeps two things apart:
//!
//! * **Meaning.** [`ConcreteStructure`] nodes in [`StructureGraph::nodes`] are
//!   value spaces: the unit space, callable values, the scalar value spaces of
//!   [`ScalarStructure`], carriers, products and sums. None of them states a
//!   size, an alignment, a register class or a calling convention.
//! * **Representation.** [`MachineScalar`] is the layout vocabulary: the
//!   scalars a target data layout can store. It has no meaning of its own.
//!
//! A *realization* record binds one scalar or carrier value-space node to the
//! machine scalar that stores it. A node without a record uses its value
//! space's canonical realization ([`canonical_realization`]). Target signing
//! checks every binding against the selected target
//! ([`StructureGraph::validate_realizations`]); physical readers obtain
//! realizations only through [`StructureGraph::realization`].

use crate::pcg::ids::{CollectionCarrierId, StructureId};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use smallvec::SmallVec;

/// Meaning: a scalar value space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScalarStructure {
    /// The integers from -2^63 to 2^63 - 1. Overflow behaviour is stated by
    /// each primitive (`I64AddWrapping`, `I64AddChecked`, ...), not by the
    /// value space.
    I64,
    /// The two truth values.
    Bool,
}

/// Meaning: one value-space node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConcreteStructure {
    Unit,
    /// Any callable value. Its protocol identity lives in the module's
    /// callable signature table; this node never manufactures one.
    Closure,
    Scalar(ScalarStructure),
    /// A value space given by a constructor: a parameterized collection
    /// carrier application (`carrier_applications`) or a private P0 nominal
    /// sequence (`p0_i64_sequence_materializations`). Without such a record
    /// the node has no meaning and physical classification refuses it.
    Carrier,
    Product {
        fields: SmallVec<[StructureId; 4]>,
    },
    Sum {
        variants: SmallVec<[StructureId; 4]>,
    },
}

/// Representation: a scalar the machine can store. Layout vocabulary only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MachineScalar {
    I8,
    I16,
    I32,
    /// A fixed 64-bit integer with 8-byte size and alignment.
    I64,
    I128,
    F32,
    F64,
    Bool,
    Pointer,
    /// The selected target's 64-bit machine integer; its size and alignment
    /// come from `TargetDataLayout::machine_i64`.
    MachineI64,
}

impl MachineScalar {
    /// The layout table: size and alignment on `target`.
    pub fn layout(self, target: &crate::compiler::target_layout::TargetDataLayout) -> (u32, u32) {
        match self {
            Self::I8 => (1, 1),
            Self::Bool => (target.boolean.size, target.boolean.alignment),
            Self::I16 => (2, 2),
            Self::I32 | Self::F32 => (4, 4),
            Self::I64 | Self::F64 => (8, 8),
            Self::MachineI64 => (target.machine_i64.size, target.machine_i64.alignment),
            Self::Pointer => (target.pointer_size, target.pointer_alignment),
            Self::I128 => (16, 16),
        }
    }
}

/// The realization a value space has when no record names another.
/// Structural nodes have none: the classifier derives their physical form
/// from their parts.
pub fn canonical_realization(node: &ConcreteStructure) -> Option<MachineScalar> {
    match node {
        ConcreteStructure::Scalar(ScalarStructure::I64) => Some(MachineScalar::I64),
        ConcreteStructure::Scalar(ScalarStructure::Bool) => Some(MachineScalar::Bool),
        ConcreteStructure::Carrier => Some(MachineScalar::Pointer),
        ConcreteStructure::Unit
        | ConcreteStructure::Closure
        | ConcreteStructure::Product { .. }
        | ConcreteStructure::Sum { .. } => None,
    }
}

/// Whether `machine` can store every value of the value space `node`.
pub fn realizes(node: &ConcreteStructure, machine: MachineScalar) -> bool {
    matches!(
        (node, machine),
        (
            ConcreteStructure::Scalar(ScalarStructure::I64),
            MachineScalar::I64 | MachineScalar::MachineI64
        ) | (
            ConcreteStructure::Scalar(ScalarStructure::Bool),
            MachineScalar::Bool
        ) | (ConcreteStructure::Carrier, MachineScalar::Pointer)
    )
}

/// A realization binding that target signing refuses.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RealizationError {
    #[error("realization record names missing structure {0:?}")]
    MissingStructure(StructureId),
    #[error("machine scalar {machine:?} does not realize the value space of {structure:?}")]
    Incompatible {
        structure: StructureId,
        machine: MachineScalar,
    },
    #[error("target lays out {machine:?} with invalid size {size} or alignment {alignment}")]
    InvalidTargetLayout {
        machine: MachineScalar,
        size: u32,
        alignment: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterizedCarrierApplication {
    pub constructor: CollectionCarrierId,
    pub arguments: SmallVec<[StructureId; 2]>,
}

#[derive(Clone)]
pub struct StructureGraph {
    /// Meaning: value-space nodes only.
    pub nodes: PrimaryMap<StructureId, ConcreteStructure>,
    /// Representation binding: explicit realization records, kept apart from
    /// the value spaces. Read through [`Self::realization`]; crate-visible only
    /// so that exhaustive preservation checks must name it.
    pub(crate) realizations: SecondaryMap<StructureId, Option<MachineScalar>>,
    /// Exact semantic constructor applications for `Carrier` nodes.
    pub carrier_applications: SecondaryMap<StructureId, Option<ParameterizedCarrierApplication>>,
    /// Only semantic derivation can publish this occurrence-specific nominal
    /// authority. An unmarked Carrier has no meaning and stays unsupported.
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
            realizations: SecondaryMap::new(),
            carrier_applications: SecondaryMap::new(),
            p0_i64_sequence_materializations: Default::default(),
        }
    }

    /// Pushes a value-space node and records the machine scalar realizing it.
    /// The record is checked at target signing, not here.
    pub fn push_realized(
        &mut self,
        node: ConcreteStructure,
        machine: MachineScalar,
    ) -> StructureId {
        let structure = self.nodes.push(node);
        self.realizations[structure] = Some(machine);
        structure
    }

    /// For test fixtures in meaning-level phases, which may not name machine
    /// scalars: the I64 value space realized as the target machine integer.
    #[cfg(test)]
    pub(crate) fn push_i64_realized_as_machine_integer_for_test(&mut self) -> StructureId {
        self.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            MachineScalar::MachineI64,
        )
    }

    /// Records, or replaces, the machine scalar realizing `structure`.
    pub fn realize(&mut self, structure: StructureId, machine: MachineScalar) {
        self.realizations[structure] = Some(machine);
    }

    /// The explicit record for `structure`, if any.
    pub fn recorded_realization(&self, structure: StructureId) -> Option<MachineScalar> {
        self.realizations.get(structure).copied().flatten()
    }

    /// Every explicit record, for preservation checks.
    pub fn realization_records(&self) -> impl Iterator<Item = (StructureId, MachineScalar)> + '_ {
        self.realizations
            .iter()
            .filter_map(|(structure, machine)| machine.map(|machine| (structure, machine)))
    }

    /// The machine scalar realizing `structure`: its record, or its value
    /// space's canonical realization. `None` for structural or missing nodes.
    /// Only target signing establishes that the result is a valid binding.
    pub fn realization(&self, structure: StructureId) -> Option<MachineScalar> {
        let node = self.nodes.get(structure)?;
        self.recorded_realization(structure)
            .or_else(|| canonical_realization(node))
    }

    /// The binding check, run at target signing and before classifying a
    /// collection element: every record names an existing node whose value
    /// space the machine scalar realizes, and the target lays out every
    /// realized scalar with a non-zero size and a power-of-two alignment.
    pub fn validate_realizations(
        &self,
        target: &crate::compiler::target_layout::TargetDataLayout,
    ) -> Result<(), RealizationError> {
        for (structure, machine) in self.realization_records() {
            let node = self
                .nodes
                .get(structure)
                .ok_or(RealizationError::MissingStructure(structure))?;
            if !realizes(node, machine) {
                return Err(RealizationError::Incompatible { structure, machine });
            }
        }
        for structure in self.nodes.keys() {
            if let Some(machine) = self.realization(structure) {
                let (size, alignment) = machine.layout(target);
                if size == 0 || alignment == 0 || !alignment.is_power_of_two() {
                    return Err(RealizationError::InvalidTargetLayout {
                        machine,
                        size,
                        alignment,
                    });
                }
            }
        }
        Ok(())
    }

    pub fn register_carrier_application(
        &mut self,
        realization: MachineScalar,
        constructor: CollectionCarrierId,
        arguments: SmallVec<[StructureId; 2]>,
    ) -> StructureId {
        let structure = self.push_realized(ConcreteStructure::Carrier, realization);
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
        assert_eq!(self.nodes.get(structure), Some(&ConcreteStructure::Carrier));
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
                self.nodes.get(*structure) == Some(&ConcreteStructure::Carrier)
                    && self.realization(*structure) == Some(MachineScalar::Pointer)
                    && self.carrier_applications[*structure].is_none()
            })
    }
}

#[cfg(test)]
mod realization_tests {
    use super::*;
    use crate::compiler::target_layout::SelectedTarget;

    #[test]
    fn canonical_realizations_bind_and_validate() {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let i64 = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        let boolean = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Bool));
        let carrier = structures.nodes.push(ConcreteStructure::Carrier);
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let pair = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![i64, boolean],
        });
        assert_eq!(structures.realization(i64), Some(MachineScalar::I64));
        assert_eq!(structures.realization(boolean), Some(MachineScalar::Bool));
        assert_eq!(
            structures.realization(carrier),
            Some(MachineScalar::Pointer)
        );
        for structural in [unit, closure, pair] {
            assert_eq!(structures.realization(structural), None);
        }
        assert_eq!(structures.realization_records().count(), 0);
        assert_eq!(structures.validate_realizations(target.layout()), Ok(()));
    }

    #[test]
    fn one_value_space_admits_two_recorded_realizations() {
        let target = SelectedTarget::bootstrap_host();
        let mut structures = StructureGraph::new();
        let fixed = structures.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            MachineScalar::I64,
        );
        let machine = structures.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            MachineScalar::MachineI64,
        );
        assert_eq!(structures.nodes[fixed], structures.nodes[machine]);
        assert_eq!(structures.realization(fixed), Some(MachineScalar::I64));
        assert_eq!(
            structures.realization(machine),
            Some(MachineScalar::MachineI64)
        );
        assert_eq!(structures.validate_realizations(target.layout()), Ok(()));
    }

    #[test]
    fn incompatible_or_dangling_realizations_are_refused() {
        let target = SelectedTarget::bootstrap_host();
        for (node, machine) in [
            (
                ConcreteStructure::Scalar(ScalarStructure::I64),
                MachineScalar::Bool,
            ),
            (
                ConcreteStructure::Scalar(ScalarStructure::I64),
                MachineScalar::I32,
            ),
            (
                ConcreteStructure::Scalar(ScalarStructure::I64),
                MachineScalar::F64,
            ),
            (
                ConcreteStructure::Scalar(ScalarStructure::Bool),
                MachineScalar::I8,
            ),
            (
                ConcreteStructure::Scalar(ScalarStructure::Bool),
                MachineScalar::Pointer,
            ),
            (ConcreteStructure::Carrier, MachineScalar::I64),
            (ConcreteStructure::Unit, MachineScalar::I8),
            (ConcreteStructure::Closure, MachineScalar::Pointer),
        ] {
            let mut structures = StructureGraph::new();
            let structure = structures.push_realized(node.clone(), machine);
            assert_eq!(
                structures.validate_realizations(target.layout()),
                Err(RealizationError::Incompatible { structure, machine }),
                "{node:?} realized as {machine:?}"
            );
        }

        let mut structures = StructureGraph::new();
        let mut other = StructureGraph::new();
        other.nodes.push(ConcreteStructure::Unit);
        let foreign = other.nodes.push(ConcreteStructure::Unit);
        structures.realize(foreign, MachineScalar::I64);
        assert_eq!(
            structures.validate_realizations(target.layout()),
            Err(RealizationError::MissingStructure(foreign))
        );
    }

    /// The R5 guard: phases before target signing work on meaning only, so
    /// their sources (tests included) never name the machine vocabulary or
    /// read a realization. Physical readers are the representation
    /// classifier, the optimizer's planning cache and fingerprint, and the
    /// collection layout passes.
    #[test]
    fn meaning_phases_never_name_machine_scalars_or_read_realizations() {
        for (name, source) in [
            (
                "monomorphization",
                include_str!("compiler/monomorphization.rs"),
            ),
            ("evidence", include_str!("compiler/evidence.rs")),
            (
                "semantic signature",
                include_str!("compiler/semantic_signature.rs"),
            ),
            (
                "callable materialization",
                include_str!("compiler/callable_materialization.rs"),
            ),
            (
                "categorical elaboration",
                include_str!("compiler/categorical_elaboration.rs"),
            ),
            ("MonoCat phases", include_str!("compiler/mono_cat_phase.rs")),
            ("effect audit", include_str!("compiler/effect_audit.rs")),
            (
                "effect preparation",
                include_str!("compiler/effect_preparation.rs"),
            ),
            (
                "effect resolution",
                include_str!("compiler/effect_resolution.rs"),
            ),
            (
                "reassociation laws",
                include_str!("compiler/reassociation.rs"),
            ),
            (
                "P0 semantics",
                include_str!("compiler/private_p0_s1/semantic.rs"),
            ),
            (
                "callable signatures",
                include_str!("pcg/callable_signature.rs"),
            ),
        ] {
            for forbidden in [
                "MachineScalar",
                ".realization(",
                "push_realized(",
                ".realize(",
            ] {
                assert!(
                    !source.contains(forbidden),
                    "meaning phase {name} names representation through {forbidden}"
                );
            }
        }
    }

    #[test]
    fn a_target_that_cannot_lay_out_a_realization_is_refused() {
        let mut layout = SelectedTarget::bootstrap_host().layout().clone();
        layout.machine_i64.alignment = 3;
        let mut structures = StructureGraph::new();
        structures.push_realized(
            ConcreteStructure::Scalar(ScalarStructure::I64),
            MachineScalar::MachineI64,
        );
        assert!(matches!(
            structures.validate_realizations(&layout),
            Err(RealizationError::InvalidTargetLayout {
                machine: MachineScalar::MachineI64,
                alignment: 3,
                ..
            })
        ));
        // The fixed realization does not consult the target's machine integer.
        let mut fixed = StructureGraph::new();
        fixed
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::I64));
        assert_eq!(fixed.validate_realizations(&layout), Ok(()));
    }
}
