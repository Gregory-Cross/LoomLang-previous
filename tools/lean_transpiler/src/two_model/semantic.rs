//! PROPOSED: retained semantic records for the exact bounded Bool profile.
//! The original capture authenticates records; it cannot replace a missing retained target.
use super::*;

pub const SEMANTIC_PROFILE: &str = "LEAN-BOOL-STD-ASSOCIATIVE-SEMANTIC-DEPS-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclarationId {
    Bool,
    False,
    True,
    Recursor,
    AndDefinition,
    OrDefinition,
    Equality,
    Class,
    ClassConstructor,
    Law,
    AndInstance,
    OrInstance,
}
pub const REQUIRED_DECLARATIONS: [DeclarationId; 12] = [
    DeclarationId::Bool,
    DeclarationId::False,
    DeclarationId::True,
    DeclarationId::Recursor,
    DeclarationId::AndDefinition,
    DeclarationId::OrDefinition,
    DeclarationId::Equality,
    DeclarationId::Class,
    DeclarationId::ClassConstructor,
    DeclarationId::Law,
    DeclarationId::AndInstance,
    DeclarationId::OrInstance,
];
impl DeclarationId {
    /// Structured capture identity; no dotted-display parsing or native-content-key lookup.
    pub fn structured_name(self) -> LeanQualifiedName {
        use DeclarationId::*;
        let parts: &[&str] = match self {
            Bool => &["Bool"],
            False => &["Bool", "false"],
            True => &["Bool", "true"],
            Recursor => &["Bool", "rec"],
            AndDefinition => &["Bool", "and"],
            OrDefinition => &["Bool", "or"],
            Equality => &["Eq"],
            Class => &["Std", "Associative"],
            ClassConstructor => &["Std", "Associative", "mk"],
            Law => &["Std", "Associative", "assoc"],
            AndInstance => &["instAssociativeBoolAnd"],
            OrInstance => &["instAssociativeBoolOr"],
        };
        LeanQualifiedName {
            segments: parts
                .iter()
                .map(|p| LeanNameSegmentV1::String((*p).into()))
                .collect(),
        }
    }
    fn kind(self) -> LeanDeclarationKind {
        use DeclarationId::*;
        match self {
            Bool | Equality | Class => LeanDeclarationKind::Inductive,
            False | True | ClassConstructor => LeanDeclarationKind::Constructor,
            Recursor => LeanDeclarationKind::Recursor,
            AndDefinition | OrDefinition => LeanDeclarationKind::Definition,
            Law | AndInstance | OrInstance => LeanDeclarationKind::Theorem,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticNode {
    Theory,
    Model(Subject),
    Declaration(DeclarationId),
    InstanceOperation(Subject),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemanticEdge {
    pub requiring: SemanticNode,
    pub required: SemanticNode,
}
const fn edge(requiring: SemanticNode, required: SemanticNode) -> SemanticEdge {
    SemanticEdge {
        requiring,
        required,
    }
}
/// Fixed schema obligations under the independent two-subject selection, never candidate-derived.
pub const REQUIRED_EDGES: [SemanticEdge; 26] = {
    use DeclarationId::*;
    use SemanticNode::{Declaration as D, InstanceOperation as C, Model as M, Theory};
    use Subject::{And, Or};
    [
        edge(M(And), D(AndDefinition)),
        edge(M(Or), D(OrDefinition)),
        edge(M(And), C(And)),
        edge(M(Or), C(Or)),
        edge(M(And), D(Bool)),
        edge(M(Or), D(Bool)),
        edge(Theory, D(Equality)),
        edge(Theory, D(Class)),
        edge(Theory, D(ClassConstructor)),
        edge(Theory, D(Law)),
        edge(D(Bool), D(False)),
        edge(D(Bool), D(True)),
        edge(D(Bool), D(Recursor)),
        edge(D(AndDefinition), D(Bool)),
        edge(D(AndDefinition), D(Recursor)),
        edge(D(OrDefinition), D(Bool)),
        edge(D(OrDefinition), D(Recursor)),
        edge(C(And), D(AndInstance)),
        edge(C(And), D(Bool)),
        edge(C(And), D(AndDefinition)),
        edge(C(Or), D(OrInstance)),
        edge(C(Or), D(Bool)),
        edge(C(Or), D(OrDefinition)),
        edge(D(Law), D(Class)),
        edge(D(Law), D(Equality)),
        edge(D(ClassConstructor), D(Class)),
    ]
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceOperation {
    pub subject: Subject,
    pub instance: DeclarationId,
    pub carrier: DeclarationId,
    pub operation: DeclarationId,
    /// Original export, selection, occurrence and actual type-argument identities.
    /// These are independent of the native interpretation's rehashed content key.
    pub source: SourceBinding,
}

/// Untrusted caller-owned retained input. The graph owns the actual declaration/type/body
/// payloads and capture-indexed AST tables. Missing records are never rebuilt inside receive.
#[derive(Clone, Debug)]
pub struct SemanticInput {
    pub profile: Box<str>,
    pub export_digest: [u8; 32],
    pub selection_digest: [u8; 32],
    pub graph: NormalizedExportV1,
    pub correspondences: Vec<InstanceOperation>,
    pub edges: Vec<SemanticEdge>,
}

fn model_edge(subject: Subject) -> SemanticEdge {
    edge(
        SemanticNode::Model(subject),
        SemanticNode::InstanceOperation(subject),
    )
}
impl SemanticInput {
    pub(super) fn correspondence(&self, index: usize) -> Result<&InstanceOperation, Error> {
        let subject = match index {
            0 => Subject::And,
            1 => Subject::Or,
            _ => return Err(Error::Selection),
        };
        self.correspondences
            .iter()
            .find(|c| c.subject == subject)
            .ok_or(Error::MissingSemanticDependency {
                edge: model_edge(subject),
            })
    }
}

fn selected_correspondence(
    source: &[u8],
    selection: &Json,
    index: usize,
) -> Result<InstanceOperation, Error> {
    let selected = array(member(selection, "models")?)?
        .get(index)
        .ok_or(Error::Selection)?;
    let instance = member(selected, "source_instance")?;
    let operation = member(selected, "operation")?;
    let (line_digest, line) = occurrence(source, instance)?;
    let (operation_line_digest, operation_line) = occurrence(source, operation)?;
    let operation_argument = u32::try_from(number(member(
        instance,
        "operation_argument_expression_index",
    )?)?)
    .map_err(|_| Error::Selection)?;
    Ok(InstanceOperation {
        subject: if index == 0 {
            Subject::And
        } else {
            Subject::Or
        },
        instance: if index == 0 {
            DeclarationId::AndInstance
        } else {
            DeclarationId::OrInstance
        },
        carrier: DeclarationId::Bool,
        operation: if index == 0 {
            DeclarationId::AndDefinition
        } else {
            DeclarationId::OrDefinition
        },
        source: SourceBinding {
            export_digest: sha256(source),
            selection_digest: hex_digest(SELECTION_HEX)?,
            line,
            line_digest,
            operation_argument,
            operation_line,
            operation_line_digest,
        },
    })
}

/// Explicit caller-side fixture assembly, separate from receiver admission.
/// This does not compute offered tables, regenerate the selection, or unfold proof bodies.
pub fn retain_semantic_input(source: &[u8], selection: &[u8]) -> Result<SemanticInput, Error> {
    if source.len() != SOURCE_BYTES || hex(&sha256(source)) != SOURCE_HEX {
        return Err(Error::Context);
    }
    let selection = read_selection(selection)?;
    let raw = ndjson::decode(source).map_err(|_| Error::Decode)?;
    let mut graph = normalized::normalize_within(
        &raw,
        NormalizeBudget {
            max_work: 10_000_000,
        },
    )
    .map_err(|_| Error::Decode)?;
    graph.declarations = graph
        .declarations
        .into_vec()
        .into_iter()
        .filter(|d| {
            REQUIRED_DECLARATIONS
                .iter()
                .any(|id| d.qualified_name == id.structured_name())
        })
        .collect();
    Ok(SemanticInput {
        profile: SEMANTIC_PROFILE.into(),
        export_digest: sha256(source),
        selection_digest: hex_digest(SELECTION_HEX)?,
        graph,
        correspondences: vec![
            selected_correspondence(source, &selection, 0)?,
            selected_correspondence(source, &selection, 1)?,
        ],
        edges: REQUIRED_EDGES.to_vec(),
    })
}

fn target_present(input: &SemanticInput, target: SemanticNode) -> bool {
    match target {
        SemanticNode::Declaration(id) => {
            let name = id.structured_name();
            input.graph.declarations.iter().any(|d| {
                d.qualified_name == name
                    && d.declaration_kind == id.kind()
                    && (!matches!(
                        id,
                        DeclarationId::AndDefinition | DeclarationId::OrDefinition
                    ) || d.body.is_some())
            })
        }
        SemanticNode::InstanceOperation(subject) => {
            input.correspondences.iter().any(|c| c.subject == subject)
        }
        _ => false,
    }
}

pub(super) fn check<'a>(
    source: &[u8],
    selection: &Json,
    captured: &NormalizedExportV1,
    input: &'a SemanticInput,
) -> Result<&'a NormalizedExportV1, Error> {
    if input.profile.as_ref() != SEMANTIC_PROFILE
        || input.export_digest != hex_digest(SOURCE_HEX)?
        || input.selection_digest != hex_digest(SELECTION_HEX)?
    {
        return Err(Error::Context);
    }
    // A fixed finite API profile, not a claim that the native Account funds caller allocations.
    require(
        input.graph.declarations.len() <= 12
            && input.correspondences.len() <= 2
            && input.edges.len() <= 26,
    )?;
    require(
        input.graph.names == captured.names
            && input.graph.levels == captured.levels
            && input.graph.exprs == captured.exprs
            && input.graph.source_artifact == captured.source_artifact
            && input.graph.work == captured.work,
    )?;
    // The selected requiring edges are fixed independently of supplied targets.
    // A target absent from this retained graph cannot be recovered from captured/raw.
    for required in REQUIRED_EDGES {
        if !input.edges.contains(&required) || !target_present(input, required.required) {
            return Err(Error::MissingSemanticDependency { edge: required });
        }
    }
    require(
        input.edges.len() == REQUIRED_EDGES.len()
            && REQUIRED_EDGES
                .iter()
                .all(|e| input.edges.iter().filter(|x| *x == e).count() == 1),
    )?;
    require(input.graph.declarations.len() == REQUIRED_DECLARATIONS.len())?;
    for id in REQUIRED_DECLARATIONS {
        let name = id.structured_name();
        let actual = input.graph.declaration(&name).ok_or(Error::SourceShape)?;
        let original = captured.declaration(&name).ok_or(Error::SourceShape)?;
        require(actual == original)?;
    }
    require(input.correspondences.len() == 2)?;
    for index in 0..2 {
        let expected = selected_correspondence(source, selection, index)?;
        require(
            input
                .correspondences
                .iter()
                .filter(|c| c.subject == expected.subject)
                .count()
                == 1,
        )?;
        require(input.correspondence(index)? == &expected)?;
    }
    Ok(&input.graph)
}
