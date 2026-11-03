//! Test-only release-source architecture guard.
//! All of lib.rs, including its fixed cfg(test) module hook, is pinned verbatim.
//! Any lib.rs edit requires review of the forbidden module list and a pin update.
//! This file's ordinary test-body edits do not change the lib.rs pin. No source
//! range is removed or inferred from markers, braces, cfg attributes or syntax.
use std::path::Path;

const PINNED_LIB: &str = r#"// src/main.rs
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
"#;

const PIN_REVIEW_MESSAGE: &str =
    "lib.rs changed: review the forbidden module list and update the full-file pin";

fn normalized(source: &str) -> String {
    source.replace("\r\n", "\n")
}

/// Compare every raw byte of lib.rs. The separate test file is outside this pin;
/// any lib.rs difference requires review of the forbidden list and a pin update.
fn assert_lib_pin(source: &str) {
    assert_eq!(source, PINNED_LIB, "{PIN_REVIEW_MESSAGE}");
}

fn assert_pin_rejected(source: &str) {
    let failure = std::panic::catch_unwind(|| assert_lib_pin(source))
        .expect_err("changed lib.rs text must fail the pin");
    let message = failure
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| failure.downcast_ref::<&str>().copied())
        .expect("pin failure must provide a review message");
    assert!(message.contains(PIN_REVIEW_MESSAGE), "{message}");
}

#[test]
fn production_pin_rejects_inserted_forbidden_modules() {
    let source = include_str!("lib.rs");
    for name in ["greedoid", "mae", "sre", "stdlib"] {
        let insertion = format!("pub mod compiler;\npub mod {name};\n");
        let changed = source.replacen("pub mod compiler;\n", &insertion, 1);
        assert_ne!(changed, source, "control must insert its declaration");
        assert_pin_rejected(&changed);
    }
}

#[test]
fn production_pin_rejects_other_outside_edits() {
    let source = include_str!("lib.rs");
    for changed in [
        source.replacen("pub mod parser;", "pub(crate) mod parser;", 1),
        source.replacen(
            "// Loom Compiler Entry Point",
            "// Edited production comment",
            1,
        ),
        format!("{source}pub mod other {{}}\n"),
        format!("// An inserted leading comment.\n{source}"),
        source.replace('\n', "\r\n"),
    ] {
        assert_ne!(changed, source, "control must change lib.rs text");
        assert_pin_rejected(&changed);
    }
}

#[test]
fn production_pin_rejects_early_brace_specimens() {
    let source = include_str!("lib.rs");
    let hook = "#[cfg(test)]\nmod release_source_architecture_tests;\n";
    for name in ["greedoid", "mae", "sre", "stdlib"] {
        // M0098's exact inserted payload; this is a string-only edit, not Rust
        // compiled as a mutant. No marker attachment is consulted by the pin.
        let payload = format!("}}\npub mod {name} {{}}\nmod marker_carrier {{\n");
        let changed = source.replacen(hook, &format!("{hook}{payload}"), 1);
        assert_ne!(
            changed, source,
            "control must insert the early-brace payload"
        );
        assert_pin_rejected(&changed);
    }
}

#[test]
fn production_pin_allows_an_edit_inside_the_removed_module() {
    // The legacy control name is retained; the module now has its own file.
    // Test-file edit control sentinel.
    let files = [
        include_str!("lib.rs").to_owned(),
        include_str!("release_source_architecture_tests.rs").to_owned(),
    ];
    let mut changed = files.clone();
    changed[1] = changed[1].replacen(
        "// Test-file edit control sentinel.",
        "// Updated test-file edit control sentinel.",
        1,
    );
    assert_ne!(
        changed[1], files[1],
        "control must edit the separate test file"
    );
    assert_eq!(changed[0], files[0], "control edits only the test file");
    assert_lib_pin(&changed[0]);
}

#[test]
fn obsolete_release_surfaces_are_absent_and_current_authority_remains() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert_lib_pin(include_str!("lib.rs"));
    for declaration in [
        "pub mod greedoid;",
        "pub mod mae;",
        "pub mod sre;",
        "pub mod stdlib;",
    ] {
        assert!(!PINNED_LIB.lines().any(|line| line.trim() == declaration));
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
        "src/greedoid.rs",
        "src/mae/mod.rs",
        "src/mae.rs",
        "src/sre/mod.rs",
        "src/sre.rs",
        "src/stdlib/mod.rs",
        "src/stdlib.rs",
        "src/codegen/categorical_backend.rs",
        "src/codegen/categorical_backend/mod.rs",
        "src/codegen/cranelift_backend.rs",
        "src/codegen/cranelift_backend/mod.rs",
        "src/codegen/cranelift_codegen_state.rs",
        "src/codegen/cranelift_codegen_state/mod.rs",
        "src/codegen/stdlib_ffi.rs",
        "src/codegen/stdlib_ffi/mod.rs",
        "src/compiler/lifetime.rs",
        "src/compiler/lifetime/mod.rs",
        "src/compiler/lifetime_verifier.rs",
        "src/compiler/lifetime_verifier/mod.rs",
        "loom_runtime/src/lib.rs",
    ] {
        assert!(
            !manifest.join(removed).exists(),
            "obsolete source survived: {removed}"
        );
    }
}
