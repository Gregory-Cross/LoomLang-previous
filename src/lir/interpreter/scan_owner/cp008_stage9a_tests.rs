//! CP008-F01 stage 9a: the scan's entry ownership on explicit frames with a
//! per-call memo. The reference below is the parent's recursive `entry_owner`
//! from 8aed369, only renamed. It reads only the function and every refusal is
//! `Err(4)`, so results are compared for every block under several budgets.
use super::*;
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::OwnedOrigin;
use crate::lir::types::AbiSignature;
use crate::pcg::arena::SourceAnchor;
use smallvec::SmallVec;

fn on_stack<T: Send + 'static>(bytes: usize, work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

const SMALL: usize = 512 * 1024;
const LARGE: usize = 64 * 1024 * 1024;

fn shim() -> LirFunction {
    LirFunction::new_runtime_shim(
        "cp008-s9a".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::Synthetic,
    )
}

fn blocks(function: &mut LirFunction, count: usize) -> Vec<BlockId> {
    let mut builder = LirFunctionBuilder::new(function);
    (0..count).map(|_| builder.create_block()).collect()
}

/// One owned parameter with its own owned atom, as `owned_atom` requires.
fn owned_parameter(function: &mut LirFunction, block: BlockId, ordinal: u16) -> OwnershipAtomId {
    let representation = RepresentationId::from_u32(0);
    let value = LirFunctionBuilder::new(function).append_block_parameter(
        block,
        representation,
        LirType::EnvironmentRef,
        SourceAnchor::Synthetic,
    );
    let atom = function
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::Parameter(ordinal));
    function.values[value].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(ordinal),
    };
    function.values[value].ownership_atom = Some(atom).into();
    atom
}

/// A trivial parameter, usable as a branch condition.
fn condition(function: &mut LirFunction, block: BlockId) -> ValueId {
    LirFunctionBuilder::new(function).append_block_parameter(
        block,
        RepresentationId::from_u32(0),
        LirType::Bool,
        SourceAnchor::Synthetic,
    )
}

fn terminate(function: &mut LirFunction, block: BlockId, terminator: Terminator) {
    LirFunctionBuilder::new(function)
        .terminate(block, terminator, SourceAnchor::Synthetic)
        .unwrap();
}

fn jump(target: BlockId) -> Terminator {
    Terminator::Jump {
        target,
        args: SmallVec::new(),
    }
}

#[test]
fn cp008_s9a_deep_block_chain_has_its_entry_owner_on_a_512_kib_stack() {
    const DEPTH: usize = 100_000;
    let (got, want) = on_stack(SMALL, || {
        let mut function = shim();
        let chain = blocks(&mut function, DEPTH + 1);
        let atom = owned_parameter(&mut function, chain[0], 0);
        for pair in chain.windows(2) {
            terminate(&mut function, pair[0], jump(pair[1]));
        }
        terminate(
            &mut function,
            chain[DEPTH],
            Terminator::Return {
                values: SmallVec::new(),
            },
        );
        let budget = function.blocks.len() + 1;
        (entry_owner(&function, chain[DEPTH], budget), atom)
    });
    assert_eq!(got, Ok(want));
    println!("CP008_S9A block_chain_depth={DEPTH} owner={want:?}");
}

/// J0 owns; each diamond is J(i-1) branching to A(i) and B(i), which both jump
/// to J(i). The parent recursed once per edge: 2^DIAMONDS calls for the last J.
#[test]
fn cp008_s9a_diamond_chain_entry_owner_finishes_promptly() {
    const DIAMONDS: usize = 40;
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut function = shim();
        let joins = blocks(&mut function, DIAMONDS + 1);
        let atom = owned_parameter(&mut function, joins[0], 0);
        for level in 1..=DIAMONDS {
            let arms = blocks(&mut function, 2);
            let cond = condition(&mut function, joins[level - 1]);
            terminate(
                &mut function,
                joins[level - 1],
                Terminator::Branch {
                    condition: cond,
                    then_target: arms[0],
                    then_args: SmallVec::new(),
                    else_target: arms[1],
                    else_args: SmallVec::new(),
                },
            );
            terminate(&mut function, arms[0], jump(joins[level]));
            terminate(&mut function, arms[1], jump(joins[level]));
        }
        terminate(
            &mut function,
            joins[DIAMONDS],
            Terminator::Return {
                values: SmallVec::new(),
            },
        );
        let budget = function.blocks.len() + 1;
        let got = entry_owner(&function, joins[DIAMONDS], budget);
        let _ = sender.send((got, atom));
    });
    let (got, want) = receiver
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("entry_owner must finish a 40-diamond chain within 20 s");
    assert_eq!(got, Ok(want));
    println!("CP008_S9A diamonds={DIAMONDS} owner={want:?}");
}

