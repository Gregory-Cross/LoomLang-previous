//! Exact targets for every retained invocation copy, including entered copies.
use super::*;
impl View<'_> {
    pub(super) fn invocation_target_provenance(
        &self,
        relation: &p::InvocationRelation,
        m: &mut c::Meter,
    ) -> c::Result<()> {
        match self.node(relation.expression, m)? {
            ResolvedOperationalExprNode::Invocation {
                target: crate::compiler::effect_resolution::ResolvedInvocationTarget::Definition(id),
                ..
            } => {
                let p::InvocationTargetRelation::Definition(target) = relation.target else {
                    return Err(c::Error::DifferentUniverse(
                        "endpoint invocation target role",
                    ));
                };
                let mut found = None;
                for (candidate, summary) in self.owner.full_snapshot().definition_summaries.iter() {
                    m.read::<DefinitionOperationalSummary>()?;
                    if fixed_eq(candidate, id, m)? {
                        if found.replace(summary.definition).is_some() {
                            return Err(c::Error::Duplicate("endpoint invocation target summary"));
                        }
                    }
                }
                let definition =
                    found.ok_or(c::Error::Missing("endpoint invocation target summary"))?;
                if !matches!(&self.coordinate(target,m)?.local, Anchor::Definition(actual) if fixed_eq(actual,&definition,m)?)
                {
                    return Err(c::Error::DifferentUniverse(
                        "endpoint invocation target definition",
                    ));
                }
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                scc, target_member, ..
            } => {
                let p::InvocationTargetRelation::RecursiveMember(target) = relation.target else {
                    return Err(c::Error::DifferentUniverse(
                        "endpoint recursive target role",
                    ));
                };
                let Anchor::CallableMember {
                    equation_set,
                    member,
                } = &self.coordinate(target, m)?.local
                else {
                    return Err(c::Error::DifferentUniverse(
                        "endpoint recursive target role",
                    ));
                };
                if !fixed_eq(member, target_member, m)? {
                    return Err(c::Error::DifferentUniverse(
                        "endpoint recursive target member",
                    ));
                }
                let mut count = 0usize;
                for (id, set) in self.owner.full_snapshot().equation_sets.iter() {
                    m.read::<crate::compiler::effect_resolution::OperationalSccEquationSet>()?;
                    if fixed_eq(id, equation_set, m)? {
                        if !fixed_eq(&set.scc, scc, m)? {
                            return Err(c::Error::DifferentUniverse(
                                "endpoint recursive target SCC",
                            ));
                        }
                        count = count.checked_add(1).ok_or(c::Error::Overflow)?;
                    }
                }
                if count != 1 {
                    return Err(c::Error::Missing("endpoint recursive target equation set"));
                }
            }
            ResolvedOperationalExprNode::Invocation { .. } => (), // open roles remain explicit coverage gaps
            _ => {
                return Err(c::Error::DifferentUniverse(
                    "endpoint invocation expression role",
                ));
            }
        }
        Ok(())
    }
}
