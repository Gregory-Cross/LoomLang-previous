use super::*;
use crate::pcg::callable_topology::EnvironmentConsumption;
use smallvec::smallvec;

// ---------------------------------------------------------------------------
// The lattice
// ---------------------------------------------------------------------------

#[test]
fn classes_round_trip_and_name_the_target_table() {
    for class in UsageClass::ALL {
        assert_eq!(class.capability().class(), class);
    }
    assert_eq!(UsageCapability::UNRESTRICTED.class(), UsageClass::Unrestricted);
    assert_eq!(UsageCapability::AFFINE.class(), UsageClass::Affine);
    assert_eq!(UsageCapability::RELEVANT.class(), UsageClass::Relevant);
    assert_eq!(UsageCapability::LINEAR.class(), UsageClass::Linear);
    // TARGET-EFFECT-004's obligations, one per class.
    assert_eq!(UsageClass::Affine.obligation(), "at most one consumption; authorized discard permitted");
    assert_eq!(UsageClass::Linear.obligation(), "exactly one authorized consumption/discharge");
}

#[test]
fn the_order_is_a_lattice_with_linear_bottom_and_unrestricted_top() {
    let all = UsageClass::ALL.map(UsageClass::capability);
    for a in all {
        assert!(a.le(a), "reflexive");
        assert!(UsageCapability::LINEAR.le(a), "linear is the bottom");
        assert!(a.le(UsageCapability::UNRESTRICTED), "unrestricted is the top");
        for b in all {
            if a.le(b) && b.le(a) {
                assert_eq!(a, b, "antisymmetric");
            }
            // meet is the greatest lower bound, join the least upper bound
            let meet = a.meet(b);
            let join = a.join(b);
            assert!(meet.le(a) && meet.le(b));
            assert!(a.le(join) && b.le(join));
            for c in all {
                if a.le(b) && b.le(c) {
                    assert!(a.le(c), "transitive");
                }
                if c.le(a) && c.le(b) {
                    assert!(c.le(meet));
                }
                if a.le(c) && b.le(c) {
                    assert!(join.le(c));
                }
            }
        }
    }
    assert!(!UsageClass::Affine.le(UsageClass::Relevant));
    assert!(!UsageClass::Relevant.le(UsageClass::Affine));
    assert_eq!(
        UsageCapability::AFFINE.meet(UsageCapability::RELEVANT),
        UsageCapability::LINEAR
    );
    assert_eq!(
        UsageCapability::AFFINE.join(UsageCapability::RELEVANT),
        UsageCapability::UNRESTRICTED
    );
}

#[test]
fn use_ranges_demand_exactly_the_capability_each_class_lacks() {
    use Multiplicity::*;
    let range = |min, max| UseRange { min, max };
    // exactly once: any class may be used so
    assert_eq!(range(One, One).demand(), UsageCapability::LINEAR);
    // possibly dropped: needs Discardable
    assert_eq!(range(Zero, One).demand(), UsageCapability::AFFINE);
    // possibly copied, never dropped: needs Duplicable
    assert_eq!(range(One, Many).demand(), UsageCapability::RELEVANT);
    assert_eq!(range(Zero, Many).demand(), UsageCapability::UNRESTRICTED);
    for class in UsageClass::ALL {
        let capability = class.capability();
        assert!(capability.satisfies(range(One, One).demand()));
        assert_eq!(capability.satisfies(range(Zero, Zero).demand()), capability.discardable);
        assert_eq!(capability.satisfies(range(Many, Many).demand()), capability.duplicable);
    }
    assert_eq!(One.add(One), Many);
    assert_eq!(Zero.add(One), One);
    assert_eq!(UseRange::ONCE.add(UseRange::NONE), UseRange::ONCE);
    assert_eq!(UseRange::ONCE.join(UseRange::NONE), range(Zero, One));
}

// ---------------------------------------------------------------------------
// Value-space derivation
// ---------------------------------------------------------------------------

