use crate::loomlab::atomic_metric::ExecutorBudget;
use crate::loomlab::atomic_metric::{
    SanitizedDecisionPolicy, sanitized_grammar_manifest, sanitized_policies,
};
use crate::loomlab::experiment::{
    B3rExecutionProvenance, B3rPhysicalEvaluationConfig, B3rProgressLog, DiscoveryFoldManifest,
    SanitizedPolicyEvaluationError, SanitizedPolicyRunResult, b3r_executor_semantics_id,
    b3r_work_contract_id, build_discovery_fold_manifest,
    evaluate_sanitized_policy_instance_batches,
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
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum B3rAttemptTerminationV2 {
    Running,
    Completed,
    Interrupted,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rExecutionAttemptV2 {
    pub schema_version: u32,
    pub attempt_ordinal: u32,
    pub experiment_hash: StableB3rExperimentHash,
    pub schedule_version: u32,
    pub requested_workers: u16,
    pub verified_shards_at_start: u32,
    pub new_shards_published: u32,
    pub retained_shard_count: u32,
    pub estimated_retained_evidence_bytes: u64,
    pub peak_instance_shard_bytes: u64,
    pub process_id: u32,
    pub host: String,
    pub target: String,
    pub toolchain: String,
    pub started_unix_millis: u128,
    pub finished_unix_millis: Option<u128>,
    pub resume_reason: String,
    pub termination: B3rAttemptTerminationV2,
}

pub struct EvidenceBundleWriterLock {
    file: File,
}

pub struct B3rEvidenceBundleWriterV2 {
    root: PathBuf,
    pub manifest: B3rExperimentManifestV2,
    pub folds: DiscoveryFoldManifest,
    _lock: EvidenceBundleWriterLock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum B3rEvidenceBundleError {
    #[error("B3r v2 corpus or manifest identity mismatch")]
    Manifest,
    #[error("B3r v2 policy or run identity mismatch")]
    Run,
    #[error("B3r v2 canonical serialization failed")]
    Serialization,
    #[error("B3r v2 evidence bundle I/O failed")]
    Io,
    #[error("another B3r v2 writer already owns this bundle")]
    WriterLocked,
    #[error("B3r v2 published shard is invalid")]
    InvalidPublishedShard,
    #[error("B3r v2 shard sequence is non-contiguous")]
    NonContiguousShardSequence,
}

impl B3rEvidenceBundleWriterV2 {
    pub fn open(
        root: impl AsRef<Path>,
        config: &TspCorpusConfig,
    ) -> Result<Self, B3rEvidenceBundleError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join("shards")).map_err(|_| B3rEvidenceBundleError::Io)?;
        fs::create_dir_all(root.join("audits")).map_err(|_| B3rEvidenceBundleError::Io)?;
        fs::create_dir_all(root.join("attempts")).map_err(|_| B3rEvidenceBundleError::Io)?;
        let (manifest, folds) = build_b3r_experiment_manifest_v2(config)?;
        let lock = EvidenceBundleWriterLock::acquire(root.join("writer.lock"), &manifest)?;
        quarantine_temporary_files(&root)?;
        publish_json_immutable(&root.join("experiment-manifest.json"), &manifest)?;
        let stored: B3rExperimentManifestV2 = read_json(&root.join("experiment-manifest.json"))?;
        if stored != manifest || experiment_manifest_hash_v2(&stored) != stored.experiment_hash {
            return Err(B3rEvidenceBundleError::Manifest);
        }
        Ok(Self {
            root,
            manifest,
            folds,
            _lock: lock,
        })
    }

    pub fn open_scoped(
        root: impl AsRef<Path>,
        config: &TspCorpusConfig,
        ordered_problems: &[StableProblemHash],
        policies: &[SanitizedDecisionPolicy],
    ) -> Result<Self, B3rEvidenceBundleError> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join("shards")).map_err(|_| B3rEvidenceBundleError::Io)?;
        fs::create_dir_all(root.join("audits")).map_err(|_| B3rEvidenceBundleError::Io)?;
        fs::create_dir_all(root.join("attempts")).map_err(|_| B3rEvidenceBundleError::Io)?;
        let (manifest, folds) =
            build_b3r_experiment_manifest_scope_v2(config, ordered_problems, policies)?;
        let lock = EvidenceBundleWriterLock::acquire(root.join("writer.lock"), &manifest)?;
        quarantine_temporary_files(&root)?;
        publish_json_immutable(&root.join("experiment-manifest.json"), &manifest)?;
        Ok(Self {
            root,
            manifest,
            folds,
            _lock: lock,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn verified_instance_prefix(
        &self,
    ) -> Result<Box<[StableB3rInstanceShardHash]>, B3rEvidenceBundleError> {
        let mut published = std::collections::BTreeMap::<u32, PathBuf>::new();
        for entry in
            fs::read_dir(self.root.join("shards")).map_err(|_| B3rEvidenceBundleError::Io)?
        {
            let path = entry.map_err(|_| B3rEvidenceBundleError::Io)?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("ledger") {
                continue;
            }
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or(B3rEvidenceBundleError::InvalidPublishedShard)?;
            let ordinal = parse_instance_shard_ordinal(name)
                .ok_or(B3rEvidenceBundleError::InvalidPublishedShard)?;
            if published.insert(ordinal, path).is_some() {
                return Err(B3rEvidenceBundleError::InvalidPublishedShard);
            }
        }
        let mut prefix = Vec::new();
        for expected in self.manifest.ordered_instances.iter() {
            let Some(path) = published.remove(&expected.ordinal) else {
                if !published.is_empty() {
                    return Err(B3rEvidenceBundleError::NonContiguousShardSequence);
                }
                break;
            };
            if path != self.instance_shard_path(expected.ordinal, expected.problem) {
                return Err(B3rEvidenceBundleError::InvalidPublishedShard);
            }
            let shard: B3rInstanceShardV2 = read_json(&path)?;
            verify_instance_shard_v2(&self.manifest, &shard)?;
            prefix.push(shard.shard_hash);
        }
        if !published.is_empty() {
            return Err(B3rEvidenceBundleError::NonContiguousShardSequence);
        }
        Ok(prefix.into_boxed_slice())
    }

    pub fn evaluate_missing_instance_shards(
        &self,
        config: &TspCorpusConfig,
        budget: ExecutorBudget,
        physical: B3rPhysicalEvaluationConfig,
        progress: B3rProgressLog,
    ) -> Result<B3rExecutionProvenance, B3rEvidenceBundleError> {
        self.evaluate_missing_instance_shards_limited(config, budget, physical, progress, None)
    }

    pub fn evaluate_missing_instance_shards_limited(
        &self,
        config: &TspCorpusConfig,
        budget: ExecutorBudget,
        physical: B3rPhysicalEvaluationConfig,
        progress: B3rProgressLog,
        maximum_new_shards: Option<usize>,
    ) -> Result<B3rExecutionProvenance, B3rEvidenceBundleError> {
        let prefix_len = self.verified_instance_prefix()?.len();
        let remaining = &self.manifest.ordered_instances[prefix_len..];
        let count = maximum_new_shards
            .unwrap_or(remaining.len())
            .min(remaining.len());
        let problems = remaining[..count]
            .iter()
            .map(|instance| instance.problem)
            .collect::<Vec<_>>();
        if problems.is_empty() {
            return Ok(B3rExecutionProvenance {
                schedule_version: physical.schedule_version,
                requested_workers: u16::try_from(physical.workers.get())
                    .map_err(|_| B3rEvidenceBundleError::Io)?,
                effective_workers: 0,
            });
        }
        let policies = resolve_manifest_policies_v2(&self.manifest)?;
        let (_, provenance) = evaluate_sanitized_policy_instance_batches(
            config,
            budget,
            &policies,
            physical,
            u32::try_from(prefix_len).map_err(|_| B3rEvidenceBundleError::Io)?,
            &problems,
            progress,
            |batch| {
                let runs = batch
                    .ordered_runs
                    .iter()
                    .zip(policies.iter())
                    .map(|((fingerprint, run), policy)| {
                        if *fingerprint
                            != policy
                                .fingerprint()
                                .map_err(|_| SanitizedPolicyEvaluationError::Policy)?
                        {
                            return Err(SanitizedPolicyEvaluationError::Policy);
                        }
                        wrap_sanitized_run_v2(policy, run)
                            .map_err(|_| SanitizedPolicyEvaluationError::Execution)
                    })
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice();
                let shard = build_instance_shard_v2(
                    &self.manifest,
                    batch.manifest_ordinal,
                    batch.problem,
                    runs,
                )
                .map_err(|_| SanitizedPolicyEvaluationError::Execution)?;
                self.publish_instance_shard(&shard)
                    .map_err(|_| SanitizedPolicyEvaluationError::Execution)
            },
        )
        .map_err(|_| B3rEvidenceBundleError::Run)?;
        Ok(provenance)
    }

    /// Implements `impl:LAB-ATOMIC-B3R-RESUMABLE-LEDGER`.
    pub fn publish_instance_shard(
        &self,
        shard: &B3rInstanceShardV2,
    ) -> Result<(), B3rEvidenceBundleError> {
        verify_instance_shard_v2(&self.manifest, shard)?;
        let path = self.instance_shard_path(shard.instance_ordinal, shard.instance_fingerprint);
        publish_json_immutable(&path, shard)?;
        let stored: B3rInstanceShardV2 = read_json(&path)?;
        verify_instance_shard_v2(&self.manifest, &stored)?;
        if stored != *shard {
            return Err(B3rEvidenceBundleError::InvalidPublishedShard);
        }
        Ok(())
    }

    pub fn publish_policy_audit(
        &self,
        audit: &B3rPolicyAuditShardV2,
    ) -> Result<(), B3rEvidenceBundleError> {
        verify_policy_audit_shard_v2(&self.manifest, audit)?;
        let path = self
            .root
            .join("audits")
            .join(format!("policy-{}.ledger", audit.policy.hexadecimal()));
        publish_json_immutable(&path, audit)?;
        let stored: B3rPolicyAuditShardV2 = read_json(&path)?;
        verify_policy_audit_shard_v2(&self.manifest, &stored)?;
        if stored != *audit {
            return Err(B3rEvidenceBundleError::InvalidPublishedShard);
        }
        Ok(())
    }

    pub fn next_attempt_ordinal(&self) -> Result<u32, B3rEvidenceBundleError> {
        let maximum = fs::read_dir(self.root.join("attempts"))
            .map_err(|_| B3rEvidenceBundleError::Io)?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name();
                let name = name.to_str()?;
                name.strip_prefix("attempt-")?.get(..4)?.parse::<u32>().ok()
            })
            .max()
            .unwrap_or(0);
        maximum.checked_add(1).ok_or(B3rEvidenceBundleError::Io)
    }

    pub fn publish_attempt_started(
        &self,
        attempt: &B3rExecutionAttemptV2,
    ) -> Result<(), B3rEvidenceBundleError> {
        if attempt.experiment_hash != self.manifest.experiment_hash
            || attempt.termination != B3rAttemptTerminationV2::Running
            || attempt.finished_unix_millis.is_some()
        {
            return Err(B3rEvidenceBundleError::Manifest);
        }
        publish_json_immutable(
            &self.root.join("attempts").join(format!(
                "attempt-{:04}-started.json",
                attempt.attempt_ordinal
            )),
            attempt,
        )
    }

    pub fn publish_attempt(
        &self,
        attempt: &B3rExecutionAttemptV2,
    ) -> Result<(), B3rEvidenceBundleError> {
        if attempt.experiment_hash != self.manifest.experiment_hash
            || attempt.termination == B3rAttemptTerminationV2::Running
            || attempt.finished_unix_millis.is_none()
        {
            return Err(B3rEvidenceBundleError::Manifest);
        }
        publish_json_immutable(
            &self
                .root
                .join("attempts")
                .join(format!("attempt-{:04}.json", attempt.attempt_ordinal)),
            attempt,
        )
    }

    pub fn memory_telemetry(&self) -> Result<(u32, u64, u64), B3rEvidenceBundleError> {
        let mut count = 0_u32;
        let mut total = 0_u64;
        let mut peak = 0_u64;
        for entry in
            fs::read_dir(self.root.join("shards")).map_err(|_| B3rEvidenceBundleError::Io)?
        {
            let path = entry.map_err(|_| B3rEvidenceBundleError::Io)?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("ledger") {
                continue;
            }
            let bytes = fs::metadata(path)
                .map_err(|_| B3rEvidenceBundleError::Io)?
                .len();
            count = count.checked_add(1).ok_or(B3rEvidenceBundleError::Io)?;
            total = total.checked_add(bytes).ok_or(B3rEvidenceBundleError::Io)?;
            peak = peak.max(bytes);
        }
        Ok((count, total, peak))
    }

    fn instance_shard_path(&self, ordinal: u32, problem: StableProblemHash) -> PathBuf {
        self.root.join("shards").join(format!(
            "instance-{ordinal:04}-{}.ledger",
            problem.hexadecimal()
        ))
    }
}

