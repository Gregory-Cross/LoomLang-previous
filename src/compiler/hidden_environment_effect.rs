use crate::lir::ids::{LirFunctionId, ValueId};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::AbiParameterRole;
use cranelift_entity::SecondaryMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HiddenEnvironmentEffect {
    pub may_retain: bool,
    pub may_store_in_heap: bool,
    pub may_return: bool,
    pub may_pass_to_unknown: bool,
}

impl HiddenEnvironmentEffect {
    pub fn stack_safe(self) -> bool {
        !self.may_retain && !self.may_store_in_heap && !self.may_return && !self.may_pass_to_unknown
    }

    fn include(&mut self, other: Self) -> bool {
        let before = *self;
        self.may_retain |= other.may_retain;
        self.may_store_in_heap |= other.may_store_in_heap;
        self.may_return |= other.may_return;
        self.may_pass_to_unknown |= other.may_pass_to_unknown;
        *self != before
    }
}

#[derive(Clone, Debug, Default)]
pub struct HiddenEnvironmentEffects {
    pub by_function: SecondaryMap<LirFunctionId, HiddenEnvironmentEffect>,
}

impl HiddenEnvironmentEffects {
    pub fn analyze(module: &LirModule) -> Self {
        let mut effects = Self::default();
        let mut call_edges: SecondaryMap<LirFunctionId, Vec<LirFunctionId>> = SecondaryMap::new();

        for (function_id, function) in module.functions.iter() {
            let mut depends_on_hidden: SecondaryMap<ValueId, bool> = SecondaryMap::new();
            let Some(entry) = function.entry_block else {
                continue;
            };
            for (&value, parameter) in function.blocks[entry]
                .params
                .iter()
                .zip(&function.abi_signature.params)
            {
                if parameter.role == AbiParameterRole::HiddenEnvironment {
                    depends_on_hidden[value] = true;
                }
            }

            loop {
                let mut changed = false;
                for (_, block) in function.blocks.iter() {
                    let Some(terminator) = &block.terminator else {
                        continue;
                    };
                    for (target, arguments) in terminator_edges(&terminator.operation) {
                        for (&argument, &parameter) in
                            arguments.iter().zip(&function.blocks[target].params)
                        {
                            if depends_on_hidden[argument] && !depends_on_hidden[parameter] {
                                depends_on_hidden[parameter] = true;
                                changed = true;
                            }
                        }
                    }
                }
                if !changed {
                    break;
                }
            }

            let mut direct = HiddenEnvironmentEffect::default();
            let mut edges = Vec::new();
            for (_, block) in function.blocks.iter() {
                for instruction_id in &block.instructions {
                    let instruction = &function.instructions[*instruction_id];
                    match &instruction.operation {
                        Instruction::BorrowProjection { value } if depends_on_hidden[*value] => {
                            for result in &instruction.results {
                                depends_on_hidden[*result] = true;
                            }
                        }
                        Instruction::Retain { value } if depends_on_hidden[*value] => {
                            direct.may_retain = true;
                            for result in &instruction.results {
                                depends_on_hidden[*result] = true;
                            }
                        }
                        Instruction::MakeEnvironment { plan, captures } => {
                            if module.closure_planning.plans[*plan].storage
                                == crate::compiler::closure_plan::EnvironmentStorageClass::RcHeap
                                && captures.iter().any(|value| depends_on_hidden[*value])
                            {
                                direct.may_store_in_heap = true;
                            }
                        }
                        Instruction::Store { value, .. } if depends_on_hidden[*value] => {
                            direct.may_pass_to_unknown = true;
                        }
                        Instruction::CallStatic {
                            function: callee,
                            args,
                        } => {
                            let callee_abi = &module.functions[*callee].abi_signature;
                            for (&argument, parameter) in args.iter().zip(&callee_abi.params) {
                                if !depends_on_hidden[argument] {
                                    continue;
                                }
                                if parameter.role == AbiParameterRole::HiddenEnvironment {
                                    edges.push(*callee);
                                } else {
                                    direct.may_pass_to_unknown = true;
                                }
                            }
                        }
                        Instruction::CallIndirect { arguments, .. }
                            if arguments.iter().any(|value| depends_on_hidden[*value]) =>
                        {
                            direct.may_pass_to_unknown = true;
                        }
                        _ => {}
                    }
                }
                if let Some(terminator) = &block.terminator
                    && let Terminator::Return { values } = &terminator.operation
                    && values.iter().any(|value| depends_on_hidden[*value])
                {
                    direct.may_return = true;
                }
            }
            effects.by_function[function_id] = direct;
            edges.sort_by_key(|function| function.as_u32());
            edges.dedup();
            call_edges[function_id] = edges;
        }

        loop {
            let mut changed = false;
            for (function, callees) in call_edges.iter() {
                for callee in callees {
                    let callee_effect = effects.by_function[*callee];
                    changed |= effects.by_function[function].include(callee_effect);
                }
            }
            if !changed {
                break;
            }
        }
        effects
    }

