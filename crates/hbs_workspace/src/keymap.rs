//! The model of the user key file `keymap.toml` (contract change KEY-C, `hbs_workspace.md`
//! 「키 파일의 모델 Keymap」; ADR 0064). Package KEY-G1 wrote the reading, the snapshot and the
//! table it gives the assembly's apply function; package KEY-G2 the writes of the key editor.
//!
//! The file is read on the background executor at the start and on `reload` (the key editor
//! opening, the file saved as a document, the command `키: 키 파일 다시 읽기`); never polled or
//! watched (PF-4). The bytes are parsed by `hbs_files::parse_toml` and decoded and judged by
//! `hbs_keymap` (pure). A write ([`Keymap::write`]) is judged first, then runs on the background
//! executor with the settings file's rules (27.20): the file is compared with the bytes last read
//! or written, only the rows' bytes change (the row patches of `hbs_files.md` 42), and one save
//! leaves the old file or the new one. One read or write runs at a time.

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter};
use hbs_files::{
    PatchError, TomlError, TomlScalar, parse_toml, patch_append_row, patch_insert_key,
    patch_remove_row, patch_set_row_value,
};
use hbs_keymap::{
    ActionId, Candidate, Catalog, EffectiveTable, KEYMAP_FILE, KEYMAP_MAX_BYTES, KEYMAP_ROWS_MAX,
    KEYMAP_VERSION, KeyContext, KeySequence, KeymapFileError, RawField, Row, RowKind, RowOutcome,
    RowReason, RowRef, UserKeymap, check_candidate, decode_keymap, effective,
};
use hbs_text::ByteRange;

use crate::disk::{self, io_failure};
use crate::{
    AppFolders, BrokenFile, FolderError, IoFailure, SaveStep, SettingsWriteFailure, Stored,
    WriteRefusal,
};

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
    /// Whether the rows shown are the file's: `Writing` while a write runs, `No` when the last
    /// write did not store them (27.20's form; package KEY-G2). A read makes it `Yes`.
    pub stored: Stored,
    /// The file changed on disk since this model last read or wrote it: nothing is written
    /// until a read (`reload`) (`ux.md` 11, 「키보드 범주」).
    pub changed_on_disk: bool,
}

/// What the key file's model reports (`hbs_workspace.md` KEY-C 6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapEvent {
    Changed(Arc<KeymapSnapshot>),
}

/// A row of the key file named by its place and its content (review KEY-G2 F2, judgment J159):
/// its array and its place there, and the raw text of its `key`, `action` and `context` (`None`
/// for a field the row does not have). A write whose row is not there with that content any more
/// (the file was read again) is refused: the place alone could name another row.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RowId {
    pub row: RowRef,
    pub key: Option<String>,
    pub action: Option<String>,
    pub context: Option<String>,
}

impl RowId {
    /// The name of `row` as it is now.
    pub fn of(row: &Row) -> RowId {
        let raw = |field: &Option<RawField>| field.as_ref().map(|f| f.raw.clone());
        RowId {
            row: RowRef {
                kind: row.kind,
                index: row.index,
            },
            key: raw(&row.key),
            action: raw(&row.action),
            context: raw(&row.context),
        }
    }

    /// Whether `row` is this row: the same place and the same content.
    pub fn matches(&self, row: &Row) -> bool {
        *self == RowId::of(row)
    }
}

/// One change of the key file (`hbs_workspace.md` KEY-C 7; package KEY-G2). A row is named as
/// the snapshot's `user` holds it ([`RowId`]: its place and its content); the rows of one
/// [`Keymap::write`] are those of the file before it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeymapEdit {
    /// A `[[bind]]` row at the end of its array: `keys` for `action`, in `context` (`None`: no
    /// `context` field, every context the action declares).
    Bind {
        keys: KeySequence,
        action: ActionId,
        context: Option<KeyContext>,
    },
    /// An `[[unbind]]` row at the end of its array: the default binding of `keys` and `action`
    /// goes, in `context` or in every context (`None`).
    Unbind {
        keys: KeySequence,
        action: ActionId,
        context: Option<KeyContext>,
    },
    /// The row goes, with the comments and blank lines `hbs_files.md` 42 removes with it.
    RemoveRow(RowId),
    /// The `key` value of a `bind` row becomes `keys`; the row keeps its place and its other
    /// fields.
    SetRowKey { row: RowId, keys: KeySequence },
    /// Every `bind` and `unbind` row whose `action` is the id goes: the action has its default
    /// keys again.
    ResetAction(ActionId),
    /// Every `bind` and `unbind` row goes; `version`, the other root keys and the comments
    /// outside the rows stay.
    ResetAll,
}

