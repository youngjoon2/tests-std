// Canvas recording and flex layout as in ./element.rs, adapted from
// https://github.com/zed-industries/zed, e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/src/elements/{div.rs,canvas.rs} (Apache-2.0). See ../../NOTICE.md.
//! The strip under the text that shows the mark under the caret (contract 28, `hbs_ui.md`
//! 28.4). Colour is not the only signal (`ux.md` 3): the strip shows the icon of the mark's
//! style with the owner's word for it (the kit's `StatusLabel`), `낡음` with its icon before
//! it while the marks are stale, and the message line by line, up to
//! `MARK_MESSAGE_LINES_MAX` lines, the last shown one followed by `외 {n}줄` when there are
//! more. A line longer than the strip is elided with the whole line in a tooltip. The strip
//! is the bottom line inside the widget; the text viewport gives up its height. Its layout and
//! size are [출발점].
use super::{
    DocumentEditor, MARK_MESSAGE_LINES_MAX, MARK_STALE_LABEL, MarkMessageFrame, MarkStyle,
    decorations, mark_more_lines_text,
};
use crate::{StatusLabel, StatusTone, TruncatedLabel, UiStyle, icons::Icon, theme::Token};
use gpui::{AnyElement, Context, SharedString, canvas, div, prelude::*, px};

/// What the strip shows.
struct Message {
    mark: usize,
    style: MarkStyle,
    label: SharedString,
    /// The first lines of the message, at most `MARK_MESSAGE_LINES_MAX`.
    lines: Vec<SharedString>,
    total: usize,
    /// The whole message, for the tooltip of the lines not shown.
    whole: SharedString,
    /// The other marks under the caret, each as `label: message`, for the line that counts
    /// them and its tooltip (FR-UXA-32).
    others: Vec<String>,
    stale: bool,
}

impl DocumentEditor {
    /// The first mark under the caret (28.7) and what the strip shows of it. Looks at the
    /// segments of the caret's rows only; the message is split into lines here, which is in
    /// proportion to the message, not to the text.
    fn mark_message(&self) -> Option<Message> {
        let held = self.held.as_ref()?;
        let under = held.under(self.selection.head);
        let mark = *under.first()?;
        let given = held.decorations.marks().get(mark)?;
        let others = under[1..]
            .iter()
            .filter_map(|&other| held.decorations.marks().get(other))
            .map(|other| format!("{}: {}", other.label, other.message))
            .collect();
        let lines = given
            .message
            .lines()
            .take(MARK_MESSAGE_LINES_MAX)
            .map(|line| SharedString::from(line.to_owned()))
            .collect();
        Some(Message {
            mark,
            style: given.style,
            label: given.label.clone(),
            lines,
            total: given.message.lines().count(),
            whole: SharedString::from(given.message.to_string()),
            others,
            stale: held.stale(),
        })
    }
}

