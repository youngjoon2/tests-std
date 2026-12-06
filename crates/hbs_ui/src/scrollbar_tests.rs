// Headless GPUI API patterns adapted from https://github.com/zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{app/test_context.rs,window.rs} (Apache-2.0). See ../NOTICE.md.
// Expected geometry is calculated here from T071 decisions 2, 4, 5, not from
// the product's geometry helper. No native windows, OS input, or sleeps.
#![allow(
    clippy::expect_used,
    reason = "test setup and assertions fail loudly on purpose, with the expectation as the message"
)]

use super::*;
use crate::{
    Button, FocusRegion, UiAppearance, focus_handle, focus_scope, list::VirtualList,
    metrics::FontSize, theme::ThemeMode,
};
use gpui::{
    Context, Entity, FocusHandle, Focusable, InputEvent, KeyDownEvent, Keystroke, Modifiers,
    Render, ScrollDelta, ScrollEvent, TestAppContext, TouchPhase, VisualTestContext, Window, div,
};
use std::time::Instant;

struct Host {
    appearance: Entity<UiAppearance>,
    list: Option<Entity<VirtualList>>,
    scroll: ScrollHandle,
    bars: [Scrollbar; 2],
    content: gpui::Size<Pixels>,
    focus: FocusHandle,
    other_focus: FocusHandle,
    root_focus: FocusHandle,
    region: Option<FocusRegion>,
}

impl Host {
    fn new(count: Option<usize>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // The hand-calculated scroll offsets below use 32-DIP rows in a 240-DIP viewport.
        let appearance = cx.new(|cx| {
            UiAppearance::new(
                ThemeMode::Dark,
                FontSize::new(16).expect("fixture UI font"),
                FontSize::CONTENT_DEFAULT,
                window,
                cx,
            )
        });
        cx.observe(&appearance, |_, _, cx| cx.notify()).detach();
        let list = count.map(|count| {
            cx.new(|cx| {
                let mut list = VirtualList::new(
                    count,
                    "Empty",
                    appearance.clone(),
                    1,
                    |index, _, _, _| div().child(format!("Row {index:05}")).into_any_element(),
                    cx,
                );
                list.set_scrollbar(true, cx);
                list
            })
        });
        let focus = match &list {
            Some(list) => list.read(cx).focus_handle(cx),
            None => focus_handle(1, cx),
        };
        window.focus(&focus, cx);
        let scroll = ScrollHandle::new();
        Self {
            appearance,
            list,
            bars: [
                Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
                Scrollbar::new(ScrollAxis::Horizontal, scroll.clone()),
            ],
            scroll,
            content: size(px(1000.), px(1200.)),
            focus,
            other_focus: focus_handle(2, cx),
            root_focus: cx.focus_handle(),
            region: None,
        }
    }
}

impl Render for Host {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let body = if let Some(list) = &self.list {
            div().size_full().child(list.clone())
        } else {
            div()
                .relative()
                .size_full()
                .child(
                    div()
                        .id("area")
                        .size_full()
                        .track_focus(&self.focus)
                        .overflow_scroll()
                        .track_scroll(&self.scroll)
                        .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                            // A caller's existing keys; the bar installs no key listener.
                            let mut offset = this.scroll.offset();
                            match event.keystroke.key.as_str() {
                                "down" => offset.y -= px(32.),
                                "right" => offset.x -= px(32.),
                                "pagedown" => offset.y -= this.scroll.bounds().size.height,
                                "end" => offset = -this.scroll.max_offset(),
                                "home" => offset = point(px(0.), px(0.)),
                                _ => return,
                            }
                            this.scroll.set_offset(offset);
                            window.refresh();
                            cx.stop_propagation();
                        }))
                        .child(
                            div()
                                .w(self.content.width)
                                .h(self.content.height)
                                .flex_shrink_0(),
                        ),
                )
                .child(self.bars[0].element(style))
                .child(self.bars[1].element(style))
        };
        if let Some(region) = &self.region {
            focus_scope("scope", &self.root_focus, style)
                .size_full()
                .child(
                    region
                        .element(
                            "region",
                            style,
                            div()
                                .size_full()
                                .flex()
                                .flex_col()
                                .child(div().flex_1().min_h_0().child(body))
                                .child(Button::new(
                                    "other",
                                    "Other",
                                    &self.other_focus,
                                    self.appearance.clone(),
                                )),
                        )
                        .size_full(),
                )
                .into_any_element()
        } else {
            body.into_any_element()
        }
    }
}

