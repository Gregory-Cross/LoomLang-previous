//! Private S1 source carriers. These types grant no production EA or UL authority.
//!
//! Actual private Cat/Mono producers and semantic materialization live in
//! compiler::private_p0_s1. The raw schema records below are not phase
//! capabilities. Whole-program ownership and LIR/backend adapters remain open.

use crate::pcg::arena::{BoundGraph, SourceAnchor};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::ids::{BoundId, EvidenceId};
use crate::pcg::primitive::PrimitiveId;
use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
use crate::pcg::types::Intrinsic;
use cranelift_entity::{PrimaryMap, SecondaryMap, entity_impl};
use smallvec::SmallVec;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const PRIVATE_SOURCE_DOMAIN: &str = "loom.p0-s1.private-source.v1";
pub(crate) const PRIVATE_SOURCE_VERSION: u16 = 1;

/// Source identity, deliberately distinct from a native opcode or PrimitiveId.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PrivateP0S1Operation {
    NewZero,
    Length,
    Drop,
    BorrowField0,
    BorrowField1,
    TakeField0,
    TakeField1,
    /// S2a A03 checked indexed READ through a temporary loan. Appended so the
    /// seven S1 serde positions and witness ordinals stay fixed.
    Read,
    /// S2a A04 exclusive in-place WRITE: consumes the owner and publishes one
    /// successor owner on the same backing.
    Write,
    /// S2a A07 typed immutable import of one host I64 input slot into a fresh
    /// host-owned read-only task loan. Backing is prepared by the entrance.
    Import,
    /// The task-loan form of A03, separated from the arena-owner signature.
    ReadTask,
}

impl PrivateP0S1Operation {
    /// The S1 membership. S2a variants are excluded, so the
    /// S1 census and its controls are unchanged.
    pub(crate) const ALL: [Self; 7] = [
        Self::NewZero,
        Self::Length,
        Self::Drop,
        Self::BorrowField0,
        Self::BorrowField1,
        Self::TakeField0,
        Self::TakeField1,
    ];

    pub(crate) fn from_resolved_intrinsic(intrinsic: &Intrinsic) -> Option<Self> {
        match intrinsic {
            Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(operation)) => Some(*operation),
            _ => None,
        }
    }

    pub(crate) const fn field(self) -> Option<u16> {
        match self {
            Self::BorrowField0 | Self::TakeField0 => Some(0),
            Self::BorrowField1 | Self::TakeField1 => Some(1),
            Self::NewZero
            | Self::Length
            | Self::Drop
            | Self::Read
            | Self::Write
            | Self::Import
            | Self::ReadTask => None,
        }
    }

    pub(crate) const fn takes_owner(self) -> bool {
        matches!(self, Self::TakeField0 | Self::TakeField1)
    }
}

/// A bare generic selector is a binding state, never an eighth/ninth operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PrivateP0BindingIdentity {
    Resolved(PrivateP0S1Operation),
    UnspecializedField,
    UnspecializedTake,
}

impl PrivateP0BindingIdentity {
    pub(crate) fn from_intrinsic(intrinsic: &Intrinsic) -> Option<Self> {
        match intrinsic {
            Intrinsic::PrivateP0(identity) => Some(*identity),
            _ => None,
        }
    }

