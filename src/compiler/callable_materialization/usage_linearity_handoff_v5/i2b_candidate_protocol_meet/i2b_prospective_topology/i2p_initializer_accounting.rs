//! Added EntryV1 witness costs; Baseline retains its existing accounting.
use super::*;
#[cfg(test)]
#[path = "i2p_initializer_accounting_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EntryRootCostV1 {
    pub(super) source: usize,
    pub(super) output: usize,
    pub(super) reconstruction: usize,
}

/// Added source-transport work is kept separate from the closed EntryV1 root
/// formulas. These counters are observations, never an independent-cost oracle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SourceTransportCostV1 {
    pub(super) source_records: usize,
    pub(super) source_bytes: usize,
    pub(super) output_bytes: usize,
    pub(super) ordering_work: usize,
    pub(super) reconstruction_work: usize,
    pub(super) reserved_records: usize,
    pub(super) comparison_work: usize,
}

/// Separate from transport execution work: this accounts the two source-only
/// censuses used to reserve and independently reconstruct the stage bound.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SourceTransportPeakCensusCostV1 {
    pub(super) source_records: usize,
    pub(super) reconstruction_work: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SourceTransportPeakOperandsV1 {
    selected: bool,
    definitions: usize,
    graph_nodes: usize,
    roots: usize,
    entries: usize,
    references: usize,
    applications: usize,
    bindings: usize,
    tails: usize,
    constructions: usize,
    occurrences: usize,
    child_edges: usize,
    parameters: usize,
    stages: usize,
    application_calls: usize,
    binding_uses: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SourceTransportPeakPhaseV1 {
    Exact,
    Independent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SourceTransportPeakPlanV1 {
    operands: SourceTransportPeakOperandsV1,
    pub(super) records: [usize; 2],
    pub(super) independently_reconstructed_records: Option<[usize; 2]>,
    phase_bounds: [usize; 2],
    completed_phase_precharges: u8,
}

fn transport_peak_mul(a: usize, b: usize) -> Result<usize, I2paErrorV1> {
    a.checked_mul(b)
        .ok_or(I2paErrorV1::ResourceCounterOverflow("EI80 transport peak"))
}

fn transport_peak_census_charge(
    meter: &mut I2paMeterV1,
    resource: I2paMeteredResourceV1,
    amount: usize,
) -> Result<(), I2paErrorV1> {
    let mut next = meter.source_transport_peak_census_cost;
    let slot = match resource {
        I2paMeteredResourceV1::SourceRecords => &mut next.source_records,
        I2paMeteredResourceV1::ReconstructionWork => &mut next.reconstruction_work,
        _ => return Err(I2paErrorV1::ReadinessMismatch),
    };
    *slot = slot
        .checked_add(amount)
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "EI80 transport peak census",
        ))?;
    meter.charge(resource, amount)?;
    meter.source_transport_peak_census_cost = next;
    Ok(())
}

fn transport_peak_child_count(
    node: &crate::pcg::mono_cat_node::MonoCatNode,
) -> Result<usize, I2paErrorV1> {
    use crate::pcg::mono_cat_node::MonoCatNode::*;
    Ok(match node {
        CatCompose { .. } | CatFanout { .. } | CatCase { .. } => 2,
        CatSelect { .. } | CatIf { .. } => 3,
        CatEval { arguments, .. } => checked_sum("EI80 child extent", [1, arguments.len()])?,
        CatApplyStatic { .. } | CatIterate { .. } | CatCaptureAccess { .. } | Metadata { .. } => 1,
        Drop { cascade, .. } | RcInc { cascade, .. } => 1 + usize::from(cascade.is_some()),
        CatIdentity
        | CatFst
        | CatSnd
        | CatUnit
        | CatInl
        | CatInr
        | CatPrimitive { .. }
        | CatEvidenceOperation { .. }
        | CatConstant(_)
        | CatCurry { .. }
        | CatUncurry { .. }
        | CatFix { .. }
        | CatCurrentClosure
        | CatTailRec { .. } => 0,
    })
}