fn host(count: Option<usize>, cx: &mut TestAppContext) -> (Entity<Host>, &mut VisualTestContext) {
    let (host, cx) = cx.add_window_view(|window, cx| Host::new(count, window, cx));
    // The list's two 1-DIP borders leave an independently known 400 x 240 area.
    cx.simulate_resize(size(px(402.), px(242.)));
    cx.run_until_parked();
    (host, cx)
}

fn list(host: &Entity<Host>, cx: &VisualTestContext) -> Entity<VirtualList> {
    host.read_with(cx, |host, _| host.list.clone().expect("list host"))
}

fn frame(host: &Entity<Host>, axis: ScrollAxis, cx: &VisualTestContext) -> Option<ScrollbarFrame> {
    host.read_with(cx, |host, cx| {
        if let Some(list) = &host.list {
            list.read(cx).scrollbar_frame()
        } else {
            host.bars[if axis == ScrollAxis::Vertical { 0 } else { 1 }].frame()
        }
    })
}

fn vertical(host: &Entity<Host>, cx: &VisualTestContext) -> ScrollbarFrame {
    frame(host, ScrollAxis::Vertical, cx).expect("overflow must paint a bar")
}

fn near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= 0.15,
        "actual {actual}, expected {expected}"
    );
}

fn assert_geometry(
    frame: ScrollbarFrame,
    axis: ScrollAxis,
    viewport: f32,
    content: f32,
    offset: f32,
    rem: f32,
) {
    // T071 #3, #5, #9: manually specified formula and input dimensions.
    let thumb = (viewport * viewport / content).max(2. * rem).min(viewport);
    near(frame.viewport, viewport);
    near(frame.content, content);
    near(frame.offset, offset);
    near(axis.length(frame.track), viewport);
    near(axis.length(frame.thumb), thumb);
    near(
        axis.coordinate(frame.thumb.origin) - axis.coordinate(frame.track.origin),
        offset / (content - viewport) * (viewport - thumb),
    );
    let cross = if axis == ScrollAxis::Vertical {
        ScrollAxis::Horizontal
    } else {
        ScrollAxis::Vertical
    };
    // The target and the thumb are the kit's spacing steps (review L22): 12 and 8 DIP at UI 14,
    // the thumb centred in the target, clear of the edge.
    let hit = (12. * rem / 14.).round();
    let thickness = (8. * rem / 14.).round();
    near(cross.length(frame.track), hit);
    near(cross.length(frame.thumb_hit), hit);
    near(cross.length(frame.thumb), thickness);
    near(
        cross.coordinate(frame.thumb.origin) - cross.coordinate(frame.track.origin),
        (hit - thickness) / 2.,
    );
    assert_eq!(frame.border_width, px(1.));
}

fn draw_once(cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });
}

fn event_once(cx: &mut VisualTestContext, event: impl InputEvent) {
    cx.update(|window, cx| {
        window.dispatch_event(event.to_platform_input(), cx);
    });
    // Flush the event's notifications, then submit exactly one frame.
    draw_once(cx);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    event_once(
        cx,
        KeyDownEvent {
            keystroke: Keystroke::parse(key).expect("test key"),
            is_held: false,
            prefer_character_input: false,
        },
    );
}

fn wheel(cx: &mut VisualTestContext, position: Point<Pixels>, x: f32, y: f32) {
    event_once(
        cx,
        ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(x), px(y))),
            modifiers: Modifiers::default(),
            touch_phase: TouchPhase::Moved,
            source: gpui::ScrollSource::default(),
        },
    );
}

