//! Small helpers that the plan fixtures are written with.
//!
//! A helper puts given values into a plan part; it decides nothing. Every line number, text,
//! value and duration of a fixture is written where the fixture calls the helper. Ranges and
//! line ids are taken from the embedded test file by line number and text, and a text that
//! does not stand where it was declared stops with a `panic!` that names the fixture.

use hbs_schema::fixtures::{amps, name, step, type_id, volts};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, EffectClass, Layer, LimitNote, Nanos,
    ScopeSeg, Severity, StepRef, Value,
};
use hbs_script::CompareOp;
use hbs_script::fixtures::{line_id, token};
use hbs_text::{ByteRange, TextDocument};

use crate::{
    Invoke, Observation, ObserveMode, Observer, PlanKind, PlanNode, PlanNodeKind, PlanRole,
    PlanSafe, PlanTestExpr, PlanWindow, SourceMap,
};

/// The poll period of every reading of `supply@1`: 100 ms.
pub(crate) const POLL: Nanos = Nanos(100_000_000);

/// One second.
pub(crate) const SECOND: Nanos = Nanos(1_000_000_000);

/// 100 ms, the `wait` of the scenarios.
pub(crate) const MS_100: Nanos = Nanos(100_000_000);

/// One scenario test file: the document the plan points into and the digest its steps cite.
pub(crate) struct File {
    fixture: &'static str,
    document: TextDocument,
    digest: Digest,
}

impl File {
    pub(crate) fn new(fixture: &'static str, document: TextDocument, digest: Digest) -> File {
        File {
            fixture,
            document,
            digest,
        }
    }

    /// The source of line `line`, whose content after its indentation is exactly `text`.
    pub(crate) fn source(&self, line: usize, text: &str) -> SourceMap {
        let range = token(self.fixture, &self.document, line, text, 1);
        let content = self
            .document
            .lines()
            .get(line - 1)
            .map(|found| found.content);
        let indented = content.and_then(|content| {
            self.document.text(ByteRange {
                start: content.start,
                end: range.start,
            })
        });
        let whole = content.is_some_and(|content| content.end == range.end)
            && indented.is_some_and(|indent| indent.bytes().all(|byte| byte == b' '));
        if !whole {
            panic!(
                "{}: line {line} is not `{text}` after its indentation",
                self.fixture
            );
        }
        SourceMap {
            line: line_id(self.fixture, &self.document, line),
            range,
        }
    }

    /// The range of the `occurrence`-th `text` in line `line`.
    pub(crate) fn token(&self, line: usize, text: &str, occurrence: usize) -> ByteRange {
        token(self.fixture, &self.document, line, text, occurrence)
    }

    /// The step of line `line` inside the scopes `path`.
    pub(crate) fn step(&self, line: u32, path: &[ScopeSeg]) -> StepRef {
        step(&self.digest, line, path)
    }
}

/// The path of a body line of test `k` (from 1).
pub(crate) fn body(k: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(k)]
}

/// The path of a line in the `setup` of test `k`.
pub(crate) fn setup(k: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(k), ScopeSeg::Setup]
}

/// The path of a line in the `teardown` of test `k`.
pub(crate) fn teardown(k: u32) -> Vec<ScopeSeg> {
    vec![ScopeSeg::File, ScopeSeg::Test(k), ScopeSeg::Teardown]
}

pub(crate) fn word(text: &str) -> Value {
    Value::Word(name(text))
}

/// A voltage in `V`.
pub(crate) fn v(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(volts(mantissa, scale))
}

/// A current in `A`.
pub(crate) fn a(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(amps(mantissa, scale))
}

/// What is read from the single-valued reading `reading` of `role` (the field has the
/// reading's name), polled every 100 ms.
pub(crate) fn observe(role: &str, reading: &str, test: PlanTestExpr) -> Observation {
    Observation {
        role: name(role),
        reading: name(reading),
        field: name(reading),
        poll_period: POLL,
        test,
    }
}

pub(crate) fn in_range(low: Value, high: Value) -> PlanTestExpr {
    PlanTestExpr::InRange { low, high }
}

pub(crate) fn equals(value: Value) -> PlanTestExpr {
    PlanTestExpr::Compare {
        op: CompareOp::Eq,
        value,
    }
}

/// A `supply@1` role: the safe state is `off`, confirmed by `output == off`.
pub(crate) fn supply_role(role: &str) -> PlanRole {
    PlanRole {
        role: name(role),
        type_id: type_id("supply", 1),
        safe: PlanSafe {
            verb: name("off"),
            effect: EffectClass::DeEnergize,
            confirm: observe(role, "output", equals(word("off"))),
        },
    }
}

