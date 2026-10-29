//! SOURCE: Own new selections for the true/false shared fixture variants.
use super::*;

#[test]
fn s0001_f01_g0079_02_default_fixture_reaches_native_call() {
    let (module, factory, _, _, _, _, _) =
        lower_borrowed_callable_joins_with_protocol_controls(false);
    assert!(
        !module
            .functions
            .values()
            .any(|f| f.name == "borrowed_join.consume_adder")
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let adder = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("default fixture factory trapped: {trap:?}"),
    };
    assert_eq!(
        adder.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(adder);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    println!("S0001_F01 G0079_02 DEFAULT_NATIVE returned=8 roots=0 objects=0");
}

#[test]
fn s0001_f01_g0079_02_consumed_protocol_rejects_before_transfer() {
    let (module, factory, _, _, _, _, _) =
        lower_borrowed_callable_joins_with_protocol_controls(true);
    let find = |name: &str| {
        module
            .functions
            .iter()
            .find(|(_, f)| f.name == name)
            .unwrap()
            .0
    };
    let good_entry = find("borrowed_join.adder");
    let wrong_entry = find("borrowed_join.consumed_adder");
    let wrong_factory = find("borrowed_join.make_consumed_adder");
    let consumer = find("borrowed_join.consume_adder");
    let good_protocol = module.callable_signatures.by_definition
        [module.functions[good_entry].source_def_id().unwrap()]
    .unwrap();
    let wrong_protocol = module.callable_signatures.by_definition
        [module.functions[wrong_entry].source_def_id().unwrap()]
    .unwrap();
    assert_ne!(
        module.callable_signatures.semantic(good_protocol).unwrap(),
        module.callable_signatures.semantic(wrong_protocol).unwrap()
    );
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    assert_eq!(
        legal.functions[good_entry].abi_signature,
        legal.functions[wrong_entry].abi_signature
    );
    assert_eq!(
        legal.functions[good_entry].physical_abi,
        legal.functions[wrong_entry].physical_abi
    );
    let artifact = native_jit::compile(legal).unwrap();
    let wrong = match artifact
        .create_closure(wrong_factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("wrong-protocol factory trapped: {trap:?}"),
    };
    assert_eq!(wrong.disposition(), NativeRootDisposition::OwnedRcHeap);
    let before = artifact.runtime_state();
    assert!(matches!(artifact.invoke_with_arguments(consumer, &[
        NativeArgument::ConsumedClosure(&wrong), NativeArgument::Scalar(NativeScalar::I64(3)),
    ]), Err(native_jit::NativeJitError::InvalidInvocation(ref detail)) if detail.contains("callable contract mismatch")));
    assert_eq!(artifact.runtime_state(), before);
    assert_eq!(
        wrong.invoke(&[NativeScalar::I64(3)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    drop(wrong);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    let good = match artifact
        .create_closure(factory, &[NativeScalar::I64(5)])
        .unwrap()
    {
        NativeClosureOutcome::Returned(closure) => closure,
        NativeClosureOutcome::Trapped(trap) => panic!("matching factory trapped: {trap:?}"),
    };
    assert_eq!(
        artifact
            .invoke_with_arguments(
                consumer,
                &[
                    NativeArgument::ConsumedClosure(&good),
                    NativeArgument::Scalar(NativeScalar::I64(3)),
                ]
            )
            .unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(8)])
    );
    assert!(good.invoke(&[NativeScalar::I64(3)]).is_err());
    drop(good);
    assert_eq!(artifact.runtime_state().live_roots, 0);
    assert_eq!(artifact.runtime_state().live_objects, 0);
    println!(
        "S0001_F01 G0079_02 HOST_CONTRACT rejected_before_transfer same_abi=true matching_protocol_returned=8 roots=0 objects=0"
    );
}
