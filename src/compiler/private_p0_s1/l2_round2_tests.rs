//! L2 R2 census factoring controls. Preview remains unadmitted.
use super::{executable_lir, sequence_ownership};
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;
const SCAN: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
const X1: &str = include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const FIND: &str = include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom");

fn admitted_twin(file: &SourceFile) -> crate::lir::module::LirModule {
    Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(), context(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(), limits()).unwrap()
}

#[test]
fn l2_r2r5_br1_installed_detached_reports_and_fact_corruptions() {
    use crate::compiler::closure_plan::EnvironmentStorageClass;
    use crate::lir::ownership_validator::OwnershipValidator as V;
    for text in ["fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}", FIND, X1] {
        let file = SourceFile::new(text);
        let installed = admitted_twin(&file);
        let expected = V::validate_with_report(&installed).unwrap();
        let source = installed.private_p0_s1.as_ref().unwrap();
        let mut detached = admitted_twin(&file);
        let held_source = detached.private_p0_s1.take().unwrap();
        let facts = source.detached_closure_plans_for_test(&detached).unwrap();
        assert!(!facts.occurrences().is_empty());
        let actual = V::validate_detached_private_with_report(&detached, &facts).unwrap();
        actual.validate_module_consistency(&detached).unwrap();
        assert_eq!(expected.function_count(), actual.function_count());
        for id in installed.functions.keys() { assert_eq!(expected.function(id), actual.function(id)); }
        let id = facts.occurrences().iter().map(|x| x.2).find(|id|
            facts.closure(*id).unwrap().1 == EnvironmentStorageClass::RcHeap).unwrap();
        for (fault, error) in [(0, "private closure acquisition plan missing"),
            (1, "private scalar acquisition arity changed"),
            (2, "private static context acquired a dynamic owner")] {
            let mut changed = source.detached_closure_plans_for_test(&detached).unwrap();
            V::validate_detached_private_with_report(&detached, &changed).unwrap();
            changed.corrupt_fact_for_test(id, fault);
            assert_eq!(V::validate_detached_private_with_report(&detached, &changed)
                .unwrap_err().root_cause().to_string(), error);
            assert!(detached.private_p0_s1.is_none());
        }
        drop(held_source);
    }
}

#[test]
fn l2_r2r5_br2_detached_entrance_guards() {
    use crate::lir::ownership_validator::OwnershipValidator as V;
    use crate::lir::inst::Instruction;
    let preview = preview_for_runtime_test();
    V::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    let file = SourceFile::new("fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}");
    let module = admitted_twin(&file);
    let facts = module.private_p0_s1.as_ref().unwrap().detached_closure_plans_for_test(&module).unwrap();
    assert_eq!(V::validate_detached_private_with_report(&module, &facts).unwrap_err().to_string(),
        "detached private ownership validation requires no installed private source");
    let wrong_target = executable_lir::PrivateDetachedClosurePlans::without_closures(&SelectedTarget::bootstrap_host());
    assert_ne!(wrong_target.target(), &preview.module.selected_target);
    assert_eq!(V::validate_detached_private_with_report(&preview.module, &wrong_target).unwrap_err().to_string(),
        "detached private closure target differs");
    for add in [false, true] {
        let mut preview = preview_for_runtime_test();
        V::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
        let (function, instruction, plan) = *preview.closure_plans.occurrences().iter().next().unwrap();
        let body = &mut preview.module.functions[function];
        if add {
            body.instructions.push(crate::lir::inst::InstructionData {
                operation: Instruction::MakeEnvironment { plan, captures: smallvec::smallvec![] },
                results: smallvec::smallvec![], provenance: crate::pcg::arena::SourceAnchor::Synthetic,
            });
        } else {
            body.instructions[instruction].operation = Instruction::IConst { value: 0 };
        }
        assert_eq!(V::validate_detached_private_with_report(&preview.module, &preview.closure_plans)
            .unwrap_err().to_string(), "detached private closure occurrence population differs");
        assert!(preview.module.private_p0_s1.is_none());
    }
}

