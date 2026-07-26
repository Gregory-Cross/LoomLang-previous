use crate::loomlab::ids::RepresentationSchemaId;
use crate::loomlab::representation::schema::RepresentationSchema;
use cranelift_entity::PrimaryMap;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct RepresentationCatalog {
    pub schemas: PrimaryMap<RepresentationSchemaId, RepresentationSchema>,
    by_name: BTreeMap<String, RepresentationSchemaId>,
}

impl RepresentationCatalog {
    pub fn register(&mut self, schema: RepresentationSchema) -> RepresentationSchemaId {
        if let Some(existing) = self.by_name.get(&schema.name) {
            return *existing;
        }
        let name = schema.name.clone();
        let id = self.schemas.push(schema);
        self.by_name.insert(name, id);
        id
    }

    pub fn named(&self, name: &str) -> Option<RepresentationSchemaId> {
        self.by_name.get(name).copied()
    }
}
