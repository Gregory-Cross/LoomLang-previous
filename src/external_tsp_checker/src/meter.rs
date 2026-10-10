//! Local deterministic semantic-operation/scratch counter for math controls.
//! Units are explicit test counters, not B-reviewed runtime prices or any of
//! the eleven operational reserves. No transport, CPU, byte or cleanup claim.
use crate::model::{Check, Failure, Inconclusive};

#[derive(Clone, Debug)]
pub struct Meter {
    remaining: u64,
    used: u64,
    cell_limit: usize,
    live_cells: usize,
    peak_cells: usize,
    interrupted: bool,
    last_stage: &'static str,
}
impl Meter {
    pub fn new(work: u64, scratch_cells: usize) -> Self {
        Self {
            remaining: work,
            used: 0,
            cell_limit: scratch_cells,
            live_cells: 0,
            peak_cells: 0,
            interrupted: false,
            last_stage: "entry",
        }
    }
    pub fn used(&self) -> u64 {
        self.used
    }
    pub fn live_cells(&self) -> usize {
        self.live_cells
    }
    pub fn peak_cells(&self) -> usize {
        self.peak_cells
    }
    pub fn last_stage(&self) -> &'static str {
        self.last_stage
    }
    pub fn interrupt(&mut self) {
        self.interrupted = true;
    }
    pub fn step(&mut self, stage: &'static str) -> Check<()> {
        self.charge(1, stage)
    }
    pub fn charge(&mut self, amount: u64, stage: &'static str) -> Check<()> {
        self.last_stage = stage;
        if self.interrupted {
            return Err(Failure::inconclusive(Inconclusive::Interrupted));
        }
        if amount > self.remaining {
            return Err(Failure::inconclusive(Inconclusive::WorkExhausted));
        }
        let new_used = self
            .used
            .checked_add(amount)
            .ok_or_else(Failure::arithmetic)?;
        self.remaining -= amount;
        self.used = new_used;
        Ok(())
    }
    pub fn scoped<T>(&mut self, f: impl FnOnce(&mut Self) -> Check<T>) -> Check<T> {
        let before = self.live_cells;
        let result = f(self);
        self.live_cells = before;
        result
    }
    /// Reserve/test charge before initializing any element or allocating scratch.
    /// T may occupy different byte widths; this cell count is not a byte price.
    pub(crate) fn filled<T: Copy>(
        &mut self,
        len: usize,
        value: T,
        stage: &'static str,
    ) -> Check<Vec<T>> {
        self.last_stage = stage;
        if self.interrupted {
            return Err(Failure::inconclusive(Inconclusive::Interrupted));
        }
        let live = self
            .live_cells
            .checked_add(len)
            .ok_or_else(Failure::arithmetic)?;
        if live > self.cell_limit {
            return Err(Failure::inconclusive(Inconclusive::WorkspaceExhausted));
        }
        let amount = u64::try_from(len).map_err(|_| Failure::arithmetic())?;
        self.charge(amount, stage)?;
        let mut result = Vec::new();
        result
            .try_reserve_exact(len)
            .map_err(|_| Failure::inconclusive(Inconclusive::WorkspaceExhausted))?;
        self.live_cells = live;
        self.peak_cells = self.peak_cells.max(live);
        result.resize_with(len, || value);
        Ok(result)
    }
}
