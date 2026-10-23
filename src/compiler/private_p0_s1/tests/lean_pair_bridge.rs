//! M5 pair-state receiving adapter (Claude A decision 2026-10-21 22:47); imported oracles never enter translation.
use super::*;
use lean_transpiler::{
    m5::{self, FreshModule, Readout, Refusal, Translation},
    ndjson::decode,
    normalized::*,
};

macro_rules! m5_fixture_str {
    ($file:literal) => {
        include_str!(concat!("../../../../tools/lean_transpiler/tests/fixtures/m5/", $file))
    };
}
macro_rules! m5_fixture_bytes {
    ($file:literal) => {
        include_bytes!(concat!("../../../../tools/lean_transpiler/tests/fixtures/m5/", $file))
    };
}
const CUSTODY: &str = m5_fixture_str!("custody.stdout");
const PAIR1_SOURCE: &str = m5_fixture_str!("LeanLoomPair1.lean");
const PAIR1_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPair1.olean");
const PAD_SOURCE: &str = m5_fixture_str!("LeanLoomPairPad.lean");
const PAD_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPairPad.olean");
const NEG_SOURCE: &str = m5_fixture_str!("LeanLoomPairNeg.lean");
const NEG_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPairNeg.olean");
const DIAG_SOURCE: &str = m5_fixture_str!("LeanLoomPairDiag.lean");
const DIAG_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPairDiag.olean");
// Capture B: the fresh program, written after the checker froze, with its own module bytes and side capture.
const CUSTODY_FRESH: &str = m5_fixture_str!("custody_fresh.stdout");
const FRESH_SOURCE: &str = m5_fixture_str!("LeanLoomPairFresh.lean");
const FRESH_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPairFresh.olean");
// Capture C (card 0064): the target-envelope controls and two modules rendered by Claude E's render_candidate.py.
const CUSTODY_ENVELOPE: &str = m5_fixture_str!("custody_envelope.stdout");
const DEPTH_SOURCE: &str = m5_fixture_str!("LeanLoomPairDepth.lean");
const DEPTH_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPairDepth.olean");
const SIZE_SOURCE: &str = m5_fixture_str!("LeanLoomPairSize.lean");
const SIZE_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomPairSize.olean");
const MIXED_SOURCE: &str = m5_fixture_str!("LeanLoomRenderMixed.lean");
const MIXED_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomRenderMixed.olean");
const PADDED_SOURCE: &str = m5_fixture_str!("LeanLoomRenderPadded.lean");
const PADDED_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomRenderPadded.olean");
// Capture D (card 0064): Codex F's N01 full-form example, from the same renderer.
const CUSTODY_RENDER: &str = m5_fixture_str!("custody_render.stdout");
const PELL_SOURCE: &str = m5_fixture_str!("LeanLoomRenderPell.lean");
const PELL_OLEAN: &[u8] = m5_fixture_bytes!("LeanLoomRenderPell.olean");

