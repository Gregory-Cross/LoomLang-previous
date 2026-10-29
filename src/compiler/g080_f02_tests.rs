//! SOURCE fixture: G080-F02, fn{main,{},42}, through the real materializer.

use super::*;
use crate::compiler::callable_materialization::CallableMaterialization;
use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
use std::path::Path;

fn session(limit: usize, explicit: bool) -> EffectAuditPreparationSession {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/compiler/g080_f02_tests/constant.loom");
    let mono = crate::compiler::linker::Linker::new()
        .link_unclassified(path.to_str().unwrap())
        .unwrap();
    let erased = EvidenceErasedMonoCatProgram::validate(mono).unwrap();
    let typed = crate::compiler::semantic_signature::derive(erased).unwrap();
    let materialized = CallableMaterialization::run(typed).unwrap();
    let mut session = EffectAuditPreparationSession::begin(
        materialized,
        EffectAuditPreparationBudgets {
            max_aggregate_canonical_bytes: limit,
            ..EffectAuditPreparationBudgets::default()
        },
    )
    .unwrap();
    assert!(session.sealed.is_none());
    assert!(session.staged_records.is_empty());
    if explicit {
        let (local, canonical) = session
            .source
            .callable_topology()
            .canonical_protocol_identities()
            .next()
            .map(|(local, canonical)| (local, canonical.clone()))
            .expect("the real constant function has a protocol");
        session
            .bounds_builder()
            .insert_declared_contract(
                local,
                &canonical,
                &OperationalSummary::total_and_observation_free(),
            )
            .unwrap();
        assert_eq!(session.staged_records.len(), 1);
    }
    session
}

fn snapshot(explicit: bool) -> SealedTopologyBoundOperationalContracts {
    let mut session = session(4 << 20, explicit);
    session.seal_bounds().unwrap().clone()
}

fn observe(case: &str, snapshot: &SealedTopologyBoundOperationalContracts) {
    println!(
        "I46|{case}|bytes={}|records={}|finalization_count={}|fingerprint={:?}",
        snapshot.canonical_bytes.len(),
        snapshot.records.len(),
        snapshot.finalization_count,
        snapshot.fingerprint,
    );
    if let Some(directory) = std::env::var_os("LOOM_I46_EVIDENCE_DIR") {
        let directory = Path::new(&directory);
        std::fs::create_dir_all(directory).unwrap();
        std::fs::write(
            directory.join(format!("{case}.bin")),
            &snapshot.canonical_bytes,
        )
        .unwrap();
    }
}

fn assert_seal_refused(session: &mut EffectAuditPreparationSession, limit: usize, case: &str) {
    let result = session.seal_bounds().map(|snapshot| {
        observe(case, snapshot);
        snapshot.canonical_bytes.len()
    });
    println!("I46|{case}|limit={limit}|result={result:?}");
    assert_eq!(
        result,
        Err(EffectPreparationError::AggregateCanonicalBudgetExceeded { limit })
    );
    assert!(
        session.sealed.is_none(),
        "a refusal must publish no snapshot"
    );
    assert!(session.failed_explicit_attempts.is_empty());
    let local = session
        .source
        .callable_topology()
        .canonical_protocol_identities()
        .next()
        .unwrap()
        .0;
    assert_eq!(
        session.lookup_bound_authority(local),
        Err(EffectPreparationError::SnapshotNotSealed)
    );
}

#[test]
fn i46_empty_cap_zero_refuses_without_snapshot() {
    let mut session = session(0, false);
    assert_seal_refused(&mut session, 0, "empty-cap-zero");
}

#[test]
fn i46_empty_exact_limit_keeps_snapshot_bytes() {
    let baseline = snapshot(false);
    let size = baseline.canonical_bytes.len();
    assert!(size >= 136);
    let mut session = session(size, false);
    let exact = session.seal_bounds().unwrap();
    assert_eq!(exact.canonical_bytes, baseline.canonical_bytes);
    assert_eq!(exact.fingerprint, baseline.fingerprint);
    assert_eq!(exact.finalization_count, 1);
    assert!(exact.records.is_empty());
    observe("empty-exact", exact);
}

#[test]
fn i46_empty_one_byte_below_refuses_without_snapshot() {
    let size = snapshot(false).canonical_bytes.len();
    let mut session = session(size - 1, false);
    assert_seal_refused(&mut session, size - 1, "empty-one-below");
}

