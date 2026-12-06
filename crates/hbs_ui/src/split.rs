// The paint-phase mouse observer and headless-input API patterns are adapted
// from Apache-2.0 code in https://github.com/zed-industries/zed at
// e8bc16acee5ae1937600d571d441c4b5d7b0d288:
// crates/gpui/src/window.rs, crates/gpui/src/elements/canvas.rs,
// and crates/gpui/src/app/test_context.rs. See ../NOTICE.md.

use crate::{UiAppearance, theme::Token};
use gpui::{
    App, Bounds, Context, CursorStyle, DispatchPhase, Entity, EventEmitter, FocusHandle, Focusable,
    KeyDownEvent, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Window, canvas,
    div, prelude::*, px,
};
use std::{cell::RefCell, fmt, rc::Rc};

/// Direction in which the two adjacent regions are arranged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplitAxis {
    Horizontal,
    Vertical,
}

impl SplitAxis {
    fn coordinate(self, point: Point<Pixels>) -> f32 {
        match self {
            Self::Horizontal => point.x.into(),
            Self::Vertical => point.y.into(),
        }
    }
}

/// The two region sizes and their minima, measured in UI rem.
/// `total_rem` excludes the splitter's hit width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitExtent {
    total_rem: f32,
    first_rem: f32,
    min_first_rem: f32,
    min_second_rem: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SplitExtentError {
    NonFinite,
    Negative,
    InsufficientSpace,
    FirstOutsideLimits,
}

impl fmt::Display for SplitExtentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NonFinite => "split sizes must be finite rem values",
            Self::Negative => "split sizes and minima must not be negative",
            Self::InsufficientSpace => "split total is smaller than the two minima",
            Self::FirstOutsideLimits => "first region is outside the two minimum-size limits",
        })
    }
}

impl std::error::Error for SplitExtentError {}

impl SplitExtent {
    pub fn new(
        total_rem: f32,
        first_rem: f32,
        min_first_rem: f32,
        min_second_rem: f32,
    ) -> Result<Self, SplitExtentError> {
        let values = [total_rem, first_rem, min_first_rem, min_second_rem];
        if values.iter().any(|value| !value.is_finite()) {
            return Err(SplitExtentError::NonFinite);
        }
        if values.iter().any(|value| *value < 0.) {
            return Err(SplitExtentError::Negative);
        }
        if min_first_rem + min_second_rem > total_rem {
            return Err(SplitExtentError::InsufficientSpace);
        }
        if first_rem < min_first_rem || first_rem > total_rem - min_second_rem {
            return Err(SplitExtentError::FirstOutsideLimits);
        }
        Ok(Self {
            total_rem,
            first_rem,
            min_first_rem,
            min_second_rem,
        })
    }

    pub fn total_rem(self) -> f32 {
        self.total_rem
    }
    pub fn first_rem(self) -> f32 {
        self.first_rem
    }
    pub fn second_rem(self) -> f32 {
        self.total_rem - self.first_rem
    }
    pub fn min_first_rem(self) -> f32 {
        self.min_first_rem
    }
    pub fn min_second_rem(self) -> f32 {
        self.min_second_rem
    }
}

/// The greatest width of a panel's dragged column, in DIP at the default UI size (package
/// UXR-WORK): the drag's bound, also the UI state's (`hbs_workspace::COLUMN_WIDTH_MAX`).
pub const COLUMN_WIDTH_MAX: u32 = 65_536;

/// The extent of a splitter after a panel's column (package UXR-WORK, `ux.md` 1: the results'
/// history column, the run panel's summary column): the column is `width` wide and at least
/// `min`, both in DIP at the default UI size, and the drag ends at `COLUMN_WIDTH_MAX`. The
/// panel lays the column out narrower when it has less room. `width` below `min` is `min`.
pub fn column_extent(width: u32, min: u32) -> SplitExtent {
    let rem = |dip: u32| dip as f32 / crate::metrics::FontSize::UI_DEFAULT.pixels();
    let total = rem(COLUMN_WIDTH_MAX);
    let min = rem(min.min(COLUMN_WIDTH_MAX));
    let first = rem(width.min(COLUMN_WIDTH_MAX)).max(min);
    match SplitExtent::new(total, first, min, 0.) {
        Ok(extent) => extent,
        // The values are finite, not negative and in order by construction.
        Err(error) => panic!("a column's extent: {error}"),
    }
}

