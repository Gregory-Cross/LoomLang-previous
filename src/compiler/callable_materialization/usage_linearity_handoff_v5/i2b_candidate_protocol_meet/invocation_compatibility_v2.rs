use super::*;

/// Independent of initializer-entry selection. V1 remains the historical
/// complete attributed-profile relation; V2 is the owner-adopted successor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) enum InvocationCompatibilityRule {
    V1,
    V2,
}

pub(super) fn emit_compatibility_version(
    bytes: &mut Vec<u8>,
    observer: &AuthorityObservationV1,
) -> Result<(), I1Error> {
    authority_observation::emit_canonical_bytes(
        bytes,
        b"LOOM\0C_INVOCATION_COMPATIBILITY\0V2",
        observer,
    )
}

pub(super) fn observation_comparison_value(
    value: &MeetMismatchObservationV1,
    field: MeetMismatchFieldV1,
) -> &[u8] {
    if value.rule == InvocationCompatibilityRule::V2
        && field == MeetMismatchFieldV1::LogicalParameterProfile
    {
        // Missing K is rejected by encoding and exact independently rebuilt
        // observation equality. It never selects the attributed V1 predicate.
        value.compatibility.as_deref().unwrap_or(&[])
    } else {
        &value.observed_value
    }
}

impl<'a> I2bCandidateMeetBudget<'a> {
    pub(super) fn selected(
        limits: I2bCandidateMeetLimits,
        rule: InvocationCompatibilityRule,
        module: &'a MonoCatModule,
        shadow: &'a ShadowCallableUsageAuthorityV1,
    ) -> Self {
        let mut value = Self::new(limits);
        if rule == InvocationCompatibilityRule::V2 {
            value.compatibility_source = Some((module, shadow));
        }
        value
    }
    pub(super) fn rule(&self) -> InvocationCompatibilityRule {
        if self.compatibility_source.is_some() {
            InvocationCompatibilityRule::V2
        } else {
            InvocationCompatibilityRule::V1
        }
    }
    fn projection(
        &mut self,
        owner: &StableCallableOwnerDefinitionIdentityV5,
        profile: &SemanticParameterUsageProfileV1,
        observer: &AuthorityObservationV1,
    ) -> Result<Option<Box<[u8]>>, I2bCandidateMeetError> {
        let Some((module, shadow)) = self.compatibility_source else {
            return Ok(None);
        };
        self.count("field/disposition work", 1)?;
        self.count("field/disposition work", profile.logical_parameters.len())?;
        Ok(Some(checked_invocation_compatibility_observed(
            module, shadow, owner, profile, observer,
        )?))
    }
    pub(super) fn subject_projection(
        &mut self,
        value: &CandidateSubjectRequirementV1,
        observer: &AuthorityObservationV1,
    ) -> Result<Option<Box<[u8]>>, I2bCandidateMeetError> {
        self.projection(requirement_owner(value), &value.parameter_profile, observer)
    }
    pub(super) fn candidate_projection(
        &mut self,
        value: &CandidateCallableUsageRequirementV1,
        observer: &AuthorityObservationV1,
    ) -> Result<Option<Box<[u8]>>, I2bCandidateMeetError> {
        let projection = self.projection(
            &value.subject.candidate_owner,
            &value.fields.parameter_profile,
            observer,
        )?;
        if !same_projection(&projection, &value.fields.compatibility, observer)? {
            return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
        }
        Ok(projection)
    }
    pub(super) fn subject_agrees(
        &mut self,
        stored: &MeetFieldsV1,
        value: &CandidateSubjectRequirementV1,
        observer: &AuthorityObservationV1,
    ) -> Result<bool, I2bCandidateMeetError> {
        let projection = self.subject_projection(value, observer)?;
        Ok(
            same_projection(&stored.compatibility, &projection, observer)?
                && (self.rule() == InvocationCompatibilityRule::V2
                    || stored.parameter_profile == value.parameter_profile),
        )
    }
    pub(super) fn candidate_agrees(
        &mut self,
        stored: &MeetFieldsV1,
        value: &CandidateCallableUsageRequirementV1,
        observer: &AuthorityObservationV1,
    ) -> Result<bool, I2bCandidateMeetError> {
        let projection = self.candidate_projection(value, observer)?;
        Ok(
            same_projection(&stored.compatibility, &projection, observer)?
                && (self.rule() == InvocationCompatibilityRule::V2
                    || stored.parameter_profile == value.fields.parameter_profile),
        )
    }
}

