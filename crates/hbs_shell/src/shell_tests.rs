// Headless GPUI fixture APIs: Apache-2.0 sources listed in ../NOTICE.md.
#![allow(clippy::unwrap_used, clippy::expect_used)] // Assertions deliberately fail the test.
use super::status::Slot;
use super::*;
use crate::{Panel, StatusItem};
use gpui::{
    App, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, size, solid_background,
};
use hbs_ui::metrics::FontSize;
use hbs_ui::tabs::TabSelected;
use hbs_ui::theme::ThemeMode;
use std::cell::Cell;

struct FakePanel {
    appearance: Entity<UiAppearance>,
    focus: [FocusHandle; 2],
}
impl Render for FakePanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(Button::new(
                "one",
                "첫째",
                &self.focus[0],
                self.appearance.clone(),
            ))
            .child(Button::new(
                "two",
                "둘째",
                &self.focus[1],
                self.appearance.clone(),
            ))
    }
}
fn fake(appearance: Entity<UiAppearance>, cx: &mut App) -> Entity<FakePanel> {
    cx.new(|cx| FakePanel {
        appearance,
        focus: [focus_handle(1, cx), focus_handle(2, cx)],
    })
}
struct FakeStatus {
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
}
impl Render for FakeStatus {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Button::new(
            "status-button",
            "상태 항목",
            &self.focus,
            self.appearance.clone(),
        )
    }
}
struct Fixture {
    view: Entity<Shell>,
    cx: VisualTestContext,
    activated: Rc<Cell<usize>>,
}
impl Fixture {
    fn new(cx: &mut TestAppContext, with_panels: bool, saved: Option<LayoutState>) -> Self {
        cx.update(|cx| {
            crate::keymap::bind_test_keys(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let activated = Rc::new(Cell::new(0));
        let count = activated.clone();
        let prepared = PreparedLayout::prepare(saved, &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
        let handle = cx.open_window(size(px(1280.), px(800.)), move |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut registry = Registry::default();
            if with_panels {
                for region in Region::ALL {
                    for i in 0..if region == Region::Center {
                        12
                    } else if region == Region::Bottom {
                        2
                    } else {
                        1
                    } {
                        let a = appearance.clone();
                        registry
                            .add_panel(Panel::new(
                                format!("p{}-{i}", region.index()),
                                format!("이름 {i} 한글 English 긴 이름"),
                                region,
                                move |_, cx| fake(a, cx),
                            ))
                            .unwrap();
                    }
                }
                let a = appearance.clone();
                registry
                    .add_status(StatusItem::new("status-a", move |_, cx| {
                        cx.new(|cx| FakeStatus {
                            appearance: a,
                            focus: focus_handle(0, cx),
                        })
                    }))
                    .unwrap();
            }
            registry
                .add_menu("항목 하나", move |_, _| count.set(count.get() + 1))
                .unwrap();
            Shell::new(registry, appearance, prepared, window, cx)
        });
        let view = handle.root(cx).unwrap();
        let mut this = Self {
            view,
            cx: VisualTestContext::from_window(handle.into(), cx),
            activated,
        };
        // TestPlatform starts inactive. Focus notifications deliberately omit
        // inactive paths, so activate only this fake window before sending keys.
        this.cx.update(|w, _| w.activate_window());
        this.draw();
        this.draw();
        this
    }
    fn draw(&mut self) {
        self.cx.update(|w, cx| w.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }
    fn key(&mut self, key: &str) {
        self.cx.simulate_keystrokes(key);
        self.draw();
    }
    fn frame(&self) -> ShellFrame {
        self.view.read_with(&self.cx, |s, _| s.frame())
    }
    fn state(&self) -> LayoutState {
        self.view.read_with(&self.cx, |s, _| s.state())
    }
    fn focus_region(&mut self, r: Region) {
        self.cx.update(|w, cx| {
            let f = self.view.read(cx).regions[r.index()].focus_handle();
            w.focus(&f, cx);
        });
        self.draw();
    }
}

#[gpui::test]
fn panel_headers_and_status_switches_keep_their_mock_spacing_at_each_zoom(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    // The left and bottom panels must both be visible even at UI 24.
    f.cx.simulate_resize(size(px(1800.), px(1100.)));
    for font in [12, 14, 18, 24] {
        f.cx.update(|_, cx| {
            let appearance = f.view.read(cx).appearance.clone();
            appearance.update(cx, |a, cx| {
                a.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx)
            });
        });
        f.draw();
        let rem = font as f32;
        let near = |actual: Pixels, expected: f32| {
            assert!(
                (actual - px(expected * rem / 14.)).abs() <= px(1.),
                "{font}: {actual:?}, expected {expected} at UI 14"
            );
        };
        let header = f.cx.debug_bounds("shell-dock-header-p0-0").unwrap();
        let title = f.cx.debug_bounds("shell-panel-title-p0-0").unwrap();
        let subtitle = f.cx.debug_bounds("shell-panel-subtitle-p0-0").unwrap();
        // The title on the start line, the subtitle a tight step after it (review L2).
        near(title.left() - header.left(), 12.);
        near(subtitle.left() - title.right(), 4.);
        let bottom = f.cx.debug_bounds("shell-dock-button-p3-0").unwrap();
        let next = f.cx.debug_bounds("shell-dock-button-p3-1").unwrap();
        let right = f.cx.debug_bounds("shell-dock-button-p2-0").unwrap();
        // Two adjacent bottom switches touch with the hair step; the bottom and the right
        // groups part with a group gap and its divider (review L19).
        near(next.left() - bottom.right(), 2.);
        near(right.left() - next.right(), 11.);
        let control = px((24. * rem / 14.).round());
        let icon_width = px((12. * rem / 14.).round());
        assert_eq!(
            bottom.size.width, control,
            "{font}: a switch is a control wide"
        );
        assert!(icon_width < control);
    }
}

#[gpui::test]
fn zoomed_toolbar_keeps_the_status_and_more_inside_its_own_dock(cx: &mut TestAppContext) {
    /// The panel's tools: the actions, a command that counts its activations (C-F16 of the
    /// independent review of FU3), and the status.
    struct Tools(Entity<UiAppearance>, std::rc::Rc<Cell<usize>>);
    impl Render for Tools {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            // The kit's header row, the state first and the actions after it (review L11).
            let style = self.0.read(cx).snapshot();
            let metrics = style.metrics;
            let activated = self.1.clone();
            style
                .header_tools()
                .child(
                    div()
                        .debug_selector(|| "test-run-status".into())
                        .flex_none()
                        .w(px(metrics.rem_pixels(17.)))
                        .child("Paused · Breakpoint · line 25"),
                )
                .child(
                    div()
                        .id("test-run-actions")
                        .debug_selector(|| "test-run-actions".into())
                        .flex_none()
                        .h(px(metrics.button_height()))
                        .w(px(metrics.rem_pixels(23.)))
                        .on_click(move |_, _, _| activated.set(activated.get() + 1))
                        .child("Continue / Stop"),
                )
        }
    }
    struct Subtitle;
    impl Render for Subtitle {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().child("tests/boot.hbt")
        }
    }
    // The assembly's Studio layout at UI 14 is 270 DIP left and 290 DIP right.
    let mut studio = LayoutState::default();
    studio.regions[Region::Left.index()].preferred = PreferredSize::WidthRem(270. / 14.);
    studio.regions[Region::Right.index()].preferred = PreferredSize::WidthRem(290. / 14.);
    let mut f = Fixture::new(cx, true, Some(studio));
    f.cx.simulate_resize(size(px(1400.), px(860.)));
    let activated = std::rc::Rc::new(Cell::new(0));
    f.cx.update(|window, cx| {
        f.view.update(cx, |s, cx| {
            let appearance = s.appearance.clone();
            let counter = activated.clone();
            let tools = cx.new(|_| Tools(appearance, counter));
            s.panels[Region::Bottom.index()][0].header = Some(
                crate::PanelHeader::default()
                    .subtitle(cx.new(|_| Subtitle))
                    .tools(tools),
            );
            s.activate_panel("p3-0", false, window, cx).unwrap();
            s.set_open(Region::Right, true, window, cx);
        })
    });
    for font in [12, 18] {
        f.cx.update(|_, cx| {
            let appearance = f.view.read(cx).appearance.clone();
            appearance.update(cx, |a, cx| {
                a.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx)
            });
        });
        f.draw();
        f.draw();
        let head = f.cx.debug_bounds("shell-dock-header-p3-0").unwrap();
        let tools = f.cx.debug_bounds("shell-panel-tools-p3-0").unwrap();
        let status = f.cx.debug_bounds("test-run-status").unwrap();
        let menu = f.cx.debug_bounds("shell-panel-menu-p3-0").unwrap();
        let next_dock = f.cx.debug_bounds("shell-dock-header-p2-0").unwrap();
        assert!(tools.left() >= head.left() && tools.right() <= menu.left());
        assert!(menu.right() <= head.right() && head.right() <= next_dock.left());
        assert!(
            status.left() >= tools.left() && status.right() <= tools.right() + px(1.),
            "UI {font}: status {status:?} in tools {tools:?}"
        );
        let [title_width, subtitle_width] = ["shell-panel-title-p3-0", "shell-panel-subtitle-p3-0"]
            .map(|selector| f.cx.debug_bounds(selector).map_or(px(0.), |b| b.size.width));
        let near = |actual: Pixels, expected: Pixels| {
            assert!(
                (actual - expected).abs() <= px(1.),
                "UI {font}: {actual:?}, expected {expected:?}"
            )
        };
        near(status.size.width, px(17. * font as f32));
        let actions = f.cx.debug_bounds("test-run-actions").unwrap();
        // No scroll (review L11): a header has no bar, the state stays at its start, and an
        // action that does not fit leaves the header whole, on the hidden second line of the
        // row; the More menu holds it.
        near(status.left(), tools.left());
        if font == 12 {
            assert!(title_width > px(0.));
            assert!(subtitle_width > px(0.));
            assert!(actions.right() <= tools.right() + px(1.));
        } else {
            assert!(
                actions.top() >= tools.bottom() - px(1.),
                "UI {font}: {actions:?} is not wrapped out of {tools:?}"
            );
            let press = gpui::point(tools.left() + px(2.), tools.center().y);
            f.cx.simulate_click(press, Modifiers::none());
            f.draw();
            assert_eq!(activated.get(), 0, "UI {font}: a hidden action was pressed");
        }
        f.cx.simulate_click(menu.center(), Modifiers::none());
        f.draw();
        assert!(f.cx.debug_bounds("menu-popup").is_some());
        f.key("escape");
    }
}

