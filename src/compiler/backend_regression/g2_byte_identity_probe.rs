//! G2 byte-identity gate (cards claude-c/0015 and 0016), production-route half.
//!
//! TEST-ONLY. `backend_regression` is compiled only under `cfg(test)`, and the
//! single test here is `#[ignore]`d.
//!
//! Source paths enter canonical identity (the linker canonicalizes the
//! physical path, and legacy definition identities frame the span file), so
//! both gate runs must read the *same physical input*. The writer prepares one
//! input directory once (`LOOM_G2_PREPARE=1 LOOM_G2_INPUT=<dir>`), then runs
//! the gate before and after the shared-binding change with the same
//! `LOOM_G2_INPUT` and a fresh empty `LOOM_G2_PIPELINE_OUT` each time. Every
//! printed `G2_PROBE`/`G2_INPUT` line, and every written file, must be
//! identical between the two runs. The flat subjects must reach EffectAudited
//! with non-empty published bytes, so an empty comparison cannot pass.

use crate::compiler::linker::Linker;
use crate::compiler::pipeline::{CompilationSession, CompilerPipeline, CompilerPipelineError};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const MANIFEST: &str = "G2_INPUT_MANIFEST.txt";

/// The committed demo fixtures, in the sorted order EXP-65536-01 used for its
/// realistic shape. They are copied into the bound input directory.
const DEMO_FIXTURES: [&str; 11] = [
    "tests/fixtures/demo/01_curried_failure_cleanup.loom",
    "tests/fixtures/demo/01_curried_failure_cleanup_control.loom",
    "tests/fixtures/demo/02_whole_product_publication.loom",
    "tests/fixtures/demo/03_shared_closure_graph.loom",
    "tests/fixtures/demo/04_editable_mixed_recursion.loom",
    "tests/fixtures/demo/05_editable_factorial.loom",
    "tests/fixtures/demo/06_carpet.loom",
    "tests/fixtures/demo/07_reassociation_left.loom",
    "tests/fixtures/demo/07_reassociation_right.loom",
    "tests/fixtures/demo/08_hoist_guarded.loom",
    "tests/fixtures/demo/08_hoist_hoisted.loom",
];

/// Subjects that must publish EffectAudited with non-empty identity and
/// manifest bytes (CAP-ATTRIB-01 observed flat-100 publish; 1 and 10 are smaller).
const REQUIRED_PUBLISHED: [&str; 3] = ["flat-1", "flat-10", "flat-100"];

fn repository_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// The LoomRegression/Main manifest of guarded_match_tests.rs and demo_runner.rs.
fn source_context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap()
}

/// EXP-65536-01 `flat_source`: `count` tiny independent definitions.
fn flat_source(count: usize) -> String {
    (0..count)
        .map(|index| format!("fn{{f{index}, {{x}}, add{{x, {index}}}}}\n"))
        .collect()
}

fn is_identifier_start(character: char) -> bool {
    character.is_ascii_alphabetic() || character == '_'
}

fn is_identifier_continue(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}

/// The names that EXP-65536-01's `fn\{\s*([A-Za-z_][A-Za-z0-9_]*)\s*,` finds.
fn defined_names(text: &str) -> BTreeSet<String> {
    let characters = text.chars().collect::<Vec<_>>();
    let mut names = BTreeSet::new();
    let mut index = 0;
    while index + 3 <= characters.len() {
        if characters[index..index + 3] != ['f', 'n', '{'] {
            index += 1;
            continue;
        }
        let mut cursor = index + 3;
        while cursor < characters.len() && characters[cursor].is_whitespace() {
            cursor += 1;
        }
        if cursor >= characters.len() || !is_identifier_start(characters[cursor]) {
            index += 1;
            continue;
        }
        let start = cursor;
        while cursor < characters.len() && is_identifier_continue(characters[cursor]) {
            cursor += 1;
        }
        let name = characters[start..cursor].iter().collect::<String>();
        while cursor < characters.len() && characters[cursor].is_whitespace() {
            cursor += 1;
        }
        if cursor < characters.len() && characters[cursor] == ',' {
            names.insert(name);
            index = cursor + 1;
        } else {
            index += 1;
        }
    }
    names
}

