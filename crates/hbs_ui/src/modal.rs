//! A modal box with up to three answers, and the overlay layer that hosts it (contract 46;
//! S1-CG plan 3.4, `hbs_ui.md` 46.19).
//!
//! The content is a checked value ([`ModalSpec`]), so the entity constructor cannot fail.
//! The host shows the box inside [`overlay_layer`], moves focus into it, and on
//! [`ModalChosen`] hides it and restores focus.
//
// The occluding layer uses the hit-test API of https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288, crates/gpui/src/elements/div.rs (Apache-2.0),
// as this kit's menu does; the box uses the focus, key and paint-probe API of the same
// commit, crates/gpui/src/elements/{div,canvas}.rs. See ../NOTICE.md. The answer rules are
// original.

mod frame;
pub use frame::DialogFrame;

use crate::{UiAppearance, UiStyle, theme::Token};
use gpui::{
    AnyView, App, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, MouseDownEvent, Pixels, Render, SharedString, Window, canvas, div, prelude::*, px,
};
use std::{cell::RefCell, rc::Rc};

/// The most answers a box offers.
pub const MODAL_CHOICES_MAX: usize = 3;

/// The content of a box, checked by [`ModalSpec::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalSpec {
    english: Option<Box<ModalSpec>>,
    title: SharedString,
    message: SharedString,
    detail: Option<SharedString>,
    choices: Vec<SharedString>,
    initial: usize,
    cancel: usize,
}

impl ModalSpec {
    /// `initial` is the answer focused when the box is shown, `cancel` the one `escape`
    /// chooses. Checked in this order, the first fault refused: no answer; more than
    /// [`MODAL_CHOICES_MAX`] answers; a title, message, detail or answer that is empty or
    /// only white space; `initial` or `cancel` not an index of `choices`.
    pub fn new(
        title: SharedString,
        message: SharedString,
        detail: Option<SharedString>,
        choices: Vec<SharedString>,
        initial: usize,
        cancel: usize,
    ) -> Result<ModalSpec, ModalError> {
        if choices.is_empty() {
            return Err(ModalError::NoChoices);
        }
        if choices.len() > MODAL_CHOICES_MAX {
            return Err(ModalError::TooManyChoices);
        }
        let blank = |text: &SharedString| text.trim().is_empty();
        if blank(&title)
            || blank(&message)
            || detail.as_ref().is_some_and(blank)
            || choices.iter().any(blank)
        {
            return Err(ModalError::EmptyText);
        }
        if initial >= choices.len() || cancel >= choices.len() {
            return Err(ModalError::IndexOutOfRange);
        }
        Ok(ModalSpec {
            english: None,
            title,
            message,
            detail,
            choices,
            initial,
            cancel,
        })
    }

    /// English and Korean text share one set of indices, focus and cancellation semantics.
    pub fn bilingual(
        title: [SharedString; 2],
        message: [SharedString; 2],
        detail: Option<[SharedString; 2]>,
        choices: Vec<[SharedString; 2]>,
        initial: usize,
        cancel: usize,
    ) -> Result<Self, ModalError> {
        let [en_title, ko_title] = title;
        let [en_message, ko_message] = message;
        let (en_detail, ko_detail) = detail.map(|[en, ko]| (en, ko)).unzip();
        let (en_choices, ko_choices) = choices.into_iter().map(|[en, ko]| (en, ko)).unzip();
        let english = Self::new(en_title, en_message, en_detail, en_choices, initial, cancel)?;
        let mut spec = Self::new(ko_title, ko_message, ko_detail, ko_choices, initial, cancel)?;
        spec.english = Some(Box::new(english));
        Ok(spec)
    }
    fn in_language(&self, language: crate::UiLanguage) -> &Self {
        match (language, self.english.as_deref()) {
            (crate::UiLanguage::English, Some(english)) => english,
            _ => self,
        }
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn message(&self) -> &str {
        &self.message
    }
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }
    pub fn choices(&self) -> &[SharedString] {
        &self.choices
    }
    pub fn initial(&self) -> usize {
        self.initial
    }
    pub fn cancel(&self) -> usize {
        self.cancel
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalError {
    NoChoices,
    TooManyChoices,
    EmptyText,
    IndexOutOfRange,
}

impl ModalError {
    pub fn text_in(&self, lang: crate::UiLanguage) -> &'static str {
        match self {
            Self::NoChoices => lang.label("At least one choice is required", "선택 항목이 필요함"),
            Self::TooManyChoices => lang.label("Too many choices", "선택 항목 한도 초과"),
            Self::EmptyText => lang.label("Empty dialog text", "빈 대화상자 글"),
            Self::IndexOutOfRange => lang.label(
                "Choice index outside range",
                "선택 항목 번호가 범위를 벗어남",
            ),
        }
    }
}

impl ModalError {
    /// The kit's detailed message in `lang`.
    pub fn detail_in(&self, lang: crate::UiLanguage) -> String {
        match self {
            Self::NoChoices => lang.label("The box has no answer", "답이 없습니다").into(),
            Self::TooManyChoices => crate::ui_format!(
                lang,
                "A box has at most {MODAL_CHOICES_MAX} answers",
                "답은 {MODAL_CHOICES_MAX}개까지입니다"
            ),
            Self::EmptyText => lang
                .label(
                    "A title, message, detail or answer is empty",
                    "제목, 글, 덧붙임, 답 가운데 빈 글이 있습니다",
                )
                .into(),
            Self::IndexOutOfRange => lang
                .label(
                    "The initial or cancel answer is outside the answers",
                    "처음 포커스나 취소의 번호가 답의 밖에 있습니다",
                )
                .into(),
        }
    }
}

/// The answer chosen, an index of [`ModalSpec::choices`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModalChosen {
    pub index: usize,
}

