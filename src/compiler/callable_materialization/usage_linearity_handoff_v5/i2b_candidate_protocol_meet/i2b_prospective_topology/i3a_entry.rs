//! Encoding/link checks and explicitly custody-preserved historical reports.
use super::*;
use legacy::same;
use records::identity;
use std::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) enum RootChecks {
    Digest,
    ModeAndDigest,
}

pub(super) fn root(
    s: &Scope,
    bytes: &[u8],
    domain: &[u8],
    checks: RootChecks,
    validate: impl FnOnce() -> std::result::Result<(), I1Error>,
) -> Result<()> {
    s.charge(VISIT, 1)?;
    s.charge(
        READ,
        domain
            .len()
            .checked_add(bytes.len())
            .ok_or(Error::Overflow)?,
    )?;
    // The domain is a hash input, not a separately compared byte string.
    // Reserve the fixed fingerprint comparison and, for closed root envelopes,
    // their mode comparison before entering the unchanged validator. A mode
    // rejection may leave the hash/fingerprint allowance unused, not refunded.
    s.charge(
        LOOKUP,
        match checks {
            RootChecks::Digest => 1,
            RootChecks::ModeAndDigest => 2,
        },
    )?;
    validate().map_err(|_| Error::Malformed("retained root domain/digest/mode"))
}
fn expected(
    s: &Scope,
    domain: &'static [u8],
    actual: &[u8],
    emit: impl FnOnce(&mut Owned<u8>) -> Result<()>,
) -> Result<()> {
    let value = identity(s, domain, emit)?;
    s.equal(&value.bytes, actual, "retained root encoding")
}
fn range(s: &Scope, n: usize, limit: usize) -> Result<()> {
    s.charge(LOOKUP, 1)?;
    if n > limit {
        return Err(Error::Malformed("historical readiness default range"));
    }
    Ok(())
}