/// Why [`Keymap::write`] refused at once; nothing changes and nothing is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeymapWriteError {
    /// No read of the file has ended yet, or a read runs: there are no bytes to change.
    NotRead,
    /// A write runs; one runs at a time.
    Writing,
    /// The user layer is not applied because of the file (no folder, broken, unreadable, too
    /// large, refused): nothing is written over it until a read finds a key file.
    FileNotUsable,
    /// The file changed on disk since the last read or write: read it again first.
    ChangedOnDisk,
    /// The edit at `edit` is a `SetRowKey` of an `unbind` row.
    NoSuchRow { edit: usize },
    /// The edit at `edit` names a row the file does not hold with that content any more: it was
    /// read again since the row was chosen (judgment J159).
    RowChanged { edit: usize },
    /// The file after the edits would hold more rows than `KEYMAP_ROWS_MAX`: its user layer would
    /// not be applied (judgment J159).
    TooManyRows { count: usize, limit: usize },
    /// The edit at `edit` would write a row that is not applied, for `reason` (`hbs_keymap.md`
    /// 8.1, 9.5): the locked key and the actions without keys are refused here.
    Refused { edit: usize, reason: RowReason },
}

/// The key file of the roaming app folder, as a gpui entity. It never polls (PF-4) and never
/// calls `notify`.
pub struct Keymap {
    /// The key file of the roaming folder, or why the folders are not known.
    file: Result<PathBuf, FolderError>,
    catalog: Arc<Catalog>,
    snapshot: Arc<KeymapSnapshot>,
    /// What a write compares the file with: the bytes last read or written.
    known: Known,
    /// The read or the write that runs.
    running: Option<Running>,
    /// `reload` was called while a read or a write ran: one more read follows it (the calls
    /// merge).
    again: bool,
    /// The failed write in full when `stored` is `No(WriteRefusal::Io(..))` (ER-4).
    write_failure: Option<SettingsWriteFailure>,
}

/// What the model knows of the file's bytes.
#[derive(Clone)]
enum Known {
    /// Nothing that can be written over: no read has ended, or the last read found a file whose
    /// user layer is not applied.
    Unusable,
    /// The last read found no file.
    NoFile,
    /// The bytes last read or written.
    Bytes(Arc<[u8]>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Running {
    Read,
    Write,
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
                stored: Stored::Yes,
                changed_on_disk: false,
            }),
            known: Known::Unusable,
            running: None,
            again: false,
            write_failure: None,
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

    /// The failed write in full (the step, the system's answer, a temporary file left behind):
    /// `Some` exactly when the snapshot's `stored` is `No(WriteRefusal::Io(failure))` with that
    /// failure.
    pub fn write_failure(&self) -> Option<&SettingsWriteFailure> {
        self.write_failure.as_ref()
    }

