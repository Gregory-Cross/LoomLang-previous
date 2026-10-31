//! K50-R01: a known invalid captured supervisor binding is quarantined even
//! when the Admission entry is rejected locally. Invented costs and private
//! clocks only; no study data. Each row pairs a valid binding with the same
//! binding whose `source_subject_sha256` alone is zero.
use super::*;

/// The shared probe, with a controlled refusal at one phase's checkpoint.
struct Controlled {
    probe: Probe,
    at: Option<Phase>,
}
impl Supervisor for Controlled {
    fn binding(&self) -> SupervisorBinding {
        self.probe.binding()
    }
    fn elapsed(&mut self) -> Duration {
        self.probe.elapsed()
    }
    fn checkpoint(&mut self) -> WorkerState {
        if self.at.is_some() && self.at == self.probe.phase.get() {
            WorkerState::ControlledLimit
        } else {
            self.probe.checkpoint()
        }
    }
    fn settle_operations(&mut self) -> Result<u64, WorkerState> {
        self.probe.settle_operations()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cutoff {
    None,
    Deadline,
    ControlledLimit,
}

fn admission(track: Track, cutoff: Cutoff, valid: bool) -> (Report, usize) {
    let rows = costs(6);
    let mapping = (0..6).collect::<Vec<_>>();
    let (mut clock, mut probe) = fixtures(track);
    if !valid {
        probe.binding.source_subject_sha256 = [0; 32];
    }
    if cutoff == Cutoff::Deadline {
        clock.expire = Some((Phase::Admission, 2, allowance(track)));
    }
    let mut supervisor = Controlled {
        probe,
        at: (cutoff == Cutoff::ControlledLimit).then_some(Phase::Admission),
    };
    let report = run(
        request(&rows, &mapping, prediction::Method::Nn, track),
        &mut supervisor,
        &mut clock,
        &mut Production,
    );
    (report, supervisor.probe.settlements)
}

#[test]
fn k50_r01_invalid_binding_overrides_a_local_admission_refusal() {
    for track in [Track::Wall, Track::Work] {
        for cutoff in [Cutoff::None, Cutoff::Deadline, Cutoff::ControlledLimit] {
            for valid in [true, false] {
                let (report, settlements) = admission(track, cutoff, valid);
                check(&report, track);
                println!(
                    "SOURCE K50-R01 track={track:?} cutoff={cutoff:?} valid={valid} outcome={:?} first={:?} integrity={:?}",
                    report.outcome, report.first_status, report.integrity_override
                );
                let binding = Incident {
                    phase: Phase::Admission,
                    cause: Cause::SupervisorBinding,
                };
                let first = match cutoff {
                    Cutoff::None => binding.clone(),
                    Cutoff::Deadline => Incident {
                        phase: Phase::Admission,
                        cause: Cause::Deadline,
                    },
                    Cutoff::ControlledLimit => Incident {
                        phase: Phase::Admission,
                        cause: Cause::ControlledLimit,
                    },
                };
                if valid && cutoff == Cutoff::None {
                    // The unrefused valid row is the ordinary positive path.
                    assert_eq!(report.outcome, Outcome::ValidatedIncumbent);
                    assert!(report.integrity_override.is_none());
                    continue;
                }
                assert_eq!(report.first_status, Some(first), "the local first incident");
                if valid {
                    assert_eq!(report.outcome, Outcome::Unavailable);
                    assert!(report.integrity_override.is_none());
                } else {
                    assert_eq!(report.outcome, Outcome::GlobalStop);
                    assert_eq!(report.integrity_override, Some(binding));
                }
                // Nothing escapes a refused Admission, and cleanup runs once.
                assert!(report.solution.is_none());
                assert!(report.last_valid_incumbent.is_none());
                assert!(report.feature_report.is_none());
                assert!(!report.frozen_inference_applied);
                assert!(!report.guidance_applied);
                assert_eq!(report.work.used, 0);
                assert!(report.operations_settled);
                assert_eq!(settlements, 1);
            }
        }
    }
}
