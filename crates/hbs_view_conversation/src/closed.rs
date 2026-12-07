//! Package UXR-W3N (ADR 0072 decision 3, `ux.md` 8.2, `hbs_view_conversation.md` 「계약 변경
//! UXR-C4」): the way to the card that waits longest, the conversations closed in this run read
//! only, and the words of the new conversation's discard line.
use super::*;
use hbs_assist::{ClosedConversation, ClosedConversations};
use hbs_ui::picker::{Picker, PickerEvent, PickerItem, match_label};

/// A card that waits for the person's answer on its buttons: an AI operation card that waits for
/// approval, or a permission card of the agent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Waiting {
    Operation(u64),
    Permission(hbs_assist::acp::PermissionToken),
}

/// The list of the closed conversations the panel opened, with the conversations its rows are.
pub(crate) struct ClosedPicker {
    pub(crate) picker: Entity<Picker>,
    list: ClosedConversations,
    /// The index in `list` of each item the picker shows; `None` for the line of the dropped.
    shown: Vec<Option<usize>>,
}

/// The row of a closed conversation in the list: `<에이전트> · <시작 시각> UTC · 턴 <n>` /
/// `<agent> · <start time> UTC · turn <n>`.
pub fn closed_row_text(lang: hbs_ui::UiLanguage, closed: &ClosedConversation) -> String {
    let (agent, started, turns) = (closed.agent, closed.started_text(), closed.turns);
    hbs_ui::ui_format!(
        lang,
        "{agent} · {started} UTC · turn {turns}",
        "{agent} · {started} UTC · 턴 {turns}"
    )
}

/// The line at the list's end when the bound dropped closed conversations: `버린 닫은 대화 <n>개` /
/// `<n> closed conversations dropped` (singular at 1).
pub fn dropped_closed_text(lang: hbs_ui::UiLanguage, dropped: u64) -> String {
    let noun = if dropped == 1 {
        "closed conversation"
    } else {
        "closed conversations"
    };
    hbs_ui::ui_format!(
        lang,
        "{dropped} {noun} dropped",
        "버린 닫은 대화 {dropped}개"
    )
}

/// The line under the head of a closed conversation read: `닫은 대화 · 읽기 전용 · <에이전트> ·
/// <시작 시각> UTC` / `Closed conversation · Read-only · <agent> · <start time> UTC`.
pub fn reading_text(lang: hbs_ui::UiLanguage, closed: &ClosedConversation) -> String {
    let (agent, started) = (closed.agent, closed.started_text());
    hbs_ui::ui_format!(
        lang,
        "Closed conversation · Read-only · {agent} · {started} UTC",
        "닫은 대화 · 읽기 전용 · {agent} · {started} UTC"
    )
}

/// The line of the new conversation's launch confirmation when the review still proposes
/// `count` entries (`hbs_view_conversation.md` 「새 대화의 알림」): `검토하지 않은 제안 <n>개를
/// 버림` / `<n> unreviewed proposals are discarded` (singular at 1).
pub fn discard_text(lang: hbs_ui::UiLanguage, count: usize) -> String {
    let (noun, verb) = if count == 1 {
        ("unreviewed proposal", "is")
    } else {
        ("unreviewed proposals", "are")
    };
    hbs_ui::ui_format!(
        lang,
        "{count} {noun} {verb} discarded",
        "검토하지 않은 제안 {count}개를 버림"
    )
}

/// `[지금 대화로]` / `[Back to the current conversation]`.
pub const BACK_TO_CURRENT: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Back to the current conversation", "지금 대화로");

/// Why `대화: 기다리는 카드로 가기` cannot go: no card waits on its buttons.
pub const NO_WAITING_CARD: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("no card is waiting", "기다리는 카드 없음");

/// Why `대화: 닫은 대화 열기` cannot open: none was closed in this run.
pub const NO_CLOSED_CONVERSATION: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("no closed conversation", "닫은 대화 없음");