    /// Reads the key file again on the background executor; its end emits `Changed`. A call
    /// while a read or a write runs makes one more read after it (calls merge). Without folders
    /// nothing is read.
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        let Ok(path) = &self.file else {
            return;
        };
        if self.running.is_some() {
            self.again = true;
            return;
        }
        self.running = Some(Running::Read);
        let path = path.clone();
        let catalog = Arc::clone(&self.catalog);
        let reading = cx.background_spawn(async move { read_keymap(&path, &catalog) });
        // `update` answers `Err` when the model was released before the read ended.
        cx.spawn(async move |this, cx| {
            let (snapshot, known) = reading.await;
            let _ = this.update(cx, |keymap, cx| keymap.finish_read(snapshot, known, cx));
        })
        .detach();
    }

    fn finish_read(&mut self, snapshot: KeymapSnapshot, known: Known, cx: &mut Context<Self>) {
        self.running = None;
        self.known = known;
        self.write_failure = None;
        self.snapshot = Arc::new(snapshot);
        cx.emit(KeymapEvent::Changed(Arc::clone(&self.snapshot)));
        self.read_again(cx);
    }

    fn read_again(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.again) {
            self.reload(cx);
        }
    }

    /// Writes `edits` to the key file (`hbs_workspace.md` KEY-C 7): the snapshot says `Writing`
    /// at once (one `Changed`), and one write on the background executor compares the file with
    /// the bytes last read or written, changes only the bytes of the rows (`hbs_files.md` 42;
    /// the first write of a missing file starts it with `version = 1`), saves it once, and ends
    /// with the snapshot of the bytes written (one `Changed`). A file found changed on disk is
    /// not written and sets `changed_on_disk`.
    ///
    /// Refused at once, in this order, with nothing changed and no event: a read runs or none
    /// ended (`NotRead`), a write runs (`Writing`), a file whose user layer is not applied
    /// (`FileNotUsable`), a file changed on disk (`ChangedOnDisk`), then each edit in its order:
    /// a row the file does not have (`NoSuchRow`), a row that would not be applied (`Refused`:
    /// a `bind` row and a new key are judged by `hbs_keymap::check_candidate`, an `unbind` row by
    /// the judgment of its row).
    pub fn write(
        &mut self,
        edits: Vec<KeymapEdit>,
        cx: &mut Context<Self>,
    ) -> Result<(), KeymapWriteError> {
        match self.running {
            Some(Running::Read) => return Err(KeymapWriteError::NotRead),
            Some(Running::Write) => return Err(KeymapWriteError::Writing),
            None => {}
        }
        match &self.snapshot.file {
            KeymapFile::NotRead => return Err(KeymapWriteError::NotRead),
            KeymapFile::Missing | KeymapFile::Read => {}
            KeymapFile::NoFolder(_)
            | KeymapFile::TooLarge { .. }
            | KeymapFile::Unreadable(_)
            | KeymapFile::Broken(_)
            | KeymapFile::Refused(_) => return Err(KeymapWriteError::FileNotUsable),
        }
        if self.snapshot.changed_on_disk {
            return Err(KeymapWriteError::ChangedOnDisk);
        }
        let user = self.snapshot.user.as_deref();
        for (at, edit) in edits.iter().enumerate() {
            judge_edit(&self.catalog, &self.snapshot.table, user, edit)
                .map_err(|why| why.at(at))?;
        }
        // A file over the row limit is not applied at all (`hbs_keymap.md` 7.4): such a write is
        // refused before it is made. Its size is checked on the background executor, before the
        // save (`WriteRefusal::TooLarge`).
        let count = edited_rows(user, &edits)?.rows.len();
        if count > KEYMAP_ROWS_MAX {
            return Err(KeymapWriteError::TooManyRows {
                count,
                limit: KEYMAP_ROWS_MAX,
            });
        }
        let Ok(target) = &self.file else {
            return Err(KeymapWriteError::FileNotUsable);
        };
        let job = WriteJob {
            prepared: hbs_files::prepare_save(target),
            target: target.clone(),
            known: self.known.clone(),
            edits,
            catalog: Arc::clone(&self.catalog),
        };
        self.running = Some(Running::Write);
        self.write_failure = None;
        self.snapshot = Arc::new(KeymapSnapshot {
            stored: Stored::Writing,
            ..(*self.snapshot).clone()
        });
        cx.emit(KeymapEvent::Changed(Arc::clone(&self.snapshot)));
        let writing = cx.background_spawn(async move { write_keymap(job) });
        // `update` answers `Err` when the model was released before the write ended.
        cx.spawn(async move |this, cx| {
            let end = writing.await;
            let _ = this.update(cx, |keymap, cx| keymap.finish_write(end, cx));
        })
        .detach();
        Ok(())
    }

    /// Places the end of a write and emits `Changed` once.
    fn finish_write(&mut self, end: WriteEnd, cx: &mut Context<Self>) {
        self.running = None;
        let mut next = (*self.snapshot).clone();
        next.stored = Stored::Yes;
        match end {
            WriteEnd::Written { bytes, snapshot } => {
                self.known = Known::Bytes(bytes);
                next = snapshot;
            }
            WriteEnd::Nothing => {}
            WriteEnd::ChangedOnDisk => {
                next.changed_on_disk = true;
                next.stored = Stored::No(WriteRefusal::ChangedOnDisk);
            }
            WriteEnd::Patch(error) => next.stored = Stored::No(WriteRefusal::Patch(error)),
            WriteEnd::TooLarge { size, limit } => {
                next.stored = Stored::No(WriteRefusal::TooLarge { size, limit })
            }
            WriteEnd::Io(failure) => {
                next.stored = Stored::No(WriteRefusal::Io(failure.failure.clone()));
                self.write_failure = Some(failure);
            }
        }
        self.snapshot = Arc::new(next);
        cx.emit(KeymapEvent::Changed(Arc::clone(&self.snapshot)));
        self.read_again(cx);
    }
}