fn facts(guarantee: UsageCapability) -> ProtocolUsageFacts {
    ProtocolUsageFacts {
        guarantee,
        environment: EnvironmentConsumption::Borrowed,
    }
}

#[test]
fn builtin_products_sums_and_callables_derive_as_the_specification_states() {
    let mut objects = PrimaryMap::new();
    let unit = objects.push(SemanticObject::Unit);
    let int = objects.push(SemanticObject::I64);
    let boolean = objects.push(SemanticObject::Bool);
    let open = CallableEntrySignatureId::new(0);
    let affine = CallableEntrySignatureId::new(1);
    let callable = objects.push(SemanticObject::Callable(open));
    let affine_callable = objects.push(SemanticObject::Callable(affine));
    let pair = objects.push(SemanticObject::Product(smallvec![int, boolean]));
    let pair_with_callable = objects.push(SemanticObject::Product(smallvec![int, callable]));
    let empty = objects.push(SemanticObject::Product(smallvec![]));
    let either = objects.push(SemanticObject::Sum(smallvec![unit, affine_callable]));
    let protocol = |signature: CallableEntrySignatureId| match signature.index() {
        0 => Some(facts(UsageCapability::LINEAR)),
        1 => Some(facts(UsageCapability::AFFINE)),
        _ => None,
    };
    let mut evidence = UnitEquivalenceEvidence::default();
    evidence.issue(empty, SemanticObject::Product(smallvec![]));
    let derived = derive_value_space_capabilities(&objects, protocol, &evidence).unwrap();
    for (object, rule) in [
        (unit, CapabilityRule::BuiltinUnit),
        (int, CapabilityRule::BuiltinI64),
        (boolean, CapabilityRule::BuiltinBool),
    ] {
        assert_eq!(derived.get(object), Some(UsageCapability::UNRESTRICTED));
        assert_eq!(derived.rule(object), Some(rule));
    }
    assert_eq!(derived.rule(unit).unwrap().identity(), "loom.usage.builtin-v1.unit");
    assert_eq!(derived.get(pair), Some(UsageCapability::UNRESTRICTED));
    // A callable is a boundary: its protocol's guarantee, not its domain.
    assert_eq!(derived.get(callable), Some(UsageCapability::LINEAR));
    assert_eq!(derived.get(pair_with_callable), Some(UsageCapability::LINEAR));
    assert_eq!(derived.get(empty), Some(UsageCapability::UNRESTRICTED));
    assert_eq!(derived.rule(empty), Some(CapabilityRule::EmptyProductAsUnit));
    assert_eq!(derived.get(either), Some(UsageCapability::AFFINE));
}

#[test]
fn missing_authority_and_empty_coproducts_fail_closed() {
    let mut objects = PrimaryMap::new();
    let callable = objects.push(SemanticObject::Callable(CallableEntrySignatureId::new(7)));
    assert_eq!(
        derive_value_space_capabilities(&objects, |_| None, &UnitEquivalenceEvidence::default()),
        Err(CapabilityDerivationRefusal::MissingProtocol {
            object: callable,
            protocol: CallableEntrySignatureId::new(7)
        })
    );
    let mut objects = PrimaryMap::new();
    let never = objects.push(SemanticObject::Sum(smallvec![]));
    assert_eq!(
        derive_value_space_capabilities(&objects, |_| None, &UnitEquivalenceEvidence::default()),
        Err(CapabilityDerivationRefusal::EmptyCoproduct(never))
    );
    let mut objects = PrimaryMap::new();
    objects.push(SemanticObject::Product(smallvec![SemanticObjectId::new(9)]));
    assert_eq!(
        derive_value_space_capabilities(&objects, |_| None, &UnitEquivalenceEvidence::default()),
        Err(CapabilityDerivationRefusal::UnknownObject(SemanticObjectId::new(9)))
    );
}

