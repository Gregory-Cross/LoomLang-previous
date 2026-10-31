//! CG058-R1: G's two-engine controls for the narrowed interpreter precompute.
//! C1's tag keeps its construction, but its atom names the other variant: a
//! group the local sum proof refuses, on input the validator admits.
use super::*;
use Loom::lir::inst::SumVariant;
use Loom::lir::provenance::{CleanupAction, OwnershipAtomOrigin, OwnershipAtomSource};

/// What the local sum proof answers for every C1 tag carrying the atom: the
/// construction tag's own refusal, which each Case target's same-atom group
/// meets through its predecessor.
const REFUSED: &str = "local sum construction group differs from origin";

/// C1's construction atom with its source replaced, before any engine.
fn resourced(
    source: impl Fn(Loom::lir::ids::MaterializedSumLayoutId) -> OwnershipAtomSource,
) -> (LirModule, LirFunctionId, Loom::lir::ids::OwnershipAtomId) {
    let (mut lir, entry) = fixture(false, false);
    let f = &mut lir.functions[entry];
    let construct = f
        .instructions
        .iter()
        .find(|(_, data)| matches!(data.operation, Instruction::ConstructSum { .. }))
        .map(|(id, _)| id)
        .unwrap();
    let tag = f.instructions[construct].results[0];
    let atom = f.values[tag].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Owned {
        token,
        source:
            OwnershipAtomSource::SumConstruction {
                layout,
                variant: SumVariant::Left,
            },
    } = f.ownership_provenance.atoms[atom].origin
    else {
        panic!("C1's tag must come from its Left construction");
    };
    let source = source(layout);
    f.ownership_provenance.atoms[atom].origin = OwnershipAtomOrigin::Owned { token, source };
    f.ownership_provenance.tokens[token].source = source;
    (lir, entry, atom)
}

/// C1 with a proof-refused tag: its construction atom names Right. D30-OST1's
/// carrier matches the construction atom's layout only, so the validator
/// admits it; the proof compares the atom's variant with the ConstructSum.
/// `failing` keeps the checked add between the construction and the Case;
/// otherwise it becomes a wrapping add, so no recoverable or exceptional row
/// names the tag.
fn unproved(failing: bool) -> (LirModule, LirFunctionId, Loom::lir::ids::OwnershipAtomId) {
    let (mut lir, entry, atom) = resourced(|layout| OwnershipAtomSource::SumConstruction {
        layout,
        variant: SumVariant::Right,
    });
    let f = &mut lir.functions[entry];
    if !failing {
        let data = f
            .instructions
            .iter_mut()
            .find(|(_, data)| matches!(data.operation, Instruction::IAddChecked { .. }))
            .unwrap()
            .1;
        let Instruction::IAddChecked { lhs, rhs } = data.operation else {
            unreachable!()
        };
        data.operation = Instruction::IAddWrapping { lhs, rhs };
    }
    (lir, entry, atom)
}

fn rows_naming(
    lir: &LirModule,
    entry: LirFunctionId,
    atom: Loom::lir::ids::OwnershipAtomId,
) -> (usize, usize) {
    let report = Loom::lir::validator::LirValidator::validate_with_report(lir).unwrap();
    let report = report.function(entry).unwrap();
    let names = |actions: &[CleanupAction]| actions.contains(&CleanupAction::ReleaseAtom(atom));
    let failing = report
        .failure_sites()
        .iter()
        .filter(|row| names(row.actions()))
        .count()
        + report
            .exceptional_terminals()
            .iter()
            .filter(|row| names(row.actions()))
            .count();
    let fuel = report
        .pre_execution_sites()
        .iter()
        .filter(|row| names(&row.actions))
        .count();
    (failing, fuel)
}

#[test]
fn cg058_r1_unproved_tag_live_at_a_failing_instruction_is_refused_by_both_before_any_effect() {
    // R1's premise, kept visible: a tag whose whole-sum atom claims `Retain`
    // is refused by the validator itself (D30-OST1's carrier), before either
    // engine, so it can no longer reach the proof.
    let (retained, _, _) = resourced(|_| OwnershipAtomSource::Retain);
    let error = Loom::lir::validator::LirValidator::validate_with_report(&retained)
        .err()
        .expect("the validator refuses a Retain-sourced whole-sum tag atom");
    assert!(
        format!("{error:#}").contains("owned value has inconsistent atom metadata"),
        "{error:#}"
    );
    let (lir, entry, atom) = unproved(true);
    let (failing, fuel) = rows_naming(&lir, entry, atom);
    println!("CG058_R1 failing_rows={failing} fuel_rows={fuel}");
    assert!(failing > 0, "the checked add's row must name the tag");
    let error = Interpreter::validate(&lir)
        .err()
        .expect("interpreter refuses at construction");
    assert!(error.contains(REFUSED), "{error}");
    let target = lir.selected_target.clone();
    let native = OwnershipValidatedLirModule::validate(lir)
        .and_then(|valid| legalize_storage(valid, &target).map_err(|e| anyhow::anyhow!(e)))
        .and_then(|legal| native_jit::compile(legal).map_err(|e| anyhow::anyhow!("{e:?}")));
    let error = format!(
        "{:#}",
        native.err().expect("native refuses before emission")
    );
    assert!(error.contains(REFUSED), "{error}");
}

/// No recoverable or exceptional row names the tag, so storage publication
/// proves nothing and native runs C1. The interpreter's fuel stops precede
/// every instruction and terminator, and those rows name the live tag, so the
/// narrowed precompute must still prove it: the interpreter refuses at
/// construction, before any effect. G's "accepted by both" cannot hold while
/// a fuel row names the tag; this pins that boundary for Claude A.
#[test]
fn cg058_r1_unproved_tag_named_only_by_fuel_rows_runs_natively_and_is_refused_by_the_interpreter() {
    let (lir, entry, atom) = unproved(false);
    let (failing, fuel) = rows_naming(&lir, entry, atom);
    println!("CG058_R1 failing_rows={failing} fuel_rows={fuel}");
    assert_eq!(
        failing, 0,
        "no recoverable or exceptional row names the tag"
    );
    assert!(fuel > 0, "a fuel stop while the tag is live names it");
    let error = Interpreter::validate(&lir)
        .err()
        .expect("interpreter refuses for its fuel rows");
    assert!(error.contains(REFUSED), "{error}");
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(7)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(10)])
    );
    assert_eq!(artifact.runtime_state().live_objects, 0);
}
