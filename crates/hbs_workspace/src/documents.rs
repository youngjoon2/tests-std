//! The entity that holds the open documents.

use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter};
use hbs_text::{ByteRange, EditError, EditOutcome, Patch, Revision, TextBuffer, TextDocument};

use crate::disk;
use crate::span::{edit_span, smallest_span};
use crate::{
    ChangeCause, ChangeSpan, CloseError, CreateError, CreateFailure, CreateRequest, DiskVersion,
    DocumentChange, DocumentEvent, DocumentId, DocumentSnapshot, EditFailure, EditMerge, OpenError,
    OpenRequest, ReloadError, SaveError, SaveMode,
};
use hbs_files::SelectedBaseline as Baseline;

/// The largest file `Documents::open` opens, in bytes (GD-15, ER-6). One edit costs time in
/// proportion to the size of the document; this bound keeps that cost small.
pub const DOCUMENT_MAX_BYTES: u64 = hbs_files::TEXT_INPUT_BYTES_MAX;

/// The longest line content, in bytes, of a file that is opened (GD-21, ER-6; ADR 0029). The
/// time to lay out a line grows with its length, so a longer line breaks the frame target R2;
/// a file with one is not opened (`OpenError::LineTooLong`). The content is the line without
/// its line break and, on line 1, without the byte order mark (`hbs_text::Line::content`).
/// Contract 27 row a2 (`hbs_workspace.md` 27.18).
pub const LINE_MAX_BYTES: u64 = hbs_files::TEXT_INPUT_LINE_MAX as u64;

/// The raw value of the first document id a service hands out. The fixture snapshot that no
/// service holds has the raw value 1; starting above it keeps that id from ever naming an open
/// document.
const FIRST_DOCUMENT: u64 = 2;

/// The open documents of one workspace, as a gpui entity (RS-1).
pub struct Documents {
    live_breakpoints: Option<Arc<crate::RunBreakpoints>>,
    /// The canonical root of the open folder whose breakpoints this service keeps (package
    /// UXR-W3M): a document whose file is below it keeps its breakpoints when it closes.
    pub(crate) breakpoint_root: Option<Arc<Path>>,
    /// The kept breakpoints of the files below `breakpoint_root`, by canonical file: all of a
    /// file that is not open, and of an open one those that did not reattach when it opened.
    pub(crate) kept: BTreeMap<PathBuf, Vec<crate::KeptBreakpoint>>,
    /// Rises with every change of `kept`.
    pub(crate) kept_version: u64,
    live_step: Option<Arc<hbs_schema::StepRef>>,
    /// The open documents, in the order of their first `Opened` or `Created` event.
    entries: Vec<Entry>,
    /// The raw value of the next document id; ids are never reused.
    next_document: u64,
    /// The raw value of the next open request number; numbers are never reused.
    next_request: u64,
    /// The raw value of the next create request number; numbers are never reused.
    next_create: u64,
    /// The DUT profiles and bench files are read-only: no edit, move, undo, redo or save of
    /// one (`set_safety_locked`, FR-UXA-2).
    safety_locked: bool,
}

/// One open document.
struct Entry {
    debug_scope: hbs_plan::Selection,
    breakpoints: Arc<hbs_debug::Breakpoints>,
    /// The line number and text each `Lost` entry of `breakpoints` had when a reload lost it, so
    /// that it is kept with them when the document closes (package UXR-W3M).
    lost_places: HashMap<hbs_text::LineId, crate::KeptBreakpoint>,
    /// What `snapshot` hands out; replaced, never changed, when the document changes.
    snapshot: Arc<DocumentSnapshot>,
    buffer: TextBuffer,
    /// The canonical path of the file: what one-document-per-file compares, and where a save
    /// writes and a reload reads. For a created document whose file does not exist yet, the
    /// canonical folder with the file name.
    file: PathBuf,
    /// The text whose bytes the service last read from or wrote to the file. `dirty` compares
    /// with it, and a save compares the file with it. `None` for a created document before its
    /// first save: no byte of that file was read or written (`hbs_workspace.md` 27.3 item 1).
    known: Option<Arc<TextDocument>>,
    /// The newest history step is an edit of this document and no undo, redo, reload or save
    /// start came after it, so `EditMerge::WithPrevious` joins it (GD-11).
    joinable: bool,
    /// How many saves of this document wrote the file. A reload whose read may have come
    /// before one of them reads again (see `Documents::finish_reload`).
    writes: u64,
    /// Reloads whose read ended while a save of this document ran; they read again when that
    /// save has ended.
    reloads_waiting: usize,
}

/// The direction of a history step.
#[derive(Clone, Copy)]
enum Step {
    Undo,
    Redo,
}

impl EventEmitter<DocumentEvent> for Documents {}
impl EventEmitter<crate::LiveLineChanged> for Documents {}
impl EventEmitter<crate::BreakpointChange> for Documents {}
impl EventEmitter<crate::KeptBreakpointsChanged> for Documents {}