fn mouse(cx: &mut VisualTestContext, kind: &str, position: Point<Pixels>) {
    match kind {
        "down" => event_once(
            cx,
            MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            },
        ),
        "up" => event_once(
            cx,
            MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            },
        ),
        _ => event_once(
            cx,
            MouseMoveEvent {
                position,
                pressed_button: if kind == "drag" {
                    Some(MouseButton::Left)
                } else {
                    None
                },
                modifiers: Modifiers::default(),
            },
        ),
    }
}

#[gpui::test]
fn list_sizes_start_middle_end_and_default_layout(cx: &mut TestAppContext) {
    for count in [1, 100, 50_000] {
        let (host, cx) = host(Some(count), cx);
        cx.simulate_resize(size(px(402.), px(802.)));
        cx.run_until_parked();
        let list = list(&host, cx);
        for index in [0, count / 2, count - 1] {
            list.update(cx, |list, cx| list.select(index, cx).expect("real index"));
            draw_once(cx);
            if count == 1 {
                assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
            } else {
                let offset = ((index + 1) as f32 * 32. - 800.).max(0.);
                assert_geometry(
                    vertical(&host, cx),
                    ScrollAxis::Vertical,
                    800.,
                    count as f32 * 32.,
                    offset,
                    16.,
                );
            }
        }
        let enabled = list.read_with(cx, |list, _| list.frame().painted[0].1.size.width);
        list.update(cx, |list, cx| list.set_scrollbar(false, cx));
        draw_once(cx);
        assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
        let disabled = list.read_with(cx, |list, _| list.frame().painted[0].1.size.width);
        assert_eq!(
            enabled, disabled,
            "decision 5: overlay does not narrow rows"
        );
        assert_eq!(disabled, px(400.));
    }
}

#[gpui::test]
fn list_without_scrollbar_ignores_page_keys(cx: &mut TestAppContext) {
    let (host, cx) = host(Some(100), cx);
    let list = list(&host, cx);
    list.update(cx, |list, cx| {
        list.set_scrollbar(false, cx);
        list.select(50, cx).expect("middle row");
    });
    draw_once(cx);
    assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
    let before = list.read_with(cx, |list, _| list.frame());
    // T103 decision 9 / T071 F1: start away from either end so both page
    // directions would move the selection if the scrollbar guard were lost.
    // Fixed-height row indices and their painted origins determine the offset
    // without adding a product accessor or enabling the scrollbar to read it.
    let (first_index, first_bounds) = before.painted[0];
    let offset = first_index as f32 * 32. - f32::from(first_bounds.top());
    for page_key in ["pageup", "pagedown"] {
        key(cx, page_key);
        list.read_with(cx, |list, _| {
            assert_eq!(list.selected(), Some(50), "{page_key} changed selection");
            let after = list.frame();
            let (index, bounds) = after.painted[0];
            near(index as f32 * 32. - f32::from(bounds.top()), offset);
            assert_eq!(after.viewport, before.viewport);
            assert_eq!(
                after.painted, before.painted,
                "{page_key} changed row positions"
            );
        });
    }
}

#[gpui::test]
fn list_changes_are_reflected_in_exactly_one_draw(cx: &mut TestAppContext) {
    let (host, cx) = host(Some(100), cx);
    let list = list(&host, cx);
    list.update(cx, |list, cx| list.select(6, cx).expect("real row"));
    draw_once(cx);
    key(cx, "down"); // row 7 bottom = 256; viewport = 240 => 16.
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        3200.,
        16.,
        16.,
    );
    key(cx, "pagedown"); // floor(240/32)=7 rows; row 14 bottom = 480.
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        3200.,
        240.,
        16.,
    );
    key(cx, "end");
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        3200.,
        2960.,
        16.,
    );
    key(cx, "home");
    let track = vertical(&host, cx).track;
    // Both the content and the overlay route wheel to the very same handle.
    wheel(cx, point(px(20.), px(100.)), 0., -60.);
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        3200.,
        60.,
        16.,
    );
    wheel(cx, track.center(), 0., -60.);
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        3200.,
        120.,
        16.,
    );
    list.update(cx, |list, cx| list.select(50, cx).expect("real row"));
    draw_once(cx);
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        3200.,
        1392.,
        16.,
    );
    list.update(cx, |list, cx| list.set_count(20, cx));
    draw_once(cx);
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        640.,
        400.,
        16.,
    );
    list.update(cx, |list, cx| list.select(19, cx).expect("real row"));
    let appearance = host.read_with(cx, |host, _| host.appearance.clone());
    for font in [12, 16, 24] {
        appearance.update(cx, |appearance, cx| {
            appearance.set_fonts(
                FontSize::new(font).expect("font"),
                FontSize::CONTENT_DEFAULT,
                cx,
            )
        });
        // Deliver the appearance notification before the sole layout/paint.
        draw_once(cx);
        assert_geometry(
            vertical(&host, cx),
            ScrollAxis::Vertical,
            240.,
            20. * font as f32 * 2.,
            20. * font as f32 * 2. - 240.,
            font as f32,
        );
    }
}

