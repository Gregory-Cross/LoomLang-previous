use crate::loomlab::atomic_metric::{
    SanitizedDecisionPolicy, sanitized_grammar_manifest, sanitized_policies,
};
use crate::loomlab::experiment::{
    DiscoveryFoldManifest, SanitizedPolicyRunResult, b3r_executor_semantics_id,
    b3r_work_contract_id, build_discovery_fold_manifest,
};
use crate::loomlab::fingerprint::{
    StableB3rCertificateRoot, StableB3rCompleteManifestHash, StableB3rExperimentHash,
    StableB3rInstanceShardHash, StableB3rLedgerRoot, StableB3rPolicyAuditHash,
    StableB3rRunRecordHash, StableB3rSemanticBundleRoot, StableB3rSummaryHash, StableCorpusHash,
    StableExecutorSemanticsId, StableFoldManifestHash, StableMetricContractHash,
    StableMetricRegistryFingerprint, StablePolicyFingerprint, StablePolicyGrammarManifestHash,
    StablePolicyInvarianceAuditHash, StablePolicySelectionProfileHash, StableProblemHash,
    StableSanitizedRunHash, StableWorkContractId, semantic_identity, writer,
};
use crate::loomlab::tsp::{CorpusPartition, TspCorpusConfig, load_for_induction};
use serde::{Deserialize, Serialize};

