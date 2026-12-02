//! The effective table's conflicts (`hbs_keymap.md` 10), the candidate check (9.5), the
//! pending keys (9.4), and the two reads that the places showing keys use (9.3, 9.6). The
//! winner of each conflict is the binding that the registration order of gpui runs: the later
//! one at the same context, the deeper context, the shorter keys after the wait.

use hbs_keymap::{
    BindingSource, Candidate, Catalog, Conflict, ConflictKind, EffectiveTable, KeyContext,
    KeyPolicy, LOCKED_KEYS, RowReason, check_candidate, continuations, effective,
};

use crate::support::{action, bind, default, hand_catalog, id, keys, layer, make_safe, unbind};

const SHELL: KeyContext = KeyContext::Shell;
const EDITOR: KeyContext = KeyContext::Editor;

/// The place of the binding of `keys`, `action` and `context` in the table.
fn place(table: &EffectiveTable, keys_text: &str, action: &str, context: KeyContext) -> usize {
    let wanted = keys(keys_text);
    match table
        .bindings()
        .iter()
        .position(|b| b.keys == wanted && b.action.as_str() == action && b.context == context)
    {
        Some(at) => at,
        None => panic!("{keys_text} {action} {context:?} is in the table"),
    }
}

fn conflict(kind: ConflictKind, first: usize, second: usize) -> Conflict {
    Conflict {
        kind,
        first,
        second,
    }
}

fn with(rows: Vec<hbs_keymap::Row>) -> EffectiveTable {
    effective(&hand_catalog(), Some(&layer(rows)))
}

/// `overridden` and `same-key` (10): the binding that runs is the last of its keys and
/// context, and each other one of them is the second of one conflict with it, `same-key` for a
/// user binding and `overridden` for a default. Three user rows on one default give three
/// conflicts, not six. Catches a winner that is not the later binding (gpui registers the
/// later one over the earlier), a kind from the wrong source, and every pair listed.
#[test]
fn the_later_binding_of_the_same_keys_runs() {
    let table = with(vec![
        bind("f1", "shell.problems.show", None),
        bind("f1", "shell.run.start", None),
        bind("f1", "shell.region.next", None),
    ]);
    let default_f1 = place(&table, "f1", "shell.palette.toggle", SHELL);
    let first = place(&table, "f1", "shell.problems.show", SHELL);
    let second = place(&table, "f1", "shell.run.start", SHELL);
    let last = place(&table, "f1", "shell.region.next", SHELL);
    assert!(default_f1 < first && first < second && second < last);
    assert_eq!(
        table.conflicts(),
        [
            conflict(ConflictKind::Overridden, last, default_f1),
            conflict(ConflictKind::SameKey, last, first),
            conflict(ConflictKind::SameKey, last, second),
        ]
        .as_slice()
    );
}

/// `shadowed` (10): the same keys in a context and in one above it; the deeper one runs, so it
/// is `first`. Two levels (`Shell` above `FindBar` above `FindQuery`) give one conflict per
/// pair. Contexts that are not above one another (siblings, the two windows) give none.
/// Catches the deeper and the upper swapped, a missed second level, and siblings taken for
/// nested contexts.
#[test]
fn the_deeper_context_runs() {
    let table = with(vec![
        bind("ctrl-alt-g", "shell.problems.show", None),
        bind("ctrl-alt-g", "editor.find.next", Some("FindBar")),
        bind("ctrl-alt-g", "editor.find.next", Some("FindQuery")),
        bind("ctrl-alt-h", "editor.find.next", Some("Editor")),
        bind("ctrl-alt-h", "editor.find.next", Some("FindBar")),
        bind("ctrl-alt-j", "shell.zoom.in", None),
    ]);
    let shell = place(&table, "ctrl-alt-g", "shell.problems.show", SHELL);
    let bar = place(
        &table,
        "ctrl-alt-g",
        "editor.find.next",
        KeyContext::FindBar,
    );
    let query = place(
        &table,
        "ctrl-alt-g",
        "editor.find.next",
        KeyContext::FindQuery,
    );
    assert_eq!(
        table.conflicts(),
        [
            conflict(ConflictKind::Shadowed, bar, shell),
            conflict(ConflictKind::Shadowed, query, shell),
            conflict(ConflictKind::Shadowed, query, bar),
        ]
        .as_slice()
    );
}

