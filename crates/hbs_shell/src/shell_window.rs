//! Closing the window (contract 48; S2-CG plan 6.2, 6.3 item 6): the should-close callback,
//! the confirmation while tabs are dirty, and the pending close after `모두 저장` with the
//! registrant's two reports.
//!
//! A child module of `shell`. The rules are `hbs_shell.md` 48.6. The shell asks and reports;
//! it never saves and never closes the window: the registrant closes it after
//! `CloseConfirmed`.
//
// The should-close callback is gpui's `Window::on_window_should_close`, as the probe of check 8
// uses it (`hbs_shell.md` 48.17); the modal is the kit's (`hbs_ui.md` 46.19). Apache-2.0
// sources listed in ../NOTICE.md. The close rules are original.

use super::{Layer, LayerKind, Shell};
use crate::{
    CLOSE_WINDOW_CANCEL, CLOSE_WINDOW_CHOICES, CLOSE_WINDOW_TITLE, CloseCancel, ShellError,
    TabError, TabEvent, TabId, WindowEvent, close_window_message_in,
};
use gpui::{AppContext, Context, Entity, EventEmitter, Focusable, SharedString, Window};
use hbs_ui::{
    UiLanguage, UiPhrase,
    modal::{Modal, ModalChosen, ModalSpec},
    restore_hidden_focus,
};

/// The answer `모두 저장` of the window-close confirmation: its index in
/// `CLOSE_WINDOW_CHOICES`.
const ANSWER_SAVE_ALL: usize = 0;
/// The answer `저장 안 함`.
const ANSWER_DISCARD: usize = 1;

impl EventEmitter<WindowEvent> for Shell {}
impl EventEmitter<crate::BenchCloseRequest> for Shell {}

/// A close of the window that waits for the saves of a `모두 저장` (48.6, 5): the tabs that
/// were dirty at the answer, in strip order, each with whether `report_saved` came for it. A
/// tab that closes leaves it.
pub(super) struct PendingClose {
    tabs: Vec<(TabId, bool)>,
}

impl Shell {
    /// Asks to close the window, as its close button does (48.6): with no dirty tab the close
    /// is confirmed at once, also while an overlay is shown; with dirty tabs the window-close
    /// confirmation is shown. A close that is pending is `ClosePending`; with dirty tabs and
    /// an overlay shown it is `OverlayOpen`. The shell never closes the window itself.
    pub fn request_close_window(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), ShellError> {
        if self.pending_close.is_some()
            || self.bench_close.is_some()
            || matches!(
                self.layer.as_ref().map(|layer| &layer.kind),
                Some(LayerKind::BenchClose { .. })
            )
        {
            return Err(ShellError::ClosePending);
        }
        if let Some(session) = self.connected_bench {
            if self.layer.is_some() {
                return Err(ShellError::OverlayOpen);
            }
            self.ask_bench_close(session, None, window, cx);
            cx.emit(WindowEvent::CloseRequested);
            return Ok(());
        }
        self.close_documents(window, cx, true)
    }

    fn close_documents(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        announce: bool,
    ) -> Result<(), ShellError> {
        if !self.documents.iter().any(|tab| tab.info.dirty) {
            // A window-close confirmation shown for an earlier request asks about this close,
            // and nothing is left to save: it closes without an answer, so no second end of
            // the close can come from it.
            if matches!(
                self.layer,
                Some(Layer {
                    kind: LayerKind::CloseWindow { .. },
                    ..
                })
            ) {
                self.close_layer(window, cx);
            }
            if announce {
                cx.emit(WindowEvent::CloseRequested);
            }
            cx.emit(WindowEvent::CloseConfirmed);
            return Ok(());
        }
        if self.layer.is_some() {
            return Err(ShellError::OverlayOpen);
        }
        if announce {
            cx.emit(WindowEvent::CloseRequested);
        }
        self.show_close_window(window, cx);
        Ok(())
    }

