//! ACP session selection and the current conversation (contract 42).
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, ListState, Render,
    ScrollStrategy, SharedString, Window, actions, div, prelude::*,
};
use hbs_assist::operate::{CardAnswer, CardState, OperateSnapshot};
use hbs_assist::{Agent, Assist, ConversationSnapshot, LaunchTicket, Phase};
use hbs_ui::{
    Button, InputTextStyle, TextArea, TextAreaEvent, UiAppearance, focus_handle, focus_scope,
};
use std::collections::BTreeMap;
use std::sync::Arc;

mod chip_strip;
mod chips;
mod closed;
mod config;
mod header;
mod operations;
pub use chips::{AttachmentChoice, CarriedCopy, StepLabel};
pub use closed::{
    BACK_TO_CURRENT, NO_CLOSED_CONVERSATION, NO_WAITING_CARD, closed_row_text, discard_text,
    dropped_closed_text, reading_text,
};
pub const CONTEXT: &str = "HbsConversation";
actions!(hbs_conversation, [AllowOnce, RejectOnce]);
/// The conversation's actions and their default keys in [`CONTEXT`] (contract change KEY-C,
/// `hbs_view_conversation.md` KEY-C; `hbs_keymap.md` 12.1, 12.3) as `(id, keys, title in both
/// languages)`. Both are free: [허용] is an approval, not a confirmation (ADR 0065 decision 4).
/// The assembly declares them to the catalog and registers the effective table.
pub const CONVERSATION_KEYS: [(&str, &str, hbs_ui::UiPhrase); 2] = [
    (
        "conversation.allow_once",
        "shift-alt-a",
        hbs_ui::UiPhrase::new("Conversation: Allow once", "대화: 한 번 허용"),
    ),
    (
        "conversation.reject_once",
        "shift-alt-x",
        hbs_ui::UiPhrase::new("Conversation: Reject", "대화: 거부"),
    ),
];
/// The gpui binding of the conversation's action `id` for `keys` where the gpui context
/// `predicate` is active; `None` for an id that is not the conversation's, or keys or a
/// predicate gpui does not read.
pub fn key_binding(id: &str, keys: &str, predicate: &str, cx: &App) -> Option<KeyBinding> {
    let action: Box<dyn gpui::Action> = match id {
        "conversation.allow_once" => Box::new(AllowOnce),
        "conversation.reject_once" => Box::new(RejectOnce),
        _ => return None,
    };
    let context = gpui::KeyBindingContextPredicate::parse(predicate).ok()?;
    KeyBinding::load(keys, action, Some(context.into()), false, None, cx).ok()
}
#[derive(Clone, Debug)]
pub enum ConversationAction {
    Choose(Agent),
    ChooseAttachments,
    ToggleAttachment(hbs_assist::AttachmentId),
    Review,
    Close,
    Confirm(LaunchTicket),
    Dismiss,
    Submit(SharedString),
    SetOption(String, String),
    CancelTurn,
    Reject(hbs_assist::acp::PermissionToken),
    Select(hbs_assist::acp::PermissionToken, String),
    InputRefused(SharedString),
    Rejected(ConversationRefusal),
    /// The person's answer on the AI operation card `card` that waits for approval (contract
    /// 59, 4.1): [허용], [이 대화에서 늘 허용] or [거부], or their keys. The assembly gives it to
    /// the model (`Assist::answer_card`).
    AnswerOperation(u64, CardAnswer),
    /// [거두기] on the line of an operation allowed in the conversation (contract 59, 4.1): the
    /// assembly takes it off the conversation's allowed list (`Assist::revoke_allowed`).
    RevokeAllowed(&'static str),
    /// [설정 열기] beside a reason a setting fixes (package UXR-FLOW): the assembly opens the
    /// settings window at the setting of that index (`SettingKey::index`). Nothing is changed.
    OpenSetting(u8),
    /// [설정 열기] on the line `AI 조작 · 승인 없이 진행(설정 11)` (package UXR-FLOW).
    OpenApprovalSetting,
}
/// The title of `대화: 기다리는 카드로 가기` (package UXR-W3N, `hbs_keymap.md` 12.8): the focus to
/// the refusing button of the card that has waited longest; it answers nothing.
pub const GO_TO_WAITING_CARD: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new(
    "Conversation: Go to the waiting card",
    "대화: 기다리는 카드로 가기",
);
/// The title of `대화: 닫은 대화 열기` (package UXR-W3N, `hbs_keymap.md` 12.8): the list of the
/// conversations closed in this run of the app.
pub const OPEN_CLOSED_CONVERSATION: hbs_ui::UiPhrase = hbs_ui::UiPhrase::new(
    "Conversation: Open a closed conversation",
    "대화: 닫은 대화 열기",
);
/// The same in the head's More menu.
pub const OPEN_CLOSED_ITEM: hbs_ui::UiPhrase =
    hbs_ui::UiPhrase::new("Open a closed conversation", "닫은 대화 열기");
/// The words of the button that opens the setting a reason names (package UXR-FLOW).
pub const OPEN_SETTING: (&str, &str) = ("Open setting", "설정 열기");
/// How many history rows Page Up and Page Down move.
const HISTORY_PAGE_ROWS: usize = 10;
/// The height of one history row: the kit's row height, which holds a button, so a permission
/// card's choices are rows of the history like its lines.
fn history_row_height(style: &hbs_ui::UiStyle) -> gpui::Pixels {
    gpui::px(style.metrics.row_height())
}
/// One drawn row of the history: a message's caption or a piece of one of its lines, a piece of
/// a line of a pending permission card, or one of that card's choices.
#[derive(Clone, Debug, PartialEq, Eq)]
enum HistoryLine {
    /// A piece of the message `row` of the conversation's rows: its caption or a piece of a line
    /// of its body.
    Text {
        text: SharedString,
        caption: bool,
        row: usize,
    },
    /// One variable-height card with its heading, target line, metadata and choices.
    Card {
        text: SharedString,
        targets: SharedString,
        tooltip: SharedString,
        token: hbs_assist::acp::PermissionToken,
        count: usize,
    },
    /// A piece of a line of the AI operation card `card` (contract 59): its head, its grade or
    /// its arguments, or its state, drawn with the state's icon on its first piece.
    Operation {
        text: SharedString,
        card: u64,
        icon: Option<hbs_ui::icons::Icon>,
    },
    /// The three answers of the operation card `card`, which waits for approval.
    Answers { card: u64 },
    /// How many operation cards the card bound dropped, above the first card left.
    DroppedOperations { text: SharedString },
}
/// The history rows of `rows`, the pending `cards` and the AI operation cards of `operate` in
/// `language`: each message's caption, then each line of its body, as a paragraph wrapped at the viewport width. A card is drawn in the history at its tool's place (ux
/// 8.1): after the last row that reports its tool call (the call's reports and its permission
/// request). A card whose tool has no row left (the history dropped them for its size) comes
/// after the last row. The operation cards come last, in their order, ended ones too: a card
/// knows no tool call of the conversation, so none has a row of its own to follow (the report
/// of package AIC-V). Built when the conversation, its cards, the operations or the language
/// change, never while drawing.
fn history_lines(
    rows: &std::collections::VecDeque<hbs_assist::ConversationRow>,
    cards: &[hbs_assist::PermissionCard],
    operate: &OperateSnapshot,
    language: hbs_ui::UiLanguage,
) -> Vec<HistoryLine> {
    let places: Vec<Option<usize>> = cards
        .iter()
        .map(|card| {
            rows.iter()
                .rposition(|row| row.tool_call() == Some(card.tool.as_ref()))
        })
        .collect();
    let mut lines = Vec::new();
    let card_rows = |lines: &mut Vec<HistoryLine>, card: &hbs_assist::PermissionCard| {
        let title = card.title.clone().unwrap_or_else(|| card.tool.clone());
        let heading = hbs_ui::ui_format!(
            language,
            "Permission request · {title}",
            "권한 요청 · {title}"
        );
        let paths = card.locations.as_deref().unwrap_or_default();
        let targets = if paths.is_empty() {
            language
                .label("Not reported by the agent", "에이전트가 알리지 않음")
                .to_owned()
        } else {
            paths
                .iter()
                .map(SharedString::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        };
        lines.push(HistoryLine::Card {
            text: heading.into(),
            targets: targets.into(),
            tooltip: card_lines(language, card).join("\n").into(),
            token: card.token,
            count: card.choices.len(),
        });
    };
    for (index, row) in rows.iter().enumerate() {
        let body = row.body_in(domain_language(language));
        let repeated = cards
            .iter()
            .zip(&places)
            .any(|(c, place)| *place == Some(index) && c.title.as_ref() == Some(body));
        let card_heading = row.caption == hbs_assist::Caption::new("Permission", "권한")
            && places.contains(&Some(index));
        if !repeated && !card_heading {
            lines.push(HistoryLine::Text {
                text: language
                    .label(row.caption.english, row.caption.korean)
                    .into(),
                caption: true,
                row: index,
            });
        }
        for line in body.split('\n').filter(|_| !repeated) {
            {
                let text = line.strip_suffix('\r').unwrap_or(line).to_owned().into();
                lines.push(HistoryLine::Text {
                    text,
                    caption: false,
                    row: index,
                });
            }
        }
        for (card, place) in cards.iter().zip(&places) {
            if *place == Some(index) {
                card_rows(&mut lines, card);
            }
        }
    }
    for (card, place) in cards.iter().zip(&places) {
        if place.is_none() {
            card_rows(&mut lines, card);
        }
    }
    operation_rows(&mut lines, operate, language);
    lines
}
/// The rows of the AI operation cards (`hbs_view_conversation.md` 「AI 조작 카드」): the line of
/// the cards the card bound dropped, then each card's lines in pieces as a message's lines, and
/// the answers of a card that waits for approval. A card that ended keeps its rows.
fn operation_rows(
    lines: &mut Vec<HistoryLine>,
    operate: &OperateSnapshot,
    language: hbs_ui::UiLanguage,
) {
    if operate.dropped != 0 {
        lines.push(HistoryLine::DroppedOperations {
            text: operations::dropped_text(language, operate.dropped).into(),
        });
    }
    for card in operate.cards.iter() {
        for (text, icon) in operations::card_lines(language, card) {
            for (index, text) in text.lines().enumerate() {
                lines.push(HistoryLine::Operation {
                    text: text.to_owned().into(),
                    card: card.number,
                    icon: if index == 0 { icon } else { None },
                });
            }
        }
        if matches!(card.state, CardState::AwaitingApproval) {
            lines.push(HistoryLine::Answers { card: card.number });
        }
    }
}
/// The history rows of the closed conversation `closed` (ADR 0072): its rows as
/// [`history_lines`] makes them, without a pending card, then its operation cards' lines as
/// they were drawn, with the line of the cards the bound dropped. No card has answers.
fn closed_history_lines(
    closed: &hbs_assist::ClosedConversation,
    language: hbs_ui::UiLanguage,
) -> Vec<HistoryLine> {
    let mut lines = history_lines(&closed.rows, &[], &OperateSnapshot::closed(), language);
    if closed.dropped_cards != 0 {
        lines.push(HistoryLine::DroppedOperations {
            text: operations::dropped_text(language, closed.dropped_cards).into(),
        });
    }
    for card in closed.cards.iter() {
        for (text, icon) in operations::closed_card_lines(language, card) {
            for (index, text) in text.lines().enumerate() {
                lines.push(HistoryLine::Operation {
                    text: text.to_owned().into(),
                    card: card.number,
                    icon: if index == 0 { icon } else { None },
                });
            }
        }
    }
    lines
}
pub struct ConversationPanel {
    header: Option<header::Controls>,
    docked_header: bool,
    painted: hbs_ui::TextFrame,
    /// The history as drawn rows, for the snapshot `history_basis`, its cards `history_cards`
    /// and `history_language`.
    history: Arc<[HistoryLine]>,
    history_basis: Option<Arc<std::collections::VecDeque<hbs_assist::ConversationRow>>>,
    history_cards: Option<Arc<Vec<hbs_assist::PermissionCard>>>,
    history_operations: Option<Arc<OperateSnapshot>>,
    /// The closed conversation the history was built from, when one is read.
    history_reading: Option<Arc<hbs_assist::ClosedConversation>>,
    history_language: hbs_ui::UiLanguage,
    /// The closed conversation read instead of the current one (ADR 0072): read-only.
    reading: Option<Arc<hbs_assist::ClosedConversation>>,
    /// The list of the closed conversations, while it is open.
    closed_picker: Option<closed::ClosedPicker>,
    /// The cards that wait on their buttons, with the order they began to wait in.
    waiting: BTreeMap<closed::Waiting, u64>,
    waiting_seq: u64,
    /// The focus of [지금 대화로].
    back_focus: FocusHandle,
    /// The AI operations drawn: the model's snapshot as `show_operations` last took it.
    operations: Arc<OperateSnapshot>,
    /// The lines under the panel's head for `operations`, made when it or the language changes.
    operation_head: Arc<[operations::HeadLine]>,
    /// The focus of the three answers of each operation card that waits for approval.
    operation_focus: BTreeMap<u64, [FocusHandle; 3]>,
    /// The focus of [거두기] of each operation allowed in the conversation.
    revoke_focus: BTreeMap<&'static str, FocusHandle>,
    /// The counts of the change summary bar (ux 8.1) for the review it was made from; made off
    /// the render when the review changes.
    summary: Option<(Arc<hbs_assist::ReviewSnapshot>, hbs_assist::ReviewSummary)>,
    summary_task: Option<gpui::Task<()>>,
    history_scroll: ListState,
    history_focus: FocusHandle,
    /// The history row the person chose (a click, or the keys while the history has focus):
    /// Ctrl+C copies the words of its message or card (FR-UXB-13).
    history_chosen: Option<usize>,
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 6],
    /// The focus of [설정 열기] beside each agent's path reason, and of the line of setting 11
    /// (package UXR-FLOW).
    setting_buttons: [FocusHandle; 4],
    chips: Arc<[AttachmentChoice]>,
    chip_strip: chip_strip::ChipStrip,
    attachment_picker: Option<chips::AttachPicker>,
    input: Entity<TextArea>,
    send_focus: FocusHandle,
    options: Option<config::Options>,
    permission_focus:
        std::collections::BTreeMap<hbs_assist::acp::PermissionToken, Vec<FocusHandle>>,
}
impl EventEmitter<ConversationAction> for ConversationPanel {}
impl Focusable for ConversationPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl ConversationPanel {
    pub fn new(
        model: Entity<Assist>,
        appearance: Entity<UiAppearance>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input =
            cx.new(|cx| TextArea::new(appearance.clone(), InputTextStyle::Ui, 4, window, cx));
        let lang = appearance.read(cx).snapshot().language;
        input.update(cx, |input, cx| {
            let _ = input.set_placeholder(
                lang.label("Write a message…", "메시지를 입력하세요…"),
                window,
                cx,
            );
        });
        cx.subscribe_in(
            &input,
            window,
            |this: &mut Self, _, event, _, cx| match event {
                TextAreaEvent::Submitted(text)
                    if !text.trim().is_empty()
                        && matches!(this.frame(cx).phase, Phase::Ready(_)) =>
                {
                    cx.emit(ConversationAction::Submit(text.clone()));
                }
                TextAreaEvent::Changed(_) => cx.notify(),
                TextAreaEvent::Cancelled if matches!(this.frame(cx).phase, Phase::Prompt(_)) => {
                    cx.emit(ConversationAction::CancelTurn)
                }
                TextAreaEvent::Rejected(reason) => cx.emit(ConversationAction::Rejected(
                    ConversationRefusal::Input(*reason),
                )),
                TextAreaEvent::RenderFailed(reason) => {
                    cx.emit(ConversationAction::InputRefused(reason.clone()))
                }
                _ => {}
            },
        )
        .detach();
        cx.observe_in(&model, window, |this: &mut Self, _, window, cx| {
            this.refresh_header(window, cx);
            let frame = this.frame(cx);
            if this.options.as_ref().is_some_and(|opened| {
                !frame
                    .config
                    .as_ref()
                    .is_some_and(|basis| Arc::ptr_eq(basis, &opened.basis))
                    || !matches!(frame.phase, Phase::Ready(_))
            }) {
                this.options = None;
                this.buttons[2].focus(window, cx);
            }
            this.permission_focus
                .retain(|token, _| frame.permissions.iter().any(|card| card.token == *token));
            for card in frame.permissions.iter() {
                this.permission_focus
                    .entry(card.token)
                    .or_insert_with(|| card.choices.iter().map(|_| focus_handle(10, cx)).collect());
            }
            this.input.update(cx, |text, cx| {
                text.set_disabled(!matches!(frame.phase, Phase::Ready(_)), window, cx)
            });
            let operations = this.model.read(cx).operations();
            this.show_operations(operations, window, cx);
            this.track_waits(cx);
            this.update_history(cx);
            this.update_summary(cx);
            cx.notify();
        })
        .detach();
        let mut language = appearance.read(cx).snapshot().language;
        let mut chip_metrics = appearance.read(cx).snapshot().metrics;
        cx.observe_in(
            &appearance,
            window,
            move |this: &mut Self, appearance, window, cx| {
                let style = appearance.read(cx).snapshot();
                let next = style.language;
                if next != language || style.metrics != chip_metrics {
                    chip_metrics = style.metrics;
                    this.prepare_chip_strip(cx);
                }
                if next == language {
                    cx.notify();
                    return;
                }
                language = next;
                this.refresh_header(window, cx);
                this.input.update(cx, |input, cx| {
                    let _ = input.set_placeholder(
                        next.label("Write a message…", "메시지를 입력하세요…"),
                        window,
                        cx,
                    );
                });
                this.translate_attachments(next, window, cx);
                this.update_operation_head(cx);
                this.update_history(cx);
                if let Some(options) = &this.options {
                    let lang = appearance.read(cx).snapshot().language;
                    options.picker.update(cx, |p, cx| {
                        p.set_labels(
                            lang.label("Session options", "세션 선택지"),
                            lang.label("No matching options", "일치하는 선택지 없음"),
                            window,
                            cx,
                        )
                    });
                }
                cx.notify();
            },
        )
        .detach();
        let initial = model.read(cx).conversation();
        let permission_focus = initial
            .permissions
            .iter()
            .map(|card| {
                (
                    card.token,
                    card.choices.iter().map(|_| focus_handle(10, cx)).collect(),
                )
            })
            .collect();
        input.update(cx, |text, cx| {
            text.set_disabled(!matches!(initial.phase, Phase::Ready(_)), window, cx)
        });
        let operations = model.read(cx).operations();
        let mut panel = Self {
            header: None,
            docked_header: false,
            history: Arc::from([]),
            history_basis: None,
            history_cards: None,
            history_operations: None,
            history_reading: None,
            history_language: appearance.read(cx).snapshot().language,
            reading: None,
            closed_picker: None,
            waiting: BTreeMap::new(),
            waiting_seq: 0,
            back_focus: focus_handle(1, cx),
            operations: Arc::new(OperateSnapshot::closed()),
            operation_head: Arc::from([]),
            operation_focus: BTreeMap::new(),
            revoke_focus: BTreeMap::new(),
            summary: None,
            summary_task: None,
            history_scroll: ListState::new(0, gpui::ListAlignment::Top, gpui::px(0.)),
            history_focus: focus_handle(0, cx),
            history_chosen: None,
            painted: Default::default(),
            model,
            input,
            send_focus: focus_handle(6, cx),
            options: None,
            chips: Arc::default(),
            chip_strip: chip_strip::ChipStrip::new(),
            attachment_picker: None,
            permission_focus,
            appearance,
            focus: focus_handle(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(i as isize + 1, cx)),
            setting_buttons: std::array::from_fn(|_| focus_handle(0, cx)),
        };
        panel.show_operations(operations, window, cx);
        panel.track_waits(cx);
        panel.refresh_header(window, cx);
        panel.update_history(cx);
        panel.update_summary(cx);
        panel
    }
    /// Shows the AI operations of `snapshot`, the model's `Assist::operations` (the panel takes
    /// it whenever the model changes): the card lines and the lines under the head are made
    /// here, not while drawing. A card that comes to wait for approval while the panel holds the
    /// focus and no other card's button has it takes the focus on its [거부] (`ux.md` 8.1: the
    /// first focus is [거부]); when a card's answers go away while one of them has the focus,
    /// the history takes it.
    pub fn show_operations(
        &mut self,
        snapshot: Arc<OperateSnapshot>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if Arc::ptr_eq(&snapshot, &self.operations) {
            return;
        }
        let awaiting: Vec<u64> = snapshot
            .cards
            .iter()
            .filter(|card| matches!(card.state, CardState::AwaitingApproval))
            .map(|card| card.number)
            .collect();
        let in_panel = self.focus.contains_focused(window, cx);
        let on_card = self
            .permission_focus
            .values()
            .map(|handles| handles.as_slice())
            .chain(
                self.operation_focus
                    .values()
                    .map(|handles| handles.as_slice()),
            )
            .flatten()
            .any(|handle| handle.is_focused(window));
        let gone_focused = self
            .operation_focus
            .iter()
            .filter(|(card, _)| !awaiting.contains(card))
            .flat_map(|(_, handles)| handles.iter())
            .any(|handle| handle.is_focused(window));
        self.operation_focus
            .retain(|card, _| awaiting.contains(card));
        let mut arrived = None;
        for card in awaiting {
            if let std::collections::btree_map::Entry::Vacant(entry) =
                self.operation_focus.entry(card)
            {
                entry.insert(std::array::from_fn(|_| focus_handle(10, cx)));
                arrived.get_or_insert(card);
            }
        }
        self.revoke_focus
            .retain(|name, _| snapshot.allowed.contains(name));
        for name in snapshot.allowed.iter() {
            self.revoke_focus
                .entry(*name)
                .or_insert_with(|| focus_handle(10, cx));
        }
        self.operations = snapshot;
        if gone_focused {
            self.history_focus.focus(window, cx);
        }
        if let Some(card) = arrived
            && in_panel
            && (!on_card || gone_focused)
            && let Some([.., refuse]) = self.operation_focus.get(&card)
        {
            refuse.focus(window, cx);
        }
        self.update_operation_head(cx);
        self.track_waits(cx);
        self.update_history(cx);
        cx.notify();
    }
    /// Remakes the lines under the head for the operations drawn, in the window's language.
    fn update_operation_head(&mut self, cx: &mut Context<Self>) {
        let language = self.appearance.read(cx).snapshot().language;
        self.operation_head = operations::head_lines(language, &self.operations).into();
    }
    /// Counts the review for the change summary bar in the background when the review changed
    /// (ux 8.1). A review that proposes nothing has no bar.
    fn update_summary(&mut self, cx: &mut Context<Self>) {
        let review = self.model.read(cx).review();
        let current = self
            .summary
            .as_ref()
            .is_some_and(|(basis, _)| Arc::ptr_eq(basis, &review));
        if current {
            return;
        }
        self.summary = None;
        if review.rows.is_empty() {
            self.summary_task = None;
            return;
        }
        let work = review.clone();
        let task = cx.background_spawn(async move { work.summary() });
        self.summary_task = Some(cx.spawn(async move |this, cx| {
            let counted = task.await;
            let _ = this.update(cx, |this, cx| {
                if Arc::ptr_eq(&this.model.read(cx).review(), &review)
                    && let Some(counted) = counted
                {
                    this.summary = Some((review, counted));
                    cx.notify();
                }
            });
        }));
    }
    /// Rebuilds the history rows when the conversation, the operations drawn or the language
    /// changed. A history that was at its end (or fits) follows the newest row; one the person
    /// scrolled up stays where it is (FR-UXB-3).
    fn update_history(&mut self, cx: &mut Context<Self>) {
        let conversation = self.model.read(cx).conversation();
        let reading = self.reading.clone();
        // A closed conversation read shows its own rows and cards (ADR 0072).
        let rows = reading
            .as_ref()
            .map_or_else(|| conversation.rows.clone(), |closed| closed.rows.clone());
        let cards = conversation.permissions.clone();
        let operations = self.operations.clone();
        let language = self.appearance.read(cx).snapshot().language;
        let same_reading = match (&self.history_reading, &reading) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same_reading
            && self
                .history_basis
                .as_ref()
                .is_some_and(|basis| Arc::ptr_eq(basis, &rows))
            && self
                .history_cards
                .as_ref()
                .is_some_and(|basis| Arc::ptr_eq(basis, &cards))
            && self
                .history_operations
                .as_ref()
                .is_some_and(|basis| Arc::ptr_eq(basis, &operations))
            && self.history_language == language
        {
            return;
        }
        let follow = self.history_scroll.is_scrolled_to_end() != Some(false);
        let history: Arc<[HistoryLine]> = match &reading {
            Some(closed) => closed_history_lines(closed, language).into(),
            None => history_lines(&rows, &cards, &operations, language).into(),
        };
        // The chosen row stays chosen while it is the same row; one the rebuild moved or
        // removed is no longer chosen (no other row is chosen in its place).
        self.history_chosen = self
            .history_chosen
            .filter(|&i| history.get(i).is_some() && history.get(i) == self.history.get(i));
        let top = self.history_scroll.logical_scroll_top();
        self.history_scroll.reset(history.len());
        if !follow && top.item_ix < history.len() {
            self.history_scroll.scroll_to(top);
        }
        self.history = history;
        self.history_basis = Some(rows);
        self.history_cards = Some(cards);
        self.history_operations = Some(operations);
        self.history_reading = reading;
        self.history_language = language;
        if follow {
            self.history_scroll.scroll_to_end();
        }
    }
    /// The words Ctrl+C copies for the history row `index` (FR-UXB-13): the whole body of its
    /// message in the window's language (its caption when the body is empty), not the piece the
    /// row draws; for a permission card's row, the card's lines.
    fn history_copy_text(&self, index: usize, cx: &App) -> Option<String> {
        let language = self.appearance.read(cx).snapshot().language;
        match self.history.get(index)? {
            HistoryLine::Text { row, .. } => {
                let row = self.history_basis.as_ref()?.get(*row)?;
                let body = row.body_in(domain_language(language));
                Some(if body.is_empty() {
                    language
                        .label(row.caption.english, row.caption.korean)
                        .to_owned()
                } else {
                    body.to_string()
                })
            }
            HistoryLine::Card { token, .. } => {
                let card = self
                    .history_cards
                    .as_ref()?
                    .iter()
                    .find(|card| card.token == *token)?;
                let title = card.title.clone().unwrap_or_else(|| card.tool.clone());
                let mut lines = vec![title.to_string()];
                lines.extend(card_lines(language, card));
                Some(lines.join("\n"))
            }
            // An operation card's row gives the card's lines, as a permission card's does.
            HistoryLine::Operation { card, .. } if self.history_reading.is_some() => {
                let card = self
                    .history_reading
                    .as_ref()?
                    .cards
                    .iter()
                    .find(|drawn| drawn.number == *card)?;
                let lines: Vec<String> = operations::closed_card_lines(language, card)
                    .into_iter()
                    .map(|(text, _)| text)
                    .collect();
                Some(lines.join("\n"))
            }
            HistoryLine::Operation { card, .. } | HistoryLine::Answers { card } => {
                let card = self
                    .history_operations
                    .as_ref()?
                    .cards
                    .iter()
                    .find(|drawn| drawn.number == *card)?;
                let lines: Vec<String> = operations::card_lines(language, card)
                    .into_iter()
                    .map(|(text, _)| text)
                    .collect();
                Some(lines.join("\n"))
            }
            HistoryLine::DroppedOperations { text } => Some(text.to_string()),
        }
    }
    /// The history's keys while it has focus: the chosen row up or down, a page, the first or
    /// last row (the view follows), and Ctrl+C for the chosen row's words.
    fn history_key(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let copy = gpui::Modifiers {
            control: true,
            ..Default::default()
        };
        if key.modifiers == copy && key.key == "c" {
            if let Some(text) = self
                .history_chosen
                .and_then(|index| self.history_copy_text(index, cx))
            {
                hbs_ui::clipboard::write_text(text, cx);
                cx.stop_propagation();
            }
            return;
        }
        if key.modifiers != gpui::Modifiers::default() {
            return;
        }
        let top = self.history_scroll.logical_scroll_top().item_ix;
        let last = self.history.len().saturating_sub(1);
        let chosen = self.history_chosen.unwrap_or(top);
        let (row, strategy) = match key.key.as_str() {
            "up" => (chosen.saturating_sub(1), ScrollStrategy::Nearest),
            "down" => (chosen.saturating_add(1).min(last), ScrollStrategy::Nearest),
            "pageup" => (top.saturating_sub(HISTORY_PAGE_ROWS), ScrollStrategy::Top),
            "pagedown" => (
                top.saturating_add(HISTORY_PAGE_ROWS).min(last),
                ScrollStrategy::Top,
            ),
            "home" => (0, ScrollStrategy::Top),
            "end" => {
                self.history_chosen = (!self.history.is_empty()).then_some(last);
                self.history_scroll.scroll_to_end();
                cx.stop_propagation();
                cx.notify();
                return;
            }
            _ => return,
        };
        self.history_chosen = (!self.history.is_empty()).then_some(row);
        if matches!(strategy, ScrollStrategy::Top) {
            self.history_scroll.scroll_to(gpui::ListOffset {
                item_ix: row,
                offset_in_item: gpui::px(0.),
            });
        } else {
            self.history_scroll.scroll_to_reveal_item(row);
        }
        cx.stop_propagation();
        cx.notify();
    }
    /// Shift+Alt+A and Shift+Alt+X (ux 8.1): the AI operation card whose answers have the focus
    /// takes them as [허용] and [거부]; else the permission card whose choices have it, or the
    /// one permission card when no operation card waits beside it. With cards of both kinds
    /// waiting and none focused, nothing is chosen.
    fn permission_key(&self, reject: bool, window: &mut Window, cx: &mut Context<Self>) {
        // A closed conversation read answers nothing (ADR 0072).
        if self.reading.is_some() {
            return;
        }
        if let Some(card) = self
            .operation_focus
            .iter()
            .find(|(_, handles)| handles.iter().any(|handle| handle.is_focused(window)))
            .map(|(card, _)| *card)
        {
            let answer = if reject {
                CardAnswer::Refuse
            } else {
                CardAnswer::Allow
            };
            cx.emit(ConversationAction::AnswerOperation(card, answer));
            return;
        }
        let frame = self.frame(cx);
        let index = if frame.permissions.len() == 1 && self.operation_focus.is_empty() {
            Some(0)
        } else {
            frame.permissions.iter().position(|card| {
                self.permission_focus
                    .get(&card.token)
                    .is_some_and(|handles| handles.iter().any(|h| h.is_focused(window)))
            })
        };
        let Some(card) = index.and_then(|i| frame.permissions.get(i)) else {
            return;
        };
        if reject {
            cx.emit(ConversationAction::Reject(card.token));
        } else if let Some(once) = card.choices.iter().find(|o| {
            o.disabled.is_none() && matches!(o.kind, hbs_assist::acp::OptionKind::AllowOnce)
        }) {
            cx.emit(ConversationAction::Select(card.token, once.id.clone()));
        }
    }

