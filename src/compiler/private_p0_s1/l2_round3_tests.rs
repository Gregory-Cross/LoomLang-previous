//! L2 R3's first control: the actual module, linked through source admission.
use super::{scan_preparation, sequence_ownership};
use crate::compiler::closure_plan::EnvironmentStorageClass;
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::{FunctionOrigin, ValueOwnership};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::provenance::{BorrowOrigin, BorrowRoot, CleanupAction, OwnershipAtomOrigin};
use crate::lir::types::{BorrowSource, LirType, ParameterOwnership};
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const SCAN: &str = include_str!("../../../tests/fixtures/loops/LF_SCAN_T_R3_DRAFT.loom");

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(text: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let serial = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("loom_l2_r3_{}_{}_{}.loom", std::process::id(), stamp, serial));
        let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&path).unwrap();
        file.write_all(text.as_bytes()).unwrap();
        Self(path)
    }
}
impl Drop for SourceFile {
    fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); }
}
fn context() -> SourceCompilationIdentityContextV1 {
    SourceCompilationIdentityContextV1::new(vec!["codex".into(), "l2".into(), "r3".into()],
        vec!["main".into()], vec![]).unwrap()
}
fn limits() -> sequence_ownership::PrivateSequenceAnalysisLimits {
    sequence_ownership::PrivateSequenceAnalysisLimits { path_states: 16_384, steps: 65_536 }
}

// AD5's actual one-block main. A changed instruction/terminator population is
// a census stop, not permission for a partial use census.
fn main_uses(main: &crate::lir::function::LirFunction, value: crate::lir::ids::ValueId) -> usize {
    let mut count = 0;
    for row in main.instructions.values() {
        match &row.operation {
            Instruction::CallStatic { args, .. } => count += args.iter().filter(|v| **v == value).count(),
            Instruction::CallIndirect { callee, arguments, .. } => {
                count += usize::from(*callee == value);
                count += arguments.iter().filter(|v| **v == value).count();
            }
            Instruction::BorrowProjection { value: v } | Instruction::Release { value: v } => count += usize::from(*v == value),
            Instruction::P0S2 { operands, .. } => count += operands.iter().filter(|v| **v == value).count(),
            Instruction::P0S1 { input, .. } => count += usize::from(*input == value),
            Instruction::IConst { .. } => {}
            other => panic!("AD5 main population changed: {other:?}"),
        }
    }
    for block in main.blocks.values() {
        match &block.terminator.as_ref().unwrap().operation {
            Terminator::Return { values } => count += values.iter().filter(|v| **v == value).count(),
            other => panic!("AD5 main terminator changed: {other:?}"),
        }
    }
    count
}

