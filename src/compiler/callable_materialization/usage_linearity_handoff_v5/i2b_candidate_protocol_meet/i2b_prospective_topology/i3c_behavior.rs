//! Private completed-behavior transaction over the same retained V5 source.
//! EA-4-C remains the sole final validation/publication boundary.
use super::*;
use crate::compiler::effect_resolution::completed_behavior as kernel;
use kernel::{Backend, Resource as BResource, Source};

#[path = "i3c_behavior_projection.rs"]
mod projection;

#[path = "i3c_publication.rs"]
pub(super) mod publication;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Budgets {
    limits: [usize; 17],
}
impl Default for Budgets {
    fn default() -> Self {
        Self {
            limits: BResource::ALL.map(BResource::default_limit),
        }
    }
}
impl Budgets {
    fn limit(self, r: BResource) -> usize {
        self.limits[r.index()]
    }
}
#[derive(Debug)]
pub(super) struct Budget {
    limits: Budgets,
    counts: [[usize; 17]; 2],
    work: [u64; 2],
    entry_work: u64,
}
impl Budget {
    fn new(limits: Budgets) -> Result<Self> {
        if limits
            .limits
            .iter()
            .zip(Budgets::default().limits)
            .any(|(a, b)| *a > b)
        {
            return Err(Error::Policy);
        }
        Ok(Self {
            limits,
            counts: [[0; 17]; 2],
            work: [0; 2],
            entry_work: 0,
        })
    }
}
struct Store {
    scope: Scope,
    budget: Budget,
}
impl Store {
    // Projection checks the complete prospective population before storage;
    // the shared kernel spends it when constructing the corresponding table.
    fn check_population(&self, r: BResource, n: usize) -> Result<()> {
        let lane = usize::from(self.scope.lane == Lane::I);
        let total = self.budget.counts[lane][r.index()]
            .checked_add(n)
            .ok_or(Error::Overflow)?;
        let limit = self.budget.limits.limit(r);
        if total > limit {
            Err(Error::BehaviorLimit { resource: r, limit })
        } else {
            Ok(())
        }
    }
}
impl<T> kernel::Sequence<T> for Owned<T> {
    type Error = Error;
    fn push(&mut self, value: T) -> Result<()> {
        Owned::push(self, value)
    }
    fn pop(&mut self) -> Result<Option<T>> {
        Owned::pop(self)
    }
}
impl kernel::Bytes for Owned<u8> {
    type Error = Error;
    fn append(&mut self, bytes: &[u8]) -> Result<()> {
        Owned::append(self, bytes)
    }
}
impl Backend for Store {
    type Error = Error;
    type Buffer<T> = Owned<T>;
    type ByteBuffer = Owned<u8>;
    type Digest = StableDigestV1;
    fn buffer<T>(&mut self, n: usize) -> Result<Owned<T>> {
        Owned::with_capacity(&self.scope, n)
    }
    fn bytes(&mut self, n: usize) -> Result<Owned<u8>> {
        Owned::with_capacity(&self.scope, n)
    }
    fn charge(&mut self, r: BResource, n: usize) -> Result<()> {
        let lane = usize::from(self.scope.lane == Lane::I);
        let mut next = self.budget.counts[lane];
        let mut add = |resource: BResource, amount: usize| -> Result<()> {
            let count = next[resource.index()]
                .checked_add(amount)
                .ok_or(Error::Overflow)?;
            let limit = self.budget.limits.limit(resource);
            if count > limit {
                return Err(Error::BehaviorLimit { resource, limit });
            }
            next[resource.index()] = count;
            Ok(())
        };
        add(r, n)?;
        if lane == 1 && r != BResource::ReconstructionWork && r != BResource::AggregateWork {
            add(BResource::ReconstructionWork, n)?;
        }
        if r != BResource::AggregateWork {
            add(BResource::AggregateWork, n)?;
        }
        self.scope.charge(VISIT, n)?;
        self.budget.counts[lane] = next;
        Ok(())
    }
    fn compare(&mut self, a: &[u8], b: &[u8]) -> Result<Ordering> {
        self.scope.compare(a, b)
    }
    fn compare_u32(&mut self, a: u32, b: u32) -> Result<Ordering> {
        self.scope.scalar_cmp(&a, &b)
    }
    fn visit_source(&mut self, n: usize) -> Result<()> {
        self.scope.charge(VISIT, n)
    }
    fn swap<T>(&mut self, values: &mut [T], a: usize, b: usize) -> Result<()> {
        self.scope.charge(WRITE, 2 * size_of::<T>())?;
        values.swap(a, b);
        Ok(())
    }
    fn compare_digest(&mut self, a: &StableDigestV1, b: &StableDigestV1) -> Result<Ordering> {
        self.scope
            .charge(COMPARE, 2 * size_of::<StableDigestV1>())?;
        Ok(a.0.cmp(&b.0))
    }
    fn fingerprint(&mut self, domain: &[u8], bytes: &[u8]) -> Result<StableDigestV1> {
        self.scope.charge(
            READ,
            domain
                .len()
                .checked_add(bytes.len())
                .ok_or(Error::Overflow)?,
        )?;
        Ok(stable_digest(domain, bytes))
    }
}
fn kernel_error(error: kernel::Error<Error>) -> Error {
    match error {
        kernel::Error::Backend(error) => error,
        kernel::Error::Semantic(kernel::SemanticError::Overflow) => Error::Overflow,
        kernel::Error::Semantic(_) => Error::Malformed("EA-4-B completed behavior"),
    }
}

