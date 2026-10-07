//! Real private declaration/alias/actual-mode layouts; no authority issuance.
use super::dimension_acquisition::complete;
use super::i3a_private_adapter::I3aResourceErrorV1;
use super::relationship_types;
use std::collections::BTreeSet;

#[test]
fn c4s4_relationship_declarations_actual_layouts() {
    let rows = relationship_types::actual_layouts();
    let expected = [
        "C12::ContextRowV1",
        "C12::AssociationRowV1",
        "C12::RelationshipFamilyV1",
        "C12::ComponentRootsV1",
        "C12::RuleProfileContextV1",
        "C12::RelationshipTableV1",
        "C12::TokenV1",
        "C12::ParserStateV1",
        "C12::SourceReconstructionRelationshipV1",
        "C12::SourceReconstructionRelationshipRootV1",
        "C12::CheckedRelationshipPayloadV1",
        "C12::C12CheckedOutcomeV1",
        "C12::NativeExpectedV1",
        "C12::ReplaySelectionV1",
        "C12::ProtectedSourceReplayV1<'s,'p>",
        "C12::RelationshipExtentV1",
        "C12::BoundaryVectorV1",
        "C12::InheritedProgramSizePlaceholdersV5",
        "C12::FlowHandleV1",
        "C12::HistoryHandleV1",
        "C12::FlowNodeV1",
        "C12::FlowArenaV1",
        "C12::HistoryNodeV1",
        "C12::ProviderSeedV1",
        "C12::HistoryArenaV1",
        "C12::FlowFrameV1",
        "C12::ConvertFrameV1<'a>",
        "C12::FlowLookupRowV1",
        "C12::CaptureSiteV1",
        "C12::CaptureRoundV1",
        "C12::M20RowV1",
        "C12::M20CardinalityV1",
        "C12::M20EvidenceV1",
        "C12::EvidenceVisitV1",
        "C12::FlowKnowledgeV1",
        "C12::SourceOccurrenceKeyV1",
        "C12::SourceStructuralCensusPlaceholdersV5",
        "C12::I2bDTopologyReadinessV2",
        "C12::StableCallableTopologyReadinessRecordIdentityV2",
        "C12::CallableTopologyReadinessRecordV2",
        "C12::PrivateI2paReconstructionRootV2",
        "C12::PrivateI2paReconstructionWitnessV2",
        "C12::PrivateI2paValidationAdjunctsV2",
        "C12::SealedBlockedCallableTopologyV5AuthorityV2",
        "C12::C12ErrorV1",
        "C12::C12ReceiverV1",
        "C12::C12WidthOperandV1",
        "C12::I3aSourceCheckFailureV1",
    ];
    let mut seen = BTreeSet::new();
    for ((id, rust_type, size, align, vec_header, box_header), want) in
        rows.into_iter().zip(expected)
    {
        assert_eq!(id, want);
        assert!(seen.insert(id), "duplicate declaration ID");
        assert!(size > 0 && align.is_power_of_two());
        assert!(vec_header > 0 && box_header > 0);
        println!(
            "C4S4_TYPE_DECL id={id} rust_type={rust_type} size={size} align={align} vec_header={vec_header} box_header={box_header} cfg=test"
        );
    }
    assert_eq!(seen.len(), 48);
    let fields = relationship_types::actual_field_tokens();
    assert_eq!(fields.len(), 259);
    for (id, variant, field, type_tokens) in fields {
        assert!(seen.contains(id));
        println!(
            "C4S4_TYPE_FIELD id={id} variant={variant} field={field} type_tokens={type_tokens}"
        );
    }
    println!(
        "C4S4_TYPE_SCOPE cfg=test; backing/capacity/allocator and cfg-not-test differences OPEN"
    );
}

#[test]
fn c4s4_relationship_metadata_actual_entry_layouts() {
    let mut seen = BTreeSet::new();
    for (id, rust_type, size, align) in complete::c4_relationship_actual_entry_layouts() {
        assert!(seen.insert(id), "duplicate actual metadata ID");
        assert!(size > 0 && align.is_power_of_two());
        println!("C4S4_TYPE_META id={id} rust_type={rust_type} size={size} align={align} cfg=test");
    }
    assert_eq!(seen.len(), 12);
    println!(
        "C4S4_TYPE_META_SCOPE actual EntryDerivationModeV1; ReverseDerived includes cfg(test) peak_frames; cfg-not-test layout OPEN"
    );
}

#[test]
fn c4s4_relationship_actual_error_alias_layouts() {
    let _: fn(I3aResourceErrorV1) -> (I3aResourceErrorV1, I3aResourceErrorV1) =
        |error| (error, error);
    fn row<T>(id: &str) {
        let size = std::mem::size_of::<T>();
        let align = std::mem::align_of::<T>();
        assert!(size > 0 && align.is_power_of_two());
        println!(
            "C4S4_TYPE_ALIAS id={id} rust_type={} size={size} align={align} cfg=test",
            std::any::type_name::<T>()
        );
    }
    row::<I3aResourceErrorV1>("IAP::I3aResourceErrorV1");
    row::<complete::MetaErrorV1>("CR::MetaErrorV1");
    row::<complete::MetaFieldV1>("CR::MetaFieldV1");
}