    /// The labels of the status bar's DUT, bench and target buttons, in that order, and their shared
    /// disabled tooltip, if any: a press emits its [`crate::ContextChoice`]. No button is drawn until a
    /// first call.
    pub fn set_context_choices(
        &mut self,
        labels: [gpui::SharedString; 3],
        unavailable: Option<gpui::SharedString>,
        cx: &mut Context<Self>,
    ) {
        let next = Some((labels, unavailable));
        if self.choice_labels != next {
            self.choice_labels = next;
            cx.notify();
        }
    }
    /// Which of the DUT, bench and target buttons say that their choice was restored at the
    /// start (package FX-AUTH, FR-UXA-50, principle 7 "no implicit choice"): such a button
    /// draws its label, then ` · Restored` / ` · 되살림` ([`crate::CONTEXT_RESTORED`]) in the
    /// window's language. All `false` until a first call.
    pub fn set_context_restored(&mut self, restored: [bool; 3], cx: &mut Context<Self>) {
        if self.choice_restored != restored {
            self.choice_restored = restored;
            cx.notify();
        }
    }
    /// The bench's state words the status bar shows; `None` hides them. They are drawn as a
    /// state label with the icon and tone of `set_bench_status_style` (`ux.md` 3).
    pub fn set_bench_status(&mut self, status: Option<gpui::SharedString>, cx: &mut Context<Self>) {
        if self.bench_status != status {
            self.bench_status = status;
            cx.notify();
        }
    }
    /// The icon and tone of the bench's state label (FR-UXA-24, FR-UXB-10). Until a first call
    /// the label is drawn with `Info`.
    pub fn set_bench_status_style(
        &mut self,
        style: super::BenchStatusStyle,
        cx: &mut Context<Self>,
    ) {
        if self.bench_style != style {
            self.bench_style = style;
            cx.notify();
        }
    }
    /// Why the safety button cannot send a request now, in the window's language: the button
    /// is drawn disabled with `쓸 수 없음({reason})`, and a press still runs `MakeSafe`, whose
    /// handler says why nothing was sent. `None` while a request can go (FX-UI2 request 4).
    pub fn set_safety_unavailable(
        &mut self,
        reason: Option<gpui::SharedString>,
        cx: &mut Context<Self>,
    ) {
        if self.safety_reason != reason {
            self.safety_reason = reason;
            cx.notify();
        }
    }
    /// Whether the status bar draws [안전 상태로] while no bench session is connected
    /// (`set_connected_bench(None)`): the host has something a press makes safe without a
    /// connection (package FX-SAFE2: channels in the last read of the energization ledger). With
    /// a connected session the button is drawn either way. It is the same button: its look is
    /// `set_safety_unavailable`'s and a press runs `MakeSafe`. It is no connection: a window
    /// close asks no bench question for it. When the button stops being drawn, focus on it goes
    /// to the status bar (46.4). `false` until a first call.
    pub fn set_safety_offered(
        &mut self,
        offered: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.safety_offered == offered {
            return;
        }
        self.safety_offered = offered;
        if !self.safety_drawn() {
            restore_hidden_focus(
                &self.safety_focus,
                &self.status_focus.focus_handle(),
                window,
                cx,
            );
        }
        cx.notify();
    }
    /// Whether the status bar draws [안전 상태로]: a connected session, or one offered without.
    pub(super) fn safety_drawn(&self) -> bool {
        self.connected_bench.is_some() || self.safety_offered
    }
    /// Publishes the host's current connection generation. A change invalidates any
    /// in-flight answer for an older session, including windows waiting for document saves.
    pub fn set_connected_bench(
        &mut self,
        session: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.connected_bench == session {
            return;
        }
        let question = matches!(
            self.layer.as_ref().map(|layer| &layer.kind),
            Some(LayerKind::BenchClose { .. } | LayerKind::CloseWindow { .. })
        );
        if question {
            self.close_layer(window, cx);
        }
        if self.bench_close.take().is_some() || question || self.pending_close.is_some() {
            self.end_close(CloseCancel::SessionChanged, cx);
        }
        self.connected_bench = session;
        cx.notify();
    }

