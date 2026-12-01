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
    /// A content-width text tab in a panel body.
    PanelTab,
    Status,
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
        let c = theme.control_colors();
        let down = press == Press::Down;
        let hover = press == Press::Hover;
        let idle = press == Press::Rest;
        let icon = kind == ButtonKind::Icon;
        let segment = kind == ButtonKind::Segment;
        let primary = kind == ButtonKind::Primary;
        let clear = theme.color(Token::BorderTransparent);
        let ghost = theme.color(if segment {
            Token::PanelBackground
        } else {
            Token::GhostBackground
        });
        if kind == ButtonKind::PanelTab {
            return element
                .border_b_1()
                .border_color(if selected {
                    theme.color(Token::TextAccent)
                } else {
                    clear
                })
                .bg(if !inert && !idle {
                    theme.color(Token::GhostHover)
                } else {
                    ghost
                });
        }
        if kind == ButtonKind::Status {
            return element
                .border_1()
                .border_color(clear)
                .bg(if !inert && !idle {
                    theme.color(Token::GhostHover)
                } else {
                    ghost
                });
        }
        let bare = icon || (segment && !selected);
        if inert {
            return element
                .border_1()
                .border_color(if bare {
                    clear
                } else {
                    theme.color(Token::Border)
                })
                .bg(if bare {
                    ghost
                } else {
                    theme.color(Token::ElementDisabled)
                });
        }
        let colored_primary =
            primary && matches!(self.depth, ButtonDepth::SoftShadow | ButtonDepth::Gradient);
        let selected_face = theme.color(Token::ElementSelected);
        let base = if colored_primary {
            if hover { c.primary_hover } else { c.primary }
        } else if self.depth == ButtonDepth::Bevel {
            c.face
        } else if down || (selected && self.depth == ButtonDepth::Flat) {
            selected_face
        } else if selected || hover {
            c.hover
        } else if bare {
            ghost
        } else {
            c.face
        };
        let outline = if self.depth == ButtonDepth::Flat && primary {
            theme.color(Token::BorderFocused)
        } else if colored_primary {
            c.shade.opacity(if self.depth == ButtonDepth::Gradient {
                0.30
            } else {
                0.25
            })
        } else if segment || (icon && idle && !selected) {
            clear
        } else {
            theme.color(Token::Border)
        };
        let mut el = element.border_1().border_color(outline).bg(base);
        if self.depth != ButtonDepth::Bevel && bare && idle && !selected {
            return el;
        }
        let shadow = |x, y, blur, c| {
            BoxShadow::new(self.metrics.scaled_px(x), self.metrics.scaled_px(y), c)
                .blur_radius(self.metrics.scaled_px(blur))
        };
        match self.depth {
            ButtonDepth::Flat => {}
            ButtonDepth::Bevel => {
                let (bright, dark) = (c.light, c.shade.opacity(0.55));
                let (top, bottom) = if down || (segment && selected) {
                    (dark, bright)
                } else {
                    (bright, dark)
                };
                el = el
                    .border_color(if primary { c.shade.opacity(0.7) } else { clear })
                    .shadow(vec![
                        shadow(2., 2., 0., top).inset(),
                        shadow(-2., -2., 0., bottom).inset(),
                    ]);
            }
            ButtonDepth::SoftShadow => {
                if down {
                    let color = if primary {
                        c.shade.opacity(0.35)
                    } else {
                        c.shadow
                    };
                    el = el
                        .relative()
                        .top(self.metrics.scaled_px(1.))
                        .shadow(vec![shadow(0., 1., 2., color).inset()]);
                } else if icon {
                    el = el.shadow(vec![shadow(0., 1., 2., c.shadow)]);
                } else {
                    let (lift, blur, highlight, shade) = if primary {
                        (
                            1.,
                            3.,
                            gpui::white().opacity(0.18),
                            c.shade.opacity(c.shadow.a + 0.08),
                        )
                    } else if hover && !segment {
                        (2., 5., c.highlight, c.shadow)
                    } else {
                        (1., 2., c.highlight, c.shadow)
                    };
                    el = el.shadow(vec![
                        shadow(0., 1., 0., highlight).inset(),
                        shadow(0., lift, blur, shade),
                    ]);
                }
            }
            ButtonDepth::Gradient => {
                if !down || primary {
                    let (overlay, stop) = if primary {
                        (gpui::white().opacity(0.16), 0.75)
                    } else {
                        (c.gradient, 0.70)
                    };
                    el = el.bg(linear_gradient(
                        180.,
                        linear_color_stop(base.blend(overlay), 0.),
                        linear_color_stop(base, stop),
                    ));
                }
                if down {
                    el = el.shadow(vec![
                        shadow(
                            0.,
                            1.,
                            2.,
                            if primary {
                                c.shade.opacity(0.35)
                            } else {
                                c.shadow
                            },
                        )
                        .inset(),
                    ]);
                } else if primary {
                    el = el.shadow(vec![shadow(0., 1., 2., c.shade.opacity(0.30))]);
                } else if !icon && !segment {
                    el = el.shadow(vec![shadow(0., 1., 1., c.shadow)]);
                }
            }
        }
        el
    }

    /// Applies the selected depth to a menu, popup, modal, picker or tooltip.
    pub fn floating<S: Styled>(self, element: S) -> S {
        let c = self.theme.control_colors();
        let scaled = |value| self.metrics.scaled_px(value);
        let el = element
            .bg(self.theme.color(Token::ElevatedSurfaceBackground))
            .border_1()
            .border_color(self.theme.color(Token::Border));
        match self.depth {
            ButtonDepth::Flat => el,
            ButtonDepth::Bevel => el.shadow(vec![
                BoxShadow::new(scaled(2.), scaled(2.), c.light).inset(),
                BoxShadow::new(scaled(-2.), scaled(-2.), c.shade.opacity(0.6)).inset(),
            ]),
            ButtonDepth::SoftShadow | ButtonDepth::Gradient => el.shadow(vec![
                BoxShadow::new(px(0.), scaled(12.), c.float_far).blur_radius(scaled(32.)),
                BoxShadow::new(px(0.), scaled(2.), c.float_near).blur_radius(scaled(8.)),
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
            .gap(px(1.))
            .bg(self.theme.color(Token::Border));
        if self.depth == ButtonDepth::Bevel {
            group.border_0()
        } else if self.depth == ButtonDepth::SoftShadow {
            group.shadow(vec![
                BoxShadow::new(
                    px(0.),
                    self.metrics.scaled_px(1.),
                    self.theme.control_colors().shadow.opacity(0.8),
                )
                .blur_radius(self.metrics.scaled_px(2.))
                .inset(),
            ])
        } else {
            group
        }
    }

    /// Fixed-size, center-aligned separator between editor breadcrumb segments.
    pub fn breadcrumb_separator(self) -> gpui::Svg {
        crate::icons::Icon::Next
            .draw(self.theme, Token::TextMuted, self.metrics)
            .size(self.metrics.scaled_px(10.))
            .flex_shrink_0()
    }

    /// Hosts panel-local text tabs. Use ButtonKind::PanelTab on each focusable choice.
    pub fn panel_tabs(self) -> Div {
        div()
            .flex()
            .items_center()
            .min_w_0()
            .h(px(self.metrics.rem_pixels(1.9)))
            .gap(self.metrics.scaled_px(2.))
            .px(self.metrics.scaled_px(8.))
            .border_b_1()
            .border_color(self.theme.color(Token::BorderVariant))
    }

    /// Insets an empty-state message or filter control on all sides, leaving adjacent tree
    /// rows and section rules free to span the dock.
    pub fn panel_inset(self) -> Div {
        div()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .p(self.metrics.scaled_px(8.))
    }

    /// Standard inset for free-standing information lines inside a panel.
    pub fn panel_line(self) -> Div {
        div()
            .min_w_0()
            .px(self.metrics.scaled_px(10.))
            .font_family(FONT_FAMILY)
            .text_size(px(self.metrics.body_size()))
    }

    /// Bordered information group. Append section rows and code boxes in display order.
    pub fn section(self, heading: impl Into<SharedString>) -> Div {
        self.section_with_hint(heading, None)
    }

    /// A section whose optional source or position is aligned at the far end of the header.
    pub fn section_with_hint(
        self,
        heading: impl Into<SharedString>,
        hint: Option<SharedString>,
    ) -> Div {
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
                    .px(self.metrics.scaled_px(10.))
                    .bg(self.theme.color(Token::TabBarBackground))
                    .border_b_1()
                    .mb(px(-1.))
                    .border_color(self.theme.color(Token::BorderVariant))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(crate::painted_text(heading))
                    .when_some(hint, |header, hint| {
                        let words = hint.clone();
                        header.child(div().flex_1()).child(
                            div()
                                .debug_selector(move || format!("section-hint-{words}"))
                                .text_size(px(self.metrics.secondary_size()))
                                .text_color(self.theme.color(Token::TextMuted))
                                .font_weight(FontWeight::NORMAL)
                                .child(crate::painted_text(hint)),
                        )
                    }),
            )
    }

    /// A key/value row with a label column scaled from 130 DIP.
    pub fn section_row(self, label: impl Into<SharedString>, value: impl IntoElement) -> Div {
        self.section_row_with_label_width(label, value, px(130.))
    }

    /// Specify the label width at the 14-DIP UI size. It scales with the window and caps at 45% of the available
    /// content width so the value keeps a place on a narrow panel.
    pub fn section_row_with_label_width(
        self,
        label: impl Into<SharedString>,
        value: impl IntoElement,
        label_width: gpui::Pixels,
    ) -> Div {
        self.section_frame()
            .child(
                crate::painted_text(label)
                    .w(self.metrics.scaled_px(f32::from(label_width).max(0.)))
                    .max_w(gpui::relative(0.45))
                    .flex_shrink_0()
                    .text_color(self.theme.color(Token::TextMuted)),
            )
            .child(div().min_w_0().flex_1().child(value))
    }

    /// A row of a section that is one line without a key column: the value runs across the
    /// row, in the frame of [`Self::section_row`] (its height, inset, rule and size). For a fact
    /// whose words are one phrase that has no key of its own (BB3-UI F9: who started a run).
    pub fn section_line(self, value: impl IntoElement) -> Div {
        self.section_frame()
            .child(div().min_w_0().flex_1().child(value))
    }

    fn section_frame(self) -> Div {
        div()
            .flex()
            .items_center()
            .min_w_0()
            .w_full()
            .gap(self.metrics.scaled_px(10.))
            .min_h(px(self.metrics.rem_pixels(2.3)))
            .font_family(FONT_FAMILY)
            .text_size(px(self.metrics.body_size()))
            .px(self.metrics.scaled_px(10.))
            .py(self.metrics.scaled_px(4.))
            .border_t_1()
            .border_color(self.theme.color(Token::BorderVariant))
    }

    pub fn code_box(self, text: impl Into<SharedString>) -> Div {
        div()
            .min_w_0()
            .px(self.metrics.scaled_px(10.))
            .py(self.metrics.scaled_px(8.))
            .font_family(CODE_FONT_FAMILY)
            .line_height(px(self.metrics.content_font_size() * 1.4))
            .text_size(px(self.metrics.content_font_size()))
            .bg(self.theme.color(Token::EditorBackground))
            .child(crate::painted_text(text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{UiLanguage, metrics::UiMetrics, theme::Theme};
    fn appearance(theme: Theme, depth: ButtonDepth) -> UiStyle {
        UiStyle {
            theme,
            depth,
            language: UiLanguage::English,
            metrics: UiMetrics::default(),
        }
    }

    #[test]
    fn panel_insets_wrap_only_the_filter_or_message_and_scale_on_each_edge() {
        use crate::metrics::FontSize;
        for base in [12, 14, 18, 24] {
            let mut style = appearance(Theme::Dark, ButtonDepth::Bevel);
            style.metrics = UiMetrics::new(FontSize::new(base).unwrap(), FontSize::CONTENT_DEFAULT);
            let mut inset = style.panel_inset();
            assert_eq!(
                inset.style().padding,
                div().p(px(8. * base as f32 / 14.)).style().padding
            );
        }
    }

    #[test]
    fn text_primary_icon_and_segment_have_the_sampled_faces_and_shadows() {
        use ButtonDepth::{Bevel, Flat, Gradient, SoftShadow};
        use ButtonKind::{Icon, Primary, Segment, Status, Text};
        use Press::{Down, Hover, Rest};
        use gpui::solid_background as solid;
        let shadow = |x, y, blur, color| BoxShadow::new(px(x), px(y), color).blur_radius(px(blur));
        for theme in [Theme::Dark, Theme::Light] {
            let c = theme.control_colors();
            let sel = theme.color(Token::ElementSelected);
            let bare = theme.color(Token::GhostBackground);
            let top = shadow(0., 1., 0., c.highlight).inset();
            let lift = shadow(0., 1., 2., c.shadow);
            let down = shadow(0., 1., 2., c.shadow).inset();
            let primary_down = shadow(0., 1., 2., c.shade.opacity(0.35)).inset();
            let check = |depth, kind, press, chosen, face, shadows: &[BoxShadow]| {
                let mut control =
                    appearance(theme, depth).control(div(), kind, chosen, false, press);
                assert_eq!(
                    control.style().background,
                    div().bg(face).style().background,
                    "{depth:?} {kind:?}"
                );
                assert_eq!(
                    control.style().box_shadow.as_deref().unwrap_or_default(),
                    shadows,
                    "{depth:?} {kind:?}"
                );
            };
            for kind in [Text, Primary] {
                check(Flat, kind, Rest, false, solid(c.face), &[]);
            }
            check(Flat, Text, Down, false, solid(sel), &[]);
            check(Flat, Icon, Hover, false, solid(c.hover), &[]);
            check(Flat, Segment, Rest, true, solid(sel), &[]);
            assert_eq!(
                appearance(theme, Flat)
                    .control(div(), Primary, false, false, Rest)
                    .style()
                    .border_color,
                Some(theme.color(Token::BorderFocused))
            );

            let dark = c.shade.opacity(0.55);
            let bevel = |light, dark| {
                [
                    shadow(2., 2., 0., light).inset(),
                    shadow(-2., -2., 0., dark).inset(),
                ]
            };
            for kind in [Text, Icon, Primary] {
                check(
                    Bevel,
                    kind,
                    Rest,
                    false,
                    solid(c.face),
                    &bevel(c.light, dark),
                );
            }
            check(
                Bevel,
                Text,
                Down,
                false,
                solid(c.face),
                &bevel(dark, c.light),
            );
            check(
                Bevel,
                Segment,
                Rest,
                true,
                solid(c.face),
                &bevel(dark, c.light),
            );

            check(
                SoftShadow,
                Text,
                Rest,
                false,
                solid(c.face),
                &[top.clone(), lift.clone()],
            );
            check(
                SoftShadow,
                Text,
                Hover,
                false,
                solid(c.hover),
                &[top.clone(), shadow(0., 2., 5., c.shadow)],
            );
            check(
                SoftShadow,
                Text,
                Down,
                false,
                solid(sel),
                std::slice::from_ref(&down),
            );
            check(
                SoftShadow,
                Segment,
                Rest,
                true,
                solid(c.hover),
                &[top, lift.clone()],
            );
            check(SoftShadow, Icon, Hover, false, solid(c.hover), &[lift]);
            check(
                SoftShadow,
                Primary,
                Rest,
                false,
                solid(c.primary),
                &[
                    shadow(0., 1., 0., gpui::white().opacity(0.18)).inset(),
                    shadow(0., 1., 3., c.shade.opacity(c.shadow.a + 0.08)),
                ],
            );
            check(
                SoftShadow,
                Primary,
                Down,
                false,
                solid(c.primary),
                std::slice::from_ref(&primary_down),
            );
            let soft = appearance(theme, SoftShadow);
            for kind in [Text, Icon, Primary] {
                assert_eq!(
                    soft.control(div(), kind, false, false, Down)
                        .style()
                        .inset
                        .top,
                    div().top(px(1.)).style().inset.top
                );
            }
            assert_eq!(
                soft.segment_group().style().box_shadow.as_deref().unwrap(),
                &[shadow(0., 1., 2., c.shade.opacity(c.shadow.a * 0.8)).inset()]
            );

            let gradient = |base: gpui::Hsla, overlay, stop| {
                linear_gradient(
                    180.,
                    linear_color_stop(base.blend(overlay), 0.),
                    linear_color_stop(base, stop),
                )
            };
            let primary_gradient = gradient(c.primary, gpui::white().opacity(0.16), 0.75);
            check(
                Gradient,
                Text,
                Rest,
                false,
                gradient(c.face, c.gradient, 0.70),
                &[shadow(0., 1., 1., c.shadow)],
            );
            check(Gradient, Text, Down, false, solid(sel), &[down]);
            check(
                Gradient,
                Icon,
                Hover,
                false,
                gradient(c.hover, c.gradient, 0.70),
                &[],
            );
            check(
                Gradient,
                Segment,
                Rest,
                true,
                gradient(c.hover, c.gradient, 0.70),
                &[],
            );
            check(
                Gradient,
                Primary,
                Rest,
                false,
                primary_gradient,
                &[shadow(0., 1., 2., c.shade.opacity(0.30))],
            );
            check(
                Gradient,
                Primary,
                Down,
                false,
                primary_gradient,
                &[primary_down],
            );
            for depth in [Flat, Bevel, SoftShadow, Gradient] {
                check(depth, Status, Rest, false, solid(bare), &[]);
                let mut status =
                    appearance(theme, depth).control(div(), Status, false, false, Rest);
                assert_eq!(
                    status.style().border_color,
                    Some(theme.color(Token::BorderTransparent))
                );
            }
        }
    }

    #[test]
    fn section_rows_separate_at_the_top_and_share_the_outer_bottom_border() {
        let style = appearance(Theme::Dark, ButtonDepth::SoftShadow);
        let mut row = style.section_row("label", "value");
        assert_eq!(
            row.style().border_widths,
            div().border_t_1().style().border_widths
        );
    }

    #[test]
    fn only_the_active_panel_tab_has_an_accent_underline_at_every_depth() {
        for theme in [Theme::Dark, Theme::Light] {
            for depth in [
                ButtonDepth::Flat,
                ButtonDepth::Bevel,
                ButtonDepth::SoftShadow,
                ButtonDepth::Gradient,
            ] {
                let style = appearance(theme, depth);
                for selected in [false, true] {
                    let mut tab =
                        style.control(div(), ButtonKind::PanelTab, selected, false, Press::Rest);
                    assert_eq!(
                        tab.style().border_widths,
                        div().border_b_1().style().border_widths
                    );
                    assert_eq!(
                        tab.style().border_color,
                        Some(theme.color(if selected {
                            Token::TextAccent
                        } else {
                            Token::BorderTransparent
                        }))
                    );
                    assert_eq!(
                        tab.style().background,
                        div()
                            .bg(theme.color(Token::GhostBackground))
                            .style()
                            .background
                    );
                    assert!(
                        tab.style()
                            .box_shadow
                            .as_deref()
                            .unwrap_or_default()
                            .is_empty()
                    );
                }
            }
        }
    }

    #[gpui::test]
    fn section_rows_keep_the_requested_label_width_and_room_for_narrow_values(
        cx: &mut gpui::TestAppContext,
    ) {
        use crate::metrics::FontSize;
        struct Rows(FontSize);
        impl gpui::Render for Rows {
            fn render(
                &mut self,
                _: &mut gpui::Window,
                _: &mut gpui::Context<Self>,
            ) -> impl IntoElement {
                let mut style = appearance(Theme::Dark, ButtonDepth::SoftShadow);
                style.metrics = UiMetrics::new(self.0, FontSize::CONTENT_DEFAULT);
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .child(style.section_row("General", crate::painted_text("General value")))
                    .child(style.section_row_with_label_width(
                        "CSV",
                        crate::painted_text("CSV value"),
                        px(90.),
                    ))
                    .child(style.section_row_with_label_width(
                        "Slot",
                        crate::painted_text("Slot value"),
                        px(64.),
                    ))
            }
        }
        let (rows, cx) = cx.add_window_view(|_, _| Rows(FontSize::UI_DEFAULT));
        for ui in [12, 14, 18, 24] {
            let size = FontSize::new(ui).expect("supported UI size");
            rows.update(cx, |rows, cx| {
                rows.0 = size;
                cx.notify();
            });
            let scale = ui as f32 / 14.;
            for width in [360., 140.] {
                cx.simulate_resize(gpui::size(px(width), px(200.)));
                cx.run_until_parked();
                for (label, value, desired) in [
                    ("text:General", "text:General value", 130.0_f32),
                    ("text:CSV", "text:CSV value", 90.),
                    ("text:Slot", "text:Slot value", 64.),
                ] {
                    let label = cx.debug_bounds(label).expect("painted key");
                    let value = cx.debug_bounds(value).expect("painted value");
                    let inset = 10. * scale;
                    let available = width - 2. * inset;
                    assert!(
                        (label.size.width - px((desired * scale).min(available * 0.45))).abs()
                            <= px(1.)
                    );
                    assert!((value.left() - label.right() - px(inset)).abs() <= px(1.));
                    assert!(value.size.width > px(0.) && value.right() <= px(width - inset + 1.));
                }
            }
        }
    }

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
