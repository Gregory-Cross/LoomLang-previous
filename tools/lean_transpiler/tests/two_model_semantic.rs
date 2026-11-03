//! SOURCE author controls for the mandatory retained semantic-dependency boundary.
use lean_transpiler::two_model::{
    self, DeclarationId as D, Error, Offer, SemanticEdge, SemanticInput, SemanticNode as N, Subject,
};
use master_graph_types::{
    canonical::sha256,
    composition::{Account, Limits},
};
const RAW: &[u8] = include_bytes!("fixtures/two_model_b.ndjson");
const EXPECTED: &[u8] = include_bytes!("fixtures/expected_selection_b.json");
const OFFERS: [Offer; 2] = [
    Offer {
        table: [0, 0, 0, 1],
    },
    Offer {
        table: [0, 1, 1, 1],
    },
];
const AND_DEFINITION_EDGE: SemanticEdge = SemanticEdge {
    requiring: N::Model(Subject::And),
    required: N::Declaration(D::AndDefinition),
};
const AND_CORRESPONDENCE_EDGE: SemanticEdge = SemanticEdge {
    requiring: N::Model(Subject::And),
    required: N::InstanceOperation(Subject::And),
};
fn account() -> Account {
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
fn paired_prefix() -> (SemanticInput, Account) {
    let input = two_model::retain_semantic_input(RAW, EXPECTED).unwrap();
    assert_eq!(input.graph.declarations.len(), 12);
    assert_eq!(input.correspondences.len(), 2);
    assert_eq!(input.edges.len(), 26);
    let mut account = account();
    let group = two_model::receive(RAW, EXPECTED, &input, &OFFERS, &mut account).unwrap();
    assert_eq!(group.models()[0].table(), [0, 0, 0, 1]);
    assert_eq!(group.models()[1].table(), [0, 1, 1, 1]);
    assert_eq!(group.closure_declarations(), 64);
    group.release(&mut account);
    assert_eq!(account.live(), 27);
    (input, account)
}
fn remove_declaration(input: &mut SemanticInput, id: D) {
    let before = input.graph.declarations.len();
    let declarations = std::mem::take(&mut input.graph.declarations);
    input.graph.declarations = declarations
        .into_vec()
        .into_iter()
        .filter(|d| d.qualified_name != id.structured_name())
        .collect();
    assert_eq!(input.graph.declarations.len() + 1, before);
}
fn missing(input: &SemanticInput, offers: &[Offer], account: &mut Account, expected: SemanticEdge) {
    let first = two_model::receive(RAW, EXPECTED, input, offers, account).unwrap_err();
    let Error::MissingSemanticDependency { edge } = first else {
        panic!("wrong first guard: {first:?}")
    };
    assert_eq!(edge, expected);
    assert_eq!(account.live(), 27);
    println!("SOURCE Q2 first_guard=MissingSemanticDependency edge={edge:?} account_live=27");
}
#[test]
fn stage2_b_q2_missing_definition_first_guard() {
    let (mut input, mut account) = paired_prefix();
    let raw_pin = sha256(RAW);
    let selection_pin = sha256(EXPECTED);
    let edges = input.edges.clone();
    assert!(edges.contains(&AND_DEFINITION_EDGE));
    remove_declaration(&mut input, D::AndDefinition);
    assert_eq!(input.edges, edges);
    // Full original capture, selection and valid offered tables remain unchanged.
    missing(&input, &OFFERS, &mut account, AND_DEFINITION_EDGE);
    assert_eq!(sha256(RAW), raw_pin);
    assert_eq!(sha256(EXPECTED), selection_pin);
}
#[test]
fn stage2_b_q2_missing_correspondence_first_guard() {
    let (mut input, mut account) = paired_prefix();
    let edges = input.edges.clone();
    assert!(edges.contains(&AND_CORRESPONDENCE_EDGE));
    // The original instance type and body remain available in both capture and retained graph.
    assert!(
        input
            .graph
            .declaration(&D::AndInstance.structured_name())
            .is_some()
    );
    input.correspondences.retain(|c| c.subject != Subject::And);
    assert_eq!(input.edges, edges);
    missing(&input, &OFFERS, &mut account, AND_CORRESPONDENCE_EDGE);
}
#[test]
fn stage2_b_q2_missing_body_first_guard() {
    let (mut input, mut account) = paired_prefix();
    let definition = input
        .graph
        .declarations
        .iter_mut()
        .find(|d| d.qualified_name == D::AndDefinition.structured_name())
        .unwrap();
    assert!(definition.body.take().is_some());
    assert!(input.edges.contains(&AND_DEFINITION_EDGE));
    missing(&input, &OFFERS, &mut account, AND_DEFINITION_EDGE);
}
#[test]
fn stage2_b_q2_all_mandatory_targets() {
    let (input, mut account) = paired_prefix();
    for id in two_model::REQUIRED_DECLARATIONS {
        let mut absent = input.clone();
        remove_declaration(&mut absent, id);
        let expected = two_model::REQUIRED_EDGES
            .iter()
            .find(|edge| edge.required == N::Declaration(id))
            .copied()
            .unwrap();
        missing(&absent, &OFFERS, &mut account, expected);
    }
    for subject in [Subject::And, Subject::Or] {
        let mut absent = input.clone();
        absent.correspondences.retain(|c| c.subject != subject);
        let expected = SemanticEdge {
            requiring: N::Model(subject),
            required: N::InstanceOperation(subject),
        };
        missing(&absent, &OFFERS, &mut account, expected);
    }
}
#[test]
fn stage2_b_q2_no_candidate_edge_weakening() {
    let (mut input, mut account) = paired_prefix();
    input.edges.retain(|e| *e != AND_DEFINITION_EDGE);
    assert!(
        input
            .graph
            .declaration(&D::AndDefinition.structured_name())
            .is_some()
    );
    missing(&input, &OFFERS, &mut account, AND_DEFINITION_EDGE);
}
#[test]
fn stage2_b_q2_closure_before_interpretation() {
    let (mut input, mut account) = paired_prefix();
    remove_declaration(&mut input, D::AndDefinition);
    let wrong = [
        Offer {
            table: [0, 1, 1, 1],
        },
        OFFERS[1],
    ];
    missing(&input, &wrong, &mut account, AND_DEFINITION_EDGE);
}
#[test]
fn stage2_b_semantic_payload_source_binding() {
    let (mut input, mut account) = paired_prefix();
    input.correspondences[0].source.operation_argument = 1441;
    let first = two_model::receive(RAW, EXPECTED, &input, &OFFERS, &mut account).unwrap_err();
    assert!(matches!(first, Error::SourceShape));
    assert_eq!(account.live(), 27);
    println!(
        "SOURCE complete retained correspondence with wrong captured argument first_guard=SourceShape"
    );
}