    /// Diagnostic refusal for a legacy raw Cat primitive; never a declaration
    /// lookup or production/private program conversion.
    pub(crate) fn legacy_reserved_name(name: &str) -> Option<Self> {
        use PrivateP0S1Operation as P;
        Some(match name {
            "p0_zero" => Self::Resolved(P::NewZero),
            "p0_length" => Self::Resolved(P::Length),
            "p0_drop" => Self::Resolved(P::Drop),
            "p0_field" | "p0_unbound_field" => Self::UnspecializedField,
            "p0_take" | "p0_unbound_take" => Self::UnspecializedTake,
            "p0_field_literal0" => Self::Resolved(P::BorrowField0),
            "p0_field_literal1" => Self::Resolved(P::BorrowField1),
            "p0_take_literal0" => Self::Resolved(P::TakeField0),
            "p0_take_literal1" => Self::Resolved(P::TakeField1),
            "p0_read" => Self::Resolved(P::Read),
            "p0_write" => Self::Resolved(P::Write),
            "p0_import" => Self::Resolved(P::Import),
            "p0_task_read" => Self::Resolved(P::ReadTask),
            _ => return None,
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PrivateP0BoundUse {
    pub(crate) identity: PrivateP0BindingIdentity,
    pub(crate) bound_origin: BoundId,
    pub(crate) source_anchor: SourceAnchor,
    pub(crate) source_root: BoundId,
}

/// Every retained definition is a root of this walk, including unused imports.
/// Orphan generic selector nodes replaced by binding specialization are excluded.
pub(crate) fn retained_private_uses(
    graph: &BoundGraph,
) -> Result<Vec<PrivateP0BoundUse>, PrivateP0CarrierError> {
    let mut roots: Vec<_> = graph.roots.iter().copied().enumerate().collect();
    // An explicit I2A path orders declarations by retained canonical source
    // identity. The path-only API retains the merge's root order. Display names
    // and physical source paths do not rediscover declaration authority.
    roots.sort_by(|(left_ordinal, left), (right_ordinal, right)| {
        match (
            graph.source_root_authorities.get(left),
            graph.source_root_authorities.get(right),
        ) {
            (Some(left), Some(right)) => left
                .source()
                .declaration_identity()
                .canonical_bytes()
                .cmp(right.source().declaration_identity().canonical_bytes())
                .then(left_ordinal.cmp(right_ordinal)),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => left_ordinal.cmp(right_ordinal),
        }
    });
    let retained_roots: BTreeSet<_> = graph.roots.iter().copied().collect();
    let mut owners = BTreeMap::new();
    for (rank, (_, root)) in roots.into_iter().enumerate() {
        let mut seen = BTreeSet::new();
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            // A reference/capture is a dependency, not structural ownership of
            // the referenced declaration's source occurrences.
            if id != root && retained_roots.contains(&id) {
                continue;
            }
            if !seen.insert(id) {
                continue;
            }
            if let Some((_, prior_root)) = owners.insert(id, (rank, root)) {
                if prior_root != root {
                    return Err(PrivateP0CarrierError::AmbiguousSourceRoot(id));
                }
            }
            let node = graph
                .nodes
                .get(id)
                .ok_or(PrivateP0CarrierError::MissingBoundNode(id))?;
            match node {
                BoundNode::Variable(_) => {}
                BoundNode::Structure { head, body, .. } => {
                    pending.push(*head);
                    pending.extend(body.iter().copied());
                }
                BoundNode::Lambda { params, body, .. } => {
                    pending.extend(params.iter().copied());
                    pending.push(*body);
                }
                BoundNode::Let {
                    pattern,
                    value,
                    body,
                } => {
                    pending.extend([*pattern, *value, *body]);
                }
                BoundNode::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    pending.extend([*condition, *then_branch, *else_branch]);
                }
                BoundNode::Apply { func, args } => pending.extend([*func, *args]),
                BoundNode::Constructor { fields, .. } => pending.extend(fields.iter().copied()),
                BoundNode::Metadata { target, .. } => pending.push(*target),
                BoundNode::Drop { value, cascade } | BoundNode::RcInc { value, cascade } => {
                    pending.push(*value);
                    pending.extend(cascade.iter().copied());
                }
                BoundNode::Binder(_) | BoundNode::HIR(_) | BoundNode::Literal(_) => {}
            }
        }
    }
    let mut uses = Vec::new();
    for (&id, &(_, root)) in &owners {
        if let Some(BoundNode::HIR(intrinsic)) = graph.nodes.get(id) {
            if let Some(identity) = PrivateP0BindingIdentity::from_intrinsic(intrinsic) {
                uses.push(PrivateP0BoundUse {
                    identity,
                    bound_origin: id,
                    source_anchor: graph.provenance[id].clone(),
                    source_root: root,
                });
            }
        }
    }
    // One retained declaration cannot order private witnesses by two physical
    // source paths. Ordinary binding supplies one file; synthetic mixed-file
    // roots refuse before a path can affect occurrence identity.
    let mut files = BTreeMap::new();
    for use_ in &uses {
        if let SourceAnchor::Exact(span) = &use_.source_anchor {
            if let Some(previous) = files.insert(use_.source_root, span.file.clone()) {
                if previous != span.file {
                    return Err(PrivateP0CarrierError::MixedSourceFiles(use_.source_root));
                }
            }
        }
    }
    // Exact locations order occurrences within their retained declaration.
    // File is only an occurrence coordinate within the already bound root;
    // it never selects or reconstructs declaration authority.
    uses.sort_by_key(|use_| match &use_.source_anchor {
        SourceAnchor::Exact(span) => (
            owners[&use_.bound_origin].0,
            0,
            span.file.clone(),
            span.start.offset,
            span.end.offset,
            use_.bound_origin,
        ),
        _ => (
            owners[&use_.bound_origin].0,
            1,
            None,
            0,
            0,
            use_.bound_origin,
        ),
    });
    Ok(uses)
}

pub(crate) struct PrivateP0S1BoundProgram {
    graph: BoundGraph,
    uses: Vec<PrivateP0BoundUse>,
    source_domain: &'static str,
    source_version: u16,
}

impl PrivateP0S1BoundProgram {
    pub(crate) fn from_bound(graph: BoundGraph) -> Result<Self, PrivateP0CarrierError> {
        let uses = retained_private_uses(&graph)?;
        Ok(Self {
            graph,
            uses,
            source_domain: PRIVATE_SOURCE_DOMAIN,
            source_version: PRIVATE_SOURCE_VERSION,
        })
    }
    pub(crate) fn bound(&self) -> &BoundGraph {
        &self.graph
    }
    pub(crate) fn uses(&self) -> &[PrivateP0BoundUse] {
        &self.uses
    }
    pub(crate) fn source_domain(&self) -> &'static str {
        self.source_domain
    }
    pub(crate) fn source_version(&self) -> u16 {
        self.source_version
    }
}

macro_rules! private_id {
    ($name:ident, $prefix:literal) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub(crate) struct $name(u32);
        entity_impl!($name, $prefix);
    };
}
private_id!(PrivateP0CatId, "p0cat");
private_id!(PrivateP0CatDefId, "p0catdef");
private_id!(PrivateP0MonoId, "p0mono");
private_id!(PrivateP0MonoDefId, "p0monodef");
private_id!(PrivateP0ObjectId, "p0object");
private_id!(PrivateP0CallableId, "p0callable");

