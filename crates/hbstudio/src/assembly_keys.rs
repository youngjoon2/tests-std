//! The keys of the app (contract change KEY-C, `hbstudio.md` KEY-C 1 to 6 and 9; ADR 0064,
//! ADR 0065; package KEY-G1): the catalog built at the start, the command key policy table, the
//! apply function that is the one place the app's key bindings change, the key file's model
//! wired to it, the three key commands, the key list of Help and the bench rerun confirmation.
//!
//! The apply function (`hbstudio.md` KEY-C 2):
//! 1. builds a gpui binding for each binding of the effective table by the action's owner (the
//!    shell, the settings window, the review, the conversation, the kit's editor); one id no
//!    owner builds refuses the table and changes nothing. A binding another one beats is not
//!    registered, and the others are in the table's order, stably ordered by their number of
//!    keys and then by how many contexts are active above their own (package KEY-G3): every
//!    chord's prefix waits, and a context whose gpui name sits on the same element as its
//!    parent's (`EditorMenu` beside `Editor`, `FindQuery` beside `FindBar`) outranks it;
//! 2. lets the one-keystroke bindings of the actions that pass a composing field through the
//!    kit's protection;
//! 3. replaces every binding at once (`hbs_ui::replace_key_bindings`; its refusal changes
//!    nothing);
//! 4. checks every binding then registered, the kit's `NoAction` protection included: the
//!    locked keystroke `ctrl-shift-f12` is used, at any place of any binding, only by the two
//!    locked bindings (`MakeSafe` in `Shell` and in `HbsSettings`), and both are there. A table
//!    that fails is refused: the table registered before is registered again the same way and
//!    checked again. When that fails too, the app ends with the cause (`AssemblyEvent::KeysLost`):
//!    it never runs without keys or without the safety key. At the start there is no table
//!    before: a failure is `StartError::Keymap`.
//!
//! What is registered is the only table any place shows keys from (judgment J133 5): the shell
//! gets it, and a refused table is only a notice with its cause.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use gpui::{App, AppContext, Context, KeyBinding, SharedString};
use hbs_keymap::{
    ActionDecl, ActionId, Catalog, DefaultDecl, EffectiveTable, KeyContext, KeyPolicy,
    LOCKED_ACTION,
};
use hbs_shell::{Availability, OneLine};
use hbs_ui::{UiLanguage, UiPhrase};
pub use hbs_view_settings::{key_file_problem_in, source_word};
use hbs_workspace::{KeymapEdit, KeymapEvent, KeymapFile, KeymapSnapshot, NavTarget};

use super::Assembly;
use crate::{NoticeLevel, StartError};

/// `키: 키 편집기 열기`: the settings window, where package KEY-G2 puts the key editor.
pub const KEYMAP_OPEN: &str = "hbstudio.keymap.open";
/// `키: 키 파일 열기`: the roaming folder's `keymap.toml` as a document of the main window.
pub const KEYMAP_OPEN_FILE: &str = "hbstudio.keymap.open_file";
/// `키: 키 파일 다시 읽기`: `Keymap::reload`.
pub const KEYMAP_RELOAD: &str = "hbstudio.keymap.reload";

/// The three key commands (`hbstudio.md` KEY-C 4), in the order the palette lists them.
pub const KEYMAP_COMMANDS: [(&str, UiPhrase); 3] = [
    (
        KEYMAP_OPEN,
        UiPhrase::new("Keys: Open key editor", "키: 키 편집기 열기"),
    ),
    (
        KEYMAP_OPEN_FILE,
        UiPhrase::new("Keys: Open key file", "키: 키 파일 열기"),
    ),
    (
        KEYMAP_RELOAD,
        UiPhrase::new("Keys: Reload key file", "키: 키 파일 다시 읽기"),
    ),
];

/// The default chords of the assembly's commands (`hbs_keymap.md` 12.4), in `Shell`.
pub const ASSEMBLY_CHORDS: [(&str, &str); 2] = [
    ("ctrl-k ctrl-s", KEYMAP_OPEN),
    ("ctrl-k ctrl-o", crate::COMMAND_OPEN_FOLDER),
];

use KeyPolicy::{ConfirmationFollows as Confirm, Free, NoKey};

