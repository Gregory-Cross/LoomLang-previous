//! W2 round 1 (owner record 2026-10-13, "Start W2 + X1"; Claude E design R4,
//! WORK_PACKAGES W2 controls; Claude C card 0068): a projected product field may
//! hold the arena or a task loan, on the Interpreter route. Genuine textual
//! source; an exact LIR mutation only where source cannot reach a shared
//! defensive rule. Controls are NOT RUN by the outside author.
//!
//! A task loan cannot cross a source callable boundary (S2a), so loan subjects
//! stay inside `main` and use each loan-holding product once. Their runs need
//! S2a's prepared class, which these shapes are outside of, so they are
//! admitted at link and by the Interpreter's validation here; W2-C11 runs the
//! prepared route through LF-SCAN (`loop_source_tests`).
use crate::compiler::linker::Linker;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::function::{LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{InstId, LirFunctionId, ValueBundleId, ValueId};
use crate::lir::inst::Instruction;
use crate::lir::interpreter::{Interpreter, RuntimeValue};
use crate::lir::module::{LirModule, OwnershipClass};
use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::{LirType, P0S1Profile};
use crate::lir::validator::LirValidator;
use crate::pcg::private_p0_s1::PrivateP0S1Operation as P;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use std::io::Write;

/// The helper chain shared by the arena subjects: `g` takes field 0 `{x,a}`
/// (W2-T) and hands the fresh `{x',a'}` to `h`, which takes `a'` again (the
/// second step), drops it and returns `x'`.
const TWO_STEP: &str = concat!(
    "fn{main,{n},g{{{7,p0_zero{n}},5}}}\n",
    "fn{g,{f},h{p0_take{f,0}}}\n",
    "fn{h,{t},p0_field{{p0_field{t,0},p0_drop{p0_take{t,1}}},0}}"
);

struct SourceFile(std::path::PathBuf);
impl SourceFile {
    fn new(source: &str) -> Self {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "loom_w2_projection_{}_{}_{}.loom",
            std::process::id(),
            stamp,
            n
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(source.as_bytes()).unwrap();
        Self(path)
    }
    fn path(&self) -> &str {
        self.0.to_str().unwrap()
    }
}
impl Drop for SourceFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn link(source: &str) -> anyhow::Result<LirModule> {
    let file = SourceFile::new(source);
    Linker::new().link_p0_s1_executable_lir_for_target(
        file.path(),
        SourceCompilationIdentityContextV1::new(
            vec!["claude".into(), "c".into(), "w2".into()],
            vec!["main".into()],
            vec![],
        )
        .unwrap(),
        SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime()
            .unwrap(),
        super::sequence_ownership::PrivateSequenceAnalysisLimits {
            path_states: 16_384,
            steps: 65_536,
        },
    )
}

fn link_error(source: &str) -> String {
    match link(source) {
        Ok(_) => panic!("W2 admitted {source}"),
        Err(error) => format!("{error:#}"),
    }
}

/// The `p0/tests.rs` executable_fund_setup rule: fund the module's own
/// complete setup reserve on top of the store request.
fn fund(
    interpreter: &Interpreter<'_>,
    entry: LirFunctionId,
    mut profile: P0S1Profile,
) -> P0S1Profile {
    let store = P0S1Profile::setup_request(profile.root_records).unwrap();
    let complete = interpreter
        .p0_s1_setup_request(entry, profile.root_records)
        .unwrap();
    profile.setup_request_bytes = profile
        .setup_request_bytes
        .checked_add(complete - store)
        .unwrap();
    profile
}

/// One S1 store run with `roots` store roots (W1's `run` pattern): initialize,
/// run, and return the I64 results or the error with the closing receipt.
fn execute(module: &LirModule, roots: u32, n: i64) -> (Result<Vec<i64>, String>, (u32, u32, u32)) {
    let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
    let mut interpreter = Interpreter::validate(module).unwrap();
    let initialized = interpreter
        .initialize_p0_s1_root(
            initializer,
            fund(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
        )
        .unwrap();
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        panic!("source root did not initialize a complete callable");
    };
    let (entry, environment) = (*entry, environment.clone());
    let profile = P0S1Profile {
        root_records: roots,
        setup_request_bytes: P0S1Profile::setup_request(roots).unwrap(),
        payload_request_bytes: 128,
        initialization_words: 16,
        terminal_records: roots,
    };
    let result = interpreter
        .execute_with_p0_s1_profile(
            entry,
            &[environment.clone(), RuntimeValue::I64(n)],
            fund(&interpreter, entry, profile),
        )
        .map(|values| values.iter().map(|v| v.as_i64().unwrap()).collect());
    let receipt = interpreter.p0_s1_receipt().unwrap();
    let closed = (
        receipt.published_roots,
        receipt.released_roots,
        receipt.live_roots,
    );
    interpreter.release_root(&environment).unwrap();
    interpreter.finish().unwrap();
    (result, closed)
}

fn run(module: &LirModule, roots: u32, n: i64, expected: &[i64]) {
    let (result, closed) = execute(module, roots, n);
    assert_eq!(result.unwrap(), expected, "n = {n}");
    assert_eq!(closed, (roots, roots, 0), "n = {n}");
}

/// The first emitted P0 projection selecting `field` with exactly `width`
/// runtime values, taking an owner exactly when `take`.
fn site(module: &LirModule, field: u16, width: usize, take: bool) -> (LirFunctionId, InstId) {
    module
        .functions
        .iter()
        .find_map(|(function, data)| {
            data.instructions
                .iter()
                .find(|(_, instruction)| {
                    matches!(
                        &instruction.operation,
                        Instruction::P0Project { field: selected, values, owner, .. }
                            if *selected == field && values.len() == width && owner.is_some() == take
                    )
                })
                .map(|(instruction, _)| (function, instruction))
        })
        .expect("the projection is emitted")
}

/// W2-B: `result` borrows `input` with the leaf's own root, the input's region
/// as parent when the input is itself a borrow, and the exact source component.
fn assert_projection_borrow(
    function: &LirFunction,
    source: ValueBundleId,
    component: u16,
    input: ValueId,
    result: ValueId,
) {
    assert!(matches!(
        function.values[result].ownership,
        ValueOwnership::Borrowed { .. }
    ));
    let atom = function.values[result].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Borrowed { region } = function.ownership_provenance.atoms[atom].origin
    else {
        panic!("a projection result of a P0 leaf is not a borrow");
    };
    let borrow = &function.ownership_provenance.regions[region];
    let leaf = function.values[input].ownership_atom.expand().unwrap();
    let (root, parent) = match function.ownership_provenance.atoms[leaf].origin {
        OwnershipAtomOrigin::Owned { .. } => (BorrowRoot::OwnedAtom(leaf), None),
        OwnershipAtomOrigin::Borrowed { region } => {
            (function.ownership_provenance.regions[region].root, Some(region))
        }
        origin => panic!("unexpected P0 leaf origin {origin:?}"),
    };
    assert_eq!(borrow.root, root);
    assert_eq!(borrow.parent.expand(), parent);
    assert_eq!(borrow.origin, BorrowOrigin::Projection { source, component });
}

/// W2-T: `result` is a fresh owner, distinct from the consumed `owner`.
fn assert_fresh_owner(function: &LirFunction, owner: ValueId, result: ValueId) {
    assert!(matches!(
        function.values[result].ownership,
        ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult
        }
    ));
    assert_ne!(
        function.values[result].ownership_atom.expand(),
        function.values[owner].ownership_atom.expand()
    );
}