#[test]
fn i46_default_four_mib_keeps_snapshot_and_lookup() {
    assert_eq!(
        EffectAuditPreparationBudgets::default().max_aggregate_canonical_bytes,
        4 << 20
    );
    let mut session = session(4 << 20, false);
    let actual = session.seal_bounds().unwrap();
    assert_eq!(actual.finalization_count, 1);
    assert!(actual.canonical_bytes.len() < 4 << 20);
    assert!(actual.records.is_empty());
    observe("empty-default", actual);
    let local = session
        .source
        .callable_topology()
        .canonical_protocol_identities()
        .next()
        .unwrap()
        .0;
    assert!(matches!(
        session.lookup_bound_authority(local),
        Ok(ResolvedOpenProtocolAuthority::MaximalUnknown { .. })
    ));
    assert_eq!(
        session.seal_bounds().unwrap_err(),
        EffectPreparationError::SessionAlreadySealed
    );
}

#[test]
fn i46_nonempty_exact_and_one_below_keep_existing_boundary() {
    let baseline = snapshot(true);
    let size = baseline.canonical_bytes.len();
    let mut exact = session(size, true);
    let actual = exact.seal_bounds().unwrap();
    assert_eq!(actual.canonical_bytes, baseline.canonical_bytes);
    assert_eq!(actual.finalization_count, 1);
    assert_eq!(actual.records.len(), 1);
    observe("nonempty-exact", actual);
    let mut below = session(size - 1, true);
    assert_seal_refused(&mut below, size - 1, "nonempty-one-below");
    assert_eq!(below.staged_records.len(), 1);
}

#[test]
fn i46_nonempty_insert_zero_cap_keeps_first_refusal() {
    let mut session = session(0, false);
    let (local, canonical) = session
        .source
        .callable_topology()
        .canonical_protocol_identities()
        .next()
        .map(|(local, canonical)| (local, canonical.clone()))
        .unwrap();
    assert_eq!(
        session.bounds_builder().insert_declared_contract(
            local,
            &canonical,
            &OperationalSummary::total_and_observation_free(),
        ),
        Err(EffectPreparationError::AggregateCanonicalBudgetExceeded { limit: 0 })
    );
    assert!(session.staged_records.is_empty());
    assert_eq!(
        session.seal_bounds().unwrap_err(),
        EffectPreparationError::RejectedExplicitInsertion(local.index() as u32)
    );
    assert!(session.sealed.is_none());
    println!("I46|nonempty-insert-zero|aggregate-insert-refusal|rejected-insertion-before-encode");
}

#[test]
fn i46_empty_import_zero_cap_refuses_without_publication() {
    let imported = snapshot(false);
    let session = session(0, false);
    let result = session.validate_imported_snapshot(&imported);
    println!("I46|empty-import-zero|result={result:?}");
    assert_eq!(
        result,
        Err(EffectPreparationError::AggregateCanonicalBudgetExceeded { limit: 0 })
    );
    assert!(session.sealed.is_none());
    assert_eq!(imported.finalization_count, 1);
}

#[test]
fn i46_empty_import_exact_limit_keeps_bytes() {
    let imported = snapshot(false);
    let session = session(imported.canonical_bytes.len(), false);
    session.validate_imported_snapshot(&imported).unwrap();
    assert!(session.sealed.is_none());
    observe("empty-import-exact", &imported);
}

#[test]
fn i46_empty_import_one_byte_below_refuses() {
    let imported = snapshot(false);
    let limit = imported.canonical_bytes.len() - 1;
    let session = session(limit, false);
    let result = session.validate_imported_snapshot(&imported);
    println!("I46|empty-import-one-below|limit={limit}|result={result:?}");
    assert_eq!(
        result,
        Err(EffectPreparationError::AggregateCanonicalBudgetExceeded { limit })
    );
    assert!(session.sealed.is_none());
}

#[test]
fn i46_import_byte_budget_keeps_refusal_precedence() {
    let imported = snapshot(false);
    let mut session = session(0, false);
    session.budgets.max_imported_bytes = 0;
    assert_eq!(
        session.validate_imported_snapshot(&imported),
        Err(EffectPreparationError::ImportedByteBudgetExceeded { limit: 0 })
    );
    assert!(session.sealed.is_none());
    println!("I46|import-budget-first|ImportedByteBudgetExceeded-limit-0");
}
