// src/main.rs
// Loom Compiler Entry Point

#[cfg(test)]
extern crate self as Loom;

pub mod codegen;
pub mod compiler;
pub mod lir;
pub mod parser;
pub mod pcg;

// New Modules (Architectural Modernization)
pub mod egraph;
pub mod structure_graph;

#[cfg(feature = "loomlab-representation-pilot")]
pub mod loomlab;

#[cfg(test)]
mod release_source_architecture_tests;

#[cfg(all(test, loom_c4_m2_link))]
mod c4_m2_allocator_probe;
