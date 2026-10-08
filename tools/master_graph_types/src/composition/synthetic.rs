//! The B1a synthetic source profile and its independent source census (CONTRACT section 4 step 6).
//!
//! A synthetic declaration's source artifact is ASCII text in the closed grammar below. Selection
//! parses it independently of the builder. Templates come from a fixed vocabulary of canonical
//! template bodies (data, not builder syntax), and the selected structure's complete canonical bytes
//! are written here byte by byte. Source fidelity (`reconstruct::check_source_fidelity`) then
//! requires the declaration's anchor, name and structure to equal what the source selects.
//!
//! Grammar: LF-terminated lines, tokens separated by single spaces, no other whitespace.
//!
//! ```text
//! MG-COMP-1 synthetic source 1
//! name <segment>...
//! universes <count>
//! sort <template> <universe>...
//! operation <template> <universe>... ; <sort slot>...
//! law <template> <universe>... ; <sort slot>... ; <operation slot>...
//! ```
//!
//! Sort, operation and law lines appear in that order, each kind any number of times. A universe is
//! `Z` (zero) or `P<n>` (parameter n). Numbers are decimal `u32` without sign or leading zeros. Name
//! segments are printable ASCII without spaces. A different first line is an unsupported rule.

use super::CompositionError;
use super::meter::{Account, Debit, Event};
use super::wire::{self, DIGEST_BYTES, Domain, HEADER_BYTES, Key, REFERENCE_BYTES, Region, Sha256};

/// The profile line, the only supported synthetic source rule.
pub const SYNTHETIC_PROFILE_LINE: &[u8] = b"MG-COMP-1 synthetic source 1";

/// SHA-256 of `SYNTHETIC_PROFILE_LINE`: the profile identity a fidelity receipt binds.
pub const SYNTHETIC_PROFILE_ID: [u8; DIGEST_BYTES] = [
    0xf3, 0x2a, 0x65, 0xca, 0xad, 0xe5, 0x22, 0x70, 0xe0, 0x08, 0xf5, 0xcd, 0xb0, 0xc3, 0x84, 0xc1,
    0x23, 0xc7, 0x4d, 0x7a, 0xe5, 0x16, 0x1a, 0x22, 0xe5, 0xf0, 0xa1, 0x0c, 0x66, 0x70, 0x3a, 0xf2,
];

/// The closed v1 vocabulary: source name, template domain and canonical template body (the bytes after the
/// 55-byte header), as fixed data. These are the paper-vector bodies; no builder syntax produces them.
const VOCABULARY: [(&[u8], Domain, &[u8]); 6] = [
    (b"Tsort", Domain::SortTemplate, &[1, 0, 0, 0, 2, 0, 0, 0, 0]),
    (
        b"Tmul",
        Domain::OperationTemplate,
        &[
            1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 1,
        ],
    ),
    (
        b"Tone",
        Domain::OperationTemplate,
        &[
            1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            1,
        ],
    ),
    (
        b"Tassoc",
        Domain::LawTemplate,
        &[
            1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2,
            0, 0, 0,
        ],
    ),
    (
        b"Tleft",
        Domain::LawTemplate,
        &[
            1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    ),
    (
        b"Tright",
        Domain::LawTemplate,
        &[
            1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    ),
];

/// The independent census of one synthetic source artifact: the exact source binding, the encoded
/// name it declares, and the complete canonical bytes of the structure it selects. Only
/// `select_synthetic_source` constructs it; its bytes stay charged until `release`.
///
/// ```compile_fail
/// use master_graph_types::composition::SourceSelection;
/// let _forged = SourceSelection {
///     source_digest: [0; 32],
///     source_length: 0,
///     name: Vec::new(),
///     structure: Vec::new(),
///     populations: [0, 0, 0],
///     footprint: 0,
/// };
/// ```
#[derive(Debug)]
pub struct SourceSelection {
    source_digest: [u8; DIGEST_BYTES],
    source_length: u64,
    name: Vec<u8>,
    structure: Vec<u8>,
    populations: [u64; 3],
    footprint: u64,
}

impl SourceSelection {
    pub fn source_digest(&self) -> [u8; DIGEST_BYTES] {
        self.source_digest
    }

    pub fn source_length(&self) -> u64 {
        self.source_length
    }

    /// The declared name, encoded as `V(NameSegment)`.
    pub fn name_bytes(&self) -> &[u8] {
        &self.name
    }

    /// The selected structure's complete `E` bytes.
    pub fn structure_bytes(&self) -> &[u8] {
        &self.structure
    }

    pub fn populations(&self) -> [u64; 3] {
        self.populations
    }

    pub fn release(self, account: &mut Account) {
        account.release(self.footprint);
    }
}

/// What the first pass learns: the populations and the exact sizes of the encoded name and structure
/// body.
struct Plan {
    populations: [u64; 3],
    name_bytes: u64,
    body_bytes: u64,
}

/// The second pass's destinations and the first pass's populations (for the section counts).
struct Output<'r> {
    name: &'r mut Region,
    structure: &'r mut Region,
    populations: [u64; 3],
    section: usize,
}

impl Output<'_> {
    /// Writes the population counts of every section before `kind` not yet written.
    fn advance(&mut self, kind: usize) {
        while self.section < kind {
            self.section += 1;
            self.structure
                .append(&self.populations[self.section].to_le_bytes());
        }
    }
}