#[test]
fn l2_r3_admitted_module_census_matches_the_design() {
    let file = SourceFile::new(SCAN);
    let target = SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    let raw = Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(), context(), target.clone()).unwrap();
    let transport = raw.transport();
    let sites = sequence_ownership::call_site_targets(transport).unwrap();
    let leg = scan_preparation::scan_single_leg_site(transport).unwrap().unwrap();
    let region = sequence_ownership::loop_region_blocks(&transport.functions[&leg.caller]).unwrap();
    let raw_census = serde_json::json!({
        "site": format!("{leg:?}"),
        "call_sites": sites.iter().map(|(key, targets)| serde_json::json!({
            "key": format!("{key:?}"), "targets": format!("{targets:?}")
        })).collect::<Vec<_>>(),
        "caller_loop_region": format!("{region:?}"),
        "functions": transport.functions.iter().map(|(id, f)| serde_json::json!({
            "id": format!("{id:?}"), "kind": format!("{:?}", f.contract.kind),
            "instructions": f.instructions.iter().enumerate().map(|(i, row)| serde_json::json!({
                "ordinal": i, "operation": format!("{:?}",row.operation),
                "inputs": format!("{:?}",row.inputs), "result": format!("{:?}",row.result)
            })).collect::<Vec<_>>()
        })).collect::<Vec<_>>(),
        "closures": transport.closures.iter().map(|c| serde_json::json!({
            "helper": format!("{:?}",c.helper), "captures": c.captures.len()
        })).collect::<Vec<_>>()
    });
    println!("R3_RAW_CENSUS={raw_census}");
    let module = Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(), context(), target, limits()).unwrap();
    let source = module.private_p0_s1.as_ref().unwrap();
    let (main_id, main) = module.functions.iter().find(|(_, f)|
        matches!(f.origin, FunctionOrigin::PrivateP0S1(origin) if origin.definition() == leg.caller)).unwrap();
    let plans = source.prepared_loop_capture_plans(main_id).unwrap().unwrap();
    let census = serde_json::json!({
        "function_count": module.functions.len(), "closure_count": source.closures().count(),
        "caller": format!("{main_id:?}"), "prepared_plans": format!("{plans:?}"),
        "functions": module.functions.iter().map(|(id, f)| serde_json::json!({
            "id": format!("{id:?}"), "origin": format!("{:?}",f.origin),
            "instructions": f.instructions.iter().map(|(i,row)| serde_json::json!({
                "id": format!("{i:?}"), "operation": format!("{:?}",row.operation),
                "results": format!("{:?}",row.results)
            })).collect::<Vec<_>>(),
            "blocks": f.blocks.iter().map(|(b,row)| serde_json::json!({
                "id": format!("{b:?}"), "instructions": format!("{:?}",row.instructions),
                "terminator": format!("{:?}",row.terminator.as_ref().map(|t| &t.operation))
            })).collect::<Vec<_>>()
        })).collect::<Vec<_>>(),
        "closures": source.closures().map(|c| serde_json::json!({
            "function": format!("{:?}",c.function), "owner": format!("{:?}",c.owner),
            "helper": format!("{:?}",c.helper), "site": format!("{:?}",c.site),
            "layout": format!("{:?}",module.closure_planning.layouts[c.layout]),
            "storage": format!("{:?}",c.storage), "scalar_captures": c.scalar_representations.len()
        })).collect::<Vec<_>>()
    });
    println!("R3_MODULE_CENSUS={census}");
    let metadata = serde_json::json!({
        "functions": module.functions.iter().map(|(id, f)| serde_json::json!({
            "id": format!("{id:?}"), "values_count": f.values.len(),
            "atoms_count": f.ownership_provenance.atoms.len(),
            "regions_count": f.ownership_provenance.regions.len(),
            "bundles_count": f.ownership_provenance.bundles.len(),
            "values": f.values.iter().map(|(id,v)| serde_json::json!({
                "id": format!("{id:?}"), "type": format!("{:?}",v.lir_type),
                "representation": format!("{:?}",v.representation),
                "ownership": format!("{:?}",v.ownership), "atom": format!("{:?}",v.ownership_atom),
                "definition": format!("{:?}",v.definition)
            })).collect::<Vec<_>>(),
            "provenance": format!("{:#?}",f.ownership_provenance),
        })).collect::<Vec<_>>(),
        "signatures": format!("{:#?}",module.abi_signatures),
        "managed_environment": format!("{:?}",module.representations.builtins.managed_environment),
        "borrowed_environment": format!("{:?}",module.representations.builtins.borrowed_environment),
    });
    println!("R3_METADATA_CENSUS={metadata}");

    assert_eq!(sites.len(), 4);
    assert!(sites.keys().all(|(owner, _)| *owner == leg.caller));
    assert!(region.is_empty());
    assert_eq!(module.functions.len(), 6);
    assert_eq!(source.closures().count(), 3);
    assert_eq!(plans.len(), 2);
    for c in source.closures() {
        assert_eq!(c.storage, EnvironmentStorageClass::RcHeap);
        assert!(c.scalar_representations.is_empty());
        let layout = &module.closure_planning.layouts[c.layout];
        assert!(layout.fields.is_empty());
        assert_eq!((layout.payload_size, layout.payload_alignment), (0,1));
    }
    let calls = main.instructions.values().filter_map(|row| match &row.operation {
        Instruction::CallStatic { function, args } => Some((*function, args, &row.results)),
        _ => None,
    }).collect::<Vec<_>>();
    assert_eq!(calls.len(), 2);
    assert_ne!(calls[0].0, calls[1].0);
    assert_eq!(main.instructions.values().filter(|row| matches!(row.operation,Instruction::CallIndirect { .. })).count(), 2);
    assert_eq!(main.instructions.values().filter(|row| matches!(row.operation,Instruction::Release { .. })).count(), 2);
    assert_eq!(main.blocks.len(), 1);
    assert!(matches!(main.blocks.values().next().unwrap().terminator.as_ref().unwrap().operation, Terminator::Return { .. }));
    assert_eq!(module.functions.values().flat_map(|f| f.instructions.values())
        .filter(|i| matches!(i.operation,Instruction::BorrowProjection { .. })).count(),2,"AD5-R7a module");
    assert_eq!(main.instructions.values().filter(|i| matches!(i.operation,Instruction::BorrowProjection { .. })).count(),2,"AD5-R7a main");
    let mut projection_atoms = Vec::new();
    let mut environment_atoms = Vec::new();
    let mut indirect_positions = Vec::new();
    let block = main.blocks.values().next().unwrap();
    for (initializer, args, returned) in &calls {
        assert!(args.is_empty());
        assert_eq!(returned.len(), 2);
        let projections = main.instructions.iter().filter(|(_,row)| matches!(row.operation,
            Instruction::BorrowProjection { value } if value == returned[1])).collect::<Vec<_>>();
        assert_eq!(projections.len(),1,"AD5 K11-A2");
        let (projection_id,projection) = projections[0];
        assert_eq!(projection.results.len(),1);
        let b = projection.results[0];
        let indirects = main.instructions.iter().filter_map(|(id,row)| match &row.operation {
            Instruction::CallIndirect { callee, arguments, signature } if *callee == returned[0] => Some((id,arguments,*signature)),
            _ => None,
        }).collect::<Vec<_>>();
        assert_eq!(indirects.len(),1,"AD5 K11-A1");
        let (call_id,arguments,signature) = indirects[0];
        assert_eq!(arguments.first(),Some(&b),"AD5 K11-A2 argument");
        let position = |id| block.instructions.iter().position(|i| *i==id).unwrap();
        assert!(position(projection_id)<position(call_id),"AD5 K11-A2 order");
        indirect_positions.push(position(call_id));
        assert_eq!(main_uses(main,b),1,"AD5-R7b projection");
        assert_eq!(main_uses(main,returned[1]),2,"AD5-R7b environment");
        let borrowed = &main.values[b];
        let owned = &main.values[returned[1]];
        assert_eq!(borrowed.lir_type,LirType::EnvironmentRef,"AD5-R7c borrowed type");
        assert_eq!(borrowed.ownership,ValueOwnership::Borrowed { source: BorrowSource::Projection },"AD5-R7c borrowed ownership");
        let b_atom = borrowed.ownership_atom.unwrap();
        let e_atom = owned.ownership_atom.unwrap();
        projection_atoms.push(b_atom);
        environment_atoms.push(e_atom);
        let region = match main.ownership_provenance.atoms[b_atom].origin {
            OwnershipAtomOrigin::Borrowed { region } => region,
            other => panic!("AD5-R7c borrowed atom: {other:?}"),
        };
        let region = &main.ownership_provenance.regions[region];
        assert_eq!(region.root,BorrowRoot::OwnedAtom(e_atom),"AD5-R7c root");
        assert!(region.parent.is_none(),"AD5-R7c parent");
        let bundle = match region.origin {
            BorrowOrigin::Projection { source, component: 0 } => &main.ownership_provenance.bundles[source],
            other => panic!("AD5-R7c origin: {other:?}"),
        };
        assert_eq!(bundle.values.as_slice(), &[returned[1]],"AD5-R7c bundle values");
        assert_eq!(bundle.representation,owned.representation,"AD5-R7c bundle representation");
        assert_eq!(bundle.ownership_atom.expand(),Some(e_atom),"AD5-R7c bundle atom");
        assert_eq!(owned.lir_type,LirType::EnvironmentRef,"AD5-R7c owner type");
        assert!(matches!(owned.ownership,ValueOwnership::Owned { .. }),"AD5-R7c owner");
        assert!(matches!(main.ownership_provenance.atoms[e_atom].origin,OwnershipAtomOrigin::Owned { .. }),"AD5-R7c owner atom");
        assert_eq!(owned.representation,module.representations.builtins.managed_environment,"AD5-R7c owner representation");
        let parameter = &module.abi_signatures[signature].params[0];
        assert_eq!(borrowed.representation,parameter.representation,"AD5-R7c parameter representation");
        assert_eq!(parameter.representation,module.representations.builtins.borrowed_environment,"AD5-R7c borrowed representation");
        assert_eq!(parameter.ownership,ParameterOwnership::Borrowed,"AD5-R7c parameter ownership");
        assert_ne!(owned.representation,borrowed.representation,"AD5-R7c distinct representations");
        assert_eq!(main.instructions.values().filter(|row| matches!(row.operation,
            Instruction::Release { value } if value == returned[1])).count(), 1);
        let f = &module.functions[*initializer];
        assert_eq!(f.instructions.len(), 2);
        let mut rows = f.instructions.values();
        let code = rows.next().unwrap();
        let env = rows.next().unwrap();
        assert!(matches!(code.operation, Instruction::FunctionRef { .. }));
        assert!(matches!(&env.operation, Instruction::MakeEnvironment { captures, .. } if captures.as_slice() == code.results.as_slice()));
        let expected = [code.results[0], env.results[0]];
        assert!(matches!(&f.blocks.values().next().unwrap().terminator.as_ref().unwrap().operation,
            Terminator::Return { values } if values.as_slice() == expected));
        assert!(!matches!(f.values[code.results[0]].ownership,ValueOwnership::Owned { .. }),"AD5-R7f code");
        assert!(matches!(f.values[env.results[0]].ownership,ValueOwnership::Owned { .. }),"AD5-R7f env");
    }
    let releases = block.instructions.iter().enumerate().filter_map(|(pos,id)| match main.instructions[*id].operation {
        Instruction::Release { value } => Some((pos,value)), _=>None,
    }).collect::<Vec<_>>();
    assert_eq!(releases.iter().map(|r| r.1).collect::<Vec<_>>(), vec![calls[1].2[1], calls[0].2[1]],"AD5-R7d order");
    assert!(releases.iter().all(|r| indirect_positions.iter().all(|p| *p<r.0)),"AD5-R7d after calls");
    let ownership = crate::lir::validator::LirValidator::validate_with_report(&module).unwrap();
    let report = ownership.function(main_id).unwrap();
    let cleanup_census = serde_json::json!({
        "function": format!("{main_id:?}"),
        "stored_cleanup_plans": main.ownership_provenance.cleanup_plans.entries.len(),
        "pre_execution": report.pre_execution_sites().iter().map(|row| serde_json::json!({
            "site": format!("{:?}",row.site), "actions": format!("{:?}",row.actions)
        })).collect::<Vec<_>>(),
        "failure": report.failure_sites().iter().map(|row| serde_json::json!({
            "site": format!("{:?}",row.site()), "actions": format!("{:?}",row.actions())
        })).collect::<Vec<_>>(),
    });
    println!("R3_CLEANUP_CENSUS={cleanup_census}");
    let cleanup_rows = report.pre_execution_sites().iter().map(|r| r.actions.as_slice())
        .chain(report.failure_sites().iter().map(|r| r.actions()));
    let mut observed_environment_actions = 0;
    for actions in cleanup_rows {
        let mut environments = 0;
        for action in actions {
            if let CleanupAction::ReleaseAtom(atom) = action {
                assert!(matches!(main.ownership_provenance.atoms[*atom].origin,OwnershipAtomOrigin::Owned { .. }),"AD5-R7e owned origin");
                assert!(!projection_atoms.contains(atom),"AD5-R7e no borrowed atom");
                environments += usize::from(environment_atoms.contains(atom));
            }
        }
        assert!(environments <= 2,"AD5-R7e environment bound");
        observed_environment_actions += environments;
    }
    assert!(observed_environment_actions > 0,"AD5-R7e must observe actual environment cleanup obligations");
    let (scan_id,_) = module.functions.iter().find(|(_,f)| matches!(f.origin,
        FunctionOrigin::PrivateP0S1(origin) if origin.definition()==leg.scan)).unwrap();
    assert_eq!(module.functions.iter().max_by_key(|(_,f)|f.values.len()).unwrap().0,scan_id,"AD5-R7g values maximum");
    assert_eq!(module.functions.iter().max_by_key(|(_,f)|f.ownership_provenance.atoms.len()).unwrap().0,scan_id,"AD5-R7g atoms maximum");
    assert_eq!(transport.functions.values().flat_map(|f| &f.instructions).filter(|row|
        matches!(row.operation, super::transport::PrivateOperation::MakeClosure { closure }
            if transport.closures[closure as usize].helper == leg.scan)).count(), 1);
    assert!(!transport.functions.values().flat_map(|f| &f.instructions).any(|row|
        matches!(row.operation, super::transport::PrivateOperation::StaticReference { .. })));
}


