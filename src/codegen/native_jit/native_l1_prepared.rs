//! R1 prepared-component continuation, test64 only. This connects real secured
//! task/arena/ticket operations to a fixed local three-word carried frame.
//! It does not connect generated L1 code or its machine-frame/phi map. The old
//! S2 component's one provisional scalar capture remains unused and priced;
//! it is not substituted for a loop program's actual capture-site census.
use super::native_l1_frames::{AllocationObservation, PreparedWords};
use super::runtime::prepared_s2::{NativePreparedS2, native_s2_call};
use super::runtime::NativeS2CaptureDescriptor;
use crate::lir::backend_legal::native_l1_plan::NativeL1FrameLayout;
use crate::lir::interpreter::P0S2PrefixTrace;
use crate::lir::types::p0_s2::{P0S2Failure, P0S2BackingSpec, P0S2PreparedBacking};
use crate::lir::types::{P0S1Failure, P0S1Profile, P0S1Receipt};
use std::cell::Cell;

// Additional fixed component holder/observation envelope, not complete U_N.
// The unchanged S2 384-byte envelope and 40-byte provisional capture are
// separately retained. No unused grant becomes source/capture authority.
const EXTRA_HOLDER_BYTES: u64 = 512;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LoopObservation {
    first_status_at_cleanup: i32,
    cleanup_entries: u32,
    ticket_count_at_cleanup: usize,
    ticket_capacity: usize,
    ticket_base: usize,
}

struct LoopCompletion {
    first_status: i32,
    store: P0S1Receipt,
}

/// One local arena owner is always in frame cell 2. Cells 0/1 are scalar data.
/// The backing owns the current generation even while a helper publishes its
/// successor ticket. Normal methods never allocate or renew ticket capacity.
struct PreparedLoop<'a> {
    owner: Option<NativePreparedS2<'a>>,
    frame: Option<PreparedWords<'a>>,
    first_status: i32,
    observation: &'a Cell<LoopObservation>,
}