// W2-C01: borrow field 0 `{x,a}` of `f = {{7,a},5}`, then select x and the
// arena borrow and read the arena. x is copied; the arena's borrow keeps the
// parameter arena's root and the exact source component. Value 7 + n.
#[test]
fn w2_c01_borrow_of_a_number_and_arena_field_executes() {
    let module = link(concat!(
        "fn{main,{n},g{{{7,p0_zero{n}},5}}}\n",
        "fn{g,{f},p0_field{{add{p0_field{p0_field{f,0},0},p0_length{p0_field{p0_field{f,0},1}}},",
        "h{p0_take{f,0}}},0}}\n",
        "fn{h,{t},p0_field{{p0_field{t,0},p0_drop{p0_take{t,1}}},0}}"
    ))
    .unwrap();
    let (function, instruction) = site(&module, 0, 2, false);
    let function = &module.functions[function];
    let data = &function.instructions[instruction];
    let Instruction::P0Project { source, values, .. } = &data.operation else {
        unreachable!()
    };
    assert_eq!(function.values[data.results[0]].ownership, ValueOwnership::Trivial);
    assert_projection_borrow(function, *source, 1, values[1], data.results[1]);
    for n in [0, 5] {
        run(&module, 1, n, &[7 + n]);
    }
}

// W2-C01b: the loan leaf. Borrow field 0 `{t,1}` of `{{t,1},2}`, where t is a
// main-local task import, and select the number. The loan's borrow keeps the
// import root, with the loan's own region as parent.
#[test]
fn w2_c01b_borrow_of_a_loan_and_number_field_links() {
    let module = link(
        "fn{main,{n},p0_field{{p0_field{p0_field{{{p0_import{0},1},2},0},1},p0_drop{p0_zero{n}}},0}}",
    )
    .unwrap();
    Interpreter::validate(&module).unwrap();
    let (function, instruction) = site(&module, 0, 2, false);
    let function = &module.functions[function];
    let data = &function.instructions[instruction];
    let Instruction::P0Project { source, values, .. } = &data.operation else {
        unreachable!()
    };
    let leaf = function.values[values[0]].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Borrowed { region } = function.ownership_provenance.atoms[leaf].origin
    else {
        panic!("the task loan is not a borrow");
    };
    assert!(matches!(
        function.ownership_provenance.regions[region].root,
        BorrowRoot::P0TaskImport { .. }
    ));
    assert_projection_borrow(function, *source, 0, values[0], data.results[0]);
    assert_eq!(function.values[data.results[1]].ownership, ValueOwnership::Trivial);
}

