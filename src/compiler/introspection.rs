// src/compiler/introspection.rs
// Compiler Introspection - Week 12 Days 1-2
//
// Structured logging and reporting for compiler analysis phases

use serde::{Deserialize, Serialize};
use std::fmt;

/// Introspection report for CompTime{} block optimization
///
/// Captures all decisions made during Level 1 (Pathfinder) optimization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComptimeIntrospection {
    /// Node ID of the CompTime{} block
    pub block_node_id: usize,

    /// Node ID of the expression being optimized
    pub expr_node_id: usize,

    /// Detected fusion opportunities
    pub fusion_opportunities: Vec<FusionOpportunity>,

    /// Matroid analysis result
    pub matroid_analysis: Option<MatroidAnalysis>,

    /// Transformations that were applied
    pub applied_transformations: Vec<AppliedTransformation>,

    /// Final optimization metrics
    pub metrics: OptimizationMetrics,
}

/// A detected opportunity for operation fusion
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FusionOpportunity {
    /// Unique ID for this opportunity
    pub id: usize,

    /// Type of fusion (map-map, filter-filter, map-filter, etc.)
    pub fusion_type: String,

    /// Source operation node IDs
    pub source_nodes: Vec<usize>,

    /// Estimated benefit (higher = better)
    pub estimated_benefit: f64,

    /// Why this fusion is beneficial
    pub rationale: String,

    /// Whether this fusion was selected
    pub selected: bool,

    /// If not selected, why not?
    pub rejection_reason: Option<String>,
}

/// Matroid/Greedoid analysis for transformation selection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatroidAnalysis {
    /// Total number of transformation candidates
    pub total_candidates: usize,

    /// Number selected by greedy algorithm
    pub selected_count: usize,

    /// Number rejected
    pub rejected_count: usize,

    /// Number of independence checks performed
    pub independence_checks: usize,

    /// Greedy selection sequence (order matters!)
    pub greedy_choices: Vec<GreedyChoice>,
}

/// One choice made by the greedy algorithm
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreedyChoice {
    /// Iteration number
    pub iteration: usize,

    /// Transformation selected
    pub transformation: String,

    /// Node ID where transformation applies
    pub node_id: usize,

    /// Weight before selection
    pub weight_before: f64,

    /// Weight after selection (may be boosted)
    pub weight_after: f64,
}

/// A transformation that was successfully applied
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedTransformation {
    /// Transformation name
    pub name: String,

    /// Node ID where transformation was applied
    pub node_id: usize,

    /// Resulting node ID after transformation
    pub result_node_id: usize,

    /// Recursion scheme (if applicable)
    pub recursion_scheme: Option<String>,
}

/// Optimization metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationMetrics {
    /// Number of operations before optimization
    pub operations_before: usize,

    /// Number of operations after optimization
    pub operations_after: usize,

    /// Number of intermediate allocations eliminated
    pub allocations_eliminated: usize,

    /// Estimated speedup (if measurable)
    pub estimated_speedup: Option<f64>,

    // Phase 10: Semantic pattern detection metrics
    /// Number of semantic patterns detected (Phase 10)
    #[serde(default)]
    pub semantic_patterns_detected: usize,

    /// Number of algebraic transformations applied (Phase 10)
    #[serde(default)]
    pub algebraic_transforms: usize,

    /// Time spent on optimization in milliseconds (Phase 10)
    #[serde(default)]
    pub optimization_time_ms: u128,

    /// Complexity before optimization (e.g., "O(n)", "O(n²)") (Phase 10)
    #[serde(default)]
    pub naive_complexity: String,

    /// Complexity after optimization (e.g., "O(1)", "O(n)") (Phase 10)
    #[serde(default)]
    pub optimized_complexity: String,
}

