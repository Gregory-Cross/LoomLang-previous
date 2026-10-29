//! G3 R1 E-content part 1 controls: the metered entrance against G2's decoder, the complete census,
//! independently enumerated exact/one-short pairs at named operations, and calibration replays.

use master_graph_types::composition::{Account, CounterId, EVENT_REGISTRY_ID, Event, Limits};

use super::census::{
    self, Category, Disposition, Fact, Gap, Observation, POPULATIONS, Population, RowKey,
};
use super::profile::EXPECTED;
use super::source::{
    self, Binder, CheckedSource, DeclRec, ExprRec, Hints, LevelRec, NameRec, Span,
};
use super::{G3Error, G3Limits, InputFault, Table};
use crate::json::JsonErrorKind;
use crate::ndjson::{
    self, BinderInfo, DeclRecord, DecodeErrorKind, DefSafety, ExportFile, ExprNode, LevelNode,
    NameNode, QuotKind, ReducibilityHints,
};

/// The exact authentic capture (design CENSUS.md: 658,119 bytes, SHA-256 a1dc829d…3ceec).
const CAPTURE: &[u8] = include_bytes!("../../tests/fixtures/monoid_a.ndjson");

fn ample() -> Limits {
    Limits {
        work: u64::MAX / 4,
        read: u64::MAX / 4,
        compare: u64::MAX / 4,
        output: u64::MAX / 4,
        hashed: u64::MAX / 4,
        allowance: u64::MAX / 4,
        live: u64::MAX / 4,
        candidates: 0,
        max_depth: u32::MAX,
        max_term_nodes: u32::MAX,
        max_proof_nodes: u32::MAX,
        max_search_states: u32::MAX,
        max_counter_carrier: u32::MAX,
        max_counter_candidates: u32::MAX,
    }
}

fn wide() -> G3Limits {
    let all = u64::MAX / 4;
    G3Limits {
        input_bytes: all,
        line_bytes: all,
        json_nesting: all,
        table_entries: all,
        declarations: all,
        group_edges: all,
        expression_depth: all,
        delta_depth: all,
        telescope_fields: all,
        substitution_entries: all,
        receiver_path: all,
        generated_nodes: all,
        generated_depth: all,
        reduction_steps: all,
        memo_entries: all,
        memo_key_bytes: all,
        memo_result_bytes: all,
        dependency_edges: all,
        receipt_rows: all,
        receipt_bytes: all,
    }
}

fn open(limits: Limits) -> Account {
    Account::open(limits).expect("open")
}

fn with<T>(mut value: T, change: impl FnOnce(&mut T)) -> T {
    change(&mut value);
    value
}

fn g2() -> ExportFile {
    ndjson::decode(CAPTURE).expect("G2 decode")
}

fn ids(items: &[u32]) -> Vec<u32> {
    items.to_vec()
}

fn g2_ids<T: Copy>(items: &[T], index: impl Fn(T) -> u32) -> Vec<u32> {
    items.iter().map(|&item| index(item)).collect()
}

fn same_binder(ours: Binder, theirs: BinderInfo) -> bool {
    matches!(
        (ours, theirs),
        (Binder::Default, BinderInfo::Default)
            | (Binder::Implicit, BinderInfo::Implicit)
            | (Binder::StrictImplicit, BinderInfo::StrictImplicit)
            | (Binder::InstImplicit, BinderInfo::InstImplicit)
    )
}

fn same_expr(source: &CheckedSource<'_>, ours: ExprRec, theirs: &ExprNode) -> bool {
    match (ours, theirs) {
        (ExprRec::BVar(a), ExprNode::BVar(b)) => a == *b,
        (ExprRec::Sort(a), ExprNode::Sort(b)) => a == b.0,
        (ExprRec::Const { name, levels }, ExprNode::Const { name: n, levels: l }) => {
            name == n.0 && ids(source.children(levels)) == g2_ids(l, |x| x.0)
        }
        (
            ExprRec::App { function, argument },
            ExprNode::App {
                function: f,
                argument: a,
            },
        ) => function == f.0 && argument == a.0,
        (
            ExprRec::Lam {
                name,
                binder_type,
                body,
                info,
            },
            ExprNode::Lam {
                name: n,
                binder_type: t,
                body: b,
                info: i,
            },
        )
        | (
            ExprRec::Pi {
                name,
                binder_type,
                body,
                info,
            },
            ExprNode::ForallE {
                name: n,
                binder_type: t,
                body: b,
                info: i,
            },
        ) => name == n.0 && binder_type == t.0 && body == b.0 && same_binder(info, *i),
        (
            ExprRec::Let {
                name,
                binder_type,
                value,
                body,
                nondep,
            },
            ExprNode::LetE {
                name: n,
                binder_type: t,
                value: v,
                body: b,
                nondep: d,
            },
        ) => name == n.0 && binder_type == t.0 && value == v.0 && body == b.0 && nondep == *d,
        (
            ExprRec::Proj {
                type_name,
                field,
                structure,
            },
            ExprNode::Proj {
                type_name: n,
                field: f,
                structure: s,
            },
        ) => type_name == n.0 && field == *f && structure == s.0,
        (ExprRec::NatVal(text), ExprNode::NatVal(digits)) => source.text(text) == digits.as_bytes(),
        (ExprRec::StrVal(text), ExprNode::StrVal(value)) => source.text(text) == value.as_bytes(),
        _ => false,
    }
}

fn g2_names(items: &[ndjson::NameIdx]) -> Vec<u32> {
    g2_ids(items, |x| x.0)
}

fn same_decl(source: &CheckedSource<'_>, ours: DeclRec, theirs: &DeclRecord) -> bool {
    let names = |span: Span| ids(source.children(span));
    match (ours, theirs) {
        (
            DeclRec::Axiom {
                name,
                level_params,
                ty,
                is_unsafe,
            },
            DeclRecord::Axiom(r),
        ) => {
            name == r.name.0
                && names(level_params) == g2_names(&r.level_params)
                && ty == r.ty.0
                && is_unsafe == r.is_unsafe
        }
        (
            DeclRec::Def {
                name,
                level_params,
                ty,
                value,
                hints,
                safety,
                all,
            },
            DeclRecord::Def(r),
        ) => {
            name == r.name.0
                && names(level_params) == g2_names(&r.level_params)
                && ty == r.ty.0
                && value == r.value.0
                && match (hints, r.hints) {
                    (Hints::Opaque, ReducibilityHints::Opaque) => true,
                    (Hints::Abbrev, ReducibilityHints::Abbrev) => true,
                    (Hints::Regular(a), ReducibilityHints::Regular(b)) => a == b,
                    _ => false,
                }
                && matches!(
                    (safety, r.safety),
                    (source::Safety::Safe, DefSafety::Safe)
                        | (source::Safety::Unsafe, DefSafety::Unsafe)
                        | (source::Safety::Partial, DefSafety::Partial)
                )
                && names(all) == g2_names(&r.all)
        }
        (
            DeclRec::Thm {
                name,
                level_params,
                ty,
                value,
                all,
            },
            DeclRecord::Thm(r),
        ) => {
            name == r.name.0
                && names(level_params) == g2_names(&r.level_params)
                && ty == r.ty.0
                && value == r.value.0
                && names(all) == g2_names(&r.all)
        }
        (
            DeclRec::Opaque {
                name,
                level_params,
                ty,
                value,
                is_unsafe,
                all,
            },
            DeclRecord::Opaque(r),
        ) => {
            name == r.name.0
                && names(level_params) == g2_names(&r.level_params)
                && ty == r.ty.0
                && value == r.value.0
                && is_unsafe == r.is_unsafe
                && names(all) == g2_names(&r.all)
        }
        (
            DeclRec::Quot {
                name,
                level_params,
                ty,
                kind,
            },
            DeclRecord::Quot(r),
        ) => {
            name == r.name.0
                && names(level_params) == g2_names(&r.level_params)
                && ty == r.ty.0
                && matches!(
                    (kind, r.kind),
                    (source::QuotKind::Type, QuotKind::Type)
                        | (source::QuotKind::Ctor, QuotKind::Ctor)
                        | (source::QuotKind::Lift, QuotKind::Lift)
                        | (source::QuotKind::Ind, QuotKind::Ind)
                )
        }
        (DeclRec::Inductive { types, ctors, recs }, DeclRecord::Inductive(block)) => {
            let types = &source.types()[types.start as usize..(types.start + types.len) as usize];
            let ctors = &source.ctors()[ctors.start as usize..(ctors.start + ctors.len) as usize];
            let recs = &source.recs()[recs.start as usize..(recs.start + recs.len) as usize];
            types.len() == block.types.len()
                && ctors.len() == block.ctors.len()
                && recs.len() == block.recs.len()
                && types.iter().zip(&block.types).all(|(t, g)| {
                    t.name == g.name.0
                        && names(t.level_params) == g2_names(&g.level_params)
                        && t.ty == g.ty.0
                        && t.num_params == g.num_params
                        && t.num_indices == g.num_indices
                        && names(t.all) == g2_names(&g.all)
                        && names(t.ctors) == g2_names(&g.ctors)
                        && t.num_nested == g.num_nested
                        && t.is_rec == g.is_rec
                        && t.is_unsafe == g.is_unsafe
                        && t.is_reflexive == g.is_reflexive
                })
                && ctors.iter().zip(&block.ctors).all(|(c, g)| {
                    c.name == g.name.0
                        && names(c.level_params) == g2_names(&g.level_params)
                        && c.ty == g.ty.0
                        && c.induct == g.induct.0
                        && c.cidx == g.cidx
                        && c.num_params == g.num_params
                        && c.num_fields == g.num_fields
                        && c.is_unsafe == g.is_unsafe
                })
                && recs.iter().zip(&block.recs).all(|(r, g)| {
                    let rules = &source.rules()
                        [r.rules.start as usize..(r.rules.start + r.rules.len) as usize];
                    r.name == g.name.0
                        && names(r.level_params) == g2_names(&g.level_params)
                        && r.ty == g.ty.0
                        && names(r.all) == g2_names(&g.all)
                        && r.num_params == g.num_params
                        && r.num_indices == g.num_indices
                        && r.num_motives == g.num_motives
                        && r.num_minors == g.num_minors
                        && r.k == g.k
                        && r.is_unsafe == g.is_unsafe
                        && rules.len() == g.rules.len()
                        && rules.iter().zip(&g.rules).all(|(a, b)| {
                            a.ctor == b.ctor.0 && a.nfields == b.nfields && a.rhs == b.rhs.0
                        })
                })
        }
        _ => false,
    }
}

// G3 entrance: the metered decode equals G2's decode of the same capture, table by table.
#[test]
fn g3_entrance_decodes_the_capture_exactly_as_g2() {
    let export = g2();
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let meta = source.meta();
    assert_eq!(
        source.text(meta.exporter_name),
        export.meta.exporter_name.as_bytes()
    );
    assert_eq!(
        source.text(meta.exporter_version),
        export.meta.exporter_version.as_bytes()
    );
    assert_eq!(
        source.text(meta.format_version),
        export.meta.format_version.as_bytes()
    );
    assert_eq!(
        source.text(meta.lean_version),
        export.meta.lean_version.as_bytes()
    );
    assert_eq!(
        source.text(meta.lean_githash),
        export.meta.lean_githash.as_bytes()
    );
    assert_eq!(source.lines(), export.order.len() as u64 + 1);
    assert_eq!(source.names().len(), export.names.len());
    for (ours, theirs) in source.names().iter().zip(&export.names) {
        let same = match (*ours, theirs) {
            (NameRec::Anonymous, NameNode::Anonymous) => true,
            (NameRec::Str { pre, text }, NameNode::Str { pre: p, part }) => {
                pre == p.0 && source.text(text) == part.as_bytes()
            }
            (NameRec::Num { pre, value }, NameNode::Num { pre: p, part }) => {
                pre == p.0 && value == *part
            }
            _ => false,
        };
        assert!(same, "{ours:?} / {theirs:?}");
    }
    assert_eq!(source.levels().len(), export.levels.len());
    for (ours, theirs) in source.levels().iter().zip(&export.levels) {
        let same = match (*ours, theirs) {
            (LevelRec::Zero, LevelNode::Zero) => true,
            (LevelRec::Succ(a), LevelNode::Succ(b)) => a == b.0,
            (LevelRec::Max(a, b), LevelNode::Max(c, d)) => a == c.0 && b == d.0,
            (LevelRec::IMax(a, b), LevelNode::IMax(c, d)) => a == c.0 && b == d.0,
            (LevelRec::Param(a), LevelNode::Param(b)) => a == b.0,
            _ => false,
        };
        assert!(same, "{ours:?} / {theirs:?}");
    }
    assert_eq!(source.exprs().len(), export.exprs.len());
    for (at, (ours, theirs)) in source.exprs().iter().zip(&export.exprs).enumerate() {
        assert!(same_expr(&source, *ours, theirs), "expression {at}");
    }
    assert_eq!(source.decls().len(), export.decls.len());
    let mut declared = Vec::new();
    for (at, (ours, theirs)) in source.decls().iter().zip(&export.decls).enumerate() {
        assert!(same_decl(&source, *ours, theirs), "declaration record {at}");
        declared.extend(theirs.declared_names().into_iter().map(|n| n.0));
    }
    declared.sort_unstable();
    assert_eq!(source.declared(), declared.as_slice());
    assert_eq!(
        (
            source.lines(),
            source.names().len(),
            source.levels().len(),
            source.exprs().len(),
            source.declared().len()
        ),
        (11_756, 1_920, 25, 9_484, 444)
    );
    assert_eq!(source.anchor().length, 658_119);
    assert_eq!(
        export.encode().as_slice(),
        CAPTURE,
        "G2 decode then encode is lossless on the full capture"
    );
    let baseline = 27;
    assert_eq!(account.live(), baseline + source.footprint());
    source.release(&mut account);
    assert_eq!(account.live(), baseline);
}

fn g3_fault(input: &[u8]) -> (u64, InputFault) {
    let mut account = open(ample());
    match source::admit(input, &wide(), &mut account) {
        Err(G3Error::Input { line, fault }) => (line, fault),
        other => panic!("expected an input fault, got {other:?}"),
    }
}

fn g2_fault(input: &[u8]) -> (u64, DecodeErrorKind) {
    let error = ndjson::decode(input).expect_err("G2 refuses");
    (error.line as u64, error.kind)
}

fn edit_line(line: usize, from: &str, to: &str) -> Vec<u8> {
    let text = std::str::from_utf8(CAPTURE).expect("UTF-8");
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    assert!(lines[line - 1].contains(from), "line {line} has {from}");
    lines[line - 1] = lines[line - 1].replacen(from, to, 1);
    lines.concat().into_bytes()
}

fn without_line(line: usize) -> Vec<u8> {
    let text = std::str::from_utf8(CAPTURE).expect("UTF-8");
    let mut lines: Vec<&str> = text.split_inclusive('\n').collect();
    lines.remove(line - 1);
    lines.concat().into_bytes()
}

fn same_table(ours: Table, theirs: ndjson::Table) -> bool {
    matches!(
        (ours, theirs),
        (Table::Name, ndjson::Table::Name)
            | (Table::Level, ndjson::Table::Level)
            | (Table::Expr, ndjson::Table::Expr)
    )
}

// G3 entrance: refusals keep G2's line and kind for each structural fault class.
#[test]
fn g3_entrance_refuses_like_g2() {
    let mut cases: Vec<Vec<u8>> = vec![
        CAPTURE[..CAPTURE.len() - 1].to_vec(),
        edit_line(5, "{", "{\r"),
        edit_line(2, "\"in\":1", "\"in\":2"),
        edit_line(3, "\"pre\":0", "\"pre\":9999"),
        edit_line(3, "\"str\":\"u\"", "\"str\":\"Mul\""),
        without_line(1),
        edit_line(
            1,
            "\"format\":{\"version\":\"3.1.0\"}",
            "\"format\":{\"version\":\"3.2.0\"}",
        ),
        edit_line(
            101,
            "\"safety\":\"safe\"",
            "\"safety\":\"safe\",\"extra\":1",
        ),
    ];
    let last = std::str::from_utf8(CAPTURE)
        .expect("UTF-8")
        .lines()
        .next_back()
        .expect("line");
    let mut repeated = CAPTURE.to_vec();
    repeated.extend_from_slice(last.as_bytes());
    repeated.push(b'\n');
    cases.push(repeated);
    cases.push(tiny(&["{\"ie\":0,\"bvar\":0,\"bvar\":0}"]));
    for (case, input) in cases.iter().enumerate() {
        let (line, fault) = g3_fault(input);
        let (g2_line, kind) = g2_fault(input);
        assert_eq!(line, g2_line, "case {case}");
        let same = match (fault, &kind) {
            (InputFault::MissingFinalNewline, DecodeErrorKind::MissingFinalNewline) => true,
            (InputFault::CarriageReturn, DecodeErrorKind::CarriageReturn) => true,
            (
                InputFault::NonConsecutiveIndex {
                    table,
                    expected,
                    found,
                },
                DecodeErrorKind::NonConsecutiveIndex {
                    table: t,
                    expected: e,
                    found: f,
                },
            ) => same_table(table, *t) && expected == *e && found == *f,
            (
                InputFault::DanglingReference { table, index },
                DecodeErrorKind::DanglingReference { table: t, index: i },
            ) => same_table(table, *t) && index == *i,
            (InputFault::DuplicateName { first }, DecodeErrorKind::DuplicateName { first: f }) => {
                first == f.0
            }
            (InputFault::MissingMeta, DecodeErrorKind::MissingMeta) => true,
            (InputFault::DuplicateKey, DecodeErrorKind::Json(JsonErrorKind::DuplicateKey)) => true,
            (InputFault::UnexpectedKeys, DecodeErrorKind::UnexpectedKeys { .. }) => true,
            (
                InputFault::UnsupportedFormatVersion,
                DecodeErrorKind::UnsupportedFormatVersion(_),
            ) => true,
            (
                InputFault::DuplicateDeclaration { name },
                DecodeErrorKind::DuplicateDeclaration(n),
            ) => name == n.0,
            _ => false,
        };
        assert!(same, "case {case}: {fault:?} / {kind:?}");
    }
    assert_eq!(cases.len(), 10);
}

/// The spend of admitting the capture, and of admitting it and deriving its census, on ample limits.
fn measure(census_too: bool) -> Account {
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    if census_too {
        let census = census::derive(&source, &wide(), &mut account).expect("census");
        census.release(&mut account);
    }
    source.release(&mut account);
    account
}

/// Admits the capture, derives its census when asked, releases everything and checks that only the
/// account's own 27-byte record stays live, whatever the outcome.
fn run(limits: Limits, bounds: G3Limits, census_too: bool) -> Result<(), G3Error> {
    let mut account = open(limits);
    let result = match source::admit(CAPTURE, &bounds, &mut account) {
        Ok(source) => {
            let derived = if census_too {
                census::derive(&source, &bounds, &mut account)
                    .map(|census| census.release(&mut account))
            } else {
                Ok(())
            };
            source.release(&mut account);
            derived
        }
        Err(error) => Err(error),
    };
    assert_eq!(account.live(), 27, "every region is released");
    result
}

fn refused_counter(result: Result<(), G3Error>) -> u8 {
    match result {
        Err(G3Error::Resource(refusal)) => refusal.counter(),
        other => panic!("expected a resource refusal, got {other:?}"),
    }
}

// Calibration only (C144-2, B112-3): a deterministic replay of the measured W, R, C, O, H, A and L
// peak. It cannot detect a missing charge; the independent pairs are the tiny controls below.
#[test]
fn g3_part1_counters_fit_exactly_and_refuse_one_short() {
    for census_too in [false, true] {
        let spent = measure(census_too);
        let counters = [
            CounterId::Work,
            CounterId::Read,
            CounterId::Compare,
            CounterId::Output,
            CounterId::Hashed,
            CounterId::Allowance,
            CounterId::Live,
        ];
        for counter in counters {
            let exact = if counter == CounterId::Live {
                spent.live_peak()
            } else {
                spent.spent(counter)
            };
            assert!(exact > 0, "{counter:?} is priced");
            let set = |limits: &mut Limits, value: u64| match counter {
                CounterId::Work => limits.work = value,
                CounterId::Read => limits.read = value,
                CounterId::Compare => limits.compare = value,
                CounterId::Output => limits.output = value,
                CounterId::Hashed => limits.hashed = value,
                CounterId::Allowance => limits.allowance = value,
                _ => limits.live = value,
            };
            run(with(ample(), |l| set(l, exact)), wide(), census_too)
                .unwrap_or_else(|error| panic!("{counter:?} exact: {error:?}"));
            let short = run(with(ample(), |l| set(l, exact - 1)), wide(), census_too);
            assert_eq!(
                refused_counter(short),
                counter.code(),
                "{counter:?} one short"
            );
        }
    }
}

fn external(result: Result<(), G3Error>) -> (u8, u64, u64, u64, Event) {
    match result {
        Err(G3Error::Resource(refusal)) => (
            refusal.counter(),
            refusal.accepted(),
            refusal.denied(),
            refusal.ceiling(),
            refusal.event(&EVENT_REGISTRY_ID).expect("registered"),
        ),
        other => panic!("expected an external-bound refusal, got {other:?}"),
    }
}

// R14 external bounds: every bound the entrance and census check fits at its independently
// enumerated value (Codex B INDEPENDENT_OPERANDS, Codex C's raw-source check) and refuses one short
// with its own code, accepted 0, the reached value, the ceiling and the G3 event that checked it.
#[test]
fn g3_part1_external_bounds_fit_exactly_and_refuse_one_short() {
    use master_graph_types::composition::ExternalBound as B;
    let export = g2();
    assert_eq!(
        export.decls.len(),
        328,
        "declaration records, not named constants"
    );
    let longest = 1_378;
    {
        let mut account = open(ample());
        let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
        let census = census::derive(&source, &wide(), &mut account).expect("census");
        assert_eq!(census.edges(), (537, 1_135));
        assert_eq!(census.rows().len(), 6_801);
        census.release(&mut account);
        source.release(&mut account);
    }
    let cases: [(B, u64, fn(&mut G3Limits, u64), Event); 8] = [
        (
            B::InputBytes,
            658_119,
            |l, v| l.input_bytes = v,
            Event::G3InputShape,
        ),
        (
            B::LineBytes,
            longest,
            |l, v| l.line_bytes = v,
            Event::G3InputShape,
        ),
        (
            B::JsonNesting,
            6,
            |l, v| l.json_nesting = v,
            Event::G3InputShape,
        ),
        (
            B::TableEntries,
            9_484,
            |l, v| l.table_entries = v,
            Event::G3InputShape,
        ),
        (
            B::Declarations,
            328,
            |l, v| l.declarations = v,
            Event::G3InputShape,
        ),
        (
            B::DependencyEdges,
            537,
            |l, v| l.dependency_edges = v,
            Event::G3CensusResolve,
        ),
        (
            B::GroupEdges,
            1_135,
            |l, v| l.group_edges = v,
            Event::G3CensusResolve,
        ),
        (
            B::ReceiptRows,
            6_801,
            |l, v| l.receipt_rows = v,
            Event::G3CensusRow,
        ),
    ];
    for (bound, exact, set, event) in cases {
        assert!(exact > 0);
        run(ample(), with(wide(), |l| set(l, exact)), true)
            .unwrap_or_else(|error| panic!("{bound:?} exact: {error:?}"));
        let short = run(ample(), with(wide(), |l| set(l, exact - 1)), true);
        assert_eq!(
            external(short),
            (bound.code(), 0, exact, exact - 1, event),
            "{bound:?}"
        );
    }
}

fn derived() -> (Account, census::Census) {
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    source.release(&mut account);
    (account, census)
}

fn key(category: Category, name: u32) -> RowKey {
    RowKey::Declaration { category, name }
}

fn field(owner: u32, index: u32) -> RowKey {
    RowKey::Field { owner, index }
}

// G03: the complete census has the profile's populations, its 54 selected rows in profile order
// with the design's name indices, and the fifteen plumbing dependencies.
#[test]
fn g03_census_populations_and_selected_rows() {
    let (mut account, census) = derived();
    let rows = census.rows();
    let mut found = [0_u64; POPULATIONS];
    for row in rows {
        let population = match row.key {
            RowKey::Declaration { category, .. } => match category {
                Category::Class => Population::Class,
                Category::Projection => Population::Projection,
                Category::Helper => Population::Helper,
                Category::Constructor => Population::Constructor,
                Category::Recursor => Population::Recursor,
                Category::Dependency => Population::Dependency,
                Category::ArchiveSurplus => Population::ArchiveSurplus,
            },
            RowKey::Field { .. } => Population::Field,
            _ => Population::Metadata,
        };
        found[population.index()] += 1;
        if let RowKey::Role { .. } = row.key {
            let outcome = match row.observation {
                Observation::Present(Fact::OutParam) => Population::RoleOutParam,
                Observation::Present(Fact::SemiOutParam) => Population::RoleSemiOutParam,
                _ => Population::RoleAbsent,
            };
            found[outcome.index()] += 1;
        }
    }
    found[Population::Reached.index()] = found[..Population::ArchiveSurplus.index()]
        .iter()
        .sum::<u64>()
        - found[Population::Field.index()];
    found[Population::Total.index()] = rows.len() as u64;
    assert_eq!(found, EXPECTED);
    assert_eq!(
        (
            found[0..6].to_vec(),
            found[6],
            found[7],
            found[8],
            rows.len()
        ),
        (vec![6, 17, 17, 2, 6, 6], 379, 28, 6_340, 6_801)
    );
    use super::census::Category::{Class, Constructor, Helper, Projection, Recursor};
    let mut selected = vec![
        key(Class, 1),
        field(1, 0),
        key(Projection, 31),
        key(Constructor, 4),
        key(Recursor, 11),
        key(Class, 52),
        field(52, 0),
        key(Projection, 77),
        key(Constructor, 53),
        key(Recursor, 55),
        key(Class, 96),
        field(96, 0),
        key(Projection, 1_738),
        key(Constructor, 97),
        key(Recursor, 99),
        key(Class, 42),
        field(42, 0),
        key(Projection, 50),
        field(42, 1),
        key(Projection, 51),
        key(Constructor, 45),
        key(Recursor, 49),
        key(Class, 85),
    ];
    for (index, projection) in [93, 92, 94, 95].into_iter().enumerate() {
        selected.push(field(85, index as u32));
        selected.push(key(Projection, projection));
    }
    selected.extend([key(Constructor, 86), key(Recursor, 91), key(Class, 1_755)]);
    for (index, projection) in [1_913, 1_914, 1_915, 1_917, 1_918, 1_912, 1_756, 1_905]
        .into_iter()
        .enumerate()
    {
        selected.push(field(1_755, index as u32));
        selected.push(key(Projection, projection));
    }
    selected.extend([
        key(Constructor, 1_907),
        key(Recursor, 1_911),
        key(Helper, 1_916),
        key(Helper, 1_919),
    ]);
    let keys: Vec<RowKey> = rows[..54].iter().map(|row| row.key).collect();
    assert_eq!(keys, selected);
    let retained: Vec<RowKey> = rows[..54]
        .iter()
        .filter(|row| row.disposition == Disposition::RetainedUnsupported)
        .map(|row| row.key)
        .collect();
    assert_eq!(
        retained,
        vec![
            key(Class, 96),
            field(96, 0),
            key(Projection, 1_738),
            field(1_755, 5),
            key(Projection, 1_912),
            field(1_755, 6),
            key(Projection, 1_756),
            field(1_755, 7),
            key(Projection, 1_905),
        ]
    );
    let plumbing = rows
        .iter()
        .filter(|row| {
            matches!(
                row.key,
                RowKey::Declaration {
                    category: Category::Dependency,
                    ..
                }
            ) && row.disposition == Disposition::RepresentationOnlyForThisView
        })
        .count();
    assert_eq!(plumbing, 15);
    assert!(
        rows.iter()
            .all(|row| row.disposition != Disposition::Rejected)
    );
    census.release(&mut account);
    assert_eq!(account.live(), 27);
}

