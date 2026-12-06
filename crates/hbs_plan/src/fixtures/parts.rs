//! Small helpers that the plan fixtures are written with.
//!
//! A helper puts given values into a plan part; it decides nothing. Every line number, text,
//! value and duration of a fixture is written where the fixture calls the helper. Ranges and
//! line ids are taken from the embedded test file by line number and text, and a text that
//! does not stand where it was declared stops with a `panic!` that names the fixture.

use hbs_catalog::ReadingClass;
use hbs_schema::fixtures::{amps, millis, name, seconds, step, type_id, volts};
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Digest, EffectClass, Layer, LimitNote, Nanos,
    ScopeSeg, Severity, StepRef, Value,
};
use hbs_script::fixtures::{line_id, token};
use hbs_script::{CompareOp, OnFail};
use hbs_text::{ByteRange, TextDocument};

use crate::plan::PlanParts;
use crate::{
    FileScope, Invoke, Observation, ObserveMode, ObservedReading, ObservedSource, Observer, Plan,
    PlanKind, PlanNode, PlanNodeKind, PlanRole, PlanSafe, PlanTest, PlanTestExpr, PlanValue,
    PlanWindow, RoleSafe, SourceMap, WindowAnchor, WindowEntry,
};

/// The poll period of every level of the std pack and of the demo pack: 100 ms.
pub(crate) const POLL: Nanos = Nanos(100_000_000);

/// One scenario file: the document the plan points into, the digest its steps cite and its
/// index in the plan's files.
pub(crate) struct File {
    fixture: &'static str,
    document: TextDocument,
    digest: Digest,
    index: u32,
}

impl File {
    /// The first file of a plan.
    pub(crate) fn new(fixture: &'static str, document: TextDocument, digest: Digest) -> File {
        File::at(fixture, document, digest, 0)
    }

    /// A file at `index` in the plan's files.
    pub(crate) fn at(
        fixture: &'static str,
        document: TextDocument,
        digest: Digest,
        index: u32,
    ) -> File {
        File {
            fixture,
            document,
            digest,
            index,
        }
    }

    /// The digest of the file.
    pub(crate) fn digest(&self) -> Digest {
        self.digest.clone()
    }

