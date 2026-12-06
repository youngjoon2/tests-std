//! The file finder's list and its flow (`hbstudio.md` 49.12): one list per scan generation,
//! built on the background executor from `ProjectSnapshot::files()` field by field; `ctrl-p`
//! gives it to the shell, `찾는 중` while the folder is scanned or the list is built; a chosen
//! file goes through the navigator like an explorer row.

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, Context, SharedString, Window};
use hbs_shell::{
    FILE_FINDER, FinderEvent, FinderItem, FinderPosition, FinderQuery, FinderSpec, OneLine,
    ShellError,
};
use hbs_workspace::{
    NavRequest, NavTarget, ProjectEvent, ProjectSnapshot, ProjectState, ScanState,
};

use super::Assembly;
use super::commands::command_title_in;
use crate::notices::NoticeLevel;
use crate::status::one_line;
use crate::text::{command_failed_text, folder_failed_text_in};

/// The finder's list of one scan generation.
pub(super) struct FileList {
    generation: u64,
    root: Arc<Path>,
    items: Arc<[FinderItem]>,
    profiles: Arc<[FinderItem]>,
    benches: Arc<[FinderItem]>,
    /// The relative path of each item, by its id.
    paths: HashMap<SharedString, (Arc<Path>, Option<hbs_workspace::FileKind>)>,
    /// The scan stopped at its entry bound (`ScanState::Truncated`).
    truncated: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FinderKind {
    File,
    Dut,
    Bench,
}
impl FinderKind {
    fn items(self, list: &FileList) -> Arc<[FinderItem]> {
        match self {
            Self::File => list.items.clone(),
            Self::Dut => list.profiles.clone(),
            Self::Bench => list.benches.clone(),
        }
    }
}

/// What the assembly knows of the file finder.
#[derive(Default)]
pub(super) struct FinderState {
    /// The list of the newest generation built.
    built: Option<Arc<FileList>>,
    /// The generation whose list is being built.
    building: Option<u64>,
    /// The finder `FILE_FINDER` is on screen: it was opened and no answer or refusal ended it.
    shown: Option<FinderKind>,
}

/// The finder's list of `snapshot` (49.12): per file of `files()`, the id is the entry's
/// relative path, the label its name and the detail its folder (`None` for the root). It
/// decides nothing about which files are listed. A name with a line break (not a Windows
/// name) is shown with spaces for the breaks, so that no file is left out.
fn build_list(snapshot: &ProjectSnapshot) -> FileList {
    let entries = snapshot.entries();
    let files = snapshot.files();
    let mut items = Vec::with_capacity(files.len());
    let mut profiles = Vec::new();
    let mut benches = Vec::new();
    let mut paths = HashMap::with_capacity(files.len());
    for file in files.iter() {
        // Every file names an entry of its snapshot (`ProjectSnapshot::new` checks).
        let Some(entry) = usize::try_from(file.entry)
            .ok()
            .and_then(|index| entries.get(index))
        else {
            continue;
        };
        let id: SharedString = entry.path.to_string_lossy().into_owned().into();
        let Some(label) = line_of(&file.name).or_else(|| line_of(&id)) else {
            continue;
        };
        let detail = if file.folder.is_empty() {
            None
        } else {
            line_of(&file.folder)
        };
        let item = FinderItem {
            id: id.clone(),
            label,
            detail,
        };
        let is_profile = snapshot.kind(file.entry) == Some(hbs_workspace::FileKind::DutProfile);
        if is_profile {
            profiles.push(item.clone());
        }
        let kind = snapshot.kind(file.entry);
        if kind == Some(hbs_workspace::FileKind::Bench) {
            benches.push(item.clone());
        }
        items.push(item);
        paths.insert(id, (Arc::clone(&entry.path), kind));
    }
    FileList {
        generation: snapshot.generation(),
        root: Arc::clone(snapshot.root()),
        items: items.into(),
        profiles: profiles.into(),
        benches: benches.into(),
        paths,
        truncated: matches!(snapshot.scan(), ScanState::Truncated { .. }),
    }
}

/// `text` as a one-line text, its line breaks made spaces when it has some.
fn line_of(text: &str) -> Option<OneLine> {
    OneLine::new(text.to_owned()).or_else(|| OneLine::new(one_line(text)))
}

impl Assembly {
    /// What the project reports (49.10, 49.12): a root that could not be listed is a notice;
    /// the finder's list follows the scan; the title names the folder.
    pub(super) fn project_event(&mut self, event: &ProjectEvent, cx: &mut Context<Self>) {
        match event {
            ProjectEvent::Changed(state) => {
                if let ProjectState::Failed { root, failure } = &**state {
                    self.translated_notice(
                        NoticeLevel::Error,
                        |lang| folder_failed_text_in(lang, root, failure),
                        cx,
                    );
                }
                self.finder_follows(state, cx);
                self.sync_history(false, cx);
                self.refresh_title(cx);
            }
            ProjectEvent::InputsChanged(_) => {}
        }
    }

