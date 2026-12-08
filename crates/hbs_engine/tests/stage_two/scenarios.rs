//! The scenarios of the slice (plan 1.3 and 1.4; description document, sections 16.14 and
//! 16.15), the last row of package S2-N14: the runnable plan of each simulator scenario runs on
//! the twins of its profile and model served as the simulator host serves them
//! ([`Served`], `hbs_sim.md` 21.2), `stream_faults` runs on a port that gives the answers of
//! its transcript as the host maps them ([`Replay`]), and the record lines the engine gives are
//! the reference record without its header and tail (`hbs_record::fixtures::events_<id>()`).
//! `demo_fan` runs the demo pack's type and group through the registry fixture of contract 30
//! (ACC-2.6, the process-free part); `demo_fan_limit` is refused before the engine is given
//! it, and the guard refuses its call by the pack's limit kind when a plan built against a wider
//! profile reaches the engine.
//!
//! Nothing here is the code under test: the two ports are written from the host rules of
//! contract 29e and from the transcript.

use std::collections::VecDeque;

use hbs_bench::fixtures::{dut_ecu_a, dut_rig_a, sim_ecu_a, sim_rig_a};
use hbs_bench::{DutProfile, Rule, RuleEffect, SimModel};
use hbs_catalog::fixtures::{registry_demo, std_registry};
use hbs_catalog::{DeviceType, ReadingClass, Registry};
use hbs_engine::{
    CallReply, ExchangeOutcome, Input, ItemIn, Observed, OpenedRole, Outstanding, RunEnd,
    SafeChannelResult, StreamBatch, StreamItem, roles_to_open,
};
use hbs_plan::fixtures::{
    plan_demo_fan_limit, runnable_demo_fan, runnable_ex_boot_ecu_a, runnable_pair,
    runnable_s1_boot, runnable_s2_flash, runnable_s3_cycle, runnable_stream_faults, runnable_suite,
};
use hbs_plan::{ImageFact, ImageState, RunnablePlan};
use hbs_record::fixtures::{
    TEXT_RAW_ITEMS_STREAM_FAULTS, digest_image_ecu_a, events_demo_fan, events_demo_fan_limit,
    events_pair, events_s1_boot, events_s2_flash, events_s3_cycle, events_stream_faults_cut,
    events_suite, trace_s3_cycle,
};
use hbs_record::{
    ActionOutcome, EndState, EventBody, ExitCode, LimitRefusal, LineQuantity, LineThrough,
    RefusalError, SafePlanLine, StreamRef, exit_code,
};
use hbs_schema::fixtures::{amps, decimal, name, volts};
use hbs_schema::{
    AddressRange, ClockName, Name, Nanos, Origin, Quantity, Rating, Spanned, TimeInterval, Value,
    Verdict,
};
use hbs_sim::{SimRole, TwinReply, World};
use hbs_text::ByteRange;

use super::streams::{item, line, message, through};
use super::{Case, MS, between, describe, runnable};
use crate::harness::{Asked, Feed, Port, Ran, detail, drive, engine, point};
use crate::lines::{assert_lines, folded};
use crate::scenarios::engine_lines;

/// The most items one `device.event` message holds (`EVENT_ITEMS_MAX` of bundle B,
/// `hbs_wire.md` 17.1). The engine's crate does not see `hbs_wire`; the host splits an instant's
/// items into messages of at most this many (`hbs_sim.md` 21.2).
const ITEMS_PER_MESSAGE: usize = 32;

/// One subscription of the served port: the engine's stream, the role, the event reading or
/// stream it named, the event reading whose items it receives (`None`: a stream that records
/// none) and the last `seq` it handed over.
struct Subscription {
    stream: StreamRef,
    role: Name,
    named: Name,
    receives: Option<Name>,
    last: u64,
}

/// The twins of a profile and its model served as the simulator host serves them (description
/// document, section 16.14; `hbs_sim.md` 21.2): a call is `World::invoke` and the events it
/// produced come before its answer; a safe request invokes the stored plan's targets one by one,
/// each followed by its events; a wait steps by `next_event_time` and stops early at the first
/// instant that holds an item of a subscription; a barrier answers the last `seq` of its
/// subscription. Events go to the subscriptions that receive their reading, as messages of one
/// subscription and one instant, in the order (instant, subscription, emission), the watermark on
/// the last message of an instant. An event no subscription receives is dropped, so are the
/// events of the settling at time 0 (no subscription exists then). Every interval is a point on
/// the virtual clock.
pub struct Served {
    world: World,
    kinds: Vec<(Name, DeviceType)>,
    subscriptions: Vec<Subscription>,
    plans: Vec<(Name, Vec<SafePlanLine>)>,
}

/// The type of each role of `dut`, by its type name in `registry`.
fn kinds_of(registry: &Registry, dut: &DutProfile) -> Vec<(Name, DeviceType)> {
    dut.roles
        .iter()
        .map(|role| {
            let found = registry
                .types()
                .iter()
                .find(|kind| kind.id.name == role.type_name);
            match found {
                Some(kind) => (role.name.clone(), kind.clone()),
                None => panic!("no type for the role {:?}", role.name),
            }
        })
        .collect()
}