// G10: a referenced constant whose name entry is kept but whose declaration record is removed
// refuses the census with that name; nothing is reported as a smaller closure.
#[test]
fn g10_missing_declaration_dependency_refuses() {
    let input = without_line(219);
    assert!(
        std::str::from_utf8(&CAPTURE[..])
            .expect("UTF-8")
            .lines()
            .nth(218)
            .expect("line 219")
            .contains("\"def\""),
        "line 219 is the instHMul declaration"
    );
    let mut account = open(ample());
    let source = source::admit(&input, &wide(), &mut account).expect("admit");
    let name = source
        .find_path(&mut account, &[b"instHMul"])
        .expect("lookup")
        .expect("the name entry stays");
    assert_eq!(
        census::derive(&source, &wide(), &mut account).map(|census| census.rows().len()),
        Err(G3Error::MissingDeclarationDependency { name })
    );
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

fn role_at(census: &census::Census, expression: u32) -> usize {
    census
        .rows()
        .iter()
        .position(|row| matches!(row.key, RowKey::Role { expression: e, .. } if e == expression))
        .expect("role row")
}

// G17: the absent and present role witnesses, and a changed outcome or deleted row is caught by the
// census comparison and the population check rather than accepted as a smaller census.
#[test]
fn g17_role_witnesses_and_census_mutations() {
    let (mut account, expected) = derived();
    let absent = expected.rows()[role_at(&expected, 1)];
    assert_eq!(
        (absent.key, absent.disposition, absent.observation),
        (
            RowKey::Role {
                expression: 1,
                binder_type: 0,
                marker: None
            },
            Disposition::RetainedUnsupported,
            Observation::Absent(Gap::StructureAndClassInfoNotExported)
        )
    );
    let present_at = role_at(&expected, 79);
    assert_eq!((role_at(&expected, 1), present_at), (3_131, 3_169));
    let present = expected.rows()[present_at];
    assert_eq!(
        (present.key, present.disposition, present.observation),
        (
            RowKey::Role {
                expression: 79,
                binder_type: 77,
                marker: Some((75, 20))
            },
            Disposition::RepresentationOnlyForThisView,
            Observation::Present(Fact::OutParam)
        )
    );
    // Both comparison inputs are derived and held in the owning account, from the same admitted
    // source; each is released when its comparison is done.
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let same = census::derive(&source, &wide(), &mut account).expect("census");
    census::compare(&expected, &same, &mut account).expect("equal");
    same.release(&mut account);
    // A changed role outcome.
    let mut changed = census::derive(&source, &wide(), &mut account).expect("census");
    changed.rows[present_at].observation =
        Observation::Absent(Gap::StructureAndClassInfoNotExported);
    assert_eq!(
        census::compare(&expected, &changed, &mut account),
        Err(G3Error::CensusMismatch {
            row: present_at as u64
        })
    );
    assert_eq!(
        census::check(&changed, &mut account),
        Err(G3Error::CensusPopulationMismatch {
            category: Population::RoleAbsent.index() as u8,
            expected: 3_651,
            found: 3_652
        })
    );
    changed.release(&mut account);
    // Deleting an NPow exclusion, an absent-role row or a present-role row.
    let npow = expected
        .rows()
        .iter()
        .position(|row| row.key == field(96, 0))
        .expect("NPow field");
    for (deleted, category, expected_count) in [
        (npow, Population::Field, 17),
        (role_at(&expected, 1), Population::Metadata, 6_340),
        (present_at, Population::Metadata, 6_340),
    ] {
        let mut shorter = census::derive(&source, &wide(), &mut account).expect("census");
        shorter.rows.remove(deleted);
        assert_eq!(
            census::compare(&expected, &shorter, &mut account),
            Err(G3Error::CensusMismatch {
                row: deleted as u64
            })
        );
        assert_eq!(
            census::check(&shorter, &mut account),
            Err(G3Error::CensusPopulationMismatch {
                category: category.index() as u8,
                expected: expected_count,
                found: expected_count - 1
            })
        );
        shorter.release(&mut account);
    }
    source.release(&mut account);
    expected.release(&mut account);
    assert_eq!(account.live(), 27);
}

// ---- independent pre-effect pairs (C144-1, C144-2, B112-1, B112-3) ------------------------------
//
// Each pair names one operation, an independently enumerated prefix P and demand D on one counter,
// and sets that counter to P + D - 1 (refused at that operation, before it) or to P + D (that
// operation is granted). Prefixes come from the frozen ledger in source.rs, census.rs and the
// package's ACCOUNT_LEDGER.md and from a stand-alone Python enumeration of the inputs (byte lengths,
// copied spans, row positions), never from a run of the implementation. Layout widths are
// size_of::<T>() of the pinned build, used symbolically.

/// The capture's exact header line (172 bytes; its five copied string spans total 77 bytes).
const META: &str = "{\"meta\":{\"exporter\":{\"name\":\"lean4export\",\"version\":\"3.1.0\"},\"format\":{\"version\":\"3.1.0\"},\"lean\":{\"githash\":\"293d5d0c0c3f3dded4688b3ccd6a33939ac5102b\",\"version\":\"4.34.0\"}}}";

/// A tiny export: the header line, then each line, every line ending in a newline.
fn tiny(lines: &[&str]) -> Vec<u8> {
    let mut text = String::from(META);
    text.push('\n');
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text.into_bytes()
}

/// W, R, C, O, H, A spent so far. The entrance and census charge no other counter: candidates,
/// depth, term and proof nodes, search states and the counter-carrier pair are asserted 0.
fn spend(account: &Account) -> [u64; 6] {
    for counter in [
        CounterId::Candidates,
        CounterId::Depth,
        CounterId::TermNodes,
        CounterId::ProofNodes,
        CounterId::SearchStates,
        CounterId::CounterCarrier,
        CounterId::CounterCandidates,
    ] {
        assert_eq!(account.spent(counter), 0, "{counter:?} is not charged here");
    }
    [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
    ]
    .map(|counter| account.spent(counter))
}

/// The complete refusal tuple: counter, accepted, denied, ceiling and the resolved event.
fn tuple(error: G3Error) -> (u8, u64, u64, u64, Event) {
    let G3Error::Resource(refusal) = error else {
        panic!("expected a resource refusal, got {error:?}");
    };
    (
        refusal.counter(),
        refusal.accepted(),
        refusal.denied(),
        refusal.ceiling(),
        refusal.event(&EVENT_REGISTRY_ID).expect("registered"),
    )
}

/// Admits input under limits; returns the refusal (if any), the spend vector and the live bytes
/// after everything was released.
fn admit_with(input: &[u8], limits: Limits) -> (Option<G3Error>, [u64; 6], u64) {
    let mut account = open(limits);
    let refusal = match source::admit(input, &wide(), &mut account) {
        Ok(source) => {
            source.release(&mut account);
            None
        }
        Err(error) => Some(error),
    };
    (refusal, spend(&account), account.live())
}

// The entrance on a 208-byte export (header + one name): custody, anchor hash and the counting
// pass's bulk read each refuse before their effect at P + D - 1, with the complete prefix spend kept
// and every region released; a malformed line is refused for budget before it is inspected.
#[test]
fn entrance_pre_effect_pairs_on_a_tiny_export() {
    let input = tiny(&["{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}"]);
    let original = input.clone();
    let n = input.len() as u64;
    assert_eq!(n, 208);
    let a = 54 + 2 * n;
    // Hashed: P 0, D n at SourceAnchorHash. W: open 2 + shape 1 + custody 2.
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.hashed = n - 1));
    assert_eq!(
        tuple(error.expect("refused")),
        (
            CounterId::Hashed.code(),
            0,
            n,
            n - 1,
            Event::SourceAnchorHash
        )
    );
    assert_eq!((spent, live), ([5, 0, 0, 0, 0, a], 27));
    // Read: P 2n (anchor, scan), D n at the counting pass segment.
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = 3 * n - 1));
    assert_eq!(
        tuple(error.expect("refused")),
        (
            CounterId::Read.code(),
            2 * n,
            n,
            3 * n - 1,
            Event::G3InputToken
        )
    );
    assert_eq!((spent, live), ([n + 7, 2 * n, 0, 0, n, a], 27));
    // Read exactly P + D: the counting pass is granted; the filling pass's segment is next.
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = 3 * n));
    assert_eq!(
        tuple(error.expect("refused")),
        (CounterId::Read.code(), 3 * n, n, 3 * n, Event::G3InputToken)
    );
    assert_eq!((spent[1], spent[4], live), (3 * n, n, 27));
    // Work: P n + 7, D n at the counting pass segment.
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.work = 2 * n + 6));
    assert_eq!(
        tuple(error.expect("refused")),
        (
            CounterId::Work.code(),
            n + 7,
            n,
            2 * n + 6,
            Event::G3InputToken
        )
    );
    assert_eq!((spent, live), ([n + 7, 2 * n, 0, 0, n, a], 27));
    // Allowance and Live at the custody reservation: P 54 / 27, D 2n / n.
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.allowance = 53 + 2 * n));
    assert_eq!(
        tuple(error.expect("refused")),
        (
            CounterId::Allowance.code(),
            54,
            2 * n,
            53 + 2 * n,
            Event::G3InputCustody
        )
    );
    assert_eq!((spent, live), ([3, 0, 0, 0, 0, 54], 27));
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.live = 26 + n));
    assert_eq!(
        tuple(error.expect("refused")),
        (CounterId::Live.code(), 27, n, 26 + n, Event::G3InputCustody)
    );
    assert_eq!((spent, live), ([3, 0, 0, 0, 0, 54], 27));
    // Exact cases: each target is granted and the next consumer of that counter is the denial.
    let names = 2 * std::mem::size_of::<NameRec>() as u64;
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.hashed = n));
    assert_eq!((error, spent[4], live), (None, n, 27));
    // B114-1: each exact case also keeps its retained W/R/C/O/H/A vector. W 2n + 7 is the prefix
    // through the counting segment; the custody cases add the counted header and name recognitions
    // (W 20 + 9, C 179 + 39) and the post-count shape check (W 1).
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.work = 2 * n + 7));
    assert_eq!(spent, [2 * n + 7, 3 * n, 0, 0, n, 54 + 2 * n]);
    assert_eq!(
        (tuple(error.expect("next W consumer")), live),
        (
            (
                CounterId::Work.code(),
                2 * n + 7,
                1,
                2 * n + 7,
                Event::G3InputShape
            ),
            27
        )
    );
    let custody = [2 * n + 37, 3 * n, 218, 0, n, 54 + 2 * n];
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.allowance = 54 + 2 * n));
    assert_eq!(spent, custody);
    assert_eq!(
        (tuple(error.expect("next A consumer")), live),
        (
            (
                CounterId::Allowance.code(),
                54 + 2 * n,
                2 * names,
                54 + 2 * n,
                Event::G3InputTableReserve
            ),
            27
        )
    );
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.live = 27 + n));
    assert_eq!(spent, custody);
    assert_eq!(
        (tuple(error.expect("next L consumer")), live),
        (
            (
                CounterId::Live.code(),
                27 + n,
                names,
                27 + n,
                Event::G3InputTableReserve
            ),
            27
        )
    );
    assert_eq!(input, original, "the input is unchanged");
    // A malformed line (no closing brace): with its pass segment one short the budget refuses first.
    let malformed = tiny(&["{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}"]);
    let m = malformed.len() as u64;
    let (error, _, live) = admit_with(&malformed, with(ample(), |l| l.read = 3 * m - 1));
    assert_eq!(
        (tuple(error.expect("refused")), live),
        (
            (
                CounterId::Read.code(),
                2 * m,
                m,
                3 * m - 1,
                Event::G3InputToken
            ),
            27
        )
    );
    let (error, _, _) = admit_with(&malformed, ample());
    assert!(matches!(
        error,
        Some(G3Error::Input {
            line: 2,
            fault: InputFault::Json { .. }
        })
    ));
}

// B113-1: each text copy reads its raw content once (`G3InputTextCopy`: W 1, R raw content,
// O decoded), enumerated from the grammar (header recognitions W 1 / C both lengths per candidate
// tried, one shape check per object; INDEPENDENT_OPERANDS_R1 header W 15 / C 179 / 5 objects).
// Header only (n = 173): before the fill pass's githash copy, W = open 2 + shape 1 + custody 2 +
// anchor 1 + scan n + shape 1 + count pass (n + 20) + shape 1 + 13 reserves (26) + fill segment n +
// two counted rows 2 + header prefix 21 = 3n + 77; R = 4n + 11 + 5 + 5; C = 179 + 151; O = N + U +
// 21; A = 54 + 2n + 2(N + U + 67). Its demand is W 1, R 40, O 40. A mixed name (plain a, a
// surrogate pair, a simple escape, plain b: 16 raw bytes, 7 decoded) is charged its raw content
// (an upper bound: the decoder loads 14 of the 16 bytes) after R 4n + 67, with O 7.
#[test]
fn text_copy_pairs_on_plain_and_escaped_strings() {
    let input = tiny(&[]);
    let original = input.clone();
    let n = input.len() as u64;
    assert_eq!(n, 173);
    let name = std::mem::size_of::<NameRec>() as u64;
    let level = std::mem::size_of::<LevelRec>() as u64;
    let a = 54 + 2 * n + 2 * (name + level + 67);
    let p = 4 * n + 21;
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = p + 39));
    assert_eq!(
        (tuple(error.expect("one short")), live),
        (
            (
                CounterId::Read.code(),
                p,
                40,
                p + 39,
                Event::G3InputTextCopy
            ),
            27
        )
    );
    assert_eq!(spent, [3 * n + 77, p, 330, name + level + 21, n, a]);
    // Exact: the githash copy is granted; the lean version's recognition (W 2, C 28) and its copy
    // (D 6) are next.
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = p + 40));
    assert_eq!(
        (tuple(error.expect("next R consumer")), live),
        (
            (
                CounterId::Read.code(),
                p + 40,
                6,
                p + 40,
                Event::G3InputTextCopy
            ),
            27
        )
    );
    assert_eq!(spent, [3 * n + 80, p + 40, 358, name + level + 61, n, a]);
    assert_eq!(input, original, "the input is unchanged");
    let escaped = tiny(&["{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\\ud83d\\ude00\\nb\"}}"]);
    let n = escaped.len() as u64;
    let p = 4 * n + 67;
    let a = 54 + 2 * n + 2 * (2 * name + level + 78);
    let (error, spent, live) = admit_with(&escaped, with(ample(), |l| l.read = p + 15));
    assert_eq!(
        (tuple(error.expect("one short")), live),
        (
            (
                CounterId::Read.code(),
                p,
                16,
                p + 15,
                Event::G3InputTextCopy
            ),
            27
        )
    );
    assert_eq!(spent, [3 * n + 99, p, 436, name + level + 67, n, a]);
    let mut account = open(with(ample(), |l| l.read = p + 16));
    let source = source::admit(&escaped, &wide(), &mut account).expect("exact");
    let NameRec::Str { text, .. } = source.names()[1] else {
        panic!("a string name");
    };
    assert_eq!(
        source.text(text),
        &[b'a', 0xF0, 0x9F, 0x98, 0x80, b'\n', b'b'][..]
    );
    let spent = spend(&account);
    assert_eq!(
        (spent[1], spent[3] - (name + level + 67)),
        (p + 16, 7 + name + 4)
    );
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// The name-index lookup on a 243-byte export (header + names a, b): inserting b probes the stored
// a once. P = 4n (anchor, scan, two pass segments) + 67 (the header's copied content bytes,
// 11 + 5 + 5 + 40 + 6) + 1 + 1 (the two names' content) = 1,041; the probe reads the index entry
// and record (D = 4 + size_of::<NameRec>()), then the comparison reads the stored text (D = 1).
// The other coordinates of the prefix are Codex B's independent enumeration (B113,
// INDEPENDENT_OPERANDS_R1): W 850, C 514, O 2N + U + 73, H n, A 54 + 2n + 2(3N + U + 77).
#[test]
fn name_lookup_pre_effect_pairs_on_a_tiny_export() {
    let input = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"b\"}}",
    ]);
    let n = input.len() as u64;
    assert_eq!(n, 243);
    let p = 4 * n + 67 + 1 + 1;
    assert_eq!(p, 1_041);
    let d = source::PROBE_READ;
    let name = std::mem::size_of::<NameRec>() as u64;
    let level = std::mem::size_of::<LevelRec>() as u64;
    assert_eq!(d, 4 + name);
    let o = 2 * name + level + 73;
    let a = 54 + 2 * n + 2 * (3 * name + level + 77);
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = p + d - 1));
    assert_eq!(spent, [850, p, 514, o, n, a], "the prefix is kept");
    assert_eq!(
        (tuple(error.expect("refused")), live),
        (
            (
                CounterId::Read.code(),
                p,
                d,
                p + d - 1,
                Event::G3InputNameProbe
            ),
            27
        )
    );
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = p + d));
    assert_eq!(spent, [851, p + d, 514, o, n, a], "the probe is kept");
    assert_eq!(
        (tuple(error.expect("refused")), live),
        (
            (
                CounterId::Read.code(),
                p + d,
                1,
                p + d,
                Event::G3InputNameCompare
            ),
            27
        )
    );
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.read = p + d + 1));
    assert_eq!((error, spent[1], live), (None, p + d + 1, 27));
}

// B113-2: a found index entry is the one its probe loaded. A duplicate name (a, a) is refused with
// that entry as `first` after exactly the probe (4 + N) and comparison (1) reads, with the same
// P = 1,041; and an existing key found by the census resolver, on a fresh account (an incremental
// helper fence), costs exactly one probe read and one comparison read.
#[test]
fn found_index_entry_is_not_read_again() {
    let duplicate = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"a\"}}",
    ]);
    let n = duplicate.len() as u64;
    let p = 4 * n + 67 + 1 + 1;
    let d = source::PROBE_READ;
    let (error, spent, live) = admit_with(&duplicate, with(ample(), |l| l.read = p + d + 1));
    assert_eq!(
        (error, spent[1], live),
        (
            Some(G3Error::Input {
                line: 3,
                fault: InputFault::DuplicateName { first: 1 }
            }),
            p + d + 1,
            27
        )
    );
    let (error, spent, live) = admit_with(&duplicate, with(ample(), |l| l.read = p + d));
    let name = std::mem::size_of::<NameRec>() as u64;
    let level = std::mem::size_of::<LevelRec>() as u64;
    assert_eq!(
        (spent, live),
        (
            [
                851,
                p + d,
                514,
                2 * name + level + 73,
                n,
                54 + 2 * n + 2 * (3 * name + level + 77)
            ],
            27
        ),
        "B114-1: the paid probe is kept"
    );
    assert_eq!(
        tuple(error.expect("one short")),
        (
            CounterId::Read.code(),
            p + d,
            1,
            p + d,
            Event::G3InputNameCompare
        )
    );
    let names = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"b\"}}",
    ]);
    let mut owner = open(ample());
    let admitted = source::admit(&names, &wide(), &mut owner).expect("admit");
    let lookup = |read: u64| {
        let mut account = open(with(ample(), |l| l.read = read));
        let found = admitted.find_str(&mut account, 0, b"b");
        (found, spend(&account), account.live())
    };
    assert_eq!(lookup(d + 1), (Ok(Some(2)), [4, d + 1, 12, 0, 0, 54], 27));
    let (found, spent, live) = lookup(d);
    assert_eq!(
        tuple(found.expect_err("one short")),
        (CounterId::Read.code(), d, 1, d, Event::G3CensusResolve)
    );
    assert_eq!((spent, live), ([3, d, 0, 0, 0, 54], 27));
    admitted.release(&mut owner);
    assert_eq!(owner.live(), 27);
}

// C146-2: a construction refused after earlier regions were granted keeps every cumulative debit
// and ends at live 27 (the code disposes of the partial bundle before releasing it). Entrance, on
// the 208-byte export: the names arena (2 rows, A 2 * 2N) is granted and the levels arena (D 2U)
// refuses, after W 2n + 39, R 3n, C 179 + 39, H n. Census, on a fresh account over the admitted
// capture (an incremental helper fence): decl_of (444 declared names, A 2 * 444 |DeclRef|) is
// granted and state (D 2 * 444) refuses.
#[test]
fn partial_reservations_are_disposed_of_before_release() {
    let input = tiny(&["{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}"]);
    let n = input.len() as u64;
    let name = std::mem::size_of::<NameRec>() as u64;
    let level = std::mem::size_of::<LevelRec>() as u64;
    let a = 54 + 2 * n + 4 * name;
    let (error, spent, live) = admit_with(&input, with(ample(), |l| l.allowance = a));
    assert_eq!(
        (tuple(error.expect("later denial")), spent, live),
        (
            (
                CounterId::Allowance.code(),
                a,
                2 * level,
                a,
                Event::G3InputTableReserve
            ),
            [2 * n + 39, 3 * n, 218, 0, n, a],
            27
        )
    );
    let mut owner = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut owner).expect("admit");
    assert_eq!(source.declared().len(), 444);
    let a = 54 + 2 * 444 * std::mem::size_of::<census::DeclRef>() as u64;
    let mut account = open(with(ample(), |l| l.allowance = a));
    let refused = census::derive(&source, &wide(), &mut account).expect_err("later denial");
    assert_eq!(
        (tuple(refused), spend(&account), account.live()),
        (
            (
                CounterId::Allowance.code(),
                a,
                2 * 444,
                a,
                Event::G3CensusReserve
            ),
            [4, 0, 0, 0, 0, a],
            27
        )
    );
    source.release(&mut owner);
    assert_eq!(owner.live(), 27);
}

// Codex B's three-entry index control: after the account's record and a 12-byte reservation
// (W 4, A 78, L 39), inserting c, b, a at the front shifts 0, 1, 2 entries. The last insertion
// demands W 3, R 8, O 12 after a prefix of W 7, R 4, O 12, and refuses one short without changing
// the two-entry prefix; the reservation itself refuses at A 77 or L 38.
#[test]
fn sorted_index_insertion_pairs() {
    let attempt = |limits: Limits| {
        let mut account = open(limits);
        let (mut index, bytes) =
            super::Exact::<u32>::reserve(&mut account, Event::G3InputTableReserve, 3)
                .expect("reserve");
        assert_eq!((bytes, spend(&account)[0], account.live()), (12, 4, 39));
        source::insert_at(&mut account, &mut index, 0, 3).expect("first");
        source::insert_at(&mut account, &mut index, 0, 2).expect("second");
        let last = source::insert_at(&mut account, &mut index, 0, 1);
        let entries = index.as_slice().to_vec();
        let spent = spend(&account);
        drop(index);
        account.release(bytes);
        assert_eq!(
            spend(&account),
            spent,
            "release refunds no spent coordinate"
        );
        (last, entries, spent, account.live())
    };
    for (limits, counter, accepted, denied) in [
        (with(ample(), |l| l.work = 9), CounterId::Work, 7, 3),
        (with(ample(), |l| l.output = 23), CounterId::Output, 12, 12),
        (with(ample(), |l| l.read = 11), CounterId::Read, 4, 8),
    ] {
        let (last, entries, spent, live) = attempt(limits);
        assert_eq!(spent, [7, 4, 0, 12, 0, 78], "the two-entry prefix is kept");
        assert_eq!(
            tuple(last.expect_err("one short")),
            (
                counter.code(),
                accepted,
                denied,
                accepted + denied - 1,
                Event::G3InputRecordWrite
            )
        );
        assert_eq!((entries, live), (vec![2, 3], 27));
    }
    for limits in [
        with(ample(), |l| l.work = 10),
        with(ample(), |l| l.output = 24),
        with(ample(), |l| l.read = 12),
    ] {
        let (last, entries, spent, live) = attempt(limits);
        assert_eq!(
            (last, entries, spent, live),
            (Ok(()), vec![1, 2, 3], [10, 12, 0, 24, 0, 78], 27)
        );
    }
    // The reservation's exact boundaries: A 78 and L 39 are granted (W 2 + 2, A 54 + 24, L 27 + 12).
    for limits in [
        with(ample(), |l| l.allowance = 78),
        with(ample(), |l| l.live = 39),
    ] {
        let mut account = open(limits);
        let (index, bytes) =
            super::Exact::<u32>::reserve(&mut account, Event::G3InputTableReserve, 3)
                .expect("exact");
        assert_eq!((spend(&account), account.live()), ([4, 0, 0, 0, 0, 78], 39));
        drop(index);
        account.release(bytes);
        assert_eq!((spend(&account)[5], account.live()), (78, 27));
    }
    for (limits, counter, accepted, denied, ceiling) in [
        (
            with(ample(), |l| l.allowance = 77),
            CounterId::Allowance,
            54,
            24,
            77,
        ),
        (with(ample(), |l| l.live = 38), CounterId::Live, 27, 12, 38),
    ] {
        let mut account = open(limits);
        let refused = super::Exact::<u32>::reserve(&mut account, Event::G3InputTableReserve, 3)
            .expect_err("one short");
        assert_eq!(spend(&account), [2, 0, 0, 0, 0, 54]);
        assert_eq!(
            tuple(refused),
            (
                counter.code(),
                accepted,
                denied,
                ceiling,
                Event::G3InputTableReserve
            )
        );
        assert_eq!(account.live(), 27);
    }
}

