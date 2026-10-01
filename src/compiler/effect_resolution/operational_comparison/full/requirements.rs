//! Finite, source-seeded requirement correspondence. No retained answer is a seed.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Namespace {
    Intermediate,
    Callable,
    Control,
}
#[derive(Clone, Copy)]
struct Edge {
    target: usize,
    native: bool,
}
struct Node {
    namespace: Namespace,
    key: Vec<u8>,
    seeds: Vec<usize>,
    unknown: bool,
    edges: Vec<Edge>,
}
#[derive(Default)]
pub(crate) struct Value {
    pub requirements: Vec<usize>,
    pub unknown: bool,
}
#[derive(Default)]
pub(crate) struct Graph {
    nodes: Vec<Node>,
}
impl Value {
    pub fn insert(&mut self, target: usize, m: &mut Meter) -> Result<bool> {
        for &old in &self.requirements {
            m.read::<usize>()?;
            m.charge(Resource::ComparedBytes, 2 * size_of::<usize>())?;
            if old == target {
                return Ok(false);
            }
        }
        push(&mut self.requirements, target, m)?;
        Ok(true)
    }
    pub fn agrees(&self, other: &Self, m: &mut Meter) -> Result<bool> {
        m.read::<Self>()?;
        m.read::<Self>()?;
        m.charge(
            Resource::ComparedBytes,
            2 * (size_of::<usize>() + size_of::<bool>()),
        )?;
        if self.unknown != other.unknown || self.requirements.len() != other.requirements.len() {
            return Ok(false);
        }
        for &target in &self.requirements {
            m.read::<usize>()?;
            let mut found = false;
            for &candidate in &other.requirements {
                m.read::<usize>()?;
                m.charge(Resource::ComparedBytes, 2 * size_of::<usize>())?;
                found |= target == candidate;
            }
            if !found {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
impl Graph {
    pub fn find(&self, namespace: Namespace, key: &[u8], m: &mut Meter) -> Result<usize> {
        let mut found = None;
        for (i, node) in self.nodes.iter().enumerate() {
            m.read::<Node>()?;
            m.charge(Resource::Lookups, 1)?;
            m.charge(Resource::ComparedBytes, 2 * size_of::<Namespace>())?;
            if node.namespace == namespace && cmp(&node.key, key, m)?.is_eq() {
                if found.replace(i).is_some() {
                    return Err(Error::Duplicate("requirement coordinate"));
                }
            }
        }
        found.ok_or(Error::Missing("requirement coordinate"))
    }
    pub fn add(&mut self, namespace: Namespace, key: Encoder, m: &mut Meter) -> Result<usize> {
        let id = self.nodes.len();
        if namespace != Namespace::Intermediate {
            for node in &self.nodes {
                m.read::<Node>()?;
                m.charge(Resource::ComparedBytes, 2 * size_of::<Namespace>())?;
                if node.namespace == namespace && cmp(&node.key, key.as_slice(), m)?.is_eq() {
                    return Err(Error::Duplicate("requirement graph coordinate"));
                }
            }
        }
        push(
            &mut self.nodes,
            Node {
                namespace,
                key: key.into_bytes(),
                seeds: Vec::new(),
                unknown: false,
                edges: Vec::new(),
            },
            m,
        )?;
        Ok(id)
    }
    fn node(&self, id: usize, m: &mut Meter) -> Result<&Node> {
        m.read::<Node>()?;
        m.charge(Resource::Lookups, 1)?;
        self.nodes
            .get(id)
            .ok_or(Error::Missing("requirement graph node"))
    }
    pub fn seed(&mut self, source: usize, target: usize, m: &mut Meter) -> Result<()> {
        if self.node(target, m)?.namespace == Namespace::Intermediate {
            return Err(Error::DifferentUniverse("untyped requirement seed"));
        }
        self.node(source, m)?;
        // Each local seed is an actual source occurrence. Population is charged
        // once here; repeated propagation below is separately charged as work.
        push(&mut self.nodes[source].seeds, target, m)
    }
    pub fn unknown(&mut self, source: usize, m: &mut Meter) -> Result<()> {
        self.node(source, m)?;
        m.charge(Resource::Records, size_of::<bool>())?;
        self.nodes[source].unknown = true;
        Ok(())
    }
    pub fn edge(
        &mut self,
        source: usize,
        target: usize,
        native: bool,
        m: &mut Meter,
    ) -> Result<()> {
        self.node(source, m)?;
        self.node(target, m)?;
        push(&mut self.nodes[source].edges, Edge { target, native }, m)
    }
    pub fn solve(&self, native: bool, m: &mut Meter) -> Result<Vec<Value>> {
        let mut values = Vec::new();
        for node in &self.nodes {
            m.read::<Node>()?;
            let mut value = Value {
                requirements: Vec::new(),
                unknown: node.unknown,
            };
            for &seed in &node.seeds {
                m.read::<usize>()?;
                value.insert(seed, m)?;
            }
            push(&mut values, value, m)?;
        }
        // Inflationary iteration from S, never from a retained closure. Finite
        // target identities and one unknown bit make the least solution finite.
        loop {
            let mut changed = false;
            for (source, node) in self.nodes.iter().enumerate() {
                m.read::<Node>()?;
                for edge in &node.edges {
                    m.read::<Edge>()?;
                    m.charge(Resource::Lookups, 2)?;
                    if native && !edge.native {
                        continue;
                    }
                    m.read::<Value>()?;
                    let unknown = values[edge.target].unknown;
                    let count = values[edge.target].requirements.len();
                    if unknown && !values[source].unknown {
                        m.charge(Resource::Records, size_of::<bool>())?;
                        values[source].unknown = true;
                        changed = true;
                    }
                    for i in 0..count {
                        m.read::<usize>()?;
                        m.charge(Resource::Lookups, 1)?;
                        let target = values[edge.target].requirements[i];
                        changed |= values[source].insert(target, m)?;
                    }
                }
            }
            if !changed {
                return Ok(values);
            }
        }
    }
    pub fn require(&self, expected: &Value, actual: &Value, m: &mut Meter) -> Result<()> {
        if expected.agrees(actual, m)? {
            Ok(())
        } else {
            Err(Error::DifferentUniverse("native requirement construction"))
        }
    }
    pub fn emit_completeness(
        &self,
        source: usize,
        value: &Value,
        out: &mut Projection,
        m: &mut Meter,
    ) -> Result<()> {
        let node = self.node(source, m)?;
        m.read::<Value>()?;
        let mut key = Encoder::new();
        key.raw(&node.key, m)?;
        let mut encoded = Encoder::new();
        encoded.tag(
            if !value.requirements.is_empty() {
                2
            } else if value.unknown {
                3
            } else {
                1
            },
            m,
        )?;
        encoded.bool(value.unknown, m)?;
        out.add(Channel::Completeness, key, encoded, m)
    }
    pub fn emit(
        &self,
        source: usize,
        value: &Value,
        native: bool,
        out: &mut Projection,
        m: &mut Meter,
    ) -> Result<()> {
        let node = self.node(source, m)?;
        if node.namespace == Namespace::Intermediate {
            return Err(Error::DifferentUniverse("untyped requirement source"));
        }
        for &target in &value.requirements {
            m.read::<usize>()?;
            let target = self.node(target, m)?;
            let mut key = Encoder::new();
            key.tag(2, m)?;
            key.bytes(&node.key, m)?;
            key.tag(
                match target.namespace {
                    Namespace::Callable => 1,
                    Namespace::Control => 2,
                    Namespace::Intermediate => {
                        return Err(Error::DifferentUniverse("untyped requirement target"));
                    }
                },
                m,
            )?;
            key.bytes(&target.key, m)?;
            if native {
                out.add_native_requirement(key, Encoder::new(), m)?;
            } else {
                out.add(Channel::Dependencies, key, Encoder::new(), m)?;
            }
        }
        // Unknown is separate from requirements, totality and failure membership.
        let mut key = Encoder::new();
        key.tag(4, m)?;
        key.bytes(&node.key, m)?;
        let mut bits = Encoder::new();
        bits.bool(value.unknown, m)?;
        if native {
            out.add_native_requirement(key, bits, m)
        } else {
            out.add(Channel::Dependencies, key, bits, m)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn meter() -> Meter {
        Meter::new(super::super::super::Limits::default())
    }
    fn node(g: &mut Graph, n: Namespace, name: u8, m: &mut Meter) -> usize {
        let mut key = Encoder::new();
        key.tag(name, m).unwrap();
        g.add(n, key, m).unwrap()
    }
    #[test]
    fn ei67_seeded_least_requirements_do_not_invent_acyclic_members() {
        let mut m = meter();
        let mut g = Graph::default();
        let a = node(&mut g, Namespace::Callable, 1, &mut m);
        let b = node(&mut g, Namespace::Callable, 2, &mut m);
        g.edge(a, b, true, &mut m).unwrap();
        let r = g.solve(false, &mut m).unwrap();
        assert!(r[a].requirements.is_empty());
        assert!(r[b].requirements.is_empty());
    }
    #[test]
    fn ei67_seeded_three_cycle_wrapper_control_and_unknown() {
        let mut m = meter();
        let mut g = Graph::default();
        let a = node(&mut g, Namespace::Callable, 1, &mut m);
        let b = node(&mut g, Namespace::Callable, 2, &mut m);
        let c = node(&mut g, Namespace::Callable, 3, &mut m);
        let w = node(&mut g, Namespace::Callable, 4, &mut m);
        let control = node(&mut g, Namespace::Control, 5, &mut m);
        for (s, t) in [(a, b), (b, c), (c, a)] {
            g.seed(s, t, &mut m).unwrap();
            g.edge(s, t, false, &mut m).unwrap();
        }
        g.edge(w, a, true, &mut m).unwrap();
        g.seed(control, control, &mut m).unwrap();
        g.unknown(c, &mut m).unwrap();
        let r = g.solve(false, &mut m).unwrap();
        for i in [a, b, c, w] {
            assert_eq!(r[i].requirements.len(), 3);
            assert!(r[i].unknown);
            assert!(!r[i].requirements.contains(&w));
        }
        assert_eq!(r[control].requirements, [control]);
        assert!(!r[control].unknown);
        let native = g.solve(true, &mut m).unwrap();
        assert_eq!(native[a].requirements, [b]);
        assert!(!native[a].unknown);
    }
    #[test]
    fn ei67_seedless_cycle_rejects_unsupported_fixed_point_and_native_omission() {
        let mut m = meter();
        let mut g = Graph::default();
        let a = node(&mut g, Namespace::Callable, 1, &mut m);
        g.edge(a, a, true, &mut m).unwrap();
        let r = g.solve(false, &mut m).unwrap();
        let mut injected = Value::default();
        injected.insert(a, &mut m).unwrap();
        assert!(g.require(&r[a], &injected, &mut m).is_err());
        g.seed(a, a, &mut m).unwrap();
        let r = g.solve(true, &mut m).unwrap();
        assert!(g.require(&r[a], &Value::default(), &mut m).is_err());
    }
    #[test]
    fn ei67_requirement_propagation_refuses_after_prior_work() {
        let mut m = meter();
        let mut g = Graph::default();
        let a = node(&mut g, Namespace::Callable, 1, &mut m);
        g.seed(a, a, &mut m).unwrap();
        g.edge(a, a, false, &mut m).unwrap();
        let mut limits = super::super::super::Limits::default();
        limits.channels[Resource::Lookups as usize] = 0;
        let mut limited = Meter::new(limits);
        assert!(g.solve(false, &mut limited).is_err());
        assert!(limited.used[Resource::Records as usize] > 0);
    }
}

#[cfg(test)]
mod read_accounting_tests {
    use super::*;
    #[test]
    fn i3d67_requirement_comparison_censuses_both_owned_payloads() {
        let left = Value {
            requirements: vec![3, 7, 9],
            unknown: false,
        };
        let right = Value {
            requirements: vec![9, 3, 7],
            unknown: false,
        };
        let bytes = 2 * size_of::<Value>()
            + (left.requirements.len() + left.requirements.len() * right.requirements.len())
                * size_of::<usize>();
        for limit in [bytes, bytes - 1] {
            let mut limits = Limits::default();
            limits.channels[Resource::SourceBytes as usize] = limit as u64;
            let mut meter = Meter::new(limits);
            let result = left.agrees(&right, &mut meter);
            if limit == bytes {
                assert_eq!(result, Ok(true));
                assert_eq!(meter.used[Resource::SourceBytes as usize], bytes as u64);
            } else {
                assert_eq!(result, Err(Error::Interrupted(Resource::SourceBytes)));
                assert!(meter.aggregate > 0);
            }
        }
    }
}
