use std::fmt;

/// Stable semantic identity for compiler primitives.
///
/// Source spellings are accepted only at the Surface/Cat boundary. Later
/// phases compare this identity and never rediscover primitive meaning from a
/// function name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PrimitiveId {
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
    I64Eq,
    I64Ne,
    I64Lt,
    I64Le,
    I64Gt,
    I64Ge,
    BoolAnd,
    BoolOr,
    BoolNot,
    /// Semantic identity of the privileged allocation-neutral Option traversal.
    /// It is evidence metadata and is never emitted as a scalar LIR primitive.
    OptionMap,
    /// Semantic identity of the exact language-level `Vector` map operation.
    /// Native lowering consumes its validated traversal contract.
    VectorMap,
}

impl PrimitiveId {
    pub const ALL: &'static [Self] = &[
        Self::I64AddChecked,
        Self::I64AddWrapping,
        Self::I64AddSaturating,
        Self::I64SubChecked,
        Self::I64SubWrapping,
        Self::I64SubSaturating,
        Self::I64MulChecked,
        Self::I64MulWrapping,
        Self::I64MulSaturating,
        Self::I64NegChecked,
        Self::I64NegWrapping,
        Self::I64NegSaturating,
        Self::I64DivChecked,
        Self::I64ModChecked,
        Self::I64ShiftLeftChecked,
        Self::I64ShiftRightChecked,
        Self::I64Eq,
        Self::I64Ne,
        Self::I64Lt,
        Self::I64Le,
        Self::I64Gt,
        Self::I64Ge,
        Self::BoolAnd,
        Self::BoolOr,
        Self::BoolNot,
        Self::OptionMap,
        Self::VectorMap,
    ];

    pub const fn semantic_arity(self) -> usize {
        match self {
            Self::I64NegChecked | Self::I64NegWrapping | Self::I64NegSaturating | Self::BoolNot => {
                1
            }
            Self::I64AddChecked
            | Self::I64AddWrapping
            | Self::I64AddSaturating
            | Self::I64SubChecked
            | Self::I64SubWrapping
            | Self::I64SubSaturating
            | Self::I64MulChecked
            | Self::I64MulWrapping
            | Self::I64MulSaturating
            | Self::I64DivChecked
            | Self::I64ModChecked
            | Self::I64ShiftLeftChecked
            | Self::I64ShiftRightChecked
            | Self::I64Eq
            | Self::I64Ne
            | Self::I64Lt
            | Self::I64Le
            | Self::I64Gt
            | Self::I64Ge
            | Self::BoolAnd
            | Self::BoolOr
            | Self::OptionMap
            | Self::VectorMap => 2,
        }
    }

    pub fn from_source_name(name: &str) -> Option<Self> {
        Some(match name {
            "add" | "add_checked" => Self::I64AddChecked,
            "add_wrapping" => Self::I64AddWrapping,
            "add_saturating" => Self::I64AddSaturating,
            "sub" | "sub_checked" => Self::I64SubChecked,
            "sub_wrapping" => Self::I64SubWrapping,
            "sub_saturating" => Self::I64SubSaturating,
            "mul" | "mul_checked" => Self::I64MulChecked,
            "mul_wrapping" => Self::I64MulWrapping,
            "mul_saturating" => Self::I64MulSaturating,
            "div" | "div_checked" => Self::I64DivChecked,
            "mod" | "mod_checked" => Self::I64ModChecked,
            "neg" | "neg_checked" => Self::I64NegChecked,
            "neg_wrapping" => Self::I64NegWrapping,
            "neg_saturating" => Self::I64NegSaturating,
            "shl" | "shl_checked" => Self::I64ShiftLeftChecked,
            "shr" | "shr_checked" => Self::I64ShiftRightChecked,
            "eq" => Self::I64Eq,
            "neq" => Self::I64Ne,
            "lt" => Self::I64Lt,
            "lte" => Self::I64Le,
            "gt" => Self::I64Gt,
            "gte" => Self::I64Ge,
            "and" => Self::BoolAnd,
            "or" => Self::BoolOr,
            "not" => Self::BoolNot,
            "option_map" => Self::OptionMap,
            "vector_map" => Self::VectorMap,
            _ => return None,
        })
    }

    pub const fn source_name(self) -> &'static str {
        match self {
            Self::I64AddChecked => "add_checked",
            Self::I64AddWrapping => "add_wrapping",
            Self::I64AddSaturating => "add_saturating",
            Self::I64SubChecked => "sub_checked",
            Self::I64SubWrapping => "sub_wrapping",
            Self::I64SubSaturating => "sub_saturating",
            Self::I64MulChecked => "mul_checked",
            Self::I64MulWrapping => "mul_wrapping",
            Self::I64MulSaturating => "mul_saturating",
            Self::I64NegChecked => "neg_checked",
            Self::I64NegWrapping => "neg_wrapping",
            Self::I64NegSaturating => "neg_saturating",
            Self::I64DivChecked => "div_checked",
            Self::I64ModChecked => "mod_checked",
            Self::I64ShiftLeftChecked => "shl_checked",
            Self::I64ShiftRightChecked => "shr_checked",
            Self::I64Eq => "eq",
            Self::I64Ne => "neq",
            Self::I64Lt => "lt",
            Self::I64Le => "lte",
            Self::I64Gt => "gt",
            Self::I64Ge => "gte",
            Self::BoolAnd => "and",
            Self::BoolOr => "or",
            Self::BoolNot => "not",
            Self::OptionMap => "option_map",
            Self::VectorMap => "vector_map",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_integer_spellings_are_injective_and_checked_by_default() {
        assert_eq!(
            PrimitiveId::from_source_name("add"),
            Some(PrimitiveId::I64AddChecked)
        );
        assert_eq!(
            PrimitiveId::from_source_name("add_wrapping"),
            Some(PrimitiveId::I64AddWrapping)
        );
        assert_eq!(
            PrimitiveId::from_source_name("add_saturating"),
            Some(PrimitiveId::I64AddSaturating)
        );
        assert_eq!(
            PrimitiveId::from_source_name("shl"),
            Some(PrimitiveId::I64ShiftLeftChecked)
        );
        for identity in [
            PrimitiveId::I64AddChecked,
            PrimitiveId::I64AddWrapping,
            PrimitiveId::I64AddSaturating,
            PrimitiveId::I64SubChecked,
            PrimitiveId::I64SubWrapping,
            PrimitiveId::I64SubSaturating,
            PrimitiveId::I64MulChecked,
            PrimitiveId::I64MulWrapping,
            PrimitiveId::I64MulSaturating,
            PrimitiveId::I64NegChecked,
            PrimitiveId::I64NegWrapping,
            PrimitiveId::I64NegSaturating,
            PrimitiveId::I64DivChecked,
            PrimitiveId::I64ModChecked,
            PrimitiveId::I64ShiftLeftChecked,
            PrimitiveId::I64ShiftRightChecked,
        ] {
            assert_eq!(
                PrimitiveId::from_source_name(identity.source_name()),
                Some(identity)
            );
        }
    }
}

impl fmt::Display for PrimitiveId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.source_name())
    }
}