#[test]
fn l2_r2r5_br3_exact_pre_execution_population() {
    use crate::lir::ownership_validator::{OwnershipValidator as V, FailureSite};
    let preview = preview_for_runtime_test();
    let report = V::validate_detached_private_with_report(&preview.module, &preview.closure_plans).unwrap();
    report.validate_module_consistency(&preview.module).unwrap();
    for (id, function) in preview.module.functions.iter() {
        let mut expected = std::collections::HashSet::new();
        for (block, body) in function.blocks.iter() {
            for &instruction in &body.instructions { assert!(expected.insert(FailureSite::Instruction { block, instruction })); }
            assert!(body.terminator.is_some());
            assert!(expected.insert(FailureSite::Terminator { block }));
        }
        let rows = report.function(id).unwrap().pre_execution_sites();
        assert_eq!(rows.len(), expected.len());
        assert_eq!(rows.iter().map(|row| row.site).collect::<std::collections::HashSet<_>>(), expected);
    }
    assert!(preview.module.private_p0_s1.is_none());
}
#[test]
fn l2_r2r6_task_targets_match_installed_and_reject_stale_call() {
    use crate::lir::inst::Instruction;
    use crate::lir::ownership_validator::OwnershipValidator as V;
    let file = SourceFile::new(FIND);
    let installed = admitted_twin(&file);
    V::validate_with_report(&installed).unwrap();
    let source = installed.private_p0_s1.as_ref().unwrap();
    let mut detached = admitted_twin(&file);
    let held_source = detached.private_p0_s1.take().unwrap();
    let facts = source.detached_closure_plans_for_test(&detached).unwrap();
    V::validate_detached_private_with_report(&detached, &facts).unwrap();
    let sites = installed.functions.iter().flat_map(|(owner, function)| {
        function.instructions.iter().filter_map(|(id, row)| match &row.operation {
            Instruction::CallIndirect { arguments, .. } if arguments.iter().any(|&v|
                crate::lir::task_loop::is_task(&installed, function, v)) => Some((owner, id)),
            _ => None,
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    assert!(!sites.is_empty());
    for &(owner, id) in &sites {
        let expected = source.task_call_targets(&installed, &installed.functions[owner], id).unwrap();
        assert!(!expected.is_empty());
        assert_eq!(facts.task_call_targets(&detached, &detached.functions[owner], id).unwrap(), Some(expected));
    }
    let (owner, id) = sites[0];
    // PrimaryMap allocates dense ids below len(); MAX is reserved by entity_impl!.
    // Pick the first unallocated, representable id, then reach both checkers.
    let unused_index = u32::try_from(detached.abi_signatures.len()).unwrap();
    assert!(unused_index < u32::MAX);
    let unused = crate::lir::ids::AbiSignatureId::from_u32(unused_index);
    assert!(detached.abi_signatures.get(unused).is_none());
    let Instruction::CallIndirect { signature, .. } = &mut detached.functions[owner].instructions[id].operation
        else { panic!("selected task call changed kind"); };
    assert_ne!(*signature, unused);
    *signature = unused;
    let expected = source.task_call_targets(&detached, &detached.functions[owner], id)
        .unwrap_err().root_cause().to_string();
    assert_eq!(expected, "private executable instruction changed");
    assert_eq!(facts.task_call_targets(&detached, &detached.functions[owner], id)
        .unwrap_err().root_cause().to_string(), expected);
    assert!(detached.private_p0_s1.is_none());
    drop(held_source);
}

#[test]
fn l2_r2r6_missing_task_transfer_keeps_escape_refusal() {
    use crate::lir::ownership_validator::OwnershipValidator as V;
    let mut preview = preview_for_runtime_test();
    V::validate_detached_private_with_report(&preview.module, &preview.closure_plans)
        .unwrap().validate_module_consistency(&preview.module).unwrap();
    assert!(preview.module.private_p0_s1.is_none());
    // The unchanged production function refuses the source-free indirect loan.
    let refusals = preview.module.functions.values().filter_map(|body|
        crate::lir::task_loop::validate_function(&preview.module, body).err())
        .map(|e| e.root_cause().to_string()).collect::<Vec<_>>();
    assert!(!refusals.is_empty());
    assert!(refusals.iter().all(|e| e == "X1 task loan escapes through an instruction"));
    preview.closure_plans.clear_task_source_for_test();
    assert_eq!(V::validate_detached_private_with_report(&preview.module, &preview.closure_plans)
        .unwrap_err().root_cause().to_string(), "X1 task loan escapes through an instruction");
    assert!(preview.module.private_p0_s1.is_none());
}

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(text: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "loom_l2_r2_{}_{}_{}.loom",
            std::process::id(),
            stamp,
            serial
        ));
        let mut file = std::fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&path)
            .unwrap();
        file.write_all(text.as_bytes()).unwrap();
        Self(path)
    }
}
impl Drop for SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(
        vec!["codex".into(), "l2".into(), "r2".into()],
        vec!["main".into()],
        vec![],
    )
    .unwrap()
}
fn limits() -> sequence_ownership::PrivateSequenceAnalysisLimits {
    sequence_ownership::PrivateSequenceAnalysisLimits {
        path_states: 16_384,
        steps: 65_536,
    }
}
#[test]
fn l2_r2_census_cores_match_admitted_methods() {
    for text in [
        "fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}",
        FIND,
        X1,
    ] {
        let file = SourceFile::new(text);
        let module = Linker::new()
            .link_p0_s1_executable_lir_for_target(
                file.0.to_str().unwrap(),
                context(),
                SelectedTarget::bootstrap_host()
                    .with_private_p0_s1_runtime()
                    .unwrap(),
                limits(),
            )
            .unwrap();
        let source = module.private_p0_s1.as_ref().unwrap();
        // Frozen R1 function bodies are the comparison oracle, not another
        // invocation of the newly factored core. Every emitted function and a
        // missing-function error are covered.
        for id in module.functions.keys() {
            source.compare_census_to_r1_for_test(id);
        }
        source
            .compare_census_to_r1_for_test(crate::lir::ids::LirFunctionId::from_u32(u32::MAX - 1));
    }
    let file = SourceFile::new(SCAN);
    let source = Linker::new()
        .link_p0_s1_transport_for_target(
            file.0.to_str().unwrap(),
            context(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap();
    let preview = executable_lir::scan_requirements(&source, limits()).unwrap();
    let module = preview.module_for_census_test(&source, limits()).unwrap();
    assert!(module.private_p0_s1.is_none());
    let initializer = module.entry_point.unwrap();
    let (_, initial_bound, initial_plans) = preview
        .census_for_runtime_test(&source, limits(), initializer)
        .unwrap();
    assert!(!initial_bound.requires_prepared_s2);
    assert!(initial_plans.is_none());
    let entry = preview.entry_for_runtime_test(&source, limits()).unwrap();
    assert_ne!(entry, initializer);
    let (slots, bound, plans) = preview
        .census_for_runtime_test(&source, limits(), entry)
        .unwrap();
    assert!(bound.requires_prepared_s2);
    let plans = plans.expect("the source carries a SCAN loop");
    assert_eq!(plans.len(), bound.environments);
    assert!(plans.iter().all(|id| (id.as_u32() as usize) < slots));
    assert!(bound.capture_values >= bound.environments);
    let mut changed = executable_lir::scan_requirements(&source, limits()).unwrap();
    changed.validate(&source, limits()).unwrap();
    executable_lir::corrupt_scan_requirements_for_test(
        &mut changed,
        executable_lir::L2PhysicalFault::CriticalOrder(0),
    );
    let error = changed
        .census_for_runtime_test(&source, limits(), entry)
        .unwrap_err();
    assert_eq!(error.to_string(), "SCAN critical physical schedule differs");
}

/// Scoped borrowed preview for the independent pool component controls. This
/// is not the design's still-pending owned runtime-row bridge.
pub(crate) fn with_preview_for_runtime_test<T>(
    visit: impl FnOnce(&crate::lir::module::LirModule) -> T,
) -> T {
    let file = SourceFile::new(SCAN);
    let source = Linker::new()
        .link_p0_s1_transport_for_target(
            file.0.to_str().unwrap(),
            context(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap();
    let preview = executable_lir::scan_requirements(&source, limits()).unwrap();
    visit(preview.module_for_census_test(&source, limits()).unwrap())
}
/// Consume the revalidated preview. The returned LIR owns its data and retains
/// no installed private source authority; no whole-module Clone is required.
pub(crate) fn preview_for_runtime_test() -> executable_lir::PrivateScanRuntimePreview {
    let file = SourceFile::new(SCAN);
    let source = Linker::new()
        .link_p0_s1_transport_for_target(
            file.0.to_str().unwrap(),
            context(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap();
    let preview = executable_lir::scan_requirements(&source, limits()).unwrap();
    preview
        .into_runtime_preview_for_test(&source, limits())
        .unwrap()
}

#[test]
fn l2_r2_runtime_rows_match_physical_slots() {
    let file = SourceFile::new(SCAN);
    let source = Linker::new()
        .link_p0_s1_transport_for_target(
            file.0.to_str().unwrap(),
            context(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap();
    let mut preview = executable_lir::scan_requirements(&source, limits()).unwrap();
    preview.assert_runtime_rows_match_plan_for_test(&source, limits());
    let rows = preview.scan_runtime_rows(&source, limits()).unwrap();
    assert_eq!(rows.len(), 1);
    executable_lir::corrupt_scan_requirements_for_test(
        &mut preview,
        executable_lir::L2PhysicalFault::CriticalOrder(0),
    );
    assert_eq!(
        preview
            .scan_runtime_rows(&source, limits())
            .unwrap_err()
            .to_string(),
        "SCAN critical physical schedule differs"
    );
    for text in [
        "fn{main,{n},p0_field{{37,p0_drop{p0_zero{n}}},0}}",
        FIND,
        X1,
    ] {
        let file = SourceFile::new(text);
        let module = Linker::new()
            .link_p0_s1_executable_lir_for_target(
                file.0.to_str().unwrap(),
                context(),
                SelectedTarget::bootstrap_host()
                    .with_private_p0_s1_runtime()
                    .unwrap(),
                limits(),
            )
            .unwrap();
        assert!(
            module
                .private_p0_s1
                .as_ref()
                .unwrap()
                .scan_runtime_rows(&module)
                .unwrap()
                .is_empty()
        );
    }
}

#[test]
fn l2_r2_preview_bridge_has_no_source_authority() {
    let preview = preview_for_runtime_test();
    assert!(preview.module.private_p0_s1.is_none());
    assert_eq!(preview.rows.len(), 1);
    assert!(preview.module.functions.get(preview.entry).is_some());
    assert!(
        preview
            .module
            .functions
            .get(preview.rows[0].function)
            .is_some()
    );
    assert_eq!(
        crate::lir::validator::LirValidator::validate_with_report(&preview.module)
            .unwrap_err()
            .to_string(),
        "private executable source authority is missing or detached"
    );
}

#[test]
fn l2_r2_integrated_scan_refusals_remain() {
    let file = SourceFile::new(SCAN);
    let source = Linker::new()
        .link_p0_s1_transport_for_target(
            file.0.to_str().unwrap(),
            context(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap();
    let preview = executable_lir::scan_requirements(&source, limits()).unwrap();
    preview.validate(&source, limits()).unwrap();
    super::scan_preparation::require_realized(source.transport()).unwrap();
    sequence_ownership::PrivateSequenceOwnershipProgram::analyze(source, limits()).unwrap();
    let file = SourceFile::new(&super::l2_round3_tests::two_calls(true));
    let source = Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(), context(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap()).unwrap();
    let expected = "SCAN preparation/commit HELD: wider SCAN population (more than one single-leg candidate) is not admitted";
    assert_eq!(
        super::scan_preparation::require_realized(source.transport())
            .unwrap_err()
            .to_string(),
        expected
    );
    assert_eq!(
        sequence_ownership::PrivateSequenceOwnershipProgram::analyze(source, limits())
            .err()
            .unwrap()
            .to_string(),
        expected
    );
    // The single leg is admitted here; this wider-population source retains
    // the source refusal. Native route refusal has its own R3 parent.
}

/// L2F-07 same-file bridge (D1 condition 4): the family C parent in
/// `lir/interpreter/scan_owner_tests.rs` asserts these live source refusals of
/// a genuine wider SCAN population next to C1-C4. Refusal texts only; no source
/// token, admitted SCAN owner or bypass is issued. component test; not L2
/// working; not R3 acceptance.
pub(crate) fn integrated_scan_refusals_for_test() -> [String; 2] {
    let file = SourceFile::new(&super::l2_round3_tests::two_calls(true));
    let source = Linker::new()
        .link_p0_s1_transport_for_target(
            file.0.to_str().unwrap(),
            context(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
        )
        .unwrap();
    let realized = super::scan_preparation::require_realized(source.transport())
        .unwrap_err()
        .to_string();
    let analyzed = sequence_ownership::PrivateSequenceOwnershipProgram::analyze(source, limits())
        .err()
        .unwrap()
        .to_string();
    [realized, analyzed]
}

/// D1(b) observation bridge: source-only negative shapes, never authority.
pub(crate) fn family_c_r3_source_refusals_for_test() -> Vec<(&'static str, String, String)> {
    use super::scan_preparation;
    const SCAN: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");
    fn transport(text: &str) -> super::transport::PrivateTransportProgram {
        let file = SourceFile::new(text);
        Linker::new()
            .link_p0_s1_transport_for_target(
                file.0.to_str().unwrap(),
                context(),
                SelectedTarget::bootstrap_host()
                    .with_private_p0_s1_runtime()
                    .unwrap(),
            )
            .unwrap()
    }
    use super::transport::{
        PrivateOperation as O, PrivateTerminator as T, PrivateValueId as V,
        PrivateValueOrigin as Origin,
    };
    fn append(
        f: &mut super::transport::PrivateFunction,
        operation: O,
        inputs: Vec<V>,
        sample: V,
    ) -> V {
        let id = f.instructions.len() as u32;
        let value = V(f.values.len() as u32);
        let mut data = f.values[sample.0 as usize].clone();
        data.origin = Origin::Instruction(id);
        f.values.push(data);
        let node = f.instructions[0].node;
        f.instructions.push(super::transport::PrivateInstruction {
            node,
            operation,
            inputs,
            result: value,
        });
        f.blocks[0].instructions.push(id);
        value
    }
    let owned = transport(SCAN);
    let raw = owned.transport();
    let leg = scan_preparation::scan_single_leg_site(raw)
        .unwrap()
        .unwrap();
    let mut observations = Vec::new();
    let mut check = |raw: &super::transport::PrivateTransport, clause: &'static str| {
        let error = scan_preparation::require_realized(raw).unwrap_err();
        observations.push((clause, error.to_string(), error.root_cause().to_string()));
    };
    let twice = transport(&super::l2_round3_tests::two_calls(false));
    check(twice.transport(), "SL1 sites");
    assert_eq!(
        sequence_ownership::PrivateSequenceOwnershipProgram::analyze(twice, limits())
            .err()
            .unwrap()
            .root_cause()
            .to_string(),
        "SL1 sites"
    );
    // AD3c (R8): the call and its application in a non-entry loop header's region.
    let mut c = raw.clone();
    let main = c.functions.get_mut(&leg.caller).unwrap();
    assert_eq!(main.blocks.len(), 1);
    let entry = main.entry;
    let mut record = main.values[entry.0 as usize].clone();
    record.origin = Origin::Join(1);
    let header = V(main.values.len() as u32);
    main.values.push(record);
    let mut body = main.blocks[0].clone();
    body.parameter = Some(header);
    body.terminator = Some(T::Jump {
        target: 1,
        value: header,
    });
    main.blocks[0].instructions.clear();
    main.blocks[0].terminator = Some(T::Jump {
        target: 1,
        value: entry,
    });
    main.blocks.push(body);
    check(&c, "SL5 loop");
    // AD3e: a projection of the exact one-field product preserves its target.
    let mut c = raw.clone();
    let main = c.functions.get_mut(&leg.caller).unwrap();
    let callee = main.instructions[leg.application as usize].result;
    let product = append(main, O::Product, vec![callee], callee);
    let projection = append(main, O::LogicalField(0), vec![product], callee);
    main.instructions[leg.call as usize].inputs[0] = projection;
    let before = main.blocks[0].instructions.len() - 2;
    let final_ids = main.blocks[0].instructions.split_off(before);
    let position = main.blocks[0]
        .instructions
        .iter()
        .position(|id| *id == leg.call)
        .unwrap();
    main.blocks[0]
        .instructions
        .splice(position..position, final_ids);
    check(&c, "SL2 form");
    // AD3f: one new static supply in report, keeping every SCAN row unchanged.
    let report = *raw
        .functions
        .keys()
        .find(|id| {
            **id != leg.scan
                && **id != leg.caller
                && raw.functions[id]
                    .instructions
                    .iter()
                    .any(|r| matches!(r.operation, O::Store { .. }))
        })
        .unwrap();
    let mut c = raw.clone();
    let f = c.functions.get_mut(&report).unwrap();
    append(
        f,
        O::StaticReference {
            definition: leg.scan,
            contract: raw.functions[&leg.scan].contract.canonical.clone(),
        },
        vec![],
        f.entry,
    );
    check(&c, "SL3 supply");
    for extra_application in [true, false] {
        let mut c = raw.clone();
        let f = c.functions.get_mut(&leg.caller).unwrap();
        let applied = f.instructions[leg.application as usize].clone();
        if extra_application {
            append(f, applied.operation, applied.inputs, applied.result);
        } else {
            append(f, O::Product, vec![applied.result], applied.result);
        }
        check(&c, "SL4 application");
    }
    // AD3i: call the existing closure of main from its own initializer once.
    let init=*raw.functions.keys().find(|id|raw.functions[id].instructions.iter().any(|r|matches!(r.operation,O::MakeClosure{closure} if raw.closures[closure as usize].helper==leg.caller))).unwrap();
    let mut c = raw.clone();
    let f = c.functions.get_mut(&init).unwrap();
    let callable = f
        .instructions
        .iter()
        .find(|r| matches!(r.operation, O::MakeClosure { .. }))
        .unwrap()
        .result;
    let value = append(f, O::Constant(4), vec![], f.entry);
    f.values[value.0 as usize].semantic = super::semantic::SemanticType::I64;
    let call = O::Call {
        origin: super::transport::PrivateCallOrigin::Direct {
            logical_arguments: 1,
        },
        stage_argument_count: 1,
        protocols: vec![raw.callables[&leg.caller].signature.clone()],
        static_target: None,
    };
    append(f, call, vec![callable, value], value);
    check(&c, "SL6 entry");
    observations
}
