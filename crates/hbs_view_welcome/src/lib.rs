//! Entry actions for an empty workspace (contract 38). The assembly resolves projects and paths.
use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, Render, SharedString,
    Window, div, prelude::*, px,
};
use hbs_ui::{
    UiAppearance, UiPhrase, UiStyle, focus_handle, focus_scope, icons::Icon, painted_text,
    theme::Token,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WelcomeAction {
    OpenExample,
    SetUpBench,
    OpenFolder,
    /// A new project that starts in simulation, without devices (FX-NEWPRJ, FR-GAP-3).
    NewProject,
}

impl WelcomeAction {
    pub const ALL: [Self; 4] = [
        Self::OpenExample,
        Self::NewProject,
        Self::SetUpBench,
        Self::OpenFolder,
    ];
    pub fn label(self, language: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::OpenExample => language.label(
                "Open example on the simulated bench",
                "시뮬레이션 벤치에서 예제 열기",
            ),
            Self::SetUpBench => language.label("Set up my bench…", "내 벤치 설정…"),
            Self::OpenFolder => language.label("Open folder…", "폴더 열기…"),
            Self::NewProject => language.label("New project…", "새 프로젝트…"),
        }
    }
}

/// The recent folder at this place of the list given last (`WelcomeView::set_recent`) was
/// chosen (FR-UXA-36, FR-GAP-16).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WelcomeRecent(pub usize);

/// The heading of the recent folders (FR-UXA-36).
pub const RECENT_HEADING: UiPhrase = UiPhrase::new("RECENT FOLDERS", "최근 폴더");

/// The screen language the person chose on the page (package UXR-FLOW, review U29): setting 10,
/// the same value the settings window chooses. The page never chooses one by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WelcomeLanguage(pub hbs_ui::UiLanguage);

/// The languages the page offers, in their order.
pub const LANGUAGES: [hbs_ui::UiLanguage; 2] =
    [hbs_ui::UiLanguage::English, hbs_ui::UiLanguage::Korean];

/// A language's name in that language itself, whatever the window's (ADR 0070 B.5): `English`,
/// `한국어`.
pub fn language_name(language: hbs_ui::UiLanguage) -> &'static str {
    language.label("English", "한국어")
}

/// A step of the guide shown after the example opened (package UXR-FLOW, review U28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuideStep {
    /// Run the example on the simulated bench.
    Run,
    /// Show the results of the run.
    Results,
    /// Run the example in debug and walk it.
    Debug,
}

impl GuideStep {
    pub const ALL: [Self; 3] = [Self::Run, Self::Results, Self::Debug];
    /// What the step does, a sentence.
    pub fn text(self, language: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::Run => language.label(
                "1. Run the example on the simulated bench.",
                "1. 시뮬레이션 벤치에서 예제를 실행한다.",
            ),
            Self::Results => {
                language.label("2. Read the run's results.", "2. 실행의 결과를 읽는다.")
            }
            Self::Debug => language.label(
                "3. Run it in debug and walk it step by step.",
                "3. 디버그로 실행하고 한 걸음씩 걷는다.",
            ),
        }
    }
    /// The words of the step's button.
    pub fn button(self, language: hbs_ui::UiLanguage) -> &'static str {
        match self {
            Self::Run => language.label("Run…", "실행…"),
            Self::Results => language.label("Show results", "결과 보기"),
            Self::Debug => language.label("Debug…", "디버그…"),
        }
    }
}

/// What the person asked of the guide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WelcomeGuide {
    /// The step's button: the assembly starts what it says.
    Step(GuideStep),
    /// [안내 닫기]: the guide goes away.
    Dismiss,
}

