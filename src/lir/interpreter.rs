use crate::compiler::closure_plan::EnvironmentStorageClass;
use crate::lir::function::LirFunction;
use crate::lir::ids::{
    BlockId, ClosurePlanId, ClosureSiteId, InstId, LirFunctionId, StackEnvironmentSlot, ValueId,
};
use crate::lir::inst::{Instruction, IntCondition, PoisonReason, Terminator};
use crate::lir::module::LirModule;
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;

use cranelift_entity::entity_impl;

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnvironmentHandle(u32);
entity_impl!(EnvironmentHandle, "env");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FrameId(u32);
entity_impl!(FrameId, "frame");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnvironmentStorage {
    Static,
    Stack {
        frame: FrameId,
        slot: StackEnvironmentSlot,
    },
    RcHeap,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvironmentObject {
    pub layout: crate::lir::ids::ClosureLayoutId,
    pub storage: EnvironmentStorage,
    pub captures: Vec<RuntimeValue>,
    pub strong_count: u32,
    pub alive: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnershipEvent {
    StackEnvironmentInitialized {
        site: ClosureSiteId,
    },
    HeapEnvironmentAllocated {
        site: ClosureSiteId,
        object: EnvironmentHandle,
    },
    Retained {
        object: EnvironmentHandle,
    },
    Released {
        object: EnvironmentHandle,
    },
    Destroyed {
        object: EnvironmentHandle,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeValue {
    I64(i64),
    Poison(PoisonReason),
    Function(crate::lir::ids::LirFunctionId),
    Environment(EnvironmentHandle),
    Unit,
}

impl RuntimeValue {
    pub fn as_i64(&self) -> Result<i64, String> {
        match self {
            RuntimeValue::I64(v) => Ok(*v),
            RuntimeValue::Poison(r) => Err(format!("PoisonedRead: {:?}", r)),
            _ => Err("Type mismatch: expected I64".to_string()),
        }
    }
}

pub struct InterpreterHeap {
    pub environments: cranelift_entity::PrimaryMap<EnvironmentHandle, EnvironmentObject>,
}

impl Default for InterpreterHeap {
    fn default() -> Self {
        Self::new()
    }
}

impl InterpreterHeap {
    pub fn new() -> Self {
        Self {
            environments: cranelift_entity::PrimaryMap::new(),
        }
    }
}

pub struct InterpreterFrame {
    pub id: FrameId,
    pub function: LirFunctionId,
    pub values: SecondaryMap<ValueId, Option<RuntimeValue>>,
    pub stack_environments: SecondaryMap<StackEnvironmentSlot, Option<EnvironmentHandle>>,
}

impl InterpreterFrame {
    pub fn new(id: FrameId, function: LirFunctionId) -> Self {
        Self {
            id,
            function,
            values: SecondaryMap::new(),
            stack_environments: SecondaryMap::new(),
        }
    }
}

pub struct Interpreter<'a> {
    module: &'a LirModule,
    pub heap: InterpreterHeap,
    pub ownership_events: Vec<OwnershipEvent>,
    static_environments: SecondaryMap<ClosurePlanId, Option<EnvironmentHandle>>,
    next_frame: u32,
}

impl<'a> Interpreter<'a> {
    pub fn new(module: &'a LirModule) -> Self {
        Self {
            module,
            heap: InterpreterHeap::new(),
            ownership_events: Vec::new(),
            static_environments: SecondaryMap::new(),
            next_frame: 0,
        }
    }

    pub fn call(
        &mut self,
        func_id: LirFunctionId,
        args: &[RuntimeValue],
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        let function = self
            .module
            .functions
            .get(func_id)
            .clone()
            .ok_or_else(|| format!("Function {} not found", func_id))?;

        if args.len() != function.abi_signature.params.len() {
            return Err(format!(
                "ABI mismatch: expected {} args, got {}",
                function.abi_signature.params.len(),
                args.len()
            ));
        }

        let frame_id = FrameId::from_u32(self.next_frame);
        self.next_frame += 1;
        let mut frame = InterpreterFrame::new(frame_id, func_id);

        let entry_block = function
            .entry_block
            .clone()
            .ok_or_else(|| "Function has no entry block".to_string())?;
        let entry_params = &function.blocks[entry_block].params;

        for (param, arg) in entry_params.iter().zip(args.iter()) {
            frame.values[*param] = Some(arg.clone());
        }

        let result = self.execute_block(function, entry_block, &mut frame);
        for (_, handle) in frame.stack_environments.iter() {
            if let Some(handle) = handle {
                self.expire_stack_environment(*handle);
            }
        }
        result
    }

    fn expire_stack_environment(&mut self, handle: EnvironmentHandle) {
        if let Some(environment) = self.heap.environments.get_mut(handle)
            && matches!(environment.storage, EnvironmentStorage::Stack { .. })
        {
            environment.alive = false;
        }
    }

    fn execute_block(
        &mut self,
        function: &LirFunction,
        mut current_block: BlockId,
        frame: &mut InterpreterFrame,
    ) -> Result<SmallVec<[RuntimeValue; 4]>, String> {
        loop {
            let block = function
                .blocks
                .get(current_block)
                .clone()
                .ok_or_else(|| "Block not found".to_string())?;

            // Execute instructions
            for &inst_id in &block.instructions {
                self.execute_instruction(function, inst_id, frame)?;
            }

            // Execute terminator
            let term_data = function.blocks[current_block]
                .terminator
                .as_ref()
                .clone()
                .ok_or_else(|| "Block has no terminator".to_string())?;

            match &term_data.operation {
                Terminator::Return { values } => {
                    let mut rets = SmallVec::new();
                    for vid in values {
                        rets.push(
                            frame.values[*vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized SSA value returned".to_string())?,
                        );
                    }
                    return Ok(rets);
                }
                Terminator::Jump { target, args } => {
                    let target_params = &function.blocks[*target].params;
                    if args.len() != target_params.len() {
                        return Err("Jump argument count mismatch".to_string());
                    }

                    let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                    for arg_vid in args {
                        resolved_args.push(
                            frame.values[*arg_vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized jump arg".to_string())?,
                        );
                    }

                    for (param, arg) in target_params.iter().zip(resolved_args.into_iter()) {
                        frame.values[*param] = Some(arg);
                    }

                    current_block = *target;
                }
                Terminator::Branch {
                    condition,
                    then_target,
                    then_args,
                    else_target,
                    else_args,
                } => {
                    let cond_val = frame.values[*condition]
                        .clone()
                        .ok_or_else(|| "Uninitialized branch condition".to_string())?;

                    let cond = match cond_val {
                        RuntimeValue::I64(v) => v != 0,
                        RuntimeValue::Poison(r) => {
                            return Err(format!("PoisonedBranchCondition: {:?}", r));
                        }
                        _ => return Err(format!("InvalidBranchCondition: {:?}", cond_val)),
                    };

                    let (target, args) = if cond {
                        (then_target, then_args)
                    } else {
                        (else_target, else_args)
                    };

                    let target_params = &function.blocks[*target].params;
                    let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                    for arg_vid in args {
                        resolved_args.push(
                            frame.values[*arg_vid]
                                .clone()
                                .ok_or_else(|| "Uninitialized branch arg".to_string())?,
                        );
                    }

                    for (param, arg) in target_params.iter().zip(resolved_args.into_iter()) {
                        frame.values[*param] = Some(arg);
                    }

                    current_block = *target;
                }
                Terminator::Trap { code } => {
                    return Err(format!("Trap {}", code));
                }
                Terminator::Unreachable => {
                    return Err("Reached unreachable code".to_string());
                }
                Terminator::Switch { .. } => {
                    return Err("Switch terminator not supported".to_string());
                }
            }
        }
    }

    fn execute_instruction(
        &mut self,
        function: &LirFunction,
        inst_id: InstId,
        frame: &mut InterpreterFrame,
    ) -> Result<(), String> {
        let inst_data = function
            .instructions
            .get(inst_id)
            .clone()
            .ok_or_else(|| "Instruction not found".to_string())?;

        match &inst_data.operation {
            Instruction::Poison { reason, .. } => {
                let res = inst_data.results[0];
                frame.values[res] = Some(RuntimeValue::Poison(reason.clone()));
            }
            Instruction::IConst { value } => {
                let res = inst_data.results[0];
                frame.values[res] = Some(RuntimeValue::I64(*value));
            }
            Instruction::IAdd { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::I64(left.wrapping_add(right)));
            }
            Instruction::IMul { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::I64(left.wrapping_mul(right)));
            }
            Instruction::IDiv { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                if right == 0 {
                    return Err("Division by zero".to_string());
                }
                frame.values[inst_data.results[0]] = Some(RuntimeValue::I64(left / right));
            }
            Instruction::IMod { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                if right == 0 {
                    return Err("Modulo by zero".to_string());
                }
                frame.values[inst_data.results[0]] = Some(RuntimeValue::I64(left % right));
            }
            Instruction::ISub { lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::I64(left.wrapping_sub(right)));
            }
            Instruction::ICmp { cond, lhs, rhs } => {
                let left = frame.values[*lhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized lhs".to_string())?
                    .as_i64()?;
                let right = frame.values[*rhs]
                    .clone()
                    .ok_or_else(|| "Uninitialized rhs".to_string())?
                    .as_i64()?;
                let res = match cond {
                    crate::lir::inst::IntCondition::Eq => left == right,
                    crate::lir::inst::IntCondition::Ne => left != right,
                    crate::lir::inst::IntCondition::Lt => left < right,
                    crate::lir::inst::IntCondition::Le => left <= right,
                    crate::lir::inst::IntCondition::Gt => left > right,
                    crate::lir::inst::IntCondition::Ge => left >= right,
                };
                frame.values[inst_data.results[0]] =
                    Some(RuntimeValue::I64(if res { 1 } else { 0 }));
            }
            Instruction::CallStatic {
                function: callee_id,
                args,
            } => {
                let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                for arg_vid in args {
                    resolved_args.push(
                        frame.values[*arg_vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized call arg".to_string())?,
                    );
                }

                let rets = self.call(*callee_id, &resolved_args)?;

                if rets.len() != inst_data.results.len() {
                    return Err("Call return count mismatch".to_string());
                }

                for (res_vid, ret_val) in inst_data.results.iter().zip(rets.into_iter()) {
                    frame.values[*res_vid] = Some(ret_val);
                }
            }
            Instruction::FunctionRef {
                function: target_fn,
            } => {
                frame.values[inst_data.results[0]] = Some(RuntimeValue::Function(*target_fn));
            }
            Instruction::MakeEnvironment { plan, captures } => {
                let mut env = Vec::new();
                for vid in captures {
                    env.push(
                        frame.values[*vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized capture".to_string())?,
                    );
                }

                let closure_plan = self
                    .module
                    .closure_planning
                    .plans
                    .get(*plan)
                    .cloned()
                    .ok_or_else(|| format!("Missing closure plan {}", plan.as_u32()))?;
                let handle = match closure_plan.storage {
                    EnvironmentStorageClass::Static | EnvironmentStorageClass::None => {
                        if let Some(handle) = self
                            .static_environments
                            .get(*plan)
                            .and_then(|handle| *handle)
                        {
                            if self.heap.environments[handle].captures != env {
                                return Err(format!(
                                    "Static closure plan {} was initialized with different captures",
                                    plan.as_u32()
                                ));
                            }
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Static,
                                captures: env,
                                strong_count: u32::MAX,
                                alive: true,
                            });
                            self.static_environments[*plan] = Some(handle);
                            handle
                        }
                    }
                    EnvironmentStorageClass::StackCandidate => {
                        let slot = self
                            .module
                            .closure_planning
                            .stack_slot(function.def_id, closure_plan.site)
                            .ok_or_else(|| {
                                format!(
                                    "Stack candidate {} has no fixed frame slot in {:?}",
                                    closure_plan.site.as_u32(),
                                    function.def_id
                                )
                            })?;
                        let existing = frame
                            .stack_environments
                            .get(slot)
                            .and_then(|handle| *handle);
                        let handle = if let Some(handle) = existing {
                            if self.heap.environments[handle].alive {
                                return Err(format!(
                                    "Fixed stack environment slot {} reused while live",
                                    slot.as_u32()
                                ));
                            }
                            self.heap.environments[handle] = EnvironmentObject {
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Stack {
                                    frame: frame.id,
                                    slot,
                                },
                                captures: env,
                                strong_count: 0,
                                alive: true,
                            };
                            handle
                        } else {
                            let handle = self.heap.environments.push(EnvironmentObject {
                                layout: closure_plan.layout,
                                storage: EnvironmentStorage::Stack {
                                    frame: frame.id,
                                    slot,
                                },
                                captures: env,
                                strong_count: 0,
                                alive: true,
                            });
                            frame.stack_environments[slot] = Some(handle);
                            handle
                        };
                        self.ownership_events
                            .push(OwnershipEvent::StackEnvironmentInitialized {
                                site: closure_plan.site,
                            });
                        handle
                    }
                    EnvironmentStorageClass::RcHeap => {
                        let handle = self.heap.environments.push(EnvironmentObject {
                            layout: closure_plan.layout,
                            storage: EnvironmentStorage::RcHeap,
                            captures: env,
                            strong_count: 1,
                            alive: true,
                        });
                        self.ownership_events
                            .push(OwnershipEvent::HeapEnvironmentAllocated {
                                site: closure_plan.site,
                                object: handle,
                            });
                        handle
                    }
                };

                frame.values[inst_data.results[0]] = Some(RuntimeValue::Environment(handle));
            }
            Instruction::LoadCapture {
                environment,
                capture,
            } => {
                let env_val = frame.values[*environment]
                    .clone()
                    .ok_or_else(|| "Missing environment parameter".to_string())?;
                if let RuntimeValue::Environment(handle) = env_val {
                    let env_obj = self
                        .heap
                        .environments
                        .get(handle)
                        .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                    if !env_obj.alive {
                        return Err("Environment reference outlived its stack frame".to_string());
                    }
                    frame.values[inst_data.results[0]] =
                        Some(env_obj.captures[*capture as usize].clone());
                } else {
                    return Err("Environment is not a RuntimeValue::Environment".to_string());
                }
            }
            Instruction::CallIndirect {
                callee,
                signature,
                arguments,
            } => {
                let callee_val = frame.values[*callee]
                    .clone()
                    .ok_or_else(|| "Uninitialized callee".to_string())?;
                let function_id = if let RuntimeValue::Function(id) = callee_val {
                    id
                } else {
                    return Err(format!(
                        "Callee is not a function pointer: {:?}",
                        callee_val
                    ));
                };

                let mut resolved_args = SmallVec::<[RuntimeValue; 4]>::new();
                for arg_vid in arguments {
                    resolved_args.push(
                        frame.values[*arg_vid]
                            .clone()
                            .ok_or_else(|| "Uninitialized call arg".to_string())?,
                    );
                }

                let borrowed_stack_environment = self
                    .module
                    .abi_signatures
                    .get(*signature)
                    .and_then(|abi| abi.params.first())
                    .filter(|parameter| {
                        parameter.role == crate::lir::types::AbiParameterRole::HiddenEnvironment
                    })
                    .and_then(|_| resolved_args.first())
                    .and_then(|value| match value {
                        RuntimeValue::Environment(handle) => Some(*handle),
                        _ => None,
                    });

                let rets = self.call(function_id, &resolved_args)?;
                if let Some(handle) = borrowed_stack_environment {
                    self.expire_stack_environment(handle);
                }

                if rets.len() != inst_data.results.len() {
                    return Err("Call return count mismatch".to_string());
                }

                for (res_vid, ret_val) in inst_data.results.iter().zip(rets.into_iter()) {
                    frame.values[*res_vid] = Some(ret_val);
                }
            }
            Instruction::Retain { value } => {
                let RuntimeValue::Environment(handle) = frame.values[*value]
                    .clone()
                    .ok_or_else(|| "Uninitialized retain value".to_string())?
                else {
                    return Err("Retain requires an environment".to_string());
                };
                let environment = self
                    .heap
                    .environments
                    .get_mut(handle)
                    .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                if environment.storage == EnvironmentStorage::RcHeap {
                    environment.strong_count = environment
                        .strong_count
                        .checked_add(1)
                        .ok_or_else(|| "Environment retain count overflow".to_string())?;
                    self.ownership_events
                        .push(OwnershipEvent::Retained { object: handle });
                }
            }
            Instruction::Release { value } => {
                let RuntimeValue::Environment(handle) = frame.values[*value]
                    .clone()
                    .ok_or_else(|| "Uninitialized release value".to_string())?
                else {
                    return Err("Release requires an environment".to_string());
                };
                let environment = self
                    .heap
                    .environments
                    .get_mut(handle)
                    .ok_or_else(|| "Invalid EnvironmentHandle".to_string())?;
                if environment.storage == EnvironmentStorage::RcHeap {
                    if environment.strong_count == 0 {
                        return Err("Environment released after destruction".to_string());
                    }
                    environment.strong_count -= 1;
                    self.ownership_events
                        .push(OwnershipEvent::Released { object: handle });
                    if environment.strong_count == 0 {
                        environment.alive = false;
                        self.ownership_events
                            .push(OwnershipEvent::Destroyed { object: handle });
                    }
                }
            }
            _ => return Err(format!("Unsupported instruction {:?}", inst_data.operation)),
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::function::{LirBlock, LirFunction, ValueData, ValueDefinition};
    use crate::lir::ids::{BlockId, LirFunctionId, ValueId};
    use crate::lir::inst::{Instruction, InstructionData, Terminator, TerminatorData};
    use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};
    use cranelift_entity::PrimaryMap;
    use smallvec::smallvec;

    #[test]
    fn test_interpreter_jump_semantics() {
        let mut module = LirModule::new();
        let mut func = LirFunction::new_declared(
            DefId::from_u32(0),
            "test_jump".to_string(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![crate::lir::types::AbiParameter {
                    ty: LirType::I64,
                    representation: cranelift_entity::EntityRef::new(0),
                    role: crate::lir::types::AbiParameterRole::User,
                }],
                returns: smallvec![LirType::I64],
            },
            SourceAnchor::default(),
        );

        // Block 0: entry block
        let mut b0 = LirBlock::new();
        let p0 = func.values.push(ValueData {
            definition: ValueDefinition::BlockParameter {
                block: BlockId::from_u32(0),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            provenance: SourceAnchor::default(),
        });
        b0.params.push(p0);
        let b0_id = func.blocks.push(b0);
        func.entry_block = Some(b0_id);

        // Instruction in block 0: IConst 10
        let res_v0 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(0),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            provenance: SourceAnchor::default(),
        });
        let inst0 = InstructionData {
            operation: Instruction::IConst { value: 10 },
            results: smallvec![res_v0],
            provenance: SourceAnchor::default(),
        };
        let inst0_id = func.instructions.push(inst0);
        func.blocks[b0_id].instructions.push(inst0_id);

        // Instruction in block 0: IAdd(p0, 10)
        let res_v1 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(1),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            provenance: SourceAnchor::default(),
        });
        let inst1 = InstructionData {
            operation: Instruction::IAdd {
                lhs: p0,
                rhs: res_v0,
            },
            results: smallvec![res_v1],
            provenance: SourceAnchor::default(),
        };
        let inst1_id = func.instructions.push(inst1);
        func.blocks[b0_id].instructions.push(inst1_id);

        // Block 1: target block
        let mut b1 = LirBlock::new();
        let p1 = func.values.push(ValueData {
            definition: ValueDefinition::BlockParameter {
                block: BlockId::from_u32(1),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            provenance: SourceAnchor::default(),
        });
        b1.params.push(p1);
        let b1_id = func.blocks.push(b1);

        // Terminator for b0: Jump to b1 with arg res_v1
        func.blocks[b0_id].terminator = Some(TerminatorData {
            operation: Terminator::Jump {
                target: b1_id,
                args: smallvec![res_v1],
            },
            provenance: SourceAnchor::default(),
        });

        // Instruction in block 1: IConst 5
        let res_v2 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(2),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            provenance: SourceAnchor::default(),
        });
        let inst2 = InstructionData {
            operation: Instruction::IConst { value: 5 },
            results: smallvec![res_v2],
            provenance: SourceAnchor::default(),
        };
        let inst2_id = func.instructions.push(inst2);
        func.blocks[b1_id].instructions.push(inst2_id);

        // Instruction in block 1: IMul(p1, 5)
        let res_v3 = func.values.push(ValueData {
            definition: ValueDefinition::InstructionResult {
                instruction: InstId::from_u32(3),
                index: 0,
            },
            representation: cranelift_entity::EntityRef::new(0),
            lir_type: LirType::I64,
            provenance: SourceAnchor::default(),
        });
        let inst3 = InstructionData {
            operation: Instruction::IMul {
                lhs: p1,
                rhs: res_v2,
            },
            results: smallvec![res_v3],
            provenance: SourceAnchor::default(),
        };
        let inst3_id = func.instructions.push(inst3);
        func.blocks[b1_id].instructions.push(inst3_id);

        // Terminator for b1: Return res_v3
        func.blocks[b1_id].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec![res_v3],
            },
            provenance: SourceAnchor::default(),
        });

        let func_id = module.functions.push(func);

        let mut interpreter = Interpreter::new(&module);

        // Run with arg 2.
        // b0: p0 = 2. res_v1 = 2 + 10 = 12. Jump b1(12).
        // b1: p1 = 12. res_v3 = 12 * 5 = 60. Return 60.
        let rets = interpreter.call(func_id, &[RuntimeValue::I64(2)]).unwrap();
        assert_eq!(rets[0], RuntimeValue::I64(60));
    }
}
