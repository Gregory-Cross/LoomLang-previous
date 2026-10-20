//! Sequence custody over the retained private SSA, before executable lowering.
//!
//! This is deliberately a sequence-only report. Callable environment reference
//! counting, physical captures and emitted failure edges still require their own
//! consumers. It cannot manufacture OwnershipValidatedLirModule or an EA/UL token.
use super::monomorphic_graph::PrivateDefinitionKind;
use super::semantic::SemanticType;
use super::transport::{
    PrivateFunction, PrivateOperation as Op, PrivateTerminator as Term, PrivateTransport,
    PrivateTransportProgram, PrivateValueId as ValueId, PrivateValueOrigin,
};
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId, PrivateP0S1Operation as P};
use anyhow::{Result, anyhow, bail, ensure};
use std::collections::{BTreeMap, BTreeSet};

/// Explicit caller-selected analysis capacity; no production default changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceAnalysisLimits {
    pub(crate) path_states: usize,
    pub(crate) steps: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PrivateSequenceOrigin {
    Parameter(Vec<u16>),
    Published { instruction: u32, field: Vec<u16> },
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PrivateSequenceRoot {
    pub(crate) definition: DefId,
    pub(crate) origin: PrivateSequenceOrigin,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PrivateSequenceTicket {
    pub(crate) root: PrivateSequenceRoot,
    pub(crate) generation: u32,
    /// An explicit p0_field loan may be read but never consumed or exported.
    pub(crate) loan: Option<u32>,
}
type Fields = BTreeMap<Vec<u16>, PrivateSequenceTicket>;
type Live = BTreeMap<PrivateSequenceRoot, u32>;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PrivateSequenceLoan {
    pub(crate) root: PrivateSequenceRoot,
    pub(crate) generation: u32,
    pub(crate) instruction: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceOwnerLocation {
    pub(crate) value: ValueId,
    pub(crate) field: Vec<u16>,
    pub(crate) representation: u32,
    pub(crate) component: u32,
    pub(crate) byte_offset: u32,
}
type Locations = BTreeMap<PrivateSequenceRoot, PrivateSequenceOwnerLocation>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceCall {
    pub(crate) stage: u32,
    /// Actual source-flow candidates, not a search by display name or signature.
    pub(crate) targets: BTreeSet<DefId>,
    pub(crate) contracts: Vec<Box<[u8]>>,
    /// Callee packing paths map to the exact caller roots transferred at entry.
    /// The hidden environment contributes no sequence owner in this S1 subset.
    pub(crate) inputs: BTreeMap<DefId, Fields>,
    /// Every possible normal exit of every actual target is retained. A returned
    /// parameter remains distinguishable from a callee allocation or call result.
    pub(crate) returns: Vec<PrivateSequenceCallReturn>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceCallReturn {
    pub(crate) definition: DefId,
    pub(crate) exit_path: Vec<u32>,
    pub(crate) fields: Fields,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceStep {
    pub(crate) definition: DefId,
    pub(crate) path: Vec<u32>,
    pub(crate) block: u32,
    pub(crate) instruction: u32,
    pub(crate) before: Live,
    pub(crate) active_loans: BTreeSet<PrivateSequenceLoan>,
    pub(crate) started_loans: BTreeSet<PrivateSequenceLoan>,
    pub(crate) ended_loans: BTreeSet<PrivateSequenceLoan>,
    pub(crate) consumed: BTreeSet<PrivateSequenceRoot>,
    pub(crate) calls: Vec<PrivateSequenceCall>,
    /// Caller custody if an operation refuses before ownership commitment.
    pub(crate) failure_before_commit: Live,
    /// Caller cleanup after a call/drop/take commitment but before publication.
    /// A callee separately discharges its admitted input on committed failure.
    pub(crate) failure_after_commit: Live,
    pub(crate) after: Live,
    pub(crate) before_locations: Locations,
    pub(crate) committed_locations: Locations,
    pub(crate) after_locations: Locations,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceExit {
    pub(crate) definition: DefId,
    pub(crate) path: Vec<u32>,
    pub(crate) block: u32,
    pub(crate) returned: Fields,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceControlBoundary {
    pub(crate) definition: DefId,
    pub(crate) path: Vec<u32>,
    pub(crate) block: u32,
    /// Obligations at the real terminator, before any transfer to a successor
    /// or normal return. Physical fuel/status edges must consume this later.
    pub(crate) live: Live,
    pub(crate) locations: Locations,
    pub(crate) active_loans: BTreeSet<PrivateSequenceLoan>,
}
/// L1 path-level loop transfer log (G02): one record per analysis path that
/// reaches a transfer into a loop header. The entry moves the complete loop
/// state into the header parameter; each backedge re-establishes the same
/// slots, loan-free, with nothing else live. It is not the canonical
/// per-occurrence `LoopBackedgeUsagePlan` (no source-occurrence identity, no
/// exit-edge records, several records per physical edge are possible); the
/// emitter's check uses it many-to-one, by (header, slot) and source edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceLoopEdge {
    pub(crate) definition: DefId,
    pub(crate) path: Vec<u32>,
    /// The block whose terminator transfers into the header.
    pub(crate) block: u32,
    pub(crate) header: u32,
    pub(crate) backedge: bool,
    /// Owner slots carried by the transfer, before the entry's custody move.
    pub(crate) carried: Fields,
    pub(crate) live: Live,
    pub(crate) task: Option<(Vec<u16>, super::task_loans::PrivateTaskRoot)>,
}
/// Per-analysis-path exit transfer, distinct from a final function Return.
/// Locations select the actual Jump value, rather than a convenient alias.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceExitTransfer {
    pub(crate) origin: super::transport::PrivateLoopExitOrigin,
    pub(crate) path: Vec<u32>,
    pub(crate) returned: Fields,
    pub(crate) live: Live,
    pub(crate) locations: Locations,
    pub(crate) active_loans: BTreeSet<PrivateSequenceLoan>,
    pub(crate) ended_loans: BTreeSet<PrivateSequenceLoan>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceOwnershipReport {
    pub(crate) native_target_bytes: Box<[u8]>,
    pub(crate) limits: PrivateSequenceAnalysisLimits,
    pub(crate) functions: BTreeSet<DefId>,
    pub(crate) entries: BTreeMap<DefId, Live>,
    pub(crate) steps: Vec<PrivateSequenceStep>,
    pub(crate) control_boundaries: Vec<PrivateSequenceControlBoundary>,
    pub(crate) exits: Vec<PrivateSequenceExit>,
    pub(crate) loop_edges: Vec<PrivateSequenceLoopEdge>,
    pub(crate) task_loops: Vec<super::task_loans::PrivateTaskLoop>,
    pub(crate) task_exits: Vec<super::task_loans::PrivateTaskLoopExit>,
    pub(crate) exit_transfers: Vec<PrivateSequenceExitTransfer>,
    pub(crate) path_states: usize,
}
pub(crate) struct PrivateSequenceOwnershipProgram {
    source: PrivateTransportProgram,
    report: PrivateSequenceOwnershipReport,
}
impl PrivateSequenceOwnershipProgram {
    pub(crate) fn analyze(
        source: PrivateTransportProgram,
        limits: PrivateSequenceAnalysisLimits,
    ) -> Result<Self> {
        source.validate_target(source.target())?;
        super::scan_preparation::require_realized(source.transport())?;
        let report = derive(source.transport(), limits)?;
        Ok(Self { source, report })
    }
    pub(crate) fn source(&self) -> &PrivateTransportProgram {
        &self.source
    }
    pub(crate) fn report(&self) -> &PrivateSequenceOwnershipReport {
        &self.report
    }
    pub(crate) fn validate_target(&self, target: &SelectedTarget) -> Result<()> {
        // R15: the raw validator below always validates the retained parent
        // target before its complete local replay. Equal immutable targets
        // need that parent replay once; unequal targets retain the original
        // requested-target then retained-target order. No cached authority.
        if target != self.source.target() {
            self.source.validate_target(target)?;
        }
        self.validate_report(&self.report)
    }
    pub(crate) fn validate_report(&self, candidate: &PrivateSequenceOwnershipReport) -> Result<()> {
        self.source.validate_target(self.source.target())?;
        super::scan_preparation::require_realized(self.source.transport())?;
        let expected = derive(self.source.transport(), self.report.limits)?;
        ensure!(
            candidate == &expected,
            "private sequence ownership report differs from owned-source replay"
        );
        Ok(())
    }
}

/// Callable provenance is a separate monotone dataflow. Unknown incoming
/// callable parameters remain unknown; a type match cannot turn them into a
/// known private definition. Products retain complete logical field positions.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Targets {
    Plain,
    Product(Vec<Targets>),
    Environment(Box<Targets>),
    Callable {
        definitions: BTreeSet<DefId>,
        unknown: bool,
    },
}
impl Targets {
    fn shape(semantic: &SemanticType, unknown: bool) -> Result<Self> {
        Ok(match semantic {
            SemanticType::Product(fields) => Self::Product(
                fields
                    .iter()
                    .map(|s| Self::shape(s, unknown))
                    .collect::<Result<_>>()?,
            ),
            SemanticType::Environment(captured) => {
                Self::Environment(Box::new(Self::shape(captured, unknown)?))
            }
            SemanticType::Callable { .. } => Self::Callable {
                definitions: BTreeSet::new(),
                unknown,
            },
            SemanticType::Unit
            | SemanticType::I64
            | SemanticType::Bool
            | SemanticType::P0I64Sequence
            | SemanticType::P0I64TaskLoan => Self::Plain,
            _ => bail!("private sequence analysis requires concrete admitted semantic shapes"),
        })
    }
    fn one(definition: DefId) -> Self {
        Self::Callable {
            definitions: BTreeSet::from([definition]),
            unknown: false,
        }
    }
    fn union(&mut self, other: &Self) -> Result<()> {
        match (self, other) {
            (Self::Plain, Self::Plain) => {}
            (Self::Product(a), Self::Product(b)) => {
                ensure!(a.len() == b.len(), "private callable product shape changed");
                for (a, b) in a.iter_mut().zip(b) {
                    a.union(b)?;
                }
            }
            (Self::Environment(a), Self::Environment(b)) => a.union(b)?,
            (
                Self::Callable {
                    definitions: a,
                    unknown: x,
                },
                Self::Callable {
                    definitions: b,
                    unknown: y,
                },
            ) => {
                a.extend(b);
                *x |= y;
            }
            _ => bail!("private callable provenance shape mismatch"),
        }
        Ok(())
    }
    fn field(&self, field: u16) -> Result<Self> {
        match self {
            Self::Environment(value) => value.field(field),
            Self::Product(fields) => fields
                .get(usize::from(field))
                .cloned()
                .ok_or_else(|| anyhow!("private callable field missing")),
            _ => bail!("private callable projection requires a whole product"),
        }
    }
}
type TargetValues = BTreeMap<ValueId, Targets>;
type TargetResults = BTreeMap<DefId, Targets>;

fn ordinal(n: usize) -> Result<u32> {
    u32::try_from(n).map_err(|_| anyhow!("private ownership ordinal overflow"))
}
fn successors(term: &Term) -> Vec<u32> {
    match term {
        Term::Return(_) => vec![],
        Term::Jump { target, .. } => vec![*target],
        Term::Branch {
            then_block,
            else_block,
            ..
        } => vec![*then_block, *else_block],
    }
}
/// Reverse postorder from the entry. For an acyclic CFG this is a topological
/// order, so every consumer computes what it did with the previous order.
/// L1: a retreating edge is admitted only as a reducible loop backedge, whose
/// target dominates its source and is not the entry. Anything else refuses.
fn order(function: &PrivateFunction) -> Result<Vec<u32>> {
    let count = function.blocks.len();
    let mut edges = Vec::with_capacity(count);
    for block in &function.blocks {
        let next = successors(
            block
                .terminator
                .as_ref()
                .ok_or_else(|| anyhow!("private block unterminated"))?,
        );
        ensure!(
            next.iter().all(|target| (*target as usize) < count),
            "private block target missing"
        );
        edges.push(next);
    }
    ensure!(
        count != 0,
        "private sequence analysis refuses a disconnected CFG"
    );
    let mut seen = vec![false; count];
    let mut post = Vec::with_capacity(count);
    let mut stack = vec![(0usize, 0usize)];
    seen[0] = true;
    while let Some(top) = stack.last_mut() {
        let (block, cursor) = *top;
        if let Some(&next) = edges[block].get(cursor) {
            top.1 += 1;
            if !seen[next as usize] {
                seen[next as usize] = true;
                stack.push((next as usize, 0));
            }
        } else {
            post.push(ordinal(block)?);
            stack.pop();
        }
    }
    ensure!(
        post.len() == count,
        "private sequence analysis refuses a disconnected CFG"
    );
    post.reverse();
    let mut position = vec![0usize; count];
    for (index, block) in post.iter().enumerate() {
        position[*block as usize] = index;
    }
    let dominance = dominators_in(function, &post)?;
    for (source, next) in edges.iter().enumerate() {
        for &target in next {
            if position[target as usize] <= position[source] {
                ensure!(
                    target != 0 && dominance[&ordinal(source)?].contains(&target),
                    "private sequence analysis refuses an irreducible or entry-reentering CFG"
                );
            }
        }
    }
    Ok(post)
}
/// Loop headers: targets of backedges, whose header dominates the source.
fn loop_headers(
    function: &PrivateFunction,
    dominance: &BTreeMap<u32, BTreeSet<u32>>,
) -> Result<BTreeSet<u32>> {
    let mut headers = BTreeSet::new();
    for (source, block) in function.blocks.iter().enumerate() {
        for target in successors(block.terminator.as_ref().unwrap()) {
            if dominance[&ordinal(source)?].contains(&target) {
                headers.insert(target);
            }
        }
    }
    Ok(headers)
}
/// L1 first loop profile (owner Q2): every step block acquires nothing. That
/// is every block the loop header dominates: the continuing arms and also
/// the exit arms that build the exit value (G01), as R0's plan stated. A task
/// import is a token lookup into a prepared root and stays admitted.
fn admit_loop_bodies(
    function: &PrivateFunction,
    dominance: &BTreeMap<u32, BTreeSet<u32>>,
    headers: &BTreeSet<u32>,
) -> Result<()> {
    for &header in headers {
        for (block, dominators) in dominance {
            if !dominators.contains(&header) {
                continue;
            }
            for &instruction in &function.blocks[*block as usize].instructions {
                ensure!(
                    !matches!(
                        function.instructions[instruction as usize].operation,
                        Op::Store {
                            operation: P::NewZero,
                            ..
                        } | Op::MakeClosure { .. }
                            | Op::StaticReference { .. }
                            | Op::ApplyStatic { .. }
                            | Op::Call { .. }
                    ),
                    "private loop step acquires storage outside the first loop profile"
                );
            }
        }
    }
    Ok(())
}

fn call_result(
    program: &PrivateTransport,
    results: &TargetResults,
    target: &Targets,
    output: &SemanticType,
) -> Result<Targets> {
    let Targets::Callable {
        definitions,
        unknown,
    } = target
    else {
        bail!("private call lacks callable provenance");
    };
    let mut out = Targets::shape(output, *unknown)?;
    for definition in definitions {
        let contract = program
            .callables
            .get(definition)
            .ok_or_else(|| anyhow!("private call target has no contract"))?;
        ensure!(
            &contract.signature.output == output,
            "private call target result protocol differs"
        );
        out.union(
            results
                .get(definition)
                .ok_or_else(|| anyhow!("private call target lacks result provenance"))?,
        )?;
    }
    Ok(out)
}
fn target_flow(
    program: &PrivateTransport,
    function: &PrivateFunction,
    results: &TargetResults,
) -> Result<(TargetValues, Targets)> {
    let mut values = BTreeMap::from([(
        function.entry,
        Targets::shape(&function.contract.signature.input, true)?,
    )]);
    let mut returned = Targets::shape(&function.contract.signature.output, false)?;
    let blocks = order(function)?;
    // L1: a loop header parameter also joins its backedges, so repeat the pass
    // until the finite provenance lattice is stable. An acyclic CFG is stable
    // after its first pass, exactly as before.
    loop {
        let previous = values.clone();
        target_flow_pass(
            program,
            function,
            results,
            &blocks,
            &mut values,
            &mut returned,
        )?;
        if values == previous {
            break;
        }
    }
    Ok((values, returned))
}
fn target_flow_pass(
    program: &PrivateTransport,
    function: &PrivateFunction,
    results: &TargetResults,
    blocks: &[u32],
    values: &mut TargetValues,
    returned: &mut Targets,
) -> Result<()> {
    for &block_id in blocks {
        let block = &function.blocks[block_id as usize];
        for &id in &block.instructions {
            let inst = &function.instructions[id as usize];
            let input = |i: usize| -> Result<Targets> {
                values
                    .get(
                        inst.inputs
                            .get(i)
                            .ok_or_else(|| anyhow!("private call input absent"))?,
                    )
                    .cloned()
                    .ok_or_else(|| anyhow!("private callable value absent"))
            };
            let output = &function.values[inst.result.0 as usize].semantic;
            let value = match &inst.operation {
                Op::Product => Targets::Product(
                    inst.inputs
                        .iter()
                        .map(|v| {
                            values
                                .get(v)
                                .cloned()
                                .ok_or_else(|| anyhow!("private product value missing"))
                        })
                        .collect::<Result<_>>()?,
                ),
                Op::LogicalField(field) => input(0)?.field(*field)?,
                Op::Store { operation, .. } if operation.field().is_some() => {
                    input(0)?.field(operation.field().unwrap())?
                }
                Op::MakeClosure { closure } => {
                    Targets::one(program.closures[*closure as usize].helper)
                }
                Op::StaticReference { definition, .. } => Targets::one(*definition),
                Op::ApplyStatic { definition, .. } => results[definition].clone(),
                Op::Call {
                    protocols,
                    static_target,
                    ..
                } => {
                    if let Some(target) = static_target {
                        results[target].clone()
                    } else {
                        let mut current = input(0)?;
                        for protocol in protocols {
                            current = call_result(program, results, &current, &protocol.output)?;
                        }
                        current
                    }
                }
                _ => Targets::shape(output, false)?,
            };
            values.insert(inst.result, value);
        }
        match block.terminator.as_ref().unwrap() {
            Term::Return(value) => returned.union(&values[value])?,
            Term::Jump { target, value } => {
                if let Some(parameter) = function.blocks[*target as usize].parameter {
                    let incoming = values[value].clone();
                    if let Some(previous) = values.get_mut(&parameter) {
                        previous.union(&incoming)?;
                    } else {
                        values.insert(parameter, incoming);
                    }
                }
            }
            Term::Branch { .. } => {}
        }
    }
    Ok(())
}
fn callable_provenance(
    program: &PrivateTransport,
) -> Result<(TargetResults, BTreeMap<DefId, TargetValues>)> {
    let mut results = program
        .functions
        .iter()
        .map(|(id, f)| Ok((*id, Targets::shape(&f.contract.signature.output, false)?)))
        .collect::<Result<TargetResults>>()?;
    // Monotone finite lattice: only retained definition IDs and one unknown bit
    // can be added at each callable leaf. No user-selected iteration cutoff.
    loop {
        let mut changed = false;
        for (id, function) in &program.functions {
            let (_, next) = target_flow(program, function, &results)?;
            let mut merged = results[id].clone();
            merged.union(&next)?;
            if merged != results[id] {
                results.insert(*id, merged);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let values = program
        .functions
        .iter()
        .map(|(id, f)| Ok((*id, target_flow(program, f, &results)?.0)))
        .collect::<Result<_>>()?;
    Ok((results, values))
}

fn sequence_paths(
    semantic: &SemanticType,
    prefix: &mut Vec<u16>,
    out: &mut Vec<Vec<u16>>,
) -> Result<()> {
    match semantic {
        SemanticType::P0I64Sequence => out.push(prefix.clone()),
        SemanticType::Product(fields) => {
            for (field, semantic) in fields.iter().enumerate() {
                prefix.push(
                    u16::try_from(field).map_err(|_| anyhow!("private field ordinal overflow"))?,
                );
                sequence_paths(semantic, prefix, out)?;
                prefix.pop();
            }
        }
        SemanticType::Environment(captured) => ensure!(
            !captured.contains_owner(),
            "private sequence ownership cannot admit C1 managed captures"
        ),
        SemanticType::Callable { .. }
        | SemanticType::Unit
        | SemanticType::I64
        | SemanticType::Bool
        | SemanticType::P0I64TaskLoan => {}
        _ => bail!("private sequence shape is unresolved or unsupported"),
    }
    Ok(())
}
fn fresh(
    definition: DefId,
    semantic: &SemanticType,
    instruction: Option<u32>,
    live: &mut Live,
) -> Result<Fields> {
    let mut paths = Vec::new();
    sequence_paths(semantic, &mut Vec::new(), &mut paths)?;
    let mut result = BTreeMap::new();
    for path in paths {
        let origin = match instruction {
            Some(instruction) => PrivateSequenceOrigin::Published {
                instruction,
                field: path.clone(),
            },
            None => PrivateSequenceOrigin::Parameter(path.clone()),
        };
        let root = PrivateSequenceRoot { definition, origin };
        ensure!(
            live.insert(root.clone(), 0).is_none(),
            "private sequence root published twice on one path"
        );
        result.insert(
            path,
            PrivateSequenceTicket {
                root,
                generation: 0,
                loan: None,
            },
        );
    }
    Ok(result)
}
fn field(input: &Fields, ordinal: u16) -> Fields {
    input
        .iter()
        .filter_map(|(path, ticket)| {
            (path.first() == Some(&ordinal)).then(|| (path[1..].to_vec(), ticket.clone()))
        })
        .collect()
}
fn check_live(fields: &Fields, live: &Live) -> Result<()> {
    let mut unique = BTreeSet::new();
    for ticket in fields.values() {
        ensure!(
            live.get(&ticket.root) == Some(&ticket.generation),
            "private sequence use after discharge or transfer"
        );
        ensure!(
            unique.insert(ticket.root.clone()),
            "private sequence duplicate-own product or argument"
        );
    }
    Ok(())
}
fn loans(
    values: &BTreeMap<ValueId, Fields>,
    live_values: &BTreeSet<ValueId>,
) -> BTreeSet<PrivateSequenceLoan> {
    live_values
        .iter()
        .filter_map(|value| values.get(value))
        .flat_map(|fields| fields.values())
        .filter_map(|ticket| {
            ticket.loan.map(|instruction| PrivateSequenceLoan {
                root: ticket.root.clone(),
                generation: ticket.generation,
                instruction,
            })
        })
        .collect()
}
fn consume(
    fields: &Fields,
    live: &mut Live,
    outstanding: &BTreeSet<PrivateSequenceRoot>,
) -> Result<BTreeSet<PrivateSequenceRoot>> {
    check_live(fields, live)?;
    for ticket in fields.values() {
        ensure!(
            ticket.loan.is_none(),
            "private sequence borrowed field cannot be consumed or returned"
        );
        ensure!(
            !outstanding.contains(&ticket.root),
            "private sequence transfer overlaps a live loan"
        );
    }
    let mut consumed = BTreeSet::new();
    for ticket in fields.values() {
        live.remove(&ticket.root);
        consumed.insert(ticket.root.clone());
    }
    Ok(consumed)
}
fn liveness(
    function: &PrivateFunction,
) -> Result<(
    BTreeMap<u32, BTreeSet<ValueId>>,
    BTreeMap<u32, BTreeSet<ValueId>>,
    BTreeMap<u32, BTreeSet<ValueId>>,
)> {
    let mut live_in: BTreeMap<u32, BTreeSet<ValueId>> = BTreeMap::new();
    let mut before = BTreeMap::new();
    let mut after = BTreeMap::new();
    let mut control = BTreeMap::new();
    let blocks = order(function)?;
    // L1: a backedge carries its header's live-in set around the loop, so
    // iterate to the least fixed point. An acyclic CFG settles after one pass.
    while liveness_pass(
        function,
        &blocks,
        &mut live_in,
        &mut before,
        &mut after,
        &mut control,
    )? {}
    Ok((before, after, control))
}
type LiveValues = BTreeMap<u32, BTreeSet<ValueId>>;
fn liveness_pass(
    function: &PrivateFunction,
    blocks: &[u32],
    live_in: &mut LiveValues,
    before: &mut LiveValues,
    after: &mut LiveValues,
    control: &mut LiveValues,
) -> Result<bool> {
    let mut changed = false;
    for &block_id in blocks.iter().rev() {
        let block = &function.blocks[block_id as usize];
        let term = block.terminator.as_ref().unwrap();
        let mut live = BTreeSet::new();
        for next in successors(term) {
            let mut edge = live_in.get(&next).cloned().unwrap_or_default();
            if let Some(parameter) = function.blocks[next as usize].parameter {
                edge.remove(&parameter);
            }
            live.extend(edge);
        }
        match term {
            Term::Return(value) | Term::Jump { value, .. } => {
                live.insert(*value);
            }
            Term::Branch { condition, .. } => {
                live.insert(*condition);
            }
        }
        control.insert(block_id, live.clone());
        for &instruction in block.instructions.iter().rev() {
            after.insert(instruction, live.clone());
            let inst = &function.instructions[instruction as usize];
            live.remove(&inst.result);
            live.extend(&inst.inputs);
            before.insert(instruction, live.clone());
        }
        changed |= live_in.get(&block_id) != Some(&live);
        live_in.insert(block_id, live);
    }
    Ok(changed)
}

fn dominators(function: &PrivateFunction) -> Result<BTreeMap<u32, BTreeSet<u32>>> {
    dominators_in(function, &order(function)?)
}
/// Iterative dominator sets over a reverse postorder. On an acyclic CFG the
/// first pass equals the previous single topological pass; L1 loops need the
/// fixed point because a header's backedge predecessor comes later.
fn dominators_in(
    function: &PrivateFunction,
    blocks: &[u32],
) -> Result<BTreeMap<u32, BTreeSet<u32>>> {
    let mut predecessors: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (block, data) in function.blocks.iter().enumerate() {
        for next in successors(data.terminator.as_ref().unwrap()) {
            predecessors.entry(next).or_default().push(ordinal(block)?);
        }
    }
    let all: BTreeSet<u32> = blocks.iter().copied().collect();
    let mut result: BTreeMap<u32, BTreeSet<u32>> = blocks
        .iter()
        .map(|&block| {
            let initial = if block == 0 {
                BTreeSet::from([0])
            } else {
                all.clone()
            };
            (block, initial)
        })
        .collect();
    loop {
        let mut changed = false;
        for &block in blocks.iter().filter(|&&block| block != 0) {
            let mut common: Option<BTreeSet<u32>> = None;
            for pred in predecessors.get(&block).into_iter().flatten() {
                let incoming = &result[pred];
                common = Some(match common {
                    None => incoming.clone(),
                    Some(common) => common.intersection(incoming).copied().collect(),
                });
            }
            let mut next = common.unwrap_or_default();
            next.insert(block);
            if next != result[&block] {
                result.insert(block, next);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Ok(result)
}
fn available(
    function: &PrivateFunction,
    dominance: &BTreeMap<u32, BTreeSet<u32>>,
    value: ValueId,
    block: u32,
    position: usize,
) -> bool {
    match &function.values[value.0 as usize].origin {
        PrivateValueOrigin::Parameter => true,
        PrivateValueOrigin::Join(origin) => dominance[&block].contains(origin),
        PrivateValueOrigin::Instruction(instruction) => {
            function.blocks.iter().enumerate().any(|(owner, data)| {
                data.instructions
                    .iter()
                    .position(|id| id == instruction)
                    .is_some_and(|defined| {
                        if owner == block as usize {
                            defined < position
                        } else {
                            dominance[&block].contains(&(owner as u32))
                        }
                    })
            })
        }
    }
}
fn owner_locations(
    program: &PrivateTransport,
    function: &PrivateFunction,
    dominance: &BTreeMap<u32, BTreeSet<u32>>,
    values: &BTreeMap<ValueId, Fields>,
    live: &Live,
    block: u32,
    position: usize,
) -> Result<Locations> {
    let mut locations = BTreeMap::new();
    for (root, generation) in live {
        let (value, field) = values
            .iter()
            .find_map(|(value, fields)| {
                if !available(function, dominance, *value, block, position) {
                    return None;
                }
                fields
                    .iter()
                    .find(|(_, ticket)| {
                        ticket.root == *root
                            && ticket.generation == *generation
                            && ticket.loan.is_none()
                    })
                    .map(|(path, _)| (*value, path.clone()))
            })
            .ok_or_else(|| anyhow!("private live owner has no dominating owned SSA location"))?;
        let mut representation = function.values[value.0 as usize].representation;
        let mut component = 0u32;
        let mut byte_offset = 0u32;
        for &ordinal in &field {
            let row = &program.representations[representation as usize];
            let layout = &program.storage_layouts[representation as usize];
            component = component
                .checked_add(
                    row.ranges
                        .get(usize::from(ordinal))
                        .ok_or_else(|| anyhow!("private owner logical range absent"))?
                        .start,
                )
                .ok_or_else(|| anyhow!("private owner component offset overflow"))?;
            byte_offset = byte_offset
                .checked_add(
                    *layout
                        .field_offsets
                        .get(usize::from(ordinal))
                        .ok_or_else(|| anyhow!("private owner field storage offset absent"))?,
                )
                .ok_or_else(|| anyhow!("private owner byte offset overflow"))?;
            representation = *row
                .fields
                .get(usize::from(ordinal))
                .ok_or_else(|| anyhow!("private owner logical field absent"))?;
        }
        let row = &program.representations[representation as usize];
        ensure!(
            row.semantic == SemanticType::P0I64Sequence
                && row.components == [super::transport::PrivateComponent::SequenceOwner],
            "private cleanup location lacks complete nominal sequence authority"
        );
        let full =
            &program.storage_layouts[function.values[value.0 as usize].representation as usize];
        ensure!(
            full.component_offsets.get(component as usize) == Some(&byte_offset),
            "private cleanup component does not match target-derived whole-field geometry"
        );
        locations.insert(
            root.clone(),
            PrivateSequenceOwnerLocation {
                value,
                field,
                representation,
                component,
                byte_offset,
            },
        );
    }
    Ok(locations)
}
fn call_contracts(
    program: &PrivateTransport,
    target: &Targets,
    input: &SemanticType,
    output: &SemanticType,
    stage: usize,
    arguments: &[Fields],
) -> Result<PrivateSequenceCall> {
    let Targets::Callable {
        definitions,
        unknown,
    } = target
    else {
        bail!("private sequence call has no callable provenance");
    };
    ensure!(
        !unknown && !definitions.is_empty(),
        "private sequence call has unresolved or external callable provenance"
    );
    let mut contracts = Vec::new();
    for definition in definitions {
        let contract = &program.callables[definition];
        let users: Vec<_> = contract
            .parameters
            .iter()
            .filter(|p| p.source_ordinal.is_some())
            .collect();
        ensure!(
            users.len() == 1 && &users[0].semantic == input && &contract.signature.output == output,
            "private sequence call's actual definition differs from unary stage protocol"
        );
        contracts.push(contract.canonical.clone());
    }
    Ok(PrivateSequenceCall {
        stage: ordinal(stage)?,
        targets: definitions.clone(),
        contracts,
        inputs: definitions
            .iter()
            .map(|target| Ok((*target, bind_arguments(program, *target, arguments)?)))
            .collect::<Result<_>>()?,
        returns: Vec::new(),
    })
}

fn bind_arguments(
    program: &PrivateTransport,
    target: DefId,
    arguments: &[Fields],
) -> Result<Fields> {
    let contract = &program.callables[&target];
    let mut bound = Fields::new();
    for binding in &contract.parameter_bindings {
        let parameter = &contract.parameters[binding.parameter as usize];
        if let Some(ordinal) = parameter.source_ordinal {
            let fields = arguments
                .get(usize::from(ordinal))
                .ok_or_else(|| anyhow!("private ownership whole argument missing"))?;
            for (path, ticket) in fields {
                let mut packed = binding.path.clone();
                packed.extend(path);
                ensure!(
                    bound.insert(packed, ticket.clone()).is_none(),
                    "private ownership parameter bindings overlap"
                );
            }
        } else {
            let mut owners = Vec::new();
            sequence_paths(&parameter.semantic, &mut Vec::new(), &mut owners)?;
            ensure!(
                owners.is_empty(),
                "private hidden environment cannot transfer a sequence owner"
            );
        }
    }
    let mut expected = Vec::new();
    sequence_paths(&contract.signature.input, &mut Vec::new(), &mut expected)?;
    ensure!(
        bound.keys().cloned().collect::<Vec<_>>() == expected,
        "private call does not bind every whole input owner"
    );
    Ok(bound)
}

#[derive(Clone)]
struct State {
    block: u32,
    path: Vec<u32>,
    values: BTreeMap<ValueId, Fields>,
    live: Live,
    /// L1: the declared header state of each loop entered on this path.
    loops: BTreeMap<u32, Fields>,
    task_values: BTreeMap<ValueId, super::task_loans::TaskFields>,
}
fn charge(counter: &mut usize, capacity: usize, what: &str) -> Result<()> {
    ensure!(
        *counter < capacity,
        "private sequence analysis {what} capacity exhausted"
    );
    *counter = counter
        .checked_add(1)
        .ok_or_else(|| anyhow!("private sequence analysis counter overflow"))?;
    Ok(())
}
fn derive(program:&PrivateTransport,limits:PrivateSequenceAnalysisLimits) -> Result<PrivateSequenceOwnershipReport> {
    let report=reconstruct_scan_custody(program,limits)?;
    super::scan_preparation::validate_custody_schedule(program,&report)?;
    Ok(report)
}

// Complete source replay, without reading or validating the candidate report.
// Its caller owns the independent comparison; do not recursively validate here.
pub(super) fn reconstruct_scan_custody(
    program: &PrivateTransport,
    limits: PrivateSequenceAnalysisLimits,
) -> Result<PrivateSequenceOwnershipReport> {
    let (results, targets) = callable_provenance(program)?;
    let mut report = PrivateSequenceOwnershipReport {
        native_target_bytes: program.native_target_bytes.clone(),
        limits,
        functions: program.functions.keys().copied().collect(),
        entries: BTreeMap::new(),
        steps: Vec::new(),
        control_boundaries: Vec::new(),
        exits: Vec::new(),
        loop_edges: Vec::new(),
        task_loops: Vec::new(),
        task_exits: Vec::new(),
        exit_transfers: Vec::new(),
        path_states: 0,
    };
    let mut step_count = 0usize;
    for (definition, original_function) in &program.functions {
        let execution = super::scan_preparation::execution_function(program,original_function)?;
        let function = execution.as_ref();
        let mut exit_origins = BTreeMap::new();
        for origin in &function.loop_exit_origins {
            charge(&mut step_count, limits.steps, "exit-origin")?;
            ensure!(exit_origins.insert(origin.block, origin).is_none(),
                "private semantic exit has duplicate source origins");
        }
        let (before_values, after_values, control_values) = liveness(function)?;
        let dominance = dominators(function)?;
        let headers = loop_headers(function, &dominance)?;
        admit_loop_bodies(function, &dominance, &headers)?;
        let task_loop = super::task_loans::plan(function)?;
        if let Some(plan) = &task_loop {
            report.task_loops.push(plan.clone());
        }
        charge(&mut report.path_states, limits.path_states, "path-state")?;
        let mut live = Live::new();
        let entry = fresh(
            *definition,
            &function.contract.signature.input,
            None,
            &mut live,
        )?;
        report.entries.insert(*definition, live.clone());
        let mut pending = vec![State {
            block: 0,
            path: vec![0],
            values: BTreeMap::from([(function.entry, entry)]),
            live,
            loops: BTreeMap::new(),
            task_values: task_loop.as_ref().map(|plan| {
                BTreeMap::from([(function.entry, super::task_loans::seed(plan))])
            }).unwrap_or_default(),
        }];
        while let Some(mut state) = pending.pop() {
            let block = &function.blocks[state.block as usize];
            for (position, &instruction) in block.instructions.iter().enumerate() {
                charge(&mut step_count, limits.steps, "step")?;
                let inst = &function.instructions[instruction as usize];
                if let Some(plan) = &task_loop {
                    let task = super::task_loans::instruction(function, plan, &state.task_values,
                        state.block, instruction, inst)?;
                    state.task_values.insert(inst.result, task);
                }
                let input = |i: usize| -> Result<Fields> {
                    state
                        .values
                        .get(
                            inst.inputs
                                .get(i)
                                .ok_or_else(|| anyhow!("private ownership input missing"))?,
                        )
                        .cloned()
                        .ok_or_else(|| anyhow!("private ownership SSA value missing"))
                };
                let output = &function.values[inst.result.0 as usize].semantic;
                let before = state.live.clone();
                let active_loans = loans(&state.values, &before_values[&instruction]);
                let outstanding = loans(&state.values, &after_values[&instruction])
                    .into_iter()
                    .map(|loan| loan.root)
                    .collect();
                let mut started_loans = BTreeSet::new();
                let mut consumed = BTreeSet::new();
                let mut calls = Vec::new();
                let mut failure_after_commit = before.clone();
                let value = match &inst.operation {
                    Op::Product => {
                        let mut product = Fields::new();
                        for (ordinal, value) in inst.inputs.iter().enumerate() {
                            for (path, ticket) in &state.values[value] {
                                let mut key =
                                    vec![u16::try_from(ordinal).map_err(|_| {
                                        anyhow!("private product ordinal overflow")
                                    })?];
                                key.extend(path);
                                product.insert(key, ticket.clone());
                            }
                        }
                        check_live(&product, &state.live)?;
                        product
                    }
                    Op::LogicalField(ordinal) => {
                        // Source binder/Fst/Snd views are aliases, not owner
                        // acquisitions or backing reads. Preserve stale tickets
                        // inside an unselected remainder; every actual managed
                        // use, whole product construction, call and return checks
                        // its selected tickets before acting.
                        field(&input(0)?, *ordinal)
                    }
                    Op::Store {
                        operation: P::NewZero,
                        ..
                    } => fresh(*definition, output, Some(instruction), &mut state.live)?,
                    Op::Store {
                        operation: P::Length,
                        ..
                    } => {
                        let read = input(0)?;
                        check_live(&read, &state.live)?;
                        ensure!(
                            read.len() == 1,
                            "private length must read one nominal sequence root"
                        );
                        let ticket = read.values().next().unwrap();
                        if ticket.loan.is_none() {
                            started_loans.insert(PrivateSequenceLoan {
                                root: ticket.root.clone(),
                                generation: ticket.generation,
                                instruction,
                            });
                        }
                        Fields::new()
                    }
                    Op::Store {
                        operation: P::Drop, ..
                    } => {
                        consumed = consume(&input(0)?, &mut state.live, &outstanding)?;
                        failure_after_commit = state.live.clone();
                        Fields::new()
                    }
                    // Task roots belong to the entrance, not this source frame.
                    // The retained semantic witness and LIR borrow root govern lifetime.
                    Op::Store { operation: P::Import | P::ReadTask, .. } => Fields::new(),
                    // S2a A03: field 0 of `{sequence, index}` is read through a
                    // temporary loan, exactly like LENGTH; nothing is consumed.
                    Op::Store {
                        operation: P::Read, ..
                    } => {
                        let whole = input(0)?;
                        check_live(&whole, &state.live)?;
                        let read = field(&whole, 0);
                        ensure!(
                            read.len() == 1
                                && whole.len() == 1
                                && read.contains_key(&Vec::<u16>::new()),
                            "private indexed read must borrow one whole nominal sequence root"
                        );
                        let ticket = read.values().next().unwrap();
                        if ticket.loan.is_none() {
                            started_loans.insert(PrivateSequenceLoan {
                                root: ticket.root.clone(),
                                generation: ticket.generation,
                                instruction,
                            });
                        }
                        Fields::new()
                    }
                    // S2a A04: field 0 of `{owner, {index, value}}` is consumed
                    // at the commit; its one successor keeps the same root
                    // (same backing) at the next generation, so every ticket
                    // of the predecessor is stale. A loan or overlapping live
                    // loan refuses in `consume`, before any effect.
                    Op::Store {
                        operation: P::Write,
                        ..
                    } => {
                        let whole = input(0)?;
                        let owner = field(&whole, 0);
                        ensure!(
                            owner.len() == 1
                                && whole.len() == 1
                                && owner.contains_key(&Vec::<u16>::new()),
                            "private exclusive write must consume one whole nominal owner"
                        );
                        consumed = consume(&owner, &mut state.live, &outstanding)?;
                        failure_after_commit = state.live.clone();
                        let mut successor = owner;
                        for ticket in successor.values_mut() {
                            ticket.generation = ticket
                                .generation
                                .checked_add(1)
                                .ok_or_else(|| anyhow!("private sequence generation overflow"))?;
                            state.live.insert(ticket.root.clone(), ticket.generation);
                        }
                        successor
                    }
                    Op::Store { operation, .. } => {
                        let mut selected = field(
                            &input(0)?,
                            operation
                                .field()
                                .ok_or_else(|| anyhow!("private projection ordinal missing"))?,
                        );
                        check_live(&selected, &state.live)?;
                        if operation.takes_owner() {
                            consumed = consume(&selected, &mut state.live, &outstanding)?;
                            for ticket in selected.values_mut() {
                                ticket.generation =
                                    ticket.generation.checked_add(1).ok_or_else(|| {
                                        anyhow!("private sequence generation overflow")
                                    })?;
                                state.live.insert(ticket.root.clone(), ticket.generation);
                            }
                            // A local move keeps custody in this function; no owner
                            // vanishes if the later physical boundary refuses.
                            failure_after_commit = state.live.clone();
                        } else {
                            for ticket in selected.values_mut() {
                                ticket.loan = Some(instruction);
                                started_loans.insert(PrivateSequenceLoan {
                                    root: ticket.root.clone(),
                                    generation: ticket.generation,
                                    instruction,
                                });
                            }
                        }
                        selected
                    }
                    Op::Call {
                        protocols,
                        static_target,
                        ..
                    } => {
                        let mut argument_fields = Fields::new();
                        for (ordinal, value) in inst.inputs.iter().skip(1).enumerate() {
                            for (path, ticket) in &state.values[value] {
                                let mut key = vec![u16::try_from(ordinal).map_err(|_| {
                                    anyhow!("private call argument ordinal overflow")
                                })?];
                                key.extend(path);
                                argument_fields.insert(key, ticket.clone());
                            }
                        }
                        if let Some(target) = static_target {
                            let contract = &program.callables[target];
                            ensure!(
                                contract.kind == PrivateDefinitionKind::Function
                                    && contract.parameters.len() == inst.inputs.len() - 1,
                                "private static call contract differs"
                            );
                            calls.push(PrivateSequenceCall {
                                stage: 0,
                                targets: BTreeSet::from([*target]),
                                contracts: vec![contract.canonical.clone()],
                                inputs: BTreeMap::from([(
                                    *target,
                                    bind_arguments(
                                        program,
                                        *target,
                                        &inst.inputs[1..]
                                            .iter()
                                            .map(|v| state.values[v].clone())
                                            .collect::<Vec<_>>(),
                                    )?,
                                )]),
                                returns: Vec::new(),
                            });
                        } else {
                            ensure!(
                                protocols.len() == 1,
                                "private sequence analysis requires explicit unary source stages"
                            );
                            let mut callable = targets[definition][&inst.inputs[0]].clone();
                            for (stage, protocol) in protocols.iter().enumerate() {
                                calls.push(call_contracts(
                                    program,
                                    &callable,
                                    &protocol.input,
                                    &protocol.output,
                                    stage,
                                    &inst.inputs[1..]
                                        .iter()
                                        .map(|v| state.values[v].clone())
                                        .collect::<Vec<_>>(),
                                )?);
                                callable =
                                    call_result(program, &results, &callable, &protocol.output)?;
                            }
                            ensure!(
                                !protocols.is_empty(),
                                "private indirect zero-stage call is unsupported"
                            );
                        }
                        consumed = consume(&argument_fields, &mut state.live, &outstanding)?;
                        failure_after_commit = state.live.clone();
                        fresh(*definition, output, Some(instruction), &mut state.live)?
                    }
                    Op::ApplyStatic {
                        definition: target, ..
                    } => {
                        let arguments = if inst.inputs.is_empty() {
                            Fields::new()
                        } else {
                            input(0)?
                        };
                        consumed = consume(&arguments, &mut state.live, &outstanding)?;
                        calls.push(PrivateSequenceCall {
                            stage: 0,
                            targets: BTreeSet::from([*target]),
                            contracts: vec![program.callables[target].canonical.clone()],
                            inputs: BTreeMap::from([(*target, arguments.clone())]),
                            returns: Vec::new(),
                        });
                        failure_after_commit = state.live.clone();
                        fresh(*definition, output, Some(instruction), &mut state.live)?
                    }
                    Op::MakeClosure { .. } => {
                        ensure!(
                            input(0)?.is_empty(),
                            "private sequence owner cannot enter a C1 capture"
                        );
                        Fields::new()
                    }
                    Op::Core(_) => {
                        ensure!(
                            input(0)?.is_empty(),
                            "private core operation cannot consume sequence identity"
                        );
                        Fields::new()
                    }
                    Op::Unit | Op::Constant(_) | Op::StaticReference { .. } => Fields::new(),
                };
                let mut expected_paths = Vec::new();
                sequence_paths(output, &mut Vec::new(), &mut expected_paths)?;
                ensure!(
                    value.keys().cloned().collect::<Vec<_>>() == expected_paths,
                    "private sequence result lost complete logical fields"
                );
                state.values.insert(inst.result, value);
                let after_loans = loans(&state.values, &after_values[&instruction]);
                let ended_loans = active_loans
                    .union(&started_loans)
                    .filter(|loan| !after_loans.contains(*loan))
                    .cloned()
                    .collect();
                let before_locations = owner_locations(
                    program,
                    function,
                    &dominance,
                    &state.values,
                    &before,
                    state.block,
                    position,
                )?;
                let committed_locations = owner_locations(
                    program,
                    function,
                    &dominance,
                    &state.values,
                    &failure_after_commit,
                    state.block,
                    position + 1,
                )?;
                let after_locations = owner_locations(
                    program,
                    function,
                    &dominance,
                    &state.values,
                    &state.live,
                    state.block,
                    position + 1,
                )?;
                report.steps.push(PrivateSequenceStep {
                    definition: *definition,
                    path: state.path.clone(),
                    block: state.block,
                    instruction,
                    before: before.clone(),
                    active_loans,
                    started_loans,
                    ended_loans,
                    consumed,
                    calls,
                    failure_before_commit: before,
                    failure_after_commit,
                    after: state.live.clone(),
                    before_locations,
                    committed_locations,
                    after_locations,
                });
            }
            if let Term::Return(value) = block.terminator.as_ref().unwrap() {
                let mut remaining = state.live.clone();
                consume(&state.values[value], &mut remaining, &BTreeSet::new())?;
                ensure!(
                    remaining.is_empty(),
                    "private sequence normal exit leaves an undisposed owner"
                );
            }
            report
                .control_boundaries
                .push(PrivateSequenceControlBoundary {
                    definition: *definition,
                    path: state.path.clone(),
                    block: state.block,
                    live: state.live.clone(),
                    locations: owner_locations(
                        program,
                        function,
                        &dominance,
                        &state.values,
                        &state.live,
                        state.block,
                        block.instructions.len(),
                    )?,
                    active_loans: loans(&state.values, &control_values[&state.block]),
                });
            match block.terminator.as_ref().unwrap() {
                Term::Return(value) => {
                    if task_loop.is_some() {
                        ensure!(state.task_values[value].is_empty(), "X1 task loan escapes on return");
                        ensure!(!task_loop.as_ref().unwrap().region.blocks.contains(&state.block),
                            "X1 normal return bypasses the loop exit join");
                    }
                    let returned = state.values[value].clone();
                    report.exits.push(PrivateSequenceExit {
                        definition: *definition,
                        path: state.path,
                        block: state.block,
                        returned,
                    });
                }
                Term::Jump { target, value } => {
                    if let Some(plan) = &task_loop {
                        let tasks = state.task_values.get(value)
                            .ok_or_else(|| anyhow!("X1 jump lost task fields"))?.clone();
                        if *target == plan.region.header {
                            super::task_loans::header_transfer(plan, &tasks)?;
                        } else {
                            ensure!(tasks.is_empty(), "X1 task loan crosses a non-header semantic edge");
                        }
                        if plan.region.blocks.contains(&state.block) && *target == plan.region.exit {
                            report.task_exits.push(super::task_loans::PrivateTaskLoopExit {
                                definition: *definition, path: state.path.clone(), block: state.block,
                                header: plan.region.header, exit: plan.region.exit, task_end: true,
                            });
                        }
                        if let Some(parameter) = function.blocks[*target as usize].parameter {
                            state.task_values.insert(parameter, tasks);
                        }
                    }
                    charge(&mut report.path_states, limits.path_states, "path-state")?;
                    if let Some(origin) = exit_origins.get(&state.block) {
                        ensure!(origin.exit == *target && origin.value == *value,
                            "private semantic exit differs from its source Jump");
                        let returned = &state.values[value];
                        check_live(returned, &state.live)?;
                        let active_loans = loans(&state.values, &control_values[&state.block]);
                        let mut outstanding = BTreeSet::new();
                        for loan in &active_loans {
                            charge(&mut step_count, limits.steps, "exit-loan-root")?;
                            outstanding.insert(loan.root.clone());
                        }
                        let mut remaining = state.live.clone();
                        consume(returned, &mut remaining, &outstanding)?;
                        ensure!(active_loans.is_empty(), "private loop exit keeps a sequence loan active");
                        ensure!(remaining.is_empty(), "private loop exit leaves an undisposed owner");
                        // Charge record/field/path units before materializing new proof data.
                        // This uses the caller's existing limits, never an increased default.
                        charge(&mut report.path_states, limits.path_states, "exit-witness")?;
                        for _ in &state.path { charge(&mut step_count, limits.steps, "exit-witness")?; }
                        for field in returned.keys() {
                            charge(&mut step_count, limits.steps, "exit-witness")?;
                            for _ in field { charge(&mut step_count, limits.steps, "exit-witness")?; }
                        }
                        let mut ended_loans = BTreeSet::new();
                        for step in &report.steps {
                            charge(&mut step_count, limits.steps, "exit-witness-scan")?;
                            if step.definition != *definition || !state.path.starts_with(&step.path) {
                                continue;
                            }
                            for loan in &step.ended_loans {
                                charge(&mut step_count, limits.steps, "exit-witness-loan")?;
                                ended_loans.insert(loan.clone());
                            }
                        }
                        let exit_values = BTreeMap::from([(*value, returned.clone())]);
                        let locations = owner_locations(program, function, &dominance,
                            &exit_values, &state.live, state.block, block.instructions.len())?;
                        report.exit_transfers.push(PrivateSequenceExitTransfer {
                            origin: (**origin).clone(), path: state.path.clone(),
                            returned: returned.clone(), live: state.live.clone(), locations,
                            active_loans, ended_loans,
                        });
                    }
                    if headers.contains(target) {
                        // L1 header transfer (P0-L-v1 R2 section 3.4): the complete
                        // loop state, loan-free, with nothing else live.
                        let carried = state.values[value].clone();
                        let backedge = dominance[&state.block].contains(target);
                        check_live(&carried, &state.live)?;
                        ensure!(
                            carried.values().all(|ticket| ticket.loan.is_none()),
                            "private loop transfer carries a borrowed sequence field"
                        );
                        ensure!(
                            loans(&state.values, &control_values[&state.block]).is_empty(),
                            "private loop transfer keeps a sequence loan active"
                        );
                        ensure!(
                            carried
                                .values()
                                .map(|ticket| ticket.root.clone())
                                .collect::<BTreeSet<_>>()
                                == state.live.keys().cloned().collect::<BTreeSet<_>>(),
                            "private loop transfer leaves an owner outside the loop state"
                        );
                        report.loop_edges.push(PrivateSequenceLoopEdge {
                            definition: *definition,
                            path: state.path.clone(),
                            block: state.block,
                            header: *target,
                            backedge,
                            carried: carried.clone(),
                            live: state.live.clone(),
                            task: task_loop.as_ref().map(|plan| (plan.path.clone(), plan.root.clone())),
                        });
                        if backedge {
                            let declared = state.loops.get(target).ok_or_else(|| {
                                anyhow!("private loop backedge has no entry state")
                            })?;
                            // Post-fixed point: the analysis is invariant under a
                            // uniform generation renaming, so the same slots and
                            // roots re-establish the declared header state.
                            ensure!(
                                carried.len() == declared.len()
                                    && carried.iter().zip(declared).all(
                                        |((path, ticket), (declared_path, declared_ticket))| {
                                            path == declared_path
                                                && ticket.root == declared_ticket.root
                                        }
                                    ),
                                "private loop backedge differs from the declared header state"
                            );
                            continue;
                        }
                        // Entry: custody moves into the header parameter, so
                        // every pre-loop alias of a carried owner is stale inside.
                        let parameter = function.blocks[*target as usize]
                            .parameter
                            .ok_or_else(|| anyhow!("private loop header lacks its state"))?;
                        let mut entered = carried;
                        for ticket in entered.values_mut() {
                            ticket.generation = ticket
                                .generation
                                .checked_add(1)
                                .ok_or_else(|| anyhow!("private sequence generation overflow"))?;
                            state.live.insert(ticket.root.clone(), ticket.generation);
                        }
                        ensure!(
                            state.loops.insert(*target, entered.clone()).is_none(),
                            "private loop entered twice on one path"
                        );
                        state.values.insert(parameter, entered);
                    } else if let Some(parameter) = function.blocks[*target as usize].parameter {
                        state.values.insert(parameter, state.values[value].clone());
                    }
                    state.block = *target;
                    state.path.push(*target);
                    pending.push(state);
                }
                Term::Branch {
                    then_block,
                    else_block,
                    ..
                } => {
                    for next in [*else_block, *then_block] {
                        charge(&mut report.path_states, limits.path_states, "path-state")?;
                        let mut branch = state.clone();
                        branch.block = next;
                        branch.path.push(next);
                        pending.push(branch);
                    }
                }
            }
        }
    }
    for step in &mut report.steps {
        for call in &mut step.calls {
            for target in &call.targets {
                ensure!(
                    call.inputs.contains_key(target),
                    "private call lost its exact input custody binding"
                );
                let mut exits = 0usize;
                for exit in report
                    .exits
                    .iter()
                    .filter(|exit| exit.definition == *target)
                {
                    for ticket in exit.returned.values() {
                        if let PrivateSequenceOrigin::Parameter(path) = &ticket.root.origin {
                            ensure!(
                                call.inputs[target].contains_key(path),
                                "private callee returned an unbound input owner"
                            );
                        }
                    }
                    call.returns.push(PrivateSequenceCallReturn {
                        definition: *target,
                        exit_path: exit.path.clone(),
                        fields: exit.returned.clone(),
                    });
                    exits += 1;
                }
                ensure!(
                    exits != 0,
                    "private call target has no admitted ownership exit"
                );
            }
        }
    }
    Ok(report)
}

#[cfg(test)]
pub(super) fn scan_custody_draft_for_test(program:&PrivateTransport) -> Result<PrivateSequenceOwnershipReport> {
    super::scan_preparation::validate(program,&program.scan_preparations)?;
    derive(program,PrivateSequenceAnalysisLimits {path_states:4096,steps:65_536})
}

/// Reconstruct the report's stage targets from raw transport, before its ABI exists.
/// None is unresolved and must count as reaching any requested definition.
pub(super) fn call_site_targets(
    program: &PrivateTransport,
) -> Result<BTreeMap<(DefId, u32), Option<BTreeSet<DefId>>>> {
    let (_, values) = callable_provenance(program)?;
    let mut sites = BTreeMap::new();
    for (&definition, function) in &program.functions {
        for (index, instruction) in function.instructions.iter().enumerate() {
            let targets = match &instruction.operation {
                Op::ApplyStatic { definition: target, .. }
                | Op::Call { static_target: Some(target), .. } => Some(BTreeSet::from([*target])),
                Op::Call { static_target: None, protocols, .. } => {
                    match instruction.inputs.first().and_then(|callee| values.get(&definition)?.get(callee)) {
                        Some(Targets::Callable { definitions, unknown })
                            if protocols.len() == 1 && !unknown && !definitions.is_empty() =>
                            Some(definitions.clone()),
                        _ => None,
                    }
                }
                _ => continue,
            };
            sites.insert((definition, ordinal(index)?), targets);
        }
    }
    Ok(sites)
}

/// The exact header-dominated region used by this file's loop admission.
pub(super) fn loop_region_blocks(function: &PrivateFunction) -> Result<BTreeSet<u32>> {
    let dominance = dominators(function)?;
    let headers = loop_headers(function, &dominance)?;
    Ok(dominance.iter().filter_map(|(&block, dominators)|
        headers.iter().any(|header| dominators.contains(header)).then_some(block)).collect())
}
