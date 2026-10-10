//! Proposed synchronous, typed REFERENCE_CONTROL receiver.
//! Private handles bind immutable host-owned requests, not Loom pending images.
//! Only the independent checker's public mathematical API can support publication.
use std::rc::Rc;

use loom_external_tsp_checker::{
    check_mathematics,
    meter::Meter as CheckerMeter,
    model::{
        AtomCertificate, Claim, Contribution, Failure as CheckerFailure, MathematicalValue, Matrix,
        OneTreeCertificate, Rational as CheckerRational, Scope, TourCertificate,
    },
};

use crate::{BoundProposal, Counters, Failure, KernelBudget, Meter, Stage, TourProposal};

/// Explicit reference metadata, not authenticated program or checker identities.
/// These labels cannot release any wire, Loom, registration or campaign hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReferenceContext {
    pub experiment: u64,
    pub epoch: u64,
    pub task: u64,
    pub occurrence: u64,
    pub attempt: u64,
    pub program: u64,
    pub policy: u64,
    pub state_schema: u64,
    pub recipient: u64,
    pub generation: u64,
    pub transition: u64,
    pub consumer_map: u64,
}

/// Caller-supplied control parameters; no default or owner campaign limits.
/// Both meters are cumulative for this controller, never renewed per request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReferenceProfile {
    pub max_cities: usize,
    pub max_contributions: usize,
    pub max_cuts_per_inequality: usize,
    pub adapter: KernelBudget,
    pub checker_work: u64,
    pub checker_scratch_cells: usize,
}

/// Copyable diagnostic view. Supplying this view cannot seed checked authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub upper: Option<CheckerRational>,
    pub lower: Option<CheckerRational>,
    pub published_request: u64,
}

/// Private constructor; this is a reference-local mathematical publication.
/// It is not a registered wire VERIFIED receipt or a Loom receiving result.
#[derive(Debug)]
pub struct CheckedResult {
    original: Rc<Matrix>,
    context: ReferenceContext,
    snapshot: Snapshot,
}

impl CheckedResult {
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    pub fn original(&self) -> &Matrix {
        &self.original
    }
    pub fn context(&self) -> ReferenceContext {
        self.context
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlFailure {
    Adapter(Failure),
    Checker(CheckerFailure),
    Busy,
    WrongRequest,
    StaleRequest,
    UnexpectedResult,
    InconsistentUpperLower,
    Quarantined,
}

impl From<Failure> for ControlFailure {
    fn from(value: Failure) -> Self {
        Self::Adapter(value)
    }
}

struct Pending {
    owner: Rc<()>,
    id: u64,
    original: Rc<Matrix>,
    context: ReferenceContext,
    profile: ReferenceProfile,
    previous: Option<Snapshot>,
    claim: Claim,
}

/// No public constructor, Clone, mutable accessor, decoding or importing API.
/// Checking consumes this exact handle; an old handle cannot name a new request.
pub struct ReferenceRequest {
    inner: Rc<Pending>,
}

impl ReferenceRequest {
    pub fn id(&self) -> u64 {
        self.inner.id
    }
    pub fn context(&self) -> ReferenceContext {
        self.inner.context
    }
    pub fn profile(&self) -> ReferenceProfile {
        self.inner.profile
    }
    pub fn previous_snapshot(&self) -> Option<Snapshot> {
        self.inner.previous
    }
    pub fn proposed_claim(&self) -> &Claim {
        &self.inner.claim
    }
    pub fn original(&self) -> &Matrix {
        &self.inner.original
    }
}

/// Own checker-counter observation, not elapsed time, byte price or full cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CheckObservation {
    pub cumulative_used: u64,
    pub live_scratch_cells: usize,
    pub peak_scratch_cells: usize,
    pub last_stage: &'static str,
}

impl CheckObservation {
    fn capture(meter: &CheckerMeter) -> Self {
        Self {
            cumulative_used: meter.used(),
            live_scratch_cells: meter.live_cells(),
            peak_scratch_cells: meter.peak_cells(),
            last_stage: meter.last_stage(),
        }
    }
}

/// Even admission failure returns the spent prefix rather than losing it when
/// no controller could be constructed. These are still only the local proxies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmissionFailure {
    pub cause: ControlFailure,
    pub adapter: Counters,
    pub checker: CheckObservation,
}

