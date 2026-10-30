//! Checked owner/path controls, built within A/C, not after its return.
use super::*;
use crate::compiler::effect_preparation::effect_control as shared;
use crate::compiler::semantic_signature::{IterateCaptureKind, IterateSemanticAuthorityV1};
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::ids::SemanticObjectId;
pub(super) use shared::ResolvedControlKind as Kind;
use shared::projection::{self, BindingScope, VectorRule};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Coordinate {
    pub definition: usize,
    pub row: usize,
}
#[derive(Debug)]
pub(super) enum Equation {
    Option {
        binding: BindingScope,
        some_invocations: u8,
    },
    Vector {
        binding: BindingScope,
        rule: VectorRule,
    },
    Iterate {
        step: usize,
        capture_count: u16,
        capture_kind: IterateCaptureKind,
        components: Owned<SemanticObjectId>,
        result: SemanticObjectId,
        state: SemanticObjectId,
    },
}
impl Equation {
    pub fn kind(&self) -> Kind {
        match self {
            Self::Option { .. } => Kind::OptionMap,
            Self::Vector { .. } => Kind::VectorMap,
            Self::Iterate { .. } => Kind::Iterate,
        }
    }
}
pub(super) fn kind(row: &Record) -> Option<Kind> {
    match row.kind {
        plan::Kind::Traversal(plan::TraversalPlan::Option { .. }) => Some(Kind::OptionMap),
        plan::Kind::Traversal(plan::TraversalPlan::Vector { .. }) => Some(Kind::VectorMap),
        plan::Kind::Iterate { .. } => Some(Kind::Iterate),
        _ => None,
    }
}
pub(super) struct Meter(shared::BudgetMeter);
impl Default for Meter {
    fn default() -> Self {
        Self(shared::BudgetMeter::new(
            shared::Ea3dControlResolutionLimits::default(),
        ))
    }
}
impl Meter {
    #[cfg(test)]
    pub fn with_limit(resource: Resource, limit: usize) -> Self {
        Self(shared::BudgetMeter::new(
            shared::Ea3dControlResolutionLimits::default().with_resource_limit(resource, limit),
        ))
    }
    pub fn charge(
        &mut self,
        resource: shared::ControlResolutionResource,
        amount: usize,
    ) -> Result<()> {
        self.0.charge(resource, amount).map_err(|e| match e {
            shared::ControlResolutionError::BudgetExceeded { resource, limit } => {
                Error::ControlLimit { resource, limit }
            }
            _ => Error::Malformed("EA-3D resource check"),
        })
    }
}
pub(super) use shared::ControlResolutionResource as Resource;

pub(super) fn equal(s: &Scope, a: &Option<Equation>, b: &Option<Equation>) -> Result<()> {
    s.charge(COMPARE, 2 * size_of::<Equation>())?;
    let same = match (a, b) {
        (None, None) => true,
        (
            Some(Equation::Option {
                binding: a,
                some_invocations: n,
            }),
            Some(Equation::Option {
                binding: b,
                some_invocations: m,
            }),
        ) => a == b && n == m,
        (
            Some(Equation::Vector {
                binding: a,
                rule: n,
            }),
            Some(Equation::Vector {
                binding: b,
                rule: m,
            }),
        ) => a == b && n == m,
        (
            Some(Equation::Iterate {
                step: a,
                capture_count: c,
                capture_kind: ka,
                components: e,
                result: g,
                state: i,
            }),
            Some(Equation::Iterate {
                step: b,
                capture_count: d,
                capture_kind: kb,
                components: f,
                result: h,
                state: j,
            }),
        ) => {
            s.charge(
                COMPARE,
                e.len()
                    .checked_add(f.len())
                    .and_then(|n| n.checked_mul(size_of::<SemanticObjectId>()))
                    .ok_or(Error::Overflow)?,
            )?;
            a == b && c == d && ka == kb && e.as_ref() == f.as_ref() && g == h && i == j
        }
        _ => false,
    };
    if same {
        Ok(())
    } else {
        Err(Error::Malformed("EA-3D equation reconstruction"))
    }
}

