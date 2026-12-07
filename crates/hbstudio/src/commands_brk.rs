//! The palette commands package FX-BRK adds (FR-GAP-23, FR-UXB-30): the breakpoint list of the
//! run and debug panel. Every action of the list's keys and buttons is reachable from the palette
//! too; each runs what its key runs (`BreakpointList::perform`), and a refusal is a notice with
//! the list's reason.
//!
//! The table is the assembly's own (`assembly_commands.rs` names this file): `lib.rs` is not
//! FX-BRK's to change, so it is not exported as `COMMANDS_WAVE2` is.

/// Brings the run and debug panel forward with the focus in its breakpoint list.
pub(crate) const COMMAND_BREAKPOINTS_SHOW: &str = "hbstudio.breakpoints.show";
/// The list's [줄로 가기] (`enter`).
pub(crate) const COMMAND_BREAKPOINTS_GO_TO: &str = "hbstudio.breakpoints.go_to";
/// The list's [지우기] (`backspace`, `delete`).
pub(crate) const COMMAND_BREAKPOINTS_REMOVE: &str = "hbstudio.breakpoints.remove";
/// The list's [모두 지우기]: asks first.
pub(crate) const COMMAND_BREAKPOINTS_REMOVE_ALL: &str = "hbstudio.breakpoints.remove_all";
/// The list's [켜기] / [끄기] (`space`, package UXR-W3M).
pub(crate) const COMMAND_BREAKPOINTS_TOGGLE: &str = "hbstudio.breakpoints.toggle";

/// The commands of FX-BRK, registered after the commands of stage 5, and the one of package
/// UXR-W3M (`ux.md` 7.2: turning the chosen breakpoint on or off).
pub(crate) const COMMANDS_BRK: [(&str, hbs_ui::UiPhrase); 5] = [
    (
        COMMAND_BREAKPOINTS_SHOW,
        hbs_ui::UiPhrase::new("Breakpoints: Show list", "중단점: 목록 보기"),
    ),
    (
        COMMAND_BREAKPOINTS_GO_TO,
        hbs_ui::UiPhrase::new(
            "Breakpoints: Go to line of selected breakpoint",
            "중단점: 고른 중단점의 줄로 가기",
        ),
    ),
    (
        COMMAND_BREAKPOINTS_REMOVE,
        hbs_ui::UiPhrase::new(
            "Breakpoints: Remove selected breakpoint",
            "중단점: 고른 중단점 지우기",
        ),
    ),
    (
        COMMAND_BREAKPOINTS_REMOVE_ALL,
        hbs_ui::UiPhrase::new("Breakpoints: Remove all breakpoints", "중단점: 모두 지우기"),
    ),
    (
        COMMAND_BREAKPOINTS_TOGGLE,
        hbs_ui::UiPhrase::new(
            "Breakpoints: Enable or disable the chosen breakpoint",
            "중단점: 고른 중단점 켜고 끄기",
        ),
    ),
];

/// The list's action a command of this table runs; `None` for the show command and another id.
pub(crate) fn action_of(id: &str) -> Option<hbs_view_run::BreakpointAction> {
    use hbs_view_run::BreakpointAction as A;
    Some(match id {
        COMMAND_BREAKPOINTS_GO_TO => A::GoTo,
        COMMAND_BREAKPOINTS_REMOVE => A::Remove,
        COMMAND_BREAKPOINTS_REMOVE_ALL => A::RemoveAll,
        COMMAND_BREAKPOINTS_TOGGLE => A::Toggle,
        _ => return None,
    })
}
