//! PROPOSED: R11-R13 cost-only feature producer. No study/readiness authority.
//! Caller starts the enclosing R11 clock before admission and canonical fallback.
//! This producer borrows that clock; it never restarts the deployment deadline.
use super::{landmark, proxy, raw, reached, registry, tree};
use crate::loomlab::representation::SymmetricDistanceMatrix;
use crate::loomlab::sre_search_work::{Clock, StopSignal};
use crate::loomlab::sre_study_identity::{CanonicalSha256, Digest};
use crate::loomlab::tsp::alpha_nearness::{
    self, AlphaNearness, AlphaNearnessBudget, AlphaNearnessError,
};
use crate::loomlab::tsp::catalog::hash_matrix;
use crate::loomlab::tsp::restricted_mask::{OriginalCosts, original_costs_digest};
use std::time::{Duration, Instant};

pub const VERSION: &str = "sre-study-complete64-r13-v1";
pub const FEATURE_CEILING: Duration = Duration::from_secs(5);
pub const SCHEMA_ENCODING: &str = "sre-study-schema64-v1: version/protocol/registry then ordered LE-index, length-prefixed ID, group-byte, length-prefixed formula";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum OptionalGroup {
    Proxy,
    Landmark,
    Tree,
    Alpha,
}
pub const ORDER: [OptionalGroup; 4] = [
    OptionalGroup::Proxy,
    OptionalGroup::Landmark,
    OptionalGroup::Tree,
    OptionalGroup::Alpha,
];
impl OptionalGroup {
    pub fn columns(self) -> std::ops::Range<usize> {
        match self {
            Self::Proxy => 42..47,
            Self::Landmark => 47..51,
            Self::Tree => 51..57,
            Self::Alpha => 57..60,
        }
    }
    pub fn missing_column(self) -> usize {
        60 + self as usize
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Allocation,
    Limit,
    FeatureCeiling,
    EnclosingDeadline,
    Cancelled,
    RequiredFailure,
    Shape,
    Identity,
    Arithmetic,
    NonFinite,
    CorruptView,
    Clock,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    RecordUnavailable,
    GlobalStop,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupStatus {
    Unstarted(Cause),
    Missing(Cause),
    Stopped(Cause),
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FeatureIdentity {
    pub original_costs: Digest,
    pub schema: Digest,
}
#[derive(Clone, Debug)]
pub struct GroupReceipt {
    pub group: OptionalGroup,
    pub status: GroupStatus,
    pub requested: bool,
    pub started: bool,
    pub started_at: Option<Duration>,
    pub elapsed: Duration,
    pub algorithm: &'static str,
    pub version: &'static str,
    pub parameters: &'static str,
    pub relationship: &'static str,
    pub identity: Option<FeatureIdentity>,
    pub input_words: usize,
    pub produced_edges: usize,
    pub produced_values: usize,
    pub computed_edges: usize,
    pub computed_values: usize,
    pub leaf_counts: Option<proxy::PrimitiveCounts>,
    /// R1 zero_WORK_but_timed explicitly assigns feature extraction zero units.
    pub work_units: u64,
}
fn receipt(g: OptionalGroup) -> GroupReceipt {
    let (algorithm, version, parameters, relationship) = match g {
        OptionalGroup::Proxy => (
            proxy::ALGORITHM,
            proxy::VERSION,
            "all distinct triples; exact closure; original median scale",
            "Dsp exact closure/approximate C; C+K exact nK tour shift; original objective retained",
        ),
        OptionalGroup::Landmark => (
            landmark::ALGORITHM,
            landmark::VERSION,
            "all n-2 original-cost anchors; mean/even median/max/spread",
            "exact input-profile reductions; no metric reconstruction/separation or pruning claim",
        ),
        OptionalGroup::Tree => (
            "original-C-canonical-Kruskal-and-separate-check",
            "sre-study-tree6-v1",
            tree::KRUSKAL_TIE_RULE,
            "exact selected MST paths; generally approximate C reconstruction; original objective retained",
        ),
        OptionalGroup::Alpha => (
            "F-zero-potential-explicit-root-minimum-one-tree",
            "sre-study-alpha3-root0-v1",
            "root=0; all node potentials=0; all unordered edges; alpha/s, exact-zero, root-incidence",
            "exact minimum forced-1-tree excess; alpha zero is not an optimal-tour label or pruning proof",
        ),
    };
    GroupReceipt {
        group: g,
        status: GroupStatus::Unstarted(Cause::RequiredFailure),
        requested: true,
        started: false,
        started_at: None,
        elapsed: Duration::ZERO,
        algorithm,
        version,
        parameters,
        relationship,
        identity: None,
        input_words: 0,
        produced_edges: 0,
        produced_values: 0,
        computed_edges: 0,
        computed_values: 0,
        leaf_counts: None,
        work_units: 0,
    }
}
#[derive(Clone, Debug)]
pub struct FeatureReport {
    pub version: &'static str,
    pub registry_version: &'static str,
    pub registry_sha256: &'static str,
    pub protocol_sha256: &'static str,
    pub raw_numeric_version: &'static str,
    pub reached_numeric_version: &'static str,
    pub identity: Option<FeatureIdentity>,
    pub required_elapsed: Duration,
    pub total_elapsed: Duration,
    pub groups: [GroupReceipt; 4],
    pub feature_ceiling_reached: bool,
    pub cleanup_complete: bool,
}
impl FeatureReport {
    fn new() -> Self {
        Self {
            version: VERSION,
            registry_version: registry::SCHEMA_VERSION,
            registry_sha256: registry::REGISTRY_SHA256,
            protocol_sha256: registry::PROTOCOL_SHA256,
            raw_numeric_version: raw::NUMERIC_VERSION,
            reached_numeric_version: reached::NUMERIC_VERSION,
            identity: None,
            required_elapsed: Duration::ZERO,
            total_elapsed: Duration::ZERO,
            groups: ORDER.map(receipt),
            feature_ceiling_reached: false,
            cleanup_complete: false,
        }
    }
}
#[derive(Clone, Debug)]
pub struct FeatureFailure {
    pub action: Action,
    pub cause: Cause,
    pub report: FeatureReport,
}

#[derive(Debug)]
pub struct FeatureRow {
    endpoints: [usize; 2],
    values: [Option<f64>; 64],
}
impl FeatureRow {
    pub fn endpoints(&self) -> [usize; 2] {
        self.endpoints
    }
    pub fn values(&self) -> &[Option<f64>; 64] {
        &self.values
    }
    pub fn original_observation_mask(&self) -> [bool; 64] {
        self.values.map(|v| v.is_some())
    }
    pub fn columns(&self) -> &'static [registry::Column; 64] {
        &registry::COLUMNS
    }
}
#[derive(Debug)]
pub enum ExactGroup {
    Proxy(proxy::ProxyView),
    Landmark(landmark::LandmarkView),
    Tree {
        edges: Vec<tree::WeightedEdge>,
        rows: Vec<tree::Tree6>,
        total_weight: u64,
    },
    Alpha {
        baseline: AlphaNearness,
        rows: Vec<[raw::Rational; 3]>,
    },
}
impl ExactGroup {
    fn group(&self) -> OptionalGroup {
        match self {
            Self::Proxy(_) => OptionalGroup::Proxy,
            Self::Landmark(_) => OptionalGroup::Landmark,
            Self::Tree { .. } => OptionalGroup::Tree,
            Self::Alpha { .. } => OptionalGroup::Alpha,
        }
    }
}
#[derive(Debug)]
pub struct FeatureTable {
    raw: raw::RawContext,
    reached: reached::ReachedContext,
    rows: Vec<FeatureRow>,
    exact: [Option<ExactGroup>; 4],
    report: FeatureReport,
}
impl FeatureTable {
    pub fn build(
        costs: raw::StudyCosts,
        enclosing: &mut impl Clock,
    ) -> Result<Self, FeatureFailure> {
        let mut timing = RealTiming {
            enclosing,
            start: Instant::now(),
        };
        run(Ok(costs), &mut Production, &mut timing)
    }
    pub fn primary(rows: &[Vec<u64>], enclosing: &mut impl Clock) -> Result<Self, FeatureFailure> {
        let mut timing = RealTiming {
            enclosing,
            start: Instant::now(),
        };
        run(raw::StudyCosts::primary(rows), &mut Production, &mut timing)
    }
    pub fn rows(&self) -> &[FeatureRow] {
        &self.rows
    }
    pub fn report(&self) -> &FeatureReport {
        &self.report
    }
    pub fn raw(&self) -> &raw::RawContext {
        &self.raw
    }
    pub fn reached(&self) -> &reached::ReachedContext {
        &self.reached
    }
    pub fn exact_group(&self, g: OptionalGroup) -> Option<&ExactGroup> {
        self.exact[g as usize].as_ref()
    }
}

fn space<T>(n: usize) -> Result<Vec<T>, Cause> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| Cause::Allocation)?;
    Ok(v)
}
fn required_error(e: raw::Error) -> (Action, Cause) {
    match e {
        raw::Error::Allocation => (Action::RecordUnavailable, Cause::Allocation),
        raw::Error::NonFinite => (Action::GlobalStop, Cause::NonFinite),
        raw::Error::Arithmetic | raw::Error::SumOverflow => (Action::GlobalStop, Cause::Arithmetic),
        _ => (Action::GlobalStop, Cause::Shape),
    }
}
fn optional_error(e: raw::Error) -> Cause {
    match e {
        raw::Error::Allocation => Cause::Allocation,
        raw::Error::NonFinite => Cause::NonFinite,
        raw::Error::Arithmetic | raw::Error::SumOverflow => Cause::Arithmetic,
        _ => Cause::Shape,
    }
}
fn recoverable(c: Cause) -> bool {
    matches!(c, Cause::Allocation | Cause::Limit | Cause::FeatureCeiling)
}

