// GPUI action binding APIs: zed-industries/zed,
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/on_window_close_quit.rs (Apache-2.0). See ../NOTICE.md.
//! The shell's keys as declarations of the default table and the gpui bindings it builds for
//! them (contract change KEY-C, `hbs_shell.md` KEY-C 1 to 3; ADR 0064). The constant tables
//! below are the declaration of the shell's default bindings; what is registered is the
//! effective table the assembly gives its apply function (`hbstudio.md` KEY-C 2).
use gpui::{App, KeyBinding, KeyBindingContextPredicate, SharedString, actions};
use hbs_keymap::{ActionDecl, ActionId, DefaultDecl, KeyContext, KeyPolicy, LOCKED_ACTION};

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
        MakeSafe,
        ZoomIn,
        ZoomOut,
        ResetZoom
    ]
);

/// A key of a command: runs the command `id` as the palette does (`hbs_shell.md` KEY-C 3):
/// deferred, its availability asked right before, nothing while an overlay is shown, nothing
/// for an id no command has or a command that cannot run now (46.8, 48.5, 55.3).
#[derive(Clone, Debug, PartialEq, Eq, gpui::Action)]
#[action(namespace = hbs_shell, no_json)]
pub struct RunCommand {
    pub id: SharedString,
}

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
    /// Runs the registrant's command that opens the review (its id is the registrant's).
    OpenReview,
    /// Requests the connected bench safety sequence from either application window: the
    /// locked binding (ADR 0065), which is no row of the default table.
    MakeSafe,
}

/// The shell's default keys (the declaration of the default table, `hbs_keymap.md` 12.3).
/// Contract 4 gave the first three. Contract 46 adds the seven after them, each a row of the
/// reference's tables 9.9 and 10.7 (`ux.md` 7.1). Contract 48 adds the next two: the file
/// finder (reference 9.9) and the settings window (reference 3.2). Contract 55 adds the four
/// after them: start, stop and the last run again (the key table of reference 2.11) and the
/// problems (reference 19.5). Stage 4's safety control adds `ctrl-shift-f12` (`MakeSafe`), which
/// contract change KEY-C made the locked binding: the catalog adds it outside the default table
/// and [`default_decls`] leaves it out. Stage 6 adds the last, `ctrl-shift-r` (`OpenReview`),
/// which runs the registrant's command named to [`default_decls`]: eighteen rows. Changing the
/// default table is a contract change.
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
/// The unmodified keys the shell keeps for the debugger: a key here is the whole key, so
/// `shift-f5` and `ctrl-shift-f5` are not reserved (contract 55, `hbs_shell.md` 55.3). They are
/// the debugger actions' default keys; a person may remove them or add other function keys
/// (`hbs_shell.md` KEY-C 7).
pub const RESERVED_KEYS: [&str; 5] = ["f5", "f6", "f9", "f10", "f11"];

/// The id of the action that moves to the next visible region (`hbs_keymap.md` 12.1).
pub const REGION_NEXT: &str = "shell.region.next";
/// The id of the action that moves to the previous visible region.
pub const REGION_PREVIOUS: &str = "shell.region.previous";
/// The id of the action that opens and closes the app menu.
pub const MENU_TOGGLE: &str = "shell.menu.toggle";
/// The id of the action that opens the palette or closes it when it is shown.
pub const PALETTE_TOGGLE: &str = "shell.palette.toggle";
/// The id of the action of `f5` (contract change UXR-C2, `hbs_keymap.md` 12.1 and 12.5): debug
/// start or continue. It is no command: its key runs the command the registrant's route names
/// at that moment (`Registry::add_key_route`), `디버그: 계속` while there is something to walk
/// and `디버그: 디버그 시작` else. It starts nothing itself; its policy is the start's,
/// `confirmation-follows`.
pub const DEBUG_START_OR_CONTINUE: &str = "hbstudio.debug.start_or_continue";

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