/// One captured root: its export, its fresh module's bytes and its two oracles (when it is a positive subject).
struct Subject {
    label: &'static str,
    ndjson: &'static [u8],
    root: &'static str,
    module: &'static str,
    source: &'static str,
    olean: &'static [u8],
    custody: &'static str,
    oracles: Option<(&'static str, &'static str)>,
}
const FIB_STATE: Subject = Subject {
    label: "fib_state",
    ndjson: m5_fixture_bytes!("fib_state.ndjson"),
    root: "LeanLoomPair1.fibState",
    module: "LeanLoomPair1",
    source: PAIR1_SOURCE,
    olean: PAIR1_OLEAN,
    custody: CUSTODY,
    oracles: Some((m5_fixture_str!("eval-fib_state.stdout"), m5_fixture_str!("reduce-fib_state.stdout"))),
};
const MOMENTS_STATE: Subject = Subject {
    label: "moments_state",
    ndjson: m5_fixture_bytes!("moments_state.ndjson"),
    root: "LeanLoomPair1.momentsState",
    module: "LeanLoomPair1",
    source: PAIR1_SOURCE,
    olean: PAIR1_OLEAN,
    custody: CUSTODY,
    oracles: Some((
        m5_fixture_str!("eval-moments_state.stdout"),
        m5_fixture_str!("reduce-moments_state.stdout"),
    )),
};
const FIB_VALUE: Subject = Subject {
    label: "fib_value",
    ndjson: m5_fixture_bytes!("fib_value.ndjson"),
    root: "LeanLoomPair1.fibValue",
    module: "LeanLoomPair1",
    source: PAIR1_SOURCE,
    olean: PAIR1_OLEAN,
    custody: CUSTODY,
    oracles: Some((m5_fixture_str!("eval-fib_value.stdout"), m5_fixture_str!("reduce-fib_value.stdout"))),
};
const MOMENTS_VALUE: Subject = Subject {
    label: "moments_value",
    ndjson: m5_fixture_bytes!("moments_value.ndjson"),
    root: "LeanLoomPair1.momentsValue",
    module: "LeanLoomPair1",
    source: PAIR1_SOURCE,
    olean: PAIR1_OLEAN,
    custody: CUSTODY,
    oracles: Some((
        m5_fixture_str!("eval-moments_value.stdout"),
        m5_fixture_str!("reduce-moments_value.stdout"),
    )),
};
const PAD_CARRY: Subject = Subject {
    label: "pad_carry",
    ndjson: m5_fixture_bytes!("pad_carry.ndjson"),
    root: "LeanLoomPairPad.padCarry",
    module: "LeanLoomPairPad",
    source: PAD_SOURCE,
    olean: PAD_OLEAN,
    custody: CUSTODY,
    oracles: Some((m5_fixture_str!("eval-pad_carry.stdout"), m5_fixture_str!("reduce-pad_carry.stdout"))),
};
const PAD_ZERO: Subject = Subject {
    label: "pad_zero",
    ndjson: m5_fixture_bytes!("pad_zero.ndjson"),
    root: "LeanLoomPairPad.padZero",
    module: "LeanLoomPairPad",
    source: PAD_SOURCE,
    olean: PAD_OLEAN,
    custody: CUSTODY,
    oracles: Some((m5_fixture_str!("eval-pad_zero.stdout"), m5_fixture_str!("reduce-pad_zero.stdout"))),
};
const NEG_BIG_OUTPUT: Subject = Subject {
    label: "neg_big_output",
    ndjson: m5_fixture_bytes!("neg_big_output.ndjson"),
    root: "LeanLoomPairNeg.bigOutput",
    module: "LeanLoomPairNeg",
    source: NEG_SOURCE,
    olean: NEG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const NEG_HIDDEN: Subject = Subject {
    label: "neg_hidden_intermediate",
    ndjson: m5_fixture_bytes!("neg_hidden_intermediate.ndjson"),
    root: "LeanLoomPairNeg.hiddenIntermediate",
    module: "LeanLoomPairNeg",
    source: NEG_SOURCE,
    olean: NEG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const NEG_LET: Subject = Subject {
    label: "neg_let",
    ndjson: m5_fixture_bytes!("neg_let.ndjson"),
    root: "LeanLoomPairNeg.letInStep",
    module: "LeanLoomPairNeg",
    source: NEG_SOURCE,
    olean: NEG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const NEG_ITE: Subject = Subject {
    label: "neg_ite",
    ndjson: m5_fixture_bytes!("neg_ite.ndjson"),
    root: "LeanLoomPairNeg.iteInStep",
    module: "LeanLoomPairNeg",
    source: NEG_SOURCE,
    olean: NEG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const NEG_PROD: Subject = Subject {
    label: "neg_prod",
    ndjson: m5_fixture_bytes!("neg_prod.ndjson"),
    root: "LeanLoomPairNeg.prodPair",
    module: "LeanLoomPairNeg",
    source: NEG_SOURCE,
    olean: NEG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const DIAG_TAIL: Subject = Subject {
    label: "diag_tail",
    ndjson: m5_fixture_bytes!("diag_tail.ndjson"),
    root: "LeanLoomPairDiag.tailDiag",
    module: "LeanLoomPairDiag",
    source: DIAG_SOURCE,
    olean: DIAG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const DIAG_PATTERN: Subject = Subject {
    label: "diag_moments_pm",
    ndjson: m5_fixture_bytes!("diag_moments_pm.ndjson"),
    root: "LeanLoomPairDiag.momentsStatePM",
    module: "LeanLoomPairDiag",
    source: DIAG_SOURCE,
    olean: DIAG_OLEAN,
    custody: CUSTODY,
    oracles: None,
};
const FRESH_AFFINE: Subject = Subject {
    label: "fresh_affine",
    ndjson: m5_fixture_bytes!("fresh_affine.ndjson"),
    root: "LeanLoomPairFresh.freshAffine",
    module: "LeanLoomPairFresh",
    source: FRESH_SOURCE,
    olean: FRESH_OLEAN,
    custody: CUSTODY_FRESH,
    oracles: Some((
        m5_fixture_str!("eval-fresh_affine.stdout"),
        m5_fixture_str!("reduce-fresh_affine.stdout"),
    )),
};
const FRESH_MIX: Subject = Subject {
    label: "fresh_mix",
    ndjson: m5_fixture_bytes!("fresh_mix.ndjson"),
    root: "LeanLoomPairFresh.freshMix",
    module: "LeanLoomPairFresh",
    source: FRESH_SOURCE,
    olean: FRESH_OLEAN,
    custody: CUSTODY_FRESH,
    oracles: Some((m5_fixture_str!("eval-fresh_mix.stdout"), m5_fixture_str!("reduce-fresh_mix.stdout"))),
};
const DEPTH_AT_CAP: Subject = Subject {
    label: "depth_at_cap",
    ndjson: m5_fixture_bytes!("depth_at_cap.ndjson"),
    root: "LeanLoomPairDepth.atCap",
    module: "LeanLoomPairDepth",
    source: DEPTH_SOURCE,
    olean: DEPTH_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: Some((
        m5_fixture_str!("eval-depth_at_cap.stdout"),
        m5_fixture_str!("reduce-depth_at_cap.stdout"),
    )),
};
const DEPTH_AT_CAP_VALUE: Subject = Subject {
    label: "depth_at_cap_value",
    ndjson: m5_fixture_bytes!("depth_at_cap_value.ndjson"),
    root: "LeanLoomPairDepth.atCapValue",
    module: "LeanLoomPairDepth",
    source: DEPTH_SOURCE,
    olean: DEPTH_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: Some((
        m5_fixture_str!("eval-depth_at_cap_value.stdout"),
        m5_fixture_str!("reduce-depth_at_cap_value.stdout"),
    )),
};
const DEPTH_OVER: Subject = Subject {
    label: "depth_over",
    ndjson: m5_fixture_bytes!("depth_over.ndjson"),
    root: "LeanLoomPairDepth.overCap",
    module: "LeanLoomPairDepth",
    source: DEPTH_SOURCE,
    olean: DEPTH_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: None,
};
const SIZE_UNDER: Subject = Subject {
    label: "size_under",
    ndjson: m5_fixture_bytes!("size_under.ndjson"),
    root: "LeanLoomPairSize.under",
    module: "LeanLoomPairSize",
    source: SIZE_SOURCE,
    olean: SIZE_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: None,
};
const SIZE_AT_CAP: Subject = Subject {
    label: "size_at_cap",
    ndjson: m5_fixture_bytes!("size_at_cap.ndjson"),
    root: "LeanLoomPairSize.atCap",
    module: "LeanLoomPairSize",
    source: SIZE_SOURCE,
    olean: SIZE_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: None,
};
const SIZE_OVER: Subject = Subject {
    label: "size_over",
    ndjson: m5_fixture_bytes!("size_over.ndjson"),
    root: "LeanLoomPairSize.over",
    module: "LeanLoomPairSize",
    source: SIZE_SOURCE,
    olean: SIZE_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: None,
};
const SIZE_WIDTH: Subject = Subject {
    label: "size_width",
    ndjson: m5_fixture_bytes!("size_width.ndjson"),
    root: "LeanLoomPairSize.width",
    module: "LeanLoomPairSize",
    source: SIZE_SOURCE,
    olean: SIZE_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: None,
};
const MIXED_STATE: Subject = Subject {
    label: "render_mixed_state",
    ndjson: m5_fixture_bytes!("render_mixed_state.ndjson"),
    root: "LeanLoomRenderMixed.mixedState",
    module: "LeanLoomRenderMixed",
    source: MIXED_SOURCE,
    olean: MIXED_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: Some((
        m5_fixture_str!("eval-render_mixed_state.stdout"),
        m5_fixture_str!("reduce-render_mixed_state.stdout"),
    )),
};
const MIXED_VALUE: Subject = Subject {
    label: "render_mixed_value",
    ndjson: m5_fixture_bytes!("render_mixed_value.ndjson"),
    root: "LeanLoomRenderMixed.mixedValue",
    module: "LeanLoomRenderMixed",
    source: MIXED_SOURCE,
    olean: MIXED_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: Some((
        m5_fixture_str!("eval-render_mixed_value.stdout"),
        m5_fixture_str!("reduce-render_mixed_value.stdout"),
    )),
};
const PADDED_STATE: Subject = Subject {
    label: "render_padded_state",
    ndjson: m5_fixture_bytes!("render_padded_state.ndjson"),
    root: "LeanLoomRenderPadded.paddedState",
    module: "LeanLoomRenderPadded",
    source: PADDED_SOURCE,
    olean: PADDED_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: Some((
        m5_fixture_str!("eval-render_padded_state.stdout"),
        m5_fixture_str!("reduce-render_padded_state.stdout"),
    )),
};
const PADDED_VALUE: Subject = Subject {
    label: "render_padded_value",
    ndjson: m5_fixture_bytes!("render_padded_value.ndjson"),
    root: "LeanLoomRenderPadded.paddedValue",
    module: "LeanLoomRenderPadded",
    source: PADDED_SOURCE,
    olean: PADDED_OLEAN,
    custody: CUSTODY_ENVELOPE,
    oracles: Some((
        m5_fixture_str!("eval-render_padded_value.stdout"),
        m5_fixture_str!("reduce-render_padded_value.stdout"),
    )),
};
const PELL_STATE: Subject = Subject {
    label: "render_pell_state",
    ndjson: m5_fixture_bytes!("render_pell_state.ndjson"),
    root: "LeanLoomRenderPell.pellState",
    module: "LeanLoomRenderPell",
    source: PELL_SOURCE,
    olean: PELL_OLEAN,
    custody: CUSTODY_RENDER,
    oracles: Some((
        m5_fixture_str!("eval-render_pell_state.stdout"),
        m5_fixture_str!("reduce-render_pell_state.stdout"),
    )),
};
const PELL_VALUE: Subject = Subject {
    label: "render_pell_value",
    ndjson: m5_fixture_bytes!("render_pell_value.ndjson"),
    root: "LeanLoomRenderPell.pellValue",
    module: "LeanLoomRenderPell",
    source: PELL_SOURCE,
    olean: PELL_OLEAN,
    custody: CUSTODY_RENDER,
    oracles: Some((
        m5_fixture_str!("eval-render_pell_value.stdout"),
        m5_fixture_str!("reduce-render_pell_value.stdout"),
    )),
};
// Card 1's hand-written targets (D0062) and constructed route controls: test oracles for target shape only. The
// translator never reads them.
const CARD1_FIB_STATE: &str = m5_fixture_str!("pair_fib_state.loom");
const CARD1_MOMENTS_STATE: &str = m5_fixture_str!("pair_moments_state.loom");
const CARD1_FIB_VALUE: &str = m5_fixture_str!("pair_fib_value.loom");
const CARD1_MOMENTS_VALUE: &str = m5_fixture_str!("pair_moments_value.loom");
const CTL_SWAP_OLD: &str = m5_fixture_str!("ctl_swap_old.loom");
const CTL_SWAP_EXIT: &str = m5_fixture_str!("ctl_swap_exit.loom");
const CTL_SEQUENTIAL: &str = m5_fixture_str!("ctl_sequential.loom");
const CTL_MOMENTS_INDEX: &str = m5_fixture_str!("ctl_moments_index.loom");
const CTL_ANCHOR_PAIR: &str = m5_fixture_str!("ctl_anchor_pair.loom");
const CTL_ANCHOR_SECOND: &str = m5_fixture_str!("ctl_anchor_second.loom");
const CTL_OVERFLOW: &str = m5_fixture_str!("ctl_overflow.loom");
const CTL_LAZY: &str = m5_fixture_str!("ctl_lazy.loom");
const CTL_STEP_CALL: &str = m5_fixture_str!("ctl_step_call.loom");
const CTL_STEP_STORE: &str = m5_fixture_str!("ctl_step_store.loom");

// The fixed limits of this card: per complete experiment (33 domain rows plus four warm repeats) a ceiling of 2,000
// ticks for the initializer, per row outside the loop, and per loop-header visit (n+1 visits for input n).
const PAIR_CEILING: u64 = 2_000;
// 2,000 + 33 x 2,000 + 561 visits x 2,000 = 1,190,000 for the domain rows; 4 x 2,000 + 68 x 2,000 = 144,000 for the
// warm repeats [32, 0, 1, 31].
const PAIR_MAX_STEPS: u64 = 1_334_000;
const PAIR_CONTROL_MAX_STEPS: u64 = 100_000;
const PAIR_CERTIFIED_DEPTH: u32 = 4;
const PAIR_RUNTIME_DEPTH: u32 = 8;
const PAIR_SETUP_CEILING: u64 = 2_000_000;
const PAIR_REPEATS: [i64; 4] = [32, 0, 1, 31];

fn context(s: &Subject) -> FreshModule<'static> {
    FreshModule {
        module: s.module,
        source: s.source,
        olean: s.olean,
        custody: s.custody,
        lean_binary_sha256: lean_transpiler::m2::LEAN_BINARY_SHA256,
        exporter_binary_sha256: lean_transpiler::m2::EXPORTER_BINARY_SHA256,
    }
}
fn id(g: &NormalizedExportV1, n: &str) -> usize {
    let v = g
        .declarations
        .iter()
        .enumerate()
        .filter(|(_, d)| d.qualified_name == LeanQualifiedName::from_dotted(n))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    assert_eq!(v.len(), 1, "{n}");
    v[0]
}
fn load(s: &Subject) -> (NormalizedExportV1, usize) {
    let raw = decode(s.ndjson).unwrap();
    assert!(raw.unresolved_constants().is_empty());
    let g = normalize_within(
        &raw,
        NormalizeBudget {
            max_work: 1_000_000,
        },
    )
    .unwrap();
    let r = id(&g, s.root);
    (g, r)
}

#[derive(Default, Debug)]
struct PairCounters {
    checks: u32,
    links: u32,
    interpreters: u32,
    invocations: u32,
}
#[derive(Debug, PartialEq, Eq)]
enum BridgeError {
    Admission(Refusal),
    Route(String),
}

fn pair_link(source: &str, unit: &str) -> Result<crate::lir::module::LirModule, String> {
    let file = SourceFile::new(source);
    Linker::new()
        .link_p0_s1_executable_lir_for_target(
            file.path(),
            SourceCompilationIdentityContextV1::new(
                vec!["lean".into(), "pair".into(), "bridge".into()],
                vec![unit.into()],
                vec![],
            )
            .unwrap(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            super::super::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
        .map_err(|e| format!("{e:#}"))
}

/// The linked census (as the M4 adapter): per function its retained source definition, instruction ticks
/// (instructions + terminators over all blocks), CFG cycle and call targets per site from the retained source call
/// associations; the root is selected through its initializer's retained closure association.
struct PairCensus {
    ticks: std::collections::BTreeMap<crate::lir::ids::LirFunctionId, u64>,
    cyclic: std::collections::BTreeSet<crate::lir::ids::LirFunctionId>,
    calls: std::collections::BTreeMap<
        crate::lir::ids::LirFunctionId,
        Vec<crate::lir::ids::LirFunctionId>,
    >,
    source_name: std::collections::BTreeMap<crate::lir::ids::LirFunctionId, String>,
    acquiring: std::collections::BTreeSet<crate::lir::ids::LirFunctionId>,
    initializer: crate::lir::ids::LirFunctionId,
    entry: crate::lir::ids::LirFunctionId,
}
impl PairCensus {
    fn nonloop(&self, f: crate::lir::ids::LirFunctionId, depth: u32) -> u64 {
        assert!(depth < 64, "PAIR_PRICE the call graph is cyclic");
        if self.cyclic.contains(&f) {
            assert!(self.calls[&f].is_empty(), "PAIR_PRICE a loop function calls");
            return self.ticks[&f];
        }
        self.ticks[&f]
            + self.calls[&f]
                .iter()
                .map(|c| self.nonloop(*c, depth + 1))
                .sum::<u64>()
    }
    fn loops(
        &self,
        f: crate::lir::ids::LirFunctionId,
        out: &mut Vec<crate::lir::ids::LirFunctionId>,
    ) {
        if self.cyclic.contains(&f) {
            out.push(f);
        }
        for c in &self.calls[&f] {
            self.loops(*c, out);
        }
    }
    fn depth(&self, f: crate::lir::ids::LirFunctionId) -> u32 {
        1 + self.calls[&f]
            .iter()
            .map(|c| self.depth(*c))
            .max()
            .unwrap_or(0)
    }
    fn initializers(&self, f: crate::lir::ids::LirFunctionId) -> u64 {
        self.calls[&f]
            .iter()
            .map(|c| {
                u64::from(
                    self.source_name
                        .get(c)
                        .is_some_and(|n| n.ends_with(" (initializer)")),
                ) + self.initializers(*c)
            })
            .sum()
    }
}
fn pair_cyclic(f: &crate::lir::function::LirFunction) -> bool {
    use crate::lir::inst::Terminator;
    let succ = |b: crate::lir::ids::BlockId| -> Vec<crate::lir::ids::BlockId> {
        match f.blocks[b].terminator.as_ref().map(|t| &t.operation) {
            Some(Terminator::Jump { target, .. }) => vec![*target],
            Some(Terminator::Branch {
                then_target,
                else_target,
                ..
            }) => vec![*then_target, *else_target],
            Some(Terminator::Switch {
                arms,
                default_target,
                ..
            }) => arms
                .iter()
                .map(|a| a.target)
                .chain(std::iter::once(*default_target))
                .collect(),
            _ => vec![],
        }
    };
    let mut color = std::collections::HashMap::new();
    for start in f.blocks.keys() {
        if color.contains_key(&start) {
            continue;
        }
        color.insert(start, 1u8);
        let mut stack = vec![(start, succ(start))];
        while let Some((b, next)) = stack.last_mut() {
            if let Some(n) = next.pop() {
                match color.get(&n).copied() {
                    Some(1) => return true,
                    Some(_) => {}
                    None => {
                        color.insert(n, 1);
                        let s = succ(n);
                        stack.push((n, s));
                    }
                }
            } else {
                color.insert(*b, 2);
                stack.pop();
            }
        }
    }
    false
}
fn pair_ops(f: &crate::lir::function::LirFunction) -> Vec<String> {
    f.instructions
        .values()
        .map(|i| {
            let text = format!("{:?}", i.operation);
            let end = text
                .find(|c: char| c == ' ' || c == '{' || c == '(')
                .unwrap_or(text.len());
            text[..end].to_string()
        })
        .collect()
}
fn pair_associate(
    label: &str,
    module: &mut crate::lir::module::LirModule,
    root: &str,
) -> PairCensus {
    use crate::lir::function::FunctionOrigin;
    use crate::lir::inst::Instruction;
    let def_of = |f: &crate::lir::function::LirFunction| -> String {
        match f.origin {
            FunctionOrigin::PrivateP0S1(origin) => format!("{:?}", origin.definition()),
            other => format!("non-private {other:?}"),
        }
    };
    let associations = {
        let abi = module
            .private_p0_s1
            .as_mut()
            .expect("private source")
            .abi_mut_for_test();
        abi.calls
            .iter()
            .map(|((d, ordinal), targets)| {
                (
                    format!("{d:?}"),
                    *ordinal,
                    targets
                        .iter()
                        .map(|t| format!("{:?}", t.definition))
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    let module = &*module;
    let source = module.private_p0_s1.as_ref().unwrap();
    let by_def = module
        .functions
        .iter()
        .map(|(id, f)| (def_of(f), id))
        .collect::<std::collections::BTreeMap<_, _>>();
    let roots = source.roots().to_vec();
    let mut source_name = std::collections::BTreeMap::new();
    for &r in &roots {
        let owner = def_of(&module.functions[r]);
        let built = source
            .closures()
            .filter(|c| format!("{:?}", c.owner) == owner)
            .collect::<Vec<_>>();
        source_name.insert(r, format!("{} (initializer)", module.functions[r].name));
        if let [only] = built.as_slice() {
            source_name.insert(only.function, module.functions[r].name.clone());
        }
    }
    let selected = roots
        .iter()
        .copied()
        .filter(|r| module.functions[*r].name == root)
        .collect::<Vec<_>>();
    assert_eq!(
        selected.len(),
        1,
        "PAIR_ROUTE {label} the source root {root} is not exactly one initializer"
    );
    let initializer = selected[0];
    let built = source
        .closures()
        .filter(|c| format!("{:?}", c.owner) == def_of(&module.functions[initializer]))
        .collect::<Vec<_>>();
    assert_eq!(
        built.len(),
        1,
        "PAIR_ROUTE {label} the root initializer does not construct exactly one callable"
    );
    let entry = built[0].function;
    let mut ticks = std::collections::BTreeMap::new();
    let mut cyclic = std::collections::BTreeSet::new();
    let mut calls = std::collections::BTreeMap::new();
    let mut acquiring = std::collections::BTreeSet::new();
    for (id, f) in module.functions.iter() {
        let def = def_of(f);
        let t = f
            .blocks
            .values()
            .map(|b| b.instructions.len() as u64 + 1)
            .sum::<u64>();
        let is_cyclic = pair_cyclic(f);
        let ops = pair_ops(f);
        let physical = f
            .instructions
            .values()
            .filter(|i| {
                matches!(
                    i.operation,
                    Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
                )
            })
            .count();
        let mut sites = Vec::new();
        for (owner, ordinal, targets) in &associations {
            if *owner != def {
                continue;
            }
            let ids = targets
                .iter()
                .map(|t| *by_def.get(t).expect("call target function"))
                .collect::<Vec<_>>();
            assert_eq!(ids.len(), 1, "PAIR_ROUTE {label} a call site with {} targets", ids.len());
            sites.push((*ordinal, ids[0]));
        }
        assert_eq!(
            physical,
            sites.len(),
            "PAIR_ROUTE {label} {}: physical calls differ from retained associations",
            f.name
        );
        for i in f.instructions.values() {
            if let Instruction::CallStatic { function, .. } = &i.operation {
                assert!(
                    sites.iter().any(|(_, t)| t == function),
                    "PAIR_ROUTE {label} a static call outside its association"
                );
            }
        }
        if ops.iter().any(|o| {
            matches!(
                o.as_str(),
                "MakeEnvironment" | "MakeClosure" | "FunctionRef" | "CallStatic" | "CallIndirect"
            ) || o.starts_with("P0S2")
                || o.starts_with("P0Store")
        }) {
            acquiring.insert(id);
        }
        println!(
            "PAIR_LINKED {label} fn {id:?} {} source {:?} params {:?} returns {} blocks {} instructions {} ticks {t} cyclic {is_cyclic} sites {:?} ops {ops:?}",
            f.name,
            source_name.get(&id),
            f.abi_signature
                .params
                .iter()
                .map(|p| (format!("{:?}", p.ty), format!("{:?}", p.role), format!("{:?}", p.ownership)))
                .collect::<Vec<_>>(),
            f.abi_signature.returns.len(),
            f.blocks.len(),
            f.instructions.len(),
            sites
                .iter()
                .map(|(o, t)| (*o, *t, source_name.get(t).cloned().unwrap_or_default()))
                .collect::<Vec<_>>()
        );
        ticks.insert(id, t);
        if is_cyclic {
            cyclic.insert(id);
        }
        calls.insert(id, sites.into_iter().map(|(_, t)| t).collect::<Vec<_>>());
    }
    println!(
        "PAIR_ROUTE {label} root {root}: initializer {initializer:?}, callable {entry:?} ({:?}) by the retained closure association",
        source_name.get(&entry)
    );
    PairCensus {
        ticks,
        cyclic,
        calls,
        source_name,
        acquiring,
        initializer,
        entry,
    }
}
/// The pre-execution certificate: the initializer once, every reached function outside the loop once per row, and
/// every complete loop-header visit (passes + 1 per row) each within the ceiling; the loop function's ABI is
/// [env, remaining, index, a, b] -> [a, b] and it calls, constructs and stores nothing. Returns the instruction bound.
fn pair_certify(
    label: &str,
    c: &PairCensus,
    module: &crate::lir::module::LirModule,
    rows: &[i64],
    repeats: &[i64],
    passes: &dyn Fn(i64) -> u64,
    max_steps: u64,
) -> u64 {
    use crate::lir::types::{AbiParameterRole, LirType};
    let init = c.nonloop(c.initializer, 0);
    let mut loops = Vec::new();
    c.loops(c.entry, &mut loops);
    assert_eq!(loops.len(), 1, "PAIR_PRICE {label}: exactly one reached loop");
    let l = loops[0];
    let signature = &module.functions[l].abi_signature;
    assert!(
        !c.acquiring.contains(&l)
            && signature.params.len() == 5
            && signature.params[0].role == AbiParameterRole::HiddenEnvironment
            && signature.params[1..]
                .iter()
                .all(|p| p.ty == LirType::I64 && p.role == AbiParameterRole::User)
            && signature.returns.len() == 2,
        "PAIR_PRICE {label}: the loop is not [env, remaining, index, a, b] -> [a, b] without acquisition"
    );
    let visit = c.ticks[&l];
    let nonloop = c.nonloop(c.entry, 0) - visit;
    let depth = c.depth(c.entry).max(c.depth(c.initializer));
    let visits = |ns: &[i64]| ns.iter().map(|n| passes(*n) + 1).sum::<u64>();
    let bound = |ns: &[i64]| ns.iter().map(|n| nonloop + (passes(*n) + 1) * visit).sum::<u64>();
    let (row_visits, repeat_visits) = (visits(rows), visits(repeats));
    let row_price = PAIR_CEILING + rows.len() as u64 * PAIR_CEILING + row_visits * PAIR_CEILING;
    let repeat_price = repeats.len() as u64 * PAIR_CEILING + repeat_visits * PAIR_CEILING;
    let row_bound = init + bound(rows);
    let repeat_bound = bound(repeats);
    println!(
        "PAIR_PRICE {label}: initializer ticks {init}; non-loop ticks per row {nonloop}; ticks per loop-header visit {visit} (each ceiling {PAIR_CEILING}); rows {} with {row_visits} visits: price {row_price}, instruction bound {row_bound}; repeats {repeats:?} with {repeat_visits} visits: price {repeat_price}, bound {repeat_bound}; physical call depth {depth} (certified <= {PAIR_CERTIFIED_DEPTH}, runtime {PAIR_RUNTIME_DEPTH}); max_steps {max_steps} (stated before initialization)",
        rows.len()
    );
    assert!(
        init <= PAIR_CEILING
            && nonloop <= PAIR_CEILING
            && visit <= PAIR_CEILING
            && depth <= PAIR_CERTIFIED_DEPTH
            && row_bound <= row_price
            && repeat_bound <= repeat_price
            && row_price + repeat_price <= max_steps,
        "PAIR_PRICE {label} NOT CERTIFIED"
    );
    println!("PAIR_PRICE {label} CERTIFIED before execution");
    row_bound + repeat_bound
}
fn pair_entry<'a>(
    label: &str,
    module: &'a crate::lir::module::LirModule,
    c: &PairCensus,
    max_steps: u64,
) -> (
    crate::lir::interpreter::Interpreter<'a>,
    crate::lir::interpreter::RuntimeValue,
) {
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    let limits = InterpreterLimits {
        max_call_depth: PAIR_RUNTIME_DEPTH,
        max_steps,
    };
    let mut interpreter = Interpreter::validate_with_limits(module, limits)
        .unwrap_or_else(|e| panic!("PAIR_ROUTE {label} REFUSED at validation: {e}"));
    let profile = executable_fund_setup(
        &interpreter,
        c.initializer,
        crate::lir::types::P0S1Profile::single(0).unwrap(),
    );
    let initialized = interpreter
        .initialize_p0_s1_root(c.initializer, profile)
        .unwrap_or_else(|e| panic!("PAIR_ROUTE {label} REFUSED at root initialization: {e:?}"));
    let [
        RuntimeValue::Function(entry),
        environment @ RuntimeValue::Environment(_),
    ] = initialized.as_slice()
    else {
        panic!("PAIR_ROUTE {label} the root did not initialize a complete callable");
    };
    assert_eq!(
        *entry, c.entry,
        "PAIR_ROUTE {label} the initialized callable differs from the retained association"
    );
    (interpreter, environment.clone())
}
fn pair_profile(
    interpreter: &crate::lir::interpreter::Interpreter<'_>,
    entry: crate::lir::ids::LirFunctionId,
) -> crate::lir::types::P0S1Profile {
    use crate::lir::types::P0S1Profile;
    executable_fund_setup(
        interpreter,
        entry,
        P0S1Profile {
            root_records: 1,
            setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
            payload_request_bytes: 0,
            initialization_words: 0,
            terminal_records: 1,
        },
    )
}
/// The source root input [borrowed env, I64 n] and the result arity: 2 lanes (a, b) for a pair root, 1 for a scalar.
fn pair_args(
    label: &str,
    module: &crate::lir::module::LirModule,
    entry: crate::lir::ids::LirFunctionId,
    environment: &crate::lir::interpreter::RuntimeValue,
    n: i64,
    results: usize,
) -> Vec<crate::lir::interpreter::RuntimeValue> {
    use crate::lir::interpreter::RuntimeValue;
    use crate::lir::types::{AbiParameterRole, LirType, ParameterOwnership};
    let signature = &module.functions[entry].abi_signature;
    let params = &signature.params;
    assert!(
        params.len() == 2
            && params[0].role == AbiParameterRole::HiddenEnvironment
            && params[0].ownership == ParameterOwnership::Borrowed
            && params[1].role == AbiParameterRole::User
            && params[1].ty == LirType::I64
            && params[1].ownership == ParameterOwnership::Trivial
            && signature.returns.len() == results,
        "PAIR_ROUTE {label} entry ABI is not [borrowed environment, I64 n] -> {results} lanes: {signature:?}"
    );
    vec![environment.clone(), RuntimeValue::I64(n)]
}
/// One complete experiment on one interpreter: one link, the census and the certified price before any interpreter,
/// the rows then the warm repeats, each invocation funded on the current state (cumulative setup derived from the
/// census: one generated context per reached initializer per invocation), its receipt checked; the root released only
/// after the last return cleanup, then a clean finish.
fn pair_sweep(
    label: &str,
    source: &str,
    root: &str,
    rows: &[i64],
    repeats: &[i64],
    results: usize,
    passes: &dyn Fn(i64) -> u64,
    max_steps: u64,
    counters: &mut PairCounters,
) -> Result<Vec<(i64, Vec<i64>)>, String> {
    counters.links += 1;
    let mut module =
        pair_link(source, root).map_err(|e| format!("PAIR_ROUTE {label} REFUSED at link: {e}"))?;
    let census = pair_associate(label, &mut module, root);
    let bound = pair_certify(label, &census, &module, rows, repeats, passes, max_steps);
    counters.interpreters += 1;
    let (mut interpreter, environment) = pair_entry(label, &module, &census, max_steps);
    use crate::lir::interpreter::{EnvironmentObject, OwnershipEvent};
    let per_context = (std::mem::size_of::<EnvironmentObject>()
        + 4 * std::mem::size_of::<OwnershipEvent>()) as u64;
    let contexts = census.initializers(census.entry);
    let invocations = (rows.len() + repeats.len()) as u64;
    let setup_first = pair_profile(&interpreter, census.entry).setup_request_bytes;
    let setup_ceiling = setup_first + invocations.saturating_sub(1) * contexts * per_context;
    println!(
        "PAIR_SETUP {label}: {contexts} generated context(s) per invocation; {per_context} bytes each; first {setup_first}; {invocations}-invocation ceiling {setup_ceiling} (limit {PAIR_SETUP_CEILING})"
    );
    assert!(setup_ceiling <= PAIR_SETUP_CEILING);
    let mut out = Vec::with_capacity(rows.len() + repeats.len());
    for (phase, n) in rows
        .iter()
        .map(|n| ("PAIR_ROW", *n))
        .chain(repeats.iter().map(|n| ("PAIR_REPEAT", *n)))
    {
        counters.invocations += 1;
        let args = pair_args(label, &module, census.entry, &environment, n, results);
        let profile = pair_profile(&interpreter, census.entry);
        assert_eq!(
            profile.setup_request_bytes,
            setup_first + out.len() as u64 * contexts * per_context
        );
        let before = interpreter.p0_s1_entry_state_for_test();
        let values = interpreter
            .execute_with_p0_s1_profile(census.entry, &args, profile)
            .map_err(|e| format!("PAIR_ROUTE {label} REFUSED at invocation n={n}: {e}"))?;
        let receipt = interpreter.p0_s1_receipt().expect("invocation receipt");
        let after = interpreter.p0_s1_entry_state_for_test();
        let got = values
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect::<Vec<_>>();
        println!(
            "{phase} {label} {n} {got:?} setup {} before {before:?} after {after:?} roots {}/{}/{} backing {}/{} metadata {}/{}",
            profile.setup_request_bytes,
            receipt.published_roots,
            receipt.released_roots,
            receipt.live_roots,
            receipt.backing_allocations,
            receipt.backing_deallocations,
            receipt.metadata_request_bytes,
            receipt.metadata_released_bytes
        );
        assert_eq!(
            (receipt.published_roots, receipt.released_roots, receipt.live_roots),
            (0, 0, 0)
        );
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(receipt.metadata_request_bytes, receipt.metadata_released_bytes);
        assert_eq!(after.2, 0, "PAIR_ROUTE {label} n={n}: the call depth returned to zero");
        assert_eq!(got.len(), results);
        out.push((n, got));
    }
    let steps = interpreter.p0_s1_entry_state_for_test().0;
    println!(
        "PAIR_ROUTE {label} steps after {} invocations {steps} (instruction bound {bound}, max_steps {max_steps})",
        out.len()
    );
    assert!(steps <= bound, "PAIR_ROUTE {label} steps exceed the certified bound");
    executable_finish(&mut interpreter, &environment);
    println!(
        "PAIR_ROUTE {label} {} invocations; root released after the last return cleanup; finish clean",
        out.len()
    );
    Ok(out)
}
/// The receiving adapter: the independent checker, every input admitted before link, then one experiment.
fn receive(
    g: &NormalizedExportV1,
    r: usize,
    ctx: FreshModule<'_>,
    t: &Translation,
    raw: &[String],
    repeats: &[i64],
    counters: &mut PairCounters,
) -> Result<Vec<(i64, Vec<i64>)>, BridgeError> {
    counters.checks += 1;
    let checked = m5::check(g, r, Some(ctx), t).map_err(BridgeError::Admission)?;
    let mut rows = Vec::with_capacity(raw.len());
    for s in raw {
        rows.push(m5::input(checked, s).map_err(BridgeError::Admission)?);
    }
    for n in repeats {
        m5::input_i64(checked, *n).map_err(BridgeError::Admission)?;
    }
    pair_sweep(
        "subject",
        &t.source,
        checked.root_name(),
        &rows,
        repeats,
        if checked.readout() == Readout::Pair { 2 } else { 1 },
        &|n| checked.loop_passes(n),
        PAIR_MAX_STEPS,
        counters,
    )
    .map_err(BridgeError::Route)
}
/// A complete, literal Lean oracle over n = 0..32 in order: (n, a, b) triples or (n, v) pairs.
fn oracle(text: &str, width: usize) -> Vec<(i64, Vec<i64>)> {
    assert!(text.trim().starts_with('[') && text.trim().ends_with(']'));
    assert!(
        text.chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace() || "[](),".contains(c)),
        "elided or nonliteral oracle"
    );
    let v = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .map(|s| s.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(v.len(), (width + 1) * 33);
    let rows = v
        .chunks_exact(width + 1)
        .map(|x| (x[0], x[1..].to_vec()))
        .collect::<Vec<_>>();
    for (i, (n, _)) in rows.iter().enumerate() {
        assert_eq!(*n, i as i64);
    }
    rows
}
/// The fixed recorded order of the domain: 0, 32, 1, 31, ..., 16 (alternating ends, then the middle).
fn domain_order() -> Vec<String> {
    let mut v = Vec::new();
    for k in 0..=16i64 {
        v.push(k);
        if 32 - k != k {
            v.push(32 - k);
        }
    }
    assert_eq!(v.len(), 33);
    v.into_iter().map(|n| n.to_string()).collect()
}
/// Card 1's hand-written target under this bridge's generic names (its own names were per root).
fn card1_renamed(loom: &str, name: &str) -> String {
    loom.replace(&format!("{name}_loop"), "m5_loop0")
        .replace(&format!("fn{{{name},{{n}}"), "fn{m5_fn0,{m5_arg0}")
        .replace("{{{n,0},", "{{{m5_arg0,0},")
}
/// The emitted target's parse depth, counted independently of the bridge: every node sits inside as many open braces
/// as its depth (the shared parser starts each line at 0), so the deepest node is the deepest brace nesting.
fn brace_depth(text: &str) -> u64 {
    let (mut open, mut deepest) = (0u64, 0u64);
    for b in text.bytes() {
        match b {
            b'{' => {
                open += 1;
                deepest = deepest.max(open);
            }
            b'}' => open -= 1,
            _ => (),
        }
    }
    deepest
}
fn authentic(s: &Subject, card1: Option<(&str, &str)>) {
    let (g, r) = load(s);
    let t = m5::translate(&g, r, Some(context(s))).unwrap();
    let checked = m5::check(&g, r, Some(context(s)), &t).unwrap();
    println!("PAIR_TRANSLATION {} {:?}", s.label, t.source);
    println!(
        "PAIR_RECEIPT {} version {} readout {:?} module {} records {} core {} (present {}) seeds {:?} domain {:?} bounds {:?} result {:?} mappings {} target depth {} bytes {}",
        s.label,
        t.receipt.version,
        t.receipt.readout,
        t.receipt.module,
        t.receipt.records.len(),
        t.receipt.core.len(),
        t.receipt.core.iter().filter(|c| c.present_in_subject).count(),
        t.receipt.seeds,
        t.receipt.domain,
        t.receipt.bounds,
        t.receipt.result_order,
        t.receipt.mappings.len(),
        t.receipt.target_depth,
        t.receipt.target_bytes
    );
    for record in &t.receipt.records {
        println!(
            "PAIR_RECORD {} {:?} {} {} {}",
            s.label,
            record.name,
            record
                .canonical_sha256
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            record.defining_module,
            record.execution_facts
        );
    }
    assert_eq!((t.receipt.version, t.receipt.domain), (9, [0, 32]));
    assert_eq!(t.receipt.module, s.module);
    // The admitted envelope is the emitted text's, counted here independently of the bridge.
    assert_eq!(
        (t.receipt.target_depth, t.receipt.target_bytes),
        (brace_depth(&t.source), t.source.len() as u64)
    );
    assert!(t.receipt.target_depth <= 32 && t.receipt.target_bytes <= 8192);
    assert_eq!(
        t.receipt.abi_order,
        ["Borrowed EnvironmentRef env", "Trivial I64 n"]
    );
    if let Some((loom, name)) = card1 {
        assert_eq!(
            t.source,
            card1_renamed(loom, name),
            "the translation differs from Card 1's hand-written target"
        );
    }
    let width = if checked.readout() == Readout::Pair { 2 } else { 1 };
    let (eval_text, reduce_text) = s.oracles.expect("oracles");
    let eval = oracle(eval_text, width);
    let reduce = oracle(reduce_text, width);
    assert_eq!(eval, reduce, "#eval and #reduce differ");
    let expected = eval.into_iter().collect::<std::collections::BTreeMap<_, _>>();
    let mut counters = PairCounters::default();
    let actual = receive(&g, r, context(s), &t, &domain_order(), &PAIR_REPEATS, &mut counters).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let (mut rows, mut comparisons) = (0, 0);
    for (n, got) in &actual[..33] {
        assert!(seen.insert(*n));
        assert_eq!(*got, expected[n], "{} n={n} against both #eval and #reduce", s.label);
        assert!(got.iter().all(|v| (0..=checked.output_max()).contains(v)));
        rows += 1;
        comparisons += 2 * got.len();
    }
    for (n, got) in &actual[33..] {
        assert_eq!(*got, expected[n], "{} warm repeat n={n}", s.label);
    }
    assert_eq!(
        (seen.len(), counters.checks, counters.links, counters.interpreters, counters.invocations),
        (33, 1, 1, 1, 37)
    );
    println!(
        "PAIR_ORACLES {}: {rows}/33 rows, {comparisons} component comparisons against #eval and #reduce; repeats {:?} equal; {counters:?}",
        s.label, PAIR_REPEATS
    );
}

#[test]
fn pair_bridge_card1_fib_state_0_32() {
    authentic(&FIB_STATE, Some((CARD1_FIB_STATE, "pair_fib_state")));
}
#[test]
fn pair_bridge_card1_moments_state_0_32() {
    authentic(&MOMENTS_STATE, Some((CARD1_MOMENTS_STATE, "pair_moments_state")));
}
#[test]
fn pair_bridge_card1_fib_value_0_32() {
    authentic(&FIB_VALUE, Some((CARD1_FIB_VALUE, "pair_fib_value")));
}
#[test]
fn pair_bridge_card1_moments_value_0_32() {
    authentic(&MOMENTS_VALUE, Some((CARD1_MOMENTS_VALUE, "pair_moments_value")));
}
// Constant lanes (Gemini's question): one component carried unchanged, or reset to a literal, on every pass. The loop
// frame admission does not enforce evolving state (executable_lir.rs admit_loop_frames, "A05 ... is not enforced").
#[test]
fn pair_bridge_constant_lane_padding() {
    authentic(&PAD_CARRY, None);
    authentic(&PAD_ZERO, None);
}
// The fresh program (decision §3): LeanLoomPairFresh was written after the checker froze (FREEZE.json), with new update
// constants and shapes, and the unchanged bridge admits it against both of its own Lean oracles.
#[test]
fn pair_bridge_fresh_program_after_freeze() {
    authentic(&FRESH_AFFINE, None);
    authentic(&FRESH_MIX, None);
}

// ---- Admission refusals: every one before link, in the translator, the checker and the adapter ----

fn refusal(g: &NormalizedExportV1, r: usize, ctx: FreshModule<'_>, expected: Refusal, label: &str) {
    let (good, gr) = load(&FIB_STATE);
    let t = m5::translate(&good, gr, Some(context(&FIB_STATE))).unwrap();
    assert_eq!(
        m5::translate(g, r, Some(ctx)).map(|_| ()),
        Err(expected),
        "translate {label}"
    );
    assert_eq!(
        m5::check(g, r, Some(ctx), &t).map(|_| ()),
        Err(expected),
        "checker {label}"
    );
    let mut c = PairCounters::default();
    assert_eq!(
        receive(g, r, ctx, &t, &["0".into()], &[], &mut c).map(|_| ()),
        Err(BridgeError::Admission(expected)),
        "adapter {label}"
    );
    assert_eq!((c.checks, c.links, c.interpreters, c.invocations), (1, 0, 0, 0));
    println!("PAIR_REFUSAL {label}: {expected}; {c:?}");
}
fn append(g: &mut NormalizedExportV1, e: LeanExprV1) -> LeanExprRef {
    let mut v = g.exprs.to_vec();
    let r = LeanExprRef(v.len() as u32);
    v.push(e);
    g.exprs = v.into();
    r
}
fn apply(g: &mut NormalizedExportV1, h: LeanExprRef, args: &[LeanExprRef]) -> LeanExprRef {
    args.iter().fold(h, |function, argument| {
        append(
            g,
            LeanExprV1::App {
                function,
                argument: *argument,
            },
        )
    })
}
fn spine(g: &NormalizedExportV1, mut r: LeanExprRef) -> (LeanExprRef, Vec<LeanExprRef>) {
    let mut a = Vec::new();
    while let LeanExprV1::App { function, argument } = g.exprs[r.0 as usize] {
        a.push(argument);
        r = function;
    }
    a.reverse();
    (r, a)
}
fn body(g: &NormalizedExportV1, r: LeanExprRef) -> LeanExprRef {
    let LeanExprV1::Lambda { body, .. } = g.exprs[r.0 as usize] else {
        panic!("lambda")
    };
    body
}
/// Copy-on-write replacement of every occurrence of `target` under `r`, rebuilding only the changed path.
fn rewrite(
    g: &mut NormalizedExportV1,
    r: LeanExprRef,
    target: LeanExprRef,
    replacement: LeanExprRef,
) -> LeanExprRef {
    if r == target {
        return replacement;
    }
    let mut e = g.exprs[r.0 as usize].clone();
    let mut changed = false;
    let mut child = |r: &mut LeanExprRef| {
        let n = rewrite(g, *r, target, replacement);
        changed |= n != *r;
        *r = n;
    };
    match &mut e {
        LeanExprV1::App { function, argument } => {
            child(function);
            child(argument);
        }
        LeanExprV1::Lambda { binder, body } | LeanExprV1::Pi { binder, body } => {
            child(&mut binder.binder_type);
            child(body);
        }
        LeanExprV1::Projection { value, .. } => child(value),
        _ => (),
    }
    if changed { append(g, e) } else { r }
}
/// Replace the root's recurrence (its innermost lambda body) with `replacement`.
fn replace_body(g: &mut NormalizedExportV1, id: usize, replacement: LeanExprRef) {
    let outer = g.declarations[id].body.unwrap();
    let mut inner = outer;
    while let LeanExprV1::Lambda { body, .. } = g.exprs[inner.0 as usize] {
        inner = body;
    }
    let new = rewrite(g, outer, inner, replacement);
    g.declarations[id].body = Some(new);
}
fn name_ref(g: &NormalizedExportV1, dotted: &str) -> LeanNameRef {
    let n = LeanQualifiedName::from_dotted(dotted);
    (0..g.names.entries.len())
        .map(|i| LeanNameRef(i as u32))
        .find(|r| g.names.qualified(*r) == n)
        .expect("name")
}
/// fibState's parts: the recurrence and its spine (head; motive, zero, successor, major), the successor body and its
/// spine (PProd.mk; Nat, Nat, nextA, nextB).
struct Parts {
    rec: LeanExprRef,
    head: LeanExprRef,
    args: Vec<LeanExprRef>,
    step: LeanExprRef,
    mk: LeanExprRef,
    mk_args: Vec<LeanExprRef>,
}
fn parts(g: &NormalizedExportV1, r: usize) -> Parts {
    let rec = body(g, g.declarations[r].body.unwrap());
    let (head, args) = spine(g, rec);
    let step = body(g, body(g, args[2]));
    let (mk, mk_args) = spine(g, step);
    Parts {
        rec,
        head,
        args,
        step,
        mk,
        mk_args,
    }
}
/// fibState with its recurrence rebuilt from new motive/zero/successor/major arguments.
fn with_args(g: &mut NormalizedExportV1, r: usize, p: &Parts, args: [LeanExprRef; 4]) {
    let rec = apply(g, p.head, &args);
    replace_body(g, r, rec);
}
/// fibState with the successor body's components replaced.
fn with_step(g: &mut NormalizedExportV1, r: usize, p: &Parts, first: LeanExprRef, second: LeanExprRef) {
    let step = apply(g, p.mk, &[p.mk_args[0], p.mk_args[1], first, second]);
    let successor = rewrite(g, p.args[2], p.step, step);
    with_args(g, r, p, [p.args[0], p.args[1], successor, p.args[3]]);
}
/// fibState with the motive's body replaced.
fn with_motive(g: &mut NormalizedExportV1, r: usize, p: &Parts, motive_body: LeanExprRef) {
    let LeanExprV1::Lambda { binder, .. } = g.exprs[p.args[0].0 as usize].clone() else {
        panic!("motive lambda")
    };
    let motive = append(
        g,
        LeanExprV1::Lambda {
            binder,
            body: motive_body,
        },
    );
    with_args(g, r, p, [motive, p.args[1], p.args[2], p.args[3]]);
}

// Card 1's 17 decode controls (D0062), each refused before link by this bridge, at its own boundary.
#[test]
fn pair_bridge_refuses_custody_mismatch() {
    let (g, r) = load(&FIB_STATE);
    let conflicting = format!(
        "{CUSTODY}CUSTODY LeanLoomPair1.fibState PProd.fst module Init.Core kind definition safety=safe hints=abbrev levels 2 extern false implemented_by none noncomputable false\n"
    );
    let mut ctx = context(&FIB_STATE);
    ctx.custody = &conflicting;
    refusal(&g, r, ctx, Refusal::Custody, "a conflicting defining-module line");
}
#[test]
fn pair_bridge_refuses_root_substitution() {
    let (g, r) = load(&FIB_STATE);
    let (gm, rm) = load(&MOMENTS_STATE);
    let other = m5::translate(&gm, rm, Some(context(&MOMENTS_STATE))).unwrap();
    assert_eq!(
        m5::check(&g, r, Some(context(&FIB_STATE)), &other).map(|_| ()),
        Err(Refusal::Target)
    );
    let mut c = PairCounters::default();
    assert_eq!(
        receive(&g, r, context(&FIB_STATE), &other, &["0".into()], &[], &mut c).map(|_| ()),
        Err(BridgeError::Admission(Refusal::Target))
    );
    assert_eq!((c.links, c.interpreters, c.invocations), (0, 0, 0));
    println!("PAIR_REFUSAL momentsState's translation offered for fibState's records: M5::Target; {c:?}");
}
#[test]
fn pair_bridge_refuses_wrong_capture_identity() {
    let (g, r) = load(&FIB_STATE);
    let mut ctx = context(&FIB_STATE);
    ctx.lean_binary_sha256 = "wrong";
    refusal(&g, r, ctx, Refusal::Toolchain, "Lean binary digest");
    let mut ctx = context(&FIB_STATE);
    ctx.exporter_binary_sha256 = "wrong";
    refusal(&g, r, ctx, Refusal::Toolchain, "exporter binary digest");
    let mut changed = g.clone();
    let mut artifact = (*changed.source_artifact).clone();
    artifact.lean_githash = "0000000000000000000000000000000000000000".into();
    let artifact = std::sync::Arc::new(artifact);
    changed.source_artifact = artifact.clone();
    for d in changed.declarations.iter_mut() {
        d.source_artifact = artifact.clone();
    }
    refusal(&changed, r, context(&FIB_STATE), Refusal::Toolchain, "capture githash");
}
#[test]
fn pair_bridge_refuses_truncated_export() {
    let half = &FIB_STATE.ndjson[..FIB_STATE.ndjson.len() / 2];
    let decoded = decode(half);
    println!("PAIR_REFUSAL truncated export at the wire decoder: {:?}", decoded.as_ref().err());
    assert!(decoded.is_err(), "a truncated export must not decode");
}
#[test]
fn pair_bridge_refuses_absent_constructor_record() {
    let (mut g, _) = load(&FIB_STATE);
    g.declarations = g
        .declarations
        .iter()
        .filter(|d| d.qualified_name != LeanQualifiedName::from_dotted("PProd.mk"))
        .cloned()
        .collect::<Vec<_>>()
        .into();
    let r = id(&g, FIB_STATE.root);
    refusal(&g, r, context(&FIB_STATE), Refusal::Reference, "PProd.mk removed");
}
#[test]
fn pair_bridge_refuses_changed_constructor_record() {
    let (mut g, r) = load(&FIB_STATE);
    let k = id(&g, "PProd.mk");
    g.declarations[k].declaration_kind = LeanDeclarationKind::Definition;
    refusal(&g, r, context(&FIB_STATE), Refusal::CoreRecord, "PProd.mk's kind changed");
}
#[test]
fn pair_bridge_refuses_dependency_substitution() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let (zero_head, zero_args) = spine(&g, p.args[1]);
    let LeanExprV1::Const {
        universe_arguments, ..
    } = g.exprs[zero_head.0 as usize].clone()
    else {
        panic!("constructor")
    };
    let pprod_name = name_ref(&g, "PProd");
    let pprod = append(
        &mut g,
        LeanExprV1::Const {
            declaration: pprod_name,
            universe_arguments,
        },
    );
    let zero = apply(&mut g, pprod, &zero_args);
    with_args(&mut g, r, &p, [p.args[0], zero, p.args[2], p.args[3]]);
    refusal(&g, r, context(&FIB_STATE), Refusal::ZeroCase, "the zero minor's constructor replaced by the PProd type");
}
#[test]
fn pair_bridge_refuses_out_of_scope_local() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let local = append(&mut g, LeanExprV1::Local { de_bruijn_index: 5 });
    with_step(&mut g, r, &p, local, p.mk_args[3]);
    refusal(&g, r, context(&FIB_STATE), Refusal::Binder, "local #5 in the step");
}
// A swapped field is a different admitted program: the bridge maps the record it is given, and the checker refuses the
// original target for it.
#[test]
fn pair_bridge_swapped_field_changes_the_target() {
    let (g0, r) = load(&FIB_STATE);
    let original = m5::translate(&g0, r, Some(context(&FIB_STATE))).unwrap();
    let mut g = g0.clone();
    let p = parts(&g, r);
    let (_, sum) = spine(&g, p.mk_args[3]);
    with_step(&mut g, r, &p, sum[4], p.mk_args[3]);
    let changed = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    println!("PAIR_SWAPPED nextA reads the old a: {:?}", changed.source);
    assert_ne!(changed.source, original.source);
    assert_eq!(
        m5::check(&g, r, Some(context(&FIB_STATE)), &original).map(|_| ()),
        Err(Refusal::Target)
    );
    let mut c = PairCounters::default();
    assert_eq!(
        receive(&g, r, context(&FIB_STATE), &original, &["0".into()], &[], &mut c).map(|_| ()),
        Err(BridgeError::Admission(Refusal::Target))
    );
    assert_eq!((c.links, c.interpreters, c.invocations), (0, 0, 0));
}
#[test]
fn pair_bridge_refuses_changed_motive() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let LeanExprV1::Lambda { binder, .. } = g.exprs[p.args[0].0 as usize].clone() else {
        panic!("motive")
    };
    with_motive(&mut g, r, &p, binder.binder_type);
    refusal(&g, r, context(&FIB_STATE), Refusal::Motive, "a constant Nat motive");
}
#[test]
fn pair_bridge_refuses_changed_universe() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let LeanExprV1::Const { declaration, .. } = g.exprs[p.head.0 as usize].clone() else {
        panic!("recursor")
    };
    let head = append(
        &mut g,
        LeanExprV1::Const {
            declaration,
            universe_arguments: vec![LeanLevelRef(0)].into(),
        },
    );
    let rec = apply(&mut g, head, &p.args);
    replace_body(&mut g, r, rec);
    refusal(&g, r, context(&FIB_STATE), Refusal::Universe, "Nat.rec.{0}");
}
#[test]
fn pair_bridge_refuses_changed_major() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let (_, zero_args) = spine(&g, p.args[1]);
    with_args(&mut g, r, &p, [p.args[0], p.args[1], p.args[2], zero_args[2]]);
    refusal(&g, r, context(&FIB_STATE), Refusal::Major, "a literal major");
}
#[test]
fn pair_bridge_refuses_foreign_recursive_result() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let foreign = append(&mut g, LeanExprV1::Local { de_bruijn_index: 1 });
    let read = match g.exprs[p.mk_args[2].0 as usize].clone() {
        LeanExprV1::App { function, .. } => LeanExprV1::App {
            function,
            argument: foreign,
        },
        LeanExprV1::Projection {
            structure,
            field_index,
            ..
        } => LeanExprV1::Projection {
            structure,
            field_index,
            value: foreign,
        },
        other => panic!("nextA {other:?}"),
    };
    let read = append(&mut g, read);
    with_step(&mut g, r, &p, read, p.mk_args[3]);
    refusal(&g, r, context(&FIB_STATE), Refusal::ForeignRecursiveResult, "a component read of the index binder");
}
#[test]
fn pair_bridge_refuses_function_valued_motive() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let root_type = g.declarations[r].declared_type;
    with_motive(&mut g, r, &p, root_type);
    refusal(&g, r, context(&FIB_STATE), Refusal::FunctionValuedMotive, "fun _ => Nat -> PProd Nat Nat");
}
#[test]
fn pair_bridge_refuses_dependent_motive() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let local = append(&mut g, LeanExprV1::Local { de_bruijn_index: 0 });
    with_motive(&mut g, r, &p, local);
    refusal(&g, r, context(&FIB_STATE), Refusal::DependentMotive, "fun t => t");
}
#[test]
fn pair_bridge_refuses_heterogeneous_motive() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let LeanExprV1::Lambda { body: pair, .. } = g.exprs[p.args[0].0 as usize].clone() else {
        panic!("motive")
    };
    let LeanExprV1::App { function, .. } = g.exprs[pair.0 as usize].clone() else {
        panic!("PProd Nat Nat")
    };
    let nested = append(
        &mut g,
        LeanExprV1::App {
            function,
            argument: pair,
        },
    );
    with_motive(&mut g, r, &p, nested);
    refusal(&g, r, context(&FIB_STATE), Refusal::HeterogeneousMotive, "PProd Nat (PProd Nat Nat)");
}
#[test]
fn pair_bridge_refuses_nested_recursion() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    with_step(&mut g, r, &p, p.mk_args[2], p.rec);
    refusal(&g, r, context(&FIB_STATE), Refusal::NestedRecursion, "a nested Nat.rec in the step");
}