/// The key policy table of the commands (`hbs_keymap.md` 12.2, its original; `hbstudio.md`
/// KEY-C 3): every registered command's id, its policy and the action whose key its menu and
/// palette rows show when it has none of its own. The policy is the contract's word for the
/// command, never read from its name. A command registered without a row here, or a row whose
/// command is not registered, is a defect the tests catch.
pub const COMMAND_KEY_POLICIES: [(&str, KeyPolicy, Option<&str>); 133] = [
    // Confirmation follows: the command opens a person's window first.
    ("shell.run.start", Confirm, None),
    ("hbstudio.run.bench_setup", Confirm, None),
    ("shell.run.rerun", Confirm, None),
    ("hbstudio.bench.connect", Confirm, None),
    ("hbstudio.bench.arm", Confirm, None),
    ("hbstudio.results.remove", Confirm, None),
    ("hbstudio.breakpoints.remove_all", Confirm, None),
    // Confirmation follows (contract change UXR-C2, `hbs_keymap.md` 12.5): the starts. A bench
    // target opens the person's window first; a simulation touches no device.
    (
        super::direct::DEBUG_START,
        Confirm,
        Some(hbs_shell::DEBUG_START_OR_CONTINUE),
    ),
    (super::direct::RUN_WITHOUT_DEBUGGING, Confirm, None),
    ("hbstudio.run.test_at_cursor", Confirm, None),
    ("hbstudio.debug.test_at_cursor", Confirm, None),
    ("hbstudio.run.rerun_failed", Confirm, None),
    // No key: extending arming, issuing a permit, and the make-safe command whose key is the
    // locked binding.
    ("hbstudio.bench.keep", NoKey, None),
    ("hbstudio.bench.permit", NoKey, None),
    ("hbstudio.bench.safe", NoKey, Some(LOCKED_ACTION)),
    // Free: views and moves.
    ("hbstudio.show.explorer", Free, None),
    ("hbstudio.show.outline", Free, None),
    ("hbstudio.show.command", Free, None),
    ("hbstudio.show.bench", Free, None),
    ("hbstudio.show.run", Free, None),
    ("hbstudio.show.results", Free, None),
    ("hbstudio.panel.monitor", Free, None),
    ("hbstudio.panel.packs", Free, None),
    ("hbstudio.panel.conversation", Free, None),
    ("hbstudio.panel.review", Free, None),
    ("hbstudio.area.left", Free, None),
    ("hbstudio.area.right", Free, None),
    ("hbstudio.area.bottom", Free, None),
    ("hbstudio.area.auxiliary", Free, None),
    ("hbstudio.area.center", Free, None),
    ("hbstudio.editor.view_source", Free, None),
    ("hbstudio.editor.view_steps", Free, None),
    ("hbstudio.editor.view_diagram", Free, None),
    ("hbstudio.view.csv", Free, None),
    ("hbstudio.test.switch-format", Free, None),
    (
        "hbstudio.show.palette",
        Free,
        Some(hbs_shell::PALETTE_TOGGLE),
    ),
    ("hbstudio.help.shortcuts", Free, None),
    ("hbstudio.help.about", Free, None),
    ("hbstudio.view.notices", Free, None),
    ("hbstudio.help.manual", Free, None),
    ("hbstudio.bench.page", Free, None),
    ("shell.problems.show", Free, None),
    ("shell.tab.next", Free, None),
    ("shell.tab.previous", Free, None),
    ("shell.settings.open", Free, None),
    ("hbstudio.breakpoints.show", Free, None),
    ("hbstudio.breakpoints.go_to", Free, None),
    // Free: zoom (in `Shell` and `Settings`).
    ("shell.zoom.in", Free, None),
    ("shell.zoom.out", Free, None),
    ("shell.zoom.reset", Free, None),
    // Free: walking a record and the results.
    ("hbstudio.results.continue", Free, None),
    ("hbstudio.results.step_over", Free, None),
    ("hbstudio.results.step_in", Free, None),
    ("hbstudio.results.step_out", Free, None),
    ("hbstudio.results.end", Free, None),
    ("hbstudio.results.source_line", Free, None),
    ("hbstudio.results.start", Free, None),
    ("hbstudio.results.step_back", Free, None),
    ("hbstudio.results.failures_only", Free, None),
    ("hbstudio.results.previous_failure", Free, None),
    ("hbstudio.results.next_failure", Free, None),
    // Free: files, documents, the project.
    ("hbstudio.project.open_folder", Free, None),
    ("hbstudio.project.rescan", Free, None),
    ("shell.finder.file", Free, None),
    ("hbstudio.file.new_document", Free, None),
    ("hbstudio.settings.open_file", Free, None),
    ("hbstudio.file.open", Free, None),
    ("hbstudio.file.new_test", Free, None),
    ("hbstudio.project.open_recent", Free, None),
    (super::commands::newprj::COMMAND_NEW_PROJECT, Free, None),
    ("hbstudio.test.import", Free, None),
    ("hbstudio.test.export", Free, None),
    ("hbstudio.results.export_junit", Free, None),
    ("hbstudio.results.export_csv", Free, None),
    ("hbstudio.results.export_lines", Free, None),
    (
        super::commands::prj::COMMAND_PROBLEMS_CHECK_PROJECT,
        Free,
        None,
    ),
    ("shell.tab.save", Free, None),
    ("shell.tab.close", Free, None),
    ("hbstudio.window.close", Free, None),
    // Free: the scenario, the conversation, a breakpoint.
    ("hbstudio.scenario.author", Free, None),
    ("hbstudio.conversation.attach", Free, None),
    ("hbstudio.conversation.close", Free, None),
    ("hbstudio.breakpoints.remove", Free, None),
    // Free: the editor's commands, each showing the key of the editor action it runs.
    ("hbstudio.editor.find", Free, Some("editor.find.open")),
    (
        "hbstudio.editor.replace",
        Free,
        Some("editor.find.open_replace"),
    ),
    ("hbstudio.editor.format_document", Free, None),
    ("hbstudio.editor.convert_line_again", Free, None),
    (
        "hbstudio.editor.show_completions",
        Free,
        Some("editor.completions.show"),
    ),
    (
        "hbstudio.editor.quick_fix",
        Free,
        Some("editor.quick_fixes.show"),
    ),
    (
        "hbstudio.editor.next_diagnostic",
        Free,
        Some("editor.diagnostic.next"),
    ),
    (
        "hbstudio.editor.previous_diagnostic",
        Free,
        Some("editor.diagnostic.previous"),
    ),
    ("hbstudio.editor.undo", Free, Some("editor.undo")),
    ("hbstudio.editor.redo", Free, Some("editor.redo")),
    ("hbstudio.editor.cut", Free, Some("editor.cut")),
    ("hbstudio.editor.copy", Free, Some("editor.copy")),
    ("hbstudio.editor.paste", Free, Some("editor.paste")),
    // Free: choosing in the workspace, the simulation run, stop, the debugger.
    ("hbstudio.workspace.pick_dut", Free, None),
    ("hbstudio.workspace.pick_bench", Free, None),
    ("hbstudio.workspace.pick_target", Free, None),
    ("hbstudio.run.simulation_setup", Free, None),
    ("shell.run.stop", Free, None),
    (
        "shell.debug.continue",
        Free,
        Some(hbs_shell::DEBUG_START_OR_CONTINUE),
    ),
    ("shell.debug.over", Free, None),
    ("shell.debug.in", Free, None),
    ("shell.debug.out", Free, None),
    ("shell.debug.pause", Free, None),
    ("shell.debug.breakpoint", Free, None),
    // Free: the bench's steps that open no device without a confirmation.
    ("hbstudio.bench.setup", Free, None),
    ("hbstudio.bench.discover", Free, None),
    ("hbstudio.bench.preflight", Free, None),
    ("hbstudio.bench.close", Free, None),
    ("hbstudio.bench.read_ledger", Free, None),
    // Free: the key commands.
    (KEYMAP_OPEN, Free, None),
    (KEYMAP_OPEN_FILE, Free, None),
    (KEYMAP_RELOAD, Free, None),
    // Free (contract change UXR-C2, `hbs_keymap.md` 12.5): the plan replay by its own name, and
    // the commands of the wave's other packages, whose keys do nothing until they register
    // them (an id no command has runs nothing, `hbs_shell.md` 55.3).
    (super::direct::PLAN_REPLAY, Free, None),
    ("hbstudio.area.maximize", Free, None),
    ("hbstudio.panel.move_left", Free, None),
    ("hbstudio.panel.move_right", Free, None),
    ("hbstudio.panel.move_bottom", Free, None),
    ("hbstudio.show.search", Free, None),
    ("hbstudio.editor.go_to_declaration", Free, None),
    ("hbstudio.editor.find_references", Free, None),
    ("hbstudio.project.find", Free, None),
    ("hbstudio.editor.go_to_line", Free, None),
    ("hbstudio.project.go_to_test", Free, None),
    ("hbstudio.view.back", Free, None),
    ("hbstudio.view.forward", Free, None),
    ("shell.tab.switcher", Free, None),
    ("shell.tab.switcher_back", Free, None),
    ("hbstudio.tab.reopen_closed", Free, None),
    ("shell.tab.close_others", Free, None),
    ("hbstudio.file.reload", Free, None),
];

