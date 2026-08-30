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
use crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram;
#[cfg(test)]
use crate::compiler::pipeline::{
    BackendRegressionPipeline, CompilationSession, LoweredCompilation,
};
use crate::compiler::pipeline::{EffectAuditPipeline, EffectAuditedCompilation};
use crate::parser::lexer::Lexer;
use crate::parser::parser::Parser;
use crate::pcg::arena::{SourceAnchor, SurfaceGraph};
use crate::pcg::ids::SurfaceId;
use crate::pcg::surface_node::SurfaceNode;
use anyhow::{Context, Result, anyhow};
use std::collections::{HashMap, HashSet};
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

#[derive(Debug, thiserror::Error)]
enum SurfaceMergeError {
    #[error(
        "source node {containing_node:?} references unmapped node {referenced_node:?} at {source_provenance:?}"
    )]
    MissingImportedNodeMapping {
        containing_node: SurfaceId,
        referenced_node: SurfaceId,
        source_provenance: SourceAnchor,
    },
    #[error("source root {root:?} has no import mapping")]
    MissingImportedRootMapping { root: SurfaceId },
    #[error("source node {node:?} has no provenance")]
    MissingImportedProvenance { node: SurfaceId },
}

#[derive(Debug)]
struct PlannedSurfaceNode {
    source_id: SurfaceId,
    node: SurfaceNode,
    provenance: SourceAnchor,
}

#[derive(Debug)]
struct ValidatedMergePlan {
    nodes: Vec<PlannedSurfaceNode>,
    roots: Vec<SurfaceId>,
    omitted_imports: HashSet<SurfaceId>,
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
    /// Canonical production source entry. Compilation intentionally stops at
    /// the final target-independent effect-audit authority.
    pub fn link_effect_audited(self, entry_file: &str) -> Result<EffectAuditedCompilation> {
        let monomorphized = self.link_unclassified(entry_file)?;
        EffectAuditPipeline::run(monomorphized)
            .with_context(|| format!("effect audit failed for {entry_file}"))
    }

    #[cfg(test)]
    pub(crate) fn link(self, entry_file: &str) -> Result<crate::lir::module::LirModule> {
        let session = CompilationSession::host_default();
        self.link_compilation(entry_file, &session)
            .map(LoweredCompilation::into_lir)
    }

    #[cfg(test)]
    pub(crate) fn link_for_target(
        self,
        entry_file: &str,
        selected_target: crate::compiler::target_layout::SelectedTarget,
    ) -> Result<crate::lir::module::LirModule> {
        let session = CompilationSession::for_target(selected_target);
        self.link_compilation(entry_file, &session)
            .map(LoweredCompilation::into_lir)
    }

    #[cfg(test)]
    pub(crate) fn link_compilation(
        self,
        entry_file: &str,
        session: &CompilationSession,
    ) -> Result<LoweredCompilation> {
        let monomorphized = self.link_unclassified(entry_file)?;
        BackendRegressionPipeline::new(session)
            .lower_to_lir(monomorphized)
            .with_context(|| format!("MonoCat-to-LIR compilation failed for {entry_file}"))
    }

