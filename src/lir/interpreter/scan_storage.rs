//! Source-derived, pre-entry frame-map storage for the held SCAN class.
//! Actual Interpreter frames lease these maps; no frame map is grown on entry.
//! Actual call/return sites also lease pre-entry buffers; SCAN remains held.
use super::{FrameId, InterpreterFrame};
use crate::lir::function::LirFunction;
use crate::lir::ids::LirFunctionId;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FrameStorageError { BadDepth, ActiveLease, ExtentMismatch, DirtyLease }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FrameMapPlan {
    pub(super) depth: usize,
    pub(super) values: usize,
    pub(super) owned: usize,
    pub(super) arguments: usize,
    pub(super) returns: usize,
    pub(super) requested: usize,
}
pub(super) struct PreparedFramePool {
    pub(super) plan: FrameMapPlan,
    pub(super) frames: Vec<Option<InterpreterFrame>>,
    pub(super) buffers: Option<PreparedCallBuffers>,
}

pub(super) type CallWords = smallvec::SmallVec<[super::RuntimeValue; 4]>;
pub(super) struct BufferSlot {
    pub(super) words: Option<CallWords>,
    // Inline words move with their real SmallVec header. Only spilled backing
    // has a stable allocation identity across a lease/recycle.
    pub(super) heap_identity: Option<(usize, usize)>,
}
pub(super) struct PreparedCallBuffers {
    pub(super) arguments: Vec<BufferSlot>,
    pub(super) returns: Vec<BufferSlot>,
}
impl BufferSlot {
    pub(super) fn identity(words: &CallWords) -> Option<(usize, usize)> {
        words.spilled().then(|| (words.as_ptr() as usize, words.capacity()))
    }
    fn ready(&self, required: usize, width: usize) -> Result<(), FrameStorageError> {
        if required > width { return Err(FrameStorageError::ExtentMismatch); }
        let words = self.words.as_ref().ok_or(FrameStorageError::ActiveLease)?;
        if !words.is_empty() || words.capacity() < width || Self::identity(words) != self.heap_identity {
            return Err(FrameStorageError::DirtyLease);
        }
        Ok(())
    }
    fn take(&mut self, required: usize, width: usize) -> Result<CallWords, FrameStorageError> {
        self.ready(required, width)?;
        self.words.take().ok_or(FrameStorageError::ActiveLease)
    }
    fn recycle(&mut self, mut words: CallWords, width: usize)
        -> Result<(), (FrameStorageError, CallWords)>
    {
        if self.words.is_some() { return Err((FrameStorageError::ActiveLease, words)); }
        if words.capacity() < width || Self::identity(&words) != self.heap_identity {
            return Err((FrameStorageError::ExtentMismatch, words));
        }
        // RuntimeValue cells are aliases/IDs. Logical owner cleanup is separate
        // and remains solely with validated frame custody, never with this clear.
        words.clear(); self.words = Some(words); Ok(())
    }
}
// R12: result publication owns the actual buffer, destination frame and
// recycle slot together. All fallible geometry/identity checks precede the
// first SSA write; publication/drain/recycle then has no fallible suffix.
pub(super) struct CheckedReturnPublication<'pool, 'frame, 'results> {
    slot: &'pool mut BufferSlot,
    words: CallWords,
    frame: &'frame mut InterpreterFrame,
    results: &'results [crate::lir::ids::ValueId],
}
impl CheckedReturnPublication<'_, '_, '_> {
    pub(super) fn publish(mut self) {
        for (id, value) in self.results.iter().zip(self.words.drain(..)) {
            self.frame.values[*id] = Some(value);
        }
        self.slot.words = Some(self.words);
    }
}
impl PreparedFramePool {
    pub(super) fn checked_return_publication<'pool, 'frame, 'results>(&'pool mut self,
        depth: usize, words: CallWords, results: &'results [crate::lir::ids::ValueId],
        frame: &'frame mut InterpreterFrame)
        -> Result<CheckedReturnPublication<'pool, 'frame, 'results>, (FrameStorageError, CallWords)>
    {
        if words.len() != results.len() || words.len() > self.plan.returns
            || results.iter().any(|id| frame.values.get(*id).is_none()) {
            return Err((FrameStorageError::ExtentMismatch, words));
        }
        let width = self.plan.returns;
        let slot = match self.buffer_slot(depth, true) { Ok(slot) => slot, Err(error) => return Err((error, words)) };
        if slot.words.is_some() { return Err((FrameStorageError::ActiveLease, words)); }
        if words.capacity() < width || BufferSlot::identity(&words) != slot.heap_identity {
            return Err((FrameStorageError::ExtentMismatch, words));
        }
        Ok(CheckedReturnPublication { slot, words, frame, results })
    }
    fn buffer_slot(&mut self, depth: usize, returning: bool) -> Result<&mut BufferSlot, FrameStorageError> {
        let index = depth.checked_sub(1).ok_or(FrameStorageError::BadDepth)?;
        let buffers = self.buffers.as_mut().ok_or(FrameStorageError::ExtentMismatch)?;
        (if returning { &mut buffers.returns } else { &mut buffers.arguments })
            .get_mut(index).ok_or(FrameStorageError::BadDepth)
    }
    pub(super) fn preflight_call(&mut self, depth: usize, arguments: usize, returns: usize)
        -> Result<(), FrameStorageError>
    {
        let next = depth.checked_add(1).ok_or(FrameStorageError::BadDepth)?;
        let arg_width = self.plan.arguments; let ret_width = self.plan.returns;
        self.buffer_slot(depth, false)?.ready(arguments, arg_width)?;
        self.buffer_slot(next, true)?.ready(returns, ret_width)?;
        Ok(())
    }
    pub(super) fn take_arguments(&mut self, depth: usize, required: usize) -> Result<CallWords, FrameStorageError> {
        let width = self.plan.arguments; self.buffer_slot(depth, false)?.take(required, width)
    }
    // The production SCAN return now leases through CheckedScanReturn.
    // Keep the raw acquisition API only for the existing component controls.
    #[cfg(test)]
    pub(super) fn take_returns(&mut self, depth: usize, required: usize) -> Result<CallWords, FrameStorageError> {
        let width = self.plan.returns; self.buffer_slot(depth, true)?.take(required, width)
    }
    pub(super) fn recycle_arguments(&mut self, depth: usize, words: CallWords)
        -> Result<(), (FrameStorageError, CallWords)>
    {
        let width = self.plan.arguments;
        match self.buffer_slot(depth, false) { Ok(slot) => slot.recycle(words, width), Err(e) => Err((e, words)) }
    }
    pub(super) fn recycle_returns(&mut self, depth: usize, words: CallWords)
        -> Result<(), (FrameStorageError, CallWords)>
    {
        let width = self.plan.returns;
        match self.buffer_slot(depth, true) { Ok(slot) => slot.recycle(words, width), Err(e) => Err((e, words)) }
    }
}

