//! Private P1/P2 provider-object prototype. No production funding permit exists.
//! Diagnostic logical debits do not establish physical capacities/backend rates.
//! C12/history and every final receiver remain outside this module.
use super::{acquire_metadata, requery, AssociatedMetaV1, CheckedMetaProfileAnchorV1};
use super::super::super::super::{source_authorities_observed, PrivateI2paSourceModeV1};
use crate::compiler::callable_materialization::{self as cm, CandidateFlowTree, CallableMaterializationError};
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::{
    derive_shadow_with_order_selected_observed, EntryDerivationModeV1, I1Error, I1Limits,
    ShadowCallableUsageAuthorityV1, TraversalOrder, MAX_CANONICAL_BYTES,
};
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{AuthorityObservationV1, AuthorityWorkV1};
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::c4_source_scan::named_charge;
use crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram;
use crate::pcg::callable_signature::{EffectSignature, SemanticObject};
use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId, SemanticObjectId};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
enum Error {
    FundingHeld,
    Arithmetic(&'static str),
    Allocation,
    Role,
    Projection,
    Association,
    Shape,
    Native(I1Error),
    Provider(CallableMaterializationError),
    Meta(super::super::super::Error),
}

// Move-only, private, and impossible to issue in ordinary/default/P0 code.
// This is deliberately not a certificate for actual rates, layouts or Scope.
struct FundingPermit {
    #[cfg(all(test, loom_c4_m2_link))]
    diagnostic_only: bool,
}
impl FundingPermit {
    fn require(&self) -> Result<(), Error> {
        #[cfg(all(test, loom_c4_m2_link))]
        if self.diagnostic_only {
            return Ok(());
        }
        Err(Error::FundingHeld)
    }
    #[cfg(all(test, loom_c4_m2_link))]
    fn diagnostic() -> Self {
        Self {
            diagnostic_only: true,
        }
    }
}
struct Meter<'a> {
    permit: &'a FundingPermit,
    observer: &'a AuthorityObservationV1,
}
impl Meter<'_> {
    fn charge(&self, name: &'static str, work: AuthorityWorkV1, count: usize) -> Result<(), Error> {
        self.permit.require()?;
        named_charge(self.observer, name, work, count).map_err(Error::Native)
    }
    fn logical(&self, name: &'static str, count: usize) -> Result<(), Error> {
        self.charge(name, AuthorityWorkV1::Operation, count)
    }
}
fn add(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_add(b).ok_or(Error::Arithmetic("add"))
}
fn mul(a: usize, b: usize) -> Result<usize, Error> {
    a.checked_mul(b).ok_or(Error::Arithmetic("mul"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    P1 { owner: DefId, root: MonoCatId },
    P2 { owner: DefId, node: MonoCatId },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Selected {
    Object(SemanticObjectId),
    NonCallable,
}

// Native producer and META are constructed here from the same sealed source.
// No constructor accepts an arbitrary (module, shadow) pair.
struct ProtectedSource<'a> {
    program: &'a SemanticallyTypedMonoCatProgram,
    source_mode: &'a PrivateI2paSourceModeV1,
    anchor: CheckedMetaProfileAnchorV1<'a>,
    associated: AssociatedMetaV1<'a>,
    shadow: Box<ShadowCallableUsageAuthorityV1>,
    meta_capacity: usize,
}
impl<'a> ProtectedSource<'a> {
    fn from_native(
        program: &'a SemanticallyTypedMonoCatProgram,
        source_mode: &'a PrivateI2paSourceModeV1,
        anchor: CheckedMetaProfileAnchorV1<'a>,
        capacity: usize,
        meter: &Meter<'_>,
    ) -> Result<Self, Error> {
        meter.permit.require()?;
        let module = program.module();
        meter.logical("p12 native feed setup and all-exit custody", 8)?;
        let authorities = source_authorities_observed(module, source_mode, meter.observer)
            .map_err(|e| Error::Meta(super::super::super::Error::Observed(e)))?;
        let shadow = derive_shadow_with_order_selected_observed(
            module,
            &authorities,
            I1Limits::default(),
            TraversalOrder::Forward,
            anchor.profile().mode(),
            meter.observer,
        )
        .map_err(Error::Native)?;
        // I1/source authority precedes the provider substage. No unused-root
        // validation is introduced by the selected object walker below.
        let associated = acquire_metadata(
            &anchor,
            &module.callable_signatures.objects,
            capacity,
            meter.observer,
        )
        .map_err(Error::Meta)?;
        meter.logical("p12 native feed ownership transfer", 8)?;
        Ok(Self {
            program,
            source_mode,
            anchor,
            associated,
            shadow: Box::new(shadow),
            meta_capacity: capacity,
        })
    }
    fn module(&self) -> &MonoCatModule {
        self.program.module()
    }
}

// Child-slot count includes repetitions, independent of unique graph size.
fn role_child_count(node: &MonoCatNode) -> Result<usize, Error> {
    Ok(match node {
        MonoCatNode::CatCompose { .. }
        | MonoCatNode::CatFanout { .. }
        | MonoCatNode::CatCase { .. } => 2,
        MonoCatNode::CatSelect { .. } | MonoCatNode::CatIf { .. } => 3,
        MonoCatNode::CatEval { arguments, .. } => add(1, arguments.len())?,
        MonoCatNode::CatApplyStatic { .. }
        | MonoCatNode::CatIterate { .. }
        | MonoCatNode::CatCaptureAccess { .. }
        | MonoCatNode::Metadata { .. } => 1,
        MonoCatNode::Drop { cascade, .. } | MonoCatNode::RcInc { cascade, .. } => {
            add(1, usize::from(cascade.is_some()))?
        }
        MonoCatNode::CatIdentity
        | MonoCatNode::CatFst
        | MonoCatNode::CatSnd
        | MonoCatNode::CatUnit
        | MonoCatNode::CatInl
        | MonoCatNode::CatInr
        | MonoCatNode::CatPrimitive { .. }
        | MonoCatNode::CatEvidenceOperation { .. }
        | MonoCatNode::CatConstant(_)
        | MonoCatNode::CatCurry { .. }
        | MonoCatNode::CatUncurry { .. }
        | MonoCatNode::CatFix { .. }
        | MonoCatNode::CatCurrentClosure
        | MonoCatNode::CatTailRec { .. } => 0,
    })
}

// Closed role validation is source-derived; no arbitrary object handle enters.
fn validate_role(
    source: &ProtectedSource<'_>,
    request: Request,
    meter: &Meter<'_>,
) -> Result<(), Error> {
    meter.logical("p12 role and owner", 6)?;
    let module = source.module();
    let (owner, node) = match request {
        Request::P1 { owner, root } => (owner, root),
        Request::P2 { owner, node } => (owner, node),
    };
    let definition = module.definitions.get(owner).ok_or(Error::Role)?;
    if let Request::P1 { root, .. } = request {
        if root != definition.root {
            return Err(Error::Role);
        }
    }
    // Finite graph membership, retaining distinct roots/owners even if bytes equal.
    let mut seen = BTreeSet::new();
    let mut stack = vec![definition.root];
    while let Some(current) = stack.pop() {
        meter.logical("p12 role traversal and disposal", 6)?;
        if !seen.insert(current) {
            continue;
        }
        let data = module.graph.nodes.get(current).ok_or(Error::Role)?;
        if current == node {
            return Ok(());
        }
        meter.logical("p12 role sibling schedule", role_child_count(data)?)?;
        data.visit_children(|child| stack.push(child));
    }
    Err(Error::Role)
}

fn producer_select(
    source: &ProtectedSource<'_>,
    request: Request,
    meter: &Meter<'_>,
) -> Result<Selected, Error> {
    validate_role(source, request, meter)?;
    let m = source.module();
    let (owner, node, input) = match request {
        Request::P1 { owner, root } => (owner, root, true),
        Request::P2 { owner, node } => (owner, node, false),
    };
    meter.logical("p12 producer projection decision", 8)?;
    let d = m.definitions.get(owner).ok_or(Error::Role)?;
    let projected = source.anchor.profile().mode() == EntryDerivationModeV1::EntryV1
        && d.kind == DefinitionKind::Closure
        && m.node_semantic_signatures
            .get(d.root)
            .and_then(Option::as_ref)
            .is_none();
    if projected {
        meter.logical(
            "p12 producer projection lookup",
            m.projection_bodies.lookup_work(),
        )?;
        let body = m
            .projection_bodies
            .body(m, owner)
            .map_err(|_| Error::Projection)?
            .ok_or(Error::Projection)?;
        if input {
            if body.root() != node {
                return Err(Error::Projection);
            }
            return Ok(Selected::Object(body.input()));
        }
        meter.logical("p12 producer projection result", body.result_lookup_work())?;
        return body
            .result(node)
            .map(Selected::Object)
            .ok_or(Error::Projection);
    }
    meter.logical("p12 producer node signature", 4)?;
    if let Some(sig) = m
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
    {
        return Ok(Selected::Object(if input {
            sig.source
        } else {
            sig.target
        }));
    }
    if !input {
        return Ok(Selected::NonCallable);
    }
    meter.logical("p12 producer declaration domain", 6)?;
    let p = cm::definition_protocol(m, owner).map_err(Error::Provider)?;
    let s = m
        .callable_signatures
        .semantic(p)
        .map_err(|_| Error::Provider(CallableMaterializationError::MissingProtocol(p)))?;
    Ok(Selected::Object(s.domain))
}

// Independent reselection: never calls producer_select or validate_role.
fn expected_select(
    source: &ProtectedSource<'_>,
    request: Request,
    meter: &Meter<'_>,
) -> Result<Selected, Error> {
    let m = source.program.module();
    meter.logical("p12 expected owner and role", 6)?;
    let (owner, target, is_source) = match request {
        Request::P1 { owner, root } => (owner, root, true),
        Request::P2 { owner, node } => (owner, node, false),
    };
    let def = m.definitions.get(owner).ok_or(Error::Role)?;
    if is_source && def.root != target {
        return Err(Error::Role);
    }
    let mut frontier = vec![def.root];
    let mut visited = BTreeSet::new();
    let mut belongs = false;
    while let Some(n) = frontier.pop() {
        meter.logical("p12 expected owner walk", 6)?;
        if !visited.insert(n) {
            continue;
        }
        let node = m.graph.nodes.get(n).ok_or(Error::Role)?;
        if n == target {
            belongs = true;
            break;
        }
        meter.logical("p12 expected owner schedule", role_child_count(node)?)?;
        node.visit_children(|child| frontier.push(child));
    }
    if !belongs {
        return Err(Error::Role);
    }
    meter.logical("p12 expected selection", 8)?;
    if source.anchor.profile().mode() == EntryDerivationModeV1::EntryV1
        && def.kind == DefinitionKind::Closure
        && m.node_semantic_signatures
            .get(def.root)
            .and_then(|s| s.as_ref())
            .is_none()
    {
        meter.logical(
            "p12 expected body lookup",
            m.projection_bodies.lookup_work(),
        )?;
        match m
            .projection_bodies
            .body(m, owner)
            .map_err(|_| Error::Projection)?
        {
            None => return Err(Error::Projection),
            Some(body) => {
                if is_source {
                    if target != body.root() {
                        return Err(Error::Projection);
                    }
                    return Ok(Selected::Object(body.input()));
                }
                meter.logical("p12 expected result lookup", body.result_lookup_work())?;
                return match body.result(target) {
                    Some(o) => Ok(Selected::Object(o)),
                    None => Err(Error::Projection),
                };
            }
        }
    }
    if let Some(s) = m
        .node_semantic_signatures
        .get(target)
        .and_then(|s| s.as_ref())
    {
        return Ok(Selected::Object(if is_source {
            s.source
        } else {
            s.target
        }));
    }
    if !is_source {
        return Ok(Selected::NonCallable);
    }
    meter.logical("p12 expected declaration lookup", 6)?;
    // Separate owner mapping and state lookup; no shared CM selection helper.
    let protocol = m
        .callable_signatures
        .by_definition
        .get(owner)
        .and_then(|p| *p)
        .ok_or(Error::Provider(
            CallableMaterializationError::MissingDefinitionProtocol(owner),
        ))?;
    let signature = m
        .callable_signatures
        .semantic(protocol)
        .map_err(|_| Error::Provider(CallableMaterializationError::MissingProtocol(protocol)))?;
    Ok(Selected::Object(signature.domain))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Branch {
    Finite,
    Saturated,
    NoInvocation,
}
#[derive(Clone, Copy, Debug)]
struct HelperEnvelope {
    branch: Branch,
    dispatch: usize,
    visits: usize,
    finishes: usize,
    scheduled: usize,
    pending: usize,
    active: usize,
    nodes: usize,
    edges: usize,
}
impl HelperEnvelope {
    fn derive(source: &ProtectedSource<'_>, selected: Selected) -> Result<Self, Error> {
        const B: usize = 1_048_576;
        const D: usize = 256;
        if selected == Selected::NonCallable {
            return Ok(Self {
                branch: Branch::NoInvocation,
                dispatch: 0,
                visits: 0,
                finishes: 0,
                scheduled: 0,
                pending: 0,
                active: 0,
                nodes: 1,
                edges: 0,
            });
        }
        let cached = source.associated.metadata;
        let s = usize::try_from(cached.smax).map_err(|_| Error::Arithmetic("smax"))?;
        let f = usize::try_from(cached.f).map_err(|_| Error::Arithmetic("f"))?;
        let root_exists = match selected {
            Selected::Object(o) => source.module().callable_signatures.objects.get(o).is_some(),
            _ => false,
        };
        if root_exists && s <= B {
            // META's finite recurrence counts all repeated positions. The
            // materializer adds at most one Finish per compound Visit.
            let nodes = s;
            let edges = s
                .checked_sub(1)
                .ok_or(Error::Arithmetic("finite nonempty"))?;
            Ok(Self {
                branch: Branch::Finite,
                dispatch: mul(s, 2)?.min(B + 1),
                visits: s,
                finishes: s,
                scheduled: edges,
                pending: add(mul(s, 2)?, 1)?,
                active: s.min(D + 1),
                nodes,
                edges,
            })
        } else {
            let scheduled = mul(B, f)?;
            // Includes all siblings pushed before a later B+1 guard attempt.
            Ok(Self {
                branch: Branch::Saturated,
                dispatch: B + 1,
                visits: B,
                finishes: B,
                scheduled,
                pending: add(1, mul(B, add(f, 1)?)?)?,
                active: D + 1,
                nodes: B,
                edges: scheduled,
            })
        }
    }
    fn logical_units(self) -> Result<usize, Error> {
        let mut total = 8;
        for n in [
            self.dispatch,
            self.visits,
            self.finishes,
            self.scheduled,
            self.pending,
            self.active,
            self.nodes,
            self.edges,
        ] {
            total = add(total, n)?;
        }
        // Conservative source-level set probes/removes; no concrete backend
        // coefficient or BTree allocation capacity is asserted by this sum.
        add(
            total,
            mul(add(self.visits, self.finishes)?, add(self.active, 1)?)?,
        )
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Tag {
    NonCallable,
    Callable,
    Product,
    Sum,
}
struct Node<'a> {
    tag: Tag,
    protocol: Option<CallableEntrySignatureId>,
    bytes: &'a [u8],
    path: Box<[usize]>,
    first_edge: usize,
    edge_count: usize,
}
#[derive(Clone, Copy, Debug)]
struct Initialized {
    nodes: usize,
    edges: usize,
    path_words: usize,
}
struct Arena<'a> {
    nodes: Vec<Node<'a>>,
    edges: Vec<usize>,
    initialized: Initialized,
}
struct ProviderObject<'a, 's> {
    source: &'a ProtectedSource<'s>,
    request: Request,
    selected: Selected,
    arena: Arena<'a>,
}

type ConverterFrame<'t> = (&'t CandidateFlowTree, Vec<usize>, Option<usize>);

fn convert<'a>(
    source: &'a ProtectedSource<'_>,
    tree: &CandidateFlowTree,
    meter: &Meter<'_>,
) -> Result<Arena<'a>, Error> {
    meter.logical("p12 converter root and all-exit entitlement", 8)?;
    let mut out = Arena {
        nodes: Vec::new(),
        edges: Vec::new(),
        initialized: Initialized {
            nodes: 0,
            edges: 0,
            path_words: 0,
        },
    };
    let mut stack: Vec<ConverterFrame<'_>> = vec![(tree, Vec::<usize>::new(), None::<usize>)];
    while let Some((node, path, parent_slot)) = stack.pop() {
        meter.logical(
            "p12 converter node and disposal",
            add(12, mul(path.len(), 2)?)?,
        )?;
        let index = out.nodes.len();
        if let Some(slot) = parent_slot {
            out.edges[slot] = index;
        }
        let (tag, protocol, bytes, children) = match node {
            CandidateFlowTree::NonCallable => (Tag::NonCallable, None, &[][..], &[][..]),
            CandidateFlowTree::Callable { protocol, .. } => {
                meter.logical(
                    "p12 producer native protocol lookup",
                    add(source.shadow.semantic.protocols.len(), 1)?,
                )?;
                let bytes = source
                    .shadow
                    .semantic
                    .protocols
                    .get(protocol)
                    .ok_or(Error::Native(I1Error::MissingSemanticProtocol(*protocol)))?
                    .canonical_bytes();
                (Tag::Callable, Some(*protocol), bytes, &[][..])
            }
            CandidateFlowTree::Product(fields) => (Tag::Product, None, &[][..], fields.as_ref()),
            CandidateFlowTree::Sum(fields) => (Tag::Sum, None, &[][..], fields.as_ref()),
        };
        let first = out.edges.len();
        let next_nodes = add(out.initialized.nodes, 1)?;
        let next_edges = add(out.initialized.edges, children.len())?;
        let next_paths = add(out.initialized.path_words, path.len())?;
        meter.logical(
            "p12 converter edges paths and finish",
            mul(children.len(), add(path.len(), 8)?)?,
        )?;
        out.nodes.try_reserve(1).map_err(|_| Error::Allocation)?;
        out.edges
            .try_reserve(children.len())
            .map_err(|_| Error::Allocation)?;
        out.edges.resize(add(first, children.len())?, usize::MAX);
        out.nodes.push(Node {
            tag,
            protocol,
            bytes,
            path: path.clone().into_boxed_slice(),
            first_edge: first,
            edge_count: children.len(),
        });
        out.initialized = Initialized {
            nodes: next_nodes,
            edges: next_edges,
            path_words: next_paths,
        };
        for (ordinal, child) in children.iter().enumerate().rev() {
            let mut next = path.clone();
            next.push(ordinal);
            stack.push((child, next, Some(first + ordinal)));
        }
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Object(SemanticObjectId),
    Protocol(CallableEntrySignatureId),
}
const OBJECT_DOMAIN: &[u8] = b"LOOM\0SEMANTIC_OBJECT\0V1";
const PROTOCOL_DOMAIN: &[u8] = b"LOOM\0CALLABLE_SEMANTIC_PROTOCOL\0V1";
fn source_children(m: &MonoCatModule, key: Key, meter: &Meter<'_>) -> Result<Vec<Key>, Error> {
    meter.logical("p12 expected source key lookup", 8)?;
    match key {
        Key::Object(o) => match m.callable_signatures.objects.get(o) {
            Some(SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool) => {
                Ok(Vec::new())
            }
            Some(SemanticObject::Callable(p)) => {
                meter.logical("p12 expected source child slots", 4)?;
                Ok(vec![Key::Protocol(*p)])
            }
            Some(SemanticObject::Product(f) | SemanticObject::Sum(f)) => {
                meter.logical("p12 expected source child slots", mul(f.len(), 4)?)?;
                Ok(f.iter().copied().map(Key::Object).collect())
            }
            None => Err(Error::Native(I1Error::MissingSemanticObject(o))),
        },
        Key::Protocol(p) => {
            let s = m
                .callable_signatures
                .semantic(p)
                .map_err(|_| Error::Native(I1Error::MissingSemanticProtocol(p)))?;
            if !matches!(
                m.callable_signatures.effects.get(s.effects),
                Some(EffectSignature::Pure)
            ) {
                return Err(Error::Native(I1Error::UnsupportedSemanticEffect));
            }
            meter.logical("p12 expected source child slots", 8)?;
            Ok(vec![Key::Object(s.domain), Key::Object(s.codomain)])
        }
    }
}
// Independent length query uses source only; it reads no native producer bytes,
// producer lengths, helper result, converter output, retained relation or A.
fn expected_lengths(
    m: &MonoCatModule,
    root: Key,
    meter: &Meter<'_>,
) -> Result<BTreeMap<Key, usize>, Error> {
    let mut lengths = BTreeMap::new();
    let mut active = BTreeSet::new();
    let mut pending = vec![(root, false)];
    while let Some((key, exiting)) = pending.pop() {
        meter.logical("p12 expected length step and disposal", 8)?;
        if lengths.contains_key(&key) {
            continue;
        }
        if exiting {
            let mut len = match key {
                Key::Object(_) => add(OBJECT_DOMAIN.len(), 1)?,
                Key::Protocol(_) => add(PROTOCOL_DOMAIN.len(), 1)?,
            };
            let children = source_children(m, key, meter)?;
            if let Key::Object(o) = key {
                if matches!(
                    m.callable_signatures.objects.get(o),
                    Some(SemanticObject::Product(_) | SemanticObject::Sum(_))
                ) {
                    len = add(len, 8)?;
                }
            }
            for child in children {
                len = add(len, add(8, *lengths.get(&child).ok_or(Error::Shape)?)?)?;
            }
            if len > MAX_CANONICAL_BYTES {
                return Err(Error::Native(I1Error::CanonicalLengthOverflow));
            }
            lengths.insert(key, len);
            active.remove(&key);
            continue;
        }
        if !active.insert(key) {
            return Err(Error::Native(I1Error::RecursiveSemanticObject));
        }
        meter.logical(
            "p12 expected length children",
            add(
                m.callable_signatures.objects.len(),
                m.callable_signatures.entries.len(),
            )?,
        )?;
        let children = source_children(m, key, meter)?;
        pending.push((key, true));
        for child in children.into_iter().rev() {
            if active.contains(&child) {
                return Err(Error::Native(I1Error::RecursiveSemanticObject));
            }
            if !lengths.contains_key(&child) {
                pending.push((child, false));
            }
        }
    }
    Ok(lengths)
}
fn append(out: &mut Vec<u8>, bytes: &[u8], meter: &Meter<'_>) -> Result<(), Error> {
    meter.charge(
        "p12 expected full byte write",
        AuthorityWorkV1::CanonicalByteWrite,
        bytes.len(),
    )?;
    out.extend_from_slice(bytes);
    Ok(())
}
fn write_len(out: &mut Vec<u8>, len: usize, meter: &Meter<'_>) -> Result<(), Error> {
    let n = u64::try_from(len).map_err(|_| Error::Arithmetic("u64 frame"))?;
    append(out, &n.to_le_bytes(), meter)
}
enum EncodingStep {
    Key(Key),
    Frame(usize),
}

// A second source traversal emits full native-format identities without minting.
fn expected_protocol(
    m: &MonoCatModule,
    p: CallableEntrySignatureId,
    meter: &Meter<'_>,
) -> Result<Vec<u8>, Error> {
    let root = Key::Protocol(p);
    let lengths = expected_lengths(m, root, meter)?;
    let total = *lengths.get(&root).ok_or(Error::Shape)?;
    meter.logical(
        "p12 expected byte capacity and all-exit entitlement",
        add(total, 4)?,
    )?;
    let mut out = Vec::new();
    out.try_reserve_exact(total)
        .map_err(|_| Error::Allocation)?;

    let mut pending = vec![EncodingStep::Key(root)];
    while let Some(next) = pending.pop() {
        meter.logical("p12 expected encoding step", 6)?;
        match next {
            EncodingStep::Frame(n) => write_len(&mut out, n, meter)?,
            EncodingStep::Key(key) => {
                let children = source_children(m, key, meter)?;
                match key {
                    Key::Protocol(_) => {
                        append(&mut out, PROTOCOL_DOMAIN, meter)?;
                        append(&mut out, &[1], meter)?;
                    }
                    Key::Object(o) => {
                        append(&mut out, OBJECT_DOMAIN, meter)?;
                        let tag = match m.callable_signatures.objects.get(o) {
                            Some(SemanticObject::Unit) => 1,
                            Some(SemanticObject::I64) => 2,
                            Some(SemanticObject::Bool) => 3,
                            Some(SemanticObject::Callable(_)) => 4,
                            Some(SemanticObject::Product(_)) => 5,
                            Some(SemanticObject::Sum(_)) => 6,
                            None => return Err(Error::Native(I1Error::MissingSemanticObject(o))),
                        };
                        append(&mut out, &[tag], meter)?;
                        if tag == 5 || tag == 6 {
                            write_len(&mut out, children.len(), meter)?;
                        }
                    }
                }
                for child in children.into_iter().rev() {
                    let len = *lengths.get(&child).ok_or(Error::Shape)?;
                    pending.push(EncodingStep::Key(child));
                    pending.push(EncodingStep::Frame(len));
                }
            }
        }
    }
    if out.len() != total {
        return Err(Error::Shape);
    }
    Ok(out)
}

type ExpectedShapeFrame = (Option<SemanticObjectId>, Vec<usize>, Option<(usize, usize)>);

struct ExpectedNode {
    tag: Tag,
    protocol: Option<CallableEntrySignatureId>,
    bytes: Vec<u8>,
    path: Vec<usize>,
    children: Vec<usize>,
}
// Fresh source shape walk is independent of materializer and converter. It
// preserves scalar siblings, duplicate positions and ordered Product/Sum nodes.
fn expected_shape(
    source: &ProtectedSource<'_>,
    selected: Selected,
    meter: &Meter<'_>,
) -> Result<Vec<ExpectedNode>, Error> {
    let m = source.program.module();
    let mut out = Vec::<ExpectedNode>::new();
    let mut todo: Vec<ExpectedShapeFrame> = vec![(
        match selected {
            Selected::Object(o) => Some(o),
            Selected::NonCallable => None,
        },
        Vec::new(),
        None::<(usize, usize)>,
    )];
    while let Some((object, path, parent)) = todo.pop() {
        // Independently bounded source traversal. Helper success has already
        // admitted the same fixed shape extent; no producer result is read.
        if out.len() >= 1_048_576 || path.len() > 256 {
            return Err(Error::Shape);
        }
        meter.logical(
            "p12 expected shape and disposal",
            add(12, mul(path.len(), 2)?)?,
        )?;
        let (tag, protocol, children) = match object {
            None => (Tag::NonCallable, None, Vec::new()),
            Some(o) => match m.callable_signatures.objects.get(o) {
                Some(SemanticObject::Callable(p)) => (Tag::Callable, Some(*p), Vec::new()),
                Some(SemanticObject::Product(fields)) => {
                    meter.logical("p12 expected shape source slots", mul(fields.len(), 4)?)?;
                    (Tag::Product, None, fields.to_vec())
                }
                Some(SemanticObject::Sum(fields)) => {
                    meter.logical("p12 expected shape source slots", mul(fields.len(), 4)?)?;
                    (Tag::Sum, None, fields.to_vec())
                }
                Some(SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool) => {
                    (Tag::NonCallable, None, Vec::new())
                }
                None => return Err(Error::Native(I1Error::MissingSemanticObject(o))),
            },
        };
        let bytes = match protocol {
            Some(p) => expected_protocol(m, p, meter)?,
            None => Vec::new(),
        };
        let index = out.len();
        if let Some((parent, ordinal)) = parent {
            out[parent].children[ordinal] = index;
        }
        meter.logical(
            "p12 expected child paths",
            mul(children.len(), add(path.len(), 8)?)?,
        )?;
        out.push(ExpectedNode {
            tag,
            protocol,
            bytes,
            path: path.clone(),
            children: vec![usize::MAX; children.len()],
        });
        for (ordinal, child) in children.into_iter().enumerate().rev() {
            let mut child_path = path.clone();
            child_path.push(ordinal);
            todo.push((Some(child), child_path, Some((index, ordinal))));
        }
    }
    Ok(out)
}

fn check_arena(
    source: &ProtectedSource<'_>,
    request: Request,
    selected: Selected,
    arena: &Arena<'_>,
    meter: &Meter<'_>,
) -> Result<(), Error> {
    meter.logical("p12 fresh request association", 8)?;
    if expected_select(source, request, meter)? != selected {
        return Err(Error::Association);
    }
    let expected = expected_shape(source, selected, meter)?;
    meter.logical("p12 whole initialized populations", 6)?;
    if expected.len() != arena.nodes.len()
        || arena.initialized.nodes != arena.nodes.len()
        || arena.initialized.edges != arena.edges.len()
    {
        return Err(Error::Shape);
    }
    let mut expected_paths = 0;
    for row in &expected {
        expected_paths = add(expected_paths, row.path.len())?;
    }
    if expected_paths != arena.initialized.path_words {
        return Err(Error::Shape);
    }
    let mut total_edges = 0;
    // Both directions are literal full population checks, not digest equality.
    for i in 0..expected.len() {
        let want = &expected[i];
        let got = &arena.nodes[i];
        meter.logical(
            "p12 node edge path association",
            add(12, mul(want.path.len(), 2)?)?,
        )?;
        if got.tag != want.tag
            || got.protocol != want.protocol
            || got.path.as_ref() != want.path.as_slice()
            || got.edge_count != want.children.len()
            || got.first_edge != total_edges
        {
            return Err(Error::Shape);
        }
        let end = add(got.first_edge, got.edge_count)?;
        if end > arena.edges.len() {
            return Err(Error::Shape);
        }
        if arena.edges[got.first_edge..end] != want.children {
            return Err(Error::Shape);
        }
        total_edges = end;
        meter.charge(
            "p12 full protocol comparison",
            AuthorityWorkV1::CanonicalByteRead,
            mul(want.bytes.len(), 2)?,
        )?;
        if got.bytes != want.bytes.as_slice() {
            return Err(Error::Shape);
        }
    }
    if total_edges != arena.edges.len() {
        return Err(Error::Shape);
    }
    for i in 0..arena.nodes.len() {
        meter.logical("p12 reverse initialized population", 2)?;
        if expected.get(i).is_none() {
            return Err(Error::Shape);
        }
    }
    Ok(())
}

fn produce<'a, 's>(
    source: &'a ProtectedSource<'s>,
    request: Request,
    meter: &Meter<'_>,
) -> Result<ProviderObject<'a, 's>, Error> {
    meter.permit.require()?;
    requery(
        &source.anchor,
        &source.associated,
        &source.module().callable_signatures.objects,
        source.meta_capacity,
        None,
        0,
        meter.observer,
    )
    .map_err(Error::Meta)?;
    let selected = producer_select(source, request, meter)?;
    let envelope = HelperEnvelope::derive(source, selected)?;
    meter.logical(
        "p12 helper complete logical bulk",
        envelope.logical_units()?,
    )?;
    // Bulk is spent even on helper refusal. Fixed shared helper semantics remain.
    let tree = match selected {
        Selected::Object(o) => {
            CandidateFlowTree::from_object_open(source.module(), o).map_err(Error::Provider)?
        }
        Selected::NonCallable => CandidateFlowTree::NonCallable,
    };
    let arena = convert(source, &tree, meter)?;
    drop(tree);
    check_arena(source, request, selected, &arena, meter)?;
    meter.logical("p12 private provider transfer and disposal", 8)?;
    Ok(ProviderObject {
        source,
        request,
        selected,
        arena,
    })
}

fn consume<'a, 's>(
    source: &'a ProtectedSource<'s>,
    expected_request: Request,
    value: ProviderObject<'a, 's>,
    meter: &Meter<'_>,
) -> Result<ProviderObject<'a, 's>, Error> {
    meter.logical("p12 receiving protected source", 8)?;
    if !std::ptr::eq(source, value.source) || value.request != expected_request {
        return Err(Error::Association);
    }
    requery(
        &source.anchor,
        &source.associated,
        &source.module().callable_signatures.objects,
        source.meta_capacity,
        None,
        0,
        meter.observer,
    )
    .map_err(Error::Meta)?;
    check_arena(source, value.request, value.selected, &value.arena, meter)?;
    meter.logical("p12 checked receiver transfer and disposal", 8)?;
    Ok(value)
}

#[cfg(test)]
#[path = "i2p_p12_object_tests.rs"]
mod tests;

#[used]
static P12_OBJECT_LAYOUTS: [[usize; 2]; 32] = {
    macro_rules! sa {
        ($t:ty) => {
            [std::mem::size_of::<$t>(), std::mem::align_of::<$t>()]
        };
    }
    [
        sa!(FundingPermit),
        sa!(Meter<'static>),
        sa!(ProtectedSource<'static>),
        sa!(Request),
        sa!(Selected),
        sa!(HelperEnvelope),
        sa!(Initialized),
        sa!(Node<'static>),
        sa!(Arena<'static>),
        sa!(ProviderObject<'static, 'static>),
        sa!(Error),
        sa!(Result<ProviderObject<'static, 'static>, Error>),
        sa!(Vec<Node<'static>>),
        sa!(Vec<usize>),
        sa!(Box<[usize]>),
        sa!(ConverterFrame<'static>),
        sa!(Vec<ConverterFrame<'static>>),
        sa!(ExpectedNode),
        sa!(Vec<ExpectedNode>),
        sa!(ExpectedShapeFrame),
        sa!(Vec<ExpectedShapeFrame>),
        sa!(Key),
        sa!((Key, bool)),
        sa!(Vec<(Key, bool)>),
        sa!(BTreeMap<Key,usize>),
        sa!(BTreeSet<Key>),
        sa!(EncodingStep),
        sa!(Vec<EncodingStep>),
        sa!(Vec<u8>),
        sa!(BTreeSet<MonoCatId>),
        sa!(Vec<MonoCatId>),
        sa!(Box<ShadowCallableUsageAuthorityV1>),
    ]
};
