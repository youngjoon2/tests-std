//! Binding a script to the registry and the DUT profile (description document, section 4): the
//! walk over the file, its tests and their sections, and the order of the diagnostics.
//!
//! The binding of the parts of a line is in the sibling modules: `roles` (the `uses` lines and
//! the safe state), `action` (action lines and their limits), `observe` (windows and
//! conditions), `value` (written values against declared types).

use hbs_schema::{Diagnostic, Name, Nanos, ScopeSeg, Spanned, StepRef};
use hbs_script::{Judge, Node, NodeKind, Script, ValueExpr};
use hbs_text::{ByteRange, Line, LineId};

use crate::kind::{Findings, PlanKind};
use crate::plan::{Plan, PlanInput, PlanNode, PlanNodeKind, PlanTest, SourceMap};
use crate::roles::RoleSlot;
use crate::value::{self, NoValue};

/// The keyword that starts an `always` line.
pub(crate) const ALWAYS: &str = "always";

/// Builds the plan of one test file. Never fails: everything that does not bind is a
/// diagnostic of the plan (description document, sections 4 to 6).
///
/// The plan is a function of the input alone. Roles are in the order of their `uses` lines,
/// tests in file order, and the diagnostics of the script and of the binding in the order of
/// the start of their range: on one start the script's first, then the binding's in the order
/// they were made.
pub fn build(input: &PlanInput<'_>) -> Plan {
    let mut binder = Binder::new(*input);
    let roles = binder.bind_roles();
    let tests = binder.bind_file();
    let diagnostics = in_order(&input.script.diagnostics, binder.findings.into_vec());
    Plan::new(roles, tests, diagnostics)
}

/// The script's diagnostics unchanged and the binding's, sorted by the start of their range.
/// The sort is stable, so on one start the script's come first in their order, then the
/// binding's in the order they were made (section 4.9).
fn in_order(script: &[Diagnostic], binding: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut all: Vec<Diagnostic> = script.iter().cloned().chain(binding).collect();
    all.sort_by_key(|diagnostic| diagnostic.range.start);
    all
}

/// The state of the binding of one file.
pub(crate) struct Binder<'a> {
    pub(crate) input: PlanInput<'a>,
    pub(crate) findings: Findings,
    /// The roles of the file's `uses` lines, one per role, in line order.
    pub(crate) roles: Vec<RoleSlot<'a>>,
    lines: LineNumbers<'a>,
}

