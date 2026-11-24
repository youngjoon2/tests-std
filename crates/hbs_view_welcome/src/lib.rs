//! Entry actions for an empty workspace (contract 38). The assembly resolves projects and paths.
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, Window, div, prelude::*, px,
};
use hbs_ui::{Button, UiAppearance, focus_handle, focus_scope};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WelcomeAction {
    OpenExample,
    SetUpBench,
    OpenFolder,
}

impl WelcomeAction {
    pub const ALL: [Self; 3] = [Self::OpenExample, Self::SetUpBench, Self::OpenFolder];
    pub fn label(self, language: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::OpenExample => language.label(
                "Open example on the simulated bench",
                "시뮬레이션 벤치에서 예제 열기",
            ),
            Self::SetUpBench => language.label("Set up my bench", "내 벤치 설정"),
            Self::OpenFolder => language.label("Open folder", "폴더 열기"),
        }
    }
}

/// Each action emits once. The view never enumerates hardware, starts a run, or creates a project.
pub struct WelcomeView {
    look: Entity<UiAppearance>,
    root: FocusHandle,
    buttons: [FocusHandle; 3],
}
impl EventEmitter<WelcomeAction> for WelcomeView {}
impl Focusable for WelcomeView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.buttons[0].clone()
    }
}
impl WelcomeView {
    pub fn new(look: Entity<UiAppearance>, tab_index: isize, cx: &mut Context<Self>) -> Self {
        cx.observe(&look, |_, _, cx| cx.notify()).detach();
        Self {
            look,
            root: focus_handle(tab_index, cx),
            buttons: std::array::from_fn(|i| {
                focus_handle(tab_index.saturating_add(i as isize), cx)
            }),
        }
    }
}
impl Render for WelcomeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let mut actions = div().flex().flex_col().gap(px(style.metrics.space()));
        for (i, action) in WelcomeAction::ALL.into_iter().enumerate() {
            let view = cx.weak_entity();
            actions = actions.child(
                Button::new(
                    ("welcome-action", i),
                    action.label(style.language),
                    &self.buttons[i],
                    self.look.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = view.update(cx, |_, cx| cx.emit(action));
                }),
            );
        }
        focus_scope("welcome", &self.root, style)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(actions)
    }
}
