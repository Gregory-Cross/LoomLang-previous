//! Private V5 EA-3A/C. The predecessor remains the checked flat EA-2 owner.
//! Calculation order is not execution order; SCCs come only from accepted V3.
use super::*;
use crate::compiler::effect_audit::{OperationalSccFingerprint, OperationalSummary};
use crate::compiler::effect_resolution as semantics;
use std::cmp::Ordering;

#[path = "i3b_summary.rs"]
mod summary;
use summary::{Entry, MayFail, Value};

#[path = "i3b_control.rs"]
mod control;
#[path = "i3b_endpoint.rs"]
pub(super) mod endpoint;

const COMPONENT: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_RESOLVED_COMPONENT\0V2";
const RESOLVED: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_EA3ACD_STAGE\0V2";

fn v2(
    s: &Scope,
    domain: &'static [u8],
    emit: impl FnOnce(&mut Owned<u8>) -> Result<()>,
) -> Result<records::Identity> {
    records::identity(s, domain, |out| {
        out.u16(2)?;
        emit(out)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Body {
        definition: usize,
        entry: Entry,
        recursive: bool,
        arm: Option<u32>,
    },
    Open {
        dependency: usize,
    },
}
#[derive(Debug)]
struct Row {
    value: Value,
    targets: Owned<Target>,
    control: Option<control::Equation>,
}
#[derive(Debug)]
struct ResolvedDefinition {
    rows: Owned<Option<Row>>,
    may_fail: MayFail,
}
#[derive(Debug)]
struct Product {
    definitions: Owned<Option<ResolvedDefinition>>,
    components: Owned<Option<records::Identity>>,
}
#[derive(Debug)]
pub(in super::super::super) struct Resolved {
    predecessor: StageResult,
    product: Product,
    identity: records::Identity,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ResolutionPhase {
    Construction,
    IndependentCheck,
    Publish,
}
#[derive(Debug)]
pub(in super::super::super) struct ResolutionFailure {
    pub predecessor: StageResult,
    pub error: Error,
    pub phase: ResolutionPhase,
}
impl Resolved {
    pub fn into_ea2(self) -> StageResult {
        self.predecessor
    }
    pub fn accounting(&self) -> Accounting {
        self.predecessor
            .resolution_scope
            .as_ref()
            .unwrap()
            .snapshot()
    }
}

#[derive(Default)]
struct Census {
    expressions: usize,
    members: usize,
    recursive: usize,
    external: usize,
    open: usize,
    work: usize,
    controls: control::Meter,
}
fn bump(value: &mut usize, amount: usize, limit: usize) -> Result<()> {
    let n = value.checked_add(amount).ok_or(Error::Overflow)?;
    if n > limit {
        return Err(Error::Malformed("EA-3 resolution limit"));
    }
    *value = n;
    Ok(())
}
impl Census {
    fn visit(&mut self, s: &Scope) -> Result<()> {
        let limits = semantics::PreparedEa3cResolutionLimits::default();
        bump(
            &mut self.work,
            1,
            if s.lane == Lane::I {
                limits.maximum_validation_work
            } else {
                limits.maximum_aggregate_work
            },
        )?;
        s.charge(VISIT, 1)
    }
    fn expression(&mut self) -> Result<()> {
        bump(
            &mut self.expressions,
            1,
            semantics::RecursiveOperationalResolutionLimits::default().maximum_resolved_expressions,
        )
    }
    fn target(&mut self, target: Target) -> Result<()> {
        let l = semantics::RecursiveOperationalResolutionLimits::default();
        match target {
            Target::Body {
                recursive: true, ..
            } => bump(&mut self.recursive, 1, l.maximum_recursive_references),
            Target::Body { .. } => bump(&mut self.external, 1, l.maximum_external_dependencies),
            Target::Open { .. } => bump(&mut self.open, 1, l.maximum_protocol_dependencies),
        }
    }
}

struct Layout {
    by_owner: Owned<usize>,
    entries: Owned<Entry>,
    controls: Owned<control::Coordinate>,
}
fn layout(s: &Scope, ea2: &StageResult) -> Result<Layout> {
    let p = &ea2.preparation.inputs.predecessor;
    let mut by_owner = Owned::new(s);
    for owner in p.candidate.behavior_witness.owners.iter() {
        let mut selected = None;
        for (i, def) in ea2.definitions.iter().enumerate() {
            s.charge(LOOKUP, 1)?;
            if s.compare(owner.canonical_bytes(), &def.owner)? == Ordering::Equal {
                if selected.replace(i).is_some() {
                    return Err(Error::Malformed("EA-3 duplicate owner"));
                }
            }
        }
        by_owner.push(selected.ok_or(Error::Malformed("EA-3 missing owner"))?)?;
    }
    let mut entries = Owned::with_capacity(s, ea2.definitions.len())?;
    for _ in ea2.definitions.iter() {
        entries.push(Entry {
            component: usize::MAX,
            member: usize::MAX,
        })?;
    }
    for &(owner, component, member) in p.operational.owner_members.iter() {
        read::<(usize, usize, usize)>(s)?;
        let definition = *by_owner
            .get(owner)
            .ok_or(Error::Malformed("EA-3 owner index"))?;
        let slot = entries
            .get_mut(definition)
            .ok_or(Error::Malformed("EA-3 definition index"))?;
        if slot.component != usize::MAX {
            return Err(Error::Malformed("EA-3 repeated membership"));
        }
        let local = p
            .operational
            .records
            .get(component)
            .ok_or(Error::Malformed("EA-3 component"))?;
        if local.members.get(member) != Some(&owner) {
            return Err(Error::Malformed("EA-3 member"));
        }
        *slot = Entry { component, member };
    }
    s.charge(VISIT, entries.len())?;
    if entries.iter().any(|e| e.component == usize::MAX) {
        return Err(Error::Malformed("EA-3 incomplete membership"));
    }
    let mut controls = Owned::new(s);
    let mut meter = control::Meter::default();
    for (definition, d) in ea2.definitions.iter().enumerate() {
        for (row, r) in d.records.iter().enumerate() {
            read::<plan::Kind>(s)?;
            if control::kind(r).is_some() {
                meter.charge(control::Resource::ReservedEquations, 1)?;
                controls.push(control::Coordinate { definition, row })?;
            }
        }
    }
    Ok(Layout {
        by_owner,
        entries,
        controls,
    })
}
fn definition_index(s: &Scope, ea2: &StageResult, owner: &[u8]) -> Result<usize> {
    let mut result = None;
    for (i, d) in ea2.definitions.iter().enumerate() {
        s.charge(LOOKUP, 1)?;
        if s.compare(&d.owner, owner)? == Ordering::Equal {
            if result.replace(i).is_some() {
                return Err(Error::Malformed("EA-3 nonunique target"));
            }
        }
    }
    result.ok_or(Error::Malformed("EA-3 missing target body"))
}

fn targets(
    s: &Scope,
    ea2: &StageResult,
    l: &Layout,
    definition: usize,
    row: &Record,
    independent: bool,
    census: &mut Census,
) -> Result<Owned<Target>> {
    let mut out = Owned::new(s);
    let Symbolic::Call { occurrence, role } = row.symbolic else {
        return Ok(out);
    };
    let p = &ea2.preparation.inputs.predecessor;
    let w = &p.candidate.behavior_witness;
    read::<BehaviorCallOccurrenceV1>(s)?;
    let call = w
        .occurrences
        .get(occurrence)
        .ok_or(Error::Malformed("EA-3 occurrence"))?;
    let entry = l.entries[definition];
    let local = &p.operational.records[entry.component];
    // The builder scans retained behavior. The checker enumerates the accepted
    // component's three distinct relation populations, not the builder's list.
    let mut add_body = |owner: &[u8], arm: Option<u32>, census: &mut Census| -> Result<()> {
        let dest = definition_index(s, ea2, owner)?;
        read::<Entry>(s)?;
        let target = Target::Body {
            definition: dest,
            entry: l.entries[dest],
            recursive: l.entries[dest].component == entry.component,
            arm,
        };
        census.target(target)?;
        out.push(target)
    };
    for pos in 0..if independent {
        local.rows[1].len()
    } else {
        w.direct_relations.len()
    } {
        census.visit(s)?;
        let i = if independent { local.rows[1][pos] } else { pos };
        read::<BehaviorDirectRelationV1>(s)?;
        let relation = w
            .direct_relations
            .get(i)
            .ok_or(Error::Malformed("EA-3 direct index"))?;
        if s.compare(
            relation.occurrence.canonical_bytes(),
            call.source_identity.canonical_bytes(),
        )? == Ordering::Equal
        {
            s.equal(
                relation.source_owner.canonical_bytes(),
                &ea2.definitions[definition].owner,
                "EA-3 direct owner",
            )?;
            add_body(relation.target_owner.canonical_bytes(), None, census)?;
        }
    }
    for pos in 0..if independent {
        local.rows[2].len()
    } else {
        w.candidate_relations.len()
    } {
        census.visit(s)?;
        let i = if independent { local.rows[2][pos] } else { pos };
        read::<BehaviorCandidateRelationV1>(s)?;
        let relation = w
            .candidate_relations
            .get(i)
            .ok_or(Error::Malformed("EA-3 candidate index"))?;
        if s.compare(
            relation.occurrence.canonical_bytes(),
            call.source_identity.canonical_bytes(),
        )? == Ordering::Equal
        {
            s.equal(
                relation.source_owner.canonical_bytes(),
                &ea2.definitions[definition].owner,
                "EA-3 candidate owner",
            )?;
            add_body(
                relation.target_owner.canonical_bytes(),
                Some(relation.ordinal),
                census,
            )?;
        }
    }
    for pos in 0..if independent {
        local.rows[3].len()
    } else {
        w.open_dependencies.len()
    } {
        census.visit(s)?;
        let i = if independent { local.rows[3][pos] } else { pos };
        read::<BehaviorOpenDependencyV1>(s)?;
        let relation = w
            .open_dependencies
            .get(i)
            .ok_or(Error::Malformed("EA-3 open index"))?;
        if s.compare(
            relation.occurrence.canonical_bytes(),
            call.source_identity.canonical_bytes(),
        )? == Ordering::Equal
        {
            s.equal(
                relation.source_owner.canonical_bytes(),
                &ea2.definitions[definition].owner,
                "EA-3 open owner",
            )?;
            let target = Target::Open { dependency: i };
            census.target(target)?;
            out.push(target)?;
        }
    }
    let indirect = matches!(
        call.kind,
        CallableLanguageCallSiteKindV5::OrdinaryIndirectEval
            | CallableLanguageCallSiteKindV5::OptionTraversalCallback
            | CallableLanguageCallSiteKindV5::VectorTraversalCallback
    );
    if indirect {
        if role != CallRole::ProtocolUse || out.is_empty() {
            return Err(Error::Malformed("EA-3 indirect relationship"));
        }
        if !matches!(out.as_ref(), [Target::Open { .. }]) {
            sort(&mut out, |a, b| {
                let arm = |v: &Target| match v {
                    Target::Body { arm: Some(i), .. } => Ok(*i),
                    _ => Err(Error::Malformed("EA-3 mixed alternatives")),
                };
                s.scalar_cmp(&arm(a)?, &arm(b)?)
            })?;
            for (i, target) in out.iter().enumerate() {
                read::<Target>(s)?;
                if !matches!(target,Target::Body{arm:Some(n),..} if *n as usize==i) {
                    return Err(Error::Malformed("EA-3 candidate ordinal"));
                }
            }
        }
    } else if role == CallRole::ProtocolUse
        || !matches!(out.as_ref(), [Target::Body { arm: None, .. }])
    {
        return Err(Error::Malformed("EA-3 exact target relationship"));
    }
    Ok(out)
}

fn get_row(product: &Product, definition: usize, row: usize) -> Result<&Row> {
    product
        .definitions
        .get(definition)
        .and_then(Option::as_ref)
        .and_then(|d| d.rows.get(row))
        .and_then(Option::as_ref)
        .ok_or(Error::Malformed("EA-3 unresolved dependency"))
}
fn evaluate(
    s: &Scope,
    ea2: &StageResult,
    product: &Product,
    rows: &[Option<Row>],
    row: &Record,
    targets: Owned<Target>,
    coordinate: control::Coordinate,
    census: &mut Census,
) -> Result<Row> {
    census.visit(s)?;
    census.expression()?;
    let local = Value::local(s, &row.facts.intrinsic)?;
    let control = control::build(s, ea2, coordinate, &mut census.controls)?;
    let mut parts = Owned::new(s);
    for link in row.children.iter() {
        read::<Link>(s)?;
        let child = rows
            .get(link.record)
            .and_then(Option::as_ref)
            .ok_or(Error::Malformed("EA-3 child calculation order"))?;
        parts.push(&child.value)?;
    }
    let value = match row.kind {
        plan::Kind::Leaf => local,
        plan::Kind::Seq => {
            let mut all = Owned::new(s);
            all.push(&local)?;
            for &part in parts.iter() {
                all.push(part)?;
            }
            Value::combine(s, &all, false)?
        }
        plan::Kind::Choice { .. } => {
            let choice = Value::combine(s, &parts, true)?;
            Value::combine(s, &[&local, &choice], false)?
        }
        plan::Kind::Decision { .. } => {
            let condition = parts.first().ok_or(Error::Malformed("EA-3 condition"))?;
            let choice = Value::combine(s, &parts[1..], true)?;
            Value::combine(s, &[&local, condition, &choice], false)?
        }
        plan::Kind::Call(_) | plan::Kind::Traversal(_) => {
            let mut alternatives = Owned::new(s);
            for &target in targets.iter() {
                if control.is_some() {
                    census
                        .controls
                        .charge(control::Resource::CandidateArms, 1)?;
                    census
                        .controls
                        .charge(control::Resource::CandidateSummaryReferences, 1)?;
                }
                census.visit(s)?;
                census.expression()?;
                read::<Target>(s)?;
                let value = match target {
                    Target::Open { .. } => Value::unknown(s)?,
                    Target::Body {
                        recursive: true,
                        entry,
                        ..
                    } => {
                        let record = &ea2.preparation.inputs.predecessor.operational.records
                            [entry.component];
                        Value::recursive(
                            s,
                            entry,
                            OperationalSccFingerprint(record.record.digest.0),
                        )?
                    }
                    Target::Body { definition, .. } => {
                        Value::combine(s, &[&get_row(product, definition, 0)?.value], false)?
                    }
                };
                alternatives.push(value)?;
            }
            let mut refs = Owned::new(s);
            for value in alternatives.iter() {
                refs.push(value)?;
            }
            let dispatch = matches!(targets.first(), Some(Target::Body { arm: Some(_), .. }));
            let invoked = if control.is_some() {
                Value::dispatch(s, &refs)?
            } else {
                Value::combine(s, &refs, dispatch)?
            };
            let invoked = if let Some(eq) = &control {
                Value::control(s, &invoked, eq.kind(), coordinate, &mut census.controls)?
            } else {
                invoked
            };
            let mut all = Owned::new(s);
            // Vector's allocation intrinsic is inside the typed control frame.
            // A traversal has no structural evaluation children; its input and
            // callback-value evaluation belong to surrounding ordered rows.
            if control.is_none() {
                all.push(&local)?;
            }
            for &part in parts.iter() {
                all.push(part)?;
            }
            all.push(&invoked)?;
            Value::combine(s, &all, false)?
        }
        plan::Kind::Iterate { .. } => {
            let [step] = parts.as_ref() else {
                return Err(Error::Malformed("EA-3D step projection"));
            };
            Value::control(
                s,
                step,
                control::Kind::Iterate,
                coordinate,
                &mut census.controls,
            )?
        }
    };
    Ok(Row {
        value,
        targets,
        control,
    })
}

fn calculate_definition(
    s: &Scope,
    ea2: &StageResult,
    l: &Layout,
    product: &Product,
    definition: usize,
    independent: bool,
    census: &mut Census,
) -> Result<ResolvedDefinition> {
    let input = &ea2.definitions[definition];
    bump(
        &mut census.members,
        1,
        semantics::RecursiveOperationalResolutionLimits::default().maximum_equation_members,
    )?;
    let mut rows = Owned::with_capacity(s, input.records.len())?;
    for _ in input.records.iter() {
        rows.push(None)?;
    }
    if independent {
        // Explicit child-link postorder, independent of the builder's reverse
        // flat schedule. Neither walk changes the stored semantic child order.
        let mut stack = Owned::new(s);
        stack.push((0usize, false))?;
        while let Some((index, exit)) = stack.pop()? {
            census.visit(s)?;
            let row = input
                .records
                .get(index)
                .ok_or(Error::Malformed("EA-3 checker row"))?;
            if !exit {
                stack.push((index, true))?;
                for link in row.children.iter().rev() {
                    read::<Link>(s)?;
                    stack.push((link.record, false))?;
                }
            } else {
                if rows[index].is_some() {
                    return Err(Error::Malformed("EA-3 checker duplicate"));
                }
                let targets = targets(s, ea2, l, definition, row, true, census)?;
                rows[index] = Some(evaluate(
                    s,
                    ea2,
                    product,
                    &rows,
                    row,
                    targets,
                    control::Coordinate {
                        definition,
                        row: index,
                    },
                    census,
                )?);
            }
        }
    } else {
        for index in (0..input.records.len()).rev() {
            let row = &input.records[index];
            let targets = targets(s, ea2, l, definition, row, false, census)?;
            rows[index] = Some(evaluate(
                s,
                ea2,
                product,
                &rows,
                row,
                targets,
                control::Coordinate {
                    definition,
                    row: index,
                },
                census,
            )?);
        }
    }
    let mut may_fail = MayFail::default();
    // Include every structurally possible prefix/suffix before EA-3E. Never
    // use the recursive marker's empty body as the callee's failure index.
    for (source, row) in input.records.iter().zip(rows.iter()) {
        census.visit(s)?;
        may_fail.join(MayFail::local(
            s,
            &source.facts.intrinsic.failure.ordered_failures,
        )?);
        let row = row
            .as_ref()
            .ok_or(Error::Malformed("EA-3 missing calculated row"))?;
        for &target in row.targets.iter() {
            read::<Target>(s)?;
            match target {
                Target::Open { .. } => may_fail.unknown = true,
                Target::Body {
                    recursive: false,
                    definition,
                    ..
                } => {
                    read::<MayFail>(s)?;
                    may_fail.join(
                        product.definitions[definition]
                            .as_ref()
                            .ok_or(Error::Malformed("EA-3 external failure index"))?
                            .may_fail,
                    );
                }
                _ => (),
            }
        }
    }
    Ok(ResolvedDefinition { rows, may_fail })
}

fn close_failures(
    s: &Scope,
    ea2: &StageResult,
    l: &Layout,
    product: &mut Product,
    component: usize,
    census: &mut Census,
) -> Result<()> {
    let members = &ea2.preparation.inputs.predecessor.operational.records[component].members;
    let mut previous = Owned::with_capacity(s, members.len())?;
    loop {
        previous.truncate(0);
        for &owner in members.iter() {
            read::<usize>(s)?;
            previous.push(
                product.definitions[l.by_owner[owner]]
                    .as_ref()
                    .ok_or(Error::Malformed("EA-3 equation body"))?
                    .may_fail,
            )?;
        }
        let mut changed = false;
        for &owner in members.iter() {
            let def = product.definitions[l.by_owner[owner]]
                .as_mut()
                .ok_or(Error::Malformed("EA-3 equation body"))?;
            for row in def.rows.iter() {
                census.visit(s)?;
                for &target in row
                    .as_ref()
                    .ok_or(Error::Malformed("EA-3 equation row"))?
                    .targets
                    .iter()
                {
                    census.visit(s)?;
                    read::<Target>(s)?;
                    if let Target::Body {
                        recursive: true,
                        entry,
                        ..
                    } = target
                    {
                        if entry.component != component {
                            return Err(Error::Malformed("EA-3 foreign recursive equation"));
                        }
                        read::<MayFail>(s)?;
                        changed |= def.may_fail.join(
                            *previous
                                .get(entry.member)
                                .ok_or(Error::Malformed("EA-3 recursive member"))?,
                        );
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

// Close only finite requirement sets, never unfold recursive summaries. This
// also carries nested control requirements through recursive members/wrappers.
fn close_requirements(
    s: &Scope,
    ea2: &StageResult,
    l: &Layout,
    product: &mut Product,
    component: usize,
    census: &mut Census,
) -> Result<()> {
    loop {
        let mut changed = false;
        for &owner in ea2.preparation.inputs.predecessor.operational.records[component]
            .members
            .iter()
        {
            let d = l.by_owner[owner];
            for r in (0..ea2.definitions[d].records.len()).rev() {
                census.visit(s)?;
                let row = get_row(product, d, r)?;
                let mut entries = Owned::new(s);
                let mut controls = Owned::new(s);
                let mut unknown = row.value.unknown;
                let mut dependencies = Owned::new(s);
                dependencies.push(&row.value)?;
                for link in ea2.definitions[d].records[r].children.iter() {
                    read::<Link>(s)?;
                    dependencies.push(&get_row(product, d, link.record)?.value)?;
                }
                for target in row.targets.iter() {
                    read::<Target>(s)?;
                    if let Target::Body { definition, .. } = target {
                        dependencies.push(&get_row(product, *definition, 0)?.value)?;
                    }
                }
                for value in dependencies.iter() {
                    unknown |= value.unknown;
                    for &entry in value.entries.iter() {
                        census
                            .controls
                            .charge(control::Resource::CompletenessRequirements, 1)?;
                        read::<Entry>(s)?;
                        entries.push(entry)?;
                    }
                    for &c in value.controls.iter() {
                        census
                            .controls
                            .charge(control::Resource::CompletenessRequirements, 1)?;
                        read::<control::Coordinate>(s)?;
                        controls.push(c)?;
                    }
                }
                summary::normalize(s, &mut entries)?;
                summary::normalize(s, &mut controls)?;
                let differs = entries.len() != row.value.entries.len()
                    || controls.len() != row.value.controls.len()
                    || unknown != row.value.unknown;
                drop(dependencies);
                if differs {
                    let value = &mut product.definitions[d].as_mut().unwrap().rows[r]
                        .as_mut()
                        .unwrap()
                        .value;
                    value.entries = entries;
                    value.controls = controls;
                    value.unknown = unknown;
                    changed = true;
                }
            }
        }
        if !changed {
            return Ok(());
        }
    }
}

fn encode_entry(s: &Scope, ea2: &StageResult, out: &mut Owned<u8>, entry: Entry) -> Result<()> {
    s.charge(LOOKUP, 1)?;
    let record = ea2
        .preparation
        .inputs
        .predecessor
        .operational
        .records
        .get(entry.component)
        .ok_or(Error::Malformed("EA-3 equation component"))?;
    if entry.member >= record.members.len() {
        return Err(Error::Malformed("EA-3 equation member"));
    }
    out.framed(&record.record.bytes)?;
    out.len_field(entry.member)
}
fn component_identity(
    s: &Scope,
    ea2: &StageResult,
    l: &Layout,
    product: &Product,
    component: usize,
) -> Result<records::Identity> {
    let p = &ea2.preparation.inputs.predecessor;
    let local = &p.operational.records[component];
    v2(s, COMPONENT, |out| {
        out.framed(&ea2.preparation.bounds.bytes)?;
        out.framed(&local.record.bytes)?;
        out.len_field(local.members.len())?;
        for &owner in local.members.iter() {
            read::<usize>(s)?;
            let index = l.by_owner[owner];
            let def = product.definitions[index]
                .as_ref()
                .ok_or(Error::Malformed("EA-3 local definition"))?;
            out.framed(&ea2.definitions[index].identity.bytes)?;
            out.len_field(def.rows.len())?;
            for (row_index, row) in def.rows.iter().enumerate() {
                let row = row.as_ref().ok_or(Error::Malformed("EA-3 local row"))?;
                match &row.control {
                    None => out.u8(0)?,
                    Some(eq) => {
                        out.u8(1)?;
                        control::encode(
                            s,
                            ea2,
                            out,
                            control::Coordinate {
                                definition: index,
                                row: row_index,
                            },
                            eq,
                        )?;
                    }
                }
                out.len_field(row.targets.len())?;
                for &target in row.targets.iter() {
                    read::<Target>(s)?;
                    match target {
                        Target::Body {
                            definition,
                            entry,
                            recursive,
                            arm,
                        } => {
                            if l.entries.get(definition) != Some(&entry)
                                || recursive != (entry.component == component)
                            {
                                return Err(Error::Malformed("EA-3 encoded target"));
                            }
                            match arm {
                                None => out.u8(0)?,
                                Some(n) => {
                                    out.u8(1)?;
                                    out.u32(n)?;
                                }
                            }
                            if recursive {
                                out.u8(1)?;
                                out.len_field(entry.member)?;
                            } else {
                                out.u8(2)?;
                                out.framed(
                                    &product.components[entry.component]
                                        .as_ref()
                                        .ok_or(Error::Malformed("EA-3 callee-first order"))?
                                        .bytes,
                                )?;
                                out.len_field(entry.member)?;
                            }
                        }
                        Target::Open { dependency } => {
                            out.u8(2)?;
                            let open = p
                                .candidate
                                .behavior_witness
                                .open_dependencies
                                .get(dependency)
                                .ok_or(Error::Malformed("EA-3 encoded open"))?;
                            out.framed(open.source_identity.canonical_bytes())?;
                        }
                    }
                }
                let encoded = row.value.encode(s)?;
                out.framed(&encoded)?;
                out.u8(u8::from(row.value.unknown))?;
                // Sort complete local equation/member keys, never aggregate ranks.
                let mut entries = Owned::new(s);
                for &entry in row.value.entries.iter() {
                    read::<Entry>(s)?;
                    let mut bytes = Owned::new(s);
                    encode_entry(s, ea2, &mut bytes, entry)?;
                    entries.push(bytes)?;
                }
                sort(&mut entries, |a, b| s.compare(a, b))?;
                out.len_field(entries.len())?;
                for bytes in entries.iter() {
                    out.framed(bytes)?;
                }
                let mut controls = Owned::new(s);
                for &c in row.value.controls.iter() {
                    read::<control::Coordinate>(s)?;
                    let mut bytes = Owned::new(s);
                    control::coordinate(s, ea2, &mut bytes, c)?;
                    controls.push(bytes)?;
                }
                sort(&mut controls, |a, b| s.compare(a, b))?;
                out.len_field(controls.len())?;
                for bytes in controls.iter() {
                    out.framed(bytes)?;
                }
            }
            out.u8(def.may_fail.bits)?;
            out.u8(u8::from(def.may_fail.unknown))?;
        }
        Ok(())
    })
}

fn construct(s: &Scope, ea2: &StageResult, independent: bool) -> Result<Product> {
    let l = layout(s, ea2)?;
    let mut result = Product {
        definitions: Owned::new(s),
        components: Owned::new(s),
    };
    for _ in ea2.definitions.iter() {
        result.definitions.push(None)?;
    }
    let p = &ea2.preparation.inputs.predecessor;
    for _ in p.operational.records.iter() {
        result.components.push(None)?;
    }
    let mut census = Census::default();
    census
        .controls
        .charge(control::Resource::ReservedEquations, l.controls.len())?;
    for &component in p.operational.order.iter() {
        census.visit(s)?;
        read::<usize>(s)?;
        if result
            .components
            .get(component)
            .ok_or(Error::Malformed("EA-3 SCC order"))?
            .is_some()
        {
            return Err(Error::Malformed("EA-3 repeated SCC"));
        }
        let local = &p.operational.records[component];
        for &owner in local.members.iter() {
            read::<usize>(s)?;
            let definition = l.by_owner[owner];
            if result.definitions[definition].is_some() {
                return Err(Error::Malformed("EA-3 repeated definition"));
            }
            result.definitions[definition] = Some(calculate_definition(
                s,
                ea2,
                &l,
                &result,
                definition,
                independent,
                &mut census,
            )?);
        }
        close_failures(s, ea2, &l, &mut result, component, &mut census)?;
        close_requirements(s, ea2, &l, &mut result, component, &mut census)?;
        result.components[component] = Some(component_identity(s, ea2, &l, &result, component)?);
    }
    s.charge(
        VISIT,
        result
            .definitions
            .len()
            .checked_add(result.components.len())
            .ok_or(Error::Overflow)?,
    )?;
    if result.definitions.iter().any(Option::is_none)
        || result.components.iter().any(Option::is_none)
    {
        return Err(Error::Malformed("EA-3 incomplete result"));
    }
    for &c in l.controls.iter() {
        read::<control::Coordinate>(s)?;
        if get_row(&result, c.definition, c.row)?.control.is_none() {
            return Err(Error::Malformed("EA-3D unfilled reservation"));
        }
    }
    Ok(result)
}
fn stage_identity(s: &Scope, ea2: &StageResult, result: &Product) -> Result<records::Identity> {
    let mut components = Owned::new(s);
    for c in result.components.iter() {
        components.push(
            c.as_ref()
                .ok_or(Error::Malformed("EA-3 missing component"))?,
        )?;
    }
    sort(&mut components, |a, b| s.compare(&a.bytes, &b.bytes))?;
    records::check_collisions(s, &components)?;
    v2(s, RESOLVED, |out| {
        out.framed(&ea2.identity.bytes)?;
        out.len_field(components.len())?;
        for component in components.iter() {
            out.framed(&component.bytes)?;
        }
        Ok(())
    })
}

fn independently_check(s: &Scope, ea2: &StageResult, actual: &Product) -> Result<()> {
    let expected = construct(s, ea2, true)?;
    if actual.definitions.len() != expected.definitions.len()
        || actual.components.len() != expected.components.len()
    {
        return Err(Error::Malformed("EA-3 result populations"));
    }
    let l = layout(s, ea2)?;
    for (index, (a, e)) in actual
        .definitions
        .iter()
        .zip(expected.definitions.iter())
        .enumerate()
    {
        let a = a
            .as_ref()
            .ok_or(Error::Malformed("EA-3 missing actual definition"))?;
        let e = e.as_ref().unwrap();
        if a.rows.len() != e.rows.len()
            || s.scalar_cmp(&a.may_fail, &e.may_fail)? != Ordering::Equal
        {
            return Err(Error::Malformed("EA-3 failure closure"));
        }
        for (a, e) in a.rows.iter().zip(e.rows.iter()) {
            let a = a
                .as_ref()
                .ok_or(Error::Malformed("EA-3 missing actual row"))?;
            let e = e.as_ref().unwrap();
            control::equal(s, &a.control, &e.control)?;
            s.charge(
                COMPARE,
                a.targets
                    .len()
                    .checked_add(e.targets.len())
                    .and_then(|n| n.checked_mul(size_of::<Target>()))
                    .ok_or(Error::Overflow)?,
            )?;
            if a.targets.as_ref() != e.targets.as_ref() {
                return Err(Error::Malformed("EA-3 target mismatch"));
            }
        }
        // Re-encoding below checks all summaries and completeness fields, not
        // only the already-stored component identity.
        let _ = index;
    }
    for &component in ea2.preparation.inputs.predecessor.operational.order.iter() {
        let reencoded = component_identity(s, ea2, &l, actual, component)?;
        check::check_identity(
            s,
            &reencoded,
            actual.components[component]
                .as_ref()
                .ok_or(Error::Malformed("EA-3 missing actual component"))?,
        )?;
        check::check_identity(
            s,
            expected.components[component].as_ref().unwrap(),
            &reencoded,
        )?;
    }
    Ok(())
}

impl StageResult {
    pub fn resolve(self, limits: Limits) -> std::result::Result<Resolved, ResolutionFailure> {
        self.resolve_checked(limits, |_| Ok(()))
    }
    fn resolve_checked(
        mut self,
        limits: Limits,
        mut checkpoint: impl FnMut(ResolutionPhase) -> Result<()>,
    ) -> std::result::Result<Resolved, ResolutionFailure> {
        let mut phase = ResolutionPhase::Construction;
        let result = (|| {
            if let Some(scope) = &self.resolution_scope {
                if scope.limits() != limits {
                    return Err(Error::Policy);
                }
            } else {
                self.resolution_scope = Some(Scope::new(limits)?);
            }
            let s = self.resolution_scope.as_ref().unwrap();
            let product = construct(s, &self, false)?;
            checkpoint(phase)?;
            phase = ResolutionPhase::IndependentCheck;
            let independent = s.independent();
            independently_check(&independent, &self, &product)?;
            checkpoint(phase)?;
            phase = ResolutionPhase::Publish;
            let identity = stage_identity(s, &self, &product)?;
            let expected = stage_identity(&independent, &self, &product)?;
            check::check_identity(&independent, &expected, &identity)?;
            checkpoint(phase)?;
            Ok((product, identity))
        })();
        match result {
            Ok((product, identity)) => Ok(Resolved {
                predecessor: self,
                product,
                identity,
            }),
            Err(error) => Err(ResolutionFailure {
                predecessor: self,
                error,
                phase,
            }),
        }
    }
}

#[cfg(test)]
#[path = "i3b_resolution_tests.rs"]
mod tests;