#[test]
fn recursive_value_spaces_take_the_greatest_fixed_point() {
    // List<I64> = Unit + (I64 x List<I64>): Duplicable and Discardable iff I64 is.
    let mut objects = PrimaryMap::new();
    let unit = objects.push(SemanticObject::Unit);
    let int = objects.push(SemanticObject::I64);
    let list = SemanticObjectId::new(2);
    let cell = SemanticObjectId::new(3);
    assert_eq!(objects.push(SemanticObject::Sum(smallvec![unit, cell])), list);
    assert_eq!(objects.push(SemanticObject::Product(smallvec![int, list])), cell);
    // List<F> where F's protocol guarantees only Discardable: affine.
    let affine = objects.push(SemanticObject::Callable(CallableEntrySignatureId::new(0)));
    let affine_list = SemanticObjectId::new(5);
    let affine_cell = SemanticObjectId::new(6);
    assert_eq!(objects.push(SemanticObject::Sum(smallvec![unit, affine_cell])), affine_list);
    assert_eq!(
        objects.push(SemanticObject::Product(smallvec![affine, affine_list])),
        affine_cell
    );
    let derived =
        derive_value_space_capabilities(
            &objects,
            |_| Some(facts(UsageCapability::AFFINE)),
            &UnitEquivalenceEvidence::default(),
        )
        .unwrap();
    assert_eq!(derived.get(list), Some(UsageCapability::UNRESTRICTED));
    assert_eq!(derived.get(affine_list), Some(UsageCapability::AFFINE));
    assert!(derived.iterations >= 2);
}

#[test]
fn structure_shapes_get_semantic_rules_or_fail_closed() {
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    let mut graph = StructureGraph::new();
    let int = graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::I64));
    let boolean = graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::Bool));
    let float = graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::F64));
    let closure = graph.nodes.push(ConcreteStructure::Closure);
    let pair = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec![int, boolean],
    });
    let with_closure = graph.nodes.push(ConcreteStructure::Sum {
        variants: smallvec![int, closure],
    });
    let with_float = graph.nodes.push(ConcreteStructure::Product {
        fields: smallvec![int, float],
    });
    let never = graph.nodes.push(ConcreteStructure::Sum {
        variants: smallvec![],
    });
    let derived = derive_structure_capabilities(&graph, UsageCapability::RELEVANT);
    assert_eq!(derived.get(pair), Ok(UsageCapability::UNRESTRICTED));
    assert_eq!(derived.get(closure), Ok(UsageCapability::RELEVANT));
    assert_eq!(derived.get(with_closure), Ok(UsageCapability::RELEVANT));
    // Machine scalars outside the semantic universe have no capability rule.
    assert_eq!(
        derived.get(with_float),
        Err(StructureCapabilityRefusal::NonSemanticScalar(float))
    );
    assert_eq!(derived.get(never), Err(StructureCapabilityRefusal::EmptyCoproduct(never)));
}

// ---------------------------------------------------------------------------
// End to end: Loom source through EffectAudit into the usage audit
// ---------------------------------------------------------------------------

struct Source {
    directory: std::path::PathBuf,
    path: std::path::PathBuf,
}

