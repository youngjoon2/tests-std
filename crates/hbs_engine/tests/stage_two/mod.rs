//! Contract 29d as package S2-N14 runs it (description document, sections 16.2 to 16.15):
//! every node form of contract 25, and the streams of bundle B (subscriptions,
//! barriers, watermarks, the lines that observe an event reading), on the twins of the std
//! pack with the example profile `ecu_a` (`hbs_sim::World` as the port, `hbs_sim.md` 16.14).
//!
//! The cases are the rows of 3.4.4 and the declarations of section 16.2 item 3, written from
//! their text: the plan is built with `hbs_plan::build_run` against the declarations the
//! engine is then given, the port is the twin port of the harness with hooks for the answers
//! and the stream messages a case scripts, and the expectation is the record line by line,
//! each line written short by [`describe`]. The scenarios (row r3) run in `scenarios` on the
//! twins served as the simulator host serves them, and `stream_faults` on the replay of its
//! transcript, against the reference records.

mod calc;
mod declarations;
mod forms;
mod fx_end;
mod fx_eng2;
mod fx_eng3;
mod guard;
mod never;
mod properties;
mod runs;
mod scenarios;
mod scopes;
mod slots;
mod streams;

use std::sync::Arc;

use hbs_bench::fixtures::{dut_ecu_a, sim_ecu_a};
use hbs_bench::{DutProfile, SimModel};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::std_registry;
use hbs_engine::{
    CallParts, Effect, Engine, EngineError, ExchangeOutcome, Input, ItemIn, OpenedRole,
    StreamBatch, StreamItem, roles_to_open,
};
use hbs_plan::fixtures::{
    runnable_pair, runnable_s1_boot, runnable_s2_flash, runnable_s3_cycle, runnable_stream_faults,
    runnable_suite,
};
use hbs_plan::{DutInput, ImageFact, Plan, PlanInput, RunnablePlan, SourceFile};
use hbs_record::{ActionOutcome, EventBody, LineThrough, LineValue, StreamItemLine, StreamRef};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{
    ClockName, Digest, Nanos, Origin, ScopeSeg, StepRef, TimeInterval, Value, Verdict, VerdictKind,
};
use hbs_text::TextDocument;

use crate::harness::{Asked, Feed, Hooked, Port, Ran, Twin, config, drive_probed, point, time_of};

/// One millisecond, in ns.
pub const MS: u64 = 1_000_000;

pub fn new(plan: RunnablePlan, registry: Registry, dut: DutProfile) -> Result<Engine, EngineError> {
    Engine::new(plan, Arc::new(registry), Arc::new(dut), config())
}

/// What `Engine::new` answered, without the engine.
pub fn answer(plan: RunnablePlan, registry: Registry, dut: DutProfile) -> Result<(), EngineError> {
    new(plan, registry, dut).map(|_| ())
}

/// The digests the case files are named by, in order: visibly not of any bytes.
pub fn file(index: usize) -> Digest {
    digest(['c', 'd', 'e', 'f'][index % 4])
}

/// The runnable plan of these test files, in this order, one file scope each, built against
/// these declarations. A case the planner refuses stops the test.
pub fn runnable(texts: &[&str], registry: &Registry, dut: &DutProfile) -> RunnablePlan {
    match planned(texts, registry, dut).into_runnable() {
        Ok(plan) => plan,
        Err(plan) => panic!(
            "the planner refuses the case: {:?} {:?}",
            plan.diagnostics(),
            plan.foreign_diagnostics()
        ),
    }
}