/// The heading of the guide.
pub const GUIDE_HEADING: UiPhrase = UiPhrase::new("NEXT STEPS", "다음 걸음");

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
    /// The key each action runs with in the effective key table (the user's key file applied),
    /// in the order of [`WelcomeAction::ALL`]; `None` for an action without a key (review L28).
    keys: [Option<SharedString>; 4],
    /// The page's scroll place and its vertical bar: a window lower than the page scrolls it with
    /// the kit's bar (BB3-UI F1, `ux.md` 4).
    scroll: gpui::ScrollHandle,
    bar: hbs_ui::scrollbar::Scrollbar,
    /// The focus of the two language buttons.
    language_focus: [FocusHandle; 2],
    /// The example's file the guide is about while it is shown (package UXR-FLOW).
    guide: Option<SharedString>,
    /// The focus of the three steps' buttons and of [안내 닫기].
    guide_focus: [FocusHandle; 4],
}
impl EventEmitter<WelcomeAction> for WelcomeView {}
impl EventEmitter<WelcomeRecent> for WelcomeView {}
impl EventEmitter<WelcomeLanguage> for WelcomeView {}
impl EventEmitter<WelcomeGuide> for WelcomeView {}
impl Focusable for WelcomeView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.buttons[0].clone()
    }
}
impl WelcomeView {
    pub fn new(look: Entity<UiAppearance>, tab_index: isize, cx: &mut Context<Self>) -> Self {
        cx.observe(&look, |_, _, cx| cx.notify()).detach();
        let scroll = gpui::ScrollHandle::new();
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
            keys: Default::default(),
            language_focus: std::array::from_fn(|_| focus_handle(tab_index, cx)),
            guide: None,
            guide_focus: std::array::from_fn(|_| focus_handle(tab_index, cx)),
            bar: hbs_ui::scrollbar::Scrollbar::new(
                hbs_ui::scrollbar::ScrollAxis::Vertical,
                scroll.clone(),
            ),
            scroll,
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

    /// The keys of the actions in the effective key table, in the order of
    /// [`WelcomeAction::ALL`] (`None`: the action has no key). The assembly gives them whenever
    /// the table in force changes; the rows show them at their end.
    pub fn set_keys(&mut self, keys: [Option<SharedString>; 4], cx: &mut Context<Self>) {
        if self.keys != keys {
            self.keys = keys;
            cx.notify();
        }
    }

    /// The keys the action rows show, in the order of [`WelcomeAction::ALL`].
    pub fn keys(&self) -> &[Option<SharedString>; 4] {
        &self.keys
    }

    /// The recent folders the view offers.
    pub fn recent(&self) -> &[(SharedString, SharedString)] {
        &self.recent
    }

    /// Shows the guide of the example `file` that opened, or hides it (`None`).
    pub fn set_guide(&mut self, file: Option<SharedString>, cx: &mut Context<Self>) {
        if self.guide != file {
            self.guide = file;
            cx.notify();
        }
    }

    /// The example's file the guide is about while it is shown.
    pub fn guide(&self) -> Option<&SharedString> {
        self.guide.as_ref()
    }

    /// The language row: its words and one button per language, the window's chosen.
    fn language_row(&self, style: UiStyle, cx: &mut Context<Self>) -> gpui::Div {
        let mut buttons = style.segment_group();
        for (index, language) in LANGUAGES.into_iter().enumerate() {
            let name = language_name(language);
            let owner = cx.entity().downgrade();
            buttons = buttons.child(
                hbs_ui::Button::new(
                    ("welcome-language", index),
                    name,
                    &self.language_focus[index],
                    self.look.clone(),
                )
                .kind(hbs_ui::ButtonKind::Segment)
                .selected(style.language == language)
                .on_activate(move |_, cx| {
                    owner
                        .update(cx, |_, cx| cx.emit(WelcomeLanguage(language)))
                        .ok();
                }),
            );
        }
        div()
            .debug_selector(|| "welcome-language".into())
            .flex()
            .items_center()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
            .child(painted_text(
                style.language.label("Display language", "화면 언어"),
            ))
            .child(buttons)
    }

    /// The guide after the example opened: what opened, the three steps with their buttons and
    /// [안내 닫기].
    fn guide_rows(&self, file: &SharedString, style: UiStyle, cx: &mut Context<Self>) -> gpui::Div {
        let lang = style.language;
        let mut rows = div()
            .debug_selector(|| "welcome-guide".into())
            .flex()
            .flex_col()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Tight))
            .child(painted_text(hbs_ui::ui_format!(
                lang,
                "The example is open · {file}",
                "예제를 열었다 · {file}"
            )));
        for (index, step) in GuideStep::ALL.into_iter().enumerate() {
            let owner = cx.entity().downgrade();
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(style.metrics.gap(hbs_ui::metrics::Space::Gap))
                    .child(painted_text(step.text(lang)).flex_1().min_w_0())
                    .child(
                        hbs_ui::Button::new(
                            ("welcome-guide-step", index),
                            step.button(lang),
                            &self.guide_focus[index],
                            self.look.clone(),
                        )
                        .on_activate(move |_, cx| {
                            owner
                                .update(cx, |_, cx| cx.emit(WelcomeGuide::Step(step)))
                                .ok();
                        }),
                    ),
            );
        }
        let owner = cx.entity().downgrade();
        rows.child(
            div().flex().justify_end().child(
                hbs_ui::Button::new(
                    "welcome-guide-dismiss",
                    lang.label("Close guide", "안내 닫기"),
                    &self.guide_focus[3],
                    self.look.clone(),
                )
                .on_activate(move |_, cx| {
                    owner
                        .update(cx, |_, cx| cx.emit(WelcomeGuide::Dismiss))
                        .ok();
                }),
            ),
        )
    }
}
/// The labels and the path are separate columns. The full label, path or refusal remains
/// available as a tooltip when its column is too narrow.
#[derive(Clone, Copy)]
enum Entry {
    Action(WelcomeAction),
    Recent(usize),
}
impl WelcomeView {
    fn row(
        &self,
        entry: Entry,
        order: usize,
        style: UiStyle,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let key = match entry {
            Entry::Action(_) => self.keys.get(order).cloned().flatten(),
            Entry::Recent(_) => None,
        };
        let (id, focus, label, path, icon, reason) = match entry {
            Entry::Action(action) => {
                let reason = self
                    .unavailable
                    .filter(|_| action != WelcomeAction::OpenFolder)
                    .map(|why| {
                        hbs_ui::ui_format!(
                            style.language,
                            "Unavailable ({})",
                            "쓸 수 없음({})",
                            why.text(style.language)
                        )
                    });
                let icon = match action {
                    WelcomeAction::OpenExample => Icon::Run,
                    WelcomeAction::NewProject => Icon::Folder,
                    WelcomeAction::SetUpBench => Icon::Bench,
                    WelcomeAction::OpenFolder => Icon::Folder,
                };
                (
                    ("welcome-action", action as usize),
                    &self.buttons[order],
                    SharedString::new_static(action.label(style.language)),
                    None,
                    Some(icon),
                    reason,
                )
            }
            Entry::Recent(i) => {
                let (name, path) = &self.recent[i];
                (
                    ("welcome-recent", i),
                    &self.recent_focus[i],
                    name.clone(),
                    Some(path.clone()),
                    None,
                    None,
                )
            }
        };
        let tip = if let Some(reason) = &reason {
            format!("{label} · {reason}").into()
        } else if let Some(path) = &path {
            path.clone()
        } else {
            label.clone()
        };
        let selector = format!("{}-{}", id.0, id.1);
        let selector_for_reason = reason
            .as_ref()
            .map(|reason| format!("{selector}-unavailable:{reason}"));
        let t = style.theme;
        let ink = if reason.is_some() {
            Token::TextDisabled
        } else {
            Token::Text
        };
        let owner = cx.entity().downgrade();
        hbs_ui::action_row(
            id,
            focus,
            self.look.clone(),
            tip,
            reason.is_none(),
            cx,
            move |_, cx| {
                owner.update(cx, |_, cx| entry.activate(cx)).ok();
            },
        )
        .debug_selector(move || selector.clone())
        .text_color(t.color(ink))
        .children(icon.map(|ic| {
            let name = format!("welcome-glyph-{}-{}", order, ic.file_name());
            div()
                .debug_selector(move || name.clone())
                .flex_shrink_0()
                .flex()
                .child(ic.draw(
                    t,
                    if reason.is_some() {
                        Token::IconDisabled
                    } else {
                        Token::Icon
                    },
                    style.metrics,
                ))
        }))
        .child(painted_text(label).min_w_0().truncate())
        .children(path.map(|path| {
            painted_text(path)
                .ml_auto()
                .min_w_0()
                .truncate()
                .text_size(px(style.metrics.secondary_size()))
                .text_color(t.color(Token::TextMuted))
        }))
        .children(key.map(|keys| {
            let name = format!("welcome-key-{order}:{keys}");
            painted_text(keys)
                .debug_selector(move || name.clone())
                .ml_auto()
                .flex_shrink_0()
                .text_size(px(style.metrics.secondary_size()))
                .text_color(t.color(Token::TextMuted))
        }))
        .children(selector_for_reason.map(|name| {
            div()
                .absolute()
                .size_0()
                .debug_selector(move || name.clone())
        }))
    }
}
impl Entry {
    fn activate(self, cx: &mut Context<WelcomeView>) {
        match self {
            Self::Action(action) => cx.emit(action),
            Self::Recent(i) => cx.emit(WelcomeRecent(i)),
        }
    }
}