impl<'a> Binder<'a> {
    fn new(input: PlanInput<'a>) -> Binder<'a> {
        Binder {
            input,
            findings: Findings::default(),
            roles: Vec::new(),
            lines: LineNumbers {
                lines: input.document.lines(),
                next: 0,
            },
        }
    }

    /// The tests of the file. The file's other lines are `hbt`, the `uses` lines (bound
    /// before), lines the script broke, and lines of forms this crate does not plan yet (the
    /// file-scope `setup` and `teardown`, `import`, `group`, ...): each of those is
    /// `not-supported-yet`, whether the parser typed the line or held it as a later form
    /// (plan W-4).
    fn bind_file(&mut self) -> Vec<PlanTest> {
        let script: &'a Script = self.input.script;
        let mut tests = Vec::new();
        let mut count: u32 = 0;
        for node in &script.nodes {
            match &node.kind {
                NodeKind::Test(title) => {
                    // A step reference numbers tests with a `u32`. No document holds that many
                    // test lines; a test past the last number would get none.
                    let Some(k) = count.checked_add(1) else {
                        continue;
                    };
                    count = k;
                    if let Some(test) = self.test(node, title, k) {
                        tests.push(test);
                    }
                }
                NodeKind::Version(_)
                | NodeKind::Uses(_)
                | NodeKind::Broken
                | NodeKind::Uninterpreted => {}
                // File-scope `setup` and `teardown`, and any other line at file depth. The
                // lines under it are not bound: this one finding stands for them.
                _ => self.findings.report(PlanKind::NotSupportedYet, node.range),
            }
        }
        tests
    }

    /// Test `k` of the file: its `setup`, body and `teardown` lines in line order.
    fn test(&mut self, node: &'a Node, title: &Spanned<String>, k: u32) -> Option<PlanTest> {
        let body = vec![ScopeSeg::File, ScopeSeg::Test(k)];
        let step = self.step(node, &body)?;
        let mut setup = Vec::new();
        let mut lines = Vec::new();
        let mut teardown = Vec::new();
        for child in &node.children {
            match &child.kind {
                NodeKind::About(_) => {}
                NodeKind::Setup => {
                    let path = section(&body, ScopeSeg::Setup);
                    setup.extend(self.section(child, &path));
                }
                NodeKind::Teardown => {
                    let path = section(&body, ScopeSeg::Teardown);
                    teardown.extend(self.section(child, &path));
                }
                _ => lines.extend(self.line(child, &body)),
            }
        }
        Some(PlanTest {
            step,
            source: source(node),
            title: title.value.clone(),
            setup,
            body: lines,
            teardown,
        })
    }

    /// The nodes of the lines of a `setup` or `teardown`.
    fn section(&mut self, node: &'a Node, path: &[ScopeSeg]) -> Vec<PlanNode> {
        node.children
            .iter()
            .filter_map(|line| self.line(line, path))
            .collect()
    }

    /// The node of one line of a test's body, `setup` or `teardown`, when the line binds.
    fn line(&mut self, node: &'a Node, path: &[ScopeSeg]) -> Option<PlanNode> {
        let kind = match &node.kind {
            // `ROLE.VENDOR.VERB` is a form this crate does not plan yet: it falls to the last
            // arm.
            NodeKind::Action(action) if action.vendor.is_none() => {
                return self.action(node, action, path);
            }
            NodeKind::Wait(written) => PlanNodeKind::Wait {
                duration: self.duration(written)?,
            },
            // A hold `for D` is a form of contract 22 that this crate does not plan yet: such a
            // line falls to the last arm.
            NodeKind::Expect(Judge {
                condition,
                hold: None,
            }) => PlanNodeKind::Check(self.condition(condition, node.range)?),
            NodeKind::Always(_) => {
                self.findings
                    .report(PlanKind::AlwaysNeedsWindow, keyword(node.range, ALWAYS));
                return None;
            }
            NodeKind::Broken | NodeKind::Uninterpreted => return None,
            // A `within` that is not under an action, and any other line this place does not
            // take, typed or held as a later form. The lines under it are not bound: this one
            // finding stands for them.
            _ => {
                self.findings.report(PlanKind::NotSupportedYet, node.range);
                return None;
            }
        };
        Some(PlanNode {
            step: self.step(node, path)?,
            source: source(node),
            kind,
        })
    }

    /// The written duration in ns, or `None` after its finding.
    pub(crate) fn duration(&mut self, written: &Spanned<ValueExpr>) -> Option<Nanos> {
        match value::duration(written, self.input.registry.units()) {
            Ok(duration) => Some(duration),
            Err(missing) => {
                self.no_value(missing);
                None
            }
        }
    }

    /// Reports why a value did not bind.
    pub(crate) fn no_value(&mut self, missing: NoValue) {
        let NoValue(kind, range) = missing;
        self.findings.report(kind, range);
    }

    /// The step of a line inside the scopes `path`: the file's digest and the line's
    /// physical line number. `None` only when the document has no line with the node's id,
    /// that is when the script was not parsed from this document.
    pub(crate) fn step(&mut self, node: &Node, path: &[ScopeSeg]) -> Option<StepRef> {
        let line = self.lines.number(node.line)?;
        Some(StepRef {
            input: self.input.file.clone(),
            line,
            path: path.to_vec(),
        })
    }

    /// The role of the file's `uses` lines with this name.
    pub(crate) fn role(&self, name: &Name) -> Option<RoleSlot<'a>> {
        self.roles.iter().find(|slot| slot.name == name).copied()
    }
}

/// Where a part of the plan came from: the line's id and its script node range.
pub(crate) fn source(node: &Node) -> SourceMap {
    SourceMap {
        line: node.line,
        range: node.range,
    }
}

/// The range of the keyword that starts the node range `range`.
pub(crate) fn keyword(range: ByteRange, word: &str) -> ByteRange {
    ByteRange {
        start: range.start,
        end: range.start.saturating_add(word.len()),
    }
}

/// The path of a section of a test.
fn section(body: &[ScopeSeg], segment: ScopeSeg) -> Vec<ScopeSeg> {
    let mut path = body.to_vec();
    path.push(segment);
    path
}

/// The physical line numbers of the document's lines, found by id.
///
/// The binding asks in line order, so the search starts after the last line found and wraps
/// around once.
struct LineNumbers<'a> {
    lines: &'a [Line],
    next: usize,
}

impl LineNumbers<'_> {
    /// The 1-based number of the line with this id.
    fn number(&mut self, id: LineId) -> Option<u32> {
        let count = self.lines.len();
        for offset in 0..count {
            let at = (self.next + offset) % count;
            let Some(line) = self.lines.get(at) else {
                continue;
            };
            if line.id == id {
                self.next = at + 1;
                return u32::try_from(line.number).ok();
            }
        }
        None
    }
}