fn transport(text:&str)->super::transport::PrivateTransportProgram {
    let file=SourceFile::new(text);
    Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(),context(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap()).unwrap()
}
fn linked(text:&str)->anyhow::Result<crate::lir::module::LirModule> {
    let file=SourceFile::new(text);
    Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(),context(),
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),limits())
}
const SINGLE_LEG:&str="SCAN preparation/commit HELD: SCAN is admitted only as one direct call outside every loop (single leg)";
const WIDER:&str="SCAN preparation/commit HELD: wider SCAN population (more than one single-leg candidate) is not admitted";
#[test]
fn l2_r3_single_leg_scan_is_admitted() {
    let raw=transport(SCAN);scan_preparation::require_realized(raw.transport()).unwrap();
    sequence_ownership::PrivateSequenceOwnershipProgram::analyze(raw,limits()).unwrap();
    let module=linked(SCAN).unwrap();let source=module.private_p0_s1.as_ref().unwrap();
    source.validate_module_structure(&module).unwrap();
    crate::lir::validator::LirValidator::validate_with_report(&module).unwrap();
    crate::lir::interpreter::Interpreter::validate_with_limits(&module,crate::lir::interpreter::InterpreterLimits {max_steps:10_000,max_call_depth:2}).unwrap();
    assert_eq!(source.scan_runtime_rows(&module).unwrap().len(),1);
    assert_eq!(source.scan_held_obligations(&module.selected_target).unwrap().len(),10);
}
pub(super) fn two_calls(wider:bool)->String {
    let mut lines=SCAN.lines().map(str::to_owned).collect::<Vec<_>>();
    let body=lines[0].strip_prefix("fn{main,{n},").unwrap().strip_suffix('}').unwrap();
    let other=if wider {body.replace("scan{","scan2{")}else{body.to_owned()};
    lines[0]=format!("fn{{main,{{n}},if{{eq{{n,0}},{body},{other}}}}}");
    if wider {lines.push(lines[1].replace("scan,","scan2,").replace("scan{","scan2{"));}
    lines.join("\n")
}
#[test]
fn l2_r3_wider_scan_population_stays_held() {
    scan_preparation::require_realized(transport(SCAN).transport()).unwrap();
    let text=two_calls(true);let raw=transport(&text);
    assert_eq!(raw.transport().scan_preparations.len(),2);
    assert_eq!(scan_preparation::require_realized(raw.transport()).unwrap_err().to_string(),WIDER);
    assert_eq!(sequence_ownership::PrivateSequenceOwnershipProgram::analyze(raw,limits()).err().unwrap().to_string(),WIDER);
    assert_eq!(linked(&text).err().unwrap().to_string(),WIDER);
}
#[test]
fn l2_r3_second_call_occurrence_stays_held() {
    use super::transport::{PrivateOperation as O,PrivateTerminator as T,PrivateValueId as V,PrivateValueOrigin as Origin};
    fn append(f:&mut super::transport::PrivateFunction,operation:O,inputs:Vec<V>,sample:V)->V {
        let id=f.instructions.len() as u32;let value=V(f.values.len() as u32);
        let mut data=f.values[sample.0 as usize].clone();data.origin=Origin::Instruction(id);f.values.push(data);
        let node=f.instructions[0].node;
        f.instructions.push(super::transport::PrivateInstruction{node,operation,inputs,result:value});
        f.blocks[0].instructions.push(id);value
    }
    let owned=transport(SCAN);let raw=owned.transport();let leg=scan_preparation::scan_single_leg_site(raw).unwrap().unwrap();
    let check=|raw:&super::transport::PrivateTransport,clause:&str| {
        let error=scan_preparation::require_realized(raw).unwrap_err();
        assert_eq!(error.to_string(),SINGLE_LEG);assert_eq!(error.root_cause().to_string(),clause);
        println!("R3_SINGLE_LEG_REFUSAL {clause}");
    };
    let twice=transport(&two_calls(false));check(twice.transport(),"SL1 sites");
    assert_eq!(sequence_ownership::PrivateSequenceOwnershipProgram::analyze(twice,limits()).err().unwrap().root_cause().to_string(),"SL1 sites");
    // AD3c (R8): the call and its application in a non-entry loop header's region.
    let mut c=raw.clone();let main=c.functions.get_mut(&leg.caller).unwrap();
    assert_eq!(main.blocks.len(),1);
    let entry=main.entry;
    let mut record=main.values[entry.0 as usize].clone();record.origin=Origin::Join(1);
    let header=V(main.values.len() as u32);main.values.push(record);
    let mut body=main.blocks[0].clone();
    body.parameter=Some(header);body.terminator=Some(T::Jump{target:1,value:header});
    main.blocks[0].instructions.clear();main.blocks[0].terminator=Some(T::Jump{target:1,value:entry});
    main.blocks.push(body);
    check(&c,"SL5 loop");
    // AD3e: a projection of the exact one-field product preserves its target.
    let mut c=raw.clone();let main=c.functions.get_mut(&leg.caller).unwrap();
    let callee=main.instructions[leg.application as usize].result;
    let product=append(main,O::Product,vec![callee],callee);
    let projection=append(main,O::LogicalField(0),vec![product],callee);
    main.instructions[leg.call as usize].inputs[0]=projection;
    let before=main.blocks[0].instructions.len()-2;let final_ids=main.blocks[0].instructions.split_off(before);
    let position=main.blocks[0].instructions.iter().position(|id|*id==leg.call).unwrap();
    main.blocks[0].instructions.splice(position..position,final_ids);
    check(&c,"SL2 form");
    // AD3f: one new static supply in report, keeping every SCAN row unchanged.
    let report=*raw.functions.keys().find(|id|**id!=leg.scan && **id!=leg.caller && raw.functions[id].instructions.iter().any(|r|matches!(r.operation,O::Store{..}))).unwrap();
    let mut c=raw.clone();let f=c.functions.get_mut(&report).unwrap();
    append(f,O::StaticReference{definition:leg.scan,contract:raw.functions[&leg.scan].contract.canonical.clone()},vec![],f.entry);check(&c,"SL3 supply");
    for extra_application in [true,false] {
        let mut c=raw.clone();let f=c.functions.get_mut(&leg.caller).unwrap();let applied=f.instructions[leg.application as usize].clone();
        if extra_application {append(f,applied.operation,applied.inputs,applied.result);}
        else {append(f,O::Product,vec![applied.result],applied.result);}
        check(&c,"SL4 application");
    }
    // AD3i: call the existing closure of main from its own initializer once.
    let init=*raw.functions.keys().find(|id|raw.functions[id].instructions.iter().any(|r|matches!(r.operation,O::MakeClosure{closure} if raw.closures[closure as usize].helper==leg.caller))).unwrap();
    let mut c=raw.clone();let f=c.functions.get_mut(&init).unwrap();
    let callable=f.instructions.iter().find(|r|matches!(r.operation,O::MakeClosure{..})).unwrap().result;
    let value=append(f,O::Constant(4),vec![],f.entry);
    f.values[value.0 as usize].semantic=super::semantic::SemanticType::I64;
    let call=O::Call {origin:super::transport::PrivateCallOrigin::Direct{logical_arguments:1},stage_argument_count:1,protocols:vec![raw.callables[&leg.caller].signature.clone()],static_target:None};
    append(f,call,vec![callable,value],value);check(&c,"SL6 entry");
}