impl<'a> PreparedLoop<'a> {
    fn prepare(
        layout: &NativeL1FrameLayout,
        profile: P0S1Profile,
        tasks: [&[i64]; 2],
        arena: i64,
        ticket_capacity: usize,
        descriptor: NativeS2CaptureDescriptor,
        prefix: &'a Cell<P0S2PrefixTrace>,
        words: &'a Cell<AllocationObservation>,
        observation: &'a Cell<LoopObservation>,
    ) -> Result<Self, i32> {
        let refuse = |error: P0S1Failure| {
            observation.set(LoopObservation {
                first_status_at_cleanup: error.status(),
                ..LoopObservation::default()
            });
            error.status()
        };
        // A deliberately narrow local component shape, not the compiler's
        // full value inventory or a source-program/native admission decision.
        if layout.frame_words != 3 || layout.transfer_words != 3 {
            return Err(refuse(P0S1Failure::RuntimeIdentity));
        }
        let extra_holder = std::mem::size_of::<Self>()
            .checked_sub(std::mem::size_of::<NativePreparedS2<'a>>())
            .and_then(|n| n.checked_add(std::mem::size_of::<LoopCompletion>()))
            .and_then(|n| n.checked_add(std::mem::size_of::<Cell<LoopObservation>>()))
            .and_then(|n| n.checked_add(std::mem::size_of::<Cell<AllocationObservation>>()))
            .and_then(|n| n.checked_add(std::mem::size_of::<NativeL1FrameLayout>()))
            .and_then(|n| n.checked_add(2 * std::mem::size_of::<P0S1Profile>()))
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow))?;
        if extra_holder as u64 > EXTRA_HOLDER_BYTES {
            return Err(refuse(P0S1Failure::RuntimeIdentity));
        }
        let frame_bytes = layout.request_bytes()
            .map_err(|_| refuse(P0S1Failure::RequestOverflow))?;
        let extra = EXTRA_HOLDER_BYTES.checked_add(frame_bytes as u64)
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow))?;
        let setup = profile.setup_request_bytes.checked_sub(extra)
            .ok_or_else(|| refuse(P0S1Failure::SetupBudget))?;
        // Six zeroed words plus the three initial frame writes. Operations
        // after preparation are not repaid from this initialization debit.
        let initialization = profile.initialization_words.checked_sub(9)
            .ok_or_else(|| refuse(P0S1Failure::InitializationBudget))?;
        let terminal = profile.terminal_records.checked_sub(1)
            .ok_or_else(|| refuse(P0S1Failure::TerminalBudget))?;
        let component_profile = P0S1Profile {
            setup_request_bytes: setup,
            initialization_words: initialization,
            terminal_records: terminal,
            ..profile
        };
        // Prove numeric fit for both layers before the first provisional
        // acquisition. q is never used to infer or enlarge ticket capacity.
        let required = NativePreparedS2::required_setup(ticket_capacity)
            .map_err(|error| { observation.set(LoopObservation {
                first_status_at_cleanup: error.status(), ..LoopObservation::default()
            }); error.status() })?;
        if setup < required { return Err(refuse(P0S1Failure::SetupBudget)); }
        if component_profile.root_records != 3 || ticket_capacity < 4 {
            return Err(refuse(P0S1Failure::RuntimeIdentity));
        }
        if terminal < 5 { return Err(refuse(P0S1Failure::TerminalBudget)); }
        let tickets = u64::try_from(ticket_capacity).map_err(|_| refuse(P0S1Failure::RequestOverflow))?;
        let requests = tickets.checked_mul(32).and_then(|n| n.checked_add(40))
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow))?;
        let native_initialization = tickets.checked_mul(9).and_then(|n| n.checked_add(10))
            .ok_or_else(|| refuse(P0S1Failure::RequestOverflow))?;
        let sequence_profile = P0S1Profile {
            setup_request_bytes: setup.checked_sub(requests)
                .ok_or_else(|| refuse(P0S1Failure::SetupBudget))?,
            initialization_words: initialization.checked_sub(native_initialization)
                .ok_or_else(|| refuse(P0S1Failure::InitializationBudget))?,
            terminal_records: terminal - 2, ..component_profile
        };
        let specs = [
            P0S2BackingSpec::task(i64::try_from(tasks[0].len()).map_err(|_| refuse(P0S1Failure::RequestOverflow))?),
            P0S2BackingSpec::task(i64::try_from(tasks[1].len()).map_err(|_| refuse(P0S1Failure::RequestOverflow))?),
            P0S2BackingSpec::arena(arena),
        ];
        P0S2PreparedBacking::source_fit(sequence_profile, &specs).map_err(|error| {
            observation.set(LoopObservation {
                first_status_at_cleanup: error.status(), ..LoopObservation::default()
            }); error.status()
        })?;
        // Acquire frame storage before the existing component can activate a
        // task root. Descriptor/target checks still belong to that consumer.
        let mut frame = PreparedWords::prepare(layout, words).map_err(refuse)?;
        frame.initialize(&[arena, 0, 0]).expect("private exact prepared frame");
        let owner = NativePreparedS2::prepare_observed(
            component_profile, tasks, arena, ticket_capacity, descriptor, None, prefix,
        ).map_err(|(error, _)| {
            // The core fixes its returned error before its own prefix cleanup;
            // this layer fixes that same status before the frame guard drops.
            observation.set(LoopObservation {
                first_status_at_cleanup: error.status(), cleanup_entries: 1,
                ..LoopObservation::default()
            });
            error.status()
        })?;
        let (_, capacity, base) = owner.ticket_census_for_test();
        observation.set(LoopObservation {
            ticket_capacity: capacity, ticket_base: base, ..LoopObservation::default()
        });
        Ok(Self { owner: Some(owner), frame: Some(frame), first_status: 0, observation })
    }

    fn note_status(&mut self, status: i32) {
        if self.first_status == 0 && status != 0 { self.first_status = status; }
    }

    fn call(&mut self, operation: i32, a: i64, b: i64, c: i64) -> Result<i64, i32> {
        if self.first_status != 0 { return Err(self.first_status); }
        let mut output = -923;
        let owner = self.owner.as_mut().expect("live component");
        // The output is a disjoint stack scalar, not an alias of owner/backing.
        let status = unsafe {
            native_s2_call(std::ptr::from_mut(owner).cast(), operation, a, b, c, &mut output)
        };
        self.note_status(status);
        if status == 0 { Ok(output) } else { Err(self.first_status) }
    }

    fn state(&self) -> [i64; 3] {
        self.frame.as_ref().expect("live frame").values().try_into()
            .expect("private exact frame shape")
    }

    fn publish_state(&mut self, state: [i64; 3]) {
        // Frame is private, its exact shape was checked before acquisition,
        // and no failing transfer occurs between a write and this publication.
        self.frame.as_mut().unwrap().initialize(&state).expect("private exact prepared frame");
    }

    fn create_arena(&mut self) -> Result<(), i32> {
        let [n, value, current] = self.state();
        if current != 0 {
            self.note_status(P0S2Failure::PreparedShape.status());
            return Err(self.first_status);
        }
        let next = self.call(4, n, 0, 0)?;
        self.publish_state([n, value, next]);
        Ok(())
    }

    fn read_task(&mut self, slot: i64, index: i64) -> Result<i64, i32> {
        let task = self.call(0, slot, 0, 0)?;
        self.call(1, task, index, 0)
    }

    fn read_owner(&mut self, index: i64) -> Result<i64, i32> {
        self.call(2, self.state()[2], index, 0)
    }

    fn write_owner(&mut self, index: i64, value: i64) -> Result<(), i32> {
        let [counter, scalar, current] = self.state();
        let next = self.call(3, current, index, value)?;
        // The legacy helper secures a successor ticket before WRITE commit.
        // Publish that current owner before any later fallible operation.
        self.publish_state([counter, scalar, next]);
        Ok(())
    }

    fn take_owner(&mut self) -> Result<(), i32> {
        let [counter, scalar, current] = self.state();
        let next = self.call(6, current, 0, 0)?;
        self.publish_state([counter, scalar, next]);
        Ok(())
    }

    fn backedge(&mut self, counter: i64, scalar: i64) -> Result<(), i32> {
        if self.first_status != 0 { return Err(self.first_status); }
        let owner = self.state()[2];
        self.publish_state([counter, scalar, owner]);
        let result = self.frame.as_mut().unwrap()
            .parallel_transfer(&[(0, 0), (1, 1), (2, 2)]);
        if let Err(error) = result {
            self.note_status(error.status());
            return Err(self.first_status);
        }
        Ok(())
    }

    fn release_owner(&mut self) -> Result<(), i32> {
        let [counter, scalar, current] = self.state();
        if current == 0 { return Ok(()); }
        // Required cleanup bypasses normal sticky refusal, and never replaces
        // the earlier first status with a later cleanup error.
        match self.owner.as_mut().unwrap().release_for_required_cleanup(current) {
            Ok(()) => { self.publish_state([counter, scalar, 0]); Ok(()) }
            Err(error) => { self.note_status(error.status()); Err(error.status()) }
        }
    }

    fn cleanup_entry(&mut self) {
        let (used, capacity, base) = self.owner.as_ref().unwrap().ticket_census_for_test();
        self.observation.set(LoopObservation {
            first_status_at_cleanup: self.first_status, cleanup_entries: 1,
            ticket_count_at_cleanup: used, ticket_capacity: capacity, ticket_base: base,
        });
    }

    fn finish(mut self, status: i32) -> LoopCompletion {
        self.note_status(status);
        if let Some(error) = self.owner.as_ref().unwrap().first_failure() {
            self.note_status(error.status());
        }
        if self.state()[2] != 0 {
            self.note_status(P0S2Failure::UndischargedOwner.status());
        }
        self.cleanup_entry();
        let _ = self.release_owner();
        let done = self.owner.take().unwrap().finish();
        // The local invariant is one arena owner with automatic task disposal.
        // A new terminal failure after cleanup would invalidate this component.
        assert!(done.first_failure.is_none() ||
            done.first_failure.is_some_and(|error| error.status() == self.first_status));
        drop(self.frame.take());
        LoopCompletion { first_status: self.first_status, store: done.store }
    }
}

