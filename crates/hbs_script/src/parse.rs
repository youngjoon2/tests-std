//! Reading a document into nodes (`hbs_script.md` 3, 4.1 to 4.3, 17 to 20).
//!
//! The lines are read from top to bottom, once. Each line that is neither blank nor a comment
//! becomes one node: first its place is found (section 4.2), then its head, whether its parent
//! takes it (19.1), and its form (18). The nodes are kept in a flat list with the indices of
//! their children and are put together into the tree at the end, so that no step recurses
//! over the depth of the file.

use std::collections::{BTreeMap, BTreeSet};

use hbs_schema::Diagnostic;
use hbs_text::{ByteRange, Line, LineId, TextDocument};

use crate::form::{self, Broken, Head, LineForm, TitleWord, Typed};
use crate::kind::{PlainKind, ScriptKind, diagnostic, window_not_attached};
use crate::node::{Keyword, MAX_DEPTH, Node, NodeKind, Script};
use crate::scan::{Pieces, Scan};

/// Reads a document. It has no failure: a line that cannot be read is a node with a
/// diagnostic, and no line is left out.
pub fn parse(document: &TextDocument) -> Script {
    let mut reader = Reader::new(document.as_str());
    for line in document.lines() {
        reader.line(line);
    }
    reader.finish()
}

/// A node before the tree is put together.
struct Pending {
    id: LineId,
    number: usize,
    range: ByteRange,
    kind: NodeKind,
    children: Vec<usize>,
    /// The section order among the children (section 19.2).
    order: Order,
}

/// A finding before the diagnostics are put in order (section 20).
enum Finding<'d> {
    /// A finding of a plain kind, which says the sentence of its kind: every kind but
    /// `window-not-attached`.
    Kind(PlainKind, ByteRange),
    /// `window-not-attached`, whose sentence names the line above the window by its head as
    /// written (`ign.close`, `call power_up`, `start uart.capture`): the line of design 6.9
    /// that `fixtures/s2/errors/boot.messages` fixes (S2-C decisions 31 item 3, 42).
    NotAttached { range: ByteRange, above: &'d str },
}

impl Finding<'_> {
    /// The start of the range, then the place of the kind in the table of section 20.
    fn order(&self) -> (usize, u8) {
        match self {
            Finding::Kind(kind, range) => (range.start, kind.kind().order()),
            Finding::NotAttached { range, .. } => {
                (range.start, ScriptKind::WindowNotAttached.order())
            }
        }
    }

    fn diagnostic(self) -> Diagnostic {
        match self {
            Finding::Kind(kind, range) => diagnostic(kind, range),
            Finding::NotAttached { range, above } => window_not_attached(range, above),
        }
    }
}

/// The binding head (section 4.2): the last `Broken` line, and its indentation.
struct Binder<'d> {
    indentation: &'d str,
    node: usize,
}

/// The section order of the children of one parent (sections 4.5 and 19.2).
#[derive(Default)]
struct Order {
    /// The largest number among the lines in their place.
    highest: Option<u8>,
    setup: bool,
    teardown: bool,
}

/// What a line looks like before its form is read: a title line (section 17.2) or a line of
/// code.
enum Shape {
    Title {
        word: TitleWord,
        /// From the keyword to the end of the content; the keyword alone for a `step` without
        /// a title.
        range: ByteRange,
        title: ByteRange,
    },
    Code {
        /// From the first token to the last one before the comment.
        range: ByteRange,
        scan: Scan,
    },
}

impl Shape {
    /// `start` is the first byte after the indentation, which is neither a space, a tab nor
    /// `#`, and `end` the end of the content.
    fn read(source: &str, start: usize, end: usize) -> Shape {
        let rest = &source[start..end];
        let word = rest.split(' ').next().unwrap_or(rest);
        if let Some(titled) = TitleWord::of(word) {
            let after_word = &rest[word.len()..];
            let spaces = after_word.len() - after_word.trim_start_matches(' ').len();
            let title = ByteRange {
                start: start + word.len() + spaces,
                end,
            };
            let range = if titled == TitleWord::Step && title.start == title.end {
                ByteRange {
                    start,
                    end: start + word.len(),
                }
            } else {
                ByteRange { start, end }
            };
            return Shape::Title {
                word: titled,
                range,
                title,
            };
        }
        Shape::code(source, start, end)
    }

