//! The lines of a document as the tools of this crate see them (`hbs_script.md` 22): what a
//! line is by its text, which comment lines belong to which node, and the nodes of a script in
//! line order with their parents and subtrees.
//!
//! Everything here reads the given snapshot and the script given with it, and answers `None`
//! where a line id or a range is not one of that snapshot, so a script of another document
//! never makes a walk index past the end.

use std::collections::HashMap;

use hbs_text::{ByteRange, Line, LineEnding, LineId, TextDocument};

use crate::node::{Node, NodeKind, Script};

/// What a line is by its text alone (section 3.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// Nothing after the indentation.
    Blank,
    /// `#` right after the indentation.
    Comment,
    /// Anything else: a line that is one node of the script.
    Node,
}

/// The indentation of a line: the longest run of U+0020 and U+0009 at the start of its
/// content.
pub(crate) fn indentation(document: &TextDocument, line: &Line) -> ByteRange {
    let content = document.text(line.content).unwrap_or_default();
    let width = content
        .bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count();
    ByteRange {
        start: line.content.start,
        end: line.content.start + width,
    }
}

/// The indentation of a line as text.
pub(crate) fn indentation_text<'d>(document: &'d TextDocument, line: &Line) -> &'d str {
    document
        .text(indentation(document, line))
        .unwrap_or_default()
}

/// What the line is by its text.
pub(crate) fn shape(document: &TextDocument, line: &Line) -> Shape {
    let rest = ByteRange {
        start: indentation(document, line).end,
        end: line.content.end,
    };
    match document.text(rest).unwrap_or_default().as_bytes().first() {
        None => Shape::Blank,
        Some(b'#') => Shape::Comment,
        Some(_) => Shape::Node,
    }
}

/// The bytes of a line ending.
pub(crate) fn ending_text(ending: LineEnding) -> &'static str {
    match ending {
        LineEnding::None => "",
        LineEnding::Lf => "\n",
        LineEnding::CrLf => "\r\n",
    }
}

/// The node line each comment line belongs to (section 22), by line index; `None` for a
/// comment line that belongs to no node and for every line that is not a comment line.
///
/// A comment line belongs to the node line right under it when every line between them is a
/// comment line and all of them have exactly the indentation of the node line. A blank line,
/// or a comment line of another indentation, ends the run.
pub(crate) fn owners(document: &TextDocument) -> Vec<Option<usize>> {
    let lines = document.lines();
    let mut owners = vec![None; lines.len()];
    let mut below: Option<(usize, &str)> = None;
    for (index, line) in lines.iter().enumerate().rev() {
        let indentation = indentation_text(document, line);
        match shape(document, line) {
            Shape::Node => below = Some((index, indentation)),
            Shape::Blank => below = None,
            Shape::Comment => match below {
                Some((owner, under)) if under == indentation => owners[index] = Some(owner),
                _ => below = None,
            },
        }
    }
    owners
}

/// The index of each line id in the lines of the snapshot.
pub(crate) fn line_indices(document: &TextDocument) -> HashMap<LineId, usize> {
    document
        .lines()
        .iter()
        .enumerate()
        .map(|(index, line)| (line.id, index))
        .collect()
}

/// One node of a script, in line order.
pub(crate) struct Entry<'s> {
    pub(crate) node: &'s Node,
    /// The entry of the parent; `None` for a node at file level.
    pub(crate) parent: Option<usize>,
    /// 0 at file level.
    pub(crate) depth: usize,
    /// The entry of the last node of the subtree (this entry when the node has no children):
    /// the subtree is the entries from this one to that one.
    pub(crate) last: usize,
    /// The index of the node's line in the snapshot; `None` when the id is not one of its
    /// lines.
    pub(crate) line: Option<usize>,
}

/// The nodes of a script as one list in line order: parents before children, from top to
/// bottom. The walk keeps its own stack, so it does not recurse over the depth of the file.
pub(crate) fn entries<'s>(script: &'s Script, document: &TextDocument) -> Vec<Entry<'s>> {
    let indices = line_indices(document);
    let mut all: Vec<Entry<'s>> = Vec::new();
    let mut stack: Vec<(&'s Node, Option<usize>, usize)> = script
        .nodes
        .iter()
        .rev()
        .map(|node| (node, None, 0))
        .collect();
    // The entries whose subtree is still open, deepest last.
    let mut open: Vec<usize> = Vec::new();
    while let Some((node, parent, depth)) = stack.pop() {
        let index = all.len();
        while open.last().is_some_and(|&entry| all[entry].depth >= depth) {
            if let Some(entry) = open.pop() {
                all[entry].last = index - 1;
            }
        }
        all.push(Entry {
            node,
            parent,
            depth,
            last: index,
            line: indices.get(&node.line).copied(),
        });
        open.push(index);
        stack.extend(
            node.children
                .iter()
                .rev()
                .map(|child| (child, Some(index), depth + 1)),
        );
    }
    let end = all.len().saturating_sub(1);
    for entry in open {
        all[entry].last = end;
    }
    all
}

/// Whether a node is one the parser could not read: a broken line, or a line under one.
pub(crate) fn is_broken(kind: &NodeKind) -> bool {
    matches!(kind, NodeKind::Broken | NodeKind::Uninterpreted)
}
