//! M2-A experiment: pinned Nat.rec iteration, S-1 scalar loops, receipt v3.
//! No kernel rechecking, native entrance, prepared-S2 entrance or qualification.
use crate::{
    ndjson::{DefSafety, decode},
    normalized::*,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Root,
    Reference,
    Declaration,
    Toolchain,
    Type,
    NatRecord,
    Recursor,
    RecursorRecord,
    Universe,
    Motive,
    ZeroMinor,
    StepBinder,
    StepConstant,
    StepGrammar,
    MajorPremise,
    Override,
    UnknownExecutionContext,
    FreshSource,
    CoreConstant,
    InvalidInput,
    OutOfDomain,
    SourceOutputMismatch,
    Receipt,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "M2::{self:?}")
    }
}
impl std::error::Error for Refusal {}

pub const LEAN_BINARY_SHA256: &str =
    "a8040e2cab341c12116ab591fed9f761816f5f6b08554f6cc1680e86dfbba0a2";
pub const EXPORTER_BINARY_SHA256: &str =
    "13a1b9ec6784d79c9770845c536f1cebf73b8c66b8cb8a4f8a910b7b4ca81bd3";
pub const CORE_CAPTURE_SHA256: &str =
    "6e37ec5eaaa9eaf15de086ea1ecdfd9e673461ea421ee0dc838af76aa8bb501b";
const PIN: &[u8] = include_bytes!("../tests/fixtures/m2/sum_below.ndjson");
const MODULE: &str = include_str!("../tests/fixtures/m2/Milestone.lean");

/// External capture evidence. The caller must hash the actual binaries and bind
/// its export to this fresh module. NDJSON does not contain execution attributes
/// or prove binary/source provenance; these fields do not manufacture that proof.
#[derive(Clone, Copy)]
pub struct FreshModule<'a> {
    pub source: &'a str,
    pub lean_binary_sha256: &'a str,
    pub exporter_binary_sha256: &'a str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Successors(u8),
    AddAccIndex,
    AddIndexAcc,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Function,
    Signature,
    Motive,
    ZeroMinor,
    StepMinor,
    Major,
    FuelSlot,
    IndexSlot,
    AccSlot,
    Step,
    Constant,
    Local,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mapping {
    pub term: LeanExprRef,
    pub rule: Rule,
    pub start: usize,
    pub end: usize,
    /// Frame paths: fuel [0,0], index [0,1], accumulator [1].
    pub frame_slot: Vec<u8>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreTrust {
    pub declaration: usize,
    pub capture_sha256: String,
    pub lean_binary_sha256: String,
    pub exporter_binary_sha256: String,
    pub choice: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub version: u8,
    pub root: usize,
    pub nat: usize,
    pub recursor: usize,
    pub step: Step,
    pub input_min: i64,
    pub input_max: i64,
    pub output_max: i64,
    pub core: Option<CoreTrust>,
    pub mappings: Vec<Mapping>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub source: String,
    pub receipt: Receipt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    pub step: Step,
    pub input_min: i64,
    pub input_max: i64,
    pub output_max: i64,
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
                r = *parent;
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
        return Err(Refusal::Declaration);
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
        return Err(Refusal::Type);
    };
    Ok((declaration(g, &name(g, *n)?)?, universe_arguments))
}
fn is_constant(g: &NormalizedExportV1, r: LeanExprRef, id: usize) -> bool {
    matches!(constant(g, r), Ok((i, u)) if i == id && u.is_empty())
}
fn local(g: &NormalizedExportV1, r: LeanExprRef, i: u64) -> bool {
    matches!(expr(g,r), Ok(LeanExprV1::Local { de_bruijn_index }) if *de_bruijn_index == i)
}

