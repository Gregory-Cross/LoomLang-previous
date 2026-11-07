//! Private EA-3E-A endpoint-refinement machinery.
//!
//! This module deliberately publishes no compiler typestate. It provides the
//! versioned profile, proof-free fact, finite support, and bounded proof
//! authority that later EA-3E slices will consume behind this private module
//! boundary.

use cranelift_entity::{EntityRef, PrimaryMap, entity_impl};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

pub(crate) mod rules;

pub(crate) use propagation::{
    Ea3eReadyOperationalProgram, EffectAuditFinalization, EffectAuditFinalizationError,
    EffectAuditedMonoCatProgram, resolve_ea3e,
};

const PROFILE_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.endpoint-profile";
const SEMANTIC_ATOM_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.semantic-atom";
const CONCLUSION_KEY_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.conclusion-key";
const SUPPORT_EDGE_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.support-edge";
const SUPPORT_GRAPH_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.support-graph";
const SOURCE_BINDING_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.source-binding";
const ENDPOINT_COORDINATE_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.endpoint-coordinate";
const EXPRESSION_ACCESS_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.expression-access";
const IDENTITY_VERSION: u16 = 1;

const FACT_ALGEBRA_SCHEMA: &[u8] = b"ea3e.fact-algebra.v1";
const CONCLUSION_KEY_SCHEMA: &[u8] = b"ea3e.conclusion-key.payload-complete.v1";
const SUPPORT_RULE_SCHEMA: &[u8] = b"ea3e.finite-support-hypergraph.v1";
const PROOF_NORMAL_FORM_SCHEMA: &[u8] = b"ea3e.simple-proof.v1";
const PROOF_RANK_SCHEMA: &[u8] = b"ea3e.proof-rank.global-root-dag.v1";
const OUTCOME_SCHEMA: &[u8] = b"ea3e.endpoint-outcome.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct EndpointFingerprint([u64; 4]);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct StableSemanticAtom {
    // Shared so that a clone, and every coordinate that frames a source-binding
    // identity, reuses one buffer instead of copying it.
    canonical_bytes: Arc<[u8]>,
    fingerprint: EndpointFingerprint,
}

impl StableSemanticAtom {
    fn new(kind: u8, payload: &[u8]) -> Result<Self, EndpointAnalysisError> {
        let mut bytes = Vec::new();
        put_bytes(&mut bytes, SEMANTIC_ATOM_DOMAIN)?;
        bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        bytes.push(kind);
        put_bytes(&mut bytes, payload)?;
        let fingerprint = stable_fingerprint(SEMANTIC_ATOM_DOMAIN, &bytes);
        Ok(Self {
            canonical_bytes: bytes.into(),
            fingerprint,
        })
    }

    fn canonical_bytes(&self) -> &[u8] {
        &self.canonical_bytes
    }
}

macro_rules! stable_atom_type {
    ($name:ident, $kind:expr) => {
        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        struct $name(StableSemanticAtom);

        impl $name {
            fn from_payload(payload: &[u8]) -> Result<Self, EndpointAnalysisError> {
                StableSemanticAtom::new($kind, payload).map(Self)
            }

            fn canonical_bytes(&self) -> &[u8] {
                self.0.canonical_bytes()
            }

            fn fingerprint(&self) -> EndpointFingerprint {
                self.0.fingerprint
            }
        }
    };
}

stable_atom_type!(FatalEndpointIdentity, 0x01);
stable_atom_type!(StableControlOutcomeIdentity, 0x02);
stable_atom_type!(EndpointEvidenceOriginIdentity, 0x04);
stable_atom_type!(EndpointSourceAuthorityIdentity, 0x05);

impl EndpointSourceAuthorityIdentity {
    /// The canonical bytes as one shared buffer, which coordinates frame
    /// without copying.
    fn shared_canonical_bytes(&self) -> Arc<[u8]> {
        Arc::clone(&self.0.canonical_bytes)
    }
}

// Optional exact-prefix memoization owned by a source-binding context. The
// binding's authority stays immutable; this memo is interior mutation that
// reaches no answer. These are storage/lookup caps, not semantic limits: a key
// over a cap uses `stable_fingerprint_parts`, a full cache computes the same
// recurrence through `CoordinateFingerprintState::extend` without saving it,
// and neither alters a resource refusal.
const COORDINATE_PREFIX_LIMIT: usize = 2_048;
const COORDINATE_PREFIX_DOMAIN_LIMIT: usize = 64;
const COORDINATE_PREFIX_HEAD_LIMIT: usize = 256;

#[derive(Clone, Copy, Debug)]
struct CoordinateFingerprintState {
    lanes: [u64; 4],
    position: usize,
}

impl CoordinateFingerprintState {
    fn new() -> Self {
        Self {
            lanes: [
                0xcbf29ce484222325,
                0x84222325cbf29ce4,
                0x9e3779b185ebca87,
                0xd6e8feb86659fd93,
            ],
            position: 0,
        }
    }

    fn extend(&mut self, bytes: &[u8]) {
        for byte in bytes {
            for (lane_index, lane) in self.lanes.iter_mut().enumerate() {
                *lane ^= u64::from(*byte).wrapping_add((self.position as u64) << (lane_index + 1));
                *lane = lane.wrapping_mul(0x100000001b3);
            }
            self.position += 1;
        }
    }
}

#[derive(Debug)]
struct CoordinatePrefix {
    domain: Box<[u8]>,
    head: Box<[u8]>,
    state: CoordinateFingerprintState,
}

struct CoordinatePrefixCache {
    // One retained allocation fixes the shared bytes for this context. Entries
    // retain no coordinate, suffix, graph, or independently copied binding.
    shared: Arc<[u8]>,
    entries: std::sync::Mutex<Vec<CoordinatePrefix>>,
}

// Fixed text, so printing a compilation does not show this memo's history.
impl std::fmt::Debug for CoordinatePrefixCache {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("CoordinatePrefixCache")
    }
}

impl CoordinatePrefixCache {
    fn new(shared: Arc<[u8]>) -> Self {
        Self {
            shared,
            entries: std::sync::Mutex::new(Vec::new()),
        }
    }

    fn fingerprint(
        &self,
        domain: &[u8],
        head: &[u8],
        shared: &Arc<[u8]>,
        tail: &[u8],
    ) -> EndpointFingerprint {
        // Allocation equality is only an eligibility check. Semantic equality
        // and collision checks continue to use complete canonical bytes.
        if !Arc::ptr_eq(&self.shared, shared)
            || domain.len() > COORDINATE_PREFIX_DOMAIN_LIMIT
            || head.len() > COORDINATE_PREFIX_HEAD_LIMIT
        {
            return stable_fingerprint_parts(domain, &[head, shared, tail]);
        }
        let Ok(mut entries) = self.entries.try_lock() else {
            return stable_fingerprint_parts(domain, &[head, shared, tail]);
        };
        // Attribute this call once, as the uncached path does. The returns above
        // are attributed inside `stable_fingerprint_parts`.
        #[cfg(test)]
        let _g2_fingerprint = crate::compiler::backend_regression::cap_attrib::fingerprint_parts(
            domain,
            &[head, shared, tail],
        );
        let mut state = if let Some(entry) = entries
            .iter()
            .find(|entry| entry.domain.as_ref() == domain && entry.head.as_ref() == head)
        {
            entry.state
        } else {
            let mut state = CoordinateFingerprintState::new();
            state.extend(domain);
            state.extend(head);
            state.extend(shared);
            if entries.len() < COORDINATE_PREFIX_LIMIT {
                // Reserve one bounded entry array on the first insertion. After
                // a refusal capacity stays 0, so each later miss retries; refusal
                // is merely a cache miss, not a new compiler failure mode.
                if entries.capacity() == 0
                    && entries.try_reserve_exact(COORDINATE_PREFIX_LIMIT).is_err()
                {
                    state.extend(tail);
                    return EndpointFingerprint(state.lanes);
                }
                entries.push(CoordinatePrefix {
                    domain: domain.into(),
                    head: head.into(),
                    state,
                });
            }
            state
        };
        drop(entries);
        state.extend(tail);
        EndpointFingerprint(state.lanes)
    }
}

/// A coordinate payload `prefix ‖ shared ‖ suffix` whose middle part is a
/// shared buffer.
struct SharedCoordinatePayload {
    prefix: Vec<u8>,
    shared: Arc<[u8]>,
    suffix: Vec<u8>,
}

/// Kind 0x03 stable semantic atom. Its canonical bytes and fingerprint are
/// exactly those of `StableSemanticAtom::new(0x03, prefix ‖ shared ‖ suffix)`,
/// held as `head ‖ shared ‖ tail`. Every coordinate of one source binding
/// frames the same binding identity, so that buffer is shared, not copied per
/// coordinate. Equality, order and hashing follow the canonical bytes.
#[derive(Clone)]
struct StableEndpointCoordinate {
    head: Box<[u8]>,
    shared: Arc<[u8]>,
    tail: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

impl StableEndpointCoordinate {
    const KIND: u8 = 0x03;

    #[cfg(test)]
    fn from_payload(payload: &[u8]) -> Result<Self, EndpointAnalysisError> {
        Self::from_shared_payload(SharedCoordinatePayload {
            prefix: payload.to_vec(),
            shared: Arc::from(Vec::new()),
            suffix: Vec::new(),
        })
    }

    fn from_shared_payload(
        payload: SharedCoordinatePayload,
    ) -> Result<Self, EndpointAnalysisError> {
        Self::from_shared_payload_with_cache(payload, None)
    }

    fn from_shared_payload_with_cache(
        payload: SharedCoordinatePayload,
        cache: Option<&CoordinatePrefixCache>,
    ) -> Result<Self, EndpointAnalysisError> {
        let length = payload
            .prefix
            .len()
            .checked_add(payload.shared.len())
            .and_then(|length| length.checked_add(payload.suffix.len()))
            .ok_or(EndpointAnalysisError::CanonicalLengthOverflow)?;
        let mut head = Vec::new();
        put_bytes(&mut head, SEMANTIC_ATOM_DOMAIN)?;
        head.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        head.push(Self::KIND);
        put_len(&mut head, length)?;
        head.extend_from_slice(&payload.prefix);
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::header(
                SEMANTIC_ATOM_DOMAIN,
                &head,
                &payload.shared,
                payload.suffix.len(),
            );
        }
        let fingerprint = if let Some(cache) = cache {
            cache.fingerprint(
                SEMANTIC_ATOM_DOMAIN,
                &head,
                &payload.shared,
                &payload.suffix,
            )
        } else {
            stable_fingerprint_parts(
                SEMANTIC_ATOM_DOMAIN,
                &[head.as_slice(), &*payload.shared, payload.suffix.as_slice()],
            )
        };
        Ok(Self {
            head: head.into_boxed_slice(),
            shared: payload.shared,
            tail: payload.suffix.into_boxed_slice(),
            fingerprint,
        })
    }

    fn canonical_parts(&self) -> [&[u8]; 3] {
        [&*self.head, &*self.shared, &*self.tail]
    }

    fn canonical_len(&self) -> usize {
        self.head.len() + self.shared.len() + self.tail.len()
    }

    fn append_canonical_bytes(&self, bytes: &mut Vec<u8>) {
        for part in self.canonical_parts() {
            bytes.extend_from_slice(part);
        }
    }

    /// Whether the canonical bytes equal `bytes`, without materializing them.
    #[cfg(test)]
    fn canonical_bytes_eq(&self, bytes: &[u8]) -> bool {
        self.canonical_len() == bytes.len()
            && compare_byte_parts(&self.canonical_parts(), &[bytes]) == std::cmp::Ordering::Equal
    }

    /// The canonical bytes as one buffer; transient use only.
    fn to_canonical_bytes(&self) -> Box<[u8]> {
        let mut bytes = Vec::with_capacity(self.canonical_len());
        self.append_canonical_bytes(&mut bytes);
        bytes.into_boxed_slice()
    }

    fn fingerprint(&self) -> EndpointFingerprint {
        self.fingerprint
    }
}

impl PartialEq for StableEndpointCoordinate {
    fn eq(&self, other: &Self) -> bool {
        self.fingerprint == other.fingerprint
            && self.canonical_len() == other.canonical_len()
            && self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for StableEndpointCoordinate {}

impl Ord for StableEndpointCoordinate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.head == other.head && Arc::ptr_eq(&self.shared, &other.shared) {
            return self.tail.cmp(&other.tail);
        }
        compare_byte_parts(&self.canonical_parts(), &other.canonical_parts())
    }
}

impl PartialOrd for StableEndpointCoordinate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl std::hash::Hash for StableEndpointCoordinate {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::materialized(
                "coordinate-Hash",
                self.canonical_len(),
            );
        }
        // Exactly HEAD's derived Hash of `StableSemanticAtom { canonical_bytes,
        // fingerprint }`: the canonical byte slice, then the fingerprint.
        std::hash::Hash::hash(&*self.to_canonical_bytes(), state);
        std::hash::Hash::hash(&self.fingerprint, state);
    }
}

impl std::fmt::Debug for StableEndpointCoordinate {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let atom = StableSemanticAtom {
            canonical_bytes: self.to_canonical_bytes().into(),
            fingerprint: self.fingerprint,
        };
        formatter
            .debug_tuple("StableEndpointCoordinate")
            .field(&atom)
            .finish()
    }
}

/// Lexicographic order of two byte strings, each given as consecutive parts.
fn compare_byte_parts(left: &[&[u8]], right: &[&[u8]]) -> std::cmp::Ordering {
    let (mut left_part, mut left_offset) = (0, 0);
    let (mut right_part, mut right_offset) = (0, 0);
    loop {
        while left_part < left.len() && left_offset == left[left_part].len() {
            left_part += 1;
            left_offset = 0;
        }
        while right_part < right.len() && right_offset == right[right_part].len() {
            right_part += 1;
            right_offset = 0;
        }
        match (left_part < left.len(), right_part < right.len()) {
            (false, false) => return std::cmp::Ordering::Equal,
            (false, true) => return std::cmp::Ordering::Less,
            (true, false) => return std::cmp::Ordering::Greater,
            (true, true) => {}
        }
        let left_rest = &left[left_part][left_offset..];
        let right_rest = &right[right_part][right_offset..];
        let common = left_rest.len().min(right_rest.len());
        match left_rest[..common].cmp(&right_rest[..common]) {
            std::cmp::Ordering::Equal => {
                left_offset += common;
                right_offset += common;
            }
            unequal => return unequal,
        }
    }
}

/// `put_bytes` of a coordinate's canonical bytes, without materializing them.
fn put_coordinate(
    bytes: &mut Vec<u8>,
    coordinate: &StableEndpointCoordinate,
) -> Result<(), EndpointAnalysisError> {
    put_len(bytes, coordinate.canonical_len())?;
    coordinate.append_canonical_bytes(bytes);
    Ok(())
}