// The decision's further refusals.
#[test]
fn pair_bridge_refuses_brecon_pattern_matching_held() {
    let (g, r) = load(&DIAG_PATTERN);
    refusal(&g, r, context(&DIAG_PATTERN), Refusal::StructuralRecursion, "pattern-matching momentsState (Nat.brecOn with a let)");
}
#[test]
fn pair_bridge_refuses_tail_helper_held() {
    let (g, r) = load(&DIAG_TAIL);
    refusal(&g, r, context(&DIAG_TAIL), Refusal::Arity, "tailDiag, two changing arguments");
}
#[test]
fn pair_bridge_refuses_foreign_or_unpinned_core_records() {
    // A forged non-core record reached through a core record's value: outside the pinned table.
    let (mut g, r) = load(&FIB_STATE);
    let parent = name_ref(&g, "LeanLoomPair1");
    let mut entries = g.names.entries.to_vec();
    entries.push(LeanNameEntryV1::Child {
        parent,
        segment: LeanNameSegmentV1::String("helper".into()),
    });
    let helper_name = LeanNameRef((entries.len() - 1) as u32);
    g.names.entries = entries.into();
    let mut forged = g.declarations[r].clone();
    forged.qualified_name = LeanQualifiedName::from_dotted("LeanLoomPair1.helper");
    let mut declarations = g.declarations.to_vec();
    declarations.push(forged);
    g.declarations = declarations.into();
    let reference = append(
        &mut g,
        LeanExprV1::Const {
            declaration: helper_name,
            universe_arguments: Vec::new().into(),
        },
    );
    let fst = id(&g, "PProd.fst");
    g.declarations[fst].body = Some(reference);
    refusal(&g, r, context(&FIB_STATE), Refusal::ForeignRecord, "a forged record outside the pinned table");
    // Lean's side capture places a reached core record outside Lean's own modules.
    let (g, r) = load(&FIB_STATE);
    let foreign = CUSTODY.replace("PProd.fst module Init.Prelude", "PProd.fst module Foreign.Module");
    let mut ctx = context(&FIB_STATE);
    ctx.custody = &foreign;
    refusal(&g, r, ctx, Refusal::ForeignRecord, "a core record defined outside Init");
    // A pinned core record with a different value.
    let (mut g, r) = load(&FIB_STATE);
    let add = id(&g, "Nat.add");
    let fst = id(&g, "PProd.fst");
    g.declarations[add].body = g.declarations[fst].body;
    refusal(&g, r, context(&FIB_STATE), Refusal::CoreRecord, "Nat.add's value changed");
}
#[test]
fn pair_bridge_refuses_custody_mismatches() {
    let (g, r) = load(&FIB_STATE);
    let mut ctx = context(&FIB_STATE);
    ctx.module = "AnotherModule";
    refusal(&g, r, ctx, Refusal::Custody, "the context names another module");
    let partial = CUSTODY.replace(
        "LeanLoomPair1.fibState LeanLoomPair1.fibState module LeanLoomPair1 kind definition safety=safe",
        "LeanLoomPair1.fibState LeanLoomPair1.fibState module LeanLoomPair1 kind definition safety=partial",
    );
    assert_ne!(partial, CUSTODY);
    let mut ctx = context(&FIB_STATE);
    ctx.custody = &partial;
    refusal(&g, r, ctx, Refusal::Custody, "the root's facts are not safe");
    let other_roots = CUSTODY
        .lines()
        .filter(|l| !l.starts_with("CUSTODY LeanLoomPair1.fibState ") && !l.starts_with("CUSTODY root LeanLoomPair1.fibState "))
        .map(|l| format!("{l}\n"))
        .collect::<String>();
    let mut ctx = context(&FIB_STATE);
    ctx.custody = &other_roots;
    refusal(&g, r, ctx, Refusal::Custody, "no side capture for this root");
    let missing = CUSTODY
        .lines()
        .filter(|l| !l.starts_with("CUSTODY LeanLoomPair1.fibState PProd.snd "))
        .map(|l| format!("{l}\n"))
        .collect::<String>();
    let mut ctx = context(&FIB_STATE);
    ctx.custody = &missing;
    refusal(&g, r, ctx, Refusal::Custody, "a reached record missing from the side capture");
}
#[test]
fn pair_bridge_checker_refuses_tampered_targets() {
    let (g, r) = load(&FIB_STATE);
    let t = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    let swapped = (
        "{p0_field{p0_field{f,1},0},p0_field{p0_field{f,1},1}},m5_loop0",
        "{p0_field{p0_field{f,1},1},p0_field{p0_field{f,1},0}},m5_loop0",
    );
    for (label, from, to) in [
        ("add to mul", "add{p0_field{p0_field{f,1},0}", "mul{p0_field{p0_field{f,1},0}"),
        ("exit order swapped", swapped.0, swapped.1),
        ("a seed changed", "{0,1}}}", "{1,1}}}"),
        ("the index step changed", "add{p0_field{p0_field{f,0},1},1}", "add{p0_field{p0_field{f,0},1},2}"),
        ("the fuel slot moved", "if{eq{p0_field{p0_field{f,0},0},0}", "if{eq{p0_field{p0_field{f,0},1},0}"),
    ] {
        let mut bad = t.clone();
        bad.source = bad.source.replacen(from, to, 1);
        assert_ne!(bad.source, t.source, "{label}");
        assert_eq!(
            m5::check(&g, r, Some(context(&FIB_STATE)), &bad).map(|_| ()),
            Err(Refusal::Target),
            "{label}"
        );
        println!("PAIR_TAMPER target {label}: M5::Target");
    }
    // The simultaneous update replaced by a sequential one (Card 1's control target, under this bridge's names).
    let mut bad = t.clone();
    bad.source = card1_renamed(CTL_SEQUENTIAL, "ctl_sequential");
    assert_eq!(
        m5::check(&g, r, Some(context(&FIB_STATE)), &bad).map(|_| ()),
        Err(Refusal::Target)
    );
    let (gv, rv) = load(&FIB_VALUE);
    let tv = m5::translate(&gv, rv, Some(context(&FIB_VALUE))).unwrap();
    let mut bad = tv.clone();
    bad.source = bad.source.replacen("}}},0}}", "}}},1}}", 1);
    assert_ne!(bad.source, tv.source);
    assert_eq!(
        m5::check(&gv, rv, Some(context(&FIB_VALUE)), &bad).map(|_| ()),
        Err(Refusal::Target),
        "the scalar selector swapped"
    );
}
#[test]
fn pair_bridge_checker_refuses_tampered_receipts() {
    let (g, r) = load(&FIB_STATE);
    let t = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    let mut mutations = Vec::new();
    let mut x = t.clone();
    x.receipt.version = 7;
    mutations.push(("version", x));
    let mut x = t.clone();
    x.receipt.bounds.output_max += 1;
    mutations.push(("bounds", x));
    let mut x = t.clone();
    x.receipt.seeds.reverse();
    mutations.push(("seeds", x));
    let mut x = t.clone();
    x.receipt.records[0].defining_module = "elsewhere".into();
    mutations.push(("record module", x));
    let mut x = t.clone();
    x.receipt.core[0].record_sha256[0] ^= 1;
    mutations.push(("core digest", x));
    let mut x = t.clone();
    x.receipt.context_sha256[1][0] ^= 1;
    mutations.push(("olean digest", x));
    let mut x = t.clone();
    x.receipt.mappings[0].start += 1;
    mutations.push(("mapping", x));
    let mut x = t.clone();
    x.receipt.result_order.reverse();
    mutations.push(("result order", x));
    let mut x = t.clone();
    x.receipt.target_sha256[0] ^= 1;
    mutations.push(("target digest", x));
    let mut x = t.clone();
    x.receipt.domain[1] = 33;
    mutations.push(("domain", x));
    let mut x = t.clone();
    x.receipt.target_depth += 1;
    mutations.push(("target depth", x));
    let mut x = t.clone();
    x.receipt.target_bytes -= 1;
    mutations.push(("target bytes", x));
    for (label, bad) in mutations {
        assert_eq!(
            m5::check(&g, r, Some(context(&FIB_STATE)), &bad).map(|_| ()),
            Err(Refusal::Receipt),
            "{label}"
        );
        println!("PAIR_TAMPER receipt {label}: M5::Receipt");
    }
    // The fresh-module bytes are bound: a changed source, olean or side capture no longer matches the receipt.
    let changed = format!("{PAIR1_SOURCE}\n-- changed\n");
    let mut ctx = context(&FIB_STATE);
    ctx.source = &changed;
    assert_eq!(m5::check(&g, r, Some(ctx), &t).map(|_| ()), Err(Refusal::Receipt));
    let mut olean = PAIR1_OLEAN.to_vec();
    olean[0] ^= 1;
    let mut ctx = context(&FIB_STATE);
    ctx.olean = &olean;
    assert_eq!(m5::check(&g, r, Some(ctx), &t).map(|_| ()), Err(Refusal::Receipt));
    // The same side-capture lines in another order: identical content, different bytes.
    let custody = CUSTODY
        .lines()
        .rev()
        .map(|l| format!("{l}\n"))
        .collect::<String>();
    assert_ne!(custody, CUSTODY);
    let mut ctx = context(&FIB_STATE);
    ctx.custody = &custody;
    assert_eq!(m5::check(&g, r, Some(ctx), &t).map(|_| ()), Err(Refusal::Receipt));
    assert_eq!(
        m5::check(&g, r, None, &t).map(|_| ()),
        Err(Refusal::UnknownExecutionContext)
    );
    println!("PAIR_TAMPER context bytes bound; no context refused");
}
#[test]
fn pair_bridge_range_refuses_before_link() {
    let (g, r) = load(&NEG_BIG_OUTPUT);
    refusal(&g, r, context(&NEG_BIG_OUTPUT), Refusal::Range, "the final state exceeds I64 inside the domain");
    let (g, r) = load(&NEG_HIDDEN);
    refusal(&g, r, context(&NEG_HIDDEN), Refusal::Range, "a hidden oversized intermediate with a small result");
}
// The output-bound mutation (Card 1's domain-92 mutation in this card's fixed domain): fibState's second seed raised
// from 1 to 2^62 keeps every literal within I64, but the state passes I64 inside 0..32 (2^62 + 2^62 at n = 2).
#[test]
fn pair_bridge_output_bound_mutation_refuses_before_link() {
    let (mut g, r) = load(&FIB_STATE);
    let p = parts(&g, r);
    let (mk, seeds) = spine(&g, p.args[1]);
    let (of_nat, of_nat_args) = spine(&g, seeds[3]);
    let (inst, inst_args) = spine(&g, of_nat_args[2]);
    let one = LeanExprV1::Literal(LeanLiteralV1::Natural("1".into()));
    assert_eq!((&g.exprs[of_nat_args[1].0 as usize], &g.exprs[inst_args[0].0 as usize]), (&one, &one));
    let big = append(&mut g, LeanExprV1::Literal(LeanLiteralV1::Natural("4611686018427387904".into())));
    let big_inst = apply(&mut g, inst, &[big]);
    let seed = apply(&mut g, of_nat, &[of_nat_args[0], big, big_inst]);
    let zero = apply(&mut g, mk, &[seeds[0], seeds[1], seeds[2], seed]);
    with_args(&mut g, r, &p, [p.args[0], zero, p.args[2], p.args[3]]);
    refusal(&g, r, context(&FIB_STATE), Refusal::Range, "the output-bound mutation: second seed 2^62");
}
// The importer's size caps are unchanged (decision §7; Gemini §2.3): an export one expression past 4,096 refuses whole,
// which is why the proof module stays out of the algorithm module's export.
#[test]
fn pair_bridge_size_caps_unchanged() {
    let (mut g, r) = load(&FIB_STATE);
    assert!(g.exprs.len() <= 4096);
    let filler = g.exprs[0].clone();
    let mut v = g.exprs.to_vec();
    v.resize(4097, filler);
    g.exprs = v.into();
    refusal(&g, r, context(&FIB_STATE), Refusal::Reference, "4,097 expressions (cap 4,096)");
}