/// The width in whole DIP at the default UI size of a column the splitter made `first_rem` wide.
pub fn column_width_of(first_rem: f32) -> u32 {
    let dip = (first_rem * crate::metrics::FontSize::UI_DEFAULT.pixels()).round();
    if dip.is_finite() && dip >= 1. {
        (dip as u32).min(COLUMN_WIDTH_MAX)
    } else {
        1
    }
}

/// The pixels of a column `width` DIP wide at the default UI size, at this window's UI size.
pub fn column_px(metrics: crate::metrics::UiMetrics, width: u32) -> Pixels {
    metrics.scaled_px(width as f32)
}

/// The width at the default UI size, in whole DIP, of a column painted `painted` pixels wide at
/// this window's UI size; `None` for a column not painted yet.
pub fn column_width_of_px(metrics: crate::metrics::UiMetrics, painted: f32) -> Option<u32> {
    let scale = f32::from(metrics.scaled_px(1.));
    let dip = (painted / scale).round();
    (painted > 0. && scale > 0. && dip.is_finite() && dip >= 1.)
        .then(|| (dip as u32).min(COLUMN_WIDTH_MAX))
}

/// New sizes after pointer or keyboard adjustment. Values are UI rem.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitChanged {
    pub first_rem: f32,
    pub second_rem: f32,
}

/// Bounds submitted in the most recent paint, useful for layout diagnostics.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitFrame {
    pub hit: Option<Bounds<Pixels>>,
    pub line: Option<Bounds<Pixels>>,
}

#[derive(Clone, Copy)]
struct Drag {
    pointer_origin: f32,
    first_origin_rem: f32,
}

/// A focusable separator. The parent applies `SplitChanged` sizes to its regions.
/// Left/right (horizontal) or up/down (vertical) move by the metric step; Home
/// and End move to the corresponding minimum. Tab is left to the focus scope.
pub struct Splitter {
    axis: SplitAxis,
    extent: SplitExtent,
    appearance: Entity<UiAppearance>,
    focus: FocusHandle,
    drag: Option<Drag>,
    frame: Rc<RefCell<SplitFrame>>,
}

impl EventEmitter<SplitChanged> for Splitter {}

impl Focusable for Splitter {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Splitter {
    pub fn new(
        axis: SplitAxis,
        extent: SplitExtent,
        appearance: Entity<UiAppearance>,
        tab_index: isize,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&appearance, |this, _, cx| {
            this.drag = None;
            cx.notify();
        })
        .detach();
        Self {
            axis,
            extent,
            appearance,
            focus: crate::focus_handle(tab_index, cx),
            drag: None,
            frame: Rc::new(RefCell::new(SplitFrame::default())),
        }
    }

    pub fn extent(&self) -> SplitExtent {
        self.extent
    }

    /// Replaces validated layout input without emitting a user adjustment.
    pub fn set_extent(&mut self, extent: SplitExtent, cx: &mut Context<Self>) {
        if self.extent == extent {
            return;
        }
        self.extent = extent;
        self.drag = None;
        cx.notify();
    }

    pub fn frame(&self) -> SplitFrame {
        *self.frame.borrow()
    }

    fn adjust_to(&mut self, proposed: f32, cx: &mut Context<Self>) {
        // This is the deliberate interaction boundary, not a correction of
        // invalid input. Public input is validated by SplitExtent::new.
        let first = proposed.clamp(
            self.extent.min_first_rem,
            self.extent.total_rem - self.extent.min_second_rem,
        );
        if self.extent.first_rem != first {
            self.extent.first_rem = first;
            cx.emit(SplitChanged {
                first_rem: first,
                second_rem: self.extent.second_rem(),
            });
            cx.notify();
        }
    }