#[gpui::test]
fn painted_geometry_title_activation_and_native_hit_areas(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    for font in [12, 16, 24] {
        f.cx.update(|w, cx| {
            let a = f.view.read(cx).appearance.clone();
            a.update(cx, |a, cx| {
                a.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx)
            });
            w.activate_window();
        });
        f.draw();
        f.draw();
        let frame = f.frame();
        let layout = f.view.read_with(&f.cx, |s, _| s.layout());
        // GPUI snaps each edge to a physical pixel; title and status heights can be fractional.
        for (actual, expected) in frame
            .regions
            .iter()
            .chain(&frame.splitters)
            .zip(layout.regions.iter().chain(&layout.splitters))
        {
            assert_eq!(actual.is_some(), expected.is_some());
            if let (Some(actual), Some(expected)) = (actual, expected) {
                for delta in [
                    actual.x - expected.x,
                    actual.y - expected.y,
                    actual.width - expected.width,
                    actual.height - expected.height,
                ] {
                    assert!(delta.abs() <= 1., "{actual:?} / {expected:?}, font {font}");
                }
            }
        }
        let drag = frame.title_drag.unwrap();
        let controls = frame.controls.map(Option::unwrap);
        for control in controls {
            assert!(drag.x + drag.width <= control.x);
        }
        assert!(controls[0].x + controls[0].width <= controls[1].x);
        assert!(controls[1].x + controls[1].width <= controls[2].x);
        assert_eq!(frame.title_token, Token::TitleBarBackground);
        f.cx.deactivate_window();
        f.draw();
        assert_eq!(f.frame().title_token, Token::TitleBarBackground);
        f.cx.update(|w, cx| {
            let style = f.view.read(cx).appearance.read(cx).snapshot();
            assert!(
                w.painted_quads().iter().any(|q| q.background
                    == solid_background(style.theme.color(Token::TitleBarBackground)))
            );
        });
    }
}

