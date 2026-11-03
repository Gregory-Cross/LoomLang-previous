// SOURCE adopted Case-edge ruling: actual explicit H/payload/U/V parameters.
// Complete ordinary-walk positives precede derived mutation controls.
use super::*;
fn parameter_case_candidate(order: bool, source_order: bool) -> CallerCaseCandidate {
    let mut c = caller_case_candidate(order, source_order);
    let checked = result(&c.f);
    let h = checked.owner();
    let group = checked.descriptor().clone();
    let original = checked.tuple().to_vec();
    drop(checked);
    let id = c.f.p.w.declaration.function;
    let join = c.f.p.w.declaration.destination;
    let default = match &c.f.p.w.module.functions[id].blocks[join]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Switch { default_target, .. } => *default_target,
        _ => panic!(),
    };
    let targets = [
        (c.left, Some(SumVariant::Left), Some(c.left_consume)),
        (c.right, Some(SumVariant::Right), Some(c.right_consume)),
        (default, None, None),
    ];
    let f = &mut c.f.p.w.module.functions[id];
    let atom_count = f.ownership_provenance.atoms.len();
    let token_count = f.ownership_provenance.tokens.len();
    let region_count = f.ownership_provenance.regions.len();
    let phi_count = f.ownership_provenance.phis.len();
    let mut edge_arguments = Vec::new();
    for (target, variant, consume_instruction) in targets {
        let mut sources = vec![original[0]];
        if let Some(variant) = variant {
            sources.extend(
                original[group.layout.variant_regions[variant.ordinal()]
                    .component_range
                    .clone()]
                .iter()
                .copied(),
            );
        }
        sources.extend([c.f.p.w.declaration.unrelated, c.f.p.v]);
        let mut tuple = original.clone();
        let mut aliases = Vec::new();
        for &source in &sources {
            let (representation, lir_type, ownership, environment_origin, ownership_atom) = {
                let data = &f.values[source];
                (
                    data.representation,
                    data.lir_type,
                    data.ownership,
                    data.environment_origin,
                    data.ownership_atom,
                )
            };
            let mut b = LirFunctionBuilder::new(f);
            let value =
                b.append_block_parameter(target, representation, lir_type, SourceAnchor::default());
            b.set_value_ownership(value, ownership);
            b.set_environment_origin(value, environment_origin);
            b.function_mut().values[value].ownership_atom = ownership_atom;
            aliases.push(value);
        }
        tuple[0] = aliases[0];
        if let Some(variant) = variant {
            for (offset, lane) in group.layout.variant_regions[variant.ordinal()]
                .component_range
                .clone()
                .enumerate()
            {
                tuple[lane] = aliases[1 + offset];
            }
        }
        let fields = tuple.iter().map(|v| f.values[*v].ownership_atom).collect();
        let bundle = f.ownership_provenance.record_bundle_with_field_atoms(
            tuple.iter().copied().collect(),
            group.layout.representation,
            Some(h),
            fields,
        );
        if let Some(instruction) = consume_instruction {
            let Instruction::ConsumeSumVariant { consume, values } =
                &mut f.instructions[instruction].operation
            else {
                panic!()
            };
            let variant = variant.unwrap();
            *values = tuple[group.layout.variant_regions[variant.ordinal()]
                .component_range
                .clone()]
            .iter()
            .copied()
            .collect();
            // SOURCE same real declaration/child/H, now its actual target bundle.
            f.ownership_provenance.sum_consumes[*consume].source_bundle = bundle;
            for instruction in f.blocks[target].instructions.clone() {
                if let Instruction::Release { value } = &mut f.instructions[instruction].operation {
                    if *value == c.f.p.w.declaration.unrelated {
                        *value = aliases[aliases.len() - 2];
                    } else if *value == c.f.p.v {
                        *value = aliases[aliases.len() - 1];
                    }
                }
            }
        } else {
            let Terminator::AbortInvalidSumTag { observed_tag, .. } =
                &mut f.blocks[target].terminator.as_mut().unwrap().operation
            else {
                panic!()
            };
            *observed_tag = aliases[0];
        }
        edge_arguments.push(sources);
    }
    let Terminator::Switch {
        arms, default_args, ..
    } = &mut f.blocks[join].terminator.as_mut().unwrap().operation
    else {
        panic!()
    };
    arms[0].args = edge_arguments[0].iter().copied().collect();
    arms[1].args = edge_arguments[1].iter().copied().collect();
    *default_args = edge_arguments[2].iter().copied().collect();
    assert_eq!(
        (
            f.ownership_provenance.atoms.len(),
            f.ownership_provenance.tokens.len(),
            f.ownership_provenance.regions.len(),
            f.ownership_provenance.phis.len()
        ),
        (atom_count, token_count, region_count, phi_count)
    );
    assert_eq!(f.blocks.len(), 7);
    c
}
#[test]
fn parameter_case_pre_shape_gate_and_original_bundle_replay() {
    for order in [false, true] {
        for source_order in [false, true] {
            let c = parameter_case_candidate(order, source_order);
            let id = c.f.p.w.declaration.function;
            let error = crate::lir::validator::LirValidator::validate(&c.f.p.w.module).unwrap_err();
            println!(
                "SOURCE parameter Case ordinary FIRST pre-shape diagnostic order={order} source_order={source_order}: {error:#}"
            );
            assert!(
                error.chain().any(|e| matches!(
                    e.downcast_ref::<ProvenanceError>(),
                    Some(ProvenanceError::ManagedBundleHasNoAtom(_))
                )),
                "SOURCE STOP: another ordinary pre-shape guard refused the parameter witness"
            );
            let replay = crate::lir::ownership_validator::case_transport_bundle_replay_probe(
                &c.f.p.w.module,
                id,
            );
            if let Err(error) = &replay {
                println!("SOURCE parameter Case ordinary FIRST bundle replay refusal: {error:#}");
            }
            assert_eq!(replay.unwrap(), 1);
        }
    }
}
#[test]
fn parameter_case_edges_have_exact_same_atom_owner_vectors() {
    let c = parameter_case_candidate(false, false);
    let f = &c.f.p.w.module.functions[c.f.p.w.declaration.function];
    let Terminator::Switch {
        discriminant,
        arms,
        default_target,
        default_args,
    } = &f.blocks[c.f.p.w.declaration.destination]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        panic!()
    };
    assert_eq!(*discriminant, f.instructions[c.f.call].results[0]);
    for (target, arguments) in arms
        .iter()
        .map(|a| (a.target, a.args.as_slice()))
        .chain(std::iter::once((*default_target, default_args.as_slice())))
    {
        let params = &f.blocks[target].params;
        assert_eq!(params.len(), arguments.len());
        let owners = params
            .iter()
            .filter(|v| matches!(f.values[**v].ownership, ValueOwnership::Owned { .. }))
            .count();
        assert_eq!(owners, 3);
        for (&source, &parameter) in arguments.iter().zip(params) {
            assert_eq!(f.values[source].ownership, f.values[parameter].ownership);
            assert_eq!(
                f.values[source].ownership_atom,
                f.values[parameter].ownership_atom
            );
            assert_eq!(
                f.values[source].representation,
                f.values[parameter].representation
            );
        }
    }
    crate::lir::ownership_validator::case_transport_ordinary_edge_disposition_probe(
        &c.f.p.w.module,
        c.f.p.w.declaration.function,
        c.f.p.w.declaration.destination,
    )
    .unwrap();
    println!(
        "SOURCE parameter Case actual three edges: ordinary disposition/arity/actions accepted; full walks are a separate row"
    );
}

