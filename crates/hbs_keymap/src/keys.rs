//! The grammar of a key sequence (`hbs_keymap.md` 3): one or two keystrokes separated by one
//! space, each the modifiers `ctrl`, `shift`, `alt` joined to a key name with `-`. The canonical
//! spelling is lowercase with the modifiers in the order ctrl, shift, alt: `ctrl-k ctrl-s`,
//! `shift-alt-up`, `ctrl--`.
//!
//! How a text is read ([`KeySequence::parse`]); the first problem found is the error:
//!
//! 1. An empty text is `empty`.
//! 2. The text is cut at every space. An empty piece (two spaces, a space at the start or the
//!    end) is `empty-stroke` with its place; more than [`KEY_SEQUENCE_MAX`] pieces is
//!    `too-long` with their count.
//! 3. Each piece, in order, is one keystroke. Its key word is the word after the last `-`, or
//!    the minus key `-` when the piece is `-` or ends in `--`; the words before it, cut at `-`,
//!    are the modifier words.
//! 4. Each modifier word, in order, is `ctrl`, `shift` or `alt` in any ASCII letter case; the
//!    same one twice is `repeated-modifier`. One of gpui's other modifiers (`win`, `cmd`,
//!    `super`, `fn`, `secondary`, any letter case) is `unknown-modifier`, and any other word in
//!    that place (`hyper`, a key name such as the `a` of `a-b`, the empty word of `-a`) is
//!    `unknown-key`.
//! 5. The key word: `ctrl`, `shift` or `alt` there is `modifier-only`; one of gpui's other
//!    modifiers is `unknown-modifier`; one ASCII uppercase letter is `uppercase-key`; a name of
//!    [`KEY_NAMES`] in any ASCII letter case is the key; any other word, the empty word of
//!    `ctrl-` included, is `unknown-key`.
//!
//! So `unknown-modifier` is always a modifier of gpui that this grammar does not take, and
//! `unknown-key` a word that is no modifier of this grammar and no key at its place.

use std::fmt;

/// The most keystrokes one sequence holds (`hbs_keymap.md` 3.1). A code constant, not a setting
/// (ST-3).
pub const KEY_SEQUENCE_MAX: usize = 2;

/// Every key name a keystroke may have, in its canonical spelling (`hbs_keymap.md` 3.2): the
/// letters, the digits, the eleven symbol keys of the US layout, sixteen named keys and the
/// function keys. Each is also a key name gpui reads on Windows; package KEY-G1 checks that
/// every one goes through `gpui::Keystroke::parse` to the same key (`hbs_keymap.md` 14).
pub const KEY_NAMES: [&str; 87] = [
    "a",
    "b",
    "c",
    "d",
    "e",
    "f",
    "g",
    "h",
    "i",
    "j",
    "k",
    "l",
    "m",
    "n",
    "o",
    "p",
    "q",
    "r",
    "s",
    "t",
    "u",
    "v",
    "w",
    "x",
    "y",
    "z",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "`",
    "-",
    "=",
    "[",
    "]",
    "\\",
    ";",
    "'",
    ",",
    ".",
    "/",
    "space",
    "enter",
    "escape",
    "tab",
    "backspace",
    "delete",
    "insert",
    "home",
    "end",
    "pageup",
    "pagedown",
    "up",
    "down",
    "left",
    "right",
    "menu",
    "f1",
    "f2",
    "f3",
    "f4",
    "f5",
    "f6",
    "f7",
    "f8",
    "f9",
    "f10",
    "f11",
    "f12",
    "f13",
    "f14",
    "f15",
    "f16",
    "f17",
    "f18",
    "f19",
    "f20",
    "f21",
    "f22",
    "f23",
    "f24",
];

/// The keystrokes of the components (lists, menus, modals, the Tab cycle) that no user row may
/// bind at any place of its sequence (`hbs_keymap.md` 8, reason `component-key`), in canonical
/// spelling.
pub const COMPONENT_KEYS: [&str; 10] = [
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
];

/// The keystrokes Windows keeps for itself, which no user row may bind at any place of its
/// sequence (`hbs_keymap.md` 8, reason `system-key`), in canonical spelling.
pub const SYSTEM_KEYS: [&str; 8] = [
    "alt-f4",
    "alt-tab",
    "shift-alt-tab",
    "alt-escape",
    "ctrl-escape",
    "ctrl-shift-escape",
    "alt-space",
    "ctrl-alt-delete",
];

/// The modifier words of gpui (`Keystroke::parse` of the pinned gpui) that this grammar does
/// not take (`hbs_keymap.md` 3.1): the Windows key under its three names, `fn` and `secondary`.
const FOREIGN_MODIFIERS: [&str; 5] = ["win", "cmd", "super", "fn", "secondary"];