    /// A new project state: a new generation's list is built; a finder on screen shows
    /// `찾는 중` while the folder is scanned (49.12).
    fn finder_follows(&mut self, state: &ProjectState, cx: &mut Context<Self>) {
        let fixed = Rc::clone(&self.fixed);
        match state {
            ProjectState::Ready(snapshot) => {
                let generation = snapshot.generation();
                let built = self
                    .finder
                    .built
                    .as_ref()
                    .is_some_and(|list| list.generation == generation);
                if !built && self.finder.building != Some(generation) {
                    self.build_file_list(Arc::clone(snapshot), cx);
                }
            }
            ProjectState::Scanning { .. } => {
                if self.finder.shown.is_some() {
                    self.give_finder_items(Arc::from([]), true, None, cx);
                }
            }
            // The root could not be listed while the finder was up: no list, and the last
            // line says why instead of "no match".
            ProjectState::Failed { .. } => {
                if self.finder.shown.is_some() {
                    self.give_finder_items(
                        Arc::from([]),
                        false,
                        Some(fixed.unreadable.clone()),
                        cx,
                    );
                }
            }
            ProjectState::NoFolder => {
                if self.finder.shown.is_some() {
                    self.give_finder_items(Arc::from([]), false, None, cx);
                }
            }
        }
    }

    /// Builds the list of `snapshot` on the background executor (PF-3).
    fn build_file_list(&mut self, snapshot: Arc<ProjectSnapshot>, cx: &mut Context<Self>) {
        self.finder.building = Some(snapshot.generation());
        let work = cx.background_spawn(async move { build_list(&snapshot) });
        cx.spawn(async move |this, cx| {
            let list = work.await;
            // `Err` only when the assembly is gone: nobody is left to show the list.
            let _ = this.update(cx, |this, cx| this.file_list_built(list, cx));
        })
        .detach();
    }

    /// A list was built. It is kept when its generation is still the project's (a list of an
    /// older scan is dropped) and given to a finder on screen. The list it replaces is let
    /// go on the background executor: it may hold the last handle of a large list.
    fn file_list_built(&mut self, list: FileList, cx: &mut Context<Self>) {
        if self.finder.building == Some(list.generation) {
            self.finder.building = None;
        }
        let current = match &*self.models.project.read(cx).state() {
            ProjectState::Ready(snapshot) => Some(snapshot.generation()),
            _ => None,
        };
        if current != Some(list.generation) {
            cx.background_spawn(async move { drop(list) }).detach();
            return;
        }
        let list = Arc::new(list);
        if let Some(old) = self.finder.built.replace(Arc::clone(&list)) {
            cx.background_spawn(async move { drop(old) }).detach();
        }
        if let Some(kind) = self.finder.shown {
            let incomplete = list.truncated.then(|| self.fixed.truncated.clone());
            self.give_finder_items(kind.items(&list), false, incomplete, cx);
        }
    }

