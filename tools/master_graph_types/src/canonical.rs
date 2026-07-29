//! Canonical, target-independent MasterGraph byte encoding.

use serde::{Deserialize, Serialize};
use std::fmt;

pub const HASH_FORMAT_VERSION: u32 = 1;
pub const SCHEMA_MAJOR: u32 = 1;
pub const SCHEMA_MINOR: u32 = 2;
const MAGIC: &[u8] = b"LOOM\0MASTERGRAPH\0";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableDigest(pub [u8; 32]);

impl StableDigest {
    pub const ZERO: Self = Self([0; 32]);

    pub fn hexadecimal(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

impl fmt::Display for StableDigest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.hexadecimal())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u16)]
pub enum CanonicalDomain {
    StructuredName = 1,
    SourceArtifact = 2,
    SemanticContent = 3,
    DeclarationKey = 4,
    DeclarationGroup = 5,
    DeclarationGroupMember = 6,
    SnapshotSemanticRoot = 7,
    SnapshotArtifact = 8,
    Proposition = 9,
    AlgebraicTheoryBundle = 10,
    TheoryOwnedChild = 11,
    OperationContent = 12,
    LawContent = 13,
    ValueSpaceContent = 14,
    MorphismContent = 15,
    AlgebraicModelContent = 16,
    InstantiatedProposition = 17,
    ConcreteModelBundle = 18,
    EvidenceContent = 19,
    FiniteCertificate = 20,
    ModelTypedEdges = 21,
    ResolutionOverlay = 22,
    SupportOverlay = 23,
    TheoryExtensionBundle = 24,
    TheoryMorphism = 25,
    TheoryFlattenedView = 26,
    ModelReduct = 27,
    FiniteIdentityCertificate = 28,
    ExtensionTypedEdges = 29,
}

impl CanonicalDomain {
    const fn tag(self) -> u16 {
        self as u16
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u16)]
pub enum StableHashAlgorithm {
    Sha256V1 = 1,
}

