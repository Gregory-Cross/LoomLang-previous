// src/compiler/linker.rs
// Phase 15 Week 1 Day 3: Static Linker
//
// Multi-file compilation with dependency discovery:
// 1. Parse entry file → extract imports
// 2. Resolve each import → filesystem path
// 3. Recursively compile dependencies
// 4. Merge all PCGs into unified graph
// 5. Handle cyclic dependencies (error for now)
//
// Design: Whole-module compilation (GB's decision #2)
// - Compile entire files as units
// - No lazy resolution
// - Explicit dependency order

use crate::compiler::ModuleResolver;
use crate::compiler::representation_classifier::{
    RepresentationClassifier, UnclassifiedMonoCatModule,
};
use crate::parser::lexer::Lexer;
use crate::parser::parser::Parser;
use crate::pcg::arena::SurfaceGraph;
use crate::pcg::ids::SurfaceId;
use crate::pcg::surface_node::SurfaceNode;
use anyhow::{Context, Result, anyhow};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Linker for multi-file Loom programs
pub struct Linker {
    /// Module resolver for path mapping
    resolver: ModuleResolver,

    /// Set of already-compiled modules
    /// Prevents recompiling the same module multiple times
    /// Note: We track paths, not PCGs, because ProgramCausalGraph doesn't implement Clone
    module_cache: HashSet<PathBuf>,

    /// Set of modules currently being compiled (for cycle detection)
    compilation_stack: HashSet<PathBuf>,
}

impl Linker {
    /// Create a new Linker with default module resolver
    pub fn new() -> Self {
        Self {
            resolver: ModuleResolver::new(),
            module_cache: HashSet::new(),
            compilation_stack: HashSet::new(),
        }
    }

    /// Create a Linker with custom module resolver
    pub fn with_resolver(resolver: ModuleResolver) -> Self {
        Self {
            resolver,
            module_cache: HashSet::new(),
            compilation_stack: HashSet::new(),
        }
    }

    /// Link a program starting from an entry file
    ///
    /// Algorithm:
    /// 1. Compile entry file → PCG
    /// 2. Extract import declarations from PCG
    /// 3. For each import:
    ///    a. Resolve module path → filesystem path
    ///    b. Check for cycles
    ///    c. Recursively compile (if not cached)
    ///    d. Merge PCG into result
    /// 4. Return unified PCG
    ///
    /// Returns: Unified PCG containing all modules
    pub fn link(self, entry_file: &str) -> Result<crate::lir::module::LirModule> {
        self.link_for_target(
            entry_file,
            crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
        )
    }

    pub fn link_for_target(
        self,
        entry_file: &str,
        selected_target: crate::compiler::target_layout::SelectedTarget,
    ) -> Result<crate::lir::module::LirModule> {
        let mut unclassified = self.link_unclassified(entry_file)?;

        // Phase 7.75: derive and validate concrete semantic signatures before
        // representation classification. Keeping this as an explicit boundary
        // prevents the classifier from silently inventing machine types.
        crate::compiler::semantic_signature::derive(
            &mut unclassified.module,
            &mut unclassified.structures,
        )
        .context("Semantic signature derivation failed")?;
        let erased = crate::compiler::evidence::EvidenceErasedModule::validate(unclassified.module)
            .context("Static evidence erasure boundary failed")?;
        unclassified.module =
            crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                erased,
                &unclassified.structures,
                &selected_target,
                &crate::compiler::categorical_egraph::CategoricalEGraphConfig::default(),
            )
            .context("Categorical e-graph integration failed")?
            .into_module();
        let signed = unclassified
            .into_signed_for_target(selected_target)
            .context("Semantic signature validation failed")?;

        // Phase 8: ABI Representation Classification
        let lowerable_module = RepresentationClassifier::classify(signed)
            .context("Representation Classification failed")?;

        // Phase 9: SSA Lowering (LowerableMonoCatModule -> LirModule)
        let lir_module = crate::compiler::ssa_lowerer::SSALowerer::lower(lowerable_module)
            .context("LIR Lowering failed")?;

