use super::data::{expand, resolve_interactions};
use super::fit_control::{
    FIT_GRADIENT_TOLERANCE, FIT_MAX_ITERATIONS, FitControl, FitFailure, FitPhase,
};
use super::{Dataset, Interaction, Model, ModelError, SplitPlan, Target, finite, sigmoid};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scaling {
    None,
    TrainingStandardDeviation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObservationWeighting {
    EachEdge,
    EqualBaseInstance,
}

/// PROPOSED: No defaults select an evaluation policy. L2 penalizes standardized
/// slopes only; the intercept is unpenalized. Class weights must be positive.
#[derive(Clone, Debug, PartialEq)]
pub struct FitConfig {
    pub target: Target,
    pub scaling: Scaling,
    pub observation_weighting: ObservationWeighting,
    pub l2: f64,
    pub positive_weight: f64,
    pub negative_weight: f64,
    pub max_iterations: usize,
    pub gradient_tolerance: f64,
    pub max_terms: usize,
}

impl FitConfig {
    pub(crate) fn validate(&self, terms: usize) -> Result<(), ModelError> {
        if !self.l2.is_finite()
            || self.l2 < 0.0
            || !self.positive_weight.is_finite()
            || self.positive_weight <= 0.0
            || !self.negative_weight.is_finite()
            || self.negative_weight <= 0.0
            || !self.gradient_tolerance.is_finite()
            || self.gradient_tolerance <= 0.0
            || self.max_iterations == 0
            || terms == 0
            || terms > self.max_terms
        {
            return Err(ModelError::InvalidConfiguration(
                "fitting settings/term limit".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FitReport {
    pub training_rows: usize,
    pub excluded_unknown_rows: usize,
    pub training_bases_with_known_rows: usize,
    pub positive_rows: usize,
    pub negative_rows: usize,
    pub iterations: usize,
    pub converged: bool,
    pub initial_objective: f64,
    pub final_objective: f64,
    pub maximum_absolute_gradient: f64,
    pub step_size: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FitResult {
    pub model: Model,
    pub report: FitReport,
}

/// PROPOSED: Deterministic full-batch gradient descent. The step is the inverse
/// of an upper bound on Hessian spectral norm:
/// `L = 0.25 * sum_i normalized_weight_i * ||[1,x_i]||^2 + l2`.
/// The returned report distinguishes convergence from iteration exhaustion.
/// Reproducibility is for the same ordered data/settings and floating-point
/// environment, with no random initialization or parallel reduction.
pub fn fit(
    data: &Dataset,
    split: &SplitPlan,
    training_partition: &str,
    interactions: &[Interaction],
    config: &FitConfig,
) -> Result<FitResult, ModelError> {
    fit_monitored(
        data,
        split,
        training_partition,
        interactions,
        config,
        &mut FitControl::unbounded(),
    )
}

/// PROPOSED: Fixed-v1 cooperative fit route. Generic fit remains unbounded and
/// preserves its original settings; prepared fitting uses this bounded contract.
pub fn fit_controlled(
    data: &Dataset,
    split: &SplitPlan,
    training_partition: &str,
    interactions: &[Interaction],
    config: &FitConfig,
    control: &mut FitControl<'_>,
) -> Result<FitResult, FitFailure> {
    let result = (|| {
        control.begin()?;
        if config.max_iterations > FIT_MAX_ITERATIONS
            || config.gradient_tolerance != FIT_GRADIENT_TOLERANCE
        {
            return Err(ModelError::InvalidConfiguration(
                "controlled fit limits".into(),
            ));
        }
        // SOURCE: A local cancellation must not mask an invalid admitted input.
        let dimensions = data
            .columns
            .len()
            .checked_add(interactions.len())
            .ok_or(ModelError::NumericOverflow)?;
        config.validate(dimensions)?;
        resolve_interactions(&data.columns, interactions)?;
        split.row_indices(data, training_partition)?;
        control.checkpoint(FitPhase::Admission, 0, 0)?;
        fit_monitored(
            data,
            split,
            training_partition,
            interactions,
            config,
            control,
        )
    })();
    result.map_err(|error| control.failure(error))
}

pub(crate) fn fit_monitored(
    data: &Dataset,
    split: &SplitPlan,
    training_partition: &str,
    interactions: &[Interaction],
    config: &FitConfig,
    control: &mut FitControl<'_>,
) -> Result<FitResult, ModelError> {
    let dimensions = data
        .columns
        .len()
        .checked_add(interactions.len())
        .ok_or(ModelError::NumericOverflow)?;
    config.validate(dimensions)?;
    let products = resolve_interactions(&data.columns, interactions)?;
    let partition_rows = split.row_indices(data, training_partition)?;
    let selected: Vec<_> = partition_rows
        .iter()
        .copied()
        .filter(|&i| config.target.response(data.labels[i]).is_some())
        .collect();
    if selected.is_empty() {
        return Err(ModelError::NoTrainingRows);
    }
    let positives = selected
        .iter()
        .filter(|&&i| config.target.response(data.labels[i]) == Some(1.0))
        .count();
    if positives == 0 || positives == selected.len() {
        return Err(ModelError::MissingClass);
    }
    control.checkpoint(FitPhase::Design, 0, 0)?;
    let mut base_counts = BTreeMap::new();
    for &i in &selected {
        *base_counts
            .entry(&data.rows[i].base_instance)
            .or_insert(0_usize) += 1;
    }

    let cells = selected
        .len()
        .checked_mul(dimensions)
        .ok_or(ModelError::NumericOverflow)?;
    let mut matrix = Vec::with_capacity(cells);
    let mut responses = Vec::with_capacity(selected.len());
    let mut weights = Vec::with_capacity(selected.len());
    for (ordinal, &i) in selected.iter().enumerate() {
        control.checkpoint(FitPhase::Design, 0, ordinal)?;
        matrix.extend(expand(
            data.row_values(i).expect("validated row"),
            &products,
        )?);
        let y = config.target.response(data.labels[i]).expect("known row");
        responses.push(y);
        let class = if y == 1.0 {
            config.positive_weight
        } else {
            config.negative_weight
        };
        let divisor = match config.observation_weighting {
            ObservationWeighting::EachEdge => 1.0,
            ObservationWeighting::EqualBaseInstance => {
                base_counts[&data.rows[i].base_instance] as f64
            }
        };
        let weight = finite(class / divisor)?;
        if weight <= 0.0 {
            return Err(ModelError::NumericOverflow);
        }
        weights.push(weight);
    }
    // SOURCE: Unweighted population moments use known training rows only.
    // Unknown and nontraining rows are not expanded, sampled, or standardized.
    let mut means = vec![0.0; dimensions];
    let mut scales = vec![1.0; dimensions];
    if config.scaling == Scaling::TrainingStandardDeviation {
        let mut m2 = vec![0.0; dimensions];
        for (i, row) in matrix.chunks_exact(dimensions).enumerate() {
            control.checkpoint(FitPhase::Design, 0, i)?;
            for j in 0..dimensions {
                let delta = finite(row[j] - means[j])?;
                means[j] = finite(means[j] + delta / (i + 1) as f64)?;
                m2[j] = finite(m2[j] + delta * finite(row[j] - means[j])?)?;
            }
        }
        for j in 0..dimensions {
            let variance = finite(m2[j] / selected.len() as f64)?;
            if variance < 0.0 {
                return Err(ModelError::NumericOverflow);
            }
            if variance > 0.0 {
                scales[j] = finite(variance.sqrt())?;
            }
        }
        for (ordinal, row) in matrix.chunks_exact_mut(dimensions).enumerate() {
            control.checkpoint(FitPhase::Design, 0, ordinal)?;
            for j in 0..dimensions {
                row[j] = finite((row[j] - means[j]) / scales[j])?;
            }
        }
    }
    // SOURCE: Divide first by maximum weight to avoid overflow of weight sums.
    control.checkpoint(FitPhase::Weighting, 0, 0)?;
    let largest = weights.iter().copied().fold(0.0_f64, f64::max);
    for w in &mut weights {
        *w = finite(*w / largest)?;
    }
    let sum = finite(weights.iter().sum())?;
    for w in &mut weights {
        *w = finite(*w / sum)?;
        if *w <= 0.0 {
            return Err(ModelError::NumericOverflow);
        }
    }
    let mut curvature = 0.0;
    for (ordinal, (row, &w)) in matrix.chunks_exact(dimensions).zip(&weights).enumerate() {
        control.checkpoint(FitPhase::OptimizerSetup, 0, ordinal)?;
        let mut norm = 1.0;
        for &x in row {
            norm = finite(norm + finite(x * x)?)?;
        }
        curvature = finite(curvature + finite(0.25 * w * norm)?)?;
    }
    curvature = finite(curvature + config.l2)?;
    let step = finite(1.0 / curvature)?;
    if step <= 0.0 {
        return Err(ModelError::NumericOverflow);
    }
    let mut coefficients = vec![0.0; dimensions + 1];
    control.checkpoint(FitPhase::Objective, 0, 0)?;
    let initial = objective_gradient(&matrix, &responses, &weights, &coefficients, config.l2)?.0;
    let mut iterations = 0;
    loop {
        control.checkpoint(FitPhase::Objective, iterations, 0)?;
        let (_, gradient) =
            objective_gradient(&matrix, &responses, &weights, &coefficients, config.l2)?;
        let maximum = gradient.iter().map(|g| g.abs()).fold(0.0_f64, f64::max);
        if maximum <= config.gradient_tolerance || iterations == config.max_iterations {
            break;
        }
        control.checkpoint(FitPhase::Step, iterations, 0)?;
        apply_step(&mut coefficients, &gradient, step)?;
        iterations += 1;
    }
    control.checkpoint(FitPhase::Finalization, iterations, 0)?;
    let (objective, gradient) =
        objective_gradient(&matrix, &responses, &weights, &coefficients, config.l2)?;
    let maximum = gradient.iter().map(|g| g.abs()).fold(0.0_f64, f64::max);
    let model = Model {
        columns: data.columns.clone(),
        interactions: interactions.to_vec(),
        means,
        scales,
        intercept: coefficients[0],
        coefficients: coefficients[1..].to_vec(),
        config: config.clone(),
        training_partition: training_partition.into(),
    };
    model.validate()?;
    control.checkpoint(
        if maximum <= config.gradient_tolerance {
            FitPhase::Converged
        } else {
            FitPhase::IterationLimit
        },
        iterations,
        selected.len(),
    )?;
    Ok(FitResult {
        model,
        report: FitReport {
            training_rows: selected.len(),
            excluded_unknown_rows: partition_rows.len() - selected.len(),
            training_bases_with_known_rows: base_counts.len(),
            positive_rows: positives,
            negative_rows: selected.len() - positives,
            iterations,
            converged: maximum <= config.gradient_tolerance,
            initial_objective: initial,
            final_objective: objective,
            maximum_absolute_gradient: maximum,
            step_size: step,
        },
    })
}

pub(crate) fn objective_gradient(
    matrix: &[f64],
    responses: &[f64],
    weights: &[f64],
    beta: &[f64],
    l2: f64,
) -> Result<(f64, Vec<f64>), ModelError> {
    let dimensions = beta.len() - 1;
    let mut objective = 0.0;
    let mut gradient = vec![0.0; beta.len()];
    for ((row, &y), &w) in matrix.chunks_exact(dimensions).zip(responses).zip(weights) {
        let mut z = beta[0];
        for (&x, &b) in row.iter().zip(&beta[1..]) {
            z = finite(z + finite(x * b)?)?;
        }
        // SOURCE: Stable binary logistic loss, without clipping probabilities.
        let loss = if y == 1.0 { (-z).max(0.0) } else { z.max(0.0) } + (-z.abs()).exp().ln_1p();
        objective = finite(objective + finite(w * loss)?)?;
        let residual = finite(w * (sigmoid(z) - y))?;
        gradient[0] = finite(gradient[0] + residual)?;
        for j in 0..dimensions {
            gradient[j + 1] = finite(gradient[j + 1] + finite(residual * row[j])?)?;
        }
    }
    if l2 != 0.0 {
        for j in 1..beta.len() {
            objective = finite(objective + finite(0.5 * l2 * finite(beta[j] * beta[j])?)?)?;
            gradient[j] = finite(gradient[j] + finite(l2 * beta[j])?)?;
        }
    }
    Ok((objective, gradient))
}

// SOURCE: Shared by the actual optimizer and bounded one-step qualification API.
pub(crate) fn apply_step(beta: &mut [f64], gradient: &[f64], step: f64) -> Result<(), ModelError> {
    for (coefficient, g) in beta.iter_mut().zip(gradient) {
        *coefficient = finite(*coefficient - step * g)?;
    }
    Ok(())
}
