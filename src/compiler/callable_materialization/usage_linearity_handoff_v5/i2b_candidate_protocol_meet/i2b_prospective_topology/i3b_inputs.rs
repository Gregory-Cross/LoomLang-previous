//! Private, source-owning EA input preparation, not an EA stage certificate.
//! Queries borrow the accepted I3-A owner. They mint no identities or bounds,
//! and never read restored V4 topology or use usage evidence as behavior.
use super::*;
use crate::compiler::effect_structure::{StructuralOperationalLimits, plan};
#[cfg(test)]
use neutral_native::Site;
use std::mem::size_of;

#[path = "i3b_preparation.rs"]
pub(super) mod preparation;

#[derive(Debug)]
pub(super) struct Inputs {
    predecessor: Prepared,
    scope: Scope,
    rejected_explicit: bool,
}

#[derive(Debug)]
pub(super) enum CallAuthority<'a> {
    Invocation(&'a TopologyBoundCallableProtocolRefV5),
    // Absence of a callable protocol is intentional, not an Open invocation.
    InitializerEntry,
    ProtocolUse(&'a PrivateCallableProtocolUseRelationV1),
}

#[derive(Debug)]
pub(super) enum Binding<'a> {
    Structural,
    Call {
        behavior: &'a BehaviorCallOccurrenceV1,
        authority: CallAuthority<'a>,
    },
    Iteration {
        typed: &'a CallableIterationV5,
        behavior: &'a BehaviorIterationV1,
    },
}

#[derive(Debug)]
pub(super) struct Occurrence<'a> {
    pub node: MonoCatId,
    pub value: &'a MonoCatNode,
    pub plan: plan::Plan<'a>,
    pub binding: Binding<'a>,
}

impl Inputs {
    /// A fresh, shared query account; never resumes/reset-copies A's meter.
    /// These caps cover input queries only, not a future EA stage's lifecycle.
    pub fn begin(
        predecessor: Prepared,
        limits: Limits,
    ) -> std::result::Result<Self, (Prepared, Error)> {
        match Scope::new(limits) {
            Ok(scope) => Ok(Self {
                predecessor,
                scope,
                rejected_explicit: false,
            }),
            Err(error) => Err((predecessor, error)),
        }
    }

    pub fn into_predecessor(self) -> Prepared {
        self.predecessor
    }
    pub fn accounting(&self) -> Accounting {
        self.scope.snapshot()
    }