impl Render for WelcomeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let muted = style.theme.color(Token::TextMuted);
        let heading = |id: &'static str, label: &'static str| {
            div().child(hbs_ui::TruncatedLabel::new(id, label, self.look.clone()).heading())
        };
        let mut start = div().flex().flex_col().min_w_0();
        for (i, action) in WelcomeAction::ALL.into_iter().enumerate() {
            start = start.child(self.row(Entry::Action(action), i, style, cx));
        }
        let mut list = div().flex().flex_col().min_w_0();
        for i in 0..self.recent.len() {
            list = list.child(self.row(Entry::Recent(i), i, style, cx));
        }
        let language = self.language_row(style, cx);
        let guide = self
            .guide
            .clone()
            .map(|file| self.guide_rows(&file, style, cx));
        let inner = div()
            .debug_selector(|| "welcome-content".into())
            .w_full()
            .max_w(style.metrics.scaled_px(WELCOME_WIDTH))
            .min_w_0()
            .flex()
            .flex_col()
            .gap(style.metrics.gap(hbs_ui::metrics::Space::Wide))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(
                        painted_text("hbstudio")
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(style.metrics.rem_pixels(WELCOME_TITLE_REM))),
                    )
                    .child(
                        painted_text(lang.label(
                            "Write, check, run and debug bench tests for embedded boards",
                            "임베디드 보드의 벤치 테스트 작성, 검사, 실행, 디버깅",
                        ))
                        .text_color(muted),
                    ),
            )
            .child(language)
            .when_some(guide, |inner, guide| {
                inner
                    .child(heading("welcome-guide-heading", GUIDE_HEADING.text(lang)))
                    .child(guide)
            })
            .child(heading(
                "welcome-start-heading",
                lang.label("START", "시작"),
            ))
            .child(start)
            .when(!self.recent.is_empty(), |inner| {
                inner
                    .child(heading("welcome-recent-heading", RECENT_HEADING.text(lang)))
                    .child(list)
            });
        // A page taller than the window scrolls with the kit's bar (BB3-UI F1).
        div()
            .relative()
            .size_full()
            .child(
                focus_scope("welcome", &self.root, style)
                    .debug_selector(|| "welcome-page".into())
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        // The column stands in the middle of the page, both ways (review L28);
                        // a lower window scrolls it from its top.
                        div()
                            .debug_selector(|| "welcome-center".into())
                            .flex()
                            .items_center()
                            .justify_center()
                            .w_full()
                            .min_h_full()
                            .min_w_0()
                            .p(style.metrics.gap(hbs_ui::metrics::Space::Wide))
                            .child(inner),
                    ),
            )
            .child(self.bar.element(style))
    }
}

