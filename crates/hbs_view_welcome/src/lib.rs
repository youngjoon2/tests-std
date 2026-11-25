//! Entry actions for an empty workspace (contract 38). The assembly resolves projects and paths.
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, Render, SharedString, Window, div,
    prelude::*, px,
};
use hbs_ui::{Button, UiAppearance, UiPhrase, focus_handle, focus_scope, theme::Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WelcomeAction {
    OpenExample,
    SetUpBench,
    OpenFolder,
    /// A new project that starts in simulation, without devices (FX-NEWPRJ, FR-GAP-3). After the
    /// three of contract 38.4, so their places on the page stay.
    NewProject,
}

impl WelcomeAction {
    pub const ALL: [Self; 4] = [
        Self::OpenExample,
        Self::SetUpBench,
        Self::OpenFolder,
        Self::NewProject,
    ];
    pub fn label(self, language: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::OpenExample => language.label(
                "Open example on the simulated bench",
                "시뮬레이션 벤치에서 예제 열기",
            ),
            Self::SetUpBench => language.label("Set up my bench", "내 벤치 설정"),
            Self::OpenFolder => language.label("Open folder", "폴더 열기"),
            Self::NewProject => language.label("New project", "새 프로젝트"),
        }
    }
}

/// The recent folder at this place of the list given last (`WelcomeView::set_recent`) was
/// chosen (FR-UXA-36, FR-GAP-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WelcomeRecent(pub usize);

/// The heading of the recent folders (FR-UXA-36).
pub const RECENT_HEADING: UiPhrase = UiPhrase::new("Recent folders", "최근 폴더");

/// Each action emits once. The view never enumerates hardware, starts a run, or creates a project.
pub struct WelcomeView {
    look: Entity<UiAppearance>,
    root: FocusHandle,
    buttons: [FocusHandle; 4],
    tab_index: isize,
    /// Why the example, the bench setup and the new project cannot be used now; `None` while
    /// they can. Their buttons are drawn disabled with it, and a press still asks the assembly,
    /// which says why (FR-UXA-18).
    unavailable: Option<UiPhrase>,
    /// The recent folders as `(name, whole path)`, the latest first.
    recent: Vec<(SharedString, SharedString)>,
    recent_focus: Vec<FocusHandle>,
}
impl EventEmitter<WelcomeAction> for WelcomeView {}
impl EventEmitter<WelcomeRecent> for WelcomeView {}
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
            tab_index,
            unavailable: None,
            recent: Vec::new(),
            recent_focus: Vec::new(),
        }
    }

    /// Why the example and the bench setup cannot be used now (`None` while they can).
    pub fn set_unavailable(&mut self, reason: Option<UiPhrase>, cx: &mut Context<Self>) {
        if self.unavailable != reason {
            self.unavailable = reason;
            cx.notify();
        }
    }

    /// The recent folders to offer, the latest first, as `(name, whole path)`; a press on one
    /// emits its place (`WelcomeRecent`).
    pub fn set_recent(
        &mut self,
        recent: Vec<(SharedString, SharedString)>,
        cx: &mut Context<Self>,
    ) {
        if self.recent == recent {
            return;
        }
        while self.recent_focus.len() < recent.len() {
            let order = self
                .tab_index
                .saturating_add((WelcomeAction::ALL.len() + self.recent_focus.len()) as isize);
            self.recent_focus.push(focus_handle(order, cx));
        }
        self.recent = recent;
        cx.notify();
    }

    /// The recent folders the view offers.
    pub fn recent(&self) -> &[(SharedString, SharedString)] {
        &self.recent
    }
}
impl Render for WelcomeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let mut actions = div().flex().flex_col().gap(px(style.metrics.space()));
        for (i, action) in WelcomeAction::ALL.into_iter().enumerate() {
            let view = cx.weak_entity();
            let reason = self
                .unavailable
                .filter(|_| action != WelcomeAction::OpenFolder)
                .map(|reason| {
                    SharedString::from(hbs_ui::ui_format!(
                        style.language,
                        "Unavailable ({})",
                        "쓸 수 없음({})",
                        reason.text(style.language)
                    ))
                });
            actions = actions.child(
                Button::new(
                    ("welcome-action", i),
                    action.label(style.language),
                    &self.buttons[i],
                    self.look.clone(),
                )
                .unavailable(reason)
                .on_activate(move |_, cx| {
                    let _ = view.update(cx, |_, cx| cx.emit(action));
                }),
            );
        }
        if !self.recent.is_empty() {
            actions = actions.child(
                div()
                    .pt(px(style.metrics.padding()))
                    .text_color(style.theme.color(Token::TextMuted))
                    .child(RECENT_HEADING.text(style.language)),
            );
        }
        for (i, (name, path)) in self.recent.iter().enumerate() {
            let view = cx.weak_entity();
            actions = actions.child(
                Button::new(
                    ("welcome-recent", i),
                    SharedString::from(format!("{name} · {path}")),
                    &self.recent_focus[i],
                    self.look.clone(),
                )
                .on_activate(move |_, cx| {
                    let _ = view.update(cx, |_, cx| cx.emit(WelcomeRecent(i)));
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