// The absent role of expression 1 and the present role of expression 79, each on a fresh account:
// the role reads (expression, binder type, immediate function: W 1, R e each) and the marker
// comparison (W 1, C 16) refuse before effect one short; the one-slot row region, its row write and
// the complete comparison of two held rows each have their own pair. Every check here is an
// incremental helper fence on a fresh account (its fixed record W 2, A 54, L 27): the capture's
// source and censuses stay held in `owner`, whose complete account is G17's control.
#[test]
fn role_row_storage_write_and_comparison_pairs() {
    let e = std::mem::size_of::<ExprRec>() as u64;
    let s = std::mem::size_of::<census::Row>() as u64;
    let mut owner = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut owner).expect("admit");
    let markers = census::Markers {
        out_param: Some(20),
        semi_out_param: None,
    };
    let role = |limits: Limits, expression: u32| {
        let mut account = open(limits);
        let found = census::role(&source, &mut account, expression, markers);
        (found, spend(&account), account.live())
    };
    // A nonbinder is visited too: one expression read, refused one short, then no row.
    assert_eq!(
        role(with(ample(), |l| l.read = e), 0),
        (Ok(None), [3, e, 0, 0, 0, 54], 27)
    );
    let (refused, spent, live) = role(with(ample(), |l| l.read = e - 1), 0);
    assert_eq!((spent, live), ([2, 0, 0, 0, 0, 54], 27));
    assert_eq!(
        tuple(refused.expect_err("one short")),
        (
            CounterId::Read.code(),
            0,
            e,
            e - 1,
            Event::G3CensusRecordVisit
        )
    );
    let (found, spent, live) = role(with(ample(), |l| l.read = 2 * e), 1);
    let absent = found.expect("absent role").expect("a binder");
    assert_eq!((spent, live), ([4, 2 * e, 0, 0, 0, 54], 27));
    let (refused, spent, live) = role(with(ample(), |l| l.read = 2 * e - 1), 1);
    assert_eq!((spent, live), ([3, e, 0, 0, 0, 54], 27));
    assert_eq!(
        tuple(refused.expect_err("one short")),
        (
            CounterId::Read.code(),
            e,
            e,
            2 * e - 1,
            Event::G3CensusRecordVisit
        )
    );
    let (found, spent, live) = role(with(ample(), |l| l.read = 3 * e), 79);
    let present = found.expect("present role").expect("a binder");
    assert_eq!(present.observation, Observation::Present(Fact::OutParam));
    assert_eq!((spent, live), ([6, 3 * e, 16, 0, 0, 54], 27));
    let (refused, spent, live) = role(with(ample(), |l| l.read = 3 * e - 1), 79);
    assert_eq!((spent, live), ([4, 2 * e, 0, 0, 0, 54], 27));
    assert_eq!(
        tuple(refused.expect_err("one short")),
        (
            CounterId::Read.code(),
            2 * e,
            e,
            3 * e - 1,
            Event::G3CensusRecordVisit
        )
    );
    let (found, spent, live) = role(with(ample(), |l| l.compare = 16), 79);
    assert_eq!(
        (found, spent, live),
        (Ok(Some(present)), [6, 3 * e, 16, 0, 0, 54], 27)
    );
    let (refused, spent, live) = role(with(ample(), |l| l.compare = 15), 79);
    assert_eq!((spent, live), ([5, 3 * e, 0, 0, 0, 54], 27));
    assert_eq!(
        tuple(refused.expect_err("one short")),
        (
            CounterId::Compare.code(),
            0,
            16,
            15,
            Event::G3CensusRecordVisit
        )
    );
    // The one-slot row region: A 54 + 2s / L 27 + s.
    for (limits, counter, accepted, denied, ceiling) in [
        (
            with(ample(), |l| l.allowance = 53 + 2 * s),
            CounterId::Allowance,
            54,
            2 * s,
            53 + 2 * s,
        ),
        (
            with(ample(), |l| l.live = 26 + s),
            CounterId::Live,
            27,
            s,
            26 + s,
        ),
    ] {
        let mut account = open(limits);
        let refused = super::Exact::<census::Row>::reserve(&mut account, Event::G3CensusReserve, 1)
            .expect_err("one short");
        assert_eq!(
            tuple(refused),
            (
                counter.code(),
                accepted,
                denied,
                ceiling,
                Event::G3CensusReserve
            )
        );
        assert_eq!((spend(&account), account.live()), ([2, 0, 0, 0, 0, 54], 27));
    }
    // Exact: A 54 + 2s and L 27 + s are each granted (W 2), held until disposal; A stays spent.
    for limits in [
        with(ample(), |l| l.allowance = 54 + 2 * s),
        with(ample(), |l| l.live = 27 + s),
    ] {
        let mut account = open(limits);
        let (rows, bytes) =
            super::Exact::<census::Row>::reserve(&mut account, Event::G3CensusReserve, 1)
                .expect("exact");
        assert_eq!(
            (spend(&account), account.live()),
            ([4, 0, 0, 0, 0, 54 + 2 * s], 27 + s)
        );
        drop(rows);
        account.release(bytes);
        assert_eq!(
            (spend(&account), account.live()),
            ([4, 0, 0, 0, 0, 54 + 2 * s], 27)
        );
    }
    // The row write, absent and present rows: O s granted / s - 1 refused (W 1), after the granted
    // region, which stays held until disposal.
    for row in [absent, present] {
        let mut account = open(with(ample(), |l| l.output = s - 1));
        let (mut rows, bytes) =
            super::Exact::<census::Row>::reserve(&mut account, Event::G3CensusReserve, 1)
                .expect("region");
        assert_eq!(
            tuple(census::write_row(&mut account, &mut rows, row).expect_err("one short")),
            (CounterId::Output.code(), 0, s, s - 1, Event::G3CensusRow)
        );
        assert_eq!(
            (rows.len(), spend(&account), account.live()),
            (0, [4, 0, 0, 0, 0, 54 + 2 * s], 27 + s)
        );
        drop(rows);
        account.release(bytes);
        assert_eq!(account.live(), 27);
        let mut account = open(with(ample(), |l| l.output = s));
        let (mut rows, bytes) =
            super::Exact::<census::Row>::reserve(&mut account, Event::G3CensusReserve, 1)
                .expect("region");
        census::write_row(&mut account, &mut rows, row).expect("exact");
        assert_eq!(
            (rows.as_slice(), spend(&account), account.live()),
            (&[row][..], [5, 0, 0, s, 0, 54 + 2 * s], 27 + s)
        );
        drop(rows);
        account.release(bytes);
        assert_eq!((spend(&account)[3], account.live()), (s, 27));
    }
    // The comparison of two rows held in one account: C 2s / 2s - 1.
    for (compare, expected) in [
        (2 * s - 1, None),
        (2 * s, Some(Err(G3Error::CensusMismatch { row: 0 }))),
    ] {
        let mut account = open(with(ample(), |l| l.compare = compare));
        let (mut left, left_bytes) =
            super::Exact::<census::Row>::reserve(&mut account, Event::G3CensusReserve, 1)
                .expect("left");
        let (mut right, right_bytes) =
            super::Exact::<census::Row>::reserve(&mut account, Event::G3CensusReserve, 1)
                .expect("right");
        census::write_row(&mut account, &mut left, absent).expect("left row");
        census::write_row(&mut account, &mut right, present).expect("right row");
        assert_eq!(account.live(), 27 + 2 * s);
        let prefix = [8, 0, 0, 2 * s, 0, 54 + 4 * s];
        assert_eq!(spend(&account), prefix);
        let result = census::compare_rows(left.as_slice(), right.as_slice(), &mut account);
        let mut after = prefix;
        if expected.is_some() {
            after[0] += 1;
            after[2] += 2 * s;
        }
        assert_eq!(spend(&account), after);
        match expected {
            None => assert_eq!(
                tuple(result.expect_err("one short")),
                (
                    CounterId::Compare.code(),
                    0,
                    2 * s,
                    2 * s - 1,
                    Event::G3CensusCompare
                )
            ),
            Some(expected) => assert_eq!(result, expected),
        }
        assert_eq!(
            (left.as_slice(), right.as_slice()),
            (&[absent][..], &[present][..])
        );
        drop((left, right));
        account.release(left_bytes + right_bytes);
        assert_eq!(account.live(), 27);
    }
    // The capture's role 79 row is row 3,169: comparing a changed census reaches it after 3,169
    // equal rows (C 3,169 * 2s), and refuses one short before comparing it. This is an isolated
    // comparison fence: both censuses are held in `owner`, not in the comparison account.
    let expected = census::derive(&source, &wide(), &mut owner).expect("census");
    let mut changed = census::derive(&source, &wide(), &mut owner).expect("census");
    changed.rows[3_169].observation = Observation::Absent(Gap::StructureAndClassInfoNotExported);
    let reach = 3_170 * 2 * s;
    let mut account = open(with(ample(), |l| l.compare = reach - 1));
    assert_eq!(
        tuple(census::compare(&expected, &changed, &mut account).expect_err("one short")),
        (
            CounterId::Compare.code(),
            3_169 * 2 * s,
            2 * s,
            reach - 1,
            Event::G3CensusCompare
        )
    );
    let mut account = open(with(ample(), |l| l.compare = reach));
    assert_eq!(
        census::compare(&expected, &changed, &mut account),
        Err(G3Error::CensusMismatch { row: 3_169 })
    );
    changed.release(&mut owner);
    expected.release(&mut owner);
    source.release(&mut owner);
    assert_eq!(owner.live(), 27);
}

// ---- Part 2: extraction controls -----------------------------------------------------------------

use super::profile::{helper_item, item};
use super::translate::{self, Destination, Extraction, HelperPath};
use master_graph_types::composition::{
    AnchorKind, ContentPool, Convention, LawOccurrence, LawTemplate, Name, NameSegment,
    OperationOccurrence, OperationTemplate, Signature, SortOccurrence, SortTemplate, Structure,
    Template, Term, Universe, decode_declaration, decode_structure, form_structure,
    intern_template,
};

/// Admits `input`, derives its census and extracts, releasing everything. The extraction is
/// returned to the caller with the account that paid for it.
fn extracted(input: &[u8]) -> (Account, Extraction) {
    let mut account = open(ample());
    let source = source::admit(input, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let extraction = translate::extract(&source, &census, &wide(), &mut account).expect("extract");
    census.release(&mut account);
    source.release(&mut account);
    (account, extraction)
}

/// The extraction refusal of a deliberately malformed source, after its admission and census
/// succeed; every extraction workspace is released.
fn extraction_error(input: &[u8]) -> G3Error {
    let mut account = open(ample());
    let source = source::admit(input, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let error = translate::extract(&source, &census, &wide(), &mut account)
        .map(|extraction| extraction.release(&mut account))
        .expect_err("the extraction refuses");
    census.release(&mut account);
    source.release(&mut account);
    assert_eq!(account.live(), 27, "every extraction workspace is released");
    error
}

fn pipeline(limits: Limits, bounds: G3Limits) -> Result<(), G3Error> {
    let mut account = open(limits);
    let source = source::admit(CAPTURE, &bounds, &mut account)?;
    let census = match census::derive(&source, &bounds, &mut account) {
        Ok(census) => census,
        Err(error) => {
            source.release(&mut account);
            return Err(error);
        }
    };
    let result = translate::extract(&source, &census, &bounds, &mut account)
        .map(|extraction| extraction.release(&mut account));
    census.release(&mut account);
    source.release(&mut account);
    result
}

fn p0() -> Universe {
    Universe::Param(0)
}

fn signature(arity: usize) -> Signature {
    Signature {
        arguments: vec![0; arity],
        result: 0,
        convention: Convention::Curried,
    }
}

fn law_template(operations: Vec<Signature>, variables: usize, left: Term, right: Term) -> Template {
    Template::Law(LawTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        operations,
        variables: vec![0; variables],
        left,
        right,
    })
}

fn var(index: u32) -> Term {
    Term::Var(index)
}

fn app(operation: u32, arguments: Vec<Term>) -> Term {
    Term::App(operation, arguments)
}

/// WIRE §8's six templates, written independently of the extraction: sort, multiplication, unit,
/// associativity, left unit, right unit.
fn reference_templates() -> [Template; 6] {
    [
        Template::Sort(SortTemplate {
            universe_parameters: 1,
            universe: p0(),
        }),
        Template::Operation(OperationTemplate {
            universe_parameters: 1,
            sorts: vec![p0()],
            signature: signature(2),
        }),
        Template::Operation(OperationTemplate {
            universe_parameters: 1,
            sorts: vec![p0()],
            signature: signature(0),
        }),
        law_template(
            vec![signature(2)],
            3,
            app(0, vec![app(0, vec![var(0), var(1)]), var(2)]),
            app(0, vec![var(0), app(0, vec![var(1), var(2)])]),
        ),
        law_template(
            vec![signature(2), signature(0)],
            1,
            app(0, vec![app(1, vec![]), var(0)]),
            var(0),
        ),
        law_template(
            vec![signature(2), signature(0)],
            1,
            app(0, vec![var(0), app(1, vec![])]),
            var(0),
        ),
    ]
}

fn occurrence_operation(template: master_graph_types::composition::Key) -> OperationOccurrence {
    OperationOccurrence {
        template,
        universes: vec![p0()],
        sorts: vec![0],
    }
}

fn occurrence_law(
    template: master_graph_types::composition::Key,
    operations: Vec<u32>,
) -> LawOccurrence {
    LawOccurrence {
        template,
        universes: vec![p0()],
        sorts: vec![0],
        operations,
    }
}

/// The reference SG and MON structures over the reference templates.
fn reference_structures(keys: &[master_graph_types::composition::Key; 6]) -> [Structure; 2] {
    let [sort, mul, one, assoc, left, right] = *keys;
    let sorts = || {
        vec![SortOccurrence {
            template: sort,
            universes: vec![p0()],
        }]
    };
    [
        Structure {
            universe_parameters: 1,
            sorts: sorts(),
            operations: vec![occurrence_operation(mul)],
            laws: vec![occurrence_law(assoc, vec![0])],
        },
        Structure {
            universe_parameters: 1,
            sorts: sorts(),
            operations: vec![occurrence_operation(mul), occurrence_operation(one)],
            laws: vec![
                occurrence_law(assoc, vec![0]),
                occurrence_law(left, vec![0, 1]),
                occurrence_law(right, vec![0, 1]),
            ],
        },
    ]
}

// G01 and G02: the authentic Semigroup and Monoid cores equal the independently written WIRE §8
// templates and structures, byte for byte, with populations [1,1,1] and [1,2,3], exact structured
// names, foreign-export anchors and B1a's independent reconstruction.
#[test]
fn g01_g02_extracted_cores_equal_the_independent_reference() {
    let (mut account, extraction) = extracted(CAPTURE);
    let mut reference = open(ample());
    let mut pool = ContentPool::with_capacity(&mut reference, 8).expect("pool");
    let keys: Vec<_> = reference_templates()
        .iter()
        .map(|template| intern_template(&mut pool, template, &mut reference).expect("template"))
        .collect();
    let keys: [master_graph_types::composition::Key; 6] = keys.try_into().expect("six");
    assert_eq!(extraction.templates(0), &[keys[0], keys[1], keys[3]]);
    assert_eq!(extraction.templates(1), &keys);
    let names = [&["Semigroup"][..], &["Monoid"][..]];
    for (output, structure) in reference_structures(&keys).iter().enumerate() {
        let formed = form_structure(&mut pool, structure, &mut reference).expect("reference");
        let extracted = extraction.structure(output);
        assert_eq!(extracted.key(), formed.key(), "output {output}");
        assert_eq!(extraction.receipt(output).key(), formed.key());
        let populations = [[1, 1, 1], [1, 2, 3]][output];
        assert_eq!(extracted.populations(), populations);
        assert_eq!(extraction.receipt(output).populations(), populations);
        let ours = extraction
            .pool()
            .get(formed.key(), &mut account)
            .expect("ours")
            .to_vec();
        let theirs = pool
            .get(formed.key(), &mut reference)
            .expect("reference")
            .to_vec();
        assert_eq!(ours, theirs);
        let declaration = extraction.declaration(output);
        let receipt = extraction.declaration_receipt(output);
        assert_eq!(receipt.anchor(), AnchorKind::ForeignExport);
        receipt.require(declaration, formed.key()).expect("subject");
        let bytes = extraction
            .pool()
            .get(declaration, &mut account)
            .expect("declaration")
            .to_vec();
        let decoded = decode_declaration(&bytes, &mut account).expect("decode");
        assert_eq!(
            decoded.value().name,
            Name {
                segments: names[output]
                    .iter()
                    .map(|segment| NameSegment::Text((*segment).to_owned()))
                    .collect()
            }
        );
        assert_eq!(decoded.value().source.length, 658_119);
        assert_eq!(decoded.value().structure, formed.key());
        decoded.release(&mut account);
        formed.release(&mut reference);
    }
    // MON is direct: no SG reference, three law bindings [0], [0,1], [0,1], NPow fields absent.
    let sg = extraction.structure(0).key();
    let mon = extraction
        .pool()
        .get(extraction.structure(1).key(), &mut account)
        .expect("mon")
        .to_vec();
    assert!(
        !mon.windows(sg.digest.len())
            .any(|window| window == sg.digest)
    );
    let decoded = decode_structure(&mon, &mut account).expect("decode MON");
    let bindings: Vec<Vec<u32>> = decoded
        .value()
        .laws
        .iter()
        .map(|law| law.operations.clone())
        .collect();
    assert_eq!(bindings, vec![vec![0], vec![0, 1], vec![0, 1]]);
    decoded.release(&mut account);
    pool.release(&mut reference);
    extraction.release(&mut account);
    assert_eq!(account.live(), 27);
}

// G04 (baseline, G05, G06): both derivations agree on every law, and both helpers' paths end at the
// Monoid receiver's own slots: the Semigroup and MulOneClass multiplications both at Monoid#1.
#[test]
fn g04_g05_g06_derivations_agree_and_helper_paths_end_at_the_monoid_slots() {
    let (mut account, extraction) = extracted(CAPTURE);
    let dictionary = |helper, field, source_field| HelperPath {
        helper,
        field,
        destination: Destination::Dictionary { source_field },
    };
    let law = |helper, field, source_field, slot| HelperPath {
        helper,
        field,
        destination: Destination::Law { source_field, slot },
    };
    assert_eq!(
        extraction.paths(),
        &[
            dictionary(0, 0, 1),
            law(0, 1, 2, 0),
            dictionary(1, 0, 0),
            dictionary(1, 1, 1),
            law(1, 2, 3, 1),
            law(1, 3, 4, 2),
        ]
    );
    extraction.release(&mut account);
    assert_eq!(account.live(), 27);
}

// G04: Monoid.mul_assoc with the earlier b*c expression as its equality RHS (line 11684) refuses
// at the comparison of the two derivations of law 0, not at a hash.
#[test]
fn g04_changed_projection_theorem_type_refuses() {
    let input = edit_line(11684, "\"arg\":9419", "\"arg\":9418");
    assert_eq!(
        extraction_error(&input),
        G3Error::LawMismatch { item: item(5, 2) }
    );
}

// G05: Monoid.toSemigroup advertising Monoid.toMul's earlier type (line 11708) refuses at the
// helper's result-class check.
#[test]
fn g05_changed_helper_type_refuses() {
    let input = edit_line(11708, "\"type\":9431", "\"type\":9374");
    assert_eq!(
        extraction_error(&input),
        G3Error::HelperMismatch {
            item: helper_item(0, 0xFF)
        }
    );
}

// G08, the invalid-carrier arm (relabelled in R2, C159-5): the shared helper argument
// `Monoid.toMul M self` rewritten to `Monoid.toMul M M` (line 11700) supplies the carrier where the
// receiver belongs. Every beta is typed (C149-1): the carrier `M : Sort (Succ u)` is not a
// `Monoid M`, so `Monoid.toMul`'s second binder refuses it before any path is classified. The
// same-typed foreign receiver is `c159_5_a_typed_foreign_receiver_refuses_at_its_root`.
#[test]
fn g08_foreign_receiver_refuses() {
    let input = edit_line(11700, "\"arg\":2", "\"arg\":3");
    let error = extraction_error(&input);
    assert!(matches!(error, G3Error::TypeMismatch { .. }), "{error:?}");
}

// G09: MulOneClass's helper passing Monoid.mul_one for one_mul (line 11746, an equal-signature law
// slot) refuses at the law-binding comparison.
#[test]
fn g09_swapped_equal_signature_law_argument_refuses() {
    let input = edit_line(11746, "\"name\":1917", "\"name\":1918");
    assert_eq!(
        extraction_error(&input),
        G3Error::LawBindingMismatch {
            item: helper_item(1, 2)
        }
    );
}

// G11: the laws' equality at `Eq.{u}` instead of `Eq.{Succ u}`, or with no universe argument (line
// 233), refuses at the first law's universe check.
#[test]
fn g11_changed_equality_universe_refuses() {
    let input = edit_line(233, "\"us\":[13]", "\"us\":[12]");
    assert_eq!(
        extraction_error(&input),
        G3Error::UniverseMismatch { item: item(3, 1) }
    );
    // With no universe argument, the constant's own declared count refuses first (C149-3).
    let input = edit_line(233, "\"us\":[13]", "\"us\":[]");
    let mut account = open(ample());
    let source = source::admit(&input, &wide(), &mut account).expect("admit");
    let eq = path_named(&source, &mut account, &[b"Eq"]);
    source.release(&mut account);
    assert_eq!(
        extraction_error(&input),
        G3Error::UniverseArity { name: eq }
    );
}

/// A structured name's index in an admitted source.
fn path_named(source: &CheckedSource<'_>, account: &mut Account, path: &[&[u8]]) -> u32 {
    source
        .find_path(account, path)
        .expect("lookup")
        .expect("the name")
}

// G14: a wrong projection index (line 11636), a stale advertised result type (line 11639) and a
// wrong constructor field count (line 11590) each reach their own schema discriminator.
#[test]
fn g14_projection_and_constructor_schema_changes_refuse() {
    let input = edit_line(11636, "\"idx\":1", "\"idx\":0");
    assert_eq!(
        extraction_error(&input),
        G3Error::ProjectionMismatch { item: item(5, 1) }
    );
    let input = edit_line(11639, "\"type\":9374", "\"type\":9342");
    assert_eq!(
        extraction_error(&input),
        G3Error::ProjectionTypeMismatch { item: item(5, 1) }
    );
    let input = edit_line(11590, "\"numFields\":8", "\"numFields\":7");
    let mut account = open(ample());
    let source = source::admit(&input, &wide(), &mut account).expect("admit");
    assert_eq!(
        census::derive(&source, &wide(), &mut account).map(|census| census.rows().len()),
        Err(G3Error::ProfileSchemaMismatch { item: 50 })
    );
    source.release(&mut account);
}

// G13 (content) and R14 on the capture. Telescope fields (Monoid.mk's 8), receiver path (2) and
// generated term depth (3, associativity's nesting) are pinned independently; reduction steps,
// generated nodes, expression depth, delta depth and substitution entries are measured and are
// calibration only. The independent reducer pairs are `tiny_reducer_bounds_and_read_pairs`.
#[test]
fn g13_r14_extraction_bounds_fit_exactly_and_refuse_one_short() {
    use master_graph_types::composition::ExternalBound as B;
    let (mut account, extraction) = extracted(CAPTURE);
    let (steps, generated) = extraction.evaluation();
    let peaks = extraction.peaks();
    extraction.release(&mut account);
    let cases: [(B, u64, fn(&mut G3Limits, u64), Option<Event>); 8] = [
        (B::ReductionSteps, steps, |l, v| l.reduction_steps = v, None),
        (
            B::GeneratedNodes,
            generated,
            |l, v| l.generated_nodes = v,
            Some(Event::G3ReduceShape),
        ),
        (
            B::ExpressionDepth,
            peaks.expression_depth,
            |l, v| l.expression_depth = v,
            Some(Event::G3ReduceUniverseVisit),
        ),
        (
            B::DeltaDepth,
            peaks.delta_depth,
            |l, v| l.delta_depth = v,
            Some(Event::G3ReduceActiveCheck),
        ),
        (
            B::SubstitutionEntries,
            peaks.substitution_entries,
            |l, v| l.substitution_entries = v,
            Some(Event::G3ReduceEnvLookup),
        ),
        (
            B::TelescopeFields,
            peaks.telescope_fields,
            |l, v| l.telescope_fields = v,
            Some(Event::G3TranslateTelescope),
        ),
        (
            B::ReceiverPath,
            peaks.receiver_path,
            |l, v| l.receiver_path = v,
            Some(Event::G3TranslateTerm),
        ),
        (
            B::GeneratedDepth,
            peaks.generated_depth,
            |l, v| l.generated_depth = v,
            Some(Event::G3TranslateTerm),
        ),
    ];
    assert_eq!(
        (
            peaks.telescope_fields,
            peaks.receiver_path,
            peaks.generated_depth
        ),
        (8, 2, 3)
    );
    for (bound, exact, set, event) in cases {
        assert!(exact > 0, "{bound:?}");
        pipeline(ample(), with(wide(), |l| set(l, exact)))
            .unwrap_or_else(|error| panic!("{bound:?} exact: {error:?}"));
        let short = pipeline(ample(), with(wide(), |l| set(l, exact - 1)));
        let Err(G3Error::Resource(refusal)) = short else {
            panic!("{bound:?}: {short:?}");
        };
        assert_eq!(
            (
                refusal.counter(),
                refusal.accepted(),
                refusal.denied(),
                refusal.ceiling()
            ),
            (bound.code(), 0, exact, exact - 1),
            "{bound:?}"
        );
        if let Some(event) = event {
            assert_eq!(refusal.event(&EVENT_REGISTRY_ID), Ok(event), "{bound:?}");
        }
    }
}

// Calibration only: admission, census and extraction replayed at their measured W, R, C, O, H, A
// and L peak. It cannot detect a missing charge.
#[test]
fn r14_extraction_counters_fit_exactly_and_refuse_one_short() {
    let spent = {
        let mut account = open(ample());
        let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
        let census = census::derive(&source, &wide(), &mut account).expect("census");
        let extraction =
            translate::extract(&source, &census, &wide(), &mut account).expect("extract");
        extraction.release(&mut account);
        census.release(&mut account);
        source.release(&mut account);
        account
    };
    for counter in [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
    ] {
        let exact = if counter == CounterId::Live {
            spent.live_peak()
        } else {
            spent.spent(counter)
        };
        let set = |limits: &mut Limits, value: u64| match counter {
            CounterId::Work => limits.work = value,
            CounterId::Read => limits.read = value,
            CounterId::Compare => limits.compare = value,
            CounterId::Output => limits.output = value,
            CounterId::Hashed => limits.hashed = value,
            CounterId::Allowance => limits.allowance = value,
            _ => limits.live = value,
        };
        pipeline(with(ample(), |l| set(l, exact)), wide())
            .unwrap_or_else(|error| panic!("{counter:?} exact: {error:?}"));
        let short = pipeline(with(ample(), |l| set(l, exact - 1)), wide());
        assert_eq!(
            refused_counter(short),
            counter.code(),
            "{counter:?} one short"
        );
    }
}

/// A tiny, well-typed export for the reducer (C149-1: the P2 fixture advertised `Sort 0` for a
/// closure): `id : Pi (a : Sort 1), Sort 1 := fun (a : Sort 1) => a`, an abbreviation, and the
/// expression `id (Sort 0)`, expression 6.
fn tiny_reducer() -> Vec<u8> {
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"id\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":1}",
        "{\"ie\":2,\"bvar\":0}",
        "{\"ie\":3,\"lam\":{\"binderInfo\":\"default\",\"body\":2,\"name\":2,\"type\":1}}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":1,\"name\":2,\"type\":1},\"ie\":4}",
        "{\"ie\":5,\"const\":{\"name\":1,\"us\":[]}}",
        "{\"ie\":6,\"app\":{\"arg\":0,\"fn\":5}}",
        "{\"def\":{\"all\":[1],\"hints\":\"abbrev\",\"levelParams\":[],\"name\":1,\"safety\":\"safe\",\"type\":4,\"value\":3}}",
    ])
}

