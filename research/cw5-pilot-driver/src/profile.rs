use cw4a_reference::reference_control::ReferenceProfile;
use cw4a_reference::{KernelBudget, NumericProfile};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    Development,
    TestOnly,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileFailure {
    Missing(&'static str),
    Malformed(&'static str),
    Unbound(&'static str),
    Population,
    UnknownField,
    Binding,
    Argv,
}

pub const SELECTED_FIELDS: &[&str] = &[
    "service_H_seconds",
    "development_calibration_H_seconds",
    "materiality_rule",
    "tour_quality_guards",
    "useful_time_checkpoints",
    "class_weights",
    "failure_and_censoring_rule",
    "reliability_rule",
    "uncertainty_and_multiplicity_rule",
    "outer_wall_cap_seconds",
    "outer_cpu_cap_seconds",
    "outer_memory_cap_bytes",
    "outer_transport_cap_bytes",
    "outer_attempt_cap",
    "kernel_work_cap",
    "kernel_requested_payload_cap_bytes",
    "kernel_proposal_cap",
    "checker_work_cap",
    "checker_scratch_cap_cells",
    "checker_timeout_seconds",
    "cleanup_max_seconds",
    "cleanup_reserve",
    "numeric_max_cities",
    "numeric_max_original_cost",
    "numeric_max_cuts_per_inequality",
    "numeric_max_inequalities",
    "numeric_max_abs_potential",
    "static_qualification_criterion",
    "two_opt_sweeps",
    "baseline_price_steps",
    "continuation_price_steps",
    "conventional_population",
    "conventional_multipliers",
    "optional_population",
    "optional_runtime_multipliers",
    "tour_multistart_schedule",
    "observation_event_cap",
    "collection_interval",
    "clock_uncertainty_bound",
    "frozen_driver_path",
    "frozen_driver_sha256",
    "pilot_invocation_argv",
    "reference_receiver_profile",
    "operational_encoding_profile",
    "trusted_check_channel_profile",
    "observer_profile",
    "cold_reset_profile",
    "independent_construction_profile",
    "execution_authority_card",
    "held_case_manifest",
    "held_case_custodian",
    "private_seed",
    "instance_commitment",
];

pub const EXTRA_FIELDS: &[&str] = &[
    "mode",
    "driver_work_cap",
    "driver_payload_cap_bytes",
    "adapter_work_cap",
    "adapter_payload_cap_bytes",
    "adapter_proposal_cap",
    "root",
    "scale",
    "max_event_rows",
    "batch_wall_cap_seconds",
    "clock_profile",
    "build_source_bindings",
    "kernel_layout",
    "reference_layout",
    "collector_layout",
    "cleanup_work_reserve",
    "max_record_bytes",
    "batch_payload_cap_bytes",
    "batch_driver_work_cap",
    "source_binding_work_cap",
    "source_binding_payload_cap_bytes",
    "profile_input_cap_bytes",
    "artifact_input_cap_bytes",
    "measurement_requirement",
    "deadline_enforcement",
    "trace_output_cap_bytes",
    "trace_export_work_cap",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InequalitySpec {
    pub cuts: Vec<(Vec<usize>, i128)>,
    pub beta: i128,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrozenPolicy {
    pub starts: Vec<usize>,
    pub sweeps: usize,
    pub root: usize,
    pub scale: i128,
    pub baseline_steps: Vec<i128>,
    pub continuation_steps: Vec<i128>,
    pub conventional: Vec<InequalitySpec>,
    pub conventional_multipliers: Vec<i128>,
    pub optional_multiplier: i128,
}

/// Every selected field is explicit, including HELD D5 and NOT_APPLICABLE unseen
/// fields. No default profile, numerical gate or performance PASS is supplied.
pub struct Profile {
    pub(crate) kind: RunKind,
    pub(crate) selected: BTreeMap<String, String>,
    pub(crate) kernel: KernelBudget,
    pub(crate) reference: ReferenceProfile,
    pub(crate) driver: KernelBudget,
    pub(crate) numeric: NumericProfile,
    pub(crate) policy: FrozenPolicy,
    pub(crate) calibration_ns: u64,
    pub(crate) checker_timeout_ns: u64,
    pub(crate) cleanup_ns: u64,
    pub(crate) wall_ns: u64,
    pub(crate) batch_ns: u64,
    pub(crate) cpu_ns: u64,
    pub(crate) memory_bytes: u64,
    pub(crate) transport_bytes: u64,
    pub(crate) clock_uncertainty_ns: u64,
    pub(crate) max_events: usize,
    pub(crate) max_record_bytes: usize,
    pub(crate) cleanup_work: u64,
}

fn value<'a>(m: &'a BTreeMap<String, String>, k: &'static str) -> Result<&'a str, ProfileFailure> {
    m.get(k)
        .map(String::as_str)
        .filter(|v| !v.is_empty())
        .ok_or(ProfileFailure::Missing(k))
}
fn unsigned(m: &BTreeMap<String, String>, k: &'static str) -> Result<u64, ProfileFailure> {
    value(m, k)?
        .parse()
        .map_err(|_| ProfileFailure::Malformed(k))
}
fn size(m: &BTreeMap<String, String>, k: &'static str) -> Result<usize, ProfileFailure> {
    usize::try_from(unsigned(m, k)?).map_err(|_| ProfileFailure::Malformed(k))
}
fn integer(m: &BTreeMap<String, String>, k: &'static str) -> Result<i128, ProfileFailure> {
    value(m, k)?
        .parse()
        .map_err(|_| ProfileFailure::Malformed(k))
}
fn seconds(m: &BTreeMap<String, String>, k: &'static str) -> Result<u64, ProfileFailure> {
    unsigned(m, k)?
        .checked_mul(1_000_000_000)
        .ok_or(ProfileFailure::Malformed(k))
}
fn list(m: &BTreeMap<String, String>, k: &'static str) -> Result<Vec<i128>, ProfileFailure> {
    let v = value(m, k)?;
    if v == "none" {
        return Ok(Vec::new());
    }
    v.split(',')
        .map(|x| x.parse().map_err(|_| ProfileFailure::Malformed(k)))
        .collect()
}
fn cuts(text: &str) -> Result<Vec<InequalitySpec>, ProfileFailure> {
    if text == "none" {
        return Ok(Vec::new());
    }
    // Explicit supplied certificate operands, not a graph/corpus generator.
    // A population entry is beta@alpha:city,city|alpha:city; entries use semicolons.
    text.split(';')
        .map(|entry| {
            let (beta, tail) = entry
                .split_once('@')
                .ok_or(ProfileFailure::Malformed("conventional_population"))?;
            let beta = beta
                .parse()
                .map_err(|_| ProfileFailure::Malformed("conventional_population"))?;
            let cuts = tail
                .split('|')
                .map(|c| {
                    let (a, vs) = c
                        .split_once(':')
                        .ok_or(ProfileFailure::Malformed("conventional_population"))?;
                    let alpha = a
                        .parse()
                        .map_err(|_| ProfileFailure::Malformed("conventional_population"))?;
                    let cities = vs
                        .split(',')
                        .map(|v| {
                            v.parse()
                                .map_err(|_| ProfileFailure::Malformed("conventional_population"))
                        })
                        .collect::<Result<Vec<usize>, _>>()?;
                    Ok((cities, alpha))
                })
                .collect::<Result<Vec<_>, ProfileFailure>>()?;
            Ok(InequalitySpec { cuts, beta })
        })
        .collect()
}

impl Profile {
    /// Parsing is bounded by the caller's explicit file-byte allowance. All map
    /// and parsing allocations belong to cold setup, not kernel proxy counts.
    pub fn parse(text: &str, max_bytes: usize) -> Result<Self, ProfileFailure> {
        if text.len() > max_bytes {
            return Err(ProfileFailure::Population);
        }
        let mut m = BTreeMap::new();
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line
                .split_once('=')
                .ok_or(ProfileFailure::Malformed("profile row"))?;
            if !SELECTED_FIELDS.contains(&k) && !EXTRA_FIELDS.contains(&k) {
                return Err(ProfileFailure::UnknownField);
            }
            if v.is_empty() || m.insert(k.to_owned(), v.to_owned()).is_some() {
                return Err(ProfileFailure::Malformed("duplicate/empty field"));
            }
        }
        for &k in SELECTED_FIELDS.iter().chain(EXTRA_FIELDS) {
            value(&m, k)?;
        }
        let kind = match value(&m, "mode")? {
            "development" => RunKind::Development,
            "TEST_ONLY" => RunKind::TestOnly,
            _ => return Err(ProfileFailure::Malformed("mode")),
        };
        for k in [
            "service_H_seconds",
            "materiality_rule",
            "tour_quality_guards",
            "useful_time_checkpoints",
            "class_weights",
            "failure_and_censoring_rule",
            "reliability_rule",
            "uncertainty_and_multiplicity_rule",
        ] {
            if value(&m, k)? != "HELD" {
                return Err(ProfileFailure::Unbound("D5 values are outside this driver"));
            }
        }
        for k in [
            "held_case_manifest",
            "held_case_custodian",
            "private_seed",
            "instance_commitment",
        ] {
            if value(&m, k)? != "NOT_APPLICABLE_EXPOSED_DEVELOPMENT" {
                return Err(ProfileFailure::Unbound("held cases not commissioned"));
            }
        }
        if value(&m, "optional_population")? != "CUT-C0-PLUS-ROOT" {
            return Err(ProfileFailure::Malformed("registered optional population"));
        }
        if value(&m, "reference_receiver_profile")? != "typed-process-local-v1"
            || value(&m, "operational_encoding_profile")? != "NOT_APPLICABLE_TYPED_LOCAL"
            || value(&m, "trusted_check_channel_profile")? != "direct-private-handle-v1"
        {
            return Err(ProfileFailure::Unbound("reference-only mode"));
        }
        let max_cities = size(&m, "numeric_max_cities")?;
        let max_original_cost = i64::try_from(integer(&m, "numeric_max_original_cost")?)
            .map_err(|_| ProfileFailure::Malformed("numeric_max_original_cost"))?;
        let numeric = NumericProfile {
            max_cities,
            max_original_cost,
            max_cuts_per_inequality: size(&m, "numeric_max_cuts_per_inequality")?,
            max_inequalities: size(&m, "numeric_max_inequalities")?,
            max_abs_potential: integer(&m, "numeric_max_abs_potential")?,
        };
        let kernel = KernelBudget {
            work: unsigned(&m, "kernel_work_cap")?,
            requested_payload_bytes: unsigned(&m, "kernel_requested_payload_cap_bytes")?,
            proposals: size(&m, "kernel_proposal_cap")?,
        };
        let driver = KernelBudget {
            work: unsigned(&m, "driver_work_cap")?,
            requested_payload_bytes: unsigned(&m, "driver_payload_cap_bytes")?,
            proposals: 0,
        };
        let reference = ReferenceProfile {
            max_cities,
            max_contributions: numeric.max_inequalities,
            max_cuts_per_inequality: numeric.max_cuts_per_inequality,
            adapter: KernelBudget {
                work: unsigned(&m, "adapter_work_cap")?,
                requested_payload_bytes: unsigned(&m, "adapter_payload_cap_bytes")?,
                proposals: size(&m, "adapter_proposal_cap")?,
            },
            checker_work: unsigned(&m, "checker_work_cap")?,
            checker_scratch_cells: size(&m, "checker_scratch_cap_cells")?,
        };
        let starts = list(&m, "tour_multistart_schedule")?
            .into_iter()
            .map(|x| {
                usize::try_from(x)
                    .map_err(|_| ProfileFailure::Malformed("tour_multistart_schedule"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let optional = list(&m, "optional_runtime_multipliers")?;
        if optional.len() != 1 {
            return Err(ProfileFailure::Population);
        }
        let policy = FrozenPolicy {
            starts,
            sweeps: size(&m, "two_opt_sweeps")?,
            root: size(&m, "root")?,
            scale: integer(&m, "scale")?,
            baseline_steps: list(&m, "baseline_price_steps")?,
            continuation_steps: list(&m, "continuation_price_steps")?,
            conventional: cuts(value(&m, "conventional_population")?)?,
            conventional_multipliers: list(&m, "conventional_multipliers")?,
            optional_multiplier: optional[0],
        };
        let result = Self {
            kind,
            kernel,
            reference,
            driver,
            numeric,
            policy,
            calibration_ns: seconds(&m, "development_calibration_H_seconds")?,
            checker_timeout_ns: seconds(&m, "checker_timeout_seconds")?,
            cleanup_ns: seconds(&m, "cleanup_max_seconds")?,
            wall_ns: seconds(&m, "outer_wall_cap_seconds")?,
            batch_ns: seconds(&m, "batch_wall_cap_seconds")?,
            cpu_ns: seconds(&m, "outer_cpu_cap_seconds")?,
            memory_bytes: unsigned(&m, "outer_memory_cap_bytes")?,
            transport_bytes: unsigned(&m, "outer_transport_cap_bytes")?,
            clock_uncertainty_ns: unsigned(&m, "clock_uncertainty_bound")?,
            max_events: size(&m, "max_event_rows")?,
            max_record_bytes: size(&m, "max_record_bytes")?,
            cleanup_work: unsigned(&m, "cleanup_work_reserve")?,
            selected: m,
        };
        result.validate()?;
        Ok(result)
    }
    pub fn kind(&self) -> RunKind {
        self.kind
    }
    pub fn field(&self, k: &'static str) -> Result<&str, ProfileFailure> {
        value(&self.selected, k)
    }
    pub fn validate(&self) -> Result<(), ProfileFailure> {
        if self.numeric.max_cities < 8
            || self.numeric.max_original_cost < 8
            || self.numeric.max_abs_potential < 0
            || self.numeric.max_inequalities < 1
            || self.numeric.max_cuts_per_inequality < 2
            || self.policy.root != 0
            || self.policy.scale <= 0
            || self.policy.optional_multiplier < 0
            || self.policy.conventional.len() != self.policy.conventional_multipliers.len()
            || self.policy.conventional.len() + 1 > self.numeric.max_inequalities
            || self.max_events < 4
            || self.max_events != size(&self.selected, "observation_event_cap")?
            || self.max_record_bytes < std::mem::size_of::<crate::driver::Event>()
            || self.cleanup_work >= self.driver.work
            || self.calibration_ns == 0
            || self.checker_timeout_ns == 0
            || self.cleanup_ns == 0
            || self.cleanup_work < 2
            || self.wall_ns
                < self
                    .calibration_ns
                    .checked_add(self.cleanup_ns)
                    .ok_or(ProfileFailure::Population)?
        {
            return Err(ProfileFailure::Population);
        }
        if self
            .policy
            .baseline_steps
            .iter()
            .chain(&self.policy.continuation_steps)
            .any(|x| *x < 0)
            || self.policy.conventional_multipliers.iter().any(|x| *x < 0)
            || unsigned(&self.selected, "outer_attempt_cap")? != 37
        {
            return Err(ProfileFailure::Population);
        }
        let need = self
            .wall_ns
            .checked_mul(37)
            .ok_or(ProfileFailure::Population)?;
        if self.batch_ns < need {
            return Err(ProfileFailure::Population);
        }
        if self.policy.starts.iter().any(|x| *x >= 8)
            || self
                .policy
                .conventional
                .iter()
                .any(|s| s.cuts.len() > self.numeric.max_cuts_per_inequality)
            || self.field("cleanup_reserve")? != "two-fixed-log-cells-plus-isolated-work-v1"
            || self.field("collection_interval")? != "every-stage-boundary"
            || self.field("cold_reset_profile")? != "fresh-controller-per-arm-v1"
            || self.field("independent_construction_profile")? != "packed-vs-dense-v1"
        {
            return Err(ProfileFailure::Population);
        }
        if self.kind == RunKind::Development
            && self.field("static_qualification_criterion")? == "TEST_ONLY_UNQUALIFIED"
        {
            return Err(ProfileFailure::Unbound("static qualification"));
        }
        if !matches!(
            self.field("measurement_requirement")?,
            "trace-only-v1" | "complete-tree-v1"
        ) || !matches!(
            self.field("deadline_enforcement")?,
            "receive-on-return-v1" | "external-hard-v1"
        ) {
            return Err(ProfileFailure::Unbound("observation/deadline mode"));
        }
        // Export is a separate proxy; physical sink cost stays NOT_OBSERVED.
        if unsigned(&self.selected, "trace_output_cap_bytes")? == 0
            || unsigned(&self.selected, "trace_export_work_cap")? == 0
        {
            return Err(ProfileFailure::Population);
        }
        Ok(())
    }
}
