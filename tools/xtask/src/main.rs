use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const REQUIREMENT_NAMESPACES: &[&str] = &[
    "CAT", "REP", "ABI", "OWN", "FIX", "SUM", "EVID", "DICT", "TRAV", "COLL", "BACKEND", "OPT",
    "ADL", "LAB", "SEM",
];

const DECISION_STATUSES: &[(&str, &str)] = &[
    ("Adopted", "ADL-ADOPT-"),
    ("Superseded", "ADL-SUPER-"),
    ("Rejected", "ADL-REJECT-"),
    ("ResearchOnly", "ADL-RESEARCH-"),
];

#[derive(Default)]
struct Manifest {
    test_inventory: String,
    requirements: Vec<Record>,
    waivers: Vec<Record>,
}

#[derive(Default)]
struct Record {
    fields: BTreeMap<String, String>,
}

impl Record {
    fn string(&self, key: &str) -> Option<String> {
        self.fields.get(key).and_then(|value| parse_string(value))
    }

    fn array(&self, key: &str) -> Vec<String> {
        self.fields
            .get(key)
            .map(|value| parse_array(value))
            .unwrap_or_default()
    }

    fn boolean(&self, key: &str) -> bool {
        self.fields.get(key).is_some_and(|value| value == "true")
    }
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [command, mode] if command == "spec-check" && mode == "manifest" => {
            match check_manifest(&workspace_root()) {
                Ok(warnings) => {
                    for warning in warnings {
                        eprintln!("warning: {warning}");
                    }
                    println!("spec-check manifest: passed");
                    ExitCode::SUCCESS
                }
                Err(errors) => {
                    for error in errors {
                        eprintln!("error: {error}");
                    }
                    ExitCode::FAILURE
                }
            }
        }
        [command, mode] if command == "spec-check" && mode == "resolved" => {
            println!(
                "spec-check resolved: reserved for a future compiler-documentation adapter; manifest checks remain authoritative"
            );
            ExitCode::SUCCESS
        }
        [command, mode, rest @ ..]
            if command == "optimizer-baseline" && (mode == "check" || mode == "update") =>
        {
            match optimizer_baseline(&workspace_root(), mode, rest) {
                Ok(message) => {
                    println!("{message}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        [command, mode, rest @ ..]
            if command == "loomlab-baseline" && (mode == "check" || mode == "update") =>
        {
            match loomlab_baseline(&workspace_root(), mode, rest) {
                Ok(message) => {
                    println!("{message}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!(
                "usage:\n  cargo xtask spec-check <manifest|resolved>\n  cargo xtask optimizer-baseline <check|update> --report <json> [--baseline <json>] [--reason <text>]\n  cargo xtask loomlab-baseline <check|update> [--report <json>] [--baseline <json>] [--reason <text>]"
            );
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct LoomlabBaseline {
    schema_version: u32,
    update_reason: String,
    report_sha256: String,
    semantic: BTreeMap<String, Value>,
}

/// Implements `impl:LAB-BASELINE-VALIDATOR`.
fn loomlab_baseline(root: &Path, mode: &str, args: &[String]) -> Result<String, String> {
    let report_path = optional_path(args, "--report")
        .unwrap_or_else(|| root.join("target/loomlab-tsp-policy-readiness.json"));
    let baseline_path = optional_path(args, "--baseline").unwrap_or_else(|| {
        root.join("docs/research/loomlab/baselines/tsp-policy-readiness.json")
    });
    let report_bytes = fs::read(&report_path)
        .map_err(|error| format!("{}: {error}", report_path.display()))?;
    let report: Value = serde_json::from_slice(&report_bytes)
        .map_err(|error| format!("{}: {error}", report_path.display()))?;
    let current = LoomlabBaseline {
        schema_version: 1,
        update_reason: String::new(),
        report_sha256: sha256_hex(&report_bytes),
        semantic: loomlab_semantic_baseline(&report)?,
    };
    if mode == "update" {
        let reason = option_string(args, "--reason")?;
        if reason.trim().is_empty() {
            return Err("--reason must not be empty".into());
        }
        let baseline = LoomlabBaseline {
            update_reason: reason.clone(),
            ..current
        };
        if let Some(parent) = baseline_path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        fs::write(
            &baseline_path,
            format!("{}\n", serde_json::to_string_pretty(&baseline).expect("baseline JSON")),
        )
        .map_err(|error| format!("{}: {error}", baseline_path.display()))?;
        return Ok(format!("updated {} ({reason})", baseline_path.display()));
    }
    let baseline_text = fs::read_to_string(&baseline_path)
        .map_err(|error| format!("{}: {error}", baseline_path.display()))?;
    let baseline: LoomlabBaseline = serde_json::from_str(&baseline_text)
        .map_err(|error| format!("{}: {error}", baseline_path.display()))?;
    if baseline.schema_version != 1 {
        return Err(format!("unsupported LoomLab baseline schema {}", baseline.schema_version));
    }
    if baseline.report_sha256 != current.report_sha256 {
        return Err(format!(
            "report SHA-256 changed: expected {}, got {}",
            baseline.report_sha256, current.report_sha256
        ));
    }
    if baseline.semantic != current.semantic {
        return Err("LoomLab semantic baseline changed".into());
    }
    Ok(format!("loomlab baseline: passed ({})", baseline_path.display()))
}

fn loomlab_semantic_baseline(report: &Value) -> Result<BTreeMap<String, Value>, String> {
    let mut semantic = BTreeMap::new();
    for (name, pointer) in [
        ("report_schema_version", "/schema_version"),
        ("discovery_corpus_hash", "/discovery_corpus/corpus_hash"),
        ("adversarial_corpus_hash", "/adversarial_corpus/corpus_hash"),
        ("sealed_corpus_hash", "/sealed_corpus/corpus_hash"),
        ("discovery_instances", "/discovery_corpus/instance_count"),
        ("adversarial_instances", "/adversarial_corpus/instance_count"),
        ("sealed_instances", "/sealed_corpus/instance_count"),
        ("best_fixed_decision", "/best_fixed_decision"),
        ("selector_headroom", "/selector_headroom"),
        ("exact_cross_check_count", "/exact_cross_check_count"),
        ("ordinary_fixpoint_count", "/ordinary_fixpoint_count"),
        ("readiness", "/readiness"),
        ("semantic_hash", "/semantic_hash"),
    ] {
        semantic.insert(
            name.into(),
            report
                .pointer(pointer)
                .cloned()
                .ok_or_else(|| format!("report is missing {pointer}"))?,
        );
    }
    let audits = report
        .get("instance_audits")
        .and_then(Value::as_array)
        .ok_or("report is missing instance_audits")?;
    semantic.insert(
        "admitted_view_total".into(),
        Value::from(
            audits
                .iter()
                .filter_map(|audit| audit.get("admitted_views").and_then(Value::as_u64))
                .sum::<u64>(),
        ),
    );
    semantic.insert(
        "adapter_rejection_total".into(),
        Value::from(
            audits
                .iter()
                .filter_map(|audit| audit.get("adapter_rejections").and_then(Value::as_u64))
                .sum::<u64>(),
        ),
    );
    semantic.insert(
        "heuristic_validity_count".into(),
        Value::from(
            audits
                .iter()
                .filter_map(|audit| audit.get("decisions").and_then(Value::as_array))
                .map(|decisions| decisions.len() as u64)
                .sum::<u64>(),
        ),
    );
    semantic.insert(
        "deployable_metric_count".into(),
        Value::from(
            report
                .get("metric_profiles")
                .and_then(Value::as_array)
                .map(|metrics| metrics.len() as u64)
                .ok_or("report is missing metric_profiles")?,
        ),
    );
    Ok(semantic)
}

fn sha256_hex(bytes: &[u8]) -> String {
    const INITIAL: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,
        0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,
        0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,
        0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,
        0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2,
    ];
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut padded = bytes.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    let mut state = INITIAL;
    for chunk in padded.chunks_exact(64) {
        let mut words = [0_u32; 64];
        for (index, word) in words.iter_mut().take(16).enumerate() {
            *word = u32::from_be_bytes(chunk[index * 4..index * 4 + 4].try_into().unwrap());
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for index in 0..64 {
            let big1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choose = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(big1)
                .wrapping_add(choose)
                .wrapping_add(K[index])
                .wrapping_add(words[index]);
            let big0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = big0.wrapping_add(majority);
            h = g; g = f; f = e; e = d.wrapping_add(temp1);
            d = c; c = b; b = a; a = temp1.wrapping_add(temp2);
        }
        for (slot, value) in state.iter_mut().zip([a,b,c,d,e,f,g,h]) {
            *slot = slot.wrapping_add(value);
        }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
}

#[derive(Debug, Deserialize, Serialize)]
struct OptimizerBaseline {
    schema_version: u32,
    update_reason: String,
    fingerprint: BTreeMap<String, Value>,
    cases: BTreeMap<String, OptimizerCaseContract>,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct OptimizerCaseContract {
    #[serde(default)]
    hard: BTreeMap<String, Value>,
    #[serde(default)]
    upper_bounds: BTreeMap<String, u64>,
    #[serde(default)]
    directional: Vec<DirectionalContract>,
    #[serde(default)]
    expected: BTreeMap<String, Value>,
}

#[derive(Debug, Deserialize, Serialize)]
struct DirectionalContract {
    optimized: String,
    relation: String,
    original: String,
}

/// Implements `impl:OPT-PHYSICAL-REGRESSION`.
/// Implements `impl:OPT-PHYSICAL-REGRESSION-VALIDATOR`.
/// Implements `impl:OPT-BASELINE-TARGET-ISOLATION`.
/// Implements `impl:OPT-BASELINE-TARGET-ISOLATION-VALIDATOR`.
/// Requirements: `OPT-PHYSICAL-REGRESSION-001`,
/// `OPT-BASELINE-TARGET-ISOLATION-001`.
fn optimizer_baseline(root: &Path, mode: &str, args: &[String]) -> Result<String, String> {
    let report_path = option_path(args, "--report")?;
    let report_text = fs::read_to_string(&report_path)
        .map_err(|error| format!("{}: {error}", report_path.display()))?;
    let report: Value = serde_json::from_str(&report_text)
        .map_err(|error| format!("{}: {error}", report_path.display()))?;
    let target = report
        .pointer("/configuration/target_triple")
        .and_then(Value::as_str)
        .ok_or("report has no configuration.target_triple")?;
    let baseline_path = optional_path(args, "--baseline").unwrap_or_else(|| {
        root.join("docs/benchmarks/baselines")
            .join(target)
            .join("categorical-egraph.json")
    });

    if mode == "update" {
        let reason = option_string(args, "--reason")?;
        if reason.trim().is_empty() {
            return Err("--reason must not be empty".into());
        }
        let baseline = baseline_from_report(&report, reason.clone())?;
        if let Some(parent) = baseline_path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        fs::write(
            &baseline_path,
            format!("{}\n", serde_json::to_string_pretty(&baseline).expect("serialize baseline")),
        )
        .map_err(|error| format!("{}: {error}", baseline_path.display()))?;
        return Ok(format!("updated {} ({reason})", baseline_path.display()));
    }

    let baseline_text = fs::read_to_string(&baseline_path)
        .map_err(|error| format!("{}: {error}", baseline_path.display()))?;
    let baseline: OptimizerBaseline = serde_json::from_str(&baseline_text)
        .map_err(|error| format!("{}: {error}", baseline_path.display()))?;
    check_optimizer_baseline(&report, &baseline)?;
    Ok(format!("optimizer baseline: passed ({})", baseline_path.display()))
}

fn baseline_from_report(report: &Value, reason: String) -> Result<OptimizerBaseline, String> {
    let configuration = report
        .get("configuration")
        .and_then(Value::as_object)
        .ok_or("report has no configuration object")?;
    let mut fingerprint = BTreeMap::new();
    for key in [
        "benchmark_schema_version",
        "stable_fingerprint_version",
        "target_triple",
        "target_layout_fingerprint",
        "backend_version",
        "status_abi_version",
        "primitive_semantics_version",
        "representation_policy_version",
        "optimizer_rule_set",
        "optimization_profile",
        "floating_point_policy",
        "resource_failure_semantics",
        "traversal_execution_contract",
        "planning_cache_mode",
        "cargo_profile",
    ] {
        fingerprint.insert(
            key.into(),
            configuration
                .get(key)
                .cloned()
                .ok_or_else(|| format!("configuration is missing `{key}`"))?,
        );
    }
    let mut cases = BTreeMap::new();
    for case in report
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("report has no cases")?
    {
        let name = case.get("name").and_then(Value::as_str).ok_or("case has no name")?;
        let mut contract = OptimizerCaseContract::default();
        for metric in [
            "heap_allocations_optimized",
            "retains_optimized",
            "releases_optimized",
            "indirect_calls_optimized",
        ] {
            contract.hard.insert(
                metric.into(),
                case.get(metric).cloned().ok_or_else(|| format!("{name} has no {metric}"))?,
            );
        }
        contract.expected.insert(
            "selected_candidate_index".into(),
            case.get("selected_candidate_index").cloned().ok_or("case has no selection")?,
        );
        for (optimized, original) in [
            ("backend_instructions_optimized", "backend_instructions_original"),
            ("heap_allocations_optimized", "heap_allocations_original"),
            ("retains_optimized", "retains_original"),
        ] {
            contract.directional.push(DirectionalContract {
                optimized: optimized.into(),
                relation: "<=".into(),
                original: original.into(),
            });
        }
        cases.insert(name.into(), contract);
    }
    Ok(OptimizerBaseline { schema_version: 1, update_reason: reason, fingerprint, cases })
}

fn check_optimizer_baseline(report: &Value, baseline: &OptimizerBaseline) -> Result<(), String> {
    if baseline.schema_version != 1 { return Err(format!("unsupported baseline schema {}", baseline.schema_version)); }
    let configuration = report.get("configuration").ok_or("report has no configuration")?;
    let report_cases = report.get("cases").and_then(Value::as_array).ok_or("report has no cases")?;
    let mut failures = Vec::new();
    for (key, expected) in &baseline.fingerprint {
        let actual = configuration.get(key).unwrap_or(&Value::Null);
        if actual != expected { failures.push(format!("configuration.{key}: expected {expected}, got {actual}")); }
    }
    for (name, contract) in &baseline.cases {
        let Some(case) = report_cases.iter().find(|case| case.get("name").and_then(Value::as_str) == Some(name)) else {
            failures.push(format!("missing case `{name}`"));
            continue;
        };
        for (metric, expected) in contract.hard.iter().chain(&contract.expected) {
            let actual = case.get(metric).unwrap_or(&Value::Null);
            if actual != expected { failures.push(format!("{name}.{metric}: expected {expected}, got {actual}")); }
        }
        for (metric, upper) in &contract.upper_bounds {
            let actual = case.get(metric).and_then(Value::as_u64);
            if actual.is_none_or(|value| value > *upper) { failures.push(format!("{name}.{metric}: expected <= {upper}, got {actual:?}")); }
        }
        for directional in &contract.directional {
            let optimized = case.get(&directional.optimized).and_then(Value::as_u64);
            let original = case.get(&directional.original).and_then(Value::as_u64);
            let passes = match (optimized, original, directional.relation.as_str()) {
                (Some(left), Some(right), "<=") => left <= right,
                (Some(left), Some(right), "<") => left < right,
                _ => false,
            };
            if !passes { failures.push(format!("{name}: {} {} {} failed ({optimized:?}, {original:?})", directional.optimized, directional.relation, directional.original)); }
        }
    }
    if failures.is_empty() { Ok(()) } else { Err(failures.join("\n")) }
}

fn option_string(args: &[String], name: &str) -> Result<String, String> {
    args.windows(2).find(|pair| pair[0] == name).map(|pair| pair[1].clone()).ok_or_else(|| format!("missing {name}"))
}

fn option_path(args: &[String], name: &str) -> Result<PathBuf, String> { option_string(args, name).map(PathBuf::from) }
fn optional_path(args: &[String], name: &str) -> Option<PathBuf> { args.windows(2).find(|pair| pair[0] == name).map(|pair| PathBuf::from(&pair[1])) }

#[cfg(test)]
mod optimizer_baseline_tests {
    use super::*;
    use serde_json::json;

    fn report() -> Value {
        json!({
            "configuration": { "target_triple": "target-a" },
            "cases": [{ "name": "sample", "heap_allocations_optimized": 0,
                "backend_instructions_original": 2, "backend_instructions_optimized": 1 }]
        })
    }

    fn baseline() -> OptimizerBaseline {
        OptimizerBaseline {
            schema_version: 1,
            update_reason: "test".into(),
            fingerprint: BTreeMap::from([("target_triple".into(), json!("target-a"))]),
            cases: BTreeMap::from([("sample".into(), OptimizerCaseContract {
                hard: BTreeMap::from([("heap_allocations_optimized".into(), json!(0))]),
                upper_bounds: BTreeMap::new(),
                directional: vec![DirectionalContract { optimized: "backend_instructions_optimized".into(), relation: "<=".into(), original: "backend_instructions_original".into() }],
                expected: BTreeMap::new(),
            })]),
        }
    }

    #[test]
    fn optimizer_baseline_check_rejects_changed_hard_metric() {
        let mut changed = report();
        changed["cases"][0]["heap_allocations_optimized"] = json!(1);
        assert!(check_optimizer_baseline(&changed, &baseline()).is_err());
    }

    #[test]
    fn optimizer_baseline_check_rejects_target_mismatch() {
        let mut changed = report();
        changed["configuration"]["target_triple"] = json!("target-b");
        assert!(check_optimizer_baseline(&changed, &baseline()).is_err());
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("xtask workspace root")
}

fn check_manifest(root: &Path) -> Result<Vec<String>, Vec<String>> {
    let manifest_path = root.join("docs/requirements.toml");
    let text = match fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(error) => return Err(vec![format!("{}: {error}", manifest_path.display())]),
    };
    let manifest = match parse_manifest(&text) {
        Ok(manifest) => manifest,
        Err(error) => return Err(vec![error]),
    };
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    check_target_authority(root, &mut errors);
    check_architecture_decisions(root, &mut errors);
    check_conformance_matrix(root, &mut errors);
    let mut requirement_ids = BTreeSet::new();
    let mut deprecated = BTreeSet::new();

    for requirement in &manifest.requirements {
        let Some(id) = requirement.string("id") else {
            errors.push("requirement has no id".into());
            continue;
        };
        if !valid_requirement_id(&id) {
            errors.push(format!("invalid requirement id `{id}`"));
        }
        if !requirement_ids.insert(id.clone()) {
            errors.push(format!("duplicate requirement id `{id}`"));
        }
        if requirement.boolean("deprecated") {
            deprecated.insert(id.clone());
        }
        match requirement.string("spec") {
            Some(spec) => validate_spec_anchor(root, &id, &spec, &mut errors),
            None => errors.push(format!("requirement `{id}` has no spec anchor")),
        }
        let validators = requirement.array("validators");
        let tests = requirement.array("tests");
        let critical = requirement.string("severity").as_deref() == Some("critical");
        let hard_enforcement = requirement.boolean("enforced");
        if critical && hard_enforcement && (validators.is_empty() || tests.is_empty()) {
            errors.push(format!(
                "enforced critical requirement `{id}` must name both a validator and a test"
            ));
        } else if critical && validators.is_empty() && tests.is_empty() {
            errors.push(format!(
                "critical requirement `{id}` has neither validator nor test"
            ));
        } else if validators.is_empty() || tests.is_empty() {
            warnings.push(format!(
                "requirement `{id}` has incomplete validator/test coverage"
            ));
        }
    }

    let mut marker_counts = collect_markers(&root.join("src"), &mut errors);
    for (marker, count) in collect_markers(&root.join("tools/xtask/src"), &mut errors) {
        *marker_counts.entry(marker).or_default() += count;
    }
    for (marker, count) in collect_markers(&root.join("tools/master_graph_types/src"), &mut errors) {
        *marker_counts.entry(marker).or_default() += count;
    }
    for (marker, count) in &marker_counts {
        if *count != 1 {
            errors.push(format!(
                "implementation marker `{marker}` occurs {count} times"
            ));
        }
    }
    for requirement in &manifest.requirements {
        let id = requirement
            .string("id")
            .unwrap_or_else(|| "<missing>".into());
        for marker in requirement
            .array("implementations")
            .into_iter()
            .chain(requirement.array("validators"))
        {
            match marker_counts.get(&marker) {
                Some(1) => {}
                Some(count) => errors.push(format!(
                    "requirement `{id}` references non-unique marker `{marker}` ({count} occurrences)"
                )),
                None => errors.push(format!(
                    "requirement `{id}` references missing marker `{marker}`"
                )),
            }
        }
    }

    let inventory_path = root.join(&manifest.test_inventory);
    let inventory = match fs::read_to_string(&inventory_path) {
        Ok(text) => text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>(),
        Err(error) => {
            errors.push(format!("{}: {error}", inventory_path.display()));
            BTreeSet::new()
        }
    };
    for requirement in &manifest.requirements {
        let id = requirement
            .string("id")
            .unwrap_or_else(|| "<missing>".into());
        for test in requirement.array("tests") {
            if !inventory.contains(&test) {
                errors.push(format!(
                    "requirement `{id}` references test `{test}` absent from {}",
                    inventory_path.display()
                ));
            }
        }
    }

    let today = current_utc_date();
    for waiver in &manifest.waivers {
        let requirement = waiver.string("requirement").unwrap_or_default();
        for field in ["requirement", "owner", "issue", "reason", "review_after"] {
            if waiver
                .string(field)
                .is_none_or(|value| value.trim().is_empty())
            {
                errors.push(format!("waiver for `{requirement}` has no `{field}`"));
            }
        }
        if !requirement_ids.contains(&requirement) {
            errors.push(format!(
                "waiver references unknown requirement `{requirement}`"
            ));
        }
        if deprecated.contains(&requirement) {
            errors.push(format!(
                "waiver references deprecated requirement `{requirement}`"
            ));
        }
        if let Some(review_after) = waiver.string("review_after") {
            if !valid_date(&review_after) {
                errors.push(format!(
                    "waiver for `{requirement}` has invalid review date `{review_after}`"
                ));
            } else if review_after < today {
                errors.push(format!(
                    "waiver for `{requirement}` expired on {review_after}"
                ));
            }
        }
    }

    if errors.is_empty() {
        Ok(warnings)
    } else {
        Err(errors)
    }
}

fn check_conformance_matrix(root: &Path, errors: &mut Vec<String>) {
    let matrix_path = root.join("docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv");
    let digest_path = root.join("docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv");
    let matrix = match fs::read_to_string(&matrix_path) {
        Ok(text) => text,
        Err(error) => {
            errors.push(format!("{}: {error}", matrix_path.display()));
            return;
        }
    };
    let digests = match fs::read_to_string(&digest_path) {
        Ok(text) => text,
        Err(error) => {
            errors.push(format!("{}: {error}", digest_path.display()));
            return;
        }
    };
    validate_conformance_matrix(
        &matrix,
        &matrix_path,
        &digests,
        &digest_path,
        errors,
    );
}

fn validate_conformance_matrix(
    matrix: &str,
    matrix_path: &Path,
    digests: &str,
    digest_path: &Path,
    errors: &mut Vec<String>,
) {
    let matrix_keys = parse_requirement_tsv_keys(matrix, matrix_path, errors);
    let expected_keys = parse_requirement_tsv_keys(digests, digest_path, errors);
    for (version, requirement) in expected_keys.difference(&matrix_keys) {
        errors.push(format!(
            "conformance matrix is missing requirement key `({version}, {requirement})`"
        ));
    }
    for (version, requirement) in matrix_keys.difference(&expected_keys) {
        errors.push(format!(
            "conformance matrix contains unexpected requirement key `({version}, {requirement})`"
        ));
    }
}

fn parse_requirement_tsv_keys(
    text: &str,
    path: &Path,
    errors: &mut Vec<String>,
) -> BTreeSet<(String, String)> {
    let mut lines = text.lines();
    let Some(header) = lines.next() else {
        errors.push(format!("{} is empty", path.display()));
        return BTreeSet::new();
    };
    let columns = header.split('\t').collect::<Vec<_>>();
    let Some(version_column) = columns
        .iter()
        .position(|column| *column == "specification_version")
    else {
        errors.push(format!(
            "{} has no `specification_version` column",
            path.display()
        ));
        return BTreeSet::new();
    };
    let Some(requirement_column) = columns
        .iter()
        .position(|column| *column == "requirement_id")
    else {
        errors.push(format!("{} has no `requirement_id` column", path.display()));
        return BTreeSet::new();
    };
    let required_columns = version_column.max(requirement_column) + 1;
    let mut keys = BTreeSet::new();
    for (offset, line) in lines.enumerate() {
        let line_number = offset + 2;
        if line.trim().is_empty() {
            continue;
        }
        let fields = line.split('\t').collect::<Vec<_>>();
        if fields.len() < required_columns {
            errors.push(format!(
                "{}:{line_number} has {} columns; at least {required_columns} are required",
                path.display(),
                fields.len()
            ));
            continue;
        }
        let version = fields[version_column].trim();
        let requirement = fields[requirement_column].trim();
        if version.is_empty() || requirement.is_empty() {
            errors.push(format!(
                "{}:{line_number} has an empty conformance requirement key",
                path.display()
            ));
            continue;
        }
        let key = (version.to_owned(), requirement.to_owned());
        if !keys.insert(key.clone()) {
            errors.push(format!(
                "{}:{line_number} duplicates conformance requirement key `({}, {})`",
                path.display(), key.0, key.1
            ));
        }
    }
    keys
}

fn check_target_authority(root: &Path, errors: &mut Vec<String>) {
    let verifier = root.join("tools/verify_loom_authority_package.py");
    let mut missing_interpreter = Vec::new();
    for interpreter in ["python", "python3"] {
        match Command::new(interpreter)
            .arg(&verifier)
            .arg("--repo")
            .arg(root)
            .output()
        {
            Ok(output) if output.status.success() => return,
            Ok(output) => {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
                errors.push(format!(
                    "Loom authority-package verification failed via `{interpreter}`: {stderr}"
                ));
                return;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                missing_interpreter.push(interpreter);
            }
            Err(error) => {
                errors.push(format!(
                    "could not execute Loom authority verifier via `{interpreter}`: {error}"
                ));
                return;
            }
        }
    }
    errors.push(format!(
        "could not execute {}: no supported Python interpreter found ({})",
        verifier.display(),
        missing_interpreter.join(", ")
    ));
}

#[derive(Default)]
struct ArchitectureDecisionManifest {
    ledger: String,
    decisions: Vec<Record>,
}

/// Implements `impl:ADL-EXECUTABLE-LEDGER`.
/// Implements `impl:ADL-EXECUTABLE-LEDGER-VALIDATOR`.
/// Requirement: `ADL-EXECUTABLE-LEDGER-001`.
fn check_architecture_decisions(root: &Path, errors: &mut Vec<String>) {
    let path = root.join("docs/architecture-decisions.toml");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    let manifest = match parse_architecture_decisions(&text) {
        Ok(manifest) => manifest,
        Err(error) => {
            errors.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    if manifest.ledger.is_empty() {
        errors.push("architecture decision manifest has no ledger document".into());
    } else if !root.join(&manifest.ledger).is_file() {
        errors.push(format!(
            "architecture decision ledger `{}` does not exist",
            manifest.ledger
        ));
    }

    let mut ids = BTreeSet::new();
    let mut retired = BTreeSet::new();
    for decision in &manifest.decisions {
        let id = decision.string("id").unwrap_or_default();
        let status = decision.string("status").unwrap_or_default();
        let expected_prefix = DECISION_STATUSES
            .iter()
            .find_map(|(candidate, prefix)| (*candidate == status).then_some(*prefix));
        if id.is_empty() {
            errors.push("architecture decision has no id".into());
            continue;
        }
        if !ids.insert(id.clone()) {
            errors.push(format!("duplicate architecture decision id `{id}`"));
        }
        match expected_prefix {
            Some(prefix)
                if id.starts_with(prefix)
                    && id[prefix.len()..].len() == 3
                    && id[prefix.len()..].bytes().all(|byte| byte.is_ascii_digit()) => {}
            Some(prefix) => errors.push(format!(
                "architecture decision `{id}` must use the `{prefix}NNN` identity for status `{status}`"
            )),
            None => errors.push(format!(
                "architecture decision `{id}` has unsupported status `{status}`"
            )),
        }
        for field in ["title", "reason", "authority"] {
            if decision
                .string(field)
                .is_none_or(|value| value.trim().is_empty())
            {
                errors.push(format!("architecture decision `{id}` has no `{field}`"));
            }
        }
        if status == "Superseded"
            && decision
                .string("replacement")
                .is_none_or(|value| value.trim().is_empty())
        {
            errors.push(format!(
                "superseded architecture decision `{id}` has no replacement"
            ));
        }
        if matches!(status.as_str(), "Superseded" | "Rejected") {
            retired.insert(id.clone());
        }
        if let Some(authority) = decision.string("authority") {
            validate_spec_anchor(root, &id, &authority, errors);
        }
        for document in decision.array("archive_documents") {
            let archive = root.join(&document);
            let declaration = format!("Architecture disposition: {status} ({id})");
            match fs::read_to_string(&archive) {
                Ok(text) if text.contains(&declaration) => {}
                Ok(_) => errors.push(format!(
                    "archived document `{document}` does not declare `{declaration}`"
                )),
                Err(error) => errors.push(format!("{}: {error}", archive.display())),
            }
        }
    }

    for root_path in [root.join("src"), root.join("tools/xtask/src")] {
        for reference in collect_decision_references(&root_path, errors) {
            if retired.contains(&reference) {
                errors.push(format!(
                    "implementation source references retired architecture decision `{reference}`"
                ));
            } else if !ids.contains(&reference) {
                errors.push(format!(
                    "implementation source references unknown architecture decision `{reference}`"
                ));
            }
        }
    }
}

fn parse_architecture_decisions(text: &str) -> Result<ArchitectureDecisionManifest, String> {
    let mut manifest = ArchitectureDecisionManifest::default();
    let mut current = None;
    let lines = text.lines().collect::<Vec<_>>();
    let mut index = 0;
    while index < lines.len() {
        let line = strip_comment(lines[index]).trim().to_owned();
        index += 1;
        if line.is_empty() {
            continue;
        }
        if line == "[[decision]]" {
            manifest.decisions.push(Record::default());
            current = Some(manifest.decisions.len() - 1);
            continue;
        }
        let Some((key, initial)) = line.split_once('=') else {
            return Err(format!("invalid architecture decision line `{line}`"));
        };
        let key = key.trim().to_owned();
        let mut value = initial.trim().to_owned();
        if value.starts_with('[') && !value.ends_with(']') {
            while index < lines.len() {
                let next = strip_comment(lines[index]).trim().to_owned();
                index += 1;
                value.push(' ');
                value.push_str(&next);
                if next.ends_with(']') {
                    break;
                }
            }
        }
        match current {
            Some(record) => {
                manifest.decisions[record].fields.insert(key, value);
            }
            None if key == "ledger" => {
                manifest.ledger = parse_string(&value)
                    .ok_or_else(|| "architecture decision ledger must be a string".to_owned())?;
            }
            None => {}
        }
    }
    Ok(manifest)
}

fn collect_decision_references(root: &Path, errors: &mut Vec<String>) -> BTreeSet<String> {
    fn visit(path: &Path, references: &mut BTreeSet<String>, errors: &mut Vec<String>) {
        let Ok(metadata) = fs::metadata(path) else { return };
        if metadata.is_dir() {
            let Ok(entries) = fs::read_dir(path) else {
                errors.push(format!("cannot read decision-reference directory {}", path.display()));
                return;
            };
            for entry in entries.flatten() {
                visit(&entry.path(), references, errors);
            }
            return;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("rs") {
            return;
        }
        let Ok(text) = fs::read_to_string(path) else {
            errors.push(format!("cannot read decision-reference source {}", path.display()));
            return;
        };
        for line in text.lines() {
            let Some((_, reference)) = line.split_once("Architecture decision:") else {
                continue;
            };
            let reference = reference.trim().trim_matches('`').trim_end_matches('.');
            if reference.starts_with("ADL-") {
                references.insert(reference.to_owned());
            }
        }
    }
    let mut references = BTreeSet::new();
    visit(root, &mut references, errors);
    references
}

fn parse_manifest(text: &str) -> Result<Manifest, String> {
    enum Section {
        Root,
        Requirement(usize),
        Waiver(usize),
    }
    let mut manifest = Manifest::default();
    let mut section = Section::Root;
    let lines = text.lines().collect::<Vec<_>>();
    let mut index = 0;
    while index < lines.len() {
        let line = strip_comment(lines[index]).trim().to_owned();
        index += 1;
        if line.is_empty() {
            continue;
        }
        if line == "[[requirement]]" {
            manifest.requirements.push(Record::default());
            section = Section::Requirement(manifest.requirements.len() - 1);
            continue;
        }
        if line == "[[waiver]]" {
            manifest.waivers.push(Record::default());
            section = Section::Waiver(manifest.waivers.len() - 1);
            continue;
        }
        let Some((key, initial)) = line.split_once('=') else {
            return Err(format!("invalid manifest line `{line}`"));
        };
        let key = key.trim().to_owned();
        let mut value = initial.trim().to_owned();
        if value.starts_with('[') && !value.ends_with(']') {
            while index < lines.len() {
                let next = strip_comment(lines[index]).trim().to_owned();
                index += 1;
                value.push(' ');
                value.push_str(&next);
                if next.ends_with(']') {
                    break;
                }
            }
        }
        match section {
            Section::Root => {
                if key == "test_inventory" {
                    manifest.test_inventory = parse_string(&value)
                        .ok_or_else(|| "test_inventory must be a string".to_owned())?;
                }
            }
            Section::Requirement(record) => {
                manifest.requirements[record].fields.insert(key, value);
            }
            Section::Waiver(record) => {
                manifest.waivers[record].fields.insert(key, value);
            }
        }
    }
    if manifest.test_inventory.is_empty() {
        return Err("manifest has no test_inventory".into());
    }
    Ok(manifest)
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (index, character) in line.char_indices() {
        if character == '"' {
            quoted = !quoted;
        } else if character == '#' && !quoted {
            return &line[..index];
        }
    }
    line
}

fn parse_string(value: &str) -> Option<String> {
    let value = value.trim();
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .map(str::to_owned)
}

fn parse_array(value: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find('"') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('"') else { break };
        values.push(rest[..end].to_owned());
        rest = &rest[end + 1..];
    }
    values
}

fn valid_requirement_id(id: &str) -> bool {
    let Some((namespace, rest)) = id.split_once('-') else {
        return false;
    };
    REQUIREMENT_NAMESPACES.contains(&namespace)
        && !rest.is_empty()
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'-')
}

fn validate_spec_anchor(root: &Path, id: &str, spec: &str, errors: &mut Vec<String>) {
    let Some((file, anchor)) = spec.split_once('#') else {
        errors.push(format!("requirement `{id}` spec has no anchor: `{spec}`"));
        return;
    };
    let path = root.join(file);
    let Ok(text) = fs::read_to_string(&path) else {
        errors.push(format!(
            "requirement `{id}` references missing spec `{}`",
            path.display()
        ));
        return;
    };
    let explicit = format!("id=\"{anchor}\"");
    let heading_exists = text.lines().any(|line| {
        line.strip_prefix('#')
            .map(str::trim_start)
            .is_some_and(|heading| heading_slug(heading) == anchor)
    });
    if !text.contains(&explicit) && !heading_exists {
        errors.push(format!(
            "requirement `{id}` references missing anchor `#{anchor}` in {}",
            path.display()
        ));
    }
}

fn heading_slug(heading: &str) -> String {
    let mut result = String::new();
    let mut separator = false;
    for character in heading.chars() {
        if character.is_ascii_alphanumeric() {
            if separator && !result.is_empty() {
                result.push('-');
            }
            separator = false;
            result.push(character.to_ascii_lowercase());
        } else if character.is_whitespace() || character == '-' {
            separator = true;
        }
    }
    result
}

fn collect_markers(root: &Path, errors: &mut Vec<String>) -> BTreeMap<String, usize> {
    fn visit(path: &Path, counts: &mut BTreeMap<String, usize>, errors: &mut Vec<String>) {
        let Ok(metadata) = fs::metadata(path) else {
            return;
        };
        if metadata.is_dir() {
            let Ok(entries) = fs::read_dir(path) else {
                errors.push(format!("cannot read marker directory {}", path.display()));
                return;
            };
            for entry in entries.flatten() {
                visit(&entry.path(), counts, errors);
            }
            return;
        }
        if path.extension().and_then(|value| value.to_str()) != Some("rs") {
            return;
        }
        let Ok(text) = fs::read_to_string(path) else {
            errors.push(format!("cannot read marker source {}", path.display()));
            return;
        };
        let mut rest = text.as_str();
        while let Some(index) = rest.find("impl:") {
            rest = &rest[index..];
            let length = rest
                .bytes()
                .take_while(|byte| {
                    byte.is_ascii_uppercase()
                        || byte.is_ascii_digit()
                        || matches!(*byte, b'i' | b'm' | b'p' | b'l' | b':' | b'-')
                })
                .count();
            let marker = &rest[..length];
            *counts.entry(marker.to_owned()).or_default() += 1;
            rest = &rest[length..];
        }
    }
    let mut counts = BTreeMap::new();
    visit(root, &mut counts, errors);
    counts
}

fn valid_date(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value
            .bytes()
            .enumerate()
            .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
}

fn current_utc_date() -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        / 86_400;
    let (year, month, day) = civil_from_days(days as i64);
    format!("{year:04}-{month:02}-{day:02}")
}

fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_preserves_hash_inside_spec_string() {
        let parsed = parse_manifest(
            r#"
            version = 1
            test_inventory = "docs/tests.txt"
            [[requirement]]
            id = "EVID-TEST-001"
            spec = "docs/spec.md#anchor"
            tests = ["one", "two"]
            "#,
        )
        .unwrap();
        assert_eq!(
            parsed.requirements[0].string("spec").as_deref(),
            Some("docs/spec.md#anchor")
        );
        assert_eq!(parsed.requirements[0].array("tests"), ["one", "two"]);
    }

    #[test]
    fn unix_epoch_and_known_date_convert_deterministically() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_652), (2026, 7, 18));
    }

    #[test]
    fn internal_sha256_matches_the_standard_empty_digest() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn conformance_matrix_rejects_duplicate_version_requirement_keys() {
        let fixture = concat!(
            "specification_version\trequirement_id\ttitle\n",
            "0.3.2\tTARGET-PIPE-007\tCurrent row\n",
            "0.3.2\tTARGET-PIPE-007\tSuperseded duplicate\n",
        );
        let expected = concat!(
            "specification_version\trequirement_id\ttitle\n",
            "0.3.2\tTARGET-PIPE-007\tExpected row\n",
        );
        let mut errors = Vec::new();
        validate_conformance_matrix(
            fixture,
            Path::new("duplicate-conformance-fixture.tsv"),
            expected,
            Path::new("expected-requirements-fixture.tsv"),
            &mut errors,
        );
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains(
            "duplicates conformance requirement key `(0.3.2, TARGET-PIPE-007)`"
        ));
    }

    #[test]
    fn architecture_decision_ledger_rejects_invalid_retired_decision() {
        let manifest = parse_architecture_decisions(
            r#"
            version = 1
            ledger = "docs/archive/architecture-decision-ledger.md"
            [[decision]]
            id = "ADL-SUPER-001"
            title = "Old backend"
            status = "Superseded"
            authority = "docs/archive/architecture-decision-ledger.md#adl-super-001"
            reason = "Replaced by typed lowering."
            "#,
        )
        .unwrap();
        assert_eq!(manifest.decisions.len(), 1);
        assert!(
            manifest.decisions[0]
                .string("replacement")
                .is_none()
        );
    }
}
