//! Staged K04 declarations for the existing S0 same-variant proof only.
//! This is not K03 refinement or conditional custody. In particular, a valid
//! declaration never grants a payload read, acquires a leaf, or admits a mixed
//! variant cleanup. The lowerer does not emit declarations in this part.

use super::{
    LocalSumCleanupMemo, OwnershipAtomOrigin, OwnershipAtomSource, ValueBundleRecord,
    local_sum_cleanup_in,
};
use crate::lir::function::{BlockOrigin, LirFunction, ValueDefinition};
use crate::lir::ids::ValueBundleId;
use crate::lir::module::LirModule;
use anyhow::{Result, anyhow};
use std::collections::HashSet;

fn invalid(declaration: usize, reason: &str) -> anyhow::Error {
    anyhow!("P3SameVariantSumPhi[{declaration}]: {reason}")
}

fn checked_bundle(
    function: &LirFunction,
    bundle: ValueBundleId,
    declaration: usize,
) -> Result<&ValueBundleRecord> {
    let provenance = &function.ownership_provenance;
    let record = provenance
        .bundles
        .get(bundle)
        .ok_or_else(|| invalid(declaration, "bundle is absent"))?;
    if record.values.is_empty()
        || record
            .values
            .iter()
            .any(|value| function.values.get(*value).is_none())
        || record
            .ownership_atom
            .expand()
            .is_none_or(|atom| provenance.atoms.get(atom).is_none())
    {
        return Err(invalid(declaration, "bundle lacks an exact tag and owner"));
    }
    Ok(record)
}

// The new declaration can make an otherwise unqueried S0 bundle a proof root.
// Check its function's reference closure once before entering the existing S0
// helper, whose structural-LIR prerequisites are otherwise inherited.
fn validate_references(module: &LirModule, function: &LirFunction) -> Result<()> {
    let provenance = &function.ownership_provenance;
    for (_, bundle) in provenance.bundles.iter() {
        if bundle
            .values
            .iter()
            .any(|value| function.values.get(*value).is_none())
            || bundle
                .ownership_atom
                .expand()
                .is_some_and(|atom| provenance.atoms.get(atom).is_none())
        {
            return Err(invalid(0, "core bundle reference is absent"));
        }
    }
    for (id, value) in function.values.iter() {
        let present = match value.definition {
            ValueDefinition::BlockParameter { block, index } => {
                function
                    .blocks
                    .get(block)
                    .and_then(|block| block.params.get(usize::from(index)))
                    == Some(&id)
            }
            ValueDefinition::InstructionResult { instruction, index } => {
                function
                    .instructions
                    .get(instruction)
                    .and_then(|instruction| instruction.results.get(usize::from(index)))
                    == Some(&id)
            }
            ValueDefinition::OwnershipAlias { retain, source } => {
                function.instructions.get(retain).is_some() && function.values.get(source).is_some()
            }
        };
        if !present {
            return Err(invalid(0, "core SSA definition is absent or inconsistent"));
        }
    }
    for (_, atom) in provenance.atoms.iter() {
        if let OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::SumConstruction { layout, .. },
            ..
        } = atom.origin
            && module
                .materialized_sum_layouts
                .get(layout)
                .is_none_or(|layout| layout.variant_regions.len() != 2)
        {
            return Err(invalid(0, "core sum layout is absent or non-binary"));
        }
    }
    for (_, phi) in provenance.phis.iter() {
        for incoming in &phi.incoming {
            if provenance.atoms.get(incoming.atom).is_none()
                || function.blocks.get(incoming.edge.source).is_none()
            {
                return Err(invalid(0, "core phi reference is absent"));
            }
        }
    }
    Ok(())
}

