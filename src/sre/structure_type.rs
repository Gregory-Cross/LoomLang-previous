// src/sre/structure_type.rs
// Phase 09: Structural Representation Engine (SRE)

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum StructureCategory {
    Algebraic, // Monoids, Groups
    Metric,    // Distance functions, Norms
    Graph,     // Adjacency, Trees
    Topology,  // Open sets, Continuous mappings
    Measure,   // Probability, Integrals
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StructureType {
    pub category: StructureCategory,
    pub name: String,
    pub axioms: Vec<String>, // List of properties expected
}

impl StructureType {
    pub fn new(category: StructureCategory, name: &str) -> Self {
        Self {
            category,
            name: name.to_string(),
            axioms: Vec::new(),
        }
    }

    pub fn add_axiom(&mut self, axiom: &str) {
        self.axioms.push(axiom.to_string());
    }
}
