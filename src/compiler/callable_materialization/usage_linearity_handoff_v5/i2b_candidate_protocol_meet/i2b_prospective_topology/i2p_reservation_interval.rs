//! Evaluator for the complete private baseline reservation interval equations.
//!
//! Input fields are uncapped source extents or source-derived upper potentials.
//! `Cap` is introduced only while evaluating monotone record-count expressions.

use std::fmt::{self, Write as _};

use super::capped_arithmetic::{Cap, M, history, reconstruction};

/// Applicability is checked against the complete scalar descriptor by the
/// acquisition caller. This enum is not inferred from source contents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerivationProfile {
    Baseline,
    EntryV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceMode {
    Fixture,
    Production,
}

/// Source-only extents, independently requeried before reservation issuance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TransportInput {
    pub selected: bool,
    pub definitions: u64,
    pub source_authority: bool,
    pub origin_slots: u64,
    pub origins: u64,
    pub census_lets: u64,
    pub census_lambdas: u64,
    pub census_lambda_layers: u64,
    pub layers: u64,
    pub graph_nodes: u64,
    pub occurrences: u64,
    pub child_edges: u64,
    pub roots: u64,
    pub stages: u64,
    pub parameters: u64,
    pub references: u64,
    pub application_calls: u64,
    pub bindings: u64,
    pub binding_uses: u64,
    pub b12_kinds: [u64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceInput {
    pub mode: SourceMode,
    pub source_records: u64,
    pub imports: u64,
    pub units: u64,
    pub required_definitions: u64,
    pub semantic_objects: u64,
    pub protocol_entries: u64,
    pub semantic_links: u64,
    pub user_parameters: u64,
    pub topology_constructions: u64,
    pub topology_capture_paths: u64,
    pub noncurrent_occurrence_paths: u64,
    pub occurrence_weighted_capture_paths: u64,
    /// Independently checked maximum expanded new projection seed, including
    /// scalar and product/sum scaffold nodes (not just callable leaves).
    pub projection_seed_nodes: u64,
    /// C4 Slice 3: the census-checked maximum occurrence depth. The source
    /// scanner's live window is Delta = scan_max_depth + 2 logical records:
    /// max_depth + 1 stack entries and one path buffer.
    pub scan_max_depth: u64,
    pub transport: TransportInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DefinitionInput {
    /// Scalar catalogue key. Integration binds this to `DefId`, never position.
    pub key: u64,
    /// N_d, including repeated structural paths.
    pub structural_occurrences: u64,
    /// F_d.
    pub fanouts: u64,
    /// Source-proven upper count of first-installation doubling events, <=F_d.
    /// Distinct from the exact fanout extent; unknown shapes still count.
    pub amplifying_fanouts: u64,
    /// E_d.
    pub injections: u64,
    /// Q_d; must be at least one when either A mode is active.
    pub callable_leaf_max: u64,
    /// c_d.
    pub origin_catalogue: u64,
    /// K_d.
    pub max_origin_list: u64,
    pub transported_distinct: u64,
    pub transported_seeds: u64,
    /// l_d, shared by B/C keyed lookups.
    pub profile_arity: u64,
    /// k_d for the B source-potential bound.
    pub noncurrent_constructions: u64,
    /// t_d for the B source-potential bound.
    pub current_closures: u64,
    pub traversal_active: bool,
    pub ordinary_active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AInputs {
    pub traversal_invocations: u64,
    pub traversal_catalogue_union: u64,
    pub ordinary_invocations: u64,
    pub ordinary_catalogue_union: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProtocolArmInput {
    pub definition_key: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolUseInput<'a> {
    Open,
    Closed {
        arms: &'a [ProtocolArmInput],
    },
    /// A source-only upper price, never a semantic closed-candidate population.
    Potential {
        owner: u64,
        arms: &'a [ProtocolArmInput],
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectInput {
    pub profile_arity: u64,
    pub arguments: u64,
    pub inherited_current: u64,
    pub max_product_width: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LookupInput {
    /// K: source construction-relation population.
    pub construction_relations: u64,
    /// T: rho-active helper count / recursive-authority population.
    pub recursive_authorities: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IndexInput {
    pub direct_edges: u64,
    pub candidate_edges: u64,
    pub open_edges: u64,
    pub cross_relations: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DInput<'a> {
    pub topology_owners: u64,
    /// Combined concrete direct/candidate edge source potential e.
    pub concrete_edges: u64,
    pub open_dependencies: u64,
    pub iterations: u64,
    pub sccs: u64,
    pub has_protocol_uses: bool,
    pub direct: &'a [DirectInput],
    pub lookup: LookupInput,
    pub prospective_uses: u64,
    pub index: IndexInput,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalInput {
    pub native_direct_edges: u64,
    pub native_candidate_edges: u64,
    pub v4_call_paths_and_traversals: u64,
    pub v4_candidate_slots: u64,
    pub v4_iteration_paths: u64,
    pub v4_construction_paths: u64,
    pub v4_sccs: u64,
    pub v4_scc_members: u64,
    pub v4_max_ordinary_candidates: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct V4ResidentFields {
    pub protocol_requirements: u64,
    pub definition_identities: u64,
    pub protocol_identities: u64,
    pub constructions: u64,
    pub calls: u64,
    pub iterations: u64,
    pub traversals: u64,
    pub values: u64,
    pub sccs: u64,
    pub captures: u64,
    pub candidate_slots: u64,
    pub scc_members: u64,
    pub index_entries: u64,
    pub structural_path_elements: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct ReservationInput<'a> {
    pub source: SourceInput,
    /// Exact intended forward definition order.
    pub definitions: &'a [DefinitionInput],
    pub a: AInputs,
    pub c_uses: &'a [ProtocolUseInput<'a>],
    pub d: DInput<'a>,
    pub terminal: TerminalInput,
    pub original_v4: Option<V4ResidentFields>,
    pub fresh_v4: V4ResidentFields,
    pub fixture_ordinals: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    pub returned: u64,
    pub peak: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedValue {
    pub name: ValueName,
    pub value: u64,
}

pub const MAX_VALUE_NAME_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ValueName {
    bytes: [u8; MAX_VALUE_NAME_BYTES],
    len: u8,
}

impl ValueName {
    fn from_display(value: impl fmt::Display) -> Self {
        struct Writer<'a> {
            bytes: &'a mut [u8; MAX_VALUE_NAME_BYTES],
            len: usize,
        }

        impl fmt::Write for Writer<'_> {
            fn write_str(&mut self, value: &str) -> fmt::Result {
                let end = self.len.checked_add(value.len()).ok_or(fmt::Error)?;
                if end > self.bytes.len() {
                    return Err(fmt::Error);
                }
                self.bytes[self.len..end].copy_from_slice(value.as_bytes());
                self.len = end;
                Ok(())
            }
        }

        let mut bytes = [0; MAX_VALUE_NAME_BYTES];
        let mut writer = Writer {
            bytes: &mut bytes,
            len: 0,
        };
        write!(&mut writer, "{value}").expect("internal value name exceeds fixed capacity");
        let len = writer.len;
        drop(writer);
        Self {
            bytes,
            len: len as u8,
        }
    }

    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..usize::from(self.len)])
            .expect("value names are formatted from UTF-8")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EvaluationDetail {
    Compact,
    Diagnostic,
}

impl EvaluationDetail {
    fn retains_diagnostics(self) -> bool {
        self == Self::Diagnostic
    }
}

#[derive(Clone, Copy, Debug)]
struct DefinitionIndexEntry {
    key: u64,
    position: usize,
}

struct DiagnosticValues {
    retain: bool,
    values: Vec<NamedValue>,
}

impl DiagnosticValues {
    fn new(retain: bool, capacity: usize) -> Result<Self, InputError> {
        let mut values = Vec::new();
        if retain {
            values
                .try_reserve_exact(capacity)
                .map_err(|_| InputError::AllocationInterrupted)?;
        }
        Ok(Self { retain, values })
    }

    fn into_values(self) -> Vec<NamedValue> {
        self.values
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefinitionHistoryValue {
    pub key: u64,
    pub structural_occurrences: u64,
    pub generation: u64,
    pub breadth: u64,
    pub raw_history: u64,
    pub retained_history: u64,
    pub reconstruction: u64,
    pub effective_max_origin_list: u64,
    pub path_projection: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AOrderEvaluation {
    pub history: Vec<DefinitionHistoryValue>,
    pub retained_total: u64,
    pub collision_entries: u64,
    pub raw_workspace: u64,
    pub final_workspace: u64,
    pub comparison_workspace: u64,
    pub native: Stage,
    pub wrapped: Stage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AFamilyEvaluation {
    pub forward: AOrderEvaluation,
    pub reverse: AOrderEvaluation,
    pub native_validator: Stage,
    pub wrapped_validator: Stage,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evaluation {
    // Test evidence must retain the actual selected formula, not a caller label.
    #[cfg(test)]
    profile: DerivationProfile,
    pub a_traversal: AFamilyEvaluation,
    pub a_ordinary: AFamilyEvaluation,
    /// Exact through C and T when the complete bound exceeds C.
    pub resident_base: u64,
    pub top_max: u64,
    pub interval: u64,
    values: Vec<NamedValue>,
}

impl Evaluation {
    /// Stable, complete comparison surface for the diagnostic Python oracle.
    /// Compact evaluations deliberately return an empty slice.
    pub fn named_values(&self) -> &[NamedValue] {
        &self.values
    }
}

#[cfg(test)]
fn write_json_string(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character.is_control() => {
                write!(output, "\\u{:04x}", u32::from(character))
                    .expect("writing to String cannot fail");
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

#[cfg(test)]
fn write_v4_json(output: &mut String, fields: V4ResidentFields) {
    write!(
        output,
        concat!(
            "{{\"protocol_requirements\":{},\"definition_identities\":{},",
            "\"protocol_identities\":{},\"constructions\":{},\"calls\":{},",
            "\"iterations\":{},\"traversals\":{},\"values\":{},\"sccs\":{},",
            "\"captures\":{},\"candidate_slots\":{},\"scc_members\":{},",
            "\"index_entries\":{},\"structural_path_elements\":{}}}"
        ),
        fields.protocol_requirements,
        fields.definition_identities,
        fields.protocol_identities,
        fields.constructions,
        fields.calls,
        fields.iterations,
        fields.traversals,
        fields.values,
        fields.sccs,
        fields.captures,
        fields.candidate_slots,
        fields.scc_members,
        fields.index_entries,
        fields.structural_path_elements,
    )
    .expect("writing to String cannot fail");
}

/// Dependency-free one-line JSON record containing raw inputs and every named
/// capped output. This is intended for test logs and the Python oracle only.
#[cfg(test)]
pub fn oracle_json(input: &ReservationInput<'_>, evaluation: &Evaluation) -> String {
    assert_eq!(evaluation.profile, DerivationProfile::Baseline);
    oracle_json_with_profile(
        input,
        evaluation,
        "loom.ei26.full-reservation-oracle.v2",
        None,
    )
}

/// Selected-profile diagnostic export. Baseline deliberately delegates to the
/// historical serializer so its schema and bytes remain unchanged.
#[cfg(test)]
pub fn oracle_json_selected(
    input: &ReservationInput<'_>,
    evaluation: &Evaluation,
    profile: DerivationProfile,
) -> String {
    assert_eq!(evaluation.profile, profile);
    match profile {
        DerivationProfile::Baseline => oracle_json(input, evaluation),
        DerivationProfile::EntryV1 => oracle_json_with_profile(
            input,
            evaluation,
            "loom.ei35.entry-reservation-oracle.v1",
            Some("entry_v1"),
        ),
    }
}

#[cfg(test)]
fn oracle_json_with_profile(
    input: &ReservationInput<'_>,
    evaluation: &Evaluation,
    schema: &str,
    selected_profile: Option<&str>,
) -> String {
    let mut output = String::new();
    let mode = match input.source.mode {
        SourceMode::Fixture => "fixture",
        SourceMode::Production => "production",
    };
    output.push_str("{\"schema\":");
    write_json_string(&mut output, schema);
    if let Some(profile) = selected_profile {
        output.push_str(",\"profile\":");
        write_json_string(&mut output, profile);
    }
    output.push_str(",\"input\":{");
    write!(
        output,
        concat!(
            "\"source\":{{\"mode\":\"{}\",\"source_records\":{},",
            "\"imports\":{},\"units\":{},\"required_definitions\":{},",
            "\"semantic_objects\":{},\"protocol_entries\":{},\"semantic_links\":{},",
            "\"user_parameters\":{},\"topology_constructions\":{},",
            "\"topology_capture_paths\":{},\"noncurrent_occurrence_paths\":{},",
            "\"occurrence_weighted_capture_paths\":{},\"projection_seed_nodes\":{},",
            "\"scan_max_depth\":{},",
            "\"transport\":{{\"selected\":{},\"definitions\":{},\"graph_nodes\":{},\"occurrences\":{},",
            "\"origins\":{},\"census_lets\":{},\"census_lambdas\":{},\"census_lambda_layers\":{},",
            "\"child_edges\":{},\"roots\":{},\"stages\":{},\"parameters\":{},",
            "\"references\":{},\"application_calls\":{},\"bindings\":{},\"binding_uses\":{},",
            "\"b12_kinds\":[{},{},{}],\"c4_checked_weights\":true,\"b12_retained_allowance\":{}}}}},\"definitions\":["
        ),
        mode,
        input.source.source_records,
        input.source.imports,
        input.source.units,
        input.source.required_definitions,
        input.source.semantic_objects,
        input.source.protocol_entries,
        input.source.semantic_links,
        input.source.user_parameters,
        input.source.topology_constructions,
        input.source.topology_capture_paths,
        input.source.noncurrent_occurrence_paths,
        input.source.occurrence_weighted_capture_paths,
        input.source.projection_seed_nodes,
        input.source.scan_max_depth,
        input.source.transport.selected,
        input.source.transport.definitions,
        input.source.transport.graph_nodes,
        input.source.transport.occurrences,
        input.source.transport.origins,
        input.source.transport.census_lets,
        input.source.transport.census_lambdas,
        input.source.transport.census_lambda_layers,
        input.source.transport.child_edges,
        input.source.transport.roots,
        input.source.transport.stages,
        input.source.transport.parameters,
        input.source.transport.references,
        input.source.transport.application_calls,
        input.source.transport.bindings,
        input.source.transport.binding_uses,
        input.source.transport.b12_kinds[0],
        input.source.transport.b12_kinds[1],
        input.source.transport.b12_kinds[2],
        b12_retained(input.source.transport).value(),
    )
    .expect("writing to String cannot fail");
    for (ordinal, definition) in input.definitions.iter().enumerate() {
        if ordinal != 0 {
            output.push(',');
        }
        write!(
            output,
            concat!(
                "{{\"key\":{},\"structural_occurrences\":{},\"fanouts\":{},",
                "\"amplifying_fanouts\":{},",
                "\"injections\":{},\"callable_leaf_max\":{},\"origin_catalogue\":{},",
                "\"max_origin_list\":{},\"transported_distinct\":{},\"transported_seeds\":{},\"profile_arity\":{},",
                "\"noncurrent_constructions\":{},\"current_closures\":{},",
                "\"traversal_active\":{},\"ordinary_active\":{}}}"
            ),
            definition.key,
            definition.structural_occurrences,
            definition.fanouts,
            definition.amplifying_fanouts,
            definition.injections,
            definition.callable_leaf_max,
            definition.origin_catalogue,
            definition.max_origin_list,
            definition.transported_distinct,
            definition.transported_seeds,
            definition.profile_arity,
            definition.noncurrent_constructions,
            definition.current_closures,
            definition.traversal_active,
            definition.ordinary_active,
        )
        .expect("writing to String cannot fail");
    }
    write!(
        output,
        concat!(
            "],\"a\":{{\"traversal_invocations\":{},\"traversal_catalogue_union\":{},",
            "\"ordinary_invocations\":{},\"ordinary_catalogue_union\":{}}},",
            "\"c_uses\":["
        ),
        input.a.traversal_invocations,
        input.a.traversal_catalogue_union,
        input.a.ordinary_invocations,
        input.a.ordinary_catalogue_union,
    )
    .expect("writing to String cannot fail");
    for (use_ordinal, use_input) in input.c_uses.iter().enumerate() {
        if use_ordinal != 0 {
            output.push(',');
        }
        match use_input {
            ProtocolUseInput::Open => output.push_str("{\"kind\":\"open\"}"),
            ProtocolUseInput::Closed { arms } | ProtocolUseInput::Potential { arms, .. } => {
                if let ProtocolUseInput::Potential { owner, .. } = use_input {
                    write!(
                        output,
                        "{{\"kind\":\"potential\",\"owner\":{owner},\"arms\":["
                    )
                    .expect("writing to String cannot fail");
                } else {
                    output.push_str("{\"kind\":\"closed\",\"arms\":[");
                }
                for (arm_ordinal, arm) in arms.iter().enumerate() {
                    if arm_ordinal != 0 {
                        output.push(',');
                    }
                    write!(output, "{{\"definition_key\":{}}}", arm.definition_key)
                        .expect("writing to String cannot fail");
                }
                output.push_str("]}");
            }
        }
    }
    output.push_str("],\"d\":{");
    write!(
        output,
        concat!(
            "\"topology_owners\":{},\"concrete_edges\":{},\"open_dependencies\":{},",
            "\"iterations\":{},\"sccs\":{},\"has_protocol_uses\":{},\"direct\":["
        ),
        input.d.topology_owners,
        input.d.concrete_edges,
        input.d.open_dependencies,
        input.d.iterations,
        input.d.sccs,
        input.d.has_protocol_uses,
    )
    .expect("writing to String cannot fail");
    for (ordinal, direct) in input.d.direct.iter().enumerate() {
        if ordinal != 0 {
            output.push(',');
        }
        write!(
            output,
            concat!(
                "{{\"profile_arity\":{},\"arguments\":{},\"inherited_current\":{},",
                "\"max_product_width\":{}}}"
            ),
            direct.profile_arity,
            direct.arguments,
            direct.inherited_current,
            direct.max_product_width,
        )
        .expect("writing to String cannot fail");
    }
    write!(
        output,
        concat!(
            "],\"lookup\":{{\"construction_relations\":{},",
            "\"recursive_authorities\":{}}},\"prospective_uses\":{},",
            "\"index\":{{\"direct_edges\":{},\"candidate_edges\":{},",
            "\"open_edges\":{},\"cross_relations\":{}}}}},\"terminal\":{{",
            "\"native_direct_edges\":{},\"native_candidate_edges\":{},",
            "\"v4_call_paths_and_traversals\":{},\"v4_candidate_slots\":{},",
            "\"v4_iteration_paths\":{},\"v4_construction_paths\":{},",
            "\"v4_sccs\":{},\"v4_scc_members\":{},",
            "\"v4_max_ordinary_candidates\":{}}},\"original_v4\":"
        ),
        input.d.lookup.construction_relations,
        input.d.lookup.recursive_authorities,
        input.d.prospective_uses,
        input.d.index.direct_edges,
        input.d.index.candidate_edges,
        input.d.index.open_edges,
        input.d.index.cross_relations,
        input.terminal.native_direct_edges,
        input.terminal.native_candidate_edges,
        input.terminal.v4_call_paths_and_traversals,
        input.terminal.v4_candidate_slots,
        input.terminal.v4_iteration_paths,
        input.terminal.v4_construction_paths,
        input.terminal.v4_sccs,
        input.terminal.v4_scc_members,
        input.terminal.v4_max_ordinary_candidates,
    )
    .expect("writing to String cannot fail");
    match input.original_v4 {
        Some(fields) => write_v4_json(&mut output, fields),
        None => output.push_str("null"),
    }
    output.push_str(",\"fresh_v4\":");
    write_v4_json(&mut output, input.fresh_v4);
    write!(
        output,
        ",\"fixture_ordinals\":{}}},\"output\":[",
        input.fixture_ordinals
    )
    .expect("writing to String cannot fail");
    for (ordinal, named) in evaluation.named_values().iter().enumerate() {
        if ordinal != 0 {
            output.push(',');
        }
        output.push_str("{\"name\":");
        write_json_string(&mut output, named.name.as_str());
        write!(output, ",\"value\":{}}}", named.value).expect("writing to String cannot fail");
    }
    output.push_str("]}");
    output
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputError {
    InvalidPotential(&'static str),
    DuplicateDefinitionKey(u64),
    MissingDefinitionKey(u64),
    ActiveDefinitionHasZeroLeafBound(u64),
    OriginListExceedsCatalogue(u64),
    AmplifyingFanoutsExceedExtent(u64),
    LengthDoesNotFitU64,
    ResourceBoundOverflow(&'static str),
    AllocationInterrupted,
}

impl fmt::Display for InputError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPotential(reason) => write!(formatter, "invalid potential: {reason}"),
            Self::DuplicateDefinitionKey(key) => {
                write!(formatter, "duplicate definition key {key}")
            }
            Self::MissingDefinitionKey(key) => write!(formatter, "missing definition key {key}"),
            Self::ActiveDefinitionHasZeroLeafBound(key) => {
                write!(formatter, "active definition {key} has Q_d=0")
            }
            Self::OriginListExceedsCatalogue(key) => {
                write!(formatter, "definition {key} has K_d>c_d")
            }
            Self::AmplifyingFanoutsExceedExtent(key) => {
                write!(
                    formatter,
                    "definition {key} has amplifying fanouts greater than F_d"
                )
            }
            Self::LengthDoesNotFitU64 => write!(formatter, "slice length does not fit u64"),
            Self::ResourceBoundOverflow(name) => {
                write!(formatter, "{name} resource bound exceeds u64")
            }
            Self::AllocationInterrupted => write!(formatter, "evaluator allocation interrupted"),
        }
    }
}

impl std::error::Error for InputError {}

fn cp(value: u64) -> Cap {
    Cap::new(value)
}

fn sum(values: &[Cap]) -> Cap {
    values.iter().copied().fold(cp(0), Cap::add)
}

fn maximum(values: &[Cap]) -> Cap {
    values.iter().copied().fold(cp(0), Cap::max)
}

fn times(factor: u64, value: Cap) -> Cap {
    cp(factor).mul(value)
}

fn slice_len<T>(slice: &[T]) -> Result<u64, InputError> {
    u64::try_from(slice.len()).map_err(|_| InputError::LengthDoesNotFitU64)
}

fn checked_add_bound(left: u64, right: u64, name: &'static str) -> Result<u64, InputError> {
    left.checked_add(right)
        .ok_or(InputError::ResourceBoundOverflow(name))
}

fn checked_mul_bound(left: u64, right: u64, name: &'static str) -> Result<u64, InputError> {
    left.checked_mul(right)
        .ok_or(InputError::ResourceBoundOverflow(name))
}

fn shape_counts(input: &ReservationInput<'_>) -> Result<(u64, u64, u64, u64), InputError> {
    let definitions = slice_len(input.definitions)?;
    let uses = slice_len(input.c_uses)?;
    let direct = slice_len(input.d.direct)?;
    let mut arms = 0_u64;
    for use_input in input.c_uses {
        if let ProtocolUseInput::Closed { arms: use_arms }
        | ProtocolUseInput::Potential { arms: use_arms, .. } = use_input
        {
            arms = checked_add_bound(arms, slice_len(use_arms)?, "arm count")?;
        }
    }
    Ok((definitions, uses, arms, direct))
}

/// Exact count of fixed-size `NamedValue` entries returned by this evaluator.
pub fn named_value_count(input: &ReservationInput<'_>) -> Result<u64, InputError> {
    let (definitions, uses, arms, direct) = shape_counts(input)?;
    let mut count = 128_u64;
    count = checked_add_bound(
        count,
        checked_mul_bound(34, definitions, "named value count")?,
        "named value count",
    )?;
    count = checked_add_bound(
        count,
        checked_mul_bound(4, uses, "named value count")?,
        "named value count",
    )?;
    count = checked_add_bound(
        count,
        checked_mul_bound(4, arms, "named value count")?,
        "named value count",
    )?;
    checked_add_bound(
        count,
        checked_mul_bound(3, direct, "named value count")?,
        "named value count",
    )
}

fn ceil_log2(value: u64) -> u64 {
    if value <= 1 {
        0
    } else {
        u64::BITS as u64 - u64::from((value - 1).leading_zeros())
    }
}

/// Conservative scalar-step bound for `sort_index_by_key`. Heap construction
/// and extraction make fewer than 2n sift calls; each descends at most
/// ceil(log2(n))+1 levels. A level performs at most two key comparisons plus
/// fixed index/swap work. `key_words` bounds the scalar fields inspected by a
/// worst-case key comparison (1 for definition keys, 4 for catalogue keys).
pub(super) fn index_sort_work_bound(len: usize, key_words: usize) -> Option<usize> {
    let levels = if len <= 1 {
        1
    } else {
        (usize::BITS as usize - (len - 1).leading_zeros() as usize).checked_add(1)?
    };
    let per_level = key_words.max(1).checked_mul(16)?.checked_add(16)?;
    len.checked_mul(levels)?.checked_mul(per_level)
}

/// Explicit allocation-free ascending heapsort used by both evaluator and
/// catalogue indexes. The caller precharges `index_sort_work_bound` before the
/// first comparison.
pub(super) fn sort_index_by_key<T, K: Ord>(items: &mut [T], key: impl Fn(&T) -> K) {
    fn sift<T, K: Ord>(items: &mut [T], mut root: usize, end: usize, key: &impl Fn(&T) -> K) {
        loop {
            let Some(mut child) = root.checked_mul(2).and_then(|value| value.checked_add(1)) else {
                return;
            };
            if child >= end {
                return;
            }
            if child + 1 < end && key(&items[child]) < key(&items[child + 1]) {
                child += 1;
            }
            if key(&items[root]) >= key(&items[child]) {
                return;
            }
            items.swap(root, child);
            root = child;
        }
    }

    for root in (0..items.len() / 2).rev() {
        sift(items, root, items.len(), &key);
    }
    for end in (1..items.len()).rev() {
        items.swap(0, end);
        sift(items, 0, end, &key);
    }
}

/// Work used only to obtain the compact scratch/evaluation bounds. It covers
/// both shape-count passes before evaluator allocation; the evaluation bound
/// below separately covers index construction, validation and keyed queries.
pub fn bound_query_work(input: &ReservationInput<'_>) -> Result<u64, InputError> {
    // This bound authorizes later shape-count scans, so obtaining it may only
    // use constant-time stored slice lengths.
    let uses = slice_len(input.c_uses)?;
    checked_add_bound(
        32,
        checked_mul_bound(8, uses, "bound query work")?,
        "bound query work",
    )
}

/// Conservative Operation count for `evaluate`, available before evaluation.
///
/// It covers checked scalar-index construction, logarithmic keyed lookups,
/// four A history/order folds, and eight capped pow2 invocations per
/// definition. Each pow loop is bounded by 64 iterations although the present
/// C/M thresholds stop after at most 24/20. Diagnostic name formatting is a
/// separate test-only invocation outside the protected acquisition scope.
pub fn evaluation_work_bound(input: &ReservationInput<'_>) -> Result<u64, InputError> {
    let (definitions, uses, arms, direct) = shape_counts(input)?;
    let lookup_depth = checked_add_bound(ceil_log2(definitions), 1, "evaluation work")?;
    let index_work = u64::try_from(
        index_sort_work_bound(input.definitions.len(), 1)
            .ok_or(InputError::ResourceBoundOverflow("evaluation work"))?,
    )
    .map_err(|_| InputError::ResourceBoundOverflow("evaluation work"))?;
    let keyed_lookups = checked_mul_bound(arms, lookup_depth, "evaluation work")?;
    let pow_iterations = checked_mul_bound(512, definitions, "evaluation work")?;
    let definition_work = checked_mul_bound(256, definitions, "evaluation work")?;
    let use_work = checked_mul_bound(128, uses, "evaluation work")?;
    let arm_work = checked_mul_bound(128, arms, "evaluation work")?;
    let direct_work = checked_mul_bound(128, direct, "evaluation work")?;
    // Potential: cache lifetime (16D), owner lookup/header (64u), complete
    // repeated H comparison and new arm validation/cost (64a_occ). Charging
    // a_occ rather than h is conservative; no cached-work savings is claimed.
    let cache_work = checked_mul_bound(
        16,
        if uses == 0 { 0 } else { definitions },
        "potential cache",
    )?;
    let potential_uses = checked_mul_bound(
        checked_add_bound(64, lookup_depth, "potential lookup")?,
        uses,
        "potential uses",
    )?;
    let potential_arms = checked_mul_bound(64, arms, "potential arms")?;
    let terms = [
        4_096,
        index_work,
        keyed_lookups,
        pow_iterations,
        definition_work,
        use_work,
        arm_work,
        direct_work,
        cache_work,
        potential_uses,
        potential_arms,
    ];
    terms.into_iter().try_fold(0_u64, |total, term| {
        checked_add_bound(total, term, "evaluation work")
    })
}

pub fn selected_evaluation_work_bound(
    input: &ReservationInput<'_>,
    profile: DerivationProfile,
) -> Result<u64, InputError> {
    // C2 prefix/dense H, unchanged K, four workspace insertions and scalar plumbing.
    let baseline = checked_add_bound(evaluation_work_bound(input)?, 256, "C2/N1 evaluation work")?;
    // C4 Slice 3's constant-size capped terms, one unit per capped call (cp,
    // add, max) or stage construction: Delta 3 (two cp, one add); I1 1; A raw
    // workspace 1 in each of four orders 4; B 1; the BB index stage 7 (four
    // cp, one max, one add: six capped calls, plus its stage construction);
    // its frozen fold iteration 7; ScanTotals 2 (one cp, one add).
    let baseline = checked_add_bound(baseline, 25, "C4 Slice 3 evaluation work")?;
    match profile {
        DerivationProfile::Baseline => Ok(baseline),
        DerivationProfile::EntryV1 => {
            // Scalar branch selection and the added constant-size capped
            // entry/prefix expressions. No new loops or heap populations.
            checked_add_bound(baseline, 512, "EntryV1 evaluation work")
        }
    }
}

/// Requested heap payload bytes owned by compact `evaluate` and its returned
/// value. Compact mode retains only the checked scalar definition index; names
/// and per-definition history rows belong to the separate diagnostic route.
pub fn scratch_bytes_bound(input: &ReservationInput<'_>) -> Result<u64, InputError> {
    let (definitions, uses, _, _) = shape_counts(input)?;
    let index_size = u64::try_from(std::mem::size_of::<DefinitionIndexEntry>())
        .map_err(|_| InputError::LengthDoesNotFitU64)?;
    let cache_size = u64::try_from(std::mem::size_of::<Option<PotentialCost<'_>>>())
        .map_err(|_| InputError::LengthDoesNotFitU64)?;
    checked_add_bound(
        checked_mul_bound(definitions, index_size, "scratch bytes")?,
        checked_mul_bound(
            if uses == 0 { 0 } else { definitions },
            cache_size,
            "potential cache bytes",
        )?,
        "scratch bytes",
    )
}

#[cfg(test)]
fn diagnostic_scratch_bytes_bound(input: &ReservationInput<'_>) -> Result<u64, InputError> {
    let (definitions, _, _, _) = shape_counts(input)?;
    let named = named_value_count(input)?;
    let history_entries = checked_mul_bound(4, definitions, "scratch bytes")?;
    let history_size = u64::try_from(std::mem::size_of::<DefinitionHistoryValue>())
        .map_err(|_| InputError::LengthDoesNotFitU64)?;
    let named_size = u64::try_from(std::mem::size_of::<NamedValue>())
        .map_err(|_| InputError::LengthDoesNotFitU64)?;
    checked_add_bound(
        scratch_bytes_bound(input)?,
        checked_add_bound(
            checked_mul_bound(history_entries, history_size, "scratch bytes")?,
            checked_mul_bound(named, named_size, "scratch bytes")?,
            "scratch bytes",
        )?,
        "scratch bytes",
    )
}

fn push(values: &mut DiagnosticValues, name: impl fmt::Display, value: Cap) {
    if !values.retain {
        return;
    }
    values.values.push(NamedValue {
        name: ValueName::from_display(name),
        value: value.value(),
    });
}

fn push_raw(values: &mut DiagnosticValues, name: impl fmt::Display, value: u64) {
    if !values.retain {
        return;
    }
    values.values.push(NamedValue {
        name: ValueName::from_display(name),
        value,
    });
}

fn push_stage(values: &mut DiagnosticValues, name: &str, stage: Stage) {
    push_raw(values, format_args!("{name}.returned"), stage.returned);
    push_raw(values, format_args!("{name}.peak"), stage.peak);
}

fn stage(returned: Cap, peak: Cap) -> Stage {
    Stage {
        returned: returned.value(),
        peak: peak.value(),
    }
}

fn definition_index(
    definitions: &[DefinitionInput],
) -> Result<Vec<DefinitionIndexEntry>, InputError> {
    let mut index = Vec::new();
    index
        .try_reserve_exact(definitions.len())
        .map_err(|_| InputError::AllocationInterrupted)?;
    index.extend(
        definitions
            .iter()
            .enumerate()
            .map(|(position, definition)| DefinitionIndexEntry {
                key: definition.key,
                position,
            }),
    );
    sort_index_by_key(&mut index, |entry| entry.key);
    if let Some(pair) = index.windows(2).find(|pair| pair[0].key == pair[1].key) {
        return Err(InputError::DuplicateDefinitionKey(pair[0].key));
    }
    for definition in definitions {
        if (definition.traversal_active || definition.ordinary_active)
            && definition.callable_leaf_max == 0
        {
            return Err(InputError::ActiveDefinitionHasZeroLeafBound(definition.key));
        }
        if definition.max_origin_list > definition.origin_catalogue {
            return Err(InputError::OriginListExceedsCatalogue(definition.key));
        }
        if definition.amplifying_fanouts > definition.fanouts {
            return Err(InputError::AmplifyingFanoutsExceedExtent(definition.key));
        }
    }
    Ok(index)
}

fn find_definition<'a>(
    definitions: &'a [DefinitionInput],
    index: &[DefinitionIndexEntry],
    key: u64,
) -> Result<&'a DefinitionInput, InputError> {
    let position = index
        .binary_search_by_key(&key, |entry| entry.key)
        .ok()
        .and_then(|found| index.get(found))
        .map(|entry| entry.position)
        .ok_or(InputError::MissingDefinitionKey(key))?;
    definitions
        .get(position)
        .filter(|definition| definition.key == key)
        .ok_or(InputError::MissingDefinitionKey(key))
}

fn definition_requirement_count(definition: &DefinitionInput) -> Cap {
    cp(1).add(cp(definition.noncurrent_constructions)).add(
        cp(2)
            .mul(cp(definition.current_closures))
            .mul(cp(definition.noncurrent_constructions)),
    )
}

#[derive(Clone, Copy)]
struct PotentialCost<'a> {
    arms: &'a [ProtocolArmInput],
    returned: Cap,
    extra: Cap,
    contributors: Cap,
    arity: Cap,
}

fn potential_cost<'a>(
    definitions: &[DefinitionInput],
    index: &[DefinitionIndexEntry],
    arms: &'a [ProtocolArmInput],
) -> Result<PotentialCost<'a>, InputError> {
    let (mut sum_arms, mut contributors, mut arity, mut max_z) = (cp(0), cp(0), cp(0), cp(0));
    let mut previous = None;
    for arm in arms {
        if previous.is_some_and(|key| key >= arm.definition_key) {
            return Err(InputError::InvalidPotential("non-increasing helper keys"));
        }
        previous = Some(arm.definition_key);
        let definition = find_definition(definitions, index, arm.definition_key)?;
        let z = definition_requirement_count(definition);
        let l = cp(definition.profile_arity);
        sum_arms = sum_arms.add(cp(5).add(l).add(times(3, z)).max(cp(7).add(times(7, z))));
        contributors = contributors.add(z);
        arity = arity.add(l);
        max_z = max_z.max(z);
    }
    let count = cp(slice_len(arms)?);
    // Empty H deliberately retains the conservative 9/1 price. It does not
    // install an empty Closed result in A, C or any semantic owner.
    Ok(PotentialCost {
        arms,
        returned: cp(4).max(
            cp(5).add(times(2, sum_arms)).add(
                cp(2)
                    .add(arity)
                    .add(count)
                    .max(cp(4).add(times(4, contributors))),
            ),
        ),
        extra: cp(1).max(cp(1).add(times(3, count)).add(times(2, max_z))),
        contributors,
        arity,
    })
}

#[derive(Clone, Copy)]
enum AMode {
    Traversal,
    Ordinary,
}

impl AMode {
    fn active(self, definition: &DefinitionInput) -> bool {
        match self {
            Self::Traversal => definition.traversal_active,
            Self::Ordinary => definition.ordinary_active,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Traversal => "traversal",
            Self::Ordinary => "ordinary",
        }
    }

    fn ordinary_flag(self) -> u64 {
        match self {
            Self::Traversal => 0,
            Self::Ordinary => 1,
        }
    }
}

/// Checked resident upper allowance M4 + two weight arrays, retained even
/// though the actual census is released at the post-A boundary.
fn b12_retained(x: TransportInput) -> Cap {
    let arrays = if x.b12_kinds != [0; 3] {
        times(5, cp(x.definitions)).add(cp(1))
    } else {
        cp(0)
    };
    if x.selected {
        arrays.add(cp(x.application_calls)).add(cp(x.binding_uses))
    } else {
        arrays
    }
}

fn transport_workspace(x: TransportInput) -> (Cap, Cap) {
    // The reused bound-root map exists before the dense-selection return.
    // Empty raw modules have no such entries and keep zero logical allocation.
    let prefix = cp(x.roots);
    if !x.selected {
        return (prefix, cp(0));
    }
    // C2 deletes the old Curry-parent map (one graph_nodes term). The new
    // census and three definition tables coexist with the remaining checker.
    // Byte buffers, map fields/descriptors and borrowed views are not records.
    let checker = times(4, cp(x.graph_nodes))
        .add(cp(x.child_edges))
        .add(cp(1))
        .add(prefix)
        .add(cp(x.origins))
        .add(cp(x.census_lets))
        .add(cp(x.census_lambdas))
        .add(cp(x.census_lambda_layers))
        .add(times(3, cp(x.definitions)))
        .add(cp(x.stages))
        .add(cp(x.parameters))
        .add(times(2, cp(x.references)))
        .add(times(3, cp(x.application_calls)))
        .add(times(4, cp(x.bindings)))
        .add(times(3, cp(x.binding_uses)));
    let retained = cp(x.references)
        .add(times(2, cp(x.application_calls)))
        .add(times(2, cp(x.bindings)))
        .add(cp(x.binding_uses));
    (checker, retained)
}

#[allow(clippy::too_many_arguments)]
fn evaluate_a_order(
    definitions: &[DefinitionInput],
    mode: AMode,
    reverse: bool,
    invocations: u64,
    catalogue_union: u64,
    projection_seed_nodes: u64,
    transport: (Cap, Cap),
    scan_window: Cap,
    detail: EvaluationDetail,
) -> Result<AOrderEvaluation, InputError> {
    let mut history_rows = Vec::new();
    if detail.retains_diagnostics() {
        history_rows
            .try_reserve_exact(definitions.len())
            .map_err(|_| InputError::AllocationInterrupted)?;
    }
    let mut prior_at_m = cp(0);
    let mut per_definition_max = cp(0);
    let m = cp(M);

    let mut visit = |definition: &DefinitionInput| -> Result<(), InputError> {
        let active = mode.active(definition);
        let (generation, breadth, raw_history, retained, reconstruction_bound, effective_k, path) =
            if active {
                if definition.callable_leaf_max == 0 {
                    return Err(InputError::ActiveDefinitionHasZeroLeafBound(definition.key));
                }
                let generation = cp(definition.callable_leaf_max)
                    .mul(cp(definition.injections).add(cp(1)))
                    .mul(Cap::pow2(definition.amplifying_fanouts));
                let breadth = generation.mul(cp(definition.origin_catalogue));
                let raw_history = cp(definition.structural_occurrences)
                    .mul(breadth)
                    .mul(breadth.add(cp(1)).add(times(2, generation)));
                let retained_value = history(
                    definition.structural_occurrences,
                    definition.callable_leaf_max,
                    definition.injections,
                    definition.amplifying_fanouts,
                    definition.origin_catalogue,
                );
                let retained = cp(retained_value);
                let reconstruction_bound = reconstruction(
                    prior_at_m.value(),
                    retained_value,
                    definition.max_origin_list,
                )
                .expect("history() always returns h <= M");
                let path = cp(2)
                    .mul(cp(definition.structural_occurrences))
                    .add(cp(5))
                    .mul(generation);
                (
                    generation,
                    breadth,
                    raw_history,
                    retained,
                    reconstruction_bound,
                    cp(definition.max_origin_list),
                    path,
                )
            } else {
                (cp(0), cp(0), cp(0), cp(0), cp(0), cp(0), cp(0))
            };

        // R above uses OLD prior_at_m. Fold the row maximum before updating
        // prior, so compact and diagnostic routes share the exact arithmetic.
        let candidate = times(5, cp(definition.structural_occurrences))
            .add(retained)
            .add(times(2, reconstruction_bound))
            .add(effective_k)
            .add(path)
            .add(cp(13));
        per_definition_max = per_definition_max.max(candidate);
        if detail.retains_diagnostics() {
            history_rows.push(DefinitionHistoryValue {
                key: definition.key,
                structural_occurrences: definition.structural_occurrences,
                generation: generation.value(),
                breadth: breadth.value(),
                raw_history: raw_history.value(),
                retained_history: retained.value(),
                reconstruction: reconstruction_bound.value(),
                effective_max_origin_list: effective_k.value(),
                path_projection: path.value(),
            });
        }
        prior_at_m = prior_at_m.add(retained).min(m);
        Ok(())
    };

    if reverse {
        for definition in definitions.iter().rev() {
            visit(definition)?;
        }
    } else {
        for definition in definitions {
            visit(definition)?;
        }
    }

    let total_nodes = definitions.iter().fold(cp(0), |total, definition| {
        total.add(cp(definition.structural_occurrences))
    });
    let definition_count = cp(slice_len(definitions)?);
    let retained_total = prior_at_m;
    let returned = cp(2)
        .add(cp(invocations))
        .add(cp(2 + mode.ordinary_flag()).mul(retained_total));
    let collision_entries = cp(catalogue_union)
        .add(times(2, retained_total))
        .add(cp(invocations))
        .add(cp(1));

    // New projection seeds keep scalar scaffold. Each structural fanout can
    // at most double a tree; count all fanouts here, not only origin-amplifying
    // ones. Added fanout/injection constructors are covered by 2N+1. The
    // live bound includes two state trees per occurrence, six transfer/copy
    // temporaries and four seed-materialization/conversion workspaces. It is
    // zero for profiles that do not consume the projection handoff.
    let projection_workspace = if projection_seed_nodes == 0 {
        cp(0)
    } else {
        definitions
            .iter()
            .filter(|d| mode.active(d))
            .fold(cp(0), |peak, d| {
                let n = cp(d.structural_occurrences);
                let seed = cp(projection_seed_nodes);
                let tree = seed
                    .add(times(2, n))
                    .add(cp(1))
                    .mul(cp(d.injections).add(cp(1)))
                    .mul(Cap::pow2(d.fanouts));
                peak.max(times(2, n).add(cp(6)).mul(tree).add(times(4, seed)))
            })
    };
    // C4 Slice 3: the source scanner's window coexists with the per-owner path
    // map and replay state; the removed global map is not booked as relief.
    let raw_workspace_old = times(4, total_nodes)
        .add(definition_count)
        .add(cp(2))
        .add(per_definition_max)
        .add(projection_workspace)
        .add(scan_window);
    let (checker, checked_maps) = transport;
    // The checker dies before raw replay, but its returned maps coexist with
    // all raw workspace, including when every replay body is inactive.
    let raw_workspace = checker.max(checked_maps.add(raw_workspace_old));
    let final_workspace = total_nodes
        .add(times(4, retained_total))
        .add(cp(invocations))
        .add(cp(12));
    let native_peak =
        cp(1)
            .add(collision_entries)
            .add(maximum(&[raw_workspace, final_workspace, returned]));
    let comparison_workspace = times(2, retained_total).max(retained_total.add(cp(5)));
    let wrapped_peak = native_peak.max(returned.add(comparison_workspace));

    Ok(AOrderEvaluation {
        history: history_rows,
        retained_total: retained_total.value(),
        collision_entries: collision_entries.value(),
        raw_workspace: raw_workspace.value(),
        final_workspace: final_workspace.value(),
        comparison_workspace: comparison_workspace.value(),
        native: stage(returned, native_peak),
        wrapped: stage(returned, wrapped_peak),
    })
}

#[allow(clippy::too_many_arguments)]
fn evaluate_a_family(
    definitions: &[DefinitionInput],
    mode: AMode,
    invocations: u64,
    catalogue_union: u64,
    projection_seed_nodes: u64,
    transport: (Cap, Cap),
    scan_window: Cap,
    detail: EvaluationDetail,
) -> Result<AFamilyEvaluation, InputError> {
    let forward = evaluate_a_order(
        definitions,
        mode,
        false,
        invocations,
        catalogue_union,
        projection_seed_nodes,
        transport,
        scan_window,
        detail,
    )?;
    let reverse = evaluate_a_order(
        definitions,
        mode,
        true,
        invocations,
        catalogue_union,
        projection_seed_nodes,
        transport,
        scan_window,
        detail,
    )?;
    let reverse_tail = cp(reverse.native.returned).add(times(2, cp(invocations)));
    let native_validator = stage(cp(0), cp(reverse.native.peak).max(reverse_tail));
    let wrapped_validator = stage(cp(0), cp(reverse.wrapped.peak).max(reverse_tail));
    Ok(AFamilyEvaluation {
        forward,
        reverse,
        native_validator,
        wrapped_validator,
    })
}

fn push_a_order(values: &mut DiagnosticValues, mode: AMode, order: &str, a: &AOrderEvaluation) {
    if !values.retain {
        return;
    }
    let mode_name = mode.name();
    push_raw(
        values,
        format_args!("a.{mode_name}.{order}.j"),
        a.retained_total,
    );
    push_raw(
        values,
        format_args!("a.{mode_name}.{order}.Z"),
        a.collision_entries,
    );
    push_raw(
        values,
        format_args!("a.{mode_name}.{order}.W_raw"),
        a.raw_workspace,
    );
    push_raw(
        values,
        format_args!("a.{mode_name}.{order}.W_final"),
        a.final_workspace,
    );
    push_raw(
        values,
        format_args!("a.{mode_name}.{order}.v"),
        a.comparison_workspace,
    );
    let native_name = ValueName::from_display(format_args!("a.{mode_name}.{order}.native"));
    let wrapped_name = ValueName::from_display(format_args!("a.{mode_name}.{order}.wrapped"));
    push_stage(values, native_name.as_str(), a.native);
    push_stage(values, wrapped_name.as_str(), a.wrapped);
    for (ordinal, row) in a.history.iter().enumerate() {
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].key"),
            row.key,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].G"),
            row.generation,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].B"),
            row.breadth,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].H"),
            row.raw_history,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].h"),
            row.retained_history,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].R"),
            row.reconstruction,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].K"),
            row.effective_max_origin_list,
        );
        push_raw(
            values,
            format_args!("a.{mode_name}.{order}.definition[{ordinal}].L"),
            row.path_projection,
        );
    }
}

fn v4_resident(fields: V4ResidentFields) -> Cap {
    sum(&[
        cp(2),
        cp(fields.protocol_requirements),
        cp(fields.definition_identities),
        cp(fields.protocol_identities),
        cp(fields.constructions),
        cp(fields.calls),
        cp(fields.iterations),
        times(2, cp(fields.traversals)),
        cp(fields.values),
        cp(fields.sccs),
        cp(fields.captures),
        cp(fields.candidate_slots),
        cp(fields.scc_members),
        cp(fields.index_entries),
        cp(fields.structural_path_elements),
    ])
}

/// Evaluate every EI22 family and the complete six-term outer maximum.
pub fn evaluate(input: &ReservationInput<'_>) -> Result<Evaluation, InputError> {
    evaluate_selected(input, DerivationProfile::Baseline)
}

pub fn evaluate_selected(
    input: &ReservationInput<'_>,
    profile: DerivationProfile,
) -> Result<Evaluation, InputError> {
    evaluate_selected_with_detail(input, profile, EvaluationDetail::Compact)
}

#[cfg(test)]
pub(super) fn evaluate_selected_diagnostic(
    input: &ReservationInput<'_>,
    profile: DerivationProfile,
) -> Result<Evaluation, InputError> {
    evaluate_selected_with_detail(input, profile, EvaluationDetail::Diagnostic)
}

#[cfg(test)]
pub(super) fn diagnostic_for_evaluation(
    input: &ReservationInput<'_>,
    profile: DerivationProfile,
    compact: &Evaluation,
) -> Result<Evaluation, InputError> {
    assert_eq!(compact.profile, profile);
    let diagnostic = evaluate_selected_diagnostic(input, profile)?;
    assert_eq!(compact.interval, diagnostic.interval);
    Ok(diagnostic)
}

fn evaluate_selected_with_detail(
    input: &ReservationInput<'_>,
    profile: DerivationProfile,
    detail: EvaluationDetail,
) -> Result<Evaluation, InputError> {
    let definition_index = definition_index(input.definitions)?;
    let cache_len = if input.c_uses.is_empty() {
        0
    } else {
        input.definitions.len()
    };
    let mut potential_cache: Vec<Option<PotentialCost<'_>>> = Vec::new();
    potential_cache
        .try_reserve_exact(cache_len)
        .map_err(|_| InputError::AllocationInterrupted)?;
    potential_cache.resize(cache_len, None);
    let named_capacity = if detail.retains_diagnostics() {
        usize::try_from(named_value_count(input)?).map_err(|_| InputError::LengthDoesNotFitU64)?
    } else {
        0
    };
    let mut values = DiagnosticValues::new(detail.retains_diagnostics(), named_capacity)?;
    let definition_count = cp(slice_len(input.definitions)?);
    let entry = profile == DerivationProfile::EntryV1;
    let entry_owners = if entry { definition_count } else { cp(0) };
    let entry_aggregate = if entry { cp(1) } else { cp(0) };
    // Local whole-result traversal bounds all successful and rejecting
    // prefixes. Owner-level lookup/usage workspaces coexist with it.
    let entry_workspace = if entry {
        let n = cp(input.source.semantic_objects);
        let l = cp(input.source.semantic_links);
        cp(4)
            .add(times(4, n.mul(n)))
            .add(n.mul(l))
            .add(times(3, definition_count))
            .add(n)
            .add(l)
            .add(cp(12))
    } else {
        cp(0)
    };
    // B0 owns seven records; Entry Pi/K/three producers add five. The
    // eligibility aggregate is separate. Registry specifications own their
    // own arrays and remain live through the selected native replay.
    let profile_records = if entry { cp(12) } else { cp(7) };
    let profile_with_eligibility = profile_records.add(cp(1));
    let profile_sort = if entry { cp(3) } else { cp(0) };
    let profile_peak = profile_with_eligibility.add(profile_sort);
    let spec_records = if entry { cp(10) } else { cp(6) };
    let pre_profile_spec = profile_records.add(spec_records);
    let native_validator_residue = spec_records.add(cp(1));
    let total_nodes = input.definitions.iter().fold(cp(0), |total, definition| {
        total.add(cp(definition.structural_occurrences))
    });
    // C4 Slice 3: the source scanner's live window in every I1, A and B stage
    // and validator where a scan runs (D-C4-S3-8(a)).
    let scan_window = cp(input.source.scan_max_depth).add(cp(2));

    // Source-owner authority.
    let source_returned = cp(1).add(definition_count);
    let source_peak = match input.source.mode {
        SourceMode::Fixture => definition_count.add(cp(4)),
        SourceMode::Production => source_returned.add(
            cp(20)
                .add(times(8, cp(input.source.imports)))
                .add(times(2, cp(input.source.units)))
                .max(cp(20).add(times(7, cp(input.source.required_definitions)))),
        ),
    };
    let source_stage = stage(source_returned, source_peak);

    // I1 shadow and reverse validation.
    let semantic_total = cp(input.source.semantic_objects).add(cp(input.source.protocol_entries));
    let sigma = semantic_total
        .add(times(5, definition_count))
        .add(times(2, cp(input.source.noncurrent_occurrence_paths)))
        .add(entry_owners);
    let shadow_returned = sum(&[
        cp(5),
        cp(input.source.semantic_objects),
        cp(input.source.protocol_entries),
        times(5, definition_count),
        times(5, cp(input.source.noncurrent_occurrence_paths)),
        cp(input.source.user_parameters),
        cp(input.source.occurrence_weighted_capture_paths),
    ])
    .add(entry_aggregate)
    .add(entry_owners);
    let shadow_workspace = maximum(&[
        times(4, semantic_total)
            .add(times(2, cp(input.source.semantic_links)))
            .add(cp(2)),
        cp(input.source.topology_constructions)
            .add(cp(input.source.topology_capture_paths))
            .add(times(5, cp(input.source.noncurrent_occurrence_paths)))
            .add(times(5, definition_count))
            .add(cp(10)),
        cp(input.source.topology_constructions)
            .add(cp(input.source.topology_capture_paths))
            .add(times(2, cp(input.source.noncurrent_occurrence_paths)))
            .add(times(2, definition_count))
            .add(cp(10)),
        definition_count
            .add(cp(input.source.user_parameters))
            .add(cp(input.source.semantic_objects))
            .add(cp(input.source.semantic_links))
            .add(cp(10)),
        times(2, definition_count)
            .add(times(3, cp(input.source.noncurrent_occurrence_paths)))
            .add(cp(input.source.occurrence_weighted_capture_paths))
            .add(cp(10)),
        sigma.add(cp(10)),
    ])
    .add(times(2, entry_owners))
    .max(entry_workspace);
    let shadow_peak = cp(1)
        .add(shadow_returned)
        .add(shadow_workspace)
        .add(scan_window);
    let shadow_stage = stage(shadow_returned, shadow_peak);
    let shadow_validator = stage(
        cp(0),
        shadow_peak
            .max(shadow_returned.add(sigma).add(cp(1)))
            .max(shadow_returned.add(entry_workspace)),
    );

    // A has distinct wrapped/native reverse validators at the two call sites.
    let transport = transport_workspace(input.source.transport);
    let a_traversal = evaluate_a_family(
        input.definitions,
        AMode::Traversal,
        input.a.traversal_invocations,
        input.a.traversal_catalogue_union,
        if entry {
            input.source.projection_seed_nodes
        } else {
            0
        },
        transport,
        scan_window,
        detail,
    )?;
    let a_ordinary = evaluate_a_family(
        input.definitions,
        AMode::Ordinary,
        input.a.ordinary_invocations,
        input.a.ordinary_catalogue_union,
        if entry {
            input.source.projection_seed_nodes
        } else {
            0
        },
        transport,
        scan_window,
        detail,
    )?;

    // B potential requirements, keyed by definition rather than zipped order.
    let mut b_requirements_total = cp(0);
    let mut current_requirements_total = cp(0);
    let mut b_requirement_records = cp(0);
    for definition in input.definitions {
        let requirement_count = definition_requirement_count(definition);
        b_requirements_total = b_requirements_total.add(requirement_count);
        current_requirements_total = current_requirements_total.add(
            cp(2)
                .mul(cp(definition.current_closures))
                .mul(cp(definition.noncurrent_constructions)),
        );
        b_requirement_records = b_requirement_records
            .add(requirement_count.mul(cp(3).add(cp(definition.profile_arity))));
        push(
            &mut values,
            format_args!("b.definition[{}].R", definition.key),
            requirement_count,
        );
        push(
            &mut values,
            format_args!("b.definition[{}].records", definition.key),
            requirement_count.mul(cp(3).add(cp(definition.profile_arity))),
        );
    }
    // m_T, m_U and p_T are expression-level A history bounds, not new
    // source cardinalities. The conservative p_T choice is m_T.
    let b_traversal_origins = cp(a_traversal.forward.retained_total);
    let b_ordinary_origins = cp(a_ordinary.forward.retained_total);
    let b_traversal_projections = b_traversal_origins;
    let b_returned = cp(1)
        .add(b_requirement_records)
        .add(b_traversal_origins)
        .add(b_ordinary_origins)
        .add(b_traversal_projections)
        .add(entry_owners);
    let b_peak = b_returned
        .add(entry_owners)
        .add(cp(3))
        .add(scan_window)
        .max(entry_workspace);
    let b_stage = stage(b_returned, b_peak);
    let b_validator = stage(cp(0), b_peak);

    // C V2 local applicability: InvocationV2Baseline/InvocationV2Entry select
    // the same typed-record populations. K is a Box<[u8]> inside existing
    // fields/observations; the checked view borrows I1 rows and scans source
    // parameter boundaries with scalar cursors (no parameter Vec, I1 session,
    // or semantic traversal set). No new owning logical record is introduced.
    // Thus returned and temporary success/rejection populations keep
    // e=max(5+l+3z,7+7z), including the separately owned rejected arm copies.
    // Canonical buffers and work are separately authorized by C's observer
    // before writes/copies/comparisons and by D's recursive equality bounds.
    // This is not a physical-memory or large-route capacity claim.
    // C potential uses/arms, preserving each keyed arity lookup.
    let mut c_returned = cp(1);
    let mut c_native_extra = cp(0);
    for (use_ordinal, use_input) in input.c_uses.iter().enumerate() {
        match use_input {
            ProtocolUseInput::Potential { owner, arms } => {
                let position = definition_index
                    .binary_search_by_key(owner, |entry| entry.key)
                    .ok()
                    .and_then(|i| definition_index.get(i))
                    .map(|entry| entry.position)
                    .ok_or(InputError::MissingDefinitionKey(*owner))?;
                let cached = potential_cache
                    .get_mut(position)
                    .ok_or(InputError::MissingDefinitionKey(*owner))?;
                let cost = match *cached {
                    Some(value) => {
                        // Complete ordered equality, not equal counts, costs or fingerprints.
                        if value.arms != *arms {
                            return Err(InputError::InvalidPotential(
                                "owner helper population changed",
                            ));
                        }
                        value
                    }
                    None => {
                        let value = potential_cost(input.definitions, &definition_index, arms)?;
                        *cached = Some(value);
                        value
                    }
                };
                c_returned = c_returned.add(cost.returned);
                c_native_extra = c_native_extra.max(cost.extra);
                // This reconstruction is diagnostic-only, after the protected
                // compact evaluation. No diagnostic loop runs in compact mode.
                if detail.retains_diagnostics() {
                    for (arm_ordinal, arm) in arms.iter().enumerate() {
                        let definition = find_definition(
                            input.definitions,
                            &definition_index,
                            arm.definition_key,
                        )?;
                        let z = definition_requirement_count(definition);
                        let l = cp(definition.profile_arity);
                        let e = cp(5).add(l).add(times(3, z)).max(cp(7).add(times(7, z)));
                        push_raw(
                            &mut values,
                            format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].key"),
                            arm.definition_key,
                        );
                        push(
                            &mut values,
                            format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].l"),
                            l,
                        );
                        push(
                            &mut values,
                            format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].z"),
                            z,
                        );
                        push(
                            &mut values,
                            format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].e"),
                            e,
                        );
                    }
                }
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].c"),
                    cost.returned,
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].a"),
                    cp(slice_len(arms)?),
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].Z"),
                    cost.contributors,
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].L"),
                    cost.arity,
                );
            }
            ProtocolUseInput::Open => {
                c_returned = c_returned.add(cp(4));
                c_native_extra = c_native_extra.max(cp(1));
                push(&mut values, format_args!("c.use[{use_ordinal}].c"), cp(4));
                push(&mut values, format_args!("c.use[{use_ordinal}].a"), cp(0));
                push(&mut values, format_args!("c.use[{use_ordinal}].Z"), cp(0));
                push(&mut values, format_args!("c.use[{use_ordinal}].L"), cp(0));
            }
            ProtocolUseInput::Closed { arms } => {
                let arm_count = cp(slice_len(arms)?);
                let mut sum_arms = cp(0);
                let mut contributor_total = cp(0);
                let mut arity_total = cp(0);
                let mut max_contributors = cp(0);
                for (arm_ordinal, arm) in arms.iter().enumerate() {
                    let definition =
                        find_definition(input.definitions, &definition_index, arm.definition_key)?;
                    let contributors = definition_requirement_count(definition);
                    let arity = cp(definition.profile_arity);
                    let arm_bound = cp(5)
                        .add(arity)
                        .add(times(3, contributors))
                        .max(cp(7).add(times(7, contributors)));
                    sum_arms = sum_arms.add(arm_bound);
                    contributor_total = contributor_total.add(contributors);
                    arity_total = arity_total.add(arity);
                    max_contributors = max_contributors.max(contributors);
                    push_raw(
                        &mut values,
                        format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].key"),
                        arm.definition_key,
                    );
                    push(
                        &mut values,
                        format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].l"),
                        arity,
                    );
                    push(
                        &mut values,
                        format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].z"),
                        contributors,
                    );
                    push(
                        &mut values,
                        format_args!("c.use[{use_ordinal}].arm[{arm_ordinal}].e"),
                        arm_bound,
                    );
                }
                let use_bound = cp(5).add(times(2, sum_arms)).add(
                    cp(2)
                        .add(arity_total)
                        .add(arm_count)
                        .max(cp(4).add(times(4, contributor_total))),
                );
                c_returned = c_returned.add(use_bound);
                c_native_extra = c_native_extra.max(
                    cp(1)
                        .add(times(3, arm_count))
                        .add(times(2, max_contributors)),
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].c"),
                    use_bound,
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].a"),
                    arm_count,
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].Z"),
                    contributor_total,
                );
                push(
                    &mut values,
                    format_args!("c.use[{use_ordinal}].L"),
                    arity_total,
                );
            }
        }
    }
    let c_peak = c_returned.add(cp(1)).add(c_native_extra);
    let c_stage = stage(c_returned, c_peak);
    let any_use = if input.c_uses.is_empty() {
        cp(0)
    } else {
        cp(1)
    };
    let c_validator_peak =
        c_peak.max(c_returned.add(any_use.mul(cp(8).add(times(6, b_requirements_total)))));
    let c_validator = stage(cp(0), c_validator_peak);

    // Frozen source construction and independent validation. C4 Slice 3: BB's
    // post-A uniqueness index holds at most U = max(T_u, O_u) entries plus its
    // header and length, one product at a time, released before B.
    let boundary_index = stage(
        cp(0),
        cp(input.a.traversal_invocations)
            .max(cp(input.a.ordinary_invocations))
            .add(cp(2)),
    );
    let frozen_components = [
        source_stage,
        shadow_stage,
        a_traversal.forward.wrapped,
        a_ordinary.forward.wrapped,
        boundary_index,
        b_stage,
        c_stage,
    ];
    let frozen_returned = cp(1).add(
        frozen_components
            .iter()
            .fold(cp(0), |total, item| total.add(cp(item.returned))),
    );
    let mut prefix = cp(0);
    let mut frozen_inner_peak = cp(0);
    for component in frozen_components {
        frozen_inner_peak = frozen_inner_peak.max(prefix.add(cp(component.peak)));
        prefix = prefix.add(cp(component.returned));
    }
    let frozen_stage = stage(frozen_returned, cp(1).add(frozen_inner_peak));
    let frozen_validator = stage(
        cp(0),
        maximum(&[
            cp(shadow_validator.peak),
            cp(a_traversal.wrapped_validator.peak),
            cp(a_ordinary.wrapped_validator.peak),
            cp(b_validator.peak),
            cp(c_validator.peak),
        ]),
    );

    // D-local leaves.
    let owners = cp(input.d.topology_owners);
    let direct_count = cp(slice_len(input.d.direct)?);
    let all_calls = direct_count.add(cp(input.d.prospective_uses));
    let concrete_edges = cp(input.d.concrete_edges);
    let open_dependencies = cp(input.d.open_dependencies);
    let iterations = cp(input.d.iterations);
    let cross_relations = concrete_edges.add(open_dependencies);
    let sccs = cp(input.d.sccs);
    let construction_relations = cp(input.d.lookup.construction_relations);
    let protocol_refs = owners.add(construction_relations);
    let capture_contracts = construction_relations;
    let lookup_l = times(3, owners)
        .add(protocol_refs)
        .add(b_requirements_total)
        .add(current_requirements_total)
        .add(construction_relations)
        .add(capture_contracts)
        .add(cp(input.d.lookup.recursive_authorities))
        .add(times(2, entry_owners));

    let mut direct_bundle_sum = cp(0);
    let mut direct_bundle_max = cp(0);
    let mut direct_prefix_max = cp(0);
    let mut direct_copy_max = cp(0);
    let mut direct_local_max = cp(0);
    for (ordinal, direct) in input.d.direct.iter().enumerate() {
        let bundle = cp(14)
            .add(times(3, cp(direct.profile_arity)))
            .add(times(3, cp(direct.arguments)))
            .add(times(2, cp(direct.inherited_current)));
        let prefix_bound = bundle
            .add(cp(direct.max_product_width))
            .add(cp(8))
            .max(entry_workspace);
        let copy_bound = cp(2).max(
            cp(1)
                .add(cp(direct.profile_arity))
                .add(cp(direct.arguments)),
        );
        direct_bundle_sum = direct_bundle_sum.add(bundle);
        direct_bundle_max = direct_bundle_max.max(bundle);
        direct_prefix_max = direct_prefix_max.max(prefix_bound);
        direct_copy_max = direct_copy_max.max(copy_bound);
        direct_local_max = direct_local_max.max(cp(direct.max_product_width).add(cp(8)));
        push(&mut values, format_args!("d.direct[{ordinal}].b"), bundle);
        push(
            &mut values,
            format_args!("d.direct[{ordinal}].U_direct"),
            prefix_bound,
        );
        push(
            &mut values,
            format_args!("d.direct[{ordinal}].z"),
            copy_bound,
        );
    }
    if input.d.has_protocol_uses {
        direct_local_max = direct_local_max.max(cp(3));
    }
    if entry && !input.d.direct.is_empty() {
        direct_local_max = direct_local_max.max(entry_workspace);
    }
    let assembly_returned = cp(1)
        .add(all_calls)
        .add(concrete_edges)
        .add(open_dependencies)
        .add(iterations)
        .add(cross_relations)
        .add(direct_bundle_sum);
    let assembly_peak = lookup_l
        .add(cp(1))
        .add(times(2, total_nodes))
        .add(assembly_returned)
        .add(direct_local_max);
    let assembly_stage = stage(assembly_returned, assembly_peak);
    let graph_stage = stage(cp(1), owners.add(cp(1)));
    let scc_returned = cp(2)
        .add(sccs)
        .add(owners)
        .add(concrete_edges)
        .add(open_dependencies);
    let scc_peak = scc_returned
        .add(times(13, owners))
        .add(times(5, concrete_edges))
        .add(open_dependencies)
        .add(cp(2));
    let scc_stage = stage(scc_returned, scc_peak);
    let core_identity_stage = stage(cp(1), owners.add(cp(1)));

    let blocker_returned = cp(input.d.prospective_uses)
        .add(open_dependencies)
        .add(b_requirements_total)
        .add(direct_count);
    let blocker_stage = stage(
        blocker_returned,
        blocker_returned.add(open_dependencies).add(cp(1)),
    );
    let index_body = times(2, owners)
        .add(direct_count)
        .add(construction_relations)
        .add(capture_contracts)
        .add(cp(input.d.lookup.recursive_authorities))
        .add(cp(input.d.index.direct_edges))
        .add(cp(input.d.index.candidate_edges))
        .add(cp(input.d.index.open_edges))
        .add(cp(input.d.index.cross_relations))
        .add(blocker_returned)
        .add(cp(4))
        .add(if entry {
            entry_owners.add(cp(3)).add(direct_count)
        } else {
            cp(0)
        });
    let index_stage = stage(index_body.add(cp(1)), lookup_l.add(index_body).add(cp(2)));

    let predecessor_returned = cp(1)
        .add(shadow_returned)
        .add(cp(a_traversal.forward.native.returned))
        .add(cp(a_ordinary.forward.native.returned))
        .add(b_returned)
        .add(c_returned);
    let predecessor_peak = cp(1).add(maximum(&[
        entry_workspace,
        cp(a_traversal.native_validator.peak),
        cp(a_ordinary.native_validator.peak),
        cp(b_validator.peak),
        cp(c_validator.peak),
        predecessor_returned,
    ]));
    let predecessor_stage = stage(predecessor_returned, predecessor_peak);

    let copy_workspace = lookup_l.add(cp(1)).add(assembly_returned).add(maximum(&[
        cross_relations,
        direct_copy_max,
        open_dependencies,
        all_calls.add(direct_prefix_max),
    ]));
    let validator_pre_peak = cp(1).add(maximum(&[
        predecessor_peak,
        predecessor_returned.add(cp(index_stage.peak)),
        predecessor_returned
            .add(pre_profile_spec)
            .add(cp(1).max(profile_sort)),
        predecessor_returned
            .add(pre_profile_spec)
            .add(copy_workspace),
        predecessor_returned
            .add(pre_profile_spec)
            .add(assembly_returned)
            .add(assembly_peak),
        predecessor_returned
            .add(pre_profile_spec)
            .add(assembly_returned)
            .add(cp(graph_stage.peak)),
        predecessor_returned
            .add(pre_profile_spec)
            .add(assembly_returned)
            .add(cp(1))
            .add(scc_peak),
        predecessor_returned
            .add(pre_profile_spec)
            .add(assembly_returned)
            .add(cp(1))
            .add(scc_returned)
            .add(cp(core_identity_stage.peak)),
        assembly_returned
            .add(spec_records)
            .add(cp(blocker_stage.peak)),
    ]));

    let core_returned = cp(1)
        .add(predecessor_returned)
        .add(profile_records)
        .add(assembly_returned)
        .add(cp(1))
        .add(scc_returned);
    let native_returned = core_returned
        .add(blocker_returned)
        .add(cp(index_stage.returned))
        .add(cp(4));
    let native_peak = cp(1).add(maximum(&[
        profile_peak,
        profile_with_eligibility.add(assembly_peak),
        profile_with_eligibility
            .add(assembly_returned)
            .add(cp(graph_stage.peak)),
        profile_with_eligibility
            .add(assembly_returned)
            .add(cp(1))
            .add(scc_peak),
        profile_with_eligibility
            .add(assembly_returned)
            .add(cp(1))
            .add(scc_returned)
            .add(predecessor_peak),
        profile_with_eligibility
            .add(assembly_returned)
            .add(cp(1))
            .add(scc_returned)
            .add(predecessor_returned)
            .add(cp(core_identity_stage.peak)),
        profile_with_eligibility
            .add(times(2, assembly_returned))
            .add(cp(1))
            .add(scc_returned)
            .add(predecessor_returned)
            .add(cp(1)),
        assembly_returned
            .add(core_returned)
            .add(cp(1))
            .add(cp(blocker_stage.peak)),
        assembly_returned
            .add(core_returned)
            .add(cp(1))
            .add(blocker_returned)
            .add(cp(index_stage.peak))
            .add(cp(3)),
        assembly_returned.add(native_returned),
    ]));
    let native_stage = stage(native_returned, native_peak);
    let validator_returned = cp(2).add(blocker_returned);
    let validator_post_peak = assembly_returned
        .add(native_validator_residue)
        .add(cp(core_identity_stage.peak).max(cp(2).add(blocker_returned)));
    let validator_peak = maximum(&[
        validator_pre_peak,
        assembly_returned
            .add(native_validator_residue)
            .add(native_peak),
        validator_post_peak,
    ]);
    let validator_stage = stage(validator_returned, validator_peak);

    // Native/V4 terminal projections.
    let native_projection_returned = cp(1)
        .add(times(2, owners))
        .add(times(2, all_calls))
        .add(cp(input.terminal.native_candidate_edges))
        .add(iterations)
        .add(construction_relations)
        .add(sccs);
    let native_projection_peak = native_projection_returned
        .add(times(2, all_calls))
        .add(cp(input.terminal.native_direct_edges))
        .add(times(2, cp(input.terminal.native_candidate_edges)))
        .add(open_dependencies)
        .add(cp(2));
    let native_projection_stage = stage(native_projection_returned, native_projection_peak);
    let v4_projection_returned = cp(1)
        .add(owners)
        .add(times(2, cp(input.terminal.v4_call_paths_and_traversals)))
        .add(cp(input.terminal.v4_candidate_slots))
        .add(cp(input.terminal.v4_iteration_paths))
        .add(cp(input.terminal.v4_construction_paths))
        .add(cp(input.terminal.v4_sccs))
        .add(cp(input.terminal.v4_scc_members));
    let v4_projection_peak = v4_projection_returned
        .add(cp(2))
        .add(cp(input.terminal.v4_max_ordinary_candidates));
    let v4_projection_stage = stage(v4_projection_returned, v4_projection_peak);
    let terminal_stage = stage(
        cp(1),
        cp(1).add(maximum(&[
            native_projection_peak,
            native_projection_returned.add(v4_projection_peak),
            native_projection_returned
                .add(v4_projection_returned)
                .add(cp(1)),
        ])),
    );

    // W and later independent reconstruction.
    let wrapper_returned = native_returned.add(blocker_returned).add(cp(4));
    let wrapper_peak = maximum(&[
        native_peak,
        native_returned.add(validator_peak),
        native_returned
            .add(validator_returned)
            .add(cp(terminal_stage.peak)),
        wrapper_returned,
    ]);
    let wrapper_stage = stage(wrapper_returned, wrapper_peak);
    let independent_stage = stage(
        cp(0),
        maximum(&[
            validator_peak,
            validator_returned.add(cp(terminal_stage.peak)),
            validator_returned
                .add(cp(terminal_stage.returned))
                // Retained conservative slack for the removed outer-wrapper
                // replay. This is NOT real replay, coexistence or charge.
                .add(spec_records)
                .add(wrapper_peak),
        ]),
    );

    // Separate generic resident censuses and complete six-term outer maximum.
    let original_resident = input.original_v4.map(v4_resident).unwrap_or_else(|| cp(0));
    let fresh_resident = v4_resident(input.fresh_v4);
    // C4 Slice 3: +1 for ScanTotals, resident from L4 until reverse F
    // authentication returns (conservatively held across every top term).
    let resident_base = cp(input.source.source_records)
        .add(original_resident)
        .add(fresh_resident)
        .add(cp(16))
        .add(cp(input.fixture_ordinals))
        .add(b12_retained(input.source.transport))
        .add(cp(1));
    let top_terms = [
        cp(frozen_stage.peak),
        cp(frozen_stage.returned).add(cp(frozen_validator.peak)),
        cp(frozen_stage.returned)
            .add(spec_records)
            .add(wrapper_peak),
        cp(frozen_stage.returned).add(wrapper_returned),
        wrapper_returned.add(cp(independent_stage.peak)),
        wrapper_returned,
    ];
    let top_max = maximum(&top_terms);
    let interval = resident_base.add(top_max);

    // Stable scalar/stage comparison surface.
    push_stage(&mut values, "source", source_stage);
    push(&mut values, "shadow.sigma", sigma);
    push(&mut values, "shadow.workspace", shadow_workspace);
    push_stage(&mut values, "shadow", shadow_stage);
    push_stage(&mut values, "shadow.validator", shadow_validator);
    push_a_order(
        &mut values,
        AMode::Traversal,
        "forward",
        &a_traversal.forward,
    );
    push_a_order(
        &mut values,
        AMode::Traversal,
        "reverse",
        &a_traversal.reverse,
    );
    push_stage(
        &mut values,
        "a.traversal.native_validator",
        a_traversal.native_validator,
    );
    push_stage(
        &mut values,
        "a.traversal.wrapped_validator",
        a_traversal.wrapped_validator,
    );
    push_a_order(&mut values, AMode::Ordinary, "forward", &a_ordinary.forward);
    push_a_order(&mut values, AMode::Ordinary, "reverse", &a_ordinary.reverse);
    push_stage(
        &mut values,
        "a.ordinary.native_validator",
        a_ordinary.native_validator,
    );
    push_stage(
        &mut values,
        "a.ordinary.wrapped_validator",
        a_ordinary.wrapped_validator,
    );
    push(&mut values, "b.R", b_requirements_total);
    push(&mut values, "b.R_current", current_requirements_total);
    push(&mut values, "b.requirement_records", b_requirement_records);
    push(&mut values, "b.m_T", b_traversal_origins);
    push(&mut values, "b.m_U", b_ordinary_origins);
    push(&mut values, "b.p_T", b_traversal_projections);
    push_stage(&mut values, "b", b_stage);
    push_stage(&mut values, "b.validator", b_validator);
    push_stage(&mut values, "c", c_stage);
    push_stage(&mut values, "c.validator", c_validator);
    push_stage(&mut values, "frozen", frozen_stage);
    push_stage(&mut values, "frozen.validator", frozen_validator);
    push(&mut values, "d.N", total_nodes);
    push(&mut values, "d.n", all_calls);
    push(&mut values, "d.F", protocol_refs);
    push(&mut values, "d.R", b_requirements_total);
    push(&mut values, "d.R_current", current_requirements_total);
    push(&mut values, "d.K", construction_relations);
    push(&mut values, "d.H", capture_contracts);
    push(&mut values, "d.T", cp(input.d.lookup.recursive_authorities));
    push(&mut values, "d.L", lookup_l);
    push(&mut values, "d.q", direct_bundle_max);
    push(&mut values, "d.u", direct_prefix_max);
    push(&mut values, "d.z", direct_copy_max);
    push(&mut values, "d.d", direct_local_max);
    push(&mut values, "d.c_copy", copy_workspace);
    push(&mut values, "d.v_pre", validator_pre_peak);
    push(&mut values, "d.core_c", core_returned);
    push_stage(
        &mut values,
        "d.profile",
        stage(profile_with_eligibility, profile_peak),
    );
    push_stage(&mut values, "d.assembly", assembly_stage);
    push_stage(&mut values, "d.graph", graph_stage);
    push_stage(&mut values, "d.scc", scc_stage);
    push_stage(&mut values, "d.predecessor", predecessor_stage);
    push_stage(&mut values, "d.core_identity", core_identity_stage);
    push_stage(&mut values, "d.blocker", blocker_stage);
    push(&mut values, "d.J", index_body);
    push_stage(&mut values, "d.index", index_stage);
    push_stage(&mut values, "d.native", native_stage);
    push_stage(&mut values, "d.validator", validator_stage);
    push_stage(
        &mut values,
        "terminal.native_projection",
        native_projection_stage,
    );
    push_stage(&mut values, "terminal.v4_projection", v4_projection_stage);
    push_stage(&mut values, "terminal", terminal_stage);
    push_stage(&mut values, "wrapper", wrapper_stage);
    push_stage(&mut values, "independent", independent_stage);
    push(&mut values, "resident.original", original_resident);
    push(&mut values, "resident.fresh", fresh_resident);
    push(&mut values, "resident.base", resident_base);
    for (name, value) in [
        ("top.U_F", top_terms[0]),
        ("top.f_plus_U_Fv", top_terms[1]),
        (
            if entry {
                "top.f_plus_10_plus_U_W"
            } else {
                "top.f_plus_6_plus_U_W"
            },
            top_terms[2],
        ),
        ("top.f_plus_r_W", top_terms[3]),
        ("top.r_W_plus_U_I", top_terms[4]),
        ("top.r_W", top_terms[5]),
    ] {
        push(&mut values, name, value);
    }
    push(&mut values, "top.max", top_max);
    push(&mut values, "interval", interval);

    debug_assert_eq!(values.values.len(), named_capacity);

    Ok(Evaluation {
        #[cfg(test)]
        profile,
        a_traversal,
        a_ordinary,
        resident_base: resident_base.value(),
        top_max: top_max.value(),
        interval: interval.value(),
        values: values.into_values(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn definition(key: u64, structural_occurrences: u64, active: bool) -> DefinitionInput {
        let active_count = if active { 1 } else { 0 };
        DefinitionInput {
            key,
            structural_occurrences,
            fanouts: 0,
            amplifying_fanouts: 0,
            injections: 0,
            callable_leaf_max: active_count,
            origin_catalogue: active_count,
            max_origin_list: active_count,
            transported_distinct: 0,
            transported_seeds: 0,
            profile_arity: key % 5,
            noncurrent_constructions: active_count,
            current_closures: 0,
            traversal_active: active,
            ordinary_active: active,
        }
    }

    fn input<'a>(
        definitions: &'a [DefinitionInput],
        uses: &'a [ProtocolUseInput<'a>],
    ) -> ReservationInput<'a> {
        ReservationInput {
            source: SourceInput {
                mode: SourceMode::Fixture,
                source_records: 3,
                imports: 0,
                units: 0,
                required_definitions: 3,
                semantic_objects: 2,
                protocol_entries: 1,
                semantic_links: 2,
                user_parameters: 0,
                topology_constructions: 2,
                topology_capture_paths: 0,
                noncurrent_occurrence_paths: 2,
                occurrence_weighted_capture_paths: 0,
                projection_seed_nodes: 0,
                scan_max_depth: 0,
                transport: TransportInput::default(),
            },
            definitions,
            a: AInputs {
                traversal_invocations: 1,
                traversal_catalogue_union: 2,
                ordinary_invocations: 1,
                ordinary_catalogue_union: 2,
            },
            c_uses: uses,
            d: DInput {
                topology_owners: 3,
                concrete_edges: 2,
                open_dependencies: 0,
                iterations: 0,
                sccs: 3,
                has_protocol_uses: true,
                direct: &[],
                lookup: LookupInput {
                    construction_relations: 2,
                    recursive_authorities: 0,
                },
                prospective_uses: 1,
                index: IndexInput {
                    direct_edges: 0,
                    candidate_edges: 2,
                    open_edges: 0,
                    cross_relations: 2,
                },
            },
            terminal: TerminalInput {
                native_direct_edges: 0,
                native_candidate_edges: 2,
                v4_call_paths_and_traversals: 1,
                v4_candidate_slots: 2,
                v4_iteration_paths: 0,
                v4_construction_paths: 2,
                v4_sccs: 3,
                v4_scc_members: 3,
                v4_max_ordinary_candidates: 2,
            },
            original_v4: None,
            fresh_v4: V4ResidentFields::default(),
            fixture_ordinals: 0,
        }
    }

    fn assert_same_order_math(compact: &AOrderEvaluation, diagnostic: &AOrderEvaluation) {
        assert!(compact.history.is_empty());
        let mut without_history = diagnostic.clone();
        without_history.history.clear();
        assert_eq!(compact, &without_history);
    }

    #[test]
    fn c4_slice2_alpha_literal_prices_and_oracle() {
        let mut rows = [definition(41, 1, true), definition(7, 1, true)];
        rows[0].profile_arity = 1;
        rows[0].noncurrent_constructions = 1;
        rows[1].profile_arity = 2;
        rows[1].noncurrent_constructions = 2;
        let arms = [
            ProtocolArmInput { definition_key: 7 },
            ProtocolArmInput { definition_key: 41 },
        ];
        let uses = [ProtocolUseInput::Potential {
            owner: 41,
            arms: &arms,
        }; 2];
        let data = input(&rows, &uses);
        for profile in [DerivationProfile::Baseline, DerivationProfile::EntryV1] {
            let compact = evaluate_selected(&data, profile).unwrap();
            let diagnostic = evaluate_selected_diagnostic(&data, profile).unwrap();
            assert_eq!(compact.interval, diagnostic.interval);
            let named = |name| {
                diagnostic
                    .values
                    .iter()
                    .find(|n| n.name.as_str() == name)
                    .unwrap()
                    .value
            };
            // z=(2,3), e=(21,28), use=5+98+24=127, extra=1+6+6=13.
            assert_eq!((named("c.returned"), named("c.peak")), (255, 269));
            assert_eq!(
                diagnostic.values.len() as u64,
                named_value_count(&data).unwrap()
            );
            println!("\n{}", oracle_json_selected(&data, &diagnostic, profile));
        }
        let index = definition_index(&rows).unwrap();
        let expected = 2 * std::mem::size_of::<DefinitionIndexEntry>()
            + 2 * std::mem::size_of::<Option<PotentialCost<'_>>>();
        assert_eq!(scratch_bytes_bound(&data).unwrap(), expected as u64);
        assert_eq!(
            potential_cost(&rows, &index, &[]).unwrap().returned.value(),
            9
        );
        assert_eq!(potential_cost(&rows, &index, &[]).unwrap().extra.value(), 1);
    }

    #[test]
    fn c4_slice2_alpha_owner_cache_rejects_complete_population_changes() {
        let rows = [definition(41, 1, true), definition(7, 1, true)];
        let a = [ProtocolArmInput { definition_key: 7 }];
        let b = [ProtocolArmInput { definition_key: 41 }];
        let uses = [
            ProtocolUseInput::Potential {
                owner: 41,
                arms: &a,
            },
            ProtocolUseInput::Potential {
                owner: 41,
                arms: &b,
            },
        ];
        assert!(matches!(
            evaluate(&input(&rows, &uses)),
            Err(InputError::InvalidPotential(
                "owner helper population changed"
            ))
        ));
        let uses = [
            ProtocolUseInput::Potential {
                owner: 41,
                arms: &a,
            },
            ProtocolUseInput::Potential { owner: 7, arms: &b },
            ProtocolUseInput::Potential {
                owner: 41,
                arms: &a,
            },
        ];
        evaluate(&input(&rows, &uses)).unwrap();
        for arms in [vec![b[0], a[0]], vec![a[0], a[0]]] {
            assert!(matches!(
                evaluate(&input(
                    &rows,
                    &[ProtocolUseInput::Potential {
                        owner: 41,
                        arms: &arms
                    }]
                )),
                Err(InputError::InvalidPotential("non-increasing helper keys"))
            ));
        }
        assert!(matches!(
            evaluate(&input(
                &rows,
                &[ProtocolUseInput::Potential {
                    owner: 999,
                    arms: &a
                }]
            )),
            Err(InputError::MissingDefinitionKey(999))
        ));
        let missing = [ProtocolArmInput {
            definition_key: 999,
        }];
        assert!(matches!(
            evaluate(&input(
                &rows,
                &[ProtocolUseInput::Potential {
                    owner: 41,
                    arms: &missing
                }]
            )),
            Err(InputError::MissingDefinitionKey(999))
        ));
    }

    #[test]
    fn c4_slice2_alpha_empty_support_and_zero_uses_are_prices_only() {
        let rows = [definition(41, 1, false)];
        for (uses, expected) in [
            (vec![], (1, 2)),
            (
                vec![ProtocolUseInput::Potential {
                    owner: 41,
                    arms: &[],
                }],
                (10, 12),
            ),
        ] {
            let data = input(&rows, &uses);
            let result = evaluate_selected_diagnostic(&data, DerivationProfile::Baseline).unwrap();
            let named = |name| {
                result
                    .values
                    .iter()
                    .find(|n| n.name.as_str() == name)
                    .unwrap()
                    .value
            };
            assert_eq!((named("c.returned"), named("c.peak")), expected);
            println!("\n{}", oracle_json(&data, &result));
        }
    }

    #[test]
    fn i2pa_compact_and_diagnostic_share_ordered_fold_with_generic_keys() {
        // Definition order is deliberately unrelated to scalar-key order. The
        // inactive middle row must still contribute 5N+13 to W_raw.
        let definitions = [
            definition(41, 1, true),
            definition(7, 50, false),
            definition(99, 1, true),
        ];
        let arms = [
            ProtocolArmInput { definition_key: 99 },
            ProtocolArmInput { definition_key: 41 },
        ];
        let uses = [ProtocolUseInput::Closed { arms: &arms }];
        let input = input(&definitions, &uses);

        assert!(
            diagnostic_scratch_bytes_bound(&input).unwrap() > scratch_bytes_bound(&input).unwrap()
        );
        for profile in [DerivationProfile::Baseline, DerivationProfile::EntryV1] {
            let compact = evaluate_selected(&input, profile).unwrap();
            let diagnostic = evaluate_selected_diagnostic(&input, profile).unwrap();
            // Synthetic evaluator inputs, not a claim of source eligibility.
            // Export the full expression surface for the unchanged Python oracle.
            println!("\n{}", oracle_json_selected(&input, &diagnostic, profile));
            assert!(compact.named_values().is_empty());
            assert_eq!(
                diagnostic.named_values().len() as u64,
                named_value_count(&input).unwrap()
            );
            assert_eq!(compact.interval, diagnostic.interval);
            assert_eq!(compact.resident_base, diagnostic.resident_base);
            assert_eq!(compact.top_max, diagnostic.top_max);
            assert_same_order_math(
                &compact.a_traversal.forward,
                &diagnostic.a_traversal.forward,
            );
            assert_same_order_math(
                &compact.a_traversal.reverse,
                &diagnostic.a_traversal.reverse,
            );
            assert_same_order_math(&compact.a_ordinary.forward, &diagnostic.a_ordinary.forward);
            assert_same_order_math(&compact.a_ordinary.reverse, &diagnostic.a_ordinary.reverse);

            let forward = &diagnostic.a_ordinary.forward.history;
            let reverse = &diagnostic.a_ordinary.reverse.history;
            assert_eq!(
                forward.iter().map(|row| row.key).collect::<Vec<_>>(),
                [41, 7, 99]
            );
            assert_eq!(
                reverse.iter().map(|row| row.key).collect::<Vec<_>>(),
                [99, 7, 41]
            );
            assert_eq!(forward[1].retained_history, 0);
            assert_eq!(forward[1].reconstruction, 0);
            let h = history(1, 1, 0, 0, 1);
            assert_eq!(
                forward[2].reconstruction,
                reconstruction(h, h, 1).unwrap().value()
            );
            assert_eq!(
                reverse[2].reconstruction,
                reconstruction(h, h, 1).unwrap().value()
            );
        }
        // C4 Slice 3: the scanner window, scan_max_depth 0 + 2 (from `input`),
        // is live in every raw replay workspace.
        assert_eq!(
            evaluate_selected(&input, DerivationProfile::Baseline)
                .unwrap()
                .a_ordinary
                .forward
                .raw_workspace,
            476 + 2
        );
    }

    #[test]
    fn i2pa_compact_and_diagnostic_preserve_key_validation_errors() {
        let mut definitions = [definition(41, 1, true), definition(7, 1, false)];
        definitions[1].key = 41;
        let duplicate_input = input(&definitions, &[]);
        assert_eq!(
            evaluate_selected(&duplicate_input, DerivationProfile::Baseline),
            Err(InputError::DuplicateDefinitionKey(41))
        );
        assert_eq!(
            evaluate_selected_diagnostic(&duplicate_input, DerivationProfile::Baseline),
            Err(InputError::DuplicateDefinitionKey(41))
        );

        let definitions = [definition(41, 1, true), definition(7, 1, false)];
        let missing = [ProtocolArmInput {
            definition_key: 999,
        }];
        let uses = [ProtocolUseInput::Closed { arms: &missing }];
        let missing_input = input(&definitions, &uses);
        assert_eq!(
            evaluate_selected(&missing_input, DerivationProfile::Baseline),
            Err(InputError::MissingDefinitionKey(999))
        );
        assert_eq!(
            evaluate_selected_diagnostic(&missing_input, DerivationProfile::Baseline),
            Err(InputError::MissingDefinitionKey(999))
        );
    }

    #[test]
    fn i2pa_shared_index_heapsort_is_ordered_and_allocation_free() {
        let mut values = [(9_u64, 'a'), (1, 'b'), (7, 'c'), (3, 'd'), (1, 'e')];
        sort_index_by_key(&mut values, |entry| entry.0);
        assert_eq!(
            values.iter().map(|entry| entry.0).collect::<Vec<_>>(),
            [1, 1, 3, 7, 9]
        );
        assert!(index_sort_work_bound(values.len(), 1).unwrap() > values.len());
    }

    #[test]
    fn n1_inactive_transport_overlaps_raw_replay_in_every_mode_and_order() {
        let cases = [
            (TransportInput::default(), 0, 0),
            (
                TransportInput {
                    roots: 2,
                    origins: 2,
                    definitions: 2,
                    source_authority: true,
                    ..TransportInput::default()
                },
                2,
                0,
            ),
            (
                TransportInput {
                    selected: true,
                    graph_nodes: 17,
                    definitions: 2,
                    roots: 2,
                    ..TransportInput::default()
                },
                77,
                0,
            ),
            (
                TransportInput {
                    selected: true,
                    graph_nodes: 17,
                    definitions: 2,
                    origins: 2,
                    census_lets: 3,
                    census_lambdas: 3,
                    census_lambda_layers: 4,
                    layers: 4,
                    occurrences: 14,
                    child_edges: 12,
                    roots: 2,
                    stages: 3,
                    parameters: 4,
                    references: 5,
                    application_calls: 6,
                    bindings: 7,
                    binding_uses: 8,
                    ..TransportInput::default()
                },
                188,
                39,
            ),
        ];
        // No histories/projections are active. Independently enumerate the
        // unchanged raw population: 4*(3+n) + 2 + 2 + (5*n+13), plus the C4
        // Slice 3 scanner window scan_max_depth 0 + 2 (from `input`).
        for n in [7, 700] {
            let definitions = [definition(1, 3, false), definition(2, n, false)];
            let window = 2;
            let old_raw = 4 * (3 + n) + 2 + 2 + 5 * n + 13 + window;
            for (transport, h, k) in cases {
                assert_eq!(transport_workspace(transport), (cp(h), cp(k)));
                for profile in [DerivationProfile::Baseline, DerivationProfile::EntryV1] {
                    let mut subject = input(&definitions, &[]);
                    subject.source.transport = transport;
                    subject.a = AInputs {
                        traversal_invocations: 0,
                        traversal_catalogue_union: 0,
                        ordinary_invocations: 0,
                        ordinary_catalogue_union: 0,
                    };
                    let evaluated = evaluate_selected(&subject, profile).unwrap();
                    let raw = h.max(k + old_raw);
                    for family in [&evaluated.a_traversal, &evaluated.a_ordinary] {
                        for order in [&family.forward, &family.reverse] {
                            assert_eq!(order.raw_workspace, raw);
                            assert_eq!(order.native.peak, raw + 2);
                            assert_eq!(order.native.returned, 2);
                            assert_eq!(order.wrapped.peak, raw + 2);
                        }
                        assert_eq!(family.native_validator.peak, raw + 2);
                        assert_eq!(family.wrapped_validator.peak, raw + 2);
                    }
                }
            }
        }
    }
}

// Test layout operands, not an evaluated byte total or a replicated representation.
#[cfg(test)]
pub(super) fn compact_layout_for_test() -> (usize, usize) {
    (
        std::mem::size_of::<DefinitionIndexEntry>(),
        std::mem::size_of::<Option<PotentialCost<'static>>>(),
    )
}
