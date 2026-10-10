use crate::{
    BoundProposal, Counters, Failure, Instance, KernelBudget, Meter, NumericProfile,
    PreparedInequality, Stage, SuppliedInequality, TourProposal, prepare_inequality, produce_bound,
    produce_tour,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    StaticSkip,
    AcquireMask,
    AcquireUse,
}

/// Every arm borrows this same preregistered configuration. No default or
/// result-dependent schedule, acquisition trigger or bundle search is provided.
pub struct Policy<'a> {
    pub tour_starts: &'a [usize],
    pub two_opt_sweeps: usize,
    pub root: usize,
    pub scale: i128,
    pub baseline_steps: &'a [i128],
    pub continuation_steps: &'a [i128],
    pub conventional_multipliers: &'a [i128],
    pub optional_multipliers: &'a [i128],
}

pub struct MatchedPlan<'a> {
    pub cities: usize,
    pub original_costs: &'a [i64],
    pub seed: &'a [usize],
    pub numeric: NumericProfile,
    pub conventional: &'a [SuppliedInequality<'a>],
    pub optional: &'a [SuppliedInequality<'a>],
    pub policy: Policy<'a>,
    pub budget: KernelBudget,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acquisition {
    Skipped,
    /// Structurally prepared under a hypothesis, not checker acceptance.
    PreparedUnderHypothesis {
        count: usize,
    },
    Incomplete {
        completed: usize,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialPhase {
    Conventional,
    Continuation,
}

#[derive(Debug)]
pub struct TrialProposal {
    pub phase: TrialPhase,
    pub proposal: BoundProposal,
}

/// All these boundaries are unimplemented/unobserved. This is not a receipt,
/// paid acquisition acknowledgement, publication record or zero-cost estimate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holds {
    pub reference_acceptor_missing: bool,
    pub independent_checks_not_observed: bool,
    pub complete_echo_schema_missing: bool,
    pub owned_loom_runtime_missing: bool,
    pub full_cost_and_funding_not_observed: bool,
    pub static_competence_not_qualified: bool,
    pub frozen_arm_receipts_missing: bool,
}

// Draft reports remain unverified. Only the separately checked reference
// publication path can construct this type; no draft getter promotes a proposal.
pub use crate::reference_control::CheckedResult;

pub struct DraftReport {
    pub arm: Arm,
    pub acquisition: Acquisition,
    pub tour: Option<TourProposal>,
    pub bound_trace: Vec<TrialProposal>,
    pub counters: Counters,
    pub first_failure: Option<Failure>,
}

impl DraftReport {
    pub fn holds(&self) -> Holds {
        Holds {
            reference_acceptor_missing: true,
            independent_checks_not_observed: true,
            complete_echo_schema_missing: true,
            owned_loom_runtime_missing: true,
            full_cost_and_funding_not_observed: true,
            static_competence_not_qualified: true,
            frozen_arm_receipts_missing: true,
        }
    }

    pub fn checked_result(&self) -> Result<CheckedResult, Holds> {
        Err(self.holds())
    }

    /// Separately metered diagnostic read, never an accepted-bound selection.
    /// Its debit is in the caller's observation meter, not the frozen prepare
    /// counters; callers must retain both when accounting for a larger action.
    pub fn best_proposed_index(&self, observer: &mut Meter) -> Result<Option<usize>, Failure> {
        let mut best = None;
        for (i, trial) in self.bound_trace.iter().enumerate() {
            observer.charge(Stage::Observation, 1)?;
            if trial.proposal.proposed_corrected.denominator <= 0
                || trial.proposal.proposed_corrected.denominator
                    != self.bound_trace[0].proposal.proposed_corrected.denominator
            {
                return Err(Failure::Malformed("diagnostic common scale"));
            }
            if best.is_none_or(|j: usize| {
                trial.proposal.proposed_corrected.numerator
                    > self.bound_trace[j].proposal.proposed_corrected.numerator
            }) {
                best = Some(i);
            }
        }
        Ok(best)
    }
}

fn prepare_population(
    instance: &Instance<'_>,
    supplied: &[SuppliedInequality<'_>],
    meter: &mut Meter,
    progress: &mut usize,
) -> Result<Vec<PreparedInequality>, Failure> {
    let mut output = meter.reserve(Stage::Acquisition, supplied.len())?;
    for &item in supplied {
        let prepared = prepare_inequality(instance, item, meter)?;
        meter.charge(Stage::Acquisition, 1)?;
        output.push(prepared);
        *progress += 1;
    }
    Ok(output)
}

fn reference_population<'a>(
    conventional: &'a [PreparedInequality],
    optional: &'a [PreparedInequality],
    meter: &mut Meter,
) -> Result<Vec<&'a PreparedInequality>, Failure> {
    let len = conventional
        .len()
        .checked_add(optional.len())
        .ok_or(Failure::ArithmeticOverflow(Stage::Observation))?;
    let mut references = meter.reserve(Stage::Observation, len)?;
    for item in conventional.iter().chain(optional) {
        meter.charge(Stage::Observation, 1)?;
        references.push(item);
    }
    Ok(references)
}

