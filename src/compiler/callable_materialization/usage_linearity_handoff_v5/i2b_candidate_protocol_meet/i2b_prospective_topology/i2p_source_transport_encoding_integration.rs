//! Precharged independent byte/order reconciliation at the P reconstruction boundary.
//! The canonical record reservation includes this sequential census scope.

use super::source_transport_encoding_account::{CensusWork, EncodingAccountError, EncodingCost};
use super::*;

/// Work of the NEW independent operand census/evaluator. These observations
/// never enter source_transport_cost, which belongs to the two original runs.
pub(super) fn transport_encoding_census_charge(
    meter: &mut I2paMeterV1,
    work: CensusWork,
    amount: usize,
) -> Result<(), I2paErrorV1> {
    let mut next = meter.source_transport_encoding_census_cost;
    let (resource, slot) = match work {
        CensusWork::RecordVisit | CensusWork::RecordReservation => (
            I2paMeteredResourceV1::SourceRecords,
            &mut next.source_records,
        ),
        CensusWork::CanonicalByteRead => (
            I2paMeteredResourceV1::SourceCanonicalBytes,
            &mut next.source_bytes,
        ),
        CensusWork::Operation | CensusWork::PathMember => (
            I2paMeteredResourceV1::ReconstructionWork,
            &mut next.reconstruction_work,
        ),
    };
    *slot = slot
        .checked_add(amount)
        .ok_or(I2paErrorV1::ResourceCounterOverflow("EI80 encoding census"))?;
    if matches!(work, CensusWork::RecordReservation) {
        next.reserved_records = next.reserved_records.checked_add(amount).ok_or(
            I2paErrorV1::ResourceCounterOverflow("EI80 encoding census reservation"),
        )?;
    }
    // P's Independent phase precharge includes max(checker, projector, census)
    // at boundary 8. Scratch work reservations are not relabeled as exact peak.
    meter.charge(resource, amount)?;
    meter.source_transport_encoding_census_cost = next;
    Ok(())
}

pub(super) fn independently_count_transport_encoding_for_x(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    fresh_independent_projection: Option<&[u8]>,
    meter: &mut I2paMeterV1,
) -> Result<(EncodingCost, usize), I2paErrorV1> {
    require_source_transport_independent_peak(meter)?;
    let shadow = &eligible.core.predecessor.shadow;
    let mut observation_failure = None;
    let result = {
        let mut observe = |work, amount| {
            transport_encoding_census_charge(meter, work, amount).map_err(|error| {
                if observation_failure.is_none() {
                    observation_failure = Some(error);
                }
            })
        };
        match source_transport_encoding_account::independently_count_encoding(
            module,
            &shadow.owners,
            &shadow.relations.constructions,
            fresh_independent_projection,
            &mut observe,
        ) {
            Ok(per_call) => {
                source_transport_encoding_account::two_projection_calls(per_call, &mut observe)
            }
            Err(error) => Err(error),
        }
    };
    if let Some(error) = observation_failure {
        return Err(error);
    }
    result.map_err(|error| match error {
        EncodingAccountError::Overflow => {
            I2paErrorV1::ResourceCounterOverflow("EI80 independent encoding formula")
        }
        _ => I2paErrorV1::ExactWitnessMismatch,
    })
}

pub(super) fn validate_transport_encoding_observations(
    expected: (EncodingCost, usize),
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    // Four scalar comparisons also belong to the new evaluator's own account.
    transport_encoding_census_charge(meter, CensusWork::Operation, 4)?;
    let (encoding, comparison) = expected;
    if meter.source_transport_cost.source_bytes != encoding.source_bytes
        || meter.source_transport_cost.output_bytes != encoding.output_bytes
        || meter.source_transport_cost.ordering_work != encoding.ordering_work
        || meter.source_transport_cost.comparison_work != comparison
    {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(())
}