    pub fn link_unclassified(mut self, entry_file: &str) -> Result<MonomorphizedMonoCatProgram> {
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
            .context("Categorical Elaboration failed")?;

        // Phase 7.5: Monomorphization (PolyCatGraph -> MonoCatModule)
        let mut monomorphizer = crate::compiler::monomorphization::Monomorphizer::new();
        let monomorphized = monomorphizer
            .monomorphize(&poly_pcg, crate::structure_graph::StructureGraph::new())
            .map_err(|e| anyhow::anyhow!("Monomorphization failed: {}", e))?;

        Ok(monomorphized)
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
            self.merge_pcg(&mut pcg, &imported_pcg).with_context(|| {
                format!(
                    "Failed to merge imported module {} into {}",
                    import_file_path.display(),
                    module_path.display()
                )
            })?;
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
    /// Plans and publishes one imported syntax graph as an atomic operation.
    fn merge_pcg(
        &self,
        target: &mut SurfaceGraph,
        source: &SurfaceGraph,
    ) -> Result<(), SurfaceMergeError> {
        let plan = Self::plan_merge(target, source)?;
        Self::apply_merge(target, plan);
        Ok(())
    }

    /// Validates the complete imported topology without mutable target access.
    fn plan_merge(
        _target: &SurfaceGraph,
        source: &SurfaceGraph,
    ) -> Result<ValidatedMergePlan, SurfaceMergeError> {
        let mut nodes = Vec::with_capacity(source.nodes.len());
        let mut copied_ids = HashSet::with_capacity(source.nodes.len());
        let mut omitted_imports = HashSet::new();

        for (source_id, node) in source.nodes.iter() {
            if matches!(node, SurfaceNode::Import { .. }) {
                omitted_imports.insert(source_id);
                continue;
            }
            let provenance = source
                .provenance
                .get(source_id)
                .cloned()
                .ok_or(SurfaceMergeError::MissingImportedProvenance { node: source_id })?;
            copied_ids.insert(source_id);
            nodes.push(PlannedSurfaceNode {
                source_id,
                node: node.clone(),
                provenance,
            });
        }

        for planned in &nodes {
            let mut validation_node = planned.node.clone();
            validation_node.try_remap_children(|referenced_node| {
                if copied_ids.contains(&referenced_node) {
                    Ok(referenced_node)
                } else {
                    Err(SurfaceMergeError::MissingImportedNodeMapping {
                        containing_node: planned.source_id,
                        referenced_node,
                        source_provenance: planned.provenance.clone(),
                    })
                }
            })?;
        }

        let mut roots = Vec::with_capacity(source.roots.len());
        for &root in &source.roots {
            match source.nodes.get(root) {
                Some(SurfaceNode::Import { .. }) if omitted_imports.contains(&root) => {}
                Some(_) if copied_ids.contains(&root) => roots.push(root),
                Some(_) | None => {
                    return Err(SurfaceMergeError::MissingImportedRootMapping { root });
                }
            }
        }

        Ok(ValidatedMergePlan {
            nodes,
            roots,
            omitted_imports,
        })
    }

    /// Publishes a validated merge plan without an expected failure path.
    fn apply_merge(target: &mut SurfaceGraph, plan: ValidatedMergePlan) {
        let ValidatedMergePlan {
            nodes,
            roots,
            omitted_imports,
        } = plan;
        debug_assert!(roots.iter().all(|root| !omitted_imports.contains(root)));

        let mut id_map = HashMap::with_capacity(nodes.len());
        let mut allocations = Vec::with_capacity(nodes.len());
        for planned in &nodes {
            let target_id = target.add_node(SurfaceNode::Error, planned.provenance.clone());
            id_map.insert(planned.source_id, target_id);
            allocations.push(target_id);
        }

        for (mut planned, target_id) in nodes.into_iter().zip(allocations) {
            let result = planned
                .node
                .try_remap_children::<std::convert::Infallible>(|source_id| Ok(id_map[&source_id]));
            match result {
                Ok(()) => target.nodes[target_id] = planned.node,
                Err(never) => match never {},
            }
        }

        for root in roots {
            target.mark_as_root(id_map[&root]);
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

    fn graph_snapshot(
        graph: &SurfaceGraph,
    ) -> (
        Vec<(SurfaceId, SurfaceNode)>,
        Vec<(SurfaceId, SourceAnchor)>,
        Vec<SurfaceId>,
    ) {
        (
            graph
                .nodes
                .iter()
                .map(|(id, node)| (id, node.clone()))
                .collect(),
            graph
                .nodes
                .keys()
                .map(|id| (id, graph.provenance[id].clone()))
                .collect(),
            graph.roots.clone(),
        )
    }

    #[test]
    fn missing_imported_node_mapping_is_structured_and_atomic() {
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        target.add_node(SurfaceNode::Atom("target".into()), SourceAnchor::Synthetic);
        let before = graph_snapshot(&target);

        let mut source = SurfaceGraph::new();
        let lambda = source.add_node(
            SurfaceNode::Lambda {
                param: SurfaceId::from_u32(41),
                body: SurfaceId::from_u32(42),
            },
            SourceAnchor::Derived {
                old_id: 7,
                rule: "import-test",
            },
        );
        source.mark_as_root(lambda);

        let error = linker.merge_pcg(&mut target, &source).unwrap_err();
        assert!(matches!(
            error,
            SurfaceMergeError::MissingImportedNodeMapping {
                containing_node,
                referenced_node,
                source_provenance: SourceAnchor::Derived {
                    old_id: 7,
                    rule: "import-test",
                },
            } if containing_node == lambda && referenced_node == SurfaceId::from_u32(41)
        ));
        assert_eq!(graph_snapshot(&target), before);
    }

    #[test]
    fn copied_node_cannot_reference_an_omitted_import() {
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        let before = graph_snapshot(&target);
        let mut source = SurfaceGraph::new();
        let import = source.add_node(
            SurfaceNode::Import {
                module_path: vec!["dependency".into()],
            },
            SourceAnchor::Synthetic,
        );
        let metadata = source.add_node(
            SurfaceNode::Metadata {
                target: import,
                key: "key".into(),
                value: "value".into(),
            },
            SourceAnchor::Synthetic,
        );
        source.mark_as_root(metadata);

        let error = linker.merge_pcg(&mut target, &source).unwrap_err();
        assert!(matches!(
            error,
            SurfaceMergeError::MissingImportedNodeMapping {
                containing_node,
                referenced_node,
                ..
            } if containing_node == metadata && referenced_node == import
        ));
        assert_eq!(graph_snapshot(&target), before);
    }

    #[test]
    fn invalid_root_and_missing_provenance_fail_before_publication() {
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        target.add_node(SurfaceNode::Atom("target".into()), SourceAnchor::Synthetic);
        let before = graph_snapshot(&target);

        let mut source = SurfaceGraph::new();
        source.add_node(SurfaceNode::Atom("source".into()), SourceAnchor::Synthetic);
        source.mark_as_root(SurfaceId::from_u32(99));
        assert!(matches!(
            linker.merge_pcg(&mut target, &source),
            Err(SurfaceMergeError::MissingImportedRootMapping { root })
                if root == SurfaceId::from_u32(99)
        ));
        assert_eq!(graph_snapshot(&target), before);

        let mut source = SurfaceGraph::new();
        let missing = source
            .nodes
            .push(SurfaceNode::Atom("missing-provenance".into()));
        source.mark_as_root(missing);
        assert!(matches!(
            linker.merge_pcg(&mut target, &source),
            Err(SurfaceMergeError::MissingImportedProvenance { node }) if node == missing
        ));
        assert_eq!(graph_snapshot(&target), before);
    }

    #[test]
    fn import_nodes_and_import_roots_are_explicitly_omitted() {
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        let mut source = SurfaceGraph::new();
        let import = source.add_node(
            SurfaceNode::Import {
                module_path: vec!["dependency".into()],
            },
            SourceAnchor::Synthetic,
        );
        source.mark_as_root(import);
        let atom = source.add_node(
            SurfaceNode::Atom("copied".into()),
            SourceAnchor::Derived {
                old_id: 9,
                rule: "source-anchor",
            },
        );
        source.mark_as_root(atom);

        linker.merge_pcg(&mut target, &source).unwrap();

        assert_eq!(target.nodes.len(), 1);
        assert_eq!(target.roots.len(), 1);
        let copied = target.roots[0];
        assert_eq!(target.nodes[copied], SurfaceNode::Atom("copied".into()));
        assert_eq!(
            target.provenance[copied],
            SourceAnchor::Derived {
                old_id: 9,
                rule: "source-anchor",
            }
        );
        assert!(
            target
                .nodes
                .values()
                .all(|node| !matches!(node, SurfaceNode::Import { .. }))
        );
    }

    #[test]
    fn duplicate_numeric_source_ids_are_remapped_when_every_child_is_present() {
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        let target_root = target.add_node(
            SurfaceNode::Atom("target-zero".into()),
            crate::pcg::arena::SourceAnchor::Synthetic,
        );
        target.mark_as_root(target_root);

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

        linker.merge_pcg(&mut target, &source).unwrap();

        assert_eq!(target.roots[0], target_root);
        assert_eq!(
            target.nodes[target_root],
            SurfaceNode::Atom("target-zero".into())
        );
        assert_eq!(target.nodes.len(), 4);
        assert_eq!(target.roots.len(), 2);
        assert_eq!(target.roots[1], SurfaceId::from_u32(3));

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
        assert_eq!(*param, SurfaceId::from_u32(1));
        assert_eq!(*body, SurfaceId::from_u32(2));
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
            module.module().definitions.len() > 0,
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
    fn linker_publishes_minimal_nonempty_program_as_effect_audited() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_public_pipeline_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("main.loom");
        fs::write(&source_path, "fn{main, {}, 42}").unwrap();

        let result = Linker::new().link_effect_audited(source_path.to_str().unwrap());
        let _ = fs::remove_dir_all(&temp_dir);

        let audited = result.expect("the canonical source path must reach EffectAudited");
        assert!(!audited.program_identity_bytes().is_empty());
        assert!(!audited.evidence_manifest_bytes().is_empty());
    }

    #[test]
    fn canonical_session_matches_compatibility_link_and_preserves_exact_target() {
        let temp_dir = std::env::temp_dir().join(format!(
            "loom_test_canonical_pipeline_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("main.loom");
        fs::write(&source_path, "fn{main, {}, 42}").unwrap();
        let source = source_path.to_str().unwrap();

        let compatibility = Linker::new().link(source).unwrap();
        let session = CompilationSession::host_default();
        let canonical = Linker::new().link_compilation(source, &session).unwrap();
        assert_eq!(canonical.selected_target(), session.selected_target());
        assert_eq!(
            crate::lir::printer::LirPrinter::print(&compatibility),
            crate::lir::printer::LirPrinter::print(canonical.lir())
        );

        let host = session.selected_target();
        let synthetic = crate::compiler::target_layout::SelectedTarget::new(
            crate::compiler::target_layout::TargetTriple("synthetic-linker-equal-layout".into()),
            host.layout().clone(),
            host.default_calling_convention(),
        )
        .unwrap();
        let exact = Linker::new()
            .link_for_target(source, synthetic.clone())
            .unwrap();
        assert_eq!(exact.selected_target, synthetic);
        assert_ne!(
            exact.selected_target.native_identity(),
            compatibility.selected_target.native_identity()
        );

        let _ = fs::remove_dir_all(&temp_dir);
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
    fn public_linker_rejects_underconstrained_source_signatures() {
        let temp_dir = std::env::temp_dir().join(format!(
            "loom_test_public_underconstrained_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Source-level parameterized specialization is not implemented yet.
        // Until it is, these genuinely underconstrained programs must fail
        // closed instead of being guessed to use a concrete scalar structure.
        let cases = [
            ("identity", "fn{identity, {x}, x}"),
            ("constant", "fn{constant, {x}, 42}"),
            ("fst_projection", "fn{fst_projection, {x, y}, x}"),
            ("snd_projection", "fn{snd_projection, {x, y}, y}"),
            (
                "unused_parameter",
                "fn{unused_parameter, {a, b}, mul{a, a}}",
            ),
        ];

        for (name, source) in cases {
            let source_path = temp_dir.join(format!("{name}.loom"));
            fs::write(&source_path, source).unwrap();

            let error = match Linker::new().link(source_path.to_str().unwrap()) {
                Ok(_) => panic!("underconstrained source case {name} must fail closed"),
                Err(error) => error,
            };

            let message = format!("{error:#}");
            assert!(
                message.contains("Semantic signature derivation failed"),
                "underconstrained case {name} bypassed the semantic-signature boundary: {message}"
            );
            assert!(
                message.contains("cannot derive an exact semantic type"),
                "unexpected ambiguity error for {name}: {message}"
            );
        }

        let _ = fs::remove_dir_all(&temp_dir);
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
        let mut interpreter = Interpreter::validate(&lir).unwrap();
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

    #[test]
    fn public_pipeline_let_binder_evaluates_to_its_value() {
        use crate::lir::interpreter::{Interpreter, RuntimeValue};

        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_let_binder_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source_path = temp_dir.join("let_binder.loom");
        fs::write(&source_path, "add{0, let{x, 41, x}}").unwrap();

        let lir = Linker::new()
            .link(source_path.to_str().unwrap())
            .unwrap_or_else(|error| {
                panic!("let binder should compile through the public pipeline: {error:#}")
            });
        let _ = fs::remove_dir_all(&temp_dir);
        crate::lir::validator::LirValidator::validate(&lir).unwrap();

        let entry = lir
            .entry_point
            .or_else(|| {
                lir.functions
                    .iter()
                    .find(|(_, function)| function.name.starts_with("fn_"))
                    .map(|(id, _)| id)
            })
            .expect("public pipeline must materialize the root expression");
        let mut interpreter = Interpreter::validate(&lir).unwrap();
        let result = interpreter.call(entry, &[]).unwrap();
        assert_eq!(result.as_slice(), [RuntimeValue::I64(41)]);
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