#[test]
fn parameter_case_derived_carrier_and_actual_alias_guards() {
    let c = parameter_case_candidate(false, false);
    let n = crate::lir::ownership_validator::case_transport_checked_map_probe(
        &c.f.p.w.module,
        c.f.p.w.declaration.function,
        c.f.call,
        c.f.helper,
        c.f.protocol,
    )
    .unwrap();
    assert_eq!(n, 3);
}

#[test]
fn parameter_case_complete_two_history_ordinary_walks_and_reports() {
    for order in [false, true] {
        for source_order in [false, true] {
            let c = parameter_case_candidate(order, source_order);
            let done = crate::lir::ownership_validator::validate_parameter_case_after_shapes(
                &c.f.p.w.module,
                pair_declaration(&c.f.p),
                c.f.helper,
                c.f.protocol,
                c.f.call,
            )
            .unwrap();
            assert_eq!(done.reports().len(), 2);
            for (report, history) in done.reports().iter().zip(done.histories()) {
                let call_site = crate::lir::ownership_validator::FailureSite::Instruction {
                    block: c.f.p.w.declaration.destination,
                    instruction: c.f.call,
                };
                let fuel = report
                    .pre_execution_sites()
                    .iter()
                    .find(|s| s.site == call_site)
                    .unwrap();
                assert_eq!(fuel.actions, history.before_cleanup());
                let failure = report
                    .failure_sites()
                    .iter()
                    .find(|s| s.site() == call_site)
                    .unwrap();
                assert_eq!(failure.actions(), history.after_argument_cleanup());
                assert_eq!(report.exceptional_terminals().len(), 1);
                assert!(report.exceptional_terminals()[0].actions().is_empty());
                assert!(report.exceptional_terminals()[0].cleanup_plan().is_none());
                for block in [c.left, c.right] {
                    let terminal = report
                        .pre_execution_sites()
                        .iter()
                        .find(|s| {
                            s.site
                                == crate::lir::ownership_validator::FailureSite::Terminator {
                                    block,
                                }
                        })
                        .unwrap();
                    assert!(terminal.actions.is_empty());
                }
                println!(
                    "SOURCE COMPLETE G3 history={:?} beforecall={:?} afterarguments={:?} preexecution={} failures={} normal={} exceptional={}",
                    history.edge(),
                    fuel.actions,
                    failure.actions(),
                    report.pre_execution_sites().len(),
                    report.failure_sites().len(),
                    report.normal_terminals().len(),
                    report.exceptional_terminals().len()
                );
            }
        }
    }
}

