//! Added EntryV1 witness costs; Baseline retains its existing accounting.
use super::*;
#[cfg(test)]
#[path = "i2p_initializer_accounting_tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct EntryRootCostV1 {
    pub(super) source: usize,
    pub(super) output: usize,
    pub(super) reconstruction: usize,
}

pub(super) fn entry_root_charge(
    meter: &mut I2paMeterV1,
    resource: I2paMeteredResourceV1,
    amount: usize,
) -> Result<(), I2paErrorV1> {
    let previous = match resource {
        I2paMeteredResourceV1::SourceCanonicalBytes => meter.entry_root_cost.source,
        I2paMeteredResourceV1::CanonicalOutputBytes => meter.entry_root_cost.output,
        I2paMeteredResourceV1::ReconstructionWork => meter.entry_root_cost.reconstruction,
        _ => return Err(I2paErrorV1::ReadinessMismatch),
    };
    let next = previous
        .checked_add(amount)
        .ok_or(I2paErrorV1::ResourceCounterOverflow("EntryV1 root cost"))?;
    meter.charge(resource, amount)?;
    match resource {
        I2paMeteredResourceV1::SourceCanonicalBytes => meter.entry_root_cost.source = next,
        I2paMeteredResourceV1::CanonicalOutputBytes => meter.entry_root_cost.output = next,
        I2paMeteredResourceV1::ReconstructionWork => meter.entry_root_cost.reconstruction = next,
        _ => unreachable!(),
    }
    Ok(())
}

pub(super) fn entry_root_validate_precharge(
    expected: EntryDerivationModeV1,
    actual: EntryDerivationModeV1,
    domain: &[u8],
    canonical: &[u8],
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if expected == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::ReconstructionWork, 1)?;
        if actual != expected {
            return Err(I1Error::EntryDerivationModeMismatch.into());
        }
        entry_root_charge(
            meter,
            I2paMeteredResourceV1::SourceCanonicalBytes,
            checked_sum("EntryV1 root validation", [domain.len(), canonical.len()])?,
        )?;
    }
    Ok(())
}

pub(super) fn entry_root_read(
    mode: EntryDerivationModeV1,
    bytes: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if mode == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::SourceCanonicalBytes, bytes)?;
    }
    Ok(())
}

pub(super) fn entry_root_copy(
    mode: EntryDerivationModeV1,
    bytes: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if mode == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::SourceCanonicalBytes, bytes)?;
        entry_root_charge(meter, I2paMeteredResourceV1::CanonicalOutputBytes, bytes)?;
    }
    Ok(())
}

pub(super) fn entry_root_work(
    mode: EntryDerivationModeV1,
    work: usize,
    meter: &mut I2paMeterV1,
) -> Result<(), I2paErrorV1> {
    if mode == EntryDerivationModeV1::EntryV1 {
        entry_root_charge(meter, I2paMeteredResourceV1::ReconstructionWork, work)?;
    }
    Ok(())
}

/// Only the new P roots use this scoped meter. The session's stored observer
/// is disabled; it remains the SAME collision-index-owning P session. Temporary
/// remints charge reconstruction work, retained roots split reads and writes.
/// `first_operation_covered` names the existing caller's one-unit mint charge.
pub(super) fn entry_root_mint(
    session: &mut I1Session,
    domain: &'static [u8],
    payload: Vec<u8>,
    meter: &mut I2paMeterV1,
    temporary: bool,
    first_operation_covered: bool,
) -> Result<StableCanonicalIdentityV1, I2paErrorV1> {
    session.mint_with_meter(
        domain,
        payload,
        entry_root_mint_callback(meter, temporary, first_operation_covered),
    )
}

pub(super) fn entry_root_mint_callback(
    meter: &mut I2paMeterV1,
    temporary: bool,
    first_operation_covered: bool,
) -> impl FnMut(AuthorityWorkV1, usize) -> Result<(), I2paErrorV1> + '_ {
    let mut first_operation = true;
    move |kind, amount| {
        if kind == AuthorityWorkV1::Operation && first_operation {
            first_operation = false;
            if first_operation_covered {
                return Ok(());
            }
        }
        let resource = if temporary {
            I2paMeteredResourceV1::ReconstructionWork
        } else {
            match kind {
                AuthorityWorkV1::CanonicalByteRead => I2paMeteredResourceV1::SourceCanonicalBytes,
                AuthorityWorkV1::CanonicalByteWrite => I2paMeteredResourceV1::CanonicalOutputBytes,
                AuthorityWorkV1::Operation => I2paMeteredResourceV1::ReconstructionWork,
                _ => return Err(I2paErrorV1::ReadinessMismatch),
            }
        };
        entry_root_charge(meter, resource, amount)
    }
}

/// Independent successful-return census, reconstructed from the owning fields.
/// No measured counter, forward cost helper, stored formula or mint count is
/// used. Each P session's new roots have distinct fixed domains;
/// a digest collision between unequal roots rejects before this census.
pub(super) fn independently_count_entry_root_cost(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
    frozen: &IndependentReconstructionReportV1,
    v4: &V4CorrespondenceReportV1,
) -> Result<EntryRootCostV1, I2paErrorV1> {
    let mode = eligible.core.identity.mode();
    if mode == EntryDerivationModeV1::Baseline {
        return Ok(EntryRootCostV1::default());
    }
    let e = eligible.identity.canonical_bytes().len();
    let x = exact.identity.canonical_bytes().len();
    let b = binding.identity.canonical_bytes().len();
    let r = reconstruction.identity.canonical_bytes().len();
    let f = frozen.witness.identity.canonical_bytes().len();
    let v = v4.identity.canonical_bytes().len();
    let de = EligibleTopologyRootV1::domain(mode).len();
    let dx = ExactSourceWitnessRootV1::domain(mode).len();
    let db = SourceBehaviorBindingRootV1::domain(mode).len();
    let dr = PrivateI2paReconstructionRootV1::domain(mode).len();
    let df = ReconstructionWitnessRootV1::domain(mode).len();
    let dv = V4CorrespondenceRootV1::domain(mode).len();
    let sum =
        |values: &[usize]| checked_sum("EntryV1 independent root census", values.iter().copied());
    let copies = sum(&[e, e, x, x, b, f, v])?;
    let validations = sum(&[
        de, e, de, e, de, e, dx, x, dx, x, dx, x, db, b, db, b, dr, r, df, f, df, f, dv, v, dv, v,
    ])?;
    let retained_mint_reads = sum(&[dx, x, db, b, dr, r])?;
    let retained_mint_writes = sum(&[x, x, b, b, r, r])?;
    let profile = eligible
        .eligibility_profile
        .identity
        .canonical_bytes()
        .len();
    let core = eligible.core.identity.canonical_bytes().len();
    // Temporary E payload writes, source-field reads, two mint operations,
    // domain+identity hash reads, final/index writes, and two Eq traversals.
    let eligible_remint = sum(&[8, profile, 8, core, profile, core, 3, de, e, e, e, e, e])?;
    // Independent X/B/R encoders and their first mint operation are already
    // counted by the existing P reconstruction contract.
    let expected_mints = sum(&[dx, x, x, x, 1, db, b, b, b, 1, dr, r, r, r, 1])?;
    let structural_comparisons = sum(&[e, e, e, x, x, x, x, b, b, f, v, r])?;
    Ok(EntryRootCostV1 {
        source: sum(&[validations, copies, copies, retained_mint_reads])?,
        output: sum(&[copies, retained_mint_writes])?,
        reconstruction: sum(&[
            13,
            3,
            6,
            eligible_remint,
            expected_mints,
            structural_comparisons,
        ])?,
    })
}
