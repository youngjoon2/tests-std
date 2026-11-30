//! Commands of the palette (contract 46; S1-CG plan 3.6).
//!
//! The registrant (the assembly of stage 2) registers every command it has; the shell adds
//! four of its own for the document tabs. A command's `run` is deferred: it runs after the
//! shell's update has ended, so it may call any method of the shell. Its availability check
//! is synchronous: it runs inside the shell's update and gets what it may need from the
//! shell as a [`CommandContext`].

use crate::{DialogId, FinderId, TabId};
use gpui::{App, SharedString, Window};
use hbs_ui::UiPhrase;
use std::rc::Rc;

/// The id of the shell command that asks to save the active document tab (`ctrl-s`).
pub const COMMAND_TAB_SAVE: &str = "shell.tab.save";
/// The id of the shell command that asks to close the active document tab (`ctrl-w`).
pub const COMMAND_TAB_CLOSE: &str = "shell.tab.close";
/// The id of the shell command that activates the next entry of the strip (`ctrl-pagedown`).
pub const COMMAND_TAB_NEXT: &str = "shell.tab.next";
/// The id of the shell command that activates the previous entry (`ctrl-pageup`).
pub const COMMAND_TAB_PREVIOUS: &str = "shell.tab.previous";
/// The four shell commands as `(id, title in both languages, key hint)`, in the order the
/// palette lists them after the registered commands (`ux.md` 2.1.2).
pub const SHELL_COMMANDS: [(&str, UiPhrase, &str); 4] = [
    (
        COMMAND_TAB_SAVE,
        UiPhrase::new("Tab: Save", "탭: 저장"),
        "Ctrl+S",
    ),
    (
        COMMAND_TAB_CLOSE,
        UiPhrase::new("Tab: Close", "탭: 닫기"),
        "Ctrl+W",
    ),
    (
        COMMAND_TAB_NEXT,
        UiPhrase::new("Tab: Next tab", "탭: 다음 탭"),
        "Ctrl+PageDown",
    ),
    (
        COMMAND_TAB_PREVIOUS,
        UiPhrase::new("Tab: Previous tab", "탭: 이전 탭"),
        "Ctrl+PageUp",
    ),
];
/// The id of the registrant's command that `ctrl-,` runs: `설정: 설정 열기`, registered by the
/// assembly (contract 48). The shell owns the key, not the screen.
pub const SETTINGS_OPEN: &str = "shell.settings.open";
/// The id of the registrant's command that `f4` runs: start a run, through the run settings
/// screen (contract 55, `hbs_shell.md` 55.3). The registrant gives its title and screen.
pub const RUN_START: &str = "shell.run.start";
/// The id of the registrant's command that `shift-f5` runs: stop the run (contract 55).
pub const RUN_STOP: &str = "shell.run.stop";
/// The id of the registrant's command that `ctrl-shift-f5` runs: the last run again with the
/// same choice (contract 55).
pub const RUN_RERUN: &str = "shell.run.rerun";
/// The id of the registrant's command that `ctrl-shift-m` runs: show the problems (contract
/// 55).
pub const PROBLEMS_SHOW: &str = "shell.problems.show";

/// A key of the shell that runs the registered command bound to it ([`Command::bound_to`]),
/// whatever that command's id (package FU-GB). The shell owns the key and its binding; the
/// registrant owns the command and its id, so the shell holds no id of the registrant's. The
/// keys whose command id the shell fixes are the constants above (`SETTINGS_OPEN`, `RUN_START`,
/// ...) and `DEBUG_COMMANDS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommandKey {
    /// `ctrl-shift-r` (`ShellAction::OpenReview` of `KEYMAP`).
    OpenReview,
    /// `TEST_FORMAT_KEY`, bound by `install_debug_keymap`.
    SwitchTestFormat,
}
/// The reason of the save and close commands while no document tab is active.
pub const UNAVAILABLE_NO_DOCUMENT_TAB: &str = "열린 문서 탭 없음";
/// The reason of the next and previous commands while the strip has fewer than two entries.
pub const UNAVAILABLE_NO_OTHER_TAB: &str = "옮겨 갈 탭 없음";
/// The placeholder of the palette's query field.
pub const PALETTE_PLACEHOLDER: &str = "명령 실행";
/// What the palette's list shows when no command matches the query.
pub const PALETTE_EMPTY: &str = "일치하는 명령 없음";

