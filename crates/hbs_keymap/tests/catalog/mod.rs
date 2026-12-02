//! The catalog's rules (`hbs_keymap.md` 5.3, `Catalog::new`): a catalog that keeps them keeps
//! its declarations in order, and each rule broken alone gives its own error, the first rule of
//! the table winning when two are broken.

use hbs_keymap::{
    BindingSource, Catalog, CatalogError, KeyContext, KeyError, KeyPolicy, LOCKED_ACTION,
};

use crate::support::{action, default, id, make_safe};

const SHELL: KeyContext = KeyContext::Shell;
const SETTINGS: KeyContext = KeyContext::Settings;
const EDITOR: KeyContext = KeyContext::Editor;

fn actions() -> Vec<hbs_keymap::ActionDecl> {
    vec![
        make_safe(),
        action(
            "shell.run.start",
            &[SHELL],
            KeyPolicy::ConfirmationFollows,
            false,
            None,
        ),
        action(
            "shell.zoom.in",
            &[SHELL, SETTINGS],
            KeyPolicy::Free,
            false,
            None,
        ),
        action(
            "hbstudio.bench.keep",
            &[SHELL],
            KeyPolicy::NoKey,
            false,
            None,
        ),
        action(
            "hbstudio.bench.safe",
            &[SHELL],
            KeyPolicy::NoKey,
            false,
            Some(LOCKED_ACTION),
        ),
        action(
            "review.cancel_confirmation",
            &[KeyContext::Review],
            KeyPolicy::NoKey,
            false,
            None,
        ),
        action("editor.undo", &[EDITOR], KeyPolicy::Free, false, None),
    ]
}

fn defaults() -> Vec<hbs_keymap::DefaultDecl> {
    vec![
        default("f4", "shell.run.start", SHELL, false),
        default("ctrl-=", "shell.zoom.in", SHELL, false),
        default("ctrl-=", "shell.zoom.in", SETTINGS, false),
        default(
            "escape",
            "review.cancel_confirmation",
            KeyContext::Review,
            true,
        ),
        default("Alt-Ctrl-z", "editor.undo", EDITOR, false),
    ]
}

fn refused(
    actions: Vec<hbs_keymap::ActionDecl>,
    defaults: Vec<hbs_keymap::DefaultDecl>,
) -> CatalogError {
    match Catalog::new(actions, defaults) {
        Ok(catalog) => panic!("refused, got {catalog:?}"),
        Err(error) => error,
    }
}

/// A catalog that keeps the rules keeps its actions and defaults in the order given, reads the
/// default keys to their canonical value (`Alt-Ctrl-z` is `ctrl-alt-z`), marks the fixed one, and finds
/// an action by id. Catches reordered defaults (the registration order), a lost fixed source,
/// and keys kept as written.
#[test]
fn a_good_catalog_keeps_its_order() {
    let catalog = match Catalog::new(actions(), defaults()) {
        Ok(catalog) => catalog,
        Err(error) => panic!("a catalog: {error:?}"),
    };
    assert_eq!(catalog.actions(), actions().as_slice());
    let spelled: Vec<(String, &str, KeyContext, BindingSource)> = catalog
        .defaults()
        .iter()
        .map(|b| (b.keys.canonical(), b.action.as_str(), b.context, b.source))
        .collect();
    assert_eq!(
        spelled,
        vec![
            (
                "f4".into(),
                "shell.run.start",
                SHELL,
                BindingSource::Default
            ),
            (
                "ctrl-=".into(),
                "shell.zoom.in",
                SHELL,
                BindingSource::Default
            ),
            (
                "ctrl-=".into(),
                "shell.zoom.in",
                SETTINGS,
                BindingSource::Default
            ),
            (
                "escape".into(),
                "review.cancel_confirmation",
                KeyContext::Review,
                BindingSource::Fixed
            ),
            (
                "ctrl-alt-z".into(),
                "editor.undo",
                EDITOR,
                BindingSource::Default
            ),
        ]
    );
    assert_eq!(
        catalog.action("shell.zoom.in").map(|a| a.contexts.clone()),
        Some(vec![SHELL, SETTINGS])
    );
    assert!(catalog.action("shell.no_such").is_none());
}

