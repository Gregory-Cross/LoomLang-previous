// SOURCE D1102-MS9/MS10/MS11: producer-shaped whole-sum contract readings.
// cfg(test) queries/identity-only discharge; normal module paths never opt in.
use super::*;
use crate::lir::ids::ValueBundleId;
use crate::lir::managed_group_transaction::{
    CheckedCustodyAbi, CheckedCustodyOwnership, CheckedRoots, CustodyAbiCheck, CustodyRequirement,
    CustodyRoots, check_custody_abi,
};
use crate::lir::provenance::{BorrowOrigin, BorrowRoot};
use crate::lir::types::{BorrowSource, SumGroupBoundary, SumGroupDescriptor};
use crate::pcg::ids::CallableEntrySignatureId;

fn bad(message: &str) -> anyhow::Error {
    anyhow!("DecidedWholeSum: {message}")
}
fn profile(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<CheckedCustodyAbi<'_>> {
    let f = module
        .functions
        .get(id)
        .ok_or_else(|| bad("function absent"))?;
    let FunctionOrigin::Source(definition) = f.origin else {
        return Err(bad("Source function required"));
    };
    if f.calling_convention != crate::lir::function::LirCallingConvention::LoomInternal
        || f.semantic_signature.is_none()
        || module
            .functions
            .values()
            .filter(|f| f.source_def_id() == Some(definition))
            .count()
            != 1
        || module
            .callable_signatures
            .by_definition
            .get(definition)
            .copied()
            .flatten()
            != Some(protocol)
    {
        return Err(bad("exact Source/Protocol identity required"));
    }
    let abi = module
        .callable_signatures
        .abi(protocol)
        .map_err(|_| bad("Protocol ABI absent"))?;
    if module.abi_signatures.get(abi) != Some(&f.abi_signature) {
        return Err(bad("complete Protocol ABI differs"));
    }
    let CustodyAbiCheck::Checked(checked) = check_custody_abi(
        module,
        &f.abi_signature,
        CustodyRoots::Protocol(protocol),
        CustodyRequirement::Optional,
    )
    .map_err(|e| bad(&e.to_string()))?
    else {
        return Err(bad("supported checked custody profile required"));
    };
    if checked.roots() != CheckedRoots::Protocol(protocol) {
        return Err(bad("Protocol roots required"));
    }
    // SOURCE: T2 keeps its own first-status order. Once Checked, preserve the
    // ordinary ABI ownership rule for ALL lanes, including non-group lanes.
    OwnershipValidator::validate_abi_ownership(
        module,
        &f.abi_signature.params,
        &f.abi_signature.returns,
    )?;
    Ok(checked)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    Entry(u16),
    Call(InstId),
    Construction(
        crate::lir::ids::MaterializedSumLayoutId,
        crate::lir::inst::SumVariant,
        InstId,
    ),
}
// SOURCE fields private: no caller can manufacture a carrier exemption.
pub(crate) struct CheckedDecidedGroup<'a> {
    module: &'a LirModule,
    function: LirFunctionId,
    checked: CheckedCustodyAbi<'a>,
    descriptor: &'a SumGroupDescriptor,
    tuple: &'a [ValueId],
    bundle: ValueBundleId,
    owner: OwnershipAtomId,
}
impl std::fmt::Debug for CheckedDecidedGroup<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckedDecidedGroup")
            .field("function", &self.function)
            .field("bundle", &self.bundle)
            .field("owner", &self.owner)
            .finish_non_exhaustive()
    }
}
impl CheckedDecidedGroup<'_> {
    pub(crate) fn module(&self) -> &LirModule {
        self.module
    }
    pub(crate) fn owner(&self) -> OwnershipAtomId {
        self.owner
    }
    pub(crate) fn bundle(&self) -> ValueBundleId {
        self.bundle
    }
    pub(crate) fn tuple(&self) -> &[ValueId] {
        self.tuple
    }
    pub(crate) fn descriptor(&self) -> &SumGroupDescriptor {
        self.descriptor
    }
    pub(crate) fn protocol_roots_checked(&self) -> bool {
        matches!(self.checked.roots(), CheckedRoots::Protocol(_))
    }
    pub(crate) fn tag_carrier(
        &self,
        value: ValueId,
        representation: crate::compiler::lowering_plan::RepresentationId,
        atom: OwnershipAtomId,
    ) -> bool {
        self.tuple.first() == Some(&value)
            && self.descriptor.layout.tag.representation == representation
            && self.owner == atom
    }
    pub(crate) fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn same_group(a: &SumGroupDescriptor, b: &SumGroupDescriptor) -> bool {
    a.semantic_root == b.semantic_root
        && a.semantic_sum == b.semantic_sum
        && a.path == b.path
        && a.layout == b.layout
        && a.logical == b.logical
        && a.physical == b.physical
}
fn shape<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
    checked: CheckedCustodyAbi<'a>,
    descriptor: &'a SumGroupDescriptor,
    tuple: &'a [ValueId],
    origin: Origin,
) -> Result<CheckedDecidedGroup<'a>> {
    shape_under(module, id, checked, descriptor, tuple, origin, None)
}
fn shape_under<'a>(
    module: &'a LirModule,
    id: LirFunctionId,
    checked: CheckedCustodyAbi<'a>,
    descriptor: &'a SumGroupDescriptor,
    tuple: &'a [ValueId],
    origin: Origin,
    aliases: Option<&case_transport::RawCaseAliases>,
) -> Result<CheckedDecidedGroup<'a>> {
    let f = &module.functions[id];
    if descriptor.tag_position != descriptor.logical_range.start
        || tuple.len() != descriptor.logical_range.len()
        || tuple.len() != descriptor.layout.variant_regions[1].component_range.end
        || tuple.is_empty()
    {
        return Err(bad("complete tag-first group required"));
    }
    let mut values = HashSet::new();
    if tuple.iter().any(|v| !values.insert(*v)) {
        return Err(bad("group repeats a value"));
    }
    let bundles: Vec<_> = f
        .ownership_provenance
        .bundles
        .iter()
        .filter(|(_, b)| {
            b.values.as_slice() == tuple && b.representation == descriptor.layout.representation
        })
        .collect();
    if bundles.len() != 1 {
        return Err(bad("unique recorded whole group bundle required"));
    }
    let (bundle, record) = bundles[0];
    let owner = record
        .ownership_atom
        .expand()
        .ok_or_else(|| bad("whole group owner absent"))?;
    if record.field_atoms.len() != tuple.len()
        || record.field_atoms.first().and_then(|a| a.expand()) != Some(owner)
    {
        return Err(bad("whole owner must be field_atoms[0]"));
    }
    let tag = f.values.get(tuple[0]).ok_or_else(|| bad("tag absent"))?;
    let (source, value_origin) = match origin {
        Origin::Entry(index) => (
            OwnershipAtomSource::Parameter(index),
            OwnedOrigin::Parameter(index),
        ),
        Origin::Call(_) => (OwnershipAtomSource::CallResult, OwnedOrigin::CallResult),
        Origin::Construction(layout, variant, _) => (
            OwnershipAtomSource::SumConstruction { layout, variant },
            OwnedOrigin::SumConstruction { layout, variant },
        ),
    };
    let atom = f
        .ownership_provenance
        .atoms
        .get(owner)
        .ok_or_else(|| bad("whole atom absent"))?;
    let OwnershipAtomOrigin::Owned {
        token,
        source: actual,
    } = atom.origin
    else {
        return Err(bad("whole tag is not owned"));
    };
    if actual != source
        || atom.representation != Some(descriptor.layout.representation)
        || f.ownership_provenance.tokens.get(token).map(|t| t.source) != Some(source)
        || tag.representation != descriptor.layout.tag.representation
        || tag.ownership
            != (ValueOwnership::Owned {
                origin: value_origin,
            })
        || tag.ownership_atom.expand() != Some(owner)
    {
        return Err(bad("tag-carried whole source/representation differs"));
    }
    if f.values.iter().any(|(v, data)| {
        v != tuple[0]
            && data.ownership_atom.expand() == Some(owner)
            && !aliases.is_some_and(|a| a.permits(module, id, tuple[0], v))
    }) || f.ownership_provenance.atoms.iter().any(|(a, data)| {
        a != owner
            && matches!(data.origin,OwnershipAtomOrigin::Owned{token:other,..}if other==token)
    }) {
        return Err(bad("whole atom/token aliases another owner"));
    }
    let mut fields = HashSet::from([owner]);
    for (lane, &value) in tuple.iter().enumerate().skip(1) {
        let data = f
            .values
            .get(value)
            .ok_or_else(|| bad("projection value absent"))?;
        if let Origin::Construction(_, variant, _) = origin {
            if !descriptor.layout.variant_regions[variant.ordinal()]
                .component_range
                .contains(&lane)
            {
                if data.ownership != ValueOwnership::Consumed
                    || data.ownership_atom.is_some()
                    || record.field_atoms[lane].is_some()
                {
                    return Err(bad(
                        "inactive construction lane must be Consumed and atomless",
                    ));
                }
                continue;
            }
        }
        if matches!(
            module.representations.ownership_shape(data.representation),
            crate::lir::module::OwnershipShape::Trivial
        ) {
            if data.ownership != ValueOwnership::Trivial
                || data.ownership_atom.is_some()
                || record.field_atoms[lane].is_some()
            {
                return Err(bad("trivial-shaped lane must be Trivial and atomless"));
            }
            continue;
        }
        let field = record.field_atoms[lane]
            .expand()
            .ok_or_else(|| bad("projection field atom absent"))?;
        if data.ownership
            != (ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            })
            || data.ownership_atom.expand() != Some(field)
            || !fields.insert(field)
        {
            return Err(bad(
                "every non-tag lane must be its own projection, not an owner",
            ));
        }
        let meta = f
            .ownership_provenance
            .atoms
            .get(field)
            .ok_or_else(|| bad("projection atom absent"))?;
        let OwnershipAtomOrigin::Borrowed { region } = meta.origin else {
            return Err(bad("projection is not a borrowed atom"));
        };
        let region = f
            .ownership_provenance
            .regions
            .get(region)
            .ok_or_else(|| bad("projection region absent"))?;
        let origin_matches = match origin {
            Origin::Entry(_) | Origin::Call(_) => matches!(region.origin,
                BorrowOrigin::Projection { source, component }
                    if source == bundle && usize::from(component) == lane),
            Origin::Construction(_, variant, instruction) => {
                let active = &descriptor.layout.variant_regions[variant.ordinal()];
                let Instruction::ConstructSum { payload, .. } =
                    &f.instructions[instruction].operation
                else {
                    return Err(bad("construction producer absent"));
                };
                let component = lane - active.component_range.start;
                matches!(region.origin, BorrowOrigin::Projection { source, component: actual }
                    if usize::from(actual) == component && source != bundle
                    && payload.len() == active.component_range.len()
                    && f.ownership_provenance.bundles.get(source).is_some_and(|b|
                        b.values.as_slice() == payload.as_slice()
                        && b.representation == active.representation)
                    && payload.get(component).is_some_and(|v|
                        f.values[*v].representation == data.representation
                        && f.values[*v].lir_type == data.lir_type))
            }
        };
        if meta.representation != Some(data.representation)
            || region.root != BorrowRoot::OwnedAtom(owner)
            || region.parent.is_some()
            || !origin_matches
            || f.values.iter().any(|(other, d)| {
                other != value
                    && d.ownership_atom.expand() == Some(field)
                    && !aliases.is_some_and(|a| a.permits(module, id, value, other))
            })
        {
            return Err(bad("projection region/root/source/component differs"));
        }
    }
    Ok(CheckedDecidedGroup {
        module,
        function: id,
        checked,
        descriptor,
        tuple,
        bundle,
        owner,
    })
}
pub(crate) fn check_decided_entry_group(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
    index: usize,
) -> Result<CheckedDecidedGroup<'_>> {
    let checked = profile(module, id, protocol)?;
    let group = checked
        .group(index)
        .ok_or_else(|| bad("profile group absent"))?;
    if group.boundary() != SumGroupBoundary::Parameter
        || group.ownership() != CheckedCustodyOwnership::Consumed
    {
        return Err(bad("Consumed parameter group required"));
    }
    let descriptor = group.descriptor();
    let f = &module.functions[id];
    let entry = f.entry_block.ok_or_else(|| bad("entry absent"))?;
    let params = &f
        .blocks
        .get(entry)
        .ok_or_else(|| bad("entry block absent"))?
        .params;
    if params.len() != f.abi_signature.params.len() || descriptor.logical_range.end > params.len() {
        return Err(bad("entry arity differs"));
    }
    let tuple = &params[descriptor.logical_range.clone()];
    for (offset, &value) in tuple.iter().enumerate() {
        let lane = descriptor.logical_range.start + offset;
        let data = &f.values[value];
        let parameter = &f.abi_signature.params[lane];
        if data.definition
            != (ValueDefinition::BlockParameter {
                block: entry,
                index: u16::try_from(lane)?,
            })
            || data.representation != parameter.representation
            || data.lir_type != parameter.ty
        {
            return Err(bad("entry SSA/type differs"));
        }
    }
    let tag = u16::try_from(descriptor.tag_position)?;
    shape(module, id, checked, descriptor, tuple, Origin::Entry(tag))
}
pub(crate) fn check_decided_call_result_group(
    module: &LirModule,
    caller: LirFunctionId,
    instruction: InstId,
    callee: LirFunctionId,
    protocol: CallableEntrySignatureId,
    index: usize,
) -> Result<CheckedDecidedGroup<'_>> {
    check_decided_call_result_group_under(
        module,
        caller,
        instruction,
        callee,
        protocol,
        index,
        None,
    )
}
fn check_decided_call_result_group_under<'a>(
    module: &'a LirModule,
    caller: LirFunctionId,
    instruction: InstId,
    callee: LirFunctionId,
    protocol: CallableEntrySignatureId,
    index: usize,
    aliases: Option<&case_transport::RawCaseAliases>,
) -> Result<CheckedDecidedGroup<'a>> {
    let checked = profile(module, callee, protocol)?;
    let group = checked
        .group(index)
        .ok_or_else(|| bad("profile group absent"))?;
    if group.boundary() != SumGroupBoundary::Result
        || group.ownership() != CheckedCustodyOwnership::Produced
    {
        return Err(bad("Produced result group required"));
    }
    let descriptor = group.descriptor();
    let f = module
        .functions
        .get(caller)
        .ok_or_else(|| bad("caller absent"))?;
    let data = f
        .instructions
        .get(instruction)
        .ok_or_else(|| bad("call absent"))?;
    let Instruction::CallStatic { function, args } = &data.operation else {
        return Err(bad("direct source call required"));
    };
    let abi = &module.functions[callee].abi_signature;
    if *function != callee
        || args.len() != abi.params.len()
        || data.results.len() != abi.returns.len()
        || descriptor.logical_range.end > data.results.len()
    {
        return Err(bad("actual complete call arity differs"));
    }
    for (&value, p) in args.iter().zip(&abi.params) {
        if f.values[value].lir_type != p.ty || f.values[value].representation != p.representation {
            return Err(bad("actual call argument type differs"));
        }
    }
    for (lane, (&value, result)) in data.results.iter().zip(&abi.returns).enumerate() {
        let v = &f.values[value];
        if v.definition
            != (ValueDefinition::InstructionResult {
                instruction,
                index: u16::try_from(lane)?,
            })
            || v.lir_type != result.ty
            || v.representation != result.representation
        {
            return Err(bad("actual call result SSA/type differs"));
        }
    }
    let tuple = &data.results[descriptor.logical_range.clone()];
    shape_under(
        module,
        caller,
        checked,
        descriptor,
        tuple,
        Origin::Call(instruction),
        aliases,
    )
}
pub(crate) struct DecidedEntryFrame<'a> {
    module: &'a LirModule,
    function: LirFunctionId,
    protocol: CallableEntrySignatureId,
    frame: CfgOwnershipFrame,
    groups: Vec<CheckedDecidedGroup<'a>>,
}
impl std::fmt::Debug for DecidedEntryFrame<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DecidedEntryFrame")
            .field("groups", &self.groups.len())
            .finish_non_exhaustive()
    }
}
impl DecidedEntryFrame<'_> {
    pub(crate) fn group_count(&self) -> usize {
        self.groups.len()
    }
    pub(crate) fn cleanup(&self) -> Vec<crate::lir::provenance::CleanupAction> {
        self.frame.cleanup_actions()
    }
}
pub(crate) fn decided_entry_frame(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<DecidedEntryFrame<'_>> {
    let checked = profile(module, id, protocol)?;
    let f = &module.functions[id];
    let entry = f.entry_block.ok_or_else(|| bad("entry absent"))?;
    let params = &f.blocks[entry].params;
    if params.len() != f.abi_signature.params.len() {
        return Err(bad("entry arity differs"));
    }
    let mut groups = Vec::new();
    let mut covered = vec![None; params.len()];
    for i in 0..checked.group_count() {
        let g = checked.group(i).ok_or_else(|| bad("group absent"))?;
        if g.boundary() == SumGroupBoundary::Parameter
            && g.ownership() == CheckedCustodyOwnership::Consumed
        {
            let group = check_decided_entry_group(module, id, protocol, i)?;
            let n = groups.len();
            for lane in group.descriptor.logical_range.clone() {
                if covered[lane].replace(n).is_some() {
                    return Err(bad("entry groups overlap"));
                }
            }
            groups.push(group);
        }
    }
    let mut frame = CfgOwnershipFrame::default();
    let mut roots = HashMap::new();
    for (index, (&value, parameter)) in params.iter().zip(&f.abi_signature.params).enumerate() {
        let atom = if let Some(g) = covered[index] {
            let g = &groups[g];
            if index != g.descriptor.tag_position {
                continue;
            }
            let root = OwnershipAuthorityRoot::Owned(g.owner);
            if let Some(first_index) = roots.insert(root, index) {
                return Err(LirOwnershipContractError::ConsumedEntryParametersAliased {
                    first_index,
                    second_index: index,
                    root,
                }
                .into());
            }
            g.owner
        } else {
            // SOURCE exact ordinary root comparison AND first-error order.
            if parameter.ownership == ParameterOwnership::Consumed {
                let root = ultimate_value_root(module, f, value)?;
                if let Some(first_index) = roots.insert(root, index) {
                    return Err(LirOwnershipContractError::ConsumedEntryParametersAliased {
                        first_index,
                        second_index: index,
                        root,
                    }
                    .into());
                }
            }
            OwnershipValidator::validate_entry_parameter(module, f, index, value, parameter)?;
            if parameter.ownership != ParameterOwnership::Consumed {
                continue;
            }
            owned_value_atom_checked(Some(module), f, value)?
                .ok_or_else(|| bad("non-group entry owner absent"))?
        };
        if !frame.live_owned.insert(atom) {
            return Err(bad("consumed entry whole owners alias"));
        }
        frame
            .acquisition_order
            .push(CleanupObligation::OwnedAtom(atom));
    }
    frame.validate_invariant()?;
    Ok(DecidedEntryFrame {
        module,
        function: id,
        protocol,
        frame,
        groups,
    })
}
// SOURCE G10-01 ruling: both construction readings require semantic authority
// and actual owned managed payload sources. This grants no body acceptance.
fn check_construction_semantic_payload(
    module: &LirModule,
    function: &LirFunction,
    descriptor: &SumGroupDescriptor,
    layout: crate::lir::ids::MaterializedSumLayoutId,
    variant: crate::lir::inst::SumVariant,
    payload: &[ValueId],
    error: fn(&str) -> anyhow::Error,
) -> Result<()> {
    let mut roots = module
        .sum_layout_by_semantic
        .iter()
        .filter(|(_, id)| **id == Some(layout))
        .map(|(id, _)| id);
    if roots.next() != Some(descriptor.semantic_sum) || roots.next().is_some() {
        return Err(error("construction semantic sum root absent or ambiguous"));
    }
    let active = &descriptor.layout.variant_regions[variant.ordinal()];
    if payload.len() != active.component_range.len() {
        return Err(error("construction payload arity differs"));
    }
    for &component in &active.owned_components {
        let value = payload[usize::from(component)];
        if !matches!(
            function.values[value].ownership,
            ValueOwnership::Owned { .. }
        ) || owned_local_value_atom(module, function, value)?.is_none()
        {
            return Err(error(
                "owned construction requires actual owned managed payload sources",
            ));
        }
    }
    Ok(())
}
fn return_groups(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
    block: BlockId,
) -> Result<Vec<CheckedDecidedGroup<'_>>> {
    let checked = profile(module, id, protocol)?;
    let f = &module.functions[id];
    let Some(Terminator::Return { values }) = f
        .blocks
        .get(block)
        .and_then(|b| b.terminator.as_ref())
        .map(|t| &t.operation)
    else {
        return Err(bad("actual Return absent"));
    };
    if values.len() != f.abi_signature.returns.len() {
        return Err(bad("Return arity differs"));
    }
    let mut out = Vec::new();
    let mut owners = HashSet::new();
    for index in 0..checked.group_count() {
        let group = checked.group(index).ok_or_else(|| bad("group absent"))?;
        if group.boundary() != SumGroupBoundary::Result
            || group.ownership() != CheckedCustodyOwnership::Produced
        {
            continue;
        }
        let descriptor = group.descriptor();
        if descriptor.logical_range.end > values.len() {
            return Err(bad("Return group range differs"));
        }
        let tuple = &values[descriptor.logical_range.clone()];
        let tag = *tuple.first().ok_or_else(|| bad("Return group absent"))?;
        let data = &f.values[tag];
        for (offset, &value) in tuple.iter().enumerate() {
            let result = &f.abi_signature.returns[descriptor.logical_range.start + offset];
            if f.values[value].lir_type != result.ty
                || f.values[value].representation != result.representation
            {
                return Err(bad("Return lane type differs"));
            }
        }
        let origin = match data.ownership {
            ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(t),
            } => {
                let candidate = (0..checked.group_count())
                    .find(|&i| {
                        checked.group(i).is_some_and(|g| {
                            g.boundary() == SumGroupBoundary::Parameter
                                && g.descriptor().tag_position == usize::from(t)
                        })
                    })
                    .ok_or_else(|| bad("Return entry group absent"))?;
                let p = check_decided_entry_group(module, id, protocol, candidate)?;
                if !same_group(p.descriptor, descriptor) || p.tuple != tuple {
                    return Err(bad("Return is not the complete actual entry group"));
                }
                Origin::Entry(t)
            }
            ValueOwnership::Owned {
                origin: OwnedOrigin::CallResult,
            } => {
                let ValueDefinition::InstructionResult { instruction, .. } = data.definition else {
                    return Err(bad("Return CallResult producer absent"));
                };
                let Instruction::CallStatic {
                    function: callee, ..
                } = f.instructions[instruction].operation
                else {
                    return Err(bad("Return call producer differs"));
                };
                let cf = &module.functions[callee];
                let def = cf
                    .source_def_id()
                    .ok_or_else(|| bad("Return callee Source absent"))?;
                let cp = module
                    .callable_signatures
                    .by_definition
                    .get(def)
                    .copied()
                    .flatten()
                    .ok_or_else(|| bad("Return callee Protocol absent"))?;
                let cc = profile(module, callee, cp)?;
                let ci = (0..cc.group_count())
                    .find(|&i| {
                        cc.group(i).is_some_and(|g| {
                            g.boundary() == SumGroupBoundary::Result
                                && same_group(g.descriptor(), descriptor)
                        })
                    })
                    .ok_or_else(|| bad("Return producer group absent"))?;
                let p = check_decided_call_result_group(module, id, instruction, callee, cp, ci)?;
                if p.tuple != tuple {
                    return Err(bad("Return is not the complete actual call result"));
                }
                Origin::Call(instruction)
            }
            ValueOwnership::Owned {
                origin: OwnedOrigin::SumConstruction { layout, variant },
            } => {
                let ValueDefinition::InstructionResult {
                    instruction,
                    index: 0,
                } = data.definition
                else {
                    return Err(bad("Return construction tag definition differs"));
                };
                let ins = &f.instructions[instruction];
                if !matches!(ins.operation,Instruction::ConstructSum{layout:l,variant:v,..}if l==layout&&v==variant)
                    || ins.results.as_slice() != tuple
                    || module.materialized_sum_layouts.get(layout) != Some(&descriptor.layout)
                    || tuple.iter().enumerate().any(|(index, value)| {
                        !matches!(f.values[*value].definition, ValueDefinition::InstructionResult {
                            instruction: producer, index: lane,
                        } if producer == instruction && usize::from(lane) == index)
                    })
                {
                    return Err(bad("Return construction producer/layout differs"));
                }
                let Instruction::ConstructSum { payload, .. } = &ins.operation else {
                    return Err(bad("Return construction producer/layout differs"));
                };
                check_construction_semantic_payload(
                    module, f, descriptor, layout, variant, payload, bad,
                )?;
                Origin::Construction(layout, variant, instruction)
            }
            _ => {
                return Err(bad(
                    "Return must carry a whole entry/construction/call owner on its tag",
                ));
            }
        };
        let fresh = profile(module, id, protocol)?;
        let shape = shape(module, id, fresh, descriptor, tuple, origin)?;
        if !owners.insert(shape.owner) {
            return Err(bad("whole Return owner is repeated"));
        }
        out.push(shape);
    }
    Ok(out)
}
pub(super) fn discharge_identity_return_frame(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
    block: BlockId,
    frame: &CfgOwnershipFrame,
) -> Result<CfgOwnershipFrame> {
    if identity_structure(module, id, protocol)? != block {
        return Err(bad("identity Return block differs"));
    }
    let groups = return_groups(module, id, protocol, block)?;
    validate_decided_return_contract(module, &module.functions[id], block, id, protocol, &groups)?;
    let f = &module.functions[id];
    let Some(Terminator::Return { values }) =
        f.blocks[block].terminator.as_ref().map(|t| &t.operation)
    else {
        return Err(bad("Return absent"));
    };
    let mut terminal = frame.clone();
    let mut covered = vec![false; values.len()];
    let mut atoms = Vec::new();
    let mut seen = HashSet::new();
    for group in groups {
        for i in group.descriptor.logical_range.clone() {
            covered[i] = true;
        }
        if !seen.insert(group.owner) {
            return Err(bad("whole Return owner is repeated"));
        }
        atoms.push(group.owner);
    }
    for (i, (&v, r)) in values.iter().zip(&f.abi_signature.returns).enumerate() {
        if !covered[i] && r.ownership == ResultOwnership::Produced {
            let atom = owned_value_atom_checked(Some(module), f, v)?
                .ok_or_else(|| bad("non-group Return owner absent"))?;
            if seen.insert(atom) {
                atoms.push(atom);
            }
        }
    }
    for atom in atoms {
        if !terminal.live_owned.remove(&atom) {
            return Err(bad("returned whole owner is not live"));
        }
        let position = terminal
            .acquisition_order
            .iter()
            .position(|v| *v == CleanupObligation::OwnedAtom(atom))
            .ok_or_else(|| bad("returned owner absent from order"))?;
        terminal.acquisition_order.remove(position);
    }
    terminal.validate_invariant()?;
    if !terminal.live_owned.is_empty()
        || !terminal.active_stack_roots.is_empty()
        || !terminal.cleanup_actions().is_empty()
    {
        return Err(bad("Return leaves live ownership or cleanup obligations"));
    }
    Ok(terminal)
}
fn identity_structure(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<BlockId> {
    let checked = profile(module, id, protocol)?;
    if checked.group_count() != 2 {
        return Err(bad("flat identity requires two complete profile groups"));
    }
    let p = checked
        .group(0)
        .ok_or_else(|| bad("parameter group absent"))?;
    let r = checked.group(1).ok_or_else(|| bad("result group absent"))?;
    let f = &module.functions[id];
    if p.boundary() != SumGroupBoundary::Parameter
        || r.boundary() != SumGroupBoundary::Result
        || p.ownership() != CheckedCustodyOwnership::Consumed
        || r.ownership() != CheckedCustodyOwnership::Produced
        || !same_group(p.descriptor(), r.descriptor())
        || p.descriptor().logical_range != (0..f.abi_signature.params.len())
        || r.descriptor().logical_range != (0..f.abi_signature.returns.len())
    {
        return Err(bad("complete unknown-tag identity group differs"));
    }
    let entry = f.entry_block.ok_or_else(|| bad("entry absent"))?;
    let block = &f.blocks[entry];
    if f.blocks.len() != 1
        || block.origin != crate::lir::function::BlockOrigin::Semantic
        || !f.instructions.is_empty()
        || !block.instructions.is_empty()
        || f.values.len() != block.params.len()
        || !matches!(block.terminator.as_ref().map(|t|&t.operation),Some(Terminator::Return{values})if values.as_slice()==block.params.as_slice())
    {
        return Err(bad(
            "identity must return every actual unknown-tag entry lane once",
        ));
    }
    Ok(entry)
}

pub(crate) fn check_decided_identity_body(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<DecidedEntryFrame<'_>> {
    let block = identity_structure(module, id, protocol)?;
    let entry = decided_entry_frame(module, id, protocol)?;
    check_decided_identity_return(module, id, protocol, block, &entry)?;
    Ok(entry)
}
// SOURCE contract/provenance query ONLY: no entry-frame discharge or body permission.
pub(crate) fn check_decided_return_reading(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
    block: BlockId,
) -> Result<()> {
    let groups = return_groups(module, id, protocol, block)?;
    validate_decided_return_contract(module, &module.functions[id], block, id, protocol, &groups)
}

fn validate_decided_return_contract(
    module: &LirModule,
    function: &LirFunction,
    block: BlockId,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
    groups: &[CheckedDecidedGroup<'_>],
) -> Result<()> {
    let entry = function.entry_block.ok_or_else(|| bad("entry absent"))?;
    let entry_values = &function.blocks[entry].params;
    let Some(Terminator::Return { values }) = function.blocks[block]
        .terminator
        .as_ref()
        .map(|t| &t.operation)
    else {
        return Err(bad("Return absent"));
    };
    if !std::ptr::eq(&module.functions[id], function) {
        return Err(bad("original function identity differs"));
    }
    let _checked = profile(module, id, protocol)?;
    if values.len() != function.abi_signature.returns.len() {
        return Err(LirOwnershipContractError::ReturnOwnershipArityInvariant {
            block,
            values: values.len(),
            contracts: function.abi_signature.returns.len(),
        }
        .into());
    }
    let mut produced_results: Vec<_> = groups
        .iter()
        .map(|g| (g.descriptor.tag_position, g.tuple[0], g.owner))
        .collect();
    for (index, (&value, result)) in values
        .iter()
        .zip(function.abi_signature.returns.iter())
        .enumerate()
    {
        let data = &function.values[value];
        if matches!(
            data.environment_origin,
            Some(EnvironmentOrigin::Stack { .. })
        ) {
            return Err(LirOwnershipContractError::StackValueEscapesReturn { block, value }.into());
        }
        if groups
            .iter()
            .any(|g| g.descriptor.logical_range.contains(&index))
        {
            continue;
        }
        match result.ownership {
            ResultOwnership::Trivial => {
                if data.ownership == ValueOwnership::Static {
                    require_static_value(module, function, value)?;
                } else if (data.ownership != ValueOwnership::Trivial
                    || data.ownership_atom.is_some())
                    && !all_trivial_group_lane(
                        module,
                        function,
                        SumGroupAbi::Function(function),
                        crate::lir::types::SumGroupBoundary::Result,
                        values,
                        index,
                    )
                {
                    return Err(LirOwnershipContractError::ReturnOwnershipMismatch {
                        block,
                        index,
                        value,
                        expected: result.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
            }
            ResultOwnership::Produced => {
                if !matches!(data.ownership, ValueOwnership::Owned { .. })
                    || owned_atom_source(function, value).is_err()
                {
                    return Err(LirOwnershipContractError::ReturnAtomMismatch {
                        block,
                        index,
                        value,
                        atom: data.ownership_atom.expand(),
                    }
                    .into());
                }
                if data.lir_type == crate::lir::types::LirType::EnvironmentRef
                    && !module.representations.entries[data.representation]
                        .kind
                        .is_p0_i64_sequence()
                    && data.environment_origin != Some(EnvironmentOrigin::RcHeap)
                {
                    return Err(LirOwnershipContractError::ReturnOwnershipMismatch {
                        block,
                        index,
                        value,
                        expected: result.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
                let atom = data.ownership_atom.expand().ok_or(
                    LirOwnershipContractError::ReturnAtomMismatch {
                        block,
                        index,
                        value,
                        atom: None,
                    },
                )?;
                require_authoritative_produced_bundle(function, value, atom)?;
                produced_results.push((index, value, atom));
            }
            ResultOwnership::BorrowedFrom(source) => {
                let expected =
                    resolve_return_borrow_authority(module, function, entry_values, source, index)?;
                match expected {
                    ResolvedBorrowAuthority::ImmortalStatic => {
                        if data.ownership != ValueOwnership::Static
                            || require_static_value(module, function, value).is_err()
                        {
                            return Err(
                                LirOwnershipContractError::BorrowedReturnStaticAuthorityMismatch {
                                    block,
                                    index,
                                    value,
                                }
                                .into(),
                            );
                        }
                    }
                    ResolvedBorrowAuthority::Borrowed {
                        root,
                        region: source_region,
                    } => {
                        if !matches!(data.ownership, ValueOwnership::Borrowed { .. }) {
                            return Err(LirOwnershipContractError::ReturnOwnershipMismatch {
                                block,
                                index,
                                value,
                                expected: result.ownership,
                                actual: data.ownership,
                            }
                            .into());
                        }
                        let returned_region = value_borrow_region(function, value)?.ok_or(
                            LirOwnershipContractError::BorrowedReturnRegionMissing {
                                region: source_region,
                            },
                        )?;
                        if !region_is_same_or_descendant(
                            function,
                            value,
                            returned_region,
                            source_region,
                            root,
                        )? {
                            return Err(LirOwnershipContractError::BorrowedReturnRegionMismatch {
                                block,
                                index,
                                source_region,
                                returned_region,
                            }
                            .into());
                        }
                        let actual = ultimate_value_root(module, function, value)?;
                        if actual != root {
                            return Err(LirOwnershipContractError::BorrowedReturnLineageMismatch {
                                block,
                                index,
                                expected: root,
                                actual,
                            }
                            .into());
                        }
                    }
                }
            }
        }
    }
    validate_produced_return_uniqueness(function, block, &produced_results)?;
    Ok(())
}

pub(crate) fn check_decided_identity_return(
    module: &LirModule,
    id: LirFunctionId,
    protocol: CallableEntrySignatureId,
    block: BlockId,
    entry: &DecidedEntryFrame<'_>,
) -> Result<Vec<crate::lir::provenance::CleanupAction>> {
    if !std::ptr::eq(module, entry.module) || id != entry.function || protocol != entry.protocol {
        return Err(bad(
            "entry frame belongs to another actual function/Protocol",
        ));
    }
    Ok(
        discharge_identity_return_frame(module, id, protocol, block, &entry.frame)?
            .cleanup_actions(),
    )
}
// SOURCE tag guard query only: no use/read/owner/loan or invocation receipt.
pub(crate) fn check_decided_call_payload_tag(
    group: &CheckedDecidedGroup<'_>,
    instruction: InstId,
) -> Result<()> {
    let f = &group.module.functions[group.function];
    let ValueDefinition::InstructionResult {
        instruction: producer,
        ..
    } = f.values[group.tuple[0]].definition
    else {
        return Err(bad("call-result tag producer required"));
    };
    let analysis = super::call_result_guard::analyze_call_result_tag_guards(group.module, f)?;
    let matches: Vec<_> = (0..analysis.group_count())
        .filter(|&i| {
            analysis.group(i).is_some_and(|g| {
                g.instruction == producer
                    && g.tag == group.tuple[0]
                    && g.semantic_root == group.descriptor.semantic_root
                    && g.semantic_sum == group.descriptor.semantic_sum
            }) && analysis.members(i) == Some(group.tuple)
        })
        .collect();
    if matches.len() != 1 {
        return Err(bad(
            "exact actual call-result guard root absent or ambiguous",
        ));
    }
    let data = f
        .instructions
        .get(instruction)
        .ok_or_else(|| bad("payload use instruction absent"))?;
    let mut uses = Vec::new();
    super::operand_uses::visit_instruction(&data.operation, |v, _| uses.push(v));
    for value in uses {
        if let Some(lane) = group.tuple.iter().position(|v| *v == value) {
            if lane == 0 {
                continue;
            }
            let variant = if group.descriptor.layout.variant_regions[0]
                .component_range
                .contains(&lane)
            {
                crate::lir::inst::SumVariant::Left
            } else if group.descriptor.layout.variant_regions[1]
                .component_range
                .contains(&lane)
            {
                crate::lir::inst::SumVariant::Right
            } else {
                return Err(bad("payload lane is outside both variants"));
            };
            if analysis.state_before(matches[0], instruction)
                != Some(super::call_result_guard::CallResultTagState::Refined(
                    variant,
                ))
            {
                return Err(bad("payload use lacks its actual call-result tag guard"));
            }
        }
    }
    Ok(())
}

mod after_shapes;
pub(crate) use after_shapes::{DecidedFunctionReadings, validate_decided_identity_after_shapes};

pub(crate) use after_shapes::ordinary_after_shapes_probe;

#[cfg(test)]
mod call_arguments;
#[cfg(test)]
pub(crate) use call_arguments::{
    DecidedCallArguments, check_decided_call_arguments, check_decided_entry_first_call_consumption,
};

#[cfg(test)]
pub(crate) use call_arguments::check_decided_source_argument_bundle;

mod case_transport;
pub(crate) use case_transport::CheckedCaseTransport;
