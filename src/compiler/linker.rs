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
use crate::pcg::source_identity::{
    LogicalSourceUnitCoordinateV1, SourceCompilationIdentityContextV1, SourceIdentityError,
    SourceRootDeclarationOriginV1,
};
use crate::pcg::surface_node::SurfaceNode;
use anyhow::{Context, Result, anyhow};
use std::collections::{BTreeMap, HashMap, HashSet};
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

    /// Physical-path associations are transaction checks only. They never
    /// enter source identity bytes.
    identity_unit_paths: BTreeMap<LogicalSourceUnitCoordinateV1, PathBuf>,
    identity_path_units: BTreeMap<PathBuf, LogicalSourceUnitCoordinateV1>,
}

#[derive(Debug, thiserror::Error)]
enum SurfaceMergeError {
    #[error(
        "non-root import {node:?}, referenced by {containing_node:?}, at {source_provenance:?}"
    )]
    NonRootImport {
        node: SurfaceId,
        containing_node: Option<SurfaceId>,
        source_provenance: SourceAnchor,
    },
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
    #[error("surface merge mixed distinct or missing source identity contexts")]
    SourceIdentityContextMismatch,
    #[error("source root {root:?} has no I2A declaration origin")]
    MissingSourceRootOrigin { root: SurfaceId },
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
    root_origins: Vec<(SurfaceId, SourceRootDeclarationOriginV1)>,
}

impl Linker {
    /// Create a new Linker with default module resolver
    pub fn new() -> Self {
        Self {
            resolver: ModuleResolver::new(),
            module_cache: HashSet::new(),
            compilation_stack: HashSet::new(),
            identity_unit_paths: BTreeMap::new(),
            identity_path_units: BTreeMap::new(),
        }
    }

    /// Create a Linker with custom module resolver
    pub fn with_resolver(resolver: ModuleResolver) -> Self {
        Self {
            resolver,
            module_cache: HashSet::new(),
            compilation_stack: HashSet::new(),
            identity_unit_paths: BTreeMap::new(),
            identity_path_units: BTreeMap::new(),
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

    /// Explicit I2A source-authority entry. The manifest is semantic input;
    /// the physical path remains lookup/provenance only.
    pub fn link_effect_audited_with_source_identity(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
    ) -> Result<EffectAuditedCompilation> {
        let monomorphized = self.link_unclassified_with_source_identity(entry_file, context)?;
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

        Self::finish_unclassified(unified_pcg)
    }

    /// Opt-in I2A authority path. No default context is synthesized by
    /// `link_unclassified`; callers must supply the complete logical manifest.
    pub fn link_unclassified_with_source_identity(
        mut self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
    ) -> Result<MonomorphizedMonoCatProgram> {
        context.validate()?;
        let entry_path = std::path::PathBuf::from(entry_file).canonicalize()?;
        let entry_unit = context.entry_unit().clone();
        let unified_pcg =
            self.compile_module_with_source_identity(&entry_path, &context, &entry_unit)?;
        Self::finish_unclassified(unified_pcg)
    }

    /// Real source/import/binding stage entry, ending before private Cat.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_bound(
        mut self,
        entry_file: &str,
    ) -> Result<crate::pcg::private_p0_s1::PrivateP0S1BoundProgram> {
        let entry_path = PathBuf::from(entry_file).canonicalize()?;
        let unified = self.compile_module(&entry_path)?;
        let desugared = crate::compiler::hir_transform::desugar_match(&unified)?;
        let bound = crate::pcg::phases::binding::BindingResolver::resolve(&desugared)?;
        Ok(crate::pcg::private_p0_s1::PrivateP0S1BoundProgram::from_bound(bound)?)
    }

    /// Explicit source-authority private binding entry; no context is synthesized.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_bound_with_source_identity(
        mut self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
    ) -> Result<crate::pcg::private_p0_s1::PrivateP0S1BoundProgram> {
        context.validate()?;
        let entry_path = PathBuf::from(entry_file).canonicalize()?;
        let entry_unit = context.entry_unit().clone();
        let unified =
            self.compile_module_with_source_identity(&entry_path, &context, &entry_unit)?;
        let desugared = crate::compiler::hir_transform::desugar_match(&unified)?;
        let bound = crate::pcg::phases::binding::BindingResolver::resolve(&desugared)?;
        Ok(crate::pcg::private_p0_s1::PrivateP0S1BoundProgram::from_bound(bound)?)
    }

