//! What a tool may do to the structure of a document through this crate: the lines that move
//! with a node, and the structure edits (contract 22, design 6.10, `hbs_script.md` 22 and 23).
//!
//! Every function here plans patches for the snapshot it was given and applies nothing. An
//! edit is planned on the lines of the snapshot, then checked on the text it would give: that
//! text is parsed, and the edit is refused when a line it touches would not be read as the
//! edit means it, or when the result would hold a finding the document did not have.

use std::collections::HashMap;

use hbs_schema::{Name, TypeName};
use hbs_text::{ByteRange, LineEnding, LineId, Patch, TextDocument};

use crate::condition::Operand;
use crate::lines::{
    Entry, Shape, ending_text, entries, indentation, indentation_text, is_broken, line_indices,
    owners, shape,
};
use crate::node::{Argument, NodeKind, Script};
use crate::parse::parse;

/// The lines that move with a node: the comment lines attached above it, the node's line and
/// the lines of its subtree, as the first and the last of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub first: LineId,
    pub last: LineId,
}

/// The lines that move with the node of line `node` (`hbs_script.md` 22): from the highest
/// comment line that belongs to the node, or the node's line, to the last line of the node's
/// subtree. The blank and comment lines between them are in the block too.
///
/// `script` is the script of `document`. A line id that is not a line of the snapshot is
/// `UnknownLine`; a blank line, a comment line, or a line the script has no node for is
/// `NotANode`.
pub fn block_of(
    document: &TextDocument,
    script: &Script,
    node: LineId,
) -> Result<Block, EditRefusal> {
    let view = View::new(document, script);
    let entry = view.entry_of(node)?;
    let (first, last) = view.block(entry);
    match (view.id(first), view.id(last)) {
        (Some(first), Some(last)) => Ok(Block { first, last }),
        _ => Err(EditRefusal::UnknownLine),
    }
}

/// Semantic review blocks in source order. Byte ranges include owned leading
/// comments and the last line ending. Nested steps occur after their parents.
pub fn review_blocks(document: &TextDocument, script: &Script) -> Vec<(LineId, ByteRange)> {
    let view = View::new(document, script);
    let lines = document.lines();
    view.entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            if !matches!(
                e.node.kind,
                NodeKind::Test(_)
                    | NodeKind::Setup
                    | NodeKind::Teardown
                    | NodeKind::Group(_)
                    | NodeKind::Step(_)
            ) {
                return None;
            }
            let (first, last) = view.block(i);
            Some((
                e.node.line,
                ByteRange {
                    start: lines.get(first)?.content.start,
                    end: lines.get(last)?.range.end,
                },
            ))
        })
        .collect()
}

/// Current line for a structural command. Empty files use Root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WritePlace {
    Root,
    Before(LineId),
    After(LineId),
    Inside(LineId),
}

