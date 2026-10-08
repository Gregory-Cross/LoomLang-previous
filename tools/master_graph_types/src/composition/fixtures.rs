//! Synthetic Semigroup and Monoid-core fixtures (WIRE_FORMAT section 8), built from typed input, and
//! the paper vectors they must reproduce.

use super::formation::intern_template;
use super::meter::{Account, Limits};
use super::pool::ContentPool;
use super::syntax::{
    Convention, LawOccurrence, LawTemplate, Name, NameSegment, OperationOccurrence,
    OperationTemplate, Signature, SortOccurrence, SortTemplate, Structure, Template, Term,
    Universe,
};
use super::wire::Key;

/// Finite test budget: every counter far above the fixtures' needs; Q and the B2 shape bounds are
/// zero, which forbids their operations.
pub(crate) fn ample() -> Limits {
    Limits {
        work: 1 << 40,
        read: 1 << 40,
        compare: 1 << 40,
        output: 1 << 40,
        hashed: 1 << 40,
        allowance: 1 << 40,
        live: 1 << 40,
        candidates: 0,
        max_depth: 64,
        max_term_nodes: 4096,
        max_proof_nodes: 0,
        max_search_states: 0,
        max_counter_carrier: 0,
        max_counter_candidates: 0,
    }
}

pub(crate) fn p0() -> Universe {
    Universe::Param(0)
}

pub(crate) fn signature(arguments: Vec<u32>, result: u32) -> Signature {
    Signature {
        arguments,
        result,
        convention: Convention::Curried,
    }
}

pub(crate) fn var(index: u32) -> Term {
    Term::Var(index)
}

pub(crate) fn app(operation: u32, arguments: Vec<Term>) -> Term {
    Term::App(operation, arguments)
}

/// `Tsort: (uparams=1, Param(0))`.
pub(crate) fn sort_template() -> Template {
    Template::Sort(SortTemplate {
        universe_parameters: 1,
        universe: p0(),
    })
}

/// `Tmul: (uparams=1, sorts=[Param(0)], signature=([0,0],0,Curried))`.
pub(crate) fn mul_template() -> Template {
    Template::Operation(OperationTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        signature: signature(vec![0, 0], 0),
    })
}

/// `Tone: (uparams=1, sorts=[Param(0)], signature=([],0,Curried))`.
pub(crate) fn one_template() -> Template {
    Template::Operation(OperationTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        signature: signature(vec![], 0),
    })
}

/// `Tassoc: o0(o0(v0,v1),v2) = o0(v0,o0(v1,v2))`.
pub(crate) fn assoc_template() -> Template {
    Template::Law(LawTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        operations: vec![signature(vec![0, 0], 0)],
        variables: vec![0, 0, 0],
        left: app(0, vec![app(0, vec![var(0), var(1)]), var(2)]),
        right: app(0, vec![var(0), app(0, vec![var(1), var(2)])]),
    })
}

/// `Tleft: o0(o1(),v0) = v0`.
pub(crate) fn left_unit_template() -> Template {
    Template::Law(LawTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        operations: vec![signature(vec![0, 0], 0), signature(vec![], 0)],
        variables: vec![0],
        left: app(0, vec![app(1, vec![]), var(0)]),
        right: var(0),
    })
}

/// `Tright: o0(v0,o1()) = v0`.
pub(crate) fn right_unit_template() -> Template {
    Template::Law(LawTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        operations: vec![signature(vec![0, 0], 0), signature(vec![], 0)],
        variables: vec![0],
        left: app(0, vec![var(0), app(1, vec![])]),
        right: var(0),
    })
}

/// The six fixture templates in paper-vector order.
pub(crate) fn templates() -> [Template; 6] {
    [
        sort_template(),
        mul_template(),
        one_template(),
        assoc_template(),
        left_unit_template(),
        right_unit_template(),
    ]
}

