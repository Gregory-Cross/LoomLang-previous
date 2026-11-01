use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{CaptureFieldId, ClosureLayoutId, ClosurePlanId, MaterializedSumLayoutId};
use crate::lir::module::LirModule;
use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, DictionarySchemaId, StructureId};
use smallvec::smallvec;

#[test]
fn cg047_r1_unknown_and_cyclic_lineages_refuse_without_scalar_fallback() {
    let module = LirModule::new();
    let representation = module.representations.builtins.sum_tag;
    let sources = [
        OwnershipAtomSource::Parameter(0),
        OwnershipAtomSource::HeapEnvironment(ClosurePlanId::from_u32(0)),
        OwnershipAtomSource::Retain,
        OwnershipAtomSource::CallResult,
        OwnershipAtomSource::DropField {
            layout: ClosureLayoutId::from_u32(0),
            field: CaptureFieldId::from_u32(0),
        },
        OwnershipAtomSource::SumDropField {
            layout: MaterializedSumLayoutId::from_u32(0),
            variant: crate::lir::inst::SumVariant::Left,
            field: CaptureFieldId::from_u32(0),
        },
        OwnershipAtomSource::DictionaryDropField {
            schema: DictionarySchemaId::from_u32(0),
            field: 0,
        },
        OwnershipAtomSource::OwnershipPhi(OwnershipPhiId::from_u32(0)),
        OwnershipAtomSource::AggregateDestructure {
            source: OwnershipAtomId::from_u32(0),
            field: 0,
        },
        OwnershipAtomSource::SumCase {
            source: OwnershipAtomId::from_u32(0),
            variant: crate::lir::inst::SumVariant::Left,
            field: 0,
        },
    ];
    for source in sources {
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "cg047.lineage".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec![],
                returns: smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        let tag = builder.append_block_parameter(
            block,
            representation,
            LirType::I8,
            SourceAnchor::default(),
        );
        builder.set_value_ownership(
            tag,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(0),
            },
        );
        builder.finish().unwrap();
        let atom = function
            .ownership_provenance
            .create_owned_atom(representation, source);
        function.values[tag].ownership_atom = Some(atom).into();
        let error = local_sum_cleanup(&module, &function, tag, atom).unwrap_err();
        assert!(
            error.starts_with("CG047UnsupportedLocalSumLineage"),
            "{source:?}: {error}"
        );
        println!("CG047_R1 refused_source={source:?}");
    }
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "cg047.cycle".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let block = builder.create_block();
    builder.set_entry_block(block).unwrap();
    let tag =
        builder.append_block_parameter(block, representation, LirType::I8, SourceAnchor::default());
    builder.set_value_ownership(
        tag,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(0),
        },
    );
    builder.finish().unwrap();
    let atom = function
        .ownership_provenance
        .create_owned_phi(representation, smallvec![]);
    function.ownership_provenance.phis[OwnershipPhiId::from_u32(0)]
        .incoming
        .push(OwnershipPhiIncoming {
            edge: CfgEdgeId {
                source: block,
                successor_ordinal: 0,
            },
            atom,
        });
    function.values[tag].ownership_atom = Some(atom).into();
    assert!(
        local_sum_cleanup(&module, &function, tag, atom)
            .unwrap_err()
            .starts_with("CG047UnsupportedLocalSumLineage")
    );
}