pub(super) fn coordinate(
    s: &Scope,
    ea2: &StageResult,
    out: &mut Owned<u8>,
    c: Coordinate,
) -> Result<()> {
    let def = ea2
        .definitions
        .get(c.definition)
        .ok_or(Error::Malformed("EA-3D coordinate owner"))?;
    let row = def
        .records
        .get(c.row)
        .ok_or(Error::Malformed("EA-3D coordinate path"))?;
    let tag = match kind(row).ok_or(Error::Malformed("EA-3D noncontrol coordinate"))? {
        Kind::OptionMap => 0,
        Kind::VectorMap => 1,
        Kind::Iterate => 2,
    };
    out.framed(&def.owner)?;
    out.len_field(row.path.len())?;
    for edge in row.path.iter() {
        read::<u16>(s)?;
        out.u16(*edge)?;
    }
    out.u8(tag)
}

/// Appends the checked hidden record's positional prefix through this Scope.
/// The caller retains authority selection/owner/step checks; this loop validates
/// each referenced object and precharges its read and owned storage.
pub(super) fn append_hidden_prefix(
    s: &Scope,
    module: &crate::pcg::module::MonoCatModule,
    record: &IterateSemanticAuthorityV1,
    components: &mut Owned<SemanticObjectId>,
    meter: &mut Meter,
) -> Result<()> {
    for id in record.capture_prefix() {
        read::<SemanticObjectId>(s)?;
        s.charge(LOOKUP, 1)?;
        read::<SemanticObject>(s)?;
        if module.callable_signatures.objects.get(*id).is_none() {
            return Err(Error::Malformed("EA-3D hidden prefix"));
        }
        meter.charge(Resource::IterateSemanticComponents, 1)?;
        components.push(*id)?;
    }
    Ok(())
}

