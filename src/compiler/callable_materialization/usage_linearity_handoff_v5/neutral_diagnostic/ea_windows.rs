//! EA associations occupy unused tails of native-window rows, not owner rows.
//! This layer owns diagnostic scalars only. Address keys are never dereferenced.
use super::*;

const KIND: usize = 191;
const STATE: usize = 192;
const KEY: usize = 193;
const GENERATION: usize = 194;
const CONSTRUCTOR: usize = 195;
const SITE: usize = 196;
const LAST: usize = 197;
const FINAL: usize = 198;
const RETIRED: usize = 199;
const OUTCOME: usize = 200;
const SCOPE: u64 = 1;
const BUDGET: u64 = 2;
const PENDING: u64 = 1;
const MOVING: u64 = 2;
const LIVE: u64 = 3;
const CLOSED_ASSOCIATION: u64 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub(in super::super) struct Association {
    pub epoch: Epoch,
    pub generation: u64,
    pub constructor: u64,
}

fn active(cells: &[u64]) -> Result<(), Invalid> {
    if cells[96] != 3 || cells[1] == 0 || cells[1] != cells[98] {
        Err(Invalid::MismatchedState)
    } else {
        Ok(())
    }
}

fn base(cells: &[u64], token: Association) -> Result<usize, Invalid> {
    active(cells)?;
    let b = epoch_base(cells, token.epoch)?;
    if cells[b + GENERATION] != token.generation
        || token.generation == 0
        || cells[b + CONSTRUCTOR] != token.constructor
        || token.constructor == 0
    {
        return Err(Invalid::MismatchedState);
    }
    Ok(b)
}

fn scope_at(cells: &[u64], token: Association, key: u64) -> Result<usize, Invalid> {
    let b = base(cells, token)?;
    if key == 0
        || cells[b + KIND] != SCOPE
        || cells[b + KEY] != key
        || !matches!(cells[b + STATE], PENDING | LIVE)
        || cells[b + 5] != 1
    {
        return Err(Invalid::MismatchedState);
    }
    Ok(b)
}

fn by_key(cells: &[u64], key: u64) -> Result<Association, Invalid> {
    active(cells)?;
    if key == 0 || cells[2] > 256 {
        return Err(Invalid::Shape);
    }
    let mut found = None;
    for i in 0..cells[2] as usize {
        let b = EPOCHS + i * 256;
        if cells[b + 4] == cells[1]
            && cells[b + KIND] == SCOPE
            && matches!(cells[b + STATE], PENDING | LIVE)
            && cells[b + KEY] == key
        {
            if found.is_some() {
                return Err(Invalid::MismatchedState);
            }
            found = Some(Association {
                epoch: Epoch(cells[b], cells[NAMESPACE]),
                generation: cells[b + GENERATION],
                constructor: cells[b + CONSTRUCTOR],
            });
        }
    }
    found.ok_or(Invalid::Unavailable)
}

impl Handle {
    /// Called after the actual stack Meter exists, before its first reserve.
    pub(in super::super) fn ea_scope_pending(
        &self,
        stack_key: u64,
        site: u64,
        initial: &[u64; 17],
        limits: &[u64; 21],
    ) -> Option<Association> {
        self.with(|c| {
            active(c)?;
            if stack_key == 0 || site == 0 || c[111] != 0 || c[112] != 0 {
                return Err(Invalid::MismatchedState);
            }
            // An actual live key collision must not publish a second owner.
            if (0..c[2].min(256) as usize).any(|i| {
                let b = EPOCHS + i * 256;
                c[b + 4] == c[1]
                    && c[b + KIND] == SCOPE
                    && matches!(c[b + STATE], PENDING | LIVE)
                    && c[b + KEY] == stack_key
            }) {
                return Err(Invalid::MismatchedState);
            }
            if c[2] >= 256 {
                return Err(Invalid::Capacity);
            }
            let generation = plus(c[0], 1)?;
            let id = c[2] + 1;
            let b = EPOCHS + c[2] as usize * 256;
            c[b] = id;
            c[b + 2] = 80;
            c[b + 3] = site;
            c[b + 4] = c[1];
            c[b + 5] = 1;
            c[b + 6] = 17;
            c[b + 7] = 21;
            c[b + 16..b + 33].copy_from_slice(initial);
            c[b + 51..b + 68].copy_from_slice(initial);
            c[b + 86..b + 107].copy_from_slice(limits);
            c[b + KIND] = SCOPE;
            c[b + STATE] = PENDING;
            c[b + KEY] = stack_key;
            c[b + GENERATION] = generation;
            c[b + CONSTRUCTOR] = generation;
            c[b + SITE] = site;
            c[0] = generation;
            c[2] = id;
            c[111] = id;
            c[112] = generation;
            Ok(Association {
                epoch: Epoch(id, c[NAMESPACE]),
                generation,
                constructor: generation,
            })
        })
    }