impl fmt::Display for ComptimeIntrospection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "\n╔═══════════════════════════════════════════════════════════════╗"
        )?;
        writeln!(
            f,
            "║          CompTime{{}} Block Analysis (Node {})            ║",
            self.block_node_id
        )?;
        writeln!(
            f,
            "╚═══════════════════════════════════════════════════════════════╝\n"
        )?;

        // Fusion opportunities
        writeln!(
            f,
            "📊 Detected {} Fusion Opportunities:",
            self.fusion_opportunities.len()
        )?;
        for opp in &self.fusion_opportunities {
            writeln!(
                f,
                "  [{}] {} (benefit: {:.2})",
                opp.id, opp.fusion_type, opp.estimated_benefit
            )?;
            writeln!(f, "      Nodes: {:?}", opp.source_nodes)?;
            writeln!(f, "      Rationale: {}", opp.rationale)?;
            if opp.selected {
                writeln!(f, "      ✅ SELECTED")?;
            } else if let Some(reason) = &opp.rejection_reason {
                writeln!(f, "      ❌ REJECTED: {}", reason)?;
            }
            writeln!(f)?;
        }

        // Matroid analysis
        if let Some(matroid) = &self.matroid_analysis {
            writeln!(f, "\n🔬 Greedoid Analysis:")?;
            writeln!(f, "  Total Candidates: {}", matroid.total_candidates)?;
            writeln!(f, "  Selected: {}", matroid.selected_count)?;
            writeln!(f, "  Rejected: {}", matroid.rejected_count)?;
            writeln!(f, "  Independence Checks: {}", matroid.independence_checks)?;

            writeln!(f, "\n  Greedy Selection Sequence:")?;
            for choice in &matroid.greedy_choices {
                writeln!(
                    f,
                    "    [{}] {} @ node {} (weight: {:.2} → {:.2})",
                    choice.iteration,
                    choice.transformation,
                    choice.node_id,
                    choice.weight_before,
                    choice.weight_after
                )?;
            }
        }

        // Applied transformations
        writeln!(
            f,
            "\n🔧 Applied {} Transformations:",
            self.applied_transformations.len()
        )?;
        for trans in &self.applied_transformations {
            write!(f, "  {} @ node {}", trans.name, trans.node_id)?;
            if let Some(ref scheme) = trans.recursion_scheme {
                write!(f, " ({})", scheme)?;
            }
            writeln!(f, " → node {}", trans.result_node_id)?;
        }

        // Metrics
        writeln!(f, "\n📈 Optimization Metrics:")?;
        writeln!(
            f,
            "  Operations: {} → {}",
            self.metrics.operations_before, self.metrics.operations_after
        )?;
        writeln!(
            f,
            "  Allocations Eliminated: {}",
            self.metrics.allocations_eliminated
        )?;
        if let Some(speedup) = self.metrics.estimated_speedup {
            writeln!(f, "  Estimated Speedup: {:.2}x", speedup)?;
        }

        Ok(())
    }
}

/// Code generation events for debugging closure/lambda compilation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CodegenEvent {
    /// A captured variable is stored in closure environment during closure creation
    CaptureStore {
        lambda_node: usize,
        var_name: String,
        value_repr: String,
        env_offset: usize,
    },
    /// A captured variable is loaded from environment inside lambda function
    CaptureLoad {
        lambda_node: usize,
        var_name: String,
        env_offset: usize,
        loaded_value_repr: String,
    },
    /// A parameter is passed to lambda function
    ParamPass {
        lambda_node: usize,
        param_name: String,
        value_repr: String,
        location: String, // "Register RDI", "Stack offset -16", etc.
    },
    /// A closure object is created
    ClosureCreate {
        lambda_node: usize,
        fn_ptr_repr: String,
        env_ptr_repr: String,
        num_captures: usize,
    },
    /// A closure is invoked
    ClosureCall {
        lambda_node: usize,
        closure_obj_repr: String,
        args_repr: Vec<String>,
    },
    /// Lambda function is pre-generated
    LambdaPreGenerate {
        lambda_node: usize,
        num_params: usize,
        num_captures: usize,
        func_id_repr: String,
    },
}

