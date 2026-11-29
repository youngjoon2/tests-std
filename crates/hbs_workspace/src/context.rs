//! The workspace state of design 2: the chosen DUT profile, bench and target (contract 27;
//! S2-CG plan 4.2 "context", 4.3 item 28).
//!
//! Package FX-AUTH (FR-UXA-50, FR-GAP-21; `hbs_workspace.md` 27.8.1) adds what is kept between
//! starts for each project folder: the last choices made there ([`ProjectChoices`]), and their
//! restore when that folder opens again: `open_project` names the folder and answers a
//! [`RestoreRequest`], whose `check` looks at the remembered files on the caller's background
//! executor, and `finish_restore` takes the files that are still there and can be read. The
//! restore says which choices it made ([`ContextSnapshot::restored`]) and answers why it did not
//! take a file ([`NotRestored`]). It never chooses another file in place of one.

use std::fs::{self, File};
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use gpui::{Context, EventEmitter};

use crate::IoFailure;
use crate::disk::io_failure;

/// The most project folders whose last choices are kept ([ours]): most recent first, each
/// folder once.
pub const PROJECT_CHOICES_MAX: usize = 16;

/// Where a run would go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Target {
    Simulation,
    Bench,
}

/// Which of the three choices a restore made and no later choice changed (FR-UXA-50): the
/// status bar says so beside them. All `false` until a restore.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Restored {
    pub dut: bool,
    pub bench: bool,
    pub target: bool,
}

/// The chosen DUT profile, bench and target. Each is optional: "not chosen" is a value, not a
/// default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextSnapshot {
    /// Rises by one on every `WorkspaceContext::set` and `restore`; 0 before the first.
    pub generation: u64,
    pub dut: Option<Arc<Path>>,
    pub bench: Option<Arc<Path>>,
    pub target: Option<Target>,
    /// Which choices were restored (FX-AUTH).
    pub restored: Restored,
}

/// The DUT profile, bench file and target last chosen while one project folder was open
/// (FR-UXA-50). The paths are those of the choices, absolute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectChoices {
    pub folder: Arc<Path>,
    pub dut: Option<Arc<Path>>,
    pub bench: Option<Arc<Path>>,
    pub target: Option<Target>,
}

/// The remembered file a restore did not take.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RememberedFile {
    Dut,
    Bench,
}

/// Why a remembered file was not restored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RestoreFault {
    /// Nothing is at the path.
    Missing,
    /// Something is there that is no file (a folder).
    NotAFile,
    /// The file could not be looked at or opened: what the system said.
    Io(IoFailure),
}

/// A remembered choice the restore of `folder` did not take (FR-UXA-50): the choice stays
/// `선택 안 됨` and this says why. `finish_restore` answers one per file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotRestored {
    pub folder: Arc<Path>,
    pub file: RememberedFile,
    pub path: Arc<Path>,
    pub fault: RestoreFault,
}

/// What the context service reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextEvent {
    /// `set` or `restore` was called; this is the new snapshot.
    Changed(Arc<ContextSnapshot>),
}

/// The restore of one folder's remembered choices, as `open_project` answers it: what to look
/// at, and the folder change and the choices it was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreRequest {
    opening: u64,
    generation: u64,
    choices: ProjectChoices,
}

/// What [`RestoreRequest::check`] found: per remembered file, whether it can be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoreCheck {
    request: RestoreRequest,
    files: [Option<Looked>; 2],
}

/// One remembered file looked at.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Looked {
    file: RememberedFile,
    taken: Result<(), RestoreFault>,
    path: Arc<Path>,
}

impl RestoreRequest {
    /// The remembered choices to restore.
    pub fn choices(&self) -> &ProjectChoices {
        &self.choices
    }

    /// Looks at the remembered files: each is taken when it is a file that opens for reading.
    /// Blocking: the caller runs it on its background executor.
    pub fn check(self) -> RestoreCheck {
        let files = [
            (RememberedFile::Dut, self.choices.dut.clone()),
            (RememberedFile::Bench, self.choices.bench.clone()),
        ]
        .map(|(file, path)| {
            path.map(|path| Looked {
                file,
                taken: check_file(&path),
                path,
            })
        });
        RestoreCheck {
            request: self,
            files,
        }
    }
}

/// The workspace state as a gpui entity. The person's choices on the screens set it
/// ([`WorkspaceContext::set`]), and the last choices of a project folder come back when it opens
/// again ([`WorkspaceContext::restore`], FX-AUTH).
pub struct WorkspaceContext {
    snapshot: Arc<ContextSnapshot>,
    /// The project folder the last `open_project` named.
    project: Option<Arc<Path>>,
    /// The last choices of each project folder, most recent first (FX-AUTH).
    remembered: Vec<ProjectChoices>,
    /// Rises on every `open_project` that names another folder: the look of an older one is
    /// not applied.
    opening: u64,
}

impl EventEmitter<ContextEvent> for WorkspaceContext {}

