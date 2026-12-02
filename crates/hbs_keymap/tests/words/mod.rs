//! The fixed words of the contract (`hbs_keymap.md` 3 to 10), each table written by hand from
//! the description document, and the constructors that are real from KEY-C on.

use hbs_keymap::{
    ActionId, BindingSource, COMPONENT_KEYS, ConflictKind, KEY_NAMES, KEY_SEQUENCE_MAX, KeyContext,
    KeyError, KeyPolicy, KeySequence, KeymapFileError, Keystroke, LOCKED_ACTION, LOCKED_CONTEXTS,
    LOCKED_KEYS, Modifiers, RowKind, RowReason, SYSTEM_KEYS,
};

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    shift: false,
    alt: false,
};
const NONE: Modifiers = Modifiers {
    ctrl: false,
    shift: false,
    alt: false,
};

/// Splits a canonical keystroke by hand: the modifiers it names in the order ctrl, shift, alt,
/// and the key. `None` when the order or a word is not canonical.
fn split_canonical(stroke: &str) -> Option<(Modifiers, &str)> {
    let mut rest = stroke;
    let mut take = |word: &str| match rest.strip_prefix(word) {
        Some(after) if !after.is_empty() => {
            rest = after;
            true
        }
        _ => false,
    };
    let ctrl = take("ctrl-");
    let shift = take("shift-");
    let alt = take("alt-");
    let modifiers = Modifiers { ctrl, shift, alt };
    KEY_NAMES.contains(&rest).then_some((modifiers, rest))
}

/// The contexts by name and their ancestors (4). Catches a renamed context, a context added
/// without a row here, and a changed nesting (the prefix and shadow conflicts rest on it).
#[test]
fn the_contexts_have_their_names_and_ancestors() {
    use KeyContext as C;
    let table: [(C, &str, &[C]); 9] = [
        (C::Shell, "Shell", &[]),
        (C::Settings, "Settings", &[]),
        (C::Review, "Review", &[C::Shell]),
        (C::Conversation, "Conversation", &[C::Shell]),
        (C::Editor, "Editor", &[C::Shell]),
        (C::EditorMenu, "EditorMenu", &[C::Editor, C::Shell]),
        (C::FindBar, "FindBar", &[C::Shell]),
        (C::FindQuery, "FindQuery", &[C::FindBar, C::Shell]),
        (
            C::FindReplacement,
            "FindReplacement",
            &[C::FindBar, C::Shell],
        ),
    ];
    assert_eq!(
        KeyContext::ALL.to_vec(),
        table.iter().map(|(c, _, _)| *c).collect::<Vec<_>>()
    );
    for (context, name, ancestors) in table {
        assert_eq!(context.name(), name);
        assert_eq!(KeyContext::from_name(name), Some(context));
        assert_eq!(context.ancestors(), ancestors, "{name}");
    }
    // The names are the file's words as written: no other case, no gpui context.
    for word in ["shell", "SHELL", "HbsSettings", "Workspace", ""] {
        assert_eq!(KeyContext::from_name(word), None, "{word}");
    }
}

/// The spellings of the policies, the sources, the conflicts and the row kinds (5.2, 9.2, 10,
/// 7.2). Catches a changed spelling, which would break every hand-written fixture.
#[test]
fn the_kinds_have_their_fixed_spellings() {
    let policies = [
        (KeyPolicy::Free, "free"),
        (KeyPolicy::ConfirmationFollows, "confirmation-follows"),
        (KeyPolicy::NoKey, "no-key"),
    ];
    assert_eq!(KeyPolicy::ALL.len(), policies.len());
    for (policy, spelled) in policies {
        assert_eq!(policy.as_str(), spelled);
        assert_eq!(KeyPolicy::from_spelling(spelled), Some(policy));
    }
    let sources = [
        (BindingSource::Default, "default"),
        (BindingSource::User, "user"),
        (BindingSource::Locked, "locked"),
        (BindingSource::Fixed, "fixed"),
    ];
    assert_eq!(BindingSource::ALL.len(), sources.len());
    for (source, spelled) in sources {
        assert_eq!(source.as_str(), spelled);
        assert_eq!(BindingSource::from_spelling(spelled), Some(source));
    }
    for (kind, spelled) in [
        (ConflictKind::Overridden, "overridden"),
        (ConflictKind::SameKey, "same-key"),
        (ConflictKind::Prefix, "prefix"),
        (ConflictKind::Shadowed, "shadowed"),
    ] {
        assert_eq!(kind.as_str(), spelled);
    }
    for (kind, spelled) in [(RowKind::Bind, "bind"), (RowKind::Unbind, "unbind")] {
        assert_eq!(kind.as_str(), spelled);
        assert_eq!(RowKind::from_spelling(spelled), Some(kind));
    }
    assert_eq!(KeyPolicy::from_spelling("Free"), None);
    assert_eq!(BindingSource::from_spelling("기본"), None);
    assert_eq!(RowKind::from_spelling("binds"), None);
}

