//! Direction 4, E1 (cfg(test) only; Claude A's ruling of 2026-11-04): validate an
//! immutable module once per artifact, then build a fresh `Interpreter` per
//! invocation from that one validation. Nothing here is a production path, a
//! proof-state artifact or evidence that any check may be omitted.
//!
//! - Arm B1 keeps every check that runs today except the repeated
//!   `validate_with_limits` of the same module: the token is minted by the
//!   unchanged `Interpreter::validate_with_limits`, borrows the same module, and
//!   each invocation repeats the identity and nonzero-limits checks before it
//!   gets a fresh interpreter.
//! - Arm B2 (a measurement arm only) also satisfies the prepared route's replay
//!   of `validate_module_structure` for that one module while a guard lives. Its
//!   result is the replay's cost, never a safety result.
use super::*;
use std::cell::Cell;
use std::marker::PhantomData;
use std::rc::Rc;
use std::time::Instant;

type LocalSumCleanups = std::collections::HashMap<
    (LirFunctionId, ValueId),
    (
        crate::lir::ids::OwnershipAtomId,
        crate::lir::inst::SumVariant,
        Box<[ValueId]>,
    ),
>;

/// The one validation of one module: the report and the local-sum cleanup map
/// that `validate_with_limits` derived, and the module it borrowed.
pub(crate) struct ValidatedModuleForTest<'a> {
    module: &'a LirModule,
    ownership_report: OwnershipValidationReport,
    local_sum_cleanups: LocalSumCleanups,
}

/// Per-invocation construction costs of a token interpreter (nanoseconds).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ConstructionNs {
    pub(crate) identity_ns: u128,
    pub(crate) limits_ns: u128,
    pub(crate) clone_ns: u128,
    pub(crate) fresh_ns: u128,
}

impl<'a> ValidatedModuleForTest<'a> {
    /// Mints the token by the unchanged production validator, exactly once:
    /// `Interpreter::validate_with_limits(module, limits)`. The never-run
    /// interpreter it returns is taken apart; its fresh state is discarded.
    pub(crate) fn mint(module: &'a LirModule, limits: InterpreterLimits) -> Result<Self, String> {
        let Interpreter {
            module: validated,
            ownership_report,
            local_sum_cleanups,
            ..
        } = Interpreter::validate_with_limits(module, limits)?;
        debug_assert!(std::ptr::eq(validated, module));
        Ok(Self {
            module,
            ownership_report,
            local_sum_cleanups,
        })
    }

    /// The module this token validated.
    pub(crate) fn module(&self) -> &'a LirModule {
        self.module
    }

    /// Arm B1's construction: the identity check (the same module object, which
    /// the shared borrow keeps unchanged), the nonzero-limits check with the
    /// production message, a copy of the report and cleanup map, and fresh
    /// mutable state exactly as `validate_with_limits` builds it.
    pub(crate) fn interpreter(
        &self,
        module: &'a LirModule,
        limits: InterpreterLimits,
    ) -> Result<(Interpreter<'a>, ConstructionNs), String> {
        let mut ns = ConstructionNs::default();
        let t = Instant::now();
        if !std::ptr::eq(self.module, module) {
            return Err("validated-module token is for a different module".into());
        }
        ns.identity_ns = t.elapsed().as_nanos();
        let t = Instant::now();
        if limits.max_call_depth == 0 || limits.max_steps == 0 {
            return Err("interpreter limits must be nonzero".into());
        }
        ns.limits_ns = t.elapsed().as_nanos();
        let t = Instant::now();
        let ownership_report = self.ownership_report.clone();
        let local_sum_cleanups = self.local_sum_cleanups.clone();
        ns.clone_ns = t.elapsed().as_nanos();
        let t = Instant::now();
        let interpreter = fresh_interpreter(module, ownership_report, local_sum_cleanups, limits);
        ns.fresh_ns = t.elapsed().as_nanos();
        Ok((interpreter, ns))
    }

    /// Arm B2's guard: while it lives, the prepared route's replay on this
    /// token's module is skipped (and counted); validation's own replay is not
    /// (G145-03). Refuses another module.
    /// The guard borrows the module and is not `Send` (R1, G141-06), so it
    /// cannot outlive the module or be dropped on another thread.
    pub(crate) fn b2_replay_guard(
        &self,
        module: &'a LirModule,
    ) -> Result<B2ReplayGuard<'a>, String> {
        if !std::ptr::eq(self.module, module) {
            return Err("validated-module token is for a different module".into());
        }
        B2_MODULE.with(|cell| {
            if cell.get() != 0 {
                return Err("a B2 replay guard is already active".to_string());
            }
            cell.set(module as *const LirModule as usize);
            Ok(())
        })?;
        B2_SATISFIED.with(|cell| cell.set(0));
        Ok(B2ReplayGuard {
            _bound: PhantomData,
        })
    }
}

thread_local! {
    static B2_MODULE: Cell<usize> = const { Cell::new(0) };
    static B2_SATISFIED: Cell<u64> = const { Cell::new(0) };
}

/// Clears the B2 module on drop, including on unwind. Bound to the module's
/// lifetime and not `Send`, like the attribution guards (R1, G141-06).
pub(crate) struct B2ReplayGuard<'a> {
    _bound: PhantomData<(&'a LirModule, Rc<()>)>,
}

impl B2ReplayGuard<'_> {
    /// How many `validate_module_structure` calls this guard satisfied.
    pub(crate) fn satisfied(&self) -> u64 {
        B2_SATISFIED.with(Cell::get)
    }
}

impl Drop for B2ReplayGuard<'_> {
    fn drop(&mut self) {
        B2_MODULE.with(|cell| cell.set(0));
    }
}

/// Called at the prepared route's replay (interpreter.rs, `run_p0_s2_prepared_inner`;
/// cfg(test) only), never by validation's own replay (G145-03): true, and
/// counted, only while a B2 guard for exactly this module object is active.
pub(crate) fn b2_replay_satisfied(module: &LirModule) -> bool {
    let address = module as *const LirModule as usize;
    let active = B2_MODULE.with(|cell| cell.get() == address && address != 0);
    if active {
        B2_SATISFIED.with(|cell| cell.set(cell.get() + 1));
    }
    active
}

/// The fresh state, from the one shared literal `Interpreter::fresh` (the
/// validate-once production patch replaced this module's copy of it).
fn fresh_interpreter<'a>(
    module: &'a LirModule,
    ownership_report: OwnershipValidationReport,
    local_sum_cleanups: LocalSumCleanups,
    limits: InterpreterLimits,
) -> Interpreter<'a> {
    Interpreter::fresh(module, ownership_report, local_sum_cleanups, limits)
}
