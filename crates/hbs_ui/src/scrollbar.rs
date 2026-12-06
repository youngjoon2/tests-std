// GPUI handle/canvas/event API patterns adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/{elements/div.rs,elements/uniform_list.rs,elements/canvas.rs,
// window.rs} (Apache-2.0). See ../NOTICE.md. Geometry and interaction are local.

use crate::{UiStyle, theme::Token};
use gpui::{
    BorderStyle, Bounds, DispatchPhase, HitboxBehavior, Hsla, IntoElement, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollHandle,
    UniformListScrollHandle, canvas, point, prelude::*, px, quad, size,
};
use std::{cell::RefCell, rc::Rc};

// T071 decision 5, ST-3: UI-font-relative targets, readable content beneath an
// overlay, and a grabbable minimum even for 50,000 rows. Borders remain 1 DIP. The target and
// the thumb are spacing steps (review L22, package UXR-VIS): a 12-DIP target as wide as the
// start line, an 8-DIP thumb centred in it, so the thumb keeps two DIP from the edge and a
// region's border line under that edge stays visible beside it.
const HIT: crate::metrics::Space = crate::metrics::Space::Inset;
const THICKNESS: crate::metrics::Space = crate::metrics::Space::Gap;
const MIN_THUMB_REM: f32 = 2.;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScrollAxis {
    Vertical,
    Horizontal,
}

impl ScrollAxis {
    fn coordinate(self, point: Point<Pixels>) -> f32 {
        f32::from(match self {
            Self::Vertical => point.y,
            Self::Horizontal => point.x,
        })
    }

    fn length(self, bounds: Bounds<Pixels>) -> f32 {
        self.coordinate(bounds.size.into())
    }

    fn rect(self, start: f32, cross: f32, length: f32, thickness: f32) -> Bounds<Pixels> {
        match self {
            Self::Vertical => {
                Bounds::new(point(px(cross), px(start)), size(px(thickness), px(length)))
            }
            Self::Horizontal => {
                Bounds::new(point(px(start), px(cross)), size(px(length), px(thickness)))
            }
        }
    }
}

/// The only offset is the one maintained by GPUI's scrolling element.
#[derive(Clone)]
pub enum ScrollSource {
    Element(ScrollHandle),
    List(gpui::ListState),
}

#[derive(Clone)]
enum ScrollTarget {
    Native(ScrollSource),
    SizedList {
        state: gpui::ListState,
        /// First pixel of each row, followed by the end of the content.
        offsets: Rc<[Pixels]>,
    },
}

impl From<ScrollHandle> for ScrollSource {
    fn from(handle: ScrollHandle) -> Self {
        Self::Element(handle)
    }
}

impl From<UniformListScrollHandle> for ScrollSource {
    fn from(handle: UniformListScrollHandle) -> Self {
        Self::Element(handle.0.borrow().base_handle.clone())
    }
}

impl From<gpui::ListState> for ScrollSource {
    fn from(state: gpui::ListState) -> Self {
        Self::List(state)
    }
}

impl ScrollTarget {
    fn bounds_and_offsets(&self) -> (Bounds<Pixels>, Point<Pixels>, Point<Pixels>) {
        match self {
            Self::Native(ScrollSource::Element(handle)) => {
                (handle.bounds(), handle.max_offset(), handle.offset())
            }
            Self::Native(ScrollSource::List(state)) => (
                state.viewport_bounds(),
                state.max_offset_for_scrollbar(),
                state.scroll_px_offset_for_scrollbar(),
            ),
            Self::SizedList { state, offsets } => {
                let bounds = state.viewport_bounds();
                let anchor = state.logical_scroll_top();
                let end = offsets.len() - 1;
                let total = offsets[end];
                let start = offsets[anchor.item_ix.min(end)];
                let maximum = (total - bounds.size.height).max(px(0.));
                let offset = (start + anchor.offset_in_item).clamp(px(0.), maximum);
                (bounds, point(px(0.), maximum), point(px(0.), -offset))
            }
        }
    }

