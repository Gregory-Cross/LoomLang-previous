//! Private EA-4 provenance/disposition transaction; the child owns EA-4-B.
//! The selected V5 preparation rejects explicit claims. Empty disposition,
//! classification and policy tables follow from that checked source profile;
//! maximal-unknown observations still require a complete occurrence census.
//! No final program identity or compiler typestate is published here.
use super::*;
use crate::compiler::effect_resolution::finalization_rules::{
    Ea4aBudgets, Ea4aResource as Resource, OriginClass, policy_for_origin, producer_tag,
    verifier_tag,
};
#[cfg(test)]
use neutral_native::{Site, context};

#[path = "i3c_behavior.rs"]
pub(super) mod behavior;

const REGISTRY: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_EA4A_ORIGIN_REGISTRY\0V1";
const UNKNOWN: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_EA4A_MAXIMAL_UNKNOWN\0V1";
const INVENTORY: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_EA4A_DISPOSITION_INVENTORY\0V1";
const TRANSACTION: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_EA4A_TRANSACTION\0V1";

// These counters remain in the owning Endpoint after every failed attempt.
// They are not semantic identity material. Each reconstruction has its own
// lane, while all byte/storage/comparison work also uses the spent EA Scope.
#[derive(Debug)]
pub(super) struct Budget {
    limits: Ea4aBudgets,
    counts: [[usize; 14]; 2],
    work: [u64; 2],
}
impl Budget {
    fn new(limits: Ea4aBudgets) -> Result<Self> {
        #[cfg(test)]
        {
            if limits
                .limits
                .iter()
                .zip(Ea4aBudgets::default().limits)
                .any(|(a, b)| *a > b)
            {
                return Err(neutral_native::error(Site::BudgetPolicy, Error::Policy));
            }
            Ok(Self {
                limits,
                counts: [[0; 14]; 2],
                work: [0; 2],
            })
        }
        #[cfg(not(test))]
        {
            if limits
                .limits
                .iter()
                .zip(Ea4aBudgets::default().limits)
                .any(|(a, b)| *a > b)
            {
                return Err(Error::Policy);
            }
            Ok(Self {
                limits,
                counts: [[0; 14]; 2],
                work: [0; 2],
            })
        }
    }
    fn charge(&mut self, s: &Scope, resource: Resource, amount: usize) -> Result<()> {
        #[cfg(test)]
        {
            let before = self.diagnostic_values();
            let lane = usize::from(s.lane == Lane::I);
            let mut next = self.counts[lane];
            let mut add = |r: Resource, n: usize| -> Result<()> {
                let v = next[r.index()].checked_add(n).ok_or_else(|| {
                    let error = Error::Overflow;
                    neutral_native::budget_event(
                        &before,
                        &before,
                        Some(Site::BudgetOverflow),
                        Some(error),
                        Some(n as u64),
                    );
                    error
                })?;
                let limit = self.limits.limit(r);
                if v > limit {
                    let error = Error::FinalizationLimit { resource: r, limit };
                    neutral_native::budget_event(
                        &before,
                        &before,
                        Some(Site::BudgetLimit),
                        Some(error),
                        Some(n as u64),
                    );
                    return Err(error);
                }
                next[r.index()] = v;
                Ok(())
            };
            neutral_native::child(Site::BudgetAdd, Site::BudgetResourceAdd, || {
                add(resource, amount)
            })?;
            if lane == 1
                && resource != Resource::IndependentReconstructionWork
                && resource != Resource::AggregateWork
            {
                neutral_native::child(Site::BudgetAdd, Site::BudgetIndependentAdd, || {
                    add(Resource::IndependentReconstructionWork, amount)
                })?;
            }
            if resource != Resource::AggregateWork {
                neutral_native::child(Site::BudgetAdd, Site::BudgetAggregateAdd, || {
                    add(Resource::AggregateWork, amount)
                })?;
            }
            let charged = neutral_native::child(Site::ScopeCharge, Site::BudgetScopeCharge, || {
                s.charge(VISIT, amount)
            });
            if let Err(error) = charged {
                neutral_native::budget_event(&before, &self.diagnostic_values(), None, None, None);
                return Err(error);
            }
            self.counts[lane] = next;
            neutral_native::budget_event(&before, &self.diagnostic_values(), None, None, None);
            Ok(())
        }
        #[cfg(not(test))]
        {
            let lane = usize::from(s.lane == Lane::I);
            let mut next = self.counts[lane];
            let mut add = |r: Resource, n: usize| -> Result<()> {
                let v = next[r.index()].checked_add(n).ok_or(Error::Overflow)?;
                let limit = self.limits.limit(r);
                if v > limit {
                    return Err(Error::FinalizationLimit { resource: r, limit });
                }
                next[r.index()] = v;
                Ok(())
            };
            add(resource, amount)?;
            if lane == 1
                && resource != Resource::IndependentReconstructionWork
                && resource != Resource::AggregateWork
            {
                add(Resource::IndependentReconstructionWork, amount)?;
            }
            if resource != Resource::AggregateWork {
                add(Resource::AggregateWork, amount)?;
            }
            s.charge(VISIT, amount)?;
            self.counts[lane] = next;
            Ok(())
        }
    }
}

