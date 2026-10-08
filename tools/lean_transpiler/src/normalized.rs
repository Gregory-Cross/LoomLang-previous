//! `LeanNormalizedDeclarationV1` (`docs/compiler/lean-normalized-declaration-v1.md`) built from a
//! decoded 3.1.0 export.
//!
//! Fields the export cannot supply are [`Provided::Absent`] with the [`ExportGap`] that keeps them
//! out; nothing is guessed. Three deliberate representation choices differ from the document's
//! notional Rust:
//! - Names, expressions and universe levels live in tables numbered exactly like the export
//!   (`in`, `ie`, `il`). Shared subterms and shared name prefixes stay shared instead of being
//!   copied; a [`LeanQualifiedName`] is materialized only for declaration-level fields.
//! - The telescope is not split: every binder stays inside `declared_type`, and `binders` is
//!   `Absent(TelescopePolicyUndecided)` until a split policy is chosen.
//! - `declaration_kind` is the kernel classification. A kernel `def` is `Definition` even when it
//!   is really a projection, abbreviation or instance, because that refinement is not exported.
//!
//! Work: one bottom-up pass computes each expression's dependency summary once, sharing
//! unchanged summaries, so dependencies are never re-traversed per declaration. The counted
//! [`NormalizeWork`] is linear in the input plus the size of the dependency output, except where
//! summaries genuinely differ node by node (see the package's `GAPS.md`, F5); a
//! [`NormalizeBudget`] bounds it with an explicit refusal.

use crate::json::Json;
use crate::ndjson::{
    BinderInfo, DeclRecord, DefSafety, ExportFile, ExprIdx, ExprNode, LevelNode, NameIdx, NameNode,
    NameSegment, QuotKind, ReducibilityHints,
};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provided<T> {
    Present(T),
    Absent(ExportGap),
}

/// Why a field is absent. Each gap is listed in the G2 package's `GAPS.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportGap {
    /// The records carry no package for a declaration.
    PackageNotExported,
    /// The records carry no declaring module.
    ModuleNotExported,
    /// No source text or source hash is exported.
    SourceContentNotExported,
    /// The environment-fingerprint contract is not chosen yet (G4).
    EnvironmentFingerprintUndecided,
    /// Attributes (`instance`, `simp`, `ext`, `reducible`, ...) are environment extensions.
    AttributesNotExported,
    /// Instance priority, scope and default status are not exported.
    InstanceMetadataNotExported,
    /// The reducibility status attribute is not exported; kernel hints are kept separately.
    ReducibilityStatusNotExported,
    /// `noncomputable` and `meta` are not exported, so "not unsafe or partial" does not mean safe.
    ExecutionQualifiersNotExported,
    /// Structure and class information is not exported, so a definition cannot be classified as a
    /// projection, abbreviation or instance, and class parameters cannot be identified.
    StructureAndClassInfoNotExported,
    /// The canonical fingerprint contract is G4 work.
    FingerprintContractUndecided,
    /// No telescope-split policy is chosen, so top-level binders are not separated from
    /// `declared_type` (where they remain, complete).
    TelescopePolicyUndecided,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LeanNameSegmentV1 {
    String(Box<str>),
    Numeric(u64),
}

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeanQualifiedName {
    pub segments: Box<[LeanNameSegmentV1]>,
}

/// Table reference with the export's own `in` number (0 is the empty name). Each structured name
/// has exactly one reference (the decoder rejects aliases), so equal references are equal names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeanNameRef(pub u32);

/// One name table entry: the parent name and the last segment, as on the wire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanNameEntryV1 {
    Empty,
    Child {
        parent: LeanNameRef,
        segment: LeanNameSegmentV1,
    },
}

/// The name table. Storage is linear in the number of name records; a qualified name is
/// materialized on request in time proportional to its own length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanNameTableV1 {
    pub entries: Box<[LeanNameEntryV1]>,
}

impl LeanNameTableV1 {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn qualified(&self, name: LeanNameRef) -> LeanQualifiedName {
        let mut segments = Vec::new();
        let mut current = name;
        while let LeanNameEntryV1::Child { parent, segment } = &self.entries[current.0 as usize] {
            segments.push(segment.clone());
            current = *parent;
        }
        segments.reverse();
        LeanQualifiedName {
            segments: segments.into(),
        }
    }
}