/// The default key of the registrant's command that switches the test format (ADR 0038).
pub const TEST_FORMAT_KEY: &str = "ctrl-alt-v";
/// The debugger's commands as `(key, id, title in both languages)`. The titles name the
/// operations (`ux.md` 7.1: Continue, Pause; `Step Over`, `Step In`, `Step Out` are not
/// translated). The key of the first, `f5`, is the default of [`DEBUG_START_OR_CONTINUE`] since
/// contract change UXR-C2, which runs Continue while there is something to walk.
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

/// The titles of the shell's actions that are no command (`hbs_keymap.md` 12.1), for the
/// places that list actions with their keys (the pending-key tooltip, the key list).
pub const SHELL_ACTION_TITLES: [(&str, hbs_ui::UiPhrase); 6] = [
    (REGION_NEXT, hbs_ui::UiPhrase::new("Next area", "다음 영역")),
    (
        REGION_PREVIOUS,
        hbs_ui::UiPhrase::new("Previous area", "이전 영역"),
    ),
    (MENU_TOGGLE, hbs_ui::UiPhrase::new("Menu bar", "메뉴 막대")),
    (
        PALETTE_TOGGLE,
        hbs_ui::UiPhrase::new("Command palette", "명령 팔레트"),
    ),
    (
        LOCKED_ACTION,
        hbs_ui::UiPhrase::new("Make safe", "안전 상태로"),
    ),
    (
        DEBUG_START_OR_CONTINUE,
        hbs_ui::UiPhrase::new("Start or continue debugging", "디버그 시작 또는 계속"),
    ),
];

impl ShellAction {
    /// The id of the action a row of [`KEYMAP`] binds (`hbs_shell.md` KEY-C 1). `None` for
    /// `OpenReview`, whose command id is the registrant's.
    pub fn id(self) -> Option<&'static str> {
        Some(match self {
            ShellAction::NextRegion => REGION_NEXT,
            ShellAction::PreviousRegion => REGION_PREVIOUS,
            ShellAction::OpenMenu => MENU_TOGGLE,
            ShellAction::TogglePalette => PALETTE_TOGGLE,
            ShellAction::SaveTab => crate::COMMAND_TAB_SAVE,
            ShellAction::CloseTab => crate::COMMAND_TAB_CLOSE,
            ShellAction::NextTab => crate::COMMAND_TAB_NEXT,
            ShellAction::PreviousTab => crate::COMMAND_TAB_PREVIOUS,
            ShellAction::ToggleFileFinder => crate::FILE_FINDER,
            ShellAction::OpenSettings => crate::SETTINGS_OPEN,
            ShellAction::RunStart => crate::RUN_START,
            ShellAction::RunStop => crate::RUN_STOP,
            ShellAction::RunRerun => crate::RUN_RERUN,
            ShellAction::ShowProblems => crate::PROBLEMS_SHOW,
            ShellAction::MakeSafe => LOCKED_ACTION,
            ShellAction::OpenReview => return None,
        })
    }
}

/// The gpui key context predicate of a context name (`hbs_keymap.md` 4): the shell's, the two
/// windows', the two panels' and the editor's (the kit's `EDITOR_KEY_CONTEXTS`).
pub fn context_predicate(context: KeyContext) -> &'static str {
    let editor = |name: &str| {
        hbs_ui::editor::EDITOR_KEY_CONTEXTS
            .iter()
            .find(|(listed, _)| *listed == name)
            .map_or("", |(_, predicate)| *predicate)
    };
    match context {
        KeyContext::Shell => "Shell",
        KeyContext::Settings => "HbsSettings",
        KeyContext::Review => "HbsReview",
        KeyContext::Conversation => "HbsConversation",
        KeyContext::Editor
        | KeyContext::EditorMenu
        | KeyContext::FindBar
        | KeyContext::FindQuery
        | KeyContext::FindReplacement => editor(context.name()),
    }
}

/// The contexts of `hbs_keymap.md` 4 active on a focus path whose gpui key contexts are
/// `stack` (root first, as `Window::context_stack` gives them), in the order of
/// `KeyContext::ALL`.
pub fn active_contexts(stack: &[gpui::KeyContext]) -> Vec<KeyContext> {
    KeyContext::ALL
        .into_iter()
        .filter(|context| {
            KeyBindingContextPredicate::parse(context_predicate(*context))
                .is_ok_and(|predicate| predicate.depth_of(stack).is_some())
        })
        .collect()
}

