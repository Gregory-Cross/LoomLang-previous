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
