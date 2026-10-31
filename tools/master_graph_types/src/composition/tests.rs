//! B1a controls: CONTROLS section 1 (I01 to I18), section 5 (M06, M07) and section 7 (R01 to R04,
//! R09, R10, R12), plus the R1 controls for Codex C's C129-1 to C129-8 and the two contract rulings.
//! Expected bytes and keys come from the paper vectors; expected meter operands come from grammar,
//! fixture and layout enumeration, never from a successful meter replay. Each negative first runs its
//! unchanged subject through the same entry point.

use std::collections::BTreeSet;
use std::mem::size_of;

use super::fixtures::{
    self, MONOID_SOURCE, MONOID_WITHOUT_RIGHT_UNIT_SOURCE, OCCURRENCE_VECTORS, RECORD_VECTORS,
    SECOND_MONOID_SOURCE, TemplateKeys, WIDE_MONOID_SOURCE, ample, app, law, name, operation, p0,
    signature, sort_occurrence, var,
};
use super::formation::{
    FormedStructure, declare, form_structure, intern_template, occurrence_index,
    positional_bindings, validate_template,
};
use super::meter::{
    Account, CounterId, Debit, EVENT_REGISTRY_ID, EVENT_REGISTRY_PREFIX, Event, Limits,
    REFUSAL_BYTES, Refusal,
};
use super::pool::ContentPool;
use super::reconstruct::{
    check_source_fidelity, reconstruct_declaration, reconstruct_structure, slot_layouts,
};
use super::storage;
use super::syntax::{
    AnchorKind, Convention, Declaration, LawTemplate, NameSegment, OperationTemplate, Signature,
    SortTemplate, SourceAnchor, Structure, Template, Term, Universe, decode_declaration,
    decode_structure, decode_template,
};
use super::synthetic::{SYNTHETIC_PROFILE_ID, SYNTHETIC_PROFILE_LINE, select_synthetic_source};
use super::wire::{self, Domain, Key, PROFILE, PROFILE_PREIMAGE, Sha256};
use super::{
    Binding, CompositionError, Mismatch, OccurrenceKind, ProfileField, Reference, SlotRef, TagField,
};

const TEMPLATE_NAMES: [&str; 6] = ["Sort", "Mul", "One", "Assoc", "LeftId", "RightId"];

fn open(limits: Limits) -> Account {
    Account::open(limits).expect("account")
}

fn ample_account() -> Account {
    open(ample())
}

fn with(mut limits: Limits, change: impl FnOnce(&mut Limits)) -> Limits {
    change(&mut limits);
    limits
}

fn hex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).expect("hex"))
        .collect()
}

fn digest_of(text: &str) -> [u8; 32] {
    let mut value = [0_u8; 32];
    value.copy_from_slice(&hex(text));
    value
}

/// One paper record: domain, SHA-256 and complete `E` bytes.
fn vector(label: &str) -> (Domain, [u8; 32], Vec<u8>) {
    let &(_, domain, sha, bytes) = RECORD_VECTORS
        .iter()
        .find(|record| record.0 == label)
        .expect("paper vector");
    (
        Domain::from_code(domain).expect("domain"),
        digest_of(sha),
        hex(bytes),
    )
}

fn vector_key(label: &str) -> Key {
    let (domain, digest, _) = vector(label);
    Key { domain, digest }
}

struct Fixture {
    account: Account,
    pool: ContentPool,
    keys: TemplateKeys,
}

fn fixture() -> Fixture {
    let mut account = ample_account();
    let mut pool = ContentPool::with_capacity(&mut account, 64).expect("pool");
    let keys = fixtures::intern_all(&mut pool, &mut account);
    Fixture {
        account,
        pool,
        keys,
    }
}

fn refused<T: std::fmt::Debug>(result: Result<T, CompositionError>) -> Refusal {
    match result {
        Err(CompositionError::Resource(refusal)) => refusal,
        other => panic!("expected a resource refusal, got {other:?}"),
    }
}

/// The refusal's counter, operands and registered event code.
fn assert_refusal(
    refusal: Refusal,
    counter: CounterId,
    accepted: u64,
    denied: u64,
    ceiling: u64,
    event: Event,
) {
    assert_eq!(
        (
            refusal.counter(),
            refusal.accepted(),
            refusal.denied(),
            refusal.ceiling(),
            refusal.event_code()
        ),
        (counter.code(), accepted, denied, ceiling, event.code())
    );
}

fn template_error(bytes: &[u8], account: &mut Account) -> Option<CompositionError> {
    match decode_template(bytes, account) {
        Ok(decoded) => {
            decoded.release(account);
            None
        }
        Err(error) => Some(error),
    }
}

fn structure_error(bytes: &[u8], account: &mut Account) -> Option<CompositionError> {
    match decode_structure(bytes, account) {
        Ok(decoded) => {
            decoded.release(account);
            None
        }
        Err(error) => Some(error),
    }
}

fn interned(pool: &mut ContentPool, account: &mut Account, template: Template) -> Key {
    intern_template(pool, &template, account).expect("valid template")
}

fn declared(
    pool: &mut ContentPool,
    account: &mut Account,
    source: SourceAnchor,
    parts: &[&str],
    structure: Key,
) -> Key {
    let declaration = Declaration {
        source,
        name: name(parts),
        structure,
    };
    declare(pool, &declaration, account).expect("declared")
}

fn synthetic_anchor(source: &[u8], account: &mut Account) -> SourceAnchor {
    SourceAnchor::of(AnchorKind::SyntheticFixture, source, account).expect("anchor")
}

/// A claim for stored bytes that the builder never formed (for checker-only refusals).
fn claim(key: Key) -> FormedStructure {
    FormedStructure {
        key,
        populations: [1, 1, 1],
        occurrence_keys: vec![[0; 32]; 3],
        law_sorts: vec![0],
        footprint: 0,
    }
}

fn at(kind: OccurrenceKind, slot: u32) -> SlotRef {
    SlotRef { kind, slot }
}

#[test]
fn profile_identifier_and_header_are_exact() {
    let mut hasher = Sha256::new();
    hasher.update(PROFILE_PREIMAGE);
    assert_eq!(hasher.finish(), PROFILE);
    let header = wire::header(Domain::Structure);
    assert_eq!(header.len(), wire::HEADER_BYTES);
    assert_eq!(&header[..17], b"LOOM\0COMPOSITION\0");
    assert_eq!(&header[17..23], &[1, 0, 1, 0, 0x04, 0x01]);
    assert_eq!(&header[23..], &PROFILE);
    assert_eq!(wire::OCCURRENCE_PREIMAGE_BYTES, 94);
    let mut hasher = Sha256::new();
    hasher.update(SYNTHETIC_PROFILE_LINE);
    assert_eq!(hasher.finish(), SYNTHETIC_PROFILE_ID);
}

#[test]
fn streaming_sha256_matches_the_crate_digest() {
    let data: Vec<u8> = (0..300_u32).map(|index| (index * 7 + 3) as u8).collect();
    for length in 0..=data.len() {
        let expected = crate::canonical::sha256(&data[..length]);
        let mut whole = Sha256::new();
        whole.update(&data[..length]);
        assert_eq!(whole.finish(), expected, "length {length}");
        let cut = length / 3;
        let mut split = Sha256::new();
        split.update(&data[..cut]);
        split.update(&data[cut..length]);
        assert_eq!(split.finish(), expected, "split length {length}");
    }
}

#[test]
fn i01_six_templates_reproduce_the_paper_vectors() {
    let Fixture {
        mut account,
        pool,
        keys,
    } = fixture();
    let unique: BTreeSet<Key> = keys.all().into_iter().collect();
    assert_eq!(unique.len(), 6);
    for (key, label) in keys.all().into_iter().zip(TEMPLATE_NAMES) {
        let (domain, digest, bytes) = vector(label);
        assert_eq!(key, Key { domain, digest }, "{label}");
        assert_eq!(
            pool.get(key, &mut account).expect("pooled"),
            bytes.as_slice(),
            "{label}"
        );
    }
}

#[test]
fn i01_semigroup_and_monoid_reproduce_the_paper_vectors_and_occurrence_keys() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    for (formed, label) in [(&semigroup, "SG"), (&monoid, "MON")] {
        let (domain, digest, bytes) = vector(label);
        assert_eq!(formed.key(), Key { domain, digest }, "{label}");
        assert_eq!(
            pool.get(formed.key(), &mut account).expect("pooled"),
            bytes.as_slice(),
            "{label}"
        );
    }
    assert_eq!(semigroup.populations(), [1, 1, 1]);
    assert_eq!(monoid.populations(), [1, 2, 3]);
    assert_eq!(semigroup.occurrence_keys().len(), 3);
    assert_eq!(monoid.occurrence_keys().len(), 6);
    for (structure, kind, slot, sha) in OCCURRENCE_VECTORS {
        let formed = if structure == "SG" {
            &semigroup
        } else {
            &monoid
        };
        let kind = OccurrenceKind::ALL[usize::from(kind)];
        assert_eq!(
            formed.occurrence(kind, slot),
            Ok(Key {
                domain: Domain::Occurrence,
                digest: digest_of(sha),
            }),
            "{structure} {kind:?} {slot}"
        );
    }
}

#[test]
fn i01_monoid_holds_no_semigroup_key_and_the_checker_agrees() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let monoid_bytes = pool.get(monoid.key(), &mut account).expect("MON").to_vec();
    let digest = semigroup.key().digest;
    assert!(
        !monoid_bytes
            .windows(digest.len())
            .any(|window| window == &digest[..])
    );
    let reference = semigroup.key().reference();
    assert!(
        !monoid_bytes
            .windows(reference.len())
            .any(|window| window == &reference[..])
    );
    for formed in [&semigroup, &monoid] {
        let receipt =
            reconstruct_structure(&pool, formed, &mut account).expect("independent reconstruction");
        assert_eq!(receipt.key(), formed.key());
        assert_eq!(receipt.populations(), formed.populations());
    }
}

#[test]
fn i01_builder_decoders_round_trip_the_paper_bytes() {
    let Fixture {
        mut account, keys, ..
    } = fixture();
    let live = account.live();
    for (template, label) in fixtures::templates().into_iter().zip(TEMPLATE_NAMES) {
        let (_, _, bytes) = vector(label);
        let decoded = decode_template(&bytes, &mut account).expect("decodes");
        assert_eq!(decoded.value(), &template, "{label}");
        let equation = match label {
            "Assoc" | "LeftId" | "RightId" => Some(0),
            _ => None,
        };
        assert_eq!(
            validate_template(decoded.value(), &mut account),
            Ok(equation),
            "{label}"
        );
        decoded.release(&mut account);
    }
    let (_, _, bytes) = vector("MON");
    let decoded = decode_structure(&bytes, &mut account).expect("decodes");
    assert_eq!(decoded.value(), &fixtures::monoid(&keys));
    decoded.release(&mut account);
    assert_eq!(account.live(), live);
}

#[test]
fn i02_one_content_under_two_declarations() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let first = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let again = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("again");
    assert_eq!(first.key(), again.key());
    assert_eq!(first.occurrence_keys(), again.occurrence_keys());
    let subjects: [(&[u8], [&str; 2]); 2] = [
        (MONOID_SOURCE, ["Loom", "Monoid"]),
        (SECOND_MONOID_SOURCE, ["Fixture", "MonoidCore"]),
    ];
    let mut declarations = Vec::new();
    for (source, parts) in subjects {
        let anchor = synthetic_anchor(source, &mut account);
        declarations.push(declared(
            &mut pool,
            &mut account,
            anchor,
            &parts,
            first.key(),
        ));
    }
    assert_ne!(declarations[0], declarations[1]);
    let occurrence = first.occurrence(OccurrenceKind::Law, 0).expect("law 0");
    assert_ne!((declarations[0], occurrence), (declarations[1], occurrence));
    for (declaration, (source, _)) in declarations.iter().zip(subjects) {
        let receipt = reconstruct_declaration(&pool, *declaration, source, &mut account)
            .expect("anchor and internal formation");
        assert_eq!(receipt.require(*declaration, first.key()), Ok(()));
        let selection = select_synthetic_source(source, &mut account).expect("census");
        let fidelity = check_source_fidelity(&pool, *declaration, &selection, &mut account)
            .expect("each declaration is faithful to its own source");
        assert_eq!(fidelity.require(*declaration, first.key()), Ok(()));
        selection.release(&mut account);
    }
}

#[test]
fn i03_one_operation_template_in_two_slots_stays_two_occurrences() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let first = form_structure(
        &mut pool,
        &fixtures::same_shaped_pair(&keys, 0),
        &mut account,
    )
    .expect("assoc on slot 0");
    let second = form_structure(
        &mut pool,
        &fixtures::same_shaped_pair(&keys, 1),
        &mut account,
    )
    .expect("assoc on slot 1");
    assert_eq!(first.populations(), [1, 2, 1]);
    assert_ne!(
        first.occurrence(OccurrenceKind::Operation, 0),
        first.occurrence(OccurrenceKind::Operation, 1)
    );
    assert_ne!(first.key(), second.key());
    assert_ne!(
        first.occurrence(OccurrenceKind::Law, 0),
        second.occurrence(OccurrenceKind::Law, 0)
    );
    for formed in [&first, &second] {
        reconstruct_structure(&pool, formed, &mut account).expect("reconstructs");
    }
}

#[test]
fn i04_two_same_universe_sort_slots_remain_two() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let two_sorts = |operation_sort: u32| Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(&keys), sort_occurrence(&keys)],
        operations: vec![operation(keys.mul, vec![operation_sort])],
        laws: vec![],
    };
    let on_first = form_structure(&mut pool, &two_sorts(0), &mut account).expect("forms");
    let on_second = form_structure(&mut pool, &two_sorts(1), &mut account).expect("forms");
    assert_eq!(on_first.populations(), [2, 1, 0]);
    assert_ne!(
        on_first.occurrence(OccurrenceKind::Sort, 0),
        on_first.occurrence(OccurrenceKind::Sort, 1)
    );
    assert_ne!(on_first.key(), on_second.key());
    for formed in [&on_first, &on_second] {
        reconstruct_structure(&pool, formed, &mut account).expect("reconstructs");
    }
}

