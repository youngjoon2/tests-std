//! The notice log of the message status item (`hbstudio.md` 49.8; S2-CG plan 7.4 item 7,
//! G-9, OD-44; `ux.md` 1).
//!
//! The one rule plan G-9 lets the assembly hold: the presentation state of its own status
//! item. A pure value; real in contract row c1.

use std::collections::VecDeque;

use gpui::SharedString;

use crate::status::{StatusKind, StatusLine, more_text_in};

/// The most notices the log keeps [출발점]. A code constant (RS-5), not a setting.
pub const NOTICES_MAX: usize = 100;

/// How a notice is drawn: with the error or the warning icon (`ux.md` 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NoticeLevel {
    /// A failure: a file that did not open, a write that failed, a start problem.
    Error,
    /// A refusal the user can correct: an input a field did not take, a command that cannot
    /// run now.
    Warning,
}

impl NoticeLevel {
    /// The kind of the status line that shows a notice of this level.
    pub const fn kind(self) -> StatusKind {
        match self {
            NoticeLevel::Error => StatusKind::NoticeError,
            NoticeLevel::Warning => StatusKind::NoticeWarning,
        }
    }
}

/// One notice: its level and its full text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub level: NoticeLevel,
    pub text: SharedString,
    translations: Option<[SharedString; 2]>,
    /// The next action of the reason the notice says (package UXR-FLOW): the notice list
    /// offers it beside the notice.
    action: Option<crate::NextAction>,
}

impl Notice {
    /// A notice of `level` with the text `text`.
    pub fn new(level: NoticeLevel, text: impl Into<SharedString>) -> Notice {
        Notice {
            level,
            text: text.into(),
            translations: None,
            action: None,
        }
    }

    /// The notice with `action`, the next action of the reason it says.
    pub fn with_action(mut self, action: crate::NextAction) -> Notice {
        self.action = Some(action);
        self
    }

    /// The next action of the reason the notice says, when it has one.
    pub fn action(&self) -> Option<&crate::NextAction> {
        self.action.as_ref()
    }

    /// The lines of the notice's text, each on its own (a CSV import's refusal of each line, a
    /// cause of several lines): the notice list reads them one under another.
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.text.lines()
    }

    /// The notice's text in `lang`: its half of the pair when it was made in both languages,
    /// otherwise its one text (review I9: the notice list follows a language change).
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> &SharedString {
        match &self.translations {
            Some([english, korean]) => lang.select(english, korean),
            None => &self.text,
        }
    }
    pub(crate) fn localized(
        level: NoticeLevel,
        lang: hbs_ui::UiLanguage,
        strings: [SharedString; 2],
    ) -> Self {
        let text = lang.select(&strings[0], &strings[1]).clone();
        Self {
            level,
            text,
            translations: Some(strings),
            action: None,
        }
    }
}

/// The notices of one run, oldest first, at most [`NOTICES_MAX`], each with whether it was
/// seen (49.8). The item shows the newest notice not seen yet; activating the item marks that
/// one seen, and the item then shows the newest of the rest. When the log is full a new notice
/// drops the oldest one, seen or not, and the log counts the dropped ones. A notice is never
/// only logged (ER-4): every unseen notice is shown in turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoticeLog {
    notices: VecDeque<(Notice, bool)>,
    dropped: u64,
}

impl NoticeLog {
    /// An empty log.
    pub fn new() -> NoticeLog {
        NoticeLog::default()
    }

    pub(crate) fn set_language(&mut self, lang: hbs_ui::UiLanguage) {
        for (notice, _) in &mut self.notices {
            if let Some([en, ko]) = &notice.translations {
                notice.text = lang.select(en, ko).clone();
            }
        }
    }
    /// Adds `notice` as the newest, not seen. A full log first drops its oldest notice.
    pub fn push(&mut self, notice: Notice) {
        if self.notices.len() == NOTICES_MAX {
            self.notices.pop_front();
            self.dropped += 1;
        }
        self.notices.push_back((notice, false));
    }

