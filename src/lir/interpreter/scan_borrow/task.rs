//! R23 local task-table projection association. No invocation brand or source
//! lifetime/admission authority is issued here. All traversals are bounded and
//! only existing immutable metadata/frame cells are inspected.
use super::{Failure, InterpreterFrame, RuntimeValue};
use crate::compiler::lowering_plan::PassingMode;
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BorrowRegionId, ValueBundleId, ValueId};
use crate::lir::inst::Instruction;
use crate::lir::module::{LirModule, OwnershipClass};
use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::p0_s2::P0S2PreparedBacking;
use crate::lir::types::{
    AbiParameterRole, BorrowSource, LirType, P0S2Operation, P0S2Token, ParameterOwnership,
};
use crate::pcg::private_p0_s1::PrivateP0S1Operation as P;

fn region(function: &LirFunction, value: ValueId) -> Result<BorrowRegionId, Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let data = function.values.get(value).ok_or(bad)?;
    let atom = data.ownership_atom.expand().ok_or(bad)?;
    let row = function.ownership_provenance.atoms.get(atom).ok_or(bad)?;
    if row.representation != Some(data.representation) {
        return Err(bad);
    }
    match row.origin {
        OwnershipAtomOrigin::Borrowed { region } => Ok(region),
        _ => Err(bad),
    }
}

/// Resolve one actual projected SSA link; a stored parent/root alone is not
/// correspondence. The entire immediate bundle and selected population agree.
fn projection_input(
    function: &LirFunction,
    module: &LirModule,
    value: ValueId,
    source: ValueBundleId,
    component: u16,
) -> Result<ValueId, Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let data = function.values.get(value).ok_or(bad)?;
    let ValueDefinition::InstructionResult { instruction, index } = data.definition else {
        return Err(bad);
    };
    let inst = function.instructions.get(instruction).ok_or(bad)?;
    let Instruction::P0Project {
        source: actual,
        schema,
        primitive,
        field,
        values,
        owner: None,
    } = &inst.operation
    else {
        return Err(bad);
    };
    let expected = match primitive {
        P::BorrowField0 => 0,
        P::BorrowField1 => 1,
        _ => return Err(bad),
    };
    let bundle = function
        .ownership_provenance
        .bundles
        .get(source)
        .ok_or(bad)?;
    let shape = module.representations.entries.get(*schema).ok_or(bad)?;
    let aggregate = shape.aggregate.as_ref().ok_or(bad)?;
    let ranges = aggregate.logical_field_ranges.as_ref().ok_or(bad)?;
    if *actual != source
        || *field != expected
        || aggregate.fields.len() != 2
        || ranges.len() != 2
        || ranges[0].start != 0
        || ranges[0].end != ranges[1].start
        || ranges[1].end != bundle.values.len()
        || bundle.representation != *schema
        || bundle.values.len() != shape.components.len()
        || bundle.field_atoms.len() != bundle.values.len()
        || bundle.values.get(ranges[*field as usize].clone()) != Some(values.as_slice())
        || inst.results.len() != values.len()
        || inst.results.get(usize::from(index)) != Some(&value)
        || ranges[*field as usize]
            .start
            .checked_add(usize::from(index))
            != Some(usize::from(component))
    {
        return Err(bad);
    }
    for (i, id) in bundle.values.iter().enumerate() {
        let item = function.values.get(*id).ok_or(bad)?;
        if item.lir_type != shape.components[i] || item.ownership_atom != bundle.field_atoms[i] {
            return Err(bad);
        }
    }
    values.get(usize::from(index)).copied().ok_or(bad)
}

