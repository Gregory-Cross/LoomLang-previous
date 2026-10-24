//! Additive R5 identity controls; no frozen protocol records are changed.
use super::*;

pub(super) fn linked(base: &Submission, admitted: &Checked, seen: &mut Seen) -> Result<crate::lir::module::LirModule> {
    // Must precede even the shared receiver's link counter/effect.
    require(
        admitted.source_id == digest(base.source.as_bytes()),
        Refusal::TargetAssociation,
    )?;
    super::linked(base, admitted, seen)
}

pub(super) fn identities(cap: &Capture, inputs: &Inputs) {
    let rows = cap.table("EXPECTED_BASELINES.jsonl");
    let mut row = rows
        .into_iter()
        .find(|r| r["expected_rule"] == "EXECUTE_EXACT")
        .unwrap();
    row["_invocation"] = json!(String::from_utf8(canonical(&row["invocation"])).unwrap());
    let base = base_submission(inputs, row["base_case"].as_str().unwrap());
    let submission = row_submission(&base, &row);
    let mut seen = Seen::default();
    let mut trace = Vec::new();
    let mut admitted = prelink(&submission, &Funding::ample(1), &mut seen, &mut trace).unwrap();
    assert_eq!(admitted.invocations.len(), 1);
    let original = admitted.source_id.clone();
    let unchanged_invocation = admitted.invocations[0].invocation_id.clone();
    let raw_hash = digest(submission.case.rows[0].invocation.as_bytes());
    assert_eq!(raw_hash, unchanged_invocation);
    admitted.source_id.push('0');
    let mut links = Seen::default();
    let error = linked(&base, &admitted, &mut links).err().unwrap();
    assert_eq!(error.downcast_ref::<Refusal>(), Some(&Refusal::TargetAssociation));
    assert_eq!(links.links, 0);
    admitted.source_id = original;
    let context = &mut admitted.invocations[0];
    context.validate(&admitted.source_id, &admitted.request).unwrap();
    let x = context.initial_x;
    context.initial_x = if x == i64::MAX { x - 1 } else { x + 1 };
    let error = context.validate(&admitted.source_id, &admitted.request).unwrap_err();
    assert_eq!(error.downcast_ref::<Refusal>(), Some(&Refusal::TargetAssociation));
    assert_eq!(context.invocation_id, unchanged_invocation);
    context.initial_x = x;
    let k = context.original_k;
    context.original_k = if k == 0 { 1 } else { k - 1 };
    assert!(context.original_k >= 0 && context.original_k <= admitted.request.summaries[admitted.request.root].n);
    let error = context.validate(&admitted.source_id, &admitted.request).unwrap_err();
    assert_eq!(error.downcast_ref::<Refusal>(), Some(&Refusal::TargetAssociation));
    assert_eq!(context.invocation_id, unchanged_invocation);
    context.original_k = k;
    context.validate(&admitted.source_id, &admitted.request).unwrap();
    assert_eq!(digest(submission.case.rows[0].invocation.as_bytes()), raw_hash);
    std::fs::write(
        cap.output.join("R5_IDENTITY_CONTROLS.json"),
        serde_json::to_vec_pretty(&json!({"claim":"SOURCE author mutation controls when executed",
            "status":"PASS","field_only_mutations":["Checked.source_id","InvocationContext.initial_x","InvocationContext.original_k"],
            "unchanged_invocation_sha256":raw_hash,"refusal":"TargetAssociation","mutation_link_calls":links.links,
            "admission_counters":counts(&seen),"admission_trace":trace,"restored_context_validate":"PASS"})).unwrap(),
    ).unwrap();
}
