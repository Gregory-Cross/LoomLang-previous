//! F0145 finite, test-only R2 integration; QC-06 remains open.
//! The local trust table identifies exact input bytes; it is no checker registration.
use super::*;
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::interpreter::{EnvironmentStorage, Interpreter};
use cranelift_entity::EntityRef;
use std::path::{Path, PathBuf};
mod adversarial;
mod association;
mod canonical;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    MissingEvidence,
    EvidenceModel,
    EvidenceObserver,
    EvidenceRequest,
    EvidenceConstants,
    EvidenceSource,
    ChangedTarget,
    ModuleHash,
    ManifestIdentity,
    EvidenceAssociation,
    EvidenceNotAccepted,
    EvidenceRun,
    Constants,
    InputIdentity,
    UnsupportedDomain,
    UnsupportedModel,
    UnsupportedEvidenceGrammar,
    LinkFunding,
    InitFunding,
    InvocationFunding,
    RuntimeMeter,
    Infrastructure,
    InvalidResult,
    Cleanup,
    Terminal,
    LinkedShape,
    CanonicalSource,
    TargetAssociation,
    UnsupportedAcyclicDiagnostic,
}
impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Refusal {}
fn require(ok: bool, reason: Refusal) -> Result<()> {
    if ok { Ok(()) } else { Err(reason.into()) }
}
#[derive(Clone, Deserialize)]
struct SliceRow {
    invocation: String,
    diagnostic: [i64; 3],
}
#[derive(Clone, Deserialize)]
struct SliceCase {
    case: String,
    kind: String,
    realization_interval: [String; 2],
    rows: Vec<SliceRow>,
}
fn cases() -> Vec<SliceCase> {
    serde_json::from_str(include_str!("fixtures/slice_panel.json")).unwrap()
}
fn trust() -> BTreeMap<String, String> {
    serde_json::from_str(include_str!("fixtures/slice_trust.json")).unwrap()
}
fn load(root: &Path, rel: &str) -> Result<Vec<u8>> {
    let pins = trust();
    let pin = pins.get(rel).ok_or(Refusal::InputIdentity)?;
    require(
        !rel.contains('\\') && !rel.split('/').any(|s| s == ".." || s.is_empty()),
        Refusal::InputIdentity,
    )?;
    let path = root.join(rel);
    let metadata = std::fs::symlink_metadata(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound && rel.starts_with("E_LEAN/") {
            anyhow::Error::from(Refusal::MissingEvidence)
        } else {
            error.into()
        }
    })?;
    require(
        metadata.is_file() && !metadata.file_type().is_symlink() && metadata.len() <= 2_000_000,
        Refusal::InputIdentity,
    )?;
    let raw = std::fs::read(path)?;
    let reason = if rel == "E_LEAN/EVIDENCE_MANIFEST.json" {
        Refusal::ManifestIdentity
    } else if rel.starts_with("E_LEAN/lean/") {
        Refusal::ModuleHash
    } else if rel == "E_LEAN/evidence/runs/final/RUN.json" {
        Refusal::EvidenceRun
    } else {
        Refusal::InputIdentity
    };
    require(digest(&raw) == *pin, reason)?;
    Ok(raw)
}
#[derive(Clone)]
struct Evidence {
    manifest: Vec<u8>,
    entry: Value,
    module: Vec<u8>,
    run: Vec<u8>,
    checker: Vec<u8>,
}
#[derive(Clone)]
struct Submission {
    case: SliceCase,
    request: Vec<u8>,
    source: String,
    constants: Vec<u8>,
    emission: Value,
    emission_bytes: Vec<u8>,
    association: Vec<u8>,
    implementation_binding: Value,
    constructor: Value,
    target: Value,
    compiler: String,
    implementation: String,
    evidence: Option<Evidence>,
}
fn submission(case: SliceCase) -> Result<Submission> {
    let root = PathBuf::from(std::env::var("GQ_INPUT_DIR")?);
    let get = |ext: &str| load(&root, &format!("emitted/{}.{}", case.case, ext));
    let request = get("request.json")?;
    let source = String::from_utf8(get("loom")?)?;
    let constants = get("constants.json")?;
    let emission_bytes = get("emission.json")?;
    let emission: Value = serde_json::from_slice(&emission_bytes)?;
    let association = get("request-association.json")?;
    let constructor = serde_json::from_slice(&get("constructor.json")?)?;
    let implementation: Value = serde_json::from_slice(&load(&root, "G_EMITTER/IMPLEMENTATION_BINDING.json")?)?;
    let implementation_binding = implementation.clone();
    let implementation = implementation["implementation_id"]
        .as_str()
        .ok_or(Refusal::InputIdentity)?
        .to_string();
    let manifest = load(&root, "E_LEAN/EVIDENCE_MANIFEST.json")?;
    let m: Value = serde_json::from_slice(&manifest)?;
    let matching = m["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["case"] == case.case)
        .collect::<Vec<_>>();
    require(matching.len() <= 1, Refusal::EvidenceAssociation)?;
    let entry = matching.first().map(|v| (**v).clone());
    let evidence = if let Some(entry) = entry {
        let module = load(
            &root,
            &format!("E_LEAN/{}", entry["instance_module"]["path"].as_str().unwrap()),
        )?;
        let run = load(&root, "E_LEAN/evidence/runs/final/RUN.json")?;
        let checker = load(&root, "E_LEAN/lean/ASigmaChecker.lean")?;
        Some(Evidence {
            manifest,
            entry,
            module,
            run,
            checker,
        })
    } else {
        None
    };
    let target = evidence
        .as_ref()
        .map(|e| e.entry["target"].clone())
        .unwrap_or_else(|| association::target(&emission));
    Ok(Submission {
        case,
        request,
        source,
        constants,
        emission,
        emission_bytes,
        association,
        implementation_binding,
        constructor,
        target,
        compiler: COMPILER.into(),
        implementation,
        evidence,
    })
}
#[derive(Default, Debug, PartialEq, Eq, Clone)]
struct Seen {
    checks: usize,
    links: usize,
    interpreters: usize,
    initializations: usize,
    invocations: usize,
    cleanup: usize,
    terminal: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    Checked,
    Wrapping,
    Lower,
    Upper,
}
fn request(s: &Submission) -> Result<(Request, Model)> {
    let mut v = parse(&s.request, MAX_RECORD)?;
    let a = arr(&v, 5)?;
    let model = canonical(&a[3]);
    let kind = if model == CHECKED.as_bytes() {
        Model::Checked
    } else if model == WRAPPING.as_bytes() {
        Model::Wrapping
    } else {
        let catalog: Value = serde_json::from_str(include_str!("fixtures/slice_models.json"))?;
        if model == canonical(&catalog["lower"]) {
            Model::Lower
        } else if model == canonical(&catalog["upper"]) {
            Model::Upper
        } else {
            return Err(Refusal::UnsupportedModel.into());
        }
    };
    // Reuse only the grammar/observer parser for the two exact-Z bodies. Their
    // entire original model record is checked above, then original IDs restored.
    let original = v.clone();
    if matches!(kind, Model::Lower | Model::Upper) {
        v[3] = serde_json::from_str(CHECKED)?;
    }
    let mut r = Request::read(&canonical(&v))?;
    r.id = digest(&s.request);
    r.model_id = digest(&canonical(&original[3]));
    require(
        original[2][3]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| matches!(n[0].as_str(), Some("empty" | "inc" | "concat"))),
        Refusal::UnsupportedEvidenceGrammar,
    )?;
    Ok((r, kind))
}
fn constants(r: &Request, model: Model) -> Vec<u8> {
    let schema = match model {
        Model::Checked => json!(["d", "pmin", "pmax", "n", "H"]),
        Model::Wrapping => json!(["dq", "n", "H"]),
        Model::Lower => json!(["d", "pmin", "n", "H"]),
        Model::Upper => json!(["d", "pmax", "n", "H"]),
    };
    let mut nodes = Vec::new();
    let mut map = Vec::new();
    for (i, (node, sum)) in r.nodes.iter().zip(&r.summaries).enumerate() {
        let n = match node {
            Node::Empty => json!(["empty"]),
            Node::Inc(a) => json!(["inc", a.to_string()]),
            Node::Cat(l, r) => json!(["concat", l.to_string(), r.to_string()]),
        };
        let (lo, hi) = sum.extrema.unwrap_or((0, 0));
        let opt = |v: i128| {
            if sum.extrema.is_some() {
                json!(["some", v.to_string()])
            } else {
                json!(["none"])
            }
        };
        let mut ctor = if model == Model::Wrapping {
            vec![json!(["dq", sum.delta.rem_euclid(1i128 << 64).to_string()])]
        } else {
            vec![json!(["d", sum.delta.to_string()])]
        };
        if matches!(model, Model::Checked | Model::Lower) {
            ctor.push(json!(["m", lo.min(0).to_string()]));
        }
        if matches!(model, Model::Checked | Model::Upper) {
            ctor.push(json!(["M", hi.max(0).to_string()]));
        }
        ctor.push(json!(["n", sum.n.to_string()]));
        nodes.push(json!([
            i.to_string(),
            n,
            ["n", sum.n.to_string()],
            ["delta", sum.delta.to_string()],
            ["pmin", opt(lo)],
            ["pmax", opt(hi)],
            ["constructor", ctor]
        ]));
        map.push(json!([i.to_string(), ["retained", i.to_string()]]));
    }
    let root = &r.summaries[r.root];
    canonical(&json!([
        "gq-constants",
        "1",
        ["request", r.id],
        ["root", r.root.to_string()],
        ["height", root.h.to_string()],
        ["fuel", (root.h + 1).to_string()],
        ["poststep-semantic-schema", schema],
        [
            "realization-extras",
            [
                "ordered normalized table",
                "lengths",
                "post-step empty markers",
                "physical-prefix range evidence"
            ]
        ],
        ["original-to-normalized", map],
        ["nodes", nodes]
    ]))
}
fn evidence(s: &Submission, r: &Request, model: Model) -> Result<()> {
    let e = s.evidence.as_ref().ok_or(Refusal::MissingEvidence)?;
    let x = &e.entry;
    require(x["request"]["model_id"] == r.model_id, Refusal::EvidenceModel)?;
    require(x["request"]["observer_id"] == r.observer_id, Refusal::EvidenceObserver)?;
    require(
        x["request"]["grammar_id"] == r.grammar_id
            && x["request"]["request_id"] == r.id
            && x["request"]["sha256"] == r.id,
        Refusal::EvidenceRequest,
    )?;
    require(
        x["constants"]["sha256"] == digest(&s.constants) && x["constants"]["request_field_equals_request_id"] == true,
        Refusal::EvidenceConstants,
    )?;
    require(
        x["source"]["sha256"] == digest(s.source.as_bytes()),
        Refusal::EvidenceSource,
    )?;
    require(
        s.compiler == COMPILER
            && s.target == x["target"]
            && s.target["profile_id"] == PROFILE
            && s.target["profile_registered"] == false
            && s.target["implementation_id"] == s.implementation
            && s.target["interpretation_id"] == association::INTERPRETATION
            && s.target["corpus_id"] == association::CORPUS
            && s.target["source_format"] == association::FORMAT
            && s.target["implementation_association_id"] == s.emission["implementation_association_id"]
            && s.emission["fuel"] == (r.summaries[r.root].h + 1).to_string()
            && s.emission["height_edges"] == r.summaries[r.root].h.to_string(),
        Refusal::ChangedTarget,
    )?;
    require(
        x["source"]["root_functions"] == json!(["main", "query_loop"])
            && s.emission["frame_paths"] == json!({"q":[0,0],"v":[0,1],"x":[1,0],"k":[1,1,0],"o":[1,1,1]})
            && x["source"]["result_lanes"] == json!(["tag", "payload0", "payload1"]),
        Refusal::ChangedTarget,
    )?;
    require(x["instance_module"]["sha256"] == digest(&e.module), Refusal::ModuleHash)?;
    let pins = trust();
    require(
        digest(&e.manifest) == pins["E_LEAN/EVIDENCE_MANIFEST.json"],
        Refusal::ManifestIdentity,
    )?;
    let m: Value = serde_json::from_slice(&e.manifest)?;
    let matches = m["cases"]
        .as_array()
        .ok_or(Refusal::MissingEvidence)?
        .iter()
        .filter(|v| v["request"]["request_id"] == r.id)
        .collect::<Vec<_>>();
    require(matches.len() == 1 && *matches[0] == *x, Refusal::EvidenceAssociation)?;
    require(
        m["format"] == "asigma-generic-evidence-v2"
            && m["all_checks_true"] == true
            && m["checker"]["sha256"] == digest(&e.checker)
            && m["q0_baseline"]["profile_id"] == PROFILE
            && m["q0_baseline"]["interpretation_id"] == association::INTERPRETATION
            && m["q0_baseline"]["corpus_id"] == association::CORPUS
            && x["emission"]["sha256"] == digest(&s.emission_bytes)
            && x["emission"]["format"] == "gq-emission-candidate-v2"
            && x["request_association"]["sha256"] == digest(&s.association)
            && x["request_association"]["request_association_id"] == s.emission["request_association_id"],
        Refusal::EvidenceNotAccepted,
    )?;
    let text = std::str::from_utf8(&e.module)?;
    require(
        text.contains("theorem accepted : check req consts = true := by decide")
            && text.contains(&format!("def requestSha256 : String := {:?}", r.id))
            && text.contains(&format!("def constantsSha256 : String := {:?}", digest(&s.constants))),
        Refusal::EvidenceNotAccepted,
    )?;
    let namespace = x["instance_module"]["namespace"]
        .as_str()
        .ok_or(Refusal::EvidenceNotAccepted)?;
    for value in x["instance_module"]["theorems"]
        .as_object()
        .ok_or(Refusal::EvidenceNotAccepted)?
        .values()
    {
        let statement = value
            .as_str()
            .ok_or(Refusal::EvidenceNotAccepted)?
            .replace(&format!("{namespace}."), "");
        require(text.contains(&statement), Refusal::EvidenceNotAccepted)?;
    }
    require(x["domain"]["N"] == r.summaries[r.root].n, Refusal::EvidenceNotAccepted)?;
    if matches!(model, Model::Lower | Model::Upper) {
        require(
            x["instance_module"]["theorems"]["realize"].is_string(),
            Refusal::EvidenceNotAccepted,
        )?;
    }
    let run: Value = serde_json::from_slice(&e.run)?;
    let claim = &x["run_evidence"];
    require(
        claim["run_json_sha256"] == digest(&e.run)
            && digest(&e.run) == pins["E_LEAN/evidence/runs/final/RUN.json"]
            && run["verdict"] == "PASS"
            && claim["olean_step_met"] == true
            && claim["leanchecker_met"] == true,
        Refusal::EvidenceRun,
    )?;
    for step in [
        claim["olean_step"].as_str().unwrap(),
        claim["leanchecker_step"].as_str().unwrap(),
        "37-AxiomAuditChecker",
        "35-ASigmaCheckerChecks",
        "08-ASigmaChecker",
        "41-leanchecker-ASigmaChecker",
    ] {
        let rows = run["steps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["step"] == step)
            .collect::<Vec<_>>();
        require(
            rows.len() == 1 && rows[0]["expectation_met"] == true && rows[0]["exit"] == 0,
            Refusal::EvidenceRun,
        )?;
    }
    let module = x["instance_module"]["path"]
        .as_str()
        .unwrap()
        .strip_prefix("lean/")
        .unwrap()
        .strip_suffix(".lean")
        .unwrap();
    let compiled = run["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["step"] == claim["olean_step"])
        .ok_or(Refusal::EvidenceRun)?;
    require(
        run["sources"][module]["sha256"] == digest(&e.module)
            && run["oleans_at_end"][format!("{module}.olean")] == compiled["olean_sha256"]
            && run["lean_sha256"] == m["toolchain"]["lean_sha256"]
            && run["leanchecker_sha256"] == m["toolchain"]["leanchecker_sha256"],
        Refusal::EvidenceRun,
    )?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ast {
    name: String,
    args: Vec<Ast>,
}
impl Ast {
    fn text(&self) -> String {
        if self.args.is_empty() {
            self.name.clone()
        } else {
            format!(
                "{}{{{}}}",
                self.name,
                self.args.iter().map(Self::text).collect::<Vec<_>>().join(",")
            )
        }
    }
    fn nodes(&self) -> usize {
        1 + self.args.iter().map(Self::nodes).sum::<usize>()
    }
}
fn ast(s: &str) -> Result<Vec<Ast>> {
    fn term(b: &[u8], p: &mut usize, depth: usize) -> Result<Ast> {
        ensure!(depth <= 128, "SourceDepth");
        let begin = *p;
        while *p < b.len() && !b"{},\n\r".contains(&b[*p]) {
            *p += 1;
        }
        let name = std::str::from_utf8(&b[begin..*p])?.to_string();
        let mut args = Vec::new();
        if b.get(*p) == Some(&b'{') {
            *p += 1;
            loop {
                args.push(term(b, p, depth + 1)?);
                match b.get(*p) {
                    Some(b',') => *p += 1,
                    Some(b'}') => {
                        *p += 1;
                        break;
                    }
                    _ => anyhow::bail!("SourceShape"),
                }
            }
        }
        Ok(Ast { name, args })
    }
    let mut p = 0;
    let mut out = Vec::new();
    while p < s.len() {
        if b"\n\r".contains(&s.as_bytes()[p]) {
            p += 1;
            continue;
        }
        out.push(term(s.as_bytes(), &mut p, 0)?);
    }
    Ok(out)
}
fn source_quote(s: &Submission, r: &Request) -> Result<template::Quote> {
    let tree = ast(&s.source)?;
    require(
        tree.len() == 2
            && tree.iter().all(|f| f.name == "fn" && f.args.len() == 3)
            && tree[0].args[0].text() == "main"
            && tree[1].args[0].text() == "query_loop",
        Refusal::LinkedShape,
    )?;
    let main = &tree[0].args[2];
    let body = &tree[1].args[2];
    let q = "p0_field{p0_field{f,0},0}";
    let k = "p0_field{p0_field{p0_field{f,1},1},0}";
    require(
        main.text()
            == format!(
                "query_loop{{{{{{{},{}}},{{p0_field{{a,0}},{{p0_field{{a,1}},0}}}}}}}}",
                r.summaries[r.root].h + 1,
                r.root
            ),
        Refusal::LinkedShape,
    )?;
    require(
        body.name == "if"
            && body.args.len() == 3
            && body.args[0].text() == format!("eq{{{k},0}}")
            && body.args[1].text() == "{0,{p0_field{p0_field{f,1},0},0}}",
        Refusal::LinkedShape,
    )?;
    let guard = &body.args[2];
    require(
        guard.name == "if"
            && guard.args.len() == 3
            && guard.args[0].text() == format!("eq{{{q},0}}")
            && guard.args[1].text() == "{2,{0,0}}",
        Refusal::LinkedShape,
    )?;
    let mut quote = template::Quote::default();
    quote.instructions = 64;
    fn core(t: &Ast, q: &mut template::Quote) -> Result<()> {
        if !t.args.is_empty() {
            if let Some(p) = template::source_primitive(&t.name) {
                *q.core.entry(p).or_default() += 1;
            } else {
                require(
                    matches!(t.name.as_str(), "" | "if" | "p0_field" | "query_loop"),
                    Refusal::LinkedShape,
                )?;
            }
        }
        for child in &t.args {
            core(child, q)?;
        }
        Ok(())
    }
    fn census(t: &Ast, depth: usize, q: &mut template::Quote, fuel: &str) -> Result<()> {
        if t.name == "if" {
            require(t.args.len() == 3, Refusal::LinkedShape)?;
            q.conditionals += 1;
            q.instructions += t.args[0].nodes();
            census(&t.args[1], depth + 1, q, fuel)?;
            census(&t.args[2], depth + 1, q, fuel)?;
        } else {
            q.instructions += t.nodes() + 4;
            if t.name == "query_loop" {
                q.tails += 1;
                require(t.args.len() == 1, Refusal::LinkedShape)?;
                let f = &t.args[0];
                require(
                    f.name.is_empty()
                        && f.args.len() == 2
                        && f.args[0].args.len() == 2
                        && f.args[1].args.len() == 2
                        && f.args[1].args[1].args.len() == 2,
                    Refusal::LinkedShape,
                )?;
                let decrement = &f.args[0].args[0];
                require(
                    template::source_primitive(&decrement.name)
                        == Some(crate::pcg::primitive::PrimitiveId::I64SubChecked)
                        && decrement.args.len() == 2
                        && decrement.args[0].text() == fuel
                        && decrement.args[1].text() == "1",
                    Refusal::LinkedShape,
                )?;
            } else {
                q.exits += 1;
                q.exit_scan_steps += q.instructions + depth + 32;
            }
        }
        Ok(())
    }
    core(main, &mut quote)?;
    core(body, &mut quote)?;
    quote.instructions += main.nodes();
    census(body, 0, &mut quote, q)?;
    quote.paths = 32 + 3 * quote.conditionals + quote.exits;
    quote.blocks = 8 + 2 * quote.conditionals;
    quote.steps = quote.instructions + quote.exit_scan_steps + quote.exits + 128;
    Ok(quote)
}
struct Checked {
    request: Request,
    model: Model,
    invocations: Vec<association::InvocationContext>,
    quote: template::Quote,
    source_id: String,
}
#[derive(Clone)]
struct Funding {
    link: usize,
    init: u64,
    each: Vec<u64>,
    total: u64,
}
impl Funding {
    fn ample(rows: usize) -> Self {
        Self {
            link: 65_536,
            init: 5_000_000,
            each: vec![5_000_000; rows],
            total: 5_000_000,
        }
    }
}
fn prelink(s: &Submission, f: &Funding, c: &mut Seen) -> Result<Checked> {
    prelink_traced(s, f, c, &mut Vec::new())
}
fn stage<T>(trace: &mut Vec<Value>, name: &str, result: Result<T>) -> Result<T> {
    trace.push(json!({"stage":name,"outcome":match &result { Ok(_)=>"PASS".into(),Err(e)=>format!("REFUSED {e}") }}));
    result
}
fn prelink_traced(s: &Submission, f: &Funding, c: &mut Seen, trace: &mut Vec<Value>) -> Result<Checked> {
    c.checks += 1;
    let (r, model) = stage(trace, "request", request(s))?;
    stage(
        trace,
        "constants",
        require(s.constants == constants(&r, model), Refusal::Constants),
    )?;
    stage(trace, "canonical-source", canonical::check(s, &r, model))?;
    stage(
        trace,
        "source-route",
        require(
            matches!(r.nodes[r.root], Node::Cat(..)),
            Refusal::UnsupportedAcyclicDiagnostic,
        ),
    )?;
    stage(trace, "target-association", association::check(s, &r))?;
    stage(trace, "evidence", evidence(s, &r, model))?;
    require(
        s.emission["source_sha256"] == digest(s.source.as_bytes())
            && s.emission["constants_sha256"] == digest(&s.constants)
            && s.emission["request_id"] == r.id
            && s.emission["profile_id"] == PROFILE
            && s.emission["implementation_id"] == s.implementation
            && s.constructor["request"] == parse(&s.request, MAX_RECORD)?,
        Refusal::InputIdentity,
    )?;
    require(
        !s.case.rows.is_empty() && s.case.rows.len() <= 128 && f.each.len() == s.case.rows.len(),
        Refusal::InputIdentity,
    )?;
    if matches!(model, Model::Lower | Model::Upper) {
        for row in &s.case.rows {
            let v = parse(row.invocation.as_bytes(), 4096)?;
            let a = arr(&v, 5)?;
            ensure!(
                a[0] == "gq-invocation" && a[1] == "1" && a[2] == r.id,
                "InvocationIdentity"
            );
            let start = text(&a[3])?;
            let digits = start.strip_prefix('-').unwrap_or(start);
            require(
                start == "0"
                    || (!digits.is_empty() && !digits.starts_with('0') && digits.bytes().all(|b| b.is_ascii_digit())),
                Refusal::InputIdentity,
            )?;
            require(start.parse::<i64>().is_ok(), Refusal::UnsupportedDomain)?;
        }
    }
    let invocations = s
        .case
        .rows
        .iter()
        .map(|row| association::InvocationContext::new(s, &r, row.invocation.as_bytes()))
        .collect::<Result<Vec<_>>>()?;
    if matches!(model, Model::Lower | Model::Upper) {
        let (lo, hi) = r.summaries[r.root].extrema.unwrap_or((0, 0));
        for context in &invocations {
            let x = context.initial_x;
            require(
                L <= x as i128 + lo.min(0) && x as i128 + hi.max(0) <= U,
                Refusal::UnsupportedDomain,
            )?;
        }
    }
    let quote = source_quote(s, &r)?;
    require(quote.paths <= 16_384 && quote.steps <= 65_536, Refusal::LinkedShape)?;
    require(f.link >= quote.steps, Refusal::LinkFunding)?;
    Ok(Checked {
        request: r,
        model,
        invocations,
        quote,
        source_id: digest(s.source.as_bytes()),
    })
}
fn linked(s: &Submission, a: &Checked, c: &mut Seen) -> Result<crate::lir::module::LirModule> {
    let fixture = Fixture {
        label: format!("slice_{}", s.case.case.replace('-', "_")),
        group: "slice".into(),
        request: String::from_utf8(s.request.clone())?,
        source: s.source.clone(),
        constants: String::from_utf8(s.constants.clone())?,
        binding: Binding {
            profile: PROFILE.into(),
            compiler: COMPILER.into(),
            template: canonical::identity(),
            grammar: a.request.grammar_id.clone(),
            model: a.request.model_id.clone(),
            observer: a.request.observer_id.clone(),
            request: a.request.id.clone(),
            source: digest(s.source.as_bytes()),
            constants: digest(&s.constants),
        },
        rows: vec![],
    };
    let admission = Admission {
        request: a.request.clone(),
        quote: a.quote.clone(),
        runtime_quote: 0,
    };
    let mut old = Counters::default();
    c.links += 1;
    let module = link(&fixture, &admission, Policy::default(), &mut old)?;
    require(old.links == 1, Refusal::LinkedShape)?;
    println!(
        "GQ_SLICE_LINK {}",
        json!({"case":s.case.case,"compiler":COMPILER,"source":digest(s.source.as_bytes()),"request":a.request.id,"model":a.request.model_id,"observer":a.request.observer_id,"canonical_checker":canonical::identity(),"emitter_template":trust()["G_EMITTER/emitter.py"],"implementation_association":s.emission["implementation_association_id"],"evidence_module":s.evidence.as_ref().unwrap().entry["instance_module"]["sha256"]})
    );
    Ok(module)
}

#[derive(Debug)]
struct Bound {
    init: u64,
    each: u64,
    total: u64,
    entry: crate::lir::ids::LirFunctionId,
    initializer: crate::lir::ids::LirFunctionId,
}
fn bound(m: &crate::lir::module::LirModule, a: &Checked) -> Result<Bound> {
    // Semantic call authority remains the compiler's complete source replay.
    m.private_p0_s1
        .as_ref()
        .ok_or(Refusal::LinkedShape)?
        .validate_module_structure(m)?;
    let initializer = m.private_p0_s1.as_ref().ok_or(Refusal::LinkedShape)?.roots()[0];
    let entries = m
        .functions
        .iter()
        .filter(|(_, f)| f.abi_signature.params.len() == 3 && f.abi_signature.returns.len() == 3)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    require(entries.len() == 1, Refusal::LinkedShape)?;
    let entry = entries[0];
    let loops = m
        .functions
        .values()
        .filter(|f| f.abi_signature.params.len() == 6 && f.abi_signature.returns.len() == 3)
        .count();
    require(loops == 1, Refusal::LinkedShape)?;
    for (id, f) in m.functions.iter() {
        if f.abi_signature.params.len() == 3 || f.abi_signature.params.len() == 6 {
            require(
                f.abi_signature
                    .params
                    .iter()
                    .skip(1)
                    .all(|p| p.ty == crate::lir::types::LirType::I64)
                    && f.abi_signature
                        .returns
                        .iter()
                        .all(|p| p.ty == crate::lir::types::LirType::I64),
                Refusal::LinkedShape,
            )?;
        }
        println!(
            "GQ_SLICE_FUNCTION {}",
            json!({"function":format!("{id:?}"),"origin":format!("{:?}",f.origin),"params":f.abi_signature.params.len(),"returns":f.abi_signature.returns.len(),"blocks":f.blocks.len(),"instructions":f.instructions.len()})
        );
    }
    let fingerprint = json!({"compiler":COMPILER,"profile":PROFILE,"request":a.request.id,
        "roots":m.private_p0_s1.as_ref().unwrap().roots().iter().map(|id|format!("{id:?}")).collect::<Vec<_>>(),
        "functions":m.functions.iter().map(|(id,f)|json!({"id":format!("{id:?}"),"origin":format!("{:?}",f.origin),"abi":format!("{:?}",f.abi_signature),"entry":format!("{:?}",f.entry_block),
            "instructions":f.instructions.iter().map(|(id,i)|json!({"id":format!("{id:?}"),"operation":format!("{:?}",i.operation),"results":format!("{:?}",i.results)})).collect::<Vec<_>>(),
            "blocks":f.blocks.iter().map(|(id,b)|json!({"id":format!("{id:?}"),"params":format!("{:?}",b.params),"instructions":format!("{:?}",b.instructions),"terminator":format!("{:?}",b.terminator.as_ref().map(|t|&t.operation))})).collect::<Vec<_>>()
        })).collect::<Vec<_>>()});
    let raw = canonical(&fingerprint);
    let path = PathBuf::from(std::env::var("GQ_RECEIVER_DIR")?).join(format!("{}.lir-functions.json", a.request.id));
    std::fs::write(&path, &raw)?;
    println!(
        "GQ_SLICE_LIR {}",
        json!({"request":a.request.id,"sha256":digest(&raw),"bytes":raw.len(),"scope":"actual executable function bodies, ABI, roots and origins; not a complete allocation/representation-metadata digest"})
    );
    fn cost(
        m: &crate::lir::module::LirModule,
        id: crate::lir::ids::LirFunctionId,
        h: u64,
        stack: &mut Vec<crate::lir::ids::LirFunctionId>,
    ) -> Result<u64> {
        require(!stack.contains(&id), Refusal::LinkedShape)?;
        stack.push(id);
        let f = &m.functions[id];
        let mut edges = vec![Vec::new(); f.blocks.len()];
        let mut lower_numbered = 0;
        for (i, b) in f.blocks.iter() {
            let t = &b.terminator.as_ref().ok_or(Refusal::LinkedShape)?.operation;
            edges[i.index()] = match t {
                Terminator::Jump { target, .. } => vec![*target],
                Terminator::Branch {
                    then_target,
                    else_target,
                    ..
                } => vec![*then_target, *else_target],
                Terminator::Return { .. } => vec![],
                _ => return Err(Refusal::LinkedShape.into()),
            };
            for target in &edges[i.index()] {
                require(target.index() < f.blocks.len(), Refusal::LinkedShape)?;
                lower_numbered += usize::from(target.index() <= i.index());
            }
        }
        fn walk(
            id: crate::lir::ids::BlockId,
            edges: &[Vec<crate::lir::ids::BlockId>],
            state: &mut [u8],
            back: &mut Vec<(crate::lir::ids::BlockId, crate::lir::ids::BlockId)>,
        ) {
            state[id.index()] = 1;
            for &target in &edges[id.index()] {
                if state[target.index()] == 0 {
                    walk(target, edges, state, back);
                } else if state[target.index()] == 1 {
                    back.push((id, target));
                }
            }
            state[id.index()] = 2;
        }
        let mut state = vec![0; f.blocks.len()];
        let mut backedges = Vec::new();
        walk(
            f.entry_block.ok_or(Refusal::LinkedShape)?,
            &edges,
            &mut state,
            &mut backedges,
        );
        for i in 0..state.len() {
            if state[i] == 0 {
                walk(crate::lir::ids::BlockId::new(i), &edges, &mut state, &mut backedges);
            }
        }
        let cyclic = !backedges.is_empty();
        let mut header = None;
        for &(origin, target) in &backedges {
            let t = &f.blocks[origin].terminator.as_ref().unwrap().operation;
            let params = &f.blocks[target].params;
            require(
                matches!(t,Terminator::Jump{args,..} if args.len()==params.len())
                    && f.abi_signature.params.len() == 6
                    && (params.len() == 5 || params.len() == 6)
                    && params
                        .iter()
                        .filter(|v| f.values[**v].lir_type == crate::lir::types::LirType::I64)
                        .count()
                        == 5
                    && params.iter().all(|v| {
                        matches!(
                            f.values[*v].lir_type,
                            crate::lir::types::LirType::I64 | crate::lir::types::LirType::EnvironmentRef
                        )
                    }),
                Refusal::LinkedShape,
            )?;
            if let Some(prior) = header {
                require(prior == target, Refusal::LinkedShape)?;
            } else {
                header = Some(target);
            }
        }
        if f.abi_signature.params.len() == 6 && f.abi_signature.returns.len() == 3 {
            require(cyclic, Refusal::LinkedShape)?;
        }
        println!(
            "GQ_SLICE_CFG {}",
            json!({"function":format!("{id:?}"),"lower_numbered_edges":lower_numbered,"dfs_backedges":backedges.len(),"header":format!("{header:?}"),"sweeps":if cyclic{h+2}else{1}})
        );
        let mut n = f.blocks.values().map(|b| b.instructions.len() as u64 + 1).sum::<u64>();
        for i in f.instructions.values() {
            match &i.operation {
                Instruction::CallStatic { function, .. } => {
                    n = n
                        .checked_add(cost(m, *function, h, stack)?)
                        .ok_or(Refusal::LinkedShape)?
                }
                Instruction::CallIndirect { signature, .. } => {
                    // Account-only overapproximation: sum every module function
                    // with the actual physical signature. This selects/authorizes
                    // no callee; source replay and the interpreter own that gate.
                    let candidates = m
                        .functions
                        .iter()
                        .filter(|(_, candidate)| candidate.abi_signature == m.abi_signatures[*signature])
                        .map(|(id, _)| id)
                        .collect::<Vec<_>>();
                    require(!candidates.is_empty(), Refusal::LinkedShape)?;
                    println!(
                        "GQ_SLICE_CALL {}",
                        json!({"owner":format!("{id:?}"),"signature":format!("{signature:?}"),"account_only_candidates":candidates.iter().map(|x|format!("{x:?}")).collect::<Vec<_>>()})
                    );
                    for candidate in candidates {
                        n = n
                            .checked_add(cost(m, candidate, h, stack)?)
                            .ok_or(Refusal::LinkedShape)?;
                    }
                }
                _ => {}
            }
        }
        stack.pop();
        Ok(n.checked_mul(if cyclic { h + 2 } else { 1 })
            .ok_or(Refusal::LinkedShape)?)
    }
    let h = a.request.summaries[a.request.root].h as u64;
    let init = cost(m, initializer, h, &mut vec![])?;
    let each = cost(m, entry, h, &mut vec![])?;
    let total = init
        .checked_add(
            each.checked_mul(a.invocations.len() as u64)
                .ok_or(Refusal::LinkedShape)?,
        )
        .ok_or(Refusal::LinkedShape)?;
    require(total <= 5_000_000, Refusal::LinkedShape)?;
    println!(
        "GQ_SLICE_BOUND {}",
        json!({"init":init,"each":each,"count":a.invocations.len(),"total":total,"height":h,"basis":"actual linked blocks/instructions, DFS cycle cuts, conservative acyclic call-cost graph; each cyclic scalar function <= h+2 sweeps, certified initial fuel h+1 and checked full-frame decrements"})
    );
    Ok(Bound {
        init,
        each,
        total,
        entry,
        initializer,
    })
}
#[derive(Clone, Copy, Default)]
struct Control {
    meter_stop: bool,
    bad_cleanup: bool,
    early_terminal: bool,
    returned: Option<[i64; 3]>,
    // None preserves the old all-row override; Some selects a post-execute fault.
    returned_row: Option<usize>,
}
#[derive(Debug)]
struct Report {
    primary: Option<Refusal>,
    secondary: Vec<Refusal>,
    answers: Vec<Diagnostic>,
    actual: u64,
}
fn decode_report(values: &[i64], original_k: i64, non_total: bool) -> Result<Diagnostic> {
    decode(values, original_k, non_total).map_err(|e| match e.downcast_ref::<DecodeError>() {
        Some(DecodeError::InfrastructureSentinel) => Refusal::Infrastructure.into(),
        _ => Refusal::InvalidResult.into(),
    })
}
fn execution(
    m: &crate::lir::module::LirModule,
    a: &Checked,
    f: &Funding,
    b: &Bound,
    c: &mut Seen,
    control: Control,
) -> Report {
    let mut report = Report {
        primary: None,
        secondary: vec![],
        answers: vec![],
        actual: 0,
    };
    if f.init < b.init || f.total < b.init {
        report.primary = Some(Refusal::InitFunding);
        return report;
    }
    let meter = if control.meter_stop { b.init } else { b.total };
    c.interpreters += 1;
    let mut interpreter = match Interpreter::validate_with_limits(
        m,
        InterpreterLimits {
            max_call_depth: 64,
            max_steps: meter,
        },
    ) {
        Ok(i) => i,
        Err(_) => {
            report.primary = Some(Refusal::Infrastructure);
            return report;
        }
    };
    let mut environment = None;
    let result = (|| -> Result<Vec<Diagnostic>> {
        c.initializations += 1;
        let profile = executable_fund_setup(&interpreter, b.initializer, P0S1Profile::single(0)?);
        let values = interpreter
            .initialize_p0_s1_root(b.initializer, profile)
            .map_err(|_| Refusal::Infrastructure)?;
        let [RuntimeValue::Function(entry), env @ RuntimeValue::Environment(_)] = values.as_slice() else {
            return Err(Refusal::LinkedShape.into());
        };
        environment = Some(env.clone());
        require(*entry == b.entry, Refusal::LinkedShape)?;
        require(
            interpreter.p0_s1_entry_state_for_test().0 <= b.init,
            Refusal::Infrastructure,
        )?;
        let mut declared_remaining = f.total - b.init;
        let mut staged = Vec::new();
        for (row, context) in a.invocations.iter().enumerate() {
            context.validate(&a.source_id, &a.request)?;
            let (x, k) = (context.initial_x, context.original_k);
            require(
                f.each[row] >= b.each && declared_remaining >= b.each,
                Refusal::InvocationFunding,
            )?;
            declared_remaining -= b.each;
            let profile = executable_fund_setup(
                &interpreter,
                *entry,
                P0S1Profile {
                    root_records: 1,
                    setup_request_bytes: P0S1Profile::setup_request(1)?,
                    payload_request_bytes: 0,
                    initialization_words: 0,
                    terminal_records: 1,
                },
            );
            let before = interpreter.p0_s1_entry_state_for_test().0;
            require(
                control.meter_stop || before + b.each <= b.total,
                Refusal::InvocationFunding,
            )?;
            c.invocations += 1;
            let output = interpreter
                .execute_with_p0_s1_profile(
                    *entry,
                    &[env.clone(), RuntimeValue::I64(x), RuntimeValue::I64(k)],
                    profile,
                )
                .map_err(|error| {
                    println!("GQ_SLICE_RUNTIME_ERROR {error}");
                    if error.contains("InterpreterStepLimit") {
                        Refusal::RuntimeMeter
                    } else {
                        Refusal::Infrastructure
                    }
                })?;
            let after = interpreter.p0_s1_entry_state_for_test().0;
            require(after >= before && after - before <= b.each, Refusal::Infrastructure)?;
            let mut scalar = output
                .iter()
                .map(|v| v.as_i64().map_err(|_| Refusal::InvalidResult))
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if control.returned_row.is_none() || control.returned_row == Some(row) {
                if let Some(injected) = control.returned {
                    scalar = injected.to_vec();
                }
            }
            let diagnostic = decode_report(&scalar, context.original_k, a.model != Model::Wrapping)?;
            let receipt = interpreter.p0_s1_receipt().ok_or(Refusal::Cleanup)?;
            require(
                interpreter.p0_s1_entry_state_for_test().2 == 0
                    && receipt.live_roots == 0
                    && receipt.backing_allocations == receipt.backing_deallocations
                    && receipt.metadata_request_bytes == receipt.metadata_released_bytes,
                Refusal::Cleanup,
            )?;
            println!(
                "GQ_SLICE_ROW {}",
                json!({"request":a.request.id,"row":row,"x":x,"k":k,"invocation":context.invocation_id,"context":context.identity(),"result":scalar,"before":before,"after":after,"delta":after-before,"bound":b.each,"setup_bytes":profile.setup_request_bytes})
            );
            staged.push(diagnostic);
        }
        Ok(staged)
    })();
    let staged = match result {
        Ok(v) => v,
        Err(e) => {
            report.primary = Some(e.downcast_ref::<Refusal>().copied().unwrap_or(Refusal::Infrastructure));
            vec![]
        }
    };
    let mut failure = |r: Refusal| {
        if report.primary.is_none() {
            report.primary = Some(r);
        } else {
            report.secondary.push(r);
        }
    };
    if control.early_terminal {
        c.terminal += 1;
        if interpreter.finish().is_err() {
            failure(Refusal::Terminal);
        }
    }
    if control.bad_cleanup {
        c.cleanup += 1;
        if interpreter.release_root(&RuntimeValue::I64(0)).is_err() {
            failure(Refusal::Cleanup);
        }
    }
    if let Some(env) = environment {
        c.cleanup += 1;
        if interpreter.release_root(&env).is_err() {
            failure(Refusal::Cleanup);
        }
    }
    c.terminal += 1;
    match interpreter.finish() {
        Ok(s) => {
            if s.live_heap_objects != 0 || s.live_root_tokens != 0 || s.total_allocations != s.total_destructions {
                failure(Refusal::Terminal);
            }
        }
        Err(e) => {
            println!("GQ_SLICE_TERMINAL_ERROR {e:?}");
            failure(Refusal::Terminal);
        }
    }
    if interpreter
        .heap
        .environments
        .values()
        .any(|e| e.storage == EnvironmentStorage::RcHeap && (e.alive || e.captures.capacity() != 0))
    {
        failure(Refusal::Cleanup);
    }
    report.actual = interpreter.p0_s1_entry_state_for_test().0;
    if report.primary.is_none() {
        report.answers = staged;
    }
    println!(
        "GQ_SLICE_FINISH {}",
        json!({"request":a.request.id,"primary":format!("{:?}",report.primary),"secondary":format!("{:?}",report.secondary),"published_observations":report.answers.len(),"actual":report.actual,"bound":b.total,"counters":format!("{c:?}")})
    );
    report
}
fn run_group(prefix: &str) {
    let mut programs = 0;
    let mut rows = 0;
    for case in cases().into_iter().filter(|c| c.case.starts_with(prefix)) {
        let s = submission(case).unwrap();
        let mut seen = Seen::default();
        let funding = Funding::ample(s.case.rows.len());
        let checked = prelink(&s, &funding, &mut seen).unwrap_or_else(|e| panic!("{}: {e:#}", s.case.case));
        let module = linked(&s, &checked, &mut seen).unwrap_or_else(|e| panic!("{}: {e:#}", s.case.case));
        let budget = bound(&module, &checked).unwrap();
        let funding = Funding {
            init: budget.init,
            each: vec![budget.each; s.case.rows.len()],
            total: budget.total,
            ..funding
        };
        let report = execution(&module, &checked, &funding, &budget, &mut seen, Control::default());
        assert_eq!(report.primary, None, "{}: {report:?}", s.case.case);
        assert!(report.secondary.is_empty());
        assert!(report.actual <= budget.total);
        assert_eq!(report.answers.len(), s.case.rows.len());
        for (index, (got, row)) in report.answers.iter().zip(&s.case.rows).enumerate() {
            let k = checked.invocations[index].original_k;
            assert_eq!(
                *got,
                decode(&row.diagnostic, k, checked.model != Model::Wrapping).unwrap(),
                "{} row {index}",
                s.case.case
            );
        }
        assert_eq!(
            (
                seen.links,
                seen.interpreters,
                seen.initializations,
                seen.invocations,
                seen.cleanup,
                seen.terminal
            ),
            (1, 1, 1, s.case.rows.len(), 1, 1)
        );
        println!(
            "GQ_SLICE_CASE {}",
            json!({"case":s.case.case,"kind":s.case.kind,"rows":report.answers.len(),"static_realization_interval":s.case.realization_interval,"oracle_before_execution":true,"first_failures":s.case.rows.iter().filter(|r|r.diagnostic[0]==1).count()})
        );
        programs += 1;
        rows += report.answers.len();
    }
    assert!(programs > 0);
    println!("GQ_SLICE_PANEL prefix={prefix} programs={programs} rows={rows}");
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_slice_emitted_worked_with_kernel_evidence() {
    run_group("worked");
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_slice_emitted_g16_with_kernel_evidence() {
    run_group("g16");
}
fn refused(s: &Submission, f: &Funding, want: Refusal) {
    let mut seen = Seen::default();
    let got = prelink(s, f, &mut seen).err().expect("must refuse");
    assert_eq!(got.downcast_ref::<Refusal>(), Some(&want), "{got:#}");
    assert_eq!(
        seen,
        Seen {
            checks: 1,
            ..Default::default()
        }
    );
    println!(
        "GQ_SLICE_REFUSED {}",
        json!({"case":s.case.case,"reason":format!("{want:?}"),"counters":format!("{seen:?}")})
    );
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_slice_evidence_and_realization_refusals_before_link() {
    let all = cases();
    let good = submission(all[0].clone()).unwrap();
    let funding = Funding::ample(good.case.rows.len());
    let loader_root = PathBuf::from(std::env::var("GQ_RECEIVER_DIR").unwrap()).join("loader_controls");
    std::fs::create_dir_all(loader_root.join("E_LEAN/lean")).unwrap();
    for (rel, raw, want) in [
        ("E_LEAN/EVIDENCE_MANIFEST.json", None, Refusal::MissingEvidence),
        (
            "E_LEAN/EVIDENCE_MANIFEST.json",
            Some(b"changed manifest".as_slice()),
            Refusal::ManifestIdentity,
        ),
        (
            "E_LEAN/lean/Inst_worked_checked_i64.lean",
            Some(b"changed module".as_slice()),
            Refusal::ModuleHash,
        ),
    ] {
        if let Some(bytes) = raw {
            std::fs::write(loader_root.join(rel), bytes).unwrap();
        }
        let error = load(&loader_root, rel).unwrap_err();
        assert_eq!(error.downcast_ref::<Refusal>(), Some(&want));
        println!(
            "GQ_SLICE_LOADER_REFUSED {}",
            json!({"reason":format!("{want:?}"),"links":0,"interpreters":0,"invocations":0})
        );
    }
    let mut bad = good.clone();
    bad.evidence = None;
    refused(&bad, &funding, Refusal::MissingEvidence);
    let other = submission(all[1].clone()).unwrap();
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().entry = other.evidence.unwrap().entry;
    refused(&bad, &funding, Refusal::EvidenceModel);
    let observers: Vec<Value> = serde_json::from_str(include_str!("fixtures/observers.json")).unwrap();
    let wrong = observers
        .iter()
        .find(|o| o["id"] != good.evidence.as_ref().unwrap().entry["request"]["observer_id"])
        .unwrap();
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().entry["request"]["observer_id"] = wrong["id"].clone();
    refused(&bad, &funding, Refusal::EvidenceObserver);
    let mut bad = good.clone();
    bad.target["implementation_id"] = json!("0".repeat(64));
    refused(&bad, &funding, Refusal::ChangedTarget);
    let mut bad = good.clone();
    bad.compiler = "0".repeat(40);
    refused(&bad, &funding, Refusal::ChangedTarget);
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().entry["instance_module"]["sha256"] = json!("0".repeat(64));
    refused(&bad, &funding, Refusal::ModuleHash);
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().module.push(b' ');
    refused(&bad, &funding, Refusal::ModuleHash);
    let mut bad = good.clone();
    bad.source.push('\n');
    refused(&bad, &funding, Refusal::CanonicalSource);
    let mut bad = good.clone();
    bad.constants.push(b' ');
    refused(&bad, &funding, Refusal::Constants);
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().manifest.push(b' ');
    refused(&bad, &funding, Refusal::ManifestIdentity);
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().entry["case"] = json!("forged");
    refused(&bad, &funding, Refusal::EvidenceAssociation);
    let mut bad = good.clone();
    bad.evidence.as_mut().unwrap().run.push(b' ');
    refused(&bad, &funding, Refusal::EvidenceRun);
    for (name, x) in [
        ("worked_lower-only", i64::MAX - 5),
        ("worked_upper-only", i64::MAX - 5),
        ("g16_lower-only", i64::MIN),
        ("g16_lower-only", i64::MAX),
    ] {
        let mut bad = submission(all.iter().find(|c| c.case == name).unwrap().clone()).unwrap();
        bad.case.rows.truncate(1);
        let r = bad.evidence.as_ref().unwrap().entry["request"]["request_id"]
            .as_str()
            .unwrap();
        bad.case.rows[0].invocation =
            String::from_utf8(canonical(&json!(["gq-invocation", "1", r, x.to_string(), ["k", "0"]]))).unwrap();
        refused(&bad, &Funding::ample(1), Refusal::UnsupportedDomain);
    }
    for start in [
        (i64::MAX as i128 + 1).to_string(),
        (i64::MIN as i128 - 1).to_string(),
        "1".repeat(100),
        format!("-{}", "1".repeat(100)),
    ] {
        let mut bad = submission(all.iter().find(|c| c.case == "worked_lower-only").unwrap().clone()).unwrap();
        bad.case.rows.truncate(1);
        let rid = bad.evidence.as_ref().unwrap().entry["request"]["request_id"]
            .as_str()
            .unwrap();
        bad.case.rows[0].invocation =
            String::from_utf8(canonical(&json!(["gq-invocation", "1", rid, start, ["k", "0"]]))).unwrap();
        refused(&bad, &Funding::ample(1), Refusal::UnsupportedDomain);
    }
    let mut bad = submission(all.iter().find(|c| c.case == "worked_lower-only").unwrap().clone()).unwrap();
    let rid = bad.evidence.as_ref().unwrap().entry["request"]["request_id"]
        .as_str()
        .unwrap();
    bad.case.rows.last_mut().unwrap().invocation = String::from_utf8(canonical(&json!([
        "gq-invocation",
        "1",
        rid,
        (i64::MAX - 5).to_string(),
        ["k", "0"]
    ])))
    .unwrap();
    refused(&bad, &Funding::ample(bad.case.rows.len()), Refusal::UnsupportedDomain);
    let mut low = funding.clone();
    let mut c = Seen::default();
    let a = prelink(&good, &funding, &mut c).unwrap();
    low.link = a.quote.steps - 1;
    refused(&good, &low, Refusal::LinkFunding);
}
#[test]
#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]
fn gq_slice_funding_meter_cleanup_and_terminal_boundaries() {
    let mut s = submission(cases()[0].clone()).unwrap();
    s.case.rows.truncate(2);
    let funding = Funding::ample(2);
    let mut seen = Seen::default();
    let a = prelink(&s, &funding, &mut seen).unwrap();
    let m = linked(&s, &a, &mut seen).unwrap();
    let b = bound(&m, &a).unwrap();
    for (label, mut f, want, init, invocations, control) in [
        (
            "init_n_minus_one",
            funding.clone(),
            Refusal::InitFunding,
            0,
            0,
            Control::default(),
        ),
        (
            "invocation_n_minus_one",
            funding.clone(),
            Refusal::InvocationFunding,
            1,
            0,
            Control::default(),
        ),
        (
            "cumulative_n_minus_one",
            funding.clone(),
            Refusal::InvocationFunding,
            1,
            1,
            Control::default(),
        ),
        (
            "meter_with_secondary_cleanup",
            funding.clone(),
            Refusal::RuntimeMeter,
            1,
            1,
            Control {
                meter_stop: true,
                bad_cleanup: true,
                early_terminal: false,
                returned: None,
                returned_row: None,
            },
        ),
        (
            "terminal_before_release",
            funding.clone(),
            Refusal::Terminal,
            1,
            2,
            Control {
                early_terminal: true,
                ..Default::default()
            },
        ),
    ] {
        match label {
            "init_n_minus_one" => f.init = b.init - 1,
            "invocation_n_minus_one" => f.each[0] = b.each - 1,
            "cumulative_n_minus_one" => f.total = b.init + b.each * 2 - 1,
            _ => {}
        }
        let mut c = seen.clone();
        let r = execution(&m, &a, &f, &b, &mut c, control);
        assert_eq!(r.primary, Some(want), "{label}: {r:?}");
        assert!(r.answers.is_empty());
        assert_eq!((c.initializations, c.invocations), (init, invocations));
        if control.bad_cleanup {
            assert_eq!(r.secondary, vec![Refusal::Cleanup]);
        }
        println!(
            "GQ_SLICE_BOUNDARY {}",
            json!({"label":label,"primary":format!("{:?}",r.primary),"secondary":format!("{:?}",r.secondary),"counters":format!("{c:?}"),"observations":r.answers.len()})
        );
    }
    assert!(matches!(
        decode(&[2, 0, 0], 1, true).unwrap_err().to_string().as_str(),
        "InfrastructureSentinel"
    ));
    assert!(decode(&[1, 0, 0], 1, true).is_err());
    assert!(decode(&[1, 1, 0], 1, false).is_err());
    assert!(decode(&[0, 0, 1], 1, true).is_err());
}

mod devset;

mod general;