/// Selects the structure an exact synthetic source artifact declares, independently of the builder.
///
/// Events:
/// 1. `SourceSelectHash`: the whole source is read and hashed (R n, H n).
/// 2. A sizing pass: one `SourceLineScan` that prices line discovery over the whole source (W n,
///    R n) before any search, then one `SourceParseRead` per line, which tokenizes it twice (W and R
///    `2 * (len + 1)`).
/// 3. Two `SourceReserve` regions (name and structure), and one `SourceWrite` (O for both).
/// 4. A writing pass with the same scan and per-line charges again, which also hashes each
///    referenced vocabulary template (`SourceTemplateHash`, H `55 + body`).
pub fn select_synthetic_source(
    source: &[u8],
    account: &mut Account,
) -> Result<SourceSelection, CompositionError> {
    let source_digest = wire::hash_input(account, Event::SourceSelectHash, source)?;
    let plan = scan(source, account, None)?;
    let name_size = plan.name_bytes as usize;
    let structure_size = HEADER_BYTES + plan.body_bytes as usize;
    let mut name = Region::allocate(account, Event::SourceReserve, name_size)?;
    let mut structure = match Region::allocate(account, Event::SourceReserve, structure_size) {
        Ok(region) => region,
        Err(error) => {
            name.release(account);
            return Err(error);
        }
    };
    let written = account
        .charge(
            Event::SourceWrite,
            Debit {
                work: 1,
                output: (name_size + structure_size) as u64,
                ..Debit::NONE
            },
        )
        .map_err(CompositionError::from)
        .and_then(|()| {
            structure.append(&wire::header(Domain::Structure));
            let output = Output {
                name: &mut name,
                structure: &mut structure,
                populations: plan.populations,
                section: 0,
            };
            scan(source, account, Some(output))
        });
    if let Err(error) = written {
        name.release(account);
        structure.release(account);
        return Err(error);
    }
    debug_assert_eq!(name.as_slice().len(), name_size);
    debug_assert_eq!(structure.as_slice().len(), structure_size);
    Ok(SourceSelection {
        source_digest,
        source_length: source.len() as u64,
        name: name.into_bytes(),
        structure: structure.into_bytes(),
        populations: plan.populations,
        footprint: (name_size + structure_size) as u64,
    })
}

fn syntax(line: u64) -> CompositionError {
    CompositionError::SourceSyntax { line }
}

