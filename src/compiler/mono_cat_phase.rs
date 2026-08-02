use crate::pcg::module::MonoCatModule;
use crate::structure_graph::StructureGraph;

/// Compiler-private payload shared by the implemented MonoCat typestates.
///
/// The module and the structure authority move together after
/// monomorphization. No phase wrapper exposes mutable or destructive access to
/// callers outside the validating compiler passes.
#[derive(Clone)]
pub(crate) struct MonoCatArtifact {
    module: MonoCatModule,
    structures: StructureGraph,
}

impl MonoCatArtifact {
    pub(crate) fn new(module: MonoCatModule, structures: StructureGraph) -> Self {
        Self { module, structures }
    }

    pub(crate) fn module(&self) -> &MonoCatModule {
        &self.module
    }

    pub(crate) fn structures(&self) -> &StructureGraph {
        &self.structures
    }

    pub(crate) fn module_mut(&mut self) -> &mut MonoCatModule {
        &mut self.module
    }

    pub(crate) fn parts_mut(&mut self) -> (&mut MonoCatModule, &mut StructureGraph) {
        (&mut self.module, &mut self.structures)
    }

    pub(crate) fn into_parts(self) -> (MonoCatModule, StructureGraph) {
        (self.module, self.structures)
    }
}

macro_rules! readonly_phase {
    ($name:ident) => {
        #[derive(Clone)]
        pub struct $name {
            artifact: MonoCatArtifact,
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter
                    .debug_struct(stringify!($name))
                    .finish_non_exhaustive()
            }
        }

        impl $name {
            pub fn module(&self) -> &MonoCatModule {
                self.artifact.module()
            }

            pub fn structures(&self) -> &StructureGraph {
                self.artifact.structures()
            }

            pub(crate) fn from_artifact(artifact: MonoCatArtifact) -> Self {
                Self { artifact }
            }

            pub(crate) fn into_artifact(self) -> MonoCatArtifact {
                self.artifact
            }
        }
    };
}

readonly_phase!(MonomorphizedMonoCatProgram);
readonly_phase!(EvidenceErasedMonoCatProgram);
readonly_phase!(SemanticallyTypedMonoCatProgram);

impl MonomorphizedMonoCatProgram {
    /// Packages the earliest raw artifact. This establishes no evidence,
    /// semantic-signature, target, or representation proof.
    pub fn from_parts(module: MonoCatModule, structures: StructureGraph) -> Self {
        Self::from_artifact(MonoCatArtifact::new(module, structures))
    }
}
