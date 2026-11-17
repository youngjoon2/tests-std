use crate::{DiagramRow, DiagramRowKind, Graphic};
use gpui::{AnyElement, App, Bounds, Entity, Pixels, SharedString, canvas, div, prelude::*, px};
use hbs_ui::{
    StatusLabel, StatusTone, TruncatedLabel, UiAppearance, UiStyle, icons::Icon, theme::Token,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// What this view submitted to GPUI, not an OS screenshot or window inspection.
#[derive(Clone, Debug)]
pub struct RowPaint {
    pub index: usize,
    pub row: DrawnRow,
    pub bounds: Bounds<Pixels>,
}

/// Only submitted row content; never retains the potentially large provenance
/// arrays. A frame can therefore be retired in O(visible rows).
#[derive(Clone, Debug)]
pub struct DrawnRow {
    pub kind: DiagramRowKind,
    pub title: SharedString,
    pub command: Option<SharedString>,
    pub description: Option<SharedString>,
    pub annotation: SharedString,
    pub ordinal: Option<usize>,
    pub axis: Option<(SharedString, SharedString)>,
    pub graphics: Vec<Graphic>,
}
impl From<&DiagramRow> for DrawnRow {
    fn from(row: &DiagramRow) -> Self {
        Self {
            kind: row.kind,
            title: row.title.clone(),
            command: row.command.clone(),
            description: row.description.clone(),
            annotation: row.annotation.clone(),
            ordinal: row.ordinal,
            axis: row.axis.clone(),
            graphics: row.graphics.clone(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct DiagramFrame {
    pub status: Vec<SharedString>,
    pub rows: Vec<RowPaint>,
}

pub(crate) fn row(
    index: usize,
    row: Arc<DiagramRow>,
    style: UiStyle,
    appearance: Entity<UiAppearance>,
    frame: Rc<RefCell<DiagramFrame>>,
    highlighted: bool,
) -> AnyElement {
    // T066 layout choice: one kit-height line per item, 8rem identity, 12rem
    // command, 12rem Description, remaining width for the independent diagram.
    // All dimensions scale with the kit metrics; these are not runner timings.
    let rem = |value| px(style.metrics.rem_pixels(value));
    let mut content = div()
        .relative()
        .flex()
        .items_center()
        .gap(px(style.metrics.space()))
        .size_full()
        .min_w_0()
        .overflow_hidden()
        .border_l(px(if highlighted { 3. } else { 1. }))
        .border_color(style.theme.color(if highlighted {
            Token::TextAccent
        } else {
            Token::BorderVariant
        }));
    if matches!(row.kind, DiagramRowKind::TestCase | DiagramRowKind::Slot) {
        content = content.bg(style.theme.color(if row.kind == DiagramRowKind::TestCase {
            Token::PanelBackground
        } else {
            Token::EditorSubheaderBackground
        }));
    }
    let title_width = if row.command.is_some() { 8. } else { 12. };
    content = content.child(div().flex().w(rem(title_width)).flex_shrink_0().child(
        TruncatedLabel::new(("row-title", index), row.title.clone(), appearance.clone()),
    ));
    if let Some(command) = &row.command {
        content = content.child(
            div().flex().w(rem(12.)).min_w_0().child(
                TruncatedLabel::new(("command", index), command.clone(), appearance.clone())
                    .content_style(true),
            ),
        );
    }
    if let Some(description) = &row.description {
        content = content.child(
            div()
                .id(("description-cell", index))
                .debug_selector(move || format!("diagram-description-{index}"))
                .flex()
                .w(rem(12.))
                .min_w_0()
                .child(
                    TruncatedLabel::new(
                        ("description", index),
                        description.clone(),
                        appearance.clone(),
                    )
                    .content_style(true)
                    .color(Token::TextMuted),
                ),
        );
    }
    if row.warning
        && let Ok(label) = StatusLabel::new(
            "미확정",
            Icon::Warning,
            StatusTone::Warning,
            appearance.clone(),
        )
    {
        content = content.child(label);
    }
    if let Some((start, end)) = &row.axis {
        let evidence_shape = row
            .graphics
            .iter()
            .find(|graphic| matches!(graphic, Graphic::Reception { .. } | Graphic::NearEnd { .. }));
        let center = match evidence_shape {
            Some(graphic) => symbol(graphic, style),
            None => div()
                .w(rem(5.))
                .h(px(1.))
                .bg(style.theme.color(Token::BorderVariant))
                .into_any_element(),
        };
        content = content.child(
            div()
                .flex()
                .items_center()
                .w(rem(17.))
                .flex_shrink_0()
                .child(
                    TruncatedLabel::new(("axis-start", index), start.clone(), appearance.clone())
                        .content_style(true),
                )
                .child(center)
                .child(
                    TruncatedLabel::new(("axis-end", index), end.clone(), appearance.clone())
                        .content_style(true),
                ),
        );
    }
    for graphic in &row.graphics {
        if !matches!(graphic, Graphic::Reception { .. } | Graphic::NearEnd { .. }) {
            content = content.child(symbol(graphic, style));
        }
    }
    content = content.child(
        TruncatedLabel::new(("annotation", index), row.annotation.clone(), appearance)
            .content_style(true),
    );
    let submitted = DrawnRow::from(row.as_ref());
    content
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, _, _| {
                    frame.borrow_mut().rows.push(RowPaint {
                        index,
                        row: submitted.clone(),
                        bounds,
                    });
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}

fn symbol(graphic: &Graphic, style: UiStyle) -> AnyElement {
    // 문서 03 §2·§4: interval, point, and data connection are different shapes.
    // 5rem is a glyph area, never a scale converting duration to pixels. The
    // state point is qualitative near-end; no fabricated capture time is used.
    let line = style.theme.color(Token::TextAccent);
    let rem = |value| px(style.metrics.rem_pixels(value));
    let root = div()
        .flex()
        .items_center()
        .justify_between()
        .w(rem(5.))
        .flex_shrink_0();
    match graphic {
        Graphic::Reception { .. } => root
            .h(rem(0.6))
            .border_t(px(2.))
            .border_l(px(1.))
            .border_r(px(1.))
            .border_color(line)
            .into_any_element(),
        Graphic::NearEnd { .. } => root
            .child(
                div()
                    .flex_1()
                    .h(px(1.))
                    .bg(style.theme.color(Token::BorderVariant)),
            )
            .child("◇")
            .child(div().w(rem(0.25)))
            .into_any_element(),
        Graphic::StoredConnection => root
            .child("□")
            .child(div().flex_1().h(px(1.)).bg(line))
            .child("?")
            .into_any_element(),
        Graphic::DirectWait { .. } => root
            .h(rem(0.85))
            .border(px(1.))
            .border_color(line)
            .bg(style.theme.color(Token::InfoBackground))
            .into_any_element(),
        Graphic::ConditionalWait { .. } => root
            .children((0..8).map(|_| div().w(rem(0.4)).h(px(2.)).bg(line)))
            .child("|")
            .into_any_element(),
    }
}

pub(crate) fn detail_line(
    index: usize,
    text: SharedString,
    appearance: Entity<UiAppearance>,
    _cx: &mut App,
) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .child(TruncatedLabel::new(("detail", index), text, appearance).content_style(true))
        .into_any_element()
}