#[gpui::test]
fn regular_axes_follow_offset_keys_wheel_content_and_fonts(cx: &mut TestAppContext) {
    let (host, cx) = host(None, cx);
    cx.simulate_resize(size(px(400.), px(240.)));
    cx.run_until_parked();
    for (axis, viewport, content) in [
        (ScrollAxis::Vertical, 240., 1200.),
        (ScrollAxis::Horizontal, 400., 1000.),
    ] {
        for fraction in [0., 0.5, 1.] {
            host.update(cx, |host, cx| {
                host.scroll
                    .set_offset(point(px(-600. * fraction), px(-960. * fraction)));
                cx.notify();
            });
            draw_once(cx);
            assert_geometry(
                frame(&host, axis, cx).expect("bar"),
                axis,
                viewport,
                content,
                fraction * (content - viewport),
                16.,
            );
        }
    }
    host.update(cx, |host, cx| {
        host.scroll.scroll_to_item(0);
        cx.notify();
    });
    draw_once(cx);
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        1200.,
        0.,
        16.,
    );
    assert_geometry(
        frame(&host, ScrollAxis::Horizontal, cx).expect("bar"),
        ScrollAxis::Horizontal,
        400.,
        1000.,
        0.,
        16.,
    );
    key(cx, "down");
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        1200.,
        32.,
        16.,
    );
    key(cx, "pagedown");
    assert_geometry(
        vertical(&host, cx),
        ScrollAxis::Vertical,
        240.,
        1200.,
        272.,
        16.,
    );
    key(cx, "right");
    assert_geometry(
        frame(&host, ScrollAxis::Horizontal, cx).expect("bar"),
        ScrollAxis::Horizontal,
        400.,
        1000.,
        32.,
        16.,
    );
    for (axis, x, y) in [
        (ScrollAxis::Vertical, 0., -50.),
        (ScrollAxis::Horizontal, -50., 0.),
    ] {
        let bar = frame(&host, axis, cx).expect("bar");
        wheel(cx, bar.thumb_hit.center(), x, y);
        assert_geometry(
            frame(&host, axis, cx).expect("bar"),
            axis,
            bar.viewport,
            bar.content,
            bar.offset + 50.,
            16.,
        );
    }
    key(cx, "end");
    host.update(cx, |host, cx| {
        host.content = size(px(800.), px(600.));
        cx.notify();
    });
    draw_once(cx);
    let appearance = host.read_with(cx, |host, _| host.appearance.clone());
    for font in [12, 16, 24] {
        appearance.update(cx, |appearance, cx| {
            appearance.set_fonts(
                FontSize::new(font).expect("font"),
                FontSize::CONTENT_DEFAULT,
                cx,
            )
        });
        draw_once(cx);
        assert_geometry(
            vertical(&host, cx),
            ScrollAxis::Vertical,
            240.,
            600.,
            360.,
            font as f32,
        );
        assert_geometry(
            frame(&host, ScrollAxis::Horizontal, cx).expect("bar"),
            ScrollAxis::Horizontal,
            400.,
            800.,
            400.,
            font as f32,
        );
    }
}