        Ok(lir_module)
    }

    pub fn link_unclassified(mut self, entry_file: &str) -> Result<UnclassifiedMonoCatModule> {
        let entry_path = std::path::PathBuf::from(entry_file).canonicalize()?;

        // Compile entry file and all dependencies
        let unified_pcg = self.compile_module(&entry_path)?;

        // Phase 1.5: Pure Functional HIR Transforms (Match Desugaring)
        let unified_pcg = crate::compiler::hir_transform::desugar_match(&unified_pcg)?;

        // Phase 2-4: Static Analysis & Lexical Binding
        let poly_pcg = crate::pcg::phases::binding::BindingResolver::resolve(&unified_pcg)?;

        // Phase 5: Flow, Escape Analysis & TCO (pure functional: f(G) -> G')
        let poly_pcg = crate::pcg::phases::flow::FlowAnalysis::analyze(&poly_pcg)
            .map_err(|e| anyhow::anyhow!("Flow Analysis failed: {}", e))?;
        let poly_pcg = crate::pcg::phases::tco_detector::detect_tail_calls(&poly_pcg)
            .map_err(|e| anyhow::anyhow!("TCO Detection failed: {}", e))?;

        // Phase 6: Categorical Elaboration (AST -> Cat* combinators)
        let poly_pcg = crate::compiler::categorical_elaboration::elaborate(&poly_pcg)
            .map_err(|e| anyhow::anyhow!("Categorical Elaboration failed: {}", e))?;

        // Phase 7.5: Monomorphization (PolyCatGraph -> MonoCatModule)
        let mut structures = crate::structure_graph::StructureGraph::new();
        let mut monomorphizer = crate::compiler::monomorphization::Monomorphizer::new();
        let mono_module = monomorphizer
            .monomorphize(&poly_pcg, &mut structures)
            .map_err(|e| anyhow::anyhow!("Monomorphization failed: {}", e))?;

        Ok(UnclassifiedMonoCatModule {
            module: mono_module,
            structures,
        })
    }

    /// Compile a single module and its dependencies
    ///
    /// This is the core recursive compilation function.
    fn compile_module(&mut self, module_path: &Path) -> Result<SurfaceGraph> {
        let module_path = module_path.canonicalize()?;

        // Check cache first
        // Note: We can't return cached PCG directly because ProgramCausalGraph doesn't implement Clone
        // For Phase 15 Week 1, we'll recompile each time
        // Later: Implement proper PCG sharing or make it cloneable
        if self.module_cache.contains(&module_path) {
            // Module already compiled as part of this linking session
            // For now, just return an empty PCG (imports are already resolved)
            // Later: Implement proper module sharing
            return Ok(SurfaceGraph::new());
        }

        // Check for cyclic dependency
        if self.compilation_stack.contains(&module_path) {
            return Err(anyhow!(
                "Cyclic dependency detected: {}",
                module_path.display()
            ));
        }

        // Mark as being compiled (for cycle detection)
        self.compilation_stack.insert(module_path.clone());

        // Read and parse the module
        let source = fs::read_to_string(&module_path)
            .map_err(|e| anyhow!("Failed to read {}: {}", module_path.display(), e))?;

        // Tokenize
        let tokens = Lexer::lex(&source)
            .map_err(|e| anyhow!("Failed to tokenize {}: {:?}", module_path.display(), e))?;

        // Phase 16.5: Parse with file path for error messages
        let mut parser = Parser::new_with_file(tokens, module_path.clone());
        let mut pcg = parser.parse_to_pcg_instance().map_err(|errors| {
            // Phase 16.5: Display parse errors with file:line:col format
            for error in &errors {
                eprintln!("{}", error);
            }
            anyhow!(
                "Failed to parse {} ({} error(s))",
                module_path.display(),
                errors.len()
            )
        })?;

        // Extract import declarations
        let imports = self.extract_imports(&pcg);

        // Compile each imported module
        for import in imports {
            // Resolve module path
            let import_file_path = self
                .resolver
                .resolve_relative_to(
                    &import.module_path,
                    module_path.parent().ok_or_else(|| {
                        anyhow!("Module has no parent directory: {}", module_path.display())
                    })?,
                )
                .map_err(|e| anyhow!("In {}: {}", module_path.display(), e))?;

            // Recursively compile the imported module
            let imported_pcg = self.compile_module(&import_file_path)?;

            // Merge imported PCG into current PCG
            // Phase 15 Week 1: For now, just add all nodes from imported module
            // Later (Week 2+): We'll implement proper namespacing and selective imports
            self.merge_pcg(&mut pcg, &imported_pcg);
        }

        // Remove from compilation stack (we're done compiling this module)
        self.compilation_stack.remove(&module_path);

        // Mark module as compiled (prevents recompilation)
        self.module_cache.insert(module_path.clone());

        Ok(pcg)
    }

    /// Extract all import declarations from a PCG
    fn extract_imports(&self, pcg: &SurfaceGraph) -> Vec<ImportDeclaration> {
        let mut imports = Vec::new();

        for (_, node) in pcg.nodes.iter() {
            if let SurfaceNode::Import { module_path, .. } = node {
                imports.push(ImportDeclaration {
                    module_path: module_path.clone(),
                });
            }
        }

        imports
    }

    /// Merge an imported PCG into the current PCG
    ///
    /// Phase 15 Week 2 Day 2: Proper merge with NodeId remapping
    /// - Copy all non-Import nodes from source to target
    /// - Build mapping from old NodeIds to new NodeIds
    /// - Remap all NodeId references inside cloned nodes
    fn merge_pcg(&self, target: &mut SurfaceGraph, source: &SurfaceGraph) {
        use std::collections::HashMap;

        let mut id_map: HashMap<SurfaceId, SurfaceId> = HashMap::new();

        for (old_id, node) in source.nodes.iter() {
            if matches!(node, SurfaceNode::Import { .. }) {
                continue;
            }

            let new_id = target.add_node(node.clone(), source.provenance[old_id].clone());
            id_map.insert(old_id, new_id);

            if source.roots.contains(&old_id) {
                target.mark_as_root(new_id);
            }
        }

        for (&_old_id, &new_id) in &id_map {
            if let Some(node) = target.nodes.get(new_id) {
                let remapped_node = self.remap_node_ids(node.clone(), &id_map);
                target.nodes[new_id] = remapped_node;
            }
        }

        // Phase 15 Week 2: We don't copy edges yet
        // Edges will be recreated during binding/flow analysis
    }

    /// Remap all NodeId references inside a PCGNode
    fn remap_node_ids(
        &self,
        node: SurfaceNode,
        id_map: &std::collections::HashMap<SurfaceId, SurfaceId>,
    ) -> SurfaceNode {
        match node {
            SurfaceNode::Structure {
                head,
                delim,
                body,
                type_params,
            } => SurfaceNode::Structure {
                head: *id_map.get(&head).unwrap_or(&head),
                delim,
                body: body
                    .iter()
                    .map(|id| *id_map.get(id).unwrap_or(id))
                    .collect(),
                type_params,
            },
            SurfaceNode::Lambda { param, body } => SurfaceNode::Lambda {
                param: *id_map.get(&param).unwrap_or(&param),
                body: *id_map.get(&body).unwrap_or(&body),
            },
            SurfaceNode::Let { pattern, value } => SurfaceNode::Let {
                pattern: *id_map.get(&pattern).unwrap_or(&pattern),
                value: *id_map.get(&value).unwrap_or(&value),
            },
            SurfaceNode::If {
                condition,
                then_branch,
                else_branch,
            } => SurfaceNode::If {
                condition: *id_map.get(&condition).unwrap_or(&condition),
                then_branch: *id_map.get(&then_branch).unwrap_or(&then_branch),
                else_branch: else_branch.map(|id| *id_map.get(&id).unwrap_or(&id)),
            },
            SurfaceNode::Case {
                scrutinee,
                branches,
            } => SurfaceNode::Case {
                scrutinee: *id_map.get(&scrutinee).unwrap_or(&scrutinee),
                branches: branches
                    .iter()
                    .map(|id| *id_map.get(id).unwrap_or(id))
                    .collect(),
            },
            SurfaceNode::Pattern { kind, bindings } => SurfaceNode::Pattern {
                kind,
                bindings: bindings
                    .iter()
                    .map(|id| *id_map.get(id).unwrap_or(id))
                    .collect(),
            },
            SurfaceNode::Module { name, declarations } => SurfaceNode::Module {
                name,
                declarations: declarations
                    .iter()
                    .map(|id| *id_map.get(id).unwrap_or(id))
                    .collect(),
            },
            SurfaceNode::Constructor { name, fields } => SurfaceNode::Constructor {
                name,
                fields: fields
                    .iter()
                    .map(|id| *id_map.get(id).unwrap_or(id))
                    .collect(),
            },
            SurfaceNode::Drop { value, cascade } => SurfaceNode::Drop {
                value: *id_map.get(&value).unwrap_or(&value),
                cascade: cascade.map(|id| *id_map.get(&id).unwrap_or(&id)),
            },
            SurfaceNode::RcInc { value, cascade } => SurfaceNode::RcInc {
                value: *id_map.get(&value).unwrap_or(&value),
                cascade: cascade.map(|id| *id_map.get(&id).unwrap_or(&id)),
            },
            SurfaceNode::Metadata { target, key, value } => SurfaceNode::Metadata {
                target: *id_map.get(&target).unwrap_or(&target),
                key,
                value,
            },
            other => other,
        }
    }
}

