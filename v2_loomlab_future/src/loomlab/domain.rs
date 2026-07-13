use std::collections::HashMap;
use std::hash::Hash;

/// The three states of an element in the combinatorial search space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ElementState {
    /// Element is currently selected in the partial solution.
    Selected,
    /// Element is unselected but available for consideration.
    #[default]
    Unselected,
    /// Element is permanently pruned/removed from consideration.
    Removed,
}

/// Represents a single decision made during the search process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision<E> {
    pub element: E,
    pub is_selected: bool,
    pub level: u32,
}

/// The state of the combinatorial search at a given point in time.
#[derive(Debug, Clone)]
pub struct EdgeState<E: Clone + Eq + Hash> {
    pub states: HashMap<E, ElementState>,
    pub decision_level: u32,
    pub trail: Vec<Decision<E>>,
    /// Placeholder for Sheaf Laplacian (L_F) topological energy proxy.
    /// If energy == 0, we have a global section (valid global solution).
    pub energy: f64,
}

impl<E: Clone + Eq + Hash> EdgeState<E> {
    pub fn new() -> Self {
        Self {
            states: HashMap::new(),
            decision_level: 0,
            trail: Vec::new(),
            energy: 0.0,
        }
    }
}

/// Result of constraint propagation.
#[derive(Debug, Clone)]
pub enum PropagationResult<E> {
    /// Propagation succeeded without conflicts.
    Ok,
    /// Propagation reached a conflict.
    Conflict(E),
}

/// Represents a conflict clause learned during search.
#[derive(Debug, Clone)]
pub struct ConflictClause<E> {
    pub elements: Vec<E>,
}

/// The foundational boundary trait uniting all optimization domains (TSP, SAT, Tactic Scheduling).
pub trait OptimizationDomain: Clone + Send + Sync {
    type Element: Clone + Eq + Hash + Send + Sync;
    type Constraint: Clone + Send + Sync;
    type Solution: Clone + Send + Sync;

    // Core operations
    fn elements(&self) -> Vec<Self::Element>;
    fn constraints(&self) -> Vec<Self::Constraint>;
    fn is_feasible(&self, selection: &[Self::Element]) -> bool;
    fn evaluate(&self, solution: &Self::Solution) -> f64;

    // State management
    fn initial_state(&self) -> EdgeState<Self::Element>;
    fn apply_decision(
        &self,
        state: &EdgeState<Self::Element>,
        element: &Self::Element,
        selected: bool,
    ) -> EdgeState<Self::Element>;

    // Propagation (constraint-specific)
    fn propagate(&self, state: &EdgeState<Self::Element>) -> PropagationResult<Self::Element>;

    // Conflict analysis
    fn analyze_conflict(&self, state: &EdgeState<Self::Element>) -> ConflictClause<Self::Element>;
}
