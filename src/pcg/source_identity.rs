//! Stable source-declaration authority for the bounded UL-CM-I2A checkpoint.
//!
//! These records are target-independent declaration lineage. They deliberately
//! exclude physical paths, source spans, graph IDs, content digests, V4
//! topology, and backend facts. Construction is only available through the
//! validated source identity context and the binding/monomorphization passes.

use crate::pcg::ids::DefId;
use crate::pcg::module::MonoCatModule;
use std::collections::{BTreeMap, BTreeSet};

/// Nonsemantic observation events for the private I2-P-A resource proof.
///
/// The source-identity layer owns this neutral vocabulary so frozen I2A never
/// depends on I2-P-A readiness, identity, limit, or error types. The observed
/// entry point below is private to the crate; the ordinary frozen entry point
/// remains unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceIdentityObservationV1 {
    RecordVisit,
    CanonicalByteRead,
    CanonicalByteWrite,
    Operation,
    Ordering,
    RecordReservation,
}

#[derive(Debug)]
pub(crate) enum ObservedSourceIdentityErrorV1 {
    Semantic(SourceIdentityError),
    ObservationInterrupted,
}

impl From<SourceIdentityError> for ObservedSourceIdentityErrorV1 {
    fn from(error: SourceIdentityError) -> Self {
        Self::Semantic(error)
    }
}

type SourceIdentityObserverV1<'a> =
    dyn FnMut(SourceIdentityObservationV1, usize) -> Result<(), ()> + 'a;

fn observe_source_identity(
    observer: &mut SourceIdentityObserverV1<'_>,
    event: SourceIdentityObservationV1,
    amount: usize,
) -> Result<(), ObservedSourceIdentityErrorV1> {
    observer(event, amount).map_err(|()| ObservedSourceIdentityErrorV1::ObservationInterrupted)
}

const MAX_SOURCE_UNITS: usize = 16_384;
const MAX_IMPORT_EDGES: usize = 65_536;
const MAX_DECLARATIONS: usize = 65_536;
const MAX_PARAMETER_BINDERS: usize = 262_144;
const MAX_IDENTITY_WORK: usize = 1_048_576;
const MAX_AGGREGATE_WORK: usize = 4_194_304;
const MAX_CANONICAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_SEGMENTS_PER_COORDINATE: usize = 256;
const MAX_SEGMENT_BYTES: usize = 64 * 1024;
const MAX_LEXICAL_DEPTH: usize = 256;

const CONTEXT_DOMAIN: &[u8] = b"LOOM\0SOURCE_COMPILATION_IDENTITY_CONTEXT\0V1";
const NAMESPACE_DOMAIN: &[u8] = b"LOOM\0SOURCE_NAMESPACE\0V1";
const UNIT_DOMAIN: &[u8] = b"LOOM\0SOURCE_COMPILATION_UNIT\0V1";
const BINDING_SCOPE_DOMAIN: &[u8] = b"LOOM\0BINDING_SCOPE\0V1";
const DECLARATION_DOMAIN: &[u8] = b"LOOM\0SOURCE_DECLARATION\0V1";
const BOUND_DOMAIN: &[u8] = b"LOOM\0BOUND_DECLARATION_AUTHORITY\0V1";
const SPECIALIZATION_DOMAIN: &[u8] = b"LOOM\0SEMANTIC_SPECIALIZATION\0V1";
const EXECUTABLE_DOMAIN: &[u8] = b"LOOM\0EXECUTABLE_DEFINITION\0V1";
const SEMANTIC_OBJECT_DOMAIN: &[u8] = b"LOOM\0SEMANTIC_OBJECT\0V1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StableSourceIdentityFingerprintV1([u64; 4]);

fn stable_digest(bytes: &[u8]) -> StableSourceIdentityFingerprintV1 {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    for (index, byte) in bytes.iter().enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    StableSourceIdentityFingerprintV1(lanes)
}