/// Decimal `u32`: no sign, no leading zeros, no overflow.
fn number(token: &[u8], line: u64) -> Result<u32, CompositionError> {
    if token.is_empty() || (token.len() > 1 && token[0] == b'0') {
        return Err(syntax(line));
    }
    let mut value: u32 = 0;
    for &byte in token {
        if !byte.is_ascii_digit() {
            return Err(syntax(line));
        }
        value = value
            .checked_mul(10)
            .and_then(|value| value.checked_add(u32::from(byte - b'0')))
            .ok_or(syntax(line))?;
    }
    Ok(value)
}

/// `Z` encodes as `U8(0)`; `P<n>` as `U8(2) || U32(n)`. Returns the encoded size, writing it if asked.
fn universe(token: &[u8], line: u64, out: Option<&mut Region>) -> Result<u64, CompositionError> {
    if token == b"Z" {
        if let Some(out) = out {
            out.append(&[0]);
        }
        return Ok(1);
    }
    if token.len() >= 2 && token[0] == b'P' {
        let index = number(&token[1..], line)?;
        if let Some(out) = out {
            out.append(&[2]);
            out.append(&index.to_le_bytes());
        }
        return Ok(5);
    }
    Err(syntax(line))
}

/// Looks up a vocabulary template allowed for this occurrence kind.
fn vocabulary(token: &[u8], domain: Domain, line: u64) -> Result<&'static [u8], CompositionError> {
    VOCABULARY
        .iter()
        .find(|(name, entry, _)| *name == token && *entry == domain)
        .map(|(_, _, body)| *body)
        .ok_or(syntax(line))
}

/// Hashes one vocabulary template as `E(domain, body)` (fixed data: H only).
fn template_key(
    account: &mut Account,
    domain: Domain,
    body: &[u8],
) -> Result<Key, CompositionError> {
    account.charge(
        Event::SourceTemplateHash,
        Debit {
            work: 1,
            hashed: (HEADER_BYTES + body.len()) as u64,
            ..Debit::NONE
        },
    )?;
    let mut hasher = Sha256::new();
    hasher.update(&wire::header(domain));
    hasher.update(body);
    Ok(Key {
        domain,
        digest: hasher.finish(),
    })
}

