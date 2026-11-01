//! PROPOSED: D1101-MS5 direct known-empty construction observation.
//! This API issues no runtime custody and is never called by ordinary validation.
//! Markers borrow this immutable analysis; they have no public constructor,
//! Clone, owner atom, transport API, or caller-chosen cut.
use super::constructor_source_publications::{
    ConstructorPublication, ConstructorPublicationState, ConstructorSourcePublicationsAnalysis,
    observe_constructor_source_publications,
};
use super::{OwnershipValidationReport, OwnershipValidator, PlanAuthority};
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{
    BlockId, InstId, LirFunctionId, MaterializedSumLayoutId, ValueBundleId, ValueId,
};
use crate::lir::inst::{Instruction, SumVariant};
use crate::lir::module::{LirModule, OwnershipShape};
use crate::lir::provenance::{CleanupAction, OwnershipAtomOrigin, ProvenanceError};
use anyhow::{Context, Result, anyhow};
use std::collections::HashSet;

pub struct KnownEmptyConstructionsAnalysis<'p> {
    module: &'p LirModule,
    sources: ConstructorSourcePublicationsAnalysis<'p>,
    rows: Vec<usize>,
    ordinary_refusal: Option<ValueBundleId>,
}
impl KnownEmptyConstructionsAnalysis<'_> {
    pub fn marker_count(&self) -> usize {
        self.rows.len()
    }
    /// SOURCE: Some means ordinary_validation_refuses: ManagedBundleHasNoAtom.
    /// Output remains observation only, never an accepted/validated module.
    pub fn ordinary_validation_refuses(&self) -> Option<ProvenanceError> {
        self.ordinary_refusal
            .map(ProvenanceError::ManagedBundleHasNoAtom)
    }
    pub fn marker(&self, index: usize) -> Option<KnownEmptyConstructionMarker<'_>> {
        let publication = self.sources.publications().get(*self.rows.get(index)?)?;
        Some(KnownEmptyConstructionMarker {
            module: self.module,
            publication,
        })
    }
    pub fn transport_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
/// Scoped immutable source fact. It is not an entry in any physical owner set.
pub struct KnownEmptyConstructionMarker<'a> {
    module: &'a LirModule,
    publication: &'a ConstructorPublication,
}
impl KnownEmptyConstructionMarker<'_> {
    pub fn function(&self) -> LirFunctionId {
        self.publication.function()
    }
    pub fn block(&self) -> BlockId {
        self.publication.block()
    }
    pub fn instruction(&self) -> InstId {
        self.publication.instruction()
    }
    pub fn layout(&self) -> MaterializedSumLayoutId {
        self.publication.layout()
    }
    pub fn variant(&self) -> SumVariant {
        self.publication.variant()
    }
    pub fn bundle(&self) -> ValueBundleId {
        self.publication.bundle().expect("checked recorded bundle")
    }
    /// Exact tag plus BOTH complete variant regions, bound to the local group.
    pub fn values(&self) -> &[ValueId] {
        &self.module.functions[self.function()].instructions[self.instruction()].results
    }
    /// Derived actual publication cut, not a caller-supplied label or integer.
    pub fn position(&self) -> usize {
        self.publication.position().expect("checked actual cut")
    }
    pub fn before_cleanup(&self) -> Vec<CleanupAction> {
        self.publication.before_cleanup()
    }
    pub fn after_cleanup(&self) -> Vec<CleanupAction> {
        self.publication.after_cleanup()
    }
    pub fn active_roots_preserved(&self) -> bool {
        self.publication.active_roots_preserved()
    }
}

