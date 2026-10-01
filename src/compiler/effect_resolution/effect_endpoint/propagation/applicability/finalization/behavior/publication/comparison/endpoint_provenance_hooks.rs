//! Test-only in-place corruption of actual retained V4 endpoint operands.
//! Install as a child of endpoints_v4.rs. No finalized owner is cloned.
use super::*;

#[cfg(test)]
impl EffectAuditedMonoCatProgram {
    pub(crate) fn i3d67_corrupt_endpoint_provenance_for_test(&mut self, case: &str) {
        let propagation = &mut self.completed.ea4a.ea3e.propagation;
        let coordinates = &mut propagation.topology.coordinates;
        match case {
            "projection_reachability" => {
                let index = coordinates
                    .iter()
                    .position(|coordinate| {
                        matches!(&coordinate.local, Anchor::EndpointOutcomeProjection(_))
                    })
                    .expect("actual endpoint projection");
                assert!(matches!(
                    &propagation.facts.records[index].reachability,
                    p::PropagatedReachability::Unknown
                ));
                propagation.facts.records[index].reachability =
                    p::PropagatedReachability::MayExecute;
            }
            "projection_outcome" => {
                let index = coordinates
                    .iter()
                    .position(|coordinate| {
                        matches!(&coordinate.local, Anchor::EndpointOutcomeProjection(_))
                    })
                    .expect("actual endpoint projection");
                assert!(matches!(
                    propagation.outcomes.records[index].ordered_outcomes.first(),
                    Some(&p::PropagatedEndpointOutcome::NormalReturn)
                ));
                // A second normal result is an unexpected retained outcome.
                propagation.outcomes.records[index].ordered_outcomes = Box::new([
                    p::PropagatedEndpointOutcome::NormalReturn,
                    p::PropagatedEndpointOutcome::NormalReturn,
                ]);
            }
            "projection_definition" => {
                let (index, original) = coordinates
                    .iter()
                    .enumerate()
                    .find_map(|(i, coordinate)| match &coordinate.local {
                        Anchor::EndpointOutcomeProjection(definition) => Some((i, *definition)),
                        _ => None,
                    })
                    .expect("actual endpoint projection");
                let other = coordinates
                    .iter()
                    .find_map(|coordinate| match &coordinate.local {
                        Anchor::Definition(definition) if *definition != original => {
                            Some(*definition)
                        }
                        _ => None,
                    })
                    .expect("distinct actual definition");
                let other_projection = coordinates
                    .iter()
                    .position(|coordinate| {
                        matches!(&coordinate.local, Anchor::EndpointOutcomeProjection(definition)
                        if *definition == other)
                    })
                    .expect("other actual endpoint projection");
                assert_eq!(
                    propagation.facts.records[index].reachability,
                    propagation.facts.records[other_projection].reachability
                );
                assert_eq!(
                    propagation.facts.records[index].continuation,
                    propagation.facts.records[other_projection].continuation
                );
                coordinates[index].local = Anchor::EndpointOutcomeProjection(other);
            }
            "member_ordinal" => {
                let (index, equation_set, original) = coordinates
                    .iter()
                    .enumerate()
                    .find_map(|(i, coordinate)| match &coordinate.local {
                        Anchor::CallableMember {
                            equation_set,
                            member,
                        } => Some((i, *equation_set, *member)),
                        _ => None,
                    })
                    .expect("actual callable member");
                let (other_index, other) = coordinates
                    .iter()
                    .enumerate()
                    .find_map(|(i, coordinate)| match &coordinate.local {
                        Anchor::CallableMember {
                            equation_set: actual,
                            member,
                        } if *actual == equation_set && *member != original => Some((i, *member)),
                        _ => None,
                    })
                    .expect("second actual member in same equation set");
                assert_eq!(
                    propagation.facts.records[index].reachability,
                    propagation.facts.records[other_index].reachability
                );
                assert_eq!(
                    propagation.facts.records[index].continuation,
                    propagation.facts.records[other_index].continuation
                );
                coordinates[index].local = Anchor::CallableMember {
                    equation_set,
                    member: other,
                };
            }
            "recursive_target" => {
                let (relation_index, target) = propagation
                    .topology
                    .invocations
                    .iter()
                    .enumerate()
                    .find_map(|(i, relation)| match &relation.target {
                        p::InvocationTargetRelation::RecursiveMember(target) => Some((i, *target)),
                        _ => None,
                    })
                    .expect("actual recursive invocation");
                let (equation_set, member) = match &coordinates[target.index()].local {
                    Anchor::CallableMember {
                        equation_set,
                        member,
                    } => (*equation_set, *member),
                    _ => panic!("recursive target is not a member"),
                };
                let other = coordinates
                    .iter()
                    .enumerate()
                    .find_map(|(i, coordinate)| match &coordinate.local {
                        Anchor::CallableMember {
                            equation_set: actual,
                            member: other_member,
                        } if *actual == equation_set && *other_member != member => {
                            Some(Point::new(i).expect("coordinate index"))
                        }
                        _ => None,
                    })
                    .expect("another actual member in the same cycle");
                assert_eq!(
                    propagation.facts.records[target.index()].reachability,
                    propagation.facts.records[other.index()].reachability
                );
                assert_eq!(
                    propagation.facts.records[target.index()].continuation,
                    propagation.facts.records[other.index()].continuation
                );
                propagation.topology.invocations[relation_index].target =
                    p::InvocationTargetRelation::RecursiveMember(other);
            }
            _ => panic!("unknown endpoint mutation case"),
        }
    }
}
