//! Versioned, domain-separated LoomLab identities.

use serde::{Deserialize, Serialize};

pub const LOOMLAB_REPRESENTATION_FINGERPRINT_VERSION: u32 = 1;

macro_rules! stable_identity {
    ($name:ident) => {
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        pub struct $name(pub StableFingerprint);

        impl $name {
            pub fn hexadecimal(self) -> String {
                self.0.hexadecimal()
            }
        }
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableFingerprint(pub [u64; 4]);

impl StableFingerprint {
    pub fn hexadecimal(self) -> String {
        self.0.iter().map(|lane| format!("{lane:016x}")).collect()
    }

    pub(crate) fn write_canonical(self, writer: &mut StableHashWriter) {
        for lane in self.0 {
            writer.write_u64(lane);
        }
    }
}

stable_identity!(StableProblemHash);
stable_identity!(StableProblemFamilyFingerprint);
stable_identity!(StableRepresentationSchemaFingerprint);
stable_identity!(StableArtifactHash);
stable_identity!(StableRepresentationHash);
stable_identity!(StableRepresentationGraphHash);
stable_identity!(StableAdapterFingerprint);
stable_identity!(StableWitnessHash);
stable_identity!(StableCertificateHash);
stable_identity!(StableCatalogHash);
stable_identity!(StableMetricSnapshotHash);
stable_identity!(StableExperimentHash);
stable_identity!(StableResearchEventHash);
stable_identity!(StableToolConfigFingerprint);
stable_identity!(StableCorpusHash);
stable_identity!(StableParameterManifestHash);
stable_identity!(StableGeneratorVersion);
stable_identity!(StableObservationDomainHash);
stable_identity!(StableReadinessReportHash);
stable_identity!(StableDecisionOperatorFingerprint);
stable_identity!(StableDecisionVocabularyHash);
stable_identity!(StableExecutorInstanceFingerprint);
stable_identity!(StableStateFingerprint);
stable_identity!(SemanticStateFingerprint);
stable_identity!(ExecutionSnapshotFingerprint);
stable_identity!(MetricObservationBundleFingerprint);
stable_identity!(MetricInterventionId);
stable_identity!(DynamicMetricReportHash);
stable_identity!(StablePolicyFingerprint);
stable_identity!(StableMetricRegistryFingerprint);
stable_identity!(StableFoldManifestHash);
stable_identity!(StableFoldHash);
stable_identity!(StablePolicyReportHash);
stable_identity!(StableAlgorithmId);
stable_identity!(StableFoldResultHash);
stable_identity!(StableAggregateResultHash);
stable_identity!(StablePolicyEvaluationCertificateHash);
stable_identity!(StableSymmetryAuditHash);
stable_identity!(StableB2dReportHash);
stable_identity!(StableMetricContractHash);
stable_identity!(StablePolicyGrammarManifestHash);
stable_identity!(StablePolicySelectionProfileHash);
stable_identity!(StablePolicyCacheNamespaceHash);
stable_identity!(StableB3rReportHash);
stable_identity!(StablePolicyInvarianceAuditHash);
stable_identity!(StableSanitizedRunHash);
stable_identity!(StableSanitizedFoldHash);
stable_identity!(StableSanitizedAggregateHash);
stable_identity!(StableSanitizedEvaluationCertificateHash);
stable_identity!(StableSanitizedReportHash);
stable_identity!(StableExecutorSemanticsId);
stable_identity!(StableWorkContractId);
stable_identity!(StableDecisionTraceFingerprint);
stable_identity!(StableB3rExperimentHash);
stable_identity!(StableB3rInstanceShardHash);
stable_identity!(StableB3rPolicyAuditHash);
stable_identity!(StableB3rRunRecordHash);
stable_identity!(StableB3rLedgerRoot);
stable_identity!(StableB3rSummaryHash);
stable_identity!(StableB3rCertificateRoot);
stable_identity!(StableB3rSemanticBundleRoot);
stable_identity!(StableB3rCompleteManifestHash);

pub fn semantic_identity(domain: &'static str, name: &str) -> StableFingerprint {
    let mut writer = StableHashWriter::new(domain);
    writer.write_u32(LOOMLAB_REPRESENTATION_FINGERPRINT_VERSION);
    writer.write_str(name);
    writer.finish()
}

pub(crate) fn writer(domain: &'static str) -> StableHashWriter {
    let mut writer = StableHashWriter::new(domain);
    writer.write_u32(LOOMLAB_REPRESENTATION_FINGERPRINT_VERSION);
    writer
}

#[derive(Clone)]
pub(crate) struct StableHashWriter {
    lanes: [u64; 4],
}

impl StableHashWriter {
    pub(crate) fn new(domain: &str) -> Self {
        let mut this = Self {
            lanes: [
                0xcbf29ce484222325,
                0x84222325cbf29ce4,
                0x9e3779b185ebca87,
                0xd6e8feb86659fd93,
            ],
        };
        this.write_str(domain);
        this
    }

    fn write(&mut self, bytes: &[u8]) {
        const PRIMES: [u64; 4] = [0x100000001b3, 0x100000001c9, 0x100000001e7, 0x10000000233];
        for byte in bytes {
            for (lane, prime) in self.lanes.iter_mut().zip(PRIMES) {
                *lane ^= u64::from(*byte);
                *lane = lane.wrapping_mul(prime);
            }
        }
    }

    pub(crate) fn write_u8(&mut self, value: u8) {
        self.write(&[value]);
    }

    pub(crate) fn write_u32(&mut self, value: u32) {
        self.write(&value.to_le_bytes());
    }

    pub(crate) fn write_u64(&mut self, value: u64) {
        self.write(&value.to_le_bytes());
    }

    pub(crate) fn write_len(&mut self, value: usize) {
        self.write_u64(value.try_into().unwrap_or(u64::MAX));
    }

    pub(crate) fn write_str(&mut self, value: &str) {
        self.write_len(value.len());
        self.write(value.as_bytes());
    }

    pub(crate) fn finish(self) -> StableFingerprint {
        StableFingerprint(self.lanes)
    }
}