pub(in super::super::super::super::super::super) struct Session {
    predecessor: super::Session,
    projection: projection::Projection,
    completed: kernel::Completion<Store>,
    publication_budget: Option<publication::Budget>,
}
impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivateEa4bSession")
            .field("components", &self.completed.components.len())
            .field("definitions", &self.completed.definitions.len())
            .finish_non_exhaustive()
    }
}
pub(in super::super::super::super::super::super) struct Failure {
    pub predecessor: super::Session,
    pub error: Error,
}
impl std::fmt::Debug for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrivateEa4bFailure")
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}
impl Session {
    pub fn into_finalization(self) -> super::Session {
        self.predecessor
    }
}

fn validate_a(s: &Scope, a: &super::Session) -> Result<()> {
    validate_endpoint(s, &a.predecessor)?;
    let mut allowance = super::Budget::new(Ea4aBudgets::default())?;
    let expected = derive(s, &a.predecessor, true, &mut allowance)?;
    check::check_identity(s, &expected.registry, &a.core.registry)?;
    check::check_identity(s, &expected.inventory, &a.core.inventory)?;
    s.charge(COMPARE, 4 * size_of::<usize>())?;
    if expected.calls != a.core.calls
        || expected.maximal_unknown.len() != a.core.maximal_unknown.len()
    {
        return Err(Error::Malformed("EA-4-B retained disposition populations"));
    }
    for (x, y) in expected
        .maximal_unknown
        .iter()
        .zip(a.core.maximal_unknown.iter())
    {
        check::check_identity(s, x, y)?;
    }
    let retained = transaction_identity(s, &a.predecessor, &a.core)?;
    check::check_identity(s, &retained, &a.identity)?;
    let independent = transaction_identity(s, &a.predecessor, &expected)?;
    check::check_identity(s, &independent, &a.identity)
}

