//! ACP session selection and the current conversation (contract 42).
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, Render, SharedString,
    Window, actions, div, prelude::*, uniform_list,
};
use hbs_assist::{Agent, Assist, ConversationSnapshot, LaunchTicket, Phase};
use hbs_ui::{
    Button, InputTextStyle, TextArea, TextAreaEvent, UiAppearance, focus_handle, focus_scope,
};
use std::sync::Arc;

mod config;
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
    Confirm(LaunchTicket),
    Dismiss,
    Submit(SharedString),
    SetOption(String, String),
    CancelTurn,
    Reject(hbs_assist::acp::PermissionToken),
    Select(hbs_assist::acp::PermissionToken, String),
    InputRefused(SharedString),
}
pub struct ConversationPanel {
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 3],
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
            cx.new(|cx| TextArea::new(appearance.clone(), InputTextStyle::Content, 5, window, cx));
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
                TextAreaEvent::Rejected(reason) => {
                    cx.emit(ConversationAction::InputRefused(reason.to_string().into()))
                }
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
            cx.notify();
        })
        .detach();
        cx.observe_in(
            &appearance,
            window,
            |this: &mut Self, appearance, window, cx| {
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
        Self {
            model,
            input,
            options: None,
            permission_focus,
            appearance,
            focus: focus_handle(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(i as isize + 1, cx)),
        }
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
    pub fn frame(&self, cx: &App) -> Arc<ConversationSnapshot> {
        self.model.read(cx).conversation()
    }
}
impl Render for ConversationPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let frame = self.frame(cx);
        let style = self.appearance.read(cx).snapshot();
        let mut ui = div().flex().flex_col();
        match &frame.phase {
            Phase::Closed | Phase::Unavailable(_) => {
                if let Phase::Unavailable(reason) = &frame.phase {
                    ui = ui.child(reason.clone());
                }
                for (index, (agent, name)) in [
                    (Agent::Claude, "Claude"),
                    (Agent::Codex, "Codex"),
                    (Agent::Copilot, "Copilot"),
                ]
                .into_iter()
                .enumerate()
                {
                    let view = cx.weak_entity();
                    ui = ui.child(
                        Button::new(
                            ("choose-agent", index),
                            name,
                            &self.buttons[index],
                            self.appearance.clone(),
                        )
                        .on_activate(move |_, cx| {
                            let _ =
                                view.update(cx, |_, cx| cx.emit(ConversationAction::Choose(agent)));
                        }),
                    );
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
            Phase::Opening(_) => {
                ui = ui.child(style.language.label("Opening session", "세션 시작 중"))
            }
            Phase::Ready(_) | Phase::Prompt(_) | Phase::Cancelling(_) => {
                let language = style.language;
                let history = frame.rows.clone();
                if frame.dropped_rows != 0 {
                    ui = ui.child(format!(
                        "{} · {}",
                        language.label("Omitted conversation rows", "생략된 대화 행"),
                        frame.dropped_rows
                    ));
                }
                ui = ui.child(
                    uniform_list("conversation-history", history.len(), move |range, _, _| {
                        range
                            .map(|i| {
                                let row = &history[i];
                                div()
                                    .child(language.label(row.caption.english, row.caption.korean))
                                    .child(row.body.clone())
                            })
                            .collect()
                    })
                    .flex_1()
                    .min_h_0(),
                );
                for (card_index, card) in frame.permissions.iter().enumerate() {
                    let Some(handles) = self.permission_focus.get(&card.token) else {
                        continue;
                    };
                    let mut group = div()
                        .id(("permission-card", card_index))
                        .child(card.tool.clone());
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
                                .child(language.label(why.caption.english, why.caption.korean))
                                .child(why.body.clone());
                        }
                        group = group.child(line);
                    }
                    ui = ui.child(group);
                }
                if let Some(config) = &frame.config
                    && !config.is_empty()
                {
                    let view = cx.weak_entity();
                    let disabled=!matches!(frame.phase,Phase::Ready(_))||!config.iter().any(|o|matches!(&o.control,hbs_assist::acp::ConfigControl::Select{choices,..} if !choices.is_empty()));
                    ui = ui.child(
                        Button::new(
                            "session-options",
                            language.label("Session options", "세션 선택지"),
                            &self.buttons[2],
                            self.appearance.clone(),
                        )
                        .disabled(disabled)
                        .on_activate(move |window, cx| {
                            let _ = view.update(cx, |this, cx| this.open_options(window, cx));
                        }),
                    );
                }
                if let Some(options) = &self.options {
                    ui = ui.child(options.picker.clone());
                }
                ui = ui.child(self.input.clone());
                ui = ui.child(
                    frame
                        .usage
                        .clone()
                        .unwrap_or_else(|| language.label("Unknown", "알 수 없음").into()),
                );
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