#[test]
fn i05_argument_order_and_multiplicity_are_kept() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let ternary = |arguments: Vec<u32>| {
        Template::Operation(OperationTemplate {
            universe_parameters: 1,
            sorts: vec![p0(), p0()],
            signature: signature(arguments, 0),
        })
    };
    let first_twice = interned(&mut pool, &mut account, ternary(vec![0, 0, 1]));
    let interleaved = interned(&mut pool, &mut account, ternary(vec![0, 1, 0]));
    assert_ne!(first_twice, interleaved);
    let law_template = Template::Law(LawTemplate {
        universe_parameters: 1,
        sorts: vec![p0(), p0()],
        operations: vec![signature(vec![0, 0, 1], 0)],
        variables: vec![0, 0, 1],
        left: app(0, vec![var(0), var(1), var(2)]),
        right: var(0),
    });
    let law_key = interned(&mut pool, &mut account, law_template);
    let with_operation = |template: Key| Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(&keys), sort_occurrence(&keys)],
        operations: vec![operation(template, vec![0, 1])],
        laws: vec![law(law_key, vec![0, 1], vec![0])],
    };
    let formed =
        form_structure(&mut pool, &with_operation(first_twice), &mut account).expect("same order");
    reconstruct_structure(&pool, &formed, &mut account).expect("reconstructs");
    let before = pool.len();
    assert_eq!(
        form_structure(&mut pool, &with_operation(interleaved), &mut account),
        Err(CompositionError::SignatureMismatch {
            at: at(OccurrenceKind::Law, 0),
            formal_operation: 0,
        })
    );
    assert_eq!(pool.len(), before);
}

#[test]
fn i06_names_and_variable_spelling_do_not_enter_content() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let xyz = interned(
        &mut pool,
        &mut account,
        fixtures::associativity_named(["x", "y", "z"]),
    );
    let abc = interned(
        &mut pool,
        &mut account,
        fixtures::associativity_named(["a", "b", "c"]),
    );
    assert_eq!(xyz, keys.assoc);
    assert_eq!(abc, keys.assoc);
    let formed = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let anchor = synthetic_anchor(MONOID_SOURCE, &mut account);
    let first = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        formed.key(),
    );
    let second = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Algebra", "Monoid"],
        formed.key(),
    );
    assert_ne!(first, second);
    assert_eq!(formed.key(), vector_key("MON"));
}

#[test]
fn i07_profile_universe_arity_and_convention_changes_are_visible() {
    let mut account = ample_account();
    let (_, _, sort) = vector("Sort");
    assert_eq!(template_error(&sort, &mut account), None);
    for (offset, field) in [
        (17, ProfileField::Version),
        (19, ProfileField::DigestAlgorithm),
        (23, ProfileField::Profile),
    ] {
        let mut changed = sort.clone();
        changed[offset] ^= 0x02;
        assert_eq!(
            template_error(&changed, &mut account),
            Some(CompositionError::UnsupportedProfile { field })
        );
    }
    let mut pool = ContentPool::with_capacity(&mut account, 16).expect("pool");
    let max = |left: u32, right: u32| {
        Template::Sort(SortTemplate {
            universe_parameters: 2,
            universe: Universe::Max(
                Box::new(Universe::Param(left)),
                Box::new(Universe::Param(right)),
            ),
        })
    };
    let imax = Template::Sort(SortTemplate {
        universe_parameters: 2,
        universe: Universe::IMax(Box::new(Universe::Param(0)), Box::new(Universe::Param(1))),
    });
    let max_01 = interned(&mut pool, &mut account, max(0, 1));
    let max_10 = interned(&mut pool, &mut account, max(1, 0));
    let imax_01 = interned(&mut pool, &mut account, imax);
    assert_ne!(max_01, max_10);
    assert_ne!(max_01, imax_01);
    let op_template = |arguments: Vec<u32>, convention: Convention| {
        Template::Operation(OperationTemplate {
            universe_parameters: 1,
            sorts: vec![p0()],
            signature: Signature {
                arguments,
                result: 0,
                convention,
            },
        })
    };
    let curried = interned(
        &mut pool,
        &mut account,
        op_template(vec![0, 0], Convention::Curried),
    );
    let tupled = interned(
        &mut pool,
        &mut account,
        op_template(vec![0, 0], Convention::Tupled),
    );
    let ternary = interned(
        &mut pool,
        &mut account,
        op_template(vec![0, 0, 0], Convention::Curried),
    );
    let unit_curried = interned(
        &mut pool,
        &mut account,
        op_template(vec![], Convention::Curried),
    );
    let unit_tupled = interned(
        &mut pool,
        &mut account,
        op_template(vec![], Convention::Tupled),
    );
    assert_eq!(curried, vector_key("Mul"));
    assert_eq!(unit_curried, vector_key("One"));
    let distinct: BTreeSet<Key> = [curried, tupled, ternary, unit_curried, unit_tupled]
        .into_iter()
        .collect();
    assert_eq!(distinct.len(), 5);
}

#[test]
fn i08_same_shaped_operation_slots_permute_with_their_laws() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let original = form_structure(
        &mut pool,
        &fixtures::same_shaped_pair(&keys, 0),
        &mut account,
    )
    .expect("associativity on slot 0");
    // The permutation (0 1) of two Tmul slots, with the law rebound consistently to slot 1.
    let permuted = form_structure(
        &mut pool,
        &fixtures::same_shaped_pair(&keys, 1),
        &mut account,
    )
    .expect("the same presentation under the permutation");
    assert_eq!(original.populations(), permuted.populations());
    assert_ne!(original.key(), permuted.key());
    for (before, after) in original
        .occurrence_keys()
        .iter()
        .zip(permuted.occurrence_keys())
    {
        assert_ne!(before, after);
    }
    for formed in [&original, &permuted] {
        reconstruct_structure(&pool, formed, &mut account).expect("reconstructs");
    }
    let stored = pool
        .get(permuted.key(), &mut account)
        .expect("stored")
        .to_vec();
    let decoded = decode_structure(&stored, &mut account).expect("decodes");
    assert_eq!(decoded.value().laws[0].operations, vec![1]);
    decoded.release(&mut account);
}

#[test]
fn i08_unlike_operation_slots_swapped_and_rebound_change_every_key() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let swapped_input = Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(&keys)],
        operations: vec![operation(keys.one, vec![0]), operation(keys.mul, vec![0])],
        laws: vec![
            law(keys.assoc, vec![0], vec![1]),
            law(keys.left, vec![0], vec![1, 0]),
            law(keys.right, vec![0], vec![1, 0]),
        ],
    };
    let swapped =
        form_structure(&mut pool, &swapped_input, &mut account).expect("consistently rebound");
    assert_ne!(swapped.key(), monoid.key());
    assert_eq!(swapped.populations(), monoid.populations());
    for (before, after) in monoid
        .occurrence_keys()
        .iter()
        .zip(swapped.occurrence_keys())
    {
        assert_ne!(before, after);
    }
    reconstruct_structure(&pool, &swapped, &mut account).expect("reconstructs");
    let mut unbound = fixtures::monoid(&keys);
    unbound.operations.swap(0, 1);
    assert_eq!(
        form_structure(&mut pool, &unbound, &mut account),
        Err(CompositionError::SignatureMismatch {
            at: at(OccurrenceKind::Law, 0),
            formal_operation: 0,
        })
    );
}

fn count_mismatch(
    kind: OccurrenceKind,
    slot: u32,
    binding: Binding,
    expected: u64,
    found: u64,
) -> CompositionError {
    CompositionError::BindingCountMismatch {
        at: at(kind, slot),
        binding,
        expected,
        found,
    }
}

#[test]
fn i09_binding_count_mismatch_comes_before_any_binding_is_used() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("baseline");
    let before = pool.len();
    let mut cases = Vec::new();
    let mut input = fixtures::monoid(&keys);
    input.sorts[0].universes = vec![p0(), p0()];
    cases.push((
        input,
        count_mismatch(OccurrenceKind::Sort, 0, Binding::Universe, 1, 2),
    ));
    let mut input = fixtures::monoid(&keys);
    input.operations[0].universes = vec![];
    cases.push((
        input,
        count_mismatch(OccurrenceKind::Operation, 0, Binding::Universe, 1, 0),
    ));
    let mut input = fixtures::monoid(&keys);
    input.operations[0].sorts = vec![0, 7];
    cases.push((
        input,
        count_mismatch(OccurrenceKind::Operation, 0, Binding::Sort, 1, 2),
    ));
    let mut input = fixtures::monoid(&keys);
    input.laws[0].sorts = vec![];
    cases.push((
        input,
        count_mismatch(OccurrenceKind::Law, 0, Binding::Sort, 1, 0),
    ));
    let mut input = fixtures::monoid(&keys);
    input.laws[1].operations = vec![9];
    cases.push((
        input,
        count_mismatch(OccurrenceKind::Law, 1, Binding::Operation, 2, 1),
    ));
    for (input, expected) in cases {
        assert_eq!(
            form_structure(&mut pool, &input, &mut account).map(|formed| formed.key()),
            Err(expected)
        );
    }
    assert_eq!(pool.len(), before);
}

#[test]
fn i10_out_of_scope_indices_refuse_at_the_intended_reference() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let scope = |at: Option<SlotRef>, reference: Reference, index: u64, bound: u64| {
        CompositionError::OutOfScope {
            at,
            reference,
            index,
            bound,
        }
    };
    let sort_with = |index: u32| {
        Template::Sort(SortTemplate {
            universe_parameters: 1,
            universe: Universe::Param(index),
        })
    };
    assert_eq!(validate_template(&sort_with(0), &mut account), Ok(None));
    assert_eq!(
        validate_template(&sort_with(1), &mut account),
        Err(scope(None, Reference::UniverseParameter, 1, 1))
    );
    let operation_with = |argument: u32| {
        Template::Operation(OperationTemplate {
            universe_parameters: 1,
            sorts: vec![p0()],
            signature: signature(vec![argument, 0], 0),
        })
    };
    assert_eq!(
        validate_template(&operation_with(0), &mut account),
        Ok(None)
    );
    assert_eq!(
        validate_template(&operation_with(1), &mut account),
        Err(scope(None, Reference::FormalSort, 1, 1))
    );
    let law_with = |left: Term, right: Term| {
        Template::Law(LawTemplate {
            universe_parameters: 1,
            sorts: vec![p0()],
            operations: vec![signature(vec![0, 0], 0)],
            variables: vec![0, 0, 0],
            left,
            right,
        })
    };
    let associated = || app(0, vec![app(0, vec![var(0), var(1)]), var(2)]);
    let reassociated = |last: u32| app(0, vec![var(0), app(0, vec![var(1), var(last)])]);
    assert_eq!(
        validate_template(&law_with(associated(), reassociated(2)), &mut account),
        Ok(Some(0))
    );
    assert_eq!(
        validate_template(&law_with(associated(), reassociated(3)), &mut account),
        Err(scope(None, Reference::Variable, 3, 3))
    );
    assert_eq!(
        validate_template(
            &law_with(app(1, vec![var(0), var(1)]), associated()),
            &mut account
        ),
        Err(scope(None, Reference::FormalOperation, 1, 1))
    );
    form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("baseline");
    let mut input = fixtures::monoid(&keys);
    input.operations[0].sorts = vec![1];
    assert_eq!(
        form_structure(&mut pool, &input, &mut account).map(|formed| formed.key()),
        Err(scope(
            Some(at(OccurrenceKind::Operation, 0)),
            Reference::SortSlot,
            1,
            1
        ))
    );
    let mut input = fixtures::monoid(&keys);
    input.laws[0].operations = vec![2];
    assert_eq!(
        form_structure(&mut pool, &input, &mut account).map(|formed| formed.key()),
        Err(scope(
            Some(at(OccurrenceKind::Law, 0)),
            Reference::OperationSlot,
            2,
            2
        ))
    );
    let mut input = fixtures::monoid(&keys);
    input.sorts[0].universes = vec![Universe::Param(1)];
    assert_eq!(
        form_structure(&mut pool, &input, &mut account).map(|formed| formed.key()),
        Err(scope(
            Some(at(OccurrenceKind::Sort, 0)),
            Reference::UniverseParameter,
            1,
            1
        ))
    );
}