fn scan(
    source: &[u8],
    account: &mut Account,
    mut output: Option<Output<'_>>,
) -> Result<Plan, CompositionError> {
    let mut plan = Plan {
        populations: [0; 3],
        name_bytes: 0,
        body_bytes: 4 + 3 * 8,
    };
    // Line discovery reads every byte once to find its LF. It is priced in full before any search,
    // including a malformed tail that ends without an LF (`SourceLineScan`: W n, R n).
    let size = source.len() as u64;
    account.charge(
        Event::SourceLineScan,
        Debit {
            work: size,
            read: size,
            ..Debit::NONE
        },
    )?;
    let mut position = 0;
    let mut line_number = 0_u64;
    let mut kind_section = 0_usize;
    while position < source.len() {
        line_number += 1;
        let end = source[position..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map(|offset| position + offset)
            .ok_or(syntax(line_number))?;
        let line = &source[position..end];
        let traffic = 2 * (line.len() as u64 + 1);
        account.charge(
            Event::SourceParseRead,
            Debit {
                work: traffic,
                read: traffic,
                ..Debit::NONE
            },
        )?;
        position = end + 1;
        match line_number {
            1 => {
                if line != SYNTHETIC_PROFILE_LINE {
                    return Err(CompositionError::UnsupportedSourceRule);
                }
            }
            2 => name_line(line, line_number, &mut plan, output.as_mut())?,
            3 => {
                let mut tokens = line.split(|byte| *byte == b' ');
                if tokens.next() != Some(&b"universes"[..]) {
                    return Err(syntax(line_number));
                }
                let count = number(tokens.next().ok_or(syntax(line_number))?, line_number)?;
                if tokens.next().is_some() {
                    return Err(syntax(line_number));
                }
                if let Some(out) = output.as_mut() {
                    out.structure.append(&count.to_le_bytes());
                    out.structure.append(&out.populations[0].to_le_bytes());
                }
            }
            _ => {
                let kind = occurrence_line(
                    account,
                    line,
                    line_number,
                    kind_section,
                    &mut plan,
                    output.as_mut(),
                )?;
                kind_section = kind;
            }
        }
    }
    if line_number < 3 {
        return Err(syntax(line_number + 1));
    }
    if let Some(out) = output.as_mut() {
        out.advance(2);
    }
    Ok(plan)
}

fn name_line(
    line: &[u8],
    line_number: u64,
    plan: &mut Plan,
    output: Option<&mut Output<'_>>,
) -> Result<(), CompositionError> {
    let mut tokens = line.split(|byte| *byte == b' ');
    if tokens.next() != Some(&b"name"[..]) {
        return Err(syntax(line_number));
    }
    let mut count = 0_u64;
    let mut size = 8_u64;
    for token in tokens.clone() {
        if token.is_empty() || !token.iter().all(|byte| byte.is_ascii_graphic()) {
            return Err(syntax(line_number));
        }
        count += 1;
        size += 1 + 8 + token.len() as u64;
    }
    if count == 0 {
        return Err(syntax(line_number));
    }
    plan.name_bytes = size;
    if let Some(out) = output {
        out.name.append(&count.to_le_bytes());
        for token in tokens {
            out.name.append(&[0]);
            out.name.append(&(token.len() as u64).to_le_bytes());
            out.name.append(token);
        }
    }
    Ok(())
}

/// One occurrence line. Returns its kind (0 sort, 1 operation, 2 law), which must not precede the
/// previous line's kind.
fn occurrence_line(
    account: &mut Account,
    line: &[u8],
    line_number: u64,
    previous: usize,
    plan: &mut Plan,
    output: Option<&mut Output<'_>>,
) -> Result<usize, CompositionError> {
    let mut tokens = line.split(|byte| *byte == b' ');
    let (kind, domain, groups) = match tokens.next() {
        Some(b"sort") => (0, Domain::SortTemplate, 1),
        Some(b"operation") => (1, Domain::OperationTemplate, 2),
        Some(b"law") => (2, Domain::LawTemplate, 3),
        _ => return Err(syntax(line_number)),
    };
    if kind < previous {
        return Err(syntax(line_number));
    }
    let body = vocabulary(
        tokens.next().ok_or(syntax(line_number))?,
        domain,
        line_number,
    )?;
    // Counting pass over the rest of the line: group sizes and the encoded size.
    let mut sizes = [0_u64; 3];
    let mut group = 0;
    let mut encoded = REFERENCE_BYTES as u64 + 8 * groups as u64;
    for token in tokens.clone() {
        if token == b";" {
            group += 1;
            if group >= groups {
                return Err(syntax(line_number));
            }
            continue;
        }
        encoded += if group == 0 {
            universe(token, line_number, None)?
        } else {
            number(token, line_number)?;
            4
        };
        sizes[group] += 1;
    }
    if group + 1 != groups {
        return Err(syntax(line_number));
    }
    plan.populations[kind] += 1;
    plan.body_bytes += encoded;
    let Some(out) = output else {
        return Ok(kind);
    };
    // Writing pass: R(template), then each group as a counted vector.
    out.advance(kind);
    let key = template_key(account, domain, body)?;
    out.structure.append(&key.reference());
    let mut group = 0;
    out.structure.append(&sizes[0].to_le_bytes());
    for token in tokens {
        if token == b";" {
            group += 1;
            out.structure.append(&sizes[group].to_le_bytes());
            continue;
        }
        if group == 0 {
            universe(token, line_number, Some(&mut *out.structure))?;
        } else {
            out.structure
                .append(&number(token, line_number)?.to_le_bytes());
        }
    }
    Ok(kind)
}