/// No topology event totals are inputs. Repeated structural occurrences count
/// separately. Pending frames borrow source node identities and are excluded
/// from the canonical authority census by contract 15.2; their construction
/// and traversal work is still precharged here.
fn source_transport_peak_operands_observed(
    module: &MonoCatModule,
    construction_rows: usize,
    meter: &mut I2paMeterV1,
) -> Result<SourceTransportPeakOperandsV1, I2paErrorV1> {
    use I2paMeteredResourceV1::{ReconstructionWork, SourceRecords};
    // Five selection predicates and nine fixed source/header extents.
    transport_peak_census_charge(meter, ReconstructionWork, 14)?;
    let mut out = SourceTransportPeakOperandsV1 {
        selected: !module.source_entries.is_empty()
            || !module.source_entry_references.is_empty()
            || !module.source_applications.is_empty()
            || !module.generated_let_bindings.is_empty()
            || !module.source_tail_transfers.is_empty(),
        definitions: module.definitions.len(),
        graph_nodes: module.graph.nodes.len(),
        roots: module.source_root_binders.len(),
        entries: module.source_entries.len(),
        references: module.source_entry_references.len(),
        applications: module.source_applications.len(),
        bindings: module.generated_let_bindings.len(),
        tails: module.source_tail_transfers.len(),
        constructions: construction_rows,
        ..SourceTransportPeakOperandsV1::default()
    };
    // The strengthened empty checker uses scalar source-presence censuses only.
    if !out.selected {
        return Ok(out);
    }
    let limits = crate::compiler::callable_materialization::TopologyLimits::default();
    let mut path_members = 0usize;
    for (_, definition) in module.definitions.iter() {
        transport_peak_census_charge(meter, SourceRecords, 2)?;
        let mut pending = vec![(definition.root, 0usize)];
        while let Some((id, depth)) = pending.pop() {
            transport_peak_census_charge(meter, SourceRecords, 1)?;
            out.occurrences = checked_sum("EI80 occurrence census", [out.occurrences, 1])?;
            if out.occurrences > limits.structural_occurrences {
                return Err(I2paErrorV1::ResourceLimitExceeded {
                    resource: "EI80 transport census occurrences",
                    limit: limits.structural_occurrences,
                });
            }
            path_members = checked_sum("EI80 occurrence census paths", [path_members, depth])?;
            if transport_peak_mul(2, path_members)? > limits.structural_path_ordinals {
                return Err(I2paErrorV1::ResourceLimitExceeded {
                    resource: "EI80 transport census paths",
                    limit: limits.structural_path_ordinals,
                });
            }
            let node = module
                .graph
                .nodes
                .get(id)
                .ok_or(I2paErrorV1::ExactWitnessMismatch)?;
            let children = transport_peak_child_count(node)?;
            if children > usize::from(u16::MAX) + 1 {
                return Err(I2paErrorV1::ExactWitnessMismatch);
            }
            out.child_edges = checked_sum("EI80 child census", [out.child_edges, children])?;
            // Whole child callback extent and each nonowning frame push are
            // authorized before visit_children can allocate any scratch.
            transport_peak_census_charge(meter, SourceRecords, transport_peak_mul(2, children)?)?;
            let next_depth = checked_sum("EI80 census depth", [depth, 1])?;
            let mut actual_children = 0usize;
            node.visit_children(|child| {
                pending.push((child, next_depth));
                actual_children += 1;
            });
            if actual_children != children {
                return Err(I2paErrorV1::ExactWitnessMismatch);
            }
        }
    }
    for entry in module.source_entries.values() {
        transport_peak_census_charge(meter, SourceRecords, 1)?;
        transport_peak_census_charge(meter, ReconstructionWork, 2)?;
        out.parameters = checked_sum(
            "EI80 parameter census",
            [out.parameters, entry.parameter_binders.len()],
        )?;
        out.stages = checked_sum("EI80 stage census", [out.stages, entry.stages.len()])?;
    }
    for app in &module.source_applications {
        transport_peak_census_charge(meter, SourceRecords, 1)?;
        transport_peak_census_charge(meter, ReconstructionWork, 1)?;
        out.application_calls = checked_sum(
            "EI80 call census",
            [out.application_calls, app.stage_calls.len()],
        )?;
    }
    for binding in &module.generated_let_bindings {
        transport_peak_census_charge(meter, SourceRecords, 1)?;
        transport_peak_census_charge(meter, ReconstructionWork, 1)?;
        out.binding_uses = checked_sum("EI80 use census", [out.binding_uses, binding.uses.len()])?;
    }
    Ok(out)
}