fn same_projection(
    left: &Option<Box<[u8]>>,
    right: &Option<Box<[u8]>>,
    observer: &AuthorityObservationV1,
) -> Result<bool, I1Error> {
    match (left, right) {
        (Some(left), Some(right)) => observer.compare_bytes(left, right),
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}

pub(super) fn checked_invocation_compatibility_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    owner: &StableCallableOwnerDefinitionIdentityV5,
    profile: &SemanticParameterUsageProfileV1,
    observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;

    // Resolve the contributor's stable owner to exactly one local definition.
    // Never use the generated use declaration, display name, first profile,
    // local protocol handle, or a fingerprint for this association.
    let mut definition = None;
    for (&candidate, identity) in &shadow.owners {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if observer.compare_bytes(identity.canonical_bytes(), owner.canonical_bytes())? {
            if definition.replace(candidate).is_some() {
                return Err(I2bCandidateMeetError::DuplicateCandidate);
            }
        }
    }
    let definition = definition.ok_or(I2bCandidateMeetError::MissingOwner)?;
    let data = module
        .definitions
        .get(definition)
        .ok_or(I2bCandidateMeetError::MissingOwner)?;

    // B's producer clones this exact definition's checked I1 usage; reject a
    // foreign or substituted profile before removing owner attribution in K.
    let mut usage = None;
    for candidate in shadow.definition_usage.iter() {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if candidate.definition == definition {
            if usage.replace(candidate).is_some() {
                return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
            }
        }
    }
    let usage = usage.ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
    observer.precharge_structural_equality(
        profile_comparison_bytes(profile)?,
        profile_comparison_bytes(&usage.parameter_profile)?,
    )?;
    if profile != &usage.parameter_profile {
        return Err(I2bCandidateMeetError::ForeignSubjectRequirement);
    }

    // Borrow I1's authenticated dense rows. Recheck the source convention
    // boundaries without an owned parameter vector or semantic traversal set.
    // Full I1 producer authentication (including generated modes) remains P's
    // prerequisite, not an inference from an arbitrary module/shadow pair.
    let input = match (shadow.root.mode(), data.kind) {
        (EntryDerivationModeV1::EntryV1, DefinitionKind::GlobalInitializer) => {
            checked_entry_observed(module, definition, observer)?.input()
        }
        _ => {
            let local = module
                .callable_signatures
                .by_definition
                .get(definition)
                .and_then(|value| *value)
                .ok_or(I1Error::MissingDefinitionProtocol(definition))?;
            module
                .callable_signatures
                .semantic(local)
                .map_err(|_| I1Error::MissingSemanticProtocol(local))?
                .domain
        }
    };
    let count = if data.kind == DefinitionKind::GlobalInitializer {
        0
    } else {
        usize::from(data.user_parameter_count)
    };
    if count == 0
        && !matches!(
            module.callable_signatures.objects.get(input),
            Some(SemanticObject::Unit)
        )
    {
        return Err(I1Error::InvalidSourceApplicationConvention.into());
    }
    let input_identity = shadow
        .semantic
        .objects
        .get(&input)
        .ok_or(I1Error::MissingSemanticObject(input))?;
    if profile.logical_parameters.len() != count {
        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
    }

    // Reconstruct complete I1 owner-bound convention and profile identities.
    // The encoded K below is separately versioned, but I1 bytes stay unchanged.
    let mut convention_payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut convention_payload,
        &[definition_kind_tag(data.kind)],
        observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut convention_payload,
        &data.user_parameter_count.to_le_bytes(),
        observer,
    )?;
    write_bytes_observed(&mut convention_payload, owner.canonical_bytes(), observer)?;
    write_bytes_observed(
        &mut convention_payload,
        input_identity.canonical_bytes(),
        observer,
    )?;
    write_len_observed(&mut convention_payload, count, observer)?;
    for ordinal in 0..count {
        let parameter = source_parameter_at(module, input, count, ordinal, observer)?;
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let object = shadow
            .semantic
            .objects
            .get(&parameter)
            .ok_or(I1Error::MissingSemanticObject(parameter))?;
        write_bytes_observed(&mut convention_payload, object.canonical_bytes(), observer)?;
    }
    let mut convention = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut convention,
        StableSourceApplicationConventionIdentity::DOMAIN,
        observer,
    )?;
    authority_observation::append_canonical_bytes(&mut convention, &convention_payload, observer)?;
    if !observer.compare_bytes(
        &convention,
        profile.application_convention.canonical_bytes(),
    )? {
        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
    }

    let mut profile_payload = Vec::new();
    write_bytes_observed(&mut profile_payload, &convention, observer)?;
    write_len_observed(&mut profile_payload, count, observer)?;
    // K is a complete typed comparison serialization, NOT an I1 identity.
    #[cfg(test)]
    observer.operation_boundary("C V2 compatibility encode", false);
    let mut k = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut k,
        b"LOOM\0CALLABLE_I2B_C_INVOCATION_COMPATIBILITY\0V2",
        observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut k,
        &[definition_kind_tag(data.kind)],
        observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut k,
        &data.user_parameter_count.to_le_bytes(),
        observer,
    )?;
    write_bytes_observed(&mut k, input_identity.canonical_bytes(), observer)?;
    write_len_observed(&mut k, count, observer)?;
    for (ordinal, row) in profile.logical_parameters.iter().enumerate() {
        let parameter = source_parameter_at(module, input, count, ordinal, observer)?;
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let object = shadow
            .semantic
            .objects
            .get(&parameter)
            .ok_or(I1Error::MissingSemanticObject(parameter))?;
        let ordinal = u32::try_from(ordinal).map_err(|_| I1Error::CanonicalLengthOverflow)?;
        // Exact equality with this definition's authenticated I1 usage
        // establishes the generated mode without another semantic traversal.
        let mode = usage.parameter_profile.logical_parameters
            [usize::try_from(ordinal).map_err(|_| I1Error::CanonicalLengthOverflow)?]
        .mode;
        if row.ordinal != ordinal
            || !observer.compare_bytes(
                row.semantic_object.canonical_bytes(),
                object.canonical_bytes(),
            )?
            || row.mode != mode
        {
            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
        }
        authority_observation::emit_canonical_bytes(
            &mut profile_payload,
            &ordinal.to_le_bytes(),
            observer,
        )?;
        write_bytes_observed(&mut profile_payload, object.canonical_bytes(), observer)?;
        authority_observation::emit_canonical_bytes(&mut profile_payload, &[mode.tag()], observer)?;
        authority_observation::emit_canonical_bytes(
            &mut profile_payload,
            b"GENERATED_PARAMETER_MODE_V1",
            observer,
        )?;

        authority_observation::emit_canonical_bytes(&mut k, &ordinal.to_le_bytes(), observer)?;
        write_bytes_observed(&mut k, object.canonical_bytes(), observer)?;
        authority_observation::emit_canonical_bytes(&mut k, &[mode.tag()], observer)?;
        authority_observation::emit_canonical_bytes(
            &mut k,
            b"GENERATED_PARAMETER_MODE_V1",
            observer,
        )?;
    }
    let mut expected_profile = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut expected_profile,
        StableSemanticParameterUsageProfileIdentityV1::DOMAIN,
        observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut expected_profile, &profile_payload, observer)?;
    if !observer.compare_bytes(&expected_profile, profile.identity.canonical_bytes())? {
        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
    }
    #[cfg(test)]
    observer.operation_boundary("C V2 compatibility encode", true);
    Ok(k.into_boxed_slice())
}

