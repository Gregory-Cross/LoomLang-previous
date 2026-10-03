//! Scalar taps at P's existing native boundaries; never an accounting authority.
use super::*;

pub(in super::super) struct RoleGuard {
    handle: Handle,
    span: Option<Span>,
    completed: bool,
}

impl RoleGuard {
    pub(in super::super) fn finish(mut self, completed: bool) {
        self.completed = completed;
    }
}

impl Drop for RoleGuard {
    fn drop(&mut self) {
        if let Some(span) = self.span {
            self.handle.role_exit(span, self.completed);
        }
    }
}

/// A copied scalar observation. Repeated observations retain a checked count and
/// the latest actual operands. They are not summed into native work or capacity.
impl Handle {
    pub(in super::super) fn begin_role(&self, role: u64) -> RoleGuard {
        RoleGuard {
            handle: self.clone(),
            span: self.role_enter(role),
            completed: false,
        }
    }
    pub(in super::super) fn scratch(
        &self,
        site: usize,
        limit: u64,
        requested: u64,
        accepted: bool,
    ) {
        self.with(|c| {
            check_p_active(c)?;
            if !(1..=6).contains(&site) || accepted != (requested <= limit) {
                return Err(Invalid::Shape);
            }
            let b = DIMENSIONS + (site + 9) * 24;
            if c[b] != 0 && c[b + 8] != limit {
                return Err(Invalid::MismatchedState);
            }
            let count = plus(c[b + 2], 1)?;
            let event = sequence(c)?;
            c[b] = (site + 10) as u64;
            c[b + 1] = event;
            c[b + 2] = count;
            c[b + 3] = 6;
            c[b + 4] = c[1];
            c[b + 8] = limit;
            c[b + 9] = c[b + 9].max(requested);
            c[b + 10] = requested;
            c[b + 11] = u64::from(accepted);
            if !accepted && c[b + 12] == 0 {
                c[b + 12] = event;
                c[b + 13] = requested;
            }
            Ok(())
        });
    }
    pub(in super::super) fn in_role<T, E>(
        &self,
        role: u64,
        body: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        let mut guard = RoleGuard {
            handle: self.clone(),
            span: self.role_enter(role),
            completed: false,
        };
        let result = body();
        guard.completed = result.is_ok();
        result
    }
    pub(in super::super) fn dimension(&self, id: usize, values: &[u64]) {
        self.with(|c| {
            check_p_active(c)?;
            if id == 0 || id > 32 || values.len() > 16 {
                return Err(Invalid::Shape);
            }
            let base = DIMENSIONS + (id - 1) * 24;
            let count = plus(c[base + 2], 1)?;
            let event = sequence(c)?;
            c[base] = id as u64;
            c[base + 1] = event;
            c[base + 2] = count;
            c[base + 3] = values.len() as u64;
            c[base + 4] = c[1];
            c[base + 8..base + 24].fill(0);
            c[base + 8..base + 8 + values.len()].copy_from_slice(values);
            Ok(())
        });
    }

    pub(in super::super) fn producer(&self, mask: u64) {
        self.with(|c| -> Result<(), Invalid> {
            check_p_active(c)?;
            if mask == 0 || mask & !0x7fc != 0 {
                return Err(Invalid::Shape);
            }
            // This is actual producer entry, including zero-sized populations.
            // The ordinary primitive mask remains the actual meter attempt mask.
            let base = DIMENSIONS + 31 * 24;
            let event = sequence(c)?;
            c[base] = 32;
            c[base + 1] = event;
            c[base + 2] = plus(c[base + 2], 1)?;
            c[base + 3] = 1;
            c[base + 4] = c[1];
            c[base + 8] |= mask;
            Err(Invalid::UnexpectedProducer)
        });
    }

    pub(in super::super) fn owner_event(&self, id: usize, event_kind: u64) {
        self.with(|c| {
            check_p_active(c)?;
            if !(1..=16).contains(&id) || event_kind == 0 {
                return Err(Invalid::Shape);
            }
            let base = OWNERS + (id - 1) * 16;
            let count = plus(c[base + 2], 1)?;
            let live = match event_kind {
                1 => plus(c[base + 5], 1)?,
                2 => c[base + 5].checked_sub(1).ok_or(Invalid::MismatchedState)?,
                _ => return Err(Invalid::Shape),
            };
            let starts = plus(c[base + 7], u64::from(event_kind == 1))?;
            let drops = plus(c[base + 8], u64::from(event_kind == 2))?;
            let event = sequence(c)?;
            c[base + 5] = live;
            c[base + 6] = c[base + 6].max(live);
            c[base + 7] = starts;
            c[base + 8] = drops;
            c[base] = id as u64;
            c[base + 1] = event;
            c[base + 2] = count;
            c[base + 3] = event_kind;
            c[base + 4] = c[1];
            Ok(())
        });
    }

    /// Groups track actual live/drop counts, not allocated bytes. Grouped
    /// siblings remain distinguishable by their overlapping count; no physical
    /// memory or exact per-object census is inferred from these owner events.
    pub(in super::super) fn validation_owner_event(&self, name: &str, event: u64) {
        let id = match name {
            "epoch P shadow" => 4,
            "epoch P stored payload" => 5,
            "epoch P reconstructed payload" => 6,
            "epoch D predecessor" => 7,
            "epoch D indexes" | "epoch D occurrence index" => 8,
            "epoch D readiness" | "epoch D eligibility" | "epoch D profile" => 9,
            "epoch D lookup" => 10,
            "epoch D copied assembly" | "epoch D reconstructed assembly" => 11,
            "epoch D open dependency ids" => 12,
            "epoch D graph" => 13,
            "epoch D scc" => 14,
            "epoch D core families" | "epoch D core identity" => 15,
            "epoch D blockers" => 16,
            _ => {
                self.invalidate(Invalid::Shape);
                return;
            }
        };
        self.owner_event(id, event);
    }