/// EXP-65536-01 `real_source`: `copies` renamed copies of every demo fixture;
/// each defined name gets the suffix `_c<copy>f<file>`.
fn realistic_source(texts: &[String], copies: usize) -> String {
    let mut source = String::new();
    for copy in 0..copies {
        for (file, text) in texts.iter().enumerate() {
            let names = defined_names(text);
            let suffix = format!("_c{copy}f{file}");
            let mut renamed = String::with_capacity(text.len());
            let mut characters = text.chars().peekable();
            while let Some(character) = characters.next() {
                if !is_identifier_start(character) {
                    renamed.push(character);
                    continue;
                }
                let mut identifier = String::from(character);
                while let Some(next) = characters.peek().copied() {
                    if !is_identifier_continue(next) {
                        break;
                    }
                    identifier.push(next);
                    characters.next();
                }
                renamed.push_str(&identifier);
                if names.contains(&identifier) {
                    renamed.push_str(&suffix);
                }
            }
            if !renamed.ends_with('\n') {
                renamed.push('\n');
            }
            source.push_str(&renamed);
        }
    }
    source
}

fn fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn environment_directory(variable: &str) -> PathBuf {
    let directory = PathBuf::from(
        std::env::var_os(variable)
            .unwrap_or_else(|| panic!("set {variable} to an existing directory")),
    );
    // Used exactly as given: both gate runs must pass the same path string.
    assert!(
        directory.is_dir(),
        "{variable} must name an existing directory"
    );
    directory
}

fn assert_empty(directory: &Path, variable: &str) {
    assert!(
        std::fs::read_dir(directory).unwrap().next().is_none(),
        "{variable} must be empty, so no stale file can survive"
    );
}

/// Writes the 15 subject sources and the manifest into the empty input directory.
fn prepare_input(input: &Path) {
    assert_empty(input, "LOOM_G2_INPUT");
    let demo = DEMO_FIXTURES
        .iter()
        .map(|path| std::fs::read_to_string(repository_path(path)).unwrap())
        .collect::<Vec<_>>();
    let mut subjects = DEMO_FIXTURES
        .iter()
        .zip(demo.iter())
        .map(|(path, text)| {
            let stem = Path::new(path).file_stem().unwrap().to_string_lossy();
            (format!("demo-{stem}"), text.clone())
        })
        .collect::<Vec<_>>();
    subjects.push(("flat-1".into(), flat_source(1)));
    subjects.push(("flat-10".into(), flat_source(10)));
    subjects.push(("flat-100".into(), flat_source(100)));
    subjects.push(("real-K1".into(), realistic_source(&demo, 1)));
    let mut manifest = String::new();
    for (label, text) in subjects {
        let file = format!("{label}.loom");
        std::fs::write(input.join(&file), text.as_bytes()).unwrap();
        manifest.push_str(&format!(
            "{label}\t{file}\t{}\t{:016x}\n",
            text.len(),
            fnv64(text.as_bytes())
        ));
    }
    std::fs::write(input.join(MANIFEST), manifest).unwrap();
}

/// Reads the bound input: every listed file must match its recorded length and
/// digest, and the directory must hold nothing else.
fn bound_input(input: &Path) -> (Vec<(String, PathBuf)>, u64) {
    let manifest = std::fs::read(input.join(MANIFEST)).unwrap_or_else(|error| {
        panic!("LOOM_G2_INPUT has no {MANIFEST} ({error}); prepare it first")
    });
    let mut subjects = Vec::new();
    let mut expected = BTreeSet::from([MANIFEST.to_string()]);
    for line in String::from_utf8(manifest.clone()).unwrap().lines() {
        let fields = line.split('\t').collect::<Vec<_>>();
        assert_eq!(fields.len(), 4, "malformed manifest line {line:?}");
        let path = input.join(fields[1]);
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(bytes.len().to_string(), fields[2], "{} length", fields[1]);
        assert_eq!(
            format!("{:016x}", fnv64(&bytes)),
            fields[3],
            "{} digest",
            fields[1]
        );
        expected.insert(fields[1].to_string());
        subjects.push((fields[0].to_string(), path));
    }
    let present = std::fs::read_dir(input)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        present, expected,
        "LOOM_G2_INPUT holds exactly the manifest's files"
    );
    assert_eq!(subjects.len(), DEMO_FIXTURES.len() + 4, "subject count");
    (subjects, fnv64(&manifest))
}

