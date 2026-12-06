use super::RunPanel;
use gpui::{Div, SharedString, Window, div, prelude::*, px};
use hbs_ui::{TruncatedLabel, UiStyle, theme::Token};

/// The fixed columns of the readings table at the default UI size (review L13): reading,
/// origin, source and clock keep their width whatever the values are, and the value column takes
/// the rest, so a stop with a longer value moves no column. A longer word in a fixed column ends
/// in an ellipsis with the whole reading in the tooltip. Column widths, not spacing steps.
const READING_WIDTH: f32 = 160.;
const ORIGIN_WIDTH: f32 = 96.;
const SOURCE_WIDTH: f32 = 112.;
const CLOCK_WIDTH: f32 = 96.;
/// The value column's least width before the table scrolls sideways.
const VALUE_MIN_WIDTH: f32 = 96.;

impl RunPanel {
    pub(super) fn inspect_table(&mut self, style: UiStyle, _window: &Window) -> Div {
        let lang = style.language;
        let headers = [
            lang.label("Reading", "읽기"),
            lang.label("Value", "값"),
            lang.label("Origin", "출처"),
            lang.label("Source", "원천"),
            lang.label("Clock", "시계"),
        ];
        let metrics = style.metrics;
        let gap = metrics.gap(hbs_ui::metrics::Space::Gap);
        let unknown: SharedString = lang.label("Unknown", "알 수 없음").into();
        let fixed = [
            metrics.scaled_px(READING_WIDTH),
            metrics.scaled_px(VALUE_MIN_WIDTH),
            metrics.scaled_px(ORIGIN_WIDTH),
            metrics.scaled_px(SOURCE_WIDTH),
            metrics.scaled_px(CLOCK_WIDTH),
        ];
        let total = fixed.iter().map(|w| f32::from(*w)).sum::<f32>();
        let cell = |j: usize| {
            let cell = div()
                .debug_selector(move || format!("inspect-column-{j}"))
                .min_w_0()
                .pr(gap);
            if j == 1 {
                cell.flex_1()
            } else {
                cell.flex_none().w(fixed[j])
            }
        };
        // The rows carry no rules of their own, so the rules of the summary column beside the
        // table are the only horizontal lines of the panel (review L9).
        let row = || {
            div()
                .flex()
                .items_center()
                .w_full()
                .h(px(metrics.row_height()))
        };
        let table = div()
            .w_full()
            .min_w(px(total))
            .child(
                style
                    .table_header(hbs_ui::table::TableHeaderStyle::Readings)
                    .children(
                        headers
                            .into_iter()
                            .enumerate()
                            .map(|(j, h)| cell(j).child(hbs_ui::painted_text(h))),
                    ),
            )
            .children(
                self.inspection
                    .readings
                    .iter()
                    .enumerate()
                    .map(|(i, cells)| {
                        let full = &self.inspection.lines[self.inspection.first_reading + i].0;
                        row().children(cells.iter().enumerate().map(|(j, text)| {
                            let label = TruncatedLabel::new(
                                ("inspect-cell", 5 * i + j),
                                text.clone(),
                                self.appearance.clone(),
                            )
                            .with_tooltip(full.clone());
                            cell(j).child(if j == 1 { label.code() } else { label })
                        }))
                    }),
            )
            .children(self.inspection.unknown_targets.iter().map(|(i, key)| {
                row()
                    .child(cell(0).child(TruncatedLabel::new(
                        ("inspect-target", *i),
                        key.clone(),
                        self.appearance.clone(),
                    )))
                    .children((1..5).map(|j| {
                        let text = if j == 3 {
                            self.inspection.target_source.clone()
                        } else {
                            unknown.clone()
                        };
                        let label = TruncatedLabel::new(
                            ("inspect-target-value", i * 5 + j),
                            text,
                            self.appearance.clone(),
                        )
                        .with_tooltip(self.inspection.lines[*i].0.clone());
                        cell(j).child(if j == 3 {
                            label
                        } else {
                            label.color(Token::TextMuted)
                        })
                    }))
            }));
        div()
            .relative()
            .w_full()
            .min_w_0()
            .child(
                div()
                    .id("inspect-readings")
                    .debug_selector(|| "inspect-readings".into())
                    .w_full()
                    .overflow_x_scroll()
                    .track_scroll(&self.inspection_scroll)
                    .pb(metrics.gap(hbs_ui::metrics::Space::Gap))
                    .child(table),
            )
            .child(self.inspection_bar.element(style))
    }
}
