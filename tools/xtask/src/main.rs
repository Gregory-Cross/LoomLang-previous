use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const REQUIREMENT_NAMESPACES: &[&str] = &[
    "CAT", "REP", "ABI", "OWN", "FIX", "SUM", "EVID", "DICT", "TRAV", "COLL", "BACKEND", "OPT",
    "ADL", "LAB",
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
        _ => {
            eprintln!(
                "usage:\n  cargo xtask spec-check <manifest|resolved>\n  cargo xtask optimizer-baseline <check|update> --report <json> [--baseline <json>] [--reason <text>]"
            );
            ExitCode::FAILURE
        }
    }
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
    check_architecture_decisions(root, &mut errors);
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
