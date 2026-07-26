use Loom::loomlab::experiment::build_policy_induction_readiness_report;
use Loom::loomlab::tsp::TspCorpusConfig;
use std::fs;
use std::path::Path;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let output = option(&args, "--output")
        .unwrap_or_else(|| "target/loomlab-tsp-policy-readiness.json".into());
    let profile = option(&args, "--profile").unwrap_or_else(|| "research".into());
    let config = match profile.as_str() {
        "smoke" => TspCorpusConfig::ci_smoke(),
        "research" => TspCorpusConfig::research_baseline(),
        "structural-v2" => TspCorpusConfig::structural_extremes_v2(),
        other => {
            panic!("unsupported profile `{other}`; expected smoke, research, or structural-v2")
        }
    };
    let report = build_policy_induction_readiness_report(&config)
        .expect("deterministic policy-induction readiness report");
    if let Some(parent) = Path::new(&output).parent() {
        fs::create_dir_all(parent).expect("create report directory");
    }
    fs::write(
        &output,
        format!(
            "{}\n",
            serde_json::to_string_pretty(&report).expect("serialize readiness report")
        ),
    )
    .expect("write readiness report");
}

fn option(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