pub const B3R_EVIDENCE_BUNDLE_SCHEMA_V2: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rManifestInstanceV2 {
    pub ordinal: u32,
    pub problem: StableProblemHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rExperimentManifestV2 {
    pub schema_version: u32,
    pub grammar_manifest_hash: StablePolicyGrammarManifestHash,
    pub metric_registry_hash: StableMetricRegistryFingerprint,
    pub metric_contract_hash: StableMetricContractHash,
    pub corpus_hash: StableCorpusHash,
    pub fold_manifest_hash: StableFoldManifestHash,
    pub quality_profile_hash: StablePolicySelectionProfileHash,
    pub executor_semantics_id: StableExecutorSemanticsId,
    pub work_contract_id: StableWorkContractId,
    pub ordered_instances: Box<[B3rManifestInstanceV2]>,
    pub ordered_policies: Box<[StablePolicyFingerprint]>,
    pub experiment_hash: StableB3rExperimentHash,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rNullBaselineSummaryV2 {
    pub metric_only_preserves: u64,
    pub null_only_preserves: u64,
    pub both_preserve: u64,
    pub neither_preserves: u64,
    pub decisions_changed_from_null: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rRunSummaryV2 {
    pub fold: u8,
    pub completed: bool,
    pub budget_exhausted: bool,
    pub dead_end: bool,
    pub optimal: bool,
    pub tour_cost: Option<u64>,
    pub optimal_cost: u64,
    pub regret_excess_cost: Option<u64>,
    pub regret_optimal_cost: Option<u64>,
    pub deterministic_work: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub secondary_activations: u64,
    pub secondary_action_changes: u64,
    pub total_top_tier_members: u64,
    pub decision_count: u64,
    pub maximum_top_tier_size: u16,
    pub tie_break_reliance: u64,
    pub counterfactual_null: B3rNullBaselineSummaryV2,
}

/// Explicit v2 ledger record. `record` preserves the complete accepted B3r-v1
/// run evidence; the primitive summary is independently checked against it and
/// supports bounded-memory replay.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizedPolicyRunResultV2 {
    pub schema_version: u32,
    pub policy: StablePolicyFingerprint,
    pub problem: StableProblemHash,
    pub run_hash: StableSanitizedRunHash,
    pub record_hash: StableB3rRunRecordHash,
    pub summary: B3rRunSummaryV2,
    pub record: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rInstanceShardV2 {
    pub schema_version: u32,
    pub experiment_hash: StableB3rExperimentHash,
    pub instance_ordinal: u32,
    pub instance_fingerprint: StableProblemHash,
    pub ordered_runs: Box<[SanitizedPolicyRunResultV2]>,
    pub shard_hash: StableB3rInstanceShardHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rPolicyAuditShardV2 {
    pub schema_version: u32,
    pub experiment_hash: StableB3rExperimentHash,
    pub policy: StablePolicyFingerprint,
    pub audit_hash: StablePolicyInvarianceAuditHash,
    pub audit_record: serde_json::Value,
    pub shard_hash: StableB3rPolicyAuditHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rCertificateV2 {
    pub schema_version: u32,
    pub experiment_hash: StableB3rExperimentHash,
    pub policy: StablePolicyFingerprint,
    pub ordered_run_hashes: Box<[StableSanitizedRunHash]>,
    pub certificate_hash: StableB3rCertificateRoot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rCompleteManifestV2 {
    pub schema_version: u32,
    pub experiment_hash: StableB3rExperimentHash,
    pub ordered_shard_hashes: Box<[StableB3rInstanceShardHash]>,
    pub ledger_root: StableB3rLedgerRoot,
    pub ordered_audit_hashes: Box<[StableB3rPolicyAuditHash]>,
    pub audit_root: StableB3rLedgerRoot,
    pub summary_hash: StableB3rSummaryHash,
    pub frontier_certificate_root: StableB3rCertificateRoot,
    pub semantic_bundle_root: StableB3rSemanticBundleRoot,
    pub manifest_hash: StableB3rCompleteManifestHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rEvidenceBundleV2 {
    pub schema_version: u32,
    pub experiment: B3rExperimentManifestV2,
    pub complete: Option<B3rCompleteManifestV2>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum B3rEvidenceBundleError {
    #[error("B3r v2 corpus or manifest identity mismatch")]
    Manifest,
    #[error("B3r v2 policy or run identity mismatch")]
    Run,
    #[error("B3r v2 canonical serialization failed")]
    Serialization,
}

pub fn build_b3r_experiment_manifest_v2(
    config: &TspCorpusConfig,
) -> Result<(B3rExperimentManifestV2, DiscoveryFoldManifest), B3rEvidenceBundleError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| B3rEvidenceBundleError::Manifest)?;
    let folds =
        build_discovery_fold_manifest(config).map_err(|_| B3rEvidenceBundleError::Manifest)?;
    let grammar = sanitized_grammar_manifest();
    let policies = sanitized_policies();
    let mut manifest = B3rExperimentManifestV2 {
        schema_version: B3R_EVIDENCE_BUNDLE_SCHEMA_V2,
        grammar_manifest_hash: grammar.manifest_hash,
        metric_registry_hash: grammar.metric_registry_hash,
        metric_contract_hash: grammar.semantic_contract_hash,
        corpus_hash: corpus.identity.corpus_hash,
        fold_manifest_hash: folds.manifest_hash,
        quality_profile_hash: grammar.selection_profile.stable_hash,
        executor_semantics_id: b3r_executor_semantics_id(),
        work_contract_id: b3r_work_contract_id(),
        ordered_instances: corpus
            .instances
            .iter()
            .enumerate()
            .map(|(ordinal, instance)| B3rManifestInstanceV2 {
                ordinal: u32::try_from(ordinal).expect("bounded discovery corpus"),
                problem: instance.problem_hash,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        ordered_policies: policies
            .iter()
            .map(|policy| policy.fingerprint().expect("sanitized grammar policy"))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        experiment_hash: StableB3rExperimentHash(semantic_identity(
            "loomlab.b3r.experiment-manifest.v2",
            "pending",
        )),
    };
    manifest.experiment_hash = experiment_manifest_hash_v2(&manifest);
    Ok((manifest, folds))
}

pub fn wrap_sanitized_run_v2(
    policy: &SanitizedDecisionPolicy,
    run: &SanitizedPolicyRunResult,
) -> Result<SanitizedPolicyRunResultV2, B3rEvidenceBundleError> {
    let policy = policy
        .fingerprint()
        .map_err(|_| B3rEvidenceBundleError::Run)?;
    let record = serde_json::to_value(run).map_err(|_| B3rEvidenceBundleError::Serialization)?;
    let record_hash = canonical_json_hash("loomlab.b3r.run-record.v2", &record)?;
    Ok(SanitizedPolicyRunResultV2 {
        schema_version: B3R_EVIDENCE_BUNDLE_SCHEMA_V2,
        policy,
        problem: run.problem,
        run_hash: run.policy_bundle_hash,
        record_hash: StableB3rRunRecordHash(record_hash),
        summary: B3rRunSummaryV2 {
            fold: run.fold.0,
            completed: run.completed,
            budget_exhausted: run.budget_exhausted,
            dead_end: run.dead_end,
            optimal: run.optimal,
            tour_cost: run.tour_cost,
            optimal_cost: run.optimal_cost,
            regret_excess_cost: run.regret.map(|regret| regret.excess_cost),
            regret_optimal_cost: run.regret.map(|regret| regret.optimal_cost.get()),
            deterministic_work: run.work.deterministic_total().0,
            cache_hits: run.cache_hits,
            cache_misses: run.cache_misses,
            secondary_activations: run.secondary_activations,
            secondary_action_changes: run.secondary_action_changes,
            total_top_tier_members: run.total_top_tier_members,
            decision_count: run.decision_count,
            maximum_top_tier_size: run.maximum_top_tier_size,
            tie_break_reliance: run.tie_break_reliance,
            counterfactual_null: B3rNullBaselineSummaryV2 {
                metric_only_preserves: run.counterfactual_null.metric_only_preserves,
                null_only_preserves: run.counterfactual_null.null_only_preserves,
                both_preserve: run.counterfactual_null.both_preserve,
                neither_preserves: run.counterfactual_null.neither_preserves,
                decisions_changed_from_null: run.counterfactual_null.decisions_changed_from_null,
            },
        },
        record,
    })
}

pub fn experiment_manifest_hash_v2(manifest: &B3rExperimentManifestV2) -> StableB3rExperimentHash {
    let mut hash = writer("loomlab.b3r.experiment-manifest.v2");
    hash.write_u32(manifest.schema_version);
    manifest.grammar_manifest_hash.0.write_canonical(&mut hash);
    manifest.metric_registry_hash.0.write_canonical(&mut hash);
    manifest.metric_contract_hash.0.write_canonical(&mut hash);
    manifest.corpus_hash.0.write_canonical(&mut hash);
    manifest.fold_manifest_hash.0.write_canonical(&mut hash);
    manifest.quality_profile_hash.0.write_canonical(&mut hash);
    manifest.executor_semantics_id.0.write_canonical(&mut hash);
    manifest.work_contract_id.0.write_canonical(&mut hash);
    hash.write_u64(manifest.ordered_instances.len() as u64);
    for instance in manifest.ordered_instances.iter() {
        hash.write_u32(instance.ordinal);
        instance.problem.0.write_canonical(&mut hash);
    }
    hash.write_u64(manifest.ordered_policies.len() as u64);
    for policy in manifest.ordered_policies.iter() {
        policy.0.write_canonical(&mut hash);
    }
    StableB3rExperimentHash(hash.finish())
}

fn canonical_json_hash(
    domain: &'static str,
    value: &serde_json::Value,
) -> Result<crate::loomlab::fingerprint::StableFingerprint, B3rEvidenceBundleError> {
    let bytes = serde_json::to_vec(value).map_err(|_| B3rEvidenceBundleError::Serialization)?;
    let mut hash = writer(domain);
    hash.write_u64(bytes.len() as u64);
    hash.write_str(std::str::from_utf8(&bytes).map_err(|_| B3rEvidenceBundleError::Serialization)?);
    Ok(hash.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b3r_v2_experiment_manifest_is_deterministic_and_complete() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let (left, _) = build_b3r_experiment_manifest_v2(&config).unwrap();
        let (right, _) = build_b3r_experiment_manifest_v2(&config).unwrap();
        assert_eq!(left, right);
        assert_eq!(left.schema_version, 2);
        assert_eq!(left.ordered_instances.len(), 200);
        assert_eq!(
            left.ordered_policies.len(),
            sanitized_grammar_manifest().policy_count as usize
        );
        assert_eq!(left.experiment_hash, experiment_manifest_hash_v2(&left));
    }
}