// W2-C01c: W2-B also covers a single-component loan field. Borrowing field 0
// of `{t,5}` links with the exact loan borrow; before W2 the shared rule
// refused it ("P0-S1 lexical/shared root cannot be taken"). The borrow is
// carried, not read: a task read still needs the import's own result.
#[test]
fn w2_c01c_borrow_of_a_single_loan_component_links() {
    let module = link(
        "fn{main,{n},p0_field{{p0_field{{p0_field{{p0_import{0},5},0},7},1},p0_drop{p0_zero{n}}},0}}",
    )
    .unwrap();
    Interpreter::validate(&module).unwrap();
    let (function, data) = module
        .functions
        .values()
        .find_map(|function| {
            function
                .instructions
                .values()
                .find(|data| {
                    matches!(
                        &data.operation,
                        Instruction::P0Project { values, owner: None, .. }
                            if values.len() == 1 && function.values[values[0]]
                                .ownership_atom
                                .expand()
                                .is_some_and(|atom| matches!(
                                    function.ownership_provenance.atoms[atom].origin,
                                    OwnershipAtomOrigin::Borrowed { region }
                                        if matches!(
                                            function.ownership_provenance.regions[region].root,
                                            BorrowRoot::P0TaskImport { .. }
                                        )
                                ))
                    )
                })
                .map(|data| (function, data))
        })
        .expect("the single loan component is borrowed");
    let Instruction::P0Project { source, values, .. } = &data.operation else {
        unreachable!()
    };
    assert_projection_borrow(function, *source, 0, values[0], data.results[0]);
}

