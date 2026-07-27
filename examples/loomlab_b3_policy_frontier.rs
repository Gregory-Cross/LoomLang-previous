use Loom::loomlab::atomic_metric::ExecutorBudget;
use Loom::loomlab::experiment::build_b3_policy_report;
use Loom::loomlab::metrics::WorkUnits;
use Loom::loomlab::tsp::TspCorpusConfig;
use std::fs;
use std::path::Path;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let output = option(&args, "--output")
        .unwrap_or_else(|| "target/loomlab-atomic-metric-b3-review.json".into());
    let report = build_b3_policy_report(
        &TspCorpusConfig::structural_extremes_v2(),
        ExecutorBudget {
            max_states_expanded: 20,
            max_admissible_actions_measured: 10_000_000,
            max_metric_work: WorkUnits(1_000_000_000),
            max_frontier_states: 1,
            wall_clock_timeout: None,
        },
    )
    .expect("deterministic discovery-only B3 policy report");
    if let Some(parent) = Path::new(&output).parent() {
        fs::create_dir_all(parent).expect("create report directory");
    }
    fs::write(
        &output,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&report).expect("serialize B3 policy report")
        ),
    )
    .expect("write B3 policy report");
}

fn option(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
