// src/egraph/language.rs
// Level 2 Strategic Optimizer - E-Graph Language Definition (Week 19)

use egg::{Id, Symbol, define_language};
use std::str::FromStr;

define_language! {
    /// The Loom intermediate language for Equality Saturation.
    /// This includes categorical combinators, primitives, and recursion schemes.
    pub enum LoomLang {
        // Categorical Combinators (Phase 7.5 output)
        "id" = CatIdentity,
        "fst" = CatFst,
        "snd" = CatSnd,
        "unit" = CatUnit,
        "inl" = CatInl,
        "inr" = CatInr,
        "eval" = CatEval,

        // Unary/Binary categorical operators
        "comp" = CatCompose([Id; 2]),
        "fanout" = CatFanout([Id; 2]),
        "case" = CatCase([Id; 2]),
        "curry" = CatCurry(Id),
        "uncurry" = CatUncurry(Id),
        "fix" = CatFix(Id),

        // Constants and Primitives
        Num(i64),
        Symbol(Symbol),

        // Operations
        "+" = Add([Id; 2]),
        "-" = Sub([Id; 2]),
        "*" = Mul([Id; 2]),
        "/" = Div([Id; 2]),

        // Structure/Data
        "cons" = Cons([Id; 2]),
        "nil" = Nil,
    }
}