impl Documents {
    /// A service with no open document.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Documents {
            live_breakpoints: None,
            breakpoint_root: None,
            kept: BTreeMap::new(),
            kept_version: 0,
            live_step: None,
            entries: Vec::new(),
            next_document: FIRST_DOCUMENT,
            next_request: 1,
            next_create: 1,
            safety_locked: false,
        }
    }

    /// Makes the DUT profiles and bench files read-only (`locked`) or writable again (design
    /// 10 "DUT 프로필 쪽": while the bench is armed the safety fields are read-only and the
    /// safety rule wins; FR-UXA-2). While locked, `edit`, `move_lines`, `undo` and `redo` of a
    /// document of kind `DutProfile`, `Bench` or `BenchLocal` (a bench's local layer, ADR 0057:
    /// its address and identity clues are the bench's, package LB-G) answer
    /// `EditFailure::SafetyLocked` and `save` answers `SaveError::SafetyLocked`; nothing changes. A reload is not refused: it makes
    /// the document the bytes on disk and writes nothing. The caller (the assembly) sets it
    /// from the bench state; this service knows no bench.
    pub fn set_safety_locked(&mut self, locked: bool) {
        self.safety_locked = locked;
    }

    /// Whether the DUT profiles and bench files are read-only (`set_safety_locked`).
    pub fn safety_locked(&self) -> bool {
        self.safety_locked
    }

    /// Why the document at `index` takes no edit, or `Ok`: a CSV test is read-only, and a DUT
    /// profile or bench file while the safety fields are locked.
    fn check_writable(&self, index: usize) -> Result<(), EditFailure> {
        match hbs_files::kind_of(&self.entries[index].snapshot.path) {
            hbs_files::FileKind::TestCsv => Err(EditFailure::ReadOnlyCsv),
            hbs_files::FileKind::DutProfile
            | hbs_files::FileKind::Bench
            | hbs_files::FileKind::BenchLocal
                if self.safety_locked =>
            {
                Err(EditFailure::SafetyLocked)
            }
            _ => Ok(()),
        }
    }

    /// The ids of the open documents, in opening order.
    pub fn ids(&self) -> Vec<DocumentId> {
        self.entries.iter().map(|entry| entry.snapshot.id).collect()
    }

    /// The current snapshot of an open document; `None` when no open document has this id.
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentSnapshot>> {
        self.index(id)
            .map(|index| Arc::clone(&self.entries[index].snapshot))
    }

    /// The breakpoints the engine accepted for the current debug run (`None` when it holds
    /// none), and emits `LiveLineChanged`. A document shows them only while they are its marks
    /// at its saved revision ([`Documents::live_breakpoints`]).
    pub fn set_live_breakpoints(
        &mut self,
        accepted: Option<Arc<crate::RunBreakpoints>>,
        cx: &mut Context<Self>,
    ) {
        self.live_breakpoints = accepted;
        cx.emit(crate::LiveLineChanged);
    }
    /// Outer None means this file is outside the debug run. Inner None means the
    /// current marks or source revision have yet to be acknowledged by the engine.
    pub fn live_breakpoints(
        &self,
        id: DocumentId,
    ) -> Option<Option<Arc<crate::SourceBreakpoints>>> {
        let run = self.live_breakpoints.as_ref()?;
        if !run.basis.participates(self, id) {
            return None;
        }
        let i = self.index(id)?;
        let doc = &self.entries[i];
        Some(
            run.sources
                .get(&id)
                .filter(|r| {
                    r.revision == doc.snapshot.revision
                        && !doc.snapshot.dirty
                        && Arc::ptr_eq(&r.entries, &doc.breakpoints)
                })
                .cloned(),
        )
    }
    pub fn live_step(&self) -> Option<Arc<hbs_schema::StepRef>> {
        self.live_step.clone()
    }
    /// The active engine position (`None` when there is none), and emits `LiveLineChanged` when
    /// it changes. The position names its input file by digest: a different file with the same
    /// line number does not acquire an execution marker.
    pub fn set_live_step(&mut self, step: Option<&hbs_schema::StepRef>, cx: &mut Context<Self>) {
        if self.live_step.as_deref() != step {
            self.live_step = step.cloned().map(Arc::new);
            cx.emit(crate::LiveLineChanged);
        }
    }
    pub fn debug_scope(&self, id: DocumentId) -> Option<&hbs_plan::Selection> {
        Some(&self.entries.get(self.index(id)?)?.debug_scope)
    }
    pub fn select_debug_scope(
        &mut self,
        id: DocumentId,
        scope: hbs_plan::Selection,
        cx: &mut Context<Self>,
    ) {
        if let Some(i) = self.index(id)
            && self.entries[i].debug_scope != scope
        {
            self.entries[i].debug_scope = scope;
            cx.emit(crate::BreakpointChange {
                document: id,
                revision: self.entries[i].snapshot.revision,
            });
        }
    }
    pub fn breakpoints(&self, id: DocumentId) -> Option<Arc<hbs_debug::Breakpoints>> {
        Some(self.entries.get(self.index(id)?)?.breakpoints.clone())
    }
    /// Row zero is the first physical row of the supplied revision. Changing
    /// the breakpoint set makes no edit, undo step or dirty bit.
    pub fn toggle_breakpoint(
        &mut self,
        id: DocumentId,
        base: Revision,
        row: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::BreakpointError> {
        let i = self
            .index(id)
            .ok_or(crate::BreakpointError::UnknownDocument)?;
        let entry = &mut self.entries[i];
        if hbs_files::kind_of(&entry.snapshot.path) != hbs_files::FileKind::Test {
            return Err(crate::BreakpointError::NotTest);
        }
        if entry.snapshot.revision != base {
            return Err(crate::BreakpointError::Stale);
        }
        let line = entry
            .snapshot
            .text
            .lines()
            .get(row)
            .ok_or(crate::BreakpointError::NoLine)?
            .id;
        let set = Arc::make_mut(&mut entry.breakpoints);
        if !set.clear(line) {
            if set.entries().len() >= 4096 {
                return Err(crate::BreakpointError::Limit);
            }
            set.set(line);
        }
        cx.emit(crate::BreakpointChange {
            document: id,
            revision: base,
        });
        Ok(())
    }
    pub fn remove_breakpoint(
        &mut self,
        id: DocumentId,
        expected: &Arc<hbs_debug::Breakpoints>,
        at: usize,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::BreakpointError> {
        let i = self
            .index(id)
            .ok_or(crate::BreakpointError::UnknownDocument)?;
        let entry = &mut self.entries[i];
        if !Arc::ptr_eq(expected, &entry.breakpoints) {
            return Err(crate::BreakpointError::Stale);
        }
        if at >= expected.entries().len() {
            return Err(crate::BreakpointError::NoLine);
        }
        Arc::make_mut(&mut entry.breakpoints).remove(at);
        cx.emit(crate::BreakpointChange {
            document: id,
            revision: entry.snapshot.revision,
        });
        Ok(())
    }
    /// The exact text this service last read or saved; absent for a never-saved document.
    pub fn saved_text(&self, id: DocumentId) -> Option<Arc<TextDocument>> {
        self.entries.get(self.index(id)?)?.known.clone()
    }

    /// Compares the file of each open document `ids` names (all open documents when `None`)
    /// with the bytes this service last read from or wrote to it, on the background executor
    /// (package UXR-WORK, `ux.md` 4.7 「창이 활성이 될 때」). Nothing changes: no document is
    /// read again, no event is sent. A created document before its first save has no file to
    /// compare and is left out, as is an id no document has. The task answers each compared
    /// document with its path as the snapshot names it and what the disk holds. A file larger
    /// than the open limit is not read: it is `Changed` without a version, as a file that
    /// cannot be opened again.
    pub fn compare_with_disk(
        &self,
        ids: Option<&[DocumentId]>,
        cx: &mut Context<Self>,
    ) -> gpui::Task<Vec<(DocumentId, Arc<Path>, DiskComparison)>> {
        let inputs: Vec<(DocumentId, Arc<Path>, PathBuf, Arc<TextDocument>)> = self
            .entries
            .iter()
            .filter(|entry| ids.is_none_or(|ids| ids.contains(&entry.snapshot.id)))
            .filter_map(|entry| {
                let known = entry.known.clone()?;
                Some((
                    entry.snapshot.id,
                    Arc::clone(&entry.snapshot.path),
                    entry.file.clone(),
                    known,
                ))
            })
            .collect();
        cx.background_spawn(async move {
            inputs
                .into_iter()
                .map(|(id, shown, file, known)| (id, shown, compare_file(&file, &known)))
                .collect()
        })
    }

    /// Starts reading the file at `path` on the background executor. Exactly one
    /// `DocumentEvent::Opened` or `DocumentEvent::OpenFailed` with the returned number
    /// follows on the foreground.
    ///
    /// The path is first made canonical on the background executor. When a document of that
    /// file is open, the request answers with it and the file is not read again. Otherwise the
    /// file is read and parsed on the background executor. Two requests for one file that are
    /// both reading when neither is open yet both read it; the one that ends second answers
    /// with the document the first one opened.
    pub fn open(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<OpenRequest, OpenError> {
        self.open_selected(path, None, cx)
    }

    pub fn open_selected(
        &mut self,
        path: &Path,
        selected: Option<Arc<hbs_files::HeldPath>>,
        cx: &mut Context<Self>,
    ) -> Result<OpenRequest, OpenError> {
        if !path.is_absolute() {
            return Err(OpenError::NotAbsolute);
        }
        let request = OpenRequest::from_raw(self.next_request);
        self.next_request += 1;
        let given: Arc<Path> = Arc::from(path);
        let resolving = cx.background_spawn({
            let path = given.to_path_buf();
            let selected = selected.clone();
            async move {
                match selected {
                    Some(held) => Ok(held.path().to_owned()),
                    None => disk::resolve(&path),
                }
            }
        });
        // Each `update` answers `None` when the service was released before the work ended:
        // nobody is left to tell, so the request stops there.
        cx.spawn(async move |this, cx| -> Option<()> {
            let file = match resolving.await {
                Ok(file) => file,
                Err(error) => {
                    return this
                        .update(cx, |documents, cx| {
                            documents.fail_open(request, given, error, cx);
                        })
                        .ok();
                }
            };
            let answered = this
                .update(cx, |documents, cx| {
                    documents.answer_if_open(request, &file, cx)
                })
                .ok()?;
            if answered {
                return Some(());
            }
            let reading = cx.background_spawn({
                let file = file.clone();
                async move {
                    match selected {
                        Some(held) => held
                            .reader()
                            .map_err(|e| OpenError::Io(disk::io_failure(&e)))
                            .and_then(|file| disk::read_document_file(&file)),
                        None => disk::read_document(&file),
                    }
                }
            });
            let read = reading.await;
            this.update(cx, |documents, cx| {
                documents.finish_open(request, given, file, read, cx);
            })
            .ok()
        })
        .detach();
        Ok(request)
    }

    /// Applies the patches, all made for revision `base` of the document, as one change.
    pub fn edit(
        &mut self,
        id: DocumentId,
        base: Revision,
        patches: &[Patch],
        merge: EditMerge,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        let index = self.index(id).ok_or(EditFailure::UnknownDocument)?;
        self.check_writable(index)?;
        let entry = &mut self.entries[index];
        let current = entry.snapshot.revision;
        let before = entry.buffer.snapshot();
        let outcome = if merge == EditMerge::WithPrevious && entry.joinable {
            if base != current {
                return Err(EditFailure::StaleBase { base, current });
            }
            entry
                .buffer
                .apply_merged(patches)
                .map_err(EditFailure::Text)?
        } else {
            entry.buffer.apply_at(base, patches).map_err(|e| match e {
                hbs_text::ReviewedEditError::Stale { expected, current } => {
                    EditFailure::StaleBase {
                        base: expected,
                        current,
                    }
                }
                hbs_text::ReviewedEditError::Patch(cause) => EditFailure::Text(cause),
            })?
        };
        let Some((first, rest)) = patches.split_first().filter(|_| outcome.changed) else {
            return Ok(entry.snapshot.clone());
        };
        let after = entry.buffer.snapshot();
        let span = edit_span(first, rest, before.as_bytes().len(), after.as_bytes().len());
        entry.joinable = true;
        let snapshot = entry.record_change(current, ChangeCause::Edit, span);
        cx.emit(DocumentEvent::Changed {
            id,
            snapshot: Arc::clone(&snapshot),
        });
        Ok(snapshot)
    }

    /// Moves the lines at `lines` (indices from 0 into `TextDocument::lines` of revision
    /// `base`) by `by` places as one history step, keeping their line ids: contract 13's move
    /// (`hbs_text.md` 4.8) passed on with the kit's numbers (`hbs_ui::LineMove`). Refusals and
    /// events are those of `edit` (`hbs_workspace.md` 27.17).
    ///
    /// In order: no such document is `UnknownDocument`, another revision `StaleBase`, a move
    /// the buffer refuses `Text` (`InvalidLines`, `Exhausted`); a refused call changes nothing.
    /// A call that moves nothing (`hbs_text.md` 4.8 item 2) answers the current snapshot and
    /// emits nothing. A move is a new history step of cause `ChangeCause::Edit` that a later
    /// `WithPrevious` edit does not join, and emits `Changed` once, also when the bytes stay
    /// the same and only the ids change places (27.17 item 5). Its span is the range of the one
    /// patch of `hbs_text.md` 4.8 item 5, whose old and new ranges are equal.
    pub fn move_lines(
        &mut self,
        id: DocumentId,
        base: Revision,
        lines: Range<u32>,
        by: i32,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        let index = self.index(id).ok_or(EditFailure::UnknownDocument)?;
        self.check_writable(index)?;
        let entry = &mut self.entries[index];
        let current = entry.snapshot.revision;
        if base != current {
            return Err(EditFailure::StaleBase { base, current });
        }
        // The kit's `u32` rows and `i32` steps widen to `usize` and `isize` without loss on
        // every target this crate builds for (27.17 item 1).
        let rows = lines.start as usize..lines.end as usize;
        let by = by as isize;
        let before = entry.buffer.snapshot();
        if !changed(entry.buffer.move_lines(rows.clone(), by))? {
            return Ok(Arc::clone(&entry.snapshot));
        }
        let span = moved_span(&before, rows, by);
        entry.joinable = false;
        let snapshot = entry.record_change(current, ChangeCause::Edit, span);
        cx.emit(DocumentEvent::Changed {
            id,
            snapshot: Arc::clone(&snapshot),
        });
        Ok(snapshot)
    }

    /// Goes back one history step.
    pub fn undo(
        &mut self,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        self.step(id, Step::Undo, cx)
    }

    /// Goes forward one history step.
    pub fn redo(
        &mut self,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        self.step(id, Step::Redo, cx)
    }

    /// Starts writing the current bytes to the file on the background executor and returns
    /// the revision being written. Exactly one `DocumentEvent::Saved` or
    /// `DocumentEvent::SaveFailed` follows on the foreground. It is `save_with` with
    /// `SaveMode::IfUnchanged`.
    pub fn save(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Revision, SaveError> {
        self.save_with(id, SaveMode::IfUnchanged, cx)
    }

    /// Starts a save as `save` does, with `mode` saying which file on disk it may replace
    /// (contract 27; `hbs_workspace.md` 27.3 item 2, OD-13): `IfUnchanged` only the bytes this
    /// service last read or wrote (or no file), `Overwrite { seen }` only the version `seen`.
    /// Any other file is `ChangedOnDisk` with the version found, and nothing is written.
    pub fn save_with(
        &mut self,
        id: DocumentId,
        mode: SaveMode,
        cx: &mut Context<Self>,
    ) -> Result<Revision, SaveError> {
        self.save_selected(id, mode, None, cx)
    }

    pub fn save_selected(
        &mut self,
        id: DocumentId,
        mode: SaveMode,
        selected: Option<Arc<hbs_files::HeldPath>>,
        cx: &mut Context<Self>,
    ) -> Result<Revision, SaveError> {
        let index = self.index(id).ok_or(SaveError::UnknownDocument)?;
        match self.check_writable(index) {
            Err(EditFailure::ReadOnlyCsv) => return Err(SaveError::ReadOnlyCsv),
            Err(_) => return Err(SaveError::SafetyLocked),
            Ok(()) => {}
        }
        if self.entries[index].snapshot.saving.is_some() {
            return Err(SaveError::InProgress);
        }
        // A file that open would refuse is not written (`ux.md` 4.7, FR-UXA-33): the document
        // stays unsaved and the cause is the one an open would show.
        let text = &self.entries[index].snapshot.text;
        let size = text.as_bytes().len() as u64;
        if size > DOCUMENT_MAX_BYTES {
            return Err(SaveError::TooLarge {
                bytes: size,
                limit: DOCUMENT_MAX_BYTES,
            });
        }
        if let Some(OpenError::LineTooLong { line, bytes, limit }) = disk::long_line(text) {
            return Err(SaveError::LineTooLong { line, bytes, limit });
        }
        let path = self.entries[index].file.clone();
        if let Some(held) = &selected
            && held.path() != path.as_path()
        {
            return Err(SaveError::Io {
                step: crate::SaveStep::Compare,
                failure: disk::io_failure(&std::io::Error::from(std::io::ErrorKind::InvalidInput)),
                leftover: None,
            });
        }
        let entry = &mut self.entries[index];
        let revision = entry.snapshot.revision;
        let text = Arc::clone(&entry.snapshot.text);
        let baseline = match mode {
            SaveMode::IfUnchanged => Owned::Known(entry.known.clone()),
            SaveMode::Overwrite { seen } => Owned::Seen(seen),
        };
        entry.joinable = false;
        entry.snapshot = Arc::new(DocumentSnapshot {
            saving: Some(revision),
            save_error: None,
            ..(*entry.snapshot).clone()
        });
        let writing = cx.background_spawn({
            let text = Arc::clone(&text);
            async move {
                match selected {
                    Some(selected) => {
                        hbs_files::save_selected(&selected, text.as_bytes(), baseline.borrow())
                    }
                    None => hbs_files::prepare_save(&path).and_then(|target| {
                        hbs_files::save_file(target, text.as_bytes(), baseline.borrow().into())
                    }),
                }
                .map_err(disk::save_error)
            }
        });
        // `update` answers `None` when the service was released before the write ended:
        // nobody is left to tell.
        cx.spawn(async move |this, cx| -> Option<()> {
            let result = writing.await;
            this.update(cx, |documents, cx| {
                documents.finish_save(id, revision, text, result, cx);
            })
            .ok()
        })
        .detach();
        Ok(revision)
    }

    /// Asks for a new document of empty text bound to `path` (contract 27; `hbs_workspace.md`
    /// 27.3 item 1, OD-12). Refused at once only when the path is not absolute. What needs the
    /// disk (the parent folder, nothing at the path, the canonical path) is checked on the
    /// background executor; then exactly one `DocumentEvent::Created` or
    /// `DocumentEvent::CreateFailed` with the returned number follows on the foreground. A
    /// document of the same file that is open by then answers `CreateFailure::AlreadyOpen`.
    /// Nothing is written: the document is dirty until its first save.
    pub fn create(
        &mut self,
        path: &Path,
        cx: &mut Context<Self>,
    ) -> Result<CreateRequest, CreateError> {
        self.create_selected(path, None, None, cx)
    }

    /// `create` with `text` as the new document's text in place of the empty one (package
    /// FX-AUTH, FR-UXA-58: a new test file starts with the skeleton of one test,
    /// [`crate::new_test_skeleton`]). The document starts with that text: it is no edit and
    /// nothing is undone back to empty. As every created document it is dirty until its first
    /// save, and nothing is written.
    pub fn create_with(
        &mut self,
        path: &Path,
        text: TextDocument,
        cx: &mut Context<Self>,
    ) -> Result<CreateRequest, CreateError> {
        self.create_selected(path, Some(text), None, cx)
    }

    /// Bind the initial text (empty when absent) to the checked destination, if supplied.
    pub fn create_selected(
        &mut self,
        path: &Path,
        text: Option<TextDocument>,
        selected: Option<Arc<hbs_files::HeldPath>>,
        cx: &mut Context<Self>,
    ) -> Result<CreateRequest, CreateError> {
        if !path.is_absolute() {
            return Err(CreateError::NotAbsolute);
        }
        let request = CreateRequest::from_raw(self.next_create);
        self.next_create += 1;
        let given: Arc<Path> = Arc::from(path);
        let checking = cx.background_spawn({
            let path = given.to_path_buf();
            async move {
                match selected {
                    Some(held) if !held.parent_exists() => Err(CreateFailure::ParentMissing),
                    Some(held) => {
                        disk::require_absent(held.path()).map(|()| held.path().to_owned())
                    }
                    None => disk::check_create(&path),
                }
            }
        });
        // `update` answers `None` when the service was released before the check ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let checked = checking.await;
            this.update(cx, |documents, cx| {
                documents.finish_create(
                    request,
                    given,
                    text.unwrap_or_else(empty_document),
                    checked,
                    cx,
                );
            })
            .ok()
        })
        .detach();
        Ok(request)
    }

    /// Reads the file again on the background executor under the rules of `open` (size first,
    /// then UTF-8, then the line length) and makes the buffer those bytes as one history step
    /// with cause `ChangeCause::Reload` (contract 27; `hbs_workspace.md` 27.3 item 4, 27.18,
    /// OD-13). Exactly one `DocumentEvent::Reloaded` or `DocumentEvent::ReloadFailed` ends the
    /// request, unless the document is closed first: `Closed` is its last event. A failure,
    /// also the buffer refusing the bytes (`OpenError::Buffer`, 27.19), changes nothing.
    /// Refused while a save of the document runs.
    pub fn reload(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), ReloadError> {
        let index = self.index(id).ok_or(ReloadError::UnknownDocument)?;
        if self.entries[index].snapshot.saving.is_some() {
            return Err(ReloadError::Saving);
        }
        self.start_reload(index, cx);
        Ok(())
    }

    /// The saves whose `Saved` or `SaveFailed` event has not been emitted yet, over all
    /// documents (contract 27; the quit order of the assembly waits for zero).
    pub fn writes_running(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.snapshot.saving.is_some())
            .count()
    }

    /// Removes the document without asking and without saving.
    pub fn close(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), CloseError> {
        let index = self.index(id).ok_or(CloseError::UnknownDocument)?;
        if self.entries[index].snapshot.saving.is_some() {
            return Err(CloseError::Saving);
        }
        let entry = self.entries.remove(index);
        let kept = self.keep_closing(&entry);
        cx.emit(DocumentEvent::Closed { id });
        if kept {
            cx.emit(crate::KeptBreakpointsChanged);
        }
        Ok(())
    }

    /// The canonical path of the file of an open document (3.2; for a created document whose
    /// file does not exist yet, the canonical folder with the file name). The project service
    /// matches a document to an entry of its folder with it (`hbs_workspace.md` 27.16 item 7).
    pub(crate) fn file(&self, id: DocumentId) -> Option<&Path> {
        self.index(id)
            .map(|index| self.entries[index].file.as_path())
    }

    fn index(&self, id: DocumentId) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| entry.snapshot.id == id)
    }

    fn step(
        &mut self,
        id: DocumentId,
        step: Step,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        let index = self.index(id).ok_or(EditFailure::UnknownDocument)?;
        self.check_writable(index)?;
        let entry = &mut self.entries[index];
        let current = entry.snapshot.revision;
        let before = entry.buffer.snapshot();
        let (outcome, nothing, cause) = match step {
            Step::Undo => (
                entry.buffer.undo(),
                EditFailure::NothingToUndo,
                ChangeCause::Undo,
            ),
            Step::Redo => (
                entry.buffer.redo(),
                EditFailure::NothingToRedo,
                ChangeCause::Redo,
            ),
        };
        if !changed(outcome)? {
            return Err(nothing);
        }
        let after = entry.buffer.snapshot();
        let span = smallest_span(before.as_str(), after.as_str());
        entry.joinable = false;
        let snapshot = entry.record_change(current, cause, span);
        cx.emit(DocumentEvent::Changed {
            id,
            snapshot: Arc::clone(&snapshot),
        });
        Ok(snapshot)
    }

    fn fail_open(
        &mut self,
        request: OpenRequest,
        path: Arc<Path>,
        error: OpenError,
        cx: &mut Context<Self>,
    ) {
        cx.emit(DocumentEvent::OpenFailed {
            request,
            path,
            error,
        });
    }

    pub fn selected_document(&self, selected: &hbs_files::HeldPath) -> Option<DocumentId> {
        self.open_at(selected.path())
    }

    /// The open document of the canonical path `file`, if there is one.
    fn open_at(&self, file: &Path) -> Option<DocumentId> {
        self.entries
            .iter()
            .find(|entry| entry.file == file)
            .map(|entry| entry.snapshot.id)
    }

    /// Answers the request with the open document of the canonical path `file`, if there is
    /// one, and says whether it did.
    fn answer_if_open(
        &mut self,
        request: OpenRequest,
        file: &Path,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(id) = self.open_at(file) else {
            return false;
        };
        cx.emit(DocumentEvent::Opened { request, id });
        true
    }

    fn finish_open(
        &mut self,
        request: OpenRequest,
        path: Arc<Path>,
        file: PathBuf,
        read: Result<TextDocument, OpenError>,
        cx: &mut Context<Self>,
    ) {
        // Another request for the same file may have opened it while this one was reading.
        if self.answer_if_open(request, &file, cx) {
            return;
        }
        let document = match read {
            Ok(document) => document,
            Err(error) => {
                self.fail_open(request, path, error, cx);
                return;
            }
        };
        let id = self.add(path, file, document, true);
        cx.emit(DocumentEvent::Opened { request, id });
        if let Some(revision) = self.reattach_kept(id) {
            cx.emit(crate::BreakpointChange {
                document: id,
                revision,
            });
            cx.emit(crate::KeptBreakpointsChanged);
        }
    }

    fn finish_create(
        &mut self,
        request: CreateRequest,
        path: Arc<Path>,
        text: TextDocument,
        checked: Result<PathBuf, CreateFailure>,
        cx: &mut Context<Self>,
    ) {
        // A document of the same file may have been opened or created while the disk was
        // asked.
        let checked = checked.and_then(|file| match self.open_at(&file) {
            Some(id) => Err(CreateFailure::AlreadyOpen(id)),
            None => Ok(file),
        });
        match checked {
            Ok(file) => {
                let id = self.add(path, file, text, false);
                cx.emit(DocumentEvent::Created { request, id });
            }
            Err(failure) => cx.emit(DocumentEvent::CreateFailed {
                request,
                path,
                failure,
            }),
        }
    }

    /// Adds an open document at the end of the list and returns its new id. `read` says
    /// whether `document` holds bytes read from the file (an open) or no file was read (a
    /// create: no known bytes, so the document is dirty).
    fn add(
        &mut self,
        path: Arc<Path>,
        file: PathBuf,
        document: TextDocument,
        read: bool,
    ) -> DocumentId {
        let id = DocumentId::from_raw(self.next_document);
        self.next_document += 1;
        let buffer = TextBuffer::new(document);
        let text = buffer.snapshot();
        let known = read.then(|| Arc::clone(&text));
        let snapshot = Arc::new(DocumentSnapshot {
            id,
            path,
            dirty: differs(&text, known.as_ref()),
            text,
            revision: buffer.revision(),
            can_undo: buffer.can_undo(),
            can_redo: buffer.can_redo(),
            last_change: None,
            saving: None,
            save_error: None,
        });
        self.entries.push(Entry {
            debug_scope: hbs_plan::Selection::default(),
            breakpoints: Arc::default(),
            lost_places: HashMap::new(),
            snapshot,
            buffer,
            file,
            known,
            joinable: false,
            writes: 0,
            reloads_waiting: 0,
        });
        id
    }

    fn finish_save(
        &mut self,
        id: DocumentId,
        revision: Revision,
        written: Arc<TextDocument>,
        result: Result<(), SaveError>,
        cx: &mut Context<Self>,
    ) {
        // `close` refuses while a save runs, so the document is still open here.
        let Some(index) = self.index(id) else {
            return;
        };
        let entry = &mut self.entries[index];
        let save_error = match &result {
            Ok(()) => {
                entry.known = Some(written);
                entry.writes += 1;
                None
            }
            Err(error) => Some(error.clone()),
        };
        entry.snapshot = Arc::new(DocumentSnapshot {
            dirty: differs(&entry.snapshot.text, entry.known.as_ref()),
            saving: None,
            save_error,
            ..(*entry.snapshot).clone()
        });
        let waiting = std::mem::take(&mut entry.reloads_waiting);
        cx.emit(match result {
            Ok(()) => DocumentEvent::Saved { id, revision },
            Err(error) => DocumentEvent::SaveFailed {
                id,
                revision,
                error,
            },
        });
        for _ in 0..waiting {
            self.start_reload(index, cx);
        }
    }

    /// Reads the file of the document at `index` on the background executor for a reload.
    fn start_reload(&mut self, index: usize, cx: &mut Context<Self>) {
        let entry = &self.entries[index];
        let id = entry.snapshot.id;
        let writes = entry.writes;
        let revision = entry.snapshot.revision;
        let original = entry.breakpoints.clone();
        let reading = cx.background_spawn({
            let file = entry.file.clone();
            let buffer = entry.buffer.clone();
            let marks = original.clone();
            async move {
                let document = disk::read_document(&file)?;
                ReloadedText::prepare(buffer, marks, document)
            }
        });
        // `update` answers `None` when the service was released before the read ended.
        cx.spawn(async move |this, cx| -> Option<()> {
            let read = reading.await;
            this.update(cx, |documents, cx| {
                documents.finish_reload(id, writes, revision, &original, read, cx);
            })
            .ok()
        })
        .detach();
    }

    /// Applies the read of a reload that started when the document had made `writes` writes.
    ///
    /// A read is applied only when it cannot be older than the file: no save of the document
    /// runs and none wrote the file since the read started. Otherwise its bytes may be the
    /// file before that write, so the reload reads again once no save runs (G-10: a late
    /// result that may not match the current state is not applied). A document closed in the
    /// meantime has no reload left to answer.
    fn finish_reload(
        &mut self,
        id: DocumentId,
        writes: u64,
        revision: Revision,
        original: &Arc<hbs_debug::Breakpoints>,
        read: Result<ReloadedText, OpenError>,
        cx: &mut Context<Self>,
    ) {
        let Some(index) = self.index(id) else {
            return;
        };
        let entry = &mut self.entries[index];
        if entry.snapshot.saving.is_some() {
            entry.reloads_waiting += 1;
            return;
        }
        if entry.writes != writes
            || entry.snapshot.revision != revision
            || !Arc::ptr_eq(original, &entry.breakpoints)
        {
            self.start_reload(index, cx);
            return;
        }
        let prepared = match read {
            Ok(document) => document,
            Err(error) => {
                cx.emit(DocumentEvent::ReloadFailed { id, error });
                return;
            }
        };
        let Some((buffer, marks, span, lost)) = prepared.0 else {
            entry.known = Some(entry.buffer.snapshot());
            if entry.snapshot.dirty {
                entry.snapshot = Arc::new(DocumentSnapshot {
                    dirty: false,
                    ..(*entry.snapshot).clone()
                });
            }
            cx.emit(DocumentEvent::Reloaded { id });
            return;
        };
        let before = entry.snapshot.revision;
        entry.buffer = buffer;
        entry.breakpoints = marks;
        entry.lost_places.extend(lost);
        entry.joinable = false;
        entry.known = Some(entry.buffer.snapshot());
        let snapshot = entry.record_change(before, ChangeCause::Reload, span);
        cx.emit(DocumentEvent::Changed { id, snapshot });
        cx.emit(DocumentEvent::Reloaded { id });
    }
}