// The seven conditions are checked on the immutable direct producer, never
// inferred from an empty owner list or from the selected tag/layout alone.
fn recognizes(module: &LirModule, function: &LirFunction, bundle: ValueBundleId) -> bool {
    let Some(b) = function.ownership_provenance.bundles.get(bundle) else {
        return false;
    };
    let Some(&tag) = b.values.first() else {
        return false;
    };
    let Some(tag) = function.values.get(tag) else {
        return false;
    };
    let ValueDefinition::InstructionResult {
        instruction,
        index: 0,
    } = tag.definition
    else {
        return false;
    };
    let Some(data) = function.instructions.get(instruction) else {
        return false;
    };
    let Instruction::ConstructSum {
        layout,
        variant,
        ref payload,
    } = data.operation
    else {
        return false;
    };
    let Some(layout) = module.materialized_sum_layouts.get(layout) else {
        return false;
    };
    if layout
        .validate(
            &module.representations.entries,
            module.selected_target.layout(),
        )
        .is_err()
    {
        return false;
    }
    let active = &layout.variant_regions[variant.ordinal()];
    let profile = match variant {
        SumVariant::Left => &layout.ownership.left,
        SumVariant::Right => &layout.ownership.right,
    };
    if b.values.as_slice() != data.results.as_slice()
        || b.representation != layout.representation
        || b.values.len() != layout.variant_regions[1].component_range.end
        || b.field_atoms.len() != b.values.len()
        || matches!(
            module
                .representations
                .ownership_shape(layout.representation),
            OwnershipShape::Trivial
        )
        || !profile.managed_components.is_empty()
        || !active.owned_components.is_empty()
        || payload.len() != active.component_range.len()
        || b.ownership_atom.is_some()
        || b.field_atoms.iter().any(|a| a.is_some())
        || payload.iter().any(|v| {
            function
                .values
                .get(*v)
                .is_none_or(|v| v.ownership_atom.is_some())
        })
    {
        return false;
    }
    for (index, &value) in b.values.iter().enumerate() {
        let Some(v) = function.values.get(value) else {
            return false;
        };
        if v.definition
            != (ValueDefinition::InstructionResult {
                instruction,
                index: index as u16,
            })
            || v.ownership_atom.is_some()
            || (index != 0
                && !active.component_range.contains(&index)
                && v.ownership != ValueOwnership::Consumed)
        {
            return false;
        }
    }
    true
}

// SOURCE: same checks/order as validate_bundle_shapes. Only the missing-atom
// branch for a positively recognized direct construction is excepted. This
// local observation helper does not alter the ordinary provenance method.
fn observed_shapes(
    module: &LirModule,
    function: &LirFunction,
    empty: &HashSet<ValueBundleId>,
) -> Result<()> {
    let provenance = &function.ownership_provenance;
    for (bundle, data) in provenance.bundles.iter() {
        if data.field_atoms.len() != data.values.len() {
            return Err(ProvenanceError::BundleFieldAtomArityMismatch {
                bundle,
                values: data.values.len(),
                field_atoms: data.field_atoms.len(),
            }
            .into());
        }
        for atom in data.field_atoms.iter().filter_map(|a| a.expand()) {
            if provenance.atoms.get(atom).is_none() {
                return Err(ProvenanceError::UnknownBundleFieldAtom { bundle, atom }.into());
            }
        }
        let atom = data.ownership_atom.expand();
        match module.representations.ownership_shape(data.representation) {
            OwnershipShape::Trivial if atom.is_some() => {
                return Err(ProvenanceError::TrivialBundleHasAtom(bundle).into());
            }
            OwnershipShape::Trivial => {}
            _ => {
                let Some(atom) = atom else {
                    if empty.contains(&bundle) {
                        continue;
                    }
                    return Err(ProvenanceError::ManagedBundleHasNoAtom(bundle).into());
                };
                let atom_representation = provenance.atoms[atom].representation;
                let component_matches =
                    data.field_atoms
                        .iter()
                        .zip(data.values.iter())
                        .any(|(field_atom, value)| {
                            field_atom.expand() == Some(atom)
                                && function
                                    .values
                                    .get(*value)
                                    .is_some_and(|v| Some(v.representation) == atom_representation)
                        });
                if !matches!(
                    provenance.atoms[atom].origin,
                    OwnershipAtomOrigin::ImmortalStatic
                ) && atom_representation != Some(data.representation)
                    && !component_matches
                {
                    return Err(
                        ProvenanceError::BundleAtomRepresentationMismatch { bundle, atom }.into(),
                    );
                }
            }
        }
    }
    Ok(())
}

