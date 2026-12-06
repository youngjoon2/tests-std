//! The three status items of the assembly (`hbstudio.md` 49.7; S2-CG plan 7.4 item 7, OD-24;
//! `ux.md` 1, 3).
//!
//! Written by contract row c1: the ids, the words, the line and frame values and the two pure
//! functions that word a document snapshot and a settings snapshot. The `Render` entities that
//! draw the lines with kit parts are `items` (package S2-G7, 49.17).

use gpui::SharedString;
use hbs_ui::{StatusTone, icons::Icon};
use hbs_view_settings::{SETTINGS_ITEMS, no_folder_reason_in};
use hbs_workspace::{DocumentSnapshot, SettingState, SettingsFile, SettingsSnapshot, Stored};

use crate::text::save_error_text_in;

/// The status item of the active document tab.
pub const STATUS_DOCUMENT: &str = "hbstudio.status.document";
/// The status item of the settings state.
pub const STATUS_SETTINGS: &str = "hbstudio.status.settings";
/// The status item of the notices.
pub const STATUS_MESSAGE: &str = "hbstudio.status.message";
/// The three items in the order the assembly registers them, after the shell's own buttons
/// (`ux.md` 1, [출발점]).
pub const STATUS_ITEMS: [&str; 3] = [STATUS_DOCUMENT, STATUS_SETTINGS, STATUS_MESSAGE];
/// The status item of the waiting and time signals (package UXR-FLOW): registered after the
/// three, so it is not one of `STATUS_ITEMS`.
pub const STATUS_SIGNALS: &str = "hbstudio.status.signals";

/// The document word of `ux.md` 3: the document has edits that are not saved.
pub const STATUS_UNSAVED: &str = "저장 안 됨";
/// The document word of `ux.md` 3: the document's bytes are being written.
pub const STATUS_SAVING: &str = "저장 중";
/// The head of the message of a failed save (`ux.md` 1).
pub const STATUS_SAVE_FAILED: &str = "저장하지 못함";
/// The settings file cannot be used (`ux.md` 11, plan 7.4 item 7).
pub const STATUS_SETTINGS_FILE_ERROR: &str = "설정 파일 오류";
/// The head of an invalid value (plan 7.4 item 7): `잘못된 설정: {이름}`.
pub const STATUS_SETTINGS_INVALID: &str = "잘못된 설정";
/// The settings file changed on disk since it was read; nothing is written until it is read
/// again [출발점]: the words of `hbs_view_settings::refusal_text_in` for that refusal.
pub const STATUS_SETTINGS_CHANGED_ON_DISK: &str = "디스크의 설정 파일이 바뀜";
/// A value that could not be written to the file (plan 7.4 item 7).
pub const STATUS_SETTINGS_NOT_STORED: &str = "설정이 저장되지 않음";

/// What a status line says, beside its text (ER-1: nobody branches on the text).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusKind {
    /// `저장 안 됨` of the active document.
    Unsaved,
    /// `저장 중` of the active document.
    Saving,
    /// `저장하지 못함: {원인}` of the active document.
    SaveFailed,
    /// The settings folder is not known: `쓸 수 없음(설정 폴더를 알 수 없음: …)`.
    SettingsUnavailable,
    /// The settings file cannot be used: `설정 파일 오류`.
    SettingsFileError,
    /// A value of the file is invalid: `잘못된 설정: {이름}`.
    SettingsInvalid,
    /// The file changed on disk since it was read.
    SettingsChangedOnDisk,
    /// A value could not be written.
    SettingsNotStored,
    /// A notice of the notice log, refused or failed work.
    NoticeError,
    /// A notice of the notice log, a refusal the user can correct.
    NoticeWarning,
    /// The armed bench's idle limit (package UXR-FLOW): the bench panel's countdown.
    IdleLimit,
    /// A bench run held with the equipment powered and its pause limit (package UXR-FLOW).
    PauseLimit,
    /// The app waits for a person's answer (package UXR-FLOW).
    Waiting,
    /// The active document's file changed on disk or is gone, as the window's activation found
    /// (package UXR-WORK, `ux.md` 4.7).
    ChangedOnDisk,
}

