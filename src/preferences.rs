//! Local UI preferences only. This module has no guest, socket or agent-control API.
use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl Theme {
    pub fn dark(self, system_dark: bool) -> bool {
        match self {
            Self::System => system_dark,
            Self::Light => false,
            Self::Dark => true,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "System",
            Self::Light => "Light",
            Self::Dark => "Dark",
        }
    }
}

pub const MEMORY_GIB: [u8; 6] = [1, 2, 3, 4, 6, 8];
pub const CPU_COUNTS: [u8; 4] = [1, 2, 4, 6];

/// An operator's **proposal**, never an effective runtime configuration.
/// The design's suggested values are not observations of a VM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuntimeRequest {
    pub memory_gib: u8,
    pub vcpus: u8,
    pub local_port: u16,
    pub peer_port: u16,
}
impl Default for RuntimeRequest {
    fn default() -> Self {
        Self {
            memory_gib: 3,
            vcpus: 2,
            local_port: 41820,
            peer_port: 41821,
        }
    }
}

impl RuntimeRequest {
    pub fn validate(self) -> Result<Self, &'static str> {
        if !MEMORY_GIB.contains(&self.memory_gib) {
            return Err("Choose one of the listed memory sizes.");
        }
        if !CPU_COUNTS.contains(&self.vcpus) {
            return Err("Choose one of the listed processor counts.");
        }
        if self.local_port < 1024 || self.peer_port < 1024 {
            return Err("Use ports from 1024 to 65535.");
        }
        if self.local_port == self.peer_port {
            return Err("Choose two different ports.");
        }
        Ok(self)
    }
    pub fn parse_port(input: &str) -> Result<u16, &'static str> {
        if input.is_empty()
            || input.starts_with('0')
            || input.len() > 5
            || !input.bytes().all(|b| b.is_ascii_digit())
        {
            return Err("Use whole ports from 1024 to 65535.");
        }
        input
            .parse::<u16>()
            .ok()
            .filter(|p| *p >= 1024)
            .ok_or("Use ports from 1024 to 65535.")
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    pub theme: Theme,
    pub requested: Option<RuntimeRequest>,
}

const FORMAT_ERROR: &str =
    "The saved Bluebox preferences are invalid or from an unsupported version.";
const MAX_BYTES: u64 = 256;
impl Preferences {
    fn encode(&self) -> Result<String, &'static str> {
        let theme = self.theme.label().to_ascii_lowercase();
        let req = match self.requested {
            None => "none".to_owned(),
            Some(r) => {
                let r = r.validate()?;
                format!(
                    "{},{},{},{}",
                    r.memory_gib, r.vcpus, r.local_port, r.peer_port
                )
            }
        };
        Ok(format!(
            "bluebox-preferences=1\ntheme={theme}\nrequested={req}\n"
        ))
    }
    fn decode(raw: &str) -> Result<Self, &'static str> {
        // Fixed schema: reject omitted, repeated or unknown fields; never deserialize privileges.
        let mut lines = raw.lines();
        if lines.next() != Some("bluebox-preferences=1") {
            return Err(FORMAT_ERROR);
        }
        let theme = match lines.next() {
            Some("theme=system") => Theme::System,
            Some("theme=light") => Theme::Light,
            Some("theme=dark") => Theme::Dark,
            _ => return Err(FORMAT_ERROR),
        };
        let value = lines
            .next()
            .and_then(|s| s.strip_prefix("requested="))
            .ok_or(FORMAT_ERROR)?;
        let requested = if value == "none" {
            None
        } else {
            let mut fields = value.split(',');
            let mut next = || fields.next().ok_or(FORMAT_ERROR);
            let number = |v: &str| {
                v.parse::<u8>()
                    .ok()
                    .filter(|k| k.to_string() == v)
                    .ok_or(FORMAT_ERROR)
            };
            let req = RuntimeRequest {
                memory_gib: number(next()?)?,
                vcpus: number(next()?)?,
                local_port: RuntimeRequest::parse_port(next()?).map_err(|_| FORMAT_ERROR)?,
                peer_port: RuntimeRequest::parse_port(next()?).map_err(|_| FORMAT_ERROR)?,
            };
            if fields.next().is_some() {
                return Err(FORMAT_ERROR);
            }
            Some(req.validate().map_err(|_| FORMAT_ERROR)?)
        };
        if lines.next().is_some() {
            return Err(FORMAT_ERROR);
        }
        Ok(Self { theme, requested })
    }
}

