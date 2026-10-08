use super::*;
use crate::compiler::effect_preparation::{
    EffectAuditPreparationBudgets, EffectAuditPreparationSession,
};
use crate::compiler::effect_resolution::recursive_tests;
use crate::pcg::primitive::PrimitiveId;

fn ea3e_identity() -> Ea3eReadyOperationalProgram {
    super::super::super::super::resolve_ea3e(super::super::super::super::tests::identity_ready())
        .unwrap()
}

fn ea3e_open(explicit: bool) -> Ea3eReadyOperationalProgram {
    super::super::super::super::resolve_ea3e(super::super::super::super::tests::open_ready(
        explicit,
    ))
    .unwrap()
}

fn ea3e_known() -> Ea3eReadyOperationalProgram {
    super::super::super::super::resolve_ea3e(super::super::super::super::tests::known_ready())
        .unwrap()
}

fn ea3e_complete() -> Ea3eReadyOperationalProgram {
    super::super::super::super::resolve_ea3e(super::super::super::super::tests::complete_ready(
        None,
    ))
    .unwrap()
}

fn resolve_source(
    source: crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
) -> Ea3eReadyOperationalProgram {
    let outcome =
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
            .unwrap()
            .resolve()
            .unwrap();
    super::super::super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome).unwrap(),
    )
    .unwrap()
}

fn ea3e_control(primitive: PrimitiveId) -> Ea3eReadyOperationalProgram {
    resolve_source(recursive_tests::materialized_ea3d_traversal_program(
        primitive,
    ))
}

fn ea3e_iterate(shared: bool) -> Ea3eReadyOperationalProgram {
    resolve_source(recursive_tests::materialized_ea3d_iterate_program(shared))
}

fn ea3e_maximal_unknown() -> Ea3eReadyOperationalProgram {
    let (source, _) = recursive_tests::materialized_ea3d_open_invocation_program();
    resolve_source(source)
}

fn ea3e_unused() -> Ea3eReadyOperationalProgram {
    let source = recursive_tests::materialized_ea3d_identity_program();
    let entry = source.module().entry_point.unwrap();
    let protocol = source.module().callable_signatures.by_definition[entry].unwrap();
    let canonical = source
        .callable_topology()
        .canonical_protocol_identity(protocol)
        .unwrap()
        .clone();
    let mut preparation =
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
            .unwrap();
    preparation
        .bounds_builder()
        .insert_declared_contract(
            protocol,
            &canonical,
            &OperationalSummary::total_and_observation_free(),
        )
        .unwrap();
    super::super::super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(preparation.resolve().unwrap())
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn ea4_c_001_no_claim_program_publishes_effect_audited() {
    let audited = EffectAuditFinalization::run(ea3e_identity()).unwrap();
    assert!(!audited.program_identity_bytes().is_empty());
    assert!(!audited.evidence_manifest_bytes().is_empty());
    assert_eq!(audited.final_record_count(), 0);
    assert_eq!(audited.completed_component_count(), 1);
    assert_eq!(audited.definition_binding_count(), 1);
    assert!(audited.aggregate_work() > 0);
}

#[test]
fn ea4_c_002_maximal_unknown_without_explicit_claim_publishes() {
    let audited = EffectAuditFinalization::run(ea3e_maximal_unknown()).unwrap();
    assert_eq!(audited.final_record_count(), 0);
    assert!(audited.readiness_counts().iter().any(|count| *count > 0));
}

#[test]
fn ea4_c_003_unused_declaration_is_retained_without_becoming_evidence() {
    let audited = EffectAuditFinalization::run(ea3e_unused()).unwrap();
    assert_eq!(audited.final_record_count(), 0);
    assert!(!audited.evidence_manifest_bytes().is_empty());
}

#[test]
fn ea4_c_004_control_and_iteration_programs_publish() {
    for ready in [
        ea3e_control(PrimitiveId::OptionMap),
        ea3e_control(PrimitiveId::VectorMap),
        ea3e_iterate(false),
        ea3e_iterate(true),
    ] {
        let audited = EffectAuditFinalization::run(ready).unwrap();
        assert!(!audited.program_identity_bytes().is_empty());
    }
}

#[test]
fn ea4_c_005_declared_known_contract_fails_closed() {
    assert_eq!(
        EffectAuditFinalization::run(ea3e_known()).unwrap_err(),
        EffectAuditFinalizationError::UnsupportedInEa4V1(
            EffectAuditUnsupportedOrigin::DeclaredProtocolContract,
        )
    );
}

#[test]
fn ea4_c_006_declared_complete_contract_fails_closed() {
    assert_eq!(
        EffectAuditFinalization::run(ea3e_complete()).unwrap_err(),
        EffectAuditFinalizationError::UnsupportedInEa4V1(
            EffectAuditUnsupportedOrigin::DeclaredProtocolContract,
        )
    );
}

#[test]
fn ea4_c_007_open_explicit_protocol_has_no_admission_bypass() {
    assert_eq!(
        EffectAuditFinalization::run(ea3e_open(true)).unwrap_err(),
        EffectAuditFinalizationError::UnsupportedOpenProtocolAdmission,
    );
}

#[test]
fn ea4_c_008_program_and_manifest_identity_are_deterministic() {
    let left = EffectAuditFinalization::run(ea3e_identity()).unwrap();
    let right = EffectAuditFinalization::run(ea3e_identity()).unwrap();
    assert_eq!(
        left.program_identity_bytes(),
        right.program_identity_bytes()
    );
    assert_eq!(
        left.evidence_manifest_bytes(),
        right.evidence_manifest_bytes()
    );
    assert_eq!(left.readiness_counts(), right.readiness_counts());
}

#[test]
fn ea4_c_009_definition_bindings_use_canonical_definition_order() {
    let audited = EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
    assert!(audited
        .definition_bindings
        .records
        .windows(2)
        .all(|pair| pair[0].definition.canonical_bytes()
            < pair[1].definition.canonical_bytes()));
}

#[test]
fn ea4_c_010_final_record_kinds_are_domain_separated() {
    let mut encodings = Vec::new();
    for kind in [
        FinalRecordKind::CompleteMatch,
        FinalRecordKind::CandidateConformance,
        FinalRecordKind::OpenProtocolAdmission,
        FinalRecordKind::InapplicableUse,
    ] {
        encodings.push(
            construct_final_record(kind, b"use", b"declaration", None, b"proof")
                .unwrap()
                .canonical_bytes,
        );
    }
    encodings.sort();
    encodings.dedup();
    assert_eq!(encodings.len(), 4);
}

#[test]
fn ea4_c_011_exact_and_one_below_nonzero_resource_budgets() {
    let baseline = EffectAuditFinalization::run(ea3e_identity()).unwrap();
    for resource in EffectAuditFinalizationResource::ALL {
        let used = baseline
            .resource_usage
            .values
            .get(&resource)
            .copied()
            .unwrap_or(0);
        if used == 0 {
            continue;
        }
        run_internal(
            ea3e_identity(),
            EffectAuditFinalizationBudgets::default().with_limit(resource, used),
            None,
        )
        .unwrap();
        assert!(matches!(
            run_internal(
                ea3e_identity(),
                EffectAuditFinalizationBudgets::default().with_limit(resource, used - 1),
                None,
            ),
            Err(EffectAuditFinalizationError::BudgetExceeded {
                resource: failed,
                ..
            }) if failed == resource
        ));
    }
}

#[test]
fn ea4_c_012_reachable_failure_stages_fail_closed() {
    for stage in [
        EffectAuditFinalizationStage::Ea4aValidation,
        EffectAuditFinalizationStage::Ea4bValidation,
        EffectAuditFinalizationStage::StructuralCompletionGate,
        EffectAuditFinalizationStage::EvidenceManifestConstruction,
        EffectAuditFinalizationStage::DefinitionBindingConstruction,
        EffectAuditFinalizationStage::ProgramIdentityConstruction,
        EffectAuditFinalizationStage::IndependentReconstruction,
        EffectAuditFinalizationStage::ReadinessReconstruction,
        EffectAuditFinalizationStage::EffectAuditedAssembly,
        EffectAuditFinalizationStage::FinalPublication,
    ] {
        assert_eq!(
            run_internal(
                ea3e_identity(),
                EffectAuditFinalizationBudgets::default(),
                Some(stage),
            )
            .unwrap_err(),
            EffectAuditFinalizationError::InjectedFailure(stage)
        );
    }
}

#[test]
fn ea4_c_013_independent_reconstruction_matches_staged_core() {
    let completed = prepare_ea4b(
        prepare_ea4a(ea3e_identity(), Ea4aBudgets::default(), None).unwrap(),
        Ea4bBudgets::default(),
        None,
    )
    .unwrap();
    let left = derive_final_core(
        &completed,
        &mut EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default()),
        None,
    )
    .unwrap();
    let right = derive_final_core(
        &completed,
        &mut EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default()),
        None,
    )
    .unwrap();
    ensure_final_digest_bytes_agree(&left, &right).unwrap();
    assert_eq!(left, right);
}