/// Why one edit is refused, before the place of the edit is known.
enum EditRefusal {
    NoSuchRow,
    RowChanged,
    Refused(RowReason),
}

impl EditRefusal {
    fn at(self, edit: usize) -> KeymapWriteError {
        match self {
            EditRefusal::NoSuchRow => KeymapWriteError::NoSuchRow { edit },
            EditRefusal::RowChanged => KeymapWriteError::RowChanged { edit },
            EditRefusal::Refused(reason) => KeymapWriteError::Refused { edit, reason },
        }
    }
}

/// The row of `user` that `id` names, when it is there with that content.
fn row_of<'u>(user: Option<&'u UserKeymap>, id: &RowId) -> Option<&'u Row> {
    user?
        .rows
        .iter()
        .find(|row| row.kind == id.row.kind && row.index == id.row.index)
        .filter(|row| id.matches(row))
}

/// The action and the context a `bind` row names, as the judgment reads them; the reason when
/// the row names none it can read.
pub fn row_action(row: &Row) -> Result<(ActionId, Option<KeyContext>), RowReason> {
    let action = match row.action.as_ref() {
        None => return Err(RowReason::ActionMissing),
        Some(field) => match field.text.as_deref() {
            None => return Err(RowReason::ValueType { field: "action" }),
            Some(text) => ActionId::new(text).ok_or(RowReason::UnknownAction)?,
        },
    };
    let context = match row.context.as_ref() {
        None => None,
        Some(field) => match field.text.as_deref() {
            None => return Err(RowReason::ValueType { field: "context" }),
            Some(name) => Some(KeyContext::from_name(name).ok_or(RowReason::UnknownContext)?),
        },
    };
    Ok((action, context))
}

/// Judges one edit against the snapshot (`hbs_workspace.md` KEY-C 7).
fn judge_edit(
    catalog: &Catalog,
    table: &EffectiveTable,
    user: Option<&UserKeymap>,
    edit: &KeymapEdit,
) -> Result<(), EditRefusal> {
    let candidate =
        |keys: &KeySequence, action: &ActionId, context: Option<KeyContext>| match check_candidate(
            catalog, table, keys, action, context,
        ) {
            Candidate::Refused(reason) => Err(EditRefusal::Refused(reason)),
            Candidate::Accepted(_) => Ok(()),
        };
    match edit {
        KeymapEdit::Bind {
            keys,
            action,
            context,
        } => candidate(keys, action, *context),
        KeymapEdit::Unbind { .. } => {
            // The row judged as the file's only row: its outcome is the judgment of
            // `hbs_keymap.md` 8.1; an `unbind` that removes nothing is refused too.
            let alone = edited_rows(None, std::slice::from_ref(edit))
                .map_err(|_| EditRefusal::NoSuchRow)?;
            match effective(catalog, Some(&alone)).rows() {
                [RowOutcome::Applied(_)] => Ok(()),
                [RowOutcome::NotApplied { reason, .. } | RowOutcome::NoEffect { reason, .. }] => {
                    Err(EditRefusal::Refused(reason.clone()))
                }
                _ => Err(EditRefusal::NoSuchRow),
            }
        }
        KeymapEdit::RemoveRow(id) => row_of(user, id).map(|_| ()).ok_or(EditRefusal::RowChanged),
        KeymapEdit::SetRowKey { row, keys } => {
            let row = row_of(user, row).ok_or(EditRefusal::RowChanged)?;
            if row.kind != RowKind::Bind {
                return Err(EditRefusal::NoSuchRow);
            }
            let (action, context) = row_action(row).map_err(EditRefusal::Refused)?;
            candidate(keys, &action, context)
        }
        KeymapEdit::ResetAction(_) | KeymapEdit::ResetAll => Ok(()),
    }
}

/// A row field written as a TOML string of `text`, as the decoder gives it; the rows of
/// [`edited_rows`] have no bytes, so it has no place.
fn written(text: &str) -> RawField {
    RawField {
        raw: format!("\"{text}\""),
        text: Some(text.to_owned()),
        range: ByteRange { start: 0, end: 0 },
    }
}