    fn set_dragging(&self, dragging: bool) {
        if let Self::Native(ScrollSource::List(state)) = self {
            if dragging {
                state.scrollbar_drag_started();
            } else {
                state.scrollbar_drag_ended();
            }
        }
    }

    fn set_offset(&self, axis: ScrollAxis, offset: f32) {
        let (_, maximum, mut position) = self.bounds_and_offsets();
        let max = axis.coordinate(maximum);
        if !offset.is_finite() || !max.is_finite() || max < 0. {
            return;
        }
        let value = px(-offset.clamp(0., max));
        match axis {
            ScrollAxis::Vertical => position.y = value,
            ScrollAxis::Horizontal => position.x = value,
        }
        match self {
            Self::Native(ScrollSource::Element(handle)) => handle.set_offset(position),
            Self::Native(ScrollSource::List(state)) => state.set_offset_from_scrollbar(position),
            Self::SizedList { state, offsets } => {
                let offset = -position.y;
                if offset >= maximum.y {
                    state.scroll_to_end();
                } else {
                    let item_ix = offsets
                        .partition_point(|start| *start <= offset)
                        .saturating_sub(1);
                    state.scroll_to(gpui::ListOffset {
                        item_ix,
                        offset_in_item: offset - offsets[item_ix],
                    });
                }
            }
        }
    }
}

/// Values actually submitted to the painter, in logical pixels. No OS query.
#[derive(Clone, Copy, Debug)]
pub struct ScrollbarFrame {
    pub track: Bounds<Pixels>,
    pub thumb_hit: Bounds<Pixels>,
    pub thumb: Bounds<Pixels>,
    pub viewport: f32,
    pub content: f32,
    /// Positive distance from the beginning, unlike GPUI's negative offset.
    pub offset: f32,
    pub border_width: Pixels,
    pub thumb_token: Token,
    pub thumb_background: Hsla,
    pub thumb_border: Hsla,
    pub track_background: Hsla,
    pub track_border: Hsla,
    pub dragging: bool,
}

#[derive(Clone, Copy)]
struct Geometry {
    track: Bounds<Pixels>,
    thumb_hit: Bounds<Pixels>,
    thumb: Bounds<Pixels>,
    viewport: f32,
    maximum: f32,
    offset: f32,
    travel: f32,
}

impl Geometry {
    fn read(
        source: &ScrollTarget,
        axis: ScrollAxis,
        overlay: Bounds<Pixels>,
        rem: f32,
    ) -> Option<Self> {
        let (bounds, max_offset, position) = source.bounds_and_offsets();
        let viewport = axis.length(bounds);
        let maximum = axis.coordinate(max_offset);
        let offset = -axis.coordinate(position);
        if ![viewport, maximum, offset, rem]
            .iter()
            .all(|v| v.is_finite())
            || viewport <= 0.
            || maximum <= 0.
        {
            return None;
        }
        let cross_axis = match axis {
            ScrollAxis::Vertical => ScrollAxis::Horizontal,
            ScrollAxis::Horizontal => ScrollAxis::Vertical,
        };
        // A table's vertical list can extend past either side of its horizontal viewport.
        // Anchor the track to the part of the scroll owner the overlay actually covers.
        let cross_start = cross_axis
            .coordinate(bounds.origin)
            .max(cross_axis.coordinate(overlay.origin));
        let cross_end = cross_axis
            .coordinate(bounds.bottom_right())
            .min(cross_axis.coordinate(overlay.bottom_right()));
        let cross_length = cross_end - cross_start;
        if cross_length <= 0. || !cross_length.is_finite() {
            return None;
        }
        let hit = HIT.at(rem).min(cross_length);
        let thickness = THICKNESS.at(rem).min(hit);
        let margin = (hit - thickness) / 2.;
        let length = (viewport * (viewport / (viewport + maximum)))
            .max(rem * MIN_THUMB_REM)
            .min(viewport);
        let travel = viewport - length;
        let offset = offset.clamp(0., maximum);
        let start = axis.coordinate(bounds.origin);
        let thumb_start = start + travel * (offset / maximum);
        Some(Self {
            track: axis.rect(start, cross_end - hit, viewport, hit),
            thumb_hit: axis.rect(thumb_start, cross_end - hit, length, hit),
            thumb: axis.rect(
                thumb_start,
                cross_end - margin - thickness,
                length,
                thickness,
            ),
            viewport,
            maximum,
            offset,
            travel,
        })
    }
}

