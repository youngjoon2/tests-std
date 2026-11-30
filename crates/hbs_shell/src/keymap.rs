// GPUI action binding APIs: zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/on_window_close_quit.rs (Apache-2.0). See ../NOTICE.md.
use gpui::{App, KeyBinding, actions};
actions!(
    hbs_shell,
    [
        NextRegion,
        PreviousRegion,
        OpenMenu,
        TogglePalette,
        SaveTab,
        CloseTab,
        NextTab,
        PreviousTab,
        ToggleFileFinder,
        OpenSettings,
        RunStart,
        RunStop,
        RunRerun,
        ShowProblems,
        OpenReview,
        MakeSafe,
        ZoomIn,
        ZoomOut,
        ResetZoom
    ]
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellAction {
    NextRegion,
    PreviousRegion,
    OpenMenu,
    /// Shows the command palette, or closes it when it is shown (contract 46).
    TogglePalette,
    /// Asks the registrant of the active document tab to save it (contract 46).
    SaveTab,
    /// Asks to close the active document tab (contract 46).
    CloseTab,
    /// Activates the entry after the active one in the center strip (contract 46).
    NextTab,
    /// Activates the entry before the active one in the center strip (contract 46).
    PreviousTab,
    /// Runs the registrant's command `FILE_FINDER`, or closes the file finder when it is
    /// shown (contract 48).
    ToggleFileFinder,
    /// Runs the registrant's command `SETTINGS_OPEN` (contract 48).
    OpenSettings,
    /// Runs the registrant's command `RUN_START` (contract 55).
    RunStart,
    /// Runs the registrant's command `RUN_STOP` (contract 55).
    RunStop,
    /// Runs the registrant's command `RUN_RERUN` (contract 55).
    RunRerun,
    /// Runs the registrant's command `PROBLEMS_SHOW` (contract 55).
    ShowProblems,
    OpenReview,
    /// Requests the connected bench safety sequence from either application window.
    MakeSafe,
}
/// All shell bindings, fixed in code. Unmodified reserved keys have no action.
/// Contract 4 gave the first three. Contract 46 adds the seven after them, each a row of
/// the reference's tables 9.9 and 10.7 (`ux.md` 7.1). Contract 48 adds the next two: the
/// file finder (reference 9.9) and the settings window (reference 3.2). Contract 55 adds the
/// four after them: start, stop and the last run again (the key table of reference 2.11) and
/// the problems (reference 19.5); each runs a registrant's command. Stage 4's safety control
/// adds `ctrl-shift-f12` (`MakeSafe`, in the main window and the settings window), and stage 6
/// the last, `ctrl-shift-r` (`OpenReview`), which runs the command bound to
/// `CommandKey::OpenReview`: eighteen rows. Adding a key is a contract change.
pub const KEYMAP: [(&str, ShellAction); 18] = [
    ("ctrl-alt-right", ShellAction::NextRegion),
    ("ctrl-alt-left", ShellAction::PreviousRegion),
    ("ctrl-alt-m", ShellAction::OpenMenu),
    ("ctrl-shift-p", ShellAction::TogglePalette),
    ("f1", ShellAction::TogglePalette),
    ("ctrl-s", ShellAction::SaveTab),
    ("ctrl-w", ShellAction::CloseTab),
    ("ctrl-f4", ShellAction::CloseTab),
    ("ctrl-pagedown", ShellAction::NextTab),
    ("ctrl-pageup", ShellAction::PreviousTab),
    ("ctrl-p", ShellAction::ToggleFileFinder),
    ("ctrl-,", ShellAction::OpenSettings),
    ("f4", ShellAction::RunStart),
    ("shift-f5", ShellAction::RunStop),
    ("ctrl-shift-f5", ShellAction::RunRerun),
    ("ctrl-shift-m", ShellAction::ShowProblems),
    ("ctrl-shift-f12", ShellAction::MakeSafe),
    ("ctrl-shift-r", ShellAction::OpenReview),
];
/// The keys of [`KEYMAP`] that no text field swallows, also while it composes (`ux.md` 2.2 and
/// 7.1: "안전 상태로" is a dedicated key; Ctrl+S saves, committing the source view's composition
/// first). The caller passes them to `hbs_ui::install_text_input_keymap_passing`.
pub const DEDICATED_KEYS: [&str; 2] = ["ctrl-s", "ctrl-shift-f12"];
/// The unmodified keys the shell keeps for the debugger: a key here is the whole key, so
/// `shift-f5` and `ctrl-shift-f5` are not reserved (contract 55, `hbs_shell.md` 55.3).
pub const RESERVED_KEYS: [&str; 5] = ["f5", "f6", "f9", "f10", "f11"];
/// Register before hbs_ui::install_text_input_keymap. Every shell binding must
/// retain its explicit context (T058 v2 decision 10 / interface 3).
pub fn install_keymap(cx: &mut App) {
    let context = Some("Shell || HbsSettings");
    cx.bind_keys([
        KeyBinding::new(ZOOM_KEYS[1].0, ZoomIn, context),
        KeyBinding::new(ZOOM_KEYS[0].0, ZoomIn, context),
        KeyBinding::new(ZOOM_KEYS[2].0, ZoomOut, context),
        KeyBinding::new(ZOOM_KEYS[3].0, ResetZoom, context),
    ]);
    cx.bind_keys(KEYMAP.map(|(key, action)| match action {
        ShellAction::NextRegion => KeyBinding::new(key, NextRegion, Some("Shell")),
        ShellAction::PreviousRegion => KeyBinding::new(key, PreviousRegion, Some("Shell")),
        ShellAction::OpenMenu => KeyBinding::new(key, OpenMenu, Some("Shell")),
        ShellAction::TogglePalette => KeyBinding::new(key, TogglePalette, Some("Shell")),
        ShellAction::SaveTab => KeyBinding::new(key, SaveTab, Some("Shell")),
        ShellAction::CloseTab => KeyBinding::new(key, CloseTab, Some("Shell")),
        ShellAction::NextTab => KeyBinding::new(key, NextTab, Some("Shell")),
        ShellAction::PreviousTab => KeyBinding::new(key, PreviousTab, Some("Shell")),
        ShellAction::ToggleFileFinder => KeyBinding::new(key, ToggleFileFinder, Some("Shell")),
        ShellAction::OpenSettings => KeyBinding::new(key, OpenSettings, Some("Shell")),
        ShellAction::RunStart => KeyBinding::new(key, RunStart, Some("Shell")),
        ShellAction::RunStop => KeyBinding::new(key, RunStop, Some("Shell")),
        ShellAction::RunRerun => KeyBinding::new(key, RunRerun, Some("Shell")),
        ShellAction::MakeSafe => KeyBinding::new(key, MakeSafe, Some("Shell || HbsSettings")),
        ShellAction::OpenReview => KeyBinding::new(key, OpenReview, Some("Shell")),
        ShellAction::ShowProblems => KeyBinding::new(key, ShowProblems, Some("Shell")),
    }));
}

/// Whole-window zoom commands and their primary and alternate bindings (ADR 0054).
pub const ZOOM_IN: &str = "shell.zoom.in";
pub const ZOOM_OUT: &str = "shell.zoom.out";
pub const RESET_ZOOM: &str = "shell.zoom.reset";
pub const ZOOM_KEYS: [(&str, &str); 4] = [
    ("ctrl-=", ZOOM_IN),
    ("ctrl-shift-=", ZOOM_IN),
    ("ctrl--", ZOOM_OUT),
    ("ctrl-0", RESET_ZOOM),
];

// The debugger owns these keys only when the registered command has a current target.
actions!(
    hbs_shell,
    [
        SwitchTestFormat,
        DebugContinue,
        DebugPause,
        ToggleBreakpoint,
        DebugOver,
        DebugIn,
        DebugOut
    ]
);
pub const TEST_FORMAT_KEY: &str = "ctrl-alt-v";
/// The debugger's commands as `(key, id, title in both languages)`. The titles name the
/// operations (`ux.md` 7.1: Continue, Pause; `Step Over`, `Step In`, `Step Out` are not
/// translated).
pub const DEBUG_COMMANDS: [(&str, &str, hbs_ui::UiPhrase); 6] = [
    (
        "f5",
        "shell.debug.continue",
        hbs_ui::UiPhrase::new("Debug: Continue", "디버그: 계속"),
    ),
    (
        "f6",
        "shell.debug.pause",
        hbs_ui::UiPhrase::new("Debug: Pause", "디버그: 일시 정지"),
    ),
    (
        "f9",
        "shell.debug.breakpoint",
        hbs_ui::UiPhrase::new("Debug: Toggle breakpoint", "디버그: 중단점 켜고 끄기"),
    ),
    (
        "f10",
        "shell.debug.over",
        hbs_ui::UiPhrase::new("Debug: Step Over", "디버그: Step Over"),
    ),
    (
        "f11",
        "shell.debug.in",
        hbs_ui::UiPhrase::new("Debug: Step In", "디버그: Step In"),
    ),
    (
        "shift-f11",
        "shell.debug.out",
        hbs_ui::UiPhrase::new("Debug: Step Out", "디버그: Step Out"),
    ),
];
pub fn install_debug_keymap(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(TEST_FORMAT_KEY, SwitchTestFormat, Some("Shell")),
        KeyBinding::new(DEBUG_COMMANDS[0].0, DebugContinue, Some("Shell")),
        KeyBinding::new(DEBUG_COMMANDS[1].0, DebugPause, Some("Shell")),
        KeyBinding::new(DEBUG_COMMANDS[2].0, ToggleBreakpoint, Some("Shell")),
        KeyBinding::new(DEBUG_COMMANDS[3].0, DebugOver, Some("Shell")),
        KeyBinding::new(DEBUG_COMMANDS[4].0, DebugIn, Some("Shell")),
        KeyBinding::new(DEBUG_COMMANDS[5].0, DebugOut, Some("Shell")),
    ]);
}
