//! M2-C / CONTRACT v5 experiment: pinned nondependent Nat `ite`, not general Lean.
//! Canonical record v1 is copied from M2-B without changing that bridge.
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
    Universe,
    Conditional,
    DependentConditional,
    BoolCondition,
    NonNatComparison,
    Condition,
    Decision,
    ProofUse,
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
        write!(f, "M2C::{self:?}")
    }
}
impl std::error::Error for Refusal {}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    input_max: i64,
    output_max: i64,
}
impl Checked {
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
    Conditional,
    Condition,
    Evidence,
    Literal,
    Argument,
    Arithmetic,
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
const PIN: &[u8] = include_bytes!("../tests/fixtures/m2c/clamp_sq.ndjson");
const MODULE: &str = include_str!("../tests/fixtures/m2c/MilestoneBC.lean");
const PIN_SHA: &str = "d2db6ab74103bb1ecc1c54070c5cde728e00f60e60596478e11e306243442e54";
const CONDITIONAL: &[&str] = &[
    "ite",
    "Decidable",
    "Decidable.isFalse",
    "Decidable.isTrue",
    "Decidable.rec",
    "Decidable.casesOn",
    "LT",
    "LT.mk",
    "LT.lt",
    "instLTNat",
    "Nat.lt",
    "Nat.le",
    "Nat.decLt",
    "Nat.decLe",
    "Nat.ble",
    "Not",
    "False",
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
                    return Err(Refusal::CoreRecord);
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
#[derive(Clone)]
struct Arithmetic {
    term: LeanExprRef,
    evidence: Vec<LeanExprRef>,
    kind: ArithmeticKind,
}
#[derive(Clone)]
enum ArithmeticKind {
    Literal(i64),
    Argument,
    Add(Box<Arithmetic>, Box<Arithmetic>),
    Mul(Box<Arithmetic>, Box<Arithmetic>),
}
fn arithmetic(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: LeanExprRef,
    depth: usize,
) -> Result<Arithmetic, Refusal> {
    if depth > 32 {
        return Err(Refusal::ArithmeticShape);
    }
    if matches!(expr(g, r)?, LeanExprV1::Local { .. }) {
        return if local(g, r, 0) {
            Ok(Arithmetic {
                term: r,
                evidence: vec![],
                kind: ArithmeticKind::Argument,
            })
        } else {
            Err(Refusal::ProofUse)
        };
    }
    if matches!(
        expr(g, r)?,
        LeanExprV1::Lambda { .. } | LeanExprV1::Pi { .. } | LeanExprV1::Projection { .. }
    ) {
        return Err(Refusal::ProofUse);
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
    let l = Box::new(arithmetic(g, c, a[4], depth + 1)?);
    let rr = Box::new(arithmetic(g, c, a[5], depth + 1)?);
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
fn core_table(
    g: &NormalizedExportV1,
    c: &Canonical,
    p: &NormalizedExportV1,
    pc: &Canonical,
) -> Result<Vec<CoreEntry>, Refusal> {
    let mut todo = CONDITIONAL
        .iter()
        .chain(ADDITION.iter())
        .chain(MULTIPLICATION.iter())
        .map(|n| named(g, n))
        .collect::<Result<Vec<_>, _>>()?;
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
    conditional: LeanExprRef,
    condition: LeanExprRef,
    evidence: Vec<LeanExprRef>,
    left: Arithmetic,
    right: Arithmetic,
    yes: Arithmetic,
    no: Arithmetic,
    checked: Checked,
    core: Vec<CoreEntry>,
}
fn clamp_profile(
    a: &Arithmetic,
    b: &Arithmetic,
    t: &Arithmetic,
    e: &Arithmetic,
) -> Result<Checked, Refusal> {
    let arg = |x: &Arithmetic| matches!(x.kind, ArithmeticKind::Argument);
    let valid = arg(a)
        && matches!(b.kind, ArithmeticKind::Literal(100))
        && arg(e)
        && matches!(&t.kind,ArithmeticKind::Add(l,r) if matches!(r.kind,ArithmeticKind::Literal(1)) && matches!(&l.kind,ArithmeticKind::Mul(x,y) if arg(x)&&arg(y)));
    if !valid {
        return Err(Refusal::Profile);
    }
    // n < 100: n <= 99, n*n+1 <= 9802; otherwise n <= 255.
    Ok(Checked {
        input_max: 255,
        output_max: 9_802,
    })
}
fn admit(
    g: &NormalizedExportV1,
    r: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Admission, Refusal> {
    let c = Canonical::new(g)?;
    if sha256(PIN)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
        != PIN_SHA
    {
        return Err(Refusal::CoreRecord);
    }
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
    let (domain, codomain) = pi(g, root.declared_type, Refusal::NonNatArgument)?;
    if !is_nat(g, &c, domain) || !is_nat(g, &c, codomain) {
        return Err(Refusal::NonNatArgument);
    }
    let root_lambda = root.body.ok_or(Refusal::Definition)?;
    let (ty, body) = lam(g, root_lambda, Refusal::NonNatArgument)?;
    if !is_nat(g, &c, ty) {
        return Err(Refusal::NonNatArgument);
    }
    let (h, a) = spine(g, body)?;
    let (hid, _) = constant(g, h).map_err(|_| Refusal::Conditional)?;
    let hn = &g.declarations[hid].qualified_name;
    if hn == &LeanQualifiedName::from_dotted("dite") {
        return Err(Refusal::DependentConditional);
    }
    if hn == &LeanQualifiedName::from_dotted("cond")
        || hn == &LeanQualifiedName::from_dotted("Bool.cond")
    {
        return Err(Refusal::BoolCondition);
    }
    if !is_const(g, &c, h, "ite", &[1]) || a.len() != 5 {
        return Err(Refusal::Conditional);
    }
    if !is_nat(g, &c, a[0]) {
        return Err(Refusal::NonNatArgument);
    }
    let (ph, pa) = spine(g, a[1])?;
    if !is_const(g, &c, ph, "LT.lt", &[0]) || pa.len() != 4 {
        return Err(Refusal::Condition);
    }
    if !is_nat(g, &c, pa[0]) {
        return Err(Refusal::NonNatComparison);
    }
    if !is_const(g, &c, pa[1], "instLTNat", &[]) {
        return Err(Refusal::Condition);
    }
    let (dh, da) = spine(g, a[2])?;
    if !is_const(g, &c, dh, "Nat.decLt", &[]) || da.len() != 2 {
        return Err(Refusal::Decision);
    }
    if c.term(pa[2])? != c.term(da[0])? || c.term(pa[3])? != c.term(da[1])? {
        return Err(Refusal::Decision);
    }
    let left = arithmetic(g, &c, pa[2], 0)?;
    let right = arithmetic(g, &c, pa[3], 0)?;
    let yes = arithmetic(g, &c, a[3], 0)?;
    let no = arithmetic(g, &c, a[4], 0)?;
    let checked = clamp_profile(&left, &right, &yes, &no)?;
    // Names select candidates; acceptance requires equality of every pinned record.
    let core = core_table(g, &c, &p, &pc)?;
    let context = context.ok_or(Refusal::UnknownExecutionContext)?;
    if context.lean_binary_sha256 != m2::LEAN_BINARY_SHA256
        || context.exporter_binary_sha256 != m2::EXPORTER_BINARY_SHA256
    {
        return Err(Refusal::Toolchain);
    }
    let known = named(&p, "LeanLoomM2.clampSq")?;
    if context.source != MODULE
        || root.qualified_name != p.declarations[known].qualified_name
        || c.record(g, r, true)? != pc.record(&p, known, true)?
    {
        return Err(Refusal::FreshSource);
    }
    Ok(Admission {
        root_type: root.declared_type,
        root_lambda,
        conditional: body,
        condition: a[1],
        evidence: vec![h, a[0], ph, pa[0], pa[1], a[2], dh, da[0], da[1]],
        left,
        right,
        yes,
        no,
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
    Receipt {version:5,root,checked:a.checked,
        canonical_form:"M2B framed Merkle v1; typed names, binder modes, metadata, full kernel RHSs; alpha hints omitted".into(),
        trust_choice:"Pinned C4+B7 records and tool bytes are the trust base: Nat.decLt equals Loom < on the admitted Nat/I64 domain; Nat.add/Nat.mul map to checked arithmetic. Decision proofs are never executed. Caller binds capture/source/tool custody.".into(),
        lean_binary_sha256:m2::LEAN_BINARY_SHA256.into(),exporter_binary_sha256:m2::EXPORTER_BINARY_SHA256.into(),capture_sha256:PIN_SHA.into(),core:a.core.clone(),mappings}
}
fn emit_arithmetic(a: &Arithmetic, out: &mut String, maps: &mut Vec<Mapping>) {
    let start = out.len();
    let rule = match &a.kind {
        ArithmeticKind::Literal(n) => {
            out.push_str(&n.to_string());
            Rule::Literal
        }
        ArithmeticKind::Argument => {
            out.push_str("m2_arg0");
            Rule::Argument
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
            Rule::Arithmetic
        }
    };
    maps.push(map(a.term, rule, start, out.len(), &[]));
    for term in &a.evidence {
        maps.push(map(*term, Rule::Evidence, start, out.len(), &[]));
    }
}
pub fn translate(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Translation, Refusal> {
    let a = admit(g, root, context)?;
    let mut out = String::from("fn{m2_fn0,{m2_arg0},");
    let conditional = out.len();
    out.push_str("if{");
    let condition = out.len();
    out.push_str("<{");
    let mut maps = Vec::new();
    emit_arithmetic(&a.left, &mut out, &mut maps);
    out.push(',');
    emit_arithmetic(&a.right, &mut out, &mut maps);
    out.push('}');
    let condition_end = out.len();
    out.push(',');
    emit_arithmetic(&a.yes, &mut out, &mut maps);
    out.push(',');
    emit_arithmetic(&a.no, &mut out, &mut maps);
    out.push('}');
    let conditional_end = out.len();
    out.push_str("}\n");
    maps.extend([
        map(a.root_lambda, Rule::Root, 0, out.len(), &[]),
        map(a.root_type, Rule::Signature, 0, out.len() - 1, &[]),
        map(
            a.conditional,
            Rule::Conditional,
            conditional,
            conditional_end,
            &[],
        ),
        map(a.condition, Rule::Condition, condition, condition_end, &[]),
    ]);
    for term in &a.evidence {
        maps.push(map(*term, Rule::Evidence, condition, condition_end, &[]));
    }
    Ok(Translation {
        source: out,
        receipt: receipt(root, &a, maps),
    })
}
// Local target grammar adds <; M2-A/B parser and admission stay unchanged.
fn parse<'a>(text: &'a str, cursor: &mut usize, depth: usize) -> Result<m2::Node<'a>, m2::Refusal> {
    if depth > 32 {
        return Err(m2::Refusal::SourceOutputMismatch);
    }
    let start = *cursor;
    let b = text.as_bytes();
    while b
        .get(*cursor)
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'<')
    {
        *cursor += 1;
    }
    let head = &text[start..*cursor];
    let mut args = Vec::new();
    let call = b.get(*cursor) == Some(&b'{');
    if call {
        *cursor += 1;
        loop {
            args.push(parse(text, cursor, depth + 1)?);
            match b.get(*cursor) {
                Some(b',') => *cursor += 1,
                Some(b'}') => {
                    *cursor += 1;
                    break;
                }
                _ => return Err(m2::Refusal::SourceOutputMismatch),
            }
        }
    } else if head.is_empty() {
        return Err(m2::Refusal::SourceOutputMismatch);
    }
    Ok(m2::Node {
        head,
        args,
        start,
        end: *cursor,
        call,
    })
}
/// Reruns admission, then independently parses the target and reconstructs mappings.
/// This checker never invokes the emitter or compares against re-emitted text.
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
    use crate::m2::{atom, shape};
    let target = || -> Result<Vec<Mapping>, m2::Refusal> {
        let mut cursor = 0;
        let f = parse(&t.source, &mut cursor, 0)?;
        if t.source.as_bytes().get(cursor) != Some(&b'\n') || cursor + 1 != t.source.len() {
            return Err(m2::Refusal::SourceOutputMismatch);
        }
        let fa = shape(&f, "fn", 3)?;
        atom(&fa[0], "m2_fn0")?;
        atom(&shape(&fa[1], "", 1)?[0], "m2_arg0")?;
        let branch = shape(&fa[2], "if", 3)?;
        let cmp = shape(&branch[0], "<", 2)?;
        let mut maps = vec![
            map(a.root_lambda, Rule::Root, 0, t.source.len(), &[]),
            map(a.root_type, Rule::Signature, f.start, f.end, &[]),
            map(
                a.conditional,
                Rule::Conditional,
                fa[2].start,
                fa[2].end,
                &[],
            ),
            map(
                a.condition,
                Rule::Condition,
                branch[0].start,
                branch[0].end,
                &[],
            ),
        ];
        for term in &a.evidence {
            maps.push(map(
                *term,
                Rule::Evidence,
                branch[0].start,
                branch[0].end,
                &[],
            ));
        }
        let mut todo = vec![
            (&a.left, &cmp[0]),
            (&a.right, &cmp[1]),
            (&a.yes, &branch[1]),
            (&a.no, &branch[2]),
        ];
        while let Some((arith, n)) = todo.pop() {
            let rule = match &arith.kind {
                ArithmeticKind::Literal(value) => {
                    atom(n, &value.to_string())?;
                    Rule::Literal
                }
                ArithmeticKind::Argument => {
                    atom(n, "m2_arg0")?;
                    Rule::Argument
                }
                ArithmeticKind::Add(l, r) | ArithmeticKind::Mul(l, r) => {
                    let na = shape(
                        n,
                        if matches!(arith.kind, ArithmeticKind::Add(..)) {
                            "add"
                        } else {
                            "mul"
                        },
                        2,
                    )?;
                    todo.extend([(l.as_ref(), &na[0]), (r.as_ref(), &na[1])]);
                    Rule::Arithmetic
                }
            };
            maps.push(map(arith.term, rule, n.start, n.end, &[]));
            for term in &arith.evidence {
                maps.push(map(*term, Rule::Evidence, n.start, n.end, &[]));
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