/// What the last paint submitted; not a reading of the screen. Empty until a paint.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModalFrame {
    pub bounds: Option<Bounds<Pixels>>,
    pub choices: Vec<Bounds<Pixels>>,
    pub focused: Option<usize>,
}

/// The width of the box (ours): the kit's tooltip width, narrowed by the layer when the
/// window is narrower.
const MODAL_WIDTH_REM: f32 = 24.;

/// A box with a title, a message, an optional detail line and one to three answers.
///
/// One focus handle holds the box; the answer that carries the focus mark moves inside it.
/// `tab` and `right` go to the next answer and from the last to the first, `shift-tab` and
/// `left` to the previous one and from the first to the last; none of them leaves the box.
/// `enter` and `space` choose the marked answer, `escape` the cancel answer, a press on an
/// answer chooses that answer. The box never closes itself.
pub struct Modal {
    language: crate::UiLanguage,
    spec: ModalSpec,
    content: Option<AnyView>,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    /// The answer that carries the focus mark: `initial` when built, then moved by the keys
    /// and the pointer.
    current: usize,
    frame: Rc<RefCell<ModalFrame>>,
}

impl EventEmitter<ModalChosen> for Modal {}

impl Focusable for Modal {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Modal {
    /// An idle box for `spec`; nothing is chosen until the user answers. The focus mark is
    /// on `spec.initial()` once the host focuses the box.
    pub fn new(
        spec: ModalSpec,
        appearance: Entity<UiAppearance>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let language = appearance.read(cx).snapshot().language;
        cx.observe(&appearance, |view, look, cx| {
            view.language = look.read(cx).snapshot().language;
            cx.notify();
        })
        .detach();
        Self {
            language,
            current: spec.initial,
            content: None,
            spec,
            appearance,
            focus: cx.focus_handle(),
            frame: Rc::new(RefCell::new(ModalFrame::default())),
        }
    }

