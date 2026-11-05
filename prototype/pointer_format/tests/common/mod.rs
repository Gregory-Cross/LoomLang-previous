//! Shared test helpers: synthetic source-graph builders and an independent,
//! deliberately naive v1 encoder (recursive, fully materializing) written
//! directly from `src/compiler/effect_resolution/completed_behavior.rs`.
#![allow(dead_code)]

use loom_pointer_format_prototype::model::*;

pub fn v4_profile() -> Profile {
    Profile {
        version: 1,
        schema_parts: [
            b"ea4b.completed-component.v1".to_vec(),
            b"ea4b.behavior-only-coordinate.v1".to_vec(),
            b"ea4b.completed-member.v1".to_vec(),
            b"ea4b.completed-reference.v1".to_vec(),
            b"loom.operational-summary.v1".to_vec(),
            b"ea4b.endpoint-outcome-view.v1".to_vec(),
            b"ea4b.may-failure.v1".to_vec(),
            b"ea4b.direct-manifest.v1".to_vec(),
            b"ea4b.edge-kind.v1".to_vec(),
        ],
    }
}

pub struct G(pub SourceGraph);

impl G {
    pub fn new() -> Self {
        Self(SourceGraph {
            profile: v4_profile(),
            vertices: Vec::new(),
            edges: Vec::new(),
        })
    }
    fn vertex(&mut self, kind: VertexKind, name: &str) -> u32 {
        let none = MayFailure {
            known_cases: Vec::new(),
            contains_unknown: false,
        };
        self.0.vertices.push(SourceVertex {
            kind,
            coordinate: format!("coordinate/{name}").into_bytes(),
            definition: (kind == VertexKind::Callable)
                .then(|| format!("definition/{name}").into_bytes()),
            refined_summary: format!("summary/{name}").into_bytes(),
            endpoint_outcome: format!("outcome/{name}").into_bytes(),
            completeness: Completeness::ExactAcyclic,
            may_failure: none.clone(),
            fresh_may_failure: none,
        });
        (self.0.vertices.len() - 1) as u32
    }
    pub fn callable(&mut self, name: &str) -> u32 {
        self.vertex(VertexKind::Callable, name)
    }
    pub fn control(&mut self, name: &str) -> u32 {
        self.vertex(VertexKind::Control, name)
    }
    pub fn edge(&mut self, from: u32, to: u32, kind: u8, occurrence: &str) -> &mut SourceEdge {
        self.0.edges.push(SourceEdge {
            source: from,
            target: SourceTarget::Vertex(to),
            kind,
            occurrence: occurrence.as_bytes().to_vec(),
            candidate_arm: None,
            callback_path: Vec::new(),
        });
        self.0.edges.last_mut().unwrap()
    }
    pub fn call(&mut self, from: u32, to: u32, occurrence: &str) -> &mut SourceEdge {
        self.edge(from, to, 1, occurrence)
    }
    pub fn open(&mut self, from: u32, disposition: u8, protocol: &str, occurrence: &str) {
        self.0.edges.push(SourceEdge {
            source: from,
            target: SourceTarget::Open {
                disposition,
                protocol: protocol.as_bytes().to_vec(),
            },
            kind: if disposition == 1 { 12 } else { 13 },
            occurrence: occurrence.as_bytes().to_vec(),
            candidate_arm: None,
            callback_path: Vec::new(),
        });
    }
    pub fn failure(&mut self, v: u32, cases: &[u8], unknown: bool) {
        let f = MayFailure {
            known_cases: cases.to_vec(),
            contains_unknown: unknown,
        };
        self.0.vertices[v as usize].may_failure = f.clone();
        self.0.vertices[v as usize].fresh_may_failure = f;
    }
}

/// A shared leaf reached through two paths.
pub fn diamond() -> SourceGraph {
    let mut g = G::new();
    let main = g.callable("main");
    let a = g.callable("a");
    let b = g.callable("b");
    let leaf = g.callable("leaf");
    g.call(main, a, "main->a");
    g.call(main, b, "main->b");
    g.call(a, leaf, "a->leaf");
    g.call(b, leaf, "b->leaf");
    g.failure(leaf, &[1, 3], false);
    g.0.vertices[a as usize].completeness = Completeness::ComponentBacked { unknown: true };
    g.0.vertices[b as usize].completeness = Completeness::ConservativeUnknown;
    g.0
}

/// Mutual recursion: one component with two members and internal references.
pub fn scc() -> SourceGraph {
    let mut g = G::new();
    let main = g.callable("main");
    let f = g.callable("f");
    let h = g.callable("h");
    let leaf = g.callable("leaf");
    g.call(main, f, "main->f");
    g.edge(f, h, 2, "f->h");
    g.edge(h, f, 2, "h->f");
    g.call(f, leaf, "f->leaf");
    g.call(h, leaf, "h->leaf");
    g.0
}

