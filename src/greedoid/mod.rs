// src/greedoid/mod.rs
// Greedoid Module - Mathematical optimization structures
//
// This module implements greedoids and matroids for the Two-Level Optimizer.
// See greedoid_matroid_notes.md for mathematical foundations.
//
// Hierarchy:
//   Greedoid (general, order-sensitive, O(n²))
//     ├── Matroid (hereditary, order-invariant, O(n log n))
//     └── Antimatroid (unique basis, union-closed)

pub mod greedoid;
pub mod matroid;
pub mod transformation_greedoid;

pub use greedoid::{Antimatroid, Greedoid};
pub use matroid::{Matroid, PartitionMatroid};
// pub use transformation_greedoid::TransformationSequenceGreedoid;
