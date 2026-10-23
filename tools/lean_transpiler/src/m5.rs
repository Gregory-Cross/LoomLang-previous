//! M5 pair-state profile (Claude A decision 2026-10-21 22:47; plan R2 WP-A1 and WP-A2): an explicit `Nat.rec.{1}`
//! with a constant `PProd.{1,1} Nat Nat` motive, admitted by checked shape rather than by comparison with an installed
//! answer, and emitted as an S-1 unary loop over the frame ((remaining, index), (a, b)) with a simultaneous update.
//! The subject's source, olean and custody bytes are bound as provenance. Existing bridge gates are independent.
//! R1 (Claude A decision 2026-10-22, C310-01): a program is admitted only if its emitted target fits the shared parser's
//! nesting (32) and this checker's size (8,192 B), computed at admission over the shared expression DAG.
use crate::{
    m2,
    ndjson::{DefSafety, decode},
    normalized::*,
};
use master_graph_types::canonical::sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// Scoped deterministic diagnostics, absent when the feature is disabled.
/// Cargo dev-feature unification can also enable this module in non-test artifacts.
#[cfg(feature = "m5-test-work-meter")]
#[doc(hidden)]
pub mod admission_work {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Work {
        pub arithmetic_visits: usize,
        pub distinct_nodes: usize,
        pub processed_nodes: usize,
        pub max_processings_per_node: usize,
        pub expression_clones: usize,
        pub evaluation_visits: usize,
        pub emission_visits: usize,
    }
    struct Meter {
        limit: usize,
        expanded_limit: usize,
        work: Work,
        visited: BTreeSet<u32>,
        processed: BTreeMap<u32, usize>,
    }
    thread_local! {
        static ACTIVE: RefCell<Option<Meter>> = const { RefCell::new(None) };
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            ACTIVE.with(|active| *active.borrow_mut() = None);
        }
    }
    /// The event ceiling panics in the test before an accidentally expanded DAG becomes enormous.
    /// The guard also resets after a panic; measurements are local to this thread and this closure.
    /// Explicit setup requires live TLS; passive probes instead treat unavailable TLS as inactive.
    pub fn measure<T>(event_limit: usize, expanded_limit: usize, f: impl FnOnce() -> T) -> (T, Work) {
        ACTIVE.with(|active| {
            let mut active = active.borrow_mut();
            assert!(active.is_none(), "nested M5 admission measurement");
            *active = Some(Meter {
                limit: event_limit,
                expanded_limit,
                work: Work::default(),
                visited: BTreeSet::new(),
                processed: BTreeMap::new(),
            });
        });
        let _reset = Reset;
        let value = f();
        let work = ACTIVE.with(|active| active.borrow_mut().take().unwrap().work);
        (value, work)
    }
    pub(super) fn visit(node: u32) {
        let _ = ACTIVE.try_with(|active| {
            if let Some(meter) = active.borrow_mut().as_mut() {
                meter.work.arithmetic_visits += 1;
                meter.visited.insert(node);
                meter.work.distinct_nodes = meter.visited.len();
                assert!(
                    meter.work.arithmetic_visits + meter.work.expression_clones <= meter.limit,
                    "M5 admission work budget exceeded"
                );
            }
        });
    }
    pub(super) fn process(node: u32) {
        let _ = ACTIVE.try_with(|active| {
            if let Some(meter) = active.borrow_mut().as_mut() {
                let count = meter.processed.entry(node).or_default();
                *count += 1;
                meter.work.processed_nodes += 1;
                meter.work.max_processings_per_node = meter.work.max_processings_per_node.max(*count);
            }
        });
    }
    pub(super) fn clone_expression() {
        let _ = ACTIVE.try_with(|active| {
            if let Some(meter) = active.borrow_mut().as_mut() {
                meter.work.expression_clones += 1;
                assert!(
                    meter.work.arithmetic_visits + meter.work.expression_clones <= meter.limit,
                    "M5 admission work budget exceeded"
                );
            }
        });
    }
    // Rejected over-envelope DAGs must never reach expanded range evaluation or emission.
    // Charging these entrances also catches a regression that moves the envelope gate too late.
    pub(super) fn expanded(emitting: bool) {
        let _ = ACTIVE.try_with(|active| {
            if let Some(meter) = active.borrow_mut().as_mut() {
                if emitting {
                    meter.work.emission_visits += 1;
                } else {
                    meter.work.evaluation_visits += 1;
                }
                assert!(
                    meter.work.evaluation_visits + meter.work.emission_visits <= meter.expanded_limit,
                    "M5 expanded traversal budget exceeded"
                );
            }
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Reference,
    Toolchain,
    UnknownExecutionContext,
    Custody,
    ForeignRecord,
    CoreRecord,
    TrustModel,
    Root,
    Definition,
    Override,
    MutualRecursion,
    Universe,
    NonNatArgument,
    Arity,
    Result,
    Selector,
    WellFoundedRecursion,
    StructuralRecursion,
    Recursor,
    FunctionValuedMotive,
    DependentMotive,
    HeterogeneousMotive,
    Motive,
    Major,
    ZeroCase,
    SuccessorCase,
    Binder,
    RecursiveResult,
    ForeignRecursiveResult,
    NestedRecursion,
    Let,
    ArithmeticConstant,
    ArithmeticShape,
    LiteralOverflow,
    Range,
    Envelope,
    InvalidInput,
    OutOfDomain,
    Target,
    Receipt,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "M5::{self:?}")
    }
}
impl std::error::Error for Refusal {}

/// Evidence of the freshly captured algorithm-only module: its name, exact source and olean bytes, the side capture of
/// the same compiled environment, and the tool digests. The bridge binds these bytes into the receipt; it never
/// compares the subject with the bytes of an installed answer, and it cannot prove that the olean was built from the
/// source (the capture runner's custody does).
#[derive(Clone, Copy)]
pub struct FreshModule<'a> {
    pub module: &'a str,
    pub source: &'a str,
    pub olean: &'a [u8],
    pub custody: &'a str,
    pub lean_binary_sha256: &'a str,
    pub exporter_binary_sha256: &'a str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readout {
    Pair,
    First,
    Second,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreEntry {
    pub name: LeanQualifiedName,
    pub record_sha256: [u8; 32],
    pub present_in_subject: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: usize,
    pub name: LeanQualifiedName,
    pub canonical_sha256: [u8; 32],
    pub defining_module: String,
    pub execution_facts: String,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Root,
    Signature,
    Selector,
    Recurrence,
    Motive,
    Major,
    FuelSlot,
    ZeroCase,
    SuccessorCase,
    IndexSlot,
    Exit,
    Literal,
    Index,
    First,
    Second,
    Arithmetic,
    Evidence,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mapping {
    pub term: LeanExprRef,
    pub rule: Rule,
    pub start: usize,
    pub end: usize,
    pub slot: Vec<u8>,
}
/// Exact pre-link bounds over the whole domain: every state component, every intermediate subterm, and the readout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub first_max: i64,
    pub second_max: i64,
    pub intermediate_max: i64,
    pub output_max: i64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub version: u8,
    pub root: usize,
    pub readout: Readout,
    pub canonical_form: String,
    pub trust_choice: String,
    pub module: String,
    pub context_sha256: Vec<[u8; 32]>,
    pub tool_sha256: Vec<String>,
    pub core_capture_sha256: String,
    pub records: Vec<Record>,
    pub core: Vec<CoreEntry>,
    pub seeds: [i64; 2],
    pub domain: [i64; 2],
    pub bounds: Bounds,
    pub target_depth: u64,
    pub target_bytes: u64,
    pub argument_order: Vec<String>,
    pub abi_order: Vec<String>,
    pub loop_abi_order: Vec<String>,
    pub result_order: Vec<String>,
    pub target_sha256: [u8; 32],
    pub mappings: Vec<Mapping>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub source: String,
    pub receipt: Receipt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    readout: Readout,
    bounds: Bounds,
    domain_max: i64,
}
impl Checked {
    pub fn readout(self) -> Readout {
        self.readout
    }
    pub fn bounds(self) -> Bounds {
        self.bounds
    }
    pub fn output_max(self) -> i64 {
        self.bounds.output_max
    }
    pub fn domain_max(self) -> i64 {
        self.domain_max
    }
    pub fn root_name(self) -> &'static str {
        FUNCTION
    }
    pub fn loop_name(self) -> &'static str {
        LOOP
    }
    /// The admitted recursion's major is the root argument, so the loop's countdown fuel runs `n` nonzero passes;
    /// the header is visited `n + 1` times, including the terminal visit.
    pub fn loop_passes(self, n: i64) -> u64 {
        n.max(0) as u64
    }
}