    /// Gives the finder on screen its list; a finder the user closed already drops it
    /// (`FinderNotShown`, `hbs_shell.md` 48.4 item 8).
    fn give_finder_items(
        &mut self,
        items: Arc<[FinderItem]>,
        pending: bool,
        incomplete: Option<OneLine>,
        cx: &mut Context<Self>,
    ) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let id = match self.finder.shown {
            Some(FinderKind::File) => self.fixed.finder.clone(),
            Some(FinderKind::Dut) => self.fixed.dut_finder.clone(),
            Some(FinderKind::Bench) => self.fixed.bench_finder.clone(),
            None => return,
        };
        let given = shell.update(cx, |shell, cx| {
            shell.set_finder_items(&id, items, pending, incomplete, cx)
        });
        match given {
            Ok(()) => {}
            Err(ShellError::FinderNotShown(_)) => self.finder.shown = None,
            Err(error) => self.error_notice(NoticeLevel::Error, &error, cx),
        }
    }

    /// `파일: 파일 찾기` (`Ctrl+P`, 49.12): the finder with the list of the project's
    /// generation, or `pending` while it is scanned or its list is built.
    pub(super) fn open_file_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_project_finder(FinderKind::File, window, cx);
    }

    pub(super) fn open_dut_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_project_finder(FinderKind::Dut, window, cx);
    }

    pub(super) fn show_finder(&self, kind: FinderKind, cx: &mut Context<Self>) {
        let Some(handle) = self.main_window else {
            return;
        };
        let weak = cx.weak_entity();
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = weak.update(cx, |this, cx| this.open_project_finder(kind, window, cx));
            });
        });
    }
    fn open_project_finder(
        &mut self,
        kind: FinderKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let state = self.models.project.read(cx).state();
        let fixed = Rc::clone(&self.fixed);
        let (items, pending, incomplete) = match &*state {
            ProjectState::Ready(snapshot) => match &self.finder.built {
                Some(list) if list.generation == snapshot.generation() => (
                    kind.items(list),
                    false,
                    list.truncated.then(|| fixed.truncated.clone()),
                ),
                _ => (Arc::from([]), true, None),
            },
            ProjectState::Scanning { .. } => (Arc::from([]), true, None),
            // The command is not available then (49.11): the shell asked right before the run.
            ProjectState::NoFolder | ProjectState::Failed { .. } => return,
        };
        let (finder, placeholder, command) = match kind {
            FinderKind::Bench => (
                &fixed.bench_finder,
                &fixed.bench_placeholder,
                "hbstudio.pick-bench",
            ),
            FinderKind::File => (&fixed.finder, &fixed.finder_placeholder, FILE_FINDER),
            FinderKind::Dut => (
                &fixed.dut_finder,
                &fixed.dut_placeholder,
                crate::COMMAND_PICK_DUT,
            ),
        };
        let spec = FinderSpec {
            id: finder.clone(),
            placeholder: placeholder.clone(),
            empty: fixed.finder_empty.clone(),
            items,
            pending,
            incomplete,
        };
        let Some(shell) = self.shell.clone() else {
            return;
        };
        // The file finder takes `이름:줄` (package UXR-NAV, `ux.md` 2.1.2).
        let query = match kind {
            FinderKind::File => FinderQuery::NamesAt,
            FinderKind::Dut | FinderKind::Bench => FinderQuery::Names,
        };
        match shell.update(cx, |shell, cx| {
            shell.open_finder_with(spec, query, window, cx)
        }) {
            Ok(()) => self.finder.shown = Some(kind),
            Err(error) => self.translated_notice(
                NoticeLevel::Warning,
                |lang| command_failed_text(command_title_in(command, lang), &error.text_in(lang)),
                cx,
            ),
        }
    }

    /// `프로젝트: 최근 폴더 열기` (FR-UXA-36, FR-GAP-16): a finder over the recent folders,
    /// the latest first; each row is the folder's name with its whole path.
    pub(super) fn open_recent_finder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let items: Arc<[FinderItem]> = self
            .recent_folders
            .iter()
            .enumerate()
            .filter_map(|(index, folder)| {
                let label = line_of(&super::name_of(folder))?;
                Some(FinderItem {
                    id: index.to_string().into(),
                    label,
                    detail: line_of(&folder.display().to_string()),
                })
            })
            .collect();
        let fixed = Rc::clone(&self.fixed);
        let spec = FinderSpec {
            id: fixed.recent_finder.clone(),
            placeholder: fixed.recent_placeholder.clone(),
            empty: fixed.recent_empty.clone(),
            items,
            pending: false,
            incomplete: None,
        };
        let Some(shell) = self.shell.clone() else {
            return;
        };
        if let Err(error) = shell.update(cx, |shell, cx| shell.open_finder(spec, window, cx)) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        command_title_in(crate::COMMAND_OPEN_RECENT, lang),
                        &error.text_in(lang),
                    )
                },
                cx,
            );
        }
    }

    /// Opens the recent folder at `index` of the list the finder or the welcome page showed;
    /// the project's refusal is a notice, as the system path window's choice is.
    pub(super) fn open_recent(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(folder) = self.recent_folders.get(index).cloned() else {
            return;
        };
        if let Err(error) = self.open_folder(&folder, cx) {
            self.translated_notice(
                NoticeLevel::Error,
                |lang| crate::text::folder_refused_text_in(lang, &folder, &error),
                cx,
            );
        }
    }

    /// The finder's answer (49.12): a chosen file goes to its start through the navigator,
    /// so an open file's tab becomes active (49.4 item 2).
    pub(super) fn finder_event(&mut self, event: &FinderEvent, cx: &mut Context<Self>) {
        // The finders of the navigation (package UXR-NAV).
        if self.nav_finder_event(event, cx) {
            return;
        }
        let (finder, item, at): (_, _, Option<FinderPosition>) = match event {
            FinderEvent::Confirmed { finder, item } => (finder, Some(item), None),
            FinderEvent::ConfirmedAt { finder, item, at } => (finder, Some(item), Some(*at)),
            FinderEvent::Dismissed { finder } => (finder, None, None),
        };
        if *finder == self.fixed.recent_finder {
            if let Some(index) = item.and_then(|item| item.parse::<usize>().ok()) {
                self.open_recent(index, cx);
            }
            return;
        }
        let kind = if *finder == self.fixed.finder {
            FinderKind::File
        } else if *finder == self.fixed.bench_finder {
            FinderKind::Bench
        } else if *finder == self.fixed.dut_finder {
            FinderKind::Dut
        } else {
            return;
        };
        if self.finder.shown != Some(kind) {
            return;
        }
        self.finder.shown = None;
        let Some(item) = item else {
            return;
        };
        if kind != FinderKind::File
            && self
                .models
                .runs
                .read(cx)
                .snapshot()
                .current
                .as_ref()
                .is_some_and(|r| r.phase != hbs_runs::Phase::Ended)
        {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| lang.label("Unavailable (running)", "쓸 수 없음(실행 중)"),
                cx,
            );
            return;
        }
        let Some(list) = self.finder.built.as_ref() else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable (file list changed)",
                        "쓸 수 없음(파일 목록이 바뀜)",
                    )
                },
                cx,
            );
            return;
        };
        let state = self.models.project.read(cx).state();
        if !matches!(state.as_ref(),ProjectState::Ready(snapshot) if snapshot.generation()==list.generation)
        {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable (file list changed)",
                        "쓸 수 없음(파일 목록이 바뀜)",
                    )
                },
                cx,
            );
            return;
        }
        let Some((relative, file_kind)) = list.paths.get(item) else {
            return;
        };
        let path = Arc::<Path>::from(list.root.join(relative.as_ref()));
        match kind {
            FinderKind::Dut if *file_kind == Some(hbs_workspace::FileKind::DutProfile) => {
                self.change_wiring(hbs_shell::ContextChoice::Dut, path, cx);
            }
            // `이름:줄` goes to that place of the file opened; a place it does not have is said
            // (`가려는 자리가 글에 없음`), never a nearer one (package UXR-NAV).
            FinderKind::File => self.models.navigator.update(cx, |navigator, cx| {
                navigator.go_to(
                    NavRequest {
                        path,
                        target: match at {
                            Some(at) => NavTarget::Position {
                                line: at.line,
                                column: at.column,
                                expect: None,
                            },
                            None => NavTarget::Start,
                        },
                    },
                    cx,
                )
            }),
            FinderKind::Bench if *file_kind == Some(hbs_workspace::FileKind::Bench) => {
                self.change_wiring(hbs_shell::ContextChoice::Bench, path, cx);
            }
            FinderKind::Dut | FinderKind::Bench => {}
        }
    }
}