/// The breakpoints the project keeps (package UXR-W3M, `ux.md` 7.2 「중단점의 유지와 켜고
/// 끄기」; `hbs_workspace.md` 「꾸러미 UXR-W3M」).
impl Documents {
    /// The canonical root of the folder whose breakpoints this service keeps.
    pub fn breakpoint_folder(&self) -> Option<&Arc<Path>> {
        self.breakpoint_root.as_ref()
    }

    /// Makes `root` (a canonical folder; `None`: none) the folder whose breakpoints this service
    /// keeps, with `kept` the kept breakpoints of its files (canonical files below `root`; the
    /// others are left out). What was kept before is replaced: the caller took it with
    /// [`Documents::folder_breakpoints`] first. Every open document below `root` takes its kept
    /// breakpoints now by the strict rule (`ux.md` 7.2), and those that do not stand stay kept.
    pub fn keep_breakpoints_of(
        &mut self,
        root: Option<Arc<Path>>,
        kept: Vec<crate::KeptFile>,
        cx: &mut Context<Self>,
    ) {
        self.kept.clear();
        if let Some(root) = &root {
            for file in kept {
                if file.file.starts_with(root) && !file.breakpoints.is_empty() {
                    self.kept
                        .entry(file.file.to_path_buf())
                        .or_default()
                        .extend(file.breakpoints.iter().cloned());
                }
            }
        }
        self.breakpoint_root = root;
        self.kept_version += 1;
        for id in self.ids() {
            if let Some(revision) = self.reattach_kept(id) {
                cx.emit(crate::BreakpointChange {
                    document: id,
                    revision,
                });
            }
        }
        cx.emit(crate::KeptBreakpointsChanged);
    }