/// Resolve a selected line to its actual parent and insert one parser-checked line.
pub fn insert_at(
    document: &TextDocument,
    script: &Script,
    place: WritePlace,
    text: String,
) -> Result<EditPlan, EditRefusal> {
    let view = View::new(document, script);
    let (parent, at) = match place {
        WritePlace::Root => (None, ChildPlace::Last),
        WritePlace::Inside(line) => (Some(line), ChildPlace::Last),
        WritePlace::Before(line) | WritePlace::After(line) => {
            let entry = view.typed_entry(line)?;
            let parent = view.entries[entry]
                .parent
                .map(|i| view.entries[i].node.line);
            (
                parent,
                if matches!(place, WritePlace::Before(_)) {
                    ChildPlace::Before(line)
                } else {
                    ChildPlace::After(line)
                },
            )
        }
    };
    let change = match parent {
        Some(id) => view.insert_child(id, at, &text)?,
        None => view.insert_root(at, &text)?,
    };
    let draft_line = match change.expect {
        Expect::Placed { line, .. } => Some(line),
        _ => None,
    };
    view.check_with_draft(change, draft_line)
}
/// Parent at the insertion point, resolved once for an entire list of candidates.
pub struct InsertionRules<'a> {
    parent: Option<&'a NodeKind>,
    /// Whether the parent is a line of a window (`within` or `slot`): a `then` line stands
    /// under an `expect` line of a window only (`hbs_script.md` 32.5).
    parent_in_window: bool,
    /// Whether a sibling of the insertion point is a `slot` line already.
    slot: bool,
    low: Option<u8>,
    high: Option<u8>,
    first: bool,
    version: bool,
    setup: bool,
    teardown: bool,
}
impl InsertionRules<'_> {
    pub fn accepts(&self, word: Option<crate::Keyword>) -> bool {
        use crate::Keyword::*;
        let head = word.map_or(crate::form::Head::Action, crate::form::Head::Keyword);
        if !crate::parse::accepts(self.parent, head) {
            return false;
        }
        match word {
            Some(Hbt) if !self.first || self.version => return false,
            // Section 32.5: `slot` at the first child place of a step only, once.
            Some(Slot) if !self.first || self.slot => return false,
            Some(Then) if !self.parent_in_window => return false,
            Some(Setup) if self.setup => return false,
            Some(Teardown) if self.teardown => return false,
            _ => {}
        }
        crate::parse::section_number(self.parent, head).is_none_or(|n| {
            self.low.is_none_or(|low| n >= low) && self.high.is_none_or(|high| n <= high)
        })
    }
}
pub fn insertion_rules<'a>(
    document: &'a TextDocument,
    script: &'a Script,
    place: WritePlace,
) -> Result<InsertionRules<'a>, EditRefusal> {
    let view = View::new(document, script);
    let (parent, boundary) = match place {
        WritePlace::Root => (None, usize::MAX),
        WritePlace::Inside(id) => (Some(view.typed_entry(id)?), usize::MAX),
        WritePlace::Before(id) | WritePlace::After(id) => {
            let i = view.typed_entry(id)?;
            (
                view.entries[i].parent,
                i + usize::from(matches!(place, WritePlace::After(_))),
            )
        }
    };
    let grandparent = parent.and_then(|i| view.entries[i].parent);
    let mut rules = InsertionRules {
        parent: parent.map(|i| &view.entries[i].node.kind),
        parent_in_window: grandparent.is_some_and(|i| {
            matches!(
                view.entries[i].node.kind,
                NodeKind::Within(_) | NodeKind::Slot(_)
            )
        }),
        slot: false,
        low: None,
        high: None,
        first: true,
        version: false,
        setup: false,
        teardown: false,
    };
    for (i, e) in view
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.parent == parent)
    {
        let kind = &e.node.kind;
        rules.first &= i >= boundary;
        rules.version |= matches!(kind, NodeKind::Version(_));
        rules.setup |= matches!(kind, NodeKind::Setup);
        rules.teardown |= matches!(kind, NodeKind::Teardown);
        rules.slot |= matches!(kind, NodeKind::Slot(_));
        if let Some(n) = crate::parse::typed_head(kind)
            .and_then(|head| crate::parse::section_number(rules.parent, head))
        {
            if i < boundary {
                rules.low = Some(rules.low.map_or(n, |v| v.max(n)));
            } else {
                rules.high = Some(rules.high.map_or(n, |v| v.min(n)));
            }
        }
    }
    Ok(rules)
}
/// Move a block across its previous or next sibling, keeping the same parent.
pub fn move_sibling(
    document: &TextDocument,
    script: &Script,
    id: LineId,
    up: bool,
) -> Result<EditPlan, EditRefusal> {
    let view = View::new(document, script);
    let index = view.typed_entry(id)?;
    let parent = view.entries[index].parent;
    let siblings: Vec<_> = view
        .entries
        .iter()
        .filter(|entry| entry.parent == parent)
        .map(|e| e.node.line)
        .collect();
    let at = siblings
        .iter()
        .position(|line| *line == id)
        .ok_or(EditRefusal::UnknownLine)?;
    let before = if up {
        Some(
            *siblings
                .get(at.checked_sub(1).ok_or(EditRefusal::PlaceNotAllowed)?)
                .ok_or(EditRefusal::PlaceNotAllowed)?,
        )
    } else if at + 1 < siblings.len() {
        siblings.get(at + 2).copied()
    } else {
        return Err(EditRefusal::PlaceNotAllowed);
    };
    let change = view.move_block(id, parent.map(|i| view.entries[i].node.line), before)?;
    view.check(change)
}

/// One structure edit (design 6.10).
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditOp {
    /// The bytes of one token become `text`.
    ReplaceToken { range: ByteRange, text: String },
    /// ` name=value` after the last code token of the line, before the space run of a
    /// trailing comment.
    AddArgument {
        line: LineId,
        name: Name,
        value: String,
    },
    /// One file-level line before or after a root block, or at either end.
    InsertRoot { at: ChildPlace, text: String },
    /// Copy the node with its owned comments and children immediately after it.
    DuplicateBlock { node: LineId },
    /// A test or group can be copied under a distinct title/name and test id.
    DuplicateNamed {
        node: LineId,
        name: String,
        id: Option<Name>,
    },
    /// One new line under `parent`: `text` without indentation and line ending.
    InsertChild {
        parent: LineId,
        at: ChildPlace,
        text: String,
    },
    /// `uses TYPE ROLE` after the last `uses` or `import` line, or at the top of the file.
    InsertUses { type_name: TypeName, role: Name },
    /// The block of the node goes away.
    RemoveBlock { node: LineId },
    /// The block of the node moves under `parent` (`None`: the file), before the child
    /// `before` (`None`: as the last child).
    MoveBlock {
        node: LineId,
        parent: Option<LineId>,
        before: Option<LineId>,
    },
}

/// Where among the children of a line a new line goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChildPlace {
    /// Right under the parent's line.
    First,
    /// After the last line of the parent's subtree.
    Last,
    /// Before the block of that child.
    Before(LineId),
    /// After the last line of that child's subtree.
    After(LineId),
}

