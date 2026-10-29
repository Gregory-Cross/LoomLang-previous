//! SOURCE: Complete fixed P-A census, canonical encoding and comparison; no import authority.
use super::{
    CensusProvenance as Origin, CensusRow, CensusSummary, CorpusLocator, FieldObservation as Seen,
    GapReason as Gap, PaCensus, PaError, PresentValue as Value, RetainedDeclarationKind as Kind,
    RetainedPaCorpus, SidecarObservation,
};
use crate::g3::{self, census as gc, source};
use master_graph_types::composition::meter::{
    Account, Debit, EVENT_REGISTRY_ID, Event, ExternalBound,
};
use std::{cmp::Ordering, mem::size_of};

const HEADER: usize = 416;
const ROW_BYTES: usize = super::format::CENSUS_ROW_WORDS * 8;
// Logical fixed workspace includes both comparison keys, swap and conversion rows,
// source/census descriptors, summary and codec cursors. Native stack qualification is separate.
const WORK: u64 = (2 * size_of::<[u64; 10]>()
    + 4 * size_of::<CensusRow>()
    + size_of::<source::CheckedSource<'static>>()
    + size_of::<gc::Census>()
    + 2 * size_of::<PaCensus>()
    + size_of::<CensusSummary>()
    + size_of::<[u64; 40]>()
    + 4 * size_of::<usize>()) as u64;

