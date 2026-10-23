//! Exact candidate template checker, with a bounded structural preflight quote.
use super::wire::*;
use crate::pcg::primitive::PrimitiveId;
use std::collections::BTreeMap;

#[derive(Clone)]
struct E {
    text: String,
    nodes: usize,
    core: BTreeMap<PrimitiveId, usize>,
}
fn atom(s: impl ToString) -> E {
    E {
        text: s.to_string(),
        nodes: 1,
        core: BTreeMap::new(),
    }
}
pub(super) fn source_primitive(name: &str) -> Option<PrimitiveId> {
    use crate::pcg::types::Intrinsic as I;
    Some(match crate::pcg::phases::binding::resolve_intrinsic(name)? {
        I::AddChecked => PrimitiveId::I64AddChecked,
        I::AddWrapping => PrimitiveId::I64AddWrapping,
        I::SubChecked => PrimitiveId::I64SubChecked,
        I::SubWrapping => PrimitiveId::I64SubWrapping,
        I::Lte => PrimitiveId::I64Le,
        I::Eq => PrimitiveId::I64Eq,
        _ => return None,
    })
}
fn call(name: &str, args: Vec<E>) -> E {
    let mut core = BTreeMap::new();
    let mut nodes = 1;
    for a in &args {
        nodes += a.nodes;
        for (&p, &n) in &a.core {
            *core.entry(p).or_default() += n;
        }
    }
    if let Some(p) = source_primitive(name) {
        *core.entry(p).or_default() += 1;
    }
    E {
        text: format!(
            "{name}{{{}}}",
            args.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(",")
        ),
        nodes,
        core,
    }
}
fn pair(a: E, b: E) -> E {
    call("", vec![a, b])
}
fn signed(n: i64) -> E {
    if n >= 0 {
        atom(n)
    } else if n == i64::MIN {
        call(
            "sub_checked",
            vec![call("sub_checked", vec![atom(0), atom(i64::MAX)]), atom(1)],
        )
    } else {
        call("sub_checked", vec![atom(0), atom(-n)])
    }
}
fn field(a: E, i: usize) -> E {
    call("p0_field", vec![a, atom(i)])
}
fn triple(tag: i64, a: E, b: E) -> E {
    pair(atom(tag), pair(a, b))
}
enum C {
    When(E, Box<C>, Box<C>),
    Exit(E),
    Tail(E),
}
fn when(condition: E, yes: C, no: C) -> C {
    C::When(condition, Box::new(yes), Box::new(no))
}
impl C {
    fn runtime_nodes(&self) -> usize {
        match self {
            Self::When(e, a, b) => e.nodes + a.runtime_nodes().max(b.runtime_nodes()),
            Self::Tail(e) | Self::Exit(e) => e.nodes + 4,
        }
    }
    fn text(&self) -> String {
        match self {
            Self::When(e, a, b) => format!("if{{{},{},{}}}", e.text, a.text(), b.text()),
            Self::Exit(e) => e.text.clone(),
            Self::Tail(e) => format!("query_loop{{{}}}", e.text),
        }
    }
    fn census(&self, depth: usize, q: &mut Quote) {
        match self {
            Self::When(e, a, b) => {
                q.conditionals += 1;
                q.add(e);
                a.census(depth + 1, q);
                b.census(depth + 1, q);
            }
            Self::Tail(e) => {
                q.tails += 1;
                q.add(e);
                q.instructions += 4;
            }
            Self::Exit(e) => {
                q.exits += 1;
                q.add(e);
                q.instructions += 4;
                // Each scalar exit scans the entire already accumulated step prefix.
                // Returned field paths cost at most 8, path <= depth+3, no loans.
                q.exit_scan_steps += q.instructions + depth + 32;
            }
        }
    }
}
#[derive(Default, Debug, Clone)]
pub(super) struct Quote {
    pub instructions: usize,
    pub conditionals: usize,
    pub tails: usize,
    pub exits: usize,
    pub exit_scan_steps: usize,
    pub paths: usize,
    pub steps: usize,
    pub blocks: usize,
    pub core: BTreeMap<PrimitiveId, usize>,
    pub kernel_steps: u64,
}
impl Quote {
    fn add(&mut self, e: &E) {
        self.instructions += e.nodes;
        for (&p, &n) in &e.core {
            *self.core.entry(p).or_default() += n;
        }
    }
}
pub(super) fn source(r: &Request) -> (String, Quote) {
    let parameter = matches!(r.scope, Scope::Parameter);
    let input = if parameter { field(atom("a"), 0) } else { atom("a") };
    let prefix = match r.scope {
        Scope::Whole => atom(r.summaries[r.root].n),
        Scope::Literal(k) => atom(k),
        Scope::Parameter => field(atom("a"), 1),
    };
    let root_simple = r.summaries[r.root].n == 0 || matches!(r.nodes[r.root], Node::Inc(_));
    let x = if root_simple {
        input.clone()
    } else {
        field(field(atom("f"), 1), 0)
    };
    let k = if root_simple {
        prefix.clone()
    } else {
        field(field(field(atom("f"), 1), 1), 0)
    };
    let off = field(field(field(atom("f"), 1), 1), 1);
    let fuel = field(field(atom("f"), 0), 0);
    let node = field(field(atom("f"), 0), 1);
    let complete = || C::Exit(triple(0, x.clone(), atom(0)));
    let increment = |a: i64| -> C {
        let good = C::Exit(triple(
            0,
            call(
                if r.checked { "add_checked" } else { "add_wrapping" },
                vec![x.clone(), signed(a)],
            ),
            atom(0),
        ));
        if !r.checked || a == 0 {
            return good;
        }
        let bad = C::Exit(triple(
            1,
            if root_simple {
                atom(1)
            } else {
                call("add_checked", vec![off.clone(), atom(1)])
            },
            x.clone(),
        ));
        let condition = if a > 0 {
            call("<=", vec![x.clone(), signed((U - a as i128) as i64)])
        } else {
            call("<=", vec![signed((L - a as i128) as i64), x.clone()])
        };
        when(condition, good, bad)
    };
    let mut quote = Quote {
        instructions: 64,
        ..Default::default()
    };
    if root_simple {
        let body = if r.summaries[r.root].n == 0 {
            // Admission proves prefix=0. x+prefix pins both input carriers
            // without a CFG join; this physical identity is no source increment.
            C::Exit(triple(0, call("add_checked", vec![x.clone(), prefix]), atom(0)))
        } else {
            let Node::Inc(a) = r.nodes[r.root] else { unreachable!() };
            when(call("eq", vec![prefix, atom(0)]), complete(), increment(a))
        };
        body.census(0, &mut quote);
        quote.paths = 32 + 3 * quote.conditionals + quote.exits;
        quote.blocks = 8 + 2 * quote.conditionals;
        quote.steps = quote.instructions + quote.exit_scan_steps + quote.exits + 128;
        quote.kernel_steps = 256 + (4 * body.runtime_nodes() + 32) as u64;
        return (format!("fn{{main,{{a}},{}}}\n", body.text()), quote);
    }
    let jump = |v: usize, value: E, remaining: E, offset: E| {
        C::Tail(pair(
            pair(call("sub_checked", vec![fuel.clone(), atom(1)]), atom(v)),
            pair(value, pair(remaining, offset)),
        ))
    };
    let mut cases = Vec::new();
    for n in &r.nodes {
        let case = match *n {
            Node::Empty => complete(),
            Node::Inc(a) => increment(a),
            Node::Cat(a, b) => {
                let summary = &r.summaries[a];
                let bad = || jump(a, x.clone(), atom(summary.n), off.clone());
                let right = jump(
                    b,
                    call("add_wrapping", vec![x.clone(), signed(summary.delta as i64)]),
                    call("sub_checked", vec![k.clone(), atom(summary.n)]),
                    call("add_checked", vec![off.clone(), atom(summary.n)]),
                );
                let mut rest = right;
                if r.checked {
                    if let Some((pmin, pmax)) = summary.extrema {
                        let lo = (L - pmin).max(L);
                        let hi = (U - pmax).min(U);
                        if lo > hi {
                            rest = bad();
                        } else {
                            if hi < U {
                                rest = when(call("<=", vec![x.clone(), signed(hi as i64)]), rest, bad());
                            }
                            if lo > L {
                                rest = when(call("<=", vec![signed(lo as i64), x.clone()]), rest, bad());
                            }
                        }
                    }
                }
                when(
                    call("<=", vec![k.clone(), atom(summary.n)]),
                    jump(a, x.clone(), k.clone(), off.clone()),
                    rest,
                )
            }
        };
        cases.push(case);
    }
    fn dispatch(mut cases: Vec<C>, lo: usize, node: &E) -> C {
        if cases.len() == 1 {
            return cases.pop().unwrap();
        }
        let split = cases.len() / 2;
        let right = cases.split_off(split);
        when(
            call("<=", vec![node.clone(), atom(lo + split - 1)]),
            dispatch(cases, lo, node),
            dispatch(right, lo + split, node),
        )
    }
    let body = when(
        call("eq", vec![k, atom(0)]),
        complete(),
        when(
            call("eq", vec![fuel, atom(0)]),
            C::Exit(triple(2, atom(0), atom(0))),
            dispatch(cases, 0, &node),
        ),
    );
    let entry = pair(
        pair(atom(r.summaries[r.root].h + 1), atom(r.root)),
        pair(input, pair(prefix, atom(0))),
    );
    quote.add(&entry);
    body.census(0, &mut quote);
    quote.paths = 32 + 3 * quote.conditionals + quote.exits;
    quote.blocks = 8 + 2 * quote.conditionals;
    quote.steps = quote.instructions + quote.exit_scan_steps + quote.exits + 128;
    // At most h+1 header visits. Four meter units per source-expression node
    // conservatively cover this scalar template's lowering/terminators; the
    // fixed reserve covers wrapper/call work. This is not host allocation work.
    quote.kernel_steps = 256 + (r.summaries[r.root].h as u64 + 1) * (4 * body.runtime_nodes() + 32) as u64;
    (
        format!(
            "fn{{main,{{a}},query_loop{{{}}}}}\nfn{{query_loop,{{f}},{}}}\n",
            entry.text,
            body.text()
        ),
        quote,
    )
}
