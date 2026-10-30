//! SOURCE: Windows GNU transport, fail closed on other platforms. No network/device/reparse paths.
use super::*;
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
    fs::OpenOptions,
    io as stdio,
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle},
    path::{Component, PathBuf, Prefix},
};

type Handle = *mut c_void;
#[repr(C)]
#[derive(Default)]
struct Info {
    attributes: u32,
    creation: [u32; 2],
    access: [u32; 2],
    write: [u32; 2],
    volume: u32,
    size_high: u32,
    size_low: u32,
    links: u32,
    index_high: u32,
    index_low: u32,
}
#[repr(C)]
struct FindData {
    attributes: u32,
    creation: [u32; 2],
    access: [u32; 2],
    write: [u32; 2],
    size_high: u32,
    size_low: u32,
    reserved0: u32,
    reserved1: u32,
    name: [u16; 260],
    alternate: [u16; 14],
}
#[repr(C)]
struct StreamData {
    size: i64,
    name: [u16; 296],
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileInformationByHandle(h: Handle, out: *mut Info) -> i32;
    fn GetFileType(h: Handle) -> u32;
    fn GetDriveTypeW(root: *const u16) -> u32;
    fn GetFileAttributesW(path: *const u16) -> u32;
    fn CreateDirectoryW(path: *const u16, security: *mut c_void) -> i32;
    fn DeleteFileW(path: *const u16) -> i32;
    fn MoveFileExW(old: *const u16, new: *const u16, flags: u32) -> i32;
    fn FindFirstFileW(path: *const u16, data: *mut FindData) -> Handle;
    fn FindNextFileW(h: Handle, data: *mut FindData) -> i32;
    fn FindFirstStreamW(path: *const u16, level: i32, data: *mut StreamData, flags: u32) -> Handle;
    fn FindNextStreamW(h: Handle, data: *mut StreamData) -> i32;
    fn FindClose(h: Handle) -> i32;
}
const INVALID: Handle = -1_isize as Handle;
const REPARSE: u32 = 0x400;
const DIRECTORY: u32 = 0x10;
const OPEN_REPARSE: u32 = 0x0020_0000;
const BACKUP: u32 = 0x0200_0000;
const FIXED: u64 = (4 * size_of::<Info>()
    + 4 * size_of::<FindData>()
    + 4 * size_of::<StreamData>()
    + 4 * size_of::<Fs>()
    + 8 * size_of::<File>()) as u64;

