use std::fmt;

/// Stable semantic identity for compiler primitives.
///
/// Source spellings are accepted only at the Surface/Cat boundary. Later
/// phases compare this identity and never rediscover primitive meaning from a
/// function name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PrimitiveId {
    I64Add,
    I64Sub,
    I64Mul,
    I64Div,
    I64Mod,
    I64Neg,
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
    pub fn from_source_name(name: &str) -> Option<Self> {
        Some(match name {
            "add" => Self::I64Add,
            "sub" => Self::I64Sub,
            "mul" => Self::I64Mul,
            "div" => Self::I64Div,
            "mod" => Self::I64Mod,
            "neg" => Self::I64Neg,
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
            Self::I64Add => "add",
            Self::I64Sub => "sub",
            Self::I64Mul => "mul",
            Self::I64Div => "div",
            Self::I64Mod => "mod",
            Self::I64Neg => "neg",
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

impl fmt::Display for PrimitiveId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.source_name())
    }
}
