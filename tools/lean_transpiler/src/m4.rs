//! M4 finite captured static composition, contract v7. Existing bridge gates are independent.
use crate::{
    m2,
    ndjson::{DefSafety, decode},
    normalized::*,
};
use master_graph_types::canonical::sha256;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreEntry {
    pub name: LeanQualifiedName,
    pub record_sha256: [u8; 32],
    pub present_in_subject: bool,
}

/// Evidence of the freshly captured environment, not a claim inferred from a namespace.
/// Both source modules and both compiled artifacts must be supplied byte for byte.
#[derive(Clone, Copy)]
pub struct FreshModules<'a> {
    pub caller_source: &'a str,
    pub support_source: &'a str,
    pub caller_olean: &'a [u8],
    pub support_olean: &'a [u8],
    pub custody: &'a str,
    pub lean_binary_sha256: &'a str,
    pub exporter_binary_sha256: &'a str,
}
const MASS: &[u8] = include_bytes!("../tests/fixtures/m4/mass.ndjson");
const ENERGY: &[u8] = include_bytes!("../tests/fixtures/m4/energy.ndjson");
const CALLER: &str = include_str!("../tests/fixtures/m4/MilestoneM4.lean");
const SUPPORT: &str = include_str!("../tests/fixtures/m4/M4Support.lean");
const CALLER_OLEAN: &[u8] = include_bytes!("../tests/fixtures/m4/MilestoneM4.olean");
const SUPPORT_OLEAN: &[u8] = include_bytes!("../tests/fixtures/m4/M4Support.olean");
const CUSTODY: &str = include_str!("../tests/fixtures/m4/custody.stdout");
const CORE_PIN: &[u8] = include_bytes!("../tests/fixtures/m2c/clamp_sq.ndjson");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Mass,
    Energy,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafClass {
    M1,
    M2A,
    M2B,
    J1,
    M3Count,
    M3Sum,
    Caller,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Term {
    Input(usize),
    Index,
    Accumulator,
    Invariant,
    Literal(i64),
    Add(Box<Expression>, Box<Expression>),
    Mul(Box<Expression>, Box<Expression>),
    Conditional(
        Box<Expression>,
        Box<Expression>,
        Box<Expression>,
        Box<Expression>,
    ),
    Call(usize, Vec<Expression>),
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Expression {
    source: LeanExprRef,
    kind: Term,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Body {
    Scalar(Expression),
    Loop {
        start: Expression,
        step: Expression,
        auxiliary: Option<usize>,
        matcher: Option<usize>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Function {
    id: usize,
    arity: usize,
    class: LeafClass,
    body: Body,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: usize,
    pub name: LeanQualifiedName,
    pub canonical_sha256: [u8; 32],
    pub defining_module: String,
    pub execution_facts: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub owner: usize,
    pub term: LeanExprRef,
    pub callee: usize,
    pub arguments: Vec<LeanExprRef>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallBound {
    pub owner: usize,
    pub term: LeanExprRef,
    pub callee: usize,
    pub argument_min: Vec<i64>,
    pub argument_max: Vec<i64>,
    pub result_max: i64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub owner: usize,
    pub term: LeanExprRef,
    pub rule: String,
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub version: u8,
    pub profile: Profile,
    pub root: usize,
    pub canonical_form: String,
    pub trust_choice: String,
    pub context_sha256: Vec<[u8; 32]>,
    pub tool_sha256: Vec<String>,
    pub records: Vec<Record>,
    pub core: Vec<CoreEntry>,
    pub classes: Vec<(usize, LeafClass)>,
    pub topological_order: Vec<usize>,
    pub edges: Vec<Edge>,
    pub bounds: Vec<CallBound>,
    pub output_max: i64,
    pub linked_depth_bound: u32,
    pub argument_order: Vec<String>,
    pub abi_order: Vec<String>,
    pub target_sha256: [u8; 32],
    pub mappings: Vec<Mapping>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub source: String,
    pub receipt: Receipt,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    profile: Profile,
    root: usize,
    functions: BTreeMap<usize, Function>,
}
impl Checked {
    pub fn profile(&self) -> Profile {
        self.profile
    }
    pub fn output_max(&self) -> i64 {
        if self.profile == Profile::Mass {
            1457
        } else {
            9943
        }
    }
    pub fn root_name(&self) -> String {
        target_name(&self.functions[&self.root])
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    PartialApplication,
    HigherOrder,
    Cycle,
    TargetKind,
    Custody,
    CalleeDomain,
    CallerControl,
    LeafClass,
    SourceMismatch,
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
    InvariantArguments,
    DependentConditional,
    Comparison,
    Decision,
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
        write!(f, "M4::{self:?}")
    }
}
impl std::error::Error for Refusal {}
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

fn core_table(
    g: &NormalizedExportV1,
    c: &Canonical,
    p: &NormalizedExportV1,
    pc: &Canonical,
) -> Result<Vec<CoreEntry>, Refusal> {
    let mut todo = RECURSION
        .iter()
        .chain(ADDITION.iter())
        .chain(MULTIPLICATION.iter())
        .chain(CONDITIONAL.iter())
        .map(|n| named(p, n))
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = BTreeSet::new();
    let mut out = BTreeMap::new();
    while let Some(id) = todo.pop() {
        if !seen.insert(id) {
            continue;
        }
        let d = &p.declarations[id];
        let digest = pc.record(p, id, true)?;
        let present_in_subject = if let Ok(other) = declaration(g, &d.qualified_name) {
            if digest != c.record(g, other, true)? {
                return Err(Refusal::CoreRecord);
            }
            true
        } else {
            false
        };
        out.insert(d.qualified_name.clone(), (digest, present_in_subject));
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
    Ok(out
        .into_iter()
        .map(|(name, (record_sha256, present_in_subject))| CoreEntry {
            name,
            record_sha256,
            present_in_subject,
        })
        .collect())
}

fn require(ok: bool, e: Refusal) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(e) }
}
fn pinned(bytes: &[u8], expected: &str) -> Result<(), Refusal> {
    require(
        sha256(bytes)
            .iter()
            .map(|x| format!("{x:02x}"))
            .collect::<String>()
            == expected,
        Refusal::CoreRecord,
    )
}
fn signature(
    g: &NormalizedExportV1,
    c: &Canonical,
    id: usize,
) -> Result<(usize, LeanExprRef), Refusal> {
    let d = g.declarations.get(id).ok_or(Refusal::Reference)?;
    require(
        d.declaration_kind == LeanDeclarationKind::Definition,
        Refusal::TargetKind,
    )?;
    check_definition(g, id, Refusal::Definition)?;
    require(d.universe_parameters.is_empty(), Refusal::HigherOrder)?;
    let mut t = d.declared_type;
    let mut arity = 0;
    while matches!(expr(g, t)?, LeanExprV1::Pi { .. }) {
        let (bt, b) = pi(g, t, Refusal::HigherOrder)?;
        require(is_nat(g, c, bt), Refusal::HigherOrder)?;
        arity += 1;
        t = b;
    }
    require(
        (1..=2).contains(&arity) && is_nat(g, c, t),
        Refusal::HigherOrder,
    )?;
    let mut body = d.body.ok_or(Refusal::TargetKind)?;
    for _ in 0..arity {
        let (bt, b) = lam(g, body, Refusal::PartialApplication)?;
        require(is_nat(g, c, bt), Refusal::HigherOrder)?;
        body = b;
    }
    Ok((arity, body))
}
fn target_arity(g: &NormalizedExportV1, c: &Canonical, id: usize) -> Result<usize, Refusal> {
    let d = g.declarations.get(id).ok_or(Refusal::Reference)?;
    require(
        d.declaration_kind == LeanDeclarationKind::Definition,
        Refusal::TargetKind,
    )?;
    check_definition(g, id, Refusal::Definition)?;
    let mut t = d.declared_type;
    let mut k = 0;
    while matches!(expr(g, t)?, LeanExprV1::Pi { .. }) {
        let (bt, b) = pi(g, t, Refusal::HigherOrder)?;
        require(is_nat(g, c, bt), Refusal::HigherOrder)?;
        k += 1;
        t = b;
    }
    require(
        (1..=2).contains(&k) && is_nat(g, c, t) && d.universe_parameters.is_empty(),
        Refusal::HigherOrder,
    )?;
    Ok(k)
}
struct Locals {
    values: BTreeMap<u64, Term>,
    acc_projection: Option<u64>,
    calls: bool,
    conditional: bool,
}
fn arithmetic(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: LeanExprRef,
    ctx: &Locals,
    depth: usize,
) -> Result<Expression, Refusal> {
    require(depth <= 48, Refusal::ArithmeticShape)?;
    let rec = |r| arithmetic(g, c, r, ctx, depth + 1).map(Box::new);
    let kind = match expr(g, r)? {
        LeanExprV1::Local { de_bruijn_index } => ctx
            .values
            .get(de_bruijn_index)
            .cloned()
            .ok_or(Refusal::HigherOrder)?,
        LeanExprV1::Literal(LeanLiteralV1::Natural(s)) => {
            Term::Literal(s.parse().map_err(|_| Refusal::LiteralOverflow)?)
        }
        LeanExprV1::Projection {
            structure,
            field_index,
            value,
        } => {
            require(
                name(g, *structure)? == LeanQualifiedName::from_dotted("PProd")
                    && *field_index == 0
                    && ctx.acc_projection.is_some_and(|k| local(g, *value, k)),
                Refusal::RecursiveResult,
            )?;
            Term::Accumulator
        }
        LeanExprV1::Const { .. } if is_const(g, c, r, "Nat.zero", &[]) => Term::Literal(0),
        LeanExprV1::Const { .. } => return Err(Refusal::PartialApplication),
        LeanExprV1::App { .. } => {
            let (h, a) = spine(g, r)?;
            let (id, us) = constant(g, h).map_err(|_| Refusal::HigherOrder)?;
            if is_const(g, c, h, "OfNat.ofNat", &[0]) && a.len() == 3 {
                let LeanExprV1::Literal(LeanLiteralV1::Natural(s)) = expr(g, a[1])? else {
                    return Err(Refusal::ArithmeticShape);
                };
                let (ih, ia) = spine(g, a[2])?;
                require(
                    is_nat(g, c, a[0])
                        && is_const(g, c, ih, "instOfNatNat", &[])
                        && ia.len() == 1
                        && c.exprs[ia[0].0 as usize] == c.exprs[a[1].0 as usize],
                    Refusal::ArithmeticConstant,
                )?;
                Term::Literal(s.parse().map_err(|_| Refusal::LiteralOverflow)?)
            } else if (is_const(g, c, h, "HAdd.hAdd", &[0, 0, 0])
                || is_const(g, c, h, "HMul.hMul", &[0, 0, 0]))
                && a.len() == 6
            {
                let add = is_const(g, c, h, "HAdd.hAdd", &[0, 0, 0]);
                let (ih, ia) = spine(g, a[3])?;
                require(
                    a[..3].iter().all(|r| is_nat(g, c, *r))
                        && ia.len() == 2
                        && is_nat(g, c, ia[0])
                        && is_const(g, c, ih, if add { "instHAdd" } else { "instHMul" }, &[0])
                        && is_const(
                            g,
                            c,
                            ia[1],
                            if add { "instAddNat" } else { "instMulNat" },
                            &[],
                        ),
                    Refusal::ArithmeticConstant,
                )?;
                if add {
                    Term::Add(rec(a[4])?, rec(a[5])?)
                } else {
                    Term::Mul(rec(a[4])?, rec(a[5])?)
                }
            } else if is_const(g, c, h, "Nat.succ", &[]) && a.len() == 1 {
                Term::Add(
                    rec(a[0])?,
                    Box::new(Expression {
                        source: h,
                        kind: Term::Literal(1),
                    }),
                )
            } else if is_const(g, c, h, "ite", &[1]) && a.len() == 5 {
                require(ctx.conditional, Refusal::CallerControl)?;
                let (ph, p) = spine(g, a[1])?;
                let (dh, d) = spine(g, a[2])?;
                require(
                    is_nat(g, c, a[0])
                        && is_const(g, c, ph, "LT.lt", &[0])
                        && p.len() == 4
                        && is_nat(g, c, p[0])
                        && is_const(g, c, p[1], "instLTNat", &[])
                        && is_const(g, c, dh, "Nat.decLt", &[])
                        && d.len() == 2
                        && c.exprs[p[2].0 as usize] == c.exprs[d[0].0 as usize]
                        && c.exprs[p[3].0 as usize] == c.exprs[d[1].0 as usize],
                    Refusal::Decision,
                )?;
                Term::Conditional(rec(p[2])?, rec(p[3])?, rec(a[3])?, rec(a[4])?)
            } else {
                let n = &g.declarations[id].qualified_name;
                if [
                    "Nat.rec",
                    "Nat.brecOn",
                    "Nat.casesOn",
                    "WellFounded.fix",
                    "dite",
                ]
                .iter()
                .any(|s| n == &LeanQualifiedName::from_dotted(s))
                {
                    return Err(if ctx.calls {
                        Refusal::CallerControl
                    } else {
                        Refusal::LeafClass
                    });
                }
                require(ctx.calls, Refusal::LeafClass)?;
                let k = target_arity(g, c, id)?;
                require(a.len() == k, Refusal::PartialApplication)?;
                require(us.is_empty(), Refusal::HigherOrder)?;
                Term::Call(
                    id,
                    a.into_iter()
                        .map(|r| arithmetic(g, c, r, ctx, depth + 1))
                        .collect::<Result<_, _>>()?,
                )
            }
        }
        _ => return Err(Refusal::ArithmeticShape),
    };
    Ok(Expression { source: r, kind })
}
fn locals(k: usize, calls: bool, conditional: bool) -> Locals {
    Locals {
        values: (0..k)
            .map(|i| ((k - i - 1) as u64, Term::Input(i)))
            .collect(),
        acc_projection: None,
        calls,
        conditional,
    }
}
fn loop_body(
    g: &NormalizedExportV1,
    c: &Canonical,
    id: usize,
    k: usize,
    class: LeafClass,
    reference: &NormalizedExportV1,
    rc: &Canonical,
) -> Result<Body, Refusal> {
    let (_, body) = signature(g, c, id)?;
    let (h, a) = spine(g, body)?;
    let mut aux = None;
    let mut matcher = None;
    let (z, s, ctx) = if class == LeafClass::M2A {
        require(
            is_const(g, c, h, "Nat.rec", &[1])
                && a.len() == 4
                && motive(g, c, a[0])
                && local(g, a[3], 0),
            Refusal::Recursor,
        )?;
        let (nt, inner) = lam(g, a[2], Refusal::SuccessorCase)?;
        let (at, s) = lam(g, inner, Refusal::SuccessorCase)?;
        let (mh, ma) = spine(g, at)?;
        require(
            is_nat(g, c, nt)
                && (is_nat(g, c, at) || (motive(g, c, mh) && ma.len() == 1 && local(g, ma[0], 0))),
            Refusal::SuccessorCase,
        )?;
        (
            a[1],
            s,
            Locals {
                values: [(0, Term::Accumulator), (1, Term::Index)].into(),
                acc_projection: None,
                calls: false,
                conditional: false,
            },
        )
    } else {
        require(
            is_const(g, c, h, "Nat.brecOn", &[1])
                && a.len() == 3
                && motive(g, c, a[0])
                && local(g, a[1], 0),
            Refusal::Recursor,
        )?;
        let (fh, fa) = spine(g, a[2])?;
        let (fid, fu) = constant(g, fh)?;
        require(
            fu.is_empty() && fa.len() == k - 1 && fa.iter().all(|r| local(g, *r, 1)),
            Refusal::InvariantArguments,
        )?;
        check_definition(g, fid, Refusal::Auxiliary)?;
        let mut fb = g.declarations[fid].body.ok_or(Refusal::Auxiliary)?;
        for _ in 0..k {
            let (t, b) = lam(g, fb, Refusal::Auxiliary)?;
            require(is_nat(g, c, t), Refusal::Auxiliary)?;
            fb = b;
        }
        let (bt, fe) = lam(g, fb, Refusal::Auxiliary)?;
        require(
            below(g, c, bt).is_some_and(|r| local(g, r, 0)),
            Refusal::Auxiliary,
        )?;
        let (mh, ma) = spine(g, fe)?;
        let (mid, mu) = constant(g, mh)?;
        require(
            ma.len() == 5 && mu.len() == 1 && c.levels[mu[0].0 as usize] == level_number(1),
            Refusal::Matcher,
        )?;
        // The shared matcher is classified by its full kernel record, with its own
        // name omitted. In particular it need not have the leaf owner's name.
        let known = named(reference, "LeanLoomM2.sumTo.match_1")?;
        require(
            c.record(g, mid, false)? == rc.record(reference, known, false)?,
            Refusal::Matcher,
        )?;
        check_definition(g, mid, Refusal::Matcher)?;
        let (mt, mb) = lam(g, ma[0], Refusal::Matcher)?;
        let (bd, bc) = pi(g, mb, Refusal::Matcher)?;
        require(
            is_nat(g, c, mt)
                && is_nat(g, c, bc)
                && below(g, c, bd).is_some_and(|r| local(g, r, 0))
                && local(g, ma[1], 1)
                && local(g, ma[4], 0),
            Refusal::Matcher,
        )?;
        let (ut, zi) = lam(g, ma[2], Refusal::ZeroCase)?;
        let (zb, z) = lam(g, zi, Refusal::ZeroCase)?;
        let empty = locals(0, false, false);
        require(
            is_const(g, c, ut, "Unit", &[])
                && below(g, c, zb).is_some_and(|r| {
                    arithmetic(g, c, r, &empty, 0).is_ok_and(|e| e.kind == Term::Literal(0))
                }),
            Refusal::ZeroCase,
        )?;
        let (nt, si) = lam(g, ma[3], Refusal::SuccessorCase)?;
        let (sb, s) = lam(g, si, Refusal::SuccessorCase)?;
        let major = below(g, c, sb).ok_or(Refusal::SuccessorCase)?;
        let (sh, sa) = spine(g, major)?;
        require(
            is_nat(g, c, nt)
                && is_const(g, c, sh, "Nat.succ", &[])
                && sa.len() == 1
                && local(g, sa[0], 0),
            Refusal::SuccessorCase,
        )?;
        aux = Some(fid);
        matcher = Some(mid);
        let mut values = BTreeMap::from([(1, Term::Index)]);
        if k == 2 {
            values.insert(4, Term::Invariant);
        }
        (
            z,
            s,
            Locals {
                values,
                acc_projection: Some(0),
                calls: false,
                conditional: k == 2,
            },
        )
    };
    let start = arithmetic(g, c, z, &locals(0, false, false), 0)?;
    let step = arithmetic(g, c, s, &ctx, 0)?;
    require(start.kind == Term::Literal(0), Refusal::LeafClass)?;
    Ok(Body::Loop {
        start,
        step,
        auxiliary: aux,
        matcher,
    })
}
fn leaf_registry(
    p: &NormalizedExportV1,
    pc: &Canonical,
) -> Result<BTreeMap<Digest, LeafClass>, Refusal> {
    // Locators address the pinned capture. Subject classification below uses
    // record hashes, not a namespace or owner-name switch.
    [
        ("LeanLoomM1.bump", LeafClass::M1),
        ("LeanLoomM2.triple", LeafClass::M2A),
        ("LeanLoomM2.sumTo", LeafClass::M2B),
        ("LeanLoomM2.clampSq", LeafClass::J1),
        ("LeanLoomM3.countBelow", LeafClass::M3Count),
        ("LeanLoomM3.sumBelowCut", LeafClass::M3Sum),
    ]
    .into_iter()
    .map(|(n, k)| Ok((pc.record(p, named(p, n)?, false)?, k)))
    .collect()
}
fn classify(
    g: &NormalizedExportV1,
    c: &Canonical,
    id: usize,
    root: usize,
    p: &NormalizedExportV1,
    pc: &Canonical,
    registry: &BTreeMap<Digest, LeafClass>,
) -> Result<Function, Refusal> {
    let (arity, body) = signature(g, c, id)?;
    let class = registry
        .get(&c.record(g, id, false)?)
        .copied()
        .unwrap_or(LeafClass::Caller);
    let body = match class {
        LeafClass::M2A | LeafClass::M2B | LeafClass::M3Count | LeafClass::M3Sum => {
            loop_body(g, c, id, arity, class, p, pc)?
        }
        _ => {
            let ctx = locals(arity, class == LeafClass::Caller, class == LeafClass::J1);
            let e = arithmetic(g, c, body, &ctx, 0).map_err(|e| {
                if id != root && e == Refusal::CallerControl {
                    Refusal::LeafClass
                } else {
                    e
                }
            })?;
            if class == LeafClass::Caller {
                let mut edges = Vec::new();
                collect_edges(id, &e, &mut edges);
                require(!edges.is_empty(), Refusal::LeafClass)?;
            }
            Body::Scalar(e)
        }
    };
    Ok(Function {
        id,
        arity,
        class,
        body,
    })
}
fn collect_edges(owner: usize, e: &Expression, out: &mut Vec<Edge>) {
    match &e.kind {
        Term::Call(c, a) => {
            out.push(Edge {
                owner,
                term: e.source,
                callee: *c,
                arguments: a.iter().map(|e| e.source).collect(),
            });
            for e in a {
                collect_edges(owner, e, out);
            }
        }
        Term::Add(a, b) | Term::Mul(a, b) => {
            collect_edges(owner, a, out);
            collect_edges(owner, b, out);
        }
        Term::Conditional(a, b, y, n) => {
            for e in [a, b, y, n] {
                collect_edges(owner, e, out)
            }
        }
        _ => (),
    }
}

// A scalar body occupies one frame. An admitted loop leaf has its wrapper
// and its loop callable; its tail recursion becomes a CFG back edge. Nested
// arguments finish before the callee body starts, so sibling/argument calls
// contribute a maximum, not a sum. The retained linked census independently
// checks this bound before the interpreter exists.
fn linked_depth_bound(fs: &BTreeMap<usize, Function>, id: usize) -> u32 {
    match &fs[&id].body {
        Body::Loop { .. } => 2,
        Body::Scalar(e) => {
            let mut edges = Vec::new();
            collect_edges(id, e, &mut edges);
            1 + edges
                .iter()
                .map(|edge| linked_depth_bound(fs, edge.callee))
                .max()
                .unwrap_or(0)
        }
    }
}
fn visit(
    g: &NormalizedExportV1,
    c: &Canonical,
    id: usize,
    root: usize,
    p: &NormalizedExportV1,
    pc: &Canonical,
    reg: &BTreeMap<Digest, LeafClass>,
    stack: &mut BTreeSet<usize>,
    fs: &mut BTreeMap<usize, Function>,
    order: &mut Vec<usize>,
) -> Result<(), Refusal> {
    require(!stack.contains(&id), Refusal::Cycle)?;
    if fs.contains_key(&id) {
        return Ok(());
    }
    require(stack.len() < 4, Refusal::Profile)?;
    stack.insert(id);
    let f = classify(g, c, id, root, p, pc, reg)?;
    let mut edges = Vec::new();
    if let Body::Scalar(e) = &f.body {
        collect_edges(id, e, &mut edges)
    }
    for e in edges {
        visit(g, c, e.callee, root, p, pc, reg, stack, fs, order)?;
    }
    stack.remove(&id);
    fs.insert(id, f);
    order.push(id);
    Ok(())
}

type Custody = BTreeMap<String, BTreeMap<String, (String, String)>>;
fn custody(text: &str) -> Result<Custody, Refusal> {
    let mut result: Custody = BTreeMap::new();
    let mut global = BTreeMap::new();
    let mut counts = BTreeMap::new();
    let mut main = false;
    for line in text.lines() {
        let w = line.split(' ').collect::<Vec<_>>();
        match w.as_slice() {
            ["CUSTODY", "main", "Custody", "imported", n] => {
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
                let facts = rest.join(" ");
                let value = (module.to_string(), facts);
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
        main && counts.len() == 2 && result.len() == 2,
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
fn closure(g: &NormalizedExportV1, root: usize) -> Result<BTreeSet<usize>, Refusal> {
    let mut ids = BTreeSet::new();
    let mut todo = vec![root];
    while let Some(id) = todo.pop() {
        if !ids.insert(id) {
            continue;
        }
        let d = &g.declarations[id];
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
struct Admission {
    checked: Checked,
    order: Vec<usize>,
    edges: Vec<Edge>,
    bounds: Vec<CallBound>,
    records: Vec<Record>,
    core: Vec<CoreEntry>,
    linked_depth_bound: u32,
}
fn source_gate(
    g: &NormalizedExportV1,
    c: &Canonical,
    r: usize,
    p: &NormalizedExportV1,
    pc: &Canonical,
    profile: Profile,
    context: FreshModules<'_>,
) -> Result<Vec<Record>, Refusal> {
    let side = custody(context.custody)?;
    require(context.custody == CUSTODY, Refusal::Custody)?;
    require(
        context.caller_source == CALLER
            && context.support_source == SUPPORT
            && context.caller_olean == CALLER_OLEAN
            && context.support_olean == SUPPORT_OLEAN,
        Refusal::SourceMismatch,
    )?;
    require(
        context.lean_binary_sha256 == m2::LEAN_BINARY_SHA256
            && context.exporter_binary_sha256 == m2::EXPORTER_BINARY_SHA256
            && g.source_artifact == p.source_artifact,
        Refusal::Toolchain,
    )?;
    let root = if profile == Profile::Mass {
        "LeanLoomM4.shiftedWindowMass"
    } else {
        "LeanLoomM4.regularizedPrefixEnergy"
    };
    require(
        g.declarations[r].qualified_name == LeanQualifiedName::from_dotted(root),
        Refusal::SourceMismatch,
    )?;
    let expected = closure(p, named(p, root)?)?;
    let reached = closure(g, r)?;
    require(expected.len() == reached.len(), Refusal::SourceMismatch)?;
    let side = side.get(root).ok_or(Refusal::Custody)?;
    require(reached.len() == side.len(), Refusal::Custody)?;
    // Text from Lean's side capture joins to a unique typed name, then only ids
    // are retained. Numeric and string name segments never alias on this join.
    let mut display = BTreeSet::new();
    let mut records = Vec::new();
    for id in reached {
        let d = &g.declarations[id];
        let rendered = dotted(&d.qualified_name);
        require(display.insert(rendered.clone()), Refusal::Custody)?;
        let pid = declaration(p, &d.qualified_name).map_err(|_| Refusal::SourceMismatch)?;
        require(
            expected.contains(&pid) && c.record(g, id, true)? == pc.record(p, pid, true)?,
            Refusal::SourceMismatch,
        )?;
        let (module, facts) = side.get(&rendered).ok_or(Refusal::Custody)?;
        records.push(Record {
            id,
            name: d.qualified_name.clone(),
            canonical_sha256: c.record(g, id, true)?,
            defining_module: module.clone(),
            execution_facts: facts.clone(),
        });
    }
    Ok(records)
}
fn record_bound(
    owner: usize,
    e: &Expression,
    callee: usize,
    args: &[i64],
    result: i64,
    bounds: &mut BTreeMap<(usize, u32), CallBound>,
) {
    let b = bounds
        .entry((owner, e.source.0))
        .or_insert_with(|| CallBound {
            owner,
            term: e.source,
            callee,
            argument_min: args.to_vec(),
            argument_max: args.to_vec(),
            result_max: result,
        });
    for (i, v) in args.iter().enumerate() {
        b.argument_min[i] = b.argument_min[i].min(*v);
        b.argument_max[i] = b.argument_max[i].max(*v);
    }
    b.result_max = b.result_max.max(result);
}
fn value(
    fs: &BTreeMap<usize, Function>,
    owner: usize,
    e: &Expression,
    args: &[i64],
    index: i64,
    acc: i64,
    depth: usize,
    bounds: &mut BTreeMap<(usize, u32), CallBound>,
) -> Result<i64, Refusal> {
    let rec = |e: &Expression, b: &mut BTreeMap<(usize, u32), CallBound>| {
        value(fs, owner, e, args, index, acc, depth, b)
    };
    let v = match &e.kind {
        Term::Input(i) => *args.get(*i).ok_or(Refusal::Reference)?,
        Term::Index => index,
        Term::Accumulator => acc,
        Term::Invariant => args[0],
        Term::Literal(n) => *n,
        Term::Add(a, b) => rec(a, bounds)?
            .checked_add(rec(b, bounds)?)
            .ok_or(Refusal::LiteralOverflow)?,
        Term::Mul(a, b) => rec(a, bounds)?
            .checked_mul(rec(b, bounds)?)
            .ok_or(Refusal::LiteralOverflow)?,
        Term::Conditional(a, b, y, n) => {
            if rec(a, bounds)? < rec(b, bounds)? {
                rec(y, bounds)?
            } else {
                rec(n, bounds)?
            }
        }
        Term::Call(id, a) => {
            let a = a
                .iter()
                .map(|e| rec(e, bounds))
                .collect::<Result<Vec<_>, _>>()?;
            let v = call_value(fs, *id, &a, depth + 1, bounds)?;
            record_bound(owner, e, *id, &a, v, bounds);
            v
        }
    };
    require(v >= 0, Refusal::LiteralOverflow)?;
    Ok(v)
}
fn call_value(
    fs: &BTreeMap<usize, Function>,
    id: usize,
    args: &[i64],
    depth: usize,
    bounds: &mut BTreeMap<(usize, u32), CallBound>,
) -> Result<i64, Refusal> {
    require(depth <= 4, Refusal::Cycle)?;
    let f = fs.get(&id).ok_or(Refusal::Reference)?;
    require(
        args.len() == f.arity && args.iter().all(|n| *n >= 0),
        Refusal::CalleeDomain,
    )?;
    let maximum = match f.class {
        LeafClass::M1 | LeafClass::M2A => 47,
        LeafClass::M2B | LeafClass::J1 => 255,
        LeafClass::M3Count | LeafClass::M3Sum => 31,
        LeafClass::Caller => {
            if f.arity == 2 {
                31
            } else {
                23
            }
        }
    };
    require(args.iter().all(|n| *n <= maximum), Refusal::CalleeDomain)?;
    match &f.body {
        Body::Scalar(e) => value(fs, id, e, args, 0, 0, depth, bounds),
        Body::Loop { start, step, .. } => {
            let mut acc = value(fs, id, start, args, 0, 0, depth, bounds)?;
            for index in 0..args[args.len() - 1] {
                acc = value(fs, id, step, args, index, acc, depth, bounds)?;
            }
            Ok(acc)
        }
    }
}
fn admit(
    g: &NormalizedExportV1,
    r: usize,
    context: Option<FreshModules<'_>>,
) -> Result<Admission, Refusal> {
    pinned(
        MASS,
        "9449e06f9b4283b71c4ea425bbaedc5773ae442d946029ff0edc1ee3ba425722",
    )?;
    pinned(
        ENERGY,
        "ed67ba133708a3710b8f0981529708934d74456d6f01d649e0ed8ec9577f41ce",
    )?;
    pinned(
        CORE_PIN,
        "d2db6ab74103bb1ecc1c54070c5cde728e00f60e60596478e11e306243442e54",
    )?;
    pinned(
        CALLER.as_bytes(),
        "1fed28f85ac8c132704986476ac2c2a9eb476743f05d9fe94efb499745d07afb",
    )?;
    pinned(
        SUPPORT.as_bytes(),
        "e5f12d6848100eb2024da766b00ba92ec0f3a20fff989b98416dae62c8cb8a82",
    )?;
    pinned(
        CALLER_OLEAN,
        "def762c12c7f3a0e8303d9043d03f153531f46f6be1137dc42f1c4eed646aac9",
    )?;
    pinned(
        SUPPORT_OLEAN,
        "e15d7cfeebf3f244f17cff0e086b025a9707932c59583cbb2852b43a243c3c9b",
    )?;
    pinned(
        CUSTODY.as_bytes(),
        "b10f94e8ccea627e8169169f07a049c1f6744657c60e81789b174916632d5d30",
    )?;
    let c = Canonical::new(g)?;
    let p = normalize(&decode(ENERGY).map_err(|_| Refusal::CoreRecord)?);
    let pc = Canonical::new(&p)?;
    let reg = leaf_registry(&p, &pc)?;
    let mut fs = BTreeMap::new();
    let mut order = Vec::new();
    visit(
        g,
        &c,
        r,
        r,
        &p,
        &pc,
        &reg,
        &mut BTreeSet::new(),
        &mut fs,
        &mut order,
    )?;
    let root = fs.get(&r).ok_or(Refusal::Root)?;
    require(root.class == LeafClass::Caller, Refusal::Root)?;
    let linked_depth_bound = linked_depth_bound(&fs, r);
    require(linked_depth_bound <= 4, Refusal::Profile)?;
    let profile = if root.arity == 2 {
        Profile::Mass
    } else {
        Profile::Energy
    };
    let mut edges = Vec::new();
    for f in fs.values() {
        if let Body::Scalar(e) = &f.body {
            collect_edges(f.id, e, &mut edges)
        }
    }
    require(
        (fs.len(), edges.len())
            == if profile == Profile::Mass {
                (4, 3)
            } else {
                (8, 7)
            },
        Refusal::SourceMismatch,
    )?;
    let selected = normalize(
        &decode(if profile == Profile::Mass {
            MASS
        } else {
            ENERGY
        })
        .map_err(|_| Refusal::CoreRecord)?,
    );
    let sc = Canonical::new(&selected)?;
    let records = source_gate(
        g,
        &c,
        r,
        &selected,
        &sc,
        profile,
        context.ok_or(Refusal::UnknownExecutionContext)?,
    )?;
    let cp = normalize(&decode(CORE_PIN).map_err(|_| Refusal::CoreRecord)?);
    let cc = Canonical::new(&cp)?;
    let core = core_table(g, &c, &cp, &cc)?;
    // Exhaustive finite-domain proof over decoded expressions, with checked I64
    // arithmetic. Every reached call is checked before any link is possible.
    let mut bounds = BTreeMap::new();
    let mut maximum = 0;
    if profile == Profile::Mass {
        for a in 0..=31 {
            for b in 0..=31 {
                maximum = maximum.max(call_value(&fs, r, &[a, b], 1, &mut bounds)?);
            }
        }
    } else {
        for n in 0..=22 {
            maximum = maximum.max(call_value(&fs, r, &[n], 1, &mut bounds)?);
        }
    }
    require(
        maximum <= if profile == Profile::Mass { 1457 } else { 9943 },
        Refusal::Profile,
    )?;
    require(bounds.len() == edges.len(), Refusal::Profile)?;
    Ok(Admission {
        linked_depth_bound,
        checked: Checked {
            profile,
            root: r,
            functions: fs,
        },
        order,
        edges,
        bounds: bounds.into_values().collect(),
        records,
        core,
    })
}
/// Canonical naturals only; B(23) exposes the failed SumTo -> ClampSq implication
/// explicitly. Other out-of-profile rows are refused without invoking Loom.
pub fn input(checked: &Checked, raw: &[String]) -> Result<Vec<i64>, Refusal> {
    let k = if checked.profile == Profile::Mass {
        2
    } else {
        1
    };
    require(raw.len() == k, Refusal::InvalidInput)?;
    let args = raw
        .iter()
        .map(|s| {
            require(
                !s.is_empty()
                    && s.bytes().all(|c| c.is_ascii_digit())
                    && (s == "0" || !s.starts_with('0')),
                Refusal::InvalidInput,
            )?;
            s.parse::<i64>().map_err(|_| Refusal::InvalidInput)
        })
        .collect::<Result<Vec<_>, _>>()?;
    if checked.profile == Profile::Energy && args[0] == 23 {
        // Do the real call-domain check (SumTo(23)=276), rather than a label-only
        // refusal, before applying the narrower root input interval.
        call_value(
            &checked.functions,
            checked.root,
            &args,
            1,
            &mut BTreeMap::new(),
        )?;
        return Err(Refusal::CalleeDomain);
    }
    require(
        args.iter().all(|n| {
            *n <= if checked.profile == Profile::Mass {
                31
            } else {
                22
            }
        }),
        Refusal::OutOfDomain,
    )?;
    call_value(
        &checked.functions,
        checked.root,
        &args,
        1,
        &mut BTreeMap::new(),
    )?;
    Ok(args)
}

fn target_name(f: &Function) -> String {
    match f.class {
        LeafClass::M1 => "m4_bump",
        LeafClass::M2A => "m4_triple",
        LeafClass::M2B => "m4_sum_to",
        LeafClass::J1 => "m4_clamp",
        LeafClass::M3Count => "m4_count",
        LeafClass::M3Sum => "m4_sum",
        LeafClass::Caller => {
            if f.arity == 2 {
                "m4_mass"
            } else {
                "m4_energy"
            }
        }
    }
    .to_string()
}
const K: &str = "p0_field{p0_field{f,0},0}";
const I: &str = "p0_field{p0_field{f,0},1}";
const CUT: &str = "p0_field{p0_field{f,1},0}";
const ACC: &str = "p0_field{p0_field{f,1},1}";
const ACC2: &str = "p0_field{f,1}";
fn parameter(f: &Function) -> &'static str {
    if f.arity == 2 {
        "p"
    } else if f.class == LeafClass::Caller {
        "n"
    } else {
        "x"
    }
}
fn emit_expression(
    fs: &BTreeMap<usize, Function>,
    f: &Function,
    e: &Expression,
    loop_context: bool,
    out: &mut String,
) {
    let emit = |e: &Expression, out: &mut String| emit_expression(fs, f, e, loop_context, out);
    match &e.kind {
        Term::Input(i) => {
            if f.arity == 1 {
                out.push_str(parameter(f))
            } else {
                out.push_str(&format!("p0_field{{{},{i}}}", parameter(f)))
            }
        }
        Term::Index => out.push_str(I),
        Term::Invariant => out.push_str(CUT),
        Term::Accumulator => out.push_str(if f.arity == 2 { ACC } else { ACC2 }),
        Term::Literal(n) => out.push_str(&n.to_string()),
        Term::Add(a, b) | Term::Mul(a, b) => {
            out.push_str(if matches!(e.kind, Term::Add(..)) {
                "add{"
            } else {
                "mul{"
            });
            emit(a, out);
            out.push(',');
            emit(b, out);
            out.push('}');
        }
        Term::Conditional(a, b, y, n) => {
            out.push_str("if{<{");
            emit(a, out);
            out.push(',');
            emit(b, out);
            out.push_str("},");
            emit(y, out);
            out.push(',');
            emit(n, out);
            out.push('}');
        }
        Term::Call(id, a) => {
            out.push_str(&target_name(&fs[id]));
            out.push('{');
            if a.len() == 2
                && a[0].kind == Term::Input(0)
                && a[1].kind == Term::Input(1)
                && f.arity == 2
            {
                out.push_str(parameter(f));
            } else {
                if a.len() == 2 {
                    out.push('{');
                }
                for (i, e) in a.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    emit(e, out);
                }
                if a.len() == 2 {
                    out.push('}');
                }
            }
            out.push('}');
        }
    }
}
fn emit(a: &Admission) -> String {
    let fs = &a.checked.functions;
    let mut out = String::new();
    // The receipt's order is children before parents. Emission reverses it;
    // this order is deterministic and has no effect on source call argument order.
    for id in a.order.iter().rev() {
        let f = &fs[id];
        let name = target_name(f);
        match &f.body {
            Body::Scalar(e) => {
                out += &format!("fn{{{name},{{{}}},", parameter(f));
                emit_expression(fs, f, e, false, &mut out);
                out.push_str("}\n");
            }
            Body::Loop { start, step, .. } => {
                if f.arity == 2 {
                    out += &format!(
                        "fn{{{name},{{a}},{name}_loop{{{{{{p0_field{{a,1}},0}},{{p0_field{{a,0}},"
                    );
                } else {
                    out += &format!("fn{{{name},{{a}},{name}_loop{{{{{{a,0}},");
                }
                emit_expression(fs, f, start, false, &mut out);
                out.push_str(if f.arity == 2 { "}}}}\n" } else { "}}}\n" });
                out += &format!(
                    "fn{{{name}_loop,{{f}},if{{eq{{{K},0}},{},",
                    if f.arity == 2 { ACC } else { ACC2 }
                );
                out += &format!("{name}_loop{{{{{{sub{{{K},1}},add{{{I},1}}}},");
                if f.arity == 2 {
                    out += &format!("{{{CUT},");
                }
                emit_expression(fs, f, step, true, &mut out);
                out.push_str(if f.arity == 2 { "}}}}}\n" } else { "}}}}\n" });
            }
        }
    }
    out
}

fn parse<'a>(text: &'a str, cursor: &mut usize, depth: usize) -> Result<m2::Node<'a>, Refusal> {
    require(depth <= 48, Refusal::Target)?;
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
                _ => return Err(Refusal::Target),
            }
        }
    } else {
        require(!head.is_empty(), Refusal::Target)?;
    }
    Ok(m2::Node {
        head,
        args,
        start,
        end: *cursor,
        call,
    })
}
fn atom(n: &m2::Node<'_>, text: &str) -> bool {
    !n.call && n.args.is_empty() && n.head == text
}
fn call<'a, 't>(
    n: &'a m2::Node<'t>,
    head: &str,
    count: usize,
) -> Result<&'a [m2::Node<'t>], Refusal> {
    require(
        n.call && n.head == head && n.args.len() == count,
        Refusal::Target,
    )?;
    Ok(&n.args)
}
fn slot(n: &m2::Node<'_>, param: &str, path: &[u8]) -> bool {
    if let Some((last, rest)) = path.split_last() {
        call(n, "p0_field", 2)
            .is_ok_and(|a| atom(&a[1], &last.to_string()) && slot(&a[0], param, rest))
    } else {
        atom(n, param)
    }
}
fn mapping(maps: &mut Vec<Mapping>, owner: usize, e: &Expression, n: &m2::Node<'_>, rule: &str) {
    maps.push(Mapping {
        owner,
        term: e.source,
        rule: rule.to_string(),
        start: n.start,
        end: n.end,
    });
}
/// Independent target-tree checker: never invokes either emitter and never
/// accepts a receipt in place of checking the decoded source expression.
fn check_expression(
    fs: &BTreeMap<usize, Function>,
    f: &Function,
    e: &Expression,
    n: &m2::Node<'_>,
    maps: &mut Vec<Mapping>,
) -> Result<(), Refusal> {
    let rule = match &e.kind {
        Term::Input(i) => {
            require(
                if f.arity == 1 {
                    atom(n, parameter(f))
                } else {
                    slot(n, parameter(f), &[*i as u8])
                },
                Refusal::Target,
            )?;
            "input-source-order"
        }
        Term::Index => {
            require(slot(n, "f", &[0, 1]), Refusal::Target)?;
            "index"
        }
        Term::Invariant => {
            require(slot(n, "f", &[1, 0]), Refusal::Target)?;
            "invariant"
        }
        Term::Accumulator => {
            require(
                slot(n, "f", if f.arity == 2 { &[1, 1] } else { &[1] }),
                Refusal::Target,
            )?;
            "accumulator"
        }
        Term::Literal(v) => {
            require(atom(n, &v.to_string()), Refusal::Target)?;
            "natural-literal"
        }
        Term::Add(a, b) | Term::Mul(a, b) => {
            let nodes = call(
                n,
                if matches!(e.kind, Term::Add(..)) {
                    "add"
                } else {
                    "mul"
                },
                2,
            )?;
            check_expression(fs, f, a, &nodes[0], maps)?;
            check_expression(fs, f, b, &nodes[1], maps)?;
            "checked-arithmetic"
        }
        Term::Conditional(a, b, y, z) => {
            let nodes = call(n, "if", 3)?;
            let pred = call(&nodes[0], "<", 2)?;
            check_expression(fs, f, a, &pred[0], maps)?;
            check_expression(fs, f, b, &pred[1], maps)?;
            check_expression(fs, f, y, &nodes[1], maps)?;
            check_expression(fs, f, z, &nodes[2], maps)?;
            "lazy-ite-decLt"
        }
        Term::Call(id, args) => {
            let nodes = call(n, &target_name(&fs[id]), 1)?;
            if args.len() == 2
                && f.arity == 2
                && args[0].kind == Term::Input(0)
                && args[1].kind == Term::Input(1)
            {
                require(atom(&nodes[0], parameter(f)), Refusal::Target)?;
                mapping(maps, f.id, &args[0], &nodes[0], "forward-pair-coordinate-0");
                mapping(maps, f.id, &args[1], &nodes[0], "forward-pair-coordinate-1");
            } else if args.len() == 1 {
                check_expression(fs, f, &args[0], &nodes[0], maps)?;
            } else {
                let pair = call(&nodes[0], "", 2)?;
                check_expression(fs, f, &args[0], &pair[0], maps)?;
                check_expression(fs, f, &args[1], &pair[1], maps)?;
            }
            "saturated-first-order-call"
        }
    };
    mapping(maps, f.id, e, n, rule);
    Ok(())
}
fn check_function<'a>(
    n: &'a m2::Node<'a>,
    name: &str,
    param: &str,
) -> Result<&'a m2::Node<'a>, Refusal> {
    let a = call(n, "fn", 3)?;
    require(atom(&a[0], name), Refusal::Target)?;
    let p = call(&a[1], "", 1)?;
    require(atom(&p[0], param), Refusal::Target)?;
    Ok(&a[2])
}
fn check_target(a: &Admission, text: &str) -> Result<Vec<Mapping>, Refusal> {
    let mut cursor = 0;
    let mut parsed = Vec::new();
    while cursor < text.len() {
        parsed.push(parse(text, &mut cursor, 0)?);
        require(text.as_bytes().get(cursor) == Some(&b'\n'), Refusal::Target)?;
        cursor += 1;
    }
    let expected = a
        .checked
        .functions
        .values()
        .map(|f| {
            if matches!(f.body, Body::Loop { .. }) {
                2
            } else {
                1
            }
        })
        .sum::<usize>();
    require(parsed.len() == expected, Refusal::Target)?;
    let mut used = BTreeSet::new();
    let mut maps = Vec::new();
    let fs = &a.checked.functions;
    let find = |name: &str, used: &mut BTreeSet<usize>| -> Result<usize, Refusal> {
        let ids = parsed
            .iter()
            .enumerate()
            .filter(|(_, n)| n.head == "fn" && n.args.first().is_some_and(|n| atom(n, name)))
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        require(ids.len() == 1 && used.insert(ids[0]), Refusal::Target)?;
        Ok(ids[0])
    };
    for f in fs.values() {
        let name = target_name(f);
        let i = find(&name, &mut used)?;
        match &f.body {
            Body::Scalar(e) => {
                let body = check_function(&parsed[i], &name, parameter(f))?;
                check_expression(fs, f, e, body, &mut maps)?;
            }
            Body::Loop { start, step, .. } => {
                let loop_name = format!("{name}_loop");
                let j = find(&loop_name, &mut used)?;
                let body = check_function(&parsed[i], &name, "a")?;
                let initial = call(body, &loop_name, 1)?;
                let frame = call(&initial[0], "", 2)?;
                let ki = call(&frame[0], "", 2)?;
                require(
                    if f.arity == 2 {
                        slot(&ki[0], "a", &[1])
                    } else {
                        atom(&ki[0], "a")
                    },
                    Refusal::Target,
                )?;
                require(atom(&ki[1], "0"), Refusal::Target)?;
                if f.arity == 2 {
                    let ca = call(&frame[1], "", 2)?;
                    require(slot(&ca[0], "a", &[0]), Refusal::Target)?;
                    check_expression(fs, f, start, &ca[1], &mut maps)?;
                } else {
                    check_expression(fs, f, start, &frame[1], &mut maps)?;
                }
                let body = check_function(&parsed[j], &loop_name, "f")?;
                let branch = call(body, "if", 3)?;
                let guard = call(&branch[0], "eq", 2)?;
                require(
                    slot(&guard[0], "f", &[0, 0])
                        && atom(&guard[1], "0")
                        && slot(&branch[1], "f", if f.arity == 2 { &[1, 1] } else { &[1] }),
                    Refusal::Target,
                )?;
                let recurse = call(&branch[2], &loop_name, 1)?;
                let next = call(&recurse[0], "", 2)?;
                let ki = call(&next[0], "", 2)?;
                let fuel = call(&ki[0], "sub", 2)?;
                let index = call(&ki[1], "add", 2)?;
                require(
                    slot(&fuel[0], "f", &[0, 0])
                        && atom(&fuel[1], "1")
                        && slot(&index[0], "f", &[0, 1])
                        && atom(&index[1], "1"),
                    Refusal::Target,
                )?;
                if f.arity == 2 {
                    let ca = call(&next[1], "", 2)?;
                    require(slot(&ca[0], "f", &[1, 0]), Refusal::Target)?;
                    check_expression(fs, f, step, &ca[1], &mut maps)?;
                } else {
                    check_expression(fs, f, step, &next[1], &mut maps)?;
                }
                maps.push(Mapping {
                    owner: f.id,
                    term: start.source,
                    rule: "zero-based-fuel-index-invariant-loop-frame".into(),
                    start: body.start,
                    end: body.end,
                });
            }
        }
    }
    require(used.len() == parsed.len(), Refusal::Target)?;
    maps.sort_by_key(|m| (m.owner, m.start, m.end, m.term.0, m.rule.clone()));
    Ok(maps)
}
fn receipt(a: &Admission, text: &str, mappings: Vec<Mapping>) -> Receipt {
    let profile = a.checked.profile;
    let argument_order = if profile == Profile::Mass {
        vec!["cut".into(), "n".into()]
    } else {
        vec!["n".into()]
    };
    let mut abi_order = vec!["Borrowed EnvironmentRef env".to_string()];
    abi_order.extend(argument_order.iter().map(|n| format!("Trivial I64 {n}")));
    Receipt{version:7,profile,root:a.checked.root,canonical_form:"M2B-record-v1; typed name segments; alpha hints omitted; metadata and kernel RHSs retained; theorem proofs omitted".into(),
        trust_choice:"union of the pinned B6/B7/C4 leaf core kernel records; no decision procedure executed".into(),
        context_sha256:vec![sha256(CALLER.as_bytes()),sha256(SUPPORT.as_bytes()),sha256(CALLER_OLEAN),sha256(SUPPORT_OLEAN),sha256(CUSTODY.as_bytes()),sha256(if profile==Profile::Mass {MASS} else {ENERGY}),sha256(CORE_PIN)],
        tool_sha256:vec![m2::LEAN_BINARY_SHA256.into(),m2::EXPORTER_BINARY_SHA256.into()],records:a.records.clone(),core:a.core.clone(),classes:a.checked.functions.values().map(|f|(f.id,f.class)).collect(),
        topological_order:a.order.clone(),edges:a.edges.clone(),bounds:a.bounds.clone(),output_max:a.checked.output_max(),linked_depth_bound:a.linked_depth_bound,argument_order,abi_order,target_sha256:sha256(text.as_bytes()),mappings}
}
pub fn translate(
    g: &NormalizedExportV1,
    r: usize,
    context: Option<FreshModules<'_>>,
) -> Result<Translation, Refusal> {
    let a = admit(g, r, context)?;
    let source = emit(&a);
    let maps = check_target(&a, &source)?;
    let receipt = receipt(&a, &source, maps);
    Ok(Translation { source, receipt })
}
pub fn check(
    g: &NormalizedExportV1,
    r: usize,
    context: Option<FreshModules<'_>>,
    t: &Translation,
) -> Result<Checked, Refusal> {
    let a = admit(g, r, context)?;
    let maps = check_target(&a, &t.source)?;
    require(t.receipt == receipt(&a, &t.source, maps), Refusal::Receipt)?;
    Ok(a.checked)
}
