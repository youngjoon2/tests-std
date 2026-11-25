// Assertions may panic in this test-only module.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use super::*;
use crate::UiAppearance;
use gpui::{AppContext, Context, Entity, Render, TestAppContext, VisualTestContext, Window, size};

const MS: u64 = 1_000_000;
const S: u64 = 1_000_000_000;

/// The axis rule by hand values: proportional places are `length / span` of the track, the lead
/// moves the origin to 1500, and the rounding is to the nearest place. Catches a span that is
/// not the longest length, an origin that ignores the lead, and truncation instead of rounding.
#[test]
fn a_proportional_axis_places_each_length_at_its_share_of_the_span() {
    let axis = Axis::new([200 * MS, S, 3 * S], false);
    assert_eq!(axis.scale(), Scale::Proportional);
    assert_eq!(
        (axis.span(), axis.shortest(), axis.origin()),
        (3 * S, 200 * MS, 0)
    );
    assert_eq!(
        [0, 200 * MS, S, 3 * S].map(|length| axis.place(length)),
        [0, 667, 3_333, 10_000]
    );
    let lead = Axis::new([200 * MS, S, 3 * S], true);
    assert_eq!(lead.origin(), 1_500);
    // 1500 + 8500 / 3 = 4333.3; 1500 + 8500 / 15 = 2066.7.
    assert_eq!(
        [0, 200 * MS, S, 3 * S].map(|length| lead.place(length)),
        [1_500, 2_067, 4_333, 10_000]
    );
}

/// The axis turns logarithmic when the span is more than 50 times the shortest nonzero length:
/// 1 ms against 10 s stands at `ln 2 / ln 10001` = 0.07526 of the track, not at 0.0001. Catches a
/// threshold off by one, a scale that does not switch, and a logarithm without the `1 +` (which
/// would put 0 at minus infinity and the shortest length at 0).
#[test]
fn past_fifty_times_the_axis_is_logarithmic_and_keeps_order_and_zero() {
    assert_eq!(Axis::new([1, 50], false).scale(), Scale::Proportional);
    assert_eq!(Axis::new([1, 51], false).scale(), Scale::Logarithmic);
    let axis = Axis::new([MS, 10 * S], false);
    assert_eq!(axis.scale(), Scale::Logarithmic);
    assert_eq!(axis.place(0), 0);
    assert_eq!(axis.place(MS), 753);
    // ln(1 + 1000) / ln(10001) = 6.90875 / 9.21044 = 0.75010.
    assert_eq!(axis.place(S), 7_501);
    assert_eq!(axis.place(10 * S), 10_000);
    assert_eq!(axis.place(20 * S), 10_000);
    // Zero lengths do not count as the shortest: the axis of 0 and 1 s is proportional.
    assert_eq!(Axis::new([0, S], false).scale(), Scale::Proportional);
    for (scale, english, korean) in [
        (Scale::Proportional, "Proportional axis", "비례 축"),
        (Scale::Logarithmic, "Logarithmic axis", "로그 축"),
    ] {
        assert_eq!(scale.label(crate::UiLanguage::English), english);
        assert_eq!(scale.label(crate::UiLanguage::Korean), korean);
    }
}

/// Without a nonzero length every length stands at the origin: no span is invented. A lane that
/// starts in the lead starts at 0 and its interval at the origin; an end before the start stands
/// at the start.
#[test]
fn shapes_keep_the_lead_the_part_before_the_start_and_no_invented_span() {
    let empty = Axis::new([0, 0], true);
    assert_eq!(empty.span(), 0);
    assert_eq!(empty.place(5 * S), 1_500);
    let axis = Axis::new([200 * MS, S, 3 * S], true);
    assert_eq!(
        axis.shape(LaneStart::Lead, 3 * S),
        LaneShape {
            origin: 1_500,
            start: 0,
            end: 10_000,
            lead: true
        }
    );
    assert_eq!(
        axis.shape(LaneStart::At(200 * MS), S),
        LaneShape {
            origin: 1_500,
            start: 2_067,
            end: 4_333,
            lead: false
        }
    );
    assert_eq!(axis.shape(LaneStart::At(S), 200 * MS).end, 4_333);
}

struct Lanes {
    appearance: Entity<UiAppearance>,
}

impl Render for Lanes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let row = |key: &'static str, shape: LaneShape| {
            div()
                .w_full()
                .h(px(style.metrics.row_height()))
                .child(lane_track(key.into(), shape, style))
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(row(
                "delayed",
                LaneShape {
                    origin: 1_500,
                    start: 2_500,
                    end: 5_000,
                    lead: false,
                },
            ))
            .child(row(
                "sent",
                LaneShape {
                    origin: 1_500,
                    start: 0,
                    end: 10_000,
                    lead: true,
                },
            ))
            .child(length_chip("200 ms ━ 1 s".into(), style))
    }
}

/// The parts are painted at the shares of the shape on the parent's width (1000 px here): the
/// delayed lane's dashed part from 150 to 250 px, its start mark at 250 px and its bar to 500 px;
/// the lane that starts in the lead has the hatched lead from 0 to 150 px and its bar from 150 px
/// to the end. Catches a part placed by a computation in the render, a bar drawn from the start
/// mark of a lane that starts in the lead, and a lead drawn on a delayed lane.
#[gpui::test]
fn the_parts_are_painted_at_the_shares_of_the_shape(cx: &mut TestAppContext) {
    let window = cx.open_window(size(px(1000.), px(200.)), |window, cx| {
        let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
        Lanes { appearance }
    });
    let mut cx = VisualTestContext::from_window(window.into(), cx);
    cx.update(|window, cx| window.draw(cx).clear(cx));
    fn span(cx: &mut VisualTestContext, selector: &'static str) -> (f32, f32) {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} not painted"));
        (
            f32::from(bounds.left()).round(),
            f32::from(bounds.right()).round(),
        )
    }
    assert_eq!(span(&mut cx, "lane-before:delayed"), (150., 250.));
    assert_eq!(span(&mut cx, "lane-bar:delayed"), (250., 500.));
    assert_eq!(span(&mut cx, "lane-start:delayed").0, 250.);
    assert_eq!(span(&mut cx, "lane-lead:sent"), (0., 150.));
    assert_eq!(span(&mut cx, "lane-bar:sent"), (150., 1000.));
    assert_eq!(span(&mut cx, "lane-start:sent").0, 0.);
    assert!(cx.debug_bounds("lane-lead:delayed").is_none());
    assert!(cx.debug_bounds("lane-before:sent").is_none());
    assert!(cx.debug_bounds("text:200 ms ━ 1 s").is_some());
}