/// Binds saves to the exact bounded bytes successfully read, rather than
/// treating a fallback default as permission to replace an unreadable file.
#[derive(Debug)]
pub struct PreferenceStore {
    path: PathBuf,
    expected: Option<Revision>,
}

#[derive(Debug, PartialEq, Eq)]
enum Revision {
    Missing,
    Present(Vec<u8>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    InvalidLocation,
    UnexpectedStorage,
    Unreadable,
    Unrecognized,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidLocation => LOCATION,
            Self::UnexpectedStorage => {
                "Bluebox declined an unexpected preference file or directory."
            }
            Self::Unreadable => "Bluebox could not read its preferences.",
            Self::Unrecognized => FORMAT_ERROR,
        })
    }
}
impl std::error::Error for LoadError {}

/// Both outcomes mean the new record was committed. Do not retry merely because
/// durability could not be confirmed after the atomic replacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveOutcome {
    Saved,
    DurabilityUnverified,
}

/// Every variant means the data file was not replaced by this save attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// Reload successfully before applying a new edit. Never retry stale contents.
    ReloadRequired,
    /// Another cooperating Bluebox writer is finishing a local save.
    Busy,
    NotWritten,
}

const LOCATION: &str = "No supported private Bluebox preference location is available.";

impl PreferenceStore {
    pub fn at(path: PathBuf) -> Self {
        Self {
            path,
            expected: None,
        }
    }
    /// Resolves a path only; never creates files on startup or when viewing a tab.
    pub fn for_user() -> Result<Self, String> {
        #[cfg(target_os = "linux")]
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                env::var_os("HOME")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
                    .map(|p| p.join(".config"))
            });
        #[cfg(target_os = "macos")]
        let base = env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .map(|p| p.join("Library/Application Support"));
        #[cfg(windows)]
        let base = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute());
        #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
        let base: Option<PathBuf> = None;
        let path = base.ok_or(LOCATION)?.join("bluebox").join("preferences-v1");
        Ok(Self::at(path))
    }

    fn parent(&self) -> Result<&Path, LoadError> {
        if !self.path.is_absolute()
            || self
                .path
                .components()
                .any(|c| matches!(c, Component::ParentDir))
            || self.path.file_name().is_none()
        {
            return Err(LoadError::InvalidLocation);
        }
        self.path
            .parent()
            .filter(|p| p.parent().is_some())
            .ok_or(LoadError::InvalidLocation)
    }

    /// Do not follow symlinks in the path or accept an app directory with
    /// group/other permissions. Return the ancestors whose entries a newly
    /// created directory tree will need to sync after committing.
    fn inspect_parent(&self) -> Result<Vec<PathBuf>, LoadError> {
        let parent = self.parent()?;
        let mut created_parents = Vec::new();
        for ancestor in parent.ancestors() {
            match fs::symlink_metadata(ancestor) {
                Ok(m) if m.is_dir() => {
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::PermissionsExt;
                        if ancestor == parent && m.permissions().mode() & 0o077 != 0 {
                            return Err(LoadError::UnexpectedStorage);
                        }
                    }
                }
                Ok(_) => return Err(LoadError::UnexpectedStorage),
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    if let Some(anchor) = ancestor.parent() {
                        created_parents.push(anchor.to_owned());
                    }
                }
                Err(_) => return Err(LoadError::Unreadable),
            }
        }
        Ok(created_parents)
    }

    fn read_current(&self) -> Result<(Revision, Preferences), LoadError> {
        self.inspect_parent()?;
        let Some(m) = inspect_private_file(&self.path)? else {
            return Ok((Revision::Missing, Preferences::default()));
        };
        if m.len() > MAX_BYTES {
            return Err(LoadError::Unrecognized);
        }
        let mut bytes = Vec::new();
        let file = File::open(&self.path).map_err(|_| LoadError::Unreadable)?;
        check_open_file(&file, &m)?;
        file.take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| LoadError::Unreadable)?;
        if bytes.len() > MAX_BYTES as usize {
            return Err(LoadError::Unrecognized);
        }
        let raw = std::str::from_utf8(&bytes).map_err(|_| LoadError::Unrecognized)?;
        let prefs = Preferences::decode(raw).map_err(|_| LoadError::Unrecognized)?;
        Ok((Revision::Present(bytes), prefs))
    }

    /// Does not create a file. A failed reload also invalidates any older revision.
    pub fn load(&mut self) -> Result<Preferences, LoadError> {
        self.expected = None;
        let (revision, prefs) = self.read_current()?;
        self.expected = Some(revision);
        Ok(prefs)
    }

    /// Serialize cooperating instances using an OS lock on an empty sibling
    /// file. Keep the lock file after release so no writer silently locks a
    /// different inode. The OS releases the handle's lock on exit or failure.
    fn try_write_lock(&self) -> Result<File, SaveError> {
        let mut name = self
            .path
            .file_name()
            .ok_or(SaveError::NotWritten)?
            .to_os_string();
        name.push(".lock");
        let path = self.path.with_file_name(name);
        let prior = inspect_private_file(&path).map_err(|_| SaveError::NotWritten)?;
        if prior.as_ref().is_some_and(|m| m.len() != 0) {
            return Err(SaveError::NotWritten);
        }
        let mut opts = OpenOptions::new();
        opts.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let lock = opts.open(&path).map_err(|_| SaveError::NotWritten)?;
        let metadata = inspect_private_file(&path)
            .map_err(|_| SaveError::NotWritten)?
            .ok_or(SaveError::NotWritten)?;
        if metadata.len() != 0 {
            return Err(SaveError::NotWritten);
        }
        check_open_file(&lock, &metadata).map_err(|_| SaveError::NotWritten)?;
        lock.try_lock().map_err(|e| match e {
            fs::TryLockError::WouldBlock => SaveError::Busy,
            fs::TryLockError::Error(_) => SaveError::NotWritten,
        })?;
        Ok(lock)
    }

    fn verify_current(&mut self) -> Result<(), SaveError> {
        if let Some(expected) = &self.expected {
            if self
                .read_current()
                .is_ok_and(|(observed, _)| &observed == expected)
            {
                return Ok(());
            }
        }
        self.expected = None;
        Err(SaveError::ReloadRequired)
    }

    pub fn save(&mut self, prefs: &Preferences) -> Result<SaveOutcome, SaveError> {
        self.save_with(prefs, sync_directories)
    }

    fn save_with(
        &mut self,
        prefs: &Preferences,
        sync_committed: impl FnOnce(&Path, &[PathBuf]) -> std::io::Result<()>,
    ) -> Result<SaveOutcome, SaveError> {
        let contents = prefs.encode().map_err(|_| SaveError::NotWritten)?;
        // Fail without touching an outdated/unknown data file. Recheck under the
        // writer lock, immediately before rename, not from a startup snapshot.
        self.verify_current()?;
        let parent = self.parent().map_err(|_| SaveError::NotWritten)?.to_owned();
        let ancestors = self.inspect_parent().map_err(|_| SaveError::NotWritten)?;
        let mut dir = fs::DirBuilder::new();
        dir.recursive(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            dir.mode(0o700);
        }
        dir.create(&parent).map_err(|_| SaveError::NotWritten)?;
        self.inspect_parent().map_err(|_| SaveError::NotWritten)?;
        let _lock = self.try_write_lock()?;
        let mut temp =
            PendingWrite::stage(&parent, contents.as_bytes()).map_err(|_| SaveError::NotWritten)?;
        self.verify_current()?;
        temp.commit(&self.path).map_err(|_| SaveError::NotWritten)?;

        // Rename is the commit point: advancing the expected revision belongs
        // here even when syncing the directory entries subsequently fails.
        self.expected = Some(Revision::Present(contents.into_bytes()));
        Ok(if sync_committed(&parent, &ancestors).is_ok() {
            SaveOutcome::Saved
        } else {
            SaveOutcome::DurabilityUnverified
        })
    }
}