#[test]
fn i10_type_errors_and_unused_formals_refuse() {
    let mut account = ample_account();
    let law_template =
        |sorts: usize, operations: Vec<Signature>, variables: Vec<u32>, left: Term, right: Term| {
            Template::Law(LawTemplate {
                universe_parameters: 1,
                sorts: vec![p0(); sorts],
                operations,
                variables,
                left,
                right,
            })
        };
    let associated = || app(0, vec![app(0, vec![var(0), var(1)]), var(2)]);
    let reassociated = || app(0, vec![var(0), app(0, vec![var(1), var(2)])]);
    let binary = || vec![signature(vec![0, 0], 0)];
    // Arity: the unchanged associativity law, then its root applied to one argument.
    assert_eq!(
        validate_template(
            &law_template(1, binary(), vec![0, 0, 0], associated(), reassociated()),
            &mut account
        ),
        Ok(Some(0))
    );
    assert_eq!(
        validate_template(
            &law_template(
                1,
                binary(),
                vec![0, 0, 0],
                app(0, vec![app(0, vec![var(0), var(1)])]),
                reassociated()
            ),
            &mut account
        ),
        Err(CompositionError::ArityMismatch {
            operation: 0,
            expected: 2,
            found: 1,
        })
    );
    // Argument sort: a valid two-sort law, then its second variable moved to the first sort.
    let mixed = || vec![signature(vec![0, 1], 0)];
    assert_eq!(
        validate_template(
            &law_template(2, mixed(), vec![0, 1], app(0, vec![var(0), var(1)]), var(0)),
            &mut account
        ),
        Ok(Some(0))
    );
    assert_eq!(
        validate_template(
            &law_template(2, mixed(), vec![0, 0], app(0, vec![var(0), var(1)]), var(0)),
            &mut account
        ),
        Err(CompositionError::SortMismatch {
            expected: 1,
            found: 0,
        })
    );
    // Equation sorts: equal sides, then a right side of the other sort.
    let crossing = || vec![signature(vec![0], 1)];
    assert_eq!(
        validate_template(
            &law_template(
                2,
                crossing(),
                vec![0],
                app(0, vec![var(0)]),
                app(0, vec![var(0)])
            ),
            &mut account
        ),
        Ok(Some(1))
    );
    assert_eq!(
        validate_template(
            &law_template(2, crossing(), vec![0], app(0, vec![var(0)]), var(0)),
            &mut account
        ),
        Err(CompositionError::EquationSortMismatch { left: 1, right: 0 })
    );
    // Unused template universe parameters, including a huge declared count.
    let sort_with = |parameters: u32| {
        Template::Sort(SortTemplate {
            universe_parameters: parameters,
            universe: p0(),
        })
    };
    let unused_parameter = Err(CompositionError::UnusedFormal {
        reference: Reference::UniverseParameter,
        index: 1,
    });
    assert_eq!(validate_template(&sort_with(1), &mut account), Ok(None));
    assert_eq!(
        validate_template(&sort_with(2), &mut account),
        unused_parameter
    );
    // The huge count is refused without a matching allocation: two flags, A 4.
    let allowance = account.spent(CounterId::Allowance);
    assert_eq!(
        validate_template(&sort_with(u32::MAX), &mut account),
        unused_parameter
    );
    assert_eq!(account.spent(CounterId::Allowance) - allowance, 4);
    // Unused formal sort: Tmul, then Tmul with a second formal sort.
    let operation_over = |sorts: usize| {
        Template::Operation(OperationTemplate {
            universe_parameters: 1,
            sorts: vec![p0(); sorts],
            signature: signature(vec![0, 0], 0),
        })
    };
    assert_eq!(
        validate_template(&operation_over(1), &mut account),
        Ok(None)
    );
    assert_eq!(
        validate_template(&operation_over(2), &mut account),
        Err(CompositionError::UnusedFormal {
            reference: Reference::FormalSort,
            index: 1,
        })
    );
    // Unused formal operation and unused variable, each against the unchanged associativity law.
    assert_eq!(
        validate_template(
            &law_template(
                1,
                vec![signature(vec![0, 0], 0), signature(vec![], 0)],
                vec![0, 0, 0],
                associated(),
                reassociated()
            ),
            &mut account
        ),
        Err(CompositionError::UnusedFormal {
            reference: Reference::FormalOperation,
            index: 1,
        })
    );
    assert_eq!(
        validate_template(
            &law_template(1, binary(), vec![0, 0, 0, 0], associated(), reassociated()),
            &mut account
        ),
        Err(CompositionError::UnusedFormal {
            reference: Reference::Variable,
            index: 3,
        })
    );
}

#[test]
fn i11_indexed_bindings_refuse_duplicates_and_repeated_occurrences_stay_distinct() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    // The unchanged complete input converts first.
    let converted = positional_bindings(&[(1, 1), (0, 0)], 2, Binding::Operation, &mut account)
        .expect("complete");
    let (bound, reservation) = converted.into_parts();
    assert_eq!(bound, vec![0, 1]);
    assert_eq!(
        positional_bindings(
            &[(1, 0), (0, 0), (1, 0)],
            2,
            Binding::Operation,
            &mut account
        )
        .err(),
        Some(CompositionError::DuplicateBindingIndex { index: 1 })
    );
    assert_eq!(
        positional_bindings(&[(1, 1)], 2, Binding::Operation, &mut account).err(),
        Some(CompositionError::MissingBindingIndex { index: 0 })
    );
    assert_eq!(
        positional_bindings(&[(2, 0)], 2, Binding::Operation, &mut account).err(),
        Some(CompositionError::OutOfScope {
            at: None,
            reference: Reference::FormalOperation,
            index: 2,
            bound: 2,
        })
    );
    let mut monoid = fixtures::monoid(&keys);
    monoid.laws[1].operations = bound;
    let formed = form_structure(&mut pool, &monoid, &mut account).expect("converted input forms");
    assert_eq!(formed.key(), vector_key("MON"));
    drop(monoid);
    reservation.release(&mut account);
    let repeated = Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(&keys)],
        operations: vec![operation(keys.mul, vec![0])],
        laws: vec![
            law(keys.assoc, vec![0], vec![0]),
            law(keys.assoc, vec![0], vec![0]),
        ],
    };
    let formed = form_structure(&mut pool, &repeated, &mut account)
        .expect("duplicate-shaped laws are legal");
    assert_eq!(formed.populations(), [1, 1, 2]);
    assert_ne!(
        formed.occurrence(OccurrenceKind::Law, 0),
        formed.occurrence(OccurrenceKind::Law, 1)
    );
    reconstruct_structure(&pool, &formed, &mut account).expect("reconstructs");
}

#[test]
fn i12_coherent_law_deletion_forms_but_fails_its_source_census() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let anchor = synthetic_anchor(MONOID_SOURCE, &mut account);
    let declaration = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    let selection = select_synthetic_source(MONOID_SOURCE, &mut account).expect("census");
    let baseline = check_source_fidelity(&pool, declaration, &selection, &mut account)
        .expect("the unchanged subject is faithful");
    assert_eq!(baseline.require(declaration, monoid.key()), Ok(()));
    // Delete the right-unit law and coherently recompute every output hash.
    let altered = form_structure(
        &mut pool,
        &fixtures::monoid_without_right_unit(&keys),
        &mut account,
    )
    .expect("internally well formed");
    reconstruct_structure(&pool, &altered, &mut account).expect("internal reconstruction passes");
    let tampered = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        altered.key(),
    );
    assert_eq!(
        check_source_fidelity(&pool, tampered, &selection, &mut account),
        Err(CompositionError::SourcePopulationMismatch {
            kind: OccurrenceKind::Law,
            source: 3,
            stored: 2,
        })
    );
    selection.release(&mut account);
}

#[test]
fn i13_the_same_deletion_under_its_own_synthetic_declaration_is_a_different_subject() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let monoid_anchor = synthetic_anchor(MONOID_SOURCE, &mut account);
    let old_declaration = declared(
        &mut pool,
        &mut account,
        monoid_anchor,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    let source = MONOID_WITHOUT_RIGHT_UNIT_SOURCE;
    let formed = form_structure(
        &mut pool,
        &fixtures::monoid_without_right_unit(&keys),
        &mut account,
    )
    .expect("a genuinely different structure");
    assert_ne!(formed.key(), monoid.key());
    let anchor = synthetic_anchor(source, &mut account);
    let declaration = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "MonoidWithoutRightUnit"],
        formed.key(),
    );
    assert_ne!(declaration, old_declaration);
    let selection = select_synthetic_source(source, &mut account).expect("census");
    let fidelity = check_source_fidelity(&pool, declaration, &selection, &mut account)
        .expect("not an integrity error");
    assert_eq!(fidelity.require(declaration, formed.key()), Ok(()));
    assert_eq!(
        fidelity.require(old_declaration, monoid.key()),
        Err(CompositionError::ExpectedSubjectMismatch)
    );
    let receipt = reconstruct_declaration(&pool, declaration, source, &mut account)
        .expect("anchor and internal formation");
    assert_eq!(
        receipt.require(old_declaration, monoid.key()),
        Err(CompositionError::ExpectedSubjectMismatch)
    );
    assert_eq!(
        reconstruct_declaration(&pool, declaration, MONOID_SOURCE, &mut account),
        Err(CompositionError::SourceAnchorMismatch)
    );
    selection.release(&mut account);
}

#[test]
fn i14_a_digest_hit_with_different_bytes_is_a_collision() {
    let mut account = ample_account();
    let sort_key = vector_key("Sort");
    let (_, _, mul_bytes) = vector("Mul");
    let mut clean = ContentPool::with_capacity(&mut account, 8).expect("pool");
    assert_eq!(
        intern_template(&mut clean, &fixtures::sort_template(), &mut account),
        Ok(sort_key)
    );
    let mut pool = ContentPool::with_capacity(&mut account, 8).expect("pool");
    pool.inject_forged(sort_key, mul_bytes.clone());
    assert_eq!(
        intern_template(&mut pool, &fixtures::sort_template(), &mut account),
        Err(CompositionError::DigestCollision { key: sort_key })
    );
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    reconstruct_structure(&pool, &semigroup, &mut account).expect("baseline");
    pool.inject_forged(keys.sort, mul_bytes);
    assert_eq!(
        reconstruct_structure(&pool, &semigroup, &mut account),
        Err(CompositionError::DigestMismatch { key: keys.sort })
    );
}

#[test]
fn i15_unknown_tags_trailing_bytes_and_wrong_reference_domains_refuse() {
    let mut account = ample_account();
    let (_, _, sort) = vector("Sort");
    assert_eq!(template_error(&sort, &mut account), None);
    let mut changed = sort.clone();
    changed[59] = 5;
    assert_eq!(
        template_error(&changed, &mut account),
        Some(CompositionError::InvalidTag {
            field: TagField::Universe,
            value: 5,
        })
    );
    let mut trailing = sort.clone();
    trailing.push(0);
    assert_eq!(
        template_error(&trailing, &mut account),
        Some(CompositionError::TrailingBytes { count: 1 })
    );
    let mut unknown_domain = sort.clone();
    unknown_domain[21..23].copy_from_slice(&0x0199_u16.to_le_bytes());
    assert_eq!(
        template_error(&unknown_domain, &mut account),
        Some(CompositionError::InvalidTag {
            field: TagField::Domain,
            value: 0x0199,
        })
    );
    let (_, _, mul) = vector("Mul");
    assert_eq!(template_error(&mul, &mut account), None);
    for convention in [0_u8, 3] {
        let mut changed = mul.clone();
        changed[92] = convention;
        assert_eq!(
            template_error(&changed, &mut account),
            Some(CompositionError::InvalidTag {
                field: TagField::Convention,
                value: u64::from(convention),
            })
        );
    }
    let (_, _, assoc) = vector("Assoc");
    assert_eq!(template_error(&assoc, &mut account), None);
    let mut changed = assoc.clone();
    changed[121] = 2;
    assert_eq!(
        template_error(&changed, &mut account),
        Some(CompositionError::InvalidTag {
            field: TagField::Term,
            value: 2,
        })
    );
    let (_, _, semigroup) = vector("SG");
    assert_eq!(structure_error(&semigroup, &mut account), None);
    let mut structure_reference = semigroup.clone();
    structure_reference[67..69].copy_from_slice(&0x0104_u16.to_le_bytes());
    assert_eq!(
        structure_error(&structure_reference, &mut account),
        Some(CompositionError::InvalidTag {
            field: TagField::ReferenceDomain,
            value: 0x0104,
        })
    );
    let mut relation = semigroup.clone();
    relation.extend_from_slice(&0_u64.to_le_bytes());
    assert_eq!(
        structure_error(&relation, &mut account),
        Some(CompositionError::TrailingBytes { count: 8 })
    );
    assert_eq!(
        structure_error(&sort, &mut account),
        Some(CompositionError::UnexpectedDomain {
            found: Domain::SortTemplate,
        })
    );
    // The checker, through admitted bytes and a claim: unchanged SG first, then the extra payload.
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let formed = form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    assert_eq!(pool.admit(&semigroup, &mut account), Ok(formed.key()));
    reconstruct_structure(&pool, &formed, &mut account).expect("unchanged admitted SG");
    let admitted = pool
        .admit(&relation, &mut account)
        .expect("admitted as bytes");
    assert_eq!(
        reconstruct_structure(&pool, &claim(admitted), &mut account),
        Err(CompositionError::TrailingBytes { count: 8 })
    );
}

#[test]
fn i16_an_occurrence_key_derived_from_a_declaration_is_refused() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let mut semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    let anchor = synthetic_anchor(fixtures::SEMIGROUP_SOURCE, &mut account);
    let declaration = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Semigroup"],
        semigroup.key(),
    );
    reconstruct_structure(&pool, &semigroup, &mut account).expect("baseline");
    let forged = wire::occurrence_key(
        &mut account,
        Event::IndexOccurrenceKey,
        declaration,
        OccurrenceKind::Sort,
        0,
    )
    .expect("forged");
    assert_ne!(forged.digest, semigroup.occurrence_keys()[0]);
    semigroup.occurrence_keys[0] = forged.digest;
    assert_eq!(
        reconstruct_structure(&pool, &semigroup, &mut account),
        Err(CompositionError::OccurrenceKeyMismatch {
            at: at(OccurrenceKind::Sort, 0),
        })
    );
    // The completed population admits its one law slot, and only that.
    assert_eq!(
        semigroup
            .occurrence(OccurrenceKind::Law, 0)
            .map(|key| key.digest),
        Ok(semigroup.occurrence_keys()[2])
    );
    assert_eq!(
        semigroup.occurrence(OccurrenceKind::Law, 1),
        Err(CompositionError::OutOfScope {
            at: None,
            reference: Reference::LawSlot,
            index: 1,
            bound: 1,
        })
    );
}

#[test]
fn i17_altered_caches_are_caught_by_reconstruction() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let mut monoid =
        form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    reconstruct_structure(&pool, &monoid, &mut account).expect("baseline");
    assert_eq!(monoid.law_sorts(), &[0, 0, 0]);
    monoid.law_sorts[0] = 1;
    assert_eq!(
        reconstruct_structure(&pool, &monoid, &mut account),
        Err(CompositionError::ReconstructionMismatch {
            what: Mismatch::LawSort,
            index: 0,
        })
    );
    monoid.law_sorts[0] = 0;
    monoid.populations[2] = 2;
    assert_eq!(
        reconstruct_structure(&pool, &monoid, &mut account),
        Err(CompositionError::ReconstructionMismatch {
            what: Mismatch::Population,
            index: 2,
        })
    );
    monoid.populations[2] = 3;
    monoid.occurrence_keys.swap(1, 2);
    assert_eq!(
        reconstruct_structure(&pool, &monoid, &mut account),
        Err(CompositionError::OccurrenceKeyMismatch {
            at: at(OccurrenceKind::Operation, 0),
        })
    );
    monoid.occurrence_keys.swap(1, 2);
    monoid.law_sorts.pop();
    assert_eq!(
        reconstruct_structure(&pool, &monoid, &mut account),
        Err(CompositionError::ReconstructionMismatch {
            what: Mismatch::LawSort,
            index: 2,
        })
    );
    monoid.law_sorts.push(0);
    reconstruct_structure(&pool, &monoid, &mut account).expect("the restored claim reconstructs");
}