/// A term written with display names for its variables, for I06.
pub(crate) enum Named<'a> {
    Var(&'a str),
    App(u32, Vec<Named<'a>>),
}

fn resolve_named(term: &Named<'_>, names: &[&str]) -> Term {
    match term {
        Named::Var(name) => Term::Var(
            names
                .iter()
                .position(|candidate| candidate == name)
                .expect("named variable") as u32,
        ),
        Named::App(operation, arguments) => Term::App(
            *operation,
            arguments
                .iter()
                .map(|argument| resolve_named(argument, names))
                .collect(),
        ),
    }
}

/// Associativity written with three display names; only their positions reach the template.
pub(crate) fn associativity_named(names: [&str; 3]) -> Template {
    let [x, y, z] = names;
    let left = Named::App(
        0,
        vec![
            Named::App(0, vec![Named::Var(x), Named::Var(y)]),
            Named::Var(z),
        ],
    );
    let right = Named::App(
        0,
        vec![
            Named::Var(x),
            Named::App(0, vec![Named::Var(y), Named::Var(z)]),
        ],
    );
    Template::Law(LawTemplate {
        universe_parameters: 1,
        sorts: vec![p0()],
        operations: vec![signature(vec![0, 0], 0)],
        variables: vec![0, 0, 0],
        left: resolve_named(&left, &names),
        right: resolve_named(&right, &names),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TemplateKeys {
    pub(crate) sort: Key,
    pub(crate) mul: Key,
    pub(crate) one: Key,
    pub(crate) assoc: Key,
    pub(crate) left: Key,
    pub(crate) right: Key,
}

impl TemplateKeys {
    pub(crate) fn all(&self) -> [Key; 6] {
        [
            self.sort, self.mul, self.one, self.assoc, self.left, self.right,
        ]
    }
}

pub(crate) fn intern_all(pool: &mut ContentPool, account: &mut Account) -> TemplateKeys {
    let [sort, mul, one, assoc, left, right] =
        templates().map(|template| intern_template(pool, &template, account).expect("template"));
    TemplateKeys {
        sort,
        mul,
        one,
        assoc,
        left,
        right,
    }
}

pub(crate) fn sort_occurrence(keys: &TemplateKeys) -> SortOccurrence {
    SortOccurrence {
        template: keys.sort,
        universes: vec![p0()],
    }
}

pub(crate) fn operation(template: Key, sorts: Vec<u32>) -> OperationOccurrence {
    OperationOccurrence {
        template,
        universes: vec![p0()],
        sorts,
    }
}

pub(crate) fn law(template: Key, sorts: Vec<u32>, operations: Vec<u32>) -> LawOccurrence {
    LawOccurrence {
        template,
        universes: vec![p0()],
        sorts,
        operations,
    }
}

/// `SG: uparams=1; sorts=[Tsort([Param(0)])]; ops=[Tmul([Param(0)],[0])]; laws=[Tassoc(...,[0],[0])]`.
pub(crate) fn semigroup(keys: &TemplateKeys) -> Structure {
    Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(keys)],
        operations: vec![operation(keys.mul, vec![0])],
        laws: vec![law(keys.assoc, vec![0], vec![0])],
    }
}

/// `MON`: the same sort; `Tmul`, `Tone`; `Tassoc`, `Tleft`, `Tright`. No Semigroup reference.
pub(crate) fn monoid(keys: &TemplateKeys) -> Structure {
    Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(keys)],
        operations: vec![operation(keys.mul, vec![0]), operation(keys.one, vec![0])],
        laws: vec![
            law(keys.assoc, vec![0], vec![0]),
            law(keys.left, vec![0], vec![0, 1]),
            law(keys.right, vec![0], vec![0, 1]),
        ],
    }
}

/// `MON` with its right-unit law deleted: well formed, but a different subject.
pub(crate) fn monoid_without_right_unit(keys: &TemplateKeys) -> Structure {
    let mut structure = monoid(keys);
    structure.laws.pop();
    structure
}

pub(crate) fn name(parts: &[&str]) -> Name {
    Name {
        segments: parts
            .iter()
            .map(|part| NameSegment::Text((*part).to_owned()))
            .collect(),
    }
}

