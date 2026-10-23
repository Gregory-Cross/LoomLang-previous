//! M6: bounded Nat-valued comparison and truncated-subtraction experiment.
//! Fresh subject admission is by kernel shape, not root name or installed answer.
//! M1--M5 and their parsers, adapters, tests and fixtures are unchanged.
pub use crate::m5::FreshModule;
use crate::{m2, ndjson::DefSafety, normalized::*};
use master_graph_types::canonical::sha256;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Reference,
    ArithmeticConstant,
    ArithmeticShape,
    Toolchain,
    UnknownExecutionContext,
    Custody,
    ForeignRecord,
    CoreRecord,
    Root,
    Definition,
    Override,
    MutualRecursion,
    Universe,
    NonNatArgument,
    Arity,
    Result,
    Shape,
    Condition,
    Decision,
    LiteralOverflow,
    InvalidInput,
    OutOfDomain,
    Target,
    Receipt,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "M6::{self:?}")
    }
}
impl std::error::Error for Refusal {}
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
        match g.names.entries.get(r.0 as usize).ok_or(Refusal::Reference)? {
            LeanNameEntryV1::Empty => {
                parts.reverse();
                return Ok(LeanQualifiedName { segments: parts.into() });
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
fn spine(g: &NormalizedExportV1, mut r: LeanExprRef) -> Result<(LeanExprRef, Vec<LeanExprRef>), Refusal> {
    let mut a = Vec::new();
    while let LeanExprV1::App { function, argument } = expr(g, r)? {
        a.push(*argument);
        r = *function;
    }
    a.reverse();
    Ok((r, a))
}
fn lam(g: &NormalizedExportV1, r: LeanExprRef, e: Refusal) -> Result<(LeanExprRef, LeanExprRef), Refusal> {
    match expr(g, r)? {
        LeanExprV1::Lambda { binder, body } if binder.mode == LeanBinderModeV1::Explicit => {
            Ok((binder.binder_type, *body))
        }
        _ => Err(e),
    }
}
fn pi(g: &NormalizedExportV1, r: LeanExprRef, e: Refusal) -> Result<(LeanExprRef, LeanExprRef), Refusal> {
    match expr(g, r)? {
        LeanExprV1::Pi { binder, body } if binder.mode == LeanBinderModeV1::Explicit => Ok((binder.binder_type, *body)),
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
        if g.exprs.len() > 4096 || g.names.entries.len() > 8192 || g.levels.len() > 256 || g.declarations.len() > 256 {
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
                LeanUniverseExprV1::Parameter(n) => hash("parameter", &[qualified(&name(g, *n)?).to_vec()]),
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
                LeanExprV1::Sort(l) => hash("sort", &[levels.get(l.0 as usize).ok_or(Refusal::Reference)?.to_vec()]),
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
                LeanExprV1::Local { de_bruijn_index } => hash("local", &[de_bruijn_index.to_be_bytes().to_vec()]),
                LeanExprV1::App { function, argument } => hash("app", &[get(*function)?, get(*argument)?]),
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
                } => hash("let", &[get(*binder_type)?, get(*value)?, get(*body)?, debug(nondep)]),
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
                LeanExprV1::Literal(LeanLiteralV1::Natural(n)) => hash("natural", &[n.as_bytes().to_vec()]),
                LeanExprV1::Literal(LeanLiteralV1::String(s)) => hash("string", &[s.as_bytes().to_vec()]),
                LeanExprV1::Metadata { value, data } => hash("metadata", &[get(*value)?, debug(data)]),
            };
            exprs.push(h);
        }
        Ok(Self { levels, exprs })
    }
    fn term(&self, r: LeanExprRef) -> Result<Vec<u8>, Refusal> {
        Ok(self.exprs.get(r.0 as usize).ok_or(Refusal::Reference)?.to_vec())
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
                let mut p = vec![debug(&(num_params, num_indices, num_motives, num_minors, k, is_unsafe))];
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
fn is_const(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef, n: &str, universes: &[u8]) -> bool {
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
                LeanExprV1::Const { declaration: n, .. } => todo.push(declaration(g, &name(g, *n)?)?),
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
                LeanExprV1::Projection { structure, value, .. } => {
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
                        .insert(root.to_string(), n.parse::<usize>().map_err(|_| Refusal::Custody)?)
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
    require(!counts.is_empty() && counts.len() == result.len(), Refusal::Custody)?;
    for (root, n) in counts {
        require(result.get(&root).is_some_and(|m| m.len() == n), Refusal::Custody)?;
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

const CORE: &str = include_str!("../tests/fixtures/m6/core.tsv");
const CORE_SHA: &str = "16829933b3802a0dbe6078cb6d7825b41924d74b8f614ed4148d286e68e4b4e5";
const TOOL_PIN: &[u8] = include_bytes!("../tests/fixtures/m6/leIf.ndjson");
const TOOL_PIN_SHA: &str = "01b7056649c27cd7a2a9a6abae694e40f45f706698c7612df1db418430dd8866";
const DOMAIN_MAX: i64 = 15;
const FUNCTION: &str = "m6_fn0";
const ARGUMENT: &str = "m6_arg0";
const RADIX: i64 = DOMAIN_MAX + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Le,
    Eq,
    Ne,
    Sub,
    Pred,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    arity: usize,
    output_max: i64,
}
impl Checked {
    pub fn arity(self) -> usize {
        self.arity
    }
    pub fn domain_max(self) -> i64 {
        DOMAIN_MAX
    }
    pub fn output_max(self) -> i64 {
        self.output_max
    }
    pub fn root_name(self) -> &'static str {
        FUNCTION
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: usize,
    pub name: LeanQualifiedName,
    pub canonical_sha256: Digest,
    pub defining_module: String,
    pub execution_facts: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Root,
    Signature,
    Body,
    Decision,
    Operand,
    SyntheticOne,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mapping {
    pub term: LeanExprRef,
    pub rule: Rule,
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub version: u8,
    pub root: usize,
    pub operation: Operation,
    pub arity: usize,
    pub domain: [i64; 2],
    pub output_max: i64,
    pub canonical_form: String,
    pub trust_choice: String,
    pub module: String,
    pub context_sha256: Vec<Digest>,
    pub tool_sha256: Vec<String>,
    pub core_table_sha256: String,
    pub records: Vec<Record>,
    pub abi_order: Vec<String>,
    pub target_sha256: Digest,
    pub mappings: Vec<Mapping>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub source: String,
    pub receipt: Receipt,
}
#[derive(Clone, Copy)]
enum Value {
    Argument(usize),
    Literal(i64),
}
#[derive(Clone, Copy)]
struct Operand {
    term: LeanExprRef,
    value: Value,
    synthetic: bool,
}
struct Admission {
    root: usize,
    root_type: LeanExprRef,
    root_lambda: LeanExprRef,
    body: LeanExprRef,
    decision: Option<LeanExprRef>,
    operation: Operation,
    left: Operand,
    right: Operand,
    checked: Checked,
    module: String,
    context_sha256: Vec<Digest>,
    records: Vec<Record>,
}

fn operand(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef, arity: usize) -> Result<Operand, Refusal> {
    let value = if let LeanExprV1::Local { de_bruijn_index } = expr(g, r)? {
        let k = usize::try_from(*de_bruijn_index).map_err(|_| Refusal::Shape)?;
        require(k < arity, Refusal::Shape)?;
        Value::Argument(arity - 1 - k)
    } else {
        let (h, a) = spine(g, r)?;
        require(
            is_const(g, c, h, "OfNat.ofNat", &[0]) && a.len() == 3 && is_nat(g, c, a[0]),
            Refusal::Shape,
        )?;
        let LeanExprV1::Literal(LeanLiteralV1::Natural(digits)) = expr(g, a[1])? else {
            return Err(Refusal::Shape);
        };
        require(
            !digits.is_empty()
                && digits.bytes().all(|b| b.is_ascii_digit())
                && (digits.as_ref() == "0" || !digits.starts_with('0')),
            Refusal::LiteralOverflow,
        )?;
        let n = digits.parse::<i64>().map_err(|_| Refusal::LiteralOverflow)?;
        let (ih, ia) = spine(g, a[2])?;
        require(
            is_const(g, c, ih, "instOfNatNat", &[]) && ia.len() == 1 && c.term(ia[0])? == c.term(a[1])?,
            Refusal::Shape,
        )?;
        Value::Literal(n)
    };
    Ok(Operand {
        term: r,
        value,
        synthetic: false,
    })
}
fn literal_is(g: &NormalizedExportV1, c: &Canonical, r: LeanExprRef, n: i64, arity: usize) -> bool {
    matches!(operand(g,c,r,arity),Ok(Operand {value:Value::Literal(v),..}) if v==n)
}
fn same(c: &Canonical, a: LeanExprRef, b: LeanExprRef) -> Result<(), Refusal> {
    require(c.term(a)? == c.term(b)?, Refusal::Decision)
}
fn shape_profile(g: &NormalizedExportV1, c: &Canonical, root: usize) -> Result<Admission, Refusal> {
    let d = g.declarations.get(root).ok_or(Refusal::Root)?;
    check_definition(g, root, Refusal::Definition)?;
    require(d.universe_parameters.is_empty(), Refusal::Universe)?;
    let root_lambda = d.body.ok_or(Refusal::Definition)?;
    let (mut ty, mut body, mut arity) = (d.declared_type, root_lambda, 0);
    while matches!(expr(g, ty)?, LeanExprV1::Pi { .. }) {
        require(arity < 2, Refusal::Arity)?;
        let (dom, cod) = pi(g, ty, Refusal::NonNatArgument)?;
        let (bty, next) = lam(g, body, Refusal::NonNatArgument)?;
        require(is_nat(g, c, dom) && is_nat(g, c, bty), Refusal::NonNatArgument)?;
        arity += 1;
        ty = cod;
        body = next;
    }
    require(arity > 0, Refusal::Arity)?;
    require(is_nat(g, c, ty), Refusal::Result)?;
    let (h, a) = spine(g, body)?;
    let (operation, left, right, decision) = if is_const(g, c, h, "ite", &[1]) {
        require(
            a.len() == 5 && is_nat(g, c, a[0]) && literal_is(g, c, a[3], 1, arity) && literal_is(g, c, a[4], 0, arity),
            Refusal::Shape,
        )?;
        let (ph, pa) = spine(g, a[1])?;
        let (dh, da) = spine(g, a[2])?;
        let (op, l, r, eq_dec) = if is_const(g, c, ph, "LE.le", &[0]) {
            require(
                pa.len() == 4 && is_nat(g, c, pa[0]) && is_const(g, c, pa[1], "instLENat", &[]),
                Refusal::Condition,
            )?;
            require(is_const(g, c, dh, "Nat.decLe", &[]) && da.len() == 2, Refusal::Decision)?;
            same(c, pa[2], da[0])?;
            same(c, pa[3], da[1])?;
            (Operation::Le, pa[2], pa[3], None)
        } else if is_const(g, c, ph, "Eq", &[1]) || is_const(g, c, ph, "Ne", &[1]) {
            require(pa.len() == 3 && is_nat(g, c, pa[0]), Refusal::Condition)?;
            if is_const(g, c, ph, "Ne", &[1]) {
                require(
                    is_const(g, c, dh, "instDecidableNot", &[]) && da.len() == 2,
                    Refusal::Decision,
                )?;
                let (eh, ea) = spine(g, da[0])?;
                require(
                    is_const(g, c, eh, "Eq", &[1]) && ea.len() == 3 && is_nat(g, c, ea[0]),
                    Refusal::Decision,
                )?;
                same(c, pa[1], ea[1])?;
                same(c, pa[2], ea[2])?;
                (Operation::Ne, pa[1], pa[2], Some(da[1]))
            } else {
                (Operation::Eq, pa[1], pa[2], Some(a[2]))
            }
        } else {
            return Err(Refusal::Condition);
        };
        if let Some(eq) = eq_dec {
            let (eh, ea) = spine(g, eq)?;
            require(
                is_const(g, c, eh, "instDecidableEqNat", &[]) && ea.len() == 2,
                Refusal::Decision,
            )?;
            same(c, l, ea[0])?;
            same(c, r, ea[1])?;
        }
        (op, operand(g, c, l, arity)?, operand(g, c, r, arity)?, Some(a[2]))
    } else if is_const(g, c, h, "HSub.hSub", &[0, 0, 0]) {
        require(a.len() == 6 && a[..3].iter().all(|r| is_nat(g, c, *r)), Refusal::Shape)?;
        let (ih, ia) = spine(g, a[3])?;
        require(
            is_const(g, c, ih, "instHSub", &[0])
                && ia.len() == 2
                && is_nat(g, c, ia[0])
                && is_const(g, c, ia[1], "instSubNat", &[]),
            Refusal::Shape,
        )?;
        (
            Operation::Sub,
            operand(g, c, a[4], arity)?,
            operand(g, c, a[5], arity)?,
            None,
        )
    } else if is_const(g, c, h, "Nat.sub", &[]) {
        require(a.len() == 2, Refusal::Shape)?;
        (
            Operation::Sub,
            operand(g, c, a[0], arity)?,
            operand(g, c, a[1], arity)?,
            None,
        )
    } else if is_const(g, c, h, "Nat.pred", &[]) {
        require(a.len() == 1, Refusal::Shape)?;
        (
            Operation::Pred,
            operand(g, c, a[0], arity)?,
            Operand {
                term: body,
                value: Value::Literal(1),
                synthetic: true,
            },
            None,
        )
    } else {
        return Err(Refusal::Shape);
    };
    // Card 2's seven shapes, independent of root/module names. Both binary coordinates must be present so the
    // scalar receiver packs the complete binary input; unary subtraction is precisely predecessor.
    require(
        matches!(left.value, Value::Argument(0))
            && if arity == 2 {
                operation != Operation::Pred && matches!(right.value, Value::Argument(1))
            } else {
                matches!(operation, Operation::Sub | Operation::Pred) && matches!(right.value, Value::Literal(1))
            },
        Refusal::Shape,
    )?;
    let mut maximum = 0;
    for a in 0..=DOMAIN_MAX {
        for b in 0..=if arity == 2 { DOMAIN_MAX } else { 0 } {
            let value = |o: Operand| match o.value {
                Value::Argument(0) => a,
                Value::Argument(1) => b,
                Value::Argument(_) => unreachable!(),
                Value::Literal(n) => n,
            };
            let (l, r) = (value(left), value(right));
            let result = match operation {
                Operation::Le => i64::from(l <= r),
                Operation::Eq => i64::from(l == r),
                Operation::Ne => i64::from(l != r),
                Operation::Sub | Operation::Pred => {
                    if l < r {
                        0
                    } else {
                        l.checked_sub(r).ok_or(Refusal::LiteralOverflow)?
                    }
                }
            };
            maximum = maximum.max(result);
        }
    }
    Ok(Admission {
        root,
        root_type: d.declared_type,
        root_lambda,
        body,
        decision,
        operation,
        left,
        right,
        checked: Checked {
            arity,
            output_max: maximum,
        },
        module: String::new(),
        context_sha256: vec![],
        records: vec![],
    })
}

fn admit(g: &NormalizedExportV1, r: usize, context: Option<FreshModule<'_>>) -> Result<Admission, Refusal> {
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
    require(
        hex(&sha256(TOOL_PIN)) == TOOL_PIN_SHA && hex(&sha256(CORE.as_bytes())) == CORE_SHA,
        Refusal::CoreRecord,
    )?;
    let p = normalize(&crate::ndjson::decode(TOOL_PIN).map_err(|_| Refusal::CoreRecord)?);
    // Only producer metadata is compared with this capture, never the candidate root or source.
    require(g.source_artifact == p.source_artifact, Refusal::Toolchain)?;
    let mut a = shape_profile(g, &c, r)?;
    let reached = closure(g, r)?;
    let side = custody(context.custody)?;
    let block = side
        .get(&dotted(&g.declarations[r].qualified_name))
        .ok_or(Refusal::Custody)?;
    require(block.len() == reached.len(), Refusal::Custody)?;
    let mut pins = BTreeMap::new();
    for line in CORE.lines() {
        let v = line.split('\t').collect::<Vec<_>>();
        require(
            v.len() == 4 && pins.insert(v[0], (v[1], v[2], v[3])).is_none(),
            Refusal::CoreRecord,
        )?;
    }
    let mut displays = BTreeSet::new();
    for id in reached {
        let d = &g.declarations[id];
        let n = dotted(&d.qualified_name);
        require(displays.insert(n.clone()), Refusal::Custody)?;
        let (module, facts) = block.get(&n).ok_or(Refusal::Custody)?;
        let digest = c.record(g, id)?;
        if id == r {
            require(
                module == context.module
                    && facts.starts_with("kind definition safety=safe hints=")
                    && facts.ends_with(" levels 0 extern false implemented_by none noncomputable false"),
                Refusal::Custody,
            )?;
        } else {
            let (pin, pm, pf) = pins.get(n.as_str()).ok_or(Refusal::ForeignRecord)?;
            require(hex(&digest) == *pin, Refusal::CoreRecord)?;
            require(module == pm && facts == pf, Refusal::Custody)?;
        }
        a.records.push(Record {
            id,
            name: d.qualified_name.clone(),
            canonical_sha256: digest,
            defining_module: module.clone(),
            execution_facts: facts.clone(),
        });
    }
    a.module = context.module.into();
    a.context_sha256 = vec![
        sha256(context.source.as_bytes()),
        sha256(context.olean),
        sha256(context.custody.as_bytes()),
    ];
    Ok(a)
}
fn render_operand(o: Operand, arity: usize) -> String {
    match o.value {
        Value::Argument(0) if arity == 2 => format!("div{{{ARGUMENT},{RADIX}}}"),
        Value::Argument(1) if arity == 2 => format!("mod{{{ARGUMENT},{RADIX}}}"),
        Value::Argument(_) => ARGUMENT.into(),
        Value::Literal(n) => n.to_string(),
    }
}
fn receipt(a: &Admission, text: &str, mut mappings: Vec<Mapping>) -> Receipt {
    mappings.sort();
    let abi = vec![
        "Borrowed EnvironmentRef env".into(),
        if a.checked.arity == 2 {
            "Trivial I64 packed = 16*arg0+arg1; arg0=packed/16, arg1=packed%16".into()
        } else {
            "Trivial I64 arg0".into()
        },
    ];
    Receipt {
        version:10,root:a.root,operation:a.operation,arity:a.checked.arity,domain:[0,DOMAIN_MAX],output_max:a.checked.output_max,
        canonical_form:"M2B-record-v1; typed names, binder modes, metadata, full recursor RHSs; theorem types only; alpha hints omitted".into(),
        trust_choice:"Pinned Lean 4.34.0 and exporter bytes, 81 canonical core records and exact per-record defining modules/execution facts from E capture. Core decision procedures/proofs are trusted models, never emitted or run. Nat <= and equality use scalar comparisons; Ne negates equality; Nat.sub/pred use a lazy scalar branch so checked I64 subtraction runs only when left >= right. The theorem walk stops at types, matching fresh Lean custody. Root/source/olean are fresh provenance, never compared with an installed answer; capture custody must establish their common environment.".into(),
        module:a.module.clone(),context_sha256:a.context_sha256.clone(),tool_sha256:vec![m2::LEAN_BINARY_SHA256.into(),m2::EXPORTER_BINARY_SHA256.into()],core_table_sha256:CORE_SHA.into(),records:a.records.clone(),abi_order:abi,target_sha256:sha256(text.as_bytes()),mappings,
    }
}
pub fn translate(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Translation, Refusal> {
    let a = admit(g, root, context)?;
    let (l, r) = (
        render_operand(a.left, a.checked.arity),
        render_operand(a.right, a.checked.arity),
    );
    let body = match a.operation {
        Operation::Le => format!("if{{<{{{r},{l}}},0,1}}"),
        Operation::Eq => format!("if{{eq{{{l},{r}}},1,0}}"),
        Operation::Ne => format!("if{{eq{{{l},{r}}},0,1}}"),
        Operation::Sub | Operation::Pred => format!("if{{<{{{l},{r}}},0,sub{{{l},{r}}}}}"),
    };
    // A fixed-radix scalar ABI keeps the existing J1 route unchanged; all coordinates are validated before packing.
    let source = format!("fn{{{FUNCTION},{{{}}},{body}}}\n", ARGUMENT);
    let mappings = target(&a, &source).map_err(|_| Refusal::Target)?;
    Ok(Translation {
        receipt: receipt(&a, &source, mappings),
        source,
    })
}
/// Re-admits the source and independently parses the target; never calls the emitter.
pub fn check(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
    t: &Translation,
) -> Result<Checked, Refusal> {
    let a = admit(g, root, context)?;
    require(t.source.len() <= 4096, Refusal::Target)?;
    let maps = target(&a, &t.source).map_err(|_| Refusal::Target)?;
    require(t.receipt == receipt(&a, &t.source, maps), Refusal::Receipt)?;
    Ok(a.checked)
}
fn target(a: &Admission, text: &str) -> Result<Vec<Mapping>, m2::Refusal> {
    use crate::m2::{Node, atom, shape};
    let mut cursor = 0;
    let f = parse(text, &mut cursor, 0)?;
    if text.as_bytes().get(cursor) != Some(&b'\n') || cursor + 1 != text.len() {
        return Err(m2::Refusal::SourceOutputMismatch);
    };
    let fa = shape(&f, "fn", 3)?;
    atom(&fa[0], FUNCTION)?;
    let parameters = shape(&fa[1], "", 1)?;
    atom(&parameters[0], ARGUMENT)?;
    let branch = shape(&fa[2], "if", 3)?;
    let comparison = shape(
        &branch[0],
        if matches!(a.operation, Operation::Eq | Operation::Ne) {
            "eq"
        } else {
            "<"
        },
        2,
    )?;
    let mut maps = vec![
        Mapping {
            term: a.root_lambda,
            rule: Rule::Root,
            start: 0,
            end: text.len(),
        },
        Mapping {
            term: a.root_type,
            rule: Rule::Signature,
            start: f.start,
            end: f.end,
        },
        Mapping {
            term: a.body,
            rule: Rule::Body,
            start: fa[2].start,
            end: fa[2].end,
        },
    ];
    if let Some(term) = a.decision {
        maps.push(Mapping {
            term,
            rule: Rule::Decision,
            start: branch[0].start,
            end: branch[0].end,
        });
    }
    let mut read = |o: Operand, n: &Node<'_>| -> Result<(), m2::Refusal> {
        match o.value {
            Value::Argument(i) if a.checked.arity == 2 => {
                let decoder = shape(n, if i == 0 { "div" } else { "mod" }, 2)?;
                atom(&decoder[0], ARGUMENT)?;
                atom(&decoder[1], &RADIX.to_string())?;
            }
            Value::Argument(_) => atom(n, ARGUMENT)?,
            Value::Literal(v) => atom(n, &v.to_string())?,
        };
        maps.push(Mapping {
            term: o.term,
            rule: if o.synthetic { Rule::SyntheticOne } else { Rule::Operand },
            start: n.start,
            end: n.end,
        });
        Ok(())
    };
    match a.operation {
        Operation::Le => {
            read(a.right, &comparison[0])?;
            read(a.left, &comparison[1])?;
            atom(&branch[1], "0")?;
            atom(&branch[2], "1")?;
        }
        Operation::Eq | Operation::Ne => {
            read(a.left, &comparison[0])?;
            read(a.right, &comparison[1])?;
            atom(&branch[1], if a.operation == Operation::Eq { "1" } else { "0" })?;
            atom(&branch[2], if a.operation == Operation::Eq { "0" } else { "1" })?;
        }
        Operation::Sub | Operation::Pred => {
            read(a.left, &comparison[0])?;
            read(a.right, &comparison[1])?;
            atom(&branch[1], "0")?;
            let subtraction = shape(&branch[2], "sub", 2)?;
            read(a.left, &subtraction[0])?;
            read(a.right, &subtraction[1])?;
        }
    }
    Ok(maps)
}
/// A receiver-validated row: the raw Nat coordinates and its scalar callable ABI word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Input {
    arguments: Vec<i64>,
    abi: i64,
}
impl Input {
    pub fn arguments(&self) -> &[i64] {
        &self.arguments
    }
    pub fn abi_value(&self) -> i64 {
        self.abi
    }
}
/// Every coordinate is range-checked before packing and before link, including warm repeats.
pub fn input(checked: Checked, raw: &[String]) -> Result<Input, Refusal> {
    require(raw.len() == checked.arity, Refusal::Arity)?;
    let arguments = raw
        .iter()
        .map(|s| {
            require(
                !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s == "0" || !s.starts_with('0')),
                Refusal::InvalidInput,
            )?;
            let n = s.parse::<i64>().map_err(|_| Refusal::OutOfDomain)?;
            require((0..=DOMAIN_MAX).contains(&n), Refusal::OutOfDomain)?;
            Ok(n)
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    let abi = if checked.arity == 2 {
        arguments[0]
            .checked_mul(RADIX)
            .and_then(|n| n.checked_add(arguments[1]))
            .ok_or(Refusal::OutOfDomain)?
    } else {
        arguments[0]
    };
    Ok(Input { arguments, abi })
}
