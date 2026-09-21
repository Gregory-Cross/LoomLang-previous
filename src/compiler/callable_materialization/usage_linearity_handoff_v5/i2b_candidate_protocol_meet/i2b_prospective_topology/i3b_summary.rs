//! General expression payloads. The finite EA-1 local-fact bound is not used.
use super::*;
use crate::compiler::effect_audit::{
    OrderedFailureExpr, ResourceObservationExpr, SemanticEffectExpr,
};
use crate::compiler::effect_preparation::OperationalEncodingLimits;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Shape {
    nodes: [usize; 3],
    depth: [usize; 3],
    cases: usize,
    bytes: [usize; 3],
}
fn add(a: usize, b: usize) -> Result<usize> {
    a.checked_add(b).ok_or(Error::Overflow)
}
fn mul(a: usize, b: usize) -> Result<usize> {
    a.checked_mul(b).ok_or(Error::Overflow)
}
impl Shape {
    fn mass(self) -> Result<usize> {
        add(add(self.nodes[0], self.nodes[1])?, self.nodes[2])
    }
    fn payload(self) -> Result<usize> {
        let slot = size_of::<SemanticEffectExpr>()
            .max(size_of::<OrderedFailureExpr>())
            .max(size_of::<ResourceObservationExpr>());
        add(
            mul(self.mass()?, slot)?,
            mul(
                self.cases,
                size_of::<crate::compiler::effect_audit::RecoverableFailureIdentity>(),
            )?,
        )
    }
    fn encoded(self) -> Result<usize> {
        add(add(add(self.bytes[0], self.bytes[1])?, self.bytes[2])?, 3)
    }
    fn encoding_cost(self) -> Result<kernel::Cost> {
        let mass = self.mass()?;
        // The shared encoder uses three sequential geometric stacks. Charge
        // pushes and moved frames, every pop (including three empty pops), and
        // destruction of stack allocations plus the canonical byte buffer.
        let frames = mul(add(mass, 4)?, 8 * size_of::<(usize, usize)>())?;
        Ok(kernel::Cost {
            work: [
                self.payload()? as u64,
                self.encoded()? as u64,
                0,
                mul(mass, 3)? as u64,
                0,
                add(mass, 3)? as u64,
                add(mass, 1)? as u64,
            ],
            live: add(self.encoded()?, frames)? as u64,
        })
    }
    fn joined(inputs: &[&Value], choice: bool) -> Result<Self> {
        let mut shape = Self {
            nodes: [1; 3],
            depth: [1; 3],
            cases: 0,
            bytes: [1; 3],
        };
        for k in 0..3 {
            let empty = |value: &Value| match k {
                0 => matches!(value.summary.effects, SemanticEffectExpr::Empty),
                1 => matches!(
                    value.summary.failure.ordered_failures,
                    OrderedFailureExpr::Empty
                ),
                _ => matches!(value.summary.resources, ResourceObservationExpr::Empty),
            };
            // This census mirrors only allocation/encoding shape of the shared
            // kernel's empty/singleton rules, never computes semantic facts.
            if choice && inputs.iter().all(|v| empty(v)) {
                continue;
            }
            let mut count = 0usize;
            let mut nodes = 0usize;
            let mut depth = 0usize;
            let mut bytes = 0usize;
            for input in inputs.iter().filter(|v| choice || !empty(v)) {
                count = add(count, 1)?;
                nodes = add(nodes, input.shape.nodes[k])?;
                depth = depth.max(input.shape.depth[k]);
                bytes = add(bytes, input.shape.bytes[k])?;
                if k == 1 {
                    shape.cases = add(shape.cases, input.shape.cases)?;
                }
            }
            if count != 0 {
                shape.nodes[k] = add(nodes, usize::from(count > 1))?;
                shape.depth[k] = add(depth, usize::from(count > 1))?;
                shape.bytes[k] = add(bytes, if count > 1 { 9 } else { 0 })?;
            }
        }
        shape.validate()?;
        Ok(shape)
    }
    fn validate(self) -> Result<()> {
        let l = OperationalEncodingLimits::default();
        if self.nodes.iter().any(|n| *n > l.max_expression_nodes)
            || self.depth.iter().any(|n| *n > l.max_expression_depth)
        {
            return Err(Error::Malformed("EA-3 expression limit"));
        }
        if self.encoded()? > l.max_canonical_bytes {
            return Err(Error::Malformed("EA-3 canonical byte limit"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum Expr<'a> {
    Effect(&'a SemanticEffectExpr),
    Failure(&'a OrderedFailureExpr),
    Resource(&'a ResourceObservationExpr),
}

fn census(s: &Scope, value: &OperationalSummary) -> Result<Shape> {
    let mut result = Shape::default();
    let mut pending = Owned::new(s);
    pending.push((Expr::Effect(&value.effects), 1usize))?;
    pending.push((Expr::Failure(&value.failure.ordered_failures), 1usize))?;
    pending.push((Expr::Resource(&value.resources), 1usize))?;
    while let Some((expr, depth)) = pending.pop()? {
        s.charge(
            READ,
            size_of::<ResourceObservationExpr>()
                .max(size_of::<OrderedFailureExpr>())
                .max(size_of::<SemanticEffectExpr>()),
        )?;
        let k = match expr {
            Expr::Effect(_) => 0,
            Expr::Failure(_) => 1,
            Expr::Resource(_) => 2,
        };
        result.nodes[k] = add(result.nodes[k], 1)?;
        result.depth[k] = result.depth[k].max(depth);
        let encoded=match expr {
            Expr::Effect(SemanticEffectExpr::Event(_))=>2,
            Expr::Effect(SemanticEffectExpr::Seq(_)|SemanticEffectExpr::Choice(_))=>9,
            Expr::Effect(SemanticEffectExpr::RecursiveScc{..})=>33,
            Expr::Failure(OrderedFailureExpr::Case(_))=>2,
            Expr::Failure(OrderedFailureExpr::PrioritizedCases(cs))=>add(9,cs.len())?,
            Expr::Failure(OrderedFailureExpr::Seq(_)|OrderedFailureExpr::Choice(_))=>9,
            Expr::Failure(OrderedFailureExpr::RecursiveScc{..})=>33,
            Expr::Resource(ResourceObservationExpr::Observe(crate::compiler::effect_audit::ResourceObservation::CallableEnvironmentConstruction{..}))=>6,
            Expr::Resource(ResourceObservationExpr::Observe(_))=>2,
            Expr::Resource(ResourceObservationExpr::Seq(_)|ResourceObservationExpr::Choice(_))=>9,
            Expr::Resource(ResourceObservationExpr::RecursiveScc{..})=>33,
            _=>1,
        };
        result.bytes[k] = add(result.bytes[k], encoded)?;
        result.validate()?;
        let child_depth = add(depth, 1)?;
        match expr {
            Expr::Effect(SemanticEffectExpr::Seq(xs) | SemanticEffectExpr::Choice(xs)) => {
                for x in xs.iter() {
                    pending.push((Expr::Effect(x), child_depth))?;
                }
            }
            Expr::Effect(
                SemanticEffectExpr::Repeat(x) | SemanticEffectExpr::RecursiveScc { body: x, .. },
            ) => {
                pending.push((Expr::Effect(x), child_depth))?;
            }
            Expr::Failure(OrderedFailureExpr::Seq(xs) | OrderedFailureExpr::Choice(xs)) => {
                for x in xs.iter() {
                    pending.push((Expr::Failure(x), child_depth))?;
                }
            }
            Expr::Failure(
                OrderedFailureExpr::Repeat(x) | OrderedFailureExpr::RecursiveScc { body: x, .. },
            ) => {
                pending.push((Expr::Failure(x), child_depth))?;
            }
            Expr::Failure(OrderedFailureExpr::PrioritizedCases(xs)) => {
                s.charge(
                    READ,
                    mul(
                        xs.len(),
                        size_of::<crate::compiler::effect_audit::RecoverableFailureIdentity>(),
                    )?,
                )?;
                result.cases = add(result.cases, xs.len())?;
            }
            Expr::Resource(
                ResourceObservationExpr::Seq(xs) | ResourceObservationExpr::Choice(xs),
            ) => {
                for x in xs.iter() {
                    pending.push((Expr::Resource(x), child_depth))?;
                }
            }
            Expr::Resource(
                ResourceObservationExpr::Repeat(x)
                | ResourceObservationExpr::RecursiveScc { body: x, .. },
            ) => {
                pending.push((Expr::Resource(x), child_depth))?;
            }
            _ => (),
        }
    }
    Ok(result)
}

/// Full retained recursion coordinates; aggregate ranks are runtime-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Entry {
    pub component: usize,
    pub member: usize,
}

#[derive(Debug)]
pub(super) struct Value {
    pub summary: OperationalSummary,
    shape: Shape,
    pub entries: Owned<Entry>,
    pub controls: Owned<control::Coordinate>,
    pub unknown: bool,
    _payload: Lease,
}

// Covers clone plus filtering/collection, possible grow/shrink overlap, a
// single-element clone, and final output. Generic Vec headers are in the stack
// or guarded row shell; allocator metadata is not logical payload.
fn reserve(s: &Scope, shape: Shape, inputs: usize) -> Result<Lease> {
    let payload = add(
        mul(shape.payload()?, 8)?,
        mul(inputs, 8 * size_of::<OperationalSummary>())?,
    )?;
    let visits = add(mul(shape.mass()?, 16)?, mul(inputs, 8)?)?;
    let bytes = u64::try_from(payload).map_err(|_| Error::Overflow)?;
    Lease::acquire(
        s,
        kernel::Cost {
            work: [bytes, bytes, 0, visits as u64, 0, 0, visits as u64],
            live: bytes,
        },
    )
}

impl Value {
    pub fn projection_work(&self) -> Result<usize> {
        self.shape.mass()
    }
    pub fn local(s: &Scope, value: &OperationalSummary) -> Result<Self> {
        let shape = census(s, value)?;
        let payload = reserve(s, shape, 1)?;
        Ok(Self {
            summary: value.clone(),
            shape,
            entries: Owned::new(s),
            controls: Owned::new(s),
            unknown: false,
            _payload: payload,
        })
    }
    pub fn unknown(s: &Scope) -> Result<Self> {
        let shape = Shape {
            nodes: [1; 3],
            depth: [1; 3],
            cases: 0,
            bytes: [1; 3],
        };
        let payload = reserve(s, shape, 0)?;
        Ok(Self {
            summary: semantics::unknown_summary(),
            shape,
            entries: Owned::new(s),
            controls: Owned::new(s),
            unknown: true,
            _payload: payload,
        })
    }
    pub fn recursive(
        s: &Scope,
        entry: Entry,
        fingerprint: crate::compiler::effect_audit::OperationalSccFingerprint,
    ) -> Result<Self> {
        let shape = Shape {
            nodes: [2; 3],
            depth: [2; 3],
            cases: 0,
            bytes: [34; 3],
        };
        let payload = reserve(s, shape, 0)?;
        let mut entries = Owned::new(s);
        entries.push(entry)?;
        Ok(Self {
            summary: semantics::recursive_projection(fingerprint),
            shape,
            entries,
            controls: Owned::new(s),
            unknown: false,
            _payload: payload,
        })
    }
    pub fn combine(s: &Scope, inputs: &[&Self], choice: bool) -> Result<Self> {
        s.charge(
            READ,
            mul(
                inputs.len(),
                3 * (size_of::<Shape>() + 2 * size_of::<OperationalSummary>()),
            )?,
        )?;
        let bound = Shape::joined(inputs, choice)?;
        let payload = reserve(s, bound, inputs.len())?;
        let summary = semantics::combine_summaries(inputs.iter().map(|x| &x.summary), choice);
        let shape = census(s, &summary)?;
        if shape != bound {
            return Err(Error::Malformed("EA-3 composition census drift"));
        }
        let mut entries = Owned::new(s);
        let mut controls = Owned::new(s);
        let mut unknown = false;
        for value in inputs {
            unknown |= value.unknown;
            for &entry in value.entries.iter() {
                read::<Entry>(s)?;
                entries.push(entry)?;
            }
            for &coordinate in value.controls.iter() {
                read::<control::Coordinate>(s)?;
                controls.push(coordinate)?;
            }
        }
        sort(&mut entries, |a, b| s.scalar_cmp(a, b))?;
        let mut end = 0;
        for i in 0..entries.len() {
            if end == 0
                || s.scalar_cmp(&entries[i], &entries[end - 1])? != std::cmp::Ordering::Equal
            {
                entries[end] = entries[i];
                end += 1;
            }
        }
        entries.truncate(end);
        normalize(s, &mut controls)?;
        Ok(Self {
            summary,
            shape,
            entries,
            controls,
            unknown,
            _payload: payload,
        })
    }
    pub fn dispatch(s: &Scope, inputs: &[&Self]) -> Result<Self> {
        if inputs.is_empty() {
            return Err(Error::Malformed("EA-3D empty callback dispatch"));
        }
        if inputs.len() == 1 {
            return Self::combine(s, inputs, false);
        }
        let mut bound = Shape {
            nodes: [1; 3],
            depth: [1; 3],
            cases: 0,
            bytes: [9; 3],
        };
        for value in inputs {
            read::<Shape>(s)?;
            for k in 0..3 {
                bound.nodes[k] = add(bound.nodes[k], value.shape.nodes[k])?;
                bound.depth[k] = bound.depth[k].max(add(value.shape.depth[k], 1)?);
                bound.bytes[k] = add(bound.bytes[k], value.shape.bytes[k])?;
            }
            bound.cases = add(bound.cases, value.shape.cases)?;
        }
        bound.validate()?;
        let payload = reserve(s, bound, inputs.len())?;
        let summary = crate::compiler::effect_preparation::effect_control::projection::join(
            inputs.iter().map(|v| &v.summary),
        );
        let shape = census(s, &summary)?;
        if shape != bound {
            return Err(Error::Malformed("EA-3D dispatch census"));
        }
        let mut entries = Owned::new(s);
        let mut controls = Owned::new(s);
        let mut unknown = false;
        for value in inputs {
            unknown |= value.unknown;
            for &e in value.entries.iter() {
                read::<Entry>(s)?;
                entries.push(e)?;
            }
            for &c in value.controls.iter() {
                read::<control::Coordinate>(s)?;
                controls.push(c)?;
            }
        }
        normalize(s, &mut entries)?;
        normalize(s, &mut controls)?;
        Ok(Self {
            summary,
            shape,
            entries,
            controls,
            unknown,
            _payload: payload,
        })
    }
    pub fn control(
        s: &Scope,
        input: &Self,
        kind: control::Kind,
        coordinate: control::Coordinate,
        meter: &mut control::Meter,
    ) -> Result<Self> {
        read::<Shape>(s)?;
        let mut bound = input.shape;
        let (nodes, depth, bytes) = match kind {
            control::Kind::OptionMap => ([2; 3], [1; 3], [10; 3]),
            control::Kind::VectorMap => ([1, 3, 10], [1, 2, 4], [1, 12, 46]),
            control::Kind::Iterate => ([1; 3], [1; 3], [1; 3]),
        };
        for k in 0..3 {
            bound.nodes[k] = add(bound.nodes[k], nodes[k])?;
            bound.depth[k] = add(bound.depth[k], depth[k])?;
            bound.bytes[k] = add(bound.bytes[k], bytes[k])?;
        }
        if kind == control::Kind::VectorMap {
            bound.depth[2] = bound.depth[2].max(5);
        }
        bound.validate()?;
        let resource = match kind {
            control::Kind::OptionMap => control::Resource::OptionProjectionWork,
            control::Kind::VectorMap => control::Resource::VectorProjectionWork,
            control::Kind::Iterate => control::Resource::IterateProjectionWork,
        };
        meter.charge(resource, bound.mass()?)?;
        let payload = reserve(s, bound, 1)?;
        let summary = crate::compiler::effect_preparation::effect_control::projection::project(
            kind,
            &input.summary,
        );
        let shape = census(s, &summary)?;
        if shape != bound {
            return Err(Error::Malformed("EA-3D projection census drift"));
        }
        let mut entries = Owned::new(s);
        for &entry in input.entries.iter() {
            read::<Entry>(s)?;
            entries.push(entry)?;
        }
        let mut controls = Owned::new(s);
        for &c in input.controls.iter() {
            read::<control::Coordinate>(s)?;
            controls.push(c)?;
        }
        controls.push(coordinate)?;
        normalize(s, &mut controls)?;
        Ok(Self {
            summary,
            shape,
            entries,
            controls,
            unknown: input.unknown,
            _payload: payload,
        })
    }
    pub fn encode(&self, s: &Scope) -> Result<Owned<u8>> {
        s.charge(COMPARE, 2 * size_of::<Shape>())?;
        if census(s, &self.summary)? != self.shape {
            return Err(Error::Malformed("EA-3 stale expression census"));
        }
        // Three iterative encoder stacks can each grow geometrically. They run
        // sequentially; eight frames/node also covers old/new buffer overlap.
        let capacity = self.shape.encoded()?;
        let _scratch = Lease::acquire(s, self.shape.encoding_cost()?)?;
        let mut bytes = Vec::with_capacity(capacity);
        kernel::encode_resolved(
            &self.summary,
            &mut bytes,
            OperationalEncodingLimits::default(),
        )
        .map_err(|_| Error::Malformed("EA-3 summary encoding limit"))?;
        if bytes.len() != capacity {
            return Err(Error::Malformed("EA-3 encoder reservation"));
        }
        let mut result = Owned::with_capacity(s, bytes.len())?;
        result.append(&bytes)?;
        Ok(result)
    }
}

pub(super) fn normalize<T: Copy + Ord>(s: &Scope, values: &mut Owned<T>) -> Result<()> {
    sort(values, |a, b| s.scalar_cmp(a, b))?;
    let mut end = 0;
    for i in 0..values.len() {
        if end == 0 || s.scalar_cmp(&values[i], &values[end - 1])? != std::cmp::Ordering::Equal {
            values[end] = values[i];
            end += 1;
        }
    }
    values.truncate(end);
    Ok(())
}

/// May-failure membership is separate from prioritized/ordered projection.
/// Four closed kernel identities plus unknown; no equation unfolding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct MayFail {
    pub bits: u8,
    pub unknown: bool,
}
impl MayFail {
    pub fn join(&mut self, other: Self) -> bool {
        let before = *self;
        self.bits |= other.bits;
        self.unknown |= other.unknown;
        *self != before
    }
    pub fn local(s: &Scope, value: &OrderedFailureExpr) -> Result<Self> {
        use crate::compiler::effect_audit::RecoverableFailureIdentity as F;
        let bit = |case| match case {
            F::IntegerOverflow => 1,
            F::IntegerDivisionByZero => 2,
            F::InvalidBounds => 4,
            F::AllocationFailure => 8,
        };
        let mut result = Self::default();
        let mut todo = Owned::new(s);
        todo.push(value)?;
        while let Some(value) = todo.pop()? {
            read::<OrderedFailureExpr>(s)?;
            match value {
                OrderedFailureExpr::Empty => (),
                OrderedFailureExpr::Case(c) => result.bits |= bit(*c),
                OrderedFailureExpr::PrioritizedCases(cs) => {
                    for c in cs.iter() {
                        read::<F>(s)?;
                        result.bits |= bit(*c);
                    }
                }
                OrderedFailureExpr::Seq(cs) | OrderedFailureExpr::Choice(cs) => {
                    for c in cs.iter() {
                        todo.push(c)?;
                    }
                }
                OrderedFailureExpr::Repeat(c)
                | OrderedFailureExpr::RecursiveScc { body: c, .. } => {
                    todo.push(c.as_ref())?;
                }
                OrderedFailureExpr::UnknownOrdered => result.unknown = true,
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::i3a_private_adapter::tests::stack512;
    use super::*;
    use crate::compiler::effect_audit::{
        RecoverableFailureIdentity as F, SemanticEffectIdentity as E,
    };

    #[test]
    fn i3b_ea3_encoder_stack_work_includes_empty_pops_and_buffer_cleanup() {
        let shape = Shape {
            nodes: [1; 3],
            depth: [1; 3],
            cases: 0,
            bytes: [1; 3],
        };
        let cost = shape.encoding_cost().unwrap();
        assert_eq!(cost.work[VISIT], 9);
        assert_eq!(cost.work[GRAPH], 6);
        assert_eq!(cost.work[CLEANUP], 4);
        assert_eq!(cost.work[WRITE], 6);
        let huge = Shape {
            nodes: [usize::MAX, 1, 1],
            ..shape
        };
        assert!(matches!(huge.encoding_cost(), Err(Error::Overflow)));
    }

    #[test]
    fn i3b_ea3_expression_preflight_preserves_exact_depth_and_node_limits() {
        stack512(|| {
            let s = Scope::new(Limits::default()).unwrap();
            let mut effect = SemanticEffectExpr::Event(E::StandardOutputWrite);
            for _ in 1..256 {
                effect = SemanticEffectExpr::Repeat(Box::new(effect));
            }
            let max = Value::local(
                &s,
                &OperationalSummary {
                    effects: effect,
                    ..OperationalSummary::total_and_observation_free()
                },
            )
            .unwrap();
            let empty =
                Value::local(&s, &OperationalSummary::total_and_observation_free()).unwrap();
            assert_eq!(
                Value::combine(&s, &[&empty, &max], false)
                    .unwrap()
                    .shape
                    .depth[0],
                256
            );
            let prior = s.snapshot();
            assert_eq!(
                Value::combine(&s, &[&max, &max], false).unwrap_err(),
                Error::Malformed("EA-3 expression limit")
            );
            assert_eq!(s.snapshot().live, prior.live);
            assert_eq!(
                s.snapshot().work[0][WRITE],
                prior.work[0][WRITE],
                "composition allocation was never authorized"
            );
            let full = Value::local(
                &s,
                &OperationalSummary {
                    effects: SemanticEffectExpr::Seq(
                        vec![SemanticEffectExpr::Event(E::StandardOutputWrite); 16_383]
                            .into_boxed_slice(),
                    ),
                    ..OperationalSummary::total_and_observation_free()
                },
            )
            .unwrap();
            assert_eq!(full.shape.nodes[0], 16_384);
            let leaf = Value::local(
                &s,
                &OperationalSummary {
                    effects: SemanticEffectExpr::Event(E::StandardOutputWrite),
                    ..OperationalSummary::total_and_observation_free()
                },
            )
            .unwrap();
            let prior = s.snapshot();
            assert!(matches!(
                Value::combine(&s, &[&full, &leaf], false),
                Err(Error::Malformed("EA-3 expression limit"))
            ));
            assert_eq!(s.snapshot().work[0][WRITE], prior.work[0][WRITE]);
        });
    }
    #[test]
    fn i3b_ea3_general_encoding_counts_cases_and_exact_bytes_before_cloning() {
        stack512(|| {
            let s = Scope::new(Limits::default()).unwrap();
            let limit = OperationalEncodingLimits::default().max_canonical_bytes;
            let make = |n| OperationalSummary {
                failure: crate::compiler::effect_audit::FailureAndTotalitySummary {
                    totality: crate::compiler::effect_audit::Totality::StatusPartial,
                    ordered_failures: OrderedFailureExpr::PrioritizedCases(
                        vec![F::IntegerOverflow; n].into_boxed_slice(),
                    ),
                },
                ..OperationalSummary::total_and_observation_free()
            };
            let exact = Value::local(&s, &make(limit - 14)).unwrap();
            assert_eq!(exact.encode(&s).unwrap().len(), limit);
            let before = s.snapshot();
            assert!(matches!(
                Value::local(&s, &make(limit - 13)),
                Err(Error::Malformed("EA-3 canonical byte limit"))
            ));
            assert_eq!(s.snapshot().live, before.live);
            // Only the bounded borrowed census stack was allocated, not a
            // copied megabyte of cases or an output encoding buffer.
            assert!(s.snapshot().work[0][WRITE] - before.work[0][WRITE] < 1024);
            let mut shape = Shape {
                nodes: [1; 3],
                depth: [1; 3],
                cases: 0,
                bytes: [usize::MAX, 1, 1],
            };
            assert_eq!(shape.encoded(), Err(Error::Overflow));
            shape.bytes = [1; 3];
            shape.cases = usize::MAX;
            assert_eq!(shape.payload(), Err(Error::Overflow));
        });
    }
}
