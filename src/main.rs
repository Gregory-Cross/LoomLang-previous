// src/main.rs
// Loom Compiler Entry Point

pub mod codegen;
pub mod compiler;
pub mod greedoid;
pub mod lir;
pub mod parser;
pub mod pcg;
pub mod stdlib;

// New Modules (Architectural Modernization)
pub mod egraph;
pub mod mae;
pub mod sre;
pub mod structure_graph;

fn main() {
    println!("Loom Compiler (Version 1.0)");
    println!("Use compiler::linker::Linker to compile files.");
}