/// MON on two operation slots of the same shape (`Tmul`, `Tmul`), with associativity bound to
/// `associative_slot`. Binding the other slot is the consistent permutation of the first (I08).
pub(crate) fn same_shaped_pair(keys: &TemplateKeys, associative_slot: u32) -> Structure {
    Structure {
        universe_parameters: 1,
        sorts: vec![sort_occurrence(keys)],
        operations: vec![operation(keys.mul, vec![0]), operation(keys.mul, vec![0])],
        laws: vec![law(keys.assoc, vec![0], vec![associative_slot])],
    }
}

/// MON over a declared context of two universe parameters, of which only the first occurs.
pub(crate) fn wide_monoid(keys: &TemplateKeys) -> Structure {
    let mut structure = monoid(keys);
    structure.universe_parameters = 2;
    structure
}

/// Exact synthetic source artifacts in the `MG-COMP-1 synthetic source 1` grammar. Their bytes, read
/// by the independent census in `synthetic`, select the structure; no builder fixture is consulted.
pub(crate) const SEMIGROUP_SOURCE: &[u8] = b"MG-COMP-1 synthetic source 1
name Loom Semigroup
universes 1
sort Tsort P0
operation Tmul P0 ; 0
law Tassoc P0 ; 0 ; 0
";
pub(crate) const MONOID_SOURCE: &[u8] = b"MG-COMP-1 synthetic source 1
name Loom Monoid
universes 1
sort Tsort P0
operation Tmul P0 ; 0
operation Tone P0 ; 0
law Tassoc P0 ; 0 ; 0
law Tleft P0 ; 0 ; 0 1
law Tright P0 ; 0 ; 0 1
";
pub(crate) const SECOND_MONOID_SOURCE: &[u8] = b"MG-COMP-1 synthetic source 1
name Fixture MonoidCore
universes 1
sort Tsort P0
operation Tmul P0 ; 0
operation Tone P0 ; 0
law Tassoc P0 ; 0 ; 0
law Tleft P0 ; 0 ; 0 1
law Tright P0 ; 0 ; 0 1
";
pub(crate) const MONOID_WITHOUT_RIGHT_UNIT_SOURCE: &[u8] = b"MG-COMP-1 synthetic source 1
name Loom MonoidWithoutRightUnit
universes 1
sort Tsort P0
operation Tmul P0 ; 0
operation Tone P0 ; 0
law Tassoc P0 ; 0 ; 0
law Tleft P0 ; 0 ; 0 1
";
pub(crate) const WIDE_MONOID_SOURCE: &[u8] = b"MG-COMP-1 synthetic source 1
name Loom WideMonoid
universes 2
sort Tsort P0
operation Tmul P0 ; 0
operation Tone P0 ; 0
law Tassoc P0 ; 0 ; 0
law Tleft P0 ; 0 ; 0 1
law Tright P0 ; 0 ; 0 1
";

