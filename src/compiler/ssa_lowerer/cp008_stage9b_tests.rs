//! CP008-F01 stage 9b: the projection-width preflight on explicit heap frames.
//! The reference below is the parent's recursive `validate_projection_walk`
//! (the stage 7 image), only renamed, so results, refusals, the cache and the
//! active set are compared with the parent's own code on the same inputs.
use super::cp008_stage6_tests::{classified, corpus, deep_host, on_stack};
use super::*;

type Cache = std::collections::BTreeMap<(MonoCatId, Option<usize>), Option<usize>>;
type Active = std::collections::BTreeSet<(MonoCatId, Option<usize>)>;

/// Stage 6 R1's grounded host: identity.loom itself stops at semantic
/// signature derivation, before SSA lowering.
fn host_fixture() -> SsaLoweringInput {
    deep_host()
        .1
        .open_for_ssa_lowering(SsaLoweringAccess::new())
}

/// The host's first function, with its root replaced by a compose chain of
/// `depth` identities, nested through `inner` or through `outer`, then the
/// whole projection-width preflight.
fn deep_preflight(depth: usize, nest_inner: bool) {
    let mut mono = host_fixture();
    let definition = mono
        .module
        .definitions
        .iter()
        .find(|(_, data)| data.kind == DefinitionKind::Function)
        .map(|(id, _)| id)
        .unwrap();
    let mut root = mono
        .module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    for _ in 0..depth {
        let identity = mono
            .module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        let (outer, inner) = if nest_inner {
            (identity, root)
        } else {
            (root, identity)
        };
        root = mono.module.graph.add_node(
            MonoCatNode::CatCompose { outer, inner },
            SourceAnchor::default(),
        );
    }
    mono.module.definitions[definition].root = root;
    mono.validate_projection_widths().unwrap();
    println!(
        "CP008_S9B_DEEP depth={depth} nest={} nodes={}",
        if nest_inner { "inner" } else { "outer" },
        mono.module.graph.nodes.len()
    );
}

#[test]
fn cp008_s9b_deep_inner_compose_chain_preflights_on_a_512_kib_stack() {
    on_stack(512 * 1024, || deep_preflight(100_000, true));
}

#[test]
fn cp008_s9b_deep_outer_compose_chain_preflights_on_a_512_kib_stack() {
    on_stack(512 * 1024, || deep_preflight(100_000, false));
}

/// One walk through both forms, each with its own cache and active set.
fn both(
    mono: &SsaLoweringInput,
    definition: DefId,
    node: MonoCatId,
    binder: Option<usize>,
    ours: &mut (Cache, Active),
    theirs: &mut (Cache, Active),
) -> String {
    let got = mono
        .validate_projection_walk(definition, node, binder, &mut ours.0, &mut ours.1)
        .map_err(|error| format!("{error:?}"));
    let want = mono
        .parent_projection_walk(definition, node, binder, &mut theirs.0, &mut theirs.1)
        .map_err(|error| format!("{error:?}"));
    assert_eq!(got, want, "{definition:?} {node:?} {binder:?}");
    assert_eq!(format!("{:?}", ours.0), format!("{:?}", theirs.0), "cache");
    assert_eq!(
        format!("{:?}", ours.1),
        format!("{:?}", theirs.1),
        "active set"
    );
    format!("{got:?}")
}

#[test]
fn cp008_s9b_projection_walk_matches_the_recursive_form_on_the_fixture_corpus() {
    on_stack(256 << 20, || {
        let (mut files, mut walks, mut refusals) = (0usize, 0usize, 0usize);
        for path in &corpus() {
            let Some(module) = classified(path) else {
                continue;
            };
            let mono = module.open_for_ssa_lowering(SsaLoweringAccess::new());
            files += 1;
            for (definition, owner) in mono.module.definitions.iter() {
                let binder = mono.binder_entry_width(definition);
                let mut ours = (Cache::new(), Active::new());
                let mut theirs = (Cache::new(), Active::new());
                let result = both(
                    &mono,
                    definition,
                    owner.root,
                    binder,
                    &mut ours,
                    &mut theirs,
                );
                walks += 1;
                refusals += usize::from(result.starts_with("Err"));
            }
        }
        assert!(walks > 0, "the corpus reaches the preflight");
        println!("CP008_S9B_CORPUS files={files} walks={walks} refusals={refusals}");
    });
}