pub(super) fn check(s: &Scope, c: &PrivateCallableMaterializedV5CandidateV1) -> Result<()> {
    let e = &c.callable_source;
    let core = &e.core;
    let mode = core.identity.mode();
    let schema = selected_p_schema(mode);
    let v = &c.validation;
    let d = &v.frozen_adjuncts;
    let reconstruction = &v.frozen_reconstruction.witness;
    let observer = AuthorityObservationV1::disabled();
    macro_rules! droot {
        ($r:expr,$ty:ident) => {{
            let r = &$r;
            root(
                s,
                r.canonical_bytes(),
                $ty::domain(mode),
                RootChecks::ModeAndDigest,
                || r.validate_for_observed(mode, &observer),
            )?;
        }};
    }
    macro_rules! proot {
        ($r:expr,$ty:ident) => {{
            let r = &$r;
            root(
                s,
                r.canonical_bytes(),
                $ty::domain(mode),
                RootChecks::ModeAndDigest,
                || r.validate_for(mode),
            )?;
        }};
    }
    macro_rules! oldroot {
        ($r:expr,$ty:ident) => {{
            let r = &$r;
            root(
                s,
                r.canonical_bytes(),
                $ty::DOMAIN,
                RootChecks::Digest,
                || r.validate(),
            )?;
        }};
    }
    droot!(core.identity, AssemblyCoreRootV1);
    droot!(core.predecessor.identity, PredecessorBundleRootV1);
    droot!(e.identity, EligibleTopologyRootV1);
    droot!(d.derived_indexes.identity, DerivedIndexesRootV1);
    droot!(reconstruction.identity, ReconstructionWitnessRootV1);
    droot!(v.frozen_v4_correspondence.identity, V4CorrespondenceRootV1);
    proot!(c.exact_witness.identity, ExactSourceWitnessRootV1);
    proot!(
        c.source_behavior_binding.identity,
        SourceBehaviorBindingRootV1
    );
    proot!(v.reconstruction.identity, PrivateI2paReconstructionRootV1);
    oldroot!(
        e.eligibility_profile.identity,
        StableCallableTopologyEligibilityProfileIdentityV1
    );
    oldroot!(
        c.behavior_witness.identity,
        StableCallableBehaviorTopologyWitnessIdentityV1
    );
    oldroot!(
        v.derived_indexes.identity,
        StablePrivateI2paDerivedIndexesIdentityV1
    );
    oldroot!(v.readiness.identity, StablePrivateI2paReadinessIdentityV1);
    oldroot!(
        d.readiness.identity,
        StableCallableTopologyReadinessRecordIdentityV1
    );
    let profile = &e.eligibility_profile;
    s.charge(LOOKUP, 6)?;
    if profile.policy_version != 1
        || profile.blocker_profile_version != schema
        || !profile.block_rule_unavailable
        || !profile.block_no_common
        || !profile.block_unsupported
        || !profile.block_unadmitted_open
    {
        return Err(Error::Malformed("unsupported eligibility profile"));
    }
    expected(
        s,
        StableCallableTopologyEligibilityProfileIdentityV1::DOMAIN,
        profile.identity.canonical_bytes(),
        |out| {
            out.u32(profile.policy_version)?;
            out.u32(profile.blocker_profile_version)?;
            out.append(&[
                profile.block_rule_unavailable as u8,
                profile.block_no_common as u8,
                profile.block_unsupported as u8,
                profile.block_unadmitted_open as u8,
            ])
        },
    )?;
    expected(
        s,
        EligibleTopologyRootV1::domain(mode),
        e.identity.canonical_bytes(),
        |out| {
            out.framed(profile.identity.canonical_bytes())?;
            out.framed(core.identity.canonical_bytes())
        },
    )?;
    s.equal(
        c.exact_witness.source_identity.canonical_bytes(),
        e.identity.canonical_bytes(),
        "exact source link",
    )?;
    same(
        s,
        &c.exact_witness.source_identity.mode(),
        &mode,
        "exact source mode",
    )?;
    expected(
        s,
        ExactSourceWitnessRootV1::domain(mode),
        c.exact_witness.identity.canonical_bytes(),
        |out| {
            out.u32(schema)?;
            out.u32(5)?;
            s.charge(LOOKUP, 2)?;
            let transport = c.exact_witness.source_transport.as_deref();
            let forms = c.exact_witness.generated_forms.as_deref();
            out.u8(match (transport, forms) {
                (None, None) => 1,
                (Some(_), None) => 2,
                (None, Some(_)) => 3,
                (Some(_), Some(_)) => 4,
            })?;
            out.framed(e.identity.canonical_bytes())?;
            if let Some(transport) = transport {
                out.framed(transport)?;
            }
            if let Some(forms) = forms {
                out.framed(forms)?;
            }
            Ok(())
        },
    )?;
    let binding = &c.source_behavior_binding;
    same(
        s,
        &binding.exact_source.mode(),
        &mode,
        "binding source mode",
    )?;
    s.equal(
        binding.exact_source.canonical_bytes(),
        c.exact_witness.identity.canonical_bytes(),
        "binding exact",
    )?;
    s.equal(
        binding.behavior.canonical_bytes(),
        c.behavior_witness.identity.canonical_bytes(),
        "binding behavior",
    )?;
    expected(
        s,
        SourceBehaviorBindingRootV1::domain(mode),
        binding.identity.canonical_bytes(),
        |out| {
            out.u32(schema)?;
            out.framed(c.exact_witness.identity.canonical_bytes())?;
            out.framed(c.behavior_witness.identity.canonical_bytes())
        },
    )?;

    // D indexes: full typed encoding and strict keys/values. Their full-core
    // semantic derivation crossed D's checked result boundary, not this check.
    for pair in d.derived_indexes.entries.windows(2) {
        let order = s.scalar_cmp(&pair[0].kind, &pair[1].kind)?;
        if order == Ordering::Greater
            || (order == Ordering::Equal
                && s.compare(&pair[0].key, &pair[1].key)? != Ordering::Less)
        {
            return Err(Error::Malformed("D index ordering"));
        }
    }
    let encoded = identity(s, DerivedIndexesRootV1::domain(mode), |out| {
        out.u8(schema as u8)?;
        out.len_field(d.derived_indexes.entries.len())?;
        for entry in d.derived_indexes.entries.iter() {
            s.charge(VISIT, 1)?;
            out.u8(entry.kind)?;
            out.framed(&entry.key)?;
            out.len_field(entry.values.len())?;
            for pair in entry.values.windows(2) {
                if s.compare(&pair[0], &pair[1])? != Ordering::Less {
                    return Err(Error::Malformed("D index values"));
                }
            }
            for value in entry.values.iter() {
                s.charge(VISIT, 1)?;
                out.framed(value)?;
            }
        }
        Ok(())
    })?;
    s.equal(
        &encoded.bytes,
        d.derived_indexes.identity.canonical_bytes(),
        "D index root",
    )?;
    s.equal(
        &encoded.bytes[encoded.domain.len()..],
        &d.derived_indexes.canonical_bytes,
        "D index payload",
    )?;
    drop(encoded);

    let counters = d.readiness.counters;
    let limits = I2bDTopologyLimits::default();
    let fields = [
        (counters.records, limits.records),
        (counters.path_components, limits.path_components),
        (counters.graph_edges, limits.graph_edges),
        (counters.scc_vertices, limits.scc_vertices),
        (counters.scc_edges, limits.scc_edges),
        (counters.canonical_bytes, limits.canonical_bytes),
        (counters.aggregate_work, limits.aggregate_work),
        (counters.reconstruction_work, limits.reconstruction_work),
        (counters.v4_comparison_work, limits.v4_comparison_work),
        (counters.total_records_minted, limits.records),
        (
            counters.peak_live_authority_records,
            limits.peak_live_authority_records,
        ),
    ];
    let encoded = identity(
        s,
        StableCallableTopologyReadinessRecordIdentityV1::DOMAIN,
        |out| {
            out.u8(1)?;
            for &(value, limit) in &fields {
                s.charge(VISIT, 1)?;
                range(s, value, limit)?;
                out.len_field(value)?;
            }
            for family in I2B_D_RESOURCE_FAMILIES {
                s.charge(VISIT, 1)?;
                let value = counters.family_work.get(family);
                range(s, value, limits.family_work.get(family))?;
                out.len_field(value)?;
            }
            Ok(())
        },
    )?;
    s.equal(
        &encoded.bytes,
        d.readiness.identity.canonical_bytes(),
        "D readiness root",
    )?;
    s.equal(
        &encoded.bytes[encoded.domain.len()..],
        &d.readiness.canonical_bytes,
        "D readiness payload",
    )?;
    drop(encoded);
    same(
        s,
        &v.frozen_reconstruction.work,
        &reconstruction.work,
        "D outer work versus bound witness work",
    )?;
    range(s, reconstruction.work, limits.reconstruction_work)?;
    range(
        s,
        v.frozen_v4_correspondence.comparison_work,
        limits.v4_comparison_work,
    )?;
    if !reconstruction.blocker_identities.is_empty() {
        return Err(Error::Malformed("Eligible retained blockers"));
    }
    let links = [
        (
            reconstruction.predecessor.canonical_bytes(),
            core.predecessor.identity.canonical_bytes(),
        ),
        (
            reconstruction.core.canonical_bytes(),
            core.identity.canonical_bytes(),
        ),
        (
            reconstruction.derived_indexes.canonical_bytes(),
            d.derived_indexes.identity.canonical_bytes(),
        ),
        (
            reconstruction.graph.canonical_bytes(),
            core.graph_identity.canonical_bytes(),
        ),
        (
            reconstruction.scc.canonical_bytes(),
            core.scc_authority.identity.canonical_bytes(),
        ),
    ];
    for (a, b) in links {
        s.equal(a, b, "D reconstruction link")?;
    }
    for actual in [
        reconstruction.predecessor.mode(),
        reconstruction.core.mode(),
        reconstruction.derived_indexes.mode(),
    ] {
        same(s, &actual, &mode, "D reconstruction linked mode")?;
    }
    let encoded = identity(s, ReconstructionWitnessRootV1::domain(mode), |out| {
        out.u8(schema as u8)?;
        for (_, b) in links {
            out.framed(b)?;
        }
        out.len_field(reconstruction.family_payloads.len())?;
        for payload in reconstruction.family_payloads.iter() {
            s.charge(VISIT, 1)?;
            out.framed(payload)?;
        }
        out.len_field(0)?;
        out.len_field(reconstruction.work)
    })?;
    s.equal(
        &encoded.bytes,
        reconstruction.identity.canonical_bytes(),
        "D reconstruction root",
    )?;
    s.equal(
        &encoded.bytes[encoded.domain.len()..],
        &reconstruction.canonical_bytes,
        "D reconstruction payload",
    )?;
    drop(encoded);

    let r = &v.reconstruction;
    for actual in [
        r.source.mode(),
        r.exact.mode(),
        r.binding.mode(),
        r.frozen_reconstruction.mode(),
        r.frozen_v4.mode(),
    ] {
        same(s, &actual, &mode, "P reconstruction linked mode")?;
    }
    let links = [
        (r.source.canonical_bytes(), e.identity.canonical_bytes()),
        (
            r.exact.canonical_bytes(),
            c.exact_witness.identity.canonical_bytes(),
        ),
        (
            r.behavior.canonical_bytes(),
            c.behavior_witness.identity.canonical_bytes(),
        ),
        (
            r.binding.canonical_bytes(),
            binding.identity.canonical_bytes(),
        ),
        (
            r.indexes.canonical_bytes(),
            v.derived_indexes.identity.canonical_bytes(),
        ),
        (
            r.frozen_reconstruction.canonical_bytes(),
            reconstruction.identity.canonical_bytes(),
        ),
        (
            r.frozen_v4.canonical_bytes(),
            v.frozen_v4_correspondence.identity.canonical_bytes(),
        ),
    ];
    for (a, b) in links {
        s.equal(a, b, "P reconstruction link")?;
    }
    expected(
        s,
        PrivateI2paReconstructionRootV1::domain(mode),
        r.identity.canonical_bytes(),
        |out| {
            out.u32(schema)?;
            for (_, b) in links {
                out.framed(b)?;
            }
            Ok(())
        },
    )?;
    let p = I2paLimitsV1::default();
    let ranges = [
        p.source_records,
        p.source_canonical_bytes,
        p.owners,
        p.occurrences,
        p.concrete_relations,
        p.open_dependencies,
        p.iterations,
        p.path_components,
        p.scc_records,
        p.scc_references,
        p.derived_index_entries,
        p.canonical_output_bytes,
        p.canonical_ordering_work,
        p.reconstruction_work,
        p.aggregate_work,
        p.peak_live_authority_records,
    ];
    expected(
        s,
        StablePrivateI2paReadinessIdentityV1::DOMAIN,
        v.readiness.identity.canonical_bytes(),
        |out| {
            out.u32(1)?;
            for (value, limit) in v.readiness.counters.values().into_iter().zip(ranges) {
                s.charge(VISIT, 1)?;
                range(s, value, limit)?;
                out.len_field(value)?;
            }
            Ok(())
        },
    )
}