/// A closed core label wrapper over the genuine restored 27-member production
/// enum. It does not filter or expand the production census.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PrivateP0CorePrimitive(PrimitiveId);

impl PrivateP0CorePrimitive {
    pub(crate) fn from_production(primitive: PrimitiveId) -> Result<Self, PrivateP0CarrierError> {
        use PrimitiveId::*;
        match primitive {
            I64AddChecked | I64AddWrapping | I64AddSaturating | I64SubChecked | I64SubWrapping
            | I64SubSaturating | I64MulChecked | I64MulWrapping | I64MulSaturating
            | I64NegChecked | I64NegWrapping | I64NegSaturating | I64DivChecked | I64ModChecked
            | I64ShiftLeftChecked | I64ShiftRightChecked | I64Eq | I64Ne | I64Lt | I64Le
            | I64Gt | I64Ge | BoolAnd | BoolOr | BoolNot | OptionMap | VectorMap => {
                Ok(Self(primitive))
            }
        }
    }
    pub(crate) fn primitive(self) -> PrimitiveId {
        self.0
    }
}

/// Nineteen core poly kinds plus a distinct private operation kind.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PrivateP0CatNode {
    Identity,
    Compose {
        outer: PrivateP0CatId,
        inner: PrivateP0CatId,
    },
    Fanout {
        left: PrivateP0CatId,
        right: PrivateP0CatId,
    },
    Fst,
    Snd,
    Unit,
    Inl,
    Inr,
    Case {
        left: PrivateP0CatId,
        right: PrivateP0CatId,
    },
    Curry {
        func: PrivateP0CatId,
        captures: SmallVec<[BoundId; 4]>,
    },
    Uncurry {
        func: PrivateP0CatId,
    },
    Eval {
        closure: PrivateP0CatId,
        arguments: SmallVec<[PrivateP0CatId; 4]>,
    },
    Fix {
        func: PrivateP0CatId,
    },
    CurrentClosure,
    Iterate {
        step: PrivateP0CatId,
        capture_components: u16,
        state_components: u16,
    },
    ResolvedPrimitive {
        primitive: PrivateP0CorePrimitive,
        arity: usize,
    },
    Primitive {
        name: String,
        arity: usize,
    },
    Constant(String),
    If {
        cond: PrivateP0CatId,
        then_branch: PrivateP0CatId,
        else_branch: PrivateP0CatId,
    },
    P0 {
        operation: PrivateP0S1Operation,
        arity: usize,
    },
}

