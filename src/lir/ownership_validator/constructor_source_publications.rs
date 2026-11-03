//! PROPOSED: actual local ConstructSum sources and complete physical frames.
//! Existing construction/leaf/token authority is observed, never fabricated.
//! No ABI/phi/loop admission, whole-group loan/copy issuer or marker transport.
use super::{
    CfgOwnershipFrame, CleanupObligation, OwnershipAuthorityRoot, OwnershipValidator,
    PlanAuthority, apply_instruction_ownership_under, distinct_owned_atoms, entry_ownership_frame,
    owned_local_value_atom, replace_cleanup_obligations, ultimate_value_root,
};
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::representation_classifier::MaterializedSumLayout;
use crate::lir::function::{BlockOrigin, LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{
    BlockId, InstId, LirFunctionId, MaterializedSumLayoutId, OwnershipAtomId, OwnershipTokenId,
    ValueBundleId, ValueId,
};
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::LirModule;
use crate::lir::provenance::{
    CleanupAction, LocalSumCleanupMemo, OwnershipAtomOrigin, OwnershipAtomSource,
    local_sum_cleanup_in,
};
use anyhow::{Result, anyhow};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstructorPublicationState {
    Held,
    RecordedEmptySource,
    RecordedOwnedSource,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstructorComponentRole {
    Tag,
    ActiveUnmanaged,
    ActiveOwned,
    Inactive,
}
pub struct ConstructorComponent {
    index: usize,
    source: Option<ValueId>,
    result: ValueId,
    representation: RepresentationId,
    role: ConstructorComponentRole,
    atom: Option<OwnershipAtomId>,
}
impl ConstructorComponent {
    pub fn index(&self) -> usize {
        self.index
    }
    pub fn source(&self) -> Option<ValueId> {
        self.source
    }
    pub fn result(&self) -> ValueId {
        self.result
    }
    pub fn representation(&self) -> RepresentationId {
        self.representation
    }
    pub fn role(&self) -> ConstructorComponentRole {
        self.role
    }
    pub fn atom(&self) -> Option<OwnershipAtomId> {
        self.atom
    }
}
pub struct ConstructorSourceOwner {
    component: usize,
    source: ValueId,
    result: ValueId,
    atom: OwnershipAtomId,
    token: OwnershipTokenId,
    position: usize,
}
impl ConstructorSourceOwner {
    pub fn component(&self) -> usize {
        self.component
    }
    pub fn source(&self) -> ValueId {
        self.source
    }
    pub fn result(&self) -> ValueId {
        self.result
    }
    pub fn atom(&self) -> OwnershipAtomId {
        self.atom
    }
    pub fn token(&self) -> OwnershipTokenId {
        self.token
    }
    pub fn position(&self) -> usize {
        self.position
    }
}
/// Scoped to this immutable module/function and the actual instruction/tuple.
/// A layout, tag, atom or numeric position alone cannot construct this record.
pub struct ConstructorPublication {
    function: LirFunctionId,
    block: BlockId,
    instruction: InstId,
    layout: MaterializedSumLayoutId,
    variant: SumVariant,
    tag: ValueId,
    state: ConstructorPublicationState,
    bundle: Option<ValueBundleId>,
    whole: Option<(OwnershipAtomId, OwnershipTokenId)>,
    components: Vec<ConstructorComponent>,
    owners: Vec<ConstructorSourceOwner>,
    before: CfgOwnershipFrame,
    residual: Option<CfgOwnershipFrame>,
    after: CfgOwnershipFrame,
    position: Option<usize>,
    problems: Vec<String>,
}
impl ConstructorPublication {
    pub fn function(&self) -> LirFunctionId {
        self.function
    }
    pub fn block(&self) -> BlockId {
        self.block
    }
    pub fn instruction(&self) -> InstId {
        self.instruction
    }
    pub fn layout(&self) -> MaterializedSumLayoutId {
        self.layout
    }
    pub fn variant(&self) -> SumVariant {
        self.variant
    }
    pub fn tag(&self) -> ValueId {
        self.tag
    }
    pub fn state(&self) -> ConstructorPublicationState {
        self.state
    }
    pub fn bundle(&self) -> Option<ValueBundleId> {
        self.bundle
    }
    pub fn whole_owner(&self) -> Option<(OwnershipAtomId, OwnershipTokenId)> {
        self.whole
    }
    pub fn components(&self) -> &[ConstructorComponent] {
        &self.components
    }
    pub fn owners(&self) -> &[ConstructorSourceOwner] {
        &self.owners
    }
    pub fn position(&self) -> Option<usize> {
        self.position
    }
    pub fn before_cleanup(&self) -> Vec<CleanupAction> {
        self.before.cleanup_actions()
    }
    pub fn residual_cleanup(&self) -> Option<Vec<CleanupAction>> {
        self.residual.as_ref().map(|f| f.cleanup_actions())
    }
    pub fn after_cleanup(&self) -> Vec<CleanupAction> {
        self.after.cleanup_actions()
    }
    pub fn active_roots_preserved(&self) -> bool {
        self.before.active_stack_roots == self.after.active_stack_roots
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
    pub fn group_marker_issued(&self) -> bool {
        false
    }
    pub fn runtime_custody_issued(&self) -> bool {
        false
    }
}
pub struct ConstructorSourcePublicationsAnalysis<'a> {
    module: &'a LirModule,
    function: LirFunctionId,
    publications: Vec<ConstructorPublication>,
    final_frame: Option<CfgOwnershipFrame>,
    problems: Vec<String>,
}
impl ConstructorSourcePublicationsAnalysis<'_> {
    pub fn function(&self) -> LirFunctionId {
        self.function
    }
    pub fn publications(&self) -> &[ConstructorPublication] {
        &self.publications
    }
    pub fn layout_for(&self, row: usize) -> Option<&MaterializedSumLayout> {
        self.publications
            .get(row)
            .and_then(|p| self.module.materialized_sum_layouts.get(p.layout))
    }
    pub fn final_cleanup(&self) -> Option<Vec<CleanupAction>> {
        self.final_frame.as_ref().map(|f| f.cleanup_actions())
    }
    pub fn problems(&self) -> &[String] {
        &self.problems
    }
    pub fn conditional_transport_examined(&self) -> bool {
        false
    }
    pub fn runtime_custody_examined(&self) -> bool {
        false
    }
    pub fn loop_versions_examined(&self) -> bool {
        false
    }
}
fn invalid(message: &str) -> anyhow::Error {
    anyhow!("P3ConstructorSource: {message}")
}
fn owned_token(function: &LirFunction, atom: OwnershipAtomId) -> Result<OwnershipTokenId> {
    let data = function
        .ownership_provenance
        .atoms
        .get(atom)
        .ok_or_else(|| invalid("owner atom missing"))?;
    let OwnershipAtomOrigin::Owned { token, source } = data.origin else {
        return Err(invalid("source is not an actual owned atom"));
    };
    if function
        .ownership_provenance
        .tokens
        .get(token)
        .is_none_or(|t| t.source != source)
    {
        return Err(invalid("actual owner token/source differs"));
    }
    Ok(token)
}
fn has_entry_predecessor(function: &LirFunction, entry: BlockId) -> bool {
    function.blocks.iter().any(|(_, b)| {
        b.terminator.as_ref().is_some_and(|t| match &t.operation {
            Terminator::Jump { target, .. } => *target == entry,
            Terminator::Branch {
                then_target,
                else_target,
                ..
            } => *then_target == entry || *else_target == entry,
            Terminator::Switch {
                arms,
                default_target,
                ..
            } => *default_target == entry || arms.iter().any(|a| a.target == entry),
            Terminator::Return { .. }
            | Terminator::Trap { .. }
            | Terminator::AbortInvalidSumTag { .. }
            | Terminator::Unreachable => false,
        })
    })
}
fn bind(
    module: &LirModule,
    function: &LirFunction,
    payload: &[ValueId],
    out: &mut ConstructorPublication,
    memo: &mut LocalSumCleanupMemo,
) -> Result<()> {
    let data = &function.instructions[out.instruction];
    let layout = module
        .materialized_sum_layouts
        .get(out.layout)
        .ok_or_else(|| invalid("canonical layout missing"))?;
    layout.validate(
        &module.representations.entries,
        module.selected_target.layout(),
    )?;
    let active = &layout.variant_regions[out.variant.ordinal()];
    let types = &module.representations.entries[layout.representation].components;
    if data.results.len() != types.len() || payload.len() != active.component_range.len() {
        return Err(invalid("complete canonical constructor arity differs"));
    }
    let whole = owned_local_value_atom(module, function, out.tag)?;
    let mut live_tokens = HashSet::new();
    for obligation in &out.before.acquisition_order {
        if let CleanupObligation::OwnedAtom(atom) = obligation {
            if !live_tokens.insert(owned_token(function, *atom)?) {
                return Err(invalid("before owner tokens repeat"));
            }
        }
    }
    let mut seen_atoms = HashSet::new();
    let mut seen_tokens = HashSet::new();
    for (index, &value) in data.results.iter().enumerate() {
        let result = &function.values[value];
        let canonical_representation = if index == 0 {
            layout.tag.representation
        } else {
            let region = layout
                .variant_regions
                .iter()
                .find(|r| r.component_range.contains(&index))
                .ok_or_else(|| invalid("canonical component position missing"))?;
            let metadata = &module.representations.entries[region.representation];
            let component = index - region.component_range.start;
            if let Some(aggregate) = &metadata.aggregate {
                *aggregate
                    .fields
                    .get(component)
                    .ok_or_else(|| invalid("canonical logical component missing"))?
            } else if component == 0 && !metadata.is_zero_sized() {
                region.representation
            } else {
                return Err(invalid("canonical logical component position differs"));
            }
        };
        if result.representation != canonical_representation {
            return Err(invalid("canonical result component representation differs"));
        }
        if result.definition
            != (ValueDefinition::InstructionResult {
                instruction: out.instruction,
                index: u16::try_from(index)?,
            })
            || result.lir_type != types[index]
        {
            return Err(invalid("complete output SSA origin/type differs"));
        }
        let (source, role) = if index == 0 {
            if result.representation != layout.tag.representation {
                return Err(invalid("actual constructor tag representation differs"));
            }
            (None, ConstructorComponentRole::Tag)
        } else if active.component_range.contains(&index) {
            let component = index - active.component_range.start;
            let source = payload[component];
            let input = &function.values[source];
            if input.representation != result.representation || input.lir_type != result.lir_type {
                return Err(invalid("complete active source/result component differs"));
            }
            let source_atom = owned_local_value_atom(module, function, source)?;
            if active.owned_components.contains(&u16::try_from(component)?) {
                let atom = source_atom.ok_or_else(|| invalid("managed component needs an actual owned source; loan/static issuers remain held"))?;
                let token = owned_token(function, atom)?;
                let positions: Vec<_> = out
                    .before
                    .acquisition_order
                    .iter()
                    .enumerate()
                    .filter_map(|(p, o)| (*o == CleanupObligation::OwnedAtom(atom)).then_some(p))
                    .collect();
                if !out.before.live_owned.contains(&atom)
                    || positions.len() != 1
                    || !seen_atoms.insert(atom)
                    || !seen_tokens.insert(token)
                {
                    return Err(invalid(
                        "source owner/token/live position missing or repeated",
                    ));
                }
                out.owners.push(ConstructorSourceOwner {
                    component,
                    source,
                    result: value,
                    atom,
                    token,
                    position: positions[0],
                });
                (Some(source), ConstructorComponentRole::ActiveOwned)
            } else {
                if source_atom.is_some() {
                    return Err(invalid(
                        "unlisted active component still owns a real obligation",
                    ));
                }
                (Some(source), ConstructorComponentRole::ActiveUnmanaged)
            }
        } else {
            if !matches!(result.ownership, ValueOwnership::Consumed)
                || result.ownership_atom.expand().is_some()
            {
                return Err(invalid(
                    "inactive output is not actual unowned semantic poison",
                ));
            }
            (None, ConstructorComponentRole::Inactive)
        };
        out.components.push(ConstructorComponent {
            index,
            source,
            result: value,
            representation: result.representation,
            role,
            atom: result.ownership_atom.expand(),
        });
    }
    let actual_sources = distinct_owned_atoms(module, function, payload)?;
    if actual_sources.iter().copied().collect::<HashSet<_>>() != seen_atoms
        || actual_sources.len() != out.owners.len()
    {
        return Err(invalid(
            "canonical active owners differ from the complete actual payload",
        ));
    }
    if out.owners.is_empty() != whole.is_none() {
        return Err(invalid(
            "empty/owned source publication does not match actual whole-sum owner",
        ));
    }
    let bundles: Vec<_> = function
        .ownership_provenance
        .bundles
        .iter()
        .filter_map(|(id, b)| {
            (b.values.as_slice() == data.results.as_slice()
                && b.representation == layout.representation
                && b.ownership_atom.expand() == whole
                && b.field_atoms.len() == data.results.len()
                && b.field_atoms
                    .iter()
                    .zip(&data.results)
                    .all(|(a, v)| a.expand() == function.values[*v].ownership_atom.expand()))
            .then_some(id)
        })
        .collect();
    if bundles.len() != 1 {
        return Err(invalid(
            "exact whole constructor bundle absent or ambiguous",
        ));
    }
    out.bundle = Some(bundles[0]);
    if let Some(atom) = whole {
        let token = owned_token(function, atom)?;
        if live_tokens.contains(&token) {
            return Err(invalid("whole token already live before publication"));
        }
        let origin = function.ownership_provenance.atoms[atom].origin;
        if !matches!(origin,OwnershipAtomOrigin::Owned {source:OwnershipAtomSource::SumConstruction {layout:l,variant:v},..}if l==out.layout && v==out.variant)
            || out.before.live_owned.contains(&atom)
            || seen_atoms.contains(&atom)
            || seen_tokens.contains(&token)
        {
            return Err(invalid(
                "actual construction whole owner/token/origin differs",
            ));
        }
        let resolved =
            local_sum_cleanup_in(module, function, out.tag, atom, memo).map_err(|e| invalid(&e))?;
        if resolved != Some((bundles[0], out.layout, out.variant)) {
            return Err(invalid("checked local whole-group lineage differs"));
        }
        for leaf in &out.owners {
            if !matches!(ultimate_value_root(module,function,leaf.result)?,OwnershipAuthorityRoot::Owned(root)if root==atom)
            {
                return Err(invalid(
                    "actual output leaf does not borrow from this whole owner",
                ));
            }
        }
        out.whole = Some((atom, token));
    }
    let removed: Vec<_> = out
        .owners
        .iter()
        .map(|o| CleanupObligation::OwnedAtom(o.atom))
        .collect();
    let replacements: Vec<_> = whole
        .into_iter()
        .map(CleanupObligation::OwnedAtom)
        .collect();
    let mut expected = out.before.clone();
    // The exact old constructor transition preserves all unrelated order/roots.
    replace_cleanup_obligations(out.instruction, &mut expected, &removed, &replacements)?;
    if expected != out.after {
        return Err(invalid("complete actual constructor frame differs"));
    }
    let position = if let Some(atom) = whole {
        out.after
            .acquisition_order
            .iter()
            .position(|o| *o == CleanupObligation::OwnedAtom(atom))
            .ok_or_else(|| invalid("published whole owner absent"))?
    } else {
        out.before.acquisition_order.len()
    };
    let source_position = out
        .owners
        .iter()
        .map(|o| o.position)
        .min()
        .unwrap_or(out.before.acquisition_order.len());
    if position != source_position {
        return Err(invalid(
            "actual publication position differs from real source relation",
        ));
    }
    let mut residual = out.before.clone();
    for leaf in &out.owners {
        residual.consume(out.instruction, leaf.atom)?;
    }
    if out.after.active_stack_roots != out.before.active_stack_roots
        || out
            .owners
            .iter()
            .any(|o| out.after.live_owned.contains(&o.atom))
    {
        return Err(invalid(
            "source leaf remains owned or unrelated roots changed",
        ));
    }
    out.residual = Some(residual);
    out.position = Some(position);
    out.state = if whole.is_some() {
        ConstructorPublicationState::RecordedOwnedSource
    } else {
        ConstructorPublicationState::RecordedEmptySource
    };
    Ok(())
}
/// Optional initial ordinary-source facts only. It neither changes legacy
/// acceptance nor turns a layout/tag/zero pointer into a group entitlement.
pub fn analyze_constructor_source_publications(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<ConstructorSourcePublicationsAnalysis<'_>> {
    module
        .functions
        .get(id)
        .ok_or_else(|| invalid("function missing"))?;
    OwnershipValidator::validate(module)?;
    observe_constructor_source_publications(module, id)
}

// SOURCE: reused only after ordinary validation or K1's complete ownership
// observation with exactly recognized empty bundle shapes excepted.
pub(super) fn observe_constructor_source_publications(
    module: &LirModule,
    id: LirFunctionId,
) -> Result<ConstructorSourcePublicationsAnalysis<'_>> {
    let function = module
        .functions
        .get(id)
        .ok_or_else(|| invalid("function missing"))?;
    let mut out = ConstructorSourcePublicationsAnalysis {
        module,
        function: id,
        publications: Vec::new(),
        final_frame: None,
        problems: Vec::new(),
    };
    let entry = function
        .entry_block
        .ok_or_else(|| invalid("entry missing"))?;
    if function.blocks[entry].origin != BlockOrigin::Semantic
        || has_entry_predecessor(function, entry)
    {
        out.problems.push("ordinary initial entry/no incoming cycle required; loop/version/source issuers remain held".into());
        return Ok(out);
    }
    let mut frame = entry_ownership_frame(function, entry)?;
    let mut memo = LocalSumCleanupMemo::default();
    for &instruction in &function.blocks[entry].instructions {
        let before = frame.clone();
        frame = apply_instruction_ownership_under(
            module,
            function,
            entry,
            instruction,
            &frame,
            PlanAuthority::of(module),
        )?;
        let Instruction::ConstructSum {
            layout,
            variant,
            ref payload,
        } = function.instructions[instruction].operation
        else {
            continue;
        };
        let tag = *function.instructions[instruction]
            .results
            .first()
            .ok_or_else(|| invalid("actual constructor tag missing"))?;
        let mut row = ConstructorPublication {
            function: id,
            block: entry,
            instruction,
            layout,
            variant,
            tag,
            state: ConstructorPublicationState::Held,
            bundle: None,
            whole: None,
            components: Vec::new(),
            owners: Vec::new(),
            before,
            residual: None,
            after: frame.clone(),
            position: None,
            problems: Vec::new(),
        };
        if let Err(e) = bind(module, function, payload, &mut row, &mut memo) {
            row.problems.push(format!("{e:#}"));
        }
        out.publications.push(row);
    }
    out.final_frame = Some(frame);
    Ok(out)
}

