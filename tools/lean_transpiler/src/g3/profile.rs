//! The `LEAN-G3-MGCOMP1-CORE-1` import profile's selection, plumbing allowlist and required census
//! populations (design CENSUS.md). Names are structured segment paths, never display strings.

use super::census::{Disposition, POPULATIONS, Population};
use super::source::Binder;

pub const PROFILE_ID: &str = "LEAN-G3-MGCOMP1-CORE-1";

/// One constructor field of a selected class, in constructor-field order. `proof` marks a field
/// whose projection is a theorem; the others are definitions. `mode` is its exact constructor binder
/// mode; `exclusion` is the rule that identifies a retained field of an output before it is excluded;
/// `shape`, when given, is the exact schema of a data field that no output path checks: ordinary
/// binders of these domains ending in the carrier.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub segment: &'static [u8],
    pub disposition: Disposition,
    pub proof: bool,
    pub mode: Binder,
    pub exclusion: Exclusion,
    pub shape: Option<&'static [Domain]>,
}

/// One binder domain of a profile schema: the class's carrier, or the export's `Nat` constant (with
/// no universe argument).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    Carrier,
    Nat,
}

/// How a retained output field is identified (design §2: an exclusion needs its declared type and
/// dependencies, never a default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exclusion {
    /// Not retained by an output.
    None,
    /// An instance field whose type is exactly the selected class `class` (a `CLASSES` index) at
    /// the output's universe, applied to its carrier.
    Dictionary { class: usize },
    /// A field whose type is exactly `autoParam.{0}` applied to a statement and to the tactic
    /// constant `<class>.<segment>._autoParam`, never unfolded. The statement is a proposition of
    /// ordinary binders of exactly the `statement` domains ending in the carrier's checked equality,
    /// with both sides typed at the carrier, and it mentions the receiver's field `field`.
    AutoParamOn {
        field: u64,
        statement: &'static [Domain],
    },
}

/// A selected class-like declaration. Its constructor is `<name>.mk`, its recursor `<name>.rec`
/// and each projection `<name>.<field>`.
#[derive(Clone, Copy, Debug)]
pub struct Class {
    pub name: &'static [&'static [u8]],
    pub disposition: Disposition,
    pub fields: &'static [Field],
}

const fn field(
    segment: &'static [u8],
    disposition: Disposition,
    proof: bool,
    mode: Binder,
) -> Field {
    Field {
        segment,
        disposition,
        proof,
        mode,
        exclusion: Exclusion::None,
        shape: None,
    }
}

const fn retained(
    segment: &'static [u8],
    proof: bool,
    mode: Binder,
    exclusion: Exclusion,
) -> Field {
    Field {
        segment,
        disposition: RetainedUnsupported,
        proof,
        mode,
        exclusion,
        shape: None,
    }
}

use super::census::Disposition::{DirectLaw, DirectOperation, DirectSort, RetainedUnsupported};
use super::source::Binder::{Default as Explicit, InstImplicit};

/// Every selected class's constructor binds its carrier implicitly; this is the carrier's mode.
pub const CARRIER_MODE: Binder = Binder::Implicit;

