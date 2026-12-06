//! The notice list (package UXR-FLOW, review P2, U11, G13; `ux.md` 1 「알림 목록」,
//! `hbstudio.md` 49.8): every notice the log keeps, newest first, read again. A notice of
//! several lines is read line by line; each notice can be copied, and a notice whose reason has
//! a next action offers it. The head says how many notices the log keeps, its bound
//! [`NOTICES_MAX`] and how many it dropped, so the list never looks whole when it is not.
//!
//! A dialog on the shell's overlay layer. Its rows are made when it opens and again when the
//! language changes (not in `render`), and drawn as a virtual list of fixed-height rows.

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent, Render, SharedString,
    Window, div, prelude::*, px,
};
use hbs_ui::{Button, StatusLabel, UiAppearance, metrics::Space, theme::Token};

use crate::notices::{NOTICES_MAX, Notice, NoticeLevel, NoticeLog};

/// The dialog id of the notice list.
pub const NOTICE_LIST_DIALOG: &str = "hbstudio.notices";

/// One row of the list: one line of one notice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeRow {
    /// The notice's place in the list, newest first.
    pub notice: usize,
    /// The line's place in its notice; the first line carries the level's icon and the buttons.
    pub line: usize,
    pub text: SharedString,
    pub level: NoticeLevel,
}

/// What the person asked of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeListEvent {
    /// [닫기] or Escape.
    Close,
    /// The next action of the notice at this place (newest first).
    Act(usize),
}

/// The notice list's view.
pub struct NoticeList {
    look: Entity<UiAppearance>,
    /// The language of the rows.
    lang: hbs_ui::UiLanguage,
    notices: Vec<Notice>,
    rows: Vec<NoticeRow>,
    kept: usize,
    dropped: u64,
    close: FocusHandle,
    copy: Vec<FocusHandle>,
    act: Vec<FocusHandle>,
}

impl EventEmitter<NoticeListEvent> for NoticeList {}

impl Focusable for NoticeList {
    /// [닫기] has the first focus.
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.close.clone()
    }
}

impl NoticeList {
    /// The list of what `log` keeps now, newest first.
    pub fn new(log: &NoticeLog, look: Entity<UiAppearance>, cx: &mut Context<Self>) -> Self {
        // A language change words the rows again (review I9): a notice made in both languages
        // reads in the new one; none of the language before stays.
        cx.observe(&look, |list, look, cx| {
            let lang = look.read(cx).snapshot().language;
            if lang != list.lang {
                list.lang = lang;
                list.rows = rows_in(&list.notices, lang);
            }
            cx.notify()
        })
        .detach();
        let lang = look.read(cx).snapshot().language;
        let mut notices: Vec<Notice> = log.notices().map(|(n, _)| n.clone()).collect();
        notices.reverse();
        let rows = rows_in(&notices, lang);
        let handles = |cx: &mut Context<Self>| {
            (0..notices.len())
                .map(|_| hbs_ui::focus_handle(0, cx))
                .collect::<Vec<_>>()
        };
        Self {
            look,
            lang,
            kept: notices.len(),
            dropped: log.dropped(),
            copy: handles(cx),
            act: handles(cx),
            close: hbs_ui::focus_handle(0, cx),
            notices,
            rows,
        }
    }

    /// The rows, one per line of each notice, newest notice first.
    pub fn rows(&self) -> &[NoticeRow] {
        &self.rows
    }

    /// The notices, newest first.
    pub fn notices(&self) -> &[Notice] {
        &self.notices
    }

    /// The head: how many notices are kept, the bound, and how many the log dropped.
    pub fn head_in(&self, lang: hbs_ui::UiLanguage) -> String {
        let mut head = hbs_ui::ui_format!(
            lang,
            "Notices {} · Kept up to {}",
            "알림 {}건 · 기록 상한 {}건",
            self.kept,
            NOTICES_MAX
        );
        if self.dropped > 0 {
            // One in the singular (`ux.md` 13.3, package UXR-FIN2).
            let dropped = self.dropped;
            let noun = if dropped == 1 { "notice" } else { "notices" };
            head.push_str(&hbs_ui::ui_format!(
                lang,
                " · {dropped} discarded {noun}",
                " · 버린 알림 {dropped}건"
            ));
        }
        head
    }

    /// Writes the whole text of the notice at `notice` (every line), in the language of the
    /// rows, to the clipboard.
    pub fn copy(&self, notice: usize, cx: &mut App) {
        if let Some(notice) = self.notices.get(notice) {
            hbs_ui::clipboard::write_text(notice.text_in(self.lang).to_string(), cx);
        }
    }

    /// Asks for the next action of the notice at `notice`; nothing for a notice without one.
    pub fn act(&mut self, notice: usize, cx: &mut Context<Self>) {
        if self
            .notices
            .get(notice)
            .is_some_and(|n| n.action().is_some())
        {
            cx.emit(NoticeListEvent::Act(notice));
        }
    }