    /// The history region (FX-UI3): a virtual list of the rows the history holds, a pending
    /// card at its tool's place with its choices, an operation card's answers. The current
    /// conversation's, or the closed one's when one is read (it has neither).
    fn history_list(
        &self,
        frame: &ConversationSnapshot,
        style: hbs_ui::UiStyle,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let language = style.language;
        let history = self.history.clone();
        let row_height = history_row_height(&style);
        // What a row of the history draws needs, cloned once: a pending card is drawn in
        // the history at its tool's place (ux 8.1), its choices as buttons.
        let cards = frame.permissions.clone();
        let handles = Arc::new(self.permission_focus.clone());
        let answering = Arc::new(self.operation_focus.clone());
        let painted = self.painted.clone();
        let appearance = self.appearance.clone();
        let view = cx.weak_entity();
        let chosen = self.history_chosen;
        let chosen_background = style.theme.color(hbs_ui::theme::Token::ElementSelected);
        div()
            .id("conversation-history-region")
            .border_t_1()
            .border_color(style.theme.color(hbs_ui::theme::Token::Border))
            .debug_selector(|| HISTORY_SELECTOR.into())
            .track_focus(&self.history_focus)
            .on_key_down(cx.listener(|this, event, _, cx| this.history_key(event, cx)))
            // The rest of the region's height, not a fixed one (FX-UI3; it was 320
            // px, more than the auxiliary region's default height of 12rem), and
            // never fewer than `HISTORY_ROWS_MIN` rows. The list is virtual: only the
            // rows that fit are built.
            .flex_1()
            .pt(style.metrics.gap(hbs_ui::metrics::Space::Gap))
            .min_h(row_height * HISTORY_ROWS_MIN as f32)
            .child(
                gpui::list(self.history_scroll.clone(), move |i, _, _| {
                    let choose = view.clone();
                    let mut row = div()
                        .id(("conversation-history-row", i))
                        .min_h(row_height)
                        .w_full()
                        .px(gpui::px(style.metrics.padding()))
                        // A click chooses the row for Ctrl+C (FR-UXB-13).
                        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            let _ = choose.update(cx, |this, cx| {
                                this.history_chosen = Some(i);
                                window.focus(&this.history_focus, cx);
                                cx.notify();
                            });
                        });
                    if chosen == Some(i) {
                        row = row
                            .bg(chosen_background)
                            .debug_selector(|| HISTORY_CHOSEN_SELECTOR.into());
                    }
                    match &history[i] {
                        HistoryLine::Text {
                            text,
                            caption: true,
                            ..
                        } => row
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_size(gpui::px(style.metrics.secondary_size()))
                            .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted))
                            .child(hbs_ui::painted_text(text.clone())),
                        HistoryLine::Text { text, .. } => {
                            row.child(hbs_ui::painted_text(text.clone()))
                        }
                        HistoryLine::Card {
                            text,
                            targets,
                            tooltip,
                            token,
                            count,
                        } => {
                            let mut choices = div()
                                .debug_selector(move || format!("permission-choices-{i}"))
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight));
                            for choice in 0..*count {
                                if let Some(items) = choice_row(
                                    &cards,
                                    &handles,
                                    *token,
                                    choice,
                                    language,
                                    &appearance,
                                    &view,
                                ) {
                                    choices = choices.children(items);
                                }
                            }
                            // The mock's `.permcard`: `padding: 8px 10px`, its
                            // lines and its buttons 8 DIP apart (package FU3-UI).
                            row.child(
                                div()
                                    .debug_selector(move || format!("permission-card-{i}"))
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .border_1()
                                    .border_color(style.theme.color(hbs_ui::theme::Token::Border))
                                    .px(style.metrics.gap(hbs_ui::metrics::Space::Inset))
                                    .py(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                                    .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                                    .child(
                                        card_text(&painted, text.clone())
                                            .text_size(gpui::px(style.metrics.body_size()))
                                            .font_weight(gpui::FontWeight::SEMIBOLD),
                                    )
                                    .child(
                                        div()
                                            .debug_selector(move || {
                                                format!("permission-targets-{i}")
                                            })
                                            .min_w_0()
                                            .child(
                                                hbs_ui::TruncatedLabel::new(
                                                    ("permission-targets", i),
                                                    targets.clone(),
                                                    appearance.clone(),
                                                )
                                                .secondary()
                                                .color(hbs_ui::theme::Token::TextMuted)
                                                .with_tooltip(tooltip.clone()),
                                            ),
                                    )
                                    .when(*count > 0, |card| card.child(choices)),
                            )
                        }
                        HistoryLine::Operation {
                            text,
                            icon: Some(icon),
                            ..
                        } => row
                            .pl(style.metrics.gap(hbs_ui::metrics::Space::Wide)
                                + style.metrics.gap(hbs_ui::metrics::Space::Gap))
                            .child(state_line(&painted, text.clone(), *icon, &style)),
                        HistoryLine::Operation { text, .. }
                        | HistoryLine::DroppedOperations { text } => row
                            .border_l_1()
                            .border_color(style.theme.color(hbs_ui::theme::Token::BorderFocused))
                            .pl(gpui::px(style.metrics.padding()))
                            .child(card_text(&painted, text.clone())),
                        HistoryLine::Answers { card } => {
                            let card = *card;
                            let refuse = view.clone();
                            let row = row
                                .pl(style.metrics.gap(hbs_ui::metrics::Space::Wide)
                                    + style.metrics.gap(hbs_ui::metrics::Space::Gap))
                                .flex()
                                .items_center()
                                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                                // Escape on an answer is [거부] (ux 8.1).
                                .on_key_down(move |event, _, cx| {
                                    if event.keystroke.key == "escape"
                                        && event.keystroke.modifiers == gpui::Modifiers::default()
                                    {
                                        let _ = refuse.update(cx, |_, cx| {
                                            cx.emit(ConversationAction::AnswerOperation(
                                                card,
                                                CardAnswer::Refuse,
                                            ))
                                        });
                                        cx.stop_propagation();
                                    }
                                });
                            match answer_row(&answering, card, language, &appearance, &view) {
                                Some(children) => row.children(children),
                                None => row,
                            }
                        }
                    }
                    .into_any_element()
                })
                .size_full(),
            )
            .into_any_element()
    }

    /// The input of a conversation whose session ended (ADR 0072): there, but off, and the send
    /// button off with `쓸 수 없음(에이전트 세션 닫힘)`.
    fn closed_input(&self, style: &hbs_ui::UiStyle) -> gpui::Div {
        let language = style.language;
        let reason: SharedString = unavailable(
            language,
            word(language, hbs_assist::StatusWord::AgentClosed),
        )
        .into();
        div()
            .flex_none()
            .flex()
            .flex_col()
            .p(gpui::px(style.metrics.padding()))
            .gap(gpui::px(style.metrics.space()))
            .child(self.input.clone())
            .child(
                div().flex().items_center().justify_end().child(
                    Button::new(
                        "send-message",
                        language.label("Send", "보내기"),
                        &self.send_focus,
                        self.appearance.clone(),
                    )
                    .kind(hbs_ui::ButtonKind::Primary)
                    .disabled_reason(Some(reason)),
                ),
            )
    }

    pub fn input(&self) -> Entity<TextArea> {
        self.input.clone()
    }

    /// Clear the submitted draft only once the assembly has begun that turn.
    pub fn sent(&mut self, accepted: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.input.read(cx).value() == accepted {
            self.input.update(cx, |input, cx| {
                // set_value emits Rejected for the view subscription if composition is active.
                let _result = input.set_value("", window, cx);
            });
        }
    }
    pub fn painted_text(&self) -> Vec<gpui::SharedString> {
        self.painted.texts()
    }
    pub fn frame(&self, cx: &App) -> Arc<ConversationSnapshot> {
        self.model.read(cx).conversation()
    }
}
fn domain_language(lang: hbs_ui::UiLanguage) -> hbs_assist::Language {
    match lang {
        hbs_ui::UiLanguage::English => hbs_assist::Language::English,
        hbs_ui::UiLanguage::Korean => hbs_assist::Language::Korean,
    }
}
fn unavailable(language: hbs_ui::UiLanguage, reason: &str) -> String {
    hbs_assist::unavailable(domain_language(language), reason)
}
fn word(language: hbs_ui::UiLanguage, word: hbs_assist::StatusWord) -> &'static str {
    let phrase = word.phrase();
    language.label(phrase.english, phrase.korean)
}
/// A state line of the panel: its icon beside its painted words (ux.md 3: every status label
/// is an icon and words; FR-UXB-10). It carries the kit's status selector,
/// `status:<icon file>:<words>`, for windowless tests.
fn state_line(
    painted: &hbs_ui::TextFrame,
    text: impl Into<SharedString>,
    icon: hbs_ui::icons::Icon,
    style: &hbs_ui::UiStyle,
) -> gpui::AnyElement {
    use hbs_ui::{icons::Icon, theme::Token};
    let text = text.into();
    let token = match icon {
        Icon::Warning => Token::Warning,
        Icon::Error => Token::Error,
        Icon::Success => Token::Success,
        _ => Token::Info,
    };
    let words = text.clone();
    div()
        .debug_selector(move || format!("status:{}:{words}", icon.file_name()))
        .flex()
        .items_center()
        .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
        .child(icon.draw(style.theme, token, style.metrics))
        .child(painted.label(text))
        .into_any_element()
}
/// The lines of a permission card under its title (FR-UXB-16): the tool's kind as the agent
/// wrote it, each location it acts on, and its call id. What the agent did not say is said to
/// be unsaid.
fn card_lines(language: hbs_ui::UiLanguage, card: &hbs_assist::PermissionCard) -> Vec<String> {
    let unsaid = language.label("Not reported by the agent", "에이전트가 알리지 않음");
    let mut lines = vec![hbs_ui::ui_format!(
        language,
        "Kind · {}",
        "종류 · {}",
        card.kind.as_deref().unwrap_or(unsaid)
    )];
    match card.locations.as_deref() {
        Some(paths) if !paths.is_empty() => lines.extend(
            paths
                .iter()
                .map(|p| hbs_ui::ui_format!(language, "Target · {p}", "대상 · {p}")),
        ),
        _ => lines.push(hbs_ui::ui_format!(
            language,
            "Target · {unsaid}",
            "대상 · {unsaid}"
        )),
    }
    lines.push(hbs_ui::ui_format!(
        language,
        "Tool call · {}",
        "도구 호출 · {}",
        card.tool
    ));
    lines
}
/// The debug selector of the history region, for windowless tests of what is drawn in it.
pub const HISTORY_SELECTOR: &str = "conversation-history";
/// The fewest rows of the history the panel keeps when its region is low ([출발점], FX-UI3): the
/// history takes the region's height the other rows leave, and this many rows at least.
pub const HISTORY_ROWS_MIN: usize = 3;
/// The debug selector of the chosen history row (FR-UXB-13), for windowless tests.
pub const HISTORY_CHOSEN_SELECTOR: &str = "conversation-history-chosen";
/// Words drawn and recorded in the frame, with the kit's text selector for their bounds.
fn card_text(painted: &hbs_ui::TextFrame, text: impl Into<SharedString>) -> gpui::Div {
    let text = text.into();
    let words = text.clone();
    div()
        .debug_selector(move || hbs_ui::text_selector(&words))
        .child(painted.label(text))
}
/// What a choice row of a pending card draws: the choice's button with the agent's name for it,
/// and why it is off when it is. `None` when the card or the choice is gone from the frame.
fn choice_row(
    cards: &[hbs_assist::PermissionCard],
    handles: &std::collections::BTreeMap<hbs_assist::acp::PermissionToken, Vec<FocusHandle>>,
    token: hbs_assist::acp::PermissionToken,
    choice: usize,
    language: hbs_ui::UiLanguage,
    appearance: &Entity<UiAppearance>,
    view: &gpui::WeakEntity<ConversationPanel>,
) -> Option<Vec<gpui::AnyElement>> {
    let card = cards.iter().find(|card| card.token == token)?;
    let option = card.choices.get(choice)?;
    let focus = handles.get(&token)?.get(choice)?;
    let action = ConversationAction::Select(token, option.id.clone());
    let view = view.clone();
    let mut children = vec![
        Button::new(
            ("permission-option", choice),
            option.name.clone(),
            focus,
            appearance.clone(),
        )
        .kind(if choice == 0 {
            hbs_ui::ButtonKind::Primary
        } else {
            hbs_ui::ButtonKind::Text
        })
        .disabled(option.disabled.is_some())
        .on_activate(move |_, cx| {
            let _ = view.update(cx, |_, cx| cx.emit(action.clone()));
        })
        .into_any_element(),
    ];
    if let Some(why) = &option.disabled {
        children.push(
            unavailable(
                language,
                language.label(why.caption.english, why.caption.korean),
            )
            .into_any_element(),
        );
        children.push(
            why.body_in(domain_language(language))
                .clone()
                .into_any_element(),
        );
    }
    Some(children)
}
/// The answers of the operation card `card` that waits for approval (contract 59, 4.1): [허용],
/// [이 대화에서 늘 허용] and [거부], each a button that gives the answer to the assembly. `None`
/// when the card no longer waits in the frame.
fn answer_row(
    handles: &BTreeMap<u64, [FocusHandle; 3]>,
    card: u64,
    language: hbs_ui::UiLanguage,
    appearance: &Entity<UiAppearance>,
    view: &gpui::WeakEntity<ConversationPanel>,
) -> Option<Vec<gpui::AnyElement>> {
    let handles = handles.get(&card)?;
    let answers = [
        (language.label("Allow", "허용"), CardAnswer::Allow),
        (
            language.label("Always allow in this conversation", "이 대화에서 늘 허용"),
            CardAnswer::AllowInConversation,
        ),
        (language.label("Refuse", "거부"), CardAnswer::Refuse),
    ];
    Some(
        answers
            .into_iter()
            .zip(handles)
            .enumerate()
            .map(|(index, ((label, answer), focus))| {
                let view = view.clone();
                Button::new(
                    ("operation-answer", index),
                    label,
                    focus,
                    appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = view.update(cx, |_, cx| {
                        cx.emit(ConversationAction::AnswerOperation(card, answer))
                    });
                })
                .into_any_element()
            })
            .collect(),
    )
}
/// The words of the change summary bar (ux 8.1): the files with a proposed change and the
/// lines their compared changes remove and add; files whose change could not be compared are
/// named apart, since their lines are not counted (and with no compared file, no line count).
fn summary_text(language: hbs_ui::UiLanguage, s: &hbs_assist::ReviewSummary) -> String {
    let files = if s.files == 1 {
        language.label("1 file", "파일 1개").to_owned()
    } else {
        hbs_ui::ui_format!(language, "{} files", "파일 {}개", s.files)
    };
    let mut text = hbs_ui::ui_format!(
        language,
        "Proposed changes · {files}",
        "변경 제안 · {files}"
    );
    // Lines are counted only over the files that were compared.
    if s.files > s.uncounted {
        text.push_str(&hbs_ui::ui_format!(
            language,
            " · Lines −{} +{}",
            " · 줄 −{} +{}",
            s.removed,
            s.added
        ));
    }
    if s.uncounted != 0 {
        text.push_str(&if s.uncounted == 1 {
            language
                .label(
                    " · 1 file not compared (lines not counted)",
                    " · 비교하지 못한 파일 1개(줄 수 세지 않음)",
                )
                .to_owned()
        } else {
            hbs_ui::ui_format!(
                language,
                " · {} files not compared (lines not counted)",
                " · 비교하지 못한 파일 {}개(줄 수 세지 않음)",
                s.uncounted
            )
        });
    }
    text
}
impl Render for ConversationPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame(cx);
        self.painted = Default::default();
        let style = self.appearance.read(cx).snapshot();
        // The panel fills its region: the history takes the height the other rows leave
        // (FX-UI3, FR judgment 96 on the FX-AI request 2).
        let mut ui = div()
            .size_full()
            .flex()
            .flex_col()
            .when(!self.docked_header, |d| d.child(self.tools(cx)));
        // The list of the closed conversations, while it is open (ADR 0072).
        if let Some(open) = &self.closed_picker {
            ui = ui.child(open.picker.clone());
        }
        // A closed conversation read: its head line with [지금 대화로], its rows and cards as
        // drawn, and nothing that sends, answers or goes on (ADR 0072, `ux.md` 8.2).
        if let Some(closed) = self.reading.clone() {
            ui = ui.child(self.reading_head(&closed, &style, cx));
            if closed.dropped_rows != 0 {
                ui = ui.child(format!(
                    "{} · {}",
                    style
                        .language
                        .label("Omitted conversation rows", "생략된 대화 행"),
                    closed.dropped_rows
                ));
            }
            ui = ui.child(self.history_list(&frame, style, cx));
            return focus_scope("conversation", &self.focus, style)
                .key_context(CONTEXT)
                .size_full()
                .child(ui);
        }
        // The lines under the head (ux 8.1): the AI operation channel when it cannot be used,
        // setting 11 while it is on, and the operations allowed in the conversation with their
        // [거두기], in every phase.
        for (index, line) in self.operation_head.iter().enumerate() {
            let mut row = div()
                .flex()
                .items_center()
                .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
                .child(state_line(
                    &self.painted,
                    line.text.clone(),
                    line.icon,
                    &style,
                ));
            if line.opens_setting {
                let view = cx.weak_entity();
                row = row.child(
                    Button::new(
                        "approval-setting",
                        style.language.label(OPEN_SETTING.0, OPEN_SETTING.1),
                        &self.setting_buttons[3],
                        self.appearance.clone(),
                    )
                    .on_activate(move |_, cx| {
                        let _ = view
                            .update(cx, |_, cx| cx.emit(ConversationAction::OpenApprovalSetting));
                    }),
                );
            }
            if let Some(name) = line.revoke
                && let Some(focus) = self.revoke_focus.get(name)
            {
                let view = cx.weak_entity();
                row = row.child(
                    Button::new(
                        ("revoke-allowed", index),
                        style.language.label("Revoke", "거두기"),
                        focus,
                        self.appearance.clone(),
                    )
                    .on_activate(move |_, cx| {
                        let _ = view
                            .update(cx, |_, cx| cx.emit(ConversationAction::RevokeAllowed(name)));
                    }),
                );
            }
            ui = ui.child(row);
        }
        match &frame.phase {
            Phase::Closed | Phase::Unavailable(_) => {
                if matches!(frame.phase, Phase::Closed) {
                    ui = ui.child(state_line(
                        &self.painted,
                        word(style.language, hbs_assist::StatusWord::AgentClosed),
                        hbs_ui::icons::Icon::Info,
                        &style,
                    ));
                }
                if let Phase::Unavailable(reason) = &frame.phase {
                    ui = ui.child(state_line(
                        &self.painted,
                        reason.unavailable(domain_language(style.language)),
                        hbs_ui::icons::Icon::Warning,
                        &style,
                    ));
                }
                for (index, (agent, name)) in [
                    (Agent::Claude, "Claude"),
                    (Agent::Codex, "Codex"),
                    (Agent::Copilot, "Copilot"),
                ]
                .into_iter()
                .enumerate()
                {
                    let why = self
                        .model
                        .read(cx)
                        .unavailable_agent(agent)
                        .cloned()
                        .or_else(|| match &frame.phase {
                            Phase::Unavailable(cause) if cause.login == Some(agent) => {
                                Some(cause.clone())
                            }
                            _ => None,
                        });
                    let view = cx.weak_entity();
                    ui = ui.child(
                        Button::new(
                            ("choose-agent", index),
                            name,
                            &self.buttons[index],
                            self.appearance.clone(),
                        )
                        .disabled(why.is_some())
                        .on_activate(move |_, cx| {
                            let _ =
                                view.update(cx, |_, cx| cx.emit(ConversationAction::Choose(agent)));
                        }),
                    );
                    if let Some(why) = why {
                        ui = ui.child(state_line(
                            &self.painted,
                            why.unavailable(domain_language(style.language)),
                            hbs_ui::icons::Icon::Warning,
                            &style,
                        ));
                        // The next action of a path a setting fixes (package UXR-FLOW).
                        if let Some(setting) = why.setting {
                            let view = cx.weak_entity();
                            ui = ui.child(
                                Button::new(
                                    ("agent-setting", index),
                                    style.language.label(OPEN_SETTING.0, OPEN_SETTING.1),
                                    &self.setting_buttons[index],
                                    self.appearance.clone(),
                                )
                                .on_activate(move |_, cx| {
                                    let _ = view.update(cx, |_, cx| {
                                        cx.emit(ConversationAction::OpenSetting(setting))
                                    });
                                }),
                            );
                        }
                        if why.login == Some(agent) {
                            let view = cx.weak_entity();
                            ui = ui.child(
                                Button::new(
                                    ("agent-login-retry", index),
                                    style
                                        .language
                                        .label("Retry after login", "로그인 후 다시 시도"),
                                    &self.buttons[3],
                                    self.appearance.clone(),
                                )
                                .on_activate(move |_, cx| {
                                    let _ = view.update(cx, |_, cx| {
                                        cx.emit(ConversationAction::Choose(agent))
                                    });
                                }),
                            );
                        }
                    }
                }
                // The session ended: its rows and cards stay readable; what sends or answers is
                // off with the reason (ADR 0072, `ux.md` 8.2 「끊긴 세션」).
                if !self.history.is_empty() {
                    if frame.dropped_rows != 0 {
                        ui = ui.child(format!(
                            "{} · {}",
                            style
                                .language
                                .label("Omitted conversation rows", "생략된 대화 행"),
                            frame.dropped_rows
                        ));
                    }
                    ui = ui.child(self.history_list(&frame, style, cx));
                    ui = ui.child(self.closed_input(&style));
                }
            }
            Phase::Confirm { ticket, preview } => {
                // A new conversation discards what the review still proposes: the launch says how
                // much (ADR 0072). [띄우기] is that confirmation.
                let proposed = self.model.read(cx).review().entries();
                if proposed > 0 {
                    ui = ui.child(state_line(
                        &self.painted,
                        discard_text(style.language, proposed),
                        hbs_ui::icons::Icon::Warning,
                        &style,
                    ));
                }
                ui = ui
                    .child(preview.agent_name)
                    .child(preview.executable.clone());
                for arg in preview.arguments.iter() {
                    ui = ui.child(arg.clone());
                }
                ui = ui.child(style.language.label("The agent may launch MCP servers from its own settings. Studio cannot control those tools.","에이전트가 사용자 설정의 MCP 서버를 함께 띄울 수 있다. Studio는 그 도구를 제어할 수 없다."));
                if preview.agent() == hbs_assist::Agent::Claude {
                    ui = ui.child(style.language.label(
                        "The adapter chooses its CLI using CLAUDE_CODE_EXECUTABLE or the adjacent claude.exe.",
                        "어댑터는 CLAUDE_CODE_EXECUTABLE 또는 같은 폴더의 claude.exe로 CLI를 정한다."));
                }
                if preview.options.is_empty() {
                    ui = ui.child(style.language.label(
                        "Studio supplies no isolation options",
                        "Studio가 넘기는 격리 옵션 없음",
                    ));
                }
                for option in preview.options.iter() {
                    ui = ui.child(option.clone());
                }
                ui = ui.child(style.language.label(
                    "The behavior of these isolation options is unverified.",
                    "격리 옵션의 실제 동작은 미확인이다.",
                ));
                for (index, (label, action)) in [
                    (
                        style.language.label("Launch", "띄우기"),
                        ConversationAction::Confirm(ticket.clone()),
                    ),
                    (
                        style.language.label("Cancel", "취소"),
                        ConversationAction::Dismiss,
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let view = cx.weak_entity();
                    ui = ui.child(
                        Button::new(
                            ("confirm-agent", index),
                            label,
                            &self.buttons[index],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = view.update(cx, |_, cx| cx.emit(action.clone()));
                        }),
                    );
                }
            }
            Phase::Closing => {
                ui = ui.child(state_line(
                    &self.painted,
                    word(style.language, hbs_assist::StatusWord::AgentClosing),
                    hbs_ui::icons::Icon::Refresh,
                    &style,
                ));
            }
            Phase::Opening(_) => {
                let weak = cx.weak_entity();
                ui = ui
                    .child(state_line(
                        &self.painted,
                        word(style.language, hbs_assist::StatusWord::AgentOpening),
                        hbs_ui::icons::Icon::Refresh,
                        &style,
                    ))
                    .child(
                        Button::new(
                            "close-opening",
                            style.language.label("Close conversation", "대화 닫기"),
                            &self.buttons[5],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ = weak.update(cx, |_, cx| cx.emit(ConversationAction::Close));
                        }),
                    )
            }
            Phase::Ready(_) | Phase::Prompt(_) | Phase::Cancelling(_) => {
                let language = style.language;
                if frame.dropped_rows != 0 {
                    ui = ui.child(format!(
                        "{} · {}",
                        language.label("Omitted conversation rows", "생략된 대화 행"),
                        frame.dropped_rows
                    ));
                }
                if !self.chip_strip.is_empty() {
                    ui = ui.child(self.chip_strip.element(style, self.painted.clone()));
                }
                ui = ui.child(self.history_list(&frame, style, cx));
                // Under the history, the rows that keep their own height: the history alone
                // takes what the region leaves (FX-UI3).
                let mut rest = div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .p(gpui::px(style.metrics.padding()))
                    .gap(gpui::px(style.metrics.space()))
                    .text_size(gpui::px(style.metrics.secondary_size()))
                    .text_color(style.theme.color(hbs_ui::theme::Token::TextMuted));
                if let Some(options) = &self.options {
                    rest = rest.child(options.picker.clone());
                }
                if let Some(p) = &self.attachment_picker {
                    rest = rest.child(p.picker.clone());
                }
                // The change summary bar right above the input (ux 8.1): once a turn left
                // proposed changes, what they change and the way to their review.
                let review = self.model.read(cx).review();
                if let Some((_, summary)) = self
                    .summary
                    .as_ref()
                    .filter(|(basis, _)| Arc::ptr_eq(basis, &review))
                {
                    let weak = cx.weak_entity();
                    rest = rest.child(
                        div().flex().items_start().child(
                            Button::new(
                                "open-change-review",
                                hbs_ui::ui_format!(
                                    language,
                                    "{} · open in Review",
                                    "{} · 검토에서 열기",
                                    if summary.files == 1 {
                                        language.label("1 change", "변경 1개").to_owned()
                                    } else {
                                        hbs_ui::ui_format!(
                                            language,
                                            "{} changes",
                                            "변경 {}개",
                                            summary.files
                                        )
                                    }
                                ),
                                &self.buttons[4],
                                self.appearance.clone(),
                            )
                            .status_item()
                            .flush_start()
                            .tooltip_label(summary_text(language, summary))
                            .on_activate(move |_, cx| {
                                let _ =
                                    weak.update(cx, |_, cx| cx.emit(ConversationAction::Review));
                            }),
                        ),
                    );
                }
                let ready = matches!(frame.phase, Phase::Ready(_));
                let cancelling = matches!(frame.phase, Phase::Cancelling(_));
                let view = cx.weak_entity();
                let control = if ready {
                    Button::new(
                        "send-message",
                        language.label("Send", "보내기"),
                        &self.send_focus,
                        self.appearance.clone(),
                    )
                    .disabled(self.input.read(cx).value().trim().is_empty())
                    .on_activate(move |_, cx| {
                        let _ = view.update(cx, |panel, cx| {
                            let value = panel.input.read(cx).value();
                            if matches!(panel.frame(cx).phase, Phase::Ready(_))
                                && !value.trim().is_empty()
                            {
                                cx.emit(ConversationAction::Submit(value.to_owned().into()));
                            }
                        });
                    })
                } else {
                    Button::new(
                        "cancel-turn",
                        language.label("Stop", "정지"),
                        &self.buttons[0],
                        self.appearance.clone(),
                    )
                    .disabled_reason(cancelling.then(|| {
                        language
                            .label("Cancellation requested", "취소 요청됨")
                            .into()
                    }))
                    .on_activate(move |_, cx| {
                        let _ = view.update(cx, |panel, cx| {
                            if matches!(panel.frame(cx).phase, Phase::Prompt(_)) {
                                cx.emit(ConversationAction::CancelTurn);
                            }
                        });
                    })
                };
                let usage = frame
                    .usage
                    .clone()
                    .unwrap_or_else(|| word(language, hbs_assist::StatusWord::Unknown).into());
                rest = rest.child(self.input.clone()).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(self.painted.label(hbs_ui::ui_format!(
                            language,
                            "Usage · {usage}",
                            "사용량 · {usage}"
                        )))
                        .child(control.kind(hbs_ui::ButtonKind::Primary)),
                );
                ui = ui.child(rest);
            }
        }
        focus_scope("conversation", &self.focus, style)
            .key_context(CONTEXT)
            .on_action(
                cx.listener(|this, _: &AllowOnce, window, cx| {
                    this.permission_key(false, window, cx)
                }),
            )
            .on_action(
                cx.listener(|this, _: &RejectOnce, window, cx| {
                    this.permission_key(true, window, cx)
                }),
            )
            .size_full()
            .child(ui)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod refusal_words {
    use super::*;
    #[test]
    fn attachment_input_and_list_refusals_keep_their_cause_in_both_languages() {
        let input = hbs_ui::InputError::Multiline;
        let item = hbs_ui::picker::PickerError::Item {
            index: 3,
            fault: hbs_ui::picker::PickerItemFault::OutsideLabel,
        };
        for (lang, why, bad_row) in [
            (
                hbs_ui::UiLanguage::English,
                "Input requires a single line",
                "Item 3: Match falls outside the label",
            ),
            (
                hbs_ui::UiLanguage::Korean,
                "줄바꿈은 넣을 수 없음",
                "항목 3: 일치 범위가 제목 밖에 있음",
            ),
        ] {
            assert_eq!(ConversationRefusal::Input(input).text_in(lang), why);
            assert_eq!(ConversationRefusal::Picker(item).text_in(lang), bad_row);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConversationRefusal {
    Input(hbs_ui::InputError),
    Picker(hbs_ui::picker::PickerError),
}
impl ConversationRefusal {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::Input(error) => error.message_in(lang),
            Self::Picker(error) => error.text_in(lang),
        }
    }
    pub fn host_message(&self) -> hbs_assist::HostMessage {
        hbs_assist::HostMessage::render(|lang| {
            self.text_in(match lang {
                hbs_assist::Language::English => hbs_ui::UiLanguage::English,
                hbs_assist::Language::Korean => hbs_ui::UiLanguage::Korean,
            })
        })
    }
}

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height this crate writes itself instead of the kit's named steps
    /// (package UXR-VIS): restoring one `scaled_px(10.)` or `px(2.)` in its sources fails it.
    /// The exceptions are named widths, heights of lists and dialogs and mark geometry, none of
    /// them a spacing or a row height.
    #[test]
    fn the_conversation_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(env!("CARGO_MANIFEST_DIR"), &[]);
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}