// W2-C01d (C0234-01): the shared rule checks W2-B's parent for every input
// class, on direct LIR mutations of W2-C01's g. There the inner borrow of
// `{x,a}` (input: the owned parameter arena, so no parent) yields a'', and the
// outer borrow of a'' must name the region of a'' as its parent. Both emitted
// triples pass; a missing or a wrong same-root parent on the outer borrow, and
// a parent on the owner's borrow a'', each refuse in the validator itself.
#[test]
fn w2_c01d_projection_borrow_parent_is_exact_for_arena_inputs() {
    let mut module = link(concat!(
        "fn{main,{n},g{{{7,p0_zero{n}},5}}}\n",
        "fn{g,{f},p0_field{{add{p0_field{p0_field{f,0},0},p0_length{p0_field{p0_field{f,0},1}}},",
        "h{p0_take{f,0}}},0}}\n",
        "fn{h,{t},p0_field{{p0_field{t,0},p0_drop{p0_take{t,1}}},0}}"
    ))
    .unwrap();
    let (function, outer, inner, input) = module
        .functions
        .iter()
        .find_map(|(function, data)| {
            let arena_borrow = |value: ValueId| {
                data.values[value].ownership_atom.expand().is_some_and(|atom| {
                    matches!(
                        data.ownership_provenance.atoms[atom].origin,
                        OwnershipAtomOrigin::Borrowed { region }
                            if matches!(
                                data.ownership_provenance.regions[region].root,
                                BorrowRoot::OwnedAtom(_)
                            )
                    )
                })
            };
            let (outer, input) = data.instructions.iter().find_map(|(id, instruction)| {
                match &instruction.operation {
                    Instruction::P0Project { values, owner: None, .. }
                        if values.len() == 1 && arena_borrow(values[0]) =>
                    {
                        Some((id, values[0]))
                    }
                    _ => None,
                }
            })?;
            let inner = data
                .instructions
                .iter()
                .find(|(_, instruction)| instruction.results.contains(&input))
                .map(|(id, _)| id)?;
            Some((function, outer, inner, input))
        })
        .expect("W2-C01's g borrows the arena borrow a'' again");
    let region = |module: &LirModule, value: ValueId| {
        let data = &module.functions[function];
        let atom = data.values[value].ownership_atom.expand().unwrap();
        let OwnershipAtomOrigin::Borrowed { region } = data.ownership_provenance.atoms[atom].origin
        else {
            panic!("not a borrow");
        };
        region
    };
    let guard = |module: &LirModule, instruction: InstId| {
        LirValidator::validate_private_p0_s1_instruction_guard_for_test(module, function, instruction)
    };
    let refuses = |module: &LirModule, instruction: InstId| {
        let error = guard(module, instruction).unwrap_err();
        assert!(
            format!("{error:#}").contains("P0-S1 projection borrow lost its exact source component"),
            "{error:#}"
        );
    };
    guard(&module, inner).unwrap();
    guard(&module, outer).unwrap();
    let input_region = region(&module, input);
    let outer_region = region(&module, module.functions[function].instructions[outer].results[0]);
    let regions = &module.functions[function].ownership_provenance.regions;
    assert_eq!(regions[input_region].parent.expand(), None);
    assert_eq!(regions[outer_region].parent.expand(), Some(input_region));
    // A same-root, same-origin copy of the region of a'': right content, wrong region.
    let copy = {
        let regions = &mut module.functions[function].ownership_provenance.regions;
        let same = regions[input_region];
        regions.push(same)
    };
    // (1) The outer borrow with no parent.
    module.functions[function].ownership_provenance.regions[outer_region].parent = None.into();
    refuses(&module, outer);
    // (2) The outer borrow's parent a same-root region other than that of a''.
    module.functions[function].ownership_provenance.regions[outer_region].parent = Some(copy).into();
    refuses(&module, outer);
    // (3) The owner's borrow a'' given a parent.
    module.functions[function].ownership_provenance.regions[input_region].parent = Some(copy).into();
    refuses(&module, inner);
}

// W2-C02: the two-step take. g takes field 0 `{x,a}` (the arena at position 1)
// and h takes field 1 of the result. Each step consumes its owner and publishes
// a fresh owner at the leaf's own position; x stays trivial. Value 7.
#[test]
fn w2_c02_two_step_take_publishes_a_fresh_owner_each_step() {
    let module = link(TWO_STEP).unwrap();
    for (field, width, position) in [(0, 2, 1), (1, 1, 0)] {
        let (function, instruction) = site(&module, field, width, true);
        let function = &module.functions[function];
        let data = &function.instructions[instruction];
        let Instruction::P0Project {
            values,
            owner: Some(owner),
            ..
        } = &data.operation
        else {
            unreachable!()
        };
        assert_eq!(
            function.values[*owner].ownership_atom.expand(),
            function.values[values[position]].ownership_atom.expand()
        );
        assert_fresh_owner(function, *owner, data.results[position]);
        for (offset, result) in data.results.iter().enumerate() {
            if offset != position {
                assert_eq!(function.values[*result].ownership, ValueOwnership::Trivial);
            }
        }
    }
    for n in [0, 4] {
        run(&module, 1, n, &[7]);
    }
}

// W2-C02b: a mixed take inside main. Field 0 `{t,a}` holds a task loan and the
// arena; the take consumes the arena's owner, publishes a fresh owner at
// position 1 and gives the loan the W2-B borrow. A second take moves a'.
#[test]
fn w2_c02b_mixed_take_borrows_the_loan_and_moves_the_arena() {
    let module = link(
        "fn{main,{n},p0_drop{p0_take{p0_take{{{p0_import{0},p0_zero{n}},6},0},1}}}",
    )
    .unwrap();
    Interpreter::validate(&module).unwrap();
    let (function, instruction) = site(&module, 0, 2, true);
    let function = &module.functions[function];
    let data = &function.instructions[instruction];
    let Instruction::P0Project {
        source,
        values,
        owner: Some(owner),
        ..
    } = &data.operation
    else {
        unreachable!()
    };
    assert_eq!(*owner, values[1]);
    assert_projection_borrow(function, *source, 0, values[0], data.results[0]);
    assert_fresh_owner(function, *owner, data.results[1]);
    // The second take's remainder is the loan's borrow t' (W2-R3).
    site(&module, 1, 1, true);
}

