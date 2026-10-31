//! G107-F02: the local-sum emission gate binds each incoming cleanup-edge
//! argument to its retained owner. The C1 fixture's unchanged emission passes;
//! a copy whose failure edge passes the entry runtime context in the selected
//! field's place, or a constant in the tag's place, is refused before
//! `define_function`. Only the unchanged image is compiled; no entry is invoked.
use super::*;

const MISMATCH: &str = "local sum failure edge passes a value other than its retained owner";
const ARITY: &str = "local sum failure edge has an unaccounted operand";

#[test]
fn g107_f02_failure_edge_owner_substitution_is_refused() {
    let (lir, _) = fixture(false, false);
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let rows = Loom::codegen::native_jit::g107_f02_probe::run(|| {
        native_jit::compile(legal).expect("the unchanged C1 emission must compile");
    });
    for (row, result) in &rows {
        println!("G107_F02 row={row} result={result:?}");
    }
    let labels = rows.iter().map(|(row, _)| *row).collect::<Vec<_>>();
    assert_eq!(
        labels,
        [
            "baseline",
            "payload_to_context",
            "tag_to_constant",
            "compound_extra_argument"
        ],
        "one C1 local-sum failure edge is mandatory"
    );
    assert_eq!(rows[0].1, Ok(()), "the unchanged emission passes");
    for (row, result) in &rows[1..3] {
        assert_eq!(
            result.as_ref().err().map(String::as_str),
            Some(MISMATCH),
            "{row}"
        );
    }
    // D0384-F01: a wrong payload and an extra argument: the arity refusal comes first.
    assert_eq!(
        rows[3].1.as_ref().err().map(String::as_str),
        Some(ARITY),
        "compound_extra_argument"
    );
}
