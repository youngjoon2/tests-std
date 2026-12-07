//! The Output tab's console (UXR-C4, `ux.md` 7.2 「콘솔」): every console line the run's monitor
//! keeps, in one virtual list of fixed-height rows, and first, when the monitor's history bound
//! evicted lines, how many. The rows are the monitor's own lines, read for the rows drawn: no line
//! is copied into the panel.
use gpui::{
    Context, Entity, FocusHandle, KeyDownEvent, Pixels, Render, ScrollStrategy, SharedString,
    UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};
use hbs_runs::RunId;
use hbs_station::monitor::{ConsoleLine, MonitorSnapshot};
use hbs_ui::{
    TruncatedLabel, UiAppearance, UiLanguage, UiStyle,
    metrics::Height,
    scrollbar::{ScrollAxis, Scrollbar, ScrollbarFrame},
    theme::Token,
};
use std::{ops::Range, sync::Arc};

/// The console of the run the panel shows. A line is named by its number among all the lines the
/// monitor received (those evicted counted), so a line keeps its name while older ones leave.
pub(crate) struct Console {
    look: Entity<UiAppearance>,
    focus: FocusHandle,
    run: Option<RunId>,
    monitor: Option<Arc<MonitorSnapshot>>,
    /// How many lines `monitor` keeps.
    lines: usize,
    /// The chosen line's number: Ctrl+C copies it.
    chosen: Option<u64>,
    /// How many rows the list last drawn had; the height of one is that list's
    /// ([`Console::row_height`]).
    drawn_rows: usize,
    scroll: UniformListScrollHandle,
    bar: Scrollbar,
}

impl Console {
    pub fn new(look: Entity<UiAppearance>, tab: isize, cx: &mut Context<Self>) -> Self {
        cx.observe(&look, |_, _, cx| cx.notify()).detach();
        let scroll = UniformListScrollHandle::new();
        Self {
            look,
            focus: hbs_ui::focus_handle(tab, cx),
            run: None,
            monitor: None,
            lines: 0,
            chosen: None,
            drawn_rows: 0,
            bar: Scrollbar::new(ScrollAxis::Vertical, scroll.clone()),
            scroll,
        }
    }

    /// Shows the lines `monitor` keeps of `run`. A person at the end stays at the end; one
    /// reading further up keeps the same lines in view, also when older lines leave the list
    /// above them. Another run begins at its end.
    pub fn show(
        &mut self,
        run: Option<RunId>,
        monitor: Option<&Arc<MonitorSnapshot>>,
        cx: &mut Context<Self>,
    ) {
        let same_run = self.run == run;
        let same = match (&self.monitor, monitor) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same_run && same {
            return;
        }
        let follow = !same_run || self.at_end(px(self.look.read(cx).snapshot().metrics.line()));
        let (evicted, head) = (self.evicted(), self.head());
        self.run = run;
        self.monitor = monitor.cloned();
        self.lines = monitor.map_or(0, |m| m.console_lines().count());
        if !same_run {
            self.chosen = None;
        }
        self.chosen = self.chosen.filter(|&n| self.index_of(n).is_some());
        if follow {
            self.scroll.scroll_to_bottom();
        } else {
            // The rows that left above what is in view, less the head row that came.
            let left = self.evicted().saturating_sub(evicted) as f32;
            let came = f32::from(u8::from(self.head())) - f32::from(u8::from(head));
            self.keep_in_view(left - came);
        }
        cx.notify();
    }

    /// Whether the list as last drawn is at its end, or fits. Within `slack`, the kit's line: gpui
    /// rounds the greatest offset it keeps to a hundredth of a pixel and the offset it draws at
    /// it does not, so at a display scale of 150 % a list at its very end can be a fraction of a
    /// pixel short of it (`UniformListScrollHandle::is_scrolled_to_end` then says it is not).
    fn at_end(&self, slack: Pixels) -> bool {
        let state = self.scroll.0.borrow();
        let left = state.base_handle.max_offset().y + state.base_handle.offset().y;
        left < slack
    }

    /// The height of a row as the list last drew it: its own, snapped to the device's pixels, not
    /// the height its rows ask for. `None` before it drew any.
    fn row_height(&self) -> Option<Pixels> {
        let contents = self.scroll.0.borrow().last_item_size?.contents.height;
        (self.drawn_rows != 0).then(|| contents / self.drawn_rows as f32)
    }

