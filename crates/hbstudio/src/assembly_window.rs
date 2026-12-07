//! The main window, the session, the settings window and the appearance (`hbstudio.md` 49.3
//! items 2 to 4, 49.9, 49.10, 49.13).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use gpui::{AppContext, Context, Entity, Focusable, Subscription, WindowId, WindowOptions};
use hbs_shell::{
    FinderEvent, PreparedLayout, PromptEvent, Shell, ShellNotice, TabEvent, WindowEvent,
    layout_from_text,
};
use hbs_ui::UiAppearance;
use hbs_view_explorer::ExplorerEvent;
use hbs_view_settings::{SettingsServices, SettingsView, SettingsViewEvent};
use hbs_view_source::OutlineEvent;
use hbs_workspace::{
    ContextEvent, DocumentId, NavTarget, NotRestored, ProjectChoices, ProjectEvent, RememberedFile,
    RestoreFault, SESSION_TABS_MAX, SessionState, SettingsEvent, UiStateEvent, UiStateLoad,
};

use super::register::Look;
use super::tabs::Purpose;
use super::{Assembly, AssemblyEvent, StartError, folder_root};
use crate::items::{Item, ItemActivated};
use crate::notices::NoticeLevel;
use crate::status::settings_status_in;
use crate::text::{folder_refused_text_in, layout_rejected_text_in, ui_state_load_notice_in};

/// A session being restored (49.10): the documents still to open, in tab order, the one to
/// make active at the end, and the documents opened so far with the path the session named.
pub(super) struct Restore {
    queue: VecDeque<Arc<Path>>,
    active: Option<Arc<Path>>,
    opened: Vec<(Arc<Path>, DocumentId)>,
    /// The caret and the scroll each document had (package UXR-WORK), by its path.
    places: Vec<hbs_workspace::DocumentPlace>,
}

impl Assembly {
    /// What the UI state store answers: the load opens the window (49.3 item 2); a write's
    /// answer goes on with the quit order (49.6).
    pub(super) fn ui_state_event(&mut self, event: &UiStateEvent, cx: &mut Context<Self>) {
        match event {
            UiStateEvent::Loaded(load) => self.ui_state_loaded(load, cx),
            UiStateEvent::Saved | UiStateEvent::SaveRefused => self.ui_state_written(cx),
            UiStateEvent::SaveFailed(failure) => self.ui_state_write_failed(failure, cx),
        }
    }