pub(super) fn build(
    s: &Scope,
    ea2: &StageResult,
    c: Coordinate,
    meter: &mut Meter,
) -> Result<Option<Equation>> {
    let def = &ea2.definitions[c.definition];
    let row = &def.records[c.row];
    let Some(kind) = kind(row) else {
        return Ok(None);
    };
    meter.charge(Resource::CombinedEquationWork, 1)?;
    read::<Record>(s)?;
    let input = ea2.preparation.inputs.query(s, def.definition, &row.path)?;
    if input.node != row.node || input.plan.kind != row.kind {
        return Err(Error::Malformed("EA-3D exact input"));
    }
    let equation =
        match kind {
            Kind::OptionMap | Kind::VectorMap => {
                if !matches!(
                    input.binding,
                    Binding::Call {
                        authority: CallAuthority::ProtocolUse(_),
                        ..
                    }
                ) || !row.children.is_empty()
                {
                    return Err(Error::Malformed("EA-3D callback binding"));
                }
                meter.charge(Resource::CallbackBindings, 1)?;
                if kind == Kind::OptionMap {
                    meter.charge(Resource::OptionEquations, 1)?;
                    Equation::Option {
                        binding: BindingScope::PerDynamicTraversalEntry,
                        some_invocations: projection::OPTION_SOME_INVOCATIONS,
                    }
                } else {
                    // EA-2 independently reconstructed this exact intrinsic from
                    // EA-1 and the primitive. The projection consumes it once.
                    meter.charge(Resource::VectorEquations, 1)?;
                    meter.charge(Resource::IntrinsicAtomValidation, 3)?;
                    meter.charge(Resource::FiniteRecurrenceReferences, 2)?;
                    meter.charge(Resource::CallbackOutcomeEdges, 3)?;
                    Equation::Vector {
                        binding: BindingScope::PerDynamicTraversalEntry,
                        rule: projection::VECTOR,
                    }
                }
            }
            Kind::Iterate => {
                meter.charge(Resource::IterateEquations, 1)?;
                meter.charge(Resource::IterateRecurrenceReferences, 2)?;
                let plan::Kind::Iterate {
                    step,
                    capture_components,
                } = row.kind
                else {
                    unreachable!()
                };
                let [link] = row.children.as_ref() else {
                    return Err(Error::Malformed("EA-3D iteration child"));
                };
                let child = &def.records[link.record];
                if child.node != step || !matches!(input.binding, Binding::Iteration { .. }) {
                    return Err(Error::Malformed("EA-3D iteration binding"));
                }
                let module = ea2.preparation.inputs.predecessor.candidate.source.module();
                // Both visible slots and the hidden slot are read before selection.
                s.charge(LOOKUP, 3)?;
                s.charge(READ,
                2 * size_of::<Option<crate::pcg::callable_signature::SemanticMorphismSignature>>()
                + size_of::<Option<IterateSemanticAuthorityV1>>())?;
                let outer = module
                    .node_semantic_signatures
                    .get(row.node)
                    .and_then(Option::as_ref);
                let inner = module
                    .node_semantic_signatures
                    .get(step)
                    .and_then(Option::as_ref);
                let hidden = module
                    .iterate_semantic_authorities
                    .get(row.node)
                    .and_then(Option::as_ref);
                let mut components = Owned::new(s);
                let (capture_kind, flattened_root, result, visible_sum, hidden_outputs) =
                    match (outer, inner, hidden) {
                        (Some(outer), Some(inner), None) => {
                            s.charge(COMPARE, 2 * size_of::<SemanticObjectId>())?;
                            if outer.source != inner.source {
                                return Err(Error::Malformed("EA-3D invariant captures"));
                            }
                            (
                                IterateCaptureKind::SourceProduct,
                                outer.source,
                                outer.target,
                                Some(inner.target),
                                None,
                            )
                        }
                        (None, None, Some(record)) => {
                            s.charge(LOOKUP, 1)?;
                            read::<crate::pcg::module::MonoCatDefinition>(s)?;
                            let owner = module
                                .definitions
                                .get(record.owner())
                                .ok_or(Error::Malformed("EA-3D hidden owner"))?;
                            s.charge(
                                COMPARE,
                                2 * (size_of::<IterateCaptureKind>()
                                    + size_of::<crate::pcg::module::DefinitionKind>()
                                    + size_of::<DefId>()
                                    + 3 * size_of::<MonoCatId>()
                                    + size_of::<u16>()
                                    + size_of::<usize>()
                                    + 2 * size_of::<SemanticObjectId>()),
                            )?;
                            if record.kind() != IterateCaptureKind::HiddenClosureEnvironment
                                || record.owner() != def.definition
                                || owner.kind != crate::pcg::module::DefinitionKind::Closure
                                || owner.root != row.node
                                || record.iterate() != row.node
                                || record.step() != step
                                || capture_components != 1
                                || record.capture_prefix().len() != usize::from(capture_components)
                                || record.step_exit() != record.result()
                                || record.step_continue() != record.state()
                            {
                                return Err(Error::Malformed("EA-3D hidden association"));
                            }
                            s.charge(LOOKUP, 1)?;
                            read::<SemanticObject>(s)?;
                            if module
                                .callable_signatures
                                .objects
                                .get(record.result())
                                .is_none()
                            {
                                return Err(Error::Malformed("EA-3D hidden result"));
                            }
                            append_hidden_prefix(s, module, record, &mut components, meter)?;
                            (
                                record.kind(),
                                record.state(),
                                record.result(),
                                None,
                                Some((record.step_exit(), record.step_continue())),
                            )
                        }
                        _ => return Err(Error::Malformed("EA-3D iterate authority selection")),
                    };
                let mut stack = Owned::new(s);
                let mut active = Owned::new(s);
                meter.charge(Resource::IterateReconstructionWork, 1)?;
                stack.push((flattened_root, false))?;
                while let Some((id, leave)) = stack.pop()? {
                    if leave {
                        if active.pop()? != Some(id) {
                            return Err(Error::Malformed("EA-3D semantic stack"));
                        }
                        continue;
                    }
                    s.charge(LOOKUP, 1)?;
                    read::<SemanticObject>(s)?;
                    match module
                        .callable_signatures
                        .objects
                        .get(id)
                        .ok_or(Error::Malformed("EA-3D semantic object"))?
                    {
                        SemanticObject::Unit => (),
                        SemanticObject::Product(fields) => {
                            s.charge(
                                COMPARE,
                                active
                                    .len()
                                    .checked_mul(2 * size_of::<SemanticObjectId>())
                                    .ok_or(Error::Overflow)?,
                            )?;
                            if active.contains(&id) {
                                return Err(Error::Malformed("EA-3D cyclic product"));
                            }
                            meter.charge(
                                Resource::IterateReconstructionWork,
                                fields.len().checked_add(1).ok_or(Error::Overflow)?,
                            )?;
                            active.push(id)?;
                            stack.push((id, true))?;
                            for field in fields.iter().rev() {
                                read::<SemanticObjectId>(s)?;
                                stack.push((*field, false))?;
                            }
                        }
                        _ => {
                            meter.charge(Resource::IterateSemanticComponents, 1)?;
                            components.push(id)?;
                        }
                    }
                }
                let n = usize::from(capture_components);
                if components.len() <= n {
                    return Err(Error::Malformed("EA-3D empty state"));
                }
                // Keep SourceProduct's prior flatten/empty-state refusal before
                // its sum validation; the hidden record already proved its arms.
                let (exit, again) = match (visible_sum, hidden_outputs) {
                    (Some(sum), None) => {
                        s.charge(LOOKUP, 1)?;
                        read::<SemanticObject>(s)?;
                        s.charge(READ, 2 * size_of::<SemanticObjectId>())?;
                        shared::semantic_sum_pair(module, sum)
                            .map_err(|_| Error::Malformed("EA-3D step sum"))?
                    }
                    (None, Some(pair)) => pair,
                    _ => return Err(Error::Malformed("EA-3D step authority selection")),
                };
                s.charge(LOOKUP, 1)?;
                read::<SemanticObject>(s)?;
                // semantic_state_matches reads the complete product field slice.
                // A hidden record skips that read; these charges stay unchanged,
                // a safe overcharge that keeps every exact budget valid.
                s.charge(
                    READ,
                    components
                        .len()
                        .checked_sub(n)
                        .and_then(|len| len.checked_mul(size_of::<SemanticObjectId>()))
                        .ok_or(Error::Overflow)?,
                )?;
                s.charge(
                    COMPARE,
                    // Exit/result plus the complete evolving-state operands.
                    // Capture-prefix length is not credit for these comparisons.
                    components
                        .len()
                        .checked_sub(n)
                        .and_then(|len| len.checked_add(1))
                        .and_then(|len| len.checked_mul(2 * size_of::<SemanticObjectId>()))
                        .ok_or(Error::Overflow)?,
                )?;
                if exit != result {
                    return Err(Error::Malformed("EA-3D exit/state relationship"));
                }
                // The hidden record proved continue == state above, and the
                // components after the prefix are the Unit-dropped leaves of
                // that same object; only a SourceProduct compares the slice.
                let continue_is_state = match capture_kind {
                    IterateCaptureKind::SourceProduct => {
                        shared::semantic_state_matches(module, again, &components[n..])
                            .map_err(|_| Error::Malformed("EA-3D state relationship"))?
                    }
                    IterateCaptureKind::HiddenClosureEnvironment => true,
                };
                if !continue_is_state {
                    return Err(Error::Malformed("EA-3D exit/state relationship"));
                }
                Equation::Iterate {
                    step: link.record,
                    capture_count: capture_components,
                    capture_kind,
                    components,
                    result: exit,
                    state: again,
                }
            }
        };
    Ok(Some(equation))
}

