//! Assembly of the run settings overlay, panels and history (49.33).
use super::Assembly;
use crate::NoticeLevel;
use gpui::{Context, Entity, Focusable, Subscription, Window};
use hbs_runs::{Phase, RunId, RunsEvent};
use hbs_shell::{CommandContext, TabId};
use hbs_station::SessionState;
use hbs_view_run::{RunSettingsEvent, RunSettingsView};
use hbs_workspace::{ProjectState, RegistryState};
use std::{path::Path, sync::Arc};

#[derive(Default)]
pub(super) struct Runtime {
    pub dialog: Option<(Entity<RunSettingsView>, Subscription)>,
    /// The run settings stepped aside for the system path window's warning while a bench is
    /// connected (FX-START, `fix.md` R2): they come back when the warning is answered.
    aside: Option<(Entity<RunSettingsView>, Subscription)>,
    history_scan: Option<(u64, Arc<Path>)>,
    last_phase: Option<(RunId, Phase)>,
    reveal_after_close: bool,
    /// The shell's answers to the breakpoint list's remove-all question, taken from the first
    /// question on (FX-BRK).
    breakpoint_answers: Option<Subscription>,
    /// A plan replay is being made on the background executor (FX-REPLAY).
    pub(super) replay_opening: bool,
    /// The record the results view shows and where its walk stands, as last seen: a move of
    /// that walk takes the debug keys from a plan replay (FX-REPLAY).
    walked: Option<(
        Arc<hbs_view_results::ShownRecord>,
        hbs_runs::debug::RecordedPoint,
    )>,
    /// The roles of the current simulation run's plan, found once per run (FX-SIMMON): the
    /// run's engine session and id, and the roles with their types (`None`: no plan of the run's
    /// own bytes was open).
    pub(super) monitor_roles: Option<super::stage5::KnownRoles>,
    /// What the explorer's last verdicts were judged from (package UXR-TEST).
    pub(super) marks: super::marks::MarksState,
    /// The open record walk's following in the source (package UXR-W3K).
    pub(super) walk: super::walk::WalkFollow,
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
        // FX-LIVE: the app shows a run panel, so its debug starts ask for the inspection of each
        // halt, which the panel shows (what the run holds, its targets and observers), and with
        // it the names of the halt's place and what stopped a halt at a failure (UXR-W3J).
        if self.run_panel().is_some() {
            self.models.runs.update(cx, |runs, _| {
                runs.inspect_debug_halts();
                runs.name_debug_halts();
            });
        }
        // The confirmation of Ctrl+Shift+F5 is drawn in the run panel: bring it forward
        // (FR-UXB-4), as a new run does.
        if let Some(panel) = self.run_panel() {
            subs.push(
                cx.subscribe(&panel, |this, _, _: &hbs_view_run::RevealReview, cx| {
                    this.show_run_panel(cx)
                }),
            );
            // A running round shows its loop's total, from the plan of the run's own bytes
            // (FR-GAP-20 (3)): the panel has no plan of its own.
            let services = panel.read(cx).services().clone();
            panel.update(cx, |panel, cx| {
                panel.set_loop_rounds(
                    std::rc::Rc::new(move |request, step, cx| {
                        loop_rounds(&services, request, step, cx)
                    }),
                    cx,
                )
            });
        }
        // The breakpoint list (FX-BRK): its row's line is shown in the source with the caret on
        // it, and its remove-all question is the shell's, answered back to the list.
        if let Some(panel) = self.run_panel() {
            let list = panel.read(cx).breakpoints();
            subs.push(cx.subscribe(
                &list,
                |this, _, e: &hbs_view_run::BreakpointListEvent, cx| match e {
                    hbs_view_run::BreakpointListEvent::GoTo { document, line } => {
                        this.go_to_breakpoint(*document, *line, cx);
                    }
                    hbs_view_run::BreakpointListEvent::GoToFile { file, line, text } => {
                        this.go_to_kept_breakpoint(file, *line, text.clone(), cx);
                    }
                    hbs_view_run::BreakpointListEvent::Notice(_) => {}
                },
            ));
            subs.push(cx.subscribe(
                &list,
                |this, list, e: &hbs_view_run::BreakpointPrompt, cx| {
                    this.ask_remove_all(list, e, cx)
                },
            ));
        }
        // The plan replay of the run panel (FX-REPLAY): its place is revealed and marked in the
        // document's views. A move of the results view's record walk ends the replay: the
        // position is the record's then, as it is a run's once a run starts. Since contract
        // change UXR-C4 an open walk ends it (the two are never open together) and the walk's
        // line follows in the source (package UXR-W3K).
        if let Some(panel) = self.run_panel() {
            subs.push(
                cx.subscribe(&panel, |this, _, _: &hbs_view_run::ReplayChanged, cx| {
                    this.plan_replay_changed(cx)
                }),
            );
        }
        if let Some(results) = self.results_view() {
            subs.push(cx.observe(&results, |this, results, cx| {
                let frame = results.read(cx).frame();
                let now = frame.shown.clone().zip(frame.position.clone());
                let moved = match (&this.runtime.walked, &now) {
                    (Some((shown, at)), Some((now_shown, now_at))) => {
                        Arc::ptr_eq(shown, now_shown) && at != now_at
                    }
                    _ => false,
                };
                this.runtime.walked = now;
                let open = results.read(cx).walk_open();
                if (moved || open)
                    && let Some(panel) = this.run_panel()
                    && panel.read(cx).replay().is_some()
                {
                    panel.update(cx, |panel, cx| panel.end_replay(cx));
                }
                this.follow_walk(cx);
            }));
        }
        // [결과 보기] of a finished run brings the results panel forward (FX-RES, FR-UXB-33);
        // the results view already shows that run's record (`runs_event`).
        if let Some(panel) = self.run_panel() {
            subs.push(
                cx.subscribe(&panel, |this, _, _: &hbs_view_run::ShowResults, cx| {
                    this.show_results_panel(cx)
                }),
            );
        }
        // A record's export opens the system path window: while a bench is connected the view
        // first says that the make-safe key does nothing while it is open, as the assembly does
        // before its own path windows (`assembly_bench.rs`, FX-RES).
        if let Some(results) = self.results_view() {
            let station = self.models.station.clone();
            results.update(cx, |view, _| {
                view.set_path_guard(std::rc::Rc::new(move |cx| {
                    station.read(cx).snapshot().bench.connection.is_some()
                }))
            });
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
        // The file of an image override is chosen in the system path window (FX-START).
        cx.subscribe(
            &view,
            |this, view, wanted: &hbs_view_run::ImageFileWanted, cx| {
                this.choose_image_file(view, wanted.name.clone(), cx)
            },
        )
        .detach();
        let dialog_id = self.fixed.run_dialog.clone();
        match shell.update(cx, |shell, cx| {
            shell.open_dialog(dialog_id, view.clone(), window, cx)
        }) {
            Ok(()) => self.runtime.dialog = Some((view, subscription)),
            Err(error) => self.error_notice(NoticeLevel::Warning, &error, cx),
        }
    }
    /// The system path window for the file of the image override `name` (FX-START, FR-FNB-27);
    /// the file chosen goes to the run settings. While a bench is connected the window opens
    /// only after the warning the assembly gives before every path window then
    /// (`assembly_bench.rs`, `PathPurpose::Image`): the make-safe key does nothing while it is
    /// open (49.13, `fix.md` R2). The warning is a question of the main window's one overlay,
    /// which the run settings hold: they step aside for it and come back when it is answered
    /// ([`Assembly::run_settings_back`]).
    fn choose_image_file(
        &mut self,
        view: Entity<RunSettingsView>,
        name: hbs_schema::Name,
        cx: &mut Context<Self>,
    ) {
        let connected = self
            .models
            .station
            .read(cx)
            .snapshot()
            .bench
            .connection
            .is_some();
        if !connected {
            self.image_file(view, name, cx);
            return;
        }
        let id = self.fixed.run_dialog.clone();
        match self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.close_dialog(&id, w, cx))
        }) {
            Some(Ok(())) => self.runtime.aside = self.runtime.dialog.take(),
            Some(Err(error)) => {
                self.error_notice(NoticeLevel::Warning, &error, cx);
                return;
            }
            None => {
                self.translated_notice(
                    NoticeLevel::Warning,
                    |lang| lang.label("Unavailable (no main window)", "쓸 수 없음(주 창 없음)"),
                    cx,
                );
                return;
            }
        }
        if !self.before_path(super::bench::PathPurpose::Image(view, name), cx) {
            // The bench went between the two looks: no warning, the settings come back.
            self.run_settings_back(cx);
        }
    }
    /// The run settings that stepped aside for a warning come back (`fix.md` R2).
    pub(super) fn run_settings_back(&mut self, cx: &mut Context<Self>) {
        let Some((view, subscription)) = self.runtime.aside.take() else {
            return;
        };
        let id = self.fixed.run_dialog.clone();
        let shown = view.clone();
        match self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.open_dialog(id, shown, w, cx))
        }) {
            Some(Ok(())) => self.runtime.dialog = Some((view, subscription)),
            Some(Err(error)) => self.error_notice(NoticeLevel::Warning, &error, cx),
            None => self.translated_notice(
                NoticeLevel::Warning,
                |lang| lang.label("Unavailable (no main window)", "쓸 수 없음(주 창 없음)"),
                cx,
            ),
        }
    }
    /// The system path window of [`Assembly::choose_image_file`], with no warning before it.
    pub(super) fn image_file(
        &mut self,
        view: Entity<RunSettingsView>,
        name: hbs_schema::Name,
        cx: &mut Context<Self>,
    ) {
        let answer = self.one_file_window(cx);
        cx.spawn(async move |this, cx| {
            let chosen = answer.await;
            // `Err` only when the assembly is gone: nothing is left to take the file.
            let _ = this.update(cx, |this, cx| match chosen {
                Some(Ok(path)) => {
                    let set = view.update(cx, |v, cx| v.set_image(name, Arc::from(path), cx));
                    if let Err(error) = set {
                        this.error_notice(NoticeLevel::Warning, &error, cx);
                    }
                }
                Some(Err((english, korean))) => this.translated_notice(
                    NoticeLevel::Warning,
                    |lang| {
                        let detail = lang.label(english, korean);
                        hbs_ui::ui_format!(
                            lang,
                            "Image file · Unavailable ({detail})",
                            "이미지 파일 · 쓸 수 없음({detail})"
                        )
                    },
                    cx,
                ),
                None => {}
            });
        })
        .detach();
    }
    /// The system's open window for one file (the image of the run settings; an agent path of
    /// the settings window, package UXR-W3N): the chosen path, nothing for a window closed
    /// without a choice, or why the window failed in both languages. The window's failure is
    /// said in the window's language: the platform's own text of it is in one language and is
    /// not shown (FX-START report).
    pub(super) fn one_file_window(
        &self,
        cx: &mut Context<Self>,
    ) -> impl std::future::Future<
        Output = Option<Result<std::path::PathBuf, (&'static str, &'static str)>>,
    > + use<> {
        let answer = cx.prompt_for_paths(hbs_ui::path_window::open_one(
            self.parts.look().language,
            hbs_ui::path_window::PathChoice::File,
        ));
        async move {
            match answer.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next().map(Ok),
                Ok(Ok(None)) => None,
                Ok(Err(_)) => Some(Err((
                    "the system path window failed",
                    "시스템 경로 창이 실패함",
                ))),
                Err(_) => Some(Err((
                    "the system path window gave no answer",
                    "시스템 경로 창이 답하지 않음",
                ))),
            }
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
        // With no run in progress, `Shift+F5` closes the open record walk (contract change
        // UXR-C4, `ux.md` 7.2). The walk and a plan replay are never open together.
        if id == hbs_shell::RUN_STOP
            && super::stage5::closes_walk(&self.models, &self.parts, cx)
            && let Some(results) = self.results_view()
        {
            results.update(cx, |view, cx| view.close_walk(cx));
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
    /// A command of FX-BRK's table (`commands_brk.rs`); `false` for another id. The show
    /// command brings the run panel forward with the focus in its breakpoint list; the others do
    /// what the list's key does, and a refusal is a notice with the list's reason.
    pub(super) fn breakpoint_command(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        use super::commands::brk;
        if !brk::COMMANDS_BRK.iter().any(|(command, _)| *command == id) {
            return false;
        }
        let title = super::commands::command_titles()
            .find(|(command, _)| *command == id)
            .map(|(_, title)| title);
        let Some(panel) = self.run_panel() else {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    let title = title.map_or(id, |title| title.text(lang));
                    crate::text::command_failed_text(
                        title,
                        &lang.label("Unavailable (no run panel)", "쓸 수 없음(실행 패널 없음)"),
                    )
                },
                cx,
            );
            return true;
        };
        let list = panel.read(cx).breakpoints();
        let done = match brk::action_of(id) {
            Some(action) => list.update(cx, |list, cx| list.perform(action, cx)),
            None => match self.shell.clone().map(|shell| {
                shell.update(cx, |s, cx| {
                    s.activate_panel(crate::PANEL_RUN, true, window, cx)
                })
            }) {
                Some(Err(error)) => {
                    self.error_notice(NoticeLevel::Warning, &error, cx);
                    return true;
                }
                _ => {
                    panel.update(cx, |panel, cx| {
                        panel.select_tab(hbs_view_run::PanelTab::Breakpoints, cx)
                    });
                    let handle = list.read(cx).focus_handle(cx);
                    window.focus(&handle, cx);
                    Ok(())
                }
            },
        };
        if let Err(error) = done {
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    let title = title.map_or(id, |title| title.text(lang));
                    crate::text::command_failed_text(title, &error.text(lang))
                },
                cx,
            );
        }
        true
    }
    /// The breakpoint list's row: its document in the source with the caret on its line, and the
    /// focus there. A person's move ends a reveal of the run's halted line that is still opening,
    /// as any navigation does (`open_document`).
    fn go_to_breakpoint(
        &mut self,
        document: hbs_workspace::DocumentId,
        line: hbs_text::LineId,
        cx: &mut Context<Self>,
    ) {
        self.live_line.supersede();
        self.line_navigation.latest = None;
        if let Err(error) =
            self.try_show_document(document, &hbs_workspace::NavTarget::Line(line), true, cx)
        {
            self.error_notice(NoticeLevel::Warning, &error, cx);
            return;
        }
        if let Some(view) = self.tab_of(document).and_then(|tab| self.source_view(&tab)) {
            self.in_main_window(cx, |_, window, cx| {
                let handle = view.focus_handle(cx);
                window.focus(&handle, cx);
            });
        }
    }
    /// Opens the file of a kept breakpoint whose document is not open (package UXR-W3M) with
    /// the caret on its kept line, as a navigation does: the document takes its kept
    /// breakpoints when it opens, and a line that no longer holds the kept text is said
    /// (`가려는 자리가 글에 없음` or the changed line, `ux.md` 4.9), never a nearer one.
    fn go_to_kept_breakpoint(
        &mut self,
        file: &std::path::Path,
        line: u32,
        text: std::sync::Arc<str>,
        cx: &mut Context<Self>,
    ) {
        self.live_line.supersede();
        self.line_navigation.latest = None;
        let target = hbs_workspace::NavTarget::Position {
            line,
            column: None,
            expect: Some(text),
        };
        if let Err(error) = self.open(file, target, super::tabs::Purpose::Navigate, None, cx) {
            let path: std::sync::Arc<std::path::Path> = std::sync::Arc::from(file);
            self.translated_notice(
                NoticeLevel::Error,
                |lang| crate::text::open_failed_text_in(lang, &path, &error),
                cx,
            );
        }
    }
    /// Shows the breakpoint list's remove-all question in the shell; its answer goes back to the
    /// list. A question the shell cannot show is answered "cancel" with a notice.
    fn ask_remove_all(
        &mut self,
        list: Entity<hbs_view_run::BreakpointList>,
        prompt: &hbs_view_run::BreakpointPrompt,
        cx: &mut Context<Self>,
    ) {
        let Some(shell) = self.shell.clone() else {
            list.update(cx, |l, cx| l.answer_remove_all(&prompt.id, 0, cx));
            return;
        };
        if self.runtime.breakpoint_answers.is_none() {
            let answers = list.clone();
            self.runtime.breakpoint_answers = Some(cx.subscribe(
                &shell,
                move |_, _, event: &hbs_shell::PromptEvent, cx| {
                    let hbs_shell::PromptEvent::Answered { id, choice } = event;
                    answers.update(cx, |l, cx| l.answer_remove_all(id, *choice, cx));
                },
            ));
        }
        let asked = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| {
                s.open_prompt(prompt.id.clone(), prompt.spec.clone(), window, cx)
            })
        });
        if !matches!(asked, Some(Ok(()))) {
            list.update(cx, |l, cx| l.answer_remove_all(&prompt.id, 0, cx));
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Unavailable (could not open the question to remove all breakpoints)",
                        "쓸 수 없음(중단점 모두 지우기 확인 창을 열 수 없음)",
                    )
                },
                cx,
            );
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
        // The start of a run closes the open record walk (contract change UXR-C4, `ux.md` 7.2):
        // the keys walk the run.
        if previous.is_none_or(|(id, _)| id != current.id)
            && current.phase != Phase::Ended
            && let Some(results) = self.results_view()
        {
            results.update(cx, |view, cx| view.close_walk(cx));
        }
        if previous.is_none_or(|(id, _)| id != current.id) {
            if self.runtime.dialog.is_some() {
                self.runtime.reveal_after_close = true;
            } else {
                self.show_run_panel(cx);
            }
        }
        if current.phase == Phase::Ended {
            self.sync_history(true, cx);
            self.show_ended_record(current, cx);
            // Contract change UXR-C2 (`ux.md` 7 「실행이 끝난 뒤」): a run watched to an unclean end
            // brings the results forward, the focus where it is; a clean end changes no panel.
            // A series ends once, after its last run.
            let unclean = |run: &hbs_runs::RunView| {
                run.outcome
                    .as_deref()
                    .is_some_and(hbs_view_run::ended_unclean)
            };
            let forward = match s.series.as_deref().filter(|_| current.in_series) {
                Some(series) => {
                    let last =
                        series.stopped.is_some() || series.ended.len() >= series.profiles.len();
                    last && series.ended.iter().any(|run| unclean(run))
                }
                None => unclean(current),
            };
            if previous.is_some_and(|(id, _)| id == current.id) && forward {
                self.bring_results_forward(cx);
            }
            // A run seen before its end ended: the taskbar of an inactive window flashes
            // (ADR 0070 A.3, package UXR-FLOW).
            if previous.is_some_and(|(id, _)| id == current.id) {
                self.flash_if_inactive(cx);
            }
        }
    }
    /// Reopen the finished run after the user has browsed another history record.
    fn show_ended_record(&mut self, current: &hbs_runs::RunView, cx: &mut Context<Self>) {
        let (Some(outcome), Some(view)) = (&current.outcome, self.results_view()) else {
            return;
        };
        if let (Some(folder), Ok(result)) = (&current.folder, &outcome.results) {
            if view
                .read(cx)
                .frame()
                .shown
                .as_ref()
                .is_some_and(|record| record.folder == *folder)
            {
                return;
            }
            let shown = self.in_main_window(cx, |_, window, cx| {
                view.update(cx, |v, cx| {
                    v.show(folder.clone(), result.clone(), window, cx)
                })
            });
            if let Some(Err(error)) = shown {
                self.error_notice(NoticeLevel::Error, &error, cx);
            }
        } else {
            // In both languages: the panel says it in the window's language of the moment
            // (review I9).
            let reason =
                hbs_schema::language::LocalizedText::render(|lang| match &outcome.results {
                    Err(error) => {
                        format!("{} · {}", outcome.message_in(lang), error.message_in(lang))
                    }
                    Ok(_) => format!(
                        "{} · {}",
                        outcome.message_in(lang),
                        lang.label("No run record folder", "실행 기록 폴더가 없음")
                    ),
                });
            view.update(cx, |view, cx| view.show_unavailable(reason, cx));
        }
    }

    /// Shows the results panel with the focus in it; its refusal is a notice.
    pub(super) fn show_results_panel(&mut self, cx: &mut Context<Self>) {
        let snapshot = self.models.runs.read(cx).snapshot();
        if let Some(current) = snapshot
            .current
            .as_deref()
            .filter(|r| r.phase == Phase::Ended)
        {
            self.show_ended_record(current, cx);
        }
        let view = self.results_view();
        let result = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(crate::PANEL_RESULTS, true, window, cx)?;
                if let Some(view) = view
                    && s.layout().regions[hbs_shell::Region::Bottom.index()].is_some()
                {
                    window.focus(&view.read(cx).focus_handle(cx), cx);
                }
                Ok::<_, hbs_shell::ShellError>(())
            })
        });
        if let Some(Err(e)) = result {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
    }
    /// The results panel in front of its region, the region opened when it is closed; the
    /// focus stays where it is (contract change UXR-C2). A refusal is a notice.
    pub(super) fn bring_results_forward(&mut self, cx: &mut Context<Self>) {
        let result = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel(crate::PANEL_RESULTS, false, window, cx)
            })
        });
        if let Some(Err(e)) = result {
            self.error_notice(NoticeLevel::Warning, &e, cx);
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
/// The declared rounds of each loop around the line `step`, outermost first, in the plan of the
/// open document of the run's test file. Only a plan of the run's own bytes answers: its first
/// file is the run's test file digest. `None`: no such plan, or no line of it is `step`.
fn loop_rounds(
    services: &hbs_view_run::RunServices,
    request: &hbs_runs::RunRequest,
    step: &hbs_schema::StepRef,
    cx: &gpui::App,
) -> Option<Arc<[Option<u32>]>> {
    let documents = services.documents();
    let documents = documents.read(cx);
    let id = documents.ids().into_iter().find(|id| {
        documents
            .snapshot(*id)
            .is_some_and(|d| d.path == request.file.path)
    })?;
    let analysis = services.analysis().read(cx).snapshot(id)?;
    let plan = analysis.plan.as_ref()?;
    if plan.files().first() != Some(&request.file.digest) {
        return None;
    }
    plan_loop_rounds(plan, step).map(Into::into)
}
/// The loops around the plan line `step` (its path without the rounds the engine adds),
/// outermost first: a `repeat` with the count it writes, a `for each` with its number of values,
/// a count the run gives as `None`.
pub(crate) fn plan_loop_rounds(
    plan: &hbs_plan::Plan,
    step: &hbs_schema::StepRef,
) -> Option<Vec<Option<u32>>> {
    use hbs_plan::{PlanNode, PlanNodeKind, PlanValue};
    use hbs_schema::{ScopeSeg, Value};
    let path: Vec<ScopeSeg> = step
        .path
        .iter()
        .filter(|s| !matches!(s, ScopeSeg::Iter(_)))
        .copied()
        .collect();
    fn count(value: &PlanValue) -> Option<u32> {
        match value {
            PlanValue::Literal(Value::Int(n))
            | PlanValue::Dut {
                value: Value::Int(n),
                ..
            }
            | PlanValue::Default(Value::Int(n)) => u32::try_from(*n).ok(),
            _ => None,
        }
    }
    fn walk(
        nodes: &[PlanNode],
        loops: &mut Vec<Option<u32>>,
        step: &hbs_schema::StepRef,
        path: &[ScopeSeg],
    ) -> Option<Vec<Option<u32>>> {
        for node in nodes {
            if node.step.input == step.input
                && node.step.line == step.line
                && node.step.path == path
            {
                return Some(loops.clone());
            }
            let (round, inner) = match &node.kind {
                PlanNodeKind::Repeat { count: c, nodes } => (Some(count(c)), nodes),
                PlanNodeKind::ForEach { values, nodes, .. } => {
                    (Some(u32::try_from(values.len()).ok()), nodes)
                }
                PlanNodeKind::Step(s) => (None, &s.nodes),
                PlanNodeKind::Call(c) => (None, &c.nodes),
                _ => continue,
            };
            if let Some(round) = round {
                loops.push(round);
            }
            if let Some(found) = walk(inner, loops, step, path) {
                return Some(found);
            }
            if round.is_some() {
                loops.pop();
            }
        }
        None
    }
    let mut loops = Vec::new();
    plan.scopes()
        .iter()
        .flat_map(|s| [&s.setup, &s.teardown])
        .chain(
            plan.tests()
                .iter()
                .flat_map(|t| [&t.setup, &t.body, &t.teardown]),
        )
        .find_map(|nodes| walk(nodes, &mut loops, step, &path))
}
