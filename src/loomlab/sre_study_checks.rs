//! PROPOSED: Pure R1 contract controls, exercised only on synthetic qualification
//! records. These functions authenticate no external evidence, enforce no OS
//! resource limit and grant no study, release or compiler-phase authority.

use super::sre_study_identity::{Digest, IdentityError, ascii_fields, first_u64};
use std::collections::BTreeMap;

pub const BOOTSTRAP_REPLICATES: usize = 20_000;
pub const BOOTSTRAP_KEY: &str = "SRE-EVAL-0035-v1|bootstrap";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckError {
    InvalidFailureCombination,
    IncompletePopulation,
    ConfigurationMismatch,
    RefitAlreadyAttempted,
    RetryRefused,
    InvalidCell,
    InvalidSourceIds,
    DuplicateSourceId,
    InvalidIndex,
    CounterOverflow,
    NonFinite,
    Unsorted,
    WrongReplicateCount,
    Identity(IdentityError),
}

impl From<IdentityError> for CheckError {
    fn from(error: IdentityError) -> Self {
        Self::Identity(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailurePhase {
    CvCandidateFit,
    CvNoEligibleConfig,
    FinalRefit,
    BaselineFit,
    CalibrationFit,
    FrozenInference,
    OptionalFeature,
    RawReachedFeature,
    FeatureNumeric,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptimizerFailure {
    NonFinite,
    NonConvergence,
    IterationLimit,
    WallLimit,
    ResourceRefusal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalCause {
    Timeout,
    Allocation,
    UnsupportedDomain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Optimizer(OptimizerFailure),
    ControlledRefusal(RefusalCause),
    NoEligibleConfiguration,
    OneClass,
    FrozenCorruption,
    FeatureCorruption,
    TeacherContradiction,
    LabelOrOracleLeakage,
    SourceBuildInputDrift,
    InvalidCompletedTour,
    UncontrolledCapOrCleanup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FailureContext {
    pub phase: FailurePhase,
    pub failure: Failure,
    pub admitted_inputs_valid: bool,
    pub frozen_raw_valid: bool,
    pub controlled_retirement: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureAction {
    ConfigurationUnavailable,
    ModelUnavailable,
    BaselineProbabilityUnavailable,
    IdentityCalibration,
    GroupMissing,
    RecordUnavailable,
    GlobalStop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recovery {
    action: FailureAction,
}

impl Recovery {
    pub fn action(self) -> FailureAction {
        self.action
    }

    pub fn quarantine(self) -> bool {
        self.action == FailureAction::GlobalStop
    }

    pub fn descriptive_nn_only(self) -> bool {
        self.action == FailureAction::ModelUnavailable
    }

    pub fn calibration_parameters(self) -> Option<(i8, i8)> {
        (self.action == FailureAction::IdentityCalibration).then_some((1, 0))
    }

    pub fn whole_group_missing(self) -> bool {
        self.action == FailureAction::GroupMissing
    }
}

/// SOURCE: R29 global integrity precedence is evaluated before local recovery.
pub fn failure_policy(context: FailureContext) -> Result<Recovery, CheckError> {
    use Failure as F;
    use FailureAction as A;
    use FailurePhase as P;
    let global = !context.admitted_inputs_valid
        || !context.controlled_retirement
        || matches!(
            context.failure,
            F::FrozenCorruption
                | F::FeatureCorruption
                | F::TeacherContradiction
                | F::LabelOrOracleLeakage
                | F::SourceBuildInputDrift
                | F::InvalidCompletedTour
                | F::UncontrolledCapOrCleanup
        )
        || (matches!(context.phase, P::CalibrationFit | P::FrozenInference)
            && !context.frozen_raw_valid)
        || (matches!(context.phase, P::FrozenInference | P::FeatureNumeric)
            && context.failure == F::Optimizer(OptimizerFailure::NonFinite));
    let action = if global {
        A::GlobalStop
    } else {
        match (context.phase, context.failure) {
            (P::CvCandidateFit, F::Optimizer(_)) => A::ConfigurationUnavailable,
            (P::CvNoEligibleConfig, F::NoEligibleConfiguration)
            | (P::FinalRefit, F::Optimizer(_)) => A::ModelUnavailable,
            (P::BaselineFit, F::Optimizer(_)) => A::BaselineProbabilityUnavailable,
            (P::CalibrationFit, F::Optimizer(_) | F::OneClass) => A::IdentityCalibration,
            (P::OptionalFeature, F::ControlledRefusal(_)) => A::GroupMissing,
            (
                P::RawReachedFeature,
                F::ControlledRefusal(RefusalCause::Timeout | RefusalCause::Allocation),
            ) => A::RecordUnavailable,
            _ => return Err(CheckError::InvalidFailureCombination),
        }
    };
    Ok(Recovery { action })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredPopulation {
    Training,
    Calibration,
    SolverValidation,
}

impl RequiredPopulation {
    pub fn planned(self) -> usize {
        match self {
            Self::Training => 240,
            Self::Calibration | Self::SolverValidation => 80,
        }
    }
}

/// SOURCE: Presence denotes a supplied exact-table admission receipt, not a label.
pub fn require_complete_population(
    stage: RequiredPopulation,
    admitted: &[bool],
) -> Result<(), CheckError> {
    if admitted.len() != stage.planned() || admitted.iter().any(|value| !value) {
        return Err(CheckError::IncompletePopulation);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldOutcome {
    Converged,
    BoundedFailure,
    NotAttemptedConfigFailed,
}

pub fn configuration_eligible(
    folds: [FoldOutcome; 4],
    all_configuration_rows_retained: bool,
) -> Result<bool, CheckError> {
    if !all_configuration_rows_retained {
        return Err(CheckError::IncompletePopulation);
    }
    let mut failed = false;
    for fold in folds {
        match fold {
            FoldOutcome::Converged => {}
            FoldOutcome::BoundedFailure => failed = true,
            FoldOutcome::NotAttemptedConfigFailed if failed => {}
            FoldOutcome::NotAttemptedConfigFailed => {
                return Err(CheckError::InvalidFailureCombination);
            }
        }
    }
    Ok(!failed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefitState {
    NotAttempted,
    Complete,
    Unavailable,
}

pub struct SelectedRefit {
    selected: String,
    state: RefitState,
}

impl SelectedRefit {
    pub fn new(selected: &str) -> Result<Self, CheckError> {
        ascii_fields(&[selected])?;
        Ok(Self {
            selected: selected.to_owned(),
            state: RefitState::NotAttempted,
        })
    }

    pub fn record(&mut self, configuration: &str, success: bool) -> Result<RefitState, CheckError> {
        if self.state != RefitState::NotAttempted {
            return Err(CheckError::RefitAlreadyAttempted);
        }
        if configuration != self.selected {
            return Err(CheckError::ConfigurationMismatch);
        }
        self.state = if success {
            RefitState::Complete
        } else {
            RefitState::Unavailable
        };
        Ok(self.state)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryCause {
    Infrastructure,
    Arithmetic,
    Optimization,
    ResourceRefusal,
    Labels,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryRequest {
    pub cause: RetryCause,
    pub identical_input_source_config: bool,
    pub comparative_outcome_inspected: bool,
    pub full_paired_block_rerun: bool,
    pub both_attempts_retained_and_charged: bool,
    pub designated_retry_for_all_arms: bool,
    pub caps_unchanged: bool,
}

#[derive(Default)]
pub struct RetryLedger {
    used: bool,
}

impl RetryLedger {
    /// SOURCE: Pure receipt control; this does not authenticate the cause/bytes.
    pub fn authorize(&mut self, request: RetryRequest) -> Result<(), CheckError> {
        if self.used
            || request.cause != RetryCause::Infrastructure
            || !request.identical_input_source_config
            || request.comparative_outcome_inspected
            || !request.full_paired_block_rerun
            || !request.both_attempts_retained_and_charged
            || !request.designated_retry_for_all_arms
            || !request.caps_unchanged
        {
            return Err(CheckError::RetryRefused);
        }
        self.used = true;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollectionState {
    Collecting,
    Stopped,
    Complete,
}

#[derive(Clone, Copy, Debug)]
pub struct Evidence {
    pub collection: CollectionState,
    pub locked_n20_planned: usize,
    pub locked_n20_complete: usize,
    pub required_scores_complete: bool,
    pub required_tours_complete: bool,
    pub primary_and_ablation_containment_complete: bool,
    pub required_models_available: bool,
    pub tours_feasible_and_independently_recosted: bool,
    pub identities_freeze_custody_valid: bool,
    pub diagnostics_reported: bool,
    pub unexpected_covariance_or_leakage_failure: bool,
    pub global_stop: bool,
    pub optional_groups_missing: bool,
    pub identity_calibration_used: bool,
}

impl Evidence {
    /// SOURCE: Boolean admission receipts are caller preconditions, not proofs.
    pub fn admissible(self) -> bool {
        self.collection == CollectionState::Complete
            && self.locked_n20_planned == 56
            && self.locked_n20_complete == 56
            && self.required_scores_complete
            && self.required_tours_complete
            && self.primary_and_ablation_containment_complete
            && self.required_models_available
            && self.tours_feasible_and_independently_recosted
            && self.identities_freeze_custody_valid
            && self.diagnostics_reported
            && !self.unexpected_covariance_or_leakage_failure
            && !self.global_stop
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Estimate {
    pub point: f64,
    pub simultaneous_lower: f64,
}

#[derive(Clone, Debug)]
pub struct Contrasts {
    /// SOURCE: FULL versus RAW, RAW_CAPACITY, calibrated clipped loss gain.
    pub hp: [Option<Estimate>; 2],
    /// SOURCE: MINUS_PROXY, MINUS_LANDMARK, MINUS_TREE, MINUS_ALPHA loss gain.
    pub hr: [Option<Estimate>; 4],
    /// SOURCE: WORK then WALL, each RAW, RAW_CAPACITY, NN, ALPHA_BASELINE gap gain.
    pub hq: [Option<Estimate>; 8],
    /// SOURCE: k4 survival FULL minus RAW, RAW_CAPACITY, NN, ALPHA_BASELINE.
    pub hs: [Option<Estimate>; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Headline {
    PartialInconclusive,
    PredictionAndSolver,
    PredictionOnly,
    SolverOnly,
    NoAffirmativeSignal,
}

pub fn headline(e: bool, p0: bool, q0: bool, h0: bool) -> Headline {
    if !e {
        Headline::PartialInconclusive
    } else {
        match (p0, q0 && h0) {
            (true, true) => Headline::PredictionAndSolver,
            (true, false) => Headline::PredictionOnly,
            (false, true) => Headline::SolverOnly,
            (false, false) => Headline::NoAffirmativeSignal,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Decision {
    pub e: bool,
    pub p0: bool,
    pub q0: bool,
    pub h0: bool,
    pub prediction_bank: bool,
    pub useful_solver_guidance: bool,
    pub representation_contribution: [bool; 4],
    pub headline: Headline,
}

pub fn decide(evidence: Evidence, input: &Contrasts) -> Result<Decision, CheckError> {
    let all = || {
        input
            .hp
            .iter()
            .chain(&input.hr)
            .chain(&input.hq)
            .chain(&input.hs)
    };
    for value in all().flatten() {
        if !value.point.is_finite() || !value.simultaneous_lower.is_finite() {
            return Err(CheckError::NonFinite);
        }
    }
    let e = evidence.admissible() && all().all(Option::is_some);
    let gain = |value: &Option<Estimate>, threshold| {
        value.is_some_and(|v| v.point >= threshold && v.simultaneous_lower > 0.0)
    };
    let p0 = input.hp.iter().all(|v| gain(v, 0.01));
    let q0 = input.hq.iter().all(|v| gain(v, 0.005));
    let h0 = input
        .hs
        .iter()
        .all(|v| v.is_some_and(|x| x.simultaneous_lower > -0.05));
    Ok(Decision {
        e,
        p0,
        q0,
        h0,
        prediction_bank: e && p0,
        useful_solver_guidance: e && q0 && h0,
        representation_contribution: input.hr.map(|v| e && p0 && gain(&v, 0.0025)),
        headline: headline(e, p0, q0, h0),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Split {
    Train,
    Calibration,
    SolverValidation,
    IidTest,
    SizeTest,
    FamilyTest,
    JointTest,
}

impl Split {
    fn token(self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Calibration => "calibration",
            Self::SolverValidation => "solver_validation",
            Self::IidTest => "iid_test",
            Self::SizeTest => "size_test",
            Self::FamilyTest => "family_test",
            Self::JointTest => "joint_test",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellId {
    split: Split,
    family: u8,
    n: u8,
}

impl CellId {
    pub fn new(split: Split, family: u8, n: u8) -> Result<Self, CheckError> {
        let development = (1..=5).contains(&family);
        let held = (6..=7).contains(&family);
        let small = matches!(n, 6 | 8 | 12 | 16);
        let valid = match split {
            Split::Train | Split::Calibration | Split::SolverValidation | Split::IidTest => {
                development && small
            }
            Split::SizeTest => development && n == 20,
            Split::FamilyTest => held && small,
            Split::JointTest => held && n == 20,
        };
        if !valid {
            return Err(CheckError::InvalidCell);
        }
        Ok(Self { split, family, n })
    }

    pub fn token(self) -> String {
        format!("{}|F{}|{}", self.split.token(), self.family, self.n)
    }

    pub fn planned(self) -> usize {
        match self.split {
            Split::Train => 12,
            Split::Calibration | Split::SolverValidation => 4,
            _ => 8,
        }
    }

    pub fn base_id(self, index: usize) -> Result<String, CheckError> {
        if index >= self.planned() {
            return Err(CheckError::InvalidIndex);
        }
        Ok(format!("SRE-EVAL-0035-v1|{}|{index:04}", self.token()))
    }
}

pub fn bootstrap_ascii(
    cell: CellId,
    replicate: usize,
    draw: usize,
    attempt: u64,
) -> Result<String, CheckError> {
    if replicate >= BOOTSTRAP_REPLICATES || draw >= cell.planned() {
        return Err(CheckError::InvalidIndex);
    }
    Ok(format!(
        "{BOOTSTRAP_KEY}|{replicate}|{}|{draw}|{attempt}",
        cell.token()
    ))
}

pub fn bootstrap_digest(
    cell: CellId,
    replicate: usize,
    draw: usize,
    attempt: u64,
) -> Result<Digest, CheckError> {
    Ok(ascii_fields(&[&bootstrap_ascii(
        cell, replicate, draw, attempt,
    )?])?)
}

pub fn uniform_index(value: u64, m: usize) -> Result<Option<usize>, CheckError> {
    if m == 0 || m > 680 {
        return Err(CheckError::InvalidIndex);
    }
    let limit = ((1_u128 << 64) / m as u128) * m as u128;
    Ok(((value as u128) < limit).then_some((value % m as u64) as usize))
}

fn sample_index_with(
    m: usize,
    mut value: impl FnMut(u64) -> Result<u64, CheckError>,
) -> Result<(usize, u64), CheckError> {
    let mut attempt = 0_u64;
    loop {
        if let Some(index) = uniform_index(value(attempt)?, m)? {
            return Ok((index, attempt));
        }
        attempt = attempt.checked_add(1).ok_or(CheckError::CounterOverflow)?;
    }
}

pub fn bootstrap_indices(cell: CellId, replicate: usize) -> Result<Vec<usize>, CheckError> {
    if replicate >= BOOTSTRAP_REPLICATES {
        return Err(CheckError::InvalidIndex);
    }
    (0..cell.planned())
        .map(|draw| {
            sample_index_with(cell.planned(), |attempt| {
                Ok(first_u64(bootstrap_digest(cell, replicate, draw, attempt)?))
            })
            .map(|(index, _)| index)
        })
        .collect()
}

pub struct CanonicalCell {
    cell: CellId,
    sources: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Observation {
    pub base_id: String,
    pub value: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Availability {
    Available(f64),
    Unavailable { planned: usize, observed: usize },
}

#[derive(Clone, Debug)]
pub struct SampledCell {
    pub source_indices: Vec<usize>,
    pub mean: Availability,
}

impl CanonicalCell {
    pub fn new(cell: CellId, source_ids: &[String]) -> Result<Self, CheckError> {
        if source_ids.len() != cell.planned() {
            return Err(CheckError::InvalidSourceIds);
        }
        let mut sources = source_ids.to_vec();
        sources.sort();
        for (index, id) in sources.iter().enumerate() {
            if id != &cell.base_id(index)? {
                return Err(CheckError::InvalidSourceIds);
            }
        }
        Ok(Self { cell, sources })
    }

    pub fn source_ids(&self) -> &[String] {
        &self.sources
    }

    pub fn resample(
        &self,
        replicate: usize,
        records: &[Observation],
    ) -> Result<SampledCell, CheckError> {
        if records.len() != self.sources.len() {
            return Err(CheckError::InvalidSourceIds);
        }
        let mut joined = BTreeMap::new();
        for record in records {
            if self.sources.binary_search(&record.base_id).is_err() {
                return Err(CheckError::InvalidSourceIds);
            }
            if record.value.is_some_and(|value| !value.is_finite()) {
                return Err(CheckError::NonFinite);
            }
            if joined
                .insert(record.base_id.as_str(), record.value)
                .is_some()
            {
                return Err(CheckError::DuplicateSourceId);
            }
        }
        let source_indices = bootstrap_indices(self.cell, replicate)?;
        let observed = records
            .iter()
            .filter(|record| record.value.is_some())
            .count();
        let mean = if observed != self.sources.len() {
            Availability::Unavailable {
                planned: self.sources.len(),
                observed,
            }
        } else {
            let mut sum = 0.0;
            for &index in &source_indices {
                sum += joined[&self.sources[index].as_str()].ok_or(CheckError::InvalidSourceIds)?;
            }
            let value = sum / self.sources.len() as f64;
            if !value.is_finite() {
                return Err(CheckError::NonFinite);
            }
            Availability::Available(value)
        };
        Ok(SampledCell {
            source_indices,
            mean,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Tail {
    OrdinaryLower,
    OrdinaryUpper,
    SimultaneousLower,
    SimultaneousUpper,
}

impl Tail {
    pub fn fraction(self) -> (u128, u128) {
        match self {
            Self::OrdinaryLower => (1, 40),
            Self::OrdinaryUpper => (39, 40),
            Self::SimultaneousLower => (1, 720),
            Self::SimultaneousUpper => (719, 720),
        }
    }
}

/// SOURCE: Exact integer tail/index arithmetic; f64 is only an observation value.
pub fn type7(sorted: &[Option<f64>], tail: Tail) -> Result<Availability, CheckError> {
    if sorted.len() != BOOTSTRAP_REPLICATES {
        return Err(CheckError::WrongReplicateCount);
    }
    if sorted.iter().flatten().any(|value| !value.is_finite()) {
        return Err(CheckError::NonFinite);
    }
    let observed = sorted.iter().flatten().count();
    if observed != sorted.len() {
        return Ok(Availability::Unavailable {
            planned: sorted.len(),
            observed,
        });
    }
    if sorted.windows(2).any(|pair| pair[0] > pair[1]) {
        return Err(CheckError::Unsorted);
    }
    let (numerator, denominator) = tail.fraction();
    let h = (sorted.len() - 1) as u128 * numerator;
    let j = (h / denominator) as usize;
    let fraction = (h % denominator) as f64 / denominator as f64;
    let lower = sorted[j].ok_or(CheckError::InvalidIndex)?;
    let upper = sorted[(j + 1).min(sorted.len() - 1)].ok_or(CheckError::InvalidIndex)?;
    let value = (1.0 - fraction) * lower + fraction * upper;
    if !value.is_finite() {
        return Err(CheckError::NonFinite);
    }
    Ok(Availability::Available(value))
}

#[cfg(test)]
mod tests;