/// Catches a frame that does not record the theme its render drew with, or records another
/// one (`hbs_shell.md` 48.20 item 4, package S2-RF-G): the default mode on the test platform's
/// light window is the light theme, and each mode set afterwards is the theme of the next
/// render, the one the window's background was painted with.
#[gpui::test]
fn the_frame_records_the_theme_the_render_drew_with(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, false, None);
    let system =
        f.cx.update(|w, _| Theme::resolve(ThemeMode::System, w.appearance()));
    assert_eq!(system, Theme::Light, "the test platform's window is light");
    assert_eq!(f.frame().theme, Some(Theme::Dark));
    for (mode, theme) in [
        (ThemeMode::Dark, Theme::Dark),
        (ThemeMode::Light, Theme::Light),
        (ThemeMode::Dark, Theme::Dark),
    ] {
        f.cx.update(|_, cx| {
            let a = f.view.read(cx).appearance.clone();
            a.update(cx, |a, cx| a.set_mode(mode, cx));
        });
        f.draw();
        assert_eq!(f.frame().theme, Some(theme), "{mode:?}");
        f.cx.update(|w, _| {
            let background = solid_background(theme.color(Token::Background));
            assert!(
                w.painted_quads().iter().any(|q| q.background == background),
                "{mode:?}"
            );
        });
    }
}

/// Catches a frame that records no dimensions, records them before anything was drawn, or
/// records others than the render drew with (`hbs_shell.md` 55.7, package S3-GS): before the
/// first render there is no record, after it the appearance's default dimensions, and after a
/// change of the font sizes the next render's record has those sizes and the rem the window
/// laid out with.
#[gpui::test]
fn the_frame_records_the_dimensions_the_render_drew_with(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::keymap::bind_test_keys(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let prepared = PreparedLayout::prepare(None, &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
    // The window draws its root once it is built; the record is read before that.
    let unrendered = Rc::new(Cell::new(Some(UiMetrics::default())));
    let seen = unrendered.clone();
    let handle = cx.open_window(size(px(1280.), px(800.)), move |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let shell = Shell::new(Registry::default(), appearance, prepared, window, cx);
        seen.set(shell.frame().metrics);
        shell
    });
    assert_eq!(unrendered.get(), None);
    let view = handle.root(cx).unwrap();
    let mut f = Fixture {
        view,
        cx: VisualTestContext::from_window(handle.into(), cx),
        activated: Rc::new(Cell::new(0)),
    };
    f.cx.update(|w, _| w.activate_window());
    f.draw();
    assert_eq!(f.frame().metrics, Some(UiMetrics::default()));
    for (ui, content) in [(20, 18), (12, 24), (24, 12)] {
        let fonts = UiMetrics::new(FontSize::new(ui).unwrap(), FontSize::new(content).unwrap());
        f.cx.update(|_, cx| {
            let a = f.view.read(cx).appearance.clone();
            a.update(cx, |a, cx| {
                a.set_fonts(fonts.ui_font(), fonts.content_font(), cx)
            });
        });
        f.draw();
        let recorded = f.frame().metrics.unwrap();
        assert_eq!(recorded, fonts, "{ui} {content}");
        assert_eq!(recorded.rem_pixels(1.), ui as f32);
        assert_eq!(recorded.content_font_size(), content as f32);
        assert_eq!(
            f.cx.update(|w, _| w.rem_size()),
            px(recorded.rem_pixels(1.))
        );
    }
}

#[gpui::test]
fn tabs_registration_notifications_and_state_roundtrip(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    assert_eq!(f.state().regions[1].active_panel.as_deref(), Some("p1-0"));
    let notifications = Rc::new(RefCell::new(Vec::new()));
    let received = notifications.clone();
    let subscription = f.cx.update(|_, cx| {
        cx.subscribe(&f.view, move |_, e: &LayoutChanged, _| {
            received.borrow_mut().push(e.state.clone())
        })
    });
    let center = f.frame().regions[1].unwrap();
    // Page controls occupy 32 DIP. The second visible tab begins after one 160-DIP tab.
    f.cx.simulate_click(
        point(px(center.x + 32. + 160. + 20.), px(center.y + 16.)),
        Modifiers::none(),
    );
    f.draw();
    assert_eq!(f.frame().active_panels[1].as_deref(), Some("p1-1"));
    assert_eq!(f.state().regions[1].active_panel.as_deref(), Some("p1-1"));
    f.key("end");
    assert_eq!(f.frame().active_panels[1].as_deref(), Some("p1-11"));
    let button = f.cx.debug_bounds("shell-dock-button-p3-1").unwrap();
    f.cx.simulate_click(button.center(), Modifiers::none());
    f.draw();
    assert!(f.cx.debug_bounds("shell-dock-header-p3-0").is_none());
    assert!(f.cx.debug_bounds("shell-dock-header-p3-1").is_some());
    assert_eq!(f.frame().active_panels[3].as_deref(), Some("p3-1"));
    assert_eq!(notifications.borrow().last(), Some(&f.state()));
    let restored = Fixture::new(cx, true, Some(f.state()));
    assert_eq!(restored.state(), f.state());
    assert_eq!(restored.frame().active_panels, f.frame().active_panels);
    drop(subscription);
}

#[gpui::test]
fn separators_drag_preferences_and_reopen_without_losing_them(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, false, None);
    let step = px(f.frame().metrics.unwrap().rem_pixels(1.));
    for i in 0..4 {
        let before = f.state();
        let rect = f.frame().splitters[i].unwrap();
        let origin = point(px(rect.x + rect.width / 2.), px(rect.y + rect.height / 2.));
        let moved = if i < 2 {
            origin + point(step, px(0.))
        } else {
            origin + point(px(0.), step)
        };
        f.cx.simulate_mouse_down(origin, MouseButton::Left, Modifiers::none());
        f.cx.simulate_mouse_move(moved, MouseButton::Left, Modifiers::none());
        f.draw();
        // A second movement verifies that recomputing layout did not cancel dragging.
        let end = if i < 2 {
            moved + point(step, px(0.))
        } else {
            moved + point(px(0.), step)
        };
        f.cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        f.draw();
        let r = [
            Region::Left,
            Region::Right,
            Region::Bottom,
            Region::Auxiliary,
        ][i];
        let expected = before.regions[r.index()].preferred.value() + if i == 0 { 2. } else { -2. };
        assert_eq!(
            f.state().regions[r.index()].preferred.value(),
            expected,
            "split {i}"
        );
        f.cx.update(|w, cx| f.view.update(cx, |s, cx| s.set_open(r, false, w, cx)));
        f.draw();
        assert!(f.frame().regions[r.index()].is_none());
        f.cx.update(|w, cx| f.view.update(cx, |s, cx| s.set_open(r, true, w, cx)));
        f.draw();
        assert_eq!(f.state().regions[r.index()].preferred.value(), expected);
    }
}