impl StatusKind {
    /// The icon the item draws before the text [출발점] (`ux.md` 3: a label has an icon and
    /// words; the icons are the kit's set, OD-24).
    pub const fn icon(self) -> Icon {
        match self {
            StatusKind::Unsaved => Icon::File,
            StatusKind::Saving => Icon::Refresh,
            StatusKind::SaveFailed
            | StatusKind::SettingsUnavailable
            | StatusKind::SettingsFileError
            | StatusKind::SettingsNotStored
            | StatusKind::NoticeError => Icon::Error,
            StatusKind::SettingsInvalid
            | StatusKind::SettingsChangedOnDisk
            | StatusKind::NoticeWarning
            | StatusKind::IdleLimit
            | StatusKind::PauseLimit
            | StatusKind::Waiting
            | StatusKind::ChangedOnDisk => Icon::Warning,
        }
    }

    /// The tone of the kit's `StatusLabel` [출발점].
    pub const fn tone(self) -> StatusTone {
        match self {
            StatusKind::Unsaved | StatusKind::Saving => StatusTone::Info,
            StatusKind::SaveFailed
            | StatusKind::SettingsUnavailable
            | StatusKind::SettingsFileError
            | StatusKind::SettingsNotStored
            | StatusKind::NoticeError => StatusTone::Error,
            StatusKind::SettingsInvalid
            | StatusKind::SettingsChangedOnDisk
            | StatusKind::NoticeWarning
            | StatusKind::IdleLimit
            | StatusKind::PauseLimit
            | StatusKind::Waiting
            | StatusKind::ChangedOnDisk => StatusTone::Warning,
        }
    }
}

/// One line of a status item: its kind, the one line it shows and the full text of its
/// tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLine {
    pub kind: StatusKind,
    /// One line: no CR and no LF.
    pub text: SharedString,
    /// The full text.
    pub tooltip: SharedString,
    /// The end of `text` that is drawn beside the cut text and never cut: the message's
    /// counts `외 {n}건 · 버린 알림 {d}건` (FR-UXA-39). `None` for a line without one.
    pub tail: Option<SharedString>,
}

impl StatusLine {
    /// A line of `kind` whose tooltip is `tooltip` and whose text is `text` with every run of
    /// CR and LF made one space.
    pub fn new(kind: StatusKind, text: &str, tooltip: impl Into<SharedString>) -> StatusLine {
        StatusLine {
            kind,
            text: one_line(text).into(),
            tooltip: tooltip.into(),
            tail: None,
        }
    }

    /// The line with `tail`, the end of its text, drawn after the cut part and added to its
    /// tooltip; an empty `tail` changes nothing.
    pub fn with_tail(mut self, tail: &str) -> StatusLine {
        if !tail.is_empty() && self.text.ends_with(tail) {
            self.tooltip = format!("{}{tail}", self.tooltip).into();
            self.tail = Some(tail.to_owned().into());
        }
        self
    }

    /// The icon of the line's kind.
    pub const fn icon(&self) -> Icon {
        self.kind.icon()
    }
}

/// What the three items hold now (49.7): not a reading of the screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusFrame {
    /// `STATUS_DOCUMENT`: no line, or the lines of [`document_status_in`].
    pub document: Vec<StatusLine>,
    /// `STATUS_SETTINGS`: the line of [`settings_status_in`].
    pub settings: Option<StatusLine>,
    /// `STATUS_MESSAGE`: the line of `NoticeLog::line`.
    pub message: Option<StatusLine>,
    /// `STATUS_SIGNALS` (package UXR-FLOW): the idle limit, the pause limit and the waits for a
    /// person, each a line while it holds.
    pub signals: Vec<StatusLine>,
}

/// The lines of `STATUS_DOCUMENT` for the active document tab's snapshot, `None` when no
/// document tab is active (49.7, `ux.md` 1): `저장 안 됨` when it is dirty, `저장 중` while a
/// save runs, both when both, and then `저장하지 못함: {원인}` when its last save failed. No
/// line when none of these holds.
pub fn document_status_in(
    lang: hbs_ui::UiLanguage,
    snapshot: Option<&DocumentSnapshot>,
) -> Vec<StatusLine> {
    let Some(snapshot) = snapshot else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    if snapshot.dirty {
        lines.push(StatusLine::new(
            StatusKind::Unsaved,
            lang.label("Unsaved", STATUS_UNSAVED),
            lang.label("Unsaved", STATUS_UNSAVED),
        ));
    }
    if snapshot.saving.is_some() {
        lines.push(StatusLine::new(
            StatusKind::Saving,
            lang.label("Saving", STATUS_SAVING),
            lang.label("Saving", STATUS_SAVING),
        ));
    }
    if let Some(error) = &snapshot.save_error {
        let text = save_error_text_in(lang, error);
        lines.push(StatusLine::new(StatusKind::SaveFailed, &text, text.clone()));
    }
    lines
}