impl Default for Linker {
    fn default() -> Self {
        Self::new()
    }
}

/// An import declaration extracted from a PCG
#[derive(Debug, Clone)]
struct ImportDeclaration {
    /// Module path (e.g., ["stdlib", "implementations", "collections"])
    module_path: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn missing_imported_node_remap_is_currently_silently_preserved() {
        let linker = Linker::new();
        let missing_param = SurfaceId::from_u32(41);
        let missing_body = SurfaceId::from_u32(42);
        let remapped = linker.remap_node_ids(
            SurfaceNode::Lambda {
                param: missing_param,
                body: missing_body,
            },
            &std::collections::HashMap::new(),
        );

        assert_eq!(
            remapped,
            SurfaceNode::Lambda {
                param: missing_param,
                body: missing_body,
            }
        );
    }

    #[test]
    fn duplicate_numeric_source_ids_are_remapped_when_every_child_is_present() {
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        target.add_node(
            SurfaceNode::Atom("target-zero".into()),
            crate::pcg::arena::SourceAnchor::Synthetic,
        );

        let mut source = SurfaceGraph::new();
        let source_param = source.add_node(
            SurfaceNode::Atom("source-param".into()),
            crate::pcg::arena::SourceAnchor::Synthetic,
        );
        let source_body = source.add_node(
            SurfaceNode::Atom("source-body".into()),
            crate::pcg::arena::SourceAnchor::Synthetic,
        );
        let source_lambda = source.add_node(
            SurfaceNode::Lambda {
                param: source_param,
                body: source_body,
            },
            crate::pcg::arena::SourceAnchor::Synthetic,
        );
        source.mark_as_root(source_lambda);

        linker.merge_pcg(&mut target, &source);

        let (_, SurfaceNode::Lambda { param, body }) = target
            .nodes
            .iter()
            .find(|(_, node)| matches!(node, SurfaceNode::Lambda { .. }))
            .expect("merged lambda")
        else {
            unreachable!()
        };
        assert_eq!(
            target.nodes[*param],
            SurfaceNode::Atom("source-param".into())
        );
        assert_eq!(target.nodes[*body], SurfaceNode::Atom("source-body".into()));
        assert_ne!(*param, source_param);
        assert_ne!(*body, source_body);
    }