/// Builds a machine over an admitted tiny `input` on one account under `limits` and `bounds` (the
/// source itself is admitted on a separate owner) and runs `run` on it. Returns the result, the
/// machine account's W/R/C/O/H/A vector and its ending live bytes after the machine is released.
fn with_machine<T>(
    input: &[u8],
    unfold: &[u32],
    limits: Limits,
    bounds: G3Limits,
    run: impl FnOnce(&mut super::reduce::Machine<'_, '_>, &mut Account) -> Result<T, G3Error>,
) -> (Result<T, G3Error>, [u64; 6], u64) {
    use super::reduce::Machine;
    let mut owner = open(ample());
    let source = source::admit(input, &wide(), &mut owner).expect("admit");
    let mut account = open(limits);
    let result = match Machine::new(&source, &bounds, unfold, &mut account) {
        Ok(mut machine) => {
            let result = run(&mut machine, &mut account);
            machine.release(&mut account);
            result
        }
        Err(error) => Err(error),
    };
    let spent = spend(&account);
    let live = account.live();
    source.release(&mut owner);
    (result, spent, live)
}

/// Evaluates expression 6 of the tiny reducer export to weak-head normal form.
fn reduce_tiny(
    limits: Limits,
    bounds: G3Limits,
) -> (Result<super::reduce::Val, G3Error>, [u64; 6], u64) {
    use super::reduce::EMPTY;
    with_machine(&tiny_reducer(), &[1], limits, bounds, |machine, account| {
        let value = machine.eval(account, 6, EMPTY, EMPTY)?;
        let normal = machine.whnf(account, value)?;
        machine.value(account, normal)
    })
}

// Independent reducer operands on `id (Sort 0)`, enumerated from the R1 evaluator's ledger (not a
// run). Delta then beta: steps 2. Generated nodes 26: the constant (1); level zero and `Sort 0` (2);
// the spine entry and the applied neutral (2); while `id`'s body is checked once against its type,
// the Pi and the closure (2), the binder domain `Sort 1` evaluated twice (6), the fresh local (1),
// two environment links and the codomain `Sort 1` (5); then the unfolded closure (1), its domain
// `Sort 1` (3), the inferred `Sort (Succ 0)` (2) and the beta link (1). Depth 5: the body check's
// codomain comparison reaches `Succ` inside `Succ` at depth 5. Delta depth 1; one substitution entry.
// The Read pair targets the level read of `Sort 0` (`G3ReduceUniverseVisit`, D = |LevelRec|), after
// P = |DeclRec| + 4 (the index's record and unfold-list probe) + 3|ExprRec| (expressions 6, 5, 0)
// + 4 + |TypeInfo| (the constant's typing probe and entry). Exactly P + D grants it; then the zero
// level and the sort are made, and the application's read of the constant (|Val|) is the next
// refusal.
#[test]
fn tiny_reducer_bounds_and_read_pairs() {
    use super::reduce::{DefInfo, Lvl, PlainInfo, TypeInfo, Val};
    use master_graph_types::composition::ExternalBound as B;
    use std::mem::size_of;
    let (exact, spent, live) = reduce_tiny(ample(), wide());
    assert!(matches!(exact, Ok(Val::Sort(_))), "{exact:?}");
    assert_eq!((spent[4], live), (0, 27));
    let cases: [(B, u64, fn(&mut G3Limits, u64), Event); 5] = [
        (
            B::ReductionSteps,
            2,
            |l, v| l.reduction_steps = v,
            Event::G3ReduceBeta,
        ),
        (
            B::GeneratedNodes,
            26,
            |l, v| l.generated_nodes = v,
            Event::G3ReduceShape,
        ),
        (
            B::ExpressionDepth,
            5,
            |l, v| l.expression_depth = v,
            Event::G3ReduceUniverseVisit,
        ),
        (
            B::DeltaDepth,
            1,
            |l, v| l.delta_depth = v,
            Event::G3ReduceActiveCheck,
        ),
        (
            B::SubstitutionEntries,
            1,
            |l, v| l.substitution_entries = v,
            Event::G3ReduceEnvLookup,
        ),
    ];
    for (bound, value, set, event) in cases {
        let (result, _, live) = reduce_tiny(ample(), with(wide(), |l| set(l, value)));
        assert!(result.is_ok(), "{bound:?} exact: {result:?}");
        assert_eq!(live, 27);
        let (result, _, live) = reduce_tiny(ample(), with(wide(), |l| set(l, value - 1)));
        assert_eq!(
            tuple(result.expect_err("one short")),
            (bound.code(), 0, value, value - 1, event),
            "{bound:?}"
        );
        assert_eq!(live, 27);
    }
    let e = size_of::<ExprRec>() as u64;
    let decl = size_of::<DeclRec>() as u64;
    let typing = size_of::<TypeInfo>() as u64;
    let plain = size_of::<PlainInfo>() as u64;
    let def = size_of::<DefInfo>() as u64;
    let val = size_of::<Val>() as u64;
    let lvl = size_of::<Lvl>() as u64;
    let p = decl + 4 + 3 * e + 4 + typing;
    let d = size_of::<super::source::LevelRec>() as u64;
    // Before the level read: W 2 (account) + 11 (the index: the record read; three first pushes,
    // each a 16-entry reserve W 2 and its write W 1; the unfold-list probe) + 1 + 1 (two expression
    // visits) + 2 (typing probe and entry) + 7 (the node count, the value store's first reserve and
    // write, the origin store's first reserve and write) + 1 (the third expression visit) = 25. C 16:
    // two probes. O: the three table entries, the value and its origin. A: 54 and the five 16-entry
    // reserves.
    let stores = plain + typing + def + val + 4;
    let (result, spent, live) = reduce_tiny(with(ample(), |l| l.read = p + d - 1), wide());
    assert_eq!(
        tuple(result.expect_err("one short")),
        (
            CounterId::Read.code(),
            p,
            d,
            p + d - 1,
            Event::G3ReduceUniverseVisit
        )
    );
    assert_eq!(
        (spent, live),
        ([25, p, 16, stores, 0, 54 + 32 * stores], 27)
    );
    // Exactly P + D: the level read (W 1), the zero level (count W 1, the level store's first
    // reserve W 2 and write W 1, O |Lvl|) and the sort (count W 1, value and origin writes W 2,
    // O |Val| + 4); then the application reads the constant: |Val| is refused.
    let (result, spent, live) = reduce_tiny(with(ample(), |l| l.read = p + d), wide());
    assert_eq!(
        tuple(result.expect_err("the next read")),
        (
            CounterId::Read.code(),
            p + d,
            val,
            p + d,
            Event::G3ReduceTermVisit
        )
    );
    assert_eq!(
        (spent, live),
        (
            [
                33,
                p + d,
                16,
                stores + lvl + val + 4,
                0,
                54 + 32 * (stores + lvl)
            ],
            27
        )
    );
}

// ---- P2 R1: typed reduction, depth, arity, schema and frame controls (C149, B115) ---------------

/// The tiny `(fun (a : #domain) => a) (Sort 0)`: expression 4. `domain` 1 is `Sort 1` (valid),
/// 0 is `Sort 0` (a wrong annotation). A `bvar` other than 0 can replace the body.
fn tiny_beta(domain: u32, bvar: &str) -> Vec<u8> {
    let lambda = format!(
        "{{\"ie\":3,\"lam\":{{\"binderInfo\":\"default\",\"body\":2,\"name\":1,\"type\":{domain}}}}}"
    );
    let variable = format!("{{\"ie\":2,\"bvar\":{bvar}}}");
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":1}",
        &variable,
        &lambda,
        "{\"ie\":4,\"app\":{\"arg\":0,\"fn\":3}}",
    ])
}

/// The tiny `let a : #ty := Sort 0; a`: expression 3.
fn tiny_let(ty: u32) -> Vec<u8> {
    let binding = format!(
        "{{\"ie\":3,\"letE\":{{\"body\":2,\"name\":1,\"nondep\":false,\"type\":{ty},\"value\":0}}}}"
    );
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":1}",
        "{\"ie\":2,\"bvar\":0}",
        &binding,
    ])
}

fn whnf_of(
    input: &[u8],
    unfold: &[u32],
    expr: u32,
    bounds: G3Limits,
) -> (Result<super::reduce::Val, G3Error>, [u64; 6], u64) {
    use super::reduce::EMPTY;
    with_machine(input, unfold, ample(), bounds, |machine, account| {
        let value = machine.eval(account, expr, EMPTY, EMPTY)?;
        let normal = machine.whnf(account, value)?;
        machine.value(account, normal)
    })
}

// C149-1: a beta argument and a let value are checked against their evaluated binder types before
// the step. `Sort 0 : Sort 1` fits a `Sort 1` annotation and refuses a `Sort 0` one.
#[test]
fn c149_1_beta_and_zeta_are_typed() {
    use super::reduce::Val;
    let (valid, _, live) = whnf_of(&tiny_beta(1, "0"), &[], 4, wide());
    assert!(matches!(valid, Ok(Val::Sort(_))), "{valid:?}");
    assert_eq!(live, 27);
    let (wrong, _, live) = whnf_of(&tiny_beta(0, "0"), &[], 4, wide());
    assert!(
        matches!(wrong, Err(G3Error::TypeMismatch { .. })),
        "{wrong:?}"
    );
    assert_eq!(live, 27);
    let (valid, _, live) = whnf_of(&tiny_let(1), &[], 3, wide());
    assert!(matches!(valid, Ok(Val::Sort(_))), "{valid:?}");
    assert_eq!(live, 27);
    let (wrong, _, live) = whnf_of(&tiny_let(0), &[], 3, wide());
    assert!(
        matches!(wrong, Err(G3Error::TypeMismatch { .. })),
        "{wrong:?}"
    );
    assert_eq!(live, 27);
}

// C149-1 on the capture, after the unchanged baseline: a constructor field of the wrong type
// (`One.toOfNat1`'s `OfNat.mk` given `α` for its `One.one` field, line 498) and a changed plumbing
// type (`outParam : Pi (α : Sort u), Sort (Succ u)`, line 99) each refuse at their definition's
// body check; a changed numeral index (the shared literal 1 becomes 2, line 488, typed consistently
// everywhere) refuses at the exact-index rule of the first law that uses it (MON's left unit).
#[test]
fn c149_1_capture_ctor_field_plumbing_and_numeral_changes_refuse() {
    let field = edit_line(498, "\"arg\":382", "\"arg\":3");
    let error = extraction_error(&field);
    assert!(matches!(error, G3Error::TypeMismatch { .. }), "{error:?}");
    let plumbing = edit_line(99, "\"body\":49", "\"body\":0");
    let error = extraction_error(&plumbing);
    assert!(matches!(error, G3Error::TypeMismatch { .. }), "{error:?}");
    let numeral = edit_line(488, "\"natVal\":\"1\"", "\"natVal\":\"2\"");
    assert_eq!(
        extraction_error(&numeral),
        G3Error::LawShape { item: item(5, 3) }
    );
}

// C149-1: `autoParam` is not on the profile's unfold list, so the evaluator leaves a wrapped statement
// stuck; a supported law can only be `Eq` after weak-head normalization, so one that needs the
// wrapper reaches `LawShape`, never a delta of `autoParam`. The list alone decides: the same
// well-typed definition (`autoParam a b := a`) unfolds when a caller lists it and stays stuck when it
// does not, as under the profile.
#[test]
fn c149_1_auto_param_is_never_unfolded() {
    use super::profile::UNFOLD_PLUMBING;
    use super::reduce::{Head, Val};
    assert!(
        UNFOLD_PLUMBING
            .iter()
            .all(|path| *path != &[b"autoParam" as &[u8]][..])
    );
    let input = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"autoParam\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":1}",
        "{\"ie\":2,\"bvar\":1}",
        "{\"ie\":3,\"lam\":{\"binderInfo\":\"default\",\"body\":2,\"name\":2,\"type\":1}}",
        "{\"ie\":4,\"lam\":{\"binderInfo\":\"default\",\"body\":3,\"name\":2,\"type\":1}}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":1,\"name\":2,\"type\":1},\"ie\":5}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":5,\"name\":2,\"type\":1},\"ie\":6}",
        "{\"ie\":7,\"const\":{\"name\":1,\"us\":[]}}",
        "{\"ie\":8,\"app\":{\"arg\":0,\"fn\":7}}",
        "{\"ie\":9,\"app\":{\"arg\":0,\"fn\":8}}",
        "{\"def\":{\"all\":[1],\"hints\":\"abbrev\",\"levelParams\":[],\"name\":1,\"safety\":\"safe\",\"type\":6,\"value\":4}}",
    ]);
    let (unfolded, _, live) = whnf_of(&input, &[1], 9, wide());
    assert!(matches!(unfolded, Ok(Val::Sort(_))), "{unfolded:?}");
    assert_eq!(live, 27);
    let (stuck, _, live) = whnf_of(&input, &[], 9, wide());
    assert!(
        matches!(
            stuck,
            Ok(Val::Neutral {
                head: Head::Const { name: 1, .. },
                ..
            })
        ),
        "{stuck:?}"
    );
    assert_eq!(live, 27);
}

/// `Sort 65` over a flat chain of 65 successors of zero: expression 0 (levels 1..=65).
fn tiny_level_chain() -> Vec<u8> {
    let mut lines = Vec::new();
    for level in 1..=65 {
        lines.push(format!("{{\"il\":{level},\"succ\":{}}}", level - 1));
    }
    lines.push("{\"ie\":0,\"sort\":65}".to_owned());
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    tiny(&lines)
}

/// `k` nested `Pi (x : Sort 0), …, Sort 0`: expression `k` (expression 0 is `Sort 0`).
fn tiny_pi_chain(k: u32) -> Vec<u8> {
    let mut lines = vec![
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"x\"}}".to_owned(),
        "{\"ie\":0,\"sort\":0}".to_owned(),
    ];
    for expr in 1..=k {
        lines.push(format!(
            "{{\"forallE\":{{\"binderInfo\":\"default\",\"body\":{},\"name\":1,\"type\":0}},\"ie\":{expr}}}",
            expr - 1
        ));
    }
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    tiny(&lines)
}

// C149-2: every recursive descent is bounded before it happens. Evaluating `Sort 65` over a flat
// chain is one expression visit (depth 1) and 66 universe visits (depths 2..=67); comparing two
// such sorts reaches the same depth. Comparing two 30-deep Pi chains, each evaluated at depth 1,
// reaches depth 32 (the innermost domain and body `Sort 0` level at 30 + 2). Each fits exactly and
// refuses one short at a universe visit before descending; cleanup ends at live 27.
#[test]
fn c149_2_level_chains_and_structural_equality_are_depth_bounded() {
    use super::reduce::EMPTY;
    use master_graph_types::composition::ExternalBound as B;
    let chain = tiny_level_chain();
    let compare = |depth: u64| {
        with_machine(
            &chain,
            &[],
            ample(),
            with(wide(), |l| l.expression_depth = depth),
            |machine, account| {
                let a = machine.eval(account, 0, EMPTY, EMPTY)?;
                let b = machine.eval(account, 0, EMPTY, EMPTY)?;
                machine.same(account, a, b)
            },
        )
    };
    let (equal, _, live) = compare(67);
    assert_eq!((equal, live), (Ok(true), 27));
    let (short, _, live) = compare(66);
    assert_eq!(
        (tuple(short.expect_err("one short")), live),
        (
            (
                B::ExpressionDepth.code(),
                0,
                67,
                66,
                Event::G3ReduceUniverseVisit
            ),
            27
        )
    );
    let pis = tiny_pi_chain(30);
    let compare = |depth: u64| {
        with_machine(
            &pis,
            &[],
            ample(),
            with(wide(), |l| l.expression_depth = depth),
            |machine, account| {
                let a = machine.eval(account, 30, EMPTY, EMPTY)?;
                let b = machine.eval(account, 30, EMPTY, EMPTY)?;
                machine.same(account, a, b)
            },
        )
    };
    let (equal, _, live) = compare(32);
    assert_eq!((equal, live), (Ok(true), 27));
    let (short, _, live) = compare(31);
    assert_eq!(
        (tuple(short.expect_err("one short")), live),
        (
            (
                B::ExpressionDepth.code(),
                0,
                32,
                31,
                Event::G3ReduceUniverseVisit
            ),
            27
        )
    );
}

// C149-3: the helper's `Monoid.mul_assoc` occurrence (expression 9436, line 11702) with no or an
// extra universe argument refuses at the constant's own declared count; with one wrong universe
// (`Succ u` for `u`), its whole instantiated theorem type no longer fits the target field, though
// the name, arguments and derived law are unchanged.
#[test]
fn c149_3_helper_theorem_universes_are_checked() {
    for changed in ["\"us\":[]", "\"us\":[12,12]"] {
        let input = edit_line(11702, "\"us\":[12]", changed);
        assert_eq!(
            extraction_error(&input),
            G3Error::UniverseArity { name: 1915 },
            "{changed}"
        );
    }
    let input = edit_line(11702, "\"us\":[12]", "\"us\":[13]");
    assert_eq!(
        extraction_error(&input),
        G3Error::LawBindingMismatch {
            item: helper_item(0, 1)
        }
    );
}

// C149-4: each class's complete schema is checked before any output. A changed class type (Mul's
// sort `Sort (Succ u)` becomes `Sort u`, line 7), a changed constructor binder mode (Monoid.mk's
// `toOne` becomes explicit, line 11416) and a changed retained field type each reach their own
// schema refusal. Since R2 the shared `NPow` constant (line 684) made `Mul` first breaks NPow's own
// constructor result (its shape check, R2-A); Monoid#5's own, unshared type (line 11349) made
// `Mul M` reaches the retained-field rule.
#[test]
fn c149_4_class_type_binder_mode_and_retained_type_refuse() {
    let class_type = edit_line(7, "\"sort\":2", "\"sort\":1");
    assert_eq!(
        extraction_error(&class_type),
        G3Error::ProfileSchemaMismatch {
            item: item(0, 0xFF)
        }
    );
    let mode = edit_line(
        11416,
        "\"binderInfo\":\"instImplicit\"",
        "\"binderInfo\":\"default\"",
    );
    assert_eq!(
        extraction_error(&mode),
        G3Error::ProfileSchemaMismatch { item: item(5, 0) }
    );
    let shared = edit_line(684, "\"name\":96", "\"name\":1");
    assert_eq!(
        extraction_error(&shared),
        G3Error::ProfileSchemaMismatch {
            item: item(2, 0xFF)
        }
    );
    let retained = edit_line(11349, "\"fn\":549", "\"fn\":161");
    assert_eq!(
        extraction_error(&retained),
        G3Error::ProfileSchemaMismatch { item: item(5, 5) }
    );
    // The baseline keeps each output class's checked binders: name hints and modes, carrier first.
    let (mut account, extraction) = extracted(CAPTURE);
    use super::source::Binder::{Default as Explicit, Implicit, InstImplicit};
    let modes: Vec<Binder> = extraction
        .binders(1)
        .iter()
        .map(|&(_, mode)| mode)
        .collect();
    assert_eq!(
        modes,
        vec![
            Implicit,
            InstImplicit,
            InstImplicit,
            Explicit,
            Explicit,
            Explicit,
            InstImplicit,
            Explicit,
            Explicit
        ]
    );
    assert_eq!(extraction.binders(0).len(), 3);
    extraction.release(&mut account);
    assert_eq!(account.live(), 27);
}

/// `outParam.{1} (outParam.{1} (Sort 0))` (expression 7) with the capture's `outParam`.
fn tiny_out_param() -> Vec<u8> {
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"outParam\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"u\"}}",
        "{\"in\":3,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"il\":2,\"param\":2}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":2}",
        "{\"ie\":2,\"bvar\":0}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":1,\"name\":3,\"type\":1},\"ie\":3}",
        "{\"ie\":4,\"lam\":{\"binderInfo\":\"default\",\"body\":2,\"name\":3,\"type\":1}}",
        "{\"ie\":5,\"const\":{\"name\":1,\"us\":[1]}}",
        "{\"ie\":6,\"app\":{\"arg\":0,\"fn\":5}}",
        "{\"ie\":7,\"app\":{\"arg\":6,\"fn\":5}}",
        "{\"def\":{\"all\":[1],\"hints\":{\"regular\":1},\"levelParams\":[2],\"name\":1,\"safety\":\"safe\",\"type\":3,\"value\":4}}",
    ])
}

// C149-5 (provenance since R2, C159-4): a finite repeated wrapper normalizes. The inner `outParam`
// was built by the caller, so its expansion's provenance chain is empty: two sibling expansions,
// each at delta depth 1, not recursion. It fits exactly at delta depth 1 and refuses at 0. A
// definition reached again from its own body (`f := f`), or through another's (`g := h`,
// `h := g`), refuses as recursion.
#[test]
fn c149_5_finite_wrappers_reduce_and_cycles_refuse() {
    use super::reduce::Val;
    use master_graph_types::composition::ExternalBound as B;
    let (normal, _, live) = whnf_of(
        &tiny_out_param(),
        &[1],
        7,
        with(wide(), |l| l.delta_depth = 1),
    );
    assert!(matches!(normal, Ok(Val::Sort(_))), "{normal:?}");
    assert_eq!(live, 27);
    let (short, _, live) = whnf_of(
        &tiny_out_param(),
        &[1],
        7,
        with(wide(), |l| l.delta_depth = 0),
    );
    assert_eq!(
        (tuple(short.expect_err("one short")), live),
        (
            (B::DeltaDepth.code(), 0, 1, 0, Event::G3ReduceActiveCheck),
            27
        )
    );
    let direct = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"f\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":1}",
        "{\"ie\":1,\"const\":{\"name\":1,\"us\":[]}}",
        "{\"def\":{\"all\":[1],\"hints\":{\"regular\":1},\"levelParams\":[],\"name\":1,\"safety\":\"safe\",\"type\":0,\"value\":1}}",
    ]);
    let (cycle, _, live) = whnf_of(&direct, &[1], 1, wide());
    assert_eq!(
        (cycle, live),
        (Err(G3Error::RecursiveUnfold { name: 1 }), 27)
    );
    let mutual = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"g\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"h\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":1}",
        "{\"ie\":1,\"const\":{\"name\":1,\"us\":[]}}",
        "{\"ie\":2,\"const\":{\"name\":2,\"us\":[]}}",
        "{\"def\":{\"all\":[1],\"hints\":{\"regular\":1},\"levelParams\":[],\"name\":1,\"safety\":\"safe\",\"type\":0,\"value\":2}}",
        "{\"def\":{\"all\":[2],\"hints\":{\"regular\":1},\"levelParams\":[],\"name\":2,\"safety\":\"safe\",\"type\":0,\"value\":1}}",
    ]);
    let (cycle, _, live) = whnf_of(&mutual, &[1, 2], 1, wide());
    assert_eq!(
        (cycle, live),
        (Err(G3Error::RecursiveUnfold { name: 1 }), 27)
    );
}

// B115-1: a table probe reads only the entry's u32 key (R 4); a found record is then read with its
// layouts. On a fresh account (an incremental helper fence over the tiny reducer's machine): the hit
// `record(id)` costs R 4 + |PlainInfo| + |DeclRec| and refuses one short at the found-record read;
// the miss `record(a)` costs R 4 and refuses one short at the probe.
#[test]
fn b115_1_probes_read_only_the_key() {
    use super::reduce::PlainInfo;
    use std::mem::size_of;
    let record = (size_of::<PlainInfo>() + size_of::<DeclRec>()) as u64;
    for (name, read, expected, vector) in [
        (1, 4 + record, None, [4, 4 + record, 8, 0, 0, 54]),
        (
            1,
            3 + record,
            Some((4, record, 3 + record)),
            [3, 4, 8, 0, 0, 54],
        ),
        (2, 4, None, [3, 4, 8, 0, 0, 54]),
        (2, 3, Some((0, 4, 3)), [2, 0, 0, 0, 0, 54]),
    ] {
        let (result, _, _) = with_machine(&tiny_reducer(), &[1], ample(), wide(), |machine, _| {
            let mut fresh = open(with(ample(), |l| l.read = read));
            let found = machine
                .record(name, &mut fresh)
                .map(|found| found.is_some());
            Ok((found, spend(&fresh), fresh.live()))
        });
        let (found, spent, live) = result.expect("the machine");
        match expected {
            None => assert_eq!(found, Ok(name == 1), "{name} {read}"),
            Some((accepted, denied, ceiling)) => assert_eq!(
                tuple(found.expect_err("one short")),
                (
                    CounterId::Read.code(),
                    accepted,
                    denied,
                    ceiling,
                    Event::G3ReduceDeclLookup
                )
            ),
        }
        assert_eq!((spent, live), (vector, 27), "{name} {read}");
    }
}