/// The line of `STATUS_SETTINGS` for a settings snapshot (49.7, `ux.md` 1, plan 7.4 item 7),
/// `None` while nothing of these holds. The problems, in this order: a file that cannot be
/// used (the folder is not known, or the file is broken, unreadable or too large); each
/// invalid value, in the order of `SETTINGS_ITEMS`; the file changed on disk; each value not
/// written, in the same order. The line names the first and adds ` 외 {n}건` for the others;
/// the tooltip names all, joined by ` · `. A file not read yet is no problem.
pub fn settings_status_in(
    lang: hbs_ui::UiLanguage,
    snapshot: &SettingsSnapshot,
) -> Option<StatusLine> {
    let mut problems: Vec<(StatusKind, String)> = Vec::new();
    match &snapshot.file {
        SettingsFile::NoFolder(error) => problems.push((
            StatusKind::SettingsUnavailable,
            hbs_ui::ui_format!(
                lang,
                "Unavailable ({})",
                "쓸 수 없음({})",
                no_folder_reason_in(lang, error)
            ),
        )),
        SettingsFile::Broken(_) | SettingsFile::Unreadable(_) | SettingsFile::TooLarge { .. } => {
            problems.push((
                StatusKind::SettingsFileError,
                lang.label("Settings file error", STATUS_SETTINGS_FILE_ERROR)
                    .to_owned(),
            ))
        }
        SettingsFile::NotRead | SettingsFile::Missing | SettingsFile::Read => {}
    }
    for item in &SETTINGS_ITEMS {
        if let Some(SettingState::Invalid { .. }) = snapshot.values.get(item.key.index()) {
            problems.push((
                StatusKind::SettingsInvalid,
                format!(
                    "{}: {}",
                    lang.label("Invalid setting", STATUS_SETTINGS_INVALID),
                    item.label_in(lang)
                ),
            ));
        }
    }
    if snapshot.changed_on_disk {
        problems.push((
            StatusKind::SettingsChangedOnDisk,
            lang.label(
                "Settings file changed on disk",
                STATUS_SETTINGS_CHANGED_ON_DISK,
            )
            .to_owned(),
        ));
    }
    for item in &SETTINGS_ITEMS {
        if let Some(Stored::No(_)) = snapshot.stored.get(item.key.index()) {
            problems.push((
                StatusKind::SettingsNotStored,
                format!(
                    "{}: {}",
                    lang.label("Setting was not saved", STATUS_SETTINGS_NOT_STORED),
                    item.label_in(lang)
                ),
            ));
        }
    }
    let (kind, first) = problems.first()?;
    let mut text = first.clone();
    text.push_str(&more_text_in(lang, problems.len() - 1));
    let tooltip = problems
        .iter()
        .map(|(_, text)| text.as_str())
        .collect::<Vec<_>>()
        .join(" · ");
    Some(StatusLine::new(*kind, &text, tooltip))
}

/// ` 외 {n}건` for `n` more, the empty text for none [출발점] (`ux.md` 1: "더 있으면 그 수").
pub fn more_text_in(lang: hbs_ui::UiLanguage, more: usize) -> String {
    if more == 0 {
        String::new()
    } else {
        hbs_ui::ui_format!(lang, " and {more} more", " 외 {more}건")
    }
}

/// `text` with every run of CR and LF made one space.
pub(crate) fn one_line(text: &str) -> String {
    let mut line = String::with_capacity(text.len());
    let mut in_break = false;
    for c in text.chars() {
        if c == '\r' || c == '\n' {
            if !in_break {
                line.push(' ');
            }
            in_break = true;
        } else {
            line.push(c);
            in_break = false;
        }
    }
    line
}
