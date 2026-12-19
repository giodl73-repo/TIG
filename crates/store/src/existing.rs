//! Explicit existing-layout byte reads. No discovery, writes, copies or deletion.
use fs2::FileExt;
use git_asset_core::{Digest, Object};
use sha2::{Digest as _, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom},
    path::{Component, Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::{Duration, Instant},
};
mod provider;
pub use provider::ProviderPath;

pub use git_asset_read_contract::{
    ByteSource, Error, Layout, Limits, Place, Profile, Protection, RequiredProtection, Result,
};

pub struct ReadCache {
    profile: Profile,
    requests: u32,
    verified_bytes: u64,
    active: Arc<AtomicU32>,
}
impl ReadCache {
    pub fn new(profile: Profile) -> Result<Self> {
        Self::configured(profile, true)
    }
    fn configured(profile: Profile, require_places: bool) -> Result<Self> {
        let l = profile.limits;
        if (require_places && profile.places.is_empty())
            || profile.places.len() > 16
            || l.object_bytes == 0
            || l.object_bytes > 64 * 1024 * 1024 * 1024
            || l.total_bytes == 0
            || l.total_bytes > 1024 * 1024 * 1024 * 1024
            || l.requests == 0
            || l.requests > 65_536
            || l.verify_millis == 0
            || l.verify_millis > 300_000
            || l.live_readers == 0
            || l.live_readers > 1024
        {
            return Err(Error::Invalid);
        }
        for place in &profile.places {
            root_spelling(&place.root)?;
        }
        Ok(Self {
            profile,
            requests: 0,
            verified_bytes: 0,
            active: Arc::new(AtomicU32::new(0)),
        })
    }
    pub fn verification_bytes(&self) -> u64 {
        self.verified_bytes
    }
    pub fn requests(&self) -> u32 {
        self.requests
    }
    pub fn active_readers(&self) -> u32 {
        self.active.load(Ordering::Acquire)
    }
}
impl ReadCache {
    fn admit(&mut self, object: &Object) -> Result<Permit> {
        if !cfg!(windows) && self.profile.required == RequiredProtection::PreventMutation {
            return Err(Error::Unsupported);
        }
        if self.requests == self.profile.limits.requests
            || object.bytes > self.profile.limits.object_bytes
            || self
                .verified_bytes
                .checked_add(object.bytes)
                .is_none_or(|n| n > self.profile.limits.total_bytes)
        {
            return Err(Error::Budget);
        }
        self.requests += 1;
        let mut active = self.active.load(Ordering::Acquire);
        loop {
            if active >= self.profile.limits.live_readers {
                return Err(Error::Budget);
            }
            match self.active.compare_exchange(
                active,
                active + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => break,
                Err(current) => active = current,
            }
        }
        Ok(Permit(self.active.clone()))
    }
    fn open_path(
        &mut self,
        path: PathBuf,
        object: &Object,
        strict: bool,
    ) -> Result<Option<Opened>> {
        let Some(directories) = directories(&path, strict)? else {
            return Ok(None);
        };
        let before = match fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(map_io(e)),
        };
        regular(&before)?;
        if before.len() != object.bytes {
            return Err(Error::Integrity);
        }
        let mut file = open_file(&path, strict)?;
        regular(&file.metadata().map_err(map_io)?)?;
        FileExt::try_lock_shared(&file).map_err(|e| {
            if e.raw_os_error() == fs2::lock_contended_error().raw_os_error() {
                Error::Busy
            } else {
                map_io(e)
            }
        })?;
        // Charge admitted bytes before IO, including failed verification.
        self.verified_bytes += object.bytes;
        verify(&mut file, object, self.profile.limits.verify_millis)?;
        let after = fs::symlink_metadata(&path).map_err(map_io)?;
        regular(&after)?;
        if after.len() != object.bytes {
            return Err(Error::Integrity);
        }