/// The plan of these test files, in this order, one file scope each, built against these
/// declarations, as the planner gives it, runnable or not.
pub fn planned(texts: &[&str], registry: &Registry, dut: &DutProfile) -> Plan {
    let documents: Vec<TextDocument> = texts
        .iter()
        .map(|text| match TextDocument::parse(text.as_bytes()) {
            Ok(document) => document,
            Err(error) => panic!("the case text is not a document: {error:?}"),
        })
        .collect();
    let scripts: Vec<_> = documents.iter().map(hbs_script::parse).collect();
    let digests: Vec<Digest> = (0..texts.len()).map(file).collect();
    let files: Vec<SourceFile<'_>> = documents
        .iter()
        .zip(&scripts)
        .zip(&digests)
        .map(|((document, script), digest)| SourceFile::new(document, script, digest))
        .collect();
    let inputs: Vec<PlanInput<'_>> = files
        .iter()
        .map(|file| PlanInput {
            files: std::slice::from_ref(file),
            pack_groups: &[],
            registry,
            dut: Some(DutInput {
                profile: dut,
                procedures: None,
            }),
            listed: &[],
        })
        .collect();
    hbs_plan::build_run(&inputs)
}

/// The roles a run of `plan` with these declarations opens, as the twins report them: channel
/// `1` for a type with channels, the endpoint id `twin` otherwise (section 16.12), the groups
/// and ratings the twin declares, changed by `edit`.
pub fn started_for(
    port: &Twin,
    plan: &RunnablePlan,
    registry: &Registry,
    dut: &DutProfile,
    edit: &mut dyn FnMut(&mut OpenedRole),
) -> Input {
    let roles = match roles_to_open(plan, registry, dut) {
        Ok(roles) => roles,
        Err(error) => panic!("the roles of the plan: {error:?}"),
    };
    let opened = roles
        .iter()
        .map(|role| {
            let kind = plan
                .plan()
                .roles()
                .iter()
                .find(|planned| planned.role == *role)
                .and_then(|planned| {
                    registry
                        .types()
                        .iter()
                        .find(|kind| kind.id == planned.type_id)
                })
                .unwrap_or_else(|| panic!("the type of {role:?}"));
            let channel = if kind.per_channel { "1" } else { "twin" };
            let mut opened = port.opened(role.as_str(), &[channel]);
            edit(&mut opened);
            opened
        })
        .collect();
    Input::Started {
        now: Nanos(0),
        opened,
    }
}

type CallHook = Box<dyn FnMut(&CallParts, Nanos) -> Hooked>;
type SubscribeHook = Box<dyn FnMut(StreamRef, Nanos) -> Input>;
type MarkHook = Box<dyn FnMut(StreamRef, u64, Nanos) -> Input>;
type FeedHook = Box<dyn FnMut(&Asked, Nanos) -> Feed>;
type OpenEdit = Box<dyn FnMut(&mut OpenedRole)>;

/// A case: the texts, the declarations, the port's hooks, what the endpoints report.
pub struct Case {
    pub texts: Vec<String>,
    pub registry: Registry,
    pub dut: DutProfile,
    pub model: SimModel,
    pub selected: Option<Vec<usize>>,
    pub images: Vec<ImageFact>,
    /// The profile the engine is given when it is not the one the plan was built against.
    engine_dut: Option<DutProfile>,
    /// The registry the engine and the twins are given when it is not the one the plan was
    /// built against.
    engine_registry: Option<Registry>,
    hook: Option<CallHook>,
    subscribe: Option<SubscribeHook>,
    mark: Option<MarkHook>,
    feed: Option<FeedHook>,
    opened: Option<OpenEdit>,
}

impl Case {
    /// A case of these texts on the std pack with `ecu_a` and its model.
    pub fn ecu(texts: &[&str]) -> Case {
        Case {
            texts: texts.iter().map(|text| (*text).to_owned()).collect(),
            registry: std_registry(),
            dut: dut_ecu_a(),
            model: sim_ecu_a(),
            selected: None,
            images: Vec::new(),
            engine_dut: None,
            engine_registry: None,
            hook: None,
            subscribe: None,
            mark: None,
            feed: None,
            opened: None,
        }
    }