// B115-2: inserting `3` before the one stored `7` (spare capacity) moves one entry: the direct
// insertion reads and rewrites it and writes the new item, priced before it happens (W 2, R 4,
// O 8). The prefix is the account (W 2, A 54) and the first push (a 16-entry reserve W 2, A 128;
// its write W 1, O 4). Each refusal keeps the earlier push, debits nothing for the insertion and
// ends at live 27.
#[test]
fn b115_2_sorted_insertion_is_priced_before_it_happens() {
    use super::reduce::{Store, insert};
    let attempt = |limits: Limits| {
        let mut account = open(limits);
        let mut store = Store::<u32>::new();
        store.push(&mut account, 7).expect("first push");
        let inserted = insert(&mut store, 0, 3, &mut account);
        let items = store.as_slice().to_vec();
        let spent = spend(&account);
        store.release(&mut account);
        (inserted, items, spent, account.live())
    };
    let prefix = [5, 0, 0, 4, 0, 182];
    assert_eq!(
        attempt(with(ample(), |l| l.read = 4)),
        (Ok(()), vec![3, 7], [7, 4, 0, 12, 0, 182], 27)
    );
    let (inserted, items, spent, live) = attempt(with(ample(), |l| l.read = 3));
    assert_eq!(
        (tuple(inserted.expect_err("one short")), items, spent, live),
        (
            (CounterId::Read.code(), 0, 4, 3, Event::G3ReduceDeclLookup),
            vec![7],
            prefix,
            27
        )
    );
    let (inserted, items, spent, live) = attempt(with(ample(), |l| l.output = 11));
    assert_eq!(
        (tuple(inserted.expect_err("one short")), items, spent, live),
        (
            (
                CounterId::Output.code(),
                4,
                8,
                11,
                Event::G3ReduceDeclLookup
            ),
            vec![7],
            prefix,
            27
        )
    );
}

// B115-4: a bound-variable index whose link count (`u64::MAX`) or byte product (`2^62 - 1`, at any
// link layout of at least 4 bytes) overflows is a typed `LooseVariable`, refused before the lookup
// event and before any link is read: both runs keep the same account prefix, after one typed beta.
#[test]
fn b115_4_overflowing_variable_indices_refuse_typed() {
    let maximal = whnf_of(&tiny_beta(1, &u64::MAX.to_string()), &[], 4, wide());
    let product = whnf_of(
        &tiny_beta(1, &((1_u64 << 62) - 1).to_string()),
        &[],
        4,
        wide(),
    );
    assert_eq!(
        (maximal.0.clone(), maximal.2),
        (Err(G3Error::LooseVariable { index: u64::MAX }), 27)
    );
    assert_eq!(
        (product.0.clone(), product.2),
        (
            Err(G3Error::LooseVariable {
                index: (1 << 62) - 1
            }),
            27
        )
    );
    assert_eq!(maximal.1, product.1, "neither lookup was charged or read");
}

// ---- P2 R2: helper qualifiers, the source-bound census, complete schemas, provenance and the
// B125 account seams --------------------------------------------------------------------------

// C159-1: a selected helper's body is interpreted only as a safe, non-opaque definition. After the
// unchanged baseline, Monoid.toSemigroup (line 11708) made unsafe, partial or opaque, with its type,
// body and arguments unchanged, refuses `HelperMismatch` at helper 0 before its body is used.
#[test]
fn c159_1_selected_helper_qualifiers_refuse() {
    for (from, to) in [
        ("\"safety\":\"safe\"", "\"safety\":\"unsafe\""),
        ("\"safety\":\"safe\"", "\"safety\":\"partial\""),
        ("\"hints\":\"abbrev\"", "\"hints\":\"opaque\""),
    ] {
        let input = edit_line(11708, from, to);
        assert_eq!(
            extraction_error(&input),
            G3Error::HelperMismatch {
                item: helper_item(0, 0xFF)
            },
            "{to}"
        );
    }
}

// C159-2: a census is bound to the source it was derived from. The same source with Mul's type
// record claiming one index (line 56) refuses in its own census (`ProfileSchemaMismatch` at the
// first selected item); the baseline's census handed to that changed source's extraction refuses
// `CensusSourceMismatch` before any extraction work (the crossed pair). The baseline itself
// extracts (`g01_g02_extracted_cores_equal_the_independent_reference`).
#[test]
fn c159_2_census_is_bound_to_its_source() {
    let changed = edit_line(
        56,
        "\"name\":1,\"numIndices\":0",
        "\"name\":1,\"numIndices\":1",
    );
    let mut account = open(ample());
    let source = source::admit(&changed, &wide(), &mut account).expect("admit");
    assert_eq!(
        census::derive(&source, &wide(), &mut account).map(|census| census.release(&mut account)),
        Err(G3Error::ProfileSchemaMismatch { item: 0 })
    );
    let baseline = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&baseline, &wide(), &mut account).expect("census");
    assert_eq!(census.source(), baseline.anchor());
    assert_eq!(
        translate::extract(&source, &census, &wide(), &mut account)
            .map(|extraction| extraction.release(&mut account)),
        Err(G3Error::CensusSourceMismatch)
    );
    census.release(&mut account);
    baseline.release(&mut account);
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// C159-3: complete schemas. After the unchanged baseline each one-record change reaches its own
// rule: the npow_zero wrapper's statement replaced by the toNPow dictionary itself (line 11375) is
// not a proposition of the profile's schema (`ProfileSchemaMismatch` at Monoid#6); NPow's field
// domain `Nat` made the carrier (line 683) breaks NPow's field shape (at NPow#0); Semigroup's third
// law binder made implicit (line 252) is not an ordinary law variable (`LawShape` at Semigroup#1);
// Mul's recursor claiming the K rule (line 56) breaks Mul's block schema.
#[test]
fn c159_3_field_schemas_retained_statements_and_law_modes_refuse() {
    let statement = edit_line(11375, "\"arg\":9122", "\"arg\":2");
    assert_eq!(
        extraction_error(&statement),
        G3Error::ProfileSchemaMismatch { item: item(5, 6) }
    );
    let shape = edit_line(683, "\"type\":300", "\"type\":2");
    assert_eq!(
        extraction_error(&shape),
        G3Error::ProfileSchemaMismatch { item: item(2, 0) }
    );
    let mode = edit_line(
        252,
        "\"binderInfo\":\"default\"",
        "\"binderInfo\":\"implicit\"",
    );
    assert_eq!(
        extraction_error(&mode),
        G3Error::LawShape { item: item(3, 1) }
    );
    let recursor = edit_line(56, "\"k\":false", "\"k\":true");
    assert_eq!(
        extraction_error(&recursor),
        G3Error::ProfileSchemaMismatch {
            item: item(0, 0xFF)
        }
    );
}

/// `f : T -> T := fun k => k`, `i : T := fun y => y` and `K : T := fun x => f i x`, with
/// `S = Sort 1` and `T = Pi (x : S), S`; expression 14 is `f K (Sort 0)`.
fn tiny_closure_origin() -> Vec<u8> {
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"f\"}}",
        "{\"in\":2,\"str\":{\"pre\":0,\"str\":\"i\"}}",
        "{\"in\":3,\"str\":{\"pre\":0,\"str\":\"K\"}}",
        "{\"in\":4,\"str\":{\"pre\":0,\"str\":\"x\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":1}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":1,\"name\":4,\"type\":1},\"ie\":2}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":2,\"name\":4,\"type\":2},\"ie\":3}",
        "{\"ie\":4,\"bvar\":0}",
        "{\"ie\":5,\"lam\":{\"binderInfo\":\"default\",\"body\":4,\"name\":4,\"type\":2}}",
        "{\"ie\":6,\"lam\":{\"binderInfo\":\"default\",\"body\":4,\"name\":4,\"type\":1}}",
        "{\"ie\":7,\"const\":{\"name\":1,\"us\":[]}}",
        "{\"ie\":8,\"const\":{\"name\":2,\"us\":[]}}",
        "{\"ie\":9,\"app\":{\"arg\":8,\"fn\":7}}",
        "{\"ie\":10,\"app\":{\"arg\":4,\"fn\":9}}",
        "{\"ie\":11,\"lam\":{\"binderInfo\":\"default\",\"body\":10,\"name\":4,\"type\":1}}",
        "{\"ie\":12,\"const\":{\"name\":3,\"us\":[]}}",
        "{\"ie\":13,\"app\":{\"arg\":12,\"fn\":7}}",
        "{\"ie\":14,\"app\":{\"arg\":0,\"fn\":13}}",
        "{\"def\":{\"all\":[1],\"hints\":\"abbrev\",\"levelParams\":[],\"name\":1,\"safety\":\"safe\",\"type\":3,\"value\":5}}",
        "{\"def\":{\"all\":[2],\"hints\":\"abbrev\",\"levelParams\":[],\"name\":2,\"safety\":\"safe\",\"type\":2,\"value\":6}}",
        "{\"def\":{\"all\":[3],\"hints\":\"abbrev\",\"levelParams\":[],\"name\":3,\"safety\":\"safe\",\"type\":2,\"value\":11}}",
    ])
}

// C159-4: provenance through closure opening. `f K (Sort 0)` unfolds f (whose body has no f), then
// K, whose body creates a new `f` head: it descends from K's expansion, not from f's, so the second
// unfolding of f is finite (R1 refused it as recursion). Operands from the ledger, not a run: 8
// steps (delta f, beta k, delta K, beta x, delta f, beta k, delta i, beta y), the last a beta; the
// second f and i each have a provenance chain of length 1 (K's expansion), so delta depth 2. Steps
// 8 fit and 7 refuse at `G3ReduceBeta`; delta depth 2 fits and 1 refuses at `G3ReduceActiveCheck`.
#[test]
fn c159_4_closure_origin_repeats_are_finite() {
    use super::reduce::Val;
    use master_graph_types::composition::ExternalBound as B;
    let input = tiny_closure_origin();
    let (normal, _, live) = whnf_of(&input, &[1, 2, 3], 14, wide());
    assert!(matches!(normal, Ok(Val::Sort(_))), "{normal:?}");
    assert_eq!(live, 27);
    let cases: [(B, u64, fn(&mut G3Limits, u64), Event); 2] = [
        (
            B::ReductionSteps,
            8,
            |l, v| l.reduction_steps = v,
            Event::G3ReduceBeta,
        ),
        (
            B::DeltaDepth,
            2,
            |l, v| l.delta_depth = v,
            Event::G3ReduceActiveCheck,
        ),
    ];
    for (bound, value, set, event) in cases {
        let (exact, _, live) = whnf_of(&input, &[1, 2, 3], 14, with(wide(), |l| set(l, value)));
        assert!(
            matches!(exact, Ok(Val::Sort(_))),
            "{bound:?} exact: {exact:?}"
        );
        assert_eq!(live, 27);
        let (short, _, live) = whnf_of(&input, &[1, 2, 3], 14, with(wide(), |l| set(l, value - 1)));
        assert_eq!(
            (tuple(short.expect_err("one short")), live),
            ((bound.code(), 0, value, value - 1, event), 27),
            "{bound:?}"
        );
    }
}

// C159-5: the level-equality bound on its own. Two separately built chains of 65 successors of zero
// (built without descending) compared by `same_level` descend 66 times (65 successors and the
// zeros): 66 fits, 65 refuses at `G3ReduceUniverseVisit`.
#[test]
fn c159_5_level_equality_is_depth_bounded() {
    use super::reduce::Lvl;
    use master_graph_types::composition::ExternalBound as B;
    let compare = |depth: u64| {
        with_machine(
            &tiny_reducer(),
            &[],
            ample(),
            with(wide(), |l| l.expression_depth = depth),
            |machine, account| {
                let mut chains = [0_u32; 2];
                for chain in &mut chains {
                    let mut level = machine.new_level(account, Lvl::Zero)?;
                    for _ in 0..65 {
                        level = machine.new_level(account, Lvl::Succ(level))?;
                    }
                    *chain = level;
                }
                machine.same_level(account, chains[0], chains[1])
            },
        )
    };
    let (equal, _, live) = compare(66);
    assert_eq!((equal, live), (Ok(true), 27));
    let (short, _, live) = compare(65);
    assert_eq!(
        (tuple(short.expect_err("one short")), live),
        (
            (
                B::ExpressionDepth.code(),
                0,
                66,
                65,
                Event::G3ReduceUniverseVisit
            ),
            27
        )
    );
}

// C159-5, G08's same-typed foreign receiver. Within the selected capture no well-typed foreign
// receiver can be written: every `Monoid M` term a selected body can name is its own receiver or a
// binder that the shape rules refuse first, and a new constant changes the census. So the root
// rule is reached directly: two receivers of one type (tokens 1 and 2); the stuck path `r2.9#1.7#0`
// classified for token 1 refuses `ReceiverMismatch` at its root, and for token 2 gives the path. On
// a fresh account the classification reads the three values and charges the two path elements
// (each W 1, R |Val|), then compares the root complete (W 1, C 2|Local|): exact and one short.
#[test]
fn c159_5_a_typed_foreign_receiver_refuses_at_its_root() {
    use super::reduce::{EMPTY, Local, Val};
    use std::mem::size_of;
    let local = size_of::<Local>() as u64;
    let val = size_of::<Val>() as u64;
    let classify = |token: u32, compare: u64| {
        let (result, _, _) =
            with_machine(&tiny_reducer(), &[], ample(), wide(), |machine, account| {
                let ty = machine.eval(account, 0, EMPTY, EMPTY)?;
                machine.local(account, Local::Receiver(1), ty)?;
                let foreign = machine.local(account, Local::Receiver(2), ty)?;
                let inner = machine.project(account, 9, 1, foreign)?;
                let path = machine.project(account, 7, 0, inner)?;
                let mut fresh = open(with(ample(), |l| l.compare = compare));
                let mut peak = 0;
                let found = translate::receiver_path(
                    machine,
                    &mut fresh,
                    u64::MAX,
                    &mut peak,
                    path,
                    Local::Receiver(token),
                    0x77,
                );
                Ok((found, spend(&fresh), fresh.live(), peak))
            });
        result.expect("the machine")
    };
    assert_eq!(
        classify(2, 2 * local),
        (
            Ok([(9, 1), (7, 0)]),
            [8, 5 * val, 2 * local, 0, 0, 54],
            27,
            2
        )
    );
    assert_eq!(
        classify(1, 2 * local),
        (
            Err(G3Error::ReceiverMismatch { item: 0x77 }),
            [8, 5 * val, 2 * local, 0, 0, 54],
            27,
            2
        )
    );
    let (short, spent, live, _) = classify(1, 2 * local - 1);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                0,
                2 * local,
                2 * local - 1,
                Event::G3TranslateTerm
            ),
            [7, 5 * val, 0, 0, 0, 54],
            27
        )
    );
}

// B125-1: each scoped-local probe pays its complete key comparison (C 2|Local|) with its read. Two
// locals registered (Carrier(1), then Receiver(1)); inferring the receiver's neutral on a fresh
// account scans both: one miss, then the hit. Exact C 4|Local| infers its type after a depth visit,
// the value read and the two probes; one short refuses at the hit's probe with the miss kept.
#[test]
fn b125_1_scoped_local_probes_price_their_comparisons() {
    use super::reduce::{EMPTY, Local, Typed, Val};
    use std::mem::size_of;
    let local = size_of::<Local>() as u64;
    let typed = size_of::<Typed>() as u64;
    let val = size_of::<Val>() as u64;
    let infer = |compare: u64| {
        let (result, _, _) =
            with_machine(&tiny_reducer(), &[], ample(), wide(), |machine, account| {
                let ty = machine.eval(account, 0, EMPTY, EMPTY)?;
                machine.local(account, Local::Carrier(1), ty)?;
                let receiver = machine.local(account, Local::Receiver(1), ty)?;
                let mut fresh = open(with(ample(), |l| l.compare = compare));
                let found = machine.infer(&mut fresh, receiver).map(|found| found == ty);
                Ok((found, spend(&fresh), fresh.live()))
            });
        result.expect("the machine")
    };
    assert_eq!(
        infer(4 * local),
        (Ok(true), [6, val + 2 * typed, 4 * local, 0, 0, 54], 27)
    );
    let (short, spent, live) = infer(4 * local - 1);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                2 * local,
                2 * local,
                4 * local - 1,
                Event::G3ReduceEnvLookup
            ),
            [5, val + typed, 2 * local, 0, 0, 54],
            27
        )
    );
}

// B125-1: the retained-field rule's receiver equality is priced complete. `mentions` of the stuck
// projection `r.7#5` for field 7#5 of local r, on a fresh account: a depth visit, the value read, the
// name and field comparison (C 4 + 4 + 8 + 8), the structure's value read and its comparison with
// the receiver local (C 2|Val|). Exact C 24 + 2|Val| finds the mention; one short refuses at the
// value comparison with the scalar comparison kept.
#[test]
fn b125_1_retained_receiver_equality_is_priced() {
    use super::reduce::{EMPTY, Local, Val};
    use std::mem::size_of;
    let val = size_of::<Val>() as u64;
    let mentions = |compare: u64| {
        let (result, _, _) =
            with_machine(&tiny_reducer(), &[], ample(), wide(), |machine, account| {
                let ty = machine.eval(account, 0, EMPTY, EMPTY)?;
                let receiver = machine.local(account, Local::Receiver(1), ty)?;
                let projection = machine.project(account, 7, 5, receiver)?;
                let mut fresh = open(with(ample(), |l| l.compare = compare));
                let found = machine.mentions(&mut fresh, projection, 7, 5, Local::Receiver(1));
                Ok((found, spend(&fresh), fresh.live()))
            });
        result.expect("the machine")
    };
    assert_eq!(
        mentions(24 + 2 * val),
        (Ok(true), [7, 2 * val, 24 + 2 * val, 0, 0, 54], 27)
    );
    let (short, spent, live) = mentions(23 + 2 * val);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                24,
                2 * val,
                23 + 2 * val,
                Event::G3ReduceTermVisit
            ),
            [6, 2 * val, 24, 0, 0, 54],
            27
        )
    );
}

/// A one-field structure `T : Sort 2` with `T.mk : Pi (x : Sort 1), T` and its recursor;
/// expression 7 is `(T.mk (Sort 0)).0`.
fn tiny_structure() -> Vec<u8> {
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"T\"}}",
        "{\"in\":2,\"str\":{\"pre\":1,\"str\":\"mk\"}}",
        "{\"in\":3,\"str\":{\"pre\":1,\"str\":\"rec\"}}",
        "{\"in\":4,\"str\":{\"pre\":0,\"str\":\"x\"}}",
        "{\"il\":1,\"succ\":0}",
        "{\"il\":2,\"succ\":1}",
        "{\"ie\":0,\"sort\":0}",
        "{\"ie\":1,\"sort\":1}",
        "{\"ie\":2,\"sort\":2}",
        "{\"ie\":3,\"const\":{\"name\":1,\"us\":[]}}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":3,\"name\":4,\"type\":1},\"ie\":4}",
        "{\"ie\":5,\"const\":{\"name\":2,\"us\":[]}}",
        "{\"ie\":6,\"app\":{\"arg\":0,\"fn\":5}}",
        "{\"ie\":7,\"proj\":{\"idx\":0,\"struct\":6,\"typeName\":1}}",
        "{\"inductive\":{\"ctors\":[{\"cidx\":0,\"induct\":1,\"isUnsafe\":false,\"levelParams\":[],\"name\":2,\"numFields\":1,\"numParams\":0,\"type\":4}],\"recs\":[{\"all\":[1],\"isUnsafe\":false,\"k\":false,\"levelParams\":[],\"name\":3,\"numIndices\":0,\"numMinors\":1,\"numMotives\":1,\"numParams\":0,\"rules\":[{\"ctor\":2,\"nfields\":1,\"rhs\":0}],\"type\":0}],\"types\":[{\"all\":[1],\"ctors\":[2],\"isRec\":false,\"isReflexive\":false,\"isUnsafe\":false,\"levelParams\":[],\"name\":1,\"numIndices\":0,\"numNested\":0,\"numParams\":0,\"type\":2}]}}",
    ])
}

/// Evaluates expression 7 of `tiny_structure` once on the machine's own account (so every store has
/// grown), then again on a fresh account with `compare` as its Compare limit. Returns the second
/// result (the projected value, read on the machine's account), the fresh vector and live bytes.
fn project_tiny(compare: u64) -> (Result<super::reduce::Val, G3Error>, [u64; 6], u64) {
    use super::reduce::EMPTY;
    let (result, _, _) = with_machine(
        &tiny_structure(),
        &[],
        ample(),
        wide(),
        |machine, account| {
            machine.eval(account, 7, EMPTY, EMPTY)?;
            let mut fresh = open(with(ample(), |l| l.compare = compare));
            let projected = machine.eval(&mut fresh, 7, EMPTY, EMPTY);
            let (spent, live) = (spend(&fresh), fresh.live());
            let value = match projected {
                Ok(value) => Ok(machine.value(account, value)?),
                Err(error) => Err(error),
            };
            Ok((value, spent, live))
        },
    );
    result.expect("the machine")
}

// B125-1: projection-iota prices its complete shape predicates (C 4 + 4 + 4 + 4 + 8 + 8 + 8 + 8 =
// 48) and, after typing the constructor application, its result-name comparison (C 8), each before
// it. On `(T.mk (Sort 0)).0`, from the ledger (E = |ExprRec|, V = |Val|, L = |Lvl|): before the
// shape the fresh account has paid the constant's typing probe (C 8) and the constructor probe
// (C 8): W 28, R 4E + |TypeInfo| + |LevelRec| + 3V + 12 + |CtorInfo|, O 3V + L + 16. C 63 refuses
// the shape; C 64 grants it and refuses next at the constructor-type probe of the inference. The
// inference then pays its probes (8, then 16 for `T`), the Sort equality (2V) and two level
// comparisons (4L): C 95 + 2V + 4L refuses the result-name comparison after W 83,
// R 7E + 3|TypeInfo| + 3|LevelRec| + 16V + 36 + |CtorInfo| + 4L, O 7V + 4L + 32 + |EnvLink|;
// C 96 + 2V + 4L projects `Sort 0`.
#[test]
fn b125_1_iota_prices_its_shape_and_result_name() {
    use super::reduce::{CtorInfo, EnvLink, Lvl, TypeInfo, Val};
    use std::mem::size_of;
    let e = size_of::<ExprRec>() as u64;
    let v = size_of::<Val>() as u64;
    let l = size_of::<Lvl>() as u64;
    let ti = size_of::<TypeInfo>() as u64;
    let ci = size_of::<CtorInfo>() as u64;
    let lr = size_of::<LevelRec>() as u64;
    let el = size_of::<EnvLink>() as u64;
    let r1 = 4 * e + ti + lr + 3 * v + 12 + ci;
    let o1 = 3 * v + l + 16;
    let (shape, spent, live) = project_tiny(63);
    assert_eq!(
        (tuple(shape.expect_err("one short")), spent, live),
        (
            (CounterId::Compare.code(), 16, 48, 63, Event::G3ReduceIota),
            [28, r1, 16, o1, 0, 54],
            27
        )
    );
    let (next, spent, live) = project_tiny(64);
    assert_eq!(
        (tuple(next.expect_err("the next probe")), spent, live),
        (
            (
                CounterId::Compare.code(),
                64,
                8,
                64,
                Event::G3ReduceDeclLookup
            ),
            [31, r1 + v, 64, o1, 0, 54],
            27
        )
    );
    let before = 88 + 2 * v + 4 * l;
    let (result, spent, live) = project_tiny(before + 7);
    assert_eq!(
        (tuple(result.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                before,
                8,
                before + 7,
                Event::G3ReduceIota
            ),
            [
                83,
                7 * e + 3 * ti + 3 * lr + 16 * v + 36 + ci + 4 * l,
                before,
                7 * v + 4 * l + 32 + el,
                0,
                54
            ],
            27
        )
    );
    let (projected, spent, live) = project_tiny(before + 8);
    assert!(matches!(projected, Ok(Val::Sort(_))), "{projected:?}");
    assert_eq!((spent[2], live), (before + 8, 27));
}

/// A three-binder chain `Pi {a : Sort 0} [a : Sort 0] (a : Sort 0), Sort 0`: expression 3.
fn tiny_binders() -> Vec<u8> {
    tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"a\"}}",
        "{\"ie\":0,\"sort\":0}",
        "{\"forallE\":{\"binderInfo\":\"default\",\"body\":0,\"name\":1,\"type\":0},\"ie\":1}",
        "{\"forallE\":{\"binderInfo\":\"instImplicit\",\"body\":1,\"name\":1,\"type\":0},\"ie\":2}",
        "{\"forallE\":{\"binderInfo\":\"implicit\",\"body\":2,\"name\":1,\"type\":0},\"ie\":3}",
    ])
}

// B125-2: a kept binder entry is written once. Its vector's capacity is reserved by the caller
// (no write); each binder is read and its mode compared (W 1, R |ExprRec|, C 2|Binder|), then its
// entry written (W 1, O |(u32, Binder)| = B). On the three-binder chain, a fresh account: O 3B keeps
// all three; O 3B - 1 refuses the third write with two entries kept. A mode other than the
// profile's refuses at that binder before its write.
#[test]
fn b125_2_kept_binders_pay_one_write_each() {
    use super::source::Binder::{Default as Explicit, Implicit, InstImplicit};
    use std::mem::size_of;
    let e = size_of::<ExprRec>() as u64;
    let b = size_of::<(u32, Binder)>() as u64;
    let c = 2 * size_of::<Binder>() as u64;
    let mut owner = open(ample());
    let bytes = tiny_binders();
    let source = source::admit(&bytes, &wide(), &mut owner).expect("admit");
    let walk = |output: u64, modes: &[(Binder, u32)]| {
        let mut account = open(with(ample(), |l| l.output = output));
        let mut kept = Vec::with_capacity(3);
        let result =
            translate::constructor_binders(&source, &mut account, 3, modes, Some(&mut kept));
        (result, kept, spend(&account), account.live())
    };
    let modes = [(Implicit, 1), (InstImplicit, 2), (Explicit, 3)];
    assert_eq!(
        walk(3 * b, &modes),
        (
            Ok(()),
            vec![(1, Implicit), (1, InstImplicit), (1, Explicit)],
            [8, 3 * e, 3 * c, 3 * b, 0, 54],
            27
        )
    );
    let (result, kept, spent, live) = walk(3 * b - 1, &modes);
    assert_eq!(
        (
            tuple(result.expect_err("one short")),
            kept.len(),
            spent,
            live
        ),
        (
            (
                CounterId::Output.code(),
                2 * b,
                b,
                3 * b - 1,
                Event::G3TranslateTelescope
            ),
            2,
            [7, 3 * e, 3 * c, 2 * b, 0, 54],
            27
        )
    );
    let (result, kept, _, _) = walk(3 * b, &[(Implicit, 1), (Explicit, 2), (Explicit, 3)]);
    assert_eq!(
        (result, kept.len()),
        (Err(G3Error::ProfileSchemaMismatch { item: 2 }), 1)
    );
    source.release(&mut owner);
    assert_eq!(owner.live(), 27);
}