#[gpui::test]
fn region_keys_recover_hidden_focus_and_reveal_status_items(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    f.focus_region(Region::Center);
    f.key("tab");
    for _ in 0..8 {
        f.key("tab");
        f.cx.update(|w, cx| {
            assert!(
                f.view.read(cx).regions[1]
                    .focus_handle()
                    .contains_focused(w, cx)
            )
        });
    }
    f.key("ctrl-alt-right");
    f.cx.update(|w, cx| assert!(f.view.read(cx).regions[2].focus_handle().is_focused(w)));
    let prefs = f.state().regions.clone();
    let narrow = f.frame().metrics.unwrap().rem_pixels(40.);
    f.cx.simulate_resize(size(px(narrow), px(800.)));
    f.draw();
    assert_eq!(f.state().normal_bounds.width, narrow);
    f.cx.update(|w, cx| assert!(f.view.read(cx).regions[1].focus_handle().is_focused(w)));
    assert_eq!(f.state().regions, prefs);
    f.cx.simulate_resize(size(px(400.), px(320.)));
    f.draw();
    f.cx.update(|w, cx| {
        let h = f.view.read(cx).status_focus.focus_handle();
        w.focus(&h, cx);
    });
    f.draw();
    f.cx.update(|_, cx| {
        f.view.update(cx, |s, cx| {
            s.set_context_choices(
                [
                    "DUT · a_long_example_profile.dut.toml".into(),
                    "Bench · example.bench.toml".into(),
                    "Target · Simulation".into(),
                ],
                None,
                cx,
            );
        })
    });
    f.draw();
    f.key("tab");
    f.key("tab");
    f.cx.update(|w, cx| {
        let s = f.view.read(cx);
        assert!(
            s.cells
                .iter()
                .any(|c| c.kind == Slot::Item(0) && c.focus.contains_focused(w, cx))
        );
    });
    for _ in 0..7 {
        f.key("tab");
    }
    f.draw();
    f.cx.update(|w, cx| {
        let s = f.view.read(cx);
        assert!(
            s.cells
                .iter()
                .any(|c| c.kind == Slot::Panel(Region::Auxiliary, 0) && c.focus.is_focused(w))
        );
        assert!(s.status_scroll.offset().x < px(0.));
        // BB3-UI F1 (`ux.md` 4, J57): the items wider than the bar scroll it with the kit's
        // horizontal bar, at its offset. Before, the bar scrolled without one.
        let bar = s
            .status_bar
            .frame()
            .expect("the scrolled status bar shows the kit's bar");
        assert!(bar.content > bar.viewport, "{bar:?}");
        assert!(bar.offset > 0., "{bar:?}");
    });
    let button = f.cx.debug_bounds("shell-dock-button-p4-0").unwrap();
    let viewport = f.cx.debug_bounds("shell-status-scroll").unwrap();
    assert!(button.left() >= viewport.left() && button.right() <= viewport.right());
    let bar =
        f.cx.update(|_, cx| f.view.read(cx).status_bar.frame().unwrap());
    assert!(
        bar.track.left() >= viewport.left() - px(0.5)
            && bar.track.right() <= viewport.right() + px(0.5)
            && bar.track.bottom() <= viewport.bottom() + px(0.5),
        "{bar:?} outside {viewport:?}"
    );
    f.key("enter");
    assert!(!f.state().regions[4].open);
    f.cx.simulate_resize(size(px(1280.), px(800.)));
    f.draw();
    assert_eq!(
        f.view.read_with(&f.cx, |s, _| s.layout.visibility[4]),
        Visibility::Closed
    );
    // Resizing without changing focus must also reveal the focused panel switch.
    f.cx.simulate_resize(size(px(400.), px(320.)));
    f.draw();
    f.draw();
    f.cx.update(|w, cx| {
        let s = f.view.read(cx);
        let index = s
            .cells
            .iter()
            .position(|c| {
                c.kind == Slot::Panel(Region::Auxiliary, 0) && c.focus.contains_focused(w, cx)
            })
            .unwrap();
        let item = s.status_scroll.bounds_for_item(index).unwrap();
        let viewport = s.status_scroll.bounds();
        assert!(item.right() + s.status_scroll.offset().x <= viewport.right());
    });
    f.cx.update(|w, cx| {
        let a = f.view.read(cx).appearance.clone();
        a.update(cx, |a, cx| {
            a.set_fonts(FontSize::MAX, FontSize::CONTENT_DEFAULT, cx)
        });
        w.resize(size(px(400.), px(320.)));
    });
    f.cx.simulate_resize(size(px(400.), px(320.)));
    f.draw();
    assert!(f.frame().too_small);
}

#[gpui::test]
fn reserved_keys_menu_and_empty_state_are_real_events(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, false, None);
    let before = f.state();
    assert!(f.frame().active_panels.iter().all(Option::is_none));
    for key in crate::RESERVED_KEYS {
        f.key(key);
        assert!(!f.view.read_with(&f.cx, |s, cx| s.menu.read(cx).is_open()));
    }
    assert_eq!(f.state(), before);
    assert_eq!(f.activated.get(), 0);
    f.key("ctrl-alt-m");
    assert!(f.view.read_with(&f.cx, |s, cx| s.menu.read(cx).is_open()));
    f.key("tab");
    f.key("shift-tab");
    assert!(f.view.read_with(&f.cx, |s, cx| s.menu.read(cx).is_open()));
    f.key("ctrl-alt-right");
    assert!(!f.view.read_with(&f.cx, |s, cx| s.menu.read(cx).is_open()));
    f.cx.update(|w, cx| assert!(f.view.read(cx).regions[0].focus_handle().is_focused(w)));
    f.key("ctrl-alt-m");
    f.key("escape");
    assert!(!f.view.read_with(&f.cx, |s, cx| s.menu.read(cx).is_open()));
    f.cx.update(|w, cx| assert!(f.view.read(cx).menu.read(cx).focus_handle().is_focused(w)));
    f.key("enter");
    f.key("enter");
    assert_eq!(f.activated.get(), 1);
    f.key("tab");
    f.cx.update(|w, cx| {
        let s = f.view.read(cx);
        assert!(s.title_focus.focus_handle().contains_focused(w, cx));
        let style = s.appearance.read(cx).snapshot();
        assert!(
            w.painted_quads()
                .iter()
                .any(|q| q.border_color == style.theme.color(Token::BorderFocused))
        );
    });
}