impl ConversationPanel {
    /// Keeps the order in which the cards that wait on their buttons began to wait: a card that
    /// comes gets the next number, a card that no longer waits is forgotten. Called when the
    /// model's conversation or operations change.
    pub(super) fn track_waits(&mut self, cx: &App) {
        let frame = self.frame(cx);
        let now: Vec<Waiting> = self
            .operations
            .cards
            .iter()
            .filter(|card| matches!(card.state, CardState::AwaitingApproval))
            .map(|card| Waiting::Operation(card.number))
            .chain(
                frame
                    .permissions
                    .iter()
                    .map(|card| Waiting::Permission(card.token)),
            )
            .collect();
        self.waiting.retain(|card, _| now.contains(card));
        for card in now {
            if !self.waiting.contains_key(&card) {
                self.waiting_seq += 1;
                self.waiting.insert(card, self.waiting_seq);
            }
        }
    }

    /// How many cards wait for an answer on their buttons in the current conversation.
    pub fn waiting_cards(&self) -> usize {
        self.waiting.len()
    }

    /// `대화: 기다리는 카드로 가기` (`hbs_view_conversation.md` 「기다리는 카드로 가기」): of the
    /// cards that wait on their buttons, the one that has waited longest is brought into view and
    /// its refusing button takes the focus: [거부] of an operation card, the agent's reject-once
    /// choice of a permission card (without one, the history row of the card). It answers
    /// nothing. While a closed conversation is read, the current one comes back first. `false`
    /// when no card waits.
    pub fn focus_waiting_card(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.reading.is_some() {
            self.show_current(window, cx);
        }
        let Some(oldest) = self
            .waiting
            .iter()
            .min_by_key(|(_, order)| **order)
            .map(|(card, _)| *card)
        else {
            return false;
        };
        self.update_history(cx);
        let (row, focus) = match oldest {
            Waiting::Operation(number) => (
                self.history
                    .iter()
                    .position(|line| *line == HistoryLine::Answers { card: number }),
                self.operation_focus
                    .get(&number)
                    .map(|[.., refuse]| refuse.clone()),
            ),
            Waiting::Permission(token) => {
                let frame = self.frame(cx);
                let reject = frame
                    .permissions
                    .iter()
                    .find(|card| card.token == token)
                    .and_then(|card| {
                        card.choices.iter().position(|choice| {
                            choice.disabled.is_none()
                                && matches!(choice.kind, hbs_assist::acp::OptionKind::RejectOnce)
                        })
                    });
                (
                    self.history.iter().position(
                        |line| matches!(line, HistoryLine::Card { token: t, .. } if *t == token),
                    ),
                    reject.and_then(|index| {
                        self.permission_focus
                            .get(&token)
                            .and_then(|handles| handles.get(index))
                            .cloned()
                    }),
                )
            }
        };
        if let Some(row) = row {
            self.history_scroll.scroll_to_reveal_item(row);
        }
        match focus {
            Some(handle) => handle.focus(window, cx),
            None => {
                // No refusing button: the card's row is chosen and the history has the focus,
                // never an allowing button.
                self.history_chosen = row;
                self.history_focus.focus(window, cx);
            }
        }
        cx.notify();
        true
    }

    /// The closed conversation read, when one is.
    pub fn reading(&self) -> Option<&Arc<ClosedConversation>> {
        self.reading.as_ref()
    }

    /// Shows `closed` read-only (`hbs_view_conversation.md` 「닫은 대화」): its rows and cards as
    /// they were drawn, no input, no button that answers or goes on, [지금 대화로].
    pub fn show_closed(
        &mut self,
        closed: Arc<ClosedConversation>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.closed_picker = None;
        self.reading = Some(closed);
        self.history_chosen = None;
        self.history_scroll.scroll_to(gpui::ListOffset::default());
        self.update_history(cx);
        self.back_focus.focus(window, cx);
        cx.notify();
    }

    /// Back to the current conversation from a closed one read.
    pub fn show_current(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.reading.take().is_none() {
            return;
        }
        self.history_chosen = None;
        self.update_history(cx);
        self.history_scroll.scroll_to_end();
        self.history_focus.focus(window, cx);
        cx.notify();
    }