pub const CLASSES: [Class; 6] = [
    Class {
        name: &[b"Mul"],
        disposition: DirectSort,
        fields: &[field(b"mul", DirectOperation, false, Explicit)],
    },
    Class {
        name: &[b"One"],
        disposition: DirectSort,
        fields: &[field(b"one", DirectOperation, false, Explicit)],
    },
    Class {
        name: &[b"NPow"],
        disposition: RetainedUnsupported,
        // `npow : Nat -> M -> M`: no output path checks it, so its schema is the profile's.
        fields: &[Field {
            shape: Some(&[Domain::Nat, Domain::Carrier]),
            ..field(b"npow", RetainedUnsupported, false, Explicit)
        }],
    },
    Class {
        name: &[b"Semigroup"],
        disposition: DirectSort,
        fields: &[
            field(b"toMul", DirectOperation, false, InstImplicit),
            field(b"mul_assoc", DirectLaw, true, Explicit),
        ],
    },
    Class {
        name: &[b"MulOneClass"],
        disposition: DirectSort,
        fields: &[
            field(b"toOne", DirectOperation, false, InstImplicit),
            field(b"toMul", DirectOperation, false, InstImplicit),
            field(b"one_mul", DirectLaw, true, Explicit),
            field(b"mul_one", DirectLaw, true, Explicit),
        ],
    },
    Class {
        name: &[b"Monoid"],
        disposition: DirectSort,
        fields: &[
            field(b"toOne", DirectOperation, false, InstImplicit),
            field(b"toMul", DirectOperation, false, InstImplicit),
            field(b"mul_assoc", DirectLaw, true, Explicit),
            field(b"one_mul", DirectLaw, true, Explicit),
            field(b"mul_one", DirectLaw, true, Explicit),
            retained(
                b"toNPow",
                false,
                InstImplicit,
                Exclusion::Dictionary { class: 2 },
            ),
            // `npow_zero : forall (x : M), npow 0 x = 1`.
            retained(
                b"npow_zero",
                true,
                Explicit,
                Exclusion::AutoParamOn {
                    field: 5,
                    statement: &[Domain::Carrier],
                },
            ),
            // `npow_succ : forall (n : Nat) (x : M), npow (n + 1) x = npow n x * x`.
            retained(
                b"npow_succ",
                true,
                Explicit,
                Exclusion::AutoParamOn {
                    field: 5,
                    statement: &[Domain::Nat, Domain::Carrier],
                },
            ),
        ],
    },
];

/// The selected helper definitions, each a `CheckedHelperPathToSlot` row.
pub const HELPERS: [&[&[u8]]; 2] = [&[b"Monoid", b"toSemigroup"], &[b"Monoid", b"toMulOneClass"]];

/// Outside dependencies whose disposition is `RepresentationOnlyForThisView`; every other reached
/// outside dependency is `RetainedUnsupported`.
pub const PLUMBING: [&[&[u8]]; 15] = [
    &[b"Eq"],
    &[b"Eq", b"refl"],
    &[b"Eq", b"rec"],
    &[b"outParam"],
    &[b"HMul"],
    &[b"HMul", b"mk"],
    &[b"HMul", b"rec"],
    &[b"HMul", b"hMul"],
    &[b"instHMul"],
    &[b"OfNat"],
    &[b"OfNat", b"mk"],
    &[b"OfNat", b"rec"],
    &[b"OfNat", b"ofNat"],
    &[b"One", b"toOfNat1"],
    &[b"autoParam"],
];

/// The single-segment names whose immediate application marks a binder role (G2 normalized.rs).
pub const OUT_PARAM: &[u8] = b"outParam";
pub const SEMI_OUT_PARAM: &[u8] = b"semiOutParam";

/// Selected rows: one per class, field, projection, constructor and recursor, then the helpers.
pub const SELECTED_ROWS: usize = 54;

/// The populations a complete census of the bound capture must have, indexed by
/// [`Population::index`].
pub const EXPECTED: [u64; POPULATIONS] = {
    let mut expected = [0_u64; POPULATIONS];
    expected[Population::Class.index()] = 6;
    expected[Population::Field.index()] = 17;
    expected[Population::Projection.index()] = 17;
    expected[Population::Helper.index()] = 2;
    expected[Population::Constructor.index()] = 6;
    expected[Population::Recursor.index()] = 6;
    expected[Population::Dependency.index()] = 379;
    expected[Population::ArchiveSurplus.index()] = 28;
    expected[Population::Metadata.index()] = 6_340;
    expected[Population::RoleAbsent.index()] = 3_651;
    expected[Population::RoleOutParam.index()] = 19;
    expected[Population::RoleSemiOutParam.index()] = 0;
    expected[Population::Reached.index()] = 416;
    expected[Population::Total.index()] = 6_801;
    expected
};