impl Gap {
    pub const fn from_export(g: crate::normalized::ExportGap) -> Self {
        use crate::normalized::ExportGap as E;
        match g {
            E::PackageNotExported => Self::PackageNotExported,
            E::ModuleNotExported => Self::ModuleNotExported,
            E::SourceContentNotExported => Self::SourceContentNotExported,
            E::EnvironmentFingerprintUndecided => Self::EnvironmentFingerprintUndecided,
            E::AttributesNotExported => Self::AttributesNotExported,
            E::InstanceMetadataNotExported => Self::InstanceMetadataNotExported,
            E::ReducibilityStatusNotExported => Self::ReducibilityStatusNotExported,
            E::ExecutionQualifiersNotExported => Self::ExecutionQualifiersNotExported,
            E::StructureAndClassInfoNotExported => Self::StructureAndClassInfoNotExported,
            E::FingerprintContractUndecided => Self::FingerprintContractUndecided,
            E::TelescopePolicyUndecided => Self::TelescopePolicyUndecided,
        }
    }
    pub const fn from_profile(g: gc::Gap) -> Self {
        match g {
            gc::Gap::PackageNotExported => Self::PackageNotExported,
            gc::Gap::ModuleNotExported => Self::ModuleNotExported,
            gc::Gap::SourceContentNotExported => Self::SourceContentNotExported,
            gc::Gap::EnvironmentFingerprintUndecided => Self::EnvironmentFingerprintUndecided,
            gc::Gap::AttributesNotExported => Self::AttributesNotExported,
            gc::Gap::InstanceMetadataNotExported => Self::InstanceMetadataNotExported,
            gc::Gap::ReducibilityStatusNotExported => Self::ReducibilityStatusNotExported,
            gc::Gap::ExecutionQualifiersNotExported => Self::ExecutionQualifiersNotExported,
            gc::Gap::StructureAndClassInfoNotExported => Self::StructureAndClassInfoNotExported,
            gc::Gap::FingerprintContractUndecided => Self::FingerprintContractUndecided,
            gc::Gap::TelescopePolicyUndecided => Self::TelescopePolicyUndecided,
        }
    }
    pub const fn code(self) -> u64 {
        match self {
            Self::PackageNotExported => 1,
            Self::ModuleNotExported => 2,
            Self::SourceContentNotExported => 3,
            Self::EnvironmentFingerprintUndecided => 4,
            Self::AttributesNotExported => 5,
            Self::InstanceMetadataNotExported => 6,
            Self::ReducibilityStatusNotExported => 7,
            Self::ExecutionQualifiersNotExported => 8,
            Self::StructureAndClassInfoNotExported => 9,
            Self::FingerprintContractUndecided => 10,
            Self::TelescopePolicyUndecided => 11,
        }
    }
}
fn canonical_gap_name(g: Gap) -> &'static str {
    match g {
        Gap::PackageNotExported => "PackageNotExported",
        Gap::ModuleNotExported => "ModuleNotExported",
        Gap::SourceContentNotExported => "SourceContentNotExported",
        Gap::EnvironmentFingerprintUndecided => "EnvironmentFingerprintUndecided",
        Gap::AttributesNotExported => "AttributesNotExported",
        Gap::InstanceMetadataNotExported => "InstanceMetadataNotExported",
        Gap::ReducibilityStatusNotExported => "ReducibilityStatusNotExported",
        Gap::ExecutionQualifiersNotExported => "ExecutionQualifiersNotExported",
        Gap::StructureAndClassInfoNotExported => "StructureAndClassInfoNotExported",
        Gap::FingerprintContractUndecided => "FingerprintContractUndecided",
        Gap::TelescopePolicyUndecided => "TelescopePolicyUndecided",
    }
}
pub fn gap_name(row: &CensusRow) -> Option<&'static str> {
    match row.observation {
        Seen::Absent(g) => Some(canonical_gap_name(g)),
        _ => None,
    }
}
/// Schema fact only: lack of a value on these record variants is not a missing theorem proof.
pub const fn body_observation(kind: Kind) -> Seen {
    match kind {
        Kind::Definition | Kind::Theorem | Kind::Opaque => Seen::PresentUnadmitted,
        Kind::Axiom | Kind::Quotient | Kind::Inductive | Kind::Constructor | Kind::Recursor => {
            Seen::NotApplicable
        }
    }
}
fn disposition(d: gc::Disposition) -> u64 {
    match d {
        gc::Disposition::DirectSort => 0,
        gc::Disposition::DirectOperation => 1,
        gc::Disposition::DirectLaw => 2,
        gc::Disposition::CheckedProjectionToSlot => 3,
        gc::Disposition::CheckedHelperPathToSlot => 4,
        gc::Disposition::RepresentationOnlyForThisView => 5,
        gc::Disposition::RetainedUnsupported => 6,
        gc::Disposition::Rejected => 7,
    }
}
fn words(r: &CensusRow) -> [u64; 10] {
    use gc::{ArtifactField as A, Category as C, DeclarationField as D, RowKey as K};
    let mut w = [0; 10];
    w[0] = match r.provenance {
        Origin::Capture => 0,
        Origin::Sidecar => 1,
    };
    match r.key {
        K::Declaration { category, name } => {
            w[1] = 0;
            w[2] = match category {
                C::Class => 0,
                C::Projection => 1,
                C::Helper => 2,
                C::Constructor => 3,
                C::Recursor => 4,
                C::Dependency => 5,
                C::ArchiveSurplus => 6,
            };
            w[3] = u64::from(name);
        }
        K::Field { owner, index } => {
            w[1] = 1;
            w[2] = u64::from(owner);
            w[3] = u64::from(index);
        }
        K::Artifact(f) => {
            w[1] = 2;
            w[2] = match f {
                A::PackageName => 0,
                A::PackageVersion => 1,
                A::ModuleName => 2,
                A::SourceContentHash => 3,
                A::EnvironmentFingerprint => 4,
            };
        }
        K::DeclarationMetadata { name, field } => {
            w[1] = 3;
            w[2] = u64::from(name);
            w[3] = match field {
                D::Binders => 0,
                D::Attributes => 1,
                D::InstanceMetadata => 2,
                D::NormalizedFingerprint => 3,
                D::Transparency => 4,
                D::ExecutionStatus => 5,
            };
        }
        K::ExportHeader => w[1] = 4,
        K::Role {
            expression,
            binder_type,
            marker,
        } => {
            w[1] = 5;
            w[2] = u64::from(expression);
            w[3] = u64::from(binder_type);
            w[4] = marker.map_or(u64::MAX, |p| u64::from(p.0));
            w[5] = marker.map_or(u64::MAX, |p| u64::from(p.1));
        }
    }
    w[6] = disposition(r.disposition);
    match r.observation {
        Seen::Absent(g) => {
            w[7] = 0;
            w[8] = g.code();
        }
        Seen::NotApplicable => w[7] = 1,
        Seen::PresentUnadmitted => w[7] = 2,
        Seen::Present(v) => {
            w[7] = 3;
            match v {
                Value::Declared => w[8] = 0,
                Value::Header => w[8] = 1,
                Value::Empty => w[8] = 2,
                Value::Bool(b) => {
                    w[8] = 3;
                    w[9] = u64::from(b);
                }
                Value::Fact(f) => {
                    w[8] = 4;
                    w[9] = match f {
                        gc::Fact::OutParam => 0,
                        gc::Fact::SemiOutParam => 1,
                        gc::Fact::Unsafe => 2,
                        gc::Fact::Partial => 3,
                        gc::Fact::Opaque => 4,
                    };
                }
            }
        }
    };
    w
}
fn add(a: u64, b: u64) -> Result<u64, PaError> {
    a.checked_add(b).ok_or(PaError::Overflow)
}
fn mul(a: u64, b: u64) -> Result<u64, PaError> {
    a.checked_mul(b).ok_or(PaError::Overflow)
}
fn row_read(a: &mut Account, n: u64) -> Result<(), PaError> {
    a.charge(
        Event::PaCensusRead,
        Debit {
            work: n,
            read: mul(n, size_of::<CensusRow>() as u64)?,
            ..Debit::NONE
        },
    )?;
    Ok(())
}
fn compare(a: &mut Account, x: &CensusRow, y: &CensusRow) -> Result<Ordering, PaError> {
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: 1,
            read: 2 * size_of::<CensusRow>() as u64,
            compare: 2 * ROW_BYTES as u64,
            output: 4 * ROW_BYTES as u64,
            ..Debit::NONE
        },
    )?;
    Ok(words(x).cmp(&words(y)))
}
// SOURCE: GNU 1.96.1 slice::swap -> ptr::swap copies x to scratch, y to x,
// then scratch to y: three complete row reads and three writes, prepaid together.
fn swap(rows: &mut [CensusRow], i: usize, j: usize, a: &mut Account) -> Result<(), PaError> {
    a.charge(
        Event::PaCensusWrite,
        Debit {
            work: 1,
            read: 3 * size_of::<CensusRow>() as u64,
            output: 3 * size_of::<CensusRow>() as u64,
            ..Debit::NONE
        },
    )?;
    rows.swap(i, j);
    Ok(())
}
fn sift(
    rows: &mut [CensusRow],
    mut root: usize,
    end: usize,
    a: &mut Account,
) -> Result<(), PaError> {
    while let Some(left) = root
        .checked_mul(2)
        .and_then(|x| x.checked_add(1))
        .filter(|x| *x < end)
    {
        let mut child = left;
        if left + 1 < end && compare(a, &rows[left], &rows[left + 1])? == Ordering::Less {
            child = left + 1;
        }
        if compare(a, &rows[root], &rows[child])? != Ordering::Less {
            break;
        }
        swap(rows, root, child, a)?;
        root = child;
    }
    Ok(())
}
fn sort(rows: &mut [CensusRow], a: &mut Account) -> Result<(), PaError> {
    let n = rows.len();
    for root in (0..n / 2).rev() {
        sift(rows, root, n, a)?;
    }
    for end in (1..n).rev() {
        swap(rows, 0, end, a)?;
        sift(rows, 0, end, a)?;
    }
    Ok(())
}
fn convert(r: &gc::Row) -> CensusRow {
    CensusRow {
        key: r.key,
        disposition: r.disposition,
        provenance: Origin::Capture,
        observation: match r.observation {
            gc::Observation::Declared if r.disposition == gc::Disposition::RetainedUnsupported => {
                Seen::PresentUnadmitted
            }
            gc::Observation::Declared => Seen::Present(Value::Declared),
            gc::Observation::Absent(g) => Seen::Absent(Gap::from_profile(g)),
            gc::Observation::Present(f) => Seen::Present(Value::Fact(f)),
            gc::Observation::ExportHeader => Seen::Present(Value::Header),
        },
    }
}
impl PaCensus {
    pub fn rows(&self) -> &[CensusRow] {
        &self.rows
    }
    pub fn footprint(&self) -> u64 {
        self.grants[0] + self.grants[1]
    }
    pub fn encoded_len(&self) -> Result<usize, PaError> {
        HEADER
            .checked_add(
                self.rows
                    .len()
                    .checked_mul(ROW_BYTES)
                    .ok_or(PaError::Overflow)?,
            )
            .ok_or(PaError::Overflow)
    }
    pub fn release(self, a: &mut Account) {
        let x = self.grants[0];
        let y = self.grants[1];
        drop(self);
        a.release(x);
        a.release(y);
    }
}
/// Whole fixed G3 profile; sidecars remain separately identified caller observations.
/// Every retained/source/census owner must use the same caller aggregate account.
pub fn collect_census(
    retained: &RetainedPaCorpus,
    sidecars: &[SidecarObservation],
    sidecar_provenance: Option<[u8; 32]>,
    a: &mut Account,
) -> Result<PaCensus, PaError> {
    a.charge_external(
        Event::PaCensusWrite,
        Debit {
            work: 1,
            read: size_of::<super::PaLimits>() as u64,
            ..Debit::NONE
        },
        &[(
            ExternalBound::PaCensusRows,
            add(6801, sidecars.len() as u64)?,
            retained.limits().census_rows,
        )],
    )?;
    let borrowed = add(
        WORK,
        mul(
            sidecars.len() as u64,
            size_of::<SidecarObservation>() as u64,
        )?,
    )?;
    a.reserve(Event::PaSessionBorrow, borrowed)?;
    let result = (|| {
        a.charge(
            Event::PaCensusRead,
            Debit {
                work: 1,
                read: (size_of::<Option<[u8; 32]>>()
                    + size_of::<super::PaLimits>()
                    + size_of::<g3::G3Limits>()) as u64,
                ..Debit::NONE
            },
        )?;
        if !sidecars.is_empty() && sidecar_provenance.is_none() {
            return Err(PaError::Context);
        }
        let s = source::admit(retained.raw_bytes(), retained.g3_limits(), a)?;
        let derived = gc::derive(&s, retained.g3_limits(), a);
        let g = match derived {
            Ok(x) => x,
            Err(e) => {
                s.release(a);
                return Err(e.into());
            }
        };
        let built = (|| {
            let count = g
                .rows()
                .len()
                .checked_add(sidecars.len())
                .ok_or(PaError::Overflow)?;
            let bytes = mul(count as u64, size_of::<CensusRow>() as u64)?;
            let descriptor = size_of::<PaCensus>() as u64;
            a.reserve(Event::PaCensusWrite, descriptor)?;
            let allocated = (|| {
                a.reserve(Event::PaCensusWrite, bytes)?;
                let filled = (|| {
                    a.charge(
                        Event::PaCensusWrite,
                        Debit {
                            work: 1,
                            output: size_of::<Vec<CensusRow>>() as u64,
                            ..Debit::NONE
                        },
                    )?;
                    let mut rows = Vec::new();
                    if rows.try_reserve_exact(count).is_err() {
                        return Err(PaError::AllocationFailed { bytes });
                    }
                    if rows.capacity() != count {
                        return Err(PaError::RetentionInvariant);
                    }
                    for r in g.rows() {
                        a.charge(
                            Event::PaCensusWrite,
                            Debit {
                                work: 1,
                                read: size_of::<gc::Row>() as u64,
                                output: 4 * size_of::<CensusRow>() as u64,
                                ..Debit::NONE
                            },
                        )?;
                        rows.push(convert(r));
                    }
                    for r in sidecars {
                        a.charge(
                            Event::PaCensusRead,
                            Debit {
                                work: 1,
                                read: size_of::<SidecarObservation>() as u64,
                                ..Debit::NONE
                            },
                        )?;
                        if !matches!(
                            r.key,
                            gc::RowKey::Artifact(_) | gc::RowKey::DeclarationMetadata { .. }
                        ) {
                            return Err(PaError::Inventory);
                        }
                        let mut found = false;
                        for raw in g.rows() {
                            a.charge(
                                Event::PaPackageCompare,
                                Debit {
                                    work: 1,
                                    read: size_of::<gc::Row>() as u64,
                                    compare: 2 * size_of::<gc::RowKey>() as u64,
                                    ..Debit::NONE
                                },
                            )?;
                            if raw.key == r.key {
                                found = true;
                                break;
                            }
                        }
                        if !found {
                            return Err(PaError::Inventory);
                        }
                        a.charge(
                            Event::PaCensusWrite,
                            Debit {
                                work: 1,
                                output: 4 * size_of::<CensusRow>() as u64,
                                ..Debit::NONE
                            },
                        )?;
                        rows.push(CensusRow {
                            key: r.key,
                            observation: r.observation,
                            disposition: gc::Disposition::RetainedUnsupported,
                            provenance: Origin::Sidecar,
                        });
                    }
                    sort(&mut rows, a)?;
                    for pair in rows.windows(2) {
                        row_read(a, 2)?;
                        a.charge(
                            Event::PaPackageCompare,
                            Debit {
                                work: 1,
                                compare: 2 * (size_of::<gc::RowKey>() + size_of::<Origin>()) as u64,
                                ..Debit::NONE
                            },
                        )?;
                        if pair[0].key == pair[1].key && pair[0].provenance == pair[1].provenance {
                            return Err(PaError::Inventory);
                        }
                    }
                    a.charge(
                        Event::PaCensusWrite,
                        Debit {
                            work: 1,
                            read: (size_of::<super::PaLimits>()
                                + size_of::<g3::G3Limits>()
                                + size_of::<Option<[u8; 32]>>())
                                as u64,
                            output: 2 * descriptor,
                            ..Debit::NONE
                        },
                    )?;
                    Ok(PaCensus {
                        rows,
                        limits: *retained.limits(),
                        g3_limits: *retained.g3_limits(),
                        sidecar: sidecar_provenance,
                        sidecar_rows: sidecars.len() as u64,
                        grants: [bytes, descriptor],
                    })
                })();
                if filled.is_err() {
                    a.release(bytes);
                }
                filled
            })();
            if allocated.is_err() {
                a.release(descriptor);
            }
            allocated
        })();
        g.release(a);
        s.release(a);
        built
    })();
    a.release(borrowed);
    result
}
pub fn summarize_dispositions(c: &PaCensus, a: &mut Account) -> Result<CensusSummary, PaError> {
    a.reserve(Event::PaSessionBorrow, WORK)?;
    let grant = size_of::<CensusSummary>() as u64;
    if let Err(r) = a.reserve(Event::PaCensusWrite, grant) {
        a.release(WORK);
        return Err(r.into());
    }
    let result = (|| {
        a.charge(
            Event::PaCensusRead,
            Debit {
                work: add(1, c.rows.len() as u64)?,
                read: add(
                    size_of::<PaCensus>() as u64,
                    mul(c.rows.len() as u64, size_of::<CensusRow>() as u64)?,
                )?,
                output: add(
                    2 * size_of::<CensusSummary>() as u64,
                    mul(c.rows.len() as u64, 64)?,
                )?,
                ..Debit::NONE
            },
        )?;
        let mut s = CensusSummary {
            profile_rows: c.rows.len() as u64 - c.sidecar_rows,
            sidecar_rows: c.sidecar_rows,
            declarations: 0,
            dependencies: 0,
            surplus: 0,
            fields: 0,
            artifact_fields: 0,
            declaration_fields: 0,
            headers: 0,
            lambda_pi_roles: 0,
            dispositions: [0; 8],
            gaps: [0; 11],
            grant,
        };
        for r in &c.rows {
            if r.provenance == Origin::Sidecar {
                continue;
            }
            s.dispositions[disposition(r.disposition) as usize] += 1;
            if let Seen::Absent(g) = r.observation {
                s.gaps[g.code() as usize - 1] += 1;
            }
            match r.key {
                gc::RowKey::Declaration { category, .. } => {
                    s.declarations += 1;
                    if category == gc::Category::Dependency {
                        s.dependencies += 1;
                    }
                    if category == gc::Category::ArchiveSurplus {
                        s.surplus += 1;
                    }
                }
                gc::RowKey::Field { .. } => s.fields += 1,
                gc::RowKey::Artifact(_) => s.artifact_fields += 1,
                gc::RowKey::DeclarationMetadata { .. } => s.declaration_fields += 1,
                gc::RowKey::ExportHeader => s.headers += 1,
                gc::RowKey::Role { .. } => s.lambda_pi_roles += 1,
            }
        }
        Ok(s)
    })();
    a.release(WORK);
    if result.is_err() {
        a.release(grant);
    }
    result
}