/// The spellings of the errors and of the row reasons (3.3, 7.4, 8.2). Catches a changed
/// spelling and two kinds that share one.
#[test]
fn the_errors_and_reasons_have_their_fixed_spellings() {
    let key_errors = [
        (KeyError::Empty, "empty"),
        (KeyError::EmptyStroke { index: 1 }, "empty-stroke"),
        (KeyError::TooLong { count: 3 }, "too-long"),
        (
            KeyError::UnknownModifier { word: "win".into() },
            "unknown-modifier",
        ),
        (
            KeyError::RepeatedModifier {
                word: "ctrl".into(),
            },
            "repeated-modifier",
        ),
        (
            KeyError::UnknownKey {
                word: "hyper".into(),
            },
            "unknown-key",
        ),
        (KeyError::UppercaseKey { word: "A".into() }, "uppercase-key"),
        (KeyError::ModifierOnly { index: 0 }, "modifier-only"),
        (KeyError::NotInThisStage, "not-in-this-stage"),
    ];
    let file_errors = [
        (KeymapFileError::VersionMissing, "version-missing"),
        (
            KeymapFileError::VersionUnknown {
                raw: "2".into(),
                range: hbs_text::ByteRange { start: 10, end: 11 },
            },
            "version-unknown",
        ),
        (
            KeymapFileError::NotRows {
                kind: RowKind::Bind,
                raw: "\"x\"".into(),
                range: hbs_text::ByteRange { start: 0, end: 3 },
            },
            "not-rows",
        ),
        (
            KeymapFileError::TooManyRows {
                count: 2049,
                limit: 2048,
            },
            "too-many-rows",
        ),
        (KeymapFileError::NotInThisStage, "not-in-this-stage"),
    ];
    let reasons = [
        (
            RowReason::UnknownField {
                field: "when".into(),
            },
            "unknown-field",
        ),
        (RowReason::KeyMissing, "key-missing"),
        (RowReason::ActionMissing, "action-missing"),
        (RowReason::ValueType { field: "key" }, "value-type"),
        (
            RowReason::Key(KeyError::TooLong { count: 3 }),
            "key:too-long",
        ),
        (RowReason::UnknownAction, "unknown-action"),
        (RowReason::UnknownContext, "unknown-context"),
        (RowReason::ContextNotDeclared, "context-not-declared"),
        (RowReason::LockedKey, "locked-key"),
        (RowReason::NoKeyPolicy, "no-key"),
        (RowReason::FixedKey, "fixed-key"),
        (RowReason::SystemKey, "system-key"),
        (RowReason::ComponentKey, "component-key"),
        (RowReason::FirstKey, "first-key"),
        (RowReason::NoDefaultToRemove, "no-default"),
    ];
    let mut seen = std::collections::BTreeSet::new();
    for (error, spelled) in &key_errors {
        assert_eq!(error.as_str(), *spelled);
        assert!(seen.insert(format!("key {spelled}")), "{spelled}");
    }
    for (error, spelled) in &file_errors {
        assert_eq!(error.as_str(), *spelled);
        assert!(seen.insert(format!("file {spelled}")), "{spelled}");
    }
    for (reason, spelled) in &reasons {
        assert_eq!(reason.spelling(), *spelled);
        assert!(seen.insert(format!("row {spelled}")), "{spelled}");
    }
}

/// The key names (3.2): 87 names, each once, lowercase and without white space or `+`. Catches
/// a name added or dropped without the contract, an uppercase name (gpui reads `A` as shift and
/// `a`), and a duplicate.
#[test]
fn the_key_names_are_the_closed_list() {
    assert_eq!(KEY_NAMES.len(), 87);
    let unique: std::collections::BTreeSet<&str> = KEY_NAMES.iter().copied().collect();
    assert_eq!(unique.len(), KEY_NAMES.len());
    for name in KEY_NAMES {
        assert!(!name.is_empty());
        assert_eq!(name, name.to_ascii_lowercase(), "{name}");
        assert!(!name.contains([' ', '+']), "{name}");
    }
    for function in 1..=24 {
        assert!(KEY_NAMES.contains(&format!("f{function}").as_str()));
    }
    for absent in ["f25", "win", "fn", "control", "esc", "return", "pgup"] {
        assert!(!KEY_NAMES.contains(&absent), "{absent}");
    }
    assert_eq!(KEY_SEQUENCE_MAX, 2);
}