/// Each rule of 5.3 broken alone gives its error with the names it carries. Catches a rule not
/// checked and an error with the wrong names.
#[test]
fn each_rule_has_its_error() {
    // DuplicateAction
    let mut twice = actions();
    twice.push(action(
        "shell.run.start",
        &[SHELL],
        KeyPolicy::Free,
        false,
        None,
    ));
    assert_eq!(
        refused(twice, defaults()),
        CatalogError::DuplicateAction(id("shell.run.start"))
    );
    // NoContext
    let mut none = actions();
    none.push(action("shell.nowhere", &[], KeyPolicy::Free, false, None));
    assert_eq!(
        refused(none, defaults()),
        CatalogError::NoContext(id("shell.nowhere"))
    );
    // ShowsUnknown
    let mut shows = actions();
    shows.push(action(
        "hbstudio.x.y",
        &[SHELL],
        KeyPolicy::Free,
        false,
        Some("shell.gone"),
    ));
    assert_eq!(
        refused(shows, defaults()),
        CatalogError::ShowsUnknown {
            action: id("hbstudio.x.y"),
            shows: id("shell.gone")
        }
    );
    // DefaultKeys
    let mut bad = defaults();
    bad.push(default("Ctrl+Shift+P", "shell.zoom.in", SHELL, false));
    assert_eq!(
        refused(actions(), bad),
        CatalogError::DefaultKeys {
            keys: "Ctrl+Shift+P".into(),
            error: KeyError::UnknownKey {
                word: "Ctrl+Shift+P".into()
            }
        }
    );
    // DefaultUnknownAction
    let mut unknown = defaults();
    unknown.push(default("f7", "shell.gone", SHELL, false));
    assert_eq!(
        refused(actions(), unknown),
        CatalogError::DefaultUnknownAction {
            keys: "f7".into(),
            action: id("shell.gone")
        }
    );
    // DefaultContext
    let mut elsewhere = defaults();
    elsewhere.push(default("f7", "shell.run.start", SETTINGS, false));
    assert_eq!(
        refused(actions(), elsewhere),
        CatalogError::DefaultContext {
            keys: "f7".into(),
            action: id("shell.run.start"),
            context: SETTINGS
        }
    );
    // DefaultForNoKey: see no_key_actions_have_only_a_fixed_escape.
    let mut keep = defaults();
    keep.push(default("ctrl-alt-k", "hbstudio.bench.keep", SHELL, false));
    assert_eq!(
        refused(actions(), keep),
        CatalogError::DefaultForNoKey {
            keys: "ctrl-alt-k".into(),
            action: id("hbstudio.bench.keep")
        }
    );
    // DuplicateDefault: the same keys in another spelling, in the same context.
    let mut same = defaults();
    same.push(default("Ctrl-=", "shell.run.start", SHELL, false));
    assert_eq!(
        refused(actions(), same),
        CatalogError::DuplicateDefault {
            keys: "Ctrl-=".into(),
            context: SHELL
        }
    );
}

/// `DefaultForNoKey` (fix round 1, J140): a `no-key` action has no default binding, editable
/// or fixed, but a confirmation's fixed cancel key, the one keystroke `escape`; the make-safe
/// action has not even that, so its only key stays the locked binding (J126 4). Catches a fixed
/// default that gives a `no-key` action a key (the arming kept by a fixed key), a second key
/// for the make-safe action, and an `escape` taken in a chord or unfixed.
#[test]
fn no_key_actions_have_only_a_fixed_escape() {
    let review = KeyContext::Review;
    for (keys, action, context, fixed) in [
        ("ctrl-alt-k", "hbstudio.bench.keep", SHELL, true),
        ("escape", "hbstudio.bench.keep", SHELL, false),
        ("escape escape", "review.cancel_confirmation", review, true),
        ("shift-escape", "review.cancel_confirmation", review, true),
        ("enter", "review.cancel_confirmation", review, true),
        ("ctrl-alt-s", "shell.safety.make_safe", SHELL, true),
        ("escape", "shell.safety.make_safe", SETTINGS, true),
        ("ctrl-alt-s", "hbstudio.bench.safe", SHELL, true),
    ] {
        let mut more = defaults();
        more.push(default(keys, action, context, fixed));
        assert_eq!(
            refused(actions(), more),
            CatalogError::DefaultForNoKey {
                keys: keys.into(),
                action: id(action)
            },
            "{keys} {action}"
        );
    }
    // The confirmation's fixed escape, in any spelling, is taken (the defaults hold one).
    let mut spelled = defaults();
    spelled.retain(|d| d.action.as_str() != "review.cancel_confirmation");
    spelled.push(default(
        "Escape",
        "review.cancel_confirmation",
        review,
        true,
    ));
    assert!(Catalog::new(actions(), spelled).is_ok());
    // A fixed default of a free action is no concern of this rule.
    let mut free = defaults();
    free.push(default("ctrl-alt-u", "editor.undo", EDITOR, true));
    assert!(Catalog::new(actions(), free).is_ok());
}

