//! The plan text `hbs-plan 1` (description document, section 5): one line per file, role,
//! slot, scope, test, node, window, entry and diagnostic, in plan order, indented two spaces
//! per level. `render` writes it; nothing reads it back.

use std::fmt::Write as _;

use hbs_catalog::ReadingClass;
use hbs_schema::{
    Diagnostic, DiagnosticData, Digest, Dimension, LimitNote, Nanos, ScopeSeg, StepRef, Value,
    ValueType,
};
use hbs_script::OnFail;

use crate::node::{
    CallOrigin, Observation, ObserveMode, ObservedSource, Observer, PlanNode, PlanNodeKind,
    PlanTestExpr, PlanValue, PlanWindow, SlotId, SlotKind, WindowAnchor, WindowEntry,
};
use crate::plan::{Plan, PlanRole, PlanTest, RoleSafe, SuiteScope};
use crate::step_slot::{OrderedExpect, PlannedAnchor, SlotEntry, StepSlot};

/// The first line of every plan text.
pub(crate) const HEADER: &str = "hbs-plan 1";

/// How a finding on the run suite file names its file (package SUITE-N2): the suite file is no
/// file of the plan.
const SUITE_FILE: &str = "suite";

/// The plan as the text `hbs-plan 1`. Deterministic: the same plan gives the same bytes. Every
/// line ends with LF.
pub fn render(plan: &Plan) -> String {
    let mut writer = Writer {
        plan,
        out: String::new(),
    };
    writer.plan();
    writer.out
}

struct Writer<'p> {
    plan: &'p Plan,
    out: String,
}

