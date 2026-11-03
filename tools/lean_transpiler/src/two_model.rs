//! PROPOSED: Bool-only quarantined option-(b) receiver. No snapshot publication or admission.
//! Source/selection identities are independent of offered interpretation content keys.
//! Parsing/normalization/source evaluation are caller-owned (see ACCOUNT.md); the supplied
//! composition account prices the existing native formation/pool operations only.
use crate::{
    json::{self, Json},
    ndjson,
    normalized::{self, *},
};
use master_graph_types::{canonical::sha256, composition::*};

mod semantic;
pub use semantic::{
    DeclarationId, InstanceOperation, REQUIRED_DECLARATIONS, REQUIRED_EDGES, SEMANTIC_PROFILE,
    SemanticEdge, SemanticInput, SemanticNode, Subject, retain_semantic_input,
};

const LAW_VARIABLE_COUNT: u32 = 3;

pub const PROFILE: &str = "LEAN-BOOL-STD-ASSOCIATIVE-QUARANTINE-B-v1";
pub const SOURCE_BYTES: usize = 104742;
pub const SELECTION_BYTES: usize = 22073;
pub const SOURCE_HEX: &str = "50db330d30e03275f136ba49658fba325164eb52bc9e84659e382c7783d8ab45";
pub const SELECTION_HEX: &str = "5da9f8e2411fdf82d2a2cefa827fc114d1474024348f122fa928ade87e700b04";

