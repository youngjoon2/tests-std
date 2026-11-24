//! Parser-owned line membership, used for both grouping and checking partial applications.
use super::Owners;
use hbs_schema::{Tree, TreeKind, TreeTable};
use hbs_script::{Node, NodeKind, Script, review_blocks};
use hbs_text::{ByteRange, ChangedLines, TextDocument};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug, Eq, PartialEq)]
enum Part {
    Key(String),
    Element(usize),
    Block(Vec<u8>, usize),
}

#[derive(Clone, Debug)]
pub(in crate::review) struct Block {
    header: ByteRange,
    whole: ByteRange,
}
#[derive(Clone, Debug)]
pub(crate) struct Layout {
    spans: Vec<ByteRange>,
    blocks: Vec<Block>,
    paths: Vec<Option<Arc<[Part]>>>,
}
impl Layout {
    fn new(doc: &TextDocument) -> Self {
        Self {
            spans: vec![],
            blocks: vec![],
            paths: vec![None; doc.lines().len()],
        }
    }
    fn mark(&mut self, doc: &TextDocument, span: ByteRange, path: &[Part]) {
        let lines = doc.lines();
        let first = lines.partition_point(|l| l.range.end <= span.start);
        let end = lines.partition_point(|l| l.content.start < span.end);
        if first < end {
            self.paths[first..end].fill(Some(Arc::from(path)));
        }
    }
    pub(crate) fn script(doc: &TextDocument, parsed: &Script) -> Self {
        let mut result = Self::new(doc);
        for (line, whole) in review_blocks(doc, parsed) {
            if let Some(line) = doc.line(line) {
                result.blocks.push(Block {
                    header: line.content,
                    whole,
                });
                result.spans.push(whole);
            }
        }
        result.nodes(doc, &parsed.nodes, &mut vec![]);
        result
    }
    fn nodes(&mut self, doc: &TextDocument, nodes: &[Node], path: &mut Vec<Part>) {
        let mut occurrences = BTreeMap::<&[u8], usize>::new();
        for node in nodes {
            let block = !node.children.is_empty()
                || matches!(
                    node.kind,
                    NodeKind::Test(_)
                        | NodeKind::Group(_)
                        | NodeKind::Step(_)
                        | NodeKind::Setup
                        | NodeKind::Teardown
                );
            if block {
                let key = &doc.as_bytes()[node.range.start..node.range.end];
                let index = occurrences.entry(key).or_default();
                path.push(Part::Block(key.to_vec(), *index));
                *index += 1;
            }
            self.mark(doc, node.range, path);
            if block {
                self.nodes(doc, &node.children, path);
                path.pop();
            }
        }
    }
    pub(crate) fn table(doc: &TextDocument, tree: &Tree) -> Self {
        let mut result = Self::new(doc);
        result.entries(doc, &tree.root, &mut vec![]);
        result.blocks.sort_by_key(|b| b.header.start);
        let mut end = doc.as_bytes().len();
        for block in result.blocks.iter_mut().rev() {
            block.whole.end = end;
            end = block.header.start;
        }
        result
    }
    fn header(&mut self, doc: &TextDocument, table: &TreeTable, path: &[Part]) {
        let range = table.range;
        self.mark(doc, range, path);
        self.spans.push(range);
        self.blocks.push(Block {
            header: range,
            whole: range,
        });
    }
    fn entries(&mut self, doc: &TextDocument, table: &TreeTable, path: &mut Vec<Part>) {
        for entry in &table.entries {
            path.push(Part::Key(entry.key.clone()));
            let value = &entry.value;
            let written = &doc.as_bytes()[value.range.start..value.range.end];
            match &value.kind {
                TreeKind::Table(child) if !written.starts_with(b"{") => {
                    if written.starts_with(b"[") {
                        self.header(doc, child, path);
                    }
                    self.entries(doc, child, path);
                }
                TreeKind::Array(elements)
                    if written.starts_with(b"[[")
                        && elements.first().is_some_and(|v| {
                            v.range == value.range && matches!(v.kind, TreeKind::Table(_))
                        }) =>
                {
                    for (index, item) in elements.iter().enumerate() {
                        if let TreeKind::Table(child) = &item.kind {
                            path.push(Part::Element(index));
                            self.header(doc, child, path);
                            self.entries(doc, child, path);
                            path.pop();
                        }
                    }
                }
                _ => {
                    let span = ByteRange {
                        start: entry.key_range.start.min(value.range.start),
                        end: entry.key_range.end.max(value.range.end),
                    };
                    self.spans.push(span);
                    self.mark(doc, span, path);
                }
            }
            path.pop();
        }
    }
    pub(super) fn owners(
        &self,
        doc: &TextDocument,
        gaps: &[ChangedLines],
        side: impl Fn(&ChangedLines) -> ByteRange,
    ) -> Owners {
        let mut spans = self.spans.clone();
        let mut changed = Vec::new();
        for block in &self.blocks {
            let i = gaps.partition_point(|g| side(g).end <= block.header.start);
            if gaps.get(i).is_some_and(|g| {
                let r = side(g);
                r.start < r.end && r.start < block.header.end
            }) {
                changed.push(block.whole);
            }
        }
        // A changed enclosing header and all the changed lines it owns form one decision.
        changed.sort_by_key(|span| span.end - span.start);
        spans.extend(changed);
        Owners::new(doc.lines(), &spans)
    }
    /// Compare the actual parser ownership of every selected result line with its
    /// ownership in the complete proposal. Skipped inserts/deletes shift byte offsets.
    pub(crate) fn agrees(
        &self,
        doc: &TextDocument,
        target: &Layout,
        proposed: &TextDocument,
        changes: &[ChangedLines],
    ) -> bool {
        let mut old_cursor = 0;
        let mut new_cursor = 0;
        for change in changes {
            let start = new_cursor + (change.before.start - old_cursor);
            let bytes = change.after.end - change.after.start;
            if bytes != 0 {
                let lines = |doc: &TextDocument, begin: usize, end: usize| {
                    doc.lines().partition_point(|l| l.range.end <= begin)
                        ..doc.lines().partition_point(|l| l.range.start < end)
                };
                if self.paths[lines(doc, start, start + bytes)]
                    != target.paths[lines(proposed, change.after.start, change.after.end)]
                {
                    return false;
                }
            }
            old_cursor = change.before.end;
            new_cursor = start + bytes;
        }
        true
    }
}
