//! Allocation-free decisions shared by the owning predecessor adapters.
//! Positive decisions still require the caller's exact proof and support DAG;
//! the production V1 adapter can construct only Unknown/May facts.
pub(crate) use super::propagation::PropagationResource as Resource;
use super::*;
pub(crate) fn limit(resource: Resource) -> usize {
    super::propagation::PropagationBudgets::default().limit(resource)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Continuation {
    Unknown,
    May,
    ProvenNo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Choice {
    NoRemaining,
    May,
    Unknown,
    RequiresProof,
}
pub(crate) fn choice(remaining: impl Iterator<Item = Continuation>) -> Choice {
    let mut count = 0;
    let mut unknown = false;
    for value in remaining {
        count += 1;
        match value {
            Continuation::May => return Choice::May,
            Continuation::Unknown => unknown = true,
            Continuation::ProvenNo => (),
        }
    }
    if count == 0 {
        Choice::NoRemaining
    } else if unknown {
        Choice::Unknown
    } else {
        Choice::RequiresProof
    }
}
pub(crate) fn predecessor(
    may_execute: bool,
    may_continue: bool,
    requires_continuation: bool,
) -> bool {
    may_execute && (!requires_continuation || may_continue)
}
pub(crate) fn normal_control_continuation(tag: u8) -> bool {
    matches!(tag, 1 | 4 | 5 | 8 | 9)
}
pub(crate) fn normal_control_outcome(tag: u8) -> bool {
    matches!(tag, 1 | 2 | 4 | 5 | 8 | 9)
}
pub(crate) fn control_outcomes(
    kind: crate::compiler::effect_preparation::effect_control::ResolvedControlKind,
) -> &'static [u8] {
    use crate::compiler::effect_preparation::effect_control::ResolvedControlKind as K;
    match kind {
        K::OptionMap => &[1, 2],
        K::VectorMap => &[3, 4, 5, 6, 7, 8],
        K::Iterate => &[9, 10, 11],
    }
}
// Fixed registry only. There is intentionally no profile/producer parameter.
pub(crate) fn production_profile() -> Vec<u8> {
    encode_profile(EndpointProfileKind::ProductionV1, &[]).expect("fixed production profile")
}
pub(crate) fn production_profile_capacity() -> usize {
    8 + PROFILE_DOMAIN.len()
        + 2
        + 1
        + 8
        + [
            FACT_ALGEBRA_SCHEMA,
            CONCLUSION_KEY_SCHEMA,
            SUPPORT_RULE_SCHEMA,
            PROOF_NORMAL_FORM_SCHEMA,
            PROOF_RANK_SCHEMA,
            OUTCOME_SCHEMA,
        ]
        .iter()
        .map(|s| 8 + s.len())
        .sum::<usize>()
}
pub(crate) fn valid_production_profile(bytes: &[u8]) -> bool {
    bytes == production_profile()
}
