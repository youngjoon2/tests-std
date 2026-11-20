//! Means the tests of contract 45 share (plan S1-CG 4.3, `hbs_workspace.md` 8): a scratch
//! folder, an event recorder, and two helpers that make a save fail at a known step without
//! waiting. The module `checks` holds the tests of these means and of the two platform
//! statements the service is built on.
//!
//! Only public API is used. The implementation package uses these means and does not change
//! them.

mod checks;

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gpui::{AppContext, Entity, Subscription, TestAppContext};
use hbs_testkit::scratch_dir;
use hbs_workspace::{DocumentEvent, Documents};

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