/// The rows of `user` (`None`: no file, no rows) after `edits`, as the file would decode once
/// [`Keymap::write`] wrote them: a new key in place, the rows removed, the new rows at the end of
/// their arrays (`UserKeymap::rows` holds the `bind` rows first). Pure: no bytes. The key editor
/// previews a recorded key with it, and an `unbind` is judged on it (`hbs_keymap.md` 9.5). An
/// edit naming a row that is not there with its content is `RowChanged`; a `SetRowKey` of an
/// `unbind` row is `NoSuchRow`.
pub fn edited_rows(
    user: Option<&UserKeymap>,
    edits: &[KeymapEdit],
) -> Result<UserKeymap, KeymapWriteError> {
    let mut rows: Vec<Row> = user.map(|user| user.rows.clone()).unwrap_or_default();
    let unknown = user.map(|user| user.unknown.clone()).unwrap_or_default();
    let mut gone: BTreeSet<(RowKind, usize)> = BTreeSet::new();
    let mut added: Vec<Row> = Vec::new();
    for (at, edit) in edits.iter().enumerate() {
        match edit {
            KeymapEdit::Bind {
                keys,
                action,
                context,
            }
            | KeymapEdit::Unbind {
                keys,
                action,
                context,
            } => added.push(Row {
                kind: if matches!(edit, KeymapEdit::Bind { .. }) {
                    RowKind::Bind
                } else {
                    RowKind::Unbind
                },
                index: 0,
                range: ByteRange { start: 0, end: 0 },
                key: Some(written(&keys.canonical())),
                action: Some(written(action.as_str())),
                context: context.map(|context| written(context.name())),
                unknown: Vec::new(),
            }),
            KeymapEdit::RemoveRow(id) => {
                if !rows.iter().any(|row| id.matches(row)) {
                    return Err(KeymapWriteError::RowChanged { edit: at });
                }
                gone.insert((id.row.kind, id.row.index));
            }
            KeymapEdit::SetRowKey { row: id, keys } => {
                let Some(found) = rows.iter_mut().find(|r| id.matches(r)) else {
                    return Err(KeymapWriteError::RowChanged { edit: at });
                };
                if found.kind != RowKind::Bind {
                    return Err(KeymapWriteError::NoSuchRow { edit: at });
                }
                found.key = Some(written(&keys.canonical()));
            }
            KeymapEdit::ResetAction(action) => gone.extend(
                rows.iter()
                    .filter(|row| {
                        row.action.as_ref().and_then(|f| f.text.as_deref()) == Some(action.as_str())
                    })
                    .map(|row| (row.kind, row.index)),
            ),
            KeymapEdit::ResetAll => gone.extend(rows.iter().map(|row| (row.kind, row.index))),
        }
    }
    rows.retain(|row| !gone.contains(&(row.kind, row.index)));
    rows.extend(added);
    // The places the decoder gives: file order within each array, the `bind` rows first.
    rows.sort_by_key(|row| row.kind != RowKind::Bind);
    let (mut binds, mut unbinds) = (0, 0);
    for row in &mut rows {
        let count = match row.kind {
            RowKind::Bind => &mut binds,
            RowKind::Unbind => &mut unbinds,
        };
        row.index = *count;
        *count += 1;
    }
    Ok(UserKeymap { rows, unknown })
}

/// One write, owned so that it can move to the background executor.
struct WriteJob {
    target: PathBuf,
    prepared: Result<hbs_files::SaveTarget, hbs_files::SaveFailure>,
    known: Known,
    edits: Vec<KeymapEdit>,
    catalog: Arc<Catalog>,
}

/// How a write ended.
enum WriteEnd {
    /// The file holds `bytes` now; `snapshot` is theirs.
    Written {
        bytes: Arc<[u8]>,
        snapshot: KeymapSnapshot,
    },
    /// The edits change no byte (a reset of an action without rows): nothing written.
    Nothing,
    /// The compare found a file that is not the one the model knows; nothing written.
    ChangedOnDisk,
    /// A row patch refused the edit (`hbs_files.md` 42: a row with a part under a later header
    /// is `NotATable`); nothing written.
    Patch(PatchError),
    /// The file after the edits would be larger than `KEYMAP_MAX_BYTES`: its user layer would not
    /// be applied (judgment J159); nothing written.
    TooLarge { size: u64, limit: u64 },
    /// A file operation failed; the file is as it was.
    Io(SettingsWriteFailure),
}

