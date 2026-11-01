//! SOURCE / PROPOSED: positive identity tests only; no custody admission.
use super::managed_sum_p1_capture_tests::{Shape, fixture, sum};
use crate::compiler::dictionary::StackDictionaryCleanupPlan;
use crate::compiler::linker::Linker;
use crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits;
use crate::compiler::ssa_lowerer::materialize_drop_glue;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::FunctionOrigin;
use crate::lir::module::LirModule;
use crate::lir::types::{
    AbiCustodyBorrowSource, AbiCustodyGroup, AbiCustodyOwnership, AbiCustodyProfile, AbiParameter,
    AbiResult, AbiSignature, DropPlan, PhysicalClosureLayout, SumGroupDescriptor,
};
use crate::pcg::ids::DictionarySchemaId;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use smallvec::SmallVec;
use std::hash::{Hash, Hasher};

// SOURCE: the exact three legacy fields and derives, copied before migration.
// Rename only the outer display type so the old derived byte stream is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LegacyAbiSignature {
    params: SmallVec<[AbiParameter; 4]>,
    returns: SmallVec<[AbiResult; 2]>,
    sum_groups: Vec<SumGroupDescriptor>,
}

fn legacy(abi: &AbiSignature) -> LegacyAbiSignature {
    LegacyAbiSignature {
        params: abi.params.clone(),
        returns: abi.returns.clone(),
        sum_groups: abi.sum_groups.clone(),
    }
}

fn byte_hash(value: &str) -> u64 {
    let mut hash = std::collections::hash_map::DefaultHasher::new();
    value.hash(&mut hash);
    hash.finish()
}

fn unchanged(abi: &AbiSignature) {
    assert!(abi.custody_profile.is_none());
    let old = legacy(abi);
    let compact = format!("{old:?}").replacen("LegacyAbiSignature", "AbiSignature", 1);
    let pretty = format!("{old:#?}").replacen("LegacyAbiSignature", "AbiSignature", 1);
    assert_eq!(format!("{abi:?}"), compact);
    assert_eq!(format!("{abi:#?}"), pretty);
    assert_eq!(byte_hash(&format!("{abi:?}")), byte_hash(&compact));
    assert_eq!(abi.clone(), *abi);
}

fn classified() -> (LirModule, AbiSignature) {
    let (source, definition) = fixture(sum(Shape::F, Shape::I64), false, false).unwrap();
    let abi = source.function_abis()[definition].as_ref().unwrap().clone();
    assert_eq!(abi.sum_groups.len(), 2);
    let mut module = LirModule::with_selected_target(source.selected_target().clone());
    module.representations = source.representations().clone();
    module.materialized_sum_layouts = source.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = source.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = source.sum_layout_by_semantic().clone();
    (module, abi)
}

fn generated() -> LirModule {
    let (mut module, _) = classified();
    // SOURCE: minimal producer-input fixtures. No runtime-valid program claim.
    let layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
        fields: Vec::new(),
        payload_size: 0,
        payload_alignment: 1,
    });
    module.closure_planning.drop_plans.push(DropPlan {
        layout,
        actions: Vec::new(),
    });
    module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema: DictionarySchemaId::from_u32(0),
            actions: Box::new([]),
        });
    materialize_drop_glue(&mut module).unwrap();
    module
}

#[test]
fn t1_classifier_producer_keeps_absent_legacy_identity() {
    let (_, abi) = classified();
    unchanged(&abi);
}

#[test]
fn t1_environment_drop_producer_keeps_absent_legacy_identity() {
    let module = generated();
    let rows = module
        .functions
        .values()
        .filter(|f| matches!(f.origin, FunctionOrigin::DropGlue { .. }))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1);
    unchanged(&rows[0].abi_signature);
}

#[test]
fn t1_dictionary_drop_producer_keeps_absent_legacy_identity() {
    let module = generated();
    let rows = module
        .functions
        .values()
        .filter(|f| matches!(f.origin, FunctionOrigin::DictionaryDropGlue { .. }))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1);
    unchanged(&rows[0].abi_signature);
}

#[test]
fn t1_sum_drop_producer_keeps_absent_legacy_identity() {
    let module = generated();
    let rows = module
        .functions
        .values()
        .filter(|f| matches!(f.origin, FunctionOrigin::SumDropGlue { .. }))
        .collect::<Vec<_>>();
    assert!(!rows.is_empty());
    for function in rows {
        unchanged(&function.abi_signature);
    }
}

