// The floating list follows the kit's `../menu.rs` and the probe of `hbs_ui.md` 28.13, adapted
// from https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/{deferred.rs,anchored.rs,uniform_list.rs,canvas.rs,div.rs} and
// crates/gpui/examples/popover.rs (Apache-2.0). See ../../NOTICE.md.
//! Drawing the editor's menu (contract 28, `hbs_ui.md` 28.6): a virtual list of the owner's
//! items attached below the caret place `anchor` (above it when there is no room below), drawn
//! after the rest of the window so that the editor's bounds do not clip it, and pushed inside
//! the window. The help of the active item is a box beside the list, right of it or, when
//! there is no room there, left of it. The list takes no focus: a press on it keeps the focus
//! in the text and does not reach the text under it; a press outside it closes it.
//!
//! The rows shown, the widths and the row layout are [출발점]: eight rows of the kit's row
//! height, the kit's menu width for the list and for the help box, the label, then the detail
//! in the muted colour, then the note with the warning icon at the end of the row.
use super::{DocumentEditor, EditorMenuFrame, EditorMenuRowFrame, MENU_LEFT_OUT, MenuItem};
use crate::{TruncatedLabel, UiStyle, icons::Icon, metrics::FONT_FAMILY, theme::Token};
use gpui::{
    Anchor, AnyElement, App, Bounds, Context, MouseButton, MouseDownEvent, Pixels, Window,
    anchored, canvas, deferred, div, point, prelude::*, px, uniform_list,
};
use std::ops::Range;

/// The rows the list shows before it scrolls ([출발점]; the kit's `Menu` shows eight).
const MENU_VISIBLE_ROWS: usize = 8;

