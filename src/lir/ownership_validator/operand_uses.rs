//! PROPOSED: exhaustive operand occurrences for conditional-read analysis.
//! Roles describe uses; they never grant ownership, guard or transport authority.
use crate::lir::ids::ValueId;
use crate::lir::inst::{Instruction, Terminator};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandRole {
    ScalarRead,
    MemoryAddress,
    StoredValue,
    CallTarget,
    CallArgument { index: usize },
    Capture { index: usize },
    EnvironmentRead,
    RuntimeResource,
    ProjectionValue { index: usize },
    OwnerToken,
    ConstructPayload { index: usize },
    AggregateLane { index: usize },
    SumConsumeLane { index: usize },
    Borrow,
    Retain,
    Release,
    ReturnValue { index: usize },
    BranchCondition,
    SumTag,
    EdgeArgument { successor: usize, index: usize },
}

pub fn visit_instruction(instruction: &Instruction, mut visit: impl FnMut(ValueId, OperandRole)) {
    use OperandRole::*;
    match instruction {
        Instruction::P0S2 { operands, .. } => {
            for value in operands {
                visit(*value, RuntimeResource);
            }
        }
        Instruction::P0S1 { input, .. } => visit(*input, RuntimeResource),
        Instruction::P0Project { values, owner, .. } => {
            for (index, value) in values.iter().enumerate() {
                visit(*value, ProjectionValue { index });
            }
            if let Some(value) = owner {
                visit(*value, OwnerToken);
            }
        }
        Instruction::Poison { .. }
        | Instruction::IConst { .. }
        | Instruction::FunctionRef { .. }
        | Instruction::StaticDictionaryRef { .. }
        | Instruction::BeginStackDictionary { .. }
        | Instruction::AllocateHeapDictionary { .. }
        | Instruction::EndStackDictionaryLifetime { .. }
        | Instruction::EndStackEnvironmentLifetime { .. } => {}
        Instruction::ConstructSum { payload, .. } => {
            for (index, value) in payload.iter().enumerate() {
                visit(*value, ConstructPayload { index });
            }
        }
        Instruction::IAddChecked { lhs, rhs }
        | Instruction::IAddWrapping { lhs, rhs }
        | Instruction::IAddSaturating { lhs, rhs }
        | Instruction::ISubChecked { lhs, rhs }
        | Instruction::ISubWrapping { lhs, rhs }
        | Instruction::ISubSaturating { lhs, rhs }
        | Instruction::IMulChecked { lhs, rhs }
        | Instruction::IMulWrapping { lhs, rhs }
        | Instruction::IMulSaturating { lhs, rhs }
        | Instruction::IDivChecked { lhs, rhs }
        | Instruction::IModChecked { lhs, rhs }
        | Instruction::ICmp { lhs, rhs, .. } => {
            visit(*lhs, ScalarRead);
            visit(*rhs, ScalarRead);
        }
        Instruction::INegChecked { value }
        | Instruction::INegWrapping { value }
        | Instruction::INegSaturating { value } => visit(*value, ScalarRead),
        Instruction::IShiftLeftChecked { value, count }
        | Instruction::IShiftRightChecked { value, count } => {
            visit(*value, ScalarRead);
            visit(*count, ScalarRead);
        }
        Instruction::Load { address, .. } => visit(*address, MemoryAddress),
        Instruction::Store { address, value, .. } => {
            visit(*address, MemoryAddress);
            visit(*value, StoredValue);
        }
        Instruction::CallStatic { args, .. } => {
            for (index, value) in args.iter().enumerate() {
                visit(*value, CallArgument { index });
            }
        }
        Instruction::CallIndirect {
            callee, arguments, ..
        } => {
            visit(*callee, CallTarget);
            for (index, value) in arguments.iter().enumerate() {
                visit(*value, CallArgument { index });
            }
        }
        Instruction::MakeEnvironment { captures, .. } => {
            for (index, value) in captures.iter().enumerate() {
                visit(*value, Capture { index });
            }
        }
        Instruction::LoadCapture { environment, .. } => visit(*environment, EnvironmentRead),
        Instruction::LoadDictionaryMethod { dictionary, .. } => visit(*dictionary, EnvironmentRead),
        Instruction::BorrowProjection { value } => visit(*value, Borrow),
        Instruction::StoreDictionaryMethod {
            raw,
            function,
            environment,
            ..
        } => {
            visit(*raw, RuntimeResource);
            visit(*function, StoredValue);
            visit(*environment, StoredValue);
        }
        Instruction::PublishStackDictionary { raw, .. }
        | Instruction::PublishHeapDictionary { raw } => visit(*raw, RuntimeResource),
        Instruction::DestroyStackDictionary { dictionary, .. } => {
            visit(*dictionary, RuntimeResource)
        }
        Instruction::ConsumeAggregate { values, .. } => {
            for (index, value) in values.iter().enumerate() {
                visit(*value, AggregateLane { index });
            }
        }
        Instruction::ConsumeSumVariant { values, .. } => {
            for (index, value) in values.iter().enumerate() {
                visit(*value, SumConsumeLane { index });
            }
        }
        Instruction::TakeOwnedCaptureForDrop { environment, .. }
        | Instruction::TakeOwnedSumFieldForDrop { environment, .. } => {
            visit(*environment, EnvironmentRead)
        }
        Instruction::TakeOwnedDictionaryFieldForDrop { dictionary, .. } => {
            visit(*dictionary, EnvironmentRead)
        }
        Instruction::Retain { value } => visit(*value, Retain),
        Instruction::Release { value } => visit(*value, Release),
    }
}

pub fn visit_terminator(terminator: &Terminator, mut visit: impl FnMut(ValueId, OperandRole)) {
    use OperandRole::*;
    match terminator {
        Terminator::Return { values } => {
            for (index, value) in values.iter().enumerate() {
                visit(*value, ReturnValue { index });
            }
        }
        Terminator::Jump { args, .. } => {
            for (index, value) in args.iter().enumerate() {
                visit(
                    *value,
                    EdgeArgument {
                        successor: 0,
                        index,
                    },
                );
            }
        }
        Terminator::Branch {
            condition,
            then_args,
            else_args,
            ..
        } => {
            visit(*condition, BranchCondition);
            for (index, value) in then_args.iter().enumerate() {
                visit(
                    *value,
                    EdgeArgument {
                        successor: 0,
                        index,
                    },
                );
            }
            for (index, value) in else_args.iter().enumerate() {
                visit(
                    *value,
                    EdgeArgument {
                        successor: 1,
                        index,
                    },
                );
            }
        }
        Terminator::Switch {
            discriminant,
            arms,
            default_args,
            ..
        } => {
            visit(*discriminant, SumTag);
            for (successor, arm) in arms.iter().enumerate() {
                for (index, value) in arm.args.iter().enumerate() {
                    visit(*value, EdgeArgument { successor, index });
                }
            }
            for (index, value) in default_args.iter().enumerate() {
                visit(
                    *value,
                    EdgeArgument {
                        successor: arms.len(),
                        index,
                    },
                );
            }
        }
        Terminator::AbortInvalidSumTag { observed_tag, .. } => visit(*observed_tag, SumTag),
        Terminator::Trap { .. } | Terminator::Unreachable => {}
    }
}