const CORE_PIN: &[u8] = include_bytes!("../tests/fixtures/m5/pair_core.ndjson");
const CORE_PIN_SHA: &str = "f5eaa52203ec88e6ae954d3e1eff396048449a66d89938e2fd35b9197838535b";
const DOMAIN_MAX: i64 = 32;
const FUNCTION: &str = "m5_fn0";
const LOOP: &str = "m5_loop0";
const ARGUMENT: &str = "m5_arg0";
const FUEL: &str = "p0_field{p0_field{f,0},0}";
const INDEX: &str = "p0_field{p0_field{f,0},1}";
const FIRST: &str = "p0_field{p0_field{f,1},0}";
const SECOND: &str = "p0_field{p0_field{f,1},1}";
// The target envelope (Claude A decision 2026-10-22, M5-N1): the shared target parser's nesting limit (`m2::parse`,
// unchanged) and this checker's target size. Implementation capacities, not language rules; enforced at admission.
const TARGET_DEPTH: usize = 32;
const TARGET_BYTES: usize = 8192;
const RECURSION: &[&str] = &[
    "Nat",
    "Nat.zero",
    "Nat.succ",
    "Nat.rec",
    "PProd",
    "PProd.mk",
    "PProd.fst",
    "PProd.snd",
];
const ADDITION: &[&str] = &[
    "OfNat",
    "OfNat.mk",
    "OfNat.ofNat",
    "instOfNatNat",
    "outParam",
    "HAdd",
    "HAdd.mk",
    "HAdd.hAdd",
    "instHAdd",
    "Add",
    "Add.mk",
    "Add.add",
    "instAddNat",
    "Nat.add",
];
const MULTIPLICATION: &[&str] = &[
    "HMul",
    "HMul.mk",
    "HMul.hMul",
    "instHMul",
    "Mul",
    "Mul.mk",
    "Mul.mul",
    "instMulNat",
    "Nat.mul",
];
type Digest = [u8; 32];
fn hash(tag: &str, parts: &[Vec<u8>]) -> Digest {
    let mut b = Vec::new();
    b.extend_from_slice(&(tag.len() as u64).to_be_bytes());
    b.extend_from_slice(tag.as_bytes());
    b.extend_from_slice(&(parts.len() as u64).to_be_bytes());
    for p in parts {
        b.extend_from_slice(&(p.len() as u64).to_be_bytes());
        b.extend_from_slice(p);
    }
    sha256(&b)
}
fn debug(x: &impl std::fmt::Debug) -> Vec<u8> {
    format!("{x:?}").into_bytes()
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn qualified(n: &LeanQualifiedName) -> Digest {
    hash(
        "name",
        &n.segments
            .iter()
            .map(|s| match s {
                LeanNameSegmentV1::String(x) => {
                    let mut b = vec![0];
                    b.extend_from_slice(x.as_bytes());
                    b
                }
                LeanNameSegmentV1::Numeric(x) => {
                    let mut b = vec![1];
                    b.extend_from_slice(&x.to_be_bytes());
                    b
                }
            })
            .collect::<Vec<_>>(),
    )
}
fn require(ok: bool, e: Refusal) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(e) }
}
fn expr(g: &NormalizedExportV1, r: LeanExprRef) -> Result<&LeanExprV1, Refusal> {
    g.exprs.get(r.0 as usize).ok_or(Refusal::Reference)
}
fn name(g: &NormalizedExportV1, mut r: LeanNameRef) -> Result<LeanQualifiedName, Refusal> {
    let mut parts = Vec::new();
    loop {
        match g
            .names
            .entries
            .get(r.0 as usize)
            .ok_or(Refusal::Reference)?
        {
            LeanNameEntryV1::Empty => {
                parts.reverse();
                return Ok(LeanQualifiedName {
                    segments: parts.into(),
                });
            }
            LeanNameEntryV1::Child { parent, segment } if parent.0 < r.0 => {
                parts.push(segment.clone());
                r = *parent
            }
            _ => return Err(Refusal::Reference),
        }
    }
}
fn declaration(g: &NormalizedExportV1, n: &LeanQualifiedName) -> Result<usize, Refusal> {
    let mut ids = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| &d.qualified_name == n);
    let id = ids.next().ok_or(Refusal::Reference)?.0;
    if ids.next().is_some() {
        return Err(Refusal::Reference);
    }
    Ok(id)
}
fn named(g: &NormalizedExportV1, n: &str) -> Result<usize, Refusal> {
    declaration(g, &LeanQualifiedName::from_dotted(n))
}
fn constant(g: &NormalizedExportV1, r: LeanExprRef) -> Result<(usize, &[LeanLevelRef]), Refusal> {
    let LeanExprV1::Const {
        declaration: n,
        universe_arguments,
    } = expr(g, r)?
    else {
        return Err(Refusal::ArithmeticConstant);
    };
    Ok((declaration(g, &name(g, *n)?)?, universe_arguments))
}
fn local(g: &NormalizedExportV1, r: LeanExprRef, k: u64) -> bool {
    matches!(expr(g,r),Ok(LeanExprV1::Local{de_bruijn_index})if *de_bruijn_index==k)
}
fn spine(
    g: &NormalizedExportV1,
    mut r: LeanExprRef,
) -> Result<(LeanExprRef, Vec<LeanExprRef>), Refusal> {
    let mut a = Vec::new();
    while let LeanExprV1::App { function, argument } = expr(g, r)? {
        a.push(*argument);
        r = *function;
    }
    a.reverse();
    Ok((r, a))
}
fn lam(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    e: Refusal,
) -> Result<(LeanExprRef, LeanExprRef), Refusal> {
    match expr(g, r)? {
        LeanExprV1::Lambda { binder, body } if binder.mode == LeanBinderModeV1::Explicit => {
            Ok((binder.binder_type, *body))
        }
        _ => Err(e),
    }
}
fn pi(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    e: Refusal,
) -> Result<(LeanExprRef, LeanExprRef), Refusal> {
    match expr(g, r)? {
        LeanExprV1::Pi { binder, body } if binder.mode == LeanBinderModeV1::Explicit => {
            Ok((binder.binder_type, *body))
        }
        _ => Err(e),
    }
}