#[gpui::test]
fn drag_outside_track_clamps_releases_and_preserves_selection_focus(cx: &mut TestAppContext) {
    for source in [Some(50_000), None] {
        let (host, cx) = host(source, cx);
        let axes: &[ScrollAxis] = if source.is_some() {
            &[ScrollAxis::Vertical]
        } else {
            &[ScrollAxis::Vertical, ScrollAxis::Horizontal]
        };
        for &axis in axes {
            let before = frame(&host, axis, cx).expect("bar");
            let origin = before.thumb_hit.center();
            mouse(cx, "down", origin);
            let outside = if axis == ScrollAxis::Vertical {
                origin + point(px(-100.), px(20.))
            } else {
                origin + point(px(20.), px(-100.))
            };
            mouse(cx, "drag", outside);
            let travel = before.viewport - axis.length(before.thumb);
            near(
                frame(&host, axis, cx).expect("bar").offset,
                20. * (before.content - before.viewport) / travel,
            );
            host.read_with(cx, |host, cx| {
                if let Some(list) = &host.list {
                    assert_eq!(list.read(cx).selected(), None);
                }
            });
            assert!(cx.update(|window, cx| host.read(cx).focus.is_focused(window)));
            let beyond = if axis == ScrollAxis::Vertical {
                origin + point(px(-100.), px(1000.))
            } else {
                origin + point(px(1000.), px(-100.))
            };
            mouse(cx, "drag", beyond);
            near(
                frame(&host, axis, cx).expect("bar").offset,
                before.content - before.viewport,
            );
            let earlier = if axis == ScrollAxis::Vertical {
                origin - point(px(100.), px(1000.))
            } else {
                origin - point(px(1000.), px(100.))
            };
            mouse(cx, "up", earlier); // release itself applies the final movement.
            near(frame(&host, axis, cx).expect("bar").offset, 0.);
            assert!(!frame(&host, axis, cx).expect("bar").dragging);
            mouse(cx, "drag", beyond);
            near(frame(&host, axis, cx).expect("bar").offset, 0.);
        }
    }
}

#[gpui::test]
fn track_pages_once_in_each_direction_and_clamps(cx: &mut TestAppContext) {
    for source in [Some(100), None] {
        let (host, cx) = host(source, cx);
        let axes: &[ScrollAxis] = if source.is_some() {
            &[ScrollAxis::Vertical]
        } else {
            &[ScrollAxis::Vertical, ScrollAxis::Horizontal]
        };
        for &axis in axes {
            if source.is_none() {
                // Exercise the last half DIP of each track independently. With
                // both axes present their corner belongs to the later overlay.
                host.update(cx, |host, cx| {
                    host.content = match axis {
                        ScrollAxis::Vertical => size(px(402.), px(1200.)),
                        ScrollAxis::Horizontal => size(px(1000.), px(242.)),
                    };
                    host.scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                });
                draw_once(cx);
            }
            let start = frame(&host, axis, cx).expect("bar");
            let after = if axis == ScrollAxis::Vertical {
                point(start.track.center().x, start.track.bottom() - px(12.))
            } else {
                point(start.track.right() - px(12.), start.track.center().y)
            };
            mouse(cx, "down", after);
            near(frame(&host, axis, cx).expect("bar").offset, start.viewport);
            mouse(cx, "drag", after);
            draw_once(cx);
            near(frame(&host, axis, cx).expect("bar").offset, start.viewport);
            mouse(cx, "up", after);
            let before = if axis == ScrollAxis::Vertical {
                point(start.track.center().x, start.track.top() + px(1.))
            } else {
                point(start.track.left() + px(1.), start.track.center().y)
            };
            mouse(cx, "down", before);
            mouse(cx, "up", before);
            near(frame(&host, axis, cx).expect("bar").offset, 0.);
            // Approach an end with less than one page remaining, then page.
            key(cx, "end");
            wheel(
                cx,
                start.track.center(),
                if axis == ScrollAxis::Horizontal {
                    20.
                } else {
                    0.
                },
                if axis == ScrollAxis::Vertical {
                    20.
                } else {
                    0.
                },
            );
            let end = frame(&host, axis, cx).expect("bar");
            let after = if axis == ScrollAxis::Vertical {
                point(end.track.center().x, end.track.bottom() - px(0.5))
            } else {
                point(end.track.right() - px(0.5), end.track.center().y)
            };
            mouse(cx, "down", after);
            mouse(cx, "up", after);
            near(
                frame(&host, axis, cx).expect("bar").offset,
                end.content - end.viewport,
            );
            key(cx, "home");
            wheel(
                cx,
                start.track.center(),
                if axis == ScrollAxis::Horizontal {
                    -20.
                } else {
                    0.
                },
                if axis == ScrollAxis::Vertical {
                    -20.
                } else {
                    0.
                },
            );
            mouse(cx, "down", before);
            mouse(cx, "up", before);
            near(frame(&host, axis, cx).expect("bar").offset, 0.);
        }
    }
}

