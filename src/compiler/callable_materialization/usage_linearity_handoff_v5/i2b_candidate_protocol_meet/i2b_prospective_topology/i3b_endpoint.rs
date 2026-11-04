//! Production V1: checked conservative endpoints, no positive witness entrance.
//! The complete D owner is retained. This is not EA-4 or a public typestate.
use super::*;
use crate::compiler::effect_audit::{OrderedFailureExpr, RecoverableFailureIdentity, Totality};
use rules::Resource as R;
use semantics::endpoint_rules as rules;

#[path = "i3c_finalization.rs"]
pub(super) mod finalization;

const STAGE: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_EA3E_STAGE\0V2";
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Fact {
    // false is Unknown, never a positive unreachable/noncontinuing fact.
    may_execute: bool,
    may_continue: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Outcome {
    tag: u8,
    fact: Fact,
    normal: bool,
}
#[derive(Debug)]
struct RowView {
    fact: Fact,
    // Entry after all ordered call inputs, distinct from whole-row entry.
    invocation: Option<Fact>,
    outcomes: Owned<Outcome>,
    value: Value,
}
#[derive(Debug)]
struct DefinitionView {
    rows: Owned<RowView>,
    may_fail: MayFail,
    ordered_failures: Owned<RecoverableFailureIdentity>,
    unknown_outcome: bool,
}
#[derive(Debug)]
struct Overlay {
    profile: Owned<u8>,
    definitions: Owned<DefinitionView>,
    uses: records::Identity,
    readiness: Readiness,
    construction_work: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Readiness {
    // definitions, controls, reachability facts, continuation facts, outcomes,
    // refined summaries, may-failure
    // indexes; witnesses, conclusions, support, proof nodes/edges; explicit
    // declarations/uses, applicable pending and inapplicable uses.
    populations: [usize; 16],
}
fn readiness(s: &Scope, overlay: &Overlay) -> Result<Readiness> {
    let mut r = Readiness::default();
    r.populations[0] = overlay.definitions.len();
    r.populations[5] = overlay.definitions.len();
    r.populations[6] = overlay.definitions.len();
    for def in overlay.definitions.iter() {
        let n = def
            .ordered_failures
            .len()
            .checked_add(1)
            .and_then(|n| n.checked_add(usize::from(def.unknown_outcome)))
            .ok_or(Error::Overflow)?;
        r.populations[4] = r.populations[4].checked_add(n).ok_or(Error::Overflow)?;
        for row in def.rows.iter() {
            read::<Fact>(s)?;
            read::<Option<Fact>>(s)?;
            r.populations[1] = r.populations[1]
                .checked_add(usize::from(!row.outcomes.is_empty()))
                .ok_or(Error::Overflow)?;
            r.populations[2] = r.populations[2]
                .checked_add(1)
                .and_then(|n| n.checked_add(usize::from(row.invocation.is_some())))
                .and_then(|n| n.checked_add(row.outcomes.len()))
                .ok_or(Error::Overflow)?;
            r.populations[3] = r.populations[2];
            r.populations[4] = r.populations[4]
                .checked_add(row.outcomes.len())
                .ok_or(Error::Overflow)?;
        }
    }
    Ok(r)
}
#[derive(Debug)]
pub(in super::super::super::super) struct Endpoint {
    predecessor: Resolved,
    overlay: Overlay,
    identity: records::Identity,
    // Aggregate EA-3E meter work for each construction through applicability.
    // Different fixed-point schedules may spend different work. Neither this
    // nor overlay.construction_work participates in semantic identity. The
    // owning Scope separately retains all work, including identity checking.
    independent_construction_work: usize,
    // A failed EA-4 attempt retains spent stage quotas as well as Scope work.
    finalization_budget: Option<finalization::Budget>,
}
#[derive(Debug)]
pub(in super::super::super::super) struct Failure {
    pub predecessor: Resolved,
    pub error: Error,
}
impl Endpoint {
    pub fn into_resolved(self) -> Resolved {
        self.predecessor
    }
    pub fn accounting(&self) -> Accounting {
        self.predecessor.accounting()
    }
}
struct Meter {
    counts: [usize; 21],
    #[cfg(test)]
    row_visits: usize,
    #[cfg(test)]
    limit_override: Option<(R, usize)>,
}
impl Meter {
    fn new() -> Self {
        Self {
            counts: [0; 21],
            #[cfg(test)]
            row_visits: 0,
            #[cfg(test)]
            limit_override: None,
        }
    }
    #[cfg(test)]
    fn with_limit(resource: R, limit: usize) -> Self {
        Self {
            limit_override: Some((resource, limit)),
            ..Self::new()
        }
    }
    fn visit_row(&mut self, s: &Scope) -> Result<()> {
        self.charge(s, R::FixedPointQueueOperations, 1)?;
        #[cfg(test)]
        {
            self.row_visits += 1;
        }
        Ok(())
    }
    fn charge(&mut self, s: &Scope, r: R, n: usize) -> Result<()> {
        let slot = r as usize;
        let limit = rules::limit(r);
        #[cfg(test)]
        let limit = self
            .limit_override
            .filter(|(resource, _)| *resource == r)
            .map_or(limit, |(_, limit)| limit);
        let next = self.counts[slot].checked_add(n).ok_or(Error::Overflow)?;
        if next > limit {
            return Err(Error::EndpointLimit { resource: r, limit });
        }
        self.counts[slot] = next;
        if r != R::AggregateWork {
            self.charge(s, R::AggregateWork, n)?;
        } else {
            s.charge(VISIT, n)?;
        }
        Ok(())
    }
}
fn profile(s: &Scope) -> Result<Owned<u8>> {
    let n = rules::production_profile_capacity();
    // Fixed schema encoder grows geometrically; creation, independent rebuild,
    // comparison and destruction fit eight copies, charged before allocation.
    let cap = n.checked_mul(8).ok_or(Error::Overflow)?;
    let _lease = Lease::acquire(
        s,
        kernel::Cost {
            work: [cap as u64, cap as u64, cap as u64, 32, 0, 0, 32],
            live: cap as u64,
        },
    )?;
    let bytes = rules::production_profile();
    if bytes.len() != n || !rules::valid_production_profile(&bytes) {
        return Err(Error::Malformed("EA-3E production profile"));
    }
    let mut result = Owned::new(s);
    result.append(&bytes)?;
    Ok(result)
}
fn definition_order(s: &Scope, ea2: &StageResult) -> Result<Owned<usize>> {
    let mut order = Owned::new(s);
    for i in 0..ea2.definitions.len() {
        order.push(i)?;
    }
    sort(&mut order, |a, b| {
        s.compare(&ea2.definitions[*a].owner, &ea2.definitions[*b].owner)
    })?;
    Ok(order)
}

// Reconstruct the declaration domain from the sealed selected profile, then
// enumerate actual uses (including already-complete known callees). No claim
// exists in this private profile, hence no explicit use or obligation exists.
fn applicability(
    s: &Scope,
    resolved: &Resolved,
    independent: bool,
    meter: &mut Meter,
) -> Result<records::Identity> {
    let ea2 = &resolved.predecessor;
    let p = &ea2.preparation;
    let expected = bounds(s, &p.kernel)?;
    check::check_identity(s, &expected, &p.bounds)?;
    if p.inputs.rejected_explicit {
        return Err(Error::Malformed("EA-3E explicit input"));
    }
    let l = layout(s, ea2)?;
    let mut census = Census::default();
    let order = definition_order(s, ea2)?;
    v1(s, b"LOOM\0EFFECT_AUDIT\0V5_ABSENT_BOUND_USES\0V1", |out| {
        out.framed(&p.bounds.bytes)?;
        out.len_field(ea2.definitions.len())?;
        for &d in order.iter() {
            let def = &ea2.definitions[d];
            out.framed(&def.identity.bytes)?;
            out.len_field(def.records.len())?;
            for (r, row) in def.records.iter().enumerate() {
                meter.charge(s, R::ReconstructionWork, 1)?;
                if let Symbolic::Call { .. } = row.symbolic {
                    let actual = targets(s, ea2, &l, d, row, independent, &mut census)?;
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
                        return Err(Error::Malformed("EA-3E use domain"));
                    }
                    out.len_field(actual.len())?;
                    for target in actual.iter() {
                        read::<Target>(s)?;
                        out.u8(u8::from(matches!(target, Target::Open { .. })))?;
                    }
                } else {
                    out.len_field(0)?;
                }
            }
        }
        // Declarations, explicit uses, decisions, pending, inapplicable: empty
        // by the checked absence profile, not by filtering a pending list.
        for _ in 0..5 {
            out.len_field(0)?;
        }
        Ok(())
    })
}
fn failures(
    s: &Scope,
    expr: &OrderedFailureExpr,
    meter: &mut Meter,
) -> Result<Owned<RecoverableFailureIdentity>> {
    let mut result = Owned::new(s);
    let mut todo = Owned::new(s);
    meter.charge(s, R::EndpointOutcomeConstruction, 1)?;
    todo.push(expr)?;
    while let Some(expr) = todo.pop()? {
        read::<OrderedFailureExpr>(s)?;
        match expr {
            OrderedFailureExpr::Case(c) => {
                meter.charge(s, R::EndpointOutcomeConstruction, 1)?;
                result.push(*c)?;
            }
            OrderedFailureExpr::PrioritizedCases(cs) => {
                meter.charge(s, R::EndpointOutcomeConstruction, cs.len())?;
                for c in cs.iter() {
                    read::<RecoverableFailureIdentity>(s)?;
                    result.push(*c)?;
                }
            }
            OrderedFailureExpr::Seq(cs) | OrderedFailureExpr::Choice(cs) => {
                meter.charge(s, R::EndpointOutcomeConstruction, cs.len())?;
                for c in cs.iter().rev() {
                    todo.push(c)?;
                }
            }
            OrderedFailureExpr::Repeat(c) | OrderedFailureExpr::RecursiveScc { body: c, .. } => {
                meter.charge(s, R::EndpointOutcomeConstruction, 1)?;
                todo.push(c.as_ref())?
            }
            OrderedFailureExpr::Empty | OrderedFailureExpr::UnknownOrdered => (),
        }
    }
    Ok(result)
}
fn construct(s: &Scope, resolved: &Resolved, independent: bool) -> Result<Overlay> {
    construct_metered(s, resolved, independent, &mut Meter::new())
}

// Flat relation populations, once per row in each construction/checking lane.
// GeneratedSupportHyperedges and PropagationProofWork are absent: the sealed
// production profile has no positive witnesses, support DAG or selected proofs.
// Repeated conservative relation/operand visits use FixedPointQueueOperations.
// No V4 relation table is rebuilt. Call arguments have sequential predecessor
// semantics; each target arm (including Open) is an invocation relation. The
// retained finite callable requirements are the equation references opened by
// identity_gate, counted at each row that retains them, without unfolding SCCs.
fn relations(s: &Scope, record: &Record, source: &Row, meter: &mut Meter) -> Result<()> {
    // The post-input invocation is another endpoint, including zero-input calls.
    let predecessor_edges = record
        .children
        .len()
        .checked_add(usize::from(matches!(record.kind, plan::Kind::Call(_))))
        .ok_or(Error::Overflow)?;
    meter.charge(s, R::PredecessorEdges, predecessor_edges)?;
    meter.charge(
        s,
        R::SequenceRelations,
        usize::from(
            matches!(record.kind, plan::Kind::Seq)
                || matches!(record.kind, plan::Kind::Call(_)) && !record.children.is_empty(),
        ),
    )?;
    meter.charge(
        s,
        R::RegionArmRelations,
        usize::from(matches!(
            record.kind,
            plan::Kind::Choice { .. } | plan::Kind::Decision { .. }
        )),
    )?;
    meter.charge(s, R::InvocationRelations, source.targets.len())?;
    meter.charge(s, R::CallableEquationReferences, source.value.entries.len())?;
    meter.charge(
        s,
        R::ControlRelations,
        usize::from(source.control.is_some()),
    )
}

// A fact is queued only on its initial seed or its single false -> true move.
// Each construction owns its reverse index, counters and queue. No index from
// the actual lane is trusted by the independently reconstructed lane.
#[derive(Clone, Copy)]
struct WorkFact {
    value: bool,
    first: Option<usize>,
}
#[derive(Clone, Copy)]
struct WorkRule {
    output: usize,
    remaining: u8,
}
#[derive(Clone, Copy)]
struct WorkUse {
    rule: usize,
    next: Option<usize>,
}
struct Worklist {
    facts: Owned<WorkFact>,
    rules: Owned<WorkRule>,
    uses: Owned<WorkUse>,
    queue: Owned<usize>,
}
fn work_push<T>(s: &Scope, values: &mut Owned<T>, value: T) -> Result<()> {
    s.charge(WRITE, size_of::<T>())?;
    values.push(value)
}
impl Worklist {
    fn new(s: &Scope) -> Self {
        Self {
            facts: Owned::new(s),
            rules: Owned::new(s),
            uses: Owned::new(s),
            queue: Owned::new(s),
        }
    }
    fn fact(&mut self, s: &Scope, value: bool) -> Result<()> {
        work_push(s, &mut self.facts, WorkFact { value, first: None })
    }
    fn rule(
        &mut self,
        s: &Scope,
        meter: &mut Meter,
        inputs: &[usize],
        output: usize,
    ) -> Result<()> {
        // Every source transfer is a constant, unary implication, or binary
        // conjunction. Wide Choice/target ORs are separate unary rules, so no
        // event rescans a wide operand list. Sequential prefixes use the
        // preceding child's existing execute/continue pair.
        if inputs.len() > 2 || output >= self.facts.len() {
            return Err(Error::Malformed("EA-3E worklist rule"));
        }
        meter.charge(s, R::FixedPointQueueOperations, 1)?;
        let rule = self.rules.len();
        work_push(
            s,
            &mut self.rules,
            WorkRule {
                output,
                remaining: inputs.len() as u8,
            },
        )?;
        for &input in inputs {
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            read::<WorkFact>(s)?;
            let fact = self
                .facts
                .get(input)
                .ok_or(Error::Malformed("EA-3E worklist input"))?;
            let next = fact.first;
            let index = self.uses.len();
            work_push(s, &mut self.uses, WorkUse { rule, next })?;
            s.charge(WRITE, size_of::<Option<usize>>())?;
            self.facts[input].first = Some(index);
        }
        Ok(())
    }
    fn enable(&mut self, s: &Scope, meter: &mut Meter, output: usize) -> Result<()> {
        read::<WorkFact>(s)?;
        if !self.facts[output].value {
            meter.charge(s, R::FactRefinements, 1)?;
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            s.charge(WRITE, size_of::<bool>())?;
            work_push(s, &mut self.queue, output)?;
            self.facts[output].value = true;
        }
        Ok(())
    }
    fn run(&mut self, s: &Scope, meter: &mut Meter, independent: bool) -> Result<()> {
        // Seed EVERY initially true bit, including control continuations and
        // roots. Existing true bits still have downstream obligations.
        for index in 0..self.facts.len() {
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            read::<WorkFact>(s)?;
            if self.facts[index].value {
                meter.charge(s, R::FixedPointQueueOperations, 1)?;
                work_push(s, &mut self.queue, index)?;
            }
        }
        for index in 0..self.rules.len() {
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            read::<WorkRule>(s)?;
            if self.rules[index].remaining == 0 {
                self.enable(s, meter, self.rules[index].output)?;
            }
        }
        let mut head = 0;
        while if independent {
            !self.queue.is_empty()
        } else {
            head < self.queue.len()
        } {
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            let input = if independent {
                // LIFO is a deliberately different schedule; Owned::pop charges GRAPH.
                self.queue
                    .pop()?
                    .ok_or(Error::Malformed("EA-3E empty worklist"))?
            } else {
                s.charge(GRAPH, 1)?;
                read::<usize>(s)?;
                let input = self.queue[head];
                head = head.checked_add(1).ok_or(Error::Overflow)?;
                input
            };
            read::<WorkFact>(s)?;
            let mut cursor = self.facts[input].first;
            while let Some(index) = cursor {
                meter.charge(s, R::FixedPointQueueOperations, 1)?;
                read::<WorkUse>(s)?;
                let usage = self.uses[index];
                read::<WorkRule>(s)?;
                let rule = self.rules[usage.rule];
                let remaining = rule
                    .remaining
                    .checked_sub(1)
                    .ok_or(Error::Malformed("EA-3E duplicate worklist event"))?;
                s.charge(WRITE, size_of::<u8>())?;
                self.rules[usage.rule].remaining = remaining;
                if remaining == 0 {
                    self.enable(s, meter, rule.output)?;
                }
                cursor = usage.next;
            }
        }
        Ok(())
    }
}
fn worklist_coordinate(s: &Scope, offsets: &[usize], d: usize, r: usize) -> Result<usize> {
    s.charge(READ, 2 * size_of::<usize>())?;
    let start = *offsets
        .get(d)
        .ok_or(Error::Malformed("EA-3E worklist definition"))?;
    let end = *offsets
        .get(d.checked_add(1).ok_or(Error::Overflow)?)
        .ok_or(Error::Malformed("EA-3E worklist definition"))?;
    let row = start.checked_add(r).ok_or(Error::Overflow)?;
    if row >= end {
        return Err(Error::Malformed("EA-3E worklist row"));
    }
    row.checked_mul(4).ok_or(Error::Overflow)
}
fn fixed_point(
    s: &Scope,
    resolved: &Resolved,
    definitions: &mut [DefinitionView],
    independent: bool,
    meter: &mut Meter,
) -> Result<()> {
    let mut offsets = Owned::new(s);
    let mut count = 0usize;
    for def in definitions.iter() {
        meter.charge(s, R::FixedPointQueueOperations, 1)?;
        work_push(s, &mut offsets, count)?;
        count = count.checked_add(def.rows.len()).ok_or(Error::Overflow)?;
    }
    work_push(s, &mut offsets, count)?;
    // Four dense bit slots per row. Non-call invocation slots remain false and
    // have no rules; keeping them makes indexing constant time and checked.
    count.checked_mul(4).ok_or(Error::Overflow)?;
    let mut work = Worklist::new(s);
    for def in definitions.iter() {
        for row in def.rows.iter() {
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            read::<Fact>(s)?;
            read::<Option<Fact>>(s)?;
            work.fact(s, row.fact.may_execute)?;
            work.fact(s, row.fact.may_continue)?;
            let invocation = row.invocation.unwrap_or_default();
            work.fact(s, invocation.may_execute)?;
            work.fact(s, invocation.may_continue)?;
        }
    }
    // Read the retained source exactly once. No recursion or repeated source
    // sweep is needed, even for cycles, high fan-in, or an unreachable subtree.
    for (d, def) in resolved.predecessor.definitions.iter().enumerate() {
        for (r, record) in def.records.iter().enumerate() {
            meter.visit_row(s)?;
            let row = worklist_coordinate(s, &offsets, d, r)?;
            let source = get_row(&resolved.product, d, r)?;
            match record.kind {
                plan::Kind::Leaf | plan::Kind::Traversal(_) | plan::Kind::Iterate { .. } => {
                    work.rule(s, meter, &[], row + 1)?
                }
                plan::Kind::Seq => {
                    if let Some(last) = record.children.last() {
                        read::<Link>(s)?;
                        work.rule(
                            s,
                            meter,
                            &[worklist_coordinate(s, &offsets, d, last.record)? + 1],
                            row + 1,
                        )?;
                    } else {
                        work.rule(s, meter, &[], row + 1)?;
                    }
                }
                plan::Kind::Choice { .. } | plan::Kind::Decision { .. } => {
                    let skip = usize::from(matches!(record.kind, plan::Kind::Decision { .. }));
                    for child in record.children.iter().skip(skip) {
                        meter.charge(s, R::FixedPointQueueOperations, 1)?;
                        read::<Link>(s)?;
                        work.rule(
                            s,
                            meter,
                            &[worklist_coordinate(s, &offsets, d, child.record)? + 1],
                            row + 1,
                        )?;
                    }
                }
                plan::Kind::Call(_) => {
                    for target in source.targets.iter() {
                        meter.charge(s, R::FixedPointQueueOperations, 1)?;
                        read::<Target>(s)?;
                        if let Target::Body { definition, .. } = target {
                            let input = worklist_coordinate(s, &offsets, *definition, 0)? + 1;
                            work.rule(s, meter, &[input], row + 1)?;
                            // Invocation continuation is the transfer result,
                            // not a copy of a possibly initially seeded row bit.
                            work.rule(s, meter, &[input], row + 3)?;
                        }
                    }
                }
            }
            for (ordinal, link) in record.children.iter().enumerate() {
                meter.charge(s, R::FixedPointQueueOperations, 1)?;
                read::<Link>(s)?;
                let sequential = matches!(record.kind, plan::Kind::Seq | plan::Kind::Call(_));
                let decision = matches!(record.kind, plan::Kind::Decision { .. });
                let output = worklist_coordinate(s, &offsets, d, link.record)?;
                if (sequential || decision) && ordinal > 0 {
                    read::<Link>(s)?;
                    let predecessor = if sequential { ordinal - 1 } else { 0 };
                    let input =
                        worklist_coordinate(s, &offsets, d, record.children[predecessor].record)?;
                    work.rule(s, meter, &[input, input + 1], output)?;
                } else {
                    work.rule(s, meter, &[row], output)?;
                }
            }
            if matches!(record.kind, plan::Kind::Call(_)) {
                meter.charge(s, R::FixedPointQueueOperations, 1)?;
                read::<Option<Fact>>(s)?;
                if definitions[d].rows[r].invocation.is_none() {
                    return Err(Error::Malformed("EA-3E missing invocation phase"));
                }
                if let Some(last) = record.children.last() {
                    read::<Link>(s)?;
                    let input = worklist_coordinate(s, &offsets, d, last.record)?;
                    work.rule(s, meter, &[input, input + 1], row + 2)?;
                } else {
                    work.rule(s, meter, &[row], row + 2)?;
                }
            }
        }
    }
    work.run(s, meter, independent)?;
    for (d, def) in definitions.iter_mut().enumerate() {
        for (r, row) in def.rows.iter_mut().enumerate() {
            meter.charge(s, R::FixedPointQueueOperations, 1)?;
            let base = worklist_coordinate(s, &offsets, d, r)?;
            s.charge(READ, 4 * size_of::<WorkFact>())?;
            s.charge(WRITE, size_of::<Fact>() + size_of::<Option<Fact>>())?;
            row.fact = Fact {
                may_execute: work.facts[base].value,
                may_continue: work.facts[base + 1].value,
            };
            if row.invocation.is_some() {
                row.invocation = Some(Fact {
                    may_execute: work.facts[base + 2].value,
                    may_continue: work.facts[base + 3].value,
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
fn fixed_point_sweep(
    s: &Scope,
    resolved: &Resolved,
    definitions: &mut [DefinitionView],
    independent: bool,
    meter: &mut Meter,
) -> Result<()> {
    let ea2 = &resolved.predecessor;
    // Each bit moves once from Unknown to May. Reverse scan is a separately
    // scheduled checker; neither schedule is a proof of termination of Loom.
    loop {
        let mut changed = false;
        for offset in 0..definitions.len() {
            let d = if independent {
                definitions.len() - 1 - offset
            } else {
                offset
            };
            for offset in 0..definitions[d].rows.len() {
                let r = if independent {
                    definitions[d].rows.len() - 1 - offset
                } else {
                    offset
                };
                meter.visit_row(s)?;
                let record = &ea2.definitions[d].records[r];
                let source = get_row(&resolved.product, d, r)?;
                let fact = definitions[d].rows[r].fact;
                let continuation = match record.kind {
                    plan::Kind::Leaf | plan::Kind::Traversal(_) | plan::Kind::Iterate { .. } => {
                        true
                    }
                    plan::Kind::Seq => {
                        meter.charge(
                            s,
                            R::FixedPointQueueOperations,
                            usize::from(!record.children.is_empty()),
                        )?;
                        record
                            .children
                            .last()
                            .map_or(true, |x| definitions[d].rows[x.record].fact.may_continue)
                    }
                    plan::Kind::Choice { .. } | plan::Kind::Decision { .. } => {
                        let skip = usize::from(matches!(record.kind, plan::Kind::Decision { .. }));
                        // Cover the full operand range before a possibly short-circuiting scan.
                        meter.charge(
                            s,
                            R::FixedPointQueueOperations,
                            record.children.len().saturating_sub(skip),
                        )?;
                        rules::choice(record.children.iter().skip(skip).map(|c| {
                            if definitions[d].rows[c.record].fact.may_continue {
                                rules::Continuation::May
                            } else {
                                rules::Continuation::Unknown
                            }
                        })) == rules::Choice::May
                    }
                    plan::Kind::Call(_) => {
                        meter.charge(s, R::FixedPointQueueOperations, source.targets.len())?;
                        rules::choice(source.targets.iter().map(|t| match t {
                            Target::Body { definition, .. }
                                if definitions[*definition].rows[0].fact.may_continue =>
                            {
                                rules::Continuation::May
                            }
                            _ => rules::Continuation::Unknown,
                        })) == rules::Choice::May
                    }
                };
                if continuation && !fact.may_continue {
                    meter.charge(s, R::FactRefinements, 1)?;
                    definitions[d].rows[r].fact.may_continue = true;
                    changed = true;
                }
                let mut predecessor = fact;
                // Repeated propagation is work, not another relation population.
                meter.charge(s, R::FixedPointQueueOperations, record.children.len())?;
                for (ordinal, link) in record.children.iter().enumerate() {
                    read::<Link>(s)?;
                    let sequential = matches!(record.kind, plan::Kind::Seq | plan::Kind::Call(_));
                    let decision = matches!(record.kind, plan::Kind::Decision { .. });
                    let prefix = if sequential {
                        predecessor
                    } else if decision && ordinal > 0 {
                        definitions[d].rows[record.children[0].record].fact
                    } else {
                        fact
                    };
                    let may = rules::predecessor(
                        prefix.may_execute,
                        prefix.may_continue,
                        (sequential && ordinal > 0) || (decision && ordinal > 0),
                    );
                    if may && !definitions[d].rows[link.record].fact.may_execute {
                        meter.charge(s, R::FactRefinements, 1)?;
                        definitions[d].rows[link.record].fact.may_execute = true;
                        changed = true;
                    }
                    predecessor = definitions[d].rows[link.record].fact;
                }
                if matches!(record.kind, plan::Kind::Call(_)) {
                    // This owning fixed point retains the post-input phase; the
                    // migration adapter must never manufacture it from row facts.
                    meter.charge(s, R::FixedPointQueueOperations, 1)?;
                    read::<Option<Fact>>(s)?;
                    let previous = definitions[d].rows[r]
                        .invocation
                        .ok_or(Error::Malformed("EA-3E missing invocation phase"))?;
                    let entry = if record.children.is_empty() {
                        fact.may_execute
                    } else {
                        rules::predecessor(predecessor.may_execute, predecessor.may_continue, true)
                    };
                    let next = Fact {
                        may_execute: previous.may_execute || entry,
                        may_continue: previous.may_continue || continuation,
                    };
                    let refinements = usize::from(next.may_execute != previous.may_execute)
                        + usize::from(next.may_continue != previous.may_continue);
                    meter.charge(s, R::FactRefinements, refinements)?;
                    if refinements != 0 {
                        definitions[d].rows[r].invocation = Some(next);
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

fn construct_metered(
    s: &Scope,
    resolved: &Resolved,
    independent: bool,
    meter: &mut Meter,
) -> Result<Overlay> {
    let profile = profile(s)?;
    let ea2 = &resolved.predecessor;
    let mut definitions = Owned::new(s);
    for (d, def) in ea2.definitions.iter().enumerate() {
        let mut rows = Owned::new(s);
        for (r, record) in def.records.iter().enumerate() {
            meter.charge(s, R::CoordinateInventory, 1)?;
            meter.charge(s, R::EndpointCoordinates, 1)?;
            let source = get_row(&resolved.product, d, r)?;
            relations(s, record, source, meter)?;
            for resource in [
                R::EffectProjection,
                R::FailureProjection,
                R::ResourceProjection,
            ] {
                meter.charge(s, resource, source.value.projection_work()?)?;
            }
            meter.charge(
                s,
                R::CompletenessProjection,
                source
                    .value
                    .entries
                    .len()
                    .checked_add(source.value.controls.len())
                    .ok_or(Error::Overflow)?,
            )?;
            meter.charge(s, R::TotalityProjection, 1)?;
            let value = Value::combine(s, &[&source.value], false)?;
            let invocation = if matches!(record.kind, plan::Kind::Call(_)) {
                meter.charge(s, R::CoordinateInventory, 1)?;
                meter.charge(s, R::EndpointCoordinates, 1)?;
                Some(Fact::default())
            } else {
                None
            };
            rows.push(RowView {
                invocation,
                fact: Fact {
                    may_execute: r == 0,
                    may_continue: matches!(record.kind, plan::Kind::Leaf)
                        | source.control.is_some(),
                },
                outcomes: Owned::new(s),
                value,
            })?;
        }
        let root = &get_row(&resolved.product, d, 0)?.value.summary;
        let ordered_failures = failures(s, &root.failure.ordered_failures, meter)?;
        meter.charge(s, R::MayFailureProjection, 1)?;
        definitions.push(DefinitionView {
            rows,
            may_fail: resolved.product.definitions[d].as_ref().unwrap().may_fail,
            ordered_failures,
            unknown_outcome: root.failure.totality == Totality::Unknown,
        })?;
    }
    fixed_point(s, resolved, &mut definitions, independent, meter)?;
    for (d, def) in definitions.iter_mut().enumerate() {
        for (r, row) in def.rows.iter_mut().enumerate() {
            if let Some(eq) = &get_row(&resolved.product, d, r)?.control {
                for &tag in rules::control_outcomes(eq.kind()) {
                    meter.charge(s, R::EndpointCoordinates, 1)?;
                    meter.charge(s, R::EndpointOutcomeConstruction, 1)?;
                    row.outcomes.push(Outcome {
                        tag,
                        fact: Fact {
                            may_execute: row.fact.may_execute,
                            may_continue: rules::normal_control_continuation(tag),
                        },
                        normal: rules::normal_control_outcome(tag),
                    })?;
                }
            }
        }
    }
    let uses = applicability(s, resolved, independent, meter)?;
    let mut result = Overlay {
        profile,
        definitions,
        uses,
        readiness: Readiness::default(),
        construction_work: meter.counts[R::AggregateWork as usize],
    };
    result.readiness = readiness(s, &result)?;
    identity_gate(s, resolved, &result)?;
    Ok(result)
}

fn identity_gate(s: &Scope, resolved: &Resolved, overlay: &Overlay) -> Result<()> {
    if overlay.construction_work > rules::limit(R::AggregateWork) {
        return Err(Error::EndpointLimit {
            resource: R::AggregateWork,
            limit: rules::limit(R::AggregateWork),
        });
    }
    s.charge(COMPARE, 2 * size_of::<Readiness>())?;
    if readiness(s, overlay)? != overlay.readiness {
        return Err(Error::Malformed("EA-3E readiness populations"));
    }
    let expected_profile = profile(s)?;
    s.equal(&expected_profile, &overlay.profile, "EA-3E foreign profile")?;
    if overlay.definitions.len() != resolved.product.definitions.len() {
        return Err(Error::Malformed("EA-3E population"));
    }
    for (d, def) in overlay.definitions.iter().enumerate() {
        let old = resolved.product.definitions[d].as_ref().unwrap();
        if def.rows.len() != old.rows.len()
            || s.scalar_cmp(&def.may_fail, &old.may_fail)? != Ordering::Equal
        {
            return Err(Error::Malformed("EA-3E failure drift"));
        }
        for (r, row) in def.rows.iter().enumerate() {
            read::<Option<Fact>>(s)?;
            let is_call = matches!(
                resolved.predecessor.definitions[d].records[r].kind,
                plan::Kind::Call(_)
            );
            if s.scalar_cmp(&row.invocation.is_some(), &is_call)? != Ordering::Equal {
                return Err(Error::Malformed("EA-3E invocation phase population"));
            }
            let old = &old.rows[r].as_ref().unwrap().value;
            s.equal(
                &row.value.encode(s)?,
                &old.encode(s)?,
                "EA-3E semantic drift",
            )?;
            s.charge(
                COMPARE,
                row.value
                    .entries
                    .len()
                    .checked_add(old.entries.len())
                    .and_then(|n| n.checked_mul(size_of::<Entry>()))
                    .ok_or(Error::Overflow)?,
            )?;
            s.charge(
                COMPARE,
                row.value
                    .controls
                    .len()
                    .checked_add(old.controls.len())
                    .and_then(|n| n.checked_mul(size_of::<control::Coordinate>()))
                    .ok_or(Error::Overflow)?,
            )?;
            if row.value.unknown != old.unknown
                || row.value.entries.as_ref() != old.entries.as_ref()
                || row.value.controls.as_ref() != old.controls.as_ref()
            {
                return Err(Error::Malformed("EA-3E completeness drift"));
            }
            // Readiness opens every actual requirement, not just a Complete bit.
            for &entry in row.value.entries.iter() {
                let mut bytes = Owned::new(s);
                encode_entry(s, &resolved.predecessor, &mut bytes, entry)?;
            }
            for c in row.value.controls.iter() {
                read::<control::Coordinate>(s)?;
                if get_row(&resolved.product, c.definition, c.row)?
                    .control
                    .is_none()
                {
                    return Err(Error::Malformed("EA-3E unready control"));
                }
            }
        }
    }
    Ok(())
}
fn identity(s: &Scope, resolved: &Resolved, overlay: &Overlay) -> Result<records::Identity> {
    let order = definition_order(s, &resolved.predecessor)?;
    v1(s, STAGE, |out| {
        out.framed(&resolved.identity.bytes)?;
        out.framed(&overlay.profile)?;
        out.framed(&overlay.uses.bytes)?;
        for n in overlay.readiness.populations {
            out.len_field(n)?;
        }
        out.len_field(overlay.definitions.len())?;
        for &d in order.iter() {
            let def = &overlay.definitions[d];
            out.framed(&resolved.predecessor.definitions[d].owner)?;
            out.len_field(def.rows.len())?;
            for (r, row) in def.rows.iter().enumerate() {
                let source = &resolved.predecessor.definitions[d].records[r];
                out.len_field(source.path.len())?;
                for edge in source.path.iter() {
                    read::<u16>(s)?;
                    out.u16(*edge)?;
                }
                out.u8(u8::from(row.fact.may_execute))?;
                out.u8(u8::from(row.fact.may_continue))?;
                read::<Option<Fact>>(s)?;
                match row.invocation {
                    None => out.u8(0)?,
                    Some(phase) => {
                        out.u8(1)?;
                        out.u8(u8::from(phase.may_execute))?;
                        out.u8(u8::from(phase.may_continue))?;
                    }
                }
                out.len_field(row.outcomes.len())?;
                for o in row.outcomes.iter() {
                    read::<Outcome>(s)?;
                    out.u8(o.tag)?;
                    out.u8(u8::from(o.fact.may_execute))?;
                    out.u8(u8::from(o.fact.may_continue))?;
                    out.u8(u8::from(o.normal))?;
                }
                out.framed(&row.value.encode(s)?)?;
            }
            out.u8(def.may_fail.bits)?;
            out.u8(u8::from(def.may_fail.unknown))?;
            out.u8(1)?; // retained possible normal-return endpoint, not proof
            out.len_field(def.ordered_failures.len())?;
            for case in def.ordered_failures.iter() {
                read::<RecoverableFailureIdentity>(s)?;
                out.u8(match case {
                    RecoverableFailureIdentity::IntegerOverflow => 1,
                    RecoverableFailureIdentity::IntegerDivisionByZero => 2,
                    RecoverableFailureIdentity::InvalidBounds => 3,
                    RecoverableFailureIdentity::AllocationFailure => 4,
                })?;
            }
            out.u8(u8::from(def.unknown_outcome))?;
        }
        Ok(())
    })
}
impl Resolved {
    pub fn refine(self) -> std::result::Result<Endpoint, Failure> {
        self.refine_checked(|_| Ok(()))
    }
    fn refine_checked(
        self,
        mut checkpoint: impl FnMut(u8) -> Result<()>,
    ) -> std::result::Result<Endpoint, Failure> {
        let result = (|| {
            let s = self.predecessor.resolution_scope.as_ref().unwrap();
            let overlay = construct(s, &self, false)?;
            checkpoint(0)?;
            let independent = s.independent();
            identity_gate(&independent, &self, &overlay)?;
            let expected = construct(&independent, &self, true)?;
            checkpoint(1)?;
            let actual_identity = identity(s, &self, &overlay)?;
            let expected_identity = identity(&independent, &self, &expected)?;
            check::check_identity(&independent, &expected_identity, &actual_identity)?;
            checkpoint(2)?;
            Ok((overlay, actual_identity, expected.construction_work))
        })();
        match result {
            Ok((overlay, identity, independent_construction_work)) => Ok(Endpoint {
                predecessor: self,
                overlay,
                identity,
                independent_construction_work,
                finalization_budget: None,
            }),
            Err(error) => Err(Failure {
                predecessor: self,
                error,
            }),
        }
    }
}

#[cfg(test)]
#[path = "i3b_endpoint_tests.rs"]
mod tests;
