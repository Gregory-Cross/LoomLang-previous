// Compile-time provenance only: never changes a layout or a runtime offset.
use super::*;
use crate::compiler::closure_plan::EnvironmentSchemaField;
use crate::pcg::ids::DefId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Frame {
    Pending,
    Helper(DefId),
    Unknown,
}
impl Frame {
    fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Pending, x) | (x, Self::Pending) => x,
            (Self::Helper(a), Self::Helper(b)) if a == b => Self::Helper(a),
            _ => Self::Unknown,
        }
    }
}

// Every possible construction site must give the same physical field and owner.
// Schema identity omits ownership, so looking only at a helper's schema is unsafe.
fn field_ownership<'a>(
    module: &'a LirModule,
    helper: DefId,
    field: &EnvironmentSchemaField,
) -> Option<&'a FieldOwnership> {
    let mut ownership = None;
    let mut found = false;
    for plan in module
        .closure_planning
        .plans
        .values()
        .filter(|p| p.helper == helper)
    {
        found = true;
        let physical = module
            .closure_planning
            .layouts
            .get(plan.layout)?
            .fields
            .get(field.field.as_u32() as usize)?;
        if physical.offset != field.offset || physical.representation != field.stored_representation
        {
            return None;
        }
        match ownership {
            None => ownership = Some(&physical.ownership),
            Some(previous) if previous == &physical.ownership => {}
            Some(_) => return None,
        }
    }
    if found { ownership } else { None }
}

fn compatible(module: &LirModule, helper: DefId, frame: DefId, capture: u16) -> bool {
    let expected = module
        .closure_planning
        .resolve_helper_capture_components(helper, capture);
    let actual = module
        .closure_planning
        .resolve_helper_capture_components(frame, capture);
    !expected.is_empty()
        && expected.len() == actual.len()
        && expected.iter().zip(actual.iter()).all(|(a, b)| {
            a.logical_capture == b.logical_capture
                && a.source_component == b.source_component
                && a.source_representation == b.source_representation
                && a.stored_representation == b.stored_representation
                && a.offset == b.offset
                && matches!((field_ownership(module, helper, a),field_ownership(module, frame, b)),
                    (Some(x), Some(y)) if x == y)
        })
}

fn declared_parent(module: &LirModule, frame: Frame) -> Frame {
    let Frame::Helper(helper) = frame else {
        return frame;
    };
    let fields = module
        .closure_planning
        .resolve_helper_capture_components(helper, 1);
    if fields.len() != 1 {
        return Frame::Unknown;
    }
    let Some(rep) = module
        .representations
        .entries
        .get(fields[0].stored_representation)
    else {
        return Frame::Unknown;
    };
    if rep.components.as_slice() != [LirType::EnvironmentRef] {
        return Frame::Unknown;
    }
    let mut owner = None;
    for plan in module
        .closure_planning
        .plans
        .values()
        .filter(|p| p.helper == helper)
    {
        match owner {
            None => owner = Some(plan.owner),
            Some(previous) if previous == plan.owner => {}
            Some(_) => return Frame::Unknown,
        }
    }
    owner.map(Frame::Helper).unwrap_or(Frame::Unknown)
}