/// The column's widest width at the default UI size (the mock's `.welcome .inner`): a column
/// width, not a spacing step.
const WELCOME_WIDTH: f32 = 520.;
/// The size of the page's title in rem (the mock's `.welcome h2`, 1.6 rem): a text size.
const WELCOME_TITLE_REM: f32 = 1.6;

#[cfg(test)]
mod dimension_literals {
    /// Catches a spacing or height the welcome page writes itself (package UXR-VIS): restore
    /// `.py(style.metrics.scaled_px(56.))` and this fails.
    #[test]
    fn the_welcome_page_writes_no_spacing_or_height_of_its_own() {
        let checked = hbs_ui::source_check::check_crate(
            env!("CARGO_MANIFEST_DIR"),
            &["WELCOME_WIDTH", "WELCOME_TITLE_REM"],
        );
        assert!(checked.as_ref().is_ok_and(Vec::is_empty), "{checked:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext, size};
    use hbs_ui::{UiLanguage, text_selector};

    /// BB3-UI F1 (`ux.md` 4, J57): a window lower than the page scrolls it with the kit's vertical
    /// bar over the page; a window that holds it shows none. Catches the page that scrolled
    /// without a bar before.
    #[gpui::test]
    fn a_page_taller_than_the_window_shows_the_kit_bar(cx: &mut TestAppContext) {
        let handle = cx.open_window(size(px(1100.), px(820.)), |win, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(win, cx));
            WelcomeView::new(look, 1, cx)
        });
        let view = handle.root(cx).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        window.update(|win, cx| win.draw(cx).clear(cx));
        assert!(window.update(|_, cx| view.read(cx).bar.frame()).is_none());
        window.simulate_resize(size(px(360.), px(200.)));
        window.update(|win, cx| win.draw(cx).clear(cx));
        let frame = window
            .update(|_, cx| view.read(cx).bar.frame())
            .expect("a low window scrolls the page with a bar");
        let page = window.debug_bounds("welcome-page").unwrap();
        assert!(frame.content > frame.viewport, "{frame:?}");
        assert!(
            frame.track.top() >= page.top() && frame.track.bottom() <= page.bottom(),
            "{frame:?} outside {page:?}"
        );
    }