    pub fn dut(mut self, edit: impl FnOnce(&mut DutProfile)) -> Case {
        edit(&mut self.dut);
        self
    }

    /// Gives the engine the profile the plan was built against, changed by `edit` (the guard
    /// reads the engine's declarations, not the plan).
    pub fn engine_dut(mut self, edit: impl FnOnce(&mut DutProfile)) -> Case {
        let mut dut = self.dut.clone();
        edit(&mut dut);
        self.engine_dut = Some(dut);
        self
    }

    /// Builds the plan against `registry` and gives the engine and the twins the case's own
    /// (the guard holds the values the plan gives against the engine's declarations).
    pub fn plan_registry(mut self, registry: Registry) -> Case {
        self.engine_registry = Some(std::mem::replace(&mut self.registry, registry));
        self
    }

    /// Lets the hook answer calls in place of the twin, or late.
    pub fn hook(mut self, hook: impl FnMut(&CallParts, Nanos) -> Hooked + 'static) -> Case {
        self.hook = Some(Box::new(hook));
        self
    }

    /// Changes what the endpoints report when they are opened.
    pub fn opened(mut self, edit: impl FnMut(&mut OpenedRole) + 'static) -> Case {
        self.opened = Some(Box::new(edit));
        self
    }

    pub fn subscribe(mut self, answer: impl FnMut(StreamRef, Nanos) -> Input + 'static) -> Case {
        self.subscribe = Some(Box::new(answer));
        self
    }

    /// Lets the hook answer barriers (given the stream and the last `seq` handed over on it).
    pub fn mark(mut self, answer: impl FnMut(StreamRef, u64, Nanos) -> Input + 'static) -> Case {
        self.mark = Some(Box::new(answer));
        self
    }

    /// Lets the hook hand over stream messages before the answer to what the engine asked, and
    /// give that answer.
    pub fn feed(mut self, feed: impl FnMut(&Asked, Nanos) -> Feed + 'static) -> Case {
        self.feed = Some(Box::new(feed));
        self
    }

    pub fn images(mut self, images: Vec<ImageFact>) -> Case {
        self.images = images;
        self
    }

    pub fn selected(mut self, selected: Vec<usize>) -> Case {
        self.selected = Some(selected);
        self
    }

    pub fn plan(&self) -> RunnablePlan {
        let texts: Vec<&str> = self.texts.iter().map(String::as_str).collect();
        let plan = runnable(&texts, &self.registry, &self.dut).with_images(self.images.clone());
        match &self.selected {
            Some(selected) => match plan.with_selected(selected.clone()) {
                Ok(plan) => plan,
                Err(_) => panic!("the selection is not one of the plan"),
            },
            None => plan,
        }
    }

    /// The run of the case on the twin port.
    pub fn run(self) -> Ran {
        self.run_probed(|_, _| Vec::new())
    }

    /// The run of the case on the twin port, with the inputs `probe` gives put to the engine
    /// before each answer: each must be unexpected (the harness's `drive_probed`).
    pub fn run_probed(mut self, mut probe: impl FnMut(&Asked, Nanos) -> Vec<Input>) -> Ran {
        let plan = self.plan();
        let dut = self.engine_dut.clone().unwrap_or_else(|| self.dut.clone());
        let registry = self
            .engine_registry
            .clone()
            .unwrap_or_else(|| self.registry.clone());
        let mut engine = match new(plan.clone(), registry.clone(), dut.clone()) {
            Ok(engine) => engine,
            Err(error) => panic!("the engine does not take the case: {error:?}"),
        };
        let mut port = Twin::new(&registry, &self.dut, Some(&self.model));
        let started = match self.opened.as_mut() {
            Some(edit) => started_for(&port, &plan, &registry, &dut, edit.as_mut()),
            None => started_for(&port, &plan, &registry, &dut, &mut |_| {}),
        };
        if let Some(mut hook) = self.hook.take() {
            port = port.on_call(move |call, now| hook(call, now));
        }
        if let Some(answer) = self.subscribe.take() {
            port = port.on_subscribe(answer);
        }
        if let Some(answer) = self.mark.take() {
            port = port.on_mark(answer);
        }
        if let Some(feed) = self.feed.take() {
            port = port.on_feed(feed);
        }
        drive_probed(&mut engine, started, &mut port, &mut probe)
    }