// B125-3: the translator's own vector reads, as independent fences on fresh accounts. A slot-list
// entry is read with its layout (W 1, R 4) before it; the path search reads each candidate whole
// and compares its four key fields complete (W 1, R |OperationSlot|, C 48) before it, stopping at
// the match. Exact and one short for both, with the miss path searching every candidate.
#[test]
fn b125_3_slot_reads_and_path_candidates_are_priced() {
    use super::translate::OperationSlot;
    use std::mem::size_of;
    let items = [7_u32, 9];
    let mut account = open(with(ample(), |l| l.read = 4));
    assert_eq!(
        translate::entry(&mut account, &items, 1, G3Error::EntranceInvariant).copied(),
        Ok(9)
    );
    assert_eq!(spend(&account), [3, 4, 0, 0, 0, 54]);
    let mut account = open(with(ample(), |l| l.read = 3));
    assert_eq!(
        tuple(
            translate::entry(&mut account, &items, 1, G3Error::EntranceInvariant)
                .copied()
                .expect_err("one short")
        ),
        (
            CounterId::Read.code(),
            0,
            4,
            3,
            Event::G3TranslateFieldCheck
        )
    );
    assert_eq!(spend(&account), [2, 0, 0, 0, 0, 54]);
    let s = size_of::<OperationSlot>() as u64;
    let operations = [
        OperationSlot {
            class: 1,
            field: 0,
            dictionary: 2,
            dictionary_field: 0,
            arity: 2,
        },
        OperationSlot {
            class: 1,
            field: 1,
            dictionary: 3,
            dictionary_field: 0,
            arity: 0,
        },
    ];
    let search = |compare: u64, path: [(u32, u64); 2]| {
        let mut account = open(with(ample(), |l| l.compare = compare));
        let found = translate::slot_of(&mut account, &operations, path);
        (found, spend(&account), account.live())
    };
    assert_eq!(
        search(96, [(1, 1), (3, 0)]),
        (Ok(Some(1)), [4, 2 * s, 96, 0, 0, 54], 27)
    );
    assert_eq!(
        search(96, [(1, 2), (3, 0)]),
        (Ok(None), [4, 2 * s, 96, 0, 0, 54], 27)
    );
    let (short, spent, live) = search(95, [(1, 1), (3, 0)]);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                48,
                48,
                95,
                Event::G3TranslateTerm
            ),
            [3, s, 48, 0, 0, 54],
            27
        )
    );
}

/// A one-operation unit-free law `x * y = y * x` with output slot 3.
fn small_law() -> translate::Law {
    translate::Law {
        template: LawTemplate {
            universe_parameters: 1,
            sorts: vec![Universe::Param(0)],
            operations: vec![Signature {
                arguments: vec![0, 0],
                result: 0,
                convention: Convention::Curried,
            }],
            variables: vec![0, 0],
            left: Term::App(0, vec![Term::Var(0), Term::Var(1)]),
            right: Term::App(0, vec![Term::Var(1), Term::Var(0)]),
        },
        slots: vec![3],
    }
}

// B125-3: a law comparison sizes both laws (each: the law and signature records, then its six term
// nodes, W 8, R |Law| + |Signature| + 6|Term|) and then rereads and compares both complete laws
// (W 1, R and C 2b, b = |Law| + |Universe| + 12 + |Signature| + 8 + 6|Term|). Exact C 2b compares;
// one short refuses the comparison with both sizing walks kept and no comparison reread.
#[test]
fn b125_3_law_sizing_then_comparison_rereads_are_priced() {
    use std::mem::size_of;
    let law = size_of::<translate::Law>() as u64;
    let signature = size_of::<Signature>() as u64;
    let term = size_of::<Term>() as u64;
    let universe = size_of::<Universe>() as u64;
    let b = law + universe + 12 + signature + 8 + 6 * term;
    let sizing = law + signature + 6 * term;
    let (left, right) = (small_law(), small_law());
    let mut account = open(with(ample(), |l| l.compare = 2 * b));
    assert_eq!(translate::compare_laws(&mut account, &left, &right), Ok(()));
    assert_eq!(spend(&account), [19, 2 * sizing + 2 * b, 2 * b, 0, 0, 54]);
    let mut account = open(with(ample(), |l| l.compare = 2 * b - 1));
    assert_eq!(
        (
            tuple(translate::compare_laws(&mut account, &left, &right).expect_err("one short")),
            spend(&account)
        ),
        (
            (
                CounterId::Compare.code(),
                0,
                2 * b,
                2 * b - 1,
                Event::G3TranslateFieldCheck
            ),
            [18, 2 * sizing, 0, 0, 0, 54]
        )
    );
}

// B125-3 and B128-5: owning moves are paid before the first. Renumbering `5(x, 5(y))` with slot
// list [5]: each node is read and rewritten (W 1, R and O |Term| = T); each application probes the
// slot list (W 1, R 4, C 8 per compared entry, stopping at its slot), reserves only its children's
// capacity (W 2, A 2n, L n, n = its children's bytes; each child's own rewrite writes it) and pays
// every child's move (W k, R n) before the first. Exact: W 15, R 7T + 8, C 16, O 4T, A 54 + 6T.
// Read 3T + 3 refuses the root's move precharge with no child renumbered. A slot absent from [5, 6]
// refuses after both probes; C 7 refuses the first probe. Moving two laws out for emission pays
// W 2, R 2|Law| first; one short moves none.
#[test]
fn b125_3_owning_moves_are_paid_before_the_first() {
    use std::mem::size_of;
    let t = size_of::<Term>() as u64;
    let term = || Term::App(5, vec![Term::Var(0), Term::App(5, vec![Term::Var(1)])]);
    let mut account = open(ample());
    let mut held = 0;
    assert_eq!(
        translate::renumber(&mut account, &mut held, term(), &[5]),
        Ok(Term::App(
            0,
            vec![Term::Var(0), Term::App(0, vec![Term::Var(1)])]
        ))
    );
    assert_eq!(
        (spend(&account), held),
        ([15, 7 * t + 8, 16, 4 * t, 0, 54 + 6 * t], 3 * t)
    );
    account.release(held);
    assert_eq!(account.live(), 27);
    let mut account = open(with(ample(), |l| l.read = 3 * t + 3));
    let mut held = 0;
    assert_eq!(
        (
            tuple(
                translate::renumber(&mut account, &mut held, term(), &[5]).expect_err("one short")
            ),
            spend(&account),
            held
        ),
        (
            (
                CounterId::Read.code(),
                t + 4,
                2 * t,
                3 * t + 3,
                Event::G3TranslateWrite
            ),
            [6, t + 4, 8, t, 0, 54 + 4 * t],
            2 * t
        )
    );
    account.release(held);
    assert_eq!(account.live(), 27);
    let mut account = open(ample());
    let mut held = 0;
    assert_eq!(
        (
            translate::renumber(
                &mut account,
                &mut held,
                Term::App(7, vec![Term::Var(0)]),
                &[5, 6]
            ),
            spend(&account),
            held
        ),
        (Err(G3Error::EntranceInvariant), [5, t + 8, 16, t, 0, 54], 0)
    );
    let mut account = open(with(ample(), |l| l.compare = 7));
    let mut held = 0;
    assert_eq!(
        (
            tuple(
                translate::renumber(&mut account, &mut held, term(), &[5]).expect_err("one short")
            ),
            spend(&account),
            held
        ),
        (
            (
                CounterId::Compare.code(),
                0,
                8,
                7,
                Event::G3TranslateFieldCheck
            ),
            [3, t, 0, t, 0, 54],
            0
        )
    );
    let law = size_of::<translate::Law>() as u64;
    let mut account = open(with(ample(), |l| l.read = 2 * law));
    let moved =
        translate::take_laws(&mut account, vec![small_law(), small_law()]).map(Iterator::count);
    assert_eq!((moved, spend(&account)), (Ok(2), [4, 2 * law, 0, 0, 0, 54]));
    let mut account = open(with(ample(), |l| l.read = 2 * law - 1));
    let moved =
        translate::take_laws(&mut account, vec![small_law(), small_law()]).map(Iterator::count);
    assert_eq!(
        (tuple(moved.expect_err("one short")), spend(&account)),
        (
            (
                CounterId::Read.code(),
                0,
                2 * law,
                2 * law - 1,
                Event::G3TranslateFieldCheck
            ),
            [2, 0, 0, 0, 0, 54]
        )
    );
}

// ---- P2 R3: the declaring block's own constructor member (C162-1) ----------------------------

/// The byte range of the complete `"ctors":[...]` array on one capture line.
fn ctors_array(line: &str) -> std::ops::Range<usize> {
    let start = line.find("\"ctors\":[").expect("a constructor array") + "\"ctors\":".len();
    let mut depth = 0;
    for (at, byte) in line.bytes().enumerate().skip(start) {
        match byte {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return start..at + 1;
                }
            }
            _ => {}
        }
    }
    panic!("an unbalanced constructor array");
}

/// C162's witness pair. Mul's declaration (line 56) is moved to just after One's (line 379), so
/// every reference it makes is still to an earlier record. With `swap`, the two declarations'
/// complete constructor arrays are exchanged first: each block then holds the other class's
/// constructor, while every constructor, type and recursor record is otherwise unchanged and both
/// constructors stay globally present by name.
fn relocated_mul(swap: bool) -> Vec<u8> {
    let text = std::str::from_utf8(CAPTURE).expect("UTF-8");
    let mut lines: Vec<String> = text.split_inclusive('\n').map(str::to_owned).collect();
    assert!(lines[55].contains("\"inductive\"") && lines[378].contains("\"inductive\""));
    if swap {
        let (mul, one) = (ctors_array(&lines[55]), ctors_array(&lines[378]));
        let (mul_ctors, one_ctors) = (
            lines[55][mul.clone()].to_owned(),
            lines[378][one.clone()].to_owned(),
        );
        lines[55].replace_range(mul, &one_ctors);
        lines[378].replace_range(one, &mul_ctors);
    }
    let moved = lines.remove(55);
    lines.insert(378, moved);
    lines.concat().into_bytes()
}

// C162-1: a selected class's declaring block must hold the selected constructor itself. C162's
// companion baseline (Mul's declaration moved after One's; byte-equal to the reviewer's
// `reordered-baseline.ndjson`) still extracts. The paired swap of Mul's and One's constructor
// arrays, then the same move (byte-equal to `paired-ctor-swap.ndjson`, SHA-256 `705e4aeb…`), keeps
// one type, one constructor and one recursor in each block and both constructors' records intact,
// and refuses at Mul's block, `ProfileSchemaMismatch` at item (0, 0xFF), before any output.
#[test]
fn c162_1_a_declaring_block_holds_its_selected_constructor() {
    let baseline = relocated_mul(false);
    let mut account = open(ample());
    let source = source::admit(&baseline, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    translate::extract(&source, &census, &wide(), &mut account)
        .expect("the relocated baseline extracts")
        .release(&mut account);
    census.release(&mut account);
    source.release(&mut account);
    assert_eq!(account.live(), 27);
    assert_eq!(
        extraction_error(&relocated_mul(true)),
        G3Error::ProfileSchemaMismatch {
            item: item(0, 0xFF)
        }
    );
}

// C162-1, priced from independent operands: the member check reads the block's constructor record
// (R |CtorRec|) and compares every field complete on both sides, C 90 = 2 x (name 4, inductive 4,
// type 4, index 8, parameters 8, fields 8, universe-parameter span 8, unsafe flag 1). On a fresh
// account (W 2, A 54): Mul's block against Mul.mk fits at C 90 exactly; against One.mk it refuses
// `ProfileSchemaMismatch` after the same charge; at C 89 it refuses the charge with nothing
// debited.
#[test]
fn c162_1_the_block_member_check_is_priced() {
    use super::reduce::CtorInfo;
    use super::source::CtorRec;
    use std::mem::size_of;
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let name = |path: &[&[u8]], account: &mut Account| {
        source
            .find_path(account, path)
            .expect("lookup")
            .expect("the name")
    };
    let (mul, mul_mk, one_mk) = (
        name(&[b"Mul"], &mut account),
        name(&[b"Mul", b"mk"], &mut account),
        name(&[b"One", b"mk"], &mut account),
    );
    let info = |ctor: u32| {
        let c = *source
            .ctors()
            .iter()
            .find(|record| record.name == ctor)
            .expect("the constructor record");
        CtorInfo {
            name: c.name,
            induct: c.induct,
            num_params: c.num_params,
            num_fields: c.num_fields,
            level_count: c.level_params.len,
            ty: c.ty,
            level_params: c.level_params,
            is_unsafe: c.is_unsafe,
        }
    };
    let ctors = source
        .decls()
        .iter()
        .find_map(|record| match *record {
            DeclRec::Inductive { types, ctors, .. }
                if source.types()[types.start as usize].name == mul =>
            {
                Some(ctors)
            }
            _ => None,
        })
        .expect("Mul's declaring block");
    let compare = 2 * (4 + 4 + 4 + 8 + 8 + 8 + 8 + 1);
    assert_eq!(compare, 90);
    let r = size_of::<CtorRec>() as u64;
    let at = item(0, 0xFF);
    let check = |limit: u64, ctor: u32| {
        let mut fresh = open(with(ample(), |l| l.compare = limit));
        let result = translate::block_member(&source, &mut fresh, ctors, &info(ctor), at);
        (result, spend(&fresh), fresh.live())
    };
    assert_eq!(
        check(compare, mul_mk),
        (Ok(()), [3, r, compare, 0, 0, 54], 27)
    );
    assert_eq!(
        check(compare, one_mk),
        (
            Err(G3Error::ProfileSchemaMismatch { item: at }),
            [3, r, compare, 0, 0, 54],
            27
        )
    );
    let (short, spent, live) = check(compare - 1, mul_mk);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                0,
                compare,
                compare - 1,
                Event::G3TranslateFieldCheck
            ),
            [2, 0, 0, 0, 0, 54],
            27
        )
    );
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// ---- Part 3: memo, receipt and the independent checker ---------------------------------------

use super::check;
use super::memo::{Environment, Lookup, Memo, Mode, Scope};
use super::profile::{MEMO_SITES, PROFILE_ID};
use super::receipt::{self, ExtractionReceipt};
use master_graph_types::composition::wire::Sha256;

/// The universe parameter of a constructor, from its record.
fn ctor_parameter(source: &CheckedSource<'_>, ctor: u32) -> u32 {
    let record = source
        .ctors()
        .iter()
        .find(|record| record.name == ctor)
        .expect("the constructor record");
    source.children(record.level_params)[0]
}

fn path_of(source: &CheckedSource<'_>, account: &mut Account, path: &[&[u8]]) -> u32 {
    source
        .find_path(account, path)
        .expect("lookup")
        .expect("the name")
}

/// One memo key word at `at` (the frame of `memo::Scope`).
fn word(key: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(key[at..at + 4].try_into().expect("four bytes"))
}

// G16: a warm run of the same request hits every derivation, agrees with the cold run on every
// output, and costs less; the same constructor field under another receiver and term environment
// was an ordinary miss (two entries). An injected entry whose stored key claims another receiver,
// universe substitution, term environment or profile under the requested key's digest refuses
// with `MemoScopeMismatch`, and the refused run releases what it held.
#[test]
fn g16_warm_memo_agrees_with_cold_and_refuses_an_injected_scope() {
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let mut memo = Memo::new(&mut account, MEMO_SITES, &wide()).expect("memo");
    let before = account.spent(CounterId::Work);
    let cold =
        translate::extract_with(&source, &census, &wide(), &mut memo, &mut account).expect("cold");
    let cold_work = account.spent(CounterId::Work) - before;
    let key = 80 + PROFILE_ID.len() as u64;
    assert_eq!(key, 102);
    assert_eq!((memo.len(), memo.counts()), (MEMO_SITES, (0, 11)));
    assert_eq!(memo.totals().0, 11 * key);
    let before = account.spent(CounterId::Work);
    let warm =
        translate::extract_with(&source, &census, &wide(), &mut memo, &mut account).expect("warm");
    let warm_work = account.spent(CounterId::Work) - before;
    assert_eq!(
        (memo.len(), memo.counts()),
        (MEMO_SITES, (11, 11)),
        "every lookup hits"
    );
    assert!(warm_work < cold_work, "{warm_work} < {cold_work}");
    for output in 0..2 {
        assert_eq!(warm.templates(output), cold.templates(output));
        assert_eq!(warm.structure(output).key(), cold.structure(output).key());
        assert_eq!(warm.declaration(output), cold.declaration(output));
        assert_eq!(warm.evidence(output), cold.evidence(output));
        for &template in cold.templates(output) {
            let bytes = cold
                .pool()
                .get(template, &mut account)
                .expect("cold")
                .to_vec();
            assert_eq!(
                warm.pool().get(template, &mut account).expect("warm"),
                &bytes[..]
            );
        }
    }
    assert_eq!(warm.paths(), cold.paths());
    // Semigroup.mk field 1 was derived twice: for SG under its own receiver, and for the
    // toSemigroup helper under Monoid's receiver and the helper's arguments.
    let semigroup = path_of(&source, &mut account, &[b"Semigroup"]);
    let monoid = path_of(&source, &mut account, &[b"Monoid"]);
    let semigroup_mk = path_of(&source, &mut account, &[b"Semigroup", b"mk"]);
    let mut contexts: Vec<(u32, u32, u8)> = (0..memo.len())
        .map(|at| memo.key(at))
        .filter(|key| word(key, 65) == semigroup_mk && word(key, 69) == 1)
        .map(|key| (word(key, 73), word(key, 77), key[81]))
        .collect();
    contexts.sort_unstable();
    let mut expected = vec![
        (semigroup, translate::FIRST_TOKEN, 1),
        (monoid, translate::FIRST_TOKEN + 1, 2),
    ];
    expected.sort_unstable();
    assert_eq!(contexts, expected);
    warm.release(&mut account);
    cold.release(&mut account);
    memo.release(&mut account);
    let anchor = source.anchor();
    let parameter = ctor_parameter(&source, semigroup_mk);
    let scope = Scope {
        export: anchor.digest,
        length: anchor.length,
        profile: PROFILE_ID.as_bytes(),
        mode: Mode::ConstructorField,
        declaration: semigroup_mk,
        field: 1,
        selected: semigroup,
        receiver: translate::FIRST_TOKEN,
        environment: Environment::ReceiverFields { count: 2 },
        universe: (parameter, parameter),
    };
    let variants = [
        Scope {
            receiver: translate::FIRST_TOKEN + 2,
            ..scope
        },
        Scope {
            universe: (parameter, parameter + 1),
            ..scope
        },
        Scope {
            environment: Environment::HelperArguments {
                helper: 0,
                count: 2,
            },
            ..scope
        },
        Scope {
            profile: b"LEAN-G3-MGCOMP1-CORE-2",
            ..scope
        },
    ];
    for variant in variants {
        let mut memo = Memo::new(&mut account, MEMO_SITES, &wide()).expect("memo");
        let cold = translate::extract_with(&source, &census, &wide(), &mut memo, &mut account)
            .expect("cold");
        let at = memo
            .position(&scope)
            .expect("the SG constructor-field scope is stored");
        memo.forge(at, &variant);
        let held = account.live();
        let refused = translate::extract_with(&source, &census, &wide(), &mut memo, &mut account)
            .map(|extraction| extraction.release(&mut account));
        assert_eq!(
            refused,
            Err(G3Error::MemoScopeMismatch { item: item(3, 1) }),
            "{variant:?}"
        );
        assert_eq!(
            account.live(),
            held,
            "the refused run releases what it held"
        );
        cold.release(&mut account);
        memo.release(&mut account);
    }
    census.release(&mut account);
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// G16 / R14: the memo's three bounds, from independent operands: 11 sites (profile), 11 keys of
// 80 + |profile| bytes (the key grammar), and the heap bytes (B128-4) of five associativity-shaped
// and six unit-shaped laws. Each law's heap: one sort entry, 4 bytes per variable and slot, each
// signature record and its arguments, and every term node below the two inline roots.
#[test]
fn g16_memo_bounds_fit_exactly_and_refuse_one_short() {
    use master_graph_types::composition::ExternalBound as B;
    use std::mem::size_of;
    let key = 80 + PROFILE_ID.len() as u64;
    let universe = size_of::<Universe>() as u64;
    let signature = size_of::<Signature>() as u64;
    let term = size_of::<Term>() as u64;
    // (x * y) * z = x * (y * z): ten nodes, two of them roots; 1 * x = x: four nodes, two roots.
    let assoc = universe + 4 * (3 + 1) + (signature + 4 * 2) + (10 - 2) * term;
    let unit = universe + 4 * (1 + 2) + (signature + 4 * 2) + signature + (4 - 2) * term;
    let cases: [(B, u64, fn(&mut G3Limits, u64)); 3] = [
        (B::MemoEntries, 11, |l, v| l.memo_entries = v),
        (B::MemoKeyBytes, 11 * key, |l, v| l.memo_key_bytes = v),
        (B::MemoResultBytes, 5 * assoc + 6 * unit, |l, v| {
            l.memo_result_bytes = v
        }),
    ];
    assert_eq!(MEMO_SITES, 2 * (1 + 3) + 1 + 2);
    for (bound, exact, set) in cases {
        pipeline(ample(), with(wide(), |l| set(l, exact)))
            .unwrap_or_else(|error| panic!("{bound:?} exact: {error:?}"));
        let short = pipeline(ample(), with(wide(), |l| set(l, exact - 1)));
        assert_eq!(
            tuple(short.expect_err("one short")),
            (bound.code(), 0, exact, exact - 1, Event::G3MemoRetain),
            "{bound:?}"
        );
    }
}

/// The receipt length of the capture from the grammar: the header (two one-segment names,
/// `Semigroup` and `Monoid`), 6,801 rows, the evidence of SG (1 slot, 1 law, 3 binders: the carrier
/// and Semigroup.mk's 2 fields) and MON (2 slots, 3 laws, 9 binders: the carrier and Monoid.mk's 8
/// fields), 6 helper paths, the outputs (3 and 6 templates) and the observations.
fn receipt_length() -> u64 {
    let header = (16 + 4 + 2 + PROFILE_ID.len() + 32 + 32 + 8 + 4)
        + 2 * (4 + 1 + 4)
        + (1 + 4 + 9)
        + (1 + 4 + 6);
    let census = 4 + 6_801 * 20 + 16;
    let evidence =
        4 + (4 + 8 + 4 + 28 + 4 + 12 + 4 + 3 * 5) + (4 + 8 + 4 + 2 * 28 + 4 + 3 * 12 + 4 + 9 * 5);
    let paths = 4 + 6 * 25;
    let outputs = 4 + (2 * 34 + 24 + 4 + 3 * 34) + (2 * 34 + 24 + 4 + 6 * 34);
    let observations = 8 * 20 + 8 * 8 + 1;
    (header + census + evidence + paths + outputs + observations) as u64
}

// R14 / G17 / G03: the receipt has exactly the grammar's length and digest; its rows are the
// census rows in order, with expression 1's absent role at row 3,131 and expression 79's
// OutParam role at row 3,169; MON's G3-derived telescope evidence (8 fields; arities 2 and 0;
// laws with 3, 1 and 1 variables) stands beside Monoid's unchanged Absent binders row. The
// receipt-bytes bound fits exactly and refuses one short.
#[test]
fn receipt_grammar_rows_evidence_and_bounds() {
    let total = receipt_length();
    assert_eq!(total, 137_328);
    let mut account = open(ample());
    let (extraction, produced) = super::produce(CAPTURE, &wide(), &mut account).expect("produce");
    let bytes = produced.bytes();
    assert_eq!(bytes.len() as u64, total);
    let layout = produced.layout().expect("the receipt frames");
    assert_eq!(layout.row_count, 6_801);
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    assert_eq!(hasher.finish(), produced.digest());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    for (at, row) in census.rows().iter().enumerate() {
        let start = layout.rows + 20 * at;
        assert_eq!(
            &bytes[start..start + 20],
            &receipt::encode_row(row),
            "row {at}"
        );
    }
    let row = |at: usize| &bytes[layout.rows + 20 * at..layout.rows + 20 * at + 20];
    assert_eq!((row(3_131)[0], word(row(3_131), 1)), (6, 1));
    assert_eq!((row(3_131)[17], row(3_131)[18], row(3_131)[19]), (7, 2, 11));
    assert_eq!((row(3_169)[0], word(row(3_169), 1)), (6, 79));
    assert_eq!((row(3_169)[17], row(3_169)[18], row(3_169)[19]), (6, 3, 1));
    let evidence = extraction.evidence(1);
    assert_eq!(evidence.fields, 8);
    assert_eq!(
        evidence
            .operations
            .iter()
            .map(|slot| (slot.field, slot.arity))
            .collect::<Vec<_>>(),
        vec![(1, 2), (0, 0)]
    );
    assert_eq!(
        evidence
            .laws
            .iter()
            .map(|law| (law.field, law.variables))
            .collect::<Vec<_>>(),
        vec![(2, 3), (3, 1), (4, 1)]
    );
    let monoid = path_of(&source, &mut account, &[b"Monoid"]);
    let binders = census
        .rows()
        .iter()
        .find(|row| {
            row.key
                == RowKey::DeclarationMetadata {
                    name: monoid,
                    field: census::DeclarationField::Binders,
                }
        })
        .expect("Monoid's binders row");
    assert_eq!(
        binders.observation,
        Observation::Absent(Gap::TelescopePolicyUndecided)
    );
    census.release(&mut account);
    source.release(&mut account);
    produced.release(&mut account);
    extraction.release(&mut account);
    assert_eq!(account.live(), 27);
    for limit in [total, total - 1] {
        let mut account = open(ample());
        let result = super::produce(
            CAPTURE,
            &with(wide(), |l| l.receipt_bytes = limit),
            &mut account,
        );
        match result {
            Ok((extraction, produced)) => {
                assert_eq!(limit, total);
                produced.release(&mut account);
                extraction.release(&mut account);
            }
            Err(error) => assert_eq!(
                tuple(error),
                (
                    master_graph_types::composition::ExternalBound::ReceiptBytes.code(),
                    0,
                    total,
                    total - 1,
                    Event::G3ReceiptSize
                )
            ),
        }
        assert_eq!(account.live(), 27);
    }
}

// The whole E-content path: the independent checker accepts the capture's outputs and receipt and
// mints the private checked result, bound to the plain SHA-256 anchor of the exact bytes.
#[test]
fn import_checks_the_capture_and_mints_the_private_result() {
    let mut account = open(ample());
    let checked = super::import(CAPTURE, &wide(), &mut account).expect("checked");
    let mut hasher = Sha256::new();
    hasher.update(CAPTURE);
    assert_eq!(
        (checked.anchor().digest, checked.anchor().length),
        (hasher.finish(), 658_119)
    );
    assert_eq!(
        (
            checked.extraction().templates(0).len(),
            checked.extraction().templates(1).len(),
            checked.extraction().paths().len()
        ),
        (3, 6, 6)
    );
    assert_eq!(checked.receipt().bytes().len() as u64, receipt_length());
    checked.release(&mut account);
    assert_eq!(account.live(), 27);
}

/// The producer's extraction and receipt of the capture, in an ample account.
fn produced() -> (Account, Extraction, ExtractionReceipt) {
    let mut account = open(ample());
    let (extraction, receipt) = super::produce(CAPTURE, &wide(), &mut account).expect("produce");
    (account, extraction, receipt)
}

/// Checks the capture's extraction against `bytes` under `limits`, with its receipt edited by
/// `edit` and rebuilt (re-reserved and rehashed, so counts, framing and digest are coherent).
/// Returns the checker's refusal; everything is released.
fn recheck(
    bytes: &[u8],
    limits: G3Limits,
    edit: impl FnOnce(&mut Vec<u8>, receipt::Layout),
) -> G3Error {
    let (mut account, extraction, produced) = produced();
    let layout = produced.layout().expect("frames");
    let mut edited = produced.bytes().to_vec();
    produced.release(&mut account);
    edit(&mut edited, layout);
    let rebuilt = ExtractionReceipt::rebuild(edited, &mut account).expect("rebuild");
    let error = check::check(bytes, &limits, rebuilt, extraction, &mut account)
        .map(|checked| checked.release(&mut account))
        .expect_err("the checker refuses");
    assert_eq!(account.live(), 27, "the checker releases everything");
    error
}

/// Deletes census row `at` and decrements the row count.
fn delete_row(bytes: &mut Vec<u8>, layout: receipt::Layout, at: usize) {
    let start = layout.rows + 20 * at;
    bytes.drain(start..start + 20);
    let count = (layout.row_count - 1) as u32;
    bytes[layout.census..layout.census + 4].copy_from_slice(&count.to_le_bytes());
}

/// Sets census row `at`'s disposition and observation tag and value.
fn set_outcome(bytes: &mut [u8], layout: receipt::Layout, at: usize, outcome: [u8; 3]) {
    let start = layout.rows + 20 * at;
    bytes[start + 17..start + 20].copy_from_slice(&outcome);
}

// G15, G03 and G17 (receipt halves): after an unchanged baseline, a coherent receipt that deletes
// the NPow field row (row 44, Monoid#5), deletes expression 1's absent role row or expression 79's
// present role row, or flips either role's outcome reaches the checker's complete row comparison
// at that row; it is never a smaller successful census.
#[test]
fn g15_g03_g17_coherent_receipt_row_changes_refuse_at_the_row() {
    let mut account = open(ample());
    let checked = super::import(CAPTURE, &wide(), &mut account).expect("baseline");
    let monoid = {
        let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
        let monoid = path_of(&source, &mut account, &[b"Monoid"]);
        source.release(&mut account);
        monoid
    };
    let layout = checked.receipt().layout().expect("frames");
    let row = &checked.receipt().bytes()[layout.rows + 20 * 44..layout.rows + 20 * 45];
    assert_eq!(
        (row[0], word(row, 1), word(row, 5)),
        (2, monoid, 5),
        "Monoid#5"
    );
    checked.release(&mut account);
    let cases: [(usize, Option<[u8; 3]>); 5] = [
        (44, None),
        (3_131, None),
        (3_169, None),
        (3_131, Some([6, 3, 1])),
        (3_169, Some([7, 2, 11])),
    ];
    for (at, outcome) in cases {
        let error = recheck(CAPTURE, wide(), |bytes, layout| match outcome {
            None => delete_row(bytes, layout, at),
            Some(outcome) => set_outcome(bytes, layout, at, outcome),
        });
        assert_eq!(
            error,
            G3Error::ReceiptRowMismatch { row: at as u64 },
            "{at} {outcome:?}"
        );
    }
}

// G18 (content halves): the same receipt and outputs against changed bytes refuse at the anchor
// binding; under the unchanged source, a coherent output change (MON without its right-unit law,
// with its receipt re-encoded from that extraction) refuses at the checker's own evidence.
#[test]
fn g18_changed_source_and_coherent_output_changes_refuse() {
    let changed = edit_line(1, "293d5d0c", "293d5d0d");
    assert_eq!(
        recheck(&changed, wide(), |_, _| {}),
        G3Error::SourceAnchorMismatch
    );
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let extraction = translate::extract(&source, &census, &wide(), &mut account)
        .expect("extract")
        .without_last_law(1);
    let coherent =
        receipt::encode(&source, &census, &extraction, &wide(), &mut account).expect("encode");
    census.release(&mut account);
    source.release(&mut account);
    let error = check::check(CAPTURE, &wide(), coherent, extraction, &mut account)
        .map(|checked| checked.release(&mut account))
        .expect_err("refused");
    assert_eq!(
        error,
        G3Error::ReceiptMismatch {
            section: receipt::Section::Evidence.code(),
            at: 1
        }
    );
    assert_eq!(account.live(), 27);
}

// G10 (checker half): the checker's own closure refuses a source whose used declaration (instHMul,
// line 219) is removed while its name entry stays, given a receipt whose anchor binds those bytes.
#[test]
fn g10_the_checker_refuses_a_missing_declaration_on_its_own() {
    let input = without_line(219);
    let mut hasher = Sha256::new();
    hasher.update(&input);
    let digest = hasher.finish();
    let length = input.len() as u64;
    let error = recheck(&input, wide(), |bytes, _| {
        let anchor = 16 + 4 + 2 + PROFILE_ID.len() + 32;
        bytes[anchor..anchor + 32].copy_from_slice(&digest);
        bytes[anchor + 32..anchor + 40].copy_from_slice(&length.to_le_bytes());
    });
    assert!(
        matches!(error, G3Error::MissingDeclarationDependency { .. }),
        "{error:?}"
    );
}

// The receipt's bindings and framing: another profile byte, other request limits in the
// observations, and a truncated receipt each refuse at their own check.
#[test]
fn receipt_bindings_observations_and_framing_refuse() {
    assert_eq!(
        recheck(CAPTURE, wide(), |bytes, _| bytes[16 + 4 + 2] ^= 1),
        G3Error::ReceiptMismatch {
            section: receipt::Section::Header.code(),
            at: 0
        }
    );
    assert_eq!(
        recheck(CAPTURE, with(wide(), |l| l.memo_entries -= 1), |_, _| {}),
        G3Error::ReceiptMismatch {
            section: receipt::Section::Observations.code(),
            at: 0
        }
    );
    let error = recheck(CAPTURE, wide(), |bytes, _| {
        bytes.pop();
    });
    assert!(matches!(error, G3Error::ReceiptFraming { .. }), "{error:?}");
    // A receipt handed over with another digest than its bytes' refuses before any section.
    let (mut account, extraction, produced) = produced();
    let mut digest = produced.digest();
    digest[0] ^= 1;
    let error = check::check(
        CAPTURE,
        &wide(),
        produced.with_digest(digest),
        extraction,
        &mut account,
    )
    .map(|checked| checked.release(&mut account))
    .expect_err("refused");
    assert_eq!(
        error,
        G3Error::ReceiptMismatch {
            section: receipt::Section::Header.code(),
            at: 2
        }
    );
    assert_eq!(account.live(), 27);
}

// The checker shares no producer control flow (design §8): check.rs calls no census, translation
// or memo function, and imports only types from the producer modules.
#[test]
fn the_checker_calls_no_producer_function() {
    const CHECK: &str = include_str!("check.rs");
    for forbidden in [
        "translate::extract",
        "extract_with",
        "census::derive",
        "census::role",
        "census::markers",
        "census::write_row",
        "census::compare",
        "census::check",
        "memo::",
        "Memo",
    ] {
        assert!(!CHECK.contains(forbidden), "{forbidden}");
    }
    let imports = |module: &str| -> Vec<String> {
        let start = CHECK
            .find(&format!("use super::{module}::{{"))
            .expect("import")
            + 14
            + module.len();
        let end = start + CHECK[start..].find('}').expect("end");
        CHECK[start..end]
            .split(',')
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty())
            .collect()
    };
    let types = [
        "ArtifactField",
        "Category",
        "DeclarationField",
        "Disposition",
        "Fact",
        "Gap",
        "Observation",
        "POPULATIONS",
        "Population",
        "Row",
        "RowKey",
        "Destination",
        "Evidence",
        "Extraction",
        "HelperPath",
        "LawEvidence",
        "OperationSlot",
    ];
    for name in imports("census").into_iter().chain(imports("translate")) {
        assert!(types.contains(&name.as_str()), "{name} is a type");
    }
}