    /// Places the registrant's rendered content between the explanatory text and answers.
    /// The initial and Escape choices remain those of the checked spec.
    pub fn with_content<V: Render>(mut self, content: Entity<V>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn spec(&self) -> &ModalSpec {
        self.spec.in_language(self.language)
    }

    pub fn frame(&self) -> ModalFrame {
        self.frame.borrow().clone()
    }

    /// Moves the focus mark one answer on or back, wrapping at the ends.
    fn step(&mut self, forward: bool, cx: &mut Context<Self>) {
        let count = self.spec().choices.len();
        self.current = if forward {
            (self.current + 1) % count
        } else {
            (self.current + count - 1) % count
        };
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if m.control || m.alt || m.platform || m.function {
            return;
        }
        match (event.keystroke.key.as_str(), m.shift) {
            ("tab", shift) => self.step(!shift, cx),
            ("right", false) => self.step(true, cx),
            ("left", false) => self.step(false, cx),
            ("enter" | "space", false) => {
                if !event.is_held {
                    cx.emit(ModalChosen {
                        index: self.current,
                    });
                }
            }
            ("escape", false) => {
                if !event.is_held {
                    cx.emit(ModalChosen {
                        index: self.spec.cancel,
                    });
                }
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}

impl Render for Modal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let focused = self.focus.is_focused(window);
        *self.frame.borrow_mut() = ModalFrame {
            bounds: None,
            choices: Vec::with_capacity(self.spec().choices.len()),
            focused: focused.then_some(self.current),
        };
        let mut answers = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(metrics.space()));
        for (index, choice) in self.spec().choices.iter().enumerate() {
            let marked = focused && index == self.current;
            let painted = self.frame.clone();
            let kind = if index == self.spec().initial && index != self.spec().cancel {
                crate::ButtonKind::Primary
            } else {
                crate::ButtonKind::Text
            };
            use crate::surface::Press;
            answers = answers.child(
                style
                    .control(div(), kind, false, false, Press::Rest)
                    .id(("modal-choice", index))
                    .debug_selector(move || format!("modal-choice-{index}"))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .flex_shrink_0()
                    .h(px(metrics.button_height()))
                    .px(px(metrics.button_padding()))
                    .when(marked, |el| {
                        el.border_1()
                            .border_color(theme.color(Token::BorderFocused))
                    })
                    .when(kind == crate::ButtonKind::Primary, |el| {
                        el.text_color(theme.control_colors().on_primary)
                    })
                    .cursor_pointer()
                    .hover(move |answer| style.control(answer, kind, false, false, Press::Hover))
                    .active(move |answer| style.control(answer, kind, false, false, Press::Down))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            window.focus(&this.focus, cx);
                            this.current = index;
                            cx.notify();
                        }),
                    )
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(ModalChosen { index });
                        cx.stop_propagation();
                    }))
                    .child(choice.clone())
                    .child(
                        canvas(
                            |_, _, _| {},
                            // The recorder fills the padding box; add the answer's border.
                            move |bounds, _, _, _| {
                                painted
                                    .borrow_mut()
                                    .choices
                                    .push(bounds.dilate(px(metrics.line())))
                            },
                        )
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full(),
                    ),
            );
        }
        let painted = self.frame.clone();
        div()
            .id("modal")
            .debug_selector(|| "modal".into())
            .track_focus(&self.focus)
            .relative()
            .flex()
            .flex_col()
            .w(px(metrics.rem_pixels(MODAL_WIDTH_REM)))
            .max_w_full()
            .on_key_down(cx.listener(Self::on_key))
            .child({
                let body = div()
                    .flex()
                    .flex_col()
                    .gap(px(metrics.space()))
                    .child(crate::painted_text(self.spec().message.clone()))
                    .children(self.spec().detail.clone().map(|detail| {
                        crate::painted_text(detail).text_color(theme.color(Token::TextMuted))
                    }))
                    .children(self.content.clone());
                let weak = cx.weak_entity();
                DialogFrame::new(style, self.spec().title.clone(), body, move |_, cx| {
                    if let Some(modal) = weak.upgrade() {
                        modal.update(cx, |modal, cx| {
                            cx.emit(ModalChosen {
                                index: modal.spec.cancel,
                            })
                        });
                    }
                })
                .right(answers)
            })
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| painted.borrow_mut().bounds = Some(bounds),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}

/// The full-size layer a host puts over its content, as the last child of a `relative`
/// root. It takes every pointer event over the content beneath (occlusion), so a press
/// outside the box reaches nothing below. Every mouse press outside the box, of any button,
/// calls `on_outside_press` once (decision B4; gpui's `on_mouse_down_out`, as the kit menu
/// closes); the host decides what it means (the shell's palette closes, the unsaved-changes confirmation
/// does nothing). A press inside the box does not call it. It places `content` in a box at
/// the top centre: one `elevated_surface.background` box with a 1 DIP `border` line, below the tab
/// strip (ADR 0054). The layer is an ordinary child of the host, so the
/// host's key bindings stay reachable while focus is inside it (`ux.md` 2.2). The host
/// shows and hides the layer and restores focus.
pub fn overlay_layer(
    style: UiStyle,
    content: impl IntoElement,
    on_outside_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    overlay_at(style, 60. / 14., content, on_outside_press)
}

/// A command palette or finder floats below the title and tab strips.
pub fn picker_layer(
    style: UiStyle,
    content: impl IntoElement,
    on_outside_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    overlay_at(style, 5., content, on_outside_press)
}

fn overlay_at(
    style: UiStyle,
    inset_rem: f32,
    content: impl IntoElement,
    on_outside_press: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let metrics = style.metrics;
    let theme = style.theme;
    div()
        .id("overlay-layer")
        .debug_selector(|| "overlay-layer".into())
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .occlude()
        .flex()
        .flex_col()
        .items_center()
        .bg(match theme {
            crate::theme::Theme::Dark => gpui::black().opacity(0.28),
            crate::theme::Theme::Light => gpui::Hsla::from(gpui::rgb(0x14161e)).opacity(0.18),
        })
        .pt(px(metrics.rem_pixels(inset_rem)))
        .child(
            style
                .floating(div())
                .debug_selector(|| "overlay-box".into())
                .max_w_full()
                .max_h_full()
                .bg(theme.color(Token::ElevatedSurfaceBackground))
                .border(px(metrics.line()))
                .border_color(theme.color(Token::Border))
                .on_mouse_down_out(on_outside_press)
                .child(content),
        )
}