// A parent link needs evidence at every construction, not only a plan owner.
// Start unproved links at Pending; dependent links can become known only from
// established frame evidence. Conflicts rise to Unknown and never recover.
fn checked_parents(module: &LirModule) -> SecondaryMap<DefId, Frame> {
    let mut parents = SecondaryMap::with_default(Frame::Unknown);
    for plan in module.closure_planning.plans.values() {
        if matches!(
            declared_parent(module, Frame::Helper(plan.helper)),
            Frame::Helper(_)
        ) {
            parents[plan.helper] = Frame::Pending;
        }
    }
    loop {
        let mut sites: SecondaryMap<DefId, Option<Frame>> = SecondaryMap::new();
        for function in module.functions.values() {
            let current = match function.origin {
                FunctionOrigin::ClosureHelper { helper } => Some(helper),
                _ => None,
            };
            let tracked = current.map(|helper| frames(module, function, helper, &parents));
            for instruction in function.instructions.values() {
                let Instruction::MakeEnvironment { plan, captures } = &instruction.operation else {
                    continue;
                };
                let Some(plan) = module.closure_planning.plans.get(*plan) else {
                    continue;
                };
                let evidence = match (current, tracked.as_ref(), captures.get(1)) {
                    (Some(helper), Some(tracked), Some(value)) if plan.owner == helper => {
                        match tracked[*value] {
                            Frame::Helper(actual) if actual == helper => Frame::Helper(helper),
                            Frame::Pending => Frame::Pending,
                            _ => Frame::Unknown,
                        }
                    }
                    _ => Frame::Unknown,
                };
                // All sites must prove the same owner. Pending at any site
                // blocks proof; one invalid site invalidates the entire link.
                sites[plan.helper] = Some(match sites[plan.helper] {
                    None => evidence,
                    Some(Frame::Unknown) => Frame::Unknown,
                    Some(_) if evidence == Frame::Unknown => Frame::Unknown,
                    Some(Frame::Pending) => Frame::Pending,
                    Some(_) if evidence == Frame::Pending => Frame::Pending,
                    Some(previous) => previous.join(evidence),
                });
            }
        }
        let mut changed = false;
        for (helper, parent) in parents.iter_mut() {
            let next = parent.join(sites[helper].unwrap_or(Frame::Unknown));
            if *parent != next {
                *parent = next;
                changed = true;
            }
        }
        if !changed {
            // Unseeded cycles cannot establish provenance. Collapse them and
            // propagate that loss through links already relying on them.
            for parent in parents.values_mut() {
                if *parent == Frame::Pending {
                    *parent = Frame::Unknown;
                    changed = true;
                }
            }
            if !changed {
                return parents;
            }
        }
    }
}

pub(super) fn check_module(module: &LirModule) -> Result<(), LegalizationError> {
    let parents = checked_parents(module);
    for function in module.functions.values() {
        check(module, function, &parents)?;
    }
    Ok(())
}

fn incoming(function: &crate::lir::function::LirFunction) -> SecondaryMap<ValueId, Vec<ValueId>> {
    let mut incoming: SecondaryMap<ValueId, Vec<ValueId>> = SecondaryMap::new();
    let mut edge = |target: BlockId, args: &[ValueId]| {
        for (&parameter, &argument) in function.blocks[target].params.iter().zip(args) {
            incoming[parameter].push(argument);
        }
    };
    for block in function.blocks.values() {
        let Some(terminal) = &block.terminator else {
            continue;
        };
        match &terminal.operation {
            Terminator::Jump { target, args } => edge(*target, args),
            Terminator::Branch {
                then_target,
                then_args,
                else_target,
                else_args,
                ..
            } => {
                edge(*then_target, then_args);
                edge(*else_target, else_args);
            }
            Terminator::Switch {
                arms,
                default_target,
                default_args,
                ..
            } => {
                for arm in arms {
                    edge(arm.target, &arm.args);
                }
                edge(*default_target, default_args);
            }
            _ => {}
        }
    }
    incoming
}