#[derive(Debug)]
struct Core {
    registry: records::Identity,
    maximal_unknown: Owned<records::Identity>,
    inventory: records::Identity,
    calls: usize,
}

/// A private owning transaction, not an EA4A-ready phase artifact. Its sole
/// consuming operations recover the same Endpoint or enter private EA-4-B.
/// No compiler consumer, final authority or public component bundle is exported.
#[derive(Debug)]
pub(in super::super::super::super::super) struct Session {
    predecessor: Endpoint,
    core: Core,
    identity: records::Identity,
    behavior_budget: Option<behavior::Budget>,
}
#[derive(Debug)]
pub(in super::super::super::super::super) struct Failure {
    pub predecessor: Endpoint,
    pub error: Error,
}
impl Session {
    pub fn into_endpoint(self) -> Endpoint {
        self.predecessor
    }
}

fn registry(s: &Scope, budget: &mut Budget) -> Result<records::Identity> {
    budget.charge(s, Resource::OriginPolicyRecords, OriginClass::ALL.len())?;
    budget.charge(s, Resource::ProducerCensusRecords, OriginClass::ALL.len())?;
    // Domain, u16 version, u64 count, then five fixed-width policy rows.
    let bytes = REGISTRY
        .len()
        .checked_add(2 + 8 + 5 * 5)
        .ok_or(Error::Overflow)?;
    budget.charge(s, Resource::OriginRegistryCanonicalBytes, bytes)?;
    v1(s, REGISTRY, |out| {
        out.len_field(OriginClass::ALL.len())?;
        for origin in OriginClass::ALL {
            let (producer, verifier) = policy_for_origin(origin);
            out.u8(origin.tag())?;
            out.u8(producer_tag(producer))?; // frozen production census (V4)
            out.u8(0)?; // this V5 preparation has no explicit-claim producer
            out.u8(verifier_tag(verifier))?;
            out.u8(1)?; // ExactAcyclicOrComponentInsensitiveV1
        }
        Ok(())
    })
}