// ---- The target envelope (card 0064; Claude A decision 2026-10-22, closing C310-01) ----

/// Admitted by translate, check and input, the receipt's envelope equal to the expected depth and bytes and to the
/// emitted text's (counted here independently); no link.
fn admitted(s: &Subject, depth: u64, bytes: u64) -> Translation {
    let (g, r) = load(s);
    let t = m5::translate(&g, r, Some(context(s))).unwrap_or_else(|e| panic!("{} refused: {e}", s.label));
    let checked = m5::check(&g, r, Some(context(s)), &t).unwrap_or_else(|e| panic!("{} checker: {e}", s.label));
    assert_eq!(m5::input(checked, "32"), Ok(32));
    assert_eq!((t.receipt.target_depth, t.receipt.target_bytes), (depth, bytes), "{}", s.label);
    assert_eq!((brace_depth(&t.source), t.source.len() as u64), (depth, bytes), "{}", s.label);
    println!(
        "PAIR_ENVELOPE {} admitted: target depth {depth} (cap 32), {bytes} bytes (cap 8,192)",
        s.label
    );
    t
}
// Depth: 25 additions over p.fst put a frame read of the first update at depth 32, exactly the shared parser's cap; the
// pair and the scalar root are admitted and run against both oracles.
#[test]
fn pair_bridge_envelope_depth_at_cap_runs() {
    admitted(&DEPTH_AT_CAP, 32, 498);
    admitted(&DEPTH_AT_CAP_VALUE, 32, 510);
    authentic(&DEPTH_AT_CAP, None);
    authentic(&DEPTH_AT_CAP_VALUE, None);
}
#[test]
fn pair_bridge_envelope_depth_over_refuses() {
    let (g, r) = load(&DEPTH_OVER);
    refusal(&g, r, context(&DEPTH_OVER), Refusal::Envelope, "26 additions: target depth 33 (cap 32)");
}
// Size: a shared zero DAG whose emitted target is 8,191 and exactly 8,192 bytes (the second seed's digits set the
// difference) is admitted and links on the unchanged route. Its per-visit price is above this adapter's run ceiling,
// so it is not run.
#[test]
fn pair_bridge_envelope_size_at_and_under_cap_admitted() {
    for (s, bytes) in [(&SIZE_UNDER, 8191), (&SIZE_AT_CAP, 8192)] {
        let t = admitted(s, 16, bytes);
        let mut module = pair_link(&t.source, "m5_fn0").unwrap_or_else(|e| panic!("{} REFUSED at link: {e}", s.label));
        let census = pair_associate(s.label, &mut module, "m5_fn0");
        let mut loops = Vec::new();
        census.loops(census.entry, &mut loops);
        assert_eq!(loops.len(), 1, "{}: exactly one loop", s.label);
        println!(
            "PAIR_ENVELOPE {} linked: {} ticks per loop-header visit (this adapter's run ceiling {PAIR_CEILING})",
            s.label, census.ticks[&loops[0]]
        );
    }
}
// One byte beyond the cap, and Codex C's width countermodel shape (L12: 4,096 shared literal leaves, 28,933 bytes when
// expanded): refused before link.
#[test]
fn pair_bridge_envelope_size_over_refuses() {
    let (g, r) = load(&SIZE_OVER);
    refusal(&g, r, context(&SIZE_OVER), Refusal::Envelope, "8,193 bytes (cap 8,192)");
    let (g, r) = load(&SIZE_WIDTH);
    refusal(&g, r, context(&SIZE_WIDTH), Refusal::Envelope, "the width countermodel: 28,933 bytes");
}
// D is independently enumerated from the constructed update nodes below, not from meter output.
// Each processed binary node has two child edges, there are two update roots, and at most two root clones.
fn bounded_admission<T>(distinct: usize, expanded_limit: usize, label: &str, route: &str, f: impl FnOnce() -> T) -> T {
    let (value, work) = m5::admission_work::measure(2 * distinct + 4, expanded_limit, f);
    assert!(work.arithmetic_visits > 0, "{label} {route}: meter was not reached");
    assert!(
        work.distinct_nodes <= distinct,
        "{label} {route}: unexpected arithmetic node"
    );
    assert!(
        work.arithmetic_visits <= 2 * distinct + 2,
        "{label} {route}: superlinear visits"
    );
    assert!(
        work.processed_nodes <= work.distinct_nodes,
        "{label} {route}: repeated processing"
    );
    assert!(
        work.max_processings_per_node <= 1,
        "{label} {route}: DAG node processed again"
    );
    assert!(
        work.expression_clones <= 2,
        "{label} {route}: recursive expression cloning"
    );
    assert!(
        work.evaluation_visits + work.emission_visits <= expanded_limit,
        "{label} {route}: expanded traversal before refusal"
    );
    println!("PAIR_ADMISSION_WORK {label} {route}: distinct bound {distinct}, {work:?}");
    value
}