fn is_private_file(m: &fs::Metadata) -> bool {
    if !m.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        if m.nlink() != 1 || m.permissions().mode() & 0o077 != 0 {
            return false;
        }
    }
    true
}
fn inspect_private_file(path: &Path) -> Result<Option<fs::Metadata>, LoadError> {
    match fs::symlink_metadata(path) {
        Ok(m) if is_private_file(&m) => Ok(Some(m)),
        Ok(_) => Err(LoadError::UnexpectedStorage),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(LoadError::Unreadable),
    }
}
fn check_open_file(file: &File, observed: &fs::Metadata) -> Result<(), LoadError> {
    let m = file.metadata().map_err(|_| LoadError::Unreadable)?;
    if !is_private_file(&m) {
        return Err(LoadError::UnexpectedStorage);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if m.dev() != observed.dev() || m.ino() != observed.ino() {
            return Err(LoadError::UnexpectedStorage);
        }
    }
    #[cfg(not(unix))]
    let _ = observed;
    Ok(())
}

struct PendingWrite {
    path: PathBuf,
    committed: bool,
}
impl PendingWrite {
    fn stage(parent: &Path, contents: &[u8]) -> std::io::Result<Self> {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let mut opts = OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        for _ in 0..10 {
            let path = parent.join(format!(
                ".preferences-{}-{}.new",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::Relaxed)
            ));
            let mut f = match opts.open(&path) {
                Ok(f) => f,
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            };
            let staged = Self {
                path,
                committed: false,
            };
            let result = f.write_all(contents).and_then(|()| f.sync_all());
            drop(f);
            result?;
            return Ok(staged);
        }
        Err(std::io::Error::from(ErrorKind::AlreadyExists))
    }

    fn commit(&mut self, dest: &Path) -> std::io::Result<()> {
        fs::rename(&self.path, dest)?;
        self.committed = true;
        Ok(())
    }
}
impl Drop for PendingWrite {
    fn drop(&mut self) {
        if !self.committed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

#[cfg(unix)]
fn sync_directories(parent: &Path, ancestors: &[PathBuf]) -> std::io::Result<()> {
    File::open(parent)?.sync_all()?;
    for dir in ancestors {
        File::open(dir)?.sync_all()?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn sync_directories(_parent: &Path, _ancestors: &[PathBuf]) -> std::io::Result<()> {
    // This preview does not claim directory-entry crash durability on Windows
    // (or other targets) without independently verified native support.
    Err(std::io::Error::from(ErrorKind::Unsupported))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Peer {
    #[default]
    Hermes,
    OpenClaw,
}
impl Peer {
    pub fn name(self) -> &'static str {
        match self {
            Self::Hermes => "Hermes",
            Self::OpenClaw => "OpenClaw",
        }
    }
    fn idx(self) -> usize {
        match self {
            Self::Hermes => 0,
            Self::OpenClaw => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Health,
    Runtime,
    Monitor,
    Reply,
    Audio,
    Camera,
}
pub const PERMISSIONS: [Permission; 6] = [
    Permission::Health,
    Permission::Runtime,
    Permission::Monitor,
    Permission::Reply,
    Permission::Audio,
    Permission::Camera,
];
impl Permission {
    pub fn label(self) -> &'static str {
        match self {
            Self::Health => "View health",
            Self::Runtime => "Manage runtime",
            Self::Monitor => "Monitor messages",
            Self::Reply => "Send replies",
            Self::Audio => "Call audio",
            Self::Camera => "Camera",
        }
    }
    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Expiry {
    #[default]
    Disconnect,
    FifteenMinutes,
    OneHour,
}
impl Expiry {
    pub fn label(self) -> &'static str {
        match self {
            Self::Disconnect => "On disconnect",
            Self::FifteenMinutes => "15 minutes",
            Self::OneHour => "1 hour",
        }
    }
}

/// In-memory worksheet, not an authorization token. Never serialized or dispatched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PermissionDraft {
    mask: u8,
    pub conversation_placeholder: bool,
    pub expiry: Expiry,
}
impl PermissionDraft {
    pub fn selected(self, p: Permission) -> bool {
        self.mask & p.bit() != 0
    }
    pub fn toggle(&mut self, p: Permission) {
        self.mask ^= p.bit();
    }
    pub fn count(self) -> u32 {
        self.mask.count_ones()
    }
    pub fn review(self) -> Result<String, &'static str> {
        if self.count() == 0 {
            return Err("Select a draft permission first.");
        }
        if (self.selected(Permission::Monitor) || self.selected(Permission::Reply))
            && !self.conversation_placeholder
        {
            return Err(
                "Choose a conversation placeholder for this draft. No real conversation is available.",
            );
        }
        let permissions = PERMISSIONS
            .into_iter()
            .filter(|&p| self.selected(p))
            .map(|p| p.label())
            .collect::<Vec<_>>()
            .join(", ");
        let scope = if self.conversation_placeholder {
            "one unbound conversation"
        } else {
            "no conversations"
        };
        Ok(format!(
            "{permissions}. Scope: {scope}. Expires: {}. No permission granted.",
            self.expiry.label()
        ))
    }
}
#[derive(Clone, Debug, Default)]
pub struct DraftBook([PermissionDraft; 2]);
impl DraftBook {
    pub fn get(&self, p: Peer) -> PermissionDraft {
        self.0[p.idx()]
    }
    pub fn edit(&mut self, p: Peer) -> &mut PermissionDraft {
        &mut self.0[p.idx()]
    }
    pub fn clear(&mut self, p: Peer) {
        self.0[p.idx()] = PermissionDraft::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Isolated root; no tests read or mutate a real user preference directory.
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            static NEXT: AtomicU64 = AtomicU64::new(0);
            let root = env::temp_dir().canonicalize().unwrap();
            loop {
                let p = root.join(format!(
                    "bluebox-pref-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&p) {
                    Ok(()) => return Self(p),
                    Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                    Err(e) => panic!("fixture: {e}"),
                }
            }
        }
        fn store(&self) -> PreferenceStore {
            PreferenceStore::at(self.0.join("bluebox/preferences-v1"))
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn default_follows_system_and_creates_nothing() {
        let f = Fixture::new();
        let mut s = f.store();
        let p = s.load().unwrap();
        assert_eq!(p, Preferences::default());
        assert!(p.requested.is_none());
        for system in [false, true] {
            assert_eq!(p.theme.dark(system), system);
            assert!(!Theme::Light.dark(system));
            assert!(Theme::Dark.dark(system));
        }
        assert!(!s.path.parent().unwrap().exists());
    }
    #[test]
    fn save_reload_replace_and_clear_do_not_apply_or_serialize_any_grant() {
        let f = Fixture::new();
        let mut s = f.store();
        let mut p = Preferences {
            theme: Theme::Dark,
            requested: Some(RuntimeRequest::default()),
        };
        s.load().unwrap();
        s.save(&p).unwrap();
        assert_eq!(s.load().unwrap(), p);
        p.requested = None;
        p.theme = Theme::Light;
        s.save(&p).unwrap();
        assert_eq!(s.load().unwrap(), p);
        assert_eq!(
            fs::read_to_string(&s.path).unwrap(),
            "bluebox-preferences=1\ntheme=light\nrequested=none\n"
        );
        let dir = s.path.parent().unwrap();
        assert_eq!(fs::read_dir(dir).unwrap().count(), 2);
        assert_eq!(fs::read(dir.join("preferences-v1.lock")).unwrap(), b"");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(dir.join("preferences-v1.lock"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
            assert_eq!(
                fs::metadata(&s.path).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(
                fs::metadata(s.path.parent().unwrap())
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o700
            );
        }
    }
    #[test]
    fn parse_and_save_enforce_port_and_resource_boundaries_without_clobber() {
        assert_eq!(RuntimeRequest::parse_port("1024"), Ok(1024));
        assert_eq!(RuntimeRequest::parse_port("65535"), Ok(65535));
        for bad in [
            "",
            "1023",
            "65536",
            "01111",
            "+1024",
            " 1024",
            "3.14",
            "9e3",
            "１２３４",
            "1024\n",
        ] {
            assert!(RuntimeRequest::parse_port(bad).is_err(), "{bad:?}");
        }
        let f = Fixture::new();
        let mut s = f.store();
        let original = Preferences {
            theme: Theme::Dark,
            ..Default::default()
        };
        s.load().unwrap();
        s.save(&original).unwrap();
        let v = RuntimeRequest::default();
        for bad in [
            RuntimeRequest { vcpus: 0, ..v },
            RuntimeRequest { memory_gib: 5, ..v },
            RuntimeRequest {
                local_port: 80,
                ..v
            },
            RuntimeRequest {
                peer_port: v.local_port,
                ..v
            },
        ] {
            assert!(
                s.save(&Preferences {
                    requested: Some(bad),
                    ..original.clone()
                })
                .is_err()
            );
            assert_eq!(s.load().unwrap(), original);
        }
    }
    #[test]
    fn unknown_duplicate_truncated_large_and_non_utf8_files_rejected() {
        let f = Fixture::new();
        let mut s = f.store();
        s.load().unwrap();
        s.save(&Preferences::default()).unwrap();
        let valid = Preferences::default().encode().unwrap();
        for bytes in [
            valid.replace("=1", "=2").into_bytes(),
            valid.replace("none", "3,0,41820,41821").into_bytes(),
            valid.replace("none", "3,2,41820,41820").into_bytes(),
            valid
                .replace("theme=system", "theme=dark\ntheme=light")
                .into_bytes(),
            format!("{valid}grant=true\n").into_bytes(),
            b"bluebox-preferences=1\n".to_vec(),
            vec![0xFF],
            vec![b'x'; MAX_BYTES as usize + 1],
        ] {
            fs::write(&s.path, &bytes).unwrap();
            assert_eq!(s.load(), Err(LoadError::Unrecognized));
            assert_eq!(
                s.save(&Preferences::default()),
                Err(SaveError::ReloadRequired)
            );
            assert_eq!(fs::read(&s.path).unwrap(), bytes);
        }
    }
    #[cfg(unix)]
    #[test]
    fn do_not_read_or_replace_linked_or_shared_files() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let f = Fixture::new();
        let mut s = f.store();
        let other = f.0.join("untouched");
        fs::write(&other, b"fixture marker").unwrap();
        s.load().unwrap();
        s.save(&Preferences::default()).unwrap();
        fs::remove_file(&s.path).unwrap();
        symlink(&other, &s.path).unwrap();
        assert!(s.load().is_err());
        assert!(s.save(&Preferences::default()).is_err());
        assert_eq!(fs::read(&other).unwrap(), b"fixture marker");
        fs::remove_file(&s.path).unwrap();
        s.load().unwrap();
        s.save(&Preferences::default()).unwrap();
        fs::set_permissions(s.path.parent().unwrap(), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(s.load().is_err());
        assert!(s.save(&Preferences::default()).is_err());
    }
    #[test]
    fn unloaded_store_cannot_create_or_replace_preferences() {
        let f = Fixture::new();
        let mut s = f.store();
        assert_eq!(
            s.save(&Preferences::default()),
            Err(SaveError::ReloadRequired)
        );
        assert!(!s.path.parent().unwrap().exists());
    }

    #[test]
    fn running_instance_leaves_newer_schema_untouched() {
        let f = Fixture::new();
        let mut s = f.store();
        let mut p = s.load().unwrap();
        s.save(&p).unwrap();
        let newer = b"bluebox-preferences=2\ntheme=system\nrequested=none\nextra=kept\n";
        fs::write(&s.path, newer).unwrap();
        p.theme = Theme::Light;
        assert_eq!(s.save(&p), Err(SaveError::ReloadRequired));
        assert_eq!(fs::read(&s.path).unwrap(), newer);
        assert_eq!(s.load(), Err(LoadError::Unrecognized));
        assert_eq!(s.save(&p), Err(SaveError::ReloadRequired));
        assert_eq!(fs::read(&s.path).unwrap(), newer);
    }

    #[test]
    fn stale_second_instance_must_reload_before_adding_its_edit() {
        let f = Fixture::new();
        let mut first = f.store();
        let mut second = f.store();
        let mut a = first.load().unwrap();
        let mut b = second.load().unwrap();
        a.theme = Theme::Dark;
        b.requested = Some(RuntimeRequest::default());
        first.save(&a).unwrap();
        assert_eq!(second.save(&b), Err(SaveError::ReloadRequired));
        assert_eq!(f.store().load().unwrap(), a);

        // The UI would ask for reload before the user applies a new edit.
        let mut reloaded = second.load().unwrap();
        reloaded.requested = b.requested;
        second.save(&reloaded).unwrap();
        assert_eq!(f.store().load().unwrap(), reloaded);
        assert_eq!(reloaded.theme, Theme::Dark);
        assert_eq!(first.save(&a), Err(SaveError::ReloadRequired));
    }

    #[test]
    fn live_lock_blocks_other_writer_without_replacing_data_or_leaving_staged_files() {
        let f = Fixture::new();
        let mut a = f.store();
        let mut b = f.store();
        let p = a.load().unwrap();
        a.save(&p).unwrap();
        let mut proposed = b.load().unwrap();
        proposed.theme = Theme::Dark;
        let lock = a.try_write_lock().unwrap();
        assert_eq!(b.save(&proposed), Err(SaveError::Busy));
        assert_eq!(a.load().unwrap(), p);
        assert_eq!(fs::read_dir(a.path.parent().unwrap()).unwrap().count(), 2);
        drop(lock);
        b.save(&proposed).unwrap();
        assert_eq!(f.store().load().unwrap(), proposed);
    }

    #[test]
    fn write_not_attempted_for_unexpected_lock_and_valid_changes_remain_retryable() {
        let f = Fixture::new();
        let mut s = f.store();
        let original = s.load().unwrap();
        s.save(&original).unwrap();
        let lock_path = s.path.with_file_name("preferences-v1.lock");
        fs::write(&lock_path, b"not a bluebox lock file").unwrap();
        let proposed = Preferences {
            theme: Theme::Dark,
            ..original.clone()
        };
        assert_eq!(s.save(&proposed), Err(SaveError::NotWritten));
        assert_eq!(f.store().load().unwrap(), original);
        assert_eq!(fs::read(&lock_path).unwrap(), b"not a bluebox lock file");

        fs::write(lock_path, b"").unwrap();
        s.save(&proposed).unwrap();
        assert_eq!(f.store().load().unwrap(), proposed);
    }

    #[test]
    fn post_rename_sync_failure_confirms_commit_and_advances_expected_revision() {
        let f = Fixture::new();
        let mut s = f.store();
        let mut p = s.load().unwrap();
        p.theme = Theme::Dark;
        let saved_bytes = p.encode().unwrap();
        let path = s.path.clone();
        let outcome = s.save_with(&p, |parent, anchors| {
            assert_eq!(parent, path.parent().unwrap());
            assert!(anchors.contains(&f.0));
            assert_eq!(fs::read_to_string(&path).unwrap(), saved_bytes);
            Err(std::io::Error::other("injected directory-sync failure"))
        });
        assert_eq!(outcome, Ok(SaveOutcome::DurabilityUnverified));
        assert_eq!(f.store().load().unwrap(), p);

        // No reload is needed to save a later deliberate change from this instance.
        p.theme = Theme::Light;
        assert!(s.save(&p).is_ok());
        assert_eq!(f.store().load().unwrap(), p);
    }

    #[test]
    fn compatible_prior_text_round_trips_but_distinct_bytes_require_reload() {
        let f = Fixture::new();
        let mut s = f.store();
        let original = s.load().unwrap();
        s.save(&original).unwrap();
        let crlf = original.encode().unwrap().replace('\n', "\r\n");
        fs::write(&s.path, &crlf).unwrap();
        let proposed = Preferences {
            theme: Theme::Dark,
            ..original.clone()
        };
        assert_eq!(s.save(&proposed), Err(SaveError::ReloadRequired));
        assert_eq!(fs::read_to_string(&s.path).unwrap(), crlf);
        assert_eq!(s.load().unwrap(), original);
        s.save(&proposed).unwrap();
        assert_eq!(f.store().load().unwrap(), proposed);
    }

    #[test]
    fn drafts_scope_expiry_clear_and_peers_are_isolated() {
        let mut b = DraftBook::default();
        assert!(b.get(Peer::Hermes).review().is_err());
        assert_eq!(b.get(Peer::OpenClaw).count(), 0);
        for p in PERMISSIONS {
            assert!(!b.get(Peer::Hermes).selected(p));
            b.edit(Peer::Hermes).toggle(p);
        }
        assert_eq!(b.get(Peer::Hermes).count(), 6);
        assert!(b.get(Peer::Hermes).review().is_err());
        b.edit(Peer::Hermes).conversation_placeholder = true;
        b.edit(Peer::Hermes).expiry = Expiry::FifteenMinutes;
        let summary = b.get(Peer::Hermes).review().unwrap();
        assert!(summary.contains("one unbound conversation"));
        assert!(summary.contains("15 minutes"));
        assert!(summary.contains("No permission granted"));
        b.edit(Peer::OpenClaw).toggle(Permission::Health);
        b.clear(Peer::Hermes);
        assert_eq!(b.get(Peer::Hermes), PermissionDraft::default());
        assert!(b.get(Peer::OpenClaw).selected(Permission::Health));
    }
}