    /// The source of line `line`, whose content after its indentation is exactly `text`, or
    /// `text` and then spaces and a comment.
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
        let after = content.and_then(|content| {
            self.document.text(ByteRange {
                start: range.end,
                end: content.end,
            })
        });
        let rest_is_comment = after.is_some_and(|after| {
            let comment = after.trim_start_matches(' ');
            after.is_empty() || (comment.starts_with('#') && comment.len() < after.len())
        });
        let whole = rest_is_comment
            && indented.is_some_and(|indent| indent.bytes().all(|byte| byte == b' '));
        if !whole {
            panic!(
                "{}: line {line} is not `{text}` after its indentation",
                self.fixture
            );
        }
        SourceMap {
            file: self.index,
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

/// `path` followed by `segment`.
pub(crate) fn inside(path: &[ScopeSeg], segment: ScopeSeg) -> Vec<ScopeSeg> {
    let mut inner = path.to_vec();
    inner.push(segment);
    inner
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

/// A duration in `s`.
pub(crate) fn s(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(seconds(mantissa, scale))
}

/// A duration in `ms`.
pub(crate) fn ms(mantissa: i128, scale: u8) -> Value {
    Value::Quantity(millis(mantissa, scale))
}

/// A value as written.
pub(crate) fn lit(value: Value) -> PlanValue {
    PlanValue::Literal(value)
}

/// What the stage-1 binding reads from the single-valued level `reading` of `role` (the
/// field has the reading's name), polled every 100 ms, without an estimate of the effective
/// period.
pub(crate) fn observe(role: &str, reading: &str, test: PlanTestExpr) -> Observation {
    Observation {
        source: ObservedSource::Reading(ObservedReading {
            role: name(role),
            reading: name(reading),
            field: name(reading),
            args: Vec::new(),
            class: ReadingClass::Level,
            poll_period: Some(POLL),
            effective_period: None,
        }),
        test,
    }
}

pub(crate) fn in_range(low: Value, high: Value) -> PlanTestExpr {
    PlanTestExpr::InRange {
        low: lit(low),
        high: lit(high),
    }
}

pub(crate) fn equals(value: Value) -> PlanTestExpr {
    PlanTestExpr::Compare {
        op: CompareOp::Eq,
        value: lit(value),
    }
}

/// A role whose type's safe state is the same for every role (`safe = { verb, confirm }`): the
/// verb, its effect class, and the level `reading` of the role compared `==` with `word`.
pub(crate) fn fixed_role(
    role: &str,
    type_name: &str,
    verb: &str,
    effect: EffectClass,
    reading: &str,
    confirmed: &str,
) -> PlanRole {
    PlanRole {
        role: name(role),
        type_id: type_id(type_name, 1),
        position: None,
        safe: RoleSafe::Reach(PlanSafe {
            verb: name(verb),
            effect,
            confirm: observe(role, reading, equals(word(confirmed))),
        }),
    }
}

/// A `supply@1` role: the safe state is `off`, confirmed by `output == off`.
pub(crate) fn supply_role(role: &str) -> PlanRole {
    fixed_role(
        role,
        "supply",
        "off",
        EffectClass::DeEnergize,
        "output",
        "off",
    )
}

/// A test of the stage-1 binding: a head of the `test` line only (no `id`, `tags`, `duts`,
/// `needs`, `watch`, and `on fail stop`), not skipped.
pub(crate) fn test(
    file: &File,
    line: u32,
    k: u32,
    title: &str,
    sections: [Vec<PlanNode>; 3],
) -> PlanTest {
    let [setup, body_nodes, teardown] = sections;
    PlanTest {
        step: file.step(line, &body(k)),
        source: file.source(line as usize, &format!("test {title}")),
        title: title.to_owned(),
        id: None,
        tags: Vec::new(),
        duts: Vec::new(),
        needs: Vec::new(),
        on_fail: OnFail::Stop,
        watches: Vec::new(),
        skip: None,
        setup,
        body: body_nodes,
        teardown,
    }
}

/// The plan of one test file with one file scope without file `setup` and `teardown`, bound
/// to the profile `profile`, without slots and without foreign diagnostics.
pub(crate) fn single(
    digest: Digest,
    profile: &str,
    roles: Vec<PlanRole>,
    tests: Vec<PlanTest>,
    diagnostics: Vec<Diagnostic>,
) -> Plan {
    let count = tests.len();
    Plan::assemble(PlanParts {
        files: vec![digest],
        profile: Some(name(profile)),
        roles,
        scopes: vec![FileScope {
            file: 0,
            setup: Vec::new(),
            teardown: Vec::new(),
            tests: 0..count,
        }],
        tests,
        slots: Vec::new(),
        diagnostics,
        foreign: Vec::new(),
        suite: None,
        captures: Vec::new(),
    })
}

/// An action line.
pub(crate) struct Action<'a> {
    pub(crate) line: u32,
    pub(crate) path: Vec<ScopeSeg>,
    pub(crate) text: &'a str,
    pub(crate) role: &'a str,
    pub(crate) verb: &'a str,
    pub(crate) args: Vec<(&'a str, PlanValue)>,
    pub(crate) below_min: Vec<LimitNote>,
    pub(crate) windows: Vec<PlanWindow>,
}

pub(crate) fn action(file: &File, action: Action<'_>) -> PlanNode {
    PlanNode {
        step: file.step(action.line, &action.path),
        source: file.source(action.line as usize, action.text),
        kind: PlanNodeKind::Invoke(Invoke {
            role: name(action.role),
            vendor: None,
            verb: name(action.verb),
            args: action
                .args
                .into_iter()
                .map(|(arg, value)| (name(arg), value))
                .collect(),
            below_min: action.below_min,
            windows: action.windows,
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
            windows: Vec::new(),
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
            args: vec![("voltage", lit(v(12, 0))), ("limit", lit(a(2, 0)))],
            below_min: Vec::new(),
            windows: Vec::new(),
        },
    )
}

/// A window under an action at line `line` inside `path`, without a delay and `full`, ending
/// `length` (as written) after the reply.
pub(crate) fn window(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    text: &str,
    length: Value,
    entries: Vec<WindowEntry>,
) -> PlanWindow {
    PlanWindow {
        step: file.step(line, path),
        source: file.source(line as usize, text),
        anchor: WindowAnchor::Action,
        delay: None,
        length: lit(length),
        full: false,
        entries,
    }
}

/// A judging line at line `line` inside `path`, without a hold, its stimulus not marked.
pub(crate) fn observer(
    file: &File,
    line: u32,
    path: &[ScopeSeg],
    text: &str,
    mode: ObserveMode,
    observation: Observation,
) -> WindowEntry {
    WindowEntry::Observer(Observer {
        step: file.step(line, path),
        source: file.source(line as usize, text),
        mode,
        observation,
        hold: None,
        stimulus_unconfirmed: false,
    })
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

/// A `wait` line inside `path`, its duration as written.
pub(crate) fn wait(
    file: &File,
    line: u32,
    path: Vec<ScopeSeg>,
    text: &str,
    duration: PlanValue,
) -> PlanNode {
    PlanNode {
        step: file.step(line, &path),
        source: file.source(line as usize, text),
        kind: PlanNodeKind::Wait { duration },
    }
}

/// A diagnostic of the binding layer of `kind`, with its severity, on `range`.
pub(crate) fn binding(kind: PlanKind, range: ByteRange, data: DiagnosticData) -> Diagnostic {
    Diagnostic {
        translation: None,
        severity: kind.severity(),
        layer: Layer::Binding,
        kind: DiagnosticKind(kind.as_str()),
        range,
        message: kind.as_str().to_owned(),
        data,
    }
}

/// The warning `window-from-send` on the keyword of the `always` line `line`.
pub(crate) fn window_from_send(file: &File, line: usize) -> Diagnostic {
    Diagnostic {
        translation: None,
        severity: Severity::Warning,
        layer: Layer::Binding,
        kind: DiagnosticKind(PlanKind::WindowFromSend.as_str()),
        range: file.token(line, "always", 1),
        message: "always judges from the send instant: the window has no delay".to_owned(),
        data: DiagnosticData::None,
    }
}

/// The error `limit-exceeded` on the first `text` of line `line`, with its note.
pub(crate) fn limit_exceeded(file: &File, line: usize, text: &str, note: LimitNote) -> Diagnostic {
    Diagnostic {
        translation: None,
        severity: Severity::Error,
        layer: Layer::Binding,
        kind: DiagnosticKind(PlanKind::LimitExceeded.as_str()),
        range: file.token(line, text, 1),
        message: format!("{text} is above {}", note.limit),
        data: DiagnosticData::Limit(note),
    }
}