/// Exact, deliberately layout-sensitive core-record table. We compare the
/// declaration records AND every reachable expression/name/level/declaration,
/// including recursor RHSs and Nat.add's logical-model dependency closure.
/// Nothing executes or translates that closure. A different export layout must
/// acquire a separately reviewed pin. Names only locate candidate records.
fn pin(
    g: &NormalizedExportV1,
    p: &NormalizedExportV1,
    n: &str,
    error: Refusal,
) -> Result<usize, Refusal> {
    let first = named(g, n).map_err(|_| error)?;
    let mut ds = vec![first];
    let mut seen_d = BTreeSet::new();
    let mut es = Vec::new();
    let mut seen_e = BTreeSet::new();
    let mut ns = Vec::new();
    let mut seen_n = BTreeSet::new();
    let mut ls = Vec::new();
    let mut seen_l = BTreeSet::new();
    while let Some(i) = ds.pop() {
        if !seen_d.insert(i) {
            continue;
        }
        let d = g.declarations.get(i).ok_or(error)?;
        let j = declaration(p, &d.qualified_name).map_err(|_| error)?;
        if d != &p.declarations[j] {
            return Err(error);
        }
        es.push(d.declared_type);
        es.extend(d.body);
        for dep in d.direct_dependencies.iter() {
            ds.push(declaration(g, dep).map_err(|_| error)?);
        }
        if let LeanKernelFactsV1::InductiveType { constructors, .. } = &d.kernel {
            for n in constructors.iter() {
                ds.push(declaration(g, n).map_err(|_| error)?);
            }
        }
        if let LeanKernelFactsV1::Constructor { inductive, .. } = &d.kernel {
            ds.push(declaration(g, inductive).map_err(|_| error)?);
        }
        if let LeanKernelFactsV1::Recursor { rules, .. } = &d.kernel {
            es.extend(rules.iter().map(|r| r.rhs));
        }
        for u in d.universe_parameters.iter() {
            if !p.declarations[j].universe_parameters.contains(u) {
                return Err(error);
            }
        }
    }
    while let Some(r) = es.pop() {
        if !seen_e.insert(r.0) {
            continue;
        }
        let e = expr(g, r).map_err(|_| error)?;
        if p.exprs.get(r.0 as usize) != Some(e) {
            return Err(error);
        }
        match e {
            LeanExprV1::Const {
                declaration,
                universe_arguments,
            } => {
                ns.push(*declaration);
                ls.extend(universe_arguments.iter().copied());
            }
            LeanExprV1::Sort(l) => ls.push(*l),
            LeanExprV1::App { function, argument } => es.extend([*function, *argument]),
            LeanExprV1::Lambda { binder, body } | LeanExprV1::Pi { binder, body } => {
                ns.push(binder.name_hint);
                es.extend([binder.binder_type, *body]);
            }
            LeanExprV1::Projection {
                structure, value, ..
            } => {
                ns.push(*structure);
                es.push(*value);
            }
            LeanExprV1::Let {
                name_hint,
                binder_type,
                value,
                body,
                ..
            } => {
                ns.push(*name_hint);
                es.extend([*binder_type, *value, *body]);
            }
            LeanExprV1::Metadata { value, .. } => es.push(*value),
            LeanExprV1::Literal(_) => (),
            LeanExprV1::Local { .. } => (),
        }
    }
    while let Some(r) = ls.pop() {
        if !seen_l.insert(r.0) {
            continue;
        }
        let l = g.levels.get(r.0 as usize).ok_or(error)?;
        if p.levels.get(r.0 as usize) != Some(l) {
            return Err(error);
        }
        match l {
            LeanUniverseExprV1::Zero => (),
            LeanUniverseExprV1::Successor(k) => ls.push(*k),
            LeanUniverseExprV1::Max(a, b) | LeanUniverseExprV1::IMax(a, b) => ls.extend([*a, *b]),
            LeanUniverseExprV1::Parameter(n) => ns.push(*n),
        }
    }
    while let Some(r) = ns.pop() {
        if !seen_n.insert(r.0) {
            continue;
        }
        let n = g.names.entries.get(r.0 as usize).ok_or(error)?;
        if p.names.entries.get(r.0 as usize) != Some(n) {
            return Err(error);
        }
        if let LeanNameEntryV1::Child { parent, .. } = n {
            if parent.0 >= r.0 {
                return Err(error);
            }
            ns.push(*parent);
        }
    }
    Ok(first)
}

