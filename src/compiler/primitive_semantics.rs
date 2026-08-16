use crate::compiler::target_layout::TargetLayoutFingerprint;
use crate::pcg::primitive::PrimitiveId;

/// Versioned primitive meaning attached to target-signed artifacts.
///
/// Wave W0-D replaces this migration profile with the reconciled checked
/// source default. Naming the current profile prevents it from masquerading
/// as that future authority in the meantime.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveSemanticsIdentity {
    MigrationWrappingI64FloatUnsupportedV1,
    #[cfg(test)]
    SyntheticCheckedI64V1,
}

impl PrimitiveSemanticsIdentity {
    pub fn current_migration_profile() -> Self {
        Self::MigrationWrappingI64FloatUnsupportedV1
    }

    pub(crate) fn encode_canonical(self, destination: &mut Vec<u8>) {
        destination.extend_from_slice(b"LOOM_PRIMITIVE_SEMANTICS_V1");
        destination.extend_from_slice(
            &match self {
                Self::MigrationWrappingI64FloatUnsupportedV1 => 1_u32,
                #[cfg(test)]
                Self::SyntheticCheckedI64V1 => 0xffff_fffe,
            }
            .to_le_bytes(),
        );
    }
}

/// Integer behavior selected for semantic constant evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegerSemantics {
    WrappingI64,
}