        Ok(Some(Opened {
            file,
            directories,
            path,
        }))
    }
}
struct Opened {
    file: File,
    directories: Vec<File>,
    path: PathBuf,
}
impl Opened {
    fn finish(self, object: &Object, place: usize, strict: bool, permit: Permit) -> VerifiedRead {
        VerifiedRead {
            file: self.file,
            _directories: self.directories,
            path: self.path,
            object: object.clone(),
            place,
            protection: if cfg!(windows) && strict {
                Protection::WindowsSharing
            } else {
                Protection::CooperativeFileLock
            },
            _permit: permit,
        }
    }
}
impl git_asset_read_contract::MeteredByteSource for ReadCache {
    fn requests(&self) -> u32 {
        ReadCache::requests(self)
    }

    fn verification_bytes(&self) -> u64 {
        ReadCache::verification_bytes(self)
    }
}
impl ByteSource for ReadCache {
    type Reader = VerifiedRead;
    fn open_verified(&mut self, object: &Object) -> Result<VerifiedRead> {
        if self.profile.places.is_empty() {
            return Err(Error::Unsupported);
        }
        let permit = self.admit(object)?;
        let strict = self.profile.required == RequiredProtection::PreventMutation;
        for index in 0..self.profile.places.len() {
            let place = &self.profile.places[index];
            let path = place.layout.object_path(&place.root, &object.sha256);
            if let Some(opened) = self.open_path(path, object, strict)? {
                return Ok(opened.finish(object, index, strict, permit));
            }
        }
        Err(Error::Missing)
    }
}
/// Holds the file and effective read protection until dropped; no custody claim.
pub struct VerifiedRead {
    file: File,
    _directories: Vec<File>,
    path: PathBuf,
    object: Object,
    place: usize,
    protection: Protection,
    _permit: Permit,
}
impl Drop for VerifiedRead {
    fn drop(&mut self) {
        if self.protection == Protection::CooperativeFileLock {
            // A duplicated/inherited descriptor may keep the open-file
            // description alive after this File closes. End this guard's lock
            // explicitly; independently opened readers retain their own locks.
            // An unlock error leaves ordinary close as the conservative fallback.
            let _ = FileExt::unlock(&self.file);
        }
    }
}
struct Permit(Arc<AtomicU32>);
impl Drop for Permit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
impl VerifiedRead {
    pub fn object(&self) -> &Object {
        &self.object
    }
    pub fn place_index(&self) -> usize {
        self.place
    }
    pub fn protection(&self) -> Protection {
        self.protection
    }
    /// Keep this session alive while the callback's subprocess reads the path.
    /// Returning a cloned path does not extend its protection beyond this guard.
    pub fn with_path<T>(&self, consume: impl FnOnce(&Path) -> T) -> Result<T> {
        if self.protection != Protection::WindowsSharing {
            return Err(Error::Unsupported);
        }
        Ok(consume(&self.path))
    }
}
impl git_asset_read_contract::ProtectedRead for VerifiedRead {
    fn protection(&self) -> Protection {
        VerifiedRead::protection(self)
    }
}
impl Read for VerifiedRead {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        self.file.read(b)
    }
}
impl Seek for VerifiedRead {
    fn seek(&mut self, p: SeekFrom) -> io::Result<u64> {
        self.file.seek(p)
    }
}

#[cfg(all(test, unix))]
mod lock_lifetime_tests {
    use super::*;

    #[test]
    fn duplicate_descriptor_cannot_extend_an_ended_read_guard() {
        let temp = tempfile::tempdir().unwrap();
        let object = Object::from_bytes(b"synthetic");
        let path = Layout::Flat.object_path(temp.path(), &object.sha256);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"synthetic").unwrap();
        let mut cache = ReadCache::new(Profile {
            places: vec![Place {
                root: temp.path().into(),
                layout: Layout::Flat,
            }],
            required: RequiredProtection::CooperativeImmutable,
            limits: Limits::default(),
        })
        .unwrap();
        let held = cache.open_verified(&object).unwrap();
        // dup and fork share the flock's open file description. Reproduce its
        // lifetime without unsafe fork/pre_exec code or timing-dependent stress.
        let duplicate = held.file.try_clone().unwrap();
        let contender = File::open(&path).unwrap();
        assert!(FileExt::try_lock_exclusive(&contender).is_err());
        drop(held);
        FileExt::try_lock_exclusive(&contender).unwrap();
        assert_eq!(duplicate.metadata().unwrap().len(), object.bytes);
    }
}

