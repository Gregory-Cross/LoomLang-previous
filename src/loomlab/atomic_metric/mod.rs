//! Metric-guided Track B reference execution.
//!
//! This module owns only a universal legal transition machine. Named TSP
//! heuristics, their traces, and exact-oracle decisions are deliberately absent.
//! Implements `impl:LAB-ATOMIC-TRACK-ISOLATION`.

mod action_metrics;
mod edge_knowledge;
mod executor;
mod policy;
mod sanitized_policy;
mod selected_mst;

pub use action_metrics::*;
pub use edge_knowledge::*;
pub use executor::*;
pub use policy::*;
pub use sanitized_policy::*;
pub use selected_mst::*;

#[cfg(test)]
mod dependency_firewall {
    use std::fs;
    use std::path::Path;

    fn rust_sources(root: &Path, sources: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(root).expect("Track B source directory must be readable") {
            let path = entry.expect("Track B source entry must be readable").path();
            if path.is_dir() {
                rust_sources(&path, sources);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                sources.push(path);
            }
        }
    }

    #[test]
    fn track_b_source_does_not_import_named_heuristics_or_oracle_decisions() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/loomlab/atomic_metric");
        let mut sources = Vec::new();
        rust_sources(&root, &mut sources);
        sources.sort();
        let forbidden = [
            ["tsp::", "heuristics"].concat(),
            ["TspDecision", "Operator"].concat(),
            ["run_grounded_", "heuristic"].concat(),
            ["SelectorDecision", "Trace"].concat(),
            ["held_", "karp"].concat(),
            ["ExactTour", "Solution"].concat(),
            ["OracleEdge", "SupportLabel"].concat(),
            ["support_labels", "_by_edge"].concat(),
        ];
        for path in sources {
            let source = fs::read_to_string(&path).expect("Track B source must be UTF-8");
            for forbidden in &forbidden {
                assert!(
                    !source.contains(forbidden),
                    "Track B dependency firewall rejected `{forbidden}` in {}",
                    path.display()
                );
            }
        }
    }
}
