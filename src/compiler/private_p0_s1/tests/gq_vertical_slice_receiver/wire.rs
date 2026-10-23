//! Candidate Q0 revision-2 wire; this test module registers no semantics.
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

pub(super) const PROFILE: &str = "831b119ed6791591912827233b43745fcedad8e6e5175984120e64d406b00ec1";
pub(super) const MAX_NODES: usize = 512;
pub(super) const MAX_SOURCE: usize = 1_048_576;
pub(super) const MAX_RECORD: usize = 131_072;
pub(super) const CHECKED: &str = include_str!("fixtures/checked.record");
pub(super) const WRAPPING: &str = include_str!("fixtures/wrapping.record");
pub(super) const L: i128 = i64::MIN as i128;
pub(super) const U: i128 = i64::MAX as i128;

pub(super) fn canonical(v: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec(v).unwrap();
    bytes.push(b'\n');
    bytes
}
pub(super) fn digest(bytes: &[u8]) -> String {
    master_graph_types::canonical::sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
pub(super) fn parse(bytes: &[u8], cap: usize) -> Result<Value> {
    ensure!(bytes.len() <= cap, "RecordBytes");
    let mut depth = 0usize;
    let mut string = false;
    for &b in bytes {
        ensure!(b.is_ascii() && b != b'\\', "CanonicalWire");
        if b == b'"' {
            string = !string;
        }
        if !string {
            if b == b'[' {
                depth += 1;
                ensure!(depth <= 32, "RecordDepth");
            }
            if b == b']' {
                depth = depth.checked_sub(1).ok_or_else(|| anyhow::anyhow!("CanonicalWire"))?;
            }
            ensure!(b != b'{' && b != b'}', "CanonicalWire");
        }
    }
    ensure!(!string && depth == 0, "CanonicalWire");
    let value: Value = serde_json::from_slice(bytes)?;
    fn arrays_and_strings(v: &Value) -> bool {
        match v {
            Value::String(s) => s.is_ascii(),
            Value::Array(a) => a.iter().all(arrays_and_strings),
            _ => false,
        }
    }
    ensure!(
        arrays_and_strings(&value) && canonical(&value) == bytes,
        "CanonicalWire"
    );
    Ok(value)
}
pub(super) fn arr(v: &Value, size: usize) -> Result<&[Value]> {
    let a = v.as_array().ok_or_else(|| anyhow::anyhow!("RecordShape"))?;
    ensure!(a.len() == size, "RecordShape");
    Ok(a)
}
pub(super) fn text(v: &Value) -> Result<&str> {
    v.as_str().ok_or_else(|| anyhow::anyhow!("RecordShape"))
}
pub(super) fn integer(v: &Value) -> Result<i64> {
    let s = text(v)?;
    ensure!(s.len() <= 20, "NumeralBits");
    let value = s.parse::<i64>()?;
    ensure!(value.to_string() == s, "CanonicalInteger");
    Ok(value)
}
fn natural(v: &Value) -> Result<i64> {
    let n = integer(v)?;
    ensure!(n >= 0, "Natural");
    Ok(n)
}

#[derive(Clone, Debug)]
pub(super) enum Node {
    Empty,
    Inc(i64),
    Cat(usize, usize),
}
#[derive(Clone, Debug)]
pub(super) struct Summary {
    pub n: i64,
    pub delta: i128,
    pub extrema: Option<(i128, i128)>,
    pub h: usize,
}
impl Summary {
    fn new(node: &Node, prior: &[Summary]) -> Result<Self> {
        Ok(match *node {
            Node::Empty => Self {
                n: 0,
                delta: 0,
                extrema: None,
                h: 0,
            },
            Node::Inc(a) => Self {
                n: 1,
                delta: a as i128,
                extrema: Some((a as i128, a as i128)),
                h: 0,
            },
            Node::Cat(l, r) => {
                let (a, b) = (&prior[l], &prior[r]);
                let n = a.n.checked_add(b.n).ok_or_else(|| anyhow::anyhow!("Length"))?;
                let delta = a
                    .delta
                    .checked_add(b.delta)
                    .ok_or_else(|| anyhow::anyhow!("Displacement"))?;
                let shifted = b
                    .extrema
                    .map(|(lo, hi)| -> Result<_> {
                        Ok((
                            a.delta.checked_add(lo).ok_or_else(|| anyhow::anyhow!("Extremum"))?,
                            a.delta.checked_add(hi).ok_or_else(|| anyhow::anyhow!("Extremum"))?,
                        ))
                    })
                    .transpose()?;
                let extrema = match (a.extrema, shifted) {
                    (None, b) => b,
                    (a, None) => a,
                    (Some((al, ah)), Some((bl, bh))) => Some((al.min(bl), ah.max(bh))),
                };
                Self {
                    n,
                    delta,
                    extrema,
                    h: 1 + a.h.max(b.h),
                }
            }
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) enum Scope {
    Whole,
    Literal(i64),
    Parameter,
}
#[derive(Clone, Debug)]
pub(super) enum Observer {
    Final,
    Any,
    First,
    Product(Box<Self>, Box<Self>),
    Project(bool, Box<Self>),
}
#[derive(Clone)]
enum Shape {
    Atom,
    Pair(Box<Self>, Box<Self>),
}
impl Observer {
    fn read(v: &Value, depth: usize) -> Result<Self> {
        ensure!(depth <= 12, "ObserverDepth");
        let a = v.as_array().ok_or_else(|| anyhow::anyhow!("Observer"))?;
        let result = match a.first().and_then(Value::as_str) {
            Some("final-value") if a.len() == 1 => Self::Final,
            Some("any-failure") if a.len() == 1 => Self::Any,
            Some("first-failure") if a.len() == 1 => Self::First,
            Some("product") if a.len() == 3 => Self::Product(
                Box::new(Self::read(&a[1], depth + 1)?),
                Box::new(Self::read(&a[2], depth + 1)?),
            ),
            Some("project") if a.len() == 3 => {
                ensure!(matches!(text(&a[1])?, "left" | "right"), "ObserverProjection");
                Self::Project(text(&a[1])? == "left", Box::new(Self::read(&a[2], depth + 1)?))
            }
            _ => bail!("UnsupportedObserver"),
        };
        result.shape()?;
        Ok(result)
    }
    fn shape(&self) -> Result<Shape> {
        Ok(match self {
            Self::Final | Self::Any | Self::First => Shape::Atom,
            Self::Product(a, b) => Shape::Pair(Box::new(a.shape()?), Box::new(b.shape()?)),
            Self::Project(left, a) => {
                let Shape::Pair(l, r) = a.shape()? else {
                    bail!("ObserverProjection");
                };
                if *left { *l } else { *r }
            }
        })
    }
    pub fn observe(&self, result: &Diagnostic) -> Value {
        match self {
            Self::Final => match result {
                Diagnostic::Complete(x) => json!(["some", x.to_string()]),
                _ => json!(["none"]),
            },
            Self::Any => json!([
                "bool",
                if matches!(result, Diagnostic::Failed(..)) {
                    "1"
                } else {
                    "0"
                }
            ]),
            Self::First => match result {
                Diagnostic::Failed(j, x) => json!(["some", [j.to_string(), x.to_string()]]),
                _ => json!(["none"]),
            },
            Self::Product(a, b) => json!(["product", a.observe(result), b.observe(result)]),
            Self::Project(left, a) => {
                let value = a.observe(result);
                value[if *left { 1 } else { 2 }].clone()
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Diagnostic {
    Complete(i64),
    Failed(i64, i64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DecodeError {
    InfrastructureSentinel,
    InvalidResult,
}
impl std::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for DecodeError {}
pub(super) fn decode(values: &[i64], k: i64, checked: bool) -> Result<Diagnostic> {
    match values {
        [0, x, 0] => Ok(Diagnostic::Complete(*x)),
        [1, j, x] if checked && *j >= 1 && *j <= k => Ok(Diagnostic::Failed(*j, *x)),
        [2, 0, 0] => Err(DecodeError::InfrastructureSentinel.into()),
        _ => Err(DecodeError::InvalidResult.into()),
    }
}

#[derive(Clone)]
pub(super) struct Request {
    pub id: String,
    pub grammar_id: String,
    pub model_id: String,
    pub observer_id: String,
    pub checked: bool,
    pub scope: Scope,
    pub observer: Observer,
    pub nodes: Vec<Node>,
    pub summaries: Vec<Summary>,
    pub root: usize,
}
impl Request {
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let v = parse(bytes, MAX_RECORD)?;
        let a = arr(&v, 5)?;
        ensure!(a[0] == "gq-request" && a[1] == "2", "RequestVersion");
        let g = arr(&a[2], 4)?;
        ensure!(g[0] == "gq-grammar" && g[1] == "1", "GrammarVersion");
        let declarations = g[3].as_array().ok_or_else(|| anyhow::anyhow!("Grammar"))?;
        ensure!(
            !declarations.is_empty() && declarations.len() <= MAX_NODES,
            "DeclarationLimit"
        );
        ensure!(natural(&g[2])? as usize == declarations.len() - 1, "Root");
        let model_bytes = canonical(&a[3]);
        let checked = if model_bytes == CHECKED.as_bytes() {
            true
        } else if model_bytes == WRAPPING.as_bytes() {
            false
        } else {
            bail!("UnsupportedModel")
        };
        let ob = arr(&a[4], 4)?;
        ensure!(ob[0] == "gq-observer" && ob[1] == "2", "ObserverVersion");
        let scope = match ob[2].as_array().map(Vec::as_slice) {
            Some([tag]) if tag == "whole" => Scope::Whole,
            Some([tag, k]) if tag == "prefix-parameter" && k == "k" => Scope::Parameter,
            Some([tag, k]) if tag == "prefix-literal" => Scope::Literal(natural(k)?),
            _ => bail!("ObserverScope"),
        };
        let observer = Observer::read(&ob[3], 0)?;
        let mut nodes = Vec::new();
        let mut summaries = Vec::new();
        let mut aliases = Vec::new();
        let mut lengths: Vec<i64> = Vec::new();
        let mut children: Vec<Vec<usize>> = Vec::new();
        fn push(node: Node, nodes: &mut Vec<Node>, summaries: &mut Vec<Summary>) -> Result<usize> {
            ensure!(nodes.len() < MAX_NODES, "NormalizedNodeLimit");
            let summary = Summary::new(&node, summaries)?;
            let id = nodes.len();
            nodes.push(node);
            summaries.push(summary);
            Ok(id)
        }
        for (i, node) in declarations.iter().enumerate() {
            let d = node.as_array().ok_or_else(|| anyhow::anyhow!("Node"))?;
            let reference = |v: &Value| -> Result<usize> {
                let id = natural(v)? as usize;
                ensure!(id < i, "BackwardReference");
                Ok(id)
            };
            let (alias, length, refs) = match d.as_slice() {
                [tag] if tag == "empty" => (push(Node::Empty, &mut nodes, &mut summaries)?, 0, vec![]),
                [tag, a] if tag == "inc" => (push(Node::Inc(integer(a)?), &mut nodes, &mut summaries)?, 1, vec![]),
                [tag, l, r] if tag == "concat" => {
                    let (l, r) = (reference(l)?, reference(r)?);
                    let n = lengths[l]
                        .checked_add(lengths[r])
                        .ok_or_else(|| anyhow::anyhow!("Length"))?;
                    (
                        push(Node::Cat(aliases[l], aliases[r]), &mut nodes, &mut summaries)?,
                        n,
                        vec![l, r],
                    )
                }
                [tag, target] if tag == "ref" => {
                    let t = reference(target)?;
                    (aliases[t], lengths[t], vec![t])
                }
                [tag, body, count] if tag == "repeat" => {
                    let body = reference(body)?;
                    let count = natural(count)?;
                    let length = lengths[body]
                        .checked_mul(count)
                        .ok_or_else(|| anyhow::anyhow!("Length"))?;
                    let alias = if count == 0 || lengths[body] == 0 {
                        push(Node::Empty, &mut nodes, &mut summaries)?
                    } else {
                        let mut value = aliases[body];
                        let bits = 64 - count.leading_zeros();
                        for bit in (0..bits - 1).rev() {
                            value = push(Node::Cat(value, value), &mut nodes, &mut summaries)?;
                            if count & (1i64 << bit) != 0 {
                                value = push(Node::Cat(value, aliases[body]), &mut nodes, &mut summaries)?;
                            }
                        }
                        value
                    };
                    (alias, length, vec![body])
                }
                _ => bail!("Node"),
            };
            aliases.push(alias);
            lengths.push(length);
            children.push(refs);
        }
        let mut reachable = vec![false; declarations.len()];
        let mut pending = vec![declarations.len() - 1];
        while let Some(i) = pending.pop() {
            if !reachable[i] {
                reachable[i] = true;
                pending.extend(&children[i]);
            }
        }
        ensure!(reachable.iter().all(|x| *x), "UnreachableDeclaration");
        // Prune normalized dead declarations only after checking all original lengths.
        let old_root = *aliases.last().unwrap();
        let mut keep = vec![false; nodes.len()];
        let mut pending = vec![old_root];
        while let Some(i) = pending.pop() {
            if !keep[i] {
                keep[i] = true;
                if let Node::Cat(l, r) = nodes[i] {
                    pending.extend([l, r]);
                }
            }
        }
        let mut remap = vec![0; nodes.len()];
        let mut kept = Vec::new();
        let mut sums = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            if keep[i] {
                remap[i] = kept.len();
                let node = match *node {
                    Node::Cat(l, r) => Node::Cat(remap[l], remap[r]),
                    _ => node.clone(),
                };
                push(node, &mut kept, &mut sums)?;
            }
        }
        let root = remap[old_root];
        ensure!(
            root + 1 == kept.len() && sums[root].n == *lengths.last().unwrap(),
            "Normalization"
        );
        if let Scope::Literal(k) = scope {
            ensure!(k <= sums[root].n, "PrefixDomain");
        }
        Ok(Self {
            id: digest(bytes),
            grammar_id: digest(&canonical(&a[2])),
            model_id: digest(&model_bytes),
            observer_id: digest(&canonical(&a[4])),
            checked,
            scope,
            observer,
            nodes: kept,
            summaries: sums,
            root,
        })
    }
    pub fn constants(&self) -> Vec<u8> {
        let nodes: Vec<Value> = self
            .nodes
            .iter()
            .map(|n| match n {
                Node::Empty => json!(["empty"]),
                Node::Inc(a) => json!(["inc", a.to_string()]),
                Node::Cat(l, r) => json!(["concat", l.to_string(), r.to_string()]),
            })
            .collect();
        let sums: Vec<Value> = self
            .summaries
            .iter()
            .map(|s| {
                let extrema = match s.extrema {
                    None => json!(["none"]),
                    Some((lo, hi)) => json!(["some", lo.to_string(), hi.to_string()]),
                };
                json!([s.n.to_string(), s.delta.to_string(), extrema, s.h.to_string()])
            })
            .collect();
        canonical(&json!([
            "gq-l1-constants",
            "1",
            self.grammar_id,
            self.model_id,
            nodes,
            sums,
            self.root.to_string(),
            (self.summaries[self.root].h + 1).to_string(),
            [
                [
                    "increment",
                    if self.checked {
                        "I64AddChecked"
                    } else {
                        "I64AddWrapping"
                    }
                ],
                ["input-carrier", "I64AddChecked"],
                ["safe-net", "I64AddWrapping"],
                ["structural-add", "I64AddChecked"],
                ["structural-sub", "I64SubChecked"],
                ["comparison", "I64Le"],
                ["equality", "I64Eq"]
            ]
        ]))
    }
    pub fn invocation(&self, bytes: &[u8]) -> Result<(i64, i64)> {
        let v = parse(bytes, 4096)?;
        let a = arr(&v, 5)?;
        ensure!(
            a[0] == "gq-invocation" && a[1] == "1" && a[2] == self.id,
            "InvocationIdentity"
        );
        let x = integer(&a[3])?;
        let k = match (&self.scope, a[4].as_array().map(Vec::as_slice)) {
            (Scope::Whole, Some([t])) if t == "none" => self.summaries[self.root].n,
            (Scope::Literal(k), Some([t])) if t == "none" => *k,
            (Scope::Parameter, Some([t, k])) if t == "k" => natural(k)?,
            _ => bail!("InvocationScope"),
        };
        ensure!(k <= self.summaries[self.root].n, "PrefixDomain");
        Ok((x, k))
    }
}