/// The world of the twins of these roles, joined by `model`, as it is built: settled at time 0,
/// with the events of that settling not taken.
fn world_of(kinds: &[(Name, DeviceType)], model: &SimModel, registry: &Registry) -> World {
    let roles: Vec<SimRole<'_>> = kinds
        .iter()
        .map(|(role, kind)| SimRole {
            role,
            device_type: kind,
        })
        .collect();
    match World::new(&roles, Some(model), registry.units()) {
        Ok(world) => world,
        Err(error) => panic!("the twins do not build: {error:?}"),
    }
}

impl Served {
    pub fn new(registry: &Registry, dut: &DutProfile, model: &SimModel) -> Served {
        let kinds = kinds_of(registry, dut);
        let mut world = world_of(&kinds, model, registry);
        // The settling at time 0 is before any subscription: its events go nowhere (decision
        // 33's 5, `hbs_sim.md` 21.2, B5).
        drop(world.take_events(usize::MAX));
        Served {
            world,
            kinds,
            subscriptions: Vec::new(),
            plans: Vec::new(),
        }
    }

    fn kind(&self, role: &Name) -> &DeviceType {
        match self.kinds.iter().find(|(named, _)| named == role) {
            Some((_, kind)) => kind,
            None => panic!("no twin for the role {role:?}"),
        }
    }

    /// What the endpoint of `role` reports when it is opened: the channel `1` for a type with
    /// channels, the endpoint id `twin` otherwise (section 16.12), the groups and ratings the
    /// twin declares.
    pub fn opened(&self, role: &Name) -> OpenedRole {
        let channel = if self.kind(role).per_channel {
            "1"
        } else {
            "twin"
        };
        match self.world.opened(role) {
            Ok(opened) => OpenedRole {
                endpoint: "twin".into(),
                role: role.clone(),
                channels: vec![channel.to_owned()],
                ratings: opened.rating,
                groups: opened.groups,
            },
            Err(error) => panic!("the twin of {role:?} does not open: {error:?}"),
        }
    }

    /// `Started` at 0 with the roles the run of `plan` with these declarations opens, in that
    /// order.
    pub fn started(&self, plan: &RunnablePlan, registry: &Registry, dut: &DutProfile) -> Input {
        let roles = match roles_to_open(plan, registry, dut) {
            Ok(roles) => roles,
            Err(error) => panic!("the roles of the plan: {error:?}"),
        };
        Input::Started {
            now: Nanos(0),
            opened: roles.iter().map(|role| self.opened(role)).collect(),
        }
    }

    /// Takes the world's events and turns those a subscription receives into its messages.
    fn messages(&mut self) -> Vec<Input> {
        let events = self.world.take_events(usize::MAX);
        let mut held: Vec<(Nanos, usize, ItemIn)> = Vec::new();
        for event in events {
            let origin = match self.kind(&event.role).reading(&event.reading) {
                Some(reading) => reading.origin,
                None => panic!("an event of no reading: {event:?}"),
            };
            for (index, subscription) in self.subscriptions.iter().enumerate() {
                if subscription.role != event.role
                    || subscription.receives.as_ref() != Some(&event.reading)
                {
                    continue;
                }
                let item = ItemIn::Understood(StreamItem {
                    values: event
                        .fields
                        .iter()
                        .map(|field| (field.name.clone(), field.value.clone()))
                        .collect(),
                    origin,
                    t: TimeInterval {
                        earliest: Some(event.at),
                        latest: event.at,
                    },
                    clock: ClockName::Virtual,
                });
                held.push((event.at, index, item));
            }
        }
        // A stable sort: the emission order stays within one instant and subscription.
        held.sort_by_key(|(at, index, _)| (*at, *index));
        let mut out = Vec::new();
        let mut rest = held.as_slice();
        while let Some((at, index, _)) = rest.first() {
            let count = rest
                .iter()
                .take_while(|(other_at, other, _)| other_at == at && other == index)
                .count();
            let (group, tail) = rest.split_at(count);
            let chunks: Vec<&[(Nanos, usize, ItemIn)]> = group.chunks(ITEMS_PER_MESSAGE).collect();
            let Some(subscription) = self.subscriptions.get_mut(*index) else {
                panic!("no subscription {index}");
            };
            for (place, chunk) in chunks.iter().enumerate() {
                subscription.last += 1;
                let last = place + 1 == chunks.len();
                out.push(Input::Stream {
                    stream: subscription.stream,
                    batch: StreamBatch {
                        unknown_fields: Vec::new(),
                        seq: subscription.last,
                        items: chunk.iter().map(|(_, _, item)| item.clone()).collect(),
                        through: last.then_some(LineThrough::Understood {
                            ns: *at,
                            clock: ClockName::Virtual,
                        }),
                    },
                    at: *at,
                });
            }
            rest = tail;
        }
        out
    }