    pub(in super::super) fn ea_scope_moving(&self, token: Association) {
        self.with(|c| {
            let b = base(c, token)?;
            if c[b + KIND] != SCOPE
                || c[b + STATE] != PENDING
                || c[111] != token.epoch.0
                || c[112] != token.constructor
            {
                return Err(Invalid::MismatchedState);
            }
            c[b + STATE] = MOVING;
            Ok(())
        });
    }

    pub(in super::super) fn ea_scope_publish(&self, token: Association, key: u64) {
        self.with(|c| {
            let b = base(c, token)?;
            if key == 0
                || c[b + KIND] != SCOPE
                || c[b + STATE] != MOVING
                || c[111] != token.epoch.0
                || c[112] != token.constructor
            {
                return Err(Invalid::MismatchedState);
            }
            for i in 0..c[2] as usize {
                let other = EPOCHS + i * 256;
                if other != b
                    && c[other + 4] == c[1]
                    && c[other + KIND] == SCOPE
                    && matches!(c[other + STATE], PENDING | LIVE)
                    && c[other + KEY] == key
                {
                    return Err(Invalid::MismatchedState);
                }
            }
            let count = plus(c[117], 1)?;
            c[b + KEY] = key;
            c[b + STATE] = LIVE;
            c[b + OUTCOME] = 1;
            c[117] = count;
            c[111] = 0;
            c[112] = 0;
            Ok(())
        });
    }

    pub(in super::super) fn ea_scope_lookup(&self, key: u64) -> Option<Association> {
        self.with(|c| by_key(c, key))
    }

    /// Native before/after vectors are supplied by the already-borrowed Meter.
    pub(in super::super) fn ea_scope_observe(
        &self,
        token: Association,
        key: u64,
        before: &[u64; 17],
        after: &[u64; 17],
        failure: Option<NativeFailure>,
    ) -> Option<Cause> {
        self.with(|c| {
            scope_at(c, token, key)?;
            local_event(c, token.epoch, before, after, failure)
        })
        .flatten()
    }

    /// Called by the actual Meter destructor, never a Scope view destructor.
    pub(in super::super) fn ea_scope_retire(
        &self,
        token: Association,
        key: u64,
        actual: &[u64; 17],
        unwinding: bool,
    ) {
        self.with(|c| {
            let b = scope_at(c, token, key)?;
            if c[b + 5] != 1 || &c[b + 51..b + 68] != actual {
                return Err(Invalid::MismatchedState);
            }
            let pending = c[b + STATE] == PENDING;
            if pending && (c[111] != token.epoch.0 || c[112] != token.constructor) {
                return Err(Invalid::MismatchedState);
            }
            if pending && !unwinding && c[b + 8] == 0 {
                return Err(Invalid::MismatchedState);
            }
            let live = if pending {
                c[117]
            } else {
                c[117].checked_sub(1).ok_or(Invalid::Arithmetic)?
            };
            let seq = plus(c[0], 1)?;
            c[b + 5] = 2;
            c[b + STATE] = if pending { 5 } else { CLOSED_ASSOCIATION };
            c[b + FINAL] = seq;
            c[b + RETIRED] = seq;
            if pending {
                c[b + OUTCOME] = if unwinding { 4 } else { 3 };
                c[111] = 0;
                c[112] = 0;
            }
            c[117] = live;
            c[0] = seq;
            Ok(())
        });
    }