/// One subject: the published bytes, or the refusal text. Returns the line and
/// whether EffectAudited was reached with non-empty published bytes.
fn observe(label: &str, path: &Path, out: &Path) -> (String, bool) {
    let mut line = format!("G2_PROBE label={label}");
    let entry = path.to_str().expect("UTF-8 probe path");
    let program =
        match Linker::new().link_unclassified_with_source_identity(entry, source_context()) {
            Ok(program) => program,
            Err(error) => {
                line.push_str(&format!(" outcome=front-end-refused error={error:#}"));
                return (line, false);
            }
        };
    independently_validate_module_source_authority(program.module()).unwrap();
    line.push_str(&format!(
        " definitions={} mono_nodes={}",
        program.module().definitions.len(),
        program.module().graph.nodes.len()
    ));
    let session = CompilationSession::host_default();
    let published = match CompilerPipeline::new(&session).lower_to_lir(program) {
        Ok(_) => panic!("production published LIR before UsageLinearity; stop and report"),
        Err(CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited }) => {
            let identity = effect_audited.program_identity_bytes();
            let manifest = effect_audited.evidence_manifest_bytes();
            line.push_str(&format!(
                " outcome=effect-audited program_identity_len={} program_identity_fnv={:016x} \
                 evidence_manifest_len={} evidence_manifest_fnv={:016x} components={} bindings={} \
                 final_records={} readiness={:?} aggregate_work={}",
                identity.len(),
                fnv64(identity),
                manifest.len(),
                fnv64(manifest),
                effect_audited.completed_component_count(),
                effect_audited.definition_binding_count(),
                effect_audited.final_record_count(),
                effect_audited.readiness_counts(),
                effect_audited.aggregate_work(),
            ));
            std::fs::write(
                out.join(format!("pipeline.{label}.program-identity.bin")),
                identity,
            )
            .unwrap();
            std::fs::write(
                out.join(format!("pipeline.{label}.evidence-manifest.bin")),
                manifest,
            )
            .unwrap();
            !identity.is_empty() && !manifest.is_empty()
        }
        Err(error) => {
            line.push_str(&format!(
                " outcome=refused stage={:?} error={error}",
                error.stage()
            ));
            let mut source = std::error::Error::source(&error);
            while let Some(cause) = source {
                line.push_str(&format!(" | cause: {cause}"));
                source = cause.source();
            }
            false
        }
    };
    (line, published)
}

/// Subjects: every demo fixture, flat 1/10/100 and realistic K=1. Flat 100
/// needs about 4 GB before the shared-binding change (CAP-ATTRIB-01).
#[test]
#[ignore = "G2 byte-identity gate; run explicitly with --nocapture, LOOM_G2_INPUT and LOOM_G2_PIPELINE_OUT"]
fn g2_pipeline_identity_probe() {
    let input = environment_directory("LOOM_G2_INPUT");
    if std::env::var_os("LOOM_G2_PREPARE").is_some() {
        prepare_input(&input);
        println!("\nG2_INPUT prepared {}", input.display());
        return;
    }
    let (subjects, manifest_digest) = bound_input(&input);
    let out = environment_directory("LOOM_G2_PIPELINE_OUT");
    assert_empty(&out, "LOOM_G2_PIPELINE_OUT");
    let mut inventory = format!(
        "G2_INPUT path={} manifest_fnv={manifest_digest:016x} subjects={}\n",
        input.display(),
        subjects.len()
    );
    println!("\n{}", inventory.trim_end());
    let mut published = BTreeSet::new();
    for (label, path) in subjects {
        let directory = out.clone();
        let worker_label = label.clone();
        // One large-stack worker per subject, as CAP-ATTRIB-01 and EXP-65536-01.
        let (line, reached) = std::thread::Builder::new()
            .name(format!("g2-probe-{label}"))
            .stack_size(256 * 1024 * 1024)
            .spawn(move || observe(&worker_label, &path, &directory))
            .unwrap()
            .join()
            .unwrap();
        println!("{line}");
        inventory.push_str(&line);
        inventory.push('\n');
        if reached {
            published.insert(label);
        }
    }
    let summary = format!(
        "G2_PROBE_SUMMARY published={} {:?}",
        published.len(),
        published
    );
    println!("{summary}");
    inventory.push_str(&summary);
    inventory.push('\n');
    std::fs::write(out.join("pipeline.INVENTORY.txt"), inventory).unwrap();
    for label in REQUIRED_PUBLISHED {
        assert!(
            published.contains(label),
            "{label} must reach EffectAudited with non-empty published bytes"
        );
    }
}