/// Worker-local control: AFTER registers before the first ordinary M5 probe. Destruction/access behavior varies
/// by backend, so report observed availability. The destructor owns its inputs and never waits or reads AFTER.
fn passive_meter_tls_teardown(g: NormalizedExportV1, r: usize, expected: Translation, checked: m5::Checked) {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    struct After {
        graph: NormalizedExportV1,
        root: usize,
        expected: Translation,
        checked: m5::Checked,
        outcome: Arc<AtomicUsize>,
    }
    impl Drop for After {
        fn drop(&mut self) {
            // Catch locally so a broken passive probe records a failing control instead of aborting the process.
            // No measurement has been attempted on this worker before these ordinary translate/check calls.
            let passive = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let translated = m5::translate(&self.graph, self.root, Some(context(&FIB_STATE))).unwrap();
                assert_eq!(translated, self.expected);
                let actual = m5::check(&self.graph, self.root, Some(context(&FIB_STATE)), &translated).unwrap();
                assert_eq!(actual, self.checked);
            }));
            // Classify the key only after the passive calls. A successful empty measurement confirms an inactive
            // available key; the pinned std access-panic message identifies unavailability. Other panics fail.
            let availability = match std::panic::catch_unwind(|| m5::admission_work::measure(0, 0, || ())) {
                Ok(((), work)) if work == m5::admission_work::Work::default() => 1,
                Err(panic) => {
                    let message = panic
                        .downcast_ref::<String>()
                        .map(String::as_str)
                        .or_else(|| panic.downcast_ref::<&str>().copied())
                        .unwrap_or("");
                    if message.starts_with("cannot access a Thread Local Storage value during or after destruction:") {
                        2
                    } else {
                        0
                    }
                }
                _ => 0,
            };
            self.outcome
                .store(availability | if passive.is_ok() { 4 } else { 0 }, Ordering::Release);
        }
    }
    thread_local! {
        static AFTER: std::cell::RefCell<Option<After>> = const { std::cell::RefCell::new(None) };
    }
    let outcome = Arc::new(AtomicUsize::new(0));
    let worker_outcome = outcome.clone();
    std::thread::spawn(move || {
        AFTER.with(|after| {
            *after.borrow_mut() = Some(After {
                graph: g,
                root: r,
                expected,
                checked,
                outcome: worker_outcome,
            })
        });
        AFTER.with(|after| {
            let after = after.borrow();
            let owned = after.as_ref().unwrap();
            let translated = m5::translate(&owned.graph, owned.root, Some(context(&FIB_STATE))).unwrap();
            assert_eq!(translated, owned.expected);
        });
        // No measure call on the live worker: its first ordinary probe initialized the inactive ACTIVE key.
    })
    .join()
    .unwrap();
    let observed = outcome.load(Ordering::Acquire);
    assert!(
        matches!(observed, 5 | 6),
        "requires matching passive translation/check during teardown and a classified TLS state: {observed}"
    );
    println!(
        "PAIR_TLS_LIFECYCLE available_after_passive_calls={} passive_translate=true passive_check=true receipts_equal=true; no measurement during passive calls; worker joined",
        observed == 5
    );
}