    #[test]
    fn test_simple_link() {
        // Create temporary directory structure for testing
        let temp_dir = std::env::temp_dir().join("loom_test_linker");
        let _ = fs::remove_dir_all(&temp_dir); // Clean up from previous runs
        fs::create_dir_all(&temp_dir).unwrap();

        // Create a simple module: test_module.loom
        let module_path = temp_dir.join("test_module.loom");
        fs::write(&module_path, "fn{identity, {x}, x}").unwrap();

        // Create entry file that imports the module
        let entry_path = temp_dir.join("main.loom");
        fs::write(&entry_path, "import test_module\nfn{main, {}, 42}").unwrap();

        // Create linker with temp_dir as search path
        let resolver = ModuleResolver::with_search_paths(vec![temp_dir.clone()]);
        let linker = Linker::with_resolver(resolver);

        // Link the program
        let result = linker.link_unclassified(entry_path.to_str().unwrap());

        assert!(result.is_ok(), "Expected linking to succeed");

        let module = result.unwrap();
        // Should have functions from both files
        assert!(
            module.module.definitions.len() > 0,
            "Expected non-empty Module"
        );

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_cyclic_dependency() {
        // Create temporary directory structure
        let temp_dir = std::env::temp_dir().join("loom_test_linker_cycle");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Create module A that imports B
        let module_a = temp_dir.join("module_a.loom");
        fs::write(&module_a, "import module_b\nfn{a, {}, 1}").unwrap();

        // Create module B that imports A (cycle!)
        let module_b = temp_dir.join("module_b.loom");
        fs::write(&module_b, "import module_a\nfn{b, {}, 2}").unwrap();

        // Create linker
        let resolver = ModuleResolver::with_search_paths(vec![temp_dir.clone()]);
        let linker = Linker::with_resolver(resolver);

        // Try to link - should detect cycle
        let result = linker.link(module_a.to_str().unwrap());

        assert!(result.is_err(), "Expected cycle detection to fail");
        let err_msg = match result {
            Err(e) => format!("{}", e),
            Ok(_) => panic!("Expected error"),
        };
        assert!(
            err_msg.contains("Cyclic dependency"),
            "Expected cycle error, got: {}",
            err_msg
        );

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_nested_import_resolves_relative_to_importing_module() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_relative_imports_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        let util_dir = temp_dir.join("util");
        fs::create_dir_all(&util_dir).unwrap();

        fs::write(
            temp_dir.join("main.loom"),
            "import util.consumer\nfn{main, {}, 0}",
        )
        .unwrap();
        fs::write(
            util_dir.join("consumer.loom"),
            "import sibling\nfn{consumer, {}, sibling{}}",
        )
        .unwrap();
        fs::write(util_dir.join("sibling.loom"), "fn{sibling, {}, 1}").unwrap();

        let resolver = ModuleResolver::with_search_paths(vec![temp_dir.clone()]);
        let result = Linker::with_resolver(resolver)
            .link_unclassified(temp_dir.join("main.loom").to_str().unwrap());

        let _ = fs::remove_dir_all(&temp_dir);
        assert!(
            result.is_ok(),
            "relative nested import failed: {:?}",
            result.err()
        );
    }

    #[test]
    fn nested_import_works_when_process_cwd_is_outside_project() {
        let temp_dir = std::env::temp_dir().join(format!(
            "loom_test_outside_cwd_imports_{}",
            std::process::id()
        ));
        let project_dir = temp_dir.join("project");
        let outside_dir = temp_dir.join("outside");
        let util_dir = project_dir.join("util");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&util_dir).unwrap();
        fs::create_dir_all(&outside_dir).unwrap();

        let entry = project_dir.join("main.loom");
        fs::write(&entry, "import util.consumer\nfn{main, {}, 0}").unwrap();
        fs::write(
            util_dir.join("consumer.loom"),
            "import sibling\nfn{consumer, {}, sibling{}}",
        )
        .unwrap();
        fs::write(util_dir.join("sibling.loom"), "fn{sibling, {}, 1}").unwrap();

        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("compiler::linker::tests::nested_import_outside_cwd_child")
            .arg("--nocapture")
            .current_dir(&outside_dir)
            .env("LOOM_IMPORT_CHILD_ENTRY", &entry)
            .env("LOOM_IMPORT_CHILD_PROJECT", &project_dir)
            .output()
            .expect("failed to launch isolated import test");

        let _ = fs::remove_dir_all(&temp_dir);
        assert!(
            output.status.success(),
            "outside-CWD import child failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn nested_import_outside_cwd_child() {
        let Some(entry) = std::env::var_os("LOOM_IMPORT_CHILD_ENTRY") else {
            return;
        };
        let project =
            std::path::PathBuf::from(std::env::var_os("LOOM_IMPORT_CHILD_PROJECT").unwrap());
        assert_ne!(std::env::current_dir().unwrap(), project);

        let resolver = ModuleResolver::with_search_paths(vec![project]);
        Linker::with_resolver(resolver)
            .link_unclassified(std::path::Path::new(&entry).to_str().unwrap())
            .expect("nested import must resolve from the importing module, not process CWD");
    }

    #[test]
    fn linker_compiles_minimal_nonempty_program_to_valid_lir() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_public_pipeline_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("main.loom");
        fs::write(&source_path, "fn{main, {}, 42}").unwrap();

        let result = Linker::new().link(source_path.to_str().unwrap());
        let _ = fs::remove_dir_all(&temp_dir);

        let lir = result.expect("the public source-to-LIR path should compile a real function");
        crate::lir::validator::LirValidator::validate(&lir)
            .expect("the public pipeline must produce valid LIR");
        assert!(!lir.functions.is_empty());
    }

