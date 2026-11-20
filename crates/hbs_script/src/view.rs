//! What an editor shows of a script without asking the registry: the class of each token and
//! the outline of tests, steps, sections and groups (contract 22, `hbs_script.md` 26).

use hbs_text::{ByteRange, LineId, TextDocument};

use crate::node::{Node, NodeKind, Script};

/// A run of bytes of one line and what the line's form says it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub range: ByteRange,
    pub class: TokenClass,
}

/// What a token is, by the form of its line. A token of a `Broken` line is `Broken`, never a
/// guess from its spelling.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenClass {
    /// A head keyword or an in-line word at its place.
    Keyword,
    /// The role of a `uses` line, of an action, of a source or of a `start` line.
    Role,
    /// A verb, a reading, a field, a vendor, the member of a `start` line, the name of a
    /// group on its `group` line and after `call`.
    Member,
    /// The name of an argument.
    Argument,
    /// A name the file declares or lists that is none of the above: a parameter, a loop
    /// variable, a `let` name, a handle, a tag, a profile, a feature, a group of `needs`,
    /// an `id`.
    Name,
    /// A device type or the type word of a `param` line.
    Type,
    /// A number, with its sign and prefix.
    Number,
    /// The unit of a quantity.
    Unit,
    /// A bare word in a value place: an enumeration word, a role or handle given as a value,
    /// `true`, `false`.
    Word,
    /// A quoted text, raw text or `hex"..."`, with its quotes.
    Text,
    /// A `$` reference.
    Reference,
    /// `.`, `=`, `..`, `+-`, `,` and the comparison operators.
    Operator,
    /// A comment: a comment line, or the trailing comment of a line.
    Comment,
    /// The title of a `test` or `step` line, the text of an `about` line.
    Title,
    /// A token of a `Broken`, `Unsupported` or `Uninterpreted` line.
    Broken,
    /// Stage stub (plan C-1): the one token of every node line until the package S2-N4a
    /// classes the tokens. It covers [`Node::range`].
    NotInThisStage,
}

/// The tokens of the document in document order, never overlapping (`hbs_script.md` 26).
///
/// Stage stub (plan C-1): one token of class [`TokenClass::NotInThisStage`] per node line,
/// over the node's range. The function has no error channel, so the stub shows in the value.
pub fn tokens(document: &TextDocument, script: &Script) -> Vec<Token> {
    let _ = document;
    let mut found = Vec::new();
    stub_tokens(&script.nodes, &mut found);
    found
}

fn stub_tokens(nodes: &[Node], into: &mut Vec<Token>) {
    for node in nodes {
        into.push(Token {
            range: node.range,
            class: TokenClass::NotInThisStage,
        });
        stub_tokens(&node.children, into);
    }
}

/// One entry of the outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineItem {
    pub line: LineId,
    pub kind: OutlineKind,
    /// The title of a test, the title of a step when it has one, the name of a group. A
    /// `setup` and a `teardown` have none.
    pub title: Option<String>,
    /// The number of outline entries that hold this one: 0 at file level.
    pub depth: u32,
}

/// The lines the outline lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineKind {
    Test,
    Step,
    Setup,
    Teardown,
    Group,
}

/// The `test`, `step`, `setup`, `teardown` and `group` lines of the script, in line order
/// (`hbs_script.md` 26).
pub fn outline(script: &Script) -> Vec<OutlineItem> {
    let mut items = Vec::new();
    outline_of(&script.nodes, 0, &mut items);
    items
}

fn outline_of(nodes: &[Node], depth: u32, into: &mut Vec<OutlineItem>) {
    for node in nodes {
        let entry = match &node.kind {
            NodeKind::Test(title) => Some((OutlineKind::Test, Some(title.value.clone()))),
            NodeKind::Step(title) => Some((
                OutlineKind::Step,
                title.as_ref().map(|title| title.value.clone()),
            )),
            NodeKind::Setup => Some((OutlineKind::Setup, None)),
            NodeKind::Teardown => Some((OutlineKind::Teardown, None)),
            NodeKind::Group(name) => {
                Some((OutlineKind::Group, Some(name.value.as_str().to_owned())))
            }
            _ => None,
        };
        match entry {
            Some((kind, title)) => {
                into.push(OutlineItem {
                    line: node.line,
                    kind,
                    title,
                    depth,
                });
                outline_of(&node.children, depth + 1, into);
            }
            None => outline_of(&node.children, depth, into),
        }
    }
}