    /// The breakpoints of the kept folder as they would be kept now, by canonical file in path
    /// order: an open document's set as its close keeps it, then its kept ones that did not
    /// reattach, and the kept ones of the files that are not open. A file without one is left
    /// out; without a kept folder there is none. Linear in the lines of the open documents that
    /// hold a breakpoint: the quit order calls it once.
    pub fn folder_breakpoints(&self) -> Vec<crate::KeptFile> {
        let Some(root) = &self.breakpoint_root else {
            return Vec::new();
        };
        let mut all: BTreeMap<PathBuf, Vec<crate::KeptBreakpoint>> = self.kept.clone();
        for entry in &self.entries {
            if !entry.file.starts_with(root) {
                continue;
            }
            let mut kept = entry.kept_now();
            if kept.is_empty() {
                continue;
            }
            let file = all.entry(entry.file.clone()).or_default();
            kept.append(file);
            *file = kept;
        }
        all.into_iter()
            .filter(|(_, kept)| !kept.is_empty())
            .map(|(file, kept)| crate::KeptFile {
                file: Arc::from(file),
                breakpoints: kept.into(),
            })
            .collect()
    }

    /// The kept breakpoints, by canonical file in path order: all those of a file that is not
    /// open, and of an open document those that did not reattach when it opened
    /// ([`Documents::document_at`] tells which).
    pub fn kept_files(&self) -> Vec<crate::KeptFile> {
        self.kept
            .iter()
            .map(|(file, kept)| crate::KeptFile {
                file: Arc::from(file.as_path()),
                breakpoints: kept.as_slice().into(),
            })
            .collect()
    }