#[derive(Debug)]
pub enum Error {
    Context,
    Decode,
    Selection,
    SourceShape,
    Unsupported,
    InterpretationMismatch,
    IncompleteSelectedGroup,
    MissingSemanticDependency { edge: SemanticEdge },
    Law,
    Native(CompositionError),
}
impl From<CompositionError> for Error {
    fn from(e: CompositionError) -> Self {
        Self::Native(e)
    }
}
fn require(b: bool) -> Result<(), Error> {
    if b { Ok(()) } else { Err(Error::SourceShape) }
}
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
/// Reads only the independently pinned selection document, without rewriting its bytes.
/// Length and SHA-256 are checked before UTF-8 validation or any JSON allocation.
pub fn read_selection(selection: &[u8]) -> Result<Json, Error> {
    if selection.len() != SELECTION_BYTES || hex(&sha256(selection)) != SELECTION_HEX {
        return Err(Error::Context);
    }
    json::parse_selection_document(std::str::from_utf8(selection).map_err(|_| Error::Selection)?)
        .map_err(|_| Error::Selection)
}
fn member<'a>(j: &'a Json, key: &str) -> Result<&'a Json, Error> {
    if let Json::Obj(xs) = j {
        xs.iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
            .ok_or(Error::Selection)
    } else {
        Err(Error::Selection)
    }
}
fn text(j: &Json) -> Result<&str, Error> {
    if let Json::Str(s) = j {
        Ok(s)
    } else {
        Err(Error::Selection)
    }
}
fn number(j: &Json) -> Result<u64, Error> {
    if let Json::Int(n) = j {
        Ok(*n)
    } else {
        Err(Error::Selection)
    }
}
fn array(j: &Json) -> Result<&[Json], Error> {
    if let Json::Arr(a) = j {
        Ok(a)
    } else {
        Err(Error::Selection)
    }
}
fn field<'a>(j: &'a Json, k: &str) -> Result<&'a str, Error> {
    text(member(j, k)?)
}
fn expr(g: &NormalizedExportV1, r: LeanExprRef) -> Result<&LeanExprV1, Error> {
    g.exprs.get(r.0 as usize).ok_or(Error::SourceShape)
}
fn local(g: &NormalizedExportV1, r: LeanExprRef, n: u64) -> Result<(), Error> {
    require(matches!(expr(g,r)?,LeanExprV1::Local{de_bruijn_index} if *de_bruijn_index==n))
}
fn cname(g: &NormalizedExportV1, r: LeanNameRef) -> LeanQualifiedName {
    g.names.qualified(r)
}
fn constant<'a>(
    g: &'a NormalizedExportV1,
    r: LeanExprRef,
    name: &str,
) -> Result<&'a [LeanLevelRef], Error> {
    match expr(g, r)? {
        LeanExprV1::Const {
            declaration,
            universe_arguments,
        } if cname(g, *declaration) == LeanQualifiedName::from_dotted(name) => {
            Ok(universe_arguments)
        }
        _ => Err(Error::SourceShape),
    }
}
fn c0(g: &NormalizedExportV1, r: LeanExprRef, name: &str) -> Result<(), Error> {
    require(constant(g, r, name)?.is_empty())
}
fn declaration<'a>(
    g: &'a NormalizedExportV1,
    n: &str,
) -> Result<&'a LeanNormalizedDeclarationV1, Error> {
    g.declaration(&LeanQualifiedName::from_dotted(n))
        .ok_or(Error::SourceShape)
}
fn spine(
    g: &NormalizedExportV1,
    mut r: LeanExprRef,
) -> Result<(LeanExprRef, Vec<LeanExprRef>), Error> {
    let mut a = Vec::new();
    while let LeanExprV1::App { function, argument } = expr(g, r)? {
        require(a.len() < 8)?;
        a.push(*argument);
        r = *function;
    }
    a.reverse();
    Ok((r, a))
}
fn pi(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    mode: LeanBinderModeV1,
) -> Result<(LeanExprRef, LeanExprRef), Error> {
    match expr(g, r)? {
        LeanExprV1::Pi { binder, body } if binder.mode == mode => Ok((binder.binder_type, *body)),
        _ => Err(Error::SourceShape),
    }
}
fn lambda(g: &NormalizedExportV1, r: LeanExprRef) -> Result<(LeanExprRef, LeanExprRef), Error> {
    match expr(g, r)? {
        LeanExprV1::Lambda { binder, body } if binder.mode == LeanBinderModeV1::Explicit => {
            Ok((binder.binder_type, *body))
        }
        _ => Err(Error::SourceShape),
    }
}
fn sort(g: &NormalizedExportV1, r: LeanExprRef) -> Result<LeanLevelRef, Error> {
    if let LeanExprV1::Sort(l) = expr(g, r)? {
        Ok(*l)
    } else {
        Err(Error::SourceShape)
    }
}
fn zero(g: &NormalizedExportV1, l: LeanLevelRef) -> bool {
    matches!(g.levels.get(l.0 as usize), Some(LeanUniverseExprV1::Zero))
}
fn one(g: &NormalizedExportV1, l: LeanLevelRef) -> bool {
    matches!(g.levels.get(l.0 as usize),Some(LeanUniverseExprV1::Successor(k)) if zero(g,*k))
}
fn parameter_u(g: &NormalizedExportV1, l: LeanLevelRef) -> bool {
    matches!(g.levels.get(l.0 as usize),Some(LeanUniverseExprV1::Parameter(n)) if cname(g,*n)==LeanQualifiedName::from_dotted("u"))
}

/// A captured occurrence, not a candidate content hash or an instance proof certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceBinding {
    pub export_digest: [u8; 32],
    pub selection_digest: [u8; 32],
    pub line: u32,
    pub line_digest: [u8; 32],
    pub operation_argument: u32,
    pub operation_line: u32,
    pub operation_line_digest: [u8; 32],
}
#[derive(Debug)]
pub enum SourceUse {
    BoolSemantics,
    TheoryTelescope,
    InstanceType,
    OpaqueRetainedOnly,
}
#[derive(Debug)]
pub struct ClosureMember {
    pub name: LeanQualifiedName,
    pub disposition: SourceUse,
}
/// An untrusted offered interpretation; no checked-group constructor accepts a smaller group.
#[derive(Clone, Copy, Debug)]
pub struct Offer {
    pub table: [u8; 4],
}
/// Checked quarantine interpretation of one native structure. This is NOT the unsupported
/// Foreign CORE-1 ModelCore wire/retention route, nor ordinary executable admission.
#[derive(Debug)]
pub struct QuarantinedModel {
    pub subject: usize,
    pub source: SourceBinding,
    table: [u8; 4],
    pub content_key: [u8; 32],
}
impl QuarantinedModel {
    pub fn table(&self) -> [u8; 4] {
        self.table
    }
    pub fn raw_query(&self) -> u8 {
        self.table[1]
    }
}
#[derive(Debug)]
pub struct CheckedGroup {
    pool: ContentPool,
    structure: FormedStructure,
    models: [QuarantinedModel; 2],
    closure_declarations: usize,
    closure: Vec<ClosureMember>,
    // Source reconstruction metadata, indexed by native law-variable slot.
    law_source_de_bruijn: [u32; 3],
}
impl CheckedGroup {
    pub fn models(&self) -> &[QuarantinedModel; 2] {
        &self.models
    }
    pub fn structure_key(&self) -> Key {
        self.structure.key()
    }
    pub fn populations(&self) -> [u64; 3] {
        self.structure.populations()
    }
    pub fn closure_declarations(&self) -> usize {
        self.closure_declarations
    }
    pub fn closure(&self) -> &[ClosureMember] {
        &self.closure
    }
    /// Reverse map: native law-variable slot -> captured de Bruijn index.
    /// Metadata only; canonical law/Structure content uses source declaration order.
    pub fn law_source_de_bruijn(&self) -> [u32; 3] {
        self.law_source_de_bruijn
    }
    pub fn release(self, account: &mut Account) {
        self.structure.release(account);
        self.pool.release(account);
    }
}

