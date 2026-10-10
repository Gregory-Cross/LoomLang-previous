//! A bounded kernel-work proxy and cumulative requested vector-payload ledger.
//! These are not compiler meters, wall time, physical peak RAM or full costs.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Stage {
    Admission,
    Seed,
    Tour,
    Acquisition,
    Mapping,
    Weights,
    Tree,
    Prices,
    Proposal,
    Observation,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_exact_and_one_short_reach_allocation_boundary() {
        // Two i128 operands request 2 * 16 = 32 bytes. Allocation requests one
        // proxy unit; the two content writes request two more proxy units.
        assert_eq!(std::mem::size_of::<i128>(), 16);
        let mut exact = Meter::new(KernelBudget {
            work: 3,
            requested_payload_bytes: 32,
            proposals: 0,
        });
        assert_eq!(
            exact.copy(Stage::Mapping, &[10i128, 11]).unwrap(),
            vec![10, 11]
        );
        assert_eq!(exact.counters().work, 3);
        assert_eq!(exact.counters().requested_payload_bytes, 32);
        let mut short = Meter::new(KernelBudget {
            work: 3,
            requested_payload_bytes: 31,
            proposals: 0,
        });
        assert_eq!(
            short.copy(Stage::Mapping, &[10i128, 11]),
            Err(Failure::PayloadLimit(Stage::Mapping))
        );
        assert_eq!(short.counters().work, 0);
        assert_eq!(short.counters().requested_payload_bytes, 0);
    }

    #[test]
    fn later_content_refusal_retains_the_allocation_request() {
        let mut short = Meter::new(KernelBudget {
            work: 2,
            requested_payload_bytes: 32,
            proposals: 0,
        });
        assert_eq!(
            short.copy(Stage::Mapping, &[10i128, 11]),
            Err(Failure::WorkLimit(Stage::Mapping))
        );
        assert_eq!(short.counters().work, 1);
        assert_eq!(short.counters().requested_payload_bytes, 32);
    }

    #[test]
    fn proposal_refusal_preserves_the_previous_count() {
        let mut short = Meter::new(KernelBudget {
            work: 10,
            requested_payload_bytes: 0,
            proposals: 1,
        });
        short.proposal().unwrap();
        assert_eq!(short.proposal(), Err(Failure::ProposalLimit));
        assert_eq!(short.counters().proposals, 1);
        assert_eq!(short.counters().work, 1);
    }
}

const STAGES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    Malformed(&'static str),
    CapacityEnvelope(&'static str),
    UnsupportedProofProfile,
    ArithmeticOverflow(Stage),
    WorkLimit(Stage),
    PayloadLimit(Stage),
    ProposalLimit,
    AllocationRefusal(Stage),
    PriceEnvelope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KernelBudget {
    pub work: u64,
    /// Cumulative requested vector payload, never refunded on drop.
    /// Metadata/allocator overhead and external/OS storage are not observed.
    pub requested_payload_bytes: u64,
    pub proposals: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Counters {
    pub work_by_stage: [u64; STAGES],
    pub work: u64,
    pub requested_payload_bytes: u64,
    pub proposals: usize,
}

pub struct Meter {
    limit: KernelBudget,
    spent: Counters,
}

impl Meter {
    pub fn new(limit: KernelBudget) -> Self {
        Self {
            limit,
            spent: Counters {
                work_by_stage: [0; STAGES],
                work: 0,
                requested_payload_bytes: 0,
                proposals: 0,
            },
        }
    }

    pub fn counters(&self) -> Counters {
        self.spent
    }

    pub fn charge(&mut self, stage: Stage, amount: u64) -> Result<(), Failure> {
        let total = self
            .spent
            .work
            .checked_add(amount)
            .ok_or(Failure::ArithmeticOverflow(stage))?;
        let local = self.spent.work_by_stage[stage as usize]
            .checked_add(amount)
            .ok_or(Failure::ArithmeticOverflow(stage))?;
        if total > self.limit.work {
            return Err(Failure::WorkLimit(stage));
        }
        self.spent.work = total;
        self.spent.work_by_stage[stage as usize] = local;
        Ok(())
    }

    pub(crate) fn reserve<T>(&mut self, stage: Stage, len: usize) -> Result<Vec<T>, Failure> {
        let bytes = len
            .checked_mul(std::mem::size_of::<T>())
            .and_then(|v| u64::try_from(v).ok())
            .ok_or(Failure::ArithmeticOverflow(stage))?;
        let total = self
            .spent
            .requested_payload_bytes
            .checked_add(bytes)
            .ok_or(Failure::ArithmeticOverflow(stage))?;
        if total > self.limit.requested_payload_bytes {
            return Err(Failure::PayloadLimit(stage));
        }
        self.charge(stage, 1)?;
        // Count the allocation request even if the allocator refuses it. This is
        // not an assertion of physical allocation, capacity or live-memory peak.
        self.spent.requested_payload_bytes = total;
        let mut output = Vec::new();
        output
            .try_reserve_exact(len)
            .map_err(|_| Failure::AllocationRefusal(stage))?;
        Ok(output)
    }

    pub(crate) fn filled<T: Copy>(
        &mut self,
        stage: Stage,
        len: usize,
        value: T,
    ) -> Result<Vec<T>, Failure> {
        let mut output = self.reserve(stage, len)?;
        self.charge(
            stage,
            u64::try_from(len).map_err(|_| Failure::ArithmeticOverflow(stage))?,
        )?;
        output.resize(len, value);
        Ok(output)
    }

    pub(crate) fn copy<T: Copy>(&mut self, stage: Stage, values: &[T]) -> Result<Vec<T>, Failure> {
        let mut output = self.reserve(stage, values.len())?;
        self.charge(
            stage,
            u64::try_from(values.len()).map_err(|_| Failure::ArithmeticOverflow(stage))?,
        )?;
        output.extend_from_slice(values);
        Ok(output)
    }

    pub(crate) fn proposal(&mut self) -> Result<(), Failure> {
        let next = self
            .spent
            .proposals
            .checked_add(1)
            .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?;
        if next > self.limit.proposals {
            return Err(Failure::ProposalLimit);
        }
        self.charge(Stage::Proposal, 1)?;
        self.spent.proposals = next;
        Ok(())
    }
}
