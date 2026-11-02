//! PROPOSED (T2 R1): the checked construction over T1's raw custody profile
//! inside `AbiSignature`. It only reads the module and the ABI. It adds no
//! producer, ordinary validator exemption, issuer, engine binding, wire
//! adoption or admission. Absent, unsupported and invalid stay distinct, and a
//! present profile that fails a check never falls back to the legacy absent
//! meaning. Version 1 means exactly the checks below (Claude A's T2 decisions).
use crate::compiler::target_layout::{LayoutError, NativeTargetIdentity};
use crate::lir::module::{LirModule, OwnershipClass, OwnershipShape};
use crate::lir::types::{
    AbiCustodyBorrowSource, AbiCustodyOwnership, AbiCustodyProfile, AbiParameterRole, AbiSignature,
    BorrowSource, ParameterOwnership, ResultOwnership, SumGroupBoundary, SumGroupDescriptor,
};
use crate::pcg::ids::{CallableEntrySignatureId, SemanticObjectId};

/// Whether the caller's site needs a profile. Only the caller knows this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyRequirement {
    /// A missing profile keeps the legacy meaning (`CustodyAbiCheck::Absent`).
    Optional,
    /// A missing profile is refused (`CustodyAbiError::MissingRequiredProfile`).
    Required,
}

/// Where the semantic roots for descriptor reconstruction come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyRoots {
    /// The callable protocol's domain and codomain, read from the module.
    Protocol(CallableEntrySignatureId),
    /// Roots the caller supplies, as the ordinary check takes for an ABI with
    /// no associated protocol. This is a structural check only.
    SelfDescribed {
        domain: Option<SemanticObjectId>,
        codomain: Option<SemanticObjectId>,
    },
}

/// Which roots a checked value was reconstructed against. T3 and the driver
/// must require `Protocol` (Claude A's decision on G-08).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckedRoots {
    Protocol(CallableEntrySignatureId),
    SelfDescribed,
}

/// The profile versions this checker supports. A raw number is supported only
/// through this list. Nothing produces a profile, so this adopts no wire layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustodyProfileVersion {
    V1,
}

impl CustodyProfileVersion {
    const SUPPORTED: [(u16, Self); 1] = [(1, Self::V1)];

    pub fn from_raw(raw: u16) -> Option<Self> {
        Self::SUPPORTED
            .iter()
            .find(|(value, _)| *value == raw)
            .map(|(_, version)| *version)
    }

    pub fn raw(self) -> u16 {
        match self {
            Self::V1 => 1,
        }
    }
}

/// The outcome of a check that found nothing invalid.
#[derive(Debug, Clone, Copy)]
pub enum CustodyAbiCheck<'a> {
    /// No profile, and none required: every legacy meaning is unchanged.
    Absent,
    /// A present, valid profile that version 1 gives no meaning: it is neither
    /// `Absent` nor `Checked`, and grants nothing (Claude A's choice 7).
    Unsupported(UnsupportedCustody),
    /// A present profile that passed every check below.
    Checked(CheckedCustodyAbi<'a>),
}

/// Why a valid present profile has no version 1 meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnsupportedCustody {
    /// The group's lanes are all trivial, so the ABI establishes no custody
    /// for it. Open for a later version.
    NoNonTrivialLane { group: usize },
    /// A Trivial lane on a static-permitting representation, which the
    /// ordinary ABI contract accepts. Version 1 requires a Trivial group lane
    /// to have a trivial shape, so it gives this lane no meaning. Open for a
    /// later version (Claude A's addendum on G1-01).
    StaticTrivialLane { group: usize, lane: usize },
}

/// A present profile whose every group corresponds exactly to the ABI's
/// reconstructed descriptors, the module's native target and the ABI lanes,
/// their representation classes included. It borrows the checked ABI; it owns
/// no custody and issues nothing.
#[derive(Debug, Clone, Copy)]
pub struct CheckedCustodyAbi<'a> {
    abi: &'a AbiSignature,
    profile: &'a AbiCustodyProfile,
    version: CustodyProfileVersion,
    roots: CheckedRoots,
}

