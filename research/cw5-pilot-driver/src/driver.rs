use crate::evidence::{RequestEvidence, copy_request};
use crate::{
    cases::{self, CaseId},
    observation::{Host, HostSample},
    profile::{InequalitySpec, Profile, ProfileFailure, RunKind},
};
use cw4a_reference::reference_control::{
    CheckObservation, ControlFailure, ReceivedInequality, ReferenceContext, ReferenceControl,
    ReferenceRequest, ReferenceResponse, Snapshot,
};
use cw4a_reference::{
    Arm, Counters, Cut as ProducerCut, Failure, Instance, KernelBudget, Meter, PreparedInequality,
    Stage, SuppliedInequality, prepare_inequality, produce_bound, produce_tour,
};
use loom_external_tsp_checker::model::{AtomCertificate, Contribution, Cut, ProofFamily};

pub const ORDERS: [[Arm; 3]; 6] = [
    [Arm::StaticSkip, Arm::AcquireUse, Arm::AcquireMask],
    [Arm::StaticSkip, Arm::AcquireMask, Arm::AcquireUse],
    [Arm::AcquireUse, Arm::StaticSkip, Arm::AcquireMask],
    [Arm::AcquireUse, Arm::AcquireMask, Arm::StaticSkip],
    [Arm::AcquireMask, Arm::StaticSkip, Arm::AcquireUse],
    [Arm::AcquireMask, Arm::AcquireUse, Arm::StaticSkip],
];
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunFailure {
    Profile(ProfileFailure),
    Kernel(Failure),
    Control(ControlFailure),
    Host(&'static str),
    Clock,
    MissingCollector,
    LaunchHeld,
    OuterCap(&'static str),
    CheckTimeout,
    AfterHorizon,
    EventLimit,
    Arithmetic,
    Conversion,
    Binding,
}
impl From<Failure> for RunFailure {
    fn from(v: Failure) -> Self {
        Self::Kernel(v)
    }
}
impl From<ControlFailure> for RunFailure {
    fn from(v: ControlFailure) -> Self {
        Self::Control(v)
    }
}
impl From<ProfileFailure> for RunFailure {
    fn from(v: ProfileFailure) -> Self {
        Self::Profile(v)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    CompleteDevelopment,
    TerminalAtOpportunity,
    ZeroControl,
    Stopped,
    NotRun,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttemptId {
    pub sequence: u64,
    pub case: CaseId,
    pub group: usize,
    pub position: usize,
    pub arm: Arm,
}
#[derive(Clone, Debug)]
pub struct Event {
    pub kind: &'static str,
    pub attempt: AttemptId,
    pub request: Option<u64>,
    pub host: Option<HostSample>,
    pub kernel: Counters,
    pub driver: Counters,
    pub adapter: Option<Counters>,
    pub checker: Option<CheckObservation>,
    pub snapshot: Option<Snapshot>,
    pub evidence: Option<RequestEvidence>,
    pub cause: Option<RunFailure>,
}
#[derive(Debug)]
pub struct AttemptReport {
    pub id: AttemptId,
    pub status: Status,
    pub events: Vec<Event>,
    pub first_failure: Option<RunFailure>,
    pub kernel: Option<Counters>,
    pub driver: Option<Counters>,
    pub cleanup: Option<Counters>,
    pub adapter: Option<Counters>,
    pub checker: Option<CheckObservation>,
    pub last_snapshot: Option<Snapshot>,
    pub last_snapshot_usable: bool,
    /// Conservative receiving-publication checkpoint; unknown uncertainty earns no time credit.
    pub in_horizon_snapshot: Option<Snapshot>,
    pub logical_controller_dropped: bool,
    pub physical_release: &'static str,
    pub denied_operand: &'static str,
    pub cleanup_failure: Option<RunFailure>,
    pub cleanup_observation_failures: [Option<RunFailure>; 2],
    pub deadline_enforcement: &'static str,
}
#[derive(Debug)]
pub struct BatchReport {
    pub source_binding: Counters,
    pub attempts: Vec<AttemptReport>,
    pub registration_complete: bool,
    pub storage: Counters,
    pub retained_log_allowance: usize,
    pub performance: &'static str,
    pub all_in_cost: &'static str,
    pub physical_tree: &'static str,
    pub compile_readiness: &'static str,
    pub horizons: [&'static str; 6],
}

#[derive(Debug)]
pub struct BatchFailure {
    pub cause: RunFailure,
    pub source_binding: Option<Counters>,
    pub storage: Option<Counters>,
}
impl From<RunFailure> for BatchFailure {
    fn from(cause: RunFailure) -> Self {
        Self {
            cause,
            source_binding: None,
            storage: None,
        }
    }
}
impl From<ProfileFailure> for BatchFailure {
    fn from(cause: ProfileFailure) -> Self {
        RunFailure::Profile(cause).into()
    }
}
impl From<Failure> for BatchFailure {
    fn from(cause: Failure) -> Self {
        RunFailure::Kernel(cause).into()
    }
}

struct Run<'a, H: Host> {
    profile: &'a Profile,
    host: &'a mut H,
    id: AttemptId,
    kernel: Meter,
    driver: Meter,
    cleanup: Meter,
    receiver: Option<ReferenceControl>,
    events: Vec<Event>,
    origin: HostSample,
    last: HostSample,
    admission_adapter: Option<Counters>,
    admission_checker: Option<CheckObservation>,
    in_horizon_snapshot: Option<Snapshot>,
}
pub(crate) fn sample<H: Host>(profile: &Profile, host: &mut H) -> Result<HostSample, RunFailure> {
    if host.clock_profile() != profile.field("clock_profile")?
        || host.collector_profile() != profile.field("observer_profile")?
    {
        return Err(RunFailure::Host("selected host profile mismatch"));
    }
    let s = host.sample().map_err(RunFailure::Host)?;
    // Missing measurements are not zero and do not close a physical cap.
    // Full collection and hard containment are separate explicit requirements.
    if profile.field("deadline_enforcement")? == "external-hard-v1"
        && !host.hard_deadlines_enforced()
    {
        return Err(RunFailure::MissingCollector);
    }
    if profile.field("measurement_requirement")? == "complete-tree-v1"
        && (s.uncertainty_ns.is_none()
            || s.cpu_ns.is_none()
            || s.process_tree_memory_bytes.is_none()
            || s.transport_bytes.is_none())
    {
        return Err(RunFailure::MissingCollector);
    }
    Ok(s)
}
impl<'a, H: Host> Run<'a, H> {
    fn now(&mut self) -> Result<HostSample, RunFailure> {
        self.driver.charge(Stage::Observation, 1)?;
        let s = sample(self.profile, self.host)?;
        if s.monotonic_ns < self.last.monotonic_ns {
            return Err(RunFailure::Clock);
        }
        for (a, b) in [
            (s.cpu_ns, self.last.cpu_ns),
            (s.transport_bytes, self.last.transport_bytes),
        ] {
            if matches!((a,b),(Some(a),Some(b)) if a<b) {
                return Err(RunFailure::Clock);
            }
        }
        if s.uncertainty_ns
            .is_some_and(|u| u > self.profile.clock_uncertainty_ns)
        {
            return Err(RunFailure::OuterCap("clock uncertainty"));
        }
        self.last = s;
        let dt = s
            .monotonic_ns
            .checked_sub(self.origin.monotonic_ns)
            .ok_or(RunFailure::Clock)?;
        if dt > self.profile.calibration_ns {
            return Err(RunFailure::AfterHorizon);
        }
        if let (Some(a), Some(b)) = (s.cpu_ns, self.origin.cpu_ns) {
            if a.checked_sub(b).ok_or(RunFailure::Clock)? > self.profile.cpu_ns {
                return Err(RunFailure::OuterCap("CPU"));
            }
        }
        if s.process_tree_memory_bytes
            .is_some_and(|v| v > self.profile.memory_bytes)
        {
            return Err(RunFailure::OuterCap("memory"));
        }
        if let (Some(a), Some(b)) = (s.transport_bytes, self.origin.transport_bytes) {
            if a.checked_sub(b).ok_or(RunFailure::Clock)? > self.profile.transport_bytes {
                return Err(RunFailure::OuterCap("transport"));
            }
        }
        Ok(s)
    }
    fn event(&mut self, kind: &'static str, request: Option<u64>) -> Result<(), RunFailure> {
        if self.events.len() >= self.profile.max_events - 2 {
            return Err(RunFailure::EventLimit);
        }
        let host = self.now()?;
        self.driver.charge(Stage::Observation, 1)?;
        let record = self.record(kind, request, Some(host), None);
        if matches!(kind, "tour-published" | "bound-published")
            && host
                .uncertainty_ns
                .zip(self.origin.uncertainty_ns)
                .is_some_and(|(u, origin_u)| {
                    host.monotonic_ns
                        .checked_sub(self.origin.monotonic_ns)
                        .and_then(|dt| dt.checked_add(u))
                        .and_then(|dt| dt.checked_add(origin_u))
                        .is_some_and(|latest| latest <= self.profile.calibration_ns)
                })
        {
            self.in_horizon_snapshot = record.snapshot;
        }
        self.events.push(record);
        Ok(())
    }
    fn record(
        &self,
        kind: &'static str,
        request: Option<u64>,
        host: Option<HostSample>,
        cause: Option<RunFailure>,
    ) -> Event {
        Event {
            kind,
            attempt: self.id,
            request,
            host,
            kernel: self.kernel.counters(),
            driver: self.driver.counters(),
            adapter: self
                .receiver
                .as_ref()
                .map(ReferenceControl::adapter_counters)
                .or(self.admission_adapter),
            checker: self
                .receiver
                .as_ref()
                .map(ReferenceControl::checker_observation)
                .or(self.admission_checker),
            snapshot: self
                .receiver
                .as_ref()
                .and_then(ReferenceControl::historical_snapshot),
            evidence: None,
            cause,
        }
    }
    fn control(&mut self) -> Result<&mut ReferenceControl, RunFailure> {
        self.receiver.as_mut().ok_or(RunFailure::Binding)
    }
    fn check(&mut self, request: ReferenceRequest) -> Result<ReferenceResponse, RunFailure> {
        let id = request.id();
        let evidence = copy_request(&request, self.profile.max_record_bytes, &mut self.driver)?;
        self.event("request-frozen", Some(id))?;
        if let Some(event) = self.events.last_mut() {
            event.evidence = Some(evidence);
        }
        let before = self.now()?;
        self.event("checker-start", Some(id))?;
        let response = self.control()?.check(request)?;
        let after = self.now()?;
        // Synchronous checker: this is a receiving deadline, not preemption.
        // A result completed after it cannot be received or used. Spent Q work
        // remains; cancellation/drop is performed on the reserved drain path.
        if after
            .monotonic_ns
            .checked_sub(before.monotonic_ns)
            .ok_or(RunFailure::Clock)?
            > self.profile.checker_timeout_ns
        {
            drop(response);
            return Err(RunFailure::CheckTimeout);
        }
        self.event("checker-end", Some(id))?;
        Ok(response)
    }
    fn receive(&mut self, proof: AtomCertificate) -> Result<ReceivedInequality, RunFailure> {
        self.event("inequality-constructed", None)?;
        let request = self.control()?.request_inequality(proof)?;
        let id = request.id();
        let response = self.check(request)?;
        self.now()?;
        let received = self.control()?.receive_inequality(response)?;
        self.event("inequality-received", Some(id))?;
        Ok(received)
    }
    fn tour(
        &mut self,
        instance: &Instance<'_>,
        seed: &[usize],
        starts: &[usize],
        sweeps: usize,
    ) -> Result<(), RunFailure> {
        self.event("tour-producer-start", None)?;
        let proposed = produce_tour(instance, seed, starts, sweeps, &mut self.kernel)?;
        self.event("tour-proposed", None)?;
        let request = self.control()?.request_tour(proposed)?;
        let id = request.id();
        let response = self.check(request)?;
        self.now()?;
        self.control()?.publish(response)?;
        self.event("tour-published", Some(id))
    }
    fn bound(
        &mut self,
        instance: &Instance<'_>,
        potentials: &[i128],
        prepared: &[PreparedInequality],
        received: &[ReceivedInequality],
        multipliers: &[i128],
    ) -> Result<Vec<usize>, RunFailure> {
        if prepared.len() != received.len() || received.len() != multipliers.len() {
            return Err(RunFailure::Binding);
        }
        for r in received {
            self.control()?.validate_inequality(r)?;
        }
        let mut refs = self.driver.reserve(Stage::Observation, prepared.len())?;
        for p in prepared {
            self.driver.charge(Stage::Observation, 1)?;
            refs.push(p);
        }
        self.event("bound-producer-start", None)?;
        let proposal = produce_bound(
            instance,
            self.profile.policy.root,
            self.profile.policy.scale,
            potentials,
            &refs,
            multipliers,
            &mut self.kernel,
        )?;
        // Do not trust the advertised degrees. Reconstruct the exact submitted
        // edge incidence, then release it to the price step only after Q checks
        // and this controller publishes that precise request.
        let mut degrees = self.driver.filled(Stage::Tree, instance.cities(), 0usize)?;
        for e in &proposal.tree {
            self.driver.charge(Stage::Tree, 1)?;
            if e.u >= degrees.len() || e.v >= degrees.len() {
                return Err(RunFailure::Binding);
            }
            degrees[e.u] = degrees[e.u].checked_add(1).ok_or(RunFailure::Arithmetic)?;
            degrees[e.v] = degrees[e.v].checked_add(1).ok_or(RunFailure::Arithmetic)?;
        }
        let mut contributions = self.driver.reserve(Stage::Observation, received.len())?;
        for (r, &ell) in received.iter().zip(multipliers) {
            self.control()?.validate_inequality(r)?;
            let proof = r.certificate().ok_or(RunFailure::Binding)?;
            contributions.push(Contribution {
                inequality: copy_proof(proof, &mut self.driver)?,
                multiplier: ell,
            });
        }
        self.event("bound-proposed", None)?;
        let request = self.control()?.request_bound(proposal, contributions)?;
        let id = request.id();
        let response = self.check(request)?;
        self.now()?;
        self.control()?.publish(response)?;
        self.event("bound-published", Some(id))?;
        Ok(degrees)
    }
    fn terminal(&mut self) -> Result<bool, RunFailure> {
        self.driver.charge(Stage::Observation, 1)?;
        let Some(s) = self.control()?.checked_result()?.map(|r| r.snapshot()) else {
            return Ok(false);
        };
        let (Some(l), Some(u)) = (s.lower, s.upper) else {
            return Ok(false);
        };
        // No score or ceil-rounding here. Exact equality/zero only controls this
        // driver's stop; the separately reviewed assessor owns integer terminal J.
        interval_terminal(l, u)
    }
    fn schedule(
        &mut self,
        instance: &Instance<'_>,
        potentials: &mut [i128],
        prepared: &[PreparedInequality],
        received: &[ReceivedInequality],
        multipliers: &[i128],
        steps: &[i128],
    ) -> Result<(), RunFailure> {
        let mut degrees = self.bound(instance, potentials, prepared, received, multipliers)?;
        for &step in steps {
            if self.terminal()? {
                self.event("terminal-stop", None)?;
                break;
            }
            for (p, &d) in potentials.iter_mut().zip(&degrees) {
                self.kernel.charge(Stage::Prices, 1)?;
                let d = i128::try_from(d).map_err(|_| RunFailure::Arithmetic)?;
                let next = d
                    .checked_sub(2)
                    .and_then(|d| d.checked_mul(step))
                    .and_then(|v| p.checked_add(v))
                    .ok_or(RunFailure::Arithmetic)?;
                if next.checked_abs().ok_or(RunFailure::Arithmetic)?
                    > self.profile.numeric.max_abs_potential
                {
                    return Err(Failure::PriceEnvelope.into());
                }
                *p = next;
            }
            self.event("price-updated-from-checked-tree", None)?;
            degrees = self.bound(instance, potentials, prepared, received, multipliers)?;
        }
        Ok(())
    }
}

pub(crate) fn interval_terminal(
    l: loom_external_tsp_checker::model::Rational,
    u: loom_external_tsp_checker::model::Rational,
) -> Result<bool, RunFailure> {
    Ok(u.numerator == 0
        || l.equivalent(u)
            .map_err(|x| RunFailure::Control(ControlFailure::Checker(x)))?)
}

pub fn copy_proof(proof: &AtomCertificate, meter: &mut Meter) -> Result<AtomCertificate, Failure> {
    let mut cuts = meter.reserve(Stage::Acquisition, proof.cuts.len())?;
    for cut in &proof.cuts {
        meter.charge(Stage::Acquisition, 1)?;
        cuts.push(Cut {
            members: meter.copy(Stage::Acquisition, &cut.members)?,
            coefficient: cut.coefficient,
        });
    }
    let mut atoms = meter.reserve(Stage::Mapping, proof.atom_members.len())?;
    for atom in &proof.atom_members {
        meter.charge(Stage::Mapping, 1)?;
        atoms.push(meter.copy(Stage::Mapping, atom)?);
    }
    Ok(AtomCertificate {
        cuts,
        atom_members: atoms,
        city_to_atom: meter.copy(Stage::Mapping, &proof.city_to_atom)?,
        auxiliary_upper: meter.copy(Stage::Mapping, &proof.auxiliary_upper)?,
        threshold: proof.threshold,
        family: proof.family.clone(),
    })
}

/// Exact supplied cut representation; Q independently reconstructs the complete
/// atom partition, all-zero atom, auxiliary costs and original lift.
pub fn certificate(
    spec: &InequalitySpec,
    n: usize,
    meter: &mut Meter,
) -> Result<AtomCertificate, RunFailure> {
    if !(3..=8).contains(&n) || spec.cuts.len() > 8 {
        return Err(RunFailure::Binding);
    }
    let mut cuts = meter.reserve(Stage::Acquisition, spec.cuts.len())?;
    let mut signatures = meter.filled(Stage::Mapping, n, 0u16)?;
    for (j, (members, coefficient)) in spec.cuts.iter().enumerate() {
        meter.charge(Stage::Acquisition, 1)?;
        if *coefficient < 0 || members.is_empty() || members.len() >= n {
            return Err(RunFailure::Binding);
        }
        let mut previous = None;
        for &v in members {
            meter.charge(Stage::Mapping, 1)?;
            if v >= n || previous.is_some_and(|p| p >= v) {
                return Err(RunFailure::Binding);
            }
            signatures[v] |= 1u16 << j;
            previous = Some(v);
        }
        cuts.push(Cut {
            members: meter.copy(Stage::Acquisition, members)?,
            coefficient: *coefficient,
        });
    }
    let mut labels = meter.filled(Stage::Mapping, n, 0usize)?;
    let mut representatives = meter.reserve(Stage::Mapping, n)?;
    for v in 0..n {
        let mut atom = None;
        for (j, &u) in representatives.iter().enumerate() {
            meter.charge(Stage::Mapping, 1)?;
            if signatures[u] == signatures[v] {
                atom = Some(j);
                break;
            }
        }
        let a = match atom {
            Some(a) => a,
            None => {
                meter.charge(Stage::Mapping, 1)?;
                let a = representatives.len();
                representatives.push(v);
                a
            }
        };
        labels[v] = a;
    }
    let mut atoms = meter.reserve(Stage::Mapping, representatives.len())?;
    for a in 0..representatives.len() {
        let mut members = meter.reserve(Stage::Mapping, n)?;
        for (v, &label) in labels.iter().enumerate() {
            meter.charge(Stage::Mapping, 1)?;
            if label == a {
                members.push(v);
            }
        }
        atoms.push(members);
    }
    let q = atoms.len();
    let mut auxiliary = meter.reserve(Stage::Mapping, q * (q - 1) / 2)?;
    for a in 0..q {
        for b in a + 1..q {
            let mut weight = 0i128;
            for (j, cut) in cuts.iter().enumerate() {
                meter.charge(Stage::Mapping, 1)?;
                if (signatures[representatives[a]] ^ signatures[representatives[b]]) & (1u16 << j)
                    != 0
                {
                    weight = weight
                        .checked_add(cut.coefficient)
                        .ok_or(RunFailure::Arithmetic)?;
                }
            }
            auxiliary.push(weight);
        }
    }
    Ok(AtomCertificate {
        cuts,
        atom_members: atoms,
        city_to_atom: labels,
        auxiliary_upper: auxiliary,
        threshold: spec.beta,
        family: ProofFamily::Enumeration,
    })
}
fn prepare(
    received: &ReceivedInequality,
    instance: &Instance<'_>,
    meter: &mut Meter,
) -> Result<PreparedInequality, RunFailure> {
    let proof = received.certificate().ok_or(RunFailure::Binding)?;
    let mut cuts = meter.reserve(Stage::Mapping, proof.cuts.len())?;
    for c in &proof.cuts {
        meter.charge(Stage::Mapping, 1)?;
        cuts.push(ProducerCut {
            members: &c.members,
            alpha: i64::try_from(c.coefficient).map_err(|_| RunFailure::Arithmetic)?,
        });
    }
    Ok(prepare_inequality(
        instance,
        SuppliedInequality {
            cuts: &cuts,
            beta: proof.threshold,
        },
        meter,
    )?)
}
fn optional_spec(meter: &mut Meter) -> Result<InequalitySpec, Failure> {
    // Registered supplied operands, charged before the allocation/content effects.
    let mut cuts = meter.reserve(Stage::Acquisition, 2)?;
    let c = meter.copy(Stage::Acquisition, &[0usize, 1, 2, 3])?;
    meter.charge(Stage::Acquisition, 1)?;
    cuts.push((c, 1));
    let r = meter.copy(Stage::Acquisition, &[0usize])?;
    meter.charge(Stage::Acquisition, 1)?;
    cuts.push((r, 1));
    Ok(InequalitySpec { cuts, beta: 4 })
}
pub(crate) fn not_run(id: AttemptId, cause: RunFailure) -> AttemptReport {
    AttemptReport {
        id,
        status: Status::NotRun,
        events: Vec::new(),
        first_failure: Some(cause),
        kernel: None,
        driver: None,
        cleanup: None,
        adapter: None,
        checker: None,
        last_snapshot: None,
        last_snapshot_usable: false,
        in_horizon_snapshot: None,
        logical_controller_dropped: false,
        physical_release: "NOT_OBSERVED",
        denied_operand: "NOT_OBSERVED: local error/stage and spent prefix retained; requested operand not exported",
        cleanup_failure: None,
        cleanup_observation_failures: [None, None],
        deadline_enforcement: "NOT_RUN",
    }
}

/// A source profile naming a review/card is not launch authority. PD-5 remains
/// an external prerequisite. Removing this hold needs a separately reviewed
/// qualification/authority implementation, not a different profile string.
pub fn require_launch(profile: &Profile) -> Result<(), RunFailure> {
    if profile.kind == RunKind::Development {
        Err(RunFailure::LaunchHeld)
    } else {
        Ok(())
    }
}

/// One complete independently owned TEST_ONLY run. Development is fail-closed
/// until separate qualification and execution authority are bound.
pub fn run_attempt<H: Host>(profile: &Profile, id: AttemptId, host: &mut H) -> AttemptReport {
    run_attempt_inner(profile, id, host, None)
}

// Only the sealed, exact-profile static entry calls this private policy branch.
// A candidate is a separately registered qualification operand, never a profile edit.
pub(crate) fn run_static_candidate<H: Host>(
    launch: &crate::launch::ApprovedLaunch,
    id: AttemptId,
    candidate: crate::qualification::StaticCandidate,
    host: &mut H,
) -> AttemptReport {
    run_attempt_inner(launch.profile(), id, host, Some(candidate))
}

fn run_attempt_inner<H: Host>(
    profile: &Profile,
    id: AttemptId,
    host: &mut H,
    qualification: Option<crate::qualification::StaticCandidate>,
) -> AttemptReport {
    if let Err(e) = profile.validate() {
        return not_run(id, e.into());
    }
    if qualification.is_none() {
        if let Err(e) = require_launch(profile) {
            return not_run(id, e);
        }
    } else if id.arm != Arm::StaticSkip {
        return not_run(id, RunFailure::LaunchHeld);
    }
    let mut driver_limit = profile.driver;
    driver_limit.work = match driver_limit.work.checked_sub(profile.cleanup_work) {
        Some(x) => x,
        None => return not_run(id, RunFailure::OuterCap("cleanup reservation")),
    };
    let origin = match sample(profile, host) {
        Ok(x) => x,
        Err(e) => return not_run(id, e),
    };
    let mut driver = Meter::new(driver_limit);
    let events = match driver.reserve(Stage::Observation, profile.max_events) {
        Ok(v) => v,
        Err(e) => {
            let mut r = not_run(id, e.into());
            r.driver = Some(driver.counters());
            return r;
        }
    };
    let cleanup = Meter::new(KernelBudget {
        work: profile.cleanup_work,
        requested_payload_bytes: 0,
        proposals: 0,
    });
    let mut r = Run {
        profile,
        host,
        id,
        kernel: Meter::new(profile.kernel),
        driver,
        cleanup,
        receiver: None,
        events,
        origin,
        last: origin,
        admission_adapter: None,
        admission_checker: None,
        in_horizon_snapshot: None,
    };
    let outcome = (|| -> Result<Status, RunFailure> {
        r.event("admission-start", None)?;
        let case = cases::build(id.case, &mut r.driver)?;
        r.event("independent-conversion-checked", None)?;
        let costs = case.costs();
        let n = case.n();
        let mut cities = r.driver.reserve(Stage::Admission, n)?;
        for v in 0..n {
            r.driver.charge(Stage::Admission, 1)?;
            cities.push(u64::try_from(v).map_err(|_| RunFailure::Arithmetic)?);
        }
        let mut original = r.driver.reserve(Stage::Admission, costs.len())?;
        for &c in costs {
            r.driver.charge(Stage::Admission, 1)?;
            original.push(i128::from(c));
        }
        let context = ReferenceContext {
            experiment: 1,
            epoch: 1,
            task: id.sequence,
            occurrence: id.sequence,
            attempt: id.sequence,
            program: 1,
            policy: 1,
            state_schema: 1,
            recipient: id.sequence,
            generation: 1,
            transition: 1,
            consumer_map: 1,
        };
        match ReferenceControl::new(cities, original, context, profile.reference) {
            Ok(c) => r.receiver = Some(c),
            Err(e) => {
                r.admission_adapter = Some(e.adapter);
                r.admission_checker = Some(e.checker);
                return Err(e.cause.into());
            }
        }
        r.event("original-domain-admitted", None)?;
        let instance = Instance::new(n, costs, profile.numeric, &mut r.kernel)?;
        r.tour(&instance, case.seed(), &[], 0)?; // same checked initial tour
        let mut potentials = r.kernel.filled(Stage::Prices, n, 0i128)?;
        if id.case == CaseId::Zero3 {
            r.bound(&instance, &potentials, &[], &[], &[])?;
            return Ok(Status::ZeroControl);
        }
        let one_start = [qualification.and_then(|c| c.single_start()).unwrap_or(0)];
        let starts = match qualification {
            Some(crate::qualification::StaticCandidate::Seed) => &[][..],
            Some(crate::qualification::StaticCandidate::SingleStart(_)) => &one_start[..],
            _ => &profile.policy.starts[..],
        };
        let sweeps = match qualification {
            Some(
                crate::qualification::StaticCandidate::Seed
                | crate::qualification::StaticCandidate::MultiStartNoTwoOpt,
            ) => 0,
            _ => profile.policy.sweeps,
        };
        if qualification != Some(crate::qualification::StaticCandidate::Seed) {
            r.tour(&instance, case.seed(), starts, sweeps)?;
        }
        let conventional = if qualification.is_some_and(|c| !c.uses_conventional()) {
            &[][..]
        } else {
            &profile.policy.conventional[..]
        };
        let conventional_multipliers = if qualification
            == Some(crate::qualification::StaticCandidate::ConventionalSevenZero)
        {
            &[7i128][..]
        } else if qualification.is_some_and(|c| !c.uses_conventional()) {
            &[][..]
        } else {
            &profile.policy.conventional_multipliers[..]
        };
        let mut received = r
            .driver
            .reserve(Stage::Acquisition, profile.policy.conventional.len() + 1)?;
        let mut prepared = r
            .kernel
            .reserve(Stage::Acquisition, profile.policy.conventional.len() + 1)?;
        for spec in conventional {
            let proof = certificate(spec, n, &mut r.driver)?;
            let accepted = r.receive(proof)?;
            r.control()?.validate_inequality(&accepted)?;
            prepared.push(prepare(&accepted, &instance, &mut r.kernel)?);
            received.push(accepted);
        }
        r.schedule(
            &instance,
            &mut potentials,
            &prepared,
            &received,
            conventional_multipliers,
            if qualification.is_some_and(|c| !c.uses_prices()) {
                &[]
            } else {
                &profile.policy.baseline_steps
            },
        )?;
        if let Some(candidate) = qualification {
            if candidate.uses_continuation() {
                r.schedule(
                    &instance,
                    &mut potentials,
                    &prepared,
                    &received,
                    conventional_multipliers,
                    &profile.policy.continuation_steps,
                )?;
            }
            r.event("static-qualification-opportunity", None)?;
            return Ok(if r.terminal()? {
                Status::TerminalAtOpportunity
            } else {
                Status::CompleteDevelopment
            });
        }
        r.event("common-opportunity", None)?;
        if r.terminal()? {
            return Ok(Status::TerminalAtOpportunity);
        }
        let mut multipliers = r
            .kernel
            .copy(Stage::Observation, &profile.policy.conventional_multipliers)?;
        if id.arm != Arm::StaticSkip {
            let spec = optional_spec(&mut r.driver)?;
            let proof = certificate(&spec, n, &mut r.driver)?;
            let accepted = r.receive(proof)?;
            r.control()?.validate_inequality(&accepted)?;
            // U and M both pay identical receiving and preparation before the
            // consumer boundary. M never puts the package in continuation refs.
            let optional = prepare(&accepted, &instance, &mut r.kernel)?;
            r.event(
                "optional-prepared-after-receive",
                Some(accepted.request_id()),
            )?;
            if id.arm == Arm::AcquireUse {
                r.kernel.charge(Stage::Acquisition, 1)?;
                prepared.push(optional);
                received.push(accepted);
                let mut next = r
                    .kernel
                    .reserve(Stage::Observation, multipliers.len() + 1)?;
                for &m in &multipliers {
                    r.kernel.charge(Stage::Observation, 1)?;
                    next.push(m);
                }
                r.kernel.charge(Stage::Observation, 1)?;
                next.push(profile.policy.optional_multiplier);
                multipliers = next;
                r.event("optional-visible-to-consumer", None)?;
            } else {
                r.kernel.charge(Stage::Acquisition, 1)?;
                drop(optional);
                drop(accepted);
                r.event("optional-masked-and-dropped", None)?;
            }
        } else {
            r.event("acquisition-skipped-credit-retained", None)?;
        }
        r.schedule(
            &instance,
            &mut potentials,
            &prepared,
            &received,
            &multipliers,
            &profile.policy.continuation_steps,
        )?;
        Ok(Status::CompleteDevelopment)
    })();
    let mut first_failure = outcome.as_ref().err().cloned();
    // Two log cells and separate fixed cleanup work were reserved before entry.
    // Denied cancellation is reported; owned safe-Rust objects are still dropped.
    if let Err(e) = r.cleanup.charge(Stage::Observation, 1) {
        if first_failure.is_none() {
            first_failure = Some(e.into());
        }
    }
    let pending = r.receiver.as_ref().and_then(ReferenceControl::pending_id);
    let snapshot = r
        .receiver
        .as_ref()
        .and_then(ReferenceControl::historical_snapshot);
    let usable = r
        .receiver
        .as_ref()
        .is_some_and(|c| matches!(c.checked_result(), Ok(Some(_))));
    let cancel = if let Some(c) = r.receiver.as_mut() {
        c.cancel_pending().map_err(RunFailure::Control)
    } else {
        Ok(())
    };
    let mut cleanup_failure = cancel.err();
    if first_failure.is_none() {
        first_failure = cleanup_failure.clone();
    }
    let before_observation = sample(profile, r.host);
    let before_error = before_observation.as_ref().err().cloned();
    let before_drain = before_observation.ok();
    let event = r.record(
        "first-failure-or-finish",
        pending,
        before_drain,
        first_failure.clone(),
    );
    r.events.push(event);
    let adapter = r
        .receiver
        .as_ref()
        .map(ReferenceControl::adapter_counters)
        .or(r.admission_adapter);
    let checker = r
        .receiver
        .as_ref()
        .map(ReferenceControl::checker_observation)
        .or(r.admission_checker);
    let existed = r.receiver.is_some();
    drop(r.receiver.take());
    if let Err(e) = r.cleanup.charge(Stage::Observation, 1) {
        if first_failure.is_none() {
            first_failure = Some(e.into());
        }
    }
    let after_observation = sample(profile, r.host);
    let after_error = after_observation.as_ref().err().cloned();
    let after_drain = after_observation.ok();
    if let (Some(a), Some(b)) = (before_drain, after_drain) {
        if b.monotonic_ns < a.monotonic_ns
            || b.monotonic_ns.saturating_sub(a.monotonic_ns) > profile.cleanup_ns
            || b.monotonic_ns
                .checked_sub(origin.monotonic_ns)
                .is_none_or(|dt| dt > profile.wall_ns)
        {
            if cleanup_failure.is_none() {
                cleanup_failure = Some(RunFailure::OuterCap("cleanup deadline"));
            }
            if first_failure.is_none() {
                first_failure = cleanup_failure.clone();
            }
        }
    } else {
        if cleanup_failure.is_none() {
            cleanup_failure = before_error.clone().or(after_error.clone());
        }
        if first_failure.is_none() {
            first_failure = cleanup_failure.clone();
        }
    }
    let mut event = r.record(
        "logical-drain-completed-physical-unobserved",
        None,
        after_drain,
        first_failure.clone(),
    );
    event.adapter = adapter;
    event.checker = checker;
    event.snapshot = snapshot;
    r.events.push(event);
    AttemptReport {
        id,
        status: if first_failure.is_some() {
            Status::Stopped
        } else {
            outcome.unwrap_or(Status::Stopped)
        },
        events: r.events,
        first_failure,
        kernel: Some(r.kernel.counters()),
        driver: Some(r.driver.counters()),
        cleanup: Some(r.cleanup.counters()),
        adapter,
        checker,
        last_snapshot: snapshot,
        last_snapshot_usable: usable,
        in_horizon_snapshot: r.in_horizon_snapshot,
        logical_controller_dropped: existed,
        physical_release: "NOT_OBSERVED",
        denied_operand: "NOT_OBSERVED: local error/stage and spent prefix retained; requested operand not exported",
        cleanup_failure,
        cleanup_observation_failures: [before_error, after_error],
        deadline_enforcement: if profile.field("deadline_enforcement").ok()
            == Some("external-hard-v1")
        {
            "external-hard-v1: provider assertion; independent qualification still required"
        } else {
            "receive-on-return-v1: late receipt rejected; physical preemption NOT_OBSERVED"
        },
    }
}

/// Register and retain all 37 slots even if the batch stops. A fresh receiver,
/// kernel, prices, proof population and original allocation belongs to each arm.
pub fn run_batch<H: Host>(profile: &Profile, host: &mut H) -> Result<BatchReport, BatchFailure> {
    profile.validate()?;
    require_launch(profile)?;
    let binding_observation = crate::bindings::verify(profile).map_err(|f| BatchFailure {
        cause: f.cause,
        source_binding: Some(f.prefix),
        storage: None,
    })?;
    run_registered(profile, host, binding_observation).map_err(|mut f| {
        if f.source_binding.is_none() {
            f.source_binding = Some(binding_observation);
        }
        f
    })
}
fn run_registered<H: Host>(
    profile: &Profile,
    host: &mut H,
    binding_observation: Counters,
) -> Result<BatchReport, BatchFailure> {
    let start = sample(profile, host)?;
    let budget = KernelBudget {
        work: profile
            .field("batch_driver_work_cap")?
            .parse()
            .map_err(|_| ProfileFailure::Population)?,
        requested_payload_bytes: profile
            .field("batch_payload_cap_bytes")?
            .parse()
            .map_err(|_| ProfileFailure::Population)?,
        proposals: 0,
    };
    let mut storage = Meter::new(budget);
    // Reserve the complete outer log ownership before any attempt. Every inner
    // event vector remains in its report, so all 37 maxima overlap here. This
    // outer envelope is separate from cumulative inner allocation-request ledgers.
    let event_bytes = profile
        .max_events
        .checked_mul(profile.max_record_bytes)
        .and_then(|x| x.checked_mul(37))
        .ok_or(RunFailure::Arithmetic)?;
    let report_bytes = 37usize
        .checked_mul(std::mem::size_of::<AttemptReport>())
        .ok_or(RunFailure::Arithmetic)?;
    let required = event_bytes
        .checked_add(report_bytes)
        .ok_or(RunFailure::Arithmetic)?;
    if u64::try_from(required).map_err(|_| RunFailure::Arithmetic)? > budget.requested_payload_bytes
    {
        return Err(RunFailure::OuterCap("batch retained logs").into());
    }
    storage
        .charge(Stage::Observation, 37)
        .map_err(|cause| BatchFailure {
            cause: cause.into(),
            source_binding: Some(binding_observation),
            storage: Some(storage.counters()),
        })?; // all slot writes before any run
    let mut attempts = storage
        .reserve(Stage::Observation, 37)
        .map_err(|cause| BatchFailure {
            cause: cause.into(),
            source_binding: Some(binding_observation),
            storage: Some(storage.counters()),
        })?;
    let zero = AttemptId {
        sequence: 1,
        case: CaseId::Zero3,
        group: 0,
        position: 1,
        arm: Arm::StaticSkip,
    };
    attempts.push(run_attempt(profile, zero, host));
    let mut seq = 2u64;
    let mut halted = None;
    for case in [CaseId::Line8, CaseId::Cycles8] {
        for (group, order) in ORDERS.iter().enumerate() {
            for (position, &arm) in order.iter().enumerate() {
                let id = AttemptId {
                    sequence: seq,
                    case,
                    group: group + 1,
                    position: position + 1,
                    arm,
                };
                seq += 1;
                if halted.is_none() {
                    match sample(profile, host) {
                        Ok(s)
                            if s.monotonic_ns >= start.monotonic_ns
                                && s.monotonic_ns - start.monotonic_ns <= profile.batch_ns => {}
                        Ok(_) => halted = Some(RunFailure::OuterCap("batch deadline")),
                        Err(e) => halted = Some(e),
                    }
                }
                let report = match &halted {
                    Some(e) => not_run(id, e.clone()),
                    None => run_attempt(profile, id, host),
                };
                attempts.push(report);
            }
        }
    }
    Ok(BatchReport {
        source_binding: binding_observation,
        attempts,
        registration_complete: true,
        storage: storage.counters(),
        retained_log_allowance: required,
        performance: "NONE: D5 HELD; development only",
        all_in_cost: "INCOMPLETE: external setup/physical/replay costs NOT_OBSERVED",
        physical_tree: "provider-qualified observations only; unobserved intervals remain NOT_OBSERVED",
        compile_readiness: "all sixteen compiler coordinates NOT_OBSERVED / NOT_APPLICABLE: no Loom compilation",
        horizons: [
            "H0 typed original owned; physical footprint NOT_OBSERVED",
            "H1 fresh workspace/logs; physical footprint NOT_OBSERVED",
            "H2 gated consumer; physical footprint NOT_OBSERVED",
            "H3 reference publication only; no Loom/P0 image",
            "H4 reconstruction/resume NOT_APPLICABLE; no image",
            "H5 logical drop recorded; physical release NOT_OBSERVED",
        ],
    })
}