// Private borrowed projection. This helper cannot admit a source or create a
// transaction; its test also reads a genuine sealed Blocked source.
fn unknown_record(
    s: &Scope,
    budget: &mut Budget,
    owner: &[u8],
    occurrence: &[u8],
    protocol: &[u8],
) -> Result<records::Identity> {
    #[cfg(test)]
    {
        neutral_native::child(Site::BudgetCharge, Site::UnknownBudgetCharge, || {
            budget.charge(s, Resource::MaximalUnknownObservations, 1)
        })?;
        neutral_native::child(Site::VersionIdentity, Site::UnknownVersionIdentity, || {
            v1(s, UNKNOWN, |out| {
                neutral_native::child(Site::OwnedFramed, Site::UnknownOwner, || out.framed(owner))?;
                neutral_native::child(Site::OwnedFramed, Site::UnknownOccurrence, || {
                    out.framed(occurrence)
                })?;
                neutral_native::child(Site::OwnedFramed, Site::UnknownProtocol, || {
                    out.framed(protocol)
                })
            })
        })
    }
    #[cfg(not(test))]
    {
        budget.charge(s, Resource::MaximalUnknownObservations, 1)?;
        v1(s, UNKNOWN, |out| {
            out.framed(owner)?;
            out.framed(occurrence)?;
            out.framed(protocol)
        })
    }
}
fn zeros(s: &Scope, n: usize) -> Result<Owned<u8>> {
    #[cfg(test)]
    {
        let mut seen = neutral_native::child(Site::OwnedWithCapacity, Site::ZerosCapacity, || {
            Owned::with_capacity(s, n)
        })?;
        for _ in 0..n {
            neutral_native::child(Site::OwnedPush, Site::ZerosPush, || seen.push(0))?;
        }
        Ok(seen)
    }
    #[cfg(not(test))]
    {
        let mut seen = Owned::with_capacity(s, n)?;
        for _ in 0..n {
            seen.push(0)?;
        }
        Ok(seen)
    }
}
fn mark(s: &Scope, seen: &mut Owned<u8>, index: usize) -> Result<()> {
    #[cfg(test)]
    {
        neutral_native::child(Site::ScopeCharge, Site::MarkLookup, || s.charge(LOOKUP, 1))?;
        neutral_native::child(Site::ReadRecord, Site::MarkRead, || read::<u8>(s))?;
        let slot = seen.get_mut(index).ok_or_else(|| {
            neutral_native::error(
                Site::OccurrenceIndex,
                Error::Malformed("EA-4-A occurrence index"),
            )
        })?;
        if *slot != 0 {
            return Err(neutral_native::error(
                Site::DuplicateOccurrence,
                Error::Malformed("EA-4-A duplicate occurrence"),
            ));
        }
        neutral_native::child(Site::ScopeCharge, Site::MarkWrite, || s.charge(WRITE, 1))?;
        *slot = 1;
        Ok(())
    }
    #[cfg(not(test))]
    {
        s.charge(LOOKUP, 1)?;
        read::<u8>(s)?;
        let slot = seen
            .get_mut(index)
            .ok_or(Error::Malformed("EA-4-A occurrence index"))?;
        if *slot != 0 {
            return Err(Error::Malformed("EA-4-A duplicate occurrence"));
        }
        s.charge(WRITE, 1)?;
        *slot = 1;
        Ok(())
    }
}
fn complete(s: &Scope, seen: &[u8]) -> Result<()> {
    #[cfg(test)]
    {
        neutral_native::child(Site::ScopeCharge, Site::CompleteRead, || {
            s.charge(READ, seen.len())
        })?;
        neutral_native::child(Site::ScopeCharge, Site::CompleteCompare, || {
            s.charge(COMPARE, seen.len())
        })?;
        if seen.iter().any(|n| *n != 1) {
            return Err(neutral_native::error(
                Site::IncompleteOccurrenceCensus,
                Error::Malformed("EA-4-A incomplete occurrence census"),
            ));
        }
        Ok(())
    }
    #[cfg(not(test))]
    {
        s.charge(READ, seen.len())?;
        s.charge(COMPARE, seen.len())?;
        if seen.iter().any(|n| *n != 1) {
            return Err(Error::Malformed("EA-4-A incomplete occurrence census"));
        }
        Ok(())
    }
}

fn derive(s: &Scope, endpoint: &Endpoint, independent: bool, budget: &mut Budget) -> Result<Core> {
    let resolved = &endpoint.predecessor;
    let ea2 = &resolved.predecessor;
    let p = &ea2.preparation;
    let expected_bounds = bounds(s, &p.kernel)?;
    check::check_identity(s, &expected_bounds, &p.bounds)?;
    if p.inputs.rejected_explicit {
        return Err(Error::Malformed("EA-4-A explicit claims"));
    }
    let registry = registry(s, budget)?;
    let witness = &p.inputs.predecessor.candidate.behavior_witness;
    let mut seen_calls = zeros(s, witness.occurrences.len())?;
    let mut seen_open = zeros(s, witness.open_dependencies.len())?;
    let mut maximal_unknown = Owned::new(s);
    let layout = layout(s, ea2)?;
    let mut census = Census::default();
    // The independent pass reverses structural enumeration and reconstructs
    // targets from SCC relation membership, not the builder's global scan.
    for pos in 0..ea2.definitions.len() {
        let d = if independent {
            ea2.definitions.len() - 1 - pos
        } else {
            pos
        };
        let def = &ea2.definitions[d];
        for pos in 0..def.records.len() {
            let r = if independent {
                def.records.len() - 1 - pos
            } else {
                pos
            };
            budget.charge(s, Resource::DeclarationUseRelationWork, 1)?;
            read::<Symbolic>(s)?;
            let row = &def.records[r];
            let Symbolic::Call { occurrence, .. } = row.symbolic else {
                continue;
            };
            mark(s, &mut seen_calls, occurrence)?;
            let actual = targets(s, ea2, &layout, d, row, independent, &mut census)?;
            let retained = &get_row(&resolved.product, d, r)?.targets;
            s.charge(
                COMPARE,
                actual
                    .len()
                    .checked_add(retained.len())
                    .and_then(|n| n.checked_mul(size_of::<Target>()))
                    .ok_or(Error::Overflow)?,
            )?;
            if actual.as_ref() != retained.as_ref() {
                return Err(Error::Malformed("EA-4-A retained targets"));
            }
            for target in actual.iter() {
                read::<Target>(s)?;
                let Target::Open { dependency } = *target else {
                    continue;
                };
                mark(s, &mut seen_open, dependency)?;
                read::<BehaviorOpenDependencyV1>(s)?;
                let open = &witness.open_dependencies[dependency];
                // The occurrence bytes bind owner, path and call kind; no
                // arena index or aggregate V5 source root seeds this record.
                maximal_unknown.push(unknown_record(
                    s,
                    budget,
                    open.source_owner.canonical_bytes(),
                    open.occurrence.canonical_bytes(),
                    open.semantic_protocol.canonical_bytes(),
                )?)?;
            }
        }
    }
    complete(s, &seen_calls)?;
    complete(s, &seen_open)?;
    sort(&mut maximal_unknown, |a, b| s.compare(&a.bytes, &b.bytes))?;
    for pair in maximal_unknown.windows(2) {
        if s.compare(&pair[0].bytes, &pair[1].bytes)? != Ordering::Less {
            return Err(Error::Malformed("EA-4-A duplicate maximal-unknown record"));
        }
    }
    let inventory = v1(s, INVENTORY, |out| {
        out.framed(&p.bounds.bytes)?;
        out.len_field(seen_calls.len())?;
        // Explicit declarations, uses, declaration preimages, dispositions,
        // unused declarations, classifications and staged policy outcomes.
        // Each is absent by the checked preparation profile, not filtering.
        for _ in 0..7 {
            out.len_field(0)?;
        }
        out.len_field(maximal_unknown.len())?;
        for observation in maximal_unknown.iter() {
            out.framed(&observation.bytes)?;
        }
        Ok(())
    })?;
    Ok(Core {
        registry,
        maximal_unknown,
        inventory,
        calls: seen_calls.len(),
    })
}

