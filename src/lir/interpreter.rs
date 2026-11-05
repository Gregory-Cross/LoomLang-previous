// G126-BEGIN optional attribution
#[cfg(test)]
use crate::lir::attribution::{
    Family as G126Family, Phase as G126Phase, Span as G126Span, StepPoint as G126StepPoint,
};
// G126-END optional attribution
use crate::compiler::closure_plan::EnvironmentStorageClass;
use crate::compiler::primitive_semantics::{
    ConstantEvaluation, FloatSemantics, IntegerSemantics, PrimitiveConstant,
    PrimitiveEvaluationContext, PrimitiveFailure, evaluate_primitive_constant,
};
use crate::lir::function::LirFunction;
use crate::lir::ids::{
    BlockId, ClosurePlanId, ClosureSiteId, InstId, LirFunctionId, StackEnvironmentSlot, ValueId,
};
use crate::lir::inst::{Instruction, PoisonReason, Terminator};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::{FailureSite, OwnershipValidationReport};
use crate::lir::provenance::CleanupAction;
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
#[cfg(target_pointer_width = "64")]
mod scan_storage;
#[cfg(target_pointer_width = "64")]
mod scan_write;
#[cfg(target_pointer_width = "64")]
mod scan_project;
#[cfg(target_pointer_width = "64")]
mod scan_borrow;
#[cfg(target_pointer_width = "64")]
mod scan_transfer;
#[cfg(target_pointer_width = "64")]
mod scan_cleanup;
#[cfg(target_pointer_width = "64")]
mod scan_owner;
#[cfg(all(test, target_pointer_width = "64"))]
mod scan_owner_tests;
#[cfg(all(test, target_pointer_width = "64"))]
mod scan_selector_tests;
#[cfg(all(test, target_pointer_width = "64"))]
mod scan_runtime_tests;
#[cfg(all(test, target_pointer_width = "64"))]
mod scan_admitted_tests;
// D4-E1-BEGIN direction 4 E1, cfg(test) only: validate once per artifact
#[cfg(test)]
pub(crate) mod validate_once_for_test;
// D4-E1-END
// VO-BEGIN validate-once in the real compiler (the owner's yes of 2026-11-04):
// the receipt type, `ValidatedForInterpreter`, and its tests
pub mod validated_for_interpreter;
// VO-END

use cranelift_entity::entity_impl;

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnvironmentHandle(u32);
entity_impl!(EnvironmentHandle, "env");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FrameId(u32);
entity_impl!(FrameId, "frame");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentStorage {
    Static,
    Stack {
        frame: FrameId,
        slot: StackEnvironmentSlot,
    },
    RcHeap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentObject {
    pub site: ClosureSiteId,
    pub layout: crate::lir::ids::ClosureLayoutId,
    pub storage: EnvironmentStorage,
    pub captures: Vec<RuntimeValue>,
    pub strong_count: u32,
    pub alive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnershipEvent {
    StackEnvironmentInitialized {
        site: ClosureSiteId,
        slot: StackEnvironmentSlot,
    },
    StackEnvironmentInvalidated {
        site: ClosureSiteId,
        slot: StackEnvironmentSlot,
    },
    HeapEnvironmentAllocated {
        site: ClosureSiteId,
        object: EnvironmentHandle,
    },
    Retained {
        object: EnvironmentHandle,
    },
    Released {
        object: EnvironmentHandle,
    },
    DropBegin {
        object: EnvironmentHandle,
    },
    ReleaseField {
        parent: EnvironmentHandle,
        field: crate::lir::ids::CaptureFieldId,
        child: EnvironmentHandle,
    },
    CaptureTransferred {
        object: EnvironmentHandle,
        field: crate::lir::ids::CaptureFieldId,
    },
    EnvironmentDestroyed {
        object: EnvironmentHandle,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OwnershipSummary {
    pub live_heap_objects: usize,
    pub total_allocations: usize,
    pub total_destructions: usize,
    pub live_root_tokens: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FinishError {
    #[error("owned interpreter roots remain live: {0:?}")]
    LiveRootTokens(Vec<EnvironmentHandle>),

    #[error("heap environments remain live: {0:?}")]
    LeakedHeapObjects(Vec<EnvironmentHandle>),

    #[error("stack environment references escaped their frames: {0:?}")]
    DanglingStackReferences(Vec<EnvironmentHandle>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeValue {
    I64(i64),
    Poison(PoisonReason),
    Function(crate::lir::ids::LirFunctionId),
    Environment(EnvironmentHandle),
    P0Sequence(crate::lir::types::P0S1Handle),
    Unit,
    StaticDictionary(crate::lir::ids::StaticDictionaryId),
    #[cfg(target_pointer_width = "64")]
    P0S2Owner(crate::lir::types::P0S2Token),
    #[cfg(target_pointer_width = "64")]
    P0S2Task(crate::lir::types::P0S2Token),
}

impl RuntimeValue {
    pub fn as_i64(&self) -> Result<i64, String> {
        match self {
            RuntimeValue::I64(v) => Ok(*v),
            RuntimeValue::Poison(r) => Err(format!("PoisonedRead: {:?}", r)),
            _ => Err("Type mismatch: expected I64".to_string()),
        }
    }
}

// Ordinary host ABI admission only. Poison remains a transportable inactive lane;
// a semantic read still reports its existing poison error. Bool and sum tags
// retain the interpreter's I64 encoding, without a new range/coercion policy.
fn check_ordinary_abi_carriers(
    expected: impl ExactSizeIterator<Item = crate::lir::types::LirType>,
    values: &[RuntimeValue],
    context: &str,
) -> Result<(), String> {
    use crate::lir::types::LirType;
    if expected.len() != values.len() {
        return Err(format!(
            "ABI mismatch: expected {} {}, got {}",
            expected.len(),
            context,
            values.len()
        ));
    }
    for (index, (ty, value)) in expected.zip(values).enumerate() {
        let matches = matches!(value, RuntimeValue::Poison(_))
            || match ty {
                LirType::I64 | LirType::I32 | LirType::I16 | LirType::I8 | LirType::Bool => {
                    matches!(value, RuntimeValue::I64(_))
                }
                LirType::FunctionRef => matches!(value, RuntimeValue::Function(_)),
                LirType::EnvironmentRef => matches!(
                    value,
                    RuntimeValue::Environment(_) | RuntimeValue::StaticDictionary(_)
                ),
                // No ordinary symbolic carrier exists for physical memory,
                // floating point, or the generated cleanup-only capability.
                LirType::F64 | LirType::Ptr | LirType::DroppingEnvironmentRef => false,
            };
        if !matches {
            return Err(format!(
                "InterpreterAbiCarrierMismatch: {}[{}] expected {:?}, got {:?}",
                context, index, ty, value
            ));
        }
    }
    Ok(())
}

fn primitive_result_as_runtime(
    evaluation: ConstantEvaluation,
    division_operation: bool,
) -> Result<RuntimeValue, String> {
    match evaluation {
        ConstantEvaluation::Value(PrimitiveConstant::I64(value)) => Ok(RuntimeValue::I64(value)),
        ConstantEvaluation::Value(PrimitiveConstant::Bool(value)) => {
            Ok(RuntimeValue::I64(i64::from(value)))
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerDivisionByZero) => {
            Err(if division_operation {
                "Division by zero"
            } else {
                "Modulo by zero"
            }
            .to_string())
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::SignedDivisionOverflow) => {
            Err("Signed division overflow".to_string())
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow) => {
            Err("Integer overflow".to_string())
        }
        ConstantEvaluation::KnownFailure(PrimitiveFailure::InvalidShiftCount) => {
            Err("Invalid shift count".to_string())
        }
        ConstantEvaluation::NotConstant | ConstantEvaluation::Unsupported => {
            Err("unsupported primitive interpreter evaluation".to_string())
        }
    }
}

pub struct InterpreterHeap {
    pub environments: cranelift_entity::PrimaryMap<EnvironmentHandle, EnvironmentObject>,
}

impl Default for InterpreterHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl InterpreterHeap {
    pub fn new() -> Self {
        Self {
            environments: cranelift_entity::PrimaryMap::new(),
        }
    }
}

pub struct InterpreterFrame {
    pub id: FrameId,
    pub function: LirFunctionId,
    pub values: SecondaryMap<ValueId, Option<RuntimeValue>>,
    pub stack_environments: SecondaryMap<StackEnvironmentSlot, Option<EnvironmentHandle>>,
    // Exact runtime binding of each logical owned atom, refreshed when its
    // SSA result or block parameter becomes current. Cleanup authority comes
    // only from the validated program-point report, never from this census.
    owned_values: SecondaryMap<crate::lir::ids::OwnershipAtomId, Option<ValueId>>,
}

impl InterpreterFrame {
    pub fn new(id: FrameId, function: LirFunctionId) -> Self {
        Self {
            id,
            function,
            values: SecondaryMap::new(),
            stack_environments: SecondaryMap::new(),
            owned_values: SecondaryMap::new(),
        }
    }
}

fn unary_i64_operand(frame: &InterpreterFrame, value: ValueId) -> Result<i64, String> {
    frame.values[value]
        .clone()
        .ok_or_else(|| "Uninitialized integer operand".to_string())?
        .as_i64()
}

fn binary_i64_operands(
    frame: &InterpreterFrame,
    lhs: ValueId,
    rhs: ValueId,
) -> Result<(i64, i64), String> {
    Ok((
        unary_i64_operand(frame, lhs)?,
        unary_i64_operand(frame, rhs)?,
    ))
}

#[derive(Clone, Copy)]
struct PrivateInterpreterReserve {
    environments: usize,
    capture_values: usize,
    requires_prepared_s2: bool,
}


#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InitializerReturnFault { ExtraLane, WrongCode, ForeignSlot, SharedEnvironment, ForeignCapture, ExtraOwner }
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnvironmentCleanupFault { ExtraAction, ForeignHandle, AliasHandle, SharedCount, SwappedBinding }

#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug)]
enum ScanReleaseEvent {
    Cleanup { function:LirFunctionId, site:FailureSite, pre:bool, count:usize,
        tokens:[Option<crate::lir::types::P0S2Token>;1], completed:bool },
    Frame { function:LirFunctionId, depth:usize, dropped:bool },
    SemanticDrop { function:LirFunctionId, instruction:InstId, token:crate::lir::types::P0S2Token },
    Environment { function:LirFunctionId, site:FailureSite, handle:EnvironmentHandle },
    Initializer { function:LirFunctionId, clause:u8, strong:u32 },
    EnvironmentCheck { function:LirFunctionId, site:FailureSite, clause:u8,
        before:[cranelift_entity::packed_option::PackedOption<ValueId>;2], after:[cranelift_entity::packed_option::PackedOption<ValueId>;2], strong:[u32;2] },
}
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug)]
struct P0ScanReleaseTrace {
    events:[Option<ScanReleaseEvent>;14], count:usize, overflow:bool,
    reads:[(i64,i64);8], read_count:usize,
    writes:[(i64,i64,u64);4], write_count:usize,
    pool_reread:[usize;16], pool_state:[u8;16], // 1 released; 2 leased; 3 dropped early
}
#[cfg(all(test, target_pointer_width = "64"))]
impl Default for P0ScanReleaseTrace {
    fn default() -> Self { Self { events:[None;14], count:0, overflow:false,
        reads:[(0,0);8],read_count:0,writes:[(0,0,0);4],write_count:0,pool_reread:[0;16],pool_state:[0;16] } }
}
#[cfg(all(test, target_pointer_width = "64"))]
impl P0ScanReleaseTrace {
    fn push(&mut self, event:ScanReleaseEvent) {
        if self.count==self.events.len() { self.overflow=true; return; }
        self.events[self.count]=Some(event);self.count+=1;
    }
    fn read(&mut self,index:i64,value:i64) {
        if self.read_count==self.reads.len() {self.overflow=true;return;}
        self.reads[self.read_count]=(index,value);self.read_count+=1;
    }
    fn write(&mut self,index:i64,value:i64,generation:u64) {
        if self.write_count==self.writes.len() {self.overflow=true;return;}
        self.writes[self.write_count]=(index,value,generation);self.write_count+=1;
    }
}

#[cfg(all(test, loom_c4_m2_link, target_pointer_width = "64"))]
fn scan_marker(tag:&'static str) { crate::c4_m2_allocator_probe::scalar_marker(tag,"R3",0); }

/// Fixed observer for source qualification; not allocation/semantic authority.
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug)]
pub(crate) enum P0S2SourceFault {
    Reserve(u8),
    Acquisition { site: u8, after: bool },
    ScanPool { site: u8, after: bool },
    Consumer(u8),
    SavedLength(u8),
    Backing(crate::lir::types::P0S1AllocationFault),
    Assignment(u8),
    UnderstateAssignment(u8),
    AfterOwningInstruction(u8),
    BeforeStep {function:LirFunctionId,instruction:Option<InstId>},
    KeepConsumedArgument { calls:u8 }, // bit 0 scan, bit 1 report
    CalleeLease,
    MisbindConsumedArgument,
    InitializerReturn { initializer:LirFunctionId, field:InitializerReturnFault },
    EnvironmentCleanup(EnvironmentCleanupFault),
    SkipReleaseAtomClear,
}

// R10: local-pool evidence is a fixed C-tier observation after real Drop.
// It is not a provider deallocation event or production authority.
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default)]
struct P0ScanLocalDropTrace {
    identities: [usize; 16], count: usize, completed: bool, overflow: bool,
}
#[cfg(all(test, target_pointer_width = "64"))]
impl P0ScanLocalDropTrace {
    fn push(&mut self, identity: usize) {
        if identity == 0 { self.overflow = true; }
        if let Some(slot) = self.identities.get_mut(self.count) {
            *slot = identity; self.count += 1;
        } else { self.overflow = true; }
    }
}
#[cfg(all(test, target_pointer_width = "64"))]
struct P0ScanLocalPoolGuard<'o> {
    value: Option<scan_storage::PreparedFramePool>,
    trace: &'o std::cell::Cell<P0ScanLocalDropTrace>,
}
#[cfg(all(test, target_pointer_width = "64"))]
impl P0ScanLocalPoolGuard<'_> {
    fn commit(mut self) -> Option<scan_storage::PreparedFramePool> { self.value.take() }
}
#[cfg(all(test, target_pointer_width = "64"))]
impl Drop for P0ScanLocalPoolGuard<'_> {
    fn drop(&mut self) {
        let Some(pool) = self.value.take() else { return; };
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_rollback = G126Span::enter(G126Phase::RollbackGuard);
        // G126-END optional attribution
        let mut observed = P0ScanLocalDropTrace::default();
        let prior = self.trace.get();
        observed.overflow = prior.completed || prior.overflow || prior.count != 0
            || prior.identities.iter().any(|&p| p != 0);
        observed.push(pool.frames.as_ptr() as usize);
        if pool.frames.len() != pool.plan.depth { observed.overflow = true; }
        for frame in &pool.frames {
            if let Some(frame) = frame {
                observed.push(frame.values.as_values_slice().as_ptr() as usize);
                observed.push(frame.owned_values.as_values_slice().as_ptr() as usize);
            } else { observed.overflow = true; observed.push(0); observed.push(0); }
        }
        if let Some(buffers) = &pool.buffers {
            for (slots, width) in [(&buffers.arguments, pool.plan.arguments), (&buffers.returns, pool.plan.returns)] {
                observed.push(slots.as_ptr() as usize);
                if slots.len() != pool.plan.depth { observed.overflow = true; }
                for slot in slots {
                    if let Some(words) = &slot.words {
                        if width > 4 {
                            if !words.spilled() || words.capacity() < width { observed.overflow = true; }
                            observed.push(words.as_ptr() as usize);
                        } else if words.spilled() { observed.overflow = true; }
                    } else {
                        observed.overflow = true;
                        if width > 4 { observed.push(0); }
                    }
                }
            }
        } else if pool.plan.arguments != 0 || pool.plan.returns != 0 { observed.overflow = true; }
        // Even a malformed observation must destroy the actual owner exactly once.
        drop(pool);
        observed.completed = true;
        self.trace.set(observed);
    }
}
#[cfg(all(test, target_pointer_width = "64"))]
const P0_SCAN_LOCAL_OBSERVER_BUCKET: usize = 1_024;
#[cfg(all(test, target_pointer_width = "64"))]
const _: () = assert!(4 * std::mem::size_of::<P0ScanLocalDropTrace>()
    + std::mem::size_of::<P0ScanLocalPoolGuard<'static>>()
    + 16 * std::mem::size_of::<usize>() <= P0_SCAN_LOCAL_OBSERVER_BUCKET);

#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct P0ScanPoolRecord { identity: usize, requested: usize, released_identity: usize }
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct P0ScanPoolTrace {
    records: [P0ScanPoolRecord; 16],
    attempts: usize, acquired: usize, released: usize, overflow: bool,
}
#[cfg(all(test, target_pointer_width = "64"))]
impl P0ScanPoolTrace {
    fn event(&mut self, phase:u8, site:usize, identity:usize, bytes:usize,
        fault:Option<P0S2SourceFault>) -> bool {
        if phase==0 {
            self.attempts+=1;
            if let Some(row)=self.records.get_mut(site) {row.requested=bytes;} else {self.overflow=true;}
        } else if phase==1 {
            self.acquired+=1;
            if let Some(row)=self.records.get_mut(site) {row.identity=identity;} else {self.overflow=true;}
        } else if phase==2 {
            // Called only after the provisional closure has returned Err and
            // dropped every collection; never from a final status inference.
            self.after_drop();
        }
        matches!(fault,Some(P0S2SourceFault::ScanPool {site:selected,after})
            if usize::from(selected)==site && phase==u8::from(after))
    }
    fn after_drop(&mut self) {
        for row in &mut self.records {
            if row.identity!=0 {assert_eq!(row.released_identity,0);row.released_identity=row.identity;self.released+=1;}
        }
    }
}

#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct P0S2SourceTrace {
    pub reserve_attempts: u8,
    pub secured_tables: u8,
    pub source_entered: bool,
    pub prefix: P0S2PrefixTrace,
    // Original external predecessor backings. Slot0's requested bytes and
    // PrimaryMap usable capacity are NOT OBSERVED; the pointer is exact.
    pub predecessor_backings: [P0S2PrefixRecord;5],
    pub cleanup_budgets: [[u64;4];8],
    pub cleanup_budget_count: u8,
    pub cleanup_budget_overflow: bool,
    pub consumer_reached: Option<u8>,
    // Actual Backing metadata cleanup entrance; no final-status reconstruction.
    pub backing_metadata_cleanup_entry_failure: Option<crate::lir::types::P0S1Failure>,
    pub write_identity: Option<(usize,u32,usize,u32)>,
    // 1 fixed status, 2 successful source failure cleanup, 3 store finish,
    // 4 closed inner preparation/execution scope, 5 optional diagnostic.
    pub phases: [u8; 32],
    pub phase_count: u8,
    pub caller_capture_before: (usize, usize),
    pub caller_capture_after: (usize, usize),
    pub pending_capture: (usize, usize),
    pub consumed_capture: (usize, usize),
    pub helper: Option<LirFunctionId>,
    pub helper_calls: u32,
    pub cut_reached: Option<u8>,
    pub step_cut_reached: Option<(LirFunctionId,Option<InstId>)>,
}


/// Fixed invocation-local source-prefix observer. Its storage is test baseline,
/// never a growing collection. R6 extends it through named physical Drop sites.
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct P0S2PrefixRecord {
    pub requested_bytes: usize,
    pub alignment: usize,
    pub identity: usize,
    pub release_identity: usize,
    pub usable_bytes: Option<usize>,
    pub acquired: u8,
    pub released: u8,
    pub attempt_ordinal: u8,
    pub acquisition_ordinal: u8,
    pub request_known: bool,
}
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct P0S2PrefixTrace {
    pub attempts: u16,
    pub attempt_count: u8,
    pub acquisition_count: u8,
    pub records: [P0S2PrefixRecord; 9],
}
#[cfg(all(test, target_pointer_width = "64"))]
impl P0S2PrefixTrace {
    pub(crate) fn attempt(trace: &std::cell::Cell<Self>, site: u8, bytes: usize, alignment: usize) {
        let mut value=trace.get();
        assert!(site<9 && value.attempts & (1u16<<site)==0);
        value.attempts|=1u16<<site;
        value.attempt_count+=1;
        value.records[usize::from(site)].attempt_ordinal=value.attempt_count;
        value.records[usize::from(site)].requested_bytes=bytes;
        value.records[usize::from(site)].request_known=true;
        value.records[usize::from(site)].alignment=alignment;
        trace.set(value);
    }
    pub(crate) fn acquired(trace: &std::cell::Cell<Self>, site: u8, identity: usize, usable_bytes: Option<usize>) {
        let mut value=trace.get();
        let record=&mut value.records[usize::from(site)];
        assert!(identity!=0 && record.acquired==0);
        value.acquisition_count+=1;
        record.acquisition_ordinal=value.acquisition_count;
        record.identity=identity; record.usable_bytes=usable_bytes; record.acquired=1;
        trace.set(value);
    }
    pub(crate) fn released(trace: &std::cell::Cell<Self>, site: u8, identity: usize) {
        let mut value=trace.get();
        Self::released_value(&mut value,site,identity);
        trace.set(value);
    }
    pub(crate) fn released_value(value: &mut Self, site: u8, identity: usize) {
        let record=&mut value.records[usize::from(site)];
        assert!(record.acquired==1 && record.released==0 && record.identity==identity);
        record.release_identity=identity; record.released=1;
    }
}
// Compile-time check of the same fixed observer aggregate. Runtime controls
// also assert the callable accounting helpers; this is not a capacity pass.
#[cfg(all(test, target_pointer_width = "64"))]
const _: () = assert!(
    6 * std::mem::size_of::<P0S2PrefixTrace>()
    + 3 * std::mem::size_of::<P0S2SourceTrace>()
    + 2 * std::mem::size_of::<P0S2FinalReleasePacket>()
    + 2 * std::mem::size_of::<P0L1LoopWordTrace>()
    + 2 * std::mem::size_of::<P0ScanPoolTrace>()
    + 3 * std::mem::size_of::<P0ScanReleaseTrace>()
    + 64 * std::mem::size_of::<usize>() + P0_SCAN_LOCAL_OBSERVER_BUCKET <= 16_384);
/// Fixed external observer. It owns no program payload or cleanup authority.
/// A literal harness allowance funds all simultaneous fixed copies, separately
/// from the unchanged prepared profile and original caller allocation baseline.
#[cfg(all(test,target_pointer_width="64"))]
#[derive(Clone,Copy,Debug,Default)]
pub(crate) struct P0S2FinalReleasePacket {
    pub final_trace: P0S2SourceTrace,
    pub disposed: bool,
}

/// The observer records release only after the actual collection's Drop.
/// Committing the collection moves it out and disarms this provisional guard.
#[cfg(all(test, target_pointer_width = "64"))]
struct P0S2Provisional<'o,T> {
    value: Option<T>, site: u8, trace: &'o std::cell::Cell<P0S2PrefixTrace>,
}
#[cfg(all(test, target_pointer_width = "64"))]
impl<'o,T> P0S2Provisional<'o,T> {
    fn new(value: T, site: u8, trace: &'o std::cell::Cell<P0S2PrefixTrace>, identity: usize, usable: Option<usize>) -> Self {
        P0S2PrefixTrace::acquired(trace,site,identity,usable);
        Self { value:Some(value),site,trace }
    }
    fn commit(mut self) -> T { self.value.take().unwrap() }
    fn map<U>(mut self, f: impl FnOnce(T)->U) -> P0S2Provisional<'o,U> {
        P0S2Provisional {value:Some(f(self.value.take().unwrap())),site:self.site,trace:self.trace}
    }
}
#[cfg(all(test, target_pointer_width = "64"))]
impl<T> std::ops::Deref for P0S2Provisional<'_,T> {
    type Target=T;
    fn deref(&self)->&T {self.value.as_ref().unwrap()}
}
#[cfg(all(test, target_pointer_width = "64"))]
impl<T> std::ops::DerefMut for P0S2Provisional<'_,T> {
    fn deref_mut(&mut self)->&mut T {self.value.as_mut().unwrap()}
}
#[cfg(all(test, target_pointer_width = "64"))]
impl<T> Drop for P0S2Provisional<'_,T> {
    fn drop(&mut self) {
        if let Some(value)=self.value.take() {
            // G126-BEGIN optional attribution
            #[cfg(test)]
            let _g126_rollback = G126Span::enter(G126Phase::RollbackGuard);
            // G126-END optional attribution
            let identity=self.trace.get().records[usize::from(self.site)].identity;
            drop(value);
            P0S2PrefixTrace::released(self.trace,self.site,identity);
        }
    }
}

/// L1 loop prepared class: fixed faults for its capture-word buffers and its
/// entered constructions. Not allocation or semantic authority.
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum P0L1LoopFault {
    /// Fail construction ordinal `site`'s word reservation, before or after
    /// its actual acquisition, exactly as S2a's `Acquisition` fault.
    Words { site: u8, after: bool },
    /// Fail the entered run at its `n`-th loop-class construction, before the
    /// pre-created environment is consumed.
    Construction(u8),
    /// R10 (C227-01): skip the entered run's first prepared-store owner
    /// release, so that owner stays live in the store and the run returns
    /// normally into S2a's defensive undisposed-root branch.
    KeepOwner,
    /// W2-C11 (C229-03): the entered run's first prepared taking projection
    /// reaches `source_transfer`'s checked generation increment at its
    /// exhausted bound (`source_transfer_exhausted_for_test`).
    ExhaustTransfer,
}

/// L1 loop prepared class: one record per construction ordinal for the
/// capture-word buffers, beside S2a's unchanged nine-record prefix. The same
/// provisional guard and release identities apply.
#[cfg(all(test, target_pointer_width = "64"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct P0L1LoopWordTrace {
    pub words: P0S2PrefixTrace,
    pub constructions: u8,
    pub construction_cut: Option<u8>,
    // R6 (C220-04): record 4 of `words` is the block-transfer buffer. Every
    // transfer through it is counted, with any change of its identity.
    pub transfers: u32,
    pub transfer_regrowths: u32,
    pub transfer_identity: (usize, usize),
    // R10 (C227-01): the actual first status as the transfer-buffer cleanup
    // begins; no final-status reconstruction.
    pub transfer_cleanup_entry_failure: Option<crate::lir::types::p0_s2::P0S2Failure>,
}
#[cfg(all(test, target_pointer_width = "64"))]
impl P0L1LoopWordTrace {
    /// The construction ordinal whose live record holds this word buffer.
    fn ordinal_of(&self, identity: usize) -> Option<u8> {
        (0..4u8).find(|&k| { let r=&self.words.records[usize::from(k)];
            r.acquired==1 && r.released==0 && r.identity==identity })
    }
}

pub struct Interpreter<'a> {
    module: &'a LirModule,
    ownership_report: OwnershipValidationReport,
    local_sum_cleanups: std::collections::HashMap<
        (LirFunctionId, ValueId),
        (
            crate::lir::ids::OwnershipAtomId,
            crate::lir::inst::SumVariant,
            Box<[ValueId]>,
        ),
    >,
    pub heap: InterpreterHeap,
    pub ownership_events: Vec<OwnershipEvent>,
    static_environments: SecondaryMap<ClosurePlanId, Option<EnvironmentHandle>>,
    static_dictionary_environments:
        SecondaryMap<crate::lir::ids::StaticDictionaryId, Option<EnvironmentHandle>>,
    live_root_tokens: Vec<EnvironmentHandle>,
    next_frame: u32,
    call_depth: u32,
    steps: u64,
    limits: InterpreterLimits,
    p0_s1: Option<crate::lir::types::P0S1Store>,
    // The prepared owner's readonly prefix is the complete host population.
    #[cfg(target_pointer_width = "64")]
    p0_s2_prepared: Option<crate::lir::types::p0_s2::P0S2PreparedBacking>,
    // Fixed predecessor-owned status; optional host formatting follows cleanup.
    #[cfg(target_pointer_width = "64")]
    p0_s2_first_failure: Option<crate::lir::types::p0_s2::P0S2Failure>,
    #[cfg(all(test, target_pointer_width = "64"))]
    p0_s2_source_fault: Option<P0S2SourceFault>,
    #[cfg(all(test, target_pointer_width = "64"))]
    p0_s2_source_trace: P0S2SourceTrace,
    #[cfg(all(test, target_pointer_width = "64"))]
    p0_scan_pool_trace: P0ScanPoolTrace,
    #[cfg(all(test, target_pointer_width = "64"))]
    p0_scan_release_trace: P0ScanReleaseTrace,
    #[cfg(all(test, target_pointer_width = "64"))]
    p0_l1_loop_fault: Option<P0L1LoopFault>,
    #[cfg(all(test, target_pointer_width = "64"))]
    p0_l1_loop_trace: P0L1LoopWordTrace,
    // L1 loop prepared class: the block-transfer buffer secured before entry.
    #[cfg(target_pointer_width = "64")]
    p0_l1_transfer: Option<Vec<RuntimeValue>>,
    // R10: leased, fully initialized frame maps for the held SCAN class.
    #[cfg(target_pointer_width = "64")]
    p0_scan_frames: Option<scan_storage::PreparedFramePool>,
    #[cfg(target_pointer_width = "64")]
    p0_scan_entry: Option<scan_owner::ScanEntryAssociation>,
    p0_s1_receipt: Option<crate::lir::types::P0S1Receipt>,
    #[cfg(test)]
    p0_s1_initialization_receipt: Option<crate::lir::types::P0S1Receipt>,
    p0_s1_reserve: Option<PrivateInterpreterReserve>,
    #[cfg(test)]
    p0_s1_allocation_fault: Option<crate::lir::types::P0S1AllocationFault>,
    #[cfg(test)]
    p0_s1_observed_zero_words: u64,
    #[cfg(test)]
    p0_s1_metadata_allocation_trace: crate::lir::types::P0S1MetadataAllocationTrace,
    #[cfg(test)]
    p0_s1_store_allocation_trace: Option<crate::lir::types::P0S1StoreAllocationTrace>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterpreterLimits {
    pub max_call_depth: u32,
    pub max_steps: u64,
}

impl Default for InterpreterLimits {
    fn default() -> Self {
        Self {
            max_call_depth: 1_024,
            max_steps: 1_000_000,
        }
    }
}

/// The local-sum cleanup map that `validate_with_limits` derives and an
/// interpreter holds (the field's type; shared with the validate-once receipt).
type LocalSumCleanups = std::collections::HashMap<
    (LirFunctionId, ValueId),
    (
        crate::lir::ids::OwnershipAtomId,
        crate::lir::inst::SumVariant,
        Box<[ValueId]>,
    ),
>;

impl<'a> Interpreter<'a> {
    /// Constructs the reference interpreter only after complete structural,
    /// SSA, and ownership validation succeeds for the immutable input module.
    pub fn validate(module: &'a LirModule) -> Result<Self, String> {
        Self::validate_with_limits(module, InterpreterLimits::default())
    }