/// `prefix` (10): one binding's keys start another's in the same context or a context above
/// it; the shorter is `first`. Contexts not active together give none. A beaten binding waits
/// on nothing. Catches the two swapped, a prefix found across the two windows or between
/// siblings, and a beaten binding listed.
#[test]
fn the_shorter_keys_wait() {
    let table = with(vec![
        bind("ctrl-k", "shell.problems.show", None),
        bind("ctrl-alt-x", "shell.zoom.in", Some("Settings")),
        bind("ctrl-alt-x ctrl-alt-y", "shell.problems.show", None),
        bind("ctrl-alt-z", "editor.toggle_comment", None),
        bind("ctrl-alt-z ctrl-a", "editor.find.next", Some("FindBar")),
    ]);
    let short = place(&table, "ctrl-k", "shell.problems.show", SHELL);
    let comment = place(&table, "ctrl-k ctrl-c", "editor.toggle_comment", EDITOR);
    let open = place(&table, "ctrl-k ctrl-s", "hbstudio.keymap.open", SHELL);
    assert_eq!(
        table.conflicts(),
        [
            conflict(ConflictKind::Prefix, short, comment),
            conflict(ConflictKind::Prefix, short, open),
        ]
        .as_slice()
    );
    // The default chord beaten by a user chord of the same keys waits on nothing; the user one
    // does.
    let table = with(vec![
        bind("ctrl-k", "shell.problems.show", None),
        bind("ctrl-k ctrl-s", "shell.run.start", None),
    ]);
    let short = place(&table, "ctrl-k", "shell.problems.show", SHELL);
    let user = place(&table, "ctrl-k ctrl-s", "shell.run.start", SHELL);
    let open = place(&table, "ctrl-k ctrl-s", "hbstudio.keymap.open", SHELL);
    let comment = place(&table, "ctrl-k ctrl-c", "editor.toggle_comment", EDITOR);
    assert_eq!(
        table.conflicts(),
        [
            conflict(ConflictKind::Prefix, short, comment),
            conflict(ConflictKind::Overridden, user, open),
            conflict(ConflictKind::Prefix, short, user),
        ]
        .as_slice()
    );
}

/// The locked bindings stand last, `ctrl-shift-f12` to the make-safe action in `Shell` then
/// `Settings`, whatever the rows; no conflict names them. Catches locked bindings placed before
/// the user ones (a user binding registered later would win) and a locked binding dropped.
#[test]
fn the_locked_bindings_stand_last() {
    for table in [
        effective(&hand_catalog(), None),
        with(vec![
            bind("ctrl-alt-q", "shell.problems.show", None),
            unbind("ctrl-shift-p", "shell.palette.toggle", None),
        ]),
    ] {
        let tail: Vec<(String, &str, KeyContext, BindingSource)> = table.bindings()
            [table.bindings().len() - 2..]
            .iter()
            .map(|b| (b.keys.canonical(), b.action.as_str(), b.context, b.source))
            .collect();
        assert_eq!(
            tail,
            vec![
                (
                    LOCKED_KEYS.to_owned(),
                    "shell.safety.make_safe",
                    SHELL,
                    BindingSource::Locked
                ),
                (
                    LOCKED_KEYS.to_owned(),
                    "shell.safety.make_safe",
                    KeyContext::Settings,
                    BindingSource::Locked
                ),
            ]
        );
        let locked = table.bindings().len() - 2;
        assert!(
            table
                .conflicts()
                .iter()
                .all(|c| c.first < locked && c.second < locked)
        );
    }
}