// These are local functions in the real prepared entry. The same source is
// expanded for component controls. No public entry or warning suppression is
// introduced, and every reserve/initialization remains production Rust.
macro_rules! preparation_functions {
    () => {
        use crate::lir::interpreter::scan_storage::{BufferSlot, CallWords, FrameMapPlan, PreparedCallBuffers, PreparedFramePool};
        fn derive_scan_frame_map_plan(module: &crate::lir::module::LirModule, depth: usize)
            -> Result<FrameMapPlan, &'static str>
        {
            use std::mem::size_of;
            if depth==0 { return Err("InvalidDepth"); }
            if module.closure_planning.plans.values().any(|r|
                r.storage==crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate) {
                return Err("StackClassUnsupported");
            }
            let values=module.functions.values().map(|f|f.values.len()).max().unwrap_or(0);
            let owned=module.functions.values().map(|f|f.ownership_provenance.atoms.len()).max().unwrap_or(0);
            if let Some(source) = &module.private_p0_s1
                && source.requires_scan_frame_storage() {
                source.check_scan_frame_slot_extents(module, values, owned)
                    .map_err(|_| "ScanPhysicalSlots")?;
            }
            let words=values.checked_mul(size_of::<Option<crate::lir::interpreter::RuntimeValue>>())
                .and_then(|n|owned.checked_mul(size_of::<Option<crate::lir::ids::ValueId>>()).and_then(|m|n.checked_add(m)))
                .ok_or("Overflow")?;
            let headers=depth.checked_mul(size_of::<Option<crate::lir::interpreter::InterpreterFrame>>()).ok_or("Overflow")?;
            let backing=depth.checked_mul(words).ok_or("Overflow")?;
            let mut arguments = module.functions.values().map(|f| f.abi_signature.params.len()).max().unwrap_or(0);
            let mut returns = module.functions.values().map(|f| f.abi_signature.returns.len()).max().unwrap_or(0);
            for function in module.functions.values() {
                for instruction in function.instructions.values() {
                    use crate::lir::inst::Instruction;
                    let count = match &instruction.operation {
                        Instruction::CallStatic { args, .. } => args.len(),
                        Instruction::CallIndirect { arguments, .. } => arguments.len(),
                        _ => 0,
                    };
                    arguments = arguments.max(count);
                }
                for block in function.blocks.values() {
                    if let Some(term) = &block.terminator {
                        if let crate::lir::inst::Terminator::Return { values } = &term.operation {
                            returns = returns.max(values.len());
                        }
                    }
                }
            }
            let buffer_bytes = if arguments == 0 && returns == 0 { 0 } else {
                let rows = std::alloc::Layout::array::<BufferSlot>(depth).map_err(|_| "Overflow")?.size();
                let arg_words = if arguments > 4 { std::alloc::Layout::array::<crate::lir::interpreter::RuntimeValue>(arguments).map_err(|_| "Overflow")?.size() } else { 0 };
                let ret_words = if returns > 4 { std::alloc::Layout::array::<crate::lir::interpreter::RuntimeValue>(returns).map_err(|_| "Overflow")?.size() } else { 0 };
                let payload = arg_words.checked_add(ret_words).and_then(|n| n.checked_mul(depth)).ok_or("Overflow")?;
                rows.checked_mul(2).and_then(|n| n.checked_add(payload)).ok_or("Overflow")?
            };
            let requested=headers.checked_add(backing).and_then(|n|n.checked_add(buffer_bytes))
                .and_then(|n|n.checked_add(size_of::<Option<PreparedFramePool>>())).ok_or("Overflow")?;
            if headers>isize::MAX as usize || words>isize::MAX as usize || requested>isize::MAX as usize { return Err("Overflow"); }
            Ok(FrameMapPlan {depth,values,owned,arguments,returns,requested})
        }
        fn scan_empty_cells<T>(extent:usize,status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>)
            -> Result<Vec<Option<T>>, &'static str>
        {
            let mut cells=Vec::new();
            cells.try_reserve_exact(extent).map_err(|_| {
                status.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into()); "Allocation"
            })?;
            cells.resize_with(extent,||None);Ok(cells)
        }
        fn acquire_scan_frame_pool(module:&crate::lir::module::LirModule,depth:usize,plan:FrameMapPlan,
            allowance:usize,status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>)
            -> Result<PreparedFramePool, &'static str>
        {
            acquire_scan_frame_pool_observed(module, depth, plan, allowance, status, &mut |_, _, _, _| false)
        }
        // Hook phases: 0 before a reserve, 1 after that reserve succeeds, 2 after
        // an error has dropped all provisional locals. Only phases 0/1 may
        // request a simulated Allocation refusal. Production passes a no-op.
        fn acquire_scan_frame_pool_observed<H: FnMut(u8, usize, usize, usize) -> bool>(
            module:&crate::lir::module::LirModule, depth:usize, plan:FrameMapPlan,
            allowance:usize, status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>, hook:&mut H)
            -> Result<PreparedFramePool, &'static str>
        {
            if plan!=derive_scan_frame_map_plan(module,depth)? {return Err("PlanMismatch");}
            if allowance<plan.requested {return Err("Budget");}
            fn reserve<T, H: FnMut(u8, usize, usize, usize) -> bool>(count:usize,
                status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>, hook:&mut H, next:&mut usize)
                -> Result<Vec<T>, &'static str>
            {
                let site=*next; *next=next.checked_add(1).ok_or("Overflow")?;
                let bytes=std::alloc::Layout::array::<T>(count).map_err(|_| "Overflow")?.size();
                let fail=|status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>| {
                    status.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into()); "Allocation"
                };
                if hook(0,site,0,bytes) {return Err(fail(status));}
                let mut value=Vec::new();
                value.try_reserve_exact(count).map_err(|_| fail(status))?;
                if hook(1,site,value.as_ptr() as usize,bytes) {return Err(fail(status));}
                Ok(value)
            }
            fn reserve_cells<T, H: FnMut(u8, usize, usize, usize) -> bool>(count:usize,
                status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>, hook:&mut H, next:&mut usize)
                -> Result<Vec<Option<T>>, &'static str>
            {
                let site=*next; *next=next.checked_add(1).ok_or("Overflow")?;
                let bytes=std::alloc::Layout::array::<Option<T>>(count).map_err(|_| "Overflow")?.size();
                if hook(0,site,0,bytes) {
                    status.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into()); return Err("Allocation");
                }
                let value=scan_empty_cells::<T>(count,status)?;
                if hook(1,site,value.as_ptr() as usize,bytes) {
                    status.get_or_insert(crate::lir::types::P0S1Failure::Allocation.into()); return Err("Allocation");
                }
                Ok(value)
            }
            fn buffer_rows<H: FnMut(u8, usize, usize, usize) -> bool>(depth:usize,width:usize,
                status:&mut Option<crate::lir::types::p0_s2::P0S2Failure>,hook:&mut H,next:&mut usize)
                -> Result<Vec<BufferSlot>, &'static str>
            {
                let mut rows=reserve::<BufferSlot,_>(depth,status,hook,next)?;
                for _ in 0..depth {
                    let words=if width>4 {
                        let backing=reserve::<crate::lir::interpreter::RuntimeValue,_>(width,status,hook,next)?;
                        CallWords::from_vec(backing)
                    } else {CallWords::new()};
                    if words.capacity()<width {return Err("ExtentMismatch");}
                    let heap_identity=BufferSlot::identity(&words);
                    rows.push(BufferSlot {words:Some(words),heap_identity});
                }
                Ok(rows)
            }
            let mut next=0usize;
            // All owners live inside this closure. On Err, Rust drops them
            // (including adopted maps/backings) before the phase-2 callback.
            let result=(|| {
                let mut frames=reserve::<Option<crate::lir::interpreter::InterpreterFrame>,_>(plan.depth,status,hook,&mut next)?;
                for _ in 0..plan.depth {
                    let values=reserve_cells::<crate::lir::interpreter::RuntimeValue,_>(plan.values,status,hook,&mut next)?;
                    let owned=reserve_cells::<crate::lir::ids::ValueId,_>(plan.owned,status,hook,&mut next)?;
                    frames.push(Some(crate::lir::interpreter::InterpreterFrame {
                        id:crate::lir::interpreter::FrameId::from_u32(0),function:crate::lir::ids::LirFunctionId::from_u32(0),
                        values:cranelift_entity::SecondaryMap::from(values),owned_values:cranelift_entity::SecondaryMap::from(owned),
                        stack_environments:cranelift_entity::SecondaryMap::from(Vec::<Option<crate::lir::interpreter::EnvironmentHandle>>::new()),
                    }));
                }
                let buffers=if plan.arguments==0 && plan.returns==0 {None} else {
                    Some(PreparedCallBuffers {
                        arguments:buffer_rows(plan.depth,plan.arguments,status,hook,&mut next)?,
                        returns:buffer_rows(plan.depth,plan.returns,status,hook,&mut next)?,
                    })
                };
                Ok(PreparedFramePool {plan,frames,buffers})
            })();
            if result.is_err() {let _=hook(2,next,0,0);}
            result
        }
    };
}
pub(super) use preparation_functions;

