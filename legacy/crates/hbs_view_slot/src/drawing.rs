use crate::presentation::{SlotRow, SlotRowKind};
use gpui::{AnyElement, Bounds, Entity, Pixels, SharedString, canvas, div, prelude::*, px};
use hbs_ui::{
    StatusLabel, StatusTone, TruncatedLabel, UiAppearance, UiStyle, icons::Icon, theme::Token,
};
use std::{cell::RefCell, rc::Rc, sync::Arc};

/// Records only text actually submitted by this view, never desktop pixels.
#[derive(Clone, Debug)]
pub struct DrawnRow {
    pub kind: SlotRowKind,
    pub title: SharedString,
    pub annotation: SharedString,
    pub command: Option<SharedString>,
    pub params: Option<SharedString>,
    pub window_time: Option<SharedString>,
    pub description: Option<SharedString>,
    pub raw: Option<SharedString>,
    pub cause_lines: Arc<[SharedString]>,
}
#[derive(Clone, Debug)]
pub struct RowPaint {
    pub index: usize,
    pub row: DrawnRow,
    pub highlighted: bool,
    pub collapsed: bool,
    pub bounds: Bounds<Pixels>,
}
#[derive(Clone, Debug, Default)]
pub struct SlotFrame {
    pub status: Vec<SharedString>,
    pub rows: Vec<RowPaint>,
}

/// Fixed headings use the same column proportions as data cells.
pub(crate) fn columns(style: UiStyle, appearance: Entity<UiAppearance>) -> AnyElement {
    let mut row = div()
        .flex()
        .items_center()
        .min_w_0()
        .overflow_hidden()
        .flex_shrink_0()
        .h(px(style.metrics.row_height()))
        .gap(px(style.metrics.space()))
        .pl(px(style.metrics.rem_pixels(2.)))
        .pr(px(style.metrics.space()))
        .bg(style.theme.color(Token::EditorSubheaderBackground))
        .child(
            div()
                .flex()
                .min_w_0()
                .w(px(style.metrics.rem_pixels(8.)))
                .flex_shrink_0()
                .child(TruncatedLabel::new(
                    "slot-column-line",
                    "줄",
                    appearance.clone(),
                )),
        );
    for (name, width) in [
        ("Command", 10.),
        ("Params", 14.),
        ("WindowTime", 7.),
        ("Description", 14.),
        ("분류 · 계획 · 읽힘", 20.),
    ] {
        row = row.child(
            div()
                .flex()
                .min_w_0()
                .flex_grow(1.)
                .flex_basis(px(style.metrics.rem_pixels(width)))
                .child(TruncatedLabel::new(name, name, appearance.clone())),
        );
    }
    row.into_any_element()
}

