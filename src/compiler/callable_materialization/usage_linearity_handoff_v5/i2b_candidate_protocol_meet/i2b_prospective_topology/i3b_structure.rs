//! Actual V5-bound EA-2, in a flat execution-preorder arena per definition.
//! Each row is an owner/path occurrence, never a memoized graph-node result.
//! Calls remain symbolic: intrinsic facts do not summarize a callee.
use super::*;
use crate::compiler::effect_audit::LocalOperationalFacts;
use crate::compiler::effect_structure::{
    CallbackCardinality, OperationalArmIdentity, StructuralRegionKind, TraversalOutcomeKind,
};

const DEFINITION: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_EA2_DEFINITION\0V1";
const STAGE: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_EA2_STAGE\0V1";

#[path = "i3b_resolution.rs"]
pub(super) mod resolution;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CallRole {
    Invocation,
    InitializerEntry,
    ProtocolUse,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Symbolic {
    Structural,
    Call { occurrence: usize, role: CallRole },
    Iteration { iteration: usize },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Link {
    edge: u16,
    record: usize,
}
#[derive(Debug)]
struct Record {
    node: MonoCatId,
    path: Owned<u16>,
    kind: plan::Kind,
    facts: LocalOperationalFacts,
    children: Owned<Link>,
    symbolic: Symbolic,
    _facts_payload: Lease,
}
#[derive(Debug)]
struct Definition {
    definition: DefId,
    root: MonoCatId,
    owner: Owned<u8>,
    records: Owned<Record>,
    identity: records::Identity,
}
#[derive(Debug)]
pub(in super::super) struct StageResult {
    preparation: Preparation,
    definitions: Owned<Definition>,
    identity: records::Identity,
    // Retained across failed EA-3 attempts; retry cannot replenish this stage.
    resolution_scope: Option<Scope>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Construction,
    IndependentCheck,
    Publish,
}
#[derive(Debug)]
pub(in super::super) struct StageFailure {
    pub preparation: Preparation,
    pub phase: Phase,
    pub error: Error,
}
impl StageResult {
    pub fn into_preparation(self) -> Preparation {
        self.preparation
    }
    pub fn accounting(&self) -> Accounting {
        self.preparation.accounting()
    }
    pub fn query_accounting(&self) -> Accounting {
        self.preparation.query_accounting()
    }
}

#[derive(Default, Debug)]
struct Census {
    occurrences: usize,
    paths: usize,
    work: usize,
}
impl Census {
    // Authorize the whole path before allocating it or pushing an Enter task.
    // The same unchanged structural limits apply independently to both lanes.
    fn admit(&mut self, path_len: usize, limits: StructuralOperationalLimits) -> Result<()> {
        let next = Self {
            occurrences: self.occurrences.checked_add(1).ok_or(Error::Overflow)?,
            paths: self.paths.checked_add(path_len).ok_or(Error::Overflow)?,
            work: self.work.checked_add(1).ok_or(Error::Overflow)?,
        };
        // Legacy EA-2 starts a root at depth 1 with an empty path. Thus the
        // deepest admitted path has maximum_depth - 1 ordinals, not 64.
        if path_len.checked_add(1).ok_or(Error::Overflow)? > limits.maximum_depth
            || next.occurrences > limits.maximum_occurrences
            || next.paths > limits.maximum_path_ordinals
            || next.work > limits.maximum_construction_work
        {
            return Err(Error::Malformed("EA-2 structural limit"));
        }
        *self = next;
        Ok(())
    }
}
fn limits_ok(limits: StructuralOperationalLimits) -> Result<()> {
    let max = StructuralOperationalLimits::default();
    if limits.maximum_occurrences > max.maximum_occurrences
        || limits.maximum_depth > max.maximum_depth
        || limits.maximum_path_ordinals > max.maximum_path_ordinals
        || limits.maximum_construction_work > max.maximum_construction_work
    {
        return Err(Error::Policy);
    }
    Ok(())
}
fn child_path(scope: &Scope, path: &[u16], edge: u16) -> Result<Owned<u16>> {
    let mut result =
        Owned::with_capacity(scope, path.len().checked_add(1).ok_or(Error::Overflow)?)?;
    scope.charge(READ, path.len().checked_mul(2).ok_or(Error::Overflow)?)?;
    for &part in path {
        result.push(part)?;
    }
    result.push(edge)?;
    Ok(result)
}
fn index_of<T>(scope: &Scope, rows: &[T], selected: &T) -> Result<usize> {
    for (i, row) in rows.iter().enumerate() {
        scope.charge(LOOKUP, 1)?;
        if std::ptr::eq(row, selected) {
            return Ok(i);
        }
    }
    Err(Error::Malformed("EA-2 foreign borrowed row"))
}
fn symbolic(scope: &Scope, inputs: &Inputs, binding: &Binding<'_>) -> Result<Symbolic> {
    let witness = &inputs.predecessor.candidate.behavior_witness;
    Ok(match binding {
        Binding::Structural => Symbolic::Structural,
        Binding::Call {
            behavior,
            authority,
        } => Symbolic::Call {
            occurrence: index_of(scope, &witness.occurrences, behavior)?,
            role: match authority {
                CallAuthority::Invocation(_) => CallRole::Invocation,
                CallAuthority::InitializerEntry => CallRole::InitializerEntry,
                CallAuthority::ProtocolUse(_) => CallRole::ProtocolUse,
            },
        },
        Binding::Iteration { behavior, .. } => Symbolic::Iteration {
            iteration: index_of(scope, &witness.iterations, behavior)?,
        },
    })
}

struct Task {
    node: MonoCatId,
    path: Owned<u16>,
    parent: Option<(usize, usize)>,
}
fn construct_definition(
    prep: &Preparation,
    definition: DefId,
    root: MonoCatId,
    census: &mut Census,
    limits: StructuralOperationalLimits,
) -> Result<Owned<Record>> {
    let s = &prep.scope;
    let mut todo = Owned::new(s);
    census.admit(0, limits)?;
    todo.push(Task {
        node: root,
        path: Owned::new(s),
        parent: None,
    })?;
    let mut records: Owned<Record> = Owned::new(s);
    while let Some(task) = todo.pop()? {
        let input = prep.inputs.occurrence(definition, &task.path)?;
        if input.node != task.node {
            return Err(Error::Malformed("EA-2 source edge"));
        }
        let payload = Lease::acquire(s, kernel::local_cost())?;
        let facts = prep
            .kernel
            .local(input.value)
            .map_err(|_| Error::Malformed("EA-2 local facts"))?;
        input
            .plan
            .check_composition(input.node, facts.composition)
            .map_err(|_| Error::Malformed("EA-2 composition"))?;
        let index = records.len();
        if let Some((parent, position)) = task.parent {
            s.charge(GRAPH, 1)?;
            records[parent].children[position].record = index;
        }
        let mut children = Owned::with_capacity(s, input.plan.len())?;
        for position in 0..input.plan.len() {
            s.charge(LOOKUP, 1)?;
            let child = input
                .plan
                .at(position)
                .ok_or(Error::Malformed("EA-2 plan child"))?;
            children.push(Link {
                edge: child.edge,
                record: usize::MAX,
            })?;
        }
        for position in (0..input.plan.len()).rev() {
            s.charge(LOOKUP, 1)?;
            let child = input
                .plan
                .at(position)
                .ok_or(Error::Malformed("EA-2 plan child"))?;
            census.admit(
                task.path.len().checked_add(1).ok_or(Error::Overflow)?,
                limits,
            )?;
            // Position is execution order; edge, explicitly supplied by the
            // shared planner, is the path component. Compose is 1 then 0.
            todo.push(Task {
                node: child.node,
                path: child_path(s, &task.path, child.edge)?,
                parent: Some((index, position)),
            })?;
        }
        let symbolic = symbolic(s, &prep.inputs, &input.binding)?;
        records.push(Record {
            node: input.node,
            path: task.path,
            kind: input.plan.kind,
            facts,
            children,
            symbolic,
            _facts_payload: payload,
        })?;
    }
    Ok(records)
}

// Tags are grammar, not a second operational rules table. All values are
// obtained from the shared plan and independently checked against that plan.
fn region(value: StructuralRegionKind) -> u8 {
    match value {
        StructuralRegionKind::Case => 1,
        StructuralRegionKind::Decision => 2,
        StructuralRegionKind::OptionTraversal => 3,
        StructuralRegionKind::VectorTraversal => 4,
    }
}
fn arm(value: OperationalArmIdentity) -> u8 {
    match value {
        OperationalArmIdentity::CaseLeft => 1,
        OperationalArmIdentity::CaseRight => 2,
        OperationalArmIdentity::DecisionTrue => 3,
        OperationalArmIdentity::DecisionFalse => 4,
        OperationalArmIdentity::OptionNone => 5,
        OperationalArmIdentity::OptionSome => 6,
    }
}
fn cardinality(value: CallbackCardinality) -> u8 {
    match value {
        CallbackCardinality::AtMostOnce => 1,
        CallbackCardinality::RepeatZeroOrMore => 2,
    }
}
fn kind(out: &mut Owned<u8>, value: plan::Kind) -> Result<()> {
    match value {
        plan::Kind::Leaf => out.u8(1),
        plan::Kind::Seq => out.u8(2),
        plan::Kind::Choice { region: r, arms } | plan::Kind::Decision { region: r, arms } => {
            out.u8(if matches!(value, plan::Kind::Choice { .. }) {
                3
            } else {
                4
            })?;
            out.u8(region(r))?;
            for a in arms {
                out.u8(arm(a))?;
            }
            Ok(())
        }
        plan::Kind::Call(form) => {
            out.u8(5)?;
            out.u8(match form {
                plan::CallForm::Eval => 1,
                plan::CallForm::Static => 2,
                plan::CallForm::Tail => 3,
            })
        }
        plan::Kind::Traversal(plan::TraversalPlan::Option {
            region: r,
            arms,
            cardinality: c,
        }) => {
            out.u8(6)?;
            out.u8(region(r))?;
            for a in arms {
                out.u8(arm(a))?;
            }
            out.u8(cardinality(c))
        }
        plan::Kind::Traversal(plan::TraversalPlan::Vector {
            region: r,
            outcomes,
            cardinality: c,
            rollback,
            publication,
        }) => {
            out.u8(7)?;
            out.u8(region(r))?;
            for outcome in outcomes {
                out.u8(match outcome {
                    TraversalOutcomeKind::AllocationFailure => 1,
                    TraversalOutcomeKind::AllocationSuccess => 2,
                    TraversalOutcomeKind::CallbackFailure => 3,
                    TraversalOutcomeKind::CallbackSuccess => 4,
                })?;
            }
            out.u8(cardinality(c))?;
            // These are local EA-2 grammar tags for the actual observations.
            for value in [rollback, publication] {
                match value {
                    crate::compiler::effect_audit::ResourceObservation::InitializedPrefixRollback => out.u8(1)?,
                    crate::compiler::effect_audit::ResourceObservation::ResultPublication => out.u8(2)?,
                    _ => return Err(Error::Malformed("EA-2 traversal observation")),
                }
            }
            Ok(())
        }
        plan::Kind::Iterate {
            capture_components, ..
        } => {
            out.u8(8)?;
            out.u16(capture_components)
        }
    }
}

fn definition_identity(
    s: &Scope,
    prep: &Preparation,
    owner: &[u8],
    rows: &[Record],
) -> Result<records::Identity> {
    v1(s, DEFINITION, |out| {
        // No exact-source root, behavior aggregate, envelope, arena ID, usage
        // claim or final-stage root is a parent of these local behavior bytes.
        out.framed(&prep.bounds.bytes)?;
        out.framed(owner)?;
        out.len_field(rows.len())?;
        let witness = &prep.inputs.predecessor.candidate.behavior_witness;
        for row in rows {
            read::<Record>(s)?;
            out.path(&row.path)?;
            kind(out, row.kind)?;
            let _workspace = Lease::acquire(s, kernel::local_cost())?;
            let encoded = prep
                .kernel
                .encode_local(&row.facts)
                .map_err(|_| Error::Malformed("EA-2 local encoding"))?;
            out.framed(&encoded)?;
            out.len_field(row.children.len())?;
            for child in row.children.iter() {
                read::<Link>(s)?;
                out.u16(child.edge)?;
                out.len_field(child.record)?;
            }
            match row.symbolic {
                Symbolic::Structural => out.u8(0)?,
                Symbolic::Call { occurrence, role } => {
                    out.u8(1)?;
                    out.u8(match role {
                        CallRole::Invocation => 1,
                        CallRole::InitializerEntry => 2,
                        CallRole::ProtocolUse => 3,
                    })?;
                    read::<BehaviorCallOccurrenceV1>(s)?;
                    let call = witness
                        .occurrences
                        .get(occurrence)
                        .ok_or(Error::Malformed("EA-2 call index"))?;
                    out.framed(call.source_identity.canonical_bytes())?;
                }
                Symbolic::Iteration { iteration } => {
                    out.u8(2)?;
                    read::<BehaviorIterationV1>(s)?;
                    let iteration = witness
                        .iterations
                        .get(iteration)
                        .ok_or(Error::Malformed("EA-2 iteration index"))?;
                    out.framed(iteration.source_identity.canonical_bytes())?;
                }
            }
        }
        Ok(())
    })
}
fn stage_identity(s: &Scope, prep: &Preparation, defs: &[Definition]) -> Result<records::Identity> {
    v1(s, STAGE, |out| {
        out.framed(&prep.envelope.bytes)?;
        out.len_field(defs.len())?;
        for definition in defs {
            s.charge(VISIT, 1)?;
            out.framed(&definition.identity.bytes)?;
        }
        Ok(())
    })
}

impl Preparation {
    pub fn build(self) -> std::result::Result<StageResult, StageFailure> {
        self.build_checked(StructuralOperationalLimits::default(), |_| Ok(()))
    }
    fn build_checked(
        self,
        limits: StructuralOperationalLimits,
        mut checkpoint: impl FnMut(Phase) -> Result<()>,
    ) -> std::result::Result<StageResult, StageFailure> {
        let mut phase = Phase::Construction;
        let result = (|| {
            limits_ok(limits)?;
            checkpoint(phase)?;
            let s = &self.scope;
            let module = self.inputs.predecessor.candidate.source.module();
            let owners = &self
                .inputs
                .predecessor
                .candidate
                .callable_source
                .core
                .predecessor
                .shadow
                .owners;
            if module.definitions.len() != owners.len() || owners.len() > s.limits().owners {
                return Err(Error::Malformed("EA-2 owner population"));
            }
            let mut definitions = Owned::with_capacity(s, owners.len())?;
            let mut census = Census::default();
            for (&definition, owner) in owners.iter() {
                read::<crate::pcg::module::MonoCatDefinition>(s)?;
                let root = module
                    .definitions
                    .get(definition)
                    .ok_or(Error::Malformed("EA-2 definition"))?
                    .root;
                let rows = construct_definition(&self, definition, root, &mut census, limits)?;
                let identity = definition_identity(s, &self, owner.canonical_bytes(), &rows)?;
                let mut owner_bytes = Owned::new(s);
                owner_bytes.append(owner.canonical_bytes())?;
                definitions.push(Definition {
                    definition,
                    root,
                    owner: owner_bytes,
                    records: rows,
                    identity,
                })?;
            }
            // Canonical complete-byte order; never local DefId or digest order.
            record_sort(s, &mut definitions, |a, b| s.compare(&a.owner, &b.owner))?;
            let identity = stage_identity(s, &self, &definitions)?;
            phase = Phase::IndependentCheck;
            checkpoint(phase)?;
            verify(&self, &definitions, &identity, limits)?;
            {
                let mut ids = Owned::with_capacity(
                    s,
                    definitions.len().checked_add(1).ok_or(Error::Overflow)?,
                )?;
                for definition in definitions.iter() {
                    ids.push(&definition.identity)?;
                }
                ids.push(&identity)?;
                records::check_collisions(s, &ids)?;
            }
            phase = Phase::Publish;
            checkpoint(phase)?;
            Ok((definitions, identity))
        })();
        match result {
            Ok((definitions, identity)) => Ok(StageResult {
                resolution_scope: None,
                preparation: self,
                definitions,
                identity,
            }),
            Err(error) => Err(StageFailure {
                preparation: self,
                phase,
                error,
            }),
        }
    }
}

fn find_row(s: &Scope, rows: &[Record], path: &[u16]) -> Result<usize> {
    let mut found = None;
    for (i, row) in rows.iter().enumerate() {
        read::<Record>(s)?;
        if path_equal(s, &row.path, path)? {
            if found.replace(i).is_some() {
                return Err(Error::Malformed("EA-2 duplicate occurrence"));
            }
        }
    }
    found.ok_or(Error::Malformed("EA-2 missing occurrence"))
}

/// Independent coverage walks source graph edges in their native ordinal
/// order, not the builder's execution-preorder DFS. It proves owner/path/node
/// coverage, exact links, local rules, symbolic bindings and preorder closure;
/// only then does it compare complete re-encoded records and the stage seal.
fn verify(
    prep: &Preparation,
    defs: &[Definition],
    identity: &records::Identity,
    limits: StructuralOperationalLimits,
) -> Result<()> {
    let s = &prep.scope.independent();
    let queries = prep.inputs.scope.independent(); // SAME retained query meter.
    let candidate = &prep.inputs.predecessor.candidate;
    let module = candidate.source.module();
    let owners = &candidate.callable_source.core.predecessor.shadow.owners;
    if defs.len() != owners.len() {
        return Err(Error::Malformed("EA-2 definition coverage"));
    }
    for pair in defs.windows(2) {
        if !s.compare(&pair[0].owner, &pair[1].owner)?.is_lt() {
            return Err(Error::Malformed("EA-2 owner order"));
        }
    }
    let mut census = Census::default();
    let mut calls = Owned::with_capacity(s, candidate.behavior_witness.occurrences.len())?;
    let mut iterations = Owned::with_capacity(s, candidate.behavior_witness.iterations.len())?;
    for _ in candidate.behavior_witness.occurrences.iter() {
        calls.push(false)?;
    }
    for _ in candidate.behavior_witness.iterations.iter() {
        iterations.push(false)?;
    }
    for (&owner_id, owner) in owners.iter() {
        let mut selected = None;
        for definition in defs {
            read::<Definition>(s)?;
            if definition.definition == owner_id {
                if selected.replace(definition).is_some() {
                    return Err(Error::Malformed("EA-2 duplicate owner"));
                }
            }
        }
        let def = selected.ok_or(Error::Malformed("EA-2 missing owner"))?;
        s.equal(&def.owner, owner.canonical_bytes(), "EA-2 owner identity")?;
        read::<crate::pcg::module::MonoCatDefinition>(s)?;
        let root = module
            .definitions
            .get(owner_id)
            .ok_or(Error::Malformed("EA-2 owner root"))?
            .root;
        if root != def.root {
            return Err(Error::Malformed("EA-2 root"));
        }
        let mut todo = Owned::new(s);
        let mut seen = Owned::with_capacity(s, def.records.len())?;
        for _ in def.records.iter() {
            seen.push(false)?;
        }
        census.admit(0, limits)?;
        todo.push((root, Owned::<u16>::new(s)))?;
        let mut cursor = 0;
        while cursor < todo.len() {
            s.charge(GRAPH, 1)?;
            // Move, rather than clone, this task path. The independent queue
            // retains only already-metered empty shells for consumed tasks.
            let (node, path) = std::mem::replace(&mut todo[cursor], (root, Owned::new(s)));
            cursor += 1;
            let index = find_row(s, &def.records, &path)?;
            if seen[index] {
                return Err(Error::Malformed("EA-2 repeated path"));
            }
            seen[index] = true;
            let row = &def.records[index];
            let input = prep.inputs.query(&queries, owner_id, &path)?;
            if input.node != node || row.node != node || row.kind != input.plan.kind {
                return Err(Error::Malformed("EA-2 source row"));
            }
            let _workspace = Lease::acquire(s, kernel::local_cost())?;
            let facts = prep
                .kernel
                .local(input.value)
                .map_err(|_| Error::Malformed("EA-2 independent facts"))?;
            s.charge(
                COMPARE,
                usize::try_from(2 * kernel::local_cost().live).map_err(|_| Error::Overflow)?,
            )?;
            if row.facts != facts {
                return Err(Error::Malformed("EA-2 local facts mismatch"));
            }
            input
                .plan
                .check_composition(node, facts.composition)
                .map_err(|_| Error::Malformed("EA-2 checked composition"))?;
            let expected = symbolic(s, &prep.inputs, &input.binding)?;
            if row.symbolic != expected {
                return Err(Error::Malformed("EA-2 symbolic binding"));
            }
            let slot = match expected {
                Symbolic::Structural => None,
                Symbolic::Call { occurrence, .. } => calls.get_mut(occurrence),
                Symbolic::Iteration { iteration } => iterations.get_mut(iteration),
            };
            if let Some(slot) = slot {
                s.charge(GRAPH, 1)?;
                if std::mem::replace(slot, true) {
                    return Err(Error::Malformed("EA-2 repeated symbolic occurrence"));
                }
            } else if !matches!(expected, Symbolic::Structural) {
                return Err(Error::Malformed("EA-2 symbolic index"));
            }
            if row.children.len() != input.plan.len() {
                return Err(Error::Malformed("EA-2 child count"));
            }
            for (position, link) in row.children.iter().enumerate() {
                read::<Link>(s)?;
                let expected = input
                    .plan
                    .at(position)
                    .ok_or(Error::Malformed("EA-2 checked child"))?;
                let child = def
                    .records
                    .get(link.record)
                    .ok_or(Error::Malformed("EA-2 child index"))?;
                if link.edge != expected.edge || child.node != expected.node {
                    return Err(Error::Malformed("EA-2 child order"));
                }
                if child.path.len() != path.len().checked_add(1).ok_or(Error::Overflow)?
                    || !path_equal(s, &child.path[..path.len()], &path)?
                    || child.path.last() != Some(&link.edge)
                {
                    return Err(Error::Malformed("EA-2 child path"));
                }
            }
            // Independently bounded child visitation, not planner.len() as a
            // premise for how many graph edges the checker may read.
            let upper = match input.value {
                MonoCatNode::CatEval { arguments, .. } => {
                    arguments.len().checked_add(1).ok_or(Error::Overflow)?
                }
                _ => 3,
            };
            s.charge(GRAPH, upper)?;
            s.charge(
                READ,
                upper
                    .checked_mul(size_of::<MonoCatId>())
                    .ok_or(Error::Overflow)?,
            )?;
            let mut edge = 0usize;
            let mut error = Ok(());
            input.value.visit_children(|child| {
                if error.is_err() {
                    return;
                }
                error = (|| {
                    let ordinal = u16::try_from(edge).map_err(|_| Error::Overflow)?;
                    census.admit(path.len().checked_add(1).ok_or(Error::Overflow)?, limits)?;
                    todo.push((child, child_path(s, &path, ordinal)?))?;
                    edge = edge.checked_add(1).ok_or(Error::Overflow)?;
                    Ok(())
                })();
            });
            error?;
            if edge != row.children.len() {
                return Err(Error::Malformed("EA-2 graph coverage"));
            }
        }
        s.charge(VISIT, seen.len())?;
        if seen.iter().any(|v| !*v) {
            return Err(Error::Malformed("EA-2 extra occurrence"));
        }
        // Reverse interval closure proves exactly execution-preorder flattening
        // without recursive traversal or using builder-produced subtree sizes.
        let mut ends = Owned::with_capacity(s, def.records.len())?;
        for _ in def.records.iter() {
            ends.push(0usize)?;
        }
        for i in (0..def.records.len()).rev() {
            s.charge(GRAPH, 1)?;
            let mut next = i.checked_add(1).ok_or(Error::Overflow)?;
            for link in def.records[i].children.iter() {
                read::<Link>(s)?;
                if link.record != next || link.record <= i {
                    return Err(Error::Malformed("EA-2 preorder"));
                }
                next = *ends
                    .get(link.record)
                    .ok_or(Error::Malformed("EA-2 interval"))?;
            }
            ends[i] = next;
        }
        if ends.first() != Some(&def.records.len()) {
            return Err(Error::Malformed("EA-2 root interval"));
        }
        let expected = definition_identity(s, prep, owner.canonical_bytes(), &def.records)?;
        check::check_identity(s, &expected, &def.identity)?;
    }
    s.charge(
        VISIT,
        calls
            .len()
            .checked_add(iterations.len())
            .ok_or(Error::Overflow)?,
    )?;
    if calls.iter().chain(iterations.iter()).any(|v| !*v) {
        return Err(Error::Malformed("EA-2 uncovered behavior"));
    }
    let expected = stage_identity(s, prep, defs)?;
    check::check_identity(s, &expected, identity)
}

#[cfg(test)]
#[path = "i3b_structure_tests.rs"]
mod tests;
