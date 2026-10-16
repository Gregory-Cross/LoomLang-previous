//! R19 checked TAKE publication for an owner and plain scalar companions.
//! This is a runtime component, not source/loan authority or SCAN admission.
//! R24 also preserves checked local task companions. Source loans, task chains
//! through TAKE and complete SCAN admission remain held.
use super::{Interpreter, InterpreterFrame, RuntimeValue};
use crate::lir::function::{LirFunction, OwnedOrigin, ValueDefinition, ValueOwnership};
use crate::lir::ids::{InstId, OwnershipAtomId, ValueId};
use crate::lir::inst::Instruction;
use crate::lir::module::LirModule;
use crate::lir::provenance::{BorrowRoot, OwnershipAtomOrigin, OwnershipAtomSource};
use crate::lir::types::p0_s2::{P0S2Failure as Failure, P0S2PreparedBacking};
use crate::lir::types::{LirType, P0S2Token};
use crate::pcg::private_p0_s1::PrivateP0S1Operation;

struct TakeInputs<'function> {
    inputs: &'function [ValueId],
    results: &'function [ValueId],
    owner: ValueId,
    owner_atom: OwnershipAtomId,
    result_atom: OwnershipAtomId,
    taken: usize,
    token: P0S2Token,
}

fn inputs<'function>(
    module: &LirModule,
    function: &'function LirFunction,
    instruction: InstId,
    frame: &InterpreterFrame,
    store: &P0S2PreparedBacking,
) -> Result<TakeInputs<'function>, Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let data = function.instructions.get(instruction).ok_or(bad)?;
    let Instruction::P0Project {
        source,
        schema,
        primitive,
        field,
        values,
        owner: Some(owner),
    } = &data.operation
    else {
        return Err(bad);
    };
    let expected = match primitive {
        PrivateP0S1Operation::TakeField0 => 0,
        PrivateP0S1Operation::TakeField1 => 1,
        _ => return Err(bad),
    };
    if *field != expected || values.is_empty() || values.len() != data.results.len() {
        return Err(bad);
    }
    // Match the retained whole-bundle/range identity, never a zip-truncated
    // population or a reconstructed display name. Full recursive source/schema
    // validation is still the unchanged admission check, not this component.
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
        let metadata = function.values.get(*value).ok_or(bad)?;
        if metadata.lir_type != schema_data.components[index]
            || metadata.ownership_atom != bundle.field_atoms[index]
        {
            return Err(bad);
        }
    }
    let owner_data = function.values.get(*owner).ok_or(bad)?;
    let owner_atom = owner_data.ownership_atom.expand().ok_or(bad)?;
    let owner_provenance = function
        .ownership_provenance
        .atoms
        .get(owner_atom)
        .ok_or(bad)?;
    if owner_data.lir_type != LirType::EnvironmentRef
        || !module
            .representations
            .entries
            .get(owner_data.representation)
            .ok_or(bad)?
            .kind
            .is_p0_i64_sequence()
        || !matches!(owner_data.ownership, ValueOwnership::Owned { .. })
        || owner_provenance.representation != Some(owner_data.representation)
        || !matches!(owner_provenance.origin, OwnershipAtomOrigin::Owned { .. })
    {
        return Err(bad);
    }
    let Some(Some(RuntimeValue::P0S2Owner(token))) = frame.values.get(*owner) else {
        return Err(bad);
    };
    Interpreter::scan_write_owner_binding(function, *owner, *token, frame)?;
    store.source_check_frame_owner(*token)?;
    let root = |value: ValueId| -> Result<OwnershipAtomId, Failure> {
        let value = function.values.get(value).ok_or(bad)?;
        let atom = value.ownership_atom.expand().ok_or(bad)?;
        let provenance = function.ownership_provenance.atoms.get(atom).ok_or(bad)?;
        if provenance.representation != Some(value.representation) {
            return Err(bad);
        }
        match (value.ownership, provenance.origin) {
            (ValueOwnership::Owned { .. }, OwnershipAtomOrigin::Owned { .. }) => Ok(atom),
            (ValueOwnership::Borrowed { .. }, OwnershipAtomOrigin::Borrowed { region }) => {
                match function
                    .ownership_provenance
                    .regions
                    .get(region)
                    .ok_or(bad)?
                    .root
                {
                    BorrowRoot::OwnedAtom(root) => Ok(root),
                    _ => Err(bad),
                }
            }
            _ => Err(bad),
        }
    };
    let mut taken = None;
    let mut result_atom = None;
    for (index, (&input, &result)) in values.iter().zip(&data.results).enumerate() {
        // Every output is a distinct existing cell, disjoint from every live
        // input/owner. Check the complete suffix before transfer or publication.
        if result == *owner
            || values.contains(&result)
            || data.results[..index].contains(&result)
            || frame.values.get(result).is_none()
            || frame
                .owned_values
                .values()
                .any(|value| *value == Some(result))
        {
            return Err(bad);
        }
        let i = function.values.get(input).ok_or(bad)?;
        let o = function.values.get(result).ok_or(bad)?;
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
                super::scan_borrow::task::check(module, function, input, result, *source,
                    u16::try_from(ranges[*field as usize].start + index).map_err(|_| bad)?, frame, store)?;
                continue;
            }
            if i.representation != owner_data.representation
                || root(input)? != owner_atom
                || frame.values.get(input) != Some(&Some(RuntimeValue::P0S2Owner(*token)))
                || o.ownership
                    != (ValueOwnership::Owned {
                        origin: OwnedOrigin::CallResult,
                    })
                || taken.replace(index).is_some()
            {
                return Err(bad);
            }
            let atom = o.ownership_atom.expand().ok_or(bad)?;
            let metadata = function.ownership_provenance.atoms.get(atom).ok_or(bad)?;
            if atom == owner_atom
                || frame.owned_values.get(atom) != Some(&None)
                || metadata.representation != Some(o.representation)
                || !matches!(
                    metadata.origin,
                    OwnershipAtomOrigin::Owned {
                        source: OwnershipAtomSource::CallResult,
                        ..
                    }
                )
            {
                return Err(bad);
            }
            match frame.values.get(result) {
                Some(None) | Some(Some(RuntimeValue::P0S2Owner(_))) => {}
                _ => return Err(bad),
            }
            result_atom = Some(atom);
        } else {
            let scalar = match i.lir_type {
                LirType::I64 => module.representations.builtins.machine_i64,
                LirType::Bool => module.representations.builtins.boolean,
                _ => return Err(bad),
            };
            if i.representation != scalar
                || i.ownership != ValueOwnership::Trivial
                || o.ownership != ValueOwnership::Trivial
                || i.ownership_atom.expand().is_some()
                || o.ownership_atom.expand().is_some()
                || !matches!(frame.values.get(input), Some(Some(RuntimeValue::I64(_))))
            {
                return Err(bad);
            }
            // A scalar result must not overwrite a hidden owner carrier even
            // if its atom binding was malformed or absent.
            if !matches!(
                frame.values.get(result),
                Some(None) | Some(Some(RuntimeValue::I64(_)))
            ) {
                return Err(bad);
            }
        }
    }
    Ok(TakeInputs {
        inputs: values,
        results: &data.results,
        owner: *owner,
        owner_atom,
        result_atom: result_atom.ok_or(bad)?,
        taken: taken.ok_or(bad)?,
        token: *token,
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

pub(super) struct CheckedScanTakePublication<'function, 'frame> {
    _module: &'function LirModule,
    _function: &'function LirFunction,
    frame: &'frame mut InterpreterFrame,
    store: &'frame mut P0S2PreparedBacking,
    inputs: TakeInputs<'function>,
}
impl<'function, 'frame> CheckedScanTakePublication<'function, 'frame> {
    pub(super) fn prepare(
        module: &'function LirModule,
        function: &'function LirFunction,
        instruction: InstId,
        frame: &'frame mut InterpreterFrame,
        store: &'frame mut P0S2PreparedBacking,
    ) -> Result<Self, Failure> {
        let inputs = inputs(module, function, instruction, frame, store)?;
        Ok(Self {
            _module: module,
            _function: function,
            frame,
            store,
            inputs,
        })
    }
    pub(super) fn commit(self, #[cfg(test)] exhaust_transfer: bool) -> Result<P0S2Token, Failure> {
        let i = self.inputs;
        // The unchanged kernel rechecks generation/mode/loan/exhaustion before
        // its one effect. All following cells are secured by the exclusive
        // frame borrow and immutable instruction slices. RuntimeValue variants
        // copied here are fixed I64/owner/task tokens, never heap-owned buffers.
        // The checked task is only aliased; its generation and readonly root
        // remain unchanged. The guard pins all metadata until this commit.
        #[cfg(test)]
        let successor = if exhaust_transfer {
            self.store.source_transfer_exhausted_for_test(i.token)?
        } else {
            self.store.source_transfer(i.token)?
        };
        #[cfg(not(test))]
        let successor = self.store.source_transfer(i.token)?;
        for (index, (&input, &result)) in i.inputs.iter().zip(i.results).enumerate() {
            let value = if index == i.taken {
                RuntimeValue::P0S2Owner(successor)
            } else {
                self.frame
                    .values
                    .get(input)
                    .unwrap()
                    .as_ref()
                    .unwrap()
                    .clone()
            };
            *self.frame.values.get_mut(result).unwrap() = Some(value);
        }
        *self.frame.values.get_mut(i.owner).unwrap() = None;
        *self.frame.owned_values.get_mut(i.owner_atom).unwrap() = None;
        *self.frame.owned_values.get_mut(i.result_atom).unwrap() = Some(i.results[i.taken]);
        Ok(successor)
    }
}

#[cfg(test)]
mod tests;