/// A control vertex with candidate arms, callback paths and both open
/// protocol dispositions; unknown failure membership.
pub fn open_control() -> SourceGraph {
    let mut g = G::new();
    let main = g.callable("main");
    let ctl = g.control("main/option-map");
    let leaf = g.callable("leaf");
    let e = g.edge(main, ctl, 4, "main->ctl");
    e.candidate_arm = Some(3);
    e.callback_path = vec![1, 2];
    let e = g.edge(ctl, leaf, 5, "ctl->leaf");
    e.candidate_arm = Some(0);
    e.callback_path = vec![7];
    g.open(ctl, 1, "protocol/explicit", "ctl->open");
    g.open(ctl, 2, "protocol/unknown", "ctl->unknown");
    g.failure(ctl, &[], true);
    g.failure(main, &[2, 4], true);
    g.0
}

/// The same target reached by two occurrences from one member.
pub fn multiplicity() -> SourceGraph {
    let mut g = G::new();
    let main = g.callable("main");
    let leaf = g.callable("leaf");
    g.call(main, leaf, "first");
    g.call(main, leaf, "second");
    g.0
}

/// SYNTHETIC: level k calls level k-1 twice. v1 grows about 5x per level
/// (two references, their two manifest copies, one dependency identity).
pub fn chain(levels: usize) -> SourceGraph {
    let mut g = G::new();
    let mut previous = g.callable("level00");
    for k in 1..=levels {
        let v = g.callable(&format!("level{k:02}"));
        g.call(v, previous, "left");
        g.call(v, previous, "right");
        previous = v;
    }
    g.0
}

pub fn all_fixtures() -> Vec<(&'static str, SourceGraph)> {
    vec![
        ("diamond", diamond()),
        ("scc", scc()),
        ("open_control", open_control()),
        ("multiplicity", multiplicity()),
        ("chain6", chain(6)),
    ]
}

/// Independent naive v1 encoder: every record fully materialized, by direct
/// transcription of the kernel's writers.
pub mod naive {
    use loom_pointer_format_prototype::model::*;

    pub struct All {
        /// component -> member -> reference bytes, in stored order.
        pub references: Vec<Vec<Vec<Vec<u8>>>>,
        pub canonical: Vec<Vec<u8>>,
        pub identity: Vec<Vec<u8>>,
        pub behavior: Vec<Vec<u8>>,
        pub summary: Vec<Vec<u8>>,
    }

    fn len(o: &mut Vec<u8>, n: usize) {
        o.extend_from_slice(&(n as u64).to_le_bytes());
    }
    fn framed(o: &mut Vec<u8>, b: &[u8]) {
        len(o, b.len());
        o.extend_from_slice(b);
    }
    fn failures(o: &mut Vec<u8>, f: &MayFailure) {
        framed(o, b"ea4b.may-failure.v1");
        len(o, f.known_cases.len());
        o.extend_from_slice(&f.known_cases);
        o.push(u8::from(f.contains_unknown));
    }
    fn completeness(o: &mut Vec<u8>, c: Completeness) {
        match c {
            Completeness::ExactAcyclic => o.push(1),
            Completeness::ComponentBacked { unknown } => {
                o.extend_from_slice(&[2, u8::from(unknown)])
            }
            Completeness::ConservativeUnknown => o.push(3),
        }
    }