    /// The answer of the one UI-state read: its notice, the layout, the window, the session
    /// (49.3 items 2 and 3, 49.10). A start problem opens the default layout and is a notice;
    /// only a window that does not open ends the run.
    fn ui_state_loaded(&mut self, load: &UiStateLoad, cx: &mut Context<Self>) {
        if self.registry.is_none() {
            // The window is open already: a second `load` gets the same answer.
            return;
        }
        match load {
            // The app folder notice of the start says it: one cause, one notice (49.16).
            UiStateLoad::NoFolder(_) => {}
            other => {
                let kept_aside = self.models.ui_state.read(cx).kept_aside_failure().cloned();
                let texts = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                    .map(|lang| ui_state_load_notice_in(lang, other, kept_aside.as_ref()));
                if let [Some(english), Some(korean)] = texts {
                    self.translated_notice(
                        NoticeLevel::Error,
                        |lang| lang.select(&english, &korean).clone(),
                        cx,
                    );
                }
            }
        }
        let state = match load {
            UiStateLoad::Loaded(state) => Some(hbs_workspace::UiState::clone(state)),
            _ => None,
        };
        let mut layout = None;
        let mut layout_text = None;
        if let Some(state) = &state {
            self.assist.choices = (*state.conversation_choices).clone();
            self.recent_folders = state.recent_folders.clone();
            self.layout_rejected = state.layout_rejected.clone();
            // The last choices of each project folder, restored when that folder opens
            // (FX-AUTH, 49.10.1).
            let remembered = state
                .session
                .as_ref()
                .map(|session| session.choices.clone())
                .unwrap_or_default();
            self.models
                .context
                .update(cx, |context, _| context.set_remembered(remembered));
            if let Some(text) = &state.layout {
                match layout_from_text(text) {
                    Ok(value) => {
                        layout = Some(value);
                        layout_text = Some(text.clone());
                    }
                    Err(error) => {
                        self.layout_rejected = Some(text.clone());
                        self.translated_notice(
                            NoticeLevel::Error,
                            |lang| layout_rejected_text_in(lang, &error.text_in(lang)),
                            cx,
                        );
                    }
                }
            }
        }
        // The confirmed layout uses one right dock. A saved auxiliary placement still opens
        // the exact panel there. An explicit preference (including its width) wins at restore.
        // Without a saved layout only the left region is open (owner's answer 4 of 2026-12-06,
        // review L12): the right and the bottom keep their panels and open when asked, the
        // bottom also when a run starts. The context's state stays in the status bar.
        let layout = layout.or_else(|| {
            let mut state = hbs_shell::LayoutState::default();
            for (region, panel) in [
                (hbs_shell::Region::Left, super::register::EXPLORER_PANEL),
                (hbs_shell::Region::Right, crate::PANEL_COMMAND),
                (hbs_shell::Region::Bottom, crate::PANEL_RUN),
            ] {
                state.regions[region.index()].active_panel = Some(panel.to_owned());
            }
            for region in [
                hbs_shell::Region::Right,
                hbs_shell::Region::Bottom,
                hbs_shell::Region::Auxiliary,
            ] {
                state.regions[region.index()].open = false;
            }
            state.regions[hbs_shell::Region::Left.index()].preferred =
                hbs_shell::PreferredSize::WidthRem(270. / 14.);
            state.regions[hbs_shell::Region::Bottom.index()].preferred =
                hbs_shell::PreferredSize::HeightRem(250. / 14.);
            state.regions[hbs_shell::Region::Right.index()].preferred =
                hbs_shell::PreferredSize::WidthRem(290. / 14.);
            Some(state)
        });
        let prepared = match PreparedLayout::for_app(layout, cx) {
            Ok(prepared) => prepared,
            Err(error) => {
                let text = error.text_in(self.parts.look().language).to_owned();
                self.window_failed(text, cx);
                return;
            }
        };
        if let (Some(rejected), Some(text)) = (&prepared.rejected, layout_text) {
            self.layout_rejected = Some(text);
            self.translated_notice(
                NoticeLevel::Error,
                |lang| layout_rejected_text_in(lang, &rejected.reason.text_in(lang)),
                cx,
            );
        }
        if !self.open_main_window(prepared, cx) {
            return;
        }
        if let Some(state) = &state {
            self.restore_workbench(state, cx);
        }
        if let Some(session) = state.and_then(|state| state.session) {
            self.restore_session(session, cx);
        } else if let Some(welcome) = self.welcome_view() {
            self.in_main_window(cx, |_, w, cx| w.focus(&welcome.focus_handle(cx), cx));
        }
    }

