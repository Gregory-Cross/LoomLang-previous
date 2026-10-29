//! PROPOSED: Canonical protocol hashing, separate from Loom semantic identities.
//! Protocol tokens are hashed verbatim: embedded pipes are never escaped.

mod sha256;

pub type Digest = [u8; 32];
pub const MAX_SHA_BYTES: u64 = u64::MAX / 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdentityError {
    NonCanonicalAscii,
    LengthOverflow,
    InvalidPermutationKey,
}

#[derive(Clone)]
pub struct CanonicalSha256 {
    inner: sha256::Sha256,
    bytes: u64,
}

impl Default for CanonicalSha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl CanonicalSha256 {
    pub fn new() -> Self {
        Self {
            inner: sha256::Sha256::new(),
            bytes: 0,
        }
    }

    /// Reject before mutating the digest if its unsigned bit length cannot fit.
    pub fn update(&mut self, bytes: &[u8]) -> Result<(), IdentityError> {
        let length = u64::try_from(bytes.len()).map_err(|_| IdentityError::LengthOverflow)?;
        let total = self
            .bytes
            .checked_add(length)
            .ok_or(IdentityError::LengthOverflow)?;
        if total > MAX_SHA_BYTES {
            return Err(IdentityError::LengthOverflow);
        }
        self.inner.update(bytes);
        self.bytes = total;
        Ok(())
    }

    pub fn finish(self) -> Digest {
        self.inner.finish()
    }
}

pub fn sha256(bytes: &[u8]) -> Result<Digest, IdentityError> {
    let mut h = CanonicalSha256::new();
    h.update(bytes)?;
    Ok(h.finish())
}

/// Each component is nonempty visible ASCII. Pipes inside a frozen token stay
/// literal; callers supply protocol-defined fields, never an escaping grammar.
pub fn ascii_fields(fields: &[&str]) -> Result<Digest, IdentityError> {
    if fields.is_empty() {
        return Err(IdentityError::NonCanonicalAscii);
    }
    for field in fields {
        if field.is_empty() || !field.bytes().all(|b| (b'!'..=b'~').contains(&b)) {
            return Err(IdentityError::NonCanonicalAscii);
        }
    }
    let mut h = CanonicalSha256::new();
    for (i, field) in fields.iter().enumerate() {
        if i != 0 {
            h.update(b"|")?;
        }
        h.update(field.as_bytes())?;
    }
    Ok(h.finish())
}

pub fn first_u64(digest: Digest) -> u64 {
    u64::from_be_bytes(digest[..8].try_into().expect("eight digest bytes"))
}

pub fn generator_seed(base_id: &str) -> Result<u64, IdentityError> {
    Ok(first_u64(ascii_fields(&[base_id, "generator"])?))
}

pub fn start_priority(base_id: &str, vertex: u64) -> Result<Digest, IdentityError> {
    ascii_fields(&[base_id, "start", &vertex.to_string()])
}

pub fn random_pair_priority(base_id: &str, u: u64, v: u64) -> Result<Digest, IdentityError> {
    ascii_fields(&[base_id, "random", &u.to_string(), &v.to_string()])
}

pub fn random_move_priority(
    base_id: &str,
    restart: u64,
    pass: u64,
    i: u64,
    j: u64,
) -> Result<Digest, IdentityError> {
    ascii_fields(&[
        base_id,
        "2opt",
        &restart.to_string(),
        &pass.to_string(),
        &i.to_string(),
        &j.to_string(),
    ])
}

pub fn permutation_priority(hex_key: &str, original_vertex: u64) -> Result<Digest, IdentityError> {
    if hex_key.len() != 64
        || !hex_key
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(IdentityError::InvalidPermutationKey);
    }
    ascii_fields(&[hex_key, &original_vertex.to_string()])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Track {
    Work,
    Wall,
}

impl Track {
    pub fn token(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Wall => "wall",
        }
    }
}

pub fn timing_priority(base_id: &str, track: Track, method: &str) -> Result<Digest, IdentityError> {
    ascii_fields(&[base_id, "timing", track.token(), method])
}

pub fn track_priority(base_id: &str, track: Track) -> Result<Digest, IdentityError> {
    ascii_fields(&[base_id, track.token()])
}

#[cfg(test)]
mod tests;
