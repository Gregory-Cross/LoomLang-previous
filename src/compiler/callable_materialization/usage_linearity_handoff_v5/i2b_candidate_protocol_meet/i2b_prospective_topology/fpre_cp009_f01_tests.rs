//! CP009-F01: a consistent hidden Iterate record whose evolving state is a
//! left-nested product or keeps a Unit leaf, at both Iterate consumers.
//! Every subject is genuine source through the production producer; the
//! record proves continue == state and the leaves are that object's own.
use super::*;
use crate::pcg::ids::SemanticObjectId;

const W1_LEFT_NESTED: &str =
    "fn{main, {}, spin{{{1, 2}, 3}}}\nfn{spin, {s}, if{eq{1, 0}, 0, spin{s}}}\n";
// W2, two parameters with the first a pair, has no admitted source form today:
// a top-level helper is not selected for Iterate (unary only), and a let-bound
// helper of two or more parameters is refused at derivation, as FP4 is.
const W2_TOP_LEVEL: &str =
    "fn{main, {}, keep{{1, 2}, 3}}\nfn{keep, {p, n}, if{eq{n, 0}, n, keep{p, sub{n, 1}}}}\n";
const W2_NESTED: &str =
    "fn{main, {}, let{g, fn{loop, {p, n}, if{eq{n, 0}, n, loop{p, sub{n, 1}}}}, g{{1, 2}, 3}}}\n";
const UNIT_LEAF: &str = "fn{main, {}, spin{{{}, 3}}}\nfn{spin, {s}, if{eq{1, 0}, 0, spin{s}}}\n";
const TWO_LEAF: &str = "fn{main, {}, spin{{1, 2}}}\nfn{spin, {s}, if{eq{1, 0}, 0, spin{s}}}\n";
const UNIT_ONLY: &str = "fn{main, {}, spin{{}}}\nfn{spin, {s}, if{eq{1, 0}, 0, spin{s}}}\n";
const RIGHT_NESTED: &str =
    "fn{main, {}, spin{{1, {2, 3}}}}\nfn{spin, {s}, if{eq{1, 0}, 0, spin{s}}}\n";

enum Expect {
    /// The rendered evolving-state shape of the admitted hidden record.
    Admitted(&'static str),
    /// Neither consumer admits the subject past EA-3D.
    Refused,
}

fn shape(module: &MonoCatModule, id: SemanticObjectId) -> String {
    match &module.callable_signatures.objects[id] {
        SemanticObject::Product(fields) => format!(
            "({})",
            fields
                .iter()
                .map(|field| shape(module, *field))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => format!("{other:?}"),
    }
}

fn leaves(module: &MonoCatModule, id: SemanticObjectId, out: &mut Vec<SemanticObjectId>) {
    match &module.callable_signatures.objects[id] {
        SemanticObject::Unit => {}
        SemanticObject::Product(fields) => {
            for field in fields {
                leaves(module, *field, out);
            }
        }
        _ => out.push(id),
    }
}

// Stage labels after the Iterate consumer on each paired route.
fn v4_passed_ea3d(stage: Option<&str>) -> bool {
    matches!(stage, None | Some("EA-3E" | "EA-4"))
}
fn v5_passed_ea3d(stage: Option<&str>) -> bool {
    matches!(stage, None | Some("EA-3E" | "EA-4-A" | "EA-4-B" | "EA-4-C"))
}

/// The I3-B Iterate equation through its owning EA-2 stage, as in
/// fpre_hidden_b_account_control: components, or the consumer's refusal.
fn i3b_equation(
    typed: SemanticallyTypedMonoCatProgram,
    node: MonoCatId,
) -> std::result::Result<(Vec<SemanticObjectId>, SemanticObjectId, SemanticObjectId), String> {
    let candidate = match selected_entry(typed, None).prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => commit_private_candidate(prepared),
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            return Err(format!(
                "P.prepare {:?}: {:?}",
                failure.stage, failure.error
            ));
        }
    };
    let inputs = Inputs::begin(
        prepare_private_i3a_v3(candidate, Limits::default())
            .map_err(|f| format!("{:?}", f.error))?,
        Limits::default(),
    )
    .map_err(|(_, e)| format!("{e:?}"))?;
    let stage = Preparation::begin(inputs, BoundRequest::NoExplicitClaims, Limits::default())
        .map_err(|f| format!("{:?}", f.error))?
        .build()
        .map_err(|f| format!("{:?}", f.error))?;
    let coordinate = stage
        .definitions
        .iter()
        .enumerate()
        .find_map(|(definition, def)| {
            def.records
                .iter()
                .enumerate()
                .find(|(_, row)| row.node == node)
                .map(|(row, _)| control::Coordinate { definition, row })
        })
        .ok_or("no EA-2 row for the Iterate node")?;
    let scope = Scope::new(Limits::default()).unwrap();
    let built = control::build(&scope, &stage, coordinate, &mut control::Meter::default());
    match &built {
        Ok(Some(control::Equation::Iterate {
            capture_kind: IterateCaptureKind::HiddenClosureEnvironment,
            capture_count: 1,
            components,
            result,
            state,
            ..
        })) => Ok((
            (0..components.len()).map(|i| components[i]).collect(),
            *result,
            *state,
        )),
        Ok(_) => Err("not a hidden Iterate equation".into()),
        Err(error) => Err(format!("{error:?}")),
    }
}