fn write_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), SourceIdentityError> {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| SourceIdentityError::CanonicalLengthOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn write_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), SourceIdentityError> {
    write_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn write_segments(bytes: &mut Vec<u8>, segments: &[String]) -> Result<(), SourceIdentityError> {
    write_len(bytes, segments.len())?;
    for segment in segments {
        write_bytes(bytes, segment.as_bytes())?;
    }
    Ok(())
}

fn write_len_observed(
    bytes: &mut Vec<u8>,
    value: usize,
    observer: &mut SourceIdentityObserverV1<'_>,
) -> Result<(), ObservedSourceIdentityErrorV1> {
    observe_source_identity(
        observer,
        SourceIdentityObservationV1::CanonicalByteWrite,
        std::mem::size_of::<u64>(),
    )?;
    write_len(bytes, value).map_err(Into::into)
}

fn write_bytes_observed(
    bytes: &mut Vec<u8>,
    value: &[u8],
    observer: &mut SourceIdentityObserverV1<'_>,
) -> Result<(), ObservedSourceIdentityErrorV1> {
    observe_source_identity(
        observer,
        SourceIdentityObservationV1::CanonicalByteRead,
        value.len(),
    )?;
    write_len_observed(bytes, value.len(), observer)?;
    observe_source_identity(
        observer,
        SourceIdentityObservationV1::CanonicalByteWrite,
        value.len(),
    )?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn emit_bytes_observed(
    bytes: &mut Vec<u8>,
    value: &[u8],
    observer: &mut SourceIdentityObserverV1<'_>,
) -> Result<(), ObservedSourceIdentityErrorV1> {
    observe_source_identity(
        observer,
        SourceIdentityObservationV1::CanonicalByteWrite,
        value.len(),
    )?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn write_segments_observed(
    bytes: &mut Vec<u8>,
    segments: &[String],
    observer: &mut SourceIdentityObserverV1<'_>,
) -> Result<(), ObservedSourceIdentityErrorV1> {
    write_len_observed(bytes, segments.len(), observer)?;
    for segment in segments {
        observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
        write_bytes_observed(bytes, segment.as_bytes(), observer)?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct StableIdentityV1 {
    bytes: Box<[u8]>,
    digest: StableSourceIdentityFingerprintV1,
}

impl StableIdentityV1 {
    fn mint(domain: &[u8], payload: Vec<u8>) -> Result<Self, SourceIdentityError> {
        let capacity = domain
            .len()
            .checked_add(payload.len())
            .ok_or(SourceIdentityError::CanonicalLengthOverflow)?;
        if capacity > MAX_CANONICAL_BYTES {
            return Err(SourceIdentityError::ResourceLimitExceeded {
                resource: "canonical bytes",
                limit: MAX_CANONICAL_BYTES,
            });
        }
        let mut bytes = Vec::with_capacity(capacity);
        bytes.extend_from_slice(domain);
        bytes.extend_from_slice(&payload);
        let digest = stable_digest(&bytes);
        Ok(Self {
            bytes: bytes.into_boxed_slice(),
            digest,
        })
    }

    fn canonical_bytes(&self) -> &[u8] {
        &self.bytes
    }

    fn fingerprint(&self) -> StableSourceIdentityFingerprintV1 {
        self.digest
    }

    fn validate(&self) -> Result<(), SourceIdentityError> {
        if stable_digest(&self.bytes) != self.digest {
            return Err(SourceIdentityError::CorruptStoredIdentity);
        }
        Ok(())
    }

    fn mint_observed(
        domain: &[u8],
        payload: Vec<u8>,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        let output_len = domain
            .len()
            .checked_add(payload.len())
            .ok_or(SourceIdentityError::CanonicalLengthOverflow)?;
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteWrite,
            output_len,
        )?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            output_len,
        )?;
        Self::mint(domain, payload).map_err(Into::into)
    }

    fn validate_observed(
        &self,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<(), ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            self.bytes.len(),
        )?;
        self.validate().map_err(Into::into)
    }
}

macro_rules! stable_identity {
    ($name:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(StableIdentityV1);

        impl $name {
            pub fn canonical_bytes(&self) -> &[u8] {
                self.0.canonical_bytes()
            }

            pub fn fingerprint(&self) -> StableSourceIdentityFingerprintV1 {
                self.0.fingerprint()
            }
        }
    };
}

stable_identity!(StableSourceNamespaceIdentityV1);
stable_identity!(StableSourceCompilationUnitIdentityV1);
stable_identity!(StableBindingScopeIdentityV1);
stable_identity!(StableSourceDeclarationIdentityV1);
stable_identity!(StableBoundDeclarationAuthorityV1);
stable_identity!(StableSemanticSpecializationIdentityV1);
stable_identity!(StableExecutableDefinitionIdentityV1);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LogicalSourceUnitCoordinateV1 {
    segments: Box<[String]>,
}

impl LogicalSourceUnitCoordinateV1 {
    pub fn new(segments: Vec<String>) -> Result<Self, SourceIdentityError> {
        validate_segments("logical source unit", &segments)?;
        Ok(Self {
            segments: segments.into_boxed_slice(),
        })
    }

    pub fn segments(&self) -> &[String] {
        &self.segments
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ImportEdgeCoordinateV1 {
    importing_unit: LogicalSourceUnitCoordinateV1,
    import_segments: Box<[String]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceImportIdentityMappingV1 {
    importing_unit: LogicalSourceUnitCoordinateV1,
    import_segments: Box<[String]>,
    imported_unit: LogicalSourceUnitCoordinateV1,
}

impl SourceImportIdentityMappingV1 {
    pub fn new(
        importing_unit: Vec<String>,
        import_segments: Vec<String>,
        imported_unit: Vec<String>,
    ) -> Result<Self, SourceIdentityError> {
        validate_segments("import edge", &import_segments)?;
        Ok(Self {
            importing_unit: LogicalSourceUnitCoordinateV1::new(importing_unit)?,
            import_segments: import_segments.into_boxed_slice(),
            imported_unit: LogicalSourceUnitCoordinateV1::new(imported_unit)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCompilationIdentityContextV1 {
    namespace_segments: Box<[String]>,
    entry_unit: LogicalSourceUnitCoordinateV1,
    imports: BTreeMap<ImportEdgeCoordinateV1, LogicalSourceUnitCoordinateV1>,
    unit_identities: BTreeMap<LogicalSourceUnitCoordinateV1, StableSourceCompilationUnitIdentityV1>,
    namespace_identity: StableSourceNamespaceIdentityV1,
    binding_scope_identity: StableBindingScopeIdentityV1,
    identity: StableIdentityV1,
}

impl SourceCompilationIdentityContextV1 {
    /// Private preparatory acquisition: stored extents, without reconstruction
    /// or exposing source-context identities. The caller accounts for the query.
    pub(crate) fn acquisition_extents(&self) -> [usize; 2] {
        [self.imports.len(), self.unit_identities.len()]
    }

    pub fn new(
        namespace_segments: Vec<String>,
        entry_unit: Vec<String>,
        import_mappings: Vec<SourceImportIdentityMappingV1>,
    ) -> Result<Self, SourceIdentityError> {
        validate_segments("source namespace", &namespace_segments)?;
        let entry_unit = LogicalSourceUnitCoordinateV1::new(entry_unit)?;
        if import_mappings.len() > MAX_IMPORT_EDGES {
            return Err(SourceIdentityError::ResourceLimitExceeded {
                resource: "import edges",
                limit: MAX_IMPORT_EDGES,
            });
        }

        let mut namespace_payload = vec![1];
        write_segments(&mut namespace_payload, &namespace_segments)?;
        let namespace_identity = StableSourceNamespaceIdentityV1(StableIdentityV1::mint(
            NAMESPACE_DOMAIN,
            namespace_payload,
        )?);

        let mut imports = BTreeMap::new();
        let mut units = BTreeSet::from([entry_unit.clone()]);
        for mapping in import_mappings {
            let edge = ImportEdgeCoordinateV1 {
                importing_unit: mapping.importing_unit.clone(),
                import_segments: mapping.import_segments,
            };
            if imports
                .insert(edge.clone(), mapping.imported_unit.clone())
                .is_some()
            {
                return Err(SourceIdentityError::DuplicateImportEdge {
                    importing_unit: edge.importing_unit,
                    import_segments: edge.import_segments,
                });
            }
            units.insert(mapping.importing_unit);
            units.insert(mapping.imported_unit);
        }
        if units.len() > MAX_SOURCE_UNITS {
            return Err(SourceIdentityError::ResourceLimitExceeded {
                resource: "source units",
                limit: MAX_SOURCE_UNITS,
            });
        }

        let mut unit_identities = BTreeMap::new();
        for unit in units {
            let mut payload = vec![1];
            write_bytes(&mut payload, namespace_identity.canonical_bytes())?;
            write_segments(&mut payload, unit.segments())?;
            unit_identities.insert(
                unit,
                StableSourceCompilationUnitIdentityV1(StableIdentityV1::mint(
                    UNIT_DOMAIN,
                    payload,
                )?),
            );
        }
        let entry_identity = unit_identities
            .get(&entry_unit)
            .expect("entry unit was inserted");
        let mut scope_payload = vec![1];
        write_bytes(&mut scope_payload, namespace_identity.canonical_bytes())?;
        write_bytes(&mut scope_payload, entry_identity.canonical_bytes())?;
        let binding_scope_identity = StableBindingScopeIdentityV1(StableIdentityV1::mint(
            BINDING_SCOPE_DOMAIN,
            scope_payload,
        )?);

        let mut context_payload = vec![1];
        write_bytes(&mut context_payload, namespace_identity.canonical_bytes())?;
        write_segments(&mut context_payload, entry_unit.segments())?;
        write_len(&mut context_payload, imports.len())?;
        for (edge, imported) in &imports {
            write_segments(&mut context_payload, edge.importing_unit.segments())?;
            write_segments(&mut context_payload, &edge.import_segments)?;
            write_segments(&mut context_payload, imported.segments())?;
        }
        let identity = StableIdentityV1::mint(CONTEXT_DOMAIN, context_payload)?;

        let context = Self {
            namespace_segments: namespace_segments.into_boxed_slice(),
            entry_unit,
            imports,
            unit_identities,
            namespace_identity,
            binding_scope_identity,
            identity,
        };
        let canonical_bytes = context.unit_identities.values().try_fold(
            context
                .identity
                .canonical_bytes()
                .len()
                .checked_add(context.namespace_identity.canonical_bytes().len())
                .and_then(|value| {
                    value.checked_add(context.binding_scope_identity.canonical_bytes().len())
                })
                .ok_or(SourceIdentityError::ResourceCounterOverflow)?,
            |total, identity| {
                total
                    .checked_add(identity.canonical_bytes().len())
                    .ok_or(SourceIdentityError::ResourceCounterOverflow)
            },
        )?;
        enforce_limit("canonical bytes", canonical_bytes, MAX_CANONICAL_BYTES)?;
        let aggregate_work = canonical_bytes
            .checked_add(context.imports.len())
            .and_then(|value| value.checked_add(context.unit_identities.len()))
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        enforce_limit(
            "aggregate source identity work",
            aggregate_work,
            MAX_AGGREGATE_WORK,
        )?;
        Ok(context)
    }

    pub fn canonical_bytes(&self) -> &[u8] {
        self.identity.canonical_bytes()
    }

    pub fn fingerprint(&self) -> StableSourceIdentityFingerprintV1 {
        self.identity.fingerprint()
    }

    pub fn entry_unit(&self) -> &LogicalSourceUnitCoordinateV1 {
        &self.entry_unit
    }

    pub fn namespace_segments(&self) -> &[String] {
        &self.namespace_segments
    }

    pub(crate) fn binding_scope_identity(&self) -> &StableBindingScopeIdentityV1 {
        &self.binding_scope_identity
    }

    pub(crate) fn unit_identity(
        &self,
        unit: &LogicalSourceUnitCoordinateV1,
    ) -> Result<&StableSourceCompilationUnitIdentityV1, SourceIdentityError> {
        self.unit_identities
            .get(unit)
            .ok_or_else(|| SourceIdentityError::UnknownLogicalUnit(unit.clone()))
    }

    pub(crate) fn resolve_import(
        &self,
        importing_unit: &LogicalSourceUnitCoordinateV1,
        import_segments: &[String],
    ) -> Result<LogicalSourceUnitCoordinateV1, SourceIdentityError> {
        let key = ImportEdgeCoordinateV1 {
            importing_unit: importing_unit.clone(),
            import_segments: import_segments.to_vec().into_boxed_slice(),
        };
        self.imports.get(&key).cloned().ok_or_else(|| {
            SourceIdentityError::MissingImportEdgeMapping {
                importing_unit: importing_unit.clone(),
                import_segments: import_segments.to_vec().into_boxed_slice(),
            }
        })
    }

    pub(crate) fn validate(&self) -> Result<(), SourceIdentityError> {
        self.identity.validate()?;
        self.namespace_identity.0.validate()?;
        self.binding_scope_identity.0.validate()?;
        for identity in self.unit_identities.values() {
            identity.0.validate()?;
        }
        let reconstructed = Self::new(
            self.namespace_segments.to_vec(),
            self.entry_unit.segments().to_vec(),
            self.imports
                .iter()
                .rev()
                .map(|(edge, imported)| SourceImportIdentityMappingV1 {
                    importing_unit: edge.importing_unit.clone(),
                    import_segments: edge.import_segments.clone(),
                    imported_unit: imported.clone(),
                })
                .collect(),
        )?;
        if reconstructed.identity != self.identity
            || reconstructed.namespace_identity != self.namespace_identity
            || reconstructed.binding_scope_identity != self.binding_scope_identity
            || reconstructed.unit_identities != self.unit_identities
        {
            return Err(SourceIdentityError::ReconstructionMismatch);
        }
        collision_check(
            std::iter::once(&self.identity)
                .chain(std::iter::once(&self.namespace_identity.0))
                .chain(std::iter::once(&self.binding_scope_identity.0))
                .chain(self.unit_identities.values().map(|identity| &identity.0)),
        )
    }

    fn new_observed(
        namespace_segments: Vec<String>,
        entry_unit: Vec<String>,
        import_mappings: Vec<SourceImportIdentityMappingV1>,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        validate_segments("source namespace", &namespace_segments)?;
        let entry_unit = LogicalSourceUnitCoordinateV1::new(entry_unit)?;
        if import_mappings.len() > MAX_IMPORT_EDGES {
            return Err(SourceIdentityError::ResourceLimitExceeded {
                resource: "import edges",
                limit: MAX_IMPORT_EDGES,
            }
            .into());
        }

        let mut namespace_payload = Vec::new();
        emit_bytes_observed(&mut namespace_payload, &[1], observer)?;
        write_segments_observed(&mut namespace_payload, &namespace_segments, observer)?;
        let namespace_identity = StableSourceNamespaceIdentityV1(StableIdentityV1::mint_observed(
            NAMESPACE_DOMAIN,
            namespace_payload,
            observer,
        )?);

        let mut imports = BTreeMap::new();
        observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 1)?;
        let mut units = BTreeSet::from([entry_unit.clone()]);
        for mapping in import_mappings {
            observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
            let edge = ImportEdgeCoordinateV1 {
                importing_unit: mapping.importing_unit.clone(),
                import_segments: mapping.import_segments,
            };
            observe_source_identity(observer, SourceIdentityObservationV1::Ordering, 1)?;
            observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 1)?;
            if imports
                .insert(edge.clone(), mapping.imported_unit.clone())
                .is_some()
            {
                return Err(SourceIdentityError::DuplicateImportEdge {
                    importing_unit: edge.importing_unit,
                    import_segments: edge.import_segments,
                }
                .into());
            }
            observe_source_identity(observer, SourceIdentityObservationV1::Ordering, 2)?;
            observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 2)?;
            units.insert(mapping.importing_unit);
            units.insert(mapping.imported_unit);
        }
        if units.len() > MAX_SOURCE_UNITS {
            return Err(SourceIdentityError::ResourceLimitExceeded {
                resource: "source units",
                limit: MAX_SOURCE_UNITS,
            }
            .into());
        }

        let mut unit_identities = BTreeMap::new();
        for unit in units {
            observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
            let mut payload = Vec::new();
            emit_bytes_observed(&mut payload, &[1], observer)?;
            write_bytes_observed(&mut payload, namespace_identity.canonical_bytes(), observer)?;
            write_segments_observed(&mut payload, unit.segments(), observer)?;
            let identity = StableSourceCompilationUnitIdentityV1(StableIdentityV1::mint_observed(
                UNIT_DOMAIN,
                payload,
                observer,
            )?);
            observe_source_identity(observer, SourceIdentityObservationV1::Ordering, 1)?;
            observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 1)?;
            unit_identities.insert(unit, identity);
        }
        let entry_identity = unit_identities
            .get(&entry_unit)
            .expect("entry unit was inserted");
        let mut scope_payload = Vec::new();
        emit_bytes_observed(&mut scope_payload, &[1], observer)?;
        write_bytes_observed(
            &mut scope_payload,
            namespace_identity.canonical_bytes(),
            observer,
        )?;
        write_bytes_observed(
            &mut scope_payload,
            entry_identity.canonical_bytes(),
            observer,
        )?;
        let binding_scope_identity = StableBindingScopeIdentityV1(StableIdentityV1::mint_observed(
            BINDING_SCOPE_DOMAIN,
            scope_payload,
            observer,
        )?);

        let mut context_payload = Vec::new();
        emit_bytes_observed(&mut context_payload, &[1], observer)?;
        write_bytes_observed(
            &mut context_payload,
            namespace_identity.canonical_bytes(),
            observer,
        )?;
        write_segments_observed(&mut context_payload, entry_unit.segments(), observer)?;
        write_len_observed(&mut context_payload, imports.len(), observer)?;
        for (edge, imported) in &imports {
            observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
            write_segments_observed(
                &mut context_payload,
                edge.importing_unit.segments(),
                observer,
            )?;
            write_segments_observed(&mut context_payload, &edge.import_segments, observer)?;
            write_segments_observed(&mut context_payload, imported.segments(), observer)?;
        }
        let identity = StableIdentityV1::mint_observed(CONTEXT_DOMAIN, context_payload, observer)?;

        let context = Self {
            namespace_segments: namespace_segments.into_boxed_slice(),
            entry_unit,
            imports,
            unit_identities,
            namespace_identity,
            binding_scope_identity,
            identity,
        };
        let canonical_bytes = context.unit_identities.values().try_fold(
            context
                .identity
                .canonical_bytes()
                .len()
                .checked_add(context.namespace_identity.canonical_bytes().len())
                .and_then(|value| {
                    value.checked_add(context.binding_scope_identity.canonical_bytes().len())
                })
                .ok_or(SourceIdentityError::ResourceCounterOverflow)?,
            |total, identity| {
                total
                    .checked_add(identity.canonical_bytes().len())
                    .ok_or(SourceIdentityError::ResourceCounterOverflow)
            },
        )?;
        enforce_limit("canonical bytes", canonical_bytes, MAX_CANONICAL_BYTES)?;
        let aggregate_work = canonical_bytes
            .checked_add(context.imports.len())
            .and_then(|value| value.checked_add(context.unit_identities.len()))
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        enforce_limit(
            "aggregate source identity work",
            aggregate_work,
            MAX_AGGREGATE_WORK,
        )?;
        Ok(context)
    }

    fn validate_observed(
        &self,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<(), ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        self.identity.validate_observed(observer)?;
        self.namespace_identity.0.validate_observed(observer)?;
        self.binding_scope_identity.0.validate_observed(observer)?;
        for identity in self.unit_identities.values() {
            observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
            identity.0.validate_observed(observer)?;
        }
        let cloned_coordinate_bytes = self
            .namespace_segments
            .iter()
            .chain(self.entry_unit.segments())
            .chain(self.imports.iter().flat_map(|(edge, imported)| {
                edge.importing_unit
                    .segments()
                    .iter()
                    .chain(edge.import_segments.iter())
                    .chain(imported.segments().iter())
            }))
            .try_fold(0usize, |total, segment| {
                total
                    .checked_add(segment.len())
                    .ok_or(SourceIdentityError::ResourceCounterOverflow)
            })?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            cloned_coordinate_bytes,
        )?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteWrite,
            cloned_coordinate_bytes,
        )?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::RecordReservation,
            self.namespace_segments
                .len()
                .checked_add(self.entry_unit.segments().len())
                .and_then(|value| value.checked_add(self.imports.len()))
                .ok_or(SourceIdentityError::ResourceCounterOverflow)?,
        )?;
        let reconstructed = Self::new_observed(
            self.namespace_segments.to_vec(),
            self.entry_unit.segments().to_vec(),
            self.imports
                .iter()
                .rev()
                .map(|(edge, imported)| SourceImportIdentityMappingV1 {
                    importing_unit: edge.importing_unit.clone(),
                    import_segments: edge.import_segments.clone(),
                    imported_unit: imported.clone(),
                })
                .collect(),
            observer,
        )?;
        for (left, right) in [
            (&reconstructed.identity, &self.identity),
            (
                &reconstructed.namespace_identity.0,
                &self.namespace_identity.0,
            ),
            (
                &reconstructed.binding_scope_identity.0,
                &self.binding_scope_identity.0,
            ),
        ] {
            observe_source_identity(
                observer,
                SourceIdentityObservationV1::CanonicalByteRead,
                left.canonical_bytes().len(),
            )?;
            if left != right {
                return Err(SourceIdentityError::ReconstructionMismatch.into());
            }
        }
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::Ordering,
            self.unit_identities.len(),
        )?;
        let stored_map_bytes =
            self.unit_identities
                .values()
                .try_fold(0usize, |total, identity| {
                    total
                        .checked_add(identity.canonical_bytes().len())
                        .ok_or(SourceIdentityError::ResourceCounterOverflow)
                })?;
        let reconstructed_map_bytes =
            reconstructed
                .unit_identities
                .values()
                .try_fold(0usize, |total, identity| {
                    total
                        .checked_add(identity.canonical_bytes().len())
                        .ok_or(SourceIdentityError::ResourceCounterOverflow)
                })?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            stored_map_bytes.max(reconstructed_map_bytes),
        )?;
        if reconstructed.unit_identities != self.unit_identities {
            return Err(SourceIdentityError::ReconstructionMismatch.into());
        }
        collision_check_observed(
            std::iter::once(&self.identity)
                .chain(std::iter::once(&self.namespace_identity.0))
                .chain(std::iter::once(&self.binding_scope_identity.0))
                .chain(self.unit_identities.values().map(|identity| &identity.0)),
            observer,
        )
    }
}

