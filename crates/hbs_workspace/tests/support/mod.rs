//! Means the tests of contract 45 share (plan S1-CG 4.3, `hbs_workspace.md` 8): a scratch
//! folder, an event recorder, and two helpers that make a save fail at a known step without
//! waiting. The module `checks` holds the tests of these means and of the two platform
//! statements the service is built on.
//!
//! Contract 27 row a adds (`hbs_workspace.md` 27.10): the scratch folder's root, a recorder
//! of any entity's events, the invented project of the fixtures written into a scratch
//! folder, and scratch app folders.
//!
//! Contract 27 row b adds (`hbs_workspace.md` 27.36): copies of the N lane's folders (the
//! example project, the demo project, the product pack place) in a scratch folder, the files
//! under a folder with their bytes, and the five services an analysis needs.
//!
//! Only public API is used. The implementation packages use these means and do not change
//! them.

mod checks;

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, Entity, EventEmitter, Subscription, TestAppContext};
use hbs_testkit::scratch_dir;
use hbs_workspace::fixtures::{PROJECT_EMPTY_FOLDERS, PROJECT_FILES};
use hbs_workspace::{
    Analysis, AppFolders, DocumentEvent, Documents, PackPlaceInputs, Project, Registries,
    ScanLimits, WorkspaceContext,
};

/// A new, empty folder under `target\testkit\` (TS-12). [`Scratch::finish`] removes it at the
/// end of a test that passed; a test that fails leaves it for diagnosis.
pub struct Scratch {
    root: PathBuf,
}

impl Scratch {
    /// A new folder whose name starts with `prefix` (`hbs_testkit::scratch_dir` rules).
    pub fn new(prefix: &str) -> Scratch {
        Scratch {
            root: scratch_dir(prefix),
        }
    }

    /// Writes `bytes` to the file at the relative `segments` under the folder, creating the
    /// folders before the last segment, and returns the file's absolute path.
    pub fn write(&self, segments: &[&str], bytes: &[u8]) -> PathBuf {
        let Some((file, folders)) = segments.split_last() else {
            panic!("Scratch::write needs at least a file name");
        };
        let folder = folders
            .iter()
            .fold(self.root.clone(), |path, segment| path.join(segment));
        if let Err(error) = fs::create_dir_all(&folder) {
            panic!("creating {} failed: {error}", folder.display());
        }
        let path = folder.join(file);
        if let Err(error) = fs::write(&path, bytes) {
            panic!("writing {} failed: {error}", path.display());
        }
        path
    }

    /// The folder itself (contract 27).
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Removes the folder with everything in it. Call it last in a test that passed.
    pub fn finish(self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            panic!("removing {} failed: {error}", self.root.display());
        }
    }
}

/// The names of the entries of `folder`, sorted. A test that compares them with the names it
/// wrote sees a temporary file a save left behind.
pub fn file_names(folder: &Path) -> Vec<OsString> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("listing {} failed: {error}", folder.display()),
    };
    let mut names = Vec::new();
    for entry in entries {
        match entry {
            Ok(entry) => names.push(entry.file_name()),
            Err(error) => panic!("listing {} failed: {error}", folder.display()),
        }
    }
    names.sort();
    names
}

/// Every event a `Documents` emitted since the recorder was made, in order.
pub struct EventLog {
    events: Rc<RefCell<Vec<DocumentEvent>>>,
    _subscription: Subscription,
}

impl EventLog {
    /// Starts recording the events of `documents`.
    pub fn new(documents: &Entity<Documents>, cx: &mut TestAppContext) -> EventLog {
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&events);
        let subscription = cx.update(|cx| {
            cx.subscribe(documents, move |_, event: &DocumentEvent, _| {
                sink.borrow_mut().push(event.clone());
            })
        });
        EventLog {
            events,
            _subscription: subscription,
        }
    }

    /// The events recorded since the last call, in order.
    pub fn take(&self) -> Vec<DocumentEvent> {
        self.events.take()
    }
}

/// A new service with a recorder of its events.
pub fn documents(cx: &mut TestAppContext) -> (Entity<Documents>, EventLog) {
    let documents = cx.new(Documents::new);
    let events = EventLog::new(&documents, cx);
    (documents, events)
}

