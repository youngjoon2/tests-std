//! The assembly's catalog against the hand copy of `hbs_keymap.md` 12.1 to 12.3 (`hbstudio.md`
//! KEY-C 3; judgment J144 F5).

use std::collections::BTreeSet;

use gpui::TestAppContext;
use hbs_keymap::{BindingSource, KeyPolicy, KeySequence};
use hbstudio::fixtures::keys::{
    ACTIONS, CONFIRMATION_FOLLOWS, DEFAULTS, FREE, NO_KEY, SHOWS_KEY_OF,
};

use crate::support::ScratchApp;

/// The code table of the command key policies is the hand copy of 12.2: each command once, its
/// policy the one of its table there, the action whose key it shows the one of its "보이는 키"
/// cell, none for the others. Catches a policy read from a name, a command moved to another
/// table, and a shown key the contract does not give.
#[test]
fn the_policy_table_is_the_hand_copy_of_12_2() {
    let mut seen = BTreeSet::new();
    for (id, policy, shows) in hbstudio::COMMAND_KEY_POLICIES {
        assert!(seen.insert(id), "{id} twice");
        let hand = if CONFIRMATION_FOLLOWS.contains(&id) {
            KeyPolicy::ConfirmationFollows
        } else if NO_KEY.contains(&id) {
            KeyPolicy::NoKey
        } else if FREE.contains(&id) {
            KeyPolicy::Free
        } else {
            panic!("{id} is no row of 12.2");
        };
        assert_eq!(policy, hand, "{id}");
        let hand_shows = SHOWS_KEY_OF
            .iter()
            .find(|(command, _)| *command == id)
            .map(|(_, shown)| *shown);
        assert_eq!(shows, hand_shows, "{id}");
    }
    assert_eq!(
        seen.len(),
        CONFIRMATION_FOLLOWS.len() + NO_KEY.len() + FREE.len()
    );
}

/// Every command the app registers (the palette's rows with an empty query: the assembly's
/// and the shell's four) has a row of the policy table, and every row a registered command
/// (`hbstudio.md` KEY-C 3). Catches a command registered without a policy (the catalog would
/// refuse its key) and a row whose command is gone.
#[gpui::test]
fn every_registered_command_has_a_policy_row_and_every_row_a_command(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("key-g1-policy-rows");
    let mut h = super::launch_with(cx, &scratch, None);
    let shell = crate::start::shell(&h);
    let mut main = h.main_window();
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| shell.toggle_palette(window, cx).unwrap())
    });
    main.draw();
    let picker = main.update(|_, cx| shell.read(cx).palette()).unwrap();
    let registered: BTreeSet<String> = main.update(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .map(|item| item.id.to_string())
            .collect()
    });
    // Package UXR-RUN: the commands of 12.5 that the wave's later packages register are rows
    // without a command until then, and no other row is.
    let rows: BTreeSet<String> = hbstudio::COMMAND_KEY_POLICIES
        .iter()
        .map(|(id, _, _)| (*id).to_owned())
        .filter(|id| !hbstudio::fixtures::keys::NOT_YET_REGISTERED.contains(&id.as_str()))
        .collect();
    assert_eq!(registered, rows);
    for id in hbstudio::fixtures::keys::NOT_YET_REGISTERED {
        assert!(
            hbstudio::COMMAND_KEY_POLICIES
                .iter()
                .any(|(row, _, _)| *row == id),
            "{id}"
        );
    }
    drop(main);
    drop(h);
    scratch.finish();
}

/// The catalog's defaults are those of 12.3 in its order (the shell's, the assembly's chords,
/// the review's, the conversation's, the settings window's, then the editor's), each as the hand
/// copy writes it; the editor's are its tables' rows and its chord, none fixed since package
/// KEY-G3 (a key file changes them as any other default). The only default of an action of
/// `no-key` is the review's fixed `escape`, the one 12.1 names (J144 F5), and it is the only
/// fixed default. The actions of 12.1 that are no command have their policies. Catches a default
/// lost, added, moved or of another context, a `no-key` action given a key, and an editor key a
/// key file cannot change.
#[test]
fn the_catalog_holds_the_defaults_of_12_3() {
    let keys = hbstudio::key_catalog().unwrap();
    let catalog = &keys.catalog;
    let defaults = catalog.defaults();
    let editor_rows = hbs_ui::editor::editor_default_rows();
    let (editor, app): (Vec<_>, Vec<_>) = defaults
        .iter()
        .partition(|binding| binding.action.as_str().starts_with("editor."));
    let canonical = |keys: &str| KeySequence::parse(keys).unwrap().canonical();
    let app: Vec<(String, String, String, bool)> = app
        .iter()
        .map(|b| {
            (
                b.keys.canonical(),
                b.action.as_str().to_owned(),
                b.context.name().to_owned(),
                b.source == BindingSource::Fixed,
            )
        })
        .collect();
    let hand: Vec<(String, String, String, bool)> = DEFAULTS
        .iter()
        .filter(|(_, action, _, _)| !action.starts_with("editor."))
        .map(|(keys, action, context, fixed)| {
            (
                canonical(keys),
                (*action).to_owned(),
                (*context).to_owned(),
                *fixed,
            )
        })
        .collect();
    assert_eq!(app, hand);
    let editor: Vec<(String, String, String, bool)> = editor
        .iter()
        .map(|b| {
            (
                b.keys.canonical(),
                b.action.as_str().to_owned(),
                b.context.name().to_owned(),
                b.source == BindingSource::Fixed,
            )
        })
        .collect();
    let hand_editor: Vec<(String, String, String, bool)> = editor_rows
        .iter()
        .map(|row| {
            (
                canonical(row.keys),
                row.id.to_owned(),
                row.context.to_owned(),
                false,
            )
        })
        .collect();
    assert_eq!(editor, hand_editor);
    assert_eq!(editor_rows.len(), 56 + 12 + 7 + 4 + 2 + 1);
    assert!(DEFAULTS.contains(&("ctrl-k ctrl-c", "editor.toggle_comment", "Editor", false)));
    let fixed: Vec<&str> = defaults
        .iter()
        .filter(|b| b.source == BindingSource::Fixed)
        .map(|b| b.action.as_str())
        .collect();
    assert_eq!(fixed, ["review.cancel_confirmation"]);
    let no_key: Vec<(String, &str, &str, BindingSource)> = defaults
        .iter()
        .filter(|b| {
            catalog
                .action(b.action.as_str())
                .is_some_and(|decl| decl.policy == KeyPolicy::NoKey)
        })
        .map(|b| {
            (
                b.keys.canonical(),
                b.action.as_str(),
                b.context.name(),
                b.source,
            )
        })
        .collect();
    assert_eq!(
        no_key,
        [(
            "escape".to_owned(),
            "review.cancel_confirmation",
            "Review",
            BindingSource::Fixed
        )]
    );
    for (id, policy) in ACTIONS {
        let decl = catalog.action(id).unwrap();
        assert_eq!(decl.policy.as_str(), policy, "{id}");
    }
    let safe = catalog.action(hbs_keymap::LOCKED_ACTION).unwrap();
    assert!(safe.passes_composition);
    let save = catalog.action(hbs_shell::COMMAND_TAB_SAVE).unwrap();
    assert!(save.passes_composition);
    let passing: Vec<&str> = catalog
        .actions()
        .iter()
        .filter(|decl| decl.passes_composition)
        .map(|decl| decl.id.as_str())
        .collect();
    assert_eq!(
        passing,
        [hbs_keymap::LOCKED_ACTION, hbs_shell::COMMAND_TAB_SAVE]
    );
}