impl Source {
    fn new(text: &str) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let directory = std::env::temp_dir().join(format!(
            "loom_usage_lattice_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("main.loom");
        std::fs::write(&path, text).unwrap();
        Self { directory, path }
    }

    fn audit_with(
        &self,
        policy: ProtocolGuaranteePolicy,
    ) -> Result<UsageAuditReport, UsageLinearityRefusal> {
        let program = crate::compiler::linker::Linker::new()
            .link_unclassified(self.path.to_str().unwrap())
            .expect("source links");
        crate::compiler::pipeline::EffectAuditPipeline::run(program)
            .expect("source passes EffectAudit")
            .usage_report_with_policy(policy)
    }

    fn audit(&self) -> Result<UsageAuditReport, UsageLinearityRefusal> {
        let program = crate::compiler::linker::Linker::new()
            .link_unclassified(self.path.to_str().unwrap())
            .expect("source links");
        let effect_audited = crate::compiler::pipeline::EffectAuditPipeline::run(program)
            .expect("source passes EffectAudit");
        match effect_audited.audit_usage() {
            Ok(audited) => Ok(audited.report().clone()),
            Err(refused) => Err(refused.refusal().clone()),
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

fn kinds(refusal: &UsageLinearityRefusal) -> Vec<&'static str> {
    refusal.refusals.iter().map(UsageRefusal::kind).collect()
}

#[test]
fn integer_programs_may_copy_and_drop_freely() {
    // x is used twice and b never: both are Unrestricted I64.
    let report = Source::new(
        "fn{main, {x}, add{first{x, 2}, x}}\n\
         fn{first, {a, b}, a}",
    )
    .audit()
    .unwrap();
    assert_eq!(report.profile, USAGE_PROFILE_IDENTITY);
    assert!(!report.summaries.is_empty());
    let copied = report
        .summaries
        .iter()
        .flat_map(|summary| summary.parameters.iter().chain(&summary.captures))
        .any(|leaf| leaf.mode == ParameterMode::Copied || leaf.consumed.max == Multiplicity::Many);
    let borrowed_capture = report
        .summaries
        .iter()
        .flat_map(|summary| summary.captures.iter())
        .any(|leaf| leaf.capability == UsageCapability::UNRESTRICTED);
    assert!(copied || borrowed_capture, "{report:#?}");
    Source::new("fn{main, {}, 42}").audit().unwrap();
}

#[test]
fn closures_over_integers_pass_through_higher_order_calls() {
    let report = Source::new(
        "fn{main, {x, y}, apply{make_adder{x}, y}}\n\
         fn{apply, {f, arg}, f{arg}}\n\
         fn{make_adder, {x}, fn{inner, {y}, add{x, y}}}",
    )
    .audit()
    .unwrap();
    // apply's last helper borrows f from its environment to invoke it and
    // consumes arg exactly once.
    let invoked = report
        .summaries
        .iter()
        .flat_map(|summary| summary.captures.iter())
        .any(|leaf| leaf.borrowed && leaf.capability == UsageCapability::LINEAR);
    assert!(invoked, "{report:#?}");
}

#[test]
fn a_callable_consumed_twice_is_refused_as_duplication() {
    // f's protocol guarantees nothing (the current uniform record), so f may
    // not be duplicated: returning {f, f} consumes it twice.
    let refusal = Source::new(
        "fn{main, {x}, dup{fn{_, {y}, add{x, y}}}}\n\
         fn{dup, {f}, {f, f}}",
    )
    .audit()
    .unwrap_err();
    assert!(
        refusal.refusals.iter().any(|refusal| matches!(
            refusal,
            UsageRefusal::DuplicatedWithoutAuthority {
                definition,
                value: ValueOrigin::Parameter { .. },
                capability: UsageCapability::LINEAR,
                consumed: UseRange { max: Multiplicity::Many, .. },
            } if !definition.is_empty()
        )),
        "{refusal:#?}"
    );
}

#[test]
fn a_callable_dropped_is_refused_as_discard() {
    let refusal = Source::new(
        "fn{main, {x}, ignore{fn{_, {y}, add{x, y}}}}\n\
         fn{ignore, {f}, 0}",
    )
    .audit()
    .unwrap_err();
    assert!(
        refusal.refusals.iter().any(|refusal| matches!(
            refusal,
            UsageRefusal::DiscardedWithoutAuthority {
                definition,
                value: ValueOrigin::Parameter { .. },
                capability: UsageCapability::LINEAR,
                consumed: UseRange { min: Multiplicity::Zero, .. },
            } if !definition.is_empty()
        )),
        "{refusal:#?}"
    );
    assert!(!kinds(&refusal).contains(&"duplicated-without-authority"), "{refusal:#?}");
}

#[test]
fn moving_a_borrowed_capture_out_of_a_reusable_closure_is_refused() {
    // In the curried helper for `y`, f is a borrowed capture; passing it on by
    // value would let every invocation of the partial closure move it again.
    let refusal = Source::new(
        "fn{main, {x}, pass_on{fn{_, {z}, add{x, z}}, 1}}\n\
         fn{pass_on, {f, y}, keep{f}}\n\
         fn{keep, {g}, g}",
    )
    .audit()
    .unwrap_err();
    assert!(kinds(&refusal).contains(&"borrowed-value-consumed"), "{refusal:#?}");
}

// ---------------------------------------------------------------------------
// Census over the repository's fixtures (run with --ignored --nocapture)
// ---------------------------------------------------------------------------

fn loom_files(root: &std::path::Path, found: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            loom_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "loom") {
            found.push(path);
        }
    }
}

#[test]
#[ignore = "census: prints one line per fixture; run explicitly"]
fn census_of_repository_fixtures() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for directory in [
        "tests/fixtures",
        "tools/tests/semantic_boundary",
        "src/compiler/categorical_elaboration/fixtures",
        "src/pcg/phases/binding/fixtures",
        "src/compiler/backend_regression/fixtures",
        "src/compiler/g080_f02_tests",
    ] {
        loom_files(&root.join(directory), &mut files);
    }
    let handle = std::thread::Builder::new()
        .stack_size(512 * 1024 * 1024)
        .spawn(move || {
            let mut lines = Vec::new();
            for file in &files {
                let relative = file.strip_prefix(root).unwrap().display().to_string();
                let started = std::time::Instant::now();
                let outcome = std::panic::catch_unwind(|| {
                    let program = match crate::compiler::linker::Linker::new()
                        .link_unclassified(file.to_str().unwrap())
                    {
                        Ok(program) => program,
                        Err(error) => {
                            return format!("NOT_LINKED\t{}", first_line(&format!("{error:#}")));
                        }
                    };
                    let effect_audited = match crate::compiler::pipeline::EffectAuditPipeline::run(program) {
                        Ok(effect_audited) => effect_audited,
                        Err(error) => return format!("NOT_EFFECT_AUDITED\t{}", first_line(&format!("{error:?}"))),
                    };
                    let counterfactual = match effect_audited
                        .usage_report_with_policy(ProtocolGuaranteePolicy::CounterfactualUnrestricted)
                    {
                        Ok(_) => "counterfactual=ACCEPTED".to_string(),
                        Err(refusal) => {
                            let mut counts = BTreeMap::<&str, usize>::new();
                            for refusal in &refusal.refusals {
                                *counts.entry(refusal.kind()).or_default() += 1;
                            }
                            format!("counterfactual=REFUSED{counts:?}")
                        }
                    };
                    let outcome = match effect_audited.usage_report() {
                        Ok(report) => {
                            let leaves: usize = report
                                .summaries
                                .iter()
                                .map(|summary| summary.parameters.len() + summary.captures.len())
                                .sum();
                            format!(
                                "ACCEPTED\tdefinitions={} leaves={} iterations={}",
                                report.summaries.len(),
                                leaves,
                                report.summary_iterations
                            )
                        }
                        Err(refusal) => {
                            let mut counts = BTreeMap::<&str, usize>::new();
                            for refusal in &refusal.refusals {
                                *counts.entry(refusal.kind()).or_default() += 1;
                            }
                            let first = refusal
                                .refusals
                                .first()
                                .map(|refusal| first_line(&format!("{refusal:?}")))
                                .unwrap_or_default();
                            format!("REFUSED\t{counts:?}\t{first}")
                        }
                    };
                    format!("{outcome}\t{counterfactual}")
                });
                let outcome = outcome.unwrap_or_else(|_| "PANICKED".into());
                let line = format!(
                    "{relative}\t{outcome}\t{}ms",
                    started.elapsed().as_millis()
                );
                println!("CENSUS\t{line}");
                lines.push(line);
            }
            lines
        })
        .unwrap();
    let lines = handle.join().unwrap();
    assert!(!lines.is_empty());
}