    /// Opens the main window with the shell over the held registrations (49.3 item 2). `false`
    /// when it did not open: `WindowFailed` and the quit (49.3 item 4).
    fn open_main_window(&mut self, prepared: PreparedLayout, cx: &mut Context<Self>) -> bool {
        let Some(registry) = self.registry.take() else {
            return false;
        };
        let parts = Rc::clone(&self.parts);
        let options = prepared.window_options();
        // Through the one place that asks for square outer corners (ADR 0049).
        let opened = crate::app_window::open(cx, options, move |window, cx| {
            let appearance = parts.appearance(window, cx);
            cx.new(|cx| Shell::new(registry, appearance, prepared, window, cx))
        });
        let shell = opened.and_then(|handle| {
            handle
                .update(cx, |_, _, cx| cx.entity())
                .map(|shell| (handle, shell))
        });
        let (handle, shell) = match shell {
            Ok(opened) => opened,
            Err(error) => {
                self.window_failed(error.to_string(), cx);
                return false;
            }
        };
        self.main_window = Some(handle.into());
        self.main_appearance = self.parts.made_appearance();
        // The parts keep the explorer too: the direct start's judgment and the run markers'
        // read its selected row and its marks (package UXR-TEST).
        self.explorer = self.parts.explorer.borrow().clone();
        self.outline = self.parts.outline.borrow_mut().take();
        self.items = std::mem::take(&mut *self.parts.items.borrow_mut());
        let mut subscriptions = vec![
            cx.subscribe(&shell, |this, _, event: &TabEvent, cx| {
                this.tab_event(event, cx)
            }),
            cx.subscribe(&shell, |this, _, event: &WindowEvent, cx| {
                this.window_event(event, cx)
            }),
            // Package UXR-WORK: the open documents against the disk, once per activation.
            cx.subscribe(&shell, |this, _, _: &hbs_shell::WindowActivated, cx| {
                this.window_activated(cx)
            }),
            cx.subscribe(&shell, |this, _, event: &PromptEvent, cx| {
                this.prompt_event(event, cx)
            }),
            cx.subscribe(&shell, |this, _, event: &FinderEvent, cx| {
                this.finder_event(event, cx)
            }),
            cx.subscribe(&shell, |this, _, event: &ShellNotice, cx| match event {
                // The kit's refusal in both languages, so the notice follows the window's.
                ShellNotice::QueryRejected(error) => {
                    this.translated_notice(NoticeLevel::Warning, |lang| error.message_in(lang), cx)
                }
                ShellNotice::RenderFailed(text) => {
                    this.notice(NoticeLevel::Error, text.clone(), cx)
                }
                // A key whose command cannot run now says why, in the form of a menu's refusal
                // (contract change UXR-C2, `ux.md` 2.1.2).
                // The reason's next action, when it has one, is the notice list's button.
                ShellNotice::KeyRefused { titles, error } => {
                    let [english, korean] = titles.clone();
                    let error = error.clone();
                    let action = match &error {
                        hbs_shell::ShellError::Unavailable { id, .. } => {
                            this.direct_next_action(id, cx)
                        }
                        _ => None,
                    };
                    this.key_notice(
                        |lang| {
                            crate::text::menu_refused_text_in(
                                lang,
                                lang.select(english.as_ref(), korean.as_ref()),
                                &error,
                            )
                        },
                        action,
                        cx,
                    )
                }
            }),
        ];
        if let Some(welcome) = self.welcome_view() {
            subscriptions.push(cx.subscribe(
                &welcome,
                |this, _, action: &hbs_view_welcome::WelcomeAction, cx| {
                    this.welcome_action(*action, cx)
                },
            ));
            subscriptions.push(cx.subscribe(
                &welcome,
                |this, _, recent: &hbs_view_welcome::WelcomeRecent, cx| {
                    this.open_recent(recent.0, cx)
                },
            ));
            subscriptions.push(cx.subscribe(
                &welcome,
                |this, _, chosen: &hbs_view_welcome::WelcomeLanguage, cx| {
                    this.choose_language(chosen.0, cx)
                },
            ));
            subscriptions.push(cx.subscribe(
                &welcome,
                |this, _, event: &hbs_view_welcome::WelcomeGuide, cx| this.guide_event(*event, cx),
            ));
        }
        if let Some(explorer) = &self.explorer {
            subscriptions.push(cx.subscribe(explorer, |this, _, event, cx| {
                match event {
                    ExplorerEvent::OpenFolderRequested => this.choose_folder(cx),
                    // The kit's refusal as a value: the notice follows a language change.
                    ExplorerEvent::FilterRejected(error) => this.translated_notice(
                        NoticeLevel::Warning,
                        |lang| error.message_in(lang),
                        cx,
                    ),
                    ExplorerEvent::RenderFailed(text) => {
                        this.notice(NoticeLevel::Error, text.clone(), cx)
                    }
                    ExplorerEvent::RowAction { action, target } => {
                        this.explorer_row_action(*action, target.clone(), cx)
                    }
                }
            }));
            // The last verdicts of the test rows follow the history, the project, the run in
            // progress and the status bar's choices (package UXR-TEST).
            subscriptions.push(
                cx.subscribe(&self.models.runs, |this, _, _: &hbs_runs::RunsEvent, cx| {
                    this.refresh_test_marks(cx)
                }),
            );
            subscriptions.push(cx.subscribe(
                &self.models.project,
                |this, _, _: &hbs_workspace::ProjectEvent, cx| this.refresh_test_marks(cx),
            ));
            subscriptions.push(cx.subscribe(
                &self.models.context,
                |this, _, _: &hbs_workspace::ContextEvent, cx| this.refresh_test_marks(cx),
            ));
            self.refresh_test_marks(cx);
        }
        // A line the 「찾기」 panel chose (package UXR-NAV).
        if let Some(search) = self.search_view() {
            subscriptions.push(cx.subscribe(
                &search,
                |this, _, event: &hbs_view_explorer::SearchViewEvent, cx| {
                    this.search_event(event, cx)
                },
            ));
        }
        // The outline's activation goes to the navigator, whose request the assembly handles
        // as any other (49.22 item 2); the panel's own event is a notice.
        if let Some(outline) = &self.outline {
            subscriptions.push(cx.subscribe(outline, |this, _, event, cx| match event {
                OutlineEvent::Refused(error) => {
                    this.translated_notice(NoticeLevel::Warning, |lang| error.message_in(lang), cx)
                }
            }));
        }
        // Enter on a layer without a DUT profile asks for the finder (package UXR-FLOW).
        if let Some(problems) = self.problems_view() {
            subscriptions.push(cx.subscribe(
                &problems,
                |this, _, event: &hbs_view_problems::ProblemsEvent, cx| match event {
                    hbs_view_problems::ProblemsEvent::PickDutProfile => {
                        this.next_action(&crate::NextAction::PickDutProfile, cx)
                    }
                },
            ));
        }
        if let Some(command) = self.command_view() {
            subscriptions.push(cx.subscribe(&command, |this, _, event, cx| {
                let hbs_view_command::CommandEvent::Notice(msg) = event;
                this.translated_notice(
                    NoticeLevel::Warning,
                    |lang| lang.select(msg.english.clone(), msg.korean.clone()),
                    cx,
                );
            }));
        }
        for (item, view) in &self.items {
            let item = *item;
            subscriptions.push(
                cx.subscribe(view, move |this, _, event: &ItemActivated, cx| {
                    this.item_activated(item, event.line, cx)
                }),
            );
        }

        // [실행] and [디버그] of the run panel's head run their commands as the keys do, through
        // the shell's check; the panel shows the same check's reasons (package UXR-RUN).
        if let Some(panel) = self.run_panel() {
            subscriptions.push(cx.subscribe(
                &panel,
                |this, _, entry: &hbs_view_run::StartEntry, cx| {
                    let id = if entry.debug {
                        super::direct::DEBUG_START
                    } else {
                        super::direct::RUN_WITHOUT_DEBUGGING
                    };
                    this.run_entry(id, cx);
                },
            ));
            // The judgment of the head's [실행] and [디버그] is given to the panel each time
            // something it reads changed, never asked while the head draws (package UXR-FIN2): a
            // frame can be drawn while the shell is in its own update.
            subscriptions.push(cx.observe(&panel, |this, _, cx| this.give_start_reasons(cx)));
            subscriptions.push(cx.observe(&shell, |this, _, cx| this.give_start_reasons(cx)));
            subscriptions.push(cx.observe(&self.models.context().clone(), |this, _, cx| {
                this.give_start_reasons(cx)
            }));
            subscriptions.push(cx.observe(&self.models.documents.clone(), |this, _, cx| {
                this.give_start_reasons(cx)
            }));
            subscriptions.push(cx.observe(&self.models.station.clone(), |this, _, cx| {
                this.give_start_reasons(cx)
            }));
            subscriptions.push(cx.observe(&self.models.runs.clone(), |this, _, cx| {
                this.give_start_reasons(cx)
            }));
            if let Some(explorer) = self.explorer.clone() {
                subscriptions
                    .push(cx.observe(&explorer, |this, _, cx| this.give_start_reasons(cx)));
            }
        }
        if let Some(panel) = self.run_panel() {
            subscriptions.push(cx.subscribe(&panel, |this, _, event, cx| match event {
                hbs_view_run::RunPanelEvent::Settings => {
                    let result = this.in_main_window(cx, |shell, w, cx| {
                        shell.update(cx, |s, cx| s.run_command(hbs_shell::RUN_START, w, cx))
                    });
                    if let Some(Err(error)) = result {
                        this.error_notice(NoticeLevel::Warning, &error, cx);
                    }
                }
                hbs_view_run::RunPanelEvent::Notice(msg) => this.translated_notice(
                    NoticeLevel::Warning,
                    |lang| lang.select(msg.english.clone(), msg.korean.clone()),
                    cx,
                ),
                // Judgment J133: a rerun on the bench asks the person first.
                hbs_view_run::RunPanelEvent::BenchRerun(rerun) => {
                    this.confirm_bench_rerun(rerun.clone(), cx)
                }
            }));
        }
        if let Some(results) = self.results_view() {
            subscriptions.push(cx.subscribe(
                &results,
                |this, view, e: &hbs_view_results::RemovalPrompt, cx| {
                    let answer = this.in_main_window(cx, |shell, w, cx| {
                        shell.update(cx, |shell, cx| {
                            shell.open_prompt(e.id.clone(), e.spec.clone(), w, cx)
                        })
                    });
                    if !matches!(answer, Some(Ok(()))) {
                        view.update(cx, |v, cx| v.removal_answer(&e.id, 0, cx));
                        this.translated_notice(
                            NoticeLevel::Warning,
                            |lang| {
                                lang.label(
                                    "Unavailable (could not open record deletion confirmation)",
                                    "쓸 수 없음(기록 삭제 확인 창을 열 수 없음)",
                                )
                            },
                            cx,
                        );
                    }
                },
            ));
            subscriptions.push(cx.subscribe(&results, |this, _, e, cx| {
                let hbs_view_results::ResultsEvent::Notice(msg) = e;
                this.translated_notice(
                    NoticeLevel::Warning,
                    |lang| lang.select(msg.english.clone(), msg.korean.clone()),
                    cx,
                );
            }));
        }
        subscriptions.extend(self.register_bench_events(&shell, cx));
        subscriptions.extend(self.register_run_events(cx));
        subscriptions.extend(self.stage5_events(&shell, cx));
        subscriptions.extend(self.assist_events(cx));
        // After the conversation's own: an operation's card is answered on the person's path.
        subscriptions.extend(self.operate_events(cx));
        subscriptions.extend(self.remembered_choice_events(&shell, cx));
        self._subscriptions.extend(subscriptions);
        self.shell = Some(shell);
        self.give_start_reasons(cx);
        // The registered key table, for the keys the shell shows (contract change KEY-C).
        self.show_keys(cx);
        self.registry_inputs(cx);
        self.stage5_layout(cx);
        self.refresh_choices(cx);
        self.applied = Some(self.parts.look());
        for item in Item::ALL {
            self.show_item(item, cx);
        }
        self.watch_signals(cx);
        self.refresh_document_status(cx);
        self.refresh_title(cx);
        self.refresh_welcome(cx);
        self.sync_bench_chrome(cx);
        for (id, target) in std::mem::take(&mut self.early) {
            self.show_document(id, &target, cx);
        }
        true
    }