    fn ask_bench_close(
        &mut self,
        session: u64,
        unconfirmed: Option<[String; 2]>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let review = unconfirmed.is_some();
        let (message, accept) = if review {
            (
                UiPhrase::new(
                    "Review the last channel states and close this window?",
                    "마지막 채널 상태를 확인하고 창을 닫을까요?",
                ),
                UiPhrase::new("Close in this state", "이 상태로 창 닫기"),
            )
        } else {
            (
                UiPhrase::new(
                    "Make the bench safe and close this window?",
                    "벤치를 안전 상태로 만들고 닫을까요?",
                ),
                UiPhrase::new("Make safe and close", "안전 상태로 만들고 닫기"),
            )
        };
        let pair = |phrase: UiPhrase| {
            [
                SharedString::new_static(phrase.english),
                SharedString::new_static(phrase.korean),
            ]
        };
        let spec = ModalSpec::bilingual(
            pair(UiPhrase::new("Bench connection", "벤치 연결")),
            pair(message),
            unconfirmed.map(|pair| pair.map(SharedString::from)),
            vec![pair(accept), pair(UiPhrase::new("Cancel", "취소"))],
            1,
            1,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(error) => panic!("fixed bench-close question: {error:?}"),
        };
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        let events = cx.subscribe_in(&modal, window, Self::bench_close_chosen);
        let focus = modal.focus_handle(cx);
        self.open_layer(
            LayerKind::BenchClose {
                modal,
                session,
                review,
            },
            Some(events),
            focus,
            window,
            cx,
        );
    }

    fn bench_close_chosen(
        &mut self,
        modal: &Entity<Modal>,
        answer: &ModalChosen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(LayerKind::BenchClose {
            modal: shown,
            session,
            review,
        }) = self.layer.as_ref().map(|layer| &layer.kind)
        else {
            return;
        };
        if shown != modal {
            return;
        }
        let session = *session;
        let review = *review;
        self.close_layer(window, cx);
        if review && answer.index == 0 {
            // Retain the session if the subsequent document-save dialog is cancelled.
            if self.close_documents(window, cx, false).is_err() {
                self.end_close(CloseCancel::Answered, cx);
            }
        } else if answer.index == 0 {
            let request = crate::BenchCloseRequest::new(session);
            self.bench_close = Some(request.clone());
            cx.emit(request);
        } else {
            self.end_close(CloseCancel::Answered, cx);
        }
    }

