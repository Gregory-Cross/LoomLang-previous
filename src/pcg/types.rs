use std::path::PathBuf;

/// Position in source file
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Position {
    pub line: usize,
    pub column: usize,
    pub offset: usize,
}

/// Span in source file - preserves full line/column information for diagnostics
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
pub struct Span {
    pub start: Position,
    pub end: Position,
    #[serde(skip)]
    pub file: Option<PathBuf>,
}

impl Span {
    pub fn new(start_offset: usize, end_offset: usize) -> Self {
        Self {
            start: Position {
                line: 0,
                column: 0,
                offset: start_offset,
            },
            end: Position {
                line: 0,
                column: 0,
                offset: end_offset,
            },
            file: None,
        }
    }

    pub fn from_positions(start: Position, end: Position) -> Self {
        Self {
            start,
            end,
            file: None,
        }
    }

    pub fn with_file(mut self, file: PathBuf) -> Self {
        self.file = Some(file);
        self
    }

    pub fn format_location(&self) -> String {
        let file_name = self
            .file
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");
        format!("{}:{}:{}", file_name, self.start.line, self.start.column)
    }

    pub fn merge(self, other: Span) -> Span {
        Span {
            start: if self.start.offset < other.start.offset {
                self.start
            } else {
                other.start
            },
            end: if self.end.offset > other.end.offset {
                self.end
            } else {
                other.end
            },
            file: self.file.or(other.file),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DelimiterPair {
    Paren,   // ()
    Brace,   // {}
    Bracket, // []
    Angle,   // <>
}

/// High-Level Representation (HIR) intrinsics
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Intrinsic {
    // Arithmetic
    AddChecked,
    AddWrapping,
    AddSaturating,
    SubChecked,
    SubWrapping,
    SubSaturating,
    MulChecked,
    MulWrapping,
    MulSaturating,
    NegChecked,
    NegWrapping,
    NegSaturating,
    DivChecked,
    ModChecked,
    ShiftLeftChecked,
    ShiftRightChecked,
    // Comparison
    Eq,
    Neq,
    Lt,
    Lte,
    Gt,
    Gte,
    // Boolean
    And,
    Or,
    Not,
    // Tuple/Struct Memory
    TupleNew,
    TupleGet,
    TupleSet,
    // Variants
    IsVariant,
    GetField,
    // Trap/panic operation
    Panic,
    // Debug/Effect
    Print,
    // Sum Types
    Inl,
    Inr,
    /// Resolved private identity, legal only before the ordinary source gate.
    /// Appended so all existing Intrinsic serde variant positions remain fixed.
    PrivateP0(crate::pcg::private_p0_s1::PrivateP0BindingIdentity),
}

/// Low-Level Representation (LIR) operations for Cranelift compilation
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum LIROp {
    Load { offset: usize, size: usize },
    Store { offset: usize, size: usize },
    IAddWrapping,
    ISubWrapping,
    IMulWrapping,
    IDivChecked,
    IModChecked,
    IEq,
    INeq,
    ILt,
    ILte,
    IGt,
    IGte,
}

/// Escape analysis result for lambdas
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum EscapeAnalysis {
    #[default]
    NotAnalyzed,
    NoEscape,
    EscapesToCall,
    FullEscape,
}

/// Helper: Check if a string represents a literal value
pub fn is_literal_str(name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    if name == "true" || name == "false" {
        return true;
    }
    if name.starts_with("\x00STR:") {
        return true;
    }
    if name.starts_with('"') && name.ends_with('"') {
        return true;
    }
    if name.starts_with("0x") || name.starts_with("0X") {
        return name[2..].chars().all(|c| c.is_ascii_hexdigit());
    }
    if name.starts_with("0b") || name.starts_with("0B") {
        return name[2..].chars().all(|c| c == '0' || c == '1');
    }
    if name.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    if name.len() > 1 && name.chars().all(|c| c.is_ascii_hexdigit()) {
        return true;
    }
    false
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PatternKind {
    Literal(String),
    Wildcard,
    Variable(String),
    Constructor { name: String, args: Vec<usize> },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum TypeId {
    Int,
    Bool,
    String,
    Unit,
    Concrete(crate::pcg::ids::StructureId),
    Generic(crate::pcg::ids::StructureId, Vec<TypeId>),
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ConcreteField {
    pub name: String,
    pub offset: usize,
    pub size: usize,
    pub field_type: TypeId,
    pub node: usize,
}
