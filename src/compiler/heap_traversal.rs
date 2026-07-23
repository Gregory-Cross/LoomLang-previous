//! Capability-checked construction of heap-backed traversal destinations.
//!
//! Uninitialized payload bytes are never observed. Safety comes from the
//! strict initialized-prefix capability, not from zero-filling an allocation.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct RawTraversalDestinationId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct InitializedPrefixId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
pub struct TraversalDescriptorId(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize)]
pub enum RawInitializationDebugPolicy {
    #[default]
    Uninitialized,
    PoisonPattern,
    SanitizerPoison,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct TraversalDescriptor {
    pub id: TraversalDescriptorId,
    pub physical_component_count: u16,
    pub permits_borrowed_elements: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum TraversalElementOwnershipAction {
    Trivial,
    Move { source_atom: u64, child: u64 },
    Retain { source: u64, child: u64 },
    Borrow { source: u64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct AtomicTraversalElement {
    pub physical_component_count: u16,
    pub ownership: TraversalElementOwnershipAction,
    /// Must be false in the prefix-count baseline. All fallible evaluation
    /// completes before the first destination component is stored.
    pub may_fail_after_first_store: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum HeapTraversalDestinationState {
    Raw {
        destination: RawTraversalDestinationId,
        capacity: u32,
    },
    Initializing {
        destination: RawTraversalDestinationId,
        initialized_prefix: u32,
        capacity: u32,
    },
    Published,
    Destroyed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum TraversalConstructionInstruction {
    AllocateTraversalDestination {
        descriptor: TraversalDescriptorId,
        length: u32,
    },
    InitializeTraversalElement {
        raw_destination: RawTraversalDestinationId,
        expected_index: u32,
        value: AtomicTraversalElement,
    },
    PublishTraversalDestination {
        raw_destination: RawTraversalDestinationId,
    },
    DestroyInitializedPrefix {
        raw_destination: RawTraversalDestinationId,
        initialized_count: u32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum NormalizedTraversalEvent {
    TraversalAllocate {
        object: u32,
        length: u32,
    },
    TraversalInitialize {
        object: u32,
        index: u32,
    },
    TraversalCleanupBegin {
        object: u32,
        initialized_prefix: u32,
    },
    TraversalReleaseElement {
        object: u32,
        index: u32,
        child: u64,
    },
    TraversalPublish {
        object: u32,
    },
    TraversalFree {
        object: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HeapTraversalCapabilityError {
    #[error("heap traversal allocation failed before a capability was created")]
    AllocationFailed,
    #[error("the traversal capability is in the wrong state")]
    InvalidState,
    #[error("an element must initialize exactly the current prefix index")]
    NonPrefixInitialization,
    #[error("the initialized prefix exceeds destination capacity")]
    PrefixOutOfBounds,
    #[error("element initialization is not atomic for this descriptor")]
    NonAtomicElementInitialization,
    #[error("the destination representation cannot contain borrowed elements")]
    BorrowedElementUnsupported,
    #[error("publication requires complete initialization")]
    PrematurePublication,
    #[error("raw traversal state crossed a CFG edge without an explicit capability parameter")]
    UnauthorizedCfgEscape,
    #[error("raw traversal state cannot escape to user-visible storage")]
    UserVisibleRawDestination,
    #[error("cleanup metadata does not match the compiler-owned capability")]
    CorruptCleanupMetadata,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InitializedElement {
    ownership: TraversalElementOwnershipAction,
}

/// The only authority allowed to advance an initialized prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeapTraversalConstruction {
    descriptor: TraversalDescriptor,
    destination: RawTraversalDestinationId,
    capacity: u32,
    initialized: Vec<InitializedElement>,
    state: HeapTraversalDestinationState,
    events: Vec<NormalizedTraversalEvent>,
    consumed_source_atoms: Vec<u64>,
    retained_children: Vec<u64>,
    debug_policy: RawInitializationDebugPolicy,
}

impl HeapTraversalConstruction {
    /// Implements `impl:TRAV-HEAP-RAW`.
    /// Requirements: `TRAV-HEAP-RAW-001`,
    /// `TRAV-HEAP-UNINITIALIZED-UNOBSERVABLE-001`.
    pub fn allocate(
        descriptor: TraversalDescriptor,
        destination: RawTraversalDestinationId,
        capacity: u32,
        allocation_succeeded: bool,
        debug_policy: RawInitializationDebugPolicy,
    ) -> Result<Self, HeapTraversalCapabilityError> {
        if !allocation_succeeded {
            return Err(HeapTraversalCapabilityError::AllocationFailed);
        }
        Ok(Self {
            descriptor,
            destination,
            capacity,
            initialized: Vec::new(),
            state: HeapTraversalDestinationState::Raw {
                destination,
                capacity,
            },
            events: vec![NormalizedTraversalEvent::TraversalAllocate {
                object: destination.0,
                length: capacity,
            }],
            consumed_source_atoms: Vec::new(),
            retained_children: Vec::new(),
            debug_policy,
        })
    }

    pub fn state(&self) -> HeapTraversalDestinationState {
        self.state
    }

    pub fn events(&self) -> &[NormalizedTraversalEvent] {
        &self.events
    }

    pub fn consumed_source_atoms(&self) -> &[u64] {
        &self.consumed_source_atoms
    }

    pub fn retained_children(&self) -> &[u64] {
        &self.retained_children
    }

    pub fn debug_policy(&self) -> RawInitializationDebugPolicy {
        self.debug_policy
    }

    pub fn initialized_prefix(&self) -> u32 {
        self.initialized.len() as u32
    }

    /// Implements `impl:TRAV-HEAP-STRICT-PREFIX`.
    /// Implements `impl:TRAV-HEAP-ELEMENT-ATOMICITY`.
    /// Requirements: `TRAV-HEAP-STRICT-PREFIX-001`,
    /// `TRAV-HEAP-ELEMENT-ATOMICITY-001`, `TRAV-HEAP-OWNERSHIP-001`.
    pub fn initialize_element(
        &mut self,
        expected_index: u32,
        element: AtomicTraversalElement,
    ) -> Result<InitializedPrefixId, HeapTraversalCapabilityError> {
        if !matches!(
            self.state,
            HeapTraversalDestinationState::Raw { .. }
                | HeapTraversalDestinationState::Initializing { .. }
        ) {
            return Err(HeapTraversalCapabilityError::InvalidState);
        }
        let prefix = self.initialized_prefix();
        if expected_index != prefix {
            return Err(HeapTraversalCapabilityError::NonPrefixInitialization);
        }
        if prefix >= self.capacity {
            return Err(HeapTraversalCapabilityError::PrefixOutOfBounds);
        }
        if element.physical_component_count != self.descriptor.physical_component_count
            || element.may_fail_after_first_store
        {
            return Err(HeapTraversalCapabilityError::NonAtomicElementInitialization);
        }
        if matches!(
            element.ownership,
            TraversalElementOwnershipAction::Borrow { .. }
        ) && !self.descriptor.permits_borrowed_elements
        {
            return Err(HeapTraversalCapabilityError::BorrowedElementUnsupported);
        }

        // Ownership transfer and all component stores form one semantic step.
        match element.ownership {
            TraversalElementOwnershipAction::Move { source_atom, .. } => {
                self.consumed_source_atoms.push(source_atom);
            }
            TraversalElementOwnershipAction::Retain { child, .. } => {
                self.retained_children.push(child);
            }
            TraversalElementOwnershipAction::Trivial
            | TraversalElementOwnershipAction::Borrow { .. } => {}
        }
        self.initialized.push(InitializedElement {
            ownership: element.ownership,
        });
        let initialized_prefix = self.initialized_prefix();
        self.state = HeapTraversalDestinationState::Initializing {
            destination: self.destination,
            initialized_prefix,
            capacity: self.capacity,
        };
        self.events
            .push(NormalizedTraversalEvent::TraversalInitialize {
                object: self.destination.0,
                index: expected_index,
            });
        Ok(InitializedPrefixId(initialized_prefix))
    }

    /// Implements `impl:TRAV-HEAP-PUBLISH`.
    /// Requirement: `TRAV-HEAP-PUBLISH-001`.
    pub fn publish(&mut self) -> Result<(), HeapTraversalCapabilityError> {
        if !matches!(
            self.state,
            HeapTraversalDestinationState::Raw { .. }
                | HeapTraversalDestinationState::Initializing { .. }
        ) {
            return Err(HeapTraversalCapabilityError::InvalidState);
        }
        if self.initialized_prefix() != self.capacity {
            return Err(HeapTraversalCapabilityError::PrematurePublication);
        }
        self.state = HeapTraversalDestinationState::Published;
        self.events
            .push(NormalizedTraversalEvent::TraversalPublish {
                object: self.destination.0,
            });
        Ok(())
    }

    /// Implements `impl:TRAV-HEAP-PREFIX-CLEANUP`.
    /// Implements `impl:TRAV-HEAP-PREFIX-INTEGRITY-VALIDATOR`.
    /// Requirements: `TRAV-HEAP-PREFIX-001`,
    /// `TRAV-HEAP-FAILURE-CLEANUP-001`, `TRAV-HEAP-PREFIX-INTEGRITY-001`.
    pub fn fail_and_destroy(
        &mut self,
        original_status: u32,
        descriptor: TraversalDescriptorId,
        claimed_prefix: u32,
    ) -> Result<u32, HeapTraversalCapabilityError> {
        if !matches!(
            self.state,
            HeapTraversalDestinationState::Raw { .. }
                | HeapTraversalDestinationState::Initializing { .. }
        ) {
            return Err(HeapTraversalCapabilityError::InvalidState);
        }
        let actual_prefix = self.initialized_prefix();
        if descriptor != self.descriptor.id
            || claimed_prefix != actual_prefix
            || claimed_prefix > self.capacity
        {
            return Err(HeapTraversalCapabilityError::CorruptCleanupMetadata);
        }
        self.events
            .push(NormalizedTraversalEvent::TraversalCleanupBegin {
                object: self.destination.0,
                initialized_prefix: actual_prefix,
            });
        // Only the structural initialized list is visited. No uninitialized
        // payload slot is loaded, regardless of its physical byte pattern.
        for (index, initialized) in self.initialized.iter().enumerate() {
            let child = match initialized.ownership {
                TraversalElementOwnershipAction::Move { child, .. }
                | TraversalElementOwnershipAction::Retain { child, .. } => Some(child),
                TraversalElementOwnershipAction::Trivial
                | TraversalElementOwnershipAction::Borrow { .. } => None,
            };
            if let Some(child) = child {
                self.events
                    .push(NormalizedTraversalEvent::TraversalReleaseElement {
                        object: self.destination.0,
                        index: index as u32,
                        child,
                    });
            }
        }
        self.events.push(NormalizedTraversalEvent::TraversalFree {
            object: self.destination.0,
        });
        self.state = HeapTraversalDestinationState::Destroyed;
        Ok(original_status)
    }

    /// Raw state may move through a CFG only as an explicit capability block
    /// parameter. It can never become a user value, result, or capture.
    pub fn validate_cfg_transfer(
        &self,
        explicit_capability_parameter: bool,
        user_visible: bool,
    ) -> Result<(), HeapTraversalCapabilityError> {
        if user_visible
            && matches!(
                self.state,
                HeapTraversalDestinationState::Raw { .. }
                    | HeapTraversalDestinationState::Initializing { .. }
            )
        {
            return Err(HeapTraversalCapabilityError::UserVisibleRawDestination);
        }
        if !explicit_capability_parameter
            && matches!(
                self.state,
                HeapTraversalDestinationState::Raw { .. }
                    | HeapTraversalDestinationState::Initializing { .. }
            )
        {
            return Err(HeapTraversalCapabilityError::UnauthorizedCfgEscape);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor() -> TraversalDescriptor {
        TraversalDescriptor {
            id: TraversalDescriptorId(7),
            physical_component_count: 1,
            permits_borrowed_elements: false,
        }
    }

    fn trivial() -> AtomicTraversalElement {
        AtomicTraversalElement {
            physical_component_count: 1,
            ownership: TraversalElementOwnershipAction::Trivial,
            may_fail_after_first_store: false,
        }
    }

    fn construction(capacity: u32) -> HeapTraversalConstruction {
        HeapTraversalConstruction::allocate(
            descriptor(),
            RawTraversalDestinationId(3),
            capacity,
            true,
            RawInitializationDebugPolicy::Uninitialized,
        )
        .unwrap()
    }

    #[test]
    fn empty_and_multi_element_destinations_publish_only_after_complete_initialization() {
        let mut empty = construction(0);
        empty.publish().unwrap();
        assert_eq!(empty.state(), HeapTraversalDestinationState::Published);

        let mut values = construction(3);
        assert_eq!(
            values.publish(),
            Err(HeapTraversalCapabilityError::PrematurePublication)
        );
        for index in 0..3 {
            values.initialize_element(index, trivial()).unwrap();
        }
        values.publish().unwrap();
        assert_eq!(values.initialized_prefix(), 3);
    }

    #[test]
    fn allocation_failure_precedes_all_ownership_transfers() {
        assert_eq!(
            HeapTraversalConstruction::allocate(
                descriptor(),
                RawTraversalDestinationId(1),
                2,
                false,
                RawInitializationDebugPolicy::Uninitialized,
            ),
            Err(HeapTraversalCapabilityError::AllocationFailed)
        );
    }

    #[test]
    fn strict_prefix_rejects_skips_duplicates_and_nonatomic_elements() {
        let mut values = construction(3);
        assert_eq!(
            values.initialize_element(1, trivial()),
            Err(HeapTraversalCapabilityError::NonPrefixInitialization)
        );
        values.initialize_element(0, trivial()).unwrap();
        assert_eq!(
            values.initialize_element(0, trivial()),
            Err(HeapTraversalCapabilityError::NonPrefixInitialization)
        );
        let mut fallible = trivial();
        fallible.may_fail_after_first_store = true;
        assert_eq!(
            values.initialize_element(1, fallible),
            Err(HeapTraversalCapabilityError::NonAtomicElementInitialization)
        );
    }

    #[test]
    fn failure_cleans_exact_initialized_prefix_in_deterministic_order() {
        let mut values = construction(5);
        for (index, child) in [11, 12, 13].into_iter().enumerate() {
            values
                .initialize_element(
                    index as u32,
                    AtomicTraversalElement {
                        physical_component_count: 1,
                        ownership: TraversalElementOwnershipAction::Move {
                            source_atom: 100 + index as u64,
                            child,
                        },
                        may_fail_after_first_store: false,
                    },
                )
                .unwrap();
        }
        assert_eq!(values.fail_and_destroy(91, descriptor().id, 3).unwrap(), 91);
        assert_eq!(values.consumed_source_atoms(), &[100, 101, 102]);
        let releases = values
            .events()
            .iter()
            .filter_map(|event| match event {
                NormalizedTraversalEvent::TraversalReleaseElement { index, child, .. } => {
                    Some((*index, *child))
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(releases, vec![(0, 11), (1, 12), (2, 13)]);
        assert_eq!(values.state(), HeapTraversalDestinationState::Destroyed);
    }

    #[test]
    fn cleanup_rejects_corrupt_prefix_before_reading_payload() {
        let mut values = construction(2);
        values.initialize_element(0, trivial()).unwrap();
        assert_eq!(
            values.fail_and_destroy(1, descriptor().id, 2),
            Err(HeapTraversalCapabilityError::CorruptCleanupMetadata)
        );
        assert!(!values.events().iter().any(|event| matches!(
            event,
            NormalizedTraversalEvent::TraversalReleaseElement { .. }
                | NormalizedTraversalEvent::TraversalFree { .. }
        )));
    }

    #[test]
    fn raw_destination_requires_explicit_cfg_capability_and_is_never_user_visible() {
        let values = construction(1);
        assert_eq!(
            values.validate_cfg_transfer(false, false),
            Err(HeapTraversalCapabilityError::UnauthorizedCfgEscape)
        );
        assert_eq!(
            values.validate_cfg_transfer(true, true),
            Err(HeapTraversalCapabilityError::UserVisibleRawDestination)
        );
        values.validate_cfg_transfer(true, false).unwrap();
    }

    #[test]
    fn borrowed_elements_require_a_representation_that_permits_them() {
        let mut values = construction(1);
        let borrowed = AtomicTraversalElement {
            physical_component_count: 1,
            ownership: TraversalElementOwnershipAction::Borrow { source: 4 },
            may_fail_after_first_store: false,
        };
        assert_eq!(
            values.initialize_element(0, borrowed),
            Err(HeapTraversalCapabilityError::BorrowedElementUnsupported)
        );
    }

    #[test]
    fn debug_poison_is_diagnostic_only_and_release_mode_requires_no_fill() {
        let normal = HeapTraversalConstruction::allocate(
            descriptor(),
            RawTraversalDestinationId(1),
            64,
            true,
            RawInitializationDebugPolicy::Uninitialized,
        )
        .unwrap();
        let poison = HeapTraversalConstruction::allocate(
            descriptor(),
            RawTraversalDestinationId(2),
            64,
            true,
            RawInitializationDebugPolicy::PoisonPattern,
        )
        .unwrap();
        assert_eq!(normal.initialized_prefix(), 0);
        assert_eq!(poison.initialized_prefix(), 0);
        assert_eq!(normal.events().len(), poison.events().len());
    }

    #[test]
    fn normalized_success_and_failure_traces_are_stable() {
        let mut success = construction(1);
        success.initialize_element(0, trivial()).unwrap();
        success.publish().unwrap();
        assert_eq!(
            success.events(),
            &[
                NormalizedTraversalEvent::TraversalAllocate {
                    object: 3,
                    length: 1,
                },
                NormalizedTraversalEvent::TraversalInitialize {
                    object: 3,
                    index: 0,
                },
                NormalizedTraversalEvent::TraversalPublish { object: 3 },
            ]
        );

        let mut failure = construction(1);
        assert_eq!(failure.fail_and_destroy(55, descriptor().id, 0), Ok(55));
        assert_eq!(
            failure.events(),
            &[
                NormalizedTraversalEvent::TraversalAllocate {
                    object: 3,
                    length: 1,
                },
                NormalizedTraversalEvent::TraversalCleanupBegin {
                    object: 3,
                    initialized_prefix: 0,
                },
                NormalizedTraversalEvent::TraversalFree { object: 3 },
            ]
        );
    }
}