/// The default bindings of contract change UXR-C2 (`hbs_keymap.md` 12.5) besides `f5`, which
/// the shell's table gives its action: `(keys, command)`, all in `Shell`, in the order of 12.5.
pub const WAVE2_DEFAULTS: [(&str, &str); 23] = [
    ("ctrl-f5", super::direct::RUN_WITHOUT_DEBUGGING),
    ("ctrl-b", super::menu::LEFT),
    ("ctrl-j", super::menu::BOTTOM),
    ("ctrl-alt-b", super::menu::RIGHT),
    ("shift-escape", "hbstudio.area.maximize"),
    ("ctrl-shift-e", crate::COMMAND_SHOW_EXPLORER),
    ("ctrl-shift-b", crate::COMMAND_SHOW_OUTLINE),
    ("ctrl-shift-d", crate::COMMAND_SHOW_RUN),
    ("ctrl-shift-x", super::stage5::PACKS),
    ("ctrl-shift-/", super::assist::CONVERSATION),
    ("f12", "hbstudio.editor.go_to_declaration"),
    ("shift-alt-f12", "hbstudio.editor.find_references"),
    ("ctrl-shift-f", "hbstudio.project.find"),
    ("ctrl-g", "hbstudio.editor.go_to_line"),
    ("ctrl-t", "hbstudio.project.go_to_test"),
    ("alt-left", "hbstudio.view.back"),
    ("alt-right", "hbstudio.view.forward"),
    ("ctrl-tab", "shell.tab.switcher"),
    ("ctrl-shift-tab", "shell.tab.switcher_back"),
    ("ctrl-shift-t", "hbstudio.tab.reopen_closed"),
    ("ctrl-shift-alt-t", "shell.tab.close_others"),
    (
        "alt-f8",
        super::commands::wave3::COMMAND_RESULTS_NEXT_FAILURE,
    ),
    (
        "shift-alt-f8",
        super::commands::wave3::COMMAND_RESULTS_PREVIOUS_FAILURE,
    ),
];

/// Who builds the gpui binding of an action (`hbstudio.md` KEY-C 2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner {
    Shell,
    Settings,
    Review,
    Conversation,
    Editor,
}

/// The catalog of the app's actions and default bindings, who builds each action's binding,
/// and each action's title (for the key list and the pending-key item).
pub struct KeyCatalog {
    pub catalog: Arc<Catalog>,
    owners: HashMap<ActionId, Owner>,
    pub titles: Arc<HashMap<ActionId, UiPhrase>>,
}

/// The id written `text`, which a code table holds; a text that is no id is a defect of the
/// table, named.
fn action_id(text: &str) -> Result<ActionId, String> {
    ActionId::new(text).ok_or_else(|| format!("not an action id: {text}"))
}

/// The context written as its name (`hbs_keymap.md` 4); the kit writes only those names.
fn context_named(name: &str) -> Result<KeyContext, String> {
    KeyContext::from_name(name).ok_or_else(|| format!("not a key context: {name}"))
}

/// The commands of `hbs_keymap.md` 12.5 that the catalog declares and the wave's later packages
/// register (groups C and E; package UXR-TEST): their titles from the contract's table, so that
/// the Help key list names them and says they are not there yet, never shows a bare id.
pub(super) const DECLARED_LATER: [(&str, UiPhrase); 17] = [
    (
        "hbstudio.area.maximize",
        UiPhrase::new("View: Toggle maximized area", "보기: 영역 최대화 켜고 끄기"),
    ),
    (
        "hbstudio.panel.move_left",
        UiPhrase::new(
            "View: Move panel to the left",
            "보기: 패널을 왼쪽으로 옮기기",
        ),
    ),
    (
        "hbstudio.panel.move_right",
        UiPhrase::new(
            "View: Move panel to the right",
            "보기: 패널을 오른쪽으로 옮기기",
        ),
    ),
    (
        "hbstudio.panel.move_bottom",
        UiPhrase::new(
            "View: Move panel to the bottom",
            "보기: 패널을 아래로 옮기기",
        ),
    ),
    (
        "hbstudio.show.search",
        UiPhrase::new("Search: Show search", "찾기: 찾기 보기"),
    ),
    (
        "hbstudio.editor.go_to_declaration",
        UiPhrase::new("Editor: Go to declaration", "편집기: 선언으로 가기"),
    ),
    (
        "hbstudio.editor.find_references",
        UiPhrase::new("Editor: Find references", "편집기: 쓰는 곳 찾기"),
    ),
    (
        "hbstudio.project.find",
        UiPhrase::new("Project: Find in project", "프로젝트: 프로젝트에서 찾기"),
    ),
    (
        "hbstudio.editor.go_to_line",
        UiPhrase::new("Editor: Go to line", "편집기: 줄로 가기"),
    ),
    (
        "hbstudio.project.go_to_test",
        UiPhrase::new("Project: Go to test", "프로젝트: 테스트로 가기"),
    ),
    (
        "hbstudio.view.back",
        UiPhrase::new("View: Go back", "보기: 뒤로"),
    ),
    (
        "hbstudio.view.forward",
        UiPhrase::new("View: Go forward", "보기: 앞으로"),
    ),
    (
        "shell.tab.switcher",
        UiPhrase::new("Tab: Tab switcher", "탭: 탭 전환기"),
    ),
    (
        "shell.tab.switcher_back",
        UiPhrase::new("Tab: Tab switcher (backward)", "탭: 탭 전환기(거꾸로)"),
    ),
    (
        "hbstudio.tab.reopen_closed",
        UiPhrase::new("Tab: Reopen closed tab", "탭: 닫은 탭 다시 열기"),
    ),
    (
        "shell.tab.close_others",
        UiPhrase::new("Tab: Close other tabs", "탭: 다른 탭 닫기"),
    ),
    (
        "hbstudio.file.reload",
        UiPhrase::new("File: Reload from disk", "파일: 디스크에서 다시 읽기"),
    ),
];

/// What the Help key list says after the title of a command of [`DECLARED_LATER`].
pub(super) const NOT_YET: UiPhrase = UiPhrase::new("not available yet", "아직 없음");

/// One row of the Help key list: the action's title in both languages, the keys as the reader
/// writes them and the source's word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyListRow {
    pub title: [SharedString; 2],
    pub keys: SharedString,
    pub source: UiPhrase,
}