    fn invoke(&mut self, role: &Name, member: &Name, args: &[(Name, Value)]) -> TwinReply {
        match self.world.invoke(role, member, args) {
            Ok(reply) => reply,
            Err(error) => panic!("the twin of {role:?} fails {member:?}: {error:?}"),
        }
    }

    fn advance(&mut self, to: Nanos) {
        if let Err(error) = self.world.advance(to) {
            panic!("the twins do not reach {to:?}: {error:?}");
        }
    }

    /// What the host hands over for one thing the engine asked, and its answer.
    fn serve(&mut self, asked: &Asked, now: Nanos) -> Feed {
        assert_eq!(self.world.now(), now, "the twins follow the engine clock");
        let (messages, answer) = match asked {
            Asked::Call(call) => {
                let reply = match self.invoke(&call.role, &call.member, &call.args) {
                    TwinReply::Done { values } => CallReply::Done {
                        values: values
                            .into_iter()
                            .map(|value| Observed {
                                name: value.name,
                                value: value.value,
                                origin: value.origin,
                                t: TimeInterval {
                                    earliest: Some(now),
                                    latest: now,
                                },
                                clock: ClockName::Virtual,
                            })
                            .collect(),
                    },
                    other => panic!("the twin answers {:?} with {other:?}", call.member),
                };
                let messages = self.messages();
                let answer = Input::Reply {
                    serial: call.serial,
                    reply,
                    at: point(now),
                };
                (messages, answer)
            }
            Asked::Store(role, revision, entries) => {
                self.plans.push((role.clone(), entries.clone()));
                let answer = Input::SafePlanResult {
                    role: role.clone(),
                    revision: *revision,
                    outcome: ExchangeOutcome::Done,
                };
                (Vec::new(), answer)
            }
            Asked::Safe(role) => {
                let entries = self
                    .plans
                    .iter()
                    .rev()
                    .find(|(stored, _)| stored == role)
                    .map(|(_, entries)| entries.clone())
                    .unwrap_or_default();
                let mut messages = Vec::new();
                let mut channels = Vec::new();
                for entry in entries {
                    let reply = self.invoke(role, &entry.target, &[]);
                    messages.extend(self.messages());
                    channels.push(SafeChannelResult {
                        channel: entry.channel,
                        commanded: Some(matches!(reply, TwinReply::Done { .. })),
                    });
                }
                let answer = Input::SafeResult {
                    sessions: Vec::new(),
                    role: role.clone(),
                    outcome: ExchangeOutcome::Done,
                    channels,
                    at: point(now),
                };
                (messages, answer)
            }
            Asked::Wait(at) => loop {
                match self.world.next_event_time(*at) {
                    None => {
                        self.advance(*at);
                        break (self.messages(), Input::TimeReached { now: *at });
                    }
                    Some(change) => {
                        self.advance(change);
                        let messages = self.messages();
                        if !messages.is_empty() || change == *at {
                            break (messages, Input::TimeReached { now: change });
                        }
                    }
                }
            },
            Asked::Subscribe(stream, role, named) => {
                let outcome = self.subscribe(*stream, role, named);
                let answer = Input::Subscribed {
                    stream: *stream,
                    outcome,
                    at: point(now),
                };
                (Vec::new(), answer)
            }
            Asked::Mark(stream) => {
                let last = match self
                    .subscriptions
                    .iter()
                    .find(|subscription| subscription.stream == *stream)
                {
                    Some(subscription) => subscription.last,
                    None => panic!("a barrier on {stream:?}, which was never subscribed"),
                };
                let answer = Input::Marked {
                    stream: *stream,
                    outcome: ExchangeOutcome::Done,
                    mark_seq: Some(last),
                    at: point(now),
                };
                (Vec::new(), answer)
            }
            Asked::Finished(_) => return Feed::default(),
        };
        Feed {
            messages,
            answer: Some(answer),
        }
    }

    /// A subscription to an event reading of the role's type, or to a stream of the type the
    /// twin serves (`twin.streams`); anything else cannot be simulated (`unsupported`), a second
    /// one of the same name is refused (B4).
    fn subscribe(&mut self, stream: StreamRef, role: &Name, named: &Name) -> ExchangeOutcome {
        let kind = self.kind(role);
        let receives = match kind.reading(named) {
            Some(reading) if reading.class == ReadingClass::Event => Some(Some(named.clone())),
            _ => kind
                .stream(named)
                .filter(|_| {
                    kind.twin
                        .as_ref()
                        .is_some_and(|twin| twin.streams.contains(named))
                })
                .map(|declared| declared.records.clone()),
        };
        let Some(receives) = receives else {
            return ExchangeOutcome::AdapterRejected {
                detail: detail("unsupported", None),
            };
        };
        if self
            .subscriptions
            .iter()
            .any(|subscription| subscription.role == *role && subscription.named == *named)
        {
            return ExchangeOutcome::AdapterRejected {
                detail: detail("rejected", None),
            };
        }
        self.subscriptions.push(Subscription {
            stream,
            role: role.clone(),
            named: named.clone(),
            receives,
            last: 0,
        });
        ExchangeOutcome::Done
    }
}