/// The component and system keys are canonical keystrokes (8): their words in the order ctrl,
/// shift, alt and a key name. Catches a non-canonical entry, which no canonical comparison
/// would ever meet, so the rule would silently not hold.
#[test]
fn the_component_and_system_keys_are_canonical() {
    for stroke in COMPONENT_KEYS.iter().chain(SYSTEM_KEYS.iter()) {
        let Some((modifiers, key)) = split_canonical(stroke) else {
            panic!("{stroke} is not canonical");
        };
        let Some(built) = Keystroke::new(modifiers, key) else {
            panic!("{stroke}: no keystroke");
        };
        assert_eq!(built.to_string(), *stroke);
    }
    // Shift-tab is the Tab cycle backwards; the system list holds Ctrl+Alt+Delete.
    assert!(COMPONENT_KEYS.contains(&"shift-tab"));
    assert!(SYSTEM_KEYS.contains(&"ctrl-alt-delete"));
}

/// The locked binding (6): its keys, action and contexts are the words of the contract and
/// ADR 0065. Catches a changed key or a context dropped from the locked binding.
#[test]
fn the_locked_binding_is_ctrl_shift_f12_in_both_windows() {
    assert_eq!(LOCKED_KEYS, "ctrl-shift-f12");
    assert_eq!(LOCKED_ACTION, "shell.safety.make_safe");
    assert_eq!(LOCKED_CONTEXTS, [KeyContext::Shell, KeyContext::Settings]);
    assert_eq!(
        split_canonical(LOCKED_KEYS).map(|(m, k)| (m.ctrl, m.shift, m.alt, k)),
        Some((true, true, false, "f12"))
    );
    assert!(ActionId::new(LOCKED_ACTION).is_some());
}

/// The real constructors (3.1): a keystroke from a key name, the canonical spelling with the
/// modifiers in the order ctrl, shift, alt, a sequence of one or two keystrokes, and `extends`.
/// Catches a spelling in another order (`alt-shift-up` would differ from the default tables'
/// `shift-alt-up`), a third keystroke taken, and a prefix test that also takes equal sequences.
#[test]
fn keystrokes_and_sequences_spell_canonically() {
    let all = Modifiers {
        ctrl: true,
        shift: true,
        alt: true,
    };
    let Some(up) = Keystroke::new(all, "up") else {
        panic!("up is a key");
    };
    assert_eq!(up.to_string(), "ctrl-shift-alt-up");
    assert_eq!(Keystroke::new(NONE, "Up"), None);
    assert_eq!(Keystroke::new(NONE, "hyper"), None);
    let Some(minus) = Keystroke::new(CTRL, "-") else {
        panic!("- is a key");
    };
    assert_eq!(minus.to_string(), "ctrl--");
    let Some(f12) = Keystroke::new(NONE, "f12") else {
        panic!("f12 is a key");
    };
    assert!(f12.is_function_key());
    assert!(!minus.is_function_key());
    let Some(k) = Keystroke::new(CTRL, "k") else {
        panic!("k is a key");
    };
    let Some(s) = Keystroke::new(CTRL, "s") else {
        panic!("s is a key");
    };
    let Some(chord) = KeySequence::from_strokes(vec![k, s]) else {
        panic!("two keystrokes are a sequence");
    };
    assert_eq!(chord.canonical(), "ctrl-k ctrl-s");
    let Some(first) = KeySequence::from_strokes(vec![k]) else {
        panic!("one keystroke is a sequence");
    };
    assert!(chord.extends(&first));
    assert!(!first.extends(&first));
    assert!(!first.extends(&chord));
    assert_eq!(KeySequence::from_strokes(Vec::new()), None);
    assert_eq!(KeySequence::from_strokes(vec![k, s, k]), None);
}

/// Action ids (5.1): two or more segments of lowercase letters, digits, `_` and `-` joined by
/// `.`. Catches an id with one segment, an uppercase letter or an empty segment taken.
#[test]
fn action_ids_are_dotted_lowercase_words() {
    for good in [
        "shell.run.start",
        "hbstudio.test.switch-format",
        "editor.move.previous_word_start",
        "shell.zoom.in",
        "a.b",
    ] {
        assert_eq!(
            ActionId::new(good).map(|id| id.as_str().to_owned()),
            Some(good.to_owned())
        );
    }
    for bad in [
        "",
        "shell",
        "Shell.run.start",
        "shell..start",
        ".shell.run",
        "shell.run.",
        "shell.run start",
        "shell::run",
    ] {
        assert_eq!(ActionId::new(bad), None, "{bad}");
    }
}