    /// The record lines of the run, written short.
    pub fn lines(self) -> Vec<String> {
        self.run().lines.iter().map(describe).collect()
    }
}

/// A step path in its text form, `file/test:1/step:2`.
pub fn path(step: &StepRef) -> String {
    step.path
        .iter()
        .map(ScopeSeg::as_text)
        .collect::<Vec<_>>()
        .join("/")
}

fn ms(at: Nanos) -> String {
    if at.0.is_multiple_of(MS) {
        format!("{}", at.0 / MS)
    } else {
        format!("{}ns", at.0)
    }
}

fn value(held: &LineValue) -> String {
    match held {
        LineValue::Known(Value::Quantity(quantity)) => {
            format!("{} {}", quantity.value, quantity.unit.symbol)
        }
        LineValue::Known(Value::Word(word)) => word.as_str().to_owned(),
        LineValue::Known(Value::Int(number)) => format!("{number}"),
        LineValue::Known(Value::Bool(truth)) => format!("{truth}"),
        LineValue::Known(Value::Text(text)) => format!("{text:?}"),
        LineValue::Known(Value::Address(address)) => format!("{address:#X}"),
        LineValue::Known(Value::Path(path)) => format!("'{path}'"),
        LineValue::Known(Value::Bytes(bytes)) => format!(
            "hex\"{}\"",
            bytes
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        ),
        other => format!("{other:?}"),
    }
}

fn verdict_text(verdict: Verdict) -> String {
    let kind = match verdict.kind() {
        VerdictKind::Pass => "pass",
        VerdictKind::Fail => "fail",
        VerdictKind::Inconclusive => "inconclusive",
        VerdictKind::NotEvaluated => "not_evaluated",
        VerdictKind::Error => "error",
        VerdictKind::Skipped => "skipped",
        VerdictKind::Aborted => "aborted",
        VerdictKind::NoVerdict => "no_verdict",
    };
    match verdict.reason() {
        Some(reason) => format!("{kind}:{reason}"),
        None => kind.to_owned(),
    }
}

fn outcome_text(outcome: &ActionOutcome) -> String {
    match outcome {
        ActionOutcome::Issued(outcome) => outcome.as_str().to_owned(),
        ActionOutcome::Refused(error) => format!("refused:{}", error.as_str()),
    }
}

