//! The judgment of rows (`hbs_keymap.md` 8.1): each reason alone, the order between reasons
//! when a row has two problems, and what an applied row does to the table. The rows are built
//! as values over the hand catalog of `catalog.lines`.

use hbs_keymap::{BindingSource, KeyContext, KeyError, RowKind, RowOutcome, RowReason, effective};

use crate::support::{bind, hand_catalog, layer, named, other_field, row, unbind, unknown};

/// The outcome of one row alone over the hand catalog.
fn outcome(row: hbs_keymap::Row) -> RowOutcome {
    let table = effective(&hand_catalog(), Some(&layer(vec![row])));
    assert_eq!(table.rows().len(), 1);
    table.rows()[0].clone()
}

fn reason(row: hbs_keymap::Row) -> RowReason {
    match outcome(row) {
        RowOutcome::NotApplied { reason, .. } | RowOutcome::NoEffect { reason, .. } => reason,
        RowOutcome::Applied(at) => panic!("{at:?} is applied"),
    }
}

fn applied(row: hbs_keymap::Row) -> bool {
    matches!(outcome(row), RowOutcome::Applied(_))
}

/// Steps 1 to 6 each alone, and in their order: an unknown field before a missing key, a
/// missing key before a missing action, a missing field before a field of the wrong kind,
/// `key` before `action` before `context` for the kind, the key text before the action, the
/// action before the context. Catches a step left out and two steps swapped.
#[test]
fn the_first_steps_in_their_order() {
    let mut with_unknown = row(RowKind::Bind, 0, None, None, None);
    with_unknown.unknown.push(unknown("when", "\"editor\""));
    with_unknown.unknown.push(unknown("also", "1"));
    assert_eq!(
        reason(with_unknown),
        RowReason::UnknownField {
            field: "when".into()
        }
    );
    assert_eq!(
        reason(row(RowKind::Bind, 0, None, None, None)),
        RowReason::KeyMissing
    );
    assert_eq!(
        reason(row(RowKind::Unbind, 0, Some("ctrl-alt-q"), None, None)),
        RowReason::ActionMissing
    );
    let mut wrong = row(RowKind::Bind, 0, None, Some("shell.problems.show"), None);
    wrong.key = Some(other_field("5"));
    wrong.context = Some(other_field("7"));
    assert_eq!(reason(wrong), RowReason::ValueType { field: "key" });
    let mut wrong = bind("ctrl-alt-q", "shell.problems.show", None);
    wrong.action = Some(other_field("true"));
    wrong.context = Some(other_field("7"));
    assert_eq!(reason(wrong), RowReason::ValueType { field: "action" });
    let mut wrong = bind("not a key at all", "shell.no_such", None);
    wrong.context = Some(other_field("[]"));
    assert_eq!(reason(wrong), RowReason::ValueType { field: "context" });
    assert_eq!(
        reason(bind(
            "ctrl-k ctrl-r ctrl-s",
            "shell.no_such",
            Some("Nowhere")
        )),
        RowReason::Key(KeyError::TooLong { count: 3 })
    );
    assert_eq!(
        reason(bind("ctrl-alt-q", "shell.no_such", Some("Nowhere"))),
        RowReason::UnknownAction
    );
    assert_eq!(
        reason(bind("ctrl-alt-q", "shell.problems.show", Some("Nowhere"))),
        RowReason::UnknownContext
    );
    assert_eq!(
        reason(bind("ctrl-alt-q", "shell.problems.show", Some("shell"))),
        RowReason::UnknownContext,
        "context names count letter case"
    );
    assert_eq!(
        reason(unbind("ctrl-alt-q", "shell.problems.show", Some("Editor"))),
        RowReason::ContextNotDeclared
    );
}

