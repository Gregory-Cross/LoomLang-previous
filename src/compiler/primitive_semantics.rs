use crate::compiler::target_layout::TargetLayoutFingerprint;
use crate::pcg::primitive::PrimitiveId;

/// Test-only conformance inputs and an independent wide-integer oracle.
/// This is not a second production semantics authority.
#[cfg(test)]
pub(crate) mod w0d_cases {
    use super::{PrimitiveFailure, PrimitiveId};
    use PrimitiveId::*;

    pub const IDENTITIES: [PrimitiveId; 16] = [
        I64AddChecked,
        I64AddWrapping,
        I64AddSaturating,
        I64SubChecked,
        I64SubWrapping,
        I64SubSaturating,
        I64MulChecked,
        I64MulWrapping,
        I64MulSaturating,
        I64NegChecked,
        I64NegWrapping,
        I64NegSaturating,
        I64DivChecked,
        I64ModChecked,
        I64ShiftLeftChecked,
        I64ShiftRightChecked,
    ];
    pub const VALUES: [i64; 5] = [i64::MIN, -1, 0, 1, i64::MAX];

    #[derive(Debug)]
    pub struct Case {
        pub inputs: Vec<i64>,
        pub expected: Result<i64, PrimitiveFailure>,
    }

    pub fn cases(primitive: PrimitiveId) -> Vec<Case> {
        let mut result = Vec::new();
        for lhs in VALUES {
            if primitive.semantic_arity() == 1 {
                result.push(Case {
                    inputs: vec![lhs],
                    expected: oracle(primitive, lhs, 0),
                });
            } else {
                let rhs_values: &[i64] =
                    if matches!(primitive, I64ShiftLeftChecked | I64ShiftRightChecked) {
                        &[-1, 0, 1, 63, 64]
                    } else {
                        &VALUES
                    };
                for &rhs in rhs_values {
                    result.push(Case {
                        inputs: vec![lhs, rhs],
                        expected: oracle(primitive, lhs, rhs),
                    });
                }
            }
        }
        result
    }

    fn oracle(primitive: PrimitiveId, lhs: i64, rhs: i64) -> Result<i64, PrimitiveFailure> {
        let a = i128::from(lhs);
        let b = i128::from(rhs);
        let mathematical = match primitive {
            I64AddChecked | I64AddWrapping | I64AddSaturating => a + b,
            I64SubChecked | I64SubWrapping | I64SubSaturating => a - b,
            I64MulChecked | I64MulWrapping | I64MulSaturating => a * b,
            I64NegChecked | I64NegWrapping | I64NegSaturating => -a,
            I64DivChecked | I64ModChecked => {
                if b == 0 {
                    return Err(PrimitiveFailure::IntegerDivisionByZero);
                }
                if primitive == I64DivChecked {
                    if lhs == i64::MIN && rhs == -1 {
                        return Err(PrimitiveFailure::SignedDivisionOverflow);
                    }
                    a / b
                } else {
                    a % b
                }
            }
            I64ShiftLeftChecked | I64ShiftRightChecked => {
                if !(0..64).contains(&rhs) {
                    return Err(PrimitiveFailure::InvalidShiftCount);
                }
                return Ok(if primitive == I64ShiftLeftChecked {
                    (a * (1_i128 << rhs)) as i64
                } else {
                    (a >> rhs) as i64
                });
            }
            _ => panic!("not a W0-D integer identity"),
        };
        match primitive {
            I64AddWrapping | I64SubWrapping | I64MulWrapping | I64NegWrapping => {
                Ok(mathematical as i64)
            }
            I64AddSaturating | I64SubSaturating | I64MulSaturating | I64NegSaturating => {
                Ok(mathematical.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64)
            }
            _ => i64::try_from(mathematical).map_err(|_| PrimitiveFailure::IntegerOverflow),
        }
    }

    #[test]
    fn w0d_matrix_covers_sixteen_identities_and_required_boundaries() {
        let unique = IDENTITIES.iter().collect::<std::collections::HashSet<_>>();
        assert_eq!(unique.len(), 16);
        assert_eq!(
            IDENTITIES.iter().map(|p| cases(*p).len()).sum::<usize>(),
            340
        );
        for primitive in IDENTITIES {
            let rows = cases(primitive);
            for value in VALUES {
                assert!(rows.iter().any(|r| r.inputs[0] == value));
            }
            if matches!(primitive, I64ShiftLeftChecked | I64ShiftRightChecked) {
                for count in [-1, 0, 63, 64] {
                    assert!(rows.iter().any(|r| r.inputs[1] == count));
                }
            }
        }
    }
}

/// Versioned primitive meaning attached to target-signed artifacts.
///
/// Checked public defaults and explicit fixed-width integer families are part
/// of target identity so artifacts cannot be reinterpreted under another
/// primitive contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimitiveSemanticsIdentity {
    CheckedDefaultExplicitIntegerFamiliesV2,
    #[cfg(test)]
    SyntheticCheckedI64V1,
}

impl PrimitiveSemanticsIdentity {
    pub fn current_profile() -> Self {
        Self::CheckedDefaultExplicitIntegerFamiliesV2
    }

    pub(crate) fn encode_canonical(self, destination: &mut Vec<u8>) {
        destination.extend_from_slice(b"LOOM_PRIMITIVE_SEMANTICS_V2");
        destination.extend_from_slice(
            &match self {
                Self::CheckedDefaultExplicitIntegerFamiliesV2 => 2_u32,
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
    ExactI64,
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
        IntegerSemantics::ExactI64 => evaluate_explicit_i64(primitive, &operands),
    }
}

/// Already materialized finite operands: no operand collection or heap access.
/// The same private arithmetic core defines this and ordinary evaluation.
/// Prepared callers must account their own operand holder before entry.
pub(crate) fn evaluate_materialized_primitive_constant(
    primitive: PrimitiveId,
    operands: &[PrimitiveConstant],
    context: &PrimitiveEvaluationContext,
) -> ConstantEvaluation {
    match context.integer_semantics {
        IntegerSemantics::ExactI64 => evaluate_explicit_i64(primitive, operands),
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
        I64AddWrapping => binary_i64()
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
        I64SubWrapping => binary_i64()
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
        I64MulWrapping => binary_i64()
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
        I64NegWrapping => unary_i64()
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
        I64DivChecked => match binary_i64() {
            Some((_, 0)) => KnownFailure(IntegerDivisionByZero),
            Some((i64::MIN, -1)) => KnownFailure(SignedDivisionOverflow),
            Some((left, right)) => Value(I64(left / right)),
            None => Unsupported,
        },
        I64ModChecked => match binary_i64() {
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
            integer_semantics: IntegerSemantics::ExactI64,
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
            evaluate_primitive_constant(
                PrimitiveId::I64AddWrapping,
                &i64s(&[i64::MAX, 1]),
                &context(),
            ),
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
            evaluate_primitive_constant(PrimitiveId::I64DivChecked, &i64s(&[1, 0]), &context(),),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::IntegerDivisionByZero)
        );
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64DivChecked,
                &i64s(&[i64::MIN, -1]),
                &context(),
            ),
            ConstantEvaluation::KnownFailure(PrimitiveFailure::SignedDivisionOverflow)
        );
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64ModChecked,
                &i64s(&[i64::MIN, -1]),
                &context(),
            ),
            ConstantEvaluation::Value(PrimitiveConstant::I64(0))
        );
    }

    #[test]
    fn nonconstant_inputs_do_not_fold() {
        assert_eq!(
            evaluate_primitive_constant(
                PrimitiveId::I64AddWrapping,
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