/// The shell's actions that are no command (`hbs_keymap.md` 12.1): the two region moves, the
/// menu, the palette, all free, the make-safe action, `no-key` and passing a composing field
/// (its one key is the locked binding), and the action of `f5`, `confirmation-follows`
/// (contract change UXR-C2). An id of the table that is no action id is the error, with the id
/// (the app's start error, `StartError::Keymap`).
pub fn action_decls() -> Result<Vec<ActionDecl>, String> {
    let shell = |id: &str| -> Result<ActionDecl, String> {
        Ok(ActionDecl {
            id: action_id(id)?,
            contexts: vec![KeyContext::Shell],
            policy: KeyPolicy::Free,
            passes_composition: false,
            shows_key_of: None,
        })
    };
    Ok(vec![
        shell(REGION_NEXT)?,
        shell(REGION_PREVIOUS)?,
        shell(MENU_TOGGLE)?,
        shell(PALETTE_TOGGLE)?,
        ActionDecl {
            id: action_id(LOCKED_ACTION)?,
            contexts: vec![KeyContext::Shell, KeyContext::Settings],
            policy: KeyPolicy::NoKey,
            passes_composition: true,
            shows_key_of: None,
        },
        ActionDecl {
            id: action_id(DEBUG_START_OR_CONTINUE)?,
            contexts: vec![KeyContext::Shell],
            policy: KeyPolicy::ConfirmationFollows,
            passes_composition: false,
            shows_key_of: None,
        },
    ])
}

/// Every default binding of the shell (`hbs_keymap.md` 12.3), in this order: the rows of
/// [`KEYMAP`] but the locked one, each in `Shell` (`ctrl-shift-r` runs `open_review`, the
/// registrant's command), the rows of [`ZOOM_KEYS`] each in `Shell` and then `Settings`,
/// [`TEST_FORMAT_KEY`] in `Shell` for `switch_test_format`, the registrant's command, and the
/// rows of [`DEBUG_COMMANDS`] in `Shell`, the key of its first row (`f5`) bound to
/// [`DEBUG_START_OR_CONTINUE`] (contract change UXR-C2: `디버그: 계속` has no key of its own and
/// shows that one). None is fixed. An id of the tables that is no action id is the error, with
/// the id.
pub fn default_decls(
    open_review: &ActionId,
    switch_test_format: &ActionId,
) -> Result<Vec<DefaultDecl>, String> {
    let default = |keys: &str, action: ActionId, context: KeyContext| DefaultDecl {
        keys: keys.to_owned(),
        action,
        context,
        fixed: false,
    };
    let mut decls: Vec<DefaultDecl> = KEYMAP
        .iter()
        .filter(|(_, action)| *action != ShellAction::MakeSafe)
        .map(|&(keys, action)| {
            let id = match action.id() {
                Some(id) => action_id(id)?,
                None => open_review.clone(),
            };
            Ok(default(keys, id, KeyContext::Shell))
        })
        .collect::<Result<_, String>>()?;
    for (keys, id) in ZOOM_KEYS {
        for context in [KeyContext::Shell, KeyContext::Settings] {
            decls.push(default(keys, action_id(id)?, context));
        }
    }
    decls.push(default(
        TEST_FORMAT_KEY,
        switch_test_format.clone(),
        KeyContext::Shell,
    ));
    for (keys, id, _) in DEBUG_COMMANDS {
        let id = if id == DEBUG_COMMANDS[0].1 {
            DEBUG_START_OR_CONTINUE
        } else {
            id
        };
        decls.push(default(keys, action_id(id)?, KeyContext::Shell));
    }
    Ok(decls)
}

