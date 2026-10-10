use crate::driver::{Event, RunFailure, copy_proof};
use cw4a_reference::reference_control::{ReferenceContext, ReferenceRequest, Snapshot};
use cw4a_reference::{Failure, Meter, Stage};
use loom_external_tsp_checker::model::{
    AtomCertificate, Claim, Contribution, Cut, OneTreeCertificate, TourCertificate,
};
#[derive(Clone, Debug)]
pub struct RequestEvidence {
    pub request: u64,
    pub context: ReferenceContext,
    pub previous: Option<Snapshot>,
    pub cities: Vec<u64>,
    pub original: Vec<i128>,
    pub claim: Claim,
}
fn atom_payload(p: &AtomCertificate, m: &mut Meter) -> Result<usize, RunFailure> {
    m.charge(Stage::Observation, 1)?;
    let mut bytes = p
        .cuts
        .len()
        .checked_mul(std::mem::size_of::<Cut>())
        .ok_or(RunFailure::Arithmetic)?;
    for c in &p.cuts {
        m.charge(Stage::Observation, 1)?;
        bytes = bytes
            .checked_add(
                c.members
                    .len()
                    .checked_mul(std::mem::size_of::<usize>())
                    .ok_or(RunFailure::Arithmetic)?,
            )
            .ok_or(RunFailure::Arithmetic)?;
    }
    bytes = bytes
        .checked_add(
            p.atom_members
                .len()
                .checked_mul(std::mem::size_of::<Vec<usize>>())
                .ok_or(RunFailure::Arithmetic)?,
        )
        .ok_or(RunFailure::Arithmetic)?;
    for a in &p.atom_members {
        m.charge(Stage::Observation, 1)?;
        bytes = bytes
            .checked_add(
                a.len()
                    .checked_mul(std::mem::size_of::<usize>())
                    .ok_or(RunFailure::Arithmetic)?,
            )
            .ok_or(RunFailure::Arithmetic)?;
    }
    bytes = bytes
        .checked_add(
            p.city_to_atom
                .len()
                .checked_mul(std::mem::size_of::<usize>())
                .ok_or(RunFailure::Arithmetic)?,
        )
        .ok_or(RunFailure::Arithmetic)?;
    bytes
        .checked_add(
            p.auxiliary_upper
                .len()
                .checked_mul(16)
                .ok_or(RunFailure::Arithmetic)?,
        )
        .ok_or(RunFailure::Arithmetic)
}
fn claim_payload(c: &Claim, m: &mut Meter) -> Result<usize, RunFailure> {
    m.charge(Stage::Observation, 1)?;
    match c {
        Claim::Tour(t) => t
            .closed_order
            .len()
            .checked_mul(std::mem::size_of::<usize>())
            .ok_or(RunFailure::Arithmetic),
        Claim::Atom(a) => atom_payload(a, m),
        Claim::OneTree(t) => {
            let mut bytes = t
                .potentials
                .len()
                .checked_mul(16)
                .and_then(|x| {
                    x.checked_add(
                        t.nonroot_edges
                            .len()
                            .checked_mul(std::mem::size_of::<(usize, usize)>())?,
                    )
                })
                .and_then(|x| {
                    x.checked_add(
                        t.contributions
                            .len()
                            .checked_mul(std::mem::size_of::<Contribution>())?,
                    )
                })
                .ok_or(RunFailure::Arithmetic)?;
            for c in &t.contributions {
                m.charge(Stage::Observation, 1)?;
                bytes = bytes
                    .checked_add(atom_payload(&c.inequality, m)?)
                    .ok_or(RunFailure::Arithmetic)?;
            }
            if let Some(u) = &t.upper_tour {
                m.charge(Stage::Observation, 1)?;
                bytes = bytes
                    .checked_add(
                        u.closed_order
                            .len()
                            .checked_mul(std::mem::size_of::<usize>())
                            .ok_or(RunFailure::Arithmetic)?,
                    )
                    .ok_or(RunFailure::Arithmetic)?;
            }
            Ok(bytes)
        }
    }
}
fn copy_tour(t: &TourCertificate, m: &mut Meter) -> Result<TourCertificate, Failure> {
    Ok(TourCertificate {
        closed_order: m.copy(Stage::Observation, &t.closed_order)?,
        claimed: t.claimed,
    })
}
pub fn copy_request(
    r: &ReferenceRequest,
    cap: usize,
    m: &mut Meter,
) -> Result<RequestEvidence, RunFailure> {
    // Charge shape scans before sizing and copies; all allocations use the meter.
    m.charge(Stage::Observation, 1)?;
    let payload = claim_payload(r.proposed_claim(), m)?;
    m.charge(Stage::Observation, 1)?;
    let bytes = std::mem::size_of::<Event>()
        .checked_add(
            r.original()
                .cities()
                .len()
                .checked_mul(8)
                .ok_or(RunFailure::Arithmetic)?,
        )
        .and_then(|x| x.checked_add(r.original().upper().len().checked_mul(16)?))
        .and_then(|x| x.checked_add(payload))
        .ok_or(RunFailure::Arithmetic)?;
    if bytes > cap {
        return Err(RunFailure::OuterCap("request log record"));
    }
    let claim = match r.proposed_claim() {
        Claim::Tour(t) => Claim::Tour(copy_tour(t, m)?),
        Claim::Atom(a) => Claim::Atom(copy_proof(a, m)?),
        Claim::OneTree(t) => {
            let mut contributions = m.reserve(Stage::Observation, t.contributions.len())?;
            for c in &t.contributions {
                m.charge(Stage::Observation, 1)?;
                contributions.push(Contribution {
                    inequality: copy_proof(&c.inequality, m)?,
                    multiplier: c.multiplier,
                });
            }
            Claim::OneTree(OneTreeCertificate {
                root: t.root,
                scale: t.scale,
                potentials: m.copy(Stage::Observation, &t.potentials)?,
                contributions,
                nonroot_edges: m.copy(Stage::Observation, &t.nonroot_edges)?,
                root_neighbors: t.root_neighbors,
                claimed: t.claimed,
                upper_tour: match &t.upper_tour {
                    Some(u) => Some(copy_tour(u, m)?),
                    None => None,
                },
            })
        }
    };
    Ok(RequestEvidence {
        request: r.id(),
        context: r.context(),
        previous: r.previous_snapshot(),
        cities: m.copy(Stage::Observation, r.original().cities())?,
        original: m.copy(Stage::Observation, r.original().upper())?,
        claim,
    })
}
