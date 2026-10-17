//! Proposed M1 experiment only. This does not widen G3 or grant a runtime entrance.
//! UNKNOWN execution metadata needs separately bound, strict fresh-module source.
use crate::ndjson::DefSafety;
#[cfg(test)]
use crate::ndjson::decode;
use crate::normalized::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Root,
    Reference,
    Declaration,
    Type,
    Universe,
    NatRecord,
    WrongBinder,
    Recursor,
    UnknownConstant,
    Grammar,
    UnknownExecutionContext,
    Override,
    FreshSource,
    InvalidInput,
    OutOfDomain,
    SourceOutputMismatch,
    Receipt,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "M1::{self:?}")
    }
}
impl std::error::Error for Refusal {}

/// External source evidence, not an assertion that the NDJSON exports attributes.
/// The caller must bind its actual fresh capture/toolchain to these source bytes.
#[derive(Clone, Copy)]
pub struct FreshModule<'a> {
    pub source: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rule {
    Function,
    Signature,
    PiBinder,
    LambdaBinder,
    Domain,
    Codomain,
    LambdaDomain,
    Local,
    Add,
    Constructor,
    I64Identity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Mapping {
    pub term: LeanExprRef,
    pub rule: Rule,
    pub binder_index: Option<u64>,
    pub start: usize,
    pub end: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub version: u8,
    pub root: usize,
    pub nat: usize,
    pub zero: usize,
    pub successor: usize,
    pub mappings: Vec<Mapping>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Translation {
    pub source: String,
    pub receipt: Receipt,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    pub successors: u8,
    pub input_min: i64,
    pub input_max: i64,
    pub output_max: i64,
}

fn expr(g: &NormalizedExportV1, r: LeanExprRef) -> Result<&LeanExprV1, Refusal> {
    g.exprs.get(r.0 as usize).ok_or(Refusal::Reference)
}
fn name(g: &NormalizedExportV1, mut r: LeanNameRef) -> Result<LeanQualifiedName, Refusal> {
    let mut parts = Vec::new();
    for _ in 0..=g.names.entries.len() {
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
    Err(Refusal::Reference)
}
fn declaration(g: &NormalizedExportV1, n: &LeanQualifiedName) -> Result<usize, Refusal> {
    let mut found = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| &d.qualified_name == n);
    let i = found.next().ok_or(Refusal::UnknownConstant)?.0;
    if found.next().is_some() {
        return Err(Refusal::Declaration);
    }
    Ok(i)
}
fn constant(g: &NormalizedExportV1, r: LeanExprRef) -> Result<usize, Refusal> {
    let LeanExprV1::Const {
        declaration: n,
        universe_arguments,
    } = expr(g, r)?
    else {
        return Err(Refusal::Type);
    };
    let id = declaration(g, &name(g, *n)?)?;
    if g.declarations[id].declaration_kind == LeanDeclarationKind::Recursor {
        return Err(Refusal::Recursor);
    }
    if !universe_arguments.is_empty() {
        return Err(Refusal::Universe);
    }
    Ok(id)
}
fn mono_arrow(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    nat: usize,
) -> Result<(LeanExprRef, LeanExprRef), Refusal> {
    let LeanExprV1::Pi { binder, body } = expr(g, r)? else {
        return Err(Refusal::Type);
    };
    if binder.mode != LeanBinderModeV1::Explicit
        || constant(g, binder.binder_type)? != nat
        || constant(g, *body)? != nat
    {
        return Err(Refusal::Type);
    }
    Ok((binder.binder_type, *body))
}
#[derive(Clone, Copy)]
struct Admission {
    nat: usize,
    zero: usize,
    succ: usize,
    ty: LeanExprRef,
    lambda: LeanExprRef,
    inner: LeanExprRef,
    domain: LeanExprRef,
    codomain: LeanExprRef,
    lambda_domain: LeanExprRef,
}

// Shared, re-run admission predicates; neither producer output nor a receipt is authority.
fn admit(g: &NormalizedExportV1, root: usize) -> Result<Admission, Refusal> {
    // Keep the complete imported closure. This is not Lean kernel rechecking.
    for d in &g.declarations {
        declaration(g, &d.qualified_name)?;
    }
    for e in &g.exprs {
        if let LeanExprV1::Const { declaration: n, .. } = e {
            declaration(g, &name(g, *n)?)?;
        }
    }
    if g.source_artifact.lean_version.as_ref() != "4.34.0"
        || g.source_artifact.lean_githash.as_ref() != "293d5d0c0c3f3dded4688b3ccd6a33939ac5102b"
    {
        return Err(Refusal::Universe);
    }
    let d = g.declarations.get(root).ok_or(Refusal::Root)?;
    if declaration(g, &d.qualified_name)? != root
        || d.declaration_kind != LeanDeclarationKind::Definition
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
    if matches!(&d.attributes, Provided::Present(a) if !a.is_empty())
        || matches!(d.execution_status, Provided::Present(s) if s != LeanExecutionStatusV1::Safe)
    {
        return Err(Refusal::Override);
    }
    let LeanExprV1::Pi { binder, .. } = expr(g, d.declared_type)? else {
        return Err(Refusal::Type);
    };
    let nat = constant(g, binder.binder_type)?;
    let n = &g.declarations[nat];
    if n.qualified_name != LeanQualifiedName::from_dotted("Nat")
        || n.declaration_kind != LeanDeclarationKind::Inductive
    {
        return Err(Refusal::NatRecord);
    }
    let LeanKernelFactsV1::InductiveType {
        num_params: 0,
        num_indices: 0,
        constructors,
        num_nested: 0,
        is_recursive: true,
        is_reflexive: false,
        is_unsafe: false,
    } = &n.kernel
    else {
        return Err(Refusal::NatRecord);
    };
    if constructors.len() != 2 {
        return Err(Refusal::NatRecord);
    }
    let zero = declaration(g, &constructors[0])?;
    let succ = declaration(g, &constructors[1])?;
    let z = &g.declarations[zero];
    let s = &g.declarations[succ];
    if !matches!(expr(g, n.declared_type)?, LeanExprV1::Sort(l)
        if matches!(g.levels.get(l.0 as usize), Some(LeanUniverseExprV1::Successor(k)) if matches!(g.levels.get(k.0 as usize), Some(LeanUniverseExprV1::Zero))))
        || z.declaration_kind != LeanDeclarationKind::Constructor
        || s.declaration_kind != LeanDeclarationKind::Constructor
    {
        return Err(Refusal::NatRecord);
    }
    if !matches!(&z.kernel, LeanKernelFactsV1::Constructor { inductive, index: 0, num_params: 0, num_fields: 0, is_unsafe: false } if inductive == &n.qualified_name)
        || !matches!(&s.kernel, LeanKernelFactsV1::Constructor { inductive, index: 1, num_params: 0, num_fields: 1, is_unsafe: false } if inductive == &n.qualified_name)
        || constant(g, z.declared_type)? != nat
    {
        return Err(Refusal::NatRecord);
    }
    mono_arrow(g, s.declared_type, nat)?;
    for x in [d, n, z, s] {
        if !x.universe_parameters.is_empty()
            || x.source_artifact.as_ref() != g.source_artifact.as_ref()
        {
            return Err(Refusal::Universe);
        }
    }
    let (domain, codomain) = mono_arrow(g, d.declared_type, nat)?;
    let lambda = d.body.ok_or(Refusal::Grammar)?;
    let LeanExprV1::Lambda { binder, body } = expr(g, lambda)? else {
        return Err(Refusal::Grammar);
    };
    if binder.mode != LeanBinderModeV1::Explicit || constant(g, binder.binder_type)? != nat {
        return Err(Refusal::Type);
    }
    Ok(Admission {
        nat,
        zero,
        succ,
        ty: d.declared_type,
        lambda,
        inner: *body,
        domain,
        codomain,
        lambda_domain: binder.binder_type,
    })
}

fn identifier(s: &str) -> bool {
    let mut b = s.bytes();
    matches!(b.next(), Some(c) if c.is_ascii_alphabetic() || c == b'_')
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
        && s != "_"
}
fn fresh_source(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
    successors: u8,
) -> Result<(), Refusal> {
    let text = context
        .ok_or(Refusal::UnknownExecutionContext)?
        .source
        .trim();
    let mut segments = Vec::new();
    for s in &g.declarations[root].qualified_name.segments {
        let LeanNameSegmentV1::String(s) = s else {
            return Err(Refusal::FreshSource);
        };
        if !identifier(s) {
            return Err(Refusal::FreshSource);
        }
        segments.push(s.as_ref());
    }
    if segments.is_empty() {
        return Err(Refusal::FreshSource);
    }
    let prefix = format!("def {} (", segments.join("."));
    let rest = text.strip_prefix(&prefix).ok_or(Refusal::FreshSource)?;
    let (binder, body) = rest
        .split_once(" : Nat) : Nat := ")
        .ok_or(Refusal::FreshSource)?;
    if !identifier(binder) {
        return Err(Refusal::FreshSource);
    }
    let expected = match successors {
        0 => binder.to_owned(),
        1 => format!("Nat.succ {binder}"),
        2 => format!("Nat.succ (Nat.succ {binder})"),
        _ => return Err(Refusal::Grammar),
    };
    if body != expected {
        return Err(Refusal::FreshSource);
    }
    Ok(())
}
fn mapping(
    term: LeanExprRef,
    rule: Rule,
    start: usize,
    end: usize,
    binder_index: Option<u64>,
) -> Mapping {
    Mapping {
        term,
        rule,
        binder_index,
        start,
        end,
    }
}
fn signature(
    a: Admission,
    source_len: usize,
    parameter: (usize, usize),
    result: (usize, usize),
) -> Vec<Mapping> {
    vec![
        mapping(a.lambda, Rule::Function, 0, source_len, None),
        mapping(a.ty, Rule::Signature, 0, source_len, None),
        mapping(a.ty, Rule::PiBinder, parameter.0, parameter.1, Some(0)),
        mapping(
            a.lambda,
            Rule::LambdaBinder,
            parameter.0,
            parameter.1,
            Some(0),
        ),
        mapping(a.domain, Rule::Domain, parameter.0, parameter.1, None),
        mapping(a.codomain, Rule::Codomain, result.0, result.1, None),
        mapping(
            a.lambda_domain,
            Rule::LambdaDomain,
            parameter.0,
            parameter.1,
            None,
        ),
    ]
}

/// Producer: recursive bounded graph walk, emitting from the actual nodes.
pub fn translate(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
) -> Result<Translation, Refusal> {
    let a = admit(g, root)?;
    let mut source = String::from("fn{m1_fn0,{m1_arg0},");
    let parameter = (11, 18);
    let result_start = source.len();
    let mut maps = Vec::new();
    fn emit(
        g: &NormalizedExportV1,
        a: Admission,
        at: LeanExprRef,
        depth: u8,
        out: &mut String,
        maps: &mut Vec<Mapping>,
    ) -> Result<u8, Refusal> {
        let start = out.len();
        match expr(g, at)? {
            LeanExprV1::Local { de_bruijn_index: 0 } => {
                if depth == 0 {
                    out.push_str("add{");
                }
                let local_start = out.len();
                out.push_str("m1_arg0");
                maps.push(mapping(at, Rule::Local, local_start, out.len(), Some(0)));
                if depth == 0 {
                    // The bare identity has no ordinary Loom I64 constraint.
                    // Existing checked add-zero expresses the proposed carrier.
                    out.push_str(",0}");
                    maps.push(mapping(at, Rule::I64Identity, start, out.len(), Some(0)));
                }
                Ok(0)
            }
            LeanExprV1::Local { .. } => Err(Refusal::WrongBinder),
            LeanExprV1::App { function, argument } if depth < 2 => {
                let target = constant(g, *function)?;
                if g.declarations[target].declaration_kind == LeanDeclarationKind::Recursor {
                    return Err(Refusal::Recursor);
                }
                if target != a.succ {
                    return Err(Refusal::UnknownConstant);
                }
                out.push_str("add{");
                let count = emit(g, a, *argument, depth + 1, out, maps)?;
                out.push(',');
                let one = out.len();
                out.push_str("1}");
                maps.push(mapping(at, Rule::Add, start, out.len(), None));
                maps.push(mapping(*function, Rule::Constructor, one, one + 1, None));
                Ok(count + 1)
            }
            LeanExprV1::Const { .. } => {
                let target = constant(g, at)?;
                Err(
                    if g.declarations[target].declaration_kind == LeanDeclarationKind::Recursor {
                        Refusal::Recursor
                    } else {
                        Refusal::UnknownConstant
                    },
                )
            }
            _ => Err(Refusal::Grammar),
        }
    }
    let successors = emit(g, a, a.inner, 0, &mut source, &mut maps)?;
    fresh_source(g, root, context, successors)?;
    let result = (result_start, source.len());
    source.push('}');
    maps.extend(signature(a, source.len(), parameter, result));
    maps.sort();
    Ok(Translation {
        source,
        receipt: Receipt {
            version: 2,
            root,
            nat: a.nat,
            zero: a.zero,
            successor: a.succ,
            mappings: maps,
        },
    })
}

/// Checker: re-admit source records, peel the graph iteratively, parse target bytes.
/// It never calls translate/emit, trusts no producer successor count, and checks
/// every mapping. Shared table/identity/admission predicates are re-run.
pub fn check(
    g: &NormalizedExportV1,
    root: usize,
    context: Option<FreshModule<'_>>,
    t: &Translation,
) -> Result<Checked, Refusal> {
    let a = admit(g, root)?;
    let mut current = a.inner;
    let mut chain = Vec::new();
    let local = loop {
        match expr(g, current)? {
            LeanExprV1::Local { de_bruijn_index: 0 } => break current,
            LeanExprV1::Local { .. } => return Err(Refusal::WrongBinder),
            LeanExprV1::App { function, argument } => {
                let id = constant(g, *function)?;
                if g.declarations[id].declaration_kind == LeanDeclarationKind::Recursor {
                    return Err(Refusal::Recursor);
                }
                if id != a.succ {
                    return Err(Refusal::UnknownConstant);
                }
                if chain.len() == 2 {
                    return Err(Refusal::Grammar);
                }
                chain.push((current, *function));
                current = *argument;
            }
            LeanExprV1::Const { .. } => {
                let id = constant(g, current)?;
                return Err(
                    if g.declarations[id].declaration_kind == LeanDeclarationKind::Recursor {
                        Refusal::Recursor
                    } else {
                        Refusal::UnknownConstant
                    },
                );
            }
            _ => return Err(Refusal::Grammar),
        }
    };
    let count = u8::try_from(chain.len()).map_err(|_| Refusal::Grammar)?;
    fresh_source(g, root, context, count)?;
    let b = t.source.as_bytes();
    let prefix = b"fn{m1_fn0,{m1_arg0},";
    if !b.starts_with(prefix) {
        return Err(Refusal::SourceOutputMismatch);
    }
    // The target parser independently recognizes nested checked-add syntax.
    let mut cursor = prefix.len();
    let result_start = cursor;
    let mut starts = Vec::new();
    if count == 0 {
        if b.get(cursor..cursor + 4) != Some(b"add{") {
            return Err(Refusal::SourceOutputMismatch);
        }
        cursor += 4;
    }
    while count != 0 && b.get(cursor..cursor + 4) == Some(b"add{") {
        if starts.len() == 2 {
            return Err(Refusal::SourceOutputMismatch);
        }
        starts.push(cursor);
        cursor += 4;
    }
    let local_start = cursor;
    if b.get(cursor..cursor + 7) != Some(b"m1_arg0") {
        return Err(Refusal::SourceOutputMismatch);
    }
    cursor += 7;
    let mut maps = vec![mapping(local, Rule::Local, local_start, cursor, Some(0))];
    if starts.len() != chain.len() {
        return Err(Refusal::SourceOutputMismatch);
    }
    if count == 0 {
        if b.get(cursor..cursor + 3) != Some(b",0}") {
            return Err(Refusal::SourceOutputMismatch);
        }
        cursor += 3;
        maps.push(mapping(
            local,
            Rule::I64Identity,
            result_start,
            cursor,
            Some(0),
        ));
    }
    for ((app, constructor), start) in chain.into_iter().rev().zip(starts.into_iter().rev()) {
        if b.get(cursor..cursor + 3) != Some(b",1}") {
            return Err(Refusal::SourceOutputMismatch);
        }
        let one = cursor + 1;
        cursor += 3;
        maps.push(mapping(app, Rule::Add, start, cursor, None));
        maps.push(mapping(constructor, Rule::Constructor, one, one + 1, None));
    }
    let result = (result_start, cursor);
    if b.get(cursor..) != Some(b"}") {
        return Err(Refusal::SourceOutputMismatch);
    }
    // Signature positions are derived by the checker from its parsed prefix.
    let parameter_start = b"fn{m1_fn0,{".len();
    let parameter = (parameter_start, parameter_start + b"m1_arg0".len());
    maps.extend(signature(a, b.len(), parameter, result));
    maps.sort();
    let receipt = Receipt {
        version: 2,
        root,
        nat: a.nat,
        zero: a.zero,
        successor: a.succ,
        mappings: maps,
    };
    if t.receipt != receipt {
        return Err(Refusal::Receipt);
    }
    Ok(Checked {
        successors: count,
        input_min: 0,
        input_max: 255,
        output_max: 255 + i64::from(count),
    })
}

pub fn input(text: &str) -> Result<i64, Refusal> {
    if text.is_empty()
        || !text.bytes().all(|b| b.is_ascii_digit())
        || (text.len() > 1 && text.starts_with('0'))
    {
        return Err(Refusal::InvalidInput);
    }
    let mut n = 0i64;
    for digit in text.bytes() {
        n = n
            .checked_mul(10)
            .and_then(|v| v.checked_add(i64::from(digit - b'0')))
            .ok_or(Refusal::OutOfDomain)?;
        if n > 255 {
            return Err(Refusal::OutOfDomain);
        }
    }
    Ok(n)
}
pub fn input_i64(n: i64) -> Result<i64, Refusal> {
    if (0..=255).contains(&n) {
        Ok(n)
    } else {
        Err(Refusal::OutOfDomain)
    }
}

#[cfg(test)]
mod tests;