    pub(in super::super) fn ea_constructor_finished(&self, token: Association, success: bool) {
        self.with(|c| {
            let b = base(c, token)?;
            let valid = c[b + KIND] == SCOPE
                && if success {
                    c[b + STATE] == LIVE && c[b + OUTCOME] == 1
                } else {
                    c[b + STATE] == 5 && c[b + 5] == 2 && matches!(c[b + OUTCOME], 3 | 4)
                };
            if !valid || c[111] == token.epoch.0 || c[112] == token.constructor {
                return Err(Invalid::MismatchedState);
            }
            Ok(())
        });
    }

    pub(in super::super) fn ea_budget_open(
        &self,
        site: u64,
        ordinal: u64,
        actual: &[u64; 30],
        limits: &[u64; 14],
    ) -> Option<Association> {
        if !(1..=3).contains(&ordinal) || site == 0 {
            self.invalidate(Invalid::Shape);
            return None;
        }
        self.with(|c| {
            active(c)?;
            if c[2] >= 256 {
                return Err(Invalid::Capacity);
            }
            if (0..c[2] as usize).any(|i| {
                let b = EPOCHS + i * 256;
                c[b + 4] == c[1] && c[b + KIND] == BUDGET && c[b + 202] == ordinal
            }) {
                return Err(Invalid::MismatchedState);
            }
            let generation = plus(c[0], 1)?;
            let count = plus(c[118], 1)?;
            let epoch = Epoch(c[2] + 1, c[NAMESPACE]);
            let b = EPOCHS + c[2] as usize * 256;
            c[b] = epoch.0;
            c[b + 2] = 81;
            c[b + 3] = site;
            c[b + 4] = c[1];
            c[b + 5] = 1;
            c[b + 6] = 30;
            c[b + 7] = 14;
            c[b + 16..b + 46].copy_from_slice(actual);
            c[b + 51..b + 81].copy_from_slice(actual);
            c[b + 86..b + 100].copy_from_slice(limits);
            c[b + KIND] = BUDGET;
            c[b + STATE] = LIVE;
            c[b + GENERATION] = generation;
            c[b + CONSTRUCTOR] = generation;
            c[b + SITE] = site;
            c[b + OUTCOME] = 1;
            c[b + 202] = ordinal;
            c[2] = epoch.0;
            c[118] = count;
            c[0] = generation;
            Ok(Association {
                epoch,
                generation,
                constructor: generation,
            })
        })
    }

    pub(in super::super) fn ea_budget_final(
        &self,
        token: Association,
        actual: &[u64; 30],
        site: u64,
    ) -> Option<u64> {
        self.with(|c| {
            let b = base(c, token)?;
            if c[b + KIND] != BUDGET
                || c[b + STATE] != LIVE
                || c[b + 5] != 1
                || c[b + FINAL] != 0
                || site == 0
                || &c[b + 51..b + 81] != actual
            {
                return Err(Invalid::MismatchedState);
            }
            let seq = plus(c[0], 1)?;
            c[b + FINAL] = seq;
            c[b + 201] = site;
            c[0] = seq;
            Ok(seq)
        })
    }

    pub(in super::super) fn ea_budget_retire(
        &self,
        token: Association,
        final_site: u64,
        final_sequence: u64,
    ) {
        self.with(|c| {
            let b = base(c, token)?;
            if c[b + KIND] != BUDGET
                || c[b + STATE] != LIVE
                || c[b + 5] != 1
                || final_sequence == 0
                || c[b + FINAL] != final_sequence
                || c[b + LAST] >= c[b + FINAL]
                || c[b + 201] != final_site
            {
                return Err(Invalid::MismatchedState);
            }
            let count = c[118].checked_sub(1).ok_or(Invalid::Arithmetic)?;
            let seq = plus(c[0], 1)?;
            c[b + STATE] = CLOSED_ASSOCIATION;
            c[b + 5] = 2;
            c[b + RETIRED] = seq;
            c[118] = count;
            c[0] = seq;
            Ok(())
        });
    }
}