/// SOURCE: Canonical descriptor identity uses exact bytes, never observations.
pub fn schema_digest() -> Result<Digest, Cause> {
    let mut h = CanonicalSha256::new();
    let mut put = |b: &[u8]| h.update(b).map_err(|_| Cause::Identity);
    put(b"loomlab-sre-study-schema64-v1\0")?;
    for text in [
        registry::SCHEMA_VERSION,
        registry::PROTOCOL_SHA256,
        registry::REGISTRY_SHA256,
    ] {
        put(&(text.len() as u64).to_le_bytes())?;
        put(text.as_bytes())?;
    }
    for (i, c) in registry::COLUMNS.iter().enumerate() {
        if i != c.index {
            return Err(Cause::Identity);
        }
        put(&(i as u64).to_le_bytes())?;
        put(&(c.id.len() as u64).to_le_bytes())?;
        put(c.id.as_bytes())?;
        let group = match c.group {
            registry::Group::Raw => 0,
            registry::Group::Reached => 1,
            registry::Group::Proxy => 2,
            registry::Group::Landmark => 3,
            registry::Group::Tree => 4,
            registry::Group::Alpha => 5,
        };
        put(&[group])?;
        put(&(c.formula.len() as u64).to_le_bytes())?;
        put(c.formula.as_bytes())?;
    }
    Ok(h.finish())
}

