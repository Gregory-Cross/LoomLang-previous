// SOURCE adopted 0132 ruling: authentic same-atom H Case transport and alias guards.
use super::*;
use crate::lir::provenance::CfgEdgeId;
struct CaseTarget {
    block: BlockId,
    variant: Option<crate::lir::inst::SumVariant>,
    tuple: Vec<ValueId>,
    bundle: ValueBundleId,
    pairs: Vec<(ValueId, ValueId)>,
}
pub(super) struct RawCaseAliases<'a> {
    module: &'a LirModule,
    caller: LirFunctionId,
    call: InstId,
    join: BlockId,
    targets: Vec<CaseTarget>,
}
impl RawCaseAliases<'_> {
    pub(super) fn permits(
        &self,
        module: &LirModule,
        id: LirFunctionId,
        original: ValueId,
        alias: ValueId,
    ) -> bool {
        std::ptr::eq(module, self.module)
            && id == self.caller
            && self
                .targets
                .iter()
                .any(|t| t.pairs.contains(&(original, alias)))
    }
}
pub(crate) struct CheckedCaseTransport<'a> {
    raw: RawCaseAliases<'a>,
    group: CheckedDecidedGroup<'a>,
}
impl CheckedCaseTransport<'_> {
    pub(crate) fn check(
        module: &LirModule,
        caller: LirFunctionId,
        call: InstId,
        helper: LirFunctionId,
        protocol: CallableEntrySignatureId,
    ) -> Result<CheckedCaseTransport<'_>> {
        check_decided_identity_body(module, helper, protocol)?;
        let checked = profile(module, helper, protocol)?;
        if checked.group_count() != 2 {
            return Err(bad("Case transport exact identity profile required"));
        }
        let descriptor = checked
            .group(1)
            .ok_or_else(|| bad("Case result absent"))?
            .descriptor();
        let f = &module.functions[caller];
        if module.private_p0_s1.is_some() || f.blocks.len() != 7 {
            return Err(bad("exact private seven-block caller required"));
        }
        let data = &f.instructions[call];
        if !matches!(data.operation,Instruction::CallStatic{function,..}if function==helper)
            || descriptor.semantic_root != descriptor.semantic_sum
            || !descriptor.path.is_empty()
            || descriptor.logical_range != (0..data.results.len())
        {
            return Err(bad("Case transport exact actual result required"));
        }
        let original = data.results.to_vec();
        let locations = f
            .blocks
            .iter()
            .filter_map(|(b, v)| v.instructions.contains(&call).then_some(b))
            .collect::<Vec<_>>();
        let [join] = locations.as_slice() else {
            return Err(bad("unique actual Case call block required"));
        };
        let join = *join;
        let Terminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } = &f.blocks[join]
            .terminator
            .as_ref()
            .ok_or_else(|| bad("Case Switch absent"))?
            .operation
        else {
            return Err(bad("Case result Switch required"));
        };
        if *discriminant != original[0]
            || arms.len() != 2
            || arms[0].value != u64::from(descriptor.layout.tag.left)
            || arms[1].value != u64::from(descriptor.layout.tag.right)
        {
            return Err(bad("Case actual result tag/refinement differs"));
        }
        let h = f.values[original[0]]
            .ownership_atom
            .expand()
            .ok_or_else(|| bad("Case whole result atom absent"))?;
        let semantic = semantic_ownership_edges(f)?;
        let mut targets = Vec::new();
        let mut seen = HashSet::new();
        for (ordinal, target, args, variant) in [
            (
                0,
                arms[0].target,
                arms[0].args.as_slice(),
                Some(crate::lir::inst::SumVariant::Left),
            ),
            (
                1,
                arms[1].target,
                arms[1].args.as_slice(),
                Some(crate::lir::inst::SumVariant::Right),
            ),
            (2, *default_target, default_args.as_slice(), None),
        ] {
            if !seen.insert(target)
                || target == join
                || f.blocks[target].origin != BlockOrigin::Semantic
                || semantic.iter().filter(|e| e.destination == target).count() != 1
            {
                return Err(bad("Case target edge identity differs"));
            }
            if variant.is_some()
                && !matches!(
                    f.blocks[target].terminator.as_ref().map(|t| &t.operation),
                    Some(Terminator::Return { .. })
                )
            {
                return Err(bad("Case target Return required"));
            }
            let edge = CfgEdgeId {
                source: join,
                successor_ordinal: ordinal,
            };
            if !semantic
                .iter()
                .any(|e| e.id == edge && e.destination == target)
            {
                return Err(bad("Case actual edge absent"));
            }
            let params = &f.blocks[target].params;
            if args.len() != params.len() {
                return Err(bad("Case actual edge arity differs"));
            }
            let mut sources = vec![original[0]];
            if let Some(v) = variant {
                sources.extend(
                    original[descriptor.layout.variant_regions[v.ordinal()]
                        .component_range
                        .clone()]
                    .iter()
                    .copied(),
                );
            }
            if args.len() < sources.len() || args[..sources.len()] != sources {
                return Err(bad("Case selected source lanes differ"));
            }
            let mut pairs = Vec::new();
            for (index, (&source, &parameter)) in args.iter().zip(params).enumerate() {
                let a = &f.values[source];
                let b = &f.values[parameter];
                if b.definition
                    != (ValueDefinition::BlockParameter {
                        block: target,
                        index: u16::try_from(index)?,
                    })
                    || a.representation != b.representation
                    || a.lir_type != b.lir_type
                    || a.ownership != b.ownership
                    || a.ownership_atom != b.ownership_atom
                    || a.environment_origin != b.environment_origin
                {
                    return Err(bad("Case parameter provenance differs"));
                }
                pairs.push((source, parameter));
            }
            let mut tuple = original.clone();
            tuple[0] = params[0];
            if let Some(v) = variant {
                for (i, lane) in descriptor.layout.variant_regions[v.ordinal()]
                    .component_range
                    .clone()
                    .enumerate()
                {
                    tuple[lane] = params[i + 1];
                }
            }
            let bundles = f
                .ownership_provenance
                .bundles
                .iter()
                .filter(|(_, b)| b.values.as_slice() == tuple.as_slice())
                .collect::<Vec<_>>();
            let [(bundle, record)] = bundles.as_slice() else {
                return Err(bad("unique complete actual target Case bundle required"));
            };
            if record.representation != descriptor.layout.representation
                || record.ownership_atom.expand() != Some(h)
                || record.field_atoms.len() != tuple.len()
                || record.field_atoms[0].expand() != Some(h)
                || tuple
                    .iter()
                    .enumerate()
                    .any(|(i, v)| record.field_atoms[i] != f.values[*v].ownership_atom)
            {
                return Err(bad("Case whole group backing differs"));
            }
            if variant.is_none()
                && !matches!(f.blocks[target].terminator.as_ref().map(|t|&t.operation),Some(Terminator::AbortInvalidSumTag{layout,observed_tag})if *observed_tag==params[0]&&module.materialized_sum_layouts.get(*layout)==Some(&descriptor.layout))
            {
                return Err(bad("Case default actual tag/layout differs"));
            }
            targets.push(CaseTarget {
                block: target,
                variant,
                tuple,
                bundle: *bundle,
                pairs,
            });
        }
        let raw = RawCaseAliases {
            module,
            caller,
            call,
            join,
            targets,
        };
        // SOURCE complete original MS9 kernel, with only the proven SSA aliases.
        let group = check_decided_call_result_group_under(
            module,
            caller,
            call,
            helper,
            protocol,
            1,
            Some(&raw),
        )?;
        Ok(CheckedCaseTransport { raw, group })
    }
    pub(crate) fn original_group(&self) -> &CheckedDecidedGroup<'_> {
        &self.group
    }
    pub(crate) fn join(&self) -> BlockId {
        self.raw.join
    }
    pub(crate) fn call(&self) -> InstId {
        self.raw.call
    }
    pub(crate) fn module(&self) -> &LirModule {
        self.raw.module
    }
    pub(crate) fn caller(&self) -> LirFunctionId {
        self.raw.caller
    }
    pub(crate) fn checked_group(
        &self,
        helper: LirFunctionId,
        protocol: CallableEntrySignatureId,
    ) -> Result<CheckedDecidedGroup<'_>> {
        check_decided_call_result_group_under(
            self.raw.module,
            self.raw.caller,
            self.raw.call,
            helper,
            protocol,
            1,
            Some(&self.raw),
        )
    }
    pub(crate) fn carrier(
        &self,
        module: &LirModule,
        f: &LirFunction,
        value: ValueId,
    ) -> Result<Option<OwnershipAtomId>> {
        if !std::ptr::eq(module, self.raw.module)
            || !std::ptr::eq(f, &module.functions[self.raw.caller])
        {
            return Err(bad("Case carrier belongs to another source"));
        }
        let original = self.group.tuple[0];
        if value == original || self.raw.targets.iter().any(|t| t.tuple[0] == value) {
            let d = &f.values[value];
            if d.representation != self.group.descriptor.layout.tag.representation
                || d.ownership_atom.expand() != Some(self.group.owner)
                || d.ownership
                    != (ValueOwnership::Owned {
                        origin: OwnedOrigin::CallResult,
                    })
            {
                return Err(bad("Case carrier changed"));
            }
            return Ok(Some(self.group.owner));
        }
        Ok(None)
    }
    pub(crate) fn default_tag(&self) -> ValueId {
        self.raw.targets[2].tuple[0]
    }
    pub(crate) fn target_count(&self) -> usize {
        self.raw.targets.len()
    }
    pub(crate) fn guard(&self, instruction: InstId) -> Result<()> {
        let f = &self.raw.module.functions[self.raw.caller];
        let analysis =
            super::super::call_result_guard::analyze_call_result_tag_guards(self.raw.module, f)?;
        let matches = (0..analysis.group_count())
            .filter(|&i| {
                analysis.group(i).is_some_and(|g| {
                    g.instruction == self.raw.call
                        && g.tag == self.group.tuple[0]
                        && g.semantic_sum == self.group.descriptor.semantic_sum
                        && g.semantic_root == self.group.descriptor.semantic_root
                }) && analysis.members(i) == Some(self.group.tuple)
            })
            .collect::<Vec<_>>();
        let [index] = matches.as_slice() else {
            return Err(bad("Case actual guard root absent or ambiguous"));
        };
        let mut uses = Vec::new();
        super::super::operand_uses::visit_instruction(
            &f.instructions[instruction].operation,
            |v, _| uses.push(v),
        );
        for value in uses {
            let origin = self
                .group
                .tuple
                .iter()
                .position(|v| *v == value)
                .or_else(|| {
                    self.raw.targets.iter().find_map(|t| {
                        t.pairs
                            .iter()
                            .find(|(_, p)| *p == value)
                            .and_then(|(s, _)| self.group.tuple.iter().position(|v| v == s))
                    })
                });
            if let Some(lane) = origin {
                if lane == 0 {
                    continue;
                }
                let variant = if self.group.descriptor.layout.variant_regions[0]
                    .component_range
                    .contains(&lane)
                {
                    crate::lir::inst::SumVariant::Left
                } else {
                    crate::lir::inst::SumVariant::Right
                };
                if analysis.state_before(*index, instruction)
                    != Some(super::super::call_result_guard::CallResultTagState::Refined(variant))
                {
                    return Err(bad(
                        "Case parameter payload lacks actual original result-tag guard",
                    ));
                }
                if let Some(target) = self
                    .raw
                    .targets
                    .iter()
                    .find(|t| t.pairs.iter().any(|(_, p)| *p == value))
                {
                    if target.variant != Some(variant)
                        || !f.blocks[target.block].instructions.contains(&instruction)
                    {
                        return Err(bad("Case payload alias wrong edge/arm/use"));
                    }
                    if let Instruction::ConsumeSumVariant { consume, .. } =
                        f.instructions[instruction].operation
                    {
                        if f.ownership_provenance.sum_consumes[consume].source_bundle
                            != target.bundle
                        {
                            return Err(bad("Case consume actual target bundle differs"));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    // SOURCE same actual-result guard, now visiting actual terminator operands.
    pub(crate) fn guard_terminator(&self, block: BlockId) -> Result<()> {
        let f = &self.raw.module.functions[self.raw.caller];
        // SOURCE result-Switch edge arguments are the proven carrier transport.
        // These payload reads occur at the three actual target terminators.
        let Some(target) = self.raw.targets.iter().find(|t| t.block == block) else {
            return Ok(());
        };
        let mut uses = Vec::new();
        super::super::operand_uses::visit_terminator(
            &f.blocks[block]
                .terminator
                .as_ref()
                .ok_or_else(|| bad("Case terminator absent"))?
                .operation,
            |value, _| uses.push(value),
        );
        let mut payloads = Vec::new();
        for value in uses {
            let origin = self
                .group
                .tuple
                .iter()
                .position(|v| *v == value)
                .or_else(|| {
                    self.raw.targets.iter().find_map(|t| {
                        t.pairs
                            .iter()
                            .find(|(_, p)| *p == value)
                            .and_then(|(s, _)| self.group.tuple.iter().position(|v| v == s))
                    })
                });
            if let Some(lane) = origin {
                if lane != 0 {
                    payloads.push((value, lane));
                }
            }
        }
        if payloads.is_empty() {
            return Ok(());
        }
        // INFERENCE under this checked witness: H is born in the distinct join,
        // and the normal analysis changes the target's refinement at CFG edges.
        // Its last instruction therefore does not change H's refinement; the
        // state before that real instruction is also the terminator state.
        // An empty payload-using target fails closed below.
        let instruction = *f.blocks[block]
            .instructions
            .last()
            .ok_or_else(|| bad("Case payload terminator has no actual guard position"))?;
        let analysis =
            super::super::call_result_guard::analyze_call_result_tag_guards(self.raw.module, f)?;
        let matches = (0..analysis.group_count())
            .filter(|&i| {
                analysis.group(i).is_some_and(|g| {
                    g.instruction == self.raw.call
                        && g.tag == self.group.tuple[0]
                        && g.semantic_sum == self.group.descriptor.semantic_sum
                        && g.semantic_root == self.group.descriptor.semantic_root
                }) && analysis.members(i) == Some(self.group.tuple)
            })
            .collect::<Vec<_>>();
        let [index] = matches.as_slice() else {
            return Err(bad("Case terminator actual guard root absent or ambiguous"));
        };
        for (value, lane) in payloads {
            let variant = if self.group.descriptor.layout.variant_regions[0]
                .component_range
                .contains(&lane)
            {
                crate::lir::inst::SumVariant::Left
            } else {
                crate::lir::inst::SumVariant::Right
            };
            if target.variant != Some(variant)
                || analysis.state_before(*index, instruction)
                    != Some(super::super::call_result_guard::CallResultTagState::Refined(variant))
            {
                return Err(bad(
                    "Case payload lacks actual original result-tag guard at terminator",
                ));
            }
            if self.raw.targets.iter().any(|t| {
                t.pairs.iter().any(|(_, p)| *p == value)
                    && (t.block != block || t.variant != Some(variant))
            }) {
                return Err(bad("Case payload alias wrong edge/arm/use at terminator"));
            }
        }
        Ok(())
    }
}
