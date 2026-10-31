//! CP008-F01 stage 7: sum lowering on the stage 6 explicit stack.
//!
//! The parent's recursive `lower_sum_to_continuations_with_right_prefix` is
//! kept at the end of this file as the equality reference, with only its name
//! and calls renamed (to itself and to the stage 6 parent `lower_morphism`).
//! Stage 6's test-only switch selects both parent forms together.
use super::cp008_stage6_tests::{
    classified, corpus, deep_host, on_stack, render, with_parent_form,
};
use super::*;

fn has_iterate(path: &std::path::Path) -> Option<usize> {
    let mono = classified(path)?.open_for_ssa_lowering(SsaLoweringAccess::new());
    let count = mono
        .module
        .graph
        .nodes
        .values()
        .filter(|node| matches!(node, MonoCatNode::CatIterate { .. }))
        .count();
    (count > 0).then_some(count)
}

// At least one iterate-bearing fixture must successfully pass SSA lowering.
const MIN_SUCCESSFUL_ITERATE_COMPARISONS: usize = 1;

fn require_iterate_corpus_coverage(files: usize, lowered: usize) {
    assert!(
        files > 0,
        "the corpus contains iterate candidates (successful comparisons={lowered})"
    );
    assert!(
        lowered >= MIN_SUCCESSFUL_ITERATE_COMPARISONS,
        "the corpus must successfully compare at least 1 iterate fixture; found {lowered}"
    );
}

#[test]
fn d0381_f02_iterate_corpus_guard_accepts_the_positive_minimum() {
    require_iterate_corpus_coverage(1, MIN_SUCCESSFUL_ITERATE_COMPARISONS);
}

#[test]
#[should_panic(expected = "the corpus must successfully compare at least 1 iterate fixture")]
fn d0381_f02_iterate_corpus_guard_rejects_zero_successes() {
    // Simulate equal early refusals for every iterate-bearing candidate.
    require_iterate_corpus_coverage(1, 0);
}

#[test]
fn cp008_s7_sum_lowering_matches_the_recursive_form_on_iterate_fixtures() {
    on_stack(256 << 20, || {
        let (mut files, mut iterates, mut lowered) = (0usize, 0usize, 0usize);
        for path in corpus() {
            let Some(count) = has_iterate(&path) else {
                continue;
            };
            files += 1;
            iterates += count;
            let first = classified(&path).expect("a classified fixture classifies again");
            let second = classified(&path).expect("a classified fixture classifies again");
            let new = render(SSALowerer::lower(first));
            let parent = with_parent_form(|| render(SSALowerer::lower(second)));
            assert_eq!(new, parent, "{}", path.display());
            lowered += usize::from(new.starts_with("Ok"));
        }
        println!(
            "CP008_S7_ITERATE_CORPUS files_with_iterate={files} iterate_nodes={iterates} lowered_equal={lowered}"
        );
        require_iterate_corpus_coverage(files, lowered);
    });
}

/// The stage 6 deep host's first function, with its root replaced by an
/// iterate whose step is `depth` sum-position composes (`outer` nesting)
/// ending in `Inl`.
fn deep_sum_position_chain(depth: usize) {
    let (host, module) = deep_host();
    let mut mono = module.open_for_ssa_lowering(SsaLoweringAccess::new());
    let definition = mono
        .module
        .definitions
        .iter()
        .find(|(_, data)| data.kind == DefinitionKind::Function)
        .map(|(id, _)| id)
        .unwrap();
    let mut step = mono
        .module
        .graph
        .add_node(MonoCatNode::CatInl, SourceAnchor::default());
    for _ in 0..depth {
        let identity = mono
            .module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        step = mono.module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: step,
                inner: identity,
            },
            SourceAnchor::default(),
        );
    }
    let root = mono.module.graph.add_node(
        MonoCatNode::CatIterate {
            step,
            capture_components: 0,
        },
        SourceAnchor::default(),
    );
    let signature = mono.module.definitions[definition]
        .signature
        .clone()
        .unwrap();
    let abi = mono.function_abis[definition].clone().unwrap();
    let mut function = LirFunction::new_declared(
        definition,
        "cp008.s7.sum_chain".into(),
        signature,
        abi,
        SourceAnchor::default(),
    );
    let declarations = FunctionDeclarations {
        by_def: SecondaryMap::new(),
        abi_by_def: SecondaryMap::new(),
        abi_by_callable: SecondaryMap::new(),
    };
    let source_calls = std::collections::BTreeMap::new();
    let mut context = FunctionLoweringContext {
        binder_bundles: std::collections::BTreeMap::new(),
        mono: &mono,
        definition,
        declarations: &declarations,
        source_calls: &source_calls,
        builder: LirFunctionBuilder::new(&mut function),
    };
    let entry = context.builder.create_block();
    let machine_i64 = mono.representations.builtins.machine_i64;
    let parameter = context.builder.append_block_parameter(
        entry,
        machine_i64,
        LirType::I64,
        SourceAnchor::default(),
    );
    let input = context.new_bundle(smallvec::smallvec![parameter], machine_i64);
    let FlowResult::Continues { block, value } =
        context.lower_morphism(root, input, entry).unwrap()
    else {
        panic!("an iterate continues at its after block");
    };
    // Closed form: entry jumps to the loop block, whose step reaches `Inl` at
    // once and jumps to the after block; identities emit no instruction.
    let function = context.builder.function();
    assert_ne!(block, entry);
    assert_eq!(value.values.len(), 1);
    assert_eq!(function.blocks.len(), 3);
    assert!(
        function
            .blocks
            .values()
            .all(|data| data.instructions.is_empty())
    );
    println!(
        "CP008_S7_DEEP depth={depth} host={host} nodes={} blocks={} result=after-block parameter, no instruction",
        mono.module.graph.nodes.len(),
        function.blocks.len()
    );
}

