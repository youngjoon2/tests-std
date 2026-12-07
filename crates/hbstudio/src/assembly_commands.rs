//! What the commands of `COMMANDS` and `COMMANDS_PART2` and the entries of `MENU` do
//! (`hbstudio.md` 49.11, 49.21). A command runs after the shell's update, in the main window,
//! which it is given; whether it may run is the registrations' check (`assembly_register.rs`).

use std::path::{Path, PathBuf};

use gpui::{AppContext, Context, Focusable, Window};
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

/// The palette commands of package FX-RES (`src/commands_wave3.rs`): `lib.rs`, which declares
/// the other command tables, is outside that package, so the assembly declares this one.
#[path = "commands_wave3.rs"]
pub(super) mod wave3;

/// The palette commands of package FX-BRK (`src/commands_brk.rs`), the breakpoint list's; read
/// here for the same reason as FX-RES's table. `assembly_run.rs` runs them.
#[path = "commands_brk.rs"]
pub(super) mod brk;

/// The palette command of package FX-PRJ (`src/commands_prj.rs`), the project check of the
/// problems panel; read here for the same reason as FX-RES's table. `assembly_problems.rs`
/// runs it, and the palette's availability check (`assembly_register.rs`) names its id from
/// here (FX-CLEAN: the id is written once).
#[path = "commands_prj.rs"]
pub(super) mod prj;

/// What the command of FX-PRJ does.
#[path = "assembly_problems.rs"]
mod problems;

/// The palette command of package FX-NEWPRJ (FR-GAP-3): the welcome page's `새 프로젝트`. The
/// table is the assembly's own, here, for the same reason as FX-RES's (`lib.rs` is outside the
/// package). The palette's availability check (`assembly_register.rs`) names its id from here:
/// the id is written once (FX-CLEAN's rule).
pub(super) mod newprj {
    /// The system folder window, then the new project wizard, as the welcome page's button
    /// (`Assembly::welcome_action`, `hbstudio.md` 49.22.1).
    pub(crate) const COMMAND_NEW_PROJECT: &str = "hbstudio.project.new_project";
    /// The commands of FX-NEWPRJ, registered after FX-PRJ's.
    pub(crate) const COMMANDS_NEWPRJ: [(&str, hbs_ui::UiPhrase); 1] = [(
        COMMAND_NEW_PROJECT,
        hbs_ui::UiPhrase::new("Project: New project", "프로젝트: 새 프로젝트"),
    )];
}

/// The id of the bench panel (`assembly_register.rs`).
const BENCH_PANEL: &str = "hbstudio.panel.bench";

/// The name the new-document window offers (FR-UXA-58).
const NEW_DOCUMENT_NAME: &str = "new.hbt";

/// `path` with `.hbt` after its name when the name has no extension (FR-UXA-58); a name with
/// any extension is kept as given.
fn with_test_extension(path: PathBuf) -> PathBuf {
    if path.extension().is_some() || path.file_name().is_none() {
        return path;
    }
    let mut name = path
        .file_name()
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_default();
    name.push(".hbt");
    path.with_file_name(name)
}

/// The bench panel's action a command of `COMMANDS_WAVE2` runs; `None` for another id.
pub(super) fn bench_action_of(id: &str) -> Option<hbs_view_bench::BenchAction> {
    use hbs_view_bench::BenchAction as A;
    Some(match id {
        super::menu::BENCH_PAGE => A::OpenDocument,
        crate::COMMAND_BENCH_SETUP => A::Setup,
        crate::COMMAND_BENCH_DISCOVER => A::Discover,
        crate::COMMAND_BENCH_PREFLIGHT => A::Preflight,
        crate::COMMAND_BENCH_CONNECT => A::Connect,
        crate::COMMAND_BENCH_ARM => A::Arm,
        crate::COMMAND_BENCH_KEEP => A::Keep,
        crate::COMMAND_BENCH_SAFE => A::MakeSafe,
        crate::COMMAND_BENCH_PERMIT => A::IssuePermit,
        crate::COMMAND_BENCH_CLOSE => A::Close,
        _ => return None,
    })
}

