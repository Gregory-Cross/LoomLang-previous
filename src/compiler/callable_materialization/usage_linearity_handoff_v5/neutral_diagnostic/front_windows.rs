//! Native kind6/7 sidecars: address identity only, never a native owner.
use super::*;
const KEY: usize = 203;
const GENERATION: usize = 204;
const LAST_EVENT: usize = 208;
const LAST_OPERATION: usize = 209;
// Census-only metadata, unused by existing source06 epoch writers.
const CENSUS_OPERAND_STATE: usize = 213;
const CENSUS_OPERAND: usize = 214;
const TRANSPORT_CENSUS: u64 = 0x6101;
const B12_CENSUS: u64 = 0x6121;
const B12_INDEPENDENT_CENSUS: u64 = 0x6141;
fn census_site(site: u64) -> bool {
    matches!(site, TRANSPORT_CENSUS | B12_CENSUS | B12_INDEPENDENT_CENSUS)
}

#[derive(Clone, Copy)]
pub(in super::super) struct Token {
    epoch: Epoch,
    key: u64,
    kind: u64,
    generation: u64,
}

fn active(c: &[u64]) -> bool {
    let owner = OWNERS + 16; // actual shared P Meter owner marker, id2
    c[LIFECYCLE] == P_ACTIVE && c[owner] == 2 && c[owner + 3] == 1 && c[owner + 4] == c[1]
}
fn bound(c: &[u64], token: Token) -> Result<usize, Invalid> {
    if !active(c) {
        return Err(Invalid::MismatchedState);
    }
    let b = epoch_base(c, token.epoch)?;
    if !matches!(token.kind, 6 | 7)
        || c[b + 2] != token.kind
        || c[b + 191] != 0
        || c[b + 5] != 1
        || c[b + KEY] != token.key
        || c[b + GENERATION] != token.generation
    {
        return Err(Invalid::MismatchedState);
    }
    Ok(b)
}
fn lookup(c: &[u64], kind: u64, key: u64) -> Result<Token, Invalid> {
    if !active(c) || !matches!(kind, 6 | 7) || key == 0 || c[2] > 256 {
        return Err(Invalid::Unavailable);
    }
    let mut found = None;
    for i in 0..c[2] as usize {
        let b = EPOCHS + i * 256;
        if c[b + 4] == c[1]
            && c[b + 2] == kind
            && c[b + 5] == 1
            && c[b + 191] == 0
            && c[b + KEY] == key
        {
            if found.is_some() {
                return Err(Invalid::MismatchedState);
            }
            if c[b + GENERATION] == 0 {
                return Err(Invalid::MismatchedState);
            }
            found = Some(Token {
                epoch: Epoch(c[b], c[NAMESPACE]),
                key,
                kind,
                generation: c[b + GENERATION],
            });
        }
    }
    found.ok_or(Invalid::Unavailable)
}

pub(in super::super) struct Guard {
    handle: Option<Handle>,
    token: Option<Token>,
    completed: bool,
}
impl Guard {
    pub(in super::super) fn open(
        handle: Option<Handle>,
        kind: u64,
        site: u64,
        key: u64,
        actual: &[u64],
        limits: &[u64],
    ) -> Self {
        let handle = handle.filter(|h| h.front_active());
        let token = handle
            .as_ref()
            .and_then(|h| h.front_open(kind, site, key, actual, limits));
        Self {
            handle,
            token,
            completed: false,
        }
    }
    pub(in super::super) fn observe(
        &self,
        before: &[u64],
        after: &[u64],
        failure: Option<NativeFailure>,
        site: u64,
    ) -> Option<Cause> {
        self.handle.as_ref().and_then(|h| {
            self.token
                .and_then(|t| h.front_event(t, before, after, failure, site))
        })
    }
    pub(in super::super) fn census_operand(&self, state: u64, value: Option<u64>) {
        if let Some(handle) = &self.handle {
            if let Some(token) = self.token {
                handle.front_census_operand(token, state, value);
            } else {
                handle.invalidate(Invalid::Unavailable);
            }
        }
    }
    pub(in super::super) fn invalidate(&self) {
        if let Some(handle) = &self.handle {
            handle.invalidate(Invalid::Shape);
        }
    }
    pub(in super::super) fn finish(mut self, actual: &[u64]) {
        if let Some(h) = &self.handle {
            if let Some(token) = self.token {
                h.front_close(token, actual);
            } else {
                h.invalidate(Invalid::Unavailable);
            }
        }
        self.completed = true;
    }
}
impl Drop for Guard {
    fn drop(&mut self) {
        if !self.completed {
            if let Some(h) = &self.handle {
                h.invalidate(Invalid::Unavailable);
            }
        }
    }
}