impl<'a> CheckedCustodyAbi<'a> {
    pub fn abi(&self) -> &'a AbiSignature {
        self.abi
    }

    pub fn version(&self) -> CustodyProfileVersion {
        self.version
    }

    pub fn roots(&self) -> CheckedRoots {
        self.roots
    }

    pub fn target(&self) -> &'a NativeTargetIdentity {
        &self.profile.target
    }

    pub fn group_count(&self) -> usize {
        self.profile.groups.len()
    }

    pub fn group(&self, index: usize) -> Option<CheckedCustodyGroup<'a>> {
        let group = self.profile.groups.get(index)?;
        Some(CheckedCustodyGroup {
            index,
            descriptor: &group.descriptor,
            ownership: checked_ownership(index, &group.ownership),
        })
    }

    pub fn groups(&self) -> impl Iterator<Item = CheckedCustodyGroup<'a>> + 'a {
        let profile = self.profile;
        profile
            .groups
            .iter()
            .enumerate()
            .map(|(index, group)| CheckedCustodyGroup {
                index,
                descriptor: &group.descriptor,
                ownership: checked_ownership(index, &group.ownership),
            })
    }

    /// Canonical equality is equality of the complete `AbiSignature`, profile
    /// included. A key for this contract must be that complete ABI (for
    /// example its id interned by full equality), never a fingerprint, a
    /// layout or the groups alone.
    pub fn same_contract(&self, other: &CheckedCustodyAbi<'_>) -> bool {
        self.abi == other.abi
    }
}

/// One checked group: its index in the ABI's `sum_groups`, its descriptor
/// and its checked ownership.
#[derive(Debug, Clone, Copy)]
pub struct CheckedCustodyGroup<'a> {
    index: usize,
    descriptor: &'a SumGroupDescriptor,
    ownership: CheckedCustodyOwnership,
}

impl<'a> CheckedCustodyGroup<'a> {
    pub fn index(&self) -> usize {
        self.index
    }

    pub fn descriptor(&self) -> &'a SumGroupDescriptor {
        self.descriptor
    }

    pub fn boundary(&self) -> SumGroupBoundary {
        self.descriptor.boundary
    }

    pub fn ownership(&self) -> CheckedCustodyOwnership {
        self.ownership
    }

    /// True when the ABI form is a borrow. This is all it says: a false value
    /// says nothing about the issuers a use needs (for example a retained
    /// Produced result still needs D31-MS1 Q3's retained issuer).
    pub fn is_borrowed_form(&self) -> bool {
        !matches!(
            self.ownership,
            CheckedCustodyOwnership::Consumed | CheckedCustodyOwnership::Produced
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckedCustodyOwnership {
    /// A parameter group whose managed lanes the callee consumes.
    Consumed,
    /// A result group whose managed lanes the callee produces.
    Produced,
    /// A borrowed parameter group: its own loan root inside this ABI.
    BorrowedParameter,
    BorrowedFromStatic,
    BorrowedFromParameterGroup {
        index: usize,
    },
    BorrowedFromHiddenEnvironment,
}

fn checked_ownership(index: usize, ownership: &AbiCustodyOwnership) -> CheckedCustodyOwnership {
    match ownership {
        AbiCustodyOwnership::Consumed => CheckedCustodyOwnership::Consumed,
        AbiCustodyOwnership::Produced => CheckedCustodyOwnership::Produced,
        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup {
            index: source,
        }) if *source == index => CheckedCustodyOwnership::BorrowedParameter,
        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup {
            index: source,
        }) => CheckedCustodyOwnership::BorrowedFromParameterGroup { index: *source },
        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::Static) => {
            CheckedCustodyOwnership::BorrowedFromStatic
        }
        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::HiddenEnvironment) => {
            CheckedCustodyOwnership::BorrowedFromHiddenEnvironment
        }
    }
}