/// One write of the key file: compare the file with the known bytes, patch the rows, make the
/// app folder when it is not there, and save with the temporary-file and replace steps.
fn write_keymap(job: WriteJob) -> WriteEnd {
    let known = match &job.known {
        Known::NoFile => None,
        Known::Bytes(bytes) => Some(&**bytes),
        // `write` refuses before the first read and over a file that cannot be used.
        Known::Unusable => return WriteEnd::ChangedOnDisk,
    };
    let bytes = match disk::compare(&job.target, known) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return WriteEnd::ChangedOnDisk,
        Err(failure) => {
            return WriteEnd::Io(SettingsWriteFailure {
                step: SaveStep::Compare,
                failure,
                leftover: None,
            });
        }
    };
    let after = match edit_bytes(&bytes, known.is_none(), &job.edits) {
        Ok(Some(after)) => after,
        Ok(None) => return WriteEnd::Nothing,
        Err(error) => return WriteEnd::Patch(error),
    };
    let size = after.len() as u64;
    if size > KEYMAP_MAX_BYTES {
        return WriteEnd::TooLarge {
            size,
            limit: KEYMAP_MAX_BYTES,
        };
    }
    let baseline = match known {
        Some(bytes) => hbs_files::SaveBaseline::Unchanged {
            bytes,
            missing: hbs_files::MissingFile::Refuse,
        },
        None => hbs_files::SaveBaseline::Absent,
    };
    match disk::save_app_file(job.prepared, &after, baseline) {
        Ok(()) => WriteEnd::Written {
            snapshot: snapshot_of(&after, &job.catalog),
            bytes: after.into(),
        },
        Err(hbs_files::SaveFailure::ChangedOnDisk { .. }) => WriteEnd::ChangedOnDisk,
        Err(hbs_files::SaveFailure::Step {
            step,
            failure,
            leftover,
        }) => WriteEnd::Io(SettingsWriteFailure {
            step,
            failure: failure.into(),
            leftover: leftover.map(Into::into),
        }),
    }
}

/// `patch` applied to `bytes`, the tree parsed from them first.
fn patched(
    bytes: &mut Vec<u8>,
    patch: impl FnOnce(&[u8], &hbs_schema::Tree) -> Result<hbs_text::Patch, PatchError>,
) -> Result<(), PatchError> {
    let tree = parse_toml(bytes).map_err(|_| PatchError::StaleTree)?;
    let patch = patch(bytes, &tree)?;
    bytes.splice(patch.range.start..patch.range.end, patch.text.bytes());
    Ok(())
}

