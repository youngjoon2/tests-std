//! Document tabs of the center strip and the unsaved-changes confirmation (contract 46;
//! S1-CG plan 2.4, 2.5, 3.6).
//!
//! The shell knows a tab as an id the registrant chose, a title, an optional tooltip, a
//! dirty flag the registrant sets, and an opaque focusable view. It knows no path, no
//! document and no revision, and it never saves: saving and closing are requests it
//! reports as [`TabEvent`]s.

use gpui::{AnyView, App, Entity, FocusHandle, Focusable, Render, SharedString};
use std::fmt;

/// The title of the unsaved-changes confirmation.
pub const UNSAVED_CONFIRM_TITLE: &str = "저장 안 된 변경";
/// The detail line of the unsaved-changes confirmation.
pub const UNSAVED_CONFIRM_DETAIL: &str = "저장하지 않으면 변경 내용이 사라집니다.";
/// The answers of the unsaved-changes confirmation, in this order.
pub const UNSAVED_CONFIRM_CHOICES: [&str; 3] = ["저장", "저장 안 함", "취소"];
/// The answer focused when the confirmation is shown, which is also the one `escape`
/// chooses: `취소`, the answer that changes nothing.
pub const UNSAVED_CONFIRM_CANCEL: usize = 2;

/// The message of the unsaved-changes confirmation for the tab titled `title`.
pub fn unsaved_confirm_message(title: &str) -> String {
    format!("'{title}'의 변경 내용을 저장할까요?")
}

/// The id of a document tab, chosen by its registrant. Opaque text; it is not a path.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TabId(SharedString);

impl TabId {
    /// `None` when `text` is empty or only white space.
    pub fn new(text: impl Into<SharedString>) -> Option<TabId> {
        let text = text.into();
        if text.trim().is_empty() {
            None
        } else {
            Some(TabId(text))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A document tab to open: built by its registrant, handed to `Shell::open_tab`. A tab
/// starts clean and without a tooltip of its own.
#[expect(
    dead_code,
    reason = "contract 46 skeleton: the strip that shows and focuses document tabs comes with package S1-G2"
)]
pub struct DocumentTab {
    pub(crate) id: TabId,
    pub(crate) title: SharedString,
    pub(crate) tooltip: Option<SharedString>,
    pub(crate) dirty: bool,
    pub(crate) view: AnyView,
    pub(crate) focus: FocusHandle,
}

impl DocumentTab {
    /// A clean tab without a tooltip of its own that shows `view`. The tab keeps the view
    /// alive and takes its focus handle now, so the shell can focus it without reading it.
    pub fn new<V: Render + Focusable>(
        id: TabId,
        title: impl Into<SharedString>,
        view: Entity<V>,
        cx: &App,
    ) -> DocumentTab {
        DocumentTab {
            id,
            title: title.into(),
            tooltip: None,
            dirty: false,
            focus: view.focus_handle(cx),
            view: view.into(),
        }
    }

    /// The first line of the tab's tooltip; without it the tooltip starts with the title. It
    /// follows the rule of the title: `Shell::open_tab` refuses a tab whose tooltip line is
    /// empty, only white space or holds a line break, with `TabError::InvalidTitle` (the lead's
    /// answer f to row 3). This builder checks nothing.
    pub fn tooltip(self, text: impl Into<SharedString>) -> DocumentTab {
        DocumentTab {
            tooltip: Some(text.into()),
            ..self
        }
    }

    /// Whether the tab opens dirty (`저장 안 됨`).
    pub fn dirty(self, dirty: bool) -> DocumentTab {
        DocumentTab { dirty, ..self }
    }
}

/// One open document tab as the shell shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabInfo {
    pub id: TabId,
    pub title: SharedString,
    pub dirty: bool,
}

/// A tab request the shell refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabError {
    /// No open document tab has this id.
    UnknownTab(TabId),
    /// A document tab with this id is open already; the caller activates it itself.
    DuplicateId(TabId),
    /// The title, or the first line of the tooltip when one is given, is empty, only white
    /// space, or holds a line break (CR or LF): the rule of a command title
    /// (`RegistrationError::InvalidTitle`). The tooltip line follows the title's rule (the
    /// lead's answer f to row 3).
    InvalidTitle,
    /// A close request for a dirty tab while the palette or the confirmation is shown.
    OverlayOpen,
    /// Contract 46 skeleton: the body comes with package S1-G2.
    NotInThisStage,
}

impl fmt::Display for TabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownTab(id) => write!(f, "열려 있지 않은 탭: {}", id.as_str()),
            Self::DuplicateId(id) => write!(f, "이미 열린 탭: {}", id.as_str()),
            Self::InvalidTitle => {
                f.write_str("탭의 제목이나 툴팁 첫 줄이 비었거나 줄바꿈이 있습니다")
            }
            Self::OverlayOpen => f.write_str("팔레트나 닫기 확인이 떠 있습니다"),
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for TabError {}

/// What happened to a document tab. The registrant answers `SaveRequested` and `Closed`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TabEvent {
    /// The tab was added to the strip (always followed by `Activated`).
    Opened { id: TabId },
    /// The tab became the active entry of the strip.
    Activated { id: TabId },
    /// Saving was asked for: by `ctrl-s` or the command `탭: 저장` (`then_close: false`), or
    /// by the answer `저장` of the confirmation (`then_close: true`). The tab stays open.
    /// `then_close` only says that the registrant asks to close again after a successful
    /// save; the shell closes nothing by itself.
    SaveRequested { id: TabId, then_close: bool },
    /// The tab left the strip; every close ends in exactly one `Closed`.
    Closed { id: TabId },
}
