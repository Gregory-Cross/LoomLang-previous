// src/compiler/module_resolver.rs
// Phase 15 Week 1 Day 2: Module Path Resolution
//
// Maps dotted import paths to filesystem paths:
//   import stdlib.implementations.collections
//   → stdlib/implementations/collections.loom
//
// Design: Explicit 1:1 mapping (GB's decision #4)
// - No magic, no fallbacks, no guessing
// - Searches in: current directory, stdlib directory
// - Returns absolute path or error

use anyhow::{Result, anyhow};
use std::path::{Path, PathBuf};

/// Module resolver configuration
pub struct ModuleResolver {
    /// Search paths for module resolution (in order of priority)
    search_paths: Vec<PathBuf>,
}

impl ModuleResolver {
    /// Create a new ModuleResolver with default search paths
    ///
    /// Default search paths:
    /// 1. Current directory (for local imports)
    /// 2. stdlib directory (for stdlib imports)
    pub fn new() -> Self {
        let mut search_paths = Vec::new();

        // 1. Current directory
        if let Ok(current_dir) = std::env::current_dir() {
            search_paths.push(current_dir);
        }

        // 2. stdlib directory (relative to current directory)
        // Note: In production, this should be configured via environment variable
        // or installation path, but for now we assume stdlib/ is in the project root
        if let Ok(current_dir) = std::env::current_dir() {
            let stdlib_path = current_dir.join("stdlib");
            if stdlib_path.exists() {
                search_paths.push(stdlib_path);
            }
        }

        Self { search_paths }
    }

    /// Create a ModuleResolver with custom search paths
    pub fn with_search_paths(search_paths: Vec<PathBuf>) -> Self {
        Self { search_paths }
    }

    /// Add a search path to the resolver
    pub fn add_search_path(&mut self, path: PathBuf) {
        self.search_paths.push(path);
    }

    /// Resolve a module path to an absolute filesystem path
    ///
    /// Maps dotted path to file path:
    ///   ["stdlib", "implementations", "collections"]
    ///   → stdlib/implementations/collections.loom
    ///
    /// Searches in order:
    /// 1. Current directory
    /// 2. stdlib directory
    ///
    /// Returns the first matching file found.
    pub fn resolve(&self, module_path: &[String]) -> Result<PathBuf> {
        if module_path.is_empty() {
            return Err(anyhow!("Empty module path"));
        }

        // Convert dotted path to filesystem path
        // ["stdlib", "implementations", "collections"] → "stdlib/implementations/collections.loom"
        let mut relative_path = PathBuf::new();
        for component in module_path {
            relative_path.push(component);
        }
        relative_path.set_extension("loom");

        // Search in each search path
        for search_path in &self.search_paths {
            let candidate = search_path.join(&relative_path);

            if candidate.exists() && candidate.is_file() {
                // Found it! Return absolute path
                return Ok(candidate.canonicalize()?);
            }
        }

        // Not found in any search path
        Err(anyhow!(
            "Module '{}' not found in search paths:\n{}",
            module_path.join("."),
            self.search_paths
                .iter()
                .map(|p| format!("  - {}", p.display()))
                .collect::<Vec<_>>()
                .join("\n")
        ))
    }

    /// Resolve a module path relative to a specific base directory
    ///
    /// This is useful for resolving imports relative to the file containing them.
    /// For example, if `src/foo/bar.loom` contains `import baz`, we want to search:
    /// 1. src/foo/baz.loom (relative to bar.loom)
    /// 2. Standard search paths
    pub fn resolve_relative_to(&self, module_path: &[String], base_dir: &Path) -> Result<PathBuf> {
        if module_path.is_empty() {
            return Err(anyhow!("Empty module path"));
        }

        // Convert dotted path to filesystem path
        let mut relative_path = PathBuf::new();
        for component in module_path {
            relative_path.push(component);
        }
        relative_path.set_extension("loom");

        // Try relative to base directory first
        let candidate = base_dir.join(&relative_path);
        if candidate.exists() && candidate.is_file() {
            return Ok(candidate.canonicalize()?);
        }

        // Fall back to standard search paths
        self.resolve(module_path)
    }

    /// Get the list of search paths (for debugging)
    pub fn search_paths(&self) -> &[PathBuf] {
        &self.search_paths
    }
}

impl Default for ModuleResolver {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_resolve_module_path() {
        // Create temporary directory structure for testing
        let temp_dir = std::env::temp_dir().join("loom_test_modules");
        let _ = fs::remove_dir_all(&temp_dir); // Clean up from previous runs
        fs::create_dir_all(&temp_dir).unwrap();

        // Create test module: foo/bar/baz.loom
        let module_dir = temp_dir.join("foo").join("bar");
        fs::create_dir_all(&module_dir).unwrap();
        fs::write(module_dir.join("baz.loom"), "// test module").unwrap();

        // Create resolver with temp_dir as search path
        let resolver = ModuleResolver::with_search_paths(vec![temp_dir.clone()]);

        // Test resolution
        let module_path = vec!["foo".to_string(), "bar".to_string(), "baz".to_string()];
        let result = resolver.resolve(&module_path);

        assert!(result.is_ok(), "Expected module resolution to succeed");
        let resolved = result.unwrap();
        assert!(
            resolved.ends_with("baz.loom"),
            "Expected path to end with baz.loom"
        );

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_resolve_nonexistent_module() {
        let temp_dir = std::env::temp_dir().join("loom_test_modules_empty");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        let resolver = ModuleResolver::with_search_paths(vec![temp_dir.clone()]);

        let module_path = vec!["nonexistent".to_string(), "module".to_string()];
        let result = resolver.resolve(&module_path);

        assert!(
            result.is_err(),
            "Expected resolution to fail for nonexistent module"
        );

        // Clean up
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_empty_module_path() {
        let resolver = ModuleResolver::new();
        let result = resolver.resolve(&[]);
        assert!(result.is_err(), "Expected error for empty module path");
    }
}
