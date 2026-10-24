//! R9 finite approved registration and proof-role checks; no runtime execution.
use super::*;
type Gate<T> = std::result::Result<T, &'static str>;
fn check(ok: bool, why: &'static str) -> Gate<()> {
    if ok { Ok(()) } else { Err(why) }
}
fn approved() -> Value {
    serde_json::from_str(include_str!("../registration_approved.json")).unwrap()
}
pub(super) fn preserve_registry(actual: &Value) -> Gate<()> {
    let expected = approved();
    let mut wanted = expected["base_registry"].clone();
    let old = wanted["runs"].as_object_mut().ok_or("OldRegistry")?;
    check(old.len() == 4, "OldRegistry")?;
    for (key, value) in expected["additional_runs"].as_object().ok_or("ApprovedRuns")? {
        check(!old.contains_key(key), "RunCollision")?;
        old.insert(key.clone(), value.clone());
    }
    check(*actual == wanted, "RegistryPreservation")
}
fn module_name(path: &str) -> Gate<&str> {
    let name = path
        .strip_prefix("lean/")
        .and_then(|s| s.strip_suffix(".lean"))
        .ok_or("ModulePath")?;
    check(
        !name.is_empty() && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
        "ModulePath",
    )?;
    Ok(name)
}
fn step<'a>(run: &'a Value, name: &str) -> Gate<(usize, &'a Value)> {
    let found = run["steps"]
        .as_array()
        .ok_or("Steps")?
        .iter()
        .enumerate()
        .filter(|(_, s)| s["step"] == name)
        .collect::<Vec<_>>();
    check(found.len() == 1, "UniqueStep")?;
    let (i, s) = found[0];
    check(s["exit"] == 0 && s["expectation_met"] == true, "SuccessfulStep")?;
    Ok((i, s))
}
fn executable(argv: &[Value], expected: &str) -> Gate<()> {
    let path = argv.first().and_then(Value::as_str).ok_or("Executable")?;
    check(
        std::path::Path::new(path).file_name().and_then(|p| p.to_str()) == Some(expected),
        "Executable",
    )
}
fn pair(run: &Value, compile: &str, kernel: &str, module: &str, source_hash: &Value) -> Gate<()> {
    check(compile != kernel, "DistinctRoles")?;
    check(run["verdict"] == "PASS", "RunVerdict")?;
    let (ci, c) = step(run, compile)?;
    let (ki, k) = step(run, kernel)?;
    check(ci < ki, "RoleOrder")?;
    let ca = c["argv"].as_array().ok_or("CompileCommand")?;
    let ka = k["argv"].as_array().ok_or("KernelCommand")?;
    executable(ca, "lean.exe")?;
    executable(ka, "leanchecker.exe")?;
    check(
        ca.len() == 4 && ca[1] == "-o" && ca[2] == format!("{module}.olean") && ca[3] == format!("{module}.lean"),
        "CompileCommand",
    )?;
    check(ka.len() == 2 && ka[1] == module, "KernelCommand")?;
    check(
        run["sources"][module]["sha256"] == *source_hash && source_hash.as_str().is_some_and(|s| s.len() == 64),
        "SourceIdentity",
    )?;
    check(
        c["olean_sha256"].as_str().is_some_and(|s| s.len() == 64)
            && c["olean_sha256"] == run["oleans_at_end"][format!("{module}.olean")],
        "OleanIdentity",
    )?;
    let steps = run["steps"].as_array().ok_or("Steps")?;
    check(
        steps.iter().filter(|s| s["argv"] == c["argv"]).count() == 1
            && steps.iter().filter(|s| s["argv"] == k["argv"]).count() == 1,
        "UniqueCommand",
    )
}
fn entry_roles(entry: &Value, runs: &BTreeMap<String, Value>, reg: &Value) -> Gate<()> {
    let claim = &entry["run_evidence"];
    let key = claim["run_json_sha256"].as_str().ok_or("RunIdentity")?;
    let run = runs.get(key).ok_or("RunIdentity")?;
    let module = module_name(entry["instance_module"]["path"].as_str().ok_or("ModulePath")?)?;
    pair(
        run,
        claim["olean_step"].as_str().ok_or("CompileRole")?,
        claim["leanchecker_step"].as_str().ok_or("KernelRole")?,
        module,
        &entry["instance_module"]["sha256"],
    )?;
    let revision = entry["checker"]["revision"]
        .as_u64()
        .ok_or("CheckerRevision")?
        .to_string();
    let checker = &reg["checkers"][revision];
    let q = &checker["qualification"];
    let qr = runs
        .get(q["run_sha256"].as_str().ok_or("CheckerQualification")?)
        .ok_or("CheckerQualification")?;
    let cm = checker["module"].as_str().ok_or("CheckerModule")?;
    check(
        entry["checker"]["sha256"] == checker["sha256"]
            && entry["checker"]["module"] == checker["path"]
            && entry["checker"]["function"] == checker["function"],
        "CheckerIdentity",
    )?;
    pair(
        qr,
        q["compile_step"].as_str().ok_or("CheckerCompile")?,
        q["kernel_step"].as_str().ok_or("CheckerKernel")?,
        cm,
        &checker["sha256"],
    )?;
    check(
        qr["oleans_at_end"][format!("{cm}.olean")] == q["olean_sha256"]
            && run["oleans_at_end"][format!("{cm}.olean")] == q["olean_sha256"],
        "CheckerOlean",
    )?;
    for field in ["lean_sha256", "leanchecker_sha256"] {
        check(
            run[field] == reg["runs"][key][field] && run[field] == q[field] && qr[field] == q[field],
            "ToolIdentity",
        )?;
    }
    Ok(())
}
fn load_runs(data: &Frozen, reg: &Value) -> BTreeMap<String, Value> {
    let mut runs = BTreeMap::new();
    let mut tools = BTreeMap::new();
    for (key, row) in reg["runs"].as_object().unwrap() {
        let raw = data.raw(row["path"].as_str().unwrap());
        assert_eq!(digest(&raw), *key);
        let run: Value = serde_json::from_slice(&raw).unwrap();
        for s in run["steps"].as_array().unwrap() {
            let path = s["argv"][0].as_str().unwrap();
            let tool = std::path::Path::new(path).file_name().unwrap().to_str().unwrap();
            let field = match tool {
                "lean.exe" => "lean_sha256",
                "leanchecker.exe" => "leanchecker_sha256",
                _ => panic!("unapproved proof tool"),
            };
            let hash = tools
                .entry(path.to_owned())
                .or_insert_with(|| digest(&std::fs::read(path).unwrap()));
            assert_eq!(*hash, run[field].as_str().unwrap());
            assert_eq!(run[field], row[field]);
        }
        runs.insert(key.clone(), run);
    }
    runs
}
fn make_submission(data: &Frozen, old: &Frozen, c: &Value, reg: &Value) -> Submission {
    let e = c["entry"].clone();
    let prefix = c["prefix"].as_str().unwrap();
    let run = reg["runs"][e["run_evidence"]["run_json_sha256"].as_str().unwrap()]["path"]
        .as_str()
        .unwrap();
    let evidence = Evidence {
        manifest: data.raw(c["manifest"].as_str().unwrap()),
        module: data.raw(&format!("{prefix}/{}", e["instance_module"]["path"].as_str().unwrap())),
        checker: data.raw(&format!("{prefix}/{}", e["checker"]["module"].as_str().unwrap())),
        run: data.raw(run),
        entry: e,
    };
    submission(data, &c["files"], evidence, old, c["case"].as_str().unwrap().to_owned())
}
fn certificate(s: &Submission) {
    original(s).unwrap();
    let rev = revision(s).unwrap();
    let (r, model) = normalized(s, rev).unwrap();
    canonical::check(s, &r, model).unwrap();
    assert!(
        matches!(r.nodes[r.root], Node::Cat(..)),
        "R7 exclusion remains in force"
    );
    association::check(s, &r).unwrap();
    evidence(s, &r, model, rev).unwrap();
    println!(
        "GQ_R9_ADMISSION {}",
        json!({"case":s.case.case,"request_id":r.id,"status":"REGISTERED_EVIDENCE_ADMITTED_BEFORE_LINK","source_account_domain_link_runtime":"NOT RUN","links":0,"invocations":0})
    );
}
fn preserve_old_request_boundaries(old: &Frozen) {
    let entries = old_entries(old);
    let mut accepted = 0;
    let mut refused = 0;
    let mut empty = 0;
    let mut anchor = None;
    for line in String::from_utf8(old.raw("PANEL.jsonl")).unwrap().lines() {
        let p: Value = serde_json::from_str(line).unwrap();
        let prefix = p["emission_path"].as_str().unwrap();
        let paths = json!({"request":format!("{prefix}/request.json"),"constants":format!("{prefix}/constants.json"),"source":format!("{prefix}/program.loom"),"emission":format!("{prefix}/emission.json"),"association":format!("{prefix}/request-association.json"),"constructor":format!("{prefix}/constructor.json")});
        // A frozen positive supplies only unused fields on the earlier refusal path.
        let e = entries.values().next().unwrap().clone();
        let mut s = submission(
            old,
            &paths,
            old.evidence(e, false),
            old,
            p["request_id"].as_str().unwrap().to_owned(),
        );
        if p["evidence_entry"]["outcome"] != "ADMITTED" {
            let error = original(&s).err().expect("prior parse refusal changed");
            assert_eq!(error.to_string(), p["evidence_entry"]["reason"].as_str().unwrap());
            refused += 1;
            continue;
        }
        s.evidence = Some(old.evidence(entries[p["request_id"].as_str().unwrap()].clone(), false));
        let (r, model) = normalized(&s, revision(&s).unwrap()).unwrap();
        accepted += 1;
        if matches!(r.nodes[r.root], Node::Empty | Node::Inc(_)) {
            let mut seen = Seen::default();
            let mut trace = Vec::new();
            let error = prelink(&s, &Funding::ample(1), &mut seen, &mut trace)
                .err()
                .expect("R7 acyclic accepted");
            assert_eq!(
                error.downcast_ref::<Refusal>(),
                Some(&Refusal::UnsupportedAcyclicDiagnostic)
            );
            assert_eq!(trace.last().unwrap()["stage"], "source-route");
            inert(&seen);
            empty += 1;
        } else if anchor.is_none() && matches!(model, Model::Checked) {
            anchor = Some(s);
        }
    }
    assert_eq!((accepted, refused, empty), (80, 792, 4));
    let mut inc = anchor.unwrap();
    let mut req = parse(&inc.request, MAX_RECORD).unwrap();
    req[2][2] = json!("0");
    req[2][3] = json!([["inc", "1"]]);
    inc.request = canonical(&req);
    let (r, model, _) = original(&inc).unwrap();
    inc.constants = constants(&r, model);
    inc.source = canonical::render(&r, model).unwrap();
    for slice in [false, true] {
        let mut seen = Seen::default();
        let mut trace = Vec::new();
        let result = if slice {
            super::super::super::prelink_traced(&inc, &Funding::ample(1), &mut seen, &mut trace)
        } else {
            prelink(&inc, &Funding::ample(1), &mut seen, &mut trace)
        };
        let error = result.err().expect("R7 Inc accepted");
        assert_eq!(
            error.downcast_ref::<Refusal>(),
            Some(&Refusal::UnsupportedAcyclicDiagnostic)
        );
        assert_eq!(trace.last().unwrap()["stage"], "source-route");
        inert(&seen);
    }
    println!(
        "GQ_R9_PRESERVATION {}",
        json!({"R5_parse_admitted":accepted,"R5_parse_refused":refused,"R7_empty_excluded":empty,"R7_inc_routes_excluded":2,"prior_runtime_selections":"NOT RUN; source and all four registry values preserved"})
    );
}
#[test]
#[ignore = "frozen R9/R6/R5 inputs and both slots; finite admission/receipt checks only, no query execution"]
fn gq_r9_e3_registration_admission_and_receipts() {
    registry_gate(include_bytes!("../registry.json")).unwrap();
    let reg = registry();
    preserve_registry(&reg).unwrap();
    // Preserve the original 40 / 3 / 80 finite checks and all eight controls.
    super::gq_r6_e2_registration_admission_only();
    let data = Frozen::open("GQ_E3_INPUT_DIR", include_str!("../registration_e3_binding.json"));
    let old = Frozen::open("GQ_GENERAL_INPUT_DIR", include_str!("../input_binding.json"));
    let runs = load_runs(&data, &reg);
    let entries = data.json("APPROVED_ENTRIES.json");
    let mut substitutions = 0;
    for record in entries["entries"].as_array().unwrap() {
        let e = &record["entry"];
        entry_roles(e, &runs, &reg).unwrap();
        let mut bad = e.clone();
        bad["run_evidence"]["leanchecker_step"] = e["run_evidence"]["olean_step"].clone();
        assert_eq!(entry_roles(&bad, &runs, &reg), Err("DistinctRoles"));
        substitutions += 1;
        let run = &runs[e["run_evidence"]["run_json_sha256"].as_str().unwrap()];
        let module = module_name(e["instance_module"]["path"].as_str().unwrap()).unwrap();
        let other = run["steps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| {
                s["argv"].as_array().is_some_and(|a| {
                    a.len() == 2 && a[1] != module && a[0].as_str().is_some_and(|s| s.ends_with("leanchecker.exe"))
                })
            })
            .unwrap();
        bad["run_evidence"]["leanchecker_step"] = other["step"].clone();
        assert!(entry_roles(&bad, &runs, &reg).is_err());
        substitutions += 1;
    }
    let sets = approved();
    let old_key = sets["base_registry"]["runs"]
        .as_object()
        .unwrap()
        .keys()
        .next()
        .unwrap();
    let new_key = sets["additional_runs"].as_object().unwrap().keys().next().unwrap();
    let mut negative_registries = Vec::new();
    let mut bad = reg.clone();
    bad["runs"][old_key]["package"] = json!("changed");
    negative_registries.push(bad);
    let mut bad = reg.clone();
    bad["runs"].as_object_mut().unwrap().remove(old_key);
    negative_registries.push(bad);
    let mut bad = reg.clone();
    bad["runs"]["unapproved"] = json!({});
    negative_registries.push(bad);
    let mut bad = reg.clone();
    bad["runs"][new_key]["package"] = json!("changed");
    negative_registries.push(bad);
    let mut bad = reg.clone();
    bad["runs"].as_object_mut().unwrap().remove(new_key);
    negative_registries.push(bad);
    let mut bad = reg.clone();
    bad["checkers"]["2"]["qualification"]["kernel_step"] = json!("changed");
    negative_registries.push(bad);
    for bad in &negative_registries {
        assert!(preserve_registry(bad).is_err());
    }
    let cases = data.json("R9_CASES.json");
    let rows = cases["cases"].as_array().unwrap();
    let mut anchor = None;
    for c in rows {
        let s = make_submission(&data, &old, c, &reg);
        entry_roles(&c["entry"], &runs, &reg).unwrap();
        certificate(&s);
        if anchor.is_none() {
            anchor = Some(s);
        }
    }
    let anchor = anchor.unwrap();
    let e = &anchor.evidence.as_ref().unwrap().entry;
    let run = &runs[e["run_evidence"]["run_json_sha256"].as_str().unwrap()];
    let module = module_name(e["instance_module"]["path"].as_str().unwrap()).unwrap();
    let compile = e["run_evidence"]["olean_step"].as_str().unwrap();
    let kernel = e["run_evidence"]["leanchecker_step"].as_str().unwrap();
    let mut mutations = Vec::new();
    let mut bad = run.clone();
    let i = step(&bad, compile).unwrap().0;
    bad["steps"][i]["olean_sha256"] = json!("0".repeat(64));
    mutations.push(bad);
    let mut bad = run.clone();
    let i = step(&bad, kernel).unwrap().0;
    bad["steps"].as_array_mut().unwrap().remove(i);
    mutations.push(bad);
    let mut bad = run.clone();
    let s = step(&bad, kernel).unwrap().1.clone();
    bad["steps"].as_array_mut().unwrap().push(s);
    mutations.push(bad);
    let mut bad = run.clone();
    let i = step(&bad, kernel).unwrap().0;
    bad["steps"][i]["argv"][1] = json!("ASigmaChecker2");
    mutations.push(bad);
    let mut bad = run.clone();
    let i = step(&bad, compile).unwrap().0;
    bad["steps"][i]["argv"][2] = json!("different.olean");
    mutations.push(bad);
    for bad in &mutations {
        assert!(pair(bad, compile, kernel, module, &e["instance_module"]["sha256"]).is_err());
    }
    for row in cases["refusals"].as_array().unwrap() {
        let mut s = anchor.clone();
        s.request = data.raw(row["request"].as_str().unwrap());
        s.evidence = None;
        let mut seen = Seen::default();
        let mut trace = Vec::new();
        let error = prelink(&s, &Funding::ample(1), &mut seen, &mut trace)
            .err()
            .expect("refusal disappeared");
        assert_eq!(error.to_string(), row["expected"].as_str().unwrap());
        inert(&seen);
        println!(
            "GQ_R9_REFUSAL {}",
            json!({"case":row["case"],"request_id":digest(&s.request),"reason":error.to_string(),"trace":trace,"links":0,"invocations":0})
        );
    }
    preserve_old_request_boundaries(&old);
    println!(
        "GQ_R9_SUMMARY {}",
        json!({"registered_new_entries":rows.len(),"all_explicit_entries_role_checked":entries["count"],"receipt_role_substitutions_refused":substitutions,"registry_mutations_refused":negative_registries.len(),"role_record_mutations_refused":mutations.len(),"retained_refusals":cases["refusals"].as_array().unwrap().len(),"links":0,"invocations":0,"scope":"finite bound author admission only; independent review/replay pending"})
    );
}
