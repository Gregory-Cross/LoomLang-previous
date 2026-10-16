//! X1's closed step region. The input is a complete checked CFG, not a fixture name.
use anyhow::{Result, anyhow, ensure};
use std::collections::BTreeSet;
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{InstId, ValueId};
use crate::lir::inst::{Instruction, InstructionData, Terminator};
use crate::lir::module::{LirModule, OwnershipClass};
use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::{ParameterOwnership, P0S2Operation};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TaskLoopRegion {
    pub(crate) header: u32,
    pub(crate) exit: u32,
    pub(crate) blocks: BTreeSet<u32>,
}

impl TaskLoopRegion {
    /// R(h) = dom(h) minus dom(h + 1), including exit-producing arms.
    /// S1: one header. S2: a dominated exit join, with no return into R.
    /// S3: every step-region successor is in R or is the exit join, and only
    /// the header can be entered from outside R.
    pub(crate) fn derive(edges: &[Vec<u32>], has_parameter: &[bool], entry: u32) -> Result<Self> {
        let count = edges.len();
        ensure!(count != 0 && has_parameter.len() == count && (entry as usize) < count,
            "X1 task region has an invalid CFG population");
        let mut predecessors = vec![BTreeSet::new(); count];
        for (source, targets) in edges.iter().enumerate() {
            for &target in targets {
                ensure!((target as usize) < count, "X1 task region edge target is absent");
                predecessors[target as usize].insert(u32::try_from(source)?);
            }
        }
        let mut reachable = BTreeSet::new();
        let mut pending = vec![entry];
        while let Some(block) = pending.pop() {
            if reachable.insert(block) { pending.extend(&edges[block as usize]); }
        }
        ensure!(reachable.len() == count, "X1 task region has a disconnected CFG");
        let mut dominance = vec![reachable.clone(); count];
        dominance[entry as usize] = BTreeSet::from([entry]);
        loop {
            let mut changed = false;
            for block in 0..count {
                if block == entry as usize { continue; }
                let mut incoming = predecessors[block].iter();
                let first = incoming.next().ok_or_else(|| anyhow!("X1 task region lacks a predecessor"))?;
                let mut next = dominance[*first as usize].clone();
                for predecessor in incoming {
                    next = next.intersection(&dominance[*predecessor as usize]).copied().collect();
                }
                next.insert(u32::try_from(block)?);
                if next != dominance[block] { dominance[block] = next; changed = true; }
            }
            if !changed { break; }
        }
        let mut headers = BTreeSet::new();
        for (source, targets) in edges.iter().enumerate() {
            for target in targets {
                if dominance[source].contains(target) { headers.insert(*target); }
            }
        }
        ensure!(headers.len() == 1, "X1 task region requires one loop header (S1)");
        let header = *headers.iter().next().unwrap();
        let exit = header.checked_add(1).ok_or_else(|| anyhow!("X1 task exit ordinal overflow"))?;
        ensure!(header != entry && (exit as usize) < count && has_parameter[exit as usize]
            && dominance[exit as usize].contains(&header),
            "X1 task exit is not the strictly dominated next join (S2)");
        let blocks = dominance.iter().enumerate().filter_map(|(block, dominators)| {
            (dominators.contains(&header) && !dominators.contains(&exit))
                .then_some(u32::try_from(block).ok()).flatten()
        }).collect::<BTreeSet<_>>();
        for (source, targets) in edges.iter().enumerate() {
            let source = u32::try_from(source)?;
            for target in targets {
                ensure!(!blocks.contains(&source) || blocks.contains(target) || *target == exit,
                    "X1 task step region has a non-exit outgoing edge (S3)");
                ensure!(blocks.contains(&source) || !blocks.contains(target) || *target == header,
                    "X1 task step region has a non-header incoming edge (S3)");
            }
        }
        let mut seen = BTreeSet::new();
        let mut pending = vec![exit];
        while let Some(block) = pending.pop() {
            ensure!(!blocks.contains(&block), "X1 task exit returns into the step region (S2)");
            if seen.insert(block) { pending.extend(&edges[block as usize]); }
        }
        Ok(Self { header, exit, blocks })
    }
}