/// Each refusal names the first failing check. The checks run in this order.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CustodyAbiError {
    #[error("T2CustodyAbi: a required custody profile is absent")]
    MissingRequiredProfile,
    #[error("T2CustodyAbi: unsupported custody profile version {version}")]
    UnsupportedVersion { version: u16 },
    #[error("T2CustodyAbi: the callable protocol is unknown or undeclared")]
    UnknownProtocol,
    #[error("T2CustodyAbi: the ABI's sum groups do not reconstruct: {0}")]
    Descriptors(LayoutError),
    #[error("T2CustodyAbi: the profile's native target is not the module's")]
    WrongTarget,
    #[error("T2CustodyAbi: a present profile declares no group")]
    EmptyProfile,
    #[error("T2CustodyAbi: profile group {index} duplicates group {first}")]
    DuplicateGroup { index: usize, first: usize },
    #[error("T2CustodyAbi: the profile omits the ABI's group {index}")]
    OmittedGroup { index: usize },
    #[error("T2CustodyAbi: profile group {index} is the ABI's group {abi_index}, out of order")]
    OutOfOrderGroup { index: usize, abi_index: usize },
    #[error("T2CustodyAbi: profile group {index} has no ABI group")]
    ExtraGroup { index: usize },
    #[error("T2CustodyAbi: profile group {index} has the wrong boundary")]
    WrongBoundary { index: usize },
    #[error("T2CustodyAbi: profile group {index} has the wrong semantic root or sum")]
    WrongRoot { index: usize },
    #[error("T2CustodyAbi: profile group {index} has the wrong path")]
    WrongPath { index: usize },
    #[error("T2CustodyAbi: profile group {index} has the wrong logical lane map")]
    WrongLogicalMap { index: usize },
    #[error("T2CustodyAbi: profile group {index} has the wrong physical field map")]
    WrongPhysicalMap { index: usize },
    #[error("T2CustodyAbi: profile group {index} is stale")]
    StaleGroup { index: usize },
    #[error("T2CustodyAbi: borrow source of group {index} names missing group {source_index}")]
    BorrowSourceIndex { index: usize, source_index: usize },
    #[error("T2CustodyAbi: borrow source of group {index} is not a parameter group")]
    BorrowSourceRole { index: usize, source_index: usize },
    #[error(
        "T2CustodyAbi: lane {lane} of group {index} has a representation class its ownership forbids"
    )]
    LaneClass { index: usize, lane: usize },
    #[error("T2CustodyAbi: group {index} has an illegal ownership correspondence: {reason}")]
    IllegalOwnership { index: usize, reason: &'static str },
}

/// Check `abi`'s custody profile against `module`, whose callable semantic
/// table, representations, layouts and selected target are the authorities,
/// with the semantic roots taken as `roots` says.
///
/// The order is fixed: presence, version, roots, descriptor reconstruction,
/// native target, emptiness, group coverage, each group's lanes and ownership,
/// then version 1's supported meaning. Nothing is mutated.
pub fn check_custody_abi<'a>(
    module: &LirModule,
    abi: &'a AbiSignature,
    roots: CustodyRoots,
    requirement: CustodyRequirement,
) -> Result<CustodyAbiCheck<'a>, CustodyAbiError> {
    let Some(profile) = abi.custody_profile.as_deref() else {
        return match requirement {
            CustodyRequirement::Optional => Ok(CustodyAbiCheck::Absent),
            CustodyRequirement::Required => Err(CustodyAbiError::MissingRequiredProfile),
        };
    };
    let version = CustodyProfileVersion::from_raw(profile.version).ok_or(
        CustodyAbiError::UnsupportedVersion {
            version: profile.version,
        },
    )?;
    let (domain, codomain, checked_roots) = match roots {
        CustodyRoots::Protocol(protocol) => {
            let entry = module
                .callable_signatures
                .semantic(protocol)
                .map_err(|_| CustodyAbiError::UnknownProtocol)?;
            (
                Some(entry.domain),
                Some(entry.codomain),
                CheckedRoots::Protocol(protocol),
            )
        }
        CustodyRoots::SelfDescribed { domain, codomain } => {
            (domain, codomain, CheckedRoots::SelfDescribed)
        }
    };
    // SOURCE: the ordinary root check recomputes every expected descriptor from
    // the semantic roots and the classifier's layouts and requires exact
    // equality. That establishes completeness, unique coverage and both lane
    // maps of `abi.sum_groups`; the profile is then compared with them exactly.
    module
        .validate_sum_group_roots(abi, domain, codomain)
        .map_err(CustodyAbiError::Descriptors)?;
    if profile.target != *module.selected_target.native_identity() {
        return Err(CustodyAbiError::WrongTarget);
    }
    if profile.groups.is_empty() {
        return Err(CustodyAbiError::EmptyProfile);
    }
    check_coverage(abi, profile)?;
    // Every group is checked before an unsupported status is reported, so
    // invalidity in any group takes precedence. The first reason in group
    // order is reported; within a group, a static Trivial lane comes first.
    let mut unsupported = None;
    for (index, group) in profile.groups.iter().enumerate() {
        let status = check_group(module, abi, profile, index, &group.ownership)?;
        let reason = match status {
            GroupStatus {
                static_trivial_lane: Some(lane),
                ..
            } => Some(UnsupportedCustody::StaticTrivialLane { group: index, lane }),
            GroupStatus {
                non_trivial: false, ..
            } => Some(UnsupportedCustody::NoNonTrivialLane { group: index }),
            _ => None,
        };
        if unsupported.is_none() {
            unsupported = reason;
        }
    }
    if let Some(reason) = unsupported {
        return Ok(CustodyAbiCheck::Unsupported(reason));
    }
    Ok(CustodyAbiCheck::Checked(CheckedCustodyAbi {
        abi,
        profile,
        version,
        roots: checked_roots,
    }))
}