#[test]
fn i18_empty_structure_overflowing_count_depth_and_term_size() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let empty = Structure {
        universe_parameters: 0,
        sorts: vec![],
        operations: vec![],
        laws: vec![],
    };
    let formed = form_structure(&mut pool, &empty, &mut account).expect("empty is well formed");
    assert_eq!(formed.populations(), [0, 0, 0]);
    assert!(formed.occurrence_keys().is_empty());
    reconstruct_structure(&pool, &formed, &mut account).expect("reconstructs");

    // An impossible count refuses before any allocation, on both decoders, after the unchanged SG
    // passes the same routes.
    let (_, _, semigroup) = vector("SG");
    assert_eq!(structure_error(&semigroup, &mut account), None);
    let mut overflowing = semigroup.clone();
    overflowing[59..67].copy_from_slice(&u64::MAX.to_le_bytes());
    let overflow = CompositionError::CountExceedsInput {
        count: u64::MAX,
        remaining: 193,
    };
    let allowance = account.spent(CounterId::Allowance);
    let live = account.live();
    assert_eq!(
        structure_error(&overflowing, &mut account),
        Some(overflow.clone())
    );
    assert_eq!(
        (account.spent(CounterId::Allowance), account.live()),
        (allowance, live)
    );
    let unchanged =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    assert_eq!(pool.admit(&semigroup, &mut account), Ok(unchanged.key()));
    reconstruct_structure(&pool, &unchanged, &mut account).expect("unchanged admitted SG");
    let admitted = pool
        .admit(&overflowing, &mut account)
        .expect("admitted as bytes");
    assert_eq!(
        reconstruct_structure(&pool, &claim(admitted), &mut account),
        Err(overflow)
    );

    let deep = |successors: usize| {
        let mut bytes = wire::header(Domain::SortTemplate).to_vec();
        bytes.extend_from_slice(&1_u32.to_le_bytes());
        bytes.extend(std::iter::repeat_n(1_u8, successors));
        bytes.push(2);
        bytes.extend_from_slice(&0_u32.to_le_bytes());
        bytes
    };
    let shallow = with(ample(), |limits| limits.max_depth = 8);
    let mut account = open(shallow);
    assert_eq!(template_error(&deep(7), &mut account), None);
    let mut account = open(shallow);
    assert_refusal(
        refused(decode_template(&deep(8), &mut account)),
        CounterId::Depth,
        0,
        9,
        8,
        Event::DecodeShape,
    );
    assert_eq!(account.spent(CounterId::Read), 55 + 4 + 8);
    let nested = |levels: usize| {
        let mut universe = p0();
        for _ in 0..levels {
            universe = Universe::Succ(Box::new(universe));
        }
        Template::Sort(SortTemplate {
            universe_parameters: 1,
            universe,
        })
    };
    let mut account = open(shallow);
    assert_eq!(validate_template(&nested(7), &mut account), Ok(None));
    let mut account = open(shallow);
    assert_refusal(
        refused(validate_template(&nested(8), &mut account)),
        CounterId::Depth,
        0,
        9,
        8,
        Event::TemplateParameterCount,
    );

    let (_, _, assoc) = vector("Assoc");
    let mut account = open(with(ample(), |limits| limits.max_term_nodes = 5));
    assert_eq!(template_error(&assoc, &mut account), None);
    let mut account = open(with(ample(), |limits| limits.max_term_nodes = 4));
    assert_refusal(
        refused(decode_template(&assoc, &mut account)),
        CounterId::TermNodes,
        0,
        5,
        4,
        Event::DecodeShape,
    );
}

#[test]
fn i18_unused_structure_universe_parameters_are_kept_as_content() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    // Empty structures over contexts of 0 and 1 parameters: both form, reconstruct and differ only
    // in the declared count.
    let empty = |parameters: u32| Structure {
        universe_parameters: parameters,
        sorts: vec![],
        operations: vec![],
        laws: vec![],
    };
    let none = form_structure(&mut pool, &empty(0), &mut account).expect("p = 0");
    let one = form_structure(&mut pool, &empty(1), &mut account).expect("p = 1");
    assert_ne!(none.key(), one.key());
    let none_bytes = pool.get(none.key(), &mut account).expect("p = 0").to_vec();
    let one_bytes = pool.get(one.key(), &mut account).expect("p = 1").to_vec();
    assert_eq!((none_bytes.len(), one_bytes.len()), (83, 83));
    assert_eq!(&none_bytes[55..59], &0_u32.to_le_bytes());
    assert_eq!(&one_bytes[55..59], &1_u32.to_le_bytes());
    assert_eq!(none_bytes[..55], one_bytes[..55]);
    assert_eq!(none_bytes[59..], one_bytes[59..]);
    for formed in [&none, &one] {
        reconstruct_structure(&pool, formed, &mut account).expect("reconstructs");
    }
    // A nonempty structure with an unused second parameter is kept as declared.
    let wide = form_structure(&mut pool, &fixtures::wide_monoid(&keys), &mut account)
        .expect("unused structure parameter");
    reconstruct_structure(&pool, &wide, &mut account).expect("reconstructs");
    assert_ne!(wide.key(), vector_key("MON"));
    let wide_bytes = pool.get(wide.key(), &mut account).expect("wide").to_vec();
    assert_eq!(&wide_bytes[55..59], &2_u32.to_le_bytes());
    // An actual naming parameter 2 is out of scope of the same declared context.
    let mut input = fixtures::wide_monoid(&keys);
    input.sorts[0].universes = vec![Universe::Param(2)];
    assert_eq!(
        form_structure(&mut pool, &input, &mut account).map(|formed| formed.key()),
        Err(CompositionError::OutOfScope {
            at: Some(at(OccurrenceKind::Sort, 0)),
            reference: Reference::UniverseParameter,
            index: 2,
            bound: 2,
        })
    );
    // Template contexts must still be fully used.
    let sort_over = |parameters: u32| {
        Template::Sort(SortTemplate {
            universe_parameters: parameters,
            universe: p0(),
        })
    };
    assert_eq!(validate_template(&sort_over(1), &mut account), Ok(None));
    assert_eq!(
        validate_template(&sort_over(2), &mut account),
        Err(CompositionError::UnusedFormal {
            reference: Reference::UniverseParameter,
            index: 1,
        })
    );
}

#[test]
fn i18_source_bound_context_change_is_refused_and_a_declared_wide_context_is_valid() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let wide = form_structure(&mut pool, &fixtures::wide_monoid(&keys), &mut account)
        .expect("wide context");
    // The wide context under its own synthetic source is a valid, different subject.
    let wide_anchor = synthetic_anchor(WIDE_MONOID_SOURCE, &mut account);
    let wide_declaration = declared(
        &mut pool,
        &mut account,
        wide_anchor,
        &["Loom", "WideMonoid"],
        wide.key(),
    );
    let wide_selection = select_synthetic_source(WIDE_MONOID_SOURCE, &mut account).expect("census");
    check_source_fidelity(&pool, wide_declaration, &wide_selection, &mut account)
        .expect("faithful to its own source");
    wide_selection.release(&mut account);
    // The unchanged subject first: ordinary MON under the same source, name and selection.
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let anchor = synthetic_anchor(MONOID_SOURCE, &mut account);
    let faithful = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    let selection = select_synthetic_source(MONOID_SOURCE, &mut account).expect("census");
    let fidelity = check_source_fidelity(&pool, faithful, &selection, &mut account)
        .expect("baseline: MON is faithful to its source");
    assert_eq!(fidelity.require(faithful, monoid.key()), Ok(()));
    // Then only the bound structure changes: the wide context under the one-parameter source.
    let tampered = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        wide.key(),
    );
    assert_eq!(
        check_source_fidelity(&pool, tampered, &selection, &mut account),
        Err(CompositionError::SourceContentMismatch)
    );
    selection.release(&mut account);
}

#[test]
fn m06_legacy_and_serialized_hierarchy_bytes_are_refused() {
    let mut account = ample_account();
    let (_, _, sort) = vector("Sort");
    assert_eq!(template_error(&sort, &mut account), None);
    let legacy = crate::canonical::CanonicalWriter::artifact(
        crate::canonical::CanonicalEncodingLimits::default(),
    )
    .expect("legacy writer")
    .into_bytes();
    assert!(legacy.starts_with(b"LOOM\0MASTERGRAPH\0"));
    let migration = Some(CompositionError::LegacySchemaRequiresOfflineMigration);
    assert_eq!(template_error(&legacy, &mut account), migration);
    assert_eq!(structure_error(&legacy, &mut account), migration);
    assert_eq!(decode_declaration(&legacy, &mut account).err(), migration);
    assert_eq!(structure_error(&legacy[..20], &mut account), migration);
    let mut pool = ContentPool::with_capacity(&mut account, 4).expect("pool");
    assert_eq!(pool.admit(&legacy, &mut account).err(), migration);
    let edge = serde_json::to_vec(&crate::MasterGraphEdge::ImplementationOf {
        implementation: crate::StructureId(0),
        contract: crate::StructureId(1),
    })
    .expect("the legacy edge serializes");
    let bad_magic = Some(CompositionError::BadMagic);
    assert_eq!(template_error(&edge, &mut account), bad_magic);
    assert_eq!(structure_error(&edge, &mut account), bad_magic);
    assert_eq!(pool.admit(&edge, &mut account).err(), bad_magic);
    assert!(pool.is_empty());
}

const PRODUCTION_SOURCES: [(&str, &str); 12] = [
    ("mod.rs", include_str!("mod.rs")),
    ("b1b.rs", include_str!("b1b.rs")),
    ("exact.rs", include_str!("exact.rs")),
    ("snapshot.rs", include_str!("snapshot.rs")),
    ("meter.rs", include_str!("meter.rs")),
    ("wire.rs", include_str!("wire.rs")),
    ("syntax.rs", include_str!("syntax.rs")),
    ("formation.rs", include_str!("formation.rs")),
    ("pool.rs", include_str!("pool.rs")),
    ("reconstruct.rs", include_str!("reconstruct.rs")),
    ("storage.rs", include_str!("storage.rs")),
    ("synthetic.rs", include_str!("synthetic.rs")),
];

/// Whole-identifier occurrence of `word` in `text`.
fn mentions(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let identifier = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let mut start = 0;
    while let Some(found) = text[start..].find(word) {
        let begin = start + found;
        let end = begin + word.len();
        let before = begin == 0 || !identifier(bytes[begin - 1]);
        let after = end == bytes.len() || !identifier(bytes[end]);
        if before && after {
            return true;
        }
        start = begin + 1;
    }
    false
}

#[test]
fn m07_successor_sources_name_no_retired_path_or_generic_bypass() {
    let retired = [
        concat!("MasterGraph", "Edge"),
        concat!("MasterGraph", "Node"),
        concat!("Implementation", "Of"),
        concat!("Implementation", "MapsOp"),
        concat!("Contract", "HasOperation"),
        concat!("Contract", "HasRelation"),
        concat!("Theory", "Extension"),
        concat!("Staged", "TheoryExtension"),
        concat!("Theory", "Morphism"),
        concat!("Flattened", "TheoryView"),
        concat!("Extension", "TypedEdges"),
        concat!("theory_", "extends_theory"),
        concat!("Structure", "Id"),
        concat!("Dum", "my"),
        concat!("Oth", "er"),
        concat!("ser", "de"),
        concat!("dy", "n"),
        concat!("An", "y"),
    ];
    let fixtures_source = ("fixtures.rs", include_str!("fixtures.rs"));
    for (file, text) in PRODUCTION_SOURCES.into_iter().chain([fixtures_source]) {
        for word in retired {
            assert!(!mentions(text, word), "{file} names {word}");
        }
        let mut rest = text;
        while let Some(index) = rest.find("crate::") {
            assert!(
                rest[index..].starts_with("crate::composition"),
                "{file} reaches outside the successor module"
            );
            rest = &rest[index + 7..];
        }
    }
}

#[test]
fn xtask_marker_text_is_absent_from_the_successor_module() {
    let marker = concat!("im", "pl:");
    let others = [
        ("fixtures.rs", include_str!("fixtures.rs")),
        ("tests.rs", include_str!("tests.rs")),
        ("b1b_tests.rs", include_str!("b1b_tests.rs")),
    ];
    for (file, text) in PRODUCTION_SOURCES.into_iter().chain(others) {
        assert!(!text.contains(marker), "{file}");
    }
}

#[test]
fn r01_header_is_one_55_byte_read_and_counts_are_8_bytes() {
    let reading = |read: u64| open(with(ample(), |limits| limits.read = read));
    let (_, _, sort) = vector("Sort");
    let mut account = reading(64);
    assert_eq!(template_error(&sort, &mut account), None);
    assert_eq!(account.spent(CounterId::Read), 64);
    let mut account = reading(54);
    assert_refusal(
        refused(decode_template(&sort, &mut account)),
        CounterId::Read,
        0,
        55,
        54,
        Event::HeaderRead,
    );
    let mut account = reading(55);
    assert_refusal(
        refused(decode_template(&sort, &mut account)),
        CounterId::Read,
        55,
        4,
        55,
        Event::DecodeRead,
    );
    let (_, _, mul) = vector("Mul");
    let mut account = reading(93);
    assert_eq!(template_error(&mul, &mut account), None);
    assert_eq!(account.spent(CounterId::Read), 93);
    let mut account = reading(66);
    assert_refusal(
        refused(decode_template(&mul, &mut account)),
        CounterId::Read,
        59,
        8,
        66,
        Event::DecodeRead,
    );
    let mut account = reading(67);
    assert_refusal(
        refused(decode_template(&mul, &mut account)),
        CounterId::Read,
        67,
        1,
        67,
        Event::DecodeRead,
    );
}

