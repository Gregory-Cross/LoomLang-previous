// SOURCE MS12 C-A contract reading ONLY. No conditional join/frame merge or runtime invocation.
use super::*;
pub(crate) struct DecidedCallArguments<'a> {
    module: &'a LirModule,
    caller: LirFunctionId,
    instruction: InstId,
    callee: LirFunctionId,
    checked: CheckedCustodyAbi<'a>,
    groups: Vec<CheckedDecidedGroup<'a>>,
    consumed: Vec<(usize, OwnershipAtomId)>,
}
impl std::fmt::Debug for DecidedCallArguments<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DecidedCallArguments")
            .field("caller", &self.caller)
            .field("instruction", &self.instruction)
            .field("groups", &self.groups.len())
            .finish_non_exhaustive()
    }
}
impl DecidedCallArguments<'_> {
    pub(crate) fn group_count(&self) -> usize {
        self.groups.len()
    }
    pub(crate) fn consumed(&self) -> &[(usize, OwnershipAtomId)] {
        &self.consumed
    }
    pub(crate) fn group_owners(&self) -> Vec<OwnershipAtomId> {
        self.groups.iter().map(|g| g.owner).collect()
    }
    pub(crate) fn source_bound(&self) -> bool {
        let CheckedRoots::Protocol(p) = self.checked.roots() else {
            return false;
        };
        self.module.functions[self.callee]
            .source_def_id()
            .and_then(|d| {
                self.module
                    .callable_signatures
                    .by_definition
                    .get(d)
                    .copied()
                    .flatten()
            })
            == Some(p)
            && matches!(self.module.functions[self.caller].instructions[self.instruction].operation,
                Instruction::CallStatic {function,..} if function==self.callee)
    }
    pub(crate) fn runtime_custody_issued(&self) -> bool {
        false
    }
}
fn call_bad(message: &str) -> anyhow::Error {
    anyhow!("DecidedWholeSumCall: {message}")
}
fn caller_protocol(module: &LirModule, id: LirFunctionId) -> Result<CallableEntrySignatureId> {
    let d = module.functions[id]
        .source_def_id()
        .ok_or_else(|| call_bad("entry producer must be an actual Source function"))?;
    module
        .callable_signatures
        .by_definition
        .get(d)
        .copied()
        .flatten()
        .ok_or_else(|| call_bad("entry Protocol absent"))
}
fn actual_argument_origin(
    module: &LirModule,
    caller: LirFunctionId,
    descriptor: &SumGroupDescriptor,
    tuple: &[ValueId],
) -> Result<Origin> {
    let f = &module.functions[caller];
    let tag = *tuple
        .first()
        .ok_or_else(|| call_bad("argument tuple absent"))?;
    let data = f
        .values
        .get(tag)
        .ok_or_else(|| call_bad("argument tag absent"))?;
    match data.ownership {
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(t),
        } => {
            let protocol = caller_protocol(module, caller)?;
            let checked = profile(module, caller, protocol)?;
            let index = (0..checked.group_count())
                .find(|&i| {
                    checked.group(i).is_some_and(|g| {
                        g.boundary() == SumGroupBoundary::Parameter
                            && g.descriptor().tag_position == usize::from(t)
                    })
                })
                .ok_or_else(|| call_bad("actual entry group absent"))?;
            let source = check_decided_entry_group(module, caller, protocol, index)?;
            if !same_group(source.descriptor, descriptor) || source.tuple != tuple {
                return Err(call_bad("argument is not the complete actual entry group"));
            }
            Ok(Origin::Entry(t))
        }
        ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult,
        } => {
            let ValueDefinition::InstructionResult { instruction, .. } = data.definition else {
                return Err(call_bad("call-result tag producer absent"));
            };
            let Instruction::CallStatic {
                function: callee, ..
            } = f.instructions[instruction].operation
            else {
                return Err(call_bad("argument call-result producer differs"));
            };
            let p = caller_protocol(module, callee)?;
            let cc = profile(module, callee, p)?;
            let i = (0..cc.group_count())
                .find(|&i| {
                    cc.group(i).is_some_and(|g| {
                        g.boundary() == SumGroupBoundary::Result
                            && same_group(g.descriptor(), descriptor)
                    })
                })
                .ok_or_else(|| call_bad("actual result group absent"))?;
            let source =
                check_decided_call_result_group(module, caller, instruction, callee, p, i)?;
            if source.tuple != tuple {
                return Err(call_bad("argument is not the complete actual call result"));
            }
            Ok(Origin::Call(instruction))
        }
        ValueOwnership::Owned {
            origin: OwnedOrigin::SumConstruction { layout, variant },
        } => {
            let ValueDefinition::InstructionResult {
                instruction,
                index: 0,
            } = data.definition
            else {
                return Err(call_bad("construction tag producer absent"));
            };
            let ins = &f.instructions[instruction];
            let Instruction::ConstructSum {
                layout: l,
                variant: v,
                payload,
            } = &ins.operation
            else {
                return Err(call_bad("construction producer absent"));
            };
            if *l!=layout||*v!=variant||ins.results.as_slice()!=tuple
                ||module.materialized_sum_layouts.get(layout)!=Some(&descriptor.layout)
                ||tuple.iter().enumerate().any(|(i,v)|!matches!(f.values[*v].definition,
                    ValueDefinition::InstructionResult {instruction:p,index:j}if p==instruction&&usize::from(j)==i)) {
                return Err(call_bad("argument is not its actual defining construction tuple"));
            }
            check_construction_semantic_payload(
                module, f, descriptor, layout, variant, payload, call_bad,
            )?;
            Ok(Origin::Construction(layout, variant, instruction))
        }
        _ => Err(call_bad(
            "argument tag must carry an entry, construction or call-result owner; phi/per-lane forms unavailable",
        )),
    }
}
pub(crate) fn check_decided_call_arguments(
    module: &LirModule,
    caller: LirFunctionId,
    instruction: InstId,
    callee: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<DecidedCallArguments<'_>> {
    let checked = profile(module, callee, protocol)?;
    let f = module
        .functions
        .get(caller)
        .ok_or_else(|| call_bad("caller absent"))?;
    let call = f
        .instructions
        .get(instruction)
        .ok_or_else(|| call_bad("call absent"))?;
    let Instruction::CallStatic { function, args } = &call.operation else {
        return Err(call_bad("actual direct call required"));
    };
    let abi = &module.functions[callee].abi_signature;
    if *function != callee
        || args.len() != abi.params.len()
        || call.results.len() != abi.returns.len()
    {
        return Err(LirOwnershipContractError::CallOwnershipArityInvariant { instruction }.into());
    }
    for (&v, p) in args.iter().zip(&abi.params) {
        let data = f.values.get(v).ok_or_else(|| call_bad("argument absent"))?;
        if data.lir_type != p.ty || data.representation != p.representation {
            return Err(call_bad("argument ABI type/representation differs"));
        }
    }
    let mut groups = Vec::new();
    let mut covered = vec![None; args.len()];
    for i in 0..checked.group_count() {
        let group = checked
            .group(i)
            .ok_or_else(|| call_bad("profile group absent"))?;
        if group.boundary() != SumGroupBoundary::Parameter {
            continue;
        }
        if group.ownership() != CheckedCustodyOwnership::Consumed {
            return Err(call_bad("only Consumed profiled argument groups supported"));
        }
        let descriptor = group.descriptor();
        let range = descriptor.logical_range.clone();
        let tuple = args
            .get(range.clone())
            .ok_or_else(|| call_bad("group range exceeds call"))?;
        let origin = actual_argument_origin(module, caller, descriptor, tuple)?;
        let source = shape(module, caller, checked, descriptor, tuple, origin)?;
        let index = groups.len();
        for lane in range {
            if covered[lane].replace(index).is_some() {
                return Err(call_bad("argument groups overlap"));
            }
        }
        groups.push(source);
    }
    if groups.is_empty() {
        return Err(call_bad("Consumed argument group required"));
    }
    let mut group_roots = HashMap::new();
    for g in &groups {
        if let Some(first_index) = group_roots.insert(
            OwnershipAuthorityRoot::Owned(g.owner),
            g.descriptor.tag_position,
        ) {
            return Err(LirOwnershipContractError::ConsumedCallArgumentAliased {
                instruction,
                first_index,
                second_index: g.descriptor.tag_position,
                root: OwnershipAuthorityRoot::Owned(g.owner),
            }
            .into());
        }
    }
    let mut roots = HashMap::new();
    let mut borrowed = Vec::new();
    let mut consumed = Vec::new();
    for (index, (&value, parameter)) in args.iter().zip(&abi.params).enumerate() {
        if let Some(g) = covered[index] {
            let group = &groups[g];
            if index != group.descriptor.tag_position {
                continue;
            }
            let root = OwnershipAuthorityRoot::Owned(group.owner);
            if let Some(first_index) = roots.insert(root, index) {
                return Err(LirOwnershipContractError::ConsumedCallArgumentAliased {
                    instruction,
                    first_index,
                    second_index: index,
                    root,
                }
                .into());
            }
            consumed.push((index, group.owner));
            continue;
        }
        let data = &f.values[value];
        if matches!(
            data.ownership,
            ValueOwnership::Owned { .. } | ValueOwnership::Borrowed { .. }
        ) {
            let root = if let Some(g) = groups
                .iter()
                .find(|g| data.ownership_atom.expand() == Some(g.owner))
            {
                OwnershipAuthorityRoot::Owned(g.owner)
            } else {
                ultimate_value_root(module, f, value)?
            };
            if let Some(first_index) = group_roots.get(&root).copied() {
                return Err(LirOwnershipContractError::ConsumedCallArgumentAliased {
                    instruction,
                    first_index,
                    second_index: index,
                    root,
                }
                .into());
            }
        }
        match parameter.ownership {
            ParameterOwnership::Trivial => {
                if data.ownership == ValueOwnership::Static {
                    require_static_value(module, f, value)?;
                } else if data.ownership != ValueOwnership::Trivial || data.ownership_atom.is_some()
                {
                    return Err(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                        instruction,
                        index,
                        value,
                        expected: parameter.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
            }
            ParameterOwnership::Borrowed => match data.ownership {
                ValueOwnership::Borrowed { .. } => {
                    borrowed.push((index, ultimate_value_root(module, f, value)?))
                }
                ValueOwnership::Static => {
                    require_static_value(module, f, value)?;
                    borrowed.push((index, OwnershipAuthorityRoot::ImmortalStatic));
                }
                _ => {
                    return Err(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                        instruction,
                        index,
                        value,
                        expected: parameter.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
            },
            ParameterOwnership::Consumed => {
                if !matches!(data.ownership, ValueOwnership::Owned { .. }) {
                    return Err(LirOwnershipContractError::CallArgumentOwnershipMismatch {
                        instruction,
                        index,
                        value,
                        expected: parameter.ownership,
                        actual: data.ownership,
                    }
                    .into());
                }
                let root = ultimate_value_root(module, f, value)?;
                if let Some(first_index) = roots.insert(root, index) {
                    return Err(LirOwnershipContractError::ConsumedCallArgumentAliased {
                        instruction,
                        first_index,
                        second_index: index,
                        root,
                    }
                    .into());
                }
                let owner = owned_local_value_atom(module, f, value)?
                    .ok_or_else(|| call_bad("non-group consumed owner absent"))?;
                consumed.push((index, owner));
            }
        }
    }
    for (borrowed_index, root) in borrowed {
        if root != OwnershipAuthorityRoot::ImmortalStatic
            && let Some(consumed_index) = roots.get(&root).copied()
        {
            return Err(
                LirOwnershipContractError::ConsumedAndBorrowedAliasInSameCall {
                    instruction,
                    consumed_index,
                    borrowed_index,
                    root,
                }
                .into(),
            );
        }
    }
    Ok(DecidedCallArguments {
        module,
        caller,
        instruction,
        callee,
        checked,
        groups,
        consumed,
    })
}
// SOURCE sound frame proof for the bounded ENTRY-FIRST call only. No prior
// instruction/conditional history is guessed; result publication is distinct.
pub(crate) fn check_decided_entry_first_call_consumption(
    module: &LirModule,
    caller: LirFunctionId,
    instruction: InstId,
    callee: LirFunctionId,
    protocol: CallableEntrySignatureId,
) -> Result<Vec<crate::lir::provenance::CleanupAction>> {
    let reading = check_decided_call_arguments(module, caller, instruction, callee, protocol)?;
    let f = &module.functions[caller];
    let entry = f.entry_block.ok_or_else(|| call_bad("entry absent"))?;
    if f.blocks[entry].instructions.first() != Some(&instruction)
        || f.blocks
            .iter()
            .any(|(id, b)| id != entry && b.instructions.contains(&instruction))
    {
        return Err(call_bad(
            "entry-frame consumption requires the actual first entry instruction",
        ));
    }
    let own_protocol = caller_protocol(module, caller)?;
    let entry = decided_entry_frame(module, caller, own_protocol)?;
    let mut after = entry.frame.clone();
    for &(_, owner) in &reading.consumed {
        after.consume(instruction, owner)?;
    }
    after.validate_invariant()?;
    Ok(after.cleanup_actions())
}

// SOURCE source-bundle query for a separately verified conditional SSA edge.
// It does NOT assert that the current call arguments are this tuple.
pub(crate) fn check_decided_source_argument_bundle(
    module: &LirModule,
    caller: LirFunctionId,
    callee: LirFunctionId,
    protocol: CallableEntrySignatureId,
    index: usize,
    bundle: crate::lir::ids::ValueBundleId,
) -> Result<CheckedDecidedGroup<'_>> {
    let checked = profile(module, callee, protocol)?;
    let group = checked
        .group(index)
        .ok_or_else(|| call_bad("parameter group absent"))?;
    if group.boundary() != SumGroupBoundary::Parameter
        || group.ownership() != CheckedCustodyOwnership::Consumed
    {
        return Err(call_bad("Consumed parameter source group required"));
    }
    let descriptor = group.descriptor();
    let f = module
        .functions
        .get(caller)
        .ok_or_else(|| call_bad("source caller absent"))?;
    let record = f
        .ownership_provenance
        .bundles
        .get(bundle)
        .ok_or_else(|| call_bad("source bundle absent"))?;
    let tuple = record.values.as_slice();
    let origin = actual_argument_origin(module, caller, descriptor, tuple)?;
    let source = shape(module, caller, checked, descriptor, tuple, origin)?;
    if source.bundle() != bundle {
        return Err(call_bad("source bundle identity differs"));
    }
    Ok(source)
}