/// Stage-bound upper bound in contract 15.2 logical records. Map entry keys,
/// values, containers, identity bytes and nonowning worklists are not separate
/// records. The deliberately overcounted projections are listed individually.
fn source_transport_peak_bound(
    x: SourceTransportPeakOperandsV1,
) -> Result<[usize; 2], I2paErrorV1> {
    if !x.selected {
        return Ok([0; 2]);
    }
    let sum = |parts: &[usize]| checked_sum("EI80 transport canonical peak", parts.iter().copied());
    let values = sum(&[x.references, x.application_calls, x.binding_uses])?;
    let calls = sum(&[x.application_calls, x.bindings])?;
    let checker = sum(&[
        x.graph_nodes, // dense occurrence slots, including unreachable nodes
        x.graph_nodes, // dense incoming headers
        1,             // dense index owner
        x.child_edges, // retained incoming rows
        x.graph_nodes, // parent index (at most one key per Curry node)
        x.roots,
        x.stages,
        x.parameters,
        values,
        x.references, // values index + checked declaration references
        calls,
        x.application_calls,
        x.bindings,
        x.binding_uses, // checked outputs
        x.graph_nodes,  // expected tail map, including omitted-row refusal
        x.bindings,
        x.bindings,
        x.binding_uses, // basic Let uniqueness projections
        x.graph_nodes,  // independent parameter-use set before correspondence
    ])?;
    let row_count = sum(&[
        x.roots,
        x.entries,
        x.references,
        x.applications,
        x.bindings,
        x.tails,
    ])?;
    let projection = sum(&[
        x.occurrences,
        x.occurrences, // occurrence index + coordinate projections
        x.roots,
        x.definitions, // binder map + source-ancestor map
        x.constructions,
        x.constructions, // construction index + relation projections
        x.parameters,
        row_count,
    ])?;
    // _checked is dropped before indexes/encoding starts. Each scope is charged
    // at its complete retained upper bound, even for partial construction.
    let construction = checker.max(projection);
    // The encoding audit runs after projection scratch drops, with only the
    // returned bytes retained. Its logical row descriptors and matched-row
    // membership projection are conservatively bounded by two complete R sets.
    let encoding_census = sum(&[
        x.occurrences,
        x.occurrences,
        x.roots,
        x.constructions,
        row_count,
        row_count,
    ])?;
    Ok([construction, construction.max(encoding_census)])
}

fn independently_count_transport_peak_bound(
    x: SourceTransportPeakOperandsV1,
) -> Result<[usize; 2], I2paErrorV1> {
    if !x.selected {
        return Ok([0; 2]);
    }
    let checker = checked_sum(
        "EI80 independent transport peak",
        [
            1,
            x.child_edges,
            transport_peak_mul(5, x.graph_nodes)?,
            x.roots,
            x.stages,
            x.parameters,
            transport_peak_mul(2, x.references)?,
            transport_peak_mul(3, x.application_calls)?,
            transport_peak_mul(4, x.bindings)?,
            transport_peak_mul(3, x.binding_uses)?,
        ],
    )?;
    let projection = checked_sum(
        "EI80 independent transport peak",
        [
            transport_peak_mul(2, x.occurrences)?,
            transport_peak_mul(2, x.roots)?,
            x.definitions,
            transport_peak_mul(2, x.constructions)?,
            x.parameters,
            x.entries,
            x.references,
            x.applications,
            x.bindings,
            x.tails,
        ],
    )?;
    let encoding_census = checked_sum(
        "EI80 independent encoding census peak",
        [
            transport_peak_mul(2, x.occurrences)?,
            transport_peak_mul(3, x.roots)?,
            x.constructions,
            transport_peak_mul(2, x.entries)?,
            transport_peak_mul(2, x.references)?,
            transport_peak_mul(2, x.applications)?,
            transport_peak_mul(2, x.bindings)?,
            transport_peak_mul(2, x.tails)?,
        ],
    )?;
    let construction = checker.max(projection);
    Ok([construction, construction.max(encoding_census)])
}

