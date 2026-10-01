//! Borrow only the ordered-failure input for the additional completed route.
//! The historical projection helpers retain their owned-output contracts.
use super::*;
use crate::compiler::effect_preparation::TopologyBoundOperationalBoundId;
use crate::compiler::effect_preparation::effect_control::{
    DefinitionOperationalSummaryCompleteness, OperationalEquationRequirement,
    ResolvedControlEquationId,
};

// Selection exposes immutable inputs only. This scan retains current_projection's
// validity rule without constructing, sorting or deduplicating its output list.
pub(in super::super) fn validate_control_requirements<E>(
    completeness: &DefinitionOperationalSummaryCompleteness,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), Error<E>> {
    charge(1).map_err(Error::Work)?; // Inspect the retained completeness record.
    match completeness {
        DefinitionOperationalSummaryCompleteness::Complete
        | DefinitionOperationalSummaryCompleteness::ConservativeUnknown => {}
        DefinitionOperationalSummaryCompleteness::EquationDependent {
            required_equations, ..
        } => {
            for requirement in required_equations.iter() {
                charge(1).map_err(Error::Work)?;
                match requirement {
                    OperationalEquationRequirement::CurrentCallableMember(_)
                    | OperationalEquationRequirement::Control { .. }
                    | OperationalEquationRequirement::CurrentControl(_) => {}
                    OperationalEquationRequirement::CallableMember { .. } => {
                        return Err(EndpointPropagationError::SourceTopologyMismatch.into());
                    }
                }
            }
        }
    }
    Ok(())
}

pub(in super::super) fn control<'a, E>(
    base: &'a EndpointRefinementTransaction,
    equation: ResolvedControlEquationId,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<&'a OrderedFailureExpr, Error<E>> {
    charge(1).map_err(Error::Work)?; // Select the actual source authority.
    let super::super::super::super::Ea3dResolvedAuthority::ControlBearing(ready) =
        &base.source.authority
    else {
        return Err(EndpointPropagationError::SourceTopologyMismatch.into());
    };
    charge(1).map_err(Error::Work)?; // Look up the retained control projection.
    let (failure, completeness) = ready
        .control
        .current_failure_seed_inputs(equation)
        .map_err(|_| Error::Source(EndpointPropagationError::SourceTopologyMismatch))?;
    // Only the unmetered selection error is mapped above. A denied scan debit
    // stays Error::Work, including refusals after earlier visits succeeded.
    validate_control_requirements(completeness, charge)?;
    Ok(failure)
}

pub(in super::super) fn topology_bound<'a, E>(
    base: &'a EndpointRefinementTransaction,
    bound: TopologyBoundOperationalBoundId,
    charge: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<&'a OrderedFailureExpr, Error<E>> {
    charge(1).map_err(Error::Work)?; // Select the actual owning bound table.
    let bounds = match &base.source.authority {
        super::super::super::super::Ea3dResolvedAuthority::PassThrough(ready) => {
            ready.prepared.bounds()
        }
        super::super::super::super::Ea3dResolvedAuthority::ControlBearing(ready) => {
            ready.control.bounds()
        }
    };
    charge(1).map_err(Error::Work)?; // Checked indexed record lookup.
    let record = bounds
        .record(bound)
        .ok_or(EndpointPropagationError::SourceTopologyMismatch)?;
    Ok(&record.contract().summary().failure.ordered_failures)
}
