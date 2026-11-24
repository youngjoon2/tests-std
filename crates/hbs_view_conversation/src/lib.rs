//! ACP session selection and the current conversation (contract 42).
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyBinding, Render, Window,
    actions, div, prelude::*,
};
use hbs_assist::{Agent, Assist, ConversationSnapshot, LaunchTicket, Phase};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope};
use std::sync::Arc;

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
}
pub struct ConversationPanel {
    model: Entity<Assist>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    buttons: [FocusHandle; 3],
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
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&model, |_, _, cx| cx.notify()).detach();
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        Self {
            model,
            appearance,
            focus: focus_handle(0, cx),
            buttons: std::array::from_fn(|i| focus_handle(i as isize + 1, cx)),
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
                ui = ui.child(
                    frame
                        .usage
                        .clone()
                        .unwrap_or_else(|| style.language.label("Unknown", "알 수 없음").into()),
                )
            }
        }
        focus_scope("conversation", &self.focus, style)
            .key_context(CONTEXT)
            .size_full()
            .child(ui)
    }
}
