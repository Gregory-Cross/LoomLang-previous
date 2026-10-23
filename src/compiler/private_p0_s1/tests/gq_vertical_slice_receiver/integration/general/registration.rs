//! R6 finite receipt amendment: admission only; no linking or fresh execution.
use super::*;
use serde::Deserialize;
use serde::de::{MapAccess, Visitor};
use std::collections::BTreeSet;

const PROVIDER: &str = "2026-10-23-CLAUDE-E-REPAIR-CHAIN-PATCH-QUERY-EVIDENCE";
const RUN: &str = "b6c8ee47f14a47fab9720e296822837af8a088233b519d6a73ee3f5f6cf66986";

#[derive(Debug, PartialEq, Eq)]
enum RegistrationRefusal {
    DuplicateRegistryKey,
    MalformedRegistry,
}
impl std::fmt::Display for RegistrationRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RegistrationRefusal {}
struct UniqueRuns;
impl<'de> Deserialize<'de> for UniqueRuns {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Keys;
        impl<'de> Visitor<'de> for Keys {
            type Value = UniqueRuns;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a run map with unique registry keys")
            }
            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> std::result::Result<UniqueRuns, M::Error> {
                let mut seen = BTreeSet::new();
                while let Some((key, _)) = map.next_entry::<String, Value>()? {
                    if !seen.insert(key) {
                        return Err(serde::de::Error::custom("DuplicateRegistryKey"));
                    }
                }
                Ok(UniqueRuns)
            }
        }
        d.deserialize_map(Keys)
    }
}
#[derive(Deserialize)]
struct RegistryGate {
    runs: UniqueRuns,
}
// This is the finite registration/preparation gate, not a change to R5's
// runtime predicate. JSON duplicates must be caught before Value loses them.
fn registry_gate(raw: &[u8]) -> std::result::Result<(), RegistrationRefusal> {
    serde_json::from_slice::<RegistryGate>(raw)
        .map(|gate| {
            let _ = gate.runs;
        })
        .map_err(|e| {
            if e.to_string().contains("DuplicateRegistryKey") {
                RegistrationRefusal::DuplicateRegistryKey
            } else {
                RegistrationRefusal::MalformedRegistry
            }
        })
}
struct Frozen {
    files: BTreeMap<String, Vec<u8>>,
}
impl Frozen {
    fn open(env: &str, pin: &str) -> Self {
        let root = PathBuf::from(std::env::var(env).unwrap());
        let raw = std::fs::read(root.join("INPUT_BINDINGS.json")).unwrap();
        let pin: Value = serde_json::from_str(pin).unwrap();
        assert_eq!(digest(&raw), pin["sha256"].as_str().unwrap());
        let binding: Value = serde_json::from_slice(&raw).unwrap();
        let mut files = BTreeMap::new();
        for (rel, pin) in binding["files"].as_object().unwrap() {
            assert!(!rel.contains('\\') && !rel.split('/').any(|s| s.is_empty() || s == ".."));
            let p = root.join(rel);
            let st = std::fs::symlink_metadata(&p).unwrap();
            assert!(st.is_file() && !st.file_type().is_symlink());
            let bytes = std::fs::read(p).unwrap();
            assert_eq!(st.len(), pin["bytes"].as_u64().unwrap());
            assert_eq!(digest(&bytes), pin["sha256"].as_str().unwrap());
            files.insert(rel.clone(), bytes);
        }
        Self { files }
    }
    fn raw(&self, p: &str) -> Vec<u8> {
        self.files[p].clone()
    }
    fn json(&self, p: &str) -> Value {
        serde_json::from_slice(&self.files[p]).unwrap()
    }
    fn evidence(&self, entry: Value, fresh: bool) -> Evidence {
        let (manifest, prefix) = if fresh {
            ("E2/E2_EVIDENCE_MANIFEST.json", "E2")
        } else {
            ("E/EVIDENCE_MANIFEST.json", "E")
        };
        let run = registry()["runs"][entry["run_evidence"]["run_json_sha256"].as_str().unwrap()]["path"]
            .as_str()
            .unwrap()
            .to_owned();
        Evidence {
            manifest: self.raw(manifest),
            module: self.raw(&format!(
                "{prefix}/{}",
                entry["instance_module"]["path"].as_str().unwrap()
            )),
            checker: self.raw(&format!("{prefix}/{}", entry["checker"]["module"].as_str().unwrap())),
            run: self.raw(&run),
            entry,
        }
    }
}
fn decimal(v: &Value) -> String {
    v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())
}
fn submission(data: &Frozen, paths: &Value, evidence: Evidence, old: &Frozen, case: String) -> Submission {
    let get = |name: &str| data.raw(paths[name].as_str().unwrap());
    let request = get("request");
    let invocation = canonical(&json!([
        "gq-invocation",
        "1",
        digest(&request),
        "0",
        ["k", decimal(&evidence.entry["domain"]["N"])]
    ]));
    let emission_bytes = get("emission");
    let emission: Value = serde_json::from_slice(&emission_bytes).unwrap();
    let binding = old.json("G/IMPLEMENTATION_BINDING.json");
    Submission {
        case: SliceCase {
            case,
            kind: "admission-only".into(),
            realization_interval: [String::new(), String::new()],
            rows: vec![SliceRow {
                invocation: String::from_utf8(invocation).unwrap(),
                diagnostic: [0, 0, 0],
            }],
        },
        request,
        constants: get("constants"),
        source: String::from_utf8(get("source")).unwrap(),
        target: association::target(&emission),
        emission,
        emission_bytes,
        association: get("association"),
        constructor: serde_json::from_slice(&get("constructor")).unwrap(),
        compiler: COMPILER.into(),
        implementation: binding["implementation_id"].as_str().unwrap().into(),
        implementation_binding: binding,
        evidence: Some(evidence),
    }
}
fn inert(c: &Seen) {
    assert_eq!(
        (
            c.links,
            c.interpreters,
            c.initializations,
            c.invocations,
            c.cleanup,
            c.terminal
        ),
        (0, 0, 0, 0, 0, 0)
    );
}
fn admit(s: &Submission, role: &str) {
    let mut c = Seen::default();
    let mut trace = Vec::new();
    let checked = prelink(s, &Funding::ample(1), &mut c, &mut trace)
        .unwrap_or_else(|e| panic!("{}: {e}; {trace:?}", s.case.case));
    inert(&c);
    assert_eq!(checked.invocations.len(), 1);
    assert_eq!(checked.source_id, digest(s.source.as_bytes()));
    assert_eq!(checked.request.id, digest(&s.request));
    let e = s.evidence.as_ref().unwrap();
    println!(
        "GQ_R6_ADMISSION {}",
        json!({"role":role,"case":s.case.case,"request_id":checked.request.id,"revision":revision(s).unwrap(),
        "provider":e.entry["evidence_package"],"provider_manifest_sha256":digest(&e.manifest),"run_sha256":digest(&e.run),
        "module":e.entry["instance_module"],"invocation":s.case.rows[0].invocation,
        "status":"ADMITTED_BEFORE_LINK","trace":trace,"links":c.links,"interpreters":c.interpreters,
        "link_execution_cleanup":"NOT RUN: admission-only card"})
    );
}
fn reject(s: &Submission, control: &str, boundary: &str, reasons: &[Refusal]) {
    let mut c = Seen::default();
    let mut trace = Vec::new();
    let error = match prelink(s, &Funding::ample(1), &mut c, &mut trace) {
        Ok(_) => panic!("control {control} admitted"),
        Err(e) => e,
    };
    inert(&c);
    let typed = error.downcast_ref::<Refusal>().expect("typed R5 refusal");
    assert!(reasons.contains(typed), "{control}: {error}");
    let actual = trace.iter().rev().find(|s| s["outcome"] != "PASS").unwrap();
    assert_eq!(actual["stage"], boundary, "{control}: {trace:?}");
    println!(
        "GQ_R6_CONTROL {}",
        json!({"control":control,"status":"REFUSED","boundary":boundary,
        "reason":typed.to_string(),"trace":trace,"links":c.links,"interpreters":c.interpreters})
    );
}
fn rejoin(s: &mut Submission) {
    let e = s.evidence.as_mut().unwrap();
    let mut manifest: Value = serde_json::from_slice(&e.manifest).unwrap();
    let mut replacements = 0;
    for entry in manifest["cases"].as_array_mut().unwrap() {
        if entry["request"]["request_id"] == digest(&s.request) {
            *entry = e.entry.clone();
            replacements += 1;
        }
    }
    assert_eq!(replacements, 1);
    e.manifest = serde_json::to_vec(&manifest).unwrap();
}
fn old_entries(old: &Frozen) -> BTreeMap<String, Value> {
    let m = old.json("E/EVIDENCE_MANIFEST.json");
    m["cases"]
        .as_array()
        .unwrap()
        .iter()
        .chain(m["devset"]["cases"].as_array().unwrap())
        .map(|e| (e["request"]["request_id"].as_str().unwrap().to_owned(), e.clone()))
        .collect()
}