/// The results panel's action a command of `COMMANDS_WAVE2` or FX-RES's table runs; `None` for
/// another id.
pub(super) fn results_action_of(id: &str) -> Option<hbs_view_results::RecordAction> {
    use crate::commands_part4 as c;
    use hbs_view_results::RecordAction as A;
    use wave3 as w;
    Some(match id {
        c::COMMAND_RESULTS_REMOVE => A::Remove,
        c::COMMAND_RESULTS_CONTINUE => A::Continue,
        c::COMMAND_RESULTS_STEP_OVER => A::StepOver,
        c::COMMAND_RESULTS_STEP_IN => A::StepIn,
        c::COMMAND_RESULTS_STEP_OUT => A::StepOut,
        c::COMMAND_RESULTS_END => A::End,
        c::COMMAND_RESULTS_SOURCE_LINE => A::SourceLine,
        w::COMMAND_RESULTS_START => A::Start,
        w::COMMAND_RESULTS_STEP_BACK => A::StepBack,
        w::COMMAND_RESULTS_FAILURES_ONLY => A::FailuresOnly,
        w::COMMAND_RESULTS_PREVIOUS_FAILURE => A::PreviousFailure,
        w::COMMAND_RESULTS_NEXT_FAILURE => A::NextFailure,
        w::COMMAND_RESULTS_EXPORT_JUNIT => A::ExportJunit,
        w::COMMAND_RESULTS_EXPORT_CSV => A::ExportCsv,
        _ => return None,
    })
}

/// What a system path window answered.
enum Chosen<T> {
    /// A path was chosen.
    Path(T),
    /// The window was closed without a choice: nothing happens (49.19 reading 5).
    Nothing,
    /// The window failed: gpui's text.
    Failed(String),
}

/// Every registered command of the assembly with its title in both languages, in
/// registration order.
pub(super) fn command_titles() -> impl Iterator<Item = (&'static str, hbs_ui::UiPhrase)> {
    COMMANDS
        .into_iter()
        .chain(COMMANDS_PART2)
        .chain(crate::COMMANDS_STAGE3)
        // Register the six Run actions in the menu's operator order (ADR 0054).
        .chain([crate::COMMANDS_STAGE4[0]])
        .chain(super::menu::RUN_SETUPS)
        .chain([crate::COMMANDS_STAGE4[2], crate::COMMANDS_STAGE4[1]])
        .chain(crate::COMMANDS_WAVE2)
        // FX-PRJ: the project check of the problems panel.
        .chain(prj::COMMANDS_PRJ)
        // FX-NEWPRJ: the welcome page's new project.
        .chain(newprj::COMMANDS_NEWPRJ)
        .chain(wave3::COMMANDS_WAVE3)
        .chain(super::stage5::commands())
        // Package UXR-RUN: the direct start and the plan replay by its own name.
        .chain(super::direct::COMMANDS)
        // Package UXR-TEST: the failed tests of the last run again.
        .chain(super::rerun_failed::COMMANDS)
        // Package UXR-NAV: the navigation of `ux.md` 4.9.
        .chain(super::nav::COMMANDS)
        // Package UXR-WORK: the workbench's commands of the shell.
        .chain(super::work::COMMANDS)
        .chain(super::work::OWN_COMMANDS)
        // Package UXR-FIN2: the tab switcher and the close of the other tabs of the shell.
        .chain(super::work::TAB_COMMANDS)
        // Package UXR-W3K: the record walk from a row of the results.
        .chain(super::walk::COMMANDS)
        .chain(brk::COMMANDS_BRK)
        // Package UXR-W3N: the review's source line, the waiting card, the closed conversations.
        .chain(super::w3n::COMMANDS)
        // Package UXR-W3H: a device added to the chosen bench.
        .chain(super::w3h::COMMANDS)
        // Package UXR-W3I: this PC's unattended permits.
        .chain(super::w3i::COMMANDS)
        // Package UXR-W3O: the chosen pack's conformance test.
        .chain(super::w3o::COMMANDS)
        .chain(super::menu::added_commands())
        .chain(super::keys::KEYMAP_COMMANDS)
        .chain(
            super::register::INTERACTION_COMMANDS
                .map(|(id, english, korean)| (id, hbs_ui::UiPhrase::new(english, korean))),
        )
}