impl WorkspaceContext {
    /// Nothing chosen, generation 0.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        WorkspaceContext {
            snapshot: Arc::new(ContextSnapshot {
                generation: 0,
                dut: None,
                bench: None,
                target: None,
                restored: Restored::default(),
            }),
            project: None,
            remembered: Vec::new(),
            opening: 0,
        }
    }

    /// The current snapshot; the same `Arc` until the next `set`.
    pub fn snapshot(&self) -> Arc<ContextSnapshot> {
        Arc::clone(&self.snapshot)
    }

    /// Replaces all three choices, raises the generation by one (also when the values are the
    /// ones already held) and emits `ContextEvent::Changed` with the new snapshot. A choice keeps
    /// its `restored` mark only while its value stays the one the restore made.
    pub fn set(
        &mut self,
        dut: Option<Arc<Path>>,
        bench: Option<Arc<Path>>,
        target: Option<Target>,
        cx: &mut Context<Self>,
    ) {
        let before = &self.snapshot;
        let restored = Restored {
            dut: before.restored.dut && before.dut == dut,
            bench: before.restored.bench && before.bench == bench,
            target: before.restored.target && before.target == target,
        };
        self.replace(dut, bench, target, restored, cx);
    }

    /// Like `set`, with every choice given marked as restored (FX-AUTH): what the restore of
    /// remembered choices does.
    pub fn restore(
        &mut self,
        dut: Option<Arc<Path>>,
        bench: Option<Arc<Path>>,
        target: Option<Target>,
        cx: &mut Context<Self>,
    ) {
        let restored = Restored {
            dut: dut.is_some(),
            bench: bench.is_some(),
            target: target.is_some(),
        };
        self.replace(dut, bench, target, restored, cx);
    }

    fn replace(
        &mut self,
        dut: Option<Arc<Path>>,
        bench: Option<Arc<Path>>,
        target: Option<Target>,
        restored: Restored,
        cx: &mut Context<Self>,
    ) {
        self.snapshot = Arc::new(ContextSnapshot {
            generation: self.snapshot.generation + 1,
            dut,
            bench,
            target,
            restored,
        });
        cx.emit(ContextEvent::Changed(Arc::clone(&self.snapshot)));
    }

    /// The last choices of each project folder, most recent first.
    pub fn remembered(&self) -> &[ProjectChoices] {
        &self.remembered
    }

    /// Takes the choices a start read from the UI state, in their order: the first of a folder
    /// listed twice, and at most `PROJECT_CHOICES_MAX`.
    pub fn set_remembered(&mut self, choices: Vec<ProjectChoices>) {
        self.remembered.clear();
        for choice in choices {
            if self.remembered.len() == PROJECT_CHOICES_MAX {
                break;
            }
            if !self
                .remembered
                .iter()
                .any(|kept| kept.folder == choice.folder)
            {
                self.remembered.push(choice);
            }
        }
    }

    /// Keeps `choices` as the last ones of its folder, first in the list; the oldest folder
    /// goes beyond `PROJECT_CHOICES_MAX`. Choices without a DUT profile and a bench file hold
    /// nothing to restore (a target alone is not restored): they take the folder out of the list
    /// instead, so that folders with nothing chosen do not push the others out.
    pub fn remember(&mut self, choices: ProjectChoices) {
        self.remembered.retain(|kept| kept.folder != choices.folder);
        if choices.dut.is_none() && choices.bench.is_none() {
            return;
        }
        self.remembered.insert(0, choices);
        self.remembered.truncate(PROJECT_CHOICES_MAX);
    }

    /// The project folder the last `open_project` named.
    pub fn project(&self) -> Option<&Arc<Path>> {
        self.project.as_ref()
    }

    /// The open project folder is `root` now (FX-AUTH). When it is another folder than the
    /// last one named and its last choices are remembered with a file, answers the restore to
    /// look at ([`RestoreRequest::check`], then `finish_restore`). The same folder again, no
    /// folder, and a folder without remembered files answer `None`.
    pub fn open_project(&mut self, root: Option<Arc<Path>>) -> Option<RestoreRequest> {
        if self.project == root {
            return None;
        }
        self.project = root.clone();
        self.opening += 1;
        let root = root?;
        let choices = self
            .remembered
            .iter()
            .find(|kept| kept.folder == root)
            .filter(|kept| kept.dut.is_some() || kept.bench.is_some())?
            .clone();
        Some(RestoreRequest {
            opening: self.opening,
            generation: self.snapshot.generation,
            choices,
        })
    }

    /// Takes what `check` found (FX-AUTH): unless another folder was named or the choices
    /// changed since `open_project` answered the request, restores the files that can be taken
    /// (`restore`, one `Changed`), with the target only when every remembered file was taken,
    /// as a folder change keeps it, and answers one `NotRestored` for each file that was not.
    /// A stale check changes nothing and answers nothing.
    pub fn finish_restore(
        &mut self,
        check: RestoreCheck,
        cx: &mut Context<Self>,
    ) -> Vec<NotRestored> {
        let RestoreCheck { request, files } = check;
        if request.opening != self.opening || request.generation != self.snapshot.generation {
            return Vec::new();
        }
        let mut taken: [Option<Arc<Path>>; 2] = [None, None];
        let mut faults = Vec::new();
        for (slot, entry) in taken.iter_mut().zip(files) {
            match entry {
                Some(Looked {
                    taken: Ok(()),
                    path,
                    ..
                }) => *slot = Some(path),
                Some(Looked {
                    file,
                    taken: Err(fault),
                    path,
                }) => faults.push(NotRestored {
                    folder: Arc::clone(&request.choices.folder),
                    file,
                    path,
                    fault,
                }),
                None => {}
            }
        }
        let [dut, bench] = taken;
        let target = request
            .choices
            .target
            .filter(|_| faults.is_empty() && (dut.is_some() || bench.is_some()));
        if dut.is_some() || bench.is_some() {
            self.restore(dut, bench, target, cx);
        }
        faults
    }
}

/// Whether the remembered file at `path` can be taken: a file that opens for reading.
fn check_file(path: &Path) -> Result<(), RestoreFault> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(RestoreFault::NotAFile),
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(RestoreFault::Missing),
        Err(error) => return Err(RestoreFault::Io(io_failure(&error))),
    }
    File::open(path)
        .map(drop)
        .map_err(|error| RestoreFault::Io(io_failure(&error)))
}