#[test]
fn pair_bridge_admission_work_meter_is_scoped_and_observational() {
    let (g, r) = load(&FIB_STATE);
    let baseline = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    // An admitted target has <=8192 arithmetic nodes in its text, with 528 total domain loop visits
    // and one emission. Rejected DAG tests below instead permit exactly zero expanded visits.
    let admitted_expansion = (528 + 1) * 8192;
    let measured = bounded_admission(g.exprs.len(), admitted_expansion, "fibState", "translate", || {
        m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap()
    });
    assert_eq!(measured.source, baseline.source);
    assert_eq!(measured.receipt, baseline.receipt);
    assert!(
        std::panic::catch_unwind(|| {
            m5::admission_work::measure(0, admitted_expansion, || {
                m5::translate(&g, r, Some(context(&FIB_STATE)))
            })
        })
        .is_err(),
        "a zero work ceiling must fail at the first event"
    );
    // A panic restores the inactive state; another scoped measurement and normal translation both succeed.
    assert!(
        std::panic::catch_unwind(|| {
            m5::admission_work::measure(2 * g.exprs.len() + 4, 0, || {
                m5::translate(&g, r, Some(context(&FIB_STATE)))
            })
        })
        .is_err(),
        "expanded-visit ceiling must be enforced during range evaluation"
    );
    let checked = bounded_admission(
        g.exprs.len(),
        admitted_expansion,
        "fibState",
        "check after panic",
        || m5::check(&g, r, Some(context(&FIB_STATE)), &baseline),
    );
    assert!(checked.is_ok());
    let after = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    assert_eq!(after.source, baseline.source);
    assert_eq!(after.receipt, baseline.receipt);
    passive_meter_tls_teardown(g, r, baseline, checked.unwrap());
}