/// Builds the app's catalog (`hbstudio.md` KEY-C 1): the shell's actions, the commands of the
/// policy table, the settings window's, the review's, the conversation's and the editor's
/// actions; the defaults in the order of `hbs_keymap.md` 12.3: the shell's keys (its two keys of
/// the assembly's commands named), the assembly's chords, the review's, the conversation's, the
/// settings window's, the editor's (package KEY-G3: defaults a key file may change, as any
/// other). A refusal of `Catalog::new` is a defect of these tables: its text is the error.
pub fn key_catalog() -> Result<KeyCatalog, String> {
    let mut owners = HashMap::new();
    let mut titles: HashMap<ActionId, UiPhrase> = HashMap::new();
    let mut decls: Vec<ActionDecl> = Vec::new();
    let mut declare = |decl: ActionDecl, owner: Owner, title: Option<UiPhrase>| {
        owners.insert(decl.id.clone(), owner);
        if let Some(title) = title {
            titles.insert(decl.id.clone(), title);
        }
        decls.push(decl);
    };
    for decl in hbs_shell::action_decls()? {
        let title = hbs_shell::SHELL_ACTION_TITLES
            .iter()
            .find(|(id, _)| *id == decl.id.as_str())
            .map(|(_, title)| *title);
        declare(decl, Owner::Shell, title);
    }
    let command_titles: HashMap<&str, UiPhrase> = super::commands::command_titles()
        .chain(hbs_shell::SHELL_COMMANDS)
        .collect();
    for (id, policy, shows) in COMMAND_KEY_POLICIES {
        let contexts = if id.starts_with("shell.zoom.") {
            vec![KeyContext::Shell, KeyContext::Settings]
        } else {
            vec![KeyContext::Shell]
        };
        let decl = ActionDecl {
            id: action_id(id)?,
            contexts,
            policy,
            passes_composition: id == hbs_shell::COMMAND_TAB_SAVE,
            shows_key_of: shows.map(action_id).transpose()?,
        };
        declare(decl, Owner::Shell, command_titles.get(id).copied());
    }
    for (id, _, title) in hbs_view_settings::SETTINGS_ACTIONS {
        let decl = ActionDecl {
            id: action_id(id)?,
            contexts: vec![KeyContext::Settings],
            policy: Free,
            passes_composition: false,
            shows_key_of: None,
        };
        declare(decl, Owner::Settings, Some(title));
    }
    for (id, _, policy, _, title) in hbs_view_review::REVIEW_KEYS {
        let decl = ActionDecl {
            id: action_id(id)?,
            contexts: vec![KeyContext::Review],
            policy: KeyPolicy::from_spelling(policy).unwrap_or(NoKey),
            passes_composition: false,
            shows_key_of: None,
        };
        declare(decl, Owner::Review, Some(title));
    }
    for (id, _, title) in hbs_view_conversation::CONVERSATION_KEYS {
        let decl = ActionDecl {
            id: action_id(id)?,
            contexts: vec![KeyContext::Conversation],
            policy: Free,
            passes_composition: false,
            shows_key_of: None,
        };
        declare(decl, Owner::Conversation, Some(title));
    }
    for editor in hbs_ui::editor::EDITOR_ACTIONS {
        let decl = ActionDecl {
            id: action_id(editor.id)?,
            contexts: editor
                .contexts
                .iter()
                .map(|name| context_named(name))
                .collect::<Result<_, _>>()?,
            policy: Free,
            passes_composition: false,
            shows_key_of: None,
        };
        declare(decl, Owner::Editor, Some(editor.title));
    }
    let default = |keys: &str, action: ActionId, context: KeyContext, fixed: bool| DefaultDecl {
        keys: keys.to_owned(),
        action,
        context,
        fixed,
    };
    let mut defaults = hbs_shell::default_decls(
        &action_id(super::assist::REVIEW)?,
        &action_id(super::test_file::SWITCH)?,
    )?;
    for (keys, id) in ASSEMBLY_CHORDS {
        defaults.push(default(keys, action_id(id)?, KeyContext::Shell, false));
    }
    for (id, keys, _, fixed, _) in hbs_view_review::REVIEW_KEYS {
        defaults.push(default(keys, action_id(id)?, KeyContext::Review, fixed));
    }
    for (id, keys, _) in hbs_view_conversation::CONVERSATION_KEYS {
        defaults.push(default(
            keys,
            action_id(id)?,
            KeyContext::Conversation,
            false,
        ));
    }
    for (keys, action) in hbs_view_settings::SETTINGS_SEARCH_KEYMAP {
        defaults.push(default(
            keys,
            action_id(action.id())?,
            KeyContext::Settings,
            false,
        ));
    }
    for row in hbs_ui::editor::editor_default_rows() {
        defaults.push(default(
            row.keys,
            action_id(row.id)?,
            context_named(row.context)?,
            false,
        ));
    }
    for (keys, id) in WAVE2_DEFAULTS {
        defaults.push(default(keys, action_id(id)?, KeyContext::Shell, false));
    }
    Ok(KeyCatalog {
        catalog: Arc::new(Catalog::new(decls, defaults).map_err(|error| format!("{error:?}"))?),
        owners,
        titles: Arc::new(titles),
    })
}

/// One registration of the app's keys: the effective table, the gpui bindings built from it in
/// its order, and the keys that pass the kit's protection while a field composes.
#[derive(Clone)]
pub struct KeyRegistration {
    pub table: Arc<EffectiveTable>,
    pub bindings: Vec<KeyBinding>,
    pub passing: Vec<SharedString>,
}

/// Why the apply function did not register a table (`hbstudio.md` KEY-C 2; `ux.md` 3
/// 「키의 낱말」: `키를 적용하지 못함: {원인}`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeysRefused {
    /// No owner builds a binding of `id` for `keys` in `context` (step 1).
    Unbuildable {
        id: String,
        keys: String,
        context: &'static str,
    },
    /// The kit refused the replacement and changed nothing (step 3).
    Kit(hbs_ui::KeymapReplaceError),
    /// A registered binding other than the two locked ones uses the locked keystroke, or one of
    /// the two is missing (step 4): the binding's keys, action and context as gpui names them.
    LockedKey(String),
}

impl KeysRefused {
    /// The cause in `lang`.
    pub fn text_in(&self, lang: UiLanguage) -> String {
        match self {
            KeysRefused::Unbuildable { id, keys, context } => hbs_ui::ui_format!(
                lang,
                "no binding can be built for {id} · {keys} · {context}",
                "{id} · {keys} · {context}의 묶음을 지을 수 없음"
            ),
            KeysRefused::Kit(error) => error.text_in(lang),
            KeysRefused::LockedKey(detail) => hbs_ui::ui_format!(
                lang,
                "the locked key Ctrl+Shift+F12 is not the safety key alone · {detail}",
                "잠긴 키 Ctrl+Shift+F12가 안전 키 하나만의 것이 아님 · {detail}"
            ),
        }
    }
}