fn occurrence(raw: &[u8], record: &Json) -> Result<([u8; 32], u32), Error> {
    let line = number(member(record, "line").or_else(|_| member(record, "export_line"))?)?;
    let bytes = raw
        .split(|b| *b == b'\n')
        .nth(line.checked_sub(1).ok_or(Error::Selection)? as usize)
        .ok_or(Error::Selection)?;
    let digest = sha256(bytes);
    let expected = field(record, "line_sha256").or_else(|_| field(record, "export_line_sha256"))?;
    require(hex(&digest) == expected)?;
    Ok((digest, u32::try_from(line).map_err(|_| Error::Selection)?))
}

fn binary_alpha(g: &NormalizedExportV1, r: LeanExprRef) -> Result<(), Error> {
    let (a, b) = pi(g, r, LeanBinderModeV1::Explicit)?;
    local(g, a, 0)?;
    let (a, b) = pi(g, b, LeanBinderModeV1::Explicit)?;
    local(g, a, 1)?;
    local(g, b, 2)
}
// This involution also supplies the reverse source-coordinate map. Check before narrowing.
fn reverse_law_variable_index(index: u64, count: u32) -> Result<u32, Error> {
    if index >= u64::from(count) {
        return Err(Error::SourceShape);
    }
    Ok(count - 1 - index as u32)
}
fn native_term(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    depth: u32,
    law_binders: u32,
) -> Result<Term, Error> {
    require(depth < 8)?;
    if let LeanExprV1::Local { de_bruijn_index } = expr(g, r)? {
        return Ok(Term::Var(reverse_law_variable_index(
            *de_bruijn_index,
            law_binders,
        )?));
    }
    let (h, args) = spine(g, r)?;
    local(g, h, 4)?;
    require(args.len() == 2)?;
    Ok(Term::App(
        0,
        vec![
            native_term(g, args[0], depth + 1, law_binders)?,
            native_term(g, args[1], depth + 1, law_binders)?,
        ],
    ))
}
fn derive_law(g: &NormalizedExportV1) -> Result<LawTemplate, Error> {
    let class = declaration(g, "Std.Associative")?;
    require(matches!(
        &class.kernel,
        LeanKernelFactsV1::InductiveType {
            num_params: 2,
            num_indices: 0,
            is_unsafe: false,
            ..
        }
    ))?;
    let (a, r) = pi(g, class.declared_type, LeanBinderModeV1::Implicit)?;
    require(parameter_u(g, sort(g, a)?))?;
    let (op, result) = pi(g, r, LeanBinderModeV1::Explicit)?;
    binary_alpha(g, op)?;
    require(zero(g, sort(g, result)?))?;
    require(matches!(
        &declaration(g, "Std.Associative.mk")?.kernel,
        LeanKernelFactsV1::Constructor {
            num_params: 2,
            num_fields: 1,
            index: 0,
            is_unsafe: false,
            ..
        }
    ))?;
    let law = declaration(g, "Std.Associative.assoc")?;
    require(law.declaration_kind == LeanDeclarationKind::Theorem)?;
    // Only the DECLARED telescope is inspected; never law.body or instance proof bodies.
    let (a, r) = pi(g, law.declared_type, LeanBinderModeV1::Implicit)?;
    require(parameter_u(g, sort(g, a)?))?;
    let (op, r) = pi(g, r, LeanBinderModeV1::Implicit)?;
    binary_alpha(g, op)?;
    let (self_ty, mut r) = pi(g, r, LeanBinderModeV1::InstanceImplicit)?;
    let (h, args) = spine(g, self_ty)?;
    let us = constant(g, h, "Std.Associative")?;
    require(us.len() == 1 && parameter_u(g, us[0]) && args.len() == 2)?;
    local(g, args[0], 1)?;
    local(g, args[1], 0)?;
    for index in [2, 3, 4] {
        let (t, next) = pi(g, r, LeanBinderModeV1::Explicit)?;
        local(g, t, index)?;
        r = next;
    }
    let (h, args) = spine(g, r)?;
    let us = constant(g, h, "Eq")?;
    require(us.len() == 1 && parameter_u(g, us[0]) && args.len() == 3)?;
    local(g, args[0], 5)?;
    let left = native_term(g, args[1], 0, LAW_VARIABLE_COUNT)?;
    let right = native_term(g, args[2], 0, LAW_VARIABLE_COUNT)?;
    let app = |a, b| Term::App(0, vec![a, b]);
    require(
        left == app(app(Term::Var(0), Term::Var(1)), Term::Var(2))
            && right == app(Term::Var(0), app(Term::Var(1), Term::Var(2))),
    )?;
    Ok(LawTemplate {
        universe_parameters: 0,
        sorts: vec![Universe::Zero],
        operations: vec![signature()],
        variables: vec![0, 0, 0],
        left,
        right,
    })
}
fn signature() -> Signature {
    Signature {
        arguments: vec![0, 0],
        result: 0,
        convention: Convention::Curried,
    }
}