    /// The main window did not open: the one silent failure (49.3 item 4).
    fn window_failed(&mut self, text: String, cx: &mut Context<Self>) {
        cx.emit(AssemblyEvent::WindowFailed(StartError::Window(text.into())));
        cx.quit();
    }

    /// Opens the session's folder and then its documents one after the other, so that the
    /// tabs keep the session's order (49.10).
    fn restore_session(&mut self, session: SessionState, cx: &mut Context<Self>) {
        if let Err(error) = self.open_folder(&session.folder, cx) {
            self.translated_notice(
                NoticeLevel::Error,
                |lang| folder_refused_text_in(lang, &session.folder, &error),
                cx,
            );
        }
        self.restore = Some(Restore {
            queue: session.open.into_iter().take(SESSION_TABS_MAX).collect(),
            active: session.active,
            opened: Vec::new(),
            places: session.places,
        });
        self.restore_next(cx);
    }

    /// The session document `path` opened as `id`: its caret and scroll come back (package
    /// UXR-WORK, `ux.md` 2.1.1 「캐럿과 스크롤의 복원」); a place its text does not have now
    /// leaves it at the start.
    pub(super) fn restored(&mut self, path: Arc<Path>, id: DocumentId, cx: &mut Context<Self>) {
        let Some(restore) = &mut self.restore else {
            return;
        };
        let place = restore
            .places
            .iter()
            .find(|place| *place.path == *path)
            .map(|place| hbs_view_source::ViewPlace {
                line: place.line,
                column: place.column,
                top_line: place.top_line,
            });
        restore.opened.push((path, id));
        if let Some(place) = place {
            self.restore_view_place(id, place, cx);
        }
    }