const COMB:&str=include_str!("../../../tests/fixtures/demo1/COMB_FINDER_X1.loom");
const NATIVE_BASELINE:&str=include_str!("../../../tests/fixtures/demo1/COMB_FINDER_F2.loom");
#[test]
fn l2_r3_structure_check_and_route_refusal_split() {
    let module=linked(COMB).unwrap();let source=module.private_p0_s1.as_ref().unwrap();
    source.validate_module_structure(&module).unwrap();source.validate_module(&module).unwrap();
    let module=linked(SCAN).unwrap();let source=module.private_p0_s1.as_ref().unwrap();
    source.validate_module_structure(&module).unwrap();
    assert_eq!(source.validate_module(&module).unwrap_err().to_string(),"SCAN preparation/commit HELD: native and backend routes are not admitted");
}
#[test]
fn l2_r3_native_routes_refuse_the_admitted_scan_module() {
    use crate::compiler::storage_legalizer::{legalize_storage,legalize_private_p0_s1_storage,LegalizationError};
    use crate::lir::validated::OwnershipValidatedLirModule;
    // R9: the native baseline is COMB_FINDER_F2, linked as native_jit.rs's legal_loop_module links it. X1
    // carries its task loan in comb's frame and stays held at the scalar-pair gate (backend_legal.rs:3102).
    let file=SourceFile::new(NATIVE_BASELINE);let target=SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
    let module=Linker::new().link_p0_s1_executable_lir_for_target(file.0.to_str().unwrap(),context(),target.clone(),
        sequence_ownership::PrivateSequenceAnalysisLimits{path_states:16_384,steps:1_048_576}).unwrap();
    legalize_private_p0_s1_storage(OwnershipValidatedLirModule::validate(module).unwrap(),&target).unwrap();
    for private in [false,true] {
        let module=linked(SCAN).unwrap();let target=module.selected_target.clone();let validated=OwnershipValidatedLirModule::validate(module).unwrap();
        let result=if private {legalize_private_p0_s1_storage(validated,&target)}else{legalize_storage(validated,&target)};
        let error=result.err().unwrap();
        if !private {assert!(matches!(error,LegalizationError::Internal(ref s) if s=="private executable LIR has no S1b backend storage authority"));}
        else {assert!(error.to_string().contains("SCAN preparation/commit HELD: native and backend routes are not admitted"));}
    }
}
#[test]
fn l2_r3_call_site_targets_agree_with_the_abi() {
    // Direct committed ABI entrances: tests.rs's three fixtures,
    // x1_round2_tests.rs's LOCAL_IMPORT/LOAN_LOOP/S1, x1_perf_tests.rs's SOURCE.
    // The three named R6 fixtures are additional required subjects.
    const LOAN_LOOP:&str=concat!(
        "fn{main,{n},walk{{p0_zero{n},{p0_import{0},n}}}}\n",
        "fn{walk,{f},if{eq{p0_field{p0_field{f,1},1},0},",
        "p0_field{{p0_task_read{p0_field{p0_field{f,1},0},0},p0_drop{p0_take{f,0}}},0},",
        "walk{{p0_take{f,0},{p0_field{p0_field{f,1},0},sub{p0_field{p0_field{f,1},1},1}}}}}}");
    const COUNT:&str=concat!(
        "fn{main,{n},p0_field{{count{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
        "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
        "count{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}");
    let subjects=[
        ("R6/SCAN",SCAN),("R6/COMB",COMB),("R6/FIND",include_str!("../../../tests/fixtures/loops/LF_FIND_T_SHAPE_R3.loom")),
        ("tests.rs/nominal","fn{main,{n},f{{{eq{n,0},11},p0_zero{n}}}}\nfn{f,{x},p0_drop{p0_take{x,1}}}"),
        ("tests.rs/unit","fn{main,{n},f{p0_drop{p0_zero{n}},11}}\nfn{f,{u,n},p0_field{{u,n},1}}"),
        ("tests.rs/LENGTH","fn{main,{n},let{b,p0_zero{n},p0_field{{p0_length{b},p0_drop{b}},0}}}"),
        ("x1_round2/LOCAL_IMPORT","fn{main,{n},p0_field{{p0_task_read{p0_import{0},0},p0_drop{p0_zero{n}}},0}}"),
        ("x1_round2/LOAN_LOOP",LOAN_LOOP),("x1_round2/S1","fn{main,{n},p0_drop{p0_zero{n}}}"),
        ("x1_perf/SOURCE",COUNT)];
    for (label,text) in subjects {
        let file=SourceFile::new(text);let target=SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap();
        let raw=Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(),context(),target.clone()).unwrap();
        let sites=sequence_ownership::call_site_targets(raw.transport()).unwrap();
        let abi=Linker::new().link_p0_s1_lir_abi_for_target(file.0.to_str().unwrap(),context(),target,limits()).unwrap();
        assert_eq!(sites.len(),abi.abi().calls.len(),"{label}");
        let count=sites.len();
        for (key,targets) in sites {
            let targets=targets.expect("selected admitted ABI population closed");
            assert_eq!(targets.into_iter().collect::<Vec<_>>(),abi.abi().calls[&key].iter().map(|t|t.definition).collect::<Vec<_>>());
        }
        println!("R3_AG1 {label} call_sites={count}");
    }
}

