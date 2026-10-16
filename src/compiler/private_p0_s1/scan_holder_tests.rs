//! A0225: a bounded holder component prototype, not an installed SCAN route.
//! All controls are NOT RUN by the outside author; native remains held.
//!
//! The component owns only three fixed-length vectors. The plan charges their
//! inline headers and requested Option<RuntimeValue> storage before allocation.
//! Observed Vec capacity can exceed the request; that excess is recorded, never
//! made addressable by the holder API, and never called zero-byte storage. This
//! component account is not allocator usable size or a whole U-I/peak account.
//! Plan descriptors, acquisition scratch and the fixed observer are separate
//! preparation/harness metadata; source-bound coverage of them remains open.
#![cfg(all(test, target_pointer_width = "64"))]

use crate::lir::interpreter::RuntimeValue;
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HolderKind {
    Value,
    Call,
    Return,
}

impl HolderKind {
    fn ordinal_index(self) -> usize {
        match self {
            Self::Value => 0,
            Self::Call => 1,
            Self::Return => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlanError {
    Overflow,
    ExtentExceedsLayout(HolderKind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HolderPlan {
    extents: [usize; 3],
    requested_bytes: usize,
}

impl HolderPlan {
    fn new(value_extent: usize, call_extent: usize, return_extent: usize) -> Result<Self, PlanError> {
        let extents = [value_extent, call_extent, return_extent];
        let mut requested_bytes = size_of::<Vec<Option<RuntimeValue>>>()
            .checked_mul(3)
            .ok_or(PlanError::Overflow)?;
        for kind in [HolderKind::Value, HolderKind::Call, HolderKind::Return] {
            let storage_bytes = extents[kind.ordinal_index()]
                .checked_mul(size_of::<Option<RuntimeValue>>())
                .ok_or(PlanError::Overflow)?;
            // Vec cannot request a single backing larger than isize::MAX.
            // Refuse that extent during planning, before try_reserve_exact.
            if storage_bytes > isize::MAX as usize {
                return Err(PlanError::ExtentExceedsLayout(kind));
            }
            requested_bytes = requested_bytes
                .checked_add(storage_bytes)
                .ok_or(PlanError::Overflow)?;
        }
        Ok(Self { extents, requested_bytes })
    }

    fn extent(self, kind: HolderKind) -> usize {
        self.extents[kind.ordinal_index()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FaultStage {
    Before,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AcquisitionFault {
    // Ordinals count actual nonempty requests, rather than zero extents.
    ordinal: usize,
    stage: FaultStage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AcquisitionError {
    Allowance { requested: usize, allowance: usize },
    Injected(AcquisitionFault),
    Reserve { kind: HolderKind, ordinal: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct StorageIdentity {
    pointer: usize,
    extent: usize,
    observed_capacity: usize,
}

fn storage_identity(slots: &[Option<RuntimeValue>], capacity: usize) -> StorageIdentity {
    StorageIdentity {
        pointer: slots.as_ptr() as usize,
        extent: slots.len(),
        observed_capacity: capacity,
    }
}

// Fixed observers allocate nothing. These records describe actual requested
// vectors and release events, not allocator-usable sizes or runtime receipts.
#[derive(Debug, Default, PartialEq, Eq)]
struct AcquisitionTrace {
    attempts: [u8; 3],
    acquired: [u8; 3],
    released: [u8; 3],
    transferred: [u8; 3],
    ordinals: [usize; 3],
    requested_extents: [usize; 3],
    storage: [Option<StorageIdentity>; 3],
}

fn secure_empty_extent(
    slots: &mut Vec<Option<RuntimeValue>>,
    kind: HolderKind,
    extent: usize,
    next_ordinal: &mut usize,
    fault: Option<AcquisitionFault>,
    trace: &mut AcquisitionTrace,
) -> Result<(), AcquisitionError> {
    if extent == 0 {
        return Ok(());
    }
    // There are exactly three requests, so the ordinal is bounded by three.
    *next_ordinal += 1;
    let ordinal = *next_ordinal;
    let index = kind.ordinal_index();
    trace.attempts[index] += 1;
    trace.ordinals[index] = ordinal;
    trace.requested_extents[index] = extent;
    let before = AcquisitionFault { ordinal, stage: FaultStage::Before };
    if fault == Some(before) {
        return Err(AcquisitionError::Injected(before));
    }
    slots.try_reserve_exact(extent)
        .map_err(|_| AcquisitionError::Reserve { kind, ordinal })?;
    // This initializes the complete planned extent with empty cells. Reserve
    // has already secured >= extent; resize_with does not request more storage.
    slots.resize_with(extent, || None);
    trace.acquired[index] += 1;
    trace.storage[index] = Some(storage_identity(slots.as_slice(), slots.capacity()));
    let after = AcquisitionFault { ordinal, stage: FaultStage::After };
    if fault == Some(after) {
        return Err(AcquisitionError::Injected(after));
    }
    Ok(())
}

fn release_uncommitted(
    slots: &mut Vec<Option<RuntimeValue>>,
    kind: HolderKind,
    trace: &mut AcquisitionTrace,
) {
    // No source value can be owned here: acquisition accepts no source values
    // and initializes every cell to None. Drop the actual partial backing before
    // recording its release. mem::take supplies an allocation-free empty Vec.
    drop(std::mem::take(slots));
    let index = kind.ordinal_index();
    if trace.acquired[index] != 0 {
        trace.released[index] += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotError {
    Bounds { kind: HolderKind, index: usize, extent: usize },
    Occupied { kind: HolderKind, index: usize },
    Empty { kind: HolderKind, index: usize },
}

#[derive(Debug, PartialEq, Eq)]
struct PutRefusal {
    error: SlotError,
    // Ownership stays with the caller on every refusal.
    value: RuntimeValue,
}

#[derive(Debug)]
struct SecuredHolders {
    values: Vec<Option<RuntimeValue>>,
    calls: Vec<Option<RuntimeValue>>,
    returns: Vec<Option<RuntimeValue>>,
}

impl SecuredHolders {
    fn acquire(
        plan: HolderPlan,
        allowance: usize,
        fault: Option<AcquisitionFault>,
        trace: &mut AcquisitionTrace,
    ) -> Result<Self, AcquisitionError> {
        // The budget gate precedes every reserve, initialization and acquisition
        // attempt. Both overflowing arithmetic and per-Vec layout were checked
        // when constructing the explicit plan; there is no source-value input.
        if allowance < plan.requested_bytes {
            return Err(AcquisitionError::Allowance {
                requested: plan.requested_bytes,
                allowance,
            });
        }
        let mut values = Vec::new();
        let mut calls = Vec::new();
        let mut returns = Vec::new();
        let mut ordinal = 0;
        let acquisition = (|| {
            secure_empty_extent(&mut values, HolderKind::Value, plan.extent(HolderKind::Value),
                &mut ordinal, fault, trace)?;
            secure_empty_extent(&mut calls, HolderKind::Call, plan.extent(HolderKind::Call),
                &mut ordinal, fault, trace)?;
            secure_empty_extent(&mut returns, HolderKind::Return, plan.extent(HolderKind::Return),
                &mut ordinal, fault, trace)?;
            Ok(())
        })();
        if let Err(error) = acquisition {
            release_uncommitted(&mut values, HolderKind::Value, trace);
            release_uncommitted(&mut calls, HolderKind::Call, trace);
            release_uncommitted(&mut returns, HolderKind::Return, trace);
            return Err(error);
        }
        trace.transferred = trace.acquired;
        Ok(Self { values, calls, returns })
    }

    fn slots(&self, kind: HolderKind) -> &[Option<RuntimeValue>] {
        match kind {
            HolderKind::Value => self.values.as_slice(),
            HolderKind::Call => self.calls.as_slice(),
            HolderKind::Return => self.returns.as_slice(),
        }
    }

    fn slots_mut(&mut self, kind: HolderKind) -> &mut [Option<RuntimeValue>] {
        // Expose only the initialized length, including when the allocator
        // supplied capacity above the exact request. No growing Vec API escapes.
        match kind {
            HolderKind::Value => self.values.as_mut_slice(),
            HolderKind::Call => self.calls.as_mut_slice(),
            HolderKind::Return => self.returns.as_mut_slice(),
        }
    }

    fn identities(&self) -> [StorageIdentity; 3] {
        [
            storage_identity(self.values.as_slice(), self.values.capacity()),
            storage_identity(self.calls.as_slice(), self.calls.capacity()),
            storage_identity(self.returns.as_slice(), self.returns.capacity()),
        ]
    }

    fn put(&mut self, kind: HolderKind, index: usize, value: RuntimeValue) -> Result<(), PutRefusal> {
        let extent = self.slots(kind).len();
        let Some(slot) = self.slots_mut(kind).get_mut(index) else {
            return Err(PutRefusal { error: SlotError::Bounds { kind, index, extent }, value });
        };
        if slot.is_some() {
            return Err(PutRefusal { error: SlotError::Occupied { kind, index }, value });
        }
        *slot = Some(value);
        Ok(())
    }

    fn take(&mut self, kind: HolderKind, index: usize) -> Result<RuntimeValue, SlotError> {
        let extent = self.slots(kind).len();
        let slot = self.slots_mut(kind).get_mut(index)
            .ok_or(SlotError::Bounds { kind, index, extent })?;
        slot.take().ok_or(SlotError::Empty { kind, index })
    }

    fn transfer(
        &mut self,
        source_kind: HolderKind,
        source_index: usize,
        target_kind: HolderKind,
        target_index: usize,
    ) -> Result<(), SlotError> {
        if source_kind == target_kind {
            return transfer_within(self.slots_mut(source_kind), source_kind, source_index, target_index);
        }
        let (source, target) = match (source_kind, target_kind) {
            (HolderKind::Value, HolderKind::Call) => (&mut self.values, &mut self.calls),
            (HolderKind::Value, HolderKind::Return) => (&mut self.values, &mut self.returns),
            (HolderKind::Call, HolderKind::Value) => (&mut self.calls, &mut self.values),
            (HolderKind::Call, HolderKind::Return) => (&mut self.calls, &mut self.returns),
            (HolderKind::Return, HolderKind::Value) => (&mut self.returns, &mut self.values),
            (HolderKind::Return, HolderKind::Call) => (&mut self.returns, &mut self.calls),
            // The equality branch above handles these without moving a value.
            _ => return transfer_within(self.slots_mut(source_kind), source_kind, source_index, target_index),
        };
        let source_extent = source.len();
        let target_extent = target.len();
        let source = source.get_mut(source_index).ok_or(SlotError::Bounds {
            kind: source_kind, index: source_index, extent: source_extent,
        })?;
        let target = target.get_mut(target_index).ok_or(SlotError::Bounds {
            kind: target_kind, index: target_index, extent: target_extent,
        })?;
        move_checked_slots(source, source_kind, source_index, target, target_kind, target_index)
    }
}

fn move_checked_slots(
    source: &mut Option<RuntimeValue>,
    source_kind: HolderKind,
    source_index: usize,
    target: &mut Option<RuntimeValue>,
    target_kind: HolderKind,
    target_index: usize,
) -> Result<(), SlotError> {
    if source.is_none() {
        return Err(SlotError::Empty { kind: source_kind, index: source_index });
    }
    if target.is_some() {
        return Err(SlotError::Occupied { kind: target_kind, index: target_index });
    }
    *target = source.take();
    Ok(())
}

fn transfer_within(
    slots: &mut [Option<RuntimeValue>],
    kind: HolderKind,
    source_index: usize,
    target_index: usize,
) -> Result<(), SlotError> {
    let extent = slots.len();
    let source = slots.get(source_index)
        .ok_or(SlotError::Bounds { kind, index: source_index, extent })?;
    let target = slots.get(target_index)
        .ok_or(SlotError::Bounds { kind, index: target_index, extent })?;
    if source.is_none() {
        return Err(SlotError::Empty { kind, index: source_index });
    }
    if target.is_some() {
        return Err(SlotError::Occupied { kind, index: target_index });
    }
    // Both indices are checked and distinct (an occupied source cannot also be
    // an empty target). The checked split and checked cells borrow them apart.
    let high_index = source_index.max(target_index);
    let low_index = source_index.min(target_index);
    let (low, high) = slots.split_at_mut_checked(high_index)
        .ok_or(SlotError::Bounds { kind, index: high_index, extent })?;
    let low = low.get_mut(low_index)
        .ok_or(SlotError::Bounds { kind, index: low_index, extent })?;
    let high = high.get_mut(0)
        .ok_or(SlotError::Bounds { kind, index: high_index, extent })?;
    if source_index < target_index {
        move_checked_slots(low, kind, source_index, high, kind, target_index)
    } else {
        move_checked_slots(high, kind, source_index, low, kind, target_index)
    }
}

#[test]
fn scan_holder_component_layout_and_independent_exact_one_short() {
    // Independent x86_64 layout pins and fixture counts, not returned reserve
    // sizes/capacities: V=6, C=6, R=5; 3*24 + (6+6+5)*16 = 344.
    assert_eq!((size_of::<RuntimeValue>(), std::mem::align_of::<RuntimeValue>()), (16, 8));
    assert_eq!((size_of::<Option<RuntimeValue>>(), std::mem::align_of::<Option<RuntimeValue>>()), (16, 8));
    assert_eq!((size_of::<Vec<Option<RuntimeValue>>>(), std::mem::align_of::<Vec<Option<RuntimeValue>>>()), (24, 8));
    assert_eq!(size_of::<SecuredHolders>(), 72);
    let plan = HolderPlan::new(6, 6, 5).unwrap();
    assert_eq!(plan.requested_bytes, 344);
    let mut accepted_trace = AcquisitionTrace::default();
    let mut holders = SecuredHolders::acquire(plan, 344, None, &mut accepted_trace).unwrap();
    assert_eq!(accepted_trace.attempts, [1, 1, 1]);
    assert_eq!(accepted_trace.acquired, [1, 1, 1]);
    assert_eq!(accepted_trace.transferred, [1, 1, 1]);
    assert_eq!(accepted_trace.released, [0, 0, 0]);
    assert_eq!(accepted_trace.ordinals, [1, 2, 3]);
    assert_eq!(accepted_trace.requested_extents, [6, 6, 5]);
    let identities = holders.identities();
    for (index, extent) in [6, 6, 5].into_iter().enumerate() {
        assert_eq!(identities[index].extent, extent);
        assert!(identities[index].observed_capacity >= extent);
        assert_eq!(accepted_trace.storage[index], Some(identities[index]));
    }
    for kind in [HolderKind::Value, HolderKind::Call, HolderKind::Return] {
        assert!(holders.slots(kind).iter().all(Option::is_none));
        let index = plan.extent(kind);
        let refusal = holders.put(kind, index, RuntimeValue::I64(91)).unwrap_err();
        assert_eq!(refusal.error, SlotError::Bounds { kind, index, extent: index });
        assert_eq!(refusal.value, RuntimeValue::I64(91));
    }
    assert_eq!(holders.identities(), identities);
    // The positive acquisition exists before testing the independent 343
    // negative. Refusal must be the allowance gate, with zero attempts.
    let mut refused_trace = AcquisitionTrace::default();
    assert_eq!(SecuredHolders::acquire(plan, 343, None, &mut refused_trace).unwrap_err(),
        AcquisitionError::Allowance { requested: 344, allowance: 343 });
    assert_eq!(refused_trace, AcquisitionTrace::default());
}

#[test]
fn scan_holder_component_failure_prefix_ordinals_preserve_predecessor_and_input() {
    let predecessor = vec![Some(RuntimeValue::I64(41)), Some(RuntimeValue::Unit)];
    let predecessor_contents = predecessor.clone();
    let predecessor_identity = storage_identity(predecessor.as_slice(), predecessor.capacity());
    let input = [11_i64, 13, 17, 19];
    let input_identity = input.as_ptr() as usize;
    // Independent request-prefix operands; acquired backing is released once
    // even when the injected cut follows its complete None initialization.
    let controls = [
        (1, FaultStage::Before, [1, 0, 0], [0, 0, 0]),
        (1, FaultStage::After,  [1, 0, 0], [1, 0, 0]),
        (2, FaultStage::Before, [1, 1, 0], [1, 0, 0]),
        (2, FaultStage::After,  [1, 1, 0], [1, 1, 0]),
        (3, FaultStage::Before, [1, 1, 1], [1, 1, 0]),
        (3, FaultStage::After,  [1, 1, 1], [1, 1, 1]),
    ];
    for (ordinal, stage, attempts, acquired) in controls {
        let mut trace = AcquisitionTrace::default();
        let fault = AcquisitionFault { ordinal, stage };
        assert_eq!(SecuredHolders::acquire(HolderPlan::new(6, 6, 5).unwrap(), 344,
            Some(fault), &mut trace).unwrap_err(), AcquisitionError::Injected(fault));
        assert_eq!(trace.attempts, attempts);
        assert_eq!(trace.acquired, acquired);
        assert_eq!(trace.released, acquired);
        assert_eq!(trace.transferred, [0, 0, 0]);
        for (index, extent) in [6, 6, 5].into_iter().enumerate() {
            if acquired[index] != 0 {
                let observed = trace.storage[index].unwrap();
                assert_eq!(observed.extent, extent);
                assert!(observed.observed_capacity >= extent);
            } else {
                assert_eq!(trace.storage[index], None);
            }
        }
        assert_eq!(predecessor, predecessor_contents);
        assert_eq!(storage_identity(predecessor.as_slice(), predecessor.capacity()), predecessor_identity);
        assert_eq!(input, [11, 13, 17, 19]);
        assert_eq!(input.as_ptr() as usize, input_identity);
    }
}

#[test]
fn scan_holder_component_no_growth_repeated_writes_transfers_and_wide_calls_returns() {
    // V=6, C=17, R=5 are independent stress extents, not a SCAN descriptor:
    // 3*24 + (6+17+5)*16 = 520. Both call and return exceed four cells.
    let plan = HolderPlan::new(6, 17, 5).unwrap();
    assert_eq!(plan.requested_bytes, 520);
    let mut trace = AcquisitionTrace::default();
    let mut holders = SecuredHolders::acquire(plan, 520, None, &mut trace).unwrap();
    let backing = holders.identities();
    for cycle in 0..32 {
        for index in 0..17 {
            holders.put(HolderKind::Call, index, RuntimeValue::I64(cycle * 100 + index as i64)).unwrap();
        }
        for index in 0..5 {
            holders.transfer(HolderKind::Call, index, HolderKind::Return, index).unwrap();
            holders.transfer(HolderKind::Return, index, HolderKind::Value, index).unwrap();
            holders.transfer(HolderKind::Value, index, HolderKind::Call, index).unwrap();
        }
        // All six cross-holder directions, and transfers within a fixed extent.
        holders.transfer(HolderKind::Call, 0, HolderKind::Value, 0).unwrap();
        holders.transfer(HolderKind::Value, 0, HolderKind::Return, 0).unwrap();
        holders.transfer(HolderKind::Return, 0, HolderKind::Call, 0).unwrap();
        holders.transfer(HolderKind::Call, 1, HolderKind::Value, 1).unwrap();
        holders.transfer(HolderKind::Value, 1, HolderKind::Value, 5).unwrap();
        holders.transfer(HolderKind::Value, 5, HolderKind::Value, 1).unwrap();
        holders.transfer(HolderKind::Value, 1, HolderKind::Call, 1).unwrap();
        assert_eq!(holders.identities(), backing);
        for index in 0..17 {
            assert_eq!(holders.take(HolderKind::Call, index).unwrap(),
                RuntimeValue::I64(cycle * 100 + index as i64));
        }
        for kind in [HolderKind::Value, HolderKind::Call, HolderKind::Return] {
            assert!(holders.slots(kind).iter().all(Option::is_none));
        }
        assert_eq!(holders.identities(), backing);
        assert_eq!(trace.attempts, [1, 1, 1]);
        assert_eq!(trace.acquired, [1, 1, 1]);
    }
}

#[test]
fn scan_holder_component_guarded_refusals_preserve_values_and_storage() {
    let mut trace = AcquisitionTrace::default();
    let mut holders = SecuredHolders::acquire(HolderPlan::new(6, 6, 5).unwrap(), 344,
        None, &mut trace).unwrap();
    holders.put(HolderKind::Value, 2, RuntimeValue::I64(23)).unwrap();
    holders.put(HolderKind::Call, 4, RuntimeValue::Unit).unwrap();
    let backing = holders.identities();
    let values = holders.slots(HolderKind::Value).to_vec();
    let calls = holders.slots(HolderKind::Call).to_vec();
    let returns = holders.slots(HolderKind::Return).to_vec();
    let refused = holders.put(HolderKind::Value, 2, RuntimeValue::I64(99)).unwrap_err();
    assert_eq!(refused, PutRefusal {
        error: SlotError::Occupied { kind: HolderKind::Value, index: 2 },
        value: RuntimeValue::I64(99),
    });
    let refused = holders.put(HolderKind::Return, usize::MAX, refused.value).unwrap_err();
    assert_eq!(refused.error, SlotError::Bounds { kind: HolderKind::Return, index: usize::MAX, extent: 5 });
    assert_eq!(refused.value, RuntimeValue::I64(99));
    assert_eq!(holders.take(HolderKind::Value, 6).unwrap_err(),
        SlotError::Bounds { kind: HolderKind::Value, index: 6, extent: 6 });
    assert_eq!(holders.take(HolderKind::Value, 0).unwrap_err(),
        SlotError::Empty { kind: HolderKind::Value, index: 0 });
    assert_eq!(holders.transfer(HolderKind::Value, 2, HolderKind::Call, 4).unwrap_err(),
        SlotError::Occupied { kind: HolderKind::Call, index: 4 });
    assert_eq!(holders.transfer(HolderKind::Value, 6, HolderKind::Call, 0).unwrap_err(),
        SlotError::Bounds { kind: HolderKind::Value, index: 6, extent: 6 });
    assert_eq!(holders.transfer(HolderKind::Value, 2, HolderKind::Return, 5).unwrap_err(),
        SlotError::Bounds { kind: HolderKind::Return, index: 5, extent: 5 });
    assert_eq!(holders.transfer(HolderKind::Return, 0, HolderKind::Call, 0).unwrap_err(),
        SlotError::Empty { kind: HolderKind::Return, index: 0 });
    assert_eq!(holders.transfer(HolderKind::Value, 2, HolderKind::Value, 2).unwrap_err(),
        SlotError::Occupied { kind: HolderKind::Value, index: 2 });
    assert_eq!(holders.transfer(HolderKind::Value, 2, HolderKind::Value, 6).unwrap_err(),
        SlotError::Bounds { kind: HolderKind::Value, index: 6, extent: 6 });
    assert_eq!(holders.slots(HolderKind::Value), values.as_slice());
    assert_eq!(holders.slots(HolderKind::Call), calls.as_slice());
    assert_eq!(holders.slots(HolderKind::Return), returns.as_slice());
    assert_eq!(holders.identities(), backing);
    holders.put(HolderKind::Return, 4, refused.value).unwrap();
    assert_eq!(holders.take(HolderKind::Return, 4).unwrap(), RuntimeValue::I64(99));
    assert_eq!(holders.take(HolderKind::Value, 2).unwrap(), RuntimeValue::I64(23));
    assert_eq!(holders.take(HolderKind::Call, 4).unwrap(), RuntimeValue::Unit);
    assert_eq!(holders.identities(), backing);
}

#[test]
fn scan_holder_component_plan_overflow_before_acquisition() {
    assert_eq!(HolderPlan::new(usize::MAX, 0, 0), Err(PlanError::Overflow));
    // Each backing is individually within isize::MAX; their sum plus headers
    // overflows usize. Both multiplication and sum paths refuse during planning.
    let large = isize::MAX as usize / 16;
    assert_eq!(HolderPlan::new(large, large, large), Err(PlanError::Overflow));
    assert_eq!(HolderPlan::new(large + 1, 0, 0),
        Err(PlanError::ExtentExceedsLayout(HolderKind::Value)));
    assert_eq!(HolderPlan::new(0, large + 1, 0),
        Err(PlanError::ExtentExceedsLayout(HolderKind::Call)));
    assert_eq!(HolderPlan::new(0, 0, large + 1),
        Err(PlanError::ExtentExceedsLayout(HolderKind::Return)));
}

#[test]
fn scan_holder_component_zero_extents_are_header_only_and_make_no_attempt() {
    let plan = HolderPlan::new(0, 0, 0).unwrap();
    assert_eq!(plan.requested_bytes, 72);
    let mut trace = AcquisitionTrace::default();
    let mut holders = SecuredHolders::acquire(plan, 72,
        Some(AcquisitionFault { ordinal: 1, stage: FaultStage::Before }), &mut trace).unwrap();
    assert_eq!(trace, AcquisitionTrace::default());
    let backing = holders.identities();
    for (kind, identity) in [HolderKind::Value, HolderKind::Call, HolderKind::Return]
        .into_iter().zip(backing)
    {
        assert_eq!(identity.extent, 0);
        assert_eq!(identity.observed_capacity, 0);
        let refusal = holders.put(kind, 0, RuntimeValue::Unit).unwrap_err();
        assert_eq!(refusal.error, SlotError::Bounds { kind, index: 0, extent: 0 });
        assert_eq!(refusal.value, RuntimeValue::Unit);
        assert_eq!(holders.take(kind, 0), Err(SlotError::Bounds { kind, index: 0, extent: 0 }));
    }
    assert_eq!(holders.identities(), backing);
    let mut refused_trace = AcquisitionTrace::default();
    assert_eq!(SecuredHolders::acquire(plan, 71, None, &mut refused_trace).unwrap_err(),
        AcquisitionError::Allowance { requested: 72, allowance: 71 });
    assert_eq!(refused_trace, AcquisitionTrace::default());
    // Empty value and return extents do not consume allocation ordinals.
    let mut partial_trace = AcquisitionTrace::default();
    assert_eq!(SecuredHolders::acquire(HolderPlan::new(0, 6, 0).unwrap(), 168,
        Some(AcquisitionFault { ordinal: 1, stage: FaultStage::After }), &mut partial_trace).unwrap_err(),
        AcquisitionError::Injected(AcquisitionFault { ordinal: 1, stage: FaultStage::After }));
    assert_eq!(partial_trace.attempts, [0, 1, 0]);
    assert_eq!(partial_trace.ordinals, [0, 1, 0]);
    assert_eq!(partial_trace.requested_extents, [0, 6, 0]);
    assert_eq!(partial_trace.acquired, [0, 1, 0]);
    assert_eq!(partial_trace.released, [0, 1, 0]);
    assert_eq!(partial_trace.transferred, [0, 0, 0]);
}
