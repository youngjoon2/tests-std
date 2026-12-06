//! The three status items as `Render` entities (`hbstudio.md` 49.7; S2-CG plan 7.4 item 7,
//! G-9, OD-24). Each draws the lines the assembly prepared with the kit's `StatusLabel` (icon,
//! tone, words) and the kit's `Tooltip` (the full text); it computes nothing in `render`
//! (PF-1). Pressing an item, or `enter` or `space` while it has focus (the kit's button keys),
//! tells the assembly, which decides what that does (49.7: the settings item opens the
//! settings window, the message item marks its notice seen).

use gpui::{
    App, Context, EventEmitter, FocusHandle, IntoElement, KeyDownEvent, MouseButton, Render,
    Window, div, prelude::*, px,
};
use hbs_ui::{StatusLabel, Tooltip, UiAppearance, focus_handle, theme::Token};

use crate::status::StatusLine;

/// Which of the three items a view is (`STATUS_ITEMS`, in that order).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Item {
    Document,
    Settings,
    Message,
    /// The waiting and time signals (package UXR-FLOW), registered after the three.
    Signals,
}

impl Item {
    /// The three of `STATUS_ITEMS`, in that order.
    pub(crate) const ALL: [Item; 3] = [Item::Document, Item::Settings, Item::Message];

    /// The item's element id.
    const fn element_id(self) -> &'static str {
        match self {
            Item::Document => "hbstudio-status-document",
            Item::Settings => "hbstudio-status-settings",
            Item::Message => "hbstudio-status-message",
            Item::Signals => "hbstudio-status-signals",
        }
    }
}

/// The item was pressed, or activated with a key while it had focus: the line pressed, the
/// first for a key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ItemActivated {
    pub line: usize,
}

/// One status item of the main window: the lines it shows, nothing when it has none.
pub(crate) struct StatusItemView {
    item: Item,
    lines: Vec<StatusLine>,
    appearance: gpui::Entity<UiAppearance>,
    focus: FocusHandle,
}

impl EventEmitter<ItemActivated> for StatusItemView {}

impl StatusItemView {
    /// An empty item drawn with `appearance`.
    pub(crate) fn new(
        item: Item,
        appearance: gpui::Entity<UiAppearance>,
        cx: &mut Context<Self>,
    ) -> StatusItemView {
        StatusItemView {
            item,
            lines: Vec::new(),
            appearance,
            focus: focus_handle(0, cx),
        }
    }

    /// Shows `lines` from the next frame on. Called when they change, never in `render`.
    pub(crate) fn set_lines(&mut self, lines: Vec<StatusLine>, cx: &mut Context<Self>) {
        if self.lines != lines {
            self.lines = lines;
            cx.notify();
        }
    }
}

impl Render for StatusItemView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.appearance.read(cx).snapshot();
        let metrics = style.metrics;
        let theme = style.theme;
        let id = self.item.element_id();
        let mut row = div()
            .id(id)
            .debug_selector(move || id.to_owned())
            .flex()
            .items_center()
            .h_full()
            .text_size(px(metrics.secondary_size()))
            .gap(px(metrics.space()))
            .border(px(metrics.line()))
            .border_color(theme.color(Token::BorderTransparent));
        if self.lines.is_empty() {
            return row;
        }
        let focus = self.focus.clone();
        row = row
            .track_focus(&self.focus)
            .focus_visible(move |s| s.border_color(theme.color(Token::BorderFocused)))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.focus(&focus, cx);
            })
            .on_click(cx.listener(|_, _, _, cx| {
                cx.emit(ItemActivated { line: 0 });
                cx.stop_propagation();
            }))
            .on_key_down(cx.listener(|_, event: &KeyDownEvent, _, cx| {
                let modifiers = event.keystroke.modifiers;
                if !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                    && !modifiers.function
                    && !modifiers.shift
                    && !event.is_held
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    cx.emit(ItemActivated { line: 0 });
                    cx.stop_propagation();
                }
            }));
        for (index, line) in self.lines.iter().enumerate() {
            let tooltip = line.tooltip.clone();
            let appearance = self.appearance.clone();
            let mut cell = div()
                .id(index)
                .debug_selector(move || format!("{id}-line-{index}"))
                .on_click(cx.listener(move |_, _, _, cx| {
                    cx.emit(ItemActivated { line: index });
                    cx.stop_propagation();
                }))
                .flex_shrink_0()
                .max_w(px(metrics.tooltip_max_width()))
                .overflow_hidden()
                .tooltip(move |_, cx: &mut App| {
                    cx.new(|cx| Tooltip::new(tooltip.clone(), appearance.clone(), cx))
                        .into()
                });
            // The tail of the line (the message's counts) stands after the cut part, so it is
            // never cut (FR-UXA-39).
            let head = match &line.tail {
                Some(tail) => line
                    .text
                    .strip_suffix(tail.as_ref())
                    .map_or_else(|| line.text.clone(), |head| head.to_owned().into()),
                None => line.text.clone(),
            };
            // The kit refuses a label with no words; a line always has some (49.7), so a
            // refused line is drawn as an empty cell that still holds its tooltip.
            if let Ok(label) =
                StatusLabel::new(head, line.icon(), line.kind.tone(), self.appearance.clone())
            {
                cell = cell.child(label.status_bar());
            }
            row = row.child(cell);
            if let Some(tail) = &line.tail {
                let tail = tail.clone();
                row = row.child(
                    div()
                        .debug_selector({
                            let tail = tail.clone();
                            move || format!("status-tail:{tail}")
                        })
                        .flex_shrink_0()
                        .text_color(theme.color(Token::TextMuted))
                        .child(tail),
                );
            }
        }
        row
    }
}
