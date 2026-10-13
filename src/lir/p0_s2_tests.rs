//! Kernel controls only. These are NOT the required genuine Loom/Interpreter
//! no-loop program, compiler capability rejections or native observations.
use super::*;
use super::super::P0S1AllocationFault;

const T4: [i64; 4] = [11, 23, 37, 41];
const T64: [i64; 64] = [
    11, 23, 37, 41, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115,
    116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131,
    132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147,
    148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163,
];
// Independent pinned 64-bit cfg(test) literals: two 32-byte root records,
// S1's 224-byte inline population and S2's 8-byte RefCell state. These do not
// call a calculation under test to choose an allowance.
const FOUR: P0S1Profile = P0S1Profile {
    root_records: 2, setup_request_bytes: 296, payload_request_bytes: 64,
    initialization_words: 12, terminal_records: 2,
};
const SIXTY_FOUR: P0S1Profile = P0S1Profile {
    root_records: 2, setup_request_bytes: 296, payload_request_bytes: 1024,
    initialization_words: 192, terminal_records: 2,
};
const ONE: P0S1Profile = P0S1Profile {
    root_records: 1, setup_request_bytes: 264, payload_request_bytes: 32,
    initialization_words: 8, terminal_records: 1,
};

fn closed(receipt: P0S1Receipt, roots: u32, backings: u32, arena_bytes: u64) {
    assert_eq!(receipt.published_roots, roots);
    assert_eq!(receipt.released_roots, roots);
    assert_eq!(receipt.live_roots, 0);
    assert_eq!(receipt.backing_allocations, backings);
    assert_eq!(receipt.backing_deallocations, backings);
    assert_eq!(receipt.metadata_request_bytes, arena_bytes);
    assert_eq!(receipt.metadata_released_bytes, arena_bytes);
}

fn kernel_no_loop(
    host: &[i64], profile: P0S1Profile, r: i64, w: i64, u: i64, v: i64,
) -> P0S2Completion<([i64; 3], i64)> {
    P0S2Session::run(profile, |session| {
        let task = session.import_task(P0S2TaskInput::i64(host))?;
        let arena = session.new_zero(host.len() as i64)?;
        {
            let loan = session.read_owner(&arena)?;
            assert_eq!(loan.length()?, host.len() as i64);
        }
        let first = session.read_task(&task)?.read(r)?;
        let before = session.store.borrow().allocation_trace_for_test();
        let old_backing = {
            let store = session.store.borrow();
            P0S2Session::record(&store, arena.descriptor)?.payload as usize
        };
        let next = session.write(&arena, w, v)?;
        {
            let store = session.store.borrow();
            let root = P0S2Session::record(&store, next.descriptor)?;
            assert_eq!(root.payload as usize, old_backing);
            assert_eq!(root.s2_generation, 2);
            // Actual store-only allocation observations; no claim that every
            // interpreter/helper/copy family has been instrumented.
            assert_eq!(store.allocation_trace_for_test(), before);
        }
        assert_eq!(session.read_owner(&arena).err(), Some(P0S2Failure::StaleOwner));
        let changed = session.read_owner(&next)?.read(w)?;
        let untouched = session.read_owner(&next)?.read(u)?;
        let values = [first, changed, untouched];
        let diagnostic = first + 100 * changed + 10000 * untouched;
        session.release(&next)?;
        Ok((values, diagnostic))
    }).unwrap()
}

