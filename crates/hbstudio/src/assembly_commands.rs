//! What the commands of `COMMANDS` and `COMMANDS_PART2` and the entries of `MENU` do
//! (`hbstudio.md` 49.11, 49.21). A command runs after the shell's update, in the main window,
//! which it is given; whether it may run is the registrations' check (`assembly_register.rs`).

use std::path::{Path, PathBuf};

use gpui::{Context, Focusable, PathPromptOptions, Window};
use hbs_shell::{CommandContext, FILE_FINDER, SETTINGS_OPEN, ShellError};
use hbs_ui::editor::EditorAction;
use hbs_view_source::SourceViewError;
use hbs_workspace::{NavTarget, SETTINGS_FILE};

use super::tabs::Purpose;
use super::{Assembly, folder_root};
use crate::commands::{
    COMMAND_CLOSE_WINDOW, COMMAND_EDITOR_FIND, COMMAND_EDITOR_REPLACE, COMMAND_NEW_DOCUMENT,
    COMMAND_OPEN_FOLDER, COMMAND_OPEN_SETTINGS_FILE, COMMAND_RESCAN, COMMANDS,
    UNAVAILABLE_NO_FOLDER, UNAVAILABLE_NO_SETTINGS_FOLDER,
};
use crate::commands_part2::{
    COMMAND_EDITOR_COMPLETIONS, COMMAND_EDITOR_NEXT_DIAGNOSTIC, COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC,
    COMMAND_EDITOR_QUICK_FIX, COMMANDS_PART2,
};
use crate::notices::NoticeLevel;
use crate::text::{
    command_failed_text, create_refused_text_in, folder_refused_text_in, menu_refused_text_in,
};

/// What a system path window answered.
enum Chosen<T> {
    /// A path was chosen.
    Path(T),
    /// The window was closed without a choice: nothing happens (49.19 reading 5).
    Nothing,
    /// The window failed: gpui's text.
    Failed(String),
}