fn independently_count_transport_peak_census(
    x: SourceTransportPeakOperandsV1,
) -> Result<SourceTransportPeakCensusCostV1, I2paErrorV1> {
    // D root frame visits + N pop/read visits + C child visits/pushes;
    // N=D+C on an accepted complete occurrence census. Keep the unsimplified
    // formula independent of the walk's accumulation implementation.
    let source_records = if x.selected {
        checked_sum(
            "EI80 peak census records",
            [
                transport_peak_mul(2, x.definitions)?,
                x.occurrences,
                transport_peak_mul(2, x.child_edges)?,
                x.entries,
                x.applications,
                x.bindings,
            ],
        )?
    } else {
        0
    };
    let reconstruction_work = if x.selected {
        checked_sum(
            "EI80 peak census work",
            [
                14,
                transport_peak_mul(2, x.entries)?,
                x.applications,
                x.bindings,
            ],
        )?
    } else {
        14
    };
    Ok(SourceTransportPeakCensusCostV1 {
        source_records: transport_peak_mul(2, source_records)?,
        reconstruction_work: transport_peak_mul(2, reconstruction_work)?,
    })
}

pub(super) fn with_source_transport_peak_boundaries(
    mut boundaries: [usize; 11],
    records: [usize; 2],
) -> Result<[usize; 11], I2paErrorV1> {
    // Contract boundaries 4 (exact construction) and 8 (independent comparison).
    for (slot, additional) in [3usize, 7].into_iter().zip(records) {
        boundaries[slot] = checked_sum(
            "EI80 transport stage overlap",
            [boundaries[slot], additional],
        )?;
    }
    Ok(boundaries)
}