fn check_coverage(abi: &AbiSignature, profile: &AbiCustodyProfile) -> Result<(), CustodyAbiError> {
    let groups = &profile.groups;
    for index in 1..groups.len() {
        if let Some(first) = groups[..index]
            .iter()
            .position(|earlier| earlier.descriptor == groups[index].descriptor)
        {
            return Err(CustodyAbiError::DuplicateGroup { index, first });
        }
    }
    for (index, group) in groups.iter().enumerate() {
        let actual = &group.descriptor;
        if abi.sum_groups.get(index) == Some(actual) {
            continue;
        }
        // INFERENCE: an exact match can only lie later. Every earlier profile
        // group equals its ABI group, so an earlier match is a duplicate,
        // which the scan above already refused.
        if let Some(abi_index) = abi.sum_groups.iter().position(|g| g == actual) {
            let present_later = abi
                .sum_groups
                .get(index)
                .is_some_and(|wanted| groups[index + 1..].iter().any(|g| g.descriptor == *wanted));
            return Err(if present_later {
                CustodyAbiError::OutOfOrderGroup { index, abi_index }
            } else {
                CustodyAbiError::OmittedGroup { index }
            });
        }
        let Some(wanted) = abi.sum_groups.get(index) else {
            return Err(CustodyAbiError::ExtraGroup { index });
        };
        return Err(if actual.boundary != wanted.boundary {
            CustodyAbiError::WrongBoundary { index }
        } else if actual.semantic_root != wanted.semantic_root
            || actual.semantic_sum != wanted.semantic_sum
        {
            CustodyAbiError::WrongRoot { index }
        } else if actual.path != wanted.path {
            CustodyAbiError::WrongPath { index }
        } else if actual.tag_position != wanted.tag_position
            || actual.logical_range != wanted.logical_range
            || actual.logical != wanted.logical
        {
            CustodyAbiError::WrongLogicalMap { index }
        } else if actual.physical != wanted.physical {
            CustodyAbiError::WrongPhysicalMap { index }
        } else {
            CustodyAbiError::StaleGroup { index }
        });
    }
    if groups.len() < abi.sum_groups.len() {
        return Err(CustodyAbiError::OmittedGroup {
            index: groups.len(),
        });
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LaneClass {
    Legal,
    /// A Trivial lane that only the ordinary static alternative accepts.
    StaticTrivial,
    Illegal,
}

/// The ordinary ABI rule for a lane's representation (SOURCE:
/// `OwnershipValidator::validate_abi_ownership`): Borrowed and BorrowedFrom
/// need a BorrowableReference class, Consumed and Produced a Managed one that
/// is not trivial or immortal-only, and a Trivial lane a trivial shape or a
/// static-permitting representation. Version 1 accepts a Trivial group lane
/// only with a trivial shape; the static alternative is reported unsupported,
/// never invalid (Claude A's addendum on G1-01).
fn lane_class(
    module: &LirModule,
    representation: crate::compiler::lowering_plan::RepresentationId,
    trivial: bool,
    borrowed: bool,
) -> LaneClass {
    let Some(metadata) = module.representations.get(representation) else {
        return LaneClass::Illegal;
    };
    let shape = module.representations.ownership_shape(representation);
    let legal = if trivial {
        if shape == OwnershipShape::Trivial {
            return LaneClass::Legal;
        }
        if permits_static(module, representation, &shape) {
            return LaneClass::StaticTrivial;
        }
        false
    } else if borrowed {
        metadata.ownership == OwnershipClass::BorrowableReference
    } else {
        metadata.ownership == OwnershipClass::Managed
            && !matches!(
                shape,
                OwnershipShape::Trivial | OwnershipShape::ImmortalOnly
            )
    };
    if legal {
        LaneClass::Legal
    } else {
        LaneClass::Illegal
    }
}

/// SOURCE: the same disjunction as the ordinary validator's private
/// `representation_permits_static` (`ownership_validator.rs` 3999 to 4030 at
/// `df09857`), restated here because T2 does not touch that file.
fn permits_static(
    module: &LirModule,
    representation: crate::compiler::lowering_plan::RepresentationId,
    shape: &OwnershipShape,
) -> bool {
    let builtins = &module.representations.builtins;
    let kind = &module.representations.entries[representation].kind;
    representation == builtins.static_environment
        || representation == builtins.managed_environment
        || representation == builtins.borrowed_environment
        || kind.callable_signature().is_some()
        || kind.dictionary_schema().is_some()
        || matches!(shape, OwnershipShape::ImmortalOnly)
}

/// What one valid group establishes under version 1.
#[derive(Debug, Clone, Copy)]
struct GroupStatus {
    non_trivial: bool,
    static_trivial_lane: Option<usize>,
}

/// Checks one group's lanes and ownership.
fn check_group(
    module: &LirModule,
    abi: &AbiSignature,
    profile: &AbiCustodyProfile,
    index: usize,
    ownership: &AbiCustodyOwnership,
) -> Result<GroupStatus, CustodyAbiError> {
    let group = &profile.groups[index].descriptor;
    let range = group.logical_range.clone();
    let illegal = |reason| CustodyAbiError::IllegalOwnership { index, reason };
    let mut non_trivial = false;
    let mut static_trivial_lane = None;
    match group.boundary {
        SumGroupBoundary::Parameter => {
            // SOURCE: the root check placed the range inside `params`, after a
            // hidden environment; `get` keeps this total all the same.
            let lanes = abi
                .params
                .get(range.clone())
                .ok_or(illegal("lane outside the ABI"))?;
            for (lane, parameter) in range.clone().zip(lanes) {
                let trivial = parameter.ownership == ParameterOwnership::Trivial;
                let borrowed = parameter.ownership == ParameterOwnership::Borrowed;
                match lane_class(module, parameter.representation, trivial, borrowed) {
                    LaneClass::Legal => {}
                    LaneClass::StaticTrivial => {
                        static_trivial_lane.get_or_insert(lane);
                    }
                    LaneClass::Illegal => return Err(CustodyAbiError::LaneClass { index, lane }),
                }
            }
            let expected =
                match ownership {
                    AbiCustodyOwnership::Consumed => ParameterOwnership::Consumed,
                    AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup {
                        index: source,
                    }) if *source == index => ParameterOwnership::Borrowed,
                    AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup {
                        index: source,
                    }) => {
                        return Err(borrow_source_error(profile, index, *source).unwrap_or(
                            illegal("a parameter group's loan root is a different group"),
                        ));
                    }
                    AbiCustodyOwnership::BorrowedFrom(_) => {
                        return Err(illegal(
                            "a parameter group borrows only as its own loan root",
                        ));
                    }
                    AbiCustodyOwnership::Produced => {
                        return Err(illegal("a parameter group cannot be produced"));
                    }
                };
            for parameter in lanes {
                if parameter.role != AbiParameterRole::User {
                    return Err(illegal("a group lane is not a user parameter"));
                }
                if parameter.ownership == ParameterOwnership::Trivial {
                    continue;
                }
                if parameter.ownership != expected {
                    return Err(illegal("a lane's ownership differs from the group's"));
                }
                non_trivial = true;
            }
        }
        SumGroupBoundary::Result => {
            let lanes = abi
                .returns
                .get(range.clone())
                .ok_or(illegal("lane outside the ABI"))?;
            for (lane, result) in range.clone().zip(lanes) {
                let trivial = result.ownership == ResultOwnership::Trivial;
                let borrowed = matches!(result.ownership, ResultOwnership::BorrowedFrom(_));
                match lane_class(module, result.representation, trivial, borrowed) {
                    LaneClass::Legal => {}
                    LaneClass::StaticTrivial => {
                        static_trivial_lane.get_or_insert(lane);
                    }
                    LaneClass::Illegal => return Err(CustodyAbiError::LaneClass { index, lane }),
                }
            }
            let source_range = match ownership {
                AbiCustodyOwnership::Produced => None,
                AbiCustodyOwnership::Consumed => {
                    return Err(illegal("a result group cannot be consumed"));
                }
                AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::Static) => None,
                AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::HiddenEnvironment) => {
                    if !abi
                        .params
                        .first()
                        .is_some_and(|p| p.role == AbiParameterRole::HiddenEnvironment)
                    {
                        return Err(illegal("the ABI has no hidden environment"));
                    }
                    None
                }
                AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup {
                    index: source,
                }) => {
                    if let Some(error) = borrow_source_error(profile, index, *source) {
                        return Err(error);
                    }
                    let root = &profile.groups[*source];
                    if root.ownership
                        != AbiCustodyOwnership::BorrowedFrom(
                            AbiCustodyBorrowSource::ParameterGroup { index: *source },
                        )
                    {
                        return Err(illegal("the source parameter group is not borrowed"));
                    }
                    Some(root.descriptor.logical_range.clone())
                }
            };
            for result in lanes {
                if result.ownership == ResultOwnership::Trivial {
                    continue;
                }
                let legal = match (ownership, result.ownership) {
                    (AbiCustodyOwnership::Produced, ResultOwnership::Produced) => true,
                    (
                        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::Static),
                        ResultOwnership::BorrowedFrom(BorrowSource::Static),
                    ) => true,
                    (
                        AbiCustodyOwnership::BorrowedFrom(
                            AbiCustodyBorrowSource::HiddenEnvironment,
                        ),
                        ResultOwnership::BorrowedFrom(BorrowSource::HiddenEnvironment),
                    ) => true,
                    // Choice 3 (G-03): the source lane is a non-trivial
                    // Borrowed lane of the borrowed source group.
                    (
                        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup {
                            ..
                        }),
                        ResultOwnership::BorrowedFrom(BorrowSource::Parameter(parameter)),
                    ) => {
                        let parameter = usize::from(parameter);
                        if !source_range
                            .as_ref()
                            .is_some_and(|r| r.contains(&parameter))
                        {
                            return Err(illegal("the source lane is outside the source group"));
                        }
                        if !abi
                            .params
                            .get(parameter)
                            .is_some_and(|p| p.ownership == ParameterOwnership::Borrowed)
                        {
                            return Err(illegal("the source lane is not a Borrowed lane"));
                        }
                        true
                    }
                    _ => false,
                };
                if !legal {
                    return Err(illegal("a lane's ownership differs from the group's"));
                }
                non_trivial = true;
            }
        }
    }
    Ok(GroupStatus {
        non_trivial,
        static_trivial_lane,
    })
}

fn borrow_source_error(
    profile: &AbiCustodyProfile,
    index: usize,
    source_index: usize,
) -> Option<CustodyAbiError> {
    match profile.groups.get(source_index) {
        None => Some(CustodyAbiError::BorrowSourceIndex {
            index,
            source_index,
        }),
        Some(source) if source.descriptor.boundary != SumGroupBoundary::Parameter => {
            Some(CustodyAbiError::BorrowSourceRole {
                index,
                source_index,
            })
        }
        Some(_) => None,
    }
}