/// The patches of one edit, with what the edit does to lines that it does not rewrite. Line
/// ids are those of the snapshot the edit was planned on, in the order of its lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditPlan {
    pub patches: Vec<Patch>,
    /// Comment lines whose owning node (section 22) changed because of the edit.
    pub reparented: Vec<LineId>,
    /// Moved lines of which only the leading spaces changed.
    pub reindented: Vec<LineId>,
}

/// Why an edit was refused. A refused edit has no patch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditRefusal {
    /// A line id that is not a line of the snapshot.
    UnknownLine,
    /// A line that is blank or a comment where a node was asked for.
    NotANode,
    /// The grammar does not take the line at that place: the line would not stand where the
    /// edit puts it, or the document after the edit would have a finding it did not have.
    PlaceNotAllowed,
    /// The edit touches a broken line or a line under one, or would put a line under one.
    BrokenContext,
    /// A text that is not exactly one line, or a range that does not lie inside one line.
    NotOneLine,
}

/// The patches of one structure edit (`hbs_script.md` 23).
///
/// `script` is the script of `document`. The patches leave every byte outside their ranges
/// as it is, and the document they give parses with no finding that the document did not
/// have on the same line. A new line takes the line ending of its neighbour; a byte order
/// mark stays the first bytes of the document, and a document without a final line ending
/// keeps none.
pub fn edit(
    document: &TextDocument,
    script: &Script,
    op: &EditOp,
) -> Result<EditPlan, EditRefusal> {
    let view = View::new(document, script);
    let change = match op {
        EditOp::ReplaceToken { range, text } => view.replace_token(*range, text)?,
        EditOp::AddArgument { line, name, value } => view.add_argument(*line, name, value)?,
        EditOp::InsertRoot { at, text } => view.insert_root(*at, text)?,
        EditOp::DuplicateBlock { node } => view.duplicate_block(*node, None, None)?,
        EditOp::DuplicateNamed { node, name, id } => {
            view.duplicate_block(*node, Some(name), id.as_ref())?
        }
        EditOp::InsertChild { parent, at, text } => view.insert_child(*parent, *at, text)?,
        EditOp::InsertUses { type_name, role } => view.insert_uses(type_name, role)?,
        EditOp::RemoveBlock { node } => view.remove_block(*node)?,
        EditOp::MoveBlock {
            node,
            parent,
            before,
        } => view.move_block(*node, *parent, *before)?,
    };
    view.check(change)
}

/// A planned edit before it is checked.
struct Change {
    patches: Vec<Patch>,
    /// For each line of the edited document, the index of the snapshot line it comes from;
    /// `None` for a new line.
    origin: Vec<Option<usize>>,
    /// The snapshot lines whose leading spaces the edit changes, in line order.
    reindented: Vec<usize>,
    /// What the edit means one line of the edited document to be.
    expect: Expect,
}

/// The line an edit puts in place, and what it must be read as.
enum Expect {
    /// Nothing beyond the checks of every edit.
    Nothing,
    /// The line of this index in the edited document is a typed node under the node of the
    /// snapshot line `parent` (`None`: at file level); a `uses` line when `uses` is set.
    Placed {
        line: usize,
        parent: Option<usize>,
        uses: bool,
    },
    /// The line of this index has the arguments it had in the snapshot and one more after
    /// them, named `name`.
    OneMoreArgument { line: usize, name: Name },
}

/// A snapshot, its script, and what the edits look up in them.
struct View<'a> {
    document: &'a TextDocument,
    script: &'a Script,
    entries: Vec<Entry<'a>>,
    /// The entry of each node line, by line index.
    entry_at: HashMap<usize, usize>,
    indices: HashMap<LineId, usize>,
    /// The node line each comment line belongs to, by line index (section 22).
    owners: Vec<Option<usize>>,
    /// The number of spaces of one level: the file's unit, 2 when the file has none.
    unit: usize,
}