// SOURCE controls start from a successful complete two-history observation.
fn complete_control(c: &CallerCaseCandidate) -> Result<(), String> {
    crate::lir::ownership_validator::validate_parameter_case_after_shapes(
        &c.f.p.w.module,
        pair_declaration(&c.f.p),
        c.f.helper,
        c.f.protocol,
        c.f.call,
    )
    .map(|done| assert_eq!(done.reports().len(), 2))
    .map_err(|error| format!("{error:#}"))
}
fn expect_control(c: &CallerCaseCandidate, name: &str, required: &str) {
    match complete_control(c) {
        Err(error) => {
            println!("SOURCE CONTROL {name} first={error}");
            assert!(
                error.contains(required),
                "SOURCE EARLIER_OR_DIFFERENT_GUARD {name}: expected {required}, actual {error}"
            );
        }
        Ok(()) => {
            panic!("SOURCE UNEXPECTED_ACCEPT {name}: two complete reports returned after mutation")
        }
    }
}
#[test]
fn parameter_case_control_terminator_wrong_variant_payload() {
    let mut c = parameter_case_candidate(false, false);
    complete_control(&c).unwrap();
    let id = c.f.p.w.declaration.function;
    let f = &c.f.p.w.module.functions[id];
    let join = c.f.p.w.declaration.destination;
    let Terminator::Switch { arms, .. } = &f.blocks[join].terminator.as_ref().unwrap().operation
    else {
        panic!()
    };
    let payload_sources = arms
        .iter()
        .map(|a| a.args[1..a.args.len() - 2].to_vec())
        .collect::<Vec<_>>();
    let (block, value) = [(c.left, 1usize), (c.right, 0usize)]
        .into_iter()
        .find_map(|(block, other)| {
            payload_sources[other]
                .iter()
                .copied()
                .find(|v| {
                    f.values[*v].lir_type == LirType::I64
                        && f.values[*v].ownership == ValueOwnership::Trivial
                })
                .map(|v| (block, v))
        })
        .expect("SOURCE wrong-variant scalar control requires actual I64 payload");
    let Terminator::Return { values } = &mut c.f.p.w.module.functions[id].blocks[block]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    values[0] = value;
    expect_control(
        &c,
        "terminator wrong-variant actual H payload",
        "result-tag guard",
    );
}
#[test]
fn parameter_case_control_stale_group_scalar_at_terminator() {
    for order in [false, true] {
        let mut c = parameter_case_candidate(order, false);
        complete_control(&c).unwrap();
        let id = c.f.p.w.declaration.function;
        let stale = c
            .f
            .p
            .w
            .declaration
            .members
            .iter()
            .copied()
            .find(|v| {
                c.f.p.w.module.functions[id].values[*v].lir_type == LirType::I64
                    && c.f.p.w.module.functions[id].values[*v].ownership == ValueOwnership::Trivial
            })
            .unwrap();
        let Terminator::Return { values } = &mut c.f.p.w.module.functions[id].blocks[c.left]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        else {
            panic!()
        };
        values[0] = stale;
        let first = complete_control(&c).unwrap_err();
        println!("SOURCE CONTROL stale S scalar terminator order={order} first={first}");
        assert!(
            first.contains("used after its ownership token was consumed")
                || first.contains("stale known-empty marker")
        );
    }
}
#[test]
fn parameter_case_control_actual_edge_arity() {
    let mut c = parameter_case_candidate(false, false);
    complete_control(&c).unwrap();
    let id = c.f.p.w.declaration.function;
    let join = c.f.p.w.declaration.destination;
    let Terminator::Switch { arms, .. } = &mut c.f.p.w.module.functions[id].blocks[join]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    arms[0].args.pop();
    let ordinary = crate::lir::validator::LirValidator::validate(&c.f.p.w.module).unwrap_err();
    if ordinary.chain().any(|e| {
        matches!(
            e.downcast_ref::<ProvenanceError>(),
            Some(ProvenanceError::ManagedBundleHasNoAtom(_))
        )
    }) {
        expect_control(
            &c,
            "Case actual edge arity after known-empty gate",
            "Case actual edge arity differs",
        );
    } else {
        assert!(
            matches!(
                ordinary.chain().find_map(
                    |error| error.downcast_ref::<crate::lir::validator::LirStructuralError>()
                ),
                Some(crate::lir::validator::LirStructuralError::CfgArgumentCountMismatch { .. })
            ),
            "SOURCE unknown earlier arity status: {ordinary:#}"
        );
        expect_control(&c, "ordinary CfgArgumentCountMismatch is first", "supplies");
    }
}
#[test]
fn parameter_case_control_swapped_uv_bindings() {
    let mut c = parameter_case_candidate(false, false);
    complete_control(&c).unwrap();
    let id = c.f.p.w.declaration.function;
    let join = c.f.p.w.declaration.destination;
    let Terminator::Switch { arms, .. } = &mut c.f.p.w.module.functions[id].blocks[join]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    let n = arms[0].args.len();
    arms[0].args.swap(n - 2, n - 1);
    expect_control(
        &c,
        "Case swapped U/V actual bindings",
        "Case parameter provenance differs",
    );
}
#[test]
fn parameter_case_control_old_input_tag_refinement() {
    let mut c = parameter_case_candidate(false, false);
    complete_control(&c).unwrap();
    let id = c.f.p.w.declaration.function;
    let join = c.f.p.w.declaration.destination;
    let old = c.f.p.w.declaration.members[0];
    let Terminator::Switch { discriminant, .. } = &mut c.f.p.w.module.functions[id].blocks[join]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    *discriminant = old;
    expect_control(
        &c,
        "old S tag cannot refine H",
        "Case actual result tag/refinement differs",
    );
}
#[test]
fn parameter_case_control_default_uses_actual_parameter_tag() {
    let mut c = parameter_case_candidate(false, false);
    complete_control(&c).unwrap();
    let id = c.f.p.w.declaration.function;
    let join = c.f.p.w.declaration.destination;
    let tag = c.f.p.w.module.functions[id].instructions[c.f.call].results[0];
    let Terminator::Switch { default_target, .. } = c.f.p.w.module.functions[id].blocks[join]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        panic!()
    };
    let Terminator::AbortInvalidSumTag { observed_tag, .. } = &mut c.f.p.w.module.functions[id]
        .blocks[default_target]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    *observed_tag = tag;
    expect_control(
        &c,
        "default original tag cannot replace transported parameter",
        "Case default actual tag/layout differs",
    );
}
#[test]
fn parameter_case_control_stale_incoming_group_in_case_instruction() {
    for order in [false, true] {
        let mut c = parameter_case_candidate(order, false);
        complete_control(&c).unwrap();
        let id = c.f.p.w.declaration.function;
        let stale =
            c.f.p
                .w
                .declaration
                .members
                .iter()
                .copied()
                .find(|value| {
                    let data = &c.f.p.w.module.functions[id].values[*value];
                    data.lir_type == LirType::I64 && data.ownership == ValueOwnership::Trivial
                })
                .unwrap();
        let i = c.f.p.w.module.functions[id].blocks[c.left]
            .instructions
            .iter()
            .copied()
            .find(|i| {
                matches!(
                    c.f.p.w.module.functions[id].instructions[*i].operation,
                    Instruction::IConst { .. }
                )
            })
            .unwrap();
        c.f.p.w.module.functions[id].instructions[i].operation = Instruction::IAddWrapping {
            lhs: stale,
            rhs: stale,
        };
        let first = complete_control(&c).unwrap_err();
        println!("SOURCE CONTROL stale S in Case instruction order={order} first={first}");
        assert!(
            first.contains("used after its ownership token was consumed")
                || first.contains("stale known-empty marker")
        );
    }
}

