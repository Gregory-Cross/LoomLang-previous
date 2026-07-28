use crate::loomlab::atomic_metric::{ExecutorBudget, SanitizedDecisionPolicy, sanitized_policies};
use crate::loomlab::experiment::{
    B3rCompleteManifestV2, B3rEvidenceBundleError, B3rEvidenceBundleWriterV2,
    B3rExperimentManifestV2, B3rInstanceShardV2, B3rNullBaselineSummaryV2, B3rPolicyAuditShardV2,
    B3rProgressLog, B3rRunSummaryV2, DynamicExactRegretAggregate, ExactCountRatio,
    audit_sanitized_policy_invariance_with_progress, build_policy_audit_shard_v2,
    canonical_json_hash, compare_exact_regret_aggregates, publish_json_immutable, read_json,
    resolve_manifest_policies_v2, verify_instance_shard_v2, verify_policy_audit_shard_v2,
};
use crate::loomlab::fingerprint::{
    StableB3rCertificateRoot, StableB3rCompleteManifestHash, StableB3rInstanceShardHash,
    StableB3rLedgerRoot, StableB3rPolicyAuditHash, StableB3rSemanticBundleRoot,
    StableB3rSummaryHash, StablePolicyFingerprint, StableSanitizedRunHash, semantic_identity,
    writer,
};
use crate::loomlab::metrics::ExactRegret;
use crate::loomlab::tsp::TspCorpusConfig;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU64;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rExactRegretV2 {
    pub excess_cost: u64,
    pub optimal_cost: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rExactRegretAggregateV2 {
    pub numerator_hex: String,
    pub denominator_hex: String,
    pub sample_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum B3rCountRatioV2 {
    NoObservations,
    Finite { numerator: u64, denominator: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rAggregateV2 {
    pub instance_count: u32,
    pub exact_completions: u32,
    pub completed: u32,
    pub budget_exhausted: u32,
    pub dead_ends: u32,
    pub summed_normalized_regret: B3rExactRegretAggregateV2,
    pub maximum_regret: Option<B3rExactRegretV2>,
    pub deterministic_work: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub secondary_activations: u64,
    pub secondary_action_changes: u64,
    pub average_top_tier_size: B3rCountRatioV2,
    pub maximum_top_tier_size: u16,
    pub tie_break_reliance: u64,
    pub counterfactual_null: B3rNullBaselineSummaryV2,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rPolicySummaryV2 {
    pub policy: StablePolicyFingerprint,
    pub folds: [B3rAggregateV2; 4],
    pub aggregate: B3rAggregateV2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rHeldOutBaselineV2 {
    pub held_out_fold: u8,
    pub selected_single: StablePolicyFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rFrontiersV2 {
    pub exploratory: Box<[StablePolicyFingerprint]>,
    pub robust: Box<[StablePolicyFingerprint]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum B3rReviewOutcomeV2 {
    RobustLawfulPair,
    AggregatePairFoldUnstable,
    NoPairImprovesBestSingle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rSummaryV2 {
    pub schema_version: u32,
    pub experiment_hash: crate::loomlab::fingerprint::StableB3rExperimentHash,
    pub policies: Box<[B3rPolicySummaryV2]>,
    pub held_out_baselines: [B3rHeldOutBaselineV2; 4],
    pub frontiers: B3rFrontiersV2,
    pub best_single: StablePolicyFingerprint,
    pub quality_first: Option<StablePolicyFingerprint>,
    pub review_outcome: B3rReviewOutcomeV2,
    pub summary_hash: StableB3rSummaryHash,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rPolicyCertificateV2 {
    pub schema_version: u32,
    pub experiment_hash: crate::loomlab::fingerprint::StableB3rExperimentHash,
    pub policy: StablePolicyFingerprint,
    pub ordered_run_hashes: Box<[StableSanitizedRunHash]>,
    pub certificate_hash: StableB3rCertificateRoot,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct B3rFrontierCertificateLedgerV2 {
    pub schema_version: u32,
    pub experiment_hash: crate::loomlab::fingerprint::StableB3rExperimentHash,
    pub certificates: Box<[B3rPolicyCertificateV2]>,
    pub certificate_root: StableB3rCertificateRoot,
}

#[derive(Default)]
struct AggregateAccumulatorV2 {
    instance_count: u32,
    exact_completions: u32,
    completed: u32,
    budget_exhausted: u32,
    dead_ends: u32,
    regrets: Vec<ExactRegret>,
    maximum_regret: Option<ExactRegret>,
    deterministic_work: u64,
    cache_hits: u64,
    cache_misses: u64,
    secondary_activations: u64,
    secondary_action_changes: u64,
    top_tier_members: u64,
    decision_count: u64,
    maximum_top_tier_size: u16,
    tie_break_reliance: u64,
    null: B3rNullBaselineSummaryV2,
}

#[derive(Default)]
struct PolicyAccumulatorV2 {
    folds: [AggregateAccumulatorV2; 4],
    all: AggregateAccumulatorV2,
    run_hashes: Vec<StableSanitizedRunHash>,
}

pub struct B3rBundleReplayV2 {
    pub summary: B3rSummaryV2,
    pub certificates: B3rFrontierCertificateLedgerV2,
    pub ordered_shard_hashes: Box<[StableB3rInstanceShardHash]>,
}

/// Implements `impl:LAB-ATOMIC-B3R-EVIDENCE-CHECKER`.
pub fn replay_instance_ledgers_v2(
    root: &Path,
    manifest: &B3rExperimentManifestV2,
) -> Result<B3rBundleReplayV2, B3rEvidenceBundleError> {
    let policies = resolve_manifest_policies_v2(manifest)?;
    let mut accumulators = manifest
        .ordered_policies
        .iter()
        .copied()
        .map(|policy| (policy, PolicyAccumulatorV2::default()))
        .collect::<BTreeMap<_, _>>();
    let mut shard_hashes = Vec::with_capacity(manifest.ordered_instances.len());
    for instance in manifest.ordered_instances.iter() {
        let path = root.join("shards").join(format!(
            "instance-{:04}-{}.ledger",
            instance.ordinal,
            instance.problem.hexadecimal()
        ));
        if !path.is_file() {
            return Err(B3rEvidenceBundleError::NonContiguousShardSequence);
        }
        let shard: B3rInstanceShardV2 = read_json(&path)?;
        verify_instance_shard_v2(manifest, &shard)?;
        shard_hashes.push(shard.shard_hash);
        for run in shard.ordered_runs.iter() {
            accumulators
                .get_mut(&run.policy)
                .ok_or(B3rEvidenceBundleError::Run)?
                .ingest(run.summary, run.run_hash)?;
        }
    }
    let (summary, certificates) =
        build_summary_and_certificates(manifest, &policies, &accumulators)?;
    Ok(B3rBundleReplayV2 {
        summary,
        certificates,
        ordered_shard_hashes: shard_hashes.into_boxed_slice(),
    })
}

impl PolicyAccumulatorV2 {
    fn ingest(
        &mut self,
        summary: B3rRunSummaryV2,
        run_hash: StableSanitizedRunHash,
    ) -> Result<(), B3rEvidenceBundleError> {
        let fold = self
            .folds
            .get_mut(summary.fold as usize)
            .ok_or(B3rEvidenceBundleError::Run)?;
        fold.ingest(summary)?;
        self.all.ingest(summary)?;
        self.run_hashes.push(run_hash);
        Ok(())
    }
}

impl AggregateAccumulatorV2 {
    fn ingest(&mut self, summary: B3rRunSummaryV2) -> Result<(), B3rEvidenceBundleError> {
        self.instance_count = checked_add_u32(self.instance_count, 1)?;
        self.exact_completions =
            checked_add_u32(self.exact_completions, u32::from(summary.optimal))?;
        self.completed = checked_add_u32(self.completed, u32::from(summary.completed))?;
        self.budget_exhausted =
            checked_add_u32(self.budget_exhausted, u32::from(summary.budget_exhausted))?;
        self.dead_ends = checked_add_u32(self.dead_ends, u32::from(summary.dead_end))?;
        if let (Some(excess_cost), Some(optimal_cost)) =
            (summary.regret_excess_cost, summary.regret_optimal_cost)
        {
            let regret = ExactRegret {
                excess_cost,
                optimal_cost: NonZeroU64::new(optimal_cost).ok_or(B3rEvidenceBundleError::Run)?,
            };
            self.regrets.push(regret);
            if self
                .maximum_regret
                .is_none_or(|current| current.cmp_value(regret).is_lt())
            {
                self.maximum_regret = Some(regret);
            }
        } else if summary.regret_excess_cost.is_some() || summary.regret_optimal_cost.is_some() {
            return Err(B3rEvidenceBundleError::Run);
        }
        self.deterministic_work =
            checked_add_u64(self.deterministic_work, summary.deterministic_work)?;
        self.cache_hits = checked_add_u64(self.cache_hits, summary.cache_hits)?;
        self.cache_misses = checked_add_u64(self.cache_misses, summary.cache_misses)?;
        self.secondary_activations =
            checked_add_u64(self.secondary_activations, summary.secondary_activations)?;
        self.secondary_action_changes = checked_add_u64(
            self.secondary_action_changes,
            summary.secondary_action_changes,
        )?;
        self.top_tier_members =
            checked_add_u64(self.top_tier_members, summary.total_top_tier_members)?;
        self.decision_count = checked_add_u64(self.decision_count, summary.decision_count)?;
        self.maximum_top_tier_size = self
            .maximum_top_tier_size
            .max(summary.maximum_top_tier_size);
        self.tie_break_reliance =
            checked_add_u64(self.tie_break_reliance, summary.tie_break_reliance)?;
        self.null.metric_only_preserves = checked_add_u64(
            self.null.metric_only_preserves,
            summary.counterfactual_null.metric_only_preserves,
        )?;
        self.null.null_only_preserves = checked_add_u64(
            self.null.null_only_preserves,
            summary.counterfactual_null.null_only_preserves,
        )?;
        self.null.both_preserve = checked_add_u64(
            self.null.both_preserve,
            summary.counterfactual_null.both_preserve,
        )?;
        self.null.neither_preserves = checked_add_u64(
            self.null.neither_preserves,
            summary.counterfactual_null.neither_preserves,
        )?;
        self.null.decisions_changed_from_null = checked_add_u64(
            self.null.decisions_changed_from_null,
            summary.counterfactual_null.decisions_changed_from_null,
        )?;
        Ok(())
    }

    fn finish(&self) -> Result<B3rAggregateV2, B3rEvidenceBundleError> {
        let regret = crate::loomlab::experiment::aggregate_exact_regrets_canonical(
            self.regrets.iter().copied(),
        );
        let ratio = ExactCountRatio::new(self.top_tier_members, self.decision_count)
            .map_err(|_| B3rEvidenceBundleError::Run)?;
        Ok(B3rAggregateV2 {
            instance_count: self.instance_count,
            exact_completions: self.exact_completions,
            completed: self.completed,
            budget_exhausted: self.budget_exhausted,
            dead_ends: self.dead_ends,
            summed_normalized_regret: B3rExactRegretAggregateV2 {
                numerator_hex: regret.numerator_hex,
                denominator_hex: regret.denominator_hex,
                sample_count: regret.sample_count,
            },
            maximum_regret: self.maximum_regret.map(|regret| B3rExactRegretV2 {
                excess_cost: regret.excess_cost,
                optimal_cost: regret.optimal_cost.get(),
            }),
            deterministic_work: self.deterministic_work,
            cache_hits: self.cache_hits,
            cache_misses: self.cache_misses,
            secondary_activations: self.secondary_activations,
            secondary_action_changes: self.secondary_action_changes,
            average_top_tier_size: ratio_from_v1(ratio),
            maximum_top_tier_size: self.maximum_top_tier_size,
            tie_break_reliance: self.tie_break_reliance,
            counterfactual_null: self.null,
        })
    }
}

fn build_summary_and_certificates(
    manifest: &B3rExperimentManifestV2,
    policies: &[SanitizedDecisionPolicy],
    accumulators: &BTreeMap<StablePolicyFingerprint, PolicyAccumulatorV2>,
) -> Result<(B3rSummaryV2, B3rFrontierCertificateLedgerV2), B3rEvidenceBundleError> {
    let mut policy_summaries = Vec::with_capacity(policies.len());
    for (policy, fingerprint) in policies.iter().zip(manifest.ordered_policies.iter()) {
        if policy.fingerprint().ok() != Some(*fingerprint) {
            return Err(B3rEvidenceBundleError::Manifest);
        }
        let accumulator = &accumulators[fingerprint];
        policy_summaries.push(B3rPolicySummaryV2 {
            policy: *fingerprint,
            folds: std::array::from_fn(|fold| {
                accumulator.folds[fold]
                    .finish()
                    .expect("verified compact accumulator")
            }),
            aggregate: accumulator.all.finish()?,
        });
    }
    let all_tied = policy_summaries
        .first()
        .ok_or(B3rEvidenceBundleError::Manifest)?;
    let singles = policies
        .iter()
        .enumerate()
        .filter_map(|(index, policy)| {
            matches!(policy, SanitizedDecisionPolicy::Single { .. }).then_some(index)
        })
        .collect::<Vec<_>>();
    let held_out_baselines = std::array::from_fn(|held_out| {
        let selected = singles
            .iter()
            .copied()
            .min_by(|left, right| {
                quality_cmp_aggregate(
                    &aggregate_training(accumulators, policy_summaries[*left].policy, held_out)
                        .expect("verified folds"),
                    &aggregate_training(accumulators, policy_summaries[*right].policy, held_out)
                        .expect("verified folds"),
                    policy_summaries[*left].policy,
                    policy_summaries[*right].policy,
                )
            })
            .expect("sanitized grammar has singles");
        B3rHeldOutBaselineV2 {
            held_out_fold: held_out as u8,
            selected_single: policy_summaries[selected].policy,
        }
    });
    let exploratory_indices = (0..policy_summaries.len())
        .filter(|candidate| {
            !(0..policy_summaries.len()).any(|other| {
                other != *candidate
                    && dominates_aggregate_v2(
                        &policy_summaries[other].aggregate,
                        &policy_summaries[*candidate].aggregate,
                    )
            })
        })
        .collect::<Vec<_>>();
    let robust_indices = exploratory_indices
        .iter()
        .copied()
        .filter(|candidate| {
            (0..4).all(|fold| {
                let baseline = policy_summaries
                    .iter()
                    .position(|summary| summary.policy == held_out_baselines[fold].selected_single)
                    .expect("held-out baseline is present");
                !dominates_aggregate_v2(
                    &all_tied.folds[fold],
                    &policy_summaries[*candidate].folds[fold],
                ) && !dominates_aggregate_v2(
                    &policy_summaries[baseline].folds[fold],
                    &policy_summaries[*candidate].folds[fold],
                )
            })
        })
        .collect::<Vec<_>>();
    let best_single_index = singles
        .iter()
        .copied()
        .min_by(|left, right| {
            quality_cmp_aggregate(
                &policy_summaries[*left].aggregate,
                &policy_summaries[*right].aggregate,
                policy_summaries[*left].policy,
                policy_summaries[*right].policy,
            )
        })
        .ok_or(B3rEvidenceBundleError::Manifest)?;
    let quality_first = robust_indices.iter().copied().min_by(|left, right| {
        quality_cmp_aggregate(
            &policy_summaries[*left].aggregate,
            &policy_summaries[*right].aggregate,
            policy_summaries[*left].policy,
            policy_summaries[*right].policy,
        )
    });
    let best_single = policy_summaries[best_single_index].policy;
    let robust_better_pair = robust_indices.iter().copied().any(|index| {
        matches!(
            policies[index],
            SanitizedDecisionPolicy::Lexicographic2 { .. }
        ) && quality_cmp_aggregate(
            &policy_summaries[index].aggregate,
            &policy_summaries[best_single_index].aggregate,
            policy_summaries[index].policy,
            best_single,
        )
        .is_lt()
    });
    let aggregate_better_pair = policy_summaries.iter().enumerate().any(|(index, summary)| {
        matches!(
            policies[index],
            SanitizedDecisionPolicy::Lexicographic2 { .. }
        ) && quality_cmp_aggregate(
            &summary.aggregate,
            &policy_summaries[best_single_index].aggregate,
            summary.policy,
            best_single,
        )
        .is_lt()
    });
    let mut summary = B3rSummaryV2 {
        schema_version: 2,
        experiment_hash: manifest.experiment_hash,
        policies: policy_summaries.into_boxed_slice(),
        held_out_baselines,
        frontiers: B3rFrontiersV2 {
            exploratory: exploratory_indices
                .iter()
                .map(|index| manifest.ordered_policies[*index])
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            robust: robust_indices
                .iter()
                .map(|index| manifest.ordered_policies[*index])
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        },
        best_single,
        quality_first: quality_first.map(|index| manifest.ordered_policies[index]),
        review_outcome: if robust_better_pair {
            B3rReviewOutcomeV2::RobustLawfulPair
        } else if aggregate_better_pair {
            B3rReviewOutcomeV2::AggregatePairFoldUnstable
        } else {
            B3rReviewOutcomeV2::NoPairImprovesBestSingle
        },
        summary_hash: StableB3rSummaryHash(semantic_identity("loomlab.b3r.summary.v2", "pending")),
    };
    summary.summary_hash = summary_hash_v2(&summary)?;

    let certificates = manifest
        .ordered_policies
        .iter()
        .map(|policy| {
            let mut certificate = B3rPolicyCertificateV2 {
                schema_version: 2,
                experiment_hash: manifest.experiment_hash,
                policy: *policy,
                ordered_run_hashes: accumulators[policy].run_hashes.clone().into_boxed_slice(),
                certificate_hash: StableB3rCertificateRoot(semantic_identity(
                    "loomlab.b3r.policy-certificate.v2",
                    "pending",
                )),
            };
            certificate.certificate_hash = policy_certificate_hash_v2(&certificate);
            certificate
        })
        .collect::<Vec<_>>();
    let certificate_root = certificate_root_v2(&certificates);
    Ok((
        summary,
        B3rFrontierCertificateLedgerV2 {
            schema_version: 2,
            experiment_hash: manifest.experiment_hash,
            certificates: certificates.into_boxed_slice(),
            certificate_root,
        },
    ))
}

fn aggregate_training(
    accumulators: &BTreeMap<StablePolicyFingerprint, PolicyAccumulatorV2>,
    policy: StablePolicyFingerprint,
    held_out: usize,
) -> Result<B3rAggregateV2, B3rEvidenceBundleError> {
    let source = &accumulators[&policy];
    finish_combined(
        source
            .folds
            .iter()
            .enumerate()
            .filter_map(|(fold, accumulator)| (fold != held_out).then_some(accumulator)),
    )
}

fn finish_combined<'a>(
    values: impl Iterator<Item = &'a AggregateAccumulatorV2>,
) -> Result<B3rAggregateV2, B3rEvidenceBundleError> {
    let values = values.collect::<Vec<_>>();
    let regrets = values
        .iter()
        .flat_map(|value| value.regrets.iter().copied())
        .collect::<Vec<_>>();
    let regret =
        crate::loomlab::experiment::aggregate_exact_regrets_canonical(regrets.iter().copied());
    let top_tier_members = checked_sum_u64(values.iter().map(|value| value.top_tier_members))?;
    let decision_count = checked_sum_u64(values.iter().map(|value| value.decision_count))?;
    let ratio = ExactCountRatio::new(top_tier_members, decision_count)
        .map_err(|_| B3rEvidenceBundleError::Run)?;
    let mut null = B3rNullBaselineSummaryV2::default();
    for value in &values {
        null.metric_only_preserves =
            checked_add_u64(null.metric_only_preserves, value.null.metric_only_preserves)?;
        null.null_only_preserves =
            checked_add_u64(null.null_only_preserves, value.null.null_only_preserves)?;
        null.both_preserve = checked_add_u64(null.both_preserve, value.null.both_preserve)?;
        null.neither_preserves =
            checked_add_u64(null.neither_preserves, value.null.neither_preserves)?;
        null.decisions_changed_from_null = checked_add_u64(
            null.decisions_changed_from_null,
            value.null.decisions_changed_from_null,
        )?;
    }
    Ok(B3rAggregateV2 {
        instance_count: checked_sum_u32(values.iter().map(|value| value.instance_count))?,
        exact_completions: checked_sum_u32(values.iter().map(|value| value.exact_completions))?,
        completed: checked_sum_u32(values.iter().map(|value| value.completed))?,
        budget_exhausted: checked_sum_u32(values.iter().map(|value| value.budget_exhausted))?,
        dead_ends: checked_sum_u32(values.iter().map(|value| value.dead_ends))?,
        summed_normalized_regret: B3rExactRegretAggregateV2 {
            numerator_hex: regret.numerator_hex,
            denominator_hex: regret.denominator_hex,
            sample_count: regret.sample_count,
        },
        maximum_regret: values
            .iter()
            .filter_map(|value| value.maximum_regret)
            .max_by(|left, right| left.cmp_value(*right))
            .map(|regret| B3rExactRegretV2 {
                excess_cost: regret.excess_cost,
                optimal_cost: regret.optimal_cost.get(),
            }),
        deterministic_work: checked_sum_u64(values.iter().map(|value| value.deterministic_work))?,
        cache_hits: checked_sum_u64(values.iter().map(|value| value.cache_hits))?,
        cache_misses: checked_sum_u64(values.iter().map(|value| value.cache_misses))?,
        secondary_activations: checked_sum_u64(
            values.iter().map(|value| value.secondary_activations),
        )?,
        secondary_action_changes: checked_sum_u64(
            values.iter().map(|value| value.secondary_action_changes),
        )?,
        average_top_tier_size: ratio_from_v1(ratio),
        maximum_top_tier_size: values
            .iter()
            .map(|value| value.maximum_top_tier_size)
            .max()
            .unwrap_or(0),
        tie_break_reliance: checked_sum_u64(values.iter().map(|value| value.tie_break_reliance))?,
        counterfactual_null: null,
    })
}

fn quality_cmp_aggregate(
    left: &B3rAggregateV2,
    right: &B3rAggregateV2,
    left_policy: StablePolicyFingerprint,
    right_policy: StablePolicyFingerprint,
) -> Ordering {
    right
        .exact_completions
        .cmp(&left.exact_completions)
        .then_with(|| {
            compare_regret_aggregate_v2(
                &left.summed_normalized_regret,
                &right.summed_normalized_regret,
            )
        })
        .then_with(|| compare_optional_regret_v2(left.maximum_regret, right.maximum_regret))
        .then_with(|| left.tie_break_reliance.cmp(&right.tie_break_reliance))
        .then_with(|| compare_ratio_v2(left.average_top_tier_size, right.average_top_tier_size))
        .then_with(|| left.deterministic_work.cmp(&right.deterministic_work))
        .then_with(|| left_policy.cmp(&right_policy))
}

fn dominates_aggregate_v2(left: &B3rAggregateV2, right: &B3rAggregateV2) -> bool {
    let regret = compare_regret_aggregate_v2(
        &left.summed_normalized_regret,
        &right.summed_normalized_regret,
    );
    let maximum = compare_optional_regret_v2(left.maximum_regret, right.maximum_regret);
    let tier = compare_ratio_v2(left.average_top_tier_size, right.average_top_tier_size);
    let no_worse = left.exact_completions >= right.exact_completions
        && regret != Ordering::Greater
        && maximum != Ordering::Greater
        && left.deterministic_work <= right.deterministic_work
        && left.tie_break_reliance <= right.tie_break_reliance
        && tier != Ordering::Greater;
    let strict = left.exact_completions > right.exact_completions
        || regret == Ordering::Less
        || maximum == Ordering::Less
        || left.deterministic_work < right.deterministic_work
        || left.tie_break_reliance < right.tie_break_reliance
        || tier == Ordering::Less;
    no_worse && strict
}

fn compare_regret_aggregate_v2(
    left: &B3rExactRegretAggregateV2,
    right: &B3rExactRegretAggregateV2,
) -> Ordering {
    compare_exact_regret_aggregates(
        &DynamicExactRegretAggregate {
            numerator_hex: left.numerator_hex.clone(),
            denominator_hex: left.denominator_hex.clone(),
            sample_count: left.sample_count,
        },
        &DynamicExactRegretAggregate {
            numerator_hex: right.numerator_hex.clone(),
            denominator_hex: right.denominator_hex.clone(),
            sample_count: right.sample_count,
        },
    )
}

fn compare_optional_regret_v2(
    left: Option<B3rExactRegretV2>,
    right: Option<B3rExactRegretV2>,
) -> Ordering {
    match (left, right) {
        (Some(left), Some(right)) => (u128::from(left.excess_cost)
            * u128::from(right.optimal_cost))
        .cmp(&(u128::from(right.excess_cost) * u128::from(left.optimal_cost))),
        (None, None) => Ordering::Equal,
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
    }
}

fn compare_ratio_v2(left: B3rCountRatioV2, right: B3rCountRatioV2) -> Ordering {
    match (left, right) {
        (B3rCountRatioV2::NoObservations, B3rCountRatioV2::NoObservations) => Ordering::Equal,
        (B3rCountRatioV2::NoObservations, _) => Ordering::Greater,
        (_, B3rCountRatioV2::NoObservations) => Ordering::Less,
        (
            B3rCountRatioV2::Finite {
                numerator: left_numerator,
                denominator: left_denominator,
            },
            B3rCountRatioV2::Finite {
                numerator: right_numerator,
                denominator: right_denominator,
            },
        ) => (u128::from(left_numerator) * u128::from(right_denominator))
            .cmp(&(u128::from(right_numerator) * u128::from(left_denominator))),
    }
}

fn ratio_from_v1(value: ExactCountRatio) -> B3rCountRatioV2 {
    match value {
        ExactCountRatio::NoObservations => B3rCountRatioV2::NoObservations,
        ExactCountRatio::Finite {
            numerator,
            denominator,
        } => B3rCountRatioV2::Finite {
            numerator,
            denominator: denominator.get(),
        },
    }
}

fn checked_add_u64(left: u64, right: u64) -> Result<u64, B3rEvidenceBundleError> {
    left.checked_add(right).ok_or(B3rEvidenceBundleError::Run)
}

fn checked_add_u32(left: u32, right: u32) -> Result<u32, B3rEvidenceBundleError> {
    left.checked_add(right).ok_or(B3rEvidenceBundleError::Run)
}

fn checked_sum_u64(mut values: impl Iterator<Item = u64>) -> Result<u64, B3rEvidenceBundleError> {
    values.try_fold(0, checked_add_u64)
}

fn checked_sum_u32(mut values: impl Iterator<Item = u32>) -> Result<u32, B3rEvidenceBundleError> {
    values.try_fold(0, checked_add_u32)
}

pub fn finalize_b3r_evidence_bundle_v2(
    writer_guard: &B3rEvidenceBundleWriterV2,
    config: &TspCorpusConfig,
    budget: ExecutorBudget,
    progress: B3rProgressLog,
) -> Result<B3rCompleteManifestV2, B3rEvidenceBundleError> {
    progress.emit(
        "ledger.replay_started",
        0,
        writer_guard.manifest.ordered_instances.len(),
    );
    let replay = replay_instance_ledgers_v2(writer_guard.root(), &writer_guard.manifest)?;
    progress.emit(
        "ledger.replay_completed",
        replay.ordered_shard_hashes.len(),
        writer_guard.manifest.ordered_instances.len(),
    );
    let policy_map = sanitized_policies()
        .into_vec()
        .into_iter()
        .map(|policy| {
            let fingerprint = policy.fingerprint().expect("sanitized policy");
            (fingerprint, policy)
        })
        .collect::<BTreeMap<_, _>>();
    let mut audit_policies = replay
        .summary
        .frontiers
        .robust
        .iter()
        .copied()
        .chain(std::iter::once(replay.summary.best_single))
        .collect::<BTreeSet<_>>();
    let mut audit_hashes = Vec::with_capacity(audit_policies.len());
    let mut audit_index = 0;
    while let Some(policy) = audit_policies.pop_first() {
        let path = writer_guard
            .root()
            .join("audits")
            .join(format!("policy-{}.ledger", policy.hexadecimal()));
        if path.exists() {
            let audit: B3rPolicyAuditShardV2 = read_json(&path)?;
            verify_policy_audit_shard_v2(&writer_guard.manifest, &audit)?;
            audit_hashes.push(audit.shard_hash);
        } else {
            let semantic_policy = policy_map
                .get(&policy)
                .ok_or(B3rEvidenceBundleError::Manifest)?;
            let audits = audit_sanitized_policy_invariance_with_progress(
                config,
                budget,
                std::slice::from_ref(semantic_policy),
                progress,
            )
            .map_err(|_| B3rEvidenceBundleError::Run)?;
            let audit = audits.first().ok_or(B3rEvidenceBundleError::Run)?;
            let record =
                serde_json::to_value(audit).map_err(|_| B3rEvidenceBundleError::Serialization)?;
            let shard = build_policy_audit_shard_v2(
                &writer_guard.manifest,
                policy,
                audit.audit_hash,
                record,
            )?;
            writer_guard.publish_policy_audit(&shard)?;
            audit_hashes.push(shard.shard_hash);
        }
        audit_index += 1;
        progress.emit(
            "ledger.audit_completed",
            audit_index,
            audit_hashes.capacity(),
        );
    }
    let summary_path = writer_guard.root().join("summary.json");
    let certificates_path = writer_guard.root().join("frontier-certificates.ledger");
    publish_json_immutable(&summary_path, &replay.summary)?;
    publish_json_immutable(&certificates_path, &replay.certificates)?;
    let verified = verify_b3r_evidence_payload_v2(writer_guard.root(), config)?;
    let ledger_root = ledger_root_v2(&verified.ordered_shard_hashes);
    let audit_root = audit_root_v2(&audit_hashes);
    let semantic_bundle_root = semantic_bundle_root_v2(
        writer_guard.manifest.experiment_hash,
        ledger_root,
        audit_root,
        verified.summary.summary_hash,
        verified.certificates.certificate_root,
    );
    let mut complete = B3rCompleteManifestV2 {
        schema_version: 2,
        experiment_hash: writer_guard.manifest.experiment_hash,
        ordered_shard_hashes: verified.ordered_shard_hashes,
        ledger_root,
        ordered_audit_hashes: audit_hashes.into_boxed_slice(),
        audit_root,
        summary_hash: verified.summary.summary_hash,
        frontier_certificate_root: verified.certificates.certificate_root,
        semantic_bundle_root,
        manifest_hash: StableB3rCompleteManifestHash(semantic_identity(
            "loomlab.b3r.complete-manifest.v2",
            "pending",
        )),
    };
    complete.manifest_hash = complete_manifest_hash_v2(&complete);
    publish_json_immutable(
        &writer_guard.root().join("complete-manifest.json"),
        &complete,
    )?;
    verify_complete_b3r_evidence_bundle_v2(writer_guard.root(), config)?;
    progress.emit("ledger.complete_manifest_published", 1, 1);
    Ok(complete)
}

pub fn verify_b3r_evidence_payload_v2(
    root: &Path,
    config: &TspCorpusConfig,
) -> Result<B3rBundleReplayV2, B3rEvidenceBundleError> {
    let stored_manifest: B3rExperimentManifestV2 =
        read_json(&root.join("experiment-manifest.json"))?;
    let policies = resolve_manifest_policies_v2(&stored_manifest)?;
    let problems = stored_manifest
        .ordered_instances
        .iter()
        .map(|instance| instance.problem)
        .collect::<Vec<_>>();
    let (expected_manifest, _) =
        crate::loomlab::experiment::build_b3r_experiment_manifest_scope_v2(
            config, &problems, &policies,
        )?;
    if stored_manifest != expected_manifest {
        return Err(B3rEvidenceBundleError::Manifest);
    }
    let replay = replay_instance_ledgers_v2(root, &stored_manifest)?;
    let summary: B3rSummaryV2 = read_json(&root.join("summary.json"))?;
    let certificates: B3rFrontierCertificateLedgerV2 =
        read_json(&root.join("frontier-certificates.ledger"))?;
    if summary != replay.summary || certificates != replay.certificates {
        return Err(B3rEvidenceBundleError::InvalidPublishedShard);
    }
    for policy in summary
        .frontiers
        .robust
        .iter()
        .copied()
        .chain(std::iter::once(summary.best_single))
        .collect::<BTreeSet<_>>()
    {
        let audit: B3rPolicyAuditShardV2 = read_json(
            &root
                .join("audits")
                .join(format!("policy-{}.ledger", policy.hexadecimal())),
        )?;
        verify_policy_audit_shard_v2(&stored_manifest, &audit)?;
    }
    Ok(replay)
}

pub fn verify_complete_b3r_evidence_bundle_v2(
    root: &Path,
    config: &TspCorpusConfig,
) -> Result<B3rCompleteManifestV2, B3rEvidenceBundleError> {
    let replay = verify_b3r_evidence_payload_v2(root, config)?;
    let complete: B3rCompleteManifestV2 = read_json(&root.join("complete-manifest.json"))?;
    let audit_hashes = replay
        .summary
        .frontiers
        .robust
        .iter()
        .copied()
        .chain(std::iter::once(replay.summary.best_single))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|policy| {
            read_json::<B3rPolicyAuditShardV2>(
                &root
                    .join("audits")
                    .join(format!("policy-{}.ledger", policy.hexadecimal())),
            )
            .map(|audit| audit.shard_hash)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let ledger_root = ledger_root_v2(&replay.ordered_shard_hashes);
    let audit_root = audit_root_v2(&audit_hashes);
    if complete.schema_version != 2
        || complete.experiment_hash != replay.summary.experiment_hash
        || complete.ordered_shard_hashes != replay.ordered_shard_hashes
        || complete.ledger_root != ledger_root
        || complete.ordered_audit_hashes.as_ref() != audit_hashes.as_slice()
        || complete.audit_root != audit_root
        || complete.summary_hash != replay.summary.summary_hash
        || complete.frontier_certificate_root != replay.certificates.certificate_root
        || complete.semantic_bundle_root
            != semantic_bundle_root_v2(
                complete.experiment_hash,
                ledger_root,
                audit_root,
                complete.summary_hash,
                complete.frontier_certificate_root,
            )
        || complete.manifest_hash != complete_manifest_hash_v2(&complete)
    {
        return Err(B3rEvidenceBundleError::InvalidPublishedShard);
    }
    Ok(complete)
}

fn summary_hash_v2(summary: &B3rSummaryV2) -> Result<StableB3rSummaryHash, B3rEvidenceBundleError> {
    let mut canonical = summary.clone();
    canonical.summary_hash =
        StableB3rSummaryHash(semantic_identity("loomlab.b3r.summary.v2", "pending"));
    let value =
        serde_json::to_value(&canonical).map_err(|_| B3rEvidenceBundleError::Serialization)?;
    canonical_json_hash("loomlab.b3r.summary.v2", &value).map(StableB3rSummaryHash)
}

fn policy_certificate_hash_v2(certificate: &B3rPolicyCertificateV2) -> StableB3rCertificateRoot {
    let mut hash = writer("loomlab.b3r.policy-certificate.v2");
    hash.write_u32(certificate.schema_version);
    certificate.experiment_hash.0.write_canonical(&mut hash);
    certificate.policy.0.write_canonical(&mut hash);
    hash.write_u64(certificate.ordered_run_hashes.len() as u64);
    for run in certificate.ordered_run_hashes.iter() {
        run.0.write_canonical(&mut hash);
    }
    StableB3rCertificateRoot(hash.finish())
}

fn certificate_root_v2(certificates: &[B3rPolicyCertificateV2]) -> StableB3rCertificateRoot {
    let mut hash = writer("loomlab.b3r.frontier-certificate-root.v2");
    hash.write_u64(certificates.len() as u64);
    for certificate in certificates {
        certificate.certificate_hash.0.write_canonical(&mut hash);
    }
    StableB3rCertificateRoot(hash.finish())
}

fn ledger_root_v2(shards: &[StableB3rInstanceShardHash]) -> StableB3rLedgerRoot {
    let mut hash = writer("loomlab.b3r.instance-ledger-root.v2");
    hash.write_u64(shards.len() as u64);
    for shard in shards {
        shard.0.write_canonical(&mut hash);
    }
    StableB3rLedgerRoot(hash.finish())
}

fn audit_root_v2(audits: &[StableB3rPolicyAuditHash]) -> StableB3rLedgerRoot {
    let mut hash = writer("loomlab.b3r.audit-ledger-root.v2");
    hash.write_u64(audits.len() as u64);
    for audit in audits {
        audit.0.write_canonical(&mut hash);
    }
    StableB3rLedgerRoot(hash.finish())
}

fn semantic_bundle_root_v2(
    experiment: crate::loomlab::fingerprint::StableB3rExperimentHash,
    ledger: StableB3rLedgerRoot,
    audit: StableB3rLedgerRoot,
    summary: StableB3rSummaryHash,
    certificates: StableB3rCertificateRoot,
) -> StableB3rSemanticBundleRoot {
    let mut hash = writer("loomlab.b3r.semantic-bundle-root.v2");
    experiment.0.write_canonical(&mut hash);
    ledger.0.write_canonical(&mut hash);
    audit.0.write_canonical(&mut hash);
    summary.0.write_canonical(&mut hash);
    certificates.0.write_canonical(&mut hash);
    StableB3rSemanticBundleRoot(hash.finish())
}

fn complete_manifest_hash_v2(complete: &B3rCompleteManifestV2) -> StableB3rCompleteManifestHash {
    let mut hash = writer("loomlab.b3r.complete-manifest.v2");
    hash.write_u32(complete.schema_version);
    complete.experiment_hash.0.write_canonical(&mut hash);
    hash.write_u64(complete.ordered_shard_hashes.len() as u64);
    for shard in complete.ordered_shard_hashes.iter() {
        shard.0.write_canonical(&mut hash);
    }
    complete.ledger_root.0.write_canonical(&mut hash);
    hash.write_u64(complete.ordered_audit_hashes.len() as u64);
    for audit in complete.ordered_audit_hashes.iter() {
        audit.0.write_canonical(&mut hash);
    }
    complete.audit_root.0.write_canonical(&mut hash);
    complete.summary_hash.0.write_canonical(&mut hash);
    complete
        .frontier_certificate_root
        .0
        .write_canonical(&mut hash);
    complete.semantic_bundle_root.0.write_canonical(&mut hash);
    StableB3rCompleteManifestHash(hash.finish())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::atomic_metric::{
        AtomicMetricKey, MetricDirection, MetricTerm, SanitizedMetricTerm,
    };
    use crate::loomlab::experiment::{B3rPhysicalEvaluationConfig, B3rProgressLog};
    use crate::loomlab::tsp::{CorpusPartition, load_for_induction};
    use std::num::NonZeroUsize;
    use std::path::PathBuf;

    fn test_policies() -> Vec<SanitizedDecisionPolicy> {
        let distance = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
        ))
        .unwrap();
        let mst = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::SelectedMstReplacementSlack,
            MetricDirection::Minimize,
        ))
        .unwrap();
        vec![
            SanitizedDecisionPolicy::AllTied,
            SanitizedDecisionPolicy::Single { term: distance },
            SanitizedDecisionPolicy::Single { term: mst },
            SanitizedDecisionPolicy::Lexicographic2 {
                primary: mst,
                secondary: distance,
            },
        ]
    }

    fn budget() -> ExecutorBudget {
        ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 10_000_000,
            max_metric_work: crate::loomlab::metrics::WorkUnits(1_000_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        }
    }

    fn test_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("loomlab-{name}-{}", std::process::id()))
    }

    fn problems(count: usize) -> Vec<crate::loomlab::fingerprint::StableProblemHash> {
        let config = TspCorpusConfig::structural_extremes_v2();
        load_for_induction(&config, CorpusPartition::Discovery)
            .unwrap()
            .instances
            .iter()
            .filter(|instance| instance.city_count == 6)
            .take(count)
            .map(|instance| instance.problem_hash)
            .collect()
    }

    fn publish_fake_audits(writer_guard: &B3rEvidenceBundleWriterV2) {
        let replay =
            replay_instance_ledgers_v2(writer_guard.root(), &writer_guard.manifest).unwrap();
        for policy in replay
            .summary
            .frontiers
            .robust
            .iter()
            .copied()
            .chain(std::iter::once(replay.summary.best_single))
            .collect::<BTreeSet<_>>()
        {
            let audit_hash = crate::loomlab::fingerprint::StablePolicyInvarianceAuditHash(
                semantic_identity("loomlab.b3r.test-audit", &policy.hexadecimal()),
            );
            let shard = build_policy_audit_shard_v2(
                &writer_guard.manifest,
                policy,
                audit_hash,
                serde_json::json!({ "audit_hash": audit_hash }),
            )
            .unwrap();
            writer_guard.publish_policy_audit(&shard).unwrap();
        }
    }

    fn run_scoped(
        root: &Path,
        selected: &[crate::loomlab::fingerprint::StableProblemHash],
        workers: usize,
        first_limit: Option<usize>,
    ) -> B3rCompleteManifestV2 {
        let _ = std::fs::remove_dir_all(root);
        let config = TspCorpusConfig::structural_extremes_v2();
        let policies = test_policies();
        let writer_guard =
            B3rEvidenceBundleWriterV2::open_scoped(root, &config, selected, &policies).unwrap();
        writer_guard
            .evaluate_missing_instance_shards_limited(
                &config,
                budget(),
                B3rPhysicalEvaluationConfig {
                    schedule_version: 1,
                    workers: NonZeroUsize::new(workers).unwrap(),
                },
                B3rProgressLog::silent(),
                first_limit,
            )
            .unwrap();
        drop(writer_guard);
        let resumed =
            B3rEvidenceBundleWriterV2::open_scoped(root, &config, selected, &policies).unwrap();
        resumed
            .evaluate_missing_instance_shards(
                &config,
                budget(),
                B3rPhysicalEvaluationConfig {
                    schedule_version: 1,
                    workers: NonZeroUsize::new(workers).unwrap(),
                },
                B3rProgressLog::silent(),
            )
            .unwrap();
        publish_fake_audits(&resumed);
        let complete =
            finalize_b3r_evidence_bundle_v2(&resumed, &config, budget(), B3rProgressLog::silent())
                .unwrap();
        assert_eq!(
            complete,
            verify_complete_b3r_evidence_bundle_v2(root, &config).unwrap()
        );
        complete
    }

    fn representative_policies() -> Vec<SanitizedDecisionPolicy> {
        let candidate = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::CandidateEdgeWeight,
            MetricDirection::Minimize,
        ))
        .unwrap();
        let mst = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::SelectedMstReplacementSlack,
            MetricDirection::Minimize,
        ))
        .unwrap();
        let endpoint = SanitizedMetricTerm::from_term(MetricTerm::new(
            AtomicMetricKey::EndpointIncidentRankWorst,
            MetricDirection::Minimize,
        ))
        .unwrap();
        vec![
            SanitizedDecisionPolicy::AllTied,
            SanitizedDecisionPolicy::Single { term: candidate },
            SanitizedDecisionPolicy::Single { term: mst },
            SanitizedDecisionPolicy::Single { term: endpoint },
            SanitizedDecisionPolicy::Lexicographic2 {
                primary: mst,
                secondary: endpoint,
            },
            SanitizedDecisionPolicy::Lexicographic2 {
                primary: endpoint,
                secondary: mst,
            },
        ]
    }

    fn ten_problem_smoke() -> Vec<crate::loomlab::fingerprint::StableProblemHash> {
        let config = TspCorpusConfig::structural_extremes_v2();
        let corpus = load_for_induction(&config, CorpusPartition::Discovery).unwrap();
        let mut selected = Vec::with_capacity(10);
        for family in crate::loomlab::tsp::TspInstanceFamily::ALL {
            for city_count in [6_usize, 10_usize] {
                selected.push(
                    corpus
                        .instances
                        .iter()
                        .find(|instance| {
                            instance.family == family && instance.city_count == city_count
                        })
                        .unwrap()
                        .problem_hash,
                );
            }
        }
        selected
    }

    fn rehearsal_root(replay: &B3rBundleReplayV2) -> StableB3rSemanticBundleRoot {
        semantic_bundle_root_v2(
            replay.summary.experiment_hash,
            ledger_root_v2(&replay.ordered_shard_hashes),
            audit_root_v2(&[]),
            replay.summary.summary_hash,
            replay.certificates.certificate_root,
        )
    }

    fn run_rehearsal(
        root: &Path,
        selected: &[crate::loomlab::fingerprint::StableProblemHash],
        policies: &[SanitizedDecisionPolicy],
        workers: usize,
    ) -> StableB3rSemanticBundleRoot {
        let config = TspCorpusConfig::structural_extremes_v2();
        let writer_guard =
            B3rEvidenceBundleWriterV2::open_scoped(root, &config, selected, policies).unwrap();
        writer_guard
            .evaluate_missing_instance_shards(
                &config,
                budget(),
                B3rPhysicalEvaluationConfig {
                    schedule_version: 1,
                    workers: NonZeroUsize::new(workers).unwrap(),
                },
                B3rProgressLog::stderr(),
            )
            .unwrap();
        rehearsal_root(
            &replay_instance_ledgers_v2(writer_guard.root(), &writer_guard.manifest).unwrap(),
        )
    }

    fn assert_json_tamper_rejected(
        root: &Path,
        path: &Path,
        mutate: impl FnOnce(&mut serde_json::Value),
    ) {
        let original = std::fs::read(path).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&original).unwrap();
        mutate(&mut value);
        std::fs::write(path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
        assert!(
            verify_complete_b3r_evidence_bundle_v2(
                root,
                &TspCorpusConfig::structural_extremes_v2()
            )
            .is_err(),
            "tampering unexpectedly verified: {}",
            path.display()
        );
        std::fs::write(path, original).unwrap();
        verify_complete_b3r_evidence_bundle_v2(root, &TspCorpusConfig::structural_extremes_v2())
            .unwrap();
    }

    #[test]
    fn b3r_v2_schedule_and_interrupted_resume_have_one_semantic_root() {
        let selected = problems(2);
        let roots = [
            test_root("b3r-v2-schedule-one"),
            test_root("b3r-v2-schedule-two"),
            test_root("b3r-v2-schedule-pinned"),
        ];
        let one = run_scoped(&roots[0], &selected, 1, None);
        let two = run_scoped(&roots[1], &selected, 2, Some(1));
        let pinned = run_scoped(&roots[2], &selected, 16, None);
        assert_eq!(one.semantic_bundle_root, two.semantic_bundle_root);
        assert_eq!(one.semantic_bundle_root, pinned.semantic_bundle_root);
        for root in roots {
            std::fs::remove_dir_all(root).unwrap();
        }
    }

    #[test]
    fn b3r_v2_checker_rejects_missing_and_tampered_evidence() {
        let selected = problems(1);
        let root = test_root("b3r-v2-tamper");
        run_scoped(&root, &selected, 2, None);
        let summary_path = root.join("summary.json");
        assert_json_tamper_rejected(&root, &summary_path, |summary| {
            summary["policies"][0]["aggregate"]["completed"] = serde_json::json!(999);
        });

        let certificates_path = root.join("frontier-certificates.ledger");
        assert_json_tamper_rejected(&root, &certificates_path, |certificates| {
            certificates["certificates"][0]["ordered_run_hashes"]
                .as_array_mut()
                .unwrap()
                .pop();
        });

        let audit_path = std::fs::read_dir(root.join("audits"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| path.extension().and_then(|value| value.to_str()) == Some("ledger"))
            .unwrap();
        assert_json_tamper_rejected(&root, &audit_path, |audit| {
            audit["audit_record"]["audit_hash"] = serde_json::json!("tampered");
        });

        let shard = std::fs::read_dir(root.join("shards"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| path.extension().and_then(|value| value.to_str()) == Some("ledger"))
            .unwrap();
        assert_json_tamper_rejected(&root, &shard, |instance| {
            instance["ordered_runs"][0]["record"]["completed"] = serde_json::json!(false);
        });
        assert_json_tamper_rejected(&root, &shard, |instance| {
            instance["ordered_runs"].as_array_mut().unwrap().swap(0, 1);
        });
        assert_json_tamper_rejected(&root, &shard, |instance| {
            instance["experiment_hash"] =
                serde_json::to_value(crate::loomlab::fingerprint::StableB3rExperimentHash(
                    semantic_identity("loomlab.b3r.test-stale-experiment", "stale"),
                ))
                .unwrap();
        });

        let complete_path = root.join("complete-manifest.json");
        assert_json_tamper_rejected(&root, &complete_path, |complete| {
            complete["semantic_bundle_root"] =
                serde_json::to_value(crate::loomlab::fingerprint::StableB3rSemanticBundleRoot(
                    semantic_identity("loomlab.b3r.test-complete-tamper", "tampered"),
                ))
                .unwrap();
        });

        std::fs::remove_file(shard).unwrap();
        assert!(
            verify_complete_b3r_evidence_bundle_v2(
                &root,
                &TspCorpusConfig::structural_extremes_v2()
            )
            .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "long orthogonal rehearsal: full discovery corpus times representative policies"]
    fn b3r_v2_full_corpus_representative_policy_schedule_rehearsal() {
        let config = TspCorpusConfig::structural_extremes_v2();
        let selected = load_for_induction(&config, CorpusPartition::Discovery)
            .unwrap()
            .instances
            .iter()
            .map(|instance| instance.problem_hash)
            .collect::<Vec<_>>();
        let policies = representative_policies();
        let roots = [
            test_root("b3r-v2-full-corpus-w1"),
            test_root("b3r-v2-full-corpus-w2"),
            test_root("b3r-v2-full-corpus-w16"),
        ];
        let one = run_rehearsal(&roots[0], &selected, &policies, 1);
        let two = run_rehearsal(&roots[1], &selected, &policies, 2);
        let pinned = run_rehearsal(&roots[2], &selected, &policies, 16);
        assert_eq!(one, two);
        assert_eq!(one, pinned);
    }

    #[test]
    #[ignore = "long orthogonal rehearsal: complete grammar times ten predeclared instances"]
    fn b3r_v2_full_grammar_ten_instance_schedule_rehearsal() {
        let selected = ten_problem_smoke();
        let policies = sanitized_policies();
        let roots = [
            test_root("b3r-v2-full-grammar-w1"),
            test_root("b3r-v2-full-grammar-w2"),
            test_root("b3r-v2-full-grammar-w16"),
        ];
        let one = run_rehearsal(&roots[0], &selected, &policies, 1);
        let two = run_rehearsal(&roots[1], &selected, &policies, 2);
        let pinned = run_rehearsal(&roots[2], &selected, &policies, 16);
        assert_eq!(one, two);
        assert_eq!(one, pinned);
    }
}