#[test]
fn r01_impossible_count_refuses_before_allocation() {
    let (_, _, mul) = vector("Mul");
    let mut account = ample_account();
    assert_eq!(template_error(&mul, &mut account), None);
    let mut changed = mul.clone();
    changed[59..67].copy_from_slice(&(1_u64 << 40).to_le_bytes());
    let mut account = ample_account();
    assert_eq!(
        template_error(&changed, &mut account),
        Some(CompositionError::CountExceedsInput {
            count: 1 << 40,
            remaining: 26,
        })
    );
    assert_eq!(account.spent(CounterId::Allowance), 54);
    assert_eq!(account.live(), 27);
    assert_eq!(account.spent(CounterId::Read), 67);
}

#[test]
fn r02_template_encoding_prices_output_and_hash_exactly() {
    for (template, label) in fixtures::templates().into_iter().zip(TEMPLATE_NAMES) {
        let (domain, digest, bytes) = vector(label);
        let size = bytes.len() as u64;
        let mut account = open(with(ample(), |limits| {
            limits.output = size;
            limits.hashed = size;
        }));
        let encoded = wire::encode_object(&mut account, domain, &template).expect("exact budget");
        assert_eq!(encoded.bytes(), bytes.as_slice(), "{label}");
        assert_eq!(encoded.key(), Key { domain, digest }, "{label}");
        let mut account = open(with(ample(), |limits| limits.output = size - 1));
        assert_refusal(
            refused(wire::encode_object(&mut account, domain, &template)),
            CounterId::Output,
            0,
            size,
            size - 1,
            Event::EncodeWrite,
        );
        assert_eq!(account.spent(CounterId::Hashed), 0, "{label}: no hash");
        let mut account = open(with(ample(), |limits| limits.hashed = size - 1));
        assert_refusal(
            refused(wire::encode_object(&mut account, domain, &template)),
            CounterId::Hashed,
            0,
            size,
            size - 1,
            Event::HashWorkspace,
        );
        assert_eq!(account.live(), 27, "{label}: the region is released");
    }
}

#[test]
fn r03_structure_index_prices_every_occurrence_key() {
    for (label, hashed, occurrences) in [("SG", 260 + 3 * 94, 3), ("MON", 469 + 6 * 94, 6)] {
        // Exact success first, in one prepared pool.
        let Fixture { mut pool, keys, .. } = fixture();
        let input = if label == "SG" {
            fixtures::semigroup(&keys)
        } else {
            fixtures::monoid(&keys)
        };
        let mut account = open(with(ample(), |limits| limits.hashed = hashed));
        let formed = form_structure(&mut pool, &input, &mut account).expect("exact budget");
        assert_eq!(account.spent(CounterId::Hashed), hashed, "{label}");
        assert_eq!(formed.occurrence_keys().len(), occurrences);
        assert!(pool.holds(vector_key(label)));
        // Then the one-short denial, in an equivalent fresh pool, which must stay unpublished.
        let Fixture { mut pool, keys, .. } = fixture();
        assert!(!pool.holds(vector_key(label)));
        let input = if label == "SG" {
            fixtures::semigroup(&keys)
        } else {
            fixtures::monoid(&keys)
        };
        let mut account = open(with(ample(), |limits| limits.hashed = hashed - 1));
        assert_refusal(
            refused(form_structure(&mut pool, &input, &mut account)),
            CounterId::Hashed,
            hashed - 94,
            94,
            hashed - 1,
            Event::IndexOccurrenceKey,
        );
        assert!(!pool.holds(vector_key(label)), "{label}: nothing pooled");
    }
}

#[test]
fn r04_digest_hit_prices_both_full_lengths() {
    let comparing = |compare: u64| open(with(ample(), |limits| limits.compare = compare));
    let pool_with = |key: Key, bytes: Option<Vec<u8>>| {
        let mut setup = ample_account();
        let mut pool = ContentPool::with_capacity(&mut setup, 4).expect("pool");
        match bytes {
            Some(bytes) => pool.inject_forged(key, bytes),
            None => {
                intern_template(&mut pool, &fixtures::sort_template(), &mut setup).expect("Sort");
            }
        }
        pool
    };
    let sort_key = vector_key("Sort");
    // One probe (C 68), then the complete comparison of two 64-byte objects (C 128).
    let mut pool = pool_with(sort_key, None);
    let mut account = comparing(196);
    assert_eq!(
        intern_template(&mut pool, &fixtures::sort_template(), &mut account),
        Ok(sort_key)
    );
    assert_eq!(account.spent(CounterId::Compare), 196);
    assert_eq!(pool.len(), 1);
    let mut account = comparing(195);
    assert_refusal(
        refused(intern_template(
            &mut pool,
            &fixtures::sort_template(),
            &mut account,
        )),
        CounterId::Compare,
        68,
        128,
        195,
        Event::PoolHitCompare,
    );
    // A colliding 65-byte entry: both lengths are priced before the refusal.
    let (_, _, mut forged) = vector("Sort");
    forged.push(0);
    let mut pool = pool_with(sort_key, Some(forged.clone()));
    let mut account = comparing(197);
    assert_eq!(
        intern_template(&mut pool, &fixtures::sort_template(), &mut account),
        Err(CompositionError::DigestCollision { key: sort_key })
    );
    assert_eq!(account.spent(CounterId::Compare), 197);
    let mut pool = pool_with(sort_key, Some(forged));
    let mut account = comparing(196);
    assert_refusal(
        refused(intern_template(
            &mut pool,
            &fixtures::sort_template(),
            &mut account,
        )),
        CounterId::Compare,
        68,
        129,
        196,
        Event::PoolHitCompare,
    );
}

#[test]
fn r09_region_allowance_precedes_the_copy() {
    let template = fixtures::sort_template();
    let mut account = open(with(ample(), |limits| {
        limits.allowance = 182;
        limits.output = 64;
        limits.live = 91;
    }));
    let encoded =
        wire::encode_object(&mut account, Domain::SortTemplate, &template).expect("exact budget");
    assert_eq!(account.live_peak(), 91);
    encoded.release(&mut account);
    assert_eq!(account.live(), 27);
    // A: 54 prepaid, then 2 * 64 for the region, before the 64-byte write.
    let mut account = open(with(ample(), |limits| limits.allowance = 181));
    assert_refusal(
        refused(wire::encode_object(
            &mut account,
            Domain::SortTemplate,
            &template,
        )),
        CounterId::Allowance,
        54,
        128,
        181,
        Event::EncodeReserve,
    );
    assert_eq!(account.spent(CounterId::Output), 0);
    let mut account = open(with(ample(), |limits| {
        limits.allowance = 182;
        limits.output = 63;
    }));
    assert_refusal(
        refused(wire::encode_object(
            &mut account,
            Domain::SortTemplate,
            &template,
        )),
        CounterId::Output,
        0,
        64,
        63,
        Event::EncodeWrite,
    );
    assert_eq!(
        account.spent(CounterId::Allowance),
        182,
        "storage debit kept"
    );
    assert_eq!(account.live(), 27, "the empty region is released");
    assert_eq!(account.spent(CounterId::Hashed), 0);
    // L: 27 prepaid, plus 64 live during the write.
    let mut account = open(with(ample(), |limits| limits.live = 90));
    assert_refusal(
        refused(wire::encode_object(
            &mut account,
            Domain::SortTemplate,
            &template,
        )),
        CounterId::Live,
        27,
        64,
        90,
        Event::EncodeReserve,
    );
}

#[test]
fn r10_reconstruction_rehashes_every_record_it_checks() {
    let semigroup_hashed = 260 + 64 + 93 + 203 + 3 * 94;
    let monoid_hashed = 469 + 64 + 93 + 85 + 203 + 162 + 162 + 6 * 94;
    for (label, hashed) in [("SG", semigroup_hashed), ("MON", monoid_hashed)] {
        let Fixture {
            mut account,
            mut pool,
            keys,
        } = fixture();
        let input = if label == "SG" {
            fixtures::semigroup(&keys)
        } else {
            fixtures::monoid(&keys)
        };
        let formed = form_structure(&mut pool, &input, &mut account).expect("formed");
        let mut target = open(with(ample(), |limits| limits.hashed = hashed));
        reconstruct_structure(&pool, &formed, &mut target).expect("exact budget");
        assert_eq!(
            target.spent(CounterId::Hashed),
            hashed,
            "{label}: the supplied claim makes no check free"
        );
        let mut target = open(with(ample(), |limits| limits.hashed = hashed - 1));
        assert_refusal(
            refused(reconstruct_structure(&pool, &formed, &mut target)),
            CounterId::Hashed,
            hashed - 94,
            94,
            hashed - 1,
            Event::CheckerOccurrenceKey,
        );
    }
}

#[test]
fn r12_refusal_record_is_prepaid_and_the_first_refusal_is_kept() {
    assert_eq!(REFUSAL_BYTES, 27);
    let account = open(with(ample(), |limits| {
        limits.work = 2;
        limits.allowance = 54;
        limits.live = 27;
    }));
    assert_eq!(
        (
            account.spent(CounterId::Work),
            account.spent(CounterId::Allowance),
            account.live()
        ),
        (2, 54, 27)
    );
    let refused_open = |limits: Limits| Account::open(limits).expect_err("refused");
    assert_refusal(
        refused_open(with(ample(), |limits| limits.allowance = 53)),
        CounterId::Allowance,
        0,
        54,
        53,
        Event::OpenRecord,
    );
    assert_refusal(
        refused_open(with(ample(), |limits| limits.live = 26)),
        CounterId::Live,
        0,
        27,
        26,
        Event::OpenRecord,
    );
    assert_refusal(
        refused_open(with(ample(), |limits| limits.work = 1)),
        CounterId::Work,
        0,
        2,
        1,
        Event::OpenRecord,
    );
    let mut account = open(with(ample(), |limits| limits.output = 63));
    let first = refused(wire::encode_object(
        &mut account,
        Domain::SortTemplate,
        &fixtures::sort_template(),
    ));
    let allowance = account.spent(CounterId::Allowance);
    assert_eq!(account.refusal(), Some(first));
    assert_eq!(account.charge(Event::PoolProbe, Debit::work(1)), Err(first));
    assert_eq!(account.reserve(Event::PoolTableReserve, 1), Err(first));
    assert_eq!(account.spent(CounterId::Allowance), allowance);
    assert_eq!(account.live(), 27);
    let envelope = first.envelope();
    assert_eq!(envelope[0], CounterId::Output.code());
    assert_eq!(&envelope[1..9], &0_u64.to_le_bytes());
    assert_eq!(&envelope[9..17], &64_u64.to_le_bytes());
    assert_eq!(&envelope[17..25], &63_u64.to_le_bytes());
    assert_eq!(&envelope[25..27], &Event::EncodeWrite.code().to_le_bytes());
}

#[test]
fn r12_same_stage_operations_keep_distinct_event_codes() {
    let template = fixtures::sort_template();
    let working = |work: u64| open(with(ample(), |limits| limits.work = work));
    // Sort encodes with W 2 (open) + 2 sizing nodes + 2 (region) + 2 (write) + 1 (hash) = 9.
    let mut account = working(9);
    wire::encode_object(&mut account, Domain::SortTemplate, &template).expect("exact W");
    assert_eq!(account.spent(CounterId::Work), 9);
    let cases = [
        (3, 3, 1, Event::EncodeSizeNode),
        (5, 4, 2, Event::EncodeReserve),
        (7, 6, 2, Event::EncodeWrite),
    ];
    let mut codes = BTreeSet::new();
    for (work, accepted, denied, event) in cases {
        let mut account = working(work);
        let refusal = refused(wire::encode_object(
            &mut account,
            Domain::SortTemplate,
            &template,
        ));
        assert_refusal(refusal, CounterId::Work, accepted, denied, work, event);
        assert_eq!(
            refusal.event(account.event_registry()).map(Event::stage),
            Ok(super::meter::Stage::Encode)
        );
        codes.insert(refusal.event_code());
        // The first code survives every later refusal.
        assert_eq!(
            account.charge(Event::PoolProbe, Debit::work(1)),
            Err(refusal)
        );
        assert_eq!(
            account.refusal().map(|first| first.event_code()),
            Some(event.code())
        );
    }
    assert_eq!(codes.len(), 3, "one stage, one counter, three operations");
    // Decoding a code needs the bound registry and a listed code.
    let first = {
        let mut account = working(3);
        refused(wire::encode_object(
            &mut account,
            Domain::SortTemplate,
            &template,
        ))
    };
    assert_eq!(first.event(&EVENT_REGISTRY_ID), Ok(Event::EncodeSizeNode));
    assert_eq!(
        first.event(&[0; 32]),
        Err(CompositionError::EventRegistryMismatch)
    );
    assert_eq!(
        Event::resolve(0xFFFF, &EVENT_REGISTRY_ID),
        Err(CompositionError::UnknownEventCode { code: 0xFFFF })
    );
}

#[test]
fn r12_event_registry_is_closed_and_pinned() {
    let mut canonical = EVENT_REGISTRY_PREFIX.to_vec();
    let mut previous = 0_u16;
    for event in Event::ALL {
        let code = event.code();
        assert!(code > previous, "codes ascend and are unique");
        previous = code;
        assert_eq!(code >> 8, event.stage().code(), "{}", event.name());
        assert_eq!(Event::resolve(code, &EVENT_REGISTRY_ID), Ok(event));
        canonical.extend_from_slice(&code.to_le_bytes());
        canonical.extend_from_slice(&event.stage().code().to_le_bytes());
        canonical.extend_from_slice(&(event.name().len() as u64).to_le_bytes());
        canonical.extend_from_slice(event.name().as_bytes());
    }
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    assert_eq!(hasher.finish(), EVENT_REGISTRY_ID);
    assert_eq!((Event::ALL.len(), canonical.len()), (190, 5_320));
}

