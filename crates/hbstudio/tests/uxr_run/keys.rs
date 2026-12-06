//! ACC-7.31 and ACC-7.38, the keys: the catalog's start actions and the bindings of
//! `hbs_keymap.md` 12.5 against the contract's own rows and the reference's 28.3.
use hbs_keymap::{ActionId, KeyContext, KeyPolicy, KeySequence};
use std::collections::BTreeSet;

const KEYMAP_CONTRACT: &str = include_str!("../../../../docs/interfaces/hbs_keymap.md");
const REFERENCE: &str = include_str!("../../../../docs/spec/zed-reference.md");

/// The rows of the table under the heading line that starts with `heading`, up to the next
/// heading, as cells without their backticks.
fn table(document: &str, heading: &str) -> Vec<Vec<String>> {
    document
        .lines()
        .skip_while(|line| !line.starts_with(heading))
        .skip(1)
        .take_while(|line| !line.starts_with("### "))
        .filter(|line| line.starts_with("| ") && !line.starts_with("|---"))
        .map(|line| {
            line.trim_matches('|')
                .split(" | ")
                .map(|cell| cell.trim().to_owned())
                .collect()
        })
        .collect()
}

/// The text between the first pair of backticks of `cell`.
fn quoted(cell: &str) -> Option<&str> {
    let start = cell.find('`')? + 1;
    let end = start + cell[start..].find('`')?;
    Some(&cell[start..end])
}

/// ACC-7.31: the six start actions of the catalog are `confirmation-follows` (F5's action, the
/// start, the run without debugging, the two of the cursor, the rerun of failures) and
/// `디버그: 계속` stays `free`; no default binding uses the locked keystroke at any place; `f5` is
/// the binding of F5's action and Continue has no key of its own, but shows F5, as the start
/// does. Catches a start given a free policy, a new binding on `ctrl-shift-f12`, and Continue
/// kept on `f5` (it would start nothing and stop being the start's key).
#[test]
fn the_start_actions_follow_a_confirmation_and_no_binding_uses_the_locked_key() {
    let keys = hbstudio::key_catalog().unwrap();
    let catalog = &keys.catalog;
    for id in [
        "hbstudio.debug.start_or_continue",
        "hbstudio.debug.start",
        "hbstudio.run.start_without_debugging",
        "hbstudio.run.test_at_cursor",
        "hbstudio.debug.test_at_cursor",
        "hbstudio.run.rerun_failed",
    ] {
        let decl = catalog.action(id).unwrap_or_else(|| panic!("{id}"));
        assert_eq!(decl.policy, KeyPolicy::ConfirmationFollows, "{id}");
    }
    let continue_ = catalog.action("shell.debug.continue").unwrap();
    assert_eq!(continue_.policy, KeyPolicy::Free);
    for binding in catalog.defaults() {
        assert!(
            !binding
                .keys
                .canonical()
                .split(' ')
                .any(|stroke| stroke == hbs_keymap::LOCKED_KEYS),
            "{binding:?}"
        );
    }
    let f5: Vec<&str> = catalog
        .defaults()
        .iter()
        .filter(|b| b.keys.canonical() == "f5")
        .map(|b| b.action.as_str())
        .collect();
    assert_eq!(f5, [hbs_shell::DEBUG_START_OR_CONTINUE]);
    let table = hbs_keymap::effective(catalog, None);
    let shown = |id: &str| {
        table
            .shown_key(catalog, &ActionId::new(id).unwrap(), KeyContext::Shell)
            .map(|keys| keys.canonical())
    };
    assert_eq!(shown("hbstudio.debug.start").as_deref(), Some("f5"));
    assert_eq!(shown("shell.debug.continue").as_deref(), Some("f5"));
    assert_eq!(
        shown("hbstudio.run.start_without_debugging").as_deref(),
        Some("ctrl-f5")
    );
}

/// ACC-7.38: the catalog holds every binding of 12.5's table as the contract writes it (key,
/// action id, context `Shell`, policy), no two defaults share a context and a key, and every row
/// whose basis is the reference's 28.3 names a Zed action that 28.3 binds to that very key.
/// Catches a binding of 12.5 left out or moved to another action, a policy that is not the
/// row's, and a key said to be Zed's that the reference does not hold.
#[test]
fn the_bindings_of_12_5_are_the_contracts_and_the_references() {
    let keys = hbstudio::key_catalog().unwrap();
    let catalog = &keys.catalog;
    let rows: Vec<Vec<String>> = table(KEYMAP_CONTRACT, "### 12.5")
        .into_iter()
        .filter(|row| row.len() == 5 && row[0] != "키")
        .collect();
    assert_eq!(rows.len(), 24, "{rows:?}");
    let reference = table(REFERENCE, "### 28.3");
    for row in &rows {
        let (key, action, context, policy, basis) = (
            quoted(&row[0]).unwrap(),
            quoted(&row[1]).unwrap(),
            quoted(&row[2]).unwrap(),
            row[3].as_str(),
            row[4].as_str(),
        );
        let canonical = KeySequence::parse(key).unwrap().canonical();
        assert!(
            catalog
                .defaults()
                .iter()
                .any(|b| b.keys.canonical() == canonical
                    && b.action.as_str() == action
                    && b.context.name() == context),
            "{key} → {action}"
        );
        let decl = catalog.action(action).unwrap_or_else(|| panic!("{action}"));
        let want = match policy {
            "확인이 뒤따름" => KeyPolicy::ConfirmationFollows,
            "자유" => KeyPolicy::Free,
            other => panic!("{other}"),
        };
        assert_eq!(decl.policy, want, "{action}");
        if basis.contains("28.3절") {
            let zed = quoted(basis.split("28.3절").nth(1).unwrap_or_default())
                .unwrap_or_else(|| panic!("{basis}"));
            assert!(
                reference.iter().any(|line| line.len() >= 3
                    && line[1].starts_with(&format!("`{zed}`"))
                    && line[2].split(", ").any(|k| k == format!("`{key}`"))),
                "{zed} {key} is no row of 28.3"
            );
        }
    }
    let mut seen = BTreeSet::new();
    for binding in catalog.defaults() {
        assert!(
            seen.insert((binding.context.name(), binding.keys.canonical())),
            "{binding:?} twice"
        );
    }
}