#[gpui::test]
fn restored_closed_center_starts_with_visible_focus(cx: &mut TestAppContext) {
    let mut saved = LayoutState::default();
    saved.regions[Region::Center.index()].open = false;
    for region in Region::ALL {
        let i = region.index();
        // Use registered ids so restoring the full state needs no default-panel selection.
        let panel = usize::from(region == Region::Bottom);
        saved.regions[i].active_panel = Some(format!("p{i}-{panel}"));
    }
    saved.regions[Region::Left.index()].preferred = PreferredSize::WidthRem(21.);
    let mut f = Fixture::new(cx, true, Some(saved.clone()));
    f.cx.update(|w, cx| {
        assert!(f.view.read(cx).status_focus.focus_handle().is_focused(w));
    });
    assert_eq!(f.state(), saved);
    f.key("tab");
    f.cx.update(|w, cx| assert!(f.view.read(cx).cells[0].focus.is_focused(w)));
}

#[gpui::test]
fn rejected_state_stays_available_and_error_is_visible(cx: &mut TestAppContext) {
    let bad = LayoutState {
        version: 10,
        ..LayoutState::default()
    };
    let f = Fixture::new(cx, false, Some(bad.clone()));
    f.view.read_with(&f.cx, |s, _| {
        assert_eq!(s.rejected_state().unwrap().original, bad);
        assert!(
            s.restore_message(hbs_ui::UiLanguage::Korean)
                .unwrap()
                .contains("10")
        );
        assert!(
            s.restore_message(hbs_ui::UiLanguage::English)
                .unwrap()
                .starts_with("Layout restore error: ")
        );
        assert_eq!(s.state(), LayoutState::default());
    });
}

// --- contract 48: a press on the active entry of the center strip --------------------------
//
// The kit reports a pointer press on the selected tab as `TabSelected { changed: false }`
// (`hbs_ui.md` 28.11, from package S2-G1). The shell takes it as a press: a document tab
// becomes active again and its view gets focus; a registered panel keeps focus where the
// strip put it (`hbs_shell.md` 48.9). The strip's event is emitted here directly, so the
// shell's part holds before and after the kit's.

struct DocView {
    focus: FocusHandle,
}
impl Render for DocView {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().track_focus(&self.focus).size_full()
    }
}
impl Focusable for DocView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Fixture {
    /// Opens a document tab `id` whose view is a focusable box; gives the view's handle.
    fn open_document(&mut self, id: &str) -> (TabId, FocusHandle) {
        let tab = TabId::new(id.to_owned()).unwrap();
        let shell = self.view.clone();
        let focus = self.cx.update(|window, cx| {
            let view = cx.new(|cx| DocView {
                focus: focus_handle(0, cx),
            });
            let focus = view.read(cx).focus.clone();
            let document = crate::DocumentTab::new(tab.clone(), id.to_owned(), view, cx);
            shell
                .update(cx, |shell, cx| shell.open_tab(document, window, cx))
                .unwrap();
            focus
        });
        self.draw();
        (tab, focus)
    }

    /// Emits the center strip's event for a pointer press on its entry `index` that did not
    /// change the selection.
    fn press_selected(&mut self, index: usize) {
        let shell = self.view.clone();
        self.cx.update(|_, cx| {
            let strip = shell.read(cx).center_strip.clone();
            strip.update(cx, |_, cx| {
                cx.emit(TabSelected {
                    index,
                    cause: hbs_ui::tabs::TabSelectCause::Pointer,
                    changed: false,
                })
            });
        });
        self.draw();
    }
}

#[gpui::test]
fn a_press_on_the_active_document_tab_focuses_its_view(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, false, None);
    let (_, _) = f.open_document("doc-a");
    let (b, b_focus) = f.open_document("doc-b");
    let shell = f.view.clone();
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let _subscription = f.cx.update(|_, cx| {
        cx.subscribe(&shell, move |_, event: &crate::TabEvent, _| {
            sink.borrow_mut().push(event.clone())
        })
    });
    // Focus leaves the view (to the status bar), the tab stays active.
    f.cx.update(|w, cx| {
        let status = shell.read(cx).status_focus.focus_handle();
        w.focus(&status, cx);
    });
    f.draw();
    f.cx.update(|w, _| assert!(!b_focus.is_focused(w)));
    // The registered panels come first in the strip; there are none, so `doc-b` is entry 1.
    f.press_selected(1);
    f.cx.update(|w, _| assert!(b_focus.is_focused(w)));
    assert_eq!(
        f.view.read_with(&f.cx, |s, _| s.active_tab()),
        Some(b.clone())
    );
    assert_eq!(*events.borrow(), [crate::TabEvent::Activated { id: b }]);
}

#[gpui::test]
fn a_press_on_the_active_registered_panel_leaves_focus_where_it_is(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    f.focus_region(Region::Left);
    let state = f.state();
    f.press_selected(0);
    f.cx.update(|w, cx| {
        assert!(
            f.view.read(cx).regions[Region::Left.index()]
                .focus_handle()
                .contains_focused(w, cx)
        );
    });
    assert_eq!(f.state(), state);
    assert_eq!(f.view.read_with(&f.cx, |s, _| s.active_tab()), None);
}

#[gpui::test]
fn the_connected_safety_button_stays_before_the_scrolling_status_items(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    f.cx.simulate_resize(size(px(400.), px(320.)));
    f.draw();
    assert!(f.cx.debug_bounds("shell-safe-first").is_none());
    f.cx.update(|w, cx| {
        f.view
            .update(cx, |s, cx| s.set_connected_bench(Some(1), w, cx))
    });
    f.draw();
    let fixed = f.cx.debug_bounds("shell-safe-first").unwrap();
    let viewport = f.cx.debug_bounds("shell-status-scroll").unwrap();
    assert!(
        fixed.left() >= px(0.) && fixed.right() <= viewport.left() && fixed.size.width > px(0.)
    );
    f.cx.update(|w, cx| {
        f.view.update(cx, |s, cx| {
            s.set_context_choices(
                [
                    "DUT · a_long_example_profile.dut.toml".into(),
                    "Bench · example.bench.toml".into(),
                    "Target · Simulation".into(),
                ],
                None,
                cx,
            )
        });
        f.view
            .read(cx)
            .cells
            .last()
            .unwrap()
            .focus
            .clone()
            .focus(w, cx);
    });
    f.draw();
    f.draw();
    assert!(f.cx.update(|_, cx| f.view.read(cx).status_scroll.offset().x < px(0.)));
    assert_eq!(f.cx.debug_bounds("shell-safe-first").unwrap(), fixed);
    f.cx.simulate_resize(size(px(1600.), px(860.)));
    f.draw();
    f.cx.update(|_, cx| {
        let shell = f.view.read(cx);
        let first_choice = shell
            .cells
            .iter()
            .position(|cell| cell.kind == Slot::Choice(0))
            .unwrap();
        let item = shell.status_scroll.bounds_for_item(first_choice).unwrap();
        assert!(
            item.left() > px(800.),
            "the context pickers belong on the right of a wide status bar"
        );
    });
    f.cx.update(|w, cx| {
        f.view
            .update(cx, |s, cx| s.set_connected_bench(None, w, cx))
    });
    f.draw();
    assert!(f.cx.debug_bounds("shell-safe-first").is_none());
}