    fn key(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        if event.keystroke.key == "escape"
            && !(m.control || m.alt || m.shift || m.platform || m.function)
        {
            cx.emit(NoticeListEvent::Close);
            cx.stop_propagation();
        }
    }
}

/// One row per line of each notice of `notices` (newest first), in `lang`.
fn rows_in(notices: &[Notice], lang: hbs_ui::UiLanguage) -> Vec<NoticeRow> {
    let mut rows = Vec::new();
    for (index, notice) in notices.iter().enumerate() {
        let mut lines = notice.text_in(lang).lines().peekable();
        // An empty text is still one row: the notice is not dropped from the list.
        if lines.peek().is_none() {
            rows.push(NoticeRow {
                notice: index,
                line: 0,
                text: SharedString::default(),
                level: notice.level,
            });
        }
        for (line, text) in lines.enumerate() {
            rows.push(NoticeRow {
                notice: index,
                line,
                text: text.to_owned().into(),
                level: notice.level,
            });
        }
    }
    rows
}

impl Render for NoticeList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = self.look.read(cx).snapshot();
        let lang = style.language;
        let metrics = style.metrics;
        let row_height = px(metrics.tree_row_height());
        // The list takes half the window's height, at least one row.
        let height =
            (f32::from(window.viewport_size().height) * 0.5).max(metrics.tree_row_height());
        let close = cx.weak_entity();
        let list =
            if self.rows.is_empty() {
                style
                    .empty_state(lang.label("No notices", "알림 없음"))
                    .into_any_element()
            } else {
                gpui::uniform_list(
                    "notice-list",
                    self.rows.len(),
                    cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                        let style = this.look.read(cx).snapshot();
                        let lang = style.language;
                        range
                            .map(|i| {
                                let row = &this.rows[i];
                                let notice = row.notice;
                                let mut line = div()
                                    .debug_selector(move || format!("notice-row-{i}"))
                                    .h(row_height)
                                    .flex()
                                    .items_center()
                                    .gap(style.metrics.gap(Space::Gap))
                                    .min_w_0();
                                if row.line == 0 {
                                    let (icon, tone) =
                                        (row.level.kind().icon(), row.level.kind().tone());
                                    let words: SharedString = if row.text.is_empty() {
                                        " ".into()
                                    } else {
                                        row.text.clone()
                                    };
                                    line = line.children(
                                        StatusLabel::new(words, icon, tone, this.look.clone())
                                            .ok()
                                            .map(|label| div().flex_1().min_w_0().child(label)),
                                    );
                                    let copy = cx.weak_entity();
                                    line =
                                        line.child(
                                            Button::new(
                                                ("notice-copy", notice),
                                                lang.label("Copy", "복사"),
                                                &this.copy[notice],
                                                this.look.clone(),
                                            )
                                            .on_activate(move |_, cx| {
                                                let _ = copy
                                                    .update(cx, |list, cx| list.copy(notice, cx));
                                            }),
                                        );
                                    if let Some(action) = this.notices[notice].action() {
                                        let act = cx.weak_entity();
                                        line = line.child(
                                            Button::new(
                                                ("notice-act", notice),
                                                action.label_in(lang),
                                                &this.act[notice],
                                                this.look.clone(),
                                            )
                                            .on_activate(move |_, cx| {
                                                let _ =
                                                    act.update(cx, |list, cx| list.act(notice, cx));
                                            }),
                                        );
                                    }
                                } else {
                                    // A further line of the same notice, under its words.
                                    line = line
                                        .pl(style.metrics.gap(Space::Wide))
                                        .child(hbs_ui::painted_text(row.text.clone()));
                                }
                                line
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .w_full()
                .h(px(height))
                .into_any_element()
            };
        div()
            .debug_selector(|| "notice-list".into())
            .on_key_down(cx.listener(Self::key))
            .flex()
            .flex_col()
            .gap(metrics.gap(Space::Gap))
            .w(px(metrics.tooltip_max_width() * 2.))
            .child(hbs_ui::painted_text(lang.label("Notices", "알림 목록")))
            .child(
                div()
                    .debug_selector(|| "notice-list-head".into())
                    .text_color(style.theme.color(Token::TextMuted))
                    .child(hbs_ui::painted_text(self.head_in(lang))),
            )
            .child(list)
            .child(
                div().flex().justify_end().child(
                    Button::new(
                        "notice-list-close",
                        lang.label("Close", "닫기"),
                        &self.close,
                        self.look.clone(),
                    )
                    .on_activate(move |_, cx| {
                        let _ = close.update(cx, |_, cx| cx.emit(NoticeListEvent::Close));
                    }),
                ),
            )
    }
}