#[test]
fn s2_kernel_setup_and_population_literals() {
    assert_eq!(std::mem::size_of::<P0S1Root>(), 32);
    assert_eq!(std::mem::align_of::<P0S1Root>(), 8);
    assert_eq!(std::mem::size_of::<P0S1Profile>(), 32);
    assert_eq!(std::mem::size_of::<P0S1Receipt>(), 48);
    assert_eq!(std::mem::size_of::<P0S1Store>(), 136);
    assert_eq!(std::mem::size_of::<RefCell<P0S1Store>>(), 144);
    assert_eq!(std::mem::size_of::<Descriptor>(), 16);
    assert_eq!(provisional_setup_request(1), Ok(264));
    assert_eq!(provisional_setup_request(2), Ok(296));
    assert_eq!(provisional_task_arena_profile(4, 4), Ok(FOUR));
    assert_eq!(provisional_task_arena_profile(64, 64), Ok(SIXTY_FOUR));
    assert_eq!(provisional_task_arena_profile(-1, 4), Err(P0S1Failure::InvalidLength));
    assert_eq!(provisional_task_arena_profile(4, i64::MAX), Err(P0S1Failure::RequestOverflow));
    let constructor = P0S2Session::run(ONE, |session| {
        assert_eq!(session.new_zero(i64::MAX).err(), Some(P0S2Failure::Store(P0S1Failure::RequestOverflow)));
        assert_eq!(session.store.borrow().created, 0);
        assert_eq!(session.store.borrow().allocation_trace_for_test().backing_boundary_calls, 0);
        let baseline = session.new_zero(4)?;
        assert_eq!(session.read_owner(&baseline)?.read(2)?, 0);
        session.release(&baseline)?;
        Ok(())
    }).unwrap();
    assert_eq!(constructor.result, Ok(()));
    closed(constructor.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_no_loop_four_and_alternate_arguments() {
    let first = kernel_no_loop(&T4, FOUR, 2, 1, 0, 73);
    assert_eq!(first.result, Ok(([37, 73, 0], 7337)));
    closed(first.receipt, 2, 2, 64);
    assert_eq!(first.receipt.initialized_bytes, 96); // import zero+copy 64, arena zero 32
    let alternate = kernel_no_loop(&T4, FOUR, 0, 3, 1, 89);
    assert_eq!(alternate.result, Ok(([11, 89, 0], 8911)));
    closed(alternate.receipt, 2, 2, 64);
    assert_eq!(T4, [11, 23, 37, 41]);
}

#[test]
fn s2_kernel_no_loop_sixty_four_separate_account() {
    let first = kernel_no_loop(&T64, SIXTY_FOUR, 2, 1, 0, 73);
    assert_eq!(first.result, Ok(([37, 73, 0], 7337)));
    closed(first.receipt, 2, 2, 64);
    assert_eq!(first.receipt.initialized_bytes, 1536);
    let alternate = kernel_no_loop(&T64, SIXTY_FOUR, 0, 63, 1, 89);
    assert_eq!(alternate.result, Ok(([11, 89, 0], 8911)));
    closed(alternate.receipt, 2, 2, 64);
}

#[test]
fn s2_kernel_read_edges_and_signed_bounds() {
    for (host, profile, last, expected) in [
        (T4.as_slice(), FOUR, 3, 41), (T64.as_slice(), SIXTY_FOUR, 63, 163),
    ] {
        let result = P0S2Session::run(profile, |session| {
            let task = session.import_task(P0S2TaskInput::i64(host))?;
            let loan = session.read_task(&task)?;
            assert_eq!(loan.read(0)?, 11);
            assert_eq!(loan.read(last)?, expected);
            for invalid in [-1, host.len() as i64, i64::MAX] {
                assert_eq!(loan.read(invalid), Err(P0S2Failure::Index));
            }
            Ok(())
        }).unwrap();
        assert_eq!(result.result, Ok(()));
        closed(result.receipt, 1, 1, 64);
    }
}

#[test]
fn s2_kernel_empty_import_and_arena_have_no_valid_cell() {
    let empty = P0S1Profile { payload_request_bytes: 0, initialization_words: 0, ..FOUR };
    let result = P0S2Session::run(empty, |session| {
        let task = session.import_task(P0S2TaskInput::i64(&[]))?;
        let arena = session.new_zero(0)?;
        assert_eq!(session.read_task(&task)?.length()?, 0);
        assert_eq!(session.read_task(&task)?.read(0), Err(P0S2Failure::Index));
        assert_eq!(session.read_owner(&arena)?.read(0), Err(P0S2Failure::Index));
        assert_eq!(session.write(&arena, 0, 9).err(), Some(P0S2Failure::Index));
        session.release(&arena)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 2, 0, 64);
    assert_eq!(result.receipt.initialized_bytes, 0);
}

#[test]
fn s2_kernel_write_edges_and_precommit_bounds() {
    for edge in [0, 3] {
        let result = P0S2Session::run(ONE, |session| {
            let arena = session.new_zero(4)?;
            for invalid in [-1, 4, i64::MAX] {
                assert_eq!(session.write(&arena, invalid, 73).err(), Some(P0S2Failure::Index));
                assert_eq!(session.read_owner(&arena)?.read(1)?, 0);
                assert_eq!(P0S2Session::record(&session.store.borrow(), arena.descriptor)?.s2_generation, 1);
            }
            let next = session.write(&arena, edge, 73)?;
            let loan = session.read_owner(&next)?;
            for index in 0..4 {
                assert_eq!(loan.read(index)?, if index == edge { 73 } else { 0 });
            }
            drop(loan);
            session.release(&next)?;
            Ok(())
        }).unwrap();
        assert_eq!(result.result, Ok(()));
        closed(result.receipt, 1, 1, 32);
    }
}

#[test]
fn s2_kernel_write_and_drop_require_ended_read_loans() {
    let result = P0S2Session::run(ONE, |session| {
        let arena = session.new_zero(4)?;
        let loan = session.read_owner(&arena)?;
        let second = session.read_owner(&arena)?;
        assert_eq!(P0S2Session::record(&session.store.borrow(), arena.descriptor)?.s2_read_loans, 2);
        assert_eq!(session.write(&arena, 1, 73).err(), Some(P0S2Failure::NotExclusive));
        assert_eq!(session.release(&arena), Err(P0S2Failure::NotExclusive));
        assert_eq!(loan.read(1)?, 0);
        drop(loan);
        assert_eq!(P0S2Session::record(&session.store.borrow(), arena.descriptor)?.s2_read_loans, 1);
        assert_eq!(session.write(&arena, 1, 73).err(), Some(P0S2Failure::NotExclusive));
        assert_eq!(second.read(1)?, 0);
        drop(second);
        let next = session.write(&arena, 1, 73)?;
        assert_eq!(session.read_owner(&next)?.read(1)?, 73);
        session.release(&next)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_double_successor_and_all_old_owner_uses_refuse() {
    let result = P0S2Session::run(ONE, |session| {
        let old = session.new_zero(4)?;
        // Intentional descriptor corruption, not a second valid source owner.
        let alias = P0S2Owner { descriptor: old.descriptor, brand: PhantomData };
        let next = session.write(&old, 1, 73)?;
        assert_eq!(session.write(&alias, 2, 89).err(), Some(P0S2Failure::StaleOwner));
        assert_eq!(session.read_owner(&old).err(), Some(P0S2Failure::StaleOwner));
        assert_eq!(session.write(&old, 0, 89).err(), Some(P0S2Failure::StaleOwner));
        assert_eq!(session.release(&old), Err(P0S2Failure::StaleOwner));
        assert_eq!(session.read_owner(&next)?.read(2)?, 0);
        session.release(&next)?;
        assert_eq!(session.release(&next), Err(P0S2Failure::StaleOwner));
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_immutable_import_cannot_become_a_writable_or_s1_owner() {
    let result = P0S2Session::run(FOUR, |session| {
        let task = session.import_task(P0S2TaskInput::i64(&T4))?;
        assert_eq!(session.read_task(&task)?.read(2)?, 37);
        let forged = P0S2Owner { descriptor: task.descriptor, brand: PhantomData };
        assert_eq!(session.write(&forged, 2, 73).err(), Some(P0S2Failure::WrongMode));
        assert_eq!(session.release(&forged), Err(P0S2Failure::WrongMode));
        assert_eq!(session.store.borrow().length(task.descriptor.handle), Err(P0S1Failure::InvalidOwner));
        assert_eq!(session.read_task(&task)?.read(2)?, 37);
        let arena = session.new_zero(4)?;
        let forged_task = P0S2Task { descriptor: arena.descriptor, brand: PhantomData };
        assert_eq!(session.read_task(&forged_task).err(), Some(P0S2Failure::WrongMode));
        assert_eq!(session.read_owner(&arena)?.read(0)?, 0);
        session.release(&arena)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 2, 2, 64);
    assert_eq!(result.receipt.initialized_bytes, 96);
}

#[test]
fn s2_kernel_import_length_and_typed_snapshot_custody() {
    for length in [-1, 3, 5] {
        assert!(matches!(P0S2TaskInput::with_length(&T4, length), Err(P0S2Failure::ImportLength)));
    }
    let result = P0S2Session::run(ONE, |session| {
        let mut host = T4;
        let task = session.import_task(P0S2TaskInput::with_length(&host, 4)?)?;
        host[2] = 99; // immutable host borrow ended after the completed copy
        let loan = session.read_task(&task)?;
        for (index, expected) in T4.into_iter().enumerate() {
            assert_eq!(loan.read(index as i64)?, expected);
        }
        assert_eq!(host, [11, 23, 99, 41]);
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_foreign_root_refuses_before_payload_access() {
    let result = P0S2Session::run(ONE, |session| {
        let arena = session.new_zero(4)?;
        assert_eq!(session.read_owner(&arena)?.read(0)?, 0);
        let foreign = P0S2Owner {
            descriptor: Descriptor { arena: 0, ..arena.descriptor }, brand: PhantomData,
        };
        assert_eq!(session.read_owner(&foreign).err(), Some(P0S2Failure::ForeignRoot));
        assert_eq!(session.write(&foreign, 0, 73).err(), Some(P0S2Failure::ForeignRoot));
        assert_eq!(session.release(&foreign), Err(P0S2Failure::ForeignRoot));
        session.release(&arena)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_simultaneously_live_invocations_do_not_share_descriptors() {
    let outer = P0S2Session::run(ONE, |first| {
        let a = first.new_zero(4)?;
        let inner = P0S2Session::run(ONE, |second| {
            let b = second.new_zero(4)?;
            assert_eq!(a.descriptor.handle, b.descriptor.handle);
            assert_eq!(a.descriptor.generation, b.descriptor.generation);
            assert_ne!(a.descriptor.arena, b.descriptor.arena);
            // Intentional internal forge crosses the otherwise invariant brand.
            let foreign = P0S2Owner { descriptor: a.descriptor, brand: PhantomData };
            assert_eq!(second.read_owner(&foreign).err(), Some(P0S2Failure::ForeignRoot));
            assert_eq!(second.write(&foreign, 0, 73).err(), Some(P0S2Failure::ForeignRoot));
            assert_eq!(second.read_owner(&b)?.read(0)?, 0);
            second.release(&b)?;
            Ok(())
        }).unwrap();
        assert_eq!(inner.result, Ok(()));
        closed(inner.receipt, 1, 1, 32);
        assert_eq!(first.read_owner(&a)?.read(0)?, 0);
        first.release(&a)?;
        Ok(())
    }).unwrap();
    assert_eq!(outer.result, Ok(()));
    closed(outer.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_published_witness_corruption_is_fatal_before_loan_issue() {
    // Test controller only: it restores exact allocator fields before any
    // destruction. It does not turn a fatal program outcome into a completion
    // receipt or authorize source recovery from invariant corruption.
    let session = P0S2Session {
        store: RefCell::new(P0S1Store::new(ONE).unwrap()), brand: PhantomData,
    };
    let arena = session.new_zero(4).unwrap();
    assert_eq!(session.read_owner(&arena).unwrap().read(0).unwrap(), 0);
    for corruption in 0..3 {
        let (saved_request, saved_payload, saved_loans) = {
            let mut store = session.store.borrow_mut();
            let root = P0S2Session::record_mut(&mut store, arena.descriptor).unwrap();
            let saved = (root.request_bytes, root.payload, root.s2_read_loans);
            match corruption {
                0 => root.request_bytes = 24,
                1 => root.payload = std::ptr::null_mut(),
                _ => root.payload = usize::MAX as *mut i64,
            }
            saved
        };
        let issued = std::cell::Cell::new(false);
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let loan = session.read_owner(&arena)?;
            issued.set(true);
            // A regression must fail safely: do not dereference the corrupted
            // backing or run a loan destructor against its invalid witness.
            std::mem::forget(loan);
            Ok::<(), P0S2Failure>(())
        }));
        let panicked = outcome.is_err();
        // Restore before assertion, even when a regression failed to panic.
        {
            let store = session.store.borrow_mut();
            let root = unsafe { &mut *store.roots.as_ptr().add(arena.descriptor.handle.0 as usize) };
            root.request_bytes = saved_request;
            root.payload = saved_payload;
            root.s2_read_loans = saved_loans;
        }
        drop(outcome);
        assert!(panicked);
        assert!(!issued.get());
        assert_eq!(session.read_owner(&arena).unwrap().read(0).unwrap(), 0);
    }
    session.release(&arena).unwrap();
    // Deliberately no P0S2Completion; controller destruction only.
}

#[test]
fn s2_kernel_read_loan_capacity_refuses_without_issuing_a_loan() {
    let result = P0S2Session::run(ONE, |session| {
        let arena = session.new_zero(4)?;
        {
            let mut store = session.store.borrow_mut();
            P0S2Session::record_mut(&mut store, arena.descriptor)?.s2_read_loans = u16::MAX;
        }
        assert_eq!(session.read_owner(&arena).err(), Some(P0S2Failure::LoanCapacity));
        {
            let mut store = session.store.borrow_mut();
            let root = P0S2Session::record_mut(&mut store, arena.descriptor)?;
            assert_eq!(root.s2_read_loans, u16::MAX);
            // Restore the deliberate corruption; no real outstanding loan exists.
            root.s2_read_loans = 0;
        }
        assert_eq!(session.read_owner(&arena)?.read(0)?, 0);
        session.release(&arena)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_old_operands_chain_successors_without_new_payload() {
    let result = P0S2Session::run(ONE, |session| {
        let initial = session.new_zero(4)?;
        let first = session.write(&initial, 1, 29)?;
        let old = session.read_owner(&first)?.read(1)?;
        assert_eq!(old, 29);
        let before = session.store.borrow().allocation_trace_for_test();
        let second = session.write(&first, 1, 73)?;
        let third = session.write(&second, 2, old)?;
        assert_eq!(session.read_owner(&third)?.read(1)?, 73);
        assert_eq!(session.read_owner(&third)?.read(2)?, 29);
        assert_eq!(session.store.borrow().allocation_trace_for_test(), before);
        session.release(&third)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_setup_and_terminal_one_short_precede_invocation() {
    assert_eq!(kernel_no_loop(&T4, FOUR, 2, 1, 0, 73).result, Ok(([37, 73, 0], 7337)));
    for (profile, expected) in [
        (P0S1Profile { setup_request_bytes: 295, ..FOUR }, P0S1Failure::SetupBudget),
        (P0S1Profile { terminal_records: 1, ..FOUR }, P0S1Failure::TerminalBudget),
    ] {
        let called = std::cell::Cell::new(false);
        let result = P0S2Session::run(profile, |_| { called.set(true); Ok(()) });
        assert!(matches!(result, Err(P0S2Failure::Store(error)) if error == expected));
        assert!(!called.get());
    }
}

#[test]
fn s2_kernel_arena_one_short_preserves_import_then_cleans_host_root() {
    assert_eq!(kernel_no_loop(&T4, FOUR, 2, 1, 0, 73).result, Ok(([37, 73, 0], 7337)));
    for (profile, expected) in [
        (P0S1Profile { payload_request_bytes: 63, ..FOUR }, P0S1Failure::PayloadBudget),
        (P0S1Profile { initialization_words: 11, ..FOUR }, P0S1Failure::InitializationBudget),
        (P0S1Profile { root_records: 1, ..FOUR }, P0S1Failure::RootBudget),
    ] {
        let result = P0S2Session::run(profile, |session| {
            let task = session.import_task(P0S2TaskInput::i64(&T4))?;
            assert_eq!(session.new_zero(4).err(), Some(P0S2Failure::Store(expected)));
            assert_eq!(session.read_task(&task)?.read(2)?, 37);
            Err::<(), _>(P0S2Failure::Store(expected))
        }).unwrap();
        assert_eq!(result.result, Err(P0S2Failure::Store(expected)));
        closed(result.receipt, 1, 1, if profile.root_records == 1 { 32 } else { 64 });
        assert_eq!(result.receipt.initialized_bytes, 64);
    }
}

#[test]
fn s2_kernel_import_payload_and_initialization_one_short_publish_nothing() {
    for (profile, expected) in [
        (P0S1Profile { payload_request_bytes: 31, ..ONE }, P0S1Failure::PayloadBudget),
        (P0S1Profile { initialization_words: 7, ..ONE }, P0S1Failure::InitializationBudget),
    ] {
        let result = P0S2Session::run(profile, |session| {
            session.import_task(P0S2TaskInput::i64(&T4))?;
            Ok(())
        }).unwrap();
        assert_eq!(result.result, Err(P0S2Failure::Store(expected)));
        closed(result.receipt, 0, 0, 32);
        assert_eq!(result.receipt.initialized_bytes, 0);
    }
}

#[test]
fn s2_kernel_import_allocation_failure_spends_attempt_and_publishes_nothing() {
    for fault in [P0S1AllocationFault::NullBacking { constructor: 0 }, P0S1AllocationFault::AfterAllocation { constructor: 0 }] {
        let result = P0S2Session::run(ONE, |session| {
            session.store.borrow_mut().inject_allocation_fault(fault);
            assert_eq!(session.import_task(P0S2TaskInput::i64(&T4)).err(), Some(P0S2Failure::Store(P0S1Failure::Allocation)));
            assert_eq!(session.import_task(P0S2TaskInput::i64(&T4)).err(), Some(P0S2Failure::Store(P0S1Failure::RootBudget)));
            assert_eq!(session.store.borrow().remaining_payload, 0);
            assert_eq!(session.store.borrow().remaining_initialization, 0);
            Err::<(), _>(P0S1Failure::Allocation.into())
        }).unwrap();
        assert_eq!(result.result, Err(P0S2Failure::Store(P0S1Failure::Allocation)));
        let acquired = if matches!(fault, P0S1AllocationFault::AfterAllocation { .. }) { 1 } else { 0 };
        closed(result.receipt, 0, acquired, 32);
        assert_eq!(result.receipt.initialized_bytes, if acquired == 1 { 64 } else { 0 });
    }
}

#[test]
fn s2_kernel_failed_arena_allocation_preserves_the_completed_import() {
    for fault in [P0S1AllocationFault::NullBacking { constructor: 1 }, P0S1AllocationFault::AfterAllocation { constructor: 1 }] {
        let result = P0S2Session::run(FOUR, |session| {
            let task = session.import_task(P0S2TaskInput::i64(&T4))?;
            session.store.borrow_mut().inject_allocation_fault(fault);
            assert_eq!(session.new_zero(4).err(), Some(P0S2Failure::Store(P0S1Failure::Allocation)));
            assert_eq!(session.read_task(&task)?.read(2)?, 37);
            assert_eq!(session.new_zero(0).err(), Some(P0S2Failure::Store(P0S1Failure::RootBudget)));
            Err::<(), _>(P0S1Failure::Allocation.into())
        }).unwrap();
        assert_eq!(result.result, Err(P0S2Failure::Store(P0S1Failure::Allocation)));
        let arena_acquired = matches!(fault, P0S1AllocationFault::AfterAllocation { .. });
        closed(result.receipt, 1, if arena_acquired { 2 } else { 1 }, 64);
        assert_eq!(result.receipt.initialized_bytes, if arena_acquired { 96 } else { 64 });
        assert_eq!(T4, [11, 23, 37, 41]);
    }
}

#[test]
fn s2_kernel_allocation_witness_detects_a_clone_even_with_same_final_backing() {
    // Independent control population: three metadata slots, two possible 32-byte
    // payloads and eight zero-initialized words. The unused slot is not a pass.
    let profile = P0S1Profile {
        root_records: 3, setup_request_bytes: 328, payload_request_bytes: 64,
        initialization_words: 8, terminal_records: 3,
    };
    let result = P0S2Session::run(profile, |session| {
        let arena = session.new_zero(4)?;
        let arena = session.write(&arena, 2, 29)?;
        let before = session.store.borrow().allocation_trace_for_test();
        let original = P0S2Session::record(&session.store.borrow(), arena.descriptor)?.payload as usize;
        // Intentional kernel defect injection around the update window. This
        // detects a real extra allocation and copy; it is not complete helper,
        // Interpreter or stack-copy instrumentation.
        let mut clone = session.new_zero(4)?;
        for index in 0..4 {
            let scalar = session.read_owner(&arena)?.read(index)?;
            clone = session.write(&clone, index, scalar)?;
        }
        assert_eq!(session.read_owner(&clone)?.read(2)?, 29);
        session.release(&clone)?;
        let next = session.write(&arena, 1, 73)?;
        assert_eq!(P0S2Session::record(&session.store.borrow(), next.descriptor)?.payload as usize, original);
        assert_eq!(session.read_owner(&next)?.read(1)?, 73);
        let after = session.store.borrow().allocation_trace_for_test();
        assert_ne!(before, after); // address/result equality cannot hide this clone
        assert_eq!(after.backing_boundary_calls - before.backing_boundary_calls, 1);
        assert_eq!(after.backing_requested_bytes - before.backing_requested_bytes, 32);
        session.release(&next)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 2, 2, 96);
}

#[test]
fn s2_kernel_late_read_failure_cleans_successor_once() {
    let result = P0S2Session::run(FOUR, |session| {
        let task = session.import_task(P0S2TaskInput::i64(&T4))?;
        assert_eq!(session.read_task(&task)?.read(2)?, 37);
        let old = session.new_zero(4)?;
        let next = session.write(&old, 1, 73)?;
        assert_eq!(session.read_owner(&next)?.read(1)?, 73);
        assert_eq!(session.release(&old), Err(P0S2Failure::StaleOwner));
        session.read_owner(&next)?.read(4)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Err(P0S2Failure::Index));
    closed(result.receipt, 2, 2, 64);
}

#[test]
fn s2_kernel_generation_capacity_refuses_before_commit() {
    let result = P0S2Session::run(ONE, |session| {
        let mut old = session.new_zero(4)?;
        // Bounded corruption hook: reaches the actual checked increment without
        // performing four billion writes or pretending this is a valid source.
        old.descriptor.generation = u32::MAX;
        {
            let store = session.store.borrow_mut();
            unsafe { (*store.roots.as_ptr().add(old.descriptor.handle.0 as usize)).s2_generation = u32::MAX };
        }
        assert_eq!(session.write(&old, 1, 73).err(), Some(P0S2Failure::Store(P0S1Failure::RequestOverflow)));
        assert_eq!(session.read_owner(&old)?.read(1)?, 0);
        session.release(&old)?;
        Ok(())
    }).unwrap();
    assert_eq!(result.result, Ok(()));
    closed(result.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_normal_return_cannot_hide_an_owner_or_loan() {
    let owner = P0S2Session::run(ONE, |session| { let _owner = session.new_zero(4)?; Ok(11) }).unwrap();
    assert_eq!(owner.result, Err(P0S2Failure::UndischargedOwner));
    closed(owner.receipt, 1, 1, 32);
    let loan = P0S2Session::run(ONE, |session| {
        let task = session.import_task(P0S2TaskInput::i64(&T4))?;
        std::mem::forget(session.read_task(&task)?);
        Ok(37)
    }).unwrap();
    assert_eq!(loan.result, Err(P0S2Failure::UnendedLoan));
    closed(loan.receipt, 1, 1, 32);
}

#[test]
fn s2_kernel_terminal_discharge_needs_no_remaining_payload_or_initialization() {
    let result = P0S2Session::run(FOUR, |session| {
        let _task = session.import_task(P0S2TaskInput::i64(&T4))?;
        let arena = session.new_zero(4)?;
        assert_eq!(session.store.borrow().remaining_payload, 0);
        assert_eq!(session.store.borrow().remaining_initialization, 0);
        let next = session.write(&arena, 1, 73)?;
        session.release(&next)?;
        Ok(73)
    }).unwrap();
    assert_eq!(result.result, Ok(73));
    closed(result.receipt, 2, 2, 64);
}

// R2 store preparation controls. Independent target/cfg(test) literals:
// 96 metadata + 224 S1 inline/account + 8 prepared-owner cursor = 328 setup;
// three 4-word backings = 96 payload; two zero+copy imports and one zero arena
// = 20 initialization words. No meter replay selects these operands.
const PREPARED_THREE: P0S1Profile = P0S1Profile {
    root_records: 3, setup_request_bytes: 328, payload_request_bytes: 96,
    initialization_words: 20, terminal_records: 3,
};
const THREE_SPECS: [P0S2BackingSpec; 3] = [
    P0S2BackingSpec::task(4), P0S2BackingSpec::task(4), P0S2BackingSpec::arena(4),
];

#[test]
fn s2_prepared_complete_raw_acquisition_precedes_any_root_and_constructor() {
    let p = P0S2PreparedBacking::prepare(PREPARED_THREE, &THREE_SPECS).unwrap();
    assert_eq!(std::mem::size_of::<P0S2PreparedBacking>(),144);
    let store = p.store.as_ref().unwrap();
    assert_eq!((store.created,store.published,store.live),(0,0,0));
    assert_eq!(store.initialized_bytes,0); assert_eq!(store.backing_allocations,3);
    assert_eq!(store.allocation_trace_for_test().backing_requested_bytes,96);
    let before = store.allocation_trace_for_test();
    let completed = p.enter(|session| {
        let task = session.import(P0S2TaskInput::i64(&T4))?;
        let q = [2,1,0,73];
        let _query = session.import(P0S2TaskInput::i64(&q))?;
        let owner = session.new_zero(4)?;
        assert_eq!(session.read_task(&task,2)?,37);
        let next = session.write(&owner,1,73)?;
        assert_eq!(session.read_owner(&next,1)?,73);
        assert_eq!(session.read_owner(&next,0)?,0);
        assert_eq!(session.backing.store.as_ref().unwrap().allocation_trace_for_test(),before);
        session.release(&next)?; Ok(())
    });
    assert_eq!(completed.result,Ok(())); closed(completed.receipt,3,3,96);
    assert_eq!(completed.receipt.initialized_bytes,160);
}

#[test]
fn s2_prepared_every_backing_fault_has_no_root_and_releases_raw_prefix() {
    let caller = T4; let sentinel = 7337;
    for ordinal in [0,1,2] {
        for fault in [P0S1AllocationFault::NullBacking { constructor:ordinal },
                      P0S1AllocationFault::AfterAllocation { constructor:ordinal }] {
            let (error,receipt) = P0S2PreparedBacking::prepare_fault_for_test(PREPARED_THREE,&THREE_SPECS,fault).err().unwrap();
            assert_eq!(error,P0S2Failure::Store(P0S1Failure::Allocation));
            let receipt = receipt.unwrap();
            let backings = ordinal + u32::from(matches!(fault,P0S1AllocationFault::AfterAllocation { .. }));
            closed(receipt,0,backings,96); assert_eq!(receipt.initialized_bytes,0);
            assert_eq!(caller,[11,23,37,41]); assert_eq!(sentinel,7337);
        }
    }
}

#[test]
fn s2_prepared_full_fit_and_one_short_refuse_before_metadata() {
    for (profile,expected) in [
        (P0S1Profile { root_records:2,..PREPARED_THREE },P0S1Failure::RootBudget),
        (P0S1Profile { setup_request_bytes:327,..PREPARED_THREE },P0S1Failure::SetupBudget),
        (P0S1Profile { payload_request_bytes:95,..PREPARED_THREE },P0S1Failure::PayloadBudget),
        (P0S1Profile { initialization_words:19,..PREPARED_THREE },P0S1Failure::InitializationBudget),
        (P0S1Profile { terminal_records:2,..PREPARED_THREE },P0S1Failure::TerminalBudget),
    ] {
        let (error,receipt)=P0S2PreparedBacking::prepare(profile,&THREE_SPECS).err().unwrap();
        assert_eq!(error,P0S2Failure::Store(expected)); assert_eq!(receipt,None);
    }
    let p=P0S2PreparedBacking::prepare(PREPARED_THREE,&THREE_SPECS).unwrap();
    closed(p.finish(),0,3,96);
}

#[test]
fn s2_prepared_missing_mode_length_and_extra_constructor_cannot_allocate() {
    let p=P0S2PreparedBacking::prepare(PREPARED_THREE,&THREE_SPECS).unwrap();
    let before=p.store.as_ref().unwrap().allocation_trace_for_test();
    let completed=p.enter(|session| {
        assert_eq!(session.new_zero(4).err(),Some(P0S2Failure::PreparedShape));
        assert_eq!(session.import(P0S2TaskInput::i64(&[])).err(),Some(P0S2Failure::PreparedShape));
        assert_eq!((session.backing.next,session.backing.store.as_ref().unwrap().published),(0,0));
        session.import(P0S2TaskInput::i64(&T4))?;
        session.import(P0S2TaskInput::i64(&T4))?;
        assert_eq!(session.new_zero(3).err(),Some(P0S2Failure::PreparedShape));
        let owner=session.new_zero(4)?;
        assert_eq!(session.new_zero(4).err(),Some(P0S2Failure::PreparedPopulation));
        assert_eq!(session.backing.store.as_ref().unwrap().allocation_trace_for_test(),before);
        session.release(&owner)?; Ok(())
    });
    assert_eq!(completed.result,Ok(())); closed(completed.receipt,3,3,96);
}

#[test]
fn s2_prepared_checked_overflow_and_metadata_faults_do_not_publish() {
    for (spec,expected) in [(P0S2BackingSpec::arena(-1),P0S1Failure::InvalidLength),
                            (P0S2BackingSpec::arena(i64::MAX),P0S1Failure::RequestOverflow)] {
        let (error,receipt)=P0S2PreparedBacking::prepare(PREPARED_THREE,&[spec]).err().unwrap();
        assert_eq!(error,P0S2Failure::Store(expected)); assert_eq!(receipt,None);
    }
    for fault in [P0S1AllocationFault::NullMetadata,P0S1AllocationFault::AfterMetadataAllocation] {
        let (error,receipt)=P0S2PreparedBacking::prepare_fault_for_test(PREPARED_THREE,&THREE_SPECS,fault).err().unwrap();
        assert_eq!(error,P0S2Failure::Store(P0S1Failure::Allocation)); assert_eq!(receipt,None);
    }
}

#[test]
fn s2_prepared_unused_and_late_failure_cleanup_do_not_need_ordinary_reserves() {
    let p=P0S2PreparedBacking::prepare(PREPARED_THREE,&THREE_SPECS).unwrap();
    let completed=p.enter(|session| {
        let task=session.import(P0S2TaskInput::i64(&T4))?;
        session.read_task(&task,4)?; Ok(())
    });
    assert_eq!(completed.result,Err(P0S2Failure::Index)); closed(completed.receipt,1,3,96);
    let p=P0S2PreparedBacking::prepare(PREPARED_THREE,&THREE_SPECS).unwrap();
    let completed=p.enter(|session| {
        session.import(P0S2TaskInput::i64(&T4))?;
        session.import(P0S2TaskInput::i64(&T4))?;
        let old=session.new_zero(4)?; let next=session.write(&old,1,73)?;
        let store=session.backing.store.as_ref().unwrap();
        assert_eq!((store.remaining_payload,store.remaining_initialization),(0,0));
        session.read_owner(&next,4)?; Ok(())
    });
    assert_eq!(completed.result,Err(P0S2Failure::Index)); closed(completed.receipt,3,3,96);
    // Only independence from these two store reserves is tested. Whole-profile
    // protected cleanup work, stack and provider allowances are still HELD.
}

#[test]
fn s2_prepared_tokens_cannot_cross_simultaneously_live_prepared_owners() {
    // Both owners acquire all raw backing before either body begins.
    let first=P0S2PreparedBacking::prepare(ONE,&[P0S2BackingSpec::arena(4)]).unwrap();
    let second=P0S2PreparedBacking::prepare(ONE,&[P0S2BackingSpec::arena(4)]).unwrap();
    let outer=first.enter(|one| {
        let a=one.new_zero(4)?;
        let inner=second.enter(|two| {
            let b=two.new_zero(4)?;
            assert_eq!(a.descriptor.handle,b.descriptor.handle);
            assert_ne!(a.descriptor.arena,b.descriptor.arena);
            // Deliberate internal brand forge, not a safe cross-invocation call.
            let forged=P0S2Owner { descriptor:a.descriptor,brand:PhantomData };
            assert_eq!(two.read_owner(&forged,0),Err(P0S2Failure::ForeignRoot));
            assert_eq!(two.write(&forged,0,73).err(),Some(P0S2Failure::ForeignRoot));
            assert_eq!(two.release(&forged),Err(P0S2Failure::ForeignRoot));
            assert_eq!(two.read_owner(&b,0)?,0); two.release(&b)?; Ok(())
        });
        assert_eq!(inner.result,Ok(())); closed(inner.receipt,1,1,32);
        assert_eq!(one.read_owner(&a,0)?,0); one.release(&a)?; Ok(())
    });
    assert_eq!(outer.result,Ok(())); closed(outer.receipt,1,1,32);
}
