//! Kit surfaces shared by controls, menus and information panels (ADR 0053).
use crate::{
    UiStyle,
    metrics::{CODE_FONT_FAMILY, FONT_FAMILY},
    theme::Token,
};
use gpui::{
    BoxShadow, Div, FontWeight, IntoElement, SharedString, Styled, div, linear_color_stop,
    linear_gradient, prelude::*, px,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonDepth {
    Flat,
    Bevel,
    #[default]
    SoftShadow,
    Gradient,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    #[default]
    Text,
    Icon,
    Primary,
    Segment,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Press {
    Rest,
    Hover,
    Down,
}

impl UiStyle {
    pub(crate) fn control<S: Styled>(
        self,
        element: S,
        kind: ButtonKind,
        selected: bool,
        inert: bool,
        press: Press,
    ) -> S {
        let theme = self.theme;
        let colors = theme.control_colors();
        let down = press == Press::Down;
        let hover = press == Press::Hover;
        let bare = kind == ButtonKind::Icon || (kind == ButtonKind::Segment && !selected);
        let primary = kind == ButtonKind::Primary && !inert;
        let base = if inert {
            theme.color(if bare {
                Token::GhostBackground
            } else {
                Token::ElementDisabled
            })
        } else if down {
            theme.color(Token::ElementSelected)
        } else if primary {
            if hover {
                colors.primary_hover
            } else {
                colors.primary
            }
        } else if selected || hover {
            colors.hover
        } else if bare && self.depth != ButtonDepth::Bevel {
            theme.color(Token::GhostBackground)
        } else {
            colors.face
        };
        let outline = if (bare && !hover && !selected) || kind == ButtonKind::Segment {
            Token::BorderTransparent
        } else {
            Token::Border
        };
        let mut el = element
            .bg(base)
            .border_1()
            .border_color(theme.color(outline));
        if inert || (bare && !hover && !selected && !down && self.depth != ButtonDepth::Bevel) {
            return el;
        }
        let shadow = |x, y, blur, c| BoxShadow::new(px(x), px(y), c).blur_radius(px(blur));
        let light = colors.light;
        let shade = colors.shade;
        match self.depth {
            ButtonDepth::Flat => {}
            ButtonDepth::Bevel => {
                let (hi, lo) = if down || (selected && kind == ButtonKind::Segment) {
                    (shade.opacity(0.55), light)
                } else {
                    (light, shade.opacity(0.55))
                };
                el = el.border_0().shadow(vec![
                    shadow(2., 2., 0., hi).inset(),
                    shadow(-2., -2., 0., lo).inset(),
                ]);
            }
            ButtonDepth::SoftShadow => {
                let shadows = if down {
                    vec![shadow(0., 1., 2., colors.shadow).inset()]
                } else {
                    vec![
                        shadow(0., 1., 0., colors.highlight).inset(),
                        shadow(
                            0.,
                            if hover { 2. } else { 1. },
                            if hover {
                                5.
                            } else if primary {
                                3.
                            } else {
                                2.
                            },
                            colors.shadow,
                        ),
                    ]
                };
                el = el.shadow(shadows);
            }
            ButtonDepth::Gradient => {
                if !down {
                    let fill = linear_gradient(
                        180.,
                        linear_color_stop(base.blend(colors.gradient), 0.),
                        linear_color_stop(base, 0.7),
                    );
                    el = el.bg(fill).shadow(vec![shadow(0., 1., 1., colors.shadow)]);
                } else {
                    el = el.shadow(vec![shadow(0., 1., 2., colors.shadow).inset()]);
                }
            }
        }
        el
    }

    /// Applies the selected depth to a menu, popup, modal, picker or tooltip.
    pub fn floating<S: Styled>(self, element: S) -> S {
        let c = self.theme.control_colors();
        let el = element
            .bg(self.theme.color(Token::ElevatedSurfaceBackground))
            .border_1()
            .border_color(self.theme.color(Token::Border));
        match self.depth {
            ButtonDepth::Flat => el,
            ButtonDepth::Bevel => el.shadow(vec![
                BoxShadow::new(px(2.), px(2.), c.light).inset(),
                BoxShadow::new(px(-2.), px(-2.), c.shade.opacity(0.6)).inset(),
            ]),
            ButtonDepth::SoftShadow | ButtonDepth::Gradient => el.shadow(vec![
                BoxShadow::new(px(0.), px(12.), c.float_far).blur_radius(px(32.)),
                BoxShadow::new(px(0.), px(2.), c.float_near).blur_radius(px(8.)),
            ]),
        }
    }

    /// Group adjacent choices; the individual Buttons retain their focus and callbacks.
    pub fn segment_group(self) -> Div {
        let group = div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .border_1()
            .border_color(self.theme.color(Token::Border))
            .bg(self.theme.color(Token::PanelBackground));
        if self.depth == ButtonDepth::SoftShadow {
            group.shadow(vec![
                BoxShadow::new(px(0.), px(1.), self.theme.control_colors().shadow)
                    .blur_radius(px(2.))
                    .inset(),
            ])
        } else {
            group
        }
    }

    /// Bordered information group. Append section rows and code boxes in display order.
    pub fn section(self, heading: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .border_1()
            .border_color(self.theme.color(Token::BorderVariant))
            .bg(self.theme.color(Token::PanelBackground))
            .font_family(FONT_FAMILY)
            .text_size(px(self.metrics.body_size()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .min_h(px(self.metrics.rem_pixels(1.9)))
                    .px(px(self.metrics.padding()))
                    .border_b_1()
                    .border_color(self.theme.color(Token::BorderVariant))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(crate::painted_text(heading)),
            )
    }

    pub fn section_row(self, label: impl Into<SharedString>, value: impl IntoElement) -> Div {
        div()
            .flex()
            .items_center()
            .min_w_0()
            .gap(px(self.metrics.padding()))
            .min_h(px(self.metrics.rem_pixels(2.3)))
            .px(px(self.metrics.padding()))
            .py(px(self.metrics.space()))
            .border_b_1()
            .border_color(self.theme.color(Token::BorderVariant))
            .child(
                crate::painted_text(label)
                    .w(px(self.metrics.rem_pixels(7.)))
                    .flex_shrink_0()
                    .text_color(self.theme.color(Token::TextMuted)),
            )
            .child(div().min_w_0().flex_1().child(value))
    }

    pub fn code_box(self, text: impl Into<SharedString>) -> Div {
        div()
            .min_w_0()
            .p(px(self.metrics.padding()))
            .font_family(CODE_FONT_FAMILY)
            .text_size(px(self.metrics.body_size()))
            .bg(self.theme.color(Token::EditorBackground))
            .child(crate::painted_text(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{UiLanguage, metrics::UiMetrics, theme::Theme};
    #[test]
    fn chosen_segment_and_popup_follow_all_four_depths_in_both_themes() {
        for theme in [Theme::Dark, Theme::Light] {
            for depth in [
                ButtonDepth::Flat,
                ButtonDepth::Bevel,
                ButtonDepth::SoftShadow,
                ButtonDepth::Gradient,
            ] {
                let style = UiStyle {
                    theme,
                    depth,
                    language: UiLanguage::English,
                    metrics: UiMetrics::default(),
                };
                let mut selected =
                    style.control(div(), ButtonKind::Segment, true, false, Press::Rest);
                let mut plain =
                    style.control(div(), ButtonKind::Segment, false, false, Press::Rest);
                let mut popup = style.floating(div());
                assert!(
                    selected.style().background != plain.style().background
                        || selected.style().box_shadow != plain.style().box_shadow
                );
                let shadows = popup.style().box_shadow.as_deref().unwrap_or_default();
                match depth {
                    ButtonDepth::Flat => assert!(shadows.is_empty()),
                    ButtonDepth::Bevel => {
                        assert!(shadows.len() == 2 && shadows.iter().all(|s| s.inset))
                    }
                    ButtonDepth::SoftShadow | ButtonDepth::Gradient => assert!(
                        shadows.len() == 2
                            && shadows[0].blur_radius == px(32.)
                            && !shadows[0].inset
                    ),
                }
                if depth == ButtonDepth::Gradient {
                    let mut down =
                        style.control(div(), ButtonKind::Segment, true, false, Press::Down);
                    assert_ne!(selected.style().background, down.style().background);
                }
            }
        }
    }
}
