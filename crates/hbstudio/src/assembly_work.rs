//! The workbench of package UXR-WORK (ADR 0071 decision 5; `ux.md` 1 「패널 옮기기와 영역
//! 최대화」, 2.1.1, 2.1.3, 4.7; `hbstudio.md` 「꾸러미 UXR-WORK」): the shell's commands of the
//! workbench registered with the assembly's, and what the UI state keeps of the workbench.
//!
//! The shell owns the moves and the maximized area (`Shell::run_workbench_command`); the
//! assembly registers their commands so that they stand in the palette with its other
//! commands, and keeps the places in the UI state with the rest.

use std::path::Path;
use std::sync::Arc;

use gpui::{App, Context, Window};
use hbs_shell::{Availability, CommandContext};
use hbs_ui::UiPhrase;
use hbs_workspace::{
    ColumnWidths, EXPANDED_ROWS_MAX, EXPANSION_FOLDERS_MAX, TreeExpansion, UiState,
};

use super::Assembly;
use crate::notices::NoticeLevel;
use crate::text::command_failed_text;

/// The workbench's commands the assembly registers, in registration order.
pub(super) const COMMANDS: [(&str, UiPhrase); 4] = hbs_shell::WORKBENCH_COMMANDS;
/// The shell's tab commands the assembly registers (package UXR-FIN2): the tab switcher both
/// ways and the close of the other tabs.
pub(super) const TAB_COMMANDS: [(&str, UiPhrase); 3] = hbs_shell::TAB_COMMANDS;

/// Whether the workbench's or the tab command `id` can run now; `None` for another id.
pub(super) fn availability(id: &str, context: &CommandContext) -> Option<Availability> {
    hbs_shell::workbench_availability(id, context)
        .or_else(|| hbs_shell::tab_availability(id, context))
}

impl Assembly {
    /// What the loaded UI state gives the workbench (package UXR-WORK): the kept expansions,
    /// the column widths of the results and the run panel. Called once the main window is open,
    /// before the session's folder opens.
    pub(super) fn restore_workbench(&mut self, state: &UiState, cx: &mut Context<Self>) {
        self.expansions = state.expansions.clone();
        // The kept breakpoints (package UXR-W3M): the open folder's go to the documents once its
        // scan placed its canonical root.
        self.kept_breakpoints = state.breakpoints.clone();
        self.follow_breakpoint_folder(cx);
        let ColumnWidths {
            results_history,
            run_summary,
        } = state.columns;
        if let Some(results) = self.results_view() {
            results.update(cx, |view, cx| view.set_history_width(results_history, cx));
        }
        if let Some(run) = self.run_panel() {
            run.update(cx, |panel, cx| panel.set_summary_width(run_summary, cx));
        }
    }

    /// The folder `root` opens in place of `before`: the explorer's rows of `before` are kept
    /// for it, and those kept for `root` come back (`ux.md` 2.1.3 「펼침의 저장」). Without kept
    /// rows the explorer keeps its own.
    pub(super) fn switch_expansion(
        &mut self,
        before: Option<&Path>,
        root: &Path,
        cx: &mut Context<Self>,
    ) {
        let Some(explorer) = self.explorer() else {
            return;
        };
        if let Some(before) = before {
            let rows = explorer.read(cx).expansion_rows(EXPANDED_ROWS_MAX);
            self.keep_expansion(Arc::from(before), rows);
        }
        if let Some(kept) = self.expansions.iter().find(|kept| *kept.folder == *root) {
            let rows = kept.rows.clone();
            explorer.update(cx, |view, cx| view.restore_expansion(&rows, cx));
        }
    }

    /// Keeps `rows` for `folder`, first, each folder once, at most `EXPANSION_FOLDERS_MAX`.
    fn keep_expansion(&mut self, folder: Arc<Path>, rows: Vec<String>) {
        self.expansions.retain(|kept| *kept.folder != *folder);
        self.expansions.insert(0, TreeExpansion { folder, rows });
        self.expansions.truncate(EXPANSION_FOLDERS_MAX);
    }

    /// The expansions to keep (package UXR-WORK): the open folder's rows as the explorer has
    /// them now, first, then those kept for other folders.
    pub(super) fn kept_expansions(&self, cx: &App) -> Vec<TreeExpansion> {
        let mut kept = self.expansions.clone();
        let root = super::folder_root(&self.models.project.read(cx).state()).cloned();
        if let (Some(root), Some(explorer)) = (root, self.explorer()) {
            let rows = explorer.read(cx).expansion_rows(EXPANDED_ROWS_MAX);
            kept.retain(|expansion| *expansion.folder != *root);
            kept.insert(0, TreeExpansion { folder: root, rows });
            kept.truncate(EXPANSION_FOLDERS_MAX);
        }
        kept
    }