pub(super) fn io(operation: u8, e: stdio::Error) -> Error {
    Error::Io {
        operation,
        code: e.raw_os_error().unwrap_or(-1),
    }
}
fn last(operation: u8) -> Error {
    io(operation, stdio::Error::last_os_error())
}
fn wide(path: &Path) -> Result<Vec<u16>, Error> {
    let capacity = path
        .as_os_str()
        .len()
        .checked_add(1)
        .ok_or(PaError::Overflow)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(capacity)
        .map_err(|_| PaError::AllocationFailed {
            bytes: capacity as u64 * 2,
        })?;
    if result.capacity() != capacity {
        return Err(PaError::RetentionInvariant.into());
    }
    for c in path.as_os_str().encode_wide() {
        if c == 0 {
            return Err(Error::UnsafePath);
        }
        result.push(c);
    }
    result.push(0);
    Ok(result)
}
pub(super) fn workspace(path: &Path) -> Result<u64, Error> {
    let p = path.as_os_str().len() as u64;
    // Root/prefix/joined paths and simultaneous UTF16 buffers, plus one pin per path byte.
    add(
        FIXED,
        add(
            mul(add(p, 64)?, 32)?,
            mul(add(p, 1)?, size_of::<File>() as u64)?,
        )?,
    )
}
fn tick(a: &mut Account, path: &Path, event: Event) -> Result<(), Error> {
    let p = add(path.as_os_str().len() as u64, 64)?;
    // Path copies/conversion and bounded native record initialization/inspection, per API step.
    a.charge(
        event,
        Debit {
            work: add(mul(p, 8)?, 1)?,
            read: add(mul(p, 8)?, FIXED)?,
            compare: add(mul(p, 8)?, FIXED)?,
            output: add(mul(p, 16)?, FIXED)?,
            ..Debit::NONE
        },
    )?;
    Ok(())
}
fn info(file: &File, a: &mut Account) -> Result<Info, Error> {
    a.charge(
        Event::PaPackageRead,
        Debit {
            work: 2,
            read: 3 * size_of::<Info>() as u64,
            output: 3 * size_of::<Info>() as u64,
            ..Debit::NONE
        },
    )?;
    let mut out = Info::default();
    // SAFETY: a live File owns this native handle; the output is the exact Win32 C layout.
    if unsafe { GetFileType(file.as_raw_handle()) } != 1 {
        return Err(Error::UnsafeNode);
    }
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut out) } == 0 {
        return Err(last(2));
    }
    if out.attributes & REPARSE != 0 {
        return Err(Error::UnsafeNode);
    }
    Ok(out)
}
pub(super) fn check_file(file: &File, a: &mut Account) -> Result<(), Error> {
    let i = info(file, a)?;
    if i.attributes & DIRECTORY != 0 || i.links != 1 {
        return Err(Error::UnsafeNode);
    }
    Ok(())
}
pub(super) fn length(file: &File, a: &mut Account) -> Result<u64, Error> {
    let i = info(file, a)?;
    if i.attributes & DIRECTORY != 0 || i.links != 1 {
        return Err(Error::UnsafeNode);
    }
    Ok((u64::from(i.size_high) << 32) | u64::from(i.size_low))
}
pub(super) fn sync(file: &File, a: &mut Account) -> Result<(), Error> {
    a.charge(Event::PaPackageWrite, Debit::work(1))?;
    file.sync_all().map_err(|e| io(6, e))
}
struct Search(Handle);
impl Drop for Search {
    fn drop(&mut self) {
        unsafe {
            FindClose(self.0);
        }
    }
}
fn match_name(wide: &[u16], expected: &str, a: &mut Account) -> Result<bool, Error> {
    let bytes = add((wide.len() * 2) as u64, expected.len() as u64)?;
    a.charge(
        Event::PaPackageCompare,
        Debit {
            work: bytes,
            read: bytes,
            compare: bytes,
            ..Debit::NONE
        },
    )?;
    let n = wide.iter().position(|c| *c == 0).ok_or(Error::UnsafeNode)?;
    Ok(n == expected.len()
        && wide[..n]
            .iter()
            .zip(expected.bytes())
            .all(|(x, y)| *x == u16::from(y)))
}
fn streams(path: &Path, a: &mut Account) -> Result<(), Error> {
    tick(a, path, Event::PaPackageRead)?;
    let w = wide(path)?;
    let mut out = StreamData {
        size: 0,
        name: [0; 296],
    };
    let h = unsafe { FindFirstStreamW(w.as_ptr(), 0, &mut out, 0) };
    if h == INVALID {
        return match stdio::Error::last_os_error().raw_os_error() {
            Some(2 | 38) => Ok(()),
            _ => Err(last(3)),
        };
    }
    let _search = Search(h);
    if !match_name(&out.name, "::$DATA", a)? {
        return Err(Error::UnsafeNode);
    }
    tick(a, path, Event::PaPackageRead)?;
    if unsafe { FindNextStreamW(h, &mut out) } != 0 {
        return Err(Error::UnsafeNode);
    }
    if stdio::Error::last_os_error().raw_os_error() != Some(38) {
        return Err(last(3));
    }
    Ok(())
}
fn dir(path: &Path, a: &mut Account) -> Result<File, Error> {
    tick(a, path, Event::PaPackageRead)?;
    // Deny write/delete of this directory itself while its descendant paths are used.
    let file = OpenOptions::new()
        .access_mode(0x80)
        .share_mode(1)
        .custom_flags(OPEN_REPARSE | BACKUP)
        .open(path)
        .map_err(|e| io(1, e))?;
    if info(&file, a)?.attributes & DIRECTORY == 0 {
        return Err(Error::UnsafeNode);
    }
    streams(path, a)?;
    Ok(file)
}
pub(super) struct Fs {
    root: PathBuf,
    _parents: Vec<File>,
    slots: RefCell<[Option<File>; 2]>,
    own_lease: Cell<bool>,
}
impl Fs {
    pub(super) fn new(path: &Path, create: bool, a: &mut Account) -> Result<Self, Error> {
        tick(a, path, Event::PaPackageRead)?;
        // SOURCE: Fixed local disks only; drive-letter syntax alone also admits mapped SMB drives.
        let first = path
            .as_os_str()
            .encode_wide()
            .next()
            .ok_or(Error::UnsafePath)?;
        let drive = [first, u16::from(b':'), u16::from(b'\\'), 0];
        if unsafe { GetDriveTypeW(drive.as_ptr()) } != 3 {
            return Err(Error::UnsafePath);
        }
        let mut components = path.components();
        if !matches!(components.next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_)))
            || !matches!(components.next(), Some(Component::RootDir))
        {
            return Err(Error::UnsafePath);
        }
        for c in components {
            let Component::Normal(c) = c else {
                return Err(Error::UnsafePath);
            };
            let mut last = 0;
            for w in c.encode_wide() {
                if w == 0 || w == u16::from(b':') {
                    return Err(Error::UnsafePath);
                }
                last = w;
            }
            if last == u16::from(b'.') || last == u16::from(b' ') {
                return Err(Error::UnsafePath);
            }
        }
        let capacity = path
            .as_os_str()
            .len()
            .checked_add(1)
            .ok_or(PaError::Overflow)?;
        let mut parents = Vec::new();
        parents
            .try_reserve_exact(capacity)
            .map_err(|_| PaError::AllocationFailed {
                bytes: capacity as u64 * size_of::<File>() as u64,
            })?;
        if parents.capacity() != capacity {
            return Err(PaError::RetentionInvariant.into());
        }
        let mut prefix = PathBuf::new();
        prefix
            .try_reserve_exact(capacity)
            .map_err(|_| PaError::AllocationFailed {
                bytes: capacity as u64,
            })?;
        for c in path.components() {
            prefix.push(c.as_os_str());
            if !prefix.has_root() {
                continue;
            }
            if create && prefix == path {
                let w = wide(&prefix)?;
                if unsafe { CreateDirectoryW(w.as_ptr(), std::ptr::null_mut()) } == 0
                    && stdio::Error::last_os_error().raw_os_error() != Some(183)
                {
                    return Err(last(7));
                }
            }
            parents.push(dir(&prefix, a)?);
        }
        Ok(Self {
            root: path.to_path_buf(),
            _parents: parents,
            slots: RefCell::new([None, None]),
            own_lease: Cell::new(false),
        })
    }
    fn path(&self, slot: Option<usize>, name: &str, a: &mut Account) -> Result<PathBuf, Error> {
        tick(a, &self.root, Event::PaPackageRead)?;
        let mut p = PathBuf::new();
        let capacity = self
            .root
            .as_os_str()
            .len()
            .checked_add(64)
            .ok_or(PaError::Overflow)?;
        p.try_reserve_exact(capacity)
            .map_err(|_| PaError::AllocationFailed {
                bytes: capacity as u64,
            })?;
        p.push(&self.root);
        if let Some(s) = slot {
            p.push(SLOT.get(s).ok_or(Error::UnsafePath)?);
        }
        if !name.is_empty() {
            p.push(name);
        }
        Ok(p)
    }
    fn pin(&self, slot: usize, create: bool, a: &mut Account) -> Result<(), Error> {
        if self.slots.borrow()[slot].is_some() {
            return Ok(());
        }
        let path = self.path(Some(slot), "", a)?;
        tick(a, &path, Event::PaPackageRead)?;
        if create {
            let w = wide(&path)?;
            if unsafe { CreateDirectoryW(w.as_ptr(), std::ptr::null_mut()) } == 0
                && stdio::Error::last_os_error().raw_os_error() != Some(183)
            {
                return Err(last(7));
            }
        }
        self.slots.borrow_mut()[slot] = Some(dir(&path, a)?);
        Ok(())
    }
    pub(super) fn exists(
        &self,
        slot: Option<usize>,
        name: &str,
        a: &mut Account,
    ) -> Result<bool, Error> {
        if let Some(s) = slot {
            self.pin(s, false, a)?;
        }
        let path = self.path(slot, name, a)?;
        tick(a, &path, Event::PaPackageRead)?;
        let w = wide(&path)?;
        let attr = unsafe { GetFileAttributesW(w.as_ptr()) };
        if attr == u32::MAX {
            return match stdio::Error::last_os_error().raw_os_error() {
                Some(2 | 3) => Ok(false),
                _ => Err(last(2)),
            };
        }
        if attr & REPARSE != 0 {
            return Err(Error::UnsafeNode);
        }
        Ok(true)
    }
    pub(super) fn writer(&self, a: &mut Account) -> Result<File, Error> {
        let path = self.path(None, "writer.lock", a)?;
        tick(a, &path, Event::PaPackageWrite)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .access_mode(0xc001_0000)
            .share_mode(0)
            .custom_flags(OPEN_REPARSE | 0x0400_0000)
            .open(&path)
            .map_err(|e| {
                if e.raw_os_error() == Some(80) || e.raw_os_error() == Some(183) {
                    Error::Busy
                } else {
                    io(8, e)
                }
            })?;
        check_file(&file, a)?;
        self.own_lease.set(true);
        Ok(file)
    }
    pub(super) fn open(
        &self,
        slot: Option<usize>,
        name: &str,
        a: &mut Account,
    ) -> Result<File, Error> {
        if let Some(s) = slot {
            self.pin(s, false, a)?;
        }
        let path = self.path(slot, name, a)?;
        tick(a, &path, Event::PaPackageRead)?;
        let file = OpenOptions::new()
            .read(true)
            .share_mode(1)
            .custom_flags(OPEN_REPARSE)
            .open(&path)
            .map_err(|e| io(1, e))?;
        check_file(&file, a)?;
        streams(&path, a)?;
        Ok(file)
    }
    pub(super) fn create(
        &self,
        slot: Option<usize>,
        name: &str,
        a: &mut Account,
    ) -> Result<File, Error> {
        if let Some(s) = slot {
            self.pin(s, false, a)?;
        }
        let path = self.path(slot, name, a)?;
        tick(a, &path, Event::PaPackageWrite)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .share_mode(1)
            .custom_flags(OPEN_REPARSE)
            .open(&path)
            .map_err(|e| io(1, e))?;
        check_file(&file, a)?;
        streams(&path, a)?;
        Ok(file)
    }
    fn listing(
        &self,
        slot: Option<usize>,
        names: &[&str],
        exact: bool,
        a: &mut Account,
    ) -> Result<u16, Error> {
        if let Some(s) = slot {
            self.pin(s, false, a)?;
        }
        let path = self.path(slot, "*", a)?;
        tick(a, &path, Event::PaPackageRead)?;
        let w = wide(&path)?;
        let mut data: FindData = unsafe { std::mem::zeroed() };
        let h = unsafe { FindFirstFileW(w.as_ptr(), &mut data) };
        if h == INVALID {
            if stdio::Error::last_os_error().raw_os_error() == Some(2) && !exact {
                return Ok(0);
            }
            return Err(last(9));
        }
        let _search = Search(h);
        let mut seen = 0_u16;
        let mut visits = 0;
        loop {
            visits += 1;
            if visits > names.len() + 3 {
                return Err(Error::Inventory);
            }
            if !match_name(&data.name, ".", a)? && !match_name(&data.name, "..", a)? {
                let mut found = None;
                for (i, name) in names.iter().enumerate() {
                    if match_name(&data.name, name, a)? {
                        found = Some(i);
                        break;
                    }
                }
                let i = found.ok_or(Error::Inventory)?;
                if seen & (1 << i) != 0 || data.attributes & REPARSE != 0 {
                    return Err(Error::UnsafeNode);
                }
                let is_dir = slot.is_none() && (names[i] == "slot0" || names[i] == "slot1");
                if (data.attributes & DIRECTORY != 0) != is_dir {
                    return Err(Error::UnsafeNode);
                }
                if names[i] == "writer.lock" && !self.own_lease.get() {
                    return Err(Error::Busy);
                }
                seen |= 1 << i;
            }
            tick(a, &path, Event::PaPackageRead)?;
            if unsafe { FindNextFileW(h, &mut data) } == 0 {
                if stdio::Error::last_os_error().raw_os_error() != Some(18) {
                    return Err(last(9));
                }
                break;
            }
        }
        if exact && seen != (1 << names.len()) - 1 {
            return Err(Error::Inventory);
        }
        Ok(seen)
    }
    pub(super) fn inventory(
        &self,
        slot: Option<usize>,
        names: &[&str],
        a: &mut Account,
    ) -> Result<(), Error> {
        self.listing(slot, names, true, a)?;
        Ok(())
    }
    pub(super) fn root_inventory(&self, a: &mut Account) -> Result<(), Error> {
        let root = self.listing(
            None,
            &[COMMIT, NEXT, "writer.lock", "slot0", "slot1"],
            false,
            a,
        )?;
        for (i, name) in [COMMIT, NEXT].iter().enumerate() {
            if root & (1 << i) != 0 {
                let f = self.open(None, name, a)?;
                check_file(&f, a)?;
            }
        }
        // A failed write may leave only a subset of fixed staging members, never an extra name/link.
        for slot in 0..2 {
            if root & (1 << (slot + 3)) != 0 {
                let seen = self.listing(Some(slot), &FILES, false, a)?;
                for (i, name) in FILES.iter().enumerate() {
                    if seen & (1 << i) != 0 {
                        let f = self.open(Some(slot), name, a)?;
                        check_file(&f, a)?;
                    }
                }
            }
        }
        Ok(())
    }
    fn remove(&self, slot: Option<usize>, name: &str, a: &mut Account) -> Result<(), Error> {
        let path = self.path(slot, name, a)?;
        let file = self.open(slot, name, a)?;
        check_file(&file, a)?;
        drop(file);
        tick(a, &path, Event::PaPackageWrite)?;
        let w = wide(&path)?;
        if unsafe { DeleteFileW(w.as_ptr()) } == 0 {
            return Err(last(10));
        }
        Ok(())
    }
    pub(super) fn remove_next(&self, a: &mut Account) -> Result<(), Error> {
        if self.exists(None, NEXT, a)? {
            self.remove(None, NEXT, a)?;
        }
        Ok(())
    }
    pub(super) fn prepare(&self, slot: usize, a: &mut Account) -> Result<(), Error> {
        self.pin(slot, true, a)?;
        let seen = self.listing(Some(slot), &FILES, false, a)?;
        // Inspect the whole bounded staging namespace before removing any known file.
        for (i, name) in FILES.iter().enumerate() {
            if seen & (1 << i) != 0 {
                let file = self.open(Some(slot), name, a)?;
                check_file(&file, a)?;
            }
        }
        for (i, name) in FILES.iter().enumerate() {
            if seen & (1 << i) != 0 {
                self.remove(Some(slot), name, a)?;
            }
        }
        Ok(())
    }
    pub(super) fn publish(&self, a: &mut Account) -> Result<(), Error> {
        tick(a, &self.root, Event::PaPackageWrite)?;
        let old = self.path(None, NEXT, a)?;
        let new = self.path(None, COMMIT, a)?;
        let old = wide(&old)?;
        let new = wide(&new)?;
        // Same directory, replace-existing; no copy fallback or delete of the active slot.
        if unsafe { MoveFileExW(old.as_ptr(), new.as_ptr(), 1 | 8) } == 0 {
            return Err(last(11));
        }
        Ok(())
    }
}