/// Package FX-SAFE2: catches a safety button drawn only for a connected session while the host
/// offers it without one, an offer taken as a connection (a window close that asks to make a
/// bench safe), and focus left on the button once it is not drawn. Offered without a
/// connection the button is the fixed first item and a press runs `MakeSafe`, drawn off with its
/// reason too; a window close asks nothing of a bench; taken away, focus on it goes to the
/// status bar, while a connected session keeps it drawn and focused.
#[gpui::test]
fn the_safety_button_offered_without_a_connection_is_drawn_and_asks(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    let asked = Rc::new(Cell::new(0));
    let count = asked.clone();
    f.cx.update(|_, cx| {
        cx.on_action(move |_: &crate::MakeSafe, _| count.set(count.get() + 1));
    });
    let offer = |f: &mut Fixture, offered: bool| {
        f.cx.update(|w, cx| {
            f.view
                .update(cx, |s, cx| s.set_safety_offered(offered, w, cx))
        });
        f.draw();
    };
    let button_focused = |f: &mut Fixture| {
        f.cx.update(|w, cx| f.view.read(cx).safety_focus.is_focused(w))
    };
    f.draw();
    assert!(f.cx.debug_bounds("shell-safe-first").is_none());
    offer(&mut f, true);
    let fixed = f.cx.debug_bounds("shell-safe-first").unwrap();
    let viewport = f.cx.debug_bounds("shell-status-scroll").unwrap();
    assert!(fixed.right() <= viewport.left() && fixed.size.width > px(0.));
    f.cx.simulate_click(fixed.center(), Modifiers::none());
    f.draw();
    assert_eq!(asked.get(), 1);
    f.cx.update(|_, cx| {
        f.view.update(cx, |s, cx| {
            s.set_safety_unavailable(Some("awaiting engine response".into()), cx)
        })
    });
    f.draw();
    assert!(
        f.cx.debug_bounds("bench-safe-unavailable:Unavailable (awaiting engine response)")
            .is_some()
    );
    f.cx.simulate_click(fixed.center(), Modifiers::none());
    f.draw();
    assert_eq!(asked.get(), 2);
    let closed =
        f.cx.update(|w, cx| f.view.update(cx, |s, cx| s.request_close_window(w, cx)));
    assert!(closed.is_ok());
    assert!(f.view.read_with(&f.cx, |s, _| s.layer.is_none()));
    assert!(button_focused(&mut f));
    offer(&mut f, false);
    assert!(f.cx.debug_bounds("shell-safe-first").is_none());
    assert!(f.cx.update(|w, cx| f.view.read(cx).status_focus.focus_handle().is_focused(w)));
    offer(&mut f, true);
    f.cx.update(|w, cx| {
        f.view
            .update(cx, |s, cx| s.set_connected_bench(Some(1), w, cx))
    });
    f.draw();
    f.cx.simulate_click(fixed.center(), Modifiers::none());
    f.draw();
    assert_eq!(asked.get(), 3);
    offer(&mut f, false);
    assert!(f.cx.debug_bounds("shell-safe-first").is_some());
    assert!(button_focused(&mut f));
}

/// FR-UXA-35: catches a Tab order of the status bar that is not its drawn order. From the
/// status region Tab goes through the safety button, the left dock switches, the registered
/// items and context choices, and the lower and right dock switches, left to right. Before FX-UI1b the choices took the
/// region buttons' indexes 1 to 3, so Tab went between the bar's two ends.
#[gpui::test]
fn tab_goes_through_the_status_bar_in_its_drawn_order(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    f.cx.update(|w, cx| {
        f.view.update(cx, |s, cx| {
            s.set_connected_bench(Some(1), w, cx);
            s.set_context_choices(
                ["DUT · 가".into(), "벤치 · 나".into(), "대상 · 다".into()],
                None,
                cx,
            );
        })
    });
    f.draw();
    f.cx.update(|w, cx| {
        let h = f.view.read(cx).status_focus.focus_handle();
        w.focus(&h, cx);
    });
    f.draw();
    let mut order = Vec::new();
    for _ in 0..10 {
        f.key("tab");
        let at = f.cx.update(|w, cx| {
            let s = f.view.read(cx);
            if s.safety_focus.is_focused(w) {
                "safe".to_owned()
            } else if let Some(cell) = s.cells.iter().find(|c| c.focus.contains_focused(w, cx)) {
                format!("{:?}", cell.kind)
            } else {
                "elsewhere".to_owned()
            }
        });
        order.push(at);
    }
    assert_eq!(
        order,
        [
            "safe",
            "Panel(Left, 0)",
            "Item(0)",
            "Choice(0)",
            "Choice(1)",
            "Choice(2)",
            "Panel(Bottom, 0)",
            "Panel(Bottom, 1)",
            "Panel(Right, 0)",
            "Panel(Auxiliary, 0)"
        ]
    );
}

/// A shell over three panels for the former-region rule (package FX-AI): `command` in the
/// right region, `talk` and `check` in the auxiliary region, both registered in the right
/// region by an earlier build.
fn former_region_shell(
    cx: &mut TestAppContext,
    saved: Option<LayoutState>,
) -> (Entity<Shell>, VisualTestContext) {
    cx.update(|cx| {
        crate::keymap::bind_test_keys(cx);
        hbs_ui::install_text_input_keymap(cx).unwrap();
    });
    let prepared = PreparedLayout::prepare(saved, &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
    assert!(prepared.rejected.is_none());
    let handle = cx.open_window(size(px(1280.), px(800.)), move |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        let mut registry = Registry::default();
        for (id, region, formerly) in [
            ("command", Region::Right, None),
            ("talk", Region::Auxiliary, Some(Region::Right)),
            ("check", Region::Auxiliary, Some(Region::Right)),
        ] {
            let a = appearance.clone();
            let panel = Panel::new(id, id, region, move |_, cx| fake(a, cx));
            registry
                .add_panel(match formerly {
                    Some(old) => panel.formerly_in(old),
                    None => panel,
                })
                .unwrap();
        }
        Shell::new(registry, appearance, prepared, window, cx)
    });
    let view = handle.root(cx).unwrap();
    let mut vcx = VisualTestContext::from_window(handle.into(), cx);
    vcx.update(|w, cx| w.draw(cx).clear(cx));
    (view, vcx)
}

