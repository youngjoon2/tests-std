// Button/focus/tooltip primitive usage adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/tab_stop.rs and crates/gpui/src/elements/div.rs (Apache-2.0),
// via task/T009-shell-theme-spike at e4b07faf59612d0bbc4221ffe1bfe4b7fa5387d8,
// spikes/shell/src/shell.rs. See ../NOTICE.md.
use crate::{Tooltip, UiAppearance, icons::Icon, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    App, ElementId, Entity, FocusHandle, IntoElement, MouseButton, RenderOnce, SharedString,
    Window, div, prelude::*, px,
};
use std::rc::Rc;

type Activate = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    focus: FocusHandle,
    appearance: Entity<UiAppearance>,
    icon: Option<Icon>,
    kind: crate::ButtonKind,
    hide_label: bool,
    icon_at_end: bool,
    shortcut: Option<SharedString>,
    compact_padding: bool,
    flush_start: bool,
    shrink_label: bool,
    tooltip_label: Option<SharedString>,
    icon_color: Option<Token>,
    disabled: bool,
    /// Drawn as disabled with this reason in the tooltip, and still activated: the owner says
    /// why it cannot run (`ux.md` 3).
    reason: Option<SharedString>,
    selected: bool,
    activate: Option<Activate>,
}

impl Button {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        focus: &FocusHandle,
        appearance: Entity<UiAppearance>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            focus: focus.clone(),
            appearance,
            icon: None,
            kind: crate::ButtonKind::Text,
            hide_label: false,
            icon_at_end: false,
            shortcut: None,
            compact_padding: false,
            flush_start: false,
            shrink_label: false,
            tooltip_label: None,
            icon_color: None,
            disabled: false,
            reason: None,
            selected: false,
            activate: None,
        }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.icon_at_end = false;
        self
    }
    /// Places the icon after the label, as on a menu trigger.
    pub fn trailing_icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.icon_at_end = true;
        self
    }

    /// Uses the available panel width and places the secondary key at the far edge.
    /// The icon, name, key and space between them share the button's activation target.
    pub fn full_width_with_shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// The required label is retained in the tooltip.
    pub fn icon_only(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self.kind = crate::ButtonKind::Icon;
        self.hide_label = true;
        self
    }
    pub fn kind(mut self, kind: crate::ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    /// Quiet text control in the status bar, styled independently of raised actions.
    pub fn status_item(self) -> Self {
        self.kind(crate::ButtonKind::Status)
    }
    /// Full accessible wording when the face shows a count or another compact value.
    pub fn tooltip_label(mut self, label: impl Into<SharedString>) -> Self {
        self.tooltip_label = Some(label.into());
        self
    }
    pub fn icon_color(mut self, color: Token) -> Self {
        self.icon_color = Some(color);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Draws the button as disabled, its tooltip the label and `reason` (the owner's
    /// `쓸 수 없음(이유)`, `ux.md` 3), while a press or Enter still calls the owner: what it
    /// cannot do now is told, not silently dropped. `None` leaves the button as it is.
    pub fn unavailable(mut self, reason: Option<SharedString>) -> Self {
        self.reason = reason;
        self
    }
    /// An unavailable action with a visible focus target and an explanatory tooltip.
    pub fn disabled_reason(self, reason: Option<SharedString>) -> Self {
        self.disabled(reason.is_some()).unavailable(reason)
    }
    /// Uses the small horizontal inset in a crowded group without reducing the control height.
    pub fn compact_padding(mut self) -> Self {
        self.compact_padding = true;
        self
    }
    /// Lets a crowded row shorten the button: its words end in an ellipsis before the row has to
    /// scroll, the whole label staying in the tooltip (the status bar's names, review L11).
    pub fn shrink_label(mut self) -> Self {
        self.shrink_label = true;
        self
    }
    /// Aligns the leading content with the surrounding column; the end inset and hit height remain.
    pub fn flush_start(mut self) -> Self {
        self.flush_start = true;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    pub fn on_activate(mut self, callback: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.activate = Some(Rc::new(callback));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        // `disabled` stops the owner's call; `inert` is the look of either.
        let disabled = self.disabled;
        let inert = disabled || self.reason.is_some();
        use crate::surface::Press;
        let kind = self.kind;
        let selected = self.selected;
        let status = kind == crate::ButtonKind::Status;
        let ink = if inert {
            theme.color(Token::TextDisabled)
        } else if kind == crate::ButtonKind::Primary
            && matches!(
                style.depth,
                crate::ButtonDepth::SoftShadow | crate::ButtonDepth::Gradient
            )
        {
            theme.control_colors().on_primary
        } else if matches!(
            kind,
            crate::ButtonKind::Segment | crate::ButtonKind::PanelTab
        ) {
            theme.color(if selected {
                Token::Text
            } else {
                Token::TextMuted
            })
        } else if selected {
            theme.color(Token::TextAccent)
        } else if status {
            theme.color(Token::TextMuted)
        } else {
            theme.color(Token::Text)
        };
        let click = self.activate.clone();
        let key = self.activate;
        let focus = self.focus.clone();
        let title = self.tooltip_label.unwrap_or_else(|| self.label.clone());
        let tip = match &self.reason {
            Some(reason) => SharedString::from(format!("{title} · {reason}")),
            None => title,
        };
        let appearance = self.appearance;
        let icon_selector = format!("{}-icon", self.id);
        let label_selector = format!("{}-label", self.id);
        let reason_selector = self
            .reason
            .as_ref()
            .map(|reason| format!("{}-unavailable:{reason}", self.id));
        let ring_focus = self.focus.clone();
        // The canvas is inside a one-DIP border. A flat primary action needs a separate
        // ring outside that border, which already has the focus colour at rest.
        let ring_outset = px(metrics.line())
            + if style.depth == crate::ButtonDepth::Flat && kind == crate::ButtonKind::Primary {
                metrics.gap(crate::metrics::Space::Hair)
            } else {
                px(0.)
            };
        let mut button = style
            .control(div(), kind, selected, inert, Press::Rest)
            .id(self.id)
            .track_focus(&self.focus)
            .flex()
            .when(self.icon_at_end, |button| button.flex_row_reverse())
            .items_center()
            .justify_center()
            .when(self.shortcut.is_some(), |row| row.w_full().justify_start())
            .when(!self.shrink_label, |button| button.flex_shrink_0())
            .when(self.shrink_label, |button| {
                button.flex_shrink(1.).overflow_hidden()
            })
            .min_w_0()
            .h(px(if status {
                metrics.status_item_height()
            } else if kind == crate::ButtonKind::PanelTab {
                // A panel tab fills its strip above the strip's rule.
                metrics.header_height() - metrics.line()
            } else if kind == crate::ButtonKind::Segment {
                metrics.segment_height()
            } else {
                metrics.button_height()
            }))
            .px(px(if status {
                metrics.space()
            } else if self.hide_label {
                0.
            } else if kind == crate::ButtonKind::PanelTab {
                // The first tab's words stand on the region's start line.
                f32::from(metrics.start_line())
            } else if self.compact_padding {
                metrics.space()
            } else if kind == crate::ButtonKind::Segment {
                // A choice of a segment group: the gap step, the group stays compact.
                metrics.padding()
            } else {
                metrics.button_padding()
            }))
            .when(self.flush_start, |button| button.pl_0())
            .gap(px(metrics.space()))
            .font_family(FONT_FAMILY)
            .text_size(px(if status {
                metrics.secondary_size()
            } else {
                metrics.ui_font_size()
            }))
            .text_color(ink)
            .relative()
            .child(
                gpui::canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        if ring_focus.is_focused(window) && window.last_input_was_keyboard() {
                            window.paint_quad(gpui::outline(
                                bounds.dilate(ring_outset),
                                theme.color(Token::BorderFocused),
                                gpui::BorderStyle::Solid,
                            ));
                        }
                    },
                )
                .absolute()
                .left_0()
                .top_0()
                .size_full(),
            )
            .tooltip(move |_, cx| {
                cx.new(|cx| Tooltip::new(tip.clone(), appearance.clone(), cx))
                    .into()
            })
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
            })
            .on_click(move |_, window, cx| {
                if !disabled {
                    if let Some(callback) = &click {
                        callback(window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .on_key_down(move |event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                    && !modifiers.function
                    && !modifiers.shift
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    if !disabled
                        && !event.is_held
                        && let Some(callback) = &key
                    {
                        callback(window, cx);
                    }
                    cx.stop_propagation();
                }
            });
        if let Some(selector) = reason_selector {
            button = button.child(
                div()
                    .debug_selector(move || selector.clone())
                    .absolute()
                    .size_0(),
            );
        }
        if !inert {
            button = button
                .cursor_pointer()
                .hover(move |s| {
                    let hover = style.control(s, kind, selected, false, Press::Hover);
                    if status {
                        hover.text_color(theme.color(Token::Text))
                    } else {
                        hover
                    }
                })
                .active(move |s| style.control(s, kind, selected, false, Press::Down));
        }
        if let Some(icon) = self.icon {
            let token = if inert {
                Token::IconDisabled
            } else if let Some(token) = self.icon_color {
                token
            } else if selected {
                Token::IconAccent
            } else if status {
                Token::TextMuted
            } else {
                Token::Icon
            };
            let glyph = if status {
                icon.draw_status(theme, token, metrics)
            } else {
                icon.draw(theme, token, metrics)
            };
            button = button.child(
                div()
                    .id("button-icon")
                    .debug_selector(move || icon_selector.clone())
                    .flex()
                    .flex_shrink_0()
                    .child(glyph),
            );
        }
        if self.hide_label || kind == crate::ButtonKind::Icon {
            button.w(px(metrics.button_height()))
        } else {
            let words = self.label.clone();
            button
                .debug_selector(move || crate::text_selector(&words))
                .child(
                    div()
                        .id("button-label")
                        .debug_selector(move || label_selector.clone())
                        .min_w_0()
                        .flex()
                        .whitespace_nowrap()
                        .when(self.shrink_label, |words| {
                            words.overflow_hidden().text_ellipsis()
                        })
                        .child(self.label),
                )
                .when_some(self.shortcut, |button, keys| {
                    button.child(
                        crate::painted_text(keys)
                            .ml_auto()
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .text_size(px(metrics.secondary_size()))
                            .text_color(theme.color(if inert {
                                Token::TextDisabled
                            } else {
                                Token::TextMuted
                            })),
                    )
                })
        }
    }
}

impl crate::UiStyle {
    /// A square checkbox mark. The surrounding labelled control owns focus and toggling.
    pub fn checkbox_mark(self, checked: bool) -> gpui::Div {
        let colors = self.theme.control_colors();
        let face = if checked {
            colors.primary
        } else {
            self.theme.color(Token::EditorBackground)
        };
        let edge = if checked {
            colors.primary
        } else {
            self.theme.color(Token::Border)
        };
        div()
            .debug_selector(move || format!("checkbox-mark:{checked}"))
            .size(px(self.metrics.icon_size()))
            .flex_shrink_0()
            .border_1()
            .border_color(edge)
            .bg(face)
            .when(checked, |mark| {
                mark.child(
                    div()
                        .size_full()
                        .debug_selector(|| "checkbox-tick".into())
                        .child(
                            gpui::canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    // The two-DIP tick follows the box at every UI size.
                                    let at = |x: f32, y: f32| {
                                        bounds.origin
                                            + gpui::point(
                                                bounds.size.width * (x / 12.),
                                                bounds.size.height * (y / 12.),
                                            )
                                    };
                                    let mut path = gpui::Path::new(at(5., 7.2));
                                    for (x, y) in
                                        [(9.5, 2.7), (10.9, 4.1), (5., 10.), (1.2, 6.2), (2.6, 4.8)]
                                    {
                                        path.line_to(at(x, y));
                                    }
                                    window.paint_path(path, colors.on_primary);
                                },
                            )
                            .size_full(),
                        ),
                )
            })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTone {
    Error,
    Warning,
    Success,
    Info,
    Hint,
    /// A state at rest or of absence (「진행 중인 실행 없음」 and the like): the muted text
    /// colour, not the accent, which is for what is chosen and the focus (review L16, ADR 0052
    /// decision 5). Its words and icon say what it is.
    Neutral,
}

impl StatusTone {
    pub(crate) fn foreground(self) -> Token {
        match self {
            Self::Error => Token::Error,
            Self::Warning => Token::Warning,
            Self::Success => Token::Success,
            Self::Info => Token::Info,
            Self::Hint => Token::Hint,
            Self::Neutral => Token::TextMuted,
        }
    }
}

type StatusStyle = (Icon, StatusTone);
/// Status icons and tones for searching, current, stale and unavailable derived views.
pub const DERIVED_STYLES: (StatusStyle, StatusStyle, StatusStyle, StatusStyle) = (
    (Icon::Search, StatusTone::Info),
    (Icon::Success, StatusTone::Info),
    (Icon::Refresh, StatusTone::Warning),
    (Icon::Warning, StatusTone::Warning),
);

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusPresentation {
    Value,
    Bar,
    Chip,
}

/// Both a nonblank label and an icon are mandatory.
#[derive(IntoElement)]
pub struct StatusLabel {
    text: SharedString,
    icon: Icon,
    tone: StatusTone,
    appearance: Entity<UiAppearance>,
    presentation: StatusPresentation,
    context: Option<(ElementId, SharedString, SharedString)>,
}

impl StatusLabel {
    pub fn new(
        text: impl Into<SharedString>,
        icon: Icon,
        tone: StatusTone,
        appearance: Entity<UiAppearance>,
    ) -> Result<Self, &'static str> {
        let text = text.into();
        if text.trim().is_empty() {
            return Err("status label must contain text");
        }
        Ok(Self {
            text,
            icon,
            tone,
            appearance,
            presentation: StatusPresentation::Value,
            context: None,
        })
    }

    /// Quiet single-line status text for chrome, at the secondary type size.
    pub fn status_bar(mut self) -> Self {
        self.presentation = StatusPresentation::Bar;
        self
    }

    /// A bordered chip for a header that calls for a badge.
    pub fn chip(mut self) -> Self {
        self.presentation = StatusPresentation::Chip;
        self
    }

    /// A leading name or location gives up space first. The whole wording stays in the tooltip.
    pub fn with_context(
        mut self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        tooltip: impl Into<SharedString>,
    ) -> Self {
        self.context = Some((id.into(), name.into(), tooltip.into()));
        self
    }
}

impl RenderOnce for StatusLabel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let foreground = self.tone.foreground();
        let metrics = style.metrics;
        let plain_value = self.presentation == StatusPresentation::Value;
        let line_height = metrics.rem_pixels(1.2);
        // A glyph beside body or secondary words is the small icon step (review L15).
        let glyph = metrics.row_icon_size();
        let size = if plain_value {
            metrics.body_size()
        } else {
            metrics.secondary_size()
        };
        let words = self.text.clone();
        let icon = self.icon;
        let words_element = crate::painted_text(self.text).min_w_0();
        let words_element = if plain_value && self.context.is_none() {
            words_element.whitespace_normal()
        } else {
            words_element.whitespace_nowrap()
        };
        let body = div()
            .debug_selector(move || format!("status:{}:{}", icon.file_name(), words))
            .flex()
            .items_start()
            .self_start()
            .max_w_full()
            .min_w_0()
            .gap(px(metrics.space()))
            .when(self.context.is_some() || !plain_value, |d| {
                d.flex_shrink_0()
            })
            .when(self.presentation == StatusPresentation::Chip, |d| {
                d.px(px(metrics.padding()))
                    .py(px(metrics.line()))
                    .border(px(metrics.line()))
                    .border_color(style.theme.color(foreground))
            })
            .font_family(FONT_FAMILY)
            .text_size(px(size))
            .line_height(px(line_height))
            .text_color(style.theme.color(match self.presentation {
                StatusPresentation::Value => Token::Text,
                StatusPresentation::Bar => Token::TextMuted,
                StatusPresentation::Chip => foreground,
            }))
            .child(
                div()
                    .debug_selector(|| "status-label-icon".into())
                    .flex_none()
                    .size(px(glyph))
                    .mt(px((line_height - glyph) / 2.))
                    .child(icon.draw(style.theme, foreground, metrics).size(px(glyph))),
            )
            .child(words_element);
        if let Some((id, name, full)) = self.context {
            let appearance = self.appearance;
            let label = crate::TruncatedLabel::new("status-context-name", name, appearance.clone())
                .secondary()
                .with_tooltip(full.clone());
            div()
                .id(id)
                .flex()
                .items_center()
                .gap(px(metrics.space()))
                .min_w_0()
                .max_w_full()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .overflow_hidden()
                        .child(label),
                )
                .child(body)
                .tooltip(move |_, cx| {
                    cx.new(|cx| Tooltip::new(full.clone(), appearance.clone(), cx))
                        .into()
                })
                .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}