/// Conventional integer subgradient schedule, under the supplied hypotheses.
/// This is an optimizer, not an independent proof of any proposed minimum.
fn run_schedule(
    instance: &Instance<'_>,
    policy: &Policy<'_>,
    inequalities: &[&PreparedInequality],
    multipliers: &[i128],
    potentials: &mut [i128],
    steps: &[i128],
    phase: TrialPhase,
    trace: &mut Vec<TrialProposal>,
    meter: &mut Meter,
) -> Result<(), Failure> {
    let initial = produce_bound(
        instance,
        policy.root,
        policy.scale,
        potentials,
        inequalities,
        multipliers,
        meter,
    )?;
    meter.charge(Stage::Observation, 1)?;
    trace.push(TrialProposal {
        phase,
        proposal: initial,
    });
    for &step in steps {
        let previous = trace
            .last()
            .ok_or(Failure::Malformed("potential predecessor"))?;
        for (v, p) in potentials.iter_mut().enumerate() {
            meter.charge(Stage::Prices, 1)?;
            let degree = i128::try_from(previous.proposal.degrees[v])
                .map_err(|_| Failure::ArithmeticOverflow(Stage::Prices))?;
            let delta = degree
                .checked_sub(2)
                .and_then(|d| d.checked_mul(step))
                .ok_or(Failure::ArithmeticOverflow(Stage::Prices))?;
            let new = p
                .checked_add(delta)
                .ok_or(Failure::ArithmeticOverflow(Stage::Prices))?;
            if new
                .checked_abs()
                .ok_or(Failure::ArithmeticOverflow(Stage::Prices))?
                > instance.profile().max_abs_potential
            {
                return Err(Failure::PriceEnvelope);
            }
            *p = new;
        }
        let candidate = produce_bound(
            instance,
            policy.root,
            policy.scale,
            potentials,
            inequalities,
            multipliers,
            meter,
        )?;
        meter.charge(Stage::Observation, 1)?;
        trace.push(TrialProposal {
            phase,
            proposal: candidate,
        });
    }
    Ok(())
}