fn check_bool(g: &NormalizedExportV1) -> Result<(), Error> {
    require(one(g, sort(g, declaration(g, "Bool")?.declared_type)?))?;
    require(
        matches!(&declaration(g,"Bool")?.kernel,LeanKernelFactsV1::InductiveType{num_params:0,num_indices:0,constructors,is_unsafe:false,..} if constructors.as_ref()==[LeanQualifiedName::from_dotted("Bool.false"),LeanQualifiedName::from_dotted("Bool.true")]),
    )?;
    for (n, index) in [("Bool.false", 0), ("Bool.true", 1)] {
        let d = declaration(g, n)?;
        c0(g, d.declared_type, "Bool")?;
        require(
            matches!(&d.kernel,LeanKernelFactsV1::Constructor{inductive,index:i,num_params:0,num_fields:0,is_unsafe:false} if *i==index&&*inductive==LeanQualifiedName::from_dotted("Bool")),
        )?;
    }
    let rec = declaration(g, "Bool.rec")?;
    let LeanKernelFactsV1::Recursor {
        num_params: 0,
        num_indices: 0,
        num_motives: 1,
        num_minors: 2,
        rules,
        is_unsafe: false,
        ..
    } = &rec.kernel
    else {
        return Err(Error::Unsupported);
    };
    require(rules.len() == 2)?;
    for (i, rule) in rules.iter().enumerate() {
        require(
            rule.constructor
                == LeanQualifiedName::from_dotted(if i == 0 { "Bool.false" } else { "Bool.true" })
                && rule.num_fields == 0,
        )?;
        let (motive, r) = lambda(g, rule.rhs)?;
        let (t, sort_r) = pi(g, motive, LeanBinderModeV1::Explicit)?;
        c0(g, t, "Bool")?;
        require(parameter_u(g, sort(g, sort_r)?))?;
        let (f, r) = lambda(g, r)?;
        let (h, args) = spine(g, f)?;
        local(g, h, 0)?;
        require(args.len() == 1)?;
        c0(g, args[0], "Bool.false")?;
        let (t, r) = lambda(g, r)?;
        let (h, args) = spine(g, t)?;
        local(g, h, 1)?;
        require(args.len() == 1)?;
        c0(g, args[0], "Bool.true")?;
        local(g, r, if i == 0 { 1 } else { 0 })?;
    }
    Ok(())
}

