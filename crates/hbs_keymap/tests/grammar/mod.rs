//! The key grammar (`hbs_keymap.md` 3, `KeySequence::parse`): each error kind with its word or
//! place, the first problem being the error; one value whatever the letter case of the words
//! and the order of the modifiers; the minus key; and two properties over drawn inputs: the
//! canonical spelling reads back to the same value, and no text makes the parser panic.

use hbs_keymap::{
    KEY_NAMES, KEY_SEQUENCE_MAX, KeyError, KeySequence, Keystroke, LOCKED_KEYS, Modifiers,
};

use crate::support::{Rng, keys};

fn word(text: &str) -> String {
    text.to_owned()
}

/// Every error of 3.3 with the word or place it carries, and which problem wins when a text has
/// two. Catches a kind mixed up with another (`ctrl-shift` read as an unknown key, `win-a` as an
/// unknown key, `f25` taken), a word reported from the wrong place, and a check order that
/// names a later problem first (`ctrl-k  ctrl-r` is an empty stroke, not too long).
#[test]
fn every_error_has_its_kind_and_word() {
    let cases: Vec<(&str, KeyError)> = vec![
        ("", KeyError::Empty),
        (" ", KeyError::EmptyStroke { index: 0 }),
        (" ctrl-k", KeyError::EmptyStroke { index: 0 }),
        ("ctrl-k ", KeyError::EmptyStroke { index: 1 }),
        ("ctrl-k  ctrl-r", KeyError::EmptyStroke { index: 1 }),
        ("a b c  d", KeyError::EmptyStroke { index: 3 }),
        ("ctrl-k ctrl-r ctrl-s", KeyError::TooLong { count: 3 }),
        ("a b c d e", KeyError::TooLong { count: 5 }),
        ("win-a", KeyError::UnknownModifier { word: word("win") }),
        ("Cmd-a", KeyError::UnknownModifier { word: word("Cmd") }),
        (
            "ctrl-super-a",
            KeyError::UnknownModifier {
                word: word("super"),
            },
        ),
        ("fn-f1", KeyError::UnknownModifier { word: word("fn") }),
        (
            "secondary-s",
            KeyError::UnknownModifier {
                word: word("secondary"),
            },
        ),
        ("ctrl-win", KeyError::UnknownModifier { word: word("win") }),
        (
            "ctrl-ctrl-a",
            KeyError::RepeatedModifier { word: word("ctrl") },
        ),
        (
            "shift-ctrl-Shift-a",
            KeyError::RepeatedModifier {
                word: word("Shift"),
            },
        ),
        (
            "ctrl-hyper",
            KeyError::UnknownKey {
                word: word("hyper"),
            },
        ),
        ("f25", KeyError::UnknownKey { word: word("f25") }),
        ("ctrl-", KeyError::UnknownKey { word: word("") }),
        (
            "hyper-a",
            KeyError::UnknownKey {
                word: word("hyper"),
            },
        ),
        ("a-b", KeyError::UnknownKey { word: word("a") }),
        ("-a", KeyError::UnknownKey { word: word("") }),
        ("--", KeyError::UnknownKey { word: word("") }),
        (
            "ctrl+s",
            KeyError::UnknownKey {
                word: word("ctrl+s"),
            },
        ),
        ("ctrl-esc", KeyError::UnknownKey { word: word("esc") }),
        ("ctrl-é", KeyError::UnknownKey { word: word("é") }),
        ("ctrl-A", KeyError::UppercaseKey { word: word("A") }),
        ("Z", KeyError::UppercaseKey { word: word("Z") }),
        ("ctrl-shift", KeyError::ModifierOnly { index: 0 }),
        ("ctrl-k shift", KeyError::ModifierOnly { index: 1 }),
        ("Alt", KeyError::ModifierOnly { index: 0 }),
        ("ctrl-ctrl", KeyError::ModifierOnly { index: 0 }),
        // The first keystroke's problem is the error.
        (
            "win-a ctrl-A",
            KeyError::UnknownModifier { word: word("win") },
        ),
        ("ctrl-k ctrl-A", KeyError::UppercaseKey { word: word("A") }),
        // A modifier word is read before the key word.
        (
            "ctrl-ctrl-A",
            KeyError::RepeatedModifier { word: word("ctrl") },
        ),
    ];
    for (text, error) in cases {
        assert_eq!(KeySequence::parse(text), Err(error), "{text:?}");
    }
}

