//! Selected C V2 operation accounting. V1 retains its historical event stream.
use super::*;

pub(super) fn bytes_equal_selected(
    rule: InvocationCompatibilityRule,
    left: &[u8],
    right: &[u8],
    observer: &AuthorityObservationV1,
    label: &'static str,
) -> Result<bool, I1Error> {
    if rule == InvocationCompatibilityRule::V1 {
        return Ok(left == right);
    }
    #[cfg(test)]
    observer.operation_boundary(label, false);
    let equal = observer.compare_bytes(left, right)?;
    #[cfg(test)]
    observer.operation_boundary(label, true);
    let _ = label;
    Ok(equal)
}

pub(super) fn structural_equal_selected<T: PartialEq + ?Sized>(
    rule: InvocationCompatibilityRule,
    left: &T,
    right: &T,
    observer: &AuthorityObservationV1,
    label: &'static str,
    bounds: impl FnOnce() -> Result<(usize, usize), I1Error>,
) -> Result<bool, I1Error> {
    if rule == InvocationCompatibilityRule::V1 {
        return Ok(left == right);
    }
    #[cfg(test)]
    observer.operation_boundary(label, false);
    let (left_bound, right_bound) = bounds()?;
    // C's existing unit is the larger complete operand, not their sum.
    observer.precharge_structural_equality(left_bound, right_bound)?;
    let equal = left == right;
    #[cfg(test)]
    observer.operation_boundary(label, true);
    let _ = label;
    Ok(equal)
}

pub(super) fn clone_retained_selected<T: Clone>(
    rule: InvocationCompatibilityRule,
    value: &T,
    observer: &AuthorityObservationV1,
    label: &'static str,
    bound: impl FnOnce() -> Result<usize, I1Error>,
) -> Result<T, I1Error> {
    if rule == InvocationCompatibilityRule::V1 {
        return Ok(value.clone());
    }
    #[cfg(test)]
    observer.operation_boundary(label, false);
    observer.retain_canonical_copy(bound()?)?;
    let retained = value.clone();
    #[cfg(test)]
    observer.operation_boundary(label, true);
    let _ = label;
    Ok(retained)
}

pub(super) fn canonical_identity_bytes_selected(
    domain: &[u8],
    payload: &[u8],
    rule: InvocationCompatibilityRule,
    observer: &AuthorityObservationV1,
    label: &'static str,
) -> Result<Vec<u8>, I1Error> {
    if rule == InvocationCompatibilityRule::V1 {
        return Ok(canonical_identity_bytes(domain, payload));
    }
    #[cfg(test)]
    observer.operation_boundary(label, false);
    let length = observer.add(domain.len(), payload.len())?;
    // Both portions are already local. Authorize the complete second output
    // before allocation/copy; this is not another predecessor-source read.
    observer.retain_canonical_copy(length)?;
    let mut bytes = Vec::with_capacity(length);
    bytes.extend_from_slice(domain);
    bytes.extend_from_slice(payload);
    #[cfg(test)]
    observer.operation_boundary(label, true);
    let _ = label;
    Ok(bytes)
}

pub(super) fn representative_equal_selected(
    rule: InvocationCompatibilityRule,
    stored: &SemanticParameterUsageProfileV1,
    first: &SemanticParameterUsageProfileV1,
    observer: &AuthorityObservationV1,
    label: &'static str,
) -> Result<bool, I1Error> {
    structural_equal_selected(rule, stored, first, observer, label, || {
        Ok((
            canonical_census::parameter_profile_clone_bytes(stored)?,
            canonical_census::parameter_profile_clone_bytes(first)?,
        ))
    })
}

pub(super) fn derivations_equal_selected(
    rule: InvocationCompatibilityRule,
    mode: EntryDerivationModeV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,
    reconstructed: &PrivateCandidateProtocolMeetDerivationV1,
    observer: &AuthorityObservationV1,
) -> Result<bool, I1Error> {
    if rule == InvocationCompatibilityRule::V2 {
        return structural_equal_selected(
            rule,
            stored,
            reconstructed,
            observer,
            "C V2 derivation equality",
            || {
                Ok((
                    canonical_census::candidate_meet_derivation_structural_equality_bound(stored)?,
                    canonical_census::candidate_meet_derivation_structural_equality_bound(
                        reconstructed,
                    )?,
                ))
            },
        );
    }
    // Preserve the frozen V1 accounting, including its EntryV1-specific debit.
    // The full V2 census above already includes the separately retained B root.
    observer.precharge_structural_equality(
        stored.readiness.canonical_bytes,
        reconstructed.readiness.canonical_bytes,
    )?;
    if mode == EntryDerivationModeV1::EntryV1 {
        observer.precharge_structural_equality(
            stored.subject_requirement_root.canonical_bytes().len(),
            reconstructed
                .subject_requirement_root
                .canonical_bytes()
                .len(),
        )?;
    }
    Ok(stored == reconstructed)
}
