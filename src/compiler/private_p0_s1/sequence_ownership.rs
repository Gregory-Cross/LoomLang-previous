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
use std::collections::{BTreeMap, BTreeSet, VecDeque};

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
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateSequenceOwnershipReport {
    pub(crate) native_target_bytes: Box<[u8]>,
    pub(crate) limits: PrivateSequenceAnalysisLimits,
    pub(crate) functions: BTreeSet<DefId>,
    pub(crate) entries: BTreeMap<DefId, Live>,
    pub(crate) steps: Vec<PrivateSequenceStep>,
    pub(crate) control_boundaries: Vec<PrivateSequenceControlBoundary>,
    pub(crate) exits: Vec<PrivateSequenceExit>,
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
        self.source.validate_target(target)?;
        self.validate_report(&self.report)
    }
    pub(crate) fn validate_report(&self, candidate: &PrivateSequenceOwnershipReport) -> Result<()> {
        self.source.validate_target(self.source.target())?;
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
fn order(function: &PrivateFunction) -> Result<Vec<u32>> {
    let mut indegree = vec![0usize; function.blocks.len()];
    for block in &function.blocks {
        for next in successors(
            block
                .terminator
                .as_ref()
                .ok_or_else(|| anyhow!("private block unterminated"))?,
        ) {
            let slot = indegree
                .get_mut(next as usize)
                .ok_or_else(|| anyhow!("private block target missing"))?;
            *slot = slot
                .checked_add(1)
                .ok_or_else(|| anyhow!("private CFG degree overflow"))?;
        }
    }
    let mut pending: VecDeque<_> = indegree
        .iter()
        .enumerate()
        .filter(|(_, degree)| **degree == 0)
        .map(|(i, _)| i)
        .collect();
    let mut result = Vec::new();
    while let Some(block) = pending.pop_front() {
        result.push(ordinal(block)?);
        for next in successors(function.blocks[block].terminator.as_ref().unwrap()) {
            indegree[next as usize] -= 1;
            if indegree[next as usize] == 0 {
                pending.push_back(next as usize);
            }
        }
    }
    ensure!(
        result.len() == function.blocks.len() && result.first() == Some(&0),
        "private sequence analysis refuses cyclic or disconnected CFG"
    );
    Ok(result)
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
    for block_id in order(function)? {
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
    Ok((values, returned))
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
    for block_id in order(function)?.into_iter().rev() {
        let block = &function.blocks[block_id as usize];
        let term = block.terminator.as_ref().unwrap();
        let mut live = BTreeSet::new();
        for next in successors(term) {
            let mut edge = live_in[&next].clone();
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
        live_in.insert(block_id, live);
    }
    Ok((before, after, control))
}

fn dominators(function: &PrivateFunction) -> Result<BTreeMap<u32, BTreeSet<u32>>> {
    let mut predecessors: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (block, data) in function.blocks.iter().enumerate() {
        for next in successors(data.terminator.as_ref().unwrap()) {
            predecessors.entry(next).or_default().push(ordinal(block)?);
        }
    }
    let mut result: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for block in order(function)? {
        let mut common = if block == 0 {
            BTreeSet::new()
        } else {
            let previous = &predecessors[&block];
            let mut common = result[&previous[0]].clone();
            for pred in &previous[1..] {
                common.retain(|block| result[pred].contains(block));
            }
            common
        };
        common.insert(block);
        result.insert(block, common);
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
fn derive(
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
        path_states: 0,
    };
    let mut step_count = 0usize;
    for (definition, function) in &program.functions {
        let (before_values, after_values, control_values) = liveness(function)?;
        let dominance = dominators(function)?;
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
        }];
        while let Some(mut state) = pending.pop() {
            let block = &function.blocks[state.block as usize];
            for (position, &instruction) in block.instructions.iter().enumerate() {
                charge(&mut step_count, limits.steps, "step")?;
                let inst = &function.instructions[instruction as usize];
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
                    let returned = state.values[value].clone();
                    report.exits.push(PrivateSequenceExit {
                        definition: *definition,
                        path: state.path,
                        block: state.block,
                        returned,
                    });
                }
                Term::Jump { target, value } => {
                    charge(&mut report.path_states, limits.path_states, "path-state")?;
                    if let Some(parameter) = function.blocks[*target as usize].parameter {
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
