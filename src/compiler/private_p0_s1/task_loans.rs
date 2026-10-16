//! Task provenance is separate from the arena's tickets and cleanup obligations.
use super::semantic::SemanticType;
use super::transport::{PrivateFunction, PrivateInstruction, PrivateOperation as Op,
    PrivateTerminator as Term, PrivateValueId};
use crate::lir::task_loop::TaskLoopRegion;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId, PrivateP0S1Operation as P};
use anyhow::{Result, anyhow, ensure};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PrivateTaskRoot {
    Parameter { definition: DefId, path: Vec<u16> },
    Import { definition: DefId, instruction: u32 },
}
pub(crate) type TaskFields = BTreeMap<Vec<u16>, PrivateTaskRoot>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateTaskLoop {
    pub(crate) definition: DefId,
    pub(crate) region: TaskLoopRegion,
    pub(crate) path: Vec<u16>,
    pub(crate) entry_path: Vec<u16>,
    pub(crate) root: PrivateTaskRoot,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateTaskLoopExit {
    pub(crate) definition: DefId,
    pub(crate) path: Vec<u32>,
    pub(crate) block: u32,
    pub(crate) header: u32,
    pub(crate) exit: u32,
    pub(crate) task_end: bool,
}

fn paths(semantic: &SemanticType, prefix: &mut Vec<u16>, output: &mut Vec<Vec<u16>>) -> Result<()> {
    match semantic {
        SemanticType::P0I64TaskLoan => output.push(prefix.clone()),
        SemanticType::Product(fields) => for (ordinal, field) in fields.iter().enumerate() {
            prefix.push(u16::try_from(ordinal)?); paths(field, prefix, output)?; prefix.pop();
        },
        SemanticType::Environment(inner) => {
            prefix.push(0); paths(inner, prefix, output)?; prefix.pop();
        }
        // A callable's protocol is not a materialized task leaf.
        _ => {}
    }
    Ok(())
}
pub(crate) fn plan(function: &PrivateFunction) -> Result<Option<PrivateTaskLoop>> {
    let mut entry = Vec::new();
    paths(&function.contract.signature.input, &mut Vec::new(), &mut entry)?;
    if entry.is_empty() { return Ok(None); }
    ensure!(entry.len() == 1, "X1 loop admits exactly one task loan");
    let edges = function.blocks.iter().map(|block| {
        Ok(match block.terminator.as_ref().ok_or_else(|| anyhow!("X1 task block is unterminated"))? {
            Term::Return(_) => vec![], Term::Jump { target, .. } => vec![*target],
            Term::Branch { then_block, else_block, .. } => vec![*then_block,*else_block],
        })
    }).collect::<Result<Vec<_>>>()?;
    let parameters = function.blocks.iter().map(|b| b.parameter.is_some()).collect::<Vec<_>>();
    let region = TaskLoopRegion::derive(&edges, &parameters, 0)?;
    let state = function.blocks[region.header as usize].parameter
        .ok_or_else(|| anyhow!("X1 task header has no state"))?;
    let mut state_paths = Vec::new();
    paths(&function.values[state.0 as usize].semantic, &mut Vec::new(), &mut state_paths)?;
    ensure!(state_paths.len() == 1, "X1 header does not have exactly one task loan");
    let path = state_paths.pop().unwrap();
    let mut expected_entry = vec![1]; expected_entry.extend(&path);
    ensure!(entry[0] == expected_entry, "X1 task is not the selected helper's user-state lane");
    let root = PrivateTaskRoot::Parameter { definition: function.definition, path: entry[0].clone() };
    Ok(Some(PrivateTaskLoop { definition: function.definition, region, path,
        entry_path: entry.pop().unwrap(), root }))
}
pub(crate) fn seed(plan: &PrivateTaskLoop) -> TaskFields {
    BTreeMap::from([(plan.entry_path.clone(),plan.root.clone())])
}
fn field(fields: &TaskFields, ordinal: u16) -> TaskFields {
    fields.iter().filter_map(|(path, root)|
        (path.first() == Some(&ordinal)).then(|| (path[1..].to_vec(),root.clone()))).collect()
}

pub(crate) fn instruction(function: &PrivateFunction, plan: &PrivateTaskLoop,
    values: &BTreeMap<PrivateValueId,TaskFields>, block: u32, ordinal: u32,
    inst: &PrivateInstruction) -> Result<TaskFields> {
    let input = |i: usize| -> Result<&TaskFields> {
        values.get(inst.inputs.get(i).ok_or_else(|| anyhow!("X1 task input absent"))?)
            .ok_or_else(|| anyhow!("X1 task SSA input absent"))
    };
    let has_lane = inst.inputs.iter().any(|value|
        values.get(value).is_some_and(|fields| fields.values().any(|root| root == &plan.root)));
    // LogicalField is a non-executing source alias, including the entry's state
    // extraction. Every actual loan use and materialized step packing stays in R.
    if has_lane && !matches!(inst.operation, Op::LogicalField(_)) {
        ensure!(plan.region.blocks.contains(&block), "X1 task use lies outside the step region");
        ensure!(matches!(inst.operation, Op::Product | Op::Store {
            operation: P::ReadTask | P::BorrowField0 | P::BorrowField1 | P::TakeField0 | P::TakeField1, .. }),
            "X1 task loan escapes through an operation");
    }
    let result = match &inst.operation {
        Op::Product => {
            let mut output = TaskFields::new();
            for (ordinal, value) in inst.inputs.iter().enumerate() {
                for (path, root) in values.get(value).ok_or_else(|| anyhow!("X1 product task input absent"))? {
                    let mut full = vec![u16::try_from(ordinal)?]; full.extend(path);
                    output.insert(full,root.clone());
                }
            }
            output
        }
        Op::LogicalField(ordinal) => field(input(0)?,*ordinal),
        Op::Store { operation: P::Import, .. } => BTreeMap::from([(vec![],
            PrivateTaskRoot::Import { definition: function.definition, instruction: ordinal })]),
        Op::Store { operation: P::ReadTask, .. } => {
            let fields = input(0)?;
            ensure!(fields.len() == 1 && fields.contains_key(&vec![0]),
                "X1 task read lost its exact task input");
            TaskFields::new()
        }
        Op::Store { operation: operation @ (P::BorrowField0 | P::BorrowField1 | P::TakeField0 | P::TakeField1), contract } => {
            let selected = contract.selected.as_ref().ok_or_else(|| anyhow!("X1 task projection has no selected field"))?;
            let output = field(input(0)?,selected.ordinal);
            if matches!(operation, P::TakeField0 | P::TakeField1) && !output.is_empty() {
                // T1-4b: the task remains the exact loan, while the unique arena
                // ticket is consumed separately by sequence_ownership.
                ensure!(output.len() == 1 && output.values().all(|root| root == &plan.root)
                    && plan.region.blocks.contains(&block), "X1 mixed take has a different task loan");
            }
            output
        }
        _ => TaskFields::new(),
    };
    let mut expected = Vec::new();
    paths(&function.values[inst.result.0 as usize].semantic,&mut Vec::new(),&mut expected)?;
    ensure!(result.keys().cloned().collect::<Vec<_>>() == expected,
        "X1 task result lost its complete semantic fields");
    ensure!(result.len() <= 1, "X1 loop carries two task loans");
    Ok(result)
}

pub(crate) fn header_transfer(plan: &PrivateTaskLoop, fields: &TaskFields) -> Result<()> {
    ensure!(fields.len() == 1 && fields.get(&plan.path) == Some(&plan.root),
        "X1 loop transfer changed the declared task loan");
    Ok(())
}