impl Port for Served {
    fn call(&mut self, call: &hbs_engine::CallParts, _: Nanos) -> Input {
        panic!("the served port answers in its feed: {:?}", call.member);
    }
    fn store(&mut self, role: &Name, _: u64, _: &[SafePlanLine], _: Nanos) -> Input {
        panic!("the served port answers in its feed: the safe plan of {role:?}");
    }
    fn safe(&mut self, role: &Name, _: Nanos) -> Input {
        panic!("the served port answers in its feed: the safe request of {role:?}");
    }
    fn wait(&mut self, at: Nanos, _: Nanos) -> Input {
        panic!("the served port answers in its feed: the wait for {at:?}");
    }
    fn feed(&mut self, asked: &Asked, now: Nanos) -> Feed {
        self.serve(asked, now)
    }
}

/// The run of `plan` on the served twins of `dut` and `model`.
fn served(plan: RunnablePlan, registry: &Registry, dut: &DutProfile, model: &SimModel) -> Ran {
    let mut port = Served::new(registry, dut, model);
    let started = port.started(&plan, registry, dut);
    let mut engine = engine(plan, registry, dut);
    drive(&mut engine, started, &mut port)
}

/// The run of one example scenario with `ecu_a`.
fn example(plan: RunnablePlan) -> Ran {
    served(plan, &std_registry(), &dut_ecu_a(), &sim_ecu_a())
}

/// The image `app` of `ecu_a` as the loader finds it: present, with the digest of
/// `build/ecu_a/app.elf` and its one segment (`hbs_files.md` 15: `0x08000000 ..= 0x0800000F`).
fn image_app() -> Vec<ImageFact> {
    vec![ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest: digest_image_ecu_a(),
            segments: vec![AddressRange {
                first: 0x0800_0000,
                last: 0x0800_000F,
            }],
        },
    }]
}

/// `s1_boot`, the stage scenario: one event stream (`uart.line`), the barrier before
/// `ign.close`, the banner that ends the window early (V3) and a polled level with `for 200 ms`.
/// Catches: a window that runs to its end after the deciding event, a barrier after the action,
/// the hold judged on a sample outside the run of samples, end safing out of the declared
/// `safe_order`.
#[test]
fn s1_boot_gives_the_reference_lines() {
    let ran = example(runnable_s1_boot());
    assert_lines(&ran.lines, &engine_lines(events_s1_boot()), "s1_boot");
    assert_eq!(ran.end, RunEnd::Completed);
    assert!(ran.captures.is_empty());
}

/// `s2_flash`: the debugger twin loads the profile's image after the region check and the
/// identity read of `[identify]` (with the declared default of `mask`, F35), waits for the boot
/// state and checks the marker; the debugger's position sends nothing at the end. Catches: an
/// identity read without the default argument, a `load` sent without the image fact or with a
/// segment outside the flash region, a safe request to a role whose position sends nothing.
#[test]
fn s2_flash_gives_the_reference_lines() {
    let ran = example(runnable_s2_flash().with_images(image_app()));
    assert_lines(&ran.lines, &engine_lines(events_s2_flash()), "s2_flash");
    assert_eq!(ran.end, RunEnd::Completed);
    assert!(
        !ran.asked
            .iter()
            .any(|asked| matches!(asked, Asked::Safe(role) if role.as_str() == "probe")),
        "{:?}",
        ran.asked
    );
}

/// The `boot.hbt` of design 14 with `ecu_a` (`ecu_b` listed), the example's own scenario, which
/// no reference record holds (design 14 item 2, S2-C decisions 23 item 9, the stage-wide
/// review's e2e-8): the file setup that begins with `call power_up`, the identity read of
/// `[identify]` before the `destructive` `probe.load` with the image fact, `probe.reset
/// mode=halt` on the twin, the banner and the current held 200 ms in the window of `probe.go`,
/// then `wait until` in the second test, and the file teardown. The lines fold as a record, both
/// tests pass and every end state is confirmed, so the fold's exit code is 0 as design 14 says.
/// Catches: a file scope at the step of its first `call` (the fold refuses the call's `enter`),
/// a load refused for its identity or region, a window judged before the banner, a wait that
/// never meets.
#[test]
fn ex_boot_of_design_14_folds_and_both_tests_pass() {
    let ran = example(runnable_ex_boot_ecu_a().with_images(image_app()));
    assert_eq!(ran.end, RunEnd::Completed);
    let result = folded(&ran.lines);
    let tests: Vec<(&str, Verdict)> = result
        .tests
        .iter()
        .map(|test| (test.title.as_str(), test.verdict))
        .collect();
    assert_eq!(
        tests,
        [
            ("Boot banner and current", Verdict::Pass),
            ("Marker in RAM", Verdict::Pass),
        ],
        "{result:?}"
    );
    assert!(
        result
            .end_states
            .iter()
            .all(|end| end.state == EndState::Confirmed),
        "{result:?}"
    );
    assert_eq!(exit_code(&result), ExitCode::Clean, "{result:?}");
    assert!(
        ran.members().contains(&"load"),
        "the image was loaded: {:?}",
        ran.members()
    );
}