    pub fn validate_with_limits(
        module: &'a LirModule,
        limits: InterpreterLimits,
    ) -> Result<Self, String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_validation = G126Span::family(G126Family::Validation, G126Phase::Validation);
        // G126-END optional attribution
        let ownership_report = Self::validation_report(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let mut _g126_pass = G126Span::enter(G126Phase::Limits);
        // G126-END optional attribution
        Self::check_limits(limits)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::LocalSumCleanup);
        // G126-END optional attribution
        let local_sum_cleanups = Self::derive_local_sum_cleanups(module, &ownership_report)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::FreshState);
        // G126-END optional attribution
        Ok(Self::fresh(
            module,
            ownership_report,
            local_sum_cleanups,
            limits,
        ))
    }

    // VO: `validate_with_limits` and the validate-once receipt share these four
    // pieces; each is today's code moved unchanged, with today's messages.

    /// Today's validation, mapped to today's message.
    fn validation_report(module: &LirModule) -> Result<OwnershipValidationReport, String> {
        crate::lir::validator::LirValidator::validate_with_report(module)
            .map_err(|error| format!("LIR validation failed before interpretation: {error:#}"))
    }

    /// Today's nonzero-limits check.
    fn check_limits(limits: InterpreterLimits) -> Result<(), String> {
        if limits.max_call_depth == 0 || limits.max_steps == 0 {
            return Err("interpreter limits must be nonzero".into());
        }
        Ok(())
    }

    /// Today's local-sum cleanup derivation from the module and its report.
    fn derive_local_sum_cleanups(
        module: &LirModule,
        ownership_report: &OwnershipValidationReport,
    ) -> Result<LocalSumCleanups, String> {
        let mut local_sum_cleanups = std::collections::HashMap::new();
        for (id, function) in module.functions.iter() {
            // Prove only tags some cleanup row can release, as storage
            // publication does for its cleanup bindings: recoverable
            // instructions, exceptional terminals, and the pre-handoff and
            // fuel pre-execution sites. An unreleased owned tag needs no group.
            let Some(report) = ownership_report.function(id) else {
                continue;
            };
            let released = report
                .failure_sites()
                .iter()
                .flat_map(|row| row.actions())
                .chain(
                    report
                        .exceptional_terminals()
                        .iter()
                        .flat_map(|row| row.actions()),
                )
                .chain(
                    report
                        .pre_execution_sites()
                        .iter()
                        .flat_map(|row| row.actions.iter()),
                )
                .filter_map(|action| match action {
                    CleanupAction::ReleaseAtom(atom) => Some(*atom),
                    _ => None,
                })
                .collect::<std::collections::HashSet<_>>();
            let mut memo = crate::lir::provenance::LocalSumCleanupMemo::default();
            for (value, metadata) in function.values.iter() {
                if metadata.lir_type != crate::lir::types::LirType::I8
                    || !matches!(
                        metadata.ownership,
                        crate::lir::function::ValueOwnership::Owned { .. }
                    )
                {
                    continue;
                }
                let Some(atom) = metadata.ownership_atom.expand() else {
                    continue;
                };
                if !released.contains(&atom) {
                    continue;
                }
                if let Some((bundle, layout, variant)) =
                    crate::lir::provenance::local_sum_cleanup_in(
                        module, function, value, atom, &mut memo,
                    )?
                {
                    let bundle = &function.ownership_provenance.bundles[bundle];
                    let region =
                        &module.materialized_sum_layouts[layout].variant_regions[variant.ordinal()];
                    let payload = region
                        .owned_components
                        .iter()
                        .map(|component| {
                            bundle.values[region.component_range.start + usize::from(*component)]
                        })
                        .collect::<Vec<_>>();
                    local_sum_cleanups
                        .insert((id, value), (atom, variant, payload.into_boxed_slice()));
                }
            }
        }
        Ok(local_sum_cleanups)
    }

    /// Today's fresh interpreter state: the one fresh-state literal.
    fn fresh(
        module: &'a LirModule,
        ownership_report: OwnershipValidationReport,
        local_sum_cleanups: LocalSumCleanups,
        limits: InterpreterLimits,
    ) -> Self {
        Self {
            local_sum_cleanups,
            module,
            ownership_report,
            heap: InterpreterHeap::new(),
            ownership_events: Vec::new(),
            static_environments: SecondaryMap::new(),
            static_dictionary_environments: SecondaryMap::new(),
            live_root_tokens: Vec::new(),
            next_frame: 0,
            call_depth: 0,
            steps: 0,
            limits,
            p0_s1: None,
            #[cfg(target_pointer_width = "64")]
            p0_s2_prepared: None,
            #[cfg(target_pointer_width = "64")]
            p0_s2_first_failure: None,
            #[cfg(all(test, target_pointer_width = "64"))]
            p0_s2_source_fault: None,
            #[cfg(all(test, target_pointer_width = "64"))]
            p0_s2_source_trace: P0S2SourceTrace::default(),
            #[cfg(all(test, target_pointer_width = "64"))]
            p0_scan_pool_trace: P0ScanPoolTrace::default(),
            #[cfg(all(test, target_pointer_width = "64"))]
            p0_scan_release_trace: P0ScanReleaseTrace::default(),
            #[cfg(all(test, target_pointer_width = "64"))]
            p0_l1_loop_fault: None,
            #[cfg(all(test, target_pointer_width = "64"))]
            p0_l1_loop_trace: P0L1LoopWordTrace::default(),
            #[cfg(target_pointer_width = "64")]
            p0_l1_transfer: None,
            #[cfg(target_pointer_width = "64")]
            p0_scan_frames: None,
            #[cfg(target_pointer_width = "64")]
            p0_scan_entry: None,
            p0_s1_receipt: None,
            #[cfg(test)]
            p0_s1_initialization_receipt: None,
            p0_s1_reserve: None,
            #[cfg(test)]
            p0_s1_allocation_fault: None,
            #[cfg(test)]
            p0_s1_observed_zero_words: 0,
            #[cfg(test)]
            p0_s1_metadata_allocation_trace: Default::default(),
            #[cfg(test)]
            p0_s1_store_allocation_trace: None,
        }
    }

    pub fn call(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // A private module, including its store-free initializers/helpers, must
        // enter through explicit profile admission. This precedes frame, step,
        // call-depth, event, root-token and environment mutation.
        if !self.private_store_active()
            && (self.module.private_p0_s1.is_some()
                || self
                    .module
                    .selected_target
                    .runtime_abi_identity()
                    .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION))
        {
            return Err("P0-S1 profile was not selected at private module entry".into());
        }
        // Internal SSA calls and admitted private stores keep their existing
        // transport and prepaid work paths. Both public ordinary entry methods
        // reach this root-only check before interpreter state changes.
        let ordinary_host_call = self.call_depth == 0 && !self.private_store_active();
        if ordinary_host_call {
            let function = self
                .module
                .functions
                .get(func_id)
                .ok_or_else(|| format!("Function {} not found", func_id))?;
            // Preserve the cleanup-oracle refusal before host arity/carriers.
            if matches!(
                function.origin,
                crate::lir::function::FunctionOrigin::DropGlue { .. }
                    | crate::lir::function::FunctionOrigin::SumDropGlue { .. }
                    | crate::lir::function::FunctionOrigin::DictionaryDropGlue { .. }
                    | crate::lir::function::FunctionOrigin::RuntimeShim
            ) {
                return Err(format!(
                    "InterpreterPhysicalRuntimeFunction: {} is governed by the runtime cleanup oracle",
                    function.name
                ));
            }
            check_ordinary_abi_carriers(
                function
                    .abi_signature
                    .params
                    .iter()
                    .map(|parameter| parameter.ty),
                args,
                "args",
            )?;
            self.validate_ordinary_consumed_roots(function, args)?;
        }
        if self.call_depth >= self.limits.max_call_depth {
            #[cfg(target_pointer_width = "64")]
            if self.p0_s2_prepared.is_some() {
                self.p0_s2_first_failure
                    .get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterDepth);
                return Err(String::new());
            }
            return Err(format!(
                "InterpreterRecursionLimit: maximum call depth {} exceeded",
                self.limits.max_call_depth
            ));
        }
        let is_root_call = self.call_depth == 0;
        let next_depth = self
            .call_depth
            .checked_add(1)
            .ok_or_else(|| "InterpreterRecursionLimit: call depth overflow".to_string())?;
        if ordinary_host_call {
            // The complete batch and depth admission have succeeded. Retire
            // exactly one token per Consumed argument, before the callee binds
            // its owned parameters. Internal SSA/private-store calls do not
            // participate in this host-token transfer.
            let function = &self.module.functions[func_id];
            for (parameter, argument) in function.abi_signature.params.iter().zip(args) {
                if parameter.ty == crate::lir::types::LirType::EnvironmentRef
                    && parameter.ownership == crate::lir::types::ParameterOwnership::Consumed
                    && let RuntimeValue::Environment(handle) = argument
                {
                    let position = self
                        .live_root_tokens
                        .iter()
                        .position(|candidate| candidate == handle)
                        .expect("consumed root batch was validated before transfer");
                    self.live_root_tokens.remove(position);
                }
            }
        }
        self.call_depth = next_depth;
        #[cfg(all(test, target_pointer_width = "64"))]
        if self.p0_s2_prepared.is_some() && self.p0_s2_source_trace.helper == Some(func_id) {
            self.p0_s2_source_trace.helper_calls += 1;
        }
        let result = self.call_frame(func_id, args);
        self.call_depth -= 1;
        let result = if ordinary_host_call {
            result.and_then(|values| {
                let module = self.module;
                let function = &module.functions[func_id];
                if let Err(first_error) = check_ordinary_abi_carriers(
                    function
                        .abi_signature
                        .returns
                        .iter()
                        .map(|result| result.ty),
                    values.as_slice(),
                    "results",
                ) {
                    return Err(self.reject_ordinary_results(function, &values, first_error));
                }
                Ok(values)
            })
        } else {
            result
        };
        if is_root_call
            && let Ok(values) = &result
            && let Some(function) = self.module.functions.get(func_id)
        {
            for (value, abi_result) in values.iter().zip(&function.abi_signature.returns) {
                if abi_result.ownership == crate::lir::types::ResultOwnership::Produced
                    && let RuntimeValue::Environment(handle) = value
                {
                    self.live_root_tokens.push(*handle);
                }
            }
        }
        result
    }

    fn validate_ordinary_consumed_roots(
        &self,
        function: &LirFunction,
        args: &[RuntimeValue],
    ) -> Result<(), String> {
        use crate::lir::types::{LirType, ParameterOwnership};
        for (index, (parameter, argument)) in
            function.abi_signature.params.iter().zip(args).enumerate()
        {
            if parameter.ty != LirType::EnvironmentRef
                || parameter.ownership != ParameterOwnership::Consumed
            {
                continue;
            }
            let RuntimeValue::Environment(handle) = argument else {
                return Err(format!(
                    "InterpreterConsumedRoot: argument {index} is not an environment"
                ));
            };
            let environment = self.heap.environments.get(*handle).ok_or_else(|| {
                format!("InterpreterConsumedRoot: argument {index} has an invalid handle")
            })?;
            if !environment.alive || environment.strong_count == 0 {
                return Err(format!("InterpreterConsumedRoot: argument {index} is dead"));
            }
            if !self.live_root_tokens.contains(handle) {
                return Err(format!(
                    "InterpreterConsumedRoot: argument {index} is not a live root token"
                ));
            }
            // A consumed root cannot also be passed as a borrowed or consumed
            // alias. Check every argument before retiring any caller token.
            if args.iter().enumerate().any(|(other, value)| {
                other != index
                    && matches!(value, RuntimeValue::Environment(candidate) if candidate == handle)
            }) {
                return Err(format!(
                    "InterpreterConsumedRoot: argument {index} repeats or aliases its consumed handle"
                ));
            }
        }
        Ok(())
    }

    // The live return vector holds the actual callee's Produced obligations.
    // Its validated ABI is disposition authority until the receiver accepts
    // these slots. Neither refusal site publishes hidden host root tokens.
    fn reject_ordinary_results(
        &mut self,
        function: &LirFunction,
        values: &[RuntimeValue],
        mut first_error: String,
    ) -> String {
        let mut first_cleanup_error = None;
        for (value, abi_result) in values.iter().zip(&function.abi_signature.returns) {
            // Each slot is an obligation. Equal handles can carry distinct
            // retains; borrowed/trivial slots carry no release authority.
            if abi_result.ownership == crate::lir::types::ResultOwnership::Produced
                && let RuntimeValue::Environment(handle) = value
                && let Err(error) = self.release_handle(*handle)
            {
                first_cleanup_error.get_or_insert(error);
            }
        }
        // Continue past secondary failures and preserve the first diagnostic.
        // The caller's existing root tokens are never consumed by this helper.
        if let Some(error) = first_cleanup_error {
            first_error.push_str("; produced-result cleanup failed: ");
            first_error.push_str(&error);
        }
        first_error
    }

    fn consume_step(&mut self) -> Result<(), String> {
        if self.steps >= self.limits.max_steps {
            #[cfg(target_pointer_width = "64")]
            if self.p0_s2_prepared.is_some() {
                self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterWork);
                return Err(String::new());
            }
            return Err(format!(
                "InterpreterStepLimit: maximum step count {} exceeded",
                self.limits.max_steps
            ));
        }
        self.steps += 1;
        Ok(())
    }

    pub fn execute(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        self.call(func_id, args)
    }

    /// Selects the private P0-S1-v1 profile for one scalar invocation. There are
    /// no imported or exported sequence roots. Its arena is terminal cleanup
    /// authority; the diagnostic owned-values census is never used as authority.
    pub fn execute_with_p0_s1_profile(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        self.check_p0_s1_profile_admission()?;
        self.check_p0_scalar_boundary(func_id, args)?;
        self.run_p0_s1_profile(func_id, args, profile)
    }

    fn check_p0_scalar_boundary(&self, func_id: LirFunctionId, args: &[RuntimeValue]) -> Result<(), String> {
        let function = self
            .module
            .functions
            .get(func_id)
            .ok_or_else(|| "P0-S1 entry missing".to_string())?;
        use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership, ResultOwnership};
        if args.len() != function.abi_signature.params.len()
            || function.abi_signature.returns.iter().any(|p| {
                !matches!(p.ty, LirType::I64 | LirType::Bool)
                    || p.ownership != ResultOwnership::Trivial
            })
        {
            return Err(
                "P0-S1 invocation requires scalar results and exact parameter arity".into(),
            );
        }
        for (parameter, argument) in function.abi_signature.params.iter().zip(args) {
            if parameter.role == AbiParameterRole::HiddenEnvironment {
                // Existing callable context is borrowed, never a store import.
                // It must belong to this interpreter and name this very helper.
                let RuntimeValue::Environment(handle) = argument else {
                    return Err("P0-S1 helper context missing".into());
                };
                let environment = self
                    .heap
                    .environments
                    .get(*handle)
                    .ok_or_else(|| "P0-S1 helper context is foreign".to_string())?;
                if parameter.ty != LirType::EnvironmentRef
                    || parameter.ownership != ParameterOwnership::Borrowed
                    || !environment.alive
                    || !matches!(environment.captures.first(), Some(RuntimeValue::Function(entry)) if *entry == func_id)
                    || environment
                        .captures
                        .iter()
                        .any(|v| {
                            if matches!(v, RuntimeValue::P0Sequence(_)) { return true; }
                            #[cfg(target_pointer_width = "64")]
                            if matches!(v, RuntimeValue::P0S2Owner(_) | RuntimeValue::P0S2Task(_)) { return true; }
                            false
                        })
                {
                    return Err(
                        "P0-S1 helper context is not the exact borrowed callable prefix".into(),
                    );
                }
            } else if !matches!(parameter.ty, LirType::I64 | LirType::Bool)
                || parameter.ownership != ParameterOwnership::Trivial
                || !matches!(argument, RuntimeValue::I64(_))
            {
                return Err("P0-S1 user boundary requires only trivial scalar lanes".into());
            }
        }
        Ok(())
    }

    /// Prepared-bound source consumer for the paper two-import/one-arena class.
    /// Unsupported extents/construction populations refuse before preparation.
    #[cfg(target_pointer_width = "64")]
    pub(crate) fn execute_with_p0_s2_tasks(
        &mut self, func_id: LirFunctionId, args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile, tasks: &[&[i64]],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_execution = G126Span::family(G126Family::Execution, G126Phase::Execute);
        // G126-END optional attribution
        #[cfg(test)]
        {
            // A named, fixed test provider secured before any S2 preparation.
            // No profile slot, heap allocation, fuel or global observer changes.
            assert!(Self::p0_s2_observer_fixed_request_for_test()<=16_384);
            self.p0_s2_source_trace=P0S2SourceTrace::default();
            self.p0_scan_release_trace=P0ScanReleaseTrace::default();
            self.p0_scan_pool_trace=P0ScanPoolTrace::default();
        }
        let result=(|| {
            // G126-BEGIN optional attribution
            #[cfg(test)]
            let _g126_admission = G126Span::enter(G126Phase::ExecuteAdmission);
            // G126-END optional attribution
            self.check_p0_s1_profile_admission()?;
            self.check_p0_scalar_boundary(func_id, args)?;
            // G126-BEGIN optional attribution
            #[cfg(test)]
            drop(_g126_admission);
            // G126-END optional attribution
            self.run_p0_s2_prepared(func_id, args, profile, tasks)
        })();
        // G126-BEGIN optional attribution
        #[cfg(test)]
        crate::lir::attribution::steps(G126StepPoint::ExecuteExit, self.steps);
        // G126-END optional attribution
        #[cfg(test)] { self.p0_s2_source_fault=None; }
        result
    }


    fn private_store_active(&self) -> bool {
        if self.p0_s1.is_some() { return true; }
        #[cfg(target_pointer_width = "64")]
        if self.p0_s2_prepared.is_some() { return true; }
        false
    }

    /// Fixed paper class: two typed imports, one entry-parameter arena and at
    /// most one scalar-only generated environment. No fixture/display-name key.
    #[cfg(target_pointer_width = "64")]
    fn run_p0_s2_prepared(&mut self, entry: LirFunctionId, args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile, tasks: &[&[i64]]) -> Result<SmallVec<[RuntimeValue;4]>,String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_prepared = G126Span::enter(G126Phase::Prepared);
        // G126-END optional attribution
        #[cfg(test)]
        let prefix=std::cell::Cell::new(P0S2PrefixTrace::default());
        // L1: the loop class's word records, outside the inner scope like S2a's.
        #[cfg(test)]
        let loop_words=std::cell::Cell::new(P0S2PrefixTrace::default());
        #[cfg(test)]
        let local_pool=std::cell::Cell::new(P0ScanLocalDropTrace::default());
        #[cfg(test)]
        {
            // Keep S2a's exact fixed request unchanged. The separate L1 and
            // SCAN pool observer records share the same 16 KiB harness allowance.
            assert!(Self::p0_s2_observer_fixed_request_for_test()
                +Self::p0_l1_observer_fixed_request_for_test()
                +2*std::mem::size_of::<P0ScanPoolTrace>()+3*std::mem::size_of::<P0ScanReleaseTrace>()+P0_SCAN_LOCAL_OBSERVER_BUCKET<=16_384);
            self.p0_l1_loop_trace=P0L1LoopWordTrace::default();
        }
        let result=self.run_p0_s2_prepared_inner(entry,args,profile,tasks, #[cfg(test)] &prefix, #[cfg(test)] &loop_words, #[cfg(test)] &local_pool);
        #[cfg(test)]
        {
            let mut final_prefix=prefix.get();
            if self.p0_s2_source_trace.source_entered {
                for site in 4..9 { final_prefix.records[site]=self.p0_s2_source_trace.prefix.records[site]; }
            }
            self.p0_s2_source_trace.prefix=final_prefix;self.p0_s2_source_fault=None;
            // After entry the committed records carry the post-call releases.
            if !self.p0_s2_source_trace.source_entered { self.p0_l1_loop_trace.words=loop_words.get(); }
            self.p0_l1_loop_fault=None;
            self.scan_local_pool_dropped(local_pool.get());
        }
        #[cfg(test)]
        self.p0_s2_source_phase_for_test(4);
        #[cfg(all(test, loom_c4_m2_link))]
        if self.p0_scan_pool_trace.attempts != 0 && !self.p0_s2_source_trace.source_entered { scan_marker("R3_PREP_CLEANUP_END"); }
        // The inner scope has finished both guard-owned preparation cleanup and
        // terminal cleanup. Only this outer diagnostic path allocates a message.
        if let Err(message)=&result {
            if message.is_empty() && let Some(error)=self.p0_s2_first_failure {
                #[cfg(test)]
                self.p0_s2_source_phase_for_test(5);
                return Err(match error {
                    crate::lir::types::p0_s2::P0S2Failure::InterpreterWork
                    | crate::lir::types::p0_s2::P0S2Failure::InterpreterDepth
                    | crate::lir::types::p0_s2::P0S2Failure::IntegerOverflow
                    | crate::lir::types::p0_s2::P0S2Failure::DivisionByZero
                    | crate::lir::types::p0_s2::P0S2Failure::ModuloByZero
                    | crate::lir::types::p0_s2::P0S2Failure::SignedDivisionOverflow
                    | crate::lir::types::p0_s2::P0S2Failure::InvalidShiftCount
                    | crate::lir::types::p0_s2::P0S2Failure::UnsupportedPrimitive
                    | crate::lir::types::p0_s2::P0S2Failure::InterpreterUndisposedRoot=>error.to_string(),
                    _=>format!("P0-S2 status {}: {error}",error.status()),
                });
            }
        }
        result
    }

    #[cfg(target_pointer_width = "64")]
    fn run_p0_s2_prepared_inner(&mut self, entry: LirFunctionId, args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile, tasks: &[&[i64]],
        #[cfg(test)] prefix: &std::cell::Cell<P0S2PrefixTrace>,
        #[cfg(test)] loop_words: &std::cell::Cell<P0S2PrefixTrace>,
        #[cfg(test)] local_pool: &std::cell::Cell<P0ScanLocalDropTrace>) -> Result<SmallVec<[RuntimeValue;4]>,String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let mut _g126_pass = G126Span::enter(G126Phase::PreparedStatic);
        // G126-END optional attribution
        use crate::lir::types::p0_s2::{P0S2BackingSpec,P0S2PreparedBacking};
        use crate::lir::types::P0S1Failure;
        let module=self.module;
        let source=module.private_p0_s1.as_ref().unwrap();
        // D4-E1-BEGIN direction 4 E1's B2 measurement arm, cfg(test) only. It
        // satisfies this prepared-route replay only, never validation's own
        // (moved here from validate_module_structure by the validate-once
        // production patch, G145-03).
        #[cfg(test)]
        if !crate::lir::interpreter::validate_once_for_test::b2_replay_satisfied(self.module) {
            source
                .validate_module_structure(self.module)
                .map_err(|e| e.to_string())?;
        }
        #[cfg(not(test))]
        source.validate_module_structure(self.module).map_err(|e| e.to_string())?;
        // D4-E1-END
        self.module.selected_target.validate_integrity().map_err(|e| e.to_string())?;
        let expected_target=crate::compiler::target_layout::SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime().map_err(|e| e.to_string())?;
        if self.module.selected_target!=expected_target {
            return Err("P0-S2 prepared target/runtime/layout differs".into());
        }
        // S-1 (contract section 2.2a): a module with a scalar-frame loop stays
        // HELD on the prepared-S2 route until separately reviewed.
        if source.has_s1_scalar_loops().map_err(|e| e.to_string())? {
            return Err("P0-S2 HELD: S-1 scalar loop on the prepared route".into());
        }
        // J-1 (contract section 2.2b): scalar acyclic joins stay HELD here.
        if source.has_acyclic_scalar_joins().map_err(|e| e.to_string())? {
            return Err("P0-S2 HELD: J-1 scalar acyclic join on the prepared route".into());
        }
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::InstanceAdmission);
        // G126-END optional attribution
        if tasks.len()!=2 { return Err("P0-S2 HELD: prepared source plan requires the two-slot input class".into()); }
        if profile.root_records!=3 || self.heap.environments.len()!=1
            || self.ownership_events.len()!=1 || self.live_root_tokens.len()!=1
            || (source.environment_plan_slots().map_err(|e| e.to_string())?) > 4 {
            return Err("P0-S2 HELD: prepared source plan initial population differs".into());
        }
        // L1: an entry that reaches an admitted loop uses the loop class, with
        // one pre-created copy-only environment per construction site. Every
        // other entry keeps S2a's fixed class and its exact refusals.
        let loop_plans=source.prepared_loop_capture_plans(entry).map_err(|e| e.to_string())?;
        if loop_plans.as_ref().is_some_and(|plans| plans.len()>4) {
            return Err("P0-S2 HELD: loop prepared class exceeds its inline construction holders".into());
        }
        scan_storage::preparation_functions!();
        let scan_frames_plan=if source.requires_scan_frame_storage() {
            Some(derive_scan_frame_map_plan(module,self.limits.max_call_depth as usize)
                .map_err(|e| format!("SCAN frame-map preparation HELD: {e}"))?)
        } else { None };
        let capture=if loop_plans.is_some() { None } else {
            source.prepared_s2_capture_plan(entry).map_err(|e| e.to_string())?
        };
        #[cfg(test)]
        { self.p0_s2_source_trace.helper=capture.map(|plan| source.closure(plan).unwrap().function); }
        let function=self.module.functions.get(entry).ok_or_else(|| "prepared entry absent".to_string())?;
        if args.len()!=function.abi_signature.params.len() { return Err("prepared entry actual population differs".into()); }
        for (arg,param) in args.iter().zip(&function.abi_signature.params) {
            match (arg,&param.ty) {
                (RuntimeValue::I64(_),crate::lir::types::LirType::I64)=>{},
                (RuntimeValue::Environment(handle),crate::lir::types::LirType::EnvironmentRef)=>{
                    let object=self.heap.environments.get(*handle).ok_or_else(|| "prepared caller root absent".to_string())?;
                    let closure=source.closure_for_function(entry).ok_or_else(|| "prepared caller source absent".to_string())?;
                    if !object.alive || object.strong_count!=1 || self.live_root_tokens[0]!=*handle
                        || object.storage!=EnvironmentStorage::RcHeap
                        || object.site!=closure.site || object.layout!=closure.layout
                        || source.copy_only_rc_layout(object.layout).is_none()
                        || object.captures.len()!=closure.scalar_representations.len()+1
                        || !matches!(object.captures.first(),Some(RuntimeValue::Function(code)) if *code==entry)
                        || object.captures.iter().skip(1).any(|v| !matches!(v,RuntimeValue::I64(_))) {
                        return Err("prepared caller source/capture binding differs".into());
                    }
                },
                _=>return Err("prepared source input carrier differs".into()),
            }
        }
        let mut arena=None;
        for (f,data) in self.module.functions.iter() {
            for instruction in data.instructions.values() {
                if let Instruction::P0S1 { operation: crate::lir::types::P0S1Operation::NewZero,input }=&instruction.operation {
                    if f!=entry || arena.is_some() {
                        return Err("P0-S2 HELD: prepared source plan requires one entry constructor".into());
                    }
                    let block=data.entry_block.ok_or_else(|| "prepared entry block absent".to_string())?;
                    let position=data.blocks[block].params.iter().position(|v| v==input)
                        .ok_or_else(|| "P0-S2 HELD: prepared source plan extent is not an exact entry parameter".to_string())?;
                    let Some(RuntimeValue::I64(length))=args.get(position) else {
                        return Err("prepared source extent input differs".into());
                    };
                    arena=Some(*length);
                }
            }
        }
        let arena=arena.ok_or_else(|| "P0-S2 HELD: prepared source plan has no arena constructor".to_string())?;
        let specs=[P0S2BackingSpec::task(i64::try_from(tasks[0].len()).map_err(|_| P0S1Failure::RequestOverflow.to_string())?),
                   P0S2BackingSpec::task(i64::try_from(tasks[1].len()).map_err(|_| P0S1Failure::RequestOverflow.to_string())?),
                   P0S2BackingSpec::arena(arena)];
        let required=self.p0_s1_setup_request(entry,profile.root_records)?.checked_add(8)
            .ok_or_else(|| P0S1Failure::RequestOverflow.to_string())?;
        // L1 (C220-04): the loop class also funds its block-transfer buffer, one
        // RuntimeValue per argument of the module's widest transfer.
        let transfer_width=if loop_plans.is_some() { Self::p0_l1_transfer_width(self.module) } else { 0 };
        let required=transfer_width.checked_mul(std::mem::size_of::<RuntimeValue>())
            .and_then(|bytes| u64::try_from(bytes).ok()).and_then(|bytes| required.checked_add(bytes))
            .ok_or_else(|| P0S1Failure::RequestOverflow.to_string())?;
        let required=scan_frames_plan.as_ref().map_or(Some(required),|plan|
            u64::try_from(plan.requested).ok().and_then(|bytes| required.checked_add(bytes)))
            .ok_or_else(|| P0S1Failure::RequestOverflow.to_string())?;
        // R2: the SCAN-only owner and disjoint backing ledger precede every
        // acquisition. Both source admission refusals remain unchanged above.
        let pending_scan_entry = if let Some(plan) = scan_frames_plan {
            let rows = source
                .scan_runtime_rows(module)
                .map_err(|e| format!("SCAN runtime rows HELD: {e}"))?;
            let realized = scan_owner::ScanRuntimeRealization::check(
                module,
                &self.ownership_report,
                &rows,
                self.limits.max_call_depth as usize,
            )
            .map_err(|e| format!("SCAN runtime owner HELD: {e}"))?;
            let association = scan_owner::check_entry_association(module, entry, realized.function,
                loop_plans.as_deref().unwrap_or(&[]))
                .map_err(|code| format!("SCAN runtime owner HELD: {code}"))?;
            let held = source.scan_held_obligations(&module.selected_target)
                .map_err(|e| format!("SCAN runtime owner HELD: {e}"))?;
            scan_owner::check_held(held).map_err(|code| format!("SCAN runtime owner HELD: {code}"))?;
            scan_owner::check_initial_arguments(module, association)
                .map_err(|code| format!("SCAN runtime owner HELD: {code}"))?;
            if [i64::try_from(tasks[0].len()).map_err(|_| P0S1Failure::RequestOverflow.to_string())?,
                i64::try_from(tasks[1].len()).map_err(|_| P0S1Failure::RequestOverflow.to_string())?, arena]
                != scan_owner::ADMITTED_LENGTHS {
                return Err("SCAN admitted domain HELD: input lengths differ from the admitted T4 profile".into());
            }
            if tasks[1][0] < 0 {
                return Err("SCAN fuel domain refused: q from task slot 1 must be non-negative".into());
            }
            let (_, environments, events, plans, captures) = self.p0_s1_reservation(entry)?;
            let roots = self
                .live_root_tokens
                .len()
                .checked_add(1)
                .ok_or_else(|| P0S1Failure::RequestOverflow.to_string())?;
            let lengths = [
                i64::try_from(tasks[0].len()).map_err(|_| P0S1Failure::RequestOverflow.to_string())?,
                i64::try_from(tasks[1].len()).map_err(|_| P0S1Failure::RequestOverflow.to_string())?,
                arena,
            ];
            let account = scan_owner::ledger(scan_owner::ScanLedgerInputs {
                module,
                realization: &realized,
                plan,
                environments,
                events,
                plans,
                captures,
                roots,
                lengths,
                entry_combined_setup: required,
            })
            .map_err(|(category, e)| format!("SCAN ledger {category:?} HELD: {e}"))?;
            account
                .fit(profile, self.limits)
                .map_err(|(category, e)| format!("SCAN fit {category:?} HELD: {e}"))?;
            #[cfg(all(test, loom_c4_m2_link))] scan_marker("R3_FIT_OK");
            Some(association)
        } else { None };
        if profile.setup_request_bytes<required { return Err(P0S1Failure::SetupBudget.to_string()); }
        P0S2PreparedBacking::source_fit(profile,&specs).map_err(|e| e.to_string())?;
        let (reserve,environments,events,plans,_)=self.p0_s1_reservation(entry)?;
        let root_count=self.live_root_tokens.len().checked_add(1).ok_or_else(|| P0S1Failure::RequestOverflow.to_string())?;
        let capture_words=match &loop_plans {
            Some(plans)=>plans.iter().map(|plan| source.closure(*plan).unwrap().scalar_representations.len()+1).sum::<usize>(),
            None=>capture.map(|plan| source.closure(plan).unwrap().scalar_representations.len()+1).unwrap_or(0),
        };
        // Local assignments are consumed by the actual reserves below. Their
        // independent source/state operands bind every covered holder before
        // acquisition. This is not a public plan format or new tariff.
        let expected_assignments=[environments,events,root_count,plans,capture_words,1,profile.root_records as usize,specs.len()];
        #[cfg(not(test))]
        let assignments=expected_assignments;
        #[cfg(test)]
        let assignments={
            let mut assigned=expected_assignments;
            if let Some(P0S2SourceFault::Assignment(category))=self.p0_s2_source_fault {
                assert!(usize::from(category)<assigned.len());
                assigned[usize::from(category)]=0;
            }
            if let Some(P0S2SourceFault::UnderstateAssignment(category))=self.p0_s2_source_fault {
                assert!(usize::from(category)<assigned.len());
                assigned[usize::from(category)]=assigned[usize::from(category)].checked_sub(1).unwrap();
            }
            assigned
        };
        if assignments!=expected_assignments {
            return Err("P0-S2 prepared covered-category assignment differs".into());
        }
        let [environments,events,root_count,plans,capture_words,status_slot,metadata_roots,backing_slots]=assignments;
        if std::mem::size_of::<Option<crate::lir::types::p0_s2::P0S2Failure>>() > status_slot*8 {
            return Err("P0-S2 fixed required status does not fit its assigned holder".into());
        }
        let preparation_profile=crate::lir::types::P0S1Profile {root_records:metadata_roots as u32,..profile};
        self.p0_s2_first_failure=None;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::AcquireAndCopy);
        // G126-END optional attribution
        let pending_scan_frames=match scan_frames_plan {
            Some(plan)=> {
                #[cfg(test)]
                let acquired=if pending_scan_entry.is_some() || matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::ScanPool {..})) {
                    self.p0_scan_pool_trace=P0ScanPoolTrace::default();
                    let fault=self.p0_s2_source_fault;
                    let trace=&mut self.p0_scan_pool_trace;
                    acquire_scan_frame_pool_observed(module,self.limits.max_call_depth as usize,
                        plan,plan.requested,&mut self.p0_s2_first_failure,
                        &mut |phase,site,identity,bytes| {
                            #[cfg(loom_c4_m2_link)]
                            if phase==0 && site==0 { scan_marker("R3_POOL_SITE0"); }
                            trace.event(phase,site,identity,bytes,fault)
                        })
                } else {
                    acquire_scan_frame_pool(module,self.limits.max_call_depth as usize,
                        plan,plan.requested,&mut self.p0_s2_first_failure)
                };
                #[cfg(not(test))]
                let acquired=acquire_scan_frame_pool(module,self.limits.max_call_depth as usize,
                    plan,plan.requested,&mut self.p0_s2_first_failure);
                Some(acquired.map_err(|_| {
                    self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                    String::new()
                })?)
            }
            None=>None,
        };
        #[cfg(test)]
        let pending_scan_frames=P0ScanLocalPoolGuard { value:pending_scan_frames, trace:local_pool };
        // All replacement backing is provisional until every acquisition and
        // capture buffer succeeds. Existing objects/payloads remain untouched.
        let mut envs=cranelift_entity::PrimaryMap::new();
        #[cfg(test)]
        {
            P0S2PrefixTrace::attempt(prefix,0,environments*std::mem::size_of::<EnvironmentObject>(),std::mem::align_of::<EnvironmentObject>());
            self.p0_s2_before_source_reserve_for_test(0)?;
        }
        envs.try_reserve_exact(environments).map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
        #[cfg(test)]
        { self.p0_s2_source_trace.secured_tables|=1; }
        #[cfg(test)]
        let mut envs={
            let identity=envs.as_values_slice().as_ptr() as usize; let usable=None;
            let guarded=P0S2Provisional::new(envs,0,prefix,identity,usable);
            self.p0_s2_after_source_reserve_for_test(0)?;
            guarded
        };
        let mut event_log=Vec::new();
        #[cfg(test)]
        {
            P0S2PrefixTrace::attempt(prefix,1,events*std::mem::size_of::<OwnershipEvent>(),std::mem::align_of::<OwnershipEvent>());
            self.p0_s2_before_source_reserve_for_test(1)?;
        }
        event_log.try_reserve_exact(events)
            .map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
        #[cfg(test)]
        { self.p0_s2_source_trace.secured_tables|=2; }
        #[cfg(test)]
        let mut event_log={
            let identity=event_log.as_ptr() as usize; let usable=Some(event_log.capacity()*std::mem::size_of::<OwnershipEvent>());
            let guarded=P0S2Provisional::new(event_log,1,prefix,identity,usable);
            self.p0_s2_after_source_reserve_for_test(1)?;
            guarded
        };
        let mut root_tokens=Vec::new();
        #[cfg(test)]
        {
            P0S2PrefixTrace::attempt(prefix,2,root_count*std::mem::size_of::<EnvironmentHandle>(),std::mem::align_of::<EnvironmentHandle>());
            self.p0_s2_before_source_reserve_for_test(2)?;
        }
        root_tokens.try_reserve_exact(root_count)
            .map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
        #[cfg(test)]
        { self.p0_s2_source_trace.secured_tables|=4; }
        #[cfg(test)]
        let mut root_tokens={
            let identity=root_tokens.as_ptr() as usize; let usable=Some(root_tokens.capacity()*std::mem::size_of::<EnvironmentHandle>());
            let guarded=P0S2Provisional::new(root_tokens,2,prefix,identity,usable);
            self.p0_s2_after_source_reserve_for_test(2)?;
            guarded
        };
        #[cfg(test)]
        {
            P0S2PrefixTrace::attempt(prefix,3,plans*std::mem::size_of::<Option<EnvironmentHandle>>(),std::mem::align_of::<Option<EnvironmentHandle>>());
            self.p0_s2_before_source_reserve_for_test(3)?;
        }
        let map=SecondaryMap::try_with_capacity(plans).map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
        #[cfg(test)]
        { self.p0_s2_source_trace.secured_tables|=8; }
        #[cfg(test)]
        let mut map={
            let identity=map.as_values_slice().as_ptr() as usize; let usable=Some(map.capacity()*std::mem::size_of::<Option<EnvironmentHandle>>());
            let guarded=P0S2Provisional::new(map,3,prefix,identity,usable);
            self.p0_s2_after_source_reserve_for_test(3)?;
            guarded
        };
        // Non-test builds mutate the reserved map itself; test builds mutate
        // the provisional guard bound above (card 0063 hotfix for E0596).
        #[cfg(not(test))]
        let mut map=map;
        map.resize(plans);
        for (key,value) in self.static_environments.iter() { if (key.as_u32() as usize)<plans { map[key]=*value; } }
        let pending=if let Some(plan)=capture {
            let c=source.closure(plan).unwrap();
            let mut words=Vec::new();
            #[cfg(test)]
            {
                P0S2PrefixTrace::attempt(prefix,4,capture_words*std::mem::size_of::<RuntimeValue>(),std::mem::align_of::<RuntimeValue>());
                self.p0_s2_before_source_reserve_for_test(4)?;
            }
            words.try_reserve_exact(capture_words)
                .map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
            #[cfg(test)]
            {
                self.p0_s2_source_trace.secured_tables|=16;
                self.p0_s2_source_trace.pending_capture=(words.as_ptr() as usize,words.capacity());
            }
            #[cfg(test)]
            let words={
                let identity=words.as_ptr() as usize; let usable=Some(words.capacity()*std::mem::size_of::<RuntimeValue>());
                let guarded=P0S2Provisional::new(words,4,prefix,identity,usable);
                self.p0_s2_after_source_reserve_for_test(4)?;
                guarded
            };
            #[cfg(not(test))]
            let pending=EnvironmentObject {site:c.site,layout:c.layout,storage:EnvironmentStorage::RcHeap,
                captures:words,strong_count:0,alive:false};
            #[cfg(test)]
            let pending=words.map(|captures| EnvironmentObject {site:c.site,layout:c.layout,storage:EnvironmentStorage::RcHeap,
                captures,strong_count:0,alive:false});
            Some(pending)
        } else { None };
        // L1: the loop class pre-creates one copy-only environment per
        // construction site, each with its exact capture words. Each word
        // buffer is observed like S2a's site 4, in its own record (ordinal k).
        let mut loop_pending=SmallVec::<[_;4]>::new();
        for (k,&plan) in loop_plans.iter().flatten().enumerate() {
            #[cfg(not(test))] let _=k; // the ordinal names only the test observer's record
            let c=source.closure(plan).unwrap();
            let count=c.scalar_representations.len()+1;
            let mut words=Vec::new();
            #[cfg(test)]
            {
                P0S2PrefixTrace::attempt(loop_words,k as u8,count*std::mem::size_of::<RuntimeValue>(),std::mem::align_of::<RuntimeValue>());
                self.p0_l1_loop_words_fault_for_test(k as u8,false)?;
            }
            words.try_reserve_exact(count)
                .map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
            #[cfg(test)]
            let words={
                let identity=words.as_ptr() as usize; let usable=Some(words.capacity()*std::mem::size_of::<RuntimeValue>());
                let guarded=P0S2Provisional::new(words,k as u8,loop_words,identity,usable);
                self.p0_l1_loop_words_fault_for_test(k as u8,true)?;
                guarded
            };
            #[cfg(not(test))]
            let pending=EnvironmentObject {site:c.site,layout:c.layout,storage:EnvironmentStorage::RcHeap,
                captures:words,strong_count:0,alive:false};
            #[cfg(test)]
            let pending=words.map(|captures| EnvironmentObject {site:c.site,layout:c.layout,storage:EnvironmentStorage::RcHeap,
                captures,strong_count:0,alive:false});
            loop_pending.push(pending);
        }
        // L1 (C220-04): one block-transfer buffer as wide as the module's widest
        // transfer, secured before entry and observed in record 4 like a word
        // buffer. No transfer grows storage after entry.
        let mut transfer=Vec::new();
        if loop_plans.is_some() {
            #[cfg(test)]
            {
                P0S2PrefixTrace::attempt(loop_words,4,transfer_width*std::mem::size_of::<RuntimeValue>(),std::mem::align_of::<RuntimeValue>());
                self.p0_l1_loop_words_fault_for_test(4,false)?;
            }
            transfer.try_reserve_exact(transfer_width)
                .map_err(|_| { self.p0_s2_first_failure=Some(P0S1Failure::Allocation.into()); String::new() })?;
        }
        #[cfg(test)]
        let transfer=if loop_plans.is_some() && transfer.capacity()!=0 {
            let identity=transfer.as_ptr() as usize; let usable=Some(transfer.capacity()*std::mem::size_of::<RuntimeValue>());
            let guarded=P0S2Provisional::new(transfer,4,loop_words,identity,usable);
            self.p0_l1_loop_words_fault_for_test(4,true)?;
            Some(guarded)
        } else { None };
        #[cfg(test)]
        let preparation=if let Some(P0S2SourceFault::Backing(fault))=self.p0_s2_source_fault {
            P0S2PreparedBacking::prepare_source_fault_for_test(preparation_profile,&specs[..backing_slots],fault,&mut self.p0_s1_metadata_allocation_trace,
                |error| self.p0_s2_source_trace.backing_metadata_cleanup_entry_failure=Some(error))
        } else {
            let fault=match self.p0_s2_source_fault {Some(P0S2SourceFault::Acquisition {site,after})=>Some((site,after)),_=>None};
            P0S2PreparedBacking::prepare_source_observed_for_test(preparation_profile,&specs[..backing_slots],fault,
                &mut self.p0_s1_metadata_allocation_trace,prefix)
        };
        #[cfg(not(test))]
        let preparation=P0S2PreparedBacking::prepare(preparation_profile,&specs[..backing_slots]);
        let mut prepared=match preparation {
            Ok(owner)=>owner,
            Err((error,receipt))=>{
                if let Some(receipt)=receipt { self.p0_s1_receipt=Some(receipt); }
                self.p0_s2_first_failure=Some(error);
                #[cfg(test)]
                self.p0_s2_source_phase_for_test(1);
                return Err(String::new());
            }
        };
        #[cfg(test)]
        if let Some(P0S2SourceFault::SavedLength(slot))=self.p0_s2_source_fault {
            prepared.source_saved_length_fault_for_test(slot);
            self.p0_s2_source_trace.consumer_reached=Some(slot);
        }
        #[cfg(all(test, loom_c4_m2_link))]
        if pending_scan_entry.is_some() { scan_marker("R3_B1"); }
        for &words in tasks {
            if let Err(error)=prepared.source_import(words) {
                self.p0_s2_first_failure.get_or_insert(error);
                #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                #[cfg(test)]
                let receipt={let mut observed=prefix.get();let r=prepared.finish_source_observed_for_test(&mut observed);prefix.set(observed);r};
                #[cfg(not(test))]
                let receipt=prepared.finish();
                self.p0_s1_receipt=Some(receipt);
                #[cfg(test)] self.p0_s2_source_phase_for_test(3);
                return Err(String::new());
            }
        }
        #[cfg(all(test, loom_c4_m2_link))]
        if pending_scan_entry.is_some() { scan_marker("R3_ACQ_END"); }
        // No fallible/growing operation after table custody commits. PrimaryMap
        // IntoIterator moves each object and its capture Vec; handles stay equal.
        #[cfg(test)]
        {
            let original=self.heap.environments.values().next().unwrap();
            self.p0_s2_source_trace.caller_capture_before=(original.captures.as_ptr() as usize,original.captures.capacity());
            self.p0_s2_source_trace.prefix=prefix.get();
            let records=&mut self.p0_s2_source_trace.predecessor_backings;
            records[0]=Self::p0_s2_baseline_record(self.heap.environments.values().as_slice().as_ptr() as usize,None,std::mem::align_of::<EnvironmentObject>());
            records[1]=Self::p0_s2_baseline_record(self.ownership_events.as_ptr() as usize,Some(self.ownership_events.capacity()*std::mem::size_of::<OwnershipEvent>()),std::mem::align_of::<OwnershipEvent>());
            records[2]=Self::p0_s2_baseline_record(self.live_root_tokens.as_ptr() as usize,Some(self.live_root_tokens.capacity()*std::mem::size_of::<EnvironmentHandle>()),std::mem::align_of::<EnvironmentHandle>());
            records[3]=Self::p0_s2_baseline_record(self.static_environments.as_values_slice().as_ptr() as usize,Some(self.static_environments.capacity()*std::mem::size_of::<Option<EnvironmentHandle>>()),std::mem::align_of::<Option<EnvironmentHandle>>());
            records[4]=Self::p0_s2_baseline_record(original.captures.as_ptr() as usize,Some(original.captures.capacity()*std::mem::size_of::<RuntimeValue>()),std::mem::align_of::<RuntimeValue>());
            self.p0_l1_loop_trace.words=loop_words.get();
        }
        for (key,value) in std::mem::take(&mut self.heap.environments) {
            assert_eq!(envs.push(value),key);
        }
        if let Some(pending)=pending {
            #[cfg(test)] let pending=pending.commit();
            envs.push(pending);
        }
        for pending in loop_pending {
            #[cfg(test)] let pending=pending.commit();
            envs.push(pending);
        }
        for value in std::mem::take(&mut self.ownership_events) { event_log.push(value); }
        for value in std::mem::take(&mut self.live_root_tokens) { root_tokens.push(value); }
        #[cfg(test)] let envs=envs.commit();
        #[cfg(test)] let event_log=event_log.commit();
        #[cfg(test)] let root_tokens=root_tokens.commit();
        #[cfg(test)] let map=map.commit();
        self.heap.environments=envs;self.ownership_events=event_log;
        self.live_root_tokens=root_tokens;self.static_environments=map;
        #[cfg(test)]
        {
            // Each old IntoIterator and old map has completed its actual Drop.
            for record in &mut self.p0_s2_source_trace.predecessor_backings[..4] {
                if record.acquired==1 {record.release_identity=record.identity;record.released=1;}
            }
            let original=self.heap.environments.values().next().unwrap();
            self.p0_s2_source_trace.caller_capture_after=(original.captures.as_ptr() as usize,original.captures.capacity());
            self.p0_s2_source_trace.source_entered=true;
        }
        self.p0_s1_receipt=None;self.p0_s2_first_failure=None;
        self.p0_s1_reserve=Some(reserve);
        self.p0_s2_prepared=Some(prepared);
        // L1 (C220-04): the transfer buffer is live for exactly this call.
        #[cfg(not(test))]
        { self.p0_l1_transfer=loop_plans.is_some().then_some(transfer); }
        #[cfg(test)]
        {
            self.p0_l1_transfer=transfer.map(|buffer| buffer.commit());
            self.p0_l1_loop_trace.transfer_identity=self.p0_l1_transfer.as_ref()
                .map_or((0,0),|buffer| (buffer.as_ptr() as usize,buffer.capacity()));
        }
        #[cfg(test)]
        let pending_scan_frames=pending_scan_frames.commit();
        self.p0_scan_frames=pending_scan_frames;
        self.p0_scan_entry=pending_scan_entry;
        #[cfg(all(test, loom_c4_m2_link))]
        if self.p0_scan_entry.is_some() { scan_marker("R3_RUN_BEGIN"); }
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::SourceCall);
        #[cfg(test)]
        crate::lir::attribution::steps(G126StepPoint::SourceEnter, self.steps);
        // G126-END optional attribution
        let mut result=self.call(entry,args);
        // G126-BEGIN optional attribution
        #[cfg(test)]
        crate::lir::attribution::steps(G126StepPoint::SourceExit, self.steps);
        #[cfg(test)]
        _g126_pass.switch(G126Phase::PreparedCleanup);
        // G126-END optional attribution
        #[cfg(all(test, loom_c4_m2_link))]
        if self.p0_scan_entry.is_some() { scan_marker("R3_RUN_END"); }
        let prepared=self.p0_s2_prepared.take().unwrap();self.p0_s1_reserve=None;
        if result.is_ok() && prepared.source_incomplete() {
            self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterUndisposedRoot);
            result=Err(String::new());
        }
        // L1 R10 (C227-01): the transfer buffer is released only after the
        // first status is fixed, like S2a's own cleanup below.
        if let Some(buffer)=self.p0_l1_transfer.take() {
            #[cfg(test)] { self.p0_l1_loop_trace.transfer_cleanup_entry_failure=self.p0_s2_first_failure; }
            #[cfg(test)] let identity=buffer.as_ptr() as usize;
            drop(buffer);
            #[cfg(test)] P0S2PrefixTrace::released_value(&mut self.p0_l1_loop_trace.words,4,identity);
        }
        // Fixed map pool release follows the fixed first status and completed
        // source/frame cleanup; it creates no logical ownership event.
        #[cfg(test)] let reread=self.scan_pool_reread();
        self.p0_scan_frames=None;
        #[cfg(test)] self.scan_pool_dropped(reread);
        self.p0_scan_entry=None;
        // Release an unused provisional environment without a logical event.
        for object in self.heap.environments.values_mut() {
            if !object.alive && object.strong_count==0 {
                #[cfg(test)] let identity=object.captures.as_ptr() as usize;
                #[cfg(test)] let had_backing=object.captures.capacity()!=0;
                drop(std::mem::take(&mut object.captures));
                // L1: an unconstructed loop-class buffer releases its own record.
                #[cfg(test)] if had_backing {
                    if let Some(k)=self.p0_l1_loop_trace.ordinal_of(identity) {
                        P0S2PrefixTrace::released_value(&mut self.p0_l1_loop_trace.words,k,identity);
                    } else {
                        P0S2PrefixTrace::released_value(&mut self.p0_s2_source_trace.prefix,4,identity);
                    }
                }
            }
        }
        #[cfg(test)]
        { self.p0_s1_receipt=Some(prepared.finish_source_observed_for_test(&mut self.p0_s2_source_trace.prefix)); }
        #[cfg(not(test))]
        { self.p0_s1_receipt=Some(prepared.finish()); }
        #[cfg(test)]
        self.p0_s2_source_phase_for_test(3);
        #[cfg(all(test, loom_c4_m2_link))]
        if pending_scan_entry.is_some() { scan_marker("R3_FINISH_END"); }
        result
    }

    #[cfg(target_pointer_width = "64")]
    fn consume_p0_s2_environment(&mut self, _function: &LirFunction,
        data: &crate::lir::inst::InstructionData, plan: ClosurePlanId, captures: &[ValueId],
        frame: &mut InterpreterFrame) -> Result<(),String> {
        #[cfg(test)]
        if let Some(P0S2SourceFault::Consumer(kind))=self.p0_s2_source_fault {
            if kind<4 {
                self.p0_s2_source_trace.consumer_reached=Some(kind);
                match kind {
                    0=>self.p0_s1_reserve.as_mut().unwrap().environments=0,
                    1=>self.p0_s1_reserve.as_mut().unwrap().capture_values=0,
                    2|3=>{
                        let slot=self.heap.environments.values_mut().find(|o|!o.alive&&o.strong_count==0).unwrap();
                        if kind==2 { slot.storage=EnvironmentStorage::Static; }
                        else {
                            let identity=slot.captures.as_ptr() as usize;
                            drop(std::mem::take(&mut slot.captures));
                            // L1: a loop-class buffer releases its own record.
                            if let Some(k)=self.p0_l1_loop_trace.ordinal_of(identity) {
                                P0S2PrefixTrace::released_value(&mut self.p0_l1_loop_trace.words,k,identity);
                            } else {
                                P0S2PrefixTrace::released_value(&mut self.p0_s2_source_trace.prefix,4,identity);
                            }
                        }
                    },
                    _=>unreachable!(),
                }
            }
        }
        let source=self.module.private_p0_s1.as_ref().unwrap();
        let c=source.closure(plan).ok_or_else(|| "prepared source construction absent".to_string())?;
        if source.copy_only_rc_layout(c.layout).is_none() || captures.len()!=c.scalar_representations.len()+1 {
            return Err("prepared source capture schema differs".into());
        }
        Self::ensure_ownership_event_capacity(&self.ownership_events,true,4)?;
        // L1: an entered loop-class failure before this construction consumes
        // its pre-created environment (F0007-02).
        #[cfg(test)]
        if self.p0_l1_loop_trace.words.attempts!=0 {
            let n=self.p0_l1_loop_trace.constructions;
            if self.p0_l1_loop_fault==Some(P0L1LoopFault::Construction(n)) {
                self.p0_l1_loop_trace.construction_cut=Some(n);
                return Err(self.p0_s2_plan_nonpass());
            }
            self.p0_l1_loop_trace.constructions+=1;
        }
        let reserve=self.p0_s1_reserve.as_ref().unwrap();
        // L1: the loop class reserves one environment per construction site;
        // S2a's fixed class reserves exactly one, so its behavior is unchanged.
        if reserve.environments==0 || reserve.capture_values<captures.len() {
            return Err(self.p0_s2_plan_nonpass());
        }
        let slot=self.heap.environments.iter().find_map(|(handle,object)|
            (!object.alive && object.strong_count==0 && object.storage==EnvironmentStorage::RcHeap
                && object.site==c.site && object.layout==c.layout
                && object.captures.is_empty() && object.captures.capacity()>=captures.len()).then_some(handle));
        let Some(slot)=slot else {return Err(self.p0_s2_plan_nonpass());};
        let object=&mut self.heap.environments[slot];
        for (index,value) in captures.iter().enumerate() {
            let value=frame.values[*value].as_ref().ok_or_else(|| "uninitialized prepared capture".to_string())?;
            let copy=match (index,value) {
                (0,RuntimeValue::Function(code)) if *code==c.function=>RuntimeValue::Function(*code),
                (n,RuntimeValue::I64(value)) if n!=0=>RuntimeValue::I64(*value),
                _=>return Err("prepared capture is not exact code/scalar data".into()),
            };
            object.captures.push(copy);
            #[cfg(test)]
            if index==0 && matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::Consumer(4))) {
                self.p0_s2_source_trace.consumer_reached=Some(4);
                return Err(self.p0_s2_plan_nonpass());
            }
        }
        #[cfg(test)]
        { self.p0_s2_source_trace.consumed_capture=(object.captures.as_ptr() as usize,object.captures.capacity()); }
        let reserve=self.p0_s1_reserve.as_mut().unwrap();
        reserve.environments-=1;reserve.capture_values-=captures.len();
        object.strong_count=1;object.alive=true;
        Self::push_ownership_event(&mut self.ownership_events,OwnershipEvent::HeapEnvironmentAllocated {site:c.site,object:slot},true)?;
        frame.values[data.results[0]]=Some(RuntimeValue::Environment(slot));
        Ok(())
    }

    #[cfg(target_pointer_width = "64")]
    fn p0_s2_plan_nonpass(&mut self) -> String {
        self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
        #[cfg(test)] self.p0_s2_source_phase_for_test(1);
        String::new()
    }

    fn check_p0_s1_profile_admission(&self) -> Result<(), String> {
        if !self
            .module
            .selected_target
            .runtime_abi_identity()
            .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
        {
            return Err("P0-S1 profile requires the exact private runtime ABI identity".into());
        }
        if self.module.private_p0_s1.is_none() {
            return Err("P0-S1 profile requires the retained private family".into());
        }
        if self.call_depth != 0 || self.private_store_active() {
            return Err("P0-S1 profile is already active".into());
        }
        Ok(())
    }

    /// Initializes only a retained private source root, under an explicit setup
    /// profile. The callable context remains an external owner for the later
    /// scalar invocation; no sequence may cross this preparation boundary.
    #[cfg(test)]
    pub(crate) fn initialize_p0_s1_root(
        &mut self,
        func_id: LirFunctionId,
        profile: crate::lir::types::P0S1Profile,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_initializer = G126Span::enter(G126Phase::Initializer);
        // G126-END optional attribution
        self.check_p0_s1_profile_admission()?;
        let source = self.module.private_p0_s1.as_ref().unwrap();
        let function = self
            .module
            .functions
            .get(func_id)
            .ok_or_else(|| "P0-S1 source initializer missing".to_string())?;
        use crate::lir::types::LirType;
        if !source.roots().contains(&func_id)
            || !function.abi_signature.params.is_empty()
            || function.abi_signature.returns.len() != 2
            || function.abi_signature.returns[0].ty != LirType::FunctionRef
            || function.abi_signature.returns[1].ty != LirType::EnvironmentRef
        {
            return Err("P0-S1 preparation requires an exact retained callable source root".into());
        }
        let previous = self.p0_s1_receipt;
        let previous_frame = self.next_frame;
        #[cfg(test)]
        let previous_traces = (
            self.p0_s1_observed_zero_words,
            self.p0_s1_metadata_allocation_trace,
            self.p0_s1_store_allocation_trace,
        );
        // G126-BEGIN optional attribution
        #[cfg(test)]
        crate::lir::attribution::steps(G126StepPoint::InitializerEnter, self.steps);
        // G126-END optional attribution
        let result = self.run_p0_s1_profile(func_id, &[], profile);
        // G126-BEGIN optional attribution
        #[cfg(test)]
        crate::lir::attribution::steps(G126StepPoint::InitializerExit, self.steps);
        // G126-END optional attribution
        if self.next_frame != previous_frame {
            self.p0_s1_initialization_receipt = self.p0_s1_receipt;
        }
        self.p0_s1_receipt = previous;
        #[cfg(test)]
        {
            self.p0_s1_observed_zero_words = previous_traces.0;
            self.p0_s1_metadata_allocation_trace = previous_traces.1;
            self.p0_s1_store_allocation_trace = previous_traces.2;
        }
        result
    }

    /// Explicit caller sizing for this Interpreter and immutable private entry.
    /// This funds requested storage, not allocator usable size or the full
    /// Interpreter baseline/peak. Source-bound analysis scratch is baseline work.
    pub(crate) fn p0_s1_setup_request(
        &self,
        entry: LirFunctionId,
        roots: u32,
    ) -> Result<u64, String> {
        let (_, environments, events, plans, captures) = self.p0_s1_reservation(entry)?;
        fn bytes<T>(count: usize) -> Result<u64, String> {
            let layout = std::alloc::Layout::array::<T>(count)
                .map_err(|_| "P0-S1 checked Interpreter reserve overflow".to_string())?;
            u64::try_from(layout.size())
                .map_err(|_| "P0-S1 checked Interpreter reserve overflow".to_string())
        }
        let mut required =
            crate::lir::types::P0S1Profile::setup_request(roots).map_err(|e| e.to_string())?;
        for amount in [
            bytes::<EnvironmentObject>(environments)?,
            bytes::<OwnershipEvent>(events)?,
            bytes::<Option<EnvironmentHandle>>(plans)?,
            bytes::<RuntimeValue>(captures)?,
            bytes::<EnvironmentHandle>(
                self.live_root_tokens
                    .len()
                    .checked_add(1)
                    .ok_or_else(|| "P0-S1 checked root-token reserve overflow".to_string())?,
            )?,
        ] {
            required = required
                .checked_add(amount)
                .ok_or_else(|| "P0-S1 checked Interpreter setup extent overflow".to_string())?;
        }
        Ok(required)
    }

    fn p0_s1_reservation(
        &self,
        entry: LirFunctionId,
    ) -> Result<(PrivateInterpreterReserve, usize, usize, usize, usize), String> {
        let source = self
            .module
            .private_p0_s1
            .as_ref()
            .ok_or_else(|| "P0-S1 reserve requires the retained private family".to_string())?;
        let bound = source
            .interpreter_bound(entry)
            .map_err(|e| format!("{e:#}"))?;
        let environments = self
            .heap
            .environments
            .len()
            .checked_add(bound.environments)
            .ok_or_else(|| "P0-S1 environment-table reserve overflow".to_string())?;
        u32::try_from(environments)
            .map_err(|_| "P0-S1 environment-handle extent overflow".to_string())?;
        // Private source emits copy-only environments without retain instructions:
        // allocation + release + DropBegin + destruction is four events. Existing
        // external RC owners receive three final-release slots, also before entry.
        let releases = self
            .heap
            .environments
            .values()
            .filter(|environment| {
                environment.alive && environment.storage == EnvironmentStorage::RcHeap
            })
            .count();
        let events = bound
            .environments
            .checked_mul(4)
            .and_then(|n| releases.checked_mul(3).and_then(|r| n.checked_add(r)))
            .and_then(|n| self.ownership_events.len().checked_add(n))
            .ok_or_else(|| "P0-S1 event reserve overflow".to_string())?;
        let plans = source
            .environment_plan_slots()
            .map_err(|e| format!("{e:#}"))?
            .max(4);
        Ok((
            PrivateInterpreterReserve {
                environments: bound.environments,
                capture_values: bound.capture_values,
                requires_prepared_s2: bound.requires_prepared_s2,
            },
            environments,
            events,
            plans,
            bound.capture_values,
        ))
    }

    fn reserve_p0_s1_storage(
        &mut self,
        entry: LirFunctionId,
    ) -> Result<PrivateInterpreterReserve, String> {
        let (bound, _, events, plans, _) = self.p0_s1_reservation(entry)?;
        if bound.requires_prepared_s2 {
            // Reuse the already-required source/candidate traversal, not a new
            // validation pass on S1. No reserve, receipt reset or effect precedes
            // this refusal for a reachable S2 operation.
            return Err("P0-S2 HELD: prepared source plan requires the dedicated S2 entrance".into());
        }
        // Precharged whole requested extents include old/new overlap; old tables
        // remain in the separately named external Interpreter baseline. Reserve
        // exact future insertions once, not an amortized growth during cleanup.
        self.heap
            .environments
            .try_reserve_exact(bound.environments)
            .map_err(|_| "P0-S1 environment-table allocation failed".to_string())?;
        self.ownership_events
            .try_reserve_exact(events - self.ownership_events.len())
            .map_err(|_| "P0-S1 event-reserve allocation failed".to_string())?;
        self.live_root_tokens
            .try_reserve_exact(1)
            .map_err(|_| "P0-S1 root-token allocation failed".to_string())?;
        let mut table = SecondaryMap::try_with_capacity(plans)
            .map_err(|_| "P0-S1 static-context allocation failed".to_string())?;
        table.resize(plans);
        for (plan, handle) in self.static_environments.iter() {
            table[plan] = *handle;
        }
        self.static_environments = table;
        Ok(bound)
    }

    fn run_p0_s1_profile(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // Complete profile admission before replacing the last invocation's
        // receipt/traces. Source-bound analysis scratch remains baseline work.
        // Buffer/arena allocation faults describe a new admitted attempt; their
        // full request/peak/diagnostic account remains separately reviewable.
        let required = self.p0_s1_setup_request(func_id, profile.root_records)?;
        if profile.setup_request_bytes < required {
            return Err(crate::lir::types::P0S1Failure::SetupBudget.to_string());
        }
        if profile.terminal_records < profile.root_records {
            return Err(crate::lir::types::P0S1Failure::TerminalBudget.to_string());
        }
        let reserve = self.reserve_p0_s1_storage(func_id)?;
        self.p0_s1_receipt = None;
        #[cfg(test)]
        {
            self.p0_s1_observed_zero_words = 0;
            self.p0_s1_metadata_allocation_trace = Default::default();
            self.p0_s1_store_allocation_trace = None;
        }
        #[cfg(not(test))]
        let store = crate::lir::types::P0S1Store::new(profile).map_err(|e| e.to_string())?;
        #[cfg(test)]
        let store = crate::lir::types::P0S1Store::new_with_allocation_fault_for_test(
            profile,
            self.p0_s1_allocation_fault.take(),
            &mut self.p0_s1_metadata_allocation_trace,
        )
        .map_err(|e| e.to_string())?;
        self.p0_s1_reserve = Some(reserve);
        self.p0_s1 = Some(store);
        let mut result = self.call(func_id, args);
        self.p0_s1_reserve = None;
        let store = self.p0_s1.take().expect("invocation owns its P0-S1 arena");
        if result.is_ok() && store.live_roots() != 0 {
            result = Err("P0-S1 successful invocation retained an undisposed root".into());
        }
        #[cfg(test)]
        let store = {
            let mut store = store;
            // The already owned finite arena discharges first; the diagnostic
            // snapshot is not used to select or reconstruct any release.
            store.discharge_all();
            self.p0_s1_store_allocation_trace = Some(store.allocation_trace_for_test());
            store
        };
        self.p0_s1_receipt = Some(store.finish());
        result
    }



    // Diagnostic reads only: neither helper reserves, funds, publishes nor
    // acquires a private object or execution authority.
    #[cfg(test)]
    pub(crate) fn p0_s1_event_reservation_for_test(
        &self,
        entry: LirFunctionId,
    ) -> Result<usize, String> {
        self.p0_s1_reservation(entry)
            .map(|(_, _, events, _, _)| events)
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_check_event_capacity_for_test(
        &self,
        additional: usize,
    ) -> Result<(), String> {
        Self::ensure_ownership_event_capacity(
            &self.ownership_events,
            self.module.private_p0_s1.is_some(),
            additional,
        )
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_entry_state_for_test(&self) -> (u64, u32, u32, usize, usize, usize) {
        (
            self.steps,
            self.next_frame,
            self.call_depth,
            self.heap.environments.len(),
            self.ownership_events.len(),
            self.live_root_tokens.len(),
        )
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_first_failure_for_test(&self) -> Option<crate::lir::types::p0_s2::P0S2Failure> {
        self.p0_s2_first_failure
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_zero_normal_allowance_for_test(&mut self) {
        // Zero remaining ordinary steps is an independent selected boundary.
        // It supplies no source fuel or protected-cleanup credit.
        self.limits.max_steps = self.steps;
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_source_fault_for_test(&mut self, fault: Option<P0S2SourceFault>) {
        self.p0_s2_source_fault=fault;
        self.p0_s2_source_trace=P0S2SourceTrace::default();
        self.p0_s1_metadata_allocation_trace=Default::default();
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_source_trace_for_test(&self) -> P0S2SourceTrace {
        self.p0_s2_source_trace
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_root_token_population_for_test(&mut self, count: usize) {
        assert!(count<=2);
        let handle=self.heap.environments.keys().next().unwrap();
        self.live_root_tokens.clear();
        for _ in 0..count { self.live_root_tokens.push(handle); }
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_depth_one_for_test(&mut self) { self.limits.max_call_depth=1; }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_fault_is_armed_for_test(&self) -> bool { self.p0_s2_source_fault.is_some() }

    #[cfg(all(test,target_pointer_width="64"))]
    fn p0_s2_release_environment_observed_for_test(&mut self,handle:EnvironmentHandle) -> Result<(),String> {
        let object=&self.heap.environments[handle];
        let before=(object.captures.as_ptr() as usize,object.captures.capacity());
        let result=self.release_handle(handle); // unchanged S1/ordinary actual RC consumer
        let object=&self.heap.environments[handle];
        if result.is_ok() && !object.alive && object.captures.capacity()==0 && before.1!=0 {
            let record=&self.p0_s2_source_trace.prefix.records[4];
            if record.released==0 && record.identity==before.0 {
                assert_eq!(record.usable_bytes,Some(before.1*std::mem::size_of::<RuntimeValue>()));
                P0S2PrefixTrace::released_value(&mut self.p0_s2_source_trace.prefix,4,before.0);
            } else if let Some(k)=self.p0_l1_loop_trace.ordinal_of(before.0) {
                // L1: a constructed loop-class environment's words.
                assert_eq!(self.p0_l1_loop_trace.words.records[usize::from(k)].usable_bytes,Some(before.1*std::mem::size_of::<RuntimeValue>()));
                P0S2PrefixTrace::released_value(&mut self.p0_l1_loop_trace.words,k,before.0);
            }
        }
        result
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_l1_loop_fault_for_test(&mut self, fault: Option<P0L1LoopFault>) {
        self.p0_l1_loop_fault=fault;
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_l1_loop_trace_for_test(&self) -> P0L1LoopWordTrace {
        self.p0_l1_loop_trace
    }

    /// L1: the loop class's word-reservation fault hook, the same shape as
    /// S2a's before/after acquisition hooks. Site 4 is the transfer buffer.
    #[cfg(all(test, target_pointer_width = "64"))]
    fn p0_l1_loop_words_fault_for_test(&mut self, site: u8, after: bool) -> Result<(),String> {
        assert!(site<5);
        if self.p0_l1_loop_fault==Some(P0L1LoopFault::Words {site,after}) {
            self.p0_s2_first_failure.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into());
            self.p0_s2_source_phase_for_test(1);
            return Err(String::new());
        }
        Ok(())
    }

    /// L1 (C220-04): the widest block transfer (the arguments of one Jump,
    /// Branch arm or Switch arm) in the module.
    #[cfg(target_pointer_width = "64")]
    #[cfg_attr(not(test), allow(dead_code))] // the S2 prepared route has no non-test caller yet
    fn p0_l1_transfer_width(module: &LirModule) -> usize {
        module.functions.values().flat_map(|function| function.blocks.values())
            .filter_map(|block| block.terminator.as_ref())
            .map(|terminator| match &terminator.operation {
                Terminator::Jump {args,..}=>args.len(),
                Terminator::Branch {then_args,else_args,..}=>then_args.len().max(else_args.len()),
                Terminator::Switch {arms,default_args,..}=>
                    arms.iter().map(|arm| arm.args.len()).fold(default_args.len(),usize::max),
                _=>0,
            })
            .max().unwrap_or(0)
    }

    /// L1 (C220-04): inside the loop prepared class each block transfer moves
    /// through the buffer secured before entry, so no transfer grows storage
    /// after entry; a wider one refuses. Elsewhere this is `None` and the
    /// ordinary transfer runs unchanged.
    #[cfg(target_pointer_width = "64")]
    fn p0_l1_transfer_args(&mut self, target_params: &[ValueId], args: &[ValueId],
        frame: &mut InterpreterFrame) -> Option<Result<(),String>> {
        let mut buffer=self.p0_l1_transfer.take()?;
        #[cfg(test)]
        {
            self.p0_l1_loop_trace.transfers+=1;
            if (buffer.as_ptr() as usize,buffer.capacity())!=self.p0_l1_loop_trace.transfer_identity {
                self.p0_l1_loop_trace.transfer_regrowths+=1;
            }
        }
        let result=if args.len()>buffer.capacity() { Err(self.p0_s2_plan_nonpass()) } else {
            let mut moved=Ok(());
            for arg in args {
                match frame.values[*arg].clone() {
                    Some(value)=>buffer.push(value),
                    None=>{ moved=Err("Uninitialized jump arg".to_string()); break; }
                }
            }
            if moved.is_ok() {
                for (param,value) in target_params.iter().zip(buffer.drain(..)) { frame.values[*param]=Some(value); }
            }
            buffer.clear();
            moved
        };
        self.p0_l1_transfer=Some(buffer);
        Some(result)
    }

    #[cfg(all(test,target_pointer_width="64"))]
    pub(crate) fn p0_s2_release_root_observed_for_test(&mut self,value:&RuntimeValue) -> Result<(),String> {
        let RuntimeValue::Environment(handle)=value else {return Err("source packet caller is not an environment".into());};
        let before=&self.heap.environments[*handle];
        let identity=before.captures.as_ptr() as usize;let capacity=before.captures.capacity();
        let result=self.release_root(value); // original caller final-release API
        let after=&self.heap.environments[*handle];
        if result.is_ok() && !after.alive && after.captures.capacity()==0 && capacity!=0 {
            let record=&mut self.p0_s2_source_trace.predecessor_backings[4];
            assert_eq!(record.identity,identity);assert_eq!(record.released,0);
            assert_eq!(record.usable_bytes,Some(capacity*std::mem::size_of::<RuntimeValue>()));
            record.release_identity=identity;record.released=1;
        }
        result
    }

    #[cfg(all(test, target_pointer_width="64"))]
    pub(crate) fn p0_s2_observer_fixed_request_for_test() -> usize {
        4*std::mem::size_of::<P0S2PrefixTrace>()+3*std::mem::size_of::<P0S2SourceTrace>()
            +2*std::mem::size_of::<P0S2FinalReleasePacket>()+64*std::mem::size_of::<usize>()
    }

    /// L1 R7 (F0009-02): the fixed observer the loop class adds, counted as
    /// S2a counts its own simultaneous copies: the loop-word prefix Cell and one
    /// transient copy of it, the retained `P0L1LoopWordTrace` and the copy
    /// returned to the harness. Test baseline, never program storage.
    #[cfg(all(test, target_pointer_width="64"))]
    pub(crate) fn p0_l1_observer_fixed_request_for_test() -> usize {
        2*std::mem::size_of::<P0S2PrefixTrace>()+2*std::mem::size_of::<P0L1LoopWordTrace>()
    }

    #[cfg(all(test, target_pointer_width="64"))]
    fn p0_s2_baseline_record(identity: usize, usable: Option<usize>, alignment: usize) -> P0S2PrefixRecord {
        P0S2PrefixRecord {identity,requested_bytes:usable.unwrap_or(0),request_known:usable.is_some(),usable_bytes:usable,alignment,
            acquired:u8::from(usable!=Some(0)),..Default::default()}
    }

    #[cfg(all(test, target_pointer_width="64"))]
    pub(crate) fn p0_s2_dispose_observed_for_test(self, packet: &mut P0S2FinalReleasePacket) {
        assert!(self.p0_s2_prepared.is_none());assert!(self.p0_s2_source_trace.source_entered);
        assert!(self.heap.environments.values().all(|o|!o.alive&&o.captures.capacity()==0));
        assert!(self.live_root_tokens.is_empty());assert!(self.finish().is_ok());
        let mut trace=self.p0_s2_source_trace;
        let identities=[self.heap.environments.values().as_slice().as_ptr() as usize,
            self.ownership_events.as_ptr() as usize,self.live_root_tokens.as_ptr() as usize,
            self.static_environments.as_values_slice().as_ptr() as usize];
        let usable=[None,Some(self.ownership_events.capacity()*std::mem::size_of::<OwnershipEvent>()),
            Some(self.live_root_tokens.capacity()*std::mem::size_of::<EnvironmentHandle>()),
            Some(self.static_environments.capacity()*std::mem::size_of::<Option<EnvironmentHandle>>())];
        for (site,identity) in identities.into_iter().enumerate() {
            assert_eq!(usable[site],trace.prefix.records[site].usable_bytes);
            assert_eq!(identity,trace.prefix.records[site].identity);
            assert_eq!(trace.prefix.records[site].released,0);
        }
        // Every actual persistent field and all remaining ordinary baseline
        // objects are destroyed here, before the externally retained receipt.
        drop(self);
        for (site,identity) in identities.into_iter().enumerate() {
            P0S2PrefixTrace::released_value(&mut trace.prefix,site as u8,identity);
        }
        packet.final_trace=trace;packet.disposed=true;
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    fn p0_s2_cut_before_step_for_test(&mut self, function: LirFunctionId, instruction: Option<InstId>) {
        if self.p0_s2_prepared.is_none() {return;}
        if let Some(P0S2SourceFault::BeforeStep {function:wanted,instruction:at})=self.p0_s2_source_fault
            && wanted==function && at==instruction {
            self.limits.max_steps=self.steps;
            self.p0_s2_source_fault=None;
            self.p0_s2_source_trace.step_cut_reached=Some((function,instruction));
        }
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    fn p0_s2_cut_after_instruction_for_test(&mut self, function: LirFunctionId, operation: &Instruction) {
        if self.p0_s2_prepared.is_none() {return;}
        let Some(P0S2SourceFault::AfterOwningInstruction(cut))=self.p0_s2_source_fault else {return;};
        let reached=match cut {
            0=>matches!(operation,Instruction::P0S2 {operation:crate::lir::types::P0S2Operation::Write,..}),
            1=>matches!(operation,Instruction::MakeEnvironment {..}),
            2=>self.p0_s2_source_trace.helper==Some(function)
                && matches!(operation,Instruction::P0S2 {operation:crate::lir::types::P0S2Operation::ReadTask|crate::lir::types::P0S2Operation::Read,..}),
            _=>panic!("unknown source cut"),
        };
        if reached {
            self.limits.max_steps=self.steps;
            self.p0_s2_source_fault=None;
            self.p0_s2_source_trace.cut_reached=Some(cut);
        }
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    fn p0_s2_source_phase_for_test(&mut self, phase: u8) {
        let trace=&mut self.p0_s2_source_trace;
        assert!(usize::from(trace.phase_count)<trace.phases.len(),"source observer is full");
        trace.phases[usize::from(trace.phase_count)]=phase;
        trace.phase_count+=1;
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    fn p0_s2_before_source_reserve_for_test(&mut self, site: u8) -> Result<(),String> {
        assert!(site<5);
        self.p0_s2_source_trace.reserve_attempts|=1<<site;
        if matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::Reserve(at)) if at==site)
            || matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::Acquisition {site:at,after:false}) if at==site) {
            self.p0_s2_first_failure.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into());
            self.p0_s2_source_phase_for_test(1);
            return Err(String::new());
        }
        Ok(())
    }


    #[cfg(all(test, target_pointer_width = "64"))]
    fn p0_s2_after_source_reserve_for_test(&mut self, site: u8) -> Result<(),String> {
        if matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::Acquisition {site:at,after:true}) if at==site) {
            self.p0_s2_first_failure.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into());
            self.p0_s2_source_phase_for_test(1);
            return Err(String::new());
        }
        Ok(())
    }

    /// Seed the existing diagnostic slot with the real completed initializer's
    /// receipt. This is not a new semantic owner, budget or fabricated record.
    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_prior_initializer_receipt_for_test(&mut self) {
        self.p0_s1_receipt=Some(self.p0_s1_initialization_receipt.unwrap());
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    pub(crate) fn p0_s2_root_token_identity_for_test(&mut self, handle: EnvironmentHandle) {
        assert_eq!(self.live_root_tokens.len(),1); self.live_root_tokens[0]=handle;
    }

    pub fn p0_s1_receipt(&self) -> Option<crate::lir::types::P0S1Receipt> {
        self.p0_s1_receipt
    }

    #[cfg(test)]
    pub(crate) fn execute_with_p0_s1_allocation_fault_for_test(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
        profile: crate::lir::types::P0S1Profile,
        fault: crate::lir::types::P0S1AllocationFault,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        if self.p0_s1_allocation_fault.is_some() {
            return Err("P0-S1 allocation fault is already selected".into());
        }
        self.p0_s1_allocation_fault = Some(fault);
        let result = self.execute_with_p0_s1_profile(func_id, args, profile);
        // A refusal before arena construction must not arm a later invocation.
        self.p0_s1_allocation_fault = None;
        result
    }



    #[cfg(test)]
    pub(crate) fn p0_s1_observed_zero_words_for_test(&self) -> u64 {
        self.p0_s1_observed_zero_words
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_metadata_allocation_trace_for_test(
        &self,
    ) -> crate::lir::types::P0S1MetadataAllocationTrace {
        self.p0_s1_metadata_allocation_trace
    }

    #[cfg(test)]
    pub(crate) fn p0_s1_store_allocation_trace_for_test(
        &self,
    ) -> Option<crate::lir::types::P0S1StoreAllocationTrace> {
        self.p0_s1_store_allocation_trace
    }

    fn call_frame(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        let function = self
            .module
            .functions
            .get(func_id)
            .clone()
            .ok_or_else(|| format!("Function {} not found", func_id))?;

        if matches!(
            function.origin,
            crate::lir::function::FunctionOrigin::DropGlue { .. }
                | crate::lir::function::FunctionOrigin::SumDropGlue { .. }
                | crate::lir::function::FunctionOrigin::DictionaryDropGlue { .. }
                | crate::lir::function::FunctionOrigin::RuntimeShim
        ) {
            return Err(format!(
                "InterpreterPhysicalRuntimeFunction: {} is governed by the runtime cleanup oracle",
                function.name
            ));
        }

        if args.len() != function.abi_signature.params.len() {
            return Err(format!(
                "ABI mismatch: expected {} args, got {}",
                function.abi_signature.params.len(),
                args.len()
            ));
        }

        let frame_id = FrameId::from_u32(self.next_frame);
        self.next_frame += 1;
        #[cfg(target_pointer_width = "64")]
        let mut frame = if let Some(pool) = self.p0_scan_frames.as_mut() {
            #[cfg(test)] if matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::CalleeLease))
                && self.p0_scan_entry.is_some_and(|entry|entry.scan==func_id) {
                self.p0_s2_source_fault.take();
                return Err(self.scan_buffer_nonpass());
            }
            pool.take(self.call_depth as usize, frame_id, func_id, function)
                .map_err(|_| { self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass); String::new() })?
        } else { InterpreterFrame::new(frame_id, func_id) };
        #[cfg(not(target_pointer_width = "64"))]
        let mut frame = InterpreterFrame::new(frame_id, func_id);

        let entry_block = function
            .entry_block
            .clone()
            .ok_or_else(|| "Function has no entry block".to_string())?;
        let entry_params = &function.blocks[entry_block].params;

        for (param, arg) in entry_params.iter().zip(args.iter()) {
            frame.values[*param] = Some(arg.clone());
        }

        let mut scan_cleanup_completed = false;
        let result = self.execute_block(function, entry_block, &mut frame, &mut scan_cleanup_completed);
        // A scalar P0 invocation has no pre-entry sequence disposition to
        // restore. Only the root frame ends this arena on terminal failure;
        // nested exact failure-site cleanups run first. No ordinary fuel is used.
        if result.is_err()
            && self.call_depth == 1
            && let Some(store) = self.p0_s1.as_mut()
        {
            store.discharge_all();
        }
        #[cfg(target_pointer_width = "64")]
        if result.is_err() && self.call_depth == 1 {
            if let Some(store)=self.p0_s2_prepared.as_mut() {
                #[cfg(test)] store.source_discharge_observed_for_test(&mut self.p0_s2_source_trace.prefix);
                #[cfg(not(test))] store.source_discharge();
            }
        }
        let stack_cleanup=(|| {
            for (_, handle) in frame.stack_environments.iter() {
                if let Some(handle) = handle { self.expire_stack_environment(*handle)?; }
            }
            Ok::<(),String>(())
        })();
        #[cfg(target_pointer_width = "64")]
        if self.p0_scan_frames.is_some() {
            self.scan_recycle_frame(self.call_depth as usize, result.is_err(), scan_cleanup_completed, frame)?;
        }
        stack_cleanup?;
        result
    }

    // A private event vector is prepaid before entry. Never let a push grow
    // it, including final host root disposal after the private call returns.
    fn ensure_ownership_event_capacity(
        events: &Vec<OwnershipEvent>,
        private: bool,
        additional: usize,
    ) -> Result<(), String> {
        if private && additional > events.capacity() - events.len() {
            return Err("P0-S1 ownership event reserve exhausted".into());
        }
        Ok(())
    }

    fn push_ownership_event(
        events: &mut Vec<OwnershipEvent>,
        event: OwnershipEvent,
        private: bool,
    ) -> Result<(), String> {
        Self::ensure_ownership_event_capacity(events, private, 1)?;
        events.push(event);
        Ok(())
    }

    fn expire_stack_environment(&mut self, handle: EnvironmentHandle) -> Result<(), String> {
        if let Some(environment) = self.heap.environments.get_mut(handle)
            && matches!(environment.storage, EnvironmentStorage::Stack { .. })
            && environment.alive
        {
            let (site, slot) = match environment.storage {
                EnvironmentStorage::Stack { slot, .. } => (environment.site, slot),
                _ => unreachable!(),
            };
            Self::ensure_ownership_event_capacity(
                &self.ownership_events,
                self.module.private_p0_s1.is_some(),
                1,
            )?;
            environment.alive = false;
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::StackEnvironmentInvalidated { site, slot },
                self.module.private_p0_s1.is_some(),
            )?;
        }
        Ok(())
    }

    pub fn release_root(&mut self, value: &RuntimeValue) -> Result<(), String> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_release = G126Span::enter(G126Phase::RootRelease);
        // G126-END optional attribution
        let RuntimeValue::Environment(handle) = value else {
            return Err("only managed environment results can be released as roots".into());
        };
        let position = self
            .live_root_tokens
            .iter()
            .position(|candidate| candidate == handle)
            .ok_or_else(|| format!("environment {handle:?} is not a live root token"))?;
        if self.module.private_p0_s1.is_some() {
            // A refused release must retain the caller's root token and RC state.
            self.release_handle(*handle)?;
            self.live_root_tokens.remove(position);
            return Ok(());
        }
        self.live_root_tokens.remove(position);
        self.release_handle(*handle)
    }

    pub fn is_live_root(&self, value: &RuntimeValue) -> bool {
        matches!(value, RuntimeValue::Environment(handle) if self.live_root_tokens.contains(handle))
    }

    pub fn ownership_summary(&self) -> OwnershipSummary {
        let live_heap_objects = self
            .heap
            .environments
            .values()
            .filter(|environment| {
                environment.alive && environment.storage == EnvironmentStorage::RcHeap
            })
            .count();
        OwnershipSummary {
            live_heap_objects,
            total_allocations: self
                .ownership_events
                .iter()
                .filter(|event| matches!(event, OwnershipEvent::HeapEnvironmentAllocated { .. }))
                .count(),
            total_destructions: self
                .ownership_events
                .iter()
                .filter(|event| matches!(event, OwnershipEvent::EnvironmentDestroyed { .. }))
                .count(),
            live_root_tokens: self.live_root_tokens.len(),
        }
    }

    pub fn finish(&self) -> Result<OwnershipSummary, FinishError> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_finish = G126Span::enter(G126Phase::Finish);
        // G126-END optional attribution
        if !self.live_root_tokens.is_empty() {
            return Err(FinishError::LiveRootTokens(self.live_root_tokens.clone()));
        }
        let leaked = self
            .heap
            .environments
            .iter()
            .filter_map(|(handle, environment)| {
                (environment.alive && environment.storage == EnvironmentStorage::RcHeap)
                    .then_some(handle)
            })
            .collect::<Vec<_>>();
        if !leaked.is_empty() {
            return Err(FinishError::LeakedHeapObjects(leaked));
        }
        let dangling_stack = self
            .heap
            .environments
            .iter()
            .filter_map(|(handle, environment)| {
                (environment.alive
                    && matches!(environment.storage, EnvironmentStorage::Stack { .. }))
                .then_some(handle)
            })
            .collect::<Vec<_>>();
        if !dangling_stack.is_empty() {
            return Err(FinishError::DanglingStackReferences(dangling_stack));
        }
        Ok(self.ownership_summary())
    }

    fn environment_capture_index(
        &self,
        environment: &EnvironmentObject,
        logical_capture: u16,
    ) -> Result<usize, String> {
        if logical_capture == 0 || self.module.private_p0_s1.is_some() {
            // Private executable LIR has no ordinary ClosurePlanning records:
            // its source-admitted runtime_fields already name material slots.
            // Keep that route; the caller still uses checked vector access.
            return Ok(usize::from(logical_capture));
        }
        let planning = &self.module.closure_planning;
        let mut plans = planning
            .plans
            .iter()
            .filter(|(_, plan)| plan.site == environment.site && plan.layout == environment.layout);
        let (plan_id, plan) = plans
            .next()
            .ok_or_else(|| "environment capture has no construction plan".to_string())?;
        if plans.next().is_some() {
            return Err("environment capture has ambiguous construction plans".into());
        }
        let schema = planning
            .schema_by_plan
            .get(plan_id)
            .copied()
            .flatten()
            .and_then(|schema| planning.environment_schemas.get(schema))
            .ok_or_else(|| "environment capture has no helper schema".to_string())?;
        let mut resolved = None;
        for field in schema
            .fields
            .iter()
            .filter(|field| field.logical_capture == logical_capture)
        {
            let position = plan
                .captures
                .iter()
                .filter(|capture| !capture.components.is_empty())
                .position(|capture| {
                    capture.binder == field.binder
                        && capture.components.iter().any(|component| {
                            component.field == field.field
                                && component.source_component == field.source_component
                        })
                })
                .map(|position| position + 1)
                .ok_or_else(|| {
                    format!("logical capture {logical_capture} has no material plan position")
                })?;
            if resolved.is_some_and(|previous| previous != position) {
                return Err(format!(
                    "logical capture {logical_capture} maps to multiple material positions"
                ));
            }
            resolved = Some(position);
        }
        resolved.ok_or_else(|| format!("logical capture {logical_capture} is elided or unmapped"))
    }

    fn release_handle(&mut self, handle: EnvironmentHandle) -> Result<(), String> {
        if let Some(source) = &self.module.private_p0_s1 {
            let environment = self
                .heap
                .environments
                .get_mut(handle)
                .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
            match environment.storage {
                EnvironmentStorage::Static => return Ok(()),
                EnvironmentStorage::Stack { .. } => {
                    return Err("borrowed stack environments cannot be released".into());
                }
                EnvironmentStorage::RcHeap => {}
            }
            // The owned source plan, already replayed at validation, authorizes
            // copied scalar/Unit payloads. A physical layout alone does not.
            let closure = source
                .copy_only_rc_layout(environment.layout)
                .ok_or_else(|| {
                    "private RC release has no copy-only source authority".to_string()
                })?;
            if !environment.alive || environment.strong_count == 0 {
                return Err("Environment released after destruction".into());
            }
            if environment.captures.len() != closure.scalar_representations.len() + 1
                || !matches!(environment.captures.first(), Some(RuntimeValue::Function(code)) if *code == closure.function)
                || environment
                    .captures
                    .iter()
                    .skip(1)
                    .any(|v| !matches!(v, RuntimeValue::I64(_)))
            {
                return Err("private RC release payload differs from its source plan".into());
            }
            // Check the complete release event batch before changing RC state.
            Self::ensure_ownership_event_capacity(
                &self.ownership_events,
                true,
                if environment.strong_count == 1 { 3 } else { 1 },
            )?;
            environment.strong_count -= 1;
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::Released { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
            if environment.strong_count == 0 {
                environment.alive = false;
                // Transfer and drop the actual Vec; no cleanup clone or retained
                // capture buffer remains in this destroyed diagnostic record.
                drop(std::mem::take(&mut environment.captures));
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::DropBegin { object: handle },
                    self.module.private_p0_s1.is_some(),
                )?;
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::EnvironmentDestroyed { object: handle },
                    self.module.private_p0_s1.is_some(),
                )?;
            }
            return Ok(());
        }
        // Resolve the complete direct drop replay while the parent is still
        // live. A missing logical capture or invalid material slot cannot leave
        // a half-destroyed parent or cause an indexing panic.
        let (reached_zero, releases) = {
            let environment = self
                .heap
                .environments
                .get(handle)
                .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
            match environment.storage {
                EnvironmentStorage::Static => return Ok(()),
                EnvironmentStorage::Stack { .. } => {
                    return Err("borrowed stack environments cannot be released".into());
                }
                EnvironmentStorage::RcHeap => {}
            }
            if !environment.alive || environment.strong_count == 0 {
                return Err("Environment released after destruction".into());
            }
            let reached_zero = environment.strong_count == 1;
            let mut releases = Vec::new();
            if reached_zero {
                if let Some(plan) = self.module.closure_planning.drop_plan(environment.layout) {
                    for action in &plan.actions {
                        match action {
                            crate::lir::types::DropAction::ReleaseField { field } => {
                                let planning = &self.module.closure_planning;
                                let logical = planning
                                    .plans
                                    .iter()
                                    .find(|(_, plan)| {
                                        plan.site == environment.site
                                            && plan.layout == environment.layout
                                    })
                                    .and_then(|(id, _)| {
                                        planning.schema_by_plan.get(id).copied().flatten()
                                    })
                                    .and_then(|id| planning.environment_schemas.get(id))
                                    .and_then(|schema| {
                                        schema.fields.iter().find(|entry| entry.field == *field)
                                    })
                                    .map(|entry| entry.logical_capture)
                                    .ok_or_else(|| {
                                        format!(
                                            "drop field {} has no logical capture",
                                            field.as_u32()
                                        )
                                    })?;
                                let runtime_index =
                                    self.environment_capture_index(environment, logical)?;
                                let value = environment
                                    .captures
                                    .get(runtime_index)
                                    .ok_or_else(|| format!(
                                        "drop plan field {} is absent from environment {handle:?}",
                                        field.as_u32()
                                    ))?;
                                let RuntimeValue::Environment(child) = value else {
                                    return Err(format!(
                                        "drop plan field {} is not a managed environment",
                                        field.as_u32()
                                    ));
                                };
                                releases.push((*field, *child));
                            }
                        }
                    }
                }
            }
            (reached_zero, releases)
        };
        let environment = &mut self.heap.environments[handle];
        environment.strong_count -= 1;
        if reached_zero {
            environment.alive = false;
        }
        Self::push_ownership_event(
            &mut self.ownership_events,
            OwnershipEvent::Released { object: handle },
            self.module.private_p0_s1.is_some(),
        )?;
        if reached_zero {
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::DropBegin { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
            for (field, child) in releases {
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::ReleaseField {
                        parent: handle,
                        field,
                        child,
                    },
                    self.module.private_p0_s1.is_some(),
                )?;
                self.release_handle(child)?;
            }
            Self::push_ownership_event(
                &mut self.ownership_events,
                OwnershipEvent::EnvironmentDestroyed { object: handle },
                self.module.private_p0_s1.is_some(),
            )?;
        }
        Ok(())
    }

    /// R16: SCAN block transport owns the complete checked SSA/atom batch.
    /// Every refusal precedes movement and returns the secured scratch buffer.
    #[cfg(target_pointer_width = "64")]
    fn scan_edge_transfer(&mut self, function: &LirFunction,
        edge: crate::lir::provenance::CfgEdgeId, target: BlockId, args: &[ValueId],
        frame: &mut InterpreterFrame) -> Option<Result<(), String>>
    {
        self.p0_scan_frames.as_ref()?;
        Some((|| {
            let mut words = self.p0_l1_transfer.take().ok_or_else(|| self.scan_buffer_nonpass())?;
            #[cfg(test)] {
                self.p0_l1_loop_trace.transfers += 1;
                if (words.as_ptr() as usize, words.capacity()) != self.p0_l1_loop_trace.transfer_identity {
                    self.p0_l1_loop_trace.transfer_regrowths += 1;
                }
            }
            let result = match self.p0_s2_prepared.as_ref() {
                Some(store) => scan_transfer::CheckedScanEdgeTransfer::prepare(
                    function, edge, target, args, frame, &mut words, store,
                ).map(|guard| guard.commit()),
                None => Err(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass),
            };
            self.p0_l1_transfer = Some(words);
            result.map_err(|failure| {
                self.p0_s2_first_failure.get_or_insert(failure);
                String::new()
            })
        })())
    }

    // The caller fixes first status before this exact predecessor cleanup.
    // No target SSA or atom was changed on an edge preparation refusal.
    #[cfg(target_pointer_width = "64")]
    fn scan_edge_refusal_cleanup(&mut self, function: &LirFunction, block: BlockId,
        frame: &mut InterpreterFrame) -> Result<(), String>
    {
        #[cfg(test)] self.p0_s2_source_phase_for_test(1);
        self.cleanup_before_execution(function, FailureSite::Terminator { block }, frame)?;
        #[cfg(test)] self.p0_s2_source_phase_for_test(2);
        Ok(())
    }

    // R18: do not let the legacy Branch/Switch selector prefix construct a
    // diagnostic or bypass exact terminator cleanup in checked SCAN mode.
    #[cfg(target_pointer_width = "64")]
    fn scan_selector_preflight(&self, operation: &Terminator,
        frame: &InterpreterFrame) -> Option<Result<(), crate::lir::types::p0_s2::P0S2Failure>>
    {
        use crate::lir::types::p0_s2::P0S2Failure as Failure;
        self.p0_scan_frames.as_ref()?;
        let selector = match operation {
            Terminator::Branch { condition, .. } => *condition,
            Terminator::Switch { discriminant, .. } => *discriminant,
            _ => return None,
        };
        let bad = Failure::InterpreterPlanNonpass;
        // Exactly the legacy runtime selector contract. IR metadata remains
        // with the unchanged checked-edge requery; this is no new type rule.
        Some(if matches!(frame.values.get(selector), Some(Some(RuntimeValue::I64(_)))) {
            Ok(())
        } else { Err(bad) })
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_recycle_frame(&mut self, depth: usize, execution_failed: bool,
        cleanup_completed: bool, frame: InterpreterFrame) -> Result<(), String>
    {
        // A checked failure may recycle only a discharged predecessor. Valid
        // geometry alone says nothing about completed logical owner cleanup.
        if execution_failed && (!cleanup_completed || frame.owned_values.values().any(Option::is_some)) {
            self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
            #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::Frame {function:frame.function,depth,dropped:true});
            drop(frame); // aliases only; store/terminal custody is not released here
            return Err(String::new());
        }
        #[cfg(test)] let function=frame.function;
        let Some(pool) = self.p0_scan_frames.as_mut() else { return Err(self.scan_buffer_nonpass()); };
        if let Err((_, failed_frame)) = pool.recycle(depth, frame) {
            self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
            #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::Frame {function:failed_frame.function,depth,dropped:true});
            drop(failed_frame);
            return Err(String::new());
        }
        #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::Frame {function,depth,dropped:false});
        Ok(())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_write_owner_binding(function: &LirFunction, owner: ValueId, token: crate::lir::types::P0S2Token,
        frame: &InterpreterFrame) -> Result<(), crate::lir::types::p0_s2::P0S2Failure>
    {
        use crate::lir::types::p0_s2::P0S2Failure as Failure;
        let value = function.values.get(owner).ok_or(Failure::InterpreterPlanNonpass)?;
        if !matches!(value.ownership, crate::lir::function::ValueOwnership::Owned { .. }) {
            return Err(Failure::InterpreterPlanNonpass);
        }
        let atom = value.ownership_atom.expand().ok_or(Failure::InterpreterPlanNonpass)?;
        if frame.owned_values.get(atom).and_then(|v| *v) != Some(owner)
            || frame.values.get(owner).and_then(Option::as_ref) != Some(&RuntimeValue::P0S2Owner(token)) {
            return Err(Failure::InterpreterPlanNonpass);
        }
        let mut bindings = 0usize;
        for (bound_atom, location) in frame.owned_values.iter() {
            if let Some(location) = location {
                if let Some(Some(RuntimeValue::P0S2Owner(candidate))) = frame.values.get(*location) {
                    if candidate.ordinal() == token.ordinal() {
                        if bound_atom != atom || *location != owner || *candidate != token {
                            return Err(Failure::InterpreterPlanNonpass);
                        }
                        bindings += 1;
                    }
                }
            }
        }
        if bindings != 1 { return Err(Failure::InterpreterPlanNonpass); }
        Ok(())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_write_preflight(&self, function: &LirFunction, instruction: InstId,
        frame: &InterpreterFrame) -> Option<Result<(), crate::lir::types::p0_s2::P0S2Failure>>
    {
        use crate::lir::types::p0_s2::P0S2Failure as Failure;
        self.p0_scan_frames.as_ref()?;
        let Some(data) = function.instructions.get(instruction) else {
            return Some(Err(Failure::InterpreterPlanNonpass));
        };
        if !matches!(&data.operation, Instruction::P0S2 {
            operation: crate::lir::types::P0S2Operation::Write, ..
        }) { return None; }
        Some(if self.p0_s2_prepared.is_none() { Err(Failure::InterpreterPlanNonpass) }
            else { scan_write::preflight(function, instruction, frame) })
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_write(&mut self, function: &LirFunction, instruction: InstId,
        frame: &mut InterpreterFrame) -> Option<Result<(), String>>
    {
        self.p0_scan_frames.as_ref()?;
        let data = function.instructions.get(instruction)?;
        if !matches!(&data.operation, Instruction::P0S2 {
            operation: crate::lir::types::P0S2Operation::Write, ..
        }) { return None; }
        Some((|| {
            #[cfg(test)] let written=match &data.operation {
                Instruction::P0S2 { operands, .. }=>match (frame.values.get(operands[1]),frame.values.get(operands[2])) {
                    (Some(Some(RuntimeValue::I64(index))),Some(Some(RuntimeValue::I64(value))))=>Some((*index,*value)),_=>None,
                },_=>None,
            };
            let guard = scan_write::CheckedScanWritePublication::prepare(function, instruction, frame)
                .map_err(|error| { self.p0_s2_first_failure.get_or_insert(error); String::new() })?;
            let store = self.p0_s2_prepared.as_mut().ok_or_else(|| {
                self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                String::new()
            })?;
            #[cfg(test)] let before = store.source_payload_identity_for_test(guard.current_for_test()).ok();
            let _successor = guard.commit(store).map_err(|error| {
                self.p0_s2_first_failure.get_or_insert(error); String::new()
            })?;
            #[cfg(test)] if let Some((index,value))=written {self.p0_scan_release_trace.write(index,value,u64::from(_successor.generation()));}
            // Publication is already complete. This optional test-only identity
            // observation cannot become a recoverable post-WRITE refusal.
            #[cfg(test)] if let (Some(before), Ok(after)) = (before, store.source_payload_identity_for_test(_successor)) {
                self.p0_s2_source_trace.write_identity = Some((before.0, before.1, after.0, after.1));
            }
            Ok(())
        })())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_project_preflight(&self, function: &LirFunction, instruction: InstId,
        frame: &InterpreterFrame) -> Option<Result<(), crate::lir::types::p0_s2::P0S2Failure>>
    {
        use crate::lir::types::p0_s2::P0S2Failure as Failure;
        self.p0_scan_frames.as_ref()?;
        let data = function.instructions.get(instruction)?;
        if !matches!(&data.operation, Instruction::P0Project { owner: Some(_), .. }) { return None; }
        Some(self.p0_s2_prepared.as_ref().ok_or(Failure::InterpreterPlanNonpass)
            .and_then(|store| scan_project::preflight(self.module, function, instruction, frame, store)))
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_project(&mut self, function: &LirFunction, instruction: InstId,
        frame: &mut InterpreterFrame) -> Option<Result<(), String>>
    {
        self.p0_scan_frames.as_ref()?;
        let data = function.instructions.get(instruction)?;
        if !matches!(&data.operation, Instruction::P0Project { owner: Some(_), .. }) { return None; }
        Some((|| {
            let store = self.p0_s2_prepared.as_mut().ok_or_else(|| {
                self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                String::new()
            })?;
            let guard = scan_project::CheckedScanTakePublication::prepare(self.module, function,
                instruction, frame, store).map_err(|error| {
                self.p0_s2_first_failure.get_or_insert(error); String::new()
            })?;
            #[cfg(test)]
            let exhaust_transfer = if self.p0_l1_loop_fault == Some(P0L1LoopFault::ExhaustTransfer) {
                self.p0_l1_loop_fault = None; true
            } else { false };
            guard.commit(#[cfg(test)] exhaust_transfer).map_err(|error| {
                self.p0_s2_first_failure.get_or_insert(error); String::new()
            })?;
            Ok(())
        })())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_borrow_preflight(&self, function: &LirFunction, instruction: InstId,
        frame: &InterpreterFrame) -> Option<Result<(), crate::lir::types::p0_s2::P0S2Failure>>
    {
        use crate::lir::types::p0_s2::P0S2Failure as Failure;
        self.p0_scan_frames.as_ref()?;
        let data = function.instructions.get(instruction)?;
        if !matches!(&data.operation, Instruction::P0Project { owner: None, .. }) { return None; }
        Some(self.p0_s2_prepared.as_ref().ok_or(Failure::InterpreterPlanNonpass)
            .and_then(|store| scan_borrow::preflight(self.module, function, instruction, frame, store)))
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_borrow(&mut self, function: &LirFunction, instruction: InstId,
        frame: &mut InterpreterFrame) -> Option<Result<(), String>>
    {
        self.p0_scan_frames.as_ref()?;
        let data = function.instructions.get(instruction)?;
        if !matches!(&data.operation, Instruction::P0Project { owner: None, .. }) { return None; }
        Some((|| {
            let store = self.p0_s2_prepared.as_ref().ok_or_else(|| {
                self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                String::new()
            })?;
            let guard = scan_borrow::CheckedScanBorrowPublication::prepare(self.module, function,
                instruction, frame, store).map_err(|error| {
                self.p0_s2_first_failure.get_or_insert(error); String::new()
            })?;
            guard.commit();
            Ok(())
        })())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_call_preflight(&mut self, function: &LirFunction, instruction: InstId,
        frame: &InterpreterFrame) -> Option<Result<(), crate::lir::types::p0_s2::P0S2Failure>>
    {
        use crate::lir::types::p0_s2::P0S2Failure as Failure;
        let pool = self.p0_scan_frames.as_mut()?;
        let data = &function.instructions[instruction];
        let (callee, arguments) = match &data.operation {
            Instruction::CallStatic { function, args } => (*function, args.as_slice()),
            Instruction::CallIndirect { callee, arguments, .. } => {
                let Some(Some(RuntimeValue::Function(target))) = frame.values.get(*callee) else {
                    return Some(Err(Failure::InterpreterPlanNonpass));
                };
                (*target, arguments.as_slice())
            }
            _ => return None,
        };
        Some((|| {
            let callee = self.module.functions.get(callee).ok_or(Failure::InterpreterPlanNonpass)?;
            if callee.abi_signature.params.len() != arguments.len()
                || callee.abi_signature.returns.len() != data.results.len()
                || arguments.iter().any(|id| frame.values.get(*id).and_then(Option::as_ref).is_none())
                || data.results.iter().any(|id| frame.values.get(*id).is_none()) {
                return Err(Failure::InterpreterPlanNonpass);
            }
            pool.preflight_call(self.call_depth as usize, arguments.len(), data.results.len())
                .map_err(|_| Failure::InterpreterPlanNonpass)
        })())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_buffer_nonpass(&mut self) -> String {
        self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
        String::new()
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_call(&mut self, caller: &LirFunction, callee: LirFunctionId,
        parameters: &[crate::lir::types::AbiParameter], arguments: &[ValueId], results: &[ValueId],
        frame: &mut InterpreterFrame) -> Option<Result<(), String>>
    {
        self.p0_scan_frames.as_ref()?;
        Some((|| {
            let depth = self.call_depth as usize;
            let mut args = self.p0_scan_frames.as_mut().unwrap().take_arguments(depth, arguments.len())
                .map_err(|_| self.scan_buffer_nonpass())?;
            let collected = (|| {
                for id in arguments {
                    let value = frame.values.get(*id).and_then(Option::as_ref)
                        .ok_or_else(|| self.scan_buffer_nonpass())?;
                    // The complete population is checked before any push; the
                    // explicit guard also prevents an accidental growing append.
                    if args.len() == args.capacity() { return Err(self.scan_buffer_nonpass()); }
                    args.push(value.clone());
                }
                Ok(())
            })();
            if let Err(error) = collected {
                if self.p0_scan_frames.as_mut().unwrap().recycle_arguments(depth, args).is_err() {
                    self.scan_buffer_nonpass();
                }
                return Err(error);
            }
            #[cfg(test)] let call_bit=self.p0_scan_entry.map_or(0,|entry| {
                if callee==entry.scan {1} else if entry.initializers.iter().any(|r|r.helper==callee) {2} else {0}
            });
            #[cfg(test)] let keep=matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::KeepConsumedArgument {calls}) if calls & call_bit != 0);
            #[cfg(not(test))] let keep=false;
            #[cfg(test)] if call_bit==1 && matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::MisbindConsumedArgument)) {
                self.p0_s2_source_fault.take();
                if let Some(atom)=arguments.get(2).and_then(|id|caller.values.get(*id)).and_then(|v|v.ownership_atom.expand()) {
                    frame.owned_values[atom]=None;
                }
            }
            let binding = (|| {
                if keep { return Ok(()); }
                if parameters.len() != arguments.len() { return Err(()); }
                for (id, parameter) in arguments.iter().zip(parameters) {
                    if parameter.ownership == crate::lir::types::ParameterOwnership::Consumed {
                        let Some(Some(RuntimeValue::P0S2Owner(token))) = frame.values.get(*id) else { return Err(()); };
                        Self::scan_write_owner_binding(caller, *id, *token, frame).map_err(|_| ())?;
                    }
                }
                Ok(())
            })();
            if binding.is_err() {
                let _ = self.p0_scan_frames.as_mut().unwrap().recycle_arguments(depth, args);
                return Err(self.scan_buffer_nonpass());
            }
            // P1: all checks succeeded before retiring any caller authority.
            // The already-leased argument buffer carries the aliases to callee.
            for (id, parameter) in arguments.iter().zip(parameters) {
                if !keep && parameter.ownership == crate::lir::types::ParameterOwnership::Consumed {
                    let atom = caller.values[*id].ownership_atom.unwrap();
                    frame.owned_values[atom] = None;
                    frame.values[*id] = None;
                }
            }
            let called = self.call(callee, &args);
            let recycled = self.p0_scan_frames.as_mut().unwrap().recycle_arguments(depth, args);
            if recycled.is_err() {
                // Preserve the original error and any callee-returned holder.
                let error = self.scan_buffer_nonpass();
                match called {
                    Err(original) => return Err(original),
                    Ok(words) => { let _ = self.p0_scan_frames.as_mut().unwrap().recycle_returns(depth + 1, words); }
                }
                return Err(error);
            }
            let words = called?;
            if words.len() != results.len() {
                let error = self.scan_buffer_nonpass();
                let _ = self.p0_scan_frames.as_mut().unwrap().recycle_returns(depth + 1, words);
                return Err(error);
            }
            let publication = self.p0_scan_frames.as_mut().unwrap()
                .checked_return_publication(depth + 1, words, results, frame);
            match publication {
                Ok(guard) => { guard.publish(); Ok(()) }
                Err((_, words)) => {
                    // No caller result has been overwritten at this refusal.
                    self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                    let _ = self.p0_scan_frames.as_mut().unwrap().recycle_returns(depth + 1, words);
                    Err(String::new())
                }
            }
        })())
    }

    fn bind_owned_values(
        function: &LirFunction,
        values: &[ValueId],
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        for &value in values {
            let metadata = &function.values[value];
            if !matches!(
                metadata.ownership,
                crate::lir::function::ValueOwnership::Owned { .. }
            ) {
                continue;
            }
            let atom = metadata
                .ownership_atom
                .expand()
                .ok_or_else(|| format!("owned runtime value {value:?} has no logical atom"))?;
            if frame.values[value].is_none() {
                return Err(format!("owned runtime value {value:?} is uninitialized"));
            }
            frame.owned_values[atom] = Some(value);
        }
        Ok(())
    }

    // Runtime IDs do not prove the selected ownership contract. Check before
    // staging arguments or entering a callee; hidden/user roles may differ.
    fn check_ordinary_indirect_parameters(
        &self,
        function: &LirFunction,
        instruction: InstId,
        frame: &InterpreterFrame,
    ) -> Result<(), String> {
        if self.private_store_active() {
            return Ok(());
        }
        #[cfg(target_pointer_width = "64")]
        if self.p0_scan_frames.is_some() {
            return Ok(());
        }
        let Instruction::CallIndirect {
            callee, signature, ..
        } = &function.instructions[instruction].operation
        else {
            return Ok(());
        };
        let value = frame.values[*callee]
            .as_ref()
            .ok_or_else(|| "Uninitialized callee".to_string())?;
        let RuntimeValue::Function(function_id) = value else {
            return Err(format!("Callee is not a function pointer: {value:?}"));
        };
        let actual = self
            .module
            .functions
            .get(*function_id)
            .ok_or_else(|| format!("Function {function_id} not found"))?;
        let selected = &self.module.abi_signatures[*signature];
        if actual
            .abi_signature
            .params
            .iter()
            .map(|parameter| (parameter.ty, parameter.ownership))
            .ne(selected
                .params
                .iter()
                .map(|parameter| (parameter.ty, parameter.ownership)))
        {
            return Err(format!(
                "InterpreterAbiOwnershipMismatch: indirect parameters of {function_id}"
            ));
        }
        Ok(())
    }

    // This refusal has not consumed call arguments. Use the exact input-state
    // row, including still-owned consumed arguments and unrelated live locals.
    // Returning directly from execute_block avoids AfterConsumedCallArguments.
    fn reject_ordinary_indirect_before_handoff(
        &mut self,
        function: &LirFunction,
        site: FailureSite,
        frame: &mut InterpreterFrame,
        mut first_error: String,
    ) -> String {
        let cleanup = (|| {
            let report = self
                .ownership_report
                .function(frame.function)
                .ok_or_else(|| {
                    "ordinary pre-handoff cleanup has no ownership report".to_string()
                })?;
            let actions = report
                .pre_execution_sites()
                .iter()
                .find(|row| row.site == site)
                .ok_or_else(|| "ordinary indirect call has no pre-handoff cleanup".to_string())?
                .actions
                .clone();
            self.execute_validated_cleanup_actions(function, actions, frame)
        })();
        if let Err(error) = cleanup {
            first_error.push_str("; interpreter pre-handoff cleanup failed: ");
            first_error.push_str(&error);
        }
        first_error
    }

    // Fuel refusal occurs before this boundary executes or transfers owners.
    // Cleanup uses the validated input row and never consumes ordinary fuel.
    fn reject_ordinary_fuel_before_execution(
        &mut self,
        function: &LirFunction,
        site: FailureSite,
        frame: &mut InterpreterFrame,
        mut first_error: String,
    ) -> String {
        let cleanup = (|| {
            let actions = self
                .ownership_report
                .function(frame.function)
                .ok_or_else(|| "ordinary fuel cleanup has no ownership report".to_string())?
                .pre_execution_sites()
                .iter()
                .find(|row| row.site == site)
                .ok_or_else(|| "ordinary fuel boundary has no exact cleanup row".to_string())?
                .actions
                .clone();
            self.execute_validated_cleanup_actions(function, actions, frame)
        })();
        if let Err(error) = cleanup {
            first_error.push_str("; interpreter fuel cleanup failed: ");
            first_error.push_str(&error);
        }
        first_error
    }

    fn cleanup_failed_instruction(
        &mut self,
        function: &LirFunction,
        block: BlockId,
        instruction: InstId,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        #[cfg(all(test,target_pointer_width="64"))]
        if self.p0_s2_prepared.is_some() {
            return self.execute_p0_s2_cleanup_observed_for_test(function,FailureSite::Instruction {block,instruction},false,frame);
        }
        if self.module.private_p0_s1.is_some() {
            return self.execute_private_cleanup(
                function,
                FailureSite::Instruction { block, instruction },
                false,
                frame,
            );
        }
        let report = self
            .ownership_report
            .function(frame.function)
            .ok_or_else(|| "interpreter function has no validated ownership report".to_string())?;
        let site = FailureSite::Instruction { block, instruction };
        let Some(cleanup) = report
            .failure_sites()
            .iter()
            .find(|cleanup| cleanup.site() == site)
        else {
            // Infallible-instruction errors are interpreter/contract failures;
            // they do not acquire a recoverable cleanup contract here.
            return Ok(());
        };
        let actions = cleanup.actions().to_vec();
        self.execute_validated_cleanup_actions(function, actions, frame)
    }

    fn cleanup_before_execution(
        &mut self,
        function: &LirFunction,
        site: FailureSite,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        #[cfg(all(test,target_pointer_width="64"))]
        if self.p0_s2_prepared.is_some() {
            return self.execute_p0_s2_cleanup_observed_for_test(function,site,true,frame);
        }
        self.execute_private_cleanup(function, site, true, frame)
    }

    #[cfg(all(test,target_pointer_width="64"))]
    pub(crate) fn p0_s2_depth_status_at_cleanup_entry_for_test(&self) -> bool {
        let phases=&self.p0_s2_source_trace.phases[..usize::from(self.p0_s2_source_trace.phase_count)];
        matches!((phases.iter().position(|p|*p==1),phases.iter().position(|p|*p==6)),
            (Some(fixed),Some(entry)) if fixed<entry)
    }

    #[cfg(all(test,target_pointer_width="64"))]
    fn execute_p0_s2_cleanup_observed_for_test(&mut self,function:&LirFunction,site:FailureSite,
        before_execution:bool,frame:&mut InterpreterFrame) -> Result<(),String> {
        // 6 records the actual fixed depth status at required cleanup entry.
        // No status is manufactured by this witness and no field is added.
        if self.p0_s2_first_failure==Some(crate::lir::types::p0_s2::P0S2Failure::InterpreterDepth)
            && !self.p0_s2_source_trace.phases[..usize::from(self.p0_s2_source_trace.phase_count)].contains(&6) {
            self.p0_s2_source_phase_for_test(6);
        }
        let before=(self.steps,u64::from(self.call_depth));
        let result=self.execute_private_cleanup(function,site,before_execution,frame);
        let trace=&mut self.p0_s2_source_trace;let slot=usize::from(trace.cleanup_budget_count);
        if slot<trace.cleanup_budgets.len() {
            trace.cleanup_budgets[slot]=[before.0,before.1,self.steps,u64::from(self.call_depth)];
            trace.cleanup_budget_count+=1;
        } else {trace.cleanup_budget_overflow=true;} // optional observation never grows or obstructs cleanup
        result
    }


    #[cfg(all(test, target_pointer_width = "64"))]
    fn scan_local_pool_dropped(&mut self, observed: P0ScanLocalDropTrace) {
        if !observed.completed { return; } // helper failure or committed pool: leave existing channels alone
        let release = &mut self.p0_scan_release_trace;
        let pool = &mut self.p0_scan_pool_trace;
        let valid = !observed.overflow && !pool.overflow && !release.overflow
            && !self.p0_s2_source_trace.source_entered && self.p0_scan_frames.is_none()
            && pool.released == 0 && observed.count == pool.acquired
            && observed.count <= pool.records.len()
            && release.pool_reread.iter().all(|&p| p == 0)
            && release.pool_state.iter().all(|&p| p == 0);
        if !valid { pool.overflow = true; release.overflow = true; }
        else {
            for site in 0..observed.count {
                let actual = observed.identities[site];
                let row = &mut pool.records[site];
                if actual == 0 || actual != row.identity || row.released_identity != 0 {
                    pool.overflow = true; release.overflow = true;
                } else {
                    release.pool_reread[site] = actual; release.pool_state[site] = 1;
                    row.released_identity = actual; pool.released += 1;
                }
            }
        }
    }

    #[cfg(all(test, target_pointer_width = "64"))]
    fn scan_pool_reread(&mut self) -> usize {
        let Some(pool)=self.p0_scan_frames.as_ref() else {return 0;};
        let trace=&mut self.p0_scan_release_trace;
        let mut record=|k:usize, pointer:usize, state:u8| {
            if k>=trace.pool_state.len() {trace.overflow=true;return;}
            trace.pool_reread[k]=pointer;trace.pool_state[k]=state;
        };
        record(0,pool.frames.as_ptr() as usize,1);
        let mut k=1;
        for frame in &pool.frames {
            if let Some(frame)=frame {
                record(k,frame.values.as_values_slice().as_ptr() as usize,1);
                record(k+1,frame.owned_values.as_values_slice().as_ptr() as usize,1);
            } else {record(k,0,3);record(k+1,0,3);}
            k+=2;
        }
        if let Some(buffers)=&pool.buffers {
            for slots in [&buffers.arguments,&buffers.returns] {
                record(k,slots.as_ptr() as usize,1);k+=1;
                for slot in slots {
                    if let Some(words)=&slot.words {
                        record(k,words.as_ptr() as usize,1);
                    } else {record(k,0,2);}
                    k+=1;
                }
            }
        }
        k
    }
    #[cfg(all(test, target_pointer_width = "64"))]
    fn scan_pool_dropped(&mut self, count:usize) {
        for site in 0..count.min(self.p0_scan_release_trace.pool_state.len()).min(self.p0_scan_pool_trace.records.len()) {
            if self.p0_scan_release_trace.pool_state[site]==1 {
                let actual=self.p0_scan_release_trace.pool_reread[site];
                let row=&mut self.p0_scan_pool_trace.records[site];
                if actual!=row.identity || row.released_identity!=0 {self.p0_scan_pool_trace.overflow=true;}
                row.released_identity=actual;self.p0_scan_pool_trace.released+=1;
            }
        }
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_environment_slot(&self, handle: EnvironmentHandle) -> Option<usize> {
        let rows = &self.p0_scan_entry.as_ref()?.initializers;
        let object = self.heap.environments.get(handle)?;
        if object.storage != EnvironmentStorage::RcHeap { return None; }
        rows.iter().position(|r| r.site == object.site && r.layout == object.layout)
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_initializer_return_view(&self, function: &LirFunction, values: &[ValueId],
        frame: &InterpreterFrame) -> scan_owner::InitializerReturnView
    {
        use crate::lir::function::ValueOwnership;
        let mut view = scan_owner::InitializerReturnView { lanes: values.len(), ..Default::default() };
        if let Some(Some(RuntimeValue::Function(code))) = values.first().and_then(|v| frame.values.get(*v)) { view.code = Some(*code); }
        if let Some(Some(RuntimeValue::Environment(handle))) = values.get(1).and_then(|v| frame.values.get(*v)) {
            view.handle = Some(*handle);
            view.slot = self.scan_environment_slot(*handle);
            if let Some(object) = self.heap.environments.get(*handle).filter(|o| o.alive) {
                view.strong = object.strong_count;
                view.capture_count = object.captures.len();
                if let Some(RuntimeValue::Function(code)) = object.captures.first() { view.capture_code = Some(*code); }
            }
        }
        for (atom, bound) in frame.owned_values.iter() {
            if let Some(bound) = bound {
                view.live_owners += 1;
                view.owner_exact = values.get(1) == Some(bound)
                    && values.iter().filter(|v| **v == *bound).count() == 1
                    && function.values.get(*bound).is_some_and(|v|
                        v.ownership_atom.expand() == Some(atom) && matches!(v.ownership, ValueOwnership::Owned { .. }))
                    && function.ownership_provenance.atoms.get(atom).is_some_and(|a|
                        matches!(a.origin, crate::lir::provenance::OwnershipAtomOrigin::Owned { .. }));
            }
        }
        view
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_environment_cleanup(&mut self, function: &LirFunction, site: FailureSite, actions: &[CleanupAction],
        frame: &mut InterpreterFrame) -> Result<(), crate::lir::types::p0_s2::P0S2Failure>
    {
        use crate::lir::function::ValueOwnership;
        use crate::lir::provenance::OwnershipAtomOrigin;
        use crate::lir::types::{LirType, p0_s2::P0S2Failure as Failure};
        let bad = Failure::InterpreterPlanNonpass;
        let mut view = scan_owner::EnvironmentCleanupView::default();
        // The admitted module's largest atom table has 28 rows (AD5). This is
        // an inline action holder, never a growing collection or an authority.
        let mut store_actions = [CleanupAction::ReleaseAtom(crate::lir::ids::OwnershipAtomId::from_u32(0)); 28];
        let mut store_count = 0;
        for action in actions {
            let environmental = match action {
                CleanupAction::ReleaseAtom(atom) => frame.owned_values.get(*atom).and_then(|v| *v)
                    .and_then(|v| frame.values.get(v)).is_some_and(|cell| matches!(cell, Some(RuntimeValue::Environment(_)))),
                _ => false,
            };
            if environmental {
                let index = view.count;
                view.count += 1;
                if index < 2 {
                    let CleanupAction::ReleaseAtom(atom) = *action else { unreachable!(); };
                    let value = frame.owned_values.get(atom).and_then(|v| *v);
                    let handle = value.and_then(|v| frame.values.get(v)).and_then(|v| match v {
                        Some(RuntimeValue::Environment(h)) => Some(*h), _ => None,
                    });
                    let metadata = function.ownership_provenance.atoms.get(atom);
                    let binding = value.and_then(|v| function.values.get(v)).map_or(Default::default(), |v|
                        scan_owner::EnvironmentBindingSummary {
                            atom: v.ownership_atom.expand(), owned: matches!(v.ownership, ValueOwnership::Owned { .. }),
                            environment: v.lir_type == LirType::EnvironmentRef,
                            representation_agrees: metadata.is_some_and(|a| a.representation == Some(v.representation)),
                            owned_origin: metadata.is_some_and(|a| matches!(a.origin, OwnershipAtomOrigin::Owned { .. })),
                        });
                    view.entries[index] = scan_owner::EnvironmentCleanupEntry { atom: Some(atom), value, binding,
                        handle, slot: handle.and_then(|h| self.scan_environment_slot(h)),
                        strong: handle.and_then(|h| self.heap.environments.get(h)).filter(|o| o.alive).map_or(0, |o| o.strong_count) };
                }
            } else {
                if store_count == store_actions.len() { return Err(bad); }
                store_actions[store_count] = *action;
                store_count += 1;
            }
        }
        // All real-state checks precede the split. The immutable source and the
        // exclusive Interpreter keep these code-only slots stable through commit.
        #[cfg(not(test))] let _=site;
        #[cfg(test)] let before=view.entries.map(|e|e.value.into());
        #[cfg(test)] if view.count>0 && matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::EnvironmentCleanup(_))) {
            let Some(P0S2SourceFault::EnvironmentCleanup(field))=self.p0_s2_source_fault.take() else { unreachable!(); };
            match field {
                EnvironmentCleanupFault::ExtraAction=>view.count=3,
                EnvironmentCleanupFault::ForeignHandle=>view.entries[0].slot=None,
                EnvironmentCleanupFault::AliasHandle=>view.entries[1].handle=view.entries[0].handle,
                EnvironmentCleanupFault::SharedCount=>view.entries[0].strong=2,
                EnvironmentCleanupFault::SwappedBinding=>{
                    let atoms=view.entries.map(|e|e.atom);view.entries.swap(0,1);
                    for (e,atom) in view.entries.iter_mut().zip(atoms) {e.atom=atom;}
                }
            }
        }
        if let Err(clause)=view.check() {
            #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::EnvironmentCheck {
                function:frame.function,site,clause,before,after:before,strong:view.entries.map(|e|e.strong) });
            #[cfg(not(test))] let _=clause;
            return Err(bad);
        }
        if view.count * 3 > self.ownership_events.capacity() - self.ownership_events.len() { return Err(bad); }
        for e in &view.entries[..view.count] {
            frame.owned_values[e.atom.unwrap()] = None;
        }
        let store_result = match self.p0_s2_prepared.as_mut() {
            Some(store) => match scan_cleanup::CheckedScanCleanup::prepare(function, frame.function,
                &store_actions[..store_count], frame, store) {
                Ok(checked) => { checked.commit(#[cfg(test)] &mut self.p0_s2_source_trace.prefix); Ok(()) }
                Err(error) => Err(error),
            },
            None => Err(bad),
        };
        if let Err(error) = store_result {
            for e in &view.entries[..view.count] { frame.owned_values[e.atom.unwrap()] = e.value; }
            #[cfg(test)] if view.count>0 { self.p0_scan_release_trace.push(ScanReleaseEvent::EnvironmentCheck {
                function:frame.function,site,clause:0,before,
                after:view.entries.map(|e|e.atom.and_then(|a|frame.owned_values.get(a)).and_then(|v|*v).into()),
                strong:view.entries.map(|e|e.strong) }); }
            return Err(error);
        }
        #[cfg(test)] if view.count>0 { self.p0_scan_release_trace.push(ScanReleaseEvent::EnvironmentCheck {
            function:frame.function,site,clause:0,before,
            after:view.entries.map(|e|e.atom.and_then(|a|frame.owned_values.get(a)).and_then(|v|*v).into()),
            strong:view.entries.map(|e|e.strong) }); }
        for e in &view.entries[..view.count] {
            let handle = e.handle.unwrap();
            #[cfg(test)]
            self.p0_s2_release_environment_observed_for_test(handle).map_err(|_| bad)?;
            #[cfg(not(test))]
            self.release_handle(handle).map_err(|_| bad)?;
            frame.values[e.value.unwrap()] = None;
            #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::Environment {function:frame.function,site,handle});
        }
        Ok(())
    }

    #[cfg(target_pointer_width = "64")]
    fn scan_cleanup(&mut self, function: &LirFunction, site: FailureSite,
        before_execution: bool, frame: &mut InterpreterFrame) -> Option<Result<(), String>>
    {
        self.p0_scan_frames.as_ref()?;
        let result = (|| {
            use crate::lir::types::p0_s2::P0S2Failure as Failure;
            let bad = Failure::InterpreterPlanNonpass;
            // Bind the actual function/frame/report, never a same-shaped foreign
            // function or a cached action row. Missing/duplicate sites fail typed.
            if !self.module.functions.get(frame.function).is_some_and(|actual| std::ptr::eq(actual, function)) {
                return Err(bad);
            }
            let report = self.ownership_report.function(frame.function).ok_or(bad)?;
            if report.function_id() != frame.function { return Err(bad); }
            let actions = if before_execution {
                let mut rows = report.pre_execution_sites().iter().filter(|row| row.site == site);
                let row = rows.next().ok_or(bad)?;
                if rows.next().is_some() { return Err(bad); }
                row.actions.as_slice()
            } else {
                let mut rows = report.failure_sites().iter().filter(|row| row.site() == site);
                let first = rows.next();
                if rows.next().is_some() { return Err(bad); }
                // No handled cleanup is invented for an infallible site. An
                // absent plan can pass only with no active owner obligations.
                first.map_or(&[][..], |row| row.actions())
            };
            // The report belongs to the separately borrowed module/report; copy
            // its fixed action row before taking the exclusive Interpreter.
            let mut copy = [CleanupAction::ReleaseAtom(crate::lir::ids::OwnershipAtomId::from_u32(0)); 28];
            if actions.len() > copy.len() { return Err(bad); }
            copy[..actions.len()].copy_from_slice(actions);
            let count = actions.len();
            #[cfg(test)] let tokens={
                let mut tokens=[None;1]; let mut n=0;
                for action in &copy[..count] {
                    if let CleanupAction::ReleaseAtom(atom)=action {
                        if let Some(Some(RuntimeValue::P0S2Owner(token)))=frame.owned_values.get(*atom).and_then(|v|*v).and_then(|v|frame.values.get(v)) {
                            if n<tokens.len() { tokens[n]=Some(*token);n+=1; } else {self.p0_scan_release_trace.overflow=true;}
                        }
                    }
                }
                tokens
            };
            #[cfg(test)] let event_index=self.p0_scan_release_trace.count;
            #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::Cleanup {
                function:frame.function,site,pre:before_execution,count,tokens,completed:false });
            let result=self.scan_environment_cleanup(function, site, &copy[..count], frame);
            #[cfg(test)] if let Some(Some(ScanReleaseEvent::Cleanup {completed,..}))=
                self.p0_scan_release_trace.events.get_mut(event_index) { *completed=result.is_ok(); }
            result
        })();
        Some(result.map_err(|failure| {
            self.p0_s2_first_failure.get_or_insert(failure);
            String::new()
        }))
    }

    fn execute_private_cleanup(
        &mut self,
        function: &LirFunction,
        site: FailureSite,
        before_execution: bool,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        #[cfg(target_pointer_width = "64")]
        if let Some(result) = self.scan_cleanup(function, site, before_execution, frame) { return result; }
        // Validate the complete immutable plan before mutating any owner. Copy
        // one scalar action at a time, instead of allocating a terminal Vec.
        let (row_index, count) = {
            let report = self
                .ownership_report
                .function(frame.function)
                .ok_or_else(|| "private cleanup has no ownership report".to_string())?;
            let (index, actions): (usize, &[CleanupAction]) = if before_execution {
                let (index, row) = report
                    .pre_execution_sites()
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.site == site)
                    .ok_or_else(|| {
                        "private budget boundary has no exact pre-execution cleanup".to_string()
                    })?;
                (index, row.actions.as_slice())
            } else {
                let Some((index, row)) = report
                    .failure_sites()
                    .iter()
                    .enumerate()
                    .find(|(_, row)| row.site() == site)
                else {
                    // An infallible-instruction contract error has no handled
                    // failure plan, just as in the ordinary interpreter.
                    return Ok(());
                };
                (index, row.actions())
            };
            if actions
                .iter()
                .any(|action| !matches!(action, CleanupAction::ReleaseAtom(_)))
            {
                return Err("private copy-only cleanup contains an unsupported action".into());
            }
            (index, actions.len())
        };
        for index in 0..count {
            let report = self.ownership_report.function(frame.function).unwrap();
            let action = if before_execution {
                report.pre_execution_sites()[row_index].actions[index]
            } else {
                report.failure_sites()[row_index].actions()[index]
            };
            let CleanupAction::ReleaseAtom(atom) = action else {
                unreachable!();
            };
            let value = frame.owned_values[atom]
                .ok_or_else(|| format!("cleanup atom {atom:?} has no exact runtime binding"))?;
            if function.values[value].ownership_atom.expand() != Some(atom)
                || !matches!(
                    function.values[value].ownership,
                    crate::lir::function::ValueOwnership::Owned { .. }
                )
            {
                return Err(format!("cleanup atom {atom:?} disagrees with {value:?}"));
            }
            match frame.values[value].clone() {
                #[cfg(all(test,target_pointer_width="64"))]
                Some(RuntimeValue::Environment(handle)) if self.p0_s2_prepared.is_some() => self.p0_s2_release_environment_observed_for_test(handle)?,
                Some(RuntimeValue::Environment(handle)) => self.release_handle(handle)?,
                #[cfg(target_pointer_width = "64")]
                Some(RuntimeValue::P0S2Owner(token)) => self
                    .p0_s2_prepared.as_mut()
                    .ok_or_else(|| "P0-S2 cleanup has no prepared arena".to_string())?
                    .source_release_recorded(token, #[cfg(test)] &mut self.p0_s2_source_trace.prefix).map_err(|e| e.to_string())?,
                Some(RuntimeValue::P0Sequence(handle)) => self
                    .p0_s1
                    .as_mut()
                    .ok_or_else(|| "P0-S1 cleanup has no invocation arena".to_string())?
                    .release(handle)
                    .map_err(|e| e.to_string())?,
                _ => {
                    return Err(format!(
                        "cleanup atom {atom:?} has no live typed owner operand"
                    ));
                }
            }
            frame.values[value] = None;
            frame.owned_values[atom] = None;
        }
        Ok(())
    }

    fn execute_validated_cleanup_actions(
        &mut self,
        function: &LirFunction,
        actions: Vec<CleanupAction>,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        // Raw storage and dictionary instructions are not implemented by the
        // logical interpreter. Refuse their cleanup rather than dropping it.
        if let Some(action) = actions.iter().find(|action| {
            !matches!(
                action,
                CleanupAction::ReleaseAtom(_) | CleanupAction::EndStackLifetime(_)
            )
        }) {
            return Err(format!(
                "unsupported logical interpreter cleanup action {action:?}"
            ));
        }
        for action in actions {
            match action {
                CleanupAction::ReleaseAtom(atom) => {
                    let value = frame.owned_values[atom].ok_or_else(|| {
                        format!("cleanup atom {atom:?} has no exact runtime binding")
                    })?;
                    if function.values[value].ownership_atom.expand() != Some(atom)
                        || !matches!(
                            function.values[value].ownership,
                            crate::lir::function::ValueOwnership::Owned { .. }
                        )
                    {
                        return Err(format!("cleanup atom {atom:?} disagrees with {value:?}"));
                    }
                    let sum_key = (frame.function, value);
                    if let Some((group_atom, variant, payload)) =
                        self.local_sum_cleanups.get(&sum_key)
                    {
                        if *group_atom != atom {
                            return Err("sum cleanup atom binding differs".into());
                        }
                        if !matches!(frame.values[value], Some(RuntimeValue::I64(tag)) if tag == i64::from(variant.tag()))
                        {
                            return Err("invalid internal sum tag during cleanup".into());
                        }
                        // Validate the complete selected batch without reading
                        // an inactive lane or changing any owner first. Other
                        // managed runtime kinds keep their explicit setup hold.
                        for selected in payload {
                            let Some(RuntimeValue::Environment(handle)) =
                                frame.values[*selected].as_ref()
                            else {
                                return Err("CG047UnsupportedLocalSumManagedKind: selected value is not an environment".into());
                            };
                            let environment =
                                self.heap.environments.get(*handle).ok_or(
                                    "CG047LocalSumIdentity: selected environment is absent",
                                )?;
                            if !environment.alive
                                || environment.strong_count == 0
                                || matches!(environment.storage, EnvironmentStorage::Stack { .. })
                            {
                                return Err(
                                    "CG047LocalSumIdentity: selected environment is not releasable"
                                        .into(),
                                );
                            }
                        }
                        let count = payload.len();
                        for index in 0..count {
                            let selected = self.local_sum_cleanups[&sum_key].2[index];
                            match frame.values[selected].clone() {
                                Some(RuntimeValue::Environment(handle)) => {
                                    self.release_handle(handle)?
                                }
                                _ => {
                                    return Err(
                                        "sum cleanup selected component is not an environment"
                                            .into(),
                                    );
                                }
                            }
                            frame.values[selected] = None;
                        }
                        frame.values[value] = None;
                        frame.owned_values[atom] = None;
                        continue;
                    }
                    if function.values[value].lir_type == crate::lir::types::LirType::I8 {
                        return Err(
                            "CG047UnsupportedLocalSumLineage: no retained group for scalar owner"
                                .into(),
                        );
                    }
                    match frame.values[value].clone() {
                        #[cfg(all(test, target_pointer_width = "64"))]
                        Some(RuntimeValue::Environment(handle))
                            if self.p0_s2_prepared.is_some() =>
                        {
                            self.p0_s2_release_environment_observed_for_test(handle)?
                        }
                        Some(RuntimeValue::Environment(handle)) => self.release_handle(handle)?,
                        #[cfg(target_pointer_width = "64")]
                        Some(RuntimeValue::P0S2Owner(token)) => self
                            .p0_s2_prepared
                            .as_mut()
                            .ok_or_else(|| "P0-S2 cleanup has no prepared arena".to_string())?
                            .source_release_recorded(
                                token,
                                #[cfg(test)]
                                &mut self.p0_s2_source_trace.prefix,
                            )
                            .map_err(|e| e.to_string())?,
                        Some(RuntimeValue::P0Sequence(handle)) => self
                            .p0_s1
                            .as_mut()
                            .ok_or_else(|| "P0-S1 cleanup has no invocation arena".to_string())?
                            .release(handle)
                            .map_err(|e| e.to_string())?,
                        _ => {
                            return Err(format!(
                                "cleanup atom {atom:?} has no live typed owner operand"
                            ));
                        }
                    }
                    frame.values[value] = None;
                    frame.owned_values[atom] = None;
                }
                CleanupAction::EndStackLifetime(slot) => {
                    let handle = frame.stack_environments[slot].ok_or_else(|| {
                        format!("cleanup stack slot {slot:?} has no runtime binding")
                    })?;
                    if !self.heap.environments[handle].alive {
                        return Err(format!("cleanup stack slot {slot:?} already expired"));
                    }
                    self.expire_stack_environment(handle)?;
                    frame.stack_environments[slot] = None;
                }
                _ => unreachable!("unsupported cleanup actions refused before execution"),
            }
        }
        Ok(())
    }

    fn execute_block(
        &mut self,
        function: &LirFunction,
        mut current_block: BlockId,
        frame: &mut InterpreterFrame,
        scan_cleanup_completed: &mut bool,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        // By-construction local outcome, never a source/readiness authority bit.
        *scan_cleanup_completed = false;
        loop {
            let block = function
                .blocks
                .get(current_block)
                .clone()
                .ok_or_else(|| "Block not found".to_string())?;

            Self::bind_owned_values(function, &block.params, frame)?;
            // Execute instructions. A recoverable error unwinds the exact
            // validated failure frame before propagating to the caller.
            for &inst_id in &block.instructions {
                #[cfg(all(test, target_pointer_width = "64"))]
                self.p0_s2_cut_before_step_for_test(frame.function,Some(inst_id));
                if let Err(error) = self.consume_step() {
                    // H15-M01: the checked SCAN pool/report route also owns
                    // source-free component frames. Never require an installed
                    // source token to consume their exact pre-execution row.
                    #[cfg(target_pointer_width = "64")]
                    if self.p0_scan_frames.is_some() {
                        self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterWork);
                        #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                        self.cleanup_before_execution(function,
                            FailureSite::Instruction { block: current_block, instruction: inst_id }, frame)?;
                        // A refusal of cleanup propagates above. It must not
                        // set this flag or emit the completed-cleanup phase.
                        *scan_cleanup_completed = true;
                        #[cfg(test)] self.p0_s2_source_phase_for_test(2);
                        return Err(error);
                    }
                    #[cfg(all(test, target_pointer_width = "64"))]
                    if self.p0_s2_prepared.is_some() {self.p0_s2_source_phase_for_test(1);}
                    if self.module.private_p0_s1.is_some() {
                        self.cleanup_before_execution(
                            function,
                            FailureSite::Instruction {
                                block: current_block,
                                instruction: inst_id,
                            },
                            frame,
                        )?;
                        *scan_cleanup_completed = true;
                    } else if !self.private_store_active() {
                        return Err(self.reject_ordinary_fuel_before_execution(
                            function,
                            FailureSite::Instruction {
                                block: current_block,
                                instruction: inst_id,
                            },
                            frame,
                            error,
                        ));
                    }
                    #[cfg(all(test, target_pointer_width = "64"))]
                    if self.p0_s2_prepared.is_some() {self.p0_s2_source_phase_for_test(2);}
                    return Err(error);
                }
                // Depth refusal occurs before the callee accepts consuming
                // arguments. Use the validated caller frame before commitment.
                if self.module.private_p0_s1.is_some()
                    && matches!(
                        function.instructions[inst_id].operation,
                        Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
                    )
                    && self.call_depth >= self.limits.max_call_depth
                {
                    #[cfg(target_pointer_width = "64")]
                    if self.p0_s2_prepared.is_some() {
                        self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterDepth);
                        #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                    }
                    self.cleanup_before_execution(
                        function,
                        FailureSite::Instruction {
                            block: current_block,
                            instruction: inst_id,
                        },
                        frame,
                    )?;
                    *scan_cleanup_completed = true;
                    #[cfg(target_pointer_width = "64")]
                    if self.p0_s2_prepared.is_some() {
                        return Err(String::new());
                    }
                    return Err(format!(
                        "InterpreterRecursionLimit: maximum call depth {} exceeded",
                        self.limits.max_call_depth
                    ));
                }
                // R12: storage/census refusal precedes any callee argument
                // acceptance. Route it through the actual pre-execution cleanup,
                // rather than the post-call failure frame that excludes inputs.
                #[cfg(target_pointer_width = "64")]
                if let Some(Err(failure)) = self.scan_call_preflight(function, inst_id, frame) {
                    self.p0_s2_first_failure.get_or_insert(failure);
                    #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                    self.cleanup_before_execution(function, FailureSite::Instruction { block: current_block, instruction: inst_id }, frame)?;
                    *scan_cleanup_completed = true;
                    #[cfg(test)] self.p0_s2_source_phase_for_test(2);
                    return Err(String::new());
                }
                // Refuse an invalid SCAN publication destination before the
                // store sees WRITE, then unwind the actual predecessor frame.
                #[cfg(target_pointer_width = "64")]
                if let Some(Err(failure)) = self.scan_write_preflight(function, inst_id, frame) {
                    self.p0_s2_first_failure.get_or_insert(failure);
                    #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                    self.cleanup_before_execution(function, FailureSite::Instruction { block: current_block, instruction: inst_id }, frame)?;
                    *scan_cleanup_completed = true;
                    #[cfg(test)] self.p0_s2_source_phase_for_test(2);
                    return Err(String::new());
                }
                #[cfg(target_pointer_width = "64")]
                if let Some(Err(failure)) = self.scan_project_preflight(function, inst_id, frame) {
                    self.p0_s2_first_failure.get_or_insert(failure);
                    #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                    self.cleanup_before_execution(function, FailureSite::Instruction { block: current_block, instruction: inst_id }, frame)?;
                    *scan_cleanup_completed = true;
                    #[cfg(test)] self.p0_s2_source_phase_for_test(2);
                    return Err(String::new());
                }
                #[cfg(target_pointer_width = "64")]
                if let Some(Err(failure)) = self.scan_borrow_preflight(function, inst_id, frame) {
                    self.p0_s2_first_failure.get_or_insert(failure);
                    #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                    self.cleanup_before_execution(function, FailureSite::Instruction { block: current_block, instruction: inst_id }, frame)?;
                    *scan_cleanup_completed = true;
                    #[cfg(test)] self.p0_s2_source_phase_for_test(2);
                    return Err(String::new());
                }
                if let Err(error) =
                    self.check_ordinary_indirect_parameters(function, inst_id, frame)
                {
                    // No argument handoff or callee execution occurred. This
                    // distinct terminal must not run the post-consumption row.
                    return Err(self.reject_ordinary_indirect_before_handoff(
                        function,
                        FailureSite::Instruction {
                            block: current_block,
                            instruction: inst_id,
                        },
                        frame,
                        error,
                    ));
                }
                if let Err(error) = self.execute_instruction(function, inst_id, frame) {
                    // Typed S2 failures are fixed by the instruction before unwinding.
                    // Observe that status once, before any required frame cleanup.
                    #[cfg(all(test, target_pointer_width = "64"))]
                    if self.p0_s2_prepared.is_some()
                        && self.p0_s2_first_failure.is_some()
                        && !self.p0_s2_source_trace.phases
                            [..usize::from(self.p0_s2_source_trace.phase_count)]
                            .contains(&1)
                    {
                        self.p0_s2_source_phase_for_test(1);
                    }
                    self.cleanup_failed_instruction(function, current_block, inst_id, frame)
                        .map_err(|cleanup| {
                            #[cfg(target_pointer_width = "64")]
                            if self.p0_scan_frames.is_some() {
                                self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                                return String::new();
                            }
                            format!("{error}; interpreter cleanup failed: {cleanup}")
                        })?;
                    *scan_cleanup_completed = true;
                    #[cfg(all(test, target_pointer_width = "64"))]
                    if self.p0_s2_prepared.is_some() {
                        self.p0_s2_source_phase_for_test(2);
                    }
                    return Err(error);
                }
                // The SCAN WRITE/TAKE guard already published every checked
                // result. Do not re-enter fallible/growing generic publication.
                #[cfg(target_pointer_width = "64")]
                let write_published = self.p0_scan_frames.is_some() && matches!(
                    &function.instructions[inst_id].operation,
                    Instruction::P0S2 { operation: crate::lir::types::P0S2Operation::Write, .. }
                        | Instruction::P0Project { owner: Some(_), .. }
                        | Instruction::P0Project { owner: None, .. }
                );
                #[cfg(not(target_pointer_width = "64"))]
                let write_published = false;
                if !write_published {
                    Self::bind_owned_values(function, &function.instructions[inst_id].results, frame)?;
                }
                #[cfg(all(test, target_pointer_width = "64"))]
                self.p0_s2_cut_after_instruction_for_test(frame.function,&function.instructions[inst_id].operation);
            }

            // Execute terminator
            #[cfg(all(test, target_pointer_width = "64"))]
            self.p0_s2_cut_before_step_for_test(frame.function,None);
            let term_data = function.blocks[current_block]
                .terminator
                .as_ref()
                .clone()
                .ok_or_else(|| "Block has no terminator".to_string())?;

            if let Err(error) = self.consume_step() {
                // H15-M01: the same exact-row rule applies at the terminator,
                // including a successor-owner row after a committed WRITE.
                #[cfg(target_pointer_width = "64")]
                if self.p0_scan_frames.is_some() {
                    self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterWork);
                    #[cfg(test)] self.p0_s2_source_phase_for_test(1);
                    self.cleanup_before_execution(function,
                        FailureSite::Terminator { block: current_block }, frame)?;
                    *scan_cleanup_completed = true;
                    #[cfg(test)] self.p0_s2_source_phase_for_test(2);
                    return Err(error);
                }
                #[cfg(all(test, target_pointer_width = "64"))]
                if self.p0_s2_prepared.is_some() {self.p0_s2_source_phase_for_test(1);}
                if self.module.private_p0_s1.is_some() {
                    self.cleanup_before_execution(
                        function,
                        FailureSite::Terminator {
                            block: current_block,
                        },
                        frame,
                    )?;
                    *scan_cleanup_completed = true;
                } else if !self.private_store_active() {
                    return Err(self.reject_ordinary_fuel_before_execution(
                        function,
                        FailureSite::Terminator {
                            block: current_block,
                        },
                        frame,
                        error,
                    ));
                }
                #[cfg(all(test, target_pointer_width = "64"))]
                if self.p0_s2_prepared.is_some() {self.p0_s2_source_phase_for_test(2);}
                return Err(error);
            }
            #[cfg(target_pointer_width = "64")]
            if let Some(Err(failure)) = self.scan_selector_preflight(&term_data.operation, frame) {
                self.p0_s2_first_failure.get_or_insert(failure);
                self.scan_edge_refusal_cleanup(function, current_block, frame)?;
                *scan_cleanup_completed = true;
                return Err(String::new());
            }
            match &term_data.operation {
                Terminator::Return { values } => {
                    #[cfg(target_pointer_width = "64")]
                    if self.p0_scan_frames.is_some() {
                        let depth = self.call_depth as usize;
                        if let Some((ordinal, row)) = self.p0_scan_entry.as_ref().and_then(|entry|
                            entry.initializers.iter().copied().enumerate().find(|(_, row)| row.initializer == frame.function)) {
                            let view = self.scan_initializer_return_view(function, values, frame);
                            #[cfg(test)] let view={
                                let mut view=view;
                                if matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::InitializerReturn { initializer, .. }) if initializer==frame.function) {
                                    let Some(P0S2SourceFault::InitializerReturn { field, .. })=self.p0_s2_source_fault.take() else { unreachable!(); };
                                    match field {
                                        InitializerReturnFault::ExtraLane=>view.lanes=3,
                                        InitializerReturnFault::WrongCode=>view.code=self.p0_scan_entry.map(|e|e.entry),
                                        InitializerReturnFault::ForeignSlot=>view.slot=Some(1-ordinal),
                                        InitializerReturnFault::SharedEnvironment=>view.strong=2,
                                        InitializerReturnFault::ForeignCapture=>view.capture_code=self.p0_scan_entry.map(|e|e.entry),
                                        InitializerReturnFault::ExtraOwner=>view.live_owners=2,
                                    }
                                }
                                view
                            };
                            #[cfg(test)] self.p0_scan_release_trace.push(ScanReleaseEvent::Initializer {
                                function:frame.function,clause:view.check(ordinal,row).err().unwrap_or(0),strong:view.strong });
                            let prepared = scan_owner::CheckedInitializerReturn::prepare(
                                self.p0_scan_frames.as_mut().unwrap(), depth, frame, values, view, ordinal, row);
                            match prepared {
                                Ok(checked) => return Ok(checked.commit()),
                                Err(_) => {
                                    self.p0_s2_first_failure.get_or_insert(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass);
                                    self.scan_edge_refusal_cleanup(function, current_block, frame)?;
                                    *scan_cleanup_completed = true;
                                    return Err(String::new());
                                }
                            }
                        }
                        let prepared = match self.p0_s2_prepared.as_ref() {
                            Some(store) => scan_owner::CheckedScanReturn::prepare(
                                self.p0_scan_frames.as_mut().unwrap(), depth,
                                function, values, frame, store),
                            None => Err(crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass),
                        };
                        match prepared {
                            Ok(checked) => return Ok(checked.commit()),
                            Err(failure) => {
                                self.p0_s2_first_failure.get_or_insert(failure);
                                self.scan_edge_refusal_cleanup(function, current_block, frame)?;
                                *scan_cleanup_completed = true;
                                return Err(String::new());
                            }
                        }
                    }
                    let mut rets = SmallVec::new();
                    for vid in values {
                        rets.push(
                            frame.values[*vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized SSA value returned".to_string())?,
                        );
                    }
                    return Ok(rets);
                }
                Terminator::Jump { target, args } => {
                    #[cfg(target_pointer_width = "64")]
                    if let Some(moved) = self.scan_edge_transfer(function,
                        crate::lir::provenance::CfgEdgeId { source: current_block, successor_ordinal: 0 },
                        *target, args.as_slice(), frame) {
                        if let Err(error) = moved {
                            self.scan_edge_refusal_cleanup(function, current_block, frame)?;
                            *scan_cleanup_completed = true;
                            return Err(error);
                        }
                        current_block = *target;
                        continue;
                    }
                    let target_params = &function.blocks[*target].params;
                    if args.len() != target_params.len() {
                        return Err("Jump argument count mismatch".to_string());
                    }
                    // L1 (C220-04): the loop class moves this transfer through
                    // its secured buffer; the ordinary transfer below is unchanged.
                    #[cfg(target_pointer_width = "64")]
                    if let Some(moved) = self.p0_l1_transfer_args(&target_params[..], &args[..], frame) {
                        moved?;
                        current_block = *target;
                        continue;
                    }

                    let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                    for arg_vid in args {
                        resolved_args.push(
                            frame.values[*arg_vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized jump arg".to_string())?,
                        );
                    }

                    for (param, arg) in target_params.iter().zip(resolved_args.into_iter()) {
                        frame.values[*param] = Some(arg);
                    }

                    current_block = *target;
                }
                Terminator::Branch {
                    condition,
                    then_target,
                    then_args,
                    else_target,
                    else_args,
                } => {
                    let cond_val = frame.values[*condition]
                        .clone()
                        .ok_or_else(|| "Uninitialized branch condition".to_string())?;

                    let cond = match cond_val {
                        RuntimeValue::I64(v) => v != 0,
                        RuntimeValue::Poison(r) => {
                            return Err(format!("PoisonedBranchCondition: {:?}", r));
                        }
                        _ => return Err(format!("InvalidBranchCondition: {:?}", cond_val)),
                    };

                    let (target, args) = if cond {
                        (then_target, then_args)
                    } else {
                        (else_target, else_args)
                    };

                    #[cfg(target_pointer_width = "64")]
                    if let Some(moved) = self.scan_edge_transfer(function,
                        crate::lir::provenance::CfgEdgeId { source: current_block,
                            successor_ordinal: if cond { 0 } else { 1 } },
                        *target, args.as_slice(), frame) {
                        if let Err(error) = moved {
                            self.scan_edge_refusal_cleanup(function, current_block, frame)?;
                            *scan_cleanup_completed = true;
                            return Err(error);
                        }
                        current_block = *target;
                        continue;
                    }
                    let target_params = &function.blocks[*target].params;
                    // L1 (C220-04): as for Jump.
                    #[cfg(target_pointer_width = "64")]
                    if let Some(moved) = self.p0_l1_transfer_args(&target_params[..], &args[..], frame) {
                        moved?;
                        current_block = *target;
                        continue;
                    }
                    let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                    for arg_vid in args {
                        resolved_args.push(
                            frame.values[*arg_vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized branch arg".to_string())?,
                        );
                    }

                    for (param, arg) in target_params.iter().zip(resolved_args.into_iter()) {
                        frame.values[*param] = Some(arg);
                    }

                    current_block = *target;
                }
                Terminator::Trap { code } => {
                    let first_error = format!("Trap {}", code);
                    if self.module.private_p0_s1.is_none() && !self.private_store_active() {
                        // The primary status is selected first. Reuse the exact
                        // admitted terminal row, including unrelated owners in
                        // canonical order; do not invent a physical-glue route.
                        let cleanup: Result<(), String> = (|| {
                            let report = self
                                .ownership_report
                                .function(frame.function)
                                .ok_or("ordinary terminal cleanup lacks ownership report")?;
                            let site = FailureSite::Terminator {
                                block: current_block,
                            };
                            let row = report
                                .exceptional_terminals()
                                .iter()
                                .find(|row| row.site() == site)
                                .ok_or("ordinary terminal cleanup lacks exact terminal row")?;
                            if row.policy() != crate::lir::ownership_validator::ExceptionalTerminalPolicy::RecoverableStatus
                                || row.terminal() != (crate::lir::ownership_validator::ExceptionalTerminalKind::Trap { code: *code })
                            {
                                return Err("ordinary terminal cleanup policy/status differs".into());
                            }
                            let actions = row.actions().to_vec();
                            self.execute_validated_cleanup_actions(function, actions, frame)?;
                            Ok(())
                        })();
                        if let Err(cleanup) = cleanup {
                            return Err(format!(
                                "{first_error}; interpreter cleanup failed: {cleanup}"
                            ));
                        }
                    }
                    return Err(first_error);
                }
                Terminator::AbortInvalidSumTag {
                    layout,
                    observed_tag,
                } => {
                    let tag = frame.values[*observed_tag]
                        .clone()
                        .ok_or_else(|| "Uninitialized corrupt sum tag".to_string())?
                        .as_i64()?;
                    return Err(format!(
                        "CorruptedRuntimeInvariant: materialized sum {layout:?} has tag {tag}"
                    ));
                }
                Terminator::Unreachable => {
                    return Err("Reached unreachable code".to_string());
                }
                Terminator::Switch {
                    discriminant,
                    arms,
                    default_target,
                    default_args,
                } => {
                    let tag = frame.values[*discriminant]
                        .clone()
                        .ok_or_else(|| "Uninitialized switch discriminant".to_string())?
                        .as_i64()?;
                    let selected = u64::try_from(tag)
                        .ok()
                        .and_then(|tag| arms.iter().find(|arm| arm.value == tag));
                    let (target, args) = selected
                        .map(|arm| (&arm.target, &arm.args))
                        .unwrap_or((default_target, default_args));
                    #[cfg(target_pointer_width = "64")]
                    if self.p0_scan_frames.is_some() {
                        let ordinal = u64::try_from(tag).ok().and_then(|tag| arms.iter().position(|arm| arm.value == tag))
                            .unwrap_or(arms.len());
                        let moved = u16::try_from(ordinal).map_err(|_| self.scan_buffer_nonpass())
                            .and_then(|successor_ordinal| self.scan_edge_transfer(function,
                                crate::lir::provenance::CfgEdgeId { source: current_block, successor_ordinal },
                                *target, args.as_slice(), frame).unwrap());
                        if let Err(error) = moved {
                            self.scan_edge_refusal_cleanup(function, current_block, frame)?;
                            *scan_cleanup_completed = true;
                            return Err(error);
                        }
                        current_block = *target;
                        continue;
                    }
                    let target_params = &function.blocks[*target].params;
                    if args.len() != target_params.len() {
                        return Err("Switch argument count mismatch".to_string());
                    }
                    // L1 (C220-04): as for Jump.
                    #[cfg(target_pointer_width = "64")]
                    if let Some(moved) = self.p0_l1_transfer_args(&target_params[..], &args[..], frame) {
                        moved?;
                        current_block = *target;
                        continue;
                    }
                    let resolved = args
                        .iter()
                        .map(|argument| {
                            frame.values[*argument]
                                .clone()
                                .ok_or_else(|| "Uninitialized switch argument".to_string())
                        })
                        .collect::<Result<SmallVec<[RuntimeValue; 4]>, _>>()?;
                    for (parameter, value) in target_params.iter().zip(resolved) {
                        frame.values[*parameter] = Some(value);
                    }
                    current_block = *target;
                }
            }
        }
    }

    fn evaluate_integer_primitive(
        &mut self,
        primitive: crate::pcg::primitive::PrimitiveId,
        operands: &[i64],
        division_operation: bool,
    ) -> Result<RuntimeValue, String> {
        #[cfg(target_pointer_width = "64")]
        if self.p0_s2_prepared.is_some() {
            // Every admitted LIR integer opcode supplies one or two operands.
            // Inline operands avoid a heap dependency even when finding a failure.
            // The type-sized holder cannot spill, even if a future caller has
            // the wrong arity. Refuse before filling it; use the shared core.
            if operands.len()>2 {
                return self.p0_s2_primitive_result(ConstantEvaluation::Unsupported,division_operation);
            }
            let mut words=[PrimitiveConstant::I64(0);2];
            for (slot,value) in words.iter_mut().zip(operands) {
                *slot=PrimitiveConstant::I64(*value);
            }
            let evaluation=crate::compiler::primitive_semantics::evaluate_materialized_primitive_constant(
                primitive,&words[..operands.len()],&PrimitiveEvaluationContext {
                target:self.module.selected_target.compact_fingerprint(),
                integer_semantics:IntegerSemantics::ExactI64,
                float_semantics:FloatSemantics::Unsupported,
            });
            return self.p0_s2_primitive_result(evaluation,division_operation);
        }
        let operands = operands
            .iter()
            .map(|value| Some(PrimitiveConstant::I64(*value)))
            .collect::<Vec<_>>();
        primitive_result_as_runtime(
            evaluate_primitive_constant(
                primitive,
                &operands,
                &PrimitiveEvaluationContext {
                    target: self.module.selected_target.compact_fingerprint(),
                    integer_semantics: IntegerSemantics::ExactI64,
                    float_semantics: FloatSemantics::Unsupported,
                },
            ),
            division_operation,
        )
    }

    #[cfg(target_pointer_width = "64")]
    fn p0_s2_primitive_result(&mut self, evaluation:ConstantEvaluation,
        division_operation:bool) -> Result<RuntimeValue,String> {
        use crate::lir::types::p0_s2::P0S2Failure as F;
        let failure=match evaluation {
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow)=>Some(F::IntegerOverflow),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerDivisionByZero)=>Some(if division_operation {F::DivisionByZero} else {F::ModuloByZero}),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::SignedDivisionOverflow)=>Some(F::SignedDivisionOverflow),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::InvalidShiftCount)=>Some(F::InvalidShiftCount),
            ConstantEvaluation::NotConstant | ConstantEvaluation::Unsupported=>Some(F::UnsupportedPrimitive),
            ConstantEvaluation::Value(_)=>None,
        };
        if let Some(failure)=failure {
            self.p0_s2_first_failure.get_or_insert(failure);
            #[cfg(test)]
            self.p0_s2_source_phase_for_test(1);
            return Err(String::new());
        }
        // All failing cases were captured without a String. Only values reach
        // the unchanged formatter's nonallocating successful arms.
        primitive_result_as_runtime(evaluation,division_operation)
    }

    fn execute_instruction(
        &mut self,
        function: &LirFunction,
        inst_id: InstId,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        let inst_data = function
            .instructions
            .get(inst_id)
            .clone()
            .ok_or_else(|| "Instruction not found".to_string())?;

        match &inst_data.operation {
            Instruction::P0Project { values, owner, .. } => {
                #[cfg(target_pointer_width = "64")]
                if let Some(result) = self.scan_project(function, inst_id, frame) { return result; }
                #[cfg(target_pointer_width = "64")]
                if let Some(result) = self.scan_borrow(function, inst_id, frame) { return result; }
                if let Some(owner) = owner {
                    match frame.values[*owner].clone() {
                        Some(RuntimeValue::P0Sequence(handle)) => {
                            self.p0_s1.as_ref()
                                .ok_or_else(|| "P0-S1 profile was not selected".to_string())?
                                .length(handle).map_err(|e| e.to_string())?;
                        }
                        #[cfg(target_pointer_width = "64")]
                        Some(RuntimeValue::P0S2Owner(token)) if self.p0_s2_prepared.is_some() => {
                            // W2 WP-I (C229-03): a typed store error fixes the first
                            // status, as the S2a primitive path does; the outer path
                            // formats it only after the required cleanup.
                            let failure = &mut self.p0_s2_first_failure;
                            self.p0_s2_prepared.as_ref()
                                .ok_or_else(|| "P0-S2 arena missing".to_string())?
                                .source_length(token).map_err(|e| { failure.get_or_insert(e); String::new() })?;
                        }
                        _ => return Err("P0 taking selection has no runtime owner".into()),
                    }
                }
                #[cfg(target_pointer_width = "64")]
                let successor = if let Some(owner) = owner {
                    if let Some(RuntimeValue::P0S2Owner(token)) = frame.values[*owner].clone() {
                        let failure = &mut self.p0_s2_first_failure;
                        let store = self.p0_s2_prepared.as_mut().unwrap();
                        // W2-C11: the fixed fault reaches the actual checked
                        // generation increment at its exhausted bound, once.
                        #[cfg(test)]
                        let transfer = if self.p0_l1_loop_fault == Some(P0L1LoopFault::ExhaustTransfer) {
                            self.p0_l1_loop_fault = None;
                            store.source_transfer_exhausted_for_test(token)
                        } else {
                            store.source_transfer(token)
                        };
                        #[cfg(not(test))]
                        let transfer = store.source_transfer(token);
                        Some((token, transfer.map_err(|e| { failure.get_or_insert(e); String::new() })?))
                    } else { None }
                } else { None };
                for (&input, &result) in values.iter().zip(&inst_data.results) {
                    frame.values[result] = Some(
                        frame.values[input]
                            .clone()
                            .ok_or_else(|| "P0-S1 whole-field operand missing".to_string())?,
                    );
                    #[cfg(target_pointer_width = "64")]
                    if let Some((old, new)) = successor {
                        if frame.values[result] == Some(RuntimeValue::P0S2Owner(old)) {
                            frame.values[result] = Some(RuntimeValue::P0S2Owner(new));
                        }
                    }
                }
                if let Some(owner) = owner {
                    if let Some(atom) = function.values[*owner].ownership_atom.expand() {
                        frame.owned_values[atom] = None;
                    }
                    frame.values[*owner] = None;
                }
            }
            Instruction::P0S2 { operation, operands } => {
                #[cfg(target_pointer_width = "64")]
                if let Some(result) = self.scan_write(function, inst_id, frame) { return result; }
                #[cfg(not(target_pointer_width = "64"))]
                return Err("S2a requires the selected 64-bit interpreter ABI".into());
                #[cfg(target_pointer_width = "64")]
                {
                    use crate::lir::types::P0S2Operation as P;
                    if self.p0_s2_prepared.is_none() { return Err("P0-S2 prepared owner missing".into()); }
                    let arity = match operation { P::Import => 1, P::Read | P::ReadTask => 2, P::Write => 3 };
                    if operands.len() != arity || inst_data.results.len() != 1 {
                        return Err("P0-S2 exact runtime operand/result census differs".into());
                    }
                    let a = frame.values[operands[0]].clone()
                        .ok_or_else(|| "P0-S2 uninitialized operand".to_string())?;
                    // All scalar extraction is before any store effect.
                    let index = if *operation == P::Import { None } else { Some(unary_i64_operand(frame, operands[1])?) };
                    let value = if *operation == P::Write { Some(unary_i64_operand(frame, operands[2])?) } else { None };
                    let failure = &mut self.p0_s2_first_failure;
                    let store = self.p0_s2_prepared.as_mut().ok_or_else(|| "P0-S2 prepared arena missing".to_string())?;
                    let result = match (operation, a) {
                        (P::Import, RuntimeValue::I64(slot)) => store.source_task(slot).map(RuntimeValue::P0S2Task),
                        (P::ReadTask, RuntimeValue::P0S2Task(token)) => store.source_read(token, true, index.unwrap()).map(RuntimeValue::I64),
                        (P::Read, RuntimeValue::P0S2Owner(token)) => {
                            let read=store.source_read(token, false, index.unwrap());
                            #[cfg(test)] if self.p0_scan_frames.is_some() && let Ok(value)=read {
                                self.p0_scan_release_trace.read(index.unwrap(),value);
                            }
                            read.map(RuntimeValue::I64)
                        },
                        (P::Write, RuntimeValue::P0S2Owner(token)) => {
                            if self.p0_scan_frames.is_some() {
                                Self::scan_write_owner_binding(function, operands[0], token, frame)
                                    .map_err(|e| { failure.get_or_insert(e); String::new() })?;
                            }
                            #[cfg(test)] let before=store.source_payload_identity_for_test(token).map_err(|e| {failure.get_or_insert(e);String::new()})?;
                            let written=store.source_write(token,index.unwrap(),value.unwrap());
                            #[cfg(test)] if let Ok(next)=written {
                                let after=store.source_payload_identity_for_test(next).map_err(|e| {failure.get_or_insert(e);String::new()})?;
                                self.p0_s2_source_trace.write_identity=Some((before.0,before.1,after.0,after.1));
                            }
                            written.map(RuntimeValue::P0S2Owner)
                        },
                        _ => return Err("P0-S2 runtime ownership/mode carrier mismatch".into()),
                    }.map_err(|e| { failure.get_or_insert(e); String::new() })?;
                    if *operation == P::Write {
                        if let Some(atom) = function.values[operands[0]].ownership_atom.expand() { frame.owned_values[atom] = None; }
                        frame.values[operands[0]] = None;
                    }
                    frame.values[inst_data.results[0]] = Some(result);
                }
            }
            #[cfg(target_pointer_width = "64")]
            Instruction::P0S1 { operation, input } if self.p0_s2_prepared.is_some() => {
                #[cfg(not(target_pointer_width = "64"))]
                return Err("S2a requires the selected 64-bit interpreter ABI".into());
                #[cfg(target_pointer_width = "64")]
                {
                    use crate::lir::types::P0S1Operation as P;
                    let failure = &mut self.p0_s2_first_failure;
                    let store = self.p0_s2_prepared.as_mut().ok_or_else(|| "P0-S2 prepared arena missing".to_string())?;
                    if *operation == P::NewZero {
                        let length = unary_i64_operand(frame, *input)?;
                        let owner = store.source_new_zero(length).map_err(|e| { failure.get_or_insert(e); String::new() })?;
                        frame.values[inst_data.results[0]] = Some(RuntimeValue::P0S2Owner(owner));
                    } else {
                        let Some(RuntimeValue::P0S2Owner(owner)) = frame.values[*input].clone() else {
                            return Err("P0-S2 owner carrier mismatch".into());
                        };
                        match operation {
                            P::Length => frame.values[inst_data.results[0]] = Some(RuntimeValue::I64(store.source_length(owner).map_err(|e| { failure.get_or_insert(e); String::new() })?)),
                            P::Transfer => frame.values[inst_data.results[0]] = Some(RuntimeValue::P0S2Owner(store.source_transfer(owner).map_err(|e| { failure.get_or_insert(e); String::new() })?)),
                            // L1 R10 (C227-01): the fixed fault keeps this first owner live in
                            // the store; the frame still forgets it below, as for a release.
                            #[cfg(test)]
                            P::Drop if self.p0_l1_loop_fault==Some(P0L1LoopFault::KeepOwner) => self.p0_l1_loop_fault=None,
                            P::Drop => {
                                store.source_release_recorded(owner, #[cfg(test)] &mut self.p0_s2_source_trace.prefix).map_err(|e| { failure.get_or_insert(e); String::new() })?;
                                #[cfg(test)] if self.p0_scan_frames.is_some() { self.p0_scan_release_trace.push(ScanReleaseEvent::SemanticDrop {function:frame.function,instruction:inst_id,token:owner}); }
                            },
                            P::NewZero => unreachable!(),
                        }
                        if matches!(operation, P::Drop | P::Transfer) {
                            if let Some(atom) = function.values[*input].ownership_atom.expand() { frame.owned_values[atom] = None; }
                            frame.values[*input] = None;
                        }
                    }
                }
            }
            Instruction::P0S1 { operation, input } => {
                use crate::lir::types::P0S1Operation as P;
                if *operation == P::NewZero {
                    let length = unary_i64_operand(frame, *input)?;
                    // Initialization is charged to this explicitly selected
                    // profile. The ordinary instruction step remains unchanged.
                    let handle = self
                        .p0_s1
                        .as_mut()
                        .ok_or_else(|| "P0-S1 profile was not selected".to_string())?
                        .new_zero(length)
                        .map_err(|e| format!("P0-S1 status {}: {e}", e.status()))?;
                    #[cfg(test)]
                    {
                        // Observe the real backing cells, without allocating a
                        // mirror buffer or adding publication/cleanup authority.
                        let words = self
                            .p0_s1
                            .as_ref()
                            .unwrap()
                            .initialized_words_for_test(handle)
                            .map_err(|e| e.to_string())?;
                        assert!(words.iter().all(|word| *word == 0));
                        self.p0_s1_observed_zero_words += words.len() as u64;
                    }
                    frame.values[inst_data.results[0]] = Some(RuntimeValue::P0Sequence(handle));
                } else {
                    let Some(RuntimeValue::P0Sequence(handle)) = frame.values[*input].clone()
                    else {
                        return Err("P0-S1 runtime carrier mismatch".into());
                    };
                    let store = self
                        .p0_s1
                        .as_mut()
                        .ok_or_else(|| "P0-S1 profile was not selected".to_string())?;
                    match operation {
                        P::Length => {
                            frame.values[inst_data.results[0]] = Some(RuntimeValue::I64(
                                store.length(handle).map_err(|e| e.to_string())?,
                            ))
                        }
                        P::Transfer => {
                            store.length(handle).map_err(|e| e.to_string())?;
                            frame.values[inst_data.results[0]] =
                                Some(RuntimeValue::P0Sequence(handle));
                        }
                        P::Drop => store.release(handle).map_err(|e| e.to_string())?,
                        P::NewZero => unreachable!(),
                    }
                    if matches!(operation, P::Drop | P::Transfer) {
                        if let Some(atom) = function.values[*input].ownership_atom.expand() {
                            frame.owned_values[atom] = None;
                        }
                        frame.values[*input] = None;
                    }
                }
            }
            Instruction::Poison { reason, .. } => {
                let res = inst_data.results[0];
                frame.values[res] = Some(RuntimeValue::Poison(reason.clone()));
            }
            Instruction::ConstructSum {
                layout,
                variant,
                payload,
            } => {
                let layout = self
                    .module
                    .materialized_sum_layouts
                    .get(*layout)
                    .ok_or_else(|| format!("missing materialized sum layout {layout:?}"))?;
                if inst_data.results.len() != layout.variant_regions[1].component_range.end {
                    return Err("ConstructSum result shape mismatch".into());
                }
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::I64(i64::from(variant.tag())));
                let active = &layout.variant_regions[variant.ordinal()];
                if payload.len() != active.component_range.len() {
                    return Err("ConstructSum payload shape mismatch".into());
                }
                for (result_index, result) in inst_data.results.iter().copied().enumerate().skip(1)
                {
                    if active.component_range.contains(&result_index) {
                        let payload_index = result_index - active.component_range.start;
                        frame.values[result] = frame.values[payload[payload_index]].clone();
                    } else {
                        let inactive = 1 - variant.ordinal();
                        let slot = result_index
                            .saturating_sub(layout.variant_regions[inactive].component_range.start);
                        frame.values[result] =
                            Some(RuntimeValue::Poison(PoisonReason::InactiveSumPayload {
                                variant: inactive as u32,
                                slot: slot as u16,
                            }));
                    }
                }
            }
            Instruction::IConst { value } => {
                let res = inst_data.results[0];
                frame.values[res] = Some(RuntimeValue::I64(*value));
            }
            Instruction::IAddChecked { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64AddChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IAddWrapping { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64AddWrapping,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IAddSaturating { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64AddSaturating,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::ISubChecked { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64SubChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::ISubWrapping { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64SubWrapping,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::ISubSaturating { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64SubSaturating,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IMulChecked { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64MulChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IMulWrapping { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64MulWrapping,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IMulSaturating { lhs, rhs } => {
                let (left, right) = binary_i64_operands(frame, *lhs, *rhs)?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64MulSaturating,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::INegChecked { value }
            | Instruction::INegWrapping { value }
            | Instruction::INegSaturating { value } => {
                let operand = unary_i64_operand(frame, *value)?;
                let primitive = match &inst_data.operation {
                    Instruction::INegChecked { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64NegChecked
                    }
                    Instruction::INegWrapping { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64NegWrapping
                    }
                    Instruction::INegSaturating { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64NegSaturating
                    }
                    _ => unreachable!(),
                };
                frame.values[inst_data.results[0]] =
                    Some(self.evaluate_integer_primitive(primitive, &[operand], false)?);
            }
            Instruction::IDivChecked { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64DivChecked,
                    &[left, right],
                    true,
                )?);
            }
            Instruction::IModChecked { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] = Some(self.evaluate_integer_primitive(
                    crate::pcg::primitive::PrimitiveId::I64ModChecked,
                    &[left, right],
                    false,
                )?);
            }
            Instruction::IShiftLeftChecked { value, count }
            | Instruction::IShiftRightChecked { value, count } => {
                let (value, count) = binary_i64_operands(frame, *value, *count)?;
                let primitive = match &inst_data.operation {
                    Instruction::IShiftLeftChecked { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64ShiftLeftChecked
                    }
                    Instruction::IShiftRightChecked { .. } => {
                        crate::pcg::primitive::PrimitiveId::I64ShiftRightChecked
                    }
                    _ => unreachable!(),
                };
                frame.values[inst_data.results[0]] =
                    Some(self.evaluate_integer_primitive(primitive, &[value, count], false)?);
            }
            Instruction::ICmp { cond, lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                let primitive = match cond {
                    crate::lir::inst::IntCondition::Eq => crate::pcg::primitive::PrimitiveId::I64Eq,
                    crate::lir::inst::IntCondition::Ne => crate::pcg::primitive::PrimitiveId::I64Ne,
                    crate::lir::inst::IntCondition::Lt => crate::pcg::primitive::PrimitiveId::I64Lt,
                    crate::lir::inst::IntCondition::Le => crate::pcg::primitive::PrimitiveId::I64Le,
                    crate::lir::inst::IntCondition::Gt => crate::pcg::primitive::PrimitiveId::I64Gt,
                    crate::lir::inst::IntCondition::Ge => crate::pcg::primitive::PrimitiveId::I64Ge,
                };
                frame.values[inst_data.results[0]] =
                    Some(self.evaluate_integer_primitive(primitive, &[left, right], false)?);
            }
            Instruction::CallStatic {
                function: callee_id,
                args,
            } => {
                #[cfg(target_pointer_width = "64")]
                if let Some(result) = self.scan_call(function, *callee_id, &self.module.functions[*callee_id].abi_signature.params, args, &inst_data.results, frame) {
                    result?; return Ok(());
                }
                let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                for arg_vid in args {
                    resolved_args.push(
                        frame.values[*arg_vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized call arg".to_string())?,
                    );
                }

                let rets = self.call(*callee_id, &resolved_args)?;

                if rets.len() != inst_data.results.len() {
                    return Err("Call return count mismatch".to_string());
                }

                for (res_vid, ret_val) in inst_data.results.iter().zip(rets.into_iter()) {
                    frame.values[*res_vid] = Some(ret_val);
                }
            }
            Instruction::FunctionRef {
                function: target_fn,
            } => {
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Function(*target_fn));
            }
            Instruction::StaticDictionaryRef { dictionary } => {
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::StaticDictionary(*dictionary));
            }
            Instruction::LoadDictionaryMethod {
                dictionary,
                schema,
                method,
                ..
            } => {
                let RuntimeValue::StaticDictionary(dictionary) = frame.values[*dictionary]
                    .clone()
                    .ok_or_else(|| "Uninitialized dictionary".to_string())?
                else {
                    return Err("Dictionary method load requires a dictionary value".into());
                };
                let layout = self
                    .module
                    .dictionary_layouts
                    .get(*schema)
                    .ok_or_else(|| "Missing dictionary layout".to_string())?;
                let mapping = layout
                    .methods
                    .iter()
                    .find(|mapping| mapping.logical_ordinal == *method)
                    .ok_or_else(|| "Missing dictionary method mapping".to_string())?;
                let dictionary_data = self
                    .module
                    .static_dictionaries
                    .entries
                    .get(dictionary)
                    .ok_or_else(|| "Missing static dictionary data".to_string())?;
                let method = dictionary_data
                    .methods
                    .iter()
                    .find(|method| method.theory_operation == mapping.theory_operation)
                    .ok_or_else(|| "Missing static dictionary method".to_string())?;
                let environment =
                    if let Some(environment) = self.static_dictionary_environments[dictionary] {
                        environment
                    } else {
                        let environment = self.heap.environments.push(EnvironmentObject {
                            site: crate::lir::ids::ClosureSiteId::from_u32(0),
                            layout: crate::lir::ids::ClosureLayoutId::from_u32(0),
                            storage: EnvironmentStorage::Static,
                            captures: Vec::new(),
                            strong_count: u32::MAX,
                            alive: true,
                        });
                        self.static_dictionary_environments[dictionary] = Some(environment);
                        environment
                    };
                if inst_data.results.len() != 2 {
                    return Err("Dictionary method load must produce a callable pair".into());
                }
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Function(method.function));
                frame.values[inst_data.results[1]] = Some(RuntimeValue::Environment(environment));
            }
            Instruction::MakeEnvironment { plan, captures } => {
                #[cfg(target_pointer_width = "64")]
                if self.p0_s2_prepared.is_some() {
                    return self.consume_p0_s2_environment(function, inst_data, *plan, captures, frame);
                }
                let mut env = Vec::new();
                if self.module.private_p0_s1.is_some() {
                    // Allocation plus its three terminal events must fit before
                    // capture allocation or a newly owned environment is published.
                    Self::ensure_ownership_event_capacity(&self.ownership_events, true, 4)?;
                    let reserve = self
                        .p0_s1_reserve
                        .as_mut()
                        .ok_or_else(|| "P0-S1 private environment reserve missing".to_string())?;
                    if reserve.environments == 0 || reserve.capture_values < captures.len() {
                        return Err(
                            "P0-S1 private acquisition exceeds its admitted source bound".into(),
                        );
                    }
                    // Cumulative capture requests are part of the entry setup
                    // debit. No old Vec capacity is assumed free or recycled.
                    reserve.environments -= 1;
                    reserve.capture_values -= captures.len();
                    env.try_reserve_exact(captures.len())
                        .map_err(|_| "P0-S1 capture allocation failed".to_string())?;
                }
                for vid in captures {
                    env.push(
                        frame.values[*vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized capture".to_string())?,
                    );
                }

                if let Some(source) = &self.module.private_p0_s1 {
                    let closure = source
                        .closure(*plan)
                        .ok_or_else(|| "private closure source plan missing".to_string())?;
                    if env.len() != closure.scalar_representations.len() + 1
                        || !matches!(env.first(), Some(RuntimeValue::Function(code)) if *code == closure.function)
                    {
                        return Err("private closure code/capture acquisition differs".into());
                    }
                    let handle = if closure.storage == EnvironmentStorageClass::Static {
                        if let Some(handle) = self
                            .static_environments
                            .get(*plan)
                            .and_then(|handle| *handle)
                        {
                            if self.heap.environments[handle].captures != env {
                                return Err("private static context changed its actual code".into());
                            }
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                site: closure.site,
                                layout: closure.layout,
                                storage: EnvironmentStorage::Static,
                                captures: env,
                                strong_count: u32::MAX,
                                alive: true,
                            });
                            self.static_environments[*plan] = Some(handle);
                            handle
                        }
                    } else {
                        let handle = self.heap.environments.push(EnvironmentObject {
                            site: closure.site,
                            layout: closure.layout,
                            storage: EnvironmentStorage::RcHeap,
                            captures: env,
                            strong_count: 1,
                            alive: true,
                        });
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::HeapEnvironmentAllocated {
                                site: closure.site,
                                object: handle,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        handle
                    };
                    frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
                    return Ok(());
                }
                let closure_plan = self
                    .module
                    .closure_planning
                    .plans
                    .get(*plan)
                    .cloned()
                    .ok_or_else(|| format!("Missing closure plan {}", plan.as_u32()))?;
                if self
                    .module
                    .closure_planning
                    .layouts
                    .get(closure_plan.layout)
                    .is_none()
                {
                    return Err(format!(
                        "Missing closure layout {}",
                        closure_plan.layout.as_u32()
                    ));
                }
                let material_captures = closure_plan
                    .captures
                    .iter()
                    .filter(|capture| !capture.components.is_empty())
                    .count();
                if env.len() != material_captures + 1 {
                    return Err(format!(
                        "Environment plan {} expects code plus {} logical captures, got {} values",
                        plan.as_u32(),
                        material_captures,
                        env.len()
                    ));
                }
                let handle = match closure_plan.storage {
                    EnvironmentStorageClass::Static | EnvironmentStorageClass::None => {
                        if let Some(handle) = self
                            .static_environments
                            .get(*plan)
                            .and_then(|handle| *handle)
                        {
                            if self.heap.environments[handle].captures != env {
                                return Err(format!(
                                    "Static closure plan {} was initialized with different captures",
                                    plan.as_u32()
                                ));
                            }
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                site: closure_plan.site,
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Static,
                                captures: env,
                                strong_count: u32::MAX,
                                alive: true,
                            });
                            self.static_environments[*plan] = Some(handle);
                            handle
                        }
                    }
                    EnvironmentStorageClass::StackCandidate => {
                        let slot = self
                            .module
                            .closure_planning
                            .stack_slot(
                                function.source_def_id().ok_or_else(|| {
                                    "generated function cannot own a stack environment".to_string()
                                })?,
                                closure_plan.site,
                            )
                            .ok_or_else(|| {
                                format!(
                                    "Stack candidate {} has no fixed frame slot in {:?}",
                                    closure_plan.site.as_u32(),
                                    function.source_def_id()
                                )
                            })?;
                        let existing = frame
                            .stack_environments
                            .get(slot)
                            .and_then(|handle| *handle);
                        let handle = if let Some(handle) = existing {
                            if self.heap.environments[handle].alive {
                                return Err(format!(
                                    "Fixed stack environment slot {} reused while live",
                                    slot.as_u32()
                                ));
                            }
                            self.heap.environments[handle] = EnvironmentObject {
                                site: closure_plan.site,
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Stack {
                                    frame: frame.id,
                                    slot,
                                },
                                captures: env,
                                strong_count: 0,
                                alive: true,
                            };
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                site: closure_plan.site,
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Stack {
                                    frame: frame.id,
                                    slot,
                                },
                                captures: env,
                                strong_count: 0,
                                alive: true,
                            });
                            frame.stack_environments[slot] = Some(handle);
                            handle
                        };
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::StackEnvironmentInitialized {
                                site: closure_plan.site,
                                slot,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        handle
                    }
                    EnvironmentStorageClass::RcHeap => {
                        let handle = self.heap.environments.push(EnvironmentObject {
                            site: closure_plan.site,
                            layout: closure_plan.layout,
                            storage: EnvironmentStorage::RcHeap,
                            captures: env,
                            strong_count: 1,
                            alive: true,
                        });
                        Self::push_ownership_event(
                            &mut self.ownership_events,
                            OwnershipEvent::HeapEnvironmentAllocated {
                                site: closure_plan.site,
                                object: handle,
                            },
                            self.module.private_p0_s1.is_some(),
                        )?;
                        for (capture_index, capture) in closure_plan
                            .captures
                            .iter()
                            .filter(|capture| !capture.components.is_empty())
                            .enumerate()
                        {
                            if let Some(component) = capture.components.iter().find(|component| {
                                component.ownership == crate::lir::types::FieldOwnership::Owned
                            }) {
                                let operand = captures[capture_index + 1];
                                frame.values[operand] = None;
                                Self::push_ownership_event(
                                    &mut self.ownership_events,
                                    OwnershipEvent::CaptureTransferred {
                                        object: handle,
                                        field: component.field,
                                    },
                                    self.module.private_p0_s1.is_some(),
                                )?;
                            }
                        }
                        handle
                    }
                };

                frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
            }
            Instruction::LoadCapture {
                environment,
                capture,
            } => {
                let env_val = frame.values[*environment]
                    .clone()
                    .ok_or_else(|| "Missing environment parameter".to_string())?;
                if let RuntimeValue::Environment(handle) = env_val {
                    let env_obj = self
                        .heap
                        .environments
                        .get(handle)
                        .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                    if !env_obj.alive {
                        return Err("Environment reference outlived its stack frame".to_string());
                    }
                    let runtime_index = self.environment_capture_index(env_obj, *capture)?;
                    let value = env_obj.captures.get(runtime_index).ok_or_else(|| {
                        format!("logical capture {capture} is absent from environment {handle:?}")
                    })?;
                    frame.values[inst_data.results[0]] = Some(value.clone());
                } else {
                    return Err("Environment is not a RuntimeValue::Environment".to_string());
                }
            }
            Instruction::BorrowProjection { value } => {
                frame.values[inst_data.results[0]] = Some(
                    frame.values[*value]
                        .clone()
                        .ok_or_else(|| "Uninitialized borrow projection".to_string())?,
                );
            }
            Instruction::ConsumeAggregate { consume, values } => {
                let consume = function
                    .ownership_provenance
                    .aggregate_consumes
                    .get(*consume)
                    .ok_or_else(|| "Missing aggregate-consume provenance record".to_string())?;
                if values.len() != inst_data.results.len() {
                    return Err("Aggregate consume result arity mismatch".into());
                }
                let transferred = values
                    .iter()
                    .map(|value| {
                        frame.values[*value]
                            .clone()
                            .ok_or_else(|| "Uninitialized aggregate field".to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                for (&result, value) in inst_data.results.iter().zip(transferred) {
                    frame.values[result] = Some(value);
                }
                if !matches!(
                    consume.plan,
                    crate::compiler::aggregate_consume::AggregateConsumePlan::ImmortalCopy
                ) {
                    for value in values {
                        frame.values[*value] = None;
                    }
                }
            }
            Instruction::ConsumeSumVariant { values, .. } => {
                if values.len() != inst_data.results.len() {
                    return Err("Sum consume result arity mismatch".into());
                }
                let transferred = values
                    .iter()
                    .map(|value| {
                        frame.values[*value]
                            .clone()
                            .ok_or_else(|| "Uninitialized active sum field".to_string())
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                for (&result, value) in inst_data.results.iter().zip(transferred) {
                    frame.values[result] = Some(value);
                }
                for value in values {
                    frame.values[*value] = None;
                }
            }
            Instruction::TakeOwnedCaptureForDrop { .. }
            | Instruction::TakeOwnedSumFieldForDrop { .. } => {
                return Err(
                    "drop glue is executed by the RC runtime, not the LIR interpreter".into(),
                );
            }
            Instruction::CallIndirect {
                callee,
                signature,
                arguments,
            } => {
                let callee_val = frame.values[*callee]
                    .clone()
                    .ok_or_else(|| "Uninitialized callee".to_string())?;
                let function_id = if let RuntimeValue::Function(id) = callee_val {
                    id
                } else {
                    return Err(format!(
                        "Callee is not a function pointer: {:?}",
                        callee_val
                    ));
                };

                #[cfg(target_pointer_width = "64")]
                if let Some(result) = self.scan_call(function, function_id, &self.module.abi_signatures[*signature].params, arguments, &inst_data.results, frame) {
                    result?; return Ok(());
                }
                let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                for arg_vid in arguments {
                    resolved_args.push(
                        frame.values[*arg_vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized call arg".to_string())?,
                    );
                }

                let rets = self.call(function_id, &resolved_args)?;

                if !self.private_store_active() {
                    let module = self.module;
                    let actual = &module.functions[function_id];
                    let selected = &module.abi_signatures[*signature];
                    if actual
                        .abi_signature
                        .returns
                        .iter()
                        .map(|result| result.ownership)
                        .ne(selected.returns.iter().map(|result| result.ownership))
                    {
                        // A dynamic ID cannot turn a borrowed return into an
                        // owned SSA slot, or hide an actual Produced return in
                        // a trivial/borrowed slot. Reject before slot transfer,
                        // disposing with the actual callee's validated ABI.
                        let error = if rets.len() != inst_data.results.len() {
                            "Call return count mismatch".to_string()
                        } else {
                            format!(
                                "InterpreterAbiOwnershipMismatch: indirect results of {function_id}"
                            )
                        };
                        return Err(self.reject_ordinary_results(actual, &rets, error));
                    }
                }

                if rets.len() != inst_data.results.len() {
                    return Err("Call return count mismatch".to_string());
                }

                for (res_vid, ret_val) in inst_data.results.iter().zip(rets.into_iter()) {
                    frame.values[*res_vid] = Some(ret_val);
                }
            }
            Instruction::Retain { value } => {
                let RuntimeValue::Environment(handle) = frame.values[*value]
                    .clone()
                    .ok_or_else(|| "Uninitialized retain value".to_string())?
                else {
                    return Err("Retain requires an environment".to_string());
                };
                let environment = self
                    .heap
                    .environments
                    .get_mut(handle)
                    .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                if !environment.alive {
                    return Err("Retain requires a live environment".into());
                }
                if environment.storage == EnvironmentStorage::Static {
                    if inst_data.results.len() != 1 {
                        return Err("Retain must produce exactly one ownership alias".into());
                    }
                    frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
                    return Ok(());
                }
                if environment.storage != EnvironmentStorage::RcHeap {
                    return Err("Retain cannot extend a stack environment lifetime".into());
                }
                Self::ensure_ownership_event_capacity(
                    &self.ownership_events,
                    self.module.private_p0_s1.is_some(),
                    1,
                )?;
                environment.strong_count = environment
                    .strong_count
                    .checked_add(1)
                    .ok_or_else(|| "Environment retain count overflow".to_string())?;
                Self::push_ownership_event(
                    &mut self.ownership_events,
                    OwnershipEvent::Retained { object: handle },
                    self.module.private_p0_s1.is_some(),
                )?;
                if inst_data.results.len() != 1 {
                    return Err("Retain must produce exactly one ownership alias".into());
                }
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
            }
            Instruction::Release { value } => {
                match frame.values[*value]
                    .clone()
                    .ok_or_else(|| "Uninitialized release value".to_string())?
                {
                    #[cfg(target_pointer_width = "64")]
                    RuntimeValue::Environment(handle) if self.p0_scan_frames.is_some() => {
                        if self.scan_environment_slot(handle).is_none() { return Err(self.scan_buffer_nonpass()); }
                        let atom = function.values[*value].ownership_atom.expand().ok_or_else(|| self.scan_buffer_nonpass())?;
                        if frame.owned_values.get(atom).and_then(|v| *v) != Some(*value) { return Err(self.scan_buffer_nonpass()); }
                        #[cfg(test)] self.p0_s2_release_environment_observed_for_test(handle)?;
                        #[cfg(not(test))] self.release_handle(handle)?;
                        #[cfg(test)] let clear=if matches!(self.p0_s2_source_fault,Some(P0S2SourceFault::SkipReleaseAtomClear)) {
                            self.p0_s2_source_fault.take();false
                        } else {true};
                        #[cfg(not(test))] let clear=true;
                        if clear { frame.owned_values[atom] = None; }
                    }
                    #[cfg(all(test,target_pointer_width="64"))]
                    RuntimeValue::Environment(handle) if self.p0_s2_prepared.is_some() => self.p0_s2_release_environment_observed_for_test(handle)?,
                    RuntimeValue::Environment(handle) => self.release_handle(handle)?,
                    #[cfg(target_pointer_width = "64")]
                    RuntimeValue::P0S2Owner(token) => {
                        self.p0_s2_prepared.as_mut()
                            .ok_or_else(|| "P0-S2 discharge has no prepared arena".to_string())?
                            .source_release_recorded(token, #[cfg(test)] &mut self.p0_s2_source_trace.prefix).map_err(|e| e.to_string())?;
                        if let Some(atom) = function.values[*value].ownership_atom.expand() {
                            frame.owned_values[atom] = None;
                        }
                    }
                    RuntimeValue::P0Sequence(handle) => {
                        self.p0_s1
                            .as_mut()
                            .ok_or_else(|| "P0-S1 discharge has no invocation arena".to_string())?
                            .release(handle)
                            .map_err(|e| e.to_string())?;
                        if let Some(atom) = function.values[*value].ownership_atom.expand() {
                            frame.owned_values[atom] = None;
                        }
                    }
                    _ => return Err("Release requires a typed managed owner".into()),
                }
                frame.values[*value] = None;
            }
            Instruction::EndStackEnvironmentLifetime { slot } => {
                let handle = frame
                    .stack_environments
                    .get(*slot)
                    .and_then(|handle| *handle)
                    .ok_or_else(|| {
                        format!(
                            "stack environment slot {} is not initialized",
                            slot.as_u32()
                        )
                    })?;
                if !self.heap.environments[handle].alive {
                    return Err(format!(
                        "stack environment slot {} ended more than once",
                        slot.as_u32()
                    ));
                }
                self.expire_stack_environment(handle)?;
            }
            _ => return Err(format!("Unsupported instruction {:?}", inst_data.operation)),
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    mod codex_i_cp005_tests;
    use super::*;
    use crate::lir::function::{LirBlock, LirFunction, ValueData, ValueDefinition};
    use crate::lir::ids::{BlockId, LirFunctionId};
    use crate::lir::inst::{Instruction, InstructionData, Terminator, TerminatorData};
    use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};
    use smallvec::smallvec;

    fn nested_managed_environment_module() -> (LirModule, LirFunctionId) {
        use crate::compiler::closure_plan::{
            CallableKind, CaptureMode, CapturePlan, ClosurePlan, EnvironmentSchema,
            EnvironmentSchemaField, EnvironmentStorageClass,
        };
        use crate::compiler::ownership::CaptureOwnershipAction;
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueOwnership};
        use crate::lir::types::{
            AbiResult, DropAction, DropPlan, FieldOwnership, PhysicalClosureLayout, ResultOwnership,
        };
        use crate::pcg::ids::{MonoBinderId, MonoCatId};

        let mut module = LirModule::new();
        let helper_def = DefId::from_u32(0);
        let main_def = DefId::from_u32(1);
        let semantic = ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        };
        let helper_abi = AbiSignature {
            params: smallvec![],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let helper_signature = module.abi_signatures.push(helper_abi.clone());
        let mut helper = LirFunction::new_declared(
            helper_def,
            "nested.helper".into(),
            semantic.clone(),
            helper_abi,
            SourceAnchor::default(),
        );
        let helper_entry = helper.blocks.push(LirBlock::new());
        helper.entry_block = Some(helper_entry);
        helper.blocks[helper_entry].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![],
            },
            provenance: SourceAnchor::default(),
        });
        let helper_id = module.functions.push(helper);
        let outer_helper_def = DefId::from_u32(2);
        let mut outer_helper = LirFunction::new_declared(
            outer_helper_def,
            "nested.outer_helper".into(),
            semantic.clone(),
            module.abi_signatures[helper_signature].clone(),
            SourceAnchor::default(),
        );
        let outer_helper_entry = outer_helper.blocks.push(LirBlock::new());
        outer_helper.entry_block = Some(outer_helper_entry);
        outer_helper.blocks[outer_helper_entry].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![],
            },
            provenance: SourceAnchor::default(),
        });
        let outer_helper_id = module.functions.push(outer_helper);

        let inner_node = MonoCatId::from_u32(0);
        let outer_node = MonoCatId::from_u32(1);
        let inner_site = module.closure_planning.sites.push(inner_node);
        let outer_site = module.closure_planning.sites.push(outer_node);
        let inner_layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields: vec![],
            payload_size: 0,
            payload_alignment: 1,
        });
        let outer_layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields: vec![crate::lir::types::ClosureField {
                capture: crate::lir::ids::CaptureFieldId::from_u32(0),
                representation: module.representations.builtins.managed_environment,
                offset: 0,
                ownership: FieldOwnership::Owned,
            }],
            payload_size: 8,
            payload_alignment: 8,
        });
        let inner_drop = module.closure_planning.drop_plans.push(DropPlan {
            layout: inner_layout,
            actions: vec![],
        });
        module.closure_planning.drop_plan_by_layout[inner_layout] = Some(inner_drop);
        let outer_drop = module.closure_planning.drop_plans.push(DropPlan {
            layout: outer_layout,
            actions: vec![DropAction::ReleaseField {
                field: crate::lir::ids::CaptureFieldId::from_u32(0),
            }],
        });
        module.closure_planning.drop_plan_by_layout[outer_layout] = Some(outer_drop);

        let inner_plan = module.closure_planning.plans.push(ClosurePlan {
            site: inner_site,
            owner: main_def,
            helper: helper_def,
            callable_kind: CallableKind::Closure {
                helper: helper_def,
                entry_signature: Some(helper_signature),
            },
            storage: EnvironmentStorageClass::RcHeap,
            environment_representation: module.representations.builtins.managed_environment,
            layout: inner_layout,
            captures: vec![],
        });
        let outer_plan = module.closure_planning.plans.push(ClosurePlan {
            site: outer_site,
            owner: main_def,
            helper: outer_helper_def,
            callable_kind: CallableKind::Closure {
                helper: outer_helper_def,
                entry_signature: Some(helper_signature),
            },
            storage: EnvironmentStorageClass::RcHeap,
            environment_representation: module.representations.builtins.managed_environment,
            layout: outer_layout,
            captures: vec![CapturePlan {
                binder: MonoBinderId::from_u32(0),
                source_component: 0,
                source_representation: module.representations.builtins.managed_environment,
                stored_representation: module.representations.builtins.managed_environment,
                mode: CaptureMode::Retain,
                location: crate::lir::types::CaptureLocation::EnvironmentField {
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    offset: 0,
                },
                components: vec![crate::compiler::closure_plan::CaptureComponentPlan {
                    source_component: 0,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    offset: 0,
                    representation: module.representations.builtins.managed_environment,
                    ownership: FieldOwnership::Owned,
                }],
            }],
        });
        module.closure_planning.plan_by_node[inner_node] = Some(inner_plan);
        module.closure_planning.plan_by_node[outer_node] = Some(outer_plan);
        let schema_target =
            crate::compiler::target_layout::fingerprint_layout(module.target_data_layout());
        let inner_schema = module
            .closure_planning
            .environment_schemas
            .push(EnvironmentSchema {
                helper: helper_def,
                target: schema_target,
                payload_size: 0,
                payload_alignment: 1,
                fields: vec![],
            });
        module.closure_planning.schema_by_helper[helper_def] = Some(inner_schema);
        module.closure_planning.schema_by_plan[inner_plan] = Some(inner_schema);
        let outer_schema = module
            .closure_planning
            .environment_schemas
            .push(EnvironmentSchema {
                helper: outer_helper_def,
                target: schema_target,
                payload_size: 8,
                payload_alignment: 8,
                fields: vec![EnvironmentSchemaField {
                    logical_capture: 1,
                    binder: MonoBinderId::from_u32(0),
                    source_component: 0,
                    source_representation: module.representations.builtins.managed_environment,
                    stored_representation: module.representations.builtins.managed_environment,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    offset: 0,
                }],
            });
        module.closure_planning.schema_by_helper[outer_helper_def] = Some(outer_schema);
        module.closure_planning.schema_by_plan[outer_plan] = Some(outer_schema);
        module.ownership_planning.captures[inner_plan] = Some(vec![]);
        module.ownership_planning.captures[outer_plan] =
            Some(vec![CaptureOwnershipAction::RetainAndTransfer]);

        let managed = module.representations.builtins.managed_environment;
        let main_abi = AbiSignature {
            params: smallvec![],
            returns: smallvec![
                AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    ownership: ResultOwnership::Produced,
                },
                AbiResult {
                    ty: LirType::EnvironmentRef,
                    representation: managed,
                    ownership: ResultOwnership::Produced,
                }
            ],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut main = LirFunction::new_declared(
            main_def,
            "nested.main".into(),
            semantic,
            main_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut main);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let code = builder.append_instruction(
            entry,
            Instruction::FunctionRef {
                function: helper_id,
            },
            &[module.representations.builtins.function_ref],
            &[LirType::FunctionRef],
            SourceAnchor::default(),
        )[0];
        let outer_code = builder.append_instruction(
            entry,
            Instruction::FunctionRef {
                function: outer_helper_id,
            },
            &[module.representations.builtins.function_ref],
            &[LirType::FunctionRef],
            SourceAnchor::default(),
        )[0];
        let inner = builder.append_instruction(
            entry,
            Instruction::MakeEnvironment {
                plan: inner_plan,
                captures: smallvec![code],
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            inner,
            ValueOwnership::Owned {
                origin: OwnedOrigin::HeapEnvironment(inner_plan),
            },
        );
        builder.set_environment_origin(inner, Some(EnvironmentOrigin::RcHeap));
        let inner_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(
                managed,
                crate::lir::provenance::OwnershipAtomSource::HeapEnvironment(inner_plan),
            );
        builder.function_mut().values[inner].ownership_atom = Some(inner_atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec![inner],
            managed,
            Some(inner_atom),
        );
        let alias = builder.append_instruction(
            entry,
            Instruction::Retain { value: inner },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            alias,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            },
        );
        builder.set_environment_origin(alias, Some(EnvironmentOrigin::RcHeap));
        let alias_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(managed, crate::lir::provenance::OwnershipAtomSource::Retain);
        builder.function_mut().values[alias].ownership_atom = Some(alias_atom).into();
        let outer = builder.append_instruction(
            entry,
            Instruction::MakeEnvironment {
                plan: outer_plan,
                captures: smallvec![outer_code, alias],
            },
            &[managed],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        builder.set_value_ownership(
            outer,
            ValueOwnership::Owned {
                origin: OwnedOrigin::HeapEnvironment(outer_plan),
            },
        );
        builder.set_environment_origin(outer, Some(EnvironmentOrigin::RcHeap));
        let outer_atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(
                managed,
                crate::lir::provenance::OwnershipAtomSource::HeapEnvironment(outer_plan),
            );
        builder.function_mut().values[outer].ownership_atom = Some(outer_atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec![outer],
            managed,
            Some(outer_atom),
        );
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![inner, outer],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let main_id = module.functions.push(main);
        crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
        (module, main_id)
    }

    // Same-arity dynamic dispatch supplies a carrier inconsistent with the
    // selected protocol. All local SSA/ABI ownership metadata remains checked.
    // The indirect call precedes owner production, so its failure site has no
    // owned local obligation; the later static call produces the returned owners.
    fn ordinary_result_rejection_module(
        produced: bool,
        repeated: bool,
    ) -> (
        LirModule,
        LirFunctionId,
        LirFunctionId,
        LirFunctionId,
        LirFunctionId,
    ) {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueOwnership};
        use crate::lir::provenance::OwnershipAtomSource;
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, BorrowSource, ParameterOwnership,
            ResultOwnership,
        };
        use crate::pcg::callable_signature::{
            CallableEntrySignature, OwnershipConvention, SemanticObject,
        };

        assert!(!repeated || produced);
        let (mut module, producer) = nested_managed_environment_module();
        let builtins = &module.representations.builtins;
        let (code_repr, loan_repr, scalar_repr, managed_repr) = (
            builtins.function_ref,
            builtins.borrowed_environment,
            builtins.machine_i64,
            builtins.managed_environment,
        );
        let selected_abi = AbiSignature {
            params: smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: loan_repr,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: scalar_repr,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }
            ],
            returns: smallvec![AbiResult {
                ty: LirType::I64,
                representation: scalar_repr,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let signature = module.abi_signatures.push(selected_abi.clone());
        let domain = module.callable_signatures.objects.push(SemanticObject::I64);
        let codomain = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        module
            .callable_signatures
            .resolve(protocol, signature)
            .unwrap();

        let semantic = ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        };
        let mut targets = Vec::new();
        for wrong in [false, true] {
            let mut abi = selected_abi.clone();
            // These are valid Source/LoomInternal functions with the same
            // argument carriers and arity. Runtime indirect dispatch does not
            // join the selected protocol to this host-supplied function ID.
            abi.params[0].role = AbiParameterRole::User;
            if wrong {
                abi.returns[0].ty = LirType::FunctionRef;
                abi.returns[0].representation = code_repr;
            }
            let mut target = LirFunction::new_declared(
                DefId::from_u32(if wrong { 101 } else { 100 }),
                format!("ordinary.result.target.{wrong}"),
                semantic.clone(),
                abi,
                SourceAnchor::default(),
            );
            let mut builder = LirFunctionBuilder::new(&mut target);
            let entry = builder.create_block();
            builder.set_entry_block(entry).unwrap();
            builder.append_block_parameter(
                entry,
                loan_repr,
                LirType::EnvironmentRef,
                SourceAnchor::default(),
            );
            let scalar = builder.append_block_parameter(
                entry,
                scalar_repr,
                LirType::I64,
                SourceAnchor::default(),
            );
            builder
                .annotate_declared_borrowed_entry_parameter(entry, 0)
                .unwrap();
            let value = if wrong {
                builder.append_instruction(
                    entry,
                    Instruction::FunctionRef {
                        function: LirFunctionId::from_u32(0),
                    },
                    &[code_repr],
                    &[LirType::FunctionRef],
                    SourceAnchor::default(),
                )[0]
            } else {
                scalar
            };
            builder
                .terminate(
                    entry,
                    Terminator::Return {
                        values: smallvec![value],
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
            builder.finish().unwrap();
            targets.push(module.functions.push(target));
        }

        let loan_result = AbiResult {
            ty: LirType::EnvironmentRef,
            representation: loan_repr,
            ownership: ResultOwnership::BorrowedFrom(BorrowSource::Parameter(1)),
        };
        let scalar_result = AbiResult {
            ty: LirType::I64,
            representation: scalar_repr,
            ownership: ResultOwnership::Trivial,
        };
        let owner_result = AbiResult {
            ty: LirType::EnvironmentRef,
            representation: managed_repr,
            ownership: ResultOwnership::Produced,
        };
        let mut returns = if produced {
            smallvec![
                owner_result.clone(),
                loan_result,
                scalar_result.clone(),
                owner_result.clone(),
                scalar_result.clone()
            ]
        } else {
            smallvec![loan_result, scalar_result.clone(), scalar_result]
        };
        if repeated {
            returns.push(owner_result);
        }
        let abi = AbiSignature {
            params: smallvec![
                AbiParameter {
                    ty: LirType::FunctionRef,
                    representation: code_repr,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: loan_repr,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: scalar_repr,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }
            ],
            returns,
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut root = LirFunction::new_declared(
            DefId::from_u32(102),
            "ordinary.result.root".into(),
            semantic,
            abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut root);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let callee = builder.append_block_parameter(
            entry,
            code_repr,
            LirType::FunctionRef,
            SourceAnchor::default(),
        );
        let loan = builder.append_block_parameter(
            entry,
            loan_repr,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        let scalar = builder.append_block_parameter(
            entry,
            scalar_repr,
            LirType::I64,
            SourceAnchor::default(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 1)
            .unwrap();
        let dynamic = builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee,
                signature,
                arguments: smallvec![loan, scalar],
            },
            &[scalar_repr],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let mut values = if produced {
            let owners = builder.append_instruction(
                entry,
                Instruction::CallStatic {
                    function: producer,
                    args: smallvec![],
                },
                &[managed_repr, managed_repr],
                &[LirType::EnvironmentRef, LirType::EnvironmentRef],
                SourceAnchor::default(),
            );
            for &value in &owners {
                builder.set_value_ownership(
                    value,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::CallResult,
                    },
                );
                builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
                let atom = builder
                    .function_mut()
                    .ownership_provenance
                    .create_owned_atom(managed_repr, OwnershipAtomSource::CallResult);
                builder.function_mut().values[value].ownership_atom = Some(atom).into();
                builder.function_mut().ownership_provenance.record_bundle(
                    smallvec![value],
                    managed_repr,
                    Some(atom),
                );
            }
            smallvec![owners[0], loan, dynamic, owners[1], scalar]
        } else {
            smallvec![loan, dynamic, scalar]
        };
        if repeated {
            let alias = builder.append_instruction(
                entry,
                Instruction::Retain { value: values[0] },
                &[managed_repr],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            )[0];
            let atom = builder
                .function_mut()
                .ownership_provenance
                .create_owned_atom(managed_repr, OwnershipAtomSource::Retain);
            builder.function_mut().values[alias].ownership_atom = Some(atom).into();
            builder.function_mut().ownership_provenance.record_bundle(
                smallvec![alias],
                managed_repr,
                Some(atom),
            );
            values.push(alias);
        }
        builder
            .terminate(
                entry,
                Terminator::Return { values },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let root = module.functions.push(root);
        (module, producer, root, targets[0], targets[1])
    }

    fn check_ordinary_result_rejection(produced: bool, repeated: bool) {
        for execute in [false, true] {
            let (module, producer, root, good, bad) =
                ordinary_result_rejection_module(produced, repeated);
            crate::lir::validator::LirValidator::validate(&module).unwrap();
            let mut interpreter = Interpreter::validate(&module).unwrap();
            let caller = interpreter.call(producer, &[]).unwrap();
            let caller_tokens = interpreter.live_root_tokens.clone();
            let caller_state = caller_tokens
                .iter()
                .map(|&handle| {
                    let env = &interpreter.heap.environments[handle];
                    (handle, env.strong_count, env.alive, env.captures.clone())
                })
                .collect::<Vec<_>>();
            let before = interpreter.ownership_summary();
            let event_start = interpreter.ownership_events.len();
            let args = [
                RuntimeValue::Function(bad),
                caller[0].clone(),
                RuntimeValue::I64(17),
            ];
            let saved_args = args.clone();
            let error = if execute {
                interpreter.execute(root, &args)
            } else {
                interpreter.call(root, &args)
            }
            .unwrap_err();
            let mismatch = if produced { 2 } else { 1 };
            assert_eq!(
                error,
                format!(
                    "InterpreterAbiCarrierMismatch: results[{mismatch}] expected I64, got {:?}",
                    RuntimeValue::Function(LirFunctionId::from_u32(0)),
                )
            );
            assert_eq!(args, saved_args);
            assert_eq!(interpreter.call_depth, 0);
            assert_eq!(interpreter.live_root_tokens, caller_tokens);
            let after = interpreter.ownership_summary();
            let allocations = if produced { 2 } else { 0 };
            assert_eq!(after.live_heap_objects, before.live_heap_objects);
            assert_eq!(after.live_root_tokens, before.live_root_tokens);
            assert_eq!(
                after.total_allocations,
                before.total_allocations + allocations
            );
            assert_eq!(
                after.total_destructions,
                before.total_destructions + allocations
            );
            let rejected = interpreter
                .heap
                .environments
                .iter()
                .filter(|(handle, _)| !caller_tokens.contains(handle))
                .collect::<Vec<_>>();
            assert_eq!(rejected.len(), allocations);
            let events = &interpreter.ownership_events[event_start..];
            let mut release_counts = Vec::new();
            for (handle, env) in rejected {
                assert!(!env.alive);
                assert_eq!(env.strong_count, 0);
                release_counts.push(events.iter().filter(
                            |event| matches!(event, OwnershipEvent::Released { object } if *object == handle)
                        ).count());
                assert_eq!(events.iter().filter(
                            |event| matches!(event, OwnershipEvent::EnvironmentDestroyed { object } if *object == handle)
                        ).count(), 1);
            }
            release_counts.sort_unstable();
            assert_eq!(
                release_counts,
                if produced {
                    vec![1, if repeated { 3 } else { 2 }]
                } else {
                    vec![]
                }
            );
            assert_eq!(
                events
                    .iter()
                    .filter(|event| matches!(event, OwnershipEvent::Released { .. }))
                    .count(),
                if produced {
                    if repeated { 4 } else { 3 }
                } else {
                    0
                }
            );
            for (handle, strong, alive, captures) in &caller_state {
                let env = &interpreter.heap.environments[*handle];
                assert_eq!(
                    (env.strong_count, env.alive, &env.captures),
                    (*strong, *alive, captures)
                );
            }
            assert!(
                matches!(interpreter.finish(), Err(FinishError::LiveRootTokens(ref roots))
                        if roots == &caller_tokens)
            );

            // The same entry still publishes valid Produced results. Borrowed
            // return slots alias the caller without creating a host root token.
            let good_args = [
                RuntimeValue::Function(good),
                caller[0].clone(),
                RuntimeValue::I64(17),
            ];
            let returned = if execute {
                interpreter.execute(root, &good_args)
            } else {
                interpreter.call(root, &good_args)
            }
            .unwrap();
            assert_eq!(returned[mismatch], RuntimeValue::I64(17));
            assert_eq!(returned[if produced { 1 } else { 0 }], caller[0]);
            if produced {
                assert_eq!(
                    interpreter.live_root_tokens.len(),
                    caller_tokens.len() + 2 + usize::from(repeated)
                );
                interpreter.release_root(&returned[0]).unwrap();
                interpreter.release_root(&returned[3]).unwrap();
                if repeated {
                    assert_eq!(returned[0], returned[5]);
                    interpreter.release_root(&returned[5]).unwrap();
                }
            }
            assert_eq!(interpreter.live_root_tokens, caller_tokens);
            for (handle, strong, alive, captures) in &caller_state {
                let env = &interpreter.heap.environments[*handle];
                assert_eq!(
                    (env.strong_count, env.alive, &env.captures),
                    (*strong, *alive, captures)
                );
            }
            interpreter.release_root(&caller[1]).unwrap();
            interpreter.release_root(&caller[0]).unwrap();
            let finished = interpreter.finish().unwrap();
            assert_eq!(finished.live_heap_objects, 0);
            assert_eq!(finished.live_root_tokens, 0);
            assert_eq!(finished.total_allocations, if produced { 6 } else { 2 });
            assert_eq!(finished.total_destructions, finished.total_allocations);
        }
    }

    #[test]
    fn ordinary_host_return_only_rejection_preserves_caller() {
        check_ordinary_result_rejection(false, false);
    }

    #[test]
    fn ordinary_host_mixed_result_rejection_releases_produced() {
        check_ordinary_result_rejection(true, false);
    }

    #[test]
    fn ordinary_host_repeated_produced_handles_release_each_token() {
        check_ordinary_result_rejection(true, true);
    }

    #[test]
    fn ordinary_indirect_result_ownership_refusal_uses_actual_callee() {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueOwnership};
        use crate::lir::provenance::OwnershipAtomSource;
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, BorrowSource, ParameterOwnership,
            ResultOwnership,
        };

        for produced in [false, true] {
            for execute in [false, true] {
                let (mut module, producer, root, _, _) =
                    ordinary_result_rejection_module(false, false);
                let managed = module.representations.builtins.managed_environment;
                let loan_repr = module.representations.builtins.borrowed_environment;
                let scalar_repr = module.representations.builtins.machine_i64;
                let result = if produced {
                    module.functions[producer].abi_signature.returns[0].clone()
                } else {
                    AbiResult {
                        ty: LirType::EnvironmentRef,
                        representation: loan_repr,
                        ownership: ResultOwnership::BorrowedFrom(BorrowSource::Parameter(0)),
                    }
                };
                let abi = AbiSignature {
                    params: smallvec![
                        AbiParameter {
                            ty: LirType::EnvironmentRef,
                            representation: loan_repr,
                            role: AbiParameterRole::User,
                            ownership: ParameterOwnership::Borrowed,
                        },
                        AbiParameter {
                            ty: LirType::I64,
                            representation: scalar_repr,
                            role: AbiParameterRole::User,
                            ownership: ParameterOwnership::Trivial,
                        }
                    ],
                    returns: smallvec![result],
                    sum_groups: Vec::new(),
                    custody_profile: None,
                };
                let mut target = LirFunction::new_declared(
                    DefId::from_u32(200),
                    "ordinary.result.ownership.target".into(),
                    ConcreteMorphismSignature {
                        source: StructureId::from_u32(0),
                        target: StructureId::from_u32(0),
                    },
                    abi,
                    SourceAnchor::default(),
                );
                let mut builder = LirFunctionBuilder::new(&mut target);
                let entry = builder.create_block();
                builder.set_entry_block(entry).unwrap();
                let loan = builder.append_block_parameter(
                    entry,
                    loan_repr,
                    LirType::EnvironmentRef,
                    SourceAnchor::default(),
                );
                builder.append_block_parameter(
                    entry,
                    scalar_repr,
                    LirType::I64,
                    SourceAnchor::default(),
                );
                builder
                    .annotate_declared_borrowed_entry_parameter(entry, 0)
                    .unwrap();
                let returned = if produced {
                    let owners = builder.append_instruction(
                        entry,
                        Instruction::CallStatic {
                            function: producer,
                            args: smallvec![],
                        },
                        &[managed, managed],
                        &[LirType::EnvironmentRef, LirType::EnvironmentRef],
                        SourceAnchor::default(),
                    );
                    for &value in &owners {
                        builder.set_value_ownership(
                            value,
                            ValueOwnership::Owned {
                                origin: OwnedOrigin::CallResult,
                            },
                        );
                        builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
                        let atom = builder
                            .function_mut()
                            .ownership_provenance
                            .create_owned_atom(managed, OwnershipAtomSource::CallResult);
                        builder.function_mut().values[value].ownership_atom = Some(atom).into();
                        builder.function_mut().ownership_provenance.record_bundle(
                            smallvec![value],
                            managed,
                            Some(atom),
                        );
                    }
                    builder.append_instruction(
                        entry,
                        Instruction::Release { value: owners[1] },
                        &[],
                        &[],
                        SourceAnchor::default(),
                    );
                    owners[0]
                } else {
                    loan
                };
                builder
                    .terminate(
                        entry,
                        Terminator::Return {
                            values: smallvec![returned],
                        },
                        SourceAnchor::default(),
                    )
                    .unwrap();
                builder.finish().unwrap();
                let target = module.functions.push(target);
                crate::lir::validator::LirValidator::validate(&module).unwrap();
                let mut interpreter = Interpreter::validate(&module).unwrap();
                let caller = interpreter.call(producer, &[]).unwrap();
                let tokens = interpreter.live_root_tokens.clone();
                let caller_state = tokens
                    .iter()
                    .map(|&handle| {
                        let env = &interpreter.heap.environments[handle];
                        (handle, env.strong_count, env.alive, env.captures.clone())
                    })
                    .collect::<Vec<_>>();
                let before = interpreter.ownership_summary();
                let event_start = interpreter.ownership_events.len();
                let args = [
                    RuntimeValue::Function(target),
                    caller[0].clone(),
                    RuntimeValue::I64(17),
                ];
                let error = if execute {
                    interpreter.execute(root, &args)
                } else {
                    interpreter.call(root, &args)
                }
                .unwrap_err();
                assert_eq!(
                    error,
                    format!("InterpreterAbiOwnershipMismatch: indirect results of {target}",)
                );
                assert_eq!(interpreter.live_root_tokens, tokens);
                assert_eq!(interpreter.call_depth, 0);
                let after = interpreter.ownership_summary();
                assert_eq!(after.live_heap_objects, before.live_heap_objects);
                assert_eq!(after.live_root_tokens, before.live_root_tokens);
                assert_eq!(
                    after.total_allocations - before.total_allocations,
                    if produced { 2 } else { 0 },
                );
                assert_eq!(
                    after.total_destructions - before.total_destructions,
                    if produced { 2 } else { 0 },
                );
                let events = &interpreter.ownership_events[event_start..];
                assert_eq!(
                    events
                        .iter()
                        .filter(|event| matches!(event, OwnershipEvent::Released { .. }))
                        .count(),
                    if produced { 3 } else { 0 }
                );
                for (handle, strong, alive, captures) in &caller_state {
                    let env = &interpreter.heap.environments[*handle];
                    assert_eq!(
                        (env.strong_count, env.alive, &env.captures),
                        (*strong, *alive, captures),
                    );
                }
                for (handle, env) in interpreter.heap.environments.iter() {
                    if !tokens.contains(&handle) {
                        assert!(!env.alive);
                        assert_eq!(env.strong_count, 0);
                        assert_eq!(events.iter().filter(
                                |event| matches!(event, OwnershipEvent::EnvironmentDestroyed { object } if *object == handle)
                            ).count(), 1);
                    }
                }
                assert!(
                    matches!(interpreter.finish(), Err(FinishError::LiveRootTokens(ref roots))
                        if roots == &tokens)
                );
                interpreter.release_root(&caller[1]).unwrap();
                interpreter.release_root(&caller[0]).unwrap();
                let finished = interpreter.finish().unwrap();
                assert_eq!(finished.live_heap_objects, 0);
                assert_eq!(finished.live_root_tokens, 0);
                assert_eq!(finished.total_allocations, if produced { 4 } else { 2 });
                assert_eq!(finished.total_allocations, finished.total_destructions);
            }
        }
    }

    #[test]
    fn nested_managed_capture_is_destroyed_exactly_once() {
        let (module, main) = nested_managed_environment_module();
        crate::lir::validator::LirValidator::validate(&module).unwrap();
        let drop_glue = module
            .functions
            .iter()
            .find_map(|(function, data)| {
                matches!(
                    data.origin,
                    crate::lir::function::FunctionOrigin::DropGlue { .. }
                )
                .then_some(function)
            })
            .unwrap();
        assert!(
            Interpreter::validate(&module)
                .unwrap()
                .call(drop_glue, &[])
                .unwrap_err()
                .contains("InterpreterPhysicalRuntimeFunction")
        );
        let mut interpreter = Interpreter::validate(&module).unwrap();
        let roots = interpreter.execute(main, &[]).unwrap();
        let RuntimeValue::Environment(inner) = roots[0] else {
            panic!("inner result was not an environment")
        };
        let RuntimeValue::Environment(outer) = roots[1] else {
            panic!("outer result was not an environment")
        };
        assert_eq!(interpreter.heap.environments[inner].strong_count, 2);
        assert_eq!(interpreter.heap.environments[outer].strong_count, 1);
        assert!(matches!(
            interpreter.finish(),
            Err(FinishError::LiveRootTokens(_))
        ));

        interpreter.release_root(&roots[1]).unwrap();
        assert_eq!(interpreter.heap.environments[inner].strong_count, 1);
        interpreter.release_root(&roots[0]).unwrap();
        let summary = interpreter.finish().unwrap();
        assert_eq!(
            summary,
            OwnershipSummary {
                live_heap_objects: 0,
                total_allocations: 2,
                total_destructions: 2,
                live_root_tokens: 0,
            }
        );
        assert_eq!(
            interpreter.ownership_events,
            vec![
                OwnershipEvent::HeapEnvironmentAllocated {
                    site: module.closure_planning.plans
                        [crate::lir::ids::ClosurePlanId::from_u32(0)]
                    .site,
                    object: inner,
                },
                OwnershipEvent::Retained { object: inner },
                OwnershipEvent::HeapEnvironmentAllocated {
                    site: module.closure_planning.plans
                        [crate::lir::ids::ClosurePlanId::from_u32(1)]
                    .site,
                    object: outer,
                },
                OwnershipEvent::CaptureTransferred {
                    object: outer,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                },
                OwnershipEvent::Released { object: outer },
                OwnershipEvent::DropBegin { object: outer },
                OwnershipEvent::ReleaseField {
                    parent: outer,
                    field: crate::lir::ids::CaptureFieldId::from_u32(0),
                    child: inner,
                },
                OwnershipEvent::Released { object: inner },
                OwnershipEvent::EnvironmentDestroyed { object: outer },
                OwnershipEvent::Released { object: inner },
                OwnershipEvent::DropBegin { object: inner },
                OwnershipEvent::EnvironmentDestroyed { object: inner },
            ]
        );
    }

    fn ordinary_scalar_identity(ty: LirType) -> (LirModule, LirFunctionId) {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
        };
        let mut module = LirModule::new();
        let representation = module.representations.for_lir_type(ty);
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "ordinary.host_identity".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![AbiParameter {
                    ty,
                    representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }],
                returns: smallvec![AbiResult {
                    ty,
                    representation,
                    ownership: ResultOwnership::Trivial,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let parameter =
            builder.append_block_parameter(entry, representation, ty, SourceAnchor::default());
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![parameter],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let function = module.functions.push(function);
        (module, function)
    }

    #[test]
    fn ordinary_host_i64_identity_rejects_wrong_carriers_before_entry() {
        let (module, function) = ordinary_scalar_identity(LirType::I64);
        for direct_call in [false, true] {
            for argument in [RuntimeValue::Unit, RuntimeValue::Function(function)] {
                let mut interpreter = Interpreter::validate(&module).unwrap();
                let before = interpreter.p0_s1_entry_state_for_test();
                let error = if direct_call {
                    interpreter.call(function, &[argument])
                } else {
                    interpreter.execute(function, &[argument])
                }
                .unwrap_err();
                assert!(error.starts_with("InterpreterAbiCarrierMismatch: args[0]"));
                assert_eq!(interpreter.p0_s1_entry_state_for_test(), before);
                assert_eq!(
                    interpreter
                        .call(function, &[RuntimeValue::I64(17)])
                        .unwrap()
                        .as_slice(),
                    &[RuntimeValue::I64(17)]
                );
            }
        }
    }

    #[test]
    fn ordinary_host_scalar_identity_preserves_bool_tags_and_poison() {
        for ty in [LirType::I64, LirType::Bool, LirType::I8] {
            let (module, function) = ordinary_scalar_identity(ty);
            for direct_call in [false, true] {
                let mut interpreter = Interpreter::validate(&module).unwrap();
                for value in [
                    RuntimeValue::I64(-1),
                    RuntimeValue::I64(0),
                    RuntimeValue::I64(1),
                    RuntimeValue::I64(17),
                    RuntimeValue::Poison(PoisonReason::InactiveSumPayload {
                        variant: 1,
                        slot: 0,
                    }),
                ] {
                    let returned = if direct_call {
                        interpreter.call(function, std::slice::from_ref(&value))
                    } else {
                        interpreter.execute(function, std::slice::from_ref(&value))
                    }
                    .unwrap();
                    assert_eq!(returned.as_slice(), std::slice::from_ref(&value));
                    if matches!(value, RuntimeValue::Poison(_)) {
                        assert!(
                            returned[0]
                                .as_i64()
                                .unwrap_err()
                                .starts_with("PoisonedRead:")
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn ordinary_host_identity_wrong_arity_preserves_entry_state() {
        let (module, function) = ordinary_scalar_identity(LirType::I64);
        for direct_call in [false, true] {
            for arguments in [vec![], vec![RuntimeValue::I64(1), RuntimeValue::I64(2)]] {
                let mut interpreter = Interpreter::validate(&module).unwrap();
                let before = interpreter.p0_s1_entry_state_for_test();
                let error = if direct_call {
                    interpreter.call(function, &arguments)
                } else {
                    interpreter.execute(function, &arguments)
                }
                .unwrap_err();
                assert_eq!(
                    error,
                    format!("ABI mismatch: expected 1 args, got {}", arguments.len())
                );
                assert_eq!(interpreter.p0_s1_entry_state_for_test(), before);
            }
        }
    }

    #[test]
    fn test_interpreter_jump_semantics() {
        let mut module = LirModule::new();
        let mut func = LirFunction::new_declared(
            DefId::from_u32(0),
            "test_jump".to_string(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![crate::lir::types::AbiParameter {
                    ty: LirType::I64,
                    representation: cranelift_entity::EntityRef::new(0),
                    role: crate::lir::types::AbiParameterRole::User,
                    ownership: crate::lir::types::ParameterOwnership::Trivial,
                }],
                returns: smallvec![crate::lir::types::AbiResult {
                    ty: LirType::I64,
                    representation: cranelift_entity::EntityRef::new(0),
                    ownership: crate::lir::types::ResultOwnership::Trivial,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );

        // Block 0: entry block
        let mut b0 = LirBlock::new();
        let p0 = func.values.push(ValueData {
            definition: ValueDefinition::BlockParameter {
                block: BlockId::from_u32(0),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        b0.params.push(p0);
        let b0_id = func.blocks.push(b0);
        func.entry_block = Some(b0_id);

        // Instruction in block 0: IConst 10
        let res_v0 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(0),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst0 = InstructionData {
            operation: Instruction::IConst { value: 10 },
            results: smallvec![res_v0],
            provenance: SourceAnchor::default(),
        };
        let inst0_id = func.instructions.push(inst0);
        func.blocks[b0_id].instructions.push(inst0_id);

        // Instruction in block 0: IAddWrapping(p0, 10)
        let res_v1 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(1),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst1 = InstructionData {
            operation: Instruction::IAddWrapping {
                lhs: p0,
                rhs: res_v0,
            },
            results: smallvec![res_v1],
            provenance: SourceAnchor::default(),
        };
        let inst1_id = func.instructions.push(inst1);
        func.blocks[b0_id].instructions.push(inst1_id);

        // Block 1: target block
        let mut b1 = LirBlock::new();
        let p1 = func.values.push(ValueData {
            definition: ValueDefinition::BlockParameter {
                block: BlockId::from_u32(1),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        b1.params.push(p1);
        let b1_id = func.blocks.push(b1);

        // Terminator for b0: Jump to b1 with arg res_v1
        func.blocks[b0_id].terminator = Some(TerminatorData {
            operation: Terminator::Jump {
                target: b1_id,
                args: smallvec![res_v1],
            },
            provenance: SourceAnchor::default(),
        });

        // Instruction in block 1: IConst 5
        let res_v2 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(2),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst2 = InstructionData {
            operation: Instruction::IConst { value: 5 },
            results: smallvec![res_v2],
            provenance: SourceAnchor::default(),
        };
        let inst2_id = func.instructions.push(inst2);
        func.blocks[b1_id].instructions.push(inst2_id);

        // Instruction in block 1: IMulWrapping(p1, 5)
        let res_v3 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(3),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            ownership: crate::lir::function::ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            provenance: SourceAnchor::default(),
        });
        let inst3 = InstructionData {
            operation: Instruction::IMulWrapping {
                lhs: p1,
                rhs: res_v2,
            },
            results: smallvec![res_v3],
            provenance: SourceAnchor::default(),
        };
        let inst3_id = func.instructions.push(inst3);
        func.blocks[b1_id].instructions.push(inst3_id);

        // Terminator for b1: Return res_v3
        func.blocks[b1_id].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![res_v3],
            },
            provenance: SourceAnchor::default(),
        });

        let func_id = module.functions.push(func);

        let mut interpreter = Interpreter::validate(&module).unwrap();

        // Run with arg 2.
        // b0: p0 = 2. res_v1 = 2 + 10 = 12. Jump b1(12).
        // b1: p1 = 12. res_v3 = 12 * 5 = 60. Return 60.
        let rets = interpreter.call(func_id, &[RuntimeValue::I64(2)]).unwrap();
        assert_eq!(rets[0], RuntimeValue::I64(60));

        let mut limited = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_call_depth: 16,
                max_steps: 2,
            },
        )
        .unwrap();
        assert!(
            limited
                .call(func_id, &[RuntimeValue::I64(2)])
                .unwrap_err()
                .contains("InterpreterStepLimit")
        );

        drop(interpreter);
        module.functions[func_id].blocks[b1_id].terminator = None;
        assert!(Interpreter::validate(&module).is_err());
    }

    #[test]
    fn interpreter_recursion_limit_is_deterministic() {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::types::{AbiResult, ResultOwnership};

        let mut module = LirModule::new();
        let representation = module.representations.builtins.machine_i64;
        let provenance = SourceAnchor::default();
        let recursive = LirFunctionId::from_u32(0);
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "interpreter.recursion_limit".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![crate::lir::types::AbiParameter {
                    ty: LirType::I64,
                    representation,
                    role: crate::lir::types::AbiParameterRole::User,
                    ownership: crate::lir::types::ParameterOwnership::Trivial,
                }],
                returns: smallvec![AbiResult {
                    ty: LirType::I64,
                    representation,
                    ownership: ResultOwnership::Trivial,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            provenance.clone(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let parameter =
            builder.append_block_parameter(entry, representation, LirType::I64, provenance.clone());
        let result = builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: recursive,
                args: smallvec![parameter],
            },
            &[representation],
            &[LirType::I64],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![result],
                },
                provenance,
            )
            .unwrap();
        builder.finish().unwrap();
        assert_eq!(module.functions.push(function), recursive);

        let mut interpreter = Interpreter::validate_with_limits(
            &module,
            InterpreterLimits {
                max_call_depth: 4,
                max_steps: 100,
            },
        )
        .unwrap();
        assert!(
            interpreter
                .call(recursive, &[RuntimeValue::I64(1)])
                .unwrap_err()
                .contains("InterpreterRecursionLimit")
        );
    }

    fn integer_operation(
        operation: fn(ValueId, ValueId) -> Instruction,
        lhs: i64,
        rhs: i64,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::types::{AbiResult, ResultOwnership};

        let mut module = LirModule::new();
        let representation = module.representations.builtins.machine_i64;
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "integer.exception".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![],
                returns: smallvec![AbiResult {
                    ty: LirType::I64,
                    representation,
                    ownership: ResultOwnership::Trivial,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let lhs = builder.append_instruction(
            block,
            Instruction::IConst { value: lhs },
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let rhs = builder.append_instruction(
            block,
            Instruction::IConst { value: rhs },
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let result = builder.append_instruction(
            block,
            operation(lhs, rhs),
            &[representation],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder
            .terminate(
                block,
                Terminator::Return {
                    values: smallvec![result],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let function = module.functions.push(function);
        Interpreter::validate(&module).unwrap().call(function, &[])
    }

    #[test]
    fn integer_division_and_remainder_exceptions_are_explicit() {
        let divide = |lhs, rhs| Instruction::IDivChecked { lhs, rhs };
        let remainder = |lhs, rhs| Instruction::IModChecked { lhs, rhs };

        assert_eq!(
            integer_operation(divide, 1, 0).unwrap_err(),
            "Division by zero"
        );
        assert_eq!(
            integer_operation(remainder, 1, 0).unwrap_err(),
            "Modulo by zero"
        );
        assert_eq!(
            integer_operation(divide, i64::MIN, -1).unwrap_err(),
            "Signed division overflow"
        );
        assert_eq!(
            integer_operation(remainder, i64::MIN, -1)
                .unwrap()
                .as_slice(),
            &[RuntimeValue::I64(0)]
        );
    }

    #[test]
    fn exact_integer_instruction_families_remain_distinct() {
        assert_eq!(
            integer_operation(
                |lhs, rhs| Instruction::IAddChecked { lhs, rhs },
                i64::MAX,
                1
            )
            .unwrap_err(),
            "Integer overflow"
        );
        assert_eq!(
            integer_operation(
                |lhs, rhs| Instruction::IAddWrapping { lhs, rhs },
                i64::MAX,
                1
            )
            .unwrap()
            .as_slice(),
            &[RuntimeValue::I64(i64::MIN)]
        );
        assert_eq!(
            integer_operation(
                |lhs, rhs| Instruction::IAddSaturating { lhs, rhs },
                i64::MAX,
                1
            )
            .unwrap()
            .as_slice(),
            &[RuntimeValue::I64(i64::MAX)]
        );
        assert_eq!(
            integer_operation(
                |value, count| Instruction::IShiftLeftChecked { value, count },
                1,
                64
            )
            .unwrap_err(),
            "Invalid shift count"
        );
    }
    fn ordinary_r2_owned(
        builder: &mut crate::lir::builder::LirFunctionBuilder<'_>,
        value: ValueId,
        representation: crate::compiler::lowering_plan::RepresentationId,
        parameter: Option<u16>,
        retained: bool,
    ) {
        use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueOwnership};
        use crate::lir::provenance::OwnershipAtomSource;
        let (origin, source) = match parameter {
            Some(index) => (
                OwnedOrigin::Parameter(index),
                OwnershipAtomSource::Parameter(index),
            ),
            None if retained => (OwnedOrigin::Retain, OwnershipAtomSource::Retain),
            None => (OwnedOrigin::CallResult, OwnershipAtomSource::CallResult),
        };
        builder.set_value_ownership(value, ValueOwnership::Owned { origin });
        builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
        let atom = builder
            .function_mut()
            .ownership_provenance
            .create_owned_atom(representation, source);
        builder.function_mut().values[value].ownership_atom = Some(atom).into();
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec![value],
            representation,
            Some(atom),
        );
    }

    fn ordinary_r2_parameter_module(
        selected_consumed: bool,
        actual_consumed: bool,
        produced: bool,
        repeated: bool,
        entry_owned: bool,
    ) -> (LirModule, LirFunctionId, LirFunctionId, LirFunctionId) {
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
        };
        use crate::pcg::callable_signature::{
            CallableEntrySignature, OwnershipConvention, SemanticObject,
        };
        assert!(!produced || actual_consumed);
        assert!(!repeated || produced);
        assert!(!entry_owned || selected_consumed);
        let (mut module, producer) = nested_managed_environment_module();
        let b = &module.representations.builtins;
        let (code, loan, managed, scalar) = (
            b.function_ref,
            b.borrowed_environment,
            b.managed_environment,
            b.machine_i64,
        );
        let selected = AbiSignature {
            params: smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: loan,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: if selected_consumed { managed } else { loan },
                    role: AbiParameterRole::User,
                    ownership: if selected_consumed {
                        ParameterOwnership::Consumed
                    } else {
                        ParameterOwnership::Borrowed
                    }
                }
            ],
            returns: smallvec![AbiResult {
                ty: LirType::I64,
                representation: scalar,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let signature = module.abi_signatures.push(selected.clone());
        let domain = module.callable_signatures.objects.push(SemanticObject::I64);
        let codomain = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: if selected_consumed {
                OwnershipConvention::Consumed
            } else {
                OwnershipConvention::Borrowed
            },
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        module
            .callable_signatures
            .resolve(protocol, signature)
            .unwrap();
        let semantic = ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        };
        let mut target_abi = selected.clone();
        target_abi.params[0].role = AbiParameterRole::User;
        target_abi.params[1].ownership = if actual_consumed {
            ParameterOwnership::Consumed
        } else {
            ParameterOwnership::Borrowed
        };
        target_abi.params[1].representation = if actual_consumed { managed } else { loan };
        if produced {
            target_abi.returns = smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation: managed,
                ownership: ResultOwnership::Produced,
            }];
            if repeated {
                target_abi.returns.push(target_abi.returns[0].clone());
            }
        }
        let mut target = LirFunction::new_declared(
            DefId::from_u32(301),
            "ordinary.r2.actual".into(),
            semantic.clone(),
            target_abi,
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut target);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        builder.append_block_parameter(
            entry,
            loan,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        let input = builder.append_block_parameter(
            entry,
            if actual_consumed { managed } else { loan },
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        if actual_consumed {
            ordinary_r2_owned(&mut builder, input, managed, Some(1), false);
        } else {
            builder
                .annotate_declared_borrowed_entry_parameter(entry, 1)
                .unwrap();
        }
        let values = if produced {
            let mut values = smallvec![input];
            if repeated {
                let alias = builder.append_instruction(
                    entry,
                    Instruction::Retain { value: input },
                    &[managed],
                    &[LirType::EnvironmentRef],
                    SourceAnchor::default(),
                )[0];
                ordinary_r2_owned(&mut builder, alias, managed, None, true);
                values.push(alias);
            }
            values
        } else {
            if actual_consumed {
                builder.append_instruction(
                    entry,
                    Instruction::Release { value: input },
                    &[],
                    &[],
                    SourceAnchor::default(),
                );
            }
            let value = builder.append_instruction(
                entry,
                Instruction::IConst { value: 17 },
                &[scalar],
                &[LirType::I64],
                SourceAnchor::default(),
            )[0];
            smallvec![value]
        };
        builder
            .terminate(
                entry,
                Terminator::Return { values },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let target = module.functions.push(target);
        let mut root_params = smallvec![
            AbiParameter {
                ty: LirType::FunctionRef,
                representation: code,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial
            },
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: loan,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed
            }
        ];
        if entry_owned {
            root_params.push(AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: managed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed,
            });
        }
        let mut root = LirFunction::new_declared(
            DefId::from_u32(302),
            "ordinary.r2.root".into(),
            semantic,
            AbiSignature {
                params: root_params,
                returns: selected.returns.clone(),
                sum_groups: selected.sum_groups.clone(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut root);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let callee = builder.append_block_parameter(
            entry,
            code,
            LirType::FunctionRef,
            SourceAnchor::default(),
        );
        let caller_loan = builder.append_block_parameter(
            entry,
            loan,
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 1)
            .unwrap();
        let owners = if entry_owned {
            let input = builder.append_block_parameter(
                entry,
                managed,
                LirType::EnvironmentRef,
                SourceAnchor::default(),
            );
            ordinary_r2_owned(&mut builder, input, managed, Some(2), false);
            smallvec![input]
        } else {
            let owners = builder.append_instruction(
                entry,
                Instruction::CallStatic {
                    function: producer,
                    args: smallvec![],
                },
                &[managed, managed],
                &[LirType::EnvironmentRef, LirType::EnvironmentRef],
                SourceAnchor::default(),
            );
            for &value in &owners {
                ordinary_r2_owned(&mut builder, value, managed, None, false);
            }
            owners
        };
        let argument = if selected_consumed {
            owners[0]
        } else {
            caller_loan
        };
        let result = builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee,
                signature,
                arguments: smallvec![caller_loan, argument],
            },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        for (index, &value) in owners.iter().enumerate() {
            if !selected_consumed || index != 0 {
                builder.append_instruction(
                    entry,
                    Instruction::Release { value },
                    &[],
                    &[],
                    SourceAnchor::default(),
                );
            }
        }
        builder
            .terminate(
                entry,
                Terminator::Return {
                    values: smallvec![result],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let root = module.functions.push(root);
        (module, producer, root, target)
    }

    fn check_ordinary_r2_parameters(
        selected_consumed: bool,
        actual_consumed: bool,
        produced: bool,
        repeated: bool,
    ) {
        for execute in [false, true] {
            let (module, producer, root, target) = ordinary_r2_parameter_module(
                selected_consumed,
                actual_consumed,
                produced,
                repeated,
                false,
            );
            crate::lir::validator::LirValidator::validate(&module).unwrap();
            let mut interpreter = Interpreter::validate(&module).unwrap();
            let caller = interpreter.call(producer, &[]).unwrap();
            let tokens = interpreter.live_root_tokens.clone();
            let saved = tokens
                .iter()
                .map(|&h| {
                    let e = &interpreter.heap.environments[h];
                    (h, e.strong_count, e.alive, e.captures.clone())
                })
                .collect::<Vec<_>>();
            let before = interpreter.ownership_summary();
            let frames = interpreter.next_frame;
            let event_start = interpreter.ownership_events.len();
            let caller_loan = caller
                .iter()
                .find_map(|value| match value {
                    RuntimeValue::Environment(handle)
                        if interpreter.heap.environments[*handle].strong_count == 1 =>
                    {
                        Some(value.clone())
                    }
                    _ => None,
                })
                .expect("fixture has a caller root with exactly one token");
            let args = [RuntimeValue::Function(target), caller_loan];
            let outcome = if execute {
                interpreter.execute(root, &args)
            } else {
                interpreter.call(root, &args)
            };
            if selected_consumed != actual_consumed {
                assert_eq!(
                    outcome.unwrap_err(),
                    format!("InterpreterAbiOwnershipMismatch: indirect parameters of {target}")
                );
                assert_eq!(interpreter.next_frame - frames, 2); // root + producer; target never entered
            } else if produced {
                assert_eq!(
                    outcome.unwrap_err(),
                    if repeated {
                        "Call return count mismatch".to_string()
                    } else {
                        format!("InterpreterAbiOwnershipMismatch: indirect results of {target}")
                    }
                );
                assert_eq!(interpreter.next_frame - frames, 3);
            } else {
                assert_eq!(outcome.unwrap().as_slice(), &[RuntimeValue::I64(17)]);
                assert_eq!(interpreter.next_frame - frames, 3);
            }
            assert_eq!(interpreter.call_depth, 0);
            assert_eq!(interpreter.live_root_tokens, tokens);
            let after = interpreter.ownership_summary();
            assert_eq!(after.live_heap_objects, before.live_heap_objects);
            assert_eq!(after.live_root_tokens, before.live_root_tokens);
            assert_eq!(after.total_allocations - before.total_allocations, 2);
            assert_eq!(after.total_destructions - before.total_destructions, 2);
            let events = &interpreter.ownership_events[event_start..];
            assert_eq!(
                events
                    .iter()
                    .filter(|e| matches!(e, OwnershipEvent::Released { .. }))
                    .count(),
                if repeated { 4 } else { 3 }
            );
            for (h, strong, alive, captures) in &saved {
                let e = &interpreter.heap.environments[*h];
                assert_eq!(
                    (e.strong_count, e.alive, &e.captures),
                    (*strong, *alive, captures)
                );
                assert!(
                    !events
                        .iter()
                        .any(|e| matches!(e, OwnershipEvent::Released { object } if object == h))
                );
            }
            for (h, e) in interpreter.heap.environments.iter() {
                if !tokens.contains(&h) {
                    assert!(!e.alive);
                    assert_eq!(e.strong_count, 0);
                    assert_eq!(
                        events
                            .iter()
                            .filter(|event| matches!(event,
                        OwnershipEvent::EnvironmentDestroyed { object } if *object == h))
                            .count(),
                        1
                    );
                }
            }
            assert!(
                matches!(interpreter.finish(), Err(FinishError::LiveRootTokens(ref roots)) if roots == &tokens)
            );
            interpreter.release_root(&caller[1]).unwrap();
            interpreter.release_root(&caller[0]).unwrap();
            let report = interpreter.finish().unwrap();
            assert_eq!(report.live_heap_objects, 0);
            assert_eq!(report.live_root_tokens, 0);
            assert_eq!(report.total_allocations, report.total_destructions);
        }
    }

    #[test]
    fn ordinary_indirect_borrowed_consumed_refuses_before_handoff() {
        check_ordinary_r2_parameters(false, true, true, false);
    }
    #[test]
    fn ordinary_indirect_consumed_borrowed_refusal_cleans_input_state() {
        check_ordinary_r2_parameters(true, false, false, false);
    }
    #[test]
    fn ordinary_indirect_matching_consumed_handoff_runs() {
        check_ordinary_r2_parameters(true, true, false, false);
    }
    #[test]
    fn ordinary_indirect_matching_consumed_results_keep_slot_disposal() {
        check_ordinary_r2_parameters(true, true, true, false);
        check_ordinary_r2_parameters(true, true, true, true);
    }
    #[test]
    fn ordinary_indirect_pre_handoff_error_precedes_cleanup_error() {
        // CP005 R1: reject this Consumed host argument before frame entry.
        // The legacy indirect-handoff and cleanup diagnostics are not reached
        // for an invalid consumed handle.
        for execute in [false, true] {
            let (module, producer, root, target) =
                ordinary_r2_parameter_module(true, false, false, false, true);
            crate::lir::validator::LirValidator::validate(&module).unwrap();
            let mut interpreter = Interpreter::validate(&module).unwrap();
            let caller = interpreter.call(producer, &[]).unwrap();
            let tokens = interpreter.live_root_tokens.clone();
            let before = interpreter.ownership_summary();
            let frames = interpreter.next_frame;
            let args = [
                RuntimeValue::Function(target),
                caller[1].clone(),
                RuntimeValue::Environment(EnvironmentHandle::from_u32(1_000_000)),
            ];
            let error = if execute {
                interpreter.execute(root, &args)
            } else {
                interpreter.call(root, &args)
            }
            .unwrap_err();
            assert_eq!(
                error,
                "InterpreterConsumedRoot: argument 2 has an invalid handle"
            );
            assert_eq!(interpreter.next_frame, frames);
            assert_eq!(interpreter.call_depth, 0);
            assert_eq!(interpreter.live_root_tokens, tokens);
            let after = interpreter.ownership_summary();
            assert_eq!(after.live_heap_objects, before.live_heap_objects);
            assert_eq!(after.live_root_tokens, before.live_root_tokens);
            assert_eq!(after.total_allocations, before.total_allocations);
            assert_eq!(after.total_destructions, before.total_destructions);
            interpreter.release_root(&caller[1]).unwrap();
            interpreter.release_root(&caller[0]).unwrap();
            assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
        }
    }
}
