//! The model of the user key file `keymap.toml` (contract change KEY-C, `hbs_workspace.md`
//! 「키 파일의 모델 Keymap」; ADR 0064). Package KEY-G1 writes the reading, the snapshot and the
//! table it gives the assembly's apply function; the writes are package KEY-G2's.
//!
//! The file is read on the background executor at the start and on `reload` (the key editor
//! opening, the file saved as a document, the command `키: 키 파일 다시 읽기`); never polled or
//! watched (PF-4). The bytes are parsed by `hbs_files::parse_toml` and decoded and judged by
//! `hbs_keymap` (pure); nothing here writes or creates the file.

use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter};
use hbs_files::{TomlError, parse_toml};
use hbs_keymap::{
    Catalog, EffectiveTable, KEYMAP_FILE, KEYMAP_MAX_BYTES, KeymapFileError, UserKeymap,
    decode_keymap, effective,
};
use hbs_text::ByteRange;

use crate::disk::io_failure;
use crate::{AppFolders, BrokenFile, FolderError, IoFailure};

/// What became of the key file (`hbs_workspace.md` KEY-C 4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapFile {
    /// No read has ended yet: not an empty user layer (the screen says `찾는 중`).
    NotRead,
    /// The app folders are not known: the file can never be read.
    NoFolder(FolderError),
    /// The folder holds no key file: the user layer is empty, which is no error.
    Missing,
    /// The file holds `size` bytes, more than `limit` (`KEYMAP_MAX_BYTES`); not parsed.
    TooLarge { size: u64, limit: u64 },
    /// The file is there and could not be read.
    Unreadable(IoFailure),
    /// `parse_toml` refused the bytes, or they are not UTF-8 (with the excerpt of contract 23).
    Broken(BrokenFile),
    /// The tree is no key file of version 1: the version, the shape or the number of rows
    /// (`hbs_keymap.md` 7.4).
    Refused(KeymapFileError),
    /// The file was read and its rows decoded; each row is judged in the table.
    Read,
}

impl KeymapFile {
    /// Whether the user layer is not applied because of the file: a read that failed or a file
    /// that is not a key file. `NotRead` and `Missing` are not (`hbs_keymap.md` 7.4).
    pub fn is_error(&self) -> bool {
        matches!(
            self,
            KeymapFile::NoFolder(_)
                | KeymapFile::TooLarge { .. }
                | KeymapFile::Unreadable(_)
                | KeymapFile::Broken(_)
                | KeymapFile::Refused(_)
        )
    }
}

/// The key file as one immutable picture (`hbs_workspace.md` KEY-C 4). Cheap to clone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeymapSnapshot {
    pub file: KeymapFile,
    /// The decoded rows, only when `file` is `Read`.
    pub user: Option<Arc<UserKeymap>>,
    /// The table built from the rows when `file` is `Read`, else from no user layer (the
    /// default table and the locked binding). This is the **built** table, not the registered
    /// one: the assembly's apply function decides whether it is registered, and the places that
    /// show keys read the registered table (judgment J133 5).
    pub table: Arc<EffectiveTable>,
}

/// What the key file's model reports (`hbs_workspace.md` KEY-C 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapEvent {
    Changed(Arc<KeymapSnapshot>),
}

/// The key file of the roaming app folder, as a gpui entity. It never polls (PF-4) and never
/// calls `notify`.
pub struct Keymap {
    /// The key file of the roaming folder, or why the folders are not known.
    file: Result<PathBuf, FolderError>,
    catalog: Arc<Catalog>,
    snapshot: Arc<KeymapSnapshot>,
    /// A read runs.
    reading: bool,
    /// `reload` was called while a read ran: one more read follows it (the calls merge).
    again: bool,
}

impl EventEmitter<KeymapEvent> for Keymap {}

impl Keymap {
    /// The model of the key file of `folders` judged against `catalog` (the assembly built it at
    /// the start). With folders the snapshot is `NotRead` with the default table until the first
    /// read ends, which the owner starts with [`Keymap::reload`] right after (the assembly, once
    /// its other start reads are asked); without, it is `NoFolder` with the default table, and
    /// nothing is read or emitted. Nothing is created.
    pub fn new(folders: Result<AppFolders, FolderError>, catalog: Arc<Catalog>) -> Self {
        let file = match &folders {
            Ok(_) => KeymapFile::NotRead,
            Err(error) => KeymapFile::NoFolder(error.clone()),
        };
        let table = Arc::new(effective(&catalog, None));
        Keymap {
            file: folders.map(|folders| folders.roaming.join(KEYMAP_FILE)),
            catalog,
            snapshot: Arc::new(KeymapSnapshot {
                file,
                user: None,
                table,
            }),
            reading: false,
            again: false,
        }
    }