// PROPOSED: bounded direct-diamond adapter; no ordinary caller or admission.
mod direct_join;
#[cfg(test)]
pub(crate) use direct_join::direct_join_fault_control;
pub use direct_join::{
    DirectConstructorJoinAnalysis, DirectConstructorJoinDeclaration, DirectConstructorJoinEdge,
    DirectConstructorJoinIncoming, analyze_direct_constructor_join,
};

// PROPOSED: optional K3b two-unrelated-owner observation, no ordinary admission.
#[cfg(test)]
pub(crate) use direct_join::two_unrelated_join_fault_control;
pub use direct_join::{
    AdditionalConstructorJoinEdge, AdditionalConstructorJoinIncoming,
    TwoUnrelatedConstructorJoinAnalysis, TwoUnrelatedConstructorJoinDeclaration,
    analyze_two_unrelated_constructor_join,
};

// PROPOSED: K4a Case dispatch/read observations; no transfer or custody.
pub use direct_join::{
    CaseDispatchEdge, CaseDispatchGuardsAnalysis, CasePayloadRead, analyze_case_dispatch_guards,
};

// PROPOSED: bounded actual Case transitions, observation only.
pub use direct_join::{CaseTransition, CaseTransitionsAnalysis, analyze_case_transitions};

pub use direct_join::{CaseLivePath, CaseLivenessAnalysis, analyze_case_liveness};

pub use direct_join::{CaseTerminalPath, CaseTerminalsAnalysis, analyze_case_terminals};

pub use direct_join::{
    ConditionalJoinPath, ConditionalJoinReports, analyze_conditional_join_reports,
};

pub use direct_join::{PrefixCallBoundary, PrefixEntryReports, analyze_prefix_entry_reports};

#[cfg(test)]
pub(crate) use direct_join::analyze_helper_call_source;

#[cfg(test)]
pub(crate) use direct_join::{
    DecidedConditionalCallSource, analyze_decided_conditional_call_source,
};

#[cfg(test)]
pub(crate) use direct_join::{G3Readings, validate_parameter_case_after_shapes};