fn first_line(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default();
    line.chars().take(240).collect()
}

#[test]
#[ignore = "debug dump"]
fn dump_closure_bodies() {
    let source = Source::new(
        "fn{main, {x, y}, apply{make_adder{x}, y}}\n\
         fn{apply, {f, arg}, f{arg}}\n\
         fn{make_adder, {x}, fn{inner, {y}, add{x, y}}}",
    );
    let program = crate::compiler::linker::Linker::new()
        .link_unclassified(source.path.to_str().unwrap())
        .unwrap();
    let effect_audited = crate::compiler::pipeline::EffectAuditPipeline::run(program).unwrap();
    let predecessor = effect_audited.debug_predecessor();
    let module = predecessor.module();
    for (definition, data) in module.definitions.iter() {
        println!("DEF {definition:?} {} {:?} params={} root={:?} sig={:?}", data.name, data.kind, data.user_parameter_count, data.root, module.node_signatures[data.root]);
        let mut stack = vec![data.root];
        let mut seen = std::collections::BTreeSet::new();
        while let Some(node) = stack.pop() {
            if !seen.insert(node) { continue; }
            let value = module.graph.get_node(node).unwrap();
            let sig = module.node_signatures[node].clone();
            println!("  {node:?} {value:?} {:?}", sig.map(|s| (s.source, predecessor.structures().nodes[s.source].clone(), s.target, predecessor.structures().nodes[s.target].clone())));
            value.visit_children(|child| stack.push(child));
        }
    }
}

