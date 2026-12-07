//! Package UXR-W3I (contract change UXR-C4, ADR 0072 decision 1, `ux.md` 2.3 「무인 실행 허가의
//! 목록」): this PC's unattended permits on the shell's dialog layer, and a person's revoke of one,
//! through the assembly.
//!
//! - `벤치: 무인 실행 허가 목록` opens the list and asks the engine for it (`permit.manage`
//!   `list`), starting the engine session when none is open. [Refresh] asks again. Nothing
//!   reads by itself. A read that could not be asked for says why in the list (package UXR-T2).
//! - A row's [Revoke] takes the list off the layer and asks in the shell's question: [Cancel]
//!   first and on Escape, [Revoke] has no key. Only the answer [Revoke] sends `revoke`; the list
//!   comes back either way and shows the engine's answer when it comes.
//! - Revoking is a person's alone: there is no command for it (so no key can be given to it)
//!   and no AI operation (contract 59's table has no permit tool).
use super::Assembly;
use crate::NoticeLevel;
use gpui::{AppContext, Context, Entity, Subscription};
use hbs_schema::language::LocalizedText;
use hbs_shell::Availability;
use hbs_station::{PermitRequest, SessionState};
use hbs_ui::UiPhrase;
use hbs_view_bench::{PermitListDialog, PermitListEvent, PermitRead};
use std::sync::Arc;

/// `벤치: 무인 실행 허가 목록`: this PC's unattended permits.
pub(super) const PERMITS: &str = "hbstudio.bench.permits";
/// The commands of this file, registered after those of package UXR-W3H.
pub(super) const COMMANDS: [(&str, UiPhrase); 1] = [(
    PERMITS,
    UiPhrase::new("Bench: Unattended permits", "벤치: 무인 실행 허가 목록"),
)];
/// The shell's dialog id of the list.
const PERMITS_DIALOG: &str = "hbstudio.permits";
/// The id of the question of a revoke.
pub(super) const REVOKE_PROMPT: &str = "hbstudio.permits.revoke";

/// The list while it lives: its view, whether the shell shows it, whether a list waits for the
/// engine session, and the permit the shown question asks about.
pub(super) struct PermitsDialog {
    pub(super) view: Entity<PermitListDialog>,
    /// The revoke question has the layer's place.
    hidden: bool,
    /// A list is asked for once the engine session is ready.
    wanted: bool,
    /// The engine session is why the read asked for last was not asked for: the list's reason
    /// follows the session's end until the next read is asked for.
    unread: bool,
    /// The id the shown question asks to revoke.
    asking: Option<Arc<str>>,
    _events: Subscription,
}

/// Whether a command of this file can run now; `None` for another id. The list is always
/// there to open: what it can show is said inside it.
pub(super) fn availability(id: &str) -> Option<Availability> {
    (id == PERMITS).then_some(Availability::Available)
}

/// Why the engine session in `state` takes no read of the permits: it is closing, its control
/// channel ended, or it ended; `None` for a session a read can be asked of or can wait for.
fn session_refusal(state: &SessionState) -> Option<LocalizedText> {
    match state {
        SessionState::Idle | SessionState::Starting | SessionState::Ready => None,
        SessionState::Ending => Some(hbs_schema::human_text!(
            "closing the engine session",
            "엔진 세션 닫는 중"
        )),
        SessionState::ControlEnded(end) => Some(hbs_schema::human_text!(
            |lang| "control channel ended: {}",
            "제어 통로 끝남: {}",
            end.detail_in(lang)
        )),
        SessionState::Ended(end) => Some(hbs_schema::human_text!(
            |lang| "the engine session ended: {}",
            "엔진 세션이 끝남: {}",
            end.message_in(lang)
        )),
    }
}

impl Assembly {
    /// The permit list while it lives, shown or waiting behind the revoke question.
    pub fn permit_list(&self) -> Option<Entity<PermitListDialog>> {
        self.permits.as_ref().map(|p| p.view.clone())
    }

    /// Runs a command of this file; `false` for another id.
    pub(super) fn w3i_command(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        if id != PERMITS {
            return false;
        }
        // The command runs inside the main window's update: the dialog opens right after it.
        cx.spawn(async move |this, cx| {
            let _ = this.update(cx, |this, cx| this.open_permits(cx));
        })
        .detach();
        true
    }

