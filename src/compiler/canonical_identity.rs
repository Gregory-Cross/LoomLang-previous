//! Narrow bytes-first support for stable semantic identities.
//!
//! This is deliberately not a serialization framework. Callers manually
//! construct their versioned canonical byte protocol, then retain those bytes
//! alongside a domain-separated digest.

use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalIdentity {
    canonical_encoding: Box<[u8]>,
    stable_digest: StableCandidateFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CanonicalIdentityError {
    #[error("stored canonical bytes no longer reproduce the stored stable digest")]
    CorruptStableIdentity,
    #[error("one stable digest identifies unequal canonical semantic bytes")]
    StableHashCollision,
}

pub trait CanonicalSemanticEncode {
    fn encode_canonical(&self, output: &mut Vec<u8>);
}

impl CanonicalIdentity {
    pub fn from_encoding<T: CanonicalSemanticEncode + ?Sized>(
        domain: &'static str,
        value: &T,
    ) -> Self {
        let mut bytes = Vec::new();
        value.encode_canonical(&mut bytes);
        Self::from_canonical_bytes(domain, bytes.into_boxed_slice())
    }

    pub fn from_canonical_bytes(domain: &'static str, canonical_encoding: Box<[u8]>) -> Self {
        let stable_digest = digest_canonical_bytes(domain, &canonical_encoding);
        Self {
            canonical_encoding,
            stable_digest,
        }
    }

    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_digest(&self) -> StableCandidateFingerprint {
        self.stable_digest
    }

    pub fn validate_integrity(&self, domain: &'static str) -> Result<(), CanonicalIdentityError> {
        if digest_canonical_bytes(domain, &self.canonical_encoding) != self.stable_digest {
            return Err(CanonicalIdentityError::CorruptStableIdentity);
        }
        Ok(())
    }

    pub fn collision_checked_match(&self, other: &Self) -> Result<bool, CanonicalIdentityError> {
        if self.stable_digest != other.stable_digest {
            return Ok(false);
        }
        if self.canonical_encoding != other.canonical_encoding {
            return Err(CanonicalIdentityError::StableHashCollision);
        }
        Ok(true)
    }
}

pub fn digest_canonical_bytes(
    domain: &'static str,
    canonical_encoding: &[u8],
) -> StableCandidateFingerprint {
    let mut writer = StableHashWriter::new(domain);
    writer.write_len(canonical_encoding.len());
    for byte in canonical_encoding {
        writer.write_u8(*byte);
    }
    writer.finish()
}

pub fn encode_len(output: &mut Vec<u8>, len: usize) {
    output.extend_from_slice(&(len as u64).to_le_bytes());
}

pub fn encode_bytes(output: &mut Vec<u8>, bytes: &[u8]) {
    encode_len(output, bytes.len());
    output.extend_from_slice(bytes);
}

pub fn encode_fingerprint(output: &mut Vec<u8>, fingerprint: StableCandidateFingerprint) {
    for lane in fingerprint.0 {
        output.extend_from_slice(&lane.to_le_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        protocol: u32,
        payload: Box<[u8]>,
    }

    impl CanonicalSemanticEncode for Fixture {
        fn encode_canonical(&self, output: &mut Vec<u8>) {
            output.extend_from_slice(&self.protocol.to_le_bytes());
            encode_bytes(output, &self.payload);
        }
    }

    #[test]
    fn bytes_are_authoritative_and_digest_is_reconstructable() {
        let fixture = Fixture {
            protocol: 7,
            payload: Box::from([1, 2, 3]),
        };
        let identity =
            CanonicalIdentity::from_encoding("loom.test.canonical-identity.v1", &fixture);
        assert_eq!(
            identity.canonical_encoding(),
            &[7, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3]
        );
        assert_eq!(
            identity.stable_digest(),
            digest_canonical_bytes(
                "loom.test.canonical-identity.v1",
                identity.canonical_encoding()
            )
        );
        assert_eq!(
            identity.validate_integrity("loom.test.canonical-identity.v1"),
            Ok(())
        );
    }

    #[test]
    fn equal_digest_never_authorizes_unequal_bytes() {
        let left = CanonicalIdentity {
            canonical_encoding: Box::from([1]),
            stable_digest: StableCandidateFingerprint([9; 4]),
        };
        let right = CanonicalIdentity {
            canonical_encoding: Box::from([2]),
            stable_digest: StableCandidateFingerprint([9; 4]),
        };
        assert_eq!(
            left.collision_checked_match(&right),
            Err(CanonicalIdentityError::StableHashCollision)
        );
    }
}