/// Step 7 comes after the action and the context (a row with the locked key and an unknown
/// action is an unknown action) and before every later step: the locked key with a `no-key`
/// action, a system key, a component key, a first key without ctrl or alt, a fixed default, or
/// no default is `locked-key`. Catches a locked check placed after another refusal, which would
/// give a weaker reason, or before the action, which the order of 8.1 does not say.
#[test]
fn the_locked_key_comes_after_the_context_and_before_the_rest() {
    assert_eq!(
        reason(bind("ctrl-shift-f12", "shell.no_such", None)),
        RowReason::UnknownAction
    );
    assert_eq!(
        reason(bind(
            "ctrl-shift-f12",
            "shell.problems.show",
            Some("Settings")
        )),
        RowReason::ContextNotDeclared
    );
    for row in [
        bind("ctrl-shift-f12", "shell.safety.make_safe", None),
        bind("ctrl-shift-f12", "hbstudio.bench.keep", None),
        bind("alt-f4 ctrl-shift-f12", "shell.problems.show", None),
        bind("ctrl-shift-f12 enter", "shell.problems.show", None),
        bind("a ctrl-shift-f12", "shell.problems.show", None),
        unbind("ctrl-shift-f12", "review.cancel_confirmation", None),
        unbind("ctrl-shift-f12", "shell.zoom.in", Some("Settings")),
        unbind("ctrl-shift-f12", "editor.find.next", Some("FindQuery")),
    ] {
        assert_eq!(reason(row.clone()), RowReason::LockedKey, "{row:?}");
    }
}

/// Steps 8 and 10 for `bind` rows, in their order: `no-key` before a system key; a system key
/// at any place before a component key at any place; a component key before the first-key
/// rule. Catches a check of the first place only, and the three swapped.
#[test]
fn the_bind_steps_in_their_order() {
    assert_eq!(
        reason(bind("alt-f4", "hbstudio.bench.keep", None)),
        RowReason::NoKeyPolicy
    );
    assert_eq!(
        reason(bind(
            "ctrl-alt-s",
            "shell.safety.make_safe",
            Some("Settings")
        )),
        RowReason::NoKeyPolicy,
        "no second key for the make-safe action"
    );
    assert_eq!(
        reason(bind("ctrl-alt-s", "hbstudio.bench.safe", None)),
        RowReason::NoKeyPolicy
    );
    assert_eq!(
        reason(bind("enter alt-f4", "shell.problems.show", None)),
        RowReason::SystemKey
    );
    for key in [
        "alt-f4",
        "alt-tab",
        "shift-alt-tab",
        "alt-escape",
        "ctrl-escape",
        "ctrl-shift-escape",
        "alt-space",
        "ctrl-alt-delete",
        "ctrl-k alt-space",
    ] {
        assert_eq!(
            reason(bind(key, "shell.problems.show", None)),
            RowReason::SystemKey,
            "{key}"
        );
    }
    assert_eq!(
        reason(bind("a enter", "shell.problems.show", None)),
        RowReason::ComponentKey
    );
    for key in [
        "enter",
        "escape",
        "tab",
        "shift-tab",
        "backspace",
        "delete",
        "up",
        "down",
        "left",
        "right",
        "ctrl-k shift-tab",
        "ctrl-k up",
    ] {
        assert_eq!(
            reason(bind(key, "shell.problems.show", None)),
            RowReason::ComponentKey,
            "{key}"
        );
    }
    for key in [
        "a", "shift-a", "k ctrl-s", "space", "-", "shift-`", "insert",
    ] {
        assert_eq!(
            reason(bind(key, "shell.problems.show", None)),
            RowReason::FirstKey,
            "{key}"
        );
    }
}

/// Rows that pass: a second key may be a letter, the first key holds ctrl or alt or is a
/// function key (with shift too), a modified component key is no component key, and a
/// `confirmation-follows` action takes a key. Catches rules that refuse more than 8.1 says.
#[test]
fn the_rules_take_what_they_allow() {
    for (key, action) in [
        ("ctrl-k s", "shell.problems.show"),
        ("alt-x", "shell.problems.show"),
        ("f8", "shell.problems.show"),
        ("shift-f7", "shell.problems.show"),
        ("ctrl-enter", "shell.problems.show"),
        ("alt-up", "shell.problems.show"),
        ("ctrl-tab", "shell.problems.show"),
        ("ctrl-alt-r", "shell.run.start"),
        ("ctrl-shift-f11", "shell.problems.show"),
        ("ctrl-shift-alt-f12", "shell.problems.show"),
    ] {
        assert!(applied(bind(key, action, None)), "{key}");
    }
}