/// What the shell knows when a command is listed or run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandContext {
    /// The active document tab; `None` while a registered panel or nothing is active.
    pub active_tab: Option<TabId>,
    /// The selected document subview, when the active tab has a switch strip.
    pub active_subview: Option<crate::SubviewId>,
    /// The registered panel in the last focused content region. Overlays preserve its identity.
    pub focused_panel: Option<SharedString>,
}

/// One line of text the palette can show: not empty, not only white space, and without a
/// line break (CR or LF), because the kit's picker refuses a row with one. Checked when made
/// (plan G-7). The reason of an unavailable command and the description of a command are of
/// this type (the lead's answer to row 2, requests 1 and 3).
#[derive(Clone, Debug)]
pub struct OneLine(SharedString, Option<SharedString>);

// The one-line contract identifies a value by its source spelling. Its optional
// presentation is selected independently, as with diagnostic messages.
impl PartialEq for OneLine {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Eq for OneLine {}
impl std::hash::Hash for OneLine {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&self.0, state)
    }
}

impl OneLine {
    /// `None` when `text` is empty, only white space, or holds a CR or an LF.
    pub fn new(text: impl Into<SharedString>) -> Option<OneLine> {
        let text = text.into();
        if text.trim().is_empty() || text.contains(['\r', '\n']) {
            None
        } else {
            Some(OneLine(text, None))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn bilingual(english: &'static str, korean: &'static str) -> Option<Self> {
        Self::bilingual_shared(english.into(), korean.into())
    }
    /// As [`OneLine::bilingual`], for words made at run time (package FX-SAFE3: a reason that
    /// holds another value's text, such as the energization ledger's read failure). `None`
    /// when either half is not one line.
    pub fn bilingual_shared(english: SharedString, korean: SharedString) -> Option<Self> {
        let ko = Self::new(korean)?;
        let en = Self::new(english)?;
        Some(Self(ko.0, Some(en.0)))
    }
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> &str {
        lang.select(self.1.as_deref().unwrap_or(&self.0), &self.0)
    }

    /// A checked pair of the shell's own one-line words.
    fn pair(english: &'static str, korean: &'static str) -> Self {
        Self(korean.into(), Some(english.into()))
    }
    pub(crate) fn no_tab() -> Self {
        Self::pair("no open document tab", UNAVAILABLE_NO_DOCUMENT_TAB)
    }
    pub(crate) fn no_other_tab() -> Self {
        Self::pair("no other tab", UNAVAILABLE_NO_OTHER_TAB)
    }
    /// The text as a shared string, for a picker row.
    pub(crate) fn shared(&self) -> SharedString {
        self.0.clone()
    }
}

/// The answer of an availability check. An unavailable command is listed disabled with
/// `쓸 수 없음(reason)` (`ux.md` 3) and does not run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Availability {
    Available,
    Unavailable(OneLine),
}

pub(crate) type CommandRun = Rc<dyn Fn(&CommandContext, &mut Window, &mut App)>;
pub(crate) type AvailabilityCheck = Rc<dyn Fn(&CommandContext, &App) -> Availability>;

/// One command of the palette: an id, a title of the form `이름공간: 동작`, an optional
/// description, what it does, and when it can run. A command without a check is always
/// available.
pub struct Command {
    pub(crate) id: SharedString,
    pub(crate) title: SharedString,
    pub(crate) titles: Option<(&'static str, &'static str)>,
    pub(crate) description: Option<OneLine>,
    /// The key the palette's row shows, as the reader writes it (`Ctrl+F`); `None` when the
    /// registrant names none. A command the shell's own keymap runs shows its binding without
    /// one (`ux.md` 2.1.2, FR-UXA-27).
    pub(crate) key: Option<SharedString>,
    /// The shell's key that runs this command ([`Command::bound_to`]); `None` for a command no
    /// such key runs.
    pub(crate) bound: Option<CommandKey>,
    pub(crate) run: CommandRun,
    pub(crate) availability: Option<AvailabilityCheck>,
}

impl Command {
    /// A command that is always available and has no description. `run` is deferred: the
    /// shell calls it after its own update has ended, with the context of that moment, so it
    /// may read and update the shell. Building a command calls nothing. The title is checked
    /// by `Registry::add_command`.
    pub fn new(
        id: impl Into<SharedString>,
        title: impl Into<SharedString>,
        run: impl Fn(&CommandContext, &mut Window, &mut App) + 'static,
    ) -> Command {
        Command {
            id: id.into(),
            title: title.into(),
            titles: None,
            description: None,
            key: None,
            bound: None,
            run: Rc::new(run),
            availability: None,
        }
    }

