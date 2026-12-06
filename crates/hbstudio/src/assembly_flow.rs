//! Package UXR-FLOW: the notice list (review U11, G13), the next action of a reason (U3), the
//! waiting and time signals of the status bar (U4, U5), the taskbar flash (ADR 0070 A.3) and
//! the first steps of the welcome tab (U28, U29).

use std::time::{Duration, Instant};

use gpui::{AppContext, Context, Entity, SharedString, Subscription, Window};
use hbs_schema::language::StatusWord;
use hbs_workspace::NavTarget;

use super::Assembly;
use super::finder::FinderKind;
use crate::NoticeLevel;
use crate::next_action::NextAction;
use crate::notice_list::{NOTICE_LIST_DIALOG, NoticeList, NoticeListEvent};
use crate::status::{StatusKind, StatusLine};

/// How long before the idle limit the app says it in a notice (package UXR-FLOW, review U4): a
/// code constant (RS-5), not a setting.
pub const IDLE_LIMIT_WARNING: Duration = Duration::from_secs(60);

/// The bench panel's id.
const BENCH_PANEL: &str = "hbstudio.panel.bench";

/// The flow parts' state.
#[derive(Default)]
pub(super) struct Flow {
    /// The notice list on the overlay layer, with its subscription.
    notice_list: Option<(Entity<NoticeList>, Subscription)>,
    /// The panel each line of the signals item goes to, in the order of its lines.
    targets: Vec<&'static str>,
    /// The observations of the bench and run panels and the subscription to the AI model.
    watched: Vec<Subscription>,
    /// The idle limit's notice was given for the countdown that runs now.
    idle_warned: bool,
    /// How many waits for a person the signals counted last: a rise starts a wait.
    waiting: usize,
    /// How many times the taskbar was asked to flash (the tests count the call site).
    flashes: u64,
}

impl Assembly {
    /// Adds `notice` to the log as the app's own notices are added: for the tests of the notice
    /// list and of a next action.
    #[cfg(feature = "fixtures")]
    pub fn push_notice(&mut self, notice: crate::Notice, cx: &mut Context<Self>) {
        self.notices.push(notice);
        self.refresh_message(cx);
    }

    /// The notice list while it is shown (package UXR-FLOW).
    pub fn notice_list(&self) -> Option<Entity<NoticeList>> {
        self.flow.notice_list.as_ref().map(|(list, _)| list.clone())
    }

