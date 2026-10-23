//! Receiver-owned full byte renderer. Inputs are the independently parsed request
//! and recomputed all-entry summaries; no constructor annotations drive this code.
use super::*;

fn op(name: &str, args: &[String]) -> String {
    format!("{name}{{{}}}", args.join(","))
}
fn pair(a: String, b: String) -> String {
    op("", &[a, b])
}
fn field(mut value: String, path: &[usize]) -> String {
    for i in path {
        value = op("p0_field", &[value, i.to_string()]);
    }
    value
}
fn literal(n: i128) -> Result<String> {
    require((L..=U).contains(&n), Refusal::CanonicalSource)?;
    Ok(if n >= 0 {
        n.to_string()
    } else if n == L {
        op("sub", &[op("sub", &["0".into(), U.to_string()]), "1".into()])
    } else {
        op("sub", &["0".into(), (-n).to_string()])
    })
}
struct Renderer<'a> {
    request: &'a Request,
    model: Model,
    x: String,
    offset: String,
}
impl Renderer<'_> {
    fn done(&self, x: String) -> String {
        pair("0".into(), pair(x, "0".into()))
    }
    fn failed(&self) -> String {
        pair(
            "1".into(),
            pair(op("add", &[self.offset.clone(), "1".into()]), self.x.clone()),
        )
    }
    fn guard(&self, s: &Summary, good: String, bad: String) -> Result<String> {
        if self.model == Model::Wrapping || s.n == 0 {
            return Ok(good);
        }
        let (min, max) = s.extrema.ok_or(Refusal::CanonicalSource)?;
        let lo = match self.model {
            Model::Checked => L - min,
            Model::Lower => -min,
            _ => L,
        };
        let hi = match self.model {
            Model::Checked => U - max,
            Model::Upper => 7 - max,
            _ => U,
        };
        if lo > U || hi < L || lo > hi {
            return Ok(bad);
        }
        let mut conditions = Vec::new();
        if lo > L {
            conditions.push(op("<=", &[literal(lo)?, self.x.clone()]));
        }
        if hi < U {
            conditions.push(op("<=", &[self.x.clone(), literal(hi)?]));
        }
        let mut result = good;
        for condition in conditions.into_iter().rev() {
            result = op("if", &[condition, result, bad.clone()]);
        }
        Ok(result)
    }
    fn tail(&self, v: usize, x: String, k: String, o: String) -> String {
        let q = op("sub", &[field("f".into(), &[0, 0]), "1".into()]);
        op("query_loop", &[pair(pair(q, v.to_string()), pair(x, pair(k, o)))])
    }
    fn leaf(&self, index: usize) -> Result<String> {
        Ok(match self.request.nodes[index] {
            Node::Empty => self.done(self.x.clone()),
            Node::Inc(a) => {
                let suffix = if self.model == Model::Wrapping {
                    "wrapping"
                } else {
                    "checked"
                };
                let update = if a < 0 && a != i64::MIN {
                    op(&format!("sub_{suffix}"), &[self.x.clone(), literal(-(a as i128))?])
                } else {
                    op(&format!("add_{suffix}"), &[self.x.clone(), literal(a as i128)?])
                };
                self.guard(&self.request.summaries[index], self.done(update), self.failed())?
            }
            Node::Cat(left, right) => {
                let summary = &self.request.summaries[left];
                let length = literal(summary.n as i128)?;
                let k = field("f".into(), &[1, 1, 0]);
                let choose = self.tail(left, self.x.clone(), k.clone(), self.offset.clone());
                let signed = (summary.delta - L).rem_euclid(1i128 << 64) + L;
                let skip = self.tail(
                    right,
                    op("add_wrapping", &[self.x.clone(), literal(signed)?]),
                    op("sub", &[k.clone(), length.clone()]),
                    op("add", &[self.offset.clone(), length.clone()]),
                );
                let descend = self.tail(left, self.x.clone(), length.clone(), self.offset.clone());
                op(
                    "if",
                    &[op("<=", &[k, length]), choose, self.guard(summary, skip, descend)?],
                )
            }
        })
    }
    fn dispatch(&self, lo: usize, hi: usize) -> Result<String> {
        if hi - lo == 1 {
            return self.leaf(lo);
        }
        let mid = (lo + hi) / 2;
        Ok(op(
            "if",
            &[
                op("<=", &[field("f".into(), &[0, 1]), (mid - 1).to_string()]),
                self.dispatch(lo, mid)?,
                self.dispatch(mid, hi)?,
            ],
        ))
    }
}
pub(super) fn render(r: &Request, model: Model) -> Result<String> {
    let parameter = matches!(r.scope, Scope::Parameter);
    let x = if parameter { field("a".into(), &[0]) } else { "a".into() };
    let k = match r.scope {
        Scope::Parameter => field("a".into(), &[1]),
        Scope::Whole => literal(r.summaries[r.root].n as i128)?,
        Scope::Literal(n) => literal(n as i128)?,
    };
    let function = |name: &str, arg: &str, body| op("fn", &[name.into(), op("", &[arg.into()]), body]);
    if !matches!(r.nodes[r.root], Node::Cat(..)) {
        let renderer = Renderer {
            request: r,
            model,
            x: x.clone(),
            offset: "0".into(),
        };
        let mut body = renderer.leaf(r.root)?;
        if parameter {
            body = op("if", &[op("eq", &[k, "0".into()]), renderer.done(x), body]);
        } else if matches!(r.scope, Scope::Literal(0)) {
            body = renderer.done(x);
        }
        return Ok(function("main", "a", body) + "\n");
    }
    let renderer = Renderer {
        request: r,
        model,
        x: field("f".into(), &[1, 0]),
        offset: field("f".into(), &[1, 1, 1]),
    };
    let entry = op(
        "query_loop",
        &[pair(
            pair((r.summaries[r.root].h + 1).to_string(), r.root.to_string()),
            pair(x, pair(k, "0".into())),
        )],
    );
    let body = op(
        "if",
        &[
            op("eq", &[field("f".into(), &[1, 1, 0]), "0".into()]),
            renderer.done(renderer.x.clone()),
            op(
                "if",
                &[
                    op("eq", &[field("f".into(), &[0, 0]), "0".into()]),
                    pair("2".into(), pair("0".into(), "0".into())),
                    renderer.dispatch(0, r.nodes.len())?,
                ],
            ),
        ],
    );
    let source = function("main", "a", entry) + "\n" + &function("query_loop", "f", body) + "\n";
    require(source.len() <= MAX_SOURCE, Refusal::CanonicalSource)?;
    Ok(source)
}
pub(super) fn check(s: &Submission, r: &Request, model: Model) -> Result<()> {
    require(
        s.source.as_bytes() == render(r, model)?.as_bytes(),
        Refusal::CanonicalSource,
    )
}
pub(super) fn identity() -> String {
    digest(include_bytes!("canonical.rs"))
}