/// The bytes of the key file `bytes` after `edits` (`absent`: there was no file), or `None`
/// when no byte changes. The new keys first (value patches keep every place), then the removed
/// rows from the last place of each array (the other places stay), then the new rows at the end
/// of their arrays; a missing file starts with `version = 1` (`hbs_files.md` 42, 「첫 쓰기」).
fn edit_bytes(
    bytes: &[u8],
    absent: bool,
    edits: &[KeymapEdit],
) -> Result<Option<Vec<u8>>, PatchError> {
    let user = if absent {
        None
    } else {
        // The known bytes are those of a key file the model read or wrote.
        Some(keymap_from_bytes(bytes).map_err(|_| PatchError::StaleTree)?)
    };
    let rows = user
        .as_ref()
        .map(|user| user.rows.as_slice())
        .unwrap_or_default();
    let mut sets: Vec<(RowRef, String)> = Vec::new();
    let mut gone: BTreeSet<(RowKind, std::cmp::Reverse<usize>)> = BTreeSet::new();
    let mut appends: Vec<(RowKind, Vec<(String, TomlScalar)>)> = Vec::new();
    for edit in edits {
        match edit {
            KeymapEdit::Bind {
                keys,
                action,
                context,
            }
            | KeymapEdit::Unbind {
                keys,
                action,
                context,
            } => {
                let kind = if matches!(edit, KeymapEdit::Bind { .. }) {
                    RowKind::Bind
                } else {
                    RowKind::Unbind
                };
                let mut entries = vec![
                    ("key".to_owned(), TomlScalar::Text(keys.canonical())),
                    (
                        "action".to_owned(),
                        TomlScalar::Text(action.as_str().to_owned()),
                    ),
                ];
                if let Some(context) = context {
                    entries.push((
                        "context".to_owned(),
                        TomlScalar::Text(context.name().into()),
                    ));
                }
                appends.push((kind, entries));
            }
            KeymapEdit::RemoveRow(id) => {
                gone.insert((id.row.kind, std::cmp::Reverse(id.row.index)));
            }
            KeymapEdit::SetRowKey { row, keys } => sets.push((row.row, keys.canonical())),
            KeymapEdit::ResetAction(action) => gone.extend(
                rows.iter()
                    .filter(|row| {
                        row.action.as_ref().and_then(|f| f.text.as_deref()) == Some(action.as_str())
                    })
                    .map(|row| (row.kind, std::cmp::Reverse(row.index))),
            ),
            KeymapEdit::ResetAll => gone.extend(
                rows.iter()
                    .map(|row| (row.kind, std::cmp::Reverse(row.index))),
            ),
        }
    }
    let mut after = bytes.to_vec();
    for (row, keys) in sets {
        let value = TomlScalar::Text(keys);
        patched(&mut after, |source, tree| {
            patch_set_row_value(source, tree, row.kind.as_str(), row.index, "key", &value)
        })?;
    }
    for (kind, std::cmp::Reverse(index)) in gone {
        patched(&mut after, |source, tree| {
            patch_remove_row(source, tree, kind.as_str(), index)
        })?;
    }
    if absent && !appends.is_empty() {
        patched(&mut after, |source, tree| {
            patch_insert_key(
                source,
                tree,
                &[],
                "version",
                &TomlScalar::Integer(KEYMAP_VERSION),
            )
        })?;
    }
    for (kind, entries) in appends {
        patched(&mut after, |source, tree| {
            patch_append_row(source, tree, kind.as_str(), &entries)
        })?;
    }
    Ok((after != bytes).then_some(after))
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

/// The snapshot of a key file of `file` state with no applied user layer.
fn base(catalog: &Catalog, file: KeymapFile) -> KeymapSnapshot {
    KeymapSnapshot {
        file,
        user: None,
        table: Arc::new(effective(catalog, None)),
        stored: Stored::Yes,
        changed_on_disk: false,
    }
}

/// The snapshot of the key file's `bytes` read or written now.
fn snapshot_of(bytes: &[u8], catalog: &Catalog) -> KeymapSnapshot {
    match keymap_from_bytes(bytes) {
        Ok(user) => {
            let table = Arc::new(effective(catalog, Some(&user)));
            KeymapSnapshot {
                file: KeymapFile::Read,
                user: Some(Arc::new(user)),
                table,
                stored: Stored::Yes,
                changed_on_disk: false,
            }
        }
        Err(KeymapBytesError::Broken(broken)) => base(catalog, KeymapFile::Broken(broken)),
        Err(KeymapBytesError::Refused(error)) => base(catalog, KeymapFile::Refused(error)),
    }
}

/// Reads the key file at `path` and builds its snapshot over `catalog` (on the background
/// executor), with what a later write compares the file with. The size is checked before a byte
/// is read, and the read takes at most one byte more than the limit.
fn read_keymap(path: &Path, catalog: &Catalog) -> (KeymapSnapshot, Known) {
    let unusable = |file: KeymapFile| (base(catalog, file), Known::Unusable);
    let unreadable = |error: &std::io::Error| unusable(KeymapFile::Unreadable(io_failure(error)));
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return (base(catalog, KeymapFile::Missing), Known::NoFile);
        }
        Err(error) => return unreadable(&error),
    };
    let limit = KEYMAP_MAX_BYTES;
    let size = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => return unreadable(&error),
    };
    if size > limit {
        return unusable(KeymapFile::TooLarge { size, limit });
    }
    let mut bytes = Vec::new();
    if let Err(error) = (&mut file).take(limit + 1).read_to_end(&mut bytes) {
        return unreadable(&error);
    }
    let read = bytes.len() as u64;
    if read > limit {
        // The file grew while it was read; its size now is at least what was read.
        return match file.metadata() {
            Ok(metadata) => unusable(KeymapFile::TooLarge {
                size: metadata.len().max(read),
                limit,
            }),
            Err(error) => unreadable(&error),
        };
    }
    let snapshot = snapshot_of(&bytes, catalog);
    let known = if snapshot.file == KeymapFile::Read {
        Known::Bytes(bytes.into())
    } else {
        Known::Unusable
    };
    (snapshot, known)
}
