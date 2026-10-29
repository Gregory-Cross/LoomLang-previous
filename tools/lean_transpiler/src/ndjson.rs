//! Lossless decoder and encoder for the lean4export NDJSON export format 3.1.0.
//!
//! [`decode`] keeps every record, every field and the producer's own index identities (`in` for
//! names, `il` for levels, `ie` for expressions), so shared expression graphs stay shared and
//! [`ExportFile::encode`] writes the records back. Wrong format versions, unknown records, keys or
//! tags, non-consecutive or forward indices, a second name record for an already-recorded
//! structured name, duplicate declarations, and CRLF, UTF-16, BOM or non-UTF-8 input are rejected
//! with a [`DecodeError`] naming the line.
//!
//! Because every structured name has exactly one name index, comparing [`NameIdx`] values
//! compares structured names (string and numeric segments exactly); dotted text is never used as
//! identity.
//!
//! Format source: `format_ndjson.md` and `Export.lean` of `leanprover/lean4export` at tag
//! `v4.34.0` (commit `076e8e57707e813375e8f9da8bf989799ace9680`). The `axiom`, `opaque`, `quot`,
//! `imax` and `mdata` shapes are taken from that specification; the first captured export
//! contains none of them.

use crate::json::{self, Json, JsonErrorKind};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The only format version this decoder accepts.
pub const FORMAT_VERSION: &str = "3.1.0";

macro_rules! index_type {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(pub u32);

        impl $name {
            pub fn index(self) -> usize {
                self.0 as usize
            }
        }
    };
}

index_type!(
    /// A name's `in` index. Index 0 is the implicit anonymous name.
    NameIdx
);
index_type!(
    /// A level's `il` index. Index 0 is the implicit level zero.
    LevelIdx
);
index_type!(
    /// An expression's `ie` index; expressions are numbered from 0.
    ExprIdx
);