    /// `대화: 닫은 대화 열기` and the head's More item: the list of the conversations closed in
    /// this run, newest first, with the line of those the bound dropped. `false` when none was
    /// closed.
    pub fn open_closed_list(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let list = self.model.read(cx).closed_conversations();
        if list.conversations.is_empty() {
            return false;
        }
        let look = self.appearance.clone();
        let lang = look.read(cx).snapshot().language;
        let picker = cx.new(|cx| {
            Picker::new(
                look,
                lang.label("Choose a closed conversation", "닫은 대화 선택"),
                lang.label("No matching conversations", "일치하는 대화 없음"),
                8,
                window,
                cx,
            )
        });
        cx.subscribe_in(&picker, window, |this: &mut Self, p, event, w, cx| {
            if !this.closed_picker.as_ref().is_some_and(|o| o.picker == *p) {
                return;
            }
            match event {
                PickerEvent::Confirmed { index, .. } => {
                    let chosen = this.closed_picker.as_ref().and_then(|o| {
                        let at = (*o.shown.get(*index)?)?;
                        o.list.conversations.get(at).cloned()
                    });
                    if let Some(closed) = chosen {
                        this.show_closed(closed, w, cx);
                    }
                }
                PickerEvent::QueryChanged(q) => this.filter_closed(q, cx),
                PickerEvent::Dismissed => {
                    this.closed_picker = None;
                    this.focus.focus(w, cx);
                }
                PickerEvent::RenderFailed(reason) => {
                    cx.emit(ConversationAction::InputRefused(reason.clone()))
                }
                PickerEvent::Rejected(e) => cx.emit(ConversationAction::Rejected(
                    crate::ConversationRefusal::Input(*e),
                )),
            }
            cx.notify();
        })
        .detach();
        self.closed_picker = Some(ClosedPicker {
            picker: picker.clone(),
            list,
            shown: Vec::new(),
        });
        self.filter_closed("", cx);
        picker.focus_handle(cx).focus(window, cx);
        cx.notify();
        true
    }

    /// The closed conversations whose row matches `q`, and the line of the dropped (no choice).
    pub(super) fn filter_closed(&mut self, q: &str, cx: &mut Context<Self>) {
        let lang = self.appearance.read(cx).snapshot().language;
        let Some(open) = &mut self.closed_picker else {
            return;
        };
        let mut shown = Vec::new();
        let mut items: Vec<PickerItem> = open
            .list
            .conversations
            .iter()
            .enumerate()
            .filter_map(|(index, closed)| {
                let label = closed_row_text(lang, closed);
                let found = match_label(q, &label)?;
                shown.push(Some(index));
                Some(PickerItem {
                    id: format!("closed-{index}").into(),
                    label: label.into(),
                    detail: None,
                    hint: None,
                    matches: found.ranges,
                    disabled_reason: None,
                })
            })
            .collect();
        if open.list.dropped != 0 {
            shown.push(None);
            let text = dropped_closed_text(lang, open.list.dropped);
            items.push(PickerItem {
                id: "closed-dropped".into(),
                label: text.clone().into(),
                detail: None,
                hint: None,
                matches: Vec::new(),
                disabled_reason: Some(text.into()),
            });
        }
        match open.picker.update(cx, |v, cx| v.set_items(q, items, cx)) {
            Ok(true) => open.shown = shown,
            Ok(false) => {}
            Err(e) => {
                open.shown.clear();
                cx.emit(ConversationAction::Rejected(
                    crate::ConversationRefusal::Picker(e),
                ));
            }
        }
    }

    /// The line under the head while a closed conversation is read, with [지금 대화로], and the
    /// line that says the current conversation has cards waiting.
    pub(super) fn reading_head(
        &self,
        closed: &ClosedConversation,
        style: &hbs_ui::UiStyle,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let lang = style.language;
        let view = cx.weak_entity();
        let mut head = div().flex().flex_col().child(
            div()
                .flex()
                .items_center()
                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                .child(state_line(
                    &self.painted,
                    reading_text(lang, closed),
                    hbs_ui::icons::Icon::Info,
                    style,
                ))
                .child(
                    Button::new(
                        "back-to-current",
                        lang.label(BACK_TO_CURRENT.english, BACK_TO_CURRENT.korean),
                        &self.back_focus,
                        self.appearance.clone(),
                    )
                    .on_activate(move |window, cx| {
                        let _ = view.update(cx, |this, cx| this.show_current(window, cx));
                    }),
                ),
        );
        if !self.waiting.is_empty() {
            let count = self.waiting.len();
            head = head.child(state_line(
                &self.painted,
                hbs_ui::ui_format!(
                    lang,
                    "Current conversation · Awaiting operator answer · {count}",
                    "지금 대화 · 사람의 답을 기다림 · {count}건"
                ),
                hbs_ui::icons::Icon::Warning,
                style,
            ));
        }
        head
    }
}