impl Writer<'_> {
    /// One line at `depth` levels of indentation.
    fn line(&mut self, depth: usize, text: &str) {
        for _ in 0..depth {
            self.out.push_str("  ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn plan(&mut self) {
        let plan = self.plan;
        self.line(0, HEADER);
        for (index, digest) in plan.files().iter().enumerate() {
            self.line(0, &format!("file {index} {}", digest.as_str()));
        }
        let profile = plan.profile().map_or("none", |name| name.as_str());
        self.line(0, &format!("profile {profile}"));
        for role in plan.roles() {
            let text = self.role(role);
            self.line(0, &text);
        }
        for slot in plan.slots() {
            let kind = match slot.kind {
                SlotKind::Let => "let",
                SlotKind::LoopVariable => "loop",
                SlotKind::Handle => "handle",
            };
            let mut text = format!("slot {} {kind} {}", slot.id.0, slot.name.as_str());
            if let Some(value_type) = &slot.value_type {
                text.push(' ');
                text.push_str(&value_type_text(value_type));
            }
            text.push_str(&self.at(&slot.step));
            self.line(0, &text);
        }
        if let Some(suite) = plan.suite() {
            self.suite(suite);
        }
        for scope in plan.scopes() {
            self.line(0, &format!("scope {}", scope.file));
            if !scope.setup.is_empty() {
                self.line(1, "setup");
                self.nodes(2, &scope.setup);
            }
            match plan.tests().get(scope.tests.clone()) {
                Some(tests) => {
                    for test in tests {
                        self.test(1, test);
                    }
                }
                // A scope whose range is not in the plan's tests: shown, not written as a
                // scope without tests (section 5).
                None => self.line(
                    1,
                    &format!("tests ? {}..{}", scope.tests.start, scope.tests.end),
                ),
            }
            if !scope.teardown.is_empty() {
                self.line(1, "teardown");
                self.nodes(2, &scope.teardown);
            }
        }
        for diagnostic in plan.diagnostics() {
            let text = self.diagnostic(0, diagnostic);
            self.line(0, &text);
        }
        for (file, diagnostic) in plan.foreign_diagnostics() {
            let text = self.diagnostic(*file, diagnostic);
            self.line(0, &text);
        }
        // The findings on the suite file itself (`suite-entry-empty`): its ranges are the suite
        // file's, which is no file of the plan, so the file is named `suite`.
        for diagnostic in plan.suite().iter().flat_map(|suite| &suite.diagnostics) {
            let text = self.diagnostic(SUITE_FILE, diagnostic);
            self.line(0, &text);
        }
    }

    /// The run suite's block (package SUITE-N2, `hbs_plan.md` 5): its name, its stop words
    /// (`none` when it runs to its end), its scope file (`none` when it names none), then in run
    /// order its setup with the step of its `setup` line, one line per entry naming the file
    /// scope by its file number with the entry's selection, and its teardown. A part without
    /// lines is not written, as a file scope's is not.
    fn suite(&mut self, suite: &SuiteScope) {
        let words: Vec<&str> = suite.stop_on.iter().map(|word| word.as_str()).collect();
        let stop_on = if words.is_empty() {
            "none".to_owned()
        } else {
            words.join(" ")
        };
        let scope = suite
            .file
            .map_or_else(|| "none".to_owned(), |file| file.to_string());
        self.line(
            0,
            &format!(
                "suite {} stop_on {stop_on} scope {scope}",
                suite.name.as_str()
            ),
        );
        if !suite.setup.is_empty() {
            let at = suite
                .setup_step
                .as_ref()
                .map_or_else(String::new, |step| self.at(step));
            self.line(1, &format!("setup{at}"));
            self.nodes(2, &suite.setup);
        }
        for (index, selection) in suite.selections.iter().enumerate() {
            // The entry's file scope, by the file number its `scope` line shows; `?` when the
            // plan has no file scope for it (a plan made without the builder's invariant).
            let mut text = match self.plan.scopes().get(index) {
                Some(scope) => format!("entry {}", scope.file),
                None => "entry ?".to_owned(),
            };
            for test in &selection.tests {
                let _ = write!(text, " test {}", quoted(test));
            }
            for tag in &selection.tags {
                let _ = write!(text, " tag {}", tag.as_str());
            }
            self.line(1, &text);
        }
        if !suite.teardown.is_empty() {
            let at = suite
                .teardown_step
                .as_ref()
                .map_or_else(String::new, |step| self.at(step));
            self.line(1, &format!("teardown{at}"));
            self.nodes(2, &suite.teardown);
        }
    }

    fn role(&self, role: &PlanRole) -> String {
        let mut text = format!("role {} {}", role.role.as_str(), role.type_id);
        if let Some(position) = &role.position {
            let _ = write!(text, " position {}", position.as_str());
        }
        match &role.safe {
            RoleSafe::Reach(safe) => {
                let _ = write!(
                    text,
                    " safe {} {} confirm {}",
                    safe.verb.as_str(),
                    safe.effect.as_str(),
                    self.observation(&safe.confirm)
                );
            }
            RoleSafe::Nothing => text.push_str(" sends nothing"),
            RoleSafe::NoneDeclared => text.push_str(" safe none"),
            RoleSafe::NotKnown => text.push_str(" safe unknown"),
        }
        text
    }

    fn test(&mut self, depth: usize, test: &PlanTest) {
        let head = format!("test {}{}", quoted(&test.title), self.at(&test.step));
        self.line(depth, &head);
        let inner = depth + 1;
        if let Some(id) = &test.id {
            self.line(inner, &format!("id {}", id.as_str()));
        }
        for (word, names) in [
            ("tags", &test.tags),
            ("duts", &test.duts),
            ("needs", &test.needs),
        ] {
            if !names.is_empty() {
                let listed: Vec<&str> = names.iter().map(|name| name.as_str()).collect();
                self.line(inner, &format!("{word} {}", listed.join(" ")));
            }
        }
        let on_fail = match test.on_fail {
            OnFail::Stop => "stop",
            OnFail::Continue => "continue",
        };
        self.line(inner, &format!("on fail {on_fail}"));
        if let Some(reason) = &test.skip {
            self.line(inner, &format!("skip {}", reason.as_str()));
        }
        for watch in &test.watches {
            let text = format!("watch {}", self.observer(watch));
            self.line(inner, &text);
        }
        for (word, nodes) in [
            ("setup", &test.setup),
            ("body", &test.body),
            ("teardown", &test.teardown),
        ] {
            if !nodes.is_empty() {
                self.line(inner, word);
                self.nodes(inner + 1, nodes);
            }
        }
    }

    fn nodes(&mut self, depth: usize, nodes: &[PlanNode]) {
        for node in nodes {
            self.node(depth, node);
        }
    }

    fn node(&mut self, depth: usize, node: &PlanNode) {
        let at = self.at(&node.step);
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                let mut text = format!("invoke {}.", invoke.role.as_str());
                if let Some(vendor) = &invoke.vendor {
                    let _ = write!(text, "{}.", vendor.as_str());
                }
                text.push_str(invoke.verb.as_str());
                text.push_str(&self.args(&invoke.args));
                text.push_str(&at);
                self.line(depth, &text);
                for note in &invoke.below_min {
                    self.line(depth + 1, &format!("below_min {}", note_text(note)));
                }
                self.windows(depth + 1, &invoke.windows);
            }
            PlanNodeKind::Wait { duration } => {
                let text = format!("wait {}{at}", self.value(duration));
                self.line(depth, &text);
            }
            PlanNodeKind::Check(observation) => {
                let text = format!("check {}{at}", self.observation(observation));
                self.line(depth, &text);
            }
            PlanNodeKind::Ask { text } => {
                let text = format!("ask {}{at}", self.value(text));
                self.line(depth, &text);
            }
            PlanNodeKind::Operator { text } => {
                let text = format!("operator {}{at}", self.value(text));
                self.line(depth, &text);
            }
            PlanNodeKind::Step(step) => {
                let text = match &step.title {
                    Some(title) => format!("step {}{at}", quoted(title)),
                    None => format!("step{at}"),
                };
                self.line(depth, &text);
                if let Some(slot) = &step.slot {
                    self.step_slot(depth + 1, slot);
                }
                self.nodes(depth + 1, &step.nodes);
            }
            PlanNodeKind::Call(call) => {
                let origin = match &call.origin {
                    CallOrigin::File { file } => format!("file {file}"),
                    CallOrigin::Pack { id } => format!("pack {}", id.as_text()),
                    CallOrigin::Code { id } => format!("code {}", id.as_text()),
                    CallOrigin::Procedure { file } => format!("procedure {file}"),
                };
                let mut text = format!("call {} from {origin}", call.name.as_str());
                for (param, role) in &call.roles {
                    let _ = write!(text, " {}=role({})", param.as_str(), role.as_str());
                }
                text.push_str(&self.args(&call.args));
                text.push_str(&at);
                self.line(depth, &text);
                self.nodes(depth + 1, &call.nodes);
                self.windows(depth + 1, &call.windows);
            }
            PlanNodeKind::WaitUntil {
                observation,
                timeout,
            } => {
                let text = format!(
                    "wait until {} timeout {}{at}",
                    self.observation(observation),
                    self.value(timeout)
                );
                self.line(depth, &text);
            }
            PlanNodeKind::Let { slot, reading } => {
                let text = format!("let {} = {}{at}", self.slot(*slot), self.source(reading));
                self.line(depth, &text);
            }
            PlanNodeKind::Window(window) => self.window(depth, window),
            PlanNodeKind::Start(start) => {
                let text = format!(
                    "start {}.{}{} as {}{at}",
                    start.role.as_str(),
                    start.stream.as_str(),
                    self.args(&start.args),
                    self.slot(start.slot)
                );
                self.line(depth, &text);
                self.windows(depth + 1, &start.windows);
            }
            PlanNodeKind::StartSession(start) => {
                let text = format!(
                    "start session {}.{}{} as {}{at}",
                    start.role.as_str(),
                    start.session.as_str(),
                    self.args(&start.args),
                    self.slot(start.slot)
                );
                self.line(depth, &text);
                self.windows(depth + 1, &start.windows);
            }
            PlanNodeKind::Update(update) => {
                let text = format!(
                    "update {}{}{at}",
                    self.slot(update.slot),
                    self.args(&update.args)
                );
                self.line(depth, &text);
                self.windows(depth + 1, &update.windows);
            }
            PlanNodeKind::Stop { slot } => {
                let text = format!("stop {}{at}", self.slot(*slot));
                self.line(depth, &text);
            }
            PlanNodeKind::Attach { slot } => {
                let text = format!("attach {}{at}", self.slot(*slot));
                self.line(depth, &text);
            }
            PlanNodeKind::Repeat { count, nodes } => {
                let text = format!("repeat {}{at}", self.value(count));
                self.line(depth, &text);
                self.nodes(depth + 1, nodes);
            }
            PlanNodeKind::ForEach {
                slot,
                values,
                nodes,
            } => {
                let listed: Vec<String> = values.iter().map(|value| self.value(value)).collect();
                let text = format!("for each {} in {}{at}", self.slot(*slot), listed.join(", "));
                self.line(depth, &text);
                self.nodes(depth + 1, nodes);
            }
        }
    }

    /// `step_slot <length> (start | grid)` and the lines under the slot (`hbs_plan.md`
    /// "SLOT-C"): a judging line, an ordered expectation's head line with its `then` lines under
    /// it, an end read `expect … at end`, a `let`. The slot line has no place: a `StepSlot`
    /// holds the line's source, not its step reference.
    fn step_slot(&mut self, depth: usize, slot: &StepSlot) {
        let anchor = match slot.anchor {
            PlannedAnchor::Start => "start",
            PlannedAnchor::Grid => "grid",
        };
        let text = format!("step_slot {} {anchor}", self.value(&slot.length));
        self.line(depth, &text);
        for entry in &slot.entries {
            match entry {
                SlotEntry::Observer(observer) => {
                    let text = self.observer(observer);
                    self.line(depth + 1, &text);
                }
                SlotEntry::Ordered(ordered) => self.ordered(depth + 1, ordered),
                SlotEntry::EndRead(read) => {
                    let text = format!(
                        "expect {} at end{}",
                        self.observation(&read.observation),
                        self.at(&read.step)
                    );
                    self.line(depth + 1, &text);
                }
                SlotEntry::Let(bound) => {
                    let text = format!(
                        "let {} = {}{}",
                        self.slot(bound.slot),
                        self.source(&bound.reading),
                        self.at(&bound.step)
                    );
                    self.line(depth + 1, &text);
                }
            }
        }
    }

    /// An ordered expectation: its head line, and its `then` lines under it.
    fn ordered(&mut self, depth: usize, ordered: &OrderedExpect) {
        let mut lines = ordered.lines.iter();
        if let Some(head) = lines.next() {
            let text = self.observer(head);
            self.line(depth, &text);
        }
        for then in lines {
            let text = format!(
                "then {}{}",
                self.observation(&then.observation),
                self.at(&then.step)
            );
            self.line(depth + 1, &text);
        }
    }

    fn windows(&mut self, depth: usize, windows: &[PlanWindow]) {
        for window in windows {
            self.window(depth, window);
        }
    }

    fn window(&mut self, depth: usize, window: &PlanWindow) {
        let anchor = match window.anchor {
            WindowAnchor::Action => "action",
            WindowAnchor::Call => "call",
            WindowAnchor::Block => "block",
        };
        let mut text = format!("within {anchor} ");
        if let Some(delay) = &window.delay {
            let _ = write!(text, "{} .. ", self.value(delay));
        }
        text.push_str(&self.value(&window.length));
        if window.full {
            text.push_str(" full");
        }
        text.push_str(&self.at(&window.step));
        self.line(depth, &text);
        for entry in &window.entries {
            let text = match entry {
                WindowEntry::Observer(observer) => self.observer(observer),
                WindowEntry::Let(bound) => format!(
                    "let {} = {}{}",
                    self.slot(bound.slot),
                    self.source(&bound.reading),
                    self.at(&bound.step)
                ),
                WindowEntry::Ordered(ordered) => {
                    self.ordered(depth + 1, ordered);
                    continue;
                }
            };
            self.line(depth + 1, &text);
        }
    }

    fn observer(&self, observer: &Observer) -> String {
        let mode = match observer.mode {
            ObserveMode::Expect => "expect",
            ObserveMode::Always => "always",
            ObserveMode::Never => "never",
        };
        let mut text = format!("{mode} {}", self.observation(&observer.observation));
        if let Some(hold) = &observer.hold {
            let _ = write!(text, " for {}", self.value(hold));
        }
        if observer.stimulus_unconfirmed {
            text.push_str(" stimulus_unconfirmed");
        }
        text.push_str(&self.at(&observer.step));
        text
    }

    fn observation(&self, observation: &Observation) -> String {
        let test = match &observation.test {
            PlanTestExpr::Compare { op, value } => {
                format!("{} {}", op.as_str(), self.value(value))
            }
            PlanTestExpr::InRange { low, high } => {
                format!("in {} .. {}", self.value(low), self.value(high))
            }
            PlanTestExpr::Near {
                op,
                center,
                tolerance,
            } => format!(
                "{} {} +- {}",
                op.as_str(),
                self.value(center),
                self.value(tolerance)
            ),
            PlanTestExpr::Contains(value) => format!("contains {}", self.value(value)),
            PlanTestExpr::Matches(value) => format!("matches {}", self.value(value)),
            PlanTestExpr::Occurs => "occurs".to_owned(),
        };
        format!("{} {test}", self.source(&observation.source))
    }

    fn source(&self, source: &ObservedSource) -> String {
        match source {
            ObservedSource::Reading(reading) => {
                let mut text = format!(
                    "{}.{}:{}",
                    reading.role.as_str(),
                    reading.reading.as_str(),
                    reading.field.as_str()
                );
                text.push_str(&self.args(&reading.args));
                text.push_str(match reading.class {
                    ReadingClass::Level => " level",
                    ReadingClass::Event => " event",
                });
                if let Some(period) = reading.poll_period {
                    let _ = write!(text, " poll {}", nanos_text(period));
                }
                if let Some(period) = reading.effective_period {
                    let _ = write!(text, " effective {}", nanos_text(period));
                }
                text
            }
            ObservedSource::Code {
                id,
                args,
                roles,
                output,
            } => {
                let mut text = format!("call {}", id.as_text());
                for (param, role) in roles {
                    let _ = write!(text, " {}=role({})", param.as_str(), role.as_str());
                }
                let _ = write!(text, "{} -> {}", self.args(args), output.as_str());
                text
            }
            ObservedSource::Slot(slot) => self.slot(*slot),
            ObservedSource::Handle(read) => {
                let field = match &read.field {
                    crate::session::HandleField::State => " state".to_owned(),
                    crate::session::HandleField::Field(field) => {
                        format!(" field {}", field.as_str())
                    }
                };
                let mut text = format!("handle {}{field} level", self.slot(read.slot));
                if let Some(period) = read.poll_period {
                    let _ = write!(text, " poll {}", nanos_text(period));
                }
                text
            }
        }
    }

    /// ` name=value` for each argument, in order.
    fn args(&self, args: &[(hbs_schema::Name, PlanValue)]) -> String {
        let mut text = String::new();
        for (name, value) in args {
            let _ = write!(text, " {}={}", name.as_str(), self.value(value));
        }
        text
    }

    fn value(&self, value: &PlanValue) -> String {
        match value {
            PlanValue::Literal(value) => value_text(value),
            PlanValue::Dut { path, value } => format!("$dut.{path}({})", value_text(value)),
            PlanValue::Slot(slot) => self.slot(*slot),
            PlanValue::Default(value) => format!("default({})", value_text(value)),
            PlanValue::Secret(crate::session::SecretSource::Stored(name)) => {
                format!("secret({})", name.as_str())
            }
            PlanValue::Secret(crate::session::SecretSource::Sensitive(slot)) => {
                format!("sensitive({})", self.slot(*slot))
            }
        }
    }

    /// `$<name>#<id>`: the name of the slot and its id, which tells two slots of one name
    /// apart.
    fn slot(&self, slot: SlotId) -> String {
        let found = usize::try_from(slot.0)
            .ok()
            .and_then(|index| self.plan.slots().get(index));
        match found {
            Some(found) => format!("${}#{}", found.name.as_str(), slot.0),
            None => format!("$#{}", slot.0),
        }
    }

    /// ` at <file>:<line> <path>`: the file by its index in the plan's files, or by its digest
    /// when the plan does not list it.
    fn at(&self, step: &StepRef) -> String {
        let file = self.file(&step.input);
        let path: Vec<String> = step.path.iter().map(ScopeSeg::as_text).collect();
        format!(" at {file}:{} {}", step.line, path.join("/"))
    }

    /// A file by its index in the plan's files, or by its digest when the plan does not list
    /// it.
    fn file(&self, input: &Digest) -> String {
        self.plan
            .files()
            .iter()
            .position(|digest| digest == input)
            .map_or_else(|| input.as_str().to_owned(), |index| index.to_string())
    }

    /// `diagnostic <file> <start>..<end> <severity> <layer> <kind>[ <data>]`; `<file>` is a file
    /// number of the plan, or `suite` for the suite file.
    fn diagnostic(&self, file: impl std::fmt::Display, diagnostic: &Diagnostic) -> String {
        let mut text = format!(
            "diagnostic {file} {}..{} {} {} {}",
            diagnostic.range.start,
            diagnostic.range.end,
            diagnostic.severity.as_str(),
            diagnostic.layer.as_str(),
            diagnostic.kind.0
        );
        match &diagnostic.data {
            DiagnosticData::None => {}
            DiagnosticData::Limit(note) => {
                let _ = write!(text, " limit {}", note_text(note));
            }
            DiagnosticData::Profile { profile, limit } => {
                let _ = write!(text, " profile {}", profile.as_str());
                if let Some(note) = limit {
                    let _ = write!(text, " limit {}", note_text(note));
                }
            }
            DiagnosticData::SafeOrder { profile, role } => {
                let _ = write!(
                    text,
                    " profile {} safe_order {}",
                    profile.as_str(),
                    role.as_str()
                );
            }
            DiagnosticData::File { input } => {
                let _ = write!(text, " file {}", self.file(input));
            }
            // A kind of data this version does not know (`DiagnosticData` is non-exhaustive).
            _ => text.push_str(" ?"),
        }
        text
    }
}