#[test]
fn the_counterfactual_policy_is_opt_in_and_still_checks_constructions() {
    // Default: today's record refuses the dropped callable. Counterfactual:
    // the protocol guarantees Unrestricted and the closure over an integer
    // satisfies it, so it is admitted. Measurement only, never adopted.
    assert_eq!(ProtocolGuaranteePolicy::default(), ProtocolGuaranteePolicy::RequiredFlags);
    let source = Source::new(
        "fn{main, {x}, ignore{fn{_, {y}, add{x, y}}}}\n\
         fn{ignore, {f}, 0}",
    );
    let program = crate::compiler::linker::Linker::new()
        .link_unclassified(source.path.to_str().unwrap())
        .unwrap();
    let effect_audited = crate::compiler::pipeline::EffectAuditPipeline::run(program).unwrap();
    assert!(effect_audited.usage_report().is_err());
    effect_audited
        .usage_report_with_policy(ProtocolGuaranteePolicy::CounterfactualUnrestricted)
        .unwrap();
}

// ---------------------------------------------------------------------------
// Review K72 repairs and their controls
// ---------------------------------------------------------------------------

const FALLBACK: &str = "fn{fallback,{x},add{x,1}}\n";

fn borrowed_copy_refused(refusal: &UsageLinearityRefusal) -> bool {
    refusal.refusals.iter().any(|refusal| {
        matches!(
            refusal,
            UsageRefusal::BorrowedValueConsumed {
                value: ValueOrigin::Capture { .. },
                capability: UsageCapability::LINEAR,
                ..
            }
        )
    })
}

#[test]
fn k72_f01_a_later_arm_borrowed_copy_is_refused_in_both_arm_orders() {
    // The reviewer's control: the static function is in the first arm, the
    // borrowed Linear capture `f` is copied into the join in the later arm.
    for choose in [
        "fn{choose,{f,n},if{eq{n,0},fallback,f}}",
        "fn{choose,{f,n},if{eq{n,0},f,fallback}}",
    ] {
        let text = format!("{FALLBACK}fn{{main,{{x}},choose{{fn{{_,{{y}},add{{x,y}}}},1}}}}\n{choose}");
        let refusal = Source::new(&text).audit().unwrap_err();
        assert!(borrowed_copy_refused(&refusal), "{choose}: {refusal:#?}");
        // Control: with an Unrestricted guarantee the copy is authorized.
        Source::new(&text)
            .audit_with(ProtocolGuaranteePolicy::CounterfactualUnrestricted)
            .unwrap();
    }
}