    /// Resolve an exact owner-relative path from its definition root, then join
    /// typed V5 input to the accepted behavior projection. Plans do not replace
    /// the sealed EA-1 census/local-facts check or claim whole-program coverage.
    pub fn occurrence(&self, definition: DefId, path: &[u16]) -> Result<Occurrence<'_>> {
        self.query(&self.scope, definition, path)
    }

    fn query<'a>(
        &'a self,
        scope: &Scope,
        definition: DefId,
        path: &[u16],
    ) -> Result<Occurrence<'a>> {
        if path.len().checked_add(1).ok_or(Error::Overflow)?
            > StructuralOperationalLimits::default().maximum_depth
        {
            return Err(Error::Malformed("EA input path depth"));
        }
        let candidate = &self.predecessor.candidate;
        let module = candidate.source.module();
        let core = &candidate.callable_source.core;
        let owners = &core.predecessor.shadow.owners;
        // BTreeMap's opaque lookup is covered by a conservative full-key
        // comparison bound, not an assumed one-comparison implementation.
        let keys = u64::try_from(owners.len()).map_err(|_| Error::Overflow)?;
        let mut debit = [0; 7];
        debit[LOOKUP] = keys.checked_add(1).ok_or(Error::Overflow)?;
        debit[READ] = keys
            .checked_mul(size_of::<DefId>() as u64)
            .ok_or(Error::Overflow)?;
        debit[VISIT] = 1;
        scope.atomic(debit, 0)?;
        let owner = owners
            .get(&definition)
            .ok_or(Error::Malformed("EA input owner"))?;
        read::<crate::pcg::module::MonoCatDefinition>(scope)?;
        let mut node = module
            .definitions
            .get(definition)
            .ok_or(Error::Malformed("EA input definition"))?
            .root;
        for edge in path {
            read::<u16>(scope)?;
            let value = source_node(scope, module, node)?;
            let plan =
                plan::Plan::new(node, value).map_err(|_| Error::Malformed("EA structural plan"))?;
            // At most three fixed children, or one direct argument-slot read.
            scope.charge(LOOKUP, 3)?;
            read::<MonoCatId>(scope)?;
            node = plan
                .by_edge(*edge)
                .ok_or(Error::Malformed("EA input structural edge"))?;
        }
        let value = source_node(scope, module, node)?;
        let plan =
            plan::Plan::new(node, value).map_err(|_| Error::Malformed("EA structural plan"))?;
        let binding = match plan.kind {
            plan::Kind::Call(form) => {
                let kind = match form {
                    plan::CallForm::Static => CallableLanguageCallSiteKindV5::ApplyStatic,
                    plan::CallForm::Tail => {
                        let MonoCatNode::CatTailRec { func } = value else {
                            unreachable!()
                        };
                        if *func == definition {
                            CallableLanguageCallSiteKindV5::TailSelfRecurrence
                        } else {
                            CallableLanguageCallSiteKindV5::TailCallToDefinition
                        }
                    }
                    plan::CallForm::Eval => {
                        let MonoCatNode::CatEval { closure, .. } = value else {
                            unreachable!()
                        };
                        if matches!(
                            source_node(scope, module, *closure)?,
                            MonoCatNode::CatCurrentClosure
                        ) {
                            CallableLanguageCallSiteKindV5::CurrentClosureInvocation
                        } else {
                            CallableLanguageCallSiteKindV5::OrdinaryIndirectEval
                        }
                    }
                };
                self.call(scope, definition, node, owner, path, kind)?
            }
            plan::Kind::Traversal(rules) => self.call(
                scope,
                definition,
                node,
                owner,
                path,
                match rules {
                    plan::TraversalPlan::Option { .. } => {
                        CallableLanguageCallSiteKindV5::OptionTraversalCallback
                    }
                    plan::TraversalPlan::Vector { .. } => {
                        CallableLanguageCallSiteKindV5::VectorTraversalCallback
                    }
                },
            )?,
            plan::Kind::Iterate {
                capture_components, ..
            } => {
                let mut typed = None;
                for row in core.iterations.iter() {
                    read::<CallableIterationV5>(scope)?;
                    if equal(scope, row.owner.canonical_bytes(), owner.canonical_bytes())?
                        && path_equal(scope, &row.occurrence_path, path)?
                    {
                        if row.capture_components != capture_components
                            || typed.replace(row).is_some()
                        {
                            return Err(Error::Malformed("EA typed iteration input"));
                        }
                    }
                }
                let typed = typed.ok_or(Error::Malformed("EA missing typed iteration"))?;
                let mut found = None;
                for row in candidate.behavior_witness.iterations.iter() {
                    read::<BehaviorIterationV1>(scope)?;
                    if equal(
                        scope,
                        row.source_identity.canonical_bytes(),
                        typed.identity.canonical_bytes(),
                    )? {
                        if row.capture_components != capture_components
                            || found.replace(row).is_some()
                        {
                            return Err(Error::Malformed("EA iteration input"));
                        }
                    }
                }
                Binding::Iteration {
                    typed,
                    behavior: found.ok_or(Error::Malformed("EA missing iteration"))?,
                }
            }
            plan::Kind::Leaf
            | plan::Kind::Seq
            | plan::Kind::Choice { .. }
            | plan::Kind::Decision { .. } => Binding::Structural,
        };
        Ok(Occurrence {
            node,
            value,
            plan,
            binding,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn call<'a>(
        &'a self,
        scope: &Scope,
        definition: DefId,
        node: MonoCatId,
        owner: &StableCallableOwnerDefinitionIdentityV5,
        path: &[u16],
        kind: CallableLanguageCallSiteKindV5,
    ) -> Result<Binding<'a>> {
        let candidate = &self.predecessor.candidate;
        let core = &candidate.callable_source.core;
        let mut selected = None;
        for row in core.occurrences.iter() {
            read::<LanguageCallOccurrenceV5>(scope)?;
            if row.source_definition == definition
                && row.node == node
                && path_equal(scope, &row.structural_path, path)?
            {
                if row.kind != kind
                    || !equal(
                        scope,
                        row.source_owner.canonical_bytes(),
                        owner.canonical_bytes(),
                    )?
                    || selected.replace(row).is_some()
                {
                    return Err(Error::Malformed("EA typed call input"));
                }
            }
        }
        let selected = selected.ok_or(Error::Malformed("EA missing typed call"))?;
        let mut behavior = None;
        for row in candidate.behavior_witness.occurrences.iter() {
            read::<BehaviorCallOccurrenceV1>(scope)?;
            if equal(
                scope,
                row.source_identity.canonical_bytes(),
                selected.identity.canonical_bytes(),
            )? {
                if behavior.replace(row).is_some() {
                    return Err(Error::Malformed("EA duplicate behavior call"));
                }
            }
        }
        // I3-A already independently validates this exact typed/behavior join.
        // We consult no requirements/outcomes to choose operational behavior.
        let behavior = behavior.ok_or(Error::Malformed("EA missing behavior call"))?;
        let authority = if kind.direct() {
            let mut found = None;
            for row in core.direct_authority.iter() {
                read::<DirectAuthorityBundleV1>(scope)?;
                if equal(
                    scope,
                    row.occurrence().canonical_bytes(),
                    selected.identity.canonical_bytes(),
                )? {
                    if found.replace(row).is_some() {
                        return Err(Error::Malformed("EA duplicate direct input"));
                    }
                }
            }
            match found.ok_or(Error::Malformed("EA missing direct input"))? {
                DirectAuthorityBundleV1::Invocation(row) => {
                    CallAuthority::Invocation(&row.application.code_target.target_protocol_ref)
                }
                DirectAuthorityBundleV1::Initializer(_) => CallAuthority::InitializerEntry,
            }
        } else {
            let expected = match kind {
                CallableLanguageCallSiteKindV5::OrdinaryIndirectEval => {
                    ProtocolUseKindV1::OrdinaryIndirectCall
                }
                CallableLanguageCallSiteKindV5::OptionTraversalCallback => {
                    ProtocolUseKindV1::OptionTraversalCallback
                }
                CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
                    ProtocolUseKindV1::VectorTraversalCallback
                }
                _ => return Err(Error::Malformed("EA call kind")),
            };
            let meets = &core.predecessor.meets;
            let mut found = None;
            if kind == CallableLanguageCallSiteKindV5::OrdinaryIndirectEval {
                for row in meets.ordinary.iter() {
                    read::<ProspectiveOrdinaryProtocolUseV1>(scope)?;
                    if site_matches(scope, &row.site, selected, expected)? {
                        if found.replace(use_relation(&row.outcome)).is_some() {
                            return Err(Error::Malformed("EA duplicate protocol input"));
                        }
                    }
                }
            } else {
                for row in meets.traversal.iter() {
                    read::<ProspectiveTraversalProtocolUseV1>(scope)?;
                    if site_matches(scope, &row.site, selected, expected)? {
                        if found.replace(use_relation(&row.outcome)).is_some() {
                            return Err(Error::Malformed("EA duplicate protocol input"));
                        }
                    }
                }
            }
            CallAuthority::ProtocolUse(found.ok_or(Error::Malformed("EA missing protocol input"))?)
        };
        Ok(Binding::Call {
            behavior,
            authority,
        })
    }
}