#[derive(Clone, Copy)]
struct Tick {
    elapsed: Duration,
    outer: Option<StopSignal>,
}
trait Timing {
    fn poll(&mut self) -> Tick;
}
struct RealTiming<'a, C: Clock> {
    enclosing: &'a mut C,
    start: Instant,
}
impl<C: Clock> Timing for RealTiming<'_, C> {
    fn poll(&mut self) -> Tick {
        let outer = self.enclosing.stop();
        Tick {
            elapsed: self.start.elapsed(),
            outer,
        }
    }
}
fn poll(t: &mut impl Timing, last: &mut Duration) -> Result<Tick, Cause> {
    let tick = t.poll();
    if tick.elapsed < *last {
        return Err(Cause::Clock);
    }
    *last = tick.elapsed;
    Ok(tick)
}
fn outer(t: Tick) -> Option<Cause> {
    match t.outer {
        Some(StopSignal::Deadline) => Some(Cause::EnclosingDeadline),
        Some(StopSignal::Cancelled) => Some(Cause::Cancelled),
        None => None,
    }
}

#[derive(Debug)]
struct Product {
    identity: FeatureIdentity,
    pairs: Vec<[usize; 2]>,
    values: Vec<[f64; 6]>,
    exact: ExactGroup,
    counts: Option<proxy::PrimitiveCounts>,
}
#[derive(Debug)]
struct GroupFailure {
    cause: Cause,
    counts: Option<proxy::PrimitiveCounts>,
}
impl From<Cause> for GroupFailure {
    fn from(cause: Cause) -> Self {
        Self {
            cause,
            counts: None,
        }
    }
}
trait Driver {
    fn raw(&mut self, c: raw::StudyCosts) -> Result<raw::RawContext, raw::Error> {
        raw::RawContext::build(c)
    }
    fn reached(&mut self, r: &raw::RawContext) -> Result<reached::ReachedContext, raw::Error> {
        reached::ReachedContext::build(r)
    }
    fn optional(
        &mut self,
        g: OptionalGroup,
        r: &raw::RawContext,
        id: FeatureIdentity,
    ) -> Result<Product, GroupFailure>;
}
struct Production;
impl Driver for Production {
    fn optional(
        &mut self,
        g: OptionalGroup,
        r: &raw::RawContext,
        id: FeatureIdentity,
    ) -> Result<Product, GroupFailure> {
        let n = r.costs().n();
        let m = n * (n - 1) / 2;
        let mut pairs = space(m)?;
        let mut values = space(m)?;
        let mut counts = None;
        let exact = match g {
            OptionalGroup::Proxy => {
                let v = proxy::ProxyView::build(r).map_err(|e| GroupFailure {
                    cause: if check_identity(&e.provenance, r, id).is_err() {
                        Cause::Identity
                    } else {
                        optional_error(e.cause)
                    },
                    counts: Some(e.provenance.counts),
                })?;
                check_leaf(v.provenance(), r, id)?;
                counts = Some(v.provenance().counts);
                for row in v.rows() {
                    pairs.push(row.endpoints());
                    let x = row.observations().map_err(optional_error)?;
                    let mut y = [0.0; 6];
                    y[..5].copy_from_slice(&x);
                    values.push(y);
                }
                ExactGroup::Proxy(v)
            }
            OptionalGroup::Landmark => {
                let v = landmark::LandmarkView::build(r).map_err(|e| GroupFailure {
                    cause: if check_identity(&e.provenance, r, id).is_err() {
                        Cause::Identity
                    } else {
                        optional_error(e.cause)
                    },
                    counts: Some(e.provenance.counts),
                })?;
                check_leaf(v.provenance(), r, id)?;
                counts = Some(v.provenance().counts);
                for row in v.rows() {
                    pairs.push(row.endpoints());
                    let x = row.observations().map_err(optional_error)?;
                    let mut y = [0.0; 6];
                    y[..4].copy_from_slice(&x);
                    values.push(y);
                }
                ExactGroup::Landmark(v)
            }
            OptionalGroup::Tree => {
                let v = tree::TreeContext::build(r).map_err(|e| match e {
                    tree::Error::Limit => Cause::Limit,
                    tree::Error::Primitive(e) => optional_error(e),
                    _ => Cause::CorruptView,
                })?;
                let mut edges = space(n - 1)?;
                edges.extend_from_slice(v.selected().edges());
                let total_weight = v.selected().total_weight();
                let mut rows = space(m)?;
                for u in 0..n {
                    for w in u + 1..n {
                        let row = v.edge(u, w).map_err(|_| Cause::CorruptView)?;
                        values.push(row.observations().map_err(|_| Cause::NonFinite)?);
                        pairs.push([u, w]);
                        rows.push(row);
                    }
                }
                ExactGroup::Tree {
                    edges,
                    rows,
                    total_weight,
                }
            }
            OptionalGroup::Alpha => {
                let mut packed = space(m)?;
                for u in 0..n {
                    for w in u + 1..n {
                        packed.push(r.costs().cost(u, w).map_err(optional_error)?);
                    }
                }
                let hash = hash_matrix(n as u16, &packed);
                let matrix = SymmetricDistanceMatrix {
                    city_count: n as u16,
                    upper_triangle: packed.into_boxed_slice(),
                    content_hash: hash,
                };
                let baseline = alpha_nearness::symmetric_alpha_nearness(
                    &matrix,
                    0,
                    AlphaNearnessBudget { max_cities: 20 },
                )
                .map_err(|e| match e {
                    AlphaNearnessError::AllocationFailed => Cause::Allocation,
                    AlphaNearnessError::CityLimit { .. } => Cause::Limit,
                    _ => Cause::CorruptView,
                })?;
                if baseline.one_tree().root() != 0
                    || baseline.one_tree().city_count() != n as u16
                    || baseline.one_tree().source_matrix_hash() != hash
                {
                    return Err(Cause::Identity.into());
                }
                let mut rows = space(m)?;
                for u in 0..n {
                    for w in u + 1..n {
                        let a = baseline
                            .alpha(u as u16, w as u16)
                            .ok_or(Cause::CorruptView)?;
                        let row = [
                            raw::Rational::integer(a)
                                .div(r.scale())
                                .map_err(optional_error)?,
                            raw::Rational::integer(u64::from(a == 0)),
                            raw::Rational::integer(u64::from(u == 0)),
                        ];
                        let mut y = [0.0; 6];
                        for i in 0..3 {
                            y[i] = row[i].finite().map_err(optional_error)?;
                        }
                        values.push(y);
                        pairs.push([u, w]);
                        rows.push(row);
                    }
                }
                ExactGroup::Alpha { baseline, rows }
            }
        };
        Ok(Product {
            identity: id,
            pairs,
            values,
            exact,
            counts,
        })
    }
}
fn check_leaf(
    p: &proxy::ViewProvenance,
    r: &raw::RawContext,
    id: FeatureIdentity,
) -> Result<(), Cause> {
    check_identity(p, r, id)?;
    if p.status != proxy::ViewStatus::Complete {
        return Err(Cause::CorruptView);
    }
    Ok(())
}
fn check_identity(
    p: &proxy::ViewProvenance,
    r: &raw::RawContext,
    id: FeatureIdentity,
) -> Result<(), Cause> {
    if p.input_digest.map(|d| d.0) != Some(id.original_costs)
        || p.schema != registry::SCHEMA_VERSION
        || p.protocol_sha256 != registry::PROTOCOL_SHA256
        || p.n != r.costs().n()
        || p.original_scale != r.scale()
    {
        return Err(Cause::Identity);
    }
    Ok(())
}