/// The menu, or `None` when none is shown or its anchor's row was not painted in the paint
/// before. Records the caret bounds it was attached at, so that a paint that moves them draws
/// again.
pub(super) fn menu(
    editor: &mut DocumentEditor,
    style: UiStyle,
    window: &mut Window,
    cx: &mut Context<DocumentEditor>,
) -> Option<AnyElement> {
    let attach = editor
        .menu
        .as_ref()
        .and_then(|shown| editor.caret_bounds(shown.anchor));
    editor.view.menu_attach = attach;
    let Some(attach) = attach else {
        editor.menu_bar.clear();
        return None;
    };
    let shown = editor.menu.as_ref()?;
    let theme = style.theme;
    let metrics = style.metrics;
    let viewport = window.viewport_size();
    let gap = px(metrics.space());
    let width = px(metrics.menu_width()).min((viewport.width - gap * 2.).max(px(0.)));
    let row_height = px(metrics.row_height());
    let line = px(metrics.line());
    let list_height = row_height * shown.rows().min(MENU_VISIBLE_ROWS) as f32;
    let help = shown
        .menu
        .items
        .get(shown.active)
        .and_then(|item| item.help.clone());
    // Help goes right of the list; left of it when only that side has room.
    let help_left = help.is_some()
        && attach.left() + width + gap + width > viewport.width
        && attach.left() - gap - width >= px(0.);
    let entity = cx.entity();
    let frame = EditorMenuFrame {
        purpose: shown.menu.purpose,
        bounds: Bounds::default(),
        rows: Vec::new(),
        // A context menu whose items all cannot be chosen has no active item (28.18).
        active: shown.available(shown.active).then_some(shown.active),
        help: None,
        left_out: shown.menu.left_out,
    };
    let started = entity.clone();
    let start_record = canvas(
        move |_, _, cx| {
            // The text element prepainted in this frame before the deferred menu; a frame
            // that painted no row records no menu (28.4).
            started.update(cx, |editor, _| {
                if editor.view.painted {
                    editor.frame.menu = Some(frame.clone());
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_0();
    let list = style
        .floating(div())
        .id("editor-menu")
        .debug_selector(|| "editor-menu".to_owned())
        .occlude()
        .relative()
        .flex_shrink_0()
        .w(width)
        .h(list_height + line * 2.)
        .border(line)
        .border_color(theme.color(Token::Border))
        .bg(theme.color(Token::ElevatedSurfaceBackground))
        .overflow_hidden()
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(
            uniform_list(
                "editor-menu-rows",
                shown.rows(),
                cx.processor(DocumentEditor::menu_rows),
            )
            .track_scroll(&editor.menu_scroll)
            .w_full()
            .h(list_height),
        )
        .child(editor.menu_bar.element(style));
    let help = help.map(|text| {
        style
            .floating(div())
            .id("editor-menu-help")
            .debug_selector(|| "editor-menu-help".to_owned())
            .occlude()
            .relative()
            .flex_shrink_0()
            .w(width)
            .p(px(metrics.padding()))
            .border(line)
            .border_color(theme.color(Token::Border))
            .bg(theme.color(Token::ElevatedSurfaceBackground))
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                window.prevent_default();
                cx.stop_propagation();
            })
            .child(text)
    });
    let has_help = help.is_some();
    // The bounds of the list and of the help box, after their rows recorded themselves: the
    // children are the record's start, then the list and the help box in drawing order.
    let measured = entity.clone();
    let measure = move |bounds: Vec<Bounds<Pixels>>, _: &mut Window, cx: &mut App| {
        let (list, help) = match (help_left, has_help) {
            (true, true) => (bounds.get(2), bounds.get(1)),
            (false, true) => (bounds.get(1), bounds.get(2)),
            (_, false) => (bounds.get(1), None),
        };
        let (list, help) = (list.copied(), help.copied());
        measured.update(cx, |editor, _| {
            if let Some(menu) = &mut editor.frame.menu {
                if let Some(list) = list {
                    menu.bounds = list;
                }
                menu.help = help;
            }
        });
    };
    let mut content = div()
        .flex()
        .items_start()
        .gap(gap)
        .font_family(FONT_FAMILY)
        .text_size(px(metrics.ui_font_size()))
        .text_color(theme.color(Token::Text))
        .on_mouse_down_out(cx.listener(|editor, _: &MouseDownEvent, _, cx| {
            // The press does what it does outside the menu; the menu closes (28.6).
            editor.dismiss_menu(cx);
        }))
        .on_children_prepainted(measure)
        .child(start_record);
    let at = if help_left {
        content = content.children(help).child(list);
        Bounds::new(
            point(attach.left() - width - gap, attach.top()),
            attach.size,
        )
    } else {
        content = content.child(list).children(help);
        attach
    };
    Some(
        deferred(
            anchored()
                .anchor(Anchor::TopLeft)
                .attach(at, Anchor::BottomLeft)
                .snap_to_window_with_margin(gap)
                .child(content),
        )
        .priority(1)
        .into_any_element(),
    )
}

impl DocumentEditor {
    /// The rows of the list in `range`: items, and the last line `더 있음` that cannot be
    /// chosen. Only the rows the list shows are built.
    fn menu_rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let style = self.appearance.read(cx).snapshot();
        let Some(shown) = &self.menu else {
            return Vec::new();
        };
        let items = shown.menu.items.clone();
        let availability: Vec<bool> = range.clone().map(|index| shown.available(index)).collect();
        let active = shown.available(shown.active).then_some(shown.active);
        range
            .zip(availability)
            .map(|(index, available)| match items.get(index) {
                Some(item) => {
                    self.menu_item(index, item, Some(index) == active, available, style, cx)
                }
                None => left_out_row(style),
            })
            .collect()
    }

    fn menu_item(
        &self,
        index: usize,
        item: &MenuItem,
        active: bool,
        available: bool,
        style: UiStyle,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = style.theme;
        let metrics = style.metrics;
        let note = item.note.is_some();
        // An item that cannot be chosen (28.18): disabled text, its `쓸 수 없음` note muted
        // with the info icon, no hover.
        let (label_color, note_color, note_icon) = if available {
            (Token::Text, Token::Warning, Icon::Warning)
        } else {
            (Token::TextDisabled, Token::TextMuted, Icon::Info)
        };
        let recorded = cx.entity();
        div()
            .id(("editor-menu-item", index))
            .when(active, |row| {
                row.debug_selector(|| "editor-menu-active".to_owned())
            })
            .relative()
            .h(px(metrics.row_height()))
            .w_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .px(px(metrics.padding()))
            .overflow_hidden()
            .border(px(metrics.line()))
            .border_color(theme.color(if active {
                Token::BorderFocused
            } else {
                Token::BorderTransparent
            }))
            .bg(theme.color(if active {
                Token::GhostSelected
            } else {
                Token::GhostBackground
            }))
            .when(available, |row| {
                row.cursor_pointer()
                    .hover(move |row| row.bg(theme.color(Token::GhostHover)))
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |editor, event: &MouseDownEvent, window, cx| {
                    // Keep the focus in the text and the press away from it (28.13).
                    window.prevent_default();
                    cx.stop_propagation();
                    editor.menu_press(index, event.click_count, cx);
                }),
            )
            .child(
                TruncatedLabel::new(
                    ("editor-menu-label", index),
                    item.label.clone(),
                    self.appearance.clone(),
                )
                .color(label_color),
            )
            .children(item.detail.clone().map(|detail| {
                div()
                    .flex_shrink_0()
                    .max_w(px(metrics.menu_width() / 3.))
                    .overflow_hidden()
                    .text_color(theme.color(Token::TextMuted))
                    .child(detail)
            }))
            .children(item.note.clone().map(|note| {
                div()
                    .id(("editor-menu-note", index))
                    .debug_selector(move || format!("editor-menu-note-{index}"))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(metrics.space()))
                    .text_color(theme.color(note_color))
                    .child(note_icon.draw(theme, note_color, metrics))
                    .child(note)
            }))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        recorded.update(cx, |editor, _| {
                            if let Some(menu) = &mut editor.frame.menu {
                                menu.rows.push(EditorMenuRowFrame {
                                    index,
                                    bounds,
                                    note,
                                    available,
                                });
                            }
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .into_any_element()
    }
}

/// The last line of a menu that left items out (`ux.md` 4.8): muted, and a press on it does
/// nothing (it cannot be chosen) and does not reach the text.
fn left_out_row(style: UiStyle) -> AnyElement {
    let metrics = style.metrics;
    div()
        .id("editor-menu-left-out")
        .debug_selector(|| "editor-menu-left-out".to_owned())
        .h(px(metrics.row_height()))
        .w_full()
        .flex()
        .items_center()
        .px(px(metrics.padding()))
        .text_color(style.theme.color(Token::TextMuted))
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .child(crate::painted_text(MENU_LEFT_OUT.text(style.language)))
        .into_any_element()
}
