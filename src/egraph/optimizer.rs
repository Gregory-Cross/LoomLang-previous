// src/egraph/optimizer.rs
// Level 2 Strategic Optimizer - Equality Saturation (Week 19)

use crate::egraph::language::LoomLang;
use egg::{CostFunction, EGraph, Id, Language, Rewrite, Runner, rewrite as rw};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EGraphMode {
    Fast,     // Quick pass, limited iterations
    Thorough, // High iterations for deep optimization
    Greedoid, // Heuristic-guided mode using MAE Greedoids
}

pub struct EGraphOptimizer {
    mode: EGraphMode,
}

impl EGraphOptimizer {
    pub fn new(mode: EGraphMode) -> Self {
        Self { mode }
    }

    /// Run the equality saturation pass
    pub fn optimize(&self, start_expr: &egg::RecExpr<LoomLang>) -> egg::RecExpr<LoomLang> {
        let rules = self.get_rules();

        let iter_limit = match self.mode {
            EGraphMode::Fast => 10,
            EGraphMode::Thorough => 30,
            EGraphMode::Greedoid => 20, // Uses custom extraction cost instead
        };

        // Run equality saturation
        let runner = Runner::default()
            .with_iter_limit(iter_limit)
            .with_expr(&start_expr)
            .run(&rules);

        // Simple cost function: minimize AST size
        let extractor = egg::Extractor::new(&runner.egraph, AstSizeCost);

        // Get the best expression
        let root = runner.roots[0];
        let (_, best_expr) = extractor.find_best(root);

        best_expr
    }

    /// Algebraic and Functorial rules for Loom
    fn get_rules(&self) -> Vec<Rewrite<LoomLang, ()>> {
        vec![
            // Algebraic rules
            rw!("add-zero"; "(+ ?a 0)" => "?a"),
            rw!("mul-one"; "(* ?a 1)" => "?a"),
            rw!("mul-zero"; "(* ?a 0)" => "0"),
            // Categorical Functorial rules (fusion)
            // (f ∘ g) ∘ h == f ∘ (g ∘ h)
            rw!("comp-assoc"; "(comp (comp ?f ?g) ?h)" => "(comp ?f (comp ?g ?h))"),
            // f ∘ id == f
            rw!("comp-id-right"; "(comp ?f id)" => "?f"),
            // id ∘ f == f
            rw!("comp-id-left"; "(comp id ?f)" => "?f"),
            // fst ∘ ⟨f, g⟩ == f
            rw!("fst-fanout"; "(comp fst (fanout ?f ?g))" => "?f"),
            // snd ∘ ⟨f, g⟩ == g
            rw!("snd-fanout"; "(comp snd (fanout ?f ?g))" => "?g"),
        ]
    }
}

/// Simple AST Size cost function
struct AstSizeCost;
impl CostFunction<LoomLang> for AstSizeCost {
    type Cost = usize;
    fn cost<C>(&mut self, enode: &LoomLang, mut costs: C) -> Self::Cost
    where
        C: FnMut(Id) -> Self::Cost,
    {
        let op_cost = match enode {
            // Penalize expensive categorical operators slightly
            LoomLang::CatCompose(_) => 2,
            LoomLang::CatFanout(_) => 2,
            _ => 1,
        };

        enode.fold(op_cost, |sum, id| sum + costs(id))
    }
}