impl KeyCatalog {
    /// Steps 1 and 2 of the apply function for `table`: the gpui binding of each binding by its
    /// action's owner, and the keys that pass a composing field (the one-keystroke bindings of
    /// the actions that declare it, `hbs_keymap.md` 9.6). The first binding no owner builds
    /// refuses the table.
    ///
    /// What is registered is what runs (`hbs_keymap.md` 9.1, package KEY-G3 fix round 1):
    /// - A binding another one beats (the second of an `overridden` or `same-key` conflict, 10)
    ///   is left out. gpui runs the next binding of the same keys when the first one goes on
    ///   (`propagate`, as an editor find action does while the bar is hidden); a beaten binding
    ///   registered behind it would then run, though the table and the key editor say it never
    ///   does.
    /// - The order is the table's, stably sorted first by the number of keys (every binding of
    ///   one keystroke before every chord), then by the number of the context's ancestors
    ///   (`KeyContext::ancestors`). gpui gives up a chord's wait when a binding of its first key
    ///   alone was registered after it; with every chord after every one-key binding a prefix
    ///   always waits (the 1 s rule of `prefix`, 10). gpui ranks bindings of one depth by their
    ///   order, and two contexts of `hbs_keymap.md` 4 share their element's depth: `EditorMenu`
    ///   is `menu` beside `HbsEditor`, `FindQuery` and `FindReplacement` are beside
    ///   `HbsFindBar`. The second key lets the deeper one outrank its ancestor there, as the
    ///   table's conflicts say (`shadowed`, 10), also for a user row of the ancestor's context
    ///   written after it. Bindings of the same keys have the same length, so the order within
    ///   one context, which decides `overridden` and `same-key`, stays the table's.
    pub fn registration(
        &self,
        table: Arc<EffectiveTable>,
        cx: &App,
    ) -> Result<KeyRegistration, KeysRefused> {
        let beaten: Vec<usize> = table
            .conflicts()
            .iter()
            .filter(|c| {
                matches!(
                    c.kind,
                    hbs_keymap::ConflictKind::Overridden | hbs_keymap::ConflictKind::SameKey
                )
            })
            .map(|c| c.second)
            .collect();
        let mut ordered: Vec<&hbs_keymap::Binding> = table
            .bindings()
            .iter()
            .enumerate()
            .filter(|(at, _)| !beaten.contains(at))
            .map(|(_, binding)| binding)
            .collect();
        ordered.sort_by_key(|binding| {
            (
                binding.keys.strokes().len(),
                binding.context.ancestors().len(),
            )
        });
        let mut bindings = Vec::with_capacity(ordered.len());
        for binding in ordered {
            let keys = binding.keys.canonical();
            let predicate = hbs_shell::context_predicate(binding.context);
            let id = binding.action.as_str();
            let built = match self.owners.get(&binding.action) {
                Some(Owner::Shell) => hbs_shell::key_binding(id, &keys, predicate, cx),
                Some(Owner::Settings) => hbs_view_settings::key_binding(id, &keys, predicate, cx),
                Some(Owner::Review) => hbs_view_review::key_binding(id, &keys, predicate, cx),
                Some(Owner::Conversation) => {
                    hbs_view_conversation::key_binding(id, &keys, predicate, cx)
                }
                Some(Owner::Editor) => hbs_ui::editor::editor_key_binding(id, &keys, predicate, cx),
                None => None,
            };
            let Some(built) = built else {
                return Err(KeysRefused::Unbuildable {
                    id: id.to_owned(),
                    keys,
                    context: binding.context.name(),
                });
            };
            bindings.push(built);
        }
        let mut passing: Vec<SharedString> = Vec::new();
        for binding in table.composition_bindings(&self.catalog) {
            let keys = SharedString::from(binding.keys.canonical());
            if !passing.contains(&keys) {
                passing.push(keys);
            }
        }
        Ok(KeyRegistration {
            table,
            bindings,
            passing,
        })
    }
}

/// Step 4 of the apply function: every binding registered now, the kit's protection included,
/// that uses the locked keystroke `ctrl-shift-f12` at any place is one of the two locked
/// bindings (`MakeSafe` in `Shell` and in `HbsSettings`), and both are there once.
pub fn locked_key_check(cx: &App) -> Result<(), KeysRefused> {
    let os = cx.platform_info().os;
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let mut found = Vec::new();
    for binding in keymap.bindings() {
        let locked = binding.keystrokes().iter().any(|key| {
            let key = key.inner();
            let m = key.modifiers;
            key.key == "f12" && m.control && m.shift && !m.alt && !m.platform && !m.function
        });
        if !locked {
            continue;
        }
        let context = binding
            .predicate()
            .map(|predicate| predicate.to_string())
            .unwrap_or_default();
        let keys = binding
            .keystrokes()
            .iter()
            .map(|key| key.unparse(os))
            .collect::<Vec<_>>()
            .join(" ");
        let name = binding.action().name();
        let is_safe = name == "hbs_shell::MakeSafe"
            && binding.keystrokes().len() == 1
            && (context == "Shell" || context == "HbsSettings");
        if !is_safe {
            return Err(KeysRefused::LockedKey(format!(
                "{keys} · {name} · {context}"
            )));
        }
        found.push(context);
    }
    found.sort();
    if found != ["HbsSettings", "Shell"] {
        return Err(KeysRefused::LockedKey(format!(
            "MakeSafe · {}",
            found.join(", ")
        )));
    }
    Ok(())
}

/// What became of one application of keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeysApplied {
    /// The new table is registered.
    Applied,
    /// The new table was refused; the table before is registered again.
    Refused(KeysRefused),
    /// The new table was refused and the table before could not be registered again either
    /// (or there was none): the app must not run on.
    Lost {
        refused: KeysRefused,
        again: Option<KeysRefused>,
    },
}

/// Steps 3 and 4 for `registration`: the replacement and the check.
fn register(cx: &mut App, registration: &KeyRegistration) -> Result<(), KeysRefused> {
    hbs_ui::replace_key_bindings(cx, registration.bindings.clone(), &registration.passing)
        .map_err(KeysRefused::Kit)?;
    locked_key_check(cx)
}

/// The apply function's steps 3 and 4 for `new`, and on a refusal the same for `previous`, the
/// table registered before (`hbstudio.md` KEY-C 2). One call: one turn of the main thread, so no
/// window's key handling sees a state in between.
pub fn apply_registration(
    cx: &mut App,
    new: &KeyRegistration,
    previous: Option<&KeyRegistration>,
) -> KeysApplied {
    let Err(refused) = register(cx, new) else {
        return KeysApplied::Applied;
    };
    let Some(previous) = previous else {
        return KeysApplied::Lost {
            refused,
            again: None,
        };
    };
    match register(cx, previous) {
        Ok(()) => KeysApplied::Refused(refused),
        Err(again) => KeysApplied::Lost {
            refused,
            again: Some(again),
        },
    }
}