/// Every event of type `E` an entity emitted since the recorder was made, in order (contract
/// 27: `ProjectEvent`, `ContextEvent`, `NavigatorEvent`, `SettingsEvent`, `UiStateEvent`).
pub struct Recorder<E> {
    events: Rc<RefCell<Vec<E>>>,
    _subscription: Subscription,
}

impl<E: Clone + 'static> Recorder<E> {
    /// Starts recording the events of type `E` of `entity`.
    pub fn new<T: EventEmitter<E> + 'static>(
        entity: &Entity<T>,
        cx: &mut TestAppContext,
    ) -> Recorder<E> {
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&events);
        let subscription = cx.update(|cx| {
            cx.subscribe(entity, move |_, event: &E, _| {
                sink.borrow_mut().push(event.clone());
            })
        });
        Recorder {
            events,
            _subscription: subscription,
        }
    }

    /// The events recorded since the last call, in order.
    pub fn take(&self) -> Vec<E> {
        self.events.take()
    }
}

/// Writes `fixtures::PROJECT_FILES` (each relative path split at `/`) and creates
/// `fixtures::PROJECT_EMPTY_FOLDERS` in the scratch folder, whose root is then the project's
/// folder (contract 27, S2-CG plan 8.2).
pub fn write_project(scratch: &Scratch) {
    for (path, bytes) in PROJECT_FILES {
        let segments: Vec<&str> = path.split('/').collect();
        scratch.write(&segments, bytes);
    }
    for folder in PROJECT_EMPTY_FOLDERS {
        let path = scratch.root().join(folder);
        if let Err(error) = fs::create_dir(&path) {
            panic!("creating {} failed: {error}", path.display());
        }
    }
}

/// The app folders `roaming` and `local`, created empty in the scratch folder (contract 27).
/// Tests never pass the real app folders (AGENTS 4).
pub fn app_folders(scratch: &Scratch) -> AppFolders {
    let folder = |name: &str| {
        let path = scratch.root().join(name);
        if let Err(error) = fs::create_dir(&path) {
            panic!("creating {} failed: {error}", path.display());
        }
        Arc::from(path.as_path())
    };
    AppFolders {
        roaming: folder("roaming"),
        local: folder("local"),
    }
}

/// Removes the folder that holds `target`, with everything in it.
///
/// A save of the document at `target` then finds no file, so its comparison passes (a missing
/// file is written anew), and it fails at `SaveStep::WriteTemporary`: the temporary file
/// cannot be created in a folder that does not exist. No temporary file ever exists.
pub fn remove_target_folder(target: &Path) {
    let Some(folder) = target.parent() else {
        panic!("{} has no folder", target.display());
    };
    if let Err(error) = fs::remove_dir_all(folder) {
        panic!("removing {} failed: {error}", folder.display());
    }
}

/// `FILE_SHARE_READ` of Win32: other handles may read the file, but not write or delete it.
const SHARE_READ_ONLY: u32 = 0x0000_0001;

/// `target`, held open by the test. Dropping the value closes the file.
pub struct HeldTarget {
    _file: File,
}

/// Opens `target` for reading and shares it for reading only, not for writing or deletion.
///
/// While the value lives, a save of the document at `target` can read the file for its
/// comparison and can create, write and flush its temporary file in the same folder, but
/// cannot replace the target: it fails at `SaveStep::Replace`, after a temporary file was
/// made. This is the case that shows the temporary file removed.
pub fn hold_target_open(target: &Path) -> HeldTarget {
    match OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_ONLY)
        .open(target)
    {
        Ok(file) => HeldTarget { _file: file },
        Err(error) => panic!("opening {} failed: {error}", target.display()),
    }
}