fn profile_comparison_bytes(profile: &SemanticParameterUsageProfileV1) -> Result<usize, I1Error> {
    super::canonical_census::parameter_profile_clone_bytes(profile)
        .map_err(|_| I1Error::CanonicalLengthOverflow)
}

/// Stackless view of the SAME left-associated source tuple consumed by
/// I1's split_parameter_tuple_observed. All temporary coordinates are scalars.
fn source_parameter_at(
    module: &MonoCatModule,
    mut object: SemanticObjectId,
    count: usize,
    ordinal: usize,
    observer: &AuthorityObservationV1,
) -> Result<SemanticObjectId, I1Error> {
    if ordinal >= count {
        return Err(I1Error::InvalidSourceApplicationConvention);
    }
    let mut remaining = count;
    while remaining > 1 {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let Some(SemanticObject::Product(fields)) = module.callable_signatures.objects.get(object)
        else {
            return Err(I1Error::InvalidSourceApplicationConvention);
        };
        if fields.len() != 2 {
            return Err(I1Error::InvalidSourceApplicationConvention);
        }
        if ordinal == remaining - 1 {
            return Ok(fields[1]);
        }
        object = fields[0];
        remaining -= 1;
    }
    Ok(object)
}

pub(super) fn mismatch_exists(
    observations: &[MeetMismatchObservationV1],
    field: MeetMismatchFieldV1,
    observer: &AuthorityObservationV1,
) -> Result<bool, I2bCandidateMeetError> {
    let first = observations
        .first()
        .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
    if first.rule == InvocationCompatibilityRule::V1 {
        return Ok(observations
            .iter()
            .any(|value| value.observed_value != first.observed_value));
    }
    let mut differs = false;
    for value in observations {
        differs |= !observer.compare_bytes(
            observation_comparison_value(value, field),
            observation_comparison_value(first, field),
        )?;
    }
    Ok(differs)
}