impl PrivateP0CatNode {
    pub(crate) fn visit_children(&self, mut visit: impl FnMut(PrivateP0CatId)) {
        match self {
            Self::Compose { outer, inner } => {
                visit(*outer);
                visit(*inner);
            }
            Self::Fanout { left, right } | Self::Case { left, right } => {
                visit(*left);
                visit(*right);
            }
            Self::Curry { func, .. } | Self::Uncurry { func } | Self::Fix { func } => visit(*func),
            Self::Eval { closure, arguments } => {
                visit(*closure);
                for &arg in arguments {
                    visit(arg);
                }
            }
            Self::Iterate { step, .. } => visit(*step),
            Self::If {
                cond,
                then_branch,
                else_branch,
            } => {
                visit(*cond);
                visit(*then_branch);
                visit(*else_branch);
            }
            Self::Identity
            | Self::Fst
            | Self::Snd
            | Self::Unit
            | Self::Inl
            | Self::Inr
            | Self::CurrentClosure
            | Self::ResolvedPrimitive { .. }
            | Self::Primitive { .. }
            | Self::Constant(_)
            | Self::P0 { .. } => {}
        }
    }
}

/// Twenty-six core mono kinds plus a distinct private operation kind.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PrivateP0MonoNode {
    Identity,
    Compose {
        outer: PrivateP0MonoId,
        inner: PrivateP0MonoId,
    },
    Fanout {
        left: PrivateP0MonoId,
        right: PrivateP0MonoId,
    },
    Fst,
    Snd,
    Unit,
    Inl,
    Inr,
    Case {
        left: PrivateP0MonoId,
        right: PrivateP0MonoId,
    },
    Select {
        cond: PrivateP0MonoId,
        then_branch: PrivateP0MonoId,
        else_branch: PrivateP0MonoId,
    },
    If {
        cond: PrivateP0MonoId,
        then_branch: PrivateP0MonoId,
        else_branch: PrivateP0MonoId,
    },
    Primitive {
        primitive: PrivateP0CorePrimitive,
        arity: usize,
    },
    EvidenceOperation {
        evidence: EvidenceId,
        operation: u16,
    },
    Constant(String),
    Curry {
        func: PrivateP0MonoDefId,
        captures: SmallVec<[BoundId; 4]>,
    },
    Uncurry {
        func: PrivateP0MonoDefId,
    },
    Eval {
        closure: PrivateP0MonoId,
        arguments: SmallVec<[PrivateP0MonoId; 4]>,
    },
    ApplyStatic {
        callee: PrivateP0MonoDefId,
        args: PrivateP0MonoId,
    },
    Fix {
        func: PrivateP0MonoDefId,
    },
    CurrentClosure,
    TailRec {
        func: PrivateP0MonoDefId,
    },
    Iterate {
        step: PrivateP0MonoId,
        capture_components: u16,
    },
    CaptureAccess {
        env: PrivateP0MonoId,
        capture_index: usize,
    },
    Drop {
        value: PrivateP0MonoId,
        cascade: Option<PrivateP0MonoId>,
    },
    RcInc {
        value: PrivateP0MonoId,
        cascade: Option<PrivateP0MonoId>,
    },
    Metadata {
        target: PrivateP0MonoId,
        key: String,
        value: String,
    },
    P0 {
        operation: PrivateP0S1Operation,
        arity: usize,
    },
}