// W2-C03: after the take of field 0 `{x,a}` (W2-T), the other field's scalars
// stay projectable from f (W2-R2; F-2's exit arms do this for a whole arena
// field). Value 7 + 5*9 = 52.
#[test]
fn w2_c03_scalars_stay_projectable_after_a_w2_take() {
    let module = link(concat!(
        "fn{main,{n},g{{{7,p0_zero{n}},{5,9}}}}\n",
        "fn{g,{f},add{h{p0_take{f,0}},mul{p0_field{p0_field{f,1},0},p0_field{p0_field{f,1},1}}}}\n",
        "fn{h,{t},p0_field{{p0_field{t,0},p0_drop{p0_take{t,1}}},0}}"
    ))
    .unwrap();
    site(&module, 0, 2, true);
    site(&module, 1, 2, false);
    for n in [0, 3] {
        run(&module, 1, n, &[52]);
    }
}

// W2-C03b (W2-R3): a loan left in the remainder of a take does not overlap the
// taken owner; only an equal owned root does. Before W2 the remainder check
// refused on the loan's import root.
#[test]
fn w2_c03b_a_loan_in_the_remainder_does_not_overlap_the_taken_owner() {
    let module = link("fn{main,{n},p0_drop{p0_take{{p0_import{0},p0_zero{n}},1}}}").unwrap();
    Interpreter::validate(&module).unwrap();
    site(&module, 1, 1, true);
}

// W2-C04: the moved leaf is stale in f. Projecting it after the take, or a
// second take of the same field, refuses at the semantic ticket check (first
// stop INFERENCE: sequence_ownership `check_live`).
#[test]
fn w2_c04_reuse_of_the_moved_leaf_refuses() {
    for g in [
        "fn{g,{f},p0_field{{h{p0_take{f,0}},p0_length{p0_field{p0_field{f,0},1}}},0}}",
        "fn{g,{f},p0_field{{h{p0_take{f,0}},h{p0_take{f,0}}},0}}",
    ] {
        let source = [
            "fn{main,{n},g{{{7,p0_zero{n}},5}}}",
            g,
            "fn{h,{t},p0_field{{p0_field{t,0},p0_drop{p0_take{t,1}}},0}}",
        ]
        .join("\n");
        let error = link_error(&source);
        assert!(
            error.contains("private sequence use after discharge or transfer"),
            "{source}: {error}"
        );
    }
}