#[derive(Clone, Copy)]
struct Drag {
    pointer: f32,
}

#[derive(Default)]
struct State {
    drag: Option<Drag>,
    hovered: bool,
    frame: Option<ScrollbarFrame>,
}

/// Persistent pointer state for one overlay. Store once, draw after its scroll
/// owner inside the same relative, bounded parent. Never put it in the content
/// that scrolls. It consumes no layout space and has no focus handle.
#[derive(Clone)]
pub struct Scrollbar {
    source: ScrollTarget,
    axis: ScrollAxis,
    state: Rc<RefCell<State>>,
}

impl Scrollbar {
    /// GPUI discards unmeasured list height hints on first layout and on resize.
    /// A caller with exact row heights can keep the track and drag positions exact
    /// without constructing offscreen elements to measure them.
    pub(crate) fn for_sized_list(
        state: gpui::ListState,
        heights: impl Iterator<Item = Pixels>,
    ) -> Self {
        let offsets = std::iter::once(px(0.))
            .chain(heights.scan(px(0.), |sum, height| {
                *sum += height;
                Some(*sum)
            }))
            .collect();
        Self::from_target(
            ScrollAxis::Vertical,
            ScrollTarget::SizedList { state, offsets },
        )
    }

    pub fn new(axis: ScrollAxis, source: impl Into<ScrollSource>) -> Self {
        Self::from_target(axis, ScrollTarget::Native(source.into()))
    }

    fn from_target(axis: ScrollAxis, source: ScrollTarget) -> Self {
        Self {
            source,
            axis,
            state: Rc::new(RefCell::new(State::default())),
        }
    }

    pub fn frame(&self) -> Option<ScrollbarFrame> {
        self.state.borrow().frame
    }

    /// Use when the owner is not rendered (for example, an empty-state label).
    pub fn clear(&self) {
        if self.state.borrow().drag.is_some() {
            self.source.set_dragging(false);
        }
        *self.state.borrow_mut() = State::default();
    }

    fn drag_to(&self, position: Point<Pixels>, overlay: Bounds<Pixels>, rem: f32) {
        let mut state = self.state.borrow_mut();
        let Some(drag) = state.drag.as_mut() else {
            return;
        };
        let Some(geometry) = Geometry::read(&self.source, self.axis, overlay, rem) else {
            self.source.set_dragging(false);
            state.drag = None;
            return;
        };
        let pointer = self.axis.coordinate(position);
        if geometry.travel > 0. {
            // T071 decision 4: one pointer pixel maps to max / thumb travel.
            // Read current offset each time; no independently retained position.
            self.source.set_offset(
                self.axis,
                geometry.offset + (pointer - drag.pointer) * geometry.maximum / geometry.travel,
            );
        }
        drag.pointer = pointer;
    }