/// One record line written short: its kind and the members a case looks at. Times are in ms.
pub fn describe(body: &EventBody) -> String {
    match body {
        EventBody::SafePlan(line) => format!(
            "safe_plan {} [{}] {}",
            line.role.as_str(),
            line.plan
                .iter()
                .map(|entry| format!("{}:{}", entry.channel, entry.target.as_str()))
                .collect::<Vec<_>>()
                .join(","),
            line.nothing
                .as_ref()
                .map_or("-", |nothing| nothing.as_str())
        ),
        EventBody::Enter(line) => {
            let iter = line.iter.as_ref().map_or(String::new(), |iter| {
                let vars: Vec<String> = iter
                    .vars
                    .iter()
                    .map(|(name, held)| format!("{}={}", name.as_str(), value(held)))
                    .collect();
                let count = iter.count.map_or("-".to_owned(), |count| count.to_string());
                format!(" {}/{} {}", iter.index, count, vars.join(","))
            });
            format!(
                "enter {} {} {} @{}{}",
                line.scope.as_str(),
                path(&line.step),
                line.title.as_deref().unwrap_or("-"),
                ms(line.at),
                iter
            )
        }
        EventBody::Leave(line) => format!(
            "leave {} {} {}{} @{}",
            line.scope.as_str(),
            path(&line.step),
            line.flow.as_str(),
            line.reason
                .map_or(String::new(), |reason| format!(":{}", reason.as_str())),
            ms(line.at)
        ),
        EventBody::Action(line) => {
            let args: Vec<String> = line
                .args
                .iter()
                .map(|(name, held)| format!("{}={}", name.as_str(), value(held)))
                .collect();
            format!(
                "action {}.{}{} {} {}{}{}",
                line.role.as_str(),
                line.verb.as_str(),
                if args.is_empty() {
                    String::new()
                } else {
                    format!("({})", args.join(","))
                },
                path(&line.step),
                outcome_text(&line.outcome),
                line.t
                    .map_or(String::new(), |t| format!(" @{}", ms(t.start))),
                if line.engine_release { " release" } else { "" }
            )
        }
        EventBody::Read(line) => {
            let values: Vec<String> = line
                .values
                .iter()
                .map(|read| format!("{}={}", read.field.as_str(), value(&read.value)))
                .collect();
            let args: Vec<String> = line
                .args
                .iter()
                .map(|(name, held)| format!("{}={}", name.as_str(), value(held)))
                .collect();
            format!(
                "read {}.{}{} {} @{}{} {}",
                line.role.as_str(),
                line.reading.as_str(),
                if args.is_empty() {
                    String::new()
                } else {
                    format!("({})", args.join(","))
                },
                line.cause.as_str(),
                line.t.map_or("-".to_owned(), |t| ms(t.start)),
                if values.is_empty() {
                    String::new()
                } else {
                    format!(" {}", values.join(","))
                },
                outcome_text(&line.outcome)
            )
        }
        EventBody::Wait(line) => format!(
            "wait {} [{},{}]{}{}",
            path(&line.step),
            ms(line.t.start),
            ms(line.t.end),
            line.late
                .map_or(String::new(), |late| format!(" late={late}")),
            if line.until_met { " met" } else { "" }
        ),
        EventBody::Verdict(line) => format!(
            "verdict {} {} {}{}{} samples={}{}{}{}",
            line.mode.as_str(),
            path(&line.step),
            verdict_text(line.verdict),
            line.window.map_or(String::new(), |window| format!(
                " [{},{}]",
                ms(window.start),
                ms(window.end)
            )),
            line.value
                .as_ref()
                .map_or(String::new(), |held| format!(" {}", value(held))),
            line.samples,
            line.hold
                .map_or(String::new(), |hold| format!(" hold={}", ms(Nanos(hold)))),
            line.through
                .map_or(String::new(), |through| format!(" through={}", ms(through))),
            if line.notes.is_empty() { "" } else { " note" }
        ),
        EventBody::Mark(line) => format!(
            "mark {} {} {}{}{}",
            line.stream.as_text(),
            path(&line.step),
            line.outcome.as_str(),
            line.mark_seq
                .map_or(String::new(), |seq| format!(" seq={seq}")),
            line.t
                .map_or(String::new(), |t| format!(" @{}", ms(t.start)))
        ),
        EventBody::Stream(line) => {
            let items: Vec<String> = line
                .items
                .iter()
                .map(|item| match item {
                    StreamItemLine::Understood { data, origin, .. } => {
                        let fields: Vec<String> = data
                            .iter()
                            .map(|(name, held)| format!("{}={}", name.as_str(), value(held)))
                            .collect();
                        if *origin == Origin::Measured {
                            fields.join(",")
                        } else {
                            format!("{}/{}", fields.join(","), origin.as_str())
                        }
                    }
                    StreamItemLine::Raw(_) => "raw".to_owned(),
                })
                .collect();
            let through = match &line.through {
                Some(LineThrough::Understood { ns, clock }) if *clock == ClockName::Virtual => {
                    format!(" through={}", ms(*ns))
                }
                Some(LineThrough::Understood { ns, clock }) => {
                    format!(" through={}@{}", ms(*ns), clock.as_str())
                }
                Some(LineThrough::Raw { ns, clock }) => format!(" through_raw={}@{clock}", ms(*ns)),
                None => String::new(),
            };
            format!(
                "event {} seq={} @{} [{}]{}",
                line.stream.as_text(),
                line.seq,
                ms(line.at),
                items.join(";"),
                through
            )
        }
        EventBody::Let(line) => format!(
            "let {} {} {}={} {}",
            line.name.as_str(),
            path(&line.step),
            match &line.source {
                hbs_record::LetSource::Reading { role, reading } => {
                    format!("{}.{}", role.as_str(), reading.as_str())
                }
                hbs_record::LetSource::Command { command, output } => {
                    format!("call {command}.{}", output.as_str())
                }
                hbs_record::LetSource::From(from) => format!("${}", from.as_str()),
                other => panic!("a let source of another version: {other:?}"),
            },
            value(&line.value),
            line.origin.map_or("-", |origin| origin.as_str())
        ),
        EventBody::Resource(line) => format!(
            "resource {} {} {}{}{}{}",
            line.op.as_str(),
            line.handle.as_str(),
            line.outcome.as_str(),
            line.step
                .as_ref()
                .map_or(String::new(), |step| format!(" {}", path(step))),
            line.items
                .map_or(String::new(), |items| format!(" items={items}")),
            if line.engine_release { " release" } else { "" }
        ),
        EventBody::Subscribe(line) => format!(
            "subscribe {} {}.{} {}",
            line.stream.as_text(),
            line.role.as_str(),
            line.reading.as_str(),
            line.outcome.as_str()
        ),
        EventBody::Safe(line) => format!("safe {} {}", line.role.as_str(), line.outcome.as_str()),
        EventBody::EndState(line) => format!(
            "end {} {} {}",
            line.role.as_str(),
            line.channel,
            line.state.as_str()
        ),
        EventBody::Fault(line) => format!("fault {}", line.kind.as_str()),
        EventBody::NodeError(line) => format!(
            "node_error {} {} {}{}{}",
            path(&line.step),
            line.phase.as_str(),
            line.cause.kind,
            line.cause
                .text
                .as_ref()
                .map_or(String::new(), |text| format!(" ({text})")),
            line.value
                .as_ref()
                .map_or(String::new(), |held| format!("={}", value(held)))
        ),
        // FX-END: the run's end that has no line of its own, where it found the run.
        EventBody::RunEnd(line) => format!(
            "run_end {}{} @{}",
            line.reason.as_str(),
            line.step
                .as_ref()
                .map_or(String::new(), |step| format!(" {}", path(step))),
            ms(line.at)
        ),
        other => format!("{other:?}"),
    }
}