// A typed decoded mutation (as Card 1's controls): fibState's first update replaced by a doubling DAG whose expansion
// would be enormous (2^25 shared literal leaves, about 235 MB of target text; 2^30 frame reads). Admission memoises the
// shared nodes and refuses within the deterministic work ceiling, before range evaluation. Count every arithmetic
// entry and Expression clone, and require each distinct node to be processed at most once; 33 levels still meet the
// source guard first. The event ceiling stops a memoisation/recursive-clone regression without a timing dependency.
#[test]
fn pair_bridge_envelope_shared_dag_never_expanded() {
    for (levels, from_seed, expected, label) in [
        (
            25,
            true,
            Refusal::Envelope,
            "2^25 shared literal leaves: bytes past the cap",
        ),
        (30, false, Refusal::Envelope, "2^30 shared frame reads: target depth 37"),
        (
            33,
            false,
            Refusal::ArithmeticShape,
            "33 doubling levels: the source guard",
        ),
    ] {
        let (mut g, r) = load(&FIB_STATE);
        let p = parts(&g, r);
        let (_, seeds) = spine(&g, p.args[1]);
        let (add, add_args) = spine(&g, p.mk_args[3]);
        let mut node = if from_seed { seeds[2] } else { p.mk_args[2] };
        let mut distinct = std::collections::BTreeSet::from([node.0, p.mk_args[3].0, add_args[4].0, add_args[5].0]);
        for _ in 0..levels {
            node = apply(
                &mut g,
                add,
                &[add_args[0], add_args[1], add_args[2], add_args[3], node, node],
            );
            distinct.insert(node.0);
        }
        with_step(&mut g, r, &p, node, p.mk_args[3]);
        let distinct = distinct.len();
        let (good, gr) = load(&FIB_STATE);
        let t = m5::translate(&good, gr, Some(context(&FIB_STATE))).unwrap();
        let translated = bounded_admission(distinct, 0, label, "translate", || {
            m5::translate(&g, r, Some(context(&FIB_STATE))).map(|_| ())
        });
        assert_eq!(translated, Err(expected));
        let checked = bounded_admission(distinct, 0, label, "check", || {
            m5::check(&g, r, Some(context(&FIB_STATE)), &t).map(|_| ())
        });
        assert_eq!(checked, Err(expected));
        let mut counters = PairCounters::default();
        let received = bounded_admission(distinct, 0, label, "receive", || {
            receive(&g, r, context(&FIB_STATE), &t, &["0".into()], &[], &mut counters).map(|_| ())
        });
        assert_eq!(received, Err(BridgeError::Admission(expected)));
        assert_eq!(
            (
                counters.checks,
                counters.links,
                counters.interpreters,
                counters.invocations
            ),
            (1, 0, 0, 0)
        );
    }
}
// Codex F's N01: three real modules from Claude E's renderer (render_candidate.py 4d8f5271..., the full update form):
// d = 2 with coefficients 0, 1 and 2 read through `.snd`; the padded d = 1 read through `.fst`; and Pell,
// `0 * p.fst + 1 * p.snd` and `1 * p.fst + 2 * p.snd`, read through `.fst`. Every root runs on 0..32 against both
// oracles. Every rendered candidate has this shape: depth 9 and 380 bytes plus the seeds' digits (392 for a scalar root).
#[test]
fn pair_bridge_renderer_modules_0_32() {
    for (s, bytes) in [
        (&MIXED_STATE, 382),
        (&MIXED_VALUE, 394),
        (&PADDED_STATE, 382),
        (&PADDED_VALUE, 394),
        (&PELL_STATE, 382),
        (&PELL_VALUE, 394),
    ] {
        admitted(s, 9, bytes);
        authentic(s, None);
    }
}
#[test]
fn pair_bridge_domain_refusals_before_link() {
    let (g, r) = load(&FIB_STATE);
    let t = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    for (bad, expected) in [
        ("33", Refusal::OutOfDomain),
        ("99999999999999999999999", Refusal::OutOfDomain),
        ("-1", Refusal::InvalidInput),
        ("00", Refusal::InvalidInput),
        ("", Refusal::InvalidInput),
        ("+1", Refusal::InvalidInput),
        (" 1", Refusal::InvalidInput),
        ("abc", Refusal::InvalidInput),
    ] {
        let mut c = PairCounters::default();
        assert_eq!(
            receive(&g, r, context(&FIB_STATE), &t, &[bad.into()], &[], &mut c).map(|_| ()),
            Err(BridgeError::Admission(expected)),
            "{bad:?}"
        );
        assert_eq!((c.links, c.interpreters, c.invocations), (0, 0, 0));
        println!("PAIR_REFUSAL input {bad:?}: {expected}; {c:?}");
    }
}
#[test]
fn pair_bridge_refuses_out_of_grammar_captures() {
    let (g, r) = load(&NEG_LET);
    refusal(&g, r, context(&NEG_LET), Refusal::Let, "a let inside a component");
    let (g, r) = load(&NEG_ITE);
    refusal(&g, r, context(&NEG_ITE), Refusal::ArithmeticConstant, "an if-then-else in the step");
    let (g, r) = load(&NEG_PROD);
    refusal(&g, r, context(&NEG_PROD), Refusal::Result, "Prod Nat Nat rather than PProd");
}