    /// Existing AO guards supply properly nested spans. Child totals remain in
    /// their own role; the primitive hook increments only the active leaf.
    pub(in super::super) fn role_enter(&self, role: u64) -> Option<Span> {
        if !(1..=16).contains(&role) {
            self.invalidate(Invalid::Shape);
            return None;
        }
        self.enter(role)
    }

    pub(in super::super) fn role_exit(&self, span: Span, completed: bool) {
        self.with(|c| {
            check_p_active(c)?;
            let depth = c[3] as usize;
            if depth == 0 || span.1 != c[NAMESPACE] {
                return Err(Invalid::UnmatchedSpan);
            }
            let from = FRAMES + (depth - 1) * 64;
            let role = c[from + 1];
            if c[from] != span.0 || c[from + 18] != c[1] || !(1..=16).contains(&role) {
                return Err(Invalid::UnmatchedSpan);
            }
            let to = ATTRIBUTION + (role as usize - 1) * 48;
            // Preflight all arithmetic before changing the aggregate or stack.
            let count = plus(c[to + 1], 1)?;
            let partial = plus(c[to + 2], u64::from(!completed))?;
            for n in 0..16 {
                plus(c[to + 8 + n], c[from + 2 + n])?;
            }
            let event = sequence(c)?;
            c[to] = role;
            c[to + 1] = count;
            c[to + 2] = partial;
            c[to + 3] = event;
            c[to + 4] = c[1];
            for n in 0..16 {
                c[to + 8 + n] += c[from + 2 + n];
            }
            c[3] -= 1;
            Ok(())
        });
    }

    /// Only the sticky AO error selected by the native return branch may use
    /// this API. The token is supplied by that observer, never searched by time.
    pub(in super::super) fn returned_observer_failure(
        &self,
        cause: Cause,
        context: u64,
    ) -> Option<Cause> {
        self.with(|c| {
            check_p_active(c)?;
            let row = cause_base(c, cause)?;
            if context == 0 || !(1..=2).contains(&c[row + 4]) || !(1..=4).contains(&c[row + 13]) {
                return Err(Invalid::CauseLink);
            }
            c[row + 4] = 2;
            c[row + 5] = context;
            Ok(cause)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nd16_native_role_totals_are_exclusive_and_repeated_not_a_closed_log() {
        let owner = Owner::new().unwrap();
        let h = owner.handle();
        h.begin(1, &[0; 16]);
        let mut current = [0; 16];
        for _ in 0..12 {
            let a = h.role_enter(1).unwrap();
            let b = h.role_enter(2).unwrap();
            let before = current;
            current[0] += 2;
            current[14] += 2;
            h.primitive(Primitive::Category(0), 2, &before, &current, None);
            h.role_exit(b, true);
            h.role_exit(a, true);
        }
        let r = owner.report();
        assert_eq!(r.invalid, 0);
        let c = r.slab.unwrap();
        assert_eq!(c[ATTRIBUTION + 1], 12);
        assert_eq!(c[ATTRIBUTION + 8], 0);
        assert_eq!(c[ATTRIBUTION + 48 + 8], 24);
        assert_eq!(c[ATTRIBUTION + 48 + 22], 24);
        assert_eq!(c[4], 0);
    }

    #[test]
    fn nd16_native_dimension_observations_never_sum_allowances() {
        let owner = Owner::new().unwrap();
        let h = owner.handle();
        h.begin(1, &[0; 16]);
        h.dimension(3, &[8, 4]);
        h.dimension(3, &[8, 6]);
        let r = owner.report();
        assert_eq!(r.invalid, 0);
        let c = r.slab.unwrap();
        let b = DIMENSIONS + 2 * 24;
        assert_eq!(c[b + 2], 2);
        assert_eq!(&c[b + 8..b + 10], &[8, 6]);
        assert_eq!(&c[CURRENT..CURRENT + 16], &[0; 16]);
    }

    #[test]
    fn nd16_native_direct_producer_marks_zero_population_as_unexpected() {
        let owner = Owner::new().unwrap();
        let h = owner.handle();
        h.begin(1, &[0; 16]);
        h.producer((1 << 2) | (1 << 3));
        let r = owner.report();
        assert_ne!(r.invalid & (1 << Invalid::UnexpectedProducer as u64), 0);
        assert_eq!(r.slab.unwrap()[DIMENSIONS + 31 * 24 + 8], 12);
    }
    #[test]
    fn nd16_native_validation_owner_groups_retire_after_actual_values() {
        use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationV1;
        use std::{cell::Cell, rc::Rc};
        struct ActualDrop(Rc<Cell<u64>>);
        impl Drop for ActualDrop {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }
        let owner = Owner::new().unwrap();
        let h = owner.handle();
        h.begin(1, &[0; 16]);
        let observer = AuthorityObservationV1::new(|_, _| Ok(())).with_neutral(h);
        let dropped = Rc::new(Cell::new(0));
        let first = observer.validation_owner("epoch D eligibility", ActualDrop(dropped.clone()));
        let second = observer.validation_owner("epoch D profile", ActualDrop(dropped.clone()));
        let b = OWNERS + 8 * 16;
        assert_eq!(owner.report().slab.unwrap()[b + 5], 2);
        drop(first);
        assert_eq!(dropped.get(), 1);
        assert_eq!(owner.report().slab.unwrap()[b + 5], 1);
        drop(second);
        assert_eq!(dropped.get(), 2);
        let report = owner.report();
        assert_eq!(report.invalid, 0);
        let cells = report.slab.unwrap();
        assert_eq!(&cells[b + 5..b + 9], &[0, 2, 2, 2]);
    }
}