#[derive(Clone)]
struct Admission {
    nat: usize,
    rec: usize,
    succ: usize,
    add: Option<usize>,
    ty: LeanExprRef,
    lambda: LeanExprRef,
    motive: LeanExprRef,
    zero: LeanExprRef,
    step: LeanExprRef,
    body: LeanExprRef,
    major: LeanExprRef,
}
fn lambda(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    nat: usize,
    error: Refusal,
) -> Result<LeanExprRef, Refusal> {
    match expr(g, r)? {
        LeanExprV1::Lambda { binder, body }
            if binder.mode == LeanBinderModeV1::Explicit
                && is_constant(g, binder.binder_type, nat) =>
        {
            Ok(*body)
        }
        _ => Err(error),
    }
}
fn admit(g: &NormalizedExportV1, root: usize) -> Result<Admission, Refusal> {
    if g.exprs.len() > 4096
        || g.declarations.len() > 128
        || g.names.entries.len() > 4096
        || g.levels.len() > 128
    {
        return Err(Refusal::Reference);
    }
    // Validate backwards edges before any source walk; forged normalized graphs
    // cannot turn a bounded decode into a cyclic or unbounded traversal.
    for (i, e) in g.exprs.iter().enumerate() {
        let refs = match e {
            LeanExprV1::App { function, argument } => vec![*function, *argument],
            LeanExprV1::Lambda { binder, body } | LeanExprV1::Pi { binder, body } => {
                vec![binder.binder_type, *body]
            }
            LeanExprV1::Const { declaration: n, .. } => {
                declaration(g, &name(g, *n)?)?;
                vec![]
            }
            LeanExprV1::Projection { value, .. } | LeanExprV1::Metadata { value, .. } => {
                vec![*value]
            }
            LeanExprV1::Let {
                binder_type,
                value,
                body,
                ..
            } => vec![*binder_type, *value, *body],
            _ => vec![],
        };
        if refs.iter().any(|r| r.0 as usize >= i) {
            return Err(Refusal::Reference);
        }
    }
    for d in g.declarations.iter() {
        declaration(g, &d.qualified_name)?;
    }
    let p = normalize(&decode(PIN).map_err(|_| Refusal::CoreConstant)?);
    if g.source_artifact != p.source_artifact {
        return Err(Refusal::Toolchain);
    }
    let d = g.declarations.get(root).ok_or(Refusal::Root)?;
    if d.declaration_kind != LeanDeclarationKind::Definition
        || !matches!(
            d.kernel,
            LeanKernelFactsV1::Definition {
                safety: DefSafety::Safe,
                ..
            }
        )
    {
        return Err(Refusal::Declaration);
    }
    if !d.universe_parameters.is_empty() {
        return Err(Refusal::Universe);
    }
    if d.source_artifact != g.source_artifact {
        return Err(Refusal::Toolchain);
    }
    if matches!(&d.attributes, Provided::Present(a) if !a.is_empty())
        || matches!(d.execution_status, Provided::Present(s) if s != LeanExecutionStatusV1::Safe)
    {
        return Err(Refusal::Override);
    }
    let nat = pin(g, &p, "Nat", Refusal::NatRecord)?;
    let succ = named(g, "Nat.succ")?;
    let LeanExprV1::Pi {
        binder,
        body: codomain,
    } = expr(g, d.declared_type)?
    else {
        return Err(Refusal::Type);
    };
    if binder.mode != LeanBinderModeV1::Explicit
        || !is_constant(g, binder.binder_type, nat)
        || !is_constant(g, *codomain, nat)
    {
        return Err(Refusal::Type);
    }
    let lam = d.body.ok_or(Refusal::Type)?;
    let mut head = lambda(g, lam, nat, Refusal::Type)?;
    let mut args = Vec::new();
    while let LeanExprV1::App { function, argument } = expr(g, head)? {
        args.push(*argument);
        head = *function;
    }
    args.reverse();
    let (rec, us) = constant(g, head).map_err(|_| Refusal::Recursor)?;
    if g.declarations[rec].qualified_name != LeanQualifiedName::from_dotted("Nat.rec")
        || g.declarations[rec].declaration_kind != LeanDeclarationKind::Recursor
    {
        return Err(Refusal::Recursor);
    }
    pin(g, &p, "Nat.rec", Refusal::RecursorRecord)?;
    if us.len() != 1
        || !matches!(g.levels.get(us[0].0 as usize), Some(LeanUniverseExprV1::Successor(z)) if matches!(g.levels.get(z.0 as usize),Some(LeanUniverseExprV1::Zero)))
    {
        return Err(Refusal::Universe);
    }
    let [m, z, s, n] = args.as_slice() else {
        return Err(Refusal::Recursor);
    };
    if !is_constant(g, lambda(g, *m, nat, Refusal::Motive)?, nat) {
        return Err(Refusal::Motive);
    }
    if !is_constant(g, *z, named(g, "Nat.zero")?) {
        return Err(Refusal::ZeroMinor);
    }
    let b = lambda(
        g,
        lambda(g, *s, nat, Refusal::StepBinder)?,
        nat,
        Refusal::StepBinder,
    )?;
    if !local(g, *n, 0) {
        return Err(Refusal::MajorPremise);
    }
    Ok(Admission {
        nat,
        rec,
        succ,
        add: None,
        ty: d.declared_type,
        lambda: lam,
        motive: *m,
        zero: *z,
        step: *s,
        body: b,
        major: *n,
    })
}
// Closed step grammar. Successors are bounded by the fixture's static carrier
// bound (0..3); fresh-source admission further narrows this to the captured roots.
fn step(g: &NormalizedExportV1, a: &mut Admission) -> Result<Step, Refusal> {
    let mut at = a.body;
    let mut k = 0;
    loop {
        if local(g, at, 0) {
            return Ok(Step::Successors(k));
        }
        let LeanExprV1::App { function, argument } = expr(g, at)? else {
            return Err(Refusal::StepGrammar);
        };
        if let Ok((id, us)) = constant(g, *function) {
            if id != a.succ || !us.is_empty() {
                return Err(Refusal::StepConstant);
            }
            if k == 3 {
                return Err(Refusal::StepGrammar);
            }
            k += 1;
            at = *argument;
            continue;
        }
        if k != 0 {
            return Err(Refusal::StepGrammar);
        }
        let LeanExprV1::App {
            function: h,
            argument: l,
        } = expr(g, *function)?
        else {
            return Err(Refusal::StepGrammar);
        };
        let (id, us) = constant(g, *h).map_err(|_| Refusal::StepConstant)?;
        if g.declarations[id].qualified_name != LeanQualifiedName::from_dotted("Nat.add")
            || !us.is_empty()
        {
            return Err(Refusal::StepConstant);
        }
        let p = normalize(&decode(PIN).map_err(|_| Refusal::CoreConstant)?);
        a.add = Some(pin(g, &p, "Nat.add", Refusal::CoreConstant)?);
        if local(g, *l, 0) && local(g, *argument, 1) {
            return Ok(Step::AddAccIndex);
        }
        if local(g, *l, 1) && local(g, *argument, 0) {
            return Ok(Step::AddIndexAcc);
        }
        return Err(Refusal::StepGrammar);
    }
}
fn fresh(
    g: &NormalizedExportV1,
    root: usize,
    s: Step,
    context: Option<FreshModule<'_>>,
) -> Result<(), Refusal> {
    let c = context.ok_or(Refusal::UnknownExecutionContext)?;
    if c.lean_binary_sha256 != LEAN_BINARY_SHA256
        || c.exporter_binary_sha256 != EXPORTER_BINARY_SHA256
    {
        return Err(Refusal::Toolchain);
    }
    // Exact captured module, including both declarations and whitespace. A
    // standalone selected definition is also an exact fresh-module template.
    let definitions = MODULE.split("\ndef ").collect::<Vec<_>>();
    let selected = match s {
        Step::Successors(3)
            if g.declarations[root].qualified_name
                == LeanQualifiedName::from_dotted("LeanLoomM2.triple") =>
        {
            definitions[0].to_owned() + "\n"
        }
        Step::AddAccIndex
            if g.declarations[root].qualified_name
                == LeanQualifiedName::from_dotted("LeanLoomM2.sumBelow") =>
        {
            "def ".to_owned() + definitions[1]
        }
        _ => return Err(Refusal::FreshSource),
    };
    if c.source != MODULE && c.source != selected {
        return Err(Refusal::FreshSource);
    }
    Ok(())
}
fn mapping(term: LeanExprRef, rule: Rule, start: usize, end: usize, slot: &[u8]) -> Mapping {
    Mapping {
        term,
        rule,
        start,
        end,
        frame_slot: slot.to_vec(),
    }
}
fn receipt(root: usize, a: &Admission, s: Step, mut mappings: Vec<Mapping>) -> Receipt {
    mappings.sort();
    Receipt { version:3,root,nat:a.nat,recursor:a.rec,step:s,input_min:0,input_max:255,
        output_max:match s { Step::Successors(k)=>255*i64::from(k), _=>32385 },
        core:a.add.map(|declaration| CoreTrust { declaration,capture_sha256:CORE_CAPTURE_SHA256.into(),lean_binary_sha256:LEAN_BINARY_SHA256.into(),exporter_binary_sha256:EXPORTER_BINARY_SHA256.into(),choice:"Pinned Nat.add kernel logical model and toolchain; Loom checked add implements it in the stated finite domain; brecOn body is not translated".into() }),mappings }
}
const ACC: &str = "p0_field{f,1}";
const INDEX: &str = "p0_field{p0_field{f,0},1}";
const FUEL: &str = "p0_field{p0_field{f,0},0}";
/// Producer walks actual admitted step nodes. No expected values or handwritten
/// fixture loop text enter this function.
pub fn translate(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Translation, Refusal> {
    let mut a = admit(g, root)?;
    let s = step(g, &mut a)?;
    fresh(g, root, s, context)?;
    let mut out = String::from("fn{m2_fn0,{m2_arg0},m2_loop0{{{m2_arg0,0},0}}}\n");
    let root_end = out.len() - 1;
    let major_start = out.find("{{{m2_arg0").ok_or(Refusal::Receipt)? + 3;
    let zero_start = root_end - 4;
    let loop_start = out.len();
    out.push_str("fn{m2_loop0,{f},if{eq{");
    let fuel_start = out.len();
    out.push_str(FUEL);
    out.push_str(",0},");
    let acc_start = out.len();
    out.push_str(ACC);
    out.push_str(",m2_loop0{{{sub{");
    out.push_str(FUEL);
    out.push_str(",1},add{");
    let index_start = out.len();
    out.push_str(INDEX);
    out.push_str(",1}},");
    let step_start = out.len();
    let mut maps = Vec::new();
    fn emit(
        g: &NormalizedExportV1,
        a: &Admission,
        r: LeanExprRef,
        out: &mut String,
        maps: &mut Vec<Mapping>,
    ) -> Result<(), Refusal> {
        let start = out.len();
        match expr(g, r)? {
            LeanExprV1::Local { de_bruijn_index } => {
                let (text, slot) = match de_bruijn_index {
                    0 => (ACC, &[1][..]),
                    1 => (INDEX, &[0, 1][..]),
                    _ => return Err(Refusal::StepGrammar),
                };
                out.push_str(text);
                maps.push(mapping(r, Rule::Local, start, out.len(), slot));
            }
            LeanExprV1::App { function, argument } if is_constant(g, *function, a.succ) => {
                out.push_str("add{");
                emit(g, a, *argument, out, maps)?;
                out.push(',');
                let one = out.len();
                out.push_str("1}");
                maps.push(mapping(*function, Rule::Constant, one, one + 1, &[]));
                maps.push(mapping(r, Rule::Step, start, out.len(), &[]));
            }
            LeanExprV1::App { function, argument } => {
                let LeanExprV1::App {
                    function: h,
                    argument: l,
                } = expr(g, *function)?
                else {
                    return Err(Refusal::StepGrammar);
                };
                out.push_str("add{");
                emit(g, a, *l, out, maps)?;
                out.push(',');
                emit(g, a, *argument, out, maps)?;
                out.push('}');
                maps.push(mapping(*h, Rule::Constant, start, start + 3, &[]));
                maps.push(mapping(*function, Rule::Step, start, out.len(), &[]));
                maps.push(mapping(r, Rule::Step, start, out.len(), &[]));
            }
            _ => return Err(Refusal::StepGrammar),
        }
        Ok(())
    }
    emit(g, &a, a.body, &mut out, &mut maps)?;
    let step_end = out.len();
    out.push_str("}}}}\n");
    maps.extend([
        mapping(a.lambda, Rule::Function, 0, out.len(), &[]),
        mapping(a.ty, Rule::Signature, 0, root_end, &[]),
        mapping(a.motive, Rule::Motive, loop_start, out.len() - 1, &[]),
        mapping(a.zero, Rule::ZeroMinor, zero_start, zero_start + 1, &[1]),
        mapping(a.step, Rule::StepMinor, step_start, step_end, &[]),
        mapping(a.major, Rule::Major, major_start, major_start + 7, &[0, 0]),
        mapping(
            a.major,
            Rule::FuelSlot,
            fuel_start,
            fuel_start + FUEL.len(),
            &[0, 0],
        ),
        mapping(
            a.step,
            Rule::IndexSlot,
            index_start,
            index_start + INDEX.len(),
            &[0, 1],
        ),
        mapping(
            a.step,
            Rule::AccSlot,
            acc_start,
            acc_start + ACC.len(),
            &[1],
        ),
    ]);
    Ok(Translation {
        source: out,
        receipt: receipt(root, &a, s, maps),
    })
}

#[derive(Debug)]
pub(crate) struct Node<'a> {
    pub(crate) head: &'a str,
    pub(crate) args: Vec<Node<'a>>,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) call: bool,
}
/// Independent target parser: no producer strings, emission, offsets, or receipt
/// fields are used to parse or decide which graph term each target span denotes.
pub(crate) fn parse<'a>(
    text: &'a str,
    cursor: &mut usize,
    depth: usize,
) -> Result<Node<'a>, Refusal> {
    if depth > 32 {
        return Err(Refusal::SourceOutputMismatch);
    }
    let start = *cursor;
    let b = text.as_bytes();
    while b
        .get(*cursor)
        .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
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
                _ => return Err(Refusal::SourceOutputMismatch),
            }
        }
    } else if head.is_empty() {
        return Err(Refusal::SourceOutputMismatch);
    }
    Ok(Node {
        head,
        args,
        start,
        end: *cursor,
        call,
    })
}
pub(crate) fn shape<'a, 'b>(
    n: &'b Node<'a>,
    head: &str,
    arity: usize,
) -> Result<&'b [Node<'a>], Refusal> {
    if n.head != head || n.args.len() != arity || n.call != (arity != 0) {
        return Err(Refusal::SourceOutputMismatch);
    }
    Ok(&n.args)
}
pub(crate) fn atom(n: &Node<'_>, s: &str) -> Result<(), Refusal> {
    shape(n, s, 0).map(|_| ())
}
pub(crate) fn field(n: &Node<'_>, path: &[u8]) -> Result<(), Refusal> {
    if path.is_empty() {
        return atom(n, "f");
    }
    let a = shape(n, "p0_field", 2)?;
    atom(&a[1], if path[path.len() - 1] == 0 { "0" } else { "1" })?;
    field(&a[0], &path[..path.len() - 1])
}
pub fn check(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
    t: &Translation,
) -> Result<Checked, Refusal> {
    let mut a = admit(g, root)?;
    let s = step(g, &mut a)?;
    fresh(g, root, s, context)?;
    let mut c = 0;
    let f = parse(&t.source, &mut c, 0)?;
    if t.source.as_bytes().get(c) != Some(&b'\n') {
        return Err(Refusal::SourceOutputMismatch);
    }
    c += 1;
    let l = parse(&t.source, &mut c, 0)?;
    if t.source.as_bytes().get(c) != Some(&b'\n') || c + 1 != t.source.len() {
        return Err(Refusal::SourceOutputMismatch);
    }
    let fa = shape(&f, "fn", 3)?;
    atom(&fa[0], "m2_fn0")?;
    let binder = shape(&fa[1], "", 1)?;
    atom(&binder[0], "m2_arg0")?;
    let init = shape(&fa[2], "m2_loop0", 1)?;
    let frame = shape(&init[0], "", 2)?;
    let pair = shape(&frame[0], "", 2)?;
    atom(&pair[0], "m2_arg0")?;
    atom(&pair[1], "0")?;
    atom(&frame[1], "0")?;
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
        mapping(a.lambda, Rule::Function, 0, t.source.len(), &[]),
        mapping(a.ty, Rule::Signature, f.start, f.end, &[]),
        mapping(a.motive, Rule::Motive, l.start, l.end, &[]),
        mapping(a.zero, Rule::ZeroMinor, frame[1].start, frame[1].end, &[1]),
        mapping(a.step, Rule::StepMinor, next[1].start, next[1].end, &[]),
        mapping(a.major, Rule::Major, pair[0].start, pair[0].end, &[0, 0]),
        mapping(a.major, Rule::FuelSlot, eq[0].start, eq[0].end, &[0, 0]),
        mapping(a.step, Rule::IndexSlot, add[0].start, add[0].end, &[0, 1]),
        mapping(a.step, Rule::AccSlot, branch[1].start, branch[1].end, &[1]),
    ];
    // Iterative graph/target lockstep, separate from the recursive emitter.
    let mut todo = vec![(a.body, &next[1])];
    while let Some((r, n)) = todo.pop() {
        match expr(g, r)? {
            LeanExprV1::Local { de_bruijn_index } => {
                let path = match de_bruijn_index {
                    0 => &[1][..],
                    1 => &[0, 1][..],
                    _ => return Err(Refusal::StepGrammar),
                };
                field(n, path)?;
                maps.push(mapping(r, Rule::Local, n.start, n.end, path));
            }
            LeanExprV1::App { function, argument } if is_constant(g, *function, a.succ) => {
                let na = shape(n, "add", 2)?;
                atom(&na[1], "1")?;
                todo.push((*argument, &na[0]));
                maps.push(mapping(
                    *function,
                    Rule::Constant,
                    na[1].start,
                    na[1].end,
                    &[],
                ));
                maps.push(mapping(r, Rule::Step, n.start, n.end, &[]));
            }
            LeanExprV1::App { function, argument } => {
                let LeanExprV1::App {
                    function: h,
                    argument: left,
                } = expr(g, *function)?
                else {
                    return Err(Refusal::StepGrammar);
                };
                let na = shape(n, "add", 2)?;
                todo.extend([(*left, &na[0]), (*argument, &na[1])]);
                maps.push(mapping(
                    *h,
                    Rule::Constant,
                    n.start,
                    n.start + n.head.len(),
                    &[],
                ));
                maps.push(mapping(*function, Rule::Step, n.start, n.end, &[]));
                maps.push(mapping(r, Rule::Step, n.start, n.end, &[]));
            }
            _ => return Err(Refusal::StepGrammar),
        }
    }
    let expected = receipt(root, &a, s, maps);
    if t.receipt != expected {
        return Err(Refusal::Receipt);
    }
    Ok(Checked {
        step: s,
        input_min: 0,
        input_max: 255,
        output_max: expected.output_max,
    })
}
/// Domain admission is called before linking the translated source.
pub fn input_i64(n: i64) -> Result<i64, Refusal> {
    if (0..=255).contains(&n) {
        Ok(n)
    } else {
        Err(Refusal::OutOfDomain)
    }
}
pub fn input(s: &str) -> Result<i64, Refusal> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return Err(Refusal::InvalidInput);
    }
    let n = s.parse::<i64>().map_err(|_| Refusal::OutOfDomain)?;
    input_i64(n)
}