    #[gpui::test]
    fn the_welcome_column_and_its_actions_follow_the_ui_size_and_fit_a_narrow_window(
        cx: &mut TestAppContext,
    ) {
        let handle = cx.open_window(size(px(1100.), px(820.)), |win, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(win, cx));
            WelcomeView::new(look, 1, cx)
        });
        let view = handle.root(cx).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        for font in [12, 14, 18, 24] {
            let ratio = font as f32 / 14.;
            for width in [1100., 360.] {
                window.simulate_resize(size(px(width), px(820.)));
                window.update(|win, cx| {
                    let look = view.read(cx).look.clone();
                    look.update(cx, |look, cx| {
                        look.set_fonts(
                            hbs_ui::metrics::FontSize::new(font).unwrap(),
                            hbs_ui::metrics::FontSize::CONTENT_DEFAULT,
                            cx,
                        )
                    });
                    win.draw(cx).clear(cx);
                });
                let column = window.debug_bounds("welcome-content").unwrap();
                let row = window.debug_bounds("welcome-action-0").unwrap();
                // The column stands in the middle both ways (review L28), a wide step from the
                // page's edges at least.
                let edge = (16. * ratio).round();
                let field_width = (520. * ratio).min(width - 2. * edge);
                let page = window.debug_bounds("welcome-page").unwrap();
                let middle = page.top() + page.size.height / 2.;
                for (actual, expected) in [
                    (column.size.width, field_width),
                    (
                        column.center().y,
                        f32::from(middle).max(f32::from(column.size.height) / 2. + edge),
                    ),
                    (column.left(), (width - field_width) / 2.),
                    (row.size.width, field_width),
                    (row.size.height, (28. * ratio).round()),
                ] {
                    assert!(
                        (actual - px(expected)).abs() <= px(1.),
                        "UI {font}, window {width}: {actual:?} vs {expected}"
                    );
                }
            }
        }
    }

    #[gpui::test]
    fn start_rows_fit_both_languages_and_recent_paths_have_their_own_column(
        cx: &mut TestAppContext,
    ) {
        let handle = cx.open_window(size(px(640.), px(480.)), |win, cx| {
            let look = cx.new(|cx| UiAppearance::defaults(win, cx));
            let mut view = WelcomeView::new(look, 1, cx);
            view.set_recent(vec![("fixture".into(), "fixtures/example".into())], cx);
            view
        });
        let view = handle.root(cx).unwrap();
        let mut window = VisualTestContext::from_window(handle.into(), cx);
        // GPUI retains selectors across test frames.
        let selector = |name: String| -> &'static str { Box::leak(name.into_boxed_str()) };
        for lang in [UiLanguage::English, UiLanguage::Korean] {
            window.update(|win, cx| {
                view.read(cx)
                    .look
                    .clone()
                    .update(cx, |look, cx| look.set_language(lang, cx));
                win.draw(cx).clear(cx);
            });
            assert!(
                window
                    .debug_bounds(selector(text_selector(lang.label("START", "시작"))))
                    .is_some()
            );
            assert!(
                window
                    .debug_bounds(selector(text_selector(
                        lang.label("RECENT FOLDERS", "최근 폴더")
                    )))
                    .is_some()
            );
            for (index, icon) in ["play.svg", "folder.svg", "monitor.svg", "folder.svg"]
                .into_iter()
                .enumerate()
            {
                assert!(
                    window
                        .debug_bounds(selector(format!("welcome-glyph-{index}-{icon}")))
                        .is_some()
                );
            }
            let mut previous = px(0.);
            for action in WelcomeAction::ALL {
                let bounds = window
                    .debug_bounds(selector(format!("welcome-action-{}", action as usize)))
                    .unwrap();
                let expected = match action {
                    WelcomeAction::OpenExample => lang.label(
                        "Open example on the simulated bench",
                        "시뮬레이션 벤치에서 예제 열기",
                    ),
                    WelcomeAction::NewProject => lang.label("New project…", "새 프로젝트…"),
                    WelcomeAction::SetUpBench => lang.label("Set up my bench…", "내 벤치 설정…"),
                    WelcomeAction::OpenFolder => lang.label("Open folder…", "폴더 열기…"),
                };
                let label = window
                    .debug_bounds(selector(text_selector(expected)))
                    .unwrap();
                assert!(
                    previous <= bounds.top()
                        && bounds.left() < label.left()
                        && label.right() <= bounds.right()
                );
                previous = bounds.bottom();
            }
            let name = window.debug_bounds("text:fixture").unwrap();
            let path = window.debug_bounds("text:fixtures/example").unwrap();
            assert!(previous < name.top() && name.right() < path.left());
        }
    }
}