    /// [`NoticeLog::push`], but the same notice again while the newest one is it and is not
    /// seen yet is not kept again (contract change UXR-C2, `ux.md` 2.1.2, [출발점]): a key whose
    /// command cannot run, pressed again and again, does not fill the log with one text. Other
    /// notices (a refused safety press among them) are each kept. `false`: not kept again.
    pub fn push_unless_newest(&mut self, notice: Notice) -> bool {
        if self
            .notices
            .back()
            .is_some_and(|(newest, seen)| !seen && *newest == notice)
        {
            return false;
        }
        self.push(notice);
        true
    }

    /// How many notices the log keeps.
    pub fn len(&self) -> usize {
        self.notices.len()
    }

    /// Whether the log keeps no notice.
    pub fn is_empty(&self) -> bool {
        self.notices.is_empty()
    }

    /// How many notices are not seen.
    pub fn unseen(&self) -> usize {
        self.notices.iter().filter(|(_, seen)| !seen).count()
    }

    /// How many notices a full log dropped since it was made.
    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    /// The notices kept, oldest first, each with whether it was seen.
    pub fn notices(&self) -> impl Iterator<Item = (&Notice, bool)> {
        self.notices.iter().map(|(notice, seen)| (notice, *seen))
    }

    /// The notice the item shows: the newest one not seen; `None` when every notice was seen.
    pub fn shown(&self) -> Option<&Notice> {
        self.notices
            .iter()
            .rev()
            .find(|(_, seen)| !seen)
            .map(|(notice, _)| notice)
    }

    /// Marks every notice seen: the notice list showed them all (package UXR-FLOW). `false`
    /// when none was unseen.
    pub fn mark_all_seen(&mut self) -> bool {
        let mut changed = false;
        for (_, seen) in &mut self.notices {
            changed |= !*seen;
            *seen = true;
        }
        changed
    }

    /// Marks the shown notice seen. `false` when no notice was shown.
    pub fn mark_shown_seen(&mut self) -> bool {
        match self.notices.iter_mut().rev().find(|(_, seen)| !seen) {
            Some((_, seen)) => {
                *seen = true;
                true
            }
            None => false,
        }
    }

    /// The line of the message item: the shown notice's text on one line, ` 외 {n}건` when `n`
    /// more are not seen, and ` · 버린 알림 {d}건` when the log dropped `d`; the tooltip holds
    /// the notice's full text. `None` when no notice is shown: the item is empty.
    pub fn line_in(&self, lang: hbs_ui::UiLanguage) -> Option<StatusLine> {
        let notice = self.shown()?;
        let mut counts = more_text_in(lang, self.unseen() - 1);
        if self.dropped > 0 {
            // One in the singular (`ux.md` 13.3, package UXR-FIN2).
            let dropped = self.dropped;
            let noun = if dropped == 1 { "notice" } else { "notices" };
            counts.push_str(&hbs_ui::ui_format!(
                lang,
                " · {dropped} discarded {noun}",
                " · 버린 알림 {dropped}건"
            ));
        }
        let text = format!("{}{counts}", notice.text);
        // The counts are drawn after the cut text, never cut, and are in the tooltip too
        // (FR-UXA-39).
        Some(StatusLine::new(notice.level.kind(), &text, notice.text.clone()).with_tail(&counts))
    }
}

pub(super) trait NoticeError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String;
}
impl NoticeError for hbs_shell::ShellError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.text_in(lang)
    }
}
impl NoticeError for hbs_station::StationError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.message_in(crate::text::model_language(lang))
    }
}
impl NoticeError for hbs_runs::RunError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.message_in(crate::text::model_language(lang))
    }
}
impl NoticeError for hbs_ui::modal::ModalError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.text_in(lang).into()
    }
}
impl NoticeError for hbs_view_run::RunPanelError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.text(lang)
    }
}

impl NoticeError for hbs_shell::TabError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.text_in(lang)
    }
}

impl NoticeError for hbs_view_results::ResultsViewError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.text_in(lang)
    }
}

impl NoticeError for hbs_view_source::SourceViewError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.text_in(lang)
    }
}
impl NoticeError for hbs_workspace::ProjectError {
    fn notice_text(&self, lang: hbs_ui::UiLanguage) -> String {
        self.message_in(crate::text::model_language(lang)).into()
    }
}