/// The lines from the first one that starts with `from` to the first one after it that starts
/// with `to`, both included.
pub fn between(lines: &[String], from: &str, to: &str) -> Vec<String> {
    let Some(start) = lines.iter().position(|line| line.starts_with(from)) else {
        panic!("no line starts with {from:?}: {lines:#?}");
    };
    let Some(end) = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with(to))
    else {
        panic!("no line after {from:?} starts with {to:?}: {lines:#?}");
    };
    lines[start..=start + 1 + end].to_vec()
}

/// The lines written for `expected`, compared one by one so that the first difference names
/// its place.
pub fn assert_lines(got: &[String], expected: &[&str]) {
    for (index, (got, expected)) in got.iter().zip(expected).enumerate() {
        assert_eq!(got, expected, "line {index} of {got:#?}");
    }
    assert_eq!(got.len(), expected.len(), "{got:#?}");
}

/// A barrier answer and a message of a stream, at `now`, for a run that asked for neither: no
/// barrier is outstanding and the run subscribed to nothing.
fn barrier_and_stream(now: Nanos) -> Vec<Input> {
    let stream = StreamRef(1);
    let item = StreamItem {
        values: vec![(name("line"), Value::Text("BOOT OK".to_owned()))],
        origin: Origin::Measured,
        t: TimeInterval {
            earliest: Some(now),
            latest: now,
        },
        clock: ClockName::Virtual,
    };
    vec![
        Input::Marked {
            stream,
            outcome: ExchangeOutcome::Done,
            mark_seq: Some(0),
            at: point(now),
        },
        Input::Stream {
            stream,
            batch: StreamBatch {
                unknown_fields: Vec::new(),
                seq: 1,
                items: vec![ItemIn::Understood(item), ItemIn::Raw("{}".to_owned())],
                through: Some(LineThrough::Understood {
                    ns: now,
                    clock: ClockName::Virtual,
                }),
            },
            at: now,
        },
    ]
}

