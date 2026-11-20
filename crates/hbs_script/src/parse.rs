//! Reading a document into nodes (contract 15, sections 3 to 5 and 7).
//!
//! The lines are read from top to bottom, once. Each line that is neither blank nor a comment
//! becomes one node: first its place is found (section 4.2), then its form is read (section
//! 5). The nodes are kept in a flat list with the indices of their children and are put
//! together into the tree at the end, so that no step recurses over the depth of the file.

use std::collections::{BTreeMap, BTreeSet};

use hbs_schema::{Diagnostic, Name, Spanned, TypeName};
use hbs_text::{ByteRange, Line, LineId, TextDocument};

use crate::condition::{self, Fault as ConditionFault};
use crate::kind::{ScriptKind, diagnostic};
use crate::node::{
    Action, Argument, Judge, Keyword, Node, NodeKind, Script, UnsupportedKind, Uses, ValueExpr,
    Within,
};
use crate::scan::{Pieces, Scan, dotted_names, starts_with_name_and_equals};
use crate::value::{self, Fault as ValueFault};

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
    number: usize,
    id: LineId,
    range: ByteRange,
    kind: NodeKind,
    children: Vec<usize>,
    /// The section order among the children, for a `test` line.
    order: Order,
}

/// The binding head (section 4.2): the last `Unsupported` or `Broken` line, and its
/// indentation.
struct Binder<'d> {
    indentation: &'d str,
    node: usize,
}

/// The section order of the children of one parent (section 4.5).
#[derive(Default)]
struct Order {
    /// The largest number among the lines in their place.
    highest: Option<u8>,
    setup: bool,
    teardown: bool,
}

/// The head of a stage-1 form, for the place check (section 4.4) and the order (4.5).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Head {
    Hbt,
    Uses,
    Test,
    About,
    Setup,
    Teardown,
    Action,
    Within,
    Expect,
    Always,
    Wait,
}

/// What a line looks like before its form is read: a title line (section 3.2) or a line of
/// code.
enum Shape {
    Title {
        head: Head,
        /// From the keyword to the end of the content.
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
        let head = match word {
            "test" => Some(Head::Test),
            "about" => Some(Head::About),
            _ => None,
        };
        if let Some(head) = head {
            let after_word = &rest[word.len()..];
            let spaces = after_word.len() - after_word.trim_start_matches(' ').len();
            let title = ByteRange {
                start: start + word.len() + spaces,
                end,
            };
            return Shape::Title {
                head,
                range: ByteRange { start, end },
                title,
            };
        }
        let scan = Scan::read(source, start, end, true);
        let range = scan.code().unwrap_or(ByteRange { start, end: start });
        Shape::Code { range, scan }
    }

    fn range(&self) -> ByteRange {
        match self {
            Shape::Title { range, .. } | Shape::Code { range, .. } => *range,
        }
    }
}

/// What the form of a line gave: a typed line, or why the line is not typed.
type Form = Result<Typed, Untyped>;

/// A typed line, with the finding on its own text when it has one (`version-unknown`, or
/// `not-supported-yet` on its first value of a later contract).
struct Typed {
    kind: NodeKind,
    note: Option<Diagnostic>,
}

/// A line that is not typed.
enum Untyped {
    /// Valid HBT 1 outside the subset. Its finding covers the node range.
    Unsupported(UnsupportedKind),
    /// Not HBT 1: the kind and the range of its one finding.
    Broken(ScriptKind, ByteRange),
}

fn typed(kind: NodeKind, note: Option<Diagnostic>) -> Form {
    Ok(Typed { kind, note })
}

fn unsupported(kind: UnsupportedKind) -> Form {
    Err(Untyped::Unsupported(kind))
}

fn broken(kind: ScriptKind, range: ByteRange) -> Form {
    Err(Untyped::Broken(kind, range))
}