/// Where `id` is shown once it is made active: the region whose active panel it becomes, and
/// the active panel of the right region beside it.
fn shown_at(
    view: &Entity<Shell>,
    cx: &mut VisualTestContext,
    id: &str,
) -> (Option<Region>, Option<String>) {
    cx.update(|w, cx| {
        view.update(cx, |s, cx| s.activate_panel(id, false, w, cx))
            .unwrap();
        w.draw(cx).clear(cx);
    });
    let frame = view.read_with(cx, |s, _| s.frame());
    let region = Region::ALL
        .into_iter()
        .find(|r| frame.active_panels[r.index()].as_deref() == Some(id));
    let right = frame.active_panels[Region::Right.index()]
        .as_ref()
        .map(|s| s.to_string());
    (region, right)
}

/// FX-AI (FR-UXB-24, judgment 96 wave 3): a panel the registry moved to the auxiliary region
/// opens there on a first start, beside the right region's panel; a saved layout that shows it
/// as the right region's active panel, where an earlier build had it, opens it there as it was.
/// Catches a saved place dropped for the new one (a hidden move), the right region left on a
/// missing panel, and a saved place honoured in a region the panel never had (the left region)
/// or over its own region.
#[gpui::test]
fn a_panel_opens_where_the_saved_layout_shows_it_in_its_former_region(cx: &mut TestAppContext) {
    // A first start: no saved layout.
    let (view, mut vcx) = former_region_shell(cx, None);
    assert_eq!(
        shown_at(&view, &mut vcx, "talk"),
        (Some(Region::Auxiliary), Some("command".into()))
    );
    assert_eq!(
        shown_at(&view, &mut vcx, "check"),
        (Some(Region::Auxiliary), Some("command".into()))
    );
    drop(vcx);

    // A layout saved by the earlier build: `talk` was the right region's active panel.
    let mut saved = LayoutState::default();
    saved.regions[Region::Right.index()].active_panel = Some("talk".into());
    let (view, mut vcx) = former_region_shell(cx, Some(saved.clone()));
    let frame = view.read_with(&vcx, |s, _| s.frame());
    assert_eq!(
        frame.active_panels[Region::Right.index()].as_deref(),
        Some("talk")
    );
    assert_eq!(
        view.read_with(&vcx, |s, _| s.state()),
        saved_with_auxiliary(&saved, "check")
    );
    assert_eq!(
        shown_at(&view, &mut vcx, "check"),
        (Some(Region::Auxiliary), Some("talk".into()))
    );
    assert_eq!(
        shown_at(&view, &mut vcx, "talk"),
        (Some(Region::Right), Some("talk".into()))
    );
    assert_eq!(
        shown_at(&view, &mut vcx, "command"),
        (Some(Region::Right), Some("command".into()))
    );
    drop(vcx);

    // A region the panel never had, and its own region named as well: its own region.
    for (region, also_own) in [(Region::Left, false), (Region::Right, true)] {
        let mut saved = LayoutState::default();
        saved.regions[region.index()].active_panel = Some("talk".into());
        if also_own {
            saved.regions[Region::Auxiliary.index()].active_panel = Some("talk".into());
        }
        let (view, mut vcx) = former_region_shell(cx, Some(saved));
        assert_eq!(
            shown_at(&view, &mut vcx, "talk").0,
            Some(Region::Auxiliary),
            "{region:?}"
        );
        drop(vcx);
    }
}

/// `saved` as the shell gives it back after a start: the auxiliary region's active panel is the
/// first panel placed there (`active_panel` of `None` picks the first registration).
fn saved_with_auxiliary(saved: &LayoutState, first: &str) -> LayoutState {
    let mut state = saved.clone();
    state.regions[Region::Auxiliary.index()].active_panel = Some(first.into());
    state
}

/// FX-UI3 (FR judgment 96 on the FX-AI request 1): a panel registered in the center that earlier
/// builds registered in the right region and then in the auxiliary region. Its place is the
/// center on a first start, and a saved layout that shows it as the active panel of a former
/// region opens it there, the first former region given when the layout names it in both.
/// Catches one former region honoured and the other dropped (a layout of either earlier build
/// moving the panel without a word), and a former region taken over the center the layout names.
#[gpui::test]
fn a_panel_moved_twice_opens_in_the_former_region_the_saved_layout_shows(cx: &mut TestAppContext) {
    let start = |cx: &mut TestAppContext, saved: Option<LayoutState>| {
        cx.update(|cx| {
            crate::keymap::bind_test_keys(cx);
            hbs_ui::install_text_input_keymap(cx).unwrap();
        });
        let prepared = PreparedLayout::prepare(saved, &[Rect::new(0., 0., 1920., 1080.)]).unwrap();
        let handle = cx.open_window(size(px(1280.), px(800.)), move |window, cx| {
            let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
            let mut registry = Registry::default();
            for (id, region) in [
                ("welcome", Region::Center),
                ("command", Region::Right),
                ("talk", Region::Auxiliary),
            ] {
                let a = appearance.clone();
                registry
                    .add_panel(Panel::new(id, id, region, move |_, cx| fake(a, cx)))
                    .unwrap();
            }
            let a = appearance.clone();
            registry
                .add_panel(
                    Panel::new("check", "check", Region::Center, move |_, cx| fake(a, cx))
                        .formerly_in(Region::Right)
                        .formerly_in(Region::Auxiliary),
                )
                .unwrap();
            Shell::new(registry, appearance, prepared, window, cx)
        });
        let view = handle.root(cx).unwrap();
        let mut vcx = VisualTestContext::from_window(handle.into(), cx);
        vcx.update(|w, cx| w.draw(cx).clear(cx));
        (view, vcx)
    };
    let region_of =
        |view: &Entity<Shell>, vcx: &mut VisualTestContext| shown_at(view, vcx, "check").0;
    let (view, mut vcx) = start(cx, None);
    assert_eq!(region_of(&view, &mut vcx), Some(Region::Center));
    // Beside it, the auxiliary region keeps its own panel.
    let frame = view.read_with(&vcx, |s, _| s.frame());
    assert_eq!(
        frame.active_panels[Region::Auxiliary.index()].as_deref(),
        Some("talk")
    );
    drop(vcx);
    for (named, placed) in [
        (vec![Region::Right], Region::Right),
        (vec![Region::Auxiliary], Region::Auxiliary),
        (vec![Region::Auxiliary, Region::Right], Region::Right),
        (vec![Region::Left], Region::Center),
        (vec![Region::Center, Region::Right], Region::Center),
    ] {
        let mut saved = LayoutState::default();
        for region in &named {
            saved.regions[region.index()].active_panel = Some("check".into());
        }
        let (view, mut vcx) = start(cx, Some(saved));
        assert_eq!(region_of(&view, &mut vcx), Some(placed), "{named:?}");
        drop(vcx);
    }
}