    /// The open document of the canonical file `file`, if there is one.
    pub fn document_at(&self, file: &Path) -> Option<DocumentId> {
        self.open_at(file)
    }

    /// Rises with every change of the kept breakpoints; a change made after it was read is
    /// refused by the calls that take it.
    pub fn kept_version(&self) -> u64 {
        self.kept_version
    }

    /// Turns the breakpoint on `line` of document `id` on or off in its place (`Space` of the
    /// list, its [켜기] / [끄기], the context menu; `ux.md` 7.2). Like F9 it makes no edit, undo
    /// step or dirty bit, and one `BreakpointChange` follows. `NoLine`: the line holds no
    /// breakpoint that can be turned on or off (none, or a lost one).
    pub fn set_breakpoint_enabled(
        &mut self,
        id: DocumentId,
        line: hbs_text::LineId,
        on: bool,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::BreakpointError> {
        let i = self
            .index(id)
            .ok_or(crate::BreakpointError::UnknownDocument)?;
        let entry = &mut self.entries[i];
        if !entry.breakpoints.contains(line) {
            return Err(crate::BreakpointError::NoLine);
        }
        if Arc::make_mut(&mut entry.breakpoints).set_enabled(line, on) {
            cx.emit(crate::BreakpointChange {
                document: id,
                revision: entry.snapshot.revision,
            });
        }
        Ok(())
    }

    /// Takes the kept breakpoint `at` of the canonical file `file` away, when the kept
    /// breakpoints are still at `version` (what the person saw); `Stale` otherwise and nothing
    /// changes. `NoLine`: there is no such kept breakpoint.
    pub fn remove_kept_breakpoint(
        &mut self,
        file: &Path,
        at: usize,
        version: u64,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::BreakpointError> {
        self.change_kept(file, at, version, cx, |kept| {
            kept.remove(at);
        })
    }

    /// Turns the kept breakpoint `at` of the canonical file `file` on or off, when the kept
    /// breakpoints are still at `version`; as [`Documents::remove_kept_breakpoint`].
    pub fn set_kept_enabled(
        &mut self,
        file: &Path,
        at: usize,
        on: bool,
        version: u64,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::BreakpointError> {
        self.change_kept(file, at, version, cx, |kept| kept[at].on = on)
    }

    /// Takes every kept breakpoint away, when they are still at `version`; `Stale` otherwise.
    pub fn clear_kept_breakpoints(
        &mut self,
        version: u64,
        cx: &mut Context<Self>,
    ) -> Result<(), crate::BreakpointError> {
        if version != self.kept_version {
            return Err(crate::BreakpointError::Stale);
        }
        if !self.kept.is_empty() {
            self.kept.clear();
            self.kept_version += 1;
            cx.emit(crate::KeptBreakpointsChanged);
        }
        Ok(())
    }

    fn change_kept(
        &mut self,
        file: &Path,
        at: usize,
        version: u64,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Vec<crate::KeptBreakpoint>),
    ) -> Result<(), crate::BreakpointError> {
        if version != self.kept_version {
            return Err(crate::BreakpointError::Stale);
        }
        let kept = self
            .kept
            .get_mut(file)
            .filter(|kept| at < kept.len())
            .ok_or(crate::BreakpointError::NoLine)?;
        change(kept);
        if kept.is_empty() {
            self.kept.remove(file);
        }
        self.kept_version += 1;
        cx.emit(crate::KeptBreakpointsChanged);
        Ok(())
    }

    /// The kept breakpoints of document `id`'s file reattached to it by the strict rule; those
    /// that do not stand stay kept. The document's revision when a breakpoint or a kept one
    /// changed; `None` when nothing did (no folder, a file outside it, nothing kept for it).
    fn reattach_kept(&mut self, id: DocumentId) -> Option<Revision> {
        let index = self.index(id)?;
        let root = self.breakpoint_root.as_ref()?;
        let entry = &mut self.entries[index];
        if !entry.file.starts_with(root) {
            return None;
        }
        let kept = self.kept.remove(&entry.file)?;
        let mut set = (*entry.breakpoints).clone();
        let lost = crate::breakpoints::kept::attach(&entry.snapshot.text, &mut set, kept);
        if set != *entry.breakpoints {
            entry.breakpoints = Arc::new(set);
        }
        if !lost.is_empty() {
            self.kept.insert(entry.file.clone(), lost);
        }
        self.kept_version += 1;
        Some(entry.snapshot.revision)
    }

    /// Keeps the breakpoints of a closing document when its file is below the kept folder: its
    /// set first, then those that did not reattach. Whether the kept ones changed.
    fn keep_closing(&mut self, entry: &Entry) -> bool {
        let inside = self
            .breakpoint_root
            .as_ref()
            .is_some_and(|root| entry.file.starts_with(root));
        if !inside {
            return self.kept.remove(&entry.file).is_some();
        }
        let mut kept = entry.kept_now();
        if kept.is_empty() {
            return false;
        }
        if let Some(lost) = self.kept.remove(&entry.file) {
            kept.extend(lost);
        }
        self.kept.insert(entry.file.clone(), kept);
        self.kept_version += 1;
        true
    }
}

impl Entry {
    /// The document's set as the project keeps it (`kept::kept_of`).
    fn kept_now(&self) -> Vec<crate::KeptBreakpoint> {
        crate::breakpoints::kept::kept_of(
            &self.breakpoints,
            &self.snapshot.text,
            self.known.as_deref(),
            &self.lost_places,
        )
    }
}
/// All file-sized work is done off the UI thread. The caller installs the
/// prepared history and marks together only if their base is still current.
struct ReloadedText(Option<Reloaded>);
/// The fourth part is the line number and text, in the text before the reload, of each
/// breakpoint the reload lost (package UXR-W3M).
type Reloaded = (
    TextBuffer,
    Arc<hbs_debug::Breakpoints>,
    ChangeSpan,
    Vec<(hbs_text::LineId, crate::KeptBreakpoint)>,
);
impl ReloadedText {
    fn prepare(
        mut buffer: TextBuffer,
        marks: Arc<hbs_debug::Breakpoints>,
        document: TextDocument,
    ) -> Result<Self, OpenError> {
        let current = buffer.snapshot();
        if current.as_bytes() == document.as_bytes() {
            return Ok(Self(None));
        }
        let span = smallest_span(current.as_str(), document.as_str());
        let patch = Patch {
            range: span.old,
            text: document.as_str()[span.new.start..span.new.end].to_owned(),
        };
        buffer.apply(&[patch]).map_err(OpenError::Buffer)?;
        let after = crate::breakpoints::reload_marks(&current, &buffer.snapshot(), &marks);
        let lost = crate::breakpoints::newly_lost(&current, &marks, &after);
        Ok(Self(Some((buffer, after, span, lost))))
    }
}

/// What a save may replace, owned so that it can move to the background executor.
enum Owned {
    Known(Option<Arc<TextDocument>>),
    Seen(DiskVersion),
}

impl Owned {
    fn borrow(&self) -> Baseline<'_> {
        match self {
            Owned::Known(Some(known)) => Baseline::Unchanged {
                bytes: known.as_bytes(),
                missing: hbs_files::MissingFile::Create,
            },
            Owned::Known(None) => Baseline::Absent,
            Owned::Seen(seen) => Baseline::Seen(seen),
        }
    }
}

impl Entry {
    /// Makes the snapshot of the buffer's new state, the one a change from revision `before`
    /// produced, and keeps it as the current one.
    fn record_change(
        &mut self,
        before: Revision,
        cause: ChangeCause,
        span: ChangeSpan,
    ) -> Arc<DocumentSnapshot> {
        let text = self.buffer.snapshot();
        let revision = self.buffer.revision();
        let snapshot = Arc::new(DocumentSnapshot {
            id: self.snapshot.id,
            path: Arc::clone(&self.snapshot.path),
            dirty: differs(&text, self.known.as_ref()),
            text,
            revision,
            can_undo: self.buffer.can_undo(),
            can_redo: self.buffer.can_redo(),
            last_change: Some(DocumentChange {
                before,
                after: revision,
                cause,
                span,
            }),
            saving: self.snapshot.saving,
            save_error: self.snapshot.save_error.clone(),
        });
        self.snapshot = Arc::clone(&snapshot);
        snapshot
    }
}

/// The span of a line move that the buffer made (`hbs_workspace.md` 27.17 item 4): the range
/// of the one patch of `hbs_text.md` 4.8 item 5, from the content start of the topmost line of
/// the moved block and the lines it passed to the content end of the lowest one, in `before`.
/// The move keeps the byte length, so the old and the new range are the same.
///
/// `rows` is not empty, `by` is not zero and both lie inside `before` (the buffer moved).
fn moved_span(before: &TextDocument, rows: Range<usize>, by: isize) -> ChangeSpan {
    let step = by.unsigned_abs();
    let (top, bottom) = if by < 0 {
        (rows.start - step, rows.end)
    } else {
        (rows.start, rows.end + step)
    };
    let lines = before.lines();
    let range = ByteRange {
        start: lines[top].content.start,
        end: lines[bottom - 1].content.end,
    };
    ChangeSpan {
        old: range,
        new: range,
    }
}

/// The text of a created document: no bytes.
fn empty_document() -> TextDocument {
    match TextDocument::parse(b"") {
        Ok(document) => document,
        Err(error) => unreachable!("no bytes are not UTF-8: {error:?}"),
    }
}

/// Whether a call of the buffer changed its text; a refused call is the failure `Text`.
fn changed(outcome: Result<EditOutcome, EditError>) -> Result<bool, EditFailure> {
    outcome
        .map(|outcome| outcome.changed)
        .map_err(EditFailure::Text)
}

/// The bytes of `text` differ from the `known` bytes (GD-13); with no known bytes they always
/// do. The cheap checks come first: the same snapshot, then the lengths; the bytes are compared
/// only when the lengths are equal.
fn differs(text: &Arc<TextDocument>, known: Option<&Arc<TextDocument>>) -> bool {
    let Some(known) = known else {
        return true;
    };
    if Arc::ptr_eq(text, known) {
        return false;
    }
    let (text, known) = (text.as_bytes(), known.as_bytes());
    text.len() != known.len() || text != known
}

/// What the disk holds for an open document, compared with the bytes the service last read from
/// or wrote to its file (package UXR-WORK, `Documents::compare_with_disk`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiskComparison {
    /// The file holds those bytes.
    Same,
    /// The file holds other bytes: `seen` is their version, what a `덮어쓰기` may replace;
    /// `None` for a file over the open limit, which is not read.
    Changed { seen: Option<DiskVersion> },
    /// No file is at the path.
    Missing,
    /// The file could not be read: what the system answered.
    Failed(crate::IoFailure),
}

/// Compares the file at `file` with `known`'s bytes (blocking: the caller's background task).
fn compare_file(file: &Path, known: &TextDocument) -> DiskComparison {
    let size = match std::fs::metadata(file) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return DiskComparison::Missing;
        }
        Err(error) => return DiskComparison::Failed(disk::io_failure(&error)),
    };
    let bytes = known.as_bytes();
    if size != bytes.len() as u64 && size > DOCUMENT_MAX_BYTES {
        return DiskComparison::Changed { seen: None };
    }
    match std::fs::read(file) {
        Ok(read) if read == bytes => DiskComparison::Same,
        Ok(read) => DiskComparison::Changed {
            seen: Some(DiskVersion::of(&read)),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => DiskComparison::Missing,
        Err(error) => DiskComparison::Failed(disk::io_failure(&error)),
    }
}
