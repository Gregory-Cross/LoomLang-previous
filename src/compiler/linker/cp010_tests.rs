use super::*;
use crate::pcg::bound_node::BoundNode;
use crate::pcg::phases::binding::BindingResolver;
use crate::pcg::source_identity::SourceImportIdentityMappingV1;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);

struct Fixture(PathBuf);

impl Fixture {
    fn new(files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!(
            "loom_cp010_{}_{}",
            std::process::id(),
            NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).expect("fresh CP010 fixture directory");
        let fixture = Self(root);
        for (name, source) in files {
            fs::write(fixture.0.join(name), source).unwrap();
        }
        fixture
    }

    fn entry(&self) -> String {
        self.0.join("main.loom").to_str().unwrap().to_string()
    }

    fn linker(&self) -> Linker {
        Linker::with_resolver(ModuleResolver::with_search_paths(vec![self.0.clone()]))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("retire own CP010 fixture");
    }
}

fn context(imports: bool) -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["CP010".into()],
        vec!["Main".into()],
        if imports {
            vec![
                SourceImportIdentityMappingV1::new(
                    vec!["Main".into()],
                    vec!["lib".into()],
                    vec!["Lib".into()],
                )
                .unwrap(),
            ]
        } else {
            Vec::new()
        },
    )
    .unwrap()
}

fn bind(source: &str) -> crate::pcg::arena::BoundGraph {
    let tokens = Lexer::lex(source).unwrap();
    let surface = Parser::new(tokens).parse_to_pcg_instance().unwrap();
    BindingResolver::resolve(&surface).unwrap()
}

fn cross_module() -> Fixture {
    Fixture::new(&[
        (
            "main.loom",
            "import lib\nfn{main, {}, helper{1}}\nfn{helper, {x}, add{x, 1}}\n",
        ),
        ("lib.loom", "fn{helper, {x}, mul{x, 100}}\n"),
    ])
}

fn assert_path_duplicate(error: anyhow::Error, name: &str) {
    assert!(
        format!("{error:#}").contains(&format!("duplicate top-level definition '{name}'")),
        "CP010-F01 expected path-only duplicate diagnostic: {error:#}"
    );
    assert!(
        error.downcast_ref::<SourceIdentityError>().is_none(),
        "path-only diagnostics must not mint I2A authority"
    );
}

#[test]
fn duplicate_single_file_f01() {
    let fixture = Fixture::new(&[(
        "main.loom",
        "fn{main, {}, f{1}}\nfn{f, {x}, add{x, 1}}\nfn{f, {x}, mul{x, 100}}\n",
    )]);
    let error = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .expect_err("CP010-F01 parent accepts repeated single-file f");
    assert_path_duplicate(error, "f");
}

#[test]
fn duplicate_across_modules_f01() {
    let fixture = cross_module();
    let error = fixture
        .linker()
        .link_unclassified(&fixture.entry())
        .expect_err("CP010-F01 parent accepts repeated cross-module helper");
    assert_path_duplicate(error, "helper");
}

#[test]
fn duplicate_across_modules_canonical_f01() {
    let fixture = cross_module();
    let error = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .expect_err("CP010-F01 duplicate must refuse before effect audit");
    assert_path_duplicate(error, "helper");
}

#[test]
fn import_path_only_f02() {
    let fixture = Fixture::new(&[
        ("main.loom", "import lib\nfn{main, {}, 42}\n"),
        ("lib.loom", "fn{helper, {x}, add{x, 1}}\n"),
    ]);
    let audited = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .unwrap_or_else(|error| panic!("CP010-F02 path-only import refused: {error:#}"));
    assert!(!audited.program_identity_bytes().is_empty());
    assert!(!audited.evidence_manifest_bytes().is_empty());
    // main, helper's initializer, and the generated closure for helper's body.
    assert_eq!(audited.definition_binding_count(), 3);
}

#[test]
fn import_i2a_f02() {
    let fixture = Fixture::new(&[
        ("main.loom", "import lib\nfn{main, {}, 42}\n"),
        ("lib.loom", "fn{helper, {x}, add{x, 1}}\n"),
    ]);
    let audited = fixture
        .linker()
        .link_effect_audited_with_source_identity(&fixture.entry(), context(true))
        .unwrap_or_else(|error| panic!("CP010-F02 I2A import refused: {error:#}"));
    assert!(!audited.program_identity_bytes().is_empty());
    assert!(!audited.evidence_manifest_bytes().is_empty());
    assert_eq!(audited.definition_binding_count(), 3);
}