fn validate_segments(kind: &'static str, segments: &[String]) -> Result<(), SourceIdentityError> {
    if segments.is_empty() || segments.len() > MAX_SEGMENTS_PER_COORDINATE {
        return Err(SourceIdentityError::InvalidCoordinate(kind));
    }
    for segment in segments {
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.len() > MAX_SEGMENT_BYTES
            || segment.contains('/')
            || segment.contains('\\')
            || segment.contains(':')
        {
            return Err(SourceIdentityError::InvalidCoordinate(kind));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SourceDeclarationKindV1 {
    NamedRootFunction,
}

impl SourceDeclarationKindV1 {
    fn tag(self) -> u8 {
        match self {
            Self::NamedRootFunction => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceRootDeclarationOriginV1 {
    logical_unit: LogicalSourceUnitCoordinateV1,
    unit_identity: StableSourceCompilationUnitIdentityV1,
    kind: SourceDeclarationKindV1,
    exact_name: Box<str>,
    declaration_identity: StableSourceDeclarationIdentityV1,
}

impl SourceRootDeclarationOriginV1 {
    pub(crate) fn named_root(
        context: &SourceCompilationIdentityContextV1,
        logical_unit: LogicalSourceUnitCoordinateV1,
        exact_name: String,
    ) -> Result<Self, SourceIdentityError> {
        if exact_name.is_empty() || exact_name == "_" {
            return Err(SourceIdentityError::AnonymousSourceDeclaration);
        }
        let unit_identity = context.unit_identity(&logical_unit)?.clone();
        let kind = SourceDeclarationKindV1::NamedRootFunction;
        let mut payload = vec![1, kind.tag()];
        write_bytes(&mut payload, unit_identity.canonical_bytes())?;
        write_bytes(&mut payload, exact_name.as_bytes())?;
        let declaration_identity =
            StableSourceDeclarationIdentityV1(StableIdentityV1::mint(DECLARATION_DOMAIN, payload)?);
        Ok(Self {
            logical_unit,
            unit_identity,
            kind,
            exact_name: exact_name.into_boxed_str(),
            declaration_identity,
        })
    }

    pub fn unit_identity(&self) -> &StableSourceCompilationUnitIdentityV1 {
        &self.unit_identity
    }

    pub fn kind(&self) -> SourceDeclarationKindV1 {
        self.kind
    }

    pub fn exact_name(&self) -> &str {
        &self.exact_name
    }

    pub fn declaration_identity(&self) -> &StableSourceDeclarationIdentityV1 {
        &self.declaration_identity
    }

    fn reconstruct(
        &self,
        context: &SourceCompilationIdentityContextV1,
    ) -> Result<Self, SourceIdentityError> {
        Self::named_root(
            context,
            self.logical_unit.clone(),
            self.exact_name.to_string(),
        )
    }

    fn named_root_observed(
        context: &SourceCompilationIdentityContextV1,
        logical_unit: LogicalSourceUnitCoordinateV1,
        exact_name: String,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        if exact_name.is_empty() || exact_name == "_" {
            return Err(SourceIdentityError::AnonymousSourceDeclaration.into());
        }
        let unit_identity = context.unit_identity(&logical_unit)?.clone();
        let kind = SourceDeclarationKindV1::NamedRootFunction;
        let mut payload = Vec::new();
        emit_bytes_observed(&mut payload, &[1, kind.tag()], observer)?;
        write_bytes_observed(&mut payload, unit_identity.canonical_bytes(), observer)?;
        write_bytes_observed(&mut payload, exact_name.as_bytes(), observer)?;
        let declaration_identity = StableSourceDeclarationIdentityV1(
            StableIdentityV1::mint_observed(DECLARATION_DOMAIN, payload, observer)?,
        );
        Ok(Self {
            logical_unit,
            unit_identity,
            kind,
            exact_name: exact_name.into_boxed_str(),
            declaration_identity,
        })
    }

    fn reconstruct_observed(
        &self,
        context: &SourceCompilationIdentityContextV1,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        Self::named_root_observed(
            context,
            self.logical_unit.clone(),
            self.exact_name.to_string(),
            observer,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoundDeclarationKindV1 {
    NamedRootFunction,
}

impl BoundDeclarationKindV1 {
    fn tag(self) -> u8 {
        match self {
            Self::NamedRootFunction => 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BoundRootDeclarationAuthorityV1 {
    source: SourceRootDeclarationOriginV1,
    binding_scope: StableBindingScopeIdentityV1,
    bound_kind: BoundDeclarationKindV1,
    logical_parameter_count: u16,
    authority: StableBoundDeclarationAuthorityV1,
}

impl BoundRootDeclarationAuthorityV1 {
    pub(crate) fn bind(
        context: &SourceCompilationIdentityContextV1,
        source: SourceRootDeclarationOriginV1,
        logical_parameter_count: usize,
    ) -> Result<Self, SourceIdentityError> {
        let logical_parameter_count = u16::try_from(logical_parameter_count)
            .map_err(|_| SourceIdentityError::ParameterCountOverflow(logical_parameter_count))?;
        let bound_kind = BoundDeclarationKindV1::NamedRootFunction;
        let binding_scope = context.binding_scope_identity().clone();
        let mut payload = vec![1, bound_kind.tag()];
        write_bytes(
            &mut payload,
            source.declaration_identity().canonical_bytes(),
        )?;
        write_bytes(&mut payload, binding_scope.canonical_bytes())?;
        payload.extend_from_slice(&logical_parameter_count.to_le_bytes());
        write_len(&mut payload, usize::from(logical_parameter_count))?;
        for ordinal in 0..logical_parameter_count {
            payload.push(1); // source value parameter
            payload.extend_from_slice(&ordinal.to_le_bytes());
        }
        let authority =
            StableBoundDeclarationAuthorityV1(StableIdentityV1::mint(BOUND_DOMAIN, payload)?);
        Ok(Self {
            source,
            binding_scope,
            bound_kind,
            logical_parameter_count,
            authority,
        })
    }

    pub fn source(&self) -> &SourceRootDeclarationOriginV1 {
        &self.source
    }

    pub fn binding_scope(&self) -> &StableBindingScopeIdentityV1 {
        &self.binding_scope
    }

    pub fn logical_parameter_count(&self) -> u16 {
        self.logical_parameter_count
    }

    pub fn authority(&self) -> &StableBoundDeclarationAuthorityV1 {
        &self.authority
    }

    fn reconstruct(
        &self,
        context: &SourceCompilationIdentityContextV1,
    ) -> Result<Self, SourceIdentityError> {
        let source = self.source.reconstruct(context)?;
        Self::bind(context, source, usize::from(self.logical_parameter_count))
    }

    fn bind_observed(
        context: &SourceCompilationIdentityContextV1,
        source: SourceRootDeclarationOriginV1,
        logical_parameter_count: usize,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        let logical_parameter_count = u16::try_from(logical_parameter_count)
            .map_err(|_| SourceIdentityError::ParameterCountOverflow(logical_parameter_count))?;
        let bound_kind = BoundDeclarationKindV1::NamedRootFunction;
        let binding_scope = context.binding_scope_identity().clone();
        let mut payload = Vec::new();
        emit_bytes_observed(&mut payload, &[1, bound_kind.tag()], observer)?;
        write_bytes_observed(
            &mut payload,
            source.declaration_identity().canonical_bytes(),
            observer,
        )?;
        write_bytes_observed(&mut payload, binding_scope.canonical_bytes(), observer)?;
        emit_bytes_observed(
            &mut payload,
            &logical_parameter_count.to_le_bytes(),
            observer,
        )?;
        write_len_observed(&mut payload, usize::from(logical_parameter_count), observer)?;
        for ordinal in 0..logical_parameter_count {
            observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
            emit_bytes_observed(&mut payload, &[1], observer)?;
            emit_bytes_observed(&mut payload, &ordinal.to_le_bytes(), observer)?;
        }
        let authority = StableBoundDeclarationAuthorityV1(StableIdentityV1::mint_observed(
            BOUND_DOMAIN,
            payload,
            observer,
        )?);
        Ok(Self {
            source,
            binding_scope,
            bound_kind,
            logical_parameter_count,
            authority,
        })
    }

    fn reconstruct_observed(
        &self,
        context: &SourceCompilationIdentityContextV1,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        let source = self.source.reconstruct_observed(context, observer)?;
        Self::bind_observed(
            context,
            source,
            usize::from(self.logical_parameter_count),
            observer,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticSpecializationKindV1 {
    MonomorphicNoSubstitutionV1,
    ExplicitSemanticSubstitutionV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StableSpecializationSemanticObjectIdentityV1(StableIdentityV1);

#[derive(Clone, Debug, PartialEq, Eq)]
struct SemanticSubstitutionEntryV1 {
    parameter_ordinal: u32,
    semantic_object: StableSpecializationSemanticObjectIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum SemanticSpecializationCanonicalFormV1 {
    MonomorphicNoSubstitutionV1,
    // Frozen identity grammar only. Current production deliberately has no
    // constructor or consumer for explicit substitutions.
    #[allow(dead_code)]
    ExplicitSemanticSubstitutionV1(Box<[SemanticSubstitutionEntryV1]>),
}

impl SemanticSpecializationCanonicalFormV1 {
    fn kind(&self) -> SemanticSpecializationKindV1 {
        match self {
            Self::MonomorphicNoSubstitutionV1 => {
                SemanticSpecializationKindV1::MonomorphicNoSubstitutionV1
            }
            Self::ExplicitSemanticSubstitutionV1(_) => {
                SemanticSpecializationKindV1::ExplicitSemanticSubstitutionV1
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SemanticSpecializationRecordV1 {
    form: SemanticSpecializationCanonicalFormV1,
    identity: StableSemanticSpecializationIdentityV1,
}

impl SemanticSpecializationRecordV1 {
    fn monomorphic() -> Result<Self, SourceIdentityError> {
        Self::mint(SemanticSpecializationCanonicalFormV1::MonomorphicNoSubstitutionV1)
    }

    #[cfg(test)]
    fn explicit(entries: Vec<SemanticSubstitutionEntryV1>) -> Result<Self, SourceIdentityError> {
        Self::mint(
            SemanticSpecializationCanonicalFormV1::ExplicitSemanticSubstitutionV1(
                entries.into_boxed_slice(),
            ),
        )
    }

    fn mint(form: SemanticSpecializationCanonicalFormV1) -> Result<Self, SourceIdentityError> {
        let mut payload = vec![1];
        match &form {
            SemanticSpecializationCanonicalFormV1::MonomorphicNoSubstitutionV1 => {
                payload.push(1);
            }
            SemanticSpecializationCanonicalFormV1::ExplicitSemanticSubstitutionV1(entries) => {
                if entries.is_empty() {
                    return Err(SourceIdentityError::EmptyExplicitSemanticSubstitution);
                }
                enforce_limit(
                    "semantic substitution entries",
                    entries.len(),
                    MAX_PARAMETER_BINDERS,
                )?;
                payload.push(2);
                write_len(&mut payload, entries.len())?;
                for (index, entry) in entries.iter().enumerate() {
                    let expected = u32::try_from(index)
                        .map_err(|_| SourceIdentityError::CanonicalLengthOverflow)?;
                    if entry.parameter_ordinal != expected {
                        return Err(SourceIdentityError::NonCanonicalSemanticSubstitution {
                            expected,
                            actual: entry.parameter_ordinal,
                        });
                    }
                    entry.semantic_object.0.validate()?;
                    if !entry
                        .semantic_object
                        .0
                        .canonical_bytes()
                        .starts_with(SEMANTIC_OBJECT_DOMAIN)
                    {
                        return Err(SourceIdentityError::InvalidSemanticObjectIdentity);
                    }
                    let mut record = vec![1]; // declared semantic-parameter role
                    record.extend_from_slice(&entry.parameter_ordinal.to_le_bytes());
                    write_bytes(&mut record, entry.semantic_object.0.canonical_bytes())?;
                    write_bytes(&mut payload, &record)?;
                }
            }
        }
        let identity = StableSemanticSpecializationIdentityV1(StableIdentityV1::mint(
            SPECIALIZATION_DOMAIN,
            payload,
        )?);
        Ok(Self { form, identity })
    }

    fn reconstruct(&self) -> Result<Self, SourceIdentityError> {
        self.identity.0.validate()?;
        let reconstructed = Self::mint(self.form.clone())?;
        if reconstructed != *self {
            return Err(SourceIdentityError::ReconstructionMismatch);
        }
        Ok(reconstructed)
    }

    fn mint_observed(
        form: SemanticSpecializationCanonicalFormV1,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        let mut payload = Vec::new();
        emit_bytes_observed(&mut payload, &[1], observer)?;
        match &form {
            SemanticSpecializationCanonicalFormV1::MonomorphicNoSubstitutionV1 => {
                emit_bytes_observed(&mut payload, &[1], observer)?;
            }
            SemanticSpecializationCanonicalFormV1::ExplicitSemanticSubstitutionV1(entries) => {
                if entries.is_empty() {
                    return Err(SourceIdentityError::EmptyExplicitSemanticSubstitution.into());
                }
                enforce_limit(
                    "semantic substitution entries",
                    entries.len(),
                    MAX_PARAMETER_BINDERS,
                )?;
                emit_bytes_observed(&mut payload, &[2], observer)?;
                write_len_observed(&mut payload, entries.len(), observer)?;
                for (index, entry) in entries.iter().enumerate() {
                    observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
                    let expected = u32::try_from(index)
                        .map_err(|_| SourceIdentityError::CanonicalLengthOverflow)?;
                    if entry.parameter_ordinal != expected {
                        return Err(SourceIdentityError::NonCanonicalSemanticSubstitution {
                            expected,
                            actual: entry.parameter_ordinal,
                        }
                        .into());
                    }
                    entry.semantic_object.0.validate_observed(observer)?;
                    observe_source_identity(
                        observer,
                        SourceIdentityObservationV1::CanonicalByteRead,
                        SEMANTIC_OBJECT_DOMAIN.len(),
                    )?;
                    if !entry
                        .semantic_object
                        .0
                        .canonical_bytes()
                        .starts_with(SEMANTIC_OBJECT_DOMAIN)
                    {
                        return Err(SourceIdentityError::InvalidSemanticObjectIdentity.into());
                    }
                    let mut record = Vec::new();
                    emit_bytes_observed(&mut record, &[1], observer)?;
                    emit_bytes_observed(
                        &mut record,
                        &entry.parameter_ordinal.to_le_bytes(),
                        observer,
                    )?;
                    write_bytes_observed(
                        &mut record,
                        entry.semantic_object.0.canonical_bytes(),
                        observer,
                    )?;
                    write_bytes_observed(&mut payload, &record, observer)?;
                }
            }
        }
        let identity = StableSemanticSpecializationIdentityV1(StableIdentityV1::mint_observed(
            SPECIALIZATION_DOMAIN,
            payload,
            observer,
        )?);
        Ok(Self { form, identity })
    }

    fn reconstruct_observed(
        &self,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        self.identity.0.validate_observed(observer)?;
        let reconstructed = Self::mint_observed(self.form.clone(), observer)?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            self.identity.canonical_bytes().len(),
        )?;
        if reconstructed != *self {
            return Err(SourceIdentityError::ReconstructionMismatch.into());
        }
        Ok(reconstructed)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SourceExecutableDefinitionOriginV1 {
    bound: BoundRootDeclarationAuthorityV1,
    specialization: SemanticSpecializationRecordV1,
    executable: StableExecutableDefinitionIdentityV1,
}

impl SourceExecutableDefinitionOriginV1 {
    pub(crate) fn monomorphic(
        bound: BoundRootDeclarationAuthorityV1,
    ) -> Result<Self, SourceIdentityError> {
        Self::with_specialization(bound, SemanticSpecializationRecordV1::monomorphic()?)
    }

    fn with_specialization(
        bound: BoundRootDeclarationAuthorityV1,
        specialization: SemanticSpecializationRecordV1,
    ) -> Result<Self, SourceIdentityError> {
        let mut executable_payload = vec![1];
        write_bytes(
            &mut executable_payload,
            bound.source().declaration_identity().canonical_bytes(),
        )?;
        write_bytes(
            &mut executable_payload,
            specialization.identity.canonical_bytes(),
        )?;
        let executable = StableExecutableDefinitionIdentityV1(StableIdentityV1::mint(
            EXECUTABLE_DOMAIN,
            executable_payload,
        )?);
        Ok(Self {
            bound,
            specialization,
            executable,
        })
    }

    pub fn bound(&self) -> &BoundRootDeclarationAuthorityV1 {
        &self.bound
    }

    pub fn source_declaration(&self) -> &StableSourceDeclarationIdentityV1 {
        self.bound.source().declaration_identity()
    }

    pub fn specialization(&self) -> &StableSemanticSpecializationIdentityV1 {
        &self.specialization.identity
    }

    pub fn specialization_kind(&self) -> SemanticSpecializationKindV1 {
        self.specialization.form.kind()
    }

    pub fn executable(&self) -> &StableExecutableDefinitionIdentityV1 {
        &self.executable
    }

    pub fn source_kind(&self) -> SourceDeclarationKindV1 {
        self.bound.source().kind()
    }

    fn reconstruct(
        &self,
        context: &SourceCompilationIdentityContextV1,
    ) -> Result<Self, SourceIdentityError> {
        Self::with_specialization(
            self.bound.reconstruct(context)?,
            self.specialization.reconstruct()?,
        )
    }

    fn with_specialization_observed(
        bound: BoundRootDeclarationAuthorityV1,
        specialization: SemanticSpecializationRecordV1,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
        let mut executable_payload = Vec::new();
        emit_bytes_observed(&mut executable_payload, &[1], observer)?;
        write_bytes_observed(
            &mut executable_payload,
            bound.source().declaration_identity().canonical_bytes(),
            observer,
        )?;
        write_bytes_observed(
            &mut executable_payload,
            specialization.identity.canonical_bytes(),
            observer,
        )?;
        let executable = StableExecutableDefinitionIdentityV1(StableIdentityV1::mint_observed(
            EXECUTABLE_DOMAIN,
            executable_payload,
            observer,
        )?);
        Ok(Self {
            bound,
            specialization,
            executable,
        })
    }

    fn reconstruct_observed(
        &self,
        context: &SourceCompilationIdentityContextV1,
        observer: &mut SourceIdentityObserverV1<'_>,
    ) -> Result<Self, ObservedSourceIdentityErrorV1> {
        Self::with_specialization_observed(
            self.bound.reconstruct_observed(context, observer)?,
            self.specialization.reconstruct_observed(observer)?,
            observer,
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SourceIdentityReadinessV1 {
    pub source_units: usize,
    pub import_edges: usize,
    pub declarations: usize,
    pub parameter_binders: usize,
    pub binding_scope_records: usize,
    pub specialization_entries: usize,
    pub identity_work: usize,
    pub canonical_bytes: usize,
    pub aggregate_work: usize,
}

pub(crate) fn independently_validate_module_source_authority(
    module: &MonoCatModule,
) -> Result<SourceIdentityReadinessV1, SourceIdentityError> {
    let Some(context) = module.source_identity_context.as_ref() else {
        return Err(SourceIdentityError::MissingSourceIdentityContext);
    };
    context.validate()?;
    let mut readiness = SourceIdentityReadinessV1 {
        source_units: context.unit_identities.len(),
        import_edges: context.imports.len(),
        binding_scope_records: 1,
        ..SourceIdentityReadinessV1::default()
    };
    let mut identities = Vec::new();
    let mut declaration_keys = BTreeSet::new();
    for definition in module
        .source_definition_authority_required
        .iter()
        .rev()
        .copied()
    {
        let Some(origin) = module
            .source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
        else {
            return Err(SourceIdentityError::MissingDefinitionOrigin(definition));
        };
        let data = &module.definitions[definition];
        if origin.bound().source().exact_name() != data.name {
            return Err(SourceIdentityError::DefinitionNameMismatch(definition));
        }
        if origin.bound().logical_parameter_count() != data.user_parameter_count {
            return Err(SourceIdentityError::ExecutableBoundaryMismatch(definition));
        }
        if origin.specialization_kind() != SemanticSpecializationKindV1::MonomorphicNoSubstitutionV1
        {
            return Err(SourceIdentityError::UnsupportedProductionSpecialization(
                definition,
            ));
        }
        let reconstructed = origin.reconstruct(context)?;
        if reconstructed != *origin {
            return Err(SourceIdentityError::ReconstructionMismatch);
        }
        if !declaration_keys.insert((
            origin.bound().binding_scope().canonical_bytes().to_vec(),
            origin.bound().source().exact_name().as_bytes().to_vec(),
        )) {
            return Err(SourceIdentityError::DuplicateBoundName(
                origin.bound().source().exact_name().to_string(),
            ));
        }
        readiness.declarations = readiness
            .declarations
            .checked_add(1)
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        readiness.specialization_entries = readiness
            .specialization_entries
            .checked_add(1)
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        readiness.parameter_binders = readiness
            .parameter_binders
            .checked_add(usize::from(origin.bound().logical_parameter_count()))
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        identities.extend([
            &origin.bound().source().unit_identity.0,
            &origin.bound().source().declaration_identity.0,
            &origin.bound().binding_scope.0,
            &origin.bound().authority.0,
            &origin.specialization.identity.0,
            &origin.executable.0,
        ]);
    }
    enforce_limit("declarations", readiness.declarations, MAX_DECLARATIONS)?;
    enforce_limit(
        "specialization entries",
        readiness.specialization_entries,
        MAX_DECLARATIONS,
    )?;
    enforce_limit(
        "parameter binder records",
        readiness.parameter_binders,
        MAX_PARAMETER_BINDERS,
    )?;
    collision_check(identities.iter().copied())?;
    readiness.identity_work = identities.len();
    enforce_limit("identity work", readiness.identity_work, MAX_IDENTITY_WORK)?;
    readiness.canonical_bytes = identities.iter().try_fold(0usize, |total, identity| {
        total
            .checked_add(identity.canonical_bytes().len())
            .ok_or(SourceIdentityError::ResourceCounterOverflow)
    })?;
    enforce_limit(
        "canonical bytes",
        readiness.canonical_bytes,
        MAX_CANONICAL_BYTES,
    )?;
    readiness.aggregate_work = readiness
        .source_units
        .checked_add(readiness.import_edges)
        .and_then(|value| value.checked_add(readiness.declarations))
        .and_then(|value| value.checked_add(readiness.binding_scope_records))
        .and_then(|value| value.checked_add(readiness.specialization_entries))
        .and_then(|value| value.checked_add(readiness.parameter_binders))
        .and_then(|value| value.checked_add(readiness.identity_work))
        .and_then(|value| value.checked_add(readiness.canonical_bytes))
        .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
    enforce_limit(
        "aggregate source identity work",
        readiness.aggregate_work,
        MAX_AGGREGATE_WORK,
    )?;
    Ok(readiness)
}

/// Runs the exact frozen I2A validation semantics while reporting the work to
/// a caller-owned, nonsemantic observer. Observation may interrupt the private
/// I2-P-A transaction, but cannot substitute an I2A semantic result.
pub(crate) fn independently_validate_module_source_authority_observed(
    module: &MonoCatModule,
    observer: &mut SourceIdentityObserverV1<'_>,
) -> Result<SourceIdentityReadinessV1, ObservedSourceIdentityErrorV1> {
    observe_source_identity(observer, SourceIdentityObservationV1::Operation, 1)?;
    let Some(context) = module.source_identity_context.as_ref() else {
        return Err(SourceIdentityError::MissingSourceIdentityContext.into());
    };
    context.validate_observed(observer)?;
    let mut readiness = SourceIdentityReadinessV1 {
        source_units: context.unit_identities.len(),
        import_edges: context.imports.len(),
        binding_scope_records: 1,
        ..SourceIdentityReadinessV1::default()
    };
    observe_source_identity(
        observer,
        SourceIdentityObservationV1::RecordVisit,
        readiness
            .source_units
            .checked_add(readiness.import_edges)
            .and_then(|value| value.checked_add(readiness.binding_scope_records))
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?,
    )?;
    let mut identities = Vec::new();
    let mut declaration_keys = BTreeSet::new();
    for definition in module
        .source_definition_authority_required
        .iter()
        .rev()
        .copied()
    {
        observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
        let Some(origin) = module
            .source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
        else {
            return Err(SourceIdentityError::MissingDefinitionOrigin(definition).into());
        };
        let data = &module.definitions[definition];
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            origin.bound().source().exact_name().len(),
        )?;
        if origin.bound().source().exact_name() != data.name {
            return Err(SourceIdentityError::DefinitionNameMismatch(definition).into());
        }
        if origin.bound().logical_parameter_count() != data.user_parameter_count {
            return Err(SourceIdentityError::ExecutableBoundaryMismatch(definition).into());
        }
        if origin.specialization_kind() != SemanticSpecializationKindV1::MonomorphicNoSubstitutionV1
        {
            return Err(
                SourceIdentityError::UnsupportedProductionSpecialization(definition).into(),
            );
        }
        let reconstructed = origin.reconstruct_observed(context, observer)?;
        let origin_identity_bytes = [
            origin.bound().source().unit_identity().canonical_bytes(),
            origin
                .bound()
                .source()
                .declaration_identity()
                .canonical_bytes(),
            origin.bound().binding_scope().canonical_bytes(),
            origin.bound().authority().canonical_bytes(),
            origin.specialization().canonical_bytes(),
            origin.executable().canonical_bytes(),
        ]
        .into_iter()
        .try_fold(0usize, |total, bytes| total.checked_add(bytes.len()))
        .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            origin_identity_bytes,
        )?;
        if reconstructed != *origin {
            return Err(SourceIdentityError::ReconstructionMismatch.into());
        }
        let scope_bytes = origin.bound().binding_scope().canonical_bytes();
        let name_bytes = origin.bound().source().exact_name().as_bytes();
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteRead,
            scope_bytes
                .len()
                .checked_add(name_bytes.len())
                .ok_or(SourceIdentityError::ResourceCounterOverflow)?,
        )?;
        observe_source_identity(
            observer,
            SourceIdentityObservationV1::CanonicalByteWrite,
            scope_bytes
                .len()
                .checked_add(name_bytes.len())
                .ok_or(SourceIdentityError::ResourceCounterOverflow)?,
        )?;
        observe_source_identity(observer, SourceIdentityObservationV1::Ordering, 1)?;
        observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 1)?;
        if !declaration_keys.insert((scope_bytes.to_vec(), name_bytes.to_vec())) {
            return Err(SourceIdentityError::DuplicateBoundName(
                origin.bound().source().exact_name().to_string(),
            )
            .into());
        }
        readiness.declarations = readiness
            .declarations
            .checked_add(1)
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        readiness.specialization_entries = readiness
            .specialization_entries
            .checked_add(1)
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        readiness.parameter_binders = readiness
            .parameter_binders
            .checked_add(usize::from(origin.bound().logical_parameter_count()))
            .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
        observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 6)?;
        identities.extend([
            &origin.bound().source().unit_identity.0,
            &origin.bound().source().declaration_identity.0,
            &origin.bound().binding_scope.0,
            &origin.bound().authority.0,
            &origin.specialization.identity.0,
            &origin.executable.0,
        ]);
    }
    enforce_limit("declarations", readiness.declarations, MAX_DECLARATIONS)?;
    enforce_limit(
        "specialization entries",
        readiness.specialization_entries,
        MAX_DECLARATIONS,
    )?;
    enforce_limit(
        "parameter binder records",
        readiness.parameter_binders,
        MAX_PARAMETER_BINDERS,
    )?;
    collision_check_observed(identities.iter().copied(), observer)?;
    readiness.identity_work = identities.len();
    enforce_limit("identity work", readiness.identity_work, MAX_IDENTITY_WORK)?;
    readiness.canonical_bytes = identities.iter().try_fold(0usize, |total, identity| {
        total
            .checked_add(identity.canonical_bytes().len())
            .ok_or(SourceIdentityError::ResourceCounterOverflow)
    })?;
    enforce_limit(
        "canonical bytes",
        readiness.canonical_bytes,
        MAX_CANONICAL_BYTES,
    )?;
    readiness.aggregate_work = readiness
        .source_units
        .checked_add(readiness.import_edges)
        .and_then(|value| value.checked_add(readiness.declarations))
        .and_then(|value| value.checked_add(readiness.binding_scope_records))
        .and_then(|value| value.checked_add(readiness.specialization_entries))
        .and_then(|value| value.checked_add(readiness.parameter_binders))
        .and_then(|value| value.checked_add(readiness.identity_work))
        .and_then(|value| value.checked_add(readiness.canonical_bytes))
        .ok_or(SourceIdentityError::ResourceCounterOverflow)?;
    enforce_limit(
        "aggregate source identity work",
        readiness.aggregate_work,
        MAX_AGGREGATE_WORK,
    )?;
    Ok(readiness)
}

pub(crate) fn validate_i2a_lexical_depth(depth: usize) -> Result<(), SourceIdentityError> {
    if depth > MAX_LEXICAL_DEPTH {
        Err(SourceIdentityError::LexicalDepthExceeded {
            actual: depth,
            limit: MAX_LEXICAL_DEPTH,
        })
    } else {
        Ok(())
    }
}

fn enforce_limit(
    resource: &'static str,
    actual: usize,
    limit: usize,
) -> Result<(), SourceIdentityError> {
    if actual > limit {
        Err(SourceIdentityError::ResourceLimitExceeded { resource, limit })
    } else {
        Ok(())
    }
}

fn collision_check<'a>(
    identities: impl IntoIterator<Item = &'a StableIdentityV1>,
) -> Result<(), SourceIdentityError> {
    let mut index = BTreeMap::<StableSourceIdentityFingerprintV1, &[u8]>::new();
    for identity in identities {
        if let Some(previous) = index.insert(identity.digest, identity.canonical_bytes())
            && previous != identity.canonical_bytes()
        {
            return Err(SourceIdentityError::StableDigestCollision);
        }
        identity.validate()?;
    }
    Ok(())
}

fn collision_check_observed<'a>(
    identities: impl IntoIterator<Item = &'a StableIdentityV1>,
    observer: &mut SourceIdentityObserverV1<'_>,
) -> Result<(), ObservedSourceIdentityErrorV1> {
    let mut index = BTreeMap::<StableSourceIdentityFingerprintV1, &[u8]>::new();
    for identity in identities {
        observe_source_identity(observer, SourceIdentityObservationV1::RecordVisit, 1)?;
        observe_source_identity(observer, SourceIdentityObservationV1::Ordering, 1)?;
        observe_source_identity(observer, SourceIdentityObservationV1::RecordReservation, 1)?;
        if let Some(previous) = index.insert(identity.digest, identity.canonical_bytes()) {
            observe_source_identity(
                observer,
                SourceIdentityObservationV1::CanonicalByteRead,
                identity.canonical_bytes().len(),
            )?;
            if previous != identity.canonical_bytes() {
                return Err(SourceIdentityError::StableDigestCollision.into());
            }
        }
        identity.validate_observed(observer)?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SourceIdentityError {
    #[error("invalid {0} coordinate")]
    InvalidCoordinate(&'static str),
    #[error("canonical length overflow")]
    CanonicalLengthOverflow,
    #[error("source identity resource {resource} exceeded limit {limit}")]
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    #[error("source identity resource counter overflow")]
    ResourceCounterOverflow,
    #[error("duplicate import identity edge {importing_unit:?} -> {import_segments:?}")]
    DuplicateImportEdge {
        importing_unit: LogicalSourceUnitCoordinateV1,
        import_segments: Box<[String]>,
    },
    #[error("missing import identity edge {importing_unit:?} -> {import_segments:?}")]
    MissingImportEdgeMapping {
        importing_unit: LogicalSourceUnitCoordinateV1,
        import_segments: Box<[String]>,
    },
    #[error("logical source unit {0:?} is not declared by the source identity context")]
    UnknownLogicalUnit(LogicalSourceUnitCoordinateV1),
    #[error("one logical source unit resolves to more than one parsed source path")]
    LogicalUnitPathAlias,
    #[error("one parsed source path claims more than one logical source unit")]
    ParsedPathUnitAlias,
    #[error("source identity context is missing")]
    MissingSourceIdentityContext,
    #[error("source root has no stable source declaration authority")]
    MissingSourceRootAuthority,
    #[error("anonymous top-level declarations cannot mint I2A V1 authority")]
    AnonymousSourceDeclaration,
    #[error("source root is not the implemented named root-function form")]
    UnsupportedSourceRoot,
    #[error("duplicate exact name {0:?} in the linked compilation scope")]
    DuplicateBoundName(String),
    #[error("logical parameter count {0} exceeds the V1 representation")]
    ParameterCountOverflow(usize),
    #[error("I2A lexical depth {actual} exceeded limit {limit}")]
    LexicalDepthExceeded { actual: usize, limit: usize },
    #[error("stored source identity does not reproduce its fingerprint")]
    CorruptStoredIdentity,
    #[error("one stable fingerprint identifies unequal complete canonical bytes")]
    StableDigestCollision,
    #[error("independent source-authority reconstruction disagreed with stored authority")]
    ReconstructionMismatch,
    #[error("definition {0:?} has no preserved source/executable origin")]
    MissingDefinitionOrigin(DefId),
    #[error("definition {0:?} changed its source application boundary")]
    ExecutableBoundaryMismatch(DefId),
    #[error("definition {0:?} changed its exact source declaration name")]
    DefinitionNameMismatch(DefId),
    #[error("an explicit semantic substitution must contain at least one entry")]
    EmptyExplicitSemanticSubstitution,
    #[error(
        "semantic substitution coordinates are not dense and ordered: expected {expected}, got {actual}"
    )]
    NonCanonicalSemanticSubstitution { expected: u32, actual: u32 },
    #[error("semantic substitution refers to an invalid semantic-object identity")]
    InvalidSemanticObjectIdentity,
    #[error("definition {0:?} uses an explicit specialization with no production I2A producer")]
    UnsupportedProductionSpecialization(DefId),
    #[error("surface transform or merge mixed distinct source identity contexts")]
    SourceIdentityContextMismatch,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn semantic_object(tag: u8) -> StableSpecializationSemanticObjectIdentityV1 {
        StableSpecializationSemanticObjectIdentityV1(
            StableIdentityV1::mint(SEMANTIC_OBJECT_DOMAIN, vec![tag]).unwrap(),
        )
    }

    fn substitution(
        entries: impl IntoIterator<Item = (u32, u8)>,
    ) -> Vec<SemanticSubstitutionEntryV1> {
        entries
            .into_iter()
            .map(
                |(parameter_ordinal, object_tag)| SemanticSubstitutionEntryV1 {
                    parameter_ordinal,
                    semantic_object: semantic_object(object_tag),
                },
            )
            .collect()
    }

    fn context(entry: &str) -> SourceCompilationIdentityContextV1 {
        SourceCompilationIdentityContextV1::new(
            vec!["N".into()],
            vec![entry.into()],
            vec![
                SourceImportIdentityMappingV1::new(
                    vec!["A".into()],
                    vec!["b".into()],
                    vec!["B".into()],
                )
                .unwrap(),
            ],
        )
        .unwrap()
    }

    #[test]
    fn source_declaration_excludes_entry_scope_and_diagnostic_data() {
        let b_entry = context("B");
        let a_entry = context("A");
        let unit = LogicalSourceUnitCoordinateV1::new(vec!["B".into()]).unwrap();
        let first =
            SourceRootDeclarationOriginV1::named_root(&b_entry, unit.clone(), "f".into()).unwrap();
        let second = SourceRootDeclarationOriginV1::named_root(&a_entry, unit, "f".into()).unwrap();
        assert_eq!(first.unit_identity(), second.unit_identity());
        assert_eq!(first.declaration_identity(), second.declaration_identity());
        assert_ne!(
            b_entry.binding_scope_identity(),
            a_entry.binding_scope_identity()
        );
        let unit_a = SourceRootDeclarationOriginV1::named_root(
            &a_entry,
            LogicalSourceUnitCoordinateV1::new(vec!["A".into()]).unwrap(),
            "f".into(),
        )
        .unwrap();
        assert_ne!(first.declaration_identity(), unit_a.declaration_identity());
    }

    #[test]
    fn source_kind_is_distinct_from_executable_kind() {
        let context = context("A");
        let source = SourceRootDeclarationOriginV1::named_root(
            &context,
            context.entry_unit().clone(),
            "factory".into(),
        )
        .unwrap();
        let declaration = source.declaration_identity().clone();
        let bound = BoundRootDeclarationAuthorityV1::bind(&context, source, 0).unwrap();
        let executable = SourceExecutableDefinitionOriginV1::monomorphic(bound).unwrap();
        assert_eq!(
            executable.source_kind(),
            SourceDeclarationKindV1::NamedRootFunction
        );
        assert_eq!(executable.source_declaration(), &declaration);
        let implementation = include_str!("source_identity.rs");
        assert!(!implementation.contains(concat!(
            "From<Definition",
            "Kind> for SourceDeclarationKindV1"
        )));
        assert!(!implementation.contains(concat!(
            "DefinitionKind::Global",
            "Initializer => SourceDeclarationKindV1"
        )));
    }

    #[test]
    fn specialization_multiplicity_is_private_canonical_and_source_preserving() {
        let context = context("A");
        let source = SourceRootDeclarationOriginV1::named_root(
            &context,
            context.entry_unit().clone(),
            "generic_future".into(),
        )
        .unwrap();
        let declaration = source.declaration_identity().clone();
        let bound = BoundRootDeclarationAuthorityV1::bind(&context, source, 2).unwrap();

        let monomorphic = SemanticSpecializationRecordV1::monomorphic().unwrap();
        let first = SemanticSpecializationRecordV1::explicit(substitution([
            (0, 0x02), // I64
            (1, 0x03), // Bool
        ]))
        .unwrap();
        let reordered_association = SemanticSpecializationRecordV1::explicit(substitution([
            (0, 0x03), // Bool
            (1, 0x02), // I64
        ]))
        .unwrap();
        let changed_component = SemanticSpecializationRecordV1::explicit(substitution([
            (0, 0x02), // I64
            (1, 0x01), // Unit
        ]))
        .unwrap();

        assert_eq!(
            monomorphic.form.kind(),
            SemanticSpecializationKindV1::MonomorphicNoSubstitutionV1
        );
        assert_eq!(
            first.form.kind(),
            SemanticSpecializationKindV1::ExplicitSemanticSubstitutionV1
        );
        assert_ne!(monomorphic.identity, first.identity);
        assert_ne!(first.identity, reordered_association.identity);
        assert_ne!(first.identity, changed_component.identity);

        let first_executable =
            SourceExecutableDefinitionOriginV1::with_specialization(bound.clone(), first.clone())
                .unwrap();
        let reordered_executable = SourceExecutableDefinitionOriginV1::with_specialization(
            bound.clone(),
            reordered_association,
        )
        .unwrap();
        let changed_executable =
            SourceExecutableDefinitionOriginV1::with_specialization(bound, changed_component)
                .unwrap();
        assert_eq!(first_executable.source_declaration(), &declaration);
        assert_eq!(reordered_executable.source_declaration(), &declaration);
        assert_eq!(changed_executable.source_declaration(), &declaration);
        assert_ne!(first_executable.executable, reordered_executable.executable);
        assert_ne!(first_executable.executable, changed_executable.executable);
        assert_eq!(
            first_executable.reconstruct(&context).unwrap(),
            first_executable
        );

        assert_eq!(
            SemanticSpecializationRecordV1::explicit(Vec::new()),
            Err(SourceIdentityError::EmptyExplicitSemanticSubstitution)
        );
        assert!(matches!(
            SemanticSpecializationRecordV1::explicit(substitution([(1, 0x02), (0, 0x03)])),
            Err(SourceIdentityError::NonCanonicalSemanticSubstitution {
                expected: 0,
                actual: 1
            })
        ));

        let mut tampered = first.clone();
        tampered.identity.0.digest = stable_digest(b"tampered-specialization");
        assert_eq!(
            tampered.reconstruct(),
            Err(SourceIdentityError::CorruptStoredIdentity)
        );
        let mut digest_collision = monomorphic.clone();
        digest_collision.identity.0.digest = first.identity.0.digest;
        assert_eq!(
            collision_check([&first.identity.0, &digest_collision.identity.0]),
            Err(SourceIdentityError::StableDigestCollision)
        );

        for (name, production_source) in [
            ("linker", include_str!("../compiler/linker.rs")),
            ("binding", include_str!("phases/binding.rs")),
            (
                "monomorphization",
                include_str!("../compiler/monomorphization.rs"),
            ),
            (
                "callable materialization",
                include_str!("../compiler/callable_materialization.rs"),
            ),
        ] {
            assert!(
                !production_source.contains("ExplicitSemanticSubstitutionV1"),
                "{name} gained an unauthorized explicit-specialization producer"
            );
        }
    }

    #[test]
    fn path_shaped_coordinates_and_missing_edges_fail_closed() {
        assert!(matches!(
            SourceCompilationIdentityContextV1::new(
                vec!["C:\\physical".into()],
                vec!["main".into()],
                Vec::new(),
            ),
            Err(SourceIdentityError::InvalidCoordinate("source namespace"))
        ));
        let mut observer = |_: SourceIdentityObservationV1, _: usize| Ok(());
        assert!(matches!(
            SourceCompilationIdentityContextV1::new_observed(
                vec!["C:\\physical".into()],
                vec!["main".into()],
                Vec::new(),
                &mut observer,
            ),
            Err(ObservedSourceIdentityErrorV1::Semantic(
                SourceIdentityError::InvalidCoordinate("source namespace")
            ))
        ));
        let context = context("A");
        assert!(matches!(
            context.resolve_import(context.entry_unit(), &["missing".into()]),
            Err(SourceIdentityError::MissingImportEdgeMapping { .. })
        ));
    }

    #[test]
    fn manifest_mapping_order_is_canonical_and_collision_check_uses_complete_bytes() {
        let mappings = vec![
            SourceImportIdentityMappingV1::new(
                vec!["A".into()],
                vec!["b".into()],
                vec!["B".into()],
            )
            .unwrap(),
            SourceImportIdentityMappingV1::new(
                vec!["A".into()],
                vec!["c".into()],
                vec!["C".into()],
            )
            .unwrap(),
        ];
        let forward = SourceCompilationIdentityContextV1::new(
            vec!["N".into()],
            vec!["A".into()],
            mappings.clone(),
        )
        .unwrap();
        let reverse = SourceCompilationIdentityContextV1::new(
            vec!["N".into()],
            vec!["A".into()],
            mappings.into_iter().rev().collect(),
        )
        .unwrap();
        assert_eq!(forward.canonical_bytes(), reverse.canonical_bytes());
        assert_eq!(forward.fingerprint(), reverse.fingerprint());

        let first = StableIdentityV1::mint(b"LOOM\0TEST_A\0V1", vec![1]).unwrap();
        let mut second = StableIdentityV1::mint(b"LOOM\0TEST_B\0V1", vec![2]).unwrap();
        second.digest = first.digest;
        assert_eq!(
            collision_check([&first, &second]),
            Err(SourceIdentityError::StableDigestCollision)
        );
        let mut observer = |_: SourceIdentityObservationV1, _: usize| Ok(());
        assert!(matches!(
            collision_check_observed([&first, &second], &mut observer),
            Err(ObservedSourceIdentityErrorV1::Semantic(
                SourceIdentityError::StableDigestCollision
            ))
        ));
    }

    #[test]
    fn resource_boundaries_are_exact_and_small_stack_reconstruction_succeeds() {
        assert_eq!(enforce_limit("test", 7, 7), Ok(()));
        assert!(matches!(
            enforce_limit("test", 8, 7),
            Err(SourceIdentityError::ResourceLimitExceeded {
                resource: "test",
                limit: 7
            })
        ));
        assert!(usize::MAX.checked_add(1).is_none());

        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let mappings = (0..128)
                    .map(|ordinal| {
                        SourceImportIdentityMappingV1::new(
                            vec!["Entry".into()],
                            vec![format!("edge-{ordinal}")],
                            vec![format!("Unit-{ordinal}")],
                        )
                        .unwrap()
                    })
                    .collect();
                let context = SourceCompilationIdentityContextV1::new(
                    vec!["Stack".into()],
                    vec!["Entry".into()],
                    mappings,
                )
                .unwrap();
                context.validate().unwrap();
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn source_identity_authority_does_not_leak_into_frozen_v4_or_physical_phases() {
        for (name, source) in [
            ("effect audit", include_str!("../compiler/effect_audit.rs")),
            (
                "effect preparation",
                include_str!("../compiler/effect_preparation.rs"),
            ),
            (
                "effect resolution",
                include_str!("../compiler/effect_resolution.rs"),
            ),
            (
                "representation classification",
                include_str!("../compiler/representation_classifier.rs"),
            ),
            ("SSA lowering", include_str!("../compiler/ssa_lowerer.rs")),
            ("native JIT", include_str!("../codegen/native_jit/mod.rs")),
        ] {
            for forbidden in [
                "source_definition_origins",
                "StableSourceDeclarationIdentityV1",
                "StableBoundDeclarationAuthorityV1",
                "StableExecutableDefinitionIdentityV1",
            ] {
                assert!(
                    !source.contains(forbidden),
                    "{name} became an unauthorized I2A authority consumer through {forbidden}"
                );
            }
        }
    }
}