/// The checker run on `input`, an edited capture, against the capture's own outputs and receipt,
/// with the receipt's anchor rebound to `input`'s bytes so that its header binds them. Returns the
/// checker's own refusal; everything is released.
fn recheck_source(input: &[u8]) -> G3Error {
    let mut hasher = Sha256::new();
    hasher.update(input);
    let digest = hasher.finish();
    let length = input.len() as u64;
    recheck(input, wide(), |bytes, _| {
        let anchor = 16 + 4 + 2 + PROFILE_ID.len() + 32;
        bytes[anchor..anchor + 32].copy_from_slice(&digest);
        bytes[anchor + 32..anchor + 40].copy_from_slice(&length.to_le_bytes());
    })
}

// P3 on P2 R1 (C149-4's independent repeat): the checker repeats R1's checks on its own path. None
// of these source changes alters a census row (no row reads a binder mode, a numeral's text or a
// universe argument), so with the receipt's anchor rebound to the changed bytes the checker's own
// census agrees and its rederivation reaches its own rule: Monoid.mk's `toOne` binder made default
// (line 11416) at its class schema; the shared numeral `1` made `2` (line 488) at its numeral rule
// in MON's left-unit law; the helper's `Monoid.mul_assoc` occurrence at `Succ u` (line 11702) at
// its argument typing. A coherent output change (MON's carrier binder recorded as default, its
// receipt re-encoded from that extraction) refuses at the checker's own evidence.
#[test]
fn p3_checker_repeats_the_r1_checks_on_its_own() {
    let mode = edit_line(
        11416,
        "\"binderInfo\":\"instImplicit\"",
        "\"binderInfo\":\"default\"",
    );
    assert_eq!(
        recheck_source(&mode),
        G3Error::ProfileSchemaMismatch { item: item(5, 0) }
    );
    let numeral = edit_line(488, "\"natVal\":\"1\"", "\"natVal\":\"2\"");
    assert_eq!(
        recheck_source(&numeral),
        G3Error::LawShape { item: item(5, 3) }
    );
    let universe = edit_line(11702, "\"us\":[12]", "\"us\":[13]");
    assert_eq!(
        recheck_source(&universe),
        G3Error::LawBindingMismatch {
            item: helper_item(0, 1)
        }
    );
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let extraction = translate::extract(&source, &census, &wide(), &mut account)
        .expect("extract")
        .with_binder_mode(1, 0, Binder::Default);
    let coherent =
        receipt::encode(&source, &census, &extraction, &wide(), &mut account).expect("encode");
    census.release(&mut account);
    source.release(&mut account);
    let error = check::check(CAPTURE, &wide(), coherent, extraction, &mut account)
        .map(|checked| checked.release(&mut account))
        .expect_err("refused");
    assert_eq!(
        error,
        G3Error::ReceiptMismatch {
            section: receipt::Section::Evidence.code(),
            at: 1
        }
    );
    assert_eq!(account.live(), 27);
}

// ---- P3 R1: the memo bound to its request limits (C160-1), and the checker's repeat of R2 --------

// C160-1: a caller-owned memo serves only the request limits it was made for. A memo filled by a
// cold run under the wide limits and handed to an extraction under tighter limits (generated depth
// zero, then no memo entries) refuses `MemoLimitsMismatch` before anything is looked up or held;
// under its own limits the same memo still serves every lookup.
#[test]
fn c160_1_memo_reuse_is_bound_to_its_request_limits() {
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let mut memo = Memo::new(&mut account, MEMO_SITES, &wide()).expect("memo");
    assert_eq!(memo.limits(), &wide());
    let cold =
        translate::extract_with(&source, &census, &wide(), &mut memo, &mut account).expect("cold");
    assert_eq!(memo.counts(), (0, 11));
    for tighter in [
        with(wide(), |limits| limits.generated_depth = 0),
        with(wide(), |limits| limits.memo_entries = 0),
    ] {
        let held = account.live();
        assert_eq!(
            translate::extract_with(&source, &census, &tighter, &mut memo, &mut account)
                .map(|extraction| extraction.release(&mut account)),
            Err(G3Error::MemoLimitsMismatch),
            "{tighter:?}"
        );
        assert_eq!(account.live(), held, "the refused run holds nothing");
        assert_eq!(memo.counts(), (0, 11), "nothing was looked up");
    }
    let warm =
        translate::extract_with(&source, &census, &wide(), &mut memo, &mut account).expect("warm");
    assert_eq!(
        memo.counts(),
        (11, 11),
        "every lookup hits under its own limits"
    );
    warm.release(&mut account);
    cold.release(&mut account);
    memo.release(&mut account);
    census.release(&mut account);
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// C160-1 and B128-2, priced from independent operands: on a fresh account (W 2, A 54) a memo of
// no entries reserves its empty table (W 2) and reads and records its limits (`G3MemoKeyWrite`:
// W 1, R and O |G3Limits|, the limits being twenty u64 bounds, 160 bytes); admitting it to a request
// compares both limits complete (`G3MemoCompare`: W 1, R and C 2 * 160). C 320 or R 480 exact admits
// it under its own limits, and other limits refuse only after the comparison; one short (C 319,
// R 479) refuses the comparison with nothing debited. R 159 or O 159 refuses the limits record with
// the empty table released.
#[test]
fn c160_1_memo_limits_record_and_comparison_are_priced() {
    let bytes = 20 * 8;
    assert_eq!(size_of::<G3Limits>() as u64, bytes, "twenty u64 bounds");
    let other = with(wide(), |limits| limits.receipt_bytes -= 1);
    let admit = |limits: Limits, requested: &G3Limits| {
        let mut account = open(limits);
        let memo = Memo::new(&mut account, 0, &wide()).expect("memo");
        let admitted = memo.bound_to(&mut account, requested);
        let spent = spend(&account);
        memo.release(&mut account);
        (admitted, spent, account.live())
    };
    let compare = |limit: u64| with(ample(), |l| l.compare = limit);
    let read = |limit: u64| with(ample(), |l| l.read = limit);
    let compared = [6, 3 * bytes, 2 * bytes, bytes, 0, 54];
    assert_eq!(admit(compare(2 * bytes), &wide()), (Ok(()), compared, 27));
    assert_eq!(admit(read(3 * bytes), &wide()), (Ok(()), compared, 27));
    assert_eq!(
        admit(compare(2 * bytes), &other),
        (Err(G3Error::MemoLimitsMismatch), compared, 27)
    );
    for (limits, counter, accepted, ceiling) in [
        (compare(2 * bytes - 1), CounterId::Compare, 0, 2 * bytes - 1),
        (read(3 * bytes - 1), CounterId::Read, bytes, 3 * bytes - 1),
    ] {
        let (short, spent, live) = admit(limits, &wide());
        assert_eq!(
            (tuple(short.expect_err("one short")), spent, live),
            (
                (
                    counter.code(),
                    accepted,
                    2 * bytes,
                    ceiling,
                    Event::G3MemoCompare
                ),
                [5, bytes, 0, bytes, 0, 54],
                27
            ),
            "{counter:?}"
        );
    }
    for (limits, counter) in [
        (read(bytes - 1), CounterId::Read),
        (with(ample(), |l| l.output = bytes - 1), CounterId::Output),
    ] {
        let mut account = open(limits);
        let Err(refused) = Memo::new(&mut account, 0, &wide()) else {
            panic!("the limits record refuses one short");
        };
        assert_eq!(
            (tuple(refused), spend(&account), account.live()),
            (
                (counter.code(), 0, bytes, bytes - 1, Event::G3MemoKeyWrite),
                [4, 0, 0, 0, 0, 54],
                27
            ),
            "{counter:?}"
        );
    }
}

/// The checker run on `input`, an edited capture, against the capture's own extraction, with a
/// receipt encoded from `input`'s own admitted source and census and that extraction: its header
/// binds `input` and its census rows are `input`'s, so the checker's rederivation reaches its own
/// rule even where the edit changes a census row. Returns the checker's own refusal; everything is
/// released.
fn recheck_encoded(input: &[u8]) -> G3Error {
    let (mut account, extraction, produced) = produced();
    produced.release(&mut account);
    let source = source::admit(input, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let encoded =
        receipt::encode(&source, &census, &extraction, &wide(), &mut account).expect("encode");
    census.release(&mut account);
    source.release(&mut account);
    let error = check::check(input, &wide(), encoded, extraction, &mut account)
        .map(|checked| checked.release(&mut account))
        .expect_err("the checker refuses");
    assert_eq!(account.live(), 27, "the checker releases everything");
    error
}

// P3 R1 on P2 R2 (C159-1 and C159-3, repeated by the checker on its own path): each receipt is
// encoded from the changed source's own census and the capture's extraction, so the checker's
// rederivation reaches its own rule. Monoid.toSemigroup (line 11708) made unsafe, partial or opaque
// refuses at helper 0 (its qualifiers); NPow's `Nat` domain made the carrier (line 683; this also
// changes expression 548's role row) at NPow#0 (the syntactic field shape); the npow_zero statement
// replaced by the toNPow dictionary (line 11375) at Monoid#6 (the statement schema); Semigroup's
// third law binder made implicit (line 252) at its law variable (`LawShape` at Semigroup#1); Mul's
// recursor claiming the K rule (line 56) at Mul's declaring block.
#[test]
fn p3r1_checker_repeats_the_r2_checks_on_its_own() {
    for (from, to) in [
        ("\"safety\":\"safe\"", "\"safety\":\"unsafe\""),
        ("\"safety\":\"safe\"", "\"safety\":\"partial\""),
        ("\"hints\":\"abbrev\"", "\"hints\":\"opaque\""),
    ] {
        assert_eq!(
            recheck_encoded(&edit_line(11708, from, to)),
            G3Error::HelperMismatch {
                item: helper_item(0, 0xFF)
            },
            "{to}"
        );
    }
    assert_eq!(
        recheck_encoded(&edit_line(683, "\"type\":300", "\"type\":2")),
        G3Error::ProfileSchemaMismatch { item: item(2, 0) }
    );
    assert_eq!(
        recheck_encoded(&edit_line(11375, "\"arg\":9122", "\"arg\":2")),
        G3Error::ProfileSchemaMismatch { item: item(5, 6) }
    );
    let mode = edit_line(
        252,
        "\"binderInfo\":\"default\"",
        "\"binderInfo\":\"implicit\"",
    );
    assert_eq!(
        recheck_encoded(&mode),
        G3Error::LawShape { item: item(3, 1) }
    );
    assert_eq!(
        recheck_encoded(&edit_line(56, "\"k\":false", "\"k\":true")),
        G3Error::ProfileSchemaMismatch {
            item: item(0, 0xFF)
        }
    );
}

// ---- P3 R3: the checker's own C162-1 guard, and B128's account seams --------------------------

// C162-1 on the checker's own path: C162's paired swap of Mul's and One's constructor arrays, with a
// receipt encoded from the swapped source's own census, refuses at Mul's block in the checker
// (`ProfileSchemaMismatch` at item (0, 0xFF)). The relocated baseline imports: the producer and the
// checker each pass every block's member check.
#[test]
fn p3r3_the_checker_refuses_a_foreign_block_constructor() {
    assert_eq!(
        recheck_encoded(&relocated_mul(true)),
        G3Error::ProfileSchemaMismatch {
            item: item(0, 0xFF)
        }
    );
    let mut account = open(ample());
    super::import(&relocated_mul(false), &wide(), &mut account)
        .expect("the relocated baseline imports")
        .release(&mut account);
    assert_eq!(account.live(), 27);
}

// C162-1, priced on the checker's own seam from independent operands: the block's constructor
// record is read (R |CtorRec|) and compared complete on both sides, C 90 = 2 x (name 4, inductive 4,
// type 4, index 8, parameters 8, fields 8, universe-parameter span 8, unsafe flag 1). On a fresh
// account Mul's block against Mul.mk fits at C 90; against One.mk it refuses after the same charge;
// C 89 refuses the charge with nothing debited.
#[test]
fn p3r3_the_checker_member_check_is_priced() {
    use super::reduce::CtorInfo;
    use super::source::CtorRec;
    use std::mem::size_of;
    let mut account = open(ample());
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let name = |path: &[&[u8]], account: &mut Account| {
        source
            .find_path(account, path)
            .expect("lookup")
            .expect("the name")
    };
    let (mul, mul_mk, one_mk) = (
        name(&[b"Mul"], &mut account),
        name(&[b"Mul", b"mk"], &mut account),
        name(&[b"One", b"mk"], &mut account),
    );
    let info = |ctor: u32| {
        let c = *source
            .ctors()
            .iter()
            .find(|record| record.name == ctor)
            .expect("the constructor record");
        CtorInfo {
            name: c.name,
            induct: c.induct,
            num_params: c.num_params,
            num_fields: c.num_fields,
            level_count: c.level_params.len,
            ty: c.ty,
            level_params: c.level_params,
            is_unsafe: c.is_unsafe,
        }
    };
    let ctors = source
        .decls()
        .iter()
        .find_map(|record| match *record {
            DeclRec::Inductive { types, ctors, .. }
                if source.types()[types.start as usize].name == mul =>
            {
                Some(ctors)
            }
            _ => None,
        })
        .expect("Mul's declaring block");
    let compare = 2 * (4 + 4 + 4 + 8 + 8 + 8 + 8 + 1);
    assert_eq!(compare, 90);
    let r = size_of::<CtorRec>() as u64;
    let at = item(0, 0xFF);
    let check = |limit: u64, ctor: u32| {
        let mut fresh = open(with(ample(), |l| l.compare = limit));
        let result = check::constructor_member(&source, &mut fresh, ctors, &info(ctor), at);
        (result, spend(&fresh), fresh.live())
    };
    assert_eq!(
        check(compare, mul_mk),
        (Ok(()), [3, r, compare, 0, 0, 54], 27)
    );
    assert_eq!(
        check(compare, one_mk),
        (
            Err(G3Error::ProfileSchemaMismatch { item: at }),
            [3, r, compare, 0, 0, 54],
            27
        )
    );
    let (short, spent, live) = check(compare - 1, mul_mk);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, live),
        (
            (
                CounterId::Compare.code(),
                0,
                compare,
                compare - 1,
                Event::G3TranslateFieldCheck
            ),
            [2, 0, 0, 0, 0, 54],
            27
        )
    );
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// B128-1, the checker's scoped comparisons from independent operands. A path's slot: one candidate
// is read whole and compared complete, C 2 x (4 + 8 + 4 + 8) = 48 (exact finds it; 47 refuses);
// two candidates are both compared, C 96 (95 refuses the second after the first's 48), and a key
// matching neither pays both. A receiver equality is C 8 + 2|Val| (its spine count and both values)
// on equal and unequal values alike, and one short refuses before it; a name comparison is C 8.
#[test]
fn p3r3_checker_scoped_comparisons_are_priced() {
    use super::reduce::{Head, Local, Val};
    use super::translate::OperationSlot;
    use std::mem::size_of;
    let s = size_of::<OperationSlot>() as u64;
    let slots = [
        OperationSlot {
            class: 1,
            field: 0,
            dictionary: 2,
            dictionary_field: 0,
            arity: 2,
        },
        OperationSlot {
            class: 1,
            field: 1,
            dictionary: 3,
            dictionary_field: 0,
            arity: 0,
        },
    ];
    let search = |compare: u64, count: usize, key: (u32, u64, u32, u64)| {
        let mut account = open(with(ample(), |l| l.compare = compare));
        let found = check::path_slot(&mut account, &slots[..count], key);
        (found, spend(&account))
    };
    assert_eq!(
        search(48, 1, (1, 0, 2, 0)),
        (Ok(Some((0, 2))), [3, s, 48, 0, 0, 54])
    );
    assert_eq!(
        search(96, 2, (1, 1, 3, 0)),
        (Ok(Some((1, 0))), [4, 2 * s, 96, 0, 0, 54])
    );
    assert_eq!(
        search(96, 2, (9, 9, 9, 9)),
        (Ok(None), [4, 2 * s, 96, 0, 0, 54])
    );
    for (limit, count, accepted, spent) in [
        (47, 1, 0, [2, 0, 0, 0, 0, 54]),
        (95, 2, 48, [3, s, 48, 0, 0, 54]),
    ] {
        let (short, found) = search(limit, count, (1, 1, 3, 0));
        assert_eq!(
            (tuple(short.expect_err("one short")), found),
            (
                (
                    CounterId::Compare.code(),
                    accepted,
                    48,
                    limit,
                    Event::G3TranslateTerm
                ),
                spent
            )
        );
    }
    let v = size_of::<Val>() as u64;
    let width = 8 + 2 * v;
    let receiver = Val::Neutral {
        head: Head::Local(Local::Receiver(1)),
        args: Span::default(),
    };
    let foreign = Val::Neutral {
        head: Head::Local(Local::Receiver(2)),
        args: Span::default(),
    };
    let equal = |limit: u64, width: u64, event: Event, same: bool| {
        let mut account = open(with(ample(), |l| l.compare = limit));
        let found = check::scoped(&mut account, event, width, || same);
        (found, spend(&account))
    };
    for (found, same) in [(receiver, true), (foreign, false)] {
        assert_eq!(
            equal(width, width, Event::G3TranslateTerm, found == receiver),
            (Ok(same), [3, 0, width, 0, 0, 54])
        );
    }
    for (width, event) in [
        (width, Event::G3TranslateTerm),
        (8, Event::G3TranslateHelperCheck),
    ] {
        let (short, spent) = equal(width - 1, width, event, true);
        assert_eq!(
            (tuple(short.expect_err("one short")), spent),
            (
                (CounterId::Compare.code(), 0, width, width - 1, event),
                [2, 0, 0, 0, 0, 54]
            )
        );
        assert_eq!(
            equal(width, width, event, false),
            (Ok(false), [3, 0, width, 0, 0, 54])
        );
    }
}

// B128-6, the checker's copies and formal rewrites from independent operands. Copying one u32 reads
// R 4 before it, then reserves (W 2, A 8) and writes (W 1, O 4) its storage; two read R 8. R 3
// refuses the read before anything is reserved. Rewriting `5(x, 5(y))` over used slots [5]: each
// node W 1, R and O |Term| = T; each application compares the used slots (W 1, R 4, C 8 each),
// reserves its children's capacity (W 2, A 2n, n their bytes) and pays every child's move (W k, R n)
// before the first: W 15, R 7T + 8, C 16, O 4T, A 54 + 6T, held 3T. Read 3T + 3 refuses the root's
// moves with no child rewritten.
#[test]
fn p3r3_checker_copies_and_formal_moves_are_priced() {
    use std::mem::size_of;
    let copy = |read: u64, items: &[u32]| {
        let mut account = open(with(ample(), |l| l.read = read));
        let mut held = 0;
        let copied = check::copied(&mut account, &mut held, items);
        let spent = spend(&account);
        account.release(held);
        (copied, spent, held, account.live())
    };
    assert_eq!(copy(4, &[7]), (Ok(vec![7]), [6, 4, 0, 4, 0, 62], 4, 27));
    assert_eq!(
        copy(8, &[7, 8]),
        (Ok(vec![7, 8]), [6, 8, 0, 8, 0, 70], 8, 27)
    );
    let (short, spent, held, live) = copy(3, &[7]);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent, held, live),
        (
            (
                CounterId::Read.code(),
                0,
                4,
                3,
                Event::G3TranslateFieldCheck
            ),
            [2, 0, 0, 0, 0, 54],
            0,
            27
        )
    );
    let t = size_of::<Term>() as u64;
    let term = || Term::App(5, vec![Term::Var(0), Term::App(5, vec![Term::Var(1)])]);
    let mut account = open(ample());
    let mut held = 0;
    assert_eq!(
        check::formal_term(&mut account, &mut held, term(), &[5]),
        Ok(Term::App(
            0,
            vec![Term::Var(0), Term::App(0, vec![Term::Var(1)])]
        ))
    );
    assert_eq!(
        (spend(&account), held),
        ([15, 7 * t + 8, 16, 4 * t, 0, 54 + 6 * t], 3 * t)
    );
    account.release(held);
    assert_eq!(account.live(), 27);
    let mut account = open(with(ample(), |l| l.read = 3 * t + 3));
    let mut held = 0;
    assert_eq!(
        (
            tuple(
                check::formal_term(&mut account, &mut held, term(), &[5]).expect_err("one short")
            ),
            spend(&account),
            held
        ),
        (
            (
                CounterId::Read.code(),
                t + 4,
                2 * t,
                3 * t + 3,
                Event::G3TranslateWrite
            ),
            [6, t + 4, 8, t, 0, 54 + 4 * t],
            2 * t
        )
    );
    account.release(held);
    assert_eq!(account.live(), 27);
}