pub(super) fn install_source_transport_peak_plan(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    base_boundaries: [usize; 11],
    meter: &mut I2paMeterV1,
) -> Result<[usize; 11], I2paErrorV1> {
    if meter.source_transport_peak_plan.is_some() {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    let operands = source_transport_peak_operands_observed(
        module,
        eligible
            .core
            .predecessor
            .shadow
            .relations
            .constructions
            .len(),
        meter,
    )?;
    let records = source_transport_peak_bound(operands)?;
    let boundaries = with_source_transport_peak_boundaries(base_boundaries, records)?;
    // The complete next-boundary census is authorized before any checker map,
    // coordinate projection, sort, or canonical buffer is constructed.
    for census in boundaries {
        meter.observe_peak(census)?;
    }
    meter.source_transport_peak_plan = Some(SourceTransportPeakPlanV1 {
        operands,
        records,
        independently_reconstructed_records: None,
        phase_bounds: [boundaries[3], boundaries[7]],
        completed_phase_precharges: 0,
    });
    Ok(boundaries)
}

pub(super) fn precharge_source_transport_phase(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    phase: SourceTransportPeakPhaseV1,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    let mut plan = meter
        .source_transport_peak_plan
        .ok_or(I2paErrorV1::ReadinessMismatch)?;
    match phase {
        SourceTransportPeakPhaseV1::Exact => {
            if plan.completed_phase_precharges != 0 {
                return Err(I2paErrorV1::ReadinessMismatch);
            }
            meter.observe_peak(plan.phase_bounds[0])?;
            plan.completed_phase_precharges = 1;
        }
        SourceTransportPeakPhaseV1::Independent => {
            if plan.completed_phase_precharges != 1 {
                return Err(I2paErrorV1::ReadinessMismatch);
            }
            let independent = source_transport_peak_operands_observed(
                module,
                eligible
                    .core
                    .predecessor
                    .shadow
                    .relations
                    .constructions
                    .len(),
                meter,
            )?;
            let records = independently_count_transport_peak_bound(independent)?;
            if independent != plan.operands
                || records != plan.records
                || meter.source_transport_peak_census_cost
                    != independently_count_transport_peak_census(independent)?
            {
                return Err(I2paErrorV1::ReadinessMismatch);
            }
            meter.observe_peak(plan.phase_bounds[1])?;
            plan.independently_reconstructed_records = Some(records);
            plan.completed_phase_precharges = 2;
        }
    }
    meter.source_transport_peak_plan = Some(plan);
    Ok(())
}

/// The independent encoder/census is sequential with transport reconstruction
/// and included in boundary 8. Its callback may use this invariant before any
/// owning scratch is created; cumulative allocation work is not a peak census.
pub(super) fn require_source_transport_independent_peak(
    meter: &I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    match meter.source_transport_peak_plan {
        Some(plan)
            if plan.completed_phase_precharges == 2
                && plan.independently_reconstructed_records == Some(plan.records)
                && plan.phase_bounds[1] <= meter.limits.peak_live_authority_records =>
        {
            Ok(())
        }
        _ => Err(I2paErrorV1::ReadinessMismatch),
    }
}

#[cfg(test)]
mod source_transport_peak_tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::ids::BoundId;
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::source_entry::GeneratedLetBindingV1;
    use cranelift_entity::EntityRef;

    fn shared_source_for_census() -> MonoCatModule {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let leaf = module
            .graph
            .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let root = module.graph.add_node(
            MonoCatNode::CatFanout {
                left: leaf,
                right: leaf,
            },
            SourceAnchor::Synthetic,
        );
        module.definitions.push(MonoCatDefinition {
            name: "transport-peak-census".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        // A raw operand fixture for the census, not a semantically admitted
        // transport. This deliberately proves shared occurrences are retained.
        module.generated_let_bindings.push(GeneratedLetBindingV1 {
            source_owner: BoundId::new(0),
            source: BoundId::new(1),
            binder: BoundId::new(2),
            value: leaf,
            construction: root,
            invocation: root,
            parameter_ordinal: 0,
            uses: Box::new([leaf, root]),
        });
        module
    }

    #[test]
    fn i2pa_transport_peak_census_exact_and_one_short_precharges() {
        let module = shared_source_for_census();
        let mut exact_limits = I2paLimitsV1::default();
        exact_limits.source_records = 10;
        exact_limits.reconstruction_work = 15;
        let mut exact = I2paMeterV1::new(exact_limits);
        let operands = source_transport_peak_operands_observed(&module, 0, &mut exact).unwrap();
        assert_eq!(
            (
                operands.definitions,
                operands.graph_nodes,
                operands.occurrences,
                operands.child_edges,
                operands.binding_uses
            ),
            (1, 2, 3, 2, 2)
        );
        assert_eq!(
            exact.source_transport_peak_census_cost,
            SourceTransportPeakCensusCostV1 {
                source_records: 10,
                reconstruction_work: 15
            }
        );
        assert_eq!(
            independently_count_transport_peak_census(operands).unwrap(),
            SourceTransportPeakCensusCostV1 {
                source_records: 20,
                reconstruction_work: 30
            }
        );
        assert_eq!(source_transport_peak_bound(operands).unwrap(), [23, 23]);
        assert_eq!(
            independently_count_transport_peak_bound(operands).unwrap(),
            [23, 23]
        );

        let mut short_limits = I2paLimitsV1::default();
        short_limits.source_records = 9;
        let mut short = I2paMeterV1::new(short_limits);
        assert!(matches!(
            source_transport_peak_operands_observed(&module, 0, &mut short),
            Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A source records",
                limit: 9
            })
        ));
        assert_eq!(short.counters.source_records, 9);
        assert_eq!(short.source_transport_peak_census_cost.source_records, 9);

        let mut short_limits = I2paLimitsV1::default();
        short_limits.reconstruction_work = 14;
        let mut short = I2paMeterV1::new(short_limits);
        assert!(matches!(
            source_transport_peak_operands_observed(&module, 0, &mut short),
            Err(I2paErrorV1::ResourceLimitExceeded { limit: 14, .. })
        ));
        assert_eq!(short.counters.reconstruction_work, 14);
    }

    #[test]
    fn i2pa_transport_peak_stage_overlap_exact_and_one_short() {
        let mut base = [0; 11];
        base[3] = 100;
        base[7] = 200;
        let adjusted = with_source_transport_peak_boundaries(base, [23, 23]).unwrap();
        assert_eq!(adjusted[3], 123);
        assert_eq!(adjusted[7], 223);
        for i in 0..11 {
            if i != 3 && i != 7 {
                assert_eq!(adjusted[i], base[i]);
            }
        }
        let mut exact_limits = I2paLimitsV1::default();
        exact_limits.peak_live_authority_records = 223;
        let mut exact = I2paMeterV1::new(exact_limits);
        for bound in adjusted {
            exact.observe_peak(bound).unwrap();
        }
        assert_eq!(exact.counters.peak_live_authority_records, 223);
        let mut short_limits = I2paLimitsV1::default();
        short_limits.peak_live_authority_records = 222;
        let mut short = I2paMeterV1::new(short_limits);
        short.observe_peak(adjusted[3]).unwrap();
        assert!(matches!(
            short.observe_peak(adjusted[7]),
            Err(I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A peak live authority records",
                limit: 222,
            })
        ));
        assert_eq!(short.counters.peak_live_authority_records, 123);
    }

    #[test]
    fn i2pa_transport_peak_encoding_census_only_extends_independent_phase() {
        // Logical inventory control: ten serialized application rows make the
        // descriptor/membership census larger than construction scratch.
        let source = SourceTransportPeakOperandsV1 {
            selected: true,
            definitions: 1,
            graph_nodes: 1,
            occurrences: 1,
            roots: 1,
            applications: 10,
            ..SourceTransportPeakOperandsV1::default()
        };
        assert_eq!(source_transport_peak_bound(source).unwrap(), [15, 25]);
        assert_eq!(
            independently_count_transport_peak_bound(source).unwrap(),
            [15, 25]
        );
        let boundaries = with_source_transport_peak_boundaries([100; 11], [15, 25]).unwrap();
        assert_eq!(boundaries[3], 115);
        assert_eq!(boundaries[7], 125);
        let mut limits = I2paLimitsV1::default();
        limits.peak_live_authority_records = 124;
        let mut meter = I2paMeterV1::new(limits);
        meter.observe_peak(boundaries[3]).unwrap();
        assert!(matches!(
            meter.observe_peak(boundaries[7]),
            Err(I2paErrorV1::ResourceLimitExceeded { limit: 124, .. })
        ));
    }

    #[test]
    fn i2pa_transport_peak_absent_preserves_all_canonical_boundaries() {
        let mut module = shared_source_for_census();
        module.generated_let_bindings.clear();
        let mut meter = I2paMeterV1::new(I2paLimitsV1::default());
        let source = source_transport_peak_operands_observed(&module, 0, &mut meter).unwrap();
        assert!(!source.selected);
        assert_eq!(source_transport_peak_bound(source).unwrap(), [0; 2]);
        assert_eq!(
            independently_count_transport_peak_bound(source).unwrap(),
            [0; 2]
        );
        let base = [1, 3, 4, 6, 10, 11, 20, 30, 25, 26, 26];
        assert_eq!(
            with_source_transport_peak_boundaries(base, [0; 2]).unwrap(),
            base
        );
        assert_eq!(
            meter.source_transport_peak_census_cost,
            SourceTransportPeakCensusCostV1 {
                source_records: 0,
                reconstruction_work: 14
            }
        );
    }
}

