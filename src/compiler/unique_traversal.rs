//! Operational evidence and execution substrate for consumed-unique traversal
//! reuse.  This module proves reuse of one exact buffer; it does not fuse two
//! traversals.

use crate::compiler::optimizer_fingerprint::{
    PlanningSemanticContextFingerprint, RepresentationSemanticFingerprint,
    StableCandidateFingerprint, StableHashWriter,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct StableBufferIdentity(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct UniqueOwnershipProof {
    pub owner_atom: u64,
    pub owned_root_count: u32,
    pub retained_alias_count: u32,
    pub active_borrow_count: u32,
    pub owner_is_consumed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ElementRepresentationReuse {
    pub source: RepresentationSemanticFingerprint,
    pub target: RepresentationSemanticFingerprint,
    pub source_size: u32,
    pub target_size: u32,
    pub source_alignment: u32,
    pub target_alignment: u32,
    pub source_stride: u32,
    pub target_stride: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct UniqueElementTransformContract {
    pub pure: bool,
    pub total: bool,
    pub nontrapping: bool,
    pub allocation_neutral: bool,
    pub ownership_neutral: bool,
    pub has_managed_capture: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ConsumedUniqueTraversalReuseEvidence {
    pub buffer: StableBufferIdentity,
    pub collection_representation: RepresentationSemanticFingerprint,
    pub element_representation: ElementRepresentationReuse,
    pub length: u32,
    pub capacity: u32,
    pub ownership: UniqueOwnershipProof,
    pub transform: UniqueElementTransformContract,
    pub planning_context: PlanningSemanticContextFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ConsumedUniqueTraversalReuseFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct ValidatedConsumedUniqueTraversalReuse {
    pub evidence: ConsumedUniqueTraversalReuseEvidence,
    pub fingerprint: ConsumedUniqueTraversalReuseFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum UniqueTraversalReuseEvent {
    ConsumeOwner {
        owner_atom: u64,
    },
    ReuseBegin {
        buffer: StableBufferIdentity,
        length: u32,
    },
    UpdateElement {
        index: u32,
    },
    PublishOwner {
        owner_atom: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum UniqueTraversalReuseError {
    #[error("consumed-unique reuse requires exactly one consumed owner")]
    NotUniqueConsumedOwner,
    #[error("a retained alias prevents unique traversal reuse")]
    RetainedAlias,
    #[error("an active borrow prevents unique traversal reuse")]
    ActiveBorrow,
    #[error("source and target element representations are not exactly reusable")]
    RepresentationMismatch,
    #[error("the existing buffer does not have sufficient capacity")]
    InsufficientCapacity,
    #[error(
        "the element transformation is not pure, total, nontrapping, allocation-neutral, and ownership-neutral"
    )]
    IneligibleTransform,
    #[error("managed callable captures are outside the initial unique-reuse contract")]
    ManagedCapture,
}

/// Implements `impl:TRAV-UNIQUE-REUSE`.
/// Implements `impl:TRAV-UNIQUE-REUSE-VALIDATOR`.
/// Requirements: `TRAV-UNIQUE-REUSE-001`,
/// `TRAV-UNIQUE-REUSE-OWNERSHIP-001`.
pub fn validate_consumed_unique_traversal_reuse(
    candidate: ConsumedUniqueTraversalReuseEvidence,
) -> Result<ValidatedConsumedUniqueTraversalReuse, UniqueTraversalReuseError> {
    if candidate.ownership.owned_root_count != 1 || !candidate.ownership.owner_is_consumed {
        return Err(UniqueTraversalReuseError::NotUniqueConsumedOwner);
    }
    if candidate.ownership.retained_alias_count != 0 {
        return Err(UniqueTraversalReuseError::RetainedAlias);
    }
    if candidate.ownership.active_borrow_count != 0 {
        return Err(UniqueTraversalReuseError::ActiveBorrow);
    }
    let representation = candidate.element_representation;
    if representation.source != representation.target
        || representation.source_size != representation.target_size
        || representation.source_alignment != representation.target_alignment
        || representation.source_stride != representation.target_stride
    {
        return Err(UniqueTraversalReuseError::RepresentationMismatch);
    }
    if candidate.length > candidate.capacity {
        return Err(UniqueTraversalReuseError::InsufficientCapacity);
    }
    if candidate.transform.has_managed_capture {
        return Err(UniqueTraversalReuseError::ManagedCapture);
    }
    if !candidate.transform.pure
        || !candidate.transform.total
        || !candidate.transform.nontrapping
        || !candidate.transform.allocation_neutral
        || !candidate.transform.ownership_neutral
    {
        return Err(UniqueTraversalReuseError::IneligibleTransform);
    }

    let mut writer = StableHashWriter::new("loom.optimizer.consumed-unique-traversal-reuse");
    candidate.buffer.0.write_canonical(&mut writer);
    candidate
        .collection_representation
        .0
        .write_canonical(&mut writer);
    representation.source.0.write_canonical(&mut writer);
    representation.target.0.write_canonical(&mut writer);
    for value in [
        representation.source_size,
        representation.target_size,
        representation.source_alignment,
        representation.target_alignment,
        representation.source_stride,
        representation.target_stride,
        candidate.length,
        candidate.capacity,
    ] {
        writer.write_u32(value);
    }
    candidate
        .planning_context
        .stable_fingerprint()
        .write_canonical(&mut writer);
    Ok(ValidatedConsumedUniqueTraversalReuse {
        evidence: candidate,
        fingerprint: ConsumedUniqueTraversalReuseFingerprint(writer.finish()),
    })
}

/// A minimal concrete buffer substrate used by the pilot and runtime crucibles.
/// Moving this value transfers the only owner of its `Vec` allocation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniqueI64TraversalBuffer {
    values: Vec<i64>,
    owner_atom: u64,
}

impl UniqueI64TraversalBuffer {
    pub fn new(values: Vec<i64>, owner_atom: u64) -> Self {
        Self { values, owner_atom }
    }

    pub fn values(&self) -> &[i64] {
        &self.values
    }

    pub fn allocation_identity(&self) -> (*const i64, usize) {
        (self.values.as_ptr(), self.values.capacity())
    }
}

/// Executes one certified reuse traversal. There is no allocation instruction
/// or OOM point in this protocol; the same owner and buffer are republished.
pub fn execute_consumed_unique_i64_traversal(
    mut buffer: UniqueI64TraversalBuffer,
    evidence: ValidatedConsumedUniqueTraversalReuse,
    transform: impl Fn(i64) -> i64,
) -> (UniqueI64TraversalBuffer, Vec<UniqueTraversalReuseEvent>) {
    debug_assert_eq!(buffer.owner_atom, evidence.evidence.ownership.owner_atom);
    debug_assert_eq!(buffer.values.len(), evidence.evidence.length as usize);
    let mut events = vec![
        UniqueTraversalReuseEvent::ConsumeOwner {
            owner_atom: buffer.owner_atom,
        },
        UniqueTraversalReuseEvent::ReuseBegin {
            buffer: evidence.evidence.buffer,
            length: evidence.evidence.length,
        },
    ];
    for (index, value) in buffer.values.iter_mut().enumerate() {
        *value = transform(*value);
        events.push(UniqueTraversalReuseEvent::UpdateElement {
            index: index as u32,
        });
    }
    events.push(UniqueTraversalReuseEvent::PublishOwner {
        owner_atom: buffer.owner_atom,
    });
    (buffer, events)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::evidence::EvidencePolicy;
    use crate::compiler::optimizer_fingerprint::FloatingPointOptimizationPolicy;
    use crate::compiler::target_layout::SelectedTarget;

    fn fp(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn candidate() -> ConsumedUniqueTraversalReuseEvidence {
        let representation = RepresentationSemanticFingerprint(fp(7));
        ConsumedUniqueTraversalReuseEvidence {
            buffer: StableBufferIdentity(fp(1)),
            collection_representation: RepresentationSemanticFingerprint(fp(2)),
            element_representation: ElementRepresentationReuse {
                source: representation,
                target: representation,
                source_size: 8,
                target_size: 8,
                source_alignment: 8,
                target_alignment: 8,
                source_stride: 8,
                target_stride: 8,
            },
            length: 3,
            capacity: 3,
            ownership: UniqueOwnershipProof {
                owner_atom: 44,
                owned_root_count: 1,
                retained_alias_count: 0,
                active_borrow_count: 0,
                owner_is_consumed: true,
            },
            transform: UniqueElementTransformContract {
                pure: true,
                total: true,
                nontrapping: true,
                allocation_neutral: true,
                ownership_neutral: true,
                has_managed_capture: false,
            },
            planning_context: PlanningSemanticContextFingerprint::new(
                &SelectedTarget::bootstrap_host(),
                EvidencePolicy::Certified,
                FloatingPointOptimizationPolicy::STRICT_IEEE,
            ),
        }
    }

    #[test]
    fn consumed_unique_buffer_reuse_preserves_allocation_owner_and_values() {
        let evidence = validate_consumed_unique_traversal_reuse(candidate()).unwrap();
        let buffer = UniqueI64TraversalBuffer::new(vec![1, 2, 3], 44);
        let before = buffer.allocation_identity();
        let (buffer, events) = execute_consumed_unique_i64_traversal(buffer, evidence, |x| x + 5);
        assert_eq!(buffer.values(), &[6, 7, 8]);
        assert_eq!(buffer.allocation_identity(), before);
        assert_eq!(
            events,
            vec![
                UniqueTraversalReuseEvent::ConsumeOwner { owner_atom: 44 },
                UniqueTraversalReuseEvent::ReuseBegin {
                    buffer: StableBufferIdentity(fp(1)),
                    length: 3,
                },
                UniqueTraversalReuseEvent::UpdateElement { index: 0 },
                UniqueTraversalReuseEvent::UpdateElement { index: 1 },
                UniqueTraversalReuseEvent::UpdateElement { index: 2 },
                UniqueTraversalReuseEvent::PublishOwner { owner_atom: 44 },
            ]
        );
    }

    #[test]
    fn shared_borrowed_or_retained_inputs_reject_unique_reuse() {
        let mut shared = candidate();
        shared.ownership.owned_root_count = 2;
        assert_eq!(
            validate_consumed_unique_traversal_reuse(shared),
            Err(UniqueTraversalReuseError::NotUniqueConsumedOwner)
        );
        let mut retained = candidate();
        retained.ownership.retained_alias_count = 1;
        assert_eq!(
            validate_consumed_unique_traversal_reuse(retained),
            Err(UniqueTraversalReuseError::RetainedAlias)
        );
        let mut borrowed = candidate();
        borrowed.ownership.active_borrow_count = 1;
        assert_eq!(
            validate_consumed_unique_traversal_reuse(borrowed),
            Err(UniqueTraversalReuseError::ActiveBorrow)
        );
    }

    #[test]
    fn representation_change_and_insufficient_capacity_reject_reuse() {
        let mut changed = candidate();
        changed.element_representation.target = RepresentationSemanticFingerprint(fp(8));
        assert_eq!(
            validate_consumed_unique_traversal_reuse(changed),
            Err(UniqueTraversalReuseError::RepresentationMismatch)
        );
        let mut too_small = candidate();
        too_small.capacity = 2;
        assert_eq!(
            validate_consumed_unique_traversal_reuse(too_small),
            Err(UniqueTraversalReuseError::InsufficientCapacity)
        );
    }

    #[test]
    fn trapping_allocating_ownership_sensitive_and_managed_transforms_reject_reuse() {
        for mutate in [
            |contract: &mut UniqueElementTransformContract| contract.total = false,
            |contract: &mut UniqueElementTransformContract| contract.nontrapping = false,
            |contract: &mut UniqueElementTransformContract| contract.allocation_neutral = false,
            |contract: &mut UniqueElementTransformContract| contract.ownership_neutral = false,
        ] {
            let mut ineligible = candidate();
            mutate(&mut ineligible.transform);
            assert_eq!(
                validate_consumed_unique_traversal_reuse(ineligible),
                Err(UniqueTraversalReuseError::IneligibleTransform)
            );
        }
        let mut managed = candidate();
        managed.transform.has_managed_capture = true;
        assert_eq!(
            validate_consumed_unique_traversal_reuse(managed),
            Err(UniqueTraversalReuseError::ManagedCapture)
        );
    }

    #[test]
    fn preflight_failure_occurs_before_owner_consumption_or_mutation() {
        let buffer = UniqueI64TraversalBuffer::new(vec![1, 2, 3], 44);
        let before = buffer.clone();
        let mut invalid = candidate();
        invalid.ownership.owner_is_consumed = false;
        assert!(validate_consumed_unique_traversal_reuse(invalid).is_err());
        assert_eq!(buffer, before);
    }
}