/// `DuplicateContext` (fix round 1, J140): an action lists each context once; the error names
/// the action and the repeated context, after `NoContext` and before `ShowsUnknown`. Catches
/// a repeated context let through (a row without `context` would bind it twice) and the check
/// placed elsewhere in the table's order.
#[test]
fn an_action_lists_each_context_once() {
    let mut twice = actions();
    twice.push(action(
        "shell.zoom.out",
        &[SHELL, SETTINGS, SHELL],
        KeyPolicy::Free,
        false,
        Some("shell.gone"),
    ));
    assert_eq!(
        refused(twice.clone(), defaults()),
        CatalogError::DuplicateContext {
            action: id("shell.zoom.out"),
            context: SHELL
        }
    );
    twice.push(action("shell.nowhere", &[], KeyPolicy::Free, false, None));
    assert_eq!(
        refused(twice, defaults()),
        CatalogError::NoContext(id("shell.nowhere"))
    );
}

/// `DefaultLockedKey`: no default uses `ctrl-shift-f12` at any place, in any spelling, for any
/// action, even fixed. Catches a check of the first place only, of the written text only, and a
/// fixed default let through.
#[test]
fn no_default_uses_the_locked_keys() {
    for (keys, action, fixed) in [
        ("ctrl-shift-f12", "shell.zoom.in", false),
        ("Shift-Ctrl-F12", "shell.zoom.in", false),
        ("ctrl-k ctrl-shift-f12", "shell.run.start", false),
        ("ctrl-shift-f12 ctrl-a", "shell.run.start", false),
        ("ctrl-shift-f12", "shell.run.start", true),
    ] {
        let mut locked = defaults();
        locked.push(default(keys, action, SHELL, fixed));
        assert_eq!(
            refused(actions(), locked),
            CatalogError::DefaultLockedKey {
                keys: keys.into(),
                action: id(action)
            },
            "{keys}"
        );
    }
}

/// `LockedAction`: the make-safe action exists, in `Shell` and `Settings` in that order, with
/// the policy `no-key`, and runs during composition. Catches each of the four conditions left
/// unchecked.
#[test]
fn the_make_safe_action_is_declared_as_the_contract_says() {
    let without: Vec<_> = actions()
        .into_iter()
        .filter(|a| a.id.as_str() != LOCKED_ACTION)
        .collect();
    let mut bench_safe = without.clone();
    // hbstudio.bench.safe shows the make-safe key; without the make-safe action it shows nothing.
    for a in &mut bench_safe {
        a.shows_key_of = None;
    }
    assert_eq!(refused(bench_safe, defaults()), CatalogError::LockedAction);
    let variants: [fn(&mut hbs_keymap::ActionDecl); 4] = [
        |a| a.contexts = vec![SHELL],
        |a| a.contexts = vec![SETTINGS, SHELL],
        |a| a.policy = KeyPolicy::Free,
        |a| a.passes_composition = false,
    ];
    for (at, change) in variants.into_iter().enumerate() {
        let mut changed = actions();
        for a in &mut changed {
            if a.id.as_str() == LOCKED_ACTION {
                change(a);
            }
        }
        assert_eq!(
            refused(changed, defaults()),
            CatalogError::LockedAction,
            "{at}"
        );
    }
}

/// Two broken rules: the earlier rule of the table is the error, the action rules before the
/// default rules, and the defaults in the order given. Catches a check order that depends on
/// the declarations rather than on the table.
#[test]
fn the_first_rule_of_the_table_wins() {
    let mut both = actions();
    both.push(action("shell.nowhere", &[], KeyPolicy::Free, false, None));
    both.push(action(
        "shell.run.start",
        &[SHELL],
        KeyPolicy::Free,
        false,
        None,
    ));
    assert_eq!(
        refused(both, defaults()),
        CatalogError::DuplicateAction(id("shell.run.start"))
    );
    let mut bad = defaults();
    bad.push(default("f7", "shell.gone", SHELL, false));
    bad.push(default("win-a", "shell.run.start", SHELL, false));
    let mut no_safe = actions();
    no_safe.retain(|a| a.id.as_str() != LOCKED_ACTION && a.shows_key_of.is_none());
    assert_eq!(refused(no_safe, bad.clone()), CatalogError::LockedAction);
    assert!(matches!(
        refused(actions(), bad),
        CatalogError::DefaultUnknownAction { .. }
    ));
}