#[test]
fn parameter_case_control_spent_trivial_lane_cannot_leave_switch_edge() {
    for order in [false, true] {
        let mut c = parameter_case_candidate(order, false);
        complete_control(&c).unwrap();
        let id = c.f.p.w.declaration.function;
        let join = c.f.p.w.declaration.destination;
        let stale =
            c.f.p
                .w
                .declaration
                .members
                .iter()
                .copied()
                .find(|value| {
                    let data = &c.f.p.w.module.functions[id].values[*value];
                    data.lir_type == LirType::I64 && data.ownership == ValueOwnership::Trivial
                })
                .unwrap();
        let f = &mut c.f.p.w.module.functions[id];
        let counts = (
            f.ownership_provenance.atoms.len(),
            f.ownership_provenance.tokens.len(),
            f.ownership_provenance.regions.len(),
            f.ownership_provenance.phis.len(),
        );
        let (representation, lir_type, ownership, environment_origin, ownership_atom) = {
            let data = &f.values[stale];
            (
                data.representation,
                data.lir_type,
                data.ownership,
                data.environment_origin,
                data.ownership_atom,
            )
        };
        let alias = {
            let mut builder = LirFunctionBuilder::new(f);
            let alias = builder.append_block_parameter(
                c.left,
                representation,
                lir_type,
                SourceAnchor::default(),
            );
            builder.set_value_ownership(alias, ownership);
            builder.set_environment_origin(alias, environment_origin);
            builder.function_mut().values[alias].ownership_atom = ownership_atom;
            alias
        };
        let Terminator::Switch { arms, .. } =
            &mut f.blocks[join].terminator.as_mut().unwrap().operation
        else {
            panic!()
        };
        arms[0].args.push(stale);
        let Terminator::Return { values } =
            &mut f.blocks[c.left].terminator.as_mut().unwrap().operation
        else {
            panic!()
        };
        values[0] = alias;
        assert_eq!(
            counts,
            (
                f.ownership_provenance.atoms.len(),
                f.ownership_provenance.tokens.len(),
                f.ownership_provenance.regions.len(),
                f.ownership_provenance.phis.len(),
            )
        );
        let first = complete_control(&c).unwrap_err();
        println!("SOURCE CONTROL G16-02 extra Left Switch argument order={order} first={first}");
        if order {
            assert_eq!(first, "G3 stale known-empty marker");
        } else {
            assert_eq!(
                first,
                format!(
                    "value {} is used after its ownership token was consumed",
                    stale.as_u32()
                )
            );
        }
    }
}