#[test]
fn k72_f01_nested_joins_check_each_arm_range_exactly() {
    for choose in [
        "fn{choose,{f,n},if{eq{n,0},fallback,if{eq{n,1},fallback,f}}}",
        "fn{choose,{f,n},if{eq{n,0},if{eq{n,1},f,fallback},fallback}}",
    ] {
        let text = format!("{FALLBACK}fn{{main,{{x}},choose{{fn{{_,{{y}},add{{x,y}}}},1}}}}\n{choose}");
        let refusal = Source::new(&text).audit().unwrap_err();
        assert!(borrowed_copy_refused(&refusal), "{choose}: {refusal:#?}");
    }
}

#[test]
fn k72_f01_affine_duplication_across_a_join_is_refused_but_its_drop_is_not() {
    // `f` is an owned parameter: consumed twice in one arm, never in the
    // other, so its range is {0, many}. Affine allows the drop only.
    let text = format!(
        "{FALLBACK}fn{{main,{{x}},twice{{fn{{_,{{y}},add{{x,y}}}}}}}}\n\
         fn{{twice,{{f}},if{{eq{{f{{0}},0}},{{f,f}},{{fallback,fallback}}}}}}"
    );
    let refusal = Source::new(&text)
        .audit_with(ProtocolGuaranteePolicy::CounterfactualClass(UsageClass::Affine))
        .unwrap_err();
    assert!(
        refusal.refusals.iter().any(|refusal| matches!(
            refusal,
            UsageRefusal::DuplicatedWithoutAuthority {
                value: ValueOrigin::Parameter { .. },
                capability: UsageCapability::AFFINE,
                consumed: UseRange { min: Multiplicity::Zero, max: Multiplicity::Many },
                ..
            }
        )),
        "{refusal:#?}"
    );
    assert!(
        !refusal
            .refusals
            .iter()
            .any(|refusal| matches!(refusal, UsageRefusal::DiscardedWithoutAuthority { .. })),
        "{refusal:#?}"
    );
}

#[test]
fn k72_f01_an_owned_linear_value_consumed_once_per_arm_is_accepted() {
    let text = format!(
        "{FALLBACK}fn{{main,{{x}},pick{{fn{{_,{{y}},add{{x,y}}}}}}}}\n\
         fn{{pick,{{f}},if{{eq{{f{{0}},0}},f,f}}}}"
    );
    let report = Source::new(&text).audit().unwrap();
    let linear_once = report.summaries.iter().flat_map(|summary| &summary.parameters).any(|leaf| {
        leaf.capability == UsageCapability::LINEAR && leaf.consumed == UseRange::ONCE
    });
    assert!(linear_once, "{report:#?}");
}

