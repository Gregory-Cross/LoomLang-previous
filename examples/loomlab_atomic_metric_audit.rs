use Loom::loomlab::atomic_metric::AtomicMetricKey;
use Loom::loomlab::experiment::{MetricAuditSpec, audit_discovery_metric_kernels};
use Loom::loomlab::tsp::TspCorpusConfig;
use std::fs;
use std::path::Path;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let output = option(&args, "--output")
        .unwrap_or_else(|| "target/loomlab-atomic-metric-audit.json".into());
    let profile = option(&args, "--profile").unwrap_or_else(|| "structural-v2".into());
    let config = match profile.as_str() {
        "smoke" => TspCorpusConfig::ci_smoke(),
        "research" => TspCorpusConfig::research_baseline(),
        "structural-v2" => TspCorpusConfig::structural_extremes_v2(),
        other => {
            panic!("unsupported profile `{other}`; expected smoke, research, or structural-v2")
        }
    };
    let specs = AtomicMetricKey::ALL.map(MetricAuditSpec::for_metric);
    let report = audit_discovery_metric_kernels(&config, &specs)
        .expect("deterministic independent metric-kernel audit");
    if let Some(parent) = Path::new(&output).parent() {
        fs::create_dir_all(parent).expect("create report directory");
    }
    fs::write(
        &output,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&report).expect("serialize metric-kernel audit")
        ),
    )
    .expect("write metric-kernel audit");
}

fn option(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