/// The strip, or `None` when no mark is under the caret.
pub(super) fn strip(
    editor: &DocumentEditor,
    style: UiStyle,
    cx: &mut Context<DocumentEditor>,
) -> Option<AnyElement> {
    let message = editor.mark_message()?;
    let theme = style.theme;
    let metrics = style.metrics;
    let appearance = editor.appearance.clone();
    let tone_token = decorations::style_token(message.style);
    let icon = decorations::style_icon(message.style);
    // The kit's status label needs a word; a mark the owner gave without one shows its icon
    // only, and the frame records the empty label as given.
    let label = match StatusLabel::new(
        message.label.clone(),
        icon,
        decorations::style_tone(message.style),
        appearance.clone(),
    ) {
        Ok(label) => label.into_any_element(),
        Err(_) => div()
            .flex()
            .flex_shrink_0()
            .child(icon.draw(theme, tone_token, metrics))
            .into_any_element(),
    };
    let stale = message
        .stale
        .then(|| {
            StatusLabel::new(
                MARK_STALE_LABEL.text(style.language),
                Icon::Refresh,
                StatusTone::Hint,
                appearance.clone(),
            )
            .ok()
        })
        .flatten();
    let shown = message.lines.len();
    let more = message.total - shown;
    // The lines not shown and the other marks are not out of reach: their words are in a
    // tooltip (FR-UXA-32).
    let whole = message.whole.clone();
    let tip_appearance = appearance.clone();
    let line_row = |index: usize, line: SharedString| {
        let row = div()
            .flex()
            .items_center()
            .gap(px(metrics.space()))
            .min_w_0()
            .child(
                TruncatedLabel::new(("editor-mark-line", index), line, appearance.clone())
                    .color(Token::Text),
            );
        if more > 0 && index + 1 == shown {
            let whole = whole.clone();
            let tip = tip_appearance.clone();
            row.child(
                div()
                    .id("editor-mark-more")
                    .debug_selector(|| "editor-mark-more".to_owned())
                    .flex_shrink_0()
                    .text_color(theme.color(Token::TextMuted))
                    .tooltip(move |_, cx| {
                        cx.new(|cx| crate::Tooltip::new(whole.clone(), tip.clone(), cx))
                            .into()
                    })
                    .child(crate::painted_text(mark_more_lines_text(
                        style.language,
                        more,
                    ))),
            )
        } else {
            row
        }
    };
    let mut lines = message.lines.into_iter().enumerate();
    let mut first = div()
        .flex()
        .items_center()
        .gap(px(metrics.space()))
        .min_w_0()
        .children(stale)
        .child(label);
    if let Some((index, line)) = lines.next() {
        first = first.child(line_row(index, line).flex_1());
    }
    let others = (!message.others.is_empty()).then(|| {
        let listed = SharedString::from(message.others.join("\n"));
        let tip = appearance.clone();
        div()
            .id("editor-mark-others")
            .debug_selector(|| "editor-mark-others".to_owned())
            .flex_shrink_0()
            .text_color(theme.color(Token::TextMuted))
            .tooltip(move |_, cx| {
                cx.new(|cx| crate::Tooltip::new(listed.clone(), tip.clone(), cx))
                    .into()
            })
            .child(crate::painted_text(mark_more_marks_text(
                style.language,
                message.others.len(),
            )))
    });
    let entity = cx.entity();
    let record = MarkMessageFrame {
        bounds: Default::default(),
        mark: message.mark,
        label: message.label,
        lines_shown: shown,
        lines_total: message.total,
        others: message.others.len(),
        stale: message.stale,
    };
    Some(
        div()
            .id("editor-mark-message")
            .debug_selector(|| "editor-mark-message".to_owned())
            .relative()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w_full()
            .gap(px(metrics.space()))
            .px(px(metrics.padding()))
            .pb(px(metrics.space()))
            .bg(theme.color(Token::ToolbarBackground))
            .text_color(theme.color(Token::Text))
            .text_size(px(metrics.ui_font_size()))
            .child(
                canvas(
                    move |bounds, _, cx| {
                        // The text element prepainted before this one in the same frame; a
                        // frame that painted no row records no strip (28.4).
                        entity.update(cx, |editor, _| {
                            if editor.view.painted {
                                editor.frame.mark_message = Some(MarkMessageFrame {
                                    bounds,
                                    ..record.clone()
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
            // The line between the text and the strip.
            .child(
                div()
                    .h(px(metrics.line()))
                    .w_full()
                    .bg(theme.color(Token::Border)),
            )
            .child(first)
            .children(lines.map(|(index, line)| line_row(index, line)))
            .children(others)
            .into_any_element(),
    )
}

/// `외 진단 {n}건`: the other marks under the caret, which the strip does not show (FR-UXA-32).
fn mark_more_marks_text(language: crate::UiLanguage, more: usize) -> String {
    match (language, more) {
        (crate::UiLanguage::English, 1) => "1 more diagnostic here".to_owned(),
        _ => crate::ui_format!(language, "{more} more diagnostics here", "외 진단 {more}건"),
    }
}
