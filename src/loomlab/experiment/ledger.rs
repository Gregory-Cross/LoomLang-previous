use crate::loomlab::fingerprint::{
    StableCatalogHash, StableProblemHash, StableResearchEventHash, StableToolConfigFingerprint,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResearchEventKind {
    RepresentationGraphBuilt,
    MetricObserved,
    DecisionExperimentCompleted,
    CounterexampleFound,
    PolicyProposed,
    PolicyFrozen,
    SealedEvaluationCompleted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResearchEvent {
    pub schema_version: u32,
    pub kind: ResearchEventKind,
    pub content_hash: StableResearchEventHash,
    pub parents: Box<[StableResearchEventHash]>,
    pub tool_config: StableToolConfigFingerprint,
    pub problem: StableProblemHash,
    pub catalog: StableCatalogHash,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ResearchLedger {
    pub events: Vec<ResearchEvent>,
}

impl ResearchLedger {
    /// Implements `impl:LAB-RESEARCH-LEDGER`.
    pub fn append(
        &mut self,
        kind: ResearchEventKind,
        parents: Vec<StableResearchEventHash>,
        tool_config: StableToolConfigFingerprint,
        problem: StableProblemHash,
        catalog: StableCatalogHash,
        semantic_payload: &str,
    ) -> StableResearchEventHash {
        let mut canonical_parents = parents;
        canonical_parents.sort_unstable();
        let mut writer = crate::loomlab::fingerprint::writer("loom.lab.research-event");
        writer.write_u64(kind as u64);
        tool_config.0.write_canonical(&mut writer);
        problem.0.write_canonical(&mut writer);
        catalog.0.write_canonical(&mut writer);
        writer.write_len(canonical_parents.len());
        for parent in &canonical_parents {
            parent.0.write_canonical(&mut writer);
        }
        writer.write_str(semantic_payload);
        let content_hash = StableResearchEventHash(writer.finish());
        self.events.push(ResearchEvent {
            schema_version: 1,
            kind,
            content_hash,
            parents: canonical_parents.into_boxed_slice(),
            tool_config,
            problem,
            catalog,
        });
        content_hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::fingerprint::{StableFingerprint, semantic_identity};

    #[test]
    fn research_ledger_hashes_semantic_content_and_parent_order_canonically() {
        let tool = StableToolConfigFingerprint(semantic_identity("test.tool", "v1"));
        let problem = StableProblemHash(semantic_identity("test.problem", "p"));
        let catalog = StableCatalogHash(semantic_identity("test.catalog", "c"));
        let left_parent = StableResearchEventHash(StableFingerprint([1, 0, 0, 0]));
        let right_parent = StableResearchEventHash(StableFingerprint([2, 0, 0, 0]));
        let mut left = ResearchLedger::default();
        let left_hash = left.append(
            ResearchEventKind::DecisionExperimentCompleted,
            vec![left_parent, right_parent],
            tool,
            problem,
            catalog,
            "experiment",
        );
        let mut right = ResearchLedger::default();
        let right_hash = right.append(
            ResearchEventKind::DecisionExperimentCompleted,
            vec![right_parent, left_parent],
            tool,
            problem,
            catalog,
            "experiment",
        );
        assert_eq!(left_hash, right_hash);
        assert_eq!(left.events[0].parents, right.events[0].parents);
    }
}