/// `s3_cycle`: the file's group expanded under `for each`, a call window, an event filter, a
/// frame before the barrier, `start`, `stop` and `attach` with the capture of `bus.log`, whose
/// lines are the attachment `trace.jsonl`. Catches: a frame before the barrier counted, a filter
/// not applied, a capture that misses a message of the stream or holds one of another, an
/// `items` count that is not the attachment's.
#[test]
fn s3_cycle_gives_the_reference_lines_and_its_attachment() {
    let ran = example(runnable_s3_cycle());
    assert_lines(&ran.lines, &engine_lines(events_s3_cycle()), "s3_cycle");
    assert_eq!(ran.end, RunEnd::Completed);
    let handles: Vec<&str> = ran
        .captures
        .iter()
        .map(|(handle, _)| handle.as_str())
        .collect();
    assert!(
        handles.iter().all(|handle| *handle == "trace"),
        "{handles:?}"
    );
    let captured: Vec<EventBody> = ran.captures.into_iter().map(|(_, body)| body).collect();
    assert_lines(&captured, &engine_lines(trace_s3_cycle()), "s3_cycle trace");
}

/// `suite`: file setup and teardown, `watch never` with a violation, `let` in and out of a
/// window, `never`, `within D .. T`, `full`, two windows on one action, a block window, `wait
/// until`, `on fail continue`, `repeat`, a test skipped by `duts`, a holding the engine
/// releases. Catches: a skipped test that runs, a release out of order or after the test's
/// `leave`, `continue` that stops the test, a `let` value that loses its origin.
#[test]
fn suite_gives_the_reference_lines() {
    let ran = example(runnable_suite());
    assert_lines(&ran.lines, &engine_lines(events_suite()), "suite");
    assert_eq!(ran.end, RunEnd::Completed);
}

/// `pair` with `--tag pair`: two file scopes in argument order, one open and one end safing, a
/// test the selection left out, a role only that test uses not opened. Catches: a test the
/// selection left out that runs, a role it alone uses opened or safed, file scopes out of order.
#[test]
fn pair_with_its_tag_gives_the_reference_lines() {
    let Ok(plan) = runnable_pair().with_selected(vec![0, 1]) else {
        panic!("the selection of pair");
    };
    let ran = example(plan);
    assert_lines(&ran.lines, &engine_lines(events_pair()), "pair");
    assert_eq!(ran.end, RunEnd::Completed);
}

/// `demo_fan` (ACC-2.6, the process-free part): the demo pack's type `demo.fan` with its verbs,
/// its event `alarm` and its twin, the pack group `demo.spin_up` through `call` with the window
/// counted from the end of the call, the pack unit `rpm`, on the registry fixture of contract 30
/// with `rig_a`. Catches: a pack group whose window counts from its first line, a pack type's
/// event not subscribed, a pack unit compared by its symbol alone.
#[test]
fn demo_fan_runs_the_pack_type_and_group() {
    let ran = served(
        runnable_demo_fan(),
        &registry_demo(),
        &dut_rig_a(),
        &sim_rig_a(),
    );
    assert_lines(&ran.lines, &engine_lines(events_demo_fan()), "demo_fan");
    assert_eq!(ran.end, RunEnd::Completed);
    assert!(
        ran.members().contains(&"set_speed"),
        "the group's verb is called: {:?}",
        ran.members()
    );
}

/// `demo_fan_limit`: the plan holds the static refusal of the pack's limit kind, so it never
/// becomes runnable and the engine is never given it: its reference record holds no line the
/// engine writes (only the host's `refused`). The same file built against a profile that binds
/// the kind to a wider limit runs on `rig_a`, and the guard refuses the call by the run's
/// profile with the limit, bound, value and argument the static refusal names, before anything
/// is sent. Catches: a guard that reads the limit from the plan, a pack limit kind the guard
/// does not bind, a refused call sent.
#[test]
fn demo_fan_limit_is_refused_before_the_engine_and_by_the_guard() {
    assert!(plan_demo_fan_limit().into_runnable().is_err());
    let lines = engine_lines(events_demo_fan_limit());
    let [EventBody::Refused(refused)] = lines.as_slice() else {
        panic!("not one refusal: {lines:?}");
    };
    let Some(static_note) = refused
        .diagnostics
        .first()
        .and_then(|diagnostic| diagnostic.exceeded.clone())
    else {
        panic!("the refusal names no limit: {refused:?}");
    };
    let mut wider = dut_rig_a();
    for limit in &mut wider.limits {
        limit.max.value = decimal(4000, 0);
    }
    let text = hbs_script::fixtures::TEXT_DEMO_FAN_LIMIT;
    let mut case = Case::ecu(&[text]);
    case.registry = registry_demo();
    case.dut = wider;
    case.model = sim_rig_a();
    let ran = case.engine_dut(|dut| *dut = dut_rig_a()).run();
    let refusal = ran.lines.iter().find_map(|line| match line {
        EventBody::Action(action) => match &action.outcome {
            ActionOutcome::Refused(error) => Some(error.clone()),
            ActionOutcome::Issued(_) => None,
        },
        _ => None,
    });
    assert_eq!(
        refusal,
        Some(RefusalError::LimitRefused(vec![LimitRefusal::AboveMax(
            static_note.clone()
        )]))
    );
    assert!(matches!(static_note.bound, LineQuantity::Known(_)));
    assert!(!ran.members().contains(&"set_speed"), "{:?}", ran.members());
}

