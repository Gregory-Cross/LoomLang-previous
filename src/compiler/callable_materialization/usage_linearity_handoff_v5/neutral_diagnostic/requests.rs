//! One AO callback request and its native failure, separate from publication.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Request {
    namespace: u64,
    transaction: u64,
    sequence: u64,
}

const BEFORE_P: u64 = 1;
const P_ACCEPTED: u64 = 2;
const P_DENIED: u64 = 3;
const MIRROR_DENIED: u64 = 4;
const NORMALIZATION_DENIED: u64 = 5;
// Header 11 = cause row, 12 = phase, 13 = P event, 14/15 = raw work/amount.

fn check(cells: &[u64], request: Request) -> Result<(), Invalid> {
    check_p_active(cells)?;
    if request.namespace != cells[NAMESPACE]
        || request.transaction == 0
        || request.transaction != cells[1]
        || request.sequence == 0
        || request.sequence != cells[5]
        || cells[12] == 0
    {
        return Err(Invalid::RequestLink);
    }
    Ok(())
}

fn capture(
    cells: &mut [u64],
    origin: u64,
    context: u64,
    event: u64,
    error: NativeFailure,
    before: &[u64],
    after: &[u64],
) -> Result<Cause, Invalid> {
    check_p_active(cells)?;
    if before.len() != after.len() || before.len() > MAX_LOCAL || cells[1] == 0 {
        return Err(Invalid::Shape);
    }
    let count = cells[10] as usize;
    if count >= CAUSE_CAPACITY {
        return Err(Invalid::Capacity);
    }
    let seq = sequence(cells)?;
    let row = CAUSES + count * 96;
    cells[row] = count as u64 + 1;
    cells[row + 1] = cells[1];
    cells[row + 2] = 0; // explicitly non-window origin, not an invented epoch
    cells[row + 3] = seq;
    cells[row + 4] = 1;
    cells[row + 5] = context;
    cells[row + 6] = error.code;
    cells[row + 7] = error.resource;
    cells[row + 8] = error.limit;
    cells[row + 9] = error.amount;
    cells[row + 10] = before.len() as u64;
    cells[row + 13] = origin; // 1=P, 2=normalization, 3=mirror, 4=AO addition
    cells[row + 14] = context;
    cells[row + 15] = event;
    if context == cells[5] {
        cells[row + 86] = cells[14];
        cells[row + 87] = cells[15];
    }
    cells[row + 16..row + 16 + before.len()].copy_from_slice(before);
    cells[row + 51..row + 51 + after.len()].copy_from_slice(after);
    cells[10] += 1;
    Ok(Cause {
        namespace: cells[NAMESPACE],
        transaction: cells[1],
        epoch: 0,
        sequence: seq,
        row: count as u64 + 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nd16_request_wrong_primitive_resource_or_amount_keeps_native_event() {
        for (kind, amount) in [(Primitive::Category(11), 4), (Primitive::Category(1), 5)] {
            for denied in [false, true] {
                let owner = Owner::new().unwrap();
                let h = owner.handle();
                h.begin(1, &[0; 16]);
                let request = h.authority_request(3, 4).unwrap();
                h.request_operand(request, Primitive::Category(1), 4);
                let mut after = [0; 16];
                if !denied {
                    if let Primitive::Category(c) = kind {
                        after[c] = amount;
                    }
                    after[14] = amount;
                }
                let failure = denied.then_some(NativeFailure {
                    code: 1,
                    resource: 2,
                    limit: 3,
                    amount,
                });
                h.primitive(kind, amount, &[0; 16], &after, failure);
                assert!(h.finish_request(request, denied).is_none());
                let report = owner.report();
                assert_eq!(report.diagnostic[4], Invalid::RequestLink as u64);
                let cells = report.slab.unwrap();
                assert_eq!(&cells[CURRENT..CURRENT + 16], &after);
                assert_eq!(&cells[ACCEPTED..ACCEPTED + 16], &after);
                assert_eq!(cells[10], 0);
                assert_eq!(cells[80] != 0, denied);
                assert_eq!(report.compiler[0], 0);
            }
        }
    }

    #[test]
    fn nd16_request_foreign_owner_token_cannot_close_a_matching_request() {
        let a = Owner::new().unwrap();
        let b = Owner::new().unwrap();
        let ah = a.handle();
        let bh = b.handle();
        ah.begin(1, &[0; 16]);
        bh.begin(1, &[0; 16]);
        let ar = ah.authority_request(1, 0).unwrap();
        let br = bh.authority_request(1, 0).unwrap();
        assert_eq!(ar.sequence, br.sequence);
        assert_ne!(ar.namespace, br.namespace);
        bh.request_operand(br, Primitive::Category(0), 0);
        bh.primitive(Primitive::Category(0), 0, &[0; 16], &[0; 16], None);
        assert!(bh.finish_request(ar, false).is_none());
        assert_eq!(b.report().slab.unwrap()[5], br.sequence);
        bh.finish_request(br, false);
        assert_eq!(b.report().slab.unwrap()[5], 0);
        assert_eq!(b.report().diagnostic[4], Invalid::RequestLink as u64);
        assert_eq!(a.report().invalid, 0);
    }

    #[test]
    fn nd16_request_stale_and_nested_tokens_preserve_actual_debit() {
        let owner = Owner::new().unwrap();
        let h = owner.handle();
        h.begin(1, &[0; 16]);
        let first = h.authority_request(1, 0).unwrap();
        h.request_operand(first, Primitive::Category(0), 0);
        h.primitive(Primitive::Category(0), 0, &[0; 16], &[0; 16], None);
        assert!(h.finish_request(first, false).is_none());
        assert_eq!(owner.report().invalid, 0);
        let second = h.authority_request(1, 1).unwrap();
        h.request_operand(second, Primitive::Category(0), 1);
        assert!(h.authority_request(1, 2).is_none());
        let mut after = [0; 16];
        after[0] = 1;
        after[14] = 1;
        h.primitive(Primitive::Category(0), 1, &[0; 16], &after, None);
        assert!(h.finish_request(first, false).is_none());
        assert_eq!(owner.report().slab.as_ref().unwrap()[5], second.sequence);
        assert!(h.finish_request(second, false).is_none());
        let report = owner.report();
        assert_eq!(report.diagnostic[4], Invalid::RequestLink as u64);
        let cells = report.slab.unwrap();
        assert_eq!(cells[5], 0);
        assert_eq!(&cells[ACCEPTED..ACCEPTED + 16], &after);
        assert_eq!(report.compiler[0], 0);
    }

    #[test]
    fn nd16_request_missing_or_duplicate_primitive_invalidates_only_diagnostics() {
        for duplicate in [false, true] {
            let owner = Owner::new().unwrap();
            let h = owner.handle();
            h.begin(1, &[0; 16]);
            let request = h.authority_request(1, 0).unwrap();
            h.request_operand(request, Primitive::Category(0), 0);
            if duplicate {
                for _ in 0..2 {
                    h.primitive(Primitive::Category(0), 0, &[0; 16], &[0; 16], None);
                }
            }
            h.finish_request(request, false);
            assert_eq!(owner.report().diagnostic[4], Invalid::RequestLink as u64);
            assert_eq!(owner.report().compiler[0], 0);
        }
    }

    #[test]
    fn nd16_request_cause_exhaustion_keeps_native_first_denial_and_invalidity() {
        let owner = Owner::new().unwrap();
        let h = owner.handle();
        h.begin(1, &[0; 16]);
        for i in 0..17 {
            let request = h.authority_request(3, 4).unwrap();
            h.request_operand(request, Primitive::Category(1), 4);
            h.primitive(
                Primitive::Category(1),
                4,
                &[0; 16],
                &[0; 16],
                Some(NativeFailure {
                    code: 1,
                    resource: 2,
                    limit: 3,
                    amount: 4,
                }),
            );
            let cause = h.finish_request(request, true);
            if i < 16 {
                h.handled(cause.unwrap(), request.sequence);
            } else {
                assert!(cause.is_none());
            }
        }
        let report = owner.report();
        let cells = report.slab.unwrap();
        assert_eq!(cells[10], 16);
        assert_eq!(cells[9], 16);
        assert_ne!(cells[80], 0);
        assert_eq!(cells[85], 4);
        assert_eq!(report.diagnostic[4], Invalid::Capacity as u64);
        assert_eq!(report.compiler[0], 0);
    }
}

pub(super) fn primitive_request(
    cells: &mut [u64],
    event: u64,
    kind: Primitive,
    amount: u64,
    before: &[u64; 16],
    after: &[u64; 16],
    error: Option<NativeFailure>,
    direct: bool,
) -> Result<Option<Cause>, Invalid> {
    check_p_active(cells)?;
    if cells[5] == 0 && cells[12] == 0 {
        if cells[11] != 0
            || cells[13..16].iter().any(|value| *value != 0)
            || cells[90] != 0
            || cells[91] != 0
        {
            return Err(Invalid::RequestLink);
        }
        if direct {
            let error = error.ok_or(Invalid::CauseLink)?;
            if !(1..=2).contains(&error.code) || !(1..=16).contains(&error.resource) {
                return Err(Invalid::Shape);
            }
            return capture(
                cells,
                super::ea_context::OriginKind::PPrivate as u64,
                0,
                event,
                error,
                before,
                after,
            )
            .map(Some);
        }
        return Ok(None);
    }
    if cells[5] == 0 || cells[12] == 0 || direct {
        return Err(Invalid::RequestLink);
    }
    let operand_matches = match kind {
        Primitive::Category(index) => cells[90] == index as u64 + 1 && cells[91] == amount,
        _ => false,
    };
    if cells[12] != BEFORE_P || cells[13] != 0 || !operand_matches {
        return Err(Invalid::RequestLink);
    }
    cells[13] = event;
    if let Some(error) = error {
        let cause = capture(cells, 1, cells[5], event, error, before, after)?;
        cells[11] = cause.row;
        cells[12] = P_DENIED;
    } else {
        cells[12] = P_ACCEPTED;
    }
    // AO owns its captured token until finish_request validates and returns it.
    Ok(None)
}

impl Handle {
    pub(in super::super) fn authority_request(&self, work: u64, amount: u64) -> Option<Request> {
        self.with(|cells| {
            check_p_active(cells)?;
            if cells[1] == 0 || cells[5] != 0 || work == 0 {
                return Err(Invalid::RequestLink);
            }
            let sequence = sequence(cells)?;
            cells[5] = sequence;
            cells[11] = 0;
            cells[12] = BEFORE_P;
            cells[13] = 0;
            cells[14] = work;
            cells[15] = amount;
            cells[90] = 0;
            cells[91] = 0;
            Ok(Request {
                namespace: cells[NAMESPACE],
                transaction: cells[1],
                sequence,
            })
        })
    }

    pub(in super::super) fn active_request(&self, work: u64, amount: u64) -> Option<Request> {
        self.with(|cells| {
            let request = Request {
                namespace: cells[NAMESPACE],
                transaction: cells[1],
                sequence: cells[5],
            };
            check(cells, request)?;
            if cells[12] != BEFORE_P || cells[14] != work || cells[15] != amount {
                return Err(Invalid::RequestLink);
            }
            Ok(request)
        })
    }

    /// Bind the actual normalization result before the native meter is invoked.
    /// The diagnostic independently checks the work-to-resource mapping.
    pub(in super::super) fn request_operand(&self, request: Request, kind: Primitive, amount: u64) {
        self.with(|cells| {
            check(cells, request)?;
            let category = match cells[14] {
                1 | 7 => 0,
                2 | 6 => 13,
                3 => 1,
                4 => 11,
                5 => 12,
                _ => return Err(Invalid::RequestLink),
            };
            if cells[12] != BEFORE_P
                || cells[13] != 0
                || cells[90] != 0
                || kind != Primitive::Category(category)
                || (cells[14] != 5 && amount != cells[15])
            {
                return Err(Invalid::RequestLink);
            }
            cells[90] = category as u64 + 1;
            cells[91] = amount;
            Ok(())
        });
    }

    pub(in super::super) fn normalization_failure(
        &self,
        request: Request,
        error: NativeFailure,
        actual: &[u64; 16],
    ) {
        self.with(|cells| {
            check(cells, request)?;
            if cells[12] != BEFORE_P || cells[13] != 0 || &cells[CURRENT..CURRENT + 16] != actual {
                return Err(Invalid::RequestLink);
            }
            // These are unchanged P context vectors, not an arithmetic-local meter.
            let cause = capture(cells, 2, request.sequence, 0, error, actual, actual)?;
            cells[11] = cause.row;
            cells[12] = NORMALIZATION_DENIED;
            Ok(())
        });
    }

    pub(in super::super) fn mirror_failure(
        &self,
        request: Request,
        error: NativeFailure,
        before: &[u64; 6],
        after: &[u64; 6],
    ) {
        self.with(|cells| {
            check(cells, request)?;
            if cells[12] != P_ACCEPTED || cells[13] == 0 || cells[11] != 0 {
                return Err(Invalid::RequestLink);
            }
            let cause = capture(cells, 3, request.sequence, cells[13], error, before, after)?;
            cells[11] = cause.row;
            cells[12] = MIRROR_DENIED;
            Ok(())
        });
    }

    pub(in super::super) fn finish_request(&self, request: Request, failed: bool) -> Option<Cause> {
        self.with(|cells| {
            check(cells, request)?;
            let phase = cells[12];
            let row = cells[11];
            let expected = if failed {
                (phase == NORMALIZATION_DENIED && cells[13] == 0
                    || (phase == P_DENIED || phase == MIRROR_DENIED) && cells[13] != 0)
                    && row != 0
            } else {
                phase == P_ACCEPTED && cells[13] != 0 && row == 0
            };
            if !expected {
                return Err(Invalid::RequestLink);
            }
            let cause = if failed {
                if row > cells[10] || row > CAUSE_CAPACITY as u64 {
                    return Err(Invalid::CauseLink);
                }
                let base = CAUSES + (row as usize - 1) * 96;
                let cause = Cause {
                    namespace: cells[NAMESPACE],
                    transaction: request.transaction,
                    epoch: 0,
                    sequence: cells[base + 3],
                    row,
                };
                let base = cause_base(cells, cause)?;
                if cells[base + 5] != request.sequence {
                    return Err(Invalid::CauseLink);
                }
                Some(cause)
            } else {
                None
            };
            cells[5] = 0;
            cells[11..16].fill(0);
            cells[90] = 0;
            cells[91] = 0;
            Ok(cause)
        })
        .flatten()
    }

    /// Called only when AO's actual checked_add fails and establishes its latch.
    pub(in super::super) fn addition_failure(&self, left: u64, right: u64) -> Option<Cause> {
        self.with(|cells| {
            check_p_active(cells)?;
            if cells[5] != 0 || left.checked_add(right).is_some() {
                return Err(Invalid::RequestLink);
            }
            let context = sequence(cells)?;
            capture(
                cells,
                4,
                context,
                0,
                NativeFailure {
                    code: 2,
                    resource: 20,
                    limit: 0,
                    amount: right,
                },
                &[left, right],
                &[left, right],
            )
        })
    }

    /// Exact cause's initial link, never a last-error search.
    pub(in super::super) fn origin_context(&self, cause: Cause) -> Option<u64> {
        self.with(|cells| {
            let row = cause_base(cells, cause)?;
            Ok(cells[row + 14])
        })
    }
}