pub(super) fn source_transport_charge(
    meter: &mut I2paMeterV1,
    work: source_transport::BindingWork,
    amount: usize,
) -> Result<(), I2paErrorV1> {
    use source_transport::BindingWork as W;
    let overflow = || I2paErrorV1::ResourceCounterOverflow("EI80 source transport account");
    let mut next = meter.source_transport_cost;
    let (resource, amount, slot) = match work {
        W::RecordVisit | W::RecordReservation => (
            I2paMeteredResourceV1::SourceRecords,
            amount,
            &mut next.source_records,
        ),
        W::CanonicalByteRead => (
            I2paMeteredResourceV1::SourceCanonicalBytes,
            amount,
            &mut next.source_bytes,
        ),
        W::CanonicalByteWrite => (
            I2paMeteredResourceV1::CanonicalOutputBytes,
            amount,
            &mut next.output_bytes,
        ),
        W::Ordering => (
            I2paMeteredResourceV1::CanonicalOrderingWork,
            sort_work(amount)?,
            &mut next.ordering_work,
        ),
        W::Operation | W::PathMember => (
            I2paMeteredResourceV1::ReconstructionWork,
            amount,
            &mut next.reconstruction_work,
        ),
    };
    *slot = slot.checked_add(amount).ok_or_else(overflow)?;
    if matches!(work, W::RecordReservation) {
        next.reserved_records = next
            .reserved_records
            .checked_add(amount)
            .ok_or_else(overflow)?;
        // Allocation/disposal work remains charged before its effect. Canonical
        // live authority uses the independently reconstructed stage reservation,
        // never this cumulative work/disposal total.
        if meter
            .source_transport_peak_plan
            .is_none_or(|plan| plan.completed_phase_precharges == 0)
        {
            return Err(I2paErrorV1::ReadinessMismatch);
        }
    }
    meter.charge(resource, amount)?;
    meter.source_transport_cost = next;
    Ok(())
}