#[gpui::test]
fn focus_region_has_no_scrollbar_tab_stop(cx: &mut TestAppContext) {
    let (host, cx) = host(Some(100), cx);
    host.update(cx, |host, cx| {
        host.region = Some(FocusRegion::new(0, cx));
        cx.notify();
    });
    draw_once(cx);
    let origin = vertical(&host, cx).thumb_hit.center();
    mouse(cx, "down", origin);
    mouse(cx, "up", origin);
    assert!(cx.update(|window, cx| host.read(cx).focus.is_focused(window)));
    key(cx, "tab");
    assert!(cx.update(|window, cx| host.read(cx).other_focus.is_focused(window)));
    let origin = vertical(&host, cx).thumb_hit.center();
    mouse(cx, "down", origin);
    mouse(cx, "drag", origin + point(px(-100.), px(5.)));
    mouse(cx, "up", origin + point(px(-100.), px(5.)));
    assert!(
        cx.update(|window, cx| host.read(cx).other_focus.is_focused(window)),
        "clicking the bar must not focus even its own list"
    );
    key(cx, "tab");
    assert!(cx.update(|window, cx| host.read(cx).focus.is_focused(window)));
    key(cx, "shift-tab");
    assert!(cx.update(|window, cx| host.read(cx).other_focus.is_focused(window)));
}

#[gpui::test]
fn paint_tokens_and_minimum_thumb_scale_in_both_themes(cx: &mut TestAppContext) {
    let (host, cx) = host(Some(50_000), cx);
    let appearance = host.read_with(cx, |host, _| host.appearance.clone());
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        for font in [12, 16, 24] {
            appearance.update(cx, |appearance, cx| {
                appearance.set_mode(mode, cx);
                appearance.set_fonts(
                    FontSize::new(font).expect("font"),
                    FontSize::CONTENT_DEFAULT,
                    cx,
                );
            });
            mouse(cx, "hover", point(px(20.), px(20.)));
            let frame = vertical(&host, cx);
            assert_geometry(
                frame,
                ScrollAxis::Vertical,
                240.,
                50_000. * font as f32 * 2.,
                0.,
                font as f32,
            );
            let theme = appearance.read_with(cx, |appearance, _| appearance.snapshot().theme);
            assert_eq!(frame.thumb_token, Token::ScrollbarThumbBackground);
            assert_eq!(
                frame.thumb_background,
                theme.color(Token::ScrollbarThumbBackground)
            );
            assert!(
                frame.thumb_background.a < 1.,
                "decision 5: translucent thumb"
            );
            assert_eq!(frame.thumb_border, theme.color(Token::ScrollbarThumbBorder));
            assert_eq!(
                frame.track_background,
                theme.color(Token::ScrollbarTrackBackground)
            );
            assert_eq!(frame.track_border, theme.color(Token::ScrollbarTrackBorder));
            let origin = frame.thumb_hit.center();
            mouse(cx, "hover", origin);
            assert_eq!(
                vertical(&host, cx).thumb_token,
                Token::ScrollbarThumbHoverBackground
            );
            assert_eq!(
                vertical(&host, cx).thumb_background,
                theme.color(Token::ScrollbarThumbHoverBackground)
            );
            mouse(cx, "down", origin);
            mouse(cx, "drag", origin - point(px(100.), px(0.)));
            let dragging = vertical(&host, cx);
            assert!(dragging.dragging);
            assert_eq!(dragging.thumb_token, Token::ScrollbarThumbHoverBackground);
            assert_eq!(
                dragging.thumb_background,
                theme.color(Token::ScrollbarThumbHoverBackground)
            );
            mouse(cx, "up", origin - point(px(100.), px(0.)));
        }
    }
}

