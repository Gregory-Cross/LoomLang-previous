//! Internal test entrance for actual generated L1 code. No public run authority.
use super::*;
use crate::lir::types::{P0S1Failure, P0S1Profile, P0S1Receipt};
use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::cell::Cell;
use std::ptr::NonNull;
use super::super::runtime::l1_control::{NativeL1Control, WORD_SITE, CONTEXT_SITE};

// Independent test component envelopes. These do not qualify caller/artifact,
// hash-table implementations, machine spills/stack or the complete U_N.
const WORD_BYTES: usize = 1_048_576;
const EXTRA_SETUP: u64 = 3_153_920; // words + 4096 captures + 4096 holders + 2 MiB metadata envelope
const EXTRA_INIT: u64 = 133_120; // 131072 words + 1024 captures + 1024 holders
const EXTRA_TERMINAL: u32 = 16;

#[derive(Clone, Copy, Debug, Default)]
struct WordTerminal { base: usize, bytes: usize, alignment: usize, status: i32, deallocations: usize }
struct WordGrant<'a> { base: NonNull<u8>, layout: Layout, status: i32, terminal: &'a Cell<WordTerminal>, control: Option<&'a NativeL1Control> }
impl<'a> WordGrant<'a> {
    fn prepare(bytes: usize, terminal: &'a Cell<WordTerminal>, control: Option<&'a NativeL1Control>) -> Result<Self, P0S1Failure> {
        if bytes == 0 || bytes > WORD_BYTES { return Err(P0S1Failure::SetupBudget); }
        let layout = Layout::from_size_align(bytes, 8).map_err(|_| P0S1Failure::RequestOverflow)?;
        let base = if let Some(control) = control { control.acquire(WORD_SITE, layout)? }
            else { NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or(P0S1Failure::Allocation)? };
        Ok(Self { base, layout, status: 0, terminal, control })
    }
}
impl Drop for WordGrant<'_> {
    fn drop(&mut self) {
        if let Some(control) = self.control { self.status = control.first_status.get(); control.before_release(WORD_SITE); }
        let mut observation = WordTerminal { base: self.base.as_ptr() as usize,
            bytes: self.layout.size(), alignment: self.layout.align(), status: self.status, deallocations: 0 };
        self.terminal.set(observation); // status is fixed before the physical disposal call
        unsafe { dealloc(self.base.as_ptr(), self.layout); }
        if let Some(control) = self.control { control.released(WORD_SITE, self.base.as_ptr() as usize); }
        observation.deallocations = 1;
        self.terminal.set(observation); // records the return from that actual call
    }
}

pub(crate) struct NativeL1RunEvidence {
    pub(crate) status: i32,
    pub(crate) values: Vec<NativeScalar>,
    pub(crate) store: P0S1Receipt,
    pub(crate) frame_words: usize,
    pub(crate) transfer_words: usize,
    pub(crate) word_base: usize,
    pub(crate) word_request: usize,
    pub(crate) word_alignment: usize,
    pub(crate) word_cleanup_status: i32,
    pub(crate) word_deallocation_returns: usize,
    pub(crate) captures_deallocated: usize,
    pub(crate) runtime_capacities_before: (usize, usize, usize),
    pub(crate) runtime_capacities_after: (usize, usize, usize),
    pub(crate) tickets_issued: usize,
    pub(crate) ticket_slots: usize,
    pub(crate) ticket_base: usize,
    pub(crate) helper_failure: Option<crate::lir::types::p0_s2::P0S2Failure>,
    pub(crate) first_status_before_fallback: i32,
    pub(crate) sequence_cleanup_status: Option<i32>,
    pub(crate) sequence_cleanup_calls: usize,
}