pub(super) fn encode(
    s: &Scope,
    ea2: &StageResult,
    out: &mut Owned<u8>,
    c: Coordinate,
    eq: &Equation,
) -> Result<()> {
    coordinate(s, ea2, out, c)?;
    match eq {
        Equation::Option {
            binding: BindingScope::PerDynamicTraversalEntry,
            some_invocations,
        } => {
            out.u8(0)?;
            out.u8(*some_invocations)?;
        }
        Equation::Vector {
            binding: BindingScope::PerDynamicTraversalEntry,
            rule,
        } => {
            if rule != &projection::VECTOR {
                return Err(Error::Malformed("EA-3D vector transitions"));
            }
            out.u8(0)?;
            out.u8(rule.allocation_attempts)?;
            out.u8(rule.allocation_failure_cases)?;
            out.u8(rule.status_partial_contributions)?;
            // Fixed V1 causal edges: allocation failure exits without callback;
            // exhausted success publishes; callback success recurs; recoverable
            // failure rolls back; nonreturn neither rolls back nor publishes.
            out.framed(&[0, 0, 0, 1, 0, 1, 2, 1, 0, 3, 2, 0, 4, 0, 0])?;
        }
        Equation::Iterate {
            step,
            capture_count,
            capture_kind,
            ..
        } => {
            out.u16(*capture_count)?;
            let path = &ea2.definitions[c.definition].records[*step].path;
            out.len_field(path.len())?;
            for edge in path.iter() {
                read::<u16>(s)?;
                out.u16(*edge)?;
            }
            // Combined Iterate discriminator: [0,1] is legacy SourceProduct;
            // [1,1] is HiddenClosureEnvironment. Both retain checked left exit
            // and right continuation; this does not reinterpret the branch rule.
            out.u8(match capture_kind {
                IterateCaptureKind::SourceProduct => 0,
                IterateCaptureKind::HiddenClosureEnvironment => 1,
            })?;
            out.u8(1)?;
        }
    }
    Ok(())
}