#[test]
fn k72_f02_a_cycle_through_three_unsupported_scalars_terminates_and_refuses() {
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};
    let mut graph = StructureGraph::new();
    let a = StructureId::new(0);
    let b = StructureId::new(1);
    let c = StructureId::new(2);
    let bad3 = StructureId::new(3);
    let bad4 = StructureId::new(4);
    let bad5 = StructureId::new(5);
    graph.nodes.push(ConcreteStructure::Product { fields: smallvec![b, bad3] });
    graph.nodes.push(ConcreteStructure::Product { fields: smallvec![c, bad4] });
    graph.nodes.push(ConcreteStructure::Product { fields: smallvec![a, bad5] });
    graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::F32));
    graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::F64));
    graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::I8));
    let derived = derive_structure_capabilities(&graph, UsageCapability::LINEAR);
    // Deterministic diagnostic: the first own refusal breadth-first.
    assert_eq!(derived.get(a), Err(StructureCapabilityRefusal::NonSemanticScalar(bad3)));
    assert_eq!(derived.get(b), Err(StructureCapabilityRefusal::NonSemanticScalar(bad4)));
    assert_eq!(derived.get(c), Err(StructureCapabilityRefusal::NonSemanticScalar(bad5)));
    assert!(derived.iterations <= 4 * 6 + 8, "bounded: {}", derived.iterations);
    // The same cycle with supported leaves is a plain greatest fixed point.
    let mut graph = StructureGraph::new();
    graph.nodes.push(ConcreteStructure::Product { fields: smallvec![b, bad3] });
    graph.nodes.push(ConcreteStructure::Product { fields: smallvec![c, bad4] });
    graph.nodes.push(ConcreteStructure::Sum { variants: smallvec![a, bad5] });
    graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::I64));
    graph.nodes.push(ConcreteStructure::Scalar(ScalarStructure::Bool));
    graph.nodes.push(ConcreteStructure::Closure);
    let derived = derive_structure_capabilities(&graph, UsageCapability::AFFINE);
    assert_eq!(derived.get(a), Ok(UsageCapability::AFFINE));
}

#[test]
fn k72_f04_empty_products_need_matching_unit_evidence() {
    let mut objects = PrimaryMap::new();
    let empty = objects.push(SemanticObject::Product(smallvec![]));
    let int = objects.push(SemanticObject::I64);
    // missing
    assert_eq!(
        derive_value_space_capabilities(&objects, |_| None, &UnitEquivalenceEvidence::default()),
        Err(CapabilityDerivationRefusal::EmptyProductWithoutUnitEvidence(empty))
    );
    // present and exact
    let mut present = UnitEquivalenceEvidence::default();
    present.issue(empty, SemanticObject::Product(smallvec![]));
    let derived = derive_value_space_capabilities(&objects, |_| None, &present).unwrap();
    assert_eq!(derived.get(empty), Some(UsageCapability::UNRESTRICTED));
    assert_eq!(derived.rule(empty), Some(CapabilityRule::EmptyProductAsUnit));
    // changed: the object at the evidence's id is no longer what it was issued for
    let mut changed = UnitEquivalenceEvidence::default();
    changed.issue(empty, SemanticObject::Product(smallvec![]));
    let mut altered = objects.clone();
    altered[empty] = SemanticObject::Product(smallvec![int]);
    assert_eq!(
        derive_value_space_capabilities(&altered, |_| None, &changed),
        Err(CapabilityDerivationRefusal::UnitEvidenceMismatch(empty))
    );
    // changed: evidence issued for a non-empty object
    let mut wrong = UnitEquivalenceEvidence::default();
    wrong.issue(int, SemanticObject::I64);
    wrong.issue(empty, SemanticObject::Product(smallvec![]));
    assert_eq!(
        derive_value_space_capabilities(&objects, |_| None, &wrong),
        Err(CapabilityDerivationRefusal::UnitEvidenceMismatch(int))
    );
}

#[test]
fn the_class_order_is_the_semantic_partial_order() {
    use std::cmp::Ordering;
    assert_eq!(UsageClass::Affine.partial_cmp(&UsageClass::Relevant), None);
    assert_eq!(UsageClass::Linear.partial_cmp(&UsageClass::Affine), Some(Ordering::Less));
    assert_eq!(UsageClass::Unrestricted.partial_cmp(&UsageClass::Relevant), Some(Ordering::Greater));
    assert!(!(UsageClass::Affine < UsageClass::Relevant) && !(UsageClass::Relevant < UsageClass::Affine));
    let order: Vec<u8> = UsageClass::ALL.iter().map(|class| class.serialization_index()).collect();
    assert_eq!(order, vec![0, 1, 2, 3]);
}