/// One operation slot of an output structure: the dictionary field of the selected class and the
/// operation field inside that dictionary's own class.
#[derive(Clone, Copy, Debug)]
pub struct OperationPath {
    pub field: u64,
    pub dictionary_field: u64,
}

/// One output structure: its selected class (a `CLASSES` index), its operation slots in output order
/// (WIRE §8: multiplication before unit), its law fields in output order (associativity, left unit,
/// right unit) and the fields it retains without a destination.
#[derive(Clone, Copy, Debug)]
pub struct Output {
    pub class: usize,
    pub operations: &'static [OperationPath],
    pub laws: &'static [u64],
    pub retained: &'static [u64],
}

/// `SG` from `Semigroup`, then `MON` from `Monoid` (design §5).
pub const OUTPUTS: [Output; 2] = [
    Output {
        class: 3,
        operations: &[OperationPath {
            field: 0,
            dictionary_field: 0,
        }],
        laws: &[1],
        retained: &[],
    },
    Output {
        class: 5,
        operations: &[
            OperationPath {
                field: 1,
                dictionary_field: 0,
            },
            OperationPath {
                field: 0,
                dictionary_field: 0,
            },
        ],
        laws: &[2, 3, 4],
        retained: &[5, 6, 7],
    },
];

/// The output whose receiver every helper starts from (`MON`).
pub const HELPER_SOURCE: usize = 1;

/// The `CLASSES` index each helper of `HELPERS` constructs.
pub const HELPER_TARGETS: [usize; 2] = [3, 4];

/// The plumbing definitions delta may unfold; with the selected data-field projections they are the
/// whole unfold list. Theorems are never unfolded. `autoParam` is not on it: it is only inspected,
/// by the excluded-field rule (`Exclusion::AutoParamOn`), so a supported law that needs it refuses.
pub const UNFOLD_PLUMBING: [&[&[u8]]; 5] = [
    &[b"HMul", b"hMul"],
    &[b"instHMul"],
    &[b"OfNat", b"ofNat"],
    &[b"One", b"toOfNat1"],
    &[b"outParam"],
];

/// The memo sites of one extraction: each output law is derived twice (from its constructor field
/// and from its projection theorem), and each helper law argument once (1 + 3 output laws, so 8;
/// 1 + 2 helper laws, so 3).
pub const MEMO_SITES: usize = 11;

/// The wrapper the excluded-field rule inspects, and the last segment of each wrapped field's
/// tactic constant (`<class>.<field>._autoParam`).
pub const AUTO_PARAM: &[&[u8]] = &[b"autoParam"];
pub const AUTO_PARAM_TACTIC: &[u8] = b"_autoParam";

/// The natural numbers of `Domain::Nat`.
pub const NAT: &[&[u8]] = &[b"Nat"];

/// Every law variable and every retained-statement binder is an ordinary binder (design §3.2).
pub const LAW_BINDER_MODE: Binder = Binder::Default;

/// The recursor segment of every selected class (`<class>.rec`), and its universe parameter count:
/// the class's own and the motive's.
pub const RECURSOR: &[u8] = b"rec";
pub const RECURSOR_UNIVERSES: u32 = 2;

/// The numeral plumbing whose index must be exactly the literal `OF_NAT_INDEX`.
pub const OF_NAT: &[&[u8]] = &[b"OfNat", b"ofNat"];
pub const OF_NAT_INDEX: &[u8] = b"1";

/// The homogeneous equality every law ends in.
pub const EQUALITY: &[&[u8]] = &[b"Eq"];

/// The constructor segment of every selected class.
pub const CONSTRUCTOR: &[u8] = b"mk";

/// The item code of field `field` of selected class `class` (`CLASSES` index); `field` 0xFF names
/// the class itself.
pub const fn item(class: usize, field: u64) -> u32 {
    ((class as u32) << 8) | (field as u32 & 0xFF)
}

/// The item code of argument `field` of helper `helper`.
pub const fn helper_item(helper: usize, field: u64) -> u32 {
    0x1000 | ((helper as u32) << 8) | (field as u32 & 0xFF)
}
