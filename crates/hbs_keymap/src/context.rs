//! The closed list of key contexts (`hbs_keymap.md` 4). A binding acts only where its context is
//! active. A user row names one of these names or none; it never writes a context predicate.

/// Where a binding acts. The names are the file's words; the gpui key contexts that stand behind
/// them are in `hbs_keymap.md` 4 and belong to the crates that draw those elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum KeyContext {
    /// The main window (the shell's root, `Shell`).
    Shell,
    /// The settings window (`HbsSettings`).
    Settings,
    /// The change review panel (`HbsReview`).
    Review,
    /// The conversation panel (`HbsConversation`).
    Conversation,
    /// The text of a document editor (`HbsEditor`).
    Editor,
    /// The text of a document editor while its menu (completions, quick fixes, the context
    /// menu) is shown.
    EditorMenu,
    /// Either field of an editor's find bar.
    FindBar,
    /// The query field of a find bar.
    FindQuery,
    /// The replacement field of a find bar.
    FindReplacement,
}

impl KeyContext {
    /// Every context, in the order of `hbs_keymap.md` 4.
    pub const ALL: [KeyContext; 9] = [
        KeyContext::Shell,
        KeyContext::Settings,
        KeyContext::Review,
        KeyContext::Conversation,
        KeyContext::Editor,
        KeyContext::EditorMenu,
        KeyContext::FindBar,
        KeyContext::FindQuery,
        KeyContext::FindReplacement,
    ];

    /// The name as the key file writes it.
    pub fn name(self) -> &'static str {
        match self {
            KeyContext::Shell => "Shell",
            KeyContext::Settings => "Settings",
            KeyContext::Review => "Review",
            KeyContext::Conversation => "Conversation",
            KeyContext::Editor => "Editor",
            KeyContext::EditorMenu => "EditorMenu",
            KeyContext::FindBar => "FindBar",
            KeyContext::FindQuery => "FindQuery",
            KeyContext::FindReplacement => "FindReplacement",
        }
    }

    /// The context written `name`, letter case counting. `None` for any other word.
    pub fn from_name(name: &str) -> Option<KeyContext> {
        KeyContext::ALL
            .into_iter()
            .find(|context| context.name() == name)
    }

    /// The contexts that are active whenever this one is, nearest first (`hbs_keymap.md` 4):
    /// a binding of one of them and a binding of this one can wait on the same keys.
    pub fn ancestors(self) -> &'static [KeyContext] {
        match self {
            KeyContext::Shell | KeyContext::Settings => &[],
            KeyContext::Review
            | KeyContext::Conversation
            | KeyContext::Editor
            | KeyContext::FindBar => &[KeyContext::Shell],
            KeyContext::EditorMenu => &[KeyContext::Editor, KeyContext::Shell],
            KeyContext::FindQuery | KeyContext::FindReplacement => {
                &[KeyContext::FindBar, KeyContext::Shell]
            }
        }
    }
}
