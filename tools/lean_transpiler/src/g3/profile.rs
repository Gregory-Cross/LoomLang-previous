//! The `LEAN-G3-MGCOMP1-CORE-1` import profile's selection, plumbing allowlist and required census
//! populations (design CENSUS.md). Names are structured segment paths, never display strings.

use super::census::{Disposition, POPULATIONS, Population};

pub const PROFILE_ID: &str = "LEAN-G3-MGCOMP1-CORE-1";

/// One constructor field of a selected class, in constructor-field order. `proof` marks a field
/// whose projection is a theorem; the others are definitions.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub segment: &'static [u8],
    pub disposition: Disposition,
    pub proof: bool,
}

/// A selected class-like declaration. Its constructor is `<name>.mk`, its recursor `<name>.rec`
/// and each projection `<name>.<field>`.
#[derive(Clone, Copy, Debug)]
pub struct Class {
    pub name: &'static [&'static [u8]],
    pub disposition: Disposition,
    pub fields: &'static [Field],
}

const fn field(segment: &'static [u8], disposition: Disposition, proof: bool) -> Field {
    Field {
        segment,
        disposition,
        proof,
    }
}

use super::census::Disposition::{DirectLaw, DirectOperation, DirectSort, RetainedUnsupported};

pub const CLASSES: [Class; 6] = [
    Class {
        name: &[b"Mul"],
        disposition: DirectSort,
        fields: &[field(b"mul", DirectOperation, false)],
    },
    Class {
        name: &[b"One"],
        disposition: DirectSort,
        fields: &[field(b"one", DirectOperation, false)],
    },
    Class {
        name: &[b"NPow"],
        disposition: RetainedUnsupported,
        fields: &[field(b"npow", RetainedUnsupported, false)],
    },
    Class {
        name: &[b"Semigroup"],
        disposition: DirectSort,
        fields: &[
            field(b"toMul", DirectOperation, false),
            field(b"mul_assoc", DirectLaw, true),
        ],
    },
    Class {
        name: &[b"MulOneClass"],
        disposition: DirectSort,
        fields: &[
            field(b"toOne", DirectOperation, false),
            field(b"toMul", DirectOperation, false),
            field(b"one_mul", DirectLaw, true),
            field(b"mul_one", DirectLaw, true),
        ],
    },
    Class {
        name: &[b"Monoid"],
        disposition: DirectSort,
        fields: &[
            field(b"toOne", DirectOperation, false),
            field(b"toMul", DirectOperation, false),
            field(b"mul_assoc", DirectLaw, true),
            field(b"one_mul", DirectLaw, true),
            field(b"mul_one", DirectLaw, true),
            field(b"toNPow", RetainedUnsupported, false),
            field(b"npow_zero", RetainedUnsupported, true),
            field(b"npow_succ", RetainedUnsupported, true),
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
