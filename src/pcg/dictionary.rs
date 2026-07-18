use crate::pcg::ids::{
    AlgebraicTheoryId, CallableEntrySignatureId, DictionarySchemaId, StructureId,
};
use cranelift_entity::PrimaryMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryMethodField {
    pub theory_operation: u16,
    pub logical_ordinal: u16,
    pub callable_signature: CallableEntrySignatureId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionaryValueField {
    pub theory_operation: u16,
    pub logical_ordinal: u16,
    pub structure: StructureId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DictionarySchema {
    pub theory: AlgebraicTheoryId,
    pub sort_mapping: Box<[StructureId]>,
    pub methods: Box<[DictionaryMethodField]>,
    pub values: Box<[DictionaryValueField]>,
}

#[derive(Debug, Clone, Default)]
pub struct DictionarySchemaTable {
    pub entries: PrimaryMap<DictionarySchemaId, DictionarySchema>,
}

impl DictionarySchemaTable {
    pub fn push(&mut self, schema: DictionarySchema) -> DictionarySchemaId {
        self.entries.push(schema)
    }
}
