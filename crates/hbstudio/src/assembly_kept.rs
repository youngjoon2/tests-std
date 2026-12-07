//! The breakpoints the project keeps (package UXR-W3M; contract change UXR-C4, ADR 0072 decision
//! 2; `ux.md` 7.2 「중단점의 유지와 켜고 끄기」; `hbstudio.md` 「꾸러미 UXR-W3M」).
//!
//! The documents keep the breakpoints of one folder (`Documents::keep_breakpoints_of`): once the
//! scan of the open folder placed its canonical root, the assembly gives them the folder's kept
//! breakpoints from the UI state, after taking back those of the folder they kept before. The UI
//! state writes the open folder's as the documents hold them, then the other folders' as they
//! were kept, by the folder as it was opened and each file's path inside it.

use std::path::Path;
use std::sync::Arc;

use gpui::{App, Context};
use hbs_workspace::{
    BREAKPOINT_FOLDERS_MAX, BREAKPOINT_TEXT_MAX, FOLDER_BREAKPOINTS_MAX, FileBreakpoints,
    FolderBreakpoints, KeptFile,
};

use super::{Assembly, folder_root};

impl Assembly {
    /// The project changed: when the scan of the open folder placed its canonical root and the
    /// documents keep another folder's breakpoints (or none), those they keep go back to the
    /// kept list and the open folder's are given to them. Without an open folder they keep
    /// none. While a scan runs nothing changes.
    pub(super) fn follow_breakpoint_folder(&mut self, cx: &mut Context<Self>) {
        let project = self.models.project.read(cx);
        let root = folder_root(&project.state()).cloned();
        let canonical: Option<Arc<Path>> = project.canonical_root().map(Arc::from);
        let held = self.models.documents.read(cx).breakpoint_folder().cloned();
        let files = match (&root, &canonical) {
            (Some(root), Some(canonical)) if held.as_deref() != Some(&**canonical) => self
                .kept_breakpoints
                .iter()
                .find(|kept| *kept.folder == **root)
                .map(|kept| absolute(canonical, kept))
                .unwrap_or_default(),
            (None, _) if held.is_some() => Vec::new(),
            _ => return,
        };
        self.kept_breakpoints = self.kept_now(cx);
        self.kept_folder = root.filter(|_| canonical.is_some());
        self.models.documents.update(cx, |documents, cx| {
            documents.keep_breakpoints_of(canonical, files, cx)
        });
    }

    /// The kept breakpoints of every folder as the UI state writes them: those of
    /// [`Assembly::kept_now`] within the bounds of the UI state. In each folder at most
    /// `FOLDER_BREAKPOINTS_MAX` breakpoints are written, in their order, and none whose line
    /// text is longer than `BREAKPOINT_TEXT_MAX` bytes (the named limit of `hbstudio.md`
    /// 「꾸러미 UXR-W3M」: such a breakpoint lasts until the app ends).
    pub(super) fn kept_to_write(&self, cx: &App) -> Vec<FolderBreakpoints> {
        let mut kept = self.kept_now(cx);
        for folder in &mut kept {
            bound(folder);
        }
        kept.retain(|folder| !folder.files.is_empty());
        kept
    }

    /// The kept breakpoints of every folder as they are now: the folder the documents keep
    /// first, as they hold it (open documents' sets included), then the other kept folders,
    /// each folder once, at most `BREAKPOINT_FOLDERS_MAX`.
    fn kept_now(&self, cx: &App) -> Vec<FolderBreakpoints> {
        let mut kept = self.kept_breakpoints.clone();
        let documents = self.models.documents.read(cx);
        if let (Some(folder), Some(canonical)) = (&self.kept_folder, documents.breakpoint_folder())
        {
            kept.retain(|other| *other.folder != **folder);
            kept.insert(
                0,
                FolderBreakpoints {
                    folder: folder.clone(),
                    files: relative(canonical, documents.folder_breakpoints()),
                },
            );
        }
        kept.retain(|folder| !folder.files.is_empty());
        kept.truncate(BREAKPOINT_FOLDERS_MAX);
        kept
    }
}

/// The kept breakpoints of `kept` with their files below the canonical root `canonical`.
fn absolute(canonical: &Path, kept: &FolderBreakpoints) -> Vec<KeptFile> {
    kept.files
        .iter()
        .map(|file| KeptFile {
            file: Arc::from(canonical.join(&file.path)),
            breakpoints: file.breakpoints.as_slice().into(),
        })
        .collect()
}

/// The files of `files` by their path inside the canonical root `canonical`; a file outside it
/// is not the folder's (the documents keep none such).
fn relative(canonical: &Path, files: Vec<KeptFile>) -> Vec<FileBreakpoints> {
    files
        .into_iter()
        .filter_map(|file| {
            let path = file.file.strip_prefix(canonical).ok()?;
            Some(FileBreakpoints {
                path: Arc::from(path),
                breakpoints: file.breakpoints.to_vec(),
            })
        })
        .collect()
}

/// Keeps the bounds of the UI state in `folder`: the first `FOLDER_BREAKPOINTS_MAX`
/// breakpoints whose line text has at most `BREAKPOINT_TEXT_MAX` bytes; a file left without one
/// is left out.
fn bound(folder: &mut FolderBreakpoints) {
    let mut room = FOLDER_BREAKPOINTS_MAX;
    for file in &mut folder.files {
        file.breakpoints
            .retain(|kept| kept.text.len() <= BREAKPOINT_TEXT_MAX);
        file.breakpoints.truncate(room);
        room -= file.breakpoints.len();
    }
    folder.files.retain(|file| !file.breakpoints.is_empty());
}
