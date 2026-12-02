//! Actions: what a key can run, with the contexts it acts in and its key policy
//! (`hbs_keymap.md` 5 and 12). The id is the file's word for the action; it is a contract from
//! KEY-C on (ADR 0064): changing one is a contract change, and a row with an old id is shown as
//! an unknown action, never moved.

use crate::context::KeyContext;

/// The id of an action: a palette command's id (`shell.run.start`, `hbstudio.bench.arm`) or the
/// id of an action that is no command (`shell.region.next`, `editor.move.left`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActionId(String);

impl ActionId {
    /// The id written `text`. `None` unless it is two or more segments joined by `.`, each
    /// segment one or more of the ASCII lowercase letters, the digits, `_` and `-`.
    pub fn new(text: &str) -> Option<ActionId> {
        let segment = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        };
        let mut parts = text.split('.');
        let first = parts.next().is_some_and(segment);
        let mut more = 0usize;
        for part in parts {
            if !segment(part) {
                return None;
            }
            more += 1;
        }
        (first && more > 0).then(|| ActionId(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What keys an action may have (ADR 0065, `hbs_keymap.md` 5.2). Every action declares one;
/// nothing is inferred from its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyPolicy {
    /// Any key within the rules of `hbs_keymap.md` 8.
    Free,
    /// A key is allowed: the action always opens a person's confirmation window, and nothing
    /// reaches a device before the person answers there. Its contract says so.
    ConfirmationFollows,
    /// No editable key, neither a default nor a user key: answering a confirmation, issuing a
    /// permit, extending arming, and the make-safe action whose only key is the locked binding.
    NoKey,
}

impl KeyPolicy {
    pub const ALL: [KeyPolicy; 3] = [
        KeyPolicy::Free,
        KeyPolicy::ConfirmationFollows,
        KeyPolicy::NoKey,
    ];

    /// The fixed spelling (`free`, `confirmation-follows`, `no-key`).
    pub fn as_str(self) -> &'static str {
        match self {
            KeyPolicy::Free => "free",
            KeyPolicy::ConfirmationFollows => "confirmation-follows",
            KeyPolicy::NoKey => "no-key",
        }
    }

    /// The policy spelled `text`. `None` for any other word.
    pub fn from_spelling(text: &str) -> Option<KeyPolicy> {
        KeyPolicy::ALL
            .into_iter()
            .find(|policy| policy.as_str() == text)
    }
}

/// One action as its owner declares it to the catalog (`hbs_keymap.md` 5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionDecl {
    pub id: ActionId,
    /// The contexts its handler reaches, at least one, in the owner's order. A row without
    /// `context` binds the action in all of them.
    pub contexts: Vec<KeyContext>,
    pub policy: KeyPolicy,
    /// Whether a one-keystroke binding of this action runs while a text field composes (the
    /// kit's protection lets it through): only the locked make-safe action and the tab save.
    pub passes_composition: bool,
    /// The action whose key the menu and palette rows of this action show, when this one has
    /// no key of its own by its nature (`hbs_keymap.md` 9.3): `hbstudio.bench.safe` shows the
    /// locked key, the editor commands of the palette show the editor action's key.
    pub shows_key_of: Option<ActionId>,
}