#[test]
fn cp008_s9b_projection_walk_matches_the_recursive_form_on_random_graphs() {
    on_stack(256 << 20, || {
        let mut seed = 0x8f1b_bcdc_bfa5_3e0bu64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let (mut walks, mut oks, mut refusals) = (0usize, 0usize, 0usize);
        for _ in 0..300 {
            let mut mono = host_fixture();
            let base = mono.module.graph.nodes.len() as u64;
            let count = 1 + next(16);
            let definitions = mono.module.definitions.len() as u64;
            // Children may name earlier, later, self or absent nodes.
            let pick = |next: &mut dyn FnMut(u64) -> u64| {
                MonoCatId::from_u32((base + next(count + 2)) as u32)
            };
            for _ in 0..count {
                let node = match next(10) {
                    0 | 1 => MonoCatNode::CatIdentity,
                    2 | 3 => MonoCatNode::CatCompose {
                        outer: pick(&mut next),
                        inner: pick(&mut next),
                    },
                    4 => MonoCatNode::CatFanout {
                        left: pick(&mut next),
                        right: pick(&mut next),
                    },
                    5 => {
                        if next(2) == 0 {
                            MonoCatNode::CatFst
                        } else {
                            MonoCatNode::CatSnd
                        }
                    }
                    6 => MonoCatNode::CatApplyStatic {
                        callee: DefId::from_u32(next(definitions) as u32),
                        args: pick(&mut next),
                    },
                    7 => MonoCatNode::CatEval {
                        closure: pick(&mut next),
                        arguments: (0..next(3)).map(|_| pick(&mut next)).collect(),
                    },
                    8 => MonoCatNode::CatIf {
                        cond: pick(&mut next),
                        then_branch: pick(&mut next),
                        else_branch: pick(&mut next),
                    },
                    _ => MonoCatNode::CatCase {
                        left: pick(&mut next),
                        right: pick(&mut next),
                    },
                };
                mono.module.graph.add_node(node, SourceAnchor::default());
            }
            let definition = DefId::from_u32(next(definitions) as u32);
            let mut ours = (Cache::new(), Active::new());
            let mut theirs = (Cache::new(), Active::new());
            for _ in 0..8 {
                let node = pick(&mut next);
                let binder = match next(4) {
                    0 => None,
                    width => Some(width as usize),
                };
                let result = both(&mono, definition, node, binder, &mut ours, &mut theirs);
                walks += 1;
                if result.starts_with("Ok") {
                    oks += 1;
                } else {
                    refusals += 1;
                }
            }
        }
        assert!(oks > 0 && refusals > 0, "both outcomes must be reached");
        println!("CP008_S9B_RANDOM walks={walks} oks={oks} refusals={refusals}");
    });
}

// ---- Reference: the parent's recursive form (stage 7 image), only renamed. ----

impl SsaLoweringInput {
    fn parent_projection_walk(
        &self,
        definition: DefId,
        node: MonoCatId,
        binder: Option<usize>,
        cache: &mut std::collections::BTreeMap<(MonoCatId, Option<usize>), Option<usize>>,
        active: &mut std::collections::BTreeSet<(MonoCatId, Option<usize>)>,
    ) -> Result<Option<usize>, LoweringError> {
        let key = (node, binder);
        if let Some(result) = cache.get(&key) {
            return Ok(*result);
        }
        if !active.insert(key) {
            return Err(LoweringError::Internal(
                "cycle in product-width preflight".into(),
            ));
        }
        let value = self
            .module
            .graph
            .get_node(node)
            .ok_or(LoweringError::MissingMorphism(node))?;
        let result = match value {
            MonoCatNode::CatIdentity => binder,
            MonoCatNode::CatCompose { inner, outer } => {
                let intermediate =
                    self.parent_projection_walk(definition, *inner, binder, cache, active)?;
                self.parent_projection_walk(definition, *outer, intermediate, cache, active)?
            }
            MonoCatNode::CatFanout { left, right } => {
                self.parent_projection_walk(definition, *left, binder, cache, active)?;
                self.parent_projection_walk(definition, *right, binder, cache, active)?;
                None
            }
            MonoCatNode::CatFst | MonoCatNode::CatSnd => {
                let field = if matches!(value, MonoCatNode::CatSnd) {
                    1
                } else {
                    0
                };
                if let Some(width) = binder {
                    if width > 1 {
                        if field == 0 { Some(width - 1) } else { None }
                    } else {
                        let capture = self
                            .closure_planning
                            .resolve_helper_capture(definition, field as u16 + 1)
                            .ok_or_else(|| {
                                LoweringError::Internal(
                                    "opaque binder projection lacks capture geometry".into(),
                                )
                            })?;
                        if self.flat_width(capture.source_representation)? != 1 {
                            return Err(LoweringError::Internal(
                                "opaque binder projection is not one component".into(),
                            ));
                        }
                        None
                    }
                } else {
                    self.projection_width_plan(definition, node, field)?;
                    None
                }
            }
            MonoCatNode::CatApplyStatic { callee, args } => {
                self.call_result_representation(*callee)?;
                self.parent_projection_walk(definition, *args, binder, cache, active)?;
                None
            }
            MonoCatNode::CatEval { closure, arguments } => {
                for child in std::iter::once(*closure).chain(arguments.iter().copied()) {
                    self.parent_projection_walk(definition, child, binder, cache, active)?;
                }
                None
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
                for child in [cond, then_branch, else_branch] {
                    self.parent_projection_walk(definition, *child, binder, cache, active)?;
                }
                None
            }
            _ => {
                let mut children = Vec::new();
                value.visit_children(|child| children.push(child));
                for child in children {
                    self.parent_projection_walk(definition, child, None, cache, active)?;
                }
                None
            }
        };
        active.remove(&key);
        cache.insert(key, result);
        Ok(result)
    }
}