#[cfg(test)]
mod status_tests {
    use super::*;
    use gpui::{AppContext, Context, Render, TestAppContext, size};

    struct StatusPanel {
        words: &'static str,
        appearance: Entity<UiAppearance>,
    }

    impl Render for StatusPanel {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .whitespace_nowrap()
                .child(
                    StatusLabel::new(
                        self.words,
                        Icon::Warning,
                        StatusTone::Warning,
                        self.appearance.clone(),
                    )
                    .unwrap(),
                )
        }
    }

    #[gpui::test]
    fn the_safety_action_fills_the_row_and_the_secondary_key_is_inside_its_hit_target(
        cx: &mut TestAppContext,
    ) {
        struct Panel {
            appearance: Entity<UiAppearance>,
            focus: FocusHandle,
            calls: Rc<std::cell::Cell<u32>>,
        }
        impl Render for Panel {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let calls = self.calls.clone();
                div().w_full().flex().child(
                    Button::new("safe", "Make safe", &self.focus, self.appearance.clone())
                        .icon(Icon::Shield)
                        .full_width_with_shortcut("Ctrl+Shift+F12")
                        .on_activate(move |_, _| calls.set(calls.get() + 1)),
                )
            }
        }
        let (view, window) = cx.add_window_view(|w, cx| Panel {
            appearance: cx.new(|cx| UiAppearance::defaults(w, cx)),
            focus: crate::focus_handle(1, cx),
            calls: Rc::default(),
        });
        for width in [220., 300.] {
            window.simulate_resize(size(px(width), px(120.)));
            window.update(|w, cx| w.draw(cx).clear(cx));
            let row = window.debug_bounds("text:Make safe").unwrap();
            let icon = window.debug_bounds("safe-icon").unwrap();
            let name = window.debug_bounds("safe-label").unwrap();
            let key = window.debug_bounds("text:Ctrl+Shift+F12").unwrap();
            assert_eq!(row.size.width, px(width));
            assert!(row.left() <= icon.left() && icon.right() <= name.left());
            assert!(name.right() < key.left() && key.right() <= row.right());
            assert!(key.right() >= row.right() - px(12.));
            window.simulate_click(key.center(), gpui::Modifiers::none());
        }
        window.simulate_keystrokes("enter");
        assert_eq!(window.update(|_, cx| view.read(cx).calls.get()), 3);
    }

    #[gpui::test]
    fn a_selected_checkbox_paints_a_filled_square_and_an_inner_tick(cx: &mut TestAppContext) {
        struct BoxMark(Entity<UiAppearance>, bool);
        impl Render for BoxMark {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                div()
                    .flex()
                    .child(self.0.read(cx).snapshot().checkbox_mark(self.1))
            }
        }
        let (view, window) =
            cx.add_window_view(|w, cx| BoxMark(cx.new(|cx| UiAppearance::defaults(w, cx)), false));
        for mode in [
            crate::theme::ThemeMode::Dark,
            crate::theme::ThemeMode::Light,
        ] {
            for checked in [true, false] {
                let style = window.update(|win, cx| {
                    let appearance = view.read(cx).0.clone();
                    appearance.update(cx, |a, cx| a.set_mode(mode, cx));
                    view.update(cx, |v, cx| {
                        v.1 = checked;
                        cx.notify();
                    });
                    win.draw(cx).clear(cx);
                    appearance.read(cx).snapshot()
                });
                let bounds = window
                    .debug_bounds(if checked {
                        "checkbox-mark:true"
                    } else {
                        "checkbox-mark:false"
                    })
                    .unwrap();
                assert_eq!(bounds.size, size(px(14.), px(14.)));
                let tick = window.debug_bounds("checkbox-tick");
                assert_eq!(tick.is_some(), checked);
                if let Some(tick) = tick {
                    assert!(bounds.contains(&tick.origin) && bounds.contains(&tick.bottom_right()));
                }
                let colors = style.theme.control_colors();
                assert_ne!(colors.primary, colors.on_primary);
                let expected_fill = if checked {
                    colors.primary
                } else {
                    style.theme.color(Token::EditorBackground)
                };
                let expected_edge = if checked {
                    colors.primary
                } else {
                    style.theme.color(Token::Border)
                };
                window.update(|win, _| {
                    // GPUI draws the fill before the child and the border after it.
                    let quads = win.painted_quads();
                    let square = bounds.scale(win.scale_factor());
                    let is_box =
                        |q: &gpui::Quad| q.bounds == square && q.corner_radii == Default::default();
                    assert!(
                        quads
                            .iter()
                            .any(|q| is_box(q)
                                && q.background == gpui::solid_background(expected_fill)),
                        "missing {mode:?} fill for {checked}"
                    );
                    assert!(
                        quads.iter().any(|q| is_box(q)
                            && q.border_color == expected_edge
                            && q.border_widths.top == px(1.).scale(win.scale_factor())),
                        "missing {mode:?} edge for {checked}"
                    );
                });
            }
        }
    }

    #[test]
    fn status_diagnostic_svgs_supply_an_explicit_severity_color_at_the_compact_size() {
        let metrics = crate::metrics::UiMetrics::default();
        for theme in [crate::theme::Theme::Dark, crate::theme::Theme::Light] {
            for (icon, color) in [(Icon::Error, Token::Error), (Icon::Warning, Token::Warning)] {
                let mut svg = icon.draw_status(theme, color, metrics);
                assert_eq!(svg.style().text.color, Some(theme.color(color)));
                let mut expected = gpui::svg().size(px(metrics.row_icon_size()));
                assert_eq!(svg.style().size, expected.style().size);
            }
        }
    }

    #[gpui::test]
    fn only_the_chip_has_a_border_and_the_status_survives_a_long_name(cx: &mut TestAppContext) {
        struct Roles(Entity<UiAppearance>);
        impl Render for Roles {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let status = |text| {
                    StatusLabel::new(text, Icon::Warning, StatusTone::Warning, self.0.clone())
                        .unwrap()
                };
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .child(status("State"))
                    .child(status("Not selected").status_bar().with_context(
                        "location-status",
                        "an unusually long declared project and document location",
                        "an unusually long declared project and document location · Not selected",
                    ))
                    .child(status("Paused").chip())
            }
        }
        let (view, window) =
            cx.add_window_view(|w, cx| Roles(cx.new(|cx| UiAppearance::defaults(w, cx))));
        window.simulate_resize(size(px(176.), px(200.)));
        use crate::theme::ThemeMode::{Dark, Light};
        for (font, mode, warning) in [
            (12, Dark, 0xdec184ff),
            (14, Light, 0xa48819ff),
            (14, Dark, 0xdec184ff),
            (18, Light, 0xa48819ff),
            (24, Dark, 0xdec184ff),
        ] {
            window.update(|w, cx| {
                let appearance = view.read(cx).0.clone();
                appearance.update(cx, |a, cx| {
                    a.set_mode(mode, cx);
                    a.set_fonts(
                        crate::metrics::FontSize::new(font).unwrap(),
                        crate::metrics::FontSize::CONTENT_DEFAULT,
                        cx,
                    )
                });
                w.draw(cx).clear(cx);
            });
            let value = window
                .debug_bounds("status:triangle-alert.svg:State")
                .unwrap();
            let bar = window
                .debug_bounds("status:triangle-alert.svg:Not selected")
                .unwrap();
            let chip = window
                .debug_bounds("status:triangle-alert.svg:Paused")
                .unwrap();
            let name = window
                .debug_bounds("text:an unusually long declared project and document location")
                .unwrap();
            let word = window.debug_bounds("text:Not selected").unwrap();
            let style = window.update(|_, cx| view.read(cx).0.read(cx).snapshot());
            assert!(name.right() <= bar.left() && word.right() <= px(176.));
            let width = window.update(|w, _| {
                w.text_system()
                    .shape_line(
                        "Not selected".into(),
                        px(style.metrics.secondary_size()),
                        &[gpui::TextRun {
                            len: "Not selected".len(),
                            font: gpui::font(FONT_FAMILY),
                            ..Default::default()
                        }],
                        None,
                    )
                    .width
            });
            assert!((word.size.width - width).abs() <= px(1.));
            assert!(word.size.height <= px(style.metrics.rem_pixels(1.2) + 1.));
            let expected_ink = gpui::Hsla::from(gpui::rgba(warning));
            assert_eq!(style.theme.color(Token::Warning), expected_ink);
            window.update(|w, _| {
                let scale = w.scale_factor();
                let quads = w.painted_quads();
                for (bounds, bordered) in [(value, false), (bar, false), (chip, true)] {
                    let bounds = bounds.scale(scale);
                    assert!(!quads.iter().any(|q| {
                        q.bounds == bounds
                            && q.background == style.theme.color(Token::WarningBackground).into()
                    }));
                    assert_eq!(
                        quads.iter().any(|q| {
                            q.bounds == bounds
                                && q.border_color == expected_ink
                                && q.border_widths.top == px(1.).scale(scale)
                                && q.border_widths.bottom == px(1.).scale(scale)
                                && q.border_widths.left == px(1.).scale(scale)
                                && q.border_widths.right == px(1.).scale(scale)
                        }),
                        bordered
                    );
                }
            });
        }
    }

    #[gpui::test]
    fn status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel(
        cx: &mut TestAppContext,
    ) {
        for words in [
            "Ready",
            "Energization ledger · Unavailable (the last reading could not be recovered)",
            "통전 기록부 · 쓸 수 없음(저장소에서 마지막 기록을 읽지 못함)",
            "EXAMPLE0001000200030004000500060007000800090010001100120013001400150016",
        ] {
            let (panel, cx) = cx.add_window_view(|window, cx| StatusPanel {
                words,
                appearance: cx.new(|cx| UiAppearance::defaults(window, cx)),
            });
            let metrics = cx.update(|_, cx| panel.read(cx).appearance.read(cx).snapshot().metrics);
            let selector: &'static str =
                Box::leak(format!("status:{}:{words}", Icon::Warning.file_name()).into_boxed_str());
            let text: &'static str = Box::leak(crate::text_selector(words).into_boxed_str());
            for width in [900., 138.] {
                cx.simulate_resize(size(px(width), px(500.)));
                cx.update(|w, cx| w.draw(cx).clear(cx));
                let chip = cx.debug_bounds(selector).unwrap();
                let body = cx.debug_bounds(text).unwrap();
                let icon = cx.debug_bounds("status-label-icon").unwrap();
                assert!(chip.right() <= px(width));
                assert!(body.left() >= icon.right() && body.right() <= chip.right());
                assert!(body.bottom() <= chip.bottom());
                assert!((icon.size.width - px(metrics.body_size())).abs() <= px(1.));
                assert!((icon.size.height - px(metrics.body_size())).abs() <= px(1.));
                assert!(
                    icon.top() >= body.top()
                        && icon.bottom() <= body.top() + px(metrics.rem_pixels(1.2))
                );
                if width == 138. && words != "Ready" {
                    assert!(
                        body.size.height >= px(2. * metrics.rem_pixels(1.2) - 1.),
                        "{words}"
                    );
                } else {
                    assert!(
                        (chip.size.height - px(metrics.rem_pixels(1.2))).abs() <= px(1.),
                        "{words}"
                    );
                }
            }
        }
    }
}