    /// The list on the shell's dialog layer, and a read of it asked for. A list that waits
    /// behind the revoke question comes back instead.
    fn open_permits(&mut self, cx: &mut Context<Self>) {
        if self.permits.is_some() {
            self.show_permits(cx);
            return;
        }
        let (Some(look), Some(id)) = (
            self.main_appearance.clone(),
            hbs_shell::DialogId::new(PERMITS_DIALOG),
        ) else {
            return;
        };
        let station = self.models.station.clone();
        let result = self.in_main_window(cx, |shell, w, cx| {
            let view = cx.new(|cx| PermitListDialog::new(station, look, cx));
            shell
                .update(cx, |s, cx| s.open_dialog(id.clone(), view.clone(), w, cx))
                .map(|_| view)
        });
        match result {
            Some(Ok(view)) => {
                let events = cx.subscribe(&view, |this, _, e: &PermitListEvent, cx| {
                    this.permits_event(e.clone(), cx)
                });
                self.permits = Some(PermitsDialog {
                    view,
                    hidden: false,
                    wanted: false,
                    unread: false,
                    asking: None,
                    _events: events,
                });
                self.list_permits(cx);
            }
            Some(Err(e)) => self.error_notice(NoticeLevel::Warning, &e, cx),
            None => (),
        }
    }

    /// Asks the engine for this PC's permits; starts the engine session first when none is
    /// open, and asks once it is ready ([`Self::permits_station_changed`]). A read that cannot be
    /// asked for says why in the list: a session that is closing, or whose control channel
    /// ended, is neither waited for nor replaced here; [Refresh] after its end opens the next.
    fn list_permits(&mut self, cx: &mut Context<Self>) {
        let session = self.models.station.read(cx).snapshot().session.clone();
        // An ended session is replaced; one still ending is not.
        let refusal = match &session {
            SessionState::Ended(_) => None,
            other => session_refusal(other),
        };
        let unread = refusal.is_some();
        let read = if let Some(why) = refusal {
            PermitRead::Unavailable(why)
        } else if session == SessionState::Ready {
            self.models
                .station
                .update(cx, |s, cx| s.request_permits(PermitRequest::List, cx))
                .map_or_else(PermitRead::Unavailable, |()| PermitRead::Asked)
        } else if session == SessionState::Starting {
            PermitRead::OpeningSession
        } else {
            let started = self.models.station.update(cx, |s, cx| s.start_session(cx));
            started.map_or_else(
                |e| PermitRead::Unavailable(LocalizedText::render(|lang| e.reason_in(lang))),
                |()| PermitRead::OpeningSession,
            )
        };
        let wanted = read == PermitRead::OpeningSession;
        if let Some(p) = self.permits.as_mut() {
            (p.wanted, p.unread) = (wanted, unread);
            p.view.update(cx, |list, cx| list.set_read(read, cx));
        }
    }

    /// The station changed: a list that waited for the engine session is asked for once the
    /// session is ready; a session that ended first asks nothing, and the list says why it was
    /// not read.
    pub(super) fn permits_station_changed(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.permits.as_mut().filter(|p| p.wanted || p.unread) else {
            return;
        };
        let session = self.models.station.read(cx).snapshot().session.clone();
        if let Some(why) = session_refusal(&session) {
            (p.wanted, p.unread) = (false, true);
            p.view.update(cx, |list, cx| {
                list.set_read(PermitRead::Unavailable(why), cx)
            });
        } else if session == SessionState::Ready && p.wanted {
            p.wanted = false;
            self.list_permits(cx);
        }
    }

    fn permits_event(&mut self, event: PermitListEvent, cx: &mut Context<Self>) {
        match event {
            PermitListEvent::Refresh => self.list_permits(cx),
            PermitListEvent::Close => self.close_permits(cx),
            PermitListEvent::Revoke { id, line } => self.ask_revoke(id, line, cx),
        }
    }

