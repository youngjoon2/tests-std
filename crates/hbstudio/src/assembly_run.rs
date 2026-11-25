//! Assembly of the run settings overlay, panels and history (49.33).
use super::Assembly;
use crate::NoticeLevel;
use gpui::{Context, Entity, Subscription, Window};
use hbs_runs::{Phase, RunId, RunsEvent};
use hbs_shell::{CommandContext, TabId};
use hbs_station::SessionState;
use hbs_view_run::{RunSettingsEvent, RunSettingsView};
use hbs_workspace::{ProjectState, RegistryState};
use std::{path::Path, sync::Arc};

#[derive(Default)]
pub(super) struct Runtime {
    pub dialog: Option<(Entity<RunSettingsView>, Subscription)>,
    history_scan: Option<(u64, Arc<Path>)>,
    last_phase: Option<(RunId, Phase)>,
    reveal_after_close: bool,
}
impl Assembly {
    pub(super) fn register_run_events(&self, cx: &mut Context<Self>) -> Vec<Subscription> {
        // The accepted changes outlive the session (FR-ALL-05). Without app folders the app
        // already says why nothing of the session is kept.
        if let Ok(folders) = &self.folders {
            let file: Arc<Path> = folders
                .local
                .join(hbs_runs::reviewed_input::RECORD_FILE)
                .into();
            self.models
                .runs
                .update(cx, |runs, cx| runs.keep_reviews_in(file, cx));
        }
        let mut subs = vec![cx.subscribe(&self.models.runs, |this, _, event, cx| {
            this.runs_event(event, cx)
        })];
        // The confirmation of Ctrl+Shift+F5 is drawn in the run panel: bring it forward
        // (FR-UXB-4), as a new run does.
        if let Some(panel) = self.run_panel() {
            subs.push(
                cx.subscribe(&panel, |this, _, _: &hbs_view_run::RevealReview, cx| {
                    this.show_run_panel(cx)
                }),
            );
        }
        if let Some(reg) = self.models.registries() {
            subs.push(
                cx.subscribe(reg, |this, _, _: &hbs_workspace::RegistryEvent, cx| {
                    this.sync_history(false, cx)
                }),
            );
        }
        subs
    }
    pub(super) fn open_run_settings(
        &mut self,
        tab: Option<&TabId>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(panel), Some(appearance), Some(shell)) = (
            self.run_panel(),
            self.main_appearance.clone(),
            self.shell.clone(),
        ) else {
            return;
        };
        let services = panel.read(cx).services().clone();
        let doc = tab.and_then(|tab| self.document_of(tab));
        let view = hbs_view_run::create_run_settings(doc, services, appearance, 0, window, cx);
        let subscription = cx.subscribe_in(
            &view,
            window,
            |this, _, _: &RunSettingsEvent, window, cx| this.close_run_settings(window, cx),
        );
        let dialog_id = self.fixed.run_dialog.clone();
        match shell.update(cx, |shell, cx| {
            shell.open_dialog(dialog_id, view.clone(), window, cx)
        }) {
            Ok(()) => self.runtime.dialog = Some((view, subscription)),
            Err(error) => self.error_notice(NoticeLevel::Warning, &error, cx),
        }
    }
    fn close_run_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let id = self.fixed.run_dialog.clone();
        match shell.update(cx, |s, cx| s.close_dialog(&id, window, cx)) {
            Ok(()) => {
                self.runtime.dialog = None;
                if std::mem::take(&mut self.runtime.reveal_after_close)
                    && let Err(e) = shell.update(cx, |s, cx| {
                        s.activate_panel(crate::PANEL_RUN, false, window, cx)
                    })
                {
                    self.error_notice(NoticeLevel::Warning, &e, cx);
                }
            }
            Err(error) => self.error_notice(NoticeLevel::Warning, &error, cx),
        }
    }
    pub(super) fn run_command(
        &mut self,
        id: &str,
        context: &CommandContext,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if id == hbs_shell::RUN_START {
            self.open_run_settings(context.active_tab.as_ref(), window, cx);
            return;
        }
        let Some(panel) = self.run_panel() else {
            return;
        };
        let result = panel.update(cx, |panel, cx| {
            if id == hbs_shell::RUN_STOP {
                panel.stop(window, cx)
            } else {
                panel.rerun(window, cx)
            }
        });
        if let Err(error) = result {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
    }
    fn runs_event(&mut self, event: &RunsEvent, cx: &mut Context<Self>) {
        if let RunsEvent::ReviewRecordFailed { detail } = event {
            let detail = detail.clone();
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| lang.select(detail.english.clone(), detail.korean.clone()),
                cx,
            );
            return;
        }
        let RunsEvent::Changed(s) = event else {
            return;
        };
        let Some(current) = &s.current else {
            return;
        };
        self.track_live_line(current, cx);
        let observed = (current.id, current.phase);
        if self.runtime.last_phase == Some(observed) {
            return;
        }
        let previous = self.runtime.last_phase.replace(observed);
        self.refresh_choices(cx);
        if previous.is_none_or(|(id, _)| id != current.id) {
            if self.runtime.dialog.is_some() {
                self.runtime.reveal_after_close = true;
            } else {
                self.show_run_panel(cx);
            }
        }
        if current.phase == Phase::Ended {
            self.sync_history(true, cx);
            let (Some(outcome), Some(view)) = (&current.outcome, self.results_view()) else {
                return;
            };
            if let (Some(folder), Ok(result)) = (&current.folder, &outcome.results) {
                let shown = self.in_main_window(cx, |_, window, cx| {
                    view.update(cx, |v, cx| {
                        v.show(folder.clone(), result.clone(), window, cx)
                    })
                });
                if let Some(Err(error)) = shown {
                    self.error_notice(NoticeLevel::Error, &error, cx);
                }
            } else {
                let lang = crate::text::model_language(self.parts.look().language);
                let reason = match &outcome.results {
                    Err(error) => {
                        format!("{} · {}", outcome.message_in(lang), error.message_in(lang))
                    }
                    Ok(_) => format!(
                        "{} · {}",
                        outcome.message_in(lang),
                        lang.label("No run record folder", "실행 기록 폴더가 없음")
                    ),
                };
                view.update(cx, |view, cx| view.show_unavailable(reason.into(), cx));
            }
        }
    }
    fn show_run_panel(&mut self, cx: &mut Context<Self>) {
        let result = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(crate::PANEL_RUN, false, window, cx)
            })
        });
        if let Some(Err(e)) = result {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
    }
    pub(super) fn sync_history(&mut self, refresh: bool, cx: &mut Context<Self>) {
        let state = self.models.project.read(cx).state();
        let ProjectState::Ready(project) = state.as_ref() else {
            return;
        };
        let Some(registries) = self.models.registries() else {
            return;
        };
        let registry = registries.read(cx).state();
        let RegistryState::Ready(ready) = registry.as_ref() else {
            return;
        };
        let Some(out) = hbs_workspace::run_folder(project.root(), ready) else {
            return;
        };
        let scan = (project.generation(), out.clone());
        if !refresh && self.runtime.history_scan.as_ref() == Some(&scan) {
            return;
        }
        self.runtime.history_scan = Some(scan);
        if let Err(error) = self
            .models
            .runs
            .update(cx, |runs, cx| runs.read_history(&out, cx))
        {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }
    pub(super) fn abandon_engine(&mut self, cx: &mut Context<Self>) {
        let station = self.models.station.clone();
        if !matches!(
            station.read(cx).snapshot().session,
            SessionState::Idle | SessionState::Ended(_)
        ) && let Err(error) = station.update(cx, |s, cx| s.abandon_session(cx))
        {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }
}