    /// The column widths to keep: what a person dragged, `None` where nothing was.
    pub(super) fn kept_columns(&self, cx: &App) -> ColumnWidths {
        ColumnWidths {
            results_history: self
                .results_view()
                .and_then(|view| view.read(cx).history_width()),
            run_summary: self
                .run_panel()
                .and_then(|panel| panel.read(cx).summary_width()),
        }
    }

    /// Runs the workbench's or the tab command `id` through the shell; `false` for another
    /// id. A refusal that comes after the palette's check (the shell changed meanwhile) is a
    /// notice.
    pub(super) fn work_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(&(id, _)) = COMMANDS
            .iter()
            .chain(&TAB_COMMANDS)
            .find(|(command, _)| *command == id)
        else {
            return false;
        };
        let tab = TAB_COMMANDS.iter().any(|(command, _)| *command == id);
        let Some(shell) = self.shell.clone() else {
            return true;
        };
        if let Err(error) = shell.update(cx, |shell, cx| {
            if tab {
                shell.run_tab_command(id, window, cx)
            } else {
                shell.run_workbench_command(id, window, cx)
            }
        }) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        super::commands::command_title_in(id, lang),
                        &error.text_in(lang),
                    )
                },
                cx,
            );
        }
        true
    }
}

/// What the last look at the disk found for an open document (package UXR-WORK, `ux.md` 4.7
/// 「창이 활성이 될 때」): its file holds other bytes, or none is there. A document the disk
/// agrees with has no mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DiskMark {
    Changed,
    Missing,
}

impl DiskMark {
    /// The words of the mark, in `lang`: those of the changed-on-disk question's title and of
    /// a file that is not there.
    pub(super) fn words(self, lang: hbs_ui::UiLanguage) -> &'static str {
        match self {
            DiskMark::Changed => {
                lang.label("File changed on disk", crate::text::CHANGED_ON_DISK_TITLE)
            }
            DiskMark::Missing => lang.label("No file on disk", "디스크에 파일 없음"),
        }
    }
}

/// The most closed tabs kept for `탭: 닫은 탭 다시 열기` in one run ([출발점], package UXR-WORK).
pub(super) const CLOSED_TABS_MAX: usize = 32;

/// The id of `파일: 디스크에서 다시 읽기` and of `탭: 닫은 탭 다시 열기` (`hbs_keymap.md` 12.5).
pub(super) const FILE_RELOAD: &str = "hbstudio.file.reload";
pub(super) const TAB_REOPEN_CLOSED: &str = "hbstudio.tab.reopen_closed";

/// The assembly's own commands of the workbench, in registration order.
pub(super) const OWN_COMMANDS: [(&str, UiPhrase); 2] = [
    (
        TAB_REOPEN_CLOSED,
        UiPhrase::new("Tab: Reopen closed tab", "탭: 닫은 탭 다시 열기"),
    ),
    (
        FILE_RELOAD,
        UiPhrase::new("File: Reload from disk", "파일: 디스크에서 다시 읽기"),
    ),
];

/// A tab closed in this run, for `탭: 닫은 탭 다시 열기`: its file and where its caret was.
#[derive(Clone, Debug)]
pub(super) struct ClosedTab {
    pub(super) path: Arc<Path>,
    pub(super) place: Option<hbs_view_source::ViewPlace>,
}

/// Whether the assembly's own command of the workbench `id` can run now; `None` for another id.
pub(super) fn own_availability(
    id: &str,
    context: &CommandContext,
    closed: usize,
    fixed: &super::register::Fixed,
) -> Option<Availability> {
    match id {
        TAB_REOPEN_CLOSED => Some(if closed > 0 {
            Availability::Available
        } else {
            unavailable("no closed tab", "닫은 탭 없음", fixed)
        }),
        FILE_RELOAD => Some(if context.active_tab.is_some() {
            Availability::Available
        } else {
            Availability::Unavailable(fixed.no_document_tab.clone())
        }),
        _ => None,
    }
}

fn unavailable(
    english: &'static str,
    korean: &'static str,
    fixed: &super::register::Fixed,
) -> Availability {
    Availability::Unavailable(
        hbs_shell::OneLine::bilingual(english, korean).unwrap_or_else(|| fixed.pending.clone()),
    )
}

impl Assembly {
    /// The main window became active (`hbs_shell::WindowActivated`): every open document is
    /// compared with its file once, on the background executor (`ux.md` 4.7 「창이 활성이 될
    /// 때」). Nothing is read again.
    pub(super) fn window_activated(&mut self, cx: &mut Context<Self>) {
        let comparing = self
            .models
            .documents
            .update(cx, |documents, cx| documents.compare_with_disk(None, cx));
        cx.spawn(async move |this, cx| -> Option<()> {
            let found = comparing.await;
            this.update(cx, |assembly, cx| assembly.disk_compared(found, cx))
                .ok()
        })
        .detach();
    }