/// The scope of the memo seam's one law.
fn seam_scope() -> Scope {
    Scope {
        export: [7; 32],
        length: 1,
        profile: PROFILE_ID.as_bytes(),
        mode: Mode::ConstructorField,
        declaration: 1,
        field: 0,
        selected: 1,
        receiver: translate::FIRST_TOKEN,
        environment: Environment::ReceiverFields { count: 2 },
        universe: (1, 1),
    }
}

/// The memo seam under `limits`, its store checked against `bounds`, up to stage `stages`: 1 makes a
/// one-entry memo, 2 misses `seam_scope`, 3 stores `small_law` under it, 4 hits it. Returns the first
/// refusal, the spend and live bytes after the last stage run (and after any refused stage's own
/// cleanup), and a hit's copied heap; then releases everything to live 27.
fn memo_seam(
    limits: Limits,
    bounds: G3Limits,
    stages: usize,
) -> (Option<G3Error>, [u64; 6], u64, Option<u64>) {
    let mut account = open(limits);
    let mut memo = match Memo::new(&mut account, 1, &wide()) {
        Ok(memo) => memo,
        Err(error) => return (Some(error), spend(&account), account.live(), None),
    };
    let (error, (spent, live), copied) =
        memo_stages(&mut account, &mut memo, &seam_scope(), &bounds, stages);
    memo.release(&mut account);
    assert_eq!(account.live(), 27, "the seam releases everything");
    (error, spent, live, copied)
}

#[allow(clippy::type_complexity)]
fn memo_stages(
    account: &mut Account,
    memo: &mut Memo,
    scope: &Scope,
    bounds: &G3Limits,
    stages: usize,
) -> (Option<G3Error>, ([u64; 6], u64), Option<u64>) {
    let snapshot = |account: &Account| (spend(account), account.live());
    if stages < 2 {
        return (None, snapshot(account), None);
    }
    let pending = match memo.find(account, scope, 0) {
        Ok(Lookup::Miss(pending)) => pending,
        Ok(Lookup::Hit { .. }) => panic!("an empty memo cannot hit"),
        Err(error) => return (Some(error), snapshot(account), None),
    };
    if stages < 3 {
        let at = snapshot(account);
        pending.release(account);
        return (None, at, None);
    }
    if let Err(error) = memo.insert(account, pending, &small_law(), bounds) {
        return (Some(error), snapshot(account), None);
    }
    if stages < 4 {
        return (None, snapshot(account), None);
    }
    match memo.find(account, scope, 0) {
        Ok(Lookup::Hit { law, bytes }) => {
            assert_eq!(law, small_law(), "the copy is the stored law");
            let at = snapshot(account);
            drop(law);
            account.release(bytes);
            (None, at, Some(bytes))
        }
        Ok(Lookup::Miss(_)) => panic!("the stored scope hits"),
        Err(error) => (Some(error), snapshot(account), None),
    }
}

// B128-2 and B128-4: the memo's own seams on a fresh account, from independent operands (k = 80 +
// |profile| key bytes; E the entry row; L, U, S, T the law, universe, signature and term records).
// `small_law` has one sort, variables [0, 0], slots [3], one two-argument signature and two
// three-node sides: its heap is U + 4 x 3 + (S + 8) + 4T (the sort entry, the u32 vectors, the
// signature with its arguments, and the four nodes below the inline roots), and a walk or copy
// visits its 9 records (root, universe, signature, six nodes).
// - Made: the table (W 2, A 2E) and the limits record (W 1, R and O 160).
// - Missed: key sizing (W 15, R |usize|) before profile-length read/reservation (W 2, A 2k),
//   framing (W 1, R actual source fields/descriptor/profile, O k), hashing (W 1, R and H k).
// - Stored: the walk (W 9, R L + U + S + 6T), the store (W 1 + 9, R L + heap, O E + heap: the row
//   holds the inline root) and the heap's reservation (W 2, A 2 heap).
// - Hit: the key as on a miss, one probe (W 1, R 32, C 64), the stored length (W 1, R 8), the key
//   comparison (W 1, R k, C 2k), the stored shape (W 1, R 16), the copy's heap (W 2, A 2 heap) and
//   the copy (W 9, R L + heap, O heap). The hit's key is released and its heap handed over.
// Refusals: W 19 refuses key sizing before the key is reserved; a signature read one short refuses
// the walk, releasing the key; the stored-shape read one short refuses the hit, releasing its key;
// a result bound of heap - 1 refuses the store (heap fits).
#[test]
fn p3r3_memo_store_and_copy_are_priced() {
    use master_graph_types::composition::ExternalBound as B;
    use std::mem::size_of;
    let l = size_of::<translate::Law>() as u64;
    let (u, s, t) = (
        size_of::<Universe>() as u64,
        size_of::<Signature>() as u64,
        size_of::<Term>() as u64,
    );
    let e = super::memo::ENTRY_BYTES;
    let k = 80 + PROFILE_ID.len() as u64;
    let heap = u + 4 * 3 + (s + 8) + 4 * t;
    let made = [5, 160, 0, 160, 0, 54 + 2 * e];
    let native = size_of::<usize>() as u64;
    let framed = 32
        + 8
        + size_of::<&[u8]>() as u64
        + size_of::<Mode>() as u64
        + 4 * 4
        + size_of::<Environment>() as u64
        + 2 * 4
        + PROFILE_ID.len() as u64;
    let lookup_reads = native + framed + k;
    let missed = [24, 160 + lookup_reads, 0, 160 + k, k, 54 + 2 * e + 2 * k];
    let walk = l + u + s + 6 * t;
    let stored = [
        45,
        missed[1] + walk + l + heap,
        0,
        missed[3] + e + heap,
        k,
        missed[5] + 2 * heap,
    ];
    let hit = [
        79,
        stored[1] + lookup_reads + k + 56 + l + heap,
        64 + 2 * k,
        stored[3] + k + heap,
        2 * k,
        stored[5] + 2 * k + 2 * heap,
    ];
    assert_eq!(memo_seam(ample(), wide(), 1), (None, made, 27 + e, None));
    assert_eq!(
        memo_seam(ample(), wide(), 2),
        (None, missed, 27 + e + k, None)
    );
    assert_eq!(
        memo_seam(ample(), wide(), 3),
        (None, stored, 27 + e + k + heap, None)
    );
    assert_eq!(
        memo_seam(ample(), with(wide(), |x| x.memo_result_bytes = heap), 3),
        (None, stored, 27 + e + k + heap, None)
    );
    assert_eq!(
        memo_seam(ample(), wide(), 4),
        (None, hit, 27 + e + k + 2 * heap, Some(heap))
    );
    let refused = |limits: Limits, bounds: G3Limits, stages: usize| {
        let (error, spent, live, _) = memo_seam(limits, bounds, stages);
        (tuple(error.expect("refused")), spent, live)
    };
    assert_eq!(
        refused(with(ample(), |x| x.work = 19), wide(), 2),
        (
            (CounterId::Work.code(), 5, 15, 19, Event::G3MemoKeySize),
            made,
            27 + e
        )
    );
    let limit = missed[1] + l + u + s - 1;
    assert_eq!(
        refused(with(ample(), |x| x.read = limit), wide(), 3),
        (
            (
                CounterId::Read.code(),
                missed[1] + l + u,
                s,
                limit,
                Event::G3MemoKeySize
            ),
            [26, missed[1] + l + u, 0, missed[3], k, missed[5]],
            27 + e
        )
    );
    let limit = stored[1] + lookup_reads + k + 56 - 1;
    assert_eq!(
        refused(with(ample(), |x| x.read = limit), wide(), 4),
        (
            (
                CounterId::Read.code(),
                stored[1] + lookup_reads + k + 40,
                16,
                limit,
                Event::G3MemoRetain
            ),
            [
                67,
                stored[1] + lookup_reads + k + 40,
                64 + 2 * k,
                stored[3] + k,
                2 * k,
                stored[5] + 2 * k
            ],
            27 + e + k + heap
        )
    );
    assert_eq!(
        refused(ample(), with(wide(), |x| x.memo_result_bytes = heap - 1), 3),
        (
            (
                B::MemoResultBytes.code(),
                0,
                heap,
                heap - 1,
                Event::G3MemoRetain
            ),
            [33, missed[1] + walk, 0, missed[3], k, missed[5]],
            27 + e
        )
    );
}

// B128-3: the shared receipt framing's rereads and the limits read, from independent operands (N =
// |NameRec|). A tiny source names `T` (a string) and `T.7` (a number). The header length for
// [T, T.7] traverses three named records and two roots (W 5, R 5N) and rereads each of its three
// segment records (W 3, R 3N): R 8N exact; 8N - 1 refuses the last, numeric, record read. Appending
// that header also reads each string segment's text (R 1 each) and writes its framing
// (6 + 6 + 9 bytes): exact R 8N + 2, O 21; 7N + 1 refuses the second text read. The limits record
// pays R 160 before it reads the limits, with the producer's observation write (O 225,
// `G3ReceiptObserve`) or the checker's encoding (O 160, `G3ReplayWrite`): exact, and R 159 refuses
// each. The receipt's encoding first reads its selected metadata, R 2 x (4 + 4 x 8) + 2 x 8 = 88:
// R 87 refuses it; R 88 passes it and refuses the next read, the first name record.
#[test]
fn p3r3_receipt_rereads_and_limits_are_priced() {
    use std::mem::size_of;
    let n = size_of::<NameRec>() as u64;
    let input = tiny(&[
        "{\"in\":1,\"str\":{\"pre\":0,\"str\":\"T\"}}",
        "{\"in\":2,\"num\":{\"i\":7,\"pre\":1}}",
    ]);
    let mut account = open(ample());
    let source = source::admit(&input, &wide(), &mut account).expect("admit");
    let sized = |limit: u64| {
        let mut fresh = open(with(ample(), |l| l.read = limit));
        let bytes = receipt::header_bytes(&source, &[1, 2], &mut fresh, Event::G3ReplaySelect);
        (bytes, spend(&fresh))
    };
    assert_eq!(
        sized(8 * n),
        (
            Ok(receipt::header_fixed() + 6 + 6 + 9),
            [10, 8 * n, 0, 0, 0, 54]
        )
    );
    let (short, spent) = sized(8 * n - 1);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent),
        (
            (
                CounterId::Read.code(),
                7 * n,
                n,
                8 * n - 1,
                Event::G3ReplaySelect
            ),
            [9, 7 * n, 0, 0, 0, 54]
        )
    );
    let appended = |limit: u64| {
        let mut fresh = open(with(ample(), |l| l.read = limit));
        let mut out = Vec::new();
        let result = receipt::append_header(
            &source,
            &[1, 2],
            &mut fresh,
            Event::G3ReplaySelect,
            &mut out,
        );
        (result, spend(&fresh))
    };
    assert_eq!(appended(8 * n + 2), (Ok(()), [13, 8 * n + 2, 0, 21, 0, 54]));
    let (short, spent) = appended(7 * n + 1);
    assert_eq!(
        (tuple(short.expect_err("one short")), spent),
        (
            (
                CounterId::Read.code(),
                7 * n + 1,
                1,
                7 * n + 1,
                Event::G3ReplaySelect
            ),
            [10, 7 * n + 1, 0, 6, 0, 54]
        )
    );
    source.release(&mut account);
    for (event, output) in [(Event::G3ReceiptObserve, 225), (Event::G3ReplayWrite, 160)] {
        let mut fresh = open(with(ample(), |l| l.read = 160));
        assert_eq!(
            (
                receipt::limits_record(&mut fresh, event, output, &wide()),
                spend(&fresh)
            ),
            (
                Ok(receipt::encode_limits(&wide())),
                [3, 160, 0, output, 0, 54]
            )
        );
        let mut fresh = open(with(ample(), |l| l.read = 159));
        let short = receipt::limits_record(&mut fresh, event, output, &wide());
        assert_eq!(
            (tuple(short.expect_err("one short")), spend(&fresh)),
            (
                (CounterId::Read.code(), 0, 160, 159, event),
                [2, 0, 0, 0, 0, 54]
            )
        );
    }
    let metadata = 2 * (4 + 4 * 8) + 2 * 8;
    assert_eq!(metadata, receipt::SIZING_METADATA);
    let source = source::admit(CAPTURE, &wide(), &mut account).expect("admit");
    let census = census::derive(&source, &wide(), &mut account).expect("census");
    let extraction = translate::extract(&source, &census, &wide(), &mut account).expect("extract");
    for (limit, accepted, requested, spent) in [
        (metadata - 1, 0, metadata, [2, 0, 0, 0, 0, 54]),
        (metadata, metadata, n, [3, metadata, 0, 0, 0, 54]),
    ] {
        let mut fresh = open(with(ample(), |l| l.read = limit));
        let encoded = receipt::encode(&source, &census, &extraction, &wide(), &mut fresh)
            .map(|receipt| receipt.release(&mut fresh));
        assert_eq!(
            (tuple(encoded.expect_err("refused")), spend(&fresh)),
            (
                (
                    CounterId::Read.code(),
                    accepted,
                    requested,
                    limit,
                    Event::G3ReceiptSize
                ),
                spent
            )
        );
    }
    extraction.release(&mut account);
    census.release(&mut account);
    source.release(&mut account);
    assert_eq!(account.live(), 27);
}

// C165-1/B130-2: fresh Read and Compare fences at the first and second scalar probe.
// Counter assertions need the source trace as well: loads follow their charge's successful `?`.
#[test]
fn p3r4_scalar_probe_reads_follow_their_grants() {
    use std::mem::size_of;
    type Rewrite = fn(&mut Account, &mut u64, Term, &[u32]) -> Result<Term, G3Error>;
    let t = size_of::<Term>() as u64;
    for (rewrite, full_scan) in [
        (translate::renumber as Rewrite, false),
        (check::formal_term as Rewrite, true),
    ] {
        let run = |read: u64, compare: u64, slots: &[u32]| {
            let mut limits = ample();
            limits.read = read;
            limits.compare = compare;
            let mut account = open(limits);
            let mut held = 0;
            let result = rewrite(&mut account, &mut held, Term::App(5, vec![]), slots);
            assert_eq!(held, 0);
            assert_eq!(account.live(), 27);
            (result, spend(&account))
        };
        let all = ample().read;
        assert_eq!(
            run(t + 4, all, &[5]),
            (Ok(Term::App(0, vec![])), [6, t + 4, 8, t, 0, 54])
        );
        assert_eq!(
            run(t + 8, all, &[7, 5]),
            (Ok(Term::App(1, vec![])), [7, t + 8, 16, t, 0, 54])
        );
        assert_eq!(
            run(t + 8, all, &[7, 8]),
            (Err(G3Error::EntranceInvariant), [5, t + 8, 16, t, 0, 54])
        );
        for (slots, read, accepted, probes) in [
            (&[5][..], t + 3, t, 0),
            (&[7, 5][..], t + 7, t + 4, 1),
            (&[7, 8][..], t + 7, t + 4, 1),
        ] {
            let (result, spent) = run(read, all, slots);
            assert_eq!(
                tuple(result.expect_err("Read one short")),
                (
                    CounterId::Read.code(),
                    accepted,
                    4,
                    read,
                    Event::G3TranslateFieldCheck
                )
            );
            assert_eq!(spent, [3 + probes, accepted, 8 * probes, t, 0, 54]);
        }
        for (slots, compare, accepted, probes) in [(&[5][..], 7, 0, 0), (&[7, 5][..], 15, 8, 1)] {
            let (result, spent) = run(all, compare, slots);
            assert_eq!(
                tuple(result.expect_err("Compare one short")),
                (
                    CounterId::Compare.code(),
                    accepted,
                    8,
                    compare,
                    Event::G3TranslateFieldCheck
                )
            );
            assert_eq!(spent, [3 + probes, t + 4 * probes, accepted, t, 0, 54]);
        }
        let probes = if full_scan { 2 } else { 1 };
        assert_eq!(
            run(all, all, &[5, 5]),
            (
                Ok(Term::App(0, vec![])),
                [5 + probes, t + 4 * probes, 8 * probes, t, 0, 54]
            )
        );
    }
}

// The production dictionary helper avoids the evaluator prefix while retaining complete scans
// and the first matching index. Its borrowed array and source grant/load trace remain unchanged.
#[test]
fn p3r4_dictionary_class_reads_follow_their_grants() {
    let classes = [7, 5, 5];
    let run = |read: u64, compare: u64, name: u32| {
        let mut limits = ample();
        limits.read = read;
        limits.compare = compare;
        let mut account = open(limits);
        let result = check::dictionary_class(&mut account, &classes, name);
        assert_eq!(classes, [7, 5, 5]);
        assert_eq!(account.live(), 27);
        (result, spend(&account))
    };
    let all = ample().read;
    assert_eq!(run(12, all, 5), (Ok(Some(1)), [5, 12, 24, 0, 0, 54]));
    assert_eq!(run(12, all, 9), (Ok(None), [5, 12, 24, 0, 0, 54]));
    for (read, accepted, probes) in [(3, 0, 0), (7, 4, 1), (11, 8, 2)] {
        let (result, spent) = run(read, all, 5);
        assert_eq!(
            tuple(result.expect_err("Read one short")),
            (
                CounterId::Read.code(),
                accepted,
                4,
                read,
                Event::G3TranslateFieldCheck
            )
        );
        assert_eq!(spent, [2 + probes, accepted, 8 * probes, 0, 0, 54]);
    }
    let (result, spent) = run(all, 7, 5);
    assert_eq!(
        tuple(result.expect_err("Compare one short")),
        (
            CounterId::Compare.code(),
            0,
            8,
            7,
            Event::G3TranslateFieldCheck
        )
    );
    assert_eq!(spent, [2, 0, 0, 0, 0, 54]);
}

// B130-1: length metadata before any key region; actual framing input for both environments.
// Full key expectations are hand-framed independently of Scope::frame and its sizing helpers.
#[test]
fn p3r4_memo_source_reads_precede_sizing_and_framing() {
    use std::mem::size_of;
    let e = super::memo::ENTRY_BYTES;
    let native = size_of::<usize>() as u64;
    let p = PROFILE_ID.len() as u64;
    let k = 80 + p;
    let f = 32
        + 8
        + size_of::<&[u8]>() as u64
        + size_of::<Mode>() as u64
        + 4 * 4
        + size_of::<Environment>() as u64
        + 2 * 4
        + p;
    let made = [5, 160, 0, 160, 0, 54 + 2 * e];
    for environment in [
        Environment::ReceiverFields { count: 2 },
        Environment::HelperArguments {
            helper: 9,
            count: 2,
        },
    ] {
        let scope = Scope {
            environment,
            ..seam_scope()
        };
        let run = |read: u64, work: u64| {
            let mut limits = ample();
            limits.read = read;
            limits.work = work;
            let mut account = open(limits);
            let mut memo = Memo::new(&mut account, 1, &wide()).unwrap();
            let result = memo.find(&mut account, &scope, 0);
            let error = match result {
                Err(error) => error,
                Ok(Lookup::Miss(pending)) => {
                    pending.release(&mut account);
                    panic!("expected a fence")
                }
                Ok(Lookup::Hit { .. }) => panic!("empty table"),
            };
            assert_eq!((memo.len(), memo.counts()), (0, (0, 0)));
            let at = (tuple(error), spend(&account), account.live());
            memo.release(&mut account);
            assert_eq!(account.live(), 27);
            at
        };
        let all = ample().read;
        assert_eq!(
            run(160 + native - 1, all),
            (
                (
                    CounterId::Read.code(),
                    160,
                    native,
                    160 + native - 1,
                    Event::G3MemoKeySize
                ),
                made,
                27 + e
            )
        );
        assert_eq!(
            run(all, 19),
            (
                (CounterId::Work.code(), 5, 15, 19, Event::G3MemoKeySize),
                made,
                27 + e
            )
        );
        assert_eq!(
            run(all, 20),
            (
                (CounterId::Work.code(), 20, 2, 20, Event::G3MemoKeyReserve),
                [20, 160 + native, 0, 160, 0, made[5]],
                27 + e
            )
        );
        assert_eq!(
            run(160 + native, all),
            (
                (
                    CounterId::Read.code(),
                    160 + native,
                    f,
                    160 + native,
                    Event::G3MemoKeyWrite
                ),
                [22, 160 + native, 0, 160, 0, made[5] + 2 * k],
                27 + e
            )
        );
        assert_eq!(
            run(160 + native + f - 1, all),
            (
                (
                    CounterId::Read.code(),
                    160 + native,
                    f,
                    160 + native + f - 1,
                    Event::G3MemoKeyWrite
                ),
                [22, 160 + native, 0, 160, 0, made[5] + 2 * k],
                27 + e
            )
        );
        assert_eq!(
            run(160 + native + f, all),
            (
                (
                    CounterId::Read.code(),
                    160 + native + f,
                    k,
                    160 + native + f,
                    Event::G3MemoProbe
                ),
                [23, 160 + native + f, 0, 160 + k, 0, made[5] + 2 * k],
                27 + e
            )
        );
        let mut account = open(ample());
        let mut memo = Memo::new(&mut account, 1, &wide()).unwrap();
        let pending = match memo.find(&mut account, &scope, 0).unwrap() {
            Lookup::Miss(pending) => pending,
            Lookup::Hit { .. } => panic!("empty table"),
        };
        memo.insert(&mut account, pending, &small_law(), &wide())
            .unwrap();
        let mut expected = vec![7; 32];
        expected.extend_from_slice(&1_u64.to_le_bytes());
        expected.extend_from_slice(&(p as u16).to_le_bytes());
        expected.extend_from_slice(PROFILE_ID.as_bytes());
        expected.push(1); // ConstructorField.
        for value in [1_u32, 0, 1, translate::FIRST_TOKEN] {
            expected.extend_from_slice(&value.to_le_bytes());
        }
        let (tag, helper) = match environment {
            Environment::ReceiverFields { .. } => (1, 0_u32),
            Environment::HelperArguments { .. } => (2, 9_u32),
        };
        expected.push(tag);
        for value in [helper, 2, 1, 1, 1] {
            expected.extend_from_slice(&value.to_le_bytes());
        }
        assert_eq!(expected.len() as u64, k);
        assert_eq!(
            memo.key(memo.position(&scope).unwrap()),
            expected.as_slice()
        );
        memo.release(&mut account);
        assert_eq!(account.live(), 27);
    }
}

// B130-3: fixed fields plus three native counts, all admitted before the value snapshot.
// No buffer is reserved/appended by this isolated seam; production calls it before buffer().
#[test]
fn p3r4_replay_metadata_is_read_once_before_sizing() {
    use super::translate::{Evidence, LawEvidence, OperationSlot};
    use std::mem::size_of;
    let evidence = Evidence {
        class: 7,
        fields: 9,
        operations: vec![OperationSlot {
            class: 3,
            field: 4,
            dictionary: 5,
            dictionary_field: 6,
            arity: 2,
        }],
        laws: vec![LawEvidence {
            field: 8,
            variables: 2,
        }],
    };
    let binders = vec![(0, Binder::Default), (1, Binder::Implicit)];
    let r = 4 + 8 + 3 * size_of::<usize>() as u64;
    let mut account = open(with(ample(), |l| l.read = r));
    let metadata = check::evidence_metadata(&mut account, &evidence, &binders).unwrap();
    assert_eq!(
        (
            metadata.class,
            metadata.fields,
            metadata.operations,
            metadata.laws,
            metadata.binders
        ),
        (7, 9, 1, 1, 2)
    );
    assert_eq!((spend(&account), account.live()), ([3, r, 0, 0, 0, 54], 27));
    let mut account = open(with(ample(), |l| l.read = r - 1));
    assert_eq!(
        tuple(check::evidence_metadata(&mut account, &evidence, &binders).expect_err("one short")),
        (CounterId::Read.code(), 0, r, r - 1, Event::G3ReplayWrite)
    );
    assert_eq!((spend(&account), account.live()), ([2, 0, 0, 0, 0, 54], 27));
    let empty = Evidence {
        class: 11,
        fields: 13,
        operations: vec![],
        laws: vec![],
    };
    let no_binders = Vec::new();
    let mut account = open(with(ample(), |l| l.read = r));
    let metadata = check::evidence_metadata(&mut account, &empty, &no_binders).unwrap();
    assert_eq!(
        (
            metadata.class,
            metadata.fields,
            metadata.operations,
            metadata.laws,
            metadata.binders
        ),
        (11, 13, 0, 0, 0)
    );
    assert_eq!((spend(&account), account.live()), ([3, r, 0, 0, 0, 54], 27));
    assert_eq!(
        (
            evidence.class,
            evidence.fields,
            evidence.operations.len(),
            evidence.laws.len(),
            binders.len()
        ),
        (7, 9, 1, 1, 2)
    );
}

include!("pb9_tests.rs");
include!("b0_tests.rs");
