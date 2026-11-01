use crate::lir::module::LirModule;
use crate::lir::ownership_validator::OwnershipValidationReport;
use crate::lir::validator::LirValidator;
use std::fmt;

/// Consuming proof that structural and ownership validation succeeded.
///
/// The payload is deliberately private: storage legalization is the only pass
/// allowed to unwrap this state, so no caller can manufacture the proof or
/// continue mutating the validated LIR behind the legalizer's back.
#[must_use]
pub struct OwnershipValidatedLirModule {
    module: LirModule,
    ownership_report: OwnershipValidationReport,
}

impl OwnershipValidatedLirModule {
    pub fn validate(module: LirModule) -> anyhow::Result<Self> {
        let ownership_report = LirValidator::validate_with_report(&module)?;
        Ok(Self {
            module,
            ownership_report,
        })
    }

    pub fn module(&self) -> &LirModule {
        &self.module
    }

    pub fn selected_target(&self) -> &crate::compiler::target_layout::SelectedTarget {
        &self.module.selected_target
    }

    #[allow(dead_code)] // consumed by P8A's logical-to-backend cleanup mapping
    pub(crate) fn ownership_report(&self) -> &OwnershipValidationReport {
        &self.ownership_report
    }

    pub(crate) fn open_for_storage_legalization(
        self,
        access: crate::compiler::storage_legalizer::StorageLegalizationAccess,
    ) -> crate::compiler::storage_legalizer::StorageLegalizationInput {
        crate::compiler::storage_legalizer::StorageLegalizationInput::from_validated_parts(
            access,
            self.module,
            self.ownership_report,
        )
    }
}

impl fmt::Debug for OwnershipValidatedLirModule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OwnershipValidatedLirModule")
            .field("selected_target", self.selected_target())
            .field("function_count", &self.module.functions.len())
            .field(
                "ownership_report_count",
                &self.ownership_report.function_count(),
            )
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::function::LirFunction;
    use crate::lir::types::AbiSignature;
    use crate::pcg::arena::SourceAnchor;

    fn normalize_architecture_source(source: &str) -> String {
        source.replace("\r\n", "\n")
    }

    #[test]
    fn empty_module_seals_with_the_exact_empty_report() {
        let validated = OwnershipValidatedLirModule::validate(LirModule::new()).unwrap();
        assert_eq!(validated.module().functions.len(), 0);
        assert_eq!(validated.ownership_report().function_count(), 0);
        assert_eq!(
            validated.selected_target(),
            &validated.module().selected_target
        );
    }

    #[test]
    fn source_exposes_only_shared_inspection_and_the_storage_capability() {
        let source = normalize_architecture_source(include_str!("validated.rs"));
        let implementation = source
            .split_once("impl OwnershipValidatedLirModule {")
            .unwrap()
            .1
            .split_once("\n}")
            .unwrap()
            .0;
        assert!(!implementation.contains(concat!("fn into_", "inner")));
        assert!(!implementation.contains(concat!("fn into_", "parts")));
        assert!(!implementation.contains(concat!("fn module_", "mut")));
        assert!(!implementation.contains(concat!("fn report_", "mut")));
        assert!(implementation.contains("LirValidator::validate_with_report(&module)"));

        let storage =
            normalize_architecture_source(include_str!("../compiler/storage_legalizer.rs"));
        assert!(storage.contains("legalize_storage(\n    validated: OwnershipValidatedLirModule"));
        assert!(storage.contains("StorageLegalizationAccess { _private: () }"));
        assert!(!storage.contains("pub fn legalize_storage(\n    module: LirModule"));
    }

    #[test]
    fn source_architecture_checks_are_line_ending_portable() {
        let lf = "alpha\nbeta\ngamma\n";
        let crlf = "alpha\r\nbeta\r\ngamma\r\n";
        assert_eq!(
            normalize_architecture_source(lf),
            normalize_architecture_source(crlf)
        );
        assert!(normalize_architecture_source(crlf).contains("alpha\nbeta\ngamma"));
    }

    #[test]
    fn diagnostic_validation_does_not_authorize_a_later_mutated_module() {
        let mut module = LirModule::new();
        LirValidator::validate(&module).unwrap();
        module.functions.push(LirFunction::new_runtime_shim(
            "malformed_after_diagnostic_validation".into(),
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::Synthetic,
        ));

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            OwnershipValidatedLirModule::validate(module)
        }));
        assert!(outcome.is_ok());
        assert!(outcome.unwrap().is_err());
    }
}