pub fn analyze_known_empty_constructions(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<KnownEmptyConstructionsAnalysis<'_>> {
    let function = module
        .functions
        .get(id)
        .ok_or_else(|| anyhow!("K1 function missing"))?;
    // Structural/SSA/target/callable checks run on the exact source first.
    // An ordinary error other than the explicit shape gate is never bypassed.
    let refusal = match crate::lir::validator::LirValidator::validate(module) {
        Ok(()) => None,
        Err(error) => match error.downcast_ref::<ProvenanceError>() {
            Some(ProvenanceError::ManagedBundleHasNoAtom(bundle)) => Some(*bundle),
            _ => return Err(error),
        },
    };
    let empty: HashSet<_> = function
        .ownership_provenance
        .bundles
        .iter()
        .filter_map(|(b, _)| recognizes(module, function, b).then_some(b))
        .collect();
    // All other bundle checks, task checks, full ownership checks and report
    // consistency run. No accepted-module wrapper or engine token escapes.
    let mut functions = cranelift_entity::SecondaryMap::new();
    let none = HashSet::new();
    for (fid, body) in module.functions.iter() {
        let report = (|| {
            crate::lir::task_loop::validate_function(module, body)?;
            observed_shapes(module, body, if fid == id { &empty } else { &none })?;
            OwnershipValidator::validate_function_after_bundle_shapes(
                module,
                fid,
                body,
                PlanAuthority::of(module),
            )
        })()
        .with_context(|| format!("Function %{} ownership", body.name))?;
        functions[fid] = Some(report);
    }
    OwnershipValidationReport { functions }.validate_module_consistency(module)?;
    let sources = observe_constructor_source_publications(module, id)?;
    let mut rows = Vec::new();
    let mut issued = HashSet::new();
    for (index, p) in sources.publications().iter().enumerate() {
        if p.state() == ConstructorPublicationState::RecordedEmptySource
            && p.bundle().is_some_and(|b| empty.contains(&b))
            && p.problems().is_empty()
            && p.position().is_some()
            && p.whole_owner().is_none()
            && p.owners().is_empty()
            && p.before_cleanup() == p.after_cleanup()
            && p.active_roots_preserved()
        {
            issued.insert(p.bundle().expect("checked bundle"));
            rows.push(index);
        }
    }
    if issued != empty {
        // Cross-block births, ambiguous/stale bundles and unavailable frame
        // proofs get the same original ordinary gate, never a guessed marker.
        return Err(ProvenanceError::ManagedBundleHasNoAtom(
            function
                .ownership_provenance
                .bundles
                .iter()
                .find_map(|(bundle, _)| {
                    (empty.contains(&bundle) && !issued.contains(&bundle)).then_some(bundle)
                })
                .expect("unissued candidate"),
        ))
        .with_context(|| format!("Function %{} ownership", function.name));
    }
    Ok(KnownEmptyConstructionsAnalysis {
        module,
        sources,
        rows,
        ordinary_refusal: refusal,
    })
}

// PROPOSED: additive read-only composition of this retained source backing.
mod mixed_origins;
pub use mixed_origins::{
    MixedConstructorOriginsAnalysis, MixedConstructorOriginsPair, MixedConstructorSourceOrder,
    analyze_mixed_constructor_origins,
};

// PROPOSED: K3 reuses exactly K1's seven-condition recognizer and shape checks.
pub(super) fn direct_join_empty_shape(
    module: &LirModule,
    function: &LirFunction,
    bundle: ValueBundleId,
) -> bool {
    recognizes(module, function, bundle)
}
pub(super) fn direct_join_observed_shapes(
    module: &LirModule,
    function: &LirFunction,
    empty: &HashSet<ValueBundleId>,
) -> Result<()> {
    observed_shapes(module, function, empty)
}