// W2-C05: two owned leaves in one newly admitted field. (a) Source refuses:
// the field cannot be taken as one owner (first stop INFERENCE: the emitter).
// (b) The shared rule itself (W2-S): an admitted take is re-pointed at field 1
// of `{{A,B},A}`, whose field 0 holds two owned leaves; the instruction guard
// refuses before any take rule.
#[test]
fn w2_c05_two_owned_leaves_in_one_new_field_refuse() {
    let error = link_error(concat!(
        "fn{main,{n},g{{{p0_zero{n},p0_zero{n}},5}}}\n",
        "fn{g,{f},h{p0_take{f,0}}}\n",
        "fn{h,{t},p0_field{{p0_drop{p0_take{t,0}},p0_drop{p0_take{t,1}}},0}}"
    ));
    assert!(error.contains("private take requires one nominal owner"), "{error}");

    let mut module = link(DISTINCT_ROOTS).unwrap();
    let (function, instruction) = site(&module, 0, 1, true);
    let (pair, sequence, a, b) = {
        let data = &module.functions[function];
        let Instruction::P0Project { source, schema, .. } =
            &data.instructions[instruction].operation
        else {
            unreachable!()
        };
        let bundle = &data.ownership_provenance.bundles[*source];
        let (a, b) = (bundle.values[0], bundle.values[1]);
        (*schema, data.values[a].representation, a, b)
    };
    let mut table = module.representations.to_builder();
    let nested = table
        .push_p0_logical_aggregate(
            smallvec::smallvec![LirType::EnvironmentRef; 3],
            &[pair, sequence],
            OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = table.freeze().unwrap();
    let data = &mut module.functions[function];
    let Instruction::P0Project {
        source,
        schema,
        primitive,
        field,
        values,
        ..
    } = &mut data.instructions[instruction].operation
    else {
        unreachable!()
    };
    (*schema, *primitive, *field) = (nested, P::TakeField1, 1);
    *values = [a].into_iter().collect();
    let bundle = &mut data.ownership_provenance.bundles[*source];
    bundle.representation = nested;
    bundle.values = [a, b, a].into_iter().collect();
    bundle.field_atoms = bundle
        .values
        .iter()
        .map(|v| data.values[*v].ownership_atom)
        .collect();
    let error =
        LirValidator::validate_private_p0_s1_instruction_guard_for_test(&module, function, instruction)
            .unwrap_err();
    assert!(
        format!("{error:#}").contains("P0-S1 product field holds more than one owned P0 leaf"),
        "{error:#}"
    );
}

/// W2-C06' subject: distinct owned roots A and B in the two fields.
const DISTINCT_ROOTS: &str = concat!(
    "fn{main,{n},g{{p0_zero{n},p0_zero{n}}}}\n",
    "fn{g,{f},p0_field{{p0_field{{37,p0_drop{p0_take{f,0}}},0},p0_drop{p0_take{f,1}}},0}}"
);

// W2-C06' (C229-01, preservation): take A, drop it, take B, drop it, return
// 37, admitted exactly as before W2; a distinct owned root in the remainder
// stays a live obligation. The undisposed variant still refuses with
// "undisposed owner" (the take-remainder leak control in `tests.rs`, unchanged).
#[test]
fn w2_c06_distinct_owned_roots_keep_their_rule() {
    let module = link(DISTINCT_ROOTS).unwrap();
    site(&module, 0, 1, true);
    site(&module, 1, 1, true);
    for n in [0, 3] {
        run(&module, 2, n, &[37]);
    }
}

// W2-C07: a take of a loan-only field. (a) Source refuses in the semantic
// access rule (TAKE needs a field that contains an owner). (b) The shared rule:
// the admitted W2-C01b borrow of `{t,1}` re-pointed as a take refuses.
#[test]
fn w2_c07_a_loan_only_field_cannot_be_taken() {
    let error = link_error(
        "fn{main,{n},p0_field{{p0_field{p0_take{{{p0_import{0},1},2},0},1},p0_drop{p0_zero{n}}},0}}",
    );
    assert!(
        error.contains("private TAKE selected field has no supported owner"),
        "{error}"
    );

    let mut module = link(
        "fn{main,{n},p0_field{{p0_field{p0_field{{{p0_import{0},1},2},0},1},p0_drop{p0_zero{n}}},0}}",
    )
    .unwrap();
    let (function, instruction) = site(&module, 0, 2, false);
    let Instruction::P0Project {
        primitive,
        values,
        owner,
        ..
    } = &mut module.functions[function].instructions[instruction].operation
    else {
        unreachable!()
    };
    (*primitive, *owner) = (P::TakeField0, Some(values[0]));
    let error =
        LirValidator::validate_private_p0_s1_instruction_guard_for_test(&module, function, instruction)
            .unwrap_err();
    assert!(
        format!("{error:#}").contains("P0-S1 task loan cannot be taken"),
        "{error:#}"
    );
}

// W2-C08: a checked failure after the first step of a two-step take. With
// n = 0, h divides by x' = 0 while it holds the fresh owner a'; the run fails
// with that failure and the one arena root is released exactly once (the
// stale predecessor is not released again). With n = 7 the same source returns
// 1. The S1 route has no typed first-status slot; the prepared route's
// status-before-cleanup control is W2-C11.
#[test]
fn w2_c08_failure_after_the_first_step_discharges_the_fresh_owner_once() {
    let module = link(concat!(
        "fn{main,{n},g{{{n,p0_zero{n}},5}}}\n",
        "fn{g,{f},h{p0_take{f,0}}}\n",
        "fn{h,{t},p0_field{{div_checked{7,p0_field{t,0}},p0_drop{p0_take{t,1}}},0}}"
    ))
    .unwrap();
    run(&module, 1, 7, &[1]);
    let (result, closed) = execute(&module, 1, 0);
    let error = result.unwrap_err();
    assert!(error.contains("Division by zero"), "{error}");
    assert!(!error.contains("cleanup failed"), "{error}");
    assert_eq!(closed, (1, 1, 0));
}