#[test]
fn ea4_c_014_large_late_failure_unwinds_on_bounded_stack() {
    let handle = std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            for _ in 0..16 {
                assert_eq!(
                    run_internal(
                        ea3e_control(PrimitiveId::VectorMap),
                        EffectAuditFinalizationBudgets::default(),
                        Some(EffectAuditFinalizationStage::EffectAuditedAssembly),
                    )
                    .unwrap_err(),
                    EffectAuditFinalizationError::InjectedFailure(
                        EffectAuditFinalizationStage::EffectAuditedAssembly,
                    )
                );
            }
        })
        .unwrap();
    handle.join().unwrap();
}

#[test]
fn ea4_c_015_identity_source_excludes_target_backend_and_local_ids() {
    let source = include_str!("../publication.rs");
    for forbidden in [
        "SelectedTarget",
        "target_fingerprint",
        "BackendLegal",
        "LirModule",
        "Cranelift",
        "BlockId",
        "ValueId",
        "InstructionId",
    ] {
        assert!(
            !source.contains(forbidden),
            "forbidden identity input {forbidden}"
        );
    }
}

#[test]
fn ea4_c_016_published_type_has_no_proof_minting_escape_hatches() {
    let source = include_str!("../publication.rs");
    for forbidden in [
        "impl Clone for EffectAuditedMonoCatProgram",
        "impl Default for EffectAuditedMonoCatProgram",
        "fn from_parts(",
        "fn into_parts(",
        "fn module_mut(",
        "fn open_for_optimization(",
        "Serialize for EffectAuditedMonoCatProgram",
    ] {
        assert!(!source.contains(forbidden), "authority leak {forbidden}");
    }
}

#[test]
fn ea4_c_017_stage_local_work_cannot_exceed_the_whole_ea4_ceiling_in_sum() {
    use crate::compiler::effect_resolution::finalization_rules::{Ea4aBudgets, Ea4aResource};

    let a_limit = Ea4aBudgets::default().limit(Ea4aResource::AggregateWork);
    let b_limit =
        super::super::Ea4bBudgets::default().limit(super::super::Ea4bResource::AggregateWork);
    let c_limit = EffectAuditFinalizationBudgets::default()
        .limit(EffectAuditFinalizationResource::AggregateWork);
    let a = a_limit - 1;
    let b = b_limit - 1;
    let c = WHOLE_EA4_AGGREGATE_LIMIT - a - b + 1;
    assert!(a < a_limit);
    assert!(b < b_limit);
    assert!(c < c_limit);
    assert_eq!(
        reconstruct_ea4_total_usage_from_stage_work(a, b, c, WHOLE_EA4_AGGREGATE_LIMIT,),
        Err(EffectAuditFinalizationError::BudgetExceeded {
            resource: EffectAuditFinalizationResource::WholeEa4AggregateWork,
            budget: WHOLE_EA4_AGGREGATE_LIMIT,
            attempted: WHOLE_EA4_AGGREGATE_LIMIT + 1,
        })
    );
}

#[test]
fn ea4_c_018_whole_ea4_exact_limit_succeeds_and_one_below_fails() {
    let a = 1;
    let b = 2;
    let c = WHOLE_EA4_AGGREGATE_LIMIT - a - b;
    let exact =
        reconstruct_ea4_total_usage_from_stage_work(a, b, c, WHOLE_EA4_AGGREGATE_LIMIT).unwrap();
    assert_eq!(exact.total_ea4_work, WHOLE_EA4_AGGREGATE_LIMIT);
    assert_eq!(
        reconstruct_ea4_total_usage_from_stage_work(a, b, c, WHOLE_EA4_AGGREGATE_LIMIT - 1,),
        Err(EffectAuditFinalizationError::BudgetExceeded {
            resource: EffectAuditFinalizationResource::WholeEa4AggregateWork,
            budget: WHOLE_EA4_AGGREGATE_LIMIT - 1,
            attempted: WHOLE_EA4_AGGREGATE_LIMIT,
        })
    );
}

#[test]
fn ea4_c_019_whole_ea4_checked_add_overflow_is_structured() {
    assert_eq!(
        reconstruct_ea4_total_usage_from_stage_work(1, usize::MAX, 1, usize::MAX),
        Err(EffectAuditFinalizationError::BudgetArithmeticOverflow(
            EffectAuditFinalizationResource::WholeEa4AggregateWork,
        ))
    );
    assert_eq!(
        reconstruct_ea4_total_usage_from_stage_work(usize::MAX, 1, 0, usize::MAX),
        Err(EffectAuditFinalizationError::BudgetArithmeticOverflow(
            EffectAuditFinalizationResource::WholeEa4AggregateWork,
        ))
    );
}

#[test]
fn ea4_c_020_stage_and_whole_usage_tampering_is_rejected() {
    for tamper in 0..7 {
        let mut audited = EffectAuditFinalization::run(ea3e_identity()).unwrap();
        match tamper {
            0 => {
                let value = audited.completed.ea4a.usage.values[&Ea4aResource::AggregateWork];
                audited
                    .completed
                    .ea4a
                    .usage
                    .values
                    .insert(Ea4aResource::AggregateWork, value + 1);
            }
            1 => {
                let value = audited.completed.usage.values[&Ea4bResource::AggregateWork];
                audited
                    .completed
                    .usage
                    .values
                    .insert(Ea4bResource::AggregateWork, value + 1);
            }
            2 => {
                let value =
                    audited.resource_usage.values[&EffectAuditFinalizationResource::AggregateWork];
                audited
                    .resource_usage
                    .values
                    .insert(EffectAuditFinalizationResource::AggregateWork, value + 1);
            }
            3 => audited.readiness.work_usage.ea4a_stage_work += 1,
            4 => audited.readiness.work_usage.ea4b_stage_work += 1,
            5 => audited.readiness.work_usage.ea4c_stage_work += 1,
            6 => {
                audited.readiness.work_usage.total_ea4_work += 1;
                audited.resource_usage.values.insert(
                    EffectAuditFinalizationResource::WholeEa4AggregateWork,
                    audited.readiness.work_usage.total_ea4_work,
                );
            }
            _ => unreachable!(),
        }
        assert!(validate_published(&audited).is_err(), "tamper {tamper}");
    }
}