/// Copies the folder `from`, with every folder and file under it, into the scratch folder as
/// `name`, and returns the copy's path (contract 27 row b). The N lane's folders are read only
/// (`fixtures/README.md` rule 3): a test that loads or writes them uses a copy. A link under
/// `from` is a failure, not followed.
pub fn copy_folder(scratch: &Scratch, from: &Path, name: &str) -> PathBuf {
    let to = scratch.root().join(name);
    let mut folders = vec![(from.to_path_buf(), to.clone())];
    while let Some((source, target)) = folders.pop() {
        if let Err(error) = fs::create_dir(&target) {
            panic!("creating {} failed: {error}", target.display());
        }
        let entries = match fs::read_dir(&source) {
            Ok(entries) => entries,
            Err(error) => panic!("listing {} failed: {error}", source.display()),
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => panic!("listing {} failed: {error}", source.display()),
            };
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) => panic!("reading {} failed: {error}", entry.path().display()),
            };
            let target = target.join(entry.file_name());
            if kind.is_symlink() {
                panic!("{} is a link", entry.path().display());
            } else if kind.is_dir() {
                folders.push((entry.path(), target));
            } else if let Err(error) = fs::copy(entry.path(), &target) {
                panic!("copying {} failed: {error}", entry.path().display());
            }
        }
    }
    to
}

/// The example project of the N lane (`hbs_files::fixtures::example_project()`, design 14)
/// copied into the scratch folder as `example`: `hbstudio.toml`, the tests, the command file,
/// the profiles, the bench and the project pack `acme.relay8` under `.hbstudio\packs`.
pub fn example_project(scratch: &Scratch) -> PathBuf {
    copy_folder(scratch, &hbs_files::fixtures::example_project(), "example")
}

/// The demo project of the N lane (`hbs_files::fixtures::demo_project()`, contract 30) copied
/// into the scratch folder as `demo`: its project place holds the pack `demo`, which declares a
/// type and a group command and is `NotEnabled` in stage 2.
pub fn demo_project(scratch: &Scratch) -> PathBuf {
    copy_folder(scratch, &hbs_files::fixtures::demo_project(), "demo")
}

/// The product pack place of the tests (`hbs_files::fixtures::product_place()`: the
/// repository's `packs/`, which holds the std pack since package S2-CX) copied into the scratch
/// folder as `packs`. No test writes that path: it comes from `hbs_files::fixtures`.
pub fn product_place(scratch: &Scratch) -> PathBuf {
    copy_folder(scratch, &hbs_files::fixtures::product_place(), "packs")
}

pub fn frozen_product_place(scratch: &Scratch) -> PathBuf {
    copy_folder(
        scratch,
        &hbs_files::fixtures::frozen_product_place(),
        "packs",
    )
}

/// Every file under `folder`: its path relative to `folder` with `/` between the segments, and
/// its bytes, sorted by path.
pub fn files_under(folder: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut folders = vec![(folder.to_path_buf(), String::new())];
    while let Some((path, relative)) = folders.pop() {
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(error) => panic!("listing {} failed: {error}", path.display()),
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) => panic!("listing {} failed: {error}", path.display()),
            };
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                panic!("{} is not a Unicode name", entry.path().display());
            };
            let inner = if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            };
            if entry.path().is_dir() {
                folders.push((entry.path(), inner));
            } else {
                match fs::read(entry.path()) {
                    Ok(bytes) => files.push((inner, bytes)),
                    Err(error) => panic!("reading {} failed: {error}", entry.path().display()),
                }
            }
        }
    }
    files.sort();
    files
}

/// The services of an analysis, built in the order they need each other (contract 27 row b):
/// documents, the project with `ScanLimits::PRODUCT`, the context, the registry supply over the
/// product place `product`, and the analysis.
pub struct Services {
    pub documents: Entity<Documents>,
    pub project: Entity<Project>,
    pub context: Entity<WorkspaceContext>,
    pub registries: Entity<Registries>,
    pub analysis: Entity<Analysis>,
}

impl Services {
    /// The services over the product place `product`.
    pub fn new(product: &Path, cx: &mut TestAppContext) -> Services {
        let documents = cx.new(Documents::new);
        let project = cx.new(|cx| Project::new(documents.clone(), ScanLimits::PRODUCT, cx));
        let context = cx.new(WorkspaceContext::new);
        let places = PackPlaceInputs::new(Arc::from(product));
        let registries =
            cx.new(|cx| Registries::new(places, project.clone(), documents.clone(), cx));
        let analysis = cx.new(|cx| {
            Analysis::new(
                documents.clone(),
                project.clone(),
                registries.clone(),
                context.clone(),
                cx,
            )
        });
        Services {
            documents,
            project,
            context,
            registries,
            analysis,
        }
    }
}
