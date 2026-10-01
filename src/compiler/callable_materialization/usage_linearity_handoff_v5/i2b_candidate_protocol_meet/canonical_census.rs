//! Pure census of every independently owned canonical buffer in C meet records.
//! Moved from D's C-subtree census without changing the counted operands.
//! Scalars, container allocation, and noncanonical paths are excluded.

use super::*;

pub(super) fn canonical_buffer_sum(
    counts: impl IntoIterator<Item = usize>,
) -> Result<usize, I1Error> {
    counts.into_iter().try_fold(0usize, |total, count| {
        total
            .checked_add(count)
            .ok_or(I1Error::ResourceCounterOverflow(
                "I2B-C canonical clone census",
            ))
    })
}

fn canonical_buffer_add(total: &mut usize, bytes: usize) -> Result<(), I1Error> {
    *total = total
        .checked_add(bytes)
        .ok_or(I1Error::CanonicalLengthOverflow)?;
    Ok(())
}

/// Complete profile census: convention identity, every parameter object
/// identity, and the separately owned profile identity.
pub(super) fn parameter_profile_clone_bytes(
    profile: &SemanticParameterUsageProfileV1,
) -> Result<usize, I1Error> {
    let mut total = profile.application_convention.canonical_bytes().len();
    for parameter in profile.logical_parameters.iter() {
        total = total
            .checked_add(parameter.semantic_object.canonical_bytes().len())
            .ok_or(I1Error::ResourceCounterOverflow(
                "I2B-C canonical clone census",
            ))?;
    }
    total
        .checked_add(profile.identity.canonical_bytes().len())
        .ok_or(I1Error::ResourceCounterOverflow(
            "I2B-C canonical clone census",
        ))
}
pub(super) fn meet_site_structural_equality_bound(
    value: &CallableProtocolUseSiteV1,
) -> Result<usize, I1Error> {
    canonical_buffer_sum([
        value.owner.canonical_bytes().len(),
        value.identity.canonical_bytes().len(),
    ])
}