#[test]
#[ignore = "requires sealed G1/E2 and preserved R5 inputs; author admission evidence only, both shared slots"]
fn gq_r6_e2_registration_admission_only() {
    registry_gate(include_bytes!("registry.json")).unwrap();
    assert_eq!(registry()["runs"].as_object().unwrap().len(), 4);
    assert_eq!(registry()["runs"][RUN]["package"], PROVIDER);
    let fresh = Frozen::open("GQ_E2_INPUT_DIR", include_str!("registration_binding.json"));
    let old = Frozen::open("GQ_GENERAL_INPUT_DIR", include_str!("input_binding.json"));
    let panel = fresh.json("R6_PANEL.json");
    let cases = panel["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 40);
    let mut submissions = Vec::new();
    let mut ids = BTreeSet::new();
    for c in cases {
        let e = &c["manifest_entry"];
        assert_eq!(e["checker"]["revision"], 2);
        assert_eq!(e["evidence_package"], PROVIDER);
        assert_eq!(e["run_evidence"]["run_json_sha256"], RUN);
        assert!(ids.insert(c["request_id"].as_str().unwrap()));
        let p = &c["files"];
        let paths = json!({"request":p["request"]["path"],"constants":p["constants"]["path"],
            "source":p["source"]["path"],"emission":p["manifest"]["path"],
            "association":p["request_association"]["path"],"constructor":p["constructor"]["path"]});
        let s = submission(
            &fresh,
            &paths,
            fresh.evidence(e.clone(), true),
            &old,
            format!("{}_a{}", c["case"].as_str().unwrap(), c["a"].as_str().unwrap()),
        );
        admit(&s, "fresh-E2");
        submissions.push(s);
    }
    let old_entries = old_entries(&old);
    let mut originals = BTreeMap::new();
    for o in panel["originals"].as_array().unwrap() {
        let rid = o["request_id"].as_str().unwrap();
        let e = old_entries[rid].clone();
        assert_eq!(e["checker"]["revision"], 1);
        assert_ne!(e["evidence_package"], PROVIDER);
        let p = &o["files"];
        let path = |name: &str| format!("G1/{}", p[name]["path"].as_str().unwrap());
        let paths = json!({"request":path("request.json"),"constants":path("constants.json"),
            "source":path("program.loom"),"emission":path("emission.json"),
            "association":path("request-association.json"),"constructor":path("constructor.json")});
        let s = submission(
            &fresh,
            &paths,
            old.evidence(e, false),
            &old,
            o["case"].as_str().unwrap().to_owned(),
        );
        admit(&s, "original-revision1");
        originals.insert(rid.to_owned(), s);
    }
    assert_eq!(originals.len(), 3);
    // Recheck all eighty prior admitted certificates without executing their
    // panel or changing their immutable input pin. Domain/runtime are unchanged.
    let raw_panel = String::from_utf8(old.raw("PANEL.jsonl")).unwrap();
    let mut prior = 0;
    for line in raw_panel.lines() {
        let p: Value = serde_json::from_str(line).unwrap();
        if p["evidence_entry"]["outcome"] != "ADMITTED" {
            continue;
        }
        let prefix = p["emission_path"].as_str().unwrap();
        let paths = json!({"request":format!("{prefix}/request.json"),"constants":format!("{prefix}/constants.json"),
            "source":format!("{prefix}/program.loom"),"emission":format!("{prefix}/emission.json"),
            "association":format!("{prefix}/request-association.json"),"constructor":format!("{prefix}/constructor.json")});
        let s = submission(
            &old,
            &paths,
            old.evidence(old_entries[p["request_id"].as_str().unwrap()].clone(), false),
            &old,
            p["request_id"].as_str().unwrap().to_owned(),
        );
        let rev = revision(&s).unwrap();
        let (r, model) = normalized(&s, rev).unwrap();
        canonical::check(&s, &r, model).unwrap();
        association::check(&s, &r).unwrap();
        evidence(&s, &r, model, rev).unwrap();
        prior += 1;
        println!(
            "GQ_R6_PRESERVED {}",
            json!({"request_id":r.id,"revision":rev,"status":"CERTIFICATE_PASS","link_execution":"NOT RUN"})
        );
    }
    assert_eq!(prior, 80);

    let first = &submissions[0];
    let mut wrong = first.clone();
    wrong.evidence.as_mut().unwrap().entry["checker"]["revision"] = json!(1);
    rejoin(&mut wrong);
    reject(&wrong, "wrong-revision", "evidence", &[Refusal::EvidenceNotAccepted]);
    let mut wrong = first.clone();
    wrong.evidence.as_mut().unwrap().manifest = old.raw("E/EVIDENCE_MANIFEST.json");
    reject(
        &wrong,
        "wrong-provider-manifest",
        "evidence",
        &[Refusal::EvidenceAssociation],
    );
    let mut wrong = first.clone();
    let e = wrong.evidence.as_mut().unwrap();
    e.run = b"{}\n".to_vec();
    e.entry["run_evidence"]["run_json_sha256"] = json!(digest(&e.run));
    rejoin(&mut wrong);
    reject(&wrong, "unregistered-run", "evidence", &[Refusal::EvidenceRun]);
    let original = &originals[cases[0]["original_request_id"].as_str().unwrap()];
    let mut wrong = first.clone();
    wrong.request = original.request.clone();
    reject(
        &wrong,
        "original-request-in-fresh-bundle",
        "normalization/constants",
        &[Refusal::Constants, Refusal::UnsupportedEvidenceGrammar],
    );
    let mut wrong = original.clone();
    wrong.request = first.request.clone();
    reject(
        &wrong,
        "fresh-request-in-original-bundle",
        "normalization/constants",
        &[Refusal::Constants, Refusal::UnsupportedEvidenceGrammar],
    );
    let stale = cases
        .iter()
        .position(|c| c["case"] == cases[0]["case"] && c["identity_value"] == true)
        .unwrap();
    assert_ne!(stale, 0);
    let mut wrong = first.clone();
    wrong.request = submissions[stale].request.clone();
    reject(
        &wrong,
        "stale-identity-role-request",
        "normalization/constants",
        &[Refusal::Constants, Refusal::UnsupportedEvidenceGrammar],
    );
    let mut wrong = first.clone();
    wrong.source.push_str("\n");
    reject(
        &wrong,
        "changed-source",
        "canonical-source",
        &[Refusal::CanonicalSource],
    );
    let duplicate = format!("{{\"runs\":{{\"{RUN}\":{{}},\"{RUN}\":{{}}}}}}");
    assert_eq!(
        registry_gate(duplicate.as_bytes()),
        Err(RegistrationRefusal::DuplicateRegistryKey)
    );
    println!(
        "GQ_R6_CONTROL {}",
        json!({"control":"duplicate-registry-key","status":"REFUSED",
        "boundary":"registration","reason":"DuplicateRegistryKey","links":0,"interpreters":0,
        "scope":"finite registry preparation gate, not an R5 predicate change"})
    );
    println!(
        "GQ_R6_SUMMARY {}",
        json!({"fresh_admitted_before_link":40,"original_revision1_admitted":3,
        "old_certificates_preserved":80,"negative_controls":8,"links":0,"interpreters":0,"fresh_query_execution":"NOT RUN"})
    );
}
