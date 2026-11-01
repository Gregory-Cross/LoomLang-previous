//! PROPOSED: K2 optional same-layout owned/known-empty birth facts.
//! Both cuts remain attached to their actual publication snapshots. No cut is
//! transported, normalized, commuted, chosen by a caller, or inserted as owner.
use super::{
    KnownEmptyConstructionMarker, KnownEmptyConstructionsAnalysis,
    analyze_known_empty_constructions,
};
use crate::lir::ids::LirFunctionId;
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::{ConstructorPublication, ConstructorPublicationState};
use crate::lir::provenance::{CleanupAction, ProvenanceError};
use anyhow::{Result, anyhow};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedConstructorSourceOrder {
    OwnedThenEmpty,
    EmptyThenOwned,
}
struct SourcePair {
    owned: usize,
    empty: usize,
    marker: usize,
    owned_instruction_ordinal: usize,
    empty_instruction_ordinal: usize,
}
/// One immutable K1backing retained once; pair indices do not clone authority.
pub struct MixedConstructorOriginsAnalysis<'p> {
    source: KnownEmptyConstructionsAnalysis<'p>,
    pairs: Vec<SourcePair>,
    unavailable: Vec<String>,
}
impl<'p> MixedConstructorOriginsAnalysis<'p> {
    pub fn function(&self) -> LirFunctionId {
        self.source.sources.function()
    }
    pub fn pair_count(&self) -> usize {
        self.pairs.len()
    }
    pub fn known_empty_marker_count(&self) -> usize {
        self.source.marker_count()
    }
    pub fn publications(&self) -> &[ConstructorPublication] {
        self.source.sources.publications()
    }
    pub fn ordinary_validation_refuses(&self) -> Option<ProvenanceError> {
        self.source.ordinary_validation_refuses()
    }
    pub fn unavailable(&self) -> &[String] {
        &self.unavailable
    }
    pub fn final_cleanup(&self) -> Option<Vec<CleanupAction>> {
        self.source.sources.final_cleanup()
    }
    pub fn pair<'a>(&'a self, index: usize) -> Option<MixedConstructorOriginsPair<'a, 'p>> {
        Some(MixedConstructorOriginsPair {
            source: &self.source,
            indices: self.pairs.get(index)?,
        })
    }
    pub fn join_examined(&self) -> bool {
        false
    }
    pub fn marker_transport_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
/// A view of two distinct local births, not one merged semantic group or plan.
/// Repeated views refer to the same source facts; none is affine custody.
pub struct MixedConstructorOriginsPair<'a, 'p> {
    source: &'a KnownEmptyConstructionsAnalysis<'p>,
    indices: &'a SourcePair,
}
impl MixedConstructorOriginsPair<'_, '_> {
    pub fn owned_source(&self) -> &ConstructorPublication {
        &self.source.sources.publications()[self.indices.owned]
    }
    pub fn empty_source(&self) -> &ConstructorPublication {
        &self.source.sources.publications()[self.indices.empty]
    }
    pub fn marker(&self) -> KnownEmptyConstructionMarker<'_> {
        // SOURCE: only K1's actual issued-marker accessor constructs the view.
        self.source
            .marker(self.indices.marker)
            .expect("checked K1 marker")
    }
    pub fn owned_instruction_ordinal(&self) -> usize {
        self.indices.owned_instruction_ordinal
    }
    pub fn empty_instruction_ordinal(&self) -> usize {
        self.indices.empty_instruction_ordinal
    }
    pub fn source_order(&self) -> MixedConstructorSourceOrder {
        if self.indices.owned_instruction_ordinal < self.indices.empty_instruction_ordinal {
            MixedConstructorSourceOrder::OwnedThenEmpty
        } else {
            MixedConstructorSourceOrder::EmptyThenOwned
        }
    }
    /// Actual acquisition/replacement cut at OWNED publication, not chronology.
    pub fn owned_cut_at_birth(&self) -> usize {
        self.owned_source().position().expect("recorded owned cut")
    }
    /// Actual zero-width cut at EMPTY publication; never advanced to another cut.
    pub fn empty_cut_at_birth(&self) -> usize {
        self.marker().position()
    }
}
fn recorded_owned(p: &ConstructorPublication) -> bool {
    p.state() == ConstructorPublicationState::RecordedOwnedSource
        && p.problems().is_empty()
        && p.whole_owner().is_some()
        && !p.owners().is_empty()
        && p.bundle().is_some()
        && p.position().is_some()
        && p.active_roots_preserved()
}
/// Optional initial semantic-entry observation only. Exact source validation and
/// the seven-condition empty issuer remain K1's; no ordinary caller is added.
pub fn analyze_mixed_constructor_origins(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<MixedConstructorOriginsAnalysis<'_>> {
    let source = analyze_known_empty_constructions(module, id)?;
    let function = module
        .functions
        .get(id)
        .ok_or_else(|| anyhow!("K2function missing"))?;
    let entry = function
        .entry_block
        .ok_or_else(|| anyhow!("K2entry missing"))?;
    let ordinals = function.blocks[entry]
        .instructions
        .iter()
        .copied()
        .enumerate()
        .map(|(ordinal, instruction)| (instruction, ordinal))
        .collect::<HashMap<_, _>>();
    let mut pairs = Vec::new();
    let mut unavailable = Vec::new();
    if source.marker_count() == 0 {
        unavailable.push("K2Unavailable: no direct known-empty managed construction".into());
    }
    for (marker_index, &empty_index) in source.rows.iter().enumerate() {
        let marker = source.marker(marker_index).expect("K1issued marker");
        let empty = &source.sources.publications()[empty_index];
        let mut matched = false;
        for (owned_index, owned) in source.sources.publications().iter().enumerate() {
            if !recorded_owned(owned)
                || owned.layout() != marker.layout()
                || owned.function() != id
                || owned.block() != entry
                || empty.function() != id
                || empty.block() != entry
            {
                continue;
            }
            let owned_ordinal = *ordinals
                .get(&owned.instruction())
                .ok_or_else(|| anyhow!("K2owned birth is not in actual entry"))?;
            let empty_ordinal = *ordinals
                .get(&marker.instruction())
                .ok_or_else(|| anyhow!("K2empty birth is not in actual entry"))?;
            if owned_ordinal == empty_ordinal {
                return Err(anyhow!("K2owned and empty share a birth"));
            }
            // SOURCE: both references come from this one checked backing. The
            // marker is never rebuilt from a layout/tag/position/parent atom.
            pairs.push(SourcePair {
                owned: owned_index,
                empty: empty_index,
                marker: marker_index,
                owned_instruction_ordinal: owned_ordinal,
                empty_instruction_ordinal: empty_ordinal,
            });
            matched = true;
        }
        if !matched {
            unavailable.push(format!(
                "K2Unavailable: empty birth {:?} has no same-layout recorded-owned source",
                marker.instruction()
            ));
        }
    }
    Ok(MixedConstructorOriginsAnalysis {
        source,
        pairs,
        unavailable,
    })
}