/// The keystroke of the locked binding: [`crate::LOCKED_KEYS`] as the grammar reads it. The
/// crate builds the locked binding from it, so no parse can fail there; the tests check that
/// `KeySequence::parse(LOCKED_KEYS)` gives this keystroke.
pub(crate) const LOCKED_STROKE: Keystroke = Keystroke {
    modifiers: Modifiers {
        ctrl: true,
        shift: true,
        alt: false,
    },
    key: "f12",
};

/// The three modifiers a keystroke may hold. There is no Windows key, no `fn` and no
/// `secondary` (`hbs_keymap.md` 3.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

/// One keystroke: the modifiers and one name of [`KEY_NAMES`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Keystroke {
    modifiers: Modifiers,
    key: &'static str,
}

impl Keystroke {
    /// The keystroke of `key` with `modifiers`. `None` when `key` is not one of [`KEY_NAMES`]
    /// as written there (canonical spelling, lowercase).
    pub fn new(modifiers: Modifiers, key: &str) -> Option<Keystroke> {
        KEY_NAMES
            .iter()
            .copied()
            .find(|name| *name == key)
            .map(|name| Keystroke {
                modifiers,
                key: name,
            })
    }

    pub fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    pub fn key(&self) -> &'static str {
        self.key
    }

    /// Whether the key is one of the function keys `f1` to `f24`.
    pub fn is_function_key(&self) -> bool {
        self.key
            .strip_prefix('f')
            .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
    }
}

impl fmt::Display for Keystroke {
    /// The canonical spelling: `ctrl-`, `shift-`, `alt-` in that order, then the key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.modifiers.ctrl {
            f.write_str("ctrl-")?;
        }
        if self.modifiers.shift {
            f.write_str("shift-")?;
        }
        if self.modifiers.alt {
            f.write_str("alt-")?;
        }
        f.write_str(self.key)
    }
}

/// One to [`KEY_SEQUENCE_MAX`] keystrokes pressed one after the other.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeySequence {
    strokes: Vec<Keystroke>,
}

impl KeySequence {
    /// The sequence of `strokes`. `None` when there is none or more than [`KEY_SEQUENCE_MAX`].
    pub fn from_strokes(strokes: Vec<Keystroke>) -> Option<KeySequence> {
        if strokes.is_empty() || strokes.len() > KEY_SEQUENCE_MAX {
            None
        } else {
            Some(KeySequence { strokes })
        }
    }

    /// Reads a key sequence as written in the key file or in a default table
    /// (`hbs_keymap.md` 3.1; the steps are in the module documentation). Modifier words and key
    /// names of more than one letter are read in any ASCII letter case, and the modifiers in any
    /// order; the value is the same, and [`KeySequence::canonical`] spells it the one canonical
    /// way.
    pub fn parse(text: &str) -> Result<KeySequence, KeyError> {
        if text.is_empty() {
            return Err(KeyError::Empty);
        }
        let mut count = 0usize;
        let mut empty = None;
        for piece in text.split(' ') {
            if piece.is_empty() && empty.is_none() {
                empty = Some(count);
            }
            count += 1;
        }
        if let Some(index) = empty {
            return Err(KeyError::EmptyStroke { index });
        }
        if count > KEY_SEQUENCE_MAX {
            return Err(KeyError::TooLong { count });
        }
        let strokes = text
            .split(' ')
            .enumerate()
            .map(|(index, piece)| parse_stroke(piece, index))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(KeySequence { strokes })
    }

    /// The sequence of the locked binding (`ctrl-shift-f12`).
    pub(crate) fn locked() -> KeySequence {
        KeySequence {
            strokes: vec![LOCKED_STROKE],
        }
    }

    pub fn strokes(&self) -> &[Keystroke] {
        &self.strokes
    }

    /// Whether `self` is `prefix` followed by at least one keystroke more.
    pub fn extends(&self, prefix: &KeySequence) -> bool {
        self.strokes.len() > prefix.strokes.len() && self.strokes.starts_with(&prefix.strokes)
    }

    /// Whether `stroke` is one of the keystrokes of the sequence, at any place.
    pub(crate) fn uses(&self, stroke: &Keystroke) -> bool {
        self.strokes.contains(stroke)
    }

    /// The canonical spelling: each keystroke's spelling, one space between them.
    pub fn canonical(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for KeySequence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, stroke) in self.strokes.iter().enumerate() {
            if index > 0 {
                f.write_str(" ")?;
            }
            write!(f, "{stroke}")?;
        }
        Ok(())
    }
}

