//! FAKE documents and public consumer harness for the shared replay entity.
#![cfg(test)]
#![allow(clippy::unwrap_used, clippy::expect_used, dead_code)]
use futures::FutureExt;
use gpui::{AppContext, Entity, TestAppContext};
use hbs_project::{
    replay::*,
    service::{DocumentCommand, DocumentSnapshot, OpenDocument, Project},
    workspace::Workspace,
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

#[path = "../../hbs_debug/fixtures/replay.rs"]
pub mod pure;
pub const HEADER: &str = "TC#,Sequence,Command,Params,WindowTime,Description\n";
pub use pure::DOCUMENT;

pub struct Tree(pub PathBuf);
impl Default for Tree {
    fn default() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("target");
        std::fs::create_dir_all(&base).unwrap();
        loop {
            let path = base.join(format!(
                "FAKE-T123-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("fixture directory: {error}"),
            }
        }
    }
}
impl Drop for Tree {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }
}

pub struct Harness {
    pub cx: TestAppContext,
    pub workspace: Entity<Workspace>,
    pub tree: Tree,
}
impl Default for Harness {
    fn default() -> Self {
        let mut cx = TestAppContext::single();
        let workspace = cx.new(|_| Workspace::default());
        Self {
            cx,
            workspace,
            tree: Tree::default(),
        }
    }
}
impl Harness {
    pub fn project(&self) -> Entity<Project> {
        self.cx.update(|cx| {
            let project = cx.new(|cx| Project::new(self.tree.0.clone(), cx));
            self.workspace.update(cx, |workspace, cx| {
                workspace.set_project(Some(project.clone()), cx)
            });
            project.update(cx, |project, cx| {
                project.set_catalog(Some(Arc::new(pure::snapshot())), cx)
            });
            project
        })
    }
    pub fn model(&self) -> Entity<ReplayModel> {
        self.cx.read(|cx| {
            self.workspace
                .read(cx)
                .project()
                .unwrap()
                .read(cx)
                .replay()
                .clone()
        })
    }
    pub fn open(&self, name: &str, source: &str) -> Entity<OpenDocument> {
        let path = self.tree.0.join(name);
        std::fs::write(&path, source).unwrap();
        let task = self.cx.update(|cx| {
            self.workspace
                .update(cx, |workspace, cx| workspace.open_path(path, cx))
        });
        self.cx.run_until_parked();
        task.now_or_never().unwrap().unwrap()
    }
    pub fn ready(&self, source: &str) -> Entity<OpenDocument> {
        self.project();
        self.open("FAKE.csv", source)
    }
    pub fn begin(&self) -> Result<(), StartError> {
        self.cx.update(|cx| start(&self.workspace, cx))
    }
    pub fn start(&self) {
        self.begin().unwrap();
        self.cx.run_until_parked();
        assert!(self.snapshot().start_error.is_none());
    }
    pub fn snapshot(&self) -> Readout {
        let model = self.model();
        self.cx.read(|cx| {
            let model = model.read(cx);
            Readout {
                session: model.snapshot().cloned(),
                starting: model.starting().cloned(),
                start_error: model.start_error().cloned(),
            }
        })
    }
    pub fn session(&self) -> ReplaySnapshot {
        self.snapshot().session.unwrap()
    }
    pub fn document(&self, document: &Entity<OpenDocument>) -> DocumentSnapshot {
        self.cx.read(|cx| document.read(cx).snapshot().clone())
    }
    pub fn set(
        &self,
        stamp: &hbs_project::revision::RevisionStamp,
        row: hbs_doc::RowId,
        enabled: bool,
    ) -> Result<(), BreakpointError> {
        let model = self.model();
        self.cx.update(|cx| {
            model.update(cx, |model, cx| {
                model.set_breakpoint(stamp, row, enabled, cx)
            })
        })
    }
    pub fn execute(&self, operation: Operation) -> Result<(), Unavailable> {
        let model = self.model();
        self.cx
            .update(|cx| model.update(cx, |model, cx| model.execute(operation, cx)))
    }
    pub fn submit(&self, document: &Entity<OpenDocument>, command: DocumentCommand) {
        let result = self.cx.read(|cx| document.read(cx).submit(command));
        self.cx.run_until_parked();
        result.now_or_never().unwrap().unwrap();
    }
}
pub struct Readout {
    pub session: Option<ReplaySnapshot>,
    pub starting: Option<Starting>,
    pub start_error: Option<StartError>,
}

pub fn key(tc: u64, sequence: u64) -> hbs_plan::SlotKey {
    hbs_plan::SlotKey { tc, sequence }
}