    pub fn for_function(&self, function: LirFunctionId) -> HiddenEnvironmentEffect {
        self.by_function[function]
    }
}

fn terminator_edges(terminator: &Terminator) -> Vec<(crate::lir::ids::BlockId, &[ValueId])> {
    match terminator {
        Terminator::Jump { target, args } => vec![(*target, args)],
        Terminator::Branch {
            then_target,
            then_args,
            else_target,
            else_args,
            ..
        } => vec![(*then_target, then_args), (*else_target, else_args)],
        Terminator::Switch {
            arms,
            default_target,
            default_args,
            ..
        } => arms
            .iter()
            .map(|arm| (arm.target, arm.args.as_slice()))
            .chain(std::iter::once((*default_target, default_args.as_slice())))
            .collect(),
        Terminator::Return { .. }
        | Terminator::AbortInvalidSumTag { .. }
        | Terminator::Trap { .. }
        | Terminator::Unreachable => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::{LirFunction, ValueOwnership};
    use crate::lir::inst::Instruction;
    use crate::lir::types::{
        AbiParameter, AbiSignature, BorrowSource, ConcreteMorphismSignature, LirType,
        ParameterOwnership,
    };
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};

    fn hidden_function(module: &LirModule, definition: u32, name: &str) -> LirFunction {
        let mut function = LirFunction::new_declared(
            DefId::from_u32(definition),
            name.into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec::smallvec![AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: module.representations.builtins.borrowed_environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                }],
                returns: smallvec::SmallVec::new(),
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        function.mark_closure_helper(DefId::from_u32(definition));
        function
    }

    #[test]
    fn propagates_hidden_retain_through_static_call_graph() {
        let mut module = LirModule::new();
        let callee = module.functions.push(hidden_function(&module, 0, "callee"));
        let caller = module.functions.push(hidden_function(&module, 1, "caller"));

        {
            let mut builder = LirFunctionBuilder::new(&mut module.functions[callee]);
            let entry = builder.create_block();
            builder.set_entry_block(entry).unwrap();
            let hidden = builder.append_block_parameter(
                entry,
                module.representations.builtins.borrowed_environment,
                LirType::EnvironmentRef,
                SourceAnchor::default(),
            );
            builder.set_value_ownership(
                hidden,
                ValueOwnership::Borrowed {
                    source: BorrowSource::HiddenEnvironment,
                },
            );
            builder.append_instruction(
                entry,
                Instruction::Retain { value: hidden },
                &[module.representations.builtins.managed_environment],
                &[LirType::EnvironmentRef],
                SourceAnchor::default(),
            );
            builder
                .terminate(
                    entry,
                    Terminator::Return {
                        values: smallvec::SmallVec::new(),
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
        }
        {
            let mut builder = LirFunctionBuilder::new(&mut module.functions[caller]);
            let entry = builder.create_block();
            builder.set_entry_block(entry).unwrap();
            let hidden = builder.append_block_parameter(
                entry,
                module.representations.builtins.borrowed_environment,
                LirType::EnvironmentRef,
                SourceAnchor::default(),
            );
            builder.set_value_ownership(
                hidden,
                ValueOwnership::Borrowed {
                    source: BorrowSource::HiddenEnvironment,
                },
            );
            builder.append_instruction(
                entry,
                Instruction::CallStatic {
                    function: callee,
                    args: smallvec::smallvec![hidden],
                },
                &[],
                &[],
                SourceAnchor::default(),
            );
            builder
                .terminate(
                    entry,
                    Terminator::Return {
                        values: smallvec::SmallVec::new(),
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
        }

        let effects = HiddenEnvironmentEffects::analyze(&module);
        assert!(effects.for_function(callee).may_retain);
        assert!(effects.for_function(caller).may_retain);
        assert!(!effects.for_function(caller).stack_safe());
    }
}