    /// Explicit private categorical stage entry. Later private transitions
    /// consume this carrier; this method itself publishes only private Cat.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_categorical(
        self,
        entry_file: &str,
    ) -> Result<crate::compiler::private_p0_s1::categorical_graph::PrivateP0CategoricalProgram>
    {
        let source = self.link_p0_s1_bound(entry_file)?;
        crate::compiler::private_p0_s1::categorical_graph::PrivateP0CategoricalProgram::from_source(
            source,
        )
    }

    /// Private categorical entry with explicit logical source custody.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_categorical_with_source_identity(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
    ) -> Result<crate::compiler::private_p0_s1::categorical_graph::PrivateP0CategoricalProgram>
    {
        let source = self.link_p0_s1_bound_with_source_identity(entry_file, context)?;
        crate::compiler::private_p0_s1::categorical_graph::PrivateP0CategoricalProgram::from_source(
            source,
        )
    }

    /// Private source -> genuine private Mono. The caller supplies the complete
    /// logical context; physical filenames do not mint declaration identities.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_monomorphic_with_source_identity(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
    ) -> Result<crate::compiler::private_p0_s1::monomorphic_graph::PrivateMonomorphizedProgram>
    {
        let categorical = self.link_p0_s1_categorical_with_source_identity(entry_file, context)?;
        crate::compiler::private_p0_s1::monomorphic_graph::PrivateMonomorphizedProgram::from_categorical(categorical)
    }

    #[cfg(test)]
    pub(crate) fn link_p0_s1_solved_with_source_identity(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
    ) -> Result<crate::compiler::private_p0_s1::semantic::PrivateSolvedProgram> {
        let mono = self.link_p0_s1_monomorphic_with_source_identity(entry_file, context)?;
        crate::compiler::private_p0_s1::semantic::PrivateSolvedProgram::derive(mono)
    }

    /// First private physical/target boundary. It intentionally returns no LIR
    /// until private ownership, representation and lowering are implemented.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_materialized_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
    ) -> Result<crate::compiler::private_p0_s1::runtime_binding::PrivateRuntimeBoundProgram> {
        let solved = self.link_p0_s1_solved_with_source_identity(entry_file, context)?;
        crate::compiler::private_p0_s1::runtime_binding::PrivateRuntimeBoundProgram::bind(
            solved, target,
        )
    }

    /// Genuine private callable/capture/SSA transport. Generated Curry remains
    /// explicit; this does not yet return LIR or a whole-program ownership proof.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_transport_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
    ) -> Result<crate::compiler::private_p0_s1::transport::PrivateTransportProgram> {
        let program = self.link_p0_s1_materialized_for_target(entry_file, context, target)?;
        crate::compiler::private_p0_s1::transport::PrivateTransportProgram::lower(program)
    }

    /// Source-bound sequence custody analysis. Physical closure ownership and
    /// executable LIR remain separate consumers; this is not a production token.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_sequence_ownership_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
        limits: crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits,
    ) -> Result<crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceOwnershipProgram>
    {
        let source = self.link_p0_s1_transport_for_target(entry_file, context, target)?;
        crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceOwnershipProgram::analyze(
            source, limits,
        )
    }

    /// Target payload schemas for exact, non-owning source capture fields.
    /// Storage class, RC lifetime and executable LIR are still separate work.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_capture_layout_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
        limits: crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits,
    ) -> Result<crate::compiler::private_p0_s1::capture_layout::PrivateCaptureLayoutProgram> {
        let source =
            self.link_p0_s1_sequence_ownership_for_target(entry_file, context, target, limits)?;
        crate::compiler::private_p0_s1::capture_layout::PrivateCaptureLayoutProgram::plan(source)
    }

    /// Bind physical scalar capture sources to actual helper schemas. This
    /// supplies read operands, not emitted loads or a closure lifetime proof.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_capture_reads_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
        limits: crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits,
    ) -> Result<crate::compiler::private_p0_s1::capture_reads::PrivateCaptureReadProgram> {
        let source =
            self.link_p0_s1_capture_layout_for_target(entry_file, context, target, limits)?;
        crate::compiler::private_p0_s1::capture_reads::PrivateCaptureReadProgram::bind(source)
    }

    /// Materialize source-bound shared LIR ABI types. Executable functions and
    /// the real logical/ownership validation boundary remain separate work.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_lir_abi_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
        limits: crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits,
    ) -> Result<crate::compiler::private_p0_s1::lir_abi::PrivateLirAbiProgram> {
        let source =
            self.link_p0_s1_capture_reads_for_target(entry_file, context, target, limits)?;
        crate::compiler::private_p0_s1::lir_abi::PrivateLirAbiProgram::materialize(source)
    }

    /// Private source route into actual shared LIR. This does not enter the
    /// ordinary production pipeline or issue native storage authority.
    #[cfg(test)]
    pub(crate) fn link_p0_s1_executable_lir_for_target(
        self,
        entry_file: &str,
        context: SourceCompilationIdentityContextV1,
        target: crate::compiler::target_layout::SelectedTarget,
        limits: crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits,
    ) -> Result<crate::lir::module::LirModule> {
        let source = self.link_p0_s1_lir_abi_for_target(entry_file, context, target, limits)?;
        crate::compiler::private_p0_s1::executable_lir::lower(source)
    }

    fn finish_unclassified(mut unified_pcg: SurfaceGraph) -> Result<MonomorphizedMonoCatProgram> {
        let imports = Self::validate_root_imports(&unified_pcg)?;
        unified_pcg.roots.retain(|root| !imports.contains(root));

        // Phase 1.5: Pure Functional HIR Transforms (Match Desugaring)
        let unified_pcg = crate::compiler::hir_transform::desugar_match(&unified_pcg)?;

        // Phase 2-4: Static Analysis & Lexical Binding
        let poly_pcg = crate::pcg::phases::binding::BindingResolver::resolve(&unified_pcg)?;
        crate::compiler::private_p0_s1::check_production_bound(&poly_pcg)?;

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

        if monomorphized.module().has_source_declaration_authority() {
            crate::pcg::source_identity::independently_validate_module_source_authority(
                monomorphized.module(),
            )
            .context("I2A source declaration authority validation failed")?;
        }

        Ok(monomorphized)
    }

    /// Compile a single module and its dependencies
    ///
    /// This is the core recursive compilation function.
    fn compile_module(&mut self, module_path: &Path) -> Result<SurfaceGraph> {
        self.compile_module_impl(module_path, None)
    }

    fn compile_module_with_source_identity(
        &mut self,
        module_path: &Path,
        context: &SourceCompilationIdentityContextV1,
        logical_unit: &LogicalSourceUnitCoordinateV1,
    ) -> Result<SurfaceGraph> {
        self.compile_module_impl(module_path, Some((context, logical_unit)))
    }

    fn compile_module_impl(
        &mut self,
        module_path: &Path,
        source_identity: Option<(
            &SourceCompilationIdentityContextV1,
            &LogicalSourceUnitCoordinateV1,
        )>,
    ) -> Result<SurfaceGraph> {
        let module_path = module_path.canonicalize()?;

        if let Some((_, logical_unit)) = source_identity {
            self.bind_logical_unit_to_path(logical_unit, &module_path)?;
        }

        // Check cache first
        // Note: We can't return cached PCG directly because ProgramCausalGraph doesn't implement Clone
        // For Phase 15 Week 1, we'll recompile each time
        // Later: Implement proper PCG sharing or make it cloneable
        if self.module_cache.contains(&module_path) {
            // Module already compiled as part of this linking session
            // For now, just return an empty PCG (imports are already resolved)
            // Later: Implement proper module sharing
            let mut empty = SurfaceGraph::new();
            if let Some((context, _)) = source_identity {
                empty.source_identity_context = Some(context.clone());
            }
            return Ok(empty);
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

        if let Some((context, logical_unit)) = source_identity {
            Self::attach_source_root_origins(&mut pcg, context, logical_unit)?;
        }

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
            let imported_pcg = if let Some((context, logical_unit)) = source_identity {
                let imported_unit = context.resolve_import(logical_unit, &import.module_path)?;
                self.compile_module_with_source_identity(
                    &import_file_path,
                    context,
                    &imported_unit,
                )?
            } else {
                self.compile_module(&import_file_path)?
            };

            // Merge imported PCG into current PCG
            // Phase 15 Week 1: For now, just add all nodes from imported module
            // Later (Week 2+): We'll implement proper namespacing and selective imports
            Self::validate_root_imports(&imported_pcg)?;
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

    fn bind_logical_unit_to_path(
        &mut self,
        logical_unit: &LogicalSourceUnitCoordinateV1,
        module_path: &Path,
    ) -> Result<()> {
        if let Some(previous) = self
            .identity_unit_paths
            .insert(logical_unit.clone(), module_path.to_path_buf())
            && previous != module_path
        {
            return Err(SourceIdentityError::LogicalUnitPathAlias.into());
        }
        if let Some(previous) = self
            .identity_path_units
            .insert(module_path.to_path_buf(), logical_unit.clone())
            && previous != *logical_unit
        {
            return Err(SourceIdentityError::ParsedPathUnitAlias.into());
        }
        Ok(())
    }

    fn attach_source_root_origins(
        graph: &mut SurfaceGraph,
        context: &SourceCompilationIdentityContextV1,
        logical_unit: &LogicalSourceUnitCoordinateV1,
    ) -> Result<()> {
        graph.source_identity_context = Some(context.clone());
        for &root in &graph.roots {
            let Some(node) = graph.get_node(root) else {
                return Err(SourceIdentityError::MissingSourceRootAuthority.into());
            };
            if matches!(node, SurfaceNode::Import { .. }) {
                continue;
            }
            let SurfaceNode::Structure { head, body, .. } = node else {
                return Err(SourceIdentityError::UnsupportedSourceRoot.into());
            };
            let Some(SurfaceNode::Atom(form)) = graph.get_node(*head) else {
                return Err(SourceIdentityError::UnsupportedSourceRoot.into());
            };
            if form != "fn" || body.len() != 3 {
                return Err(SourceIdentityError::UnsupportedSourceRoot.into());
            }
            let Some(SurfaceNode::Atom(name)) = graph.get_node(body[0]) else {
                return Err(SourceIdentityError::UnsupportedSourceRoot.into());
            };
            let origin = SourceRootDeclarationOriginV1::named_root(
                context,
                logical_unit.clone(),
                name.clone(),
            )?;
            graph.source_root_origins.insert(root, origin);
        }
        Ok(())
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

    /// Import syntax is module input, never an expression or declaration.
    fn validate_root_imports(
        graph: &SurfaceGraph,
    ) -> Result<HashSet<SurfaceId>, SurfaceMergeError> {
        let roots: HashSet<_> = graph.roots.iter().copied().collect();
        let mut imports = HashSet::new();
        for (node, value) in graph.nodes.iter() {
            if matches!(value, SurfaceNode::Import { .. }) {
                if !roots.contains(&node) {
                    return Err(SurfaceMergeError::NonRootImport {
                        node,
                        containing_node: None,
                        source_provenance: graph.provenance[node].clone(),
                    });
                }
                imports.insert(node);
            }
        }
        if !imports.is_empty() {
            for (containing_node, value) in graph.nodes.iter() {
                // Reuse the exhaustive edge authority; a root used as a child
                // is still an expression occurrence and cannot be omitted.
                let mut value = value.clone();
                value.try_remap_children(|node| {
                    if imports.contains(&node) {
                        Err(SurfaceMergeError::NonRootImport {
                            node,
                            containing_node: Some(containing_node),
                            source_provenance: graph.provenance[node].clone(),
                        })
                    } else {
                        Ok(node)
                    }
                })?;
            }
        }
        Ok(imports)
    }

    /// Validates the complete imported topology without mutable target access.
    fn plan_merge(
        target: &SurfaceGraph,
        source: &SurfaceGraph,
    ) -> Result<ValidatedMergePlan, SurfaceMergeError> {
        if target
            .source_identity_context
            .as_ref()
            .map(|value| value.canonical_bytes())
            != source
                .source_identity_context
                .as_ref()
                .map(|value| value.canonical_bytes())
        {
            return Err(SurfaceMergeError::SourceIdentityContextMismatch);
        }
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
        let mut root_origins = Vec::with_capacity(source.source_root_origins.len());
        for &root in &source.roots {
            match source.nodes.get(root) {
                Some(SurfaceNode::Import { .. }) if omitted_imports.contains(&root) => {}
                Some(_) if copied_ids.contains(&root) => {
                    roots.push(root);
                    if source.source_identity_context.is_some() {
                        let origin = source
                            .source_root_origins
                            .get(&root)
                            .cloned()
                            .ok_or(SurfaceMergeError::MissingSourceRootOrigin { root })?;
                        root_origins.push((root, origin));
                    }
                }
                Some(_) | None => {
                    return Err(SurfaceMergeError::MissingImportedRootMapping { root });
                }
            }
        }

        Ok(ValidatedMergePlan {
            nodes,
            roots,
            omitted_imports,
            root_origins,
        })
    }

    /// Publishes a validated merge plan without an expected failure path.
    fn apply_merge(target: &mut SurfaceGraph, plan: ValidatedMergePlan) {
        let ValidatedMergePlan {
            nodes,
            roots,
            omitted_imports,
            root_origins,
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
        for (root, origin) in root_origins {
            target.source_root_origins.insert(id_map[&root], origin);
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
    use crate::pcg::module::DefinitionKind;
    use crate::pcg::source_identity::{
        SourceCompilationIdentityContextV1, SourceDeclarationKindV1, SourceImportIdentityMappingV1,
    };
    use std::fs;

    fn source_context(
        entry: &str,
        imports: Vec<(&str, &[&str], &str)>,
    ) -> SourceCompilationIdentityContextV1 {
        SourceCompilationIdentityContextV1::new(
            vec!["N".into()],
            vec![entry.into()],
            imports
                .into_iter()
                .map(|(importer, edge, imported)| {
                    SourceImportIdentityMappingV1::new(
                        vec![importer.into()],
                        edge.iter().map(|segment| (*segment).to_string()).collect(),
                        vec![imported.into()],
                    )
                    .unwrap()
                })
                .collect(),
        )
        .unwrap()
    }

    fn definition_named(
        module: &crate::pcg::module::MonoCatModule,
        name: &str,
    ) -> crate::pcg::ids::DefId {
        module
            .definitions
            .iter()
            .find_map(|(definition, data)| (data.name == name).then_some(definition))
            .unwrap_or_else(|| panic!("missing definition {name}"))
    }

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
    fn i2a_same_imported_declaration_retains_source_identity_across_entry_contexts() {
        let temp_dir = std::env::temp_dir().join(format!(
            "loom_test_i2a_entry_context_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let unit_b = temp_dir.join("b.loom");
        let unit_a = temp_dir.join("a.loom");
        fs::write(&unit_b, "fn{f,{x},add{x,1}}").unwrap();
        fs::write(&unit_a, "import b\nfn{a,{},f{1}}").unwrap();
        let resolver = || ModuleResolver::with_search_paths(vec![temp_dir.clone()]);

        let standalone = Linker::with_resolver(resolver())
            .link_unclassified_with_source_identity(
                unit_b.to_str().unwrap(),
                source_context("B", Vec::new()),
            )
            .unwrap();
        let imported = Linker::with_resolver(resolver())
            .link_unclassified_with_source_identity(
                unit_a.to_str().unwrap(),
                source_context("A", vec![("A", &["b"], "B")]),
            )
            .unwrap();
        let standalone_f = definition_named(standalone.module(), "f");
        let imported_f = definition_named(imported.module(), "f");

        assert_eq!(
            standalone.module().source_unit_identity_bytes(standalone_f),
            imported.module().source_unit_identity_bytes(imported_f)
        );
        assert_eq!(
            standalone
                .module()
                .source_declaration_identity_bytes(standalone_f),
            imported
                .module()
                .source_declaration_identity_bytes(imported_f)
        );
        assert_ne!(
            standalone
                .module()
                .source_binding_scope_identity_bytes(standalone_f),
            imported
                .module()
                .source_binding_scope_identity_bytes(imported_f)
        );
        assert_ne!(
            standalone
                .module()
                .source_bound_authority_bytes(standalone_f),
            imported.module().source_bound_authority_bytes(imported_f)
        );
        let imported_a = definition_named(imported.module(), "a");
        assert_eq!(
            imported
                .module()
                .source_binding_scope_identity_bytes(imported_a),
            imported
                .module()
                .source_binding_scope_identity_bytes(imported_f)
        );
        assert_ne!(standalone_f.as_u32(), imported_f.as_u32());
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn i2a_relocation_and_declaration_reordering_do_not_perturb_existing_identity() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_i2a_relocation_{}", std::process::id()));
        let first_dir = temp_dir.join("physical-one");
        let second_dir = temp_dir.join("physical-two");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&first_dir).unwrap();
        fs::create_dir_all(&second_dir).unwrap();
        let first = first_dir.join("arbitrary.loom");
        let second = second_dir.join("renamed-file.loom");
        fs::write(&first, "fn{f,{x},add{x,1}}\nfn{g,{},2}").unwrap();
        fs::write(&second, "fn{g,{},2}\nfn{f,{renamed},add{renamed,1}}").unwrap();
        let compile = |path: &Path| {
            Linker::new()
                .link_unclassified_with_source_identity(
                    path.to_str().unwrap(),
                    source_context("Unit", Vec::new()),
                )
                .unwrap()
        };
        let left = compile(&first);
        let right = compile(&second);
        let left_f = definition_named(left.module(), "f");
        let right_f = definition_named(right.module(), "f");
        assert_eq!(
            left.module().source_declaration_identity_bytes(left_f),
            right.module().source_declaration_identity_bytes(right_f)
        );
        assert_eq!(
            left.module().source_bound_authority_bytes(left_f),
            right.module().source_bound_authority_bytes(right_f)
        );
        let left_g = definition_named(left.module(), "g");
        assert_ne!(
            left.module().source_declaration_identity_bytes(left_f),
            left.module().source_declaration_identity_bytes(left_g)
        );
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn i2a_rejects_missing_manifest_edges_duplicate_linked_names_and_anonymous_roots() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_i2a_rejections_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        fs::write(temp_dir.join("b.loom"), "fn{same,{},2}").unwrap();
        fs::write(temp_dir.join("a.loom"), "import b\nfn{same,{},1}").unwrap();
        let resolver = || ModuleResolver::with_search_paths(vec![temp_dir.clone()]);
        let missing = Linker::with_resolver(resolver())
            .link_unclassified_with_source_identity(
                temp_dir.join("a.loom").to_str().unwrap(),
                source_context("A", Vec::new()),
            )
            .unwrap_err();
        assert!(format!("{missing:#}").contains("missing import identity edge"));

        let duplicate = Linker::with_resolver(resolver())
            .link_unclassified_with_source_identity(
                temp_dir.join("a.loom").to_str().unwrap(),
                source_context("A", vec![("A", &["b"], "B")]),
            )
            .unwrap_err();
        assert!(format!("{duplicate:#}").contains("duplicate exact name"));

        let anonymous_path = temp_dir.join("anonymous.loom");
        fs::write(&anonymous_path, "fn{_,{},1}").unwrap();
        let anonymous = Linker::new()
            .link_unclassified_with_source_identity(
                anonymous_path.to_str().unwrap(),
                source_context("Anonymous", Vec::new()),
            )
            .unwrap_err();
        assert!(format!("{anonymous:#}").contains("anonymous top-level"));

        let mut nested = "0".to_string();
        for _ in 0..258 {
            nested = ["fn{_,{},", &nested, "}"].concat();
        }
        let deep_path = temp_dir.join("deep.loom");
        fs::write(&deep_path, ["fn{deep,{},", &nested, "}"].concat()).unwrap();
        let deep = Linker::new()
            .link_unclassified_with_source_identity(
                deep_path.to_str().unwrap(),
                source_context("Deep", Vec::new()),
            )
            .unwrap_err();
        assert!(format!("{deep:#}").contains("I2A lexical depth"));
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn i2a_source_kind_survives_global_initializer_reclassification() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_i2a_source_kind_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source = temp_dir.join("factory.loom");
        let plain_source = temp_dir.join("plain.loom");
        fs::write(&source, "fn{factory,{},fn{inner,{x},add{x,1}}}").unwrap();
        fs::write(&plain_source, "fn{factory,{},1}").unwrap();
        let program = Linker::new()
            .link_unclassified_with_source_identity(
                source.to_str().unwrap(),
                source_context("Factory", Vec::new()),
            )
            .unwrap();
        let factory = definition_named(program.module(), "factory");
        assert_eq!(
            program.module().definitions[factory].kind,
            DefinitionKind::GlobalInitializer
        );
        assert_eq!(
            program.module().source_declaration_kind(factory),
            Some(SourceDeclarationKindV1::NamedRootFunction)
        );
        assert!(
            program
                .module()
                .source_specialization_identity_bytes(factory)
                .unwrap()
                .windows("SEMANTIC_SPECIALIZATION".len())
                .any(|window| window == b"SEMANTIC_SPECIALIZATION")
        );
        assert!(
            program
                .module()
                .source_declaration_identity_bytes(factory)
                .unwrap()
                .windows("SOURCE_DECLARATION".len())
                .any(|window| window == b"SOURCE_DECLARATION")
        );
        let plain = Linker::new()
            .link_unclassified_with_source_identity(
                plain_source.to_str().unwrap(),
                source_context("Factory", Vec::new()),
            )
            .unwrap();
        let plain_factory = definition_named(plain.module(), "factory");
        assert_eq!(
            plain.module().definitions[plain_factory].kind,
            DefinitionKind::Function
        );
        assert_eq!(
            plain
                .module()
                .source_declaration_identity_bytes(plain_factory),
            program.module().source_declaration_identity_bytes(factory)
        );
        assert_eq!(
            plain
                .module()
                .source_executable_identity_bytes(plain_factory),
            program.module().source_executable_identity_bytes(factory)
        );
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn i2a_independent_reconstruction_rejects_removed_origin() {
        let temp_dir = std::env::temp_dir().join(format!(
            "loom_test_i2a_reconstruction_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source = temp_dir.join("main.loom");
        fs::write(&source, "fn{main,{},42}").unwrap();
        let program = Linker::new()
            .link_unclassified_with_source_identity(
                source.to_str().unwrap(),
                source_context("Main", Vec::new()),
            )
            .unwrap();
        let definition = definition_named(program.module(), "main");
        let mut tampered = program.module().clone();
        tampered.source_definition_origins[definition] = None;
        assert!(matches!(
            crate::pcg::source_identity::independently_validate_module_source_authority(
                &tampered
            ),
            Err(SourceIdentityError::MissingDefinitionOrigin(missing)) if missing == definition
        ));
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn i2a_merge_rejects_missing_root_origin_without_partial_publication() {
        let context = source_context("Main", Vec::new());
        let linker = Linker::new();
        let mut target = SurfaceGraph::new();
        target.source_identity_context = Some(context.clone());
        let before = graph_snapshot(&target);
        let mut source = SurfaceGraph::new();
        source.source_identity_context = Some(context);
        let root = source.add_node(SurfaceNode::Atom("missing".into()), SourceAnchor::Synthetic);
        source.mark_as_root(root);
        assert!(matches!(
            linker.merge_pcg(&mut target, &source),
            Err(SurfaceMergeError::MissingSourceRootOrigin { root: missing }) if missing == root
        ));
        assert_eq!(graph_snapshot(&target), before);
        assert!(target.source_root_origins.is_empty());
    }

    #[test]
    fn i2a_logical_unit_and_physical_lookup_relations_are_one_to_one() {
        let unit_a = LogicalSourceUnitCoordinateV1::new(vec!["A".into()]).unwrap();
        let unit_b = LogicalSourceUnitCoordinateV1::new(vec!["B".into()]).unwrap();
        let path_a = PathBuf::from("C:/physical/a.loom");
        let path_b = PathBuf::from("C:/physical/b.loom");

        let mut logical_alias = Linker::new();
        logical_alias
            .bind_logical_unit_to_path(&unit_a, &path_a)
            .unwrap();
        assert!(matches!(
            logical_alias.bind_logical_unit_to_path(&unit_a, &path_b),
            Err(error)
                if error.downcast_ref::<SourceIdentityError>()
                    == Some(&SourceIdentityError::LogicalUnitPathAlias)
        ));

        let mut physical_alias = Linker::new();
        physical_alias
            .bind_logical_unit_to_path(&unit_a, &path_a)
            .unwrap();
        assert!(matches!(
            physical_alias.bind_logical_unit_to_path(&unit_b, &path_a),
            Err(error)
                if error.downcast_ref::<SourceIdentityError>()
                    == Some(&SourceIdentityError::ParsedPathUnitAlias)
        ));
    }

    #[test]
    fn i2a_is_non_authoritative_to_v4_effect_audit_and_drives_private_v5_shadow() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_i2a_nonauthority_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source = temp_dir.join("main.loom");
        fs::write(&source, "fn{main,{},42}").unwrap();
        let source_text = source.to_str().unwrap();

        let old = Linker::new().link_effect_audited(source_text).unwrap();
        let new = Linker::new()
            .link_effect_audited_with_source_identity(
                source_text,
                source_context("Main", Vec::new()),
            )
            .unwrap();
        assert_eq!(old.program_identity_bytes(), new.program_identity_bytes());
        assert_eq!(old.evidence_manifest_bytes(), new.evidence_manifest_bytes());
        assert_eq!(old.readiness_counts(), new.readiness_counts());

        let monomorphized = Linker::new()
            .link_unclassified_with_source_identity(source_text, source_context("Main", Vec::new()))
            .unwrap();
        let erased =
            crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
                .unwrap();
        let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
        let materialized =
            crate::compiler::callable_materialization::CallableMaterialization::run(typed).unwrap();
        crate::compiler::callable_materialization::validate_private_v5_usage_authority_shadow(
            &materialized,
        )
        .unwrap();
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn path_only_v4_entry_never_synthesizes_i2a_authority() {
        let temp_dir =
            std::env::temp_dir().join(format!("loom_test_i2a_path_only_{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();
        let source = temp_dir.join("main.loom");
        fs::write(&source, "fn{main,{},42}").unwrap();
        let program = Linker::new()
            .link_unclassified(source.to_str().unwrap())
            .unwrap();
        assert!(!program.module().has_source_declaration_authority());
        assert!(
            crate::pcg::source_identity::independently_validate_module_source_authority(
                program.module()
            )
            .is_err()
        );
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

#[cfg(test)]
#[path = "linker/cp010_tests.rs"]
mod cp010_tests;