impl<'a> View<'a> {
    fn new(document: &'a TextDocument, script: &'a Script) -> View<'a> {
        let entries = entries(script, document);
        let entry_at = entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| entry.line.map(|line| (line, index)))
            .collect();
        View {
            document,
            script,
            entries,
            entry_at,
            indices: line_indices(document),
            owners: owners(document),
            unit: script.indent_unit.unwrap_or(2),
        }
    }

    fn id(&self, line: usize) -> Option<LineId> {
        self.document.lines().get(line).map(|line| line.id)
    }

    fn line_count(&self) -> usize {
        self.document.lines().len()
    }

    /// The index of a line of the snapshot.
    fn index_of(&self, id: LineId) -> Result<usize, EditRefusal> {
        self.indices
            .get(&id)
            .copied()
            .ok_or(EditRefusal::UnknownLine)
    }

    /// The entry of the node of a line.
    fn entry_of(&self, id: LineId) -> Result<usize, EditRefusal> {
        let line = self.index_of(id)?;
        self.entry_at
            .get(&line)
            .copied()
            .ok_or(EditRefusal::NotANode)
    }

    /// The entry of a node the edit changes: not a broken line, not a line under one.
    fn typed_entry(&self, id: LineId) -> Result<usize, EditRefusal> {
        let entry = self.entry_of(id)?;
        if is_broken(&self.entries[entry].node.kind) {
            return Err(EditRefusal::BrokenContext);
        }
        Ok(entry)
    }

    /// The line index of an entry found through `entry_at`, which holds only entries whose
    /// line is one of the snapshot.
    fn line_of(&self, entry: usize) -> Result<usize, EditRefusal> {
        self.entries[entry].line.ok_or(EditRefusal::UnknownLine)
    }

    /// The first and the last line index of the block of an entry (section 22).
    fn block(&self, entry: usize) -> (usize, usize) {
        let node_line = self.entries[entry].line.unwrap_or(0);
        let mut first = node_line;
        while first > 0 && self.owners.get(first - 1) == Some(&Some(node_line)) {
            first -= 1;
        }
        let last = self.entries[self.entries[entry].last]
            .line
            .unwrap_or(node_line);
        (first, last)
    }

    /// Whether the subtree of an entry holds a broken line or a line under one.
    fn subtree_is_broken(&self, entry: usize) -> bool {
        self.entries[entry..=self.entries[entry].last]
            .iter()
            .any(|entry| is_broken(&entry.node.kind))
    }

    /// Every snapshot line, in its place.
    fn identity(&self) -> Vec<Option<usize>> {
        (0..self.line_count()).map(Some).collect()
    }

    /// The ending a new line at the boundary `place` takes from its neighbour: the nearest
    /// line above that has one, or the line below at the top of the file; LF when no line
    /// has one.
    fn neighbour_ending(&self, place: usize) -> &'static str {
        let lines = self.document.lines();
        let above = lines[..place.min(lines.len())]
            .iter()
            .rev()
            .map(|line| line.ending)
            .find(|ending| *ending != LineEnding::None);
        let below = lines
            .get(place)
            .map(|line| line.ending)
            .filter(|ending| *ending != LineEnding::None);
        ending_text(above.or(below).unwrap_or(LineEnding::Lf))
    }

    /// The patch that puts whole lines in at the line boundary `place` (before the line of
    /// that index, or at the end for the number of lines), each line as its content and its
    /// ending. A byte order mark stays first. At the end of a document whose last line has no
    /// ending, each new line's ending goes before it instead, so the document still ends
    /// without one.
    fn insert_lines(&self, place: usize, new: &[(String, &'static str)]) -> Patch {
        let lines = self.document.lines();
        let end = self.document.as_str().len();
        let open_end = lines
            .last()
            .is_some_and(|line| line.ending == LineEnding::None);
        let mut text = String::new();
        if place >= lines.len() && open_end {
            for (content, ending) in new {
                text.push_str(ending);
                text.push_str(content);
            }
        } else {
            for (content, ending) in new {
                text.push_str(content);
                text.push_str(ending);
            }
        }
        let at = match lines.get(place) {
            Some(line) if place == 0 => line.content.start,
            Some(line) => line.range.start,
            None => end,
        };
        Patch {
            range: ByteRange { start: at, end: at },
            text,
        }
    }

    /// The patch that takes the whole lines `first..=last` out. A byte order mark stays; when
    /// the last of them is the last line of the document and has no ending, the ending of the
    /// line above goes with them, so the document still ends without one.
    fn remove_lines(&self, first: usize, last: usize) -> Patch {
        let lines = self.document.lines();
        let end = lines[last].range.end;
        let start = if lines[last].ending == LineEnding::None && first > 0 {
            lines[first - 1].content.end
        } else if first == 0 {
            lines[0].content.start
        } else {
            lines[first].range.start
        };
        Patch {
            range: ByteRange { start, end },
            text: String::new(),
        }
    }

    fn replace_token(&self, range: ByteRange, text: &str) -> Result<Change, EditRefusal> {
        if text.contains(['\r', '\n']) {
            return Err(EditRefusal::NotOneLine);
        }
        if range.start > range.end || self.document.text(range).is_none() {
            return Err(EditRefusal::NotOneLine);
        }
        let line = self
            .document
            .lines()
            .iter()
            .position(|line| line.content.start <= range.start && range.end <= line.content.end)
            .ok_or(EditRefusal::NotOneLine)?;
        if let Some(&entry) = self.entry_at.get(&line)
            && is_broken(&self.entries[entry].node.kind)
        {
            return Err(EditRefusal::BrokenContext);
        }
        Ok(Change {
            patches: vec![Patch {
                range,
                text: text.to_owned(),
            }],
            origin: self.identity(),
            reindented: Vec::new(),
            expect: Expect::Nothing,
        })
    }

    fn add_argument(&self, id: LineId, name: &Name, value: &str) -> Result<Change, EditRefusal> {
        if value.contains(['\r', '\n']) {
            return Err(EditRefusal::NotOneLine);
        }
        let entry = self.typed_entry(id)?;
        let node = self.entries[entry].node;
        if arguments_of(&node.kind).is_none() {
            return Err(EditRefusal::PlaceNotAllowed);
        }
        let at = node.range.end;
        Ok(Change {
            patches: vec![Patch {
                range: ByteRange { start: at, end: at },
                text: format!(" {}={value}", name.as_str()),
            }],
            origin: self.identity(),
            reindented: Vec::new(),
            expect: Expect::OneMoreArgument {
                line: self.line_of(entry)?,
                name: name.clone(),
            },
        })
    }

    /// The indentation of the children of a line: its own and one unit.
    fn child_indentation(&self, parent_line: usize) -> String {
        let indentation = self
            .document
            .lines()
            .get(parent_line)
            .map(|line| indentation_text(self.document, line))
            .unwrap_or_default();
        format!("{indentation}{}", " ".repeat(self.unit))
    }

    fn insert_root(&self, at: ChildPlace, text: &str) -> Result<Change, EditRefusal> {
        if text.contains(['\r', '\n']) {
            return Err(EditRefusal::NotOneLine);
        }
        let place = match at {
            ChildPlace::First | ChildPlace::Last if self.document.as_str() == "\u{feff}" => 0,
            ChildPlace::First => self
                .entries
                .iter()
                .position(|e| e.parent.is_none())
                .map(|index| self.block(index).0)
                .unwrap_or(self.line_count()),
            ChildPlace::Last => self.move_place(None, None)?,
            ChildPlace::Before(id) | ChildPlace::After(id) => {
                let entry = self.typed_entry(id)?;
                if self.entries[entry].parent.is_some() {
                    return Err(EditRefusal::PlaceNotAllowed);
                }
                let (first, last) = self.block(entry);
                if at == ChildPlace::Before(id) {
                    first
                } else {
                    last + 1
                }
            }
        };
        Ok(self.inserted(
            place,
            text.to_owned(),
            Expect::Placed {
                line: place,
                parent: None,
                uses: false,
            },
        ))
    }

    fn duplicate_block(
        &self,
        node: LineId,
        name: Option<&str>,
        id: Option<&Name>,
    ) -> Result<Change, EditRefusal> {
        let entry = self.typed_entry(node)?;
        if self.subtree_is_broken(entry) {
            return Err(EditRefusal::BrokenContext);
        }
        let (first, last) = self.block(entry);
        let place = last + 1;
        let lines = self.document.lines();
        let mut text = String::new();
        // At an unterminated EOF the boundary needs an ending. Keep the copy
        // unterminated too. Mixed endings inside the block stay byte-exact.
        if lines[last].ending == LineEnding::None {
            text.push_str(self.neighbour_ending(place));
        }
        let slice = ByteRange {
            start: lines[first].content.start,
            end: lines[last].range.end,
        };
        let mut copy = self
            .document
            .text(slice)
            .ok_or(EditRefusal::UnknownLine)?
            .to_owned();
        let node = self.entries[entry].node;
        if let Some(name) = name {
            if name.trim().is_empty() || name.contains(['\r', '\n']) {
                return Err(EditRefusal::NotOneLine);
            }
            let range = match &node.kind {
                NodeKind::Test(title) => title.range,
                NodeKind::Group(group) if Name::new(name).is_some() => group.range,
                _ => return Err(EditRefusal::PlaceNotAllowed),
            };
            if let Some(id) = id {
                let old = node
                    .children
                    .iter()
                    .find_map(|n| match &n.kind {
                        NodeKind::Id(old) => Some(old.range),
                        _ => None,
                    })
                    .ok_or(EditRefusal::PlaceNotAllowed)?;
                copy.replace_range(old.start - slice.start..old.end - slice.start, id.as_str());
            }
            copy.replace_range(range.start - slice.start..range.end - slice.start, name);
        }
        text.push_str(&copy);
        let at = lines[last].range.end;
        let mut origin = self.identity();
        origin.splice(place..place, std::iter::repeat_n(None, place - first));
        let parent = self.entries[entry]
            .parent
            .map(|p| self.line_of(p))
            .transpose()?;
        Ok(Change {
            patches: vec![Patch {
                range: ByteRange { start: at, end: at },
                text,
            }],
            origin,
            reindented: Vec::new(),
            expect: Expect::Placed {
                line: place + self.line_of(entry)? - first,
                parent,
                uses: false,
            },
        })
    }

    fn insert_child(
        &self,
        parent: LineId,
        at: ChildPlace,
        text: &str,
    ) -> Result<Change, EditRefusal> {
        if text.contains(['\r', '\n']) {
            return Err(EditRefusal::NotOneLine);
        }
        let parent_entry = self.typed_entry(parent)?;
        let parent_line = self.line_of(parent_entry)?;
        let place = match at {
            ChildPlace::First => parent_line + 1,
            ChildPlace::Last => self.block(parent_entry).1 + 1,
            ChildPlace::Before(child) | ChildPlace::After(child) => {
                let child = self.entry_of(child)?;
                if self.entries[child].parent != Some(parent_entry) {
                    return Err(EditRefusal::PlaceNotAllowed);
                }
                let (first, last) = self.block(child);
                if matches!(at, ChildPlace::Before(_)) {
                    first
                } else {
                    last + 1
                }
            }
        };
        let content = format!("{}{text}", self.child_indentation(parent_line));
        Ok(self.inserted(
            place,
            content,
            Expect::Placed {
                line: place,
                parent: Some(parent_line),
                uses: false,
            },
        ))
    }

    fn insert_uses(&self, type_name: &TypeName, role: &Name) -> Result<Change, EditRefusal> {
        let roots: Vec<usize> = (0..self.entries.len())
            .filter(|&entry| self.entries[entry].parent.is_none())
            .collect();
        let last_uses = roots.iter().rev().find(|&&entry| {
            matches!(
                self.entries[entry].node.kind,
                NodeKind::Uses(_) | NodeKind::Import(_)
            )
        });
        let place = match last_uses {
            Some(&entry) => self.block(entry).1 + 1,
            None => {
                // After the `hbt` line when it is the first node line, then after the comment
                // lines that follow from there.
                let mut place = match roots.first() {
                    Some(&entry)
                        if matches!(self.entries[entry].node.kind, NodeKind::Version(_)) =>
                    {
                        self.line_of(entry)? + 1
                    }
                    _ => 0,
                };
                let lines = self.document.lines();
                while lines
                    .get(place)
                    .is_some_and(|line| shape(self.document, line) == Shape::Comment)
                {
                    place += 1;
                }
                place
            }
        };
        let content = format!("uses {} {}", type_name.as_str(), role.as_str());
        Ok(self.inserted(
            place,
            content,
            Expect::Placed {
                line: place,
                parent: None,
                uses: true,
            },
        ))
    }

    /// One new line at the boundary `place`, with the ending of its neighbour.
    fn inserted(&self, place: usize, content: String, expect: Expect) -> Change {
        let ending = self.neighbour_ending(place);
        let mut origin = self.identity();
        origin.insert(place.min(origin.len()), None);
        Change {
            patches: vec![self.insert_lines(place, &[(content, ending)])],
            origin,
            reindented: Vec::new(),
            expect,
        }
    }

    fn remove_block(&self, node: LineId) -> Result<Change, EditRefusal> {
        let entry = self.typed_entry(node)?;
        if self.subtree_is_broken(entry) {
            return Err(EditRefusal::BrokenContext);
        }
        let (first, last) = self.block(entry);
        let origin = (0..self.line_count())
            .filter(|line| *line < first || *line > last)
            .map(Some)
            .collect();
        Ok(Change {
            patches: vec![self.remove_lines(first, last)],
            origin,
            reindented: Vec::new(),
            expect: Expect::Nothing,
        })
    }

    /// The boundary a block moves to: before the block of `before`, or after the subtree of
    /// the parent (after the last block of the file at file level).
    fn move_place(
        &self,
        parent: Option<usize>,
        before: Option<LineId>,
    ) -> Result<usize, EditRefusal> {
        if let Some(before) = before {
            let before = self.entry_of(before)?;
            if self.entries[before].parent != parent {
                return Err(EditRefusal::PlaceNotAllowed);
            }
            return Ok(self.block(before).0);
        }
        let last = match parent {
            Some(parent) => Some(parent),
            None => (0..self.entries.len())
                .rev()
                .find(|&entry| self.entries[entry].parent.is_none()),
        };
        Ok(match last {
            Some(entry) => self.block(entry).1 + 1,
            None => self.line_count(),
        })
    }

    fn move_block(
        &self,
        node: LineId,
        parent: Option<LineId>,
        before: Option<LineId>,
    ) -> Result<Change, EditRefusal> {
        let entry = self.typed_entry(node)?;
        if self.subtree_is_broken(entry) {
            return Err(EditRefusal::BrokenContext);
        }
        let node_line = self.line_of(entry)?;
        let parent_entry = match parent {
            Some(parent) => {
                let parent = self.typed_entry(parent)?;
                if (entry..=self.entries[entry].last).contains(&parent) {
                    return Err(EditRefusal::PlaceNotAllowed);
                }
                Some(parent)
            }
            None => None,
        };
        let parent_line = match parent_entry {
            Some(parent) => Some(self.line_of(parent)?),
            None => None,
        };
        let place = self.move_place(parent_entry, before)?;
        let (first, last) = self.block(entry);
        let lines = self.document.lines();
        let head = indentation(self.document, &lines[node_line]);
        let old_width = head.end - head.start;
        let new_width = parent_line.map_or(0, |line| self.child_indentation(line).len());
        // The moved lines with their new leading spaces; a blank line stays as it is.
        let mut moved = Vec::new();
        let mut reindented = Vec::new();
        for (index, line) in lines.iter().enumerate().take(last + 1).skip(first) {
            let content = self.document.text(line.content).unwrap_or_default();
            let new = match shape(self.document, line) {
                Shape::Blank => content.to_owned(),
                Shape::Comment | Shape::Node => shifted(content, old_width, new_width),
            };
            if new != content {
                reindented.push(index);
            }
            moved.push((index, new));
        }
        let expect = |line: usize| Expect::Placed {
            line,
            parent: parent_line,
            uses: false,
        };
        if place == first || place == last + 1 {
            // The block stays where it is: only the leading spaces of its lines change.
            let patches = moved
                .iter()
                .filter(|(index, _)| reindented.contains(index))
                .map(|(index, new)| Patch {
                    range: indentation(self.document, &lines[*index]),
                    text: new[..new.len() - new.trim_start_matches([' ', '\t']).len()].to_owned(),
                })
                .collect();
            return Ok(Change {
                patches,
                origin: self.identity(),
                reindented,
                expect: expect(node_line),
            });
        }
        let mut new_lines: Vec<(String, &'static str)> = moved
            .into_iter()
            .map(|(index, content)| (content, ending_text(lines[index].ending)))
            .collect();
        // The last line of the document has no ending. When it moves up, the ending of the
        // line above the block goes with it (`remove_lines`).
        if let Some(moved_last) = new_lines.last_mut()
            && moved_last.1.is_empty()
            && first > 0
        {
            moved_last.1 = ending_text(lines[first - 1].ending);
        }
        let rest: Vec<usize> = (0..self.line_count())
            .filter(|line| *line < first || *line > last)
            .collect();
        let at = rest.partition_point(|line| *line < place);
        let mut origin: Vec<Option<usize>> = rest[..at].iter().copied().map(Some).collect();
        origin.extend((first..=last).map(Some));
        origin.extend(rest[at..].iter().copied().map(Some));
        Ok(Change {
            patches: vec![
                self.insert_lines(place, &new_lines),
                self.remove_lines(first, last),
            ],
            origin,
            reindented,
            expect: expect(at + (node_line - first)),
        })
    }

    /// Checks a planned edit on the document it gives, and finds the comment lines whose
    /// owner changes.
    fn check(&self, change: Change) -> Result<EditPlan, EditRefusal> {
        self.check_with_draft(change, None)
    }
    fn check_with_draft(
        &self,
        change: Change,
        draft_line: Option<usize>,
    ) -> Result<EditPlan, EditRefusal> {
        let mut patches = change.patches;
        patches.sort_by_key(|patch| (patch.range.start, patch.range.end));
        let text = applied(self.document.as_str(), &patches);
        // The edited text is a `String`, so it is UTF-8 and this refusal does not occur.
        let after =
            TextDocument::parse(text.as_bytes()).map_err(|_| EditRefusal::PlaceNotAllowed)?;
        let script = parse(&after);
        let mut origin = change.origin;
        // A blank line that ends up last without an ending is no line (`remove_lines`).
        origin.truncate(after.lines().len());
        let after_view = View::new(&after, &script);
        self.check_lines(&after_view, &origin)?;
        self.check_expected(&after_view, &origin, &change.expect)?;
        self.check_findings(&after_view, &origin, draft_line)?;
        let reparented = self.reparented(&after_view, &origin);
        let ids = |lines: Vec<usize>| -> Vec<LineId> {
            lines.into_iter().filter_map(|line| self.id(line)).collect()
        };
        Ok(EditPlan {
            patches,
            reparented: ids(reparented),
            reindented: ids(change.reindented),
        })
    }

    /// A line that was a typed node does not come to stand under a broken line
    /// (`BrokenContext`) and is not broken itself (`PlaceNotAllowed`).
    fn check_lines(&self, after: &View, origin: &[Option<usize>]) -> Result<(), EditRefusal> {
        for (line, from) in origin.iter().enumerate() {
            let Some(before) = from.and_then(|from| self.entry_at.get(&from)) else {
                continue;
            };
            if is_broken(&self.entries[*before].node.kind) {
                continue;
            }
            match after
                .entry_at
                .get(&line)
                .map(|&entry| &after.entries[entry].node.kind)
            {
                Some(NodeKind::Uninterpreted) => return Err(EditRefusal::BrokenContext),
                Some(NodeKind::Broken) => return Err(EditRefusal::PlaceNotAllowed),
                _ => {}
            }
        }
        Ok(())
    }

    /// The line the edit puts in place is what the edit means it to be.
    fn check_expected(
        &self,
        after: &View,
        origin: &[Option<usize>],
        expect: &Expect,
    ) -> Result<(), EditRefusal> {
        match expect {
            Expect::Nothing => Ok(()),
            Expect::Placed { line, parent, uses } => {
                let Some(&entry) = after.entry_at.get(line) else {
                    return Err(EditRefusal::PlaceNotAllowed);
                };
                let entry = &after.entries[entry];
                match entry.node.kind {
                    NodeKind::Uninterpreted => return Err(EditRefusal::BrokenContext),
                    NodeKind::Broken => return Err(EditRefusal::PlaceNotAllowed),
                    NodeKind::Uses(_) => {}
                    _ if *uses => return Err(EditRefusal::PlaceNotAllowed),
                    _ => {}
                }
                // The parent as a snapshot line: `None` at file level, `Some(None)` for a
                // parent that is a new line.
                let under = entry.parent.map(|parent| {
                    after.entries[parent]
                        .line
                        .and_then(|line| origin.get(line).copied().flatten())
                });
                if under == parent.map(Some) {
                    Ok(())
                } else {
                    Err(EditRefusal::PlaceNotAllowed)
                }
            }
            Expect::OneMoreArgument { line, name } => {
                let had = self
                    .entry_at
                    .get(line)
                    .and_then(|&entry| arguments_of(&self.entries[entry].node.kind));
                let has = after
                    .entry_at
                    .get(line)
                    .and_then(|&entry| arguments_of(&after.entries[entry].node.kind));
                match (had, has) {
                    (Some(had), Some(has))
                        if has.len() == had.len() + 1
                            && has.last().is_some_and(|added| added.name.value == *name) =>
                    {
                        Ok(())
                    }
                    _ => Err(EditRefusal::PlaceNotAllowed),
                }
            }
        }
    }

    /// Every finding of the edited document stands on a line that comes from the snapshot
    /// and had a finding of that kind there, counted per line and kind.
    fn check_findings(
        &self,
        after: &View,
        origin: &[Option<usize>],
        draft_line: Option<usize>,
    ) -> Result<(), EditRefusal> {
        let mut had: HashMap<(usize, &str), usize> = HashMap::new();
        for diagnostic in &self.script.diagnostics {
            if let Some(line) = line_at(self.document, diagnostic.range.start) {
                *had.entry((line, diagnostic.kind.0)).or_default() += 1;
            }
        }
        for diagnostic in &after.script.diagnostics {
            // Authoring an empty body is a visible draft until its first child is added.
            let location = line_at(after.document, diagnostic.range.start);
            if location.is_some()
                && location == draft_line
                && matches!(diagnostic.kind.0, "empty-block" | "empty-window")
            {
                continue;
            }
            let from = location.and_then(|line| origin.get(line).copied().flatten());
            let left = from.and_then(|from| had.get_mut(&(from, diagnostic.kind.0)));
            match left {
                Some(count) if *count > 0 => *count -= 1,
                _ => return Err(EditRefusal::PlaceNotAllowed),
            }
        }
        Ok(())
    }

    /// The snapshot's comment lines that are comment lines after the edit too and whose
    /// owning node is another one after it: a node from another snapshot line, a new line,
    /// or none where there was one, or one where there was none.
    fn reparented(&self, after: &View, origin: &[Option<usize>]) -> Vec<usize> {
        let mut reparented = Vec::new();
        for (line, from) in origin.iter().enumerate() {
            let Some(from) = *from else { continue };
            let is_comment = |view: &View, index: usize| {
                view.document
                    .lines()
                    .get(index)
                    .is_some_and(|line| shape(view.document, line) == Shape::Comment)
            };
            if !(is_comment(self, from) && is_comment(after, line)) {
                continue;
            }
            let owner_after = after
                .owners
                .get(line)
                .copied()
                .flatten()
                .map(|owner| origin.get(owner).copied().flatten());
            let owner_before = self.owners.get(from).copied().flatten().map(Some);
            if owner_after != owner_before {
                reparented.push(from);
            }
        }
        reparented.sort_unstable();
        reparented
    }
}

/// The arguments an `AddArgument` adds to: those of an action, `call`, `start`, `update` or
/// argument line, or those of the source of a condition line or `let` line that reads with arguments.
fn arguments_of(kind: &NodeKind) -> Option<&[Argument]> {
    fn of_source(operand: &Operand) -> Option<&[Argument]> {
        match operand {
            Operand::Reading { args, .. } => Some(args),
            Operand::Call(call) => Some(&call.args),
            _ => None,
        }
    }
    match kind {
        NodeKind::Action(action) => Some(&action.args),
        NodeKind::Call(call) => Some(&call.args),
        NodeKind::Start(start) => Some(&start.args),
        NodeKind::Update(update) => Some(&update.args),
        NodeKind::ArgumentLine(args) => Some(args),
        NodeKind::Expect(judge)
        | NodeKind::Always(judge)
        | NodeKind::Never(judge)
        | NodeKind::Then(judge) => of_source(&judge.condition.left),
        NodeKind::Watch { condition, .. } | NodeKind::WaitUntil { condition, .. } => {
            of_source(&condition.left)
        }
        NodeKind::Let { source, .. } => of_source(source),
        _ => None,
    }
}

/// The content with its leading spaces moved from `old` to `new` columns: spaces are put in
/// front, or taken from the front as far as there are spaces to take.
fn shifted(content: &str, old: usize, new: usize) -> String {
    if new >= old {
        return format!("{}{content}", " ".repeat(new - old));
    }
    let spaces = content.bytes().take_while(|byte| *byte == b' ').count();
    content[spaces.min(old - new)..].to_owned()
}

/// The text the patches give. The patches are in document order and do not overlap.
pub(crate) fn applied(text: &str, patches: &[Patch]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for patch in patches {
        out.push_str(text.get(at..patch.range.start).unwrap_or_default());
        out.push_str(&patch.text);
        at = patch.range.end.max(at);
    }
    out.push_str(text.get(at..).unwrap_or_default());
    out
}

/// The index of the line whose range holds `offset`.
fn line_at(document: &TextDocument, offset: usize) -> Option<usize> {
    let lines = document.lines();
    lines
        .partition_point(|line| line.range.start <= offset)
        .checked_sub(1)
}