// Independent source semantics: no offered/expected table is read by these functions.
fn source_bool(
    g: &NormalizedExportV1,
    r: LeanExprRef,
    env: [u8; 2],
    depth: u32,
) -> Result<u8, Error> {
    require(depth < 16)?;
    if let LeanExprV1::Local { de_bruijn_index } = expr(g, r)? {
        return env
            .get(*de_bruijn_index as usize)
            .copied()
            .ok_or(Error::Unsupported);
    }
    if c0(g, r, "Bool.false").is_ok() {
        return Ok(0);
    }
    if c0(g, r, "Bool.true").is_ok() {
        return Ok(1);
    }
    let (h, args) = spine(g, r)?;
    let us = constant(g, h, "Bool.rec")?;
    require(us.len() == 1 && one(g, us[0]) && args.len() == 4)?;
    let (t, b) = lambda(g, args[0])?;
    c0(g, t, "Bool")?;
    c0(g, b, "Bool")?;
    let major = source_bool(g, args[3], env, depth + 1)?;
    require(major < 2)?;
    source_bool(g, args[1 + major as usize], env, depth + 1)
}
fn definition_table(g: &NormalizedExportV1, op: &str) -> Result<[u8; 4], Error> {
    let d = declaration(g, op)?;
    require(
        d.declaration_kind == LeanDeclarationKind::Definition && d.universe_parameters.is_empty(),
    )?;
    require(matches!(
        &d.kernel,
        LeanKernelFactsV1::Definition {
            safety: ndjson::DefSafety::Safe,
            ..
        }
    ))?;
    let (t, r) = pi(g, d.declared_type, LeanBinderModeV1::Explicit)?;
    c0(g, t, "Bool")?;
    let (t, r) = pi(g, r, LeanBinderModeV1::Explicit)?;
    c0(g, t, "Bool")?;
    c0(g, r, "Bool")?;
    let (t, r) = lambda(g, d.body.ok_or(Error::Unsupported)?)?;
    c0(g, t, "Bool")?;
    let (t, r) = lambda(g, r)?;
    c0(g, t, "Bool")?;
    let mut table = [0; 4];
    for a in 0..2 {
        for b in 0..2 {
            table[2 * a + b] = source_bool(g, r, [b as u8, a as u8], 0)?;
        }
    }
    Ok(table)
}
fn instance_operation(
    g: &NormalizedExportV1,
    instance: &str,
    operation: &str,
    expected_index: u32,
) -> Result<(), Error> {
    let d = declaration(g, instance)?;
    require(
        d.declaration_kind == LeanDeclarationKind::Theorem && d.universe_parameters.is_empty(),
    )?;
    let (h, args) = spine(g, d.declared_type)?;
    let us = constant(g, h, "Std.Associative")?;
    require(us.len() == 1 && one(g, us[0]) && args.len() == 2 && args[1].0 == expected_index)?;
    c0(g, args[0], "Bool")?;
    let (t, r) = lambda(g, args[1])?;
    c0(g, t, "Bool")?;
    let (t, r) = lambda(g, r)?;
    c0(g, t, "Bool")?;
    let (h, args) = spine(g, r)?;
    c0(g, h, operation)?;
    require(args.len() == 2)?;
    local(g, args[0], 1)?;
    local(g, args[1], 0)?;
    // This checks/evaluates the explicit wrapper's beta arguments. It creates no
    // eta-normalized canonical term or equality of different source instances.
    Ok(())
}
fn table_value(t: &Term, table: &[u8; 4], vars: [u8; 3]) -> Result<u8, Error> {
    match t {
        Term::Var(i) => vars.get(*i as usize).copied().ok_or(Error::Law),
        Term::App(0, args) if args.len() == 2 => {
            let a = table_value(&args[0], table, vars)?;
            let b = table_value(&args[1], table, vars)?;
            if a < 2 && b < 2 {
                Ok(table[(2 * a + b) as usize])
            } else {
                Err(Error::Law)
            }
        }
        _ => Err(Error::Law),
    }
}
fn form(law: LawTemplate, account: &mut Account) -> Result<(ContentPool, FormedStructure), Error> {
    let mut pool = ContentPool::with_capacity(account, 4)?;
    let result = (|| {
        let sort = intern_template(
            &mut pool,
            &Template::Sort(SortTemplate {
                universe_parameters: 0,
                universe: Universe::Zero,
            }),
            account,
        )?;
        let op = intern_template(
            &mut pool,
            &Template::Operation(OperationTemplate {
                universe_parameters: 0,
                sorts: vec![Universe::Zero],
                signature: signature(),
            }),
            account,
        )?;
        let law = intern_template(&mut pool, &Template::Law(law), account)?;
        form_structure(
            &mut pool,
            &Structure {
                universe_parameters: 0,
                sorts: vec![SortOccurrence {
                    template: sort,
                    universes: vec![],
                }],
                operations: vec![OperationOccurrence {
                    template: op,
                    universes: vec![],
                    sorts: vec![0],
                }],
                laws: vec![LawOccurrence {
                    template: law,
                    universes: vec![],
                    sorts: vec![0],
                    operations: vec![0],
                }],
            },
            account,
        )
        .map_err(Error::from)
    })();
    match result {
        Ok(s) => Ok((pool, s)),
        Err(e) => {
            pool.release(account);
            Err(e)
        }
    }
}