/// `<limit> <limit kind> bound <bound> got <value> from <from>`.
fn note_text(note: &LimitNote) -> String {
    format!(
        "{} {} bound {} got {} from {}",
        note.limit,
        note.limit_kind.as_str(),
        note.bound,
        note.got,
        note.from
    )
}

/// A value in the plan text: a quantity in its standard text (`12 V`), an integer in decimal,
/// a `bool` as `true` or `false`, a text in double quotes, a word as it is, bytes as
/// `hex"01 AB"`, an address as `0x` and upper-case hexadecimal, a path in single quotes, a role
/// as `role(<name>)`, a unit as `unit(<symbol>)`.
pub(crate) fn value_text(value: &Value) -> String {
    match value {
        Value::Quantity(quantity) => quantity.to_string(),
        Value::Int(number) => number.to_string(),
        Value::Bool(truth) => truth.to_string(),
        Value::Text(text) => quoted(text),
        Value::Word(word) => word.as_str().to_owned(),
        Value::Bytes(bytes) => {
            let pairs: Vec<String> = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
            format!("hex\"{}\"", pairs.join(" "))
        }
        Value::Address(address) => format!("0x{address:X}"),
        Value::Path(path) => format!("'{}'", path.replace('\'', "''")),
        Value::Role(role) => format!("role({})", role.as_str()),
        Value::Unit(unit) => format!("unit({})", unit.symbol),
        _ => "?".to_owned(),
    }
}

