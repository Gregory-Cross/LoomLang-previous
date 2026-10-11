//! Preregistered strong-static census. No optional acquisition or pilot batch.
use crate::{
    cases::CaseId,
    driver::{self, AttemptId, AttemptReport, BatchFailure, RunFailure},
    launch::ApprovedLaunch,
    observation::Host,
};
use cw4a_reference::{Arm, Counters, KernelBudget, Meter, Stage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StaticCandidate {
    Seed,
    MultiStartNoTwoOpt,
    SingleStart(usize),
    MultiStartTwoOpt,
    BaselinePrices,
    AllPrices,
    ConventionalOneBaseline,
    ConventionalOneAll,
    ConventionalSevenZero,
}
impl StaticCandidate {
    pub(crate) fn single_start(self) -> Option<usize> {
        if let Self::SingleStart(n) = self {
            Some(n)
        } else {
            None
        }
    }
    pub(crate) fn uses_conventional(self) -> bool {
        matches!(
            self,
            Self::ConventionalOneBaseline | Self::ConventionalOneAll | Self::ConventionalSevenZero
        )
    }
    pub(crate) fn uses_prices(self) -> bool {
        matches!(
            self,
            Self::BaselinePrices
                | Self::AllPrices
                | Self::ConventionalOneBaseline
                | Self::ConventionalOneAll
        )
    }
    pub(crate) fn uses_continuation(self) -> bool {
        matches!(self, Self::AllPrices | Self::ConventionalOneAll)
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Seed => "seed-only",
            Self::MultiStartNoTwoOpt => "all-starts-nearest-neighbor",
            Self::SingleStart(_) => "single-start-nearest-neighbor-two-opt",
            Self::MultiStartTwoOpt => "all-starts-nearest-neighbor-two-opt",
            Self::BaselinePrices => "unstrengthened-baseline-prices",
            Self::AllPrices => "unstrengthened-baseline-and-continuation-prices",
            Self::ConventionalOneBaseline => "conventional-1-baseline-prices",
            Self::ConventionalOneAll => "conventional-1-all-prices",
            Self::ConventionalSevenZero => "conventional-7-zero-potentials",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegisteredCandidate {
    pub case: CaseId,
    pub candidate: StaticCandidate,
}
const POLICIES: [StaticCandidate; 16] = [
    StaticCandidate::Seed,
    StaticCandidate::MultiStartNoTwoOpt,
    StaticCandidate::SingleStart(0),
    StaticCandidate::SingleStart(1),
    StaticCandidate::SingleStart(2),
    StaticCandidate::SingleStart(3),
    StaticCandidate::SingleStart(4),
    StaticCandidate::SingleStart(5),
    StaticCandidate::SingleStart(6),
    StaticCandidate::SingleStart(7),
    StaticCandidate::MultiStartTwoOpt,
    StaticCandidate::BaselinePrices,
    StaticCandidate::AllPrices,
    StaticCandidate::ConventionalOneBaseline,
    StaticCandidate::ConventionalOneAll,
    StaticCandidate::ConventionalSevenZero,
];
const fn register() -> [RegisteredCandidate; 33] {
    let mut out = [RegisteredCandidate {
        case: CaseId::Zero3,
        candidate: StaticCandidate::Seed,
    }; 33];
    let mut i = 0;
    while i < 16 {
        out[1 + i] = RegisteredCandidate {
            case: CaseId::Line8,
            candidate: POLICIES[i],
        };
        out[17 + i] = RegisteredCandidate {
            case: CaseId::Cycles8,
            candidate: POLICIES[i],
        };
        i += 1;
    }
    out
}
pub const REGISTER: [RegisteredCandidate; 33] = register();
pub const REGISTER_ID: &str = "PD5-STATIC-33-v1";

#[derive(Debug)]
pub struct QualificationReport {
    pub profile_hash: [u8; 32],
    pub custody_hash: [u8; 32],
    pub source_binding: Counters,
    pub attempts: Vec<AttemptReport>,
    pub storage: Counters,
    pub retained_log_allowance: usize,
    pub registration_complete: bool,
    pub result: &'static str,
    pub all_in_cost: &'static str,
}

/// The capability has private fields and is minted only by the observed-build
/// exact-profile gate. No mutable profile or caller-supplied launch Boolean.
pub fn run<H: Host>(
    launch: &ApprovedLaunch,
    host: &mut H,
) -> Result<QualificationReport, BatchFailure> {
    let profile = launch.profile();
    profile.validate()?;
    let source_binding = crate::bindings::verify(profile).map_err(|f| BatchFailure {
        cause: f.cause,
        source_binding: Some(f.prefix),
        storage: None,
    })?;
    let budget = KernelBudget {
        work: profile
            .field("batch_driver_work_cap")?
            .parse()
            .map_err(|_| crate::profile::ProfileFailure::Population)?,
        requested_payload_bytes: profile
            .field("batch_payload_cap_bytes")?
            .parse()
            .map_err(|_| crate::profile::ProfileFailure::Population)?,
        proposals: 0,
    };
    let mut storage = Meter::new(budget);
    let result = (|| {
        let allowance = profile
            .max_events
            .checked_mul(profile.max_record_bytes)
            .and_then(|n| n.checked_mul(REGISTER.len()))
            .and_then(|n| {
                n.checked_add(
                    REGISTER
                        .len()
                        .checked_mul(std::mem::size_of::<AttemptReport>())?,
                )
            })
            .ok_or(RunFailure::Arithmetic)?;
        if u64::try_from(allowance).map_err(|_| RunFailure::Arithmetic)?
            > budget.requested_payload_bytes
        {
            return Err(RunFailure::OuterCap("qualification retained logs"));
        }
        storage.charge(Stage::Observation, REGISTER.len() as u64)?;
        let mut attempts = storage.reserve(Stage::Observation, REGISTER.len())?;
        storage.charge(Stage::Observation, 1)?;
        let start = driver::sample(profile, host)?;
        let mut halted = None;
        // No candidate can disappear because it loses or refuses. Each run owns
        // a fresh original, controller, meters, tour, proof and price workspace.
        for (index, registered) in REGISTER.iter().enumerate() {
            let id = AttemptId {
                sequence: index as u64 + 1,
                case: registered.case,
                group: 1,
                position: index + 1,
                arm: Arm::StaticSkip,
            };
            if halted.is_none() {
                let observation = storage
                    .charge(Stage::Observation, 1)
                    .map_err(RunFailure::from)
                    .and_then(|_| driver::sample(profile, host));
                match observation {
                    Ok(s)
                        if s.monotonic_ns >= start.monotonic_ns
                            && s.monotonic_ns - start.monotonic_ns <= profile.batch_ns => {}
                    Ok(_) => halted = Some(RunFailure::OuterCap("qualification batch deadline")),
                    Err(e) => halted = Some(e),
                }
            }
            attempts.push(match &halted {
                Some(e) => driver::not_run(id, e.clone()),
                None => driver::run_static_candidate(launch, id, registered.candidate, host),
            });
        }
        Ok(QualificationReport {
            profile_hash: launch.profile_hash(),
            custody_hash: launch.custody_hash(),
            source_binding,
            attempts,
            storage: storage.counters(),
            retained_log_allowance: allowance,
            registration_complete: true,
            result: "RECORDED_ONLY: all candidates/losers/refusals retained; independent PD-6 review still required",
            all_in_cost: "INCOMPLETE: cold setup, qualification, external review and export charged separately; physical costs NOT_OBSERVED",
        })
    })();
    result.map_err(|cause| BatchFailure {
        cause,
        source_binding: Some(source_binding),
        storage: Some(storage.counters()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_static_receipt_keeps_every_registered_candidate_and_cost() {
        let launch = crate::launch::approved_test_fixture();
        let mut host = crate::observation::StdHost::new();
        let report = run(&launch, &mut host).unwrap();
        assert!(report.registration_complete);
        assert_eq!(report.attempts.len(), 33);
        assert_eq!(
            launch.profile().field("conventional_multipliers").unwrap(),
            "1"
        );
        for (index, (registered, attempt)) in REGISTER.iter().zip(&report.attempts).enumerate() {
            assert_eq!(attempt.id.sequence, index as u64 + 1);
            assert_eq!(attempt.id.case, registered.case);
            assert_eq!(attempt.id.arm, Arm::StaticSkip);
            assert!(attempt.driver.is_some());
            assert!(
                attempt
                    .events
                    .iter()
                    .all(|e| !e.kind.starts_with("optional-"))
            );
            assert!(
                attempt.first_failure.is_none(),
                "{registered:?}: {:?}",
                attempt.first_failure
            );
        }
        let seven = &report.attempts[32];
        assert_eq!(
            REGISTER[32].candidate,
            StaticCandidate::ConventionalSevenZero
        );
        assert_eq!(seven.status, driver::Status::TerminalAtOpportunity);
        let s = seven.last_snapshot.unwrap();
        assert_eq!(s.lower.unwrap().numerator, 22);
        assert_eq!(s.lower.unwrap().denominator, 1);
        assert!(s.lower.unwrap().equivalent(s.upper.unwrap()).unwrap());
        let mut export = Vec::new();
        let receipt = crate::trace::write_document(
            launch.profile(),
            crate::trace::Document::Qualification(&report),
            &mut export,
            crate::trace::TraceBudget {
                max_bytes: 268_435_456,
                work: 1_073_741_824,
            },
        )
        .unwrap();
        assert_eq!(receipt.bytes_written as usize, export.len());
        assert_eq!(&export[export.len() - 2..], crate::trace::FOOTER);
    }
    #[test]
    fn register_includes_all_starts_and_stronger_conventional_before_any_run() {
        assert_eq!(REGISTER.len(), 33);
        for case in [CaseId::Line8, CaseId::Cycles8] {
            assert_eq!(REGISTER.iter().filter(|r| r.case == case).count(), 16);
            for start in 0..8 {
                assert_eq!(
                    REGISTER
                        .iter()
                        .filter(|r| r.case == case
                            && r.candidate == StaticCandidate::SingleStart(start))
                        .count(),
                    1
                );
            }
            assert_eq!(
                REGISTER
                    .iter()
                    .filter(
                        |r| r.case == case && r.candidate == StaticCandidate::ConventionalSevenZero
                    )
                    .count(),
                1
            );
        }
    }
    #[test]
    fn first_refusal_keeps_the_failed_prefix_and_all_remaining_slots() {
        struct FailedClock(usize);
        impl Host for FailedClock {
            fn clock_profile(&self) -> &str {
                "std-instant-v1"
            }
            fn collector_profile(&self) -> &str {
                "NOT_OBSERVED"
            }
            fn sample(&mut self) -> Result<crate::observation::HostSample, &'static str> {
                self.0 += 1;
                if self.0 >= 4 {
                    return Err("test qualification collector refusal");
                }
                Ok(crate::observation::HostSample {
                    monotonic_ns: 0,
                    uncertainty_ns: None,
                    cpu_ns: None,
                    process_tree_memory_bytes: None,
                    transport_bytes: None,
                })
            }
        }
        let launch = crate::launch::approved_test_fixture();
        let report = run(&launch, &mut FailedClock(0)).unwrap();
        assert_eq!(report.attempts.len(), 33);
        assert!(report.registration_complete);
        assert_eq!(report.attempts[0].status, driver::Status::Stopped);
        assert_eq!(
            report.attempts[0].first_failure,
            Some(RunFailure::Host("test qualification collector refusal"))
        );
        assert!(report.attempts[0].driver.unwrap().requested_payload_bytes > 0);
        for attempt in &report.attempts[1..] {
            assert_eq!(attempt.status, driver::Status::NotRun);
            assert_eq!(
                attempt.first_failure,
                Some(RunFailure::Host("test qualification collector refusal"))
            );
            assert!(attempt.events.is_empty());
        }
    }
    #[test]
    fn dropping_or_relabeling_a_loser_invalidates_complete_export() {
        let launch = crate::launch::approved_test_fixture();
        let mut host = crate::observation::StdHost::new();
        let mut report = run(&launch, &mut host).unwrap();
        let last = report.attempts.pop().unwrap();
        let budget = crate::trace::TraceBudget {
            max_bytes: 268_435_456,
            work: 1_073_741_824,
        };
        let mut sink = Vec::new();
        let failure = crate::trace::write_document(
            launch.profile(),
            crate::trace::Document::Qualification(&report),
            &mut sink,
            budget,
        )
        .unwrap_err();
        assert_eq!(failure.cause, crate::trace::TraceCause::InconsistentPass);
        assert!(sink.is_empty());
        report.attempts.push(last);
        report.attempts[1].id.case = CaseId::Cycles8;
        assert_eq!(
            crate::trace::write_document(
                launch.profile(),
                crate::trace::Document::Qualification(&report),
                &mut sink,
                budget
            )
            .unwrap_err()
            .cause,
            crate::trace::TraceCause::InconsistentPass
        );
        assert!(sink.is_empty());
    }
}