    /// Puts the caret and the scroll of the document `id`'s view on `place`, or at the start
    /// when its text no longer has that place (package UXR-WORK).
    pub(super) fn restore_view_place(
        &mut self,
        id: DocumentId,
        place: hbs_view_source::ViewPlace,
        cx: &mut Context<Self>,
    ) {
        let Some(view) = self.tab_of(id).and_then(|tab| self.source_view(&tab)) else {
            return;
        };
        let restored = self.in_main_window(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.restore_place(place, window, cx))
        });
        if let Some(Err(error)) = restored {
            self.error_notice(NoticeLevel::Error, &error, cx);
        }
    }

    /// Asks for the next session document; with none left, makes the session's active
    /// document active (49.10). A document that does not open was a notice and is left out.
    pub(super) fn restore_next(&mut self, cx: &mut Context<Self>) {
        loop {
            let Some(restore) = self.restore.as_mut() else {
                return;
            };
            let Some(path) = restore.queue.pop_front() else {
                break;
            };
            if self
                .open(
                    &path,
                    NavTarget::Start,
                    Purpose::Session(path.clone()),
                    None,
                    cx,
                )
                .is_ok()
            {
                return;
            }
        }
        let Some(restore) = self.restore.take() else {
            return;
        };
        let active = restore.active.as_ref().and_then(|active| {
            restore
                .opened
                .iter()
                .find(|(path, _)| **path == **active)
                .map(|(_, id)| *id)
        });
        if let Some(tab) = active.and_then(|id| self.tab_of(id)) {
            let activated = self.in_main_window(cx, |shell, window, cx| {
                shell.update(cx, |shell, cx| shell.activate_tab(&tab, window, cx))
            });
            if let Some(Err(error)) = activated {
                self.error_notice(NoticeLevel::Error, &error, cx);
            }
        }
    }

    /// The settings changed: the settings item and the look of every window (49.7 item 2,
    /// 49.9); a settings write that ended may let the quit go on (49.6).
    pub(super) fn settings_event(&mut self, event: &SettingsEvent, cx: &mut Context<Self>) {
        let SettingsEvent::Changed(snapshot) = event;
        let line = settings_status_in(Look::of(snapshot).language, snapshot);
        if line != self.status.settings {
            self.status.settings = line;
            self.show_item(Item::Settings, cx);
        }
        let look = Look::of(snapshot);
        self.parts.set_look(look);
        if self.applied.is_some() && self.applied != Some(look) {
            for appearance in [&self.main_appearance, &self.settings_appearance]
                .into_iter()
                .flatten()
            {
                appearance.update(cx, |appearance, cx| {
                    appearance.set_mode(look.mode, cx);
                    appearance.set_language(look.language, cx);
                    appearance.set_depth(look.depth, cx);
                    appearance.set_fonts(look.ui, look.content, cx);
                });
            }
            self.notices.set_language(look.language);
            if let Some(handle) = self.settings_window {
                // `Err` when the window is gone: there is no title to change.
                let _ = handle.update(cx, |_, window, _| {
                    window.set_window_title(&settings_window_title(look.language))
                });
            }
            self.refresh_message(cx);
            self.refresh_choices(cx);
            self.refresh_document_status(cx);
            self.refresh_draft_marks(cx);
            self.publish_bench_status(cx);
            self.sync_bench_chrome(cx);
            // The signals' lines in the new language (review I9), whichever panel notifies.
            self.refresh_signals(cx);
            self.applied = Some(look);
        }
        self.check_quit(cx);
    }

    /// An item was activated (49.7, 49.8): the settings item opens the settings window, the
    /// message item opens the notice list, which marks every notice seen (package UXR-FLOW).
    fn item_activated(&mut self, item: Item, line: usize, cx: &mut Context<Self>) {
        match item {
            Item::Document => {}
            Item::Settings => self.open_settings_window(cx),
            Item::Message => self.open_notice_list(cx),
            Item::Signals => self.signal_activated(line, cx),
        }
    }

    /// `설정: 설정 열기` (49.11, 49.13): the settings window, a second window with its own
    /// appearance and the view's focus; an open one is made active (49.19 reading 3).
    pub(super) fn open_settings_window(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.settings_window {
            if handle
                .update(cx, |_, window, cx| crate::app_window::activate(window, cx))
                .is_ok()
            {
                return;
            }
            self.forget_settings_window();
        }
        let look = Look::of(&self.models.settings.read(cx).snapshot());
        let services = SettingsServices {
            settings: self.models.settings.clone(),
        };
        let made: Rc<RefCell<Option<Entity<UiAppearance>>>> = Rc::default();
        let slot = Rc::clone(&made);
        // Through the one place that asks for square outer corners (ADR 0049).
        let display = self
            .main_window()
            .and_then(|handle| {
                handle
                    .update(cx, |_, window, cx| window.display(cx))
                    .ok()
                    .flatten()
            })
            .or_else(|| cx.primary_display());
        let options = WindowOptions {
            window_bounds: display.as_ref().map(|display| {
                gpui::WindowBounds::Windowed(settings_window_bounds(display.visible_bounds()))
            }),
            display_id: display.map(|display| display.id()),
            ..WindowOptions::default()
        };
        let opened = crate::app_window::open(cx, options, move |window, cx| {
            let appearance = cx.new(|cx| {
                let mut appearance =
                    UiAppearance::new(look.mode, look.ui, look.content, window, cx);
                appearance.set_language(look.language, cx);
                appearance.set_depth(look.depth, cx);
                appearance
            });
            *slot.borrow_mut() = Some(appearance.clone());
            cx.new(|cx| SettingsView::new(services, appearance, window, cx))
        });
        let view = opened.and_then(|handle| {
            handle
                .update(cx, |view, window, cx| {
                    let focus = view.focus_handle(cx);
                    window.focus(&focus, cx);
                    window.set_window_title(&settings_window_title(look.language));
                    crate::app_window::activate(window, cx);
                    cx.entity()
                })
                .map(|view| (handle, view))
        });
        let (handle, view) = match view {
            Ok(opened) => opened,
            Err(error) => {
                let failure = StartError::Window(error.to_string().into());
                self.translated_notice(NoticeLevel::Error, |lang| failure.message_in(lang), cx);
                return;
            }
        };
        // A field's refusal is a warning the user can act on, a failed paint an error (49.8,
        // 49.19 reading 17; `hbs_view_settings.md` 49.16).
        self.settings_events = Some(cx.subscribe(&view, |this, _, event, cx| {
            match event {
                SettingsViewEvent::MakeSafe => this.make_safe(cx),
                SettingsViewEvent::CloseRequested => this.close_settings_window(cx),
                SettingsViewEvent::OpenFileRequested => this.open_settings_file(cx),
                // The view gives both languages (`[English, Korean]`).
                SettingsViewEvent::FieldRejected(texts) => {
                    let texts = texts.clone();
                    this.translated_notice(
                        NoticeLevel::Warning,
                        move |lang| lang.select(&texts[0], &texts[1]).clone(),
                        cx,
                    )
                }
                SettingsViewEvent::RenderFailed(texts) => {
                    let texts = texts.clone();
                    this.translated_notice(
                        NoticeLevel::Error,
                        move |lang| lang.select(&texts[0], &texts[1]).clone(),
                        cx,
                    )
                }
                // The key editor (`hbstudio.md` KEY-C 7): the key file's model writes and reads.
                SettingsViewEvent::KeysWrite(edits) => this.write_keys(edits.clone(), cx),
                SettingsViewEvent::KeyFileOpenRequested => {
                    this.keymap_command(super::keys::KEYMAP_OPEN_FILE, cx);
                }
                SettingsViewEvent::KeysReloadRequested => this
                    .models
                    .keymap
                    .update(cx, |keymap, cx| keymap.reload(cx)),
                // [찾아보기…] of an agent path (package UXR-W3N).
                SettingsViewEvent::BrowseRequested(key) => this.browse_agent_path(*key, cx),
            }
        }));
        self.settings_window = Some(handle.into());
        self.settings_view = Some(view);
        self.push_keys(cx);
        self.publish_bench_status(cx);
        self.sync_bench_chrome(cx);
        self.settings_appearance = made.borrow_mut().take();
    }

    /// Closes the settings window, and only it (49.6 item 4, 49.19 reading 2).
    pub(super) fn close_settings_window(&mut self, cx: &mut Context<Self>) {
        if let Some(handle) = self.settings_window {
            // `Err` when the window is gone already: there is nothing left to close.
            let _ = handle.update(cx, |_, window, _| window.remove_window());
        }
        self.forget_settings_window();
    }

    fn forget_settings_window(&mut self) {
        self.settings_window = None;
        self.settings_view = None;
        self.settings_appearance = None;
        self.settings_events = None;
    }

    /// A window closed: the settings window by its own close button, or a window the assembly
    /// removed. What it held is forgotten.
    pub(super) fn window_closed(&mut self, id: WindowId, _cx: &mut Context<Self>) {
        if self
            .settings_window
            .is_some_and(|handle| handle.window_id() == id)
        {
            self.forget_settings_window();
        }
        if self
            .main_window
            .is_some_and(|handle| handle.window_id() == id)
        {
            self.main_window = None;
        }
    }
}

