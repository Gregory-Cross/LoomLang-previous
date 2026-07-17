use crate::lir::ids::AbiSignatureId;
use crate::pcg::ids::{CallableEntrySignatureId, DefId, EffectSignatureId, SemanticObjectId};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use smallvec::SmallVec;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OwnershipConvention {
    Trivial,
    Borrowed,
    Consumed,
    Produced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffectSignature {
    Pure,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SemanticObject {
    Unit,
    I64,
    Bool,
    Callable(CallableEntrySignatureId),
    Product(SmallVec<[SemanticObjectId; 4]>),
    Sum(SmallVec<[SemanticObjectId; 4]>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CallableEntrySignature {
    pub domain: SemanticObjectId,
    pub codomain: SemanticObjectId,
    pub parameter_ownership: OwnershipConvention,
    pub result_ownership: OwnershipConvention,
    pub effects: EffectSignatureId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SemanticMorphismSignature {
    pub source: SemanticObjectId,
    pub target: SemanticObjectId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallableSignatureState {
    Reserved {
        definition: Option<DefId>,
    },
    Declared {
        semantic: CallableEntrySignature,
    },
    Resolved {
        semantic: CallableEntrySignature,
        abi: AbiSignatureId,
    },
}

#[derive(Clone, Debug)]
pub struct CallableSignatureTable {
    pub objects: PrimaryMap<SemanticObjectId, SemanticObject>,
    pub entries: PrimaryMap<CallableEntrySignatureId, CallableSignatureState>,
    pub by_definition: SecondaryMap<DefId, Option<CallableEntrySignatureId>>,
    pub outputs_by_definition: SecondaryMap<DefId, Option<SemanticObjectId>>,
    pub effects: PrimaryMap<EffectSignatureId, EffectSignature>,
    pub pure_effects: EffectSignatureId,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CallableSignatureError {
    #[error("unknown callable signature {0:?}")]
    Unknown(CallableEntrySignatureId),
    #[error("callable signature {0:?} is already resolved")]
    AlreadyResolved(CallableEntrySignatureId),
    #[error("callable signature {0:?} has not been resolved")]
    Unresolved(CallableEntrySignatureId),
    #[error("callable signature {0:?} has not been declared")]
    Undeclared(CallableEntrySignatureId),
}

impl CallableSignatureTable {
    pub fn new() -> Self {
        let mut effects = PrimaryMap::new();
        let pure_effects = effects.push(EffectSignature::Pure);
        Self {
            objects: PrimaryMap::new(),
            entries: PrimaryMap::new(),
            by_definition: SecondaryMap::new(),
            outputs_by_definition: SecondaryMap::new(),
            effects,
            pure_effects,
        }
    }

    pub fn declare(&mut self, semantic: CallableEntrySignature) -> CallableEntrySignatureId {
        self.entries
            .push(CallableSignatureState::Declared { semantic })
    }

    pub fn reserve(&mut self, definition: DefId) -> CallableEntrySignatureId {
        let id = self.entries.push(CallableSignatureState::Reserved {
            definition: Some(definition),
        });
        self.by_definition[definition] = Some(id);
        id
    }

    pub fn reserve_anonymous(&mut self) -> CallableEntrySignatureId {
        self.entries
            .push(CallableSignatureState::Reserved { definition: None })
    }

    pub fn declare_reserved(
        &mut self,
        id: CallableEntrySignatureId,
        semantic: CallableEntrySignature,
    ) -> Result<(), CallableSignatureError> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or(CallableSignatureError::Unknown(id))?;
        match entry {
            CallableSignatureState::Reserved { .. } => {
                *entry = CallableSignatureState::Declared { semantic };
                Ok(())
            }
            CallableSignatureState::Declared { .. } | CallableSignatureState::Resolved { .. } => {
                Err(CallableSignatureError::AlreadyResolved(id))
            }
        }
    }

    pub fn resolve(
        &mut self,
        id: CallableEntrySignatureId,
        abi: AbiSignatureId,
    ) -> Result<(), CallableSignatureError> {
        let entry = self
            .entries
            .get_mut(id)
            .ok_or(CallableSignatureError::Unknown(id))?;
        match entry {
            CallableSignatureState::Reserved { .. } => Err(CallableSignatureError::Undeclared(id)),
            CallableSignatureState::Declared { semantic } => {
                let semantic = semantic.clone();
                *entry = CallableSignatureState::Resolved { semantic, abi };
                Ok(())
            }
            CallableSignatureState::Resolved { abi: existing, .. } if *existing == abi => Ok(()),
            CallableSignatureState::Resolved { .. } => {
                Err(CallableSignatureError::AlreadyResolved(id))
            }
        }
    }

    pub fn abi(
        &self,
        id: CallableEntrySignatureId,
    ) -> Result<AbiSignatureId, CallableSignatureError> {
        match self.entries.get(id) {
            Some(CallableSignatureState::Resolved { abi, .. }) => Ok(*abi),
            Some(CallableSignatureState::Declared { .. }) => {
                Err(CallableSignatureError::Unresolved(id))
            }
            Some(CallableSignatureState::Reserved { .. }) => {
                Err(CallableSignatureError::Undeclared(id))
            }
            None => Err(CallableSignatureError::Unknown(id)),
        }
    }

    pub fn semantic(
        &self,
        id: CallableEntrySignatureId,
    ) -> Result<&CallableEntrySignature, CallableSignatureError> {
        match self.entries.get(id) {
            Some(CallableSignatureState::Declared { semantic })
            | Some(CallableSignatureState::Resolved { semantic, .. }) => Ok(semantic),
            Some(CallableSignatureState::Reserved { .. }) => {
                Err(CallableSignatureError::Undeclared(id))
            }
            None => Err(CallableSignatureError::Unknown(id)),
        }
    }
}

impl Default for CallableSignatureTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_signature_cannot_be_used_as_an_abi() {
        let mut table = CallableSignatureTable::new();
        let domain = table.objects.push(SemanticObject::I64);
        let codomain = table.objects.push(SemanticObject::I64);
        let signature = table.declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: table.pure_effects,
        });
        assert_eq!(
            table.abi(signature),
            Err(CallableSignatureError::Unresolved(signature))
        );
    }
}