/// Canonical v1, as M3 and M4: length-framed, typed, bottom-up DAG hashes. Export indices and alpha binder hints are
/// absent. Binder modes, nondep, mdata and typed name segments remain. Definition bodies and all recursor RHSs are
/// included. The size caps are unchanged.
struct Canonical {
    levels: Vec<Digest>,
    exprs: Vec<Digest>,
}
impl Canonical {
    fn new(g: &NormalizedExportV1) -> Result<Self, Refusal> {
        if g.exprs.len() > 4096
            || g.names.entries.len() > 8192
            || g.levels.len() > 256
            || g.declarations.len() > 256
        {
            return Err(Refusal::Reference);
        }
        for d in g.declarations.iter() {
            declaration(g, &d.qualified_name)?;
            if d.source_artifact != g.source_artifact {
                return Err(Refusal::Toolchain);
            }
        }
        let mut levels: Vec<Digest> = Vec::new();
        for (i, l) in g.levels.iter().enumerate() {
            let get = |r: LeanLevelRef| -> Result<Vec<u8>, Refusal> {
                if r.0 as usize >= i {
                    return Err(Refusal::Reference);
                }
                Ok(levels[r.0 as usize].to_vec())
            };
            let h = match l {
                LeanUniverseExprV1::Zero => hash("zero", &[]),
                LeanUniverseExprV1::Successor(k) => hash("succ", &[get(*k)?]),
                LeanUniverseExprV1::Max(a, b) => hash("max", &[get(*a)?, get(*b)?]),
                LeanUniverseExprV1::IMax(a, b) => hash("imax", &[get(*a)?, get(*b)?]),
                LeanUniverseExprV1::Parameter(n) => {
                    hash("parameter", &[qualified(&name(g, *n)?).to_vec()])
                }
            };
            levels.push(h);
        }
        let mut exprs: Vec<Digest> = Vec::new();
        for (i, e) in g.exprs.iter().enumerate() {
            let get = |r: LeanExprRef| -> Result<Vec<u8>, Refusal> {
                if r.0 as usize >= i {
                    return Err(Refusal::Reference);
                }
                Ok(exprs[r.0 as usize].to_vec())
            };
            let h = match e {
                LeanExprV1::Sort(l) => hash(
                    "sort",
                    &[levels.get(l.0 as usize).ok_or(Refusal::Reference)?.to_vec()],
                ),
                LeanExprV1::Const {
                    declaration: n,
                    universe_arguments,
                } => {
                    let n = name(g, *n)?;
                    declaration(g, &n)?;
                    let mut p = vec![qualified(&n).to_vec()];
                    for l in universe_arguments.iter() {
                        p.push(levels.get(l.0 as usize).ok_or(Refusal::Reference)?.to_vec());
                    }
                    hash("constant", &p)
                }
                LeanExprV1::Local { de_bruijn_index } => {
                    hash("local", &[de_bruijn_index.to_be_bytes().to_vec()])
                }
                LeanExprV1::App { function, argument } => {
                    hash("app", &[get(*function)?, get(*argument)?])
                }
                LeanExprV1::Lambda { binder, body } | LeanExprV1::Pi { binder, body } => hash(
                    if matches!(e, LeanExprV1::Lambda { .. }) {
                        "lambda"
                    } else {
                        "pi"
                    },
                    &[
                        debug(&binder.mode),
                        debug(&binder.role),
                        get(binder.binder_type)?,
                        get(*body)?,
                    ],
                ),
                LeanExprV1::Let {
                    binder_type,
                    value,
                    body,
                    nondep,
                    ..
                } => hash(
                    "let",
                    &[get(*binder_type)?, get(*value)?, get(*body)?, debug(nondep)],
                ),
                LeanExprV1::Projection {
                    structure,
                    field_index,
                    value,
                } => hash(
                    "projection",
                    &[
                        qualified(&name(g, *structure)?).to_vec(),
                        field_index.to_be_bytes().to_vec(),
                        get(*value)?,
                    ],
                ),
                LeanExprV1::Literal(LeanLiteralV1::Natural(n)) => {
                    hash("natural", &[n.as_bytes().to_vec()])
                }
                LeanExprV1::Literal(LeanLiteralV1::String(s)) => {
                    hash("string", &[s.as_bytes().to_vec()])
                }
                LeanExprV1::Metadata { value, data } => {
                    hash("metadata", &[get(*value)?, debug(data)])
                }
            };
            exprs.push(h);
        }
        Ok(Self { levels, exprs })
    }
    fn term(&self, r: LeanExprRef) -> Result<Vec<u8>, Refusal> {
        Ok(self
            .exprs
            .get(r.0 as usize)
            .ok_or(Refusal::Reference)?
            .to_vec())
    }
    fn record(&self, g: &NormalizedExportV1, id: usize) -> Result<Digest, Refusal> {
        let d = g.declarations.get(id).ok_or(Refusal::Reference)?;
        let kernel = match &d.kernel {
            LeanKernelFactsV1::Recursor {
                num_params,
                num_indices,
                num_motives,
                num_minors,
                rules,
                k,
                is_unsafe,
            } => {
                let mut p = vec![debug(&(
                    num_params,
                    num_indices,
                    num_motives,
                    num_minors,
                    k,
                    is_unsafe,
                ))];
                for r in rules.iter() {
                    p.push(qualified(&r.constructor).to_vec());
                    p.push(debug(&r.num_fields));
                    p.push(self.term(r.rhs)?);
                }
                hash("recursor-kernel", &p).to_vec()
            }
            other => debug(other),
        };
        let mut p = vec![
            debug(&d.declaration_kind),
            debug(&d.universe_parameters),
            self.term(d.declared_type)?,
            kernel,
            debug(&d.declaration_group),
            debug(&d.attributes),
            debug(&d.execution_status),
            debug(&d.transparency),
            debug(&d.instance_metadata),
            qualified(&d.qualified_name).to_vec(),
        ];
        if d.declaration_kind != LeanDeclarationKind::Theorem {
            if let Some(b) = d.body {
                p.push(self.term(b)?)
            } else {
                p.push(vec![]);
            }
        }
        Ok(hash("M2B-record-v1", &p))
    }
}
fn check_definition(g: &NormalizedExportV1, id: usize, e: Refusal) -> Result<(), Refusal> {
    let d = &g.declarations[id];
    if d.declaration_kind != LeanDeclarationKind::Definition
        || !matches!(
            d.kernel,
            LeanKernelFactsV1::Definition {
                safety: DefSafety::Safe,
                ..
            }
        )
    {
        return Err(e);
    }
    if matches!(&d.attributes,Provided::Present(a)if !a.is_empty())
        || matches!(d.execution_status,Provided::Present(x)if x!=LeanExecutionStatusV1::Safe)
    {
        return Err(Refusal::Override);
    }
    if let Some(group) = &d.declaration_group {
        if group.members.len() != 1 || group.members[0] != d.qualified_name {
            return Err(Refusal::MutualRecursion);
        }
    }
    Ok(())
}
fn is_const(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: LeanExprRef,
    n: &str,
    universes: &[u8],
) -> bool {
    matches!(constant(g,r),Ok((i,us))if g.declarations[i].qualified_name==LeanQualifiedName::from_dotted(n)&&us.len()==universes.len()&&us.iter().zip(universes).all(|(r,n)|c.levels.get(r.0 as usize)==Some(&level_number(*n))))
}
fn level_number(n: u8) -> Digest {
    let mut h = hash("zero", &[]);
    for _ in 0..n {
        h = hash("succ", &[h.to_vec()]);
    }
    h
}
fn is_nat(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef) -> bool {
    is_const(g, c, r, "Nat", &[])
}
/// `PProd.{1,1} Nat Nat`, exactly.
fn is_pair(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef) -> bool {
    matches!(spine(g,r),Ok((h,a))if is_const(g,c,h,"PProd",&[1,1])&&a.len()==2&&is_nat(g,c,a[0])&&is_nat(g,c,a[1]))
}
fn is_named(g: &NormalizedExportV1, id: usize, n: &str) -> bool {
    g.declarations[id].qualified_name == LeanQualifiedName::from_dotted(n)
}
/// Whether a term refers to the binder `k` levels out, through binders. Bounded by the export's own size.
fn mentions(g: &NormalizedExportV1, r: LeanExprRef, k: u64) -> Result<bool, Refusal> {
    let mut todo = vec![(r, k)];
    let mut seen = BTreeSet::new();
    while let Some((r, k)) = todo.pop() {
        if !seen.insert((r.0, k)) {
            continue;
        }
        require(seen.len() <= 4096, Refusal::Reference)?;
        match expr(g, r)? {
            LeanExprV1::Local { de_bruijn_index } if *de_bruijn_index == k => return Ok(true),
            LeanExprV1::App { function, argument } => {
                todo.extend([(*function, k), (*argument, k)])
            }
            LeanExprV1::Pi { binder, body } | LeanExprV1::Lambda { binder, body } => {
                todo.extend([(binder.binder_type, k), (*body, k + 1)])
            }
            LeanExprV1::Let {
                binder_type,
                value,
                body,
                ..
            } => todo.extend([(*binder_type, k), (*value, k), (*body, k + 1)]),
            LeanExprV1::Projection { value, .. } | LeanExprV1::Metadata { value, .. } => {
                todo.push((*value, k))
            }
            _ => (),
        }
    }
    Ok(false)
}

/// The trusted core models this profile relies on, asserted on the pinned reference records themselves: PProd is a
/// two-field structure with the constructor PProd.mk; PProd.fst and PProd.snd are exactly kernel projections 0 and 1;
/// Nat.rec is Nat's two-minor recursor; the instances are Add.mk Nat Nat.add, Mul.mk Nat Nat.mul and OfNat.mk Nat n n.
fn trust_model(p: &NormalizedExportV1, pc: &Canonical) -> Result<(), Refusal> {
    let model = |ok: bool| require(ok, Refusal::TrustModel);
    let pprod = LeanQualifiedName::from_dotted("PProd");
    let d = &p.declarations[named(p, "PProd")?];
    model(matches!(&d.kernel, LeanKernelFactsV1::InductiveType { num_params: 2, num_indices: 0, constructors, is_recursive: false, .. } if constructors.len() == 1 && constructors[0] == LeanQualifiedName::from_dotted("PProd.mk")))?;
    let d = &p.declarations[named(p, "PProd.mk")?];
    model(matches!(&d.kernel, LeanKernelFactsV1::Constructor { inductive, index: 0, num_params: 2, num_fields: 2, is_unsafe: false } if *inductive == pprod))?;
    for (n, field) in [("PProd.fst", 0u64), ("PProd.snd", 1)] {
        let d = &p.declarations[named(p, n)?];
        model(
            d.declaration_kind == LeanDeclarationKind::Definition
                && d.universe_parameters.len() == 2,
        )?;
        let mut b = d.body.ok_or(Refusal::TrustModel)?;
        for _ in 0..3 {
            let LeanExprV1::Lambda { body, .. } = expr(p, b)? else {
                return Err(Refusal::TrustModel);
            };
            b = *body;
        }
        let LeanExprV1::Projection {
            structure,
            field_index,
            value,
        } = expr(p, b)?
        else {
            return Err(Refusal::TrustModel);
        };
        model(name(p, *structure)? == pprod && *field_index == field && local(p, *value, 0))?;
    }
    let d = &p.declarations[named(p, "Nat.rec")?];
    model(matches!(&d.kernel, LeanKernelFactsV1::Recursor { num_params: 0, num_indices: 0, num_motives: 1, num_minors: 2, rules, k: false, is_unsafe: false } if rules.len() == 2 && rules[0].constructor == LeanQualifiedName::from_dotted("Nat.zero") && rules[0].num_fields == 0 && rules[1].constructor == LeanQualifiedName::from_dotted("Nat.succ") && rules[1].num_fields == 1))?;
    for (instance, class, op) in [
        ("instAddNat", "Add.mk", "Nat.add"),
        ("instMulNat", "Mul.mk", "Nat.mul"),
    ] {
        let d = &p.declarations[named(p, instance)?];
        let (h, a) = spine(p, d.body.ok_or(Refusal::TrustModel)?)?;
        model(
            is_const(p, pc, h, class, &[0])
                && a.len() == 2
                && is_nat(p, pc, a[0])
                && is_const(p, pc, a[1], op, &[]),
        )?;
    }
    let d = &p.declarations[named(p, "instOfNatNat")?];
    let LeanExprV1::Lambda { body, .. } = expr(p, d.body.ok_or(Refusal::TrustModel)?)? else {
        return Err(Refusal::TrustModel);
    };
    let (h, a) = spine(p, *body)?;
    model(
        is_const(p, pc, h, "OfNat.mk", &[0])
            && a.len() == 3
            && is_nat(p, pc, a[0])
            && local(p, a[1], 0)
            && local(p, a[2], 0),
    )
}