/// The title of the command `id` in `lang`; the id itself for an id that is not a registered
/// command (it is shown as its value, never dropped).
pub(super) fn command_title_in(id: &'static str, lang: hbs_ui::UiLanguage) -> &'static str {
    command_titles()
        .find(|(command, _)| *command == id)
        .map_or(id, |(_, title)| title.text(lang))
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
        if self.menu_command(id, context, window, cx)
            || self.test_file_command(id, context, window, cx)
        {
            return;
        }
        if self.wave2_command(id, context, window, cx) {
            return;
        }
        if self.nav_command(id, context, window, cx) {
            return;
        }
        if self.work_command(id, window, cx) || self.own_work_command(id, context, cx) {
            return;
        }
        if self.breakpoint_command(id, window, cx) {
            return;
        }
        if self.project_check_command(id, window, cx) {
            return;
        }
        // Contract change KEY-C: the key commands (`hbstudio.md` KEY-C 4).
        if self.keymap_command(id, cx) {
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
        if self.direct_command(id, context, window, cx) {
            return;
        }
        if id == super::rerun_failed::RERUN_FAILED {
            self.rerun_failed(cx);
            return;
        }
        if self.walk_command(id, cx) {
            return;
        }
        if self.w3n_command(id, window, cx) {
            return;
        }
        if self.w3h_command(id, cx) {
            return;
        }
        if self.w3i_command(id, cx) {
            return;
        }
        if self.w3o_command(id, cx) {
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
            // What the welcome page's button does: its checks, the folder window, the wizard.
            newprj::COMMAND_NEW_PROJECT => {
                self.welcome_action(hbs_view_welcome::WelcomeAction::NewProject, cx)
            }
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
                    Err(error) => self.translated_notice(
                        NoticeLevel::Warning,
                        |lang| {
                            command_failed_text(
                                command_title_in(hbs_shell::PROBLEMS_SHOW, lang),
                                &error.text_in(lang),
                            )
                        },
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

    /// Runs a command of `COMMANDS_WAVE2` or of FX-RES's table; `false` for another id.
    fn wave2_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let panel = match id {
            crate::COMMAND_SHOW_EXPLORER => Some((
                crate::COMMAND_SHOW_EXPLORER,
                super::register::EXPLORER_PANEL,
            )),
            crate::COMMAND_SHOW_OUTLINE => {
                Some((crate::COMMAND_SHOW_OUTLINE, super::register::OUTLINE_PANEL))
            }
            crate::COMMAND_SHOW_COMMAND => {
                Some((crate::COMMAND_SHOW_COMMAND, crate::PANEL_COMMAND))
            }
            crate::COMMAND_SHOW_BENCH => Some((crate::COMMAND_SHOW_BENCH, BENCH_PANEL)),
            crate::COMMAND_SHOW_RUN => Some((crate::COMMAND_SHOW_RUN, crate::PANEL_RUN)),
            crate::COMMAND_SHOW_RESULTS => {
                Some((crate::COMMAND_SHOW_RESULTS, crate::PANEL_RESULTS))
            }
            _ => None,
        };
        if let Some((command, panel)) = panel {
            self.show_panel(command, panel, window, cx);
            return true;
        }
        if let Some(action) = bench_action_of(id) {
            // The same way as the bench panel's button: its handling, its notices.
            if let Some(view) = self.parts.bench.borrow().clone() {
                view.update(cx, |_, cx| cx.emit(action));
            }
            return true;
        }
        if let Some(action) = results_action_of(id) {
            // What the results panel's button does; a refusal is the button's notice.
            let done = self
                .results_view()
                .map(|view| view.update(cx, |v, cx| v.perform(action, cx)));
            // The failure keys work wherever the focus is (contract change UXR-C2, `ux.md` 7
            // 「판정 행과 실패 훑기」): the results come forward, the focus stays.
            if matches!(
                action,
                hbs_view_results::RecordAction::NextFailure
                    | hbs_view_results::RecordAction::PreviousFailure
            ) && matches!(done, Some(Ok(())))
            {
                self.bring_results_forward(cx);
            }
            if let Some(Err(error)) = done {
                let title = command_titles()
                    .find(|(command, _)| *command == id)
                    .map(|(_, title)| title);
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let title = title.map_or(id, |title| title.text(lang));
                        command_failed_text(title, &error.text_in(lang))
                    },
                    cx,
                );
            }
            return true;
        }
        match id {
            crate::COMMAND_OPEN_RECENT => self.open_recent_finder(window, cx),
            // As the status bar's buttons do, after the window's update: the target's question
            // opens in the main window, which this command runs in now.
            crate::COMMAND_PICK_BENCH | crate::COMMAND_PICK_TARGET => {
                let choice = if id == crate::COMMAND_PICK_BENCH {
                    hbs_shell::ContextChoice::Bench
                } else {
                    hbs_shell::ContextChoice::Target
                };
                let weak = cx.weak_entity();
                cx.defer(move |cx| {
                    // `Err` only when the assembly is gone: nothing is left to choose for.
                    let _ = weak.update(cx, |this, cx| this.pick_context(choice, cx));
                });
            }
            crate::COMMAND_FORMAT_DOCUMENT => self.format_document(context, cx),
            crate::COMMAND_CONVERT_LINE_AGAIN => self.convert_line_again(context, cx),
            crate::commands_part4::COMMAND_NEW_TEST => self.choose_new_test(cx),
            crate::COMMAND_CONVERSATION_ATTACH => self.conversation_command(
                hbs_view_conversation::ConversationAction::ChooseAttachments,
                cx,
            ),
            crate::COMMAND_CONVERSATION_CLOSE => {
                self.conversation_command(hbs_view_conversation::ConversationAction::Close, cx)
            }
            _ => return false,
        }
        true
    }

    /// The conversation panel's own action, as its button sends it.
    fn conversation_command(
        &mut self,
        action: hbs_view_conversation::ConversationAction,
        cx: &mut Context<Self>,
    ) {
        if let Some(view) = self.parts.conversation.borrow().clone() {
            view.update(cx, |_, cx| cx.emit(action));
        }
    }

    /// Shows the registered panel `panel` with the focus in it; its refusal is a notice.
    fn show_panel(
        &mut self,
        id: &'static str,
        panel: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        if let Err(error) = shell.update(cx, |shell, cx| {
            shell.activate_panel(panel, true, window, cx)?;
            if panel == crate::PANEL_RESULTS
                && shell.layout().regions[hbs_shell::Region::Bottom.index()].is_some()
                && let Some(view) = self.results_view()
            {
                window.focus(&view.read(cx).focus_handle(cx), cx);
            }
            Ok::<_, ShellError>(())
        }) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| command_failed_text(command_title_in(id, lang), &error.text_in(lang)),
                cx,
            );
        }
    }

    /// `편집기: 문서 정리` (FR-GAP-11): the standard form `hbs fmt` writes, worked out on the
    /// background executor from the active document's text and applied as one undo step. A
    /// text with a syntax or structure error is not changed and the notice says why; a text
    /// in the standard form already is left as it is.
    fn format_document(&mut self, context: &CommandContext, cx: &mut Context<Self>) {
        let Some(id) = context
            .active_tab
            .as_ref()
            .and_then(|tab| self.document_of(tab))
        else {
            return;
        };
        let Some(snapshot) = self.models.documents.read(cx).snapshot(id) else {
            return;
        };
        let text = snapshot.text.clone();
        let revision = snapshot.revision;
        let work = cx.background_spawn(async move { hbs_workspace::standard_form(&text) });
        cx.spawn(async move |this, cx| {
            let patches = work.await;
            // `Err` only when the assembly is gone: no document is left to change.
            let _ = this.update(cx, |this, cx| this.formatted(id, revision, patches, cx));
        })
        .detach();
    }

    /// `편집기: 이 줄 다시 변환` (ADR 0056 decision 9, package CSVD-G): the active test tab's
    /// source converts the `unconverted` line under its caret again. What it changes is one undo
    /// step; what it refuses (another line, a `hold` line, rows that still do not convert) is the
    /// view's notice with its reasons.
    fn convert_line_again(&mut self, context: &CommandContext, cx: &mut Context<Self>) {
        let Some(view) = context
            .active_tab
            .as_ref()
            .and_then(|tab| self.source_view(tab))
        else {
            return;
        };
        if let Err(error) = view.update(cx, |view, cx| view.convert_line_again(cx)) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        command_title_in(crate::COMMAND_CONVERT_LINE_AGAIN, lang),
                        &error.text_in(lang),
                    )
                },
                cx,
            );
        }
    }

    fn formatted(
        &mut self,
        id: hbs_workspace::DocumentId,
        revision: hbs_text::Revision,
        patches: Result<Vec<hbs_text::Patch>, hbs_workspace::FormatRefusal>,
        cx: &mut Context<Self>,
    ) {
        let title = |lang| command_title_in(crate::COMMAND_FORMAT_DOCUMENT, lang);
        let patches = match patches {
            Ok(patches) => patches,
            Err(hbs_workspace::FormatRefusal::HasErrors) => {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let reason = lang.label(
                            "Unavailable (the text has a syntax or structure error)",
                            "쓸 수 없음(글에 문법이나 구조 오류가 있음)",
                        );
                        command_failed_text(title(lang), &reason)
                    },
                    cx,
                );
                return;
            }
        };
        if patches.is_empty() {
            return;
        }
        let edited = self.models.documents.update(cx, |documents, cx| {
            documents.edit(
                id,
                revision,
                &patches,
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
        });
        if let Err(error) = edited {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        title(lang),
                        &hbs_workspace::edit_failure_text_in(
                            &error,
                            crate::text::model_language(lang),
                        ),
                    )
                },
                cx,
            );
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
            self.error_notice(NoticeLevel::Warning, &error, cx);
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
            let action = self.direct_next_action(id, cx);
            self.acting_notice(
                level,
                |lang| menu_refused_text_in(lang, lang.select(english, korean), &error),
                action,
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
        self.system_open_path(false, cx);
    }
    pub(super) fn system_open_file(&mut self, cx: &mut Context<Self>) {
        self.system_open_path(true, cx);
    }
    fn system_open_path(&mut self, file: bool, cx: &mut Context<Self>) {
        let choice = if file {
            hbs_ui::path_window::PathChoice::File
        } else {
            hbs_ui::path_window::PathChoice::Folder
        };
        let answer = cx.prompt_for_paths(hbs_ui::path_window::open_one(
            self.parts.look().language,
            choice,
        ));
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
            let _ = this.update(cx, |this, cx| {
                if file {
                    match chosen {
                        Chosen::Path(path) => {
                            this.open_document(&path, hbs_workspace::NavTarget::Start, cx)
                        }
                        Chosen::Failed(text) => this.translated_notice(
                            NoticeLevel::Error,
                            |lang| {
                                command_failed_text(
                                    command_title_in(super::menu::OPEN_FILE, lang),
                                    &text,
                                )
                            },
                            cx,
                        ),
                        Chosen::Nothing => {}
                    }
                } else {
                    this.folder_chosen(chosen, cx)
                }
            });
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
        self.prompt_new_path(false, cx);
    }

    /// `파일: 새 테스트` (package FX-AUTH, FR-UXA-58): the window of `파일: 새 문서`, and a test
    /// file made with it starts with the skeleton of one test in the window's language
    /// (`hbs_workspace::new_test_skeleton`). While a bench is connected the window is not
    /// opened and a notice says why: the system window would hold the make-safe key (`ux.md`
    /// 2.2), and `파일: 새 문서` asks before it opens.
    fn choose_new_test(&mut self, cx: &mut Context<Self>) {
        if self.new_test_reason(cx).is_some() {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    let reason = lang.label(
                        "Unavailable (bench connected; File: New document asks first)",
                        "쓸 수 없음(벤치 연결 중. 파일: 새 문서는 먼저 물음)",
                    );
                    let title = command_title_in(crate::commands_part4::COMMAND_NEW_TEST, lang);
                    command_failed_text(title, &reason)
                },
                cx,
            );
            return;
        }
        self.prompt_new_path(true, cx);
    }

    /// Why `파일: 새 테스트` does not run now (a bench is connected), in both languages: one
    /// judgment for the command and the AI operation `new_test` (contract 59, 3.2).
    pub(super) fn new_test_reason(&self, cx: &gpui::App) -> Option<hbs_assist::operate::Words> {
        let connected = self
            .models
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        connected.then(|| {
            super::operate::phrase(
                "bench connected; File: New document asks first",
                "벤치 연결 중. 파일: 새 문서는 먼저 물음",
            )
        })
    }

    /// The system window for a new path, opened at the open folder (the system's own place when
    /// no folder is open); with `skeleton`, a test file made starts with the skeleton.
    fn prompt_new_path(&mut self, skeleton: bool, cx: &mut Context<Self>) {
        let state = self.models.project.read(cx).state();
        let directory = folder_root(&state).map_or_else(PathBuf::new, |root| root.to_path_buf());
        // A test is what a new document of this app is: the window offers a test's name, and a
        // name given without an extension gets `.hbt` (FR-UXA-58).
        let answer = cx.prompt_for_new_path(&directory, Some(NEW_DOCUMENT_NAME));
        cx.spawn(async move |this, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(path))) => Chosen::Path(path),
                Ok(Ok(None)) => Chosen::Nothing,
                Ok(Err(error)) => Chosen::Failed(error.to_string()),
                Err(canceled) => Chosen::Failed(canceled.to_string()),
            };
            // `Err` only when the assembly is gone: nothing is left to make the document in.
            let _ = this.update(cx, |this, cx| {
                this.new_document_chosen(chosen, skeleton, cx)
            });
        })
        .detach();
    }

    fn new_document_chosen(
        &mut self,
        chosen: Chosen<PathBuf>,
        skeleton: bool,
        cx: &mut Context<Self>,
    ) {
        let command = if skeleton {
            crate::commands_part4::COMMAND_NEW_TEST
        } else {
            COMMAND_NEW_DOCUMENT
        };
        match chosen {
            // A refusal is the notice the person reads (`create_document` shows it).
            Chosen::Path(path) => {
                let _shown_as_notice =
                    self.create_document(&with_test_extension(path), skeleton, None, cx);
            }
            Chosen::Nothing => {}
            Chosen::Failed(text) => {
                self.translated_notice(
                    NoticeLevel::Error,
                    |lang| command_failed_text(command_title_in(command, lang), &text),
                    cx,
                );
            }
        }
    }

    /// `Documents::create` at `path`; `Created` opens its tab, `CreateFailed` is a notice. With
    /// `skeleton` a test file starts with the skeleton of one test in the window's language
    /// (`Documents::create_with`, FX-AUTH); any other document is empty.
    /// Makes the new document `path` (its tab opens on `DocumentEvent::Created`). A creation the
    /// documents refuse at once is the notice, and its words are given back: an AI operation's
    /// card ends with them (it waits for no event that will not come).
    pub(super) fn create_document(
        &mut self,
        path: &Path,
        skeleton: bool,
        selected: Option<std::sync::Arc<hbs_workspace::HeldPath>>,
        cx: &mut Context<Self>,
    ) -> Result<(), hbs_workspace::CreateError> {
        let test = skeleton && hbs_workspace::kind_of(path) == hbs_workspace::FileKind::Test;
        let language = crate::text::model_language(self.parts.look().language);
        let created = self.models.documents.update(cx, |documents, cx| {
            let initial = test.then(|| hbs_workspace::new_test_skeleton(language));
            documents.create_selected(path, initial, selected, cx)
        });
        if let Err(error) = created {
            self.translated_notice(
                NoticeLevel::Error,
                |lang| create_refused_text_in(lang, path, &error),
                cx,
            );
            return Err(error);
        }
        Ok(())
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
        // A refusal was said in a notice.
        let _ = self.open(&file, NavTarget::Start, Purpose::SettingsFile, None, cx);
    }

    /// The editor commands (`편집기: 찾기`, `편집기: 바꾸기` and the four of part 2): the active
    /// tab's view does what the key does; its refusal is a notice (49.11, 49.21).
    pub(super) fn editor_action(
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
        // Every editor command works on the source the user then sees: a tab that shows
        // another subview shows its source first, with the focus in it (FR-UXA-16).
        let named = context
            .active_tab
            .as_ref()
            .is_some_and(|tab| self.parts.tab_kind(tab).is_some());
        let elsewhere = named && context.active_subview.as_ref() != Some(&self.fixed.view_ids[0]);
        if elsewhere && !self.choose_subview(context, 0, window, cx) {
            return;
        }
        if elsewhere || id == COMMAND_EDITOR_COMPLETIONS {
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

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::{fs, os::windows::fs::symlink_dir, sync::Arc};

    #[gpui::test]
    fn a_new_empty_document_binds_to_the_selected_parent(cx: &mut gpui::TestAppContext) {
        let scratch = hbs_testkit::scratch_dir("selected-parent-EXAMPLE");
        let original = scratch.join("original");
        let other = scratch.join("other");
        let root = scratch.join("project");
        fs::create_dir(&original).unwrap();
        fs::create_dir(&other).unwrap();
        symlink_dir(&original, &root).unwrap();
        let name = root.join("notes.txt");
        let selected = Arc::new(hbs_workspace::HeldPath::open(&name, false).unwrap());
        let folders = hbs_workspace::AppFolders {
            local: scratch.join("local").into(),
            roaming: scratch.join("roaming").into(),
        };
        let app = cx
            .update(|cx| Assembly::start(crate::AppInputs::new(Ok(folders)), cx))
            .unwrap();
        cx.run_until_parked();
        fs::remove_dir(&root).unwrap();
        symlink_dir(&other, &root).unwrap();
        app.update(cx, |a, cx| {
            a.create_document(&name, true, Some(selected.clone()), cx)
        })
        .unwrap();
        cx.run_until_parked();
        app.read_with(cx, |a, cx| {
            let docs = a.models.documents.read(cx);
            let id = docs
                .selected_document(&selected)
                .expect("bound to the checked parent");
            let doc = docs.snapshot(id).unwrap();
            assert_eq!(doc.path.as_ref(), name);
            assert!(doc.dirty && doc.text.as_bytes().is_empty());
        });
        assert!(!original.join("notes.txt").exists() && !other.join("notes.txt").exists());
        drop(selected);
        fs::remove_dir(&root).unwrap();
        fs::remove_dir_all(scratch).unwrap();
    }
}