impl JitArtifact {
    /// Executes only an observed, retained L1 export through secured test storage.
    /// Every public invocation remains held. This result is unqualified evidence.
    pub(crate) fn invoke_native_l1_for_test(&self, entry: LirFunctionId,
        arguments: &[NativeScalar], tasks: [&[i64]; 2], arena: i64,
        ticket_slots: usize, profile: P0S1Profile) -> NativeJitResult<NativeL1RunEvidence> {
        self.invoke_native_l1_controlled_for_test(entry, arguments, tasks, arena, ticket_slots, profile, None)
    }
    pub(crate) fn invoke_native_l1_controlled_for_test(&self, entry: LirFunctionId,
        arguments: &[NativeScalar], tasks: [&[i64]; 2], arena: i64, ticket_slots: usize,
        profile: P0S1Profile, control: Option<&NativeL1Control>) -> NativeJitResult<NativeL1RunEvidence> {
        self.validate_retained_authority().map_err(|error|
            NativeJitError::NativeEmissionValidation(error.to_string()))?;
        if self.inner.observation_mode != super::super::observation::NativeObservationMode::CleanupTrace {
            return Err(NativeJitError::InvalidInvocation("native L1 test entrance requires observed failure selection".into()));
        }
        let plan = self.inner.backend_authority.native_l1_plan(entry)
            .ok_or_else(|| NativeJitError::InvalidInvocation("no retained native L1 entry".into()))?;
        let [frame] = plan.frames.as_slice() else {
            return Err(NativeJitError::InvalidInvocation("native L1 test entrance requires one frame".into()));
        };
        let export = self.inner.exports.get(entry).and_then(Option::as_ref)
            .ok_or_else(|| NativeJitError::InvalidInvocation("native L1 export absent".into()))?;
        validate_scalar_components(&export.parameters)?;
        validate_scalar_components(&export.results)?;
        if arguments.len() != export.parameters.components.len() || !(0..=224).contains(&arena)
            || arguments.get(plan.arena_host_argument) != Some(&NativeScalar::I64(arena))
            || tasks.iter().any(|task| task.len() > 66) || ticket_slots > 65_536 {
            return Err(NativeJitError::InvalidInvocation("outside the internal L1 test entrance shape".into()));
        }
        let refusal = |error: P0S1Failure| { if let Some(control) = control { control.select(error.status()); }
            NativeJitError::InvalidInvocation(format!("L1 preparation: {error}")) };
        if control.is_some() && (plan.capture_descriptors.len() > 2
            || control.and_then(|control| control.cuts.observer_capacity).is_some_and(|n| n == 0 || n > 512)) {
            return Err(refusal(P0S1Failure::SetupBudget));
        }
        // Fixed test observer/controller copies have an independent allowance.
        let extra_setup = EXTRA_SETUP + if control.is_some() { 32_768 } else { 0 };
        let extra_work = EXTRA_INIT + if control.is_some() { 4_096 } else { 0 };
        if control.is_some() {
            let observer_size = 512usize.checked_mul(std::mem::size_of::<Option<super::super::observation::NativeCleanupRuntimeEvent>>()).unwrap();
            let control_size = std::mem::size_of::<NativeL1Control>()
                + 3 * std::mem::size_of::<[super::super::runtime::l1_control::DisposalRecord; 16]>()
                + 3 * std::mem::size_of::<crate::lir::interpreter::P0S2PrefixTrace>();
            if observer_size.checked_add(control_size).is_none_or(|n| n > 32_768) {
                return Err(refusal(P0S1Failure::SetupBudget));
            }
        }
        let ticket_bytes = u64::try_from(ticket_slots).ok().and_then(|n| n.checked_mul(32))
            .ok_or_else(|| refusal(P0S1Failure::RequestOverflow))?;
        let minimum_setup = extra_setup.checked_add(384 + 96).and_then(|n| n.checked_add(ticket_bytes))
            .ok_or_else(|| refusal(P0S1Failure::RequestOverflow))?;
        let task_words = u64::try_from(tasks[0].len() + tasks[1].len()).unwrap();
        let required_work = u64::try_from(ticket_slots).ok().and_then(|n| n.checked_mul(9))
            .and_then(|n| n.checked_add(extra_work)).and_then(|n| n.checked_add(2 * task_words + arena as u64))
            .ok_or_else(|| refusal(P0S1Failure::RequestOverflow))?;
        if profile.terminal_records < EXTRA_TERMINAL + 4 { return Err(refusal(P0S1Failure::TerminalBudget)); }
        if profile.root_records != 3 || ticket_slots < 3 || profile.setup_request_bytes < minimum_setup
            || profile.initialization_words < required_work || profile.terminal_records < EXTRA_TERMINAL + 4
            || profile.payload_request_bytes < 8 * (task_words + arena as u64) {
            return Err(refusal(P0S1Failure::SetupBudget));
        }
        let core_profile = P0S1Profile { setup_request_bytes: profile.setup_request_bytes - extra_setup,
            initialization_words: profile.initialization_words - extra_work,
            terminal_records: profile.terminal_records - EXTRA_TERMINAL, ..profile };
        let request = frame.request_bytes().map_err(|error|
            NativeJitError::InvalidInvocation(format!("L1 frame request: {error:#}")))?;
        // Host buffers and all holders are acquired before native code is called.
        let mut input = AlignedBuffer::new(&export.parameters)?;
        for (argument, component) in arguments.iter().zip(&export.parameters.components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let terminal = Cell::new(WordTerminal::default());
        let mut observer = if let Some(capacity) = control.and_then(|control| control.cuts.observer_capacity) {
            let mut observer = super::super::observation::NativeCleanupObserverContext::new(1, capacity)?;
            if let Some(sequence) = control.and_then(|control| control.cuts.observer_panic_at) { observer.inject_callback_panic_at(sequence); }
            Some(observer)
        } else { None };
        let mut words = WordGrant::prepare(request, &terminal, control).map_err(refusal)?;
        let mut context = ContextGrant { value: Some(unsafe { NativeInvocationContext::l1_context_for_test(&self.inner.runtime, control) }
            .map_err(refusal)?), control };
        unsafe { context.l1_set_control(control); }
        if let Some(observer) = observer.as_mut() { unsafe { context.l1_observer_for_call(observer); } }
        if let Err(error) = context.prepare_l1_captures(plan) {
            words.status = error.status(); return Err(refusal(error));
        }
        let prepared = if control.is_some() {
            unsafe { super::super::runtime::prepared_s2::NativePreparedS2::prepare_l1_controlled(core_profile, tasks, arena, ticket_slots, control) }
        } else {
            super::super::runtime::prepared_s2::NativePreparedS2::prepare_l1_core(core_profile, tasks, arena, ticket_slots)
        };
        let owner = match prepared {
            Ok(owner) => owner,
            Err((error, _)) => {
                words.status = error.status(); context.l1_fix_status(error.status());
                return Err(NativeJitError::InvalidInvocation(format!("L1 core preparation: {error}")));
            }
        };
        if let Err(error) = context.install_prepared_s2_core(owner, self.target().runtime_abi_identity()) {
            words.status = error.status(); context.l1_fix_status(error.status()); return Err(refusal(error));
        }
        context.l1_words_for_call(words.base.as_ptr().cast());
        let before = context.l1_runtime_census();
        let allocation_limit = context.l1_block_ordinary_allocation();
        // No Interpreter body and no host-written loop/result: this is the
        // artifact's generated machine-code export with its real native context.
        let status = call_export_with_context(&mut context, export, &mut output, &input);
        if let Some(control) = control { control.generated_returned.set(true); }
        words.status = status;
        context.l1_fix_status(status);
        if control.is_some_and(|control| control.cuts.abandon_after_generated_return) {
            let control = control.unwrap(); control.abandonment_reached.set(true);
            if status == 0 { context.l1_fix_status(crate::lir::types::p0_s2::P0S2Failure::UndischargedOwner.status()); }
            context.l1_restore_ordinary_allocation(allocation_limit);
            drop(context); drop(words);
            if let Some(observer) = observer { control.observer_failed.set(observer.finish().is_err()); }
            return Err(NativeJitError::InvalidInvocation("L1 controlled abandonment after generated return".into()));
        }
        let first_status_before_fallback = context.l1_selected_status();
        let sequence_cleanup = context.l1_sequence_cleanup_census();
        let tickets = context.l1_ticket_census();
        let captures_deallocated = match context.finish_l1_captures(status) {
            Ok(count) => count,
            Err(error) => { words.status = error.status(); context.l1_fix_status(error.status()); context.l1_restore_ordinary_allocation(allocation_limit);
                context.l1_words_for_call(std::ptr::null_mut());
                return Err(refusal(error)); }
        };
        let done = match context.finish_prepared_s2_core() {
            Ok(done) => done,
            Err(error) => {
                words.status = error.status(); context.l1_fix_status(error.status()); context.l1_restore_ordinary_allocation(allocation_limit);
                context.l1_words_for_call(std::ptr::null_mut());
                return Err(NativeJitError::InvalidInvocation(format!("L1 terminal: {error}")));
            }
        };
        assert!(!done.capture_activated, "L1 core must not report a legacy scalar RC transfer");
        let after = context.l1_runtime_census();
        context.l1_restore_ordinary_allocation(allocation_limit);
        context.l1_words_for_call(std::ptr::null_mut());
        if let Err(error) = context.finish() {
            context.l1_fix_status(P0S1Failure::RuntimeIdentity.status());
            words.status = P0S1Failure::RuntimeIdentity.status();
            return Err(NativeJitError::InvalidInvocation(error.into()));
        }
        drop(context);
        drop(words);
        if let Some(observer) = observer { if let Some(control) = control { control.observer_failed.set(observer.finish().is_err()); } }
        let word_terminal = terminal.get();
        // Read/copy host results only after preparation owners have terminated.
        let values = if status == 0 { export.results.components.iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()? } else { Vec::new() };
        Ok(NativeL1RunEvidence { status, values, store: done.store,
            frame_words: frame.frame_words, transfer_words: frame.transfer_words,
            word_base: word_terminal.base, word_request: word_terminal.bytes,
            word_alignment: word_terminal.alignment, word_cleanup_status: word_terminal.status,
            word_deallocation_returns: word_terminal.deallocations, captures_deallocated,
            runtime_capacities_before: before, runtime_capacities_after: after,
            tickets_issued: tickets.0, ticket_slots: tickets.1, ticket_base: tickets.2,
            helper_failure: done.first_failure, first_status_before_fallback,
            sequence_cleanup_status: sequence_cleanup.0, sequence_cleanup_calls: sequence_cleanup.1 })
    }
}

struct ContextGrant<'a> { value: Option<Box<NativeInvocationContext>>, control: Option<&'a NativeL1Control> }
impl std::ops::Deref for ContextGrant<'_> {
    type Target = NativeInvocationContext;
    fn deref(&self) -> &Self::Target { self.value.as_ref().unwrap() }
}
impl std::ops::DerefMut for ContextGrant<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target { self.value.as_mut().unwrap() }
}
impl Drop for ContextGrant<'_> {
    fn drop(&mut self) {
        if let Some(mut value) = self.value.take() {
            value.l1_prepare_context_drop();
            let identity = std::ptr::from_ref(&*value) as usize;
            if let Some(control) = self.control { control.before_release(CONTEXT_SITE); }
            drop(value);
            if let Some(control) = self.control { control.released(CONTEXT_SITE, identity); }
        }
    }
}