impl StableHashAlgorithm {
    const fn tag(self) -> u16 {
        self as u16
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StableNormalizationContractId(pub StableDigest);

impl StableNormalizationContractId {
    pub const MASTERGRAPH_V1_2: Self = Self(StableDigest([
        0x4c, 0x4f, 0x4f, 0x4d, 0x2d, 0x4d, 0x47, 0x2d, 0x56, 0x31, 0x2d, 0x32, 0x2d, 0x4e, 0x4f,
        0x52, 0x4d, 0x41, 0x4c, 0x49, 0x5a, 0x41, 0x54, 0x49, 0x4f, 0x4e, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x01,
    ]));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalEncodingLimits {
    pub maximum_bytes: u64,
    pub maximum_sequence_length: u64,
}

impl Default for CanonicalEncodingLimits {
    fn default() -> Self {
        Self {
            maximum_bytes: 64 * 1024 * 1024,
            maximum_sequence_length: 1_000_000,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CanonicalEncodingError {
    ByteLimitExceeded { requested: u64, maximum: u64 },
    SequenceLimitExceeded { requested: u64, maximum: u64 },
    LengthDoesNotFitU64,
    UnexpectedEnd,
    InvalidPreamble,
    InvalidTag { domain: &'static str, tag: u64 },
    InvalidUtf8,
}

#[derive(Clone, Debug)]
pub struct CanonicalReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
    limits: CanonicalEncodingLimits,
}

impl<'a> CanonicalReader<'a> {
    pub fn semantic(
        bytes: &'a [u8],
        expected_domain: CanonicalDomain,
        normalization: StableNormalizationContractId,
        limits: CanonicalEncodingLimits,
    ) -> Result<Self, CanonicalEncodingError> {
        let byte_len =
            u64::try_from(bytes.len()).map_err(|_| CanonicalEncodingError::LengthDoesNotFitU64)?;
        if byte_len > limits.maximum_bytes {
            return Err(CanonicalEncodingError::ByteLimitExceeded {
                requested: byte_len,
                maximum: limits.maximum_bytes,
            });
        }
        let mut reader = Self {
            bytes,
            cursor: 0,
            limits,
        };
        if reader.read_fixed(MAGIC.len())? != MAGIC
            || reader.read_u32()? != HASH_FORMAT_VERSION
            || reader.read_u32()? != SCHEMA_MAJOR
            || reader.read_u32()? != SCHEMA_MINOR
            || reader.read_digest()? != normalization.0
            || reader.read_u16()? != StableHashAlgorithm::Sha256V1.tag()
            || reader.read_u16()? != expected_domain.tag()
        {
            return Err(CanonicalEncodingError::InvalidPreamble);
        }
        Ok(reader)
    }

    pub fn artifact(
        bytes: &'a [u8],
        limits: CanonicalEncodingLimits,
    ) -> Result<Self, CanonicalEncodingError> {
        Self::semantic(
            bytes,
            CanonicalDomain::SnapshotArtifact,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            limits,
        )
    }

    pub fn read_fixed(&mut self, length: usize) -> Result<&'a [u8], CanonicalEncodingError> {
        let end = self
            .cursor
            .checked_add(length)
            .ok_or(CanonicalEncodingError::UnexpectedEnd)?;
        let value = self
            .bytes
            .get(self.cursor..end)
            .ok_or(CanonicalEncodingError::UnexpectedEnd)?;
        self.cursor = end;
        Ok(value)
    }

    pub fn read_u8(&mut self) -> Result<u8, CanonicalEncodingError> {
        Ok(self.read_fixed(1)?[0])
    }

    pub fn read_u16(&mut self) -> Result<u16, CanonicalEncodingError> {
        Ok(u16::from_le_bytes(
            self.read_fixed(2)?.try_into().expect("two bytes"),
        ))
    }

    pub fn read_u32(&mut self) -> Result<u32, CanonicalEncodingError> {
        Ok(u32::from_le_bytes(
            self.read_fixed(4)?.try_into().expect("four bytes"),
        ))
    }

    pub fn read_u64(&mut self) -> Result<u64, CanonicalEncodingError> {
        Ok(u64::from_le_bytes(
            self.read_fixed(8)?.try_into().expect("eight bytes"),
        ))
    }

    pub fn read_digest(&mut self) -> Result<StableDigest, CanonicalEncodingError> {
        Ok(StableDigest(
            self.read_fixed(32)?.try_into().expect("32 bytes"),
        ))
    }

    pub fn read_len(&mut self) -> Result<usize, CanonicalEncodingError> {
        let value = self.read_u64()?;
        if value > self.limits.maximum_sequence_length {
            return Err(CanonicalEncodingError::SequenceLimitExceeded {
                requested: value,
                maximum: self.limits.maximum_sequence_length,
            });
        }
        usize::try_from(value).map_err(|_| CanonicalEncodingError::LengthDoesNotFitU64)
    }

    pub fn read_bytes(&mut self) -> Result<&'a [u8], CanonicalEncodingError> {
        let length = self.read_len()?;
        self.read_fixed(length)
    }

    pub fn read_string(&mut self) -> Result<Box<str>, CanonicalEncodingError> {
        std::str::from_utf8(self.read_bytes()?)
            .map(Box::<str>::from)
            .map_err(|_| CanonicalEncodingError::InvalidUtf8)
    }

    pub fn is_finished(&self) -> bool {
        self.cursor == self.bytes.len()
    }
}

impl fmt::Display for CanonicalEncodingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for CanonicalEncodingError {}

#[derive(Clone, Debug)]
pub struct CanonicalWriter {
    bytes: Vec<u8>,
    limits: CanonicalEncodingLimits,
}

impl CanonicalWriter {
    pub fn semantic(
        domain: CanonicalDomain,
        normalization: StableNormalizationContractId,
        limits: CanonicalEncodingLimits,
    ) -> Result<Self, CanonicalEncodingError> {
        let mut writer = Self {
            bytes: Vec::new(),
            limits,
        };
        writer.write_fixed(MAGIC)?;
        writer.write_u32(HASH_FORMAT_VERSION)?;
        writer.write_u32(SCHEMA_MAJOR)?;
        writer.write_u32(SCHEMA_MINOR)?;
        writer.write_digest(normalization.0)?;
        writer.write_u16(StableHashAlgorithm::Sha256V1.tag())?;
        writer.write_u16(domain.tag())?;
        Ok(writer)
    }

    pub fn artifact(limits: CanonicalEncodingLimits) -> Result<Self, CanonicalEncodingError> {
        Self::semantic(
            CanonicalDomain::SnapshotArtifact,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            limits,
        )
    }

    fn reserve(&self, additional: usize) -> Result<(), CanonicalEncodingError> {
        let current = u64::try_from(self.bytes.len())
            .map_err(|_| CanonicalEncodingError::LengthDoesNotFitU64)?;
        let additional =
            u64::try_from(additional).map_err(|_| CanonicalEncodingError::LengthDoesNotFitU64)?;
        let requested = current
            .checked_add(additional)
            .ok_or(CanonicalEncodingError::LengthDoesNotFitU64)?;
        if requested > self.limits.maximum_bytes {
            return Err(CanonicalEncodingError::ByteLimitExceeded {
                requested,
                maximum: self.limits.maximum_bytes,
            });
        }
        Ok(())
    }

    pub fn write_fixed(&mut self, value: &[u8]) -> Result<(), CanonicalEncodingError> {
        self.reserve(value.len())?;
        self.bytes.extend_from_slice(value);
        Ok(())
    }

    pub fn write_u8(&mut self, value: u8) -> Result<(), CanonicalEncodingError> {
        self.write_fixed(&[value])
    }

    pub fn write_u16(&mut self, value: u16) -> Result<(), CanonicalEncodingError> {
        self.write_fixed(&value.to_le_bytes())
    }

    pub fn write_u32(&mut self, value: u32) -> Result<(), CanonicalEncodingError> {
        self.write_fixed(&value.to_le_bytes())
    }

    pub fn write_u64(&mut self, value: u64) -> Result<(), CanonicalEncodingError> {
        self.write_fixed(&value.to_le_bytes())
    }

    pub fn write_i64(&mut self, value: i64) -> Result<(), CanonicalEncodingError> {
        self.write_fixed(&value.to_le_bytes())
    }

    pub fn write_bool(&mut self, value: bool) -> Result<(), CanonicalEncodingError> {
        self.write_u8(u8::from(value))
    }

    pub fn write_digest(&mut self, value: StableDigest) -> Result<(), CanonicalEncodingError> {
        self.write_fixed(&value.0)
    }

    pub fn write_len(&mut self, value: usize) -> Result<(), CanonicalEncodingError> {
        let value =
            u64::try_from(value).map_err(|_| CanonicalEncodingError::LengthDoesNotFitU64)?;
        if value > self.limits.maximum_sequence_length {
            return Err(CanonicalEncodingError::SequenceLimitExceeded {
                requested: value,
                maximum: self.limits.maximum_sequence_length,
            });
        }
        self.write_u64(value)
    }

    pub fn write_bytes(&mut self, value: &[u8]) -> Result<(), CanonicalEncodingError> {
        self.write_len(value.len())?;
        self.write_fixed(value)
    }

    pub fn write_str(&mut self, value: &str) -> Result<(), CanonicalEncodingError> {
        self.write_bytes(value.as_bytes())
    }

    pub fn write_option<T>(
        &mut self,
        value: Option<&T>,
        encode: impl FnOnce(&T, &mut Self) -> Result<(), CanonicalEncodingError>,
    ) -> Result<(), CanonicalEncodingError> {
        match value {
            None => self.write_u8(0),
            Some(value) => {
                self.write_u8(1)?;
                encode(value, self)
            }
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }
}

pub trait CanonicallyEncode {
    fn encode_canonical(&self, writer: &mut CanonicalWriter) -> Result<(), CanonicalEncodingError>;
}

pub trait StableDigestAlgorithm: Send + Sync {
    fn identity(&self) -> StableHashAlgorithm;
    fn digest(&self, canonical_bytes: &[u8]) -> StableDigest;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Sha256V1;

impl StableDigestAlgorithm for Sha256V1 {
    fn identity(&self) -> StableHashAlgorithm {
        StableHashAlgorithm::Sha256V1
    }

    fn digest(&self, canonical_bytes: &[u8]) -> StableDigest {
        StableDigest(sha256(canonical_bytes))
    }
}

pub fn sha256(input: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state = [
        0x6a09e667_u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (input.len() as u64).wrapping_mul(8);
    let mut message = input.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in message.chunks_exact(64) {
        let mut words = [0_u32; 64];
        for (index, bytes) in chunk.chunks_exact(4).enumerate() {
            words[index] = u32::from_be_bytes(bytes.try_into().expect("four bytes"));
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for index in 0..64 {
            let sum1 = h
                .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
                .wrapping_add((e & f) ^ ((!e) & g))
                .wrapping_add(K[index])
                .wrapping_add(words[index]);
            let sum0 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
                .wrapping_add((a & b) ^ (a & c) ^ (b & c));
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(sum1);
            d = c;
            c = b;
            b = a;
            a = sum0.wrapping_add(sum1);
        }
        for (slot, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut output = [0_u8; 32];
    for (chunk, word) in output.chunks_exact_mut(4).zip(state) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_standard_vectors() {
        assert_eq!(
            StableDigest(sha256(b"abc")).hexadecimal(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn canonical_writer_uses_fixed_little_endian_bytes() {
        let mut writer = CanonicalWriter::semantic(
            CanonicalDomain::SemanticContent,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            CanonicalEncodingLimits::default(),
        )
        .unwrap();
        let prefix = writer.as_bytes().len();
        writer.write_u16(0x1234).unwrap();
        writer.write_u32(0x1234_5678).unwrap();
        writer.write_u64(0x0123_4567_89ab_cdef).unwrap();
        assert_eq!(
            &writer.as_bytes()[prefix..],
            &[
                0x34, 0x12, 0x78, 0x56, 0x34, 0x12, 0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01,
            ]
        );
    }

    #[test]
    fn strings_sequences_and_options_have_explicit_boundaries() {
        let mut writer = CanonicalWriter::semantic(
            CanonicalDomain::SemanticContent,
            StableNormalizationContractId::MASTERGRAPH_V1_2,
            CanonicalEncodingLimits::default(),
        )
        .unwrap();
        let prefix = writer.as_bytes().len();
        writer.write_str("é").unwrap();
        writer.write_len(0).unwrap();
        writer.write_option::<u8>(None, |_, _| Ok(())).unwrap();
        writer
            .write_option(Some(&7_u8), |value, writer| writer.write_u8(*value))
            .unwrap();
        assert_eq!(
            &writer.as_bytes()[prefix..],
            &[
                2, 0, 0, 0, 0, 0, 0, 0, 0xc3, 0xa9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 7
            ]
        );
    }
}