// ---- Route controls on constructed targets (never Lean captures) ----

/// One constructed control: its own link, census, certificate and interpreter; returns each outcome.
fn control(label: &str, source: &str, unit: &str, inputs: &[i64], results: usize) -> Vec<Result<Vec<i64>, String>> {
    let mut module = pair_link(source, unit).unwrap_or_else(|e| panic!("PAIR_CONTROL {label} REFUSED at link: {e}"));
    let census = pair_associate(label, &mut module, unit);
    pair_certify(label, &census, &module, inputs, &[], &|n| n.max(0) as u64, PAIR_CONTROL_MAX_STEPS);
    let (mut interpreter, environment) = pair_entry(label, &module, &census, PAIR_CONTROL_MAX_STEPS);
    let mut out = Vec::new();
    for &n in inputs {
        let args = pair_args(label, &module, census.entry, &environment, n, results);
        let profile = pair_profile(&interpreter, census.entry);
        let result = interpreter
            .execute_with_p0_s1_profile(census.entry, &args, profile)
            .map(|v| v.iter().map(|x| x.as_i64().unwrap()).collect::<Vec<_>>());
        let receipt = interpreter.p0_s1_receipt().expect("receipt");
        let state = interpreter.p0_s1_entry_state_for_test();
        println!("PAIR_CONTROL {label} n={n} -> {result:?}; receipt {receipt:?}; state {state:?}");
        assert_eq!(
            (receipt.published_roots, receipt.released_roots, receipt.live_roots),
            (0, 0, 0)
        );
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(receipt.metadata_request_bytes, receipt.metadata_released_bytes);
        assert_eq!(state.2, 0, "the call depth unwound");
        out.push(result);
    }
    executable_finish(&mut interpreter, &environment);
    out
}
// Simultaneous update and result order: Card 1's wrong targets differ from both Lean oracles at n = 5; the anchors'
// expected values come from separate arithmetic (7 + n, 1000 + 10 n), never from the target.
#[test]
fn pair_bridge_updates_are_simultaneous_and_ordered() {
    let fib = oracle(FIB_STATE.oracles.unwrap().0, 2);
    let moments = oracle(MOMENTS_STATE.oracles.unwrap().0, 2);
    for (label, source, lean) in [
        ("ctl_swap_old", CTL_SWAP_OLD, &fib),
        ("ctl_swap_exit", CTL_SWAP_EXIT, &fib),
        ("ctl_sequential", CTL_SEQUENTIAL, &fib),
        ("ctl_moments_index", CTL_MOMENTS_INDEX, &moments),
    ] {
        let got = control(label, source, label, &[5], 2).remove(0).unwrap();
        println!("PAIR_WRONG {label} 5 {got:?} (Lean {:?}): mismatch detected {}", lean[5].1, got != lean[5].1);
        assert_ne!(got, lean[5].1, "{label}");
    }
    let pair = control("ctl_anchor_pair", CTL_ANCHOR_PAIR, "ctl_anchor_pair", &[3], 2).remove(0);
    assert_eq!(pair, Ok(vec![10, 1030]));
    let second = control("ctl_anchor_second", CTL_ANCHOR_SECOND, "ctl_anchor_second", &[3], 1).remove(0);
    assert_eq!(second, Ok(vec![1030]));
    println!("PAIR_ANCHOR n=3: pair [10, 1030] in ABI order (a, b); second component [1030]");
}
// A checked overflow in the first nonzero pass (first status, then cleanup, root release and a clean finish), its safe
// twin, an untaken faulty arm that stays lazy, and an observation stop that is terminal for its interpreter.
#[test]
fn pair_bridge_overflow_lazy_and_observation_stop() {
    let twin = control("ctl_overflow_twin", CTL_OVERFLOW, "ctl_overflow", &[0], 2).remove(0);
    assert_eq!(twin, Ok(vec![0, 2]));
    let fault = control("ctl_overflow", CTL_OVERFLOW, "ctl_overflow", &[1], 2).remove(0);
    assert_eq!(fault, Err("Integer overflow".to_string()));
    let lazy = control("ctl_lazy", CTL_LAZY, "ctl_lazy", &[32], 2).remove(0);
    assert_eq!(lazy, Ok(vec![32, 33]));
    let (g, r) = load(&FIB_STATE);
    let t = m5::translate(&g, r, Some(context(&FIB_STATE))).unwrap();
    let mut module = pair_link(&t.source, "m5_fn0").unwrap();
    let census = pair_associate("cut", &mut module, "m5_fn0");
    let mut loops = Vec::new();
    census.loops(census.entry, &mut loops);
    let visit = census.ticks[&loops[0]];
    let nonloop = census.nonloop(census.entry, 0) - visit;
    let init = census.nonloop(census.initializer, 0);
    let limit = init + (nonloop + 2 * visit) + nonloop + 8 * visit;
    println!("PAIR_CUT predeclared observation limit {limit} (initializer {init} + row n=1 bound + non-loop {nonloop} + 8 visits of {visit}), stated before the interpreter");
    pair_certify("cut", &census, &module, &[1, 32], &[], &|n| n as u64, PAIR_CONTROL_MAX_STEPS);
    let costs = {
        let (mut interpreter, environment) = pair_entry("cut_twin", &module, &census, PAIR_CONTROL_MAX_STEPS);
        let mut costs = Vec::new();
        for n in [1, 32] {
            let args = pair_args("cut_twin", &module, census.entry, &environment, n, 2);
            let profile = pair_profile(&interpreter, census.entry);
            let before = interpreter.p0_s1_entry_state_for_test().0;
            interpreter
                .execute_with_p0_s1_profile(census.entry, &args, profile)
                .expect("the positive twin completes");
            costs.push(interpreter.p0_s1_entry_state_for_test().0 - before);
        }
        executable_finish(&mut interpreter, &environment);
        costs
    };
    let (mut interpreter, environment) = pair_entry("cut", &module, &census, limit);
    let stop = format!("InterpreterStepLimit: maximum step count {limit} exceeded");
    let mut consumed = Vec::new();
    for n in [1, 32, 0] {
        let args = pair_args("cut", &module, census.entry, &environment, n, 2);
        let profile = pair_profile(&interpreter, census.entry);
        let before = interpreter.p0_s1_entry_state_for_test();
        let result = interpreter.execute_with_p0_s1_profile(census.entry, &args, profile);
        let receipt = interpreter.p0_s1_receipt().expect("receipt");
        let after = interpreter.p0_s1_entry_state_for_test();
        println!("PAIR_CUT n={n} -> {result:?}; before {before:?} after {after:?}");
        assert_eq!(
            (receipt.published_roots, receipt.released_roots, receipt.live_roots),
            (0, 0, 0)
        );
        assert_eq!(receipt.backing_allocations, receipt.backing_deallocations);
        assert_eq!(receipt.metadata_request_bytes, receipt.metadata_released_bytes);
        assert_eq!(after.2, 0, "no frame survives the stop");
        match n {
            1 => assert!(result.is_ok(), "the prior row succeeds"),
            _ => assert_eq!(result.map(|_| ()), Err(stop.clone()), "the stop is terminal"),
        }
        consumed.push(after.0 - before.0);
    }
    assert!(
        consumed[1] > costs[0] && consumed[1] + visit + nonloop < costs[1],
        "the stop fell inside a nonzero iteration"
    );
    assert_eq!(consumed[2], 0, "the next invocation stops at its first step");
    executable_finish(&mut interpreter, &environment);
    println!("PAIR_CUT the stopped row consumed {} steps (complete n=1 {}, n=32 {}); the next invocation stopped at once; cleanup, root release, clean finish", consumed[1], costs[0], costs[1]);
}
// A call or a store inside a loop step stays the route's own first-profile refusal, unchanged.
#[test]
fn pair_bridge_route_refusals_unchanged() {
    for (label, source, unit) in [
        ("a helper call in a loop step", CTL_STEP_CALL, "ctl_step_call"),
        ("a new store in a loop step", CTL_STEP_STORE, "ctl_step_store"),
    ] {
        let error = pair_link(source, unit).err().unwrap_or_else(|| panic!("{label} must refuse"));
        println!("PAIR_ROUTE_REFUSAL {label}: {error}");
        assert!(error.contains("private loop step acquires storage outside the first loop profile"));
    }
}