#[test]
fn cp008_s7_deep_sum_position_compose_chain_lowers_on_a_512_kib_stack() {
    on_stack(512 * 1024, || deep_sum_position_chain(200_000));
}

// ---------------------------------------------------------------------------
// The parent's recursive sum form (stage 6 ssa_lowerer.rs:5462-5707), renamed.
// Equality reference only; never reached unless the switch is set.
// ---------------------------------------------------------------------------

impl FunctionLoweringContext<'_, '_> {
    pub(super) fn lower_sum_parent_form(
        &mut self,
        morphism: MonoCatId,
        input: ValueBundle,
        block: BlockId,
        left_cont: BlockId,
        right_cont: BlockId,
        right_prefix: &[ValueId],
    ) -> Result<(), LoweringError> {
        let node = self
            .mono
            .module
            .graph
            .nodes
            .get(morphism)
            .ok_or_else(|| LoweringError::MissingMorphism(morphism))?;
        let provenance = self.mono.module.graph.provenance[morphism].clone();

        match node {
            MonoCatNode::CatInl => {
                self.validate_continuation_arguments(left_cont, &input.values, provenance.clone())?;
                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Jump {
                            target: left_cont,
                            args: input.values,
                        },
                        provenance,
                    )
                    .map_err(|_| LoweringError::Internal("Failed to jump inl".into()))?;
                Ok(())
            }
            MonoCatNode::CatInr => {
                let right_arguments = right_prefix
                    .iter()
                    .copied()
                    .chain(input.values.iter().copied())
                    .collect::<SmallVec<[ValueId; 4]>>();
                self.validate_continuation_arguments(
                    right_cont,
                    &right_arguments,
                    provenance.clone(),
                )?;
                self.builder
                    .terminate(
                        block,
                        crate::lir::inst::Terminator::Jump {
                            target: right_cont,
                            args: right_arguments,
                        },
                        provenance,
                    )
                    .map_err(|_| LoweringError::Internal("Failed to jump inr".into()))?;
                Ok(())
            }
            MonoCatNode::CatCompose { outer, inner } => {
                match self.lower_morphism_parent_form(*inner, input, block)? {
                    FlowResult::Terminated => Ok(()),
                    FlowResult::Continues {
                        block: mid_block,
                        value: mid_val,
                    } => self.lower_sum_parent_form(
                        *outer,
                        mid_val,
                        mid_block,
                        left_cont,
                        right_cont,
                        right_prefix,
                    ),
                }
            }
            MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            } => {
                let condition =
                    match self.lower_morphism_parent_form(*cond, input.clone(), block)? {
                        FlowResult::Terminated => return Ok(()),
                        FlowResult::Continues { block, value } => (block, value),
                    };
                let Some(&condition_value) = condition.1.values.first() else {
                    return Err(LoweringError::Internal(
                        "phantom sum condition has no value".into(),
                    ));
                };
                if self.builder.function().values[condition_value].lir_type != LirType::Bool {
                    return Err(LoweringError::Internal(
                        "phantom sum condition is not Bool".into(),
                    ));
                }
                let then_block = self.builder.create_block();
                let else_block = self.builder.create_block();
                self.builder
                    .terminate(
                        condition.0,
                        crate::lir::inst::Terminator::Branch {
                            condition: condition_value,
                            then_target: then_block,
                            then_args: SmallVec::new(),
                            else_target: else_block,
                            else_args: SmallVec::new(),
                        },
                        provenance.clone(),
                    )
                    .map_err(|_| LoweringError::Internal("Failed to branch phantom sum".into()))?;
                self.lower_sum_parent_form(
                    *then_branch,
                    input.clone(),
                    then_block,
                    left_cont,
                    right_cont,
                    right_prefix,
                )?;
                self.lower_sum_parent_form(
                    *else_branch,
                    input,
                    else_block,
                    left_cont,
                    right_cont,
                    right_prefix,
                )
            }
            // Add `CatCase`, `CatApplyStatic`, etc. later if needed.
            _ => {
                // Fallback: evaluate fully, then branch on tag.
                match self.lower_morphism_parent_form(morphism, input, block)? {
                    FlowResult::Terminated => Ok(()),
                    FlowResult::Continues {
                        block: exit_block,
                        value: sum_val,
                    } => {
                        if sum_val.values.is_empty() {
                            return Err(LoweringError::Internal("Sum value has no tag".into()));
                        }
                        let (layout_id, layout) =
                            self.sum_layout_for_representation(sum_val.representation)?;
                        if sum_val.representation != layout.representation {
                            return Err(LoweringError::RepresentationMismatch {
                                expected: layout.representation,
                                found: sum_val.representation,
                                provenance,
                            });
                        }
                        let tag = sum_val.values[0];
                        let right_len = self.builder.block_params(right_cont).len();
                        let left_len = self.builder.block_params(left_cont).len();
                        if right_prefix.len() > right_len {
                            return Err(LoweringError::Internal(format!(
                                "iterate continuation has {} parameters but {} capture prefixes",
                                right_len,
                                right_prefix.len()
                            )));
                        }
                        let right_payload_len = right_len - right_prefix.len();
                        let left_region = &layout.variant_regions[SumVariant::Left.ordinal()];
                        let right_region = &layout.variant_regions[SumVariant::Right.ordinal()];
                        if left_region.component_range.len() != left_len {
                            return Err(LoweringError::ContinuationPayloadMismatch {
                                target: left_cont,
                                expected_components: left_len,
                                found_components: left_region.component_range.len(),
                                provenance,
                            });
                        }
                        if right_region.component_range.len() != right_payload_len {
                            return Err(LoweringError::ContinuationPayloadMismatch {
                                target: right_cont,
                                expected_components: right_payload_len,
                                found_components: right_region.component_range.len(),
                                provenance,
                            });
                        }
                        let then_args = right_prefix
                            .iter()
                            .copied()
                            .chain(
                                sum_val.values[right_region.component_range.clone()]
                                    .iter()
                                    .copied(),
                            )
                            .collect::<SmallVec<[ValueId; 4]>>();
                        let else_args = sum_val.values[left_region.component_range.clone()]
                            .iter()
                            .copied()
                            .collect::<SmallVec<[ValueId; 4]>>();
                        self.validate_continuation_arguments(
                            right_cont,
                            &then_args,
                            provenance.clone(),
                        )?;
                        self.validate_continuation_arguments(
                            left_cont,
                            &else_args,
                            provenance.clone(),
                        )?;

                        let corrupted = self.builder.create_block();
                        self.builder
                            .terminate(
                                exit_block,
                                crate::lir::inst::Terminator::Switch {
                                    discriminant: tag,
                                    arms: vec![
                                        crate::lir::inst::SwitchArm {
                                            value: u64::from(layout.tag.left),
                                            target: left_cont,
                                            args: else_args,
                                        },
                                        crate::lir::inst::SwitchArm {
                                            value: u64::from(layout.tag.right),
                                            target: right_cont,
                                            args: then_args,
                                        },
                                    ],
                                    default_target: corrupted,
                                    default_args: SmallVec::new(),
                                },
                                provenance.clone(),
                            )
                            .map_err(|_| {
                                LoweringError::Internal("Failed to branch on tag".into())
                            })?;
                        self.builder
                            .terminate(
                                corrupted,
                                crate::lir::inst::Terminator::AbortInvalidSumTag {
                                    layout: layout_id,
                                    observed_tag: tag,
                                },
                                provenance,
                            )
                            .map_err(|_| {
                                LoweringError::Internal("Failed to abort on invalid tag".into())
                            })?;
                        Ok(())
                    }
                }
            }
        }
    }
}