/// Code generation introspection report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodegenIntrospection {
    /// All codegen events in chronological order
    pub events: Vec<CodegenEvent>,
}

impl CodegenIntrospection {
    pub fn new() -> Self {
        Self { events: Vec::new() }
    }

    pub fn add_event(&mut self, event: CodegenEvent) {
        self.events.push(event);
    }
}

impl fmt::Display for CodegenIntrospection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "\n╔═══════════════════════════════════════════════════════════════╗"
        )?;
        writeln!(
            f,
            "║                 Code Generation Events                        ║"
        )?;
        writeln!(
            f,
            "╚═══════════════════════════════════════════════════════════════╝\n"
        )?;

        for (i, event) in self.events.iter().enumerate() {
            writeln!(f, "[{}] {:?}", i, event)?;
        }

        Ok(())
    }
}

/// Global introspection collector
///
/// Accumulates introspection data during compilation for later reporting
pub struct IntrospectionCollector {
    /// CompTime block analyses
    pub comptime_reports: Vec<ComptimeIntrospection>,

    /// Code generation events
    pub codegen_report: CodegenIntrospection,

    /// Whether introspection is enabled
    enabled: bool,
}

impl IntrospectionCollector {
    /// Create a new collector
    pub fn new(enabled: bool) -> Self {
        Self {
            comptime_reports: Vec::new(),
            codegen_report: CodegenIntrospection::new(),
            enabled,
        }
    }

    /// Add a CompTime analysis report
    pub fn add_comptime_report(&mut self, report: ComptimeIntrospection) {
        if self.enabled {
            self.comptime_reports.push(report);
        }
    }

    /// Add a code generation event
    pub fn add_codegen_event(&mut self, event: CodegenEvent) {
        if self.enabled {
            self.codegen_report.add_event(event);
        }
    }

    /// Get all CompTime reports
    pub fn comptime_reports(&self) -> &[ComptimeIntrospection] {
        &self.comptime_reports
    }

    /// Get codegen report
    pub fn codegen_report(&self) -> &CodegenIntrospection {
        &self.codegen_report
    }

    /// Check if any reports were collected
    pub fn has_reports(&self) -> bool {
        !self.comptime_reports.is_empty() || !self.codegen_report.events.is_empty()
    }

    /// Print all reports to stdout
    pub fn print_reports(&self) {
        for report in &self.comptime_reports {
            println!("{}", report);
        }
        if !self.codegen_report.events.is_empty() {
            println!("{}", self.codegen_report);
        }
    }

    /// Export reports to JSON
    pub fn to_json(&self) -> serde_json::Result<String> {
        #[derive(Serialize)]
        struct AllReports<'a> {
            comptime: &'a [ComptimeIntrospection],
            codegen: &'a CodegenIntrospection,
        }
        let all = AllReports {
            comptime: &self.comptime_reports,
            codegen: &self.codegen_report,
        };
        serde_json::to_string_pretty(&all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_introspection_display() {
        let report = ComptimeIntrospection {
            block_node_id: 42,
            expr_node_id: 43,
            fusion_opportunities: vec![FusionOpportunity {
                id: 1,
                fusion_type: "map-map".to_string(),
                source_nodes: vec![44, 45],
                estimated_benefit: 10.0,
                rationale: "Eliminates intermediate list".to_string(),
                selected: true,
                rejection_reason: None,
            }],
            matroid_analysis: None,
            applied_transformations: vec![],
            metrics: OptimizationMetrics {
                operations_before: 3,
                operations_after: 2,
                allocations_eliminated: 1,
                estimated_speedup: Some(2.0),
                semantic_patterns_detected: 0,       // Phase 10
                algebraic_transforms: 0,             // Phase 10
                optimization_time_ms: 0,             // Phase 10
                naive_complexity: String::new(),     // Phase 10
                optimized_complexity: String::new(), // Phase 10
            },
        };

        let output = format!("{}", report);
        assert!(output.contains("CompTime"));
        assert!(output.contains("map-map"));
        assert!(output.contains("SELECTED"));
    }
}
