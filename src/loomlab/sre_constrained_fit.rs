//! PROPOSED: Versioned scalar projected logistic fits for SRE R16/R18.
//! This leaf provides numerical primitives, not split/custody/study admission.
//! G10 must enforce process, hard deadline and verified cleanup obligations.
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

pub const ALGORITHM_VERSION: &str = "sre-constrained-fit-v1";
pub const MAX_ITERATIONS: usize = 10_000;
pub const WALL_LIMIT: Duration = Duration::from_secs(300);
pub const GRADIENT_TOLERANCE: f64 = 1e-7;
pub const LINE_SEARCH_TRIALS: usize = 64;
const ARMIJO: f64 = 1e-4;
const CALIBRATION_RIDGE: f64 = 1e-6;

/// SOURCE: Exact algorithm metadata uses integer/bit identities, never rounded IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlgorithmBinding {
    pub version: &'static str,
    pub reduction: &'static str,
    pub projection: &'static str,
    pub max_iterations: usize,
    pub wall_seconds: u64,
    pub gradient_tolerance_bits: u64,
    pub armijo_bits: u64,
    pub initial_step_bits: u64,
    pub halving_bits: u64,
    pub line_search_trials: usize,
    pub calibration_ridge_bits: u64,
}
pub fn algorithm_binding() -> AlgorithmBinding {
    AlgorithmBinding {
        version: ALGORITHM_VERSION,
        reduction: "ASCII base_id, u, v; weight=1/base_count/edges_in_base; sequential f64",
        projection: "finite closed intervals; inclusive boundaries; all zero outputs +0; PG=theta-P(theta-gradient), unit step",
        max_iterations: MAX_ITERATIONS,
        wall_seconds: 300,
        gradient_tolerance_bits: GRADIENT_TOLERANCE.to_bits(),
        armijo_bits: ARMIJO.to_bits(),
        initial_step_bits: 1.0_f64.to_bits(),
        halving_bits: 0.5_f64.to_bits(),
        line_search_trials: LINE_SEARCH_TRIALS,
        calibration_ridge_bits: CALIBRATION_RIDGE.to_bits(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    FrozenRawLogit,
    BaselineScalar,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScalarRow {
    pub base_id: String,
    pub u: u32,
    pub v: u32,
    pub x: f64,
    pub y: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntegrityError {
    EmptyData,
    InvalidIdentity,
    InvalidEdge,
    DuplicateEdge,
    NonFiniteRawLogit,
    NonFiniteScalar,
    WrongInputKind,
    InvalidLambda,
    InvalidParameters,
    CountOrWeight,
    ReusedMonitor,
    UncontrolledStop,
    NonFiniteInference,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScalarData {
    rows: Vec<ScalarRow>,
    weights: Vec<f64>,
    bases: usize,
    kind: InputKind,
}
impl ScalarData {
    /// PROPOSED: Caller supplies complete known primary scalar rows. Stage,
    /// frozen-model authenticity, labels and actual n remain external duties.
    /// Validate all raw values before any one-class or local-fit recovery.
    pub fn new(kind: InputKind, mut rows: Vec<ScalarRow>) -> Result<Self, IntegrityError> {
        if rows.is_empty() {
            return Err(IntegrityError::EmptyData);
        }
        if (rows.len() as u128) > (1_u128 << 53) {
            return Err(IntegrityError::CountOrWeight);
        }
        let mut seen = BTreeSet::new();
        let mut counts = BTreeMap::new();
        for r in &rows {
            if r.base_id.is_empty()
                || r.base_id.len() > 256
                || !r
                    .base_id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.:-|".contains(&b))
            {
                return Err(IntegrityError::InvalidIdentity);
            }
            if r.u >= r.v {
                return Err(IntegrityError::InvalidEdge);
            }
            if !r.x.is_finite() {
                return Err(match kind {
                    InputKind::FrozenRawLogit => IntegrityError::NonFiniteRawLogit,
                    InputKind::BaselineScalar => IntegrityError::NonFiniteScalar,
                });
            }
            if !seen.insert((r.base_id.clone(), r.u, r.v)) {
                return Err(IntegrityError::DuplicateEdge);
            }
            *counts.entry(r.base_id.clone()).or_insert(0_usize) += 1;
        }
        rows.sort_by(|a, b| (&a.base_id, a.u, a.v).cmp(&(&b.base_id, b.u, b.v)));
        let bases = counts.len();
        let weights: Vec<f64> = rows
            .iter()
            .map(|r| (1.0 / bases as f64) / counts[&r.base_id] as f64)
            .collect();
        if weights.iter().any(|w| !w.is_finite() || *w <= 0.0) {
            return Err(IntegrityError::CountOrWeight);
        }
        Ok(Self {
            rows,
            weights,
            bases,
            kind,
        })
    }
    pub fn rows(&self) -> &[ScalarRow] {
        &self.rows
    }
    pub fn base_count(&self) -> usize {
        self.bases
    }
    pub fn weights(&self) -> &[f64] {
        &self.weights
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parameters {
    pub slope: f64,
    pub intercept: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FitKind {
    Calibration,
    Monotone { lambda: f64 },
}
fn valid_kind(kind: FitKind) -> Result<(), IntegrityError> {
    if let FitKind::Monotone { lambda } = kind {
        if ![0.001, 0.01, 0.1, 1.0].contains(&lambda) {
            return Err(IntegrityError::InvalidLambda);
        }
    }
    Ok(())
}
fn finite_params(p: Parameters) -> bool {
    p.slope.is_finite() && p.intercept.is_finite()
}
/// SOURCE: Projection uses exact finite f64 comparisons at closed boundaries.
/// Numeric zero is canonicalized to positive zero; ties keep the boundary.
pub fn project(kind: FitKind, p: Parameters) -> Result<Parameters, IntegrityError> {
    valid_kind(kind)?;
    if !finite_params(p) {
        return Err(IntegrityError::InvalidParameters);
    }
    let (a, b) = match kind {
        FitKind::Calibration => (p.slope.clamp(0.0, 10.0), p.intercept.clamp(-20.0, 20.0)),
        FitKind::Monotone { .. } => (p.slope.min(0.0), p.intercept),
    };
    Ok(Parameters {
        slope: if a == 0.0 { 0.0 } else { a },
        intercept: if b == 0.0 { 0.0 } else { b },
    })
}
fn feasible(kind: FitKind, p: Parameters) -> Result<(), IntegrityError> {
    if project(kind, p)? != p {
        return Err(IntegrityError::InvalidParameters);
    }
    Ok(())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericalFailure {
    Arithmetic,
    LineSearchExhausted,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureReason {
    Numerical(NumericalFailure),
    IterationLimit,
    WallLimit,
    ResourceRefusal,
}
#[derive(Clone, Debug, PartialEq)]
pub enum FitError {
    Stop(IntegrityError),
    Unavailable(FitFailure),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation {
    pub objective: f64,
    pub gradient: [f64; 2],
}
fn finite(x: f64) -> Result<f64, NumericalFailure> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(NumericalFailure::Arithmetic)
    }
}
fn sigmoid(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + (-z).exp())
    } else {
        let e = z.exp();
        e / (1.0 + e)
    }
}
fn evaluate(
    data: &ScalarData,
    kind: FitKind,
    p: Parameters,
) -> Result<Evaluation, NumericalFailure> {
    let mut loss = 0.0;
    let mut gradient = [0.0; 2];
    for (r, &weight) in data.rows.iter().zip(&data.weights) {
        let z = finite(finite(p.slope * r.x)? + p.intercept)?;
        let l = finite((if r.y { (-z).max(0.0) } else { z.max(0.0) }) + (-z.abs()).exp().ln_1p())?;
        loss = finite(loss + finite(weight * l)?)?;
        // SOURCE: Avoid sigmoid(z)-1 cancellation for positive labels: the
        // correctly classified tail stays representable even when sigmoid(z)
        // rounds to one. Keep the same weights and canonical reduction order.
        let residual = finite(weight * if r.y { -sigmoid(-z) } else { sigmoid(z) })?;
        gradient[0] = finite(gradient[0] + finite(residual * r.x)?)?;
        gradient[1] = finite(gradient[1] + residual)?;
    }
    match kind {
        FitKind::Calibration => {
            let a = finite(p.slope - 1.0)?;
            loss = finite(
                loss + finite(
                    CALIBRATION_RIDGE
                        * finite(finite(a * a)? + finite(p.intercept * p.intercept)?)?,
                )?,
            )?;
            gradient[0] = finite(gradient[0] + finite(2.0 * CALIBRATION_RIDGE * a)?)?;
            gradient[1] = finite(gradient[1] + finite(2.0 * CALIBRATION_RIDGE * p.intercept)?)?;
        }
        FitKind::Monotone { lambda } => {
            loss = finite(loss + finite(0.5 * lambda * finite(p.slope * p.slope)?)?)?;
            gradient[0] = finite(gradient[0] + finite(lambda * p.slope)?)?;
        }
    }
    Ok(Evaluation {
        objective: loss,
        gradient,
    })
}
fn correct_input(data: &ScalarData, kind: FitKind) -> Result<(), IntegrityError> {
    valid_kind(kind)?;
    if data.kind
        != match kind {
            FitKind::Calibration => InputKind::FrozenRawLogit,
            FitKind::Monotone { .. } => InputKind::BaselineScalar,
        }
    {
        return Err(IntegrityError::WrongInputKind);
    }
    Ok(())
}
/// PROPOSED: Pure objective/gradient fixture API. No clipping or scalar scaling.
pub fn objective_gradient(
    data: &ScalarData,
    kind: FitKind,
    p: Parameters,
) -> Result<Evaluation, FitError> {
    correct_input(data, kind).map_err(FitError::Stop)?;
    feasible(kind, p).map_err(FitError::Stop)?;
    evaluate(data, kind, p).map_err(|n| {
        let mut f = FitFailure::initial(kind, FailureReason::Numerical(n));
        f.last_parameters = p;
        FitError::Unavailable(f)
    })
}
fn pg(kind: FitKind, p: Parameters, g: [f64; 2]) -> Result<f64, NumericalFailure> {
    let trial = Parameters {
        slope: finite(p.slope - g[0])?,
        intercept: finite(p.intercept - g[1])?,
    };
    let q = project(kind, trial).map_err(|_| NumericalFailure::Arithmetic)?;
    Ok(finite(p.slope - q.slope)?
        .abs()
        .max(finite(p.intercept - q.intercept)?.abs()))
}
pub fn projected_gradient_norm(kind: FitKind, p: Parameters, g: [f64; 2]) -> Result<f64, FitError> {
    feasible(kind, p).map_err(FitError::Stop)?;
    if g.iter().any(|v| !v.is_finite()) {
        return Err(FitError::Stop(IntegrityError::InvalidParameters));
    }
    pg(kind, p, g).map_err(|n| {
        let mut f = FitFailure::initial(kind, FailureReason::Numerical(n));
        f.last_parameters = p;
        FitError::Unavailable(f)
    })
}
fn initial(kind: FitKind) -> Parameters {
    Parameters {
        slope: if kind == FitKind::Calibration {
            1.0
        } else {
            0.0
        },
        intercept: 0.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Admission,
    Objective,
    LineSearch,
    Publish,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    pub phase: Phase,
    pub iterations: usize,
    pub trial: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitSignal {
    Continue,
    ControlledResourceRefusal,
    UncontrolledStop,
}
/// PROPOSED: The resource signal asserts a safely controlled G10 refusal, never
/// proves one. An uncontrolled signal always STOPs, including calibration.
pub struct FitMonitor<'a> {
    started: Instant,
    observer: Option<&'a mut dyn FnMut(Progress) -> FitSignal>,
    used: bool,
    #[cfg(test)]
    clock: Option<Box<dyn FnMut() -> Duration + 'a>>,
    #[cfg(test)]
    iteration_cap: Option<usize>,
}
impl<'a> FitMonitor<'a> {
    pub fn registered() -> Self {
        Self {
            started: Instant::now(),
            observer: None,
            used: false,
            #[cfg(test)]
            clock: None,
            #[cfg(test)]
            iteration_cap: None,
        }
    }
    pub fn with_observer(observer: &'a mut dyn FnMut(Progress) -> FitSignal) -> Self {
        Self {
            observer: Some(observer),
            ..Self::registered()
        }
    }
    fn elapsed(&mut self) -> Duration {
        #[cfg(test)]
        if let Some(clock) = &mut self.clock {
            return clock();
        }
        self.started.elapsed()
    }
    fn limit(&self) -> usize {
        #[cfg(test)]
        if let Some(n) = self.iteration_cap {
            return n;
        }
        MAX_ITERATIONS
    }
    fn begin(&mut self) -> Result<(), IntegrityError> {
        if self.used {
            return Err(IntegrityError::ReusedMonitor);
        }
        self.used = true;
        Ok(())
    }
    fn poll(&mut self, p: Progress) -> Result<Option<FailureReason>, IntegrityError> {
        let before = self.elapsed();
        // SOURCE: Even an expired timer cannot hide an observed uncontrolled
        // cleanup/integrity signal. The callback must return promptly.
        let signal = self
            .observer
            .as_mut()
            .map(|f| f(p))
            .unwrap_or(FitSignal::Continue);
        if signal == FitSignal::UncontrolledStop {
            return Err(IntegrityError::UncontrolledStop);
        }
        let after = self.elapsed();
        if before >= WALL_LIMIT || after >= WALL_LIMIT {
            return Ok(Some(FailureReason::WallLimit));
        }
        if signal == FitSignal::ControlledResourceRefusal {
            return Ok(Some(FailureReason::ResourceRefusal));
        }
        Ok(None)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct FitReport {
    pub binding: AlgorithmBinding,
    pub kind: FitKind,
    pub parameters: Parameters,
    pub initial_parameters: Parameters,
    pub initial_objective: f64,
    pub final_objective: f64,
    pub projected_gradient_inf: f64,
    pub iterations: usize,
    pub line_search_evaluations: usize,
    pub last_step: f64,
    pub bases: usize,
    pub rows: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct FitFailure {
    pub reason: FailureReason,
    pub iterations: usize,
    pub line_search_evaluations: usize,
    pub last_parameters: Parameters,
    pub last_objective: Option<f64>,
    pub last_projected_gradient: Option<f64>,
}
impl FitFailure {
    fn initial(kind: FitKind, reason: FailureReason) -> Self {
        Self {
            reason,
            iterations: 0,
            line_search_evaluations: 0,
            last_parameters: initial(kind),
            last_objective: None,
            last_projected_gradient: None,
        }
    }
}
fn optimize(
    data: &ScalarData,
    kind: FitKind,
    monitor: &mut FitMonitor<'_>,
) -> Result<FitReport, FitError> {
    let mut state = FitFailure::initial(kind, FailureReason::IterationLimit);
    let mut p = initial(kind);
    let mut first = None;
    let mut last_step = 0.0;
    for iteration in 0..=monitor.limit() {
        state.iterations = iteration;
        state.last_parameters = p;
        if let Some(reason) = monitor
            .poll(Progress {
                phase: Phase::Objective,
                iterations: iteration,
                trial: 0,
            })
            .map_err(FitError::Stop)?
        {
            state.reason = reason;
            return Err(FitError::Unavailable(state));
        }
        let e = match evaluate(data, kind, p) {
            Ok(v) => v,
            Err(n) => {
                state.reason = FailureReason::Numerical(n);
                return Err(FitError::Unavailable(state));
            }
        };
        let norm = match pg(kind, p, e.gradient) {
            Ok(v) => v,
            Err(n) => {
                state.reason = FailureReason::Numerical(n);
                return Err(FitError::Unavailable(state));
            }
        };
        state.last_objective = Some(e.objective);
        state.last_projected_gradient = Some(norm);
        let initial_objective = *first.get_or_insert(e.objective);
        if norm <= GRADIENT_TOLERANCE {
            if let Some(reason) = monitor
                .poll(Progress {
                    phase: Phase::Publish,
                    iterations: iteration,
                    trial: 0,
                })
                .map_err(FitError::Stop)?
            {
                state.reason = reason;
                return Err(FitError::Unavailable(state));
            }
            return Ok(FitReport {
                binding: algorithm_binding(),
                kind,
                parameters: p,
                initial_parameters: initial(kind),
                initial_objective,
                final_objective: e.objective,
                projected_gradient_inf: norm,
                iterations: iteration,
                line_search_evaluations: state.line_search_evaluations,
                last_step,
                bases: data.bases,
                rows: data.rows.len(),
            });
        }
        if iteration == monitor.limit() {
            state.reason = FailureReason::IterationLimit;
            return Err(FitError::Unavailable(state));
        }
        let mut step = 1.0;
        let mut accepted = None;
        for trial in 0..LINE_SEARCH_TRIALS {
            if let Some(reason) = monitor
                .poll(Progress {
                    phase: Phase::LineSearch,
                    iterations: iteration,
                    trial,
                })
                .map_err(FitError::Stop)?
            {
                state.reason = reason;
                return Err(FitError::Unavailable(state));
            }
            state.line_search_evaluations += 1;
            let attempt = (|| {
                let q = project(
                    kind,
                    Parameters {
                        slope: finite(p.slope - finite(step * e.gradient[0])?)?,
                        intercept: finite(p.intercept - finite(step * e.gradient[1])?)?,
                    },
                )
                .map_err(|_| NumericalFailure::Arithmetic)?;
                if q == p {
                    return Ok(None);
                }
                let candidate = evaluate(data, kind, q)?;
                let dot = finite(
                    finite(e.gradient[0] * finite(q.slope - p.slope)?)?
                        + finite(e.gradient[1] * finite(q.intercept - p.intercept)?)?,
                )?;
                let boundary = finite(e.objective + finite(ARMIJO * dot)?)?;
                Ok::<_, NumericalFailure>((candidate.objective <= boundary).then_some(q))
            })();
            match attempt {
                Ok(Some(q)) => {
                    accepted = Some(q);
                    break;
                }
                Ok(None) => {}
                Err(n) => {
                    state.reason = FailureReason::Numerical(n);
                    return Err(FitError::Unavailable(state));
                }
            }
            step *= 0.5;
        }
        match accepted {
            Some(q) => {
                p = q;
                last_step = step;
            }
            None => {
                state.reason = FailureReason::Numerical(NumericalFailure::LineSearchExhausted);
                return Err(FitError::Unavailable(state));
            }
        }
    }
    unreachable!("inclusive fixed iteration loop returns at its limit")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalibrationStatus {
    Fit,
    IdentityOneClass,
    IdentityNumericalFailure,
    IdentityIterationLimit,
    IdentityWallLimit,
    IdentityResourceRefusal,
}
impl CalibrationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fit => "FIT",
            Self::IdentityOneClass => "IDENTITY_ONE_CLASS",
            Self::IdentityNumericalFailure => "IDENTITY_NUMERICAL_FAILURE",
            Self::IdentityIterationLimit => "IDENTITY_ITERATION_LIMIT",
            Self::IdentityWallLimit => "IDENTITY_WALL_LIMIT",
            Self::IdentityResourceRefusal => "IDENTITY_RESOURCE_REFUSAL",
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum CalibrationEvidence {
    Fitted(FitReport),
    OneClass,
    Failure(FitFailure),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Calibration {
    evidence: CalibrationEvidence,
}
impl Calibration {
    pub fn evidence(&self) -> &CalibrationEvidence {
        &self.evidence
    }
    pub fn status(&self) -> CalibrationStatus {
        match &self.evidence {
            CalibrationEvidence::Fitted(_) => CalibrationStatus::Fit,
            CalibrationEvidence::OneClass => CalibrationStatus::IdentityOneClass,
            CalibrationEvidence::Failure(f) => match f.reason {
                FailureReason::Numerical(_) => CalibrationStatus::IdentityNumericalFailure,
                FailureReason::IterationLimit => CalibrationStatus::IdentityIterationLimit,
                FailureReason::WallLimit => CalibrationStatus::IdentityWallLimit,
                FailureReason::ResourceRefusal => CalibrationStatus::IdentityResourceRefusal,
            },
        }
    }
    pub fn parameters(&self) -> Parameters {
        match &self.evidence {
            CalibrationEvidence::Fitted(r) => r.parameters,
            _ => Parameters {
                slope: 1.0,
                intercept: 0.0,
            },
        }
    }
    pub fn logit(&self, raw: f64) -> Result<f64, IntegrityError> {
        if !raw.is_finite() {
            return Err(IntegrityError::NonFiniteRawLogit);
        }
        if !matches!(self.evidence, CalibrationEvidence::Fitted(_)) {
            return Ok(raw);
        }
        let p = self.parameters();
        let z = p.slope * raw + p.intercept;
        if z.is_finite() {
            Ok(z)
        } else {
            Err(IntegrityError::NonFiniteInference)
        }
    }
    pub fn probability(&self, raw: f64) -> Result<f64, IntegrityError> {
        Ok(sigmoid(self.logit(raw)?))
    }
}
pub fn calibrate(data: &ScalarData) -> Result<Calibration, IntegrityError> {
    calibrate_with_monitor(data, &mut FitMonitor::registered())
}
pub fn calibrate_with_monitor(
    data: &ScalarData,
    monitor: &mut FitMonitor<'_>,
) -> Result<Calibration, IntegrityError> {
    correct_input(data, FitKind::Calibration)?;
    monitor.begin()?;
    if let Some(reason) = monitor.poll(Progress {
        phase: Phase::Admission,
        iterations: 0,
        trial: 0,
    })? {
        return Ok(Calibration {
            evidence: CalibrationEvidence::Failure(FitFailure::initial(
                FitKind::Calibration,
                reason,
            )),
        });
    }
    if data.rows.iter().all(|r| r.y == data.rows[0].y) {
        return Ok(Calibration {
            evidence: CalibrationEvidence::OneClass,
        });
    }
    match optimize(data, FitKind::Calibration, monitor) {
        Ok(r) => Ok(Calibration {
            evidence: CalibrationEvidence::Fitted(r),
        }),
        Err(FitError::Unavailable(f)) => Ok(Calibration {
            evidence: CalibrationEvidence::Failure(f),
        }),
        Err(FitError::Stop(s)) => Err(s),
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct MonotoneModel {
    report: FitReport,
}
impl MonotoneModel {
    pub fn report(&self) -> &FitReport {
        &self.report
    }
    pub fn parameters(&self) -> Parameters {
        self.report.parameters
    }
    pub fn logit(&self, x: f64) -> Result<f64, IntegrityError> {
        if !x.is_finite() {
            return Err(IntegrityError::NonFiniteScalar);
        }
        let z = self.report.parameters.slope * x + self.report.parameters.intercept;
        if z.is_finite() {
            Ok(z)
        } else {
            Err(IntegrityError::NonFiniteInference)
        }
    }
    pub fn probability(&self, x: f64) -> Result<f64, IntegrityError> {
        Ok(sigmoid(self.logit(x)?))
    }
}
pub fn fit_monotone(data: &ScalarData, lambda: f64) -> Result<MonotoneModel, FitError> {
    fit_monotone_with_monitor(data, lambda, &mut FitMonitor::registered())
}
pub fn fit_monotone_with_monitor(
    data: &ScalarData,
    lambda: f64,
    monitor: &mut FitMonitor<'_>,
) -> Result<MonotoneModel, FitError> {
    let kind = FitKind::Monotone { lambda };
    correct_input(data, kind).map_err(FitError::Stop)?;
    monitor.begin().map_err(FitError::Stop)?;
    if let Some(reason) = monitor
        .poll(Progress {
            phase: Phase::Admission,
            iterations: 0,
            trial: 0,
        })
        .map_err(FitError::Stop)?
    {
        return Err(FitError::Unavailable(FitFailure::initial(kind, reason)));
    }
    Ok(MonotoneModel {
        report: optimize(data, kind, monitor)?,
    })
}

#[cfg(test)]
mod tests;
