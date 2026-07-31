use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::lir::ids::{ClosureSiteId, StackEnvironmentSlot};
use crate::lir::module::RepresentationTable;

/// Storage facts proven before a total aggregate decomposition is selected.
/// The storage of managed fields is deliberately irrelevant: a direct pair
/// may contain RC pointers while the pair carrier itself remains uniquely
/// consumable SSA data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AggregateStorage {
    Direct,
    ExclusiveStack {
        slot: StackEnvironmentSlot,
        exclusive: bool,
    },
    Immortal,
    SharedHeap {
        storage_site: Option<ClosureSiteId>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AggregateConsumePlan {
    DirectTransfer,
    ExclusiveStackTransfer { slot: StackEnvironmentSlot },
    ImmortalCopy,
    SharedHeapRejected { storage_site: Option<ClosureSiteId> },
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum AggregateConsumeError {
    #[error("representation {0:?} is not an aggregate")]
    ExpectedAggregate(RepresentationId),
    #[error("indirect aggregate {0:?} requires an explicit exclusive storage proof")]
    IndirectAggregateRequiresStorageProof(RepresentationId),
    #[error("stack aggregate {representation:?} in slot {slot:?} is not exclusive")]
    NonExclusiveStack {
        representation: RepresentationId,
        slot: StackEnvironmentSlot,
    },
}

pub fn classify_aggregate_consume(
    representations: &RepresentationTable,
    representation: RepresentationId,
    storage: AggregateStorage,
) -> Result<AggregateConsumePlan, AggregateConsumeError> {
    let aggregate = representations
        .get(representation)
        .filter(|representation| representation.aggregate.is_some())
        .ok_or(AggregateConsumeError::ExpectedAggregate(representation))?;
    Ok(match storage {
        AggregateStorage::Direct => {
            if aggregate.passing == PassingMode::Indirect {
                return Err(
                    AggregateConsumeError::IndirectAggregateRequiresStorageProof(representation),
                );
            }
            AggregateConsumePlan::DirectTransfer
        }
        AggregateStorage::ExclusiveStack {
            slot,
            exclusive: true,
        } => AggregateConsumePlan::ExclusiveStackTransfer { slot },
        AggregateStorage::ExclusiveStack {
            slot,
            exclusive: false,
        } => {
            return Err(AggregateConsumeError::NonExclusiveStack {
                representation,
                slot,
            });
        }
        AggregateStorage::Immortal => AggregateConsumePlan::ImmortalCopy,
        AggregateStorage::SharedHeap { storage_site } => {
            AggregateConsumePlan::SharedHeapRejected { storage_site }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::module::{OwnershipClass, RepresentationTable};
    use crate::lir::types::LirType;
    use crate::pcg::ids::CallableEntrySignatureId;

    fn callable_pair() -> (RepresentationTable, RepresentationId) {
        let target = crate::compiler::target_layout::TargetDataLayout::bootstrap_64();
        let mut representations = RepresentationTable::bootstrap(&target).unwrap();
        let callable = representations
            .push_callable(CallableEntrySignatureId::from_u32(0), &target)
            .unwrap();
        let pair = representations
            .push_aggregate(
                smallvec::smallvec![LirType::EnvironmentRef, LirType::EnvironmentRef],
                &[callable, callable],
                OwnershipClass::Managed,
                &target,
            )
            .unwrap();
        (representations, pair)
    }

    #[test]
    fn indirect_callable_pair_requires_storage_proof_but_immortal_copy_remains_valid() {
        let (representations, pair) = callable_pair();
        assert_eq!(
            classify_aggregate_consume(&representations, pair, AggregateStorage::Direct),
            Err(AggregateConsumeError::IndirectAggregateRequiresStorageProof(pair))
        );
        assert_eq!(
            classify_aggregate_consume(&representations, pair, AggregateStorage::Immortal).unwrap(),
            AggregateConsumePlan::ImmortalCopy
        );
    }

    #[test]
    fn ordinary_rc_storage_is_never_destructively_extracted() {
        let (representations, pair) = callable_pair();
        assert_eq!(
            classify_aggregate_consume(
                &representations,
                pair,
                AggregateStorage::SharedHeap { storage_site: None },
            )
            .unwrap(),
            AggregateConsumePlan::SharedHeapRejected { storage_site: None }
        );
    }

    #[test]
    fn stack_transfer_requires_an_exclusivity_proof() {
        let (representations, pair) = callable_pair();
        let slot = StackEnvironmentSlot::from_u32(7);
        assert_eq!(
            classify_aggregate_consume(
                &representations,
                pair,
                AggregateStorage::ExclusiveStack {
                    slot,
                    exclusive: true,
                },
            )
            .unwrap(),
            AggregateConsumePlan::ExclusiveStackTransfer { slot }
        );
        assert_eq!(
            classify_aggregate_consume(
                &representations,
                pair,
                AggregateStorage::ExclusiveStack {
                    slot,
                    exclusive: false,
                },
            ),
            Err(AggregateConsumeError::NonExclusiveStack {
                representation: pair,
                slot,
            })
        );
    }
}