#[test]
fn ea4_c_021_late_whole_budget_failure_is_stack_safe_and_atomic() {
    let baseline = EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
    let required = baseline.readiness.work_usage.total_ea4_work;
    drop(baseline);
    let handle = std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(move || {
            for _ in 0..8 {
                assert!(matches!(
                    run_internal(
                        ea3e_control(PrimitiveId::VectorMap),
                        EffectAuditFinalizationBudgets::default().with_limit(
                            EffectAuditFinalizationResource::WholeEa4AggregateWork,
                            required - 1,
                        ),
                        None,
                    ),
                    Err(EffectAuditFinalizationError::BudgetExceeded {
                        resource: EffectAuditFinalizationResource::WholeEa4AggregateWork,
                        budget,
                        attempted,
                    }) if budget == required - 1 && attempted == required
                ));
            }
        })
        .unwrap();
    handle.join().unwrap();
}

fn program_component_inventory(identity: &EffectAuditedProgramIdentity) -> Vec<Box<[u8]>> {
    fn take_u64(bytes: &[u8], cursor: &mut usize) -> u64 {
        let end = *cursor + 8;
        let value = u64::from_le_bytes(bytes[*cursor..end].try_into().unwrap());
        *cursor = end;
        value
    }

    fn take_bytes(bytes: &[u8], cursor: &mut usize) -> Box<[u8]> {
        let len = usize::try_from(take_u64(bytes, cursor)).unwrap();
        let end = *cursor + len;
        let value = bytes[*cursor..end].to_vec().into_boxed_slice();
        *cursor = end;
        value
    }

    let bytes = &identity.canonical_bytes;
    let mut cursor = 0;
    assert_eq!(&*take_bytes(bytes, &mut cursor), PROGRAM_IDENTITY_DOMAIN);
    cursor += 2;
    let _source = take_bytes(bytes, &mut cursor);
    let _profile = take_bytes(bytes, &mut cursor);
    let _schema = take_bytes(bytes, &mut cursor);
    let count = usize::try_from(take_u64(bytes, &mut cursor)).unwrap();
    (0..count).map(|_| take_bytes(bytes, &mut cursor)).collect()
}

#[test]
fn ea4_c_022_program_identity_binds_every_component_exactly_once() {
    let audited = EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
    let encoded = program_component_inventory(&audited.program_identity);
    let expected = canonical_component_inventory(&audited.completed).unwrap();
    assert_eq!(encoded, expected);
    assert_eq!(
        encoded
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        audited.completed.components.records.len(),
    );
}

#[test]
fn ea4_c_023_component_table_order_cannot_change_program_identity() {
    let mut audited = EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
    let expected = audited.program_identity.canonical_bytes.clone();
    audited.completed.components.records.reverse();
    let reordered = construct_program_identity(
        &audited.completed,
        &audited.definition_bindings,
        &audited.evidence_manifest,
        &mut EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default()),
    )
    .unwrap();
    assert_eq!(reordered.canonical_bytes, expected);
}

#[test]
fn ea4_c_024_wrong_component_inventory_cannot_reproduce_program_identity() {
    for extra in [false, true] {
        let mut audited =
            EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
        let mut inventory = canonical_component_inventory(&audited.completed).unwrap();
        if extra {
            let mut foreign = inventory.last().unwrap().to_vec();
            foreign.push(0xff);
            inventory.push(foreign.into_boxed_slice());
        } else {
            inventory.pop();
        }
        let wrong = construct_program_identity_from_inventory(
            &audited.completed,
            &inventory,
            &audited.definition_bindings,
            &audited.evidence_manifest,
            &mut EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default()),
        )
        .unwrap();
        assert_ne!(
            wrong.canonical_bytes,
            audited.program_identity.canonical_bytes
        );
        audited.program_identity = wrong;
        assert!(validate_published(&audited).is_err());
    }
}

#[test]
fn ea4_c_025_duplicate_component_inventory_is_rejected() {
    let audited = EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
    let mut inventory = canonical_component_inventory(&audited.completed).unwrap();
    inventory.push(inventory[0].clone());
    assert_eq!(
        construct_program_identity_from_inventory(
            &audited.completed,
            &inventory,
            &audited.definition_bindings,
            &audited.evidence_manifest,
            &mut EffectAuditFinalizationMeter::new(EffectAuditFinalizationBudgets::default()),
        ),
        Err(EffectAuditFinalizationError::ProgramIdentityMismatch)
    );
}

#[test]
fn ea4_c_026_same_component_fingerprint_with_different_bytes_fails_closed() {
    let mut audited = EffectAuditFinalization::run(ea3e_control(PrimitiveId::VectorMap)).unwrap();
    let original_fingerprint = audited.completed.components.records[0].identity.fingerprint;
    audited.completed.components.records[0]
        .identity
        .canonical_bytes[0] ^= 0xff;
    assert_eq!(
        audited.completed.components.records[0].identity.fingerprint,
        original_fingerprint,
    );
    assert!(validate_published(&audited).is_err());
}