#[cfg(test)]
stable_atom_type!(FixtureEndpointProducerIdentity, 0x06);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EndpointProfileKind {
    ProductionV1,
    #[cfg(test)]
    FixtureV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointSemanticsProfileIdentity {
    kind: EndpointProfileKind,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

impl EndpointSemanticsProfileIdentity {
    fn production_v1(meter: &mut EndpointBudgetMeter) -> Result<Self, EndpointAnalysisError> {
        let bytes = encode_profile(EndpointProfileKind::ProductionV1, &[])?;
        meter.charge(EndpointResource::ProfileCanonicalBytes, bytes.len())?;
        let identity = Self {
            kind: EndpointProfileKind::ProductionV1,
            fingerprint: stable_fingerprint(PROFILE_DOMAIN, &bytes),
            canonical_bytes: bytes.into_boxed_slice(),
        };
        identity.validate_production()?;
        Ok(identity)
    }

    #[cfg(test)]
    fn fixture_v1(
        _capability: UncheckedFixtureEndpointCapability,
        mut producers: Vec<FixtureEndpointProducerIdentity>,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<Self, EndpointAnalysisError> {
        meter.charge(EndpointResource::FixtureProducerRecords, producers.len())?;
        producers.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
        if producers
            .windows(2)
            .any(|pair| pair[0].canonical_bytes() == pair[1].canonical_bytes())
        {
            return Err(EndpointAnalysisError::DuplicateFixtureProducer);
        }
        let producer_bytes = producers
            .iter()
            .map(|producer| producer.canonical_bytes())
            .collect::<Vec<_>>();
        let bytes = encode_profile(EndpointProfileKind::FixtureV1, &producer_bytes)?;
        meter.charge(EndpointResource::ProfileCanonicalBytes, bytes.len())?;
        Ok(Self {
            kind: EndpointProfileKind::FixtureV1,
            fingerprint: stable_fingerprint(PROFILE_DOMAIN, &bytes),
            canonical_bytes: bytes.into_boxed_slice(),
        })
    }

    fn validate_production(&self) -> Result<(), EndpointAnalysisError> {
        if self.kind != EndpointProfileKind::ProductionV1 {
            return Err(EndpointAnalysisError::FixtureProfileAtProductionBoundary);
        }
        let expected = encode_profile(EndpointProfileKind::ProductionV1, &[])?;
        collision_checked_equal(
            self.fingerprint,
            &self.canonical_bytes,
            stable_fingerprint(PROFILE_DOMAIN, &expected),
            &expected,
        )?
        .then_some(())
        .ok_or(EndpointAnalysisError::InvalidProductionProfile)
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
struct UncheckedFixtureEndpointCapability {
    _sealed: (),
}

#[cfg(test)]
impl UncheckedFixtureEndpointCapability {
    fn for_test() -> Self {
        Self { _sealed: () }
    }
}

fn encode_profile(
    kind: EndpointProfileKind,
    producers: &[&[u8]],
) -> Result<Vec<u8>, EndpointAnalysisError> {
    let mut bytes = Vec::new();
    put_bytes(&mut bytes, PROFILE_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    bytes.push(match kind {
        EndpointProfileKind::ProductionV1 => 0x01,
        #[cfg(test)]
        EndpointProfileKind::FixtureV1 => 0x02,
    });
    for schema in [
        FACT_ALGEBRA_SCHEMA,
        CONCLUSION_KEY_SCHEMA,
        SUPPORT_RULE_SCHEMA,
        PROOF_NORMAL_FORM_SCHEMA,
        PROOF_RANK_SCHEMA,
        OUTCOME_SCHEMA,
    ] {
        put_bytes(&mut bytes, schema)?;
    }
    put_len(&mut bytes, producers.len())?;
    for producer in producers {
        put_bytes(&mut bytes, producer)?;
    }
    Ok(bytes)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum EndpointFactDomain {
    Reachability,
    Continuation,
    EndpointOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum EndpointConclusionSubject {
    ProvenUnreachable,
    ProvenNoContinuation,
    ProcessFatal(FatalEndpointIdentity),
    ProvenDivergence,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct EndpointConclusionKey {
    domain: EndpointFactDomain,
    subject: EndpointConclusionSubject,
    occurrence_or_region: StableEndpointCoordinate,
    control_outcome: Option<StableControlOutcomeIdentity>,
}

impl EndpointConclusionKey {
    fn canonical_bytes(&self) -> Result<Box<[u8]>, EndpointAnalysisError> {
        let mut bytes = Vec::new();
        put_bytes(&mut bytes, CONCLUSION_KEY_DOMAIN)?;
        bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        bytes.push(match self.domain {
            EndpointFactDomain::Reachability => 0x01,
            EndpointFactDomain::Continuation => 0x02,
            EndpointFactDomain::EndpointOutcome => 0x03,
        });
        match &self.subject {
            EndpointConclusionSubject::ProvenUnreachable => bytes.push(0x01),
            EndpointConclusionSubject::ProvenNoContinuation => bytes.push(0x02),
            EndpointConclusionSubject::ProcessFatal(fatal) => {
                bytes.push(0x03);
                put_bytes(&mut bytes, fatal.canonical_bytes())?;
            }
            EndpointConclusionSubject::ProvenDivergence => bytes.push(0x04),
        }
        put_coordinate(&mut bytes, &self.occurrence_or_region)?;
        put_optional_bytes(
            &mut bytes,
            self.control_outcome
                .as_ref()
                .map(StableControlOutcomeIdentity::canonical_bytes),
        )?;
        Ok(bytes.into_boxed_slice())
    }

    fn fingerprint(&self) -> Result<EndpointFingerprint, EndpointAnalysisError> {
        let bytes = self.canonical_bytes()?;
        Ok(stable_fingerprint(CONCLUSION_KEY_DOMAIN, &bytes))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct EndpointWitnessId(u32);
entity_impl!(EndpointWitnessId, "endpoint-witness");

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct EndpointProofId(u32);
entity_impl!(EndpointProofId, "endpoint-proof");

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointWitness {
    conclusion: EndpointConclusionKey,
    evidence_origin: EndpointEvidenceOriginIdentity,
    evidence_bytes: Box<[u8]>,
    source: EndpointSourceAuthorityIdentity,
    profile_fingerprint: EndpointFingerprint,
    profile_bytes: Box<[u8]>,
}

impl EndpointWitness {
    fn canonical_bytes(&self) -> Result<Box<[u8]>, EndpointAnalysisError> {
        let mut bytes = Vec::new();
        put_bytes(&mut bytes, b"loom.effect-audit.ea3e.endpoint-witness")?;
        bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        put_bytes(&mut bytes, &self.conclusion.canonical_bytes()?)?;
        put_bytes(&mut bytes, self.evidence_origin.canonical_bytes())?;
        put_bytes(&mut bytes, &self.evidence_bytes)?;
        put_bytes(&mut bytes, self.source.canonical_bytes())?;
        put_fingerprint(&mut bytes, self.profile_fingerprint);
        put_bytes(&mut bytes, &self.profile_bytes)?;
        Ok(bytes.into_boxed_slice())
    }
}

#[derive(Clone, Debug)]
struct EndpointWitnessRegistry {
    profile: EndpointSemanticsProfileIdentity,
    source: EndpointSourceAuthorityIdentity,
    records: PrimaryMap<EndpointWitnessId, EndpointWitness>,
    canonical_order: Box<[EndpointWitnessId]>,
}

impl EndpointWitnessRegistry {
    fn production(
        profile: EndpointSemanticsProfileIdentity,
        source: EndpointSourceAuthorityIdentity,
    ) -> Result<Self, EndpointAnalysisError> {
        profile.validate_production()?;
        Ok(Self {
            profile,
            source,
            records: PrimaryMap::new(),
            canonical_order: Box::new([]),
        })
    }

    #[cfg(test)]
    fn fixture(
        profile: EndpointSemanticsProfileIdentity,
        source: EndpointSourceAuthorityIdentity,
        witnesses: Vec<EndpointWitness>,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<Self, EndpointAnalysisError> {
        if profile.kind != EndpointProfileKind::FixtureV1 {
            return Err(EndpointAnalysisError::ProductionProfileAtFixtureBoundary);
        }
        meter.charge(EndpointResource::SourceWitnesses, witnesses.len())?;
        let mut keyed = Vec::with_capacity(witnesses.len());
        for witness in witnesses {
            if witness.source != source
                || witness.profile_fingerprint != profile.fingerprint
                || witness.profile_bytes.as_ref() != profile.canonical_bytes.as_ref()
            {
                return Err(EndpointAnalysisError::ForeignWitnessAuthority);
            }
            keyed.push((witness.canonical_bytes()?, witness));
        }
        keyed.sort_by(|left, right| left.0.cmp(&right.0));
        if keyed.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(EndpointAnalysisError::DuplicateWitness);
        }
        let mut records = PrimaryMap::new();
        let mut canonical_order = Vec::with_capacity(keyed.len());
        for (_, witness) in keyed {
            canonical_order.push(records.push(witness));
        }
        Ok(Self {
            profile,
            source,
            records,
            canonical_order: canonical_order.into_boxed_slice(),
        })
    }

    fn get(&self, id: EndpointWitnessId) -> Option<&EndpointWitness> {
        self.records.get(id)
    }

    fn len(&self) -> usize {
        self.records.len()
    }

    fn validate(&self) -> Result<(), EndpointAnalysisError> {
        if self.profile.kind == EndpointProfileKind::ProductionV1 && !self.records.is_empty() {
            return Err(EndpointAnalysisError::ProductionWitnessRegistryNotEmpty);
        }
        if self.canonical_order.len() != self.records.len() {
            return Err(EndpointAnalysisError::WitnessRegistryMismatch);
        }
        let mut previous: Option<Box<[u8]>> = None;
        for id in self.canonical_order.iter().copied() {
            let witness = self
                .records
                .get(id)
                .ok_or(EndpointAnalysisError::MissingWitness(id))?;
            if witness.source != self.source
                || witness.profile_fingerprint != self.profile.fingerprint
                || witness.profile_bytes.as_ref() != self.profile.canonical_bytes.as_ref()
            {
                return Err(EndpointAnalysisError::ForeignWitnessAuthority);
            }
            let bytes = witness.canonical_bytes()?;
            if previous
                .as_deref()
                .is_some_and(|value| value >= bytes.as_ref())
            {
                return Err(EndpointAnalysisError::WitnessRegistryMismatch);
            }
            previous = Some(bytes);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum WorkReachability {
    Unresolved,
    Unknown,
    MayExecute,
    ProvenUnreachable(EndpointProofId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum WorkContinuation {
    Unresolved,
    Unknown,
    MayContinue,
    ProvenNoContinuation(EndpointProofId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ReachabilityFact {
    Unknown,
    MayExecute,
    ProvenUnreachable(EndpointProofId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ContinuationFact {
    Unknown,
    MayContinue,
    ProvenNoContinuation(EndpointProofId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PredecessorReachabilityDecision {
    MayExecute,
    Unknown,
    RequiresAggregateUnreachable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SequenceReachabilityDecision {
    MayExecute,
    Unknown,
    RequiresSuffixUnreachable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChoiceContinuationDecision {
    MayContinue,
    Unknown,
    RequiresAggregateNoContinuation,
    RequiresRegionUnreachable,
}

fn refine_reachability(
    current: WorkReachability,
    proposed: ReachabilityFact,
) -> Result<WorkReachability, EndpointAnalysisError> {
    match (current, proposed) {
        (WorkReachability::Unresolved | WorkReachability::Unknown, ReachabilityFact::Unknown) => {
            Ok(WorkReachability::Unknown)
        }
        (
            WorkReachability::Unresolved | WorkReachability::Unknown,
            ReachabilityFact::MayExecute,
        ) => Ok(WorkReachability::MayExecute),
        (
            WorkReachability::Unresolved | WorkReachability::Unknown,
            ReachabilityFact::ProvenUnreachable(proof),
        ) => Ok(WorkReachability::ProvenUnreachable(proof)),
        (WorkReachability::MayExecute, ReachabilityFact::MayExecute) => {
            Ok(WorkReachability::MayExecute)
        }
        (
            WorkReachability::ProvenUnreachable(current),
            ReachabilityFact::ProvenUnreachable(proposed),
        ) if current == proposed => Ok(WorkReachability::ProvenUnreachable(current)),
        _ => Err(EndpointAnalysisError::ConflictingReachabilityFact),
    }
}

fn refine_continuation(
    current: WorkContinuation,
    proposed: ContinuationFact,
) -> Result<WorkContinuation, EndpointAnalysisError> {
    match (current, proposed) {
        (WorkContinuation::Unresolved | WorkContinuation::Unknown, ContinuationFact::Unknown) => {
            Ok(WorkContinuation::Unknown)
        }
        (
            WorkContinuation::Unresolved | WorkContinuation::Unknown,
            ContinuationFact::MayContinue,
        ) => Ok(WorkContinuation::MayContinue),
        (
            WorkContinuation::Unresolved | WorkContinuation::Unknown,
            ContinuationFact::ProvenNoContinuation(proof),
        ) => Ok(WorkContinuation::ProvenNoContinuation(proof)),
        (WorkContinuation::MayContinue, ContinuationFact::MayContinue) => {
            Ok(WorkContinuation::MayContinue)
        }
        (
            WorkContinuation::ProvenNoContinuation(current),
            ContinuationFact::ProvenNoContinuation(proposed),
        ) if current == proposed => Ok(WorkContinuation::ProvenNoContinuation(current)),
        _ => Err(EndpointAnalysisError::ConflictingContinuationFact),
    }
}

fn predecessor_reachability(
    incoming: &[(ReachabilityFact, ContinuationFact)],
) -> Result<PredecessorReachabilityDecision, EndpointAnalysisError> {
    if incoming.is_empty() {
        return Err(EndpointAnalysisError::MissingPredecessor);
    }
    if incoming.iter().any(|(reachability, continuation)| {
        matches!(reachability, ReachabilityFact::MayExecute)
            && matches!(continuation, ContinuationFact::MayContinue)
    }) {
        return Ok(PredecessorReachabilityDecision::MayExecute);
    }
    if incoming.iter().any(|(reachability, continuation)| {
        matches!(reachability, ReachabilityFact::Unknown)
            || matches!(continuation, ContinuationFact::Unknown)
    }) {
        return Ok(PredecessorReachabilityDecision::Unknown);
    }
    Ok(PredecessorReachabilityDecision::RequiresAggregateUnreachable)
}

fn sequence_suffix_reachability(prefix: &ContinuationFact) -> SequenceReachabilityDecision {
    match prefix {
        ContinuationFact::MayContinue => SequenceReachabilityDecision::MayExecute,
        ContinuationFact::Unknown => SequenceReachabilityDecision::Unknown,
        ContinuationFact::ProvenNoContinuation(_) => {
            SequenceReachabilityDecision::RequiresSuffixUnreachable
        }
    }
}

fn choice_continuation(
    arms: &[(ReachabilityFact, ContinuationFact)],
) -> ChoiceContinuationDecision {
    let remaining = arms
        .iter()
        .filter(|(reachability, _)| !matches!(reachability, ReachabilityFact::ProvenUnreachable(_)))
        .collect::<Vec<_>>();
    if remaining.is_empty() {
        return ChoiceContinuationDecision::RequiresRegionUnreachable;
    }
    if remaining
        .iter()
        .any(|(_, continuation)| matches!(continuation, ContinuationFact::MayContinue))
    {
        return ChoiceContinuationDecision::MayContinue;
    }
    if remaining.iter().any(|(reachability, continuation)| {
        matches!(reachability, ReachabilityFact::Unknown)
            || matches!(continuation, ContinuationFact::Unknown)
    }) {
        return ChoiceContinuationDecision::Unknown;
    }
    ChoiceContinuationDecision::RequiresAggregateNoContinuation
}

fn publish_reachability(
    value: WorkReachability,
) -> Result<ReachabilityFact, EndpointAnalysisError> {
    match value {
        WorkReachability::Unresolved => Err(EndpointAnalysisError::UnresolvedFactAtValidation),
        WorkReachability::Unknown => Ok(ReachabilityFact::Unknown),
        WorkReachability::MayExecute => Ok(ReachabilityFact::MayExecute),
        WorkReachability::ProvenUnreachable(proof) => {
            Ok(ReachabilityFact::ProvenUnreachable(proof))
        }
    }
}

fn publish_continuation(
    value: WorkContinuation,
) -> Result<ContinuationFact, EndpointAnalysisError> {
    match value {
        WorkContinuation::Unresolved => Err(EndpointAnalysisError::UnresolvedFactAtValidation),
        WorkContinuation::Unknown => Ok(ContinuationFact::Unknown),
        WorkContinuation::MayContinue => Ok(ContinuationFact::MayContinue),
        WorkContinuation::ProvenNoContinuation(proof) => {
            Ok(ContinuationFact::ProvenNoContinuation(proof))
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum EndpointDerivationRule {
    BaseWitness(EndpointWitnessId),
    SequenceSuffixUnreachable(StableEndpointCoordinate),
    ChoiceNoContinuation(StableEndpointCoordinate),
    RegionUnreachable(StableEndpointCoordinate),
    CallPropagation(StableEndpointCoordinate),
    ControlPropagation {
        equation: StableEndpointCoordinate,
        outcome: StableControlOutcomeIdentity,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointSupportHyperedge {
    conclusion: EndpointConclusionKey,
    derivation: EndpointDerivationRule,
    premises: Box<[EndpointConclusionKey]>,
}

impl EndpointSupportHyperedge {
    fn canonical_bytes(
        &self,
        witnesses: &EndpointWitnessRegistry,
    ) -> Result<Box<[u8]>, EndpointAnalysisError> {
        let mut bytes = Vec::new();
        put_bytes(&mut bytes, SUPPORT_EDGE_DOMAIN)?;
        bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        put_bytes(&mut bytes, &self.conclusion.canonical_bytes()?)?;
        encode_derivation(&mut bytes, &self.derivation, witnesses)?;
        put_len(&mut bytes, self.premises.len())?;
        for premise in self.premises.iter() {
            put_bytes(&mut bytes, &premise.canonical_bytes()?)?;
        }
        Ok(bytes.into_boxed_slice())
    }

    fn validate(&self, witnesses: &EndpointWitnessRegistry) -> Result<(), EndpointAnalysisError> {
        match &self.derivation {
            EndpointDerivationRule::BaseWitness(witness) => {
                if !self.premises.is_empty() {
                    return Err(EndpointAnalysisError::SupportArityMismatch);
                }
                let witness = witnesses
                    .get(*witness)
                    .ok_or(EndpointAnalysisError::MissingWitness(*witness))?;
                if witness.conclusion != self.conclusion {
                    return Err(EndpointAnalysisError::WitnessConclusionMismatch);
                }
            }
            EndpointDerivationRule::SequenceSuffixUnreachable(_)
            | EndpointDerivationRule::CallPropagation(_)
            | EndpointDerivationRule::ControlPropagation { .. } => {
                if self.premises.len() != 1 {
                    return Err(EndpointAnalysisError::SupportArityMismatch);
                }
            }
            EndpointDerivationRule::ChoiceNoContinuation(_)
            | EndpointDerivationRule::RegionUnreachable(_) => {
                if self.premises.is_empty() {
                    return Err(EndpointAnalysisError::IncompleteAggregateSupport);
                }
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct EndpointSupportHypergraph {
    profile_fingerprint: EndpointFingerprint,
    profile_bytes: Box<[u8]>,
    source: EndpointSourceAuthorityIdentity,
    edges: Box<[EndpointSupportHyperedge]>,
    edge_bytes: Box<[Box<[u8]>]>,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

impl EndpointSupportHypergraph {
    fn seal(
        profile: &EndpointSemanticsProfileIdentity,
        source: &EndpointSourceAuthorityIdentity,
        witnesses: &EndpointWitnessRegistry,
        edges: Vec<EndpointSupportHyperedge>,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<Self, EndpointAnalysisError> {
        if witnesses.profile.canonical_bytes != profile.canonical_bytes
            || witnesses.profile.fingerprint != profile.fingerprint
            || witnesses.source != *source
        {
            return Err(EndpointAnalysisError::ForeignSupportAuthority);
        }
        meter.charge(EndpointResource::SupportHyperedges, edges.len())?;
        let mut keyed = Vec::with_capacity(edges.len());
        for edge in edges {
            edge.validate(witnesses)?;
            meter.charge(EndpointResource::SupportPremiseEdges, edge.premises.len())?;
            meter.charge(EndpointResource::SupportConstructionWork, 1)?;
            keyed.push((edge.canonical_bytes(witnesses)?, edge));
        }
        keyed.sort_by(|left, right| left.0.cmp(&right.0));
        if keyed.windows(2).any(|pair| pair[0].0 == pair[1].0) {
            return Err(EndpointAnalysisError::DuplicateSupportEdge);
        }
        let mut canonical = Vec::new();
        put_bytes(&mut canonical, SUPPORT_GRAPH_DOMAIN)?;
        canonical.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        put_bytes(&mut canonical, &profile.canonical_bytes)?;
        put_bytes(&mut canonical, source.canonical_bytes())?;
        put_len(&mut canonical, keyed.len())?;
        let mut sealed_edges = Vec::with_capacity(keyed.len());
        let mut edge_bytes = Vec::with_capacity(keyed.len());
        for (bytes, edge) in keyed {
            put_bytes(&mut canonical, &bytes)?;
            edge_bytes.push(bytes);
            sealed_edges.push(edge);
        }
        let fingerprint = stable_fingerprint(SUPPORT_GRAPH_DOMAIN, &canonical);
        Ok(Self {
            profile_fingerprint: profile.fingerprint,
            profile_bytes: profile.canonical_bytes.clone(),
            source: source.clone(),
            edges: sealed_edges.into_boxed_slice(),
            edge_bytes: edge_bytes.into_boxed_slice(),
            canonical_bytes: canonical.into_boxed_slice(),
            fingerprint,
        })
    }

    fn edges_for<'a>(
        &'a self,
        conclusion: &'a EndpointConclusionKey,
    ) -> impl Iterator<Item = &'a EndpointSupportHyperedge> + 'a {
        self.edges
            .iter()
            .filter(move |edge| &edge.conclusion == conclusion)
    }

    fn validate(
        &self,
        profile: &EndpointSemanticsProfileIdentity,
        source: &EndpointSourceAuthorityIdentity,
        witnesses: &EndpointWitnessRegistry,
    ) -> Result<(), EndpointAnalysisError> {
        let rebuilt = Self::seal(
            profile,
            source,
            witnesses,
            self.edges.to_vec(),
            &mut EndpointBudgetMeter::new(EndpointAnalysisBudgets::default()),
        )?;
        if !collision_checked_equal(
            self.fingerprint,
            &self.canonical_bytes,
            rebuilt.fingerprint,
            &rebuilt.canonical_bytes,
        )? || self.edge_bytes != rebuilt.edge_bytes
            || self.profile_fingerprint != rebuilt.profile_fingerprint
            || self.profile_bytes != rebuilt.profile_bytes
            || self.source != rebuilt.source
        {
            return Err(EndpointAnalysisError::SupportReconstructionMismatch);
        }
        Ok(())
    }
}

fn encode_derivation(
    bytes: &mut Vec<u8>,
    derivation: &EndpointDerivationRule,
    witnesses: &EndpointWitnessRegistry,
) -> Result<(), EndpointAnalysisError> {
    match derivation {
        EndpointDerivationRule::BaseWitness(id) => {
            bytes.push(0x01);
            let witness = witnesses
                .get(*id)
                .ok_or(EndpointAnalysisError::MissingWitness(*id))?;
            put_bytes(bytes, &witness.canonical_bytes()?)?;
        }
        EndpointDerivationRule::SequenceSuffixUnreachable(coordinate) => {
            bytes.push(0x02);
            put_coordinate(bytes, coordinate)?;
        }
        EndpointDerivationRule::ChoiceNoContinuation(coordinate) => {
            bytes.push(0x03);
            put_coordinate(bytes, coordinate)?;
        }
        EndpointDerivationRule::RegionUnreachable(coordinate) => {
            bytes.push(0x04);
            put_coordinate(bytes, coordinate)?;
        }
        EndpointDerivationRule::CallPropagation(coordinate) => {
            bytes.push(0x05);
            put_coordinate(bytes, coordinate)?;
        }
        EndpointDerivationRule::ControlPropagation { equation, outcome } => {
            bytes.push(0x06);
            put_coordinate(bytes, equation)?;
            put_bytes(bytes, outcome.canonical_bytes())?;
        }
    }
    Ok(())
}

const PROOF_NODE_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.proof-node";
const PROOF_ROOT_DOMAIN: &[u8] = b"loom.effect-audit.ea3e.proof-root";

#[derive(Clone, Debug)]
struct PartialProofNode {
    conclusion: EndpointConclusionKey,
    derivation: EndpointDerivationRule,
    premises: Vec<Option<usize>>,
}

#[derive(Clone, Debug)]
struct PendingProofOccurrence {
    parent: Option<(usize, usize)>,
    conclusion: EndpointConclusionKey,
    path: BTreeSet<EndpointConclusionKey>,
}

#[derive(Clone, Debug)]
struct PartialProofCandidate {
    nodes: Vec<PartialProofNode>,
    pending: Vec<PendingProofOccurrence>,
    root: Option<usize>,
}

#[derive(Clone, Debug)]
struct CanonicalCandidateNode {
    conclusion: EndpointConclusionKey,
    derivation: EndpointDerivationRule,
    premises: Box<[usize]>,
    height: usize,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointProofRank {
    derivation_height: usize,
    canonical_proof_node_count: usize,
    complete_canonical_proof_bytes: Box<[u8]>,
}

impl Ord for EndpointProofRank {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.derivation_height
            .cmp(&other.derivation_height)
            .then_with(|| {
                self.canonical_proof_node_count
                    .cmp(&other.canonical_proof_node_count)
            })
            .then_with(|| {
                self.complete_canonical_proof_bytes
                    .cmp(&other.complete_canonical_proof_bytes)
            })
    }
}

impl PartialOrd for EndpointProofRank {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug)]
struct CanonicalProofCandidate {
    root: usize,
    nodes: Vec<CanonicalCandidateNode>,
    rank: EndpointProofRank,
}

#[derive(Clone, Debug)]
struct EndpointProofNode {
    conclusion: EndpointConclusionKey,
    derivation: EndpointDerivationRule,
    premises: Box<[EndpointProofId]>,
    height: usize,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug)]
struct EndpointProofArena {
    records: PrimaryMap<EndpointProofId, EndpointProofNode>,
    root: EndpointProofId,
    rank: EndpointProofRank,
}

impl EndpointProofArena {
    fn select(
        root: &EndpointConclusionKey,
        graph: &EndpointSupportHypergraph,
        witnesses: &EndpointWitnessRegistry,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<Self, EndpointAnalysisError> {
        let selected = select_canonical_candidate(root, graph, witnesses, meter)?;
        let mut sorted = (0..selected.nodes.len()).collect::<Vec<_>>();
        sorted.sort_by(|left, right| {
            selected.nodes[*left]
                .canonical_bytes
                .cmp(&selected.nodes[*right].canonical_bytes)
        });
        let mut old_to_new = vec![None; selected.nodes.len()];
        for (ordinal, old) in sorted.iter().copied().enumerate() {
            old_to_new[old] = Some(EndpointProofId::new(ordinal));
        }
        let mut records = PrimaryMap::new();
        for old in sorted {
            let node = &selected.nodes[old];
            let premises = node
                .premises
                .iter()
                .map(|premise| {
                    old_to_new[*premise].ok_or(EndpointAnalysisError::ProofReconstructionMismatch)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let id = records.push(EndpointProofNode {
                conclusion: node.conclusion.clone(),
                derivation: node.derivation.clone(),
                premises: premises.into_boxed_slice(),
                height: node.height,
                canonical_bytes: node.canonical_bytes.clone(),
                fingerprint: node.fingerprint,
            });
            if Some(id) != old_to_new[old] {
                return Err(EndpointAnalysisError::ProofReconstructionMismatch);
            }
        }
        let proof_root =
            old_to_new[selected.root].ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
        let arena = Self {
            records,
            root: proof_root,
            rank: selected.rank,
        };
        arena.validate(root, graph, witnesses, meter)?;
        Ok(arena)
    }

    fn validate(
        &self,
        expected_root: &EndpointConclusionKey,
        graph: &EndpointSupportHypergraph,
        witnesses: &EndpointWitnessRegistry,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<(), EndpointAnalysisError> {
        let root = self
            .records
            .get(self.root)
            .ok_or(EndpointAnalysisError::MissingProofNode(self.root))?;
        if &root.conclusion != expected_root {
            return Err(EndpointAnalysisError::ProofConclusionMismatch);
        }

        let mut reconstructed = vec![None::<CanonicalCandidateNode>; self.records.len()];
        let mut remaining = self.records.len();
        while remaining > 0 {
            let mut progress = false;
            for (id, node) in self.records.iter() {
                meter.charge(EndpointResource::ProofReconstructionWork, 1)?;
                if reconstructed[id.index()].is_some() {
                    continue;
                }
                let premise_indexes = node
                    .premises
                    .iter()
                    .map(|premise| {
                        self.records
                            .get(*premise)
                            .ok_or(EndpointAnalysisError::MissingProofNode(*premise))?;
                        reconstructed[premise.index()]
                            .as_ref()
                            .map(|_| premise.index())
                            .ok_or(EndpointAnalysisError::ProofPremiseNotReady)
                    })
                    .collect::<Result<Vec<_>, _>>();
                let Ok(premise_indexes) = premise_indexes else {
                    continue;
                };
                let premise_nodes = premise_indexes
                    .iter()
                    .map(|index| {
                        reconstructed[*index]
                            .as_ref()
                            .expect("premise readiness was checked")
                    })
                    .collect::<Vec<_>>();
                let height = proof_height(&node.derivation, &premise_nodes)?;
                if height != node.height
                    || premise_nodes.iter().any(|premise| premise.height >= height)
                {
                    return Err(EndpointAnalysisError::ProofHeightMismatch);
                }
                let bytes = encode_proof_node(
                    &node.conclusion,
                    &node.derivation,
                    &premise_nodes,
                    witnesses,
                )?;
                let fingerprint = stable_fingerprint(PROOF_NODE_DOMAIN, &bytes);
                if !collision_checked_equal(
                    node.fingerprint,
                    &node.canonical_bytes,
                    fingerprint,
                    &bytes,
                )? {
                    return Err(EndpointAnalysisError::ProofReconstructionMismatch);
                }
                let support = EndpointSupportHyperedge {
                    conclusion: node.conclusion.clone(),
                    derivation: node.derivation.clone(),
                    premises: premise_nodes
                        .iter()
                        .map(|premise| premise.conclusion.clone())
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                };
                let support_bytes = support.canonical_bytes(witnesses)?;
                if !graph
                    .edge_bytes
                    .iter()
                    .any(|edge| edge.as_ref() == support_bytes.as_ref())
                {
                    return Err(EndpointAnalysisError::UnsupportedProofNode);
                }
                reconstructed[id.index()] = Some(CanonicalCandidateNode {
                    conclusion: node.conclusion.clone(),
                    derivation: node.derivation.clone(),
                    premises: premise_indexes.into_boxed_slice(),
                    height,
                    canonical_bytes: bytes.into_boxed_slice(),
                    fingerprint,
                });
                remaining -= 1;
                progress = true;
            }
            if !progress {
                return Err(EndpointAnalysisError::CyclicProofGraph);
            }
        }

        validate_simple_paths(self, witnesses, meter)?;
        let canonical_nodes = reconstructed
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
        let reconstructed_candidate = candidate_from_canonical_nodes(
            self.root.index(),
            canonical_nodes,
            &graph.profile_bytes,
            &graph.source,
            meter,
        )?;
        if reconstructed_candidate.rank != self.rank {
            return Err(EndpointAnalysisError::ProofRankMismatch);
        }
        let independent = select_canonical_candidate(expected_root, graph, witnesses, meter)?;
        if independent.rank != self.rank {
            return Err(EndpointAnalysisError::NonminimalProofSelection);
        }
        Ok(())
    }
}

fn select_canonical_candidate(
    root: &EndpointConclusionKey,
    graph: &EndpointSupportHypergraph,
    witnesses: &EndpointWitnessRegistry,
    meter: &mut EndpointBudgetMeter,
) -> Result<CanonicalProofCandidate, EndpointAnalysisError> {
    let initial = PartialProofCandidate {
        nodes: Vec::new(),
        pending: vec![PendingProofOccurrence {
            parent: None,
            conclusion: root.clone(),
            path: BTreeSet::new(),
        }],
        root: None,
    };
    let mut worklist = vec![initial];
    let mut minimum: Option<CanonicalProofCandidate> = None;
    while let Some(mut partial) = worklist.pop() {
        meter.charge(EndpointResource::SimpleProofExtractionWork, 1)?;
        let Some(pending) = partial.pending.pop() else {
            meter.charge(EndpointResource::GlobalMinimizationCombinations, 1)?;
            let candidate = canonicalize_partial(&partial, graph, witnesses, meter)?;
            if minimum
                .as_ref()
                .is_none_or(|current| candidate.rank < current.rank)
            {
                minimum = Some(candidate);
            }
            continue;
        };
        if pending.path.contains(&pending.conclusion) {
            continue;
        }
        let mut edges = graph.edges_for(&pending.conclusion).collect::<Vec<_>>();
        edges.sort_by(|left, right| {
            left.canonical_bytes(witnesses)
                .expect("sealed support edge is encodable")
                .cmp(
                    &right
                        .canonical_bytes(witnesses)
                        .expect("sealed support edge is encodable"),
                )
        });
        for edge in edges.into_iter().rev() {
            let mut branch = partial.clone();
            let node_index = branch.nodes.len();
            branch.nodes.push(PartialProofNode {
                conclusion: edge.conclusion.clone(),
                derivation: edge.derivation.clone(),
                premises: vec![None; edge.premises.len()],
            });
            match pending.parent {
                None => {
                    if branch.root.replace(node_index).is_some() {
                        return Err(EndpointAnalysisError::ProofReconstructionMismatch);
                    }
                }
                Some((parent, slot)) => {
                    let destination = branch
                        .nodes
                        .get_mut(parent)
                        .and_then(|node| node.premises.get_mut(slot))
                        .ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
                    if destination.replace(node_index).is_some() {
                        return Err(EndpointAnalysisError::ProofReconstructionMismatch);
                    }
                }
            }
            let mut child_path = pending.path.clone();
            child_path.insert(pending.conclusion.clone());
            for (slot, premise) in edge.premises.iter().enumerate().rev() {
                branch.pending.push(PendingProofOccurrence {
                    parent: Some((node_index, slot)),
                    conclusion: premise.clone(),
                    path: child_path.clone(),
                });
            }
            worklist.push(branch);
        }
    }
    minimum.ok_or(EndpointAnalysisError::NoProofCandidate)
}

fn canonicalize_partial(
    partial: &PartialProofCandidate,
    graph: &EndpointSupportHypergraph,
    witnesses: &EndpointWitnessRegistry,
    meter: &mut EndpointBudgetMeter,
) -> Result<CanonicalProofCandidate, EndpointAnalysisError> {
    if partial.pending.len() != 0 {
        return Err(EndpointAnalysisError::ProofReconstructionMismatch);
    }
    let root = partial
        .root
        .ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
    let mut raw_to_canonical = vec![None::<usize>; partial.nodes.len()];
    let mut by_content = BTreeMap::<Box<[u8]>, usize>::new();
    let mut canonical_nodes = Vec::<CanonicalCandidateNode>::new();
    for raw_index in (0..partial.nodes.len()).rev() {
        meter.charge(EndpointResource::ProofInterningWork, 1)?;
        let raw = &partial.nodes[raw_index];
        let premise_indexes = raw
            .premises
            .iter()
            .map(|premise| {
                let raw_premise = premise.ok_or(EndpointAnalysisError::MissingProofPremise)?;
                raw_to_canonical[raw_premise].ok_or(EndpointAnalysisError::ProofPremiseNotReady)
            })
            .collect::<Result<Vec<_>, _>>()?;
        let premise_nodes = premise_indexes
            .iter()
            .map(|index| &canonical_nodes[*index])
            .collect::<Vec<_>>();
        let height = proof_height(&raw.derivation, &premise_nodes)?;
        let bytes = encode_proof_node(&raw.conclusion, &raw.derivation, &premise_nodes, witnesses)?
            .into_boxed_slice();
        if let Some(existing) = by_content.get(&bytes).copied() {
            raw_to_canonical[raw_index] = Some(existing);
            continue;
        }
        meter.charge(EndpointResource::ProofNodes, 1)?;
        meter.charge(EndpointResource::ProofPremiseEdges, premise_indexes.len())?;
        meter.charge(EndpointResource::CanonicalProofBytes, bytes.len())?;
        let index = canonical_nodes.len();
        let fingerprint = stable_fingerprint(PROOF_NODE_DOMAIN, &bytes);
        by_content.insert(bytes.clone(), index);
        canonical_nodes.push(CanonicalCandidateNode {
            conclusion: raw.conclusion.clone(),
            derivation: raw.derivation.clone(),
            premises: premise_indexes.into_boxed_slice(),
            height,
            canonical_bytes: bytes,
            fingerprint,
        });
        raw_to_canonical[raw_index] = Some(index);
    }
    let root = raw_to_canonical[root].ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
    candidate_from_canonical_nodes(
        root,
        canonical_nodes,
        &graph.profile_bytes,
        &graph.source,
        meter,
    )
}

fn candidate_from_canonical_nodes(
    root: usize,
    nodes: Vec<CanonicalCandidateNode>,
    profile_bytes: &[u8],
    source: &EndpointSourceAuthorityIdentity,
    meter: &mut EndpointBudgetMeter,
) -> Result<CanonicalProofCandidate, EndpointAnalysisError> {
    let root_node = nodes
        .get(root)
        .ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
    let mut reachable = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(index) = pending.pop() {
        meter.charge(EndpointResource::ProofReconstructionWork, 1)?;
        if !reachable.insert(index) {
            continue;
        }
        let node = nodes
            .get(index)
            .ok_or(EndpointAnalysisError::ProofReconstructionMismatch)?;
        pending.extend(node.premises.iter().copied());
    }
    let mut bytes = Vec::new();
    put_bytes(&mut bytes, PROOF_ROOT_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_bytes(&mut bytes, profile_bytes)?;
    put_bytes(&mut bytes, source.canonical_bytes())?;
    put_len(&mut bytes, root_node.height)?;
    put_len(&mut bytes, reachable.len())?;
    put_bytes(&mut bytes, &root_node.canonical_bytes)?;
    meter.charge(EndpointResource::CanonicalProofBytes, bytes.len())?;
    Ok(CanonicalProofCandidate {
        root,
        rank: EndpointProofRank {
            derivation_height: root_node.height,
            canonical_proof_node_count: reachable.len(),
            complete_canonical_proof_bytes: bytes.into_boxed_slice(),
        },
        nodes,
    })
}

fn proof_height(
    derivation: &EndpointDerivationRule,
    premises: &[&CanonicalCandidateNode],
) -> Result<usize, EndpointAnalysisError> {
    match derivation {
        EndpointDerivationRule::BaseWitness(_) => {
            if !premises.is_empty() {
                return Err(EndpointAnalysisError::SupportArityMismatch);
            }
            Ok(0)
        }
        _ => premises
            .iter()
            .map(|premise| premise.height)
            .max()
            .ok_or(EndpointAnalysisError::MissingProofPremise)?
            .checked_add(1)
            .ok_or(EndpointAnalysisError::ProofHeightOverflow),
    }
}

fn encode_proof_node(
    conclusion: &EndpointConclusionKey,
    derivation: &EndpointDerivationRule,
    premises: &[&CanonicalCandidateNode],
    witnesses: &EndpointWitnessRegistry,
) -> Result<Vec<u8>, EndpointAnalysisError> {
    let mut bytes = Vec::new();
    put_bytes(&mut bytes, PROOF_NODE_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_bytes(&mut bytes, &conclusion.canonical_bytes()?)?;
    encode_derivation(&mut bytes, derivation, witnesses)?;
    put_len(&mut bytes, premises.len())?;
    for premise in premises {
        put_bytes(&mut bytes, &premise.canonical_bytes)?;
    }
    Ok(bytes)
}

fn validate_simple_paths(
    arena: &EndpointProofArena,
    witnesses: &EndpointWitnessRegistry,
    meter: &mut EndpointBudgetMeter,
) -> Result<(), EndpointAnalysisError> {
    let mut pending = vec![(arena.root, BTreeSet::<EndpointConclusionKey>::new())];
    while let Some((id, mut path)) = pending.pop() {
        meter.charge(EndpointResource::ProofReconstructionWork, 1)?;
        let node = arena
            .records
            .get(id)
            .ok_or(EndpointAnalysisError::MissingProofNode(id))?;
        if !path.insert(node.conclusion.clone()) {
            return Err(EndpointAnalysisError::RepeatedConclusionOnProofPath);
        }
        if let EndpointDerivationRule::BaseWitness(witness) = node.derivation {
            let witness = witnesses
                .get(witness)
                .ok_or(EndpointAnalysisError::MissingWitness(witness))?;
            if witness.conclusion != node.conclusion {
                return Err(EndpointAnalysisError::WitnessConclusionMismatch);
            }
        }
        for premise in node.premises.iter().rev() {
            pending.push((*premise, path.clone()));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct EndpointOutcomeExprId(u32);
entity_impl!(EndpointOutcomeExprId, "endpoint-outcome");

#[derive(Clone, Debug, PartialEq, Eq)]
enum EndpointOutcome {
    NormalReturn,
    RecoverableFailure(crate::compiler::effect_audit::RecoverableFailureIdentity),
    ProcessFatal {
        fatal: FatalEndpointIdentity,
        proof: EndpointProofId,
    },
    ProvenDivergence {
        proof: EndpointProofId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EndpointOutcomeExpr {
    Empty,
    Outcome(EndpointOutcome),
    Seq(Box<[EndpointOutcomeExprId]>),
    Choice {
        region: StableEndpointCoordinate,
        arms: Box<[EndpointOutcomeExprId]>,
    },
    Repeat(EndpointOutcomeExprId),
    CallableEquation(StableEndpointCoordinate),
    ControlEquation(StableEndpointCoordinate),
    Unknown,
}

#[derive(Clone, Debug, Default)]
struct EndpointOutcomeArena {
    records: PrimaryMap<EndpointOutcomeExprId, EndpointOutcomeExpr>,
}

impl EndpointOutcomeArena {
    fn push(
        &mut self,
        value: EndpointOutcomeExpr,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<EndpointOutcomeExprId, EndpointAnalysisError> {
        meter.charge(EndpointResource::EndpointOutcomeRecords, 1)?;
        Ok(self.records.push(value))
    }

    fn validate(
        &self,
        proofs: Option<&EndpointProofArena>,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<(), EndpointAnalysisError> {
        let mut resolved = vec![false; self.records.len()];
        let mut remaining = self.records.len();
        while remaining > 0 {
            let mut progress = false;
            for (id, expression) in self.records.iter() {
                meter.charge(EndpointResource::ProofReconstructionWork, 1)?;
                if resolved[id.index()] {
                    continue;
                }
                let children = outcome_children(expression);
                if children
                    .iter()
                    .any(|child| self.records.get(*child).is_none() || !resolved[child.index()])
                {
                    continue;
                }
                match expression {
                    EndpointOutcomeExpr::Outcome(EndpointOutcome::ProcessFatal {
                        fatal: _,
                        proof,
                    })
                    | EndpointOutcomeExpr::Outcome(EndpointOutcome::ProvenDivergence { proof }) => {
                        if proofs.and_then(|arena| arena.records.get(*proof)).is_none() {
                            return Err(EndpointAnalysisError::MissingOutcomeProof(*proof));
                        }
                    }
                    EndpointOutcomeExpr::Choice { arms, .. } if arms.is_empty() => {
                        return Err(EndpointAnalysisError::EmptyOutcomeChoice);
                    }
                    _ => {}
                }
                resolved[id.index()] = true;
                remaining -= 1;
                progress = true;
            }
            if !progress {
                return Err(EndpointAnalysisError::CyclicEndpointOutcome);
            }
        }
        Ok(())
    }
}

fn outcome_children(expression: &EndpointOutcomeExpr) -> Vec<EndpointOutcomeExprId> {
    match expression {
        EndpointOutcomeExpr::Seq(children) => children.to_vec(),
        EndpointOutcomeExpr::Choice { arms, .. } => arms.to_vec(),
        EndpointOutcomeExpr::Repeat(child) => vec![*child],
        EndpointOutcomeExpr::Empty
        | EndpointOutcomeExpr::Outcome(_)
        | EndpointOutcomeExpr::CallableEquation(_)
        | EndpointOutcomeExpr::ControlEquation(_)
        | EndpointOutcomeExpr::Unknown => Vec::new(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ea3dRouteIdentity {
    PassThrough,
    ControlBearing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea3dSemanticSnapshot {
    route: Ea3dRouteIdentity,
    source_topology_bytes: Box<[u8]>,
    source_definition_identities: Box<[Box<[u8]>]>,
    source_node_count: usize,
    structural_definitions: Box<
        [(
            crate::pcg::ids::DefId,
            crate::compiler::effect_structure::OperationalOccurrenceExpr,
        )],
    >,
    structural_occurrence_count: usize,
    structural_maximum_depth: usize,
    structural_path_ordinal_count: usize,
    structural_construction_work: usize,
    scc_records: Box<
        [(
            crate::compiler::effect_scc::OperationalSccId,
            crate::compiler::effect_scc::CanonicalOperationalSccRecord,
        )],
    >,
    scc_condensation_dependencies:
        Box<[crate::compiler::effect_scc::CanonicalCondensationDependency]>,
    scc_resolution_order: Box<[crate::compiler::effect_scc::OperationalSccId]>,
    resolved_expressions: Box<
        [(
            super::ResolvedOperationalExprId,
            super::ResolvedOperationalExprNode,
        )],
    >,
    definition_summaries: Box<
        [(
            super::DefinitionOperationalSummaryId,
            super::DefinitionOperationalSummary,
        )],
    >,
    summaries_by_definition: Box<
        [(
            crate::pcg::ids::DefId,
            Option<super::DefinitionOperationalSummaryId>,
        )],
    >,
    protocol_bounds: Box<
        [(
            super::ProtocolOperationalBoundId,
            super::ProtocolOperationalBound,
        )],
    >,
    protocol_bounds_by_protocol: Box<
        [(
            crate::pcg::ids::CallableEntrySignatureId,
            Option<super::ProtocolOperationalBoundId>,
        )],
    >,
    equation_sets: Box<
        [(
            super::OperationalSccEquationSetId,
            super::OperationalSccEquationSet,
        )],
    >,
    equation_sets_by_scc: Box<
        [(
            crate::compiler::effect_scc::OperationalSccId,
            Option<super::OperationalSccEquationSetId>,
        )],
    >,
    internal_dependencies: Box<[super::InternalOperationalDependency]>,
    external_dependencies: Box<[super::ExternalOperationalDependency]>,
    protocol_dependencies: Box<[super::ProtocolOperationalDependency]>,
    may_failure_by_definition: Box<
        [(
            crate::pcg::ids::DefId,
            Option<super::DefinitionMayFailureIndex>,
        )],
    >,
    pending_bound_checks: Box<[super::PendingOperationalBoundCheck]>,
    pending_bound_obligations: Box<[super::PendingOperationalBoundObligation]>,
    control_dependencies:
        Box<[crate::compiler::effect_preparation::effect_control::CurrentControlManifest]>,
    bounds_finalization_count: u8,
    readiness_definition_summaries: usize,
    readiness_control_equations: usize,
    readiness_pending_obligations: usize,
}

#[derive(Clone, Debug)]
struct EndpointSourceBinding {
    identity: EndpointSourceAuthorityIdentity,
    snapshot: Ea3dSemanticSnapshot,
    // Clones share the optional acceleration state; canonical authority does
    // not contain it, and independent topology reconstruction reads no memo.
    coordinate_prefix_cache: Arc<CoordinatePrefixCache>,
}

impl EndpointSourceBinding {
    fn capture(
        source: &super::Ea3dReadyOperationalProgram,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<Self, EndpointAnalysisError> {
        validate_retained_ea3d(source, meter)?;
        let snapshot = reconstruct_ea3d_snapshot(source, meter)?;
        let identity = source_identity(&snapshot)?;
        let coordinate_prefix_cache = Arc::new(CoordinatePrefixCache::new(
            identity.shared_canonical_bytes(),
        ));
        Ok(Self {
            identity,
            snapshot,
            coordinate_prefix_cache,
        })
    }

    fn validate(
        &self,
        source: &super::Ea3dReadyOperationalProgram,
        meter: &mut EndpointBudgetMeter,
    ) -> Result<(), EndpointAnalysisError> {
        validate_retained_ea3d(source, meter)?;
        let reconstructed = reconstruct_ea3d_snapshot(source, meter)?;
        let reconstructed_identity = source_identity(&reconstructed)?;
        if !collision_checked_equal(
            self.identity.fingerprint(),
            self.identity.canonical_bytes(),
            reconstructed_identity.fingerprint(),
            reconstructed_identity.canonical_bytes(),
        )? || self.snapshot != reconstructed
        {
            return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
        }
        Ok(())
    }
}

fn source_identity(
    snapshot: &Ea3dSemanticSnapshot,
) -> Result<EndpointSourceAuthorityIdentity, EndpointAnalysisError> {
    let mut bytes = Vec::new();
    put_bytes(&mut bytes, SOURCE_BINDING_DOMAIN)?;
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    bytes.push(match snapshot.route {
        Ea3dRouteIdentity::PassThrough => 0x01,
        Ea3dRouteIdentity::ControlBearing => 0x02,
    });
    put_bytes(&mut bytes, &snapshot.source_topology_bytes)?;
    let mut definition_identities = snapshot.source_definition_identities.to_vec();
    definition_identities.sort();
    if definition_identities
        .windows(2)
        .any(|pair| pair[0] == pair[1])
    {
        return Err(EndpointAnalysisError::DuplicateStableEndpointCoordinate);
    }
    put_len(&mut bytes, definition_identities.len())?;
    for identity in definition_identities.iter() {
        put_bytes(&mut bytes, identity)?;
    }
    put_len(&mut bytes, snapshot.resolved_expressions.len())?;
    put_len(&mut bytes, snapshot.definition_summaries.len())?;
    put_len(&mut bytes, snapshot.equation_sets.len())?;
    put_len(&mut bytes, snapshot.control_dependencies.len())?;
    put_len(&mut bytes, snapshot.pending_bound_obligations.len())?;
    EndpointSourceAuthorityIdentity::from_payload(&bytes)
}

fn validate_retained_ea3d(
    source: &super::Ea3dReadyOperationalProgram,
    meter: &mut EndpointBudgetMeter,
) -> Result<(), EndpointAnalysisError> {
    meter.charge(EndpointResource::ExactProductionIdentityWork, 1)?;
    match &source.authority {
        super::Ea3dResolvedAuthority::PassThrough(ready) => {
            if !source.is_pass_through() {
                return Err(EndpointAnalysisError::Ea3dRouteMismatch);
            }
            ready
                .prepared
                .validate_control_freedom()
                .map_err(|_| EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
            ready
                .prepared
                .bounds()
                .validate_source(ready.prepared.source())
                .map_err(|_| EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
            ready
                .prepared
                .scc()
                .validate_against(ready.prepared.source())
                .map_err(|_| EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
        }
        super::Ea3dResolvedAuthority::ControlBearing(ready) => {
            if source.is_pass_through() {
                return Err(EndpointAnalysisError::Ea3dRouteMismatch);
            }
            ready
                .control
                .bounds()
                .validate_source(ready.control.source())
                .map_err(|_| EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
            ready
                .control
                .scc()
                .validate_against(ready.control.source())
                .map_err(|_| EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
            for manifest in ready.resolved.control_dependencies.iter() {
                meter.charge(EndpointResource::ExactProductionIdentityWork, 1)?;
                if ready
                    .control
                    .current_control_manifest(manifest.equation())
                    .as_ref()
                    != Ok(manifest)
                {
                    return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
                }
            }
        }
    }
    let resolved = source.resolved();
    if resolved.scc_authority.is_none()
        || source.definition_summary_count() != resolved.summaries.len()
        || source.control_equation_count() != resolved.control_dependencies.len()
        || source.pending_obligation_count() != resolved.pending_operational_bound_obligations.len()
        || source.control_dependency_count() != resolved.control_dependencies.len()
    {
        return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
    }
    Ok(())
}

fn reconstruct_ea3d_snapshot(
    source: &super::Ea3dReadyOperationalProgram,
    meter: &mut EndpointBudgetMeter,
) -> Result<Ea3dSemanticSnapshot, EndpointAnalysisError> {
    let (route, materialized, structural, scc, bounds_finalization_count) = match &source.authority
    {
        super::Ea3dResolvedAuthority::PassThrough(ready) => (
            Ea3dRouteIdentity::PassThrough,
            ready.prepared.source(),
            ready.prepared.structural(),
            ready.prepared.scc(),
            ready.prepared.bounds().finalization_count(),
        ),
        super::Ea3dResolvedAuthority::ControlBearing(ready) => (
            Ea3dRouteIdentity::ControlBearing,
            ready.control.source(),
            ready.control.structural(),
            ready.control.scc(),
            ready.control.bounds().finalization_count(),
        ),
    };
    let module = materialized.module();
    let topology = materialized.callable_topology();
    let mut definition_identities = Vec::with_capacity(module.definitions.len());
    let mut structural_definitions = Vec::with_capacity(module.definitions.len());
    for (definition, _) in module.definitions.iter() {
        meter.charge(EndpointResource::ExactProductionIdentityWork, 1)?;
        let identity = topology
            .canonical_definition_identity(definition)
            .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
        definition_identities.push(identity.canonical_bytes().into());
        structural_definitions.push((
            definition,
            structural
                .definition(definition)
                .cloned()
                .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?,
        ));
    }
    let resolved = source.resolved();
    let resolved_scc = resolved
        .scc_authority
        .as_ref()
        .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
    if resolved_scc.source_topology_bytes() != scc.source_topology_bytes()
        || resolved_scc.records().len() != scc.records().len()
        || resolved_scc
            .records()
            .iter()
            .zip(scc.records().iter())
            .any(|(left, right)| left != right)
    {
        return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
    }
    let work = resolved
        .arena
        .len()
        .checked_add(resolved.summaries.len())
        .and_then(|value| value.checked_add(resolved.equation_sets.len()))
        .and_then(|value| value.checked_add(resolved.internal_dependencies.len()))
        .and_then(|value| value.checked_add(resolved.external_dependencies.len()))
        .and_then(|value| value.checked_add(resolved.protocol_dependencies.len()))
        .and_then(|value| value.checked_add(resolved.pending_operational_bound_checks.len()))
        .and_then(|value| value.checked_add(resolved.pending_operational_bound_obligations.len()))
        .and_then(|value| value.checked_add(resolved.control_dependencies.len()))
        .ok_or(EndpointAnalysisError::BudgetArithmeticOverflow(
            EndpointResource::ExactProductionIdentityWork,
        ))?;
    meter.charge(EndpointResource::ExactProductionIdentityWork, work)?;
    Ok(Ea3dSemanticSnapshot {
        route,
        source_topology_bytes: topology.canonical_bytes().into(),
        source_definition_identities: definition_identities.into_boxed_slice(),
        source_node_count: module.graph.nodes.len(),
        structural_definitions: structural_definitions.into_boxed_slice(),
        structural_occurrence_count: structural.occurrence_count(),
        structural_maximum_depth: structural.maximum_depth(),
        structural_path_ordinal_count: structural.path_ordinal_count(),
        structural_construction_work: structural.construction_work(),
        scc_records: scc
            .records()
            .iter()
            .map(|(id, value)| (id, value.clone()))
            .collect(),
        scc_condensation_dependencies: scc.condensation_dependencies().into(),
        scc_resolution_order: scc.sink_first_resolution_order().into(),
        resolved_expressions: resolved
            .arena
            .iter()
            .map(|(id, value)| (id, value.clone()))
            .collect(),
        definition_summaries: resolved
            .summaries
            .iter()
            .map(|(id, value)| (id, value.clone()))
            .collect(),
        summaries_by_definition: resolved
            .by_definition
            .iter()
            .map(|(id, value)| (id, *value))
            .collect(),
        protocol_bounds: resolved
            .bounds
            .records
            .iter()
            .map(|(id, value)| (id, value.clone()))
            .collect(),
        protocol_bounds_by_protocol: resolved
            .bounds
            .by_protocol
            .iter()
            .map(|(id, value)| (id, *value))
            .collect(),
        equation_sets: resolved
            .equation_sets
            .iter()
            .map(|(id, value)| (id, value.clone()))
            .collect(),
        equation_sets_by_scc: resolved
            .equation_set_by_scc
            .iter()
            .map(|(id, value)| (id, *value))
            .collect(),
        internal_dependencies: resolved.internal_dependencies.clone(),
        external_dependencies: resolved.external_dependencies.clone(),
        protocol_dependencies: resolved.protocol_dependencies.clone(),
        may_failure_by_definition: resolved
            .definition_may_failure_indexes
            .iter()
            .map(|(id, value)| (id, value.clone()))
            .collect(),
        pending_bound_checks: resolved.pending_operational_bound_checks.clone(),
        pending_bound_obligations: resolved.pending_operational_bound_obligations.clone(),
        control_dependencies: resolved.control_dependencies.clone(),
        bounds_finalization_count,
        readiness_definition_summaries: source.definition_summary_count(),
        readiness_control_equations: source.control_equation_count(),
        readiness_pending_obligations: source.pending_obligation_count(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ProductionEndpointCoordinateKind {
    Definition,
    ResolvedExpression,
    ControlEquation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CurrentArtifactEndpointIndex {
    // These typed IDs locate records in the retained snapshot only. Stable
    // endpoint, conclusion, support, and proof encodings never serialize them.
    Definition(crate::pcg::ids::DefId),
    ResolvedExpression(super::ResolvedOperationalExprId),
    ControlEquation(crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ConservativeEndpointCoordinate {
    kind: ProductionEndpointCoordinateKind,
    current_artifact_index: CurrentArtifactEndpointIndex,
    stable: StableEndpointCoordinate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointFactRecord {
    coordinate: ConservativeEndpointCoordinate,
    reachability: ReachabilityFact,
    continuation: ContinuationFact,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointFactTable {
    records: Box<[EndpointFactRecord]>,
}

impl EndpointFactTable {
    fn conservative(
        coordinates: &[ConservativeEndpointCoordinate],
        meter: &mut EndpointBudgetMeter,
    ) -> Result<Self, EndpointAnalysisError> {
        meter.charge(EndpointResource::ReachabilityRecords, coordinates.len())?;
        meter.charge(EndpointResource::ContinuationRecords, coordinates.len())?;
        let records = coordinates
            .iter()
            .cloned()
            .map(|coordinate| EndpointFactRecord {
                coordinate,
                reachability: ReachabilityFact::Unknown,
                continuation: ContinuationFact::Unknown,
            })
            .collect::<Vec<_>>();
        let table = Self {
            records: records.into_boxed_slice(),
        };
        table.validate(coordinates)?;
        Ok(table)
    }

    fn validate(
        &self,
        coordinates: &[ConservativeEndpointCoordinate],
    ) -> Result<(), EndpointAnalysisError> {
        if self.records.len() != coordinates.len()
            || self
                .records
                .iter()
                .zip(coordinates)
                .any(|(record, expected)| {
                    record.coordinate != *expected
                        || record.reachability != ReachabilityFact::Unknown
                        || record.continuation != ContinuationFact::Unknown
                })
        {
            return Err(EndpointAnalysisError::ConservativeFactReconstructionMismatch);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EndpointOutcomeRoot {
    coordinate: ConservativeEndpointCoordinate,
    expression: EndpointOutcomeExprId,
}

fn conservative_outcomes(
    coordinates: &[ConservativeEndpointCoordinate],
    meter: &mut EndpointBudgetMeter,
) -> Result<(EndpointOutcomeArena, Box<[EndpointOutcomeRoot]>), EndpointAnalysisError> {
    let mut arena = EndpointOutcomeArena::default();
    let mut roots = Vec::with_capacity(coordinates.len());
    for coordinate in coordinates.iter().cloned() {
        let expression = arena.push(EndpointOutcomeExpr::Unknown, meter)?;
        roots.push(EndpointOutcomeRoot {
            coordinate,
            expression,
        });
    }
    arena.validate(None, meter)?;
    Ok((arena, roots.into_boxed_slice()))
}

fn production_coordinates(
    binding: &EndpointSourceBinding,
) -> Result<Box<[ConservativeEndpointCoordinate]>, EndpointAnalysisError> {
    let mut coordinates = Vec::new();
    let definition_identities = stable_definition_identities(&binding.snapshot)?;
    for (definition, identity) in definition_identities.iter() {
        let mut payload = coordinate_header(binding, ProductionEndpointCoordinateKind::Definition)?;
        put_bytes(&mut payload.suffix, identity)?;
        coordinates.push(ConservativeEndpointCoordinate {
            kind: ProductionEndpointCoordinateKind::Definition,
            current_artifact_index: CurrentArtifactEndpointIndex::Definition(*definition),
            stable: StableEndpointCoordinate::from_shared_payload_with_cache(
                payload,
                Some(&binding.coordinate_prefix_cache),
            )?,
        });
    }
    let expression_access =
        stable_expression_access_paths(&binding.snapshot, &definition_identities)?;
    for (expression, paths) in expression_access {
        let mut payload = coordinate_header(
            binding,
            ProductionEndpointCoordinateKind::ResolvedExpression,
        )?;
        put_len(&mut payload.suffix, paths.len())?;
        for path in paths {
            put_bytes(&mut payload.suffix, &path)?;
        }
        coordinates.push(ConservativeEndpointCoordinate {
            kind: ProductionEndpointCoordinateKind::ResolvedExpression,
            current_artifact_index: CurrentArtifactEndpointIndex::ResolvedExpression(expression),
            stable: StableEndpointCoordinate::from_shared_payload_with_cache(
                payload,
                Some(&binding.coordinate_prefix_cache),
            )?,
        });
    }
    for manifest in binding.snapshot.control_dependencies.iter() {
        let mut payload =
            coordinate_header(binding, ProductionEndpointCoordinateKind::ControlEquation)?;
        encode_control_manifest_coordinate(&mut payload.suffix, manifest, &definition_identities)?;
        coordinates.push(ConservativeEndpointCoordinate {
            kind: ProductionEndpointCoordinateKind::ControlEquation,
            current_artifact_index: CurrentArtifactEndpointIndex::ControlEquation(
                manifest.equation(),
            ),
            stable: StableEndpointCoordinate::from_shared_payload_with_cache(
                payload,
                Some(&binding.coordinate_prefix_cache),
            )?,
        });
    }
    coordinates.sort_by(|left, right| left.stable.cmp(&right.stable));
    if coordinates
        .windows(2)
        .any(|pair| pair[0].stable == pair[1].stable)
    {
        return Err(EndpointAnalysisError::DuplicateStableEndpointCoordinate);
    }
    Ok(coordinates.into_boxed_slice())
}

/// The coordinate payload `ENDPOINT_COORDINATE_DOMAIN ‖ version ‖ framed
/// binding identity ‖ kind`, with the binding identity shared.
fn coordinate_header(
    binding: &EndpointSourceBinding,
    kind: ProductionEndpointCoordinateKind,
) -> Result<SharedCoordinatePayload, EndpointAnalysisError> {
    let mut prefix = Vec::new();
    put_bytes(&mut prefix, ENDPOINT_COORDINATE_DOMAIN)?;
    prefix.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_len(&mut prefix, binding.identity.canonical_bytes().len())?;
    let suffix = vec![match kind {
        ProductionEndpointCoordinateKind::Definition => 0x01,
        ProductionEndpointCoordinateKind::ResolvedExpression => 0x02,
        ProductionEndpointCoordinateKind::ControlEquation => 0x03,
    }];
    Ok(SharedCoordinatePayload {
        prefix,
        shared: binding.identity.shared_canonical_bytes(),
        suffix,
    })
}

fn stable_definition_identities(
    snapshot: &Ea3dSemanticSnapshot,
) -> Result<BTreeMap<crate::pcg::ids::DefId, Box<[u8]>>, EndpointAnalysisError> {
    let mut result = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (_, summary) in snapshot.definition_summaries.iter() {
        let identity: Box<[u8]> = summary.identity.canonical_bytes().into();
        if result
            .insert(summary.definition, identity.clone())
            .is_some()
            || !seen.insert(identity)
        {
            return Err(EndpointAnalysisError::DuplicateStableEndpointCoordinate);
        }
    }
    if result.len() != snapshot.source_definition_identities.len() {
        return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
    }
    Ok(result)
}

/// Source-constructor provenance, not a tag decoded from canonical path bytes.
/// Definition paths start with a length where the other roots have a marker.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExpressionRootKind {
    Definition,
    DetachedInvocation,
    IterateStep,
}

struct RootedExpressionPath {
    bytes: Box<[u8]>,
    root_kind: ExpressionRootKind,
}

impl RootedExpressionPath {
    fn definition(identity: &[u8]) -> Result<Self, EndpointAnalysisError> {
        let mut path = Vec::new();
        put_bytes(&mut path, EXPRESSION_ACCESS_DOMAIN)?;
        path.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        put_bytes(&mut path, identity)?;
        Ok(Self {
            bytes: path.into_boxed_slice(),
            root_kind: ExpressionRootKind::Definition,
        })
    }

    fn detached_invocation(
        caller: &[u8],
        invocation: &super::InvocationRegionIdentity,
    ) -> Result<Self, EndpointAnalysisError> {
        let mut path = Vec::new();
        put_bytes(&mut path, EXPRESSION_ACCESS_DOMAIN)?;
        path.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        path.push(0x02);
        put_bytes(&mut path, caller)?;
        put_len(&mut path, invocation.call_occurrence_path.len())?;
        for component in invocation.call_occurrence_path.iter() {
            path.extend_from_slice(&component.to_le_bytes());
        }
        match invocation.dispatch_arm {
            None => path.push(0x00),
            Some(arm) => {
                path.push(0x01);
                path.extend_from_slice(&arm.to_le_bytes());
            }
        }
        Ok(Self {
            bytes: path.into_boxed_slice(),
            root_kind: ExpressionRootKind::DetachedInvocation,
        })
    }

    fn iterate_step(
        iterate: &crate::compiler::effect_preparation::effect_control::CurrentIterateManifest,
        definitions: &BTreeMap<crate::pcg::ids::DefId, Box<[u8]>>,
    ) -> Result<Self, EndpointAnalysisError> {
        let mut path = Vec::new();
        put_bytes(&mut path, EXPRESSION_ACCESS_DOMAIN)?;
        path.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
        path.push(0x03);
        encode_occurrence_coordinate(&mut path, &iterate.occurrence, definitions)?;
        put_len(&mut path, iterate.relative_step_path.len())?;
        for component in iterate.relative_step_path.iter() {
            path.extend_from_slice(&component.to_le_bytes());
        }
        Ok(Self {
            bytes: path.into_boxed_slice(),
            root_kind: ExpressionRootKind::IterateStep,
        })
    }

    fn child(
        &self,
        edge_kind: u8,
        ordinal: usize,
        identity: Option<&[u8]>,
    ) -> Result<Self, EndpointAnalysisError> {
        Ok(Self {
            bytes: extend_expression_path(&self.bytes, edge_kind, ordinal, identity)?,
            root_kind: self.root_kind,
        })
    }
}

fn stable_expression_access_paths(
    snapshot: &Ea3dSemanticSnapshot,
    definitions: &BTreeMap<crate::pcg::ids::DefId, Box<[u8]>>,
) -> Result<BTreeMap<super::ResolvedOperationalExprId, Box<[Box<[u8]>]>>, EndpointAnalysisError> {
    let expressions = snapshot
        .resolved_expressions
        .iter()
        .map(|(id, value)| (*id, value))
        .collect::<BTreeMap<_, _>>();
    let equation_sets = snapshot
        .equation_sets
        .iter()
        .map(|(id, value)| (*id, value))
        .collect::<BTreeMap<_, _>>();
    let mut roots = Vec::with_capacity(snapshot.definition_summaries.len());
    for (_, summary) in snapshot.definition_summaries.iter() {
        let definition = definitions
            .get(&summary.definition)
            .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
        let root = match summary.body {
            super::DefinitionOperationalBody::Acyclic { root } => root,
            super::DefinitionOperationalBody::RecursiveEntry {
                equation_set,
                entry_member,
                ..
            } => equation_sets
                .get(&equation_set)
                .and_then(|set| set.members.get(entry_member as usize))
                .map(|member| member.root)
                .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?,
        };
        roots.push((
            definition.clone(),
            root,
            RootedExpressionPath::definition(definition)?,
        ));
    }
    for (expression, node) in expressions.iter() {
        let invocation = match node {
            super::ResolvedOperationalExprNode::Invocation { invocation, .. }
            | super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                invocation, ..
            } => Some(invocation),
            _ => None,
        };
        if let Some(invocation) = invocation {
            let caller = definitions
                .get(&invocation.caller_definition)
                .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
            roots.push((
                caller.clone(),
                *expression,
                RootedExpressionPath::detached_invocation(caller, invocation)?,
            ));
        }
    }
    for manifest in snapshot.control_dependencies.iter() {
        if let crate::compiler::effect_preparation::effect_control::CurrentControlManifest::Iterate(
            iterate,
        ) = manifest
        {
            let owner = definitions
                .get(&iterate.occurrence.owner_definition)
                .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
            roots.push((
                owner.clone(),
                iterate.step_expression,
                RootedExpressionPath::iterate_step(iterate, definitions)?,
            ));
        }
    }
    roots.sort_by(|left, right| left.0.cmp(&right.0));
    let mut pending = roots
        .into_iter()
        .rev()
        .map(|(_, expression, path)| (expression, path))
        .collect::<Vec<_>>();
    let mut seen = BTreeMap::new();
    let mut paths = BTreeMap::<super::ResolvedOperationalExprId, BTreeSet<Box<[u8]>>>::new();
    while let Some((expression, path)) = pending.pop() {
        if let Some(previous) = seen.insert((expression, path.bytes.clone()), path.root_kind) {
            if previous != path.root_kind {
                return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
            }
            continue;
        }
        let node = expressions
            .get(&expression)
            .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
        paths
            .entry(expression)
            .or_default()
            .insert(path.bytes.clone());
        match node {
            super::ResolvedOperationalExprNode::Seq(children) => {
                for (ordinal, child) in children.iter().copied().enumerate().rev() {
                    pending.push((child, path.child(0x10, ordinal, None)?));
                }
            }
            super::ResolvedOperationalExprNode::Choice { arms, .. } => {
                for (ordinal, arm) in arms.iter().enumerate().rev() {
                    let arm_bytes = encode_resolved_arm_identity(&arm.identity)?;
                    pending.push((arm.body, path.child(0x20, ordinal, Some(&arm_bytes))?));
                }
            }
            super::ResolvedOperationalExprNode::Local { .. }
            | super::ResolvedOperationalExprNode::Invocation { .. }
            | super::ResolvedOperationalExprNode::RecursiveMemberInvocation { .. }
            | super::ResolvedOperationalExprNode::Control { .. } => {}
        }
    }
    if paths.len() != expressions.len() {
        return Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch);
    }
    Ok(paths
        .into_iter()
        .map(|(id, paths)| (id, paths.into_iter().collect::<Vec<_>>().into_boxed_slice()))
        .collect())
}

fn extend_expression_path(
    parent: &[u8],
    edge_kind: u8,
    ordinal: usize,
    identity: Option<&[u8]>,
) -> Result<Box<[u8]>, EndpointAnalysisError> {
    let mut path = parent.to_vec();
    path.push(edge_kind);
    put_len(&mut path, ordinal)?;
    put_optional_bytes(&mut path, identity)?;
    Ok(path.into_boxed_slice())
}

fn encode_resolved_arm_identity(
    identity: &super::ResolvedOperationalArmIdentity,
) -> Result<Box<[u8]>, EndpointAnalysisError> {
    let mut bytes = Vec::new();
    match identity {
        super::ResolvedOperationalArmIdentity::Structural(arm) => {
            bytes.push(0x01);
            bytes.push(match arm {
                crate::compiler::effect_structure::OperationalArmIdentity::CaseLeft => 0x01,
                crate::compiler::effect_structure::OperationalArmIdentity::CaseRight => 0x02,
                crate::compiler::effect_structure::OperationalArmIdentity::DecisionTrue => 0x03,
                crate::compiler::effect_structure::OperationalArmIdentity::DecisionFalse => 0x04,
                crate::compiler::effect_structure::OperationalArmIdentity::OptionNone => 0x05,
                crate::compiler::effect_structure::OperationalArmIdentity::OptionSome => 0x06,
            });
        }
        super::ResolvedOperationalArmIdentity::IndirectCandidate {
            ordinal,
            definition,
        } => {
            bytes.push(0x02);
            bytes.extend_from_slice(&ordinal.to_le_bytes());
            put_bytes(&mut bytes, definition.canonical_bytes())?;
        }
    }
    Ok(bytes.into_boxed_slice())
}

fn encode_control_manifest_coordinate(
    bytes: &mut Vec<u8>,
    manifest: &crate::compiler::effect_preparation::effect_control::CurrentControlManifest,
    definitions: &BTreeMap<crate::pcg::ids::DefId, Box<[u8]>>,
) -> Result<(), EndpointAnalysisError> {
    use crate::compiler::effect_preparation::effect_control::CurrentControlManifest;
    match manifest {
        CurrentControlManifest::Traversal(value) => {
            bytes.push(0x01);
            encode_occurrence_coordinate(bytes, &value.context.occurrence, definitions)?;
            bytes.push(match value.context.kind {
                crate::compiler::effect_preparation::effect_control::ResolvedControlKind::OptionMap => 0x01,
                crate::compiler::effect_preparation::effect_control::ResolvedControlKind::VectorMap => 0x02,
                crate::compiler::effect_preparation::effect_control::ResolvedControlKind::Iterate => 0x03,
            });
            put_len(bytes, value.context.callback_component_path.len())?;
            for component in value.context.callback_component_path.iter() {
                bytes.extend_from_slice(&component.to_le_bytes());
            }
            put_bytes(bytes, value.context.protocol.canonical().canonical_bytes())?;
        }
        CurrentControlManifest::Iterate(value) => {
            bytes.push(0x02);
            encode_occurrence_coordinate(bytes, &value.occurrence, definitions)?;
            encode_occurrence_coordinate(bytes, &value.step_occurrence, definitions)?;
            put_len(bytes, value.relative_step_path.len())?;
            for component in value.relative_step_path.iter() {
                bytes.extend_from_slice(&component.to_le_bytes());
            }
        }
    }
    Ok(())
}

fn encode_occurrence_coordinate(
    bytes: &mut Vec<u8>,
    occurrence: &crate::compiler::effect_structure::OperationalOccurrenceKey,
    definitions: &BTreeMap<crate::pcg::ids::DefId, Box<[u8]>>,
) -> Result<(), EndpointAnalysisError> {
    let owner = definitions
        .get(&occurrence.owner_definition)
        .ok_or(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)?;
    put_bytes(bytes, owner)?;
    put_len(bytes, occurrence.structural_path.len())?;
    for component in occurrence.structural_path.iter() {
        bytes.extend_from_slice(&component.to_le_bytes());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EndpointRefinementFailureStage {
    SourceValidation,
    ProfileSealing,
    WitnessCollection,
    FactInitialization,
    SupportConstruction,
    ProofExtraction,
    ProofInterning,
    GlobalMinimization,
    ProofValidation,
    OutcomeConstruction,
    ExactIdentityValidation,
    FinalValidation,
}

#[derive(Debug)]
struct EndpointRefinementTransaction {
    source: super::Ea3dReadyOperationalProgram,
    source_binding: EndpointSourceBinding,
    profile: EndpointSemanticsProfileIdentity,
    witnesses: EndpointWitnessRegistry,
    coordinates: Box<[ConservativeEndpointCoordinate]>,
    facts: EndpointFactTable,
    support: EndpointSupportHypergraph,
    proof: Option<EndpointProofArena>,
    outcomes: EndpointOutcomeArena,
    outcome_roots: Box<[EndpointOutcomeRoot]>,
    pruned_regions: usize,
    inapplicable_uses: usize,
    meter: EndpointBudgetMeter,
}

impl EndpointRefinementTransaction {
    fn production(
        source: super::Ea3dReadyOperationalProgram,
        budgets: EndpointAnalysisBudgets,
    ) -> Result<Self, EndpointAnalysisError> {
        Self::production_internal(source, budgets, None)
    }

    #[cfg(test)]
    fn production_with_injected_failure(
        source: super::Ea3dReadyOperationalProgram,
        budgets: EndpointAnalysisBudgets,
        failure: EndpointRefinementFailureStage,
    ) -> Result<Self, EndpointAnalysisError> {
        Self::production_internal(source, budgets, Some(failure))
    }

    fn production_internal(
        source: super::Ea3dReadyOperationalProgram,
        budgets: EndpointAnalysisBudgets,
        injected: Option<EndpointRefinementFailureStage>,
    ) -> Result<Self, EndpointAnalysisError> {
        let mut meter = EndpointBudgetMeter::new(budgets);
        let source_binding = EndpointSourceBinding::capture(&source, &mut meter)?;
        fail_after(injected, EndpointRefinementFailureStage::SourceValidation)?;
        let profile = EndpointSemanticsProfileIdentity::production_v1(&mut meter)?;
        fail_after(injected, EndpointRefinementFailureStage::ProfileSealing)?;
        let witnesses =
            EndpointWitnessRegistry::production(profile.clone(), source_binding.identity.clone())?;
        witnesses.validate()?;
        meter.charge(EndpointResource::SourceWitnesses, witnesses.len())?;
        fail_after(injected, EndpointRefinementFailureStage::WitnessCollection)?;
        let coordinates = production_coordinates(&source_binding)?;
        meter.charge(EndpointResource::ConclusionKeys, 0)?;
        let facts = EndpointFactTable::conservative(&coordinates, &mut meter)?;
        fail_after(injected, EndpointRefinementFailureStage::FactInitialization)?;
        let support = EndpointSupportHypergraph::seal(
            &profile,
            &source_binding.identity,
            &witnesses,
            Vec::new(),
            &mut meter,
        )?;
        fail_after(
            injected,
            EndpointRefinementFailureStage::SupportConstruction,
        )?;

        // Production V1 has no accepted witness producer and therefore takes
        // this explicit zero-root path. These boundaries remain injectable so
        // transaction cleanup is checked without executing fixture proof search.
        if witnesses.len() != 0 || !support.edges.is_empty() {
            return Err(EndpointAnalysisError::ProductionPositiveAuthority);
        }
        fail_after(injected, EndpointRefinementFailureStage::ProofExtraction)?;
        let proof = None;
        fail_after(injected, EndpointRefinementFailureStage::ProofInterning)?;
        fail_after(injected, EndpointRefinementFailureStage::GlobalMinimization)?;
        fail_after(injected, EndpointRefinementFailureStage::ProofValidation)?;

        let (outcomes, outcome_roots) = conservative_outcomes(&coordinates, &mut meter)?;
        fail_after(
            injected,
            EndpointRefinementFailureStage::OutcomeConstruction,
        )?;
        source_binding.validate(&source, &mut meter)?;
        fail_after(
            injected,
            EndpointRefinementFailureStage::ExactIdentityValidation,
        )?;
        let transaction = Self {
            source,
            source_binding,
            profile,
            witnesses,
            coordinates,
            facts,
            support,
            proof,
            outcomes,
            outcome_roots,
            pruned_regions: 0,
            inapplicable_uses: 0,
            meter,
        };
        transaction.validate_private()?;
        fail_after(injected, EndpointRefinementFailureStage::FinalValidation)?;
        Ok(transaction)
    }

    fn validate_private(&self) -> Result<(), EndpointAnalysisError> {
        self.profile.validate_production()?;
        self.witnesses.validate()?;
        self.support.validate(
            &self.profile,
            &self.source_binding.identity,
            &self.witnesses,
        )?;
        self.facts.validate(&self.coordinates)?;
        self.outcomes.validate(
            self.proof.as_ref(),
            &mut EndpointBudgetMeter::new(EndpointAnalysisBudgets::default()),
        )?;
        self.source_binding.validate(
            &self.source,
            &mut EndpointBudgetMeter::new(EndpointAnalysisBudgets::default()),
        )?;
        if !self.support.edges.is_empty()
            || self.proof.is_some()
            || self.witnesses.len() != 0
            || self.pruned_regions != 0
            || self.inapplicable_uses != 0
            || self.outcome_roots.len() != self.coordinates.len()
            || self
                .outcome_roots
                .iter()
                .zip(self.coordinates.iter())
                .any(|(root, coordinate)| {
                    root.coordinate != *coordinate
                        || self.outcomes.records.get(root.expression)
                            != Some(&EndpointOutcomeExpr::Unknown)
                })
        {
            return Err(EndpointAnalysisError::ProductionPositiveAuthority);
        }
        Ok(())
    }
}

fn fail_after(
    injected: Option<EndpointRefinementFailureStage>,
    stage: EndpointRefinementFailureStage,
) -> Result<(), EndpointAnalysisError> {
    if injected == Some(stage) {
        Err(EndpointAnalysisError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum EndpointResource {
    ProfileCanonicalBytes,
    FixtureProducerRecords,
    SourceWitnesses,
    ConclusionKeys,
    SupportHyperedges,
    SupportPremiseEdges,
    SupportConstructionWork,
    SimpleProofExtractionWork,
    GlobalMinimizationCombinations,
    ProofNodes,
    ProofPremiseEdges,
    CanonicalProofBytes,
    ProofInterningWork,
    ProofReconstructionWork,
    ReachabilityRecords,
    ContinuationRecords,
    EndpointOutcomeRecords,
    ExactProductionIdentityWork,
    AggregateWork,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EndpointAnalysisBudgets {
    profile_canonical_bytes: usize,
    fixture_producer_records: usize,
    source_witnesses: usize,
    conclusion_keys: usize,
    support_hyperedges: usize,
    support_premise_edges: usize,
    support_construction_work: usize,
    simple_proof_extraction_work: usize,
    global_minimization_combinations: usize,
    proof_nodes: usize,
    proof_premise_edges: usize,
    canonical_proof_bytes: usize,
    proof_interning_work: usize,
    proof_reconstruction_work: usize,
    reachability_records: usize,
    continuation_records: usize,
    endpoint_outcome_records: usize,
    exact_production_identity_work: usize,
    aggregate_work: usize,
}

impl Default for EndpointAnalysisBudgets {
    fn default() -> Self {
        Self {
            profile_canonical_bytes: 65_536,
            fixture_producer_records: 1_024,
            source_witnesses: 4_096,
            conclusion_keys: 65_536,
            support_hyperedges: 262_144,
            support_premise_edges: 1_048_576,
            support_construction_work: 2_097_152,
            simple_proof_extraction_work: 2_097_152,
            global_minimization_combinations: 262_144,
            proof_nodes: 262_144,
            proof_premise_edges: 1_048_576,
            canonical_proof_bytes: 32 * 1024 * 1024,
            proof_interning_work: 2_097_152,
            proof_reconstruction_work: 2_097_152,
            reachability_records: 65_536,
            continuation_records: 65_536,
            endpoint_outcome_records: 262_144,
            exact_production_identity_work: 2_097_152,
            aggregate_work: 64 * 1024 * 1024,
        }
    }
}

impl EndpointAnalysisBudgets {
    fn limit(self, resource: EndpointResource) -> usize {
        match resource {
            EndpointResource::ProfileCanonicalBytes => self.profile_canonical_bytes,
            EndpointResource::FixtureProducerRecords => self.fixture_producer_records,
            EndpointResource::SourceWitnesses => self.source_witnesses,
            EndpointResource::ConclusionKeys => self.conclusion_keys,
            EndpointResource::SupportHyperedges => self.support_hyperedges,
            EndpointResource::SupportPremiseEdges => self.support_premise_edges,
            EndpointResource::SupportConstructionWork => self.support_construction_work,
            EndpointResource::SimpleProofExtractionWork => self.simple_proof_extraction_work,
            EndpointResource::GlobalMinimizationCombinations => {
                self.global_minimization_combinations
            }
            EndpointResource::ProofNodes => self.proof_nodes,
            EndpointResource::ProofPremiseEdges => self.proof_premise_edges,
            EndpointResource::CanonicalProofBytes => self.canonical_proof_bytes,
            EndpointResource::ProofInterningWork => self.proof_interning_work,
            EndpointResource::ProofReconstructionWork => self.proof_reconstruction_work,
            EndpointResource::ReachabilityRecords => self.reachability_records,
            EndpointResource::ContinuationRecords => self.continuation_records,
            EndpointResource::EndpointOutcomeRecords => self.endpoint_outcome_records,
            EndpointResource::ExactProductionIdentityWork => self.exact_production_identity_work,
            EndpointResource::AggregateWork => self.aggregate_work,
        }
    }
}

#[derive(Clone, Debug)]
struct EndpointBudgetMeter {
    budgets: EndpointAnalysisBudgets,
    usage: BTreeMap<EndpointResource, usize>,
}

impl EndpointBudgetMeter {
    fn new(budgets: EndpointAnalysisBudgets) -> Self {
        Self {
            budgets,
            usage: BTreeMap::new(),
        }
    }

    fn charge(
        &mut self,
        resource: EndpointResource,
        amount: usize,
    ) -> Result<(), EndpointAnalysisError> {
        let used = self.usage.entry(resource).or_default();
        let next = used
            .checked_add(amount)
            .ok_or(EndpointAnalysisError::BudgetArithmeticOverflow(resource))?;
        let budget = self.budgets.limit(resource);
        if next > budget {
            return Err(EndpointAnalysisError::BudgetExceeded {
                resource,
                budget,
                attempted: next,
            });
        }
        *used = next;
        let aggregate = self
            .usage
            .get(&EndpointResource::AggregateWork)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(EndpointAnalysisError::BudgetArithmeticOverflow(
                EndpointResource::AggregateWork,
            ))?;
        if resource != EndpointResource::AggregateWork && aggregate > self.budgets.aggregate_work {
            return Err(EndpointAnalysisError::BudgetExceeded {
                resource: EndpointResource::AggregateWork,
                budget: self.budgets.aggregate_work,
                attempted: aggregate,
            });
        }
        if resource != EndpointResource::AggregateWork {
            self.usage
                .insert(EndpointResource::AggregateWork, aggregate);
        }
        Ok(())
    }

    fn usage(&self, resource: EndpointResource) -> usize {
        self.usage.get(&resource).copied().unwrap_or(0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum EndpointAnalysisError {
    #[error("EA-3E canonical length exceeds u64")]
    CanonicalLengthOverflow,
    #[error("EA-3E canonical digest collision with unequal complete bytes")]
    CanonicalDigestCollision,
    #[error("invalid production endpoint profile")]
    InvalidProductionProfile,
    #[error("fixture endpoint profile reached the production boundary")]
    FixtureProfileAtProductionBoundary,
    #[error("production endpoint profile reached the fixture boundary")]
    ProductionProfileAtFixtureBoundary,
    #[error("duplicate fixture endpoint producer")]
    DuplicateFixtureProducer,
    #[error("production endpoint witness registry is not empty")]
    ProductionWitnessRegistryNotEmpty,
    #[error("endpoint witness registry is noncanonical or incomplete")]
    WitnessRegistryMismatch,
    #[error("duplicate endpoint witness")]
    DuplicateWitness,
    #[error("endpoint witness is bound to foreign profile or source authority")]
    ForeignWitnessAuthority,
    #[error("missing endpoint witness {0:?}")]
    MissingWitness(EndpointWitnessId),
    #[error("endpoint support authority is bound to foreign profile or source")]
    ForeignSupportAuthority,
    #[error("endpoint witness conclusion does not match base support conclusion")]
    WitnessConclusionMismatch,
    #[error("endpoint support rule has the wrong premise arity")]
    SupportArityMismatch,
    #[error("aggregate endpoint support omits all required premises")]
    IncompleteAggregateSupport,
    #[error("duplicate endpoint support hyperedge")]
    DuplicateSupportEdge,
    #[error("endpoint support graph failed independent reconstruction")]
    SupportReconstructionMismatch,
    #[error("endpoint proof has no finite admissible candidate")]
    NoProofCandidate,
    #[error("endpoint proof node is missing a required premise")]
    MissingProofPremise,
    #[error("endpoint proof premise has not been reconstructed")]
    ProofPremiseNotReady,
    #[error("missing endpoint proof node {0:?}")]
    MissingProofNode(EndpointProofId),
    #[error("endpoint proof conclusion disagrees with the requested conclusion")]
    ProofConclusionMismatch,
    #[error("endpoint proof derivation height overflow")]
    ProofHeightOverflow,
    #[error("endpoint proof height or premise ordering is invalid")]
    ProofHeightMismatch,
    #[error("endpoint proof failed canonical reconstruction")]
    ProofReconstructionMismatch,
    #[error("endpoint proof node has no matching semantic support hyperedge")]
    UnsupportedProofNode,
    #[error("endpoint proof graph is cyclic")]
    CyclicProofGraph,
    #[error("endpoint proof repeats one conclusion key on a premise path")]
    RepeatedConclusionOnProofPath,
    #[error("endpoint proof rank is inconsistent with its canonical rooted DAG")]
    ProofRankMismatch,
    #[error("selected endpoint proof is not the global canonical minimum")]
    NonminimalProofSelection,
    #[error("endpoint outcome references missing proof {0:?}")]
    MissingOutcomeProof(EndpointProofId),
    #[error("endpoint outcome graph is cyclic")]
    CyclicEndpointOutcome,
    #[error("endpoint outcome choice has no arms")]
    EmptyOutcomeChoice,
    #[error("conflicting reachability facts")]
    ConflictingReachabilityFact,
    #[error("conflicting continuation facts")]
    ConflictingContinuationFact,
    #[error("non-entry endpoint coordinate has no predecessor")]
    MissingPredecessor,
    #[error("private Unresolved endpoint fact reached final validation")]
    UnresolvedFactAtValidation,
    #[error("EA-3D route identity disagrees with its readiness witness")]
    Ea3dRouteMismatch,
    #[error("exact retained EA-3D semantic authority failed reconstruction")]
    Ea3dSemanticReconstructionMismatch,
    #[error("two current-artifact endpoint records resolve to one stable coordinate")]
    DuplicateStableEndpointCoordinate,
    #[error("production endpoint analysis attempted to publish positive authority")]
    ProductionPositiveAuthority,
    #[error("conservative endpoint facts failed independent reconstruction")]
    ConservativeFactReconstructionMismatch,
    #[error("EA-3E-A failure injected after {0:?}")]
    InjectedFailure(EndpointRefinementFailureStage),
    #[error("EA-3E {resource:?} exceeded budget {budget} at charge {attempted}")]
    BudgetExceeded {
        resource: EndpointResource,
        budget: usize,
        attempted: usize,
    },
    #[error("EA-3E {0:?} budget arithmetic overflow")]
    BudgetArithmeticOverflow(EndpointResource),
}

fn put_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), EndpointAnalysisError> {
    let value = u64::try_from(value).map_err(|_| EndpointAnalysisError::CanonicalLengthOverflow)?;
    bytes.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn put_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), EndpointAnalysisError> {
    put_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn put_optional_bytes(
    bytes: &mut Vec<u8>,
    value: Option<&[u8]>,
) -> Result<(), EndpointAnalysisError> {
    match value {
        None => bytes.push(0x00),
        Some(value) => {
            bytes.push(0x01);
            put_bytes(bytes, value)?;
        }
    }
    Ok(())
}

fn put_fingerprint(bytes: &mut Vec<u8>, fingerprint: EndpointFingerprint) {
    for lane in fingerprint.0 {
        bytes.extend_from_slice(&lane.to_le_bytes());
    }
}

fn stable_fingerprint(domain: &[u8], bytes: &[u8]) -> EndpointFingerprint {
    stable_fingerprint_parts(domain, &[bytes])
}

/// `stable_fingerprint` of the concatenation of `parts`.
fn stable_fingerprint_parts(domain: &[u8], parts: &[&[u8]]) -> EndpointFingerprint {
    #[cfg(test)]
    let _g2_fingerprint =
        crate::compiler::backend_regression::cap_attrib::fingerprint_parts(domain, parts);
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    let bytes = parts.iter().flat_map(|part| part.iter());
    for (index, byte) in domain.iter().chain(bytes).enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    EndpointFingerprint(lanes)
}

fn collision_checked_equal(
    left_fingerprint: EndpointFingerprint,
    left_bytes: &[u8],
    right_fingerprint: EndpointFingerprint,
    right_bytes: &[u8],
) -> Result<bool, EndpointAnalysisError> {
    if left_fingerprint != right_fingerprint {
        return Ok(false);
    }
    if left_bytes != right_bytes {
        return Err(EndpointAnalysisError::CanonicalDigestCollision);
    }
    Ok(true)
}

mod propagation;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::callable_materialization::publish_pretyped_fixture_for_effect_audit;
    use crate::compiler::effect_audit::OperationalSummary;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
    };
    use crate::pcg::ids::{DefId, MonoCatId};
    use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::pcg::primitive::PrimitiveId;
    use cranelift_entity::EntityRef;

    fn production_ready() -> super::super::Ea3dReadyOperationalProgram {
        super::super::recursive_tests::resolve_ea3d_fixture(
            super::super::recursive_tests::materialized_ea3d_identity_program(),
        )
        .unwrap()
    }

    fn production_transaction() -> EndpointRefinementTransaction {
        EndpointRefinementTransaction::production(
            production_ready(),
            EndpointAnalysisBudgets::default(),
        )
        .unwrap()
    }

    fn meter() -> EndpointBudgetMeter {
        EndpointBudgetMeter::new(EndpointAnalysisBudgets::default())
    }

    fn coordinate(name: &str) -> StableEndpointCoordinate {
        StableEndpointCoordinate::from_payload(name.as_bytes()).unwrap()
    }

    fn source(name: &str) -> EndpointSourceAuthorityIdentity {
        EndpointSourceAuthorityIdentity::from_payload(name.as_bytes()).unwrap()
    }

    fn unreachable(name: &str) -> EndpointConclusionKey {
        EndpointConclusionKey {
            domain: EndpointFactDomain::Reachability,
            subject: EndpointConclusionSubject::ProvenUnreachable,
            occurrence_or_region: coordinate(name),
            control_outcome: None,
        }
    }

    fn no_continuation(name: &str) -> EndpointConclusionKey {
        EndpointConclusionKey {
            domain: EndpointFactDomain::Continuation,
            subject: EndpointConclusionSubject::ProvenNoContinuation,
            occurrence_or_region: coordinate(name),
            control_outcome: None,
        }
    }

    fn fixture_profile_and_registry(
        conclusions: &[EndpointConclusionKey],
    ) -> (
        EndpointSemanticsProfileIdentity,
        EndpointSourceAuthorityIdentity,
        EndpointWitnessRegistry,
    ) {
        fixture_profile_and_registry_for_source(conclusions, source("fixture.source"))
    }

    fn fixture_profile_and_registry_for_source(
        conclusions: &[EndpointConclusionKey],
        source: EndpointSourceAuthorityIdentity,
    ) -> (
        EndpointSemanticsProfileIdentity,
        EndpointSourceAuthorityIdentity,
        EndpointWitnessRegistry,
    ) {
        let mut meter = meter();
        let producer = FixtureEndpointProducerIdentity::from_payload(b"fixture.producer").unwrap();
        let profile = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![producer],
            &mut meter,
        )
        .unwrap();
        let witnesses = conclusions
            .iter()
            .enumerate()
            .map(|(ordinal, conclusion)| EndpointWitness {
                conclusion: conclusion.clone(),
                evidence_origin: EndpointEvidenceOriginIdentity::from_payload(
                    format!("origin.{ordinal}").as_bytes(),
                )
                .unwrap(),
                evidence_bytes: format!("evidence.{ordinal}")
                    .into_bytes()
                    .into_boxed_slice(),
                source: source.clone(),
                profile_fingerprint: profile.fingerprint,
                profile_bytes: profile.canonical_bytes.clone(),
            })
            .collect();
        let registry = EndpointWitnessRegistry::fixture(
            profile.clone(),
            source.clone(),
            witnesses,
            &mut meter,
        )
        .unwrap();
        (profile, source, registry)
    }

    fn allocation_perturbed_identity_program(
        reverse_allocation: bool,
    ) -> (super::super::Ea3dReadyOperationalProgram, DefId, MonoCatId) {
        let mut graph = MonoCatGraph::new();
        let (root_a, root_b) = if reverse_allocation {
            let root_b = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let root_a = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            (root_a, root_b)
        } else {
            let root_a = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let root_b = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            (root_a, root_b)
        };
        graph.mark_as_root(root_a);
        graph.mark_as_root(root_b);
        let mut module = MonoCatModule::new(graph);
        let add = |module: &mut MonoCatModule, name: &str, root| {
            module.definitions.push(MonoCatDefinition {
                name: name.into(),
                kind: DefinitionKind::Function,
                user_parameter_count: 1,
                root,
                signature: None,
                provenance: SourceAnchor::Synthetic,
            })
        };
        let (definition_a, definition_b) = if reverse_allocation {
            let definition_b = add(&mut module, "ea3e.coordinate.b", root_b);
            let definition_a = add(&mut module, "ea3e.coordinate.a", root_a);
            (definition_a, definition_b)
        } else {
            let definition_a = add(&mut module, "ea3e.coordinate.a", root_a);
            let definition_b = add(&mut module, "ea3e.coordinate.b", root_b);
            (definition_a, definition_b)
        };
        module.exports.extend([definition_a, definition_b]);
        module.entry_point = Some(definition_a);
        let object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: object,
            codomain: object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [definition_a, definition_b] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(object);
        }
        for root in [root_a, root_b] {
            module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: object,
                target: object,
            });
        }
        let materialized = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        (
            super::super::recursive_tests::resolve_ea3d_fixture(materialized).unwrap(),
            definition_a,
            root_a,
        )
    }

    #[test]
    fn ea3e_a_001_production_profile_bytes_are_deterministic_and_versioned() {
        let first = EndpointSemanticsProfileIdentity::production_v1(&mut meter()).unwrap();
        let second = EndpointSemanticsProfileIdentity::production_v1(&mut meter()).unwrap();
        assert_eq!(first, second);
        assert!(
            first
                .canonical_bytes
                .windows(2)
                .any(|window| { window == IDENTITY_VERSION.to_le_bytes().as_slice() })
        );
    }

    #[test]
    fn ea3e_a_002_production_registry_is_exactly_empty() {
        let profile = EndpointSemanticsProfileIdentity::production_v1(&mut meter()).unwrap();
        let registry = EndpointWitnessRegistry::production(profile, source("production")).unwrap();
        assert_eq!(registry.len(), 0);
        registry.validate().unwrap();
    }

    #[test]
    fn ea3e_a_003_fixture_profile_is_distinct() {
        let production = EndpointSemanticsProfileIdentity::production_v1(&mut meter()).unwrap();
        let (fixture, _, _) = fixture_profile_and_registry(&[unreachable("root")]);
        assert_ne!(production.canonical_bytes, fixture.canonical_bytes);
        assert_ne!(production.fingerprint, fixture.fingerprint);
    }

    #[test]
    fn ea3e_a_004_fixture_producer_set_is_canonical() {
        let mut left_meter = meter();
        let mut right_meter = meter();
        let a = FixtureEndpointProducerIdentity::from_payload(b"a").unwrap();
        let b = FixtureEndpointProducerIdentity::from_payload(b"b").unwrap();
        let left = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![a.clone(), b.clone()],
            &mut left_meter,
        )
        .unwrap();
        let right = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![b, a],
            &mut right_meter,
        )
        .unwrap();
        assert_eq!(left, right);
    }

    #[test]
    fn ea3e_a_005_duplicate_fixture_producer_is_rejected() {
        let producer = FixtureEndpointProducerIdentity::from_payload(b"duplicate").unwrap();
        assert!(matches!(
            EndpointSemanticsProfileIdentity::fixture_v1(
                UncheckedFixtureEndpointCapability::for_test(),
                vec![producer.clone(), producer],
                &mut meter(),
            ),
            Err(EndpointAnalysisError::DuplicateFixtureProducer)
        ));
    }

    #[test]
    fn ea3e_a_006_fixture_profile_cannot_enter_production() {
        let (profile, _, _) = fixture_profile_and_registry(&[unreachable("root")]);
        assert_eq!(
            profile.validate_production(),
            Err(EndpointAnalysisError::FixtureProfileAtProductionBoundary)
        );
    }

    #[test]
    fn ea3e_a_007_collision_with_unequal_profile_bytes_fails_closed() {
        let fingerprint = EndpointFingerprint([7; 4]);
        assert_eq!(
            collision_checked_equal(fingerprint, b"left", fingerprint, b"right"),
            Err(EndpointAnalysisError::CanonicalDigestCollision)
        );
    }

    #[test]
    fn ea3e_a_008_foreign_witness_source_is_rejected() {
        let (profile, fixture_source, registry) =
            fixture_profile_and_registry(&[unreachable("root")]);
        let witness = registry.records[EndpointWitnessId::new(0)].clone();
        assert!(matches!(
            EndpointWitnessRegistry::fixture(profile, source("other"), vec![witness], &mut meter(),),
            Err(EndpointAnalysisError::ForeignWitnessAuthority)
        ));
        assert_eq!(
            fixture_source.canonical_bytes(),
            source("fixture.source").canonical_bytes()
        );
    }

    #[test]
    fn ea3e_a_009_duplicate_witness_is_rejected() {
        let (profile, source, registry) = fixture_profile_and_registry(&[unreachable("root")]);
        let witness = registry.records[EndpointWitnessId::new(0)].clone();
        assert!(matches!(
            EndpointWitnessRegistry::fixture(
                profile,
                source,
                vec![witness.clone(), witness],
                &mut meter(),
            ),
            Err(EndpointAnalysisError::DuplicateWitness)
        ));
    }

    #[test]
    fn ea3e_a_010_distinct_fatal_payloads_have_distinct_keys() {
        let make = |payload: &[u8]| EndpointConclusionKey {
            domain: EndpointFactDomain::EndpointOutcome,
            subject: EndpointConclusionSubject::ProcessFatal(
                FatalEndpointIdentity::from_payload(payload).unwrap(),
            ),
            occurrence_or_region: coordinate("same"),
            control_outcome: Some(
                StableControlOutcomeIdentity::from_payload(b"same-outcome").unwrap(),
            ),
        };
        let left = make(b"fatal-a");
        let right = make(b"fatal-b");
        assert_ne!(
            left.canonical_bytes().unwrap(),
            right.canonical_bytes().unwrap()
        );
        assert_ne!(left.fingerprint().unwrap(), right.fingerprint().unwrap());
    }

    #[test]
    fn ea3e_a_011_same_fatal_payload_and_coordinate_reconstructs_same_key() {
        let key = EndpointConclusionKey {
            domain: EndpointFactDomain::EndpointOutcome,
            subject: EndpointConclusionSubject::ProcessFatal(
                FatalEndpointIdentity::from_payload(b"fatal").unwrap(),
            ),
            occurrence_or_region: coordinate("same"),
            control_outcome: None,
        };
        assert_eq!(
            key.canonical_bytes().unwrap(),
            key.clone().canonical_bytes().unwrap()
        );
    }

    #[test]
    fn ea3e_a_012_control_outcome_changes_conclusion_key() {
        let mut left = unreachable("same");
        let mut right = left.clone();
        left.control_outcome = Some(StableControlOutcomeIdentity::from_payload(b"a").unwrap());
        right.control_outcome = Some(StableControlOutcomeIdentity::from_payload(b"b").unwrap());
        assert_ne!(
            left.canonical_bytes().unwrap(),
            right.canonical_bytes().unwrap()
        );
    }

    #[test]
    fn ea3e_a_013_reachability_transitions_are_fail_closed() {
        let proof = EndpointProofId::new(0);
        assert_eq!(
            refine_reachability(WorkReachability::Unresolved, ReachabilityFact::MayExecute),
            Ok(WorkReachability::MayExecute)
        );
        assert_eq!(
            refine_reachability(
                WorkReachability::MayExecute,
                ReachabilityFact::ProvenUnreachable(proof),
            ),
            Err(EndpointAnalysisError::ConflictingReachabilityFact)
        );
        assert_eq!(
            refine_reachability(
                WorkReachability::ProvenUnreachable(proof),
                ReachabilityFact::ProvenUnreachable(proof),
            ),
            Ok(WorkReachability::ProvenUnreachable(proof))
        );
    }

    #[test]
    fn ea3e_a_014_continuation_transitions_are_fail_closed() {
        let proof = EndpointProofId::new(0);
        assert_eq!(
            refine_continuation(WorkContinuation::Unresolved, ContinuationFact::MayContinue),
            Ok(WorkContinuation::MayContinue)
        );
        assert_eq!(
            refine_continuation(
                WorkContinuation::MayContinue,
                ContinuationFact::ProvenNoContinuation(proof),
            ),
            Err(EndpointAnalysisError::ConflictingContinuationFact)
        );
    }

    #[test]
    fn ea3e_a_015_unresolved_facts_cannot_publish() {
        assert_eq!(
            publish_reachability(WorkReachability::Unresolved),
            Err(EndpointAnalysisError::UnresolvedFactAtValidation)
        );
        assert_eq!(
            publish_continuation(WorkContinuation::Unresolved),
            Err(EndpointAnalysisError::UnresolvedFactAtValidation)
        );
    }

    #[test]
    fn ea3e_a_016_predecessor_may_execute_wins() {
        assert_eq!(
            predecessor_reachability(&[(
                ReachabilityFact::MayExecute,
                ContinuationFact::MayContinue,
            )]),
            Ok(PredecessorReachabilityDecision::MayExecute)
        );
    }

    #[test]
    fn ea3e_a_017_predecessor_unknown_is_conservative() {
        assert_eq!(
            predecessor_reachability(&[(
                ReachabilityFact::Unknown,
                ContinuationFact::ProvenNoContinuation(EndpointProofId::new(0)),
            )]),
            Ok(PredecessorReachabilityDecision::Unknown)
        );
    }

    #[test]
    fn ea3e_a_018_no_predecessor_is_topology_contradiction() {
        assert_eq!(
            predecessor_reachability(&[]),
            Err(EndpointAnalysisError::MissingPredecessor)
        );
    }

    #[test]
    fn ea3e_a_019_sequence_transfer_is_exhaustive() {
        assert_eq!(
            sequence_suffix_reachability(&ContinuationFact::MayContinue),
            SequenceReachabilityDecision::MayExecute
        );
        assert_eq!(
            sequence_suffix_reachability(&ContinuationFact::Unknown),
            SequenceReachabilityDecision::Unknown
        );
        assert_eq!(
            sequence_suffix_reachability(&ContinuationFact::ProvenNoContinuation(
                EndpointProofId::new(0),
            )),
            SequenceReachabilityDecision::RequiresSuffixUnreachable
        );
    }

    #[test]
    fn ea3e_a_020_choice_excludes_only_proven_unreachable() {
        let proof = EndpointProofId::new(0);
        assert_eq!(
            choice_continuation(&[
                (
                    ReachabilityFact::ProvenUnreachable(proof),
                    ContinuationFact::MayContinue,
                ),
                (ReachabilityFact::MayExecute, ContinuationFact::Unknown),
            ]),
            ChoiceContinuationDecision::Unknown
        );
    }

    #[test]
    fn ea3e_a_021_empty_remaining_choice_requires_region_unreachable() {
        let proof = EndpointProofId::new(0);
        assert_eq!(
            choice_continuation(&[(
                ReachabilityFact::ProvenUnreachable(proof),
                ContinuationFact::Unknown,
            )]),
            ChoiceContinuationDecision::RequiresRegionUnreachable
        );
    }

    #[test]
    fn ea3e_a_022_all_noncontinuing_choice_requires_aggregate() {
        let proof = EndpointProofId::new(0);
        assert_eq!(
            choice_continuation(&[(
                ReachabilityFact::MayExecute,
                ContinuationFact::ProvenNoContinuation(proof),
            )]),
            ChoiceContinuationDecision::RequiresAggregateNoContinuation
        );
    }

    #[test]
    fn ea3e_a_023_support_edges_are_canonical_under_insertion_order() {
        let a = unreachable("a");
        let b = unreachable("b");
        let root = no_continuation("root");
        let (profile, source, registry) = fixture_profile_and_registry(&[a.clone(), b.clone()]);
        let edge_a = EndpointSupportHyperedge {
            conclusion: a,
            derivation: EndpointDerivationRule::BaseWitness(EndpointWitnessId::new(0)),
            premises: Box::new([]),
        };
        let edge_b = EndpointSupportHyperedge {
            conclusion: b,
            derivation: EndpointDerivationRule::BaseWitness(EndpointWitnessId::new(1)),
            premises: Box::new([]),
        };
        let aggregate = EndpointSupportHyperedge {
            conclusion: root,
            derivation: EndpointDerivationRule::ChoiceNoContinuation(coordinate("region")),
            premises: Box::new([]),
        };
        assert_eq!(
            aggregate.validate(&registry),
            Err(EndpointAnalysisError::IncompleteAggregateSupport)
        );
        let left = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![edge_a.clone(), edge_b.clone()],
            &mut meter(),
        )
        .unwrap();
        let right = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![edge_b, edge_a],
            &mut meter(),
        )
        .unwrap();
        assert_eq!(left.canonical_bytes, right.canonical_bytes);
        left.validate(&profile, &source, &registry).unwrap();
    }

    #[test]
    fn ea3e_a_024_duplicate_support_edge_is_rejected() {
        let conclusion = unreachable("root");
        let (profile, source, registry) = fixture_profile_and_registry(&[conclusion.clone()]);
        let edge = EndpointSupportHyperedge {
            conclusion,
            derivation: EndpointDerivationRule::BaseWitness(EndpointWitnessId::new(0)),
            premises: Box::new([]),
        };
        assert!(matches!(
            EndpointSupportHypergraph::seal(
                &profile,
                &source,
                &registry,
                vec![edge.clone(), edge],
                &mut meter(),
            ),
            Err(EndpointAnalysisError::DuplicateSupportEdge)
        ));
    }

    #[test]
    fn ea3e_a_025_support_budget_is_charged_before_publication() {
        let conclusion = unreachable("root");
        let (profile, source, registry) = fixture_profile_and_registry(&[conclusion.clone()]);
        let edge = EndpointSupportHyperedge {
            conclusion,
            derivation: EndpointDerivationRule::BaseWitness(EndpointWitnessId::new(0)),
            premises: Box::new([]),
        };
        let mut budgets = EndpointAnalysisBudgets::default();
        budgets.support_hyperedges = 0;
        assert!(matches!(
            EndpointSupportHypergraph::seal(
                &profile,
                &source,
                &registry,
                vec![edge],
                &mut EndpointBudgetMeter::new(budgets),
            ),
            Err(EndpointAnalysisError::BudgetExceeded {
                resource: EndpointResource::SupportHyperedges,
                ..
            })
        ));
    }

    fn witness_for(
        registry: &EndpointWitnessRegistry,
        conclusion: &EndpointConclusionKey,
    ) -> EndpointWitnessId {
        registry
            .records
            .iter()
            .find_map(|(id, witness)| (&witness.conclusion == conclusion).then_some(id))
            .expect("fixture conclusion has one witness")
    }

    fn base_edge(
        registry: &EndpointWitnessRegistry,
        conclusion: &EndpointConclusionKey,
    ) -> EndpointSupportHyperedge {
        EndpointSupportHyperedge {
            conclusion: conclusion.clone(),
            derivation: EndpointDerivationRule::BaseWitness(witness_for(registry, conclusion)),
            premises: Box::new([]),
        }
    }

    fn unary_edge(
        conclusion: &EndpointConclusionKey,
        premise: &EndpointConclusionKey,
        name: &str,
    ) -> EndpointSupportHyperedge {
        EndpointSupportHyperedge {
            conclusion: conclusion.clone(),
            derivation: EndpointDerivationRule::CallPropagation(coordinate(name)),
            premises: vec![premise.clone()].into_boxed_slice(),
        }
    }

    fn aggregate_edge(
        conclusion: &EndpointConclusionKey,
        premises: &[EndpointConclusionKey],
        name: &str,
    ) -> EndpointSupportHyperedge {
        EndpointSupportHyperedge {
            conclusion: conclusion.clone(),
            derivation: EndpointDerivationRule::ChoiceNoContinuation(coordinate(name)),
            premises: premises.to_vec().into_boxed_slice(),
        }
    }

    fn global_minimum_fixture() -> (
        EndpointSemanticsProfileIdentity,
        EndpointSourceAuthorityIdentity,
        EndpointWitnessRegistry,
        EndpointSupportHypergraph,
        EndpointConclusionKey,
        EndpointConclusionKey,
    ) {
        let a = unreachable("global.a");
        let x = unreachable("global.x");
        let y = unreachable("global.y");
        let p = no_continuation("global.p");
        let q = no_continuation("global.q");
        let root = no_continuation("global.root");
        let (profile, source, registry) =
            fixture_profile_and_registry(&[a.clone(), x.clone(), y.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![
                base_edge(&registry, &a),
                base_edge(&registry, &x),
                base_edge(&registry, &y),
                unary_edge(&p, &a, "p.local-small"),
                aggregate_edge(&p, &[x.clone(), y.clone()], "p.shared-larger"),
                aggregate_edge(&q, &[x, y], "q.shared"),
                aggregate_edge(&root, &[p.clone(), q], "root"),
            ],
            &mut meter(),
        )
        .unwrap();
        (profile, source, registry, graph, p, root)
    }

    #[test]
    fn ea3e_a_026_base_witness_selects_one_height_zero_proof() {
        let root = unreachable("base");
        let (profile, source, registry) = fixture_profile_and_registry(&[root.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![base_edge(&registry, &root)],
            &mut meter(),
        )
        .unwrap();
        let proof = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(proof.rank.derivation_height, 0);
        assert_eq!(proof.rank.canonical_proof_node_count, 1);
    }

    #[test]
    fn ea3e_a_027_one_recursive_scc_propagation_is_finite() {
        let a = unreachable("scc.a");
        let b = unreachable("scc.b");
        let (profile, source, registry) = fixture_profile_and_registry(&[a.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![
                base_edge(&registry, &a),
                unary_edge(&b, &a, "a-to-b"),
                unary_edge(&a, &b, "b-to-a"),
            ],
            &mut meter(),
        )
        .unwrap();
        let proof = EndpointProofArena::select(&b, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(proof.rank.derivation_height, 1);
        assert_eq!(proof.rank.canonical_proof_node_count, 2);
    }

    #[test]
    fn ea3e_a_028_second_trip_around_scc_creates_no_candidate() {
        let a = unreachable("scc.a");
        let b = unreachable("scc.b");
        let (profile, source, registry) = fixture_profile_and_registry(&[a.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![
                base_edge(&registry, &a),
                unary_edge(&b, &a, "a-to-b"),
                unary_edge(&a, &b, "b-to-a"),
            ],
            &mut meter(),
        )
        .unwrap();
        let proof = EndpointProofArena::select(&a, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(proof.rank.derivation_height, 0);
        assert_eq!(proof.records.len(), 1);
    }

    #[test]
    fn ea3e_a_029_witness_free_cycle_has_no_proof() {
        let a = unreachable("cycle.a");
        let b = unreachable("cycle.b");
        let mut profile_meter = meter();
        let producer = FixtureEndpointProducerIdentity::from_payload(b"cycle").unwrap();
        let profile = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![producer],
            &mut profile_meter,
        )
        .unwrap();
        let source = source("cycle");
        let registry = EndpointWitnessRegistry::fixture(
            profile.clone(),
            source.clone(),
            vec![],
            &mut profile_meter,
        )
        .unwrap();
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![unary_edge(&a, &b, "b-to-a"), unary_edge(&b, &a, "a-to-b")],
            &mut meter(),
        )
        .unwrap();
        assert!(matches!(
            EndpointProofArena::select(&a, &graph, &registry, &mut meter()),
            Err(EndpointAnalysisError::NoProofCandidate)
        ));
    }

    #[test]
    fn ea3e_a_030_proof_heights_are_exact() {
        let a = unreachable("height.a");
        let b = unreachable("height.b");
        let c = unreachable("height.c");
        let (profile, source, registry) = fixture_profile_and_registry(&[a.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![
                base_edge(&registry, &a),
                unary_edge(&b, &a, "a-b"),
                unary_edge(&c, &b, "b-c"),
            ],
            &mut meter(),
        )
        .unwrap();
        let proof = EndpointProofArena::select(&c, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(proof.rank.derivation_height, 2);
        assert!(proof.records.iter().all(|(_, node)| {
            node.premises
                .iter()
                .all(|premise| proof.records[*premise].height < node.height)
        }));
    }

    #[test]
    fn ea3e_a_031_wrong_stored_height_is_rejected() {
        let root = unreachable("height-tamper");
        let (profile, source, registry) = fixture_profile_and_registry(&[root.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![base_edge(&registry, &root)],
            &mut meter(),
        )
        .unwrap();
        let mut proof = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        proof.records[proof.root].height = 1;
        assert_eq!(
            proof.validate(&root, &graph, &registry, &mut meter()),
            Err(EndpointAnalysisError::ProofHeightMismatch)
        );
    }

    #[test]
    fn ea3e_a_032_support_insertion_order_does_not_change_proof() {
        let a = unreachable("order.a");
        let root = unreachable("order.root");
        let (profile, source, registry) = fixture_profile_and_registry(&[a.clone()]);
        let edges = vec![base_edge(&registry, &a), unary_edge(&root, &a, "order")];
        let left = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            edges.clone(),
            &mut meter(),
        )
        .unwrap();
        let right = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            edges.into_iter().rev().collect(),
            &mut meter(),
        )
        .unwrap();
        let left = EndpointProofArena::select(&root, &left, &registry, &mut meter()).unwrap();
        let right = EndpointProofArena::select(&root, &right, &registry, &mut meter()).unwrap();
        assert_eq!(left.rank, right.rank);
    }

    #[test]
    fn ea3e_a_033_maximal_interning_precedes_node_count() {
        let (_profile, _source, registry, graph, _p, root) = global_minimum_fixture();
        let proof = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(proof.rank.canonical_proof_node_count, 5);
        assert_eq!(proof.records.len(), 5);
    }

    #[test]
    fn ea3e_a_034_locally_larger_shared_premise_wins_globally() {
        let (_profile, _source, registry, graph, p, root) = global_minimum_fixture();
        let local = EndpointProofArena::select(&p, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(local.rank.canonical_proof_node_count, 2);
        let global = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        assert_eq!(global.rank.canonical_proof_node_count, 5);
        let selected_p = global
            .records
            .iter()
            .find_map(|(_, node)| (&node.conclusion == &p).then_some(node))
            .unwrap();
        assert!(matches!(
            selected_p.derivation,
            EndpointDerivationRule::ChoiceNoContinuation(_)
        ));
    }

    #[test]
    fn ea3e_a_035_global_minimum_is_independently_reconstructed() {
        let (_profile, _source, registry, graph, _p, root) = global_minimum_fixture();
        let proof = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        proof
            .validate(&root, &graph, &registry, &mut meter())
            .unwrap();
    }

    #[test]
    fn ea3e_a_036_rank_tampering_is_rejected() {
        let root = unreachable("rank-tamper");
        let (profile, source, registry) = fixture_profile_and_registry(&[root.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![base_edge(&registry, &root)],
            &mut meter(),
        )
        .unwrap();
        let mut proof = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        proof.rank.canonical_proof_node_count += 1;
        assert_eq!(
            proof.validate(&root, &graph, &registry, &mut meter()),
            Err(EndpointAnalysisError::ProofRankMismatch)
        );
    }

    #[test]
    fn ea3e_a_037_proof_byte_tampering_fails_closed() {
        let root = unreachable("bytes-tamper");
        let (profile, source, registry) = fixture_profile_and_registry(&[root.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![base_edge(&registry, &root)],
            &mut meter(),
        )
        .unwrap();
        let mut proof = EndpointProofArena::select(&root, &graph, &registry, &mut meter()).unwrap();
        proof.records[proof.root].canonical_bytes[0] ^= 1;
        assert_eq!(
            proof.validate(&root, &graph, &registry, &mut meter()),
            Err(EndpointAnalysisError::CanonicalDigestCollision)
        );
    }

    #[test]
    fn ea3e_a_038_missing_support_premise_has_no_candidate() {
        let root = unreachable("missing.root");
        let missing = unreachable("missing.premise");
        let mut profile_meter = meter();
        let producer = FixtureEndpointProducerIdentity::from_payload(b"missing").unwrap();
        let profile = EndpointSemanticsProfileIdentity::fixture_v1(
            UncheckedFixtureEndpointCapability::for_test(),
            vec![producer],
            &mut profile_meter,
        )
        .unwrap();
        let source = source("missing");
        let registry = EndpointWitnessRegistry::fixture(
            profile.clone(),
            source.clone(),
            vec![],
            &mut profile_meter,
        )
        .unwrap();
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![unary_edge(&root, &missing, "missing")],
            &mut meter(),
        )
        .unwrap();
        assert!(matches!(
            EndpointProofArena::select(&root, &graph, &registry, &mut meter()),
            Err(EndpointAnalysisError::NoProofCandidate)
        ));
    }

    #[test]
    fn ea3e_a_039_premise_order_enters_canonical_proof_identity() {
        let a = unreachable("premise.a");
        let b = unreachable("premise.b");
        let root = no_continuation("premise.root");
        let (profile, source, registry) = fixture_profile_and_registry(&[a.clone(), b.clone()]);
        let graph = |premises: Vec<EndpointConclusionKey>| {
            EndpointSupportHypergraph::seal(
                &profile,
                &source,
                &registry,
                vec![
                    base_edge(&registry, &a),
                    base_edge(&registry, &b),
                    aggregate_edge(&root, &premises, "ordered"),
                ],
                &mut meter(),
            )
            .unwrap()
        };
        let left = EndpointProofArena::select(
            &root,
            &graph(vec![a.clone(), b.clone()]),
            &registry,
            &mut meter(),
        )
        .unwrap();
        let right = EndpointProofArena::select(
            &root,
            &graph(vec![b.clone(), a.clone()]),
            &registry,
            &mut meter(),
        )
        .unwrap();
        assert_ne!(
            left.rank.complete_canonical_proof_bytes,
            right.rank.complete_canonical_proof_bytes
        );
    }

    #[test]
    fn ea3e_a_040_proof_budget_fails_before_selection() {
        let root = unreachable("proof-budget");
        let (profile, source, registry) = fixture_profile_and_registry(&[root.clone()]);
        let graph = EndpointSupportHypergraph::seal(
            &profile,
            &source,
            &registry,
            vec![base_edge(&registry, &root)],
            &mut meter(),
        )
        .unwrap();
        let mut budgets = EndpointAnalysisBudgets::default();
        budgets.proof_nodes = 0;
        assert!(matches!(
            EndpointProofArena::select(
                &root,
                &graph,
                &registry,
                &mut EndpointBudgetMeter::new(budgets),
            ),
            Err(EndpointAnalysisError::BudgetExceeded {
                resource: EndpointResource::ProofNodes,
                ..
            })
        ));
    }

    #[test]
    fn ea3e_a_041_outcome_arena_retains_normal_and_recoverable_arms() {
        let mut arena = EndpointOutcomeArena::default();
        let normal = arena
            .push(
                EndpointOutcomeExpr::Outcome(EndpointOutcome::NormalReturn),
                &mut meter(),
            )
            .unwrap();
        let recoverable = arena
            .push(
                EndpointOutcomeExpr::Outcome(EndpointOutcome::RecoverableFailure(
                    crate::compiler::effect_audit::RecoverableFailureIdentity::IntegerOverflow,
                )),
                &mut meter(),
            )
            .unwrap();
        arena
            .push(
                EndpointOutcomeExpr::Choice {
                    region: coordinate("outcome.region"),
                    arms: vec![normal, recoverable].into_boxed_slice(),
                },
                &mut meter(),
            )
            .unwrap();
        arena.validate(None, &mut meter()).unwrap();
    }

    #[test]
    fn ea3e_a_042_fatal_outcome_requires_a_proof() {
        let mut arena = EndpointOutcomeArena::default();
        arena
            .push(
                EndpointOutcomeExpr::Outcome(EndpointOutcome::ProcessFatal {
                    fatal: FatalEndpointIdentity::from_payload(b"fatal").unwrap(),
                    proof: EndpointProofId::new(0),
                }),
                &mut meter(),
            )
            .unwrap();
        assert_eq!(
            arena.validate(None, &mut meter()),
            Err(EndpointAnalysisError::MissingOutcomeProof(
                EndpointProofId::new(0)
            ))
        );
    }

    #[test]
    fn ea3e_a_043_empty_outcome_choice_is_rejected() {
        let mut arena = EndpointOutcomeArena::default();
        arena
            .push(
                EndpointOutcomeExpr::Choice {
                    region: coordinate("empty-choice"),
                    arms: Box::new([]),
                },
                &mut meter(),
            )
            .unwrap();
        assert_eq!(
            arena.validate(None, &mut meter()),
            Err(EndpointAnalysisError::EmptyOutcomeChoice)
        );
    }

    #[test]
    fn ea3e_a_044_cyclic_outcome_arena_is_rejected() {
        let mut arena = EndpointOutcomeArena::default();
        let first = arena
            .push(EndpointOutcomeExpr::Unknown, &mut meter())
            .unwrap();
        arena.records[first] = EndpointOutcomeExpr::Repeat(first);
        assert_eq!(
            arena.validate(None, &mut meter()),
            Err(EndpointAnalysisError::CyclicEndpointOutcome)
        );
    }

    #[test]
    fn ea3e_a_045_callable_and_control_outcomes_are_coordinates_not_proofs() {
        let mut arena = EndpointOutcomeArena::default();
        arena
            .push(
                EndpointOutcomeExpr::CallableEquation(coordinate("callable")),
                &mut meter(),
            )
            .unwrap();
        arena
            .push(
                EndpointOutcomeExpr::ControlEquation(coordinate("control")),
                &mut meter(),
            )
            .unwrap();
        arena.validate(None, &mut meter()).unwrap();
    }

    #[test]
    fn ea3e_a_046_deep_proof_selection_and_drop_are_stack_safe() {
        let thread = std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let base = unreachable("deep.0");
                let (profile, source, registry) = fixture_profile_and_registry(&[base.clone()]);
                let mut edges = vec![base_edge(&registry, &base)];
                let mut previous = base;
                for ordinal in 1..=256 {
                    let next = unreachable(&format!("deep.{ordinal}"));
                    edges.push(unary_edge(
                        &next,
                        &previous,
                        &format!("deep-edge.{ordinal}"),
                    ));
                    previous = next;
                }
                let graph = EndpointSupportHypergraph::seal(
                    &profile,
                    &source,
                    &registry,
                    edges,
                    &mut meter(),
                )
                .unwrap();
                let proof =
                    EndpointProofArena::select(&previous, &graph, &registry, &mut meter()).unwrap();
                assert_eq!(proof.rank.derivation_height, 256);
                drop(proof);
                drop(graph);
            })
            .unwrap();
        thread.join().unwrap();
    }

    #[test]
    fn ea3e_a_047_production_direct_call_path_is_exactly_witness_free() {
        let transaction = production_transaction();
        assert_eq!(transaction.witnesses.len(), 0);
        assert!(transaction.support.edges.is_empty());
        assert!(transaction.proof.is_none());
        transaction.validate_private().unwrap();
    }

    #[test]
    fn ea3e_a_048_production_profile_is_retained_exactly() {
        let transaction = production_transaction();
        transaction.profile.validate_production().unwrap();
        assert_eq!(transaction.profile.kind, EndpointProfileKind::ProductionV1);
        assert_eq!(transaction.witnesses.profile, transaction.profile);
    }

    #[test]
    fn ea3e_a_049_source_binding_reconstructs_complete_ea3d_content() {
        let transaction = production_transaction();
        transaction
            .source_binding
            .validate(&transaction.source, &mut meter())
            .unwrap();
        assert_eq!(
            transaction
                .source_binding
                .snapshot
                .readiness_definition_summaries,
            transaction.source.definition_summary_count()
        );
    }

    #[test]
    fn ea3e_a_050_current_artifact_coordinates_are_deterministic_and_scoped() {
        let left = production_transaction();
        let right = production_transaction();
        assert_eq!(left.coordinates, right.coordinates);
        assert!(left.coordinates.windows(2).all(|pair| pair[0] != pair[1]));
    }

    #[test]
    fn ea3e_a_051_production_reachability_and_continuation_are_conservative() {
        let transaction = production_transaction();
        assert!(transaction.facts.records.iter().all(|record| {
            record.reachability == ReachabilityFact::Unknown
                && record.continuation == ContinuationFact::Unknown
        }));
    }

    #[test]
    fn ea3e_a_052_production_endpoint_outcomes_are_conservative() {
        let transaction = production_transaction();
        assert!(transaction.outcome_roots.iter().all(|root| {
            transaction.outcomes.records.get(root.expression) == Some(&EndpointOutcomeExpr::Unknown)
        }));
    }

    #[test]
    fn ea3e_a_053_production_support_graph_has_zero_positive_roots() {
        let transaction = production_transaction();
        assert_eq!(transaction.support.edges.len(), 0);
        assert_eq!(
            transaction.meter.usage(EndpointResource::SupportHyperedges),
            0
        );
    }

    #[test]
    fn ea3e_a_054_production_proof_count_is_exactly_zero() {
        let transaction = production_transaction();
        assert!(transaction.proof.is_none());
        assert_eq!(transaction.meter.usage(EndpointResource::ProofNodes), 0);
        assert_eq!(
            transaction
                .meter
                .usage(EndpointResource::GlobalMinimizationCombinations),
            0
        );
    }

    #[test]
    fn ea3e_a_055_production_pruning_and_inapplicability_are_zero() {
        let transaction = production_transaction();
        assert_eq!(transaction.pruned_regions, 0);
        assert_eq!(transaction.inapplicable_uses, 0);
    }

    #[test]
    fn ea3e_a_056_tampered_source_snapshot_fails_closed() {
        let mut transaction = production_transaction();
        transaction.source_binding.snapshot.source_node_count += 1;
        assert_eq!(
            transaction.validate_private(),
            Err(EndpointAnalysisError::Ea3dSemanticReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_a_057_tampered_conservative_fact_fails_closed() {
        let mut transaction = production_transaction();
        transaction.facts.records[0].reachability = ReachabilityFact::MayExecute;
        assert_eq!(
            transaction.validate_private(),
            Err(EndpointAnalysisError::ConservativeFactReconstructionMismatch)
        );
    }

    #[test]
    fn ea3e_a_058_tampered_outcome_root_fails_closed() {
        let mut transaction = production_transaction();
        transaction.outcomes.records[transaction.outcome_roots[0].expression] =
            EndpointOutcomeExpr::Empty;
        assert_eq!(
            transaction.validate_private(),
            Err(EndpointAnalysisError::ProductionPositiveAuthority)
        );
    }

    #[test]
    fn ea3e_a_059_control_free_route_identity_is_retained() {
        let transaction = production_transaction();
        assert_eq!(
            transaction.source_binding.snapshot.route,
            Ea3dRouteIdentity::PassThrough
        );
        assert!(transaction.source.is_pass_through());
    }

    #[test]
    fn ea3e_a_060_recursive_callable_equation_is_exactly_retained() {
        let (module, _) = super::super::recursive_tests::self_recursive(None, false, 0);
        let source = publish_pretyped_fixture_for_effect_audit(module).unwrap();
        let ready = super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction =
            EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
                .unwrap();
        assert!(!transaction.source_binding.snapshot.equation_sets.is_empty());
        transaction.validate_private().unwrap();
    }

    fn control_transaction(primitive: PrimitiveId) -> EndpointRefinementTransaction {
        let source = super::super::recursive_tests::materialized_ea3d_traversal_program(primitive);
        let ready = super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
            .unwrap()
    }

    #[test]
    fn ea3e_a_061_option_map_control_authority_is_exactly_retained() {
        let transaction = control_transaction(PrimitiveId::OptionMap);
        assert_eq!(
            transaction.source_binding.snapshot.route,
            Ea3dRouteIdentity::ControlBearing
        );
        assert_eq!(transaction.source.control_equation_count(), 1);
        transaction.validate_private().unwrap();
    }

    #[test]
    fn ea3e_a_062_vector_map_control_authority_is_exactly_retained() {
        let transaction = control_transaction(PrimitiveId::VectorMap);
        assert_eq!(transaction.source.control_equation_count(), 1);
        assert_eq!(
            transaction
                .source_binding
                .snapshot
                .control_dependencies
                .len(),
            1
        );
        transaction.validate_private().unwrap();
    }

    #[test]
    fn ea3e_a_063_iterate_control_authority_is_exactly_retained() {
        let source = super::super::recursive_tests::materialized_ea3d_iterate_program(false);
        let ready = super::super::recursive_tests::resolve_ea3d_fixture(source).unwrap();
        let transaction =
            EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
                .unwrap();
        assert_eq!(transaction.source.control_equation_count(), 1);
        transaction.validate_private().unwrap();
    }

    fn open_transaction(explicit: bool) -> EndpointRefinementTransaction {
        let (source, protocol, _) =
            super::super::recursive_tests::materialized_ea3d_open_traversal_program(
                PrimitiveId::VectorMap,
            );
        let bound = explicit.then(OperationalSummary::total_and_observation_free);
        let outcome = super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            bound.as_ref(),
        );
        let ready = super::super::resolve_ea3d_outcome(outcome).unwrap();
        EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
            .unwrap()
    }

    #[test]
    fn ea3e_a_064_open_explicit_obligation_is_unchanged_and_applicable() {
        let transaction = open_transaction(true);
        assert_eq!(transaction.source.pending_obligation_count(), 1);
        assert!(matches!(
            transaction
                .source_binding
                .snapshot
                .pending_bound_obligations
                .as_ref(),
            [super::super::PendingOperationalBoundObligation::OpenProtocolProvenance { .. }]
        ));
        assert_eq!(transaction.inapplicable_uses, 0);
    }

    #[test]
    fn ea3e_a_065_maximal_unknown_retains_no_fabricated_obligation() {
        let transaction = open_transaction(false);
        assert_eq!(transaction.source.pending_obligation_count(), 0);
        assert!(
            transaction
                .source_binding
                .snapshot
                .pending_bound_obligations
                .is_empty()
        );
        assert!(transaction.proof.is_none());
    }

    #[test]
    fn ea3e_a_066_known_candidate_conformance_is_unchanged_and_applicable() {
        let (source, protocol) =
            super::super::recursive_tests::materialized_ea3d_recursive_traversal_candidate_program(
            );
        let bound = OperationalSummary::total_and_observation_free();
        let outcome = super::super::recursive_tests::prepare_ea3d_outcome_with_bound(
            source,
            protocol,
            Some(&bound),
        );
        let ready = super::super::resolve_ea3d_outcome(outcome).unwrap();
        let transaction =
            EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
                .unwrap();
        assert!(matches!(
            transaction
                .source_binding
                .snapshot
                .pending_bound_obligations
                .as_ref(),
            [super::super::PendingOperationalBoundObligation::KnownCandidateConformance { .. }]
        ));
        assert_eq!(transaction.inapplicable_uses, 0);
    }

    #[test]
    fn ea3e_a_067_control_manifests_reconstruct_against_live_control_authority() {
        let transaction = control_transaction(PrimitiveId::VectorMap);
        transaction
            .source_binding
            .validate(&transaction.source, &mut meter())
            .unwrap();
        assert_eq!(
            transaction.source.control_dependency_count(),
            transaction
                .source_binding
                .snapshot
                .control_dependencies
                .len()
        );
    }

    #[test]
    fn ea3e_a_068_all_existing_pending_obligations_remain_byte_for_byte_equal() {
        let transaction = open_transaction(true);
        assert_eq!(
            transaction
                .source_binding
                .snapshot
                .pending_bound_obligations
                .as_ref(),
            transaction
                .source
                .resolved()
                .pending_operational_bound_obligations()
        );
    }

    #[test]
    fn ea3e_a_069_every_specific_budget_accepts_its_exact_limit() {
        let defaults = EndpointAnalysisBudgets::default();
        for resource in [
            EndpointResource::ProfileCanonicalBytes,
            EndpointResource::FixtureProducerRecords,
            EndpointResource::SourceWitnesses,
            EndpointResource::ConclusionKeys,
            EndpointResource::SupportHyperedges,
            EndpointResource::SupportPremiseEdges,
            EndpointResource::SupportConstructionWork,
            EndpointResource::SimpleProofExtractionWork,
            EndpointResource::GlobalMinimizationCombinations,
            EndpointResource::ProofNodes,
            EndpointResource::ProofPremiseEdges,
            EndpointResource::CanonicalProofBytes,
            EndpointResource::ProofInterningWork,
            EndpointResource::ProofReconstructionWork,
            EndpointResource::ReachabilityRecords,
            EndpointResource::ContinuationRecords,
            EndpointResource::EndpointOutcomeRecords,
            EndpointResource::ExactProductionIdentityWork,
            EndpointResource::AggregateWork,
        ] {
            let mut meter = EndpointBudgetMeter::new(defaults);
            meter.charge(resource, defaults.limit(resource)).unwrap();
        }
    }

    #[test]
    fn ea3e_a_070_every_specific_budget_fails_one_above_its_limit() {
        let defaults = EndpointAnalysisBudgets::default();
        for resource in [
            EndpointResource::ProfileCanonicalBytes,
            EndpointResource::FixtureProducerRecords,
            EndpointResource::SourceWitnesses,
            EndpointResource::ConclusionKeys,
            EndpointResource::SupportHyperedges,
            EndpointResource::SupportPremiseEdges,
            EndpointResource::SupportConstructionWork,
            EndpointResource::SimpleProofExtractionWork,
            EndpointResource::GlobalMinimizationCombinations,
            EndpointResource::ProofNodes,
            EndpointResource::ProofPremiseEdges,
            EndpointResource::CanonicalProofBytes,
            EndpointResource::ProofInterningWork,
            EndpointResource::ProofReconstructionWork,
            EndpointResource::ReachabilityRecords,
            EndpointResource::ContinuationRecords,
            EndpointResource::EndpointOutcomeRecords,
            EndpointResource::ExactProductionIdentityWork,
            EndpointResource::AggregateWork,
        ] {
            let mut meter = EndpointBudgetMeter::new(defaults);
            assert!(matches!(
                meter.charge(resource, defaults.limit(resource) + 1),
                Err(EndpointAnalysisError::BudgetExceeded {
                    resource: rejected,
                    ..
                }) if rejected == resource
            ));
        }
    }

    #[test]
    fn ea3e_a_071_production_source_identity_changes_with_exact_source_content() {
        let direct = production_transaction();
        let recursive = {
            let (module, _) = super::super::recursive_tests::self_recursive(None, false, 0);
            let ready = super::super::recursive_tests::resolve_ea3d_fixture(
                publish_pretyped_fixture_for_effect_audit(module).unwrap(),
            )
            .unwrap();
            EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
                .unwrap()
        };
        assert_ne!(
            direct.source_binding.identity.canonical_bytes(),
            recursive.source_binding.identity.canonical_bytes()
        );
    }

    #[test]
    fn ea3e_a_072_production_zero_root_path_does_not_charge_proof_search() {
        let transaction = production_transaction();
        for resource in [
            EndpointResource::SimpleProofExtractionWork,
            EndpointResource::GlobalMinimizationCombinations,
            EndpointResource::ProofNodes,
            EndpointResource::ProofPremiseEdges,
            EndpointResource::CanonicalProofBytes,
            EndpointResource::ProofInterningWork,
        ] {
            assert_eq!(transaction.meter.usage(resource), 0);
        }
    }

    #[test]
    fn ea3e_a_073_production_transaction_drops_on_a_512_kib_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| drop(production_transaction()))
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn ea3e_a_074_late_failure_cleans_up_on_a_512_kib_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                assert!(matches!(
                    EndpointRefinementTransaction::production_with_injected_failure(
                        production_ready(),
                        EndpointAnalysisBudgets::default(),
                        EndpointRefinementFailureStage::ExactIdentityValidation,
                    ),
                    Err(EndpointAnalysisError::InjectedFailure(
                        EndpointRefinementFailureStage::ExactIdentityValidation
                    ))
                ));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn ea3e_a_075_architecture_firewall_has_no_typestate_or_backend_dependency() {
        let source = include_str!("effect_endpoint.rs")
            .split("const PROFILE_DOMAIN")
            .nth(1)
            .unwrap()
            .split("mod propagation;")
            .next()
            .unwrap();
        for forbidden in [
            ["pub struct ", "EndpointRefinementTransaction"].concat(),
            ["Ea3e", "ReadyOperationalProgram"].concat(),
            ["Ea3eA", "Ready"].concat(),
            ["crate::", "lir"].concat(),
            ["native", "_jit"].concat(),
            ["runtime", "::"].concat(),
            ["Compiler", "Pipeline"].concat(),
        ] {
            assert!(!source.contains(&forbidden), "found {forbidden}");
        }
    }

    #[test]
    fn ea3e_a_088_canonical_endpoint_authority_ignores_local_allocation_order() {
        let (left_ready, left_definition, left_node) = allocation_perturbed_identity_program(false);
        let (right_ready, right_definition, right_node) =
            allocation_perturbed_identity_program(true);
        assert_ne!(left_definition, right_definition);
        assert_ne!(left_node, right_node);

        let left = EndpointRefinementTransaction::production(
            left_ready,
            EndpointAnalysisBudgets::default(),
        )
        .unwrap();
        let right = EndpointRefinementTransaction::production(
            right_ready,
            EndpointAnalysisBudgets::default(),
        )
        .unwrap();
        assert_eq!(
            left.source_binding.identity.canonical_bytes(),
            right.source_binding.identity.canonical_bytes()
        );
        assert_eq!(left.coordinates.len(), right.coordinates.len());
        for (left_coordinate, right_coordinate) in left.coordinates.iter().zip(&right.coordinates) {
            assert_eq!(left_coordinate.kind, right_coordinate.kind);
            assert_eq!(
                left_coordinate.stable.to_canonical_bytes(),
                right_coordinate.stable.to_canonical_bytes()
            );
        }

        let mut perturbed_binding = right.source_binding.clone();
        let old_expression_ids = perturbed_binding
            .snapshot
            .resolved_expressions
            .iter()
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();
        assert!(old_expression_ids.len() >= 2);
        let expression_remap = old_expression_ids
            .iter()
            .copied()
            .zip(old_expression_ids.iter().rev().copied())
            .collect::<BTreeMap<_, _>>();
        for (expression, node) in perturbed_binding.snapshot.resolved_expressions.iter_mut() {
            assert!(matches!(
                node,
                super::super::ResolvedOperationalExprNode::Local { .. }
            ));
            *expression = expression_remap[expression];
        }
        for (_, summary) in perturbed_binding.snapshot.definition_summaries.iter_mut() {
            let super::super::DefinitionOperationalBody::Acyclic { root } = &mut summary.body
            else {
                panic!("identity fixture contains no recursive summaries");
            };
            *root = expression_remap[root];
        }
        perturbed_binding.identity = source_identity(&perturbed_binding.snapshot).unwrap();
        assert_eq!(
            left.source_binding.identity.canonical_bytes(),
            perturbed_binding.identity.canonical_bytes()
        );
        let perturbed_coordinates = production_coordinates(&perturbed_binding).unwrap();
        assert_eq!(left.coordinates.len(), perturbed_coordinates.len());
        for (left_coordinate, right_coordinate) in
            left.coordinates.iter().zip(&perturbed_coordinates)
        {
            assert_eq!(left_coordinate.kind, right_coordinate.kind);
            assert_eq!(
                left_coordinate.stable.to_canonical_bytes(),
                right_coordinate.stable.to_canonical_bytes()
            );
        }

        let resolved_root = |snapshot: &Ea3dSemanticSnapshot, definition| {
            snapshot
                .definition_summaries
                .iter()
                .find_map(|(_, summary)| {
                    if summary.definition != definition {
                        return None;
                    }
                    match summary.body {
                        super::super::DefinitionOperationalBody::Acyclic { root } => Some(root),
                        super::super::DefinitionOperationalBody::RecursiveEntry { .. } => None,
                    }
                })
                .expect("identity fixture has one acyclic summary root")
        };
        let left_root = resolved_root(&left.source_binding.snapshot, left_definition);
        let right_root = resolved_root(&perturbed_binding.snapshot, right_definition);
        assert_ne!(left_root, right_root);
        let stable_root = |coordinates: &[ConservativeEndpointCoordinate], root| {
            coordinates
                .iter()
                .find_map(|coordinate| {
                    (coordinate.current_artifact_index
                        == CurrentArtifactEndpointIndex::ResolvedExpression(root))
                    .then(|| coordinate.stable.clone())
                })
                .expect("resolved root has one canonical endpoint coordinate")
        };
        let left_coordinate = stable_root(&left.coordinates, left_root);
        let right_coordinate = stable_root(&perturbed_coordinates, right_root);

        let left_conclusion = EndpointConclusionKey {
            domain: EndpointFactDomain::Reachability,
            subject: EndpointConclusionSubject::ProvenUnreachable,
            occurrence_or_region: left_coordinate,
            control_outcome: None,
        };
        let right_conclusion = EndpointConclusionKey {
            domain: EndpointFactDomain::Reachability,
            subject: EndpointConclusionSubject::ProvenUnreachable,
            occurrence_or_region: right_coordinate,
            control_outcome: None,
        };
        assert_eq!(
            left_conclusion.canonical_bytes().unwrap(),
            right_conclusion.canonical_bytes().unwrap()
        );

        let (left_profile, left_source, left_registry) = fixture_profile_and_registry_for_source(
            &[left_conclusion.clone()],
            left.source_binding.identity.clone(),
        );
        let (right_profile, right_source, right_registry) = fixture_profile_and_registry_for_source(
            &[right_conclusion.clone()],
            perturbed_binding.identity.clone(),
        );
        let left_support = EndpointSupportHypergraph::seal(
            &left_profile,
            &left_source,
            &left_registry,
            vec![base_edge(&left_registry, &left_conclusion)],
            &mut meter(),
        )
        .unwrap();
        let right_support = EndpointSupportHypergraph::seal(
            &right_profile,
            &right_source,
            &right_registry,
            vec![base_edge(&right_registry, &right_conclusion)],
            &mut meter(),
        )
        .unwrap();
        assert_eq!(left_support.edge_bytes, right_support.edge_bytes);
        assert_eq!(left_support.canonical_bytes, right_support.canonical_bytes);

        let left_proof = EndpointProofArena::select(
            &left_conclusion,
            &left_support,
            &left_registry,
            &mut meter(),
        )
        .unwrap();
        let right_proof = EndpointProofArena::select(
            &right_conclusion,
            &right_support,
            &right_registry,
            &mut meter(),
        )
        .unwrap();
        assert_eq!(left_proof.rank, right_proof.rank);
        assert_eq!(
            left_proof.records[left_proof.root].canonical_bytes,
            right_proof.records[right_proof.root].canonical_bytes
        );

        let mut changed_coordinate = left_conclusion.clone();
        changed_coordinate.occurrence_or_region = coordinate("different.stable.path");
        assert_ne!(
            left_conclusion.canonical_bytes().unwrap(),
            changed_coordinate.canonical_bytes().unwrap()
        );
        let fatal = |payload: &[u8]| EndpointConclusionKey {
            domain: EndpointFactDomain::EndpointOutcome,
            subject: EndpointConclusionSubject::ProcessFatal(
                FatalEndpointIdentity::from_payload(payload).unwrap(),
            ),
            occurrence_or_region: left_conclusion.occurrence_or_region.clone(),
            control_outcome: None,
        };
        assert_ne!(
            fatal(b"fatal-a").canonical_bytes().unwrap(),
            fatal(b"fatal-b").canonical_bytes().unwrap()
        );
    }

    #[test]
    fn ea3e_a_089_control_and_scc_local_ids_are_private_indexes_only() {
        let control = control_transaction(PrimitiveId::VectorMap);
        let mut perturbed_control = control.source_binding.clone();
        let original_equation = perturbed_control.snapshot.control_dependencies[0].equation();
        let replacement_equation =
            crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId::new(
                original_equation.index() + 17,
            );
        for manifest in perturbed_control.snapshot.control_dependencies.iter_mut() {
            match manifest {
                crate::compiler::effect_preparation::effect_control::CurrentControlManifest::Traversal(
                    traversal,
                ) => traversal.context.equation = replacement_equation,
                crate::compiler::effect_preparation::effect_control::CurrentControlManifest::Iterate(
                    iterate,
                ) => iterate.equation = replacement_equation,
            }
        }
        for (_, expression) in perturbed_control.snapshot.resolved_expressions.iter_mut() {
            if let super::super::ResolvedOperationalExprNode::Control { equation, .. } = expression
            {
                *equation = replacement_equation;
            }
        }
        for (_, summary) in perturbed_control.snapshot.definition_summaries.iter_mut() {
            if let super::super::OperationalProjectionCompleteness::RecursiveEquationBacked {
                required_control_equations,
                ..
            } = &mut summary.projection_completeness
            {
                for equation in required_control_equations.iter_mut() {
                    if *equation == original_equation {
                        *equation = replacement_equation;
                    }
                }
            }
        }
        perturbed_control.identity = source_identity(&perturbed_control.snapshot).unwrap();
        assert_eq!(
            control.source_binding.identity.canonical_bytes(),
            perturbed_control.identity.canonical_bytes()
        );
        let control_coordinates = production_coordinates(&perturbed_control).unwrap();
        assert_eq!(control.coordinates.len(), control_coordinates.len());
        for (left, right) in control.coordinates.iter().zip(&control_coordinates) {
            assert_eq!(left.kind, right.kind);
            assert_eq!(
                left.stable.to_canonical_bytes(),
                right.stable.to_canonical_bytes()
            );
        }
        assert!(control_coordinates.iter().any(|coordinate| {
            coordinate.current_artifact_index
                == CurrentArtifactEndpointIndex::ControlEquation(replacement_equation)
        }));

        let (module, _) = super::super::recursive_tests::self_recursive(None, false, 0);
        let ready = super::super::recursive_tests::resolve_ea3d_fixture(
            publish_pretyped_fixture_for_effect_audit(module).unwrap(),
        )
        .unwrap();
        let recursive =
            EndpointRefinementTransaction::production(ready, EndpointAnalysisBudgets::default())
                .unwrap();
        let mut perturbed_scc = recursive.source_binding.clone();
        let original_scc = perturbed_scc.snapshot.scc_records[0].0;
        let replacement_scc =
            crate::compiler::effect_scc::OperationalSccId::new(original_scc.index() + 23);
        for (scc, _) in perturbed_scc.snapshot.scc_records.iter_mut() {
            if *scc == original_scc {
                *scc = replacement_scc;
            }
        }
        for dependency in perturbed_scc
            .snapshot
            .scc_condensation_dependencies
            .iter_mut()
        {
            if dependency.dependent == original_scc {
                dependency.dependent = replacement_scc;
            }
            if dependency.dependency == original_scc {
                dependency.dependency = replacement_scc;
            }
        }
        for scc in perturbed_scc.snapshot.scc_resolution_order.iter_mut() {
            if *scc == original_scc {
                *scc = replacement_scc;
            }
        }
        for (_, expression) in perturbed_scc.snapshot.resolved_expressions.iter_mut() {
            if let super::super::ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc, ..
            } = expression
                && *scc == original_scc
            {
                *scc = replacement_scc;
            }
        }
        for (_, summary) in perturbed_scc.snapshot.definition_summaries.iter_mut() {
            if let super::super::DefinitionOperationalBody::RecursiveEntry { scc, .. } =
                &mut summary.body
                && *scc == original_scc
            {
                *scc = replacement_scc;
            }
        }
        for (_, equations) in perturbed_scc.snapshot.equation_sets.iter_mut() {
            if equations.scc == original_scc {
                equations.scc = replacement_scc;
            }
        }
        for (scc, _) in perturbed_scc.snapshot.equation_sets_by_scc.iter_mut() {
            if *scc == original_scc {
                *scc = replacement_scc;
            }
        }
        for dependency in perturbed_scc.snapshot.internal_dependencies.iter_mut() {
            if dependency.source_scc == original_scc {
                dependency.source_scc = replacement_scc;
            }
        }
        for dependency in perturbed_scc.snapshot.external_dependencies.iter_mut() {
            if dependency.source_scc == original_scc {
                dependency.source_scc = replacement_scc;
            }
        }
        for dependency in perturbed_scc.snapshot.protocol_dependencies.iter_mut() {
            if dependency.source_scc == original_scc {
                dependency.source_scc = replacement_scc;
            }
        }
        perturbed_scc.identity = source_identity(&perturbed_scc.snapshot).unwrap();
        assert_eq!(
            recursive.source_binding.identity.canonical_bytes(),
            perturbed_scc.identity.canonical_bytes()
        );
        let scc_coordinates = production_coordinates(&perturbed_scc).unwrap();
        assert_eq!(recursive.coordinates.len(), scc_coordinates.len());
        for (left, right) in recursive.coordinates.iter().zip(&scc_coordinates) {
            assert_eq!(left.kind, right.kind);
            assert_eq!(
                left.stable.to_canonical_bytes(),
                right.stable.to_canonical_bytes()
            );
        }
    }

    macro_rules! injected_failure_test {
        ($name:ident, $stage:ident) => {
            #[test]
            fn $name() {
                assert!(matches!(
                    EndpointRefinementTransaction::production_with_injected_failure(
                        production_ready(),
                        EndpointAnalysisBudgets::default(),
                        EndpointRefinementFailureStage::$stage,
                    ),
                    Err(EndpointAnalysisError::InjectedFailure(
                        EndpointRefinementFailureStage::$stage
                    ))
                ));
            }
        };
    }

    injected_failure_test!(
        ea3e_a_076_failure_after_source_validation_is_atomic,
        SourceValidation
    );
    injected_failure_test!(
        ea3e_a_077_failure_after_profile_sealing_is_atomic,
        ProfileSealing
    );
    injected_failure_test!(
        ea3e_a_078_failure_after_witness_collection_is_atomic,
        WitnessCollection
    );
    injected_failure_test!(
        ea3e_a_079_failure_after_fact_initialization_is_atomic,
        FactInitialization
    );
    injected_failure_test!(
        ea3e_a_080_failure_after_support_construction_is_atomic,
        SupportConstruction
    );
    injected_failure_test!(
        ea3e_a_081_failure_after_proof_extraction_boundary_is_atomic,
        ProofExtraction
    );
    injected_failure_test!(
        ea3e_a_082_failure_after_proof_interning_boundary_is_atomic,
        ProofInterning
    );
    injected_failure_test!(
        ea3e_a_083_failure_after_global_minimization_boundary_is_atomic,
        GlobalMinimization
    );
    injected_failure_test!(
        ea3e_a_084_failure_after_proof_validation_boundary_is_atomic,
        ProofValidation
    );
    injected_failure_test!(
        ea3e_a_085_failure_after_outcome_construction_is_atomic,
        OutcomeConstruction
    );
    injected_failure_test!(
        ea3e_a_086_failure_after_exact_identity_validation_is_atomic,
        ExactIdentityValidation
    );
    injected_failure_test!(
        ea3e_a_087_failure_after_private_final_validation_is_atomic,
        FinalValidation
    );
}

#[cfg(test)]
mod prefix_cache_tests;