fn root(
    function: &LirFunction,
    module: &LirModule,
    input: ValueId,
    frame: &InterpreterFrame,
    store: &P0S2PreparedBacking,
    token: P0S2Token,
) -> Result<(BorrowRoot, BorrowRegionId), Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    if !module
        .functions
        .get(frame.function)
        .is_some_and(|actual| std::ptr::eq(actual, function))
    {
        return Err(bad);
    }
    store.source_check_frame_task(token)?;
    let first = region(function, input)?;
    let expected = function
        .ownership_provenance
        .regions
        .get(first)
        .ok_or(bad)?
        .root;
    let mut value = input;
    // A valid chain consumes one actual SSA definition at each projection.
    // A cycle or an unbounded parent walk cannot pass this finite census.
    for _ in 0..function.values.len() {
        let data = function.values.get(value).ok_or(bad)?;
        let representation = module
            .representations
            .entries
            .get(data.representation)
            .ok_or(bad)?;
        if data.lir_type != LirType::EnvironmentRef
            || !representation.kind.is_p0_i64_sequence()
            || representation.ownership != OwnershipClass::BorrowableReference
            || representation.components.as_slice() != [LirType::EnvironmentRef]
            || representation.aggregate.is_some()
            || representation.passing != PassingMode::Direct
            || frame.values.get(value) != Some(&Some(RuntimeValue::P0S2Task(token)))
            || frame.owned_values.values().any(|id| *id == Some(value))
        {
            return Err(bad);
        }
        let r = function
            .ownership_provenance
            .regions
            .get(region(function, value)?)
            .ok_or(bad)?;
        if r.root != expected {
            return Err(bad);
        }
        match r.origin {
            BorrowOrigin::Parameter { parameter } => {
                let entry = function.entry_block.ok_or(bad)?;
                let signature = function
                    .abi_signature
                    .params
                    .get(usize::from(parameter))
                    .ok_or(bad)?;
                if data.ownership
                    != (ValueOwnership::Borrowed {
                        source: BorrowSource::Parameter(parameter),
                    })
                    || r.root != (BorrowRoot::ExternalParameter { parameter })
                    || r.parent.expand().is_some()
                    || data.definition
                        != (ValueDefinition::BlockParameter {
                            block: entry,
                            index: parameter,
                        })
                    || function
                        .blocks
                        .get(entry)
                        .and_then(|block| block.params.get(usize::from(parameter)))
                        != Some(&value)
                    || signature.role != AbiParameterRole::User
                    || signature.ownership != ParameterOwnership::Borrowed
                    || signature.ty != data.lir_type
                    || signature.representation != data.representation
                {
                    return Err(bad);
                }
                return Ok((expected, first));
            }
            BorrowOrigin::P0TaskImport { instruction } => {
                if data.ownership
                    != (ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    })
                    || r.root != (BorrowRoot::P0TaskImport { instruction })
                    || r.parent.expand().is_some()
                    || data.definition
                        != (ValueDefinition::InstructionResult {
                            instruction,
                            index: 0,
                        })
                {
                    return Err(bad);
                }
                let inst = function.instructions.get(instruction).ok_or(bad)?;
                let Instruction::P0S2 {
                    operation: P0S2Operation::Import,
                    operands,
                } = &inst.operation
                else {
                    return Err(bad);
                };
                if operands.len() != 1 || inst.results.as_slice() != [value] {
                    return Err(bad);
                }
                let slot = function.values.get(operands[0]).ok_or(bad)?;
                if slot.lir_type != LirType::I64
                    || slot.representation != module.representations.builtins.machine_i64
                    || slot.ownership != ValueOwnership::Trivial
                    || slot.ownership_atom.expand().is_some()
                {
                    return Err(bad);
                }
                let Some(Some(RuntimeValue::I64(slot))) = frame.values.get(operands[0]) else {
                    return Err(bad);
                };
                if store.source_task(*slot)? != token {
                    return Err(bad);
                }
                return Ok((expected, first));
            }
            BorrowOrigin::Projection { source, component } => {
                if data.ownership
                    != (ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    })
                {
                    return Err(bad);
                }
                let next = projection_input(function, module, value, source, component)?;
                if function.values.get(next).ok_or(bad)?.representation != data.representation
                    || r.parent.expand() != Some(region(function, next)?)
                {
                    return Err(bad);
                }
                value = next;
            }
            _ => return Err(bad),
        }
    }
    Err(bad)
}

pub(in crate::lir::interpreter) fn check(
    module: &LirModule,
    function: &LirFunction,
    input: ValueId,
    output: ValueId,
    source: ValueBundleId,
    component: u16,
    frame: &InterpreterFrame,
    store: &P0S2PreparedBacking,
) -> Result<(), Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let Some(Some(RuntimeValue::P0S2Task(token))) = frame.values.get(input) else {
        return Err(bad);
    };
    let (expected, parent) = root(function, module, input, frame, store, *token)?;
    let data = function.values.get(output).ok_or(bad)?;
    if data.ownership
        != (ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        })
    {
        return Err(bad);
    }
    let r = function
        .ownership_provenance
        .regions
        .get(region(function, output)?)
        .ok_or(bad)?;
    if r.root != expected
        || r.parent.expand() != Some(parent)
        || r.origin != (BorrowOrigin::Projection { source, component })
        || !matches!(
            frame.values.get(output),
            Some(None | Some(RuntimeValue::P0S2Task(_)))
        )
    {
        return Err(bad);
    }
    Ok(())
}