/// A text in double quotes: `\` and `"` are escaped with `\`, a line feed, a carriage return
/// and a tab are `\n`, `\r`, `\t`, and every other control character is `\u{<hex>}`.
pub(crate) fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for letter in text.chars() {
        match letter {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if control.is_control() => {
                let _ = write!(out, "\\u{{{:x}}}", u32::from(control));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// A period in the largest of `s`, `ms`, `us`, `ns` that holds it as a whole number.
pub(crate) fn nanos_text(period: Nanos) -> String {
    let Nanos(ns) = period;
    for (size, symbol) in [(1_000_000_000, "s"), (1_000_000, "ms"), (1_000, "us")] {
        if ns % size == 0 {
            return format!("{} {symbol}", ns / size);
        }
    }
    format!("{ns} ns")
}

/// The type of a slot's value: the dimension word of a quantity, the type word otherwise.
fn value_type_text(value_type: &ValueType) -> String {
    match value_type {
        ValueType::Quantity(dimension) => dimension_text(dimension),
        ValueType::Int => "int".to_owned(),
        ValueType::Bool => "bool".to_owned(),
        ValueType::Text => "text".to_owned(),
        ValueType::Enum(words) => {
            let listed: Vec<&str> = words.iter().map(|word| word.as_str()).collect();
            format!("({})", listed.join("|"))
        }
        ValueType::Bytes => "bytes".to_owned(),
        ValueType::Address => "address".to_owned(),
        ValueType::Path => "path".to_owned(),
        ValueType::Image => "image".to_owned(),
        ValueType::Role(type_name) => type_name.as_str().to_owned(),
        ValueType::Unit => "unit".to_owned(),
        _ => "?".to_owned(),
    }
}

/// The word of a dimension: the words of design 6.8, `data` and `data_rate` for the two
/// dimensions the design gives no word, the qualified name of a pack dimension.
fn dimension_text(dimension: &Dimension) -> String {
    let word = match dimension {
        Dimension::Voltage => "voltage",
        Dimension::Current => "current",
        Dimension::Power => "power",
        Dimension::Resistance => "resistance",
        Dimension::Frequency => "frequency",
        Dimension::Duration => "duration",
        Dimension::Ratio => "ratio",
        Dimension::Temperature => "temperature",
        Dimension::Data => "data",
        Dimension::DataRate => "data_rate",
        Dimension::Pressure => "pressure",
        Dimension::Force => "force",
        Dimension::Length => "length",
        Dimension::Mass => "mass",
        Dimension::Energy => "energy",
        Dimension::Capacitance => "capacitance",
        Dimension::Inductance => "inductance",
        Dimension::Pack(name) => name.as_str(),
        _ => "?",
    };
    word.to_owned()
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Digest, Layer, Nanos, Severity};
    use hbs_text::ByteRange;

    use super::{nanos_text, quoted, render};
    use crate::plan::{FileScope, Plan, PlanParts};

    fn digest(fill: char) -> Digest {
        let text = format!("sha256:{}", String::from(fill).repeat(64));
        Digest::new(&text).unwrap_or_else(|| panic!("{text} is a digest"))
    }

    /// A plan of one file and no test, with `scopes` and `diagnostics` as given: the parts are
    /// not checked, as a fixture's are not.
    fn plan_of(scopes: Vec<FileScope>, diagnostics: Vec<Diagnostic>) -> Plan {
        Plan::new(PlanParts {
            files: vec![digest('a')],
            profile: None,
            roles: Vec::new(),
            scopes,
            tests: Vec::new(),
            slots: Vec::new(),
            diagnostics,
            foreign: Vec::new(),
            suite: None,
            captures: Vec::new(),
        })
    }

    #[test]
    fn a_scope_whose_tests_are_not_in_the_plan_is_shown_as_such() {
        // `tests: 0..2` of a plan without tests: the broken range is written, not a scope
        // without tests.
        let plan = plan_of(
            vec![FileScope {
                file: 0,
                setup: Vec::new(),
                teardown: Vec::new(),
                tests: 0..2,
            }],
            Vec::new(),
        );
        assert!(render(&plan).ends_with("scope 0\n  tests ? 0..2\n"));
        // An empty range of a plan without tests is a scope without tests.
        let empty = plan_of(
            vec![FileScope {
                file: 0,
                setup: Vec::new(),
                teardown: Vec::new(),
                tests: 0..0,
            }],
            Vec::new(),
        );
        assert!(render(&empty).ends_with("scope 0\n"));
    }

    #[test]
    fn an_earlier_file_the_plan_does_not_list_is_written_by_its_digest() {
        let conflict = |input: Digest| {
            Diagnostic::paired(
                Severity::Error,
                Layer::Binding,
                DiagnosticKind("role-conflict"),
                ByteRange { start: 4, end: 8 },
                hbs_schema::language::LocalizedText {
                    english: String::new(),
                    korean: String::new(),
                },
                DiagnosticData::File { input },
            )
        };
        let listed = render(&plan_of(Vec::new(), vec![conflict(digest('a'))]));
        assert!(listed.ends_with("diagnostic 0 4..8 error binding role-conflict file 0\n"));
        let other = render(&plan_of(Vec::new(), vec![conflict(digest('b'))]));
        let expected = format!(
            "diagnostic 0 4..8 error binding role-conflict file {}\n",
            digest('b').as_str()
        );
        assert!(other.ends_with(&expected), "{other}");
    }

    #[test]
    fn a_period_is_written_in_the_largest_whole_unit() {
        assert_eq!(nanos_text(Nanos(100_000_000)), "100 ms");
        assert_eq!(nanos_text(Nanos(2_000_000_000)), "2 s");
        assert_eq!(nanos_text(Nanos(1_500)), "1500 ns");
        assert_eq!(nanos_text(Nanos(3_000)), "3 us");
        assert_eq!(nanos_text(Nanos(0)), "0 s");
    }

    #[test]
    fn a_text_is_quoted_with_its_escapes() {
        assert_eq!(quoted("BOOT OK"), "\"BOOT OK\"");
        assert_eq!(quoted("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(quoted("1\n2\r3\t4"), "\"1\\n2\\r3\\t4\"");
        assert_eq!(quoted("\u{1}"), "\"\\u{1}\"");
        assert_eq!(quoted("부팅"), "\"부팅\"");
    }
}