impl Assembly {
    /// The memory of the DUT, bench and target choices of each project folder (package
    /// FX-AUTH, FR-UXA-50, FR-GAP-21; `hbstudio.md` 49.10.1):
    /// - every change of the choices is kept as the last ones of the folder open then, and the
    ///   status bar says which choices a restore made (` · 되살림`);
    /// - every change of the open folder restores that folder's remembered files that are
    ///   still there (`open_project_choices`);
    /// - a remembered file not restored is a notice with its reason; the choice stays
    ///   `선택 안 됨` and nothing is chosen in its place.
    fn remembered_choice_events(
        &mut self,
        shell: &Entity<Shell>,
        cx: &mut Context<Self>,
    ) -> Vec<Subscription> {
        let restored_on = shell.clone();
        let events = vec![
            cx.subscribe(
                &self.models.context,
                move |this, _, ContextEvent::Changed(snapshot), cx| {
                    let root = folder_root(&this.models.project.read(cx).state()).cloned();
                    if let Some(folder) = root {
                        let choices = ProjectChoices {
                            folder,
                            dut: snapshot.dut.clone(),
                            bench: snapshot.bench.clone(),
                            target: snapshot.target,
                        };
                        this.models
                            .context
                            .update(cx, |context, _| context.remember(choices));
                    }
                    let restored = snapshot.restored;
                    restored_on.update(cx, |shell, cx| {
                        shell.set_context_restored(
                            [restored.dut, restored.bench, restored.target],
                            cx,
                        )
                    });
                },
            ),
            cx.subscribe(&self.models.project, |this, _, event: &ProjectEvent, cx| {
                if let ProjectEvent::Changed(state) = event {
                    let root = folder_root(state).cloned();
                    this.open_project_choices(root, cx);
                    this.follow_breakpoint_folder(cx);
                }
            }),
        ];
        // A folder opened before these subscriptions is the context's folder too.
        let root = folder_root(&self.models.project.read(cx).state()).cloned();
        self.open_project_choices(root, cx);
        events
    }