struct Reader<'d> {
    source: &'d str,
    unit: Option<usize>,
    pending: Vec<Pending>,
    roots: Vec<usize>,
    /// The open lines: the line of depth `k` at index `k`.
    chain: Vec<usize>,
    binder: Option<Binder<'d>>,
    diagnostics: Vec<Diagnostic>,
    /// Whether a line broken by a tab in its indentation has had the one finding of the file.
    tab_reported: bool,
    /// How many node lines came before this one.
    node_lines: usize,
    file_order: Order,
    /// The titles of the typed `test` lines so far.
    titles: BTreeSet<&'d str>,
    /// The comment lines so far whose indentation is spaces only: their line numbers, by the
    /// width of the indentation.
    comments: BTreeMap<usize, Vec<usize>>,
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
            diagnostics: Vec::new(),
            tab_reported: false,
            node_lines: 0,
            file_order: Order::default(),
            titles: BTreeSet::new(),
            comments: BTreeMap::new(),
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
        if rest.starts_with('#') {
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
        // 1. A line under the binding head.
        if let Some(binder) = &self.binder {
            if indentation.starts_with(binder.indentation)
                && indentation.len() > binder.indentation.len()
            {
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
                self.report(ScriptKind::TabInIndent, indentation_range);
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
                self.report(ScriptKind::IndentNotMultiple, range);
                self.place_without_depth(line, indentation, range);
                return;
            }
        };
        // 4. The depth closes the deeper lines; the parent is the line one level up.
        self.chain.truncate(depth);
        if self.chain.len() < depth {
            let kind = if self.parent_became_a_comment(width - width / depth) {
                ScriptKind::OrphanIndent
            } else {
                ScriptKind::IndentJump
            };
            self.report(kind, range);
            self.place_without_depth(line, indentation, range);
            return;
        }
        let parent = self.chain.last().copied();
        // 5. The form.
        let form = self.form(parent, &shape);
        let (kind, binds) = match form {
            Ok(Typed { kind, note }) => {
                self.diagnostics.extend(note);
                if !self.in_section_order(parent, &kind) {
                    self.report(ScriptKind::SectionOrder, range);
                }
                if let NodeKind::Test(title) = &kind {
                    let text = &self.source[title.range.start..title.range.end];
                    if !self.titles.insert(text) {
                        self.report(ScriptKind::TitleDuplicate, title.range);
                    }
                }
                (kind, false)
            }
            Err(Untyped::Unsupported(kind)) => {
                self.report(ScriptKind::NotSupportedYet, range);
                (NodeKind::Unsupported(kind), true)
            }
            Err(Untyped::Broken(kind, at)) => {
                self.report(kind, at);
                (NodeKind::Broken, true)
            }
        };
        let node = self.push(parent, line, range, kind);
        self.chain.push(node);
        if binds {
            self.binder = Some(Binder { indentation, node });
        }
    }

    /// A `Broken` line whose depth is not known: the last child of the deepest open line, or
    /// of the file. The chain stays as it is, and the line binds the lines under it.
    fn place_without_depth(&mut self, line: &Line, indentation: &'d str, range: ByteRange) {
        let parent = self.chain.last().copied();
        let node = self.push(parent, line, range, NodeKind::Broken);
        self.binder = Some(Binder { indentation, node });
    }

    /// Section 4.3: between the deepest open line (or the start of the file) and this line
    /// stands a comment line indented by exactly `width` spaces.
    fn parent_became_a_comment(&self, width: usize) -> bool {
        let after = self
            .chain
            .last()
            .map_or(0, |&node| self.pending[node].number);
        self.comments.get(&width).is_some_and(|numbers| {
            numbers.partition_point(|&number| number <= after) < numbers.len()
        })
    }

    /// Section 5.1: the form of a line whose place is known.
    fn form(&self, parent: Option<usize>, shape: &Shape) -> Form {
        let parent_kind = parent.map(|node| &self.pending[node].kind);
        let (range, scan) = match shape {
            Shape::Title { head, range, title } => {
                if !accepts(parent_kind, *head) {
                    return broken(ScriptKind::ChildNotAllowed, *range);
                }
                return self.title_line(*head, *range, *title);
            }
            Shape::Code { range, scan } => (*range, scan),
        };
        let Some(&first) = scan.tokens.first() else {
            return broken(ScriptKind::LineInvalid, range);
        };
        let word = &self.source[first.start..first.end];
        if matches!(word, "<<<<<<<" | "=======" | ">>>>>>>") {
            return broken(ScriptKind::ConflictMarker, first);
        }
        if let Some((kind, at)) = scan.foreign_letter(self.source) {
            return broken(kind, at);
        }
        if let Some(head) = stage_one_keyword(word) {
            if !accepts(parent_kind, head) {
                return broken(ScriptKind::ChildNotAllowed, range);
            }
            return self.keyword_line(head, range, scan);
        }
        if let Some(keyword) = later_keyword(word) {
            return unsupported(UnsupportedKind::Keyword(keyword));
        }
        let names = dotted_names(word, first).unwrap_or_default();
        if let [role, verb] = names.as_slice() {
            if !accepts(parent_kind, Head::Action) {
                return broken(ScriptKind::ChildNotAllowed, range);
            }
            return self.action_line(role.clone(), verb.clone(), range, scan);
        }
        if names.len() == 3 {
            return unsupported(UnsupportedKind::VendorAction);
        }
        if matches!(parent_kind, Some(NodeKind::Action(_))) && self.is_argument_line(scan) {
            return unsupported(UnsupportedKind::ArgumentLine);
        }
        broken(ScriptKind::UnknownKeyword, first)
    }

    /// `NAME=..`, or `NAME` and a token that starts with `=`.
    fn is_argument_line(&self, scan: &Scan) -> bool {
        let pieces = self.pieces(&scan.tokens, scan);
        pieces.text(0).is_some_and(|first| {
            starts_with_name_and_equals(first)
                || (Name::new(first).is_some()
                    && pieces.text(1).is_some_and(|next| next.starts_with('=')))
        })
    }

    /// `test TITLE`, `about TEXT`: the title runs to the end of the line.
    fn title_line(&self, head: Head, range: ByteRange, title: ByteRange) -> Form {
        if title.start == title.end {
            return broken(ScriptKind::LineInvalid, range);
        }
        let text = Spanned {
            value: self.source[title.start..title.end].to_owned(),
            range: title,
        };
        let kind = if head == Head::Test {
            NodeKind::Test(text)
        } else {
            NodeKind::About(text)
        };
        typed(kind, None)
    }

    /// Section 5.4, the lines that start with a stage-1 keyword other than a title keyword.
    fn keyword_line(&self, head: Head, range: ByteRange, scan: &Scan) -> Form {
        let tokens = &scan.tokens;
        let line_invalid = broken(ScriptKind::LineInvalid, range);
        match head {
            Head::Hbt => self.version_line(range, tokens),
            Head::Uses => self.uses_line(range, scan),
            Head::Setup | Head::Teardown if tokens.len() != 1 => line_invalid,
            Head::Setup => typed(NodeKind::Setup, None),
            Head::Teardown => typed(NodeKind::Teardown, None),
            Head::Within => self.within_line(range, scan),
            Head::Wait => self.wait_line(range, scan),
            Head::Expect | Head::Always => {
                let pieces = self.pieces(tokens.get(1..).unwrap_or_default(), scan);
                match condition::read(&pieces) {
                    Ok(condition) if head == Head::Expect => typed(
                        NodeKind::Expect(Judge {
                            condition,
                            hold: None,
                        }),
                        None,
                    ),
                    Ok(condition) => typed(
                        NodeKind::Always(Judge {
                            condition,
                            hold: None,
                        }),
                        None,
                    ),
                    Err(ConditionFault::NotSupportedYet) => unsupported(UnsupportedKind::Form),
                    Err(ConditionFault::NumberInvalid(at)) => broken(ScriptKind::NumberInvalid, at),
                    Err(ConditionFault::LineInvalid) => line_invalid,
                }
            }
            // A title line is read by `title_line`, an action by `action_line`.
            Head::Test | Head::About | Head::Action => line_invalid,
        }
    }

    /// `hbt N`: `N` is ASCII digits only.
    fn version_line(&self, range: ByteRange, tokens: &[ByteRange]) -> Form {
        let line_invalid = broken(ScriptKind::LineInvalid, range);
        let Some(&number) = tokens.get(1) else {
            return line_invalid;
        };
        let digits = &self.source[number.start..number.end];
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return line_invalid;
        }
        if digits.len() > 1 && digits.starts_with('0') {
            return broken(ScriptKind::NumberInvalid, number);
        }
        let Ok(value) = digits.parse::<u32>() else {
            return broken(ScriptKind::NumberInvalid, number);
        };
        if tokens.len() > 2 {
            return line_invalid;
        }
        let note = (value != 1).then(|| diagnostic(ScriptKind::VersionUnknown, number));
        let version = Spanned {
            value,
            range: number,
        };
        typed(NodeKind::Version(version), note)
    }

    /// `uses TYPE ROLE`, or `uses TYPE ROLE needs GROUP ..` with one group or more.
    fn uses_line(&self, range: ByteRange, scan: &Scan) -> Form {
        let line_invalid = broken(ScriptKind::LineInvalid, range);
        let pieces = self.pieces(&scan.tokens, scan);
        let Some(type_name) = pieces.name(1) else {
            let pack_type = pieces
                .range(1)
                .zip(pieces.text(1))
                .and_then(|(at, text)| dotted_names(text, at))
                .is_some_and(|names| names.len() > 1);
            if pack_type {
                return unsupported(UnsupportedKind::Form);
            }
            return line_invalid;
        };
        let Some(role) = pieces.name(2) else {
            return line_invalid;
        };
        let mut needs = Vec::new();
        if pieces.len() > 3 {
            if !pieces.is(3, "needs") || pieces.len() == 4 {
                return line_invalid;
            }
            for at in 4..pieces.len() {
                let Some(group) = pieces.name(at) else {
                    return line_invalid;
                };
                needs.push(group);
            }
        }
        // A name is always a type name; `None` does not occur.
        let Some(type_word) = TypeName::new(type_name.value.as_str()) else {
            return line_invalid;
        };
        let type_name = Spanned {
            value: type_word,
            range: type_name.range,
        };
        let uses = Uses {
            type_name,
            role,
            needs,
        };
        typed(NodeKind::Uses(uses), None)
    }

    /// `ROLE.VERB [value] {NAME = value}`: `=` is a piece of its own here.
    fn action_line(
        &self,
        role: Spanned<Name>,
        verb: Spanned<Name>,
        range: ByteRange,
        scan: &Scan,
    ) -> Form {
        let split = scan.split_at_equals(self.source);
        let pieces = self.pieces(&split, scan);
        let mut later = LaterValue::default();
        let mut at = 1;
        let mut primary = None;
        let named_first = pieces.name(at).is_some() && pieces.is(at + 1, "=");
        if at < pieces.len() && !named_first {
            match value::read(&pieces, at, None) {
                Ok((value, next)) => {
                    later.note(&value);
                    primary = Some(value);
                    at = next;
                }
                Err(fault) => return value_fault(fault, range),
            }
        }
        let mut args = Vec::new();
        while at < pieces.len() {
            let Some(name) = pieces.name(at) else {
                return broken(ScriptKind::LineInvalid, range);
            };
            if !pieces.is(at + 1, "=") {
                return broken(ScriptKind::LineInvalid, range);
            }
            match value::read(&pieces, at + 2, None) {
                Ok((value, next)) => {
                    later.note(&value);
                    args.push(Argument { name, value });
                    at = next;
                }
                Err(fault) => return value_fault(fault, range),
            }
        }
        let action = Action {
            role,
            vendor: None,
            verb,
            primary,
            args,
        };
        typed(NodeKind::Action(action), later.finding())
    }

    /// `within D`, `within D .. T`, each with `full` before the end.
    fn within_line(&self, range: ByteRange, scan: &Scan) -> Form {
        let pieces = self.pieces(&scan.tokens, scan);
        let mut later = LaterValue::default();
        let (first, mut at) = match value::read(&pieces, 1, Some("full")) {
            Ok(read) => read,
            Err(fault) => return value_fault(fault, range),
        };
        later.note(&first);
        let (delay, length) = if pieces.is(at, "..") {
            let (length, next) = match value::read(&pieces, at + 1, Some("full")) {
                Ok(read) => read,
                Err(fault) => return value_fault(fault, range),
            };
            later.note(&length);
            at = next;
            (Some(first), length)
        } else {
            (None, first)
        };
        let full = if pieces.is(at, "full") {
            let full = pieces.range(at);
            at += 1;
            full
        } else {
            None
        };
        if at < pieces.len() {
            return broken(ScriptKind::LineInvalid, range);
        }
        let within = Within {
            delay,
            length,
            full,
        };
        typed(NodeKind::Within(within), later.finding())
    }

    /// `wait D`. `wait until ..` is a form of a later contract.
    fn wait_line(&self, range: ByteRange, scan: &Scan) -> Form {
        let pieces = self.pieces(&scan.tokens, scan);
        if pieces.is(1, "until") {
            return unsupported(UnsupportedKind::Form);
        }
        let (duration, at) = match value::read(&pieces, 1, None) {
            Ok(read) => read,
            Err(fault) => return value_fault(fault, range),
        };
        if at < pieces.len() {
            return broken(ScriptKind::LineInvalid, range);
        }
        let mut later = LaterValue::default();
        later.note(&duration);
        typed(NodeKind::Wait(duration), later.finding())
    }

    fn pieces<'p>(&self, ranges: &'p [ByteRange], scan: &'p Scan) -> Pieces<'p>
    where
        'd: 'p,
    {
        Pieces {
            source: self.source,
            ranges,
            scan,
        }
    }

    /// Section 4.5, for a typed line: whether it stands in its place among its siblings. A
    /// line out of place does not move the largest number.
    fn in_section_order(&mut self, parent: Option<usize>, kind: &NodeKind) -> bool {
        let first_line = self.node_lines == 0;
        let (order, number) = match parent {
            None => {
                let number = match kind {
                    NodeKind::Version(_) => return first_line,
                    NodeKind::Uses(_) => 1,
                    NodeKind::Setup => 2,
                    NodeKind::Teardown => 3,
                    NodeKind::Test(_) => 4,
                    _ => return true,
                };
                (&mut self.file_order, number)
            }
            Some(node) => {
                if !matches!(self.pending[node].kind, NodeKind::Test(_)) {
                    return true;
                }
                let number = match kind {
                    NodeKind::About(_) => 0,
                    NodeKind::Setup => 1,
                    NodeKind::Action(_)
                    | NodeKind::Within(_)
                    | NodeKind::Expect(_)
                    | NodeKind::Always(_)
                    | NodeKind::Wait(_) => 2,
                    NodeKind::Teardown => 3,
                    _ => return true,
                };
                (&mut self.pending[node].order, number)
            }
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

    fn report(&mut self, kind: ScriptKind, range: ByteRange) {
        self.diagnostics.push(diagnostic(kind, range));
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
            number: line.number,
            id: line.id,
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

    /// Puts the tree together. A child always comes after its parent in the list, so going
    /// from the end builds every child before its parent; each node is taken exactly once.
    fn finish(self) -> Script {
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
        let mut diagnostics = self.diagnostics;
        diagnostics.sort_by_key(|finding| (finding.range.start, finding.range.end));
        Script {
            nodes,
            diagnostics,
            indent_unit: self.unit,
        }
    }
}

/// Section 4.4: whether the parent takes a line with this head. A line under no line stands
/// in the file. A line that is not typed takes no line.
fn accepts(parent: Option<&NodeKind>, head: Head) -> bool {
    let Some(parent) = parent else {
        return matches!(
            head,
            Head::Hbt | Head::Uses | Head::Setup | Head::Teardown | Head::Test
        );
    };
    let body = matches!(
        head,
        Head::Action | Head::Within | Head::Expect | Head::Always | Head::Wait
    );
    match parent {
        NodeKind::Test(_) => body || matches!(head, Head::About | Head::Setup | Head::Teardown),
        NodeKind::Setup | NodeKind::Teardown => body,
        NodeKind::Action(_) => head == Head::Within,
        NodeKind::Within(_) => matches!(head, Head::Expect | Head::Always),
        NodeKind::Version(_)
        | NodeKind::Uses(_)
        | NodeKind::About(_)
        | NodeKind::Expect(_)
        | NodeKind::Always(_)
        | NodeKind::Wait(_)
        | NodeKind::Unsupported(_)
        | NodeKind::Broken
        | NodeKind::Uninterpreted => false,
        // Forms of contract 22 that this parser does not give yet (S2-N4a).
        NodeKind::Import(_)
        | NodeKind::Group(_)
        | NodeKind::Param(_)
        | NodeKind::Id(_)
        | NodeKind::Tags(_)
        | NodeKind::Duts(_)
        | NodeKind::Needs(_)
        | NodeKind::OnFail(_)
        | NodeKind::Watch { .. }
        | NodeKind::Step(_)
        | NodeKind::Never(_)
        | NodeKind::WaitUntil { .. }
        | NodeKind::Let { .. }
        | NodeKind::Call(_)
        | NodeKind::Start(_)
        | NodeKind::Stop(_)
        | NodeKind::Attach(_)
        | NodeKind::Repeat(_)
        | NodeKind::ForEach { .. }
        | NodeKind::In(_)
        | NodeKind::ArgumentLine(_) => false,
    }
}

/// The stage-1 keywords other than the two title keywords.
fn stage_one_keyword(word: &str) -> Option<Head> {
    match word {
        "hbt" => Some(Head::Hbt),
        "uses" => Some(Head::Uses),
        "setup" => Some(Head::Setup),
        "teardown" => Some(Head::Teardown),
        "within" => Some(Head::Within),
        "expect" => Some(Head::Expect),
        "always" => Some(Head::Always),
        "wait" => Some(Head::Wait),
        _ => None,
    }
}

/// The head keywords of HBT 1 outside the stage-1 subset.
fn later_keyword(word: &str) -> Option<Keyword> {
    match word {
        "import" => Some(Keyword::Import),
        "group" => Some(Keyword::Group),
        "param" => Some(Keyword::Param),
        "id" => Some(Keyword::Id),
        "tags" => Some(Keyword::Tags),
        "duts" => Some(Keyword::Duts),
        "needs" => Some(Keyword::Needs),
        "on" => Some(Keyword::On),
        "watch" => Some(Keyword::Watch),
        "step" => Some(Keyword::Step),
        "never" => Some(Keyword::Never),
        "let" => Some(Keyword::Let),
        "call" => Some(Keyword::Call),
        "start" => Some(Keyword::Start),
        "stop" => Some(Keyword::Stop),
        "attach" => Some(Keyword::Attach),
        "repeat" => Some(Keyword::Repeat),
        "for" => Some(Keyword::For),
        "in" => Some(Keyword::In),
        _ => None,
    }
}

/// A value that is not a value breaks the line: a number the format refuses at its piece,
/// anything else at the node range.
fn value_fault(fault: ValueFault, range: ByteRange) -> Form {
    match fault {
        ValueFault::NumberInvalid(at) => broken(ScriptKind::NumberInvalid, at),
        ValueFault::NotAValue => broken(ScriptKind::LineInvalid, range),
    }
}

/// The first value of a later contract on a typed line, which the line's one
/// `not-supported-yet` points at.
#[derive(Default)]
struct LaterValue {
    first: Option<ByteRange>,
}

impl LaterValue {
    fn note(&mut self, value: &Spanned<ValueExpr>) {
        if value.value == ValueExpr::Unsupported && self.first.is_none() {
            self.first = Some(value.range);
        }
    }

    fn finding(&self) -> Option<Diagnostic> {
        self.first
            .map(|range| diagnostic(ScriptKind::NotSupportedYet, range))
    }
}
