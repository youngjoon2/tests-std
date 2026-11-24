use crate::{MarkKind, MarkRecord, PlanInterval, TIMELINE};
use gpui::{AnyElement, Bounds, canvas, div, fill, point, prelude::*, px, size};
use hbs_plan::Lane;
use hbs_ui::{UiStyle, theme::Token};

pub(crate) fn interval_text(lang: hbs_ui::UiLanguage, span: PlanInterval) -> String {
    let mut label = hbs_workspace::plan_interval_text_in(
        span.anchor.shared(),
        span.length,
        crate::model_language(lang),
    );
    if span.anchor == crate::PlanAnchor::Window(hbs_plan::WindowAnchor::Action) {
        label.push_str(lang.label(" (from command to response)", " (동작 지령부터 응답까지)"));
    }
    label
}
pub(crate) fn mark_label(
    lang: hbs_ui::UiLanguage,
    mark: &MarkRecord,
    stop_line: Option<u32>,
) -> String {
    let kind = mark.kind;
    let word = match lang {
        hbs_ui::UiLanguage::Korean => TIMELINE
            .iter()
            .find_map(|(k, name, _)| (*k == kind).then_some(*name))
            .unwrap_or("이 버전이 모르는 값"),
        hbs_ui::UiLanguage::English => match kind {
            MarkKind::ActionTick => "Action",
            MarkKind::WaitGap => "Wait",
            MarkKind::WindowBar | MarkKind::Delay => "Window",
            MarkKind::AlwaysBand => "always",
            MarkKind::NeverHatch => "never",
            MarkKind::HoldMark => "for",
            MarkKind::ResourceLane => "Resource from start to stop",
        },
    };
    let mut label = match kind {
        MarkKind::Delay => lang.label("Window start delay", "창 시작 지연").to_owned(),
        _ => word.to_owned(),
    };
    if let Some(i) = mark.interval {
        label.push_str(&format!(" · {}", interval_text(lang, i)));
    }
    if let Some((slot, end)) = &mark.lane {
        label.push_str(&hbs_ui::ui_format!(
            lang,
            " · {} · {} · Anchor {} (start) · Slot {} · {}",
            " · {} · {} · 기준 {} (start) · 슬롯 {} · {}",
            lang.label("Plan", crate::PLAN_POSITION),
            lang.label("Relative", crate::PLAN_CLOCK),
            hbs_workspace::PlanAnchor::Action.label_in(crate::model_language(lang)),
            slot.0,
            match end {
                Lane::Held => hbs_schema::language::StatusWord::ReleasedByEngine
                    .label_with(lang.labels())
                    .into(),
                Lane::Stopped(at) => match stop_line {
                    Some(line) => hbs_ui::ui_format!(
                        lang,
                        "stop · File {} · Line {line}",
                        "stop · 파일 {} · 줄 {line}",
                        at.file
                    ),
                    None => hbs_ui::ui_format!(
                        lang,
                        "stop · File {} · Bytes {}..{}",
                        "stop · 파일 {} · 바이트 {}..{}",
                        at.file,
                        at.range.start,
                        at.range.end
                    ),
                },
            }
        ));
    }
    label
}

pub(crate) fn mark_element(mark: &MarkRecord, nodes: usize, style: UiStyle) -> AnyElement {
    let kind = mark.kind;
    let lane = mark.lane_span;
    let glyph = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let x = bounds.left();
            let y = bounds.top();
            let color = style.theme.color(Token::TextAccent);
            let mut rect = |left: f32, top: f32, w: f32, h: f32| {
                if w > 0. && h > 0. {
                    window.paint_quad(fill(
                        Bounds::new(point(x + px(left), y + px(top)), size(px(w), px(h))),
                        color,
                    ));
                }
            };
            let unit = style.metrics.space().max(1.);
            let middle = height / 2.;
            match kind {
                MarkKind::ActionTick => rect(unit, middle - unit, 1., 2. * unit),
                MarkKind::WaitGap => {
                    rect(unit, middle - unit / 2., 1., unit);
                    rect(width - unit, middle - unit / 2., 1., unit);
                }
                MarkKind::WindowBar => rect(unit, middle - unit / 2., width - 2. * unit, unit),
                MarkKind::Delay => {
                    let mut at = unit;
                    while at + unit < width {
                        rect(at, middle, unit, 1.);
                        at += 2. * unit;
                    }
                }
                MarkKind::AlwaysBand => rect(unit, middle - unit, width - 2. * unit, 2. * unit),
                MarkKind::NeverHatch => {
                    let mut at = unit;
                    while at + unit < width {
                        for d in 0..(unit as usize) {
                            rect(at + d as f32, middle + unit / 2. - d as f32, 1., 1.);
                        }
                        at += 2. * unit;
                    }
                }
                MarkKind::HoldMark => {
                    rect(unit, middle - 1., width - 2. * unit, 1.);
                    rect(unit, middle - unit, 1., unit);
                    rect(width - unit, middle - unit, 1., unit);
                }
                MarkKind::ResourceLane => {
                    let Some(lane) = lane else {
                        return;
                    };
                    let denom = nodes.max(1) as f32;
                    let left = width * lane.0 as f32 / denom;
                    let end = width * lane.1 as f32 / denom;
                    rect(left, middle, (end - left).max(1.), 2.);
                }
            }
        },
    )
    .w(px(style.metrics.space() * 16.))
    .h_full()
    .flex_shrink_0();
    div()
        .size_full()
        .flex()
        .items_center()
        .gap(px(style.metrics.space()))
        .child(glyph)
        .child(mark.label.to_string())
        .into_any_element()
}