    /// Moves the list by `rows_up` rows that left above the rows in view, so those rows stay
    /// where they are drawn.
    fn keep_in_view(&self, rows_up: f32) {
        let Some(height) = self.row_height() else {
            return;
        };
        let state = self.scroll.0.borrow();
        let mut offset = state.base_handle.offset();
        offset.y = (offset.y + height * rows_up).min(px(0.));
        state.base_handle.set_offset(offset);
    }

    fn evicted(&self) -> u64 {
        self.monitor.as_ref().map_or(0, |m| m.console_evicted)
    }
    /// Whether the first row says how many lines were evicted.
    fn head(&self) -> bool {
        self.evicted() != 0
    }
    fn rows(&self) -> usize {
        self.lines + usize::from(self.head())
    }
    /// Where the line numbered `n` is among the lines kept; `None` when it is not kept.
    fn index_of(&self, n: u64) -> Option<usize> {
        n.checked_sub(self.evicted())
            .and_then(|i| usize::try_from(i).ok())
            .filter(|&i| i < self.lines)
    }
    /// The bar as last painted; `None` while the rows fit, and while the tab is not drawn.
    pub fn scrollbar(&self) -> Option<ScrollbarFrame> {
        self.bar.frame()
    }
    /// The tab is not drawn: its bar holds no frame of an earlier paint.
    pub fn hidden(&self) {
        self.bar.clear();
    }

    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        self.chosen = Some(self.evicted().saturating_add(index as u64));
        self.scroll
            .scroll_to_item(index + usize::from(self.head()), ScrollStrategy::Nearest);
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let key = &event.keystroke;
        let chosen = self.chosen.and_then(|n| self.index_of(n));
        if key.modifiers == gpui::Modifiers::control() && key.key == "c" {
            let text = chosen.and_then(|i| {
                let line = self.monitor.as_ref()?.console_lines().nth(i)?;
                Some(line.text.to_owned())
            });
            if let Some(text) = text {
                hbs_ui::clipboard::write_text(text, cx);
                cx.stop_propagation();
            }
            return;
        }
        if key.modifiers != gpui::Modifiers::default() || self.lines == 0 {
            return;
        }
        let last = self.lines - 1;
        let page = self.row_height().map_or(1, |height| {
            let view = self.scroll.0.borrow().base_handle.bounds().size.height;
            ((view / height).floor() as usize).max(1)
        });
        let at = chosen.unwrap_or(last);
        let index = match key.key.as_str() {
            "up" => chosen.map_or(last, |i| i.saturating_sub(1)),
            "down" => chosen.map_or(last, |i| (i + 1).min(last)),
            "pageup" => at.saturating_sub(page),
            "pagedown" => at.saturating_add(page).min(last),
            "home" => 0,
            "end" => last,
            _ => return,
        };
        self.choose(index, cx);
        // The first line's head row, above it, comes into view with it.
        if index == 0 && self.head() {
            self.scroll.scroll_to_item(0, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
    }

    fn draw_rows(
        &mut self,
        range: Range<usize>,
        style: UiStyle,
        height: Pixels,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let Some(monitor) = self.monitor.clone() else {
            return Vec::new();
        };
        let head = usize::from(self.head());
        let lines = range.start.saturating_sub(head)..range.end.saturating_sub(head);
        let chosen = self.chosen.and_then(|n| self.index_of(n));
        let mut out = Vec::with_capacity(range.len());
        let row = |id: usize| {
            div()
                .id(("run-output-row", id))
                .w_full()
                .h(height)
                .px(style.metrics.start_line())
                .flex()
                .items_center()
                .overflow_hidden()
        };
        if range.start < head {
            let label = TruncatedLabel::new(
                "run-output-evicted",
                evicted_text(style.language, monitor.console_evicted),
                self.look.clone(),
            )
            .color(Token::TextMuted);
            out.push(row(0).child(label).into_any_element());
        }
        for (i, line) in monitor
            .console_lines()
            .enumerate()
            .skip(lines.start)
            .take(lines.len())
        {
            let label = TruncatedLabel::new(
                ("run-output-line", i),
                line.text.to_owned(),
                self.look.clone(),
            )
            .code()
            .with_tooltip(tooltip_text(style.language, &line));
            out.push(
                row(i + head)
                    .when(chosen == Some(i), |row| row.bg(style.selected_row_color()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&this.focus, cx);
                        if i < this.lines {
                            this.choose(i, cx);
                        }
                    }))
                    .child(label)
                    .into_any_element(),
            );
        }
        out
    }
}

