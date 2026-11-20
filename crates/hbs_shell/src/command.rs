//! Commands of the palette (contract 46; S1-CG plan 3.6).
//!
//! The registrant (the assembly of stage 2) registers every command it has; the shell adds
//! four of its own for the document tabs. A command's `run` is deferred: it runs after the
//! shell's update has ended, so it may call any method of the shell. Its availability check
//! is synchronous: it runs inside the shell's update and gets what it may need from the
//! shell as a [`CommandContext`].

use crate::TabId;
use gpui::{App, SharedString, Window};
use std::{fmt, rc::Rc};

/// The id of the shell command that asks to save the active document tab (`ctrl-s`).
pub const COMMAND_TAB_SAVE: &str = "shell.tab.save";
/// The id of the shell command that asks to close the active document tab (`ctrl-w`).
pub const COMMAND_TAB_CLOSE: &str = "shell.tab.close";
/// The id of the shell command that activates the next entry of the strip (`ctrl-pagedown`).
pub const COMMAND_TAB_NEXT: &str = "shell.tab.next";
/// The id of the shell command that activates the previous entry (`ctrl-pageup`).
pub const COMMAND_TAB_PREVIOUS: &str = "shell.tab.previous";
/// The four shell commands as `(id, title, key hint)`, in the order the palette lists them
/// after the registered commands (`ux.md` 2.1.2).
pub const SHELL_COMMANDS: [(&str, &str, &str); 4] = [
    (COMMAND_TAB_SAVE, "탭: 저장", "Ctrl+S"),
    (COMMAND_TAB_CLOSE, "탭: 닫기", "Ctrl+W"),
    (COMMAND_TAB_NEXT, "탭: 다음 탭", "Ctrl+PageDown"),
    (COMMAND_TAB_PREVIOUS, "탭: 이전 탭", "Ctrl+PageUp"),
];
/// The reason of the save and close commands while no document tab is active.
pub const UNAVAILABLE_NO_DOCUMENT_TAB: &str = "열린 문서 탭 없음";
/// The reason of the next and previous commands while the strip has fewer than two entries.
pub const UNAVAILABLE_NO_OTHER_TAB: &str = "옮겨 갈 탭 없음";
/// The placeholder of the palette's query field.
pub const PALETTE_PLACEHOLDER: &str = "명령 실행";
/// What the palette's list shows when no command matches the query.
pub const PALETTE_EMPTY: &str = "일치하는 명령 없음";

/// What the shell knows when a command is listed or run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandContext {
    /// The active document tab; `None` while a registered panel or nothing is active.
    pub active_tab: Option<TabId>,
}

/// One line of text the palette can show: not empty, not only white space, and without a
/// line break (CR or LF), because the kit's picker refuses a row with one. Checked when made
/// (plan G-7). The reason of an unavailable command and the description of a command are of
/// this type (the lead's answer to row 2, requests 1 and 3).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OneLine(SharedString);

impl OneLine {
    /// `None` when `text` is empty, only white space, or holds a CR or an LF.
    pub fn new(text: impl Into<SharedString>) -> Option<OneLine> {
        let text = text.into();
        if text.trim().is_empty() || text.contains(['\r', '\n']) {
            None
        } else {
            Some(OneLine(text))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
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
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the palette that shows it comes with package S1-G2"
    )]
    pub(crate) description: Option<OneLine>,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the palette that runs commands comes with package S1-G2"
    )]
    pub(crate) run: CommandRun,
    #[expect(
        dead_code,
        reason = "contract 46 skeleton: the palette that asks the check comes with package S1-G2"
    )]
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
            description: None,
            run: Rc::new(run),
            availability: None,
        }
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

/// A command or palette request the shell refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellError {
    /// The unsaved-changes confirmation is shown; it is answered first.
    OverlayOpen,
    /// No command has this id.
    UnknownCommand(SharedString),
    /// The command's check answered `Unavailable(reason)`; nothing ran.
    Unavailable { id: SharedString, reason: OneLine },
    /// Contract 46 skeleton: the body comes with package S1-G2.
    NotInThisStage,
}

impl fmt::Display for ShellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverlayOpen => f.write_str("닫기 확인이 떠 있습니다"),
            Self::UnknownCommand(id) => write!(f, "등록되지 않은 명령: {id}"),
            Self::Unavailable { id, reason } => {
                write!(f, "{id}: 쓸 수 없음({})", reason.as_str())
            }
            Self::NotInThisStage => f.write_str("이 단계에 없음"),
        }
    }
}

impl std::error::Error for ShellError {}