    fn drag_to(&mut self, point: Point<Pixels>, cx: &mut Context<Self>) {
        if let Some(drag) = self.drag {
            let rem = self.appearance.read(cx).snapshot().metrics.rem_pixels(1.);
            let proposed =
                drag.first_origin_rem + (self.axis.coordinate(point) - drag.pointer_origin) / rem;
            if proposed.is_finite() {
                self.adjust_to(proposed, cx);
            }
        }
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        if modifiers.control
            || modifiers.alt
            || modifiers.platform
            || modifiers.function
            || modifiers.shift
        {
            return;
        }
        let metrics = self.appearance.read(cx).snapshot().metrics;
        let step = metrics.splitter_step() / metrics.rem_pixels(1.);
        let proposed = match (self.axis, event.keystroke.key.as_str()) {
            (SplitAxis::Horizontal, "left") | (SplitAxis::Vertical, "up") => {
                self.extent.first_rem - step
            }
            (SplitAxis::Horizontal, "right") | (SplitAxis::Vertical, "down") => {
                self.extent.first_rem + step
            }
            (_, "home") => self.extent.min_first_rem,
            (_, "end") => self.extent.total_rem - self.extent.min_second_rem,
            _ => return,
        };
        self.drag = None;
        self.adjust_to(proposed, cx);
        cx.stop_propagation();
    }
}

impl Render for Splitter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        *self.frame.borrow_mut() = SplitFrame::default();
        let hit_record = self.frame.clone();
        let line_record = self.frame.clone();
        let move_view = cx.weak_entity();
        let up_view = cx.weak_entity();
        let line = div()
            .relative()
            .bg(style.theme.color(Token::BorderVariant))
            .map(|line| match self.axis {
                SplitAxis::Horizontal => line.w(px(metrics.line())).h_full(),
                SplitAxis::Vertical => line.h(px(metrics.line())).w_full(),
            })
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| {
                        line_record.borrow_mut().line = Some(bounds);
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        div()
            .id("splitter")
            .debug_selector(|| "kit-splitter-hit".into())
            .track_focus(&self.focus)
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .map(|bar| match self.axis {
                SplitAxis::Horizontal => bar
                    .w(px(metrics.splitter_hit()))
                    .h_full()
                    .cursor(CursorStyle::ResizeLeftRight),
                SplitAxis::Vertical => bar
                    .h(px(metrics.splitter_hit()))
                    .w_full()
                    .cursor(CursorStyle::ResizeUpDown),
            })
            .bg(style.theme.color(Token::GhostBackground))
            .hover(|bar| bar.bg(style.theme.color(Token::ElementHover)))
            .border(px(metrics.line()))
            .border_color(style.theme.color(if self.focus.is_focused(window) {
                Token::BorderFocused
            } else {
                Token::BorderTransparent
            }))
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    this.drag = Some(Drag {
                        pointer_origin: this.axis.coordinate(event.position),
                        first_origin_rem: this.extent.first_rem,
                    });
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
            .child(line)
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        // The absolute canvas occupies the inner border box.
                        // Pointer hit testing includes the fixed border on all sides.
                        hit_record.borrow_mut().hit = Some(bounds.dilate(px(metrics.line())));
                        let move_view = move_view.clone();
                        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                            if phase == DispatchPhase::Bubble {
                                let _ = move_view.update(cx, |this, cx| {
                                    if event.dragging() {
                                        this.drag_to(event.position, cx);
                                    } else {
                                        this.drag = None;
                                    }
                                });
                            }
                        });
                        let up_view = up_view.clone();
                        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                            if phase == DispatchPhase::Bubble && event.button == MouseButton::Left {
                                let _ = up_view.update(cx, |this, cx| {
                                    this.drag_to(event.position, cx);
                                    this.drag = None;
                                });
                            }
                        });
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}

