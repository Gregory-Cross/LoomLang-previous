//! PROPOSED: Versioned cooperative fit controls and small numerical fixtures.
//! The enclosing G10 worker must enforce hard time/memory/cleanup limits.
//! Checkpoints cannot interrupt an individual allocation, sort or callback.
use super::ModelError;
use std::time::{Duration, Instant};

pub const FIT_CONTROL_VERSION: &str = "sre-fit-control-v1";
pub const FIT_WALL_LIMIT: Duration = Duration::from_secs(300);
pub const FIT_MAX_ITERATIONS: usize = 10_000;
pub const FIT_GRADIENT_TOLERANCE: f64 = 1e-7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitPhase {
    Admission,
    Preprocessing,
    Design,
    Weighting,
    OptimizerSetup,
    Objective,
    Step,
    Finalization,
    Converged,
    IterationLimit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FitProgress {
    pub phase: FitPhase,
    pub iterations: usize,
    pub row: usize,
    pub elapsed: Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitDirective {
    Continue,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitFailureKind {
    InputIntegrity,
    PreprocessingNumeric,
    OptimizerNumeric,
    TrainingUnavailable,
    Cancelled,
    Deadline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FitFailure {
    pub kind: FitFailureKind,
    pub error: ModelError,
    pub progress: FitProgress,
}

/// PROPOSED: Single-use timer, started at construction before preprocessing.
/// An observer sees counts/phases only, may cancel, and must return promptly.
/// A stop is sticky; no stopped or late model is returned by controlled fitting.
/// The deadline is checked both before and after the observer. Deadline wins
/// over simultaneous cancellation. No process or memory containment is claimed.
pub struct FitControl<'a> {
    started: Instant,
    observer: Option<&'a mut dyn FnMut(FitProgress) -> FitDirective>,
    progress: FitProgress,
    used: bool,
    bounded: bool,
    stopped: Option<ModelError>,
    #[cfg(test)]
    elapsed_source: Option<Box<dyn FnMut() -> Duration + 'a>>,
}

impl<'a> FitControl<'a> {
    pub fn registered() -> Self {
        Self {
            started: Instant::now(),
            observer: None,
            progress: FitProgress {
                phase: FitPhase::Admission,
                iterations: 0,
                row: 0,
                elapsed: Duration::ZERO,
            },
            used: false,
            bounded: true,
            stopped: None,
            #[cfg(test)]
            elapsed_source: None,
        }
    }
    pub fn with_observer(observer: &'a mut dyn FnMut(FitProgress) -> FitDirective) -> Self {
        Self {
            observer: Some(observer),
            ..Self::registered()
        }
    }
    pub fn progress(&self) -> FitProgress {
        self.progress
    }
    pub fn version(&self) -> &'static str {
        FIT_CONTROL_VERSION
    }
    pub(crate) fn unbounded() -> Self {
        Self {
            bounded: false,
            ..Self::registered()
        }
    }
    #[cfg(test)]
    pub(crate) fn with_elapsed_source(clock: impl FnMut() -> Duration + 'a) -> Self {
        Self {
            elapsed_source: Some(Box::new(clock)),
            ..Self::registered()
        }
    }
    #[cfg(test)]
    pub(crate) fn with_test_sources(
        clock: impl FnMut() -> Duration + 'a,
        observer: &'a mut dyn FnMut(FitProgress) -> FitDirective,
    ) -> Self {
        Self {
            elapsed_source: Some(Box::new(clock)),
            observer: Some(observer),
            ..Self::registered()
        }
    }
    fn elapsed(&mut self) -> Duration {
        #[cfg(test)]
        if let Some(clock) = &mut self.elapsed_source {
            return clock();
        }
        self.started.elapsed()
    }
    pub(crate) fn begin(&mut self) -> Result<(), ModelError> {
        if self.used {
            return Err(ModelError::InvalidConfiguration(
                "fit control already used".into(),
            ));
        }
        self.used = true;
        // SOURCE: Validate observable input integrity before any local stop.
        // Admission remains inside the construction-started timer; the caller
        // checkpoints it after validation, before numerical preprocessing.
        Ok(())
    }
    pub(crate) fn checkpoint(
        &mut self,
        phase: FitPhase,
        iterations: usize,
        row: usize,
    ) -> Result<(), ModelError> {
        if let Some(error) = &self.stopped {
            return Err(error.clone());
        }
        self.progress = FitProgress {
            phase,
            iterations,
            row,
            elapsed: Duration::ZERO,
        };
        if !self.bounded {
            return Ok(());
        }
        self.progress.elapsed = self.elapsed();
        let mut stop = (self.progress.elapsed >= FIT_WALL_LIMIT).then_some(ModelError::FitDeadline);
        if stop.is_none() {
            let directive = self.observer.as_mut().map(|f| f(self.progress));
            self.progress.elapsed = self.elapsed();
            if self.progress.elapsed >= FIT_WALL_LIMIT {
                stop = Some(ModelError::FitDeadline);
            } else if directive == Some(FitDirective::Cancel) {
                stop = Some(ModelError::FitCancelled);
            }
        }
        if let Some(error) = stop {
            self.stopped = Some(error.clone());
            return Err(error);
        }
        Ok(())
    }
    pub(crate) fn failure(&self, error: ModelError) -> FitFailure {
        let kind = match &error {
            ModelError::FitCancelled => FitFailureKind::Cancelled,
            ModelError::FitDeadline => FitFailureKind::Deadline,
            ModelError::NoTrainingRows | ModelError::MissingClass => {
                FitFailureKind::TrainingUnavailable
            }
            ModelError::NumericOverflow => match self.progress.phase {
                FitPhase::OptimizerSetup
                | FitPhase::Objective
                | FitPhase::Step
                | FitPhase::Finalization => FitFailureKind::OptimizerNumeric,
                _ => FitFailureKind::PreprocessingNumeric,
            },
            _ => FitFailureKind::InputIntegrity,
        };
        FitFailure {
            kind,
            error,
            progress: self.progress,
        }
    }
}

/// PROPOSED: A small, bounded qualification interface, not a study fitter.
/// Inputs are already prepared: <=64 rows, <=16 slopes, normalized positive
/// weights. It calls the actual fitter's stable, unclipped objective/gradient.
#[derive(Clone, Debug, PartialEq)]
pub struct ObjectiveFixture {
    pub objective: f64,
    pub gradient: Vec<f64>,
}

pub fn objective_gradient_fixture(
    matrix: &[f64],
    responses: &[f64],
    weights: &[f64],
    beta: &[f64],
    l2: f64,
) -> Result<ObjectiveFixture, ModelError> {
    let rows = responses.len();
    let terms = beta
        .len()
        .checked_sub(1)
        .ok_or_else(|| ModelError::InvalidData("fixture coefficients".into()))?;
    if !(1..=64).contains(&rows)
        || !(1..=16).contains(&terms)
        || matrix.len() != rows * terms
        || weights.len() != rows
        || matrix.iter().chain(beta).any(|v| !v.is_finite())
        || responses.iter().any(|y| *y != 0.0 && *y != 1.0)
        || weights.iter().any(|w| !w.is_finite() || *w <= 0.0)
        || (weights.iter().sum::<f64>() - 1.0).abs() > 1e-12
        || !l2.is_finite()
        || l2 < 0.0
    {
        return Err(ModelError::InvalidData("bounded objective fixture".into()));
    }
    let (objective, gradient) =
        super::fit::objective_gradient(matrix, responses, weights, beta, l2)?;
    Ok(ObjectiveFixture {
        objective,
        gradient,
    })
}

pub fn iteration_fixture(
    matrix: &[f64],
    responses: &[f64],
    weights: &[f64],
    beta: &[f64],
    l2: f64,
    step: f64,
) -> Result<Vec<f64>, ModelError> {
    let evaluated = objective_gradient_fixture(matrix, responses, weights, beta, l2)?;
    if !step.is_finite() || step <= 0.0 {
        return Err(ModelError::InvalidConfiguration("fixture step".into()));
    }
    let mut next = beta.to_vec();
    super::fit::apply_step(&mut next, &evaluated.gradient, step)?;
    Ok(next)
}
