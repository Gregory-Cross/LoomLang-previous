use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CostFrequency {
    OncePerInstance,
    OncePerRepresentation,
    OncePerDecisionState,
    OncePerDecision,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReuseScope {
    None,
    CurrentDecision,
    CurrentInstance,
    InstanceFamily,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComplexityEvidence {
    DeclaredUnverified,
    DerivedFromImplementation,
    EmpiricallySupported,
    CertificateChecked,
    FormallyVerified,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ComplexityClaim {
    pub expression: String,
    pub evidence: ComplexityEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WorkModel {
    pub work_units: u64,
    pub unit_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResourceProfile {
    pub allocations: u64,
    pub peak_bytes: u64,
    pub elapsed_nanos: Option<u128>,
}

/// Implements `impl:LAB-REP-ACQUISITION`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AcquisitionPlan {
    pub frequency: CostFrequency,
    pub reuse_scope: ReuseScope,
    pub deterministic_work_model: Option<WorkModel>,
    pub measured_profile: Option<ResourceProfile>,
    pub asymptotic_claim: Option<ComplexityClaim>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquisition_costs_do_not_require_unsupported_complexity_claims() {
        let plan = AcquisitionPlan {
            frequency: CostFrequency::OncePerRepresentation,
            reuse_scope: ReuseScope::CurrentInstance,
            deterministic_work_model: Some(WorkModel {
                work_units: 12,
                unit_name: "matrix entries".into(),
            }),
            measured_profile: None,
            asymptotic_claim: None,
        };
        assert!(plan.asymptotic_claim.is_none());
        assert_eq!(plan.deterministic_work_model.unwrap().work_units, 12);
    }
}