impl Drop for PreparedLoop<'_> {
    fn drop(&mut self) {
        if self.owner.is_none() { return; }
        // Abandonment fixes its first status before any component cleanup.
        self.note_status(P0S2Failure::UndischargedOwner.status());
        self.cleanup_entry();
        let _ = self.release_owner();
        drop(self.owner.take());
        drop(self.frame.take());
    }
}

fn layout() -> NativeL1FrameLayout {
    NativeL1FrameLayout { function: crate::lir::ids::LirFunctionId::from_u32(0),
        frame_words: 3, transfer_words: 3, slots: Vec::new(), edges: Vec::new() }
}
fn descriptor() -> NativeS2CaptureDescriptor {
    NativeS2CaptureDescriptor::scalar(crate::lir::ids::ClosureLayoutId::from_u32(0))
}
// Independent literal class: 384 + 512 + 3*32 + 16*32 + 40 + 48 = 1592.
// Payload: (4+1+4)*8=72. Initialization: 16*9+10+8+2+4+6+3=177.
// Terminal: three backing roots, ticket table, unused RC grant and word block.
const FUNDED: P0S1Profile = P0S1Profile {
    root_records: 3, setup_request_bytes: 1592, payload_request_bytes: 72,
    initialization_words: 177, terminal_records: 6,
};