#[test]
fn l2_r3_remaining_source_probes() {
    linked(SCAN).unwrap();
    let mut lines=SCAN.lines();let first=lines.next().unwrap();
    assert_eq!(first.matches("report{scan{").count(),1);
    let bound=format!("{}}}\n{}\n",first.replacen("report{scan{","let{callee,scan,report{callee{",1),lines.collect::<Vec<_>>().join("\n"));
    let unknown=format!("{SCAN}\nfn{{invoke,{{f}},f{{0}}}}\n");
    for (label,text) in [("AD3b",bound),("AD3d",unknown)] {
        let file=SourceFile::new(&text);
        let result=Linker::new().link_p0_s1_transport_for_target(file.0.to_str().unwrap(),context(),SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap());
        let outcome=match result {
            Err(e)=>format!("transport: {e:#}"),
            Ok(raw)=>match sequence_ownership::PrivateSequenceOwnershipProgram::analyze(raw,limits()) {
                Err(e)=>format!("analysis: {e:#}"),Ok(_)=>panic!("{label}: wider source unexpectedly admitted"),
            },
        };
        let expected=match label {
            "AD3b"=>"transport: S2a task loan cannot cross a source callable boundary or enter a capture",
            "AD3d"=>"transport: cannot derive an exact semantic type for output of 'invoke': Callable { domain: Callable { domain: I64, codomain: Variable(425) }, codomain: Variable(425) }",
            _=>unreachable!(),
        };
        assert_eq!(outcome,expected);
        println!("R3_OPEN_PROBE {label} {outcome}");
    }
}


