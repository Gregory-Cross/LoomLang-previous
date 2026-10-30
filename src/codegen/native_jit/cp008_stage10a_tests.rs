//! CP008-F01 stage 10a: the native emitter's back-edge count on a heap stack.
//!
//! The parent's recursive count is kept below as the equality reference, over
//! the same block map. The deep tests build only the block map (no pipeline) on
//! a 512 KiB thread: on the regressions-only control `count_block_back_edges`
//! is the parent recursion, one native frame per block, and should overflow.
use super::{count_block_back_edges, count_cfg_back_edges};
use crate::compiler::linker::Linker;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::backend_legal::{BackendBlock, BackendSwitchArm, BackendTerminator};
use crate::lir::ids::{BackendBlockId, BackendValueId};
use crate::lir::validated::OwnershipValidatedLirModule;
use cranelift_entity::{EntityRef, PrimaryMap, SecondaryMap};
use smallvec::SmallVec;

type Blocks = PrimaryMap<BackendBlockId, BackendBlock>;

/// The parent's recursive count (cd60334 + CG047 R5 emitter.rs 4352-4398), with
/// `function.blocks` read as `blocks`. Equality reference only.
fn parent_count(blocks: &Blocks) -> usize {
    fn visit(
        blocks: &Blocks,
        block: BackendBlockId,
        colors: &mut SecondaryMap<BackendBlockId, u8>,
    ) -> usize {
        colors[block] = 1;
        let successors: SmallVec<[BackendBlockId; 2]> = match blocks[block].terminator.as_ref() {
            Some(BackendTerminator::Jump { target, .. }) => smallvec::smallvec![*target],
            Some(BackendTerminator::Branch {
                then_target,
                else_target,
                ..
            }) => smallvec::smallvec![*then_target, *else_target],
            Some(BackendTerminator::Switch {
                arms,
                default_target,
                ..
            }) => arms
                .iter()
                .map(|arm| arm.target)
                .chain(std::iter::once(*default_target))
                .collect(),
            _ => SmallVec::new(),
        };
        let mut back_edges = 0;
        for successor in successors {
            match colors[successor] {
                0 => back_edges += visit(blocks, successor, colors),
                1 => back_edges += 1,
                _ => {}
            }
        }
        colors[block] = 2;
        back_edges
    }

    let mut colors = SecondaryMap::new();
    let mut back_edges = 0;
    for block in blocks.keys() {
        if colors[block] == 0 {
            back_edges += visit(blocks, block, &mut colors);
        }
    }
    back_edges
}

fn on_stack<T: Send + 'static>(bytes: usize, work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

fn branch(then_target: BackendBlockId, else_target: BackendBlockId) -> BackendTerminator {
    BackendTerminator::Branch {
        condition: BackendValueId::new(0),
        then_target,
        then_args: SmallVec::new(),
        else_target,
        else_args: SmallVec::new(),
    }
}

fn jump(target: BackendBlockId) -> BackendTerminator {
    BackendTerminator::Jump {
        target,
        args: SmallVec::new(),
    }
}

/// `n` else-if-chained conditionals: block i branches to the shared exit or to
/// block i + 1, and the last jumps back to block 0 (the one back edge). The
/// exit is created last, as SSA lowering creates join blocks after conditions.
fn else_if_chain(n: usize) -> Blocks {
    let mut blocks = Blocks::new();
    let ids = (0..n)
        .map(|_| blocks.push(BackendBlock::new()))
        .collect::<Vec<_>>();
    let exit = blocks.push(BackendBlock::new());
    blocks[exit].terminator = Some(BackendTerminator::Return {
        values: SmallVec::new(),
    });
    for index in 0..n {
        blocks[ids[index]].terminator = Some(if index + 1 < n {
            branch(exit, ids[index + 1])
        } else {
            jump(ids[0])
        });
    }
    blocks
}

/// `n` sequential conditionals: each block branches to its own arm, and both
/// arms join at the next block's head; the last block returns.
fn sequential_chain(n: usize) -> Blocks {
    let mut blocks = Blocks::new();
    let heads = (0..=n)
        .map(|_| blocks.push(BackendBlock::new()))
        .collect::<Vec<_>>();
    for index in 0..n {
        let arm = blocks.push(BackendBlock::new());
        blocks[arm].terminator = Some(jump(heads[index + 1]));
        blocks[heads[index]].terminator = Some(branch(arm, heads[index + 1]));
    }
    blocks[heads[n]].terminator = Some(BackendTerminator::Return {
        values: SmallVec::new(),
    });
    blocks
}

