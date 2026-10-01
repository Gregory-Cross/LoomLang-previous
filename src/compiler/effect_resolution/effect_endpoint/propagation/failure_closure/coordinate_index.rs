//! Checked EA-4-B coordinate lookup without implicit access-path comparisons.

use super::super::*;
use super::Error;
use crate::compiler::effect_preparation::effect_control::ResolvedControlEquationId;
use crate::compiler::effect_resolution::{OperationalSccEquationSetId, ResolvedOperationalExprId};
use crate::compiler::effect_scc::OperationalSccId;
use std::collections::btree_map::Entry as BTreeEntry;

// Only fixed-size, typed scalar coordinates participate in map ordering.
// In particular the arm/child ordinal belongs to the key, not the path bucket.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ScalarKey {
    Definition(DefId),
    Expression(ResolvedOperationalExprId),
    SequenceChild(ResolvedOperationalExprId, u32),
    ChoiceRegion(ResolvedOperationalExprId),
    ChoiceArm(ResolvedOperationalExprId, u32),
    Invocation(ResolvedOperationalExprId),
    RecursiveInvocation(ResolvedOperationalExprId),
    CallableScc(OperationalSccId),
    CallableMember(OperationalSccEquationSetId, u32),
    ControlEquation(ResolvedControlEquationId),
    ControlOutcome(ResolvedControlEquationId, StableControlOutcomeKind),
    EndpointOutcomeProjection(DefId),
}

struct Entry<'a> {
    path: Option<&'a [u8]>,
    // This is the cell index in the immutable topology, never a bucket offset.
    original_index: usize,
}

pub(in super::super) struct CoordinateIndex<'a> {
    topology: &'a PropagationTopology,
    buckets: BTreeMap<ScalarKey, Vec<Entry<'a>>>,
}

fn split(anchor: &PropagatedLocalAnchor) -> (ScalarKey, Option<&[u8]>) {
    match anchor {
        PropagatedLocalAnchor::Definition(definition) => (ScalarKey::Definition(*definition), None),
        PropagatedLocalAnchor::Expression {
            expression,
            access_path,
        } => (
            ScalarKey::Expression(*expression),
            Some(access_path.as_ref()),
        ),
        PropagatedLocalAnchor::SequenceChild {
            expression,
            access_path,
            ordinal,
        } => (
            ScalarKey::SequenceChild(*expression, *ordinal),
            Some(access_path.as_ref()),
        ),
        PropagatedLocalAnchor::ChoiceRegion {
            expression,
            access_path,
        } => (
            ScalarKey::ChoiceRegion(*expression),
            Some(access_path.as_ref()),
        ),
        PropagatedLocalAnchor::ChoiceArm {
            expression,
            access_path,
            ordinal,
        } => (
            ScalarKey::ChoiceArm(*expression, *ordinal),
            Some(access_path.as_ref()),
        ),
        PropagatedLocalAnchor::Invocation {
            expression,
            access_path,
        } => (
            ScalarKey::Invocation(*expression),
            Some(access_path.as_ref()),
        ),
        PropagatedLocalAnchor::RecursiveInvocation {
            expression,
            access_path,
        } => (
            ScalarKey::RecursiveInvocation(*expression),
            Some(access_path.as_ref()),
        ),
        PropagatedLocalAnchor::CallableScc(scc) => (ScalarKey::CallableScc(*scc), None),
        PropagatedLocalAnchor::CallableMember {
            equation_set,
            member,
        } => (ScalarKey::CallableMember(*equation_set, *member), None),
        PropagatedLocalAnchor::ControlEquation(equation) => {
            (ScalarKey::ControlEquation(*equation), None)
        }
        PropagatedLocalAnchor::ControlOutcome { equation, outcome } => {
            (ScalarKey::ControlOutcome(*equation, *outcome), None)
        }
        PropagatedLocalAnchor::EndpointOutcomeProjection(definition) => {
            (ScalarKey::EndpointOutcomeProjection(*definition), None)
        }
    }
}

impl<'a> CoordinateIndex<'a> {
    pub(in super::super) fn comparison_work(left: usize, right: usize) -> Option<usize> {
        left.checked_add(right)?.checked_add(1)
    }

    fn same_path<E>(
        left: Option<&[u8]>,
        right: Option<&[u8]>,
        charge: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<bool, Error<E>> {
        match (left, right) {
            (None, None) => Ok(true),
            (Some(left), Some(right)) => {
                let amount = Self::comparison_work(left.len(), right.len())
                    .ok_or(Error::ArithmeticOverflow)?;
                charge(amount).map_err(Error::Work)?;
                Ok(left == right)
            }
            (None, Some(_)) | (Some(_), None) => Ok(false),
        }
    }

    pub(in super::super) fn build<E>(
        topology: &'a PropagationTopology,
        charge: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<Self, Error<E>> {
        let mut buckets: BTreeMap<ScalarKey, Vec<Entry<'a>>> = BTreeMap::new();
        for (original_index, coordinate) in topology.coordinates.iter().enumerate() {
            charge(1).map_err(Error::Work)?; // Visit the original coordinate.
            charge(1).map_err(Error::Work)?; // Split and inspect the scalar bucket.
            let (key, path) = split(&coordinate.local);
            match buckets.entry(key) {
                BTreeEntry::Occupied(mut bucket) => {
                    for entry in bucket.get() {
                        charge(1).map_err(Error::Work)?; // Visit one candidate.
                        if Self::same_path(entry.path, path, charge)? {
                            return Err(Error::Source(
                                EndpointPropagationError::DuplicateCoordinate,
                            ));
                        }
                    }
                    charge(1).map_err(Error::Work)?; // Retain the borrowed entry.
                    bucket.get_mut().push(Entry {
                        path,
                        original_index,
                    });
                }
                BTreeEntry::Vacant(bucket) => {
                    charge(1).map_err(Error::Work)?; // Retain only after this debit.
                    bucket.insert(vec![Entry {
                        path,
                        original_index,
                    }]);
                }
            }
        }
        Ok(Self { topology, buckets })
    }

    pub(in super::super) fn topology(&self) -> &'a PropagationTopology {
        self.topology
    }

    pub(in super::super) fn get<E>(
        &self,
        anchor: &PropagatedLocalAnchor,
        charge: &mut impl FnMut(usize) -> Result<(), E>,
    ) -> Result<usize, Error<E>> {
        charge(1).map_err(Error::Work)?; // Split and inspect the scalar bucket.
        let (key, path) = split(anchor);
        if let Some(entries) = self.buckets.get(&key) {
            for entry in entries {
                charge(1).map_err(Error::Work)?; // Visit one candidate.
                if Self::same_path(entry.path, path, charge)? {
                    return Ok(entry.original_index);
                }
            }
        }
        Err(Error::Source(
            EndpointPropagationError::IncompleteCoordinateInventory,
        ))
    }
}
