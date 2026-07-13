use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct AllocationPlan {
    pub strategies: HashMap<usize, AllocationStrategy>,
}

impl AllocationPlan {
    pub fn new() -> Self {
        Self {
            strategies: HashMap::new(),
        }
    }

    pub fn get_strategy(&self, _id: usize) -> Option<AllocationStrategy> {
        Some(AllocationStrategy::Heap)
    }
}

impl Default for AllocationPlan {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocationStrategy {
    Heap,
    Stack,
    Register,
    Arena,
}