/// The three index tables. Indices are `u32` (0 through 4,294,967,295), so each table holds at
/// most 2^32 entries, counting the implicit entry 0 of the name and level tables. A larger index
/// is rejected with [`DecodeErrorKind::IndexTooLarge`], never truncated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Table {
    Name,
    Level,
    Expr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportMeta {
    pub exporter_name: String,
    pub exporter_version: String,
    pub format_version: String,
    pub lean_version: String,
    pub lean_githash: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NameNode {
    Anonymous,
    Str { pre: NameIdx, part: String },
    Num { pre: NameIdx, part: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LevelNode {
    Zero,
    Succ(LevelIdx),
    Max(LevelIdx, LevelIdx),
    IMax(LevelIdx, LevelIdx),
    Param(NameIdx),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinderInfo {
    Default,
    Implicit,
    StrictImplicit,
    InstImplicit,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprNode {
    BVar(u64),
    Sort(LevelIdx),
    Const {
        name: NameIdx,
        levels: Vec<LevelIdx>,
    },
    App {
        function: ExprIdx,
        argument: ExprIdx,
    },
    Lam {
        name: NameIdx,
        binder_type: ExprIdx,
        body: ExprIdx,
        info: BinderInfo,
    },
    ForallE {
        name: NameIdx,
        binder_type: ExprIdx,
        body: ExprIdx,
        info: BinderInfo,
    },
    LetE {
        name: NameIdx,
        binder_type: ExprIdx,
        value: ExprIdx,
        body: ExprIdx,
        nondep: bool,
    },
    Proj {
        type_name: NameIdx,
        field: u64,
        structure: ExprIdx,
    },
    /// Decimal digits exactly as exported.
    NatVal(String),
    StrVal(String),
    /// Only present with `--export-mdata`. Wire shape `{"data": object, "expr": integer}`: the
    /// wrapped expression is a checked backward reference; the metadata object is preserved
    /// verbatim and not interpreted.
    MData {
        expr: ExprIdx,
        data: Json,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReducibilityHints {
    Opaque,
    Abbrev,
    Regular(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefSafety {
    Safe,
    Unsafe,
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuotKind {
    Type,
    Ctor,
    Lift,
    Ind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxiomRecord {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub is_unsafe: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefRecord {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub value: ExprIdx,
    pub hints: ReducibilityHints,
    pub safety: DefSafety,
    pub all: Vec<NameIdx>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThmRecord {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub value: ExprIdx,
    pub all: Vec<NameIdx>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpaqueRecord {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub value: ExprIdx,
    pub is_unsafe: bool,
    pub all: Vec<NameIdx>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotRecord {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub kind: QuotKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InductiveTypeVal {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub num_params: u64,
    pub num_indices: u64,
    pub all: Vec<NameIdx>,
    pub ctors: Vec<NameIdx>,
    pub num_nested: u64,
    pub is_rec: bool,
    pub is_unsafe: bool,
    pub is_reflexive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstructorVal {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub induct: NameIdx,
    pub cidx: u64,
    pub num_params: u64,
    pub num_fields: u64,
    pub is_unsafe: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecursorRule {
    pub ctor: NameIdx,
    pub nfields: u64,
    pub rhs: ExprIdx,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecursorVal {
    pub name: NameIdx,
    pub level_params: Vec<NameIdx>,
    pub ty: ExprIdx,
    pub all: Vec<NameIdx>,
    pub num_params: u64,
    pub num_indices: u64,
    pub num_motives: u64,
    pub num_minors: u64,
    pub rules: Vec<RecursorRule>,
    pub k: bool,
    pub is_unsafe: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InductiveRecord {
    pub types: Vec<InductiveTypeVal>,
    pub ctors: Vec<ConstructorVal>,
    pub recs: Vec<RecursorVal>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclRecord {
    Axiom(AxiomRecord),
    Def(DefRecord),
    Thm(ThmRecord),
    Opaque(OpaqueRecord),
    Quot(QuotRecord),
    Inductive(InductiveRecord),
}

impl DeclRecord {
    /// Every constant this record declares, in record order (for an inductive block: its types,
    /// then constructors, then recursors).
    pub fn declared_names(&self) -> Vec<NameIdx> {
        match self {
            DeclRecord::Axiom(r) => vec![r.name],
            DeclRecord::Def(r) => vec![r.name],
            DeclRecord::Thm(r) => vec![r.name],
            DeclRecord::Opaque(r) => vec![r.name],
            DeclRecord::Quot(r) => vec![r.name],
            DeclRecord::Inductive(r) => r
                .types
                .iter()
                .map(|t| t.name)
                .chain(r.ctors.iter().map(|c| c.name))
                .chain(r.recs.iter().map(|c| c.name))
                .collect(),
        }
    }
}

/// One line after the meta line, in the producer's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineRef {
    Name(NameIdx),
    Level(LevelIdx),
    Expr(ExprIdx),
    Decl(usize),
}

/// A decoded export.
///
/// Invariants, established by [`decode`]: every index refers to an earlier entry of its table;
/// every structured name has exactly one name index; every declared name is declared once; and
/// `order` lists each non-implicit table entry and each declaration exactly once. The fields are
/// public for inspection. A caller that mutates them must keep these invariants, otherwise
/// [`ExportFile::encode`], [`ExportFile::find_name`] or [`crate::normalized::normalize`] may
/// panic or give wrong results.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportFile {
    pub meta: ExportMeta,
    /// Indexed by [`NameIdx`]; entry 0 is [`NameNode::Anonymous`].
    pub names: Vec<NameNode>,
    /// Indexed by [`LevelIdx`]; entry 0 is [`LevelNode::Zero`].
    pub levels: Vec<LevelNode>,
    /// Indexed by [`ExprIdx`].
    pub exprs: Vec<ExprNode>,
    pub decls: Vec<DeclRecord>,
    pub order: Vec<LineRef>,
    /// (parent, last segment) → the unique index of that structured name.
    name_keys: HashMap<(NameIdx, NameSegment), NameIdx>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeErrorKind {
    Utf16ByteOrderMark,
    Utf8ByteOrderMark,
    NulByte,
    CarriageReturn,
    InvalidUtf8,
    EmptyInput,
    MissingFinalNewline,
    EmptyLine,
    Json(JsonErrorKind),
    MissingMeta,
    UnexpectedMeta,
    UnsupportedFormatVersion(String),
    UnknownRecord(String),
    UnexpectedKeys {
        record: &'static str,
        found: Vec<String>,
    },
    WrongType {
        record: &'static str,
        field: &'static str,
    },
    UnknownTag {
        record: &'static str,
        field: &'static str,
        value: String,
    },
    NonConsecutiveIndex {
        table: Table,
        expected: u64,
        found: u64,
    },
    IndexTooLarge {
        table: Table,
        value: u64,
    },
    DanglingReference {
        table: Table,
        index: u64,
    },
    InvalidNatLiteral,
    /// A name record repeats the structured name already recorded at `first`.
    DuplicateName {
        first: NameIdx,
    },
    DuplicateDeclaration(NameIdx),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodeError {
    /// 1-based line number; 0 for problems with the input as a whole.
    pub line: usize,
    pub kind: DecodeErrorKind,
}

fn error(line: usize, kind: DecodeErrorKind) -> DecodeError {
    DecodeError { line, kind }
}

fn line_of(input: &[u8], byte: usize) -> usize {
    1 + input[..byte].iter().filter(|&&b| b == b'\n').count()
}

fn check_encoding(input: &[u8]) -> Result<(), DecodeError> {
    if input.starts_with(&[0xFF, 0xFE]) || input.starts_with(&[0xFE, 0xFF]) {
        return Err(error(0, DecodeErrorKind::Utf16ByteOrderMark));
    }
    if input.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return Err(error(0, DecodeErrorKind::Utf8ByteOrderMark));
    }
    if let Some(at) = input.iter().position(|&b| b == 0) {
        return Err(error(line_of(input, at), DecodeErrorKind::NulByte));
    }
    if let Some(at) = input.iter().position(|&b| b == b'\r') {
        return Err(error(line_of(input, at), DecodeErrorKind::CarriageReturn));
    }
    if let Err(e) = std::str::from_utf8(input) {
        return Err(error(
            line_of(input, e.valid_up_to()),
            DecodeErrorKind::InvalidUtf8,
        ));
    }
    Ok(())
}

/// Decodes one complete export. Every line, including the last, must end with `\n`.
pub fn decode(input: &[u8]) -> Result<ExportFile, DecodeError> {
    check_encoding(input)?;
    let text = std::str::from_utf8(input).map_err(|_| error(0, DecodeErrorKind::InvalidUtf8))?;
    if text.is_empty() {
        return Err(error(0, DecodeErrorKind::EmptyInput));
    }
    if !text.ends_with('\n') {
        return Err(error(
            line_of(input, input.len()),
            DecodeErrorKind::MissingFinalNewline,
        ));
    }
    let mut decoder = Decoder::default();
    for (i, line) in text[..text.len() - 1].split('\n').enumerate() {
        let number = i + 1;
        if line.is_empty() {
            return Err(error(number, DecodeErrorKind::EmptyLine));
        }
        let value = json::parse(line).map_err(|e| error(number, DecodeErrorKind::Json(e.kind)))?;
        if number == 1 {
            decoder.meta = Some(decode_meta(&value)?);
        } else {
            decoder.record(number, &value)?;
        }
    }
    decoder.finish()
}

/// Exact key-set access to one JSON object.
struct Fields<'a> {
    line: usize,
    record: &'static str,
    members: &'a [(String, Json)],
}

impl<'a> Fields<'a> {
    fn new(
        line: usize,
        record: &'static str,
        value: &'a Json,
        keys: &[&str],
    ) -> Result<Self, DecodeError> {
        let Json::Obj(members) = value else {
            return Err(error(
                line,
                DecodeErrorKind::WrongType {
                    record,
                    field: "(record)",
                },
            ));
        };
        let mut found: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).collect();
        found.sort_unstable();
        let mut wanted: Vec<&str> = keys.to_vec();
        wanted.sort_unstable();
        if found != wanted {
            return Err(error(
                line,
                DecodeErrorKind::UnexpectedKeys {
                    record,
                    found: found.into_iter().map(String::from).collect(),
                },
            ));
        }
        Ok(Fields {
            line,
            record,
            members,
        })
    }

    fn wrong(&self, field: &'static str) -> DecodeError {
        error(
            self.line,
            DecodeErrorKind::WrongType {
                record: self.record,
                field,
            },
        )
    }

    fn get(&self, field: &'static str) -> Result<&'a Json, DecodeError> {
        self.members
            .iter()
            .find(|(k, _)| k == field)
            .map(|(_, v)| v)
            .ok_or_else(|| self.wrong(field))
    }

    fn uint(&self, field: &'static str) -> Result<u64, DecodeError> {
        match self.get(field)? {
            Json::Int(n) => Ok(*n),
            _ => Err(self.wrong(field)),
        }
    }

    fn boolean(&self, field: &'static str) -> Result<bool, DecodeError> {
        match self.get(field)? {
            Json::Bool(b) => Ok(*b),
            _ => Err(self.wrong(field)),
        }
    }

    fn string(&self, field: &'static str) -> Result<&'a str, DecodeError> {
        match self.get(field)? {
            Json::Str(s) => Ok(s.as_str()),
            _ => Err(self.wrong(field)),
        }
    }

    fn array(&self, field: &'static str) -> Result<&'a [Json], DecodeError> {
        match self.get(field)? {
            Json::Arr(items) => Ok(items.as_slice()),
            _ => Err(self.wrong(field)),
        }
    }

    fn uints(&self, field: &'static str) -> Result<Vec<u64>, DecodeError> {
        self.array(field)?
            .iter()
            .map(|item| match item {
                Json::Int(n) => Ok(*n),
                _ => Err(self.wrong(field)),
            })
            .collect()
    }

    fn object(
        &self,
        field: &'static str,
        record: &'static str,
        keys: &[&str],
    ) -> Result<Fields<'a>, DecodeError> {
        Fields::new(self.line, record, self.get(field)?, keys)
    }

    fn tag(&self, field: &'static str, value: &str) -> DecodeError {
        error(
            self.line,
            DecodeErrorKind::UnknownTag {
                record: self.record,
                field,
                value: value.to_owned(),
            },
        )
    }
}

fn decode_meta(value: &Json) -> Result<ExportMeta, DecodeError> {
    let is_meta = matches!(value, Json::Obj(m) if m.iter().any(|(k, _)| k == "meta"));
    if !is_meta {
        return Err(error(1, DecodeErrorKind::MissingMeta));
    }
    let top = Fields::new(1, "meta", value, &["meta"])?;
    let meta = top.object("meta", "meta", &["exporter", "format", "lean"])?;
    let format = meta.object("format", "meta.format", &["version"])?;
    let format_version = format.string("version")?;
    if format_version != FORMAT_VERSION {
        return Err(error(
            1,
            DecodeErrorKind::UnsupportedFormatVersion(format_version.to_owned()),
        ));
    }
    let exporter = meta.object("exporter", "meta.exporter", &["name", "version"])?;
    let lean = meta.object("lean", "meta.lean", &["githash", "version"])?;
    Ok(ExportMeta {
        exporter_name: exporter.string("name")?.to_owned(),
        exporter_version: exporter.string("version")?.to_owned(),
        format_version: format_version.to_owned(),
        lean_version: lean.string("version")?.to_owned(),
        lean_githash: lean.string("githash")?.to_owned(),
    })
}

struct Decoder {
    meta: Option<ExportMeta>,
    names: Vec<NameNode>,
    levels: Vec<LevelNode>,
    exprs: Vec<ExprNode>,
    decls: Vec<DeclRecord>,
    order: Vec<LineRef>,
    declared: HashSet<NameIdx>,
    name_keys: HashMap<(NameIdx, NameSegment), NameIdx>,
}

impl Default for Decoder {
    fn default() -> Self {
        Decoder {
            meta: None,
            names: vec![NameNode::Anonymous],
            levels: vec![LevelNode::Zero],
            exprs: Vec::new(),
            decls: Vec::new(),
            order: Vec::new(),
            declared: HashSet::new(),
            name_keys: HashMap::new(),
        }
    }
}

fn single_kind(members: &[(String, Json)], index_key: &str) -> Option<String> {
    let others: Vec<&String> = members
        .iter()
        .map(|(k, _)| k)
        .filter(|k| *k != index_key)
        .collect();
    match others.as_slice() {
        [only] => Some((*only).clone()),
        _ => None,
    }
}

fn keys_of(members: &[(String, Json)]) -> String {
    let mut keys: Vec<&str> = members.iter().map(|(k, _)| k.as_str()).collect();
    keys.sort_unstable();
    keys.join(",")
}

impl Decoder {
    fn len(&self, table: Table) -> u64 {
        let len = match table {
            Table::Name => self.names.len(),
            Table::Level => self.levels.len(),
            Table::Expr => self.exprs.len(),
        };
        len as u64
    }

    fn define(&self, line: usize, table: Table, value: u64) -> Result<u32, DecodeError> {
        let next = self.len(table);
        if value != next {
            return Err(error(
                line,
                DecodeErrorKind::NonConsecutiveIndex {
                    table,
                    expected: next,
                    found: value,
                },
            ));
        }
        u32::try_from(value)
            .map_err(|_| error(line, DecodeErrorKind::IndexTooLarge { table, value }))
    }

    fn reference(&self, line: usize, table: Table, value: u64) -> Result<u32, DecodeError> {
        if value >= self.len(table) {
            return Err(error(
                line,
                DecodeErrorKind::DanglingReference {
                    table,
                    index: value,
                },
            ));
        }
        // `len` never exceeds u32::MAX + 1, so the conversion cannot fail.
        Ok(value as u32)
    }

    fn name(&self, f: &Fields, field: &'static str) -> Result<NameIdx, DecodeError> {
        Ok(NameIdx(self.reference(
            f.line,
            Table::Name,
            f.uint(field)?,
        )?))
    }

    fn names_of(&self, f: &Fields, field: &'static str) -> Result<Vec<NameIdx>, DecodeError> {
        f.uints(field)?
            .into_iter()
            .map(|v| Ok(NameIdx(self.reference(f.line, Table::Name, v)?)))
            .collect()
    }

    fn level(&self, f: &Fields, field: &'static str) -> Result<LevelIdx, DecodeError> {
        Ok(LevelIdx(self.reference(
            f.line,
            Table::Level,
            f.uint(field)?,
        )?))
    }

    fn expr(&self, f: &Fields, field: &'static str) -> Result<ExprIdx, DecodeError> {
        Ok(ExprIdx(self.reference(
            f.line,
            Table::Expr,
            f.uint(field)?,
        )?))
    }

    fn record(&mut self, line: usize, value: &Json) -> Result<(), DecodeError> {
        let Json::Obj(members) = value else {
            return Err(error(
                line,
                DecodeErrorKind::UnknownRecord("not an object".to_owned()),
            ));
        };
        let has = |key: &str| members.iter().any(|(k, _)| k == key);
        if has("meta") {
            return Err(error(line, DecodeErrorKind::UnexpectedMeta));
        }
        if has("in") {
            self.name_record(line, value, members)
        } else if has("il") {
            self.level_record(line, value, members)
        } else if has("ie") {
            self.expr_record(line, value, members)
        } else if members.len() == 1 {
            self.decl_record(line, value, &members[0].0)
        } else {
            Err(error(
                line,
                DecodeErrorKind::UnknownRecord(keys_of(members)),
            ))
        }
    }

    fn name_record(
        &mut self,
        line: usize,
        value: &Json,
        members: &[(String, Json)],
    ) -> Result<(), DecodeError> {
        let kind = single_kind(members, "in")
            .ok_or_else(|| error(line, DecodeErrorKind::UnknownRecord(keys_of(members))))?;
        let node = match kind.as_str() {
            "str" => {
                let f = Fields::new(line, "name", value, &["in", "str"])?;
                let body = f.object("str", "name.str", &["pre", "str"])?;
                NameNode::Str {
                    pre: self.name(&body, "pre")?,
                    part: body.string("str")?.to_owned(),
                }
            }
            "num" => {
                let f = Fields::new(line, "name", value, &["in", "num"])?;
                let body = f.object("num", "name.num", &["i", "pre"])?;
                NameNode::Num {
                    pre: self.name(&body, "pre")?,
                    part: body.uint("i")?,
                }
            }
            other => {
                return Err(error(
                    line,
                    DecodeErrorKind::UnknownTag {
                        record: "name",
                        field: "(kind)",
                        value: other.to_owned(),
                    },
                ));
            }
        };
        let f = Fields::new(line, "name", value, &["in", kind.as_str()])?;
        let index = self.define(line, Table::Name, f.uint("in")?)?;
        // One index per structured name: `pre` is already unique, so (pre, segment) is too.
        let key = match &node {
            NameNode::Str { pre, part } => (*pre, NameSegment::Str(part.clone())),
            NameNode::Num { pre, part } => (*pre, NameSegment::Num(*part)),
            NameNode::Anonymous => unreachable!("name records are never anonymous"),
        };
        if let Some(&first) = self.name_keys.get(&key) {
            return Err(error(line, DecodeErrorKind::DuplicateName { first }));
        }
        self.name_keys.insert(key, NameIdx(index));
        self.names.push(node);
        self.order.push(LineRef::Name(NameIdx(index)));
        Ok(())
    }

    fn level_record(
        &mut self,
        line: usize,
        value: &Json,
        members: &[(String, Json)],
    ) -> Result<(), DecodeError> {
        let kind = single_kind(members, "il")
            .ok_or_else(|| error(line, DecodeErrorKind::UnknownRecord(keys_of(members))))?;
        let f = Fields::new(line, "level", value, &["il", kind.as_str()])?;
        let pair = |field: &'static str| -> Result<(LevelIdx, LevelIdx), DecodeError> {
            match f.uints(field)?.as_slice() {
                [a, b] => Ok((
                    LevelIdx(self.reference(line, Table::Level, *a)?),
                    LevelIdx(self.reference(line, Table::Level, *b)?),
                )),
                _ => Err(f.wrong(field)),
            }
        };
        let node = match kind.as_str() {
            "succ" => LevelNode::Succ(self.level(&f, "succ")?),
            "max" => {
                let (a, b) = pair("max")?;
                LevelNode::Max(a, b)
            }
            "imax" => {
                let (a, b) = pair("imax")?;
                LevelNode::IMax(a, b)
            }
            "param" => LevelNode::Param(self.name(&f, "param")?),
            other => return Err(f.tag("(kind)", other)),
        };
        let index = self.define(line, Table::Level, f.uint("il")?)?;
        self.levels.push(node);
        self.order.push(LineRef::Level(LevelIdx(index)));
        Ok(())
    }

    fn binder(&self, f: &Fields) -> Result<(NameIdx, ExprIdx, ExprIdx, BinderInfo), DecodeError> {
        let info = match f.string("binderInfo")? {
            "default" => BinderInfo::Default,
            "implicit" => BinderInfo::Implicit,
            "strictImplicit" => BinderInfo::StrictImplicit,
            "instImplicit" => BinderInfo::InstImplicit,
            other => return Err(f.tag("binderInfo", other)),
        };
        Ok((
            self.name(f, "name")?,
            self.expr(f, "type")?,
            self.expr(f, "body")?,
            info,
        ))
    }

    fn expr_record(
        &mut self,
        line: usize,
        value: &Json,
        members: &[(String, Json)],
    ) -> Result<(), DecodeError> {
        let kind = single_kind(members, "ie")
            .ok_or_else(|| error(line, DecodeErrorKind::UnknownRecord(keys_of(members))))?;
        let f = Fields::new(line, "expr", value, &["ie", kind.as_str()])?;
        let node = match kind.as_str() {
            "bvar" => ExprNode::BVar(f.uint("bvar")?),
            "sort" => ExprNode::Sort(self.level(&f, "sort")?),
            "const" => {
                let body = f.object("const", "expr.const", &["name", "us"])?;
                let levels = body
                    .uints("us")?
                    .into_iter()
                    .map(|v| Ok(LevelIdx(self.reference(line, Table::Level, v)?)))
                    .collect::<Result<Vec<_>, DecodeError>>()?;
                ExprNode::Const {
                    name: self.name(&body, "name")?,
                    levels,
                }
            }
            "app" => {
                let body = f.object("app", "expr.app", &["arg", "fn"])?;
                ExprNode::App {
                    function: self.expr(&body, "fn")?,
                    argument: self.expr(&body, "arg")?,
                }
            }
            "lam" => {
                let body = f.object("lam", "expr.lam", &["binderInfo", "body", "name", "type"])?;
                let (name, binder_type, body, info) = self.binder(&body)?;
                ExprNode::Lam {
                    name,
                    binder_type,
                    body,
                    info,
                }
            }
            "forallE" => {
                let body = f.object(
                    "forallE",
                    "expr.forallE",
                    &["binderInfo", "body", "name", "type"],
                )?;
                let (name, binder_type, body, info) = self.binder(&body)?;
                ExprNode::ForallE {
                    name,
                    binder_type,
                    body,
                    info,
                }
            }
            "letE" => {
                let body = f.object(
                    "letE",
                    "expr.letE",
                    &["body", "name", "nondep", "type", "value"],
                )?;
                ExprNode::LetE {
                    name: self.name(&body, "name")?,
                    binder_type: self.expr(&body, "type")?,
                    value: self.expr(&body, "value")?,
                    body: self.expr(&body, "body")?,
                    nondep: body.boolean("nondep")?,
                }
            }
            "proj" => {
                let body = f.object("proj", "expr.proj", &["idx", "struct", "typeName"])?;
                ExprNode::Proj {
                    type_name: self.name(&body, "typeName")?,
                    field: body.uint("idx")?,
                    structure: self.expr(&body, "struct")?,
                }
            }
            "natVal" => {
                let digits = f.string("natVal")?;
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return Err(error(line, DecodeErrorKind::InvalidNatLiteral));
                }
                ExprNode::NatVal(digits.to_owned())
            }
            "strVal" => ExprNode::StrVal(f.string("strVal")?.to_owned()),
            "mdata" => {
                let body = f.object("mdata", "expr.mdata", &["data", "expr"])?;
                let data = body.get("data")?;
                if !matches!(data, Json::Obj(_)) {
                    return Err(body.wrong("data"));
                }
                ExprNode::MData {
                    expr: self.expr(&body, "expr")?,
                    data: data.clone(),
                }
            }
            other => return Err(f.tag("(kind)", other)),
        };
        let index = self.define(line, Table::Expr, f.uint("ie")?)?;
        self.exprs.push(node);
        self.order.push(LineRef::Expr(ExprIdx(index)));
        Ok(())
    }

    fn decl_record(&mut self, line: usize, value: &Json, kind: &str) -> Result<(), DecodeError> {
        let record = match kind {
            "axiom" => {
                let top = Fields::new(line, "axiom", value, &["axiom"])?;
                let f = top.object(
                    "axiom",
                    "axiom",
                    &["isUnsafe", "levelParams", "name", "type"],
                )?;
                DeclRecord::Axiom(AxiomRecord {
                    name: self.name(&f, "name")?,
                    level_params: self.names_of(&f, "levelParams")?,
                    ty: self.expr(&f, "type")?,
                    is_unsafe: f.boolean("isUnsafe")?,
                })
            }
            "def" => {
                let top = Fields::new(line, "def", value, &["def"])?;
                let f = top.object(
                    "def",
                    "def",
                    &[
                        "all",
                        "hints",
                        "levelParams",
                        "name",
                        "safety",
                        "type",
                        "value",
                    ],
                )?;
                let hints = match f.get("hints")? {
                    Json::Str(s) if s == "opaque" => ReducibilityHints::Opaque,
                    Json::Str(s) if s == "abbrev" => ReducibilityHints::Abbrev,
                    Json::Str(s) => return Err(f.tag("hints", s)),
                    Json::Obj(_) => {
                        let regular = f.object("hints", "def.hints", &["regular"])?;
                        ReducibilityHints::Regular(regular.uint("regular")?)
                    }
                    _ => return Err(f.wrong("hints")),
                };
                let safety = match f.string("safety")? {
                    "safe" => DefSafety::Safe,
                    "unsafe" => DefSafety::Unsafe,
                    "partial" => DefSafety::Partial,
                    other => return Err(f.tag("safety", other)),
                };
                DeclRecord::Def(DefRecord {
                    name: self.name(&f, "name")?,
                    level_params: self.names_of(&f, "levelParams")?,
                    ty: self.expr(&f, "type")?,
                    value: self.expr(&f, "value")?,
                    hints,
                    safety,
                    all: self.names_of(&f, "all")?,
                })
            }
            "thm" => {
                let top = Fields::new(line, "thm", value, &["thm"])?;
                let f = top.object(
                    "thm",
                    "thm",
                    &["all", "levelParams", "name", "type", "value"],
                )?;
                DeclRecord::Thm(ThmRecord {
                    name: self.name(&f, "name")?,
                    level_params: self.names_of(&f, "levelParams")?,
                    ty: self.expr(&f, "type")?,
                    value: self.expr(&f, "value")?,
                    all: self.names_of(&f, "all")?,
                })
            }
            "opaque" => {
                let top = Fields::new(line, "opaque", value, &["opaque"])?;
                let f = top.object(
                    "opaque",
                    "opaque",
                    &["all", "isUnsafe", "levelParams", "name", "type", "value"],
                )?;
                DeclRecord::Opaque(OpaqueRecord {
                    name: self.name(&f, "name")?,
                    level_params: self.names_of(&f, "levelParams")?,
                    ty: self.expr(&f, "type")?,
                    value: self.expr(&f, "value")?,
                    is_unsafe: f.boolean("isUnsafe")?,
                    all: self.names_of(&f, "all")?,
                })
            }
            "quot" => {
                let top = Fields::new(line, "quot", value, &["quot"])?;
                let f = top.object("quot", "quot", &["kind", "levelParams", "name", "type"])?;
                let kind = match f.string("kind")? {
                    "type" => QuotKind::Type,
                    "ctor" => QuotKind::Ctor,
                    "lift" => QuotKind::Lift,
                    "ind" => QuotKind::Ind,
                    other => return Err(f.tag("kind", other)),
                };
                DeclRecord::Quot(QuotRecord {
                    name: self.name(&f, "name")?,
                    level_params: self.names_of(&f, "levelParams")?,
                    ty: self.expr(&f, "type")?,
                    kind,
                })
            }
            "inductive" => DeclRecord::Inductive(self.inductive(line, value)?),
            other => {
                return Err(error(
                    line,
                    DecodeErrorKind::UnknownRecord(other.to_owned()),
                ));
            }
        };
        for name in record.declared_names() {
            if !self.declared.insert(name) {
                return Err(error(line, DecodeErrorKind::DuplicateDeclaration(name)));
            }
        }
        self.decls.push(record);
        self.order.push(LineRef::Decl(self.decls.len() - 1));
        Ok(())
    }

    fn inductive(&self, line: usize, value: &Json) -> Result<InductiveRecord, DecodeError> {
        let top = Fields::new(line, "inductive", value, &["inductive"])?;
        let f = top.object("inductive", "inductive", &["ctors", "recs", "types"])?;
        let mut types = Vec::new();
        for item in f.array("types")? {
            let t = Fields::new(
                line,
                "inductive.types",
                item,
                &[
                    "all",
                    "ctors",
                    "isRec",
                    "isReflexive",
                    "isUnsafe",
                    "levelParams",
                    "name",
                    "numIndices",
                    "numNested",
                    "numParams",
                    "type",
                ],
            )?;
            types.push(InductiveTypeVal {
                name: self.name(&t, "name")?,
                level_params: self.names_of(&t, "levelParams")?,
                ty: self.expr(&t, "type")?,
                num_params: t.uint("numParams")?,
                num_indices: t.uint("numIndices")?,
                all: self.names_of(&t, "all")?,
                ctors: self.names_of(&t, "ctors")?,
                num_nested: t.uint("numNested")?,
                is_rec: t.boolean("isRec")?,
                is_unsafe: t.boolean("isUnsafe")?,
                is_reflexive: t.boolean("isReflexive")?,
            });
        }
        let mut ctors = Vec::new();
        for item in f.array("ctors")? {
            let c = Fields::new(
                line,
                "inductive.ctors",
                item,
                &[
                    "cidx",
                    "induct",
                    "isUnsafe",
                    "levelParams",
                    "name",
                    "numFields",
                    "numParams",
                    "type",
                ],
            )?;
            ctors.push(ConstructorVal {
                name: self.name(&c, "name")?,
                level_params: self.names_of(&c, "levelParams")?,
                ty: self.expr(&c, "type")?,
                induct: self.name(&c, "induct")?,
                cidx: c.uint("cidx")?,
                num_params: c.uint("numParams")?,
                num_fields: c.uint("numFields")?,
                is_unsafe: c.boolean("isUnsafe")?,
            });
        }
        let mut recs = Vec::new();
        for item in f.array("recs")? {
            let r = Fields::new(
                line,
                "inductive.recs",
                item,
                &[
                    "all",
                    "isUnsafe",
                    "k",
                    "levelParams",
                    "name",
                    "numIndices",
                    "numMinors",
                    "numMotives",
                    "numParams",
                    "rules",
                    "type",
                ],
            )?;
            let mut rules = Vec::new();
            for rule in r.array("rules")? {
                let rule = Fields::new(
                    line,
                    "inductive.recs.rules",
                    rule,
                    &["ctor", "nfields", "rhs"],
                )?;
                rules.push(RecursorRule {
                    ctor: self.name(&rule, "ctor")?,
                    nfields: rule.uint("nfields")?,
                    rhs: self.expr(&rule, "rhs")?,
                });
            }
            recs.push(RecursorVal {
                name: self.name(&r, "name")?,
                level_params: self.names_of(&r, "levelParams")?,
                ty: self.expr(&r, "type")?,
                all: self.names_of(&r, "all")?,
                num_params: r.uint("numParams")?,
                num_indices: r.uint("numIndices")?,
                num_motives: r.uint("numMotives")?,
                num_minors: r.uint("numMinors")?,
                rules,
                k: r.boolean("k")?,
                is_unsafe: r.boolean("isUnsafe")?,
            });
        }
        Ok(InductiveRecord { types, ctors, recs })
    }

    fn finish(self) -> Result<ExportFile, DecodeError> {
        let meta = self
            .meta
            .ok_or_else(|| error(1, DecodeErrorKind::MissingMeta))?;
        Ok(ExportFile {
            meta,
            names: self.names,
            levels: self.levels,
            exprs: self.exprs,
            decls: self.decls,
            order: self.order,
            name_keys: self.name_keys,
        })
    }
}

/// One segment of a name, root first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NameSegment {
    Str(String),
    Num(u64),
}

/// Record counts of one export.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Census {
    /// All lines, including the meta line.
    pub lines: usize,
    pub name_records: usize,
    pub level_records: usize,
    pub expr_records: usize,
    pub expr_kinds: BTreeMap<&'static str, usize>,
    pub axioms: usize,
    pub defs: usize,
    pub thms: usize,
    pub opaques: usize,
    pub quots: usize,
    pub inductive_blocks: usize,
    pub inductive_types: usize,
    pub constructors: usize,
    pub recursors: usize,
    /// Every declared constant, inductive members included.
    pub declarations: usize,
}

fn int(value: u64) -> Json {
    Json::Int(value)
}

fn idx_list<T: Copy>(items: &[T], get: impl Fn(T) -> u32) -> Json {
    Json::Arr(
        items
            .iter()
            .map(|&i| Json::Int(u64::from(get(i))))
            .collect(),
    )
}

fn obj(members: Vec<(&str, Json)>) -> Json {
    Json::Obj(
        members
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

fn binder_info(info: BinderInfo) -> Json {
    Json::Str(
        match info {
            BinderInfo::Default => "default",
            BinderInfo::Implicit => "implicit",
            BinderInfo::StrictImplicit => "strictImplicit",
            BinderInfo::InstImplicit => "instImplicit",
        }
        .to_owned(),
    )
}

impl ExportFile {
    /// Writes the export back in the producer's canonical form: compact JSON with sorted keys, one
    /// record per line, in the original line order.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let meta = &self.meta;
        let meta_json = obj(vec![(
            "meta",
            obj(vec![
                (
                    "exporter",
                    obj(vec![
                        ("name", Json::Str(meta.exporter_name.clone())),
                        ("version", Json::Str(meta.exporter_version.clone())),
                    ]),
                ),
                (
                    "format",
                    obj(vec![("version", Json::Str(meta.format_version.clone()))]),
                ),
                (
                    "lean",
                    obj(vec![
                        ("githash", Json::Str(meta.lean_githash.clone())),
                        ("version", Json::Str(meta.lean_version.clone())),
                    ]),
                ),
            ]),
        )]);
        json::write_canonical(&meta_json, &mut out);
        out.push(b'\n');
        for line in &self.order {
            json::write_canonical(&self.line_json(*line), &mut out);
            out.push(b'\n');
        }
        out
    }

    fn line_json(&self, line: LineRef) -> Json {
        match line {
            LineRef::Name(i) => {
                let body = match &self.names[i.index()] {
                    NameNode::Str { pre, part } => (
                        "str",
                        obj(vec![
                            ("pre", int(pre.0.into())),
                            ("str", Json::Str(part.clone())),
                        ]),
                    ),
                    NameNode::Num { pre, part } => (
                        "num",
                        obj(vec![("i", int(*part)), ("pre", int(pre.0.into()))]),
                    ),
                    NameNode::Anonymous => unreachable!("the anonymous name has no line"),
                };
                obj(vec![("in", int(i.0.into())), body])
            }
            LineRef::Level(i) => {
                let pair =
                    |a: LevelIdx, b: LevelIdx| Json::Arr(vec![int(a.0.into()), int(b.0.into())]);
                let body = match &self.levels[i.index()] {
                    LevelNode::Succ(l) => ("succ", int(l.0.into())),
                    LevelNode::Max(a, b) => ("max", pair(*a, *b)),
                    LevelNode::IMax(a, b) => ("imax", pair(*a, *b)),
                    LevelNode::Param(n) => ("param", int(n.0.into())),
                    LevelNode::Zero => unreachable!("level zero has no line"),
                };
                obj(vec![("il", int(i.0.into())), body])
            }
            LineRef::Expr(i) => {
                let body = match &self.exprs[i.index()] {
                    ExprNode::BVar(n) => ("bvar", int(*n)),
                    ExprNode::Sort(l) => ("sort", int(l.0.into())),
                    ExprNode::Const { name, levels } => (
                        "const",
                        obj(vec![
                            ("name", int(name.0.into())),
                            ("us", idx_list(levels, |l| l.0)),
                        ]),
                    ),
                    ExprNode::App { function, argument } => (
                        "app",
                        obj(vec![
                            ("arg", int(argument.0.into())),
                            ("fn", int(function.0.into())),
                        ]),
                    ),
                    ExprNode::Lam {
                        name,
                        binder_type,
                        body,
                        info,
                    } => (
                        "lam",
                        obj(vec![
                            ("binderInfo", binder_info(*info)),
                            ("body", int(body.0.into())),
                            ("name", int(name.0.into())),
                            ("type", int(binder_type.0.into())),
                        ]),
                    ),
                    ExprNode::ForallE {
                        name,
                        binder_type,
                        body,
                        info,
                    } => (
                        "forallE",
                        obj(vec![
                            ("binderInfo", binder_info(*info)),
                            ("body", int(body.0.into())),
                            ("name", int(name.0.into())),
                            ("type", int(binder_type.0.into())),
                        ]),
                    ),
                    ExprNode::LetE {
                        name,
                        binder_type,
                        value,
                        body,
                        nondep,
                    } => (
                        "letE",
                        obj(vec![
                            ("body", int(body.0.into())),
                            ("name", int(name.0.into())),
                            ("nondep", Json::Bool(*nondep)),
                            ("type", int(binder_type.0.into())),
                            ("value", int(value.0.into())),
                        ]),
                    ),
                    ExprNode::Proj {
                        type_name,
                        field,
                        structure,
                    } => (
                        "proj",
                        obj(vec![
                            ("idx", int(*field)),
                            ("struct", int(structure.0.into())),
                            ("typeName", int(type_name.0.into())),
                        ]),
                    ),
                    ExprNode::NatVal(digits) => ("natVal", Json::Str(digits.clone())),
                    ExprNode::StrVal(text) => ("strVal", Json::Str(text.clone())),
                    ExprNode::MData { expr, data } => (
                        "mdata",
                        obj(vec![("data", data.clone()), ("expr", int(expr.0.into()))]),
                    ),
                };
                obj(vec![("ie", int(i.0.into())), body])
            }
            LineRef::Decl(d) => self.decl_json(&self.decls[d]),
        }
    }

    fn decl_json(&self, record: &DeclRecord) -> Json {
        let names = |items: &[NameIdx]| idx_list(items, |n| n.0);
        let (kind, body) = match record {
            DeclRecord::Axiom(r) => (
                "axiom",
                obj(vec![
                    ("isUnsafe", Json::Bool(r.is_unsafe)),
                    ("levelParams", names(&r.level_params)),
                    ("name", int(r.name.0.into())),
                    ("type", int(r.ty.0.into())),
                ]),
            ),
            DeclRecord::Def(r) => (
                "def",
                obj(vec![
                    ("all", names(&r.all)),
                    (
                        "hints",
                        match r.hints {
                            ReducibilityHints::Opaque => Json::Str("opaque".to_owned()),
                            ReducibilityHints::Abbrev => Json::Str("abbrev".to_owned()),
                            ReducibilityHints::Regular(h) => obj(vec![("regular", int(h))]),
                        },
                    ),
                    ("levelParams", names(&r.level_params)),
                    ("name", int(r.name.0.into())),
                    (
                        "safety",
                        Json::Str(
                            match r.safety {
                                DefSafety::Safe => "safe",
                                DefSafety::Unsafe => "unsafe",
                                DefSafety::Partial => "partial",
                            }
                            .to_owned(),
                        ),
                    ),
                    ("type", int(r.ty.0.into())),
                    ("value", int(r.value.0.into())),
                ]),
            ),
            DeclRecord::Thm(r) => (
                "thm",
                obj(vec![
                    ("all", names(&r.all)),
                    ("levelParams", names(&r.level_params)),
                    ("name", int(r.name.0.into())),
                    ("type", int(r.ty.0.into())),
                    ("value", int(r.value.0.into())),
                ]),
            ),
            DeclRecord::Opaque(r) => (
                "opaque",
                obj(vec![
                    ("all", names(&r.all)),
                    ("isUnsafe", Json::Bool(r.is_unsafe)),
                    ("levelParams", names(&r.level_params)),
                    ("name", int(r.name.0.into())),
                    ("type", int(r.ty.0.into())),
                    ("value", int(r.value.0.into())),
                ]),
            ),
            DeclRecord::Quot(r) => (
                "quot",
                obj(vec![
                    (
                        "kind",
                        Json::Str(
                            match r.kind {
                                QuotKind::Type => "type",
                                QuotKind::Ctor => "ctor",
                                QuotKind::Lift => "lift",
                                QuotKind::Ind => "ind",
                            }
                            .to_owned(),
                        ),
                    ),
                    ("levelParams", names(&r.level_params)),
                    ("name", int(r.name.0.into())),
                    ("type", int(r.ty.0.into())),
                ]),
            ),
            DeclRecord::Inductive(r) => (
                "inductive",
                obj(vec![
                    (
                        "ctors",
                        Json::Arr(
                            r.ctors
                                .iter()
                                .map(|c| {
                                    obj(vec![
                                        ("cidx", int(c.cidx)),
                                        ("induct", int(c.induct.0.into())),
                                        ("isUnsafe", Json::Bool(c.is_unsafe)),
                                        ("levelParams", names(&c.level_params)),
                                        ("name", int(c.name.0.into())),
                                        ("numFields", int(c.num_fields)),
                                        ("numParams", int(c.num_params)),
                                        ("type", int(c.ty.0.into())),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                    (
                        "recs",
                        Json::Arr(
                            r.recs
                                .iter()
                                .map(|c| {
                                    obj(vec![
                                        ("all", names(&c.all)),
                                        ("isUnsafe", Json::Bool(c.is_unsafe)),
                                        ("k", Json::Bool(c.k)),
                                        ("levelParams", names(&c.level_params)),
                                        ("name", int(c.name.0.into())),
                                        ("numIndices", int(c.num_indices)),
                                        ("numMinors", int(c.num_minors)),
                                        ("numMotives", int(c.num_motives)),
                                        ("numParams", int(c.num_params)),
                                        (
                                            "rules",
                                            Json::Arr(
                                                c.rules
                                                    .iter()
                                                    .map(|rule| {
                                                        obj(vec![
                                                            ("ctor", int(rule.ctor.0.into())),
                                                            ("nfields", int(rule.nfields)),
                                                            ("rhs", int(rule.rhs.0.into())),
                                                        ])
                                                    })
                                                    .collect(),
                                            ),
                                        ),
                                        ("type", int(c.ty.0.into())),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                    (
                        "types",
                        Json::Arr(
                            r.types
                                .iter()
                                .map(|t| {
                                    obj(vec![
                                        ("all", names(&t.all)),
                                        ("ctors", names(&t.ctors)),
                                        ("isRec", Json::Bool(t.is_rec)),
                                        ("isReflexive", Json::Bool(t.is_reflexive)),
                                        ("isUnsafe", Json::Bool(t.is_unsafe)),
                                        ("levelParams", names(&t.level_params)),
                                        ("name", int(t.name.0.into())),
                                        ("numIndices", int(t.num_indices)),
                                        ("numNested", int(t.num_nested)),
                                        ("numParams", int(t.num_params)),
                                        ("type", int(t.ty.0.into())),
                                    ])
                                })
                                .collect(),
                        ),
                    ),
                ]),
            ),
        };
        obj(vec![(kind, body)])
    }

    /// The segments of a name, root first. Every `pre` index is smaller than its own index, so the
    /// walk always ends at the anonymous name.
    pub fn name_segments(&self, name: NameIdx) -> Vec<NameSegment> {
        let mut segments = Vec::new();
        let mut current = name;
        loop {
            match &self.names[current.index()] {
                NameNode::Anonymous => break,
                NameNode::Str { pre, part } => {
                    segments.push(NameSegment::Str(part.clone()));
                    current = *pre;
                }
                NameNode::Num { pre, part } => {
                    segments.push(NameSegment::Num(*part));
                    current = *pre;
                }
            }
        }
        segments.reverse();
        segments
    }

    /// The unique index of a structured name (root first), if this export records it. The empty
    /// name is index 0.
    pub fn find_name(&self, segments: &[NameSegment]) -> Option<NameIdx> {
        let mut current = NameIdx(0);
        for segment in segments {
            current = *self.name_keys.get(&(current, segment.clone()))?;
        }
        Some(current)
    }

    /// Dotted rendering for diagnostics and tests only; never an identity.
    pub fn render_name(&self, name: NameIdx) -> String {
        self.name_segments(name)
            .iter()
            .map(|segment| match segment {
                NameSegment::Str(s) => s.clone(),
                NameSegment::Num(n) => n.to_string(),
            })
            .collect::<Vec<_>>()
            .join(".")
    }

    pub fn census(&self) -> Census {
        let mut census = Census {
            lines: 1 + self.order.len(),
            name_records: self.names.len() - 1,
            level_records: self.levels.len() - 1,
            expr_records: self.exprs.len(),
            ..Census::default()
        };
        for expr in &self.exprs {
            let kind = match expr {
                ExprNode::BVar(_) => "bvar",
                ExprNode::Sort(_) => "sort",
                ExprNode::Const { .. } => "const",
                ExprNode::App { .. } => "app",
                ExprNode::Lam { .. } => "lam",
                ExprNode::ForallE { .. } => "forallE",
                ExprNode::LetE { .. } => "letE",
                ExprNode::Proj { .. } => "proj",
                ExprNode::NatVal(_) => "natVal",
                ExprNode::StrVal(_) => "strVal",
                ExprNode::MData { .. } => "mdata",
            };
            *census.expr_kinds.entry(kind).or_default() += 1;
        }
        for decl in &self.decls {
            census.declarations += decl.declared_names().len();
            match decl {
                DeclRecord::Axiom(_) => census.axioms += 1,
                DeclRecord::Def(_) => census.defs += 1,
                DeclRecord::Thm(_) => census.thms += 1,
                DeclRecord::Opaque(_) => census.opaques += 1,
                DeclRecord::Quot(_) => census.quots += 1,
                DeclRecord::Inductive(r) => {
                    census.inductive_blocks += 1;
                    census.inductive_types += r.types.len();
                    census.constructors += r.ctors.len();
                    census.recursors += r.recs.len();
                }
            }
        }
        census
    }

    /// Constants referenced by some expression but declared by no record of this export. A closed
    /// export (every dependency exported) has none.
    pub fn unresolved_constants(&self) -> BTreeSet<NameIdx> {
        let declared: HashSet<NameIdx> = self
            .decls
            .iter()
            .flat_map(DeclRecord::declared_names)
            .collect();
        self.exprs
            .iter()
            .filter_map(|expr| match expr {
                ExprNode::Const { name, .. } if !declared.contains(name) => Some(*name),
                _ => None,
            })
            .collect()
    }
}

include!("ndjson_refs.rs");