/// The pinned core table: the profile's named records and their complete dependency closure in the reference capture
/// (types, bodies, recursor rules, constructors and their inductives), each by its canonical record.
fn core_table(
    p: &NormalizedExportV1,
    pc: &Canonical,
) -> Result<BTreeMap<LeanQualifiedName, Digest>, Refusal> {
    let mut todo = RECURSION
        .iter()
        .chain(ADDITION.iter())
        .chain(MULTIPLICATION.iter())
        .map(|n| named(p, n))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = BTreeSet::new();
    let mut out = BTreeMap::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        let d = &p.declarations[id];
        out.insert(d.qualified_name.clone(), pc.record(p, id)?);
        let mut pending = vec![d.declared_type];
        pending.extend(d.body);
        let mut expressions = BTreeSet::new();
        match &d.kernel {
            LeanKernelFactsV1::Recursor { rules, .. } => {
                pending.extend(rules.iter().map(|r| r.rhs))
            }
            LeanKernelFactsV1::InductiveType { constructors, .. } => {
                for n in constructors.iter() {
                    todo.push(declaration(p, n)?);
                }
            }
            LeanKernelFactsV1::Constructor { inductive, .. } => {
                todo.push(declaration(p, inductive)?)
            }
            _ => (),
        }
        while let Some(r) = pending.pop() {
            if !expressions.insert(r.0) {
                continue;
            }
            match expr(p, r)? {
                LeanExprV1::Const { declaration: n, .. } => {
                    todo.push(declaration(p, &name(p, *n)?)?)
                }
                LeanExprV1::App { function, argument } => pending.extend([*function, *argument]),
                LeanExprV1::Pi { binder, body } | LeanExprV1::Lambda { binder, body } => {
                    pending.extend([binder.binder_type, *body])
                }
                LeanExprV1::Let {
                    binder_type,
                    value,
                    body,
                    ..
                } => pending.extend([*binder_type, *value, *body]),
                LeanExprV1::Projection {
                    structure, value, ..
                } => {
                    todo.push(declaration(p, &name(p, *structure)?)?);
                    pending.push(*value)
                }
                LeanExprV1::Metadata { value, .. } => pending.push(*value),
                _ => (),
            }
        }
    }
    Ok(out)
}
/// Every record reached from the root through types and non-theorem values, with projection structures.
fn closure(g: &NormalizedExportV1, root: usize) -> Result<BTreeSet<usize>, Refusal> {
    let mut ids = BTreeSet::new();
    let mut todo = vec![root];
    while let Some(id) = todo.pop() {
        if !ids.insert(id) {
            continue;
        }
        let d = g.declarations.get(id).ok_or(Refusal::Reference)?;
        let mut pending = vec![d.declared_type];
        if d.declaration_kind != LeanDeclarationKind::Theorem {
            pending.extend(d.body);
        }
        let mut seen = BTreeSet::new();
        while let Some(r) = pending.pop() {
            if !seen.insert(r.0) {
                continue;
            }
            match expr(g, r)? {
                LeanExprV1::Const { declaration: n, .. } => {
                    todo.push(declaration(g, &name(g, *n)?)?)
                }
                LeanExprV1::App { function, argument } => pending.extend([*function, *argument]),
                LeanExprV1::Pi { binder, body } | LeanExprV1::Lambda { binder, body } => {
                    pending.extend([binder.binder_type, *body])
                }
                LeanExprV1::Let {
                    binder_type,
                    value,
                    body,
                    ..
                } => pending.extend([*binder_type, *value, *body]),
                LeanExprV1::Projection {
                    structure, value, ..
                } => {
                    todo.push(declaration(g, &name(g, *structure)?)?);
                    pending.push(*value);
                }
                LeanExprV1::Metadata { value, .. } => pending.push(*value),
                _ => (),
            }
        }
    }
    Ok(ids)
}