#[test]
fn nested_entry_import_f02() {
    let fixture = Fixture::new(&[
        ("main.loom", "fn{main, {}, import lib}\n"),
        ("lib.loom", "fn{helper, {}, 42}\n"),
    ]);
    let error = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .expect_err("nested entry import must refuse");
    assert!(
        format!("{error:#}").contains("non-root import"),
        "CP010-F02 nested entry import lost structured diagnostic: {error:#}"
    );
}

#[test]
fn nested_imported_import_f02() {
    let fixture = Fixture::new(&[
        ("main.loom", "import lib\nfn{main, {}, 42}\n"),
        ("lib.loom", "fn{helper, {}, import dep}\n"),
        ("dep.loom", "fn{other, {}, 1}\n"),
    ]);
    let error = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .expect_err("nested imported import must refuse");
    assert!(
        format!("{error:#}").contains("non-root import"),
        "CP010-F02 nested imported import lost structured diagnostic: {error:#}"
    );
}

#[test]
fn cause_text_f03() {
    let fixture = Fixture::new(&[("main.loom", "fn{main, {}, missing}\n")]);
    let error = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .expect_err("unknown non-numeric constant must refuse");
    let chain = format!("{error:#}");
    assert!(chain.contains("SemanticSignatureDerivation"), "{chain}");
    assert!(
        chain.contains("while deriving definition 'main'"),
        "{chain}"
    );
    assert!(
        chain.contains("unsupported non-numeric constant 'missing'"),
        "CP010-F03 cause text missing: {chain}"
    );
}

#[test]
fn distinct_top_names_control() {
    let fixture = Fixture::new(&[(
        "main.loom",
        "fn{main, {}, f{1}}\nfn{f, {x}, add{x, 1}}\nfn{F, {x}, mul{x, 100}}\n",
    )]);
    drop(
        fixture
            .linker()
            .link_effect_audited(&fixture.entry())
            .unwrap(),
    );
    drop(
        fixture
            .linker()
            .link_effect_audited_with_source_identity(&fixture.entry(), context(false))
            .unwrap(),
    );
}

#[test]
fn anonymous_roots_control() {
    let graph = bind("fn{_, {}, 1}\nfn{_, {}, 2}\n");
    assert_eq!(graph.roots.len(), 2);
    for &root in &graph.roots {
        assert!(matches!(
            graph.get_node(root),
            Some(BoundNode::Lambda { name: None, .. })
        ));
    }
}

#[test]
fn parameter_shadow_control() {
    let graph = bind("fn{f, {}, 1}\nfn{main, {f}, f}\n");
    let Some(BoundNode::Lambda { params, body, .. }) = graph.get_node(graph.roots[1]) else {
        panic!("expected main lambda");
    };
    assert_eq!(graph.get_node(*body), Some(&BoundNode::Variable(params[0])));
    assert_ne!(params[0], graph.roots[0]);
}

#[test]
fn let_shadow_control() {
    let graph = bind("fn{f, {}, 1}\nfn{main, {}, let{f, 42, f}}\n");
    let Some(BoundNode::Lambda { body, .. }) = graph.get_node(graph.roots[1]) else {
        panic!("expected main lambda");
    };
    let Some(BoundNode::Let { pattern, body, .. }) = graph.get_node(*body) else {
        panic!("expected lexical let");
    };
    assert_eq!(graph.get_node(*body), Some(&BoundNode::Variable(*pattern)));
    assert_ne!(*pattern, graph.roots[0]);
}

#[test]
fn i2a_duplicate_control() {
    let fixture = cross_module();
    let error = fixture
        .linker()
        .link_unclassified_with_source_identity(&fixture.entry(), context(true))
        .expect_err("I2A duplicate must continue to refuse");
    assert!(matches!(
        error.downcast_ref::<SourceIdentityError>(),
        Some(SourceIdentityError::DuplicateBoundName(name)) if name == "helper"
    ));
    assert!(format!("{error:#}").contains("duplicate exact name"));
}

#[test]
fn cycle_control() {
    let fixture = Fixture::new(&[
        ("main.loom", "import lib\nfn{main, {}, 42}\n"),
        ("lib.loom", "import main\nfn{helper, {}, 1}\n"),
    ]);
    let error = fixture
        .linker()
        .link_effect_audited(&fixture.entry())
        .expect_err("cycles must continue to refuse");
    assert!(format!("{error:#}").contains("Cyclic dependency detected"));
}