/// An action line.
pub(crate) struct Action<'a> {
    pub(crate) line: u32,
    pub(crate) path: Vec<ScopeSeg>,
    pub(crate) text: &'a str,
    pub(crate) role: &'a str,
    pub(crate) verb: &'a str,
    pub(crate) args: Vec<(&'a str, Value)>,
    pub(crate) below_min: Vec<LimitNote>,
    pub(crate) window: Option<PlanWindow>,
}

pub(crate) fn action(file: &File, action: Action<'_>) -> PlanNode {
    PlanNode {
        step: file.step(action.line, &action.path),
        source: file.source(action.line as usize, action.text),
        kind: PlanNodeKind::Invoke(Invoke {
            role: name(action.role),
            verb: name(action.verb),
            args: action
                .args
                .into_iter()
                .map(|(arg, value)| (name(arg), value))
                .collect(),
            below_min: action.below_min,
            window: action.window,
        }),
    }
}

/// `ROLE.VERB` without arguments, below-minimum notes or window.
pub(crate) fn bare(
    file: &File,
    line: u32,
    path: Vec<ScopeSeg>,
    role: &str,
    verb: &str,
) -> PlanNode {
    let text = format!("{role}.{verb}");
    action(
        file,
        Action {
            line,
            path,
            text: &text,
            role,
            verb,
            args: Vec::new(),
            below_min: Vec::new(),
            window: None,
        },
    )
}

/// `main.set voltage=12V limit=2A` at line `line`.
pub(crate) fn set_12_2(file: &File, line: u32, path: Vec<ScopeSeg>) -> PlanNode {
    action(
        file,
        Action {
            line,
            path,
            text: "main.set voltage=12V limit=2A",
            role: "main",
            verb: "set",
            args: vec![("voltage", v(12, 0)), ("limit", a(2, 0))],
            below_min: Vec::new(),
            window: None,
        },
    )
}

/// A `within` window at line `line` of the body of test `k`.
pub(crate) fn window(
    file: &File,
    line: u32,
    k: u32,
    text: &str,
    length: Nanos,
    observers: Vec<Observer>,
) -> PlanWindow {
    PlanWindow {
        step: file.step(line, &body(k)),
        source: file.source(line as usize, text),
        length,
        observers,
    }
}

/// A judging line in a window of the body of test `k`.
pub(crate) fn observer(
    file: &File,
    line: u32,
    k: u32,
    text: &str,
    mode: ObserveMode,
    observation: Observation,
) -> Observer {
    Observer {
        step: file.step(line, &body(k)),
        source: file.source(line as usize, text),
        mode,
        observation,
    }
}

/// An `expect` outside a window.
pub(crate) fn check(
    file: &File,
    line: u32,
    path: Vec<ScopeSeg>,
    text: &str,
    observation: Observation,
) -> PlanNode {
    PlanNode {
        step: file.step(line, &path),
        source: file.source(line as usize, text),
        kind: PlanNodeKind::Check(observation),
    }
}

/// A `wait` line of the body of test `k`.
pub(crate) fn wait(file: &File, line: u32, k: u32, text: &str, duration: Nanos) -> PlanNode {
    PlanNode {
        step: file.step(line, &body(k)),
        source: file.source(line as usize, text),
        kind: PlanNodeKind::Wait { duration },
    }
}

/// The warning `window-from-send` on the keyword of the `always` line `line`.
pub(crate) fn window_from_send(file: &File, line: usize) -> Diagnostic {
    Diagnostic {
        severity: Severity::Warning,
        layer: Layer::Binding,
        kind: DiagnosticKind(PlanKind::WindowFromSend.as_str()),
        range: file.token(line, "always", 1),
        message: "always judges from the send instant: the window has no delay".to_owned(),
        data: DiagnosticData::None,
    }
}

/// The error `limit-exceeded` on the `occurrence`-th `text` of line `line`, with its note.
pub(crate) fn limit_exceeded(file: &File, line: usize, text: &str, note: LimitNote) -> Diagnostic {
    Diagnostic {
        severity: Severity::Error,
        layer: Layer::Binding,
        kind: DiagnosticKind(PlanKind::LimitExceeded.as_str()),
        range: file.token(line, text, 1),
        message: format!("{text} is above {}", note.limit),
        data: DiagnosticData::Limit(note),
    }
}