/// The gpui binding of the shell's action or of a command `id` for `keys` where the gpui
/// context `predicate` is active (`hbs_shell.md` KEY-C 3). The shell's own actions are their
/// gpui actions: the region moves, the menu, the palette, the make-safe action, the four tab
/// commands, the file finder (closes it when it is shown) and the three zoom commands (also
/// handled by the assembly in the settings window). Any other id is taken as a command id and
/// is [`RunCommand`]. `None` for an id that is no action id, or keys or a predicate gpui does
/// not read.
pub fn key_binding(id: &str, keys: &str, predicate: &str, cx: &App) -> Option<KeyBinding> {
    let action: Box<dyn gpui::Action> = match id {
        REGION_NEXT => Box::new(NextRegion),
        REGION_PREVIOUS => Box::new(PreviousRegion),
        MENU_TOGGLE => Box::new(OpenMenu),
        PALETTE_TOGGLE => Box::new(TogglePalette),
        LOCKED_ACTION => Box::new(MakeSafe),
        crate::COMMAND_TAB_SAVE => Box::new(SaveTab),
        crate::COMMAND_TAB_CLOSE => Box::new(CloseTab),
        crate::COMMAND_TAB_NEXT => Box::new(NextTab),
        crate::COMMAND_TAB_PREVIOUS => Box::new(PreviousTab),
        crate::FILE_FINDER => Box::new(ToggleFileFinder),
        ZOOM_IN => Box::new(ZoomIn),
        ZOOM_OUT => Box::new(ZoomOut),
        RESET_ZOOM => Box::new(ResetZoom),
        other => {
            ActionId::new(other)?;
            Box::new(RunCommand {
                id: SharedString::from(other.to_owned()),
            })
        }
    };
    let context = KeyBindingContextPredicate::parse(predicate).ok()?;
    KeyBinding::load(keys, action, Some(context.into()), false, None, cx).ok()
}

/// The id written `text`, which the shell's own tables hold. The tables are code: an id that is
/// none is a defect of this file, which the declarations' tests catch; it is the error that names
/// it, never a panic (the app stops with it as a start error).
fn action_id(text: &str) -> Result<ActionId, String> {
    ActionId::new(text).ok_or_else(|| format!("the shell's table holds no action id: {text}"))
}

/// The in-source tests' shorthand: binds every default key of the shell and the locked binding
/// as the assembly's apply function would with no user file (`ctrl-shift-r` runs
/// `test.review.open`, [`TEST_FORMAT_KEY`] runs `test.format.switch`). The kit's protection is
/// not installed.
#[cfg(test)]
pub(crate) fn bind_test_keys(cx: &mut App) {
    let (Some(review), Some(switch)) = (
        ActionId::new("test.review.open"),
        ActionId::new("test.format.switch"),
    ) else {
        panic!("the test ids are action ids");
    };
    let mut bindings: Vec<KeyBinding> = default_decls(&review, &switch)
        .unwrap_or_else(|e| panic!("{e}"))
        .iter()
        .map(|decl| {
            key_binding(
                decl.action.as_str(),
                &decl.keys,
                context_predicate(decl.context),
                cx,
            )
        })
        .collect::<Option<_>>()
        .unwrap_or_else(|| panic!("every default key builds"));
    for context in hbs_keymap::LOCKED_CONTEXTS {
        bindings.extend(key_binding(
            LOCKED_ACTION,
            hbs_keymap::LOCKED_KEYS,
            context_predicate(context),
            cx,
        ));
    }
    cx.bind_keys(bindings);
}

#[cfg(test)]
mod tests {
    /// Review KEY-G1 F7: an id of the shell's tables that is no action id is an error that names
    /// it, not a panic; the declarations of the tables as they are hold none. Catches a defect
    /// of the tables that would abort the app instead of stopping its start with the cause.
    #[test]
    fn a_table_id_that_is_no_action_id_is_an_error_with_the_id() {
        let error = super::action_id("Not An Id").err();
        assert_eq!(
            error.as_deref(),
            Some("the shell's table holds no action id: Not An Id")
        );
        assert!(super::action_decls().is_ok());
        let (Some(review), Some(switch)) = (
            hbs_keymap::ActionId::new("test.review.open"),
            hbs_keymap::ActionId::new("test.format.switch"),
        ) else {
            panic!("the test ids are action ids");
        };
        assert!(super::default_decls(&review, &switch).is_ok());
    }
}