fn transaction_identity(s: &Scope, endpoint: &Endpoint, core: &Core) -> Result<records::Identity> {
    v1(s, TRANSACTION, |out| {
        out.framed(
            &endpoint
                .predecessor
                .predecessor
                .preparation
                .inputs
                .predecessor
                .source_binding
                .bytes,
        )?;
        out.framed(&endpoint.identity.bytes)?;
        out.framed(&core.registry.bytes)?;
        out.framed(&core.inventory.bytes)
    })
}

fn validate_endpoint(s: &Scope, endpoint: &Endpoint) -> Result<()> {
    identity_gate(s, &endpoint.predecessor, &endpoint.overlay)?;
    {
        let retained = identity(s, &endpoint.predecessor, &endpoint.overlay)?;
        check::check_identity(s, &retained, &endpoint.identity)?;
    }
    let reconstructed = construct(s, &endpoint.predecessor, true)?;
    check::check_identity(s, &reconstructed.uses, &endpoint.overlay.uses)?;
    let expected = identity(s, &endpoint.predecessor, &reconstructed)?;
    check::check_identity(s, &expected, &endpoint.identity)
}

impl Endpoint {
    pub fn begin_finalization(self) -> std::result::Result<Session, Failure> {
        self.begin_finalization_checked(Ea4aBudgets::default(), |_| Ok(()), |_| Ok(()))
    }
    fn begin_finalization_checked(
        mut self,
        limits: Ea4aBudgets,
        mut checkpoint: impl FnMut(u8) -> Result<()>,
        inspect_core: impl FnOnce(&mut Core) -> Result<()>,
    ) -> std::result::Result<Session, Failure> {
        let mut budget = match self.finalization_budget.take() {
            Some(b) if b.limits == limits => b,
            Some(b) => {
                self.finalization_budget = Some(b);
                return Err(Failure {
                    predecessor: self,
                    error: Error::Policy,
                });
            }
            None => match Budget::new(limits) {
                Ok(b) => b,
                Err(error) => {
                    return Err(Failure {
                        predecessor: self,
                        error,
                    });
                }
            },
        };
        let scope = self
            .predecessor
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .clone();
        let remaining = [
            budget.limits.limit(Resource::AggregateWork) as u64 - budget.work[0],
            budget.limits.limit(Resource::IndependentReconstructionWork) as u64 - budget.work[1],
        ];
        let window = match scope.finalization_window(remaining) {
            Ok(w) => w,
            Err(error) => {
                self.finalization_budget = Some(budget);
                return Err(Failure {
                    predecessor: self,
                    error,
                });
            }
        };
        let result = (|| {
            let s = self
                .predecessor
                .predecessor
                .resolution_scope
                .as_ref()
                .unwrap();
            let independent = s.independent();
            validate_endpoint(&independent, &self)?;
            checkpoint(0)?;
            let mut core = derive(s, &self, false, &mut budget)?;
            inspect_core(&mut core)?;
            checkpoint(1)?;
            let expected = derive(&independent, &self, true, &mut budget)?;
            check::check_identity(&independent, &expected.registry, &core.registry)?;
            check::check_identity(&independent, &expected.inventory, &core.inventory)?;
            independent.charge(COMPARE, size_of::<usize>() * 4)?;
            if expected.calls != core.calls
                || expected.maximal_unknown.len() != core.maximal_unknown.len()
            {
                return Err(Error::Malformed("EA-4-A populations"));
            }
            for (expected, actual) in expected
                .maximal_unknown
                .iter()
                .zip(core.maximal_unknown.iter())
            {
                check::check_identity(&independent, expected, actual)?;
            }
            checkpoint(2)?;
            let identity = transaction_identity(s, &self, &core)?;
            let reconstructed = transaction_identity(&independent, &self, &expected)?;
            check::check_identity(&independent, &reconstructed, &identity)?;
            checkpoint(3)?;
            Ok((core, identity))
        })();
        let spent = window.finish();
        // The window already checked each addition against these remaining
        // caps before execution; no fallible charge occurs after the work.
        for (total, delta) in budget.work.iter_mut().zip(spent) {
            *total += delta;
        }
        self.finalization_budget = Some(budget);
        match result {
            Ok((core, identity)) => Ok(Session {
                predecessor: self,
                core,
                identity,
                behavior_budget: None,
            }),
            Err(error) => Err(Failure {
                predecessor: self,
                error,
            }),
        }
    }
}

