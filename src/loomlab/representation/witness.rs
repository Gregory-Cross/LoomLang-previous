use crate::loomlab::fingerprint::{StableCertificateHash, StableWitnessHash};
use crate::loomlab::ids::RepresentationAdapterId;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum RepresentationEvidence {
    ConstructionChecked,
    RoundTripChecked {
        witness: StableWitnessHash,
    },
    LawSetChecked {
        certificate: StableCertificateHash,
    },
    ExhaustivelyCheckedFiniteDomain {
        cases: usize,
    },
    CertificateChecked {
        certificate_hash: StableCertificateHash,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum RepresentationRejection {
    PreconditionsFailed { reason: String },
    WitnessRejected { reason: String },
    BudgetExcluded,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum RepresentationAdmission {
    Candidate,
    Admitted { evidence: RepresentationEvidence },
    Rejected { reason: RepresentationRejection },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum ProvenanceInputKind {
    InstanceData,
    AdmittedRepresentation,
    CatalogDeclaration,
    OracleOnly,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProvenanceInput {
    pub kind: ProvenanceInputKind,
    pub fingerprint: StableWitnessHash,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RepresentationProvenance {
    pub adapter: Option<RepresentationAdapterId>,
    pub adapter_fingerprint: Option<crate::loomlab::fingerprint::StableAdapterFingerprint>,
    pub parents: Box<[crate::loomlab::fingerprint::StableRepresentationHash]>,
    pub inputs: Box<[ProvenanceInput]>,
}

impl RepresentationProvenance {
    pub fn root() -> Self {
        Self {
            adapter: None,
            adapter_fingerprint: None,
            parents: Box::new([]),
            inputs: Box::new([]),
        }
    }
}

/// Implements `impl:LAB-REP-WITNESS`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum RepresentationWitness {
    Construction {
        hash: StableWitnessHash,
    },
    RoundTrip {
        forward: StableWitnessHash,
        inverse: StableWitnessHash,
        checked_cases: usize,
    },
    Reconstruction {
        hash: StableWitnessHash,
    },
    LawSet {
        certificate: StableCertificateHash,
    },
    Distortion {
        notion: String,
        numerator: u64,
        denominator: u64,
        hash: StableWitnessHash,
    },
    SolutionCorrespondence {
        hash: StableWitnessHash,
    },
}