fn use_relation(outcome: &ProspectiveUseOutcomeV1) -> &PrivateCallableProtocolUseRelationV1 {
    match outcome {
        ProspectiveUseOutcomeV1::Closed { relation, .. }
        | ProspectiveUseOutcomeV1::Open { relation, .. } => relation,
    }
}

fn site_matches(
    scope: &Scope,
    site: &CallableProtocolUseSiteV1,
    call: &LanguageCallOccurrenceV5,
    expected: ProtocolUseKindV1,
) -> Result<bool> {
    Ok(site.kind == expected
        && equal(
            scope,
            site.owner.canonical_bytes(),
            call.source_owner.canonical_bytes(),
        )?
        && path_equal(scope, &site.structural_occurrence, &call.structural_path)?
        && match &call.callback_component_path {
            Some(path) => path_equal(scope, &site.callback_component_path, path)?,
            None => {
                site.callback_component_path.is_empty()
                    && expected == ProtocolUseKindV1::OrdinaryIndirectCall
            }
        })
}

fn source_node<'a>(
    scope: &Scope,
    module: &'a MonoCatModule,
    node: MonoCatId,
) -> Result<&'a MonoCatNode> {
    read::<MonoCatNode>(scope)?;
    module
        .graph
        .nodes
        .get(node)
        .ok_or(Error::Malformed("EA input node"))
}

// Fixed record bytes are shallow metadata only; every followed canonical/path
// buffer has its own complete operand charge. No source buffer is copied.
fn read<T>(scope: &Scope) -> Result<()> {
    #[cfg(test)]
    {
        let mut debit = [0; 7];
        debit[READ] = size_of::<T>() as u64;
        debit[LOOKUP] = 1;
        debit[VISIT] = 1;
        neutral_native::child(Site::ScopeAtomic, Site::ReadAtomic, || {
            scope.atomic(debit, 0)
        })
    }
    #[cfg(not(test))]
    {
        let mut debit = [0; 7];
        debit[READ] = size_of::<T>() as u64;
        debit[LOOKUP] = 1;
        debit[VISIT] = 1;
        scope.atomic(debit, 0)
    }
}
fn equal(scope: &Scope, left: &[u8], right: &[u8]) -> Result<bool> {
    Ok(scope.compare(left, right)?.is_eq())
}
fn path_equal(scope: &Scope, left: &[u16], right: &[u16]) -> Result<bool> {
    let count = left
        .len()
        .checked_add(right.len())
        .and_then(|v| v.checked_mul(size_of::<u16>()))
        .ok_or(Error::Overflow)?;
    scope.charge(COMPARE, count)?;
    Ok(left == right)
}
