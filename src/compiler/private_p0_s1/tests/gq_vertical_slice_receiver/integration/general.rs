//! Additive, test-only evidence receiver. The R3 slice route stays byte-identical.
use super::*;
mod literal;
mod panel;
mod runtime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseRefusal {
    Scope,
    Observer,
}
impl std::fmt::Display for ParseRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Scope => "parse/scope",
            Self::Observer => "parse/observer",
        })
    }
}
impl std::error::Error for ParseRefusal {}
fn original(s: &Submission) -> Result<(Request, Model, Value)> {
    let mut value = parse(&s.request, MAX_RECORD).map_err(|_| Refusal::InputIdentity)?;
    let a = arr(&value, 5).map_err(|_| Refusal::InputIdentity)?;
    let ob = arr(&a[4], 4).map_err(|_| Refusal::InputIdentity)?;
    if ob[2] != json!(["prefix-parameter", "k"]) {
        return Err(ParseRefusal::Scope.into());
    }
    if ob[3] != json!(["product", ["final-value"], ["first-failure"]]) {
        return Err(ParseRefusal::Observer.into());
    }
    let model = canonical(&a[3]);
    let catalog: Value = serde_json::from_str(include_str!("../fixtures/slice_models.json"))?;
    let kind = if model == CHECKED.as_bytes() {
        Model::Checked
    } else if model == WRAPPING.as_bytes() {
        Model::Wrapping
    } else if model == canonical(&catalog["lower"]) {
        Model::Lower
    } else if model == canonical(&catalog["upper"]) {
        Model::Upper
    } else {
        return Err(Refusal::UnsupportedModel.into());
    };
    let original = value.clone();
    if matches!(kind, Model::Lower | Model::Upper) {
        value[3] = serde_json::from_str(CHECKED)?;
    }
    // The existing strict parser validates every original declaration, including
    // retained lengths below zero Repeat, before any query pruning is accepted.
    let mut request = Request::read(&canonical(&value)).map_err(|_| Refusal::InputIdentity)?;
    request.id = digest(&s.request);
    request.model_id = digest(&canonical(&original[3]));
    Ok((request, kind, original))
}
fn natural(value: &Value) -> Result<i64> {
    let n = integer(value)?;
    require(n >= 0, Refusal::Constants)?;
    Ok(n)
}
fn summarize(node: &Node, prior: &[Summary]) -> Result<Summary> {
    Ok(match *node {
        Node::Empty => Summary {
            n: 0,
            delta: 0,
            extrema: None,
            h: 0,
        },
        Node::Inc(a) => Summary {
            n: 1,
            delta: a as i128,
            extrema: Some((a as i128, a as i128)),
            h: 0,
        },
        Node::Cat(l, r) => {
            let (a, b) = (&prior[l], &prior[r]);
            let n = a.n.checked_add(b.n).ok_or_else(|| anyhow::anyhow!("Length"))?;
            let delta = a
                .delta
                .checked_add(b.delta)
                .ok_or_else(|| anyhow::anyhow!("Displacement"))?;
            let shifted = b
                .extrema
                .map(|(lo, hi)| -> Result<_> {
                    Ok((
                        a.delta.checked_add(lo).ok_or_else(|| anyhow::anyhow!("Extremum"))?,
                        a.delta.checked_add(hi).ok_or_else(|| anyhow::anyhow!("Extremum"))?,
                    ))
                })
                .transpose()?;
            let extrema = match (a.extrema, shifted) {
                (None, b) => b,
                (a, None) => a,
                (Some((al, ah)), Some((bl, bh))) => Some((al.min(bl), ah.max(bh))),
            };
            Summary {
                n,
                delta,
                extrema,
                h: 1 + a.h.max(b.h),
            }
        }
    })
}
fn normalized(s: &Submission, revision: u64) -> Result<(Request, Model)> {
    require(matches!(revision, 1 | 2), Refusal::EvidenceNotAccepted)?;
    let (mut r, model, o) = original(s)?;
    let c = parse(&s.constants, MAX_RECORD).map_err(|_| Refusal::Constants)?;
    let ca = arr(&c, 10).map_err(|_| Refusal::Constants)?;
    require(ca[0] == "gq-constants" && ca[1] == "1", Refusal::Constants)?;
    let entries = arr(&ca[9], 2).map_err(|_| Refusal::Constants)?;
    require(entries[0] == "nodes", Refusal::Constants)?;
    let entries = entries[1].as_array().ok_or(Refusal::Constants)?;
    require(!entries.is_empty() && entries.len() <= MAX_NODES, Refusal::Constants)?;
    let mut nodes = Vec::new();
    let mut sums = Vec::new();
    for (i, e) in entries.iter().enumerate() {
        let e = arr(e, 7).map_err(|_| Refusal::Constants)?;
        require(e[0] == i.to_string(), Refusal::Constants)?;
        let a = e[1].as_array().ok_or(Refusal::Constants)?;
        let reference = |v: &Value| -> Result<usize> {
            let j = natural(v).map_err(|_| Refusal::Constants)? as usize;
            require(j < i, Refusal::Constants)?;
            Ok(j)
        };
        let node = match a.as_slice() {
            [tag] if tag == "empty" => Node::Empty,
            [tag, x] if tag == "inc" => Node::Inc(integer(x).map_err(|_| Refusal::Constants)?),
            [tag, l, r] if tag == "concat" => Node::Cat(reference(l)?, reference(r)?),
            _ => return Err(Refusal::Constants.into()),
        };
        sums.push(summarize(&node, &sums).map_err(|_| Refusal::Constants)?);
        nodes.push(node);
    }
    let root = natural(&ca[3][1]).map_err(|_| Refusal::Constants)? as usize;
    require(root < nodes.len(), Refusal::Constants)?;
    let original = o[2][3].as_array().ok_or(Refusal::Constants)?;
    let map = ca[8][1].as_array().ok_or(Refusal::Constants)?;
    require(
        ca[8][0] == "original-to-normalized" && map.len() == original.len(),
        Refusal::Constants,
    )?;
    let mut images = Vec::new();
    for (i, m) in map.iter().enumerate() {
        let m = arr(m, 2).map_err(|_| Refusal::Constants)?;
        require(m[0] == i.to_string(), Refusal::Constants)?;
        let m = m[1].as_array().ok_or(Refusal::Constants)?;
        images.push(match m.as_slice() {
            [tag] if tag == "query-pruned" => None,
            [tag, j] if tag == "retained" => {
                let j = natural(j).map_err(|_| Refusal::Constants)? as usize;
                require(j < nodes.len(), Refusal::Constants)?;
                Some(j)
            }
            _ => return Err(Refusal::Constants.into()),
        });
    }
    require(images.last() == Some(&Some(root)), Refusal::Constants)?;
    let mut lengths: Vec<i64> = Vec::new();
    for (i, nd) in original.iter().enumerate() {
        let a = nd.as_array().ok_or(Refusal::Constants)?;
        let reference = |v: &Value| -> Result<usize> {
            let j = natural(v).map_err(|_| Refusal::Constants)? as usize;
            require(j < i, Refusal::Constants)?;
            Ok(j)
        };
        let length = match a.as_slice() {
            [tag] if tag == "empty" => 0,
            [tag, x] if tag == "inc" => {
                integer(x).map_err(|_| Refusal::Constants)?;
                1
            }
            [tag, l, r] if tag == "concat" => lengths[reference(l)?]
                .checked_add(lengths[reference(r)?])
                .ok_or(Refusal::Constants)?,
            [tag, j] if tag == "ref" => lengths[reference(j)?],
            [tag, j, c] if tag == "repeat" => lengths[reference(j)?]
                .checked_mul(natural(c).map_err(|_| Refusal::Constants)?)
                .ok_or(Refusal::Constants)?,
            _ => return Err(Refusal::Constants.into()),
        };
        lengths.push(length);
        let Some(j) = images[i] else { continue };
        let same_cat = |l: usize, k: usize| matches!(nodes[j],Node::Cat(x,y) if images[l]==Some(x)&&images[k]==Some(y));
        let ok = match a.as_slice() {
            [tag] if tag == "empty" => matches!(nodes[j], Node::Empty),
            [tag, x] if tag == "inc" => matches!(nodes[j],Node::Inc(v) if v==integer(x).unwrap()),
            [tag, l, k] if tag == "concat" => {
                let (l, k) = (reference(l)?, reference(k)?);
                same_cat(l, k)
                    || (revision == 2
                        && ((lengths[k] == 0 && images[l] == Some(j))
                            || (lengths[l] == 0 && images[k] == Some(j))
                            || (lengths[l] == 0 && lengths[k] == 0 && sums[j].n == 0)))
            }
            [tag, b] if tag == "ref" => images[reference(b)?] == Some(j),
            [tag, b, c] if tag == "repeat" => {
                let count = natural(c).map_err(|_| Refusal::Constants)?;
                if count == 0 {
                    sums[j].n == 0
                } else if let Some(base) = images[reference(b)?] {
                    if sums[base].n == 0 {
                        sums[j].n == 0
                    } else {
                        // E's pwAt: each node is a concatenation of copies of
                        // the exact base, not merely a matching summary.
                        let mut powers: Vec<Option<i64>> = Vec::new();
                        for (v, node) in nodes.iter().enumerate() {
                            let p = if v == base {
                                Some(1)
                            } else {
                                match *node {
                                    Node::Empty => Some(0),
                                    Node::Cat(l, k) => match (powers[l], powers[k]) {
                                        (Some(x), Some(y)) => x.checked_add(y),
                                        _ => None,
                                    },
                                    _ => None,
                                }
                            };
                            powers.push(p);
                        }
                        powers[j] == Some(count)
                    }
                } else {
                    false
                }
            }
            _ => false,
        };
        require(ok, Refusal::UnsupportedEvidenceGrammar)?;
    }
    require(
        sums[root].n == *lengths.last().ok_or(Refusal::Constants)?,
        Refusal::Constants,
    )?;
    r.nodes = nodes;
    r.summaries = sums;
    r.root = root;
    let mut expected: Value = serde_json::from_slice(&constants(&r, model))?;
    expected[8] = ca[8].clone(); // Every witness entry was independently checked above.
    require(s.constants == canonical(&expected), Refusal::Constants)?;
    Ok((r, model))
}
fn registry() -> Value {
    serde_json::from_str(include_str!("general/registry.json")).unwrap()
}
fn revision(s: &Submission) -> Result<u64> {
    let e = s.evidence.as_ref().ok_or(Refusal::MissingEvidence)?;
    let reg = registry();
    let path = reg["revision_path"].as_str().ok_or(Refusal::EvidenceNotAccepted)?;
    let value = e.entry.pointer(path).ok_or(Refusal::EvidenceNotAccepted)?;
    let revision = value
        .as_u64()
        .or_else(|| match value.as_str() {
            Some("check") => Some(1),
            Some("check2") => Some(2),
            _ => None,
        })
        .ok_or(Refusal::EvidenceNotAccepted)?;
    require(matches!(revision, 1 | 2), Refusal::EvidenceNotAccepted)?;
    Ok(revision)
}
fn evidence(s: &Submission, r: &Request, model: Model, rev: u64) -> Result<()> {
    let e = s.evidence.as_ref().ok_or(Refusal::MissingEvidence)?;
    let x = &e.entry;
    let reg = registry();
    let m: Value = serde_json::from_slice(&e.manifest).map_err(|_| Refusal::ManifestIdentity)?;
    require(
        reg["formats"]
            .as_array()
            .ok_or(Refusal::ManifestIdentity)?
            .contains(&m["format"]),
        Refusal::ManifestIdentity,
    )?;
    let mut matches = Vec::new();
    for list in [&m["cases"], &m["devset"]["cases"]] {
        if let Some(list) = list.as_array() {
            matches.extend(list.iter().filter(|v| v["request"]["request_id"] == r.id));
        }
    }
    require(matches.len() == 1 && matches[0] == x, Refusal::EvidenceAssociation)?;
    require(x["request"]["model_id"] == r.model_id, Refusal::EvidenceModel)?;
    require(x["request"]["observer_id"] == r.observer_id, Refusal::EvidenceObserver)?;
    require(
        x["request"]["request_id"] == r.id
            && x["request"]["sha256"] == r.id
            && x["request"]["grammar_id"] == r.grammar_id,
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
        x["target"] == s.target
            && s.compiler == COMPILER
            && s.target == association::target(&s.emission)
            && s.target["profile_id"] == PROFILE
            && s.target["profile_registered"] == false,
        Refusal::ChangedTarget,
    )?;
    require(
        x["source"]["result_lanes"] == json!(["tag", "payload0", "payload1"])
            && x["emission"]["sha256"] == digest(&s.emission_bytes)
            && x["request_association"]["sha256"] == digest(&s.association),
        Refusal::EvidenceAssociation,
    )?;
    require(
        x["source"]["root_functions"]
            == if matches!(r.nodes[r.root], Node::Cat(..)) {
                json!(["main", "query_loop"])
            } else {
                json!(["main"])
            },
        Refusal::EvidenceSource,
    )?;
    require(x["instance_module"]["sha256"] == digest(&e.module), Refusal::ModuleHash)?;
    let checker = &reg["checkers"][rev.to_string()];
    require(
        digest(&e.checker) == checker["sha256"]
            && x["checker"]["revision"] == rev
            && x["checker"]["sha256"] == checker["sha256"]
            && x["checker"]["module"] == checker["path"]
            && x["checker"]["function"] == checker["function"],
        Refusal::EvidenceNotAccepted,
    )?;
    let text = std::str::from_utf8(&e.module).map_err(|_| Refusal::ModuleHash)?;
    let accepted = if rev == 1 {
        "theorem accepted : check req consts = true := by decide +kernel"
    } else {
        "theorem accepted : check2 req consts = true := by decide +kernel"
    };
    let claim = x
        .pointer(reg["accepted_path"].as_str().ok_or(Refusal::EvidenceNotAccepted)?)
        .and_then(Value::as_str)
        .ok_or(Refusal::EvidenceNotAccepted)?;
    require(
        claim == accepted && text.lines().filter(|line| line.trim() == accepted).count() == 1,
        Refusal::EvidenceNotAccepted,
    )?;
    literal::bind(text, "reqJ", &parse(&s.request, MAX_RECORD)?)?;
    literal::bind(text, "constsJ", &parse(&s.constants, MAX_RECORD)?)?;
    require(
        text.contains(
            "theorem parsed : parseReq reqJ = some req ∧ parseConsts constsJ = some consts := by decide +kernel",
        ),
        Refusal::EvidenceNotAccepted,
    )?;
    let namespace = x["instance_module"]["namespace"]
        .as_str()
        .ok_or(Refusal::EvidenceNotAccepted)?;
    require(
        x["checker"]["accepted_theorem"] == format!("{namespace}.accepted")
            && text.lines().any(|line| line == format!("namespace {namespace}")),
        Refusal::EvidenceNotAccepted,
    )?;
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
    let run: Value = serde_json::from_slice(&e.run).map_err(|_| Refusal::EvidenceRun)?;
    let trusted = &reg["runs"][digest(&e.run)];
    let claim = &x["run_evidence"];
    require(
        trusted.is_object()
            && claim["run_json_sha256"] == digest(&e.run)
            && run["verdict"] == "PASS"
            && claim["olean_step_met"] == true
            && claim["leanchecker_met"] == true,
        Refusal::EvidenceRun,
    )?;
    for key in ["lean_sha256", "leanchecker_sha256"] {
        require(
            run[key] == trusted[key] && run[key] == m["toolchain"][key],
            Refusal::EvidenceRun,
        )?;
    }
    let steps = run["steps"].as_array().ok_or(Refusal::EvidenceRun)?;
    // The registered complete kernel run, not the manifest, selects trusted
    // compiler/checker/audit roles and their exact source/dependency custody.
    for key in ["olean_step", "leanchecker_step"] {
        let name = claim[key].as_str().ok_or(Refusal::EvidenceRun)?;
        let found = steps.iter().filter(|s| s["step"] == name).collect::<Vec<_>>();
        require(
            found.len() == 1 && found[0]["exit"] == 0 && found[0]["expectation_met"] == true,
            Refusal::EvidenceRun,
        )?;
    }
    let checker_module = checker["module"].as_str().ok_or(Refusal::EvidenceRun)?;
    for role in [checker_module.to_string()] {
        let found = steps
            .iter()
            .filter(|s| {
                s["step"]
                    .as_str()
                    .and_then(|s| s.split_once('-'))
                    .is_some_and(|(_, name)| name == role)
            })
            .collect::<Vec<_>>();
        require(
            found.len() == 1 && found[0]["exit"] == 0 && found[0]["expectation_met"] == true,
            Refusal::EvidenceRun,
        )?;
    }
    // Revision 1's instance run reuses the exact checker .olean already
    // kernel-checked in the registered 0081 run. Close that reuse by bytes and
    // both tools, rather than treating a missing duplicate run step as PASS.
    let qualification = &checker["qualification"];
    require(
        reg["runs"][qualification["run_sha256"].as_str().ok_or(Refusal::EvidenceRun)?].is_object()
            && run["oleans_at_end"][format!("{checker_module}.olean")] == qualification["olean_sha256"]
            && run["lean_sha256"] == qualification["lean_sha256"]
            && run["leanchecker_sha256"] == qualification["leanchecker_sha256"],
        Refusal::EvidenceRun,
    )?;
    let module = x["instance_module"]["path"]
        .as_str()
        .and_then(|s| s.strip_prefix("lean/"))
        .and_then(|s| s.strip_suffix(".lean"))
        .ok_or(Refusal::EvidenceRun)?;
    require(
        run["sources"][module]["sha256"] == digest(&e.module)
            && run["sources"][checker["module"].as_str().ok_or(Refusal::EvidenceRun)?]["sha256"] == digest(&e.checker),
        Refusal::EvidenceRun,
    )?;
    let compiled = steps
        .iter()
        .find(|s| s["step"] == claim["olean_step"])
        .ok_or(Refusal::EvidenceRun)?;
    require(
        run["oleans_at_end"][format!("{module}.olean")] == compiled["olean_sha256"]
            && compiled["olean_sha256"].is_string(),
        Refusal::EvidenceRun,
    )?;
    Ok(())
}
fn prelink(s: &Submission, f: &Funding, c: &mut Seen, trace: &mut Vec<Value>) -> Result<Checked> {
    c.checks += 1;
    // E's parser restrictions are explicit in this separate registered path.
    stage(trace, "request", original(s).map(|_| ()))?;
    let rev = stage(trace, "evidence-revision", revision(s))?;
    let (r, model) = stage(trace, "normalization/constants", normalized(s, rev))?;
    stage(trace, "canonical-source", canonical::check(s, &r, model))?;
    // Frozen request-level template exclusion: exactly normalized Empty or Inc.
    // A normalized Concat root is not excluded here, regardless of word length,
    // original grammar, model, initial value or K. This precedes domain/link.
    stage(
        trace,
        "source-route",
        require(
            !matches!(r.nodes[r.root], Node::Empty | Node::Inc(_)),
            Refusal::UnsupportedAcyclicDiagnostic,
        ),
    )?;
    stage(trace, "target-association", association::check(s, &r))?;
    stage(trace, "evidence", evidence(s, &r, model, rev))?;
    require(
        s.constructor["request"] == parse(&s.request, MAX_RECORD)?
            && s.emission["source_sha256"] == digest(s.source.as_bytes())
            && s.emission["constants_sha256"] == digest(&s.constants)
            && s.emission["request_id"] == r.id
            && s.emission["height_edges"] == r.summaries[r.root].h.to_string()
            && s.emission["fuel"] == (r.summaries[r.root].h + 1).to_string(),
        Refusal::InputIdentity,
    )?;
    require(
        !s.case.rows.is_empty() && s.case.rows.len() <= 128 && s.case.rows.len() == f.each.len(),
        Refusal::InputIdentity,
    )?;
    let invocations = stage(
        trace,
        "invocation/domain",
        (s.case
            .rows
            .iter()
            .map(|row| {
                association::InvocationContext::new(s, &r, row.invocation.as_bytes())
                    .map_err(|_| Refusal::UnsupportedDomain.into())
            })
            .collect::<Result<Vec<_>>>())
        .and_then(|contexts| {
            if matches!(model, Model::Lower | Model::Upper) {
                let (lo, hi) = r.summaries[r.root].extrema.unwrap_or((0, 0));
                for ctx in &contexts {
                    require(
                        L <= ctx.initial_x as i128 + lo.min(0) && ctx.initial_x as i128 + hi.max(0) <= U,
                        Refusal::UnsupportedDomain,
                    )?;
                }
            }
            Ok(contexts)
        }),
    )?;
    let quote = stage(trace, "source-account", runtime::quote(s, &r))?;
    require(
        quote.paths <= 16_384 && quote.steps <= 65_536 && f.link >= quote.steps,
        Refusal::LinkFunding,
    )?;
    Ok(Checked {
        request: r,
        model,
        invocations,
        quote,
        source_id: digest(s.source.as_bytes()),
    })
}

mod registration;
