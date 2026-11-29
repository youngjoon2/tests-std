//! Document tabs of the center strip and the unsaved-changes confirmation (contract 46;
//! S1-CG plan 2.4, 2.5, 3.6), and the tab with subviews (contract 55).
//!
//! The shell knows a tab as an id the registrant chose, a title, an optional tooltip, a
//! dirty flag the registrant sets, and an opaque focusable view, or from contract 55 the
//! subviews the registrant gave it. It knows no path, no document and no revision, and it
//! never saves: saving and closing are requests it reports as [`TabEvent`]s.

use crate::{Subview, SubviewId};
use gpui::{AnyView, App, Entity, FocusHandle, Focusable, Render, SharedString};
use hbs_ui::{UiLanguage, UiPhrase};

/// The title of the unsaved-changes confirmation.
pub const UNSAVED_CONFIRM_TITLE: UiPhrase = UiPhrase::new("Unsaved changes", "저장 안 된 변경");
/// The detail line of the unsaved-changes confirmation.
pub const UNSAVED_CONFIRM_DETAIL: UiPhrase = UiPhrase::new(
    "Your changes will be lost if you discard them.",
    "저장하지 않으면 변경 내용이 사라집니다.",
);
/// The answers of the unsaved-changes confirmation, in this order.
pub const UNSAVED_CONFIRM_CHOICES: [UiPhrase; 3] = [
    UiPhrase::new("Save", "저장"),
    UiPhrase::new("Discard", "저장 안 함"),
    UiPhrase::new("Cancel", "취소"),
];
/// The answer focused when the confirmation is shown, which is also the one `escape`
/// chooses: `취소`, the answer that changes nothing.
pub const UNSAVED_CONFIRM_CANCEL: usize = 2;

/// The message of the unsaved-changes confirmation for the tab titled `title` in `language`.
/// The title is named as given.
pub fn unsaved_confirm_message_in(language: UiLanguage, title: &str) -> String {
    hbs_ui::ui_format!(
        language,
        "Save changes to '{title}'?",
        "'{title}'의 변경 내용을 저장할까요?"
    )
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
pub struct DocumentTab {
    pub(crate) id: TabId,
    pub(crate) title: SharedString,
    pub(crate) tooltip: Option<SharedString>,
    pub(crate) dirty: bool,
    pub(crate) body: TabBody,
    pub(crate) toolbar: Option<(AnyView, Option<&'static str>)>,
}

/// What a document tab holds: one view (contracts 46 and 48), or from contract 55 its
/// subviews in the order of the switch strip, one at least (`hbs_shell.md` 55.4).
pub(crate) enum TabBody {
    View { view: AnyView, focus: FocusHandle },
    Subviews(Vec<Subview>),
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
            toolbar: None,
            body: TabBody::View {
                focus: view.focus_handle(cx),
                view: view.into(),
            },
        }
    }

    /// A clean tab without a tooltip of its own whose body is one of its subviews, `first`
    /// and then `rest` in the order of the switch strip: the first is active when the tab
    /// opens (contract 55, `hbs_shell.md` 55.4). A tab has one subview at least by this
    /// signature; the shell checks the ids when the tab opens. Building calls nothing.
    pub fn with_subviews(
        id: TabId,
        title: impl Into<SharedString>,
        first: Subview,
        rest: impl IntoIterator<Item = Subview>,
    ) -> DocumentTab {
        DocumentTab {
            id,
            title: title.into(),
            tooltip: None,
            dirty: false,
            toolbar: None,
            body: TabBody::Subviews(std::iter::once(first).chain(rest).collect()),
        }
    }

    /// Puts live, document-owned content before the view selector and the registered Run
    /// command after it when supplied. Other document kinds only show their content
    /// and view selector. The content follows this document across subview changes.
    pub fn editor_toolbar(
        mut self,
        content: impl Into<AnyView>,
        run_command: impl Into<Option<&'static str>>,
    ) -> Self {
        self.toolbar = Some((content.into(), run_command.into()));
        self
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
    /// A close request for a dirty tab while an overlay is shown (in stage 1: the palette or
    /// the confirmation; contract 48 adds the finder, the window-close confirmation and a
    /// registrant's question; contract 55 a registrant's dialog), and from contract 55 a choice
    /// of subview while an overlay is shown.
    OverlayOpen,
    /// The open tab `tab` has no subview `subview`; a tab without subviews has none
    /// (contract 55).
    UnknownSubview { tab: TabId, subview: SubviewId },
    /// Two subviews of the tab to open have this id: the first subview, in strip order, whose
    /// id an earlier one has (contract 55).
    DuplicateSubview(SubviewId),
}

impl TabError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::UnknownTab(id) => hbs_ui::ui_format!(
                lang,
                "Tab not open: {}",
                "열려 있지 않은 탭: {}",
                id.as_str()
            ),
            Self::DuplicateId(id) => hbs_ui::ui_format!(
                lang,
                "Tab already open: {}",
                "이미 열린 탭: {}",
                id.as_str()
            ),
            Self::InvalidTitle => lang
                .label(
                    "Tab title or tooltip is empty or contains a line break",
                    "탭의 제목이나 툴팁 첫 줄이 비었거나 줄바꿈이 있습니다",
                )
                .into(),
            Self::OverlayOpen => lang
                .label("Another overlay is open", "겹침 층이 떠 있습니다")
                .into(),
            Self::UnknownSubview { tab, subview } => hbs_ui::ui_format!(
                lang,
                "Tab {} has no subview {subview}",
                "탭 {}에 없는 하위 보기: {subview}",
                tab.as_str()
            ),
            Self::DuplicateSubview(id) => hbs_ui::ui_format!(
                lang,
                "Duplicate subview ID: {id}",
                "하위 보기 id가 겹칩니다: {id}"
            ),
        }
    }
}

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
    /// The tab `id` shows its subview `subview` now; it comes after focus moved to that subview
    /// (contract 55, `hbs_shell.md` 55.4).
    SubviewChanged { id: TabId, subview: SubviewId },
}