/// The modifiers in any order and the words in any ASCII letter case are one value with one
/// canonical spelling (3.1). Catches a parser that keeps the written order or case, and one that
/// takes the uppercase single letter as a lowercase one.
#[test]
fn case_and_order_do_not_change_the_value() {
    for (written, canonical) in [
        ("Shift-CTRL-F12", "ctrl-shift-f12"),
        ("alt-shift-up", "shift-alt-up"),
        ("ALT-Shift-Up", "shift-alt-up"),
        ("CTRL-PageDown", "ctrl-pagedown"),
        ("alt-ctrl-Delete", "ctrl-alt-delete"),
        ("Ctrl-k CTRL-s", "ctrl-k ctrl-s"),
        ("ctrl-k s", "ctrl-k s"),
        ("Space", "space"),
        ("ctrl-alt-v", "ctrl-alt-v"),
        ("shift-alt-ctrl-`", "ctrl-shift-alt-`"),
    ] {
        let read = keys(written);
        assert_eq!(read.canonical(), canonical, "{written}");
        assert_eq!(read, keys(canonical), "{written}");
        assert_eq!(read.to_string(), canonical, "{written}");
    }
    assert!(matches!(
        KeySequence::parse("Ctrl-K"),
        Err(KeyError::UppercaseKey { .. })
    ));
}

/// The minus key (3.1): `-` alone, `-` after modifiers as `--`, in either place of a chord.
/// Catches a reader that takes the last `-` as the separator and finds an empty key.
#[test]
fn the_minus_key_is_read() {
    for (written, canonical, ctrl) in [
        ("-", "-", false),
        ("ctrl--", "ctrl--", true),
        ("Alt-Shift--", "shift-alt--", false),
        ("ctrl-k -", "ctrl-k -", false),
    ] {
        let read = keys(written);
        assert_eq!(read.canonical(), canonical);
        let last = read
            .strokes()
            .last()
            .map(|stroke| (stroke.key(), stroke.modifiers().ctrl));
        assert_eq!(last, Some(("-", ctrl)), "{written}");
    }
}

/// `LOCKED_KEYS` is one keystroke, `ctrl-shift-f12`. Catches a constant the grammar reads to
/// another keystroke than the one the rules compare with.
#[test]
fn the_locked_keys_are_one_keystroke() {
    let read = keys(LOCKED_KEYS);
    let modifiers = Modifiers {
        ctrl: true,
        shift: true,
        alt: false,
    };
    assert_eq!(
        read.strokes(),
        [Keystroke::new(modifiers, "f12").expect("f12 is a key")].as_slice()
    );
}

const ALL_MODIFIERS: [Modifiers; 8] = {
    let mut all = [Modifiers {
        ctrl: false,
        shift: false,
        alt: false,
    }; 8];
    let mut at = 0;
    while at < 8 {
        all[at] = Modifiers {
            ctrl: at & 1 != 0,
            shift: at & 2 != 0,
            alt: at & 4 != 0,
        };
        at += 1;
    }
    all
};

fn stroke(rng: &mut Rng) -> Keystroke {
    let key = *rng.pick(&KEY_NAMES);
    let modifiers = *rng.pick(&ALL_MODIFIERS);
    match Keystroke::new(modifiers, key) {
        Some(stroke) => stroke,
        None => panic!("{key} is a key name"),
    }
}