// Emit to a caller-funded sink; this is also the reconstruction comparator's expected stream.
fn emit(c: &PaCensus, mut put: impl FnMut(&[u8]) -> Result<(), PaError>) -> Result<(), PaError> {
    put(super::format::CENSUS_MAGIC)?;
    put(&EVENT_REGISTRY_ID)?;
    put(&CorpusLocator::PA.sha256)?;
    put(&CorpusLocator::PA.bytes.to_le_bytes())?;
    put(&CorpusLocator::PA.declarations.to_le_bytes())?;
    for (_, n) in c.limits.bounds() {
        put(&n.to_le_bytes())?;
    }
    let l = &c.g3_limits;
    for n in [
        l.input_bytes,
        l.line_bytes,
        l.json_nesting,
        l.table_entries,
        l.declarations,
        l.group_edges,
        l.expression_depth,
        l.delta_depth,
        l.telescope_fields,
        l.substitution_entries,
        l.receiver_path,
        l.generated_nodes,
        l.generated_depth,
        l.reduction_steps,
        l.memo_entries,
        l.memo_key_bytes,
        l.memo_result_bytes,
        l.dependency_edges,
        l.receipt_rows,
        l.receipt_bytes,
    ] {
        put(&n.to_le_bytes())?;
    }
    put(&u64::from(c.sidecar.is_some()).to_le_bytes())?;
    put(&c.sidecar.unwrap_or([0; 32]))?;
    for n in [
        c.rows.len() as u64 - c.sidecar_rows,
        c.sidecar_rows,
        c.rows.len() as u64,
    ] {
        put(&n.to_le_bytes())?;
    }
    for r in &c.rows {
        for n in words(r) {
            put(&n.to_le_bytes())?;
        }
    }
    Ok(())
}
fn codec(c: &PaCensus, bytes: usize, compare: bool, a: &mut Account) -> Result<u64, PaError> {
    let n = c.encoded_len()? as u64;
    a.charge_external(
        Event::PaCensusRead,
        Debit {
            work: 1,
            read: size_of::<PaCensus>() as u64,
            ..Debit::NONE
        },
        &[(ExternalBound::PaPackageBytes, n, c.limits.package_bytes)],
    )?;
    if bytes < c.encoded_len()? || (compare && bytes != c.encoded_len()?) {
        return Err(PaError::OutputLength);
    }
    let grant = add(WORK, bytes as u64)?;
    let debit = Debit {
        work: add(c.rows.len() as u64, 40)?,
        read: add(n, mul(c.rows.len() as u64, size_of::<CensusRow>() as u64)?)?,
        compare: if compare { mul(2, n)? } else { 0 },
        output: add(mul(4, n)?, WORK)?,
        ..Debit::NONE
    };
    a.reserve(Event::PaSessionBorrow, grant)?;
    if let Err(r) = a.charge(Event::PaCensusWrite, debit) {
        a.release(grant);
        return Err(r.into());
    }
    Ok(grant)
}
pub fn encode_census_rows(c: &PaCensus, out: &mut [u8], a: &mut Account) -> Result<usize, PaError> {
    let grant = codec(c, out.len(), false, a)?;
    let mut at: usize = 0;
    let result = emit(c, |b| {
        let end = at.checked_add(b.len()).ok_or(PaError::Overflow)?;
        let target = out.get_mut(at..end).ok_or(PaError::OutputLength)?;
        target.copy_from_slice(b);
        at = end;
        Ok(())
    });
    a.release(grant);
    result?;
    Ok(at)
}
/// Compare every canonical byte/context/key/value after deriving the expected full source census.
/// This never constructs a trusted census or a core from untrusted serialized rows.
pub fn compare_census_rows(c: &PaCensus, found: &[u8], a: &mut Account) -> Result<(), PaError> {
    let grant = codec(c, found.len(), true, a)?;
    let mut at: usize = 0;
    let result = emit(c, |b| {
        let end = at.checked_add(b.len()).ok_or(PaError::Overflow)?;
        if found.get(at..end) != Some(b) {
            return Err(PaError::Inventory);
        }
        at = end;
        Ok(())
    });
    a.release(grant);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use gc::{ArtifactField, Disposition, RowKey};
    use master_graph_types::composition::meter::{CounterId, Limits, REFUSAL_BYTES};

    // SOURCE: Expectations come from the three library copy stages, not a measured debit.
    // The harness's observations/snapshots are outside a complete harness capacity claim.
    const PREFIX: u64 = 7;
    const COPIES: u64 = 3;
    const COUNTERS: [CounterId; 6] = [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Allowance,
        CounterId::Live,
    ];
    fn counters(a: &Account) -> [u64; 6] {
        COUNTERS.map(|c| a.spent(c))
    }
    fn setup(remaining_read: u64) -> (Account, Vec<CensusRow>, u64) {
        let n = u64::MAX / 4;
        let limits = Limits {
            work: n,
            read: PREFIX + remaining_read,
            compare: n,
            output: n,
            hashed: n,
            allowance: n,
            live: n,
            candidates: n,
            max_depth: u32::MAX,
            max_term_nodes: u32::MAX,
            max_proof_nodes: u32::MAX,
            max_search_states: u32::MAX,
            max_counter_carrier: u32::MAX,
            max_counter_candidates: u32::MAX,
        };
        let mut a = Account::open(limits).unwrap();
        // Two owned rows, the Vec descriptor and the library's one-row scratch region.
        let grant = size_of::<Vec<CensusRow>>() as u64 + 3 * size_of::<CensusRow>() as u64;
        a.reserve(Event::PaSessionBorrow, grant).unwrap();
        a.charge(
            Event::PaCensusWrite,
            Debit {
                work: 1,
                read: PREFIX,
                output: size_of::<Vec<CensusRow>>() as u64 + 2 * size_of::<CensusRow>() as u64,
                ..Debit::NONE
            },
        )
        .unwrap();
        let row = |field| CensusRow {
            key: RowKey::Artifact(field),
            disposition: Disposition::RetainedUnsupported,
            provenance: Origin::Capture,
            observation: Seen::PresentUnadmitted,
        };
        // Descending keys: heap construction compares once without a swap;
        // extraction then reaches the real swap with no intervening row reads.
        let rows = vec![
            row(ArtifactField::ModuleName),
            row(ArtifactField::PackageName),
        ];
        (a, rows, grant)
    }
    fn finish(mut a: Account, rows: Vec<CensusRow>, grant: u64) {
        drop(rows);
        a.release(grant);
        assert_eq!(a.live(), REFUSAL_BYTES as u64);
    }
    fn sticky(a: &mut Account, rows: &mut [CensusRow]) {
        let first = a.refusal().unwrap();
        let before = counters(a);
        let image = rows.to_vec();
        assert!(matches!(swap(rows, 0, 1, a), Err(PaError::Refused(r)) if r == first));
        assert_eq!(
            a.charge(Event::PaPackageCompare, Debit::work(1)),
            Err(first)
        );
        assert_eq!(rows, image);
        assert_eq!(counters(a), before);
        assert_eq!(a.refusal(), Some(first));
    }
    #[test]
    fn pa_census_swap_r3_exact() {
        let row = size_of::<CensusRow>() as u64;
        let (mut a, mut rows, grant) = setup(COPIES * row);
        let before = counters(&a);
        let image = rows.clone();
        swap(&mut rows, 0, 1, &mut a).unwrap();
        assert_eq!(rows, [image[1], image[0]]);
        assert_eq!(
            counters(&a),
            [
                before[0] + 1,
                before[1] + 3 * row,
                before[2],
                before[3] + 3 * row,
                before[4],
                before[5]
            ]
        );
        assert!(a.refusal().is_none());
        let image = rows.clone();
        let spent = counters(&a);
        assert!(matches!(
            swap(&mut rows, 0, 1, &mut a),
            Err(PaError::Refused(_))
        ));
        assert_eq!(rows, image);
        assert_eq!(counters(&a), spent);
        let first = a.refusal().unwrap();
        assert_eq!(first.counter(), CounterId::Read.code());
        assert_eq!(
            first.event(&EVENT_REGISTRY_ID).unwrap(),
            Event::PaCensusWrite
        );
        assert_eq!(first.accepted(), PREFIX + 3 * row);
        assert_eq!(first.denied(), 3 * row);
        assert_eq!(first.ceiling(), PREFIX + 3 * row);
        sticky(&mut a, &mut rows);
        finish(a, rows, grant);
    }
    #[test]
    fn pa_census_swap_r3_one_short_is_atomic() {
        let row = size_of::<CensusRow>() as u64;
        for remaining in [COPIES * row - 1, 2 * row] {
            let (mut a, mut rows, grant) = setup(remaining);
            let before = counters(&a);
            let image = rows.clone();
            let result = swap(&mut rows, 0, 1, &mut a);
            let first = a.refusal().unwrap();
            assert!(matches!(result, Err(PaError::Refused(r)) if r == first));
            assert_eq!(rows, image);
            assert_eq!(counters(&a), before);
            assert_eq!(first.counter(), CounterId::Read.code());
            assert_eq!(
                first.event(&EVENT_REGISTRY_ID).unwrap(),
                Event::PaCensusWrite
            );
            assert_eq!(first.accepted(), PREFIX);
            assert_eq!(first.denied(), 3 * row);
            assert_eq!(first.ceiling(), PREFIX + remaining);
            sticky(&mut a, &mut rows);
            finish(a, rows, grant);
        }
    }
    #[test]
    fn pa_census_sort_reaches_r3_exact_and_one_short() {
        let row = size_of::<CensusRow>() as u64;
        // One two-row comparison (R2r, C160, O320), then extraction (R3r, O3r).
        for short in [false, true] {
            let (mut a, mut rows, grant) = setup(2 * row + COPIES * row - u64::from(short));
            let before = counters(&a);
            let image = rows.clone();
            let result = sort(&mut rows, &mut a);
            assert_eq!(result.is_err(), short);
            let swaps = u64::from(!short);
            assert_eq!(
                counters(&a),
                [
                    before[0] + 1 + swaps,
                    before[1] + 2 * row + swaps * 3 * row,
                    before[2] + 2 * ROW_BYTES as u64,
                    before[3] + 4 * ROW_BYTES as u64 + swaps * 3 * row,
                    before[4],
                    before[5]
                ]
            );
            if short {
                let first = a.refusal().unwrap();
                assert!(matches!(result, Err(PaError::Refused(r)) if r == first));
                assert_eq!(rows, image);
                assert_eq!(first.counter(), CounterId::Read.code());
                assert_eq!(
                    first.event(&EVENT_REGISTRY_ID).unwrap(),
                    Event::PaCensusWrite
                );
                assert_eq!(first.accepted(), PREFIX + 2 * row);
                assert_eq!(first.denied(), 3 * row);
                assert_eq!(first.ceiling(), PREFIX + 5 * row - 1);
                sticky(&mut a, &mut rows);
            } else {
                assert_eq!(rows, [image[1], image[0]]);
                assert!(a.refusal().is_none());
            }
            finish(a, rows, grant);
        }
    }
}