    /// Opens the notice list: every notice the log keeps is in it, so every one becomes seen and
    /// the message item empties (`ux.md` 1, 「알림 목록」). The message item's press and the
    /// command `보기: 알림 목록` open it; another overlay on screen refuses it with a notice.
    pub(super) fn open_notice_list(&mut self, cx: &mut Context<Self>) {
        let Some(handle) = self.main_window else {
            return;
        };
        let weak = cx.weak_entity();
        // Deferred: a command runs inside the main window's update.
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, cx| {
                let _ = weak.update(cx, |this, cx| this.open_notice_list_in(window, cx));
            });
        });
    }

    fn open_notice_list_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(shell), Some(look), Some(id)) = (
            self.shell.clone(),
            self.main_appearance.clone(),
            hbs_shell::DialogId::new(NOTICE_LIST_DIALOG),
        ) else {
            return;
        };
        let log = self.notices.clone();
        let list = cx.new(|cx| NoticeList::new(&log, look, cx));
        match shell.update(cx, |s, cx| s.open_dialog(id, list.clone(), window, cx)) {
            Ok(()) => {
                let events = cx.subscribe(&list, |this, list, event: &NoticeListEvent, cx| {
                    this.notice_list_event(&list, *event, cx)
                });
                self.flow.notice_list = Some((list, events));
                if self.notices.mark_all_seen() {
                    self.refresh_message(cx);
                }
            }
            Err(error) => self.error_notice(NoticeLevel::Warning, &error, cx),
        }
    }

    fn notice_list_event(
        &mut self,
        list: &Entity<NoticeList>,
        event: NoticeListEvent,
        cx: &mut Context<Self>,
    ) {
        let action = match event {
            NoticeListEvent::Close => None,
            NoticeListEvent::Act(index) => list
                .read(cx)
                .notices()
                .get(index)
                .and_then(|notice| notice.action().cloned()),
        };
        self.close_notice_list(cx);
        if let Some(action) = action {
            self.next_action(&action, cx);
        }
    }

    fn close_notice_list(&mut self, cx: &mut Context<Self>) {
        if self.flow.notice_list.take().is_none() {
            return;
        }
        if let Some(id) = hbs_shell::DialogId::new(NOTICE_LIST_DIALOG)
            && let Some(Err(error)) = self.in_main_window(cx, |shell, window, cx| {
                shell.update(cx, |s, cx| s.close_dialog(&id, window, cx))
            })
        {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
    }

    /// Does `action`: opens the window, the setting or the file where the person fixes the
    /// reason. Nothing is picked, allowed or answered for the person (PRD-6, ADR 0045). A
    /// refusal on the way is a notice.
    pub fn next_action(&mut self, action: &NextAction, cx: &mut Context<Self>) {
        match action {
            NextAction::PickDutProfile => self.show_finder(FinderKind::Dut, cx),
            NextAction::Setting(key) => {
                self.open_settings_window(cx);
                let (Some(view), Some(handle)) = (self.settings_view.clone(), self.settings_window)
                else {
                    return;
                };
                let key = *key;
                // `Err` when the window is gone: nothing to show.
                let _ = handle.update(cx, |_, window, cx| {
                    view.update(cx, |view, cx| view.show_item(key, window, cx))
                });
            }
            NextAction::OpenFile(path) => self.open_document(path, NavTarget::Start, cx),
            NextAction::ShowBenchPanel => self.go_to_panel(BENCH_PANEL, cx),
        }
    }

    /// Shows and focuses the panel `id` in the main window; a refusal (another overlay on
    /// screen) is a notice.
    fn go_to_panel(&mut self, id: &'static str, cx: &mut Context<Self>) {
        let result = self.in_main_window(cx, |shell, window, cx| {
            shell.update(cx, |s, cx| s.activate_panel(id, true, window, cx))
        });
        if let Some(Err(error)) = result {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
    }

    /// Starts following what the signals item shows (package UXR-FLOW): the bench panel's idle
    /// countdown, the run panel's pause limit and person line, and the AI model's cards and
    /// permission cards. Called once the main window's panels exist.
    pub(super) fn watch_signals(&mut self, cx: &mut Context<Self>) {
        let mut watched = Vec::new();
        if let Some(bench) = self.bench_panel() {
            watched.push(cx.observe(&bench, |this, _, cx| this.refresh_signals(cx)));
        }
        if let Some(run) = self.run_panel() {
            watched.push(cx.observe(&run, |this, _, cx| this.refresh_signals(cx)));
        }
        let assist = self.models.assist.clone();
        watched.push(cx.subscribe(&assist, |this, _, _: &hbs_assist::AssistEvent, cx| {
            this.refresh_signals(cx)
        }));
        self.flow.watched = watched;
        self.refresh_signals(cx);
    }

    /// The lines of the signals item from the panels' and the model's state: the idle limit, the
    /// pause limit and the waits for a person with their count. A wait that starts flashes the
    /// taskbar of an inactive window; the idle limit near its end is a notice once.
    pub(super) fn refresh_signals(&mut self, cx: &mut Context<Self>) {
        let lang = self.parts.look().language;
        let mut lines = Vec::new();
        let mut targets = Vec::new();
        let mut warn = None;
        // The idle limit: the bench panel's own words, whichever panel is shown.
        match self.bench_panel() {
            Some(bench) => {
                let bench = bench.read(cx);
                match bench.countdown() {
                    Some(text) => {
                        lines.push(StatusLine::new(StatusKind::IdleLimit, text, text.clone()));
                        targets.push(BENCH_PANEL);
                        match bench.idle_left(Instant::now()) {
                            Some(left) if left <= IDLE_LIMIT_WARNING => {
                                if !self.flow.idle_warned {
                                    self.flow.idle_warned = true;
                                    warn = Some(text.clone());
                                }
                            }
                            Some(_) => self.flow.idle_warned = false,
                            None => {}
                        }
                    }
                    None => self.flow.idle_warned = false,
                }
            }
            None => self.flow.idle_warned = false,
        }
        // The pause limit of a bench run held with the equipment powered: the run panel's words.
        let run = self.run_panel();
        if let Some(debug) = run.as_ref().and_then(|run| run.read(cx).frame().debug) {
            let words: Vec<SharedString> = [debug.bench_power, debug.remaining]
                .into_iter()
                .flatten()
                .collect();
            if !words.is_empty() {
                let text = words.join(" · ");
                lines.push(StatusLine::new(StatusKind::PauseLimit, &text, text.clone()));
                targets.push(crate::PANEL_RUN);
            }
        }
        // The waits for a person (judgment UXR-W 3), each with the panel it is answered in.
        let person = run.as_ref().and_then(|run| run.read(cx).person());
        let assist = self.models.assist.read(cx);
        let operations = assist.operations();
        let conversation = assist.conversation();
        let waits = waits_in(
            lang,
            person.as_ref().map(|person| person.heading.as_ref()),
            operations.cards.iter().map(|card| (card.number, &card.state)),
            conversation
                .permissions
                .iter()
                .map(|card| card.title.as_ref().unwrap_or(&card.tool).as_ref()),
        );
        if let Some((_, target)) = waits.first() {
            let text = waiting_text_in(lang, waits.len());
            let tooltip = waits
                .iter()
                .map(|(words, _)| words.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            lines.push(StatusLine::new(
                StatusKind::Waiting,
                &text,
                format!("{text}\n{tooltip}"),
            ));
            targets.push(*target);
        }
        let started = waits.len() > self.flow.waiting;
        self.flow.waiting = waits.len();
        self.flow.targets = targets;
        if self.status.signals != lines {
            self.status.signals = lines;
            self.show_item(crate::items::Item::Signals, cx);
        }
        if started {
            self.flash_if_inactive(cx);
        }
        if let Some(text) = warn {
            self.acting_notice(
                NoticeLevel::Warning,
                move |_| text.clone(),
                Some(NextAction::ShowBenchPanel),
                cx,
            );
        }
    }

    /// A line of the signals item was pressed: its panel is shown. The signal answers nothing:
    /// keeping the arming, holding the pause and answering are the person's presses there.
    pub(super) fn signal_activated(&mut self, line: usize, cx: &mut Context<Self>) {
        if let Some(target) = self.flow.targets.get(line).copied() {
            self.go_to_panel(target, cx);
        }
    }

    /// Asks the taskbar to flash while the main window is not active (ADR 0070 A.3, judgment
    /// UXR-W 3): a run ended or a wait for a person started. The flash stops when the window
    /// becomes active. No sound, no setting, no toast.
    pub(super) fn flash_if_inactive(&mut self, cx: &mut Context<Self>) {
        let asked = self.in_main_window(cx, |_, window, _| {
            if window.is_window_active() {
                false
            } else {
                crate::app_window::flash_taskbar(window);
                true
            }
        });
        if asked == Some(true) {
            self.flow.flashes += 1;
        }
    }

    /// How many times the taskbar was asked to flash (package UXR-FLOW): the tests count the
    /// call site, as the real flash is the owner's to see.
    pub fn taskbar_flashes(&self) -> u64 {
        self.flow.flashes
    }
}

/// The waits for a person (judgment UXR-W 3, package UXR-FLOW), each with its words and the panel
/// it is answered in: the run's `ask` or `operator` line (its heading, the run panel), each AI
/// operation card that waits for approval, the arming, the bench run's or the pre-run
/// confirmation or the wizard (`조작 {n} · {state}`, the conversation panel), and each permission
/// card of the agent (`권한 요청 · {title}`, the conversation panel).
pub fn waits_in<'a>(
    lang: hbs_ui::UiLanguage,
    person: Option<&str>,
    cards: impl Iterator<Item = (u64, &'a hbs_assist::operate::CardState)>,
    permissions: impl Iterator<Item = &'a str>,
) -> Vec<(String, &'static str)> {
    use hbs_assist::operate::CardState;
    let mut waits: Vec<(String, &'static str)> = Vec::new();
    if let Some(heading) = person {
        waits.push((heading.to_owned(), crate::PANEL_RUN));
    }
    for (number, state) in cards {
        let word = match state {
            CardState::AwaitingApproval => StatusWord::AwaitingApproval,
            CardState::AwaitingArming(_) => StatusWord::AwaitingArmingConfirmation,
            CardState::AwaitingBenchRun(_) => StatusWord::AwaitingBenchRunConfirmation,
            CardState::AwaitingPreRun(_) => StatusWord::AwaitingPreRunConfirmation,
            CardState::AwaitingWizard(_) => StatusWord::AwaitingTheWizard,
            _ => continue,
        };
        waits.push((
            hbs_ui::ui_format!(
                lang,
                "Operation {} · {}",
                "조작 {} · {}",
                number,
                word.label_with(lang.labels())
            ),
            super::assist::CONVERSATION,
        ));
    }
    for title in permissions {
        waits.push((
            hbs_ui::ui_format!(lang, "Permission request · {title}", "권한 요청 · {title}"),
            super::assist::CONVERSATION,
        ));
    }
    waits
}

/// The waiting line: `사람의 답을 기다림 · {n}건` / `Awaiting operator answer · {n}`.
pub fn waiting_text_in(lang: hbs_ui::UiLanguage, n: usize) -> String {
    hbs_ui::ui_format!(
        lang,
        "Awaiting operator answer · {n}",
        "사람의 답을 기다림 · {n}건"
    )
}