/// `보관 범위 밖 · 앞의 출력 {n}줄`: the lines received and no longer kept.
fn evicted_text(lang: UiLanguage, n: u64) -> SharedString {
    if n == 1 {
        return lang
            .label(
                "Outside the kept range · 1 earlier output line",
                "보관 범위 밖 · 앞의 출력 1줄",
            )
            .into();
    }
    hbs_ui::ui_format!(
        lang,
        "Outside the kept range · {n} earlier output lines",
        "보관 범위 밖 · 앞의 출력 {n}줄"
    )
    .into()
}

/// The line whole, then the facts of its batch: the bench's device, and the host's observation
/// time with the name of its clock (not the time the device wrote the line).
fn tooltip_text(lang: UiLanguage, line: &ConsoleLine<'_>) -> String {
    let device = line.device.map_or_else(String::new, |d| format!("{d} · "));
    hbs_ui::ui_format!(
        lang,
        "{}\n{device}Observed {} · {} clock",
        "{}\n{device}관찰 {} · {} 시계",
        line.text,
        hbs_runs::time_text::nanos_text(line.at.0),
        crate::debug_controls::clock_text(lang, line.clock)
    )
}

impl Render for Console {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let rows = self.rows();
        // One code line and its rule, as the kit's compact code rows.
        let height = px(style
            .metrics
            .height(Height::Control)
            .max(style.metrics.content_font_size() + style.metrics.line()));
        self.drawn_rows = rows;
        let focused = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let root = hbs_ui::focus_scope("run-output", &self.focus, style)
            .debug_selector(|| "run-output".into())
            .relative()
            .size_full()
            .border(px(style.metrics.line()))
            .border_color(style.theme.color(if focused {
                Token::BorderFocused
            } else {
                Token::BorderTransparent
            }))
            .on_key_down(cx.listener(Self::on_key));
        if rows == 0 {
            self.bar.clear();
            // The kit's one empty state (review L4).
            return root.child(
                style.empty_state(
                    style
                        .language
                        .label("No recorded output", "기록된 출력 없음"),
                ),
            );
        }
        root.child(
            uniform_list(
                "run-output-lines",
                rows,
                cx.processor(move |this, range: Range<usize>, _, cx| {
                    this.draw_rows(range, style, height, cx)
                }),
            )
            .track_scroll(&self.scroll)
            .size_full(),
        )
        // Lines taller than the tab scroll with the kit's bar over it (`ux.md` 4, J57).
        .child(self.bar.element(style))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hbs_schema::{ClockName, Nanos};
    use hbs_station::Known;

    /// A line's tooltip holds the whole line as received, then its batch's observation time with
    /// the name of its clock, and the bench's device when the batch names one. A clock this
    /// version does not know is its spelling. The slips: a time without its clock, the device
    /// lost, the line cut.
    #[test]
    fn a_lines_tooltip_says_when_its_batch_was_observed_and_on_which_clock() {
        let clock = Known::Known(ClockName::Engine);
        let mut line = ConsoleLine {
            sequence: 3,
            at: Nanos(120),
            clock: &clock,
            device: Some("fan"),
            text: "  READY · 1",
        };
        assert_eq!(
            [UiLanguage::English, UiLanguage::Korean].map(|lang| tooltip_text(lang, &line)),
            [
                "  READY · 1\nfan · Observed 120 ns · Engine clock",
                "  READY · 1\nfan · 관찰 120 ns · 엔진 시계",
            ]
        );
        let future = Known::Unrecognized("lunar".into());
        (line.clock, line.device) = (&future, None);
        assert_eq!(
            tooltip_text(UiLanguage::Korean, &line),
            "  READY · 1\n관찰 120 ns · 이 버전이 모르는 값 lunar 시계"
        );
    }
}