    /// The revoke question (`ux.md` 2.3): [Cancel] first and on Escape; [Revoke] sends.
    fn ask_revoke(
        &mut self,
        id: Arc<str>,
        line: hbs_schema::language::LocalizedText,
        cx: &mut Context<Self>,
    ) {
        let spec = hbs_ui::modal::ModalSpec::bilingual(
            [
                "Revoke the unattended permit".into(),
                "무인 실행 허가를 거둠".into(),
            ],
            [line.english.into(), line.korean.into()],
            Some([
                "A revoked permit cannot be brought back. To use one again, issue a new one from the arming dialog. A run in progress is not stopped.".into(),
                "거둔 허가는 되살릴 수 없다. 다시 쓰려면 무장 대화상자에서 새로 발급한다. 진행 중인 실행은 멈추지 않는다.".into(),
            ]),
            vec![
                ["Cancel".into(), "취소".into()],
                ["Revoke".into(), "거두기".into()],
            ],
            0,
            0,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(e) => {
                let text = [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean]
                    .map(|lang| e.text_in(lang).to_owned());
                self.translated_notice(
                    NoticeLevel::Warning,
                    move |lang| lang.select(&text[0], &text[1]).clone(),
                    cx,
                );
                return;
            }
        };
        self.hide_permits(cx);
        let opened = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.open_prompt(REVOKE_PROMPT, spec, w, cx))
        });
        if matches!(opened, Some(Ok(()))) {
            if let Some(p) = self.permits.as_mut() {
                p.asking = Some(id);
            }
        } else {
            // The question could not be asked: nothing is revoked and the list comes back.
            self.show_permits(cx);
        }
    }

    /// The answer of the revoke question; `false` for another question. Only [Revoke] (1)
    /// sends; the list comes back either way.
    pub(super) fn permits_answer(
        &mut self,
        id: &str,
        choice: usize,
        cx: &mut Context<Self>,
    ) -> bool {
        if id != REVOKE_PROMPT {
            return false;
        }
        let asked = self.permits.as_mut().and_then(|p| p.asking.take());
        if choice == 1
            && let Some(permit) = asked
            && let Err(why) = self.models.station.update(cx, |s, cx| {
                s.request_permits(PermitRequest::Revoke(permit.clone()), cx)
            })
        {
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| {
                    let why = lang.select(&why.english, &why.korean).clone();
                    hbs_ui::ui_format!(
                        lang,
                        "{permit} · Revoke · Unavailable ({why})",
                        "{permit} · 거두기 · 쓸 수 없음({why})"
                    )
                },
                cx,
            );
        }
        self.show_permits(cx);
        true
    }

    /// The list back on the dialog layer, as it was.
    fn show_permits(&mut self, cx: &mut Context<Self>) {
        let Some(p) = self.permits.as_ref().filter(|p| p.hidden) else {
            return;
        };
        let (view, Some(id)) = (p.view.clone(), hbs_shell::DialogId::new(PERMITS_DIALOG)) else {
            return;
        };
        let shown = self.in_main_window(cx, |shell, w, cx| {
            shell.update(cx, |s, cx| s.open_dialog(id, view, w, cx))
        });
        match shown {
            Some(Ok(())) => {
                if let Some(p) = self.permits.as_mut() {
                    p.hidden = false;
                }
            }
            Some(Err(e)) => self.error_notice(NoticeLevel::Warning, &e, cx),
            None => (),
        }
    }

    /// Takes the list off the dialog layer and keeps it.
    fn hide_permits(&mut self, cx: &mut Context<Self>) {
        let Some(id) = hbs_shell::DialogId::new(PERMITS_DIALOG) else {
            return;
        };
        if self.permits.as_ref().is_none_or(|p| p.hidden) {
            return;
        }
        let closed = self.in_main_window(cx, |s, w, cx| {
            s.update(cx, |s, cx| s.close_dialog(&id, w, cx))
        });
        if let Some(Err(e)) = closed {
            self.error_notice(NoticeLevel::Warning, &e, cx);
        }
        if let Some(p) = self.permits.as_mut() {
            p.hidden = true;
        }
    }

    /// Closes the list: it is gone.
    fn close_permits(&mut self, cx: &mut Context<Self>) {
        self.hide_permits(cx);
        self.permits = None;
    }
}