fn same_scalar<T: PartialEq>(s: &Scope, a: &T, b: &T) -> Result<()> {
    s.charge(COMPARE, 2 * size_of::<T>())?;
    if a != b {
        return Err(Error::Malformed("EA-4-B retained scalar"));
    }
    Ok(())
}
fn same_bytes(s: &Scope, a: &[u8], b: &[u8]) -> Result<()> {
    s.equal(a, b, "EA-4-B retained bytes")
}
fn same_source(s: &Scope, a: &projection::Projection, b: &projection::Projection) -> Result<()> {
    a.compare_routing(s, b)?;
    same_scalar(s, &a.vertex_count(), &b.vertex_count())?;
    same_scalar(s, &a.edge_count(), &b.edge_count())?;
    same_scalar(s, &a.profile().version, &b.profile().version)?;
    for (x, y) in a
        .profile()
        .schema_parts
        .iter()
        .zip(b.profile().schema_parts)
    {
        same_bytes(s, x, y)?;
    }
    for i in 0..a.vertex_count() {
        let (x, y) = (a.vertex(i), b.vertex(i));
        same_scalar(s, &x.kind, &y.kind)?;
        same_bytes(s, x.coordinate, y.coordinate)?;
        same_scalar(s, &x.definition.is_some(), &y.definition.is_some())?;
        if let (Some(x), Some(y)) = (x.definition, y.definition) {
            same_bytes(s, x, y)?;
        }
        same_bytes(s, x.refined_summary, y.refined_summary)?;
        same_bytes(s, x.endpoint_outcome, y.endpoint_outcome)?;
        same_scalar(s, &x.completeness, &y.completeness)?;
        same_bytes(s, x.may_failure.known_cases, y.may_failure.known_cases)?;
        same_scalar(
            s,
            &x.may_failure.contains_unknown,
            &y.may_failure.contains_unknown,
        )?;
        let (x, y) = (a.reconstruct_may_failure(i), b.reconstruct_may_failure(i));
        same_bytes(s, x.known_cases, y.known_cases)?;
        same_scalar(s, &x.contains_unknown, &y.contains_unknown)?;
    }
    for i in 0..a.edge_count() {
        let (x, y) = (a.edge(i), b.edge(i));
        same_scalar(s, &x.source, &y.source)?;
        match (x.target, y.target) {
            (kernel::EdgeTarget::Vertex(x), kernel::EdgeTarget::Vertex(y)) => {
                same_scalar(s, &x, &y)?
            }
            (
                kernel::EdgeTarget::OpenProtocol {
                    canonical_protocol: x,
                    disposition: p,
                },
                kernel::EdgeTarget::OpenProtocol {
                    canonical_protocol: y,
                    disposition: q,
                },
            ) => {
                same_bytes(s, x, y)?;
                same_scalar(s, &p, &q)?;
            }
            _ => return Err(Error::Malformed("EA-4-B edge target")),
        }
        same_scalar(s, &x.kind, &y.kind)?;
        same_bytes(s, x.occurrence, y.occurrence)?;
        same_scalar(s, &x.candidate_arm, &y.candidate_arm)?;
        same_scalar(s, &x.callback_path.len(), &y.callback_path.len())?;
        s.charge(
            COMPARE,
            x.callback_path
                .len()
                .checked_add(y.callback_path.len())
                .and_then(|n| n.checked_mul(size_of::<u16>()))
                .ok_or(Error::Overflow)?,
        )?;
        if x.callback_path != y.callback_path {
            return Err(Error::Malformed("EA-4-B callback path"));
        }
    }
    Ok(())
}
fn same_completion(
    s: &Scope,
    a: &kernel::Completion<Store>,
    b: &kernel::Completion<Store>,
) -> Result<()> {
    same_bytes(s, &a.schema, &b.schema)?;
    same_scalar(s, &a.components.len(), &b.components.len())?;
    same_scalar(
        s,
        &a.entry_by_source_vertex.len(),
        &b.entry_by_source_vertex.len(),
    )?;
    same_scalar(s, &a.definitions.len(), &b.definitions.len())?;
    for (x, y) in a
        .entry_by_source_vertex
        .iter()
        .zip(b.entry_by_source_vertex.iter())
    {
        same_scalar(s, &x.component, &y.component)?;
        same_scalar(s, &x.ordinal, &y.ordinal)?;
    }
    for (x, y) in a.components.iter().zip(b.components.iter()) {
        same_bytes(s, &x.canonical, &y.canonical)?;
        same_bytes(s, &x.identity, &y.identity)?;
        same_scalar(s, &x.fingerprint, &y.fingerprint)?;
        same_scalar(
            s,
            &x.external_dependencies.len(),
            &y.external_dependencies.len(),
        )?;
        for (p, q) in x
            .external_dependencies
            .iter()
            .zip(y.external_dependencies.iter())
        {
            same_scalar(s, p, q)?;
        }
        same_scalar(s, &x.members.len(), &y.members.len())?;
        for (p, q) in x.members.iter().zip(y.members.iter()) {
            same_scalar(s, &p.source_vertex, &q.source_vertex)?;
            same_scalar(s, &p.ordinal, &q.ordinal)?;
            same_bytes(s, &p.canonical, &q.canonical)?;
            same_bytes(s, &p.direct_manifest, &q.direct_manifest)?;
            same_scalar(s, &p.references.len(), &q.references.len())?;
            for (m, n) in p.references.iter().zip(q.references.iter()) {
                same_scalar(s, &m.source_edge, &n.source_edge)?;
                same_bytes(s, &m.canonical, &n.canonical)?;
                match (&m.target, &n.target) {
                    (
                        kernel::ReferenceTarget::Internal(x),
                        kernel::ReferenceTarget::Internal(y),
                    ) => same_scalar(s, x, y)?,
                    (kernel::ReferenceTarget::Open(x), kernel::ReferenceTarget::Open(y)) => {
                        same_scalar(s, x, y)?
                    }
                    (
                        kernel::ReferenceTarget::External {
                            component: x,
                            entry: p,
                        },
                        kernel::ReferenceTarget::External {
                            component: y,
                            entry: q,
                        },
                    ) => {
                        same_scalar(s, x, y)?;
                        same_scalar(s, p, q)?;
                    }
                    _ => return Err(Error::Malformed("EA-4-B retained reference")),
                }
            }
        }
    }
    for (x, y) in a.definitions.iter().zip(b.definitions.iter()) {
        same_scalar(s, &x.source_vertex, &y.source_vertex)?;
        same_scalar(s, &x.entry.component, &y.entry.component)?;
        same_scalar(s, &x.entry.ordinal, &y.entry.ordinal)?;
        same_bytes(s, &x.canonical_summary, &y.canonical_summary)?;
        same_bytes(s, &x.behavior_identity, &y.behavior_identity)?;
        same_scalar(s, &x.fingerprint, &y.fingerprint)?;
    }
    Ok(())
}
impl super::Session {
    pub fn complete_behavior(self) -> std::result::Result<Session, Failure> {
        self.complete_behavior_checked(Budgets::default(), |_| Ok(()), |_, _| Ok(()))
    }
    fn complete_behavior_checked(
        mut self,
        limits: Budgets,
        mut checkpoint: impl FnMut(u8) -> Result<()>,
        inspect: impl FnOnce(&mut projection::Projection, &mut kernel::Completion<Store>) -> Result<()>,
    ) -> std::result::Result<Session, Failure> {
        let mut budget = match self.behavior_budget.take() {
            Some(b) if b.limits == limits => b,
            Some(b) => {
                self.behavior_budget = Some(b);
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
            .predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .clone();
        let a_budget = self.predecessor.finalization_budget.as_ref().unwrap();
        let a_spent = a_budget.work[0];
        let entry_remaining = (|| {
            let all = (limits.limit(BResource::AggregateWork) as u64)
                .checked_sub(a_spent)
                .and_then(|v| v.checked_sub(budget.work[0]))
                .ok_or(Error::BehaviorLimit {
                    resource: BResource::AggregateWork,
                    limit: limits.limit(BResource::AggregateWork),
                })?;
            let limit = a_budget
                .limits
                .limit(Resource::IndependentReconstructionWork);
            let independent = (limit as u64)
                .checked_sub(a_budget.work[1])
                .and_then(|v| v.checked_sub(budget.entry_work))
                .ok_or(Error::FinalizationLimit {
                    resource: Resource::IndependentReconstructionWork,
                    limit,
                })?;
            Ok([all, independent])
        })();
        // Entry validates the retained EA-4-A owner under its original independent
        // allowance. Its physical work also consumes the whole EA-4 aggregate.
        // Both counters survive refusal and retry; B's separate reconstruction
        // allowance starts at the completed-behavior derivation below.
        let entry_result = entry_remaining.and_then(|remaining| {
            let window = scope.finalization_window(remaining)?;
            let result = validate_a(&scope.independent(), &self).and_then(|()| checkpoint(0));
            let spent = window.finish();
            budget.work[0] += spent[0];
            budget.entry_work += spent[1];
            result
        });
        if let Err(error) = entry_result {
            self.behavior_budget = Some(budget);
            return Err(Failure {
                predecessor: self,
                error,
            });
        }
        let remaining = (|| {
            let all = (limits.limit(BResource::AggregateWork) as u64)
                .checked_sub(a_spent)
                .and_then(|v| v.checked_sub(budget.work[0]))
                .ok_or(Error::BehaviorLimit {
                    resource: BResource::AggregateWork,
                    limit: limits.limit(BResource::AggregateWork),
                })?;
            let limit = limits.limit(BResource::ReconstructionWork);
            let independent =
                (limit as u64)
                    .checked_sub(budget.work[1])
                    .ok_or(Error::BehaviorLimit {
                        resource: BResource::ReconstructionWork,
                        limit,
                    })?;
            Ok([all, independent])
        })();
        let remaining = match remaining {
            Ok(remaining) => remaining,
            Err(error) => {
                self.behavior_budget = Some(budget);
                return Err(Failure {
                    predecessor: self,
                    error,
                });
            }
        };
        let window = match scope.behavior_window(remaining) {
            Ok(w) => w,
            Err(error) => {
                self.behavior_budget = Some(budget);
                return Err(Failure {
                    predecessor: self,
                    error,
                });
            }
        };
        let mut store = Store {
            scope: scope.clone(),
            budget,
        };
        let result = (|| {
            let independent = scope.independent();
            let mut projection =
                projection::project_checked(&mut store, &self.predecessor, false, &mut |stage| {
                    checkpoint(20 + stage as u8)
                })?;
            checkpoint(1)?;
            let mut completed =
                kernel::complete_with_checkpoint(&projection, &mut store, &mut |stage| {
                    checkpoint(10 + stage as u8)
                })
                .map_err(kernel_error)?;
            inspect(&mut projection, &mut completed)?;
            checkpoint(2)?;
            store.scope = independent.clone();
            let expected_projection =
                projection::project_checked(&mut store, &self.predecessor, true, &mut |stage| {
                    checkpoint(30 + stage as u8)
                })?;
            same_source(&independent, &expected_projection, &projection)?;
            let expected =
                kernel::complete(&expected_projection, &mut store).map_err(kernel_error)?;
            same_completion(&independent, &expected, &completed)?;
            checkpoint(3)?;
            checkpoint(4)?;
            Ok((projection, completed))
        })();
        for (total, spent) in store.budget.work.iter_mut().zip(window.finish()) {
            *total += spent;
        }
        self.behavior_budget = Some(store.budget);
        match result {
            Ok((projection, completed)) => Ok(Session {
                predecessor: self,
                projection,
                completed,
                publication_budget: None,
            }),
            Err(error) => Err(Failure {
                predecessor: self,
                error,
            }),
        }
    }
}

#[cfg(test)]
#[path = "i3c_behavior_tests.rs"]
mod tests;