pub(crate) fn row(
    index: usize,
    row: Arc<SlotRow>,
    style: UiStyle,
    appearance: Entity<UiAppearance>,
    frame: Rc<RefCell<SlotFrame>>,
    flags: (bool, bool),
    owner: gpui::WeakEntity<crate::SlotPanel>,
) -> AnyElement {
    let (highlighted, collapsed) = flags;
    let annotation = if row.kind == SlotRowKind::Slot && collapsed {
        row.collapsed_annotation.clone()
    } else {
        row.annotation.clone()
    };
    let submitted = DrawnRow {
        kind: row.kind,
        title: row.title.clone(),
        annotation: annotation.clone(),
        command: row.command.clone(),
        params: row.params.clone(),
        window_time: row.window_time.clone(),
        description: row.description.clone(),
        raw: row.raw.clone(),
        cause_lines: row.cause_lines.clone(),
    };
    // T077 decision 3: all rows use kit row_height; only visible cells are built.
    // Indent 1rem / 2rem expresses TC → slot → row. The 8:10:14:7:14:20
    // relative column widths are UI layout choices, not timing/configuration.
    let mut content = div()
        .relative()
        .flex()
        .items_center()
        .size_full()
        .min_w_0()
        .overflow_hidden()
        .gap(px(style.metrics.space()))
        .pr(px(style.metrics.space()))
        .pl(px(style.metrics.rem_pixels(match row.kind {
            SlotRowKind::TestCase | SlotRowKind::Unplaced => 0.,
            SlotRowKind::Slot => 1.,
            SlotRowKind::Row => 2.,
            SlotRowKind::Param | SlotRowKind::ParamEnd => 3.,
        })))
        // ux §9: reserve the highlight rail so selection cannot shift cells.
        .border_l(px(3.))
        .border_b(px(style.metrics.line()))
        .border_color(style.theme.color(if highlighted {
            Token::TextAccent
        } else {
            Token::BorderVariant
        }));
    if matches!(row.kind, SlotRowKind::TestCase | SlotRowKind::Slot) {
        content = content.bg(style.theme.color(if row.kind == SlotRowKind::TestCase {
            Token::PanelBackground
        } else {
            Token::EditorSubheaderBackground
        }));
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
    content = content.child(
        div()
            .flex()
            .min_w_0()
            .w(px(style.metrics.rem_pixels(8.)))
            .flex_shrink_0()
            .child(TruncatedLabel::new(
                ("slot-title", index),
                row.title.clone(),
                appearance.clone(),
            )),
    );
    for (name, value, width) in [
        ("command", &row.command, 10.),
        ("params", &row.params, 14.),
        ("window-time", &row.window_time, 7.),
        ("description", &row.description, 14.),
    ] {
        if let Some(value) = value {
            let owner = owner.clone();
            let kind = row.kind;
            let expected = row.clone();
            content = content.child(
                div()
                    .id((name, index))
                    .debug_selector(move || format!("slot-{name}-{index}"))
                    .flex()
                    .min_w_0()
                    .flex_grow(1.)
                    .flex_basis(px(style.metrics.rem_pixels(width)))
                    .child(
                        TruncatedLabel::new((name, index), value.clone(), appearance.clone())
                            .content_style(true),
                    )
                    .on_click(move |event, window, cx| {
                        if event.click_count() != 2 {
                            return;
                        }
                        let _ = owner.update(cx, |panel, cx| {
                            if !panel
                                .visible()
                                .and_then(|visible| visible.rows.get(index).cloned())
                                .is_some_and(|current| Arc::ptr_eq(&current, &expected))
                            {
                                return;
                            }
                            panel.choose_index(index, window, cx);
                            use crate::panel::editing::EditIntent;
                            match (kind, name) {
                                (SlotRowKind::Row, "params") => panel.toggle_params(window, cx),
                                (SlotRowKind::Row, "command") | (SlotRowKind::Param, "params") => {
                                    panel.edit_selected(EditIntent::Primary, window, cx)
                                }
                                (SlotRowKind::Row, "window-time")
                                | (SlotRowKind::Param, "command") => {
                                    panel.edit_selected(EditIntent::Secondary, window, cx)
                                }
                                (SlotRowKind::Row, "description") => {
                                    panel.edit_selected(EditIntent::Description, window, cx)
                                }
                                _ => {}
                            }
                        });
                    }),
            );
        }
    }
    if let Some(raw) = &row.raw {
        content = content.child(
            div().flex().flex_1().min_w_0().child(
                TruncatedLabel::new(("slot-raw", index), raw.clone(), appearance.clone())
                    .content_style(true),
            ),
        );
    }
    for (part, text) in row.cause_lines.iter().enumerate() {
        content = content.child(
            div().flex().flex_1().min_w_0().child(
                TruncatedLabel::new(("slot-causes", part), text.clone(), appearance.clone())
                    .content_style(true),
            ),
        );
    }
    content = content.child(
        div()
            .flex()
            .min_w_0()
            .flex_grow(1.)
            .flex_basis(px(style.metrics.rem_pixels(20.)))
            .child(
                TruncatedLabel::new(("slot-annotation", index), annotation, appearance)
                    .content_style(true)
                    .color(if row.warning {
                        Token::TextAccent
                    } else {
                        Token::TextMuted
                    }),
            ),
    );
    content
        .child(
            canvas(
                |_, _, _| {},
                move |bounds, _, _, _| {
                    frame.borrow_mut().rows.push(RowPaint {
                        index,
                        row: submitted.clone(),
                        highlighted,
                        collapsed,
                        bounds,
                    });
                },
            )
            .absolute()
            .size_full(),
        )
        .into_any_element()
}