fn verify(file: &mut File, object: &Object, millis: u64) -> Result<()> {
    if file.metadata().map_err(map_io)?.len() != object.bytes {
        return Err(Error::Integrity);
    }
    let started = Instant::now();
    let mut hash = Sha256::new();
    let mut count = 0u64;
    let mut buffer = vec![0; 65_536];
    loop {
        if started.elapsed() > Duration::from_millis(millis) {
            return Err(Error::Budget);
        }
        let n = file.read(&mut buffer).map_err(map_io)?;
        if n == 0 {
            break;
        }
        count = count
            .checked_add(n as u64)
            .filter(|n| *n <= object.bytes)
            .ok_or(Error::Integrity)?;
        hash.update(&buffer[..n]);
    }
    if started.elapsed() > Duration::from_millis(millis) {
        return Err(Error::Budget);
    }
    if count != object.bytes
        || Digest::from_sha256(hash.finalize().into()) != object.sha256
        || file.metadata().map_err(map_io)?.len() != object.bytes
    {
        return Err(Error::Integrity);
    }
    file.seek(SeekFrom::Start(0)).map_err(map_io)?;
    Ok(())
}

fn root_spelling(path: &Path) -> Result<()> {
    if !path.is_absolute()
        || path.as_os_str().len() > 4096
        || path.components().count() > 64
        || path
            .components()
            .any(|c| matches!(c, Component::CurDir | Component::ParentDir))
    {
        return Err(Error::Invalid);
    }
    #[cfg(windows)]
    if !matches!(path.components().next(),Some(Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)|std::path::Prefix::VerbatimDisk(_)))
        || !matches!(path.components().nth(1), Some(Component::RootDir))
    {
        return Err(Error::Invalid);
    }
    Ok(())
}
fn regular(meta: &fs::Metadata) -> Result<()> {
    if !meta.is_file() || meta.file_type().is_symlink() || reparse(meta) {
        Err(Error::Integrity)
    } else {
        Ok(())
    }
}
fn reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = meta;
        false
    }
}
fn directories(path: &Path, strict: bool) -> Result<Option<Vec<File>>> {
    #[cfg(not(windows))]
    let _ = strict;
    #[cfg(windows)]
    let mut held = Vec::new();
    #[cfg(not(windows))]
    let held = Vec::new();
    let mut cursor = PathBuf::new();
    for component in path.parent().ok_or(Error::Invalid)?.components() {
        cursor.push(component.as_os_str());
        // A verbatim drive prefix can report absolute before RootDir is pushed;
        // opening that incomplete prefix is not an ordinary directory lookup.
        if matches!(component, Component::Prefix(_)) || !cursor.is_absolute() {
            continue;
        }
        let meta = match fs::symlink_metadata(&cursor) {
            Ok(m) => m,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(map_io(e)),
        };
        if !meta.is_dir() || meta.file_type().is_symlink() || reparse(&meta) {
            return Err(Error::Integrity);
        }
        #[cfg(windows)]
        {
            if !strict {
                continue;
            }
            use std::os::windows::fs::OpenOptionsExt;
            // FILE_SHARE_READ|WRITE, BACKUP_SEMANTICS|OPEN_REPARSE_POINT; no DELETE.
            let guard = OpenOptions::new()
                .read(true)
                .share_mode(3)
                .custom_flags(0x0220_0000)
                .open(&cursor)
                .map_err(map_io)?;
            let opened = guard.metadata().map_err(map_io)?;
            if !opened.is_dir() || reparse(&opened) {
                return Err(Error::Integrity);
            }
            held.push(guard);
        }
    }
    Ok(Some(held))
}
fn open_file(path: &Path, strict: bool) -> Result<File> {
    #[cfg(not(windows))]
    let _ = strict;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options
            .share_mode(if strict { 1 } else { 7 })
            .custom_flags(0x0020_0000);
    }
    options.open(path).map_err(map_io)
}
fn map_io(error: io::Error) -> Error {
    #[cfg(windows)]
    if matches!(error.raw_os_error(), Some(32 | 33)) {
        return Error::Busy;
    }
    match error.kind() {
        io::ErrorKind::PermissionDenied => Error::Denied,
        io::ErrorKind::WouldBlock => Error::Busy,
        _ => Error::Io,
    }
}