impl PrivateP0MonoNode {
    pub(crate) fn visit_children(&self, mut visit: impl FnMut(PrivateP0MonoId)) {
        match self {
            Self::Compose { outer, inner } => {
                visit(*outer);
                visit(*inner);
            }
            Self::Fanout { left, right } | Self::Case { left, right } => {
                visit(*left);
                visit(*right);
            }
            Self::Select {
                cond,
                then_branch,
                else_branch,
            }
            | Self::If {
                cond,
                then_branch,
                else_branch,
            } => {
                visit(*cond);
                visit(*then_branch);
                visit(*else_branch);
            }
            Self::Eval { closure, arguments } => {
                visit(*closure);
                for &arg in arguments {
                    visit(arg);
                }
            }
            Self::ApplyStatic { args, .. } => visit(*args),
            Self::Iterate { step, .. } => visit(*step),
            Self::CaptureAccess { env, .. } => visit(*env),
            Self::Drop { value, cascade } | Self::RcInc { value, cascade } => {
                visit(*value);
                if let Some(id) = cascade {
                    visit(*id);
                }
            }
            Self::Metadata { target, .. } => visit(*target),
            Self::Identity
            | Self::Fst
            | Self::Snd
            | Self::Unit
            | Self::Inl
            | Self::Inr
            | Self::Primitive { .. }
            | Self::EvidenceOperation { .. }
            | Self::Constant(_)
            | Self::Curry { .. }
            | Self::Uncurry { .. }
            | Self::Fix { .. }
            | Self::CurrentClosure
            | Self::TailRec { .. }
            | Self::P0 { .. } => {}
        }
    }