impl EvidenceBundleWriterLock {
    fn acquire(
        path: PathBuf,
        manifest: &B3rExperimentManifestV2,
    ) -> Result<Self, B3rEvidenceBundleError> {
        let mut file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .open(path)
            .map_err(|_| B3rEvidenceBundleError::Io)?;
        file.try_lock()
            .map_err(|_| B3rEvidenceBundleError::WriterLocked)?;
        file.set_len(0).map_err(|_| B3rEvidenceBundleError::Io)?;
        file.seek(SeekFrom::Start(0))
            .map_err(|_| B3rEvidenceBundleError::Io)?;
        write!(
            file,
            "experiment={}\nprocess={}\nhost={}\n",
            manifest.experiment_hash.hexadecimal(),
            std::process::id(),
            std::env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".into())
        )
        .map_err(|_| B3rEvidenceBundleError::Io)?;
        file.flush().map_err(|_| B3rEvidenceBundleError::Io)?;
        file.sync_data().map_err(|_| B3rEvidenceBundleError::Io)?;
        Ok(Self { file })
    }
}

impl Drop for EvidenceBundleWriterLock {
    fn drop(&mut self) {
        let _ = self.file.unlock();
    }
}

/// Implements `impl:LAB-ATOMIC-B3R-EVIDENCE-MANIFEST`.
pub fn build_b3r_experiment_manifest_v2(
    config: &TspCorpusConfig,
) -> Result<(B3rExperimentManifestV2, DiscoveryFoldManifest), B3rEvidenceBundleError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| B3rEvidenceBundleError::Manifest)?;
    let policies = sanitized_policies();
    let problems = corpus
        .instances
        .iter()
        .map(|instance| instance.problem_hash)
        .collect::<Vec<_>>();
    build_b3r_experiment_manifest_scope_v2(config, &problems, &policies)
}