pub(crate) fn physical_region(function: &LirFunction) -> Result<TaskLoopRegion> {
    let edges = function.blocks.iter().map(|(_, block)| {
        Ok(match &block.terminator.as_ref().ok_or_else(|| anyhow!("X1 task block is unterminated"))?.operation {
            Terminator::Jump { target, .. } => vec![target.as_u32()],
            Terminator::Branch { then_target, else_target, .. } => vec![then_target.as_u32(),else_target.as_u32()],
            Terminator::Return { .. } | Terminator::Trap { .. } | Terminator::Unreachable => vec![],
            _ => return Err(anyhow!("X1 task loop has an unsupported terminator")),
        })
    }).collect::<Result<Vec<_>>>()?;
    let parameters = function.blocks.iter().map(|(_,block)| !block.params.is_empty()).collect::<Vec<_>>();
    TaskLoopRegion::derive(&edges, &parameters,
        function.entry_block.ok_or_else(|| anyhow!("X1 task loop has no entry"))?.as_u32())
}

pub(crate) fn is_task(module: &LirModule, function: &LirFunction, value: ValueId) -> bool {
    function.values.get(value).is_some_and(|data|
        module.representations.entries.get(data.representation).is_some_and(|row|
            row.kind.is_p0_i64_sequence() && row.ownership == OwnershipClass::BorrowableReference))
}

/// Independently join every projected loan to an exact Import or borrowed entry
/// parameter. A matching root field alone is not sufficient authority.
pub(crate) fn exact_root(function: &LirFunction, mut value: ValueId) -> Result<BorrowRoot> {
    let mut seen = BTreeSet::new();
    let mut expected = None;
    loop {
        ensure!(seen.insert(value), "X1 task projection chain is cyclic");
        let data = function.values.get(value).ok_or_else(|| anyhow!("X1 task value absent"))?;
        ensure!(data.lir_type == crate::lir::types::LirType::EnvironmentRef,
            "X1 task leaf has the wrong physical carrier");
        ensure!(matches!(data.ownership, ValueOwnership::Borrowed { .. }), "X1 task leaf became owned");
        let atom = data.ownership_atom.expand().ok_or_else(|| anyhow!("X1 task atom absent"))?;
        let atom = function.ownership_provenance.atoms.get(atom).ok_or_else(|| anyhow!("X1 task atom missing"))?;
        ensure!(atom.representation == Some(data.representation), "X1 task atom representation differs");
        let OwnershipAtomOrigin::Borrowed { region } = atom.origin else {
            return Err(anyhow!("X1 task atom became owned"));
        };
        let borrow = function.ownership_provenance.regions.get(region)
            .ok_or_else(|| anyhow!("X1 task region absent"))?;
        if let Some(root) = expected { ensure!(borrow.root == root, "X1 task projection changed its root"); }
        else { expected = Some(borrow.root); }
        match borrow.origin {
            BorrowOrigin::Projection { source, component } => {
                let bundle = function.ownership_provenance.bundles.get(source)
                    .ok_or_else(|| anyhow!("X1 task projection source bundle absent"))?;
                let input = *bundle.values.get(usize::from(component))
                    .ok_or_else(|| anyhow!("X1 task projection component absent"))?;
                let ValueDefinition::InstructionResult { instruction, index } = data.definition else {
                    return Err(anyhow!("X1 task projection is not its instruction result"));
                };
                let producing = function.instructions.get(instruction)
                    .ok_or_else(|| anyhow!("X1 task projection instruction absent"))?;
                let Instruction::P0Project { source: actual, values, .. } = &producing.operation else {
                    return Err(anyhow!("X1 task projection has a different producer"));
                };
                ensure!(*actual == source && producing.results.get(usize::from(index)) == Some(&value)
                    && values.get(usize::from(index)) == Some(&input),
                    "X1 task projection lost its exact selected input/result association");
                let input_data = function.values.get(input).ok_or_else(|| anyhow!("X1 task parent value absent"))?;
                ensure!(input_data.representation == data.representation, "X1 task projection changed its representation");
                let input_atom = input_data.ownership_atom.expand().and_then(|atom|
                    function.ownership_provenance.atoms.get(atom))
                    .ok_or_else(|| anyhow!("X1 task parent atom absent"))?;
                let OwnershipAtomOrigin::Borrowed { region: parent } = input_atom.origin else {
                    return Err(anyhow!("X1 task parent is not a loan"));
                };
                ensure!(borrow.parent.expand() == Some(parent), "X1 task projection parent is not its input region");
                value = input;
            }
            BorrowOrigin::Parameter { parameter } => {
                let root = BorrowRoot::ExternalParameter { parameter };
                let entry = function.entry_block.ok_or_else(|| anyhow!("X1 task entry absent"))?;
                ensure!(borrow.root == root && borrow.parent.is_none()
                    && data.definition == (ValueDefinition::BlockParameter { block: entry, index: parameter })
                    && function.blocks[entry].params.get(usize::from(parameter)) == Some(&value)
                    && function.abi_signature.params.get(usize::from(parameter)).is_some_and(|p|
                        p.ownership == ParameterOwnership::Borrowed && p.representation == data.representation),
                    "X1 task lost its exact borrowed entry lane");
                return Ok(root);
            }
            BorrowOrigin::P0TaskImport { instruction } => {
                let root = BorrowRoot::P0TaskImport { instruction };
                ensure!(borrow.root == root && borrow.parent.is_none()
                    && data.definition == (ValueDefinition::InstructionResult { instruction, index: 0 })
                    && function.instructions.get(instruction).is_some_and(|i|
                        matches!(i.operation, Instruction::P0S2 { operation: P0S2Operation::Import, .. })
                            && i.results.as_slice() == [value]),
                    "X1 task lost its exact host Import");
                return Ok(root);
            }
            _ => return Err(anyhow!("X1 task has an unsupported loan origin")),
        }
    }
}

