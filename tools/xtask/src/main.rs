use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

const REQUIREMENT_NAMESPACES: &[&str] = &[
    "CAT", "REP", "ABI", "OWN", "FIX", "SUM", "EVID", "DICT", "BACKEND", "OPT",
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
        _ => {
            eprintln!("usage: cargo xtask spec-check <manifest|resolved>");
            ExitCode::FAILURE
        }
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

    let marker_counts = collect_markers(&root.join("src"), &mut errors);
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
}