    /// The open folder is `root`: the context restores its remembered files that are still
    /// there, looked at on the background executor; a file not restored is a notice
    /// (49.10.1).
    fn open_project_choices(&mut self, root: Option<Arc<Path>>, cx: &mut Context<Self>) {
        let Some(request) = self
            .models
            .context
            .update(cx, |context, _| context.open_project(root))
        else {
            return;
        };
        let checking = cx.background_spawn(async move { request.check() });
        cx.spawn(async move |this, cx| {
            let checked = checking.await;
            // `Err` only when the assembly is gone: nothing is left to restore into.
            let _ = this.update(cx, |this, cx| {
                let faults = this
                    .models
                    .context
                    .update(cx, |context, cx| context.finish_restore(checked, cx));
                for fault in faults {
                    this.translated_notice(
                        NoticeLevel::Warning,
                        |lang| not_restored_text_in(lang, &fault),
                        cx,
                    );
                }
            });
        })
        .detach();
    }
}

/// The notice of a remembered file a restore did not take (FX-AUTH, 49.10.1): which choice,
/// its path, and why: `No file` / `파일 없음`, `Not a file` / `파일이 아님`, or the system's
/// cause.
fn not_restored_text_in(lang: hbs_ui::UiLanguage, fault: &NotRestored) -> String {
    let choice = match fault.file {
        RememberedFile::Dut => lang.label("DUT profile", "DUT 프로필"),
        RememberedFile::Bench => lang.label("Bench file", "벤치 파일"),
    };
    let reason = match &fault.fault {
        RestoreFault::Missing => lang.label("No file", "파일 없음").to_owned(),
        RestoreFault::NotAFile => lang.label("Not a file", "파일이 아님").to_owned(),
        RestoreFault::Io(failure) => hbs_workspace::document_words::system_text_in(
            crate::text::model_language(lang),
            failure,
        ),
    };
    let path = fault.path.display();
    hbs_ui::ui_format!(
        lang,
        "{choice} not restored: {path} · {reason}",
        "{choice} 되살리지 않음: {path} · {reason}"
    )
}

