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
mod release_source_architecture_tests {
    use std::path::Path;

    fn normalized(source: &str) -> String {
        source.replace("\r\n", "\n")
    }

    #[test]
    fn obsolete_release_surfaces_are_absent_and_current_authority_remains() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let public_surface = normalized(include_str!("lib.rs"));
        let public_production = public_surface.split_once("#[cfg(test)]").unwrap().0;
        for declaration in [
            "pub mod greedoid;",
            "pub mod mae;",
            "pub mod sre;",
            "pub mod stdlib;",
        ] {
            assert!(!public_production.contains(declaration));
        }

        let compiler_surface = normalized(include_str!("compiler/mod.rs"));
        assert!(!compiler_surface.contains("pub mod lifetime;"));
        assert!(!compiler_surface.contains("pub mod lifetime_verifier;"));
        assert!(compiler_surface.contains("pub mod certified_matroid;"));
        assert!(compiler_surface.contains("pub mod laminar_matroid;"));
        assert!(compiler_surface.contains("pub mod matroid_budget;"));
        assert!(compiler_surface.contains("pub mod laminar_budget;"));

        let codegen_surface = normalized(include_str!("codegen/mod.rs"));
        assert!(codegen_surface.contains("pub mod native_jit;"));
        assert!(codegen_surface.contains("pub mod aot_backend;"));
        for obsolete in [
            "categorical_backend",
            "cranelift_backend",
            "cranelift_codegen_state",
            "stdlib_ffi",
            "pub enum LoomOption",
            "pub extern \"C\" fn loom_range",
        ] {
            assert!(!codegen_surface.contains(obsolete));
        }

        let aot = normalized(include_str!("codegen/aot_backend.rs"));
        assert!(aot.contains("HistoricalRecoveryRequired"));
        assert!(
            !aot.split_once("#[cfg(test)]")
                .unwrap()
                .0
                .contains("native_jit")
        );

        for removed in [
            "src/greedoid/mod.rs",
            "src/mae/mod.rs",
            "src/sre/mod.rs",
            "src/stdlib/mod.rs",
            "src/codegen/categorical_backend.rs",
            "src/codegen/cranelift_backend.rs",
            "src/codegen/cranelift_codegen_state.rs",
            "src/codegen/stdlib_ffi.rs",
            "src/compiler/lifetime.rs",
            "src/compiler/lifetime_verifier.rs",
            "loom_runtime/src/lib.rs",
        ] {
            assert!(
                !manifest.join(removed).exists(),
                "obsolete source survived: {removed}"
            );
        }
    }
}

#[cfg(all(test, loom_c4_m2_link))]
mod c4_m2_allocator_probe;
