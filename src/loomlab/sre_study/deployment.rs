//! PROPOSED: Cold WORK/WALL deployment over the exact G08-05/10/11/12 leaves.
//! No study data, fitting, output cache, process launcher or cap enforcer lives here.
//! G10 owns the enclosing hard deadline and the actual post-return lifecycle witness.

use super::{cv, features, prediction};
use crate::loomlab::sre_search::{Guidance, SearchCore, SearchStats};
use crate::loomlab::sre_search_work::{
    self as work, AdmittedProblem, CostDomain, OperationStats, WorkSnapshot,
};
use crate::loomlab::sre_study_identity::{Digest, Track, start_priority};
use std::time::{Duration, Instant};

pub const VERSION: &str = "sre-g08-13-cold-deployment-v1";
pub const PROCESS_BYTES: u64 = 1_610_612_736;
pub const PHASES: usize = 9;

pub fn allowance(track: Track) -> Duration {
    Duration::from_secs(match track {
        Track::Work => 30,
        Track::Wall => 2,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Phase {
    Admission,
    CanonicalFallback,
    Features,
    Inference,
    Ordering,
    Search,
    ReceiptExport,
    Cleanup,
    Reporting,
}

/// SOURCE: These are interface bindings, not evidence that a native cap was set.
/// The actual G10 implementation/readback must be independently bound by the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupervisorBinding {
    pub implementation_sha256: Digest,
    pub source_subject_sha256: Digest,
    pub lineage_identity: [u64; 2],
    pub process_bytes: u64,
    pub aggregate_bytes: u64,
    pub deployment_wall: Duration,
    pub work_limit: Option<u64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkerState {
    Ready,
    ControlledLimit,
    Uncontrolled,
}

/// PROPOSED: A borrowed enclosing timer starts before admission/fallback/features.
/// `settle_operations` retires outstanding operations, NOT the calling process.
/// Actual process/Job retirement, release and complete CLI return follow this call
/// in G10. No default/native-success implementation is supplied by this module.
pub trait Supervisor {
    fn binding(&self) -> SupervisorBinding;
    fn elapsed(&mut self) -> Duration;
    fn checkpoint(&mut self) -> WorkerState;
    fn settle_operations(&mut self) -> Result<u64, WorkerState>;
}

pub enum ModelAccess<'a> {
    NotRequired,
    Frozen(&'a prediction::FrozenModel),
    Unavailable(prediction::UnavailableReason),
}
pub struct Request<'a> {
    pub rows: &'a [Vec<u64>],
    pub mapping: &'a [usize],
    pub base_id: &'a str,
    pub instance_id: &'a str,
    pub stage: cv::DataStage,
    pub method: prediction::Method,
    pub track: Track,
    pub model: ModelAccess<'a>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    Deadline,
    Cancelled,
    ControlledLimit,
    Allocation,
    Clock,
    SupervisorBinding,
    Lifecycle,
    Work(work::Failure),
    RequiredFeature(features::Cause),
    OptionalFeature(features::Cause),
    FeatureIntegrity(features::Cause),
    FrozenIntegrity(prediction::Error),
    RankingUnavailable,
    MissingFrozenArtifact,
}
impl Cause {
    fn global(&self) -> bool {
        match self {
            Self::Work(f) => f.action == work::Action::GlobalStop,
            Self::FeatureIntegrity(_)
            | Self::FrozenIntegrity(_)
            | Self::Clock
            | Self::SupervisorBinding
            | Self::Lifecycle
            | Self::MissingFrozenArtifact => true,
            _ => false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incident {
    pub phase: Phase,
    pub cause: Cause,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    ValidatedIncumbent,
    Unavailable,
    GlobalStop,
}

#[derive(Clone, Debug, Default)]
pub struct PhaseRecord {
    pub attempts: u64,
    pub accepted: u64,
    pub elapsed: Duration,
    pub work_before: u64,
    pub work_after: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Incumbent {
    pub order: Vec<usize>,
    pub normalized_order: Vec<usize>,
    pub cost: u64,
    pub identity: work::ProblemIdentity,
}
pub struct Report {
    pub version: &'static str,
    pub outcome: Outcome,
    pub requested_method: prediction::Method,
    pub effective_method: prediction::Method,
    pub model_failure: Option<prediction::UnavailableReason>,
    pub nn_descriptive_fallback: bool,
    pub frozen_inference_applied: bool,
    pub guidance_applied: bool,
    pub solution: Option<Incumbent>,
    /// SOURCE: Retained for incident diagnosis even when no positive result exists.
    pub last_valid_incumbent: Option<Incumbent>,
    pub first_status: Option<Incident>,
    pub integrity_override: Option<Incident>,
    pub work: WorkSnapshot,
    pub search: SearchStats,
    pub receipt_operations: OperationStats,
    pub phases: [PhaseRecord; PHASES],
    pub elapsed: Duration,
    pub overrun: Duration,
    pub feature_report: Option<features::FeatureReport>,
    pub model_identities: Option<prediction::ModelIdentities>,
    pub raw_predictions: Option<prediction::ArtifactIdentity>,
    pub calibrated_predictions: Option<prediction::ArtifactIdentity>,
    pub supervisor_binding: SupervisorBinding,
    pub operations_settled: bool,
    pub requires_g10_post_return_retirement: bool,
    pub qualification_accepted: bool,
}

trait TimeSource {
    fn now(&mut self) -> Duration;
    fn edge(&mut self, _phase: Phase, _entering: bool) {}
}
struct SystemTime(Instant);
impl TimeSource for SystemTime {
    fn now(&mut self) -> Duration {
        self.0.elapsed()
    }
}
struct Mark {
    phase: Phase,
    start: Duration,
}
struct Runtime<'a, C: TimeSource, S: Supervisor> {
    clock: &'a mut C,
    supervisor: &'a mut S,
    limit: Duration,
    local_last: Duration,
    outer_last: Duration,
    now: Duration,
    phase: Phase,
    records: [PhaseRecord; PHASES],
    global: Option<Cause>,
    controlled: bool,
    settling: bool,
}
impl<C: TimeSource, S: Supervisor> Runtime<'_, C, S> {
    fn sample(&mut self) -> Duration {
        let local = self.clock.now();
        let outer = self.supervisor.elapsed();
        if local < self.local_last || outer < self.outer_last {
            self.global = Some(Cause::Clock);
        }
        self.local_last = local;
        self.outer_last = outer;
        self.now = local.max(outer);
        self.now
    }
    fn health(&mut self) -> Result<(), Cause> {
        if !self.settling {
            match self.supervisor.checkpoint() {
                WorkerState::Ready => {}
                WorkerState::ControlledLimit => self.controlled = true,
                WorkerState::Uncontrolled => self.global = Some(Cause::Lifecycle),
            }
        }
        self.sample();
        if let Some(cause) = &self.global {
            return Err(cause.clone());
        }
        if self.controlled {
            return Err(Cause::ControlledLimit);
        }
        if self.now >= self.limit {
            return Err(Cause::Deadline);
        }
        Ok(())
    }
    fn begin(&mut self, phase: Phase, used: u64) -> Result<Mark, Incident> {
        self.phase = phase;
        self.clock.edge(phase, true);
        let start = self.sample();
        let row = &mut self.records[phase as usize];
        row.attempts += 1;
        row.work_before = used;
        row.work_after = used;
        if let Err(cause) = self.health() {
            // A rejected entry has no Mark/end call: close its own measured time.
            let end = self.sample();
            self.records[phase as usize].elapsed += end.saturating_sub(start);
            return Err(Incident { phase, cause });
        }
        Ok(Mark { phase, start })
    }
    fn end<T>(&mut self, mark: Mark, used: u64, result: Result<T, Cause>) -> Result<T, Incident> {
        self.clock.edge(mark.phase, false);
        let health = self.health();
        // Integrity returned by the actual leaf wins over local clock/cap state.
        let result = match result {
            Err(cause) if cause.global() => Err(cause),
            Err(cause) => match health {
                Err(global) if global.global() => Err(global),
                _ => Err(cause),
            },
            Ok(value) => match health {
                Err(cause) => {
                    drop(value);
                    Err(cause)
                }
                Ok(()) => Ok(value),
            },
        };
        // Destruction of a rejected product is part of the same measured phase.
        let end = self.sample();
        let row = &mut self.records[mark.phase as usize];
        row.elapsed += end.saturating_sub(mark.start);
        row.work_after = used;
        if result.is_ok() {
            row.accepted += 1;
        }
        result.map_err(|cause| Incident {
            phase: mark.phase,
            cause,
        })
    }
    fn cleanup(&mut self, start: Duration) -> Result<(), Incident> {
        self.phase = Phase::Cleanup;
        self.settling = true;
        let settled = self.supervisor.settle_operations();
        self.clock.edge(Phase::Cleanup, false);
        let end = self.sample();
        let record = &mut self.records[Phase::Cleanup as usize];
        record.attempts += 1;
        record.elapsed += end.saturating_sub(start);
        let result = match settled {
            Ok(0) => Ok(()),
            _ => Err(Cause::Lifecycle),
        };
        if result.is_ok() && end < self.limit {
            record.accepted += 1;
        }
        result.map_err(|cause| Incident {
            phase: Phase::Cleanup,
            cause,
        })
    }
}
impl<C: TimeSource, S: Supervisor> work::Clock for Runtime<'_, C, S> {
    fn stop(&mut self) -> Option<work::StopSignal> {
        match self.health() {
            Ok(()) => None,
            Err(Cause::Deadline) => Some(work::StopSignal::Deadline),
            Err(_) => Some(work::StopSignal::Cancelled),
        }
    }
}

/// SOURCE: Only the private qualification worker may inject an initial refusal.
/// Production always initializes the exact fresh WORK2000/WALL SearchCore.
trait InitialWorker {
    fn initialize(
        &mut self,
        core: &mut SearchCore<'_, '_>,
        clock: &mut impl work::Clock,
    ) -> Result<(), work::Failure> {
        core.initialize(clock)
    }
}
struct Production;
impl InitialWorker for Production {}

// SOURCE: Only the optional loop changes an initially Unstarted(RequiredFailure)
// group receipt. A started group or a typed non-default status therefore proves
// RAW, REACHED and every required row completed. No elapsed-time heuristic.
fn optional_stage_reached(report: &features::FeatureReport) -> bool {
    report.groups.iter().any(|group| {
        group.started
            || !matches!(
                group.status,
                features::GroupStatus::Unstarted(features::Cause::RequiredFailure)
            )
    })
}

// SOURCE: Inspect immutable public metadata without fitting or inference. This
// check runs even when the admission entry health check has already rejected.
fn frozen_admission(request: &Request<'_>) -> Result<(), Cause> {
    let prediction::Method::Learned(expected) = request.method else {
        return Ok(());
    };
    match &request.model {
        ModelAccess::NotRequired => Err(Cause::MissingFrozenArtifact),
        ModelAccess::Unavailable(_) => Ok(()),
        ModelAccess::Frozen(model) => match model.fitted_model() {
            prediction::FittedModel::Sre(value) if value.variant().variant() == expected => Ok(()),
            _ => Err(Cause::FrozenIntegrity(prediction::Error::Input(
                "deployment frozen method identity",
            ))),
        },
    }
}

fn copy_incumbent(value: &work::ValidatedTour<'_, '_>) -> Result<Incumbent, Cause> {
    let mut order = Vec::new();
    let mut normalized = Vec::new();
    order
        .try_reserve_exact(value.order().len())
        .map_err(|_| Cause::Allocation)?;
    normalized
        .try_reserve_exact(value.normalized_order().len())
        .map_err(|_| Cause::Allocation)?;
    order.extend_from_slice(value.order());
    normalized.extend_from_slice(value.normalized_order());
    Ok(Incumbent {
        order,
        normalized_order: normalized,
        cost: value.cost(),
        identity: value.identity(),
    })
}
fn bind(binding: &SupervisorBinding, track: Track) -> bool {
    binding.implementation_sha256 != [0; 32]
        && binding.source_subject_sha256 != [0; 32]
        && binding.lineage_identity.iter().all(|&x| x != 0)
        && binding.process_bytes == PROCESS_BYTES
        && binding.aggregate_bytes == PROCESS_BYTES
        && binding.deployment_wall == allowance(track)
        && binding.work_limit == (track == Track::Work).then_some(work::WORK_LIMIT)
}

/// PROPOSED: No default supervisor is provided and no old arm's outputs are inputs.
/// Only the fixed frozen artifact is reusable; every feature/rank/search owner is cold.
pub fn deploy(request: Request<'_>, supervisor: &mut impl Supervisor) -> Report {
    let mut clock = SystemTime(Instant::now());
    run(request, supervisor, &mut clock, &mut Production)
}

fn run<C: TimeSource, S: Supervisor, W: InitialWorker>(
    request: Request<'_>,
    supervisor: &mut S,
    clock: &mut C,
    worker: &mut W,
) -> Report {
    let binding = supervisor.binding();
    let mut runtime = Runtime {
        clock,
        supervisor,
        limit: allowance(request.track),
        local_last: Duration::ZERO,
        outer_last: Duration::ZERO,
        now: Duration::ZERO,
        phase: Phase::Admission,
        records: std::array::from_fn(|_| PhaseRecord::default()),
        global: None,
        controlled: false,
        settling: false,
    };
    let mut first = None;
    let mut integrity = None;
    let mut required_failed = false;
    let mut flat = Vec::new();
    let mut problem = None;
    let mut core = None;
    let mut table = None;
    let mut predictions = None;
    let mut ranking = None;
    let mut feature_report = None;
    let mut model_ids = None;
    let mut raw_id = None;
    let mut calibrated_id = None;
    let mut effective = request.method;
    let mut model_failure = None;
    let mut inference_applied = false;
    let mut guidance_applied = false;
    let mut incumbent = None;
    macro_rules! take {
        ($value:expr) => {
            match $value {
                Ok(value) => value,
                Err(error) => {
                    if error.cause.global() {
                        integrity = Some(error.clone());
                    }
                    first = Some(error);
                    break;
                }
            }
        };
    }
    loop {
        let entry = runtime.begin(Phase::Admission, 0);
        // Never let a local entry/feature/inference cutoff hide a known wrong
        // immutable artifact. Preserve the entry incident as first status.
        let frozen = frozen_admission(&request);
        if let Err(cause) = &frozen {
            integrity = Some(Incident {
                phase: Phase::Admission,
                cause: cause.clone(),
            });
        }
        // K50-R01: the captured binding is immutable Admission metadata too, so
        // a known invalid one is quarantined even when the entry is rejected
        // locally. A wrong frozen artifact keeps precedence over it.
        let bound = bind(&binding, request.track);
        if frozen.is_ok() && !bound {
            integrity = Some(Incident {
                phase: Phase::Admission,
                cause: Cause::SupervisorBinding,
            });
        }
        let mark = take!(entry);
        let admitted = if let Err(cause) = frozen {
            Err(cause)
        } else if !bound {
            Err(Cause::SupervisorBinding)
        } else {
            let n = request.rows.len();
            if !(2..=work::MAX_CITIES).contains(&n) || request.rows.iter().any(|row| row.len() != n)
            {
                Err(Cause::Work(work::Failure {
                    phase: work::Phase::Admission,
                    cause: work::Cause::Domain,
                    action: work::Action::GlobalStop,
                }))
            } else if flat.try_reserve_exact(n * n).is_err() {
                Err(Cause::Allocation)
            } else {
                for row in request.rows {
                    flat.extend_from_slice(row);
                }
                start_priority(request.base_id, 0)
                    .map_err(|_| Cause::SupervisorBinding)
                    .and_then(|_| {
                        AdmittedProblem::new(n, &flat, request.mapping, CostDomain::Primary)
                            .map_err(Cause::Work)
                    })
            }
        };
        let admitted = admitted.and_then(|value| {
            if let prediction::Method::Learned(_) = request.method {
                match &request.model {
                    ModelAccess::Unavailable(reason) => {
                        model_failure = Some(*reason);
                        effective = prediction::Method::Nn;
                    }
                    ModelAccess::Frozen(_) => {}
                    ModelAccess::NotRequired => return Err(Cause::MissingFrozenArtifact),
                }
            }
            Ok(value)
        });
        problem = Some(take!(runtime.end(mark, 0, admitted)));
        core = Some(SearchCore::new(
            problem.as_ref().expect("admitted"),
            request.track,
        ));
        let engine = core.as_mut().expect("fresh core");
        let mark = take!(runtime.begin(Phase::CanonicalFallback, 0));
        let initialized = worker
            .initialize(engine, &mut runtime)
            .map_err(Cause::Work)
            .and_then(|_| {
                engine
                    .incumbent()
                    .ok_or(Cause::Lifecycle)
                    .and_then(copy_incumbent)
            });
        incumbent = Some(take!(runtime.end(mark, engine.work().used, initialized)));
        if !matches!(
            effective,
            prediction::Method::None | prediction::Method::Random
        ) {
            let mark = take!(runtime.begin(Phase::Features, engine.work().used));
            let result = features::FeatureTable::primary(request.rows, &mut runtime);
            let result = match result {
                Ok(value) => {
                    feature_report = Some(value.report().clone());
                    if value.report().identity.is_none_or(|id| {
                        id.original_costs
                            != problem.as_ref().expect("admitted").identity().cost_sha256()
                    }) || !value.report().cleanup_complete
                    {
                        Err(Cause::FeatureIntegrity(features::Cause::Identity))
                    } else {
                        Ok(value)
                    }
                }
                Err(error) => {
                    let clean = error.report.cleanup_complete;
                    let optional = optional_stage_reached(&error.report);
                    feature_report = Some(error.report);
                    if !clean {
                        Err(Cause::Lifecycle)
                    } else if error.action == features::Action::GlobalStop {
                        Err(Cause::FeatureIntegrity(error.cause))
                    } else if optional {
                        Err(Cause::OptionalFeature(error.cause))
                    } else {
                        required_failed = true;
                        Err(Cause::RequiredFeature(error.cause))
                    }
                }
            };
            table = Some(take!(runtime.end(mark, engine.work().used, result)));
        }
        let mark = take!(runtime.begin(Phase::Inference, engine.work().used));
        let inferred = if let prediction::Method::Learned(_) = effective {
            match &request.model {
                ModelAccess::Frozen(model) => model
                    .predict_table(
                        request.stage,
                        request.base_id,
                        request.instance_id,
                        table.as_ref().expect("features"),
                    )
                    .and_then(|value| {
                        // A wrong frozen kind is integrity, even if the enclosing
                        // call also became late before its product was returned.
                        if let prediction::Method::Learned(variant) = effective {
                            if value.kind() != cv::ModelKind::Sre(variant) {
                                return Err(prediction::Error::Input(
                                    "deployment frozen method identity",
                                ));
                            }
                        }
                        Ok(Some((value, model.identities().clone())))
                    })
                    .map_err(Cause::FrozenIntegrity),
                _ => Err(Cause::MissingFrozenArtifact),
            }
        } else {
            Ok(None)
        };
        if let Some((value, identities)) = take!(runtime.end(mark, engine.work().used, inferred)) {
            raw_id = Some(value.raw_identity());
            calibrated_id = Some(value.calibrated_identity());
            predictions = Some(value);
            model_ids = Some(identities);
        }
        inference_applied = predictions.is_some();
        let mark = take!(runtime.begin(Phase::Ordering, engine.work().used));
        let ordered = if matches!(
            effective,
            prediction::Method::None | prediction::Method::Random
        ) {
            Ok(None)
        } else {
            prediction::RowRanking::from_features(
                effective,
                request.base_id,
                table.as_ref().expect("features"),
                predictions.as_ref(),
            )
            .map(|value| Some(value.rows()))
            .map_err(|error| {
                if error == prediction::Error::AlphaUnavailable {
                    Cause::RankingUnavailable
                } else {
                    Cause::FrozenIntegrity(error)
                }
            })
        };
        ranking = take!(runtime.end(mark, engine.work().used, ordered));
        let mark = take!(runtime.begin(Phase::Search, engine.work().used));
        let guidance = match effective {
            prediction::Method::None => Guidance::None,
            prediction::Method::Random => Guidance::Random,
            _ => Guidance::Ranked {
                identity: problem.as_ref().expect("admitted").identity(),
                rows: ranking.as_ref().expect("ranking"),
            },
        };
        guidance_applied = true;
        let searched = engine
            .search(request.base_id, guidance, &mut runtime)
            .map_err(Cause::Work);
        take!(runtime.end(mark, engine.work().used, searched));
        break;
    }
    let work = core.as_ref().map_or_else(
        || work::WorkMeter::new(request.track).snapshot(),
        |value| value.work(),
    );
    let search = core
        .as_ref()
        .map_or_else(SearchStats::default, |value| value.stats().clone());
    let receipt_operations = core
        .as_ref()
        .map_or_else(OperationStats::default, |value| value.receipt_stats());
    // Export an EXISTING validated receipt, not a new unmetered validation. The
    // leaf never publishes a late validation or quarantined receipt. Copying a
    // previously admitted immutable incumbent after cutoff grants no new work.
    runtime.phase = Phase::ReceiptExport;
    runtime.clock.edge(Phase::ReceiptExport, true);
    let export_start = runtime.sample();
    if let Some(value) = core.as_ref().and_then(|value| value.incumbent()) {
        match copy_incumbent(value) {
            Ok(value) => incumbent = Some(value),
            Err(cause) => {
                first.get_or_insert(Incident {
                    phase: Phase::ReceiptExport,
                    cause,
                });
            }
        }
    }
    runtime.clock.edge(Phase::ReceiptExport, false);
    let export_end = runtime.sample();
    runtime.records[Phase::ReceiptExport as usize] = PhaseRecord {
        attempts: 1,
        accepted: u64::from(incumbent.is_some() && export_end < runtime.limit),
        elapsed: export_end.saturating_sub(export_start),
        work_before: work.used,
        work_after: work.used,
    };
    runtime.clock.edge(Phase::Cleanup, true);
    let cleanup_start = runtime.sample();
    runtime.records[Phase::Cleanup as usize].work_before = work.used;
    runtime.records[Phase::Cleanup as usize].work_after = work.used;
    drop(ranking);
    drop(predictions);
    drop(table);
    drop(core);
    drop(problem);
    drop(flat);
    let cleanup = runtime.cleanup(cleanup_start);
    let settled = cleanup.is_ok();
    if let Err(error) = cleanup {
        integrity = Some(error.clone());
        first.get_or_insert(error);
    }
    if let Some(cause) = runtime.global.clone() {
        let error = Incident {
            phase: runtime.phase,
            cause,
        };
        integrity = Some(error.clone());
        first.get_or_insert(error);
    }
    runtime.phase = Phase::Reporting;
    runtime.clock.edge(Phase::Reporting, true);
    let report_start = runtime.sample();
    if runtime.supervisor.binding() != binding {
        let error = Incident {
            phase: Phase::Reporting,
            cause: Cause::SupervisorBinding,
        };
        integrity = Some(error.clone());
        first.get_or_insert(error);
    }
    // Snapshot/receipt metadata and overrun remain timed even after a local stop.
    if runtime.now >= runtime.limit {
        first.get_or_insert(Incident {
            phase: Phase::Reporting,
            cause: Cause::Deadline,
        });
    }
    let preliminary = if integrity.is_some() || work.currently_reserved != 0 {
        Outcome::GlobalStop
    } else if required_failed || incumbent.is_none() {
        Outcome::Unavailable
    } else {
        Outcome::ValidatedIncumbent
    };
    let prepared_solution = (preliminary == Outcome::ValidatedIncumbent)
        .then(|| incumbent.clone())
        .flatten();
    runtime.clock.edge(Phase::Reporting, false);
    let elapsed = runtime.sample();
    if let Some(cause) = runtime.global.clone() {
        let error = Incident {
            phase: Phase::Reporting,
            cause,
        };
        integrity = Some(error.clone());
        first.get_or_insert(error);
    }
    if elapsed >= runtime.limit {
        first.get_or_insert(Incident {
            phase: Phase::Reporting,
            cause: Cause::Deadline,
        });
    }
    let outcome = if integrity.is_some() {
        Outcome::GlobalStop
    } else {
        preliminary
    };
    runtime.records[Phase::Reporting as usize] = PhaseRecord {
        attempts: 1,
        accepted: u64::from(elapsed < runtime.limit && integrity.is_none()),
        elapsed: elapsed.saturating_sub(report_start),
        work_before: work.used,
        work_after: work.used,
    };
    let solution = if outcome == Outcome::ValidatedIncumbent {
        prepared_solution
    } else {
        None
    };
    Report {
        version: VERSION,
        outcome,
        requested_method: request.method,
        effective_method: effective,
        model_failure,
        nn_descriptive_fallback: model_failure.is_some(),
        frozen_inference_applied: inference_applied,
        guidance_applied,
        solution,
        last_valid_incumbent: incumbent,
        first_status: first,
        integrity_override: integrity,
        work,
        search,
        receipt_operations,
        phases: runtime.records,
        elapsed,
        overrun: elapsed.saturating_sub(runtime.limit),
        feature_report,
        model_identities: model_ids,
        raw_predictions: raw_id,
        calibrated_predictions: calibrated_id,
        supervisor_binding: binding,
        operations_settled: settled,
        requires_g10_post_return_retirement: true,
        qualification_accepted: false,
    }
}

#[cfg(test)]
#[path = "tests/deployment.rs"]
mod tests;
