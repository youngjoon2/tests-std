//! The values of closing the window (contract 48; S2-CG plan 6.2, 6.3 item 6; `ux.md` 2.1.1
//! "창을 닫을 때"): the confirmation's strings, its message, and the events of the flow.
//!
//! The shell asks and reports; it never saves and never closes the window itself. The
//! registrant saves on `TabEvent::SaveRequested`, reports each outcome with
//! `Shell::report_saved` or `Shell::report_save_failed`, and closes the window after
//! `WindowEvent::CloseConfirmed`.

use crate::TabId;
use hbs_ui::{UiLanguage, UiPhrase};

/// The title of the window-close confirmation.
pub const CLOSE_WINDOW_TITLE: UiPhrase = UiPhrase::new("Unsaved changes", "저장 안 된 변경");
/// The answers of the window-close confirmation, in this order.
pub const CLOSE_WINDOW_CHOICES: [UiPhrase; 3] = [
    UiPhrase::new("Save all", "모두 저장"),
    UiPhrase::new("Discard", "저장 안 함"),
    UiPhrase::new("Cancel", "취소"),
];
/// The answer focused when the confirmation is shown, which is also the one `escape`
/// chooses: `취소`, the answer that changes nothing.
pub const CLOSE_WINDOW_CANCEL: usize = 2;
/// The titles the message names; the rest are counted as `외 {n}개` ([출발점], `ux.md` 2.1.1).
pub const CLOSE_WINDOW_NAMES_MAX: usize = 8;

/// The message of the window-close confirmation for the dirty tabs titled `titles`, in strip
/// order: each title in quotes, separated by `, `, at most [`CLOSE_WINDOW_NAMES_MAX`] of them
/// and `외 {n}개` for the rest, then `의 변경 내용을 저장할까요?`. Titles are named as given.
/// With no title the list part is empty; the shell asks only while a tab is dirty.
pub fn close_window_message(titles: &[&str]) -> String {
    close_window_message_in(titles, UiLanguage::Korean)
}
/// [`close_window_message`] in `language`: `Save changes to 'a', 'b' and {n} more?` in English.
pub fn close_window_message_in(titles: &[&str], language: UiLanguage) -> String {
    let named = titles.len().min(CLOSE_WINDOW_NAMES_MAX);
    let mut list = titles[..named]
        .iter()
        .map(|title| format!("'{title}'"))
        .collect::<Vec<_>>()
        .join(", ");
    let rest = titles.len() - named;
    if rest > 0 {
        list.push_str(&hbs_ui::ui_format!(
            language,
            " and {rest} more",
            " 외 {rest}개"
        ));
    }
    hbs_ui::ui_format!(
        language,
        "Save changes to {list}?",
        "{list}의 변경 내용을 저장할까요?"
    )
}

/// What happened to a request to close the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WindowEvent {
    /// The shell took a request to close the window (the window's close button, the system's
    /// close, `Shell::request_close_window`). One of the two below follows, now or later.
    CloseRequested,
    /// The window may close: no tab was dirty, the answer was `저장 안 함`, or every tab of
    /// a `모두 저장` was reported saved and none of them is dirty. The registrant closes it.
    CloseConfirmed,
    /// The window stays.
    CloseCancelled { reason: CloseCancel },
}

/// Why a request to close the window ended without closing it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CloseCancel {
    /// The answer was `취소`, or `escape`.
    Answered,
    /// The session changed before the close finished.
    SessionChanged,
    /// The host could not confirm a safe end for the session.
    SafetyUnconfirmed { reason: crate::OneLine },
    /// During a pending close the registrant reported that the save of `tab` did not write.
    SaveFailed { tab: TabId },
    /// During a pending close `tab` was edited: it became dirty, or it was still dirty when its
    /// save was reported.
    Edited { tab: TabId },
}

/// An accepted request to put one bench session into a confirmed safe state and close it.
/// Only a reply carrying this same request can continue a window close.
#[derive(Clone, Debug)]
pub struct BenchCloseRequest(std::rc::Rc<u64>);

impl BenchCloseRequest {
    pub(crate) fn new(session: u64) -> Self {
        Self(std::rc::Rc::new(session))
    }

    pub fn session(&self) -> u64 {
        *self.0
    }
}

impl PartialEq for BenchCloseRequest {
    fn eq(&self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for BenchCloseRequest {}
