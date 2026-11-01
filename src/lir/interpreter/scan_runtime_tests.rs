//! R12 runtime storage/binding components. All controls NOT RUN by the outside
//! author; synthetic physical modules do not admit or execute source SCAN.
use super::*;
use crate::lir::function::{OwnedOrigin, ValueData, ValueDefinition, ValueOwnership};
use crate::lir::ids::OwnershipAtomId;
use crate::lir::types::{AbiParameter, AbiParameterRole, AbiResult, AbiSignature, LirType, ParameterOwnership, ResultOwnership};
use crate::pcg::arena::SourceAnchor;
use std::mem::size_of;
scan_storage::preparation_functions!();
fn module(arguments: usize, returns: usize) -> LirModule {
    let mut module = LirModule::new();
    let representation = module.representations.builtins.managed_environment;
    let signature = AbiSignature {
        params: (0..arguments)
            .map(|_| AbiParameter {
                ty: LirType::I64,
                representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            })
            .collect(),
        returns: (0..returns)
            .map(|_| AbiResult {
                ty: LirType::I64,
                representation,
                ownership: ResultOwnership::Trivial,
            })
            .collect(),
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    module.functions.push(LirFunction::new_runtime_shim(
        "storage-component".into(),
        signature,
        SourceAnchor::Synthetic,
    ));
    module
}
fn pool(module: &LirModule, depth: usize) -> PreparedFramePool {
    let plan=derive_scan_frame_map_plan(module,depth).unwrap();
    acquire_scan_frame_pool(module,depth,plan,plan.requested,&mut None).unwrap()
}
#[test]
fn scan_r12_wide_call_return_request_is_independent_and_one_short_refuses_before_acquisition() {
    let module=module(9,7); let plan=derive_scan_frame_map_plan(&module,2).unwrap();
    let function = module.functions.values().next().unwrap();
    assert!(function.values.is_empty());
    assert_eq!(function.ownership_provenance.atoms.len(), 1);
    assert!(matches!(
        function.ownership_provenance.atoms.values().next().unwrap().origin,
        crate::lir::provenance::OwnershipAtomOrigin::ImmortalStatic
    ));
    let independently_counted=2*size_of::<Option<InterpreterFrame>>()
        +4*size_of::<BufferSlot>()+2*(9+7)*size_of::<RuntimeValue>()
        // OwnershipProvenance::new issues one immortal atom, even with no SSA values.
        // Each of the two frame depths reserves its own atom-to-value cell.
        +2*size_of::<Option<ValueId>>()
        +size_of::<Option<PreparedFramePool>>();
    assert_eq!(plan.requested,independently_counted);
    let mut status=None;
    assert_eq!(acquire_scan_frame_pool(&module,2,plan,independently_counted-1,&mut status).err().unwrap(),"Budget");
    assert_eq!(status,None);
    let mut acquired=acquire_scan_frame_pool(&module,2,plan,independently_counted,&mut status).unwrap();
    let arguments=acquired.take_arguments(1,9).unwrap();let returned=acquired.take_returns(2,7).unwrap();
    assert!(arguments.spilled() && returned.spilled());
    acquired.recycle_arguments(1,arguments).unwrap();acquired.recycle_returns(2,returned).unwrap();
}
#[test]
fn scan_r12_call_return_buffers_overlap_and_recycle_the_actual_backing_without_regrowth() {
    let module=module(9,7);let mut acquired=pool(&module,3);let mut identities=None;
    for round in 0..8 {
        let mut arguments=acquired.take_arguments(1,9).unwrap();
        let mut returned=acquired.take_returns(2,7).unwrap();
        let actual=(arguments.as_ptr() as usize,arguments.capacity(),returned.as_ptr() as usize,returned.capacity());
        assert_ne!(actual.0,actual.2);
        if let Some(prior)=identities {assert_eq!(actual,prior);} else {identities=Some(actual);}
        assert_eq!(acquired.take_arguments(1,9).err().unwrap(),scan_storage::FrameStorageError::ActiveLease);
        for i in 0..9 {arguments.push(RuntimeValue::I64(i+round));}
        for i in 0..7 {returned.push(RuntimeValue::I64(i+round));}
        assert_eq!(actual,(arguments.as_ptr() as usize,arguments.capacity(),returned.as_ptr() as usize,returned.capacity()));
        let consumed=returned.drain(..).collect::<Vec<_>>();assert_eq!(consumed.len(),7);
        acquired.recycle_returns(2,returned).unwrap();acquired.recycle_arguments(1,arguments).unwrap();
    }
}
#[test]
fn scan_r12_buffer_identity_substitution_refuses_and_preserves_the_real_lease() {
    let module=module(9,7);let mut acquired=pool(&module,2);
    let original=acquired.take_arguments(1,9).unwrap();let pointer=original.as_ptr();
    let mut fake=Vec::<RuntimeValue>::new();fake.try_reserve_exact(9).unwrap();
    let fake=SmallVec::from_vec(fake);assert_ne!(fake.as_ptr(),pointer);
    let (error,fake)=acquired.recycle_arguments(1,fake).err().unwrap();
    assert_eq!(error,scan_storage::FrameStorageError::ExtentMismatch);drop(fake);
    acquired.recycle_arguments(1,original).unwrap();
    assert_eq!(acquired.take_arguments(1,9).unwrap().as_ptr(),pointer);
}
#[test]
fn scan_r12_buffer_extent_depth_and_reconstructed_population_reject_corruption() {
    let module=module(9,7);let plan=derive_scan_frame_map_plan(&module,2).unwrap();
    let mut forged=plan;forged.arguments=8;
    assert_eq!(acquire_scan_frame_pool(&module,2,forged,usize::MAX,&mut None).err().unwrap(),"PlanMismatch");
    let mut acquired=pool(&module,2);
    assert_eq!(acquired.take_arguments(0,9).err().unwrap(),scan_storage::FrameStorageError::BadDepth);
    assert_eq!(acquired.take_arguments(3,9).err().unwrap(),scan_storage::FrameStorageError::BadDepth);
    assert_eq!(acquired.take_arguments(1,10).err().unwrap(),scan_storage::FrameStorageError::ExtentMismatch);
    assert_eq!(acquired.take_returns(1,8).err().unwrap(),scan_storage::FrameStorageError::ExtentMismatch);
    assert!(acquired.take_arguments(1,9).is_ok());
}
#[test]
fn scan_r12_inline_call_return_storage_stays_inline_and_empty_after_recycle() {
    let module = module(3, 2);
    let mut acquired = pool(&module, 2);
    let mut arguments = acquired.take_arguments(1, 3).unwrap();
    assert!(!arguments.spilled());
    for i in 0..3 {
        arguments.push(RuntimeValue::I64(i));
    }
    acquired.recycle_arguments(1, arguments).unwrap();
    let arguments = acquired.take_arguments(1, 3).unwrap();
    assert!(arguments.is_empty() && !arguments.spilled());
    let returned = acquired.take_returns(2, 2).unwrap();
    assert!(!returned.spilled());
    acquired.recycle_returns(2, returned).unwrap();
}
fn owner_component() -> (
    LirFunction,
    InterpreterFrame,
    ValueId,
    crate::lir::types::P0S2Token,
) {
    let module = module(0, 0);
    let mut function = LirFunction::new_runtime_shim(
        "owner-component".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    );
    let atom = OwnershipAtomId::from_u32(0);
    let owner = function.values.push(ValueData {
        representation: module.representations.builtins.managed_environment,
        lir_type: LirType::EnvironmentRef,
        ownership: ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(0),
        },
        ownership_atom: atom.into(),
        environment_origin: None,
        definition: ValueDefinition::BlockParameter {
            block: BlockId::from_u32(0),
            index: 0,
        },
        provenance: SourceAnchor::Synthetic,
    });
    let token = crate::lir::types::P0S2Token::new(2, 5);
    let mut frame = InterpreterFrame::new(FrameId::from_u32(0), LirFunctionId::from_u32(0));
    frame.values[owner] = Some(RuntimeValue::P0S2Owner(token));
    frame.owned_values[atom] = Some(owner);
    (function, frame, owner, token)
}
#[test]
fn scan_r12_write_requires_exact_live_ssa_atom_and_runtime_generation_binding() {
    let (function, mut frame, owner, token) = owner_component();
    Interpreter::scan_write_owner_binding(&function, owner, token, &frame).unwrap();
    let original = frame.values[owner].clone();
    let stale = crate::lir::types::P0S2Token::new(token.ordinal(), token.generation() - 1);
    assert_eq!(
        Interpreter::scan_write_owner_binding(&function, owner, stale, &frame).unwrap_err(),
        crate::lir::types::p0_s2::P0S2Failure::InterpreterPlanNonpass
    );
    assert_eq!(frame.values[owner], original);
    frame.owned_values[OwnershipAtomId::from_u32(0)] = None;
    assert!(Interpreter::scan_write_owner_binding(&function, owner, token, &frame).is_err());
}
#[test]
fn scan_r12_write_rejects_second_live_binding_of_same_root_and_preserves_first_status() {
    let (function,mut frame,owner,token)=owner_component();
    frame.owned_values[OwnershipAtomId::from_u32(1)]=Some(owner);
    assert!(Interpreter::scan_write_owner_binding(&function,owner,token,&frame).is_err());
    let module=LirModule::new();let mut interpreter=Interpreter::validate(&module).unwrap();
    interpreter.p0_s2_first_failure=Some(crate::lir::types::p0_s2::P0S2Failure::Index);
    assert!(interpreter.scan_buffer_nonpass().is_empty());
    assert_eq!(interpreter.p0_s2_first_failure,Some(crate::lir::types::p0_s2::P0S2Failure::Index));
}