/// Floating-point behavior is explicit even though the initial evaluator does
/// not yet accept floating-point primitives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloatSemantics {
    Unsupported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimitiveEvaluationContext {
    pub target: TargetLayoutFingerprint,
    pub integer_semantics: IntegerSemantics,
    pub float_semantics: FloatSemantics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PrimitiveConstant {
    I64(i64),
    Bool(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveFailure {
    IntegerOverflow,
    IntegerDivisionByZero,
    SignedDivisionOverflow,
    InvalidShiftCount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstantEvaluation {
    Value(PrimitiveConstant),
    KnownFailure(PrimitiveFailure),
    NotConstant,
    Unsupported,
}

/// Evaluates one primitive under the same integer semantics used by LIR and
/// native lowering. `None` denotes a nonconstant operand; it is not an error.
pub fn evaluate_primitive_constant(
    primitive: PrimitiveId,
    operands: &[Option<PrimitiveConstant>],
    context: &PrimitiveEvaluationContext,
) -> ConstantEvaluation {
    if operands.iter().any(Option::is_none) {
        return ConstantEvaluation::NotConstant;
    }
    let operands = operands
        .iter()
        .map(|operand| operand.expect("constant operands checked above"))
        .collect::<Vec<_>>();

    match context.integer_semantics {
        IntegerSemantics::WrappingI64 => evaluate_explicit_i64(primitive, &operands),
    }
}

fn evaluate_explicit_i64(
    primitive: PrimitiveId,
    operands: &[PrimitiveConstant],
) -> ConstantEvaluation {
    use ConstantEvaluation::{KnownFailure, Unsupported, Value};
    use PrimitiveConstant::{Bool, I64};
    use PrimitiveFailure::{
        IntegerDivisionByZero, IntegerOverflow, InvalidShiftCount, SignedDivisionOverflow,
    };
    use PrimitiveId::*;

    let unary_i64 = || match operands {
        [I64(value)] => Some(*value),
        _ => None,
    };
    let binary_i64 = || match operands {
        [I64(left), I64(right)] => Some((*left, *right)),
        _ => None,
    };
    let unary_bool = || match operands {
        [Bool(value)] => Some(*value),
        _ => None,
    };
    let binary_bool = || match operands {
        [Bool(left), Bool(right)] => Some((*left, *right)),
        _ => None,
    };

    match primitive {
        I64Add | I64AddWrapping => binary_i64()
            .map(|(left, right)| Value(I64(left.wrapping_add(right))))
            .unwrap_or(Unsupported),
        I64AddChecked => match binary_i64() {
            Some((left, right)) => left
                .checked_add(right)
                .map(|value| Value(I64(value)))
                .unwrap_or(KnownFailure(IntegerOverflow)),
            None => Unsupported,
        },
        I64AddSaturating => binary_i64()
            .map(|(left, right)| Value(I64(left.saturating_add(right))))
            .unwrap_or(Unsupported),
        I64Sub | I64SubWrapping => binary_i64()
            .map(|(left, right)| Value(I64(left.wrapping_sub(right))))
            .unwrap_or(Unsupported),
        I64SubChecked => match binary_i64() {
            Some((left, right)) => left
                .checked_sub(right)
                .map(|value| Value(I64(value)))
                .unwrap_or(KnownFailure(IntegerOverflow)),
            None => Unsupported,
        },
        I64SubSaturating => binary_i64()
            .map(|(left, right)| Value(I64(left.saturating_sub(right))))
            .unwrap_or(Unsupported),
        I64Mul | I64MulWrapping => binary_i64()
            .map(|(left, right)| Value(I64(left.wrapping_mul(right))))
            .unwrap_or(Unsupported),
        I64MulChecked => match binary_i64() {
            Some((left, right)) => left
                .checked_mul(right)
                .map(|value| Value(I64(value)))
                .unwrap_or(KnownFailure(IntegerOverflow)),
            None => Unsupported,
        },
        I64MulSaturating => binary_i64()
            .map(|(left, right)| Value(I64(left.saturating_mul(right))))
            .unwrap_or(Unsupported),
        I64Neg | I64NegWrapping => unary_i64()
            .map(|value| Value(I64(value.wrapping_neg())))
            .unwrap_or(Unsupported),
        I64NegChecked => match unary_i64() {
            Some(value) => value
                .checked_neg()
                .map(|value| Value(I64(value)))
                .unwrap_or(KnownFailure(IntegerOverflow)),
            None => Unsupported,
        },
        I64NegSaturating => unary_i64()
            .map(|value| Value(I64(value.saturating_neg())))
            .unwrap_or(Unsupported),
        I64Div | I64DivChecked => match binary_i64() {
            Some((_, 0)) => KnownFailure(IntegerDivisionByZero),
            Some((i64::MIN, -1)) => KnownFailure(SignedDivisionOverflow),
            Some((left, right)) => Value(I64(left / right)),
            None => Unsupported,
        },
        I64Mod | I64ModChecked => match binary_i64() {
            Some((_, 0)) => KnownFailure(IntegerDivisionByZero),
            Some((i64::MIN, -1)) => Value(I64(0)),
            Some((left, right)) => Value(I64(left % right)),
            None => Unsupported,
        },
        I64ShiftLeftChecked => match binary_i64() {
            Some((_, count)) if !(0..64).contains(&count) => KnownFailure(InvalidShiftCount),
            Some((value, count)) => Value(I64(value.wrapping_shl(count as u32))),
            None => Unsupported,
        },
        I64ShiftRightChecked => match binary_i64() {
            Some((_, count)) if !(0..64).contains(&count) => KnownFailure(InvalidShiftCount),
            Some((value, count)) => Value(I64(value >> count)),
            None => Unsupported,
        },
        I64Eq => binary_i64()
            .map(|(left, right)| Value(Bool(left == right)))
            .unwrap_or(Unsupported),
        I64Ne => binary_i64()
            .map(|(left, right)| Value(Bool(left != right)))
            .unwrap_or(Unsupported),
        I64Lt => binary_i64()
            .map(|(left, right)| Value(Bool(left < right)))
            .unwrap_or(Unsupported),
        I64Le => binary_i64()
            .map(|(left, right)| Value(Bool(left <= right)))
            .unwrap_or(Unsupported),
        I64Gt => binary_i64()
            .map(|(left, right)| Value(Bool(left > right)))
            .unwrap_or(Unsupported),
        I64Ge => binary_i64()
            .map(|(left, right)| Value(Bool(left >= right)))
            .unwrap_or(Unsupported),
        BoolAnd => binary_bool()
            .map(|(left, right)| Value(Bool(left && right)))
            .unwrap_or(Unsupported),
        BoolOr => binary_bool()
            .map(|(left, right)| Value(Bool(left || right)))
            .unwrap_or(Unsupported),
        BoolNot => unary_bool()
            .map(|value| Value(Bool(!value)))
            .unwrap_or(Unsupported),
        OptionMap | VectorMap => Unsupported,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> PrimitiveEvaluationContext {
        PrimitiveEvaluationContext {
            target: TargetLayoutFingerprint(1),
            integer_semantics: IntegerSemantics::WrappingI64,
            float_semantics: FloatSemantics::Unsupported,
        }
    }

    fn i64s(values: &[i64]) -> Vec<Option<PrimitiveConstant>> {
        values
            .iter()
            .map(|value| Some(PrimitiveConstant::I64(*value)))
            .collect()
    }

    #[test]
    fn wrapping_arithmetic_and_comparisons_are_exact() {
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64Add, &i64s(&[i64::MAX, 1]), &context()),
            ConstantEvaluation::Value(PrimitiveConstant::I64(i64::MIN))
        );
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64Lt, &i64s(&[-1, 0]), &context()),
            ConstantEvaluation::Value(PrimitiveConstant::Bool(true))
        );
    }

    #[test]
    fn exceptional_integer_semantics_are_explicit() {
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64Div, &i64s(&[1, 0]), &context()),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerDivisionByZero)
        );
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64Div, &i64s(&[i64::MIN, -1]), &context()),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::SignedDivisionOverflow)
        );
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64Mod, &i64s(&[i64::MIN, -1]), &context()),
            ConstantEvaluation::Value(PrimitiveConstant::I64(0))
        );
    }

    #[test]
    fn nonconstant_inputs_do_not_fold() {
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64Add,
                &[Some(PrimitiveConstant::I64(1)), None],
                &context()
            ),
            ConstantEvaluation::NotConstant
        );
    }

    #[test]
    fn checked_wrapping_and_saturating_identities_are_distinct() {
        let operands = i64s(&[i64::MAX, 1]);
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64AddChecked, &operands, &context()),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow)
        );
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64AddWrapping, &operands, &context()),
            ConstantEvaluation::Value(PrimitiveConstant::I64(i64::MIN))
        );
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64AddSaturating, &operands, &context()),
            ConstantEvaluation::Value(PrimitiveConstant::I64(i64::MAX))
        );
    }

    #[test]
    fn checked_boundaries_and_shift_counts_are_exact() {
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64SubChecked,
                &i64s(&[i64::MIN, 1]),
                &context()
            ),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow)
        );
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64MulChecked,
                &i64s(&[i64::MIN, -1]),
                &context()
            ),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow)
        );
        assert_eq!(
            evaluate_primitive_constant(PrimitiveId::I64NegChecked, &i64s(&[i64::MIN]), &context()),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerOverflow)
        );
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64NegSaturating,
                &i64s(&[i64::MIN]),
                &context()
            ),
            ConstantEvaluation::Value(PrimitiveConstant::I64(i64::MAX))
        );
        for count in [-1, 64] {
            assert_eq!(
                evaluate_primitive_constant(
                    PrimitiveId::I64ShiftLeftChecked,
                    &i64s(&[1, count]),
                    &context()
                ),
                ConstantEvaluation::KnownFailure(PrimitiveFailure::InvalidShiftCount)
            );
        }
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64ShiftRightChecked,
                &i64s(&[-8, 1]),
                &context()
            ),
            ConstantEvaluation::Value(PrimitiveConstant::I64(-4))
        );
    }
}