/// The start's catalog and first registration (`hbstudio.md` KEY-C 1): the default table and
/// the locked binding, before any window and without waiting for the key file. Any failure is
/// the start error `Keymap` with its cause (in English, as before the settings are read).
pub(super) fn start_keys(cx: &mut App) -> Result<(KeyCatalog, KeyRegistration), StartError> {
    let keys = key_catalog().map_err(|cause| StartError::Keymap(cause.into()))?;
    let table = Arc::new(hbs_keymap::effective(&keys.catalog, None));
    let first = keys
        .registration(table, cx)
        .map_err(|refused| StartError::Keymap(refused.text_in(UiLanguage::English).into()))?;
    first_keys(cx, &first)?;
    give_editor_keys(cx, &keys.catalog, &first.table);
    Ok((keys, first))
}

/// Gives the kit the key each editor action shows in its first context, from the registered
/// `table` (`hbs_keymap.md` 9.3; package KEY-G3): the context menu's clipboard items show them.
fn give_editor_keys(cx: &mut App, catalog: &Catalog, table: &EffectiveTable) {
    let shown: Vec<(&'static str, SharedString)> = hbs_ui::editor::EDITOR_ACTIONS
        .iter()
        .filter_map(|decl| {
            let id = ActionId::new(decl.id)?;
            let context = decl
                .contexts
                .first()
                .copied()
                .and_then(KeyContext::from_name)?;
            let keys = table.shown_key(catalog, &id, context)?;
            Some((
                decl.id,
                SharedString::from(hbs_ui::key_label(&keys.canonical())),
            ))
        })
        .collect();
    hbs_ui::editor::set_shown_editor_keys(cx, shown);
}

/// The start's first application of `first` (`hbstudio.md` KEY-C 2): nothing is registered
/// before it, so a refusal has no table to go back to and is the start error `Keymap` with its
/// cause (in English); applied, the registration is in force.
pub fn first_keys(cx: &mut App, first: &KeyRegistration) -> Result<(), StartError> {
    match apply_registration(cx, first, None) {
        KeysApplied::Applied => Ok(()),
        KeysApplied::Refused(refused) | KeysApplied::Lost { refused, .. } => Err(
            StartError::Keymap(refused.text_in(UiLanguage::English).into()),
        ),
    }
}

impl Assembly {
    /// The app's key catalog.
    pub fn key_catalog(&self) -> &KeyCatalog {
        &self.keys
    }

    /// The registration in force: the table every place shows keys from.
    pub fn registered_keys(&self) -> &KeyRegistration {
        &self.registered
    }

    /// The cause of the last refused table; `None` after a table was registered.
    pub fn key_refusal(&self) -> Option<&KeysRefused> {
        self.key_refusal.as_ref()
    }

    /// The apply function for `table` (`hbstudio.md` KEY-C 2), over the registration in force.
    pub fn apply_keys(
        &mut self,
        table: Arc<EffectiveTable>,
        cx: &mut Context<Self>,
    ) -> Result<(), KeysRefused> {
        let new = match self.keys.registration(table, cx) {
            Ok(new) => new,
            Err(refused) => {
                self.keys_refused(refused.clone(), cx);
                return Err(refused);
            }
        };
        let previous = self.registered.clone();
        self.apply_registration_over(new, previous, cx)
    }

    /// The apply function's steps 3 to 6 for `new`, with `previous` the registration to go back
    /// to on a refusal: registered, `new` is the table in force and the shell shows it; refused,
    /// the refusal is a notice and the table before stays; lost, the app ends with the cause
    /// (`AssemblyEvent::KeysLost`). `apply_keys` calls it with the registration in force.
    pub fn apply_registration_over(
        &mut self,
        new: KeyRegistration,
        previous: KeyRegistration,
        cx: &mut Context<Self>,
    ) -> Result<(), KeysRefused> {
        match apply_registration(cx, &new, Some(&previous)) {
            KeysApplied::Applied => {
                self.registered = new;
                self.key_refusal = None;
                give_editor_keys(cx, &self.keys.catalog, &self.registered.table);
                self.show_keys(cx);
                self.push_keys(cx);
                Ok(())
            }
            KeysApplied::Refused(refused) => {
                self.registered = previous;
                self.keys_refused(refused.clone(), cx);
                Err(refused)
            }
            KeysApplied::Lost { refused, again } => {
                let cause = again.unwrap_or_else(|| refused.clone());
                let text = SharedString::from(cause.text_in(UiLanguage::English));
                cx.emit(super::AssemblyEvent::KeysLost(crate::StartError::Keymap(
                    text,
                )));
                cx.quit();
                Err(refused)
            }
        }
    }

    fn keys_refused(&mut self, refused: KeysRefused, cx: &mut Context<Self>) {
        let shown = refused.clone();
        self.key_refusal = Some(refused);
        self.push_keys(cx);
        self.translated_notice(
            NoticeLevel::Error,
            move |lang| {
                hbs_ui::ui_format!(
                    lang,
                    "Keys not applied: {}",
                    "키를 적용하지 못함: {}",
                    shown.text_in(lang)
                )
            },
            cx,
        );
    }

    /// Gives the shell the registered table (`hbs_shell.md` KEY-C 5).
    pub(super) fn show_keys(&self, cx: &mut App) {
        let Some(shell) = self.shell.clone() else {
            return;
        };
        let keys = hbs_shell::KeyTable {
            table: self.registered.table.clone(),
            catalog: self.keys.catalog.clone(),
            titles: self.keys.titles.clone(),
        };
        shell.update(cx, |shell, cx| shell.set_key_table(keys, cx));
        // The welcome page's action rows end in their keys from the same table (review L28):
        // the user's key file applied, nothing for the action without a command.
        if let Some(welcome) = self.welcome_view() {
            let shown = |id: &str| {
                let id = ActionId::new(id)?;
                self.registered
                    .table
                    .shown_key(&self.keys.catalog, &id, KeyContext::Shell)
                    .map(|keys| SharedString::from(hbs_ui::key_label(&keys.canonical())))
            };
            let keys = hbs_view_welcome::WelcomeAction::ALL.map(|action| match action {
                hbs_view_welcome::WelcomeAction::OpenFolder => shown(crate::COMMAND_OPEN_FOLDER),
                hbs_view_welcome::WelcomeAction::NewProject => {
                    shown(super::commands::newprj::COMMAND_NEW_PROJECT)
                }
                hbs_view_welcome::WelcomeAction::SetUpBench => shown(crate::COMMAND_BENCH_SETUP),
                hbs_view_welcome::WelcomeAction::OpenExample => None,
            });
            welcome.update(cx, |welcome, cx| welcome.set_keys(keys, cx));
        }
        // The run panel's stop and rerun buttons show their keys from the same table (judgment
        // J153).
        if let Some(panel) = self.run_panel() {
            let shown = |id: &str| {
                let id = ActionId::new(id)?;
                self.registered
                    .table
                    .shown_key(&self.keys.catalog, &id, KeyContext::Shell)
                    .map(|keys| SharedString::from(hbs_ui::key_label(&keys.canonical())))
            };
            let (stop, rerun) = (shown(hbs_shell::RUN_STOP), shown(hbs_shell::RUN_RERUN));
            let start = [
                shown(super::direct::RUN_WITHOUT_DEBUGGING),
                shown(super::direct::DEBUG_START),
            ];
            panel.update(cx, |panel, cx| {
                panel.set_shown_keys(stop, rerun, cx);
                panel.set_start_keys(start, cx);
            });
        }
    }

    /// The key file's model read the file (`hbstudio.md` KEY-C 1): a file whose user layer is not
    /// applied is a notice with why; the table it built goes to the apply function unless it is
    /// the one in force.
    pub(super) fn keymap_event(&mut self, event: &KeymapEvent, cx: &mut Context<Self>) {
        let KeymapEvent::Changed(snapshot) = event;
        let snapshot: Arc<KeymapSnapshot> = snapshot.clone();
        if snapshot.file.is_error() {
            let file = snapshot.file.clone();
            self.translated_notice(
                NoticeLevel::Error,
                move |lang| key_file_problem_in(lang, &file).unwrap_or_default(),
                cx,
            );
        }
        if *snapshot.table != *self.registered.table {
            let _refused = self.apply_keys(snapshot.table.clone(), cx);
        } else {
            // The file builds the table in force again (review KEY-G1 F6): no refusal stands.
            self.key_refusal = None;
        }
        // The key editor shows the file's state and the registered table (package KEY-G2).
        self.push_keys(cx);
    }

    /// What the key editor of an open settings window is given (`hbs_view_settings.md` KEY-C
    /// 2): the registered table, the catalog, the titles, the key file's snapshot and the last
    /// refusal. Nothing without a settings window.
    pub(super) fn push_keys(&self, cx: &mut App) {
        let (Some(view), Some(handle)) = (self.settings_view.clone(), self.settings_window) else {
            return;
        };
        let refusal = self.key_refusal.as_ref().map(|refused| {
            [UiLanguage::English, UiLanguage::Korean]
                .map(|lang| SharedString::from(refused.text_in(lang)))
        });
        let input = hbs_view_settings::KeyEditorInput {
            table: self.registered.table.clone(),
            catalog: self.keys.catalog.clone(),
            titles: self.keys.titles.clone(),
            file: self.models.keymap.read(cx).snapshot(),
            refusal,
            write_failure: self.models.keymap.read(cx).write_failure().cloned(),
        };
        // `Err` when the window is gone: there is no editor to give it to.
        let _ = handle.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.set_keys(input, window, cx))
        });
    }

    /// The key editor asks for changes of the key file (`hbstudio.md` KEY-C 7): the key file's
    /// model writes them; a refusal at once is a notice with why (the editor says it too, from the
    /// model's snapshot, once the write ends).
    pub(super) fn write_keys(&mut self, edits: Vec<KeymapEdit>, cx: &mut Context<Self>) {
        let answer = self
            .models
            .keymap
            .update(cx, |keymap, cx| keymap.write(edits, cx));
        if let Err(error) = answer {
            // The editor says it too, in its banner (judgment J159 F5).
            let words = [UiLanguage::English, UiLanguage::Korean]
                .map(|lang| SharedString::from(hbs_view_settings::write_error_in(lang, &error)));
            if let (Some(view), Some(handle)) = (self.settings_view.clone(), self.settings_window) {
                // `Err` when the window is gone: there is no editor to tell.
                let _ = handle.update(cx, |_, window, cx| {
                    view.update(cx, |view, cx| view.key_write_refused(words, window, cx))
                });
            }
            self.translated_notice(
                NoticeLevel::Warning,
                move |lang| hbs_view_settings::write_error_in(lang, &error),
                cx,
            );
        }
    }

    /// The key editor of the settings window is shown (`키: 키 편집기 열기`): the window opens or
    /// comes to the front, and its category 키보드 is chosen.
    fn show_key_editor(&mut self, cx: &mut Context<Self>) {
        self.open_settings_window(cx);
        let (Some(view), Some(handle)) = (self.settings_view.clone(), self.settings_window) else {
            return;
        };
        // `Err` when the window is gone: nothing to show.
        let _ = handle.update(cx, |_, window, cx| {
            view.update(cx, |view, cx| view.show_keys(window, cx))
        });
    }

    /// The three key commands (`hbstudio.md` KEY-C 4); `false` for another id.
    pub(super) fn keymap_command(&mut self, id: &str, cx: &mut Context<Self>) -> bool {
        match id {
            KEYMAP_OPEN => {
                // The key editor is the settings window's category 키보드; opening it reads the
                // key file (`hbs_keymap.md` 7.1).
                self.models
                    .keymap
                    .update(cx, |keymap, cx| keymap.reload(cx));
                self.show_key_editor(cx);
            }
            KEYMAP_OPEN_FILE => {
                let path = self.models.keymap.read(cx).path().map(Path::to_path_buf);
                if let Ok(path) = path {
                    // A refusal was said in a notice.
                    let _ = self.open(
                        &path,
                        NavTarget::Start,
                        super::tabs::Purpose::KeymapFile,
                        None,
                        cx,
                    );
                }
            }
            KEYMAP_RELOAD => self
                .models
                .keymap
                .update(cx, |keymap, cx| keymap.reload(cx)),
            _ => return false,
        }
        true
    }

    /// The key file was saved as a document: it is read again (as the settings file, 49.5).
    pub(super) fn keymap_document_saved(&mut self, cx: &mut Context<Self>) {
        self.models
            .keymap
            .update(cx, |keymap, cx| keymap.reload(cx));
    }

    /// The bench rerun confirmation (`hbstudio.md` KEY-C 9; judgment J133): the run panel's
    /// rerun on the bench waits before its start request; the window shows the run over the
    /// bench in the shell's dialog layer and its answer goes back to the panel. A window that
    /// cannot open answers [취소] and says why.
    pub(super) fn confirm_bench_rerun(
        &mut self,
        rerun: hbs_view_run::BenchRerun,
        cx: &mut Context<Self>,
    ) {
        use hbs_view_bench::{
            BenchRunAnswer, BenchRunConfirmation, BenchRunOrigin, BenchRunRequest,
            BenchRunSelection,
        };
        let Some(panel) = self.run_panel() else {
            return;
        };
        let context = self.models.context.read(cx).snapshot();
        let name = |path: Option<&Path>, suffix: &str| {
            path.and_then(|p| super::operate::look::chosen_name(p, suffix))
        };
        // The window names the bench and the DUT profile as an AI operation's bench run window
        // does; a row it cannot name is no confirmation to ask for, and nothing starts.
        let (Some(bench), Some(profile)) = (
            name(context.bench.as_deref(), ".bench.toml"),
            name(Some(&rerun.profile), ".dut.toml"),
        ) else {
            panel.update(cx, |panel, cx| panel.answer_bench_rerun(false, cx));
            self.translated_notice(
                NoticeLevel::Warning,
                |lang| {
                    lang.label(
                        "Bench rerun not started: the run's bench or DUT profile is not known",
                        "벤치 다시 실행을 시작하지 않음: 실행의 벤치 또는 DUT 프로필을 모름",
                    )
                },
                cx,
            );
            return;
        };
        let selection = match &rerun.scope {
            hbs_runs::RunScope::File => None,
            hbs_runs::RunScope::Test(name) => {
                Some(BenchRunSelection::Test(name.to_string().into()))
            }
            hbs_runs::RunScope::Tag(name) => {
                Some(BenchRunSelection::Tag(name.as_str().to_owned().into()))
            }
            // The failed tests run again (packages UXR-TEST, UXR-RUN2): the window lists their
            // names, a row each, under the line the command said.
            hbs_runs::RunScope::Tests(names) => Some(BenchRunSelection::Tests(
                names
                    .iter()
                    .map(|name| gpui::SharedString::from(name.to_string()))
                    .collect(),
            )),
        };
        let request = BenchRunRequest {
            bench: bench.into(),
            profile: profile.into(),
            file: file_name(&rerun.file),
            selection,
            debug: rerun.debug,
            origin: BenchRunOrigin::Rerun,
            rerun_line: rerun.tests_line.clone(),
        };
        let (Some(look), Some(id)) = (
            self.main_appearance.clone(),
            hbs_shell::DialogId::new(BENCH_RERUN_DIALOG),
        ) else {
            panel.update(cx, |panel, cx| panel.answer_bench_rerun(false, cx));
            return;
        };
        let station = self.models.station.clone();
        let opened = self.in_main_window(cx, |shell, window, cx| {
            let view = cx.new(|cx| BenchRunConfirmation::new(station, request, look, cx));
            shell
                .update(cx, |s, cx| {
                    s.open_dialog(id.clone(), view.clone(), window, cx)
                })
                .map(|_| view)
        });
        match opened {
            Some(Ok(view)) => {
                let answered = cx.subscribe(&view, |this, _, answer: &BenchRunAnswer, cx| {
                    this.bench_rerun_answered(*answer == BenchRunAnswer::Start, cx)
                });
                self.bench_rerun = Some(answered);
            }
            Some(Err(error)) => {
                panel.update(cx, |panel, cx| panel.answer_bench_rerun(false, cx));
                self.error_notice(NoticeLevel::Warning, &error, cx);
            }
            None => panel.update(cx, |panel, cx| panel.answer_bench_rerun(false, cx)),
        }
    }

    fn bench_rerun_answered(&mut self, start: bool, cx: &mut Context<Self>) {
        self.bench_rerun = None;
        if let Some(id) = hbs_shell::DialogId::new(BENCH_RERUN_DIALOG)
            && let Some(Err(error)) = self.in_main_window(cx, |shell, window, cx| {
                shell.update(cx, |s, cx| s.close_dialog(&id, window, cx))
            })
        {
            self.error_notice(NoticeLevel::Warning, &error, cx);
        }
        if let Some(panel) = self.run_panel() {
            panel.update(cx, |panel, cx| panel.answer_bench_rerun(start, cx));
        }
    }

    /// The Help key list's rows (`hbstudio.md` KEY-C 5): every binding of the registered table
    /// that runs, in its order, with the action's title (its id when it has none), the keys and
    /// the source's word.
    pub fn key_list_rows(&self) -> Vec<KeyListRow> {
        let table = &self.registered.table;
        let beaten: Vec<usize> = table
            .conflicts()
            .iter()
            .filter(|c| {
                matches!(
                    c.kind,
                    hbs_keymap::ConflictKind::Overridden | hbs_keymap::ConflictKind::SameKey
                )
            })
            .map(|c| c.second)
            .collect();
        table
            .bindings()
            .iter()
            .enumerate()
            .filter(|(at, _)| !beaten.contains(at))
            .map(|(_, binding)| {
                let later = DECLARED_LATER
                    .iter()
                    .find(|(id, _)| *id == binding.action.as_str())
                    .map(|(_, title)| *title);
                let title = match (later, self.keys.titles.get(&binding.action)) {
                    // A command its package registers later (package UXR-TEST): its title and
                    // that it is not there yet; its key runs nothing until then.
                    (Some(title), _) => [UiLanguage::English, UiLanguage::Korean].map(|lang| {
                        SharedString::from(format!("{} · {}", title.text(lang), NOT_YET.text(lang)))
                    }),
                    (None, Some(title)) => [title.english, title.korean].map(SharedString::from),
                    (None, None) => {
                        [0, 1].map(|_| SharedString::from(binding.action.as_str().to_owned()))
                    }
                };
                KeyListRow {
                    title,
                    keys: hbs_ui::key_label(&binding.keys.canonical()).into(),
                    source: source_word(binding.source),
                }
            })
            .collect()
    }
}