pub fn build_b3r_experiment_manifest_scope_v2(
    config: &TspCorpusConfig,
    ordered_problems: &[StableProblemHash],
    policies: &[SanitizedDecisionPolicy],
) -> Result<(B3rExperimentManifestV2, DiscoveryFoldManifest), B3rEvidenceBundleError> {
    let corpus = load_for_induction(config, CorpusPartition::Discovery)
        .map_err(|_| B3rEvidenceBundleError::Manifest)?;
    let folds =
        build_discovery_fold_manifest(config).map_err(|_| B3rEvidenceBundleError::Manifest)?;
    let grammar = sanitized_grammar_manifest();
    let by_problem = corpus
        .instances
        .iter()
        .map(|instance| (instance.problem_hash, instance))
        .collect::<std::collections::BTreeMap<_, _>>();
    if policies.is_empty()
        || ordered_problems.is_empty()
        || ordered_problems
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            != ordered_problems.len()
        || ordered_problems
            .iter()
            .any(|problem| !by_problem.contains_key(problem))
    {
        return Err(B3rEvidenceBundleError::Manifest);
    }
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
        ordered_instances: ordered_problems
            .iter()
            .enumerate()
            .map(|(ordinal, problem)| B3rManifestInstanceV2 {
                ordinal: u32::try_from(ordinal).expect("bounded discovery corpus"),
                problem: *problem,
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

pub(crate) fn resolve_manifest_policies_v2(
    manifest: &B3rExperimentManifestV2,
) -> Result<Vec<SanitizedDecisionPolicy>, B3rEvidenceBundleError> {
    let mut catalog = std::collections::BTreeMap::new();
    for policy in sanitized_policies() {
        let fingerprint = policy
            .fingerprint()
            .map_err(|_| B3rEvidenceBundleError::Manifest)?;
        if catalog.insert(fingerprint, policy).is_some() {
            return Err(B3rEvidenceBundleError::Manifest);
        }
    }
    manifest
        .ordered_policies
        .iter()
        .map(|fingerprint| {
            catalog
                .get(fingerprint)
                .cloned()
                .ok_or(B3rEvidenceBundleError::Manifest)
        })
        .collect()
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

pub fn build_instance_shard_v2(
    manifest: &B3rExperimentManifestV2,
    instance_ordinal: u32,
    instance_fingerprint: StableProblemHash,
    runs: Box<[SanitizedPolicyRunResultV2]>,
) -> Result<B3rInstanceShardV2, B3rEvidenceBundleError> {
    let mut shard = B3rInstanceShardV2 {
        schema_version: B3R_EVIDENCE_BUNDLE_SCHEMA_V2,
        experiment_hash: manifest.experiment_hash,
        instance_ordinal,
        instance_fingerprint,
        ordered_runs: runs,
        shard_hash: StableB3rInstanceShardHash(semantic_identity(
            "loomlab.b3r.instance-shard.v2",
            "pending",
        )),
    };
    shard.shard_hash = instance_shard_hash_v2(&shard);
    verify_instance_shard_v2(manifest, &shard)?;
    Ok(shard)
}

pub fn verify_instance_shard_v2(
    manifest: &B3rExperimentManifestV2,
    shard: &B3rInstanceShardV2,
) -> Result<(), B3rEvidenceBundleError> {
    let expected_instance = manifest
        .ordered_instances
        .get(shard.instance_ordinal as usize)
        .ok_or(B3rEvidenceBundleError::InvalidPublishedShard)?;
    if shard.schema_version != B3R_EVIDENCE_BUNDLE_SCHEMA_V2
        || shard.experiment_hash != manifest.experiment_hash
        || expected_instance.ordinal != shard.instance_ordinal
        || expected_instance.problem != shard.instance_fingerprint
        || shard.ordered_runs.len() != manifest.ordered_policies.len()
        || shard.shard_hash != instance_shard_hash_v2(shard)
    {
        return Err(B3rEvidenceBundleError::InvalidPublishedShard);
    }
    for (expected_policy, run) in manifest
        .ordered_policies
        .iter()
        .zip(shard.ordered_runs.iter())
    {
        verify_wrapped_run_v2(*expected_policy, shard.instance_fingerprint, run)?;
    }
    Ok(())
}

pub fn build_policy_audit_shard_v2(
    manifest: &B3rExperimentManifestV2,
    policy: StablePolicyFingerprint,
    audit_hash: StablePolicyInvarianceAuditHash,
    audit_record: serde_json::Value,
) -> Result<B3rPolicyAuditShardV2, B3rEvidenceBundleError> {
    if !manifest.ordered_policies.contains(&policy) {
        return Err(B3rEvidenceBundleError::Run);
    }
    let mut shard = B3rPolicyAuditShardV2 {
        schema_version: B3R_EVIDENCE_BUNDLE_SCHEMA_V2,
        experiment_hash: manifest.experiment_hash,
        policy,
        audit_hash,
        audit_record,
        shard_hash: StableB3rPolicyAuditHash(semantic_identity(
            "loomlab.b3r.policy-audit-shard.v2",
            "pending",
        )),
    };
    shard.shard_hash = policy_audit_shard_hash_v2(&shard)?;
    verify_policy_audit_shard_v2(manifest, &shard)?;
    Ok(shard)
}

pub fn verify_policy_audit_shard_v2(
    manifest: &B3rExperimentManifestV2,
    shard: &B3rPolicyAuditShardV2,
) -> Result<(), B3rEvidenceBundleError> {
    if shard.schema_version != B3R_EVIDENCE_BUNDLE_SCHEMA_V2
        || shard.experiment_hash != manifest.experiment_hash
        || !manifest.ordered_policies.contains(&shard.policy)
        || shard.shard_hash != policy_audit_shard_hash_v2(shard)?
    {
        return Err(B3rEvidenceBundleError::InvalidPublishedShard);
    }
    let embedded = shard
        .audit_record
        .get("audit_hash")
        .ok_or(B3rEvidenceBundleError::InvalidPublishedShard)?;
    if embedded
        != &serde_json::to_value(shard.audit_hash)
            .map_err(|_| B3rEvidenceBundleError::Serialization)?
    {
        return Err(B3rEvidenceBundleError::InvalidPublishedShard);
    }
    Ok(())
}

pub fn instance_shard_hash_v2(shard: &B3rInstanceShardV2) -> StableB3rInstanceShardHash {
    let mut hash = writer("loomlab.b3r.instance-shard.v2");
    hash.write_u32(shard.schema_version);
    shard.experiment_hash.0.write_canonical(&mut hash);
    hash.write_u32(shard.instance_ordinal);
    shard.instance_fingerprint.0.write_canonical(&mut hash);
    hash.write_u64(shard.ordered_runs.len() as u64);
    for run in shard.ordered_runs.iter() {
        run.policy.0.write_canonical(&mut hash);
        run.run_hash.0.write_canonical(&mut hash);
        run.record_hash.0.write_canonical(&mut hash);
        write_run_summary_v2(&mut hash, run.summary);
    }
    StableB3rInstanceShardHash(hash.finish())
}

fn verify_wrapped_run_v2(
    policy: StablePolicyFingerprint,
    problem: StableProblemHash,
    run: &SanitizedPolicyRunResultV2,
) -> Result<(), B3rEvidenceBundleError> {
    let record_hash = canonical_json_hash("loomlab.b3r.run-record.v2", &run.record)?;
    if run.schema_version != B3R_EVIDENCE_BUNDLE_SCHEMA_V2
        || run.policy != policy
        || run.problem != problem
        || run.record_hash != StableB3rRunRecordHash(record_hash)
    {
        return Err(B3rEvidenceBundleError::InvalidPublishedShard);
    }
    let checks = [
        ("problem", serde_json::to_value(run.problem)),
        ("fold", serde_json::to_value(run.summary.fold)),
        ("completed", serde_json::to_value(run.summary.completed)),
        (
            "budget_exhausted",
            serde_json::to_value(run.summary.budget_exhausted),
        ),
        ("dead_end", serde_json::to_value(run.summary.dead_end)),
        ("optimal", serde_json::to_value(run.summary.optimal)),
        ("tour_cost", serde_json::to_value(run.summary.tour_cost)),
        (
            "optimal_cost",
            serde_json::to_value(run.summary.optimal_cost),
        ),
        ("cache_hits", serde_json::to_value(run.summary.cache_hits)),
        (
            "cache_misses",
            serde_json::to_value(run.summary.cache_misses),
        ),
        (
            "secondary_activations",
            serde_json::to_value(run.summary.secondary_activations),
        ),
        (
            "secondary_action_changes",
            serde_json::to_value(run.summary.secondary_action_changes),
        ),
        (
            "total_top_tier_members",
            serde_json::to_value(run.summary.total_top_tier_members),
        ),
        (
            "decision_count",
            serde_json::to_value(run.summary.decision_count),
        ),
        (
            "maximum_top_tier_size",
            serde_json::to_value(run.summary.maximum_top_tier_size),
        ),
        (
            "tie_break_reliance",
            serde_json::to_value(run.summary.tie_break_reliance),
        ),
        ("policy_bundle_hash", serde_json::to_value(run.run_hash)),
    ];
    for (field, expected) in checks {
        if run.record.get(field)
            != Some(&expected.map_err(|_| B3rEvidenceBundleError::Serialization)?)
        {
            return Err(B3rEvidenceBundleError::InvalidPublishedShard);
        }
    }
    Ok(())
}

fn write_run_summary_v2(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    summary: B3rRunSummaryV2,
) {
    hash.write_u8(summary.fold);
    hash.write_u8(u8::from(summary.completed));
    hash.write_u8(u8::from(summary.budget_exhausted));
    hash.write_u8(u8::from(summary.dead_end));
    hash.write_u8(u8::from(summary.optimal));
    write_option_u64_v2(hash, summary.tour_cost);
    hash.write_u64(summary.optimal_cost);
    write_option_u64_v2(hash, summary.regret_excess_cost);
    write_option_u64_v2(hash, summary.regret_optimal_cost);
    hash.write_u64(summary.deterministic_work);
    hash.write_u64(summary.cache_hits);
    hash.write_u64(summary.cache_misses);
    hash.write_u64(summary.secondary_activations);
    hash.write_u64(summary.secondary_action_changes);
    hash.write_u64(summary.total_top_tier_members);
    hash.write_u64(summary.decision_count);
    hash.write_u32(u32::from(summary.maximum_top_tier_size));
    hash.write_u64(summary.tie_break_reliance);
    hash.write_u64(summary.counterfactual_null.metric_only_preserves);
    hash.write_u64(summary.counterfactual_null.null_only_preserves);
    hash.write_u64(summary.counterfactual_null.both_preserve);
    hash.write_u64(summary.counterfactual_null.neither_preserves);
    hash.write_u64(summary.counterfactual_null.decisions_changed_from_null);
}

fn write_option_u64_v2(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    value: Option<u64>,
) {
    if let Some(value) = value {
        hash.write_u8(1);
        hash.write_u64(value);
    } else {
        hash.write_u8(0);
    }
}

fn policy_audit_shard_hash_v2(
    shard: &B3rPolicyAuditShardV2,
) -> Result<StableB3rPolicyAuditHash, B3rEvidenceBundleError> {
    let record_hash =
        canonical_json_hash("loomlab.b3r.policy-audit-record.v2", &shard.audit_record)?;
    let mut hash = writer("loomlab.b3r.policy-audit-shard.v2");
    hash.write_u32(shard.schema_version);
    shard.experiment_hash.0.write_canonical(&mut hash);
    shard.policy.0.write_canonical(&mut hash);
    shard.audit_hash.0.write_canonical(&mut hash);
    record_hash.write_canonical(&mut hash);
    Ok(StableB3rPolicyAuditHash(hash.finish()))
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

pub(crate) fn canonical_json_hash(
    domain: &'static str,
    value: &serde_json::Value,
) -> Result<crate::loomlab::fingerprint::StableFingerprint, B3rEvidenceBundleError> {
    let mut hash = writer(domain);
    write_canonical_json_value(&mut hash, value)?;
    Ok(hash.finish())
}

fn write_canonical_json_value(
    hash: &mut crate::loomlab::fingerprint::StableHashWriter,
    value: &serde_json::Value,
) -> Result<(), B3rEvidenceBundleError> {
    match value {
        serde_json::Value::Null => hash.write_u8(0),
        serde_json::Value::Bool(value) => {
            hash.write_u8(1);
            hash.write_u8(u8::from(*value));
        }
        serde_json::Value::Number(value) => {
            hash.write_u8(2);
            hash.write_str(&value.to_string());
        }
        serde_json::Value::String(value) => {
            hash.write_u8(3);
            hash.write_str(value);
        }
        serde_json::Value::Array(values) => {
            hash.write_u8(4);
            hash.write_u64(values.len() as u64);
            for value in values {
                write_canonical_json_value(hash, value)?;
            }
        }
        serde_json::Value::Object(values) => {
            hash.write_u8(5);
            hash.write_u64(values.len() as u64);
            let mut keys = values.keys().collect::<Vec<_>>();
            keys.sort_unstable();
            for key in keys {
                hash.write_str(key);
                write_canonical_json_value(
                    hash,
                    values
                        .get(key)
                        .ok_or(B3rEvidenceBundleError::Serialization)?,
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, B3rEvidenceBundleError> {
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(|_| B3rEvidenceBundleError::Io)?
        .read_to_end(&mut bytes)
        .map_err(|_| B3rEvidenceBundleError::Io)?;
    serde_json::from_slice(&bytes).map_err(|_| B3rEvidenceBundleError::Serialization)
}

pub(crate) fn publish_json_immutable<T>(
    path: &Path,
    value: &T,
) -> Result<(), B3rEvidenceBundleError>
where
    T: Serialize + DeserializeOwned + PartialEq,
{
    let mut bytes =
        serde_json::to_vec_pretty(value).map_err(|_| B3rEvidenceBundleError::Serialization)?;
    bytes.push(b'\n');
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|_| B3rEvidenceBundleError::Io)?;
    }
    let temporary = path.with_file_name(format!(
        "{}.tmp",
        path.file_name()
            .and_then(|value| value.to_str())
            .ok_or(B3rEvidenceBundleError::Io)?
    ));
    if temporary.exists() {
        return Err(B3rEvidenceBundleError::Io);
    }
    let mut pending = PendingLedgerFile {
        path: temporary.clone(),
        armed: true,
    };
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .map_err(|_| B3rEvidenceBundleError::Io)?;
    file.write_all(&bytes)
        .map_err(|_| B3rEvidenceBundleError::Io)?;
    file.flush().map_err(|_| B3rEvidenceBundleError::Io)?;
    file.sync_all().map_err(|_| B3rEvidenceBundleError::Io)?;
    drop(file);
    let reread: T = read_json(&temporary)?;
    if &reread != value {
        return Err(B3rEvidenceBundleError::Serialization);
    }
    if path.exists() {
        let existing: T = read_json(path)?;
        let existing_bytes = fs::read(path).map_err(|_| B3rEvidenceBundleError::Io)?;
        if existing != *value || existing_bytes != bytes {
            return Err(B3rEvidenceBundleError::InvalidPublishedShard);
        }
        fs::remove_file(&temporary).map_err(|_| B3rEvidenceBundleError::Io)?;
        pending.armed = false;
        return Ok(());
    }
    fs::rename(&temporary, path).map_err(|_| B3rEvidenceBundleError::Io)?;
    pending.armed = false;
    if let Some(parent) = path.parent()
        && let Ok(directory) = File::open(parent)
    {
        let _ = directory.sync_all();
    }
    Ok(())
}

struct PendingLedgerFile {
    path: PathBuf,
    armed: bool,
}

impl Drop for PendingLedgerFile {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn quarantine_temporary_files(root: &Path) -> Result<(), B3rEvidenceBundleError> {
    let quarantine = root.join("attempts").join("quarantine");
    for directory in [root, &root.join("shards"), &root.join("audits")] {
        let Ok(entries) = fs::read_dir(directory) else {
            continue;
        };
        for entry in entries {
            let path = entry.map_err(|_| B3rEvidenceBundleError::Io)?.path();
            if path.extension().and_then(|value| value.to_str()) != Some("tmp") {
                continue;
            }
            fs::create_dir_all(&quarantine).map_err(|_| B3rEvidenceBundleError::Io)?;
            let file_name = path
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or(B3rEvidenceBundleError::Io)?;
            let destination = quarantine.join(format!("{}-{file_name}", std::process::id()));
            fs::rename(&path, destination).map_err(|_| B3rEvidenceBundleError::Io)?;
        }
    }
    Ok(())
}

fn parse_instance_shard_ordinal(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("instance-")?;
    let ordinal = rest.split('-').next()?;
    if ordinal.len() != 4 || !name.ends_with(".ledger") {
        return None;
    }
    ordinal.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_directory(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("loomlab-{name}-{}", std::process::id()))
    }

    fn synthetic_writer(root: &Path, instance_count: u32) -> B3rEvidenceBundleWriterV2 {
        fs::create_dir_all(root.join("shards")).unwrap();
        fs::create_dir_all(root.join("audits")).unwrap();
        fs::create_dir_all(root.join("attempts")).unwrap();
        let config = TspCorpusConfig::structural_extremes_v2();
        let (mut manifest, folds) = build_b3r_experiment_manifest_v2(&config).unwrap();
        manifest.ordered_instances = (0..instance_count)
            .map(|ordinal| B3rManifestInstanceV2 {
                ordinal,
                problem: StableProblemHash(semantic_identity(
                    "loomlab.b3r.synthetic-problem",
                    &ordinal.to_string(),
                )),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        manifest.ordered_policies = Box::new([]);
        manifest.experiment_hash = experiment_manifest_hash_v2(&manifest);
        let lock = EvidenceBundleWriterLock::acquire(root.join("writer.lock"), &manifest).unwrap();
        publish_json_immutable(&root.join("experiment-manifest.json"), &manifest).unwrap();
        B3rEvidenceBundleWriterV2 {
            root: root.to_path_buf(),
            manifest,
            folds,
            _lock: lock,
        }
    }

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

    #[test]
    fn b3r_v2_writer_lock_is_exclusive_and_temporary_files_are_quarantined() {
        let root = test_directory("b3r-v2-writer-lock");
        let _ = fs::remove_dir_all(&root);
        let writer =
            B3rEvidenceBundleWriterV2::open(&root, &TspCorpusConfig::structural_extremes_v2())
                .unwrap();
        assert!(matches!(
            B3rEvidenceBundleWriterV2::open(&root, &TspCorpusConfig::structural_extremes_v2()),
            Err(B3rEvidenceBundleError::WriterLocked)
        ));
        fs::write(root.join("shards").join("interrupted.tmp"), b"partial").unwrap();
        drop(writer);
        let resumed =
            B3rEvidenceBundleWriterV2::open(&root, &TspCorpusConfig::structural_extremes_v2())
                .unwrap();
        assert!(!root.join("shards").join("interrupted.tmp").exists());
        assert!(root.join("attempts").join("quarantine").is_dir());
        drop(resumed);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn b3r_v2_instance_shards_are_atomic_idempotent_and_contiguous() {
        let root = test_directory("b3r-v2-shards");
        let _ = fs::remove_dir_all(&root);
        let writer = synthetic_writer(&root, 2);
        let first = build_instance_shard_v2(
            &writer.manifest,
            0,
            writer.manifest.ordered_instances[0].problem,
            Box::new([]),
        )
        .unwrap();
        writer.publish_instance_shard(&first).unwrap();
        writer.publish_instance_shard(&first).unwrap();
        assert_eq!(writer.verified_instance_prefix().unwrap().len(), 1);

        let second = build_instance_shard_v2(
            &writer.manifest,
            1,
            writer.manifest.ordered_instances[1].problem,
            Box::new([]),
        )
        .unwrap();
        writer.publish_instance_shard(&second).unwrap();
        assert_eq!(writer.verified_instance_prefix().unwrap().len(), 2);
        let second_path = writer.instance_shard_path(1, second.instance_fingerprint);
        let mut tampered: serde_json::Value = read_json(&second_path).unwrap();
        tampered["instance_ordinal"] = serde_json::json!(0);
        fs::write(&second_path, serde_json::to_vec_pretty(&tampered).unwrap()).unwrap();
        assert!(matches!(
            writer.verified_instance_prefix(),
            Err(B3rEvidenceBundleError::InvalidPublishedShard)
        ));
        drop(writer);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn b3r_v2_resume_rejects_a_noncontiguous_published_shard_set() {
        let root = test_directory("b3r-v2-shard-gap");
        let _ = fs::remove_dir_all(&root);
        let writer = synthetic_writer(&root, 2);
        let second = build_instance_shard_v2(
            &writer.manifest,
            1,
            writer.manifest.ordered_instances[1].problem,
            Box::new([]),
        )
        .unwrap();
        writer.publish_instance_shard(&second).unwrap();
        assert!(matches!(
            writer.verified_instance_prefix(),
            Err(B3rEvidenceBundleError::NonContiguousShardSequence)
        ));
        drop(writer);
        fs::remove_dir_all(root).unwrap();
    }
}