/// Fixed external selection is checked independently, never regenerated from an offer.
/// This first split accepts only the two exact source/context pins. Q1--Q3 and cold
/// ModelCore serialization/retention are separate work; no legacy guard is relaxed.
pub fn receive(
    source: &[u8],
    selection: &[u8],
    semantic: &SemanticInput,
    offers: &[Offer],
    account: &mut Account,
) -> Result<CheckedGroup, Error> {
    if source.len() != SOURCE_BYTES
        || selection.len() != SELECTION_BYTES
        || hex(&sha256(source)) != SOURCE_HEX
        || hex(&sha256(selection)) != SELECTION_HEX
    {
        return Err(Error::Context);
    }
    let selection = read_selection(selection)?;
    let raw = ndjson::decode(source).map_err(|_| Error::Decode)?;
    let g = normalized::normalize_within(
        &raw,
        NormalizeBudget {
            max_work: 10_000_000,
        },
    )
    .map_err(|_| Error::Decode)?;
    require(
        g.declarations.len() == 64
            && g.exprs.len() <= 2048
            && g.names.entries.len() <= 1024
            && g.levels.len() <= 32,
    )?;
    let captured = g;
    let g = semantic::check(source, &selection, &captured, semantic)?;
    check_bool(&g)?;
    let law = derive_law(&g)?;
    occurrence(source, member(&selection, "carrier")?)?;
    occurrence(source, member(&selection, "source_theory")?)?;
    occurrence(source, member(member(&selection, "source_theory")?, "law")?)?;
    let models = array(member(&selection, "models")?)?;
    require(models.len() == 2)?;
    if offers.len() > 2 {
        return Err(Error::Selection);
    }
    let mut bindings = Vec::with_capacity(2);
    for (index, expected) in models.iter().take(offers.len()).enumerate() {
        require(field(expected, "subject")? == if index == 0 { "AND" } else { "OR" })?;
        let instance = member(expected, "source_instance")?;
        let operation = member(expected, "operation")?;
        let instance_name = field(instance, "declaration")?;
        let op = field(operation, "declaration")?;
        require(
            instance_name
                == if index == 0 {
                    "instAssociativeBoolAnd"
                } else {
                    "instAssociativeBoolOr"
                }
                && op == if index == 0 { "Bool.and" } else { "Bool.or" },
        )?;
        let arg = u32::try_from(number(member(
            instance,
            "operation_argument_expression_index",
        )?)?)
        .map_err(|_| Error::Selection)?;
        let (line_digest, line) = occurrence(source, instance)?;
        let (operation_line_digest, operation_line) = occurrence(source, operation)?;
        instance_operation(
            &g,
            instance_name,
            op,
            semantic.correspondence(index)?.source.operation_argument,
        )?;
        let independent = definition_table(&g, op)?;
        let expected_table = array(member(expected, "expected_table")?)?;
        require(expected_table.len() == 4)?;
        for cell in 0..4 {
            if offers[index].table[cell] > 1
                || u64::from(independent[cell]) != number(&expected_table[cell])?
                || offers[index].table[cell] != independent[cell]
            {
                return Err(Error::InterpretationMismatch);
            }
        }
        for a in 0..2 {
            for b in 0..2 {
                for c in 0..2 {
                    let vars = [a, b, c];
                    if table_value(&law.left, &offers[index].table, vars)?
                        != table_value(&law.right, &offers[index].table, vars)?
                    {
                        return Err(Error::Law);
                    }
                }
            }
        }
        let query = member(member(&selection, "query")?, "expected")?;
        require(
            u64::from(offers[index].table[1])
                == number(member(query, if index == 0 { "AND" } else { "OR" })?)?,
        )?;
        bindings.push(SourceBinding {
            export_digest: sha256(source),
            selection_digest: hex_digest(SELECTION_HEX)?,
            line,
            line_digest,
            operation_argument: arg,
            operation_line,
            operation_line_digest,
        });
    }
    if offers.len() != 2 {
        return Err(Error::IncompleteSelectedGroup);
    }
    let closure = captured
        .declarations
        .iter()
        .map(|d| {
            let matches = |ns: &[&str]| {
                ns.iter()
                    .any(|n| d.qualified_name == LeanQualifiedName::from_dotted(n))
            };
            let disposition = if matches(&[
                "Bool",
                "Bool.false",
                "Bool.true",
                "Bool.rec",
                "Bool.and",
                "Bool.or",
            ]) {
                SourceUse::BoolSemantics
            } else if matches(&[
                "Eq",
                "Std.Associative",
                "Std.Associative.mk",
                "Std.Associative.assoc",
            ]) {
                SourceUse::TheoryTelescope
            } else if matches(&["instAssociativeBoolAnd", "instAssociativeBoolOr"]) {
                SourceUse::InstanceType
            } else {
                SourceUse::OpaqueRetainedOnly
            };
            ClosureMember {
                name: d.qualified_name.clone(),
                disposition,
            }
        })
        .collect();
    // Compute fallible source metadata before acquiring native formation ownership.
    let law_source_de_bruijn = [
        reverse_law_variable_index(0, LAW_VARIABLE_COUNT)?,
        reverse_law_variable_index(1, LAW_VARIABLE_COUNT)?,
        reverse_law_variable_index(2, LAW_VARIABLE_COUNT)?,
    ];
    let (pool, structure) = form(law, account)?;
    let make = |index: usize| {
        let mut content = Vec::from(PROFILE.as_bytes());
        content.extend_from_slice(&structure.key().reference());
        content.extend_from_slice(&offers[index].table);
        QuarantinedModel {
            subject: index,
            source: bindings[index].clone(),
            table: offers[index].table,
            content_key: sha256(&content),
        }
    };
    let models = [make(0), make(1)];
    Ok(CheckedGroup {
        pool,
        structure,
        models,
        closure_declarations: captured.declarations.len(),
        closure,
        law_source_de_bruijn,
    })
}
fn hex_digest(s: &str) -> Result<[u8; 32], Error> {
    let mut d = [0; 32];
    for (i, x) in d.iter_mut().enumerate() {
        *x = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).map_err(|_| Error::Context)?;
    }
    Ok(d)
}

