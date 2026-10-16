//! R21 checked borrowing-projection publication. This pins one local owning
//! root/field relation; it does not issue source loan or SCAN admission authority.
use super::{Interpreter, InterpreterFrame, RuntimeValue};
use crate::lir::function::{LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BorrowRegionId, InstId, OwnershipAtomId, ValueId};
use crate::lir::inst::Instruction;
use crate::lir::module::LirModule;
use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::p0_s2::{P0S2Failure as Failure, P0S2PreparedBacking};
use crate::lir::types::{BorrowSource, LirType};
use crate::pcg::private_p0_s1::PrivateP0S1Operation;

fn root_chain(
    function: &LirFunction,
    mut region: BorrowRegionId,
    root: OwnershipAtomId,
) -> Result<(), Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let mut remaining = function.ownership_provenance.regions.len();
    loop {
        if remaining == 0 {
            return Err(bad);
        }
        remaining -= 1;
        let row = function
            .ownership_provenance
            .regions
            .get(region)
            .ok_or(bad)?;
        if row.root != BorrowRoot::OwnedAtom(root) {
            return Err(bad);
        }
        match row.parent.expand() {
            Some(parent) => region = parent,
            None => return Ok(()),
        }
    }
}
struct BorrowInputs<'function> {
    inputs: &'function [ValueId],
    results: &'function [ValueId],
}
fn inputs<'function>(
    module: &LirModule,
    function: &'function LirFunction,
    instruction: InstId,
    frame: &InterpreterFrame,
    store: &P0S2PreparedBacking,
) -> Result<BorrowInputs<'function>, Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let data = function.instructions.get(instruction).ok_or(bad)?;
    let Instruction::P0Project {
        source,
        schema,
        primitive,
        field,
        values,
        owner: None,
    } = &data.operation
    else {
        return Err(bad);
    };
    let expected = match primitive {
        PrivateP0S1Operation::BorrowField0 => 0,
        PrivateP0S1Operation::BorrowField1 => 1,
        _ => return Err(bad),
    };
    if *field != expected || values.is_empty() || values.len() != data.results.len() {
        return Err(bad);
    }
    let bundle = function
        .ownership_provenance
        .bundles
        .get(*source)
        .ok_or(bad)?;
    let schema_data = module.representations.entries.get(*schema).ok_or(bad)?;
    let aggregate = schema_data.aggregate.as_ref().ok_or(bad)?;
    let ranges = aggregate.logical_field_ranges.as_ref().ok_or(bad)?;
    if bundle.representation != *schema
        || aggregate.fields.len() != 2
        || ranges.len() != 2
        || ranges[0].start != 0
        || ranges[0].end != ranges[1].start
        || ranges[1].end != bundle.values.len()
        || bundle.values.len() != schema_data.components.len()
        || bundle.field_atoms.len() != bundle.values.len()
        || bundle.values.get(ranges[*field as usize].clone()) != Some(values.as_slice())
    {
        return Err(bad);
    }
    for (index, value) in bundle.values.iter().enumerate() {
        let row = function.values.get(*value).ok_or(bad)?;
        if row.lir_type != schema_data.components[index]
            || row.ownership_atom != bundle.field_atoms[index]
        {
            return Err(bad);
        }
    }
    for (index, (&input, &output)) in values.iter().zip(&data.results).enumerate() {
        if bundle.values.contains(&output)
            || data.results[..index].contains(&output)
            || frame.values.get(output).is_none()
            || frame.owned_values.values().any(|id| *id == Some(output))
        {
            return Err(bad);
        }
        let i = function.values.get(input).ok_or(bad)?;
        let o = function.values.get(output).ok_or(bad)?;
        if i.lir_type != o.lir_type
            || i.representation != o.representation
            || o.definition
                != (ValueDefinition::InstructionResult {
                    instruction,
                    index: u16::try_from(index).map_err(|_| bad)?,
                })
        {
            return Err(bad);
        }
        if i.lir_type == LirType::EnvironmentRef {
            if module.representations.entries.get(i.representation).ok_or(bad)?.ownership
                == crate::lir::module::OwnershipClass::BorrowableReference
            {
                task::check(module, function, input, output, *source,
                    u16::try_from(ranges[*field as usize].start + index).map_err(|_| bad)?, frame, store)?;
                continue;
            }
            if !module
                .representations
                .entries
                .get(i.representation)
                .ok_or(bad)?
                .kind
                .is_p0_i64_sequence()
                || o.ownership
                    != (ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    })
            {
                return Err(bad);
            }
            let atom = i.ownership_atom.expand().ok_or(bad)?;
            let row = function.ownership_provenance.atoms.get(atom).ok_or(bad)?;
            if row.representation != Some(i.representation) {
                return Err(bad);
            }
            let (root, parent) = match (i.ownership, row.origin) {
                (ValueOwnership::Owned { .. }, OwnershipAtomOrigin::Owned { .. }) => (atom, None),
                (
                    ValueOwnership::Borrowed {
                        source: BorrowSource::Projection,
                    },
                    OwnershipAtomOrigin::Borrowed { region },
                ) => {
                    let BorrowRoot::OwnedAtom(root) = function
                        .ownership_provenance
                        .regions
                        .get(region)
                        .ok_or(bad)?
                        .root
                    else {
                        return Err(bad);
                    };
                    root_chain(function, region, root)?;
                    (root, Some(region))
                }
                _ => return Err(bad),
            };
            let Some(Some(RuntimeValue::P0S2Owner(token))) = frame.values.get(input) else {
                return Err(bad);
            };
            let owner = frame.owned_values.get(root).and_then(|v| *v).ok_or(bad)?;
            let owner_data = function.values.get(owner).ok_or(bad)?;
            let root_data = function.ownership_provenance.atoms.get(root).ok_or(bad)?;
            if owner_data.ownership_atom.expand() != Some(root)
                || owner_data.representation != i.representation
                || owner_data.lir_type != LirType::EnvironmentRef
                || !matches!(owner_data.ownership, ValueOwnership::Owned { .. })
                || root_data.representation != Some(i.representation)
                || !matches!(root_data.origin, OwnershipAtomOrigin::Owned { .. })
                || frame.values.get(owner) != Some(&Some(RuntimeValue::P0S2Owner(*token)))
            {
                return Err(bad);
            }
            Interpreter::scan_write_owner_binding(function, owner, *token, frame)?;
            store.source_check_frame_owner(*token)?;
            let out_atom = o.ownership_atom.expand().ok_or(bad)?;
            let out_row = function
                .ownership_provenance
                .atoms
                .get(out_atom)
                .ok_or(bad)?;
            if out_row.representation != Some(o.representation) {
                return Err(bad);
            }
            let OwnershipAtomOrigin::Borrowed { region } = out_row.origin else {
                return Err(bad);
            };
            let r = function
                .ownership_provenance
                .regions
                .get(region)
                .ok_or(bad)?;
            if r.root != BorrowRoot::OwnedAtom(root)
                || r.parent.expand() != parent
                || r.origin
                    != (BorrowOrigin::Projection {
                        source: *source,
                        component: u16::try_from(ranges[*field as usize].start + index)
                            .map_err(|_| bad)?,
                    })
            {
                return Err(bad);
            }
            root_chain(function, region, root)?;
            if !matches!(
                frame.values.get(output),
                Some(None | Some(RuntimeValue::P0S2Owner(_)))
            ) {
                return Err(bad);
            }
        } else {
            let repr = match i.lir_type {
                LirType::I64 => module.representations.builtins.machine_i64,
                LirType::Bool => module.representations.builtins.boolean,
                _ => return Err(bad),
            };
            if i.representation != repr
                || i.ownership != ValueOwnership::Trivial
                || o.ownership != ValueOwnership::Trivial
                || i.ownership_atom.expand().is_some()
                || o.ownership_atom.expand().is_some()
                || !matches!(frame.values.get(input), Some(Some(RuntimeValue::I64(_))))
                || !matches!(
                    frame.values.get(output),
                    Some(None | Some(RuntimeValue::I64(_)))
                )
            {
                return Err(bad);
            }
        }
    }
    Ok(BorrowInputs {
        inputs: values,
        results: &data.results,
    })
}
pub(super) fn preflight(
    module: &LirModule,
    function: &LirFunction,
    instruction: InstId,
    frame: &InterpreterFrame,
    store: &P0S2PreparedBacking,
) -> Result<(), Failure> {
    inputs(module, function, instruction, frame, store).map(|_| ())
}
pub(super) struct CheckedScanBorrowPublication<'function, 'frame> {
    frame: &'frame mut InterpreterFrame,
    _module: &'function LirModule,
    _function: &'function LirFunction,
    _store: &'frame P0S2PreparedBacking,
    inputs: BorrowInputs<'function>,
}
impl<'function, 'frame> CheckedScanBorrowPublication<'function, 'frame> {
    pub(super) fn prepare(
        module: &'function LirModule,
        function: &'function LirFunction,
        instruction: InstId,
        frame: &'frame mut InterpreterFrame,
        store: &'frame P0S2PreparedBacking,
    ) -> Result<Self, Failure> {
        let inputs = inputs(module, function, instruction, frame, store)?;
        Ok(Self {
            frame,
            _module: module,
            _function: function,
            _store: store,
            inputs,
        })
    }
    pub(super) fn commit(self) {
        // Every result/input cell is secured under the exclusive frame borrow.
        // Only fixed I64/owner/task-token variants passed the full preflight. No owned
        // atom, generation, kernel loan or payload is created/moved here.
        for (&input, &output) in self.inputs.inputs.iter().zip(self.inputs.results) {
            let value = self
                .frame
                .values
                .get(input)
                .unwrap()
                .as_ref()
                .unwrap()
                .clone();
            *self.frame.values.get_mut(output).unwrap() = Some(value);
        }
    }
}
#[cfg(test)]
mod tests;

pub(super) mod task;
#[cfg(test)]
mod r23_tests;
