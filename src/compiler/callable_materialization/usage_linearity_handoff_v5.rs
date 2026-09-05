//! Private UL-CM-I1 shadow authority. This module has no production caller.
#![allow(dead_code)]

use super::*;
use crate::pcg::callable_signature::{CallableEntrySignature, EffectSignature};
use crate::pcg::ids::SemanticObjectId;
use std::collections::{BTreeMap, BTreeSet};

const MAX_PROTOCOL_DECLARATIONS: usize = 1_048_576;
const MAX_PROTOCOL_REFERENCES: usize = 1_048_576;
const MAX_PARAMETER_ENTRIES: usize = 2_097_152;
const MAX_CAPTURE_RECORDS: usize = 1_048_576;
const MAX_CANONICAL_IDENTITY_WORK: usize = 16_777_216;
const MAX_AGGREGATE_WORK: usize = 67_108_864;
const MAX_CANONICAL_BYTES: usize = 67_108_864;
const MAX_SEMANTIC_DEPTH: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct StableDigestV1([u64; 4]);

fn stable_digest(domain: &[u8], bytes: &[u8]) -> StableDigestV1 {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    for (index, byte) in domain.iter().chain(bytes).enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    StableDigestV1(lanes)
}

fn write_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), I1Error> {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| I1Error::CanonicalLengthOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}
fn write_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), I1Error> {
    write_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}
