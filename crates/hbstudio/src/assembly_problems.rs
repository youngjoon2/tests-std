//! The project check from the palette (package FX-PRJ; FR-UXA-45, FR-GAP-19): the command of
//! `src/commands_prj.rs` brings the problems panel forward and runs what its button runs
//! (`ProblemsView::check_project`). The check runs on request only; the panel shows its scope,
//! the input generations it was made with, its freshness and its rows apart from the open
//! documents' live rows (`hbs_view_problems.md` 1.1; `hbstudio.md` 49.31.2).

use gpui::{Context, Window};

use super::super::Assembly;
use super::command_title_in;
use super::prj::COMMAND_PROBLEMS_CHECK_PROJECT;
use crate::notices::NoticeLevel;
use crate::text::command_failed_text;

impl Assembly {
    /// Runs the command of FX-PRJ's table; `false` for another id. The panel comes forward
    /// without taking the focus; a refusal (no folder, a scan that runs, a folder that could not
    /// be listed) is the panel's line and a notice with the same words.
    pub(super) fn project_check_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if id != COMMAND_PROBLEMS_CHECK_PROJECT {
            return false;
        }
        let Some(shell) = self.shell.clone() else {
            return true;
        };
        let shown = shell.update(cx, |shell, cx| {
            shell.activate_panel(crate::PANEL_PROBLEMS, false, window, cx)
        });
        if let Err(error) = shown {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        command_title_in(COMMAND_PROBLEMS_CHECK_PROJECT, lang),
                        &error.text_in(lang),
                    )
                },
                cx,
            );
            return true;
        }
        // The panel follows the analysis; without it there is none (49.22).
        let Some(view) = self.problems_view() else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        command_title_in(COMMAND_PROBLEMS_CHECK_PROJECT, lang),
                        &hbs_schema::language::unavailable(
                            crate::text::model_language(lang),
                            lang.label("pack location unavailable", "팩 자리를 받지 않음"),
                        ),
                    )
                },
                cx,
            );
            return true;
        };
        if let Err(refusal) = view.update(cx, |view, cx| view.check_project(window, cx)) {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    command_failed_text(
                        command_title_in(COMMAND_PROBLEMS_CHECK_PROJECT, lang),
                        &hbs_view_problems::project_refusal_text_in(lang, &refusal),
                    )
                },
                cx,
            );
        }
        true
    }
}