#[test]
fn cp008_s10a_deep_else_if_chain_counts_on_a_512_kib_stack() {
    on_stack(512 * 1024, || {
        let blocks = else_if_chain(100_000);
        assert_eq!(count_block_back_edges(&blocks), 1);
        println!(
            "CP008_S10A_DEEP shape=else_if blocks={} back_edges=1",
            blocks.len()
        );
    });
}

#[test]
fn cp008_s10a_deep_sequential_chain_counts_on_a_512_kib_stack() {
    on_stack(512 * 1024, || {
        let blocks = sequential_chain(100_000);
        assert_eq!(count_block_back_edges(&blocks), 0);
        println!(
            "CP008_S10A_DEEP shape=sequential blocks={} back_edges=0",
            blocks.len()
        );
    });
}

/// Every `.loom` under tests/fixtures/lir that links and legalizes: each
/// function's count equals the parent's.
#[test]
fn cp008_s10a_back_edges_match_the_recursive_form_on_emitter_fixtures() {
    let directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("lir");
    let mut paths = std::fs::read_dir(&directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "loom")
        })
        .collect::<Vec<_>>();
    paths.sort();
    let (mut modules, mut functions, mut with_back_edges) = (0usize, 0usize, 0usize);
    for path in &paths {
        let Ok(lir) = Linker::new().link(path.to_str().unwrap()) else {
            continue;
        };
        let target = lir.selected_target.clone();
        let Ok(validated) = OwnershipValidatedLirModule::validate(lir) else {
            continue;
        };
        let Ok(legal) = legalize_storage(validated, &target) else {
            continue;
        };
        modules += 1;
        for function in legal.functions.values() {
            let count = count_cfg_back_edges(function);
            assert_eq!(count, parent_count(&function.blocks), "{}", path.display());
            functions += 1;
            with_back_edges += usize::from(count > 0);
        }
    }
    println!(
        "CP008_S10A_FIXTURES files={} modules={modules} functions={functions} with_back_edges={with_back_edges}",
        paths.len()
    );
    assert!(functions > 0, "the fixtures reach storage legalization");
}

/// Random CFGs of every terminator kind, cycles and self-loops included.
#[test]
fn cp008_s10a_back_edges_match_the_recursive_form_on_random_cfgs() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move |bound: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % bound
    };
    let (mut graphs, mut nonzero) = (0usize, 0usize);
    for _ in 0..400 {
        let n = 1 + next(60) as usize;
        let mut blocks = Blocks::new();
        let ids = (0..n)
            .map(|_| blocks.push(BackendBlock::new()))
            .collect::<Vec<_>>();
        for &id in &ids {
            let kind = next(8);
            let mut pick = || ids[next(n as u64) as usize];
            blocks[id].terminator = match kind {
                0 => None,
                1 => Some(BackendTerminator::Return {
                    values: SmallVec::new(),
                }),
                2 => Some(BackendTerminator::Trap { code: 0 }),
                3 => Some(BackendTerminator::Unreachable),
                4 => Some(jump(pick())),
                5 | 6 => Some(branch(pick(), pick())),
                _ => {
                    let arm_count = pick().index() as u64 % 4;
                    let arms = (0..arm_count)
                        .map(|value| BackendSwitchArm {
                            value,
                            target: pick(),
                            args: SmallVec::new(),
                        })
                        .collect();
                    Some(BackendTerminator::Switch {
                        discriminant: BackendValueId::new(0),
                        arms,
                        default_target: pick(),
                        default_args: SmallVec::new(),
                    })
                }
            };
        }
        let count = count_block_back_edges(&blocks);
        assert_eq!(count, parent_count(&blocks));
        graphs += 1;
        nonzero += usize::from(count > 0);
    }
    println!("CP008_S10A_RANDOM graphs={graphs} with_back_edges={nonzero}");
    assert!(nonzero > 0 && nonzero < graphs);
}