/// Whether `word` is one of gpui's modifiers that this grammar does not take, in any ASCII
/// letter case.
fn is_foreign_modifier(word: &str) -> bool {
    FOREIGN_MODIFIERS
        .iter()
        .any(|modifier| word.eq_ignore_ascii_case(modifier))
}

/// Reads one keystroke, the piece at place `index` of its sequence (steps 3 to 5 of the module
/// documentation). `piece` is not empty.
fn parse_stroke(piece: &str, index: usize) -> Result<Keystroke, KeyError> {
    let (modifier_words, key_word) = if piece == "-" {
        (None, "-")
    } else if let Some(front) = piece.strip_suffix("--") {
        (Some(front), "-")
    } else {
        match piece.rsplit_once('-') {
            Some((front, key)) => (Some(front), key),
            None => (None, piece),
        }
    };
    let mut modifiers = Modifiers::default();
    for word in modifier_words
        .into_iter()
        .flat_map(|front| front.split('-'))
    {
        let flag = if word.eq_ignore_ascii_case("ctrl") {
            &mut modifiers.ctrl
        } else if word.eq_ignore_ascii_case("shift") {
            &mut modifiers.shift
        } else if word.eq_ignore_ascii_case("alt") {
            &mut modifiers.alt
        } else if is_foreign_modifier(word) {
            return Err(KeyError::UnknownModifier {
                word: word.to_owned(),
            });
        } else {
            return Err(KeyError::UnknownKey {
                word: word.to_owned(),
            });
        };
        if *flag {
            return Err(KeyError::RepeatedModifier {
                word: word.to_owned(),
            });
        }
        *flag = true;
    }
    if ["ctrl", "shift", "alt"]
        .iter()
        .any(|modifier| key_word.eq_ignore_ascii_case(modifier))
    {
        return Err(KeyError::ModifierOnly { index });
    }
    if is_foreign_modifier(key_word) {
        return Err(KeyError::UnknownModifier {
            word: key_word.to_owned(),
        });
    }
    if let [letter] = key_word.as_bytes()
        && letter.is_ascii_uppercase()
    {
        return Err(KeyError::UppercaseKey {
            word: key_word.to_owned(),
        });
    }
    match KEY_NAMES
        .iter()
        .copied()
        .find(|name| name.eq_ignore_ascii_case(key_word))
    {
        Some(name) => Ok(Keystroke {
            modifiers,
            key: name,
        }),
        None => Err(KeyError::UnknownKey {
            word: key_word.to_owned(),
        }),
    }
}

/// Why a key text is not a key sequence (`hbs_keymap.md` 3.3). Each carries the word as
/// written where there is one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyError {
    /// The text is empty.
    Empty,
    /// A keystroke between two spaces, before the first or after the last is empty
    /// (`ctrl-k  ctrl-s`, ` ctrl-k`).
    EmptyStroke { index: usize },
    /// More than [`KEY_SEQUENCE_MAX`] keystrokes.
    TooLong { count: usize },
    /// A modifier gpui knows and this grammar does not take: `win`, `cmd`, `super`, `fn`,
    /// `secondary`.
    UnknownModifier { word: String },
    /// One modifier twice in one keystroke (`ctrl-ctrl-a`).
    RepeatedModifier { word: String },
    /// A word that is no modifier and no name of [`KEY_NAMES`] (`hyper`, `f25`, an empty key),
    /// or a word that is no modifier in a modifier's place (the `a` of `a-b`).
    UnknownKey { word: String },
    /// A single uppercase letter (`ctrl-A`): gpui reads it as `shift` and the letter, so the
    /// grammar takes only the lowercase letter and asks for `shift-` to be written.
    UppercaseKey { word: String },
    /// Modifiers without a key (`ctrl-shift`).
    ModifierOnly { index: usize },
}

impl KeyError {
    /// The fixed spelling of the kind (`hbs_keymap.md` 3.3), the one the hand-written fixtures
    /// name.
    pub fn as_str(&self) -> &'static str {
        match self {
            KeyError::Empty => "empty",
            KeyError::EmptyStroke { .. } => "empty-stroke",
            KeyError::TooLong { .. } => "too-long",
            KeyError::UnknownModifier { .. } => "unknown-modifier",
            KeyError::RepeatedModifier { .. } => "repeated-modifier",
            KeyError::UnknownKey { .. } => "unknown-key",
            KeyError::UppercaseKey { .. } => "uppercase-key",
            KeyError::ModifierOnly { .. } => "modifier-only",
        }
    }
}