#[test]
fn scan_r12_return_publication_checks_destination_before_effect_and_returns_exact_buffer() {
    let module=module(9,7);let mut acquired=pool(&module,2);
    let mut frame=InterpreterFrame::new(FrameId::from_u32(0),LirFunctionId::from_u32(0));
    for i in 0..7 {frame.values[ValueId::from_u32(i)]=Some(RuntimeValue::I64(-1));}
    let mut words=acquired.take_returns(2,7).unwrap();let pointer=words.as_ptr();
    for i in 0..7 {words.push(RuntimeValue::I64(i));}
    let invalid=[ValueId::from_u32(999);7];
    let (error,words)=acquired.checked_return_publication(2,words,&invalid,&mut frame).err().unwrap();
    assert_eq!(error,scan_storage::FrameStorageError::ExtentMismatch);
    assert!(frame.values.values().all(|value|*value==Some(RuntimeValue::I64(-1))));
    let valid=(0..7).map(ValueId::from_u32).collect::<Vec<_>>();
    acquired.checked_return_publication(2,words,&valid,&mut frame).ok().unwrap().publish();
    for i in 0..7 {assert_eq!(frame.values[ValueId::from_u32(i)],Some(RuntimeValue::I64(i as i64)));}
    let words=acquired.take_returns(2,7).unwrap();assert!(words.is_empty());assert_eq!(words.as_ptr(),pointer);
    acquired.recycle_returns(2,words).unwrap();
}

#[test]
fn scan_r12_call_preflight_requeries_both_live_buffer_slots_without_taking_inputs() {
    let module=module(9,7);let mut acquired=pool(&module,2);
    acquired.preflight_call(1,9,7).unwrap();
    let arguments=acquired.take_arguments(1,9).unwrap();
    assert_eq!(acquired.preflight_call(1,9,7).unwrap_err(),scan_storage::FrameStorageError::ActiveLease);
    acquired.recycle_arguments(1,arguments).unwrap();
    let returned=acquired.take_returns(2,7).unwrap();
    assert_eq!(acquired.preflight_call(1,9,7).unwrap_err(),scan_storage::FrameStorageError::ActiveLease);
    acquired.recycle_returns(2,returned).unwrap();
    assert_eq!(acquired.preflight_call(usize::MAX,9,7).unwrap_err(),scan_storage::FrameStorageError::BadDepth);
    acquired.preflight_call(1,9,7).unwrap();
}