    /// The host lost authority or observed unconfirmed channels. Only a second, explicit
    /// acceptance can advance the very same window-close request to the document dialogs.
    pub fn review_bench_close(
        &mut self,
        request: &crate::BenchCloseRequest,
        evidence: [String; 2],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, ShellError> {
        if self.bench_close.as_ref() != Some(request) {
            return Ok(false);
        }
        if evidence.iter().any(|s| s.trim().is_empty()) {
            return Err(ShellError::EmptyBenchReview);
        }
        self.bench_close = None;
        if self.layer.is_some() {
            self.end_close(CloseCancel::Answered, cx);
            return Err(ShellError::OverlayOpen);
        }
        self.ask_bench_close(request.session(), Some(evidence), window, cx);
        Ok(true)
    }

    /// The host replies after safe confirmation and session closure. A stale reply leaves
    /// the current connection and close unchanged; false means the request did not match.
    pub fn finish_bench_close(
        &mut self,
        request: &crate::BenchCloseRequest,
        result: Result<(), crate::OneLine>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<bool, ShellError> {
        if self.bench_close.as_ref() != Some(request) {
            return Ok(false);
        }
        self.bench_close = None;
        match result {
            Ok(()) => {
                self.connected_bench = None;
                cx.notify();
                if let Err(error) = self.close_documents(window, cx, false) {
                    self.end_close(CloseCancel::Answered, cx);
                    return Err(error);
                }
            }
            Err(reason) => self.end_close(CloseCancel::SafetyUnconfirmed { reason }, cx),
        }
        Ok(true)
    }

    /// The registrant's report that the bytes of the tab `id` were written after a
    /// `SaveRequested` (48.6). During a pending close it counts for the close: the close is
    /// confirmed once every tab of it was reported saved and none of them is dirty, and a
    /// report for a tab that is still dirty (edited while it was written) ends the close with
    /// `Edited`. At any other time, and for a tab outside the close, it changes nothing. A tab
    /// that is not open is `UnknownTab`.
    pub fn report_saved(&mut self, id: &TabId, cx: &mut Context<Self>) -> Result<(), TabError> {
        let index = self
            .position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        let dirty = self.documents[index].info.dirty;
        self.others_saved(id, dirty, cx);
        let Some(entry) = self
            .pending_close
            .as_mut()
            .and_then(|pending| pending.tabs.iter_mut().find(|(tab, _)| tab == id))
        else {
            return Ok(());
        };
        if dirty {
            self.end_close(CloseCancel::Edited { tab: id.clone() }, cx);
        } else {
            entry.1 = true;
            self.confirm_if_saved(cx);
        }
        Ok(())
    }

    /// The registrant's report that a `SaveRequested` of the tab `id` ended without writing:
    /// a failed save of any kind, or a refused one (48.6). During a pending close it ends the
    /// close with `CloseCancelled { SaveFailed }`; at any other time, and for a tab outside the
    /// close, it changes nothing. A tab that is not open is `UnknownTab`.
    pub fn report_save_failed(
        &mut self,
        id: &TabId,
        cx: &mut Context<Self>,
    ) -> Result<(), TabError> {
        self.position(id)
            .ok_or_else(|| TabError::UnknownTab(id.clone()))?;
        // A tab of a close of the other tabs whose save failed stays open (package UXR-FIN2).
        self.pending_others.retain(|tab| tab != id);
        let asked = self
            .pending_close
            .as_ref()
            .is_some_and(|pending| pending.tabs.iter().any(|(tab, _)| tab == id));
        if asked {
            self.end_close(CloseCancel::SaveFailed { tab: id.clone() }, cx);
        }
        Ok(())
    }

    /// Registers the window's should-close callback (48.6, 1): the close button and the
    /// system's close come here. The callback always answers "not now" and runs the flow of
    /// `request_close_window`; the registrant closes the window after `CloseConfirmed`.
    pub(super) fn watch_window_close(&self, window: &Window, cx: &mut Context<Self>) {
        let shell = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            // On this path nobody is told of a refusal (`ClosePending`, `OverlayOpen`): the
            // window stays and nothing happens (48.6, 2). A released shell has nothing to ask.
            shell
                .update(cx, |shell, cx| shell.request_close_window(window, cx).ok())
                .ok();
            false
        });
    }

    /// A document tab became dirty: by `set_tab_dirty`, or opened dirty. During a pending
    /// close that ends the close with `Edited` (48.6, 5).
    pub(super) fn close_sees_dirty(&mut self, id: &TabId, cx: &mut Context<Self>) {
        if self.pending_close.is_some() {
            self.end_close(CloseCancel::Edited { tab: id.clone() }, cx);
        }
    }

    /// A document tab closed. A tab of a pending close leaves it, and the rest is seen again:
    /// the close is confirmed if every tab left was reported saved (48.6, 5).
    pub(super) fn close_sees_closed(&mut self, id: &TabId, cx: &mut Context<Self>) {
        self.pending_others.retain(|tab| tab != id);
        let Some(pending) = self.pending_close.as_mut() else {
            return;
        };
        let before = pending.tabs.len();
        pending.tabs.retain(|(tab, _)| tab != id);
        if pending.tabs.len() != before {
            self.confirm_if_saved(cx);
        }
    }