#[test]
fn c129_1_source_fidelity_needs_the_independent_census() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let selection = select_synthetic_source(MONOID_SOURCE, &mut account).expect("census");
    let (_, _, paper) = vector("MON");
    assert_eq!(selection.structure_bytes(), paper.as_slice());
    assert_eq!(selection.populations(), [1, 2, 3]);
    let anchor = synthetic_anchor(MONOID_SOURCE, &mut account);
    let declaration = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    let fidelity = check_source_fidelity(&pool, declaration, &selection, &mut account)
        .expect("baseline: faithful");
    assert_eq!(fidelity.profile(), SYNTHETIC_PROFILE_ID);
    assert_eq!(fidelity.source(), anchor.digest);
    // The coherent deletion under the unchanged source: anchor and internal formation pass, and only
    // the independent census refuses. No caller key can stand in for that census.
    let altered = form_structure(
        &mut pool,
        &fixtures::monoid_without_right_unit(&keys),
        &mut account,
    )
    .expect("internally well formed");
    let tampered = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        altered.key(),
    );
    let receipt = reconstruct_declaration(&pool, tampered, MONOID_SOURCE, &mut account)
        .expect("anchor and internal formation are not fidelity");
    assert_eq!(receipt.structure(), altered.key());
    assert_eq!(receipt.anchor(), AnchorKind::SyntheticFixture);
    assert_eq!(
        check_source_fidelity(&pool, tampered, &selection, &mut account),
        Err(CompositionError::SourcePopulationMismatch {
            kind: OccurrenceKind::Law,
            source: 3,
            stored: 2,
        })
    );
    selection.release(&mut account);
}

#[test]
fn c129_1_unsupported_rules_other_names_and_bad_syntax_refuse() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let monoid = form_structure(&mut pool, &fixtures::monoid(&keys), &mut account).expect("MON");
    let selection = select_synthetic_source(MONOID_SOURCE, &mut account).expect("census");
    let anchor = synthetic_anchor(MONOID_SOURCE, &mut account);
    let faithful = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    check_source_fidelity(&pool, faithful, &selection, &mut account).expect("baseline");
    let foreign = SourceAnchor {
        kind: AnchorKind::ForeignExport,
        ..anchor
    };
    let foreign = declared(
        &mut pool,
        &mut account,
        foreign,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    assert_eq!(
        check_source_fidelity(&pool, foreign, &selection, &mut account),
        Err(CompositionError::UnsupportedSourceRule)
    );
    let renamed = declared(
        &mut pool,
        &mut account,
        anchor,
        &["Loom", "Monoids"],
        monoid.key(),
    );
    assert_eq!(
        check_source_fidelity(&pool, renamed, &selection, &mut account),
        Err(CompositionError::SourceNameMismatch)
    );
    let other = synthetic_anchor(SECOND_MONOID_SOURCE, &mut account);
    let elsewhere = declared(
        &mut pool,
        &mut account,
        other,
        &["Loom", "Monoid"],
        monoid.key(),
    );
    assert_eq!(
        check_source_fidelity(&pool, elsewhere, &selection, &mut account),
        Err(CompositionError::SourceAnchorMismatch)
    );
    selection.release(&mut account);
    // The selection itself refuses other profiles and malformed lines.
    let mut profile = MONOID_SOURCE.to_vec();
    profile[27] = b'2';
    assert_eq!(
        select_synthetic_source(&profile, &mut account).err(),
        Some(CompositionError::UnsupportedSourceRule)
    );
    // Each malformed `Loom X` source follows its matching valid source through the same selection.
    let known = b"MG-COMP-1 synthetic source 1\nname Loom X\nuniverses 1\nsort Tsort P0\n";
    select_synthetic_source(known, &mut account)
        .expect("the valid template token selects")
        .release(&mut account);
    let unknown = b"MG-COMP-1 synthetic source 1\nname Loom X\nuniverses 1\nsort Tfoo P0\n";
    assert_eq!(
        select_synthetic_source(unknown, &mut account).err(),
        Some(CompositionError::SourceSyntax { line: 4 })
    );
    let ordered = b"MG-COMP-1 synthetic source 1\nname Loom X\nuniverses 1\nsort Tsort P0\noperation Tmul P0 ; 0\n";
    select_synthetic_source(ordered, &mut account)
        .expect("the valid line order selects")
        .release(&mut account);
    let unordered = b"MG-COMP-1 synthetic source 1\nname Loom X\nuniverses 1\noperation Tmul P0 ; 0\nsort Tsort P0\n";
    assert_eq!(
        select_synthetic_source(unordered, &mut account).err(),
        Some(CompositionError::SourceSyntax { line: 5 })
    );
    let unterminated = &MONOID_SOURCE[..MONOID_SOURCE.len() - 1];
    assert_eq!(
        select_synthetic_source(unterminated, &mut account).err(),
        Some(CompositionError::SourceSyntax { line: 9 })
    );
}

#[test]
fn c132_1_declaration_text_reread_is_priced() {
    // The one-segment `Loom` declaration is 151 bytes. Reading reaches 117 bytes through the text
    // (55 + 1 + 32 + 8 + 8 + 1 + 8 + 4); the copy rereads the text (4); the structure reference is
    // read last (34). R 155 in all.
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    let anchor = synthetic_anchor(fixtures::SEMIGROUP_SOURCE, &mut account);
    let declaration = declared(&mut pool, &mut account, anchor, &["Loom"], semigroup.key());
    let bytes = pool
        .get(declaration, &mut account)
        .expect("declaration")
        .to_vec();
    assert_eq!(bytes.len(), 151);
    let reading = |read: u64| open(with(ample(), |limits| limits.read = read));
    let mut account = reading(155);
    decode_declaration(&bytes, &mut account)
        .expect("exact")
        .release(&mut account);
    assert_eq!(account.spent(CounterId::Read), 155);
    let mut account = reading(154);
    assert_refusal(
        refused(decode_declaration(&bytes, &mut account)),
        CounterId::Read,
        121,
        34,
        154,
        Event::DecodeRead,
    );
    // The copy event itself: R 121 pays it and refuses only at the reference; R 120 refuses it.
    let mut account = reading(121);
    assert_refusal(
        refused(decode_declaration(&bytes, &mut account)),
        CounterId::Read,
        121,
        34,
        121,
        Event::DecodeRead,
    );
    let mut account = reading(120);
    assert_refusal(
        refused(decode_declaration(&bytes, &mut account)),
        CounterId::Read,
        117,
        4,
        120,
        Event::DecodeTextCopy,
    );
    assert_eq!(account.live(), 27, "the decoded footprint is released");
}

#[test]
fn c132_1_checker_validates_its_workspace_copy() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    let anchor = synthetic_anchor(fixtures::SEMIGROUP_SOURCE, &mut account);
    let declaration = declared(&mut pool, &mut account, anchor, &["Loom"], semigroup.key());
    reconstruct_declaration(&pool, declaration, fixtures::SEMIGROUP_SOURCE, &mut account)
        .expect("the unchanged declaration reconstructs");
    // The text `Loom` occupies bytes 113..117 (55 + 1 + 32 + 8 + 8 + 1 + 8). The unchanged bytes
    // decode first; then break the text's UTF-8.
    let mut bytes = pool
        .get(declaration, &mut account)
        .expect("declaration")
        .to_vec();
    assert_eq!(&bytes[113..117], b"Loom");
    decode_declaration(&bytes, &mut account)
        .expect("the unchanged declaration decodes")
        .release(&mut account);
    bytes[113] = 0xFF;
    assert_eq!(
        decode_declaration(&bytes, &mut account).err(),
        Some(CompositionError::InvalidUtf8)
    );
    let admitted = pool.admit(&bytes, &mut account).expect("admitted as bytes");
    assert_eq!(
        reconstruct_declaration(&pool, admitted, fixtures::SEMIGROUP_SOURCE, &mut account),
        Err(CompositionError::InvalidUtf8)
    );
}

#[test]
fn c132_2_line_discovery_is_priced_before_any_search() {
    // A minimal three-line source, and the same source without its final LF (52 bytes).
    let complete: &[u8] = b"MG-COMP-1 synthetic source 1\nname Loom X\nuniverses 0\n";
    let unterminated = &complete[..complete.len() - 1];
    assert_eq!((complete.len(), unterminated.len()), (53, 52));
    let reading = |read: u64| open(with(ample(), |limits| limits.read = read));
    // Lines of 28, 11 and 11 bytes (29, 12 and 12 with their LF), each tokenized twice per pass.
    // R = 53 (hash) + 2 passes x (53 line discovery + 2 x (29 + 12 + 12)) = 371.
    let complete_read = 53 + 2 * (53 + 2 * (29 + 12 + 12));
    let mut account = reading(complete_read);
    let selection = select_synthetic_source(complete, &mut account).expect("complete source");
    assert_eq!(selection.structure_bytes().len(), 83, "an empty structure");
    assert_eq!(selection.populations(), [0, 0, 0]);
    assert_eq!(account.spent(CounterId::Read), complete_read);
    selection.release(&mut account);
    let mut account = reading(complete_read - 1);
    assert_refusal(
        refused(select_synthetic_source(complete, &mut account)),
        CounterId::Read,
        complete_read - 24,
        24,
        complete_read - 1,
        Event::SourceParseRead,
    );
    // The unterminated tail: discovery is paid in full before the search finds no LF. R = 52 (hash)
    // + 52 (discovery) + 2 x (29 + 12) for the two complete lines, then `SourceSyntax`.
    let tail_read = 52 + 52 + 2 * (29 + 12);
    let mut account = reading(tail_read);
    assert_eq!(
        select_synthetic_source(unterminated, &mut account).err(),
        Some(CompositionError::SourceSyntax { line: 3 })
    );
    assert_eq!(account.spent(CounterId::Read), tail_read);
    assert_eq!(account.refusal(), None);
    let mut account = reading(tail_read - 1);
    assert_refusal(
        refused(select_synthetic_source(unterminated, &mut account)),
        CounterId::Read,
        tail_read - 24,
        24,
        tail_read - 1,
        Event::SourceParseRead,
    );
    let mut account = reading(103);
    assert_refusal(
        refused(select_synthetic_source(unterminated, &mut account)),
        CounterId::Read,
        52,
        52,
        103,
        Event::SourceLineScan,
    );
}

#[test]
fn c129_2_converted_bindings_stay_live_through_a_following_encoding() {
    let template = fixtures::sort_template();
    // The fixed record (27), the retained four-byte binding and the 64-byte region: peak 95.
    for (live, refused_at) in [(95, None), (94, Some(31))] {
        let mut account = open(with(ample(), |limits| limits.live = live));
        let converted =
            positional_bindings(&[(0, 5)], 1, Binding::Sort, &mut account).expect("one binding");
        let (bound, reservation) = converted.into_parts();
        assert_eq!(bound, vec![5]);
        assert_eq!(account.live(), 27 + 4, "the converted vector stays charged");
        match refused_at {
            None => {
                let encoded = wire::encode_object(&mut account, Domain::SortTemplate, &template)
                    .expect("exact peak");
                assert_eq!(account.live_peak(), 95);
                encoded.release(&mut account);
            }
            Some(accepted) => assert_refusal(
                refused(wire::encode_object(
                    &mut account,
                    Domain::SortTemplate,
                    &template,
                )),
                CounterId::Live,
                accepted,
                64,
                live,
                Event::EncodeReserve,
            ),
        }
        drop(bound);
        reservation.release(&mut account);
        assert_eq!(account.live(), 27);
    }
}

#[test]
fn c129_3_receipts_and_selections_have_no_public_fields() {
    let checks = [
        (
            "reconstruct.rs",
            include_str!("reconstruct.rs"),
            "pub struct Receipt {",
        ),
        (
            "reconstruct.rs",
            include_str!("reconstruct.rs"),
            "pub struct DeclarationReceipt {",
        ),
        (
            "reconstruct.rs",
            include_str!("reconstruct.rs"),
            "pub struct SourceFidelity {",
        ),
        (
            "synthetic.rs",
            include_str!("synthetic.rs"),
            "pub struct SourceSelection {",
        ),
        (
            "syntax.rs",
            include_str!("syntax.rs"),
            "pub struct Reservation {",
        ),
    ];
    for (file, text, opening) in checks {
        assert_eq!(text.matches(opening).count(), 1, "{file}: {opening}");
        let body = &text[text.find(opening).expect("struct") + opening.len()..];
        let body = &body[..body.find('}').expect("closing brace")];
        assert!(
            !body.contains("pub"),
            "{file}: {opening} has a visible field"
        );
    }
}

#[test]
fn c129_4_source_and_stored_reads_are_priced() {
    let size = MONOID_SOURCE.len() as u64;
    let reading = |read: u64| open(with(ample(), |limits| limits.read = read));
    let mut account = reading(size);
    SourceAnchor::of(AnchorKind::SyntheticFixture, MONOID_SOURCE, &mut account).expect("exact R");
    assert_eq!(account.spent(CounterId::Read), size);
    for read in [size - 1, 0] {
        let mut account = reading(read);
        assert_refusal(
            refused(SourceAnchor::of(
                AnchorKind::SyntheticFixture,
                MONOID_SOURCE,
                &mut account,
            )),
            CounterId::Read,
            0,
            size,
            read,
            Event::SourceAnchorHash,
        );
        assert_eq!(account.spent(CounterId::Hashed), 0);
    }
    // Admission reads the 55-byte header, then rereads all 64 stored bytes into its copy.
    let (_, _, sort) = vector("Sort");
    let mut setup = ample_account();
    let mut pool = ContentPool::with_capacity(&mut setup, 4).expect("pool");
    let mut account = reading(55 + 64);
    assert_eq!(pool.admit(&sort, &mut account), Ok(vector_key("Sort")));
    assert_eq!(account.spent(CounterId::Read), 119);
    let mut pool = ContentPool::with_capacity(&mut setup, 4).expect("pool");
    let mut account = reading(118);
    assert_refusal(
        refused(pool.admit(&sort, &mut account)),
        CounterId::Read,
        55,
        64,
        118,
        Event::PoolAdmitCopy,
    );
    assert!(pool.is_empty());
}