// Frozen test-only reference byte grammar copied from the pre-extraction
// EA-4-C implementation. It deliberately does not call publication_rules.
fn legacy_len(out: &mut Vec<u8>, value: usize) -> Result<(), EffectAuditFinalizationError> {
    out.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| EffectAuditFinalizationError::CanonicalEncodingOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn legacy_frame(out: &mut Vec<u8>, value: &[u8]) -> Result<(), EffectAuditFinalizationError> {
    legacy_len(out, value.len())?;
    out.extend_from_slice(value);
    Ok(())
}

fn legacy_binding_bytes(
    summary: &CompletedDefinitionOperationalSummary,
) -> Result<Vec<u8>, EffectAuditFinalizationError> {
    let mut bytes = Vec::new();
    legacy_frame(&mut bytes, DEFINITION_BINDING_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    legacy_frame(&mut bytes, summary.definition.canonical_bytes())?;
    legacy_frame(&mut bytes, &summary.component.canonical_bytes)?;
    bytes.extend_from_slice(&summary.component_entry_ordinal.to_le_bytes());
    legacy_frame(
        &mut bytes,
        &summary.completed_behavior_identity.canonical_bytes,
    )?;
    Ok(bytes)
}

fn legacy_manifest_bytes(
    completed: &EffectAuditBehaviorCompletionSession,
    final_records: &EffectAuditFinalRecordTable,
) -> Result<Vec<u8>, EffectAuditFinalizationError> {
    let ea3e = &completed.ea4a.ea3e;
    let mut bytes = Vec::new();
    legacy_frame(&mut bytes, EVIDENCE_MANIFEST_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    legacy_frame(
        &mut bytes,
        ea3e.propagation
            .base
            .source_binding
            .identity
            .canonical_bytes(),
    )?;
    legacy_frame(&mut bytes, &ea3e.propagation.profile.canonical_bytes)?;
    legacy_frame(&mut bytes, &ea3e.readiness.canonical_bytes)?;
    legacy_frame(&mut bytes, &ea3e.bound_declarations.bounds_authority_bytes)?;
    legacy_frame(&mut bytes, &completed.ea4a.origin_registry.canonical_bytes)?;
    legacy_frame(&mut bytes, &completed.behavior_schema.canonical_bytes)?;

    legacy_len(
        &mut bytes,
        completed.ea4a.disposition_inventory.dispositions.len(),
    )?;
    for disposition in completed.ea4a.disposition_inventory.dispositions.iter() {
        legacy_frame(&mut bytes, &disposition.canonical_bytes)?;
    }
    legacy_len(&mut bytes, final_records.records.len())?;
    for record in final_records.records.iter() {
        legacy_frame(&mut bytes, &record.canonical_bytes)?;
    }
    legacy_len(
        &mut bytes,
        completed.ea4a.disposition_inventory.maximal_unknown.len(),
    )?;
    for record in completed.ea4a.disposition_inventory.maximal_unknown.iter() {
        legacy_frame(&mut bytes, &record.canonical_bytes)?;
    }
    legacy_len(
        &mut bytes,
        completed
            .ea4a
            .disposition_inventory
            .unused_declarations
            .len(),
    )?;
    for declaration in completed
        .ea4a
        .disposition_inventory
        .unused_declarations
        .iter()
    {
        legacy_frame(
            &mut bytes,
            &exactly_one_declaration(ea3e, *declaration)?.canonical_bytes,
        )?;
    }
    legacy_len(&mut bytes, completed.components.records.len())?;
    for component in completed.components.records.iter() {
        legacy_frame(&mut bytes, &component.identity.canonical_bytes)?;
    }
    legacy_len(&mut bytes, completed.behavior_identities.records.len())?;
    for behavior in completed.behavior_identities.records.iter() {
        legacy_frame(&mut bytes, &behavior.canonical_bytes)?;
    }
    for count in [
        ea3e.propagation.witnesses.records.len(),
        ea3e.propagation.proofs.len(),
        0usize,
        0usize,
    ] {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| EffectAuditFinalizationError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    Ok(bytes)
}

fn legacy_program_bytes(
    completed: &EffectAuditBehaviorCompletionSession,
    component_inventory: &[Box<[u8]>],
    bindings: &DefinitionBehaviorBindings,
    evidence: &EffectAuditEvidenceManifestIdentity,
) -> Result<Vec<u8>, EffectAuditFinalizationError> {
    let mut bytes = Vec::new();
    legacy_frame(&mut bytes, PROGRAM_IDENTITY_DOMAIN)?;
    bytes.extend_from_slice(&EA4C_VERSION.to_le_bytes());
    legacy_frame(
        &mut bytes,
        completed
            .ea4a
            .ea3e
            .propagation
            .base
            .source_binding
            .identity
            .canonical_bytes(),
    )?;
    legacy_frame(
        &mut bytes,
        &completed.ea4a.ea3e.propagation.profile.canonical_bytes,
    )?;
    legacy_frame(&mut bytes, &completed.behavior_schema.canonical_bytes)?;
    let mut components = component_inventory.to_vec();
    components.sort();
    if components.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(EffectAuditFinalizationError::ProgramIdentityMismatch);
    }
    legacy_len(&mut bytes, components.len())?;
    for component in components {
        legacy_frame(&mut bytes, &component)?;
    }
    legacy_len(&mut bytes, bindings.records.len())?;
    for binding in bindings.records.iter() {
        legacy_frame(&mut bytes, &binding.canonical_bytes)?;
    }
    legacy_frame(&mut bytes, &evidence.canonical_bytes)?;
    Ok(bytes)
}

fn legacy_stage_total(
    a: usize,
    b: usize,
    c: usize,
    limit: usize,
) -> Result<Ea4TotalUsage, EffectAuditFinalizationError> {
    let b_and_c =
        b.checked_add(c)
            .ok_or(EffectAuditFinalizationError::BudgetArithmeticOverflow(
                EffectAuditFinalizationResource::WholeEa4AggregateWork,
            ))?;
    let total_ea4_work =
        a.checked_add(b_and_c)
            .ok_or(EffectAuditFinalizationError::BudgetArithmeticOverflow(
                EffectAuditFinalizationResource::WholeEa4AggregateWork,
            ))?;
    if total_ea4_work > limit {
        return Err(EffectAuditFinalizationError::BudgetExceeded {
            resource: EffectAuditFinalizationResource::WholeEa4AggregateWork,
            budget: limit,
            attempted: total_ea4_work,
        });
    }
    Ok(Ea4TotalUsage {
        ea4a_stage_work: a,
        ea4b_stage_work: b,
        ea4c_stage_work: c,
        total_ea4_work,
    })
}

#[test]
fn ea4_c_027_legacy_publication_bytes_and_charges_match_shared_encoders() {
    for (shape, ready) in [
        ("empty-claim-scalar", ea3e_identity()),
        ("direct-open-observation", ea3e_maximal_unknown()),
        ("unused-declaration", ea3e_unused()),
        ("control-option-map", ea3e_control(PrimitiveId::OptionMap)),
        ("control-vector-map", ea3e_control(PrimitiveId::VectorMap)),
        ("recursive-iterate", ea3e_iterate(false)),
        ("shared-control-iterate", ea3e_iterate(true)),
    ] {
        let audited = EffectAuditFinalization::run(ready).unwrap();
        assert!(audited.final_records.records.is_empty(), "{shape}");
        for binding in audited.definition_bindings.records.iter() {
            let summary = audited
                .completed
                .definition_summaries
                .records
                .iter()
                .find(|summary| {
                    summary.definition.canonical_bytes() == binding.definition.canonical_bytes()
                })
                .unwrap();
            assert_eq!(
                binding.canonical_bytes.as_ref(),
                legacy_binding_bytes(summary).unwrap().as_slice(),
                "{shape}: binding",
            );
        }
        let manifest = legacy_manifest_bytes(&audited.completed, &audited.final_records).unwrap();
        assert_eq!(
            audited.evidence_manifest.canonical_bytes.as_ref(),
            manifest.as_slice(),
            "{shape}: manifest"
        );
        let inventory = canonical_component_inventory(&audited.completed).unwrap();
        let program = legacy_program_bytes(
            &audited.completed,
            &inventory,
            &audited.definition_bindings,
            &audited.evidence_manifest,
        )
        .unwrap();
        assert_eq!(
            audited.program_identity.canonical_bytes.as_ref(),
            program.as_slice(),
            "{shape}: program"
        );
        let usage = &audited.resource_usage.values;
        assert_eq!(
            usage
                .get(&EffectAuditFinalizationResource::EvidenceManifestCanonicalBytes)
                .copied(),
            Some(manifest.len()),
            "{shape}: manifest charge",
        );
        assert_eq!(
            usage
                .get(&EffectAuditFinalizationResource::ProgramIdentityCanonicalBytes)
                .copied(),
            Some(program.len()),
            "{shape}: program charge",
        );
        assert_eq!(
            usage
                .get(&EffectAuditFinalizationResource::DefinitionBehaviorBindings)
                .copied(),
            Some(audited.definition_bindings.records.len()),
            "{shape}: binding charge",
        );
        let a = audited
            .completed
            .ea4a
            .usage
            .values
            .get(&Ea4aResource::AggregateWork)
            .copied()
            .unwrap_or(0);
        let b = audited
            .completed
            .usage
            .values
            .get(&Ea4bResource::AggregateWork)
            .copied()
            .unwrap_or(0);
        let c = usage
            .get(&EffectAuditFinalizationResource::AggregateWork)
            .copied()
            .unwrap_or(0);
        let total = legacy_stage_total(a, b, c, WHOLE_EA4_AGGREGATE_LIMIT).unwrap();
        assert_eq!(
            audited.readiness.work_usage, total,
            "{shape}: readiness work"
        );
        assert_eq!(
            usage
                .get(&EffectAuditFinalizationResource::WholeEa4AggregateWork)
                .copied(),
            Some(total.total_ea4_work),
            "{shape}: whole work charge",
        );
    }
}

#[test]
fn ea4_c_028_legacy_whole_total_errors_match_shared_helper() {
    for (a, b, c, limit) in [
        (1usize, 2usize, 3usize, 6usize),
        (1, 2, 3, 5),
        (usize::MAX, 1, 0, usize::MAX),
        (1, usize::MAX, 1, usize::MAX),
    ] {
        assert_eq!(
            reconstruct_ea4_total_usage_from_stage_work(a, b, c, limit),
            legacy_stage_total(a, b, c, limit),
        );
    }
}

#[test]
fn g2_side_b_ea4b_refusal_keeps_its_native_owner_and_resource() {
    let mapped = map_b_error(Ea4bError::BudgetExceeded {
        resource: Ea4bResource::ReconstructionWork,
        budget: 8_388_608,
        attempted: 11_587_786,
    });
    assert_eq!(
        mapped,
        EffectAuditFinalizationError::Ea4bBudgetExceeded {
            resource: Ea4bResource::ReconstructionWork,
            budget: 8_388_608,
            attempted: 11_587_786,
        }
    );
    assert_eq!(
        mapped.to_string(),
        "EA-4-B ReconstructionWork exceeded budget 8388608 at charge 11587786"
    );
    for resource in Ea4bResource::ALL {
        assert_eq!(
            map_b_error(Ea4bError::BudgetExceeded {
                resource,
                budget: 1,
                attempted: 2,
            }),
            EffectAuditFinalizationError::Ea4bBudgetExceeded {
                resource,
                budget: 1,
                attempted: 2,
            }
        );
        assert_eq!(
            map_b_error(Ea4bError::BudgetArithmeticOverflow(resource)),
            EffectAuditFinalizationError::Ea4bBudgetArithmeticOverflow(resource)
        );
    }
    assert_eq!(
        map_b_error(Ea4bError::CanonicalDigestCollision),
        EffectAuditFinalizationError::CanonicalDigestCollision("ea4-b")
    );
    assert_eq!(
        map_b_error(Ea4bError::CanonicalEncodingOverflow),
        EffectAuditFinalizationError::CanonicalEncodingOverflow
    );
}

fn g2_fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn g2_frame_all<'a>(records: impl Iterator<Item = &'a [u8]>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for record in records {
        bytes.extend_from_slice(&(record.len() as u64).to_le_bytes());
        bytes.extend_from_slice(record);
    }
    bytes
}

/// Non-overlapping occurrences of `needle` in `haystack`.
fn g2_occurrences(haystack: &[u8], needle: &[u8]) -> usize {
    if needle.is_empty() {
        return 0;
    }
    let (mut count, mut index) = (0, 0);
    while index + needle.len() <= haystack.len() {
        if &haystack[index..index + needle.len()] == needle {
            count += 1;
            index += needle.len();
        } else {
            index += 1;
        }
    }
    count
}

/// G2 byte-identity gate, corpus half (cards claude-c/0015 and 0016). The
/// writer runs it once before and once after the shared-binding change, each
/// time into a fresh empty `LOOM_G2_CORPUS_OUT`. Every printed `G2_CORPUS` line
/// and every written file must be identical between the two runs.
///
/// Expected outcomes are bound from the owning EA-4-C tests: identity,
/// maximal-unknown, unused and the four control programs publish
/// (ea4_c_001..004); known, complete and open-explicit refuse (ea4_c_005..007);
/// open-implicit is classified, not required. A positive population is
/// enforced: every expected publication must be non-empty, and use identities
/// and the maximal-unknown manifest must carry a coordinate (the binding framed
/// at least twice: once directly, once inside the coordinate).
#[test]
#[ignore = "G2 byte-identity gate; run explicitly with --nocapture and LOOM_G2_CORPUS_OUT"]
fn g2_corpus_identity_probe() {
    let out = std::path::PathBuf::from(
        std::env::var_os("LOOM_G2_CORPUS_OUT")
            .expect("set LOOM_G2_CORPUS_OUT to an existing empty directory"),
    );
    assert!(
        std::fs::read_dir(&out).unwrap().next().is_none(),
        "LOOM_G2_CORPUS_OUT must be empty, so no stale artifact can survive"
    );
    type Make = fn() -> Ea3eReadyOperationalProgram;
    // (label, constructor, expected publication, use identities required)
    let subjects: [(&str, Make, Option<bool>, bool); 11] = [
        ("identity", ea3e_identity, Some(true), false),
        ("maximal-unknown", ea3e_maximal_unknown, Some(true), false),
        ("unused", ea3e_unused, Some(true), false),
        ("open-implicit", || ea3e_open(false), None, false),
        ("open-explicit", || ea3e_open(true), Some(false), true),
        ("known", ea3e_known, Some(false), false),
        ("complete", ea3e_complete, Some(false), true),
        (
            "option-map",
            || ea3e_control(PrimitiveId::OptionMap),
            Some(true),
            false,
        ),
        (
            "vector-map",
            || ea3e_control(PrimitiveId::VectorMap),
            Some(true),
            false,
        ),
        ("iterate", || ea3e_iterate(false), Some(true), false),
        ("iterate-shared", || ea3e_iterate(true), Some(true), false),
    ];
    let mut inventory = String::new();
    let (mut published, mut coordinate_bearing) = (0usize, 0usize);
    println!();
    for (label, make, expected, uses_required) in subjects {
        let ready = make();
        let binding = ready
            .propagation
            .base
            .source_binding
            .identity
            .canonical_bytes()
            .to_vec();
        let uses = ready
            .bound_uses
            .records
            .iter()
            .map(|record| record.canonical_bytes.as_ref())
            .collect::<Vec<&[u8]>>();
        assert!(
            !uses_required || !uses.is_empty(),
            "{label}: no use identity"
        );
        for record in uses.iter() {
            assert!(
                g2_occurrences(record, &binding) >= 2,
                "{label}: a use identity carries no coordinate"
            );
            coordinate_bearing += 1;
        }
        let mut files = vec![
            ("ea3e-use-identities", g2_frame_all(uses.into_iter())),
            (
                "ea3e-declaration-identities",
                g2_frame_all(
                    ready
                        .bound_declarations
                        .records
                        .iter()
                        .map(|record| record.canonical_bytes.as_ref()),
                ),
            ),
        ];
        let outcome = match EffectAuditFinalization::run(ready) {
            Ok(audited) => {
                assert_ne!(expected, Some(false), "{label}: expected a refusal");
                let identity = audited.program_identity_bytes().to_vec();
                let manifest = audited.evidence_manifest_bytes().to_vec();
                assert!(
                    !identity.is_empty() && !manifest.is_empty(),
                    "{label}: empty publication"
                );
                if label == "maximal-unknown" {
                    assert!(
                        g2_occurrences(&manifest, &binding) >= 2,
                        "maximal-unknown manifest carries no coordinate"
                    );
                    coordinate_bearing += 1;
                }
                published += 1;
                let summary = format!(
                    "published final_records={} components={} bindings={} readiness={:?} aggregate_work={}",
                    audited.final_record_count(),
                    audited.completed_component_count(),
                    audited.definition_binding_count(),
                    audited.readiness_counts(),
                    audited.aggregate_work(),
                );
                files.push(("program-identity", identity));
                files.push(("evidence-manifest", manifest));
                summary
            }
            Err(error) => {
                assert_ne!(
                    expected,
                    Some(true),
                    "{label}: expected publication, refused: {error}"
                );
                format!("refused error={error}")
            }
        };
        let mut line = format!("G2_CORPUS label={label} {outcome}");
        for (kind, bytes) in files.iter() {
            line.push_str(&format!(
                " {kind}_len={} {kind}_fnv={:016x}",
                bytes.len(),
                g2_fnv64(bytes)
            ));
            std::fs::write(out.join(format!("corpus.{label}.{kind}.bin")), bytes).unwrap();
        }
        println!("{line}");
        inventory.push_str(&line);
        inventory.push('\n');
    }
    let summary = format!(
        "G2_CORPUS_SUMMARY subjects=11 published={published} coordinate_bearing={coordinate_bearing}"
    );
    println!("{summary}");
    inventory.push_str(&summary);
    inventory.push('\n');
    std::fs::write(out.join("corpus.INVENTORY.txt"), inventory).unwrap();
    assert!(published >= 7, "published population {published} < 7");
    assert!(
        coordinate_bearing >= 3,
        "coordinate-bearing population {coordinate_bearing} < 3"
    );
}

// G2 Option 1 controls (card claude-c/0015): a coordinate holds its source
// binding identity as a shared buffer, and every canonical byte, fingerprint,
// order and framing stays exactly what the flat (pre-change) route produced.

fn g2_hash<T: std::hash::Hash>(value: &T) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(value, &mut hasher);
    std::hash::Hasher::finish(&hasher)
}

fn g2_corpus() -> Vec<(&'static str, Ea3eReadyOperationalProgram)> {
    vec![
        ("identity", ea3e_identity()),
        ("maximal-unknown", ea3e_maximal_unknown()),
        ("unused", ea3e_unused()),
        ("open-implicit", ea3e_open(false)),
        ("open-explicit", ea3e_open(true)),
        ("known", ea3e_known()),
        ("option-map", ea3e_control(PrimitiveId::OptionMap)),
        ("vector-map", ea3e_control(PrimitiveId::VectorMap)),
        ("iterate", ea3e_iterate(false)),
        ("iterate-shared", ea3e_iterate(true)),
    ]
}

/// Every retained EA-3E coordinate: the B topology, fact and outcome records,
/// then the A refinement coordinates, fact records and outcome roots.
fn g2_retained_coordinates(
    ready: &Ea3eReadyOperationalProgram,
) -> (
    Vec<&StableEndpointCoordinate>,
    Vec<&StableEndpointCoordinate>,
) {
    let propagation = &ready.propagation;
    let base = &propagation.base;
    let mut b = Vec::new();
    b.extend(propagation.topology.coordinates.iter().map(|c| &c.stable));
    b.extend(propagation.facts.records.iter().map(|r| &r.coordinate));
    b.extend(propagation.outcomes.records.iter().map(|r| &r.coordinate));
    let mut a = Vec::new();
    a.extend(base.coordinates.iter().map(|c| &c.stable));
    a.extend(base.facts.records.iter().map(|r| &r.coordinate.stable));
    a.extend(base.outcome_roots.iter().map(|r| &r.coordinate.stable));
    (b, a)
}

/// The pre-change coordinate prefix: framed domain ‖ version ‖ binding length.
fn g2_binding_prefix(domain: &[u8], binding_len: usize) -> Vec<u8> {
    let mut prefix = Vec::new();
    put_bytes(&mut prefix, domain).unwrap();
    prefix.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_len(&mut prefix, binding_len).unwrap();
    prefix
}

/// The pre-change `encode_topology_authority`, verbatim apart from reading
/// each coordinate's bytes through `to_canonical_bytes`.
fn g2_flat_topology_bytes(topology: &PropagationTopology) -> Vec<u8> {
    let stable =
        |id: PropagatedCoordinateId| topology.coordinates[id.index()].stable.to_canonical_bytes();
    let mut bytes = Vec::new();
    put_bytes(&mut bytes, b"loom.effect-audit.ea3e-b.topology").unwrap();
    bytes.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    put_len(&mut bytes, topology.coordinates.len()).unwrap();
    for coordinate in topology.coordinates.iter() {
        put_bytes(&mut bytes, &coordinate.stable.to_canonical_bytes()).unwrap();
    }
    put_len(&mut bytes, topology.predecessors.len()).unwrap();
    for edge in topology.predecessors.iter() {
        bytes.push(0x11);
        put_bytes(&mut bytes, &stable(edge.predecessor)).unwrap();
        put_bytes(&mut bytes, &stable(edge.successor)).unwrap();
        bytes.push(u8::from(edge.requires_continuation));
    }
    put_len(&mut bytes, topology.sequences.len()).unwrap();
    for sequence in topology.sequences.iter() {
        bytes.push(0x12);
        put_bytes(&mut bytes, &stable(sequence.sequence)).unwrap();
        put_len(&mut bytes, sequence.ordered_slots.len()).unwrap();
        for slot in sequence.ordered_slots.iter().copied() {
            put_bytes(&mut bytes, &stable(slot)).unwrap();
        }
        put_len(&mut bytes, sequence.ordered_children.len()).unwrap();
        for child in sequence.ordered_children.iter().copied() {
            put_bytes(&mut bytes, &stable(child)).unwrap();
        }
    }
    put_len(&mut bytes, topology.choices.len()).unwrap();
    for choice in topology.choices.iter() {
        bytes.push(0x13);
        put_bytes(&mut bytes, &stable(choice.expression)).unwrap();
        put_bytes(&mut bytes, &stable(choice.region)).unwrap();
        put_len(&mut bytes, choice.ordered_arms.len()).unwrap();
        for arm in choice.ordered_arms.iter().copied() {
            put_bytes(&mut bytes, &stable(arm)).unwrap();
        }
        put_len(&mut bytes, choice.ordered_bodies.len()).unwrap();
        for body in choice.ordered_bodies.iter().copied() {
            put_bytes(&mut bytes, &stable(body)).unwrap();
        }
    }
    put_len(&mut bytes, topology.invocations.len()).unwrap();
    for invocation in topology.invocations.iter() {
        bytes.push(0x14);
        put_bytes(&mut bytes, &stable(invocation.expression)).unwrap();
        put_bytes(&mut bytes, &stable(invocation.invocation)).unwrap();
        match invocation.target {
            InvocationTargetRelation::Definition(target) => {
                bytes.push(0x01);
                put_bytes(&mut bytes, &stable(target)).unwrap();
            }
            InvocationTargetRelation::RecursiveMember(target) => {
                bytes.push(0x02);
                put_bytes(&mut bytes, &stable(target)).unwrap();
            }
            InvocationTargetRelation::OpenExplicit => bytes.push(0x03),
            InvocationTargetRelation::MaximalUnknown => bytes.push(0x04),
        }
    }
    put_len(&mut bytes, topology.controls.len()).unwrap();
    for control in topology.controls.iter() {
        bytes.push(0x15);
        match control.expression {
            Some(expression) => {
                bytes.push(0x01);
                put_bytes(&mut bytes, &stable(expression)).unwrap();
            }
            None => bytes.push(0x00),
        }
        put_bytes(&mut bytes, &stable(control.equation)).unwrap();
        bytes.push(match control.kind {
            crate::compiler::effect_preparation::effect_control::ResolvedControlKind::OptionMap => {
                0x01
            }
            crate::compiler::effect_preparation::effect_control::ResolvedControlKind::VectorMap => {
                0x02
            }
            crate::compiler::effect_preparation::effect_control::ResolvedControlKind::Iterate => {
                0x03
            }
        });
        put_len(&mut bytes, control.ordered_outcomes.len()).unwrap();
        for outcome in control.ordered_outcomes.iter().copied() {
            put_bytes(&mut bytes, &stable(outcome)).unwrap();
        }
    }
    put_len(&mut bytes, topology.definitions.len()).unwrap();
    for definition in topology.definitions.iter() {
        bytes.push(0x16);
        put_bytes(&mut bytes, &stable(definition.entry)).unwrap();
        put_bytes(&mut bytes, &stable(definition.root)).unwrap();
        put_bytes(&mut bytes, &stable(definition.projection)).unwrap();
    }
    bytes
}

#[test]
fn g2_opt1_shared_coordinate_matches_the_flat_atom_constructor() {
    let shared: std::sync::Arc<[u8]> = std::sync::Arc::from(b"binding identity bytes".to_vec());
    for (prefix, suffix) in [
        (b"p".to_vec(), b"suffix".to_vec()),
        (Vec::new(), Vec::new()),
        (b"a longer prefix".to_vec(), Vec::new()),
        (Vec::new(), b"tail only".to_vec()),
    ] {
        let payload = [prefix.as_slice(), &*shared, suffix.as_slice()].concat();
        let flat = StableSemanticAtom::new(StableEndpointCoordinate::KIND, &payload).unwrap();
        let split = StableEndpointCoordinate::from_shared_payload(SharedCoordinatePayload {
            prefix: prefix.clone(),
            shared: std::sync::Arc::clone(&shared),
            suffix: suffix.clone(),
        })
        .unwrap();
        let single = StableEndpointCoordinate::from_payload(&payload).unwrap();
        assert_eq!(&*split.to_canonical_bytes(), flat.canonical_bytes());
        assert_eq!(split.canonical_len(), flat.canonical_bytes().len());
        assert_eq!(split.fingerprint(), flat.fingerprint);
        assert_eq!(single.to_canonical_bytes(), split.to_canonical_bytes());
        assert_eq!(single.fingerprint(), split.fingerprint());
        assert_eq!(split, single);
        assert_eq!(split.cmp(&single), std::cmp::Ordering::Equal);
        // HEAD's coordinate was `StableEndpointCoordinate(atom)` with derived
        // Hash, which hashes exactly the atom: compare with the flat atom.
        assert_eq!(g2_hash(&split), g2_hash(&flat));
        assert_eq!(g2_hash(&single), g2_hash(&flat));
        assert_eq!(
            format!("{split:?}"),
            format!("StableEndpointCoordinate({flat:?})")
        );
        let mut framed = Vec::new();
        put_coordinate(&mut framed, &split).unwrap();
        let mut expected = Vec::new();
        put_bytes(&mut expected, flat.canonical_bytes()).unwrap();
        assert_eq!(framed, expected);
    }
}

#[test]
fn g2_opt1_coordinate_order_and_equality_follow_canonical_bytes() {
    let one: std::sync::Arc<[u8]> = std::sync::Arc::from(b"binding-one".to_vec());
    let same_content: std::sync::Arc<[u8]> = std::sync::Arc::from(b"binding-one".to_vec());
    let other: std::sync::Arc<[u8]> = std::sync::Arc::from(b"binding-two!".to_vec());
    let piece: std::sync::Arc<[u8]> = std::sync::Arc::from(b"binding-".to_vec());
    let shared = |prefix: &[u8], buffer: &std::sync::Arc<[u8]>, suffix: &[u8]| {
        StableEndpointCoordinate::from_shared_payload(SharedCoordinatePayload {
            prefix: prefix.to_vec(),
            shared: std::sync::Arc::clone(buffer),
            suffix: suffix.to_vec(),
        })
        .unwrap()
    };
    let coordinates = vec![
        shared(b"pre", &one, b"a"),
        shared(b"pre", &one, b"b"),
        shared(b"pre", &one, b""),
        shared(b"pre", &same_content, b"a"),
        shared(b"pre", &other, b"a"),
        shared(b"pr", &one, b"a"),
        shared(b"pre", &piece, b"onea"),
        StableEndpointCoordinate::from_payload(b"prebinding-onea").unwrap(),
        StableEndpointCoordinate::from_payload(b"prebinding-one").unwrap(),
        StableEndpointCoordinate::from_payload(b"").unwrap(),
    ];
    for left in coordinates.iter() {
        for right in coordinates.iter() {
            let (left_bytes, right_bytes) = (left.to_canonical_bytes(), right.to_canonical_bytes());
            assert_eq!(left.cmp(right), left_bytes.cmp(&right_bytes));
            assert_eq!(left.partial_cmp(right), Some(left_bytes.cmp(&right_bytes)));
            assert_eq!(left == right, left_bytes == right_bytes);
            if left == right {
                assert_eq!(g2_hash(left), g2_hash(right));
                assert_eq!(left.fingerprint(), right.fingerprint());
            }
        }
    }
    // Equal bytes across distinct buffers and across segmentations.
    assert_eq!(coordinates[0], coordinates[3]);
    assert_eq!(coordinates[0], coordinates[7]);
    assert_eq!(coordinates[0], coordinates[6]);
    assert_eq!(coordinates[2], coordinates[8]);
}

#[test]
fn g2_opt1_production_coordinates_share_one_binding_and_keep_pre_change_bytes() {
    let header = 8 + SEMANTIC_ATOM_DOMAIN.len() + 2 + 1 + 8;
    for (label, ready) in g2_corpus() {
        let binding = ready
            .propagation
            .base
            .source_binding
            .identity
            .shared_canonical_bytes();
        let (b, a) = g2_retained_coordinates(&ready);
        assert!(!b.is_empty() && !a.is_empty(), "{label}: no coordinates");
        for (domain, coordinates) in [(B_COORDINATE_DOMAIN, b), (ENDPOINT_COORDINATE_DOMAIN, a)] {
            let prefix = g2_binding_prefix(domain, binding.len());
            for coordinate in coordinates {
                assert!(
                    std::sync::Arc::ptr_eq(&coordinate.shared, &binding),
                    "{label}: a coordinate copies its binding"
                );
                assert_eq!(&coordinate.head[header..], prefix.as_slice(), "{label}");
                let bytes = coordinate.to_canonical_bytes();
                let flat =
                    StableSemanticAtom::new(StableEndpointCoordinate::KIND, &bytes[header..])
                        .unwrap();
                assert_eq!(flat.canonical_bytes(), &*bytes, "{label}");
                assert_eq!(flat.fingerprint, coordinate.fingerprint(), "{label}");
            }
        }
    }
}

#[test]
fn g2_opt1_topology_parts_equal_the_pre_change_topology_encoding() {
    for (label, ready) in g2_corpus() {
        let topology = &ready.propagation.topology;
        let flat = g2_flat_topology_bytes(topology);
        assert_eq!(topology.canonical_bytes.to_vec(), flat, "{label}");
        assert_eq!(topology.canonical_bytes.len(), flat.len(), "{label}");
        let binding = ready
            .propagation
            .base
            .source_binding
            .identity
            .shared_canonical_bytes();
        for part in topology.canonical_bytes.parts.iter() {
            if let CanonicalBytePart::Shared(shared) = part {
                assert!(std::sync::Arc::ptr_eq(shared, &binding), "{label}");
            }
        }
        // Equality is over bytes, not segmentation; one changed byte is unequal.
        let single = CanonicalByteParts {
            parts: vec![CanonicalBytePart::Owned(flat.clone().into_boxed_slice())],
        };
        assert_eq!(single, topology.canonical_bytes, "{label}");
        let mut changed = flat.clone();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        let changed = CanonicalByteParts {
            parts: vec![CanonicalBytePart::Owned(changed.into_boxed_slice())],
        };
        assert_ne!(changed, topology.canonical_bytes, "{label}");
        assert_eq!(
            format!("{:?}", topology.canonical_bytes),
            format!("{:?}", flat.as_slice()),
            "{label}"
        );
    }
}

#[test]
fn g2_opt1_framing_helpers_equal_framed_materialized_bytes() {
    for (label, ready) in g2_corpus() {
        let (b, a) = g2_retained_coordinates(&ready);
        for coordinate in b.into_iter().chain(a) {
            let mut expected = Vec::new();
            put_bytes(&mut expected, &coordinate.to_canonical_bytes()).unwrap();
            let mut endpoint = Vec::new();
            put_coordinate(&mut endpoint, coordinate).unwrap();
            let mut applicability = Vec::new();
            put_c_coordinate(&mut applicability, coordinate).unwrap();
            let mut finalization = Vec::new();
            put_a_coordinate(&mut finalization, coordinate).unwrap();
            assert_eq!(endpoint, expected, "{label}");
            assert_eq!(applicability, expected, "{label}");
            assert_eq!(finalization, expected, "{label}");
        }
    }
}

/// Retained EA-3E coordinate storage for one program: bytes each coordinate
/// owns, distinct shared binding buffers (counted once), topology part bytes,
/// and the bytes the same records held before the change (each flat).
fn g2_retained_census(ready: &Ea3eReadyOperationalProgram) -> [usize; 6] {
    let (b, a) = g2_retained_coordinates(ready);
    let mut owned = 0usize;
    let mut flat = 0usize;
    let mut shared = std::collections::BTreeMap::new();
    let mut count = 0usize;
    for coordinate in b.into_iter().chain(a) {
        count += 1;
        owned += coordinate.head.len() + coordinate.tail.len();
        flat += coordinate.canonical_len();
        shared.insert(
            std::sync::Arc::as_ptr(&coordinate.shared) as *const u8 as usize,
            coordinate.shared.len(),
        );
    }
    let topology = &ready.propagation.topology.canonical_bytes;
    let mut topology_owned = 0usize;
    for part in topology.parts.iter() {
        match part {
            CanonicalBytePart::Owned(bytes) => topology_owned += bytes.len(),
            CanonicalBytePart::Shared(bytes) => {
                shared.insert(
                    std::sync::Arc::as_ptr(bytes) as *const u8 as usize,
                    bytes.len(),
                );
            }
        }
    }
    flat += topology.len();
    let shared_bytes = shared.values().sum::<usize>();
    [
        count,
        owned,
        shared.len(),
        shared_bytes,
        topology_owned,
        flat,
    ]
}

#[test]
fn g2_opt1_retained_coordinate_bytes_grow_linearly_in_definitions() {
    let mut rows = Vec::new();
    for definitions in [8usize, 16, 32, 64] {
        let ready = resolve_source(recursive_tests::materialized_ea3d_flat_program(definitions));
        let [count, owned, buffers, shared, topology_owned, flat] = g2_retained_census(&ready);
        let retained = owned + shared + topology_owned;
        println!(
            "G2_GROWTH definitions={definitions} coordinates={count} owned={owned} \
             shared_buffers={buffers} shared={shared} topology_owned={topology_owned} \
             retained={retained} retained_per_definition={} pre_change={flat} \
             pre_change_per_definition={}",
            retained / definitions,
            flat / definitions,
        );
        assert_eq!(buffers, 1, "every coordinate shares the one binding buffer");
        rows.push((definitions, retained, flat));
    }
    let (small, small_retained, small_flat) = rows[0];
    let (large, large_retained, large_flat) = rows[rows.len() - 1];
    // Linear: per-definition retained bytes at most double over an 8x program.
    assert!(
        large_retained * small <= 2 * small_retained * large,
        "retained {small_retained}@{small} -> {large_retained}@{large}"
    );
    // The same records held flat grow quadratically (at least 4x per definition).
    assert!(
        large_flat * small >= 4 * small_flat * large,
        "pre-change {small_flat}@{small} -> {large_flat}@{large}"
    );
}

fn trailer_word(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
}

// G2 indexed scheduler, C119-3 option (a): native final readiness under the
// frozen predecessor scheduler and the indexed scheduler. The subject has one
// component, asserted below, so it has no condensation dependency: the old
// scheduler spends Sold = C + C*C = 2 SccWork and the new one Snew = 9 + 13C =
// 23 (ACCOUNTING.md), deltaS = 21. B's owner runs the kernel once and charges its
// independent replica's aggregate as ReconstructionWork, so B's AggregateWork and
// the whole total move by 2 * deltaS = 42; A's work and C's ordinary work do not.
// The readiness trailer is 12 counts then the A, B, C and whole totals, 8 bytes
// each; only counts[11] (offset 88), B (104) and whole (120) may change.
#[test]
fn g2_indexed_scheduler_native_final_readiness_moves_only_the_work_trailer() {
    use crate::compiler::effect_resolution::completed_behavior::scheduler_tests::with_predecessor_scheduler;
    let old = with_predecessor_scheduler(|| EffectAuditFinalization::run(ea3e_identity()).unwrap());
    let new = EffectAuditFinalization::run(ea3e_identity()).unwrap();
    assert_eq!(old.completed.components.records.len(), 1);
    assert_eq!(new.completed.components.records.len(), 1);
    let delta_s = 23 - 2;

    assert_eq!(new.final_records, old.final_records);
    assert_eq!(new.evidence_manifest, old.evidence_manifest);
    assert_eq!(new.definition_bindings, old.definition_bindings);
    assert_eq!(new.program_identity, old.program_identity);
    assert_eq!(new.completed.behavior_schema, old.completed.behavior_schema);
    assert_eq!(new.completed.graph, old.completed.graph);
    assert_eq!(new.completed.components, old.completed.components);
    assert_eq!(new.completed.component_index, old.completed.component_index);
    assert_eq!(
        new.completed.definition_summaries,
        old.completed.definition_summaries
    );
    assert_eq!(
        new.completed.behavior_identities,
        old.completed.behavior_identities
    );
    assert_eq!(new.completed.readiness, old.completed.readiness);

    let b = |program: &EffectAuditedMonoCatProgram, resource: Ea4bResource| {
        program
            .completed
            .usage
            .values
            .get(&resource)
            .copied()
            .unwrap_or(0)
    };
    for resource in Ea4bResource::ALL {
        let expected = match resource {
            Ea4bResource::SccWork | Ea4bResource::ReconstructionWork => b(&old, resource) + delta_s,
            Ea4bResource::AggregateWork => b(&old, resource) + 2 * delta_s,
            _ => b(&old, resource),
        };
        assert_eq!(b(&new, resource), expected, "B {resource:?}");
    }
    assert_eq!(
        new.completed.ea4a.usage.values,
        old.completed.ea4a.usage.values
    );
    for resource in EffectAuditFinalizationResource::ALL {
        let c = |program: &EffectAuditedMonoCatProgram| {
            program
                .resource_usage
                .values
                .get(&resource)
                .copied()
                .unwrap_or(0)
        };
        let expected = if resource == EffectAuditFinalizationResource::WholeEa4AggregateWork {
            c(&old) + 2 * delta_s
        } else {
            c(&old)
        };
        assert_eq!(c(&new), expected, "C {resource:?}");
    }

    let (was, now) = (old.readiness.work_usage, new.readiness.work_usage);
    assert_eq!(now.ea4a_stage_work, was.ea4a_stage_work);
    assert_eq!(now.ea4b_stage_work, was.ea4b_stage_work + 2 * delta_s);
    assert_eq!(now.ea4c_stage_work, was.ea4c_stage_work);
    assert_eq!(now.total_ea4_work, was.total_ea4_work + 2 * delta_s);
    assert_eq!(
        now.total_ea4_work,
        now.ea4a_stage_work + now.ea4b_stage_work + now.ea4c_stage_work
    );
    assert_eq!(new.readiness.counts[..11], old.readiness.counts[..11]);
    assert_eq!(new.readiness.counts[11], now.total_ea4_work);

    let (before, after) = (
        &old.readiness.canonical_bytes,
        &new.readiness.canonical_bytes,
    );
    assert_eq!(after.len(), before.len());
    let trailer = after.len() - 128;
    assert_eq!(after[..trailer], before[..trailer]);
    for offset in (0..128).step_by(8) {
        let (was, now) = (
            trailer_word(before, trailer + offset),
            trailer_word(after, trailer + offset),
        );
        let moved = if matches!(offset, 88 | 104 | 120) {
            2 * delta_s as u64
        } else {
            0
        };
        assert_eq!(now, was + moved, "trailer offset {offset}");
    }
    let total = now.total_ea4_work as u64;
    assert_eq!(trailer_word(after, trailer + 88), total);
    assert_eq!(
        trailer_word(after, trailer + 104),
        now.ea4b_stage_work as u64
    );
    assert_eq!(trailer_word(after, trailer + 120), total);
}