fn index_row(
    s: &Scope,
    out: &mut Owned<u8>,
    actual: &[I2paDerivedIndexEntryV1],
    cursor: &mut usize,
    section: u8,
    key: &[u8],
    values: &[&[u8]],
) -> Result<()> {
    s.charge(VISIT, 1)?;
    let a = actual
        .get(*cursor)
        .ok_or(Error::Malformed("missing P index"))?;
    *cursor = cursor.checked_add(1).ok_or(Error::Overflow)?;
    same(s, &section, &a.section, "P index section")?;
    s.equal(key, &a.key, "P index key")?;
    same(s, &values.len(), &a.values.len(), "P index values")?;
    out.framed(key)?;
    out.len_field(values.len())?;
    for (expected, actual) in values.iter().zip(a.values.iter()) {
        s.charge(VISIT, 1)?;
        s.equal(expected, actual, "P index value")?;
        out.framed(expected)?;
    }
    Ok(())
}
pub(super) fn indexes(
    s: &Scope,
    c: &PrivateCallableMaterializedV5CandidateV1,
    v: &view::View<'_>,
    b: &view::Bound,
    old: &legacy::Checked,
) -> Result<()> {
    let actual = &c.validation.derived_indexes;
    let mut by_owner = Owned::with_capacity(s, v.owners.len())?;
    for _ in v.owners.iter() {
        by_owner.push(Owned::new(s))?;
    }
    for (o, &owner) in v.occurrences.iter().zip(b.occurrence_owners.iter()) {
        s.charge(VISIT, 1)?;
        by_owner[owner].push(o.id)?;
    }
    let mut cursor = 0;
    let encoded = identity(
        s,
        StablePrivateI2paDerivedIndexesIdentityV1::DOMAIN,
        |out| {
            out.u32(1)?;
            for tag in 1..=7 {
                let mut keys = Owned::new(s);
                match tag {
                    1 => {
                        for &x in v.owners.iter() {
                            keys.push(x)?;
                        }
                    }
                    2 => {
                        for x in v.occurrences.iter() {
                            keys.push(x.id)?;
                        }
                    }
                    3 => {
                        for x in v.direct.iter() {
                            keys.push(x.id)?;
                        }
                    }
                    4 => {
                        for x in v.candidates.iter() {
                            keys.push(x.id)?;
                        }
                    }
                    5 => {
                        for x in v.open.iter() {
                            keys.push(x.id)?;
                        }
                    }
                    6 => {
                        for x in v.iterations.iter() {
                            keys.push(x.id)?;
                        }
                    }
                    7 => {
                        for x in old.scc.iter() {
                            keys.push(&*x.bytes)?;
                        }
                    }
                    _ => unreachable!(),
                }
                out.u8(tag)?;
                out.len_field(keys.len())?;
                for (ordinal, &key) in keys.iter().enumerate() {
                    let ordinal = u32::try_from(ordinal)
                        .map_err(|_| Error::Overflow)?
                        .to_le_bytes();
                    index_row(s, out, &actual.entries, &mut cursor, tag, key, &[&ordinal])?;
                }
            }
            out.u8(8)?;
            out.len_field(v.owners.len())?;
            for (owner, &key) in v.owners.iter().enumerate() {
                s.charge(LOOKUP, 1)?;
                index_row(
                    s,
                    out,
                    &actual.entries,
                    &mut cursor,
                    8,
                    key,
                    &[&old.scc[old.owner_scc[owner]].bytes],
                )?;
            }
            out.u8(9)?;
            out.len_field(v.owners.len())?;
            for (owner, &key) in v.owners.iter().enumerate() {
                index_row(
                    s,
                    out,
                    &actual.entries,
                    &mut cursor,
                    9,
                    key,
                    &by_owner[owner],
                )?;
            }
            Ok(())
        },
    )?;
    same(s, &cursor, &actual.entries.len(), "extra P index")?;
    s.equal(
        &encoded.bytes,
        actual.identity.canonical_bytes(),
        "P independently derived index root",
    )
}