/// The export-level artifact identity, shared by every declaration of one export.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanSourceArtifactIdentityV1 {
    pub ecosystem: Box<str>,
    pub package_name: Provided<Box<str>>,
    pub package_version: Provided<Box<str>>,
    pub module_name: Provided<LeanQualifiedName>,
    pub source_content_hash: Provided<[u8; 32]>,
    pub lean_version: Box<str>,
    /// Producer provenance kept alongside the version.
    pub lean_githash: Box<str>,
    pub environment_fingerprint: Provided<[u8; 32]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeanDeclarationKind {
    Axiom,
    Theorem,
    /// A kernel definition. Its refinement into abbreviation, projection or instance needs
    /// [`ExportGap::StructureAndClassInfoNotExported`] and [`ExportGap::AttributesNotExported`];
    /// consumers must not read `Definition` as "not a projection or instance".
    Definition,
    Abbreviation,
    Opaque,
    Inductive,
    Constructor,
    Recursor,
    Projection,
    Instance,
    QuotientPrimitive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeanTransparencyV1 {
    Reducible,
    Regular,
    Irreducible,
    Opaque,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeanExecutionStatusV1 {
    Safe,
    Noncomputable,
    Partial,
    Unsafe,
    Meta,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeanBinderModeV1 {
    Explicit,
    Implicit,
    StrictImplicit,
    InstanceImplicit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeanParameterRoleV1 {
    Ordinary,
    ClassInput,
    OutParam,
    SemiOutParam,
}

/// Arena reference with the export's own `ie` number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeanExprRef(pub u32);

/// Arena reference with the export's own `il` number (0 is zero).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LeanLevelRef(pub u32);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanUniverseExprV1 {
    Zero,
    Successor(LeanLevelRef),
    Max(LeanLevelRef, LeanLevelRef),
    IMax(LeanLevelRef, LeanLevelRef),
    Parameter(LeanNameRef),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanUniverseParameterV1 {
    pub name: LeanQualifiedName,
}

/// A top-level binder of a declaration (NORM §3). Not produced while the telescope policy is
/// undecided (`binders` is absent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanBinderV1 {
    pub ordinal: u32,
    pub name_hint: LeanQualifiedName,
    pub mode: LeanBinderModeV1,
    pub role: Provided<LeanParameterRoleV1>,
    pub binder_type: LeanExprRef,
}

/// A binder inside a shared expression node. Ordinals are positional and so belong to a
/// declaration's telescope, not to a shared node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanExprBinderV1 {
    /// The exact binder name (the empty name for anonymous); a hint, never identity.
    pub name_hint: LeanNameRef,
    pub mode: LeanBinderModeV1,
    /// `OutParam`/`SemiOutParam` when the binder type applies Lean's `outParam`/`semiOutParam`
    /// marker; otherwise absent, because class inputs need class information.
    pub role: Provided<LeanParameterRoleV1>,
    pub binder_type: LeanExprRef,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanLiteralV1 {
    /// Decimal digits exactly as exported.
    Natural(Box<str>),
    String(Box<str>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanExprV1 {
    Sort(LeanLevelRef),
    Const {
        declaration: LeanNameRef,
        universe_arguments: Box<[LeanLevelRef]>,
    },
    Local {
        de_bruijn_index: u64,
    },
    App {
        function: LeanExprRef,
        argument: LeanExprRef,
    },
    Pi {
        binder: LeanExprBinderV1,
        body: LeanExprRef,
    },
    Lambda {
        binder: LeanExprBinderV1,
        body: LeanExprRef,
    },
    Let {
        name_hint: LeanNameRef,
        binder_type: LeanExprRef,
        value: LeanExprRef,
        body: LeanExprRef,
        nondep: bool,
    },
    Literal(LeanLiteralV1),
    Projection {
        structure: LeanNameRef,
        field_index: u64,
        value: LeanExprRef,
    },
    /// An `mdata` wrapper: the wrapped expression is a real child (and a dependency path); the
    /// metadata object is preserved verbatim and not interpreted.
    Metadata {
        value: LeanExprRef,
        data: Json,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanAttributeV1 {
    pub name: LeanQualifiedName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanInstanceScopeV1 {
    Global,
    Local,
    Scoped(LeanQualifiedName),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanInstanceMetadataV1 {
    pub priority: u32,
    pub scope: LeanInstanceScopeV1,
    pub is_default_instance: bool,
    pub parameter_roles: Box<[LeanParameterRoleV1]>,
}

/// Membership in an exported `all` list (mutual group). `ordinal` is the declaration's position
/// in `members` when it is itself a member (a recursor lists its inductive types instead).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanDeclarationGroupMemberV1 {
    pub members: Box<[LeanQualifiedName]>,
    pub ordinal: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanRecursorRuleV1 {
    pub constructor: LeanQualifiedName,
    pub num_fields: u64,
    pub rhs: LeanExprRef,
}

/// The kernel facts of each record that the V1 fields above do not carry, kept losslessly.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanKernelFactsV1 {
    Axiom {
        is_unsafe: bool,
    },
    Definition {
        hints: ReducibilityHints,
        safety: DefSafety,
    },
    Theorem,
    Opaque {
        is_unsafe: bool,
    },
    Quotient {
        kind: QuotKind,
    },
    InductiveType {
        num_params: u64,
        num_indices: u64,
        constructors: Box<[LeanQualifiedName]>,
        num_nested: u64,
        is_recursive: bool,
        is_reflexive: bool,
        is_unsafe: bool,
    },
    Constructor {
        inductive: LeanQualifiedName,
        index: u64,
        num_params: u64,
        num_fields: u64,
        is_unsafe: bool,
    },
    Recursor {
        num_params: u64,
        num_indices: u64,
        num_motives: u64,
        num_minors: u64,
        rules: Box<[LeanRecursorRuleV1]>,
        k: bool,
        is_unsafe: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeanNormalizedDeclarationV1 {
    pub qualified_name: LeanQualifiedName,
    pub source_artifact: Arc<LeanSourceArtifactIdentityV1>,
    pub declaration_kind: LeanDeclarationKind,
    pub universe_parameters: Box<[LeanUniverseParameterV1]>,
    /// `Absent(TelescopePolicyUndecided)`: every binder stays inside `declared_type`.
    pub binders: Provided<Box<[LeanBinderV1]>>,
    pub declared_type: LeanExprRef,
    pub body: Option<LeanExprRef>,
    pub attributes: Provided<Box<[LeanAttributeV1]>>,
    /// Constants referenced by the type, body or recursor rules, and the structures named by
    /// projections, through any wrapper including `mdata`; excluding the declaration itself;
    /// sorted and deduplicated by structured name.
    pub direct_dependencies: Box<[LeanQualifiedName]>,
    pub declaration_group: Option<LeanDeclarationGroupMemberV1>,
    pub transparency: Provided<LeanTransparencyV1>,
    pub execution_status: Provided<LeanExecutionStatusV1>,
    pub instance_metadata: Provided<Option<LeanInstanceMetadataV1>>,
    pub normalized_fingerprint: Provided<[u8; 32]>,
    pub kernel: LeanKernelFactsV1,
}

/// Counted normalization work, in unit steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NormalizeWork {
    /// One per expression node: its dependency summary is computed exactly once.
    pub expr_summaries: u64,
    /// Elements visited while merging two different, non-empty summaries.
    pub merge_steps: u64,
    /// Segments written while materializing declaration-level qualified names.
    pub name_segments: u64,
}

impl NormalizeWork {
    pub fn total(&self) -> u64 {
        self.expr_summaries + self.merge_steps + self.name_segments
    }
}

/// An explicit bound on [`NormalizeWork::total`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NormalizeBudget {
    pub max_work: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalizeError {
    /// The counted work passed `limit`; nothing is returned.
    WorkLimit { limit: u64 },
}

/// One normalized export: name, level and expression tables plus the declarations in record order
/// (an inductive block contributes its types, then constructors, then recursors).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedExportV1 {
    pub names: LeanNameTableV1,
    pub levels: Box<[LeanUniverseExprV1]>,
    pub exprs: Box<[LeanExprV1]>,
    pub declarations: Box<[LeanNormalizedDeclarationV1]>,
    pub source_artifact: Arc<LeanSourceArtifactIdentityV1>,
    pub work: NormalizeWork,
}

impl NormalizedExportV1 {
    pub fn declaration(&self, name: &LeanQualifiedName) -> Option<&LeanNormalizedDeclarationV1> {
        self.declarations.iter().find(|d| &d.qualified_name == name)
    }
}

impl LeanQualifiedName {
    /// Builds a name from dotted text with string segments only; for tests and diagnostics.
    pub fn from_dotted(text: &str) -> Self {
        LeanQualifiedName {
            segments: text
                .split('.')
                .map(|s| LeanNameSegmentV1::String(s.into()))
                .collect(),
        }
    }
}

fn mode(info: BinderInfo) -> LeanBinderModeV1 {
    match info {
        BinderInfo::Default => LeanBinderModeV1::Explicit,
        BinderInfo::Implicit => LeanBinderModeV1::Implicit,
        BinderInfo::StrictImplicit => LeanBinderModeV1::StrictImplicit,
        BinderInfo::InstImplicit => LeanBinderModeV1::InstanceImplicit,
    }
}

/// A dependency summary: name indices sorted by index, without repeats.
type DepSet = Rc<[NameIdx]>;

struct Builder<'a> {
    export: &'a ExportFile,
    table: LeanNameTableV1,
    artifact: Arc<LeanSourceArtifactIdentityV1>,
    out_param: Option<NameIdx>,
    semi_out_param: Option<NameIdx>,
    summaries: Vec<DepSet>,
    work: NormalizeWork,
    limit: Option<u64>,
}

impl Builder<'_> {
    fn charge(&mut self) -> Result<(), NormalizeError> {
        match self.limit {
            Some(limit) if self.work.total() > limit => Err(NormalizeError::WorkLimit { limit }),
            _ => Ok(()),
        }
    }

    fn name(&mut self, index: NameIdx) -> Result<LeanQualifiedName, NormalizeError> {
        let name = self.table.qualified(LeanNameRef(index.0));
        self.work.name_segments += name.segments.len() as u64;
        self.charge()?;
        Ok(name)
    }

    fn names(&mut self, items: &[NameIdx]) -> Result<Box<[LeanQualifiedName]>, NormalizeError> {
        items.iter().map(|&n| self.name(n)).collect()
    }

    fn role(&self, binder_type: ExprIdx) -> Provided<LeanParameterRoleV1> {
        if let ExprNode::App { function, .. } = &self.export.exprs[binder_type.index()] {
            if let ExprNode::Const { name, .. } = &self.export.exprs[function.index()] {
                if Some(*name) == self.out_param {
                    return Provided::Present(LeanParameterRoleV1::OutParam);
                }
                if Some(*name) == self.semi_out_param {
                    return Provided::Present(LeanParameterRoleV1::SemiOutParam);
                }
            }
        }
        Provided::Absent(ExportGap::StructureAndClassInfoNotExported)
    }

    fn binder(&self, name: NameIdx, binder_type: ExprIdx, info: BinderInfo) -> LeanExprBinderV1 {
        LeanExprBinderV1 {
            name_hint: LeanNameRef(name.0),
            mode: mode(info),
            role: self.role(binder_type),
            binder_type: LeanExprRef(binder_type.0),
        }
    }

    fn expr(&self, node: &ExprNode) -> LeanExprV1 {
        match node {
            ExprNode::BVar(i) => LeanExprV1::Local {
                de_bruijn_index: *i,
            },
            ExprNode::Sort(l) => LeanExprV1::Sort(LeanLevelRef(l.0)),
            ExprNode::Const { name, levels } => LeanExprV1::Const {
                declaration: LeanNameRef(name.0),
                universe_arguments: levels.iter().map(|l| LeanLevelRef(l.0)).collect(),
            },
            ExprNode::App { function, argument } => LeanExprV1::App {
                function: LeanExprRef(function.0),
                argument: LeanExprRef(argument.0),
            },
            ExprNode::Lam {
                name,
                binder_type,
                body,
                info,
            } => LeanExprV1::Lambda {
                binder: self.binder(*name, *binder_type, *info),
                body: LeanExprRef(body.0),
            },
            ExprNode::ForallE {
                name,
                binder_type,
                body,
                info,
            } => LeanExprV1::Pi {
                binder: self.binder(*name, *binder_type, *info),
                body: LeanExprRef(body.0),
            },
            ExprNode::LetE {
                name,
                binder_type,
                value,
                body,
                nondep,
            } => LeanExprV1::Let {
                name_hint: LeanNameRef(name.0),
                binder_type: LeanExprRef(binder_type.0),
                value: LeanExprRef(value.0),
                body: LeanExprRef(body.0),
                nondep: *nondep,
            },
            ExprNode::Proj {
                type_name,
                field,
                structure,
            } => LeanExprV1::Projection {
                structure: LeanNameRef(type_name.0),
                field_index: *field,
                value: LeanExprRef(structure.0),
            },
            ExprNode::NatVal(digits) => {
                LeanExprV1::Literal(LeanLiteralV1::Natural(digits.as_str().into()))
            }
            ExprNode::StrVal(text) => {
                LeanExprV1::Literal(LeanLiteralV1::String(text.as_str().into()))
            }
            ExprNode::MData { expr, data } => LeanExprV1::Metadata {
                value: LeanExprRef(expr.0),
                data: data.clone(),
            },
        }
    }

    /// Merges two summaries. Identical or empty operands cost nothing and share storage; a result
    /// equal to one operand reuses that operand's storage.
    fn merge(&mut self, a: &DepSet, b: &DepSet) -> DepSet {
        if Rc::ptr_eq(a, b) || b.is_empty() {
            return Rc::clone(a);
        }
        if a.is_empty() {
            return Rc::clone(b);
        }
        self.work.merge_steps += (a.len() + b.len()) as u64;
        let mut out = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            match a[i].cmp(&b[j]) {
                std::cmp::Ordering::Less => {
                    out.push(a[i]);
                    i += 1;
                }
                std::cmp::Ordering::Greater => {
                    out.push(b[j]);
                    j += 1;
                }
                std::cmp::Ordering::Equal => {
                    out.push(a[i]);
                    i += 1;
                    j += 1;
                }
            }
        }
        out.extend_from_slice(&a[i..]);
        out.extend_from_slice(&b[j..]);
        if out.len() == a.len() {
            Rc::clone(a)
        } else if out.len() == b.len() {
            Rc::clone(b)
        } else {
            out.into()
        }
    }

    /// One bottom-up pass. Every child index is smaller than its parent's (checked by the
    /// decoder), so each child's summary exists when its parent is visited.
    fn summarize(&mut self) -> Result<(), NormalizeError> {
        let empty: DepSet = Rc::from(Vec::new());
        let mut singletons: HashMap<NameIdx, DepSet> = HashMap::new();
        let export = self.export;
        self.summaries.reserve(export.exprs.len());
        for node in &export.exprs {
            self.work.expr_summaries += 1;
            let (children, own): (Vec<ExprIdx>, Option<NameIdx>) = match node {
                ExprNode::Const { name, .. } => (Vec::new(), Some(*name)),
                ExprNode::App { function, argument } => (vec![*function, *argument], None),
                ExprNode::Lam {
                    binder_type, body, ..
                }
                | ExprNode::ForallE {
                    binder_type, body, ..
                } => (vec![*binder_type, *body], None),
                ExprNode::LetE {
                    binder_type,
                    value,
                    body,
                    ..
                } => (vec![*binder_type, *value, *body], None),
                ExprNode::Proj {
                    type_name,
                    structure,
                    ..
                } => (vec![*structure], Some(*type_name)),
                ExprNode::MData { expr, .. } => (vec![*expr], None),
                ExprNode::BVar(_)
                | ExprNode::Sort(_)
                | ExprNode::NatVal(_)
                | ExprNode::StrVal(_) => (Vec::new(), None),
            };
            let mut set = Rc::clone(&empty);
            for child in children {
                let child_set = Rc::clone(&self.summaries[child.index()]);
                set = self.merge(&set, &child_set);
            }
            if let Some(name) = own {
                let single = Rc::clone(
                    singletons
                        .entry(name)
                        .or_insert_with(|| Rc::from(vec![name])),
                );
                set = self.merge(&set, &single);
            }
            self.summaries.push(set);
            self.charge()?;
        }
        Ok(())
    }

    fn dependencies(
        &mut self,
        roots: &[ExprIdx],
        this: NameIdx,
    ) -> Result<Box<[LeanQualifiedName]>, NormalizeError> {
        let mut set: DepSet = Rc::from(Vec::new());
        for root in roots {
            let root_set = Rc::clone(&self.summaries[root.index()]);
            set = self.merge(&set, &root_set);
        }
        let mut names = Vec::with_capacity(set.len());
        for &name in set.iter().filter(|&&n| n != this) {
            names.push(self.name(name)?);
        }
        // Structured names are unique per index, so sorting cannot merge two entries.
        names.sort();
        Ok(names.into())
    }

    fn group(
        &mut self,
        all: &[NameIdx],
        this: NameIdx,
    ) -> Result<Option<LeanDeclarationGroupMemberV1>, NormalizeError> {
        if all.is_empty() {
            return Ok(None);
        }
        Ok(Some(LeanDeclarationGroupMemberV1 {
            members: self.names(all)?,
            ordinal: all.iter().position(|&n| n == this),
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn declaration(
        &mut self,
        name: NameIdx,
        kind: LeanDeclarationKind,
        level_params: &[NameIdx],
        ty: ExprIdx,
        body: Option<ExprIdx>,
        extra_roots: &[ExprIdx],
        group: Option<LeanDeclarationGroupMemberV1>,
        transparency: Provided<LeanTransparencyV1>,
        execution_status: Provided<LeanExecutionStatusV1>,
        kernel: LeanKernelFactsV1,
    ) -> Result<LeanNormalizedDeclarationV1, NormalizeError> {
        let mut roots = vec![ty];
        roots.extend(body);
        roots.extend_from_slice(extra_roots);
        let mut universe_parameters = Vec::with_capacity(level_params.len());
        for &n in level_params {
            universe_parameters.push(LeanUniverseParameterV1 {
                name: self.name(n)?,
            });
        }
        Ok(LeanNormalizedDeclarationV1 {
            qualified_name: self.name(name)?,
            source_artifact: Arc::clone(&self.artifact),
            declaration_kind: kind,
            universe_parameters: universe_parameters.into(),
            binders: Provided::Absent(ExportGap::TelescopePolicyUndecided),
            declared_type: LeanExprRef(ty.0),
            body: body.map(|b| LeanExprRef(b.0)),
            attributes: Provided::Absent(ExportGap::AttributesNotExported),
            direct_dependencies: self.dependencies(&roots, name)?,
            declaration_group: group,
            transparency,
            execution_status,
            instance_metadata: Provided::Absent(ExportGap::InstanceMetadataNotExported),
            normalized_fingerprint: Provided::Absent(ExportGap::FingerprintContractUndecided),
            kernel,
        })
    }
}

fn unsafe_status(is_unsafe: bool) -> Provided<LeanExecutionStatusV1> {
    if is_unsafe {
        Provided::Present(LeanExecutionStatusV1::Unsafe)
    } else {
        Provided::Absent(ExportGap::ExecutionQualifiersNotExported)
    }
}

const NO_REDUCIBILITY: Provided<LeanTransparencyV1> =
    Provided::Absent(ExportGap::ReducibilityStatusNotExported);

/// Builds the normalized view with no work limit. [`crate::ndjson::decode`] has already checked
/// every index and reference, so this cannot fail.
pub fn normalize(export: &ExportFile) -> NormalizedExportV1 {
    match build(export, None) {
        Ok(normalized) => normalized,
        Err(NormalizeError::WorkLimit { .. }) => unreachable!("no limit was set"),
    }
}

/// Builds the normalized view, refusing once [`NormalizeWork::total`] passes `budget.max_work`.
pub fn normalize_within(
    export: &ExportFile,
    budget: NormalizeBudget,
) -> Result<NormalizedExportV1, NormalizeError> {
    build(export, Some(budget.max_work))
}

fn build(export: &ExportFile, limit: Option<u64>) -> Result<NormalizedExportV1, NormalizeError> {
    let entries: Box<[LeanNameEntryV1]> = export
        .names
        .iter()
        .map(|node| match node {
            NameNode::Anonymous => LeanNameEntryV1::Empty,
            NameNode::Str { pre, part } => LeanNameEntryV1::Child {
                parent: LeanNameRef(pre.0),
                segment: LeanNameSegmentV1::String(part.as_str().into()),
            },
            NameNode::Num { pre, part } => LeanNameEntryV1::Child {
                parent: LeanNameRef(pre.0),
                segment: LeanNameSegmentV1::Numeric(*part),
            },
        })
        .collect();
    let artifact = Arc::new(LeanSourceArtifactIdentityV1 {
        ecosystem: "lean4".into(),
        package_name: Provided::Absent(ExportGap::PackageNotExported),
        package_version: Provided::Absent(ExportGap::PackageNotExported),
        module_name: Provided::Absent(ExportGap::ModuleNotExported),
        source_content_hash: Provided::Absent(ExportGap::SourceContentNotExported),
        lean_version: export.meta.lean_version.as_str().into(),
        lean_githash: export.meta.lean_githash.as_str().into(),
        environment_fingerprint: Provided::Absent(ExportGap::EnvironmentFingerprintUndecided),
    });
    let mut b = Builder {
        export,
        table: LeanNameTableV1 { entries },
        artifact: Arc::clone(&artifact),
        out_param: export.find_name(&[NameSegment::Str("outParam".to_owned())]),
        semi_out_param: export.find_name(&[NameSegment::Str("semiOutParam".to_owned())]),
        summaries: Vec::new(),
        work: NormalizeWork::default(),
        limit,
    };
    b.summarize()?;
    let levels: Box<[LeanUniverseExprV1]> = export
        .levels
        .iter()
        .map(|level| match level {
            LevelNode::Zero => LeanUniverseExprV1::Zero,
            LevelNode::Succ(l) => LeanUniverseExprV1::Successor(LeanLevelRef(l.0)),
            LevelNode::Max(a, c) => LeanUniverseExprV1::Max(LeanLevelRef(a.0), LeanLevelRef(c.0)),
            LevelNode::IMax(a, c) => LeanUniverseExprV1::IMax(LeanLevelRef(a.0), LeanLevelRef(c.0)),
            LevelNode::Param(n) => LeanUniverseExprV1::Parameter(LeanNameRef(n.0)),
        })
        .collect();
    let exprs: Box<[LeanExprV1]> = export.exprs.iter().map(|e| b.expr(e)).collect();
    let mut declarations = Vec::new();
    for record in &export.decls {
        match record {
            DeclRecord::Axiom(r) => {
                let d = b.declaration(
                    r.name,
                    LeanDeclarationKind::Axiom,
                    &r.level_params,
                    r.ty,
                    None,
                    &[],
                    None,
                    NO_REDUCIBILITY,
                    unsafe_status(r.is_unsafe),
                    LeanKernelFactsV1::Axiom {
                        is_unsafe: r.is_unsafe,
                    },
                )?;
                declarations.push(d);
            }
            DeclRecord::Def(r) => {
                let group = b.group(&r.all, r.name)?;
                let d = b.declaration(
                    r.name,
                    LeanDeclarationKind::Definition,
                    &r.level_params,
                    r.ty,
                    Some(r.value),
                    &[],
                    group,
                    NO_REDUCIBILITY,
                    match r.safety {
                        DefSafety::Unsafe => Provided::Present(LeanExecutionStatusV1::Unsafe),
                        DefSafety::Partial => Provided::Present(LeanExecutionStatusV1::Partial),
                        DefSafety::Safe => {
                            Provided::Absent(ExportGap::ExecutionQualifiersNotExported)
                        }
                    },
                    LeanKernelFactsV1::Definition {
                        hints: r.hints,
                        safety: r.safety,
                    },
                )?;
                declarations.push(d);
            }
            DeclRecord::Thm(r) => {
                let group = b.group(&r.all, r.name)?;
                let d = b.declaration(
                    r.name,
                    LeanDeclarationKind::Theorem,
                    &r.level_params,
                    r.ty,
                    Some(r.value),
                    &[],
                    group,
                    NO_REDUCIBILITY,
                    Provided::Absent(ExportGap::ExecutionQualifiersNotExported),
                    LeanKernelFactsV1::Theorem,
                )?;
                declarations.push(d);
            }
            DeclRecord::Opaque(r) => {
                let group = b.group(&r.all, r.name)?;
                let d = b.declaration(
                    r.name,
                    LeanDeclarationKind::Opaque,
                    &r.level_params,
                    r.ty,
                    Some(r.value),
                    &[],
                    group,
                    // An opaque constant is kernel-opaque whatever its attributes.
                    Provided::Present(LeanTransparencyV1::Opaque),
                    unsafe_status(r.is_unsafe),
                    LeanKernelFactsV1::Opaque {
                        is_unsafe: r.is_unsafe,
                    },
                )?;
                declarations.push(d);
            }
            DeclRecord::Quot(r) => {
                let d = b.declaration(
                    r.name,
                    LeanDeclarationKind::QuotientPrimitive,
                    &r.level_params,
                    r.ty,
                    None,
                    &[],
                    None,
                    NO_REDUCIBILITY,
                    Provided::Absent(ExportGap::ExecutionQualifiersNotExported),
                    LeanKernelFactsV1::Quotient { kind: r.kind },
                )?;
                declarations.push(d);
            }
            DeclRecord::Inductive(block) => {
                for t in &block.types {
                    let group = b.group(&t.all, t.name)?;
                    let constructors = b.names(&t.ctors)?;
                    let d = b.declaration(
                        t.name,
                        LeanDeclarationKind::Inductive,
                        &t.level_params,
                        t.ty,
                        None,
                        &[],
                        group,
                        NO_REDUCIBILITY,
                        unsafe_status(t.is_unsafe),
                        LeanKernelFactsV1::InductiveType {
                            num_params: t.num_params,
                            num_indices: t.num_indices,
                            constructors,
                            num_nested: t.num_nested,
                            is_recursive: t.is_rec,
                            is_reflexive: t.is_reflexive,
                            is_unsafe: t.is_unsafe,
                        },
                    )?;
                    declarations.push(d);
                }
                for c in &block.ctors {
                    let inductive = b.name(c.induct)?;
                    let d = b.declaration(
                        c.name,
                        LeanDeclarationKind::Constructor,
                        &c.level_params,
                        c.ty,
                        None,
                        &[],
                        None,
                        NO_REDUCIBILITY,
                        unsafe_status(c.is_unsafe),
                        LeanKernelFactsV1::Constructor {
                            inductive,
                            index: c.cidx,
                            num_params: c.num_params,
                            num_fields: c.num_fields,
                            is_unsafe: c.is_unsafe,
                        },
                    )?;
                    declarations.push(d);
                }
                for r in &block.recs {
                    let rhs: Vec<ExprIdx> = r.rules.iter().map(|rule| rule.rhs).collect();
                    let group = b.group(&r.all, r.name)?;
                    let mut rules = Vec::with_capacity(r.rules.len());
                    for rule in &r.rules {
                        rules.push(LeanRecursorRuleV1 {
                            constructor: b.name(rule.ctor)?,
                            num_fields: rule.nfields,
                            rhs: LeanExprRef(rule.rhs.0),
                        });
                    }
                    let d = b.declaration(
                        r.name,
                        LeanDeclarationKind::Recursor,
                        &r.level_params,
                        r.ty,
                        None,
                        &rhs,
                        group,
                        NO_REDUCIBILITY,
                        unsafe_status(r.is_unsafe),
                        LeanKernelFactsV1::Recursor {
                            num_params: r.num_params,
                            num_indices: r.num_indices,
                            num_motives: r.num_motives,
                            num_minors: r.num_minors,
                            rules: rules.into(),
                            k: r.k,
                            is_unsafe: r.is_unsafe,
                        },
                    )?;
                    declarations.push(d);
                }
            }
        }
    }
    Ok(NormalizedExportV1 {
        names: b.table,
        levels,
        exprs,
        declarations: declarations.into(),
        source_artifact: artifact,
        work: b.work,
    })
}
