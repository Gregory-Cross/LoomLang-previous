//! Bounded research evidence export, not an operational/trusted wire grammar.
//! No result, mathematical verdict, authority, cost completeness or score is minted.
use crate::{
    driver::{AttemptId, AttemptReport, BatchFailure, BatchReport, Event, RunFailure, Status},
    evidence::RequestEvidence,
    observation::HostSample,
    profile::{Profile, ProfileFailure},
};
use cw4a_reference::reference_control::{
    CheckObservation, ControlFailure, ReferenceContext, Snapshot,
};
use cw4a_reference::{Arm, Counters, Failure, KernelBudget, Meter, Stage};
use loom_external_tsp_checker::model::{
    self as q, AtomCertificate, Claim, Rational, TourCertificate,
};
use std::io::{self, Write};

pub const MAGIC: &[u8] = b"CW5TRACE\x01";
pub const FOOTER: &[u8] = b"\xa5\x5a";
#[derive(Clone, Copy, Debug)]
pub struct TraceBudget {
    pub max_bytes: u64,
    pub work: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TraceCause {
    ByteLimit {
        prefix: u64,
        requested: u64,
        limit: u64,
    },
    MeterDebit {
        prefix: u64,
        requested: u64,
        limit: u64,
        cause: Failure,
    },
    Arithmetic,
    Io(io::ErrorKind),
    InconsistentPass,
}
#[derive(Clone, Debug)]
pub struct TraceFailure {
    pub cause: TraceCause,
    pub ledger: Counters,
    pub bytes_written: u64,
    pub expected_bytes: Option<u64>,
}
#[derive(Clone, Debug)]
pub struct TraceReceipt {
    pub bytes_written: u64,
    pub measurement_work: u64,
    pub ledger: Counters,
    pub external_costs: &'static str,
}
pub enum Document<'a> {
    Batch(&'a BatchReport),
    Failure(&'a BatchFailure),
    Attempt(&'a AttemptReport),
    Qualification(&'a crate::qualification::QualificationReport),
}
trait Sink {
    fn put(&mut self, b: &[u8]) -> Result<(), TraceCause>;
    fn written(&self) -> u64;
}
struct Count;
impl Sink for Count {
    fn put(&mut self, _: &[u8]) -> Result<(), TraceCause> {
        Ok(())
    }
    fn written(&self) -> u64 {
        0
    }
}
struct Output<'a, W: Write> {
    writer: &'a mut W,
    written: u64,
}
impl<W: Write> Sink for Output<'_, W> {
    fn put(&mut self, mut b: &[u8]) -> Result<(), TraceCause> {
        while !b.is_empty() {
            match self.writer.write(b) {
                Ok(0) => return Err(TraceCause::Io(io::ErrorKind::WriteZero)),
                Ok(n) if n > b.len() => return Err(TraceCause::Io(io::ErrorKind::InvalidData)),
                Ok(n) => {
                    self.written = self
                        .written
                        .checked_add(n as u64)
                        .ok_or(TraceCause::Arithmetic)?;
                    b = &b[n..];
                }

                Err(e) => return Err(TraceCause::Io(e.kind())),
            }
        }
        Ok(())
    }
    fn written(&self) -> u64 {
        self.written
    }
}
struct Encoder<'m, S: Sink> {
    sink: S,
    meter: &'m mut Meter,
    max: u64,
    bytes: u64,
    prepaid: bool,
    work_limit: u64,
}
type T = Result<(), TraceCause>;
impl<S: Sink> Encoder<'_, S> {
    fn raw(&mut self, b: &[u8]) -> T {
        let n = u64::try_from(b.len()).map_err(|_| TraceCause::Arithmetic)?;
        let next = self.bytes.checked_add(n).ok_or(TraceCause::Arithmetic)?;
        if next > self.max {
            return Err(TraceCause::ByteLimit {
                prefix: self.bytes,
                requested: n,
                limit: self.max,
            });
        }
        if !self.prepaid {
            self.meter
                .charge(
                    Stage::Observation,
                    n.checked_add(1).ok_or(TraceCause::Arithmetic)?,
                )
                .map_err(|cause| TraceCause::MeterDebit {
                    prefix: self.meter.counters().work,
                    requested: n + 1,
                    limit: self.work_limit,
                    cause,
                })?;
        }
        self.sink.put(b)?;
        self.bytes = next;
        Ok(())
    }
    fn u8(&mut self, v: u8) -> T {
        self.raw(&[v])
    }
    fn u64(&mut self, v: u64) -> T {
        self.raw(&v.to_le_bytes())
    }
    fn size(&mut self, v: usize) -> T {
        self.u64(u64::try_from(v).map_err(|_| TraceCause::Arithmetic)?)
    }
    fn i128(&mut self, v: i128) -> T {
        self.raw(&v.to_le_bytes())
    }
    fn text(&mut self, v: &str) -> T {
        self.size(v.len())?;
        self.raw(v.as_bytes())
    }
    fn boolean(&mut self, v: bool) -> T {
        self.u8(u8::from(v))
    }
    fn option<V, F: FnOnce(&mut Self, &V) -> T>(&mut self, v: Option<&V>, f: F) -> T {
        match v {
            Some(v) => {
                self.u8(1)?;
                f(self, v)
            }
            None => self.u8(0),
        }
    }
    fn rational(&mut self, v: &Rational) -> T {
        self.i128(v.numerator)?;
        self.i128(v.denominator)
    }
    fn snapshot(&mut self, v: &Snapshot) -> T {
        self.option(v.upper.as_ref(), Self::rational)?;
        self.option(v.lower.as_ref(), Self::rational)?;
        self.u64(v.published_request)
    }
    fn counters(&mut self, v: &Counters) -> T {
        for x in v.work_by_stage {
            self.u64(x)?;
        }
        self.u64(v.work)?;
        self.u64(v.requested_payload_bytes)?;
        self.size(v.proposals)
    }
    fn checker(&mut self, v: &CheckObservation) -> T {
        self.u64(v.cumulative_used)?;
        self.size(v.live_scratch_cells)?;
        self.size(v.peak_scratch_cells)?;
        self.text(v.last_stage)
    }
    fn host(&mut self, v: &HostSample) -> T {
        self.u64(v.monotonic_ns)?;
        for x in [
            &v.uncertainty_ns,
            &v.cpu_ns,
            &v.process_tree_memory_bytes,
            &v.transport_bytes,
        ] {
            self.option(x.as_ref(), |e, v| e.u64(*v))?;
        }
        Ok(())
    }
    fn id(&mut self, v: &AttemptId) -> T {
        self.u64(v.sequence)?;
        self.u8(match v.case {
            crate::cases::CaseId::Line8 => 0,
            crate::cases::CaseId::Cycles8 => 1,
            crate::cases::CaseId::Zero3 => 2,
        })?;
        self.size(v.group)?;
        self.size(v.position)?;
        self.u8(match v.arm {
            Arm::StaticSkip => 0,
            Arm::AcquireUse => 1,
            Arm::AcquireMask => 2,
        })
    }
    fn context(&mut self, v: &ReferenceContext) -> T {
        for x in [
            v.experiment,
            v.epoch,
            v.task,
            v.occurrence,
            v.attempt,
            v.program,
            v.policy,
            v.state_schema,
            v.recipient,
            v.generation,
            v.transition,
            v.consumer_map,
        ] {
            self.u64(x)?;
        }
        Ok(())
    }
    fn indices(&mut self, v: &[usize]) -> T {
        self.size(v.len())?;
        for &x in v {
            self.size(x)?;
        }
        Ok(())
    }
    fn integers(&mut self, v: &[i128]) -> T {
        self.size(v.len())?;
        for &x in v {
            self.i128(x)?;
        }
        Ok(())
    }
    fn tour(&mut self, v: &TourCertificate) -> T {
        self.indices(&v.closed_order)?;
        self.rational(&v.claimed)
    }
    fn atom(&mut self, v: &AtomCertificate) -> T {
        self.size(v.cuts.len())?;
        for c in &v.cuts {
            self.indices(&c.members)?;
            self.i128(c.coefficient)?;
        }
        self.size(v.atom_members.len())?;
        for a in &v.atom_members {
            self.indices(a)?;
        }
        self.indices(&v.city_to_atom)?;
        self.integers(&v.auxiliary_upper)?;
        self.i128(v.threshold)?;
        self.u8(match v.family {
            q::ProofFamily::Enumeration => 0,
            q::ProofFamily::Unimplemented => 1,
        })
    }
    fn claim(&mut self, v: &Claim) -> T {
        match v {
            Claim::Tour(t) => {
                self.u8(0)?;
                self.tour(t)
            }
            Claim::Atom(a) => {
                self.u8(1)?;
                self.atom(a)
            }
            Claim::OneTree(t) => {
                self.u8(2)?;
                self.size(t.root)?;
                self.i128(t.scale)?;
                self.integers(&t.potentials)?;
                self.size(t.contributions.len())?;
                for c in &t.contributions {
                    self.atom(&c.inequality)?;
                    self.i128(c.multiplier)?;
                }
                self.size(t.nonroot_edges.len())?;
                for &(a, b) in &t.nonroot_edges {
                    self.size(a)?;
                    self.size(b)?;
                }
                self.size(t.root_neighbors[0])?;
                self.size(t.root_neighbors[1])?;
                self.rational(&t.claimed)?;
                self.option(t.upper_tour.as_ref(), Self::tour)
            }
        }
    }
    fn evidence(&mut self, v: &RequestEvidence) -> T {
        self.u64(v.request)?;
        self.context(&v.context)?;
        self.option(v.previous.as_ref(), Self::snapshot)?;
        self.size(v.cities.len())?;
        for &x in &v.cities {
            self.u64(x)?;
        }
        self.integers(&v.original)?;
        self.claim(&v.claim)
    }
    fn kernel_failure(&mut self, v: &Failure) -> T {
        match v {
            Failure::Malformed(s) => {
                self.u8(0)?;
                self.text(s)
            }
            Failure::CapacityEnvelope(s) => {
                self.u8(1)?;
                self.text(s)
            }
            Failure::UnsupportedProofProfile => self.u8(2),
            Failure::ArithmeticOverflow(s) => {
                self.u8(3)?;
                self.stage(*s)
            }
            Failure::WorkLimit(s) => {
                self.u8(4)?;
                self.stage(*s)
            }
            Failure::PayloadLimit(s) => {
                self.u8(5)?;
                self.stage(*s)
            }
            Failure::ProposalLimit => self.u8(6),
            Failure::AllocationRefusal(s) => {
                self.u8(7)?;
                self.stage(*s)
            }
            Failure::PriceEnvelope => self.u8(8),
        }
    }
    fn stage(&mut self, s: Stage) -> T {
        self.u8(match s {
            Stage::Admission => 0,
            Stage::Seed => 1,
            Stage::Tour => 2,
            Stage::Acquisition => 3,
            Stage::Mapping => 4,
            Stage::Weights => 5,
            Stage::Tree => 6,
            Stage::Prices => 7,
            Stage::Proposal => 8,
            Stage::Observation => 9,
        })
    }
    fn profile_failure(&mut self, v: &ProfileFailure) -> T {
        match v {
            ProfileFailure::Missing(s) => {
                self.u8(0)?;
                self.text(s)
            }
            ProfileFailure::Malformed(s) => {
                self.u8(1)?;
                self.text(s)
            }
            ProfileFailure::Unbound(s) => {
                self.u8(2)?;
                self.text(s)
            }
            ProfileFailure::Population => self.u8(3),
            ProfileFailure::UnknownField => self.u8(4),
            ProfileFailure::Binding => self.u8(5),
            ProfileFailure::Argv => self.u8(6),
        }
    }
    fn checker_failure(&mut self, v: &q::Failure) -> T {
        match v.disposition {
            q::Disposition::Rejected(x) => {
                self.u8(0)?;
                self.u8(match x {
                    q::Rejected::Malformed => 0,
                    q::Rejected::SubjectMismatch => 1,
                    q::Rejected::TourInvalid => 2,
                    q::Rejected::ClaimValueMismatch => 3,
                    q::Rejected::LiftPremise => 4,
                    q::Rejected::AtomThresholdFalse => 5,
                    q::Rejected::NonminimalTree => 6,
                    q::Rejected::NonminimalRootPair => 7,
                    q::Rejected::ScopeMismatch => 8,
                    q::Rejected::StaleResponse => 9,
                    q::Rejected::InconsistentUpperLower => 10,
                })?;
            }
            q::Disposition::Inconclusive(x) => {
                self.u8(1)?;
                self.u8(match x {
                    q::Inconclusive::ArithmeticOverflow => 0,
                    q::Inconclusive::WorkExhausted => 1,
                    q::Inconclusive::WorkspaceExhausted => 2,
                    q::Inconclusive::Interrupted => 3,
                    q::Inconclusive::UnsupportedProfile => 4,
                    q::Inconclusive::HeldEncoding => 5,
                    q::Inconclusive::HeldTrustChannel => 6,
                    q::Inconclusive::HeldToolProfile => 7,
                    q::Inconclusive::HeldResourceAccount => 8,
                    q::Inconclusive::HeldReceiver => 9,
                    q::Inconclusive::HeldCache => 10,
                    q::Inconclusive::HeldDiscovery => 11,
                    q::Inconclusive::HeldExposureLedger => 12,
                })?;
            }
        }
        match &v.witness {
            q::Witness::None => self.u8(0),
            q::Witness::Exchange {
                entering,
                removed,
                edge_weight,
                path_maximum,
            } => {
                self.u8(1)?;
                self.size(entering.0)?;
                self.size(entering.1)?;
                self.size(removed.0)?;
                self.size(removed.1)?;
                self.i128(*edge_weight)?;
                self.i128(*path_maximum)
            }
            q::Witness::RootPair { submitted, better } => {
                self.u8(2)?;
                for &x in submitted.iter().chain(better) {
                    self.size(x)?;
                }
                Ok(())
            }
            q::Witness::AtomCycle {
                order,
                length,
                cost,
                threshold,
            } => {
                self.u8(3)?;
                for &x in order {
                    self.size(x)?;
                }
                self.size(*length)?;
                self.i128(*cost)?;
                self.i128(*threshold)
            }
        }
    }
    fn control_failure(&mut self, v: &ControlFailure) -> T {
        match v {
            ControlFailure::Adapter(v) => {
                self.u8(0)?;
                self.kernel_failure(v)
            }
            ControlFailure::Checker(v) => {
                self.u8(1)?;
                self.checker_failure(v)
            }
            ControlFailure::Busy => self.u8(2),
            ControlFailure::WrongRequest => self.u8(3),
            ControlFailure::StaleRequest => self.u8(4),
            ControlFailure::UnexpectedResult => self.u8(5),
            ControlFailure::InconsistentUpperLower => self.u8(6),
            ControlFailure::Quarantined => self.u8(7),
        }
    }
    fn failure(&mut self, v: &RunFailure) -> T {
        match v {
            RunFailure::Profile(v) => {
                self.u8(0)?;
                self.profile_failure(v)
            }
            RunFailure::Kernel(v) => {
                self.u8(1)?;
                self.kernel_failure(v)
            }
            RunFailure::Control(v) => {
                self.u8(2)?;
                self.control_failure(v)
            }
            RunFailure::Host(s) => {
                self.u8(3)?;
                self.text(s)
            }
            RunFailure::Clock => self.u8(4),
            RunFailure::MissingCollector => self.u8(5),
            RunFailure::LaunchHeld => self.u8(6),
            RunFailure::OuterCap(s) => {
                self.u8(7)?;
                self.text(s)
            }
            RunFailure::CheckTimeout => self.u8(8),
            RunFailure::AfterHorizon => self.u8(9),
            RunFailure::EventLimit => self.u8(10),
            RunFailure::Arithmetic => self.u8(11),
            RunFailure::Conversion => self.u8(12),
            RunFailure::Binding => self.u8(13),
        }
    }
    fn event(&mut self, v: &Event) -> T {
        self.text(v.kind)?;
        self.id(&v.attempt)?;
        self.option(v.request.as_ref(), |e, v| e.u64(*v))?;
        self.option(v.host.as_ref(), Self::host)?;
        self.counters(&v.kernel)?;
        self.counters(&v.driver)?;
        self.option(v.adapter.as_ref(), Self::counters)?;
        self.option(v.checker.as_ref(), Self::checker)?;
        self.option(v.snapshot.as_ref(), Self::snapshot)?;
        self.option(v.evidence.as_ref(), Self::evidence)?;
        self.option(v.cause.as_ref(), Self::failure)
    }
    fn attempt(&mut self, v: &AttemptReport) -> T {
        self.id(&v.id)?;
        self.u8(match v.status {
            Status::CompleteDevelopment => 0,
            Status::TerminalAtOpportunity => 1,
            Status::ZeroControl => 2,
            Status::Stopped => 3,
            Status::NotRun => 4,
        })?;
        self.size(v.events.len())?;
        for x in &v.events {
            self.event(x)?;
        }
        self.option(v.first_failure.as_ref(), Self::failure)?;
        for x in [&v.kernel, &v.driver, &v.cleanup, &v.adapter] {
            self.option(x.as_ref(), Self::counters)?;
        }
        self.option(v.checker.as_ref(), Self::checker)?;
        self.option(v.last_snapshot.as_ref(), Self::snapshot)?;
        self.boolean(v.last_snapshot_usable)?;
        self.option(v.in_horizon_snapshot.as_ref(), Self::snapshot)?;
        self.boolean(v.logical_controller_dropped)?;
        self.text(v.physical_release)?;
        self.text(v.denied_operand)?;
        self.option(v.cleanup_failure.as_ref(), Self::failure)?;
        for error in &v.cleanup_observation_failures {
            self.option(error.as_ref(), Self::failure)?;
        }
        self.text(v.deadline_enforcement)
    }
    fn batch(&mut self, v: &BatchReport) -> T {
        self.counters(&v.source_binding)?;
        self.size(v.attempts.len())?;
        for x in &v.attempts {
            self.attempt(x)?;
        }
        self.boolean(v.registration_complete)?;
        self.counters(&v.storage)?;
        self.size(v.retained_log_allowance)?;
        for x in [
            v.performance,
            v.all_in_cost,
            v.physical_tree,
            v.compile_readiness,
        ] {
            self.text(x)?;
        }
        for x in v.horizons {
            self.text(x)?;
        }
        Ok(())
    }
    fn qualification(&mut self, v: &crate::qualification::QualificationReport) -> T {
        self.qualification_guard(1)?;
        if !v.registration_complete || v.attempts.len() != crate::qualification::REGISTER.len() {
            return Err(TraceCause::InconsistentPass);
        }
        for (index, (registered, attempt)) in crate::qualification::REGISTER
            .iter()
            .zip(&v.attempts)
            .enumerate()
        {
            self.qualification_guard(1)?;
            if attempt.id.sequence != index as u64 + 1
                || attempt.id.case != registered.case
                || attempt.id.group != 1
                || attempt.id.position != index + 1
                || attempt.id.arm != Arm::StaticSkip
            {
                return Err(TraceCause::InconsistentPass);
            }
        }
        self.text(crate::qualification::REGISTER_ID)?;
        self.raw(&v.profile_hash)?;
        self.raw(&v.custody_hash)?;
        self.counters(&v.source_binding)?;
        // The complete register is encoded before any attempt, including losers
        // and refused/not-run slots. No selection of only successful candidates.
        self.size(crate::qualification::REGISTER.len())?;
        for registered in crate::qualification::REGISTER {
            self.u8(match registered.case {
                crate::cases::CaseId::Line8 => 0,
                crate::cases::CaseId::Cycles8 => 1,
                crate::cases::CaseId::Zero3 => 2,
            })?;
            self.text(registered.candidate.label())?;
            self.option(registered.candidate.single_start().as_ref(), |e, v| {
                e.size(*v)
            })?;
        }
        self.size(v.attempts.len())?;
        for attempt in &v.attempts {
            self.attempt(attempt)?;
        }
        self.counters(&v.storage)?;
        self.size(v.retained_log_allowance)?;
        self.boolean(v.registration_complete)?;
        self.text(v.result)?;
        self.text(v.all_in_cost)
    }
    fn qualification_guard(&mut self, amount: u64) -> T {
        // Price the complete register/slot join on both encoding passes. The
        // second pass reuses the existing measured-work precharge.
        if !self.prepaid {
            self.meter
                .charge(Stage::Observation, amount)
                .map_err(|cause| TraceCause::MeterDebit {
                    prefix: self.meter.counters().work,
                    requested: amount,
                    limit: self.work_limit,
                    cause,
                })?;
        }
        Ok(())
    }
    fn document(&mut self, v: &Document<'_>, profile: &Profile) -> T {
        self.raw(MAGIC)?;
        // BTreeMap order is fixed; preserve all selected inputs verbatim.
        self.size(profile.selected.len())?;
        for (k, v) in &profile.selected {
            self.text(k)?;
            self.text(v)?;
        }
        match v {
            Document::Batch(v) => {
                self.u8(0)?;
                self.batch(v)?;
            }
            Document::Failure(v) => {
                self.u8(1)?;
                self.failure(&v.cause)?;
                self.option(v.source_binding.as_ref(), Self::counters)?;
                self.option(v.storage.as_ref(), Self::counters)?;
            }
            Document::Attempt(v) => {
                self.u8(2)?;
                self.attempt(v)?;
            }
            Document::Qualification(v) => {
                self.u8(3)?;
                self.qualification(v)?;
            }
        }
        self.raw(FOOTER)
    }
}
/// Two passes over immutable evidence. Measurement is paid even if export refuses.
/// Reserve all write work before touching the sink. Prefixes on I/O failure are
/// retained; reports are borrowed and never consumed or replaced. No buffer allocation.
/// One visit plus one unit per emitted byte, on each pass. This is a separate proxy.
pub fn write_document<W: Write>(
    profile: &Profile,
    document: Document<'_>,
    writer: &mut W,
    budget: TraceBudget,
) -> Result<TraceReceipt, TraceFailure> {
    let mut meter = Meter::new(KernelBudget {
        work: budget.work,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    let (expected, measured) = {
        let mut e = Encoder {
            sink: Count,
            meter: &mut meter,
            max: budget.max_bytes,
            bytes: 0,
            prepaid: false,
            work_limit: budget.work,
        };
        if let Err(cause) = e.document(&document, profile) {
            return Err(TraceFailure {
                cause,
                ledger: e.meter.counters(),
                bytes_written: 0,
                expected_bytes: None,
            });
        }
        (e.bytes, e.meter.counters().work)
    };
    if let Err(f) = meter.charge(Stage::Observation, measured) {
        return Err(TraceFailure {
            cause: TraceCause::MeterDebit {
                prefix: meter.counters().work,
                requested: measured,
                limit: budget.work,
                cause: f,
            },
            ledger: meter.counters(),
            bytes_written: 0,
            expected_bytes: Some(expected),
        });
    }
    let mut e = Encoder {
        sink: Output { writer, written: 0 },
        meter: &mut meter,
        max: expected,
        bytes: 0,
        prepaid: true,
        work_limit: budget.work,
    };
    if let Err(cause) = e.document(&document, profile) {
        return Err(TraceFailure {
            cause,
            ledger: e.meter.counters(),
            bytes_written: e.sink.written(),
            expected_bytes: Some(expected),
        });
    }
    if e.bytes != expected {
        return Err(TraceFailure {
            cause: TraceCause::InconsistentPass,
            ledger: e.meter.counters(),
            bytes_written: e.sink.written(),
            expected_bytes: Some(expected),
        });
    }
    Ok(TraceReceipt {
        bytes_written: e.sink.written(),
        measurement_work: measured,
        ledger: e.meter.counters(),
        external_costs: "NOT_OBSERVED: sink physical allocation, CPU, wall, storage commit, flush/durability; no all-in claim",
    })
}