#[test]
fn c129_4_synthetic_selection_reads_and_hashes_are_priced() {
    // R: the whole source once (hash); then in each of the two passes the whole source once more
    // (line discovery) and every line tokenized twice.
    let source = MONOID_SOURCE;
    let lines: Vec<u64> = source
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| line.len() as u64 + 1)
        .collect();
    let per_pass: u64 = source.len() as u64 + lines.iter().map(|length| 2 * length).sum::<u64>();
    let read = source.len() as u64 + 2 * per_pass;
    let last = 2 * lines.last().copied().expect("lines");
    // H: the source once, then each referenced vocabulary template as its complete E bytes.
    let hashed = source.len() as u64 + 64 + 93 + 85 + 203 + 162 + 162;
    let budget = |read: u64, hashed: u64| {
        open(with(ample(), |limits| {
            limits.read = read;
            limits.hashed = hashed;
        }))
    };
    let mut account = budget(read, hashed);
    let selection = select_synthetic_source(source, &mut account).expect("exact");
    assert_eq!(
        (
            account.spent(CounterId::Read),
            account.spent(CounterId::Hashed)
        ),
        (read, hashed)
    );
    selection.release(&mut account);
    assert_eq!(account.live(), 27);
    let mut account = budget(read - 1, hashed);
    assert_refusal(
        refused(select_synthetic_source(source, &mut account)),
        CounterId::Read,
        read - last,
        last,
        read - 1,
        Event::SourceParseRead,
    );
    assert_eq!(account.live(), 27, "both regions are released");
    let mut account = budget(read, hashed - 1);
    assert_refusal(
        refused(select_synthetic_source(source, &mut account)),
        CounterId::Hashed,
        hashed - 162,
        162,
        hashed - 1,
        Event::SourceTemplateHash,
    );
    assert_eq!(account.live(), 27, "both regions are released");
}

#[test]
fn c129_5_pool_insertion_writes_are_priced() {
    // Admission copies the 64 stored bytes (O 64); insertion then writes its entry and every entry it
    // shifts (O entry x (1 + moved)).
    let entry = ContentPool::entry_bytes();
    let (_, _, sort) = vector("Sort");
    let (_, _, mul) = vector("Mul");
    let writing = |output: u64| open(with(ample(), |limits| limits.output = output));
    for shifted in [0_u64, 1] {
        let operand = 64 + entry * (1 + shifted);
        let mut setup = ample_account();
        let prepared = |setup: &mut Account| {
            let mut pool = ContentPool::with_capacity(setup, 4).expect("pool");
            if shifted == 1 {
                // Mul's domain orders after Sort's, so Sort's insertion shifts it.
                pool.admit(&mul, setup).expect("Mul");
            }
            pool
        };
        let mut pool = prepared(&mut setup);
        let mut account = writing(operand);
        assert_eq!(pool.admit(&sort, &mut account), Ok(vector_key("Sort")));
        assert_eq!(account.spent(CounterId::Output), operand);
        let mut pool = prepared(&mut setup);
        let before = pool.len();
        let mut account = writing(operand - 1);
        assert_refusal(
            refused(pool.admit(&sort, &mut account)),
            CounterId::Output,
            64,
            entry * (1 + shifted),
            operand - 1,
            Event::PoolInsertWrite,
        );
        assert_eq!(pool.len(), before);
        assert_eq!(account.live(), 27, "the offered copy is released");
    }
}

#[test]
fn c129_5_binding_conversion_prices_initialization_and_fill() {
    // One formal, one entry: init O 5 (4 + 1) and W 2; fill O 5 and W 2 (one entry, one scan).
    let budget = |work: u64, output: u64| {
        open(with(ample(), |limits| {
            limits.work = work;
            limits.output = output;
        }))
    };
    let mut account = budget(10, 10);
    positional_bindings(&[(0, 5)], 1, Binding::Sort, &mut account)
        .expect("exact")
        .release(&mut account);
    assert_eq!(
        (
            account.spent(CounterId::Work),
            account.spent(CounterId::Output)
        ),
        (10, 10)
    );
    let cases = [
        (10, 0, CounterId::Output, 0, 5, 0, Event::BindingInit),
        (10, 9, CounterId::Output, 5, 5, 9, Event::BindingFill),
        (7, 10, CounterId::Work, 6, 2, 7, Event::BindingInit),
        (9, 10, CounterId::Work, 8, 2, 9, Event::BindingFill),
    ];
    for (work, output, counter, accepted, denied, ceiling, event) in cases {
        let mut account = budget(work, output);
        assert_refusal(
            refused(positional_bindings(
                &[(0, 5)],
                1,
                Binding::Sort,
                &mut account,
            )),
            counter,
            accepted,
            denied,
            ceiling,
            event,
        );
        assert_eq!(account.live(), 27, "values and flags are released");
    }
}

#[test]
fn c129_5_decoder_writes_are_priced_from_layout() {
    // Mul writes one universe and two argument indices.
    let universe = size_of::<Universe>() as u64;
    let (_, _, mul) = vector("Mul");
    let writing = |output: u64| open(with(ample(), |limits| limits.output = output));
    let mut account = writing(universe + 8);
    assert_eq!(template_error(&mul, &mut account), None);
    assert_eq!(account.spent(CounterId::Output), universe + 8);
    let mut account = writing(universe + 7);
    assert_refusal(
        refused(decode_template(&mul, &mut account)),
        CounterId::Output,
        universe + 4,
        4,
        universe + 7,
        Event::DecodePush,
    );
    let mut account = writing(0);
    assert_refusal(
        refused(decode_template(&mul, &mut account)),
        CounterId::Output,
        0,
        universe,
        0,
        Event::DecodePush,
    );
    assert_eq!(account.live(), 27, "the decoded footprint is released");
}

#[test]
fn c129_5_declaration_text_copy_is_priced() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let semigroup =
        form_structure(&mut pool, &fixtures::semigroup(&keys), &mut account).expect("SG");
    let anchor = synthetic_anchor(fixtures::SEMIGROUP_SOURCE, &mut account);
    let declaration = declared(&mut pool, &mut account, anchor, &["Loom"], semigroup.key());
    let bytes = pool
        .get(declaration, &mut account)
        .expect("declaration")
        .to_vec();
    // One four-byte text segment: the copy (O 4), then its segment write.
    let segment = size_of::<NameSegment>() as u64;
    let writing = |output: u64| open(with(ample(), |limits| limits.output = output));
    let mut account = writing(4 + segment);
    decode_declaration(&bytes, &mut account)
        .expect("exact")
        .release(&mut account);
    assert_eq!(account.spent(CounterId::Output), 4 + segment);
    let mut account = writing(3);
    assert_refusal(
        refused(decode_declaration(&bytes, &mut account)),
        CounterId::Output,
        0,
        4,
        3,
        Event::DecodeTextCopy,
    );
    let mut account = writing(3 + segment);
    assert_refusal(
        refused(decode_declaration(&bytes, &mut account)),
        CounterId::Output,
        4,
        segment,
        3 + segment,
        Event::DecodePush,
    );
}

#[test]
fn c129_5_template_flags_are_priced() {
    // Tsort: one parameter node (W 1), one flag region (W 2), its fill (W 1, O 1), the node with its
    // mark (W 1, O 1) and the unused scan (W 1); with the record, W 8 and O 2.
    let template = fixtures::sort_template();
    let budget = |work: u64, output: u64| {
        open(with(ample(), |limits| {
            limits.work = work;
            limits.output = output;
        }))
    };
    let mut account = budget(8, 2);
    assert_eq!(validate_template(&template, &mut account), Ok(None));
    assert_eq!(
        (
            account.spent(CounterId::Work),
            account.spent(CounterId::Output)
        ),
        (8, 2)
    );
    let cases = [
        (8, 0, CounterId::Output, 0, 1, 0, Event::TemplateFlagsInit),
        (
            8,
            1,
            CounterId::Output,
            1,
            1,
            1,
            Event::TemplateUniverseNode,
        ),
        (5, 2, CounterId::Work, 5, 1, 5, Event::TemplateFlagsInit),
        (7, 2, CounterId::Work, 7, 1, 7, Event::TemplateUnusedScan),
    ];
    for (work, output, counter, accepted, denied, ceiling, event) in cases {
        let mut account = budget(work, output);
        assert_refusal(
            refused(validate_template(&template, &mut account)),
            counter,
            accepted,
            denied,
            ceiling,
            event,
        );
        assert_eq!(account.live(), 27, "the flags are released");
    }
}

#[test]
fn c129_5_occurrence_index_writes_are_priced() {
    let key = vector_key("SG");
    let writing = |output: u64| open(with(ample(), |limits| limits.output = output));
    let mut account = writing(96);
    let index = occurrence_index(&mut account, key, [1, 1, 1]).expect("exact");
    let expected: Vec<[u8; 32]> = OCCURRENCE_VECTORS
        .iter()
        .filter(|vector| vector.0 == "SG")
        .map(|vector| digest_of(vector.3))
        .collect();
    assert_eq!(index.value(), &expected);
    assert_eq!(
        (
            account.spent(CounterId::Output),
            account.spent(CounterId::Hashed)
        ),
        (96, 3 * 94)
    );
    index.release(&mut account);
    for (output, accepted) in [(95, 64), (0, 0)] {
        let mut account = writing(output);
        assert_refusal(
            refused(occurrence_index(&mut account, key, [1, 1, 1])),
            CounterId::Output,
            accepted,
            32,
            output,
            Event::IndexKeyWrite,
        );
        assert_eq!(account.live(), 27, "the table is released");
    }
}

#[test]
fn c129_5_checker_scratch_writes_are_priced() {
    let Fixture {
        mut account,
        mut pool,
        keys,
    } = fixture();
    let one_sort = Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(&keys)],
        operations: vec![],
        laws: vec![],
    };
    let formed = form_structure(&mut pool, &one_sort, &mut account).expect("one sort");
    // Re-encoding regions 130 + 64, the parameter flag (1), the universe offset, its mark (1), the
    // actual's offset, then the slot record.
    let offset = size_of::<usize>() as u64;
    let (slot, _) = slot_layouts();
    let before_slot = 130 + 64 + 1 + offset + 1 + offset;
    let writing = |output: u64| open(with(ample(), |limits| limits.output = output));
    let mut target = writing(before_slot + slot);
    reconstruct_structure(&pool, &formed, &mut target).expect("exact");
    assert_eq!(target.spent(CounterId::Output), before_slot + slot);
    let mut target = writing(before_slot + slot - 1);
    assert_refusal(
        refused(reconstruct_structure(&pool, &formed, &mut target)),
        CounterId::Output,
        before_slot,
        slot,
        before_slot + slot - 1,
        Event::CheckerPush,
    );
    let mut target = writing(194);
    assert_refusal(
        refused(reconstruct_structure(&pool, &formed, &mut target)),
        CounterId::Output,
        194,
        1,
        194,
        Event::CheckerFlagsInit,
    );
    assert_eq!(target.live(), 27, "checker scratch is released");
}

#[test]
fn c129_6_allocation_failure_is_reported_and_unwound() {
    // Tsort over Succ(Param 0): its only allocation is the boxed node.
    let mut bytes = wire::header(Domain::SortTemplate).to_vec();
    bytes.extend_from_slice(&1_u32.to_le_bytes());
    bytes.extend_from_slice(&[1, 2, 0, 0, 0, 0]);
    let node = size_of::<Universe>() as u64;
    let mut account = ample_account();
    assert_eq!(template_error(&bytes, &mut account), None);
    let mut account = ample_account();
    storage::fail_allocation_after(Some(0));
    let result = decode_template(&bytes, &mut account).err();
    storage::fail_allocation_after(None);
    assert_eq!(
        result,
        Some(CompositionError::AllocationFailed { bytes: node })
    );
    assert_eq!(
        account.spent(CounterId::Allowance),
        54 + 2 * node,
        "the debit is kept"
    );
    assert_eq!(account.live(), 27, "the unallocated node is released");
    assert_eq!(account.refusal(), None);
    // Mul's first allocation is its universe vector.
    let (_, _, mul) = vector("Mul");
    let mut account = ample_account();
    assert_eq!(template_error(&mul, &mut account), None);
    let mut account = ample_account();
    storage::fail_allocation_after(Some(0));
    let result = decode_template(&mul, &mut account).err();
    storage::fail_allocation_after(None);
    assert_eq!(
        result,
        Some(CompositionError::AllocationFailed { bytes: node })
    );
    assert_eq!(account.live(), 27);
}

#[test]
fn meter_event_is_atomic_in_counter_order() {
    let tight = with(ample(), |limits| {
        limits.read = 10;
        limits.output = 10;
    });
    // The exact debit fits on its own account first.
    let mut account = open(tight);
    let exact = Debit {
        work: 1,
        read: 10,
        output: 10,
        ..Debit::NONE
    };
    assert_eq!(account.charge(Event::DecodeRead, exact), Ok(()));
    let mut account = open(tight);
    let work = account.spent(CounterId::Work);
    let refusal = account
        .charge(
            Event::DecodeRead,
            Debit {
                work: 1,
                read: 11,
                output: 11,
                ..Debit::NONE
            },
        )
        .expect_err("refused");
    assert_refusal(refusal, CounterId::Read, 0, 11, 10, Event::DecodeRead);
    assert_eq!(account.spent(CounterId::Work), work, "no partial debit");
    assert_eq!(account.spent(CounterId::Read), 0);
    let mut account = open(with(ample(), |limits| limits.compare = 5));
    let five = Debit {
        compare: 5,
        ..Debit::NONE
    };
    assert_eq!(account.charge(Event::PoolHitCompare, five), Ok(()));
    let one = Debit {
        compare: 1,
        ..Debit::NONE
    };
    assert_refusal(
        account
            .charge(Event::PoolHitCompare, one)
            .expect_err("one more"),
        CounterId::Compare,
        5,
        1,
        5,
        Event::PoolHitCompare,
    );
}

#[test]
fn meter_overflow_and_shape_bounds_refuse_without_partial_debit() {
    // Baseline: the largest work debit that still fits after the record's W 2.
    let mut account = open(with(ample(), |limits| limits.work = u64::MAX));
    assert_eq!(
        account.charge(Event::DecodeRead, Debit::work(u64::MAX - 2)),
        Ok(())
    );
    let mut account = open(with(ample(), |limits| limits.work = u64::MAX));
    assert_refusal(
        account
            .charge(Event::DecodeRead, Debit::work(u64::MAX))
            .expect_err("overflow"),
        CounterId::Work,
        2,
        u64::MAX,
        u64::MAX,
        Event::DecodeRead,
    );
    let read_one = Debit {
        read: 1,
        ..Debit::NONE
    };
    let mut account = open(with(ample(), |limits| limits.max_depth = 8));
    assert_eq!(
        account.charge_shaped(
            Event::DecodeShape,
            read_one,
            &[(CounterId::Depth, 8), (CounterId::TermNodes, 4096)]
        ),
        Ok(())
    );
    let mut account = open(with(ample(), |limits| limits.max_depth = 8));
    assert_refusal(
        account
            .charge_shaped(
                Event::DecodeShape,
                read_one,
                &[(CounterId::Depth, 9), (CounterId::TermNodes, 1 << 20)],
            )
            .expect_err("depth"),
        CounterId::Depth,
        0,
        9,
        8,
        Event::DecodeShape,
    );
    assert_eq!(account.spent(CounterId::Read), 0, "no counter debited");
    let mut account = open(with(ample(), |limits| {
        limits.read = 0;
        limits.max_depth = 8;
    }));
    assert_eq!(
        account.charge_shaped(Event::DecodeShape, Debit::NONE, &[(CounterId::Depth, 8)]),
        Ok(())
    );
    assert_refusal(
        account
            .charge_shaped(Event::DecodeShape, read_one, &[(CounterId::Depth, 9)])
            .expect_err("counters first"),
        CounterId::Read,
        0,
        1,
        0,
        Event::DecodeShape,
    );
}