#[cfg(test)]
#[path = "i3c_finalization_tests.rs"]
mod tests;

#[cfg(test)]
impl Budget {
    fn diagnostic_values(&self) -> [u64; 30] {
        let mut values = [0; 30];
        for lane in 0..2 {
            for resource in 0..14 {
                values[lane * 14 + resource] = self.counts[lane][resource] as u64;
            }
        }
        values[28..].copy_from_slice(&self.work);
        values
    }
    fn diagnostic_limits(&self) -> [u64; 14] {
        self.limits.limits.map(|limit| limit as u64)
    }
    // The marker binds only the actual successful native construction.
    fn diagnostic_new(limits: Ea4aBudgets, ordinal: u64) -> Result<(context::BudgetMarker, Self)> {
        let site = match ordinal {
            1 => Site::FirstBudgetConstruction,
            2 => Site::SecondBudgetConstruction,
            3 => Site::TemporaryBudgetConstruction,
            _ => {
                context::with_route(|h| h.invalidate(neutral_native::nd::Invalid::Shape));
                Site::BudgetConstruction
            }
        };
        let budget = neutral_native::child(Site::BudgetNew, site, || Self::new(limits))?;
        let marker = context::BudgetMarker::open(
            site as u64,
            ordinal,
            &budget.diagnostic_values(),
            &budget.diagnostic_limits(),
        );
        Ok((marker, budget))
    }
}

// Native field first preserves native destruction before diagnostic retirement.
// No Drop implementation: a temporary survives the original full statement.
#[cfg(test)]
#[repr(C)]
struct BudgetTemporary {
    native: Budget,
    marker: context::BudgetMarker,
}
#[cfg(test)]
impl BudgetTemporary {
    fn new(limits: Ea4aBudgets, ordinal: u64) -> Result<Self> {
        let (marker, native) = Budget::diagnostic_new(limits, ordinal)?;
        Ok(Self { native, marker })
    }
    fn unknown(
        &mut self,
        s: &Scope,
        owner: &[u8],
        occurrence: &[u8],
        protocol: &[u8],
    ) -> Result<records::Identity> {
        self.marker.select();
        let result = unknown_record(s, &mut self.native, owner, occurrence, protocol);
        self.marker
            .final_snapshot(&self.native.diagnostic_values(), Site::BudgetFinal as u64);
        result
    }
}
#[cfg(test)]
impl std::ops::Deref for BudgetTemporary {
    type Target = Budget;
    fn deref(&self) -> &Budget {
        &self.native
    }
}
#[cfg(test)]
impl std::ops::DerefMut for BudgetTemporary {
    fn deref_mut(&mut self) -> &mut Budget {
        &mut self.native
    }
}
#[cfg(test)]
#[path = "i3a_neutral_native_tests.rs"]
mod neutral_native_tests;

#[cfg(test)]
fn unknown_record_temporary(
    s: &Scope,
    temporary: &mut BudgetTemporary,
    owner: &[u8],
    occurrence: &[u8],
    protocol: &[u8],
) -> Result<records::Identity> {
    temporary.unknown(s, owner, occurrence, protocol)
}