#[cfg(test)]
// Test assertions deliberately fail when the widget's contract is broken.
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{
        metrics::{FontSize, UiMetrics},
        theme::ThemeMode,
    };
    use gpui::{Modifiers, TestAppContext, point, size};

    struct SplitHost {
        appearance: Entity<UiAppearance>,
        splitter: Entity<Splitter>,
        axis: SplitAxis,
        extent: SplitExtent,
        regions: Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>,
    }

    impl SplitHost {
        fn new(axis: SplitAxis, font: i32, window: &mut Window, cx: &mut Context<Self>) -> Self {
            let appearance = cx.new(|cx| {
                UiAppearance::new(
                    ThemeMode::Dark,
                    FontSize::new(font).expect("test font"),
                    FontSize::CONTENT_DEFAULT,
                    window,
                    cx,
                )
            });
            let extent = SplitExtent::new(30., 12., 6., 8.).expect("valid example sizes");
            let splitter = cx.new(|cx| Splitter::new(axis, extent, appearance.clone(), 1, cx));
            cx.subscribe(&splitter, |this, _, event: &SplitChanged, cx| {
                this.extent =
                    SplitExtent::new(event.first_rem + event.second_rem, event.first_rem, 6., 8.)
                        .expect("adjusted size must respect minima");
                cx.notify();
            })
            .detach();
            window.focus(&splitter.focus_handle(cx), cx);
            Self {
                appearance,
                splitter,
                axis,
                extent,
                regions: Rc::new(RefCell::new([None, None])),
            }
        }
    }

    impl Render for SplitHost {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let metrics = self.appearance.read(cx).snapshot().metrics;
            let first = self.extent.first_rem * metrics.rem_pixels(1.);
            let second = self.extent.second_rem() * metrics.rem_pixels(1.);
            let region = |index: usize, length: f32| {
                let record = self.regions.clone();
                canvas(
                    |_, _, _| {},
                    move |bounds, _, _, _| record.borrow_mut()[index] = Some(bounds),
                )
                .flex_shrink_0()
                .map(|pane| match self.axis {
                    SplitAxis::Horizontal => pane.w(px(length)).h(px(160.)),
                    SplitAxis::Vertical => pane.h(px(length)).w(px(160.)),
                })
            };
            div()
                .flex()
                .map(|host| match self.axis {
                    SplitAxis::Horizontal => host
                        .flex_row()
                        .h(px(160.))
                        .w(px(first + second + metrics.splitter_hit())),
                    SplitAxis::Vertical => host
                        .flex_col()
                        .w(px(160.))
                        .h(px(first + second + metrics.splitter_hit())),
                })
                .child(region(0, first))
                .child(self.splitter.clone())
                .child(region(1, second))
        }
    }

    #[test]
    fn invalid_sizes_report_causes_instead_of_silent_correction() {
        assert_eq!(
            SplitExtent::new(f32::NAN, 2., 1., 1.),
            Err(SplitExtentError::NonFinite)
        );
        assert_eq!(
            SplitExtent::new(10., f32::INFINITY, 1., 1.),
            Err(SplitExtentError::NonFinite)
        );
        assert_eq!(
            SplitExtent::new(10., 2., -1., 1.),
            Err(SplitExtentError::Negative)
        );
        assert_eq!(
            SplitExtent::new(2., 1., 2., 2.),
            Err(SplitExtentError::InsufficientSpace)
        );
        assert_eq!(
            SplitExtent::new(10., 2., 3., 3.),
            Err(SplitExtentError::FirstOutsideLimits)
        );
        assert_eq!(
            SplitExtent::new(10., 8., 3., 3.),
            Err(SplitExtentError::FirstOutsideLimits)
        );
        assert!(SplitExtent::new(6., 3., 3., 3.).is_ok());
    }

    #[gpui::test]
    fn dragging_and_keys_resize_both_regions_and_respect_minima(cx: &mut TestAppContext) {
        for axis in [SplitAxis::Horizontal, SplitAxis::Vertical] {
            let (view, cx) = cx.add_window_view(|window, cx| SplitHost::new(axis, 16, window, cx));
            cx.simulate_resize(size(px(900.), px(900.)));
            cx.run_until_parked();
            let splitter = view.read_with(cx, |host, _| host.splitter.clone());
            let hit = splitter.read_with(cx, |splitter, _| {
                splitter.frame().hit.expect("painted hit target")
            });
            let origin = point(
                hit.left() + hit.size.width / 2.,
                hit.top() + hit.size.height / 2.,
            );
            let moved = match axis {
                SplitAxis::Horizontal => origin + point(px(32.), px(0.)),
                SplitAxis::Vertical => origin + point(px(0.), px(32.)),
            };
            cx.simulate_mouse_down(origin, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_move(moved, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_up(moved, MouseButton::Left, Modifiers::default());
            let assert_sizes = |first: f32, second: f32, cx: &gpui::VisualTestContext| {
                view.read_with(cx, |host, _| {
                    assert_eq!(host.extent.first_rem(), first);
                    assert_eq!(host.extent.second_rem(), second);
                    let regions = host.regions.borrow();
                    let first_bounds = regions[0].expect("first region painted");
                    let second_bounds = regions[1].expect("second region painted");
                    match axis {
                        SplitAxis::Horizontal => {
                            assert_eq!(first_bounds.size.width, px(first * 16.));
                            assert_eq!(second_bounds.size.width, px(second * 16.));
                        }
                        SplitAxis::Vertical => {
                            assert_eq!(first_bounds.size.height, px(first * 16.));
                            assert_eq!(second_bounds.size.height, px(second * 16.));
                        }
                    }
                });
            };
            assert_sizes(14., 16., cx);
            cx.simulate_keystrokes("home");
            assert_sizes(6., 24., cx);
            cx.simulate_keystrokes(match axis {
                SplitAxis::Horizontal => "left",
                SplitAxis::Vertical => "up",
            });
            assert_sizes(6., 24., cx);
            cx.simulate_keystrokes("end");
            assert_sizes(22., 8., cx);
            cx.simulate_keystrokes(match axis {
                SplitAxis::Horizontal => "right",
                SplitAxis::Vertical => "down",
            });
            assert_sizes(22., 8., cx);
            cx.simulate_keystrokes(match axis {
                SplitAxis::Horizontal => "left",
                SplitAxis::Vertical => "up",
            });
            assert_sizes(21.5, 8.5, cx);
            let hit = splitter.read_with(cx, |splitter, _| {
                splitter.frame().hit.expect("painted hit target")
            });
            let origin = point(
                hit.left() + hit.size.width / 2.,
                hit.top() + hit.size.height / 2.,
            );
            let far_before = match axis {
                SplitAxis::Horizontal => origin - point(px(1000.), px(0.)),
                SplitAxis::Vertical => origin - point(px(0.), px(1000.)),
            };
            let far_after = match axis {
                SplitAxis::Horizontal => origin + point(px(1000.), px(0.)),
                SplitAxis::Vertical => origin + point(px(0.), px(1000.)),
            };
            cx.simulate_mouse_down(origin, MouseButton::Left, Modifiers::default());
            cx.simulate_mouse_move(far_before, MouseButton::Left, Modifiers::default());
            assert_sizes(6., 24., cx);
            // The release position is applied even without an intervening move.
            cx.simulate_mouse_up(far_after, MouseButton::Left, Modifiers::default());
            assert_sizes(22., 8., cx);
        }
    }

    #[gpui::test]
    fn hit_area_scales_at_font_bounds_while_visible_line_stays_one_dip(cx: &mut TestAppContext) {
        for font in [12, 16, 24] {
            let (view, cx) = cx.add_window_view(|window, cx| {
                SplitHost::new(SplitAxis::Horizontal, font, window, cx)
            });
            cx.simulate_resize(size(px(900.), px(300.)));
            cx.run_until_parked();
            let hit_bounds = cx
                .debug_bounds("kit-splitter-hit")
                .expect("splitter layout bounds");
            view.read_with(cx, |host, cx| {
                let frame = host.splitter.read(cx).frame();
                assert_eq!(frame.hit, Some(hit_bounds));
                assert_eq!(
                    frame.hit.expect("hit area painted").size.width,
                    px((8. * font as f32 / 14.).round())
                );
                assert_eq!(frame.line.expect("line painted").size.width, px(1.));
                let metrics = UiMetrics::new(
                    FontSize::new(font).expect("valid font"),
                    FontSize::CONTENT_DEFAULT,
                );
                assert_eq!(
                    host.extent.total_rem() * metrics.rem_pixels(1.),
                    font as f32 * 30.
                );
            });
        }
    }
}