/// Steps 9 and 11 for `unbind` rows: a row that matches a fixed default is `fixed-key`, one that
/// matches none has no effect (`no-default`), with or without a context; a matching row removes
/// its default in its context only, or in every context without one; two rows removing the
/// same default are both applied. Catches an unbind that removes a fixed binding, one that
/// removes across contexts when it names one, and one judged against what earlier rows left.
#[test]
fn unbind_rows_remove_defaults() {
    assert_eq!(
        reason(unbind(
            "escape",
            "review.cancel_confirmation",
            Some("Review")
        )),
        RowReason::FixedKey
    );
    assert!(matches!(
        outcome(unbind("ctrl-alt-r", "shell.problems.show", None)),
        RowOutcome::NoEffect {
            reason: RowReason::NoDefaultToRemove,
            ..
        }
    ));
    assert!(matches!(
        outcome(unbind("f1", "shell.problems.show", None)),
        RowOutcome::NoEffect { .. }
    ));
    assert!(matches!(
        outcome(unbind("f3", "editor.find.next", Some("FindQuery"))),
        RowOutcome::NoEffect { .. }
    ));

    let catalog = hand_catalog();
    let zoom = |table: &hbs_keymap::EffectiveTable| -> Vec<KeyContext> {
        table
            .bindings()
            .iter()
            .filter(|b| b.action.as_str() == "shell.zoom.in")
            .map(|b| b.context)
            .collect()
    };
    let one = effective(
        &catalog,
        Some(&layer(vec![unbind(
            "Ctrl-=",
            "shell.zoom.in",
            Some("Settings"),
        )])),
    );
    assert!(matches!(one.rows()[0], RowOutcome::Applied(_)));
    assert_eq!(zoom(&one), vec![KeyContext::Shell]);
    let all = effective(
        &catalog,
        Some(&layer(vec![unbind("ctrl-=", "shell.zoom.in", None)])),
    );
    assert!(zoom(&all).is_empty());
    let twice = effective(
        &catalog,
        Some(&layer(vec![
            unbind("ctrl-shift-m", "shell.problems.show", None),
            unbind("ctrl-shift-m", "shell.problems.show", Some("Shell")),
        ])),
    );
    assert!(
        twice
            .rows()
            .iter()
            .all(|outcome| matches!(outcome, RowOutcome::Applied(_)))
    );
    assert_eq!(
        twice.bindings().len(),
        effective(&catalog, None).bindings().len() - 1
    );
}

/// A `bind` row without a context adds one binding per context its action declares, in the
/// declared order, as user bindings after the defaults and before the locked ones; with a
/// context, one. The outcome names the row's kind and index. Catches bindings in one context
/// only, in another order, and user bindings placed after the locked ones.
#[test]
fn bind_rows_add_user_bindings() {
    let catalog = hand_catalog();
    let table = effective(
        &catalog,
        Some(&layer(vec![
            unbind("ctrl-shift-m", "shell.problems.show", None),
            bind("ctrl-alt-n", "editor.find.next", None),
            bind("alt-n", "editor.find.next", Some("FindBar")),
        ])),
    );
    let users: Vec<(String, KeyContext)> = table
        .bindings()
        .iter()
        .filter(|b| b.source == BindingSource::User)
        .map(|b| (b.keys.canonical(), b.context))
        .collect();
    assert_eq!(
        users,
        vec![
            ("ctrl-alt-n".into(), KeyContext::Editor),
            ("ctrl-alt-n".into(), KeyContext::FindBar),
            ("ctrl-alt-n".into(), KeyContext::FindQuery),
            ("alt-n".into(), KeyContext::FindBar),
        ]
    );
    let sources: Vec<BindingSource> = table.bindings().iter().map(|b| b.source).collect();
    let first_user = sources.iter().position(|s| *s == BindingSource::User);
    let last_default = sources.iter().rposition(|s| *s == BindingSource::Default);
    let first_locked = sources.iter().position(|s| *s == BindingSource::Locked);
    assert!(last_default < first_user && first_user < first_locked);
    let refs: Vec<(RowKind, usize)> = table
        .rows()
        .iter()
        .map(|outcome| match outcome {
            RowOutcome::Applied(at) => (at.kind, at.index),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        refs,
        vec![(RowKind::Unbind, 0), (RowKind::Bind, 0), (RowKind::Bind, 1)]
    );
    assert!(
        table
            .bindings()
            .iter()
            .map(named)
            .all(|n| n.0 != "ctrl-shift-m")
    );
}