type Custody = BTreeMap<String, BTreeMap<String, (String, String)>>;
/// Lean's side capture of the compiled environment: one `main` line, then per root its reached count and one line per
/// reached constant with its defining module and execution facts. A name with two different lines, a repeated root,
/// a count that differs from its lines or any other line refuses.
fn custody(text: &str) -> Result<Custody, Refusal> {
    let mut result: Custody = BTreeMap::new();
    let mut global = BTreeMap::new();
    let mut counts = BTreeMap::new();
    let mut main = false;
    for line in text.lines() {
        let w = line.split(' ').collect::<Vec<_>>();
        match w.as_slice() {
            ["CUSTODY", "main", _, "imported", n] => {
                require(!main && n.parse::<usize>().is_ok(), Refusal::Custody)?;
                main = true;
            }
            ["CUSTODY", "root", root, "reached", n] => {
                require(
                    counts
                        .insert(
                            root.to_string(),
                            n.parse::<usize>().map_err(|_| Refusal::Custody)?,
                        )
                        .is_none(),
                    Refusal::Custody,
                )?;
            }
            ["CUSTODY", root, n, "module", module, rest @ ..] => {
                let value = (module.to_string(), rest.join(" "));
                if let Some(old) = global.insert(n.to_string(), value.clone()) {
                    require(old == value, Refusal::Custody)?;
                }
                require(
                    result
                        .entry(root.to_string())
                        .or_default()
                        .insert(n.to_string(), value)
                        .is_none(),
                    Refusal::Custody,
                )?;
            }
            _ => return Err(Refusal::Custody),
        }
    }
    require(
        main && !counts.is_empty() && counts.len() == result.len(),
        Refusal::Custody,
    )?;
    for (root, n) in counts {
        require(
            result.get(&root).is_some_and(|m| m.len() == n),
            Refusal::Custody,
        )?;
    }
    Ok(result)
}
fn dotted(n: &LeanQualifiedName) -> String {
    n.segments
        .iter()
        .map(|s| match s {
            LeanNameSegmentV1::String(s) => s.to_string(),
            LeanNameSegmentV1::Numeric(n) => n.to_string(),
        })
        .collect::<Vec<_>>()
        .join(".")
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    Literal(i64),
    Index,
    First,
    Second,
    Add(Rc<Expression>, Rc<Expression>),
    Mul(Rc<Expression>, Rc<Expression>),
}
/// One admitted arithmetic node. A subterm the export shares is admitted once and shared, never expanded; each node
/// carries memoised sizes instead: `nesting`, the arithmetic levels below it (the 32-level source guard); `height`, the
/// parse nesting of its target text below its own node (an atom 0, a frame read `p0_field{p0_field{f,i},j}` 2); and
/// `bytes`, the exact length of its target text.
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(feature = "m5-test-work-meter"), derive(Clone))]
struct Expression {
    term: LeanExprRef,
    evidence: Vec<LeanExprRef>,
    kind: Term,
    nesting: usize,
    height: usize,
    bytes: u64,
}
// Test-feature equivalent of derive(Clone), additionally charging recursive clones if sharing regresses.
// With the diagnostic feature disabled, the original derived Clone implementation is retained.
#[cfg(feature = "m5-test-work-meter")]
impl Clone for Expression {
    fn clone(&self) -> Self {
        admission_work::clone_expression();
        Self {
            term: self.term,
            evidence: self.evidence.clone(),
            kind: self.kind.clone(),
            nesting: self.nesting,
            height: self.height,
            bytes: self.bytes,
        }
    }
}
/// `OfNat.ofNat.{0} Nat (lit k) (instOfNatNat (lit k))`, k within I64.
fn literal(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef) -> Result<Expression, Refusal> {
    let (h, a) = spine(g, r)?;
    require(
        is_const(g, c, h, "OfNat.ofNat", &[0]) && a.len() == 3 && is_nat(g, c, a[0]),
        Refusal::ArithmeticShape,
    )?;
    let LeanExprV1::Literal(LeanLiteralV1::Natural(digits)) = expr(g, a[1])? else {
        return Err(Refusal::ArithmeticShape);
    };
    let value = digits
        .parse::<i64>()
        .map_err(|_| Refusal::LiteralOverflow)?;
    require(value >= 0, Refusal::LiteralOverflow)?;
    let (ih, ia) = spine(g, a[2])?;
    require(
        is_const(g, c, ih, "instOfNatNat", &[]) && ia.len() == 1 && expr(g, ia[0])? == expr(g, a[1])?,
        Refusal::ArithmeticShape,
    )?;
    Ok(Expression {
        term: r,
        evidence: vec![h, a[0], a[1], ih, ia[0]],
        kind: Term::Literal(value),
        nesting: 0,
        height: 0,
        bytes: value.to_string().len() as u64,
    })
}
/// A component read of the old pair (#0 inside the successor minor); any other local is a foreign result binder.
fn component(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    field: u64,
    value: LeanExprRef,
    mut evidence: Vec<LeanExprRef>,
) -> Result<Expression, Refusal> {
    match expr(g, value)? {
        LeanExprV1::Local { de_bruijn_index: 0 } => {
            evidence.push(value);
            Ok(Expression {
                term: r,
                evidence,
                kind: if field == 0 { Term::First } else { Term::Second },
                nesting: 0,
                height: 2,
                bytes: (if field == 0 { FIRST } else { SECOND }).len() as u64,
            })
        }
        LeanExprV1::Local { .. } => Err(Refusal::ForeignRecursiveResult),
        _ => Err(Refusal::ArithmeticShape),
    }
}
/// B7 arithmetic over the successor minor's binders: the index `i` (#1), the old pair's components, literals, and
/// checked Nat addition and multiplication. Anything else refuses with its first unadmitted node. Memoised per export
/// node: a shared subterm is admitted once and shared, so admission never expands the export's DAG.
fn arithmetic(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: LeanExprRef,
    depth: usize,
    memo: &mut BTreeMap<u32, Rc<Expression>>,
) -> Result<Rc<Expression>, Refusal> {
    #[cfg(feature = "m5-test-work-meter")]
    admission_work::visit(r.0);
    require(depth <= 32, Refusal::ArithmeticShape)?;
    if let Some(e) = memo.get(&r.0) {
        // Its deepest node must lie within the source guard on this path too.
        require(depth + e.nesting <= 32, Refusal::ArithmeticShape)?;
        return Ok(e.clone());
    }
    #[cfg(feature = "m5-test-work-meter")]
    admission_work::process(r.0);
    let e = Rc::new(arithmetic_node(g, c, r, depth, memo)?);
    memo.insert(r.0, e.clone());
    Ok(e)
}
fn arithmetic_node(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: LeanExprRef,
    depth: usize,
    memo: &mut BTreeMap<u32, Rc<Expression>>,
) -> Result<Expression, Refusal> {
    match expr(g, r)? {
        LeanExprV1::Local { de_bruijn_index: 1 } => {
            return Ok(Expression {
                term: r,
                evidence: vec![],
                kind: Term::Index,
                nesting: 0,
                height: 2,
                bytes: INDEX.len() as u64,
            });
        }
        LeanExprV1::Local { de_bruijn_index: 0 } => return Err(Refusal::RecursiveResult),
        LeanExprV1::Local { .. } => return Err(Refusal::Binder),
        LeanExprV1::Projection {
            structure,
            field_index,
            value,
        } => {
            require(
                name(g, *structure)? == LeanQualifiedName::from_dotted("PProd") && *field_index < 2,
                Refusal::ArithmeticShape,
            )?;
            return component(g, r, *field_index, *value, vec![]);
        }
        LeanExprV1::Let { .. } => return Err(Refusal::Let),
        LeanExprV1::App { .. } => (),
        _ => return Err(Refusal::ArithmeticShape),
    }
    let (h, a) = spine(g, r)?;
    require(
        matches!(expr(g, h)?, LeanExprV1::Const { .. }),
        Refusal::ArithmeticShape,
    )?;
    let (id, _) = constant(g, h)?;
    if ["Nat.rec", "Nat.brecOn", "Nat.casesOn", "WellFounded.fix"]
        .iter()
        .any(|n| is_named(g, id, n))
    {
        return Err(Refusal::NestedRecursion);
    }
    if is_named(g, id, "PProd.fst") || is_named(g, id, "PProd.snd") {
        let field = u64::from(is_named(g, id, "PProd.snd"));
        require(
            is_const(g, c, h, if field == 0 { "PProd.fst" } else { "PProd.snd" }, &[1, 1])
                && a.len() == 3
                && is_nat(g, c, a[0])
                && is_nat(g, c, a[1]),
            Refusal::ArithmeticShape,
        )?;
        return component(g, r, field, a[2], vec![h, a[0], a[1]]);
    }
    if is_named(g, id, "OfNat.ofNat") {
        return literal(g, c, r);
    }
    let (op, inst, class) = if is_named(g, id, "HAdd.hAdd") {
        ("HAdd.hAdd", "instHAdd", "instAddNat")
    } else if is_named(g, id, "HMul.hMul") {
        ("HMul.hMul", "instHMul", "instMulNat")
    } else {
        return Err(Refusal::ArithmeticConstant);
    };
    require(
        is_const(g, c, h, op, &[0, 0, 0]) && a.len() == 6 && a[..3].iter().all(|r| is_nat(g, c, *r)),
        Refusal::ArithmeticShape,
    )?;
    let (ih, ia) = spine(g, a[3])?;
    require(
        is_const(g, c, ih, inst, &[0])
            && ia.len() == 2
            && is_nat(g, c, ia[0])
            && is_const(g, c, ia[1], class, &[]),
        Refusal::ArithmeticShape,
    )?;
    let left = arithmetic(g, c, a[4], depth + 1, memo)?;
    let right = arithmetic(g, c, a[5], depth + 1, memo)?;
    // `add{l,r}` or `mul{l,r}`: four bytes before, a comma, a closing brace.
    let (nesting, height) = (1 + left.nesting.max(right.nesting), 1 + left.height.max(right.height));
    let bytes = left.bytes.saturating_add(right.bytes).saturating_add(6);
    Ok(Expression {
        term: r,
        evidence: vec![h, a[0], a[1], a[2], ih, ia[0], ia[1]],
        kind: if op == "HAdd.hAdd" {
            Term::Add(left, right)
        } else {
            Term::Mul(left, right)
        },
        nesting,
        height,
        bytes,
    })
}
/// Exact checked evaluation of one update; every subterm stays a natural within I64.
fn evaluate(e: &Expression, index: i64, a: i64, b: i64, peak: &mut i64) -> Result<i64, Refusal> {
    #[cfg(feature = "m5-test-work-meter")]
    admission_work::expanded(false);
    let v = match &e.kind {
        Term::Literal(n) => *n,
        Term::Index => index,
        Term::First => a,
        Term::Second => b,
        Term::Add(x, y) => evaluate(x, index, a, b, peak)?
            .checked_add(evaluate(y, index, a, b, peak)?)
            .ok_or(Refusal::Range)?,
        Term::Mul(x, y) => evaluate(x, index, a, b, peak)?
            .checked_mul(evaluate(y, index, a, b, peak)?)
            .ok_or(Refusal::Range)?,
    };
    require(v >= 0, Refusal::Range)?;
    *peak = (*peak).max(v);
    Ok(v)
}
/// Every intermediate and final value for every n in the domain, before any link; both new components are computed
/// from the old state (a simultaneous update).
fn bounds(seeds: [i64; 2], next: &[Expression; 2], readout: Readout) -> Result<Bounds, Refusal> {
    let mut b = Bounds {
        first_max: seeds[0],
        second_max: seeds[1],
        intermediate_max: seeds[0].max(seeds[1]),
        output_max: 0,
    };
    for n in 0..=DOMAIN_MAX {
        let (mut x, mut y) = (seeds[0], seeds[1]);
        for index in 0..n {
            let nx = evaluate(&next[0], index, x, y, &mut b.intermediate_max)?;
            let ny = evaluate(&next[1], index, x, y, &mut b.intermediate_max)?;
            (x, y) = (nx, ny);
            b.first_max = b.first_max.max(x);
            b.second_max = b.second_max.max(y);
        }
        b.output_max = b.output_max.max(match readout {
            Readout::Pair => x.max(y),
            Readout::First => x,
            Readout::Second => y,
        });
    }
    Ok(b)
}
/// The emitted target's parse depth and exact byte length (`translate`'s text), from the memoised node values without
/// expanding a shared subterm. The root line's seeds are atoms at depth 4 or 5; the loop line's deepest fixed node is a
/// counter read's atom at depth 8; the two updates' nodes sit at depth 5.
fn envelope(readout: Readout, seeds: &[Expression; 2], next: &[Expression; 2]) -> (usize, u64) {
    let wrapper = if readout == Readout::Pair { 0 } else { "p0_field{".len() + ",0}".len() };
    let root = "fn{".len() + FUNCTION.len() + ",{".len() + ARGUMENT.len() + "},".len() + wrapper + LOOP.len()
        + "{{{".len() + ARGUMENT.len() + ",0},".len() + "{,}".len() + "}}".len() + "}\n".len();
    let step = "fn{".len() + LOOP.len() + ",{f},if{eq{".len() + FUEL.len() + ",0},".len() + "{,}".len() + FIRST.len()
        + SECOND.len() + ",".len() + LOOP.len() + "{{{sub{".len() + FUEL.len() + ",1},add{".len() + INDEX.len()
        + ",1}},".len() + "{,}".len() + "}}}}\n".len();
    let bytes = [&seeds[0], &seeds[1], &next[0], &next[1]]
        .iter()
        .fold((root + step) as u64, |n, e| n.saturating_add(e.bytes));
    (8usize.max(5 + next[0].height).max(5 + next[1].height), bytes)
}