/// The settings window's first size in DIP: a window size, not a spacing.
const SETTINGS_WINDOW_SIZE: [f32; 2] = [820., 520.];

fn settings_window_bounds(visible: gpui::Bounds<gpui::Pixels>) -> gpui::Bounds<gpui::Pixels> {
    let [width, height] = SETTINGS_WINDOW_SIZE;
    let width = gpui::px(width).min(visible.size.width);
    let height = gpui::px(height).min(visible.size.height);
    gpui::Bounds::new(
        gpui::point(
            visible.left() + (visible.size.width - width) * 0.5,
            visible.top() + (visible.size.height - height) * 0.5,
        ),
        gpui::size(width, height),
    )
}

/// The settings window's title: its name and the app's (FR-UXA-40).
fn settings_window_title(lang: hbs_ui::UiLanguage) -> String {
    format!(
        "{} — {}",
        lang.label("Settings", "설정"),
        hbs_shell::APP_NAME
    )
}

#[cfg(test)]
mod settings_geometry_tests {
    use super::settings_window_bounds;
    use gpui::{Bounds, point, px, size};

    #[test]
    fn settings_is_centered_in_the_available_display_area_and_fits_small_screens() {
        let screen = |x, y, w, h| Bounds::new(point(px(x), px(y)), size(px(w), px(h)));
        assert_eq!(
            settings_window_bounds(screen(-1600., 40., 1600., 900.)),
            screen(-1210., 230., 820., 520.)
        );
        assert_eq!(
            settings_window_bounds(screen(500., 25., 640., 400.)),
            screen(500., 25., 640., 400.)
        );
    }
}