/// Writes `stroke` another way that reads the same: the modifiers shuffled, each word in a drawn
/// ASCII letter case except a single letter key, which stays lowercase.
fn respelled(rng: &mut Rng, stroke: &Keystroke) -> String {
    let mut words: Vec<&str> = Vec::new();
    let modifiers = stroke.modifiers();
    if modifiers.ctrl {
        words.push("ctrl");
    }
    if modifiers.shift {
        words.push("shift");
    }
    if modifiers.alt {
        words.push("alt");
    }
    for at in (1..words.len()).rev() {
        let other = rng.below(at + 1);
        words.swap(at, other);
    }
    let mut cased = |text: &str| -> String {
        text.chars()
            .map(|c| {
                if rng.chance(50) {
                    c.to_ascii_uppercase()
                } else {
                    c
                }
            })
            .collect()
    };
    let mut spelled: Vec<String> = words.into_iter().map(&mut cased).collect();
    let key = stroke.key();
    spelled.push(if key.len() > 1 {
        cased(key)
    } else {
        key.to_owned()
    });
    spelled.join("-")
}

/// Property (14, KEY-N1 item 1): every keystroke, alone and in drawn pairs, reads back from its
/// canonical spelling to the same value, and from a respelling (modifiers shuffled, letter case
/// drawn) to the same value. All 696 keystrokes are tried; 4000 pairs are drawn (seed 1).
/// Catches a canonical spelling the parser does not read (`ctrl--`, `shift-alt-up`), a
/// respelling read to another value, and a chord read to other strokes.
#[test]
fn the_canonical_spelling_reads_back() {
    for key in KEY_NAMES {
        for modifiers in ALL_MODIFIERS {
            let one = Keystroke::new(modifiers, key).expect("a key name");
            let sequence = KeySequence::from_strokes(vec![one]).expect("one keystroke");
            assert_eq!(
                KeySequence::parse(&sequence.canonical()),
                Ok(sequence.clone())
            );
        }
    }
    let mut rng = Rng::new(1);
    for round in 0..4000 {
        let count = 1 + rng.below(KEY_SEQUENCE_MAX);
        let strokes: Vec<Keystroke> = (0..count).map(|_| stroke(&mut rng)).collect();
        let sequence = KeySequence::from_strokes(strokes.clone()).expect("one or two");
        assert_eq!(
            KeySequence::parse(&sequence.canonical()),
            Ok(sequence.clone()),
            "round {round}"
        );
        let respelling: Vec<String> = strokes.iter().map(|s| respelled(&mut rng, s)).collect();
        let respelling = respelling.join(" ");
        assert_eq!(
            KeySequence::parse(&respelling),
            Ok(sequence),
            "round {round}: {respelling}"
        );
    }
}

/// Property (14, KEY-N1 items 1 and 5): no text drawn from key words, punctuation, spaces,
/// control characters and other scripts makes the parser panic; whatever it reads is one or two
/// keystrokes whose canonical spelling is lowercase and reads back to the same value. 20000
/// texts (seed 2). Catches a slice at a byte that is not a character boundary, an index past a
/// piece, and a value whose spelling does not read back.
#[test]
fn any_text_reads_without_panic() {
    let parts = [
        "ctrl", "Ctrl", "shift", "SHIFT", "alt", "win", "fn", "-", "--", " ", "  ", "a", "A",
        "f12", "F1", "f25", "pageup", "é", "한", "\t", "\n", "\u{0}", "+", "=", "`", "\\", "k", "",
    ];
    let mut rng = Rng::new(2);
    for round in 0..20000 {
        let count = rng.below(7);
        let text: String = (0..count).map(|_| *rng.pick(&parts)).collect();
        if let Ok(read) = KeySequence::parse(&text) {
            assert!((1..=KEY_SEQUENCE_MAX).contains(&read.strokes().len()));
            let canonical = read.canonical();
            assert_eq!(
                canonical,
                canonical.to_lowercase(),
                "round {round}: {text:?}"
            );
            assert_eq!(KeySequence::parse(&canonical), Ok(read), "round {round}");
        }
    }
    // Long texts of one character are read in one pass and refused.
    assert_eq!(
        KeySequence::parse(&" ".repeat(100_000)),
        Err(KeyError::EmptyStroke { index: 0 })
    );
    assert!(matches!(
        KeySequence::parse(&"x-".repeat(100_000)),
        Err(KeyError::UnknownKey { .. })
    ));
}