#[gpui::test]
fn the_status_bar_shows_checked_zeroes_and_each_nonzero_severity(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    f.open_document("test.hbt");
    let view = f.view.clone();
    let counts = |values: [Option<&str>; 4]| {
        values.map(|value| {
            value.map(|number| DiagnosticCount {
                number: number.to_owned().into(),
                tooltip: "Result of check".into(),
            })
        })
    };
    view.update(&mut f.cx, |shell, cx| {
        shell.set_context_choices(["DUT".into(), "Bench".into(), "Target".into()], None, cx);
        shell.set_document_indicators(
            counts([Some("0"), Some("0"), Some("2"), Some("0")]),
            None,
            cx,
        )
    });
    f.draw();
    for font in [14, 18] {
        f.cx.update(|_, cx| {
            let look = f.view.read(cx).appearance.clone();
            look.update(cx, |a, cx| {
                a.set_fonts(FontSize::new(font).unwrap(), FontSize::CONTENT_DEFAULT, cx)
            });
        });
        f.draw();
        let first = f.cx.debug_bounds("status-pick-dut-label").unwrap();
        let second = f.cx.debug_bounds("status-pick-bench-label").unwrap();
        let third = f.cx.debug_bounds("status-pick-target-label").unwrap();
        let gap = f.frame().metrics.unwrap().status_item_gap();
        for actual in [second.left() - first.right(), third.left() - second.right()] {
            assert!(
                (actual - gap).abs() <= px(1.),
                "{font}: {actual:?} vs {gap:?}"
            );
        }
    }
    for name in [
        "shell-status-diagnostic-Error",
        "shell-status-diagnostic-Warning",
        "shell-status-diagnostic-Unresolved",
    ] {
        assert!(f.cx.debug_bounds(name).is_some(), "{name}");
    }
    assert!(f.cx.debug_bounds("shell-status-diagnostic-Hint").is_none());
    view.update(&mut f.cx, |shell, cx| {
        shell.set_document_indicators(counts([None, None, Some("0"), Some("1")]), None, cx)
    });
    f.draw();
    assert!(f.cx.debug_bounds("shell-status-diagnostic-Error").is_none());
    assert!(
        f.cx.debug_bounds("shell-status-diagnostic-Unresolved")
            .is_none()
    );
    assert!(f.cx.debug_bounds("shell-status-diagnostic-Hint").is_some());
}

/// Package UXR-RUN2 (contract change UXR-C2, `ux.md` 1 「문서 묶음」): the document facts the
/// assembly gives stand right after the counts and before the flexible gap, in the counts'
/// group, while a document tab is active; with no facts given or no document tab nothing is
/// drawn there. Catches the facts placed after the gap (among the items at the bar's end), drawn
/// with no document tab active, or left drawn after the assembly took them back.
#[gpui::test]
fn the_document_facts_stand_after_the_counts_before_the_gap(cx: &mut TestAppContext) {
    struct Facts;
    impl Render for Facts {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .debug_selector(|| "test-document-facts".into())
                .child("문서의 사실")
        }
    }
    let mut f = Fixture::new(cx, true, None);
    let facts: gpui::AnyView = f.cx.update(|_, cx| cx.new(|_| Facts).into());
    let view = f.view.clone();
    view.update(&mut f.cx, |shell, cx| {
        shell.set_document_facts(Some(facts.clone()), cx)
    });
    f.draw();
    assert!(
        f.cx.debug_bounds("test-document-facts").is_none(),
        "no document tab is active"
    );
    f.open_document("test.hbt");
    view.update(&mut f.cx, |shell, cx| {
        shell.set_document_indicators(
            [
                Some(DiagnosticCount {
                    number: "1".into(),
                    tooltip: "Result of check".into(),
                }),
                None,
                None,
                None,
            ],
            None,
            cx,
        )
    });
    f.draw();
    let count = f.cx.debug_bounds("shell-status-diagnostic-Error").unwrap();
    let shown = f.cx.debug_bounds("test-document-facts").unwrap();
    let first_item = f.cx.debug_bounds("shell-status-keys").unwrap();
    assert!(
        shown.left() >= count.right() && shown.right() <= first_item.left(),
        "the facts {shown:?} are not between the count {count:?} and the gap before {first_item:?}"
    );
    view.update(&mut f.cx, |shell, cx| shell.set_document_facts(None, cx));
    f.draw();
    assert!(f.cx.debug_bounds("test-document-facts").is_none());
}

/// Review L17 (package UXR-VIS): the close button turns to the error colour under the pointer,
/// as a Windows close button turns red, while minimize keeps the quiet hover. Catches a close
/// button that looks the same at rest and under the pointer.
#[gpui::test]
fn the_close_button_shows_the_pointer_in_the_error_colour(cx: &mut TestAppContext) {
    let mut f = Fixture::new(cx, true, None);
    f.draw();
    let theme = f
        .view
        .read_with(&f.cx, |s, cx| s.appearance.read(cx).snapshot().theme);
    let close = f.cx.debug_bounds("shell-window-control-2").unwrap();
    let minimize = f.cx.debug_bounds("shell-window-control-0").unwrap();
    let painted = |f: &mut Fixture, bounds: gpui::Bounds<Pixels>, token: Token| {
        f.cx.update(|w, _| {
            let scaled = bounds.scale(w.scale_factor());
            w.painted_quads().iter().any(|q| {
                q.bounds == scaled && q.background == gpui::solid_background(theme.color(token))
            })
        })
    };
    assert!(!painted(&mut f, close, Token::Error), "at rest");
    f.cx.simulate_mouse_move(close.center(), None, Modifiers::none());
    f.draw();
    assert!(painted(&mut f, close, Token::Error), "under the pointer");
    f.cx.simulate_mouse_move(minimize.center(), None, Modifiers::none());
    f.draw();
    assert!(!painted(&mut f, close, Token::Error), "the pointer left");
    assert!(painted(&mut f, minimize, Token::ElementHover));
}