#[gpui::test]
fn empty_zero_viewport_and_content_disappearing_during_drag(cx: &mut TestAppContext) {
    for count in [0, 1] {
        let (host, cx) = host(Some(count), cx);
        assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
    }
    let (host, cx) = host(Some(100), cx);
    let list = list(&host, cx);
    let origin = vertical(&host, cx).thumb_hit.center();
    mouse(cx, "down", origin);
    list.update(cx, |list, cx| list.set_count(0, cx));
    draw_once(cx);
    mouse(cx, "drag", origin + point(px(0.), px(100.)));
    mouse(cx, "up", origin);
    assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
    list.update(cx, |list, cx| list.set_count(100, cx));
    draw_once(cx);
    assert!(!vertical(&host, cx).dragging);
    cx.simulate_resize(size(px(402.), px(2.)));
    cx.run_until_parked();
    assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
}

#[gpui::test]
fn regular_empty_and_zero_viewport_clear_drag(cx: &mut TestAppContext) {
    let (host, cx) = host(None, cx);
    let origin = vertical(&host, cx).thumb_hit.center();
    mouse(cx, "down", origin);
    host.update(cx, |host, cx| {
        host.content = size(px(10.), px(10.));
        cx.notify();
    });
    draw_once(cx);
    mouse(cx, "drag", origin + point(px(0.), px(100.)));
    mouse(cx, "up", origin);
    assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
    assert!(frame(&host, ScrollAxis::Horizontal, cx).is_none());
    host.update(cx, |host, cx| {
        host.content = size(px(1000.), px(1200.));
        cx.notify();
    });
    cx.simulate_resize(size(px(0.), px(0.)));
    cx.run_until_parked();
    assert!(frame(&host, ScrollAxis::Vertical, cx).is_none());
    assert!(frame(&host, ScrollAxis::Horizontal, cx).is_none());
}

#[gpui::test]
fn fifty_thousand_row_drag_has_bounded_work_and_reports_frame_cpu(cx: &mut TestAppContext) {
    let (host, cx) = host(Some(50_000), cx);
    let list = list(&host, cx);
    let first = vertical(&host, cx);
    let origin = first.thumb_hit.center();
    mouse(cx, "down", origin);
    let mut samples = Vec::with_capacity(120);
    let mut max_constructed = 0;
    for step in 1..=120 {
        let position = origin + point(px(0.), px(208. * step as f32 / 120.));
        // CPU wall duration of exactly one forced frame, excluding event dispatch.
        let elapsed = cx.update(|window, cx| {
            window.dispatch_event(
                MouseMoveEvent {
                    position,
                    pressed_button: Some(MouseButton::Left),
                    modifiers: Modifiers::default(),
                }
                .to_platform_input(),
                cx,
            );
            let start = Instant::now();
            window.draw(cx).clear(cx);
            start.elapsed().as_secs_f64() * 1000.
        });
        samples.push(elapsed);
        let painted = list.read_with(cx, |list, _| list.frame());
        // T071 decision 7, PF-1/2: ceil(240/32)=8 plus at most 4 measurements.
        assert!(
            painted.constructed > 0 && painted.constructed <= 12,
            "{}",
            painted.constructed
        );
        assert!(painted.constructed <= painted.painted.len() + 4);
        max_constructed = max_constructed.max(painted.constructed);
    }
    near(vertical(&host, cx).offset, 1_600_000. - 240.);
    assert!(list.read_with(cx, |list, _| {
        list.frame()
            .painted
            .iter()
            .any(|(index, _)| *index == 49_999)
    }));
    mouse(cx, "up", origin + point(px(0.), px(208.)));
    samples.sort_by(f64::total_cmp);
    println!(
        "T071 headless debug frame CPU: samples={}, median_ms={:.4}, max_ms={:.4}, max_rows={}",
        samples.len(),
        (samples[59] + samples[60]) / 2.,
        samples[119],
        max_constructed
    );
}