    #[test]
    fn public_linker_compiles_closure_producing_program() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_public_closure_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("double.loom");
        fs::write(&source_path, "fn{double, {x}, mul{x, 2}}").unwrap();

        let result = Linker::new().link(source_path.to_str().unwrap());
        let _ = fs::remove_dir_all(&temp_dir);

        let lir = result.expect("numeric constraints should type a closure-producing function");
        crate::lir::validator::LirValidator::validate(&lir)
            .expect("the public closure pipeline must produce valid LIR");
        assert!(lir.functions.iter().any(|(_, function)| {
            function.abi_signature.returns.len() == 1
                && function.abi_signature.returns[0].ty
                    == crate::lir::types::LirType::EnvironmentRef
        }));
    }

    #[test]
    fn public_linker_rejects_ambiguous_identity_signature() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_public_ambiguous_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("identity.loom");
        fs::write(&source_path, "fn{identity, {x}, x}").unwrap();

        let error = match Linker::new().link(source_path.to_str().unwrap()) {
            Ok(_) => panic!("unannotated identity must not be guessed to be I64"),
            Err(error) => error,
        };
        let _ = fs::remove_dir_all(&temp_dir);

        let message = format!("{error:#}");
        assert!(
            message.contains("cannot derive an exact semantic type"),
            "unexpected ambiguity error: {message}"
        );
    }

    #[test]
    fn captured_value_remains_constant_inside_iterator_step() {
        use crate::lir::interpreter::{Interpreter, RuntimeValue};

        let temp_dir = std::env::temp_dir().join(format!(
            "loom_test_captured_iterator_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("captured_iterator.loom");
        fs::write(
            &source_path,
            "fn{make_countdown, {limit}, fn{countdown, {x}, if{eq{x, 0}, add{limit, 0}, countdown{sub{x, 1}}}}}",
        )
        .unwrap();

        let lir = Linker::new()
            .link(source_path.to_str().unwrap())
            .unwrap_or_else(|error| {
                panic!("captured iterator should compile through the public pipeline: {error:#}")
            });
        let _ = fs::remove_dir_all(&temp_dir);
        crate::lir::validator::LirValidator::validate(&lir).unwrap();

        let initializer = lir
            .functions
            .iter()
            .find(|(_, function)| function.name == "make_countdown")
            .map(|(id, _)| id)
            .unwrap();
        let mut interpreter = Interpreter::new(&lir);
        let outer = interpreter.call(initializer, &[]).unwrap();
        let RuntimeValue::Environment(outer_environment) = outer[0] else {
            panic!("make_countdown did not return a closure")
        };
        let RuntimeValue::Function(outer_function) =
            interpreter.heap.environments[outer_environment].captures[0]
        else {
            panic!("outer closure has no function reference")
        };
        let inner = interpreter
            .call(
                outer_function,
                &[
                    RuntimeValue::Environment(outer_environment),
                    RuntimeValue::I64(7),
                ],
            )
            .unwrap();
        let RuntimeValue::Environment(inner_environment) = inner[0] else {
            panic!("make_countdown(7) did not return its iterator closure")
        };
        let RuntimeValue::Function(inner_function) =
            interpreter.heap.environments[inner_environment].captures[0]
        else {
            panic!("iterator closure has no function reference")
        };
        let result = interpreter
            .call(
                inner_function,
                &[
                    RuntimeValue::Environment(inner_environment),
                    RuntimeValue::I64(3),
                ],
            )
            .unwrap();
        assert_eq!(result.as_slice(), [RuntimeValue::I64(7)]);
        interpreter.release_root(&inner[0]).unwrap();
        interpreter.finish().unwrap();
    }
}

pub struct SemanticNavigator<'a> {
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a> SemanticNavigator<'a> {
    pub fn new() -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}
