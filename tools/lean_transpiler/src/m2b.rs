//! M2-B / CONTRACT v4 experiment. Bounded primitive recursion, not general Lean.
pub use crate::m2::FreshModule;
use crate::{
    m2,
    ndjson::{DefSafety, decode},
    normalized::*,
};
use master_graph_types::canonical::sha256;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Reference,
    Root,
    Definition,
    Override,
    Toolchain,
    NonNatArgument,
    MutualRecursion,
    WellFoundedRecursion,
    Recursor,
    Universe,
    Motive,
    Major,
    Auxiliary,
    Matcher,
    ZeroCase,
    SuccessorCase,
    RecursiveResult,
    ArithmeticConstant,
    ArithmeticShape,
    LiteralOverflow,
    CoreRecord,
    FreshSource,
    UnknownExecutionContext,
    Profile,
    InvalidInput,
    OutOfDomain,
    Target,
    Receipt,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "M2B::{self:?}")
    }
}
impl std::error::Error for Refusal {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Fact,
    SumTo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    profile: Profile,
    input_max: i64,
    output_max: i64,
}
impl Checked {
    pub fn profile(self) -> Profile {
        self.profile
    }
    pub fn input_max(self) -> i64 {
        self.input_max
    }
    pub fn output_max(self) -> i64 {
        self.output_max
    }
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Root,
    Signature,
    Motive,
    Auxiliary,
    Matcher,
    ZeroCase,
    SuccessorCase,
    Major,
    FuelSlot,
    IndexSlot,
    AccumulatorSlot,
    Literal,
    Arithmetic,
    Evidence,
    Index,
    Accumulator,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mapping {
    pub term: LeanExprRef,
    pub rule: Rule,
    pub start: usize,
    pub end: usize,
    pub slot: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreEntry {
    pub name: LeanQualifiedName,
    pub record_sha256: [u8; 32],
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub version: u8,
    pub root: usize,
    pub auxiliary: usize,
    pub matcher: usize,
    pub checked: Checked,
    pub canonical_form: String,
    pub trust_choice: String,
    pub lean_binary_sha256: String,
    pub exporter_binary_sha256: String,
    pub capture_sha256: String,
    pub core: Vec<CoreEntry>,
    pub mappings: Vec<Mapping>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub source: String,
    pub receipt: Receipt,
}
const PIN: &[u8] = include_bytes!("../tests/fixtures/m2b/fact.ndjson");
const MODULE: &str = include_str!("../tests/fixtures/m2b/MilestoneBC.lean");
const PIN_SHA: &str = "f74642ea430f35cbb78a04c2774864d6ae65f4d589e31ba603ef35575e84fe49";
const RECURSION: &[&str] = &[
    "Nat",
    "Nat.zero",
    "Nat.succ",
    "Nat.rec",
    "Nat.casesOn",
    "Nat.below",
    "Nat.brecOn",
    "Nat.brecOn.go",
    "PProd",
    "PProd.mk",
    "PUnit",
    "PUnit.unit",
    "Unit",
    "Unit.unit",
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

/// Canonical v1: length-framed, typed, bottom-up DAG hashes. Export indices and
/// alpha binder hints are absent. Binder modes, nondep, mdata and typed name
/// segments remain. Definition bodies and all recursor RHSs are included.
struct Canonical {
    levels: Vec<Digest>,
    exprs: Vec<Digest>,
}
impl Canonical {
    fn new(g: &NormalizedExportV1) -> Result<Self, Refusal> {
        if g.exprs.len() > 4096
            || g.names.entries.len() > 8192
            || g.levels.len() > 256
            || g.declarations.len() > 128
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
    fn record(
        &self,
        g: &NormalizedExportV1,
        id: usize,
        with_name: bool,
    ) -> Result<Digest, Refusal> {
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
        let group = if with_name {
            debug(&d.declaration_group)
        } else {
            if let Some(x) = &d.declaration_group {
                if x.members.len() != 1 || x.members[0] != d.qualified_name {
                    return Err(Refusal::Matcher);
                }
            }
            debug(
                &d.declaration_group
                    .as_ref()
                    .map(|x| (x.members.len(), x.ordinal)),
            )
        };
        let mut p = vec![
            debug(&d.declaration_kind),
            debug(&d.universe_parameters),
            self.term(d.declared_type)?,
            kernel,
            group,
            debug(&d.attributes),
            debug(&d.execution_status),
            debug(&d.transparency),
            debug(&d.instance_metadata),
        ];
        if with_name {
            p.push(qualified(&d.qualified_name).to_vec());
        }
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
fn motive(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef) -> bool {
    matches!(lam(g,r,Refusal::Motive),Ok((d,b))if is_nat(g,c,d)&&is_nat(g,c,b))
}
fn below(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef) -> Option<LeanExprRef> {
    let (h, a) = spine(g, r).ok()?;
    if is_const(g, c, h, "Nat.below", &[1]) && a.len() == 2 && motive(g, c, a[0]) {
        Some(a[1])
    } else {
        None
    }
}

#[derive(Clone)]
struct Arithmetic {
    term: LeanExprRef,
    evidence: Vec<LeanExprRef>,
    kind: ArithmeticKind,
}
#[derive(Clone)]
enum ArithmeticKind {
    Literal(i64),
    Index,
    Accumulator,
    Add(Box<Arithmetic>, Box<Arithmetic>),
    Mul(Box<Arithmetic>, Box<Arithmetic>),
}
fn arithmetic(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: LeanExprRef,
    step: bool,
    depth: usize,
) -> Result<Arithmetic, Refusal> {
    if depth > 32 {
        return Err(Refusal::ArithmeticShape);
    }
    if let LeanExprV1::Local { de_bruijn_index } = expr(g, r)? {
        return if step && *de_bruijn_index == 1 {
            Ok(Arithmetic {
                term: r,
                evidence: vec![],
                kind: ArithmeticKind::Index,
            })
        } else {
            Err(Refusal::RecursiveResult)
        };
    }
    if let LeanExprV1::Projection {
        structure,
        field_index,
        value,
    } = expr(g, r)?
    {
        return if step
            && *field_index == 0
            && name(g, *structure)? == LeanQualifiedName::from_dotted("PProd")
            && local(g, *value, 0)
        {
            Ok(Arithmetic {
                term: r,
                evidence: vec![*value],
                kind: ArithmeticKind::Accumulator,
            })
        } else {
            Err(Refusal::RecursiveResult)
        };
    }
    let (h, a) = spine(g, r)?;
    let (id, _) = constant(g, h)?;
    let n = &g.declarations[id].qualified_name;
    if n == &LeanQualifiedName::from_dotted("OfNat.ofNat") {
        if !is_const(g, c, h, "OfNat.ofNat", &[0]) || a.len() != 3 || !is_nat(g, c, a[0]) {
            return Err(Refusal::ArithmeticShape);
        }
        let LeanExprV1::Literal(LeanLiteralV1::Natural(digits)) = expr(g, a[1])? else {
            return Err(Refusal::ArithmeticShape);
        };
        let value = digits
            .parse::<i64>()
            .map_err(|_| Refusal::LiteralOverflow)?;
        if value < 0 {
            return Err(Refusal::LiteralOverflow);
        }
        let (ih, ia) = spine(g, a[2])?;
        if !is_const(g, c, ih, "instOfNatNat", &[])
            || ia.len() != 1
            || expr(g, ia[0])? != expr(g, a[1])?
        {
            return Err(Refusal::ArithmeticShape);
        }
        return Ok(Arithmetic {
            term: r,
            evidence: vec![h, a[0], a[1], ih, ia[0]],
            kind: ArithmeticKind::Literal(value),
        });
    }
    let (op, inst, class) = if n == &LeanQualifiedName::from_dotted("HAdd.hAdd") {
        ("HAdd.hAdd", "instHAdd", "instAddNat")
    } else if n == &LeanQualifiedName::from_dotted("HMul.hMul") {
        ("HMul.hMul", "instHMul", "instMulNat")
    } else {
        return Err(Refusal::ArithmeticConstant);
    };
    if !is_const(g, c, h, op, &[0, 0, 0])
        || a.len() != 6
        || !a[..3].iter().all(|r| is_nat(g, c, *r))
    {
        return Err(Refusal::ArithmeticShape);
    }
    let (ih, ia) = spine(g, a[3])?;
    if !is_const(g, c, ih, inst, &[0])
        || ia.len() != 2
        || !is_nat(g, c, ia[0])
        || !is_const(g, c, ia[1], class, &[])
    {
        return Err(Refusal::ArithmeticShape);
    }
    let l = Box::new(arithmetic(g, c, a[4], step, depth + 1)?);
    let rr = Box::new(arithmetic(g, c, a[5], step, depth + 1)?);
    Ok(Arithmetic {
        term: r,
        evidence: vec![h, a[0], a[1], a[2], ih, ia[0], ia[1]],
        kind: if op == "HAdd.hAdd" {
            ArithmeticKind::Add(l, rr)
        } else {
            ArithmeticKind::Mul(l, rr)
        },
    })
}
fn profile(z: &Arithmetic, s: &Arithmetic) -> Result<Checked, Refusal> {
    let increment = |a: &Arithmetic| matches!(&a.kind,ArithmeticKind::Add(l,r)if matches!(l.kind,ArithmeticKind::Index)&&matches!(r.kind,ArithmeticKind::Literal(1)));
    match (&z.kind, &s.kind) {
        (ArithmeticKind::Literal(1), ArithmeticKind::Mul(l, r))
            if increment(l) && matches!(r.kind, ArithmeticKind::Accumulator) =>
        {
            Ok(Checked {
                profile: Profile::Fact,
                input_max: 20,
                output_max: 2_432_902_008_176_640_000,
            })
        }
        (ArithmeticKind::Literal(0), ArithmeticKind::Add(l, r))
            if increment(l) && matches!(r.kind, ArithmeticKind::Accumulator) =>
        {
            Ok(Checked {
                profile: Profile::SumTo,
                input_max: 255,
                output_max: 32_640,
            })
        }
        _ => Err(Refusal::Profile),
    }
}
fn core_table(
    g: &NormalizedExportV1,
    c: &Canonical,
    p: &NormalizedExportV1,
    pc: &Canonical,
    profile: Profile,
) -> Result<Vec<CoreEntry>, Refusal> {
    let mut todo = RECURSION
        .iter()
        .chain(ADDITION.iter())
        .map(|n| named(g, n))
        .collect::<Result<Vec<_>, _>>()?;
    if profile == Profile::Fact {
        for n in MULTIPLICATION {
            todo.push(named(g, n)?);
        }
    }
    let mut seen = BTreeSet::new();
    let mut out = BTreeMap::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        let d = &g.declarations[id];
        let other = declaration(p, &d.qualified_name).map_err(|_| Refusal::CoreRecord)?;
        let digest = c.record(g, id, true)?;
        if digest != pc.record(p, other, true)? {
            return Err(Refusal::CoreRecord);
        }
        out.insert(d.qualified_name.clone(), digest);
        let mut pending = vec![d.declared_type];
        pending.extend(d.body);
        let mut expressions = BTreeSet::new();
        match &d.kernel {
            LeanKernelFactsV1::Recursor { rules, .. } => {
                pending.extend(rules.iter().map(|r| r.rhs))
            }
            LeanKernelFactsV1::InductiveType { constructors, .. } => {
                for n in constructors.iter() {
                    todo.push(declaration(g, n)?);
                }
            }
            LeanKernelFactsV1::Constructor { inductive, .. } => {
                todo.push(declaration(g, inductive)?)
            }
            _ => (),
        }
        while let Some(r) = pending.pop() {
            if !expressions.insert(r.0) {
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
                    pending.push(*value)
                }
                LeanExprV1::Metadata { value, .. } => pending.push(*value),
                _ => (),
            }
        }
    }
    Ok(out
        .into_iter()
        .map(|(name, record_sha256)| CoreEntry {
            name,
            record_sha256,
        })
        .collect())
}
struct Admission {
    root_type: LeanExprRef,
    root_lambda: LeanExprRef,
    motive: LeanExprRef,
    major: LeanExprRef,
    auxiliary: usize,
    auxiliary_body: LeanExprRef,
    matcher: usize,
    matcher_body: LeanExprRef,
    zero_case: LeanExprRef,
    succ_case: LeanExprRef,
    start: Arithmetic,
    step: Arithmetic,
    checked: Checked,
    core: Vec<CoreEntry>,
}
fn admit(
    g: &NormalizedExportV1,
    r: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Admission, Refusal> {
    let c = Canonical::new(g)?;
    let p = normalize(&decode(PIN).map_err(|_| Refusal::CoreRecord)?);
    let pc = Canonical::new(&p)?;
    if g.source_artifact != p.source_artifact {
        return Err(Refusal::Toolchain);
    }
    let root = g.declarations.get(r).ok_or(Refusal::Root)?;
    check_definition(g, r, Refusal::Definition)?;
    if !root.universe_parameters.is_empty() {
        return Err(Refusal::Universe);
    }
    let (d, co) = pi(g, root.declared_type, Refusal::NonNatArgument)?;
    if !is_nat(g, &c, d) || !is_nat(g, &c, co) {
        return Err(Refusal::NonNatArgument);
    }
    let root_lambda = root.body.ok_or(Refusal::Definition)?;
    let (t, body) = lam(g, root_lambda, Refusal::NonNatArgument)?;
    if !is_nat(g, &c, t) {
        return Err(Refusal::NonNatArgument);
    }
    let (h, a) = spine(g, body)?;
    let (id, us) = constant(g, h)?;
    let hn = &g.declarations[id].qualified_name;
    if hn == &LeanQualifiedName::from_dotted("WellFounded.fix") {
        return Err(Refusal::WellFoundedRecursion);
    }
    if hn != &LeanQualifiedName::from_dotted("Nat.brecOn") {
        return Err(Refusal::Recursor);
    }
    if us.len() != 1 || c.levels[us[0].0 as usize] != level_number(1) {
        return Err(Refusal::Universe);
    }
    if a.len() != 3 {
        return Err(Refusal::Recursor);
    }
    if !motive(g, &c, a[0]) {
        return Err(Refusal::Motive);
    }
    if !local(g, a[1], 0) {
        return Err(Refusal::Major);
    }
    let (aux, fu) = constant(g, a[2]).map_err(|_| Refusal::Auxiliary)?;
    let f = &g.declarations[aux];
    check_definition(g, aux, Refusal::Auxiliary)?;
    if !fu.is_empty() || !f.universe_parameters.is_empty() {
        return Err(Refusal::Auxiliary);
    }
    let (ft, fr) = pi(g, f.declared_type, Refusal::Auxiliary)?;
    let (fb, fo) = pi(g, fr, Refusal::Auxiliary)?;
    if !is_nat(g, &c, ft) || !is_nat(g, &c, fo) || !below(g, &c, fb).is_some_and(|x| local(g, x, 0))
    {
        return Err(Refusal::Auxiliary);
    }
    let fbody = f.body.ok_or(Refusal::Auxiliary)?;
    let (fx, fi) = lam(g, fbody, Refusal::Auxiliary)?;
    let (fbelow, fe) = lam(g, fi, Refusal::Auxiliary)?;
    if !is_nat(g, &c, fx) || !below(g, &c, fbelow).is_some_and(|x| local(g, x, 0)) {
        return Err(Refusal::Auxiliary);
    }
    let (mh, ma) = spine(g, fe)?;
    let (mid, mu) = constant(g, mh).map_err(|_| Refusal::Matcher)?;
    if mu.len() != 1 || c.levels[mu[0].0 as usize] != level_number(1) || ma.len() != 5 {
        return Err(Refusal::Matcher);
    }
    let m = &g.declarations[mid];
    check_definition(g, mid, Refusal::Matcher)?;
    let known = named(&p, "LeanLoomM2.fact.match_1")?;
    if m.universe_parameters.len() != 1
        || c.record(g, mid, false)? != pc.record(&p, known, false)?
    {
        return Err(Refusal::Matcher);
    }
    let (mt, mb) = lam(g, ma[0], Refusal::Matcher)?;
    let (bd, bc) = pi(g, mb, Refusal::Matcher)?;
    if !is_nat(g, &c, mt)
        || !is_nat(g, &c, bc)
        || !below(g, &c, bd).is_some_and(|x| local(g, x, 0))
        || !local(g, ma[1], 1)
        || !local(g, ma[4], 0)
    {
        return Err(Refusal::Matcher);
    }
    let (zt, zi) = lam(g, ma[2], Refusal::ZeroCase)?;
    let (zb, z) = lam(g, zi, Refusal::ZeroCase)?;
    if !is_const(g, &c, zt, "Unit", &[]) {
        return Err(Refusal::ZeroCase);
    }
    let zero = below(g, &c, zb).ok_or(Refusal::ZeroCase)?;
    let zero = arithmetic(g, &c, zero, false, 0)?;
    if !matches!(zero.kind, ArithmeticKind::Literal(0)) {
        return Err(Refusal::ZeroCase);
    }
    let (st, si) = lam(g, ma[3], Refusal::SuccessorCase)?;
    let (sb, se) = lam(g, si, Refusal::SuccessorCase)?;
    if !is_nat(g, &c, st) {
        return Err(Refusal::SuccessorCase);
    }
    let major = below(g, &c, sb).ok_or(Refusal::SuccessorCase)?;
    let (sh, sa) = spine(g, major)?;
    if !is_const(g, &c, sh, "Nat.succ", &[]) || sa.len() != 1 || !local(g, sa[0], 0) {
        return Err(Refusal::SuccessorCase);
    }
    let start = arithmetic(g, &c, z, false, 0)?;
    let step = arithmetic(g, &c, se, true, 0)?;
    let checked = profile(&start, &step)?;
    let core = core_table(g, &c, &p, &pc, checked.profile)?;
    let context = context.ok_or(Refusal::UnknownExecutionContext)?;
    if context.lean_binary_sha256 != m2::LEAN_BINARY_SHA256
        || context.exporter_binary_sha256 != m2::EXPORTER_BINARY_SHA256
    {
        return Err(Refusal::Toolchain);
    }
    let selected = if checked.profile == Profile::Fact {
        "LeanLoomM2.fact"
    } else {
        "LeanLoomM2.sumTo"
    };
    // Only the authentic exact module; the unused clampSq source is preserved,
    // never selected or translated. Capture/source/binary custody is external.
    if context.source != MODULE || root.qualified_name != LeanQualifiedName::from_dotted(selected) {
        return Err(Refusal::FreshSource);
    }
    Ok(Admission {
        root_type: root.declared_type,
        root_lambda,
        motive: a[0],
        major: a[1],
        auxiliary: aux,
        auxiliary_body: fbody,
        matcher: mid,
        matcher_body: m.body.ok_or(Refusal::Matcher)?,
        zero_case: ma[2],
        succ_case: ma[3],
        start,
        step,
        checked,
        core,
    })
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
fn receipt(root: usize, a: &Admission, mut mappings: Vec<Mapping>) -> Receipt {
    mappings.sort();
    Receipt{version:4,root,auxiliary:a.auxiliary,matcher:a.matcher,checked:a.checked,canonical_form:"M2B framed Merkle v1; typed names, binder modes, metadata, full kernel RHSs; alpha hints omitted".into(),trust_choice:"Pinned Lean core logical models and instance records are trusted; Nat.add/Nat.mul map to checked Loom arithmetic, their brecOn bodies are never translated; caller binds fresh capture/source/tool bytes".into(),lean_binary_sha256:m2::LEAN_BINARY_SHA256.into(),exporter_binary_sha256:m2::EXPORTER_BINARY_SHA256.into(),capture_sha256:PIN_SHA.into(),core:a.core.clone(),mappings}
}
const FUEL: &str = "p0_field{p0_field{f,0},0}";
const INDEX: &str = "p0_field{p0_field{f,0},1}";
const ACC: &str = "p0_field{f,1}";
fn emit_arithmetic(a: &Arithmetic, out: &mut String, maps: &mut Vec<Mapping>) {
    let start = out.len();
    let (rule, slot) = match &a.kind {
        ArithmeticKind::Literal(n) => {
            out.push_str(&n.to_string());
            (Rule::Literal, &[][..])
        }
        ArithmeticKind::Index => {
            out.push_str(INDEX);
            (Rule::Index, &[0, 1][..])
        }
        ArithmeticKind::Accumulator => {
            out.push_str(ACC);
            (Rule::Accumulator, &[1][..])
        }
        ArithmeticKind::Add(l, r) | ArithmeticKind::Mul(l, r) => {
            out.push_str(if matches!(a.kind, ArithmeticKind::Add(..)) {
                "add{"
            } else {
                "mul{"
            });
            emit_arithmetic(l, out, maps);
            out.push(',');
            emit_arithmetic(r, out, maps);
            out.push('}');
            (Rule::Arithmetic, &[][..])
        }
    };
    maps.push(map(a.term, rule, start, out.len(), slot));
    for r in &a.evidence {
        maps.push(map(*r, Rule::Evidence, start, out.len(), slot));
    }
}
pub fn translate(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Translation, Refusal> {
    let a = admit(g, root, context)?;
    let mut out = String::from("fn{m2_fn0,{m2_arg0},m2_loop0{{{m2_arg0,0},");
    let major = out.find("{{{m2_arg0").ok_or(Refusal::Receipt)? + 3;
    let z = out.len();
    let mut maps = Vec::new();
    emit_arithmetic(&a.start, &mut out, &mut maps);
    let ze = out.len();
    out.push_str("}}}\n");
    let root_end = out.len() - 1;
    let loop_start = out.len();
    out.push_str("fn{m2_loop0,{f},if{eq{");
    let fuel = out.len();
    out.push_str(FUEL);
    out.push_str(",0},");
    let acc = out.len();
    out.push_str(ACC);
    out.push_str(",m2_loop0{{{sub{");
    out.push_str(FUEL);
    out.push_str(",1},add{");
    let index = out.len();
    out.push_str(INDEX);
    out.push_str(",1}},");
    let step = out.len();
    emit_arithmetic(&a.step, &mut out, &mut maps);
    let step_end = out.len();
    out.push_str("}}}}\n");
    maps.extend([
        map(a.root_lambda, Rule::Root, 0, out.len(), &[]),
        map(a.root_type, Rule::Signature, 0, root_end, &[]),
        map(a.motive, Rule::Motive, loop_start, out.len() - 1, &[]),
        map(
            a.auxiliary_body,
            Rule::Auxiliary,
            loop_start,
            out.len() - 1,
            &[],
        ),
        map(
            a.matcher_body,
            Rule::Matcher,
            loop_start,
            out.len() - 1,
            &[],
        ),
        map(a.zero_case, Rule::ZeroCase, z, ze, &[]),
        map(a.succ_case, Rule::SuccessorCase, step, step_end, &[]),
        map(a.major, Rule::Major, major, major + 7, &[0, 0]),
        map(a.major, Rule::FuelSlot, fuel, fuel + FUEL.len(), &[0, 0]),
        map(
            a.succ_case,
            Rule::IndexSlot,
            index,
            index + INDEX.len(),
            &[0, 1],
        ),
        map(
            a.succ_case,
            Rule::AccumulatorSlot,
            acc,
            acc + ACC.len(),
            &[1],
        ),
    ]);
    Ok(Translation {
        source: out,
        receipt: receipt(root, &a, maps),
    })
}
/// Shared source predicates are rerun. The independent target parser and
/// iterative graph/target mapping reconstruction never invoke the emitter.
pub fn check(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
    t: &Translation,
) -> Result<Checked, Refusal> {
    let a = admit(g, root, context)?;
    if t.source.len() > 4096 {
        return Err(Refusal::Target);
    }
    use crate::m2::{atom, field, parse, shape};
    let target = || -> Result<Vec<Mapping>, m2::Refusal> {
        let mut c = 0;
        let f = parse(&t.source, &mut c, 0)?;
        if t.source.as_bytes().get(c) != Some(&b'\n') {
            return Err(m2::Refusal::SourceOutputMismatch);
        }
        c += 1;
        let l = parse(&t.source, &mut c, 0)?;
        if t.source.as_bytes().get(c) != Some(&b'\n') || c + 1 != t.source.len() {
            return Err(m2::Refusal::SourceOutputMismatch);
        }
        let fa = shape(&f, "fn", 3)?;
        atom(&fa[0], "m2_fn0")?;
        atom(&shape(&fa[1], "", 1)?[0], "m2_arg0")?;
        let init = shape(&fa[2], "m2_loop0", 1)?;
        let frame = shape(&init[0], "", 2)?;
        let pair = shape(&frame[0], "", 2)?;
        atom(&pair[0], "m2_arg0")?;
        atom(&pair[1], "0")?;
        let la = shape(&l, "fn", 3)?;
        atom(&la[0], "m2_loop0")?;
        atom(&shape(&la[1], "", 1)?[0], "f")?;
        let branch = shape(&la[2], "if", 3)?;
        let eq = shape(&branch[0], "eq", 2)?;
        field(&eq[0], &[0, 0])?;
        atom(&eq[1], "0")?;
        field(&branch[1], &[1])?;
        let call = shape(&branch[2], "m2_loop0", 1)?;
        let next = shape(&call[0], "", 2)?;
        let counters = shape(&next[0], "", 2)?;
        let sub = shape(&counters[0], "sub", 2)?;
        field(&sub[0], &[0, 0])?;
        atom(&sub[1], "1")?;
        let add = shape(&counters[1], "add", 2)?;
        field(&add[0], &[0, 1])?;
        atom(&add[1], "1")?;
        let mut maps = vec![
            map(a.root_lambda, Rule::Root, 0, t.source.len(), &[]),
            map(a.root_type, Rule::Signature, f.start, f.end, &[]),
            map(a.motive, Rule::Motive, l.start, l.end, &[]),
            map(a.auxiliary_body, Rule::Auxiliary, l.start, l.end, &[]),
            map(a.matcher_body, Rule::Matcher, l.start, l.end, &[]),
            map(
                a.zero_case,
                Rule::ZeroCase,
                frame[1].start,
                frame[1].end,
                &[],
            ),
            map(
                a.succ_case,
                Rule::SuccessorCase,
                next[1].start,
                next[1].end,
                &[],
            ),
            map(a.major, Rule::Major, pair[0].start, pair[0].end, &[0, 0]),
            map(a.major, Rule::FuelSlot, eq[0].start, eq[0].end, &[0, 0]),
            map(
                a.succ_case,
                Rule::IndexSlot,
                add[0].start,
                add[0].end,
                &[0, 1],
            ),
            map(
                a.succ_case,
                Rule::AccumulatorSlot,
                branch[1].start,
                branch[1].end,
                &[1],
            ),
        ];
        let mut todo = vec![(&a.start, &frame[1]), (&a.step, &next[1])];
        while let Some((arith, n)) = todo.pop() {
            let (rule, slot) = match &arith.kind {
                ArithmeticKind::Literal(value) => {
                    atom(n, &value.to_string())?;
                    (Rule::Literal, &[][..])
                }
                ArithmeticKind::Index => {
                    field(n, &[0, 1])?;
                    (Rule::Index, &[0, 1][..])
                }
                ArithmeticKind::Accumulator => {
                    field(n, &[1])?;
                    (Rule::Accumulator, &[1][..])
                }
                ArithmeticKind::Add(left, right) | ArithmeticKind::Mul(left, right) => {
                    let na = shape(
                        n,
                        if matches!(arith.kind, ArithmeticKind::Add(..)) {
                            "add"
                        } else {
                            "mul"
                        },
                        2,
                    )?;
                    todo.extend([(left.as_ref(), &na[0]), (right.as_ref(), &na[1])]);
                    (Rule::Arithmetic, &[][..])
                }
            };
            maps.push(map(arith.term, rule, n.start, n.end, slot));
            for term in &arith.evidence {
                maps.push(map(*term, Rule::Evidence, n.start, n.end, slot));
            }
        }
        Ok(maps)
    };
    let maps = target().map_err(|_| Refusal::Target)?;
    if t.receipt != receipt(root, &a, maps) {
        return Err(Refusal::Receipt);
    }
    Ok(a.checked)
}
pub fn input_i64(checked: Checked, n: i64) -> Result<i64, Refusal> {
    if (0..=checked.input_max).contains(&n) {
        Ok(n)
    } else {
        Err(Refusal::OutOfDomain)
    }
}
pub fn input(checked: Checked, s: &str) -> Result<i64, Refusal> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(Refusal::InvalidInput);
    }
    input_i64(checked, s.parse().map_err(|_| Refusal::OutOfDomain)?)
}