pub(super) fn meet_relation_structural_equality_bound(
    value: &PrivateCallableProtocolUseRelationV1,
) -> Result<usize, I1Error> {
    match value {
        PrivateCallableProtocolUseRelationV1::Closed {
            local_lookup_coordinate: _,
            use_site,
            declaration,
            semantic_protocol,
            identity,
        } => canonical_buffer_sum([
            use_site.canonical_bytes().len(),
            declaration.canonical_bytes().len(),
            semantic_protocol.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        PrivateCallableProtocolUseRelationV1::OpenUnresolved {
            local_lookup_coordinate: _,
            use_site,
            semantic_protocol,
            identity,
        } => canonical_buffer_sum([
            use_site.canonical_bytes().len(),
            semantic_protocol.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}

pub(super) fn meet_subject_structural_equality_bound(
    value: &CandidateDefinitionSubjectV1,
) -> Result<usize, I1Error> {
    let mut total = canonical_buffer_sum([
        value.candidate_owner.canonical_bytes().len(),
        value.flow_occurrence.canonical_bytes().len(),
        value.candidate_arm.canonical_bytes().len(),
        value.identity.canonical_bytes().len(),
    ])?;
    for contributor in value.contributors.iter() {
        canonical_buffer_add(&mut total, contributor.canonical_bytes().len())?;
    }
    Ok(total)
}

pub(super) fn meet_fields_structural_equality_bound(
    value: &MeetFieldsV1,
) -> Result<usize, I1Error> {
    canonical_buffer_sum([
        parameter_profile_clone_bytes(&value.parameter_profile)?,
        value.compatibility.as_ref().map_or(0, |value| value.len()),
        value.result_identity.canonical_bytes().len(),
    ])
}

pub(super) fn meet_mismatch_facts_structural_equality_bound(
    values: &[CanonicalMeetMismatchFactV1],
) -> Result<usize, I1Error> {
    let mut total = 0;
    for fact in values {
        canonical_buffer_add(&mut total, fact.identity.canonical_bytes().len())?;
        for observation in fact.observations.iter() {
            canonical_buffer_add(&mut total, observation.participant.len())?;
            canonical_buffer_add(&mut total, observation.observed_value.len())?;
            canonical_buffer_add(
                &mut total,
                observation
                    .compatibility
                    .as_ref()
                    .map_or(0, |value| value.len()),
            )?;
            if let Some((_, arm, payload)) = &observation.lifted_candidate {
                canonical_buffer_add(&mut total, arm.canonical_bytes().len())?;
                canonical_buffer_add(&mut total, payload.len())?;
            }
        }
    }
    Ok(total)
}

pub(super) fn candidate_meet_outcome_structural_equality_bound(
    value: &CandidateDefinitionMeetOutcomeV1,
) -> Result<usize, I1Error> {
    // Each variant retains its subject and contributor/declaration collections,
    // besides its encoded payload and stable identity. No root-size shortcut.
    match value {
        CandidateDefinitionMeetOutcomeV1::Requirement(value) => {
            let mut total = canonical_buffer_sum([
                meet_subject_structural_equality_bound(&value.subject)?,
                value.use_declaration.canonical_bytes().len(),
                value.semantic_protocol.canonical_bytes().len(),
                value.producer.canonical_bytes().len(),
                meet_fields_structural_equality_bound(&value.fields)?,
                value.canonical_bytes.len(),
                value.identity.canonical_bytes().len(),
            ])?;
            for contributor in value.contributors.iter() {
                canonical_buffer_add(&mut total, contributor.canonical_bytes().len())?;
            }
            for declaration in value.candidate_origin_declarations.iter() {
                canonical_buffer_add(&mut total, declaration.canonical_bytes().len())?;
            }
            Ok(total)
        }
        CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => {
            let mut total = canonical_buffer_sum([
                meet_subject_structural_equality_bound(&value.subject)?,
                value.use_declaration.canonical_bytes().len(),
                value.semantic_protocol.canonical_bytes().len(),
                value.producer.canonical_bytes().len(),
                meet_mismatch_facts_structural_equality_bound(&value.mismatch_facts)?,
                value.canonical_bytes.len(),
                value.identity.canonical_bytes().len(),
            ])?;
            for contributor in value.contributors.iter() {
                canonical_buffer_add(&mut total, contributor.canonical_bytes().len())?;
            }
            for declaration in value.candidate_origin_declarations.iter() {
                canonical_buffer_add(&mut total, declaration.canonical_bytes().len())?;
            }
            Ok(total)
        }
    }
}

pub(super) fn meet_arm_outcomes_structural_equality_bound(
    values: &[CandidateArmOutcomeV1],
) -> Result<usize, I1Error> {
    let mut total = 0;
    for value in values {
        canonical_buffer_add(
            &mut total,
            canonical_buffer_sum([
                value.arm.canonical_bytes().len(),
                value.candidate.canonical_bytes().len(),
                candidate_meet_outcome_structural_equality_bound(&value.outcome)?,
            ])?,
        )?;
    }
    Ok(total)
}

pub(super) fn closed_meet_outcome_structural_equality_bound(
    value: &ClosedProtocolUseMeetOutcomeV1,
) -> Result<usize, I1Error> {
    match value {
        ClosedProtocolUseMeetOutcomeV1::Requirement(value) => {
            let mut total = canonical_buffer_sum([
                value.use_site.canonical_bytes().len(),
                value.use_declaration.canonical_bytes().len(),
                value.semantic_protocol.canonical_bytes().len(),
                value.producer.canonical_bytes().len(),
                meet_fields_structural_equality_bound(&value.fields)?,
                value.canonical_bytes.len(),
                value.identity.canonical_bytes().len(),
            ])?;
            for requirement in value.candidate_requirements.iter() {
                canonical_buffer_add(&mut total, requirement.canonical_bytes().len())?;
            }
            Ok(total)
        }
        ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(value) => canonical_buffer_sum([
            value.use_site.canonical_bytes().len(),
            value.use_declaration.canonical_bytes().len(),
            value.semantic_protocol.canonical_bytes().len(),
            // These are distinct owned records from enclosing Closed.candidates.
            meet_arm_outcomes_structural_equality_bound(&value.candidate_outcomes)?,
            meet_mismatch_facts_structural_equality_bound(&value.mismatch_facts)?,
            value.canonical_bytes.len(),
            value.identity.canonical_bytes().len(),
        ]),
    }
}

pub(super) fn prospective_meet_outcome_structural_equality_bound(
    value: &ProspectiveUseOutcomeV1,
) -> Result<usize, I1Error> {
    match value {
        ProspectiveUseOutcomeV1::Closed {
            declaration,
            relation,
            candidates,
            outcome,
        } => canonical_buffer_sum([
            declaration.producer.canonical_bytes().len(),
            declaration.declaration.canonical_bytes().len(),
            meet_relation_structural_equality_bound(relation)?,
            meet_arm_outcomes_structural_equality_bound(candidates)?,
            closed_meet_outcome_structural_equality_bound(outcome)?,
        ]),
        ProspectiveUseOutcomeV1::Open { relation, outcome } => canonical_buffer_sum([
            meet_relation_structural_equality_bound(relation)?,
            outcome.use_site.canonical_bytes().len(),
            outcome.relation.canonical_bytes().len(),
            outcome.semantic_protocol.canonical_bytes().len(),
            outcome.identity.canonical_bytes().len(),
        ]),
    }
}

pub(super) fn candidate_meet_derivation_structural_equality_bound(
    value: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<usize, I1Error> {
    let mut total = canonical_buffer_sum([
        value.subject_requirement_root.canonical_bytes().len(),
        value.root.canonical_bytes().len(),
    ])?;
    for record in value.ordinary.iter() {
        canonical_buffer_add(
            &mut total,
            canonical_buffer_sum([
                meet_site_structural_equality_bound(&record.site)?,
                prospective_meet_outcome_structural_equality_bound(&record.outcome)?,
                record.identity.canonical_bytes().len(),
            ])?,
        )?;
    }
    for record in value.traversal.iter() {
        canonical_buffer_add(
            &mut total,
            canonical_buffer_sum([
                meet_site_structural_equality_bound(&record.site)?,
                prospective_meet_outcome_structural_equality_bound(&record.outcome)?,
                record.identity.canonical_bytes().len(),
            ])?,
        )?;
    }
    Ok(total)
}