    fn code(source: &str, start: usize, end: usize) -> Shape {
        let scan = Scan::read(source, start, end, true);
        let range = scan.code().unwrap_or(ByteRange { start, end: start });
        Shape::Code { range, scan }
    }

    /// Section 18.1: under a line that takes arguments, a line whose first token is a title
    /// keyword is an argument line when, read as a line of code, its first piece is a name
    /// and its second `=`: `step = 0.1V` (design 6.4, spaces around `=` are taken).
    fn under(self, source: &str, takes_arguments: bool) -> Shape {
        let Shape::Title { range, title, .. } = &self else {
            return self;
        };
        if !takes_arguments {
            return self;
        }
        let code = Shape::code(source, range.start, title.end);
        let Shape::Code { scan, .. } = &code else {
            return self;
        };
        let ranges = scan.pieces(source, None);
        let pieces = Pieces {
            source,
            ranges: &ranges,
            scan,
        };
        if pieces.argument_at(0) { code } else { self }
    }

    fn range(&self) -> ByteRange {
        match self {
            Shape::Title { range, .. } | Shape::Code { range, .. } => *range,
        }
    }
}

struct Reader<'d> {
    source: &'d str,
    unit: Option<usize>,
    pending: Vec<Pending>,
    roots: Vec<usize>,
    /// The open lines: the line of depth `k` at index `k`.
    chain: Vec<usize>,
    binder: Option<Binder<'d>>,
    /// The findings so far, with their kind for the order of section 20.
    findings: Vec<Finding<'d>>,
    /// Whether a line broken by a tab in its indentation has had the one finding of the file.
    tab_reported: bool,
    /// How many node lines came before this one.
    node_lines: usize,
    file_order: Order,
    /// The titles of the typed `test` lines so far.
    titles: BTreeSet<&'d str>,
    /// The names of the typed `id` lines so far.
    ids: BTreeSet<&'d str>,
    /// The comment lines so far whose indentation is spaces only: their line numbers, by the
    /// width of the indentation.
    comments: BTreeMap<usize, Vec<usize>>,
    /// The number of the last line, a comment line or a node line, with a tab in its
    /// indentation.
    last_tab_line: Option<usize>,
}