fn check(name: &'static str, text: &'static str, expect: Expect) {
    let input = FpreNestedSource::new(text);
    let case = TextualCase {
        name,
        path: &input.path,
        text,
        sha256: "bytes checked directly by typed_text",
    };
    let (left, right) = match (typed_text(&case), typed_text(&case)) {
        (Ok(left), Ok(right)) => (left, right),
        (left, _) => {
            let error = left.err();
            println!("CP009_F01 case={name} derive=Refused error={error:?}");
            assert!(
                matches!(expect, Expect::Refused),
                "{name}: genuine derivation must succeed: {error:?}"
            );
            return;
        }
    };
    check_typed_join(&left, &right);
    let module = left.module();
    let records = module
        .iterate_semantic_authorities
        .iter()
        .filter_map(|(node, record)| record.clone().map(|record| (node, record)))
        .collect::<Vec<_>>();
    let iterates = module
        .graph
        .nodes
        .iter()
        .filter(|(_, node)| matches!(node, MonoCatNode::CatIterate { .. }))
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    println!(
        "CP009_F01 case={name} iterate_nodes={} hidden_records={}",
        iterates.len(),
        records.len()
    );
    let expected_components = records.first().map(|(_, record)| {
        let mut components = record.capture_prefix().to_vec();
        leaves(module, record.state(), &mut components);
        (components, record.result(), record.state())
    });
    let record_state = records
        .first()
        .map(|(_, record)| shape(module, record.state()));
    if let Some((node, record)) = records.first() {
        println!(
            "CP009_F01 case={name} record_state={record_state:?} result={}",
            shape(module, record.result())
        );
        // The producer's own relation: continue is the state object itself.
        assert_eq!(record.iterate(), *node);
        assert_eq!(record.kind(), IterateCaptureKind::HiddenClosureEnvironment);
        assert_eq!(record.capture_prefix().len(), 1);
        assert_eq!(record.step_exit(), record.result());
        assert_eq!(record.step_continue(), record.state());
        assert_eq!(module.definitions[record.owner()].root, *node);
    }
    let public = Linker::new().link_effect_audited(&input.path);
    let public_error = public.as_ref().err().map(|error| format!("{error:#}"));
    let i3b = match iterates.as_slice() {
        [node] => i3b_equation(right.clone(), *node),
        _ => Err("not exactly one Iterate node".into()),
    };
    let claims = ClaimRequest::NoExplicitClaims;
    let (mut a, mut b) = (None, None);
    let v4 = paired_inputs::finalize_v4(
        left,
        &claims,
        EffectAuditPreparationBudgets::default(),
        &mut a,
    );
    let v5 = paired_inputs::finalize_v5(
        selected_entry(right, None),
        &claims,
        Limits::default(),
        &mut b,
    );
    let v4_stage = v4.as_ref().err().map(|(stage, _)| *stage);
    let v5_stage = v5.as_ref().err().map(|(stage, _)| *stage);
    println!(
        "CP009_F01 case={name} V4={:?} I3B={:?} V5={:?} PUBLIC={public_error:?}",
        v4.as_ref().err(),
        i3b.as_ref().err(),
        v5.as_ref().err()
    );
    let mismatch = format!(
        "{:?}",
        crate::compiler::effect_resolution::CallableResolutionError::CombinedControlResolution(
            crate::compiler::effect_preparation::effect_control::ControlResolutionError::IterateCaptureStateMismatch
                .to_string()
        )
    );
    match expect {
        Expect::Admitted(state) => {
            let (components, result, again) =
                expected_components.expect("admitted subject has a hidden record");
            assert_eq!(records.len(), 1, "{name}: one hidden Iterate record");
            assert_eq!(
                record_state.as_deref(),
                Some(state),
                "{name}: producer state"
            );
            // The reported refusal first: EA-3D on the production consumer.
            assert!(
                v4_passed_ea3d(v4_stage),
                "{name}: V4 refused at {v4_stage:?}: {:?}",
                v4.as_ref().err()
            );
            assert_eq!(
                i3b,
                Ok((components, result, again)),
                "{name}: I3-B hidden Iterate equation"
            );
            assert!(
                v5_passed_ea3d(v5_stage),
                "{name}: V5 refused at {v5_stage:?}: {:?}",
                v5.as_ref().err()
            );
            assert!(
                !public_error
                    .as_deref()
                    .is_some_and(|error| error.contains("evolving-state authority is inconsistent")),
                "{name}: the path-only production entry still refuses the state: {public_error:?}"
            );
        }
        Expect::Refused => {
            assert!(!v4_passed_ea3d(v4_stage), "{name}: V4 admitted the state");
            assert!(!v5_passed_ea3d(v5_stage), "{name}: V5 admitted the state");
            assert!(i3b.is_err(), "{name}: I3-B admitted the state");
            if v4_stage == Some("EA-3D") {
                assert_eq!(
                    v4.as_ref().err().unwrap().1,
                    mismatch,
                    "{name}: EA-3D boundary"
                );
            }
        }
    }
}

