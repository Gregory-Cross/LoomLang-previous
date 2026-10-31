//! SOURCE: Offline fixed CORE-1 comparison. Own cursors/frame/receipt grammar, no product decoder.
//! SHA256 is a shared primitive. Native reconstruct is a supplementary independent type checker.
mod content;
mod receipt;
#[cfg(test)]
mod tests;
use master_graph_types::composition::{
    Account, ContentPool, Domain, Limits, reconstruct, wire::Sha256,
};
use std::{collections::BTreeMap, fmt, fs::File, io::Read, path::Path};

#[derive(Debug)]
pub(super) enum Error {
    Format(&'static str),
    Mismatch(&'static str),
    Bound(&'static str),
    Native(String),
    Io(std::io::Error),
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(s) => write!(f, "format: {s}"),
            Self::Mismatch(s) => write!(f, "mismatch: {s}"),
            Self::Bound(s) => write!(f, "bound: {s}"),
            Self::Native(s) => write!(f, "native independent check: {s}"),
            Self::Io(e) => write!(f, "IO: {e}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
type Result<T> = std::result::Result<T, Error>;
fn need(ok: bool, why: &'static str) -> Result<()> {
    if ok { Ok(()) } else { Err(Error::Format(why)) }
}
fn equal(ok: bool, why: &'static str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(Error::Mismatch(why))
    }
}
fn native<T>(v: std::result::Result<T, impl fmt::Debug>) -> Result<T> {
    v.map_err(|e| Error::Native(format!("{e:?}")))
}
fn digest(bytes: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finish()
}

#[derive(Clone, Copy)]
pub(super) struct Caps {
    pub file: u64,
    pub total: u64,
    pub nodes: u64,
    pub depth: u32,
}
pub(super) struct Context {
    pub digest: [u8; 32],
    pub length: u64,
    pub g3: [u64; 20],
    pub checker: Limits,
}
const PROFILE: &[u8] = b"LEAN-G3-MGCOMP1-CORE-1";
const MAGIC: &[u8; 17] = b"LOOM\0COMPOSITION\0";
fn profile() -> [u8; 32] {
    digest(b"MG-COMP-1/FOEQ-1/ORDERED-1/APP-1")
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Key {
    domain: u16,
    hash: [u8; 32],
}
impl Key {
    fn append(self, out: &mut Vec<u8>) {
        out.extend(self.domain.to_le_bytes());
        out.extend(self.hash);
    }
}
fn supported(d: u16) -> bool {
    matches!(d,0x0101..=0x0106|0x0301..=0x0305)
}
fn header(d: u16) -> Vec<u8> {
    let mut b = Vec::with_capacity(55);
    b.extend(MAGIC);
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(d.to_le_bytes());
    b.extend(profile());
    b
}
fn frame(d: u16, body: &[u8]) -> Vec<u8> {
    let mut b = header(d);
    b.extend(body);
    b
}
fn key(bytes: &[u8]) -> Result<Key> {
    need(bytes.len() >= 55, "native header length")?;
    need(&bytes[..17] == MAGIC, "native magic")?;
    need(bytes[17..21] == [1, 0, 1, 0], "native version/hash")?;
    let d = u16::from_le_bytes(bytes[21..23].try_into().unwrap());
    need(supported(d), "native domain")?;
    need(bytes[23..55] == profile(), "native profile")?;
    Ok(Key {
        domain: d,
        hash: digest(bytes),
    })
}
fn object(bytes: &[u8], d: u16, caps: Caps) -> Result<Cursor<'_>> {
    need(key(bytes)?.domain == d, "object domain")?;
    Ok(Cursor::at(bytes, 55, caps))
}
fn vec_for<T>(n: usize) -> Result<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)
        .map_err(|_| Error::Bound("allocation"))?;
    Ok(v)
}
fn put_count(v: &mut Vec<u8>, n: usize) {
    v.extend((n as u64).to_le_bytes());
}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
    left: u64,
    depth: u32,
}
impl<'a> Cursor<'a> {
    fn at(bytes: &'a [u8], at: usize, caps: Caps) -> Self {
        Self {
            bytes,
            at,
            left: caps.nodes,
            depth: caps.depth,
        }
    }
    fn tick(&mut self) -> Result<()> {
        self.left = self
            .left
            .checked_sub(1)
            .ok_or(Error::Bound("node budget"))?;
        Ok(())
    }
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or(Error::Bound("offset"))?;
        let b = self
            .bytes
            .get(self.at..end)
            .ok_or(Error::Format("truncated"))?;
        self.at = end;
        Ok(b)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn count(&self, n: u64, min: usize) -> Result<usize> {
        need(min > 0, "count minimum")?;
        let n = usize::try_from(n).map_err(|_| Error::Bound("count width"))?;
        need(n <= (self.bytes.len() - self.at) / min, "impossible count")?;
        if n as u64 > self.left {
            return Err(Error::Bound("count node budget"));
        }
        Ok(n)
    }
    fn n64(&mut self, min: usize) -> Result<usize> {
        let n = self.u64()?;
        self.count(n, min)
    }
    fn n32(&mut self, min: usize) -> Result<usize> {
        let n = self.u32()?;
        self.count(u64::from(n), min)
    }
    fn reference(&mut self, d: Option<u16>) -> Result<Key> {
        self.tick()?;
        let domain = self.u16()?;
        need(supported(domain), "reference domain")?;
        if let Some(d) = d {
            need(domain == d, "typed reference")?
        }
        Ok(Key {
            domain,
            hash: self.take(32)?.try_into().unwrap(),
        })
    }
    fn done(&self) -> Result<()> {
        need(self.at == self.bytes.len(), "trailing bytes")
    }
}

struct Files {
    caps: Caps,
    remaining: u64,
}
impl Files {
    fn read(&mut self, dir: &Path, name: &str) -> Result<Vec<u8>> {
        let mut f = File::open(dir.join(name))?;
        let n = f.metadata()?.len();
        if n > self.caps.file || n > self.remaining {
            return Err(Error::Bound("file/aggregate bytes"));
        }
        let len = usize::try_from(n).map_err(|_| Error::Bound("file width"))?;
        let mut b = vec_for(len)?;
        b.resize(len, 0);
        f.read_exact(&mut b)?;
        let mut extra = [0];
        need(f.read(&mut extra)? == 0, "file changed")?;
        self.remaining -= n;
        Ok(b)
    }
}

#[derive(Debug)]
pub(super) struct Summary {
    pub content: usize,
    pub occurrences: [usize; 2],
    pub census_rows: usize,
    pub role_rows: usize,
    pub receipt_observations: [[u64; 8]; 3],
    pub receipt_hashes: [[u8; 32]; 3],
    pub independent_checker_peak: u64,
}

pub(super) fn compare_dirs(
    parent: &Path,
    child: &Path,
    context: &Context,
    caps: Caps,
) -> Result<Summary> {
    let mut files = Files {
        caps,
        remaining: caps.total,
    };
    let mut source = Vec::new();
    for i in 0..10 {
        source.push(files.read(parent, &format!("source-content-{i:02}.mg"))?)
    }
    let initial_bytes = files.read(parent, "source-g3-receipt.bin")?;
    let initial = receipt::read(&initial_bytes, caps, context)?;
    let model = content::model(&source, caps, context)?;
    let parent_artifact = files.read(parent, "artifact.mg")?;
    let parent_publication = files.read(parent, "publication.mg")?;
    let original = content::pair(
        &parent_artifact,
        &parent_publication,
        &source,
        caps,
        context,
    )?;
    let child_artifact = files.read(child, "artifact.mg")?;
    let child_publication = files.read(child, "publication.mg")?;
    equal(
        child_artifact == parent_artifact && child_publication == parent_publication,
        "complete pair bytes",
    )?;
    // Source-derived body inventory, exact frame reconstruction and independent native retyping.
    let checker_peak = content::reconstruct(&source, &model, original, context)?;
    let current_bytes = [
        files.read(parent, "current-g3-receipt.bin")?,
        files.read(child, "current-g3-receipt.bin")?,
    ];
    let receipts = [
        initial,
        receipt::read(&current_bytes[0], caps, context)?,
        receipt::read(&current_bytes[1], caps, context)?,
    ];
    for current in &receipts[1..] {
        equal(
            current.stable == receipts[0].stable,
            "all five semantic receipt sections",
        )?;
    }
    let mut occurrences = [0; 2];
    for (i, name) in ["semigroup.mg", "monoid-core.mg"].iter().enumerate() {
        let expected = model.views[i];
        let body = model
            .bytes
            .get(&expected)
            .ok_or(Error::Mismatch("source view body"))?;
        for directory in [parent, child] {
            let actual = files.read(directory, name)?;
            equal(actual == *body, "complete structure view bytes")?;
            let parsed = content::structure(&actual, caps, &model.templates)?;
            equal(
                parsed == model.structures[&expected],
                "every ordered occurrence and binding",
            )?;
        }
        occurrences[i] = model.structures[&expected].occurrences.len();
    }
    for r in &receipts {
        receipt::crosscheck(r, &model)?;
    }
    Ok(Summary {
        content: source.len(),
        occurrences,
        census_rows: receipts[0].rows,
        role_rows: receipts[0].roles,
        receipt_observations: [
            receipts[0].observations,
            receipts[1].observations,
            receipts[2].observations,
        ],
        receipt_hashes: [
            digest(&initial_bytes),
            digest(&current_bytes[0]),
            digest(&current_bytes[1]),
        ],
        independent_checker_peak: checker_peak,
    })
}
