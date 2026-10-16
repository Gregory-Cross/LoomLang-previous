//! R15 validation-sharing regressions. Compiled only by the outside author;
//! every control is NOT RUN and gives no operational or qualified X1 domain.
use super::lir_abi::PrivateLirAbiProgram;
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

const SOURCE: &str = concat!(
    "fn{main,{n},p0_field{{count{{n,0}},p0_drop{p0_zero{n}}},0}}\n",
    "fn{count,{f},if{eq{p0_field{f,0},0},p0_field{f,1},",
    "count{{sub{p0_field{f,0},1},add{p0_field{f,1},1}}}}}"
);
struct SourceFile(std::path::PathBuf);
impl Drop for SourceFile { fn drop(&mut self) { let _ = std::fs::remove_file(&self.0); } }
fn program() -> PrivateLirAbiProgram {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let file = SourceFile(std::env::temp_dir().join(format!("loom_x1_r15_{}_{}_{}.loom", std::process::id(), stamp, n)));
    std::fs::OpenOptions::new().create_new(true).write(true).open(&file.0).unwrap()
        .write_all(SOURCE.as_bytes()).unwrap();
    let context = SourceCompilationIdentityContextV1::new(vec!["codex".into(),"x1".into(),"r15".into()],vec!["main".into()],vec![]).unwrap();
    Linker::new().link_p0_s1_lir_abi_for_target(file.0.to_str().unwrap(), context,
        SelectedTarget::bootstrap_host().with_private_p0_s1_runtime().unwrap(),
        super::sequence_ownership::PrivateSequenceAnalysisLimits { path_states:16_384, steps:65_536 }).unwrap()
}
type Outcomes = Vec<(&'static str, Result<(), String>)>;
fn outcomes(program: &PrivateLirAbiProgram, target: &SelectedTarget, reference: bool) -> Outcomes {
    let reads = program.source(); let layouts = reads.source();
    let ownership = layouts.source(); let transport = ownership.source();
    // The reference path retains the former wrapper's explicit first parent
    // call, then the unchanged direct raw validator's complete source replay.
    // Parents use their actual current code, so this checks each local algebraic
    // substitution; it is not a reproduction or timing of the full old binary.
    let cases = if reference {
        [
            ("transport", (|| { transport.source().validate_target(target)?; transport.validate_transport(transport.transport()) })()),
            ("ownership", (|| { ownership.source().validate_target(target)?; ownership.validate_report(ownership.report()) })()),
            ("layouts", (|| { layouts.source().validate_target(target)?; layouts.validate_layouts(layouts.layouts()) })()),
            ("reads", (|| { reads.source().validate_target(target)?; reads.validate_reads(reads.reads()) })()),
            ("ABI", (|| { program.source().validate_target(target)?; program.validate_abi(program.abi()) })()),
        ]
    } else {
        [
            ("transport", transport.validate_target(target)),
            ("ownership", ownership.validate_target(target)),
            ("layouts", layouts.validate_target(target)),
            ("reads", reads.validate_target(target)),
            ("ABI", program.validate_target(target)),
        ]
    };
    cases.into_iter().map(|(name,result)| (name,result.map_err(|error| format!("{error:#}")))).collect()
}
#[test]
fn x1_r15_equal_cloned_targets_match_all_five_original_wrapper_outcomes() {
    let program = program(); let retained = program.source().source().source().source().target();
    let target = retained.clone(); assert_eq!(&target, retained); assert!(!std::ptr::eq(&target, retained));
    let current = outcomes(&program, &target, false);
    assert!(current.iter().all(|(_, result)| result.is_ok()));
    assert_eq!(current, outcomes(&program, &target, true));
    // A new public validation call replays again; no success is retained.
    assert_eq!(outcomes(&program, &target, false), current);
}
#[test]
fn x1_r15_unequal_target_keeps_requested_target_first_refusal_in_every_layer() {
    let program = program(); let target = SelectedTarget::bootstrap_host();
    assert_ne!(&target, program.source().source().source().source().target());
    let current = outcomes(&program, &target, false);
    assert!(current.iter().all(|(_, result)| result.as_ref().unwrap_err()
        .contains("private runtime consumer target differs")));
    assert_eq!(current, outcomes(&program, &target, true));
}
#[test]
fn x1_r15_every_direct_raw_validator_still_reconstructs_and_rejects_corruption() {
    let program = program(); let reads = program.source(); let layouts = reads.source();
    let ownership = layouts.source(); let transport = ownership.source();
    let mut raw = transport.transport().clone(); raw.native_target_bytes = Box::new([]);
    assert!(transport.validate_transport(&raw).unwrap_err().to_string().contains("private transport differs"));
    let mut raw = ownership.report().clone(); raw.native_target_bytes = Box::new([]);
    assert!(ownership.validate_report(&raw).unwrap_err().to_string().contains("private sequence ownership report differs"));
    let mut raw = layouts.layouts().clone(); raw.native_target_bytes = Box::new([]);
    assert!(layouts.validate_layouts(&raw).unwrap_err().to_string().contains("private capture layouts differ"));
    let mut raw = reads.reads().clone(); raw.native_target_bytes = Box::new([]);
    assert!(reads.validate_reads(&raw).unwrap_err().to_string().contains("private capture reads differ"));
    let mut raw = program.abi().clone(); raw.native_target_bytes = Box::new([]);
    assert!(program.validate_abi(&raw).unwrap_err().to_string().contains("private LIR ABI differs"));
    assert!(outcomes(&program, transport.target(), false).iter().all(|(_, result)| result.is_ok()));
}
#[test]
fn x1_r15_stored_abi_corruption_does_not_gain_authority_from_equal_target_or_prior_success() {
    let mut program = program(); let retained = program.source().source().source().source().target().clone();
    program.validate_target(&retained).unwrap();
    program.abi_mut_for_test().declarations.clear();
    let current = program.validate_target(&retained).unwrap_err().to_string();
    let reference = (|| { program.source().validate_target(&retained)?; program.validate_abi(program.abi()) })()
        .unwrap_err().to_string();
    assert_eq!(current, reference); assert!(current.contains("private LIR ABI differs"));
    // When both target and local ABI are wrong, the target still refuses first.
    let wrong = SelectedTarget::bootstrap_host();
    let current = program.validate_target(&wrong).unwrap_err().to_string();
    let reference = (|| { program.source().validate_target(&wrong)?; program.validate_abi(program.abi()) })()
        .unwrap_err().to_string();
    assert_eq!(current, reference); assert!(current.contains("private runtime consumer target differs"));
}
