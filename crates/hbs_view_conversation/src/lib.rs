//! ACP session selection and the current conversation (contract 42).
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, Render, ScrollStrategy,
    SharedString, UniformListScrollHandle, Window, actions, div, prelude::*, uniform_list,
};
use hbs_assist::{Agent, Assist, ConversationSnapshot, LaunchTicket, Phase};
use hbs_ui::{
    Button, InputTextStyle, TextArea, TextAreaEvent, UiAppearance, focus_handle, focus_scope,
};
use std::sync::Arc;

mod chips;
mod config;
pub use chips::AttachmentChoice;
pub const CONTEXT: &str = "HbsConversation";
actions!(hbs_conversation, [AllowOnce, RejectOnce]);
pub fn install_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("shift-alt-a", AllowOnce, Some(CONTEXT)),
        KeyBinding::new("shift-alt-x", RejectOnce, Some(CONTEXT)),
    ]);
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
}
/// The longest piece of one answer line drawn in one history row. A longer line goes on in the
/// next rows, so every row has the same height and the whole answer can be scrolled to and read
/// (FR-ALL-14): the rows of the history are the lines of the messages, not the messages.
pub const HISTORY_LINE_CHARS: usize = 72;
/// How many history rows Page Up and Page Down move.
const HISTORY_PAGE_ROWS: usize = 10;
/// The height of one history row: one line of the UI font.
fn history_row_height(style: &hbs_ui::UiStyle) -> gpui::Pixels {
    gpui::px(style.metrics.ui_font_size() * 1.6)
}
/// One drawn row of the history: a message's caption, or a piece of one of its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
struct HistoryLine {
    text: SharedString,
    caption: bool,
}
/// The history rows of `rows` in `language`: each message's caption, then each line of its body,
/// pieces of at most [`HISTORY_LINE_CHARS`] characters. Built when the conversation or the
/// language changes, never while drawing.
fn history_lines(
    rows: &std::collections::VecDeque<hbs_assist::ConversationRow>,
    language: hbs_ui::UiLanguage,
) -> Vec<HistoryLine> {
    let mut lines = Vec::new();
    for row in rows {
        lines.push(HistoryLine {
            text: language
                .label(row.caption.english, row.caption.korean)
                .into(),
            caption: true,
        });
        for line in row.body_in(domain_language(language)).split('\n') {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let chars: Vec<char> = line.chars().collect();
            if chars.is_empty() {
                lines.push(HistoryLine {
                    text: SharedString::default(),
                    caption: false,
                });
            }
            for piece in chars.chunks(HISTORY_LINE_CHARS) {
                lines.push(HistoryLine {
                    text: piece.iter().collect::<String>().into(),
                    caption: false,
                });
            }
        }
    }
    lines
}
pub struct ConversationPanel {
    painted: hbs_ui::TextFrame,
    /// The history as drawn rows, for the snapshot `history_basis` and `history_language`.
    history: Arc<[HistoryLine]>,
    history_basis: Option<Arc<std::collections::VecDeque<hbs_assist::ConversationRow>>>,
    history_language: hbs_ui::UiLanguage,
    history_scroll: UniformListScrollHandle,
    history_focus: FocusHandle,
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 6],
    chips: Arc<[AttachmentChoice]>,
    attachment_picker: Option<chips::AttachPicker>,
    input: Entity<TextArea>,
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
            cx.new(|cx| TextArea::new(appearance.clone(), InputTextStyle::Content, 4, window, cx));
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
            this.update_history(cx);
            cx.notify();
        })
        .detach();
        let mut language = appearance.read(cx).snapshot().language;
        cx.observe_in(
            &appearance,
            window,
            move |this: &mut Self, appearance, window, cx| {
                let next = appearance.read(cx).snapshot().language;
                if next == language {
                    cx.notify();
                    return;
                }
                language = next;
                this.translate_attachments(next, window, cx);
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
        let mut panel = Self {
            history: Arc::from([]),
            history_basis: None,
            history_language: appearance.read(cx).snapshot().language,
            history_scroll: UniformListScrollHandle::new(),
            history_focus: focus_handle(0, cx),
            painted: Default::default(),
            model,
            input,
            options: None,
            chips: Arc::default(),
            attachment_picker: None,
            permission_focus,
            appearance,
            focus: focus_handle(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(i as isize + 1, cx)),
        };
        panel.update_history(cx);
        panel
    }
    /// Rebuilds the history rows when the conversation or the language changed. A history that
    /// was at its end (or fits) follows the newest row; one the person scrolled up stays where
    /// it is (FR-UXB-3).
    fn update_history(&mut self, cx: &mut Context<Self>) {
        let rows = self.model.read(cx).conversation().rows.clone();
        let language = self.appearance.read(cx).snapshot().language;
        if self
            .history_basis
            .as_ref()
            .is_some_and(|basis| Arc::ptr_eq(basis, &rows))
            && self.history_language == language
        {
            return;
        }
        let follow = self.history_scroll.is_scrolled_to_end() != Some(false);
        self.history = history_lines(&rows, language).into();
        self.history_basis = Some(rows);
        self.history_language = language;
        if follow {
            self.history_scroll.scroll_to_bottom();
        }
    }
    /// The first history row in view: the row a pending key move put at the top, else the one
    /// the scroll offset shows (rows have one height).
    fn history_top(&self, cx: &App) -> usize {
        let state = self.history_scroll.0.borrow();
        if let Some(pending) = state.deferred_scroll_to_item
            && matches!(pending.strategy, ScrollStrategy::Top)
        {
            return pending.item_index;
        }
        let row = f32::from(history_row_height(&self.appearance.read(cx).snapshot()));
        let offset = -f32::from(state.base_handle.offset().y);
        if row > 0. && offset > 0. {
            (offset / row).floor() as usize
        } else {
            0
        }
    }
    /// The history's keys while it has focus: a row up or down, a page, the first or last row.
    fn history_key(&mut self, event: &gpui::KeyDownEvent, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        if key.modifiers != gpui::Modifiers::default() {
            return;
        }
        let top = self.history_top(cx);
        let last = self.history.len().saturating_sub(1);
        let row = match key.key.as_str() {
            "up" => top.saturating_sub(1),
            "down" => top.saturating_add(1).min(last),
            "pageup" => top.saturating_sub(HISTORY_PAGE_ROWS),
            "pagedown" => top.saturating_add(HISTORY_PAGE_ROWS).min(last),
            "home" => 0,
            "end" => {
                self.history_scroll.scroll_to_bottom();
                cx.stop_propagation();
                cx.notify();
                return;
            }
            _ => return,
        };
        self.history_scroll
            .scroll_to_item_strict(row, ScrollStrategy::Top);
        cx.stop_propagation();
        cx.notify();
    }
    fn permission_key(&self, reject: bool, window: &mut Window, cx: &mut Context<Self>) {
        let frame = self.frame(cx);
        let index = if frame.permissions.len() == 1 {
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
        .gap_1()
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
impl Render for ConversationPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame(cx);
        self.painted = Default::default();
        let style = self.appearance.read(cx).snapshot();
        let mut ui = div().flex().flex_col();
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
            }
            Phase::Confirm { ticket, preview } => {
                ui = ui
                    .child(preview.agent_name)
                    .child(preview.executable.clone());
                for arg in preview.arguments.iter() {
                    ui = ui.child(arg.clone());
                }
                ui = ui.child(style.language.label("The agent may launch MCP servers from its own settings. Studio cannot control those tools.","에이전트가 사용자 설정의 MCP 서버를 함께 띄울 수 있습니다. Studio는 그 도구를 제어할 수 없습니다."));
                if preview.agent() == hbs_assist::Agent::Claude {
                    ui = ui.child(style.language.label(
                        "The adapter chooses its CLI using CLAUDE_CODE_EXECUTABLE or the adjacent claude.exe.",
                        "어댑터는 CLAUDE_CODE_EXECUTABLE 또는 같은 폴더의 claude.exe로 CLI를 정합니다."));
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
                    "격리 옵션의 실제 동작은 미확인입니다.",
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
                let history = self.history.clone();
                if frame.dropped_rows != 0 {
                    ui = ui.child(format!(
                        "{} · {}",
                        language.label("Omitted conversation rows", "생략된 대화 행"),
                        frame.dropped_rows
                    ));
                }
                let row_height = history_row_height(&style);
                ui = ui.child(
                    div()
                        .id("conversation-history-region")
                        .track_focus(&self.history_focus)
                        .on_key_down(cx.listener(|this, event, _, cx| this.history_key(event, cx)))
                        .h(gpui::px(320.))
                        .min_h_0()
                        .child(
                            uniform_list(
                                "conversation-history",
                                history.len(),
                                move |range, _, _| {
                                    range
                                        .map(|i| {
                                            let line = &history[i];
                                            let row = div()
                                                .h(row_height)
                                                .overflow_hidden()
                                                .whitespace_nowrap();
                                            if line.caption {
                                                row.child(hbs_ui::painted_text(line.text.clone()))
                                            } else {
                                                row.pl(gpui::px(12.))
                                                    .child(hbs_ui::painted_text(line.text.clone()))
                                            }
                                        })
                                        .collect()
                                },
                            )
                            .track_scroll(&self.history_scroll)
                            .size_full(),
                        ),
                );
                for (card_index, card) in frame.permissions.iter().enumerate() {
                    let Some(handles) = self.permission_focus.get(&card.token) else {
                        continue;
                    };
                    // What the tool is and what it acts on (FR-UXB-16), then its call id.
                    let mut group = div().id(("permission-card", card_index)).child(
                        self.painted
                            .label(card.title.clone().unwrap_or_else(|| card.tool.clone())),
                    );
                    for line in card_lines(language, card) {
                        group = group.child(self.painted.label(line));
                    }
                    for (i, (opt, focus)) in card.choices.iter().zip(handles).enumerate() {
                        let action = ConversationAction::Select(card.token, opt.id.clone());
                        let view = cx.weak_entity();
                        let mut line = div().child(
                            Button::new(
                                ("permission-option", i),
                                opt.name.clone(),
                                focus,
                                self.appearance.clone(),
                            )
                            .disabled(opt.disabled.is_some())
                            .on_activate(move |_, cx| {
                                let _ = view.update(cx, |_, cx| cx.emit(action.clone()));
                            }),
                        );
                        if let Some(why) = &opt.disabled {
                            line = line
                                .child(unavailable(
                                    language,
                                    language.label(why.caption.english, why.caption.korean),
                                ))
                                .child(why.body_in(domain_language(language)).clone());
                        }
                        group = group.child(line);
                    }
                    ui = ui.child(group);
                }
                let config_reason=if !matches!(frame.phase,Phase::Ready(_)) {
                    Some(language.label("a turn is in progress","턴 진행 중"))
                } else if !frame.config.as_deref().unwrap_or(&[]).iter().any(|o| matches!(&o.control,hbs_assist::acp::ConfigControl::Select{choices,..} if !choices.is_empty())) {
                    Some(language.label("no session choices were advertised","제공된 세션 선택지가 없음"))
                } else {None};
                let view = cx.weak_entity();
                ui = ui.child(
                    Button::new(
                        "session-options",
                        language.label("Session options", "세션 선택지"),
                        &self.buttons[2],
                        self.appearance.clone(),
                    )
                    .disabled(config_reason.is_some())
                    .on_activate(move |window, cx| {
                        let _ = view.update(cx, |this, cx| this.open_options(window, cx));
                    }),
                );
                if let Some(reason) = config_reason {
                    ui = ui.child(unavailable(language, reason));
                }
                if let Some(options) = &self.options {
                    ui = ui.child(options.picker.clone());
                }
                let controls = [
                    (
                        3,
                        language.label("Attachments", "첨부"),
                        ConversationAction::ChooseAttachments,
                        matches!(frame.phase, Phase::Ready(_)),
                    ),
                    (
                        4,
                        language.label("Review changes", "변경 검토"),
                        ConversationAction::Review,
                        !self.model.read(cx).review().rows.is_empty(),
                    ),
                    (
                        5,
                        language.label("Close conversation", "대화 닫기"),
                        ConversationAction::Close,
                        true,
                    ),
                ];
                for (i, title, action, enabled) in controls {
                    let weak = cx.weak_entity();
                    ui = ui.child(
                        Button::new(
                            ("conversation-control", i),
                            title,
                            &self.buttons[i],
                            self.appearance.clone(),
                        )
                        .disabled(!enabled)
                        .on_activate(move |_, cx| {
                            let _ = weak.update(cx, |_, cx| cx.emit(action.clone()));
                        }),
                    );
                    if !enabled {
                        let why = if i == 3 {
                            language.label("a turn is in progress", "턴 진행 중")
                        } else {
                            language.label("no proposed changes", "변경 제안 없음")
                        };
                        ui = ui.child(unavailable(language, why));
                    }
                }
                let chips = self.chips.clone();
                if !chips.is_empty() {
                    ui = ui.child(
                        uniform_list("attached-copies", chips.len(), move |range, _, _| {
                            range
                                .map(|i| {
                                    let c = &chips[i];
                                    let scope = if c.redacted {
                                        language.label("Redacted copy", "가린 사본")
                                    } else {
                                        language.label("Whole file", "파일 전체")
                                    };
                                    let mut row = div().child(c.name.clone()).child(scope);
                                    if let Some(rev) = &c.revision {
                                        row = row.child(format!(
                                            "{} {rev}",
                                            language.label("Base revision", "기준 판")
                                        ));
                                    }
                                    // What the copy hides, by name (FR-UXB-32).
                                    if let Some(hidden) = c.hidden_text(language) {
                                        row = row.child(hbs_ui::painted_text(hidden));
                                    }
                                    row
                                })
                                .collect()
                        })
                        .h(gpui::px(60.)),
                    );
                }
                if let Some(p) = &self.attachment_picker {
                    ui = ui.child(p.picker.clone());
                }
                ui = ui.child(self.input.clone());
                ui =
                    ui.child(self.painted.label(frame.usage.clone().unwrap_or_else(|| {
                        word(language, hbs_assist::StatusWord::Unknown).into()
                    })));
                if matches!(frame.phase, Phase::Prompt(_) | Phase::Cancelling(_)) {
                    let view = cx.weak_entity();
                    let cancelling = matches!(frame.phase, Phase::Cancelling(_));
                    let label = if cancelling {
                        language.label("Cancellation requested", "취소 요청됨")
                    } else {
                        language.label("Stop", "정지")
                    };
                    ui = ui.child(
                        Button::new(
                            "cancel-turn",
                            label,
                            &self.buttons[0],
                            self.appearance.clone(),
                        )
                        .disabled(cancelling)
                        .on_activate(move |_, cx| {
                            let _ =
                                view.update(cx, |_, cx| cx.emit(ConversationAction::CancelTurn));
                        }),
                    );
                    if cancelling {
                        ui = ui.child(unavailable(
                            language,
                            language.label("cancellation already requested", "이미 취소를 요청함"),
                        ));
                    }
                }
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
                "항목 3: 일치 범위가 제목 밖에 있습니다",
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