impl Handle {
    pub(in super::super) fn front_active(&self) -> bool {
        self.with(|c| Ok(active(c))).unwrap_or(false)
    }
    fn front_open(
        &self,
        kind: u64,
        site: u64,
        key: u64,
        actual: &[u64],
        limits: &[u64],
    ) -> Option<Token> {
        let valid = self.with(|c| {
            if !active(c) || !matches!(kind, 6 | 7) || key == 0 || c[2] > 256 {
                return Err(Invalid::MismatchedState);
            }
            if (0..c[2] as usize).any(|i| {
                let b = EPOCHS + i * 256;
                c[b + 4] == c[1]
                    && c[b + 2] == kind
                    && c[b + 5] == 1
                    && c[b + 191] == 0
                    && c[b + KEY] == key
            }) {
                return Err(Invalid::MismatchedState);
            }
            Ok(())
        });
        valid?;
        let epoch = self.window(kind, site, actual, limits, None)?;
        self.with(|c| {
            let b = epoch_base(c, epoch)?;
            if !active(c) || c[b + 191] != 0 || c[b + KEY] != 0 || c[b + GENERATION] != 0 {
                return Err(Invalid::MismatchedState);
            }
            let generation = sequence(c)?;
            c[b + KEY] = key;
            c[b + GENERATION] = generation;
            if kind == 7 && census_site(site) {
                c[b + CENSUS_OPERAND_STATE] = 0;
                c[b + CENSUS_OPERAND] = u64::MAX;
            }
            Ok(Token {
                epoch,
                key,
                kind,
                generation,
            })
        })
    }
    fn front_census_operand(&self, token: Token, state: u64, value: Option<u64>) {
        self.with(|c| {
            let b = bound(c, token)?;
            if token.kind != 7
                || !census_site(c[b + 3])
                || !matches!((state, value), (0 | 2, None) | (1, Some(_)))
            {
                return Err(Invalid::Shape);
            }
            c[b + CENSUS_OPERAND_STATE] = state;
            c[b + CENSUS_OPERAND] = value.unwrap_or(u64::MAX);
            Ok(())
        });
    }
    fn front_event(
        &self,
        token: Token,
        before: &[u64],
        after: &[u64],
        failure: Option<NativeFailure>,
        site: u64,
    ) -> Option<Cause> {
        self.with(|c| {
            let b = bound(c, token)?;
            if site == 0 {
                return Err(Invalid::Shape);
            }
            let cause = local_event(c, token.epoch, before, after, failure)?;
            c[b + LAST_EVENT] = c[0];
            c[b + LAST_OPERATION] = site; // exact own branch/mutation site
            Ok(cause)
        })
        .flatten()
    }
    pub(in super::super) fn front_bound_event(
        &self,
        kind: u64,
        key: u64,
        before: &[u64],
        after: &[u64],
        failure: Option<NativeFailure>,
        site: u64,
    ) -> Option<Cause> {
        let token = self.with(|c| lookup(c, kind, key))?;
        self.front_event(token, before, after, failure, site)
    }
    fn front_close(&self, token: Token, actual: &[u64]) {
        let valid = self.with(|c| {
            bound(c, token)?;
            Ok(())
        });
        if valid.is_some() {
            self.close(token.epoch, actual);
        }
        // Retained key/generation remain historical; row state2 cannot be looked up.
    }
}

#[cfg(test)]
#[path = "front_windows_tests.rs"]
mod tests;