fn run(
    input: Result<raw::StudyCosts, raw::Error>,
    driver: &mut impl Driver,
    timing: &mut impl Timing,
) -> Result<FeatureTable, FeatureFailure> {
    let mut report = FeatureReport::new();
    let mut last = Duration::ZERO;
    let result = (|| -> Result<_, (Action, Cause)> {
        let costs = input.map_err(required_error)?;
        let start = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
        if let Some(c) = outer(start) {
            return Err((Action::RecordUnavailable, c));
        }
        if start.elapsed >= FEATURE_CEILING {
            return Err((Action::RecordUnavailable, Cause::FeatureCeiling));
        }
        let id = FeatureIdentity {
            original_costs: original_costs_digest(OriginalCosts {
                n: costs.n(),
                row_major: costs.original(),
            })
            .map_err(|_| (Action::GlobalStop, Cause::Identity))?
            .0,
            schema: schema_digest().map_err(|c| (Action::GlobalStop, c))?,
        };
        report.identity = Some(id);
        for r in &mut report.groups {
            r.identity = Some(id);
        }
        let raw = driver.raw(costs).map_err(required_error)?;
        required_checkpoint(timing, &mut last)?;
        let reached = driver.reached(&raw).map_err(required_error)?;
        required_checkpoint(timing, &mut last)?;
        let n = raw.costs().n();
        if reached.n() != n {
            return Err((Action::GlobalStop, Cause::Shape));
        }
        let mut rows = space(n * (n - 1) / 2).map_err(|c| (Action::RecordUnavailable, c))?;
        for u in 0..n {
            for v in u + 1..n {
                let a = raw
                    .edge(u, v)
                    .map_err(required_error)?
                    .observations()
                    .map_err(required_error)?;
                let b = reached
                    .edge(u, v)
                    .map_err(required_error)?
                    .observations()
                    .map_err(required_error)?;
                let mut values = [None; 64];
                let mut ai = 0;
                let mut bi = 0;
                for c in registry::COLUMNS {
                    match c.group {
                        registry::Group::Raw => {
                            values[c.index] = Some(a[ai]);
                            ai += 1;
                        }
                        registry::Group::Reached => {
                            values[c.index] = Some(b[bi]);
                            bi += 1;
                        }
                        _ => {}
                    }
                }
                if ai != 18 || bi != 24 || values.iter().flatten().any(|x| !x.is_finite()) {
                    return Err((Action::GlobalStop, Cause::NonFinite));
                }
                for g in ORDER {
                    values[g.missing_column()] = Some(1.0);
                }
                rows.push(FeatureRow {
                    endpoints: [u, v],
                    values,
                });
                required_checkpoint(timing, &mut last)?;
            }
        }
        report.required_elapsed = last;
        let mut exact = [None, None, None, None];
        let mut blocked = None;
        for g in ORDER {
            let index = g as usize;
            let tick = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
            if let Some(c) = outer(tick) {
                blocked = Some(c);
            }
            if tick.elapsed >= FEATURE_CEILING {
                report.feature_ceiling_reached = true;
                blocked = blocked.or(Some(Cause::FeatureCeiling));
            }
            if let Some(c) = blocked {
                report.groups[index].status = GroupStatus::Unstarted(c);
                continue;
            }
            let began = tick.elapsed;
            report.groups[index].started = true;
            report.groups[index].started_at = Some(began);
            report.groups[index].input_words = n * n;
            let product = driver.optional(g, &raw, id);
            let end = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
            // Integrity errors and claimed-success corruption precede local timeout recovery.
            let product = match product {
                Err(e) => {
                    let c = e.cause;
                    report.groups[index].leaf_counts = e.counts;
                    if !recoverable(c) {
                        return Err((Action::GlobalStop, c));
                    }
                    report.groups[index].status = GroupStatus::Missing(c);
                    report.groups[index].elapsed = end.elapsed.saturating_sub(began);
                    if let Some(c) = outer(end) {
                        blocked = Some(c);
                    }
                    if end.elapsed >= FEATURE_CEILING {
                        report.feature_ceiling_reached = true;
                        blocked = blocked.or(Some(Cause::FeatureCeiling));
                    }
                    continue;
                }
                Ok(p) => p,
            };
            let width = g.columns().len();
            if product.identity != id {
                return Err((Action::GlobalStop, Cause::Identity));
            }
            if product.exact.group() != g
                || product.pairs.len() != rows.len()
                || product.values.len() != rows.len()
                || product
                    .pairs
                    .iter()
                    .zip(&rows)
                    .any(|(a, b)| *a != b.endpoints)
            {
                return Err((Action::GlobalStop, Cause::Shape));
            }
            if product
                .values
                .iter()
                .any(|r| r[..width].iter().any(|x| !x.is_finite()))
            {
                return Err((Action::GlobalStop, Cause::NonFinite));
            }
            report.groups[index].computed_edges = product.values.len();
            report.groups[index].computed_values = product.values.len() * width;
            report.groups[index].leaf_counts = product.counts;
            let late =
                outer(end).or((end.elapsed >= FEATURE_CEILING).then_some(Cause::FeatureCeiling));
            if let Some(c) = late {
                drop(product);
                let retired = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
                report.groups[index].status = GroupStatus::Missing(c);
                report.groups[index].elapsed = retired.elapsed.saturating_sub(began);
                blocked = Some(c);
                report.feature_ceiling_reached |= retired.elapsed >= FEATURE_CEILING;
                continue;
            }
            for (r, v) in rows.iter_mut().zip(&product.values) {
                for (i, col) in g.columns().enumerate() {
                    r.values[col] = Some(v[i]);
                }
                r.values[g.missing_column()] = Some(0.0);
            }
            report.groups[index].leaf_counts = product.counts;
            exact[index] = Some(product.exact);
            drop(product.values);
            drop(product.pairs);
            let committed = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
            if let Some(c) = outer(committed)
                .or((committed.elapsed >= FEATURE_CEILING).then_some(Cause::FeatureCeiling))
            {
                // A late publication is rolled back before any result escapes.
                drop(exact[index].take());
                for r in &mut rows {
                    for col in g.columns() {
                        r.values[col] = None;
                    }
                    r.values[g.missing_column()] = Some(1.0);
                }
                report.groups[index].status = GroupStatus::Missing(c);
                blocked = Some(c);
                report.feature_ceiling_reached |= committed.elapsed >= FEATURE_CEILING;
            } else {
                report.groups[index].status = GroupStatus::Complete;
                report.groups[index].produced_edges = rows.len();
                report.groups[index].produced_values = rows.len() * width;
            }
            let retired = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
            report.groups[index].elapsed = retired.elapsed.saturating_sub(began);
            if let Some(c) = outer(retired) {
                blocked = Some(c);
            }
            if retired.elapsed >= FEATURE_CEILING {
                report.feature_ceiling_reached = true;
                blocked = blocked.or(Some(Cause::FeatureCeiling));
            }
        }
        let final_tick = poll(timing, &mut last).map_err(|c| (Action::GlobalStop, c))?;
        report.feature_ceiling_reached |= final_tick.elapsed >= FEATURE_CEILING;
        if let Some(c) = outer(final_tick)
            .or(blocked.filter(|c| matches!(c, Cause::EnclosingDeadline | Cause::Cancelled)))
        {
            return Err((Action::RecordUnavailable, c));
        }
        report.total_elapsed = final_tick.elapsed;
        report.cleanup_complete = true;
        Ok((raw, reached, rows, exact))
    })();
    match result {
        Ok((raw, reached, rows, exact)) => Ok(FeatureTable {
            raw,
            reached,
            rows,
            exact,
            report,
        }),
        Err((mut action, mut cause)) => {
            // The closure has already dropped its local rows/groups/contexts.
            match poll(timing, &mut last) {
                Ok(t) => report.total_elapsed = t.elapsed,
                Err(c) => {
                    action = Action::GlobalStop;
                    cause = c;
                    report.total_elapsed = last;
                }
            }
            report.feature_ceiling_reached |= report.total_elapsed >= FEATURE_CEILING;
            if report.groups.iter().all(|r| !r.started) {
                report.required_elapsed = report.total_elapsed;
            }
            for r in &mut report.groups {
                if r.started && matches!(r.status, GroupStatus::Unstarted(_)) {
                    r.status = GroupStatus::Stopped(cause);
                    r.elapsed = report
                        .total_elapsed
                        .saturating_sub(r.started_at.unwrap_or(Duration::ZERO));
                }
            }
            report.cleanup_complete = true;
            Err(FeatureFailure {
                action,
                cause,
                report,
            })
        }
    }
}
fn required_checkpoint(t: &mut impl Timing, last: &mut Duration) -> Result<(), (Action, Cause)> {
    let tick = poll(t, last).map_err(|c| (Action::GlobalStop, c))?;
    if let Some(c) = outer(tick) {
        return Err((Action::RecordUnavailable, c));
    }
    if tick.elapsed >= FEATURE_CEILING {
        return Err((Action::RecordUnavailable, Cause::FeatureCeiling));
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/features.rs"]
mod tests;
