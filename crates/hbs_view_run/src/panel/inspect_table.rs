use super::RunPanel;
use gpui::{Div, Pixels, SharedString, Window, div, prelude::*, px, relative};
use hbs_ui::{
    TruncatedLabel, UiStyle,
    metrics::{CODE_FONT_FAMILY, FONT_FAMILY},
    theme::Token,
};

/// Only the bounded halt sample is shown here. An arbitrary user value may elide at the
/// cap; its full reading stays in the tooltip. Shorter fields keep their natural widths.
fn text_width(
    text: &SharedString,
    family: &'static str,
    size: Pixels,
    cap: Pixels,
    window: &Window,
) -> Pixels {
    if text.chars().nth(128).is_some() {
        return cap;
    }
    let run = gpui::TextRun {
        len: text.len(),
        font: gpui::font(family),
        ..Default::default()
    };
    px(f32::from(
        window
            .text_system()
            .shape_line(text.clone(), size, &[run], None)
            .width,
    )
    .ceil())
    .min(cap)
}

impl RunPanel {
    pub(super) fn inspect_table(&mut self, style: UiStyle, window: &Window) -> Div {
        let lang = style.language;
        let headers = [
            lang.label("Reading", "읽기"),
            lang.label("Value", "값"),
            lang.label("Origin", "출처"),
            lang.label("Source", "원천"),
            lang.label("Clock", "시계"),
        ];
        let metrics = style.metrics;
        let gap = metrics.scaled_px(9.);
        let unknown: SharedString = lang.label("Unknown", "알 수 없음").into();
        let widths = if let Some((_, _, widths)) = self
            .inspect_widths
            .filter(|(l, m, _)| *l == lang && *m == metrics)
        {
            widths
        } else {
            let cap = px(metrics.rem_pixels(28.));
            let body = px(metrics.body_size());
            let mut widths = headers.map(|h| {
                text_width(
                    &h.into(),
                    FONT_FAMILY,
                    px(metrics.secondary_size()),
                    cap,
                    window,
                )
            });
            for reading in &self.inspection.readings {
                for (j, text) in reading.iter().enumerate() {
                    let (family, size) = if j == 1 {
                        (CODE_FONT_FAMILY, px(metrics.content_font_size()))
                    } else {
                        (FONT_FAMILY, body)
                    };
                    widths[j] = widths[j].max(text_width(text, family, size, cap, window));
                }
            }
            if !self.inspection.unknown_targets.is_empty() {
                for j in [1, 2, 3, 4] {
                    let text = if j == 3 {
                        &self.inspection.target_source
                    } else {
                        &unknown
                    };
                    widths[j] = widths[j].max(text_width(text, FONT_FAMILY, body, cap, window));
                }
            }
            for (_, key) in &self.inspection.unknown_targets {
                widths[0] = widths[0].max(text_width(key, FONT_FAMILY, body, cap, window));
            }
            // A gutter between each pair plus one DIP for independent layout/painter rounding.
            let widths = widths.map(|width| f32::from(width + gap + px(1.)));
            self.inspect_widths = Some((lang, metrics, widths));
            widths
        };
        let total = widths.iter().sum::<f32>();
        let cell = |j: usize| div().min_w_0().w(relative(widths[j] / total)).pr(gap);
        let row = || {
            div()
                .flex()
                .items_center()
                .w_full()
                .h(px(metrics.row_height()))
                .border_b_1()
                .border_color(style.theme.color(Token::BorderVariant))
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
                    .pb(px(metrics.rem_pixels(0.5)))
                    .child(table),
            )
            .child(self.inspection_bar.element(style))
    }
}