    /// Gives the command the key that does what it does where the registrant's part handles
    /// it (an editor's key table), in gpui's notation (`ctrl-f`); the palette's row shows it as
    /// `Ctrl+F` (`ux.md` 2.1.2). Building calls nothing.
    pub fn key(self, keystroke: &str) -> Command {
        Command {
            key: Some(hbs_ui::key_label(keystroke).into()),
            ..self
        }
    }

    /// Binds the command to the shell's key `key` (package FU-GB): the key runs it as the
    /// palette does (deferred, its availability asked right before; nothing while an overlay is
    /// shown or while it cannot run), and the palette's row shows that key as it is bound from
    /// where the palette was opened, unless [`Command::key`] names one. A key no registered
    /// command is bound to does nothing. Two commands bound to one key are refused at
    /// registration (`RegistrationError::DuplicateKey`). Building calls nothing.
    pub fn bound_to(self, key: CommandKey) -> Command {
        Command {
            bound: Some(key),
            ..self
        }
    }

    pub fn titles(mut self, labels: Option<(&'static str, &'static str)>) -> Self {
        self.titles = labels;
        self
    }
    /// Gives the command a description, in place of any earlier one. The palette row shows
    /// it as the row's description (the kit picker's `detail`, `ux.md` 2.1.2); a command
    /// without one shows none. Building calls nothing.
    pub fn description(self, text: OneLine) -> Command {
        Command {
            description: Some(text),
            ..self
        }
    }

    /// Gives the command an availability check, in place of any earlier one. The check is
    /// synchronous: the shell asks it inside its own update when the palette opens and again
    /// right before running, so it must not read or update the shell. Building calls nothing.
    pub fn available_when(
        self,
        check: impl Fn(&CommandContext, &App) -> Availability + 'static,
    ) -> Command {
        Command {
            availability: Some(Rc::new(check)),
            ..self
        }
    }
}

/// A command, palette, overlay, dialog or panel request the shell refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellError {
    /// Another overlay is shown (the palette, a confirmation, a finder, a question or a
    /// registrant's dialog); it is closed or answered first (`hbs_shell.md` 46.6, 48.3, 55.5).
    OverlayOpen,
    /// No command has this id.
    UnknownCommand(SharedString),
    /// The command's check answered `Unavailable(reason)`; nothing ran.
    Unavailable { id: SharedString, reason: OneLine },
    /// A close of the window is pending after `모두 저장`; it ends first (contract 48).
    ClosePending,
    /// A review of unconfirmed channels requires visible evidence.
    EmptyBenchReview,
    /// No finder with this id is shown (contract 48).
    FinderNotShown(FinderId),
    /// No registrant's dialog with this id is shown (contract 55).
    DialogNotShown(DialogId),
    /// No registered panel has this id (contract 55).
    UnknownPanel(SharedString),
}

impl ShellError {
    pub fn text_in(&self, lang: hbs_ui::UiLanguage) -> String {
        match self {
            Self::OverlayOpen => lang
                .label("Another overlay is open", "다른 겹침 층이 떠 있습니다")
                .into(),
            Self::UnknownCommand(id) => {
                hbs_ui::ui_format!(lang, "Unknown command: {id}", "등록되지 않은 명령: {id}")
            }
            Self::Unavailable { id, reason } => hbs_ui::ui_format!(
                lang,
                "{id}: Unavailable ({})",
                "{id}: 쓸 수 없음({})",
                reason.text_in(lang)
            ),
            Self::EmptyBenchReview => lang
                .label(
                    "No channel state for closing the window",
                    "창 닫기에 필요한 채널 상태가 비어 있습니다",
                )
                .into(),
            Self::ClosePending => lang
                .label(
                    "Window close is waiting for save",
                    "창 닫기가 저장을 기다리는 중입니다",
                )
                .into(),
            Self::FinderNotShown(id) => {
                hbs_ui::ui_format!(lang, "Finder is not open: {id}", "떠 있지 않은 찾기: {id}")
            }
            Self::DialogNotShown(id) => hbs_ui::ui_format!(
                lang,
                "Dialog is not open: {id}",
                "떠 있지 않은 대화 상자: {id}"
            ),
            Self::UnknownPanel(id) => {
                hbs_ui::ui_format!(lang, "Unknown panel: {id}", "등록되지 않은 패널: {id}")
            }
        }
    }
}