#[test]
fn native_l1_component_task_loop_keeps_backing_and_fixed_ticket_storage() {
    let prefix = Cell::new(P0S2PrefixTrace::default());
    let words = Cell::new(AllocationObservation::default());
    let observation = Cell::new(LoopObservation::default());
    let mut task = [1, 2, 3, 4];
    let mut state = PreparedLoop::prepare(&layout(), FUNDED, [&task, &[0]], 4, 16,
        descriptor(), &prefix, &words, &observation).unwrap();
    task.fill(99); // preparation copied the task; q=0 is ordinary task data.
    state.create_arena().unwrap();
    let before = state.owner.as_ref().unwrap().ticket_census_for_test();
    let frame_before = words.get();
    let initial_word = state.state()[2];
    let initial_owner = state.owner.as_mut().unwrap().owner_snapshot_for_test(initial_word, 0).unwrap();
    let tickets_before = prefix.get().records[0];
    let mut sum = 0;
    for index in 0..4 {
        sum += state.read_task(0, index).unwrap();
        state.write_owner(index, sum).unwrap();
        state.take_owner().unwrap();
        state.backedge(3-index, sum).unwrap();
        let (used, capacity, base) = state.owner.as_ref().unwrap().ticket_census_for_test();
        assert_eq!((capacity, base), (before.1, before.2));
        assert_eq!(used, 5 + index as usize * 2);
        let word = state.state()[2];
        let current = state.owner.as_mut().unwrap().owner_snapshot_for_test(word, index).unwrap();
        assert_eq!(current.0, initial_owner.0, "same physical arena backing");
        assert_eq!(current.1, initial_owner.1 + 2 * (index as u32 + 1));
        assert_eq!(current.2, sum);
    }
    assert_eq!(state.read_owner(3).unwrap(), 10);
    assert_eq!(state.read_task(1, 0).unwrap(), 0);
    assert_eq!(words.get(), frame_before);
    assert_eq!(prefix.get().records[0], tickets_before);
    state.release_owner().unwrap();
    let done = state.finish(0);
    assert_eq!(done.first_status, 0);
    assert_eq!((done.store.published_roots, done.store.released_roots, done.store.live_roots), (3, 3, 0));
    assert_eq!(done.store.backing_allocations, done.store.backing_deallocations);
    assert_eq!(words.get().dealloc_returns, 1);
    assert_eq!(observation.get().first_status_at_cleanup, 0);
    let closed = observation.get();
    assert_eq!(closed.cleanup_entries, 1);
    assert_eq!((closed.ticket_count_at_cleanup, closed.ticket_capacity, closed.ticket_base),
        (11, 16, before.2));
}

#[test]
fn native_l1_component_population_refuses_before_write_commit() {
    let prefix = Cell::new(P0S2PrefixTrace::default());
    let words = Cell::new(AllocationObservation::default());
    let observation = Cell::new(LoopObservation::default());
    let mut state = PreparedLoop::prepare(&layout(), FUNDED, [&[1,2,3,4], &[0]], 4, 4,
        descriptor(), &prefix, &words, &observation).unwrap();
    state.create_arena().unwrap();
    state.take_owner().unwrap(); // all four secured tickets have been reached
    let current = state.state()[2];
    let old = state.owner.as_mut().unwrap().owner_snapshot_for_test(current, 0).unwrap();
    let status = state.write_owner(0, 999).unwrap_err();
    assert_eq!(status, P0S2Failure::PreparedPopulation.status());
    assert_eq!(state.state()[2], current);
    assert_eq!(state.owner.as_mut().unwrap().owner_snapshot_for_test(current, 0).unwrap(), old);
    let done = state.finish(0);
    assert_eq!(done.first_status, status);
    assert_eq!(done.store.live_roots, 0);
    assert_eq!(observation.get().first_status_at_cleanup, status);
    assert_eq!(words.get().dealloc_returns, 1);
}