/// The candidate check (9.5): a key that a row could not have is refused with the row's
/// reason; an accepted one lists its conflicts against the present table with the table's
/// binding first and the candidate's binding second, numbered after the table's. Catches a
/// candidate judged by other rules than a `bind` row, conflicts with the two places swapped,
/// and conflicts between bindings already in the table.
#[test]
fn a_candidate_is_judged_like_a_bind_row() {
    let catalog = hand_catalog();
    let table = with(vec![bind("ctrl-alt-p", "shell.problems.show", None)]);
    for (keys_text, action, context, reason) in [
        (
            "ctrl-alt-q",
            "shell.no_such",
            None,
            RowReason::UnknownAction,
        ),
        (
            "ctrl-alt-q",
            "shell.problems.show",
            Some(EDITOR),
            RowReason::ContextNotDeclared,
        ),
        (
            "ctrl-k ctrl-shift-f12",
            "shell.problems.show",
            None,
            RowReason::LockedKey,
        ),
        (
            "ctrl-shift-f12",
            "shell.safety.make_safe",
            None,
            RowReason::LockedKey,
        ),
        (
            "ctrl-alt-s",
            "shell.safety.make_safe",
            None,
            RowReason::NoKeyPolicy,
        ),
        ("alt-tab", "shell.problems.show", None, RowReason::SystemKey),
        (
            "ctrl-k escape",
            "shell.problems.show",
            None,
            RowReason::ComponentKey,
        ),
        ("x", "shell.problems.show", None, RowReason::FirstKey),
    ] {
        assert_eq!(
            check_candidate(&catalog, &table, &keys(keys_text), &id(action), context),
            Candidate::Refused(reason.clone()),
            "{keys_text} {action}"
        );
    }
    let end = table.bindings().len();
    let palette = place(&table, "f1", "shell.palette.toggle", SHELL);
    assert_eq!(
        check_candidate(&catalog, &table, &keys("f1"), &id("shell.run.start"), None),
        Candidate::Accepted(vec![conflict(ConflictKind::Overridden, palette, end)])
    );
    let user = place(&table, "ctrl-alt-p", "shell.problems.show", SHELL);
    assert_eq!(
        check_candidate(
            &catalog,
            &table,
            &keys("ctrl-alt-p"),
            &id("shell.run.start"),
            None
        ),
        Candidate::Accepted(vec![conflict(ConflictKind::SameKey, user, end)])
    );
    let comment = place(&table, "ctrl-k ctrl-c", "editor.toggle_comment", EDITOR);
    let open = place(&table, "ctrl-k ctrl-s", "hbstudio.keymap.open", SHELL);
    assert_eq!(
        check_candidate(
            &catalog,
            &table,
            &keys("ctrl-k"),
            &id("shell.run.start"),
            None
        ),
        Candidate::Accepted(vec![
            conflict(ConflictKind::Prefix, comment, end),
            conflict(ConflictKind::Prefix, open, end),
        ])
    );
    // No context: one candidate binding per declared context, numbered in that order.
    let zoom_shell = place(&table, "ctrl-=", "shell.zoom.in", SHELL);
    let zoom_settings = place(&table, "ctrl-=", "shell.zoom.in", KeyContext::Settings);
    assert_eq!(
        check_candidate(
            &catalog,
            &table,
            &keys("ctrl-="),
            &id("shell.zoom.in"),
            None
        ),
        Candidate::Accepted(vec![
            conflict(ConflictKind::Overridden, zoom_shell, end),
            conflict(ConflictKind::Overridden, zoom_settings, end + 1),
        ])
    );
    assert_eq!(
        check_candidate(
            &catalog,
            &table,
            &keys("ctrl-alt-w"),
            &id("shell.zoom.in"),
            None
        ),
        Candidate::Accepted(Vec::new())
    );
}