#[test]
fn l2_r3_remaining_held_source_variants() {
    linked(SCAN).unwrap();
    let lines=SCAN.lines().collect::<Vec<_>>();assert_eq!(lines.len(),3);
    {
        let old="p0_write{p0_take{p0_take{f,0},1},p0_field{p0_field{f,1},0},add{p0_field{p0_field{p0_field{f,1},1},0},p0_task_read{p0_field{p0_field{f,0},0},p0_field{p0_field{f,1},0}}}}";let new="p0_write{p0_write{p0_take{p0_take{f,0},1},p0_field{p0_field{f,1},0},add{p0_field{p0_field{p0_field{f,1},1},0},p0_task_read{p0_field{p0_field{f,0},0},p0_field{p0_field{f,1},0}}}},p0_field{p0_field{f,1},0},add{p0_field{p0_field{p0_field{f,1},1},0},p0_task_read{p0_field{p0_field{f,0},0},p0_field{p0_field{f,1},0}}}}";
        assert_eq!(lines[1].matches(old).count(),1);
        let text=format!("{}\n{}\n{}\n",lines[0],lines[1].replace(old,new),lines[2]);
        let error=linked(&text).err().expect("PH1 remains held");println!("R3_OPEN_PROBE PH1 {error:#}");
        assert_eq!(format!("{error:#}"),"SCAN preparation/commit HELD: exact header component association differs");
    }
    {
        let old="p0_task_read{p0_field{p0_field{f,0},0},p0_field{p0_field{f,1},0}}";let new="p0_task_read{p0_field{p0_field{f,0},0},add{p0_field{p0_field{f,1},0},1}}";
        assert_eq!(lines[1].matches(old).count(),2);
        let text=format!("{}\n{}\n{}\n",lines[0],lines[1].replace(old,new),lines[2]);
        let error=linked(&text).err().expect("PH2 remains held");println!("R3_OPEN_PROBE PH2 {error:#}");
        assert_eq!(format!("{error:#}"),"SCAN preparation/commit HELD: exact header component association differs");
    }
}
