//! SOURCE author positives for the exact fixed option-(b) capture/selection.
use lean_transpiler::{
    json::{self, Json},
    two_model::{self, Offer},
};
use master_graph_types::composition::{Account, Limits};
const RAW: &[u8] = include_bytes!("fixtures/two_model_b.ndjson");
const EXPECTED: &[u8] = include_bytes!("fixtures/expected_selection_b.json");
fn member<'a>(j: &'a Json, k: &str) -> &'a Json {
    let Json::Obj(xs) = j else { panic!("object") };
    &xs.iter().find(|(n, _)| n == k).unwrap().1
}
fn open() -> Account {
    Account::open(Limits {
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
    .unwrap()
}
fn receive_retained(
    source: &[u8],
    selection: &[u8],
    offers: &[Offer],
    account: &mut Account,
) -> Result<two_model::CheckedGroup, two_model::Error> {
    let semantic = two_model::retain_semantic_input(source, selection)?;
    two_model::receive(source, selection, &semantic, offers, account)
}
fn positive(index: usize) {
    let oracle = two_model::read_selection(EXPECTED).unwrap();
    let Json::Arr(rows) = member(&oracle, "models") else {
        panic!("models")
    };
    let Json::Arr(expected) = member(&rows[index], "expected_table") else {
        panic!("table")
    };
    let independently_expected: Vec<u8> = expected
        .iter()
        .map(|v| {
            let Json::Int(n) = v else { panic!("cell") };
            *n as u8
        })
        .collect();
    // Candidate construction does not read the external expected-selection table.
    let offers = [
        Offer {
            table: [0, 0, 0, 1],
        },
        Offer {
            table: [0, 1, 1, 1],
        },
    ];
    let mut a = open();
    let group = receive_retained(RAW, EXPECTED, &offers, &mut a).unwrap();
    assert_eq!(group.populations(), [1, 1, 1]);
    assert_eq!(group.closure_declarations(), 64);
    assert_eq!(
        group.models()[index].table().as_slice(),
        independently_expected.as_slice()
    );
    let Json::Int(query) = member(
        member(member(&oracle, "query"), "expected"),
        if index == 0 { "AND" } else { "OR" },
    ) else {
        panic!("query")
    };
    assert_eq!(u64::from(group.models()[index].raw_query()), *query);
    assert_eq!(group.models()[0].source.line, 1769);
    assert_eq!(group.models()[1].source.line, 1785);
    assert_eq!(group.models()[0].source.operation_line, 56);
    assert_eq!(group.models()[1].source.operation_line, 63);
    assert_eq!(group.closure().len(), 64);
    assert_ne!(
        group.models()[0].source.line_digest,
        group.models()[1].source.line_digest
    );
    assert_ne!(group.models()[0].content_key, group.models()[1].content_key);
    println!(
        "SOURCE two_model_b subject={index} table={:?} raw_op_false_true={} closure=64 populations={:?}",
        group.models()[index].table(),
        group.models()[index].raw_query(),
        group.populations()
    );
    group.release(&mut a);
    assert_eq!(a.live(), 27);
}
#[test]
fn stage2_b_genuine_and_positive() {
    positive(0)
}
#[test]
fn stage2_b_genuine_or_positive() {
    positive(1)
}

#[test]
fn stage2_b_selection_document_raw_pin() {
    assert_eq!(EXPECTED.len(), two_model::SELECTION_BYTES);
    assert!(two_model::read_selection(EXPECTED).is_ok());
    // Insignificant whitespace is still part of the immutable raw identity.
    let mut changed = EXPECTED.to_vec();
    let at = changed.iter().position(|b| *b == b'\n').unwrap();
    changed[at] = b' ';
    assert!(matches!(
        two_model::read_selection(&changed),
        Err(two_model::Error::Context)
    ));
    assert!(matches!(
        two_model::read_selection(&EXPECTED[..EXPECTED.len() - 1]),
        Err(two_model::Error::Context)
    ));
    println!("SOURCE selection raw length/SHA pin and fixed multiline read PASS");
}

#[test]
fn stage2_b_ndjson_multiline_still_refused() {
    use lean_transpiler::ndjson::{self, DecodeErrorKind};
    let error = json::parse(std::str::from_utf8(EXPECTED).unwrap()).unwrap_err();
    assert_eq!(error.offset, 1);
    assert_eq!(error.kind, json::JsonErrorKind::UnexpectedByte(b'\n'));
    let error = ndjson::decode(EXPECTED).unwrap_err();
    assert_eq!(error.line, 1);
    assert_eq!(
        error.kind,
        DecodeErrorKind::Json(json::JsonErrorKind::UnexpectedEnd)
    );
    // The original complete capture still follows the unchanged record path.
    assert!(ndjson::decode(RAW).is_ok());
    println!("SOURCE fixed multiline selection refused on NDJSON line1; raw capture decoded");
}

#[test]
fn stage2_b_q1_wrong_operation_rehashed() {
    use master_graph_types::canonical::sha256;
    let lawful_or = [0, 1, 1, 1];
    let op = |a: usize, b: usize| usize::from(lawful_or[2 * a + b]);
    for a in 0..2 {
        for b in 0..2 {
            for c in 0..2 {
                assert_eq!(op(op(a, b), c), op(a, op(b, c)));
            }
        }
    }
    let original = [
        Offer {
            table: [0, 0, 0, 1],
        },
        Offer { table: lawful_or },
    ];
    let mut account = open();
    let group = receive_retained(RAW, EXPECTED, &original, &mut account).unwrap();
    let and_source = group.models()[0].source.clone();
    assert_eq!(and_source.line, 1769);
    assert_eq!(and_source.operation_line, 56);
    let mut changed_content = Vec::from(two_model::PROFILE.as_bytes());
    changed_content.extend_from_slice(&group.structure_key().reference());
    changed_content.extend_from_slice(&lawful_or);
    let rehashed = sha256(&changed_content);
    assert_ne!(rehashed, group.models()[0].content_key);
    assert_eq!(rehashed, group.models()[1].content_key);
    group.release(&mut account);
    assert_eq!(account.live(), 27);
    // Offer has no supplied-key field: the rehash above establishes candidate coherence;
    // the actual receiver boundary takes tables under the immutable selected source bindings.
    let changed = [Offer { table: lawful_or }, Offer { table: lawful_or }];
    let first = receive_retained(RAW, EXPECTED, &changed, &mut account).unwrap_err();
    assert!(matches!(first, two_model::Error::InterpretationMismatch));
    assert_eq!(account.live(), 27);
    println!(
        "SOURCE Q1 first_guard={first:?} lawful_OR_rehashed=true AND_source_line={} account_live=27",
        and_source.line
    );
}

#[test]
fn stage2_b_q3_incomplete_selected_group() {
    let oracle = two_model::read_selection(EXPECTED).unwrap();
    let Json::Arr(models) = member(&oracle, "models") else {
        panic!("models")
    };
    assert_eq!(models.len(), 2);
    assert_eq!(member(&models[0], "subject"), &Json::Str("AND".into()));
    assert_eq!(member(&models[1], "subject"), &Json::Str("OR".into()));
    let mut account = open();
    let first = receive_retained(
        RAW,
        EXPECTED,
        &[Offer {
            table: [0, 0, 0, 1],
        }],
        &mut account,
    )
    .unwrap_err();
    assert!(matches!(first, two_model::Error::IncompleteSelectedGroup));
    assert_eq!(account.live(), 27);
    // A malformed remaining AND is refused at its interpretation check before missing OR.
    let prefix = receive_retained(
        RAW,
        EXPECTED,
        &[Offer {
            table: [0, 1, 1, 1],
        }],
        &mut account,
    )
    .unwrap_err();
    assert!(matches!(prefix, two_model::Error::InterpretationMismatch));
    assert_eq!(account.live(), 27);
    println!(
        "SOURCE Q3 first_guard={first:?} expected_group=AND,OR offered=AND account_live=27; bad_AND_prefix={prefix:?}"
    );
}