/// The pending keys (9.4): the bindings that `ctrl-k` may still complete where the given
/// contexts are active, in table order, each the one its keys would run: a beaten default is
/// left out for the user binding that beats it, and the deeper context's binding is listed
/// instead of the upper one. Nothing extends a full sequence or keys that start no binding.
/// Catches contexts not filtered, beaten bindings listed, and the upper binding of shadowed
/// keys listed.
#[test]
fn pending_keys_list_what_may_still_run() {
    let base = effective(&hand_catalog(), None);
    let named = |list: Vec<hbs_keymap::Binding>| -> Vec<(String, String, KeyContext)> {
        list.into_iter()
            .map(|b| (b.keys.canonical(), b.action.as_str().to_owned(), b.context))
            .collect()
    };
    assert_eq!(
        named(continuations(&base, &keys("ctrl-k"), &[SHELL])),
        vec![("ctrl-k ctrl-s".into(), "hbstudio.keymap.open".into(), SHELL)]
    );
    assert_eq!(
        named(continuations(&base, &keys("ctrl-k"), &[SHELL, EDITOR])),
        vec![
            (
                "ctrl-k ctrl-c".into(),
                "editor.toggle_comment".into(),
                EDITOR
            ),
            ("ctrl-k ctrl-s".into(), "hbstudio.keymap.open".into(), SHELL),
        ]
    );
    assert!(continuations(&base, &keys("ctrl-k"), &[KeyContext::Settings]).is_empty());
    assert!(continuations(&base, &keys("ctrl-k ctrl-s"), &[SHELL]).is_empty());
    assert!(continuations(&base, &keys("ctrl-j"), &[SHELL, EDITOR]).is_empty());

    let table = with(vec![
        bind("ctrl-k ctrl-s", "shell.problems.show", None),
        bind("ctrl-k ctrl-c", "shell.run.start", None),
    ]);
    assert_eq!(
        named(continuations(&table, &keys("ctrl-k"), &[SHELL])),
        vec![
            ("ctrl-k ctrl-s".into(), "shell.problems.show".into(), SHELL),
            ("ctrl-k ctrl-c".into(), "shell.run.start".into(), SHELL),
        ]
    );
    assert_eq!(
        named(continuations(&table, &keys("ctrl-k"), &[SHELL, EDITOR])),
        vec![
            (
                "ctrl-k ctrl-c".into(),
                "editor.toggle_comment".into(),
                EDITOR
            ),
            ("ctrl-k ctrl-s".into(), "shell.problems.show".into(), SHELL),
        ]
    );
}

/// A catalog where a palette command shows an editor action's key (9.3): the command acts in
/// `Shell`, the editor action in `Editor`.
fn showing_catalog() -> Catalog {
    let actions = vec![
        make_safe(),
        action(
            "hbstudio.bench.safe",
            &[SHELL],
            KeyPolicy::NoKey,
            false,
            Some("shell.safety.make_safe"),
        ),
        action(
            "hbstudio.editor.undo",
            &[SHELL],
            KeyPolicy::Free,
            false,
            Some("editor.undo"),
        ),
        action("editor.undo", &[EDITOR], KeyPolicy::Free, false, None),
        action(
            "shell.palette.toggle",
            &[SHELL],
            KeyPolicy::Free,
            false,
            None,
        ),
        action(
            "shell.problems.show",
            &[SHELL],
            KeyPolicy::Free,
            false,
            None,
        ),
        action("shell.tab.save", &[SHELL], KeyPolicy::Free, true, None),
        action(
            "hbstudio.help.about",
            &[SHELL],
            KeyPolicy::Free,
            false,
            None,
        ),
    ];
    let defaults = vec![
        default("ctrl-z", "editor.undo", EDITOR, false),
        default("ctrl-shift-p", "shell.palette.toggle", SHELL, false),
        default("f1", "shell.palette.toggle", SHELL, false),
        default("ctrl-s", "shell.tab.save", SHELL, false),
    ];
    match Catalog::new(actions, defaults) {
        Ok(catalog) => catalog,
        Err(error) => panic!("{error:?}"),
    }
}