    /// The current snapshot; the same `Arc` until it changes.
    pub fn snapshot(&self) -> Arc<KeymapSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// The catalog the rows are judged against.
    pub fn catalog(&self) -> &Arc<Catalog> {
        &self.catalog
    }

    /// The key file's path in the roaming folder, or why the folders are not known.
    pub fn path(&self) -> Result<&Path, &FolderError> {
        self.file.as_deref()
    }

    /// Reads the key file again on the background executor; its end emits `Changed`. A call
    /// while a read runs makes one more read after it (calls merge). Without folders nothing is
    /// read.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let Ok(path) = &self.file else {
            return;
        };
        if self.reading {
            self.again = true;
            return;
        }
        self.reading = true;
        let path = path.clone();
        let catalog = Arc::clone(&self.catalog);
        let reading = cx.background_spawn(async move { read_keymap(&path, &catalog) });
        // `update` answers `Err` when the model was released before the read ended.
        cx.spawn(async move |this, cx| {
            let snapshot = reading.await;
            let _ = this.update(cx, |keymap, cx| keymap.finish_read(snapshot, cx));
        })
        .detach();
    }

    fn finish_read(&mut self, snapshot: KeymapSnapshot, cx: &mut Context<Self>) {
        self.reading = false;
        self.snapshot = Arc::new(snapshot);
        cx.emit(KeymapEvent::Changed(Arc::clone(&self.snapshot)));
        if std::mem::take(&mut self.again) {
            self.reload(cx);
        }
    }
}

/// Why the bytes of a key file give no user layer: the parser's refusal (or bytes that are not
/// UTF-8), or a tree that is no key file of version 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapBytesError {
    Broken(BrokenFile),
    Refused(KeymapFileError),
}

/// The user layer of the key file's `bytes` (`hbs_keymap.md` 7): `parse_toml`, then
/// `decode_keymap`. Pure: no IO; the bytes are not changed. The tests reach every byte through
/// it (judgment J140).
pub fn keymap_from_bytes(bytes: &[u8]) -> Result<UserKeymap, KeymapBytesError> {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            let start = error.valid_up_to();
            let end = error.error_len().map_or(bytes.len(), |len| start + len);
            return Err(KeymapBytesError::Broken(BrokenFile::from_bytes(
                bytes,
                Some(ByteRange { start, end }),
                error.to_string(),
            )));
        }
    };
    let tree = match parse_toml(text.as_bytes()) {
        Ok(tree) => tree,
        Err(TomlError::Syntax { range, detail, .. }) => {
            return Err(KeymapBytesError::Broken(BrokenFile::from_bytes(
                bytes, range, detail,
            )));
        }
        // `parse_toml` answers this only for bytes that are not UTF-8 (`hbs_files.md` 3.1).
        Err(TomlError::InvalidUtf8 { valid_up_to }) => {
            return Err(KeymapBytesError::Broken(BrokenFile::from_bytes(
                bytes,
                Some(ByteRange {
                    start: valid_up_to,
                    end: bytes.len(),
                }),
                "not UTF-8",
            )));
        }
    };
    decode_keymap(&tree, text).map_err(KeymapBytesError::Refused)
}

/// Reads the key file at `path` and builds its snapshot over `catalog` (on the background
/// executor). The size is checked before a byte is read, and the read takes at most one byte
/// more than the limit.
fn read_keymap(path: &Path, catalog: &Catalog) -> KeymapSnapshot {
    let base = |file: KeymapFile| KeymapSnapshot {
        file,
        user: None,
        table: Arc::new(effective(catalog, None)),
    };
    let unreadable = |error: &std::io::Error| base(KeymapFile::Unreadable(io_failure(error)));
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return base(KeymapFile::Missing),
        Err(error) => return unreadable(&error),
    };
    let limit = KEYMAP_MAX_BYTES;
    let size = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => return unreadable(&error),
    };
    if size > limit {
        return base(KeymapFile::TooLarge { size, limit });
    }
    let mut bytes = Vec::new();
    if let Err(error) = (&mut file).take(limit + 1).read_to_end(&mut bytes) {
        return unreadable(&error);
    }
    let read = bytes.len() as u64;
    if read > limit {
        // The file grew while it was read; its size now is at least what was read.
        return match file.metadata() {
            Ok(metadata) => base(KeymapFile::TooLarge {
                size: metadata.len().max(read),
                limit,
            }),
            Err(error) => unreadable(&error),
        };
    }
    match keymap_from_bytes(&bytes) {
        Ok(user) => {
            let table = Arc::new(effective(catalog, Some(&user)));
            KeymapSnapshot {
                file: KeymapFile::Read,
                user: Some(Arc::new(user)),
                table,
            }
        }
        Err(KeymapBytesError::Broken(broken)) => base(KeymapFile::Broken(broken)),
        Err(KeymapBytesError::Refused(error)) => base(KeymapFile::Refused(error)),
    }
}
