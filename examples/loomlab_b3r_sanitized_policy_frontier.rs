use Loom::loomlab::atomic_metric::ExecutorBudget;
use Loom::loomlab::experiment::{
    B3rPhysicalEvaluationConfig, B3rProgressLog, build_b3r_coordinator_smoke_report,
    build_b3r_policy_report_with_progress, publish_b3r_json_atomically,
};
use Loom::loomlab::metrics::WorkUnits;
use Loom::loomlab::tsp::TspCorpusConfig;
use std::num::NonZeroUsize;
use std::path::Path;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let coordinator_smoke = args.iter().any(|arg| arg == "--coordinator-smoke");
    let default_output = if coordinator_smoke {
        "target/loomlab-b3r-coordinator-smoke.json"
    } else {
        "target/loomlab-atomic-metric-b3r.json"
    };
    let output = option(&args, "--output").unwrap_or_else(|| default_output.into());
    let config = TspCorpusConfig::structural_extremes_v2();
    let budget = ExecutorBudget {
        max_states_expanded: 20,
        max_admissible_actions_measured: 10_000_000,
        max_metric_work: WorkUnits(1_000_000_000),
        max_frontier_states: 1,
        wall_clock_timeout: None,
    };
    let progress = B3rProgressLog::stderr();
    if coordinator_smoke {
        let workers = option(&args, "--workers")
            .map(|value| value.parse::<usize>().expect("positive worker count"))
            .and_then(NonZeroUsize::new)
            .unwrap_or_else(|| NonZeroUsize::new(2).unwrap());
        let report = build_b3r_coordinator_smoke_report(
            &config,
            budget,
            B3rPhysicalEvaluationConfig {
                schedule_version: 1,
                workers,
            },
            progress,
        )
        .expect("reduced non-scientific B3r coordinator smoke report");
        publish_b3r_json_atomically(Path::new(&output), &report, progress)
            .expect("atomically publish B3r coordinator smoke report");
    } else {
        let report = build_b3r_policy_report_with_progress(&config, budget, progress)
            .expect("deterministic discovery-only B3r policy report");
        publish_b3r_json_atomically(Path::new(&output), &report, progress)
            .expect("atomically publish B3r policy report");
    }
}

fn option(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