    /// Confirms the pending close when every tab of it was reported saved and none of them is
    /// dirty: the only way a `모두 저장` ends in `CloseConfirmed`.
    fn confirm_if_saved(&mut self, cx: &mut Context<Self>) {
        let Some(pending) = &self.pending_close else {
            return;
        };
        let written = pending.tabs.iter().all(|(id, saved)| {
            *saved
                && self
                    .position(id)
                    .is_some_and(|index| !self.documents[index].info.dirty)
        });
        if written {
            self.pending_close = None;
            cx.emit(WindowEvent::CloseConfirmed);
        }
    }

    /// Ends the pending close without closing: the window stays, and it can be asked to close
    /// again, which asks again.
    fn end_close(&mut self, reason: CloseCancel, cx: &mut Context<Self>) {
        self.pending_close = None;
        cx.emit(WindowEvent::CloseCancelled { reason });
    }

    /// The window-close confirmation (48.6, 3): the titles of the dirty tabs in strip order,
    /// as they are now, focus on `취소`.
    fn show_close_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let titles: Vec<&str> = self
            .documents
            .iter()
            .filter(|tab| tab.info.dirty)
            .map(|tab| tab.info.title.as_ref())
            .collect();
        let pair = |phrase: UiPhrase| {
            [
                SharedString::new_static(phrase.english),
                SharedString::new_static(phrase.korean),
            ]
        };
        let spec = ModalSpec::bilingual(
            pair(CLOSE_WINDOW_TITLE),
            [UiLanguage::English, UiLanguage::Korean]
                .map(|language| close_window_message_in(&titles, language).into()),
            None,
            CLOSE_WINDOW_CHOICES.into_iter().map(pair).collect(),
            CLOSE_WINDOW_CANCEL,
            CLOSE_WINDOW_CANCEL,
        );
        let spec = match spec {
            Ok(spec) => spec,
            Err(error) => panic!("the fixed window-close confirmation: {error:?}"),
        };
        let appearance = self.appearance.clone();
        let modal = cx.new(|cx| Modal::new(spec, appearance, window, cx));
        let events = cx.subscribe_in(&modal, window, Self::close_window_chosen);
        let focus = modal.focus_handle(cx);
        self.open_layer(
            LayerKind::CloseWindow { modal },
            Some(events),
            focus,
            window,
            cx,
        );
    }

    /// An answer of the window-close confirmation (48.6, 4): the confirmation closes and focus
    /// goes back first. `취소` (also `escape`) cancels, `저장 안 함` confirms and closes no tab,
    /// `모두 저장` asks to save every tab dirty now and waits for the reports.
    fn close_window_chosen(
        &mut self,
        modal: &Entity<Modal>,
        event: &ModalChosen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(
            &self.layer,
            Some(Layer { kind: LayerKind::CloseWindow { modal: shown }, .. }) if shown == modal
        ) {
            return;
        }
        self.close_layer(window, cx);
        match event.index {
            ANSWER_SAVE_ALL => self.save_all(cx),
            ANSWER_DISCARD => cx.emit(WindowEvent::CloseConfirmed),
            _ => cx.emit(WindowEvent::CloseCancelled {
                reason: CloseCancel::Answered,
            }),
        }
    }

    /// `모두 저장`: the tabs dirty at the answer become the pending close, and each is asked to
    /// save in strip order (`then_close: false`). With none dirty any more the close is
    /// confirmed at once.
    fn save_all(&mut self, cx: &mut Context<Self>) {
        let tabs: Vec<TabId> = self
            .documents
            .iter()
            .filter(|tab| tab.info.dirty)
            .map(|tab| tab.info.id.clone())
            .collect();
        if tabs.is_empty() {
            cx.emit(WindowEvent::CloseConfirmed);
            return;
        }
        self.pending_close = Some(PendingClose {
            tabs: tabs.iter().map(|id| (id.clone(), false)).collect(),
        });
        for id in tabs {
            cx.emit(TabEvent::SaveRequested {
                id,
                then_close: false,
            });
        }
    }
}