#[test]
fn native_l1_component_first_index_status_survives_current_owner_cleanup() {
    let prefix = Cell::new(P0S2PrefixTrace::default());
    let words = Cell::new(AllocationObservation::default());
    let observation = Cell::new(LoopObservation::default());
    let mut state = PreparedLoop::prepare(&layout(), FUNDED, [&[1,2,3,4], &[0]], 4, 16,
        descriptor(), &prefix, &words, &observation).unwrap();
    state.create_arena().unwrap();
    state.write_owner(0, 73).unwrap();
    let current = state.state()[2];
    let status = state.read_owner(4).unwrap_err();
    assert_eq!(status, P0S2Failure::Index.status());
    assert_eq!(state.write_owner(0, 999), Err(status));
    assert_eq!(state.owner.as_mut().unwrap().owner_snapshot_for_test(current, 0).unwrap().2, 73);
    let done = state.finish(crate::lir::status::STATUS_INTEGER_OVERFLOW);
    assert_eq!(done.first_status, status);
    assert_eq!(done.store.live_roots, 0);
    assert_eq!(observation.get().first_status_at_cleanup, status);
    assert_eq!(words.get().dealloc_returns, 1);
}

#[test]
fn native_l1_component_external_first_status_precedes_disposal() {
    let prefix = Cell::new(P0S2PrefixTrace::default());
    let words = Cell::new(AllocationObservation::default());
    let observation = Cell::new(LoopObservation::default());
    let mut state = PreparedLoop::prepare(&layout(), FUNDED, [&[1,2,3,4], &[0]], 4, 16,
        descriptor(), &prefix, &words, &observation).unwrap();
    state.create_arena().unwrap();
    let status = crate::lir::status::STATUS_INTEGER_OVERFLOW;
    state.note_status(status);
    assert_eq!(state.read_task(0, 0), Err(status));
    let done = state.finish(P0S2Failure::Index.status());
    assert_eq!(done.first_status, status);
    assert_eq!(observation.get().first_status_at_cleanup, status);
    assert_eq!(done.store.live_roots, 0);
    assert_eq!(words.get().dealloc_returns, 1);
}

#[test]
fn native_l1_component_unfunded_prefix_reaches_no_allocator() {
    let prefix = Cell::new(P0S2PrefixTrace::default());
    let words = Cell::new(AllocationObservation::default());
    let observation = Cell::new(LoopObservation::default());
    // One byte below this independently priced 16-ticket component.
    let profile = P0S1Profile { setup_request_bytes: 1591, ..FUNDED };
    let status = PreparedLoop::prepare(&layout(), profile, [&[1,2,3,4], &[0]], 4, 16,
        descriptor(), &prefix, &words, &observation).err().unwrap();
    assert_eq!(status, P0S1Failure::SetupBudget.status());
    assert_eq!(prefix.get(), P0S2PrefixTrace::default());
    assert_eq!(words.get(), AllocationObservation::default());
    assert_eq!(observation.get().first_status_at_cleanup, status);
}

#[test]
fn native_l1_component_abandonment_fixes_status_and_releases_frame() {
    let prefix = Cell::new(P0S2PrefixTrace::default());
    let words = Cell::new(AllocationObservation::default());
    let observation = Cell::new(LoopObservation::default());
    let mut state = PreparedLoop::prepare(&layout(), FUNDED, [&[1,2,3,4], &[0]], 4, 16,
        descriptor(), &prefix, &words, &observation).unwrap();
    state.create_arena().unwrap();
    state.take_owner().unwrap();
    drop(state);
    assert_eq!(observation.get().first_status_at_cleanup, P0S2Failure::UndischargedOwner.status());
    assert_eq!(words.get().dealloc_returns, 1);
}