#[test]
fn cp009_f01_w1_left_nested_triple_state_is_admitted_at_both_consumers() {
    on_route_stack(|| {
        check(
            "W1_left_nested",
            W1_LEFT_NESTED,
            Expect::Admitted("((I64, I64), I64)"),
        )
    });
}

/// Pins both boundaries, not the fix, so it holds with or without CP009. When
/// either moves, W2 can return to `Expect::Admitted("((I64, I64), I64)")`.
#[test]
fn cp009_f01_w2_two_parameter_pair_first_state_is_not_formed_today() {
    on_route_stack(|| {
        let top = FpreNestedSource::new(W2_TOP_LEVEL);
        let case = TextualCase {
            name: "W2_top_level",
            path: &top.path,
            text: W2_TOP_LEVEL,
            sha256: "bytes checked directly by typed_text",
        };
        let typed = typed_text(&case).expect("W2 top-level form derives");
        let module = typed.module();
        let iterates = module
            .graph
            .nodes
            .values()
            .filter(|node| matches!(node, MonoCatNode::CatIterate { .. }))
            .count();
        let records = module
            .iterate_semantic_authorities
            .values()
            .filter(|record| record.is_some())
            .count();
        println!("CP009_F01 case=W2_top_level iterate_nodes={iterates} hidden_records={records}");
        assert_eq!(
            (iterates, records),
            (0, 0),
            "W2 top-level: the selected Iterate is unary"
        );

        let nested = FpreNestedSource::new(W2_NESTED);
        let case = TextualCase {
            name: "W2_nested",
            path: &nested.path,
            text: W2_NESTED,
            sha256: "bytes checked directly by typed_text",
        };
        let stage = typed_text(&case).err().map(|(stage, _)| stage);
        println!("CP009_F01 case=W2_nested refused_at={stage:?}");
        assert_eq!(
            stage,
            Some("Source.semantic-derive"),
            "W2 nested: refused at derivation, before any Iterate consumer"
        );
    });
}

#[test]
fn cp009_f01_unit_leaf_state_is_admitted_at_both_consumers() {
    on_route_stack(|| check("unit_leaf", UNIT_LEAF, Expect::Admitted("(Unit, I64)")));
}

#[test]
fn cp009_f01_scalar_countdown_is_unchanged() {
    on_route_stack(|| check("countdown", COUNTDOWN, Expect::Admitted("I64")));
}

#[test]
fn cp009_f01_two_leaf_control_is_unchanged() {
    on_route_stack(|| check("two_leaf", TWO_LEAF, Expect::Admitted("(I64, I64)")));
}

#[test]
fn cp009_f01_unit_only_state_stays_refused() {
    on_route_stack(|| check("unit_only", UNIT_ONLY, Expect::Refused));
}

#[test]
fn cp009_f01_right_nested_state_stays_refused() {
    on_route_stack(|| check("right_nested", RIGHT_NESTED, Expect::Refused));
}