impl PreparedFramePool {
    pub(super) fn take(&mut self, depth: usize, id: FrameId, function_id: LirFunctionId,
        function: &LirFunction) -> Result<InterpreterFrame, FrameStorageError>
    {
        if function.values.len() > self.plan.values || function.ownership_provenance.atoms.len() > self.plan.owned {
            return Err(FrameStorageError::ExtentMismatch);
        }
        let index = depth.checked_sub(1).ok_or(FrameStorageError::BadDepth)?;
        let slot = self.frames.get_mut(index).ok_or(FrameStorageError::BadDepth)?;
        let frame = slot.as_ref().ok_or(FrameStorageError::ActiveLease)?;
        if frame.values.as_values_slice().len() != self.plan.values
            || frame.owned_values.as_values_slice().len() != self.plan.owned
            || !frame.stack_environments.as_values_slice().is_empty()
            || frame.values.values().any(Option::is_some)
            || frame.owned_values.values().any(Option::is_some) {
            return Err(FrameStorageError::DirtyLease);
        }
        let mut frame = slot.take().ok_or(FrameStorageError::ActiveLease)?;
        frame.id = id; frame.function = function_id;
        Ok(frame)
    }
    pub(super) fn recycle(&mut self, depth: usize, mut frame: InterpreterFrame)
        -> Result<(), (FrameStorageError, InterpreterFrame)>
    {
        let Some(index) = depth.checked_sub(1) else { return Err((FrameStorageError::BadDepth, frame)); };
        let Some(slot) = self.frames.get_mut(index) else { return Err((FrameStorageError::BadDepth, frame)); };
        if slot.is_some() { return Err((FrameStorageError::ActiveLease, frame)); }
        if frame.values.as_values_slice().len() != self.plan.values
            || frame.owned_values.as_values_slice().len() != self.plan.owned
            || !frame.stack_environments.as_values_slice().is_empty() {
            return Err((FrameStorageError::ExtentMismatch, frame));
        }
        // Caller invokes this only after its ordinary exact failure cleanup and
        // stack-lifetime cleanup. These cells are aliases/IDs, not heap release
        // authority; do not invent a logical ownership event while clearing.
        for value in frame.values.values_mut() { *value = None; }
        for value in frame.owned_values.values_mut() { *value = None; }
        *slot = Some(frame);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::interpreter::RuntimeValue;
    use crate::lir::module::LirModule;
    use cranelift_entity::SecondaryMap;
    use std::mem::size_of;
    preparation_functions!();
    #[test]
    fn scan_frame_pool_real_maps_adopt_presecured_storage_and_keep_frame_layout() {
        assert_eq!(size_of::<InterpreterFrame>(), 112);
        let cells = scan_empty_cells::<RuntimeValue>(6, &mut None).unwrap();
        let pointer = cells.as_ptr(); let capacity = cells.capacity();
        let mut map = SecondaryMap::<crate::lir::ids::ValueId, _>::from(cells);
        assert_eq!(map.as_values_slice().as_ptr(), pointer);
        assert_eq!(map.capacity(), capacity);
        for k in 0..32 { for i in 0..6 { map[crate::lir::ids::ValueId::from_u32(i)] = Some(RuntimeValue::I64(k)); } }
        assert_eq!(map.as_values_slice().as_ptr(), pointer);
        assert_eq!(map.capacity(), capacity);
        assert_eq!(map.as_values_slice().len(), 6);
    }
    #[test]
    fn scan_frame_pool_budget_and_reconstruction_precede_acquisition() {
        let module = LirModule::new();
        let plan = derive_scan_frame_map_plan(&module, 2).unwrap();
        // No function rows: only two frame headers and one Option<pool> header.
        assert_eq!(plan.requested, 2 * 112 + size_of::<Option<PreparedFramePool>>());
        let _positive = acquire_scan_frame_pool(&module, 2, plan, plan.requested, &mut None).unwrap();
        assert_eq!(acquire_scan_frame_pool(&module, 2, plan, plan.requested - 1, &mut None).err().unwrap(), "Budget");
        let mut forged = plan; forged.requested = 0;
        assert_eq!(acquire_scan_frame_pool(&module, 2, forged, usize::MAX, &mut None).err().unwrap(), "PlanMismatch");
        assert_eq!(derive_scan_frame_map_plan(&module, 0).unwrap_err(), "InvalidDepth");
        assert_eq!(derive_scan_frame_map_plan(&module, usize::MAX).unwrap_err(), "Overflow");
    }
}