// G3 meter support: external bounds take their ceilings from the caller, refuse after every account
// counter, record codes 0x80 upward, and debit nothing from a refused event.
#[test]
fn g3_external_bounds_refuse_after_counters_with_their_own_codes() {
    use super::meter::ExternalBound;
    for (index, bound) in ExternalBound::ALL.into_iter().enumerate() {
        assert_eq!(bound.code(), 0x80 + index as u8);
    }
    let rows = ExternalBound::ReceiptRows;
    let mut account = ample_account();
    let spent = account.spent(CounterId::Work);
    account
        .charge_external(Event::G3CensusRow, Debit::work(1), &[(rows, 6_801, 6_801)])
        .expect("exact bound");
    assert_eq!(account.spent(CounterId::Work), spent + 1);
    let mut account = ample_account();
    let refusal = account
        .charge_external(Event::G3CensusRow, Debit::work(1), &[(rows, 6_801, 6_800)])
        .expect_err("one-short bound");
    assert_eq!(
        (
            refusal.counter(),
            refusal.accepted(),
            refusal.denied(),
            refusal.ceiling(),
            refusal.event_code()
        ),
        (rows.code(), 0, 6_801, 6_800, Event::G3CensusRow.code())
    );
    assert_eq!(account.spent(CounterId::Work), spent, "no partial debit");
    assert_eq!(refusal.event(&EVENT_REGISTRY_ID), Ok(Event::G3CensusRow));
    // An account counter is checked first: a W refusal is reported even when the bound also fails.
    let mut account = open(with(ample(), |limits| limits.work = spent));
    let refusal = account
        .charge_external(Event::G3CensusRow, Debit::work(1), &[(rows, 6_801, 6_800)])
        .expect_err("W first");
    assert_eq!(refusal.counter(), CounterId::Work.code());
}

// G3 meter support: the B1b registry identity stays resolvable for B1b codes only.
#[test]
fn g3_preserves_the_b1b_registry_for_old_diagnostics() {
    use super::meter::{B1B_EVENT_REGISTRY_ID, B1B_EVENT_REGISTRY_PREFIX};
    let mut canonical = B1B_EVENT_REGISTRY_PREFIX.to_vec();
    let mut listed = 0;
    for event in Event::ALL {
        let code = event.code();
        if event.stage().is_g3() {
            assert_eq!(
                Event::resolve(code, &B1B_EVENT_REGISTRY_ID),
                Err(CompositionError::UnknownEventCode { code })
            );
            continue;
        }
        listed += 1;
        assert_eq!(Event::resolve(code, &B1B_EVENT_REGISTRY_ID), Ok(event));
        canonical.extend_from_slice(&code.to_le_bytes());
        canonical.extend_from_slice(&event.stage().code().to_le_bytes());
        canonical.extend_from_slice(&(event.name().len() as u64).to_le_bytes());
        canonical.extend_from_slice(event.name().as_bytes());
    }
    assert_eq!((listed, canonical.len()), (120, 3_411));
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    assert_eq!(hasher.finish(), B1B_EVENT_REGISTRY_ID);
}

// C144-3 / B112-4: the outside diagnostic decoder reads current envelopes, G3 external-bound
// envelopes and preserved B1b envelopes, each only under the registry that lists them, and pays
// each registry comparison before it.
#[test]
fn g3_diagnostic_decoder_reads_current_external_and_legacy_envelopes() {
    use super::b1b::decode_refusal;
    use super::meter::{B1B_EVENT_REGISTRY_ID, ExternalBound};
    // A B1b-era Work refusal: counter 0, accepted 0, denied 1, ceiling 0, event 0x0101.
    let mut legacy = [0_u8; REFUSAL_BYTES];
    legacy[9..17].copy_from_slice(&1_u64.to_le_bytes());
    legacy[25..27].copy_from_slice(&0x0101_u16.to_le_bytes());
    let mut a = ample_account();
    let record = decode_refusal(&legacy, &B1B_EVENT_REGISTRY_ID, &mut a).expect("legacy");
    assert_eq!(
        (
            record.counter(),
            record.accepted(),
            record.denied(),
            record.ceiling(),
            record.event_code()
        ),
        (0, 0, 1, 0, 0x0101)
    );
    assert_eq!(
        decode_refusal(&legacy, &EVENT_REGISTRY_ID, &mut a),
        Ok(record)
    );
    // A G3 event code is listed under the current registry only.
    let code = Event::G3InputToken.code();
    let mut g3 = legacy;
    g3[25..27].copy_from_slice(&code.to_le_bytes());
    assert_eq!(
        decode_refusal(&g3, &B1B_EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::UnknownEventCode { code })
    );
    assert_eq!(
        decode_refusal(&g3, &EVENT_REGISTRY_ID, &mut a).map(|record| record.event_code()),
        Ok(code)
    );
    // A real external-bound refusal decodes under the current registry only.
    let mut source = ample_account();
    let external = source
        .charge_external(
            Event::G3CensusRow,
            Debit::work(1),
            &[(ExternalBound::ReceiptRows, 6_801, 6_800)],
        )
        .expect_err("one short");
    assert_eq!(
        decode_refusal(external.envelope(), &EVENT_REGISTRY_ID, &mut a),
        Ok(external)
    );
    assert_eq!(
        decode_refusal(external.envelope(), &B1B_EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::DiagnosticCounter {
            code: ExternalBound::ReceiptRows.code()
        })
    );
    assert_eq!(
        decode_refusal(&legacy, &[7; 32], &mut a),
        Err(CompositionError::EventRegistryMismatch)
    );
    let mut outside = legacy;
    outside[0] = 0x7F;
    assert_eq!(
        decode_refusal(&outside, &EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::DiagnosticCounter { code: 0x7F })
    );
    // The B1b route compares current, replay, extraction, entrance and B1b identities
    // (C 32 + 32 each, before each); its fifth comparison refuses one short after C 256, and
    // exactly enough reaches the first code probe (C 4).
    let short = decode_refusal(
        &legacy,
        &B1B_EVENT_REGISTRY_ID,
        &mut open(with(ample(), |limits| limits.compare = 319)),
    )
    .expect_err("one short");
    let CompositionError::Resource(short) = short else {
        panic!("{short:?}");
    };
    assert_eq!(
        (
            short.counter(),
            short.accepted(),
            short.denied(),
            short.ceiling(),
            short.event(&EVENT_REGISTRY_ID)
        ),
        (
            CounterId::Compare.code(),
            256,
            64,
            319,
            Ok(Event::DiagnosticRegistryCompare)
        )
    );
    let exact = decode_refusal(
        &legacy,
        &B1B_EVENT_REGISTRY_ID,
        &mut open(with(ample(), |limits| limits.compare = 320)),
    )
    .expect_err("the first code probe is next");
    let CompositionError::Resource(exact) = exact else {
        panic!("{exact:?}");
    };
    assert_eq!(
        (
            exact.accepted(),
            exact.denied(),
            exact.event(&EVENT_REGISTRY_ID)
        ),
        (320, 4, Ok(Event::DiagnosticCodeProbe))
    );
    // A G3 entrance diagnostic decodes under the preserved entrance registry; a reducer code under
    // it is unknown.
    use super::meter::G3_INPUT_EVENT_REGISTRY_ID;
    assert_eq!(
        decode_refusal(external.envelope(), &G3_INPUT_EVENT_REGISTRY_ID, &mut a),
        Ok(external)
    );
    let reducer = Event::G3ReduceBeta.code();
    let mut later = legacy;
    later[25..27].copy_from_slice(&reducer.to_le_bytes());
    assert_eq!(
        decode_refusal(&later, &G3_INPUT_EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::UnknownEventCode { code: reducer })
    );
    // A reducer diagnostic decodes under the preserved extraction registry; a receipt code under it
    // is unknown.
    use super::meter::G3_EXTRACT_EVENT_REGISTRY_ID;
    assert_eq!(
        decode_refusal(&later, &G3_EXTRACT_EVENT_REGISTRY_ID, &mut a)
            .map(|record| record.event_code()),
        Ok(reducer)
    );
    let receipt = Event::G3ReceiptHash.code();
    let mut newest = legacy;
    newest[25..27].copy_from_slice(&receipt.to_le_bytes());
    assert_eq!(
        decode_refusal(&newest, &G3_EXTRACT_EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::UnknownEventCode { code: receipt })
    );
    assert_eq!(
        decode_refusal(&newest, &EVENT_REGISTRY_ID, &mut a).map(|record| record.event_code()),
        Ok(receipt)
    );
}

// G3 meter support: the generation-1 registry (entrance and census) stays resolvable for its codes.
#[test]
fn g3_preserves_the_entrance_registry_for_its_diagnostics() {
    use super::meter::{G3_INPUT_EVENT_REGISTRY_ID, G3_INPUT_EVENT_REGISTRY_PREFIX};
    let mut canonical = G3_INPUT_EVENT_REGISTRY_PREFIX.to_vec();
    let mut listed = 0;
    for event in Event::ALL {
        let code = event.code();
        if event.stage().generation() > 1 {
            assert_eq!(
                Event::resolve(code, &G3_INPUT_EVENT_REGISTRY_ID),
                Err(CompositionError::UnknownEventCode { code })
            );
            continue;
        }
        listed += 1;
        assert_eq!(Event::resolve(code, &G3_INPUT_EVENT_REGISTRY_ID), Ok(event));
        canonical.extend_from_slice(&code.to_le_bytes());
        canonical.extend_from_slice(&event.stage().code().to_le_bytes());
        canonical.extend_from_slice(&(event.name().len() as u64).to_le_bytes());
        canonical.extend_from_slice(event.name().as_bytes());
    }
    assert_eq!((listed, canonical.len()), (137, 3_877));
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    assert_eq!(hasher.finish(), G3_INPUT_EVENT_REGISTRY_ID);
}

// G3 meter support: the generation-2 registry (reducer and translation) stays resolvable for its
// codes; the memo, replay and receipt codes are unknown under it.
#[test]
fn g3_preserves_the_extraction_registry_for_its_diagnostics() {
    use super::meter::{G3_EXTRACT_EVENT_REGISTRY_ID, G3_EXTRACT_EVENT_REGISTRY_PREFIX};
    let mut canonical = G3_EXTRACT_EVENT_REGISTRY_PREFIX.to_vec();
    let mut listed = 0;
    for event in Event::ALL {
        let code = event.code();
        if event.stage().generation() > 2 {
            assert_eq!(
                Event::resolve(code, &G3_EXTRACT_EVENT_REGISTRY_ID),
                Err(CompositionError::UnknownEventCode { code })
            );
            continue;
        }
        listed += 1;
        assert_eq!(
            Event::resolve(code, &G3_EXTRACT_EVENT_REGISTRY_ID),
            Ok(event)
        );
        canonical.extend_from_slice(&code.to_le_bytes());
        canonical.extend_from_slice(&event.stage().code().to_le_bytes());
        canonical.extend_from_slice(&(event.name().len() as u64).to_le_bytes());
        canonical.extend_from_slice(event.name().as_bytes());
    }
    assert_eq!((listed, canonical.len()), (156, 4_427));
    let mut hasher = Sha256::new();
    hasher.update(&canonical);
    assert_eq!(hasher.finish(), G3_EXTRACT_EVENT_REGISTRY_ID);
}

#[test]
fn nf_pool_inspection_bounds_and_precharge() {
    let mut creator = ample_account();
    let mut pool = ContentPool::with_capacity(&mut creator, 1).expect("table");
    let (_, _, bytes) = vector("Sort");
    let key = pool.admit(&bytes, &mut creator).expect("body");
    let baseline = creator.live();
    let result = size_of::<Result<Option<(Key, &[u8])>, CompositionError>>() as u64;
    let header = size_of::<ContentPool>() as u64;
    let entry = ContentPool::entry_bytes();
    for index in [0, 1, usize::MAX] {
        let occupied = index == 0;
        let mut limits = ample();
        limits.work = 3 + u64::from(occupied);
        limits.read = header + result + if occupied { entry } else { 0 };
        limits.output = result;
        let mut active = open(limits);
        let found = pool
            .inspect_entry(index, &mut active)
            .expect("exact observation");
        assert_eq!(
            found,
            if occupied {
                Some((key, bytes.as_slice()))
            } else {
                None
            }
        );
        assert_eq!(active.live(), 27);
        assert_eq!(active.spent(CounterId::Read), limits.read);
        assert_eq!(active.spent(CounterId::Output), result);
        for counter in [CounterId::Work, CounterId::Read, CounterId::Output] {
            let mut short = limits;
            match counter {
                CounterId::Work => short.work -= 1,
                CounterId::Read => short.read -= 1,
                CounterId::Output => short.output -= 1,
                _ => unreachable!(),
            }
            let mut active = open(short);
            let refusal = refused(pool.inspect_entry(index, &mut active));
            assert_eq!(refusal.event_code(), Event::SnapshotInventoryRead.code());
            assert_eq!(refusal.counter(), counter.code());
            assert_eq!(active.live(), 27);
            assert_eq!(active.spent(CounterId::Hashed), 0);
        }
    }
    assert_eq!(creator.live(), baseline);
    pool.release(&mut creator);
    assert_eq!(creator.live(), 27);
}