impl<'d> Reader<'d> {
    fn new(source: &'d str) -> Reader<'d> {
        Reader {
            source,
            unit: None,
            pending: Vec::new(),
            roots: Vec::new(),
            chain: Vec::new(),
            binder: None,
            findings: Vec::new(),
            tab_reported: false,
            node_lines: 0,
            file_order: Order::default(),
            titles: BTreeSet::new(),
            ids: BTreeSet::new(),
            comments: BTreeMap::new(),
            last_tab_line: None,
        }
    }

    fn line(&mut self, line: &Line) {
        let source = self.source;
        let content = &source[line.content.start..line.content.end];
        let width = content
            .bytes()
            .take_while(|byte| matches!(byte, b' ' | b'\t'))
            .count();
        let indentation = &content[..width];
        let rest = &content[width..];
        if rest.is_empty() {
            return;
        }
        let spaces_only = indentation.bytes().all(|byte| byte == b' ');
        // Section 4.1: the first line that is not blank and is indented by spaces only sets
        // the unit, a comment line too.
        if self.unit.is_none() && width > 0 && spaces_only {
            self.unit = Some(width);
        }
        let comment = rest.starts_with('#');
        if !spaces_only {
            self.last_tab_line = Some(line.number);
        }
        if comment || !spaces_only {
            self.close_from(indentation);
        }
        if comment {
            if spaces_only {
                self.comments.entry(width).or_default().push(line.number);
            }
            return;
        }
        let start = line.content.start + width;
        let shape = Shape::read(source, start, line.content.end);
        self.node_line(line, indentation, shape);
        self.node_lines += 1;
    }

    /// Section 4.2: the place of a node line, then its form.
    fn node_line(&mut self, line: &Line, indentation: &'d str, shape: Shape) {
        let range = shape.range();
        // 1. A line under the binding head: its indentation runs on from the head's, or it
        // has a tab where the head has none, so that it may stand under the head.
        if let Some(binder) = &self.binder {
            let deeper = indentation.starts_with(binder.indentation)
                && indentation.len() > binder.indentation.len();
            let unknown = indentation.contains('\t') && !binder.indentation.contains('\t');
            if deeper || unknown {
                let head = binder.node;
                self.push(Some(head), line, range, NodeKind::Uninterpreted);
                return;
            }
            self.binder = None;
        }
        // 2. A tab in the indentation: one finding per file.
        if indentation.contains('\t') {
            if !self.tab_reported {
                self.tab_reported = true;
                let start = line.content.start;
                let indentation_range = ByteRange {
                    start,
                    end: start + indentation.len(),
                };
                self.report(PlainKind::TabInIndent, indentation_range);
            }
            self.place_without_depth(line, indentation, range);
            return;
        }
        // 3. Not a multiple of the unit. An indented line here holds spaces only, so the unit
        // is set by this line at the latest.
        let width = indentation.len();
        let depth = match self.unit {
            _ if width == 0 => 0,
            Some(unit) if width.is_multiple_of(unit) => width / unit,
            _ => {
                self.report(PlainKind::IndentNotMultiple, range);
                self.place_without_depth(line, indentation, range);
                return;
            }
        };
        // 4. The depth closes the deeper lines; the parent is the line one level up. A comment
        // line or a tab line may have closed it already (`close_from`): then the line has lost
        // its parent and joins no block.
        self.chain.truncate(depth);
        if self.chain.len() < depth {
            let kind = if self.parent_became_a_comment(width - width / depth) {
                PlainKind::OrphanIndent
            } else {
                PlainKind::IndentJump
            };
            self.report(kind, range);
            self.place_without_depth(line, indentation, range);
            return;
        }
        let parent = self.chain.last().copied();
        let shape = shape.under(self.source, self.takes_arguments(parent));
        let range = shape.range();
        // Section 17.10: a line this deep is broken and binds the lines under it. It does not
        // enter the chain, so that no line under it gets a known depth: the tree is at most
        // `MAX_DEPTH + 1` levels deep under the file.
        if depth >= MAX_DEPTH {
            self.report(PlainKind::DepthLimit, range);
            let node = self.push(parent, line, range, NodeKind::Broken);
            self.binder = Some(Binder { indentation, node });
            return;
        }
        // 5. The head, the place and the form.
        match self.form(parent, &shape) {
            Ok(typed) => {
                self.typed_findings(parent, &typed, range);
                let node = self.push(parent, line, range, typed.kind);
                self.chain.push(node);
            }
            Err((kind, at)) => {
                self.report(kind, at);
                let node = self.push(parent, line, range, NodeKind::Broken);
                self.chain.push(node);
                self.binder = Some(Binder { indentation, node });
            }
        }
    }

    /// A `Broken` line whose depth is not known: the last child of the deepest open line, or
    /// of the file. The chain stays as it is, and the line binds the lines under it.
    fn place_without_depth(&mut self, line: &Line, indentation: &'d str, range: ByteRange) {
        let parent = self.chain.last().copied();
        let node = self.push(parent, line, range, NodeKind::Broken);
        self.binder = Some(Binder { indentation, node });
    }

    /// Section 4.2, rule 4 (design 6.2: a line whose line above became a comment or broke has
    /// lost its parent): a comment line, or a line with a tab in its indentation, closes the
    /// open lines that are not deeper than it, as a line in its place would have. A line after
    /// it that would have been the child of one of them has no parent. A tab counts as one unit
    /// of width, the width the batch fix gives it (section 24).
    fn close_from(&mut self, indentation: &str) {
        let depth = match self.unit {
            None if indentation.is_empty() => 0,
            None => 1,
            Some(unit) => {
                let tabs = indentation.bytes().filter(|&byte| byte == b'\t').count();
                (indentation.len() - tabs + tabs * unit).div_ceil(unit)
            }
        };
        self.chain.truncate(depth);
    }

    /// Section 4.3: between the deepest open line (or the start of the file) and this line
    /// stands a comment line indented by exactly `width` spaces, or a line with a tab in its
    /// indentation.
    fn parent_became_a_comment(&self, width: usize) -> bool {
        let after = self
            .chain
            .last()
            .map_or(0, |&node| self.pending[node].number);
        self.last_tab_line.is_some_and(|number| number > after)
            || self.comments.get(&width).is_some_and(|numbers| {
                numbers.partition_point(|&number| number <= after) < numbers.len()
            })
    }

    /// Whether the parent is a line that takes argument lines (section 18.1).
    fn takes_arguments(&self, parent: Option<usize>) -> bool {
        matches!(
            parent.map(|node| &self.pending[node].kind),
            Some(
                NodeKind::Action(_) | NodeKind::Call(_) | NodeKind::Start(_) | NodeKind::Update(_)
            )
        )
    }

    /// Sections 18.1 and 19.1: the form of a line whose place is known. The conflict markers
    /// and the title lines come first, then the letters, the head, whether the parent takes
    /// the line, and the rest of the line.
    fn form(&self, parent: Option<usize>, shape: &Shape) -> Result<Typed, Broken> {
        let parent_kind = parent.map(|node| &self.pending[node].kind);
        let (range, scan) = match shape {
            Shape::Title { word, range, title } => {
                if !accepts(parent_kind, Head::Keyword(word.keyword())) {
                    return Err((PlainKind::ChildNotAllowed, *range));
                }
                return form::title_line(self.source, *word, *range, *title);
            }
            Shape::Code { range, scan } => (*range, scan),
        };
        let Some(&first) = scan.tokens.first() else {
            return Err((PlainKind::LineInvalid, range));
        };
        let word = &self.source[first.start..first.end];
        if matches!(word, "<<<<<<<" | "=======" | ">>>>>>>") {
            return Err((PlainKind::ConflictMarker, first));
        }
        if let Some(found) = scan.foreign_letter(self.source) {
            return Err(found);
        }
        let plain = scan.pieces(self.source, None);
        let takes_arguments = self.takes_arguments(parent);
        let head = {
            let pieces = Pieces {
                source: self.source,
                ranges: &plain,
                scan,
            };
            form::head(&pieces, first, takes_arguments)
        };
        let Some(head) = head else {
            return Err((PlainKind::UnknownKeyword, first));
        };
        // Section 32.3 (ADR 0067): a `slot` line in any place but the first line of a step,
        // and a `then` line in any place but under an `expect` line of a window, say so. A
        // `then` line takes no line under it.
        match head {
            Head::Keyword(Keyword::Slot) => {
                let first_of_step = parent.is_some_and(|node| {
                    let pending = &self.pending[node];
                    matches!(pending.kind, NodeKind::Step(_)) && pending.children.is_empty()
                });
                if !first_of_step {
                    return Err((PlainKind::SlotNotFirst, range));
                }
            }
            Head::Keyword(Keyword::Then) if !matches!(parent_kind, Some(NodeKind::Then(_))) => {
                let grandparent = self
                    .chain
                    .len()
                    .checked_sub(2)
                    .and_then(|at| self.chain.get(at))
                    .map(|&node| &self.pending[node].kind);
                let in_window =
                    matches!(grandparent, Some(NodeKind::Within(_) | NodeKind::Slot(_)));
                if !(in_window && accepts(parent_kind, head)) {
                    return Err((PlainKind::ThenNeedsExpect, range));
                }
            }
            _ => {}
        }
        if !accepts(parent_kind, head) {
            // Section 19.1: a window does not take a person line, and says why (design 6.6,
            // package FX-ASK1).
            let kind = match (parent_kind, head) {
                (Some(NodeKind::Within(_)), Head::Keyword(Keyword::Ask)) => PlainKind::AskInWindow,
                (Some(NodeKind::Within(_)), Head::Keyword(Keyword::Operator)) => {
                    PlainKind::OperatorInWindow
                }
                _ => PlainKind::ChildNotAllowed,
            };
            return Err((kind, range));
        }
        // Section 19.1 (ADR 0056): a group takes no `unconverted` line at any depth. A group is
        // called from many places, and the line stands for a row of one test.
        let in_group = self
            .chain
            .iter()
            .any(|&node| matches!(self.pending[node].kind, NodeKind::Group(_)));
        if head == Head::Unconverted && in_group {
            return Err((PlainKind::ChildNotAllowed, range));
        }
        // Section 17.3: `,` is a piece of its own after the `in` of a `for each` line and on
        // an `in` line.
        let commas_after = match head {
            Head::Keyword(Keyword::For) => scan
                .tokens
                .get(3)
                .filter(|token| &self.source[token.start..token.end] == "in")
                .map(|_| 3),
            Head::Keyword(Keyword::In) => Some(0),
            _ => None,
        };
        let ranges = match commas_after {
            Some(_) => scan.pieces(self.source, commas_after),
            None => plain,
        };
        let line = LineForm {
            pieces: Pieces {
                source: self.source,
                ranges: &ranges,
                scan,
            },
            range,
        };
        let typed = line.read(head)?;
        // Section 32.3: an end read stands under a `slot` line only.
        if let Some(at_end) = typed.at_end()
            && !matches!(parent_kind, Some(NodeKind::Slot(_)))
        {
            return Err((PlainKind::AtEndNeedsSlot, at_end));
        }
        Ok(typed)
    }

    /// The findings of a typed line that its text alone or its place among the other lines
    /// give: `version-unknown`, the section order (19.2), the duplicates of titles and ids,
    /// and the rules of section 19.3 that the line's parent and siblings decide.
    fn typed_findings(&mut self, parent: Option<usize>, typed: &Typed, range: ByteRange) {
        let kind = &typed.kind;
        if !self.in_section_order(parent, kind) {
            self.report(PlainKind::SectionOrder, range);
        }
        let source = self.source;
        let parent_kind = parent.map(|node| &self.pending[node].kind);
        // A slot is a window to the lines under it (section 32.3, design 6.5).
        let in_window = matches!(parent_kind, Some(NodeKind::Within(_) | NodeKind::Slot(_)));
        let mut found = Vec::new();
        match kind {
            NodeKind::Version(number) if number.value != 1 => {
                found.push(Finding::Kind(PlainKind::VersionUnknown, number.range));
            }
            NodeKind::Test(title) => {
                let text = &source[title.range.start..title.range.end];
                if !self.titles.insert(text) {
                    found.push(Finding::Kind(PlainKind::TitleDuplicate, title.range));
                }
            }
            NodeKind::Id(name) => {
                let text = &source[name.range.start..name.range.end];
                if !self.ids.insert(text) {
                    found.push(Finding::Kind(PlainKind::IdDuplicate, name.range));
                }
            }
            NodeKind::Step(_) => {
                let in_step = self
                    .chain
                    .iter()
                    .any(|&node| matches!(self.pending[node].kind, NodeKind::Step(_)));
                if in_step {
                    found.push(Finding::Kind(PlainKind::StepInStep, range));
                }
            }
            NodeKind::Expect(_) => {
                if let Some(hold) = typed.hold.filter(|_| !in_window) {
                    found.push(Finding::Kind(PlainKind::HoldNeedsWindow, hold));
                }
            }
            NodeKind::Always(_) | NodeKind::Never(_) => {
                if !in_window {
                    let needs = if matches!(kind, NodeKind::Always(_)) {
                        PlainKind::AlwaysNeedsWindow
                    } else {
                        PlainKind::NeverNeedsWindow
                    };
                    found.push(Finding::Kind(needs, range));
                }
                if let Some(hold) = typed.hold {
                    found.push(Finding::Kind(PlainKind::HoldNotAllowed, hold));
                }
            }
            NodeKind::Within(_) => {
                let attached = matches!(
                    parent_kind,
                    Some(
                        NodeKind::Action(_)
                            | NodeKind::Call(_)
                            | NodeKind::Start(_)
                            | NodeKind::Update(_)
                    )
                );
                let before = match parent {
                    Some(node) => self.pending[node].children.last(),
                    None => self.roots.last(),
                };
                // The line above is a send: its head runs from its first token to the end of
                // the name of what it sends.
                let above = before.and_then(|&node| {
                    let line = &self.pending[node];
                    let end = match &line.kind {
                        NodeKind::Action(action) => action.verb.range.end,
                        NodeKind::Call(call) => call.name.range.end,
                        NodeKind::Start(start) => start.member.range.end,
                        NodeKind::Update(update) => update.handle.range.end,
                        _ => return None,
                    };
                    Some(&source[line.range.start..end])
                });
                if let Some(above) = above.filter(|_| !attached) {
                    found.push(Finding::NotAttached { range, above });
                }
            }
            _ => {}
        }
        self.findings.extend(found);
    }

    /// Sections 4.5 and 19.2, for a typed line: whether it stands in its place among its
    /// siblings. A line out of place does not move the largest number.
    fn in_section_order(&mut self, parent: Option<usize>, kind: &NodeKind) -> bool {
        let first_line = self.node_lines == 0;
        let Some(head) = typed_head(kind) else {
            return true;
        };
        if head == Head::Keyword(Keyword::Hbt) {
            return first_line;
        }
        let Some(number) = section_number(parent.map(|i| &self.pending[i].kind), head) else {
            return true;
        };
        let order = match parent {
            None => &mut self.file_order,
            Some(i) => &mut self.pending[i].order,
        };
        let repeated = match kind {
            NodeKind::Setup => order.setup,
            NodeKind::Teardown => order.teardown,
            _ => false,
        };
        if repeated || order.highest.is_some_and(|highest| number < highest) {
            return false;
        }
        order.highest = Some(order.highest.map_or(number, |highest| highest.max(number)));
        match kind {
            NodeKind::Setup => order.setup = true,
            NodeKind::Teardown => order.teardown = true,
            _ => {}
        }
        true
    }

    fn report(&mut self, kind: PlainKind, range: ByteRange) {
        self.findings.push(Finding::Kind(kind, range));
    }

    fn push(
        &mut self,
        parent: Option<usize>,
        line: &Line,
        range: ByteRange,
        kind: NodeKind,
    ) -> usize {
        let node = self.pending.len();
        self.pending.push(Pending {
            id: line.id,
            number: line.number,
            range,
            kind,
            children: Vec::new(),
            order: Order::default(),
        });
        match parent {
            Some(parent) => self.pending[parent].children.push(node),
            None => self.roots.push(node),
        }
        node
    }

    /// Section 19.3, the rules that need the whole of a line's children: a `within` without a
    /// line under it, and a `step`, `repeat` or `for each` without a line under it other than
    /// `in` lines. Broken and held lines are lines under it too.
    fn empty_blocks(&mut self) {
        let pending = &self.pending;
        let empty = pending.iter().filter_map(|node| {
            let only_in_lines = node
                .children
                .iter()
                .all(|&child| matches!(pending[child].kind, NodeKind::In(_)));
            match node.kind {
                NodeKind::Within(_) if node.children.is_empty() => {
                    Some(Finding::Kind(PlainKind::EmptyWindow, node.range))
                }
                NodeKind::Step(_) | NodeKind::Repeat(_) | NodeKind::ForEach { .. }
                    if only_in_lines =>
                {
                    Some(Finding::Kind(PlainKind::EmptyBlock, node.range))
                }
                _ => None,
            }
        });
        let empty: Vec<Finding<'_>> = empty.collect();
        self.findings.extend(empty);
    }

    /// Puts the tree together. A child always comes after its parent in the list, so going
    /// from the end builds every child before its parent; each node is taken exactly once.
    fn finish(mut self) -> Script {
        self.empty_blocks();
        let mut built: Vec<Option<Node>> = Vec::new();
        built.resize_with(self.pending.len(), || None);
        for (index, pending) in self.pending.into_iter().enumerate().rev() {
            let children = pending
                .children
                .into_iter()
                .filter_map(|child| built[child].take())
                .collect();
            built[index] = Some(Node {
                line: pending.id,
                range: pending.range,
                kind: pending.kind,
                children,
            });
        }
        let nodes = self
            .roots
            .into_iter()
            .filter_map(|root| built[root].take())
            .collect();
        // Section 20: by the start of the range, then by the order of the table.
        let mut findings = self.findings;
        findings.sort_by_key(Finding::order);
        let diagnostics: Vec<Diagnostic> = findings.into_iter().map(Finding::diagnostic).collect();
        Script {
            nodes,
            diagnostics,
            indent_unit: self.unit,
        }
    }
}

/// The lines a block holds (section 19.1): the item lines are every line that does something
/// in a body, the body lines add `step`. The `unconverted` line of a CSV draft stands where an
/// item stands (ADR 0056); a window takes no item, and a group none at any depth (`form`).
fn is_item(head: Head) -> bool {
    matches!(
        head,
        Head::Action
            | Head::Unconverted
            | Head::Keyword(
                Keyword::Ask
                    | Keyword::Operator
                    | Keyword::Call
                    | Keyword::Start
                    | Keyword::Update
                    | Keyword::Within
                    | Keyword::Wait
                    | Keyword::Expect
                    | Keyword::Always
                    | Keyword::Never
                    | Keyword::Let
                    | Keyword::Stop
                    | Keyword::Attach
                    | Keyword::Repeat
                    | Keyword::For
            )
    )
}

fn is_body(head: Head) -> bool {
    is_item(head) || head == Head::Keyword(Keyword::Step)
}

/// Section 19.1: whether the parent takes a line with this head. A line under no line stands
/// in the file. A line that is not typed takes no line.
pub(crate) fn accepts(parent: Option<&NodeKind>, head: Head) -> bool {
    let keyword = |words: &[Keyword]| matches!(head, Head::Keyword(word) if words.contains(&word));
    let Some(parent) = parent else {
        return keyword(&[
            Keyword::Hbt,
            Keyword::Uses,
            Keyword::Import,
            Keyword::Setup,
            Keyword::Teardown,
            Keyword::Group,
            Keyword::Test,
        ]);
    };
    match parent {
        NodeKind::Group(_) => keyword(&[Keyword::About, Keyword::Param]) || is_body(head),
        NodeKind::Param(_) => keyword(&[Keyword::About]),
        NodeKind::Test(_) => {
            keyword(&[
                Keyword::About,
                Keyword::Id,
                Keyword::Tags,
                Keyword::Duts,
                Keyword::Needs,
                Keyword::On,
                Keyword::Watch,
                Keyword::Setup,
                Keyword::Teardown,
            ]) || is_body(head)
        }
        NodeKind::Step(_) => is_body(head) || keyword(&[Keyword::Slot]),
        NodeKind::Repeat(_) => is_body(head),
        NodeKind::ForEach { .. } => keyword(&[Keyword::In]) || is_body(head),
        // Design 6.6: a loop stands in a body, a step or a group, not in a section.
        NodeKind::Setup | NodeKind::Teardown => {
            is_item(head) && !keyword(&[Keyword::Repeat, Keyword::For])
        }
        NodeKind::Action(_) | NodeKind::Call(_) | NodeKind::Start(_) | NodeKind::Update(_) => {
            head == Head::ArgumentLine || keyword(&[Keyword::Within])
        }
        // Section 32.3: a slot takes the lines a window takes. Only the first line of a step
        // is a slot (`form` and the insertion rules look at the siblings).
        NodeKind::Within(_) | NodeKind::Slot(_) => keyword(&[
            Keyword::Expect,
            Keyword::Always,
            Keyword::Never,
            Keyword::Let,
        ]),
        // A `then` line stands under an `expect` without a hold and without an end read, of a
        // window (`form` and the insertion rules look at the line above the `expect`).
        NodeKind::Expect(judge) => {
            judge.hold.is_none() && judge.at_end.is_none() && keyword(&[Keyword::Then])
        }
        _ => false,
    }
}

pub(crate) fn typed_head(kind: &NodeKind) -> Option<Head> {
    use NodeKind::*;
    Some(Head::Keyword(match kind {
        Broken | Uninterpreted => return None,
        Action(_) => return Some(Head::Action),
        ArgumentLine(_) => return Some(Head::ArgumentLine),
        Unconverted(_) => return Some(Head::Unconverted),
        Ask(_) => Keyword::Ask,
        Operator(_) => Keyword::Operator,
        Version(_) => Keyword::Hbt,
        Uses(_) => Keyword::Uses,
        Test(_) => Keyword::Test,
        Group(_) => Keyword::Group,
        About(_) => Keyword::About,
        Setup => Keyword::Setup,
        Teardown => Keyword::Teardown,
        Within(_) => Keyword::Within,
        Expect(_) => Keyword::Expect,
        Always(_) => Keyword::Always,
        Never(_) => Keyword::Never,
        Wait(_) | WaitUntil { .. } => Keyword::Wait,
        Import(_) => Keyword::Import,
        Param(_) => Keyword::Param,
        Id(_) => Keyword::Id,
        Tags(_) => Keyword::Tags,
        Duts(_) => Keyword::Duts,
        Needs(_) => Keyword::Needs,
        OnFail(_) => Keyword::On,
        Watch { .. } => Keyword::Watch,
        Step(_) => Keyword::Step,
        Slot(_) => Keyword::Slot,
        Then(_) => Keyword::Then,
        Let { .. } => Keyword::Let,
        Call(_) => Keyword::Call,
        Start(_) => Keyword::Start,
        Update(_) => Keyword::Update,
        Stop(_) => Keyword::Stop,
        Attach(_) => Keyword::Attach,
        Repeat(_) => Keyword::Repeat,
        ForEach { .. } => Keyword::For,
        In(_) => Keyword::In,
    }))
}
/// Section 19.2. The parser and insertion menus use the same ordered sections.
pub(crate) fn section_number(parent: Option<&NodeKind>, head: Head) -> Option<u8> {
    use Head::Keyword as K;
    use Keyword::*;
    let body = is_item(head) || head == K(Step);
    match parent {
        None => match head {
            K(Hbt) => Some(0),
            K(Uses | Import) => Some(1),
            K(Setup) => Some(2),
            K(Teardown) => Some(3),
            K(Group | Test) => Some(4),
            _ => None,
        },
        Some(NodeKind::Test(_)) => match head {
            K(About | Id | Tags | Duts | Needs | On | Watch) => Some(0),
            K(Setup) => Some(1),
            K(Teardown) => Some(3),
            _ => body.then_some(2),
        },
        Some(NodeKind::Group(_)) => match head {
            K(About | Param) => Some(0),
            _ => body.then_some(1),
        },
        Some(NodeKind::ForEach { .. }) => match head {
            K(In) => Some(0),
            _ => body.then_some(1),
        },
        Some(
            NodeKind::Action(_) | NodeKind::Call(_) | NodeKind::Start(_) | NodeKind::Update(_),
        ) => match head {
            Head::ArgumentLine => Some(0),
            K(Within) => Some(1),
            _ => None,
        },
        _ => None,
    }
}