struct Admission {
    root: usize,
    root_type: LeanExprRef,
    root_lambda: LeanExprRef,
    readout: Readout,
    selector: Option<(LeanExprRef, Vec<LeanExprRef>)>,
    recurrence: LeanExprRef,
    recurrence_evidence: Vec<LeanExprRef>,
    motive: LeanExprRef,
    major: LeanExprRef,
    zero_case: LeanExprRef,
    zero_evidence: Vec<LeanExprRef>,
    succ_case: LeanExprRef,
    succ_evidence: Vec<LeanExprRef>,
    seeds: [Expression; 2],
    next: [Expression; 2],
    target_depth: usize,
    target_bytes: u64,
    bounds: Bounds,
    records: Vec<Record>,
    core: Vec<CoreEntry>,
    module: String,
    context_sha256: Vec<Digest>,
}
fn motive(g: &NormalizedExportV1, c: &Canonical, m: LeanExprRef) -> Result<(), Refusal> {
    let (d, b) = lam(g, m, Refusal::Motive)?;
    require(is_nat(g, c, d), Refusal::Motive)?;
    if matches!(expr(g, b)?, LeanExprV1::Pi { .. }) {
        return Err(Refusal::FunctionValuedMotive);
    }
    if mentions(g, b, 0)? {
        return Err(Refusal::DependentMotive);
    }
    if is_pair(g, c, b) {
        return Ok(());
    }
    let (h, _) = spine(g, b)?;
    if matches!(constant(g, h), Ok((id, _)) if is_named(g, id, "PProd")) {
        Err(Refusal::HeterogeneousMotive)
    } else {
        Err(Refusal::Motive)
    }
}
/// The readout of a scalar root: an outer `PProd.fst`/`PProd.snd` application or a kernel projection of the recurrence.
fn selector(
    g: &NormalizedExportV1,
    c: &Canonical,
    body: LeanExprRef,
) -> Result<(Readout, Option<(LeanExprRef, Vec<LeanExprRef>)>, LeanExprRef), Refusal> {
    if let LeanExprV1::Projection {
        structure,
        field_index,
        value,
    } = expr(g, body)?
    {
        require(
            name(g, *structure)? == LeanQualifiedName::from_dotted("PProd") && *field_index < 2,
            Refusal::Selector,
        )?;
        let readout = if *field_index == 0 { Readout::First } else { Readout::Second };
        return Ok((readout, Some((body, vec![])), *value));
    }
    let (h, a) = spine(g, body)?;
    let readout = if is_const(g, c, h, "PProd.fst", &[1, 1]) {
        Readout::First
    } else if is_const(g, c, h, "PProd.snd", &[1, 1]) {
        Readout::Second
    } else {
        return Err(Refusal::Selector);
    };
    require(
        a.len() == 3 && is_nat(g, c, a[0]) && is_nat(g, c, a[1]),
        Refusal::Selector,
    )?;
    Ok((readout, Some((body, vec![h, a[0], a[1]])), a[2]))
}
/// The custody gate: Lean's side capture names every reached record of this root exactly, the root in the context's
/// module with safe computable facts, every other record in Lean's own `Init` modules. Returns the provenance records.
fn custody_gate(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: usize,
    reached: &BTreeSet<usize>,
    context: FreshModule<'_>,
) -> Result<Vec<Record>, Refusal> {
    let side = custody(context.custody)?;
    let block = side
        .get(&dotted(&g.declarations[r].qualified_name))
        .ok_or(Refusal::Custody)?;
    require(block.len() == reached.len(), Refusal::Custody)?;
    let mut display = BTreeSet::new();
    let mut records = Vec::new();
    for &id in reached {
        let d = &g.declarations[id];
        let rendered = dotted(&d.qualified_name);
        require(display.insert(rendered.clone()), Refusal::Custody)?;
        let (module, facts) = block.get(&rendered).ok_or(Refusal::Custody)?;
        if id == r {
            require(
                module == context.module
                    && facts.starts_with("kind definition safety=safe hints=")
                    && facts.ends_with(" levels 0 extern false implemented_by none noncomputable false"),
                Refusal::Custody,
            )?;
        } else {
            require(module.starts_with("Init."), Refusal::ForeignRecord)?;
        }
        records.push(Record {
            id,
            name: d.qualified_name.clone(),
            canonical_sha256: c.record(g, id)?,
            defining_module: module.clone(),
            execution_facts: facts.clone(),
        });
    }
    Ok(records)
}
fn admit(
    g: &NormalizedExportV1,
    r: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Admission, Refusal> {
    let c = Canonical::new(g)?;
    let context = context.ok_or(Refusal::UnknownExecutionContext)?;
    require(
        !context.module.is_empty() && !context.source.is_empty() && !context.olean.is_empty(),
        Refusal::UnknownExecutionContext,
    )?;
    require(
        context.lean_binary_sha256 == m2::LEAN_BINARY_SHA256
            && context.exporter_binary_sha256 == m2::EXPORTER_BINARY_SHA256,
        Refusal::Toolchain,
    )?;
    require(hex(&sha256(CORE_PIN)) == CORE_PIN_SHA, Refusal::CoreRecord)?;
    let p = normalize(&decode(CORE_PIN).map_err(|_| Refusal::CoreRecord)?);
    let pc = Canonical::new(&p)?;
    require(g.source_artifact == p.source_artifact, Refusal::Toolchain)?;
    trust_model(&p, &pc)?;
    let root = g.declarations.get(r).ok_or(Refusal::Root)?;
    check_definition(g, r, Refusal::Definition)?;
    require(root.universe_parameters.is_empty(), Refusal::Universe)?;
    // P1: one explicit Nat argument and a PProd.{1,1} Nat Nat (pair) or Nat (scalar) result.
    let (argument, codomain) = pi(g, root.declared_type, Refusal::NonNatArgument)?;
    require(is_nat(g, &c, argument), Refusal::NonNatArgument)?;
    require(
        !matches!(expr(g, codomain)?, LeanExprV1::Pi { .. }),
        Refusal::Arity,
    )?;
    let pair_result = is_pair(g, &c, codomain);
    require(pair_result || is_nat(g, &c, codomain), Refusal::Result)?;
    let root_lambda = root.body.ok_or(Refusal::Definition)?;
    let (binder, body) = lam(g, root_lambda, Refusal::NonNatArgument)?;
    require(is_nat(g, &c, binder), Refusal::NonNatArgument)?;
    // P2: the pair root returns the recurrence; a scalar root reads one component of it.
    let (readout, selector, recurrence) = if pair_result {
        (Readout::Pair, None, body)
    } else {
        selector(g, &c, body)?
    };
    // P3: Nat.rec.{1} applied to a constant pair motive, the zero and successor minors, and the root binder.
    let (h, a) = spine(g, recurrence)?;
    let (head, universes) = constant(g, h).map_err(|_| Refusal::Recursor)?;
    if is_named(g, head, "WellFounded.fix") {
        return Err(Refusal::WellFoundedRecursion);
    }
    if is_named(g, head, "Nat.brecOn") {
        return Err(Refusal::StructuralRecursion);
    }
    require(is_named(g, head, "Nat.rec") && a.len() == 4, Refusal::Recursor)?;
    require(
        universes.len() == 1 && c.levels.get(universes[0].0 as usize) == Some(&level_number(1)),
        Refusal::Universe,
    )?;
    motive(g, &c, a[0])?;
    require(local(g, a[3], 0), Refusal::Major)?;
    // P4: literal seeds.
    let (zh, za) = spine(g, a[1])?;
    require(
        is_const(g, &c, zh, "PProd.mk", &[1, 1])
            && za.len() == 4
            && is_nat(g, &c, za[0])
            && is_nat(g, &c, za[1]),
        Refusal::ZeroCase,
    )?;
    let seed = |r: LeanExprRef| -> Result<Expression, Refusal> {
        literal(g, &c, r).map_err(|e| {
            if e == Refusal::LiteralOverflow {
                e
            } else {
                Refusal::ZeroCase
            }
        })
    };
    let seeds = [seed(za[2])?, seed(za[3])?];
    // P5: fun (i : Nat) (p : PProd Nat Nat) => PProd.mk e1 e2, both over the old state.
    let (index_type, inner) = lam(g, a[2], Refusal::SuccessorCase)?;
    let (pair_type, step) = lam(g, inner, Refusal::SuccessorCase)?;
    let motive_applied = matches!(spine(g, pair_type), Ok((m, x)) if x.len() == 1 && local(g, x[0], 0) && matches!(lam(g, m, Refusal::Motive), Ok((d, b)) if is_nat(g, &c, d) && is_pair(g, &c, b)));
    require(
        is_nat(g, &c, index_type) && (is_pair(g, &c, pair_type) || motive_applied),
        Refusal::SuccessorCase,
    )?;
    let (sh, sa) = spine(g, step)?;
    require(
        is_const(g, &c, sh, "PProd.mk", &[1, 1])
            && sa.len() == 4
            && is_nat(g, &c, sa[0])
            && is_nat(g, &c, sa[1]),
        Refusal::SuccessorCase,
    )?;
    let mut memo = BTreeMap::new();
    let next = [
        (*arithmetic(g, &c, sa[2], 0, &mut memo)?).clone(),
        (*arithmetic(g, &c, sa[3], 0, &mut memo)?).clone(),
    ];
    // P5b (Claude A decision 2026-10-22): the emitted target fits the envelope, before any range evaluation, emission
    // or link.
    let (target_depth, target_bytes) = envelope(readout, &seeds, &next);
    require(
        target_depth <= TARGET_DEPTH && target_bytes <= TARGET_BYTES as u64,
        Refusal::Envelope,
    )?;
    // P6: the dependency closure lies within the pinned core table, record for record.
    let table = core_table(&p, &pc)?;
    let reached = closure(g, r)?;
    for &id in &reached {
        if id != r {
            require(
                table.contains_key(&g.declarations[id].qualified_name),
                Refusal::ForeignRecord,
            )?;
        }
    }
    let mut core = Vec::new();
    for (n, digest) in &table {
        let present_in_subject = match declaration(g, n) {
            Ok(id) => {
                require(c.record(g, id)? == *digest, Refusal::CoreRecord)?;
                true
            }
            Err(_) => false,
        };
        core.push(CoreEntry {
            name: n.clone(),
            record_sha256: *digest,
            present_in_subject,
        });
    }
    // P7: exact custody, then the exact range over the whole domain.
    let records = custody_gate(g, &c, r, &reached, context)?;
    let values = [seed_value(&seeds[0]), seed_value(&seeds[1])];
    let bounds = bounds(values, &next, readout)?;
    Ok(Admission {
        root: r,
        root_type: root.declared_type,
        root_lambda,
        readout,
        selector,
        recurrence,
        recurrence_evidence: vec![h],
        motive: a[0],
        major: a[3],
        zero_case: a[1],
        zero_evidence: vec![zh, za[0], za[1]],
        succ_case: a[2],
        succ_evidence: vec![index_type, pair_type, sh, sa[0], sa[1]],
        seeds,
        next,
        target_depth,
        target_bytes,
        bounds,
        records,
        core,
        module: context.module.to_string(),
        context_sha256: vec![
            sha256(context.source.as_bytes()),
            sha256(context.olean),
            sha256(context.custody.as_bytes()),
        ],
    })
}
fn seed_value(e: &Expression) -> i64 {
    match e.kind {
        Term::Literal(n) => n,
        _ => 0,
    }
}
fn map(term: LeanExprRef, rule: Rule, start: usize, end: usize, slot: &[u8]) -> Mapping {
    Mapping {
        term,
        rule,
        start,
        end,
        slot: slot.to_vec(),
    }
}
fn receipt(a: &Admission, text: &str, mut mappings: Vec<Mapping>) -> Receipt {
    mappings.sort();
    Receipt {
        version: 9,
        root: a.root,
        readout: a.readout,
        canonical_form: "M2B framed Merkle v1; typed names, binder modes, metadata, full kernel RHSs; alpha hints omitted".into(),
        trust_choice: "Pinned kernel records of Nat, Nat.rec, PProd, PProd.mk, PProd.fst, PProd.snd and the B7 literal, addition and multiplication chains from the M5 reference capture, plus the Lean and exporter bytes. PProd.fst and PProd.snd are read as fields 0 and 1 because their pinned records are kernel projections; Nat.rec.{1} with a constant PProd motive is a countdown iteration; Nat.add and Nat.mul map to checked I64 arithmetic over the exact pre-link range. Core models and proofs are never translated. The subject is admitted by checked shape; its source, olean and custody bytes are bound as provenance and never compared with an installed answer.".into(),
        module: a.module.clone(),
        context_sha256: a.context_sha256.clone(),
        tool_sha256: vec![
            m2::LEAN_BINARY_SHA256.into(),
            m2::EXPORTER_BINARY_SHA256.into(),
        ],
        core_capture_sha256: CORE_PIN_SHA.into(),
        records: a.records.clone(),
        core: a.core.clone(),
        seeds: [seed_value(&a.seeds[0]), seed_value(&a.seeds[1])],
        domain: [0, DOMAIN_MAX],
        bounds: a.bounds,
        target_depth: a.target_depth as u64,
        target_bytes: a.target_bytes,
        argument_order: vec!["n".into()],
        abi_order: vec![
            "Borrowed EnvironmentRef env".into(),
            "Trivial I64 n".into(),
        ],
        loop_abi_order: vec![
            "Borrowed EnvironmentRef env".into(),
            "Trivial I64 remaining".into(),
            "Trivial I64 index".into(),
            "Trivial I64 a".into(),
            "Trivial I64 b".into(),
        ],
        result_order: match a.readout {
            Readout::Pair => vec!["a".into(), "b".into()],
            Readout::First => vec!["a".into()],
            Readout::Second => vec!["b".into()],
        },
        target_sha256: sha256(text.as_bytes()),
        mappings,
    }
}
fn emit_expression(e: &Expression, out: &mut String, maps: &mut Vec<Mapping>) {
    #[cfg(feature = "m5-test-work-meter")]
    admission_work::expanded(true);
    let start = out.len();
    let (rule, slot) = match &e.kind {
        Term::Literal(n) => {
            out.push_str(&n.to_string());
            (Rule::Literal, &[][..])
        }
        Term::Index => {
            out.push_str(INDEX);
            (Rule::Index, &[0, 1][..])
        }
        Term::First => {
            out.push_str(FIRST);
            (Rule::First, &[1, 0][..])
        }
        Term::Second => {
            out.push_str(SECOND);
            (Rule::Second, &[1, 1][..])
        }
        Term::Add(l, r) | Term::Mul(l, r) => {
            out.push_str(if matches!(e.kind, Term::Add(..)) {
                "add{"
            } else {
                "mul{"
            });
            emit_expression(l, out, maps);
            out.push(',');
            emit_expression(r, out, maps);
            out.push('}');
            (Rule::Arithmetic, &[][..])
        }
    };
    maps.push(map(e.term, rule, start, out.len(), slot));
    for r in &e.evidence {
        maps.push(map(*r, Rule::Evidence, start, out.len(), slot));
    }
}
fn spans(maps: &mut Vec<Mapping>, rule: Rule, term: LeanExprRef, evidence: &[LeanExprRef], start: usize, end: usize, slot: &[u8]) {
    maps.push(map(term, rule, start, end, slot));
    for r in evidence {
        maps.push(map(*r, Rule::Evidence, start, end, slot));
    }
}
pub fn translate(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Translation, Refusal> {
    let a = admit(g, root, context)?;
    let mut maps = Vec::new();
    let mut out = format!("fn{{{FUNCTION},{{{ARGUMENT}}},");
    let core_start = out.len();
    if a.readout != Readout::Pair {
        out.push_str("p0_field{");
    }
    let call_start = out.len();
    out.push_str(LOOP);
    out.push_str("{{{");
    let input = out.len();
    out.push_str(ARGUMENT);
    let input_end = out.len();
    out.push_str(",0},");
    let seeds_start = out.len();
    out.push('{');
    emit_expression(&a.seeds[0], &mut out, &mut maps);
    out.push(',');
    emit_expression(&a.seeds[1], &mut out, &mut maps);
    out.push('}');
    let seeds_end = out.len();
    out.push_str("}}");
    let call_end = out.len();
    if a.readout != Readout::Pair {
        out.push_str(if a.readout == Readout::First { ",0}" } else { ",1}" });
    }
    let core_end = out.len();
    out.push('}');
    let root_end = out.len();
    out.push('\n');
    let loop_start = out.len();
    out.push_str(&format!("fn{{{LOOP},{{f}},if{{eq{{"));
    let fuel = out.len();
    out.push_str(FUEL);
    let fuel_end = out.len();
    out.push_str(",0},");
    let exit = out.len();
    out.push_str(&format!("{{{FIRST},{SECOND}}}"));
    let exit_end = out.len();
    out.push(',');
    out.push_str(LOOP);
    out.push_str("{{{sub{");
    out.push_str(FUEL);
    out.push_str(",1},add{");
    let index = out.len();
    out.push_str(INDEX);
    let index_end = out.len();
    out.push_str(",1}},");
    let next_start = out.len();
    out.push('{');
    emit_expression(&a.next[0], &mut out, &mut maps);
    out.push(',');
    emit_expression(&a.next[1], &mut out, &mut maps);
    out.push('}');
    let next_end = out.len();
    out.push_str("}}}}");
    let loop_end = out.len();
    out.push('\n');
    let total = out.len();
    // The text is exactly the admitted envelope's.
    require(total as u64 == a.target_bytes, Refusal::Target)?;
    spans(&mut maps, Rule::Root, a.root_lambda, &[], 0, total, &[]);
    spans(&mut maps, Rule::Signature, a.root_type, &[], 0, root_end, &[]);
    if let Some((term, evidence)) = &a.selector {
        spans(&mut maps, Rule::Selector, *term, evidence, core_start, core_end, &[]);
    }
    spans(&mut maps, Rule::Recurrence, a.recurrence, &a.recurrence_evidence, call_start, call_end, &[]);
    spans(&mut maps, Rule::Motive, a.motive, &[], loop_start, loop_end, &[]);
    spans(&mut maps, Rule::Major, a.major, &[], input, input_end, &[0, 0]);
    spans(&mut maps, Rule::FuelSlot, a.major, &[], fuel, fuel_end, &[0, 0]);
    spans(&mut maps, Rule::ZeroCase, a.zero_case, &a.zero_evidence, seeds_start, seeds_end, &[]);
    spans(&mut maps, Rule::SuccessorCase, a.succ_case, &a.succ_evidence, next_start, next_end, &[]);
    spans(&mut maps, Rule::IndexSlot, a.succ_case, &[], index, index_end, &[0, 1]);
    spans(&mut maps, Rule::Exit, a.recurrence, &[], exit, exit_end, &[1]);
    let receipt = receipt(&a, &out, maps);
    Ok(Translation {
        source: out,
        receipt,
    })
}

/// Re-admits the source, then parses and checks the target independently of the emitter, rebuilding every mapping
/// from the parsed nodes and the admitted record terms, and finally the complete receipt.
pub fn check(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
    t: &Translation,
) -> Result<Checked, Refusal> {
    let a = admit(g, root, context)?;
    require(
        t.source.len() <= TARGET_BYTES && t.source.len() as u64 == a.target_bytes,
        Refusal::Target,
    )?;
    let maps = target(&a, &t.source).map_err(|_| Refusal::Target)?;
    require(t.receipt == receipt(&a, &t.source, maps), Refusal::Receipt)?;
    Ok(Checked {
        readout: a.readout,
        bounds: a.bounds,
        domain_max: DOMAIN_MAX,
    })
}
fn target(a: &Admission, text: &str) -> Result<Vec<Mapping>, m2::Refusal> {
    use crate::m2::{atom, field, parse, shape};
    let mut cursor = 0;
    let f = parse(text, &mut cursor, 0)?;
    if text.as_bytes().get(cursor) != Some(&b'\n') {
        return Err(m2::Refusal::SourceOutputMismatch);
    }
    cursor += 1;
    let l = parse(text, &mut cursor, 0)?;
    if text.as_bytes().get(cursor) != Some(&b'\n') || cursor + 1 != text.len() {
        return Err(m2::Refusal::SourceOutputMismatch);
    }
    let fa = shape(&f, "fn", 3)?;
    atom(&fa[0], FUNCTION)?;
    atom(&shape(&fa[1], "", 1)?[0], ARGUMENT)?;
    let mut maps = Vec::new();
    let call = match a.readout {
        Readout::Pair => &fa[2],
        Readout::First | Readout::Second => {
            let s = shape(&fa[2], "p0_field", 2)?;
            atom(&s[1], if a.readout == Readout::First { "0" } else { "1" })?;
            if let Some((term, evidence)) = &a.selector {
                spans(&mut maps, Rule::Selector, *term, evidence, fa[2].start, fa[2].end, &[]);
            }
            &s[0]
        }
    };
    let init = shape(call, LOOP, 1)?;
    let frame = shape(&init[0], "", 2)?;
    let counters = shape(&frame[0], "", 2)?;
    atom(&counters[0], ARGUMENT)?;
    atom(&counters[1], "0")?;
    let seeds = shape(&frame[1], "", 2)?;
    let la = shape(&l, "fn", 3)?;
    atom(&la[0], LOOP)?;
    atom(&shape(&la[1], "", 1)?[0], "f")?;
    let branch = shape(&la[2], "if", 3)?;
    let eq = shape(&branch[0], "eq", 2)?;
    field(&eq[0], &[0, 0])?;
    atom(&eq[1], "0")?;
    let exit = shape(&branch[1], "", 2)?;
    field(&exit[0], &[1, 0])?;
    field(&exit[1], &[1, 1])?;
    let again = shape(&branch[2], LOOP, 1)?;
    let next = shape(&again[0], "", 2)?;
    let counters_next = shape(&next[0], "", 2)?;
    let sub = shape(&counters_next[0], "sub", 2)?;
    field(&sub[0], &[0, 0])?;
    atom(&sub[1], "1")?;
    let add = shape(&counters_next[1], "add", 2)?;
    field(&add[0], &[0, 1])?;
    atom(&add[1], "1")?;
    let state = shape(&next[1], "", 2)?;
    spans(&mut maps, Rule::Root, a.root_lambda, &[], 0, text.len(), &[]);
    spans(&mut maps, Rule::Signature, a.root_type, &[], f.start, f.end, &[]);
    spans(&mut maps, Rule::Recurrence, a.recurrence, &a.recurrence_evidence, call.start, call.end, &[]);
    spans(&mut maps, Rule::Motive, a.motive, &[], l.start, l.end, &[]);
    spans(&mut maps, Rule::Major, a.major, &[], counters[0].start, counters[0].end, &[0, 0]);
    spans(&mut maps, Rule::FuelSlot, a.major, &[], eq[0].start, eq[0].end, &[0, 0]);
    spans(&mut maps, Rule::ZeroCase, a.zero_case, &a.zero_evidence, frame[1].start, frame[1].end, &[]);
    spans(&mut maps, Rule::SuccessorCase, a.succ_case, &a.succ_evidence, next[1].start, next[1].end, &[]);
    spans(&mut maps, Rule::IndexSlot, a.succ_case, &[], add[0].start, add[0].end, &[0, 1]);
    spans(&mut maps, Rule::Exit, a.recurrence, &[], branch[1].start, branch[1].end, &[1]);
    // Iterative lockstep over the admitted record terms and the parsed target nodes, separate from the emitter.
    let mut todo = vec![
        (&a.seeds[0], &seeds[0]),
        (&a.seeds[1], &seeds[1]),
        (&a.next[0], &state[0]),
        (&a.next[1], &state[1]),
    ];
    while let Some((e, n)) = todo.pop() {
        let (rule, slot) = match &e.kind {
            Term::Literal(value) => {
                atom(n, &value.to_string())?;
                (Rule::Literal, &[][..])
            }
            Term::Index => {
                field(n, &[0, 1])?;
                (Rule::Index, &[0, 1][..])
            }
            Term::First => {
                field(n, &[1, 0])?;
                (Rule::First, &[1, 0][..])
            }
            Term::Second => {
                field(n, &[1, 1])?;
                (Rule::Second, &[1, 1][..])
            }
            Term::Add(left, right) | Term::Mul(left, right) => {
                let args = shape(
                    n,
                    if matches!(e.kind, Term::Add(..)) {
                        "add"
                    } else {
                        "mul"
                    },
                    2,
                )?;
                todo.extend([(left.as_ref(), &args[0]), (right.as_ref(), &args[1])]);
                (Rule::Arithmetic, &[][..])
            }
        };
        spans(&mut maps, rule, e.term, &e.evidence, n.start, n.end, slot);
    }
    Ok(maps)
}

/// Canonical decimal naturals only, refused before link outside the admitted domain.
pub fn input(checked: Checked, s: &str) -> Result<i64, Refusal> {
    require(
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0')),
        Refusal::InvalidInput,
    )?;
    let n = s.parse::<i64>().map_err(|_| Refusal::OutOfDomain)?;
    input_i64(checked, n)
}
pub fn input_i64(checked: Checked, n: i64) -> Result<i64, Refusal> {
    require((0..=checked.domain_max).contains(&n), Refusal::OutOfDomain)?;
    Ok(n)
}