/// No public constructor, Clone, verdict setter or serialized reply input.
pub struct ReferenceResponse {
    request: Rc<Pending>,
    outcome: Result<MathematicalValue, CheckerFailure>,
    observation: CheckObservation,
}

impl ReferenceResponse {
    pub fn request_id(&self) -> u64 {
        self.request.id
    }
    pub fn outcome(&self) -> &Result<MathematicalValue, CheckerFailure> {
        &self.outcome
    }
    pub fn observation(&self) -> CheckObservation {
        self.observation
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Publication {
    ImprovedUpper,
    ImprovedLower,
    Redundant,
}

/// An independently received inequality for this exact immutable controller.
/// This is not a lower-bound publication, transferable wire receipt or Loom fact.
/// The proof remains in the same private frozen request; no summary clone occurs.
pub struct ReceivedInequality {
    request: Rc<Pending>,
}

impl ReceivedInequality {
    pub fn certificate(&self) -> Option<&AtomCertificate> {
        match &self.request.claim {
            Claim::Atom(proof) => Some(proof),
            _ => None,
        }
    }
    pub fn request_id(&self) -> u64 {
        self.request.id
    }
    pub fn context(&self) -> ReferenceContext {
        self.request.context
    }
}

pub struct ReferenceControl {
    owner: Rc<()>,
    original: Rc<Matrix>,
    context: ReferenceContext,
    profile: ReferenceProfile,
    adapter: Meter,
    checker: CheckerMeter,
    next_id: u64,
    pending: Option<Rc<Pending>>,
    published: Option<CheckedResult>,
    quarantined: bool,
}

impl ReferenceControl {
    /// Takes ownership of the exact original data before freezing any request.
    /// Caller allocation/transport and Rc metadata are explicitly unobserved.
    pub fn new(
        cities: Vec<u64>,
        costs: Vec<i128>,
        context: ReferenceContext,
        profile: ReferenceProfile,
    ) -> Result<Self, AdmissionFailure> {
        let mut adapter = Meter::new(profile.adapter);
        let mut checker = CheckerMeter::new(profile.checker_work, profile.checker_scratch_cells);
        let original = (|| -> Result<Matrix, ControlFailure> {
            adapter.charge(Stage::Admission, 1)?;
            if cities.len() > profile.max_cities {
                return Err(Failure::CapacityEnvelope("reference city population").into());
            }
            Matrix::new(cities, costs, &mut checker).map_err(ControlFailure::Checker)
        })();
        let original = match original {
            Ok(matrix) => matrix,
            Err(cause) => {
                return Err(AdmissionFailure {
                    cause,
                    adapter: adapter.counters(),
                    checker: CheckObservation::capture(&checker),
                });
            }
        };
        Ok(Self {
            owner: Rc::new(()),
            original: Rc::new(original),
            context,
            profile,
            adapter,
            checker,
            next_id: 0,
            pending: None,
            published: None,
            quarantined: false,
        })
    }

    pub fn checked_result(&self) -> Result<Option<&CheckedResult>, ControlFailure> {
        if self.quarantined {
            return Err(ControlFailure::Quarantined);
        }
        Ok(self.published.as_ref())
    }

    /// History remains inspectable after quarantine; it is then not usable.
    pub fn historical_snapshot(&self) -> Option<Snapshot> {
        self.published.as_ref().map(CheckedResult::snapshot)
    }

    pub fn adapter_counters(&self) -> Counters {
        self.adapter.counters()
    }

    pub fn checker_observation(&self) -> CheckObservation {
        CheckObservation::capture(&self.checker)
    }

    pub fn pending_id(&self) -> Option<u64> {
        self.pending.as_ref().map(|request| request.id)
    }

    fn preflight(&mut self) -> Result<(), ControlFailure> {
        self.adapter.charge(Stage::Observation, 1)?;
        if self.quarantined {
            return Err(ControlFailure::Quarantined);
        }
        if self.pending.is_some() {
            return Err(ControlFailure::Busy);
        }
        Ok(())
    }

    fn freeze(&mut self, claim: Claim) -> Result<ReferenceRequest, ControlFailure> {
        let id = self
            .next_id
            .checked_add(1)
            .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?;
        self.adapter.proposal()?;
        self.adapter.charge(Stage::Observation, 1)?;
        let request = Rc::new(Pending {
            owner: Rc::clone(&self.owner),
            id,
            original: Rc::clone(&self.original),
            context: self.context,
            profile: self.profile,
            previous: self.historical_snapshot(),
            claim,
        });
        self.next_id = id;
        self.pending = Some(Rc::clone(&request));
        Ok(ReferenceRequest { inner: request })
    }

    pub fn request_tour(
        &mut self,
        proposal: TourProposal,
    ) -> Result<ReferenceRequest, ControlFailure> {
        self.preflight()?;
        let n = self.original.len();
        if proposal.order.len() != n {
            return Err(Failure::Malformed("reference tour extent").into());
        }
        let len = n
            .checked_add(1)
            .ok_or(Failure::ArithmeticOverflow(Stage::Observation))?;
        let mut order = self.adapter.reserve(Stage::Observation, len)?;
        self.adapter.charge(
            Stage::Observation,
            u64::try_from(len).map_err(|_| Failure::ArithmeticOverflow(Stage::Observation))?,
        )?;
        order.extend_from_slice(&proposal.order);
        order.push(proposal.order[0]); // Matrix::new already established n >= 3.
        self.freeze(Claim::Tour(TourCertificate {
            closed_order: order,
            claimed: CheckerRational {
                numerator: proposal.proposed_cost,
                denominator: 1,
            },
        }))
    }

    /// Contributions are untrusted explicit proofs, never accepted beta flags.
    /// They are moved into the request; checker Q rederives their full meaning.
    pub fn request_bound(
        &mut self,
        proposal: BoundProposal,
        contributions: Vec<Contribution>,
    ) -> Result<ReferenceRequest, ControlFailure> {
        self.preflight()?;
        let n = self.original.len();
        if proposal.tree.len() != n
            || proposal.potentials.len() != n
            || proposal.multipliers.len() != contributions.len()
        {
            return Err(Failure::Malformed("reference bound presentation").into());
        }
        if contributions.len() > self.profile.max_contributions {
            return Err(Failure::CapacityEnvelope("reference contribution population").into());
        }
        let pairs = n
            .checked_mul(n - 1)
            .and_then(|value| value.checked_div(2))
            .ok_or(Failure::ArithmeticOverflow(Stage::Observation))?;
        for (contribution, multiplier) in contributions.iter().zip(&proposal.multipliers) {
            self.adapter.charge(Stage::Observation, 1)?;
            let proof = &contribution.inequality;
            if contribution.multiplier != *multiplier {
                return Err(Failure::Malformed("reference multiplier association").into());
            }
            if proof.cuts.len() > self.profile.max_cuts_per_inequality
                || proof.atom_members.len() > n
                || proof.city_to_atom.len() > n
                || proof.auxiliary_upper.len() > pairs
            {
                return Err(Failure::CapacityEnvelope("reference proof population").into());
            }
            for cut in &proof.cuts {
                self.adapter.charge(Stage::Observation, 1)?;
                if cut.members.len() > n {
                    return Err(Failure::CapacityEnvelope("reference cut members").into());
                }
            }
            for members in &proof.atom_members {
                self.adapter.charge(Stage::Observation, 1)?;
                if members.len() > n {
                    return Err(Failure::CapacityEnvelope("reference atom members").into());
                }
            }
        }
        let mut edges = self.adapter.reserve(Stage::Observation, n - 2)?;
        let mut root_neighbors = [0usize; 2];
        let mut root_count = 0usize;
        for edge in &proposal.tree {
            self.adapter.charge(Stage::Observation, 1)?;
            let neighbor = if edge.u == proposal.root {
                Some(edge.v)
            } else if edge.v == proposal.root {
                Some(edge.u)
            } else {
                None
            };
            if let Some(v) = neighbor {
                if root_count >= 2 {
                    return Err(Failure::Malformed("reference root presentation").into());
                }
                root_neighbors[root_count] = v;
                root_count += 1;
            } else {
                if edges.len() >= n - 2 {
                    return Err(Failure::Malformed("reference nonroot presentation").into());
                }
                edges.push((edge.u, edge.v));
            }
        }
        if root_count != 2 || edges.len() != n - 2 {
            return Err(Failure::Malformed("reference complete presentation").into());
        }
        self.freeze(Claim::OneTree(OneTreeCertificate {
            root: proposal.root,
            scale: proposal.scale,
            potentials: proposal.potentials,
            contributions,
            nonroot_edges: edges,
            root_neighbors,
            claimed: CheckerRational {
                numerator: proposal.proposed_corrected.numerator,
                denominator: proposal.proposed_corrected.denominator,
            },
            // The receiver's old U is already independently checked, and is
            // compared at publication. This is explicit ABSENT, never a number
            // promoted to a new U or a forged externally registered receipt.
            upper_tour: None,
        }))
    }

    /// Stage gate required by the pilot: freeze the atom/lift claim before any
    /// coefficient, threshold or induced-degree consumer receives it.
    pub fn request_inequality(
        &mut self,
        proof: AtomCertificate,
    ) -> Result<ReferenceRequest, ControlFailure> {
        self.preflight()?;
        let n = self.original.len();
        let pairs = n
            .checked_mul(n - 1)
            .map(|x| x / 2)
            .ok_or(Failure::ArithmeticOverflow(Stage::Observation))?;
        self.adapter.charge(Stage::Observation, 1)?;
        if proof.cuts.len() > self.profile.max_cuts_per_inequality
            || proof.atom_members.len() > n
            || proof.city_to_atom.len() > n
            || proof.auxiliary_upper.len() > pairs
        {
            return Err(Failure::CapacityEnvelope("reference atom population").into());
        }
        for members in proof
            .cuts
            .iter()
            .map(|c| &c.members)
            .chain(proof.atom_members.iter())
        {
            self.adapter.charge(Stage::Observation, 1)?;
            if members.len() > n {
                return Err(Failure::CapacityEnvelope("reference atom members").into());
            }
        }
        self.freeze(Claim::Atom(proof))
    }

    /// Consumes only the exact checked response and keeps bound history intact.
    pub fn receive_inequality(
        &mut self,
        response: ReferenceResponse,
    ) -> Result<ReceivedInequality, ControlFailure> {
        self.associate(&response.request)?;
        self.pending = None;
        let value = response.outcome.map_err(ControlFailure::Checker)?;
        self.adapter.charge(Stage::Observation, 1)?;
        match (&response.request.claim, value) {
            (Claim::Atom(proof), MathematicalValue::AtomInequality(beta))
                if beta == proof.threshold => {}
            _ => return Err(ControlFailure::UnexpectedResult),
        }
        self.adapter.charge(Stage::Observation, 1)?;
        Ok(ReceivedInequality {
            request: response.request,
        })
    }

    /// Matching numeric labels are insufficient: original and owner objects,
    /// immutable profile and context must belong to this controller.
    pub fn validate_inequality(
        &mut self,
        received: &ReceivedInequality,
    ) -> Result<(), ControlFailure> {
        self.adapter.charge(Stage::Observation, 1)?;
        if self.quarantined {
            return Err(ControlFailure::Quarantined);
        }
        if !Rc::ptr_eq(&self.owner, &received.request.owner)
            || !Rc::ptr_eq(&self.original, &received.request.original)
            || self.context != received.request.context
            || self.profile != received.request.profile
        {
            return Err(ControlFailure::WrongRequest);
        }
        Ok(())
    }

    fn associate(&mut self, request: &Rc<Pending>) -> Result<(), ControlFailure> {
        self.adapter.charge(Stage::Observation, 1)?;
        if !Rc::ptr_eq(&self.owner, &request.owner) {
            return Err(ControlFailure::WrongRequest);
        }
        match &self.pending {
            Some(expected) if Rc::ptr_eq(expected, request) => Ok(()),
            _ => Err(ControlFailure::StaleRequest),
        }
    }

    /// Direct synchronous call, never a self-declared verdict or imported reply.
    /// This consumes the only public handle and keeps the exact request frozen.
    pub fn check(
        &mut self,
        request: ReferenceRequest,
    ) -> Result<ReferenceResponse, ControlFailure> {
        self.associate(&request.inner)?;
        let outcome = check_mathematics(
            &request.inner.original,
            Scope::GlobalOriginal,
            &request.inner.claim,
            &mut self.checker,
        );
        Ok(ReferenceResponse {
            request: request.inner,
            outcome,
            observation: self.checker_observation(),
        })
    }

    /// An explicit interrupt is sticky for this controller's checker budget.
    /// There is no fresh-meter retry or refund of an earlier spent prefix.
    pub fn interrupt(&mut self) {
        self.checker.interrupt();
    }

    /// Reference-local cancellation, not Loom ticket recovery. Old responses
    /// keep the frozen object alive and therefore cannot alias a reused request.
    pub fn cancel_pending(&mut self) -> Result<(), ControlFailure> {
        self.adapter.charge(Stage::Observation, 1)?;
        self.pending = None;
        Ok(())
    }

    pub fn publish(&mut self, response: ReferenceResponse) -> Result<Publication, ControlFailure> {
        self.associate(&response.request)?;
        // Retire only this exact pending request. Wrong/stale replies above
        // never clear the current one. Every fallible calculation below leaves
        // the last publication intact; rejection installs no proposed number.
        self.pending = None;
        let value = response.outcome.map_err(ControlFailure::Checker)?;
        let mut next = self.historical_snapshot().unwrap_or(Snapshot {
            upper: None,
            lower: None,
            published_request: 0,
        });
        let publication = match (&response.request.claim, value) {
            (Claim::Tour(_), MathematicalValue::TourUpper(upper)) => {
                self.adapter.charge(Stage::Observation, 1)?;
                if let Some(old) = next.upper {
                    if !old.greater_than(upper).map_err(ControlFailure::Checker)? {
                        return Ok(Publication::Redundant);
                    }
                }
                next.upper = Some(upper);
                Publication::ImprovedUpper
            }
            (Claim::OneTree(_), MathematicalValue::RootOneTreeLower(lower)) => {
                self.adapter.charge(Stage::Observation, 1)?;
                if let Some(old) = next.lower {
                    if !lower.greater_than(old).map_err(ControlFailure::Checker)? {
                        return Ok(Publication::Redundant);
                    }
                }
                next.lower = Some(lower);
                Publication::ImprovedLower
            }
            _ => return Err(ControlFailure::UnexpectedResult),
        };
        if let (Some(lower), Some(upper)) = (next.lower, next.upper) {
            self.adapter.charge(Stage::Observation, 1)?;
            if lower.greater_than(upper).map_err(ControlFailure::Checker)? {
                self.quarantined = true;
                return Err(ControlFailure::InconsistentUpperLower);
            }
        }
        self.adapter.charge(Stage::Observation, 1)?;
        next.published_request = response.request.id;
        self.published = Some(CheckedResult {
            original: Rc::clone(&self.original),
            context: self.context,
            snapshot: next,
        });
        Ok(publication)
    }
}