/// The shown key (9.3): the first default in table order, the first user binding in file order
/// over any default, never a beaten binding, the key of `shows_key_of` when the action has none
/// (the locked key for the bench's make-safe command, the editor action's key in `Editor` for
/// the palette's editor command), and nothing for an action without keys. Catches a beaten
/// default still shown after its key went to another action, a default shown over a user key,
/// and a borrowed key looked up only in the asking context.
#[test]
fn the_shown_key_is_the_one_that_runs() {
    let catalog = showing_catalog();
    let shown = |table: &EffectiveTable, action: &str, context: KeyContext| {
        table
            .shown_key(&catalog, &id(action), context)
            .map(|k| k.canonical())
    };
    let base = effective(&catalog, None);
    assert_eq!(
        shown(&base, "shell.palette.toggle", SHELL).as_deref(),
        Some("ctrl-shift-p")
    );
    assert_eq!(
        shown(&base, "hbstudio.bench.safe", SHELL).as_deref(),
        Some(LOCKED_KEYS)
    );
    assert_eq!(
        shown(&base, "shell.safety.make_safe", KeyContext::Settings).as_deref(),
        Some(LOCKED_KEYS)
    );
    assert_eq!(
        shown(&base, "hbstudio.editor.undo", SHELL).as_deref(),
        Some("ctrl-z")
    );
    assert_eq!(shown(&base, "hbstudio.help.about", SHELL), None);
    assert_eq!(
        shown(&base, "shell.palette.toggle", KeyContext::Settings),
        None
    );

    let user = layer(vec![
        bind("ctrl-shift-p", "shell.problems.show", None),
        bind("ctrl-alt-p", "shell.palette.toggle", None),
        bind("ctrl-alt-o", "shell.palette.toggle", None),
        bind("ctrl-alt-u", "hbstudio.editor.undo", None),
    ]);
    let table = effective(&catalog, Some(&user));
    assert_eq!(
        shown(&table, "shell.problems.show", SHELL).as_deref(),
        Some("ctrl-shift-p")
    );
    assert_eq!(
        shown(&table, "shell.palette.toggle", SHELL).as_deref(),
        Some("ctrl-alt-p")
    );
    assert_eq!(
        shown(&table, "hbstudio.editor.undo", SHELL).as_deref(),
        Some("ctrl-alt-u")
    );
    let only_default = effective(
        &catalog,
        Some(&layer(vec![bind(
            "ctrl-shift-p",
            "shell.problems.show",
            None,
        )])),
    );
    assert_eq!(
        shown(&only_default, "shell.palette.toggle", SHELL).as_deref(),
        Some("f1"),
        "the beaten default is not shown"
    );
}

/// The bindings that run during composition (9.6): the one-keystroke bindings of the actions
/// that pass composition, the locked ones included; a save moved to another key goes with it,
/// a chord does not pass, and a default whose key another action took is not listed. Catches a
/// list made from key texts instead of actions, a chord let through, and a beaten binding.
#[test]
fn composition_passes_one_key_of_the_passing_actions() {
    let catalog = showing_catalog();
    let listed = |table: &EffectiveTable| -> Vec<(String, String, KeyContext)> {
        table
            .composition_bindings(&catalog)
            .into_iter()
            .map(|b| (b.keys.canonical(), b.action.as_str().to_owned(), b.context))
            .collect()
    };
    let locked = |context: KeyContext| {
        (
            LOCKED_KEYS.to_owned(),
            "shell.safety.make_safe".to_owned(),
            context,
        )
    };
    assert_eq!(
        listed(&effective(&catalog, None)),
        vec![
            ("ctrl-s".into(), "shell.tab.save".into(), SHELL),
            locked(SHELL),
            locked(KeyContext::Settings),
        ]
    );
    let moved = layer(vec![
        unbind("ctrl-s", "shell.tab.save", None),
        bind("ctrl-alt-s", "shell.tab.save", None),
        bind("ctrl-k ctrl-w", "shell.tab.save", None),
    ]);
    assert_eq!(
        listed(&effective(&catalog, Some(&moved))),
        vec![
            ("ctrl-alt-s".into(), "shell.tab.save".into(), SHELL),
            locked(SHELL),
            locked(KeyContext::Settings),
        ]
    );
    let taken = layer(vec![bind("ctrl-s", "shell.problems.show", None)]);
    assert_eq!(
        listed(&effective(&catalog, Some(&taken))),
        vec![locked(SHELL), locked(KeyContext::Settings)]
    );
}