#[cfg(test)]
mod law_variable_order_tests {
    use super::*;

    // SOURCE_ORDER_CONTROL_BEGIN
    #[test]
    fn law_variables_follow_source_binder_order() {
        let source = include_bytes!("../tests/fixtures/two_model_b.ndjson");
        let raw = ndjson::decode(source).unwrap();
        let graph = normalized::normalize_within(
            &raw,
            NormalizeBudget {
                max_work: 10_000_000,
            },
        )
        .unwrap();
        let law = derive_law(&graph).unwrap();
        let app = |a, b| Term::App(0, vec![a, b]);
        assert_eq!(law.variables, vec![0, 0, 0]);
        assert_eq!(law.left, app(app(Term::Var(0), Term::Var(1)), Term::Var(2)));
        assert_eq!(
            law.right,
            app(Term::Var(0), app(Term::Var(1), Term::Var(2)))
        );
        println!(
            "SOURCE law variables a,b,c use native0,1,2; reversed source indices are refused by this control"
        );
    }
    // SOURCE_ORDER_CONTROL_END

    #[test]
    fn corrected_keys_and_reverse_coordinates_match_witness() {
        use master_graph_types::composition::Limits;
        for (source, native) in [(0, 2), (1, 1), (2, 0)] {
            assert_eq!(reverse_law_variable_index(source, 3).unwrap(), native);
            assert_eq!(
                reverse_law_variable_index(u64::from(native), 3).unwrap(),
                source as u32
            );
        }
        for (index, count) in [(0, 0), (3, 3), (u64::MAX, 3)] {
            assert!(matches!(
                reverse_law_variable_index(index, count),
                Err(Error::SourceShape)
            ));
        }
        let source = include_bytes!("../tests/fixtures/two_model_b.ndjson");
        let selection = include_bytes!("../tests/fixtures/expected_selection_b.json");
        let input = retain_semantic_input(source, selection).unwrap();
        let law = derive_law(&input.graph).unwrap();
        let mut account = Account::open(Limits {
            work: 1 << 30,
            read: 1 << 30,
            compare: 1 << 30,
            output: 1 << 30,
            hashed: 1 << 30,
            allowance: 1 << 30,
            live: 1 << 30,
            candidates: 0,
            max_depth: 64,
            max_term_nodes: 4096,
            max_proof_nodes: 0,
            max_search_states: 0,
            max_counter_carrier: 0,
            max_counter_candidates: 0,
        })
        .unwrap();
        let mut pool = ContentPool::with_capacity(&mut account, 1).unwrap();
        let law_key = intern_template(&mut pool, &Template::Law(law), &mut account).unwrap();
        assert_eq!(
            hex(&law_key.reference()[2..]),
            "1ca2d50db1e88efd27d2cdd12890d31d93037d9137fe8a3f50338f7ea1fa4e8c"
        );
        pool.release(&mut account);
        let offers = [
            Offer {
                table: [0, 0, 0, 1],
            },
            Offer {
                table: [0, 1, 1, 1],
            },
        ];
        let group = receive(source, selection, &input, &offers, &mut account).unwrap();
        assert_eq!(group.law_source_de_bruijn(), [2, 1, 0]);
        assert_eq!(
            hex(&group.structure_key().reference()[2..]),
            "b66fdc91941759b3badab491dac4ddab01daa24b982f4cdde49d01505c00cf1e"
        );
        assert_eq!(
            group
                .structure
                .occurrence_keys()
                .iter()
                .map(|k| hex(k))
                .collect::<Vec<_>>(),
            vec![
                "5de6f25d4db4f41dd322ef862fd2e69afa1e6f76fce79c3bb923c73496f9906a".to_owned(),
                "8b3b9d71f5f443015b56761c6f4a0153103b208f34f3e69902ebf646364f1c1e".to_owned(),
                "d33085733f3466815d47d0c67dad88411abab9018b2355f0162f6988d8594da0".to_owned(),
            ]
        );
        assert_eq!(
            hex(&group.models()[0].content_key),
            "c6203f2f3cc66f2cf04dae7b3a6c7800856d1f24d557443a4d2727e50b057eef"
        );
        assert_eq!(
            hex(&group.models()[1].content_key),
            "31ed7c29bb2aa77af1d1927a401c84fa95f7117b319d0b1401c534f0e6f28faa"
        );
        println!(
            "SOURCE corrected law={} structure={} AND_custom={} OR_custom={} reverse_source_indices={:?}",
            hex(&law_key.reference()[2..]),
            hex(&group.structure_key().reference()[2..]),
            hex(&group.models()[0].content_key),
            hex(&group.models()[1].content_key),
            group.law_source_de_bruijn()
        );
        group.release(&mut account);
        assert_eq!(account.live(), 27);
    }
}