    pub(crate) fn visit_definitions(&self, mut visit: impl FnMut(PrivateP0MonoDefId)) {
        match self {
            Self::Curry { func, .. }
            | Self::Uncurry { func }
            | Self::Fix { func }
            | Self::TailRec { func } => visit(*func),
            Self::ApplyStatic { callee, .. } => visit(*callee),
            _ => {}
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PrivateP0NodeOrigin {
    pub(crate) bound_origin: BoundId,
    pub(crate) source_anchor: SourceAnchor,
}

pub(crate) struct PrivateP0CatDefinition {
    pub(crate) body: PrivateP0CatId,
    pub(crate) source: PrivateP0NodeOrigin,
    pub(crate) parameters: SmallVec<[BoundId; 4]>,
}

pub(crate) struct PrivateP0MonoDefinition {
    pub(crate) body: PrivateP0MonoId,
    pub(crate) source: PrivateP0NodeOrigin,
    pub(crate) parameters: SmallVec<[BoundId; 4]>,
}

/// No conversions to production CatGraph, MonoCatModule or phase capabilities.
pub(crate) struct PrivateP0S1CatProgram {
    pub(crate) nodes: PrimaryMap<PrivateP0CatId, PrivateP0CatNode>,
    pub(crate) origins: SecondaryMap<PrivateP0CatId, Option<PrivateP0NodeOrigin>>,
    pub(crate) definitions: PrimaryMap<PrivateP0CatDefId, PrivateP0CatDefinition>,
    pub(crate) roots: Vec<PrivateP0CatDefId>,
    pub(crate) source_context: Option<SourceCompilationIdentityContextV1>,
}

pub(crate) struct PrivateP0S1MonoProgram {
    pub(crate) nodes: PrimaryMap<PrivateP0MonoId, PrivateP0MonoNode>,
    pub(crate) origins: SecondaryMap<PrivateP0MonoId, Option<PrivateP0NodeOrigin>>,
    pub(crate) definitions: PrimaryMap<PrivateP0MonoDefId, PrivateP0MonoDefinition>,
    pub(crate) roots: Vec<PrivateP0MonoDefId>,
    pub(crate) source_context: Option<SourceCompilationIdentityContextV1>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PrivateP0Object {
    Unit,
    I64,
    Bool,
    Callable(PrivateP0CallableId),
    Product(SmallVec<[PrivateP0ObjectId; 4]>),
    Sum(SmallVec<[PrivateP0ObjectId; 4]>),
    P0I64Sequence,
    P0I64TaskLoan,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateP0Access {
    Trivial,
    Borrow,
    Own,
}

pub(crate) struct PrivateP0CallableSignature {
    pub(crate) domain: PrivateP0ObjectId,
    pub(crate) codomain: PrivateP0ObjectId,
    pub(crate) parameter_access: PrivateP0Access,
    pub(crate) result_access: PrivateP0Access,
}

/// Private operations' facts do not extend EA failure/resource identities.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateP0StoreFact {
    BackingAllocationAttempt,
    ReadLoan,
    OwnerDischarge,
    OwnerTransfer,
    ProfileRefusal,
}

pub(crate) struct PrivateP0SignatureTable {
    pub(crate) objects: PrimaryMap<PrivateP0ObjectId, PrivateP0Object>,
    pub(crate) callables: PrimaryMap<PrivateP0CallableId, PrivateP0CallableSignature>,
    pub(crate) definitions: SecondaryMap<PrivateP0MonoDefId, Option<PrivateP0CallableId>>,
    pub(crate) nodes: SecondaryMap<PrivateP0MonoId, Option<(PrivateP0ObjectId, PrivateP0ObjectId)>>,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub(crate) enum PrivateP0CarrierError {
    #[error("private source node {0:?} has more than one structural declaring root")]
    AmbiguousSourceRoot(BoundId),
    #[error("private source root {0:?} spans more than one source file")]
    MixedSourceFiles(BoundId),
    #[error("private P0 source refers to missing bound node {0:?}")]
    MissingBoundNode(BoundId),
    #[error("a private P0 operation cannot enter the closed core primitive capability")]
    PrivateOperationInCorePrimitive,
    #[error("private P0 graph contains a missing child, definition, root or origin")]
    MissingGraphIdentity,
    #[error("private P0 node has an invalid semantic arity")]
    InvalidArity,
    #[error("private legacy primitive spelling is not an operation identity")]
    UnsupportedLegacyPrimitive,
    #[error(
        "private P0 signature table contains a missing object, callable or morphism association"
    )]
    MissingSignatureIdentity,
    #[error("private P0 operation disagrees with its complete logical signature")]
    OperationSignatureMismatch,
    #[error("private P0 TAKE requires a whole field containing a supported unique owner")]
    UnsupportedTakeField,
}

impl PrivateP0S1CatProgram {
    pub(crate) fn validate(&self) -> Result<(), PrivateP0CarrierError> {
        for (id, node) in self.nodes.iter() {
            let mut missing = self.origins[id].is_none();
            node.visit_children(|child| missing |= self.nodes.get(child).is_none());
            if missing {
                return Err(PrivateP0CarrierError::MissingGraphIdentity);
            }
            match node {
                PrivateP0CatNode::P0 { arity, .. } if *arity != 1 => {
                    return Err(PrivateP0CarrierError::InvalidArity);
                }
                PrivateP0CatNode::ResolvedPrimitive { primitive, arity }
                    if *arity != primitive.primitive().semantic_arity() =>
                {
                    return Err(PrivateP0CarrierError::InvalidArity);
                }
                PrivateP0CatNode::Primitive { .. } => {
                    return Err(PrivateP0CarrierError::UnsupportedLegacyPrimitive);
                }
                _ => {}
            }
        }
        if self
            .definitions
            .values()
            .any(|def| self.nodes.get(def.body).is_none())
            || self
                .roots
                .iter()
                .any(|&root| self.definitions.get(root).is_none())
        {
            return Err(PrivateP0CarrierError::MissingGraphIdentity);
        }
        Ok(())
    }
}

impl PrivateP0S1MonoProgram {
    pub(crate) fn validate(&self) -> Result<(), PrivateP0CarrierError> {
        for (id, node) in self.nodes.iter() {
            let mut missing = self.origins[id].is_none();
            node.visit_children(|child| missing |= self.nodes.get(child).is_none());
            node.visit_definitions(|def| missing |= self.definitions.get(def).is_none());
            if missing {
                return Err(PrivateP0CarrierError::MissingGraphIdentity);
            }
            match node {
                PrivateP0MonoNode::P0 { arity, .. } if *arity != 1 => {
                    return Err(PrivateP0CarrierError::InvalidArity);
                }
                PrivateP0MonoNode::Primitive { primitive, arity }
                    if *arity != primitive.primitive().semantic_arity() =>
                {
                    return Err(PrivateP0CarrierError::InvalidArity);
                }
                _ => {}
            }
        }
        if self
            .definitions
            .values()
            .any(|def| self.nodes.get(def.body).is_none())
            || self
                .roots
                .iter()
                .any(|&root| self.definitions.get(root).is_none())
        {
            return Err(PrivateP0CarrierError::MissingGraphIdentity);
        }
        Ok(())
    }
}

impl PrivateP0SignatureTable {
    pub(crate) fn validate(
        &self,
        program: &PrivateP0S1MonoProgram,
    ) -> Result<(), PrivateP0CarrierError> {
        program.validate()?;
        for object in self.objects.values() {
            let valid = match object {
                PrivateP0Object::Callable(id) => self.callables.get(*id).is_some(),
                PrivateP0Object::Product(fields) | PrivateP0Object::Sum(fields) => {
                    fields.iter().all(|&id| self.objects.get(id).is_some())
                }
                PrivateP0Object::Unit
                | PrivateP0Object::I64
                | PrivateP0Object::Bool
                | PrivateP0Object::P0I64Sequence
                | PrivateP0Object::P0I64TaskLoan => true,
            };
            if !valid {
                return Err(PrivateP0CarrierError::MissingSignatureIdentity);
            }
        }
        for entry in self.callables.values() {
            if self.objects.get(entry.domain).is_none()
                || self.objects.get(entry.codomain).is_none()
            {
                return Err(PrivateP0CarrierError::MissingSignatureIdentity);
            }
        }
        for (id, _) in program.definitions.iter() {
            if !self.definitions[id].is_some_and(|entry| self.callables.get(entry).is_some()) {
                return Err(PrivateP0CarrierError::MissingSignatureIdentity);
            }
        }
        for (id, _) in program.nodes.iter() {
            if !self.nodes[id].is_some_and(|(input, output)| {
                self.objects.get(input).is_some() && self.objects.get(output).is_some()
            }) {
                return Err(PrivateP0CarrierError::MissingSignatureIdentity);
            }
        }
        // Logical field identity is checked here. Physical component counts,
        // including a zero-width field, cannot substitute for this association.
        for (id, node) in program.nodes.iter() {
            let PrivateP0MonoNode::P0 { operation, .. } = node else {
                continue;
            };
            let (input, output) =
                self.nodes[id].ok_or(PrivateP0CarrierError::MissingSignatureIdentity)?;
            let input_object = &self.objects[input];
            let output_object = &self.objects[output];
            let matches = match operation {
                PrivateP0S1Operation::NewZero => matches!(
                    (input_object, output_object),
                    (PrivateP0Object::I64, PrivateP0Object::P0I64Sequence)
                ),
                PrivateP0S1Operation::Length => matches!(
                    (input_object, output_object),
                    (PrivateP0Object::P0I64Sequence, PrivateP0Object::I64)
                ),
                PrivateP0S1Operation::Drop => matches!(
                    (input_object, output_object),
                    (PrivateP0Object::P0I64Sequence, PrivateP0Object::Unit)
                ),
                // S2a: the exact retained binary argument products; no
                // physical lane count substitutes for these logical schemas.
                PrivateP0S1Operation::Read | PrivateP0S1Operation::ReadTask => match input_object {
                    PrivateP0Object::Product(fields) if fields.len() == 2 => {
                        (if *operation == PrivateP0S1Operation::ReadTask {
                            matches!(self.objects.get(fields[0]), Some(PrivateP0Object::P0I64TaskLoan))
                        } else {
                            matches!(self.objects.get(fields[0]), Some(PrivateP0Object::P0I64Sequence))
                        }) && matches!(self.objects.get(fields[1]), Some(PrivateP0Object::I64))
                            && matches!(output_object, PrivateP0Object::I64)
                    }
                    _ => false,
                },
                PrivateP0S1Operation::Write => match input_object {
                    PrivateP0Object::Product(fields) if fields.len() == 2 => {
                        matches!(
                            self.objects.get(fields[0]),
                            Some(PrivateP0Object::P0I64Sequence)
                        ) && matches!(
                            self.objects.get(fields[1]),
                            Some(PrivateP0Object::Product(pair))
                                if pair.len() == 2
                                    && pair.iter().all(|&id| matches!(
                                        self.objects.get(id),
                                        Some(PrivateP0Object::I64)
                                    ))
                        ) && matches!(output_object, PrivateP0Object::P0I64Sequence)
                    }
                    _ => false,
                },
                PrivateP0S1Operation::Import => matches!(
                    (input_object, output_object),
                    (PrivateP0Object::I64, PrivateP0Object::P0I64TaskLoan)
                ),
                PrivateP0S1Operation::BorrowField0
                | PrivateP0S1Operation::BorrowField1
                | PrivateP0S1Operation::TakeField0
                | PrivateP0S1Operation::TakeField1 => {
                    let PrivateP0Object::Product(fields) = input_object else {
                        return Err(PrivateP0CarrierError::OperationSignatureMismatch);
                    };
                    if fields.len() != 2 {
                        return Err(PrivateP0CarrierError::OperationSignatureMismatch);
                    }
                    let selected = fields[operation
                        .field()
                        .expect("selector has retained literal field")
                        as usize];
                    if operation.takes_owner() && !self.contains_possible_owner(selected)? {
                        return Err(PrivateP0CarrierError::UnsupportedTakeField);
                    }
                    selected == output
                }
            };
            if !matches {
                return Err(PrivateP0CarrierError::OperationSignatureMismatch);
            }
        }
        Ok(())
    }

    fn contains_possible_owner(
        &self,
        object: PrivateP0ObjectId,
    ) -> Result<bool, PrivateP0CarrierError> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![object];
        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            match self
                .objects
                .get(id)
                .ok_or(PrivateP0CarrierError::MissingSignatureIdentity)?
            {
                PrivateP0Object::P0I64Sequence | PrivateP0Object::Callable(_) => return Ok(true),
                PrivateP0Object::Product(fields) | PrivateP0Object::Sum(fields) => {
                    pending.extend(fields.iter().copied())
                }
                // This checks logical possibility only. Unique ownership, captures,
                // loans and the remainder require the pending private access solver.
                PrivateP0Object::Unit | PrivateP0Object::I64 | PrivateP0Object::Bool
                | PrivateP0Object::P0I64TaskLoan => {}
            }
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_membership_has_seven_operations_and_no_generic_selector_operation() {
        assert_eq!(PrivateP0S1Operation::ALL.len(), 7);
        assert_eq!(
            PrivateP0S1Operation::from_resolved_intrinsic(&Intrinsic::PrivateP0(
                PrivateP0BindingIdentity::UnspecializedField
            )),
            None
        );
        assert_eq!(
            PrivateP0S1Operation::from_resolved_intrinsic(&Intrinsic::PrivateP0(
                PrivateP0BindingIdentity::UnspecializedTake
            )),
            None
        );
        assert_eq!(PrivateP0S1Operation::TakeField1.field(), Some(1));
        assert!(PrivateP0S1Operation::TakeField1.takes_owner());
        assert!(!PrivateP0S1Operation::BorrowField1.takes_owner());
        assert_eq!(PrimitiveId::ALL.len(), 27);
        assert!(
            PrimitiveId::ALL
                .iter()
                .all(|&primitive| PrivateP0CorePrimitive::from_production(primitive).is_ok())
        );
        assert!(PrimitiveId::from_source_name("p0_length").is_none());
        assert!(PrivateP0CorePrimitive::from_production(PrimitiveId::I64AddChecked).is_ok());
    }

    #[test]
    fn retained_bound_walk_ignores_replaced_selector_orphans_but_keeps_unused_roots() {
        let mut graph = BoundGraph::new();
        let _orphan = graph.add_node(
            BoundNode::HIR(Intrinsic::PrivateP0(
                PrivateP0BindingIdentity::UnspecializedField,
            )),
            SourceAnchor::Synthetic,
        );
        let used = graph.add_node(
            BoundNode::HIR(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
                PrivateP0S1Operation::BorrowField1,
            ))),
            SourceAnchor::Synthetic,
        );
        let unused = graph.add_node(
            BoundNode::HIR(Intrinsic::PrivateP0(PrivateP0BindingIdentity::Resolved(
                PrivateP0S1Operation::Length,
            ))),
            SourceAnchor::Synthetic,
        );
        graph.mark_as_root(used);
        graph.mark_as_root(unused);
        let program = PrivateP0S1BoundProgram::from_bound(graph).unwrap();
        assert_eq!(program.uses().len(), 2);
        assert!(
            program
                .uses()
                .iter()
                .all(|use_| matches!(use_.identity, PrivateP0BindingIdentity::Resolved(_)))
        );
        assert_eq!(program.bound().roots.len(), 2);
        assert_eq!(program.source_domain(), PRIVATE_SOURCE_DOMAIN);
        assert_eq!(program.source_version(), PRIVATE_SOURCE_VERSION);
    }
}