/// What a turn of the replay waits for.
enum Ask {
    Store(&'static str),
    Subscribe(u32, &'static str),
    Mark(u32),
    Call(&'static str, &'static str),
    Wait(u64),
}

/// What the replay answers a turn with, made at the time of the answer.
enum Answer {
    Stored,
    Subscribed(ExchangeOutcome),
    Marked(ExchangeOutcome, Option<u64>),
    Done,
    Reached(u64),
    Lost(&'static str, &'static str),
}

struct Turn {
    ask: Ask,
    messages: Vec<Input>,
    answer: Answer,
}

fn turn(ask: Ask, messages: Vec<Input>, answer: Answer) -> Turn {
    Turn {
        ask,
        messages,
        answer,
    }
}

/// A port that gives the answers of a transcript, as the host has mapped them, turn by turn:
/// each turn names what the engine must ask (a test fails at the first other ask), the stream
/// messages that came before the answer, and the answer.
struct Replay {
    turns: VecDeque<Turn>,
}

impl Replay {
    fn play(&mut self, asked: &Asked, now: Nanos) -> Feed {
        let Some(turn) = self.turns.pop_front() else {
            panic!("the transcript has no answer left for {asked:?}");
        };
        let fits = match (&turn.ask, asked) {
            (Ask::Store(role), Asked::Store(asked, 1, _)) => asked.as_str() == *role,
            (Ask::Subscribe(stream, reading), Asked::Subscribe(asked, role, named)) => {
                asked.0 == *stream && format!("{}.{}", role.as_str(), named.as_str()) == *reading
            }
            (Ask::Mark(stream), Asked::Mark(asked)) => asked.0 == *stream,
            (Ask::Call(role, member), Asked::Call(call)) => {
                call.role.as_str() == *role && call.member.as_str() == *member
            }
            (Ask::Wait(at), Asked::Wait(asked)) => asked.0 == at * MS,
            _ => false,
        };
        assert!(fits, "the transcript's next request is not {asked:?}");
        let answer = match (turn.answer, asked) {
            (Answer::Stored, Asked::Store(role, revision, _)) => Input::SafePlanResult {
                role: role.clone(),
                revision: *revision,
                outcome: ExchangeOutcome::Done,
            },
            (Answer::Subscribed(outcome), Asked::Subscribe(stream, _, _)) => Input::Subscribed {
                stream: *stream,
                outcome,
                at: point(now),
            },
            (Answer::Marked(outcome, mark_seq), Asked::Mark(stream)) => Input::Marked {
                stream: *stream,
                outcome,
                mark_seq,
                at: point(now),
            },
            (Answer::Done, Asked::Call(call)) => Input::Reply {
                serial: call.serial,
                reply: CallReply::Done { values: Vec::new() },
                at: point(now),
            },
            (Answer::Reached(ms), Asked::Wait(_)) => Input::TimeReached {
                now: Nanos(ms * MS),
            },
            (Answer::Lost(kind, text), _) => Input::PortLost {
                detail: detail(kind, Some(text)),
                now,
                outstanding: Outstanding::None,
            },
            _ => panic!("a turn whose answer does not fit {asked:?}"),
        };
        Feed {
            messages: turn.messages,
            answer: Some(answer),
        }
    }
}

impl Port for Replay {
    fn call(&mut self, call: &hbs_engine::CallParts, _: Nanos) -> Input {
        panic!("the replay answers in its feed: {:?}", call.member);
    }
    fn store(&mut self, role: &Name, _: u64, _: &[SafePlanLine], _: Nanos) -> Input {
        panic!("the replay answers in its feed: the safe plan of {role:?}");
    }
    fn safe(&mut self, role: &Name, _: Nanos) -> Input {
        panic!("the replay answers in its feed: the safe request of {role:?}");
    }
    fn wait(&mut self, at: Nanos, _: Nanos) -> Input {
        panic!("the replay answers in its feed: the wait for {at:?}");
    }
    fn feed(&mut self, asked: &Asked, now: Nanos) -> Feed {
        self.play(asked, now)
    }
}

fn rejected(text: &str) -> ExchangeOutcome {
    ExchangeOutcome::AdapterRejected {
        detail: detail("rejected", Some(text)),
    }
}

/// The turns of `fixtures/s2/transcripts/stream_faults.transcript` after the opens: the safe
/// plans in the declared `safe_order` then the open order, and for each step its requests with
/// the messages that came before each answer. The item before the barrier (step 1), the gap of
/// `seq` 2 (step 2), the three items the host could not read and the watermark on the clock
/// `adapter` (step 3), the refused subscription (step 4), the refused barrier (step 5), the item
/// of a weak origin (step 6) and the message of an unknown subscription that loses the port
/// during the last wait (step 7; the host's `log` line and its credits are not the engine's).
fn stream_faults_turns() -> Vec<Turn> {
    let raw: Vec<ItemIn> = TEXT_RAW_ITEMS_STREAM_FAULTS
        .lines()
        .skip(1)
        .map(|text| ItemIn::Raw(text.to_owned()))
        .collect();
    assert_eq!(raw.len(), 3);
    let quiet = item(
        vec![("text", Value::Text("QUIET".to_owned()))],
        Origin::CommandedUnconfirmed,
        Some(3200),
        3200,
        ClockName::Virtual,
    );
    let adapter = Some(LineThrough::Understood {
        ns: Nanos(3000 * MS),
        clock: ClockName::Adapter,
    });
    vec![
        turn(Ask::Store("ign"), Vec::new(), Answer::Stored),
        turn(Ask::Store("main"), Vec::new(), Answer::Stored),
        turn(Ask::Store("uart"), Vec::new(), Answer::Stored),
        turn(Ask::Store("bus"), Vec::new(), Answer::Stored),
        turn(
            Ask::Subscribe(1, "uart.line"),
            Vec::new(),
            Answer::Subscribed(ExchangeOutcome::Done),
        ),
        turn(
            Ask::Mark(1),
            vec![message(1, 1, 0, vec![line("BOOT OK", 0)], through(0))],
            Answer::Marked(ExchangeOutcome::Done, Some(1)),
        ),
        turn(Ask::Call("ign", "close"), Vec::new(), Answer::Done),
        turn(Ask::Wait(1000), Vec::new(), Answer::Reached(1000)),
        turn(
            Ask::Mark(1),
            Vec::new(),
            Answer::Marked(ExchangeOutcome::Done, Some(1)),
        ),
        turn(
            Ask::Call("uart", "send_line"),
            vec![message(
                1,
                3,
                1000,
                vec![line("status", 1000)],
                through(1000),
            )],
            Answer::Done,
        ),
        turn(Ask::Wait(2000), Vec::new(), Answer::Reached(2000)),
        turn(
            Ask::Subscribe(2, "bus.frame"),
            Vec::new(),
            Answer::Subscribed(ExchangeOutcome::Done),
        ),
        turn(
            Ask::Mark(2),
            Vec::new(),
            Answer::Marked(ExchangeOutcome::Done, Some(0)),
        ),
        turn(
            Ask::Call("bus", "send"),
            vec![message(2, 1, 2000, raw, adapter)],
            Answer::Done,
        ),
        turn(Ask::Wait(3000), Vec::new(), Answer::Reached(3000)),
        turn(
            Ask::Subscribe(3, "main.trip"),
            Vec::new(),
            Answer::Subscribed(rejected("subscription refused")),
        ),
        turn(Ask::Call("main", "set"), Vec::new(), Answer::Done),
        turn(
            Ask::Mark(1),
            Vec::new(),
            Answer::Marked(rejected("mark refused"), None),
        ),
        turn(Ask::Call("uart", "send_line"), Vec::new(), Answer::Done),
        turn(
            Ask::Mark(1),
            Vec::new(),
            Answer::Marked(ExchangeOutcome::Done, Some(3)),
        ),
        turn(Ask::Call("uart", "send_line"), Vec::new(), Answer::Done),
        turn(
            Ask::Wait(3500),
            vec![message(1, 4, 3200, vec![quiet], through(3200))],
            Answer::Reached(3200),
        ),
        turn(Ask::Wait(3500), Vec::new(), Answer::Reached(3500)),
        turn(
            Ask::Mark(1),
            Vec::new(),
            Answer::Marked(ExchangeOutcome::Done, Some(4)),
        ),
        turn(Ask::Call("ign", "open"), Vec::new(), Answer::Done),
        turn(
            Ask::Wait(4500),
            Vec::new(),
            Answer::Lost("subscription_unknown", "u3"),
        ),
    ]
}

/// The opens of `fixtures/s2/transcripts/stream_faults.transcript` (`rpc:2` to `rpc:5`), as the
/// host reads them: per role, in the transcript's order, the channels, the groups and the
/// ratings its endpoint reported. Written from the transcript, not from the twins.
fn stream_faults_opened() -> Vec<OpenedRole> {
    let opened = |role: &str, channel: &str, groups: &[&str], ratings: Vec<Rating>| OpenedRole {
        endpoint: "twin".into(),
        role: name(role),
        channels: vec![channel.to_owned()],
        ratings,
        groups: groups.iter().map(|group| name(group)).collect(),
    };
    let rating = |kind: &str, max: Quantity| Rating {
        kind: name(kind),
        min: None,
        max,
    };
    vec![
        opened(
            "main",
            "1",
            &["protection", "watchdog", "remote_sense"],
            vec![
                rating("voltage", volts(30, 0)),
                rating("current", amps(5, 0)),
            ],
        ),
        opened("ign", "1", &["readback", "pulse"], Vec::new()),
        opened("uart", "twin", &[], Vec::new()),
        opened("bus", "twin", &[], Vec::new()),
    ]
}

/// `stream_faults` on the replay of its transcript: what the real simulator never produces
/// (annex C 1), each step under `on fail continue`. The run starts with the opens the
/// transcript reports, which are the roles the engine asks for in that order (`roles_to_open`).
/// Catches: an item before the barrier taken as evidence, a `seq` gap or an item not understood
/// that leaves coverage complete, a watermark of another clock counted, a refused subscription
/// or barrier that arms the line, a weak item that passes, a port loss during a wait that writes
/// a wait line or skips the end states, roles opened in another order than the transcript's, and
/// the check of the last step the loss cut left out of the record (FX-PORT: the lines are those of
/// the record of version 3, `fixtures/s7/ports/stream_faults`, which holds it
/// `not_evaluated(port_lost)`).
#[test]
fn stream_faults_gives_the_reference_lines() {
    let plan = runnable_stream_faults();
    let (registry, dut) = (std_registry(), dut_ecu_a());
    let opened = stream_faults_opened();
    let order = match roles_to_open(&plan, &registry, &dut) {
        Ok(order) => order,
        Err(error) => panic!("the roles of stream_faults: {error:?}"),
    };
    let reported: Vec<Name> = opened.iter().map(|role| role.role.clone()).collect();
    assert_eq!(order, reported, "the transcript's opens");
    let opened = Input::Started {
        now: Nanos(0),
        opened,
    };
    let mut port = Replay {
        turns: stream_faults_turns().into(),
    };
    let mut engine = engine(plan, &std_registry(), &dut_ecu_a());
    let ran = drive(&mut engine, opened, &mut port);
    assert_lines(
        &ran.lines,
        &engine_lines(events_stream_faults_cut()),
        "stream_faults",
    );
    assert_eq!(ran.end, RunEnd::PortLost);
    assert!(port.turns.is_empty(), "the transcript has turns left");
}

/// How many times each scenario runs to show that its effects do not change.
const RUNS: usize = 8;

/// Determinism (guarantee 4) over the streams: the same plan, declarations and served twins give
/// the same effects every time, eight engines in one process. Every run is given the same
/// inputs in the same order, which is all guarantee 4 speaks of, so this does not see an engine
/// whose effects rest on the order of arrival between equal instants. Catches: effects that
/// differ from one run to the next, such as roles safed in the order of a hashed set (its seed
/// differs from one set to the next; two such roles come in another order in about every second
/// run, so eight runs all but surely show it).
#[test]
fn the_scenarios_run_the_same_each_time() {
    for plan in [runnable_s1_boot, runnable_s3_cycle, runnable_suite] {
        let first = example(plan());
        for _ in 1..RUNS {
            assert_eq!(example(plan()), first);
        }
    }
}

/// Decision 33's 5 on the served port: `World::new` can give events at time 0 (a model's `emit`
/// with no condition), before any subscription exists, and the host drops them (`hbs_sim.md`
/// 21.2: an item made before a subscription does not come to it, B5). `ecu_a`'s model with one
/// more rule, `uart` gives `EARLY` from the start, and a run whose first request subscribes
/// `uart.line`: the built world holds that event, and no message of it reaches the run (no
/// `event` line), so the `never` line passes at `je`. Catches: the events of the settling kept
/// for the first subscription, or handed to it.
#[test]
fn the_events_of_the_settling_at_time_0_reach_no_subscription() {
    let (registry, dut) = (std_registry(), dut_ecu_a());
    let mut model = sim_ecu_a();
    model.rules.push(Rule {
        when: Vec::new(),
        after: Nanos(0),
        effects: vec![RuleEffect::Emit {
            role: name("uart"),
            reading: name("line"),
            fields: vec![(
                None,
                Spanned {
                    value: "EARLY".to_owned(),
                    range: ByteRange { start: 0, end: 7 },
                },
            )],
        }],
    });
    let mut built = world_of(&kinds_of(&registry, &dut), &model, &registry);
    let settled: Vec<(String, u64)> = built
        .take_events(usize::MAX)
        .into_iter()
        .map(|event| {
            (
                format!("{}.{}", event.role.as_str(), event.reading.as_str()),
                event.at.0,
            )
        })
        .collect();
    assert_eq!(
        settled,
        [("uart.line".to_owned(), 0)],
        "the settling's events"
    );
    let text = "uses console uart\n\ntest Early\n  uart.send_line text=\"go\"\n    within 1 s\n      never uart.line contains \"EARLY\"\n";
    let ran = served(runnable(&[text], &registry, &dut), &registry, &dut, &model);
    let lines: Vec<String> = ran.lines.iter().map(describe).collect();
    assert_eq!(
        between(&lines, "subscribe", "leave test"),
        [
            "subscribe s1 uart.line done",
            "mark s1 file/test:1 done seq=0 @0",
            "action uart.send_line(text=\"go\") file/test:1 done @0",
            "verdict never file/test:1 pass [0,1000] samples=0 through=1000 note",
            "leave test file/test:1 ran_to_end @1000",
        ],
        "{lines:#?}"
    );
    assert_eq!(ran.end, RunEnd::Completed);
}