/// Paper vectors: Codex A, `2026-10-07-CODEX-A-MASTERGRAPH-STAGE-A-CONTRACT/WIRE_VECTORS.json`
/// (SHA-256 `5c85544364eb4911c1f033444339260806b07035823d1c41ea395cfe5ab294d5`). Name, domain, SHA-256, complete `E` bytes.
pub(crate) const RECORD_VECTORS: [(&str, u16, &str, &str); 8] = [
    (
        "Sort",
        0x0101,
        "4a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d",
        "4c4f4f4d00434f4d504f534954494f4e000100010001014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c5010000000200000000",
    ),
    (
        "Mul",
        0x0102,
        "9d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef6864",
        "4c4f4f4d00434f4d504f534954494f4e000100010002014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000020000000000000000000000000000000000000001",
    ),
    (
        "One",
        0x0102,
        "7b1d4b2aa6e11097955d242364b2661806e6c23ff9207ddd0ce38b35fe9b1702",
        "4c4f4f4d00434f4d504f534954494f4e000100010002014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c5010000000100000000000000020000000000000000000000000000000001",
    ),
    (
        "Assoc",
        0x0103,
        "ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c",
        "4c4f4f4d00434f4d504f534954494f4e000100010003014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c501000000010000000000000002000000000100000000000000020000000000000000000000000000000000000001030000000000000000000000000000000000000001000000000200000000000000010000000002000000000000000000000000000100000000020000000100000000020000000000000000000000000100000000020000000000000000010000000002000000",
    ),
    (
        "LeftId",
        0x0103,
        "7b8c0649b054f5136150c863ae7f9d924adf7843007ffb2bad8090feb55bc01a",
        "4c4f4f4d00434f4d504f534954494f4e000100010003014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000020000000000000002000000000000000000000000000000000000000100000000000000000000000001010000000000000000000000010000000002000000000000000101000000000000000000000000000000000000000000",
    ),
    (
        "RightId",
        0x0103,
        "7827d64f08c24b884ec877134314e535372d65eeacc7a290167d93ff9447bea3",
        "4c4f4f4d00434f4d504f534954494f4e000100010003014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000020000000000000002000000000000000000000000000000000000000100000000000000000000000001010000000000000000000000010000000002000000000000000000000000010100000000000000000000000000000000",
    ),
    (
        "SG",
        0x0104,
        "2481a194b198c1a4aa13028f0a6ca5114582f1be8fec5f3da58bed871f1a18c8",
        "4c4f4f4d00434f4d504f534954494f4e000100010004014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c501000000010000000000000001014a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d01000000000000000200000000010000000000000002019d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef68640100000000000000020000000001000000000000000000000001000000000000000301ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c01000000000000000200000000010000000000000000000000010000000000000000000000",
    ),
    (
        "MON",
        0x0104,
        "b68746e9d96f5fc87953e467bdfc6b4649cbc60bbace02cc1e2ae2371647e710",
        "4c4f4f4d00434f4d504f534954494f4e000100010004014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c501000000010000000000000001014a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d01000000000000000200000000020000000000000002019d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef68640100000000000000020000000001000000000000000000000002017b1d4b2aa6e11097955d242364b2661806e6c23ff9207ddd0ce38b35fe9b17020100000000000000020000000001000000000000000000000003000000000000000301ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c0100000000000000020000000001000000000000000000000001000000000000000000000003017b8c0649b054f5136150c863ae7f9d924adf7843007ffb2bad8090feb55bc01a010000000000000002000000000100000000000000000000000200000000000000000000000100000003017827d64f08c24b884ec877134314e535372d65eeacc7a290167d93ff9447bea30100000000000000020000000001000000000000000000000002000000000000000000000001000000",
    ),
];

/// Paper occurrence keys: structure, kind tag, slot, SHA-256.
pub(crate) const OCCURRENCE_VECTORS: [(&str, u8, u32, &str); 9] = [
    (
        "SG",
        0,
        0,
        "9fa5360b2a0a98ae9ba6f8ab3fddcb2b5f82ecd9fe5c870056fdc1e56576a2ec",
    ),
    (
        "SG",
        1,
        0,
        "6dd03080635938d5cdaaedb2a39f39371f1cdf5f4794730c67ee95936d8da206",
    ),
    (
        "SG",
        2,
        0,
        "09f0d9e04ec51184c2c69cb2e5008b0c1f167bf50194d7ee63db9d36a3622d59",
    ),
    (
        "MON",
        0,
        0,
        "f5a2afba967a891b16a56e50ef48c53a05b445c205d8477af834a562e8b450f1",
    ),
    (
        "MON",
        1,
        0,
        "875badfd7b614b014e3674d4c707f7806cd961f693756d5170f81ba416041200",
    ),
    (
        "MON",
        1,
        1,
        "a899def97ed52880983743eea7fbfe1cd5aeac7769875bf15394268d032b7607",
    ),
    (
        "MON",
        2,
        0,
        "be0779df7391dc0654f51837cbf65b69253882a9fd3d07f570282e6a708c5bea",
    ),
    (
        "MON",
        2,
        1,
        "1213e035da2853c902e6e11e12a8342362c6f2160b12c2520b5bcc8c9a29e4aa",
    ),
    (
        "MON",
        2,
        2,
        "3c19ec596de0bcfe0e2bbc1e42c0d94caa7b1131d6fe39a22861e4b6a431fd9f",
    ),
];