/// The plans of the stage-2 scenarios are taken, the ones that observe an event reading
/// included (`s1_boot`, `s3_cycle`, `suite`, `stream_faults`). Catches: an engine that keeps
/// the stage-1 lowering (`s2_flash` and `pair` hold forms beyond it), an engine that still
/// answers an event observer with the stage skeleton.
#[test]
fn the_scenario_plans_are_taken() {
    for plan in [
        runnable_s1_boot(),
        runnable_s2_flash(),
        runnable_s3_cycle(),
        runnable_suite(),
        runnable_stream_faults(),
        runnable_pair(),
    ] {
        assert_eq!(answer(plan, std_registry(), dut_ecu_a()), Ok(()));
    }
}

const PLAIN: &str = "\
uses supply main

test Plain
  main.set voltage=12V limit=2A
  main.on
  expect main.output == on
  main.off
";

/// A barrier answer when no barrier is outstanding and a message of a stream the run did not
/// subscribe are unexpected at every point of a run, before `Started` included, and change
/// nothing; so is a `Subscribed` without a subscription outstanding; after `Finished` they are
/// `AlreadyFinished` (sections 4.4 and 16.3). Catches: an engine that takes either and changes
/// the run, that takes a message of a stream it never subscribed, or that still answers them
/// with the stage skeleton.
#[test]
fn barriers_and_stream_messages_nobody_asked_for_are_unexpected_and_change_nothing() {
    let plain = Case::ecu(&[PLAIN]).run();
    let case = Case::ecu(&[PLAIN]);
    let plan = case.plan();
    let mut engine = match new(plan.clone(), case.registry.clone(), case.dut.clone()) {
        Ok(engine) => engine,
        Err(error) => panic!("{error:?}"),
    };
    let unanswered = Input::Subscribed {
        stream: StreamRef(1),
        outcome: ExchangeOutcome::Done,
        at: point(Nanos(0)),
    };
    for input in barrier_and_stream(Nanos(0)) {
        assert!(matches!(
            engine.handle(input),
            Err(EngineError::UnexpectedInput { .. })
        ));
    }
    assert!(matches!(
        engine.handle(unanswered.clone()),
        Err(EngineError::UnexpectedInput { .. })
    ));
    let mut port = Twin::new(&case.registry, &case.dut, Some(&case.model));
    let mut input = started_for(&port, &plan, &case.registry, &case.dut, &mut |_| {});
    let mut lines = Vec::new();
    let mut now = Nanos(0);
    loop {
        let effects = match engine.handle(input) {
            Ok(effects) => effects,
            Err(error) => panic!("{error:?}"),
        };
        let mut next = None;
        for effect in effects {
            next = match effect {
                Effect::Record(body) => {
                    lines.push(body);
                    continue;
                }
                Effect::Call { call, .. } => Some(port.call(&call.into_parts(), now)),
                Effect::StoreSafePlan {
                    role,
                    revision,
                    entries,
                } => Some(port.store(&role, revision, &entries, now)),
                Effect::Safe { role } => Some(port.safe(&role, now)),
                Effect::WaitUntil { at } => Some(port.wait(at, now)),
                Effect::Finished(_) => None,
                other => panic!("an effect this case does not give: {other:?}"),
            };
        }
        let Some(next) = next else {
            break;
        };
        for probe in barrier_and_stream(now) {
            assert!(matches!(
                engine.handle(probe),
                Err(EngineError::UnexpectedInput { .. })
            ));
        }
        assert!(matches!(
            engine.handle(unanswered.clone()),
            Err(EngineError::UnexpectedInput { .. })
        ));
        now = time_of(&next, now);
        input = next;
    }
    assert_eq!(lines, plain.lines);
    for probe in barrier_and_stream(now) {
        assert_eq!(engine.handle(probe), Err(EngineError::AlreadyFinished));
    }
}