/// The dialog id of the bench rerun confirmation.
const BENCH_RERUN_DIALOG: &str = "hbstudio.run.bench-rerun";

/// The last part of `path`, or the whole path when it has none.
fn file_name(path: &Path) -> SharedString {
    path.file_name()
        .map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        )
        .into()
}

/// Whether a key command can run now (`hbstudio.md` KEY-C 4); `None` for another id.
pub(super) fn availability(
    id: &str,
    models: &super::Models,
    fixed: &super::register::Fixed,
    cx: &App,
) -> Option<Availability> {
    let unavailable = |english: &'static str, korean: &'static str| {
        Availability::Unavailable(
            OneLine::bilingual(english, korean).unwrap_or_else(|| fixed.pending.clone()),
        )
    };
    let keymap = models.keymap.read(cx);
    match id {
        KEYMAP_OPEN => Some(Availability::Available),
        KEYMAP_RELOAD => Some(match keymap.path() {
            Ok(_) => Availability::Available,
            Err(_) => unavailable("Settings folder unknown", "설정 폴더를 알 수 없음"),
        }),
        KEYMAP_OPEN_FILE => Some(match (&keymap.snapshot().file, keymap.path()) {
            (_, Err(_)) => unavailable("Settings folder unknown", "설정 폴더를 알 수 없음"),
            (KeymapFile::NotRead, _) => unavailable("Searching", "찾는 중"),
            (KeymapFile::Missing, _) => unavailable("no key file", "키 파일 없음"),
            _ => Availability::Available,
        }),
        _ => None,
    }
}