fn write_path(bytes: &mut Vec<u8>, path: &[u16]) -> Result<(), I1Error> {
    write_len(bytes, path.len())?;
    for edge in path {
        bytes.extend_from_slice(&edge.to_le_bytes());
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct StableCanonicalIdentityV1 {
    bytes: Box<[u8]>,
    digest: StableDigestV1,
}
impl StableCanonicalIdentityV1 {
    fn canonical_bytes(&self) -> &[u8] {
        &self.bytes
    }
    fn validate(&self, domain: &'static [u8]) -> Result<(), I1Error> {
        (stable_digest(domain, &self.bytes) == self.digest)
            .then_some(())
            .ok_or(I1Error::CorruptStoredIdentity)
    }
    #[cfg(test)]
    fn corrupt_first_byte_for_test(&mut self) {
        if let Some(first) = self.bytes.first_mut() {
            *first ^= 0xff;
        }
    }
}

macro_rules! stable_identity_type {
    ($name:ident, $domain:literal) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        struct $name(StableCanonicalIdentityV1);
        impl $name {
            const DOMAIN: &'static [u8] = $domain;
            fn mint(session: &mut I1Session, payload: Vec<u8>) -> Result<Self, I1Error> {
                session.mint(Self::DOMAIN, payload).map(Self)
            }
            fn canonical_bytes(&self) -> &[u8] {
                self.0.canonical_bytes()
            }
            fn validate(&self) -> Result<(), I1Error> {
                self.0.validate(Self::DOMAIN)
            }
        }
    };
}
stable_identity_type!(
    StableBoundDeclarationAuthorityV1,
    b"LOOM\0BOUND_DECLARATION_AUTHORITY\0V1"
);
stable_identity_type!(StableSemanticObjectIdentityV1, b"LOOM\0SEMANTIC_OBJECT\0V1");
stable_identity_type!(
    CallableSemanticProtocolIdentity,
    b"LOOM\0CALLABLE_SEMANTIC_PROTOCOL\0V1"
);
stable_identity_type!(
    StableCallableOwnerDefinitionIdentityV5,
    b"LOOM\0CALLABLE_OWNER_DEFINITION\0V5"
);
stable_identity_type!(
    StableCallableProtocolDeclarationIdentity,
    b"LOOM\0CALLABLE_PROTOCOL_DECLARATION\0V1"
);
stable_identity_type!(
    StableCallableConstructionIdentityV5,
    b"LOOM\0CALLABLE_CONSTRUCTION\0V5"
);
stable_identity_type!(
    StableSourceApplicationConventionIdentity,
    b"LOOM\0SOURCE_APPLICATION_CONVENTION\0V1"
);
stable_identity_type!(
    StableSemanticParameterUsageProfileIdentityV1,
    b"LOOM\0SEMANTIC_PARAMETER_USAGE_PROFILE\0V1"
);
stable_identity_type!(
    StableCallableRequirementProducerIdentity,
    b"LOOM\0CALLABLE_REQUIREMENT_PRODUCER\0V1"
);
stable_identity_type!(
    StableConstructionCaptureContractIdentityV1,
    b"LOOM\0CALLABLE_CONSTRUCTION_CAPTURE\0V1"
);
stable_identity_type!(
    StableRecursiveCurrentRequirementIdentityV1,
    b"LOOM\0RECURSIVE_CURRENT_REQUIREMENT\0V1"
);
stable_identity_type!(
    StableSemanticResultUsageModeIdentityV1,
    b"LOOM\0SEMANTIC_RESULT_USAGE_MODE\0V1"
);
stable_identity_type!(
    StableShadowAuthorityIdentityV1,
    b"LOOM\0CALLABLE_USAGE_SHADOW_AUTHORITY\0I1"
);
stable_identity_type!(
    StableCallableFlowOccurrenceIdentityV1,
    b"LOOM\0CALLABLE_FLOW_OCCURRENCE\0V1"
);
stable_identity_type!(
    StableCallableCandidateOriginIdentityV1,
    b"LOOM\0CALLABLE_CANDIDATE_ORIGIN\0V1"
);
stable_identity_type!(
    StableCallableCandidateOriginSetIdentityV1,
    b"LOOM\0CALLABLE_CANDIDATE_ORIGIN_SET\0V1"
);
stable_identity_type!(
    StableOriginAwareInvocationIdentityV1,
    b"LOOM\0CALLABLE_ORIGIN_AWARE_INVOCATION\0V1"
);
stable_identity_type!(
    StableCandidateOriginReplayIdentityV1,
    b"LOOM\0CALLABLE_CANDIDATE_ORIGIN_REPLAY\0V1"
);
stable_identity_type!(
    StableOrdinaryOriginInvocationIdentityV1,
    b"LOOM\0ORDINARY_ORIGIN_INVOCATION\0V1"
);
stable_identity_type!(
    StableOrdinaryOriginReplayIdentityV1,
    b"LOOM\0ORDINARY_ORIGIN_REPLAY\0V1"
);
stable_identity_type!(
    StableCallableRequirementSubjectIdentityV1,
    b"LOOM\0CALLABLE_REQUIREMENT_SUBJECT\0V1"
);
stable_identity_type!(
    StableCandidateSubjectRequirementIdentityV1,
    b"LOOM\0CANDIDATE_SUBJECT_REQUIREMENT\0V1"
);
stable_identity_type!(
    StableTraversalProtocolProjectionIdentityV1,
    b"LOOM\0TRAVERSAL_PROTOCOL_PROJECTION\0V1"
);
stable_identity_type!(
    StablePrivateSubjectRequirementDerivationIdentityV1,
    b"LOOM\0PRIVATE_SUBJECT_REQUIREMENT_DERIVATION\0I2B_B"
);
stable_identity_type!(
    StableCallableProtocolUseSiteIdentityV1,
    b"LOOM\0CALLABLE_PROTOCOL_USE_SITE\0V1"
);
stable_identity_type!(
    StableCallableProtocolDeclarationProducerIdentityV1,
    b"LOOM\0CALLABLE_PROTOCOL_DECLARATION_PRODUCER\0V1"
);
stable_identity_type!(
    StableCallableProtocolUseRelationIdentityV1,
    b"LOOM\0CALLABLE_PROTOCOL_USE_RELATION\0V1"
);
stable_identity_type!(
    StableCandidateDefinitionSubjectIdentityV1,
    b"LOOM\0CALLABLE_CANDIDATE_DEFINITION_SUBJECT\0V1"
);
stable_identity_type!(
    StableCandidateDefinitionRequirementIdentityV1,
    b"LOOM\0CALLABLE_CANDIDATE_DEFINITION_MEET\0V1"
);
stable_identity_type!(
    StableMeetMismatchFactIdentityV1,
    b"LOOM\0CALLABLE_MEET_MISMATCH_FACT\0V1"
);
stable_identity_type!(
    StableCandidateNoCommonProtocolIdentityV1,
    b"LOOM\0CALLABLE_CANDIDATE_NO_COMMON_PROTOCOL\0V1"
);
stable_identity_type!(
    StableProtocolUsageRequirementIdentityV1,
    b"LOOM\0CALLABLE_PROTOCOL_MEET\0V1"
);
stable_identity_type!(
    StableClosedUseNoCommonProtocolIdentityV1,
    b"LOOM\0CALLABLE_CLOSED_USE_NO_COMMON_PROTOCOL\0V1"
);
stable_identity_type!(
    StableOpenProtocolUseOutcomeIdentityV1,
    b"LOOM\0CALLABLE_OPEN_PROTOCOL_USE_OUTCOME\0V1"
);
stable_identity_type!(
    StableProspectiveOrdinaryProtocolUseIdentityV1,
    b"LOOM\0PROSPECTIVE_ORDINARY_PROTOCOL_USE\0V1"
);
stable_identity_type!(
    StableProspectiveTraversalProtocolUseIdentityV1,
    b"LOOM\0PROSPECTIVE_TRAVERSAL_PROTOCOL_USE\0V1"
);
stable_identity_type!(
    StablePrivateCandidateProtocolMeetIdentityV1,
    b"LOOM\0CALLABLE_I2B_C_ROOT\0V1"
);

mod i2b_candidate_origin;
mod i2b_candidate_protocol_meet;
mod i2b_subject_requirement;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I1Limits {
    protocol_declarations: usize,
    protocol_references: usize,
    parameter_entries: usize,
    capture_records: usize,
    canonical_identity_work: usize,
    aggregate_work: usize,
    canonical_bytes: usize,
    semantic_depth: usize,
}
impl Default for I1Limits {
    fn default() -> Self {
        Self {
            protocol_declarations: MAX_PROTOCOL_DECLARATIONS,
            protocol_references: MAX_PROTOCOL_REFERENCES,
            parameter_entries: MAX_PARAMETER_ENTRIES,
            capture_records: MAX_CAPTURE_RECORDS,
            canonical_identity_work: MAX_CANONICAL_IDENTITY_WORK,
            aggregate_work: MAX_AGGREGATE_WORK,
            canonical_bytes: MAX_CANONICAL_BYTES,
            semantic_depth: MAX_SEMANTIC_DEPTH,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct I1Counters {
    protocol_declarations: usize,
    protocol_references: usize,
    parameter_entries: usize,
    capture_records: usize,
    canonical_identity_work: usize,
    aggregate_work: usize,
    canonical_bytes: usize,
    peak_semantic_depth: usize,
}
#[derive(Clone, Copy, Debug)]
enum ResourceKind {
    ProtocolDeclaration,
    ProtocolReference,
    ParameterEntry,
    CaptureRecord,
    CanonicalIdentity,
}
#[derive(Clone, Debug)]
struct I1Session {
    limits: I1Limits,
    counters: I1Counters,
    collision_index: BTreeMap<StableDigestV1, Box<[u8]>>,
    #[cfg(test)]
    force_digest: Option<StableDigestV1>,
}
impl I1Session {
    fn new(limits: I1Limits) -> Self {
        Self {
            limits,
            counters: I1Counters::default(),
            collision_index: BTreeMap::new(),
            #[cfg(test)]
            force_digest: None,
        }
    }
    fn charge(&mut self, kind: ResourceKind, amount: usize) -> Result<(), I1Error> {
        let (counter, limit, name) = match kind {
            ResourceKind::ProtocolDeclaration => (
                &mut self.counters.protocol_declarations,
                self.limits.protocol_declarations,
                "protocol declarations",
            ),
            ResourceKind::ProtocolReference => (
                &mut self.counters.protocol_references,
                self.limits.protocol_references,
                "protocol references",
            ),
            ResourceKind::ParameterEntry => (
                &mut self.counters.parameter_entries,
                self.limits.parameter_entries,
                "parameter entries",
            ),
            ResourceKind::CaptureRecord => (
                &mut self.counters.capture_records,
                self.limits.capture_records,
                "capture records",
            ),
            ResourceKind::CanonicalIdentity => (
                &mut self.counters.canonical_identity_work,
                self.limits.canonical_identity_work,
                "canonical identity work",
            ),
        };
        *counter = counter
            .checked_add(amount)
            .ok_or(I1Error::ResourceCounterOverflow(name))?;
        if *counter > limit {
            return Err(I1Error::ResourceLimitExceeded {
                resource: name,
                limit,
            });
        }
        self.counters.aggregate_work = self
            .counters
            .aggregate_work
            .checked_add(amount)
            .ok_or(I1Error::ResourceCounterOverflow("aggregate handoff work"))?;
        if self.counters.aggregate_work > self.limits.aggregate_work {
            return Err(I1Error::ResourceLimitExceeded {
                resource: "aggregate handoff work",
                limit: self.limits.aggregate_work,
            });
        }
        Ok(())
    }
    fn observe_depth(&mut self, depth: usize) -> Result<(), I1Error> {
        self.counters.peak_semantic_depth = self.counters.peak_semantic_depth.max(depth);
        if depth > self.limits.semantic_depth {
            Err(I1Error::SemanticDepthExceeded(self.limits.semantic_depth))
        } else {
            Ok(())
        }
    }
    fn mint(
        &mut self,
        domain: &'static [u8],
        payload: Vec<u8>,
    ) -> Result<StableCanonicalIdentityV1, I1Error> {
        self.charge(ResourceKind::CanonicalIdentity, 1)?;
        let total = domain
            .len()
            .checked_add(payload.len())
            .ok_or(I1Error::CanonicalLengthOverflow)?;
        self.counters.canonical_bytes = self
            .counters
            .canonical_bytes
            .checked_add(total)
            .ok_or(I1Error::CanonicalLengthOverflow)?;
        if self.counters.canonical_bytes > self.limits.canonical_bytes {
            return Err(I1Error::ResourceLimitExceeded {
                resource: "canonical bytes",
                limit: self.limits.canonical_bytes,
            });
        }
        let mut bytes = Vec::with_capacity(total);
        bytes.extend_from_slice(domain);
        bytes.extend_from_slice(&payload);
        let bytes = bytes.into_boxed_slice();
        #[cfg(test)]
        let digest = self
            .force_digest
            .unwrap_or_else(|| stable_digest(domain, &bytes));
        #[cfg(not(test))]
        let digest = stable_digest(domain, &bytes);
        if let Some(previous) = self.collision_index.get(&digest) {
            if previous.as_ref() != bytes.as_ref() {
                return Err(I1Error::StableDigestCollision);
            }
        } else {
            self.collision_index.insert(digest, bytes.clone());
        }
        Ok(StableCanonicalIdentityV1 { bytes, digest })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum I1Error {
    #[error("canonical length overflow")]
    CanonicalLengthOverflow,
    #[error("stored identity does not reproduce its digest")]
    CorruptStoredIdentity,
    #[error("one stable digest identifies unequal canonical bytes")]
    StableDigestCollision,
    #[error("{resource} exceeded the V1 limit of {limit}")]
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    #[error("{0} counter overflow")]
    ResourceCounterOverflow(&'static str),
    #[error("semantic identity depth exceeded {0}")]
    SemanticDepthExceeded(usize),
    #[error("semantic object {0:?} is missing")]
    MissingSemanticObject(SemanticObjectId),
    #[error("callable protocol {0:?} is missing or reserved")]
    MissingSemanticProtocol(CallableEntrySignatureId),
    #[error("only the frozen Pure semantic effect is supported")]
    UnsupportedSemanticEffect,
    #[error("semantic object/protocol graph contains a cycle")]
    RecursiveSemanticObject,
    #[error("source definition {0:?} has no sealed bound-declaration authority")]
    MissingSourceOwnerAuthority(DefId),
    #[error("production I2A source authority failed independent reconstruction")]
    InvalidProductionSourceAuthority,
    #[error("generated definition {0:?} has no grounded construction origin")]
    MissingGeneratedOwnerOrigin(DefId),
    #[error("generated owner origins do not converge")]
    GeneratedOwnerCycle,
    #[error("two definitions have equal V5 owner bytes")]
    DuplicateOwnerIdentity,
    #[error("one construction coordinate identifies more than one helper")]
    DuplicateConstructionCoordinate,
    #[error("definition {0:?} has no callable protocol")]
    MissingDefinitionProtocol(DefId),
    #[error("construction site has no structural occurrence authority")]
    MissingConstructionOccurrence,
    #[error("source application domain does not match its logical parameter count")]
    InvalidSourceApplicationConvention,
    #[error("one protocol declaration was emitted more than once")]
    DuplicateProtocolDeclaration,
    #[error("a local protocol does not resolve its bound semantic identity")]
    LocalSemanticProtocolMismatch,
    #[error("capture contract contains a non-ByValue mode")]
    UnsupportedCaptureMode,
    #[error("CurrentClosure lacks a recursive construction origin")]
    MissingRecursiveCurrentOrigin,
    #[error("recursive-current origins do not share one semantic protocol")]
    IncompatibleRecursiveCurrentOrigins,
    #[error("recursive-current authority contains a duplicate construction origin")]
    DuplicateRecursiveCurrentOrigin,
    #[error("independent I1 reconstruction disagreed with stored authority")]
    ReconstructionMismatch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TraversalOrder {
    Forward,
    Reverse,
}
fn ordered<T>(mut values: Vec<T>, order: TraversalOrder) -> Vec<T> {
    if matches!(order, TraversalOrder::Reverse) {
        values.reverse();
    }
    values
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SemanticKey {
    Object(SemanticObjectId),
    Protocol(CallableEntrySignatureId),
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct SemanticIdentityTableV1 {
    objects: BTreeMap<SemanticObjectId, StableSemanticObjectIdentityV1>,
    protocols: BTreeMap<CallableEntrySignatureId, CallableSemanticProtocolIdentity>,
}

fn semantic_children(
    module: &MonoCatModule,
    key: SemanticKey,
) -> Result<Vec<SemanticKey>, I1Error> {
    match key {
        SemanticKey::Object(object) => match module.callable_signatures.objects.get(object) {
            Some(SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool) => {
                Ok(Vec::new())
            }
            Some(SemanticObject::Callable(protocol)) => Ok(vec![SemanticKey::Protocol(*protocol)]),
            Some(SemanticObject::Product(fields) | SemanticObject::Sum(fields)) => {
                Ok(fields.iter().copied().map(SemanticKey::Object).collect())
            }
            None => Err(I1Error::MissingSemanticObject(object)),
        },
        SemanticKey::Protocol(protocol) => {
            let semantic = module
                .callable_signatures
                .semantic(protocol)
                .map_err(|_| I1Error::MissingSemanticProtocol(protocol))?;
            if !matches!(
                module.callable_signatures.effects.get(semantic.effects),
                Some(EffectSignature::Pure)
            ) {
                return Err(I1Error::UnsupportedSemanticEffect);
            }
            Ok(vec![
                SemanticKey::Object(semantic.domain),
                SemanticKey::Object(semantic.codomain),
            ])
        }
    }
}

fn derive_semantic_identities(
    module: &MonoCatModule,
    session: &mut I1Session,
    order: TraversalOrder,
) -> Result<SemanticIdentityTableV1, I1Error> {
    let roots = ordered(
        module
            .callable_signatures
            .objects
            .keys()
            .map(SemanticKey::Object)
            .chain(
                module
                    .callable_signatures
                    .entries
                    .keys()
                    .map(SemanticKey::Protocol),
            )
            .collect(),
        order,
    );
    let mut objects: BTreeMap<SemanticObjectId, StableSemanticObjectIdentityV1> = BTreeMap::new();
    let mut protocols: BTreeMap<CallableEntrySignatureId, CallableSemanticProtocolIdentity> =
        BTreeMap::new();
    let mut complete = BTreeSet::new();
    for root in roots {
        if complete.contains(&root) {
            continue;
        }
        let mut active = BTreeSet::new();
        let mut stack = vec![(root, false)];
        while let Some((key, exiting)) = stack.pop() {
            session.observe_depth(stack.len().saturating_add(1))?;
            if complete.contains(&key) {
                continue;
            }
            if exiting {
                match key {
                    SemanticKey::Object(object) => {
                        let mut payload = Vec::new();
                        match module.callable_signatures.objects.get(object) {
                            Some(SemanticObject::Unit) => payload.push(0x01),
                            Some(SemanticObject::I64) => payload.push(0x02),
                            Some(SemanticObject::Bool) => payload.push(0x03),
                            Some(SemanticObject::Callable(protocol)) => {
                                payload.push(0x04);
                                write_bytes(
                                    &mut payload,
                                    protocols
                                        .get(protocol)
                                        .ok_or(I1Error::MissingSemanticProtocol(*protocol))?
                                        .canonical_bytes(),
                                )?;
                            }
                            Some(SemanticObject::Product(fields) | SemanticObject::Sum(fields)) => {
                                payload.push(
                                    if matches!(
                                        module.callable_signatures.objects.get(object),
                                        Some(SemanticObject::Product(_))
                                    ) {
                                        0x05
                                    } else {
                                        0x06
                                    },
                                );
                                write_len(&mut payload, fields.len())?;
                                for field in fields {
                                    write_bytes(
                                        &mut payload,
                                        objects
                                            .get(field)
                                            .ok_or(I1Error::MissingSemanticObject(*field))?
                                            .canonical_bytes(),
                                    )?;
                                }
                            }
                            None => return Err(I1Error::MissingSemanticObject(object)),
                        }
                        objects.insert(
                            object,
                            StableSemanticObjectIdentityV1::mint(session, payload)?,
                        );
                    }
                    SemanticKey::Protocol(protocol) => {
                        let semantic = module
                            .callable_signatures
                            .semantic(protocol)
                            .map_err(|_| I1Error::MissingSemanticProtocol(protocol))?;
                        let mut payload = vec![0x01];
                        write_bytes(
                            &mut payload,
                            objects
                                .get(&semantic.domain)
                                .ok_or(I1Error::MissingSemanticObject(semantic.domain))?
                                .canonical_bytes(),
                        )?;
                        write_bytes(
                            &mut payload,
                            objects
                                .get(&semantic.codomain)
                                .ok_or(I1Error::MissingSemanticObject(semantic.codomain))?
                                .canonical_bytes(),
                        )?;
                        protocols.insert(
                            protocol,
                            CallableSemanticProtocolIdentity::mint(session, payload)?,
                        );
                    }
                }
                active.remove(&key);
                complete.insert(key);
                continue;
            }
            if !active.insert(key) {
                return Err(I1Error::RecursiveSemanticObject);
            }
            stack.push((key, true));
            let mut children = semantic_children(module, key)?;
            if matches!(order, TraversalOrder::Forward) {
                children.reverse();
            }
            for child in children {
                if active.contains(&child) {
                    return Err(I1Error::RecursiveSemanticObject);
                }
                if !complete.contains(&child) {
                    stack.push((child, false));
                }
            }
        }
    }
    Ok(SemanticIdentityTableV1 { objects, protocols })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SourceOwnerAuthoritySetV1 {
    by_definition: BTreeMap<DefId, SourceOwnerAuthorityV1>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum SourceOwnerAuthorityV1 {
    Fixture(StableBoundDeclarationAuthorityV1),
    Production {
        bound: Box<[u8]>,
        executable: Box<[u8]>,
    },
}
impl SourceOwnerAuthorityV1 {
    fn bound_bytes(&self) -> &[u8] {
        match self {
            Self::Fixture(identity) => identity.canonical_bytes(),
            Self::Production { bound, .. } => bound,
        }
    }

    fn executable_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Fixture(_) => None,
            Self::Production { executable, .. } => Some(executable),
        }
    }
}
impl SourceOwnerAuthoritySetV1 {
    #[cfg(test)]
    fn fixture(module: &MonoCatModule, ordinals: &BTreeMap<DefId, u32>) -> Result<Self, I1Error> {
        let mut session = I1Session::new(I1Limits::default());
        let mut by_definition = BTreeMap::new();
        for (definition, ordinal) in ordinals {
            let data = module
                .definitions
                .get(*definition)
                .ok_or(I1Error::MissingSourceOwnerAuthority(*definition))?;
            let mut payload = b"FIXTURE_ONLY_SEALED_BOUND_DECLARATION\0".to_vec();
            payload.extend_from_slice(&ordinal.to_le_bytes());
            payload.push(definition_kind_tag(data.kind));
            payload.extend_from_slice(&data.user_parameter_count.to_le_bytes());
            by_definition.insert(
                *definition,
                SourceOwnerAuthorityV1::Fixture(StableBoundDeclarationAuthorityV1::mint(
                    &mut session,
                    payload,
                )?),
            );
        }
        Ok(Self { by_definition })
    }

    fn production(module: &MonoCatModule) -> Result<Self, I1Error> {
        crate::pcg::source_identity::independently_validate_module_source_authority(module)
            .map_err(|_| I1Error::InvalidProductionSourceAuthority)?;
        let mut by_definition = BTreeMap::new();
        for (definition, data) in module.definitions.iter() {
            if data.kind == DefinitionKind::Closure {
                continue;
            }
            let origin = module
                .source_definition_origins
                .get(definition)
                .and_then(Option::as_ref)
                .ok_or(I1Error::MissingSourceOwnerAuthority(definition))?;
            by_definition.insert(
                definition,
                SourceOwnerAuthorityV1::Production {
                    bound: origin.bound().authority().canonical_bytes().into(),
                    executable: origin.executable().canonical_bytes().into(),
                },
            );
        }
        Ok(Self { by_definition })
    }
}
fn definition_kind_tag(kind: DefinitionKind) -> u8 {
    match kind {
        DefinitionKind::Function => 1,
        DefinitionKind::Closure => 2,
        DefinitionKind::GlobalInitializer => 3,
    }
}
fn construction_kind_tag(kind: CallableConstructionKind) -> u8 {
    match kind {
        CallableConstructionKind::Curry => 1,
        CallableConstructionKind::Uncurry => 2,
        CallableConstructionKind::Fix => 3,
        CallableConstructionKind::CurrentClosure => 4,
        CallableConstructionKind::StaticDefinitionReference => 5,
    }
}
fn construction_occurrences(
    topology: &CallableTopology,
    construction: &CallableConstruction,
) -> Result<Vec<Box<[u16]>>, I1Error> {
    topology
        .structural_occurrences()
        .at(construction.owner_definition, construction.value_node)
        .map(|paths| paths.to_vec())
        .filter(|paths| !paths.is_empty())
        .ok_or(I1Error::MissingConstructionOccurrence)
}

fn derive_owner_identities(
    module: &MonoCatModule,
    topology: &CallableTopology,
    sources: &SourceOwnerAuthoritySetV1,
    session: &mut I1Session,
    order: TraversalOrder,
) -> Result<BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>, I1Error> {
    let mut owners = BTreeMap::new();
    for definition in ordered(module.definitions.keys().collect(), order) {
        let data = &module.definitions[definition];
        if data.kind == DefinitionKind::Closure {
            continue;
        }
        let source = sources
            .by_definition
            .get(&definition)
            .ok_or(I1Error::MissingSourceOwnerAuthority(definition))?;
        let mut payload = if source.executable_bytes().is_some() {
            vec![3, definition_kind_tag(data.kind)]
        } else {
            vec![1, definition_kind_tag(data.kind)]
        };
        payload.extend_from_slice(&data.user_parameter_count.to_le_bytes());
        if let Some(executable) = source.executable_bytes() {
            write_bytes(&mut payload, executable)?;
        }
        write_bytes(&mut payload, source.bound_bytes())?;
        owners.insert(
            definition,
            StableCallableOwnerDefinitionIdentityV5::mint(session, payload)?,
        );
    }
    let mut origins = BTreeMap::<DefId, Vec<(DefId, Box<[u16]>, CallableConstructionKind)>>::new();
    let mut coordinates = BTreeMap::<(DefId, Box<[u16]>, u8), DefId>::new();
    for construction in ordered(topology.constructions().values().cloned().collect(), order) {
        if matches!(
            construction.kind,
            CallableConstructionKind::CurrentClosure
                | CallableConstructionKind::StaticDefinitionReference
        ) {
            continue;
        }
        for path in construction_occurrences(topology, &construction)? {
            let coordinate = (
                construction.owner_definition,
                path.clone(),
                construction_kind_tag(construction.kind),
            );
            if let Some(previous) = coordinates.insert(coordinate, construction.helper_definition) {
                if previous != construction.helper_definition {
                    return Err(I1Error::DuplicateConstructionCoordinate);
                }
            }
            origins
                .entry(construction.helper_definition)
                .or_default()
                .push((construction.owner_definition, path, construction.kind));
        }
    }
    let mut unresolved = module
        .definitions
        .iter()
        .filter_map(|(definition, data)| {
            (data.kind == DefinitionKind::Closure).then_some(definition)
        })
        .collect::<BTreeSet<_>>();
    while !unresolved.is_empty() {
        let mut resolved = Vec::new();
        for definition in ordered(unresolved.iter().copied().collect(), order) {
            let Some(definition_origins) = origins.get(&definition) else {
                continue;
            };
            if definition_origins
                .iter()
                .any(|(owner, _, _)| !owners.contains_key(owner))
            {
                continue;
            }
            let data = &module.definitions[definition];
            let mut records = Vec::new();
            for (owner, path, kind) in definition_origins {
                let mut record = Vec::new();
                write_bytes(&mut record, owners[owner].canonical_bytes())?;
                write_path(&mut record, path)?;
                record.push(construction_kind_tag(*kind));
                record.extend_from_slice(b"COMPILER_GENERATED_OWNER_V1");
                records.push(record);
            }
            records.sort();
            records.dedup();
            let mut payload = vec![2, definition_kind_tag(data.kind)];
            payload.extend_from_slice(&data.user_parameter_count.to_le_bytes());
            write_len(&mut payload, records.len())?;
            for record in records {
                write_bytes(&mut payload, &record)?;
            }
            owners.insert(
                definition,
                StableCallableOwnerDefinitionIdentityV5::mint(session, payload)?,
            );
            resolved.push(definition);
        }
        if resolved.is_empty() {
            let missing = *unresolved
                .iter()
                .next()
                .ok_or(I1Error::GeneratedOwnerCycle)?;
            return if origins.contains_key(&missing) {
                Err(I1Error::GeneratedOwnerCycle)
            } else {
                Err(I1Error::MissingGeneratedOwnerOrigin(missing))
            };
        }
        for definition in resolved {
            unresolved.remove(&definition);
        }
    }
    let mut unique = BTreeSet::new();
    for owner in owners.values() {
        if !unique.insert(owner.canonical_bytes().to_vec()) {
            return Err(I1Error::DuplicateOwnerIdentity);
        }
    }
    Ok(owners)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GeneratedCallableRuleV1 {
    DirectDefinition,
    StaticDefinitionReference,
    CurryConstruction,
    UncurryConstruction,
    FixConstruction,
    CurrentClosureReference,
    TraversalProtocolProjection,
}
impl GeneratedCallableRuleV1 {
    fn tag(self) -> u8 {
        match self {
            Self::DirectDefinition => 1,
            Self::StaticDefinitionReference => 2,
            Self::CurryConstruction => 3,
            Self::UncurryConstruction => 4,
            Self::FixConstruction => 5,
            Self::CurrentClosureReference => 6,
            Self::TraversalProtocolProjection => 7,
        }
    }
}
fn rule_for_construction(kind: CallableConstructionKind) -> GeneratedCallableRuleV1 {
    match kind {
        CallableConstructionKind::Curry => GeneratedCallableRuleV1::CurryConstruction,
        CallableConstructionKind::Uncurry => GeneratedCallableRuleV1::UncurryConstruction,
        CallableConstructionKind::Fix => GeneratedCallableRuleV1::FixConstruction,
        CallableConstructionKind::CurrentClosure => {
            GeneratedCallableRuleV1::CurrentClosureReference
        }
        CallableConstructionKind::StaticDefinitionReference => {
            GeneratedCallableRuleV1::StaticDefinitionReference
        }
    }
}
fn producer_identity(
    session: &mut I1Session,
    rule: GeneratedCallableRuleV1,
) -> Result<StableCallableRequirementProducerIdentity, I1Error> {
    StableCallableRequirementProducerIdentity::mint(session, vec![1, rule.tag()])
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TopologyBoundCallableProtocolRefV5 {
    local: CallableEntrySignatureId,
    declaration: StableCallableProtocolDeclarationIdentity,
    semantic: CallableSemanticProtocolIdentity,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct ConstructionRelationV1 {
    construction: StableCallableConstructionIdentityV5,
    owner: DefId,
    helper: DefId,
    node: MonoCatId,
    path: Box<[u16]>,
    kind: CallableConstructionKind,
    protocol_ref: TopologyBoundCallableProtocolRefV5,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct ProtocolRelationsV1 {
    references: Box<[TopologyBoundCallableProtocolRefV5]>,
    constructions: Box<[ConstructionRelationV1]>,
}

fn derive_protocol_relations(
    module: &MonoCatModule,
    topology: &CallableTopology,
    semantics: &SemanticIdentityTableV1,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    session: &mut I1Session,
    order: TraversalOrder,
) -> Result<ProtocolRelationsV1, I1Error> {
    let mut references = Vec::new();
    let mut constructions = Vec::new();
    for definition in ordered(module.definitions.keys().collect(), order) {
        let local = module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|value| *value)
            .ok_or(I1Error::MissingDefinitionProtocol(definition))?;
        let semantic = semantics
            .protocols
            .get(&local)
            .ok_or(I1Error::MissingSemanticProtocol(local))?
            .clone();
        let producer = producer_identity(session, GeneratedCallableRuleV1::DirectDefinition)?;
        let mut payload = vec![1];
        write_bytes(&mut payload, owners[&definition].canonical_bytes())?;
        write_bytes(&mut payload, producer.canonical_bytes())?;
        let declaration = StableCallableProtocolDeclarationIdentity::mint(session, payload)?;
        session.charge(ResourceKind::ProtocolDeclaration, 1)?;
        session.charge(ResourceKind::ProtocolReference, 1)?;
        references.push(TopologyBoundCallableProtocolRefV5 {
            local,
            declaration,
            semantic,
        });
    }
    for construction in ordered(topology.constructions().values().cloned().collect(), order) {
        if construction.kind == CallableConstructionKind::CurrentClosure {
            continue;
        }
        let semantic = semantics
            .protocols
            .get(&construction.protocol)
            .ok_or(I1Error::MissingSemanticProtocol(construction.protocol))?
            .clone();
        for path in construction_occurrences(topology, &construction)? {
            let mut construction_payload = Vec::new();
            write_bytes(
                &mut construction_payload,
                owners[&construction.owner_definition].canonical_bytes(),
            )?;
            write_path(&mut construction_payload, &path)?;
            construction_payload.push(construction_kind_tag(construction.kind));
            write_bytes(
                &mut construction_payload,
                owners[&construction.helper_definition].canonical_bytes(),
            )?;
            let construction_identity =
                StableCallableConstructionIdentityV5::mint(session, construction_payload)?;
            let producer = producer_identity(session, rule_for_construction(construction.kind))?;
            let mut declaration_payload = vec![2];
            write_bytes(
                &mut declaration_payload,
                owners[&construction.owner_definition].canonical_bytes(),
            )?;
            write_bytes(
                &mut declaration_payload,
                construction_identity.canonical_bytes(),
            )?;
            write_bytes(&mut declaration_payload, producer.canonical_bytes())?;
            let declaration =
                StableCallableProtocolDeclarationIdentity::mint(session, declaration_payload)?;
            session.charge(ResourceKind::ProtocolDeclaration, 1)?;
            session.charge(ResourceKind::ProtocolReference, 1)?;
            let protocol_ref = TopologyBoundCallableProtocolRefV5 {
                local: construction.protocol,
                declaration,
                semantic: semantic.clone(),
            };
            references.push(protocol_ref.clone());
            constructions.push(ConstructionRelationV1 {
                construction: construction_identity,
                owner: construction.owner_definition,
                helper: construction.helper_definition,
                node: construction.value_node,
                path,
                kind: construction.kind,
                protocol_ref,
            });
        }
    }
    references.sort_by(|left, right| {
        left.declaration
            .canonical_bytes()
            .cmp(right.declaration.canonical_bytes())
    });
    let mut unique = BTreeSet::new();
    for reference in &references {
        if !unique.insert(reference.declaration.canonical_bytes().to_vec()) {
            return Err(I1Error::DuplicateProtocolDeclaration);
        }
        let actual = semantics
            .protocols
            .get(&reference.local)
            .ok_or(I1Error::MissingSemanticProtocol(reference.local))?;
        if actual.canonical_bytes() != reference.semantic.canonical_bytes() {
            return Err(I1Error::LocalSemanticProtocolMismatch);
        }
    }
    constructions.sort_by(|left, right| {
        left.construction
            .canonical_bytes()
            .cmp(right.construction.canonical_bytes())
    });
    Ok(ProtocolRelationsV1 {
        references: references.into_boxed_slice(),
        constructions: constructions.into_boxed_slice(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SemanticParameterUsageMode {
    Trivial,
    Consumed,
    Borrowed,
}
impl SemanticParameterUsageMode {
    fn tag(self) -> u8 {
        match self {
            Self::Trivial => 1,
            Self::Consumed => 2,
            Self::Borrowed => 3,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum SemanticResultUsageMode {
    Trivial,
    Produced,
    BorrowedFrom { logical_parameter: u32 },
}
impl SemanticResultUsageMode {
    fn encode(&self, bytes: &mut Vec<u8>) {
        match self {
            Self::Trivial => bytes.push(1),
            Self::Produced => bytes.push(2),
            Self::BorrowedFrom { logical_parameter } => {
                bytes.push(3);
                bytes.extend_from_slice(&logical_parameter.to_le_bytes());
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct LogicalParameterUsageV1 {
    ordinal: u32,
    semantic_object: StableSemanticObjectIdentityV1,
    mode: SemanticParameterUsageMode,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct SemanticParameterUsageProfileV1 {
    application_convention: StableSourceApplicationConventionIdentity,
    logical_parameters: Box<[LogicalParameterUsageV1]>,
    identity: StableSemanticParameterUsageProfileIdentityV1,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct DefinitionUsageV1 {
    definition: DefId,
    parameter_profile: SemanticParameterUsageProfileV1,
    result_mode: SemanticResultUsageMode,
    result_identity: StableSemanticResultUsageModeIdentityV1,
}

fn split_parameter_tuple(
    module: &MonoCatModule,
    mut object: SemanticObjectId,
    count: usize,
) -> Result<Vec<SemanticObjectId>, I1Error> {
    if count == 0 {
        return match module.callable_signatures.objects.get(object) {
            Some(SemanticObject::Unit) => Ok(Vec::new()),
            _ => Err(I1Error::InvalidSourceApplicationConvention),
        };
    }
    let mut reversed = Vec::with_capacity(count);
    let mut remaining = count;
    while remaining > 1 {
        let Some(SemanticObject::Product(fields)) = module.callable_signatures.objects.get(object)
        else {
            return Err(I1Error::InvalidSourceApplicationConvention);
        };
        if fields.len() != 2 {
            return Err(I1Error::InvalidSourceApplicationConvention);
        }
        object = fields[0];
        reversed.push(fields[1]);
        remaining -= 1;
    }
    reversed.push(object);
    reversed.reverse();
    Ok(reversed)
}
fn is_trivial_semantic_object(
    module: &MonoCatModule,
    root: SemanticObjectId,
) -> Result<bool, I1Error> {
    let mut pending = vec![root];
    let mut seen = BTreeSet::new();
    while let Some(object) = pending.pop() {
        if !seen.insert(object) {
            continue;
        }
        match module.callable_signatures.objects.get(object) {
            Some(SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool) => {}
            Some(SemanticObject::Product(fields) | SemanticObject::Sum(fields)) => {
                pending.extend(fields.iter().copied())
            }
            Some(SemanticObject::Callable(_)) => return Ok(false),
            None => return Err(I1Error::MissingSemanticObject(object)),
        }
    }
    Ok(true)
}
fn logical_parameters(
    module: &MonoCatModule,
    definition: DefId,
    protocol: &CallableEntrySignature,
) -> Result<Vec<SemanticObjectId>, I1Error> {
    let data = &module.definitions[definition];
    match data.kind {
        DefinitionKind::GlobalInitializer => split_parameter_tuple(module, protocol.domain, 0),
        DefinitionKind::Function => split_parameter_tuple(
            module,
            protocol.domain,
            usize::from(data.user_parameter_count),
        ),
        DefinitionKind::Closure => Ok(split_parameter_tuple(
            module,
            protocol.domain,
            usize::from(data.user_parameter_count) + 1,
        )?
        .into_iter()
        .skip(1)
        .collect()),
    }
}
fn derive_definition_usage(
    module: &MonoCatModule,
    semantics: &SemanticIdentityTableV1,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    session: &mut I1Session,
    order: TraversalOrder,
) -> Result<Box<[DefinitionUsageV1]>, I1Error> {
    let mut records = Vec::new();
    for definition in ordered(module.definitions.keys().collect(), order) {
        let data = &module.definitions[definition];
        let local = module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|entry| *entry)
            .ok_or(I1Error::MissingDefinitionProtocol(definition))?;
        let protocol = module
            .callable_signatures
            .semantic(local)
            .map_err(|_| I1Error::MissingSemanticProtocol(local))?;
        let parameters = logical_parameters(module, definition, protocol)?;
        let mut convention_payload = vec![definition_kind_tag(data.kind)];
        convention_payload.extend_from_slice(&data.user_parameter_count.to_le_bytes());
        write_bytes(
            &mut convention_payload,
            owners[&definition].canonical_bytes(),
        )?;
        write_bytes(
            &mut convention_payload,
            semantics.objects[&protocol.domain].canonical_bytes(),
        )?;
        write_len(&mut convention_payload, parameters.len())?;
        for parameter in &parameters {
            write_bytes(
                &mut convention_payload,
                semantics.objects[parameter].canonical_bytes(),
            )?;
        }
        let convention =
            StableSourceApplicationConventionIdentity::mint(session, convention_payload)?;
        let mut logical = Vec::new();
        for (ordinal, parameter) in parameters.iter().copied().enumerate() {
            session.charge(ResourceKind::ParameterEntry, 1)?;
            logical.push(LogicalParameterUsageV1 {
                ordinal: u32::try_from(ordinal).map_err(|_| I1Error::CanonicalLengthOverflow)?,
                semantic_object: semantics.objects[&parameter].clone(),
                mode: if is_trivial_semantic_object(module, parameter)? {
                    SemanticParameterUsageMode::Trivial
                } else {
                    SemanticParameterUsageMode::Consumed
                },
            });
        }
        let mut profile_payload = Vec::new();
        write_bytes(&mut profile_payload, convention.canonical_bytes())?;
        write_len(&mut profile_payload, logical.len())?;
        for parameter in &logical {
            profile_payload.extend_from_slice(&parameter.ordinal.to_le_bytes());
            write_bytes(
                &mut profile_payload,
                parameter.semantic_object.canonical_bytes(),
            )?;
            profile_payload.push(parameter.mode.tag());
            profile_payload.extend_from_slice(b"GENERATED_PARAMETER_MODE_V1");
        }
        let identity =
            StableSemanticParameterUsageProfileIdentityV1::mint(session, profile_payload)?;
        let parameter_profile = SemanticParameterUsageProfileV1 {
            application_convention: convention,
            logical_parameters: logical.into_boxed_slice(),
            identity,
        };
        let result_mode = if is_trivial_semantic_object(module, protocol.codomain)? {
            SemanticResultUsageMode::Trivial
        } else {
            SemanticResultUsageMode::Produced
        };
        let mut result_payload = Vec::new();
        result_mode.encode(&mut result_payload);
        write_bytes(
            &mut result_payload,
            semantics.objects[&protocol.codomain].canonical_bytes(),
        )?;
        result_payload.extend_from_slice(b"GENERATED_RESULT_MODE_V1");
        let result_identity =
            StableSemanticResultUsageModeIdentityV1::mint(session, result_payload)?;
        records.push(DefinitionUsageV1 {
            definition,
            parameter_profile,
            result_mode,
            result_identity,
        });
    }
    records.sort_by(|left, right| {
        owners[&left.definition]
            .canonical_bytes()
            .cmp(owners[&right.definition].canonical_bytes())
    });
    Ok(records.into_boxed_slice())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SemanticCaptureLifetimeV1 {
    NoCaptures,
    CapturedEnvironment,
    Static,
}
impl SemanticCaptureLifetimeV1 {
    fn tag(self) -> u8 {
        match self {
            Self::NoCaptures => 1,
            Self::CapturedEnvironment => 2,
            Self::Static => 3,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableConstructionCaptureContractV1 {
    construction: StableCallableConstructionIdentityV5,
    ordered_logical_capture_paths: Box<[LogicalCapturePath]>,
    ordered_capture_modes: Box<[CaptureModeRequirement]>,
    lifetime: SemanticCaptureLifetimeV1,
    producer: StableCallableRequirementProducerIdentity,
    identity: StableConstructionCaptureContractIdentityV1,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct RecursiveCurrentAuthorityV1 {
    helper: DefId,
    origins: Box<[StableCallableConstructionIdentityV5]>,
    semantic: CallableSemanticProtocolIdentity,
    identity: StableRecursiveCurrentRequirementIdentityV1,
}

fn derive_capture_and_recursive_authority(
    module: &MonoCatModule,
    relations: &ProtocolRelationsV1,
    session: &mut I1Session,
) -> Result<
    (
        Box<[CallableConstructionCaptureContractV1]>,
        Box<[RecursiveCurrentAuthorityV1]>,
    ),
    I1Error,
> {
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I1Error::MissingConstructionOccurrence)?;
    let mut contracts = Vec::new();
    let mut recursive_origins = BTreeMap::<
        DefId,
        Vec<(
            StableCallableConstructionIdentityV5,
            CallableSemanticProtocolIdentity,
        )>,
    >::new();
    for relation in &relations.constructions {
        let construction_id = topology
            .construction_at(relation.owner, relation.node)
            .ok_or(I1Error::MissingConstructionOccurrence)?;
        let construction = &topology.constructions()[construction_id];
        let recursive_curry = relation.kind == CallableConstructionKind::Curry
            && module
                .recursive_callable_sites
                .get(relation.node)
                .copied()
                .unwrap_or(false);
        let lifetime = match relation.kind {
            CallableConstructionKind::Fix => SemanticCaptureLifetimeV1::CapturedEnvironment,
            CallableConstructionKind::Curry if recursive_curry => {
                SemanticCaptureLifetimeV1::CapturedEnvironment
            }
            CallableConstructionKind::Curry if construction.ordered_logical_captures.is_empty() => {
                SemanticCaptureLifetimeV1::NoCaptures
            }
            CallableConstructionKind::Curry => SemanticCaptureLifetimeV1::CapturedEnvironment,
            CallableConstructionKind::Uncurry => SemanticCaptureLifetimeV1::NoCaptures,
            CallableConstructionKind::StaticDefinitionReference => {
                SemanticCaptureLifetimeV1::Static
            }
            CallableConstructionKind::CurrentClosure => continue,
        };
        if construction
            .ordered_logical_captures
            .iter()
            .any(|capture| capture.mode != CaptureModeRequirement::ByValue)
        {
            return Err(I1Error::UnsupportedCaptureMode);
        }
        let producer = producer_identity(session, rule_for_construction(relation.kind))?;
        let mut payload = Vec::new();
        write_bytes(&mut payload, relation.construction.canonical_bytes())?;
        payload.push(lifetime.tag());
        write_len(&mut payload, construction.ordered_logical_captures.len())?;
        for (ordinal, capture) in construction.ordered_logical_captures.iter().enumerate() {
            session.charge(ResourceKind::CaptureRecord, 1)?;
            payload.extend_from_slice(
                &u32::try_from(ordinal)
                    .map_err(|_| I1Error::CanonicalLengthOverflow)?
                    .to_le_bytes(),
            );
            match capture.source {
                CaptureSource::LocalLexicalBinder { lexical_ordinal } => {
                    payload.push(1);
                    payload.extend_from_slice(&lexical_ordinal.to_le_bytes());
                }
                CaptureSource::CurrentEnvironmentSlot { capture_ordinal } => {
                    payload.push(2);
                    payload.extend_from_slice(&capture_ordinal.to_le_bytes());
                }
            }
            write_path(&mut payload, &capture.projections)?;
            payload.push(1);
        }
        write_bytes(&mut payload, producer.canonical_bytes())?;
        let identity = StableConstructionCaptureContractIdentityV1::mint(session, payload)?;
        contracts.push(CallableConstructionCaptureContractV1 {
            construction: relation.construction.clone(),
            ordered_logical_capture_paths: construction.ordered_logical_captures.clone(),
            ordered_capture_modes: construction
                .ordered_logical_captures
                .iter()
                .map(|_| CaptureModeRequirement::ByValue)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            lifetime,
            producer,
            identity,
        });
        if relation.kind == CallableConstructionKind::Fix || recursive_curry {
            recursive_origins.entry(relation.helper).or_default().push((
                relation.construction.clone(),
                relation.protocol_ref.semantic.clone(),
            ));
        }
    }
    contracts.sort_by(|left, right| {
        left.construction
            .canonical_bytes()
            .cmp(right.construction.canonical_bytes())
    });
    let mut recursive = Vec::new();
    for (helper, mut origins) in recursive_origins {
        origins.sort_by(|left, right| left.0.canonical_bytes().cmp(right.0.canonical_bytes()));
        if origins
            .windows(2)
            .any(|pair| pair[0].0.canonical_bytes() == pair[1].0.canonical_bytes())
        {
            return Err(I1Error::DuplicateRecursiveCurrentOrigin);
        }
        let semantic = origins[0].1.clone();
        if origins
            .iter()
            .any(|(_, candidate)| candidate.canonical_bytes() != semantic.canonical_bytes())
        {
            return Err(I1Error::IncompatibleRecursiveCurrentOrigins);
        }
        let mut payload = b"RECURSIVE_CURRENT_LIFETIME_V1".to_vec();
        write_bytes(&mut payload, semantic.canonical_bytes())?;
        write_len(&mut payload, origins.len())?;
        for (origin, _) in &origins {
            write_bytes(&mut payload, origin.canonical_bytes())?;
        }
        let identity = StableRecursiveCurrentRequirementIdentityV1::mint(session, payload)?;
        recursive.push(RecursiveCurrentAuthorityV1 {
            helper,
            origins: origins
                .into_iter()
                .map(|(origin, _)| origin)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            semantic,
            identity,
        });
    }
    recursive.sort_by(|left, right| {
        left.identity
            .canonical_bytes()
            .cmp(right.identity.canonical_bytes())
    });
    let recursive_helpers = recursive
        .iter()
        .map(|authority| authority.helper)
        .collect::<BTreeSet<_>>();
    for construction in topology.constructions().values() {
        if construction.kind == CallableConstructionKind::CurrentClosure
            && !recursive_helpers.contains(&construction.helper_definition)
        {
            return Err(I1Error::MissingRecursiveCurrentOrigin);
        }
    }
    Ok((contracts.into_boxed_slice(), recursive.into_boxed_slice()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OrdinaryGeneratedCallableRuleV1 {
    invocation_multiple: bool,
    environment_borrowed: bool,
    may_escape: bool,
    guarantees_duplicable: bool,
    guarantees_discardable: bool,
}
impl OrdinaryGeneratedCallableRuleV1 {
    fn frozen() -> Self {
        Self {
            invocation_multiple: true,
            environment_borrowed: true,
            may_escape: true,
            guarantees_duplicable: false,
            guarantees_discardable: false,
        }
    }
    fn identity(
        self,
        session: &mut I1Session,
    ) -> Result<StableCallableRequirementProducerIdentity, I1Error> {
        producer_identity(session, GeneratedCallableRuleV1::DirectDefinition)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ShadowCallableUsageAuthorityV1 {
    semantic: SemanticIdentityTableV1,
    owners: BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    relations: ProtocolRelationsV1,
    definition_usage: Box<[DefinitionUsageV1]>,
    capture_contracts: Box<[CallableConstructionCaptureContractV1]>,
    recursive_current: Box<[RecursiveCurrentAuthorityV1]>,
    ordinary_rule: OrdinaryGeneratedCallableRuleV1,
    root: StableShadowAuthorityIdentityV1,
    readiness: I1Counters,
}

fn canonical_shadow_payload(
    semantic: &SemanticIdentityTableV1,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    relations: &ProtocolRelationsV1,
    definition_usage: &[DefinitionUsageV1],
    capture_contracts: &[CallableConstructionCaptureContractV1],
    recursive_current: &[RecursiveCurrentAuthorityV1],
) -> Result<Vec<u8>, I1Error> {
    fn sorted_bytes<'a>(items: impl Iterator<Item = &'a [u8]>) -> Vec<Vec<u8>> {
        let mut values = items.map(ToOwned::to_owned).collect::<Vec<_>>();
        values.sort();
        values
    }
    let sections = [
        sorted_bytes(
            semantic
                .objects
                .values()
                .map(StableSemanticObjectIdentityV1::canonical_bytes),
        ),
        sorted_bytes(
            semantic
                .protocols
                .values()
                .map(CallableSemanticProtocolIdentity::canonical_bytes),
        ),
        sorted_bytes(
            owners
                .values()
                .map(StableCallableOwnerDefinitionIdentityV5::canonical_bytes),
        ),
        sorted_bytes(
            relations
                .references
                .iter()
                .map(|reference| reference.declaration.canonical_bytes()),
        ),
        sorted_bytes(
            definition_usage
                .iter()
                .map(|usage| usage.parameter_profile.identity.canonical_bytes()),
        ),
        sorted_bytes(
            definition_usage
                .iter()
                .map(|usage| usage.result_identity.canonical_bytes()),
        ),
        sorted_bytes(
            capture_contracts
                .iter()
                .map(|contract| contract.identity.canonical_bytes()),
        ),
        sorted_bytes(
            recursive_current
                .iter()
                .map(|authority| authority.identity.canonical_bytes()),
        ),
    ];
    let mut payload = Vec::new();
    write_len(&mut payload, sections.len())?;
    for (ordinal, section) in sections.into_iter().enumerate() {
        payload.push(u8::try_from(ordinal).map_err(|_| I1Error::CanonicalLengthOverflow)?);
        write_len(&mut payload, section.len())?;
        for record in section {
            write_bytes(&mut payload, &record)?;
        }
    }
    Ok(payload)
}
fn derive_shadow_with_order(
    module: &MonoCatModule,
    sources: &SourceOwnerAuthoritySetV1,
    limits: I1Limits,
    order: TraversalOrder,
) -> Result<ShadowCallableUsageAuthorityV1, I1Error> {
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I1Error::MissingConstructionOccurrence)?;
    let mut session = I1Session::new(limits);
    let semantic = derive_semantic_identities(module, &mut session, order)?;
    let owners = derive_owner_identities(module, topology, sources, &mut session, order)?;
    let relations =
        derive_protocol_relations(module, topology, &semantic, &owners, &mut session, order)?;
    let definition_usage =
        derive_definition_usage(module, &semantic, &owners, &mut session, order)?;
    let (capture_contracts, recursive_current) =
        derive_capture_and_recursive_authority(module, &relations, &mut session)?;
    let ordinary_rule = OrdinaryGeneratedCallableRuleV1::frozen();
    let _ = ordinary_rule.identity(&mut session)?;
    let payload = canonical_shadow_payload(
        &semantic,
        &owners,
        &relations,
        &definition_usage,
        &capture_contracts,
        &recursive_current,
    )?;
    let root = StableShadowAuthorityIdentityV1::mint(&mut session, payload)?;
    let readiness = session.counters;
    Ok(ShadowCallableUsageAuthorityV1 {
        semantic,
        owners,
        relations,
        definition_usage,
        capture_contracts,
        recursive_current,
        ordinary_rule,
        root,
        readiness,
    })
}
fn derive_shadow(
    module: &MonoCatModule,
    sources: &SourceOwnerAuthoritySetV1,
) -> Result<ShadowCallableUsageAuthorityV1, I1Error> {
    derive_shadow_with_order(
        module,
        sources,
        I1Limits::default(),
        TraversalOrder::Forward,
    )
}
fn independently_reconstruct(
    module: &MonoCatModule,
    sources: &SourceOwnerAuthoritySetV1,
    stored: &ShadowCallableUsageAuthorityV1,
) -> Result<(), I1Error> {
    let reconstructed = derive_shadow_with_order(
        module,
        sources,
        I1Limits::default(),
        TraversalOrder::Reverse,
    )?;
    if stored.semantic != reconstructed.semantic
        || stored.owners != reconstructed.owners
        || stored.relations != reconstructed.relations
        || stored.definition_usage != reconstructed.definition_usage
        || stored.capture_contracts != reconstructed.capture_contracts
        || stored.recursive_current != reconstructed.recursive_current
        || stored.ordinary_rule != reconstructed.ordinary_rule
        || stored.root != reconstructed.root
    {
        return Err(I1Error::ReconstructionMismatch);
    }
    let stored_payload = canonical_shadow_payload(
        &stored.semantic,
        &stored.owners,
        &stored.relations,
        &stored.definition_usage,
        &stored.capture_contracts,
        &stored.recursive_current,
    )?;
    let reconstructed_payload = canonical_shadow_payload(
        &reconstructed.semantic,
        &reconstructed.owners,
        &reconstructed.relations,
        &reconstructed.definition_usage,
        &reconstructed.capture_contracts,
        &reconstructed.recursive_current,
    )?;
    if stored_payload != reconstructed_payload
        || stored.root.canonical_bytes() != reconstructed.root.canonical_bytes()
    {
        return Err(I1Error::ReconstructionMismatch);
    }
    stored.root.validate()
}

#[cfg(test)]
pub(super) fn validate_materialized_shadow_non_authority(
    program: &CallableMaterializedMonoCatProgram,
) -> Result<(), String> {
    let module = program.module();
    let topology = program.callable_topology();
    let before_bytes = topology.canonical_bytes().to_vec();
    let before_fingerprint = topology.fingerprint();
    let sources = if module.has_source_declaration_authority() {
        SourceOwnerAuthoritySetV1::production(module).map_err(|error| error.to_string())?
    } else {
        let mut ordinals = BTreeMap::new();
        for (ordinal, (definition, _)) in module
            .definitions
            .iter()
            .filter(|(_, data)| data.kind != DefinitionKind::Closure)
            .enumerate()
        {
            ordinals.insert(
                definition,
                u32::try_from(ordinal + 1).map_err(|_| "fixture source ordinal overflow")?,
            );
        }
        SourceOwnerAuthoritySetV1::fixture(module, &ordinals).map_err(|error| error.to_string())?
    };
    let shadow = derive_shadow(module, &sources).map_err(|error| error.to_string())?;
    independently_reconstruct(module, &sources, &shadow).map_err(|error| error.to_string())?;
    let origin_replay = i2b_candidate_origin::derive_origin_replay(module, &shadow)
        .map_err(|error| format!("{error:?}"))?;
    i2b_candidate_origin::independently_reconstruct_origin_replay(module, &shadow, &origin_replay)
        .map_err(|error| format!("{error:?}"))?;
    let ordinary_replay = i2b_candidate_origin::derive_ordinary_origin_replay(module, &shadow)
        .map_err(|error| format!("{error:?}"))?;
    i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
        module,
        &shadow,
        &ordinary_replay,
    )
    .map_err(|error| format!("{error:?}"))?;
    let subject_requirements = i2b_subject_requirement::derive_subject_requirements(
        module,
        &shadow,
        &origin_replay,
        &ordinary_replay,
    )
    .map_err(|error| format!("{error:?}"))?;
    i2b_subject_requirement::independently_reconstruct_subject_requirements(
        module,
        &shadow,
        &origin_replay,
        &ordinary_replay,
        &subject_requirements,
    )
    .map_err(|error| format!("{error:?}"))?;
    let candidate_protocol_meets = i2b_candidate_protocol_meet::derive_candidate_protocol_meets(
        module,
        &shadow,
        &origin_replay,
        &ordinary_replay,
        &subject_requirements,
    )
    .map_err(|error| format!("{error:?}"))?;
    i2b_candidate_protocol_meet::independently_reconstruct_candidate_protocol_meets(
        module,
        &shadow,
        &origin_replay,
        &ordinary_replay,
        &subject_requirements,
        &candidate_protocol_meets,
    )
    .map_err(|error| format!("{error:?}"))?;
    i2b_candidate_protocol_meet::validate_private_prospective_topology_non_authority(
        module,
        &shadow,
        &origin_replay,
        &ordinary_replay,
        &subject_requirements,
        &candidate_protocol_meets,
    )?;
    let after = program.callable_topology();
    if before_bytes != after.canonical_bytes() || before_fingerprint != after.fingerprint() {
        return Err("private V5 shadow derivation changed production V4 authority".into());
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn production_i2pa_roundtrip_for_test(
    source: SemanticallyTypedMonoCatProgram,
) -> Result<SemanticallyTypedMonoCatProgram, String> {
    i2b_candidate_protocol_meet::production_i2pa_roundtrip_for_test(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{OwnershipConvention, SemanticMorphismSignature};
    use crate::pcg::ids::BoundId;
    use crate::pcg::module::MonoCatDefinition;
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    fn add_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        user_parameter_count: u16,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.into(),
            kind,
            user_parameter_count,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        })
    }
    fn publish_v4(module: &mut MonoCatModule) {
        module.callable_topology = Some(build_topology(module).unwrap());
    }
    pub(super) fn sources(
        module: &MonoCatModule,
        pairs: &[(DefId, u32)],
    ) -> SourceOwnerAuthoritySetV1 {
        SourceOwnerAuthoritySetV1::fixture(module, &pairs.iter().copied().collect()).unwrap()
    }

    fn shared_protocol_fixture(reverse: bool) -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let first_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let (first, second) = if reverse {
            let second = add_definition(
                &mut module,
                "second display",
                DefinitionKind::Function,
                1,
                second_root,
            );
            let first = add_definition(
                &mut module,
                "first display",
                DefinitionKind::Function,
                1,
                first_root,
            );
            (first, second)
        } else {
            let first = add_definition(
                &mut module,
                "first display",
                DefinitionKind::Function,
                1,
                first_root,
            );
            let second = add_definition(
                &mut module,
                "second display",
                DefinitionKind::Function,
                1,
                second_root,
            );
            (first, second)
        };
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [first, second] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        publish_v4(&mut module);
        (module, first, second)
    }

    pub(super) fn curry_fixture(recursive: bool, capture_count: usize) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let helper_root = if recursive {
            graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic)
        } else {
            graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic)
        };
        let binders = (0..capture_count)
            .map(BoundId::new)
            .collect::<smallvec::SmallVec<[BoundId; 4]>>();
        let site = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: binders.clone(),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(&mut module, "owner", DefinitionKind::Function, 1, site);
        let helper = add_definition(
            &mut module,
            "helper",
            DefinitionKind::Closure,
            1,
            helper_root,
        );
        assert_eq!(helper, DefId::new(1));
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: callable_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(callable_object);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.node_semantic_signatures[site] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        for (ordinal, binder) in binders.iter().copied().enumerate() {
            module.capture_source_authorities.insert(
                (site, binder),
                CaptureSourceAuthority::LocalLexicalBinder {
                    lexical_ordinal: u32::try_from(ordinal).unwrap(),
                },
            );
        }
        module.recursive_callable_sites[site] = recursive;
        publish_v4(&mut module);
        (module, owner)
    }

    fn multi_origin_recursive_fixture(
        perturb_allocation: bool,
    ) -> (MonoCatModule, DefId, DefId, CallableEntrySignatureId) {
        let helper_target = if perturb_allocation {
            DefId::new(1)
        } else {
            DefId::new(0)
        };
        let mut graph = MonoCatGraph::new();
        let (helper_root, fix_site, curry_site) = if perturb_allocation {
            let curry = graph.add_node(
                MonoCatNode::CatCurry {
                    func: helper_target,
                    captures: smallvec![],
                },
                SourceAnchor::Synthetic,
            );
            let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
            let fix = graph.add_node(
                MonoCatNode::CatFix {
                    func: helper_target,
                },
                SourceAnchor::Synthetic,
            );
            (current, fix, curry)
        } else {
            let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
            let fix = graph.add_node(
                MonoCatNode::CatFix {
                    func: helper_target,
                },
                SourceAnchor::Synthetic,
            );
            let curry = graph.add_node(
                MonoCatNode::CatCurry {
                    func: helper_target,
                    captures: smallvec![],
                },
                SourceAnchor::Synthetic,
            );
            (current, fix, curry)
        };
        let owner_root = graph.add_node(
            MonoCatNode::CatFanout {
                left: fix_site,
                right: curry_site,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let (owner, helper) = if perturb_allocation {
            let owner = add_definition(
                &mut module,
                "perturbed owner display",
                DefinitionKind::Function,
                1,
                owner_root,
            );
            let helper = add_definition(
                &mut module,
                "perturbed helper display",
                DefinitionKind::Closure,
                1,
                helper_root,
            );
            (owner, helper)
        } else {
            let helper = add_definition(
                &mut module,
                "helper display",
                DefinitionKind::Closure,
                1,
                helper_root,
            );
            let owner = add_definition(
                &mut module,
                "owner display",
                DefinitionKind::Function,
                1,
                owner_root,
            );
            (owner, helper)
        };
        assert_eq!(helper, helper_target);

        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let bool_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let alternate_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: bool_object,
            codomain: bool_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_codomain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                callable_object
            ]));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: owner_codomain,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(owner_codomain);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        for site in [fix_site, curry_site] {
            module.node_semantic_signatures[site] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: callable_object,
            });
        }
        module.recursive_callable_sites[curry_site] = true;
        publish_v4(&mut module);
        (module, owner, helper, alternate_protocol)
    }

    #[test]
    fn interned_local_protocol_keeps_distinct_declaration_relations() {
        let (module, first, second) = shared_protocol_fixture(false);
        let sources = sources(&module, &[(first, 10), (second, 20)]);
        let shadow = derive_shadow(&module, &sources).unwrap();
        let local = module.callable_signatures.by_definition[first].unwrap();
        let matching = shadow
            .relations
            .references
            .iter()
            .filter(|reference| reference.local == local)
            .collect::<Vec<_>>();
        assert_eq!(matching.len(), 2);
        assert_eq!(matching[0].semantic, matching[1].semantic);
        assert_ne!(matching[0].declaration, matching[1].declaration);
        independently_reconstruct(&module, &sources, &shadow).unwrap();
    }

    #[test]
    fn owner_and_declaration_authority_ignore_arena_display_and_provenance() {
        let (first_module, first_a, first_b) = shared_protocol_fixture(false);
        let (mut second_module, second_a, second_b) = shared_protocol_fixture(true);
        second_module.definitions[second_a].name = "renamed".into();
        second_module.definitions[second_a].provenance = SourceAnchor::Unknown;
        let first = derive_shadow(
            &first_module,
            &sources(&first_module, &[(first_a, 1), (first_b, 2)]),
        )
        .unwrap();
        let second = derive_shadow(
            &second_module,
            &sources(&second_module, &[(second_a, 1), (second_b, 2)]),
        )
        .unwrap();
        assert_eq!(first.root.canonical_bytes(), second.root.canonical_bytes());
    }

    #[test]
    fn semantic_protocol_excludes_legacy_ownership_and_declaration_selection() {
        let (first, first_a, first_b) = shared_protocol_fixture(false);
        let mut second = first.clone();
        let local = second.callable_signatures.by_definition[first_a].unwrap();
        let semantic = match second.callable_signatures.entries.get_mut(local).unwrap() {
            crate::pcg::callable_signature::CallableSignatureState::Declared { semantic }
            | crate::pcg::callable_signature::CallableSignatureState::Resolved {
                semantic, ..
            } => semantic,
            _ => unreachable!(),
        };
        semantic.parameter_ownership = OwnershipConvention::Consumed;
        semantic.result_ownership = OwnershipConvention::Produced;
        let source_authority = sources(&first, &[(first_a, 1), (first_b, 2)]);
        let first_shadow = derive_shadow(&first, &source_authority).unwrap();
        let second_shadow = derive_shadow(&second, &source_authority).unwrap();
        assert_eq!(
            first_shadow.semantic.protocols[&local],
            second_shadow.semantic.protocols[&local]
        );
        assert_ne!(
            first_shadow.relations.references[0].declaration,
            first_shadow.relations.references[1].declaration
        );
    }

    #[test]
    fn missing_source_authority_and_recursive_semantic_shapes_fail_closed() {
        let (module, first, _) = shared_protocol_fixture(false);
        assert_eq!(
            derive_shadow(
                &module,
                &SourceOwnerAuthoritySetV1 {
                    by_definition: BTreeMap::new()
                }
            ),
            Err(I1Error::MissingSourceOwnerAuthority(first))
        );

        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut cyclic = MonoCatModule::new(graph);
        let definition = add_definition(&mut cyclic, "cycle", DefinitionKind::Function, 1, root);
        let protocol = cyclic.callable_signatures.reserve_anonymous();
        let callable = cyclic
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let unit = cyclic
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        cyclic
            .callable_signatures
            .declare_reserved(
                protocol,
                CallableEntrySignature {
                    domain: callable,
                    codomain: unit,
                    parameter_ownership: OwnershipConvention::Consumed,
                    result_ownership: OwnershipConvention::Trivial,
                    effects: cyclic.callable_signatures.pure_effects,
                },
            )
            .unwrap();
        cyclic.callable_signatures.by_definition[definition] = Some(protocol);
        cyclic.callable_signatures.outputs_by_definition[definition] = Some(unit);
        publish_v4(&mut cyclic);
        assert_eq!(
            derive_shadow(&cyclic, &sources(&cyclic, &[(definition, 1)])),
            Err(I1Error::RecursiveSemanticObject)
        );
    }

    fn semantic_renumber_fixture(noise: bool) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "renumber", DefinitionKind::Function, 1, root);
        if noise {
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Bool);
        }
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        publish_v4(&mut module);
        (module, definition)
    }

    #[test]
    fn semantic_object_and_protocol_bytes_ignore_local_arena_renumbering() {
        let (first, first_definition) = semantic_renumber_fixture(false);
        let (second, second_definition) = semantic_renumber_fixture(true);
        let first_shadow =
            derive_shadow(&first, &sources(&first, &[(first_definition, 1)])).unwrap();
        let second_shadow =
            derive_shadow(&second, &sources(&second, &[(second_definition, 1)])).unwrap();
        let first_protocol = first.callable_signatures.by_definition[first_definition].unwrap();
        let second_protocol = second.callable_signatures.by_definition[second_definition].unwrap();
        let first_domain = first
            .callable_signatures
            .semantic(first_protocol)
            .unwrap()
            .domain;
        let second_domain = second
            .callable_signatures
            .semantic(second_protocol)
            .unwrap()
            .domain;
        assert_ne!(first_domain.as_u32(), second_domain.as_u32());
        assert_eq!(
            first_shadow.semantic.protocols[&first_protocol].canonical_bytes(),
            second_shadow.semantic.protocols[&second_protocol].canonical_bytes()
        );
    }

    #[test]
    fn generated_owner_chain_is_grounded_without_v4_protocol_authority() {
        let mut graph = MonoCatGraph::new();
        let leaf_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let inner_site = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(2),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let outer_site = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "owner",
            DefinitionKind::Function,
            1,
            outer_site,
        );
        let inner = add_definition(&mut module, "inner", DefinitionKind::Closure, 1, inner_site);
        let leaf = add_definition(&mut module, "leaf", DefinitionKind::Closure, 1, leaf_root);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let closure_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let leaf_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: closure_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let leaf_callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(leaf_protocol));
        let inner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: closure_domain,
            codomain: leaf_callable,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let inner_callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(inner_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: inner_callable,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for (definition, protocol, output) in [
            (owner, owner_protocol, inner_callable),
            (inner, inner_protocol, leaf_callable),
            (leaf, leaf_protocol, i64_object),
        ] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(output);
        }
        module.node_semantic_signatures[outer_site] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: inner_callable,
        });
        module.node_semantic_signatures[inner_site] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: leaf_callable,
        });
        publish_v4(&mut module);
        let shadow = derive_shadow(&module, &sources(&module, &[(owner, 1)])).unwrap();
        assert_eq!(shadow.owners.len(), 3);
        let leaf_owner = shadow.owners[&leaf].canonical_bytes();
        let v4_protocol = module
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_protocol_identity(leaf_protocol)
            .unwrap()
            .canonical_bytes();
        assert!(
            !leaf_owner
                .windows(v4_protocol.len())
                .any(|window| window == v4_protocol)
        );
    }

    #[test]
    fn ungrounded_generated_owner_cycle_rejects_without_recursion() {
        let mut graph = MonoCatGraph::new();
        let first_site = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let second_site = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(&mut module, "first", DefinitionKind::Closure, 0, first_site);
        let second = add_definition(
            &mut module,
            "second",
            DefinitionKind::Closure,
            0,
            second_site,
        );
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: unit,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        let mut requirements = SecondaryMap::new();
        requirements[protocol] = Some(CallableProtocolRequirement {
            invocation_multiplicity: InvocationMultiplicity::Multiple,
            environment_consumption: EnvironmentConsumption::Borrowed,
            capture_mode_requirements: Box::new([]),
            capture_lifetime_class: CaptureLifetimeClass::NoCaptures,
            escape_policy: CallableEscapePolicy::MayEscape,
            required_duplicable: false,
            required_discardable: false,
        });
        let mut constructions = PrimaryMap::new();
        constructions.push(CallableConstruction {
            owner_definition: first,
            value_node: first_site,
            helper_definition: second,
            protocol,
            kind: CallableConstructionKind::Curry,
            ordered_logical_captures: Box::new([]),
        });
        constructions.push(CallableConstruction {
            owner_definition: second,
            value_node: second_site,
            helper_definition: first,
            protocol,
            kind: CallableConstructionKind::Curry,
            ordered_logical_captures: Box::new([]),
        });
        let mut construction_by_site = BTreeMap::new();
        construction_by_site.insert((first, first_site), CallableConstructionId::new(0));
        construction_by_site.insert((second, second_site), CallableConstructionId::new(1));
        let occurrences = [
            (
                (first, first_site),
                vec![Box::<[u16]>::from([])].into_boxed_slice(),
            ),
            (
                (second, second_site),
                vec![Box::<[u16]>::from([])].into_boxed_slice(),
            ),
        ]
        .into_iter()
        .collect();
        let topology = CallableTopology::new(
            requirements,
            constructions,
            PrimaryMap::new(),
            PrimaryMap::new(),
            Box::new([]),
            Box::new([]),
            PrimaryMap::new(),
            SecondaryMap::new(),
            construction_by_site,
            BTreeMap::new(),
            BTreeMap::new(),
            StructuralOccurrenceIndex::new(occurrences),
            SecondaryMap::new(),
            SecondaryMap::new(),
            Box::new([]),
            CallableTopologyFingerprint([0; 4]),
        );
        let mut session = I1Session::new(I1Limits::default());
        assert_eq!(
            derive_owner_identities(
                &module,
                &topology,
                &SourceOwnerAuthoritySetV1 {
                    by_definition: BTreeMap::new()
                },
                &mut session,
                TraversalOrder::Forward
            ),
            Err(I1Error::GeneratedOwnerCycle)
        );
    }

    enum ParameterShape {
        Unit,
        I64,
        Product,
    }
    fn application_fixture(count: u16, shape: ParameterShape) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "application",
            DefinitionKind::Function,
            count,
            root,
        );
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let parameter = match shape {
            ParameterShape::Unit => unit,
            ParameterShape::I64 => i64_object,
            ParameterShape::Product => module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(smallvec![i64_object, i64_object])),
        };
        let domain = match count {
            0 => unit,
            1 => parameter,
            2 => module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(smallvec![parameter, parameter])),
            _ => unreachable!(),
        };
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[definition] = Some(protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(unit);
        publish_v4(&mut module);
        (module, definition)
    }

    #[test]
    fn application_convention_preserves_source_parameter_boundaries() {
        let cases = [
            (0, ParameterShape::Unit),
            (1, ParameterShape::Unit),
            (1, ParameterShape::Product),
            (2, ParameterShape::I64),
        ];
        let profiles = cases
            .into_iter()
            .map(|(count, shape)| {
                let (module, definition) = application_fixture(count, shape);
                let shadow = derive_shadow(&module, &sources(&module, &[(definition, 1)])).unwrap();
                shadow.definition_usage[0].parameter_profile.clone()
            })
            .collect::<Vec<_>>();
        assert_eq!(profiles[0].logical_parameters.len(), 0);
        assert_eq!(profiles[1].logical_parameters.len(), 1);
        assert_eq!(profiles[2].logical_parameters.len(), 1);
        assert_eq!(profiles[3].logical_parameters.len(), 2);
        assert_ne!(profiles[0].identity, profiles[1].identity);
        assert_ne!(profiles[2].identity, profiles[3].identity);
    }

    #[test]
    fn recursive_zero_capture_curry_has_exact_lifetime_authority() {
        let (recursive, recursive_owner) = curry_fixture(true, 0);
        let (ordinary, ordinary_owner) = curry_fixture(false, 0);
        let recursive_shadow =
            derive_shadow(&recursive, &sources(&recursive, &[(recursive_owner, 1)])).unwrap();
        let ordinary_shadow =
            derive_shadow(&ordinary, &sources(&ordinary, &[(ordinary_owner, 1)])).unwrap();
        assert_eq!(recursive_shadow.recursive_current.len(), 1);
        assert_eq!(ordinary_shadow.recursive_current.len(), 0);
        assert_eq!(
            recursive_shadow.capture_contracts[0].lifetime,
            SemanticCaptureLifetimeV1::CapturedEnvironment
        );
        assert_eq!(
            ordinary_shadow.capture_contracts[0].lifetime,
            SemanticCaptureLifetimeV1::NoCaptures
        );
        assert_ne!(
            recursive_shadow.capture_contracts[0].identity,
            ordinary_shadow.capture_contracts[0].identity
        );
    }

    #[test]
    fn recursive_current_retains_every_compatible_origin_and_rejects_ambiguity() {
        let (first, first_owner, first_helper, first_alternate) =
            multi_origin_recursive_fixture(false);
        let first_sources = sources(&first, &[(first_owner, 7)]);
        let first_shadow = derive_shadow(&first, &first_sources).unwrap();
        let first_authority = first_shadow
            .recursive_current
            .iter()
            .find(|authority| authority.helper == first_helper)
            .unwrap();
        assert_eq!(first_authority.origins.len(), 2);
        assert_ne!(first_authority.origins[0], first_authority.origins[1]);

        let reverse = derive_shadow_with_order(
            &first,
            &first_sources,
            I1Limits::default(),
            TraversalOrder::Reverse,
        )
        .unwrap();
        let reverse_authority = reverse
            .recursive_current
            .iter()
            .find(|authority| authority.helper == first_helper)
            .unwrap();
        assert_eq!(
            first_authority.identity.canonical_bytes(),
            reverse_authority.identity.canonical_bytes()
        );
        assert_eq!(first_authority.origins, reverse_authority.origins);

        let (perturbed, perturbed_owner, perturbed_helper, _) =
            multi_origin_recursive_fixture(true);
        let perturbed_shadow =
            derive_shadow(&perturbed, &sources(&perturbed, &[(perturbed_owner, 7)])).unwrap();
        let perturbed_authority = perturbed_shadow
            .recursive_current
            .iter()
            .find(|authority| authority.helper == perturbed_helper)
            .unwrap();
        assert_eq!(
            first_authority.identity.canonical_bytes(),
            perturbed_authority.identity.canonical_bytes()
        );
        assert_eq!(
            first_authority
                .origins
                .iter()
                .map(StableCallableConstructionIdentityV5::canonical_bytes)
                .collect::<Vec<_>>(),
            perturbed_authority
                .origins
                .iter()
                .map(StableCallableConstructionIdentityV5::canonical_bytes)
                .collect::<Vec<_>>()
        );

        for retained in 0..2 {
            let mut incomplete = first_shadow.clone();
            let authority = incomplete
                .recursive_current
                .iter_mut()
                .find(|authority| authority.helper == first_helper)
                .unwrap();
            authority.origins = vec![authority.origins[retained].clone()].into_boxed_slice();
            assert_eq!(
                independently_reconstruct(&first, &first_sources, &incomplete),
                Err(I1Error::ReconstructionMismatch)
            );
        }
        let mut duplicated_stored = first_shadow.clone();
        let authority = duplicated_stored
            .recursive_current
            .iter_mut()
            .find(|authority| authority.helper == first_helper)
            .unwrap();
        authority.origins = vec![
            authority.origins[0].clone(),
            authority.origins[1].clone(),
            authority.origins[0].clone(),
        ]
        .into_boxed_slice();
        assert_eq!(
            independently_reconstruct(&first, &first_sources, &duplicated_stored),
            Err(I1Error::ReconstructionMismatch)
        );

        let duplicate = first_shadow
            .relations
            .constructions
            .iter()
            .find(|relation| {
                relation.helper == first_helper && relation.kind == CallableConstructionKind::Fix
            })
            .unwrap()
            .clone();
        let mut duplicated_relations = first_shadow.relations.clone();
        let mut constructions = duplicated_relations.constructions.to_vec();
        constructions.push(duplicate);
        duplicated_relations.constructions = constructions.into_boxed_slice();
        assert_eq!(
            derive_capture_and_recursive_authority(
                &first,
                &duplicated_relations,
                &mut I1Session::new(I1Limits::default()),
            ),
            Err(I1Error::DuplicateRecursiveCurrentOrigin)
        );

        let mut incompatible = first_shadow.relations.clone();
        incompatible
            .constructions
            .iter_mut()
            .find(|relation| {
                relation.helper == first_helper && relation.kind == CallableConstructionKind::Curry
            })
            .unwrap()
            .protocol_ref
            .semantic = first_shadow.semantic.protocols[&first_alternate].clone();
        assert_eq!(
            derive_capture_and_recursive_authority(
                &first,
                &incompatible,
                &mut I1Session::new(I1Limits::default()),
            ),
            Err(I1Error::IncompatibleRecursiveCurrentOrigins)
        );
    }

    #[test]
    fn capture_contract_binds_construction_but_not_semantic_protocol() {
        let (module, owner) = curry_fixture(false, 2);
        let shadow = derive_shadow(&module, &sources(&module, &[(owner, 1)])).unwrap();
        let contract = &shadow.capture_contracts[0];
        assert_eq!(contract.ordered_logical_capture_paths.len(), 2);
        assert!(
            contract
                .ordered_capture_modes
                .iter()
                .all(|mode| *mode == CaptureModeRequirement::ByValue)
        );
        let semantic = &shadow.relations.constructions[0].protocol_ref.semantic;
        assert!(
            !semantic
                .canonical_bytes()
                .windows(18)
                .any(|window| window == b"CurryCaptureByVal")
        );
    }

    #[test]
    fn full_bytes_close_digest_collisions_and_tamper() {
        for domain in [
            StableSemanticObjectIdentityV1::DOMAIN,
            CallableSemanticProtocolIdentity::DOMAIN,
            StableCallableOwnerDefinitionIdentityV5::DOMAIN,
            StableCallableProtocolDeclarationIdentity::DOMAIN,
            StableCallableConstructionIdentityV5::DOMAIN,
            StableSourceApplicationConventionIdentity::DOMAIN,
            StableSemanticParameterUsageProfileIdentityV1::DOMAIN,
            StableCallableRequirementProducerIdentity::DOMAIN,
            StableConstructionCaptureContractIdentityV1::DOMAIN,
            StableRecursiveCurrentRequirementIdentityV1::DOMAIN,
            StableSemanticResultUsageModeIdentityV1::DOMAIN,
            StableShadowAuthorityIdentityV1::DOMAIN,
            StableCallableFlowOccurrenceIdentityV1::DOMAIN,
            StableCallableCandidateOriginIdentityV1::DOMAIN,
            StableCallableCandidateOriginSetIdentityV1::DOMAIN,
            StableOriginAwareInvocationIdentityV1::DOMAIN,
            StableCandidateOriginReplayIdentityV1::DOMAIN,
            StableOrdinaryOriginInvocationIdentityV1::DOMAIN,
            StableOrdinaryOriginReplayIdentityV1::DOMAIN,
            StableCallableRequirementSubjectIdentityV1::DOMAIN,
            StableCandidateSubjectRequirementIdentityV1::DOMAIN,
            StableTraversalProtocolProjectionIdentityV1::DOMAIN,
            StablePrivateSubjectRequirementDerivationIdentityV1::DOMAIN,
        ] {
            let mut session = I1Session::new(I1Limits::default());
            session.force_digest = Some(StableDigestV1([7; 4]));
            let _ = session.mint(domain, vec![1]).unwrap();
            assert_eq!(
                session.mint(domain, vec![2]),
                Err(I1Error::StableDigestCollision)
            );
        }
        let mut session = I1Session::new(I1Limits::default());
        let mut identity = StableSemanticObjectIdentityV1::mint(&mut session, vec![1]).unwrap();
        identity.0.corrupt_first_byte_for_test();
        assert_eq!(identity.validate(), Err(I1Error::CorruptStoredIdentity));
    }

    #[test]
    fn limits_accept_exact_reject_one_over_and_check_aggregate_overflow() {
        for kind in [
            ResourceKind::ProtocolDeclaration,
            ResourceKind::ProtocolReference,
            ResourceKind::ParameterEntry,
            ResourceKind::CaptureRecord,
            ResourceKind::CanonicalIdentity,
        ] {
            let mut limits = I1Limits::default();
            match kind {
                ResourceKind::ProtocolDeclaration => limits.protocol_declarations = 2,
                ResourceKind::ProtocolReference => limits.protocol_references = 2,
                ResourceKind::ParameterEntry => limits.parameter_entries = 2,
                ResourceKind::CaptureRecord => limits.capture_records = 2,
                ResourceKind::CanonicalIdentity => limits.canonical_identity_work = 2,
            }
            let mut session = I1Session::new(limits);
            session.charge(kind, 2).unwrap();
            assert!(matches!(
                session.charge(kind, 1),
                Err(I1Error::ResourceLimitExceeded { .. })
            ));
        }

        let canonical_size = StableSemanticObjectIdentityV1::DOMAIN.len() + 1;
        let mut exact_bytes = I1Limits::default();
        exact_bytes.canonical_bytes = canonical_size;
        StableSemanticObjectIdentityV1::mint(&mut I1Session::new(exact_bytes), vec![1]).unwrap();
        let mut one_under = exact_bytes;
        one_under.canonical_bytes -= 1;
        assert!(matches!(
            StableSemanticObjectIdentityV1::mint(&mut I1Session::new(one_under), vec![1]),
            Err(I1Error::ResourceLimitExceeded {
                resource: "canonical bytes",
                ..
            })
        ));

        let mut depth = I1Limits::default();
        depth.semantic_depth = 2;
        let mut depth_session = I1Session::new(depth);
        depth_session.observe_depth(2).unwrap();
        assert_eq!(
            depth_session.observe_depth(3),
            Err(I1Error::SemanticDepthExceeded(2))
        );

        let mut aggregate = I1Limits::default();
        aggregate.protocol_references = 3;
        aggregate.aggregate_work = 2;
        let mut aggregate_session = I1Session::new(aggregate);
        aggregate_session
            .charge(ResourceKind::ProtocolReference, 2)
            .unwrap();
        assert_eq!(
            aggregate_session.charge(ResourceKind::ProtocolReference, 1),
            Err(I1Error::ResourceLimitExceeded {
                resource: "aggregate handoff work",
                limit: 2,
            })
        );

        let mut category_overflow = I1Session::new(I1Limits::default());
        category_overflow.counters.protocol_references = usize::MAX;
        assert_eq!(
            category_overflow.charge(ResourceKind::ProtocolReference, 1),
            Err(I1Error::ResourceCounterOverflow("protocol references"))
        );
        let mut session = I1Session::new(I1Limits::default());
        session.counters.aggregate_work = usize::MAX;
        assert_eq!(
            session.charge(ResourceKind::ProtocolReference, 1),
            Err(I1Error::ResourceCounterOverflow("aggregate handoff work"))
        );
    }

    #[test]
    fn bounded_stack_success_and_late_reconstruction_failure() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, first, second) = shared_protocol_fixture(false);
                let sources = sources(&module, &[(first, 1), (second, 2)]);
                let mut shadow = derive_shadow(&module, &sources).unwrap();
                independently_reconstruct(&module, &sources, &shadow).unwrap();
                shadow.root.0.corrupt_first_byte_for_test();
                assert_eq!(
                    independently_reconstruct(&module, &sources, &shadow),
                    Err(I1Error::ReconstructionMismatch)
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn shadow_derivation_preserves_v4_and_has_no_pipeline_or_effectaudit_caller() {
        let (module, first, second) = shared_protocol_fixture(false);
        let sources = sources(&module, &[(first, 1), (second, 2)]);
        let before = module.callable_topology.as_ref().unwrap();
        let bytes = before.canonical_bytes().to_vec();
        let fingerprint = before.fingerprint();
        let definitions = [first, second]
            .into_iter()
            .map(|definition| {
                before
                    .canonical_definition_identity(definition)
                    .unwrap()
                    .canonical_bytes()
                    .to_vec()
            })
            .collect::<Vec<_>>();
        let protocols = before
            .canonical_protocol_identities()
            .map(|(_, identity)| identity.canonical_bytes().to_vec())
            .collect::<Vec<_>>();
        let shadow = derive_shadow(&module, &sources).unwrap();
        independently_reconstruct(&module, &sources, &shadow).unwrap();
        let after = module.callable_topology.as_ref().unwrap();
        assert_eq!(bytes, after.canonical_bytes());
        assert_eq!(fingerprint, after.fingerprint());
        assert_eq!(
            definitions,
            [first, second]
                .into_iter()
                .map(|definition| after
                    .canonical_definition_identity(definition)
                    .unwrap()
                    .canonical_bytes()
                    .to_vec())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            protocols,
            after
                .canonical_protocol_identities()
                .map(|(_, identity)| identity.canonical_bytes().to_vec())
                .collect::<Vec<_>>()
        );
        assert!(!include_str!("../pipeline.rs").contains("derive_shadow"));
        assert!(!include_str!("../effect_audit.rs").contains("derive_shadow"));
        let parent = include_str!("../callable_materialization.rs");
        assert!(parent.contains("mod usage_linearity_handoff_v5;"));
        assert!(!parent.contains("pub mod usage_linearity_handoff_v5;"));
    }

    pub(super) fn occurrence_origin_fixture(noise_nodes: usize) -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise_nodes {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let condition = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let curry_zero = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let curry_one = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let constructed_pair = graph.add_node(
            MonoCatNode::CatFanout {
                left: curry_zero,
                right: curry_one,
            },
            SourceAnchor::Synthetic,
        );
        let source_argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let constructed_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: constructed_pair,
                right: source_argument,
            },
            SourceAnchor::Synthetic,
        );
        let callable_pair = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let first_callable = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let callback_zero = graph.add_node(
            MonoCatNode::CatCompose {
                outer: first_callable,
                inner: callable_pair,
            },
            SourceAnchor::Synthetic,
        );
        let callable_pair = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let second_callable = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let callback_one = graph.add_node(
            MonoCatNode::CatCompose {
                outer: second_callable,
                inner: callable_pair,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let input_zero = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback_zero,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let input_one = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback_one,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let joined_callback = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: callback_zero,
                else_branch: callback_one,
            },
            SourceAnchor::Synthetic,
        );
        let joined_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: joined_callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let occurrence_u = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: input_zero,
            },
            SourceAnchor::Synthetic,
        );
        let occurrence_v = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: input_one,
            },
            SourceAnchor::Synthetic,
        );
        let occurrence_w = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: joined_input,
            },
            SourceAnchor::Synthetic,
        );
        let right = graph.add_node(
            MonoCatNode::CatFanout {
                left: occurrence_v,
                right: occurrence_w,
            },
            SourceAnchor::Synthetic,
        );
        let traversal_consumers = graph.add_node(
            MonoCatNode::CatFanout {
                left: occurrence_u,
                right,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal_consumers,
                inner: constructed_input,
            },
            SourceAnchor::Synthetic,
        );

        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "origin.helper",
            DefinitionKind::Closure,
            1,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "origin.owner",
            DefinitionKind::Function,
            2,
            root,
        );
        assert_eq!(helper, DefId::new(0));

        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object, i64_object]));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: owner_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        for curry in [curry_zero, curry_one] {
            module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
                source: owner_domain,
                target: callable_object,
            });
        }
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, owner)
    }

    fn static_reference_origin_fixture() -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let static_reference = graph.add_node(
            MonoCatNode::CatConstant("origin.static.helper".into()),
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: static_reference,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: callback_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "origin.static.helper",
            DefinitionKind::Function,
            1,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "origin.static.owner",
            DefinitionKind::Function,
            1,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        module.static_definition_targets[static_reference] = Some(helper);
        module.node_semantic_signatures[static_reference] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, owner, helper)
    }

    fn recursive_current_origin_fixture() -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let callback_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: current,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let helper_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: callback_input,
            },
            SourceAnchor::Synthetic,
        );
        let fix = graph.add_node(
            MonoCatNode::CatFix {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "origin.current.helper",
            DefinitionKind::Closure,
            1,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "origin.current.owner",
            DefinitionKind::Function,
            1,
            fix,
        );
        assert_eq!(helper, DefId::new(0));
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: callable_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(callable_object);
        module.node_semantic_signatures[current] = Some(SemanticMorphismSignature {
            source: helper_domain,
            target: callable_object,
        });
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: i64_object,
        });
        module.node_semantic_signatures[fix] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        module.recursive_callable_sites[fix] = true;
        publish_v4(&mut module);
        (module, owner, helper)
    }

    pub(super) fn open_origin_fixture() -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "origin.open.owner",
            DefinitionKind::Function,
            2,
            traversal,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: traversal_source,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, owner)
    }

    fn ordinary_indirect_origin_fixture(noise_nodes: usize) -> (MonoCatModule, DefId, DefId) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise_nodes {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure: curry,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "ordinary.helper",
            DefinitionKind::Closure,
            1,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "ordinary.owner",
            DefinitionKind::Function,
            1,
            eval,
        );
        assert_eq!(helper, DefId::new(0));
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        module.node_semantic_signatures[eval] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, owner, helper)
    }

    pub(super) fn ordinary_declaration_multiplicity_fixture(
        protocol_noise: usize,
    ) -> (MonoCatModule, DefId, [DefId; 2], CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let a_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let z_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry_a = graph.add_node(
            MonoCatNode::CatConstant("a-ordinary-candidate".into()),
            SourceAnchor::Synthetic,
        );
        let curry_z = graph.add_node(
            MonoCatNode::CatConstant("z-ordinary-candidate".into()),
            SourceAnchor::Synthetic,
        );
        let condition = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        // The test supplies source ordinals that deliberately reverse the V5
        // owner order relative to this V4 definition-identity order.
        let closure = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: curry_a,
                else_branch: curry_z,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let a = add_definition(
            &mut module,
            "a-ordinary-candidate",
            DefinitionKind::Function,
            1,
            a_root,
        );
        let z = add_definition(
            &mut module,
            "z-ordinary-candidate",
            DefinitionKind::Function,
            1,
            z_root,
        );
        let owner = add_definition(
            &mut module,
            "ordinary-declaration-owner",
            DefinitionKind::Function,
            1,
            eval,
        );
        assert_eq!([a, z], [DefId::new(0), DefId::new(1)]);

        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        for _ in 0..protocol_noise {
            module.callable_signatures.declare(CallableEntrySignature {
                domain: i64_object,
                codomain: i64_object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: module.callable_signatures.pure_effects,
            });
        }
        let shared_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(shared_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for helper in [a, z] {
            module.callable_signatures.by_definition[helper] = Some(shared_protocol);
            module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        }
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        for curry in [curry_a, curry_z] {
            module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: callable_object,
            });
        }
        module.static_definition_targets[curry_a] = Some(a);
        module.static_definition_targets[curry_z] = Some(z);
        module.node_semantic_signatures[closure] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        module.node_semantic_signatures[eval] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        publish_v4(&mut module);
        let mut v4_candidates = vec![a, z];
        v4_candidates.sort_by(|left, right| {
            module
                .callable_topology
                .as_ref()
                .unwrap()
                .canonical_definition_identity(*left)
                .unwrap()
                .canonical_bytes()
                .cmp(
                    module
                        .callable_topology
                        .as_ref()
                        .unwrap()
                        .canonical_definition_identity(*right)
                        .unwrap()
                        .canonical_bytes(),
                )
        });
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .set_first_indirect_candidates_for_test(v4_candidates.into_boxed_slice())
        );
        (module, owner, [a, z], shared_protocol)
    }

    pub(super) fn ordinary_shared_candidate_declaration_fixture(
        protocol_noise: usize,
    ) -> (MonoCatModule, DefId, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry_left = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let curry_right = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let condition = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let closure = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: curry_left,
                else_branch: curry_right,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "ordinary-shared.helper",
            DefinitionKind::Closure,
            1,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "ordinary-shared.owner",
            DefinitionKind::Function,
            1,
            eval,
        );
        assert_eq!(helper, DefId::new(0));

        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        for _ in 0..protocol_noise {
            module.callable_signatures.declare(CallableEntrySignature {
                domain: i64_object,
                codomain: i64_object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: module.callable_signatures.pure_effects,
            });
        }
        let shared_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(shared_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(shared_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        for curry in [curry_left, curry_right] {
            module.node_semantic_signatures[curry] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: callable_object,
            });
        }
        module.node_semantic_signatures[closure] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        module.node_semantic_signatures[eval] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        publish_v4(&mut module);
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .set_first_indirect_candidates_for_test(Box::new([helper]))
        );
        (module, owner, helper, shared_protocol)
    }

    fn shared_ordinary_indirect_origin_fixture() -> (MonoCatModule, DefId, DefId) {
        let (mut module, owner, helper) = ordinary_indirect_origin_fixture(0);
        let eval = module.definitions[owner].root;
        let condition = module
            .graph
            .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let root = module.graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: eval,
                else_branch: eval,
            },
            SourceAnchor::Synthetic,
        );
        module.definitions[owner].root = root;
        publish_v4(&mut module);
        (module, owner, helper)
    }

    pub(super) fn open_ordinary_indirect_origin_fixture() -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let closure = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "ordinary.open.owner",
            DefinitionKind::Function,
            2,
            eval,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let owner_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: owner_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        module.node_semantic_signatures[closure] = Some(SemanticMorphismSignature {
            source: owner_domain,
            target: callable_object,
        });
        module.node_semantic_signatures[eval] = Some(SemanticMorphismSignature {
            source: owner_domain,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, owner)
    }

    fn uncurry_subject_fixture() -> (MonoCatModule, DefId) {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let site = graph.add_node(
            MonoCatNode::CatUncurry {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "uncurry.helper",
            DefinitionKind::Function,
            1,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "uncurry.owner",
            DefinitionKind::Function,
            1,
            site,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: callable_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(callable_object);
        module.node_semantic_signatures[site] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        publish_v4(&mut module);
        (module, owner)
    }

    pub(super) fn opposite_candidate_order_fixture() -> (MonoCatModule, DefId, [DefId; 2]) {
        let mut graph = MonoCatGraph::new();
        let a_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let z_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let a_reference = graph.add_node(
            MonoCatNode::CatConstant("a-order-candidate".into()),
            SourceAnchor::Synthetic,
        );
        let z_reference = graph.add_node(
            MonoCatNode::CatConstant("z-order-candidate".into()),
            SourceAnchor::Synthetic,
        );
        let condition = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let callback = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: a_reference,
                else_branch: z_reference,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: callback_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let a = add_definition(
            &mut module,
            "a-order-candidate",
            DefinitionKind::Function,
            1,
            a_root,
        );
        let z = add_definition(
            &mut module,
            "z-order-candidate",
            DefinitionKind::Function,
            1,
            z_root,
        );
        let owner = add_definition(
            &mut module,
            "opposite-order-owner",
            DefinitionKind::Function,
            1,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [a, z] {
            module.callable_signatures.by_definition[definition] = Some(callback_protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        for reference in [a_reference, z_reference] {
            module.node_semantic_signatures[reference] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: callable_object,
            });
        }
        let traversal_source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![
                callable_object,
                i64_object,
            ]));
        module.node_semantic_signatures[traversal] = Some(SemanticMorphismSignature {
            source: traversal_source,
            target: i64_object,
        });
        module.static_definition_targets[a_reference] = Some(a);
        module.static_definition_targets[z_reference] = Some(z);
        publish_v4(&mut module);
        (module, owner, [a, z])
    }

    fn closed_origin_arm<'a>(
        replay: &'a i2b_candidate_origin::PrivateCandidateOriginReplayV1,
        path: &[u16],
    ) -> &'a i2b_candidate_origin::CandidateOriginArmV1 {
        let invocation = replay
            .invocations
            .iter()
            .find(|invocation| invocation.structural_occurrence.as_ref() == path)
            .unwrap_or_else(|| {
                panic!(
                    "controlled traversal occurrence {path:?}; available: {:?}",
                    replay
                        .invocations
                        .iter()
                        .map(|invocation| invocation.structural_occurrence.as_ref())
                        .collect::<Vec<_>>()
                )
            });
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &invocation.candidates
        else {
            panic!("controlled occurrence must remain closed");
        };
        assert_eq!(arms.len(), 1);
        &arms[0]
    }

    #[test]
    fn i2b_a_replay_retains_exact_occurrence_local_origins_and_erases_to_v4() {
        let (module, owner) = occurrence_origin_fixture(0);
        let sources = sources(&module, &[(owner, 1)]);
        let shadow = derive_shadow(&module, &sources).unwrap();
        let before_bytes = module
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_bytes()
            .to_vec();
        let replay = i2b_candidate_origin::derive_origin_replay(&module, &shadow).unwrap();
        i2b_candidate_origin::independently_reconstruct_origin_replay(&module, &shadow, &replay)
            .unwrap();
        assert_eq!(replay.invocations.len(), 3);

        let u = closed_origin_arm(&replay, &[0, 0, 0]);
        let v = closed_origin_arm(&replay, &[0, 1, 0, 0]);
        let w = closed_origin_arm(&replay, &[0, 1, 1, 0]);
        assert_eq!(u.definition, v.definition);
        assert_eq!(u.definition, w.definition);
        assert_eq!(u.origins.len(), 1);
        assert_eq!(v.origins.len(), 1);
        assert_eq!(w.origins.len(), 2);
        assert!(u.origins.iter().all(|origin| matches!(
            origin,
            i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
        )));
        assert!(v.origins.iter().all(|origin| matches!(
            origin,
            i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
        )));
        assert!(w.origins.iter().all(|origin| matches!(
            origin,
            i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
        )));

        let construction_u = u
            .origins
            .iter()
            .find(|origin| {
                matches!(
                    origin,
                    i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
                )
            })
            .expect("U must retain C0");
        let construction_v = v
            .origins
            .iter()
            .find(|origin| {
                matches!(
                    origin,
                    i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
                )
            })
            .expect("V must retain C1");
        assert_ne!(
            construction_u.identity().canonical_bytes(),
            construction_v.identity().canonical_bytes()
        );
        assert_eq!(
            w.origins
                .iter()
                .filter(|origin| {
                    matches!(
                        origin,
                        i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
                    )
                })
                .map(|origin| origin.identity().canonical_bytes())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([
                construction_u.identity().canonical_bytes(),
                construction_v.identity().canonical_bytes(),
            ])
        );

        let direct = i2b_candidate_origin::direct_origin_for_test(u.candidate.clone()).unwrap();
        assert!(matches!(
            &direct,
            i2b_candidate_origin::CallableCandidateOriginV1::DirectDefinition { .. }
        ));
        assert_ne!(
            direct.identity().canonical_bytes(),
            construction_u.identity().canonical_bytes()
        );
        let direct_only = BTreeSet::from([direct.clone()]);
        let mixed = BTreeSet::from([direct.clone(), construction_u.clone()]);
        assert_eq!(direct_only.len(), 1);
        assert_eq!(mixed.len(), 2);

        let mut synthetic_direct_at_u = replay.clone();
        let invocation = synthetic_direct_at_u
            .invocations
            .iter_mut()
            .find(|invocation| invocation.structural_occurrence.as_ref() == [0, 0, 0])
            .unwrap();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut invocation.candidates
        else {
            unreachable!()
        };
        let mut tampered = arms[0].origins.to_vec();
        tampered.push(direct);
        tampered.sort_by(|left, right| {
            left.identity()
                .canonical_bytes()
                .cmp(right.identity().canonical_bytes())
        });
        arms[0].origins = tampered.into_boxed_slice();
        assert_eq!(
            i2b_candidate_origin::compare_v4_projection_for_test(
                &module,
                &shadow,
                &synthetic_direct_at_u,
            ),
            Ok(())
        );
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_origin_replay(
                &module,
                &shadow,
                &synthetic_direct_at_u,
            ),
            Err(i2b_candidate_origin::I2bOriginError::ReconstructionMismatch)
        );

        let mut global_union_at_u = replay.clone();
        let w_origins = closed_origin_arm(&global_union_at_u, &[0, 1, 1, 0])
            .origins
            .clone();
        let invocation = global_union_at_u
            .invocations
            .iter_mut()
            .find(|invocation| invocation.structural_occurrence.as_ref() == [0, 0, 0])
            .unwrap();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut invocation.candidates
        else {
            unreachable!()
        };
        arms[0].origins = w_origins;
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_origin_replay(
                &module,
                &shadow,
                &global_union_at_u,
            ),
            Err(i2b_candidate_origin::I2bOriginError::ReconstructionMismatch)
        );

        let mut missing_at_w = replay.clone();
        let invocation = missing_at_w
            .invocations
            .iter_mut()
            .find(|invocation| invocation.structural_occurrence.as_ref() == [0, 1, 1, 0])
            .unwrap();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut invocation.candidates
        else {
            unreachable!()
        };
        arms[0].origins = vec![arms[0].origins[0].clone()].into_boxed_slice();
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_origin_replay(
                &module,
                &shadow,
                &missing_at_w,
            ),
            Err(i2b_candidate_origin::I2bOriginError::ReconstructionMismatch)
        );
        assert_eq!(
            before_bytes,
            module.callable_topology.as_ref().unwrap().canonical_bytes()
        );
    }

    #[test]
    fn i2b_a_origin_kind_matrix_is_exact_and_never_definition_inferred() {
        let (construction_module, construction_owner) = occurrence_origin_fixture(0);
        let construction_sources = sources(&construction_module, &[(construction_owner, 1)]);
        let construction_shadow =
            derive_shadow(&construction_module, &construction_sources).unwrap();
        let construction_replay =
            i2b_candidate_origin::derive_origin_replay(&construction_module, &construction_shadow)
                .unwrap();
        let construction_arm = closed_origin_arm(&construction_replay, &[0, 0, 0]);
        assert_eq!(construction_arm.origins.len(), 1);
        let construction_origin = construction_arm.origins[0].clone();
        assert!(matches!(
            &construction_origin,
            i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
        ));

        let direct_origin =
            i2b_candidate_origin::direct_origin_for_test(construction_arm.candidate.clone())
                .unwrap();
        let direct_only = BTreeSet::from([direct_origin.clone()]);
        let mixed = BTreeSet::from([direct_origin, construction_origin]);
        assert_eq!(direct_only.len(), 1);
        assert!(direct_only.iter().all(|origin| matches!(
            origin,
            i2b_candidate_origin::CallableCandidateOriginV1::DirectDefinition { .. }
        )));
        assert_eq!(mixed.len(), 2);
        assert_eq!(
            mixed
                .iter()
                .filter(|origin| matches!(
                    origin,
                    i2b_candidate_origin::CallableCandidateOriginV1::DirectDefinition { .. }
                ))
                .count(),
            1
        );
        assert_eq!(
            mixed
                .iter()
                .filter(|origin| matches!(
                    origin,
                    i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
                ))
                .count(),
            1
        );

        let (static_module, static_owner, static_helper) = static_reference_origin_fixture();
        let static_sources = sources(&static_module, &[(static_helper, 1), (static_owner, 2)]);
        let static_shadow = derive_shadow(&static_module, &static_sources).unwrap();
        let static_replay =
            i2b_candidate_origin::derive_origin_replay(&static_module, &static_shadow).unwrap();
        assert_eq!(static_replay.invocations.len(), 1);
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &static_replay.invocations[0].candidates
        else {
            panic!("static reference must remain closed")
        };
        assert_eq!(arms.len(), 1);
        assert_eq!(arms[0].origins.len(), 1);
        let static_relation = static_shadow
            .relations
            .constructions
            .iter()
            .find(|relation| relation.kind == CallableConstructionKind::StaticDefinitionReference)
            .unwrap();
        match &arms[0].origins[0] {
            i2b_candidate_origin::CallableCandidateOriginV1::Construction {
                construction, ..
            } => assert_eq!(
                construction.canonical_bytes(),
                static_relation.construction.canonical_bytes()
            ),
            i2b_candidate_origin::CallableCandidateOriginV1::DirectDefinition { .. } => {
                panic!("a static reference must not collapse into a direct definition")
            }
        }

        let (current_module, current_owner, current_helper) = recursive_current_origin_fixture();
        let current_sources = sources(&current_module, &[(current_owner, 1)]);
        let current_shadow = derive_shadow(&current_module, &current_sources).unwrap();
        let current_replay =
            i2b_candidate_origin::derive_origin_replay(&current_module, &current_shadow).unwrap();
        assert_eq!(current_replay.invocations.len(), 1);
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &current_replay.invocations[0].candidates
        else {
            panic!("recursive current must inherit a closed construction origin")
        };
        assert_eq!(arms.len(), 1);
        let inherited = current_shadow
            .recursive_current
            .iter()
            .find(|authority| authority.helper == current_helper)
            .unwrap();
        assert_eq!(arms[0].origins.len(), inherited.origins.len());
        assert_eq!(
            arms[0]
                .origins
                .iter()
                .map(|origin| match origin {
                    i2b_candidate_origin::CallableCandidateOriginV1::Construction {
                        construction,
                        ..
                    } => construction.canonical_bytes(),
                    i2b_candidate_origin::CallableCandidateOriginV1::DirectDefinition {
                        ..
                    } => {
                        panic!("CurrentClosure must not mint direct-definition authority")
                    }
                })
                .collect::<BTreeSet<_>>(),
            inherited
                .origins
                .iter()
                .map(StableCallableConstructionIdentityV5::canonical_bytes)
                .collect::<BTreeSet<_>>()
        );

        let (open_module, open_owner) = open_origin_fixture();
        let open_sources = sources(&open_module, &[(open_owner, 1)]);
        let open_shadow = derive_shadow(&open_module, &open_sources).unwrap();
        let open_replay =
            i2b_candidate_origin::derive_origin_replay(&open_module, &open_shadow).unwrap();
        assert_eq!(open_replay.invocations.len(), 1);
        assert!(matches!(
            &open_replay.invocations[0].candidates,
            i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open
        ));
    }

    #[test]
    fn i2b_a_replay_is_stable_under_monocat_allocation_perturbation() {
        let (plain, plain_owner) = occurrence_origin_fixture(0);
        let plain_sources = sources(&plain, &[(plain_owner, 1)]);
        let plain_shadow = derive_shadow(&plain, &plain_sources).unwrap();
        let plain_replay =
            i2b_candidate_origin::derive_origin_replay(&plain, &plain_shadow).unwrap();

        let (perturbed, perturbed_owner) = occurrence_origin_fixture(7);
        let perturbed_sources = sources(&perturbed, &[(perturbed_owner, 1)]);
        let perturbed_shadow = derive_shadow(&perturbed, &perturbed_sources).unwrap();
        let perturbed_replay =
            i2b_candidate_origin::derive_origin_replay(&perturbed, &perturbed_shadow).unwrap();
        assert_eq!(plain_replay.invocations, perturbed_replay.invocations);
        assert_eq!(
            plain_replay.root.canonical_bytes(),
            perturbed_replay.root.canonical_bytes()
        );
        assert_ne!(
            plain.definitions[plain_owner].root,
            perturbed.definitions[perturbed_owner].root
        );
    }

    #[test]
    fn i2b_a_v4_ordinals_are_projection_only_and_never_seed_v5_identity() {
        let (mut module, owner) = occurrence_origin_fixture(0);
        let source_authority = sources(&module, &[(owner, 1)]);
        let shadow = derive_shadow(&module, &source_authority).unwrap();
        let sealed_before =
            i2b_candidate_origin::derive_native_origin_replay_for_test(&module, &shadow).unwrap();
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .change_first_traversal_ordinal_for_test()
        );
        let sealed_after =
            i2b_candidate_origin::derive_native_origin_replay_for_test(&module, &shadow).unwrap();
        assert_eq!(sealed_before.invocations, sealed_after.invocations);
        assert_eq!(
            sealed_before.root.canonical_bytes(),
            sealed_after.root.canonical_bytes()
        );
        assert_eq!(
            i2b_candidate_origin::derive_origin_replay(&module, &shadow),
            Err(i2b_candidate_origin::I2bOriginError::V4ProjectionMismatch)
        );
    }

    #[test]
    fn i2b_a_v4_and_v5_candidate_orders_are_independently_canonical() {
        let (module, owner, [a, z]) = opposite_candidate_order_fixture();
        // Source declaration ordinals deliberately reverse the V5 owner order
        // relative to V4's canonical definition/name order.
        let source_authority = sources(&module, &[(a, 2), (z, 1), (owner, 3)]);
        let shadow = derive_shadow(&module, &source_authority).unwrap();
        let replay = i2b_candidate_origin::derive_origin_replay(&module, &shadow).unwrap();
        i2b_candidate_origin::independently_reconstruct_origin_replay(&module, &shadow, &replay)
            .unwrap();

        let [v4_invocation] = module
            .callable_topology
            .as_ref()
            .unwrap()
            .traversal_invocations()
        else {
            panic!("controlled fixture must contain one V4 traversal")
        };
        let CallableCandidateKnowledge::Closed {
            candidates: v4_arms,
        } = &v4_invocation.candidates
        else {
            panic!("controlled V4 traversal must remain closed")
        };
        let [v5_invocation] = replay.invocations.as_ref() else {
            panic!("controlled fixture must contain one V5 traversal")
        };
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms: v5_arms } =
            &v5_invocation.candidates
        else {
            panic!("controlled V5 traversal must remain closed")
        };
        assert_eq!(
            v4_arms
                .iter()
                .map(|arm| (arm.ordinal, arm.definition))
                .collect::<Vec<_>>(),
            vec![(0, a), (1, z)]
        );
        assert_eq!(
            v5_arms
                .iter()
                .map(|arm| (arm.ordinal, arm.definition))
                .collect::<Vec<_>>(),
            vec![(0, z), (1, a)]
        );
        assert_eq!(
            v4_arms
                .iter()
                .map(|arm| arm.definition)
                .collect::<BTreeSet<_>>(),
            v5_arms
                .iter()
                .map(|arm| arm.definition)
                .collect::<BTreeSet<_>>()
        );

        let native_before =
            i2b_candidate_origin::derive_native_origin_replay_for_test(&module, &shadow).unwrap();
        let mut reordered_v4 = module.clone();
        assert!(
            reordered_v4
                .callable_topology
                .as_mut()
                .unwrap()
                .reverse_first_closed_traversal_candidates_for_test()
        );
        let native_after =
            i2b_candidate_origin::derive_native_origin_replay_for_test(&reordered_v4, &shadow)
                .unwrap();
        assert_eq!(native_before.invocations, native_after.invocations);
        assert_eq!(
            native_before.root.canonical_bytes(),
            native_after.root.canonical_bytes()
        );
        assert_eq!(
            i2b_candidate_origin::derive_origin_replay(&reordered_v4, &shadow),
            Err(i2b_candidate_origin::I2bOriginError::V4ProjectionMismatch)
        );

        let mut wrong_v5_ordinal = replay.clone();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut wrong_v5_ordinal.invocations[0].candidates
        else {
            unreachable!()
        };
        arms[0].ordinal = arms[0].ordinal.saturating_add(1);
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_origin_replay(
                &module,
                &shadow,
                &wrong_v5_ordinal,
            ),
            Err(i2b_candidate_origin::I2bOriginError::ReconstructionMismatch)
        );

        let mut wrong_correspondence = replay.clone();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut wrong_correspondence.invocations[0].candidates
        else {
            unreachable!()
        };
        let first_definition = arms[0].definition;
        arms[0].definition = arms[1].definition;
        arms[1].definition = first_definition;
        assert_eq!(
            i2b_candidate_origin::compare_v4_projection_for_test(
                &module,
                &shadow,
                &wrong_correspondence,
            ),
            Err(i2b_candidate_origin::I2bOriginError::V4ProjectionMismatch)
        );
    }

    #[test]
    fn i2b_a_origin_replay_resource_limits_are_exact_and_fail_closed() {
        let (module, owner) = occurrence_origin_fixture(0);
        let source_authority = sources(&module, &[(owner, 1)]);
        let shadow = derive_shadow(&module, &source_authority).unwrap();
        let baseline = i2b_candidate_origin::derive_origin_replay(&module, &shadow).unwrap();
        i2b_candidate_origin::derive_origin_replay_with_limits_for_test(
            &module,
            &shadow,
            baseline.readiness,
            2,
        )
        .unwrap();

        for (resource, limits) in [
            (
                "origin-flow coordinates",
                i2b_candidate_origin::I2bOriginReadiness {
                    coordinates: baseline.readiness.coordinates - 1,
                    ..baseline.readiness
                },
            ),
            (
                "origin-flow work",
                i2b_candidate_origin::I2bOriginReadiness {
                    work: baseline.readiness.work - 1,
                    ..baseline.readiness
                },
            ),
            (
                "origin memberships",
                i2b_candidate_origin::I2bOriginReadiness {
                    memberships: baseline.readiness.memberships - 1,
                    ..baseline.readiness
                },
            ),
            (
                "origin structural-path ordinals",
                i2b_candidate_origin::I2bOriginReadiness {
                    path_ordinals: baseline.readiness.path_ordinals - 1,
                    ..baseline.readiness
                },
            ),
            (
                "origin canonical bytes",
                i2b_candidate_origin::I2bOriginReadiness {
                    canonical_bytes: baseline.readiness.canonical_bytes - 1,
                    ..baseline.readiness
                },
            ),
            (
                "aggregate origin-replay work",
                i2b_candidate_origin::I2bOriginReadiness {
                    aggregate: baseline.readiness.aggregate - 1,
                    ..baseline.readiness
                },
            ),
        ] {
            assert!(matches!(
                i2b_candidate_origin::derive_origin_replay_with_limits_for_test(
                    &module, &shadow, limits, 2,
                ),
                Err(i2b_candidate_origin::I2bOriginError::ResourceLimitExceeded {
                    resource: actual,
                    ..
                }) if actual == resource
            ));
        }
        assert!(matches!(
            i2b_candidate_origin::derive_origin_replay_with_limits_for_test(
                &module,
                &shadow,
                baseline.readiness,
                1,
            ),
            Err(
                i2b_candidate_origin::I2bOriginError::ResourceLimitExceeded {
                    resource: "origins per candidate",
                    limit: 1,
                }
            )
        ));
    }

    #[test]
    fn i2b_a_origin_replay_is_bounded_stack_and_private() {
        std::thread::Builder::new()
            .name("i2b-a-origin-replay".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, owner) = occurrence_origin_fixture(0);
                let source_authority = sources(&module, &[(owner, 1)]);
                let shadow = derive_shadow(&module, &source_authority).unwrap();
                let replay = i2b_candidate_origin::derive_origin_replay(&module, &shadow).unwrap();
                i2b_candidate_origin::independently_reconstruct_origin_replay(
                    &module, &shadow, &replay,
                )
                .unwrap();
            })
            .unwrap()
            .join()
            .unwrap();

        let production = include_str!("../callable_materialization.rs");
        assert!(!production.contains("CallableCandidateOriginV1"));
        assert!(!production.contains("OriginKnowledgeState"));
        assert!(!include_str!("../pipeline.rs").contains("derive_origin_replay"));
        assert!(!include_str!("../effect_audit.rs").contains("derive_origin_replay"));
    }

    pub(super) fn derive_i2b_b(
        module: &MonoCatModule,
        owner_ordinals: &[(DefId, u32)],
    ) -> (
        ShadowCallableUsageAuthorityV1,
        i2b_candidate_origin::PrivateCandidateOriginReplayV1,
        i2b_candidate_origin::PrivateOrdinaryOriginReplayV1,
        i2b_subject_requirement::PrivateSubjectRequirementDerivationV1,
    ) {
        let shadow = derive_shadow(module, &sources(module, owner_ordinals)).unwrap();
        let traversal = i2b_candidate_origin::derive_origin_replay(module, &shadow).unwrap();
        let ordinary =
            i2b_candidate_origin::derive_ordinary_origin_replay(module, &shadow).unwrap();
        let requirements = i2b_subject_requirement::derive_subject_requirements(
            module, &shadow, &traversal, &ordinary,
        )
        .unwrap();
        (shadow, traversal, ordinary, requirements)
    }

    #[test]
    fn i2b_b_ordinary_indirect_call_retains_exact_occurrence_origin() {
        let (module, owner, helper) = ordinary_indirect_origin_fixture(0);
        let (shadow, traversal, ordinary, requirements) = derive_i2b_b(&module, &[(owner, 1)]);
        assert!(traversal.invocations.is_empty());
        let [invocation] = ordinary.invocations.as_ref() else {
            panic!("expected one ordinary indirect invocation");
        };
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &invocation.candidates
        else {
            panic!("expected closed ordinary candidate knowledge");
        };
        let [arm] = arms.as_ref() else {
            panic!("expected one ordinary candidate");
        };
        assert_eq!(arm.definition, helper);
        assert_eq!(arm.origins.len(), 1);
        assert!(matches!(
            arm.origins[0],
            i2b_candidate_origin::CallableCandidateOriginV1::Construction { .. }
        ));
        assert_eq!(requirements.origin_bindings.len(), 1);
        assert!(requirements.projections.is_empty());
        assert!(requirements.requirements.iter().any(|requirement| {
            requirement.rule == GeneratedCallableRuleV1::CurryConstruction
                && requirement.capture_lifetime == CaptureLifetimeClass::NoCaptures
                && requirement.invocation == InvocationMultiplicity::Multiple
                && requirement.environment == EnvironmentConsumption::Borrowed
                && requirement.escape == CallableEscapePolicy::MayEscape
                && !requirement.capability.guarantees_duplicable
                && !requirement.capability.guarantees_discardable
                && requirement.disposition
                    == i2b_subject_requirement::PreUlRequirementDispositionV1::PreUlWellFormed
        }));
        i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
            &module, &shadow, &ordinary,
        )
        .unwrap();
        i2b_subject_requirement::independently_reconstruct_subject_requirements(
            &module,
            &shadow,
            &traversal,
            &ordinary,
            &requirements,
        )
        .unwrap();
    }

    #[test]
    fn i2b_b_shared_ordinary_call_is_occurrence_local() {
        let (module, owner, helper) = shared_ordinary_indirect_origin_fixture();
        let (_, _, ordinary, requirements) = derive_i2b_b(&module, &[(owner, 1)]);
        assert_eq!(ordinary.invocations.len(), 2);
        assert_ne!(
            ordinary.invocations[0].identity,
            ordinary.invocations[1].identity
        );
        assert_ne!(
            ordinary.invocations[0].structural_occurrence,
            ordinary.invocations[1].structural_occurrence
        );
        let occurrences = ordinary
            .invocations
            .iter()
            .flat_map(|invocation| match &invocation.candidates {
                i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } => arms
                    .iter()
                    .map(|arm| {
                        assert_eq!(arm.definition, helper);
                        assert_eq!(arm.origins.len(), 1);
                        arm.occurrence.clone()
                    })
                    .collect::<Vec<_>>(),
                i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open => Vec::new(),
            })
            .collect::<Vec<_>>();
        assert_eq!(occurrences.len(), 2);
        assert_ne!(occurrences[0], occurrences[1]);
        assert_eq!(requirements.origin_bindings.len(), 2);
    }

    #[test]
    fn i2b_b_open_ordinary_call_does_not_invent_provenance() {
        let (module, owner) = open_ordinary_indirect_origin_fixture();
        let (_, _, ordinary, requirements) = derive_i2b_b(&module, &[(owner, 1)]);
        let [invocation] = ordinary.invocations.as_ref() else {
            panic!("expected one open ordinary invocation");
        };
        assert!(matches!(
            invocation.candidates,
            i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open
        ));
        assert_eq!(
            invocation.protocol_use_declaration,
            i2b_candidate_origin::OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
        );
        assert!(invocation.candidate_origin_declarations.is_empty());
        assert!(requirements.origin_bindings.is_empty());
    }

    #[test]
    fn i2b_b_multiple_origins_remain_separate_subject_requirements() {
        let (module, owner) = occurrence_origin_fixture(0);
        let (_, traversal, ordinary, requirements) = derive_i2b_b(&module, &[(owner, 1)]);
        assert!(ordinary.invocations.is_empty());
        assert_eq!(traversal.invocations.len(), 3);
        assert_eq!(requirements.origin_bindings.len(), 4);
        assert_eq!(requirements.projections.len(), 4);
        let construction_requirements = requirements
            .requirements
            .iter()
            .filter(|value| value.rule == GeneratedCallableRuleV1::CurryConstruction)
            .collect::<Vec<_>>();
        assert_eq!(construction_requirements.len(), 2);
        assert_ne!(
            construction_requirements[0].subject.identity(),
            construction_requirements[1].subject.identity()
        );
        let two_origin_invocation = traversal
            .invocations
            .iter()
            .find(|invocation| match &invocation.candidates {
                i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } => {
                    arms.iter().any(|arm| arm.origins.len() == 2)
                }
                i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Open => false,
            })
            .unwrap();
        let invocation_key = {
            let mut bytes = vec![1];
            write_bytes(&mut bytes, two_origin_invocation.identity.canonical_bytes()).unwrap();
            bytes
        };
        let bound = requirements
            .origin_bindings
            .iter()
            .filter(|binding| binding.invocation.as_ref() == invocation_key.as_slice())
            .collect::<Vec<_>>();
        assert_eq!(bound.len(), 2);
        assert_ne!(bound[0].origin, bound[1].origin);
        assert_ne!(bound[0].requirement, bound[1].requirement);
    }

    #[test]
    fn i2b_b_ordinary_declaration_roles_and_v4_v5_orders_are_independent() {
        let (module, owner, _, local_protocol) = ordinary_shared_candidate_declaration_fixture(0);
        let source_authority = sources(&module, &[(owner, 1)]);
        let shadow = derive_shadow(&module, &source_authority).unwrap();
        let ordinary =
            i2b_candidate_origin::derive_ordinary_origin_replay(&module, &shadow).unwrap();
        let traversal = i2b_candidate_origin::derive_origin_replay(&module, &shadow).unwrap();
        let requirements = i2b_subject_requirement::derive_subject_requirements(
            &module, &shadow, &traversal, &ordinary,
        )
        .unwrap();

        let [invocation] = ordinary.invocations.as_ref() else {
            panic!("expected one ordinary invocation")
        };
        assert_eq!(
            invocation.protocol_use_declaration,
            i2b_candidate_origin::OrdinaryProtocolUseDeclarationV1::PendingClosedMeetDeclaration
        );
        assert_eq!(invocation.candidate_origin_declarations.len(), 2);
        assert_ne!(
            invocation.candidate_origin_declarations[0].canonical_bytes(),
            invocation.candidate_origin_declarations[1].canonical_bytes()
        );
        let mut ordinary_invocation_key = vec![2];
        write_bytes(
            &mut ordinary_invocation_key,
            invocation.identity.canonical_bytes(),
        )
        .unwrap();
        let bound_requirement_bytes = requirements
            .origin_bindings
            .iter()
            .filter(|binding| binding.invocation.as_ref() == ordinary_invocation_key.as_slice())
            .map(|binding| binding.requirement.canonical_bytes().to_vec())
            .collect::<BTreeSet<_>>();
        assert_eq!(bound_requirement_bytes.len(), 2);
        let candidate_requirements = requirements
            .requirements
            .iter()
            .filter(|requirement| {
                bound_requirement_bytes.contains(requirement.identity.canonical_bytes())
            })
            .collect::<Vec<_>>();
        assert_eq!(candidate_requirements.len(), 2);
        let mut requirement_declarations = candidate_requirements
            .iter()
            .map(|requirement| requirement.protocol_declaration.canonical_bytes().to_vec())
            .collect::<Vec<_>>();
        requirement_declarations.sort();
        assert_eq!(
            requirement_declarations,
            invocation
                .candidate_origin_declarations
                .iter()
                .map(|declaration| declaration.canonical_bytes().to_vec())
                .collect::<Vec<_>>()
        );
        let [left, right] = candidate_requirements.as_slice() else {
            panic!("expected two subject requirements")
        };
        assert_eq!(left.rule, right.rule);
        assert_eq!(left.producer, right.producer);
        assert_eq!(left.semantic_protocol, right.semantic_protocol);
        assert_eq!(left.invocation, right.invocation);
        assert_eq!(left.environment, right.environment);
        assert_eq!(left.capability, right.capability);
        assert_eq!(left.capture_lifetime, right.capture_lifetime);
        assert_eq!(left.escape, right.escape);
        assert_eq!(left.parameter_profile, right.parameter_profile);
        assert_eq!(left.result_mode, right.result_mode);
        assert_eq!(left.disposition, right.disposition);
        assert_ne!(left.subject.identity(), right.subject.identity());
        assert_ne!(left.protocol_declaration, right.protocol_declaration);
        assert_eq!(
            i2b_candidate_origin::unique_candidate_origin_declaration_for_semantic_for_test(
                invocation,
            ),
            Err(i2b_candidate_origin::I2bOriginError::AmbiguousOrdinaryProtocolDeclaration)
        );

        let (order_module, order_owner, [a, z], order_local_protocol) =
            ordinary_declaration_multiplicity_fixture(0);
        let order_shadow = derive_shadow(
            &order_module,
            &sources(&order_module, &[(a, 2), (z, 1), (order_owner, 3)]),
        )
        .unwrap();
        let order_ordinary =
            i2b_candidate_origin::derive_ordinary_origin_replay(&order_module, &order_shadow)
                .unwrap();
        let order_traversal =
            i2b_candidate_origin::derive_origin_replay(&order_module, &order_shadow).unwrap();
        let [order_invocation] = order_ordinary.invocations.as_ref() else {
            panic!("expected one ordered ordinary invocation")
        };
        let call = order_module
            .callable_topology
            .as_ref()
            .unwrap()
            .call_sites()
            .values()
            .find(|call| matches!(call.edge, CallableEdge::Indirect { .. }))
            .unwrap();
        let CallableEdge::Indirect {
            protocol,
            closed_candidates: Some(v4_candidates),
        } = &call.edge
        else {
            panic!("expected a closed ordinary V4 call")
        };
        assert_eq!(*protocol, order_local_protocol);
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &order_invocation.candidates
        else {
            panic!("expected closed V5 candidate knowledge")
        };
        let v4_order = v4_candidates.to_vec();
        let v5_order = arms.iter().map(|arm| arm.definition).collect::<Vec<_>>();
        assert_eq!(
            v4_order.iter().copied().collect::<BTreeSet<_>>(),
            [a, z].into()
        );
        assert_eq!(
            v5_order.iter().copied().collect::<BTreeSet<_>>(),
            [a, z].into()
        );
        assert_eq!(v4_order, v5_order.iter().rev().copied().collect::<Vec<_>>());

        let native_before = i2b_candidate_origin::derive_native_ordinary_origin_replay_for_test(
            &order_module,
            &order_shadow,
        )
        .unwrap();
        let native_requirements_before = i2b_subject_requirement::derive_subject_requirements(
            &order_module,
            &order_shadow,
            &order_traversal,
            &native_before,
        )
        .unwrap();
        let mut reordered_v4 = order_module.clone();
        assert!(
            reordered_v4
                .callable_topology
                .as_mut()
                .unwrap()
                .reverse_first_indirect_candidates_for_test()
        );
        let native_after = i2b_candidate_origin::derive_native_ordinary_origin_replay_for_test(
            &reordered_v4,
            &order_shadow,
        )
        .unwrap();
        let native_requirements_after = i2b_subject_requirement::derive_subject_requirements(
            &reordered_v4,
            &order_shadow,
            &order_traversal,
            &native_after,
        )
        .unwrap();
        assert_eq!(native_before.invocations, native_after.invocations);
        assert_eq!(native_before.root, native_after.root);
        assert_eq!(
            native_requirements_before.requirements,
            native_requirements_after.requirements
        );
        assert_eq!(
            native_requirements_before.root,
            native_requirements_after.root
        );
        assert_eq!(
            i2b_candidate_origin::compare_ordinary_v4_projection_for_test(
                &reordered_v4,
                &order_shadow,
                &native_after,
            ),
            Err(i2b_candidate_origin::I2bOriginError::V4ProjectionMismatch)
        );

        let mut duplicate_declaration = ordinary.clone();
        let first = duplicate_declaration.invocations[0].candidate_origin_declarations[0].clone();
        duplicate_declaration.invocations[0].candidate_origin_declarations[1] = first;
        assert!(
            i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
                &module,
                &shadow,
                &duplicate_declaration,
            )
            .is_err()
        );
        let mut missing_declaration = ordinary.clone();
        missing_declaration.invocations[0].candidate_origin_declarations =
            Box::new([missing_declaration.invocations[0].candidate_origin_declarations[0].clone()]);
        assert!(
            i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
                &module,
                &shadow,
                &missing_declaration,
            )
            .is_err()
        );
        let mut crossed_requirements = requirements.clone();
        let candidate_indexes = crossed_requirements
            .requirements
            .iter()
            .enumerate()
            .filter_map(|(index, requirement)| {
                bound_requirement_bytes
                    .contains(requirement.identity.canonical_bytes())
                    .then_some(index)
            })
            .collect::<Vec<_>>();
        let [left_index, right_index] = candidate_indexes.as_slice() else {
            panic!("expected two candidate requirement indexes")
        };
        let first = crossed_requirements.requirements[*left_index]
            .protocol_declaration
            .clone();
        crossed_requirements.requirements[*left_index].protocol_declaration = crossed_requirements
            .requirements[*right_index]
            .protocol_declaration
            .clone();
        crossed_requirements.requirements[*right_index].protocol_declaration = first;
        assert!(
            i2b_subject_requirement::independently_reconstruct_subject_requirements(
                &module,
                &shadow,
                &traversal,
                &ordinary,
                &crossed_requirements,
            )
            .is_err()
        );
        let mut wrong_v5_order = order_ordinary.clone();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut wrong_v5_order.invocations[0].candidates
        else {
            unreachable!()
        };
        arms.reverse();
        assert!(
            i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
                &order_module,
                &order_shadow,
                &wrong_v5_order,
            )
            .is_err()
        );

        let (renumbered, renumbered_owner, _, renumbered_protocol) =
            ordinary_shared_candidate_declaration_fixture(3);
        assert_ne!(local_protocol, renumbered_protocol);
        let renumbered_shadow =
            derive_shadow(&renumbered, &sources(&renumbered, &[(renumbered_owner, 1)])).unwrap();
        let renumbered_traversal =
            i2b_candidate_origin::derive_origin_replay(&renumbered, &renumbered_shadow).unwrap();
        let renumbered_ordinary =
            i2b_candidate_origin::derive_ordinary_origin_replay(&renumbered, &renumbered_shadow)
                .unwrap();
        let renumbered_requirements = i2b_subject_requirement::derive_subject_requirements(
            &renumbered,
            &renumbered_shadow,
            &renumbered_traversal,
            &renumbered_ordinary,
        )
        .unwrap();
        assert_eq!(ordinary.invocations, renumbered_ordinary.invocations);
        assert_eq!(ordinary.root, renumbered_ordinary.root);
        assert_eq!(
            requirements.requirements,
            renumbered_requirements.requirements
        );
        assert_eq!(requirements.root, renumbered_requirements.root);

        assert_eq!(
            i2b_subject_requirement::classify_disposition_for_test(
                InvocationMultiplicity::Multiple,
                EnvironmentConsumption::Consumed,
            ),
            i2b_subject_requirement::PreUlRequirementDispositionV1::UnsupportedInV1
        );
        assert!(requirements.requirements.iter().all(|requirement| {
            requirement.rule != GeneratedCallableRuleV1::TraversalProtocolProjection
        }));
        assert!(requirements.projections.is_empty());
    }

    #[test]
    fn i2b_b_subject_rule_registry_is_exhaustive_over_controlled_fixtures() {
        let (ordinary_module, ordinary_owner, _) = ordinary_indirect_origin_fixture(0);
        let (_, _, _, ordinary) = derive_i2b_b(&ordinary_module, &[(ordinary_owner, 1)]);
        assert!(
            ordinary
                .requirements
                .iter()
                .any(|value| value.rule == GeneratedCallableRuleV1::CurryConstruction)
        );

        let (static_module, static_owner, static_helper) = static_reference_origin_fixture();
        let (_, _, _, static_requirements) =
            derive_i2b_b(&static_module, &[(static_owner, 1), (static_helper, 2)]);
        assert!(static_requirements.requirements.iter().any(|value| {
            value.rule == GeneratedCallableRuleV1::StaticDefinitionReference
                && value.capture_lifetime == CaptureLifetimeClass::Static
        }));
        assert_eq!(static_requirements.projections.len(), 1);

        let (uncurry_module, uncurry_owner) = uncurry_subject_fixture();
        let (_, _, _, uncurry) =
            derive_i2b_b(&uncurry_module, &[(DefId::new(0), 1), (uncurry_owner, 2)]);
        assert!(
            uncurry
                .requirements
                .iter()
                .any(|value| value.rule == GeneratedCallableRuleV1::UncurryConstruction)
        );

        let (recursive_module, recursive_owner, _) = recursive_current_origin_fixture();
        let (_, _, _, recursive) = derive_i2b_b(&recursive_module, &[(recursive_owner, 1)]);
        assert!(recursive.requirements.iter().any(|value| {
            value.rule == GeneratedCallableRuleV1::FixConstruction
                && value.recursive_current.is_some()
        }));
        assert!(recursive.requirements.iter().any(|value| {
            value.rule == GeneratedCallableRuleV1::CurrentClosureReference
                && value.recursive_current.is_some()
                && matches!(
                    value.subject,
                    i2b_subject_requirement::CallableRequirementSubjectV1::CurrentClosureReference { .. }
                )
        }));
        assert!(
            recursive
                .requirements
                .iter()
                .all(|value| value.rule != GeneratedCallableRuleV1::TraversalProtocolProjection)
        );
    }

    #[test]
    fn i2b_b_reconstruction_rejects_origin_and_requirement_tamper() {
        let (module, owner, _) = ordinary_indirect_origin_fixture(0);
        let (shadow, traversal, ordinary, requirements) = derive_i2b_b(&module, &[(owner, 1)]);

        let mut missing_origin = ordinary.clone();
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &mut missing_origin.invocations[0].candidates
        else {
            panic!("expected closed ordinary candidate");
        };
        arms[0].origins = Box::new([]);
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
                &module,
                &shadow,
                &missing_origin,
            ),
            Err(i2b_candidate_origin::I2bOriginError::ReconstructionMismatch)
        );

        let mut wrong_lifetime = requirements.clone();
        let construction = wrong_lifetime
            .requirements
            .iter_mut()
            .find(|value| value.rule == GeneratedCallableRuleV1::CurryConstruction)
            .unwrap();
        construction.capture_lifetime = CaptureLifetimeClass::Static;
        assert_eq!(
            i2b_subject_requirement::independently_reconstruct_subject_requirements(
                &module,
                &shadow,
                &traversal,
                &ordinary,
                &wrong_lifetime,
            ),
            Err(i2b_subject_requirement::I2bSubjectError::RequirementReconstructionMismatch)
        );

        let mut wrong_root = requirements.clone();
        wrong_root.root.0.corrupt_first_byte_for_test();
        assert_eq!(
            i2b_subject_requirement::independently_reconstruct_subject_requirements(
                &module,
                &shadow,
                &traversal,
                &ordinary,
                &wrong_root,
            ),
            Err(i2b_subject_requirement::I2bSubjectError::RootReconstructionMismatch)
        );
    }

    #[test]
    fn i2b_b_stable_bytes_ignore_monocat_allocation() {
        let (plain, plain_owner, _) = ordinary_indirect_origin_fixture(0);
        let (_, _, plain_ordinary, plain_requirements) = derive_i2b_b(&plain, &[(plain_owner, 1)]);
        let (perturbed, perturbed_owner, _) = ordinary_indirect_origin_fixture(7);
        let (_, _, perturbed_ordinary, perturbed_requirements) =
            derive_i2b_b(&perturbed, &[(perturbed_owner, 1)]);
        assert_eq!(plain_ordinary.root, perturbed_ordinary.root);
        assert_eq!(plain_requirements.root, perturbed_requirements.root);
        assert_eq!(
            plain_requirements.requirements,
            perturbed_requirements.requirements
        );
    }

    #[test]
    fn i2b_b_resource_limits_and_bounded_stack_fail_closed() {
        let (module, owner, _) = ordinary_indirect_origin_fixture(0);
        let (shadow, traversal, ordinary, baseline) = derive_i2b_b(&module, &[(owner, 1)]);
        i2b_candidate_origin::derive_ordinary_origin_replay_with_limits_for_test(
            &module,
            &shadow,
            ordinary.readiness,
            1,
        )
        .unwrap();
        for (resource, limits) in [
            (
                "origin-flow coordinates",
                i2b_candidate_origin::I2bOriginReadiness {
                    coordinates: ordinary.readiness.coordinates - 1,
                    ..ordinary.readiness
                },
            ),
            (
                "origin-flow work",
                i2b_candidate_origin::I2bOriginReadiness {
                    work: ordinary.readiness.work - 1,
                    ..ordinary.readiness
                },
            ),
            (
                "origin memberships",
                i2b_candidate_origin::I2bOriginReadiness {
                    memberships: ordinary.readiness.memberships - 1,
                    ..ordinary.readiness
                },
            ),
            (
                "origin structural-path ordinals",
                i2b_candidate_origin::I2bOriginReadiness {
                    path_ordinals: ordinary.readiness.path_ordinals - 1,
                    ..ordinary.readiness
                },
            ),
            (
                "origin canonical bytes",
                i2b_candidate_origin::I2bOriginReadiness {
                    canonical_bytes: ordinary.readiness.canonical_bytes - 1,
                    ..ordinary.readiness
                },
            ),
            (
                "aggregate origin-replay work",
                i2b_candidate_origin::I2bOriginReadiness {
                    aggregate: ordinary.readiness.aggregate - 1,
                    ..ordinary.readiness
                },
            ),
        ] {
            assert!(matches!(
                i2b_candidate_origin::derive_ordinary_origin_replay_with_limits_for_test(
                    &module,
                    &shadow,
                    limits,
                    1,
                ),
                Err(i2b_candidate_origin::I2bOriginError::ResourceLimitExceeded {
                    resource: actual,
                    ..
                }) if actual == resource
            ));
        }
        assert!(matches!(
            i2b_candidate_origin::derive_ordinary_origin_replay_with_limits_for_test(
                &module,
                &shadow,
                ordinary.readiness,
                0,
            ),
            Err(
                i2b_candidate_origin::I2bOriginError::ResourceLimitExceeded {
                    resource: "origins per candidate",
                    limit: 0,
                }
            )
        ));
        i2b_subject_requirement::derive_with_limits_for_test(
            &module,
            &shadow,
            &traversal,
            &ordinary,
            baseline.readiness,
        )
        .unwrap();
        for (resource, limits) in [
            (
                "subject requirements",
                i2b_subject_requirement::I2bSubjectReadiness {
                    requirements: baseline.readiness.requirements - 1,
                    ..baseline.readiness
                },
            ),
            (
                "origin requirement bindings",
                i2b_subject_requirement::I2bSubjectReadiness {
                    origin_bindings: baseline.readiness.origin_bindings - 1,
                    ..baseline.readiness
                },
            ),
            (
                "cross-field validation work",
                i2b_subject_requirement::I2bSubjectReadiness {
                    cross_field_work: baseline.readiness.cross_field_work - 1,
                    ..baseline.readiness
                },
            ),
            (
                "subject canonical bytes",
                i2b_subject_requirement::I2bSubjectReadiness {
                    canonical_bytes: baseline.readiness.canonical_bytes - 1,
                    ..baseline.readiness
                },
            ),
            (
                "aggregate subject-requirement work",
                i2b_subject_requirement::I2bSubjectReadiness {
                    aggregate: baseline.readiness.aggregate - 1,
                    ..baseline.readiness
                },
            ),
        ] {
            assert!(matches!(
                i2b_subject_requirement::derive_with_limits_for_test(
                    &module,
                    &shadow,
                    &traversal,
                    &ordinary,
                    limits,
                ),
                Err(i2b_subject_requirement::I2bSubjectError::ResourceLimitExceeded {
                    resource: actual,
                    ..
                }) if actual == resource
            ));
        }

        let (projection_module, projection_owner, projection_helper) =
            static_reference_origin_fixture();
        let (projection_shadow, projection_traversal, projection_ordinary, projection_baseline) =
            derive_i2b_b(
                &projection_module,
                &[(projection_owner, 1), (projection_helper, 2)],
            );
        assert!(projection_baseline.readiness.projections > 0);
        assert!(matches!(
            i2b_subject_requirement::derive_with_limits_for_test(
                &projection_module,
                &projection_shadow,
                &projection_traversal,
                &projection_ordinary,
                i2b_subject_requirement::I2bSubjectReadiness {
                    projections: projection_baseline.readiness.projections - 1,
                    ..projection_baseline.readiness
                },
            ),
            Err(
                i2b_subject_requirement::I2bSubjectError::ResourceLimitExceeded {
                    resource: "traversal protocol projections",
                    ..
                }
            )
        ));

        std::thread::Builder::new()
            .name("i2b-b-subject-requirements".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, owner, _) = ordinary_indirect_origin_fixture(0);
                let (shadow, traversal, ordinary, mut requirements) =
                    derive_i2b_b(&module, &[(owner, 1)]);
                i2b_subject_requirement::independently_reconstruct_subject_requirements(
                    &module,
                    &shadow,
                    &traversal,
                    &ordinary,
                    &requirements,
                )
                .unwrap();
                requirements.root.0.corrupt_first_byte_for_test();
                assert_eq!(
                    i2b_subject_requirement::independently_reconstruct_subject_requirements(
                        &module,
                        &shadow,
                        &traversal,
                        &ordinary,
                        &requirements,
                    ),
                    Err(i2b_subject_requirement::I2bSubjectError::RootReconstructionMismatch)
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_b_private_firewall_has_no_production_consumer() {
        let production = include_str!("../callable_materialization.rs");
        assert!(!production.contains("derive_subject_requirements"));
        assert!(!include_str!("../pipeline.rs").contains("derive_subject_requirements"));
        assert!(!include_str!("../effect_audit.rs").contains("derive_subject_requirements"));
        assert!(!include_str!("../../lir/mod.rs").contains("derive_subject_requirements"));
    }
}