#[test]
fn cp008_s9a_entry_owner_matches_the_recursive_form() {
    on_stack(LARGE, || {
        let mut seed = 0xa409_3822_299f_31d0u64;
        let mut next = move |bound: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % bound
        };
        let (mut checks, mut owners, mut refusals) = (0usize, 0usize, 0usize);
        for round in 0..3_000 {
            let mut function = shim();
            let count = 1 + next(5) as usize;
            let cfg = blocks(&mut function, count);
            for &block in &cfg {
                match next(8) {
                    0 | 1 => {
                        owned_parameter(&mut function, block, 0);
                    }
                    2 => {
                        // Two owned parameters refuse.
                        owned_parameter(&mut function, block, 0);
                        owned_parameter(&mut function, block, 1);
                    }
                    3 => {
                        // Owned without an atom: owned_atom refuses.
                        let value = condition(&mut function, block);
                        function.values[value].ownership = ValueOwnership::Owned {
                            origin: OwnedOrigin::Parameter(0),
                        };
                    }
                    _ => {}
                }
                let cond = condition(&mut function, block);
                let terminator = match next(6) {
                    0 => None,
                    1 => Some(Terminator::Return {
                        values: SmallVec::new(),
                    }),
                    2 | 3 => Some(jump(cfg[next(count as u64) as usize])),
                    _ => Some(Terminator::Branch {
                        condition: cond,
                        then_target: cfg[next(count as u64) as usize],
                        then_args: SmallVec::new(),
                        else_target: cfg[next(count as u64) as usize],
                        else_args: SmallVec::new(),
                    }),
                };
                if let Some(terminator) = terminator {
                    terminate(&mut function, block, terminator);
                }
            }
            let absent = BlockId::from_u32(count as u32 + 3);
            for &block in cfg.iter().chain([absent].iter()) {
                for remaining in [0, 1, 2, count, count + 1, count + 2] {
                    let got = entry_owner(&function, block, remaining);
                    let want = reference_entry_owner(&function, block, remaining);
                    assert_eq!(
                        got, want,
                        "round {round} block {block:?} remaining {remaining}"
                    );
                    checks += 1;
                    if got.is_ok() {
                        owners += 1;
                    } else {
                        refusals += 1;
                    }
                }
            }
        }
        assert!(owners > 0 && refusals > 0, "both outcomes must be reached");
        println!("CP008_S9A entry_owner checks={checks} owners={owners} refusals={refusals}");
    });
}

// ---- Reference: the parent's recursive form from 8aed369, only renamed. ----

fn reference_entry_owner(
    function: &LirFunction,
    block: BlockId,
    remaining: usize,
) -> Result<OwnershipAtomId, u8> {
    if remaining == 0 {
        return Err(4);
    }
    let data = function.blocks.get(block).ok_or(4u8)?;
    let mut own = None;
    for &value in &data.params {
        if matches!(
            function.values.get(value).ok_or(4u8)?.ownership,
            ValueOwnership::Owned { .. }
        ) {
            if own
                .replace(owned_atom(function, value).map_err(|_| 4u8)?)
                .is_some()
            {
                return Err(4);
            }
        }
    }
    if let Some(own) = own {
        return Ok(own);
    }
    let mut incoming = None;
    for (pred, data) in function.blocks.iter() {
        let term = &data.terminator.as_ref().ok_or(4u8)?.operation;
        for ordinal in 0..2 {
            if let Some((target, _)) = edge(term, ordinal) {
                if target != block {
                    continue;
                }
                let mut owner = reference_entry_owner(function, pred, remaining - 1)?;
                for &id in &data.instructions {
                    owner = instruction_owner(function, id, owner)?;
                }
                if incoming.is_some_and(|old| old != owner) {
                    return Err(4);
                }
                incoming = Some(owner);
            }
        }
    }
    incoming.ok_or(4)
}