    pub fn all(c: &Completion) -> All {
        let ver = c.profile.version.to_le_bytes();
        let mut schema = Vec::new();
        framed(&mut schema, b"loom.effect-audit.ea4-b.behavior-schema");
        schema.extend_from_slice(&ver);
        for part in &c.profile.schema_parts {
            framed(&mut schema, part);
        }
        let mut canonical: Vec<Vec<u8>> = Vec::new();
        let mut identity: Vec<Vec<u8>> = Vec::new();
        let mut manifests: Vec<Vec<Vec<u8>>> = Vec::new();
        let mut references: Vec<Vec<Vec<Vec<u8>>>> = Vec::new();
        for comp in &c.components {
            let mut comp_refs = Vec::new();
            let mut members = Vec::new();
            let mut comp_manifests = Vec::new();
            for (ordinal, m) in comp.members.iter().enumerate() {
                let refs: Vec<Vec<u8>> = m
                    .references
                    .iter()
                    .map(|r| {
                        let mut o = Vec::new();
                        framed(&mut o, b"loom.effect-audit.ea4-b.completed-reference");
                        o.extend_from_slice(&ver);
                        o.push(match r.target {
                            Target::Internal { .. } => 1,
                            Target::External { .. } => 2,
                            Target::Open { .. } => 3,
                        });
                        o.push(r.kind);
                        framed(&mut o, &r.occurrence);
                        match r.candidate_arm {
                            Some(a) => {
                                o.push(1);
                                o.extend_from_slice(&a.to_le_bytes());
                            }
                            None => o.push(0),
                        }
                        len(&mut o, r.callback_path.len());
                        for s in &r.callback_path {
                            o.extend_from_slice(&s.to_le_bytes());
                        }
                        match &r.target {
                            Target::Internal { ordinal } => {
                                o.extend_from_slice(&ordinal.to_le_bytes())
                            }
                            Target::External { component, entry } => {
                                framed(&mut o, &identity[*component as usize]);
                                o.extend_from_slice(&entry.to_le_bytes());
                            }
                            Target::Open {
                                disposition,
                                protocol,
                            } => {
                                o.push(*disposition);
                                framed(&mut o, protocol);
                            }
                        }
                        o
                    })
                    .collect();
                let mut manifest = Vec::new();
                framed(&mut manifest, b"ea4b.direct-manifest.v1");
                manifest.extend_from_slice(&ver);
                len(&mut manifest, refs.len());
                for r in &refs {
                    framed(&mut manifest, r);
                }
                let mut mb = Vec::new();
                framed(&mut mb, b"ea4b.completed-member.v1");
                mb.extend_from_slice(&ver);
                mb.extend_from_slice(&(ordinal as u32).to_le_bytes());
                mb.push(match m.kind {
                    VertexKind::Callable => 1,
                    VertexKind::Control => 2,
                });
                framed(&mut mb, &m.coordinate);
                framed(&mut mb, &m.refined_summary);
                framed(&mut mb, &m.endpoint_outcome);
                completeness(&mut mb, m.completeness);
                failures(&mut mb, &m.may_failure);
                len(&mut mb, refs.len());
                for r in &refs {
                    framed(&mut mb, r);
                }
                framed(&mut mb, &manifest);
                members.push(mb);
                comp_manifests.push(manifest);
                comp_refs.push(refs);
            }
            references.push(comp_refs);
            let mut cb = Vec::new();
            framed(&mut cb, b"loom.effect-audit.ea4-b.completed-component");
            cb.extend_from_slice(&ver);
            framed(&mut cb, &schema);
            len(&mut cb, members.len());
            for m in &members {
                framed(&mut cb, m);
            }
            len(&mut cb, comp.dependencies.len());
            for &d in &comp.dependencies {
                framed(&mut cb, &identity[d as usize]);
            }
            let mut id = Vec::new();
            framed(&mut id, b"loom.effect-audit.ea4-b.component-identity");
            id.extend_from_slice(&ver);
            framed(&mut id, &schema);
            framed(&mut id, &cb);
            canonical.push(cb);
            identity.push(id);
            manifests.push(comp_manifests);
        }
        let mut behavior = Vec::new();
        let mut summary = Vec::new();
        for d in &c.definitions {
            let m = &c.components[d.component as usize].members[d.entry as usize];
            let manifest = &manifests[d.component as usize][d.entry as usize];
            let comp_id = &identity[d.component as usize];
            let mut bh = Vec::new();
            framed(&mut bh, b"loom.effect-audit.ea4-b.behavior-identity");
            bh.extend_from_slice(&ver);
            framed(&mut bh, &schema);
            framed(&mut bh, comp_id);
            bh.extend_from_slice(&d.entry.to_le_bytes());
            framed(&mut bh, &d.definition);
            framed(&mut bh, &m.refined_summary);
            framed(&mut bh, &m.endpoint_outcome);
            failures(&mut bh, &m.may_failure);
            framed(&mut bh, manifest);
            let mut sm = Vec::new();
            framed(&mut sm, b"loom.effect-audit.ea4-b.definition-summary");
            sm.extend_from_slice(&ver);
            framed(&mut sm, &d.definition);
            framed(&mut sm, &m.refined_summary);
            framed(&mut sm, &m.endpoint_outcome);
            completeness(&mut sm, m.completeness);
            framed(&mut sm, comp_id);
            sm.extend_from_slice(&d.entry.to_le_bytes());
            framed(&mut sm, manifest);
            failures(&mut sm, &m.may_failure);
            framed(&mut sm, &bh);
            behavior.push(bh);
            summary.push(sm);
        }
        All {
            references,
            canonical,
            identity,
            behavior,
            summary,
        }
    }
}