    pub fn element(&self, style: UiStyle) -> impl IntoElement {
        let prepaint = self.clone();
        let bar = self.clone();
        let rem = style.metrics.rem_pixels(1.);
        canvas(
            move |overlay, window, _| {
                // The preceding owner's prepaint has resolved scroll_to_item,
                // changed content sizes and clamping in this very frame.
                let geometry = Geometry::read(&prepaint.source, prepaint.axis, overlay, rem);
                geometry.map(|geometry| {
                    let hitbox = window
                        .insert_hitbox(geometry.track, HitboxBehavior::BlockMouseExceptScroll);
                    (geometry, hitbox)
                })
            },
            move |overlay, prepared, window, _| {
                let Some((geometry, hitbox)) = prepared else {
                    bar.clear();
                    return;
                };
                let dragging = bar.state.borrow().drag.is_some();
                let hovered = hitbox.is_hovered(window)
                    && geometry.thumb_hit.contains(&window.mouse_position());
                let thumb_token = if hovered || dragging {
                    Token::ScrollbarThumbHoverBackground
                } else {
                    Token::ScrollbarThumbBackground
                };
                let frame = ScrollbarFrame {
                    track: geometry.track,
                    thumb_hit: geometry.thumb_hit,
                    thumb: geometry.thumb,
                    viewport: geometry.viewport,
                    content: geometry.viewport + geometry.maximum,
                    offset: geometry.offset,
                    border_width: px(style.metrics.line()),
                    thumb_token,
                    thumb_background: style.theme.color(thumb_token),
                    thumb_border: style.theme.color(Token::ScrollbarThumbBorder),
                    track_background: style.theme.color(Token::ScrollbarTrackBackground),
                    track_border: style.theme.color(Token::ScrollbarTrackBorder),
                    dragging,
                };
                for (bounds, background, border) in [
                    (frame.track, frame.track_background, frame.track_border),
                    (frame.thumb, frame.thumb_background, frame.thumb_border),
                ] {
                    window.paint_quad(quad(
                        bounds,
                        px(0.),
                        background,
                        frame.border_width,
                        border,
                        BorderStyle::Solid,
                    ));
                }
                {
                    let mut state = bar.state.borrow_mut();
                    state.frame = Some(frame);
                    state.hovered = hovered;
                }
                let down_bar = bar.clone();
                let down_hitbox = hitbox.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase != DispatchPhase::Bubble
                        || event.button != MouseButton::Left
                        || !down_hitbox.is_hovered(window)
                    {
                        return;
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                    if let Some(current) =
                        Geometry::read(&down_bar.source, down_bar.axis, overlay, rem)
                    {
                        if current.thumb_hit.contains(&event.position) {
                            down_bar.source.set_dragging(true);
                            down_bar.state.borrow_mut().drag = Some(Drag {
                                pointer: down_bar.axis.coordinate(event.position),
                            });
                        } else {
                            let direction = if down_bar.axis.coordinate(event.position)
                                < down_bar.axis.coordinate(current.thumb_hit.origin)
                            {
                                -1.
                            } else {
                                1.
                            };
                            down_bar.source.set_offset(
                                down_bar.axis,
                                current.offset + direction * current.viewport,
                            );
                        }
                        window.refresh();
                    }
                });
                let move_bar = bar.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    if move_bar.state.borrow().drag.is_some() {
                        if event.pressed_button == Some(MouseButton::Left) {
                            move_bar.drag_to(event.position, overlay, rem);
                            cx.stop_propagation();
                        } else {
                            move_bar.source.set_dragging(false);
                            move_bar.state.borrow_mut().drag = None;
                        }
                        window.refresh();
                    } else {
                        let hovered = hitbox.is_hovered(window)
                            && geometry.thumb_hit.contains(&event.position);
                        if move_bar.state.borrow().hovered != hovered {
                            move_bar.state.borrow_mut().hovered = hovered;
                            window.refresh();
                        }
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture
                        && event.button == MouseButton::Left
                        && bar.state.borrow().drag.is_some()
                    {
                        bar.drag_to(event.position, overlay, rem);
                        bar.source.set_dragging(false);
                        bar.state.borrow_mut().drag = None;
                        cx.stop_propagation();
                        window.refresh();
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

#[cfg(test)]
#[path = "scrollbar_tests.rs"]
mod tests;