#[test]
fn t1_private_producer_keeps_absent_legacy_identity() {
    let context = SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "t1-identity".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap();
    let program = Linker::new()
        .link_p0_s1_lir_abi_for_target(
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/demo1/COMB_FINDER_X1.loom"
            ),
            context,
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 1_048_576,
            },
        )
        .unwrap();
    assert!(!program.abi().declarations.is_empty());
    for declaration in program.abi().declarations.values() {
        unchanged(&declaration.abi);
    }
    for calls in program.abi().calls.values() {
        for call in calls {
            unchanged(&call.abi);
        }
    }
}

#[test]
fn t1_absent_and_present_have_distinct_identity() {
    let (_, absent) = classified();
    unchanged(&absent);
    let mut present = absent.clone();
    present.custody_profile = Some(Box::new(AbiCustodyProfile {
        target: SelectedTarget::bootstrap_host().native_identity().clone(),
        version: 1,
        groups: Vec::new(),
    }));
    assert_ne!(absent, present);
    assert_ne!(format!("{absent:?}"), format!("{present:?}"));
}

#[test]
fn t1_present_versions_have_distinct_identity() {
    let (_, mut left) = classified();
    left.custody_profile = Some(Box::new(AbiCustodyProfile {
        target: SelectedTarget::bootstrap_host().native_identity().clone(),
        version: 1,
        groups: Vec::new(),
    }));
    let mut right = left.clone();
    right.custody_profile.as_mut().unwrap().version = 2;
    assert_ne!(left, right);
    assert_ne!(format!("{left:?}"), format!("{right:?}"));
}

#[test]
fn t1_present_contracts_have_distinct_identity() {
    let (_, mut left) = classified();
    left.custody_profile = Some(Box::new(AbiCustodyProfile {
        target: SelectedTarget::bootstrap_host().native_identity().clone(),
        version: 1,
        groups: vec![AbiCustodyGroup {
            descriptor: left.sum_groups[0].clone(),
            ownership: AbiCustodyOwnership::Consumed,
        }],
    }));
    let mut right = left.clone();
    right.custody_profile.as_mut().unwrap().groups[0].ownership = AbiCustodyOwnership::Produced;
    assert_ne!(left, right);
    assert_ne!(format!("{left:?}"), format!("{right:?}"));
}

#[test]
fn t1_present_loan_roots_have_distinct_identity() {
    let (_, mut left) = classified();
    left.custody_profile = Some(Box::new(AbiCustodyProfile {
        target: SelectedTarget::bootstrap_host().native_identity().clone(),
        version: 1,
        groups: vec![AbiCustodyGroup {
            descriptor: left.sum_groups[1].clone(),
            ownership: AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::Static),
        }],
    }));
    let mut right = left.clone();
    right.custody_profile.as_mut().unwrap().groups[0].ownership =
        AbiCustodyOwnership::BorrowedFrom(AbiCustodyBorrowSource::ParameterGroup { index: 0 });
    assert_ne!(left, right);
}

#[test]
fn t1_legacy_equality_is_preserved_across_produced_abis() {
    let (_, classified) = classified();
    let module = generated();
    let mut abis = vec![classified];
    abis.extend(module.functions.values().map(|f| f.abi_signature.clone()));
    for left in &abis {
        unchanged(left);
        for right in &abis {
            assert_eq!(left == right, legacy(left) == legacy(right));
        }
    }
}

#[test]
fn t1_present_native_target_identity_is_distinct() {
    let (_, mut left) = classified();
    left.custody_profile = Some(Box::new(AbiCustodyProfile {
        version: 1,
        target: SelectedTarget::bootstrap_host().native_identity().clone(),
        groups: Vec::new(),
    }));
    let mut right = left.clone();
    right.custody_profile.as_mut().unwrap().target = SelectedTarget::bootstrap_host()
        .with_private_p0_s1_runtime()
        .unwrap()
        .native_identity()
        .clone();
    assert_ne!(left, right);
    // SOURCE: physical layout equality cannot stand in for full native identity.
    assert_eq!(left.sum_groups, right.sum_groups);
}