/// Exact complete-byte comparison operands, independently obtained from the
/// owning adjunct. This covers comparison only, not its source reconstruction.
pub(super) fn independently_count_transport_comparison(
    transport: Option<&[u8]>,
) -> Result<usize, I2paErrorV1> {
    match transport {
        None => Ok(0),
        Some(bytes) => checked_sum("EI80 adjunct comparison", [1, bytes.len()]),
    }
}

pub(super) fn entry_root_charge(
    meter: &mut I2paMeterV1,
    resource: I2paMeteredResourceV1,
    amount: usize,
) -> Result<(), I2paErrorV1> {
    let previous = match resource {
        I2paMeteredResourceV1::SourceCanonicalBytes => meter.entry_root_cost.source,
        I2paMeteredResourceV1::CanonicalOutputBytes => meter.entry_root_cost.output,
        I2paMeteredResourceV1::ReconstructionWork => meter.entry_root_cost.reconstruction,
        _ => return Err(I2paErrorV1::ReadinessMismatch),
    };
    let next = previous
        .checked_add(amount)
        .ok_or(I2paErrorV1::ResourceCounterOverflow("EntryV1 root cost"))?;
    meter.charge(resource, amount)?;
    match resource {
        I2paMeteredResourceV1::SourceCanonicalBytes => meter.entry_root_cost.source = next,
        I2paMeteredResourceV1::CanonicalOutputBytes => meter.entry_root_cost.output = next,
        I2paMeteredResourceV1::ReconstructionWork => meter.entry_root_cost.reconstruction = next,
        _ => unreachable!(),
    }
    Ok(())
}

pub(super) fn entry_root_validate_precharge(
    expected: EntryDerivationModeV1,
    actual: EntryDerivationModeV1,
    domain: &[u8],
    canonical: &[u8],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if expected == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::ReconstructionWork, 1)?;
        if actual != expected {
            return Err(I1Error::EntryDerivationModeMismatch.into());
        }
        entry_root_charge(
            meter,
            I2paMeteredResourceV1::SourceCanonicalBytes,
            checked_sum("EntryV1 root validation", [domain.len(), canonical.len()])?,
        )?;
    }
    Ok(())
}

pub(super) fn entry_root_read(
    mode: EntryDerivationModeV1,
    bytes: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if mode == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::SourceCanonicalBytes, bytes)?;
    }
    Ok(())
}

pub(super) fn entry_root_copy(
    mode: EntryDerivationModeV1,
    bytes: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if mode == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::SourceCanonicalBytes, bytes)?;
        entry_root_charge(meter, I2paMeteredResourceV1::CanonicalOutputBytes, bytes)?;
    }
    Ok(())
}

pub(super) fn entry_root_work(
    mode: EntryDerivationModeV1,
    work: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if mode == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::ReconstructionWork, work)?;
    }
    Ok(())
}

/// Only the new P roots use this scoped meter. The session's stored observer
/// is disabled; it remains the SAME collision-index-owning P session. Temporary
/// remints charge reconstruction work, retained roots split reads and writes.
/// `first_operation_covered` names the existing caller's one-unit mint charge.
pub(super) fn entry_root_mint(
    session: &mut I1Session,
    domain: &'static [u8],
    payload: Vec<u8>,
    meter: &mut I2paMeterV1,
    temporary: bool,
    first_operation_covered: bool,
) -> Result<StableCanonicalIdentityV1, I2paErrorV1> {
    session.mint_with_meter(
        domain,
        payload,
        entry_root_mint_callback(meter, temporary, first_operation_covered),
    )
}