/// Invoked only after the existing ownership/frame checks. An empty declaration
/// table is a no-op. Existing structural LIR, layout and provenance checks stay
/// prerequisites; this routine independently binds the newly supplied map.
pub(crate) fn validate_same_variant_sum_phis(
    module: &LirModule,
    function: &LirFunction,
) -> Result<()> {
    let provenance = &function.ownership_provenance;
    if provenance.same_variant_sum_phis.is_empty() {
        return Ok(());
    }
    validate_references(module, function)?;
    let mut memo = LocalSumCleanupMemo::default();
    let mut declared_groups = HashSet::new();
    for (index, declaration) in provenance.same_variant_sum_phis.iter().enumerate() {
        let bundle = checked_bundle(function, declaration.bundle, index)?;
        let tag = bundle.values[0];
        let atom = bundle.ownership_atom.expand().unwrap();
        if !declared_groups.insert((tag, atom)) {
            return Err(invalid(index, "group is declared more than once"));
        }
        let ValueDefinition::BlockParameter { block, .. } = function.values[tag].definition else {
            return Err(invalid(index, "result tag is not a block parameter"));
        };
        if function.entry_block == Some(block) {
            return Err(invalid(index, "entry parameters are not CFG phis"));
        }
        let destination = function
            .blocks
            .get(block)
            .ok_or_else(|| invalid(index, "result block is absent"))?;
        if matches!(destination.origin, BlockOrigin::OwnershipTrampoline { .. }) {
            return Err(invalid(
                index,
                "this staged map requires direct semantic edges",
            ));
        }
        let Some((proved, layout, variant)) =
            local_sum_cleanup_in(module, function, tag, atom, &mut memo)
                .map_err(|reason| invalid(index, &reason))?
        else {
            return Err(invalid(index, "result lacks S0 construction lineage"));
        };
        if provenance.bundles.get(proved) != Some(bundle) {
            return Err(invalid(index, "result is not the exact proved group"));
        }
        // The index is built once, in block and successor-ordinal order. Rc
        // snapshots share immutable argument storage across recursive proofs.
        let predecessors = memo.predecessors_of(function, block);
        if predecessors.is_empty() || declaration.incoming.len() != predecessors.len() {
            return Err(invalid(index, "predecessor map is incomplete"));
        }
        for (incoming, (edge, arguments)) in declaration.incoming.iter().zip(predecessors.iter()) {
            if function.blocks.get(edge.source).is_none_or(|source| {
                matches!(source.origin, BlockOrigin::OwnershipTrampoline { .. })
            }) {
                return Err(invalid(
                    index,
                    "this staged map requires direct semantic edges",
                ));
            }
            if incoming.edge != *edge {
                return Err(invalid(index, "predecessor map is not exact and ordered"));
            }
            let source = checked_bundle(function, incoming.bundle, index)?;
            let source_tag = source.values[0];
            let source_atom = source.ownership_atom.expand().unwrap();
            let Some((proved_source, source_layout, source_variant)) =
                local_sum_cleanup_in(module, function, source_tag, source_atom, &mut memo)
                    .map_err(|reason| invalid(index, &reason))?
            else {
                return Err(invalid(index, "predecessor lacks S0 construction lineage"));
            };
            if provenance.bundles.get(proved_source) != Some(source)
                || source_layout != layout
                || source_variant != variant
                || incoming.variant != source_variant
                || source.values.len() != bundle.values.len()
            {
                return Err(invalid(
                    index,
                    "predecessor alternative or complete group differs",
                ));
            }
            // Check every lane, including inactive lanes. Only reading the tag
            // or selecting the first owner cannot establish this correlation.
            for (destination, source) in bundle.values.iter().zip(&source.values) {
                let expected = match function.values[*destination].definition {
                    ValueDefinition::BlockParameter {
                        block: owner,
                        index: parameter,
                    } if owner == block => arguments.get(usize::from(parameter)).copied(),
                    _ if arguments.contains(destination) => {
                        return Err(invalid(index, "retained lane is passed independently"));
                    }
                    _ => Some(*destination),
                };
                if expected != Some(*source) {
                    return Err(invalid(
                        index,
                        "tag and payload do not share the exact edge tuple",
                    ));
                }
            }
        }
    }
    Ok(())
}
