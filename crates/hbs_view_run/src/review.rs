//! Presentation of the source lines which triggered the next-run confirmation.
use crate::launch::Launch;
use gpui::{
    AnyElement, App, Entity, FocusHandle, ScrollStrategy, SharedString, UniformListScrollHandle,
    div, prelude::*, uniform_list,
};
use hbs_runs::reviewed_input::{InputMatch, RunImpact, RunReview};
use hbs_ui::{
    Button, UiAppearance, painted_text,
    scrollbar::{ScrollAxis, Scrollbar, ScrollbarFrame},
};
use std::{cell::Cell, rc::Rc, sync::Arc};

/// The list of lines to confirm is longer than its box: the keys of the prompt move a line
/// cursor through it and keep that line in view, wherever the focus is in the prompt (the two
/// buttons), so every line can be read from the keyboard before deciding (FR-ALL-13).
#[derive(Clone)]
pub(super) struct Prompt {
    review: RunReview,
    lines: Arc<[Line]>,
    scroll: UniformListScrollHandle,
    /// The list's vertical bar: lines taller than the box scroll, and the kit's bar shows it
    /// (`ux.md` 4, J57; BB3-FIX-REST after BB3-UI F1).
    bar: Scrollbar,
    cursor: Rc<Cell<usize>>,
}
/// The height of the box of lines to confirm, before the UI size.
const LIST_HEIGHT: f32 = 180.;
/// How many lines Page Up and Page Down move: about the lines the box shows.
const PAGE_LINES: usize = 4;
#[derive(Clone)]
struct Line {
    location: SharedString,
    text: SharedString,
    impact: RunImpact,
    changed: bool,
}
impl Prompt {
    pub(super) fn new(review: RunReview) -> Rc<Self> {
        let mut lines = Vec::new();
        for (entry, state) in review.entries.iter() {
            for line in entry.lines.iter() {
                // The line's own file: the test line an accepted profile change raised is in
                // the test, not in the profile.
                let location = if line.file.path == entry.file.path {
                    format!("{} · {}", line.file.path.display(), line.line)
                } else {
                    format!(
                        "{} · {} · {}",
                        line.file.path.display(),
                        line.line,
                        entry.file.path.display()
                    )
                };
                lines.push(Line {
                    location: location.into(),
                    text: line.text.to_string().into(),
                    impact: line.impact,
                    changed: *state == InputMatch::Changed,
                });
            }
        }
        let scroll = UniformListScrollHandle::new();
        Rc::new(Self {
            review,
            lines: lines.into(),
            bar: Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
            scroll,
            cursor: Rc::new(Cell::new(0)),
        })
    }
    /// The list's bar as last painted: `None` while the lines fit the box.
    pub(super) fn scrollbar_frame(&self) -> Option<ScrollbarFrame> {
        self.bar.frame()
    }
    /// Moves the cursor by `step` lines, or to the first or last; keeps it in view.
    fn move_cursor(&self, to: Move) {
        let last = self.lines.len().saturating_sub(1);
        let now = self.cursor.get();
        let next = match to {
            Move::By(step) if step < 0 => now.saturating_sub(step.unsigned_abs()),
            Move::By(step) => now.saturating_add(step.unsigned_abs()).min(last),
            Move::First => 0,
            Move::Last => last,
        };
        self.cursor.set(next);
        self.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
    }
    pub(super) fn review(&self) -> &RunReview {
        &self.review
    }
}
#[derive(Clone, Copy)]
enum Move {
    By(isize),
    First,
    Last,
}
fn cursor_key(key: &gpui::Keystroke) -> Option<Move> {
    if key.modifiers != gpui::Modifiers::default() {
        return None;
    }
    Some(match key.key.as_str() {
        "up" => Move::By(-1),
        "down" => Move::By(1),
        "pageup" => Move::By(-(PAGE_LINES as isize)),
        "pagedown" => Move::By(PAGE_LINES as isize),
        "home" => Move::First,
        "end" => Move::Last,
        _ => return None,
    })
}
pub(super) fn surface(
    rerun: bool,
    launch: &Entity<Launch>,
    appearance: &Entity<UiAppearance>,
    accept: &FocusHandle,
    cancel: &FocusHandle,
    cx: &App,
) -> Option<AnyElement> {
    if launch.read(cx).review_for_rerun != rerun {
        return None;
    }
    let prompt = launch.read(cx).review.clone()?;
    let style = appearance.read(cx).snapshot();
    let language = style.language;
    let lines = prompt.lines.clone();
    let cursor = prompt.cursor.clone();
    let count = lines.len();
    let list = uniform_list("reviewed-run-lines", lines.len(), move |range, _, _| {
        range
            .map(|i| {
                let line = &lines[i];
                let mark = if i == cursor.get() { "> " } else { "  " };
                let reason = match line.impact {
                    RunImpact::Energize => {
                        language.label("More energizing actions", "전원 넣는 동작 증가")
                    }
                    RunImpact::IncreasedSetpoint => {
                        language.label("Higher setpoint", "최고 설정값 증가")
                    }
                };
                let mut row = div()
                    .child(painted_text(format!("{mark}{}", line.location)))
                    .child(reason)
                    .child(painted_text(line.text.clone()));
                if line.changed {
                    row = row.child(language.label(
                        "Input changed since this line was accepted",
                        "수락한 줄의 입력이 다시 바뀜",
                    ));
                }
                row
            })
            .collect()
    })
    .track_scroll(&prompt.scroll)
    .size_full();
    // Lines taller than the box scroll with the kit's bar over the box (`ux.md` 4, J57).
    let list = div()
        .debug_selector(|| "reviewed-run-lines".into())
        .relative()
        .h(style.metrics.scaled_px(LIST_HEIGHT))
        .min_h_0()
        .child(list)
        .child(prompt.bar.element(style));
    let position = (count > 0).then(|| {
        painted_text(hbs_ui::ui_format!(
            language,
            "Line {} of {count} · Up, Down, Page Up, Page Down, Home, End",
            "{} / {count}줄 · 위, 아래, Page Up, Page Down, Home, End",
            prompt.cursor.get() + 1
        ))
    });
    let record = prompt
        .review
        .record
        .as_ref()
        .map(|why| painted_text(why.text(crate::model_language(language)).to_owned()));
    let move_prompt = prompt.clone();
    let yes = launch.clone();
    let no = launch.clone();
    let accept_prompt = prompt.clone();
    let key_launch = launch.clone();
    let key_prompt = prompt.clone();
    let yes_focus = accept.clone();
    let no_focus = cancel.clone();
    Some(
        div()
            .flex()
            .flex_col()
            .on_key_down(move |event: &gpui::KeyDownEvent, window, cx| {
                let key = &event.keystroke;
                if key.key == "escape" && key.modifiers == gpui::Modifiers::default() {
                    key_launch.update(cx, |owner, cx| owner.answer_review(&key_prompt, false, cx));
                    cx.stop_propagation();
                } else if let Some(to) = cursor_key(key) {
                    move_prompt.move_cursor(to);
                    key_launch.update(cx, |_, cx| cx.notify());
                    window.refresh();
                    cx.stop_propagation();
                } else if key.key == "tab"
                    && !key.modifiers.alt
                    && !key.modifiers.control
                    && !key.modifiers.platform
                    && !key.modifiers.function
                {
                    if no_focus.is_focused(window) {
                        yes_focus.focus(window, cx);
                    } else {
                        no_focus.focus(window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .child(language.label(
                "Review accepted changes before running",
                "실행 전 수락한 변경 줄 확인",
            ))
            .children(record)
            .children(position)
            .child(list)
            .child(
                Button::new(
                    "approve-reviewed-run",
                    language.label("Confirm and run", "확인하고 실행"),
                    accept,
                    appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    yes.update(cx, |launch, cx| {
                        launch.answer_review(&accept_prompt, true, cx)
                    });
                }),
            )
            .child(
                Button::new(
                    "cancel-reviewed-run",
                    language.label("Cancel", "취소"),
                    cancel,
                    appearance.clone(),
                )
                .on_activate(move |_, cx| {
                    no.update(cx, |launch, cx| launch.answer_review(&prompt, false, cx));
                }),
            )
            .into_any_element(),
    )
}