/// The title of the command `id` (`COMMANDS`, `COMMANDS_PART2`); the id itself for an id that
/// is not there.
pub(super) fn command_title(id: &'static str) -> &'static str {
    COMMANDS
        .iter()
        .chain(COMMANDS_PART2.iter())
        .chain(crate::COMMANDS_STAGE3.iter())
        .chain(crate::COMMANDS_STAGE4.iter())
        .copied()
        .chain(super::stage5::commands())
        .find(|(command, _)| *command == id)
        .map_or(id, |(_, title)| title)
}

pub(super) fn command_title_in(id: &'static str, lang: hbs_ui::UiLanguage) -> &'static str {
    let english = match id {
        COMMAND_OPEN_FOLDER => "Project: Open folder",
        COMMAND_RESCAN => "Project: Refresh",
        hbs_shell::FILE_FINDER => "File: Find file",
        COMMAND_NEW_DOCUMENT => "File: New document",
        hbs_shell::SETTINGS_OPEN => "Settings: Open settings",
        COMMAND_OPEN_SETTINGS_FILE => "Settings: Open settings file",
        COMMAND_EDITOR_FIND => "Editor: Find",
        COMMAND_EDITOR_REPLACE => "Editor: Replace",
        COMMAND_CLOSE_WINDOW => "Window: Close",
        COMMAND_EDITOR_COMPLETIONS => "Editor: Show completions",
        COMMAND_EDITOR_QUICK_FIX => "Editor: Quick fix",
        COMMAND_EDITOR_NEXT_DIAGNOSTIC => "Editor: Next diagnostic",
        COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC => "Editor: Previous diagnostic",
        crate::COMMAND_VIEW_SOURCE => "View: Source",
        crate::COMMAND_VIEW_STEPS => "View: Steps",
        crate::COMMAND_VIEW_DIAGRAM => "View: Diagram",
        hbs_shell::PROBLEMS_SHOW => "Problems: Show problems",
        crate::COMMAND_PICK_DUT => "Workspace: Choose DUT profile",
        hbs_shell::RUN_START => "Run: Start",
        hbs_shell::RUN_STOP => "Run: Stop",
        hbs_shell::RUN_RERUN => "Run: Rerun last run",
        super::stage5::PACKS => "Packs: Open manager",
        super::stage5::MONITOR => "Bench: Open monitor",
        "shell.debug.continue" => "Debug: Continue",
        "shell.debug.pause" => "Debug: Pause",
        "shell.debug.breakpoint" => "Debug: Toggle breakpoint",
        "shell.debug.over" => "Debug: Step over",
        "shell.debug.in" => "Debug: Step in",
        "shell.debug.out" => "Debug: Step out",
        _ => id,
    };
    lang.label(english, command_title(id))
}
/// The level of a notice for the view's refusal of an editor command. Part 1 keeps package
/// S2-G7's reading (every refusal a failure, `hbstudio.md` 49.19 reading 17). For the four
/// commands of part 2 a refusal by the widget is the one its key reports as `Rejected`, a
/// warning (49.8: a refusal the user can act on, such as no fix under the caret); a view whose
/// document is gone is a failure.
fn refusal_level(id: &str, error: &SourceViewError) -> NoticeLevel {
    let part2 = COMMANDS_PART2.iter().any(|(command, _)| *command == id);
    match error {
        SourceViewError::Editor(_) if part2 => NoticeLevel::Warning,
        _ => NoticeLevel::Error,
    }
}

impl Assembly {
    /// Runs the command `id` (49.11). The shell asked whether it may run right before.
    pub(super) fn run_command_id(
        &mut self,
        id: &str,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.test_file_command(id, context, window, cx) {
            return;
        }
        if id == super::author::COMMAND {
            if let Some(doc) = context
                .active_tab
                .as_ref()
                .and_then(|tab| self.document_of(tab))
            {
                self.open_author(doc, self.author_focus_line(doc, cx), window, cx);
            }
            return;
        }
        if matches!(id, super::assist::CONVERSATION | super::assist::REVIEW) {
            self.show_assist(id, window, cx);
            return;
        }
        if self.stage5_command(id, context, window, cx) {
            return;
        }
        match id {
            hbs_shell::RUN_START | hbs_shell::RUN_STOP | hbs_shell::RUN_RERUN => {
                self.run_command(id, context, window, cx)
            }
            COMMAND_OPEN_FOLDER => self.choose_folder(cx),
            COMMAND_RESCAN => self.rescan(cx),
            FILE_FINDER => self.open_file_finder(window, cx),
            COMMAND_NEW_DOCUMENT => self.choose_new_document(cx),
            SETTINGS_OPEN => self.open_settings_window(cx),
            COMMAND_OPEN_SETTINGS_FILE => self.open_settings_file(cx),
            crate::COMMAND_VIEW_SOURCE => {
                self.choose_subview(context, 0, window, cx);
            }
            crate::COMMAND_VIEW_STEPS => {
                self.choose_subview(context, 1, window, cx);
            }
            crate::COMMAND_VIEW_DIAGRAM => {
                self.choose_subview(context, 2, window, cx);
            }
            crate::COMMAND_PICK_DUT => self.open_dut_finder(window, cx),
            hbs_shell::PROBLEMS_SHOW => {
                let Some(shell) = self.shell.clone() else {
                    return;
                };
                let shown = shell.update(cx, |shell, cx| {
                    shell.activate_panel(crate::PANEL_PROBLEMS, true, window, cx)?;
                    Ok::<_, ShellError>(
                        shell.layout().regions[hbs_shell::Region::Bottom.index()].is_some(),
                    )
                });
                match shown {
                    Ok(true) => {
                        if let Some(panel) = self.problems_view() {
                            window.focus(&panel.read(cx).focus_handle(cx), cx);
                        }
                    }
                    Ok(false) => {}
                    Err(error) => self.notice(
                        NoticeLevel::Warning,
                        command_failed_text(command_title(hbs_shell::PROBLEMS_SHOW), &error),
                        cx,
                    ),
                }
            }
            COMMAND_EDITOR_FIND => self.editor_action(
                context,
                COMMAND_EDITOR_FIND,
                EditorAction::OpenFind,
                window,
                cx,
            ),
            COMMAND_EDITOR_REPLACE => self.editor_action(
                context,
                COMMAND_EDITOR_REPLACE,
                EditorAction::OpenReplace,
                window,
                cx,
            ),
            COMMAND_CLOSE_WINDOW => self.close_window(window, cx),
            COMMAND_EDITOR_COMPLETIONS => self.editor_action(
                context,
                COMMAND_EDITOR_COMPLETIONS,
                EditorAction::ShowCompletions,
                window,
                cx,
            ),
            COMMAND_EDITOR_QUICK_FIX => self.editor_action(
                context,
                COMMAND_EDITOR_QUICK_FIX,
                EditorAction::ShowQuickFixes,
                window,
                cx,
            ),
            COMMAND_EDITOR_NEXT_DIAGNOSTIC => self.editor_action(
                context,
                COMMAND_EDITOR_NEXT_DIAGNOSTIC,
                EditorAction::NextDiagnostic,
                window,
                cx,
            ),
            COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC => self.editor_action(
                context,
                COMMAND_EDITOR_PREVIOUS_DIAGNOSTIC,
                EditorAction::PreviousDiagnostic,
                window,
                cx,
            ),
            // Every id registered by the three command tables is handled above.
            _ => {}
        }
    }

    fn choose_subview(
        &mut self,
        context: &CommandContext,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (Some(tab), Some(shell)) = (&context.active_tab, self.shell.clone()) else {
            return false;
        };
        let subview = &self.fixed.view_ids[index];
        if let Err(error) =
            shell.update(cx, |shell, cx| shell.set_subview(tab, subview, window, cx))
        {
            self.notice(NoticeLevel::Warning, error.to_string(), cx);
            return false;
        }
        true
    }

    /// A menu entry runs its command as the palette does (49.11). A command that does not
    /// run is a notice: a warning when it cannot run now, else a failure.
    pub(super) fn run_menu(
        &mut self,
        english: &str,
        korean: &str,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        if let Err(error) = shell.update(cx, |shell, cx| shell.run_command(id, window, cx)) {
            let level = match error {
                ShellError::Unavailable { .. } => NoticeLevel::Warning,
                _ => NoticeLevel::Error,
            };
            self.translated_notice(
                level,
                |lang| menu_refused_text_in(lang, lang.select(english, korean), &error),
                cx,
            );
        }
    }

    /// `프로젝트: 폴더 열기`: the system path window for one folder, then `open_folder`.
    pub(super) fn choose_folder(&mut self, cx: &mut Context<Self>) {
        if !self.before_path(super::bench::PathPurpose::Folder, cx) {
            self.system_folder(cx);
        }
    }
    pub(super) fn system_folder(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn(async move |this, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(paths))) => match paths.into_iter().next() {
                    Some(path) => Chosen::Path(path),
                    None => Chosen::Nothing,
                },
                Ok(Ok(None)) => Chosen::Nothing,
                Ok(Err(error)) => Chosen::Failed(error.to_string()),
                Err(canceled) => Chosen::Failed(canceled.to_string()),
            };
            // `Err` only when the assembly is gone: nothing is left to open the folder in.
            let _ = this.update(cx, |this, cx| this.folder_chosen(chosen, cx));
        })
        .detach();
    }

    fn folder_chosen(&mut self, chosen: Chosen<PathBuf>, cx: &mut Context<Self>) {
        match chosen {
            Chosen::Path(path) => {
                if let Err(error) = self.open_folder(&path, cx) {
                    self.translated_notice(
                        NoticeLevel::Error,
                        |lang| folder_refused_text_in(lang, &path, &error),
                        cx,
                    );
                }
            }
            Chosen::Nothing => {}
            Chosen::Failed(text) => {
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| command_failed_text(command_title_in(COMMAND_OPEN_FOLDER, lang), &text),
                    cx,
                );
            }
        }
    }

    /// `프로젝트: 새로 고침`: `Project::rescan`.
    fn rescan(&mut self, cx: &mut Context<Self>) {
        let rescanned = self
            .models
            .project
            .update(cx, |project, cx| project.rescan(cx));
        if rescanned.is_err() {
            // `NoFolder`, the one refusal: the check said so before the run.
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    let reason = hbs_ui::ui_format!(
                        lang,
                        "Unavailable ({})",
                        "쓸 수 없음({})",
                        lang.label("No open folder", UNAVAILABLE_NO_FOLDER)
                    );
                    command_failed_text(command_title_in(COMMAND_RESCAN, lang), &reason)
                },
                cx,
            );
        }
    }

    /// `파일: 새 문서`: the system window for a new path, opened at the open folder (the
    /// system's own place when no folder is open), then `Documents::create` (49.11).
    fn choose_new_document(&mut self, cx: &mut Context<Self>) {
        if !self.before_path(super::bench::PathPurpose::Document, cx) {
            self.system_new_document(cx);
        }
    }
    pub(super) fn system_new_document(&mut self, cx: &mut Context<Self>) {
        let state = self.models.project.read(cx).state();
        let directory = folder_root(&state).map_or_else(PathBuf::new, |root| root.to_path_buf());
        let answer = cx.prompt_for_new_path(&directory, None);
        cx.spawn(async move |this, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(path))) => Chosen::Path(path),
                Ok(Ok(None)) => Chosen::Nothing,
                Ok(Err(error)) => Chosen::Failed(error.to_string()),
                Err(canceled) => Chosen::Failed(canceled.to_string()),
            };
            // `Err` only when the assembly is gone: nothing is left to make the document in.
            let _ = this.update(cx, |this, cx| this.new_document_chosen(chosen, cx));
        })
        .detach();
    }

    fn new_document_chosen(&mut self, chosen: Chosen<PathBuf>, cx: &mut Context<Self>) {
        match chosen {
            Chosen::Path(path) => self.create_document(&path, cx),
            Chosen::Nothing => {}
            Chosen::Failed(text) => {
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| command_failed_text(command_title_in(COMMAND_NEW_DOCUMENT, lang), &text),
                    cx,
                );
            }
        }
    }

    /// `Documents::create` at `path`; `Created` opens its tab, `CreateFailed` is a notice.
    fn create_document(&mut self, path: &Path, cx: &mut Context<Self>) {
        let created = self
            .models
            .documents
            .update(cx, |documents, cx| documents.create(path, cx));
        if let Err(error) = created {
            self.translated_notice(
                NoticeLevel::Error,
                |lang| create_refused_text_in(lang, path, &error),
                cx,
            );
        }
    }

    /// `설정: 설정 파일 열기` and the settings window's `설정 파일 열기` (49.5 item 6, 49.13):
    /// `settings.toml` of the roaming folder as a document of the main window.
    pub(super) fn open_settings_file(&mut self, cx: &mut Context<Self>) {
        let file = match &self.folders {
            Ok(folders) => folders.roaming.join(SETTINGS_FILE),
            Err(_) => {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let reason = hbs_ui::ui_format!(
                            lang,
                            "Unavailable ({})",
                            "쓸 수 없음({})",
                            lang.label("Settings folder unknown", UNAVAILABLE_NO_SETTINGS_FOLDER)
                        );
                        command_failed_text(
                            command_title_in(COMMAND_OPEN_SETTINGS_FILE, lang),
                            &reason,
                        )
                    },
                    cx,
                );
                return;
            }
        };
        self.open(&file, NavTarget::Start, Purpose::SettingsFile, cx);
    }

    /// The editor commands (`편집기: 찾기`, `편집기: 바꾸기` and the four of part 2): the active
    /// tab's view does what the key does; its refusal is a notice (49.11, 49.21).
    fn editor_action(
        &mut self,
        context: &CommandContext,
        id: &'static str,
        action: EditorAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The check said a document tab is active; every document tab is in the tab map.
        let Some(view) = context
            .active_tab
            .as_ref()
            .and_then(|tab| self.source_view(tab))
        else {
            return;
        };
        if id == COMMAND_EDITOR_COMPLETIONS {
            let named = context
                .active_tab
                .as_ref()
                .is_some_and(|tab| self.parts.subviews.borrow().contains_key(tab));
            if named && !self.choose_subview(context, 0, window, cx) {
                return;
            }
            window.focus(&view.read(cx).focus_handle(cx), cx);
        }
        if let Err(error) = view.update(cx, |view, cx| view.perform(action, window, cx)) {
            self.translated_notice(
                refusal_level(id, &error),
                |lang| command_failed_text(command_title_in(id, lang), &error.text_in(lang)),
                cx,
            );
        }
    }

    /// `창: 닫기` and the menu's `종료`: the shell's window close (49.6, 49.11).
    fn close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        if let Err(error) = shell.update(cx, |shell, cx| shell.request_close_window(window, cx)) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        command_title_in(COMMAND_CLOSE_WINDOW, lang),
                        &error.text_in(lang),
                    )
                },
                cx,
            );
        }
    }
}