/// An open that reports ratings and groups is taken (section 16.1): the guard reads them.
/// Catches: an engine that still refuses them (the stage stub of contract row i1).
#[test]
fn an_open_that_reports_ratings_or_groups_is_taken() {
    let case = Case::ecu(&["uses supply main\n\ntest Plain\n  expect main.output == off\n"]);
    let plan = case.plan();
    let mut engine = match new(plan.clone(), case.registry.clone(), case.dut.clone()) {
        Ok(engine) => engine,
        Err(error) => panic!("{error:?}"),
    };
    let port = Twin::new(&case.registry, &case.dut, Some(&case.model));
    let started = started_for(&port, &plan, &case.registry, &case.dut, &mut |_| {});
    let Input::Started { opened, .. } = &started else {
        panic!("Started");
    };
    assert!(
        opened
            .iter()
            .any(|role| !role.groups.is_empty() && !role.ratings.is_empty())
    );
    let effects = engine.handle(started);
    assert!(
        matches!(
            effects.as_deref(),
            Ok([Effect::StoreSafePlan { revision: 1, .. }])
        ),
        "{effects:?}"
    );
}

/// The selection reaches the run (section 16.9): only the selected tests run, a file whose
/// tests are all left out runs nothing, and the roles only those parts use are not opened
/// (`pair` with `--tag pair` does not open `uart`). Catches: an engine that runs every test, a
/// file scope that runs without a selected test, roles to open that are the plan's.
#[test]
fn a_selection_runs_the_selected_tests_and_opens_their_roles() {
    let first = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n\ntest One\n  expect main.output == off\n";
    let second = "uses relay ign\nuses console uart\n\nsetup\n  ign.close\n\nteardown\n  ign.open\n\ntest Two\n  expect ign.state == closed\n\ntest Three\n  expect uart.state == open\n";
    let opens = |case: &Case, plan: &RunnablePlan| roles_to_open(plan, &case.registry, &case.dut);
    let case = Case::ecu(&[first, second]).selected(vec![0]);
    assert_eq!(opens(&case, &case.plan()), Ok(vec![name("main")]));
    let lines = case.lines();
    assert!(
        lines
            .iter()
            .all(|line| !line.contains("ign") && !line.contains("Two")),
        "{lines:#?}"
    );
    let case = Case::ecu(&[first, second]).selected(vec![0, 1]);
    assert_eq!(
        opens(&case, &case.plan()),
        Ok(vec![name("main"), name("ign")])
    );
    let lines = case.lines();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("enter test file/test:1 Two")),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .all(|line| !line.contains("Three") && !line.contains("uart")),
        "{lines:#?}"
    );
    let pair = runnable_pair();
    let ecu = Case::ecu(&[]);
    assert_eq!(
        opens(&ecu, &pair),
        Ok(vec![name("main"), name("ign"), name("uart")])
    );
    let Ok(tagged) = pair.with_selected(vec![0, 1]) else {
        panic!("the selection of pair");
    };
    assert_eq!(opens(&ecu, &tagged), Ok(vec![name("main"), name("ign")]));
}