    /// What the comparison found: a new mark is shown on the tab's tooltip, in the document
    /// item while the document is active, and as one notice whose next action opens the tab;
    /// a document the disk agrees with loses its mark; a file that could not be compared is a
    /// notice and keeps what it had. The text and the undo history do not change.
    fn disk_compared(
        &mut self,
        found: Vec<(
            hbs_workspace::DocumentId,
            Arc<Path>,
            hbs_workspace::DiskComparison,
        )>,
        cx: &mut Context<Self>,
    ) {
        use hbs_workspace::DiskComparison;
        for (id, path, comparison) in found {
            let mark = match comparison {
                DiskComparison::Same => None,
                DiskComparison::Changed { .. } => Some(DiskMark::Changed),
                DiskComparison::Missing => Some(DiskMark::Missing),
                DiskComparison::Failed(failure) => {
                    self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            format!(
                                "{}: {}: {}",
                                lang.label("Could not compare file", "파일을 견주지 못함"),
                                path.display(),
                                hbs_workspace::document_words::system_text_in(
                                    crate::text::model_language(lang),
                                    &failure
                                )
                            )
                        },
                        cx,
                    );
                    continue;
                }
            };
            if self.disk_marks.get(&id).copied() == mark {
                continue;
            }
            match mark {
                Some(mark) => {
                    self.disk_marks.insert(id, mark);
                    self.acting_notice(
                        NoticeLevel::Warning,
                        |lang| format!("{}: {}", mark.words(lang), path.display()),
                        Some(crate::NextAction::OpenFile(Arc::clone(&path))),
                        cx,
                    );
                }
                None => {
                    self.disk_marks.remove(&id);
                }
            }
            self.show_disk_mark(id, cx);
        }
        self.refresh_document_status(cx);
    }

    /// Drops the mark of the document `id`: it was read again, written or closed.
    pub(super) fn forget_disk_mark(
        &mut self,
        id: hbs_workspace::DocumentId,
        cx: &mut Context<Self>,
    ) {
        if self.disk_marks.remove(&id).is_some() {
            self.show_disk_mark(id, cx);
        }
    }

    /// The tooltip line of the document `id`'s tab: its path, and the mark after ` · `.
    fn show_disk_mark(&mut self, id: hbs_workspace::DocumentId, cx: &mut Context<Self>) {
        let (Some(tab), Some(shell)) = (self.tab_of(id), self.shell.clone()) else {
            return;
        };
        let Some(snapshot) = self.models.documents.read(cx).snapshot(id) else {
            return;
        };
        let lang = self.parts.look().language;
        let path = snapshot.path.display().to_string();
        let tooltip = match self.disk_marks.get(&id) {
            Some(mark) => format!("{path} · {}", mark.words(lang)),
            None => path,
        };
        let title = shell
            .read(cx)
            .tabs()
            .iter()
            .find(|info| info.id == tab)
            .map(|info| info.title.clone());
        if let Some(title) = title {
            // The title and the path are one line already: the shell refuses nothing here.
            let _ = shell.update(cx, |shell, cx| {
                shell.set_tab_title(&tab, title, Some(tooltip.into()), cx)
            });
        }
    }

    /// The mark of the active document, for its document item.
    pub(super) fn active_disk_mark(&self, cx: &App) -> Option<DiskMark> {
        let id = self.active_document(cx)?;
        self.disk_marks.get(&id).copied()
    }

    /// Keeps the tab `tab` that closes for `탭: 닫은 탭 다시 열기`: its file, when the document
    /// has one, and its caret. Unsaved text is not kept.
    pub(super) fn keep_closed_tab(&mut self, tab: &hbs_shell::TabId, cx: &App) {
        let Some(id) = self.document_of(tab) else {
            return;
        };
        let documents = self.models.documents.read(cx);
        if documents.saved_text(id).is_none() {
            return;
        }
        let Some(snapshot) = documents.snapshot(id) else {
            return;
        };
        let place = self
            .source_view(tab)
            .and_then(|view| view.read(cx).place(cx));
        self.closed_tabs.push(ClosedTab {
            path: Arc::clone(&snapshot.path),
            place,
        });
        if self.closed_tabs.len() > CLOSED_TABS_MAX {
            self.closed_tabs.remove(0);
        }
        self.parts.closed_tabs.set(self.closed_tabs.len());
    }

    /// Runs the assembly's own command of the workbench `id`; `false` for another id.
    pub(super) fn own_work_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        cx: &mut Context<Self>,
    ) -> bool {
        match id {
            TAB_REOPEN_CLOSED => self.reopen_closed_tab(cx),
            FILE_RELOAD => {
                if let Some(tab) = context.active_tab.clone() {
                    self.reload_from_disk(&tab, cx);
                }
            }
            _ => return false,
        }
        true
    }

    /// Opens the file of the tab closed last that is not open again, with its caret where it
    /// was or, when the text no longer has that place, at the start. A file that does not open
    /// is the notice of a document that did not open. With nothing left to open the command
    /// says so.
    fn reopen_closed_tab(&mut self, cx: &mut Context<Self>) {
        while let Some(closed) = self.closed_tabs.pop() {
            self.parts.closed_tabs.set(self.closed_tabs.len());
            let open = self
                .models
                .documents
                .read(cx)
                .ids()
                .into_iter()
                .filter_map(|id| self.models.documents.read(cx).snapshot(id))
                .any(|snapshot| *snapshot.path == *closed.path);
            if open {
                continue;
            }
            let purpose = super::tabs::Purpose::Reopen(closed.place);
            if let Err(error) = self.open(
                &closed.path,
                hbs_workspace::NavTarget::Start,
                purpose,
                None,
                cx,
            ) {
                let path = Arc::clone(&closed.path);
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| crate::text::open_failed_text_in(lang, &path, &error),
                    cx,
                );
            }
            return;
        }
        self.translated_notice(
            NoticeLevel::Warning,
            |lang| {
                hbs_ui::ui_format!(
                    lang,
                    "{}: Unavailable ({})",
                    "{}: 쓸 수 없음({})",
                    super::commands::command_title_in(TAB_REOPEN_CLOSED, lang),
                    lang.label("no closed tab", "닫은 탭 없음")
                )
            },
            cx,
        );
    }

    /// `파일: 디스크에서 다시 읽기`: compares the active document with its file and asks the
    /// changed-on-disk question (`다시 읽기` / `덮어쓰기` / `취소`), also without unsaved edits; a
    /// file that holds the document's bytes says `쓸 수 없음(디스크의 파일이 같음)` (`ux.md` 4.7).
    fn reload_from_disk(&mut self, tab: &hbs_shell::TabId, cx: &mut Context<Self>) {
        let Some(id) = self.document_of(tab) else {
            return;
        };
        let comparing = self.models.documents.update(cx, |documents, cx| {
            documents.compare_with_disk(Some(&[id]), cx)
        });
        let tab = tab.clone();
        cx.spawn(async move |this, cx| -> Option<()> {
            let found = comparing.await;
            this.update(cx, |assembly, cx| {
                assembly.reload_compared(id, &tab, found, cx)
            })
            .ok()
        })
        .detach();
    }

    fn reload_compared(
        &mut self,
        id: hbs_workspace::DocumentId,
        tab: &hbs_shell::TabId,
        found: Vec<(
            hbs_workspace::DocumentId,
            Arc<Path>,
            hbs_workspace::DiskComparison,
        )>,
        cx: &mut Context<Self>,
    ) {
        use hbs_workspace::{DiskComparison, DiskVersion};
        let title = |lang| super::commands::command_title_in(FILE_RELOAD, lang);
        match found.into_iter().find(|(found, _, _)| *found == id) {
            Some((_, _, DiskComparison::Same)) => self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "{}: Unavailable ({})",
                        "{}: 쓸 수 없음({})",
                        title(lang),
                        lang.label("file on disk is the same", "디스크의 파일이 같음")
                    )
                },
                cx,
            ),
            Some((_, _, DiskComparison::Changed { seen })) => {
                self.ask_disk_question(id, tab, seen.unwrap_or_else(DiskVersion::missing), cx)
            }
            Some((_, _, DiskComparison::Missing)) => {
                self.ask_disk_question(id, tab, DiskVersion::missing(), cx)
            }
            Some((_, path, DiskComparison::Failed(failure))) => self.translated_notice(
                NoticeLevel::Error,
                |lang| {
                    format!(
                        "{}: {}: {}",
                        lang.label("Could not compare file", "파일을 견주지 못함"),
                        path.display(),
                        hbs_workspace::document_words::system_text_in(
                            crate::text::model_language(lang),
                            &failure
                        )
                    )
                },
                cx,
            ),
            // A document created and never saved has no file to compare.
            None => self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    hbs_ui::ui_format!(
                        lang,
                        "{}: Unavailable ({})",
                        "{}: 쓸 수 없음({})",
                        title(lang),
                        DiskMark::Missing.words(lang)
                    )
                },
                cx,
            ),
        }
    }
}