fn frames(
    module: &LirModule,
    function: &crate::lir::function::LirFunction,
    helper: DefId,
    parents: &SecondaryMap<DefId, Frame>,
) -> SecondaryMap<ValueId, Frame> {
    let incoming = incoming(function);
    let mut states: SecondaryMap<ValueId, Frame> = SecondaryMap::with_default(Frame::Pending);
    // Pending is bottom, a known frame is the middle element, and Unknown is
    // top. Each value changes at most twice. Backedges are included before the
    // walk starts; a conflicting or unknown incoming edge cannot be forgotten.
    loop {
        let mut changed = false;
        for (value, data) in function.values.iter() {
            let candidate = match data.definition {
                ValueDefinition::BlockParameter { block, index }
                    if function.entry_block == Some(block) =>
                {
                    if function
                        .abi_signature
                        .params
                        .get(index as usize)
                        .is_some_and(|p| p.role == AbiParameterRole::HiddenEnvironment)
                    {
                        // Entry is also a block target: include all backedges
                        // in addition to the invocation's hidden-frame seed.
                        incoming[value]
                            .iter()
                            .fold(Frame::Helper(helper), |f, a| f.join(states[*a]))
                    } else {
                        Frame::Unknown
                    }
                }
                ValueDefinition::BlockParameter { .. } => {
                    let args = &incoming[value];
                    if args.is_empty() {
                        Frame::Unknown
                    } else {
                        args.iter().fold(Frame::Pending, |f, a| f.join(states[*a]))
                    }
                }
                ValueDefinition::OwnershipAlias { source, .. } => states[source],
                ValueDefinition::InstructionResult { instruction, .. } => {
                    match &function.instructions[instruction].operation {
                        Instruction::MakeEnvironment { plan, .. } => module
                            .closure_planning
                            .plans
                            .get(*plan)
                            .map(|p| Frame::Helper(p.helper))
                            .unwrap_or(Frame::Unknown),
                        Instruction::BorrowProjection { value } => states[*value],
                        Instruction::LoadCapture {
                            environment,
                            capture: 1,
                        } => match states[*environment] {
                            Frame::Helper(frame) => parents[frame],
                            other => other,
                        },
                        _ => Frame::Unknown,
                    }
                }
            };
            let next = states[value].join(candidate);
            if next != states[value] {
                states[value] = next;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    states
}

fn check(
    module: &LirModule,
    function: &crate::lir::function::LirFunction,
    parents: &SecondaryMap<DefId, Frame>,
) -> Result<(), LegalizationError> {
    let FunctionOrigin::ClosureHelper { helper } = function.origin else {
        return Ok(());
    };
    let frames = frames(module, function, helper, parents);
    for instruction in function.instructions.values() {
        let Instruction::LoadCapture {
            environment,
            capture,
        } = instruction.operation
        else {
            continue;
        };
        // Capture zero is callable code, and the separate private arm has its
        // own admission rules. Neither is a read of an ordinary frame field.
        if capture == 0 {
            continue;
        }
        let frame_helper = match frames[environment] {
            Frame::Helper(frame) => Some(frame),
            Frame::Pending | Frame::Unknown => None,
        };
        if !frame_helper.is_some_and(|frame| compatible(module, helper, frame, capture)) {
            return Err(LegalizationError::ChasedFrameSchemaMismatch {
                helper,
                frame_helper,
                capture,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod c0504_tests {
    use super::*;
    use crate::lir::function::{LirBlock, LirFunction, ValueData};
    use crate::lir::inst::{InstructionData, TerminatorData};
    use crate::lir::types::{AbiParameter, AbiSignature, ParameterOwnership};
    use crate::pcg::arena::SourceAnchor;

    fn loop_frames(unknown_backedge: bool, seed: bool, entry_backedge: bool) -> Frame {
        let module = LirModule::new();
        let representation = module.representations.builtins.borrowed_environment;
        let helper = DefId::from_u32(9);
        let signature = AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed
                },
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Borrowed
                },
            ],
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut function =
            LirFunction::new_runtime_shim("c0504_loop".into(), signature, SourceAnchor::default());
        function.mark_closure_helper(helper);
        let entry = function.blocks.push(LirBlock::new());
        let body = function.blocks.push(LirBlock::new());
        function.entry_block = Some(entry);
        let mut parameter = |block, index| {
            let value = function.values.push(ValueData {
                representation,
                lir_type: LirType::EnvironmentRef,
                ownership: ValueOwnership::Static,
                ownership_atom: None.into(),
                environment_origin: None,
                definition: ValueDefinition::BlockParameter { block, index },
                provenance: SourceAnchor::default(),
            });
            function.blocks[block].params.push(value);
            value
        };
        let hidden = parameter(entry, 0);
        let unknown = parameter(entry, 1);
        let carried = parameter(body, 0);
        let instruction = function.instructions.push(InstructionData {
            operation: Instruction::BorrowProjection { value: carried },
            results: SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        let alias = function.values.push(ValueData {
            representation,
            lir_type: LirType::EnvironmentRef,
            ownership: ValueOwnership::Static,
            ownership_atom: None.into(),
            environment_origin: None,
            definition: ValueDefinition::InstructionResult {
                instruction,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        function.instructions[instruction].results.push(alias);
        function.blocks[body].instructions.push(instruction);
        function.blocks[entry].terminator = Some(TerminatorData {
            operation: if seed {
                Terminator::Jump {
                    target: body,
                    args: smallvec::smallvec![hidden],
                }
            } else {
                Terminator::Unreachable
            },
            provenance: SourceAnchor::default(),
        });
        function.blocks[body].terminator = Some(TerminatorData {
            operation: Terminator::Jump {
                target: if entry_backedge { entry } else { body },
                args: if entry_backedge {
                    smallvec::smallvec![if unknown_backedge { unknown } else { hidden }, unknown]
                } else {
                    smallvec::smallvec![if unknown_backedge { unknown } else { alias }]
                },
            },
            provenance: SourceAnchor::default(),
        });
        frames(
            &module,
            &function,
            helper,
            &SecondaryMap::with_default(Frame::Unknown),
        )[if entry_backedge { hidden } else { carried }]
    }
    #[test]
    fn c0504_loop_backedge_preserves_known_frame() {
        assert_eq!(
            loop_frames(false, true, false),
            Frame::Helper(DefId::from_u32(9))
        );
    }
    #[test]
    fn c0504_loop_unknown_backedge_refuses_provenance() {
        assert_eq!(loop_frames(true, true, false), Frame::Unknown);
    }
    #[test]
    fn c0504_unseeded_cycle_cannot_establish_frame() {
        assert_eq!(loop_frames(false, false, false), Frame::Pending);
    }
    #[test]
    fn c0504_entry_known_backedge_preserves_frame() {
        assert_eq!(
            loop_frames(false, true, true),
            Frame::Helper(DefId::from_u32(9))
        );
    }
    #[test]
    fn c0504_entry_unknown_backedge_refuses_provenance() {
        assert_eq!(loop_frames(true, true, true), Frame::Unknown);
    }
}

#[cfg(test)]
mod c0505_tests {
    use super::*;
    use crate::compiler::closure_plan::{
        CallableKind, ClosurePlan, EnvironmentSchema, EnvironmentStorageClass,
    };
    use crate::compiler::target_layout::fingerprint_layout;
    use crate::lir::function::{LirBlock, LirFunction, ValueData};
    use crate::lir::ids::{CaptureFieldId, ClosurePlanId, ClosureSiteId};
    use crate::lir::inst::{InstructionData, TerminatorData};
    use crate::lir::types::{
        AbiParameter, AbiSignature, ClosureField, ParameterOwnership, PhysicalClosureLayout,
    };
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::MonoBinderId;

    const A: u32 = 9;
    const B: u32 = 10;
    const OWNER: u32 = 11;
    fn id(n: u32) -> DefId {
        DefId::from_u32(n)
    }

    // Deliberately small check-only models: no lowering or ownership admission.
    fn plan(module: &mut LirModule, helper: u32, owner: u32) -> ClosurePlanId {
        let stored = module.representations.builtins.managed_environment;
        let source = module.representations.builtins.borrowed_environment;
        let fields: Vec<_> = (0..2)
            .map(|n| EnvironmentSchemaField {
                logical_capture: n + 1,
                binder: MonoBinderId::from_u32(n.into()),
                source_component: n + 1,
                source_representation: source,
                stored_representation: stored,
                field: CaptureFieldId::from_u32(n.into()),
                offset: u32::from(n) * 8,
            })
            .collect();
        let layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
            fields: fields
                .iter()
                .map(|f| ClosureField {
                    capture: f.field,
                    representation: stored,
                    offset: f.offset,
                    ownership: FieldOwnership::Borrowed,
                })
                .collect(),
            payload_size: 16,
            payload_alignment: 8,
        });
        let schema = module
            .closure_planning
            .environment_schemas
            .push(EnvironmentSchema {
                helper: id(helper),
                target: fingerprint_layout(module.selected_target.layout()),
                payload_size: 16,
                payload_alignment: 8,
                fields,
            });
        module.closure_planning.schema_by_helper[id(helper)] = Some(schema);
        let p = module.closure_planning.plans.push(ClosurePlan {
            site: ClosureSiteId::from_u32(module.closure_planning.plans.len() as u32),
            owner: id(owner),
            helper: id(helper),
            callable_kind: CallableKind::Closure {
                helper: id(helper),
                entry_signature: None,
            },
            storage: EnvironmentStorageClass::StackCandidate,
            environment_representation: stored,
            layout,
            captures: Vec::new(),
        });
        module.closure_planning.schema_by_plan[p] = Some(schema);
        p
    }

    fn function(module: &LirModule, helper: u32) -> (LirFunction, ValueId, ValueId) {
        let representation = module.representations.builtins.borrowed_environment;
        let signature = AbiSignature {
            params: [AbiParameterRole::HiddenEnvironment, AbiParameterRole::User]
                .into_iter()
                .map(|role| AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation,
                    role,
                    ownership: ParameterOwnership::Borrowed,
                })
                .collect(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut f =
            LirFunction::new_runtime_shim("c0505_model".into(), signature, SourceAnchor::default());
        f.mark_closure_helper(id(helper));
        let entry = f.blocks.push(LirBlock::new());
        f.entry_block = Some(entry);
        let hidden = parameter(&mut f, entry, representation);
        let unknown = parameter(&mut f, entry, representation);
        (f, hidden, unknown)
    }
    fn parameter(
        f: &mut LirFunction,
        block: BlockId,
        representation: crate::compiler::lowering_plan::RepresentationId,
    ) -> ValueId {
        let index = f.blocks[block].params.len() as u16;
        let value = f.values.push(ValueData {
            representation,
            lir_type: LirType::EnvironmentRef,
            ownership: ValueOwnership::Static,
            ownership_atom: None.into(),
            environment_origin: None,
            definition: ValueDefinition::BlockParameter { block, index },
            provenance: SourceAnchor::default(),
        });
        f.blocks[block].params.push(value);
        value
    }
    fn instruction(
        module: &LirModule,
        f: &mut LirFunction,
        block: BlockId,
        operation: Instruction,
    ) -> ValueId {
        let inst = f.instructions.push(InstructionData {
            operation,
            results: SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        let value = f.values.push(ValueData {
            representation: module.representations.builtins.borrowed_environment,
            lir_type: LirType::EnvironmentRef,
            ownership: ValueOwnership::Static,
            ownership_atom: None.into(),
            environment_origin: None,
            definition: ValueDefinition::InstructionResult {
                instruction: inst,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        f.instructions[inst].results.push(value);
        f.blocks[block].instructions.push(inst);
        value
    }
    fn read(
        module: &LirModule,
        f: &mut LirFunction,
        block: BlockId,
        environment: ValueId,
        capture: u16,
    ) -> ValueId {
        instruction(
            module,
            f,
            block,
            Instruction::LoadCapture {
                environment,
                capture,
            },
        )
    }
    fn refuse(
        result: Result<(), LegalizationError>,
        helper: u32,
        capture: u16,
        frame: Option<DefId>,
    ) {
        assert!(
            matches!(result, Err(LegalizationError::ChasedFrameSchemaMismatch {
            helper: h, capture: c, frame_helper: f,
        }) if h == id(helper) && c == capture && f == frame)
        );
    }
    fn cross_frame() -> (LirModule, LirFunction, ClosurePlanId) {
        let mut module = LirModule::new();
        plan(&mut module, A, OWNER);
        let other = plan(&mut module, B, OWNER);
        let (mut f, hidden, _) = function(&module, A);
        let entry = f.entry_block.unwrap();
        let made = instruction(
            &module,
            &mut f,
            entry,
            Instruction::MakeEnvironment {
                plan: other,
                captures: smallvec::smallvec![hidden, hidden],
            },
        );
        read(&module, &mut f, entry, made, 2);
        (module, f, other)
    }

    #[test]
    fn c0505_ownership_only_mismatch() {
        let (mut module, f, other) = cross_frame();
        let parents = checked_parents(&module);
        assert!(check(&module, &f, &parents).is_ok());
        let layout = module.closure_planning.plans[other].layout;
        module.closure_planning.layouts[layout].fields[1].ownership = FieldOwnership::Owned;
        refuse(check(&module, &f, &parents), A, 2, Some(id(B)));
    }
    #[test]
    fn c0505_source_representation_only_mismatch() {
        let (mut module, f, _) = cross_frame();
        let parents = checked_parents(&module);
        assert!(check(&module, &f, &parents).is_ok());
        let schema = module.closure_planning.schema_by_helper[id(B)].unwrap();
        module.closure_planning.environment_schemas[schema].fields[1].source_representation =
            module.representations.builtins.managed_environment;
        refuse(check(&module, &f, &parents), A, 2, Some(id(B)));
    }
    #[test]
    fn c0505_parent_with_several_owners_refuses() {
        let mut module = LirModule::new();
        plan(&mut module, A, OWNER);
        plan(&mut module, A, B);
        assert_eq!(
            declared_parent(&module, Frame::Helper(id(A))),
            Frame::Unknown
        );
        let (mut f, hidden, _) = function(&module, A);
        let entry = f.entry_block.unwrap();
        let parent = read(&module, &mut f, entry, hidden, 1);
        read(&module, &mut f, entry, parent, 2);
        refuse(check(&module, &f, &checked_parents(&module)), A, 2, None);
    }
    #[test]
    fn c0505_branch_edges_preserve_or_refuse() {
        let mut module = LirModule::new();
        plan(&mut module, A, OWNER);
        let (mut f, hidden, unknown) = function(&module, A);
        let entry = f.entry_block.unwrap();
        let body = f.blocks.push(LirBlock::new());
        let carried = parameter(
            &mut f,
            body,
            module.representations.builtins.borrowed_environment,
        );
        read(&module, &mut f, body, carried, 2);
        f.blocks[entry].terminator = Some(TerminatorData {
            operation: Terminator::Branch {
                condition: unknown,
                then_target: body,
                then_args: smallvec::smallvec![hidden],
                else_target: body,
                else_args: smallvec::smallvec![hidden],
            },
            provenance: SourceAnchor::default(),
        });
        let parents = checked_parents(&module);
        assert!(check(&module, &f, &parents).is_ok());
        let Terminator::Branch { else_args, .. } =
            &mut f.blocks[entry].terminator.as_mut().unwrap().operation
        else {
            unreachable!()
        };
        else_args[0] = unknown;
        refuse(check(&module, &f, &parents), A, 2, None);
    }
    #[test]
    fn c0505_pending_and_unknown_reach_check() {
        let mut module = LirModule::new();
        plan(&mut module, A, OWNER);
        let (mut f, _, unknown) = function(&module, A);
        let entry = f.entry_block.unwrap();
        let body = f.blocks.push(LirBlock::new());
        let carried = parameter(
            &mut f,
            body,
            module.representations.builtins.borrowed_environment,
        );
        read(&module, &mut f, body, carried, 2);
        f.blocks[body].terminator = Some(TerminatorData {
            operation: Terminator::Jump {
                target: body,
                args: smallvec::smallvec![carried],
            },
            provenance: SourceAnchor::default(),
        });
        let parents = checked_parents(&module);
        assert_eq!(
            frames(&module, &f, id(A), &parents)[carried],
            Frame::Pending
        );
        refuse(check(&module, &f, &parents), A, 2, None);
        // Replace the pending read by a read from an ordinary entry parameter.
        f.instructions.values_mut().next().unwrap().operation = Instruction::LoadCapture {
            environment: unknown,
            capture: 2,
        };
        assert_eq!(
            frames(&module, &f, id(A), &parents)[unknown],
            Frame::Unknown
        );
        refuse(check(&module, &f, &parents), A, 2, None);
        assert_eq!(entry, f.entry_block.unwrap());
    }

    fn captured_parent(chased: bool, reverse: bool) -> Result<(), LegalizationError> {
        let mut module = LirModule::new();
        let a = plan(&mut module, A, OWNER);
        let b = plan(&mut module, B, A);
        plan(&mut module, OWNER, OWNER);
        let (mut owner, hidden_owner, _) = function(&module, OWNER);
        let entry = owner.entry_block.unwrap();
        instruction(
            &module,
            &mut owner,
            entry,
            Instruction::MakeEnvironment {
                plan: a,
                captures: smallvec::smallvec![hidden_owner, hidden_owner],
            },
        );
        let (mut current, hidden, _) = function(&module, A);
        let entry = current.entry_block.unwrap();
        let parent = read(&module, &mut current, entry, hidden, 1);
        instruction(
            &module,
            &mut current,
            entry,
            Instruction::MakeEnvironment {
                plan: b,
                captures: smallvec::smallvec![hidden, if chased { parent } else { hidden }],
            },
        );
        let (mut child, hidden_child, _) = function(&module, B);
        let entry = child.entry_block.unwrap();
        let parent = read(&module, &mut child, entry, hidden_child, 1);
        read(&module, &mut child, entry, parent, 2);
        let mut functions = vec![owner, current, child];
        if reverse {
            functions.reverse();
        }
        for f in functions {
            module.functions.push(f);
        }
        let parents = checked_parents(&module);
        assert_eq!(parents[id(A)], Frame::Helper(id(OWNER)));
        assert_eq!(
            parents[id(B)],
            if chased {
                Frame::Unknown
            } else {
                Frame::Helper(id(A))
            }
        );
        check_module(&module)
    }
    #[test]
    fn c0505_chased_capture_parent_refuses_in_both_orders() {
        for reverse in [false, true] {
            refuse(captured_parent(true, reverse), B, 2, None);
        }
    }
    #[test]
    fn c0505_actual_current_parent_preserves_in_both_orders() {
        for reverse in [false, true] {
            assert!(captured_parent(false, reverse).is_ok());
        }
    }
}