fn loan_parameters(module: &LirModule, function: &LirFunction) -> Result<Vec<usize>> {
    let mut parameters = Vec::new();
    for (index, contract) in function.abi_signature.params.iter().enumerate() {
        if module.representations.entries.get(contract.representation).is_some_and(|r|
            r.kind.is_p0_i64_sequence() && r.ownership == OwnershipClass::BorrowableReference) {
            ensure!(contract.ownership == ParameterOwnership::Borrowed, "X1 task lane is not borrowed");
            ensure!(contract.ty == crate::lir::types::LirType::EnvironmentRef,
                "X1 task parameter has the wrong physical carrier");
            parameters.push(index);
        }
    }
    Ok(parameters)
}

fn lending_call(module: &LirModule, function: &LirFunction, id: InstId, operation: &Instruction, value: ValueId) -> Result<bool> {
    let (arguments, candidates): (&[ValueId],Vec<&LirFunction>) = match operation {
        Instruction::CallStatic { function, args } => (args.as_slice(), vec![module.functions.get(*function)
            .ok_or_else(|| anyhow!("X1 lending call target is missing"))?]),
        Instruction::CallIndirect { callee, signature, arguments } => {
            let direct = function.values.get(*callee).and_then(|data| {
                let ValueDefinition::InstructionResult { instruction, index: 0 } = data.definition else { return None; };
                let producing = function.instructions.get(instruction)?;
                let Instruction::FunctionRef { function: target } = producing.operation else { return None; };
                (producing.results.as_slice() == [*callee]).then_some(target)
            });
            let target_ids = if let Some(target) = direct { vec![target] }
                else if let Some(source) = &module.private_p0_s1 {
                    source.task_call_targets(module, function, id)?
                } else { return Ok(false); };
            let signature = module.abi_signatures.get(*signature)
                .ok_or_else(|| anyhow!("X1 lending signature is missing"))?;
            let mut targets = Vec::new();
            for target in target_ids {
                let target = module.functions.get(target)
                    .ok_or_else(|| anyhow!("X1 indirect lending target is missing"))?;
                if &target.abi_signature != signature { return Ok(false); }
                targets.push(target);
            }
            (arguments.as_slice(), targets)
        }
        _ => return Ok(false),
    };
    let positions = arguments.iter().enumerate().filter_map(|(i,v)| (*v == value).then_some(i)).collect::<Vec<_>>();
    if positions.len() != 1 || candidates.is_empty() { return Ok(false); }
    for target in candidates {
        if loan_parameters(module,target)? != positions || physical_region(target).is_err() { return Ok(false); }
        if target.abi_signature.returns.iter().any(|r| module.representations.entries[r.representation].ownership
            == OwnershipClass::BorrowableReference && module.representations.entries[r.representation].kind.is_p0_i64_sequence()) {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn validate_instruction(module: &LirModule, function: &LirFunction,
    id: InstId, instruction: &InstructionData) -> Result<()> {
    for value in crate::lir::ownership_validator::instruction_operands(&instruction.operation) {
        if !is_task(module,function,value) { continue; }
        let root = exact_root(function,value)?;
        if matches!(root,BorrowRoot::ExternalParameter { .. }) {
            let parameters = loan_parameters(module,function)?;
            ensure!(parameters.len() == 1, "X1 function has two task lanes");
            let region = physical_region(function)?;
            let blocks = function.blocks.iter().filter_map(|(block,data)| data.instructions.contains(&id).then_some(block))
                .collect::<Vec<_>>();
            ensure!(blocks.len() == 1 && region.blocks.contains(&blocks[0].as_u32()),
                "X1 task use lies outside the step region");
        }
        match &instruction.operation {
            Instruction::P0S2 { operation: P0S2Operation::ReadTask, operands } if operands.first() == Some(&value) => {},
            Instruction::P0Project { values, owner, .. } if values.contains(&value) => {
                let position = values.iter().position(|v| *v == value).unwrap();
                let result = *instruction.results.get(position).ok_or_else(|| anyhow!("X1 task projection result absent"))?;
                ensure!(is_task(module,function,result) && exact_root(function,result)? == root,
                    "X1 projection changed its task loan");
                if let Some(arena) = owner {
                    ensure!(*arena != value
                        && module.representations.entries[function.values[*arena].representation].kind.is_p0_i64_sequence()
                        && module.representations.entries[function.values[*arena].representation].ownership == OwnershipClass::Managed
                        && matches!(function.values[*arena].ownership,ValueOwnership::Owned { .. }),
                        "X1 mixed take does not exclusively take the distinct arena");
                }
            }
            Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
                if matches!(root,BorrowRoot::P0TaskImport { .. }) && lending_call(module,function,id,&instruction.operation,value)? => {},
            _ => return Err(anyhow!("X1 task loan escapes through an instruction")),
        }
    }
    Ok(())
}

pub(crate) fn validate_function(module: &LirModule, function: &LirFunction) -> Result<()> {
    if let Some(source) = &module.private_p0_s1 {
        source.validate_scan_preparations(&module.selected_target)?;
    }
    let parameters = loan_parameters(module,function)?;
    let region = if !parameters.is_empty() {
        ensure!(parameters.len() == 1, "X1 function has two task lanes");
        Some(physical_region(function)?)
    } else { None };
    for (value, _) in function.values.iter() {
        if is_task(module,function,value) { exact_root(function,value)?; }
    }
    for (id,instruction) in function.instructions.iter() { validate_instruction(module,function,id,instruction)?; }
    for (id,block) in function.blocks.iter() {
        if let Some(terminator) = &block.terminator {
            let terminator = &terminator.operation;
            ensure!(!matches!(terminator,Terminator::Return { .. })
                || !region.as_ref().is_some_and(|r| r.blocks.contains(&id.as_u32())),
                "X1 normal return bypasses the loop exit join");
            for value in crate::lir::ownership_validator::terminator_operands(terminator) {
                ensure!(!is_task(module,function,value), "X1 task representation cannot enter an edge or terminator");
            }
            for &value in &block.params {
                if is_task(module,function,value) {
                    ensure!(parameters.len() == 1 && Some(function.values[value].definition.clone()) ==
                        function.entry_block.map(|entry| ValueDefinition::BlockParameter { block: entry,
                            index: u16::try_from(parameters[0]).unwrap_or(u16::MAX) }),
                        "X1 task loan became a join parameter");
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn shape() -> (Vec<Vec<u32>>, Vec<bool>) {
        // Entry 0 -> header 1; exit 2; continue arm 3; two exit arms 4,5.
        (vec![vec![1], vec![3,4,5], vec![], vec![1], vec![2], vec![2]],
         vec![true,true,true,false,false,false])
    }
    #[test]
    fn x1_r3_region_includes_exit_arms_and_excludes_exit_join() {
        let (edges, parameters) = shape();
        let region = TaskLoopRegion::derive(&edges, &parameters, 0).unwrap();
        assert_eq!(region.header, 1);
        assert_eq!(region.exit, 2);
        assert_eq!(region.blocks, BTreeSet::from([1,3,4,5]));
    }
    #[test]
    fn x1_r3_region_refuses_an_escaping_step_edge() {
        let (mut edges, mut parameters) = shape();
        edges.push(vec![]); parameters.push(false);
        edges[0].push(6); edges[3].push(6);
        assert!(TaskLoopRegion::derive(&edges, &parameters, 0).unwrap_err().to_string().contains("S3"));
    }
    #[test]
    fn x1_r3_region_refuses_a_path_from_exit_to_step() {
        let (mut edges, parameters) = shape(); edges[2].push(3);
        assert!(TaskLoopRegion::derive(&edges, &parameters, 0).is_err());
    }
    #[test]
    fn x1_r3_region_refuses_an_exit_without_a_parameter() {
        let (edges, mut parameters) = shape(); parameters[2] = false;
        assert!(TaskLoopRegion::derive(&edges, &parameters, 0).unwrap_err().to_string().contains("S2"));
    }
}