/// Fresh kernel meters and owned workspace per call, same immutable plan for
/// all arms. These host values are not clonable Loom custody or pending images.
/// A failed suffix retains the spent prefix and earlier UNVERIFIED proposals.
pub fn prepare_arm(plan: &MatchedPlan<'_>, arm: Arm) -> DraftReport {
    let mut meter = Meter::new(plan.budget);
    let mut report = DraftReport {
        arm,
        acquisition: if arm == Arm::StaticSkip {
            Acquisition::Skipped
        } else {
            Acquisition::Incomplete { completed: 0 }
        },
        tour: None,
        bound_trace: Vec::new(),
        counters: meter.counters(),
        first_failure: None,
    };
    let outcome = (|| -> Result<(), Failure> {
        let instance = Instance::new(plan.cities, plan.original_costs, plan.numeric, &mut meter)?;
        meter.charge(Stage::Observation, 1)?;
        let total = plan
            .conventional
            .len()
            .checked_add(plan.optional.len())
            .ok_or(Failure::ArithmeticOverflow(Stage::Observation))?;
        if total > plan.numeric.max_inequalities {
            return Err(Failure::CapacityEnvelope("inequality population"));
        }
        if total > 2 {
            return Err(Failure::UnsupportedProofProfile);
        }
        if plan.policy.conventional_multipliers.len() != plan.conventional.len()
            || plan.policy.optional_multipliers.len() != plan.optional.len()
            || plan.policy.root >= plan.cities
            || plan.policy.scale <= 0
        {
            return Err(Failure::Malformed("matched plan/finite bundle"));
        }
        for &step in plan
            .policy
            .baseline_steps
            .iter()
            .chain(plan.policy.continuation_steps)
        {
            meter.charge(Stage::Observation, 1)?;
            if step < 0 {
                return Err(Failure::Malformed("potential step"));
            }
        }
        // Public preregistered multipliers are common policy, not acquired beta.
        for &ell in plan
            .policy
            .conventional_multipliers
            .iter()
            .chain(plan.policy.optional_multipliers)
        {
            meter.charge(Stage::Observation, 1)?;
            if ell < 0 {
                return Err(Failure::Malformed("potential multiplier"));
            }
        }
        let trials = plan
            .policy
            .baseline_steps
            .len()
            .checked_add(plan.policy.continuation_steps.len())
            .and_then(|v| v.checked_add(2))
            .ok_or(Failure::ArithmeticOverflow(Stage::Observation))?;
        report.bound_trace = meter.reserve(Stage::Observation, trials)?;
        report.tour = Some(produce_tour(
            &instance,
            plan.seed,
            plan.policy.tour_starts,
            plan.policy.two_opt_sweeps,
            &mut meter,
        )?);
        let mut conventional_progress = 0usize;
        let conventional = prepare_population(
            &instance,
            plan.conventional,
            &mut meter,
            &mut conventional_progress,
        )?;
        let baseline_refs = reference_population(&conventional, &[], &mut meter)?;
        let mut p = meter.filled(Stage::Prices, plan.cities, 0i128)?;
        run_schedule(
            &instance,
            &plan.policy,
            &baseline_refs,
            plan.policy.conventional_multipliers,
            &mut p,
            plan.policy.baseline_steps,
            TrialPhase::Conventional,
            &mut report.bound_trace,
            &mut meter,
        )?;

        let mut completed = 0usize;
        let optional = if arm == Arm::StaticSkip {
            Vec::new()
        } else {
            match prepare_population(&instance, plan.optional, &mut meter, &mut completed) {
                Ok(items) => {
                    report.acquisition =
                        Acquisition::PreparedUnderHypothesis { count: items.len() };
                    items
                }
                Err(error) => {
                    report.acquisition = Acquisition::Incomplete { completed };
                    return Err(error);
                }
            }
        };
        // Mask boundary: neither optional coefficients, beta nor their induced
        // tree/degrees are passed into continuation. There is no numeric cache
        // or result-dependent schedule. Budget depletion/admin status remain
        // visible; real receipt/checker timing is explicitly NOT OBSERVED.
        let visible_optional = if arm == Arm::AcquireUse {
            optional.as_slice()
        } else {
            &[]
        };
        let refs = reference_population(&conventional, visible_optional, &mut meter)?;
        let mut ell = meter.reserve(Stage::Observation, refs.len())?;
        for &value in plan.policy.conventional_multipliers {
            meter.charge(Stage::Observation, 1)?;
            ell.push(value);
        }
        if arm == Arm::AcquireUse {
            for &value in plan.policy.optional_multipliers {
                meter.charge(Stage::Observation, 1)?;
                ell.push(value);
            }
        }
        // Saved acquisition budget remains available to the static arm's same
        // full continuation schedule. There is no artificially smaller ceiling.
        run_schedule(
            &instance,
            &plan.policy,
            &refs,
            &ell,
            &mut p,
            plan.policy.continuation_steps,
            TrialPhase::Continuation,
            &mut report.bound_trace,
            &mut meter,
        )?;
        Ok(())
    })();
    report.first_failure = outcome.err();
    report.counters = meter.counters();
    report
}
