//! Private S1 binding entry and typed production gate.
//!
//! The private source route has distinct Cat/Mono carriers, constraint solving,
//! source contracts, nominal materialization and an exact v2 target consumer.
//! Whole-program ownership and LIR/backend transport remain unfinished. The
//! private semantic carriers cannot bypass this ordinary production gate.

use crate::compiler::errors::{PrivateP0ProductionGateError, PrivateP0ProductionGateReason};
use crate::pcg::arena::BoundGraph;
use crate::pcg::private_p0_s1::{PrivateP0BindingIdentity, retained_private_uses};

/// Examines resolved identities retained by binding, not surface spellings.
/// A bare generic selector is preserved as a binding identity, with no fabricated
/// specialized operation value. Normal applied selectors specialize earlier.
pub(crate) fn gate_error(
    identity: PrivateP0BindingIdentity,
    source_anchor: crate::pcg::arena::SourceAnchor,
    bound_origin: Option<crate::pcg::ids::BoundId>,
    reason: PrivateP0ProductionGateReason,
) -> PrivateP0ProductionGateError {
    let operation = match identity {
        PrivateP0BindingIdentity::Resolved(operation) => Some(operation),
        PrivateP0BindingIdentity::UnspecializedField
        | PrivateP0BindingIdentity::UnspecializedTake => None,
    };
    PrivateP0ProductionGateError {
        reason,
        operation,
        binding_identity: identity,
        source_anchor,
        bound_origin,
    }
}

pub(crate) fn first_production_gate_error(
    graph: &BoundGraph,
) -> anyhow::Result<Option<PrivateP0ProductionGateError>> {
    // A private-profile gate must not replace ordinary malformed-graph errors.
    // If no node carries a resolved private binding identity, no retained use
    // can carry one. Let the original elaborator diagnose that ordinary graph.
    // Graphs containing any private identity still take the complete retained
    // walk, including unused definitions/imports and orphan filtering.
    let has_private_identity = graph.nodes.values().any(|node| {
        matches!(node, crate::pcg::bound_node::BoundNode::HIR(intrinsic)
            if PrivateP0BindingIdentity::from_intrinsic(intrinsic).is_some())
    });
    if !has_private_identity {
        return Ok(None);
    }
    let uses = retained_private_uses(graph)?;
    for (id, node) in graph.nodes.iter() {
        if let crate::pcg::bound_node::BoundNode::HIR(intrinsic) = node
            && let Some(identity @ PrivateP0BindingIdentity::Resolved(_)) =
                PrivateP0BindingIdentity::from_intrinsic(intrinsic)
            && !uses.iter().any(|use_| use_.bound_origin == id)
        {
            // A resolved orphan must never silently enter the ordinary route.
            return Ok(Some(gate_error(
                identity,
                graph.provenance[id].clone(),
                Some(id),
                PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat,
            )));
        }
    }
    Ok(uses.into_iter().next().map(|use_| {
        gate_error(
            use_.identity,
            use_.source_anchor,
            Some(use_.bound_origin),
            PrivateP0ProductionGateReason::PrivateP0OperationUnavailableBeforeCat,
        )
    }))
}

pub(crate) fn check_production_bound(graph: &BoundGraph) -> anyhow::Result<()> {
    if let Some(error) = first_production_gate_error(graph)? {
        return Err(error.into());
    }
    Ok(())
}

/// Reserved raw primitive spelling refusal is diagnostics only. It does not
/// resolve a declaration or mint a private operation into a production graph.
pub(crate) fn check_legacy_primitive(
    name: &str,
    anchor: crate::pcg::arena::SourceAnchor,
) -> anyhow::Result<()> {
    if let Some(identity) = PrivateP0BindingIdentity::legacy_reserved_name(name) {
        return Err(gate_error(
            identity,
            anchor,
            None,
            PrivateP0ProductionGateReason::LegacyPrivatePrimitiveWithoutBoundIdentity,
        )
        .into());
    }
    Ok(())
}

/// Constructor access is confined to this private module and its children.
/// The semantic materializer issues it only after exact private type solving;
/// isolated marker controls use the cfg(test) helper below.
pub(crate) struct PrivateP0NominalMaterializationAccess(());

#[cfg(test)]
fn materialize_test_sequence(
    structures: &mut crate::structure_graph::StructureGraph,
) -> crate::pcg::ids::StructureId {
    use crate::structure_graph::{ConcreteStructure, ScalarStructure};
    let id = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::Pointer));
    structures
        .retain_p0_i64_sequence_materialization(id, PrivateP0NominalMaterializationAccess(()));
    id
}

#[cfg(test)]
mod p0_nominal_materialization_tests {
    use super::*;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