pub(super) fn entry_root_mint_callback(
    meter: &mut I2paMeterV1,
    temporary: bool,
    first_operation_covered: bool,
) -> impl FnMut(AuthorityWorkV1, usize) -> Result<(), I2paErrorV1> + '_ {
    let mut first_operation = true;
    move |kind, amount| {
        if kind == AuthorityWorkV1::Operation && first_operation {
            first_operation = false;
            if first_operation_covered {
                return Ok(());
            }
        }
        let resource = if temporary {
            I2paMeteredResourceV1::ReconstructionWork
        } else {
            match kind {
                AuthorityWorkV1::CanonicalByteRead => I2paMeteredResourceV1::SourceCanonicalBytes,
                AuthorityWorkV1::CanonicalByteWrite => I2paMeteredResourceV1::CanonicalOutputBytes,
                AuthorityWorkV1::Operation => I2paMeteredResourceV1::ReconstructionWork,
                _ => return Err(I2paErrorV1::ReadinessMismatch),
            }
        };
        entry_root_charge(meter, resource, amount)
    }
}

/// Independent successful-return census, reconstructed from the owning fields.
/// No measured counter, forward cost helper, stored formula or mint count is
/// used. Each P session's new roots have distinct fixed domains;
/// a digest collision between unequal roots rejects before this census.
pub(super) fn independently_count_entry_root_cost(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
    frozen: &IndependentReconstructionReportV1,
    v4: &V4CorrespondenceReportV1,
) -> Result<EntryRootCostV1, I2paErrorV1> {
    let mode = eligible.core.identity.mode();
    if mode == EntryDerivationModeV1::Baseline {
        return Ok(EntryRootCostV1::default());
    }
    let e = eligible.identity.canonical_bytes().len();
    let x = exact.identity.canonical_bytes().len();
    let b = binding.identity.canonical_bytes().len();
    let r = reconstruction.identity.canonical_bytes().len();
    let f = frozen.witness.identity.canonical_bytes().len();
    let v = v4.identity.canonical_bytes().len();
    let de = EligibleTopologyRootV1::domain(mode).len();
    let dx = ExactSourceWitnessRootV1::domain(mode).len();
    let db = SourceBehaviorBindingRootV1::domain(mode).len();
    let dr = PrivateI2paReconstructionRootV1::domain(mode).len();
    let df = ReconstructionWitnessRootV1::domain(mode).len();
    let dv = V4CorrespondenceRootV1::domain(mode).len();
    let sum =
        |values: &[usize]| checked_sum("EntryV1 independent root census", values.iter().copied());
    let copies = sum(&[e, e, x, x, b, f, v])?;
    let validations = sum(&[
        de, e, de, e, de, e, dx, x, dx, x, dx, x, db, b, db, b, dr, r, df, f, df, f, dv, v, dv, v,
    ])?;
    let retained_mint_reads = sum(&[dx, x, db, b, dr, r])?;
    let retained_mint_writes = sum(&[x, x, b, b, r, r])?;
    let profile = eligible
        .eligibility_profile
        .identity
        .canonical_bytes()
        .len();
    let core = eligible.core.identity.canonical_bytes().len();
    // Temporary E payload writes, source-field reads, two mint operations,
    // domain+identity hash reads, final/index writes, and two Eq traversals.
    let eligible_remint = sum(&[8, profile, 8, core, profile, core, 3, de, e, e, e, e, e])?;
    // Independent X/B/R encoders and their first mint operation are already
    // counted by the existing P reconstruction contract.
    let expected_mints = sum(&[dx, x, x, x, 1, db, b, b, b, 1, dr, r, r, r, 1])?;
    let structural_comparisons = sum(&[e, e, e, x, x, x, x, b, b, f, v, r])?;
    Ok(EntryRootCostV1 {
        source: sum(&[validations, copies, copies, retained_mint_reads])?,
        output: sum(&[copies, retained_mint_writes])?,
        reconstruction: sum(&[
            13,
            3,
            6,
            eligible_remint,
            expected_mints,
            structural_comparisons,
        ])?,
    })
}
