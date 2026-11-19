//! Explicit, workspace-scoped persistence. No default directory or recovery fallback.

use std::path::{Path, PathBuf};

use serde_json::Value;

#[cfg(windows)]
use {
    crate::{DiskSnapshot, Document, MAX_FILE_BYTES, open_file, save_file},
    std::{
        ffi::OsString,
        fs::{self, File, OpenOptions},
        io::{self, Read, Write},
        os::windows::{ffi::OsStrExt, fs::OpenOptionsExt},
        path::Component,
    },
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreError {
    pub path: Option<PathBuf>,
    pub reason: String,
    pub raw: Option<Vec<u8>>,
}

#[derive(Debug)]
pub(super) struct Store {
    path: PathBuf,
    #[cfg(windows)]
    _lock: File,
    #[cfg(windows)]
    disk: Option<DiskSnapshot>,
    #[cfg(windows)]
    failed: bool,
}

impl Store {
    pub(super) fn open(
        state_dir: Option<&Path>,
        workspace: &Path,
    ) -> Result<(Self, Option<Value>), StoreError> {
        #[cfg(not(windows))]
        {
            let _ = workspace;
            Err(StoreError {
                path: state_dir.map(Path::to_path_buf),
                reason: "run-state storage is unsupported on this platform".to_owned(),
                raw: None,
            })
        }
        #[cfg(windows)]
        {
            let directory = state_dir.ok_or_else(|| StoreError {
                path: None,
                reason: "run-state directory was not supplied".to_owned(),
                raw: None,
            })?;
            let workspace = fs::canonicalize(workspace)
                .map_err(|error| failure(workspace, format!("resolve workspace: {error}")))?;
            if !workspace.is_dir() {
                return Err(failure(&workspace, "workspace is not a directory"));
            }
            // Resolve an existing ancestor before creating anything: in particular,
            // a supplied junction must not make us create a directory inside the TC workspace.
            let candidate = resolve_directory(directory)?;
            if is_within(&candidate, &workspace)? {
                return Err(failure(
                    directory,
                    "run-state directory must be outside the workspace",
                ));
            }
            fs::create_dir_all(&candidate)
                .map_err(|error| failure(&candidate, format!("create directory: {error}")))?;
            let directory = fs::canonicalize(&candidate)
                .map_err(|error| failure(&candidate, format!("resolve directory: {error}")))?;
            if is_within(&directory, &workspace)? {
                return Err(failure(
                    &directory,
                    "run-state directory resolves inside the workspace",
                ));
            }
            let stem = format!("run-{:016x}", workspace_hash(&workspace));
            let path = directory.join(format!("{stem}.json"));
            let lock_path = directory.join(format!("{stem}.lock"));
            // A persistent lock filename avoids a delete/recreate race between owners.
            // The owned handle alone grants the lease; process exit releases it.
            let lock = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .share_mode(0)
                .open(&lock_path)
                .map_err(|error| {
                    failure(&lock_path, format!("acquire workspace lease: {error}"))
                })?;
            let disk = match fs::symlink_metadata(&path) {
                Ok(metadata) => {
                    if !metadata.file_type().is_file() {
                        return Err(with_raw(&path, "run-state path is not a regular file"));
                    }
                    Some(open_file(&path).map_err(|error| with_raw(&path, error.to_string()))?)
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => {
                    return Err(with_raw(&path, format!("inspect run-state file: {error}")));
                }
            };
            let value = disk
                .as_ref()
                .map(|opened| {
                    validate_json(opened.document.as_bytes())
                        .map_err(|error| parsed_error(&path, error, opened.document.as_bytes()))?;
                    serde_json::from_slice(opened.document.as_bytes()).map_err(|error| {
                        parsed_error(
                            &path,
                            format!("parse run-state JSON: {error}"),
                            opened.document.as_bytes(),
                        )
                    })
                })
                .transpose()?;
            Ok((
                Self {
                    path,
                    _lock: lock,
                    disk: disk.map(|opened| opened.disk),
                    failed: false,
                },
                value,
            ))
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn original_bytes(&self) -> Option<&[u8]> {
        #[cfg(windows)]
        {
            self.disk.as_ref().and_then(|disk| match disk.state() {
                crate::DiskState::File { contents, .. } => Some(contents.bytes.as_ref()),
                _ => None,
            })
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    pub(super) fn write(&mut self, value: &Value) -> Result<(), StoreError> {
        #[cfg(not(windows))]
        {
            let _ = value;
            Err(StoreError {
                path: Some(self.path.clone()),
                reason: "run-state storage is unsupported on this platform".to_owned(),
                raw: None,
            })
        }
        #[cfg(windows)]
        {
            if self.failed {
                return Err(failure(
                    &self.path,
                    "run-state storage is closed after an earlier failure",
                ));
            }
            let result = self.write_once(value);
            if result.is_err() {
                self.failed = true;
            }
            result
        }
    }

    #[cfg(windows)]
    fn write_once(&mut self, value: &Value) -> Result<(), StoreError> {
        let mut buffer = LimitedBuffer(Vec::new());
        serde_json::to_writer(&mut buffer, value)
            .map_err(|error| failure(&self.path, format!("encode run-state JSON: {error}")))?;
        validate_json(&buffer.0).map_err(|error| failure(&self.path, error))?;
        let text = String::from_utf8(buffer.0)
            .map_err(|error| failure(&self.path, format!("encode UTF-8: {error}")))?;
        if let Some(expected) = &self.disk {
            let saved = save_file(expected, &Document::from_text(&text))
                .map_err(|error| with_raw(&self.path, format!("save run-state: {error}")))?;
            self.disk = Some(saved.disk);
            if let Some(error) = saved.remaining_backup {
                return Err(with_raw(
                    &self.path,
                    format!("run-state was written but its original backup remains: {error}"),
                ));
            }
        } else {
            // Reserve the final name before the first request can be sent. A partial
            // write remains visible and closes later opens; it is never silently removed.
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.path)
                .map_err(|error| with_raw(&self.path, format!("create run-state: {error}")))?;
            file.write_all(text.as_bytes())
                .and_then(|()| file.sync_all())
                .map_err(|error| with_raw(&self.path, format!("flush run-state: {error}")))?;
            drop(file);
            let opened = open_file(&self.path)
                .map_err(|error| with_raw(&self.path, format!("verify run-state: {error}")))?;
            if opened.document.as_bytes() != text.as_bytes() {
                return Err(with_raw(
                    &self.path,
                    "run-state bytes changed during creation",
                ));
            }
            self.disk = Some(opened.disk);
        }
        Ok(())
    }

    /// Only the model's explicit clearing paths call this. Dropping Store never clears it.
    pub(super) fn clear(&mut self) -> Result<(), StoreError> {
        #[cfg(not(windows))]
        {
            Err(StoreError {
                path: Some(self.path.clone()),
                reason: "run-state storage is unsupported on this platform".to_owned(),
                raw: None,
            })
        }
        #[cfg(windows)]
        {
            if let Some(expected) = &self.disk {
                match crate::detect_change(expected) {
                    crate::Detection::Unchanged(_) => {}
                    other => {
                        self.failed = true;
                        return Err(with_raw(
                            &self.path,
                            format!("state changed before clearing: {other:?}"),
                        ));
                    }
                }
            } else {
                match fs::symlink_metadata(&self.path) {
                    Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                    Ok(_) => {
                        return Err(with_raw(
                            &self.path,
                            "unobserved state file appeared before clearing",
                        ));
                    }
                    Err(error) => {
                        return Err(with_raw(
                            &self.path,
                            format!("inspect before clearing: {error}"),
                        ));
                    }
                }
            }
            match fs::remove_file(&self.path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    self.failed = true;
                    return Err(with_raw(&self.path, format!("clear run-state: {error}")));
                }
            }
            self.disk = None;
            self.failed = false;
            Ok(())
        }
    }
}

#[cfg(windows)]
fn failure(path: &Path, reason: impl Into<String>) -> StoreError {
    StoreError {
        path: Some(path.to_path_buf()),
        reason: reason.into(),
        raw: None,
    }
}

#[cfg(windows)]
fn parsed_error(path: &Path, reason: impl Into<String>, bytes: &[u8]) -> StoreError {
    let mut error = failure(path, reason);
    error.raw = Some(bytes.to_vec());
    error
}

#[cfg(windows)]
fn with_raw(path: &Path, reason: impl Into<String>) -> StoreError {
    let mut error = failure(path, reason);
    let mut raw = Vec::new();
    match File::open(path).and_then(|file| file.take(MAX_FILE_BYTES + 1).read_to_end(&mut raw)) {
        Ok(_) => {
            if raw.len() as u64 > MAX_FILE_BYTES {
                raw.truncate(MAX_FILE_BYTES as usize);
                error
                    .reason
                    .push_str("; raw bytes are a MAX_FILE_BYTES prefix excerpt");
            }
            error.raw = Some(raw);
        }
        Err(read_error) => {
            if !raw.is_empty() {
                error.raw = Some(raw);
                error
                    .reason
                    .push_str("; raw bytes are an incomplete read excerpt");
            }
            error
                .reason
                .push_str(&format!("; read original bytes: {read_error}"));
        }
    }
    error
}

#[cfg(windows)]
fn resolve_directory(path: &Path) -> Result<PathBuf, StoreError> {
    if !path.is_absolute()
        || path.components().any(|component| {
            matches!(component, Component::ParentDir)
                || matches!(component, Component::Normal(name) if name.encode_wide().any(|unit| unit == 0))
        })
    {
        return Err(failure(path, "run-state directory must be an explicit absolute path without parent traversal"));
    }
    let mut ancestor = path.to_path_buf();
    let mut missing: Vec<OsString> = Vec::new();
    loop {
        match fs::canonicalize(&ancestor) {
            Ok(mut resolved) => {
                for component in missing.iter().rev() {
                    resolved.push(component);
                }
                return Ok(resolved);
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let name = ancestor.file_name().ok_or_else(|| {
                    failure(path, format!("no existing directory ancestor: {error}"))
                })?;
                missing.push(name.to_owned());
                if !ancestor.pop() {
                    return Err(failure(path, "no existing directory ancestor"));
                }
            }
            Err(error) => return Err(failure(path, format!("resolve directory: {error}"))),
        }
    }
}

#[cfg(windows)]
fn workspace_hash(workspace: &Path) -> u64 {
    // FNV-1a over the canonical path's UTF-16LE units. Stable, not a security hash.
    // The model also validates its stored workspace identity to reject collisions.
    workspace
        .as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

#[cfg(windows)]
fn is_within(path: &Path, workspace: &Path) -> Result<bool, StoreError> {
    let mut path_components = path.components();
    for expected in workspace.components() {
        let Some(actual) = path_components.next() else {
            return Ok(false);
        };
        let actual: Vec<_> = actual.as_os_str().encode_wide().collect();
        let expected: Vec<_> = expected.as_os_str().encode_wide().collect();
        let actual_len = i32::try_from(actual.len())
            .map_err(|_| failure(path, "directory component exceeds Win32 length"))?;
        let expected_len = i32::try_from(expected.len())
            .map_err(|_| failure(workspace, "workspace component exceeds Win32 length"))?;
        // SAFETY: both arrays are live for their explicit lengths; TRUE is exactly 1.
        // Unicode ordinal comparison uses the OS uppercase table, not a locale.
        // https://learn.microsoft.com/windows/win32/api/stringapiset/nf-stringapiset-comparestringordinal
        let comparison = unsafe {
            compare_string_ordinal(
                actual.as_ptr(),
                actual_len,
                expected.as_ptr(),
                expected_len,
                1,
            )
        };
        match comparison {
            2 => {}
            1 | 3 => return Ok(false),
            _ => {
                return Err(failure(
                    path,
                    format!(
                        "compare directory components: {}",
                        io::Error::last_os_error()
                    ),
                ));
            }
        }
    }
    Ok(true)
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    #[link_name = "CompareStringOrdinal"]
    fn compare_string_ordinal(
        first: *const u16,
        first_length: i32,
        second: *const u16,
        second_length: i32,
        ignore_case: i32,
    ) -> i32;
}

#[cfg(windows)]
fn validate_json(bytes: &[u8]) -> Result<(), String> {
    // Bound structure before object_fields/Vec allocate one entry per key/item.
    // Byte size is separately bounded by MAX_FILE_BYTES. Stored script/reply text
    // lives in strings, so it does not consume this structural budget.
    const MAX_STRUCTURE: usize = 65_536;
    const MAX_DEPTH: usize = 64;
    let mut quoted = false;
    let mut escaped = false;
    let mut depth = 0_usize;
    let mut structure = 0_usize;
    for byte in bytes {
        if quoted {
            if escaped {
                escaped = false;
            } else if *byte == b'\\' {
                escaped = true;
            } else if *byte == b'"' {
                quoted = false;
            }
            continue;
        }
        match *byte {
            b'"' => quoted = true,
            b'{' | b'[' => {
                depth += 1;
                structure += 1;
            }
            b'}' | b']' => depth = depth.saturating_sub(1),
            b',' | b':' => structure += 1,
            _ => {}
        }
        if depth > MAX_DEPTH || structure > MAX_STRUCTURE {
            return Err(
                "run-state JSON exceeds structural limits (depth 64, tokens 65536)".to_owned(),
            );
        }
    }
    let raw: &hbs_rpc::RawValue =
        serde_json::from_slice(bytes).map_err(|error| format!("parse run-state JSON: {error}"))?;
    let mut pending = vec![raw];
    while let Some(value) = pending.pop() {
        match value.get().as_bytes().first() {
            Some(b'{') => {
                let fields = hbs_rpc::object_fields(value)
                    .map_err(|error| format!("run-state object: {error:?}"))?;
                pending.extend(fields.into_values());
            }
            Some(b'[') => {
                let items: Vec<&hbs_rpc::RawValue> = serde_json::from_str(value.get())
                    .map_err(|error| format!("run-state array: {error}"))?;
                pending.extend(items);
            }
            _ => {}
        }
    }
    Ok(())
}

#[cfg(windows)]
struct LimitedBuffer(Vec<u8>);

#[cfg(windows)]
impl Write for LimitedBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() as u64 > MAX_FILE_BYTES.saturating_sub(self.0.len() as u64) {
            return Err(io::Error::other("run-state JSON exceeds MAX_FILE_BYTES"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(all(test, windows))]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use ::windows::Win32::System::Com::CoCreateGuid;
    use serde_json::json;

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let target =
                fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"))
                    .unwrap();
            let root = loop {
                // SAFETY: GUID creation owns its output and requires no COM apartment.
                let guid = unsafe { CoCreateGuid() }.unwrap();
                let root = target.join(format!("t053-store-{guid:?}"));
                match fs::create_dir(&root) {
                    Ok(()) => break root,
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("reserve store fixture: {error}"),
                }
            };
            fs::create_dir(root.join("workspace")).unwrap();
            fs::create_dir(root.join("other-workspace")).unwrap();
            Self(root)
        }

        fn open(&self, name: &str) -> Result<(Store, Option<Value>), StoreError> {
            Store::open(Some(&self.0.join("state")), &self.0.join(name))
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target");
            let cleanup = fs::canonicalize(target).and_then(|target| {
                if !self.0.starts_with(&target) || self.0 == target {
                    return Err(io::Error::other("fixture is outside target"));
                }
                fs::remove_dir_all(&self.0)
            });
            if let Err(error) = cleanup {
                if std::thread::panicking() {
                    let _ = writeln!(io::stderr().lock(), "store fixture cleanup: {error}");
                } else {
                    panic!("store fixture cleanup: {error}");
                }
            }
        }
    }

    #[test]
    fn persisted_bytes_survive_restart_and_leases_are_workspace_scoped() {
        // T053 AC 3/4, decisions 2/4: retention and isolation, never an implicit clear.
        let fixture = Fixture::new();
        let (mut store, initial) = fixture.open("workspace").unwrap();
        assert!(initial.is_none());
        let record = json!({"workspace":"fake", "job":"fake-job", "bytes":"\r\n"});
        store.write(&record).unwrap();
        let bytes = fs::read(store.path()).unwrap();
        assert!(fixture.open("workspace").is_err());
        let other = fixture.open("other-workspace").unwrap();
        assert!(other.1.is_none());
        assert_ne!(store.path(), other.0.path());
        drop(other);
        drop(store);
        let (mut store, restored) = fixture.open("workspace").unwrap();
        assert_eq!(restored, Some(record));
        assert_eq!(fs::read(store.path()).unwrap(), bytes);
        store.write(&json!({"job":"fake-new"})).unwrap();
        assert_eq!(fs::read_dir(fixture.0.join("state")).unwrap().count(), 3);
        store.clear().unwrap();
        assert!(!store.path().exists());
    }

    #[test]
    fn corrupt_and_non_utf8_state_are_preserved_with_original_bytes() {
        // T053 AC 5 / decision 3: never recover by overwriting an unreadable record.
        let fixture = Fixture::new();
        let (store, _) = fixture.open("workspace").unwrap();
        let path = store.path().to_owned();
        drop(store);
        for bytes in [b"{fake broken JSON".as_slice(), b"\xff\xfe"] {
            fs::write(&path, bytes).unwrap();
            let error = match fixture.open("workspace") {
                Err(error) => error,
                Ok(_) => panic!("corrupt state must be unavailable"),
            };
            assert_eq!(error.raw.as_deref(), Some(bytes));
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }

    #[test]
    fn external_change_and_failed_save_do_not_overwrite_or_allow_retry() {
        // T053 persistence constraint: retain the earlier/external record on failure.
        let fixture = Fixture::new();
        let (mut store, _) = fixture.open("workspace").unwrap();
        store.write(&json!({"job":"fake-first"})).unwrap();
        let external = b"{\"job\":\"fake-external\"}";
        fs::write(store.path(), external).unwrap();
        assert!(store.write(&json!({"job":"fake-replacement"})).is_err());
        assert_eq!(fs::read(store.path()).unwrap(), external);
        assert!(store.write(&json!({"job":"fake-retry"})).is_err());
        assert_eq!(fs::read(store.path()).unwrap(), external);
        assert!(store.clear().is_err());
        assert_eq!(fs::read(store.path()).unwrap(), external);
        drop(store);
        let (mut reopened, _) = fixture.open("workspace").unwrap();
        reopened.clear().unwrap();
        reopened
            .write(&json!({"job":"fake-user-resolved"}))
            .unwrap();
    }

    #[test]
    fn missing_directory_input_and_workspace_descendants_are_unavailable() {
        // T053 AC 1 / decision 2: no fallback and no writes into the TC workspace.
        let fixture = Fixture::new();
        let workspace = fixture.0.join("workspace");
        assert!(Store::open(None, &workspace).is_err());
        assert!(Store::open(Some(&workspace), &workspace).is_err());
        let nested = workspace.join("never-created").join("state");
        assert!(Store::open(Some(&nested), &workspace).is_err());
        assert!(!workspace.join("never-created").exists());
        assert_eq!(fs::read_dir(&workspace).unwrap().count(), 0);
    }

    #[test]
    fn duplicate_keys_at_every_depth_and_excessive_structure_are_rejected() {
        // T053 decision 3: decoding may not hide an earlier blocking record.
        let fixture = Fixture::new();
        let (store, _) = fixture.open("workspace").unwrap();
        let path = store.path().to_owned();
        drop(store);
        for raw in [
            r#"{"version":1,"version":2}"#,
            r#"{"records":[{"job":"fake-kept","j\u006fb":"fake-overwrite"}]}"#,
        ] {
            fs::write(&path, raw).unwrap();
            let error = match fixture.open("workspace") {
                Err(error) => error,
                Ok(_) => panic!("duplicate keys must be rejected"),
            };
            assert!(error.reason.contains("DuplicateKey"));
            assert_eq!(error.raw.as_deref(), Some(raw.as_bytes()));
            assert_eq!(fs::read(&path).unwrap(), raw.as_bytes());
        }
        let excessive = format!("{}null{}", "[".repeat(65), "]".repeat(65));
        assert!(validate_json(excessive.as_bytes()).is_err());
        assert!(validate_json(br#"{"text":"[]\\\"{,:","values":[{},null,0]}"#).is_ok());
    }

    #[test]
    fn unreadable_and_write_failure_preserve_the_previous_record() {
        // T053 decision 3 / write durability: OS sharing failure stays visible.
        let fixture = Fixture::new();
        let (mut store, _) = fixture.open("workspace").unwrap();
        store.write(&json!({"job":"fake-kept"})).unwrap();
        let path = store.path().to_owned();
        let before = fs::read(&path).unwrap();
        let locked = OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert!(store.write(&json!({"job":"fake-new"})).is_err());
        drop(store);
        assert!(fixture.open("workspace").is_err());
        drop(locked);
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(fixture.open("workspace").is_ok());
    }

    #[test]
    fn containment_uses_windows_ordinal_case_and_component_boundaries() {
        assert!(is_within(Path::new(r"C:\FAKE\ÄREA\child"), Path::new(r"c:\fake\ärea")).unwrap());
        assert!(!is_within(Path::new(r"C:\fake\area-other"), Path::new(r"c:\FAKE\area")).unwrap());
    }
}