    #[test]
    fn nominal_occurrence_does_not_admit_an_adjacent_raw_pointer() {
        let mut structures = StructureGraph::new();
        let nominal = materialize_test_sequence(&mut structures);
        let raw = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::Pointer));
        let target = crate::compiler::target_layout::SelectedTarget::bootstrap_host();
        let mut table =
            crate::lir::module::RepresentationTableBuilder::bootstrap(target.layout()).unwrap();
        let nominal_representation = crate::compiler::representation_classifier::RepresentationClassifier::classify_vector_element(
            nominal, &structures, &mut table, target.layout(),
        ).unwrap();
        assert!(
            table.entries[nominal_representation]
                .kind
                .is_p0_i64_sequence()
        );
        let before = table.entries.len();
        assert!(matches!(
            crate::compiler::representation_classifier::RepresentationClassifier::classify_vector_element(
                raw, &structures, &mut table, target.layout(),
            ),
            Err(crate::compiler::errors::ClassificationError::UnsupportedScalar)
        ));
        assert_eq!(table.entries.len(), before);
    }

    #[test]
    fn changed_nominal_concrete_occurrence_is_refused_transactionally() {
        let mut structures = StructureGraph::new();
        let nominal = materialize_test_sequence(&mut structures);
        structures.nodes[nominal] = ConcreteStructure::Scalar(ScalarStructure::I64);
        let target = crate::compiler::target_layout::SelectedTarget::bootstrap_host();
        let mut table =
            crate::lir::module::RepresentationTableBuilder::bootstrap(target.layout()).unwrap();
        let before = table.entries.len();
        let error = crate::compiler::representation_classifier::RepresentationClassifier::classify_vector_element(
            nominal, &structures, &mut table, target.layout(),
        ).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("P0 nominal materialization differs")
        );
        assert_eq!(table.entries.len(), before);
    }

    // The S1 nominal constructor still produces an owner when a P-B task row
    // already precedes it. Equal pointer geometry cannot choose its class.
    #[test]
    fn x1_r2_nominal_owner_lookup_ignores_an_equal_shape_task_loan() {
        use crate::compiler::lowering_plan::PassingMode;
        use crate::lir::module::{OwnershipClass, Representation, RepresentationKind};
        use crate::lir::types::LirType;
        let mut structures = StructureGraph::new();
        let nominal = materialize_test_sequence(&mut structures);
        let target = crate::compiler::target_layout::SelectedTarget::bootstrap_host();
        let mut table =
            crate::lir::module::RepresentationTableBuilder::bootstrap(target.layout()).unwrap();
        let geometry = target.layout().scalar(&LirType::EnvironmentRef).unwrap();
        let task = table.entries.push(Representation {
            kind: RepresentationKind::P0_I64_SEQUENCE,
            components: smallvec::smallvec![LirType::EnvironmentRef],
            aggregate: None,
            size: geometry.size,
            alignment: geometry.alignment,
            passing: PassingMode::Direct,
            ownership: OwnershipClass::BorrowableReference,
        });
        let owner = crate::compiler::representation_classifier::RepresentationClassifier::classify_vector_element(
            nominal, &structures, &mut table, target.layout(),
        ).unwrap();
        assert_ne!(owner, task);
        assert_eq!(table.entries[owner].ownership, OwnershipClass::Managed);
        assert_eq!(
            table.entries[task].ownership,
            OwnershipClass::BorrowableReference
        );
        assert_eq!(
            (table.entries[owner].size, table.entries[owner].alignment),
            (table.entries[task].size, table.entries[task].alignment)
        );
        table.freeze().unwrap();
    }
}

pub(crate) mod capture_layout;
pub(crate) mod capture_reads;
mod categorical_elaboration;
pub(crate) mod categorical_graph;
pub(crate) mod executable_lir;
pub(crate) mod lir_abi;

pub(crate) mod monomorphic_graph;
mod monomorphization;
pub(crate) mod runtime_binding;
pub(crate) mod source_contract;

pub(crate) mod semantic;
pub(crate) mod sequence_ownership;
mod scan_preparation;
mod scan_realization;
#[cfg(test)]
mod l2_round0_tests;
#[cfg(all(test, target_pointer_width = "64"))]
mod scan_holder_tests;
#[cfg(test)]
mod x1_round9_tests;
#[cfg(test)]
mod x1_round10_tests;
pub(crate) mod task_loans;
#[cfg(test)]
mod tests;
pub(crate) mod transport;

#[cfg(all(test, target_pointer_width = "64"))]
mod s2_source_tests;

#[cfg(test)]
mod loop_source_tests;

#[cfg(all(test, target_pointer_width = "64"))]
mod demo1_comb_tests;

#[cfg(test)]
mod w2_projection_tests;

#[cfg(all(test, target_pointer_width = "64"))]
mod x1_round2_tests;

#[cfg(all(test, target_pointer_width = "64"))]
mod x1_round3_tests;

#[cfg(all(test, target_pointer_width = "64"))]
mod x1_round4_tests;

#[cfg(all(test, target_pointer_width = "64"))]
#[path = "private_p0_s1/x1_round6_tests.rs"]
mod x1_round6_tests;

#[cfg(test)]
mod x1_round11_tests;
#[cfg(test)]
mod x1_perf_tests;

#[cfg(test)]
pub(crate) mod l2_round2_tests;
#[cfg(test)]
mod l2_round3_tests;

// G128-BEGIN test-only diagnostic registration
#[cfg(all(test, target_pointer_width = "64"))]
mod ll_pdp1_attribution_diagnostic_tests;
// G128-END test-only diagnostic registration
